//! Minimal waveform-expression support for `.meas`.
//!
//! Parsing produces the shared [`tspice_expr::Expr`] AST, so this parser can be
//! replaced by `tspice-expr`'s own once it exists (implement [`ExprParser`]).
//! Evaluation is vectorised over the points of one run and works in complex
//! arithmetic (real data has a zero imaginary part).

use crate::interp::segment;
use num_complex::Complex64;
use tspice_expr::{BinaryOp, Expr, UnaryOp};

type C = Complex64;

/// Parses expression text into the shared AST. Swap in `tspice-expr`'s parser
/// by implementing this trait.
pub trait ExprParser {
    fn parse(&self, text: &str) -> Result<Expr, String>;
}

/// The built-in parser (waveform-viewer dialect subset).
#[derive(Debug, Default, Clone, Copy)]
pub struct BuiltinParser;

impl ExprParser for BuiltinParser {
    fn parse(&self, text: &str) -> Result<Expr, String> {
        parse_expr(text)
    }
}

// ------------------------------------------------------------------ numbers

/// Parse a SPICE number with an engineering suffix (`1k`, `2.2u`, `1Meg`,
/// `10mil`, `3k4` = 3.4k). Trailing letters after the suffix are ignored
/// (`1kHz`). Returns the value and the number of bytes consumed.
pub fn parse_number(s: &str) -> Option<(f64, usize)> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i == 0 || (i == 1 && b[0] == b'.') {
        return None;
    }
    // exponent
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let ds = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > ds {
            i = j;
        }
    }
    let mut val: f64 = s[..i].parse().ok()?;
    // suffix
    let rest = &s[i..];
    let lower = rest.to_ascii_lowercase();
    let (mult, len): (f64, usize) = if lower.starts_with("meg") {
        (1e6, 3)
    } else if lower.starts_with("mil") {
        (25.4e-6, 3)
    } else {
        match lower.chars().next() {
            Some('t') => (1e12, 1),
            Some('g') => (1e9, 1),
            Some('k') => (1e3, 1),
            Some('m') => (1e-3, 1),
            Some('u') | Some('\u{b5}') | Some('\u{3bc}') => {
                (1e-6, lower.chars().next().map_or(1, char::len_utf8))
            }
            Some('n') => (1e-9, 1),
            Some('p') => (1e-12, 1),
            Some('f') => (1e-15, 1),
            _ => (1.0, 0),
        }
    };
    let mut end = i + len;
    if len > 0 {
        // `3k4` notation: digits right after the multiplier are the fraction
        let digits: String = s[end..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let mut mant = s[..i].to_string();
        if !digits.is_empty() && !mant.contains(['.', 'e', 'E']) {
            mant = format!("{mant}.{digits}");
            end += digits.len();
        }
        // scale by a power of ten in decimal so `100n` is exactly 1e-7
        let p10 = mult.log10().round();
        val = if (10f64.powf(p10) - mult).abs() <= 1e-9 * mult && !mant.contains(['e', 'E']) {
            format!("{mant}e{}", p10 as i32).parse().ok()?
        } else {
            mant.parse::<f64>().ok()? * mult
        };
    }
    // swallow trailing unit letters (`Hz`, `V`, `s`)
    let tail = s[end..]
        .bytes()
        .take_while(|c| c.is_ascii_alphabetic())
        .count();
    Some((val, end + tail))
}

// ------------------------------------------------------------------ lexer

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    /// raw argument list of V(...)/I(...): (function, args)
    Probe(String, Vec<String>),
    Op(&'static str),
    LParen,
    RParen,
    Comma,
}

fn is_probe_fn(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    l == "v" || (l.len() <= 2 && l.starts_with('i') && l != "if" && l != "im")
}

fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let s: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if c.is_whitespace() || c == '{' || c == '}' {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && i + 1 < s.len() && s[i + 1].is_ascii_digit()) {
            let rest: String = s[i..].iter().collect();
            let (v, n) = parse_number(&rest).ok_or_else(|| format!("bad number at {rest:?}"))?;
            out.push(Tok::Num(v));
            i += rest[..n].chars().count();
            continue;
        }
        if c.is_alphabetic() || c == '_' || c == '\u{3c0}' {
            let st = i;
            while i < s.len()
                && (s[i].is_alphanumeric()
                    || s[i] == '_'
                    || s[i] == '.'
                    || s[i] == '$'
                    // `.tf` vectors: `v1#input_impedance`
                    || s[i] == '#')
            {
                i += 1;
            }
            let name: String = s[st..i].iter().collect();
            // probe V(...) / I(...): raw node/device names
            let mut j = i;
            while j < s.len() && s[j] == ' ' {
                j += 1;
            }
            if name.eq_ignore_ascii_case("d")
                && j < s.len()
                && s[j] == '('
                && let Some(len) = s[j + 1..].iter().position(|&c| c == ')')
                && len > 0
                && s[j + 1..j + 1 + len]
                    .iter()
                    .all(|&c| c.is_alphanumeric() || "_:[]$#.".contains(c))
            {
                // `D(net)`: a `.digital` net's vector (TurboSpice extension,
                // docs/spec/digital.md), or the derivative `d()` of a plain
                // name when there is no such vector (see `eval`)
                let arg: String = s[j + 1..j + 1 + len].iter().collect();
                out.push(Tok::Probe(name, vec![arg]));
                i = j + len + 2;
                continue;
            }
            if is_probe_fn(&name) && j < s.len() && s[j] == '(' {
                let mut depth = 0;
                let mut k = j;
                let mut args = vec![String::new()];
                loop {
                    if k >= s.len() {
                        return Err("unbalanced parentheses".into());
                    }
                    let ch = s[k];
                    if ch == '(' {
                        depth += 1;
                        if depth > 1 {
                            args.last_mut().expect("arg").push(ch);
                        }
                    } else if ch == ')' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                        args.last_mut().expect("arg").push(ch);
                    } else if ch == ',' && depth == 1 {
                        args.push(String::new());
                    } else {
                        args.last_mut().expect("arg").push(ch);
                    }
                    k += 1;
                }
                out.push(Tok::Probe(
                    name,
                    args.into_iter().map(|a| a.trim().to_string()).collect(),
                ));
                i = k + 1;
                continue;
            }
            out.push(Tok::Ident(name));
            continue;
        }
        let two: String = s[i..(i + 2).min(s.len())].iter().collect();
        let op2 = ["**", ">=", "<=", "==", "!=", "<>", "&&", "||"]
            .iter()
            .find(|o| **o == two);
        if let Some(o) = op2 {
            out.push(Tok::Op(o));
            i += 2;
            continue;
        }
        let op1 = match c {
            '+' => "+",
            '-' => "-",
            '*' => "*",
            '/' => "/",
            '^' => "^",
            '<' => "<",
            '>' => ">",
            '&' => "&",
            '|' => "|",
            '!' => "!",
            '~' => "!",
            '%' => "%",
            '@' => "@",
            '?' => "?",
            ':' => ":",
            '\u{2265}' => ">=",
            '\u{2264}' => "<=",
            '\u{2260}' => "!=",
            '(' => {
                out.push(Tok::LParen);
                i += 1;
                continue;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
                continue;
            }
            ',' => {
                out.push(Tok::Comma);
                i += 1;
                continue;
            }
            _ => return Err(format!("unexpected character {c:?}")),
        };
        out.push(Tok::Op(op1));
        i += 1;
    }
    Ok(out)
}

// ------------------------------------------------------------------ parser

struct P {
    t: Vec<Tok>,
    i: usize,
}

impl P {
    fn peek_op(&self) -> Option<&'static str> {
        match self.t.get(self.i) {
            Some(Tok::Op(o)) => Some(o),
            _ => None,
        }
    }
    fn ternary(&mut self) -> Result<Expr, String> {
        let c = self.logic()?;
        if self.peek_op() == Some("?") {
            self.i += 1;
            let a = self.ternary()?;
            if self.peek_op() != Some(":") {
                return Err("expected ':'".into());
            }
            self.i += 1;
            let b = self.ternary()?;
            return Ok(Expr::Ternary(Box::new(c), Box::new(a), Box::new(b)));
        }
        Ok(c)
    }
    fn logic(&mut self) -> Result<Expr, String> {
        let mut l = self.cmp()?;
        while let Some(o) = self.peek_op() {
            let op = match o {
                "&" | "&&" => BinaryOp::And,
                "|" | "||" => BinaryOp::Or,
                "^" => BinaryOp::Xor,
                _ => break,
            };
            self.i += 1;
            let r = self.cmp()?;
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }
    fn cmp(&mut self) -> Result<Expr, String> {
        let mut l = self.add()?;
        while let Some(o) = self.peek_op() {
            let op = match o {
                ">" => BinaryOp::Gt,
                "<" => BinaryOp::Lt,
                ">=" => BinaryOp::Ge,
                "<=" => BinaryOp::Le,
                "==" => BinaryOp::Eq,
                "!=" | "<>" => BinaryOp::Ne,
                _ => break,
            };
            self.i += 1;
            let r = self.add()?;
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }
    fn add(&mut self) -> Result<Expr, String> {
        let mut l = self.mul()?;
        while let Some(o) = self.peek_op() {
            let op = match o {
                "+" => BinaryOp::Add,
                "-" => BinaryOp::Sub,
                _ => break,
            };
            self.i += 1;
            let r = self.mul()?;
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }
    fn mul(&mut self) -> Result<Expr, String> {
        let mut l = self.pow()?;
        while let Some(o) = self.peek_op() {
            let op = match o {
                "*" => BinaryOp::Mul,
                "/" => BinaryOp::Div,
                "%" => BinaryOp::Mod,
                _ => break,
            };
            self.i += 1;
            let r = self.pow()?;
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }
    fn pow(&mut self) -> Result<Expr, String> {
        // unary minus binds tighter than ** in LTspice: -2**2 = 4, and ** is
        // right-associative: 2**3**2 = 512 (oracle, re/docs/spec/answers.md)
        let l = self.unary()?;
        if self.peek_op() == Some("**") {
            self.i += 1;
            let r = self.pow()?;
            return Ok(Expr::Binary(BinaryOp::Pow, Box::new(l), Box::new(r)));
        }
        Ok(l)
    }
    /// `x@k`: the data of `x` from run `k` (1-based), binding tightest.
    fn step_sel(&mut self) -> Result<Expr, String> {
        let mut l = self.primary()?;
        while self.peek_op() == Some("@") {
            self.i += 1;
            let r = self.primary()?;
            l = Expr::Call(STEP_SELECT.into(), vec![l, r]);
        }
        Ok(l)
    }
    fn unary(&mut self) -> Result<Expr, String> {
        match self.peek_op() {
            Some("-") => {
                self.i += 1;
                Ok(Expr::Unary(UnaryOp::Neg, Box::new(self.unary()?)))
            }
            Some("+") => {
                self.i += 1;
                Ok(Expr::Unary(UnaryOp::Plus, Box::new(self.unary()?)))
            }
            Some("!") => {
                self.i += 1;
                Ok(Expr::Unary(UnaryOp::Not, Box::new(self.unary()?)))
            }
            _ => self.step_sel(),
        }
    }
    fn primary(&mut self) -> Result<Expr, String> {
        let t = self
            .t
            .get(self.i)
            .cloned()
            .ok_or("unexpected end of expression")?;
        self.i += 1;
        match t {
            Tok::Num(v) => Ok(Expr::Num(v)),
            Tok::Probe(f, args) => {
                let fl = f.to_ascii_lowercase();
                if fl == "v" {
                    let a = args
                        .first()
                        .cloned()
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    let b = args
                        .get(1)
                        .map(|s| s.to_ascii_lowercase())
                        .filter(|s| !s.is_empty());
                    Ok(Expr::Voltage(a, b))
                } else {
                    Ok(Expr::Current(fl, args.first().cloned().unwrap_or_default()))
                }
            }
            Tok::Ident(name) => {
                if matches!(self.t.get(self.i), Some(Tok::LParen)) {
                    self.i += 1;
                    let mut args = Vec::new();
                    if !matches!(self.t.get(self.i), Some(Tok::RParen)) {
                        loop {
                            args.push(self.ternary()?);
                            match self.t.get(self.i) {
                                Some(Tok::Comma) => self.i += 1,
                                Some(Tok::RParen) => break,
                                _ => return Err("expected ',' or ')'".into()),
                            }
                        }
                    }
                    self.i += 1;
                    Ok(Expr::Call(name.to_ascii_lowercase(), args))
                } else {
                    Ok(Expr::Ident(name.to_ascii_lowercase()))
                }
            }
            Tok::LParen => {
                let e = self.ternary()?;
                if !matches!(self.t.get(self.i), Some(Tok::RParen)) {
                    return Err("expected ')'".into());
                }
                self.i += 1;
                Ok(e)
            }
            other => Err(format!("unexpected token {other:?}")),
        }
    }
}

/// Parse expression text (braces are ignored, `{a*b}` = `a*b`).
pub fn parse_expr(text: &str) -> Result<Expr, String> {
    let t = lex(text)?;
    if t.is_empty() {
        return Err("empty expression".into());
    }
    let mut p = P { t, i: 0 };
    let e = p.ternary()?;
    if p.i != p.t.len() {
        return Err(format!("unexpected trailing input in {text:?}"));
    }
    Ok(e)
}

// ------------------------------------------------------------------ evaluation

/// A value during evaluation: one number or one per point of the run.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Scalar(C),
    Series(Vec<C>),
}

impl Value {
    pub fn at(&self, i: usize) -> C {
        match self {
            Value::Scalar(c) => *c,
            Value::Series(v) => v[i],
        }
    }
    /// Expand to `n` points.
    pub fn series(&self, n: usize) -> Vec<C> {
        match self {
            Value::Scalar(c) => vec![*c; n],
            Value::Series(v) => v.clone(),
        }
    }
}

/// What an expression can see.
pub trait EvalEnv {
    /// Abscissa of the run.
    fn axis(&self) -> &[f64];
    /// Data are complex (AC): `^` is power, `db()` uses the complex log.
    fn complex(&self) -> bool;
    /// A saved trace by raw name, e.g. `V(out)`, `I(R1)`, `v(onoise)`.
    fn trace(&self, name: &str) -> Option<Vec<C>>;
    /// A scalar identifier: `.meas` result, `.param`/`.step` value.
    fn scalar(&self, name: &str) -> Option<C>;
    /// The environment of another run (0-based), for the step-selection
    /// operator `x@k`. `None` when runs aren't available.
    fn run_env(&self, _run: usize) -> Option<Box<dyn EvalEnv + '_>> {
        None
    }
    /// Trigonometric functions take and return degrees. LTspice's `.meas`
    /// expressions do (oracle: `sin(pi/6)`=0.00913840, `atan(1)`=45, also on
    /// complex `.ac` data). Off by default: the waveform-expression vectors
    /// shared with the app (`tests/data/wave_expr_vectors.json`) use radians.
    fn trig_degrees(&self) -> bool {
        false
    }
}

/// Call name the parser uses for the step-selection operator `x@k`.
pub const STEP_SELECT: &str = "@";

fn bool_c(b: bool) -> C {
    C::new(if b { 1.0 } else { 0.0 }, 0.0)
}

fn truthy(c: C) -> bool {
    c.re > 0.5
}

fn div(a: C, b: C) -> C {
    if b == C::new(0.0, 0.0) {
        // LTspice reports 1e+200 for a division by zero in .meas
        return C::new(if a.re < 0.0 { -1e200 } else { 1e200 }, 0.0);
    }
    a / b
}

fn map1(v: Value, f: impl Fn(C) -> C) -> Value {
    match v {
        Value::Scalar(c) => Value::Scalar(f(c)),
        Value::Series(s) => Value::Series(s.into_iter().map(f).collect()),
    }
}

fn map2(a: Value, b: Value, f: impl Fn(C, C) -> C) -> Value {
    match (a, b) {
        (Value::Scalar(x), Value::Scalar(y)) => Value::Scalar(f(x, y)),
        (Value::Series(x), Value::Scalar(y)) => {
            Value::Series(x.into_iter().map(|x| f(x, y)).collect())
        }
        (Value::Scalar(x), Value::Series(y)) => {
            Value::Series(y.into_iter().map(|y| f(x, y)).collect())
        }
        (Value::Series(x), Value::Series(y)) => {
            Value::Series(x.into_iter().zip(y).map(|(x, y)| f(x, y)).collect())
        }
    }
}

fn real(f: impl Fn(f64) -> f64) -> impl Fn(C) -> C {
    move |c| C::new(f(c.re), 0.0)
}

/// Evaluate an expression over one run.
pub fn eval(e: &Expr, env: &dyn EvalEnv) -> Result<Value, String> {
    let cplx = env.complex();
    Ok(match e {
        Expr::Num(v) => Value::Scalar(C::new(*v, 0.0)),
        Expr::Str(s) => return Err(format!("string \"{s}\" is not a numeric expression")),
        Expr::Ident(name) => ident(name, env)?,
        Expr::Voltage(a, b) => {
            let va = node_voltage(a, env)?;
            match b {
                Some(b) => map2(va, node_voltage(b, env)?, |x, y| x - y),
                None => va,
            }
        }
        Expr::Current(f, dev)
            if f.eq_ignore_ascii_case("d") && env.trace(&format!("D({dev})")).is_none() =>
        {
            call("d", &[Expr::Ident(dev.clone())], env)?
        }
        Expr::Current(f, dev) => {
            let fname = {
                let mut c = f.chars();
                match c.next() {
                    Some(h) => h.to_ascii_uppercase().to_string() + c.as_str(),
                    None => String::new(),
                }
            };
            let name = format!("{fname}({dev})");
            Value::Series(
                env.trace(&name)
                    .ok_or_else(|| format!("unknown trace {name}"))?,
            )
        }
        Expr::Unary(op, x) => {
            let v = eval(x, env)?;
            match op {
                UnaryOp::Neg => map1(v, |c| -c),
                UnaryOp::Plus => v,
                UnaryOp::Not => map1(v, |c| bool_c(!truthy(c))),
            }
        }
        Expr::Binary(op, a, b) => {
            let (a, b) = (eval(a, env)?, eval(b, env)?);
            match op {
                BinaryOp::Add => map2(a, b, |x, y| x + y),
                BinaryOp::Sub => map2(a, b, |x, y| x - y),
                BinaryOp::Mul => map2(a, b, |x, y| x * y),
                BinaryOp::Div => map2(a, b, div),
                BinaryOp::Pow => map2(a, b, pow),
                BinaryOp::Xor if cplx => map2(a, b, pow),
                BinaryOp::Xor => map2(a, b, |x, y| bool_c(truthy(x) != truthy(y))),
                BinaryOp::And => map2(a, b, |x, y| bool_c(truthy(x) && truthy(y))),
                BinaryOp::Or => map2(a, b, |x, y| bool_c(truthy(x) || truthy(y))),
                BinaryOp::Lt => map2(a, b, |x, y| bool_c(x.re < y.re)),
                BinaryOp::Le => map2(a, b, |x, y| bool_c(x.re <= y.re)),
                BinaryOp::Gt => map2(a, b, |x, y| bool_c(x.re > y.re)),
                BinaryOp::Ge => map2(a, b, |x, y| bool_c(x.re >= y.re)),
                BinaryOp::Eq => map2(a, b, |x, y| bool_c(x == y)),
                BinaryOp::Ne => map2(a, b, |x, y| bool_c(x != y)),
                BinaryOp::Mod => map2(a, b, |x, y| C::new(x.re % y.re, 0.0)),
            }
        }
        Expr::Ternary(c, a, b) => {
            let (c, a, b) = (eval(c, env)?, eval(a, env)?, eval(b, env)?);
            match (&c, &a, &b) {
                (Value::Scalar(c), _, _) => {
                    if truthy(*c) {
                        a
                    } else {
                        b
                    }
                }
                _ => {
                    let n = env.axis().len();
                    Value::Series(
                        (0..n)
                            .map(|i| if truthy(c.at(i)) { a.at(i) } else { b.at(i) })
                            .collect(),
                    )
                }
            }
        }
        Expr::Call(name, args) if name == STEP_SELECT => step_select(args, env)?,
        Expr::Call(name, args) => call(name, args, env)?,
    })
}

/// `x@k`: evaluate `x` in run `k` (1-based) and interpolate it onto this
/// run's axis.
fn step_select(args: &[Expr], env: &dyn EvalEnv) -> Result<Value, String> {
    let [x, k] = args else {
        return Err("@ needs a trace and a run number".into());
    };
    let k = match eval(k, env)? {
        Value::Scalar(c) => c.re.round(),
        Value::Series(_) => return Err("the run number after @ must be a constant".into()),
    };
    if k < 1.0 {
        return Err(format!("no run {k}"));
    }
    let other = env
        .run_env(k as usize - 1)
        .ok_or_else(|| format!("no run {k}"))?;
    let v = eval(x, other.as_ref())?;
    let src = other.axis();
    let dst = env.axis();
    Ok(match v {
        Value::Scalar(c) => Value::Scalar(c),
        Value::Series(s) if src == dst => Value::Series(s),
        Value::Series(s) => {
            let s = Value::Series(s);
            Value::Series(dst.iter().map(|&x| value_at(src, &s, x)).collect())
        }
    })
}

fn pow(x: C, y: C) -> C {
    if x.im == 0.0 && y.im == 0.0 {
        let r = x.re.powf(y.re);
        if r.is_nan() {
            // LTspice: (-2)**1.5 gives 0, not a complex number
            return C::new(0.0, 0.0);
        }
        return C::new(r, 0.0);
    }
    x.powc(y)
}

fn node_voltage(n: &str, env: &dyn EvalEnv) -> Result<Value, String> {
    if n == "0" || n.eq_ignore_ascii_case("gnd") {
        return Ok(Value::Scalar(C::new(0.0, 0.0)));
    }
    let name = format!("V({n})");
    env.trace(&name)
        .map(Value::Series)
        .ok_or_else(|| format!("unknown trace {name}"))
}

fn ident(name: &str, env: &dyn EvalEnv) -> Result<Value, String> {
    if let Some(v) = env.scalar(name) {
        return Ok(Value::Scalar(v));
    }
    if let Some(t) = env.trace(name) {
        return Ok(Value::Series(t));
    }
    let axis = || Value::Series(env.axis().iter().map(|&x| C::new(x, 0.0)).collect());
    Ok(match name {
        "time" | "frequency" | "freq" => axis(),
        "omega" | "w" => Value::Series(
            env.axis()
                .iter()
                .map(|&x| C::new(2.0 * std::f64::consts::PI * x, 0.0))
                .collect(),
        ),
        "pi" | "\u{3c0}" => Value::Scalar(C::new(std::f64::consts::PI, 0.0)),
        "e" => Value::Scalar(C::new(std::f64::consts::E, 0.0)),
        "k" => Value::Scalar(C::new(1.3806503e-23, 0.0)),
        "q" => Value::Scalar(C::new(1.602176462e-19, 0.0)),
        "true" => Value::Scalar(C::new(1.0, 0.0)),
        "false" => Value::Scalar(C::new(0.0, 0.0)),
        _ => return Err(format!("unknown identifier {name}")),
    })
}

/// Finite-difference derivative of a series against the axis.
pub fn derivative(x: &[f64], y: &[C]) -> Vec<C> {
    let n = x.len();
    (0..n)
        .map(|i| {
            if n < 2 {
                return C::new(0.0, 0.0);
            }
            let (a, b) = if i == 0 { (0, 1) } else { (i - 1, i) };
            let dx = x[b] - x[a];
            if dx == 0.0 {
                C::new(0.0, 0.0)
            } else {
                (y[b] - y[a]) / dx
            }
        })
        .collect()
}

fn call(name: &str, args: &[Expr], env: &dyn EvalEnv) -> Result<Value, String> {
    let cplx = env.complex();
    let mut vals = Vec::with_capacity(args.len());
    for a in args {
        vals.push(eval(a, env)?);
    }
    let need = |n: usize| -> Result<(), String> {
        if vals.len() == n {
            Ok(())
        } else {
            Err(format!("{name}() takes {n} argument(s)"))
        }
    };
    let arg = |i: usize| vals[i].clone();
    let deg = 180.0 / std::f64::consts::PI;
    let tdeg = if env.trig_degrees() { deg } else { 1.0 };
    let ln10 = std::f64::consts::LN_10;
    let one = |f: &dyn Fn(C) -> C| -> Result<Value, String> {
        need(1)?;
        Ok(map1(arg(0), f))
    };
    match name {
        "abs" | "mag" | "magnitude" => one(&|c| C::new(c.norm(), 0.0)),
        "ph" | "phase" | "arg" => {
            need(1)?;
            Ok(map1(arg(0), move |c| C::new(c.arg() * deg, 0.0)))
        }
        "re" | "real" => one(&|c| C::new(c.re, 0.0)),
        "im" | "imag" => one(&|c| C::new(c.im, 0.0)),
        "conj" => one(&|c| c.conj()),
        "db" => {
            need(1)?;
            Ok(map1(arg(0), move |c| {
                if cplx {
                    if c == C::new(0.0, 0.0) {
                        C::new(-6000.0, 0.0)
                    } else {
                        c.ln() * (20.0 / ln10)
                    }
                } else {
                    C::new(20.0 * c.norm().log10(), 0.0)
                }
            }))
        }
        "sqrt" => one(&|c| {
            if c.im == 0.0 && c.re >= 0.0 {
                C::new(c.re.sqrt(), 0.0)
            } else if c.im == 0.0 {
                C::new(0.0, 0.0)
            } else {
                c.sqrt()
            }
        }),
        "exp" => one(&|c| c.exp()),
        "ln" | "log" => one(&|c| {
            if c.im == 0.0 && c.re > 0.0 {
                C::new(c.re.ln(), 0.0)
            } else {
                c.ln()
            }
        }),
        "log10" => one(&|c| {
            if c.im == 0.0 && c.re > 0.0 {
                C::new(c.re.log10(), 0.0)
            } else {
                c.ln() / std::f64::consts::LN_10
            }
        }),
        // degrees in `.meas` (see [`EvalEnv::trig_degrees`]); the
        // hyperbolic functions are unchanged
        "sin" => one(&|c| (c / tdeg).sin()),
        "cos" => one(&|c| (c / tdeg).cos()),
        "tan" => one(&|c| (c / tdeg).tan()),
        "asin" | "arcsin" => one(&|c| c.asin() * tdeg),
        "acos" | "arccos" => one(&|c| c.acos() * tdeg),
        "atan" | "arctan" => one(&|c| c.atan() * tdeg),
        "sinh" => one(&|c| c.sinh()),
        "cosh" => one(&|c| c.cosh()),
        "tanh" => one(&|c| c.tanh()),
        "asinh" => one(&|c| c.asinh()),
        "acosh" => one(&|c| c.acosh()),
        "atanh" => one(&|c| c.atanh()),
        "sgn" => one(&real(|x| {
            if x > 0.0 {
                1.0
            } else if x < 0.0 {
                -1.0
            } else {
                0.0
            }
        })),
        "u" => one(&real(|x| if x > 0.0 { 1.0 } else { 0.0 })),
        "uramp" => one(&real(|x| x.max(0.0))),
        "buf" => one(&|c| bool_c(truthy(c))),
        "inv" => one(&|c| bool_c(!truthy(c))),
        "int" => one(&real(f64::trunc)),
        "floor" => one(&real(f64::floor)),
        "ceil" => one(&real(f64::ceil)),
        "round" => one(&real(f64::round)),
        "d" => {
            need(1)?;
            let x = env.axis();
            let y = arg(0).series(x.len());
            Ok(Value::Series(derivative(x, &y)))
        }
        "atan2" => {
            need(2)?;
            Ok(map2(arg(0), arg(1), move |y, x| {
                C::new(y.re.atan2(x.re) * tdeg, 0.0)
            }))
        }
        "hypot" => {
            need(2)?;
            Ok(map2(arg(0), arg(1), |a, b| (a * a + b * b).sqrt()))
        }
        "pow" => {
            need(2)?;
            Ok(map2(arg(0), arg(1), pow))
        }
        "pwr" => {
            need(2)?;
            Ok(map2(arg(0), arg(1), |a, b| pow(C::new(a.norm(), 0.0), b)))
        }
        "pwrs" => {
            need(2)?;
            Ok(map2(arg(0), arg(1), |a, b| {
                pow(C::new(a.norm(), 0.0), b) * a.re.signum()
            }))
        }
        "min" => {
            need(2)?;
            Ok(map2(
                arg(0),
                arg(1),
                |a, b| if a.re <= b.re { a } else { b },
            ))
        }
        "max" => {
            need(2)?;
            Ok(map2(
                arg(0),
                arg(1),
                |a, b| if a.re >= b.re { a } else { b },
            ))
        }
        "limit" => {
            need(3)?;
            let lo_hi = map2(arg(1), arg(2), |a, b| {
                C::new(a.re.min(b.re), a.re.max(b.re))
            });
            Ok(map2(arg(0), lo_hi, |x, lh| {
                C::new(x.re.clamp(lh.re, lh.im), 0.0)
            }))
        }
        "if" => {
            need(3)?;
            let n = env.axis().len();
            let (c, a, b) = (arg(0), arg(1), arg(2));
            if let (Value::Scalar(_), Value::Scalar(_), Value::Scalar(_)) = (&c, &a, &b) {
                return Ok(Value::Scalar(if truthy(c.at(0)) {
                    a.at(0)
                } else {
                    b.at(0)
                }));
            }
            Ok(Value::Series(
                (0..n)
                    .map(|i| if truthy(c.at(i)) { a.at(i) } else { b.at(i) })
                    .collect(),
            ))
        }
        "square" | "sqr" => one(&|c| c * c),
        // table(x, x1, y1, x2, y2, ...): piecewise-linear lookup on the real
        // parts, constant beyond the ends (oracle: `table(1.5,1,10,2,20)`=15).
        "table" | "tbl" => {
            if vals.len() < 3 || vals.len().is_multiple_of(2) {
                return Err(format!("{name}() takes an odd number (>= 3) of arguments"));
            }
            let n = env.axis().len();
            let at = |i: usize| -> C {
                let pts: Vec<(f64, f64)> = vals[1..]
                    .chunks(2)
                    .map(|p| (p[0].at(i).re, p[1].at(i).re))
                    .collect();
                C::new(tspice_expr::interp(&pts, vals[0].at(i).re).0, 0.0)
            };
            if vals.iter().all(|v| matches!(v, Value::Scalar(_))) {
                Ok(Value::Scalar(at(0)))
            } else {
                Ok(Value::Series((0..n).map(at).collect()))
            }
        }
        _ => Err(format!("unknown function {name}()")),
    }
}

/// Value of a series at abscissa `xq`, linearly interpolated (end values held).
pub fn value_at(x: &[f64], y: &Value, xq: f64) -> C {
    match y {
        Value::Scalar(c) => *c,
        Value::Series(v) => {
            if v.len() == 1 || x.len() < 2 {
                return v[0];
            }
            let i = segment(x, xq).expect("2 points");
            let (x0, x1) = (x[i], x[i + 1]);
            let t = if x1 == x0 {
                0.0
            } else {
                ((xq - x0) / (x1 - x0)).clamp(0.0, 1.0)
            };
            v[i] + (v[i + 1] - v[i]) * t
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(parse_number("1k"), Some((1e3, 2)));
        assert_eq!(parse_number("1kHz"), Some((1e3, 4)));
        assert_eq!(parse_number("2.5Meg").map(|x| x.0), Some(2.5e6));
        assert_eq!(parse_number("1M").map(|x| x.0), Some(1e-3));
        assert_eq!(parse_number("3k4").map(|x| x.0), Some(3400.0));
        assert_eq!(parse_number("1.2345m").map(|x| x.0), Some(1.2345e-3));
        assert_eq!(parse_number("1e-3").map(|x| x.0), Some(1e-3));
        assert_eq!(parse_number("100n").map(|x| x.0), Some(100e-9));
        assert!((parse_number("0.1m").unwrap().0 - 1e-4).abs() < 1e-20);
    }

    #[test]
    fn parse_shapes() {
        let e = parse_expr("V(out)*I(R1)").unwrap();
        assert_eq!(
            e,
            Expr::Binary(
                BinaryOp::Mul,
                Box::new(Expr::Voltage("out".into(), None)),
                Box::new(Expr::Current("i".into(), "R1".into()))
            )
        );
        assert_eq!(
            parse_expr("V(a, b)").unwrap(),
            Expr::Voltage("a".into(), Some("b".into()))
        );
        assert_eq!(
            parse_expr("Ix(x1:a)").unwrap(),
            Expr::Current("ix".into(), "x1:a".into())
        );
        assert!(matches!(parse_expr("if(a>1,2,3)").unwrap(), Expr::Call(..)));
        assert!(matches!(parse_expr("im(V(x))").unwrap(), Expr::Call(..)));
        assert_eq!(
            parse_expr("{vmax*2}").unwrap(),
            parse_expr("vmax*2").unwrap()
        );
        assert!(parse_expr("1+").is_err());
    }

    struct Env {
        x: Vec<f64>,
        v: Vec<C>,
    }
    impl EvalEnv for Env {
        fn axis(&self) -> &[f64] {
            &self.x
        }
        fn complex(&self) -> bool {
            false
        }
        fn trace(&self, name: &str) -> Option<Vec<C>> {
            name.eq_ignore_ascii_case("V(out)").then(|| self.v.clone())
        }
        fn scalar(&self, name: &str) -> Option<C> {
            (name == "two").then_some(C::new(2.0, 0.0))
        }
    }

    #[test]
    fn evaluate() {
        let env = Env {
            x: vec![0.0, 1.0, 2.0],
            v: vec![C::new(1.0, 0.0), C::new(-2.0, 0.0), C::new(3.0, 0.0)],
        };
        let ev = |s: &str| eval(&parse_expr(s).unwrap(), &env).unwrap();
        assert_eq!(ev("two*3+1"), Value::Scalar(C::new(7.0, 0.0)));
        assert_eq!(ev("-2**2"), Value::Scalar(C::new(4.0, 0.0)));
        assert_eq!(
            ev("abs(V(out))")
                .series(3)
                .iter()
                .map(|c| c.re)
                .collect::<Vec<_>>(),
            vec![1.0, 2.0, 3.0]
        );
        assert_eq!(ev("V(out)-V(0)").at(1).re, -2.0);
        assert_eq!(ev("time*two").at(2).re, 4.0);
        assert_eq!(ev("1/0").at(0).re, 1e200);
        assert_eq!(ev("V(out)>0 ? 1 : 5").at(1).re, 5.0);
        assert_eq!(ev("1 ^ 1").at(0).re, 0.0); // XOR on real data
        assert_eq!(ev("d(time*3)").at(1).re, 3.0);
        // `d(name)` is the derivative unless a `.digital` vector `D(name)`
        // exists
        assert_eq!(ev("d(time)").at(1).re, 1.0);
    }
}
