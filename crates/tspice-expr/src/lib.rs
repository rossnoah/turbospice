//! One expression language for `.param`, B-sources, `.meas` and waveform math.
//!
//! The AST below is the shared contract; parsing/evaluation/differentiation
//! live in this crate and may be extended (add variants, don't rename).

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
