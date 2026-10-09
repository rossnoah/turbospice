//! Compiled evaluator for behavioral expressions (B-sources, `value={...}`
//! on E/F/G/H, expression sources, `Q=`/`Flux=`).
//!
//! The `tspice_expr::Expr` AST is compiled into a flat tape. Evaluation is a
//! forward sweep; the gradient with respect to the circuit dependencies
//! (node voltages, branch currents) is a reverse (adjoint) sweep over the
//! same tape. The AC small-signal gradient is the same reverse sweep in
//! complex arithmetic, so that `ddt()`, `idt()` and `delay()` linearize to
//! `jω`, `1/jω` and `exp(-jωT)` (oracle, see below).
//!
//! Time-dependent functions keep their history in [`Scratch`] (one per
//! device), updated by [`CompiledExpr::accept`] after every accepted time
//! point. Their semantics follow black-box oracle runs (re/docs/spec/
//! oracle-answers.md OQ-E16 and answers.md "Behavioral functions"):
//!
//! * `ddt(x)`: backward difference `(x - x_prev)/h`; 0 at the operating point.
//! * `idt(x[,ic[,reset]])` / `sdt`: trapezoidal integral starting at `ic`;
//!   while `reset` is true the output is held at `ic`. OP value: `ic`.
//! * `idtmod(x[,ic[,m[,o]]])`: `o + ((ic + ∫x) mod m)`.
//! * `delay(x,td[,tmax])` / `absdelay`: `x(t-td)` interpolated from the
//!   accepted history; 0 for `t < td`; identity at the operating point.
//! * `smallsig()`: 1 during `.ac`/`.noise` (their operating point included);
//!   `noise()`: 1 during `.noise`.

use num_complex::Complex64;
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
    Square,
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
    Random,
    White,
    XorF,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DynKind {
    Ddt,
    Idt,
    IdtMod,
    Delay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flag {
    SmallSig,
    Noise,
}

fn func_by_name(name: &str) -> Option<Func> {
    Some(match name {
        "abs" | "fabs" => Func::Abs,
        "sqrt" => Func::Sqrt,
        "square" => Func::Square,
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
        "rand" => Func::Rand,
        "random" => Func::Random,
        "white" => Func::White,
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
        "xor" => Func::XorF,
        _ => return None,
    })
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Const(f64),
    Dep(u32),
    Time,
    Temp,
    Flag(Flag),
    Neg(u32),
    Not(u32),
    Bin(BinaryOp, u32, u32),
    /// Function call: args are `args[start..start+n]`.
    Call(Func, u32, u32),
    Ternary(u32, u32, u32),
    /// Time-dependent function: (kind, args start, n args, history slot).
    Dyn(DynKind, u32, u32, u32),
}

#[derive(Debug, Clone)]
pub struct CompiledExpr {
    ops: Vec<Op>,
    args: Vec<u32>,
    n_dyn: usize,
}

/// Evaluation environment.
#[derive(Debug, Clone, Default)]
pub struct EvalEnv {
    pub time: f64,
    pub temp: f64,
    /// Current transient step; 0 at an operating point / DC sweep.
    pub h: f64,
    /// `smallsig()` (an `.ac` or `.noise` analysis is being done).
    pub smallsig: bool,
    /// `noise()` (a `.noise` analysis is being done).
    pub noise: bool,
}

/// History of one time-dependent function call site.
#[derive(Debug, Clone, Default)]
struct DynSlot {
    started: bool,
    /// Argument / output at the last accepted point.
    prev_x: f64,
    prev_y: f64,
    prev_t: f64,
    /// Argument / output at the point being computed.
    cur_x: f64,
    cur_y: f64,
    /// `delay()`: accepted (t, x) history.
    hist: std::collections::VecDeque<(f64, f64)>,
    /// `delay()`: largest delay seen (history trimming).
    td_max: f64,
}

/// Scratch buffers and time-function history for evaluation (one per device).
#[derive(Debug, Clone, Default)]
pub struct Scratch {
    vals: Vec<f64>,
    adj: Vec<f64>,
    cadj: Vec<Complex64>,
    /// Partial of op i wrt its first argument (time functions only).
    aux: Vec<f64>,
    parts: Vec<(u32, f64)>,
    dynst: Vec<DynSlot>,
}

/// LTspice Boolean conversion: true at 0.5 and above (oracle,
/// coverage/directives/expr_bsrc_half: `buf(0.5)`=1, `!0.5`=0).
#[inline]
fn truth(v: f64) -> bool {
    v >= 0.5
}
#[inline]
fn b2f(b: bool) -> f64 {
    if b { 1.0 } else { 0.0 }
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

impl CompiledExpr {
    /// Compile; `resolve` maps circuit references to dependency slots.
    pub fn compile(
        e: &Expr,
        resolve: &mut dyn FnMut(&DepRef) -> Option<u32>,
    ) -> Result<Self, String> {
        let mut c = CompiledExpr {
            ops: Vec::new(),
            args: Vec::new(),
            n_dyn: 0,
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
                match lname.as_str() {
                    "smallsig" => return Ok(self.push(Op::Flag(Flag::SmallSig))),
                    "noise" => return Ok(self.push(Op::Flag(Flag::Noise))),
                    // mc() of circuit quantities: nominal value (the netlist
                    // draws mc() of constants once)
                    "mc" if args.len() == 2 => return self.emit(&args[0], resolve),
                    _ => {}
                }
                let dynk = match lname.as_str() {
                    "ddt" => Some((DynKind::Ddt, 1)),
                    "idt" | "sdt" => Some((DynKind::Idt, 1)),
                    "idtmod" => Some((DynKind::IdtMod, 1)),
                    "delay" | "absdelay" => Some((DynKind::Delay, 2)),
                    _ => None,
                };
                let f = if dynk.is_none() {
                    Some(func_by_name(&lname).ok_or_else(|| format!("unknown function '{name}'"))?)
                } else {
                    None
                };
                let mut ids = Vec::with_capacity(args.len());
                for a in args {
                    ids.push(self.emit(a, resolve)?);
                }
                let nreq = match (f, dynk) {
                    (_, Some((_, n))) => n,
                    (Some(Func::Atan2 | Func::Hypot | Func::Pow | Func::Pwr), _) => 2,
                    (Some(Func::Pwrs | Func::Mod | Func::XorF), _) => 2,
                    (Some(Func::Limit | Func::If | Func::Uplim | Func::Dnlim), _) => 3,
                    (Some(Func::Min | Func::Max), _) => 2,
                    (Some(Func::Table), _) => 3,
                    _ => 1,
                };
                if ids.len() < nreq {
                    return Err(format!("{name}() needs at least {nreq} arguments"));
                }
                let start = self.args.len() as u32;
                self.args.extend_from_slice(&ids);
                match (f, dynk) {
                    (_, Some((k, _))) => {
                        let slot = self.n_dyn as u32;
                        self.n_dyn += 1;
                        self.push(Op::Dyn(k, start, ids.len() as u32, slot))
                    }
                    (Some(f), None) => self.push(Op::Call(f, start, ids.len() as u32)),
                    (None, None) => unreachable!(),
                }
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
        self.ops.iter().any(|o| matches!(o, Op::Time | Op::Dyn(..)))
    }

    /// True if the expression contains time functions (ddt, idt, delay...).
    pub fn has_dynamic(&self) -> bool {
        self.n_dyn > 0
    }

    /// Value only.
    pub fn eval_value(&self, deps: &[f64], env: &EvalEnv) -> f64 {
        let mut s = Scratch::default();
        self.forward(deps, env, &mut s)
    }

    /// Value only, keeping the time-function history in `s`.
    pub fn eval_value_with(&self, deps: &[f64], env: &EvalEnv, s: &mut Scratch) -> f64 {
        self.forward(deps, env, s)
    }

    /// Commit the point just computed as accepted at `time` (time-function
    /// history). Call after every accepted transient point.
    pub fn accept(&self, s: &mut Scratch, time: f64) {
        for (k, d) in s.dynst.iter_mut().enumerate() {
            if !d.started {
                continue;
            }
            d.prev_x = d.cur_x;
            d.prev_y = d.cur_y;
            d.prev_t = time;
            let is_delay = self
                .ops
                .iter()
                .any(|o| matches!(o, Op::Dyn(DynKind::Delay, _, _, sl) if *sl as usize == k));
            if is_delay {
                d.hist.push_back((time, d.cur_x));
                let keep = time - 1.5 * d.td_max.max(0.0) - 1e-15;
                while d.hist.len() > 2 && d.hist[1].0 < keep {
                    d.hist.pop_front();
                }
            }
        }
    }

    /// Restart the time-function history (a new transient analysis).
    pub fn reset_history(&self, s: &mut Scratch) {
        s.dynst.clear();
    }

    fn forward(&self, deps: &[f64], env: &EvalEnv, s: &mut Scratch) -> f64 {
        s.vals.clear();
        s.vals.resize(self.ops.len(), 0.0);
        if self.n_dyn > 0 {
            s.aux.clear();
            s.aux.resize(self.ops.len(), 0.0);
            if s.dynst.len() < self.n_dyn {
                s.dynst.resize_with(self.n_dyn, DynSlot::default);
            }
        }
        for i in 0..self.ops.len() {
            let v = {
                let vals = &s.vals;
                let g = |k: u32| vals[k as usize];
                match self.ops[i] {
                    Op::Const(c) => c,
                    Op::Dep(d) => deps[d as usize],
                    Op::Time => env.time,
                    Op::Temp => env.temp,
                    Op::Flag(Flag::SmallSig) => b2f(env.smallsig),
                    Op::Flag(Flag::Noise) => b2f(env.noise),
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
                    Op::Dyn(k, st, n, slot) => {
                        let args = &self.args[st as usize..(st + n) as usize];
                        let mut a = [0.0f64; 4];
                        let m = args.len().min(4);
                        for j in 0..m {
                            a[j] = vals[args[j] as usize];
                        }
                        let (v, part) = dyn_value(k, &a[..m], env, &mut s.dynst[slot as usize]);
                        s.aux[i] = part;
                        v
                    }
                }
            };
            s.vals[i] = v;
        }
        *s.vals.last().unwrap_or(&0.0)
    }

    /// Local partials of op `i` wrt its operands, into `s.parts`.
    fn partials(&self, i: usize, s: &mut Scratch) {
        s.parts.clear();
        let vals = &s.vals;
        let g = |k: u32| vals[k as usize];
        match self.ops[i] {
            Op::Const(_) | Op::Time | Op::Temp | Op::Not(_) | Op::Flag(_) | Op::Dep(_) => {}
            Op::Neg(a) => s.parts.push((a, -1.0)),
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
                s.parts.push((a, da));
                s.parts.push((b, db));
            }
            Op::Ternary(c, a, b) => {
                if truth(g(c)) {
                    s.parts.push((a, 1.0));
                } else {
                    s.parts.push((b, 1.0));
                }
            }
            Op::Call(f, st, n) => {
                let args = &self.args[st as usize..(st + n) as usize];
                call_partials(f, args, vals, vals[i], &mut s.parts);
            }
            Op::Dyn(_, st, _, _) => {
                let a0 = self.args[st as usize];
                s.parts.push((a0, s.aux[i]));
            }
        }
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
            if let Op::Dep(d) = self.ops[i] {
                grad[d as usize] += w;
                continue;
            }
            self.partials(i, s);
            for k in 0..s.parts.len() {
                let (a, p) = s.parts[k];
                s.adj[a as usize] += w * fin(p);
            }
        }
        value
    }

    /// Small-signal gradient at angular frequency `omega` around the point
    /// of the last evaluation (`eval_grad` must have been called): time
    /// functions contribute `jω` (ddt), `1/jω` (idt) and `exp(-jωT)` (delay).
    pub fn grad_ac(&self, s: &mut Scratch, omega: f64, grad: &mut [Complex64]) {
        let zero = Complex64::new(0.0, 0.0);
        for gv in grad.iter_mut() {
            *gv = zero;
        }
        let n = self.ops.len();
        if n == 0 || s.vals.len() != n {
            return;
        }
        let jw = Complex64::new(0.0, omega);
        s.cadj.clear();
        s.cadj.resize(n, zero);
        s.cadj[n - 1] = Complex64::new(1.0, 0.0);
        for i in (0..n).rev() {
            let w = s.cadj[i];
            if w == zero {
                continue;
            }
            match self.ops[i] {
                Op::Dep(d) => grad[d as usize] += w,
                Op::Dyn(k, st, nargs, _) => {
                    let a0 = self.args[st as usize] as usize;
                    let f = match k {
                        DynKind::Ddt => jw,
                        DynKind::Idt | DynKind::IdtMod => {
                            // a reset held true at the OP blocks the input
                            let reset = k == DynKind::Idt
                                && nargs > 2
                                && truth(s.vals[self.args[st as usize + 2] as usize]);
                            if omega == 0.0 || reset {
                                zero
                            } else {
                                Complex64::new(1.0, 0.0) / jw
                            }
                        }
                        DynKind::Delay => {
                            let td = s.vals[self.args[st as usize + 1] as usize];
                            Complex64::from_polar(1.0, -omega * td)
                        }
                    };
                    s.cadj[a0] += w * f;
                }
                _ => {
                    self.partials(i, s);
                    for k in 0..s.parts.len() {
                        let (a, p) = s.parts[k];
                        s.cadj[a as usize] += w * fin(p);
                    }
                }
            }
        }
    }

    /// Smallest constant delay of the `delay()` calls (a time-step limit).
    pub fn min_delay(&self) -> Option<f64> {
        let mut m: Option<f64> = None;
        for op in &self.ops {
            if let Op::Dyn(DynKind::Delay, st, _, _) = *op {
                let td = self.args[st as usize + 1] as usize;
                if let Op::Const(v) = self.ops[td]
                    && v > 0.0
                {
                    m = Some(m.map_or(v, |m: f64| m.min(v)));
                }
            }
        }
        m
    }
}

/// Value of a time function and its partial wrt the first argument.
fn dyn_value(k: DynKind, a: &[f64], env: &EvalEnv, d: &mut DynSlot) -> (f64, f64) {
    let x = a[0];
    let tran = env.h > 0.0;
    if tran && !d.started {
        // first transient evaluation: the operating point is the history
        d.started = true;
        d.prev_x = d.cur_x;
        d.prev_y = d.cur_y;
        d.prev_t = env.time - env.h;
        d.hist.clear();
        d.hist.push_back((d.prev_t, d.prev_x));
    }
    d.cur_x = x;
    match k {
        DynKind::Ddt => {
            if tran {
                ((x - d.prev_x) / env.h, 1.0 / env.h)
            } else {
                d.cur_y = 0.0;
                (0.0, 0.0)
            }
        }
        DynKind::Idt => {
            let ic = a.get(1).copied().unwrap_or(0.0);
            let reset = a.get(2).is_some_and(|r| truth(*r));
            let (y, p) = if !tran || reset {
                (ic, 0.0)
            } else {
                (d.prev_y + 0.5 * env.h * (x + d.prev_x), 0.5 * env.h)
            };
            d.cur_y = y;
            (y, p)
        }
        DynKind::IdtMod => {
            let ic = a.get(1).copied().unwrap_or(0.0);
            let m = a.get(2).copied().unwrap_or(0.0);
            let o = a.get(3).copied().unwrap_or(0.0);
            let wrap = |v: f64| {
                if m > 0.0 && v.is_finite() {
                    v - m * (v / m).floor()
                } else {
                    v
                }
            };
            let (acc, p) = if !tran {
                (wrap(ic), 0.0)
            } else {
                (wrap(d.prev_y + 0.5 * env.h * (x + d.prev_x)), 0.5 * env.h)
            };
            d.cur_y = acc;
            (o + acc, p)
        }
        DynKind::Delay => {
            let td = a.get(1).copied().unwrap_or(0.0).max(0.0);
            d.td_max = d.td_max.max(td);
            if !tran {
                d.cur_y = x;
                return (x, 1.0);
            }
            let target = env.time - td;
            if target >= d.prev_t {
                // inside the current step: interpolate towards the new point
                let frac = ((target - d.prev_t) / env.h).clamp(0.0, 1.0);
                let y = d.prev_x + (x - d.prev_x) * frac;
                d.cur_y = y;
                return (y, frac);
            }
            if target < 0.0 {
                d.cur_y = 0.0;
                return (0.0, 0.0);
            }
            let h = &d.hist;
            let y = match h.iter().position(|p| p.0 > target) {
                None => d.prev_x,
                Some(0) => h[0].1,
                Some(j) => {
                    let (t0, x0) = h[j - 1];
                    let (t1, x1) = h[j];
                    if t1 > t0 {
                        x0 + (x1 - x0) * (target - t0) / (t1 - t0)
                    } else {
                        x1
                    }
                }
            };
            d.cur_y = y;
            (y, 0.0)
        }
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
        Func::Square => x * x,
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
        Func::Rand => tspice_expr::rand_fn(x),
        Func::Random => tspice_expr::random_fn(x).0,
        Func::White => tspice_expr::white_fn(x).0,
        // oracle: B-source xor(x, y) is true when exactly one argument is
        // at least 0.5 (xor(0.5, 0.2) = 1)
        Func::XorF => b2f((x >= 0.5) ^ (arg(1) >= 0.5)),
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

fn call_partials(f: Func, args: &[u32], vals: &[f64], v: f64, out: &mut Vec<(u32, f64)>) {
    let a0 = args[0];
    let x = vals[a0 as usize];
    let mut d0 = |d: f64| out.push((a0, fin(d)));
    match f {
        Func::Abs => d0(if x >= 0.0 { 1.0 } else { -1.0 }),
        Func::Sqrt => d0(0.5 / v),
        Func::Square => d0(2.0 * x),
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
            out.push((a0, fin(dx)));
            out.push((args[1], fin(dy)));
        }
        Func::Atan2 => {
            let y = x;
            let xx = vals[args[1] as usize];
            let r2 = y * y + xx * xx;
            if r2 > 0.0 {
                out.push((a0, xx / r2));
                out.push((args[1], -y / r2));
            }
        }
        Func::Hypot => {
            let b = vals[args[1] as usize];
            if v > 0.0 {
                out.push((a0, x / v));
                out.push((args[1], b / v));
            }
        }
        Func::Min | Func::Max => {
            // derivative goes to the selected argument
            for &a in args {
                if vals[a as usize] == v {
                    out.push((a, 1.0));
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
            out.push((a0, dx));
            out.push((args[1], du));
        }
        // oracle (.ac): random() has no small-signal gain
        Func::Rand | Func::Random | Func::White | Func::XorF => {}
        Func::Limit => {
            let (a, b) = (vals[args[1] as usize], vals[args[2] as usize]);
            let (lo, hi, ilo, ihi) = if a <= b {
                (a, b, args[1], args[2])
            } else {
                (b, a, args[2], args[1])
            };
            if x < lo {
                out.push((ilo, 1.0));
            } else if x > hi {
                out.push((ihi, 1.0));
            } else {
                out.push((a0, 1.0));
            }
        }
        Func::If => {
            if truth(x) {
                out.push((args[1], 1.0));
            } else {
                out.push((args[2], 1.0));
            }
        }
        Func::Table => {
            let (_, s) = table_value(x, args, vals);
            out.push((a0, s));
        }
        Func::Mod => out.push((a0, 1.0)),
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

    fn parse(s: &str) -> Expr {
        tspice_expr::parse(s, tspice_expr::Profile::BEHAVIORAL).unwrap()
    }

    fn compile1(s: &str) -> CompiledExpr {
        CompiledExpr::compile(&parse(s), &mut |d| match d {
            DepRef::Node("a") => Some(0),
            _ => None,
        })
        .unwrap()
    }

    #[test]
    fn time_functions() {
        // ddt: backward difference; 0 at the OP
        let c = compile1("ddt(V(a))");
        let mut s = Scratch::default();
        let mut g = [0.0];
        let op = EvalEnv::default();
        assert_eq!(c.eval_grad(&[2.0], &op, &mut s, &mut g), 0.0);
        let env = EvalEnv {
            time: 1e-3,
            h: 1e-3,
            ..Default::default()
        };
        let v = c.eval_grad(&[3.0], &env, &mut s, &mut g);
        assert!((v - 1000.0).abs() < 1e-9 && (g[0] - 1000.0).abs() < 1e-9);
        c.accept(&mut s, 1e-3);
        let env2 = EvalEnv {
            time: 2e-3,
            h: 1e-3,
            ..Default::default()
        };
        assert!((c.eval_value_with(&[3.0], &env2, &mut s)).abs() < 1e-12);

        // idt: trapezoidal, starts at ic, held at ic during reset
        let c = compile1("idt(V(a), 0.5, time>2)");
        let mut s = Scratch::default();
        assert_eq!(c.eval_value_with(&[1.0], &op, &mut s), 0.5);
        let mut t = 0.0;
        for _ in 0..4 {
            t += 1.0;
            let env = EvalEnv {
                time: t,
                h: 1.0,
                ..Default::default()
            };
            let v = c.eval_value_with(&[1.0], &env, &mut s);
            c.accept(&mut s, t);
            if t <= 2.0 {
                assert!((v - (0.5 + t)).abs() < 1e-12, "{t} {v}");
            } else {
                assert_eq!(v, 0.5);
            }
        }

        // idtmod: o + ((ic + integral) mod m)
        let c = compile1("idtmod(1, 0.1, 0.3, -0.1)");
        let mut s = Scratch::default();
        assert!((c.eval_value_with(&[], &op, &mut s)).abs() < 1e-12);
        let env = EvalEnv {
            time: 0.25,
            h: 0.25,
            ..Default::default()
        };
        // 0.1 + 0.25 = 0.35 -> 0.05 - 0.1
        assert!((c.eval_value_with(&[], &env, &mut s) + 0.05).abs() < 1e-12);

        // delay: 0 before td, then the history
        let c = compile1("delay(V(a), 1.5)");
        let mut s = Scratch::default();
        assert_eq!(c.eval_value_with(&[7.0], &op, &mut s), 7.0);
        let mut out = Vec::new();
        for k in 1..=4 {
            let t = k as f64;
            let env = EvalEnv {
                time: t,
                h: 1.0,
                ..Default::default()
            };
            out.push(c.eval_value_with(&[10.0 * t], &env, &mut s));
            c.accept(&mut s, t);
        }
        assert_eq!(out[0], 0.0);
        // t-td = 0.5: between the OP value (7 at t=0) and 10 at t=1
        assert!((out[1] - 8.5).abs() < 1e-12, "{out:?}");
        assert!((out[2] - 15.0).abs() < 1e-12, "{out:?}");
    }

    #[test]
    fn ac_gradient_of_time_functions() {
        let c = compile1("2*ddt(V(a)) + idt(V(a)) + delay(V(a), 1m)");
        let mut s = Scratch::default();
        let mut g = [0.0];
        c.eval_grad(&[0.5], &EvalEnv::default(), &mut s, &mut g);
        let w = 1000.0;
        let mut ga = [Complex64::new(0.0, 0.0)];
        c.grad_ac(&mut s, w, &mut ga);
        let jw = Complex64::new(0.0, w);
        let want = 2.0 * jw + 1.0 / jw + Complex64::from_polar(1.0, -w * 1e-3);
        assert!((ga[0] - want).norm() < 1e-12, "{:?}", ga[0]);
    }

    #[test]
    fn flags_and_misc_functions() {
        let c = compile1("smallsig()*10 + noise() + square(V(a)) + xor(V(a), 0.2)");
        let env = EvalEnv {
            smallsig: true,
            ..Default::default()
        };
        assert!((c.eval_value(&[0.5], &env) - 11.25).abs() < 1e-12);
        assert!((c.eval_value(&[0.4], &EvalEnv::default()) - 0.16).abs() < 1e-12);
    }
}
