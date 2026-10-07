//! Minimal compiled evaluator for behavioral expressions (B-sources,
//! `value={...}` on E/F/G/H, expression sources).
//!
//! The `tspice_expr::Expr` AST is compiled into a flat tape. Evaluation is a
//! forward sweep; the gradient with respect to the circuit dependencies
//! (node voltages, branch currents) is a reverse (adjoint) sweep over the
//! same tape, so there are no allocations per Newton iteration.
//!
//! This is a stop-gap until `tspice-expr` grows its own evaluator with
//! derivatives; the interface (`compile` + `eval`) is deliberately small.

use tspice_expr::{BinaryOp, Expr, UnaryOp};

#[derive(Debug, Clone, PartialEq)]
pub enum DepRef<'a> {
    /// Node voltage by name.
    Node(&'a str),
    /// Device current: (function name like `i`/`ic`, device name).
    Current(&'a str, &'a str),
    /// A free identifier (`x` in `Q=`/`Flux=` expressions).
    Ident(&'a str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Func {
    Abs,
    Sqrt,
    Exp,
    Ln,
    Log10,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Atan2,
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,
    Min,
    Max,
    Limit,
    If,
    U,
    Uramp,
    Sgn,
    Floor,
    Ceil,
    Int,
    Round,
    Hypot,
    Pow,
    Pwr,
    Pwrs,
    Table,
    Buf,
    Inv,
    Cbrt,
    Mod,
    Uplim,
    Dnlim,
    Rand,
}

/// Smooth upper limit `uplim(x, u, z)` (oracle, sim2/bsrc_limits): x up to
/// u-z, then an exponential approach to u: u - z*exp(-(x-u+z)/z).
/// `dnlim` is the mirror image. Returns (value, d/dx, d/du).
fn soft_uplim(x: f64, u: f64, z: f64) -> (f64, f64, f64) {
    let z = z.abs();
    if z == 0.0 {
        return if x < u { (x, 1.0, 0.0) } else { (u, 0.0, 1.0) };
    }
    let d = x - (u - z);
    if d <= 0.0 {
        (x, 1.0, 0.0)
    } else {
        let e = (-d / z).exp();
        (u - z * e, e, 1.0 - e)
    }
}

/// Deterministic pseudo-random number in [0,1) for an integer seed
/// (`rand(x)` uses the integer part of x).
fn hash_rand(x: f64) -> f64 {
    let mut v = (x.floor() as i64 as u64) ^ 0x9E37_79B9_7F4A_7C15;
    v ^= v >> 30;
    v = v.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    v ^= v >> 27;
    v = v.wrapping_mul(0x94D0_49BB_1331_11EB);
    v ^= v >> 31;
    (v >> 11) as f64 / (1u64 << 53) as f64
}

fn func_by_name(name: &str) -> Option<Func> {
    Some(match name {
        "abs" => Func::Abs,
        "sqrt" => Func::Sqrt,
        "exp" => Func::Exp,
        "ln" | "log" => Func::Ln,
        "log10" => Func::Log10,
        "sin" => Func::Sin,
        "cos" => Func::Cos,
        "tan" => Func::Tan,
        "asin" | "arcsin" => Func::Asin,
        "acos" | "arccos" => Func::Acos,
        "atan" | "arctan" => Func::Atan,
        "atan2" => Func::Atan2,
        "sinh" => Func::Sinh,
        "cosh" => Func::Cosh,
        "tanh" => Func::Tanh,
        "asinh" | "arcsinh" => Func::Asinh,
        "acosh" | "arccosh" => Func::Acosh,
        "atanh" | "arctanh" => Func::Atanh,
        "min" => Func::Min,
        "max" => Func::Max,
        "limit" => Func::Limit,
        "uplim" => Func::Uplim,
        "dnlim" => Func::Dnlim,
        "rand" | "random" => Func::Rand,
        "if" => Func::If,
        "u" => Func::U,
        "uramp" => Func::Uramp,
        "sgn" => Func::Sgn,
        "floor" => Func::Floor,
        "ceil" => Func::Ceil,
        "int" => Func::Int,
        "round" => Func::Round,
        "hypot" => Func::Hypot,
        "pow" => Func::Pow,
        "pwr" => Func::Pwr,
        "pwrs" => Func::Pwrs,
        "table" => Func::Table,
        "buf" => Func::Buf,
        "inv" => Func::Inv,
        "cbrt" => Func::Cbrt,
        "mod" => Func::Mod,
        _ => return None,
    })
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Const(f64),
    Dep(u32),
    Time,
    Temp,
    Neg(u32),
    Not(u32),
    Bin(BinaryOp, u32, u32),
    /// Function call: args are `args[start..start+n]`.
    Call(Func, u32, u32),
    Ternary(u32, u32, u32),
}

#[derive(Debug, Clone)]
pub struct CompiledExpr {
    ops: Vec<Op>,
    args: Vec<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct EvalEnv {
    pub time: f64,
    pub temp: f64,
}

/// Scratch buffers for evaluation.
#[derive(Debug, Clone, Default)]
pub struct Scratch {
    vals: Vec<f64>,
    adj: Vec<f64>,
}

#[inline]
fn truth(v: f64) -> bool {
    v > 0.5
}
#[inline]
fn b2f(b: bool) -> f64 {
    if b { 1.0 } else { 0.0 }
}

impl CompiledExpr {
    /// Compile; `resolve` maps circuit references to dependency slots.
    pub fn compile(
        e: &Expr,
        resolve: &mut dyn FnMut(&DepRef) -> Option<u32>,
    ) -> Result<Self, String> {
        let mut c = CompiledExpr {
            ops: Vec::new(),
            args: Vec::new(),
        };
        c.emit(e, resolve)?;
        Ok(c)
    }

    fn push(&mut self, op: Op) -> u32 {
        self.ops.push(op);
        (self.ops.len() - 1) as u32
    }

    fn emit(
        &mut self,
        e: &Expr,
        resolve: &mut dyn FnMut(&DepRef) -> Option<u32>,
    ) -> Result<u32, String> {
        Ok(match e {
            Expr::Num(v) => self.push(Op::Const(*v)),
            Expr::Ident(name) => match name.as_str() {
                "time" => self.push(Op::Time),
                "temp" => self.push(Op::Temp),
                "pi" => self.push(Op::Const(std::f64::consts::PI)),
                "e" => self.push(Op::Const(std::f64::consts::E)),
                "true" => self.push(Op::Const(1.0)),
                "false" => self.push(Op::Const(0.0)),
                "gmin" => self.push(Op::Const(1e-12)),
                _ if resolve(&DepRef::Ident(name)).is_some() => {
                    let d = resolve(&DepRef::Ident(name)).unwrap_or(0);
                    self.push(Op::Dep(d))
                }
                _ => {
                    return Err(format!(
                        "unknown identifier '{name}' in behavioral expression"
                    ));
                }
            },
            Expr::Voltage(a, b) => {
                let ia = self.node(a, resolve)?;
                match b {
                    Some(b) => {
                        let ib = self.node(b, resolve)?;
                        self.push(Op::Bin(BinaryOp::Sub, ia, ib))
                    }
                    None => ia,
                }
            }
            Expr::Current(f, dev) => match resolve(&DepRef::Current(f, dev)) {
                Some(d) => self.push(Op::Dep(d)),
                None => return Err(format!("cannot reference current {f}({dev})")),
            },
            Expr::Unary(op, a) => {
                let ia = self.emit(a, resolve)?;
                match op {
                    UnaryOp::Neg => self.push(Op::Neg(ia)),
                    UnaryOp::Plus => ia,
                    UnaryOp::Not => self.push(Op::Not(ia)),
                }
            }
            Expr::Binary(op, a, b) => {
                let ia = self.emit(a, resolve)?;
                let ib = self.emit(b, resolve)?;
                self.push(Op::Bin(*op, ia, ib))
            }
            Expr::Call(name, args) => {
                let lname = name.to_ascii_lowercase();
                if lname == "v" || lname == "i" {
                    return Err(format!("unresolved probe call {name}()"));
                }
                let f = func_by_name(&lname).ok_or_else(|| format!("unknown function '{name}'"))?;
                let mut ids = Vec::with_capacity(args.len());
                for a in args {
                    ids.push(self.emit(a, resolve)?);
                }
                let nreq = match f {
                    Func::Atan2 | Func::Hypot | Func::Pow | Func::Pwr | Func::Pwrs | Func::Mod => 2,
                    Func::Limit | Func::If | Func::Uplim | Func::Dnlim => 3,
                    Func::Min | Func::Max => 2,
                    Func::Table => 3,
                    _ => 1,
                };
                if ids.len() < nreq {
                    return Err(format!("{name}() needs at least {nreq} arguments"));
                }
                let start = self.args.len() as u32;
                self.args.extend_from_slice(&ids);
                self.push(Op::Call(f, start, ids.len() as u32))
            }
            Expr::Str(_) => return Err("string value in a numeric expression".into()),
            Expr::Ternary(c, a, b) => {
                let ic = self.emit(c, resolve)?;
                let ia = self.emit(a, resolve)?;
                let ib = self.emit(b, resolve)?;
                self.push(Op::Ternary(ic, ia, ib))
            }
        })
    }

    fn node(
        &mut self,
        n: &str,
        resolve: &mut dyn FnMut(&DepRef) -> Option<u32>,
    ) -> Result<u32, String> {
        if n == "0" || n.eq_ignore_ascii_case("gnd") {
            return Ok(self.push(Op::Const(0.0)));
        }
        match resolve(&DepRef::Node(n)) {
            Some(d) => Ok(self.push(Op::Dep(d))),
            None => Err(format!("unknown node '{n}' in expression")),
        }
    }

    /// True if the expression depends on time.
    pub fn uses_time(&self) -> bool {
        self.ops.iter().any(|o| matches!(o, Op::Time))
    }

    /// Value only.
    pub fn eval_value(&self, deps: &[f64], env: &EvalEnv) -> f64 {
        let mut s = Scratch::default();
        self.forward(deps, env, &mut s)
    }

    fn forward(&self, deps: &[f64], env: &EvalEnv, s: &mut Scratch) -> f64 {
        s.vals.clear();
        s.vals.resize(self.ops.len(), 0.0);
        for i in 0..self.ops.len() {
            let v = {
                let vals = &s.vals;
                let g = |k: u32| vals[k as usize];
                match self.ops[i] {
                    Op::Const(c) => c,
                    Op::Dep(d) => deps[d as usize],
                    Op::Time => env.time,
                    Op::Temp => env.temp,
                    Op::Neg(a) => -g(a),
                    Op::Not(a) => b2f(!truth(g(a))),
                    Op::Bin(op, a, b) => {
                        let (x, y) = (g(a), g(b));
                        match op {
                            BinaryOp::Add => x + y,
                            BinaryOp::Sub => x - y,
                            BinaryOp::Mul => x * y,
                            BinaryOp::Div => x / y,
                            BinaryOp::Pow => x.powf(y),
                            BinaryOp::Xor => b2f(truth(x) ^ truth(y)),
                            BinaryOp::Lt => b2f(x < y),
                            BinaryOp::Le => b2f(x <= y),
                            BinaryOp::Gt => b2f(x > y),
                            BinaryOp::Ge => b2f(x >= y),
                            BinaryOp::Eq => b2f(x == y),
                            BinaryOp::Ne => b2f(x != y),
                            BinaryOp::And => b2f(truth(x) && truth(y)),
                            BinaryOp::Or => b2f(truth(x) || truth(y)),
                            BinaryOp::Mod => x % y,
                        }
                    }
                    Op::Ternary(c, a, b) => {
                        if truth(g(c)) {
                            g(a)
                        } else {
                            g(b)
                        }
                    }
                    Op::Call(f, st, n) => {
                        let args = &self.args[st as usize..(st + n) as usize];
                        let x = g(args[0]);
                        call_value(f, x, args, vals)
                    }
                }
            };
            s.vals[i] = v;
        }
        *s.vals.last().unwrap_or(&0.0)
    }

    /// Value and gradient (`grad[d]` = ∂f/∂deps[d]; `grad` is overwritten).
    pub fn eval_grad(&self, deps: &[f64], env: &EvalEnv, s: &mut Scratch, grad: &mut [f64]) -> f64 {
        let value = self.forward(deps, env, s);
        for gv in grad.iter_mut() {
            *gv = 0.0;
        }
        let n = self.ops.len();
        if n == 0 {
            return value;
        }
        s.adj.clear();
        s.adj.resize(n, 0.0);
        s.adj[n - 1] = 1.0;
        for i in (0..n).rev() {
            let w = s.adj[i];
            if w == 0.0 {
                continue;
            }
            let vals = &s.vals;
            let adj = &mut s.adj;
            let g = |k: u32| vals[k as usize];
            match self.ops[i] {
                Op::Const(_) | Op::Time | Op::Temp | Op::Not(_) => {}
                Op::Dep(d) => grad[d as usize] += w,
                Op::Neg(a) => adj[a as usize] -= w,
                Op::Bin(op, a, b) => {
                    let (x, y) = (g(a), g(b));
                    let (da, db) = match op {
                        BinaryOp::Add => (1.0, 1.0),
                        BinaryOp::Sub => (1.0, -1.0),
                        BinaryOp::Mul => (y, x),
                        BinaryOp::Div => (1.0 / y, -x / (y * y)),
                        BinaryOp::Pow => pow_partials(x, y, vals[i]),
                        BinaryOp::Mod => (1.0, 0.0),
                        _ => (0.0, 0.0),
                    };
                    adj[a as usize] += w * da;
                    adj[b as usize] += w * db;
                }
                Op::Ternary(c, a, b) => {
                    if truth(g(c)) {
                        adj[a as usize] += w;
                    } else {
                        adj[b as usize] += w;
                    }
                }
                Op::Call(f, st, n) => {
                    let args = &self.args[st as usize..(st + n) as usize];
                    call_partials(f, args, vals, vals[i], w, adj);
                }
            }
        }
        value
    }
}

fn pow_partials(x: f64, y: f64, v: f64) -> (f64, f64) {
    let da = if y == 0.0 { 0.0 } else { y * x.powf(y - 1.0) };
    let db = if x > 0.0 { v * x.ln() } else { 0.0 };
    (fin(da), fin(db))
}

#[inline]
fn fin(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

fn table_value(x: f64, args: &[u32], vals: &[f64]) -> (f64, f64) {
    let pts: Vec<(f64, f64)> = args[1..]
        .chunks(2)
        .filter(|c| c.len() == 2)
        .map(|c| (vals[c[0] as usize], vals[c[1] as usize]))
        .collect();
    if pts.is_empty() {
        return (0.0, 0.0);
    }
    if x <= pts[0].0 {
        return (pts[0].1, 0.0);
    }
    for w in pts.windows(2) {
        if x <= w[1].0 {
            let dx = w[1].0 - w[0].0;
            if dx <= 0.0 {
                return (w[1].1, 0.0);
            }
            let s = (w[1].1 - w[0].1) / dx;
            return (w[0].1 + s * (x - w[0].0), s);
        }
    }
    (pts[pts.len() - 1].1, 0.0)
}

fn call_value(f: Func, x: f64, args: &[u32], vals: &[f64]) -> f64 {
    let arg = |k: usize| vals[args[k] as usize];
    match f {
        Func::Abs => x.abs(),
        Func::Sqrt => x.sqrt(),
        Func::Exp => x.exp(),
        Func::Ln => x.ln(),
        Func::Log10 => x.log10(),
        Func::Sin => x.sin(),
        Func::Cos => x.cos(),
        Func::Tan => x.tan(),
        Func::Asin => x.asin(),
        Func::Acos => x.acos(),
        Func::Atan => x.atan(),
        Func::Atan2 => x.atan2(arg(1)),
        Func::Sinh => x.sinh(),
        Func::Cosh => x.cosh(),
        Func::Tanh => x.tanh(),
        Func::Asinh => x.asinh(),
        Func::Acosh => x.acosh(),
        Func::Atanh => x.atanh(),
        Func::Min => args
            .iter()
            .map(|&a| vals[a as usize])
            .fold(f64::INFINITY, f64::min),
        Func::Max => args
            .iter()
            .map(|&a| vals[a as usize])
            .fold(f64::NEG_INFINITY, f64::max),
        Func::Limit => {
            let (a, b) = (arg(1), arg(2));
            let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
            x.clamp(lo, hi)
        }
        Func::Uplim => soft_uplim(x, arg(1), arg(2)).0,
        Func::Dnlim => -soft_uplim(-x, -arg(1), arg(2)).0,
        Func::Rand => hash_rand(x),
        Func::If => {
            if truth(x) {
                arg(1)
            } else {
                arg(2)
            }
        }
        Func::U => b2f(x > 0.0),
        Func::Uramp => x.max(0.0),
        Func::Sgn => {
            if x > 0.0 {
                1.0
            } else if x < 0.0 {
                -1.0
            } else {
                0.0
            }
        }
        Func::Floor => x.floor(),
        Func::Ceil => x.ceil(),
        Func::Int => x.trunc(),
        Func::Round => x.round(),
        Func::Hypot => x.hypot(arg(1)),
        Func::Pow => x.powf(arg(1)),
        Func::Pwr => x.abs().powf(arg(1)),
        Func::Pwrs => x.signum() * x.abs().powf(arg(1)),
        Func::Table => table_value(x, args, vals).0,
        Func::Buf => b2f(truth(x)),
        Func::Inv => b2f(!truth(x)),
        Func::Cbrt => x.cbrt(),
        Func::Mod => x % arg(1),
    }
}

fn call_partials(f: Func, args: &[u32], vals: &[f64], v: f64, w: f64, adj: &mut [f64]) {
    let a0 = args[0] as usize;
    let x = vals[a0];
    let mut d0 = |d: f64| adj[a0] += w * fin(d);
    match f {
        Func::Abs => d0(if x >= 0.0 { 1.0 } else { -1.0 }),
        Func::Sqrt => d0(0.5 / v),
        Func::Exp => d0(v),
        Func::Ln => d0(1.0 / x),
        Func::Log10 => d0(1.0 / (x * std::f64::consts::LN_10)),
        Func::Sin => d0(x.cos()),
        Func::Cos => d0(-x.sin()),
        Func::Tan => d0(1.0 + v * v),
        Func::Asin => d0(1.0 / (1.0 - x * x).sqrt()),
        Func::Acos => d0(-1.0 / (1.0 - x * x).sqrt()),
        Func::Atan => d0(1.0 / (1.0 + x * x)),
        Func::Sinh => d0(x.cosh()),
        Func::Cosh => d0(x.sinh()),
        Func::Tanh => d0(1.0 - v * v),
        Func::Asinh => d0(1.0 / (x * x + 1.0).sqrt()),
        Func::Acosh => d0(1.0 / (x * x - 1.0).sqrt()),
        Func::Atanh => d0(1.0 / (1.0 - x * x)),
        Func::Uramp => d0(if x > 0.0 { 1.0 } else { 0.0 }),
        Func::Cbrt => d0(if v != 0.0 { 1.0 / (3.0 * v * v) } else { 0.0 }),
        Func::Pwr | Func::Pwrs | Func::Pow => {
            let y = vals[args[1] as usize];
            let ax = x.abs();
            let (dx, dy) = match f {
                Func::Pow => pow_partials(x, y, v),
                _ => {
                    let dx = if y == 0.0 { 0.0 } else { y * ax.powf(y - 1.0) };
                    let dx = if f == Func::Pwr { dx * x.signum() } else { dx };
                    let dy = if ax > 0.0 { v * ax.ln() } else { 0.0 };
                    (dx, dy)
                }
            };
            adj[a0] += w * fin(dx);
            adj[args[1] as usize] += w * fin(dy);
        }
        Func::Atan2 => {
            let y = x;
            let xx = vals[args[1] as usize];
            let r2 = y * y + xx * xx;
            if r2 > 0.0 {
                adj[a0] += w * xx / r2;
                adj[args[1] as usize] -= w * y / r2;
            }
        }
        Func::Hypot => {
            let b = vals[args[1] as usize];
            if v > 0.0 {
                adj[a0] += w * x / v;
                adj[args[1] as usize] += w * b / v;
            }
        }
        Func::Min | Func::Max => {
            // derivative goes to the selected argument
            for &a in args {
                if vals[a as usize] == v {
                    adj[a as usize] += w;
                    break;
                }
            }
        }
        Func::Uplim | Func::Dnlim => {
            let (u, z) = (vals[args[1] as usize], vals[args[2] as usize]);
            let (_, dx, du) = if f == Func::Uplim {
                soft_uplim(x, u, z)
            } else {
                soft_uplim(-x, -u, z)
            };
            adj[a0] += w * dx;
            adj[args[1] as usize] += w * du;
        }
        Func::Rand => {}
        Func::Limit => {
            let (a, b) = (vals[args[1] as usize], vals[args[2] as usize]);
            let (lo, hi, ilo, ihi) = if a <= b {
                (a, b, args[1], args[2])
            } else {
                (b, a, args[2], args[1])
            };
            if x < lo {
                adj[ilo as usize] += w;
            } else if x > hi {
                adj[ihi as usize] += w;
            } else {
                adj[a0] += w;
            }
        }
        Func::If => {
            if truth(x) {
                adj[args[1] as usize] += w;
            } else {
                adj[args[2] as usize] += w;
            }
        }
        Func::Table => {
            let (_, s) = table_value(x, args, vals);
            adj[a0] += w * s;
        }
        Func::Mod => adj[a0] += w,
        Func::U
        | Func::Sgn
        | Func::Floor
        | Func::Ceil
        | Func::Int
        | Func::Round
        | Func::Buf
        | Func::Inv => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bx(e: Expr) -> Box<Expr> {
        Box::new(e)
    }

    #[test]
    fn gradient_matches_finite_difference() {
        // f = V(a)*V(b) + exp(V(a)/2) - tanh(V(b))
        let va = Expr::Voltage("a".into(), None);
        let vb = Expr::Voltage("b".into(), None);
        let e = Expr::Binary(
            BinaryOp::Sub,
            bx(Expr::Binary(
                BinaryOp::Add,
                bx(Expr::Binary(BinaryOp::Mul, bx(va.clone()), bx(vb.clone()))),
                bx(Expr::Call(
                    "exp".into(),
                    vec![Expr::Binary(BinaryOp::Div, bx(va), bx(Expr::Num(2.0)))],
                )),
            )),
            bx(Expr::Call("tanh".into(), vec![vb])),
        );
        let c = CompiledExpr::compile(&e, &mut |d| match d {
            DepRef::Node("a") => Some(0),
            DepRef::Node("b") => Some(1),
            _ => None,
        })
        .unwrap();
        let deps = [0.3, -0.7];
        let env = EvalEnv::default();
        let mut s = Scratch::default();
        let mut g = [0.0; 2];
        let v = c.eval_grad(&deps, &env, &mut s, &mut g);
        let f = |a: f64, b: f64| a * b + (a / 2.0).exp() - b.tanh();
        assert!((v - f(0.3, -0.7)).abs() < 1e-12);
        let h = 1e-6;
        let ga = (f(0.3 + h, -0.7) - f(0.3 - h, -0.7)) / (2.0 * h);
        let gb = (f(0.3, -0.7 + h) - f(0.3, -0.7 - h)) / (2.0 * h);
        assert!((g[0] - ga).abs() < 1e-7);
        assert!((g[1] - gb).abs() < 1e-7);
    }
}
