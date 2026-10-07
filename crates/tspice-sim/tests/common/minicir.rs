//! Minimal netlist reader for the simulator's conformance tests.
//!
//! This is *test scaffolding* only: it understands exactly the subset of the
//! LTspice dialect used in `conformance/circuits/sim/` so the tests simulate
//! the very same circuits the goldens were generated from. It will be
//! replaced by `tspice-netlist`'s real parser once that lands.

use std::collections::BTreeMap;

use tspice_expr::{BinaryOp, Expr, UnaryOp};
use tspice_netlist::circuit::*;

pub fn parse_number(s: &str) -> Option<f64> {
    let s = s.trim();
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let st = i;
    while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
        i += 1;
    }
    if i == st {
        return None;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let k = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > k {
            i = j;
        }
    }
    let mant: f64 = s[..i].parse().ok()?;
    let rest = s[i..].to_ascii_lowercase();
    let mult = if rest.starts_with("meg") {
        1e6
    } else if rest.starts_with("mil") {
        25.4e-6
    } else {
        match rest.chars().next() {
            Some('t') => 1e12,
            Some('g') => 1e9,
            Some('k') => 1e3,
            Some('m') => 1e-3,
            Some('u') | Some('µ') => 1e-6,
            Some('n') => 1e-9,
            Some('p') => 1e-12,
            Some('f') => 1e-15,
            _ => 1.0,
        }
    };
    Some(mant * mult)
}

// ----------------------------------------------------------- expressions

struct ExprParser<'a> {
    t: Vec<String>,
    i: usize,
    _s: &'a str,
}

fn tokenize(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch.is_ascii_digit() || (ch == '.' && i + 1 < c.len() && c[i + 1].is_ascii_digit())
        {
            let st = i;
            while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '.') {
                if (c[i] == 'e' || c[i] == 'E')
                    && i + 1 < c.len()
                    && (c[i + 1] == '-' || c[i + 1] == '+')
                {
                    i += 2;
                    continue;
                }
                i += 1;
            }
            out.push(c[st..i].iter().collect());
        } else if ch.is_alphabetic() || ch == '_' {
            let st = i;
            while i < c.len()
                && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == ':' || c[i] == '#')
            {
                i += 1;
            }
            out.push(c[st..i].iter().collect());
        } else {
            let two: String = c[i..(i + 2).min(c.len())].iter().collect();
            if ["**", "<=", ">=", "==", "!=", "<>"].contains(&two.as_str()) {
                out.push(two);
                i += 2;
            } else {
                out.push(ch.to_string());
                i += 1;
            }
        }
    }
    out
}

impl ExprParser<'_> {
    fn peek(&self) -> Option<&str> {
        self.t.get(self.i).map(|s| s.as_str())
    }
    fn next(&mut self) -> Option<String> {
        let t = self.t.get(self.i).cloned();
        self.i += 1;
        t
    }
    fn expect(&mut self, s: &str) {
        let n = self.next();
        assert_eq!(n.as_deref(), Some(s), "expected {s}");
    }
    fn ternary(&mut self) -> Expr {
        let c = self.binary(0);
        if self.peek() == Some("?") {
            self.next();
            let a = self.ternary();
            self.expect(":");
            let b = self.ternary();
            return Expr::Ternary(Box::new(c), Box::new(a), Box::new(b));
        }
        c
    }
    fn binop(tok: &str) -> Option<(u8, BinaryOp, bool)> {
        // (precedence, op, right-assoc)
        Some(match tok {
            "&" => (1, BinaryOp::And, false),
            "|" => (1, BinaryOp::Or, false),
            "^" => (1, BinaryOp::Xor, false),
            "<" => (2, BinaryOp::Lt, false),
            "<=" => (2, BinaryOp::Le, false),
            ">" => (2, BinaryOp::Gt, false),
            ">=" => (2, BinaryOp::Ge, false),
            "==" => (2, BinaryOp::Eq, false),
            "!=" | "<>" => (2, BinaryOp::Ne, false),
            "+" => (3, BinaryOp::Add, false),
            "-" => (3, BinaryOp::Sub, false),
            "*" => (4, BinaryOp::Mul, false),
            "/" => (4, BinaryOp::Div, false),
            "%" => (4, BinaryOp::Mod, false),
            "**" => (5, BinaryOp::Pow, true),
            _ => return None,
        })
    }
    fn binary(&mut self, min: u8) -> Expr {
        let mut lhs = self.unary();
        while let Some((p, op, right)) = self.peek().and_then(Self::binop) {
            if p < min || p == 0 {
                break;
            }
            self.next();
            let rhs = self.binary(if right { p } else { p + 1 });
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        lhs
    }
    fn unary(&mut self) -> Expr {
        match self.peek() {
            Some("-") => {
                self.next();
                Expr::Unary(UnaryOp::Neg, Box::new(self.unary()))
            }
            Some("+") => {
                self.next();
                self.unary()
            }
            Some("!") => {
                self.next();
                Expr::Unary(UnaryOp::Not, Box::new(self.unary()))
            }
            _ => self.primary(),
        }
    }
    fn primary(&mut self) -> Expr {
        let t = self.next().expect("unexpected end of expression");
        if t == "(" {
            let e = self.ternary();
            self.expect(")");
            return e;
        }
        if let Some(v) = parse_number(&t) {
            return Expr::Num(v);
        }
        let lt = t.to_ascii_lowercase();
        if self.peek() == Some("(") {
            self.next();
            let mut args = Vec::new();
            if self.peek() != Some(")") {
                loop {
                    args.push(self.ternary());
                    if self.peek() == Some(",") {
                        self.next();
                    } else {
                        break;
                    }
                }
            }
            self.expect(")");
            let ident = |e: &Expr| match e {
                Expr::Ident(s) => s.clone(),
                Expr::Num(v) => format!("{v}"),
                other => panic!("bad probe arg {other:?}"),
            };
            if lt == "v" {
                let a = ident(&args[0]);
                let b = args.get(1).map(ident);
                return Expr::Voltage(a, b);
            }
            if lt.starts_with('i') && lt.len() <= 2 && args.len() == 1 {
                if let Expr::Ident(d) = &args[0] {
                    return Expr::Current(lt, d.clone());
                }
            }
            return Expr::Call(lt, args);
        }
        Expr::Ident(lt)
    }
}

pub fn parse_expr(s: &str) -> Expr {
    let mut p = ExprParser {
        t: tokenize(s),
        i: 0,
        _s: s,
    };
    let e = p.ternary();
    assert!(p.i >= p.t.len(), "trailing tokens in expression '{s}'");
    e
}

// ----------------------------------------------------------- netlist

fn split_tokens(line: &str) -> Vec<String> {
    // whitespace tokens; keep `{...}` and `(...)` groups; split `key=value`
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    for ch in line.chars() {
        match ch {
            '{' | '(' => {
                depth += 1;
                cur.push(ch);
            }
            '}' | ')' => {
                depth -= 1;
                cur.push(ch);
            }
            c if c.is_whitespace() && depth == 0 => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            ',' if depth == 0 => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    // join "a = b" into "a=b"
    let mut j: Vec<String> = Vec::new();
    let mut i = 0;
    while i < out.len() {
        if out[i] == "=" && !j.is_empty() && i + 1 < out.len() {
            let last = j.pop().unwrap();
            j.push(format!("{last}={}", out[i + 1]));
            i += 2;
        } else if out[i].ends_with('=') && i + 1 < out.len() {
            j.push(format!("{}{}", out[i], out[i + 1]));
            i += 2;
        } else {
            j.push(out[i].clone());
            i += 1;
        }
    }
    j
}

fn numbers_in(s: &str) -> Vec<f64> {
    let inner = s.trim_start_matches(|c: char| c.is_alphabetic()).trim();
    let inner = inner.trim_start_matches('(').trim_end_matches(')');
    inner
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|t| !t.is_empty())
        .map(|t| parse_number(t).unwrap_or_else(|| panic!("bad number '{t}'")))
        .collect()
}

fn value(s: &str) -> Value {
    let s = s.trim();
    if s.starts_with('{') && s.ends_with('}') {
        Value::Expr(parse_expr(&s[1..s.len() - 1]))
    } else if let Some(v) = parse_number(s) {
        Value::Num(v)
    } else {
        Value::Expr(parse_expr(s))
    }
}

enum Value {
    Num(f64),
    Expr(Expr),
}

pub struct Parsed {
    pub circuit: FlatCircuit,
    pub analysis: Analysis,
}

pub fn parse(text: &str) -> Parsed {
    let mut lines: Vec<String> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        if i == 0 {
            lines.push(raw.to_string());
            continue;
        }
        let l = raw.split(';').next().unwrap_or("").trim_end();
        let lt = l.trim_start();
        if lt.starts_with('*') || lt.is_empty() {
            continue;
        }
        if let Some(rest) = lt.strip_prefix('+') {
            let last = lines.last_mut().unwrap();
            last.push(' ');
            last.push_str(rest);
        } else {
            lines.push(lt.to_string());
        }
    }
    let mut c = FlatCircuit {
        title: lines[0].clone(),
        nodes: vec!["0".into()],
        options: Options::default(),
        temp: 27.0,
        ..Default::default()
    };
    let mut node_ix: BTreeMap<String, NodeId> = BTreeMap::new();
    node_ix.insert("0".into(), 0);
    node_ix.insert("gnd".into(), 0);
    let mut node = |c: &mut FlatCircuit, n: &str| -> NodeId {
        let k = n.to_lowercase();
        if let Some(&i) = node_ix.get(&k) {
            return i;
        }
        let i = c.nodes.len() as NodeId;
        c.nodes.push(k.clone());
        node_ix.insert(k, i);
        i
    };
    let mut analysis = Analysis::Op;
    let mut pending_ics: Vec<(String, f64)> = Vec::new();
    // .model cards first so element lines can tell models from nodes
    let mut ordered: Vec<&String> = lines[1..]
        .iter()
        .filter(|l| l.to_lowercase().starts_with(".model"))
        .collect();
    ordered.extend(
        lines[1..]
            .iter()
            .filter(|l| !l.to_lowercase().starts_with(".model")),
    );
    for line in ordered {
        let toks = split_tokens(line);
        if toks.is_empty() {
            continue;
        }
        let head = toks[0].to_lowercase();
        if head.starts_with('.') {
            match head.as_str() {
                ".end" => break,
                ".model" => {
                    let name = toks[1].to_lowercase();
                    let mut kind = toks[2].to_lowercase();
                    let mut params = BTreeMap::new();
                    let mut text = BTreeMap::new();
                    let mut rest: Vec<String> = toks[3..].to_vec();
                    if let Some(p) = kind.find('(') {
                        let inner = kind[p..].to_string();
                        kind = kind[..p].to_string();
                        rest.insert(0, inner);
                    }
                    let mut flat = Vec::new();
                    for r in rest {
                        let r = r.trim_start_matches('(').trim_end_matches(')').to_string();
                        flat.extend(split_tokens(&r));
                    }
                    for t in flat {
                        if let Some((k, v)) = t.split_once('=') {
                            match parse_number(v) {
                                Some(x) => {
                                    params.insert(k.to_lowercase(), x);
                                }
                                None => {
                                    text.insert(k.to_lowercase(), v.to_string());
                                }
                            }
                        } else if !t.is_empty() {
                            params.insert(t.to_lowercase(), 1.0);
                        }
                    }
                    c.models.insert(
                        name.clone(),
                        Model {
                            name,
                            kind,
                            params,
                            text,
                        },
                    );
                }
                ".tran" => {
                    let mut nums = Vec::new();
                    let mut uic = false;
                    for t in &toks[1..] {
                        if t.eq_ignore_ascii_case("uic") {
                            uic = true;
                        } else if let Some(v) = parse_number(t) {
                            nums.push(v);
                        }
                    }
                    let (tstep, tstop, tstart, tmax) = match nums.len() {
                        1 => (0.0, nums[0], 0.0, None),
                        2 => (nums[0], nums[1], 0.0, None),
                        3 => (nums[0], nums[1], nums[2], None),
                        _ => (nums[0], nums[1], nums[2], Some(nums[3])),
                    };
                    analysis = Analysis::Tran {
                        tstep,
                        tstop,
                        tstart,
                        tmaxstep: tmax,
                        uic,
                        startup: false,
                        steady: false,
                    };
                }
                ".ac" => {
                    let kind = toks[1].to_lowercase();
                    let n: Vec<f64> = toks[2..].iter().map(|t| parse_number(t).unwrap()).collect();
                    let sweep = match kind.as_str() {
                        "dec" => Sweep::Dec {
                            points: n[0],
                            start: n[1],
                            stop: n[2],
                        },
                        "oct" => Sweep::Oct {
                            points: n[0],
                            start: n[1],
                            stop: n[2],
                        },
                        "lin" => Sweep::Lin {
                            step: n[0],
                            start: n[1],
                            stop: n[2],
                        },
                        "list" => Sweep::List(n),
                        _ => panic!("bad .ac"),
                    };
                    analysis = Analysis::Ac { sweep };
                }
                ".dc" => {
                    let mut sweeps = Vec::new();
                    let mut i = 1;
                    while i + 4 <= toks.len() {
                        let src = toks[i].to_lowercase();
                        let a = parse_number(&toks[i + 1]).unwrap();
                        let b = parse_number(&toks[i + 2]).unwrap();
                        let s = parse_number(&toks[i + 3]).unwrap();
                        sweeps.push(DcSweep {
                            source: src,
                            sweep: Sweep::Lin {
                                start: a,
                                stop: b,
                                step: s,
                            },
                        });
                        i += 4;
                    }
                    analysis = Analysis::Dc { sweeps };
                }
                ".op" => analysis = Analysis::Op,
                ".tf" => {
                    let out = toks[1].to_lowercase();
                    let inner = out
                        .trim_start_matches(|ch: char| ch != '(')
                        .trim_matches(|ch| ch == '(' || ch == ')');
                    let output = if out.starts_with('v') {
                        let mut it = inner.split(',');
                        let a = node(&mut c, it.next().unwrap());
                        let b = it.next().map(|n| node(&mut c, n)).unwrap_or(0);
                        OutputVar::Voltage(a, b)
                    } else {
                        OutputVar::Current(inner.to_string())
                    };
                    analysis = Analysis::Tf {
                        output,
                        input_source: toks[2].to_lowercase(),
                    };
                }
                ".ic" => {
                    for t in &toks[1..] {
                        let (k, v) = t.split_once('=').unwrap();
                        let v = parse_number(v).unwrap();
                        let kl = k.to_lowercase();
                        let inner = kl[2..kl.len() - 1].to_string();
                        if kl.starts_with("v(") {
                            let n = node(&mut c, &inner);
                            c.ics.push(InitialCondition::NodeVoltage(n, v));
                        } else {
                            pending_ics.push((inner, v));
                        }
                    }
                }
                ".temp" => c.temp = parse_number(&toks[1]).unwrap(),
                ".options" | ".option" | ".opt" => {
                    for t in &toks[1..] {
                        let (k, v) = t
                            .split_once('=')
                            .map(|(a, b)| (a, Some(b)))
                            .unwrap_or((t, None));
                        let k = k.to_lowercase();
                        let num = v.and_then(parse_number);
                        let o = &mut c.options;
                        match (k.as_str(), num) {
                            ("reltol", Some(x)) => o.reltol = x,
                            ("abstol", Some(x)) => o.abstol = x,
                            ("vntol", Some(x)) => o.vntol = x,
                            ("gmin", Some(x)) => o.gmin = x,
                            ("trtol", Some(x)) => o.trtol = x,
                            ("maxstep", Some(x)) => o.maxstep = Some(x),
                            ("method", _) => {
                                o.method = match v.unwrap_or("").to_lowercase().as_str() {
                                    "gear" => IntegrationMethod::Gear,
                                    "modtrap" => IntegrationMethod::ModTrap,
                                    _ => IntegrationMethod::Trap,
                                }
                            }
                            ("numdgt", Some(x)) => o.numdgt = x as u32,
                            ("thev_induc", x) => o.thev_induc = x.unwrap_or(1.0) != 0.0,
                            (_, _) => {
                                o.other.insert(k, v.unwrap_or("").to_string());
                            }
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        let name = head.clone();
        let letter = name.chars().next().unwrap();
        let mut e = Element {
            name: name.clone(),
            kind: ElementKind::Resistor,
            nodes: vec![],
            model: None,
            params: BTreeMap::new(),
            exprs: BTreeMap::new(),
            flags: vec![],
            source: None,
            ac: None,
            control: None,
            extra: vec![],
        };
        let rest = &toks[1..];
        let kv = |e: &mut Element, t: &str| -> bool {
            if let Some((k, v)) = t.split_once('=') {
                let k = k.to_lowercase();
                match value(v) {
                    Value::Num(x) => {
                        e.params.insert(k, x);
                    }
                    Value::Expr(x) => {
                        e.exprs.insert(k, x);
                    }
                }
                true
            } else {
                false
            }
        };
        match letter {
            'r' | 'c' | 'l' => {
                e.kind = match letter {
                    'r' => ElementKind::Resistor,
                    'c' => ElementKind::Capacitor,
                    _ => ElementKind::Inductor,
                };
                e.nodes = vec![node(&mut c, &rest[0]), node(&mut c, &rest[1])];
                let key = letter.to_string();
                for t in &rest[2..] {
                    if !kv(&mut e, t) {
                        match value(t) {
                            Value::Num(x) => {
                                e.params.insert(key.clone(), x);
                            }
                            Value::Expr(x) => {
                                e.exprs.insert(key.clone(), x);
                            }
                        }
                    }
                }
            }
            'k' => {
                e.kind = ElementKind::MutualInductance;
                let n = rest.len();
                e.extra = rest[..n - 1].iter().map(|s| s.to_lowercase()).collect();
                e.params
                    .insert("k".into(), parse_number(&rest[n - 1]).unwrap());
            }
            'v' | 'i' => {
                e.kind = if letter == 'v' {
                    ElementKind::VoltageSource
                } else {
                    ElementKind::CurrentSource
                };
                e.nodes = vec![node(&mut c, &rest[0]), node(&mut c, &rest[1])];
                let mut i = 2;
                while i < rest.len() {
                    let t = &rest[i];
                    let tl = t.to_lowercase();
                    if tl == "dc" {
                        e.source = Some(SourceSpec::Dc(parse_number(&rest[i + 1]).unwrap()));
                        i += 2;
                    } else if tl == "ac" {
                        let mag = parse_number(&rest[i + 1]).unwrap();
                        let mut ph = 0.0;
                        i += 2;
                        if i < rest.len()
                            && let Some(p) = parse_number(&rest[i])
                        {
                            ph = p;
                            i += 1;
                        }
                        e.ac = Some(AcSpec { mag, phase_deg: ph });
                    } else if tl.starts_with("pulse") {
                        let n = numbers_in(t);
                        let g = |k: usize| n.get(k).copied().unwrap_or(0.0);
                        e.source = Some(SourceSpec::Pulse {
                            v1: g(0),
                            v2: g(1),
                            td: g(2),
                            tr: g(3),
                            tf: g(4),
                            ton: g(5),
                            tper: g(6),
                            ncycles: n.get(7).copied(),
                        });
                        i += 1;
                    } else if tl.starts_with("sin") {
                        let n = numbers_in(t);
                        let g = |k: usize| n.get(k).copied().unwrap_or(0.0);
                        e.source = Some(SourceSpec::Sin {
                            voff: g(0),
                            vamp: g(1),
                            freq: g(2),
                            td: g(3),
                            theta: g(4),
                            phi: g(5),
                            ncycles: n.get(6).copied(),
                        });
                        i += 1;
                    } else if tl.starts_with("exp") {
                        let n = numbers_in(t);
                        let g = |k: usize| n.get(k).copied().unwrap_or(0.0);
                        e.source = Some(SourceSpec::Exp {
                            v1: g(0),
                            v2: g(1),
                            td1: g(2),
                            tau1: g(3),
                            td2: g(4),
                            tau2: g(5),
                        });
                        i += 1;
                    } else if tl.starts_with("pwl") {
                        let n = numbers_in(t);
                        e.source = Some(SourceSpec::Pwl {
                            points: n.chunks(2).map(|p| (p[0], p[1])).collect(),
                        });
                        i += 1;
                    } else if kv(&mut e, t) {
                        i += 1;
                    } else if let Some(v) = parse_number(t) {
                        e.source = Some(SourceSpec::Dc(v));
                        i += 1;
                    } else {
                        panic!("bad source token {t}");
                    }
                }
            }
            'e' | 'g' => {
                e.kind = if letter == 'e' {
                    ElementKind::Vcvs
                } else {
                    ElementKind::Vccs
                };
                e.nodes = vec![node(&mut c, &rest[0]), node(&mut c, &rest[1])];
                if rest[2].to_lowercase().starts_with("value=") {
                    kv(&mut e, &rest[2]);
                } else {
                    e.nodes.push(node(&mut c, &rest[2]));
                    e.nodes.push(node(&mut c, &rest[3]));
                    e.params
                        .insert("gain".into(), parse_number(&rest[4]).unwrap());
                }
            }
            'f' | 'h' => {
                e.kind = if letter == 'f' {
                    ElementKind::Cccs
                } else {
                    ElementKind::Ccvs
                };
                e.nodes = vec![node(&mut c, &rest[0]), node(&mut c, &rest[1])];
                e.control = Some(rest[2].to_lowercase());
                e.params
                    .insert("gain".into(), parse_number(&rest[3]).unwrap());
            }
            'b' => {
                e.kind = ElementKind::Behavioral;
                e.nodes = vec![node(&mut c, &rest[0]), node(&mut c, &rest[1])];
                for t in &rest[2..] {
                    let (k, v) = t.split_once('=').unwrap();
                    let v = v.trim();
                    let v = v
                        .strip_prefix('{')
                        .and_then(|v| v.strip_suffix('}'))
                        .unwrap_or(v);
                    e.exprs.insert(k.to_lowercase(), parse_expr(v));
                }
            }
            'd' | 'q' | 'j' | 'm' | 's' | 'w' => {
                e.kind = match letter {
                    'd' => ElementKind::Diode,
                    'q' => ElementKind::Bjt,
                    'j' => ElementKind::Jfet,
                    'm' => ElementKind::Mosfet,
                    's' => ElementKind::VSwitch,
                    _ => ElementKind::ISwitch,
                };
                // nodes until a token that names a model
                let mut i = 0;
                if letter == 'w' {
                    e.nodes = vec![node(&mut c, &rest[0]), node(&mut c, &rest[1])];
                    e.control = Some(rest[2].to_lowercase());
                    i = 3;
                } else {
                    while i < rest.len() && !c.models.contains_key(&rest[i].to_lowercase()) {
                        let n = node(&mut c, &rest[i]);
                        e.nodes.push(n);
                        i += 1;
                    }
                }
                e.model = Some(rest[i].to_lowercase());
                for t in &rest[i + 1..] {
                    if !kv(&mut e, t) {
                        if let Some(v) = parse_number(t) {
                            e.params.insert("area".into(), v);
                        } else {
                            e.flags.push(t.to_lowercase());
                        }
                    }
                }
            }
            _ => panic!("unsupported element {name}"),
        }
        c.elements.push(e);
    }
    for (n, v) in pending_ics {
        c.ics.push(InitialCondition::InductorCurrent(n, v));
    }
    c.analyses.push(analysis.clone());
    Parsed {
        circuit: c,
        analysis,
    }
}
