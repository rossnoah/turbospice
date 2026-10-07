//! One expression language for `.param`, B-sources, `.meas` and waveform math.
//!
//! The AST below is the shared contract; parsing/evaluation/differentiation
//! live in this crate and may be extended (add variants, don't rename).
//!
//! * [`parse`] / [`parse_prefix`] turn text into an [`Expr`] for a [`Profile`]
//!   (the profile decides what `^` means).
//! * [`eval`], [`eval_value`] and [`eval_dual`] evaluate against an [`Env`];
//!   [`eval_dual`] also returns partial derivatives (B-source Jacobians).
//! * [`Expr`] has helpers for elaboration: substitution, node renaming,
//!   `.func` inlining and constant folding.

mod eval;
mod lexer;
mod num;
mod parser;
mod transform;

pub use eval::{
    BUILTINS, EXP_LIMIT, Env, EnvValue, EvalError, HUGE, HostResult, LN_FLOOR, MapEnv, NoEnv,
    RandomFn, UserFunc, Value, dnlim_fn, eval, eval_dual, eval_generic, eval_value, exp_fn, interp,
    is_builtin, is_host_function, ln_fn, rand_fn, random_fn, rpow, truthy, uplim_fn, white_fn,
};
pub use lexer::{fold, is_ident_char, is_ident_start};
pub use num::{Dual, Lin, Num, VarId};
pub use parser::{ParseError, is_current_func, parse, parse_prefix};

/// Expression AST.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    /// Identifier: parameter name, `time`, `temp`, `pi`, ... (lower-case).
    Ident(String),
    /// `V(a)` or `V(a,b)` (node names, lower-case, hierarchical).
    Voltage(String, Option<String>),
    /// `I(Vx)`, `Ix(Q1)` etc: (function name lower-case, device name).
    Current(String, String),
    Unary(UnaryOp, Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    /// `if(c,a,b)` and friends are ordinary calls.
    Call(String, Vec<Expr>),
    /// `c ? a : b`
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>),
    /// String literal `"..."` (string parameters, file names).
    Str(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Plus,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    /// `**` (and `^` where LTspice treats it as power)
    Pow,
    /// `^` as boolean XOR (LTspice B-source semantics; see spec)
    Xor,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
    Mod,
}

/// Which evaluator family an expression belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProfileKind {
    /// `.param`, `{...}` values, model parameters, `.func` bodies.
    Param,
    /// B-sources, E/G `value=`, `Q=`, `Flux=`, `Trigger=`.
    Behavioral,
    /// `Laplace=` (function of `s`).
    Laplace,
    /// Waveform viewer / `.meas`.
    Waveform,
}

/// Parsing/evaluation profile. Semantics differ per context (expressions.md):
/// `^` is XOR in `.param`, B-sources and real waveform data but power in
/// Laplace, complex waveform data and (oracle) E/G `value={...}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Profile {
    pub kind: ProfileKind,
    /// `^` means exponentiation (else Boolean XOR).
    pub caret_power: bool,
}

impl Profile {
    pub const PARAM: Profile = Profile {
        kind: ProfileKind::Param,
        caret_power: false,
    };
    pub const BEHAVIORAL: Profile = Profile {
        kind: ProfileKind::Behavioral,
        caret_power: false,
    };
    /// E/G/F/H `value={...}`: behavioral, but LTspice treats `^` as power
    /// there ("The caret character means exponentiation in this context").
    pub const VALUE: Profile = Profile {
        kind: ProfileKind::Behavioral,
        caret_power: true,
    };
    pub const LAPLACE: Profile = Profile {
        kind: ProfileKind::Laplace,
        caret_power: true,
    };
    pub const WAVEFORM: Profile = Profile {
        kind: ProfileKind::Waveform,
        caret_power: false,
    };
    pub const WAVEFORM_COMPLEX: Profile = Profile {
        kind: ProfileKind::Waveform,
        caret_power: true,
    };

    pub fn caret_is_power(&self) -> bool {
        self.caret_power
    }

    /// Whether `V(...)`/`I(...)` are parsed as circuit accesses. Always true:
    /// the evaluator reports them as unavailable where they don't apply.
    pub fn circuit_access(&self) -> bool {
        true
    }
}

impl Expr {
    pub fn num(v: f64) -> Expr {
        Expr::Num(v)
    }
    pub fn ident(s: &str) -> Expr {
        Expr::Ident(fold(s))
    }
    pub fn bin(op: BinaryOp, a: Expr, b: Expr) -> Expr {
        Expr::Binary(op, Box::new(a), Box::new(b))
    }
    pub fn call(name: &str, args: Vec<Expr>) -> Expr {
        Expr::Call(fold(name), args)
    }
    /// The numeric value if this is a literal.
    pub fn as_num(&self) -> Option<f64> {
        match self {
            Expr::Num(v) => Some(*v),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_round_trip() {
        for s in [
            "1+2*3",
            "(1+2)*3",
            "-x**2",
            "2**3**2",
            "(2**3)**2",
            "a?b:c?d:e",
            "(a?b:c)+1",
            "V(out,x1:n2)*I(v1)",
            "max(1,2)+if(a>b,c,d)",
            "1|0&0",
            "1|(0&0)",
            "a-(b-c)",
            "a/(b*c)",
            "\"str\"+1",
            "!(a&b)",
            "-(a+b)",
            "1e-15*x",
        ] {
            let e = parse(s, Profile::BEHAVIORAL).unwrap();
            let printed = e.to_string();
            let back = parse(&printed, Profile::BEHAVIORAL).unwrap();
            assert_eq!(e, back, "{s} -> {printed}");
        }
    }

    #[test]
    fn display_values() {
        let e = parse("V(a)*2+1k", Profile::BEHAVIORAL).unwrap();
        assert_eq!(e.to_string(), "V(a)*2+1000");
        let e = parse("2^3", Profile::BEHAVIORAL).unwrap();
        assert_eq!(e.to_string(), "2^3");
    }
}
