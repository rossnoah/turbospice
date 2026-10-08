//! Tree-walking evaluator, generic over [`Num`] so the same code yields plain
//! values (`f64`) or values with partial derivatives ([`Dual`]).

use std::collections::HashMap;

use crate::num::{Dual, Lin, Num};
use crate::{BinaryOp, Expr, Profile, ProfileKind, UnaryOp};

/// A value: number or string (string parameters exist in `.param` context).
#[derive(Debug, Clone, PartialEq)]
pub enum Value<N = f64> {
    Num(N),
    Str(String),
}

impl<N: Num> Value<N> {
    pub fn as_num(&self) -> Option<&N> {
        match self {
            Value::Num(n) => Some(n),
            Value::Str(_) => None,
        }
    }
}

impl Value<f64> {
    /// Text form used for string concatenation and node/model names.
    pub fn to_text(&self) -> String {
        match self {
            Value::Num(v) => tspice_units::to_param_string(*v),
            Value::Str(s) => s.clone(),
        }
    }
}

/// What an [`Env`] returns for an identifier.
#[derive(Debug, Clone, PartialEq)]
pub enum EnvValue {
    Num(f64),
    Str(String),
    /// A quantity that depends on solution variables (e.g. `x` in `Q=`).
    Lin(Lin),
}

/// Result of a host-implemented (stateful) function such as `ddt()`:
/// value and partial derivatives with respect to each argument.
#[derive(Debug, Clone, PartialEq)]
pub struct HostResult {
    pub value: f64,
    pub partials: Vec<f64>,
}

/// Monte-Carlo style random functions whose values are drawn per run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RandomFn {
    /// `mc(x, tol)`: uniform in `x*(1-tol) .. x*(1+tol)`.
    Mc,
    /// `gauss(sigma)`: Gaussian with standard deviation sigma.
    Gauss,
    /// `flat(x)`: uniform in `-x .. x`.
    Flat,
}

/// A user function from `.func name(args) {body}`.
#[derive(Debug, Clone, PartialEq)]
pub struct UserFunc {
    pub name: String,
    pub params: Vec<String>,
    pub body: Expr,
}

/// Evaluation environment: parameter values, circuit quantities and hooks.
/// Every method has a default that reports "not available".
pub trait Env {
    /// Identifier lookup (parameters, `time`, `temp`, `x`, ...), case-folded.
    fn ident(&self, _name: &str) -> Option<EnvValue> {
        None
    }
    /// `V(a)` or `V(a,b)`.
    fn voltage(&self, _a: &str, _b: Option<&str>) -> Option<Lin> {
        None
    }
    /// `I(dev)`, `Ib(dev)` ...: `func` is the lower-case function name.
    fn current(&self, _func: &str, _dev: &str) -> Option<Lin> {
        None
    }
    /// A `.func` visible from this environment.
    fn user_func(&self, _name: &str) -> Option<&UserFunc> {
        None
    }
    /// Stateful / simulator functions (`ddt`, `idt`, `delay`, `noise`, ...).
    fn host_call(&self, _name: &str, _args: &[f64]) -> Option<HostResult> {
        None
    }
    /// Draw for `mc`/`gauss`/`flat`. `None` means "nominal" (no variation).
    fn random(&self, _f: RandomFn, _args: &[f64]) -> Option<f64> {
        None
    }
}

/// An environment with nothing defined.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoEnv;
impl Env for NoEnv {}

/// A simple map-based environment, handy for tests and constant folding.
#[derive(Debug, Clone, Default)]
pub struct MapEnv {
    pub vars: HashMap<String, Value<f64>>,
    pub funcs: HashMap<String, UserFunc>,
}

impl MapEnv {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with(mut self, name: &str, v: f64) -> Self {
        self.vars.insert(crate::fold(name), Value::Num(v));
        self
    }
    pub fn set(&mut self, name: &str, v: Value<f64>) {
        self.vars.insert(crate::fold(name), v);
    }
    pub fn add_func(&mut self, f: UserFunc) {
        self.funcs.insert(f.name.clone(), f);
    }
}

impl Env for MapEnv {
    fn ident(&self, name: &str) -> Option<EnvValue> {
        self.vars.get(name).map(|v| match v {
            Value::Num(x) => EnvValue::Num(*x),
            Value::Str(s) => EnvValue::Str(s.clone()),
        })
    }
    fn user_func(&self, name: &str) -> Option<&UserFunc> {
        self.funcs.get(name)
    }
}

/// Evaluation errors. Messages follow LTspice wording where known.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum EvalError {
    #[error("undefined parameter `{0}`")]
    Undefined(String),
    #[error("unknown function `{0}()`")]
    UnknownFunction(String),
    #[error("{name}() expects {expected} argument(s), got {got}")]
    Arity {
        name: String,
        expected: String,
        got: usize,
    },
    #[error("Numeric value expected.")]
    NumericExpected,
    #[error("type error: {0}")]
    Type(String),
    #[error("{0} is not available in this context")]
    NotAvailable(String),
    #[error("x-values must be monotonically increasing.")]
    TableNotMonotonic,
    #[error("recursion too deep in user function `{0}`")]
    Recursion(String),
    #[error("{0}")]
    Other(String),
}

/// Evaluate to a number.
pub fn eval(expr: &Expr, profile: Profile, env: &dyn Env) -> Result<f64, EvalError> {
    match eval_generic::<f64>(expr, profile, env)? {
        Value::Num(v) => Ok(v),
        Value::Str(_) => Err(EvalError::NumericExpected),
    }
}

/// Evaluate to a number or a string.
pub fn eval_value(expr: &Expr, profile: Profile, env: &dyn Env) -> Result<Value<f64>, EvalError> {
    eval_generic::<f64>(expr, profile, env)
}

/// Evaluate with derivatives with respect to the variables the environment
/// exposes through [`Lin`] leaves.
pub fn eval_dual(expr: &Expr, profile: Profile, env: &dyn Env) -> Result<Dual, EvalError> {
    match eval_generic::<Dual>(expr, profile, env)? {
        Value::Num(v) => Ok(v),
        Value::Str(_) => Err(EvalError::NumericExpected),
    }
}

/// Generic entry point.
pub fn eval_generic<N: Num>(
    expr: &Expr,
    profile: Profile,
    env: &dyn Env,
) -> Result<Value<N>, EvalError> {
    let mut ev = Evaluator::<N> {
        env,
        profile,
        locals: Vec::new(),
        depth: 0,
    };
    ev.eval(expr)
}

const MAX_DEPTH: usize = 64;

struct Evaluator<'e, N> {
    env: &'e dyn Env,
    profile: Profile,
    locals: Vec<(String, Value<N>)>,
    depth: usize,
}

/// LTspice Boolean conversion. Oracle: `buf(0.5)` = 1, `!0.5` = 0, so the
/// threshold is inclusive (the help text says "> .5").
#[inline]
pub fn truthy(x: f64) -> bool {
    x >= 0.5
}

#[inline]
fn b2f(b: bool) -> f64 {
    if b { 1.0 } else { 0.0 }
}

/// Real power with LTspice semantics: negative base with a non-integer
/// exponent gives 0 (`(-8)**(1/3)` = 0, oracle).
pub fn rpow(x: f64, y: f64) -> f64 {
    if x > 0.0 {
        x.powf(y)
    } else if x == 0.0 {
        if y > 0.0 {
            0.0
        } else if y == 0.0 {
            1.0
        } else {
            HUGE
        }
    } else if y.fract() == 0.0 {
        x.powf(y)
    } else {
        0.0
    }
}

fn rpow_partials(x: f64, y: f64, f: f64) -> (f64, f64) {
    let integer = y.fract() == 0.0;
    let dx = if x > 0.0 || (x < 0.0 && integer) || (x == 0.0 && y >= 1.0) {
        if y == 0.0 { 0.0 } else { y * rpow(x, y - 1.0) }
    } else {
        0.0
    };
    let dy = if x > 0.0 { f * x.ln() } else { 0.0 };
    (dx, dy)
}

/// SplitMix64 hash -> [0, 1).
fn hash01(n: i64) -> f64 {
    let mut z = (n as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// `rand(x)`: piecewise-constant pseudo-random value in [0,1) keyed by the
/// integer part of x. (LTspice's generator is unknown; ours is deterministic.)
pub fn rand_fn(x: f64) -> f64 {
    hash01(x.floor() as i64)
}

/// `random(x)`: like rand() but with smooth transitions. Oracle (B-source
/// sampled over x): the value is rand(n) for frac(x) < 1/8, rand(n+1) for
/// frac(x) > 7/8, and a smoothstep (3u²-2u³) between them in the middle 3/4
/// of each interval. Returns (value, derivative).
pub fn random_fn(x: f64) -> (f64, f64) {
    let n = x.floor();
    let t = x - n;
    let (a, b) = (hash01(n as i64), hash01(n as i64 + 1));
    let u = ((t - 0.125) / 0.75).clamp(0.0, 1.0);
    let s = u * u * (3.0 - 2.0 * u);
    let ds = if u > 0.0 && u < 1.0 {
        6.0 * u * (1.0 - u) / 0.75
    } else {
        0.0
    };
    (a + (b - a) * s, (b - a) * ds)
}

/// `white(x)`: random in [-0.5, 0.5]. Oracle: passes through rand(n)-0.5 at
/// every integer n with a smoothstep (3u²-2u³) over the whole interval.
/// Returns (value, derivative).
pub fn white_fn(x: f64) -> (f64, f64) {
    let n = x.floor();
    let t = x - n;
    let (a, b) = (hash01(n as i64) - 0.5, hash01(n as i64 + 1) - 0.5);
    let s = t * t * (3.0 - 2.0 * t);
    let ds = 6.0 * t * (1.0 - t);
    (a + (b - a) * s, (b - a) * ds)
}

/// `uplim(x, y, z)`: x for x <= y-z, else y - z*exp((y-z-x)/z) (oracle,
/// OQ-E12). Returns (value, d/dx); d/dy = 1 - d/dx.
pub fn uplim_fn(x: f64, y: f64, z: f64) -> (f64, f64) {
    let z = z.abs();
    if z == 0.0 {
        return if x < y { (x, 1.0) } else { (y, 0.0) };
    }
    if x <= y - z {
        (x, 1.0)
    } else {
        let e = ((y - z - x) / z).exp();
        (y - z * e, e)
    }
}

/// `dnlim(x, y, z)`: x for x >= y+z, else y + z*exp((x-y-z)/z) (oracle).
pub fn dnlim_fn(x: f64, y: f64, z: f64) -> (f64, f64) {
    let z = z.abs();
    if z == 0.0 {
        return if x > y { (x, 1.0) } else { (y, 0.0) };
    }
    if x >= y + z {
        (x, 1.0)
    } else {
        let e = ((x - y - z) / z).exp();
        (y + z * e, e)
    }
}

/// Above this argument LTspice's `exp()` continues linearly
/// (oracle: exp(240) = 9.51465968657605e100, exp(710) = 4.20717795945782e102,
/// log(-1) = -8.74900289913205e99, ln(0) = -231.124863945902).
pub const EXP_LIMIT: f64 = 230.124_863_945_901_84;
/// Lower clamp of `ln()` (oracle: ln(0) = -231.1249).
pub const LN_FLOOR: f64 = -(EXP_LIMIT + 1.0);

/// LTspice `exp()`: exact up to [`EXP_LIMIT`], then linear. (value, derivative)
pub fn exp_fn(x: f64) -> (f64, f64) {
    if x > EXP_LIMIT {
        let ea = EXP_LIMIT.exp();
        (ea * (1.0 + x - EXP_LIMIT), ea)
    } else {
        (x.exp(), x.exp())
    }
}

/// LTspice `ln()`: clamped at [`LN_FLOOR`] near zero; negative arguments
/// continue linearly with slope exp(EXP_LIMIT) (oracle: log(-1) = -8.749e99).
pub fn ln_fn(x: f64) -> (f64, f64) {
    let x0 = LN_FLOOR.exp();
    if x > x0 {
        (x.ln(), 1.0 / x)
    } else if x >= 0.0 {
        (LN_FLOOR, 0.0)
    } else {
        let ea = EXP_LIMIT.exp();
        (LN_FLOOR + x * ea, ea)
    }
}

/// Value LTspice substitutes for an infinite result (`1/0`, `0**-1`).
pub const HUGE: f64 = 1e200;

fn constant_for(profile: Profile, name: &str) -> Option<f64> {
    let v = match name {
        "pi" => std::f64::consts::PI,
        _ => match profile.kind {
            ProfileKind::Waveform => match name {
                "e" => std::f64::consts::E,
                "k" => 1.380_650_3e-23,
                "q" => 1.602_176_462e-19,
                _ => return None,
            },
            _ => match name {
                "boltz" => 1.380_650_3e-23,
                "echarge" => 1.602_176_462e-19,
                "planck" => 6.62620e-34,
                "kelvin" => -273.15,
                "gmin" => 1e-12,
                _ => return None,
            },
        },
    };
    Some(v)
}

fn arity(name: &str, args: usize, expected: &str) -> EvalError {
    EvalError::Arity {
        name: name.into(),
        expected: expected.into(),
        got: args,
    }
}

impl<N: Num> Evaluator<'_, N> {
    fn num(&mut self, e: &Expr) -> Result<N, EvalError> {
        match self.eval(e)? {
            Value::Num(n) => Ok(n),
            Value::Str(_) => Err(EvalError::NumericExpected),
        }
    }

    fn eval(&mut self, e: &Expr) -> Result<Value<N>, EvalError> {
        Ok(match e {
            Expr::Num(v) => Value::Num(N::constant(*v)),
            Expr::Str(s) => Value::Str(s.clone()),
            Expr::Ident(name) => self.ident(name)?,
            Expr::Voltage(a, b) => match self.env.voltage(a, b.as_deref()) {
                Some(l) => Value::Num(N::from_lin(&l)),
                None => {
                    let what = match b {
                        Some(b) => format!("V({a},{b})"),
                        None => format!("V({a})"),
                    };
                    return Err(EvalError::NotAvailable(what));
                }
            },
            Expr::Current(f, dev) => match self.env.current(f, dev) {
                Some(l) => Value::Num(N::from_lin(&l)),
                None => return Err(EvalError::NotAvailable(format!("{f}({dev})"))),
            },
            Expr::Unary(op, a) => {
                let x = self.num(a)?;
                let v = x.value();
                Value::Num(match op {
                    UnaryOp::Neg => x.map1(-v, -1.0),
                    UnaryOp::Plus => x,
                    UnaryOp::Not => N::constant(b2f(!truthy(v))),
                })
            }
            Expr::Binary(BinaryOp::Add, ..) => self.add_chain(e)?,
            Expr::Binary(op, a, b) => self.binary(*op, a, b)?,
            Expr::Ternary(c, a, b) => {
                let c = self.num(c)?;
                if truthy(c.value()) {
                    self.eval(a)?
                } else {
                    self.eval(b)?
                }
            }
            Expr::Call(name, args) => self.call(name, args)?,
        })
    }

    fn ident(&mut self, name: &str) -> Result<Value<N>, EvalError> {
        if let Some((_, v)) = self.locals.iter().rev().find(|(n, _)| n == name) {
            return Ok(v.clone());
        }
        if let Some(v) = self.env.ident(name) {
            return Ok(match v {
                EnvValue::Num(x) => Value::Num(N::constant(x)),
                EnvValue::Str(s) => Value::Str(s),
                EnvValue::Lin(l) => Value::Num(N::from_lin(&l)),
            });
        }
        if let Some(c) = constant_for(self.profile, name) {
            return Ok(Value::Num(N::constant(c)));
        }
        Err(EvalError::Undefined(name.to_string()))
    }

    /// `a + b + c`: if any term is a string, every term is converted to text
    /// first (`1 + 3 + "text"` = `"13text"`), else numeric sum.
    fn add_chain(&mut self, e: &Expr) -> Result<Value<N>, EvalError> {
        let mut terms = Vec::new();
        collect_add_terms(e, &mut terms);
        let mut vals = Vec::with_capacity(terms.len());
        for t in terms {
            vals.push(self.eval(t)?);
        }
        if vals.iter().any(|v| matches!(v, Value::Str(_))) {
            let mut s = String::new();
            for v in vals {
                match v {
                    Value::Num(n) => s.push_str(&tspice_units::to_param_string(n.value())),
                    Value::Str(t) => s.push_str(&t),
                }
            }
            return Ok(Value::Str(s));
        }
        let mut it = vals.into_iter();
        let Some(Value::Num(mut acc)) = it.next() else {
            unreachable!()
        };
        for v in it {
            let Value::Num(b) = v else { unreachable!() };
            acc = N::map2(&acc, &b, acc.value() + b.value(), 1.0, 1.0);
        }
        Ok(Value::Num(acc))
    }

    fn binary(&mut self, op: BinaryOp, a: &Expr, b: &Expr) -> Result<Value<N>, EvalError> {
        let va = self.eval(a)?;
        let vb = self.eval(b)?;
        let (x, y) = match (va, vb) {
            (Value::Num(x), Value::Num(y)) => (x, y),
            (va, vb) => {
                let (sa, sb) = (text_of(&va), text_of(&vb));
                return match op {
                    BinaryOp::Eq => Ok(Value::Num(N::constant(b2f(sa == sb)))),
                    BinaryOp::Ne => Ok(Value::Num(N::constant(b2f(sa != sb)))),
                    _ => Err(EvalError::NumericExpected),
                };
            }
        };
        let (u, v) = (x.value(), y.value());
        let r = match op {
            BinaryOp::Add => N::map2(&x, &y, u + v, 1.0, 1.0),
            BinaryOp::Sub => N::map2(&x, &y, u - v, 1.0, -1.0),
            BinaryOp::Mul => N::map2(&x, &y, u * v, v, u),
            BinaryOp::Div if v == 0.0 => {
                // Oracle: fatal in .param, 1e200 in B-sources.
                if profile_is_param(self.profile) {
                    return Err(EvalError::Other("Division by zero.".into()));
                }
                N::constant(if u == 0.0 { 0.0 } else { HUGE.copysign(u) })
            }
            BinaryOp::Div => N::map2(&x, &y, u / v, 1.0 / v, -u / (v * v)),
            BinaryOp::Mod => {
                let f = u % v;
                N::map2(&x, &y, f, 1.0, -(u / v).trunc())
            }
            BinaryOp::Pow => {
                let f = rpow(u, v);
                let (dx, dy) = if N::TRACKS_DERIVATIVES {
                    rpow_partials(u, v, f)
                } else {
                    (0.0, 0.0)
                };
                N::map2(&x, &y, f, dx, dy)
            }
            BinaryOp::Xor => N::constant(b2f(truthy(u) != truthy(v))),
            BinaryOp::And => N::constant(b2f(truthy(u) && truthy(v))),
            BinaryOp::Or => N::constant(b2f(truthy(u) || truthy(v))),
            BinaryOp::Lt => N::constant(b2f(u < v)),
            BinaryOp::Le => N::constant(b2f(u <= v)),
            BinaryOp::Gt => N::constant(b2f(u > v)),
            BinaryOp::Ge => N::constant(b2f(u >= v)),
            BinaryOp::Eq => N::constant(b2f(u == v)),
            BinaryOp::Ne => N::constant(b2f(u != v)),
        };
        Ok(Value::Num(r))
    }

    fn call(&mut self, name: &str, args: &[Expr]) -> Result<Value<N>, EvalError> {
        // `tbl()` is accepted as a synonym of `table()` (bundled libraries).
        let name = if name == "tbl" { "table" } else { name };
        // Lazy forms first.
        if name == "if" {
            if args.len() != 3 {
                return Err(arity(name, args.len(), "3"));
            }
            let c = self.num(&args[0])?;
            return if truthy(c.value()) {
                self.eval(&args[1])
            } else {
                self.eval(&args[2])
            };
        }
        if let Some(f) = self.env.user_func(name) {
            let f = f.clone();
            return self.call_user(&f, args);
        }
        let mut vals = Vec::with_capacity(args.len());
        for a in args {
            vals.push(self.eval(a)?);
        }
        if let Some(r) = self.builtin(name, &vals) {
            return r;
        }
        // Host (simulator) functions.
        let nums: Vec<N> = vals
            .into_iter()
            .map(|v| match v {
                Value::Num(n) => Ok(n),
                Value::Str(_) => Err(EvalError::NumericExpected),
            })
            .collect::<Result<_, _>>()?;
        let plain: Vec<f64> = nums.iter().map(|n| n.value()).collect();
        if let Some(h) = self.env.host_call(name, &plain) {
            let mut partials = h.partials;
            partials.resize(nums.len(), 0.0);
            return Ok(Value::Num(N::map_n(&nums, h.value, &partials)));
        }
        match name {
            "noise" | "smallsig" => Ok(Value::Num(N::constant(0.0))),
            _ if is_host_function(name) => Err(EvalError::NotAvailable(format!("{name}()"))),
            _ => Err(EvalError::UnknownFunction(name.to_string())),
        }
    }

    fn call_user(&mut self, f: &UserFunc, args: &[Expr]) -> Result<Value<N>, EvalError> {
        if f.params.len() != args.len() {
            return Err(arity(&f.name, args.len(), &f.params.len().to_string()));
        }
        if self.depth >= MAX_DEPTH {
            return Err(EvalError::Recursion(f.name.clone()));
        }
        let mut bound = Vec::with_capacity(args.len());
        for (p, a) in f.params.iter().zip(args) {
            bound.push((p.clone(), self.eval(a)?));
        }
        let mark = self.locals.len();
        self.locals.extend(bound);
        self.depth += 1;
        let r = self.eval(&f.body);
        self.depth -= 1;
        self.locals.truncate(mark);
        r
    }

    fn builtin(&mut self, name: &str, vals: &[Value<N>]) -> Option<Result<Value<N>, EvalError>> {
        // String-capable functions.
        match name {
            "select" if !profile_is_param(self.profile) => {
                return Some(Err(EvalError::Other(
                    "This function is not supported in this context.".into(),
                )));
            }
            "select" => return Some(select(vals)),
            "table" if vals.iter().any(|v| matches!(v, Value::Str(_))) => {
                return Some(string_table(vals));
            }
            _ => {}
        }
        let profile = self.profile;
        let n = vals.len();
        let mut nums: Vec<N> = Vec::with_capacity(n);
        for v in vals {
            match v {
                Value::Num(x) => nums.push(x.clone()),
                Value::Str(_) => {
                    if is_builtin(name) {
                        return Some(Err(EvalError::NumericExpected));
                    }
                    return None;
                }
            }
        }
        let want = |k: usize| -> Result<(), EvalError> {
            if n == k {
                Ok(())
            } else {
                Err(arity(name, n, &k.to_string()))
            }
        };
        let d = N::TRACKS_DERIVATIVES;
        let un = |f: &dyn Fn(f64) -> (f64, f64)| -> Result<Value<N>, EvalError> {
            want(1)?;
            let x = nums[0].value();
            let (v, dv) = f(x);
            Ok(Value::Num(nums[0].map1(v, if d { dv } else { 0.0 })))
        };
        use std::f64::consts::{FRAC_PI_2, PI};
        let r: Result<Value<N>, EvalError> = match name {
            "abs" | "fabs" => un(&|x| {
                (
                    x.abs(),
                    if x < 0.0 {
                        -1.0
                    } else if x > 0.0 {
                        1.0
                    } else {
                        0.0
                    },
                )
            }),
            "sqrt" => un(&|x| {
                if x > 0.0 {
                    (x.sqrt(), 0.5 / x.sqrt())
                } else {
                    (0.0, 0.0)
                }
            }),
            "square" => un(&|x| (x * x, 2.0 * x)),
            "cbrt" => un(&|x| {
                let c = x.cbrt();
                (c, if c != 0.0 { 1.0 / (3.0 * c * c) } else { 0.0 })
            }),
            "exp" => un(&exp_fn),
            "ln" | "log" => un(&ln_fn),
            "log10" => un(&|x| {
                let (v, d) = ln_fn(x);
                (v / std::f64::consts::LN_10, d / std::f64::consts::LN_10)
            }),
            "sin" => un(&|x| (x.sin(), x.cos())),
            "cos" => un(&|x| (x.cos(), -x.sin())),
            "tan" => un(&|x| {
                let c = x.cos();
                (x.tan(), 1.0 / (c * c))
            }),
            "sinh" => un(&|x| (x.sinh(), x.cosh())),
            "cosh" => un(&|x| (x.cosh(), x.sinh())),
            "tanh" => un(&|x| {
                let t = x.tanh();
                (t, 1.0 - t * t)
            }),
            "asin" | "arcsin" => un(&|x| {
                if x >= 1.0 {
                    (FRAC_PI_2, 0.0)
                } else if x <= -1.0 {
                    (-FRAC_PI_2, 0.0)
                } else {
                    (x.asin(), 1.0 / (1.0 - x * x).sqrt())
                }
            }),
            "acos" | "arccos" => un(&|x| {
                if x >= 1.0 {
                    (0.0, 0.0)
                } else if x <= -1.0 {
                    (PI, 0.0)
                } else {
                    (x.acos(), -1.0 / (1.0 - x * x).sqrt())
                }
            }),
            "atan" | "arctan" => un(&|x| (x.atan(), 1.0 / (1.0 + x * x))),
            "asinh" | "arcsinh" => un(&|x| (x.asinh(), 1.0 / (x * x + 1.0).sqrt())),
            "acosh" | "arccosh" => un(&|x| {
                let a = x.abs();
                if a <= 1.0 {
                    (0.0, 0.0)
                } else {
                    (a.acosh(), x.signum() / (a * a - 1.0).sqrt())
                }
            }),
            "atanh" | "arctanh" => un(&|x| {
                if x.abs() == 1.0 {
                    (x * f64::INFINITY, f64::INFINITY)
                } else {
                    (
                        0.5 * ((1.0 + x) / (1.0 - x)).abs().ln(),
                        1.0 / (1.0 - x * x),
                    )
                }
            }),
            "ceil" => un(&|x| (x.ceil(), 0.0)),
            "floor" => un(&|x| (x.floor(), 0.0)),
            "int" => un(&|x| (x.trunc(), 0.0)),
            "round" => un(&|x| (x.round(), 0.0)),
            "sgn" => un(&|x| {
                (
                    if x > 0.0 {
                        1.0
                    } else if x < 0.0 {
                        -1.0
                    } else {
                        0.0
                    },
                    0.0,
                )
            }),
            "u" => un(&|x| (b2f(x > 0.0), 0.0)),
            "uramp" => un(&|x| if x > 0.0 { (x, 1.0) } else { (0.0, 0.0) }),
            "buf" => un(&|x| (b2f(truthy(x)), 0.0)),
            "inv" => un(&|x| (b2f(!truthy(x)), 0.0)),
            "rand" => un(&|x| (rand_fn(x), 0.0)),
            "random" => un(&random_fn),
            "white" => un(&white_fn),
            // waveform-viewer helpers on real data
            "re" | "real" | "conj" => un(&|x| (x, 1.0)),
            "im" | "imag" => un(&|_| (0.0, 0.0)),
            "mag" => un(&|x| (x.abs(), x.signum())),
            "ph" | "phase" => un(&|x| (if x < 0.0 { 180.0 } else { 0.0 }, 0.0)),
            "db" => un(&|x| (20.0 * x.abs().log10(), 20.0 / (x * std::f64::consts::LN_10))),
            "atan2" => want(2).map(|_| {
                let (y, x) = (nums[0].value(), nums[1].value());
                let r2 = x * x + y * y;
                Value::Num(N::map2(&nums[0], &nums[1], y.atan2(x), x / r2, -y / r2))
            }),
            "hypot" => want(2).map(|_| {
                let (x, y) = (nums[0].value(), nums[1].value());
                let h = x.hypot(y);
                let (dx, dy) = if h > 0.0 { (x / h, y / h) } else { (0.0, 0.0) };
                Value::Num(N::map2(&nums[0], &nums[1], h, dx, dy))
            }),
            "pow" => want(2).map(|_| {
                let (x, y) = (nums[0].value(), nums[1].value());
                let f = rpow(x, y);
                let (dx, dy) = if d {
                    rpow_partials(x, y, f)
                } else {
                    (0.0, 0.0)
                };
                Value::Num(N::map2(&nums[0], &nums[1], f, dx, dy))
            }),
            "pwr" | "pwrs" => want(2).map(|_| {
                let (x, y) = (nums[0].value(), nums[1].value());
                let a = x.abs();
                let p = if a == 0.0 && y <= 0.0 {
                    if y == 0.0 { 1.0 } else { f64::INFINITY }
                } else {
                    a.powf(y)
                };
                let sg = if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                };
                let (f, dx) = if name == "pwr" {
                    (
                        p,
                        if a > 0.0 {
                            y * a.powf(y - 1.0) * sg
                        } else {
                            0.0
                        },
                    )
                } else {
                    (sg * p, if a > 0.0 { y * a.powf(y - 1.0) } else { 0.0 })
                };
                let dy = if a > 0.0 { f * a.ln() } else { 0.0 };
                Value::Num(N::map2(&nums[0], &nums[1], f, dx, dy))
            }),
            "mod" => want(2).map(|_| {
                let (x, y) = (nums[0].value(), nums[1].value());
                Value::Num(N::map2(&nums[0], &nums[1], x % y, 1.0, -(x / y).trunc()))
            }),
            "xor" => want(2).map(|_| {
                let (x, y) = (nums[0].value(), nums[1].value());
                let v = if profile.kind == ProfileKind::Param {
                    // Oracle: in .param context xor(a,b) evaluates to !a
                    // (xor(0,0)=1, xor(1,0)=0); B-sources compute a real XOR.
                    !truthy(x)
                } else {
                    truthy(x) != truthy(y)
                };
                Value::Num(N::constant(b2f(v)))
            }),
            "min" | "max" => {
                if n == 0 {
                    Err(arity(name, n, "at least 1"))
                } else {
                    let mut best = 0;
                    for i in 1..n {
                        let (a, b) = (nums[i].value(), nums[best].value());
                        if (name == "min" && a < b) || (name == "max" && a > b) {
                            best = i;
                        }
                    }
                    Ok(Value::Num(nums[best].clone()))
                }
            }
            "limit" => want(3).map(|_| {
                let mut idx = [0usize, 1, 2];
                idx.sort_by(|&a, &b| nums[a].value().total_cmp(&nums[b].value()));
                Value::Num(nums[idx[1]].clone())
            }),
            "uplim" | "dnlim" => want(3).map(|_| {
                let (x, a, w) = (nums[0].value(), nums[1].value(), nums[2].value());
                let (v, dx) = if name == "uplim" {
                    uplim_fn(x, a, w)
                } else {
                    dnlim_fn(x, a, w)
                };
                Value::Num(N::map2(&nums[0], &nums[1], v, dx, 1.0 - dx))
            }),
            "table" => numeric_table(&nums, profile_is_param(profile)),
            "mc" | "gauss" | "flat" => {
                let (f, k) = match name {
                    "mc" => (RandomFn::Mc, 2),
                    "gauss" => (RandomFn::Gauss, 1),
                    _ => (RandomFn::Flat, 1),
                };
                want(k).map(|_| {
                    let plain: Vec<f64> = nums.iter().map(|x| x.value()).collect();
                    let v = self.env.random(f, &plain).unwrap_or(match f {
                        RandomFn::Mc => plain[0],
                        _ => 0.0,
                    });
                    Value::Num(N::constant(v))
                })
            }
            _ => return None,
        };
        Some(r)
    }
}

fn text_of<N: Num>(v: &Value<N>) -> String {
    match v {
        Value::Num(n) => tspice_units::to_param_string(n.value()),
        Value::Str(s) => s.clone(),
    }
}

fn collect_add_terms<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Binary(BinaryOp::Add, a, b) => {
            collect_add_terms(a, out);
            out.push(b);
        }
        _ => out.push(e),
    }
}

fn select<N: Num>(vals: &[Value<N>]) -> Result<Value<N>, EvalError> {
    if vals.len() < 2 {
        return Err(arity("select", vals.len(), "at least 2"));
    }
    let Value::Num(i) = &vals[0] else {
        return Err(EvalError::NumericExpected);
    };
    let k = i.value().round();
    let last = (vals.len() - 2) as f64;
    if k < 0.0 {
        return Err(EvalError::Other("Value out of range.".into()));
    }
    let k = k.min(last) as usize;
    Ok(vals[k + 1].clone())
}

fn string_table<N: Num>(vals: &[Value<N>]) -> Result<Value<N>, EvalError> {
    if vals.len() < 3 || vals.len().is_multiple_of(2) {
        return Err(arity("table", vals.len(), "an odd number (>= 3)"));
    }
    let key = text_of(&vals[0]);
    for pair in vals[1..].chunks(2) {
        if text_of(&pair[0]) == key {
            return Ok(pair[1].clone());
        }
    }
    Err(EvalError::Other(format!(
        "table(): no entry matches \"{key}\""
    )))
}

fn profile_is_param(p: Profile) -> bool {
    p.kind == ProfileKind::Param
}

fn numeric_table<N: Num>(nums: &[N], strict: bool) -> Result<Value<N>, EvalError> {
    if nums.len() < 3 || nums.len().is_multiple_of(2) {
        return Err(arity("table", nums.len(), "an odd number (>= 3)"));
    }
    let x = nums[0].value();
    let pts: Vec<(f64, f64)> = nums[1..]
        .chunks(2)
        .map(|c| (c[0].value(), c[1].value()))
        .collect();
    if pts.windows(2).any(|w| w[1].0 < w[0].0) {
        if strict {
            return Err(EvalError::TableNotMonotonic);
        }
        // Oracle (B-source): an unsorted table gives y0 below the first x
        // and the last y otherwise, without interpolation.
        let v = if x < pts[0].0 {
            pts[0].1
        } else {
            pts[pts.len() - 1].1
        };
        return Ok(Value::Num(N::constant(v)));
    }
    let (v, slope) = interp(&pts, x);
    Ok(Value::Num(nums[0].map1(v, slope)))
}

/// Piecewise-linear interpolation with constant extrapolation.
/// Returns (value, slope).
pub fn interp(pts: &[(f64, f64)], x: f64) -> (f64, f64) {
    if pts.is_empty() {
        return (0.0, 0.0);
    }
    if x <= pts[0].0 {
        return (pts[0].1, 0.0);
    }
    let last = pts[pts.len() - 1];
    if x >= last.0 {
        return (last.1, 0.0);
    }
    if let Some(p) = pts.iter().find(|p| p.0 == x) {
        // duplicate x values: the first pair wins at that exact x (oracle)
        let i = pts.iter().position(|q| q.0 > x).unwrap_or(pts.len() - 1);
        let slope = if i > 0 && pts[i].0 > pts[i - 1].0 {
            (pts[i].1 - pts[i - 1].1) / (pts[i].0 - pts[i - 1].0)
        } else {
            0.0
        };
        return (p.1, slope);
    }
    let i = pts.partition_point(|p| p.0 <= x);
    let (x0, y0) = pts[i - 1];
    let (x1, y1) = pts[i];
    if x1 == x0 {
        return (y1, 0.0);
    }
    let s = (y1 - y0) / (x1 - x0);
    (y0 + s * (x - x0), s)
}

/// Functions the simulator provides through [`Env::host_call`].
pub fn is_host_function(name: &str) -> bool {
    matches!(
        name,
        "ddt" | "idt" | "sdt" | "idtmod" | "delay" | "absdelay" | "noise" | "smallsig" | "d"
    )
}

/// Every function name the evaluator implements itself.
pub const BUILTINS: &[&str] = &[
    "abs", "fabs", "sqrt", "square", "cbrt", "exp", "ln", "log", "log10", "sin", "cos", "tan",
    "sinh", "cosh", "tanh", "asin", "arcsin", "acos", "arccos", "atan", "arctan", "asinh",
    "arcsinh", "acosh", "arccosh", "atanh", "arctanh", "ceil", "floor", "int", "round", "sgn", "u",
    "uramp", "buf", "inv", "rand", "random", "white", "re", "real", "conj", "im", "imag", "mag",
    "ph", "phase", "db", "atan2", "hypot", "pow", "pwr", "pwrs", "mod", "xor", "min", "max",
    "limit", "uplim", "dnlim", "table", "mc", "gauss", "flat", "select", "if", "tbl",
];

pub fn is_builtin(name: &str) -> bool {
    BUILTINS.contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    fn ev(s: &str) -> f64 {
        let e = parse(s, Profile::PARAM).unwrap();
        eval(&e, Profile::PARAM, &NoEnv).unwrap_or_else(|err| panic!("{s}: {err}"))
    }

    fn evb(s: &str) -> f64 {
        let e = parse(s, Profile::BEHAVIORAL).unwrap();
        eval(&e, Profile::BEHAVIORAL, &NoEnv).unwrap_or_else(|err| panic!("{s}: {err}"))
    }

    fn evs(s: &str, env: &dyn Env) -> Value<f64> {
        let e = parse(s, Profile::PARAM).unwrap();
        eval_value(&e, Profile::PARAM, env).unwrap()
    }

    /// Values observed with LTspice 26.1.1 `.options logparams` (answers.md).
    #[test]
    fn oracle_param_values() {
        let env = MapEnv::new().with("x", 2.0).with("temp", 27.0);
        let cases: &[(&str, f64)] = &[
            ("-2**2", 4.0),
            ("-x**2", 4.0),
            ("0-2**2", -4.0),
            ("2**-1", 0.5),
            ("-(2)**2", 4.0),
            ("2**3**2", 512.0),
            ("1|0&0", 0.0),
            ("0&1|1", 1.0),
            ("2^3", 0.0),
            ("0^1", 1.0),
            ("1+1>1", 1.0),
            ("1?2:3+10", 2.0),
            ("0?1:0?2:3", 3.0),
            ("int(-2.5)", -2.0),
            ("round(2.5)", 3.0),
            ("round(-2.5)", -3.0),
            ("mod(-7,3)", -1.0),
            ("-7%3", -1.0),
            ("mod(7,-3)", 1.0),
            ("sgn(0)", 0.0),
            ("(-8)**(1/3)", 0.0),
            ("pow(-8,1/3)", 0.0),
            ("sqrt(-4)", 0.0),
            ("(-2)**3", -8.0),
            ("(-2)**2", 4.0),
            ("(-2)**2.5", 0.0),
            ("0**0", 1.0),
            ("pwr(-8,1/3)", 2.0),
            ("pwrs(-8,1/3)", -2.0),
            ("round(0.5)", 1.0),
            ("floor(-0.5)", -1.0),
            ("select(1.5,10,20,30)", 30.0),
            ("select(0.4,10,20,30)", 10.0),
            ("table(-1,0,0,1,10,2,15)", 0.0),
            ("table(3,0,0,1,10,2,15)", 15.0),
            ("table(0.5,0,0,1,10,2,15)", 5.0),
            ("limit(5,1,3)", 3.0),
            ("limit(1,5,3)", 3.0),
            ("buf(0.5)", 1.0),
            ("u(0)", 0.0),
            ("1==1", 1.0),
            ("1!=2", 1.0),
            ("1<>2", 1.0),
            ("!0.5", 0.0),
            ("if(0.5,1,0)", 1.0),
            ("~0", 1.0),
            ("uramp(-1)", 0.0),
            ("inv(0.7)", 0.0),
            ("xor(1,0)", 0.0),
            ("xor(0,1)", 1.0),
            ("xor(0,0)", 1.0),
            ("xor(1,1)", 0.0),
            ("hypot(3,4)", 5.0),
            ("log10(100)", 2.0),
            ("acos(-5)", std::f64::consts::PI),
            ("asin(-5)", -std::f64::consts::FRAC_PI_2),
            ("acosh(0.5)", 0.0),
            ("cbrt(27)", 3.0),
            ("int(2.7)", 2.0),
            ("ceil(-0.5)", 0.0),
            ("fabs(-3)", 3.0),
            ("square(3)", 9.0),
            ("mod(5.5,2)", 1.5),
            ("5.5%2", 1.5),
            ("1>=1", 1.0),
            ("boltz", 1.3806503e-23),
            ("echarge", 1.602176462e-19),
            ("planck", 6.62620e-34),
            ("kelvin", -273.15),
            ("gmin", 1e-12),
            ("temp", 27.0),
            ("1 + 2 * 3", 7.0),
            ("10/2/5", 1.0),
            ("2*-3", -6.0),
            ("- -3", 3.0),
            ("!1", 0.0),
            ("1<2<3", 1.0),
            ("-2**0.5", 0.0),
            ("2**-0.5", std::f64::consts::FRAC_1_SQRT_2),
        ];
        for (s, want) in cases {
            let e = parse(s, Profile::PARAM).unwrap();
            let got = eval(&e, Profile::PARAM, &env).unwrap_or_else(|err| panic!("{s}: {err}"));
            assert!(
                (got - want).abs() <= 1e-12 * want.abs().max(1e-300),
                "{s} = {got}, want {want}"
            );
        }
    }

    #[test]
    fn oracle_behavioral_values() {
        assert_eq!(evb("2^3"), 0.0);
        assert_eq!(evb("buf(0.5)"), 1.0);
        assert_eq!(evb("-2**2"), 4.0);
        assert_eq!(evb("2**3**2"), 512.0);
        assert_eq!(evb("1|0&0"), 0.0);
        assert_eq!(evb("xor(1,0)"), 1.0);
        assert_eq!(evb("0.5>0.4?7:8"), 7.0);
        assert_eq!(evb("round(-2.5)+int(-2.7)*10"), -23.0);
        assert_eq!(evb("u(0)+uramp(2)*10"), 20.0);
        assert_eq!(evb("table(5,0,0,1,10,2,15)"), 15.0);
        assert_eq!(evb("min(3,1)+max(3,1)*10"), 31.0);
        let e = parse("2^3", Profile::VALUE).unwrap();
        assert_eq!(eval(&e, Profile::VALUE, &NoEnv).unwrap(), 8.0);
    }

    /// Coordinator oracle answers (re/docs/spec/oracle-answers.md).
    #[test]
    fn oracle_edge_cases() {
        let close = |a: f64, b: f64, rel: f64| (a - b).abs() <= rel * b.abs();
        assert!(close(ev("exp(240)"), 9.5147e100, 1e-4));
        assert!(close(ev("exp(710)"), 4.2072e102, 1e-4));
        assert_eq!(ev("exp(-300)"), (-300f64).exp());
        assert!(close(ev("ln(0)"), -231.1249, 1e-5));
        assert!(close(ev("log(-1)"), -8.749e99, 1e-3));
        assert_eq!(ev("ln(1)"), 0.0);
        assert_eq!(ev("0**-1"), 1e200);
        assert_eq!(evb("1/0"), 1e200);
        let e = parse("1/0", Profile::PARAM).unwrap();
        assert!(eval(&e, Profile::PARAM, &NoEnv).is_err());
        assert_eq!(ev("select(1.4,10,20,30)"), 20.0);
        assert_eq!(ev("select(0.6,10,20,30)"), 20.0);
        let e = parse("select(-1,10,20)", Profile::PARAM).unwrap();
        assert!(eval(&e, Profile::PARAM, &NoEnv).is_err());
        let e = parse("select(1,10,20)", Profile::BEHAVIORAL).unwrap();
        assert!(eval(&e, Profile::BEHAVIORAL, &NoEnv).is_err());
        // dnlim(x,y,z) = x for x >= y+z else y + z*exp((x-y-z)/z)
        assert_eq!(ev("dnlim(5,0,1)"), 5.0);
        assert!(close(ev("dnlim(0,0,1)"), (-1f64).exp(), 1e-12));
        assert!(close(ev("uplim(0,0,1)"), -(-1f64).exp(), 1e-12));
        assert_eq!(ev("uplim(-5,0,1)"), -5.0);
        // unsorted table in a B-source: y0 below, y_last above
        assert_eq!(evb("table(0.5,2,15,0,0,1,10)"), 15.0);
        assert_eq!(evb("table(3,2,15,0,0,1,10)"), 10.0);
        assert_eq!(evb("table(1,0,0,1,10,1,20,2,30)"), 10.0);
        assert_eq!(ev("2**0.5**2"), 2f64.powf(0.25));
        assert_eq!(ev("0.4^0.6"), 1.0);
        assert_eq!(ev("-2^2"), 1.0);
        assert_eq!(ev("2>1&1"), 1.0);
        for bad in ["1&&0", "1||0"] {
            assert!(parse(bad, Profile::PARAM).is_err(), "{bad}");
        }
        let e = parse("π", Profile::PARAM).unwrap();
        assert!(eval(&e, Profile::PARAM, &NoEnv).is_err());
    }

    #[test]
    fn table_errors() {
        let e = parse("table(0.5,2,15,0,0,1,10)", Profile::PARAM).unwrap();
        assert_eq!(
            eval(&e, Profile::PARAM, &NoEnv),
            Err(EvalError::TableNotMonotonic)
        );
        let e = parse("table(1,2)", Profile::PARAM).unwrap();
        assert!(eval(&e, Profile::PARAM, &NoEnv).is_err());
    }

    #[test]
    fn strings() {
        let env = MapEnv::new();
        assert_eq!(evs("\"x\" + 1 + 2", &env), Value::Str("x12".into()));
        assert_eq!(evs("1 + 2 + \"y\"", &env), Value::Str("12y".into()));
        assert_eq!(evs("\"v\"+1.5", &env), Value::Str("v1.5".into()));
        assert_eq!(evs("\"w\"+1e-9", &env), Value::Str("w1e-09".into()));
        assert_eq!(
            evs("\"z\"+1/3", &env),
            Value::Str("z0.3333333333333333".into())
        );
        assert_eq!(evs("\"q\"+1000000", &env), Value::Str("q1000000".into()));
        assert_eq!(evs("select(1,\"a\",\"b\")", &env), Value::Str("b".into()));
        assert_eq!(evs("table(\"b\",\"a\",1,\"b\",2)", &env), Value::Num(2.0));
        assert_eq!(evs("\"a\"==\"a\"", &env), Value::Num(1.0));
        let e = parse("\"a\"*2", Profile::PARAM).unwrap();
        assert_eq!(
            eval_value(&e, Profile::PARAM, &env),
            Err(EvalError::NumericExpected)
        );
    }

    #[test]
    fn undefined_and_unknown() {
        let e = parse("foo+1", Profile::PARAM).unwrap();
        assert_eq!(
            eval(&e, Profile::PARAM, &NoEnv),
            Err(EvalError::Undefined("foo".into()))
        );
        let e = parse("bar(1)", Profile::PARAM).unwrap();
        assert_eq!(
            eval(&e, Profile::PARAM, &NoEnv),
            Err(EvalError::UnknownFunction("bar".into()))
        );
        let e = parse("ddt(1)", Profile::BEHAVIORAL).unwrap();
        assert!(matches!(
            eval(&e, Profile::BEHAVIORAL, &NoEnv),
            Err(EvalError::NotAvailable(_))
        ));
        let e = parse("V(a)", Profile::PARAM).unwrap();
        assert!(matches!(
            eval(&e, Profile::PARAM, &NoEnv),
            Err(EvalError::NotAvailable(_))
        ));
        let e = parse("sqrt(1,2)", Profile::PARAM).unwrap();
        assert!(matches!(
            eval(&e, Profile::PARAM, &NoEnv),
            Err(EvalError::Arity { .. })
        ));
    }

    #[test]
    fn user_functions_dynamic_scope() {
        // .param voltage=1 ; .func doubled() {2*voltage} ; in subckt voltage=10
        let mut env = MapEnv::new().with("voltage", 10.0);
        env.add_func(UserFunc {
            name: "doubled".into(),
            params: vec![],
            body: parse("2*voltage", Profile::PARAM).unwrap(),
        });
        env.add_func(UserFunc {
            name: "pythag".into(),
            params: vec!["x".into(), "y".into()],
            body: parse("sqrt(x*x+y*y)", Profile::PARAM).unwrap(),
        });
        env.add_func(UserFunc {
            name: "rec".into(),
            params: vec!["x".into()],
            body: parse("rec(x)", Profile::PARAM).unwrap(),
        });
        assert_eq!(ev_env("doubled()", &env), 20.0);
        assert_eq!(ev_env("pythag(3,4)", &env), 5.0);
        assert_eq!(ev_env("pythag(pythag(3,4),12)", &env), 13.0);
        let e = parse("rec(1)", Profile::PARAM).unwrap();
        assert!(matches!(
            eval(&e, Profile::PARAM, &env),
            Err(EvalError::Recursion(_))
        ));
        let e = parse("pythag(1)", Profile::PARAM).unwrap();
        assert!(matches!(
            eval(&e, Profile::PARAM, &env),
            Err(EvalError::Arity { .. })
        ));
    }

    fn ev_env(s: &str, env: &dyn Env) -> f64 {
        eval(&parse(s, Profile::PARAM).unwrap(), Profile::PARAM, env).unwrap()
    }

    struct CircuitEnv;
    impl Env for CircuitEnv {
        fn voltage(&self, a: &str, b: Option<&str>) -> Option<Lin> {
            let v = |n: &str| match n {
                "a" => Some((2.0, 0)),
                "b" => Some((0.5, 1)),
                _ => None,
            };
            let (va, ia) = v(a)?;
            match b {
                None => Some(Lin::var(va, ia)),
                Some(b) => {
                    let (vb, ib) = v(b)?;
                    Some(Lin {
                        value: va - vb,
                        terms: vec![(ia, 1.0), (ib, -1.0)],
                    })
                }
            }
        }
        fn current(&self, _f: &str, dev: &str) -> Option<Lin> {
            (dev == "v1").then(|| Lin::var(1e-3, 7))
        }
        fn ident(&self, name: &str) -> Option<EnvValue> {
            (name == "time").then_some(EnvValue::Num(1e-6))
        }
        fn host_call(&self, name: &str, args: &[f64]) -> Option<HostResult> {
            (name == "ddt").then(|| HostResult {
                value: args[0] * 1e6,
                partials: vec![1e6],
            })
        }
    }

    fn dual(s: &str) -> Dual {
        eval_dual(
            &parse(s, Profile::BEHAVIORAL).unwrap(),
            Profile::BEHAVIORAL,
            &CircuitEnv,
        )
        .unwrap()
    }

    /// Check analytic derivatives against central finite differences.
    fn check_grad(s: &str) {
        let e = parse(s, Profile::BEHAVIORAL).unwrap();
        let d = eval_dual(&e, Profile::BEHAVIORAL, &CircuitEnv).unwrap();
        for (var, node) in [(0u32, "a"), (1u32, "b")] {
            let h = 1e-6;
            let f = |dx: f64| {
                struct Shift<'a>(&'a str, f64);
                impl Env for Shift<'_> {
                    fn voltage(&self, a: &str, b: Option<&str>) -> Option<Lin> {
                        let v = |n: &str| match n {
                            "a" => Some(2.0 + if self.0 == "a" { self.1 } else { 0.0 }),
                            "b" => Some(0.5 + if self.0 == "b" { self.1 } else { 0.0 }),
                            _ => None,
                        };
                        Some(Lin::constant(v(a)? - b.map(v).unwrap_or(Some(0.0))?))
                    }
                }
                eval(&e, Profile::BEHAVIORAL, &Shift(node, dx)).unwrap()
            };
            let fd = (f(h) - f(-h)) / (2.0 * h);
            let an = d.d(var);
            assert!(
                (fd - an).abs() <= 1e-5 * (1.0 + fd.abs()),
                "{s}: d/d{node} analytic {an} vs fd {fd}"
            );
        }
    }

    #[test]
    fn derivatives() {
        let d = dual("V(a)*V(b)");
        assert_eq!(d.value, 1.0);
        assert_eq!(d.d(0), 0.5);
        assert_eq!(d.d(1), 2.0);
        let d = dual("V(a,b)*2 + I(V1)*1k");
        assert_eq!(d.d(0), 2.0);
        assert_eq!(d.d(1), -2.0);
        assert_eq!(d.d(7), 1000.0);
        let d = dual("ddt(V(a))");
        assert_eq!(d.d(0), 1e6);
        let d = dual("if(V(a)>1, V(b)**2, V(a))");
        assert_eq!(d.d(1), 1.0);
        assert_eq!(d.d(0), 0.0);
        for s in [
            "exp(V(a)/V(b))",
            "V(a)**V(b)",
            "pow(V(a),3)",
            "pwr(V(b)-V(a),1.5)",
            "pwrs(V(b)-V(a),1.5)",
            "sqrt(V(a)*V(b))",
            "ln(V(a)) + log10(V(b))",
            "sin(V(a))*cos(V(b)) + tan(V(b))",
            "atan2(V(a),V(b))",
            "hypot(V(a),V(b))",
            "tanh(V(a)-V(b)) + sinh(V(b)) + cosh(V(a))",
            "V(a)/V(b) - V(b)%V(a)",
            "uplim(V(a),2.2,0.5) + dnlim(V(b),0.7,0.5)",
            "table(V(a),0,0,1,10,3,15)",
            "limit(V(a),V(b),1)",
            "max(V(a),V(b)) + min(V(a),V(b))",
            "abs(V(b)-V(a)) + uramp(V(a)) + square(V(b))",
            "asin(V(b)) + acos(V(b)/2) + atan(V(a)) + asinh(V(a)) + acosh(V(a)) + atanh(V(b))",
            "random(V(a)*3.3) + white(V(b)*7.7)",
            "cbrt(V(a))",
        ] {
            check_grad(s);
        }
    }

    #[test]
    fn random_functions_deterministic() {
        assert_eq!(ev("rand(3.2)"), ev("rand(3.9)"));
        assert_ne!(ev("rand(3)"), ev("rand(4)"));
        let r = ev("rand(17)");
        assert!((0.0..1.0).contains(&r));
        assert_eq!(ev("random(5)"), ev("rand(5)"));
        let w = ev("white(2.5)");
        assert!((-0.5..=0.5).contains(&w));
        // nominal Monte-Carlo values without a random source
        assert_eq!(ev("mc(10,0.1)"), 10.0);
        assert_eq!(ev("gauss(1)"), 0.0);
        assert_eq!(ev("flat(1)"), 0.0);
    }

    #[test]
    fn interp_edges() {
        let pts = [(0.0, 0.0), (1.0, 10.0), (1.0, 20.0), (2.0, 15.0)];
        assert_eq!(interp(&pts, 0.5), (5.0, 10.0));
        assert_eq!(interp(&pts, 1.5).0, 17.5);
        assert_eq!(interp(&pts, -1.0), (0.0, 0.0));
        assert_eq!(interp(&pts, 9.0), (15.0, 0.0));
    }
}
