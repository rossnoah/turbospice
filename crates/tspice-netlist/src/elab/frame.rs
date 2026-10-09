//! Parameter scopes ("frames") used during elaboration.
//!
//! Frames chain from a subcircuit instance to its caller, so lookup is
//! dynamic (LTspice resolves `.func` free names and subckt params through the
//! instantiating context). Within a frame the priority is (oracle OQ-H3):
//! fixed values (instance params / `.step` overrides) > `params:` defaults >
//! local `.param` > parent frame.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use tspice_expr::{Env, EnvValue, EvalError, Expr, Profile, RandomFn, UserFunc, Value, eval_value};

use crate::ast::{Arg, ArgKind};
use crate::diag::{DiagCode, Diagnostic};
use crate::source::Span;

/// Deterministic random source for `mc()`/`gauss()`/`flat()`.
#[derive(Debug)]
pub(crate) struct Rng(Cell<u64>);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(Cell::new(seed ^ 0x2545_F491_4F6C_DD1D))
    }
    fn next_u64(&self) -> u64 {
        // xorshift64*
        let mut x = self.0.get().max(1);
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0.set(x);
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn uniform(&self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn normal(&self) -> f64 {
        let u1 = self.uniform().max(1e-300);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

pub(crate) struct Frame<'a> {
    pub parent: Option<&'a Frame<'a>>,
    /// Already-evaluated values: instance parameters, step overrides, `temp`.
    pub values: HashMap<String, Value>,
    /// Unevaluated definitions (`params:` defaults override local `.param`).
    pub defs: HashMap<String, (Arg, Span)>,
    pub funcs: HashMap<String, UserFunc>,
    cache: RefCell<HashMap<String, Value>>,
    busy: RefCell<Vec<String>>,
    failed: RefCell<HashSet<String>>,
    pub sink: &'a RefCell<Vec<Diagnostic>>,
    pub rng: &'a Rng,
    /// `None` means nominal values for Monte-Carlo functions.
    pub monte_carlo: bool,
    pub reject_tails: bool,
}

impl<'a> Frame<'a> {
    pub fn new(
        parent: Option<&'a Frame<'a>>,
        sink: &'a RefCell<Vec<Diagnostic>>,
        rng: &'a Rng,
    ) -> Self {
        Frame {
            parent,
            values: HashMap::new(),
            defs: HashMap::new(),
            funcs: HashMap::new(),
            cache: RefCell::new(HashMap::new()),
            busy: RefCell::new(Vec::new()),
            failed: RefCell::new(HashSet::new()),
            sink,
            rng,
            monte_carlo: parent.is_some_and(|p| p.monte_carlo),
            reject_tails: parent.is_some_and(|p| p.reject_tails),
        }
    }

    pub fn child(&'a self) -> Frame<'a> {
        Frame::new(Some(self), self.sink, self.rng)
    }

    pub fn lookup(&self, name: &str) -> Option<Value> {
        if let Some(v) = self.values.get(name) {
            return Some(v.clone());
        }
        if let Some(v) = self.cache.borrow().get(name) {
            return Some(v.clone());
        }
        if let Some((arg, span)) = self.defs.get(name) {
            if self.failed.borrow().contains(name) {
                return None;
            }
            if self.busy.borrow().iter().any(|b| b == name) {
                let chain = {
                    let busy = self.busy.borrow();
                    let i = busy.iter().position(|b| b == name).unwrap_or(0);
                    let mut c: Vec<String> = busy[i..].to_vec();
                    c.push(name.to_string());
                    c.join(" -> ")
                };
                self.sink.borrow_mut().push(Diagnostic::error(
                    DiagCode::CircularParam,
                    format!("Circular parameter definition: {chain}"),
                    Some(*span),
                ));
                self.failed.borrow_mut().insert(name.to_string());
                return None;
            }
            self.busy.borrow_mut().push(name.to_string());
            let r = self.eval_arg(arg, *span);
            self.busy.borrow_mut().pop();
            return match r {
                Ok(v) => {
                    self.cache.borrow_mut().insert(name.to_string(), v.clone());
                    Some(v)
                }
                Err(()) => {
                    self.failed.borrow_mut().insert(name.to_string());
                    None
                }
            };
        }
        self.parent?.lookup(name)
    }

    /// A `.func` visible from here.
    pub fn find_func(&self, name: &str) -> Option<&UserFunc> {
        self.funcs
            .get(name)
            .or_else(|| self.parent?.find_func(name))
    }

    pub fn error(&self, code: DiagCode, msg: impl Into<String>, span: Span) {
        self.sink
            .borrow_mut()
            .push(Diagnostic::error(code, msg, Some(span)));
    }

    pub fn warn(&self, code: DiagCode, msg: impl Into<String>, span: Span) {
        self.sink
            .borrow_mut()
            .push(Diagnostic::warning(code, msg, Some(span)));
    }

    /// Evaluate an expression; on failure emit one diagnostic (unless a
    /// deeper cause was already reported) and return `Err`.
    pub fn eval_expr(&self, e: &Expr, profile: Profile, span: Span) -> Result<Value, ()> {
        let before = self.sink.borrow().len();
        match eval_value(e, profile, self) {
            Ok(v) => Ok(v),
            Err(err) => {
                if self.sink.borrow().len() == before {
                    let (code, msg) = describe(&err);
                    self.error(code, msg, span);
                }
                Err(())
            }
        }
    }

    /// Evaluate a value argument (word, `{expr}`, string).
    pub fn eval_arg(&self, a: &Arg, _span: Span) -> Result<Value, ()> {
        match &a.kind {
            ArgKind::Word(w) => {
                if w.is_empty() {
                    return Err(());
                }
                let opts = tspice_units::ParseOptions {
                    reject_tails: self.reject_tails,
                };
                match tspice_units::parse_number_with(w, opts) {
                    Ok(v) => Ok(Value::Num(v)),
                    Err(e) => {
                        if w.starts_with(|c: char| {
                            c.is_ascii_digit() || c == '.' || c == '-' || c == '+'
                        }) {
                            self.error(DiagCode::BadValue, format!("Bad value `{w}`: {e}"), a.span);
                            return Err(());
                        }
                        match tspice_expr::parse(w, Profile::PARAM) {
                            Ok(e) => self.eval_expr(&e, Profile::PARAM, a.span),
                            Err(_) => {
                                self.error(DiagCode::BadValue, format!("Bad value `{w}`"), a.span);
                                Err(())
                            }
                        }
                    }
                }
            }
            ArgKind::Expr(e) => match &e.expr {
                Some(x) => self.eval_expr(x, Profile::PARAM, a.span),
                None => Err(()), // syntax error already reported by the parser
            },
            ArgKind::Str(s) => Ok(Value::Str(s.clone())),
            ArgKind::List(l) if !l.is_empty() => self.eval_arg(&l[0], _span),
            _ => {
                self.error(DiagCode::BadValue, "Expected a value here", a.span);
                Err(())
            }
        }
    }

    /// Evaluate to a number.
    /// A value used by an instance is limited to +-1e200 (oracle,
    /// coverage/directives/expr_param_clamp: `{1e250}` gives 1e200 and
    /// `{(1e300*10)/1e100}` too, while `.param a=1e250` keeps its value:
    /// `{a/1e100}` is 1e150).
    pub fn num(&self, a: &Arg) -> Result<f64, ()> {
        match self.eval_arg(a, a.span)? {
            Value::Num(v) => Ok(v.clamp(-tspice_expr::HUGE, tspice_expr::HUGE)),
            Value::Str(_) => {
                self.error(DiagCode::BadValue, "Numeric value expected.", a.span);
                Err(())
            }
        }
    }

    /// Evaluate to text (string params, or numbers formatted `%.16g`).
    pub fn text(&self, a: &Arg) -> Result<String, ()> {
        match &a.kind {
            ArgKind::Word(w) => Ok(w.clone()),
            _ => Ok(self.eval_arg(a, a.span)?.to_text()),
        }
    }
}

/// Human-readable message (LTspice wording where known) for an eval error.
pub(crate) fn describe(err: &EvalError) -> (DiagCode, String) {
    match err {
        EvalError::Undefined(n) => (
            DiagCode::UndefinedParam,
            format!("No such parameter defined: `{n}`"),
        ),
        EvalError::UnknownFunction(n) => (
            DiagCode::UndefinedParam,
            format!("No such function defined: `{n}()`"),
        ),
        e => (DiagCode::BadValue, e.to_string()),
    }
}

impl Env for Frame<'_> {
    fn ident(&self, name: &str) -> Option<EnvValue> {
        self.lookup(name).map(|v| match v {
            Value::Num(x) => EnvValue::Num(x),
            Value::Str(s) => EnvValue::Str(s),
        })
    }
    fn user_func(&self, name: &str) -> Option<&UserFunc> {
        self.find_func(name)
    }
    fn random(&self, f: RandomFn, args: &[f64]) -> Option<f64> {
        if !self.monte_carlo {
            return None;
        }
        Some(match f {
            RandomFn::Mc => args[0] * (1.0 + args[1] * (2.0 * self.rng.uniform() - 1.0)),
            RandomFn::Gauss => args[0] * self.rng.normal(),
            RandomFn::Flat => args[0] * (2.0 * self.rng.uniform() - 1.0),
        })
    }
}
