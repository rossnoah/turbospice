//! Parsed (not yet elaborated) netlist.
//!
//! Every statement keeps its span and its logical-line text, and every
//! argument keeps its span, so diagnostics and editors can point at the
//! source. The original file text is kept in [`crate::source::SourceMap`].

use tspice_expr::Expr;

use crate::diag::Diagnostic;
use crate::source::{FileId, SourceMap, Span};

/// A parsed netlist file (plus anything it textually includes is resolved
/// later, during elaboration).
#[derive(Debug, Clone)]
pub struct Netlist {
    pub sources: SourceMap,
    pub root: FileId,
    pub title: String,
    pub stmts: Vec<Stmt>,
    pub diagnostics: Vec<Diagnostic>,
}

impl Netlist {
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.is_error())
    }
}

/// An expression argument with its source text.
#[derive(Debug, Clone, PartialEq)]
pub struct ExprArg {
    pub src: String,
    /// `None` if the text failed to parse (a diagnostic was emitted).
    pub expr: Option<Expr>,
}

/// One argument of a statement.
#[derive(Debug, Clone, PartialEq)]
pub struct Arg {
    pub kind: ArgKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ArgKind {
    /// Bare word: node name, number, model name, keyword or flag (raw text).
    Word(String),
    /// `{expr}`, `'expr'`, or an unbraced expression after `=`.
    Expr(ExprArg),
    /// `"..."`.
    Str(String),
    /// `key=value`; key is case-folded.
    Assign { key: String, value: Box<Arg> },
    /// `NAME(args)`, e.g. `PULSE(0 1 1n)`, `POLY(2)`, `D(Is=1n)`; name folded.
    Call { name: String, args: Vec<Arg> },
    /// `( ... )` without a name.
    Group(Vec<Arg>),
    /// `a, b, c` after `key=` (e.g. `tc=1m, 2u`, `IC=1,2`).
    List(Vec<Arg>),
}

impl Arg {
    pub fn word(&self) -> Option<&str> {
        match &self.kind {
            ArgKind::Word(w) => Some(w),
            _ => None,
        }
    }
    /// Case-folded word.
    pub fn word_folded(&self) -> Option<String> {
        self.word().map(tspice_expr::fold)
    }
    pub fn is_assign(&self) -> bool {
        matches!(self.kind, ArgKind::Assign { .. })
    }
    pub fn assign(&self) -> Option<(&str, &Arg)> {
        match &self.kind {
            ArgKind::Assign { key, value } => Some((key, value)),
            _ => None,
        }
    }
}

/// A statement (one logical line, or a block for `.subckt`/`.lib` sections).
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
    /// Logical-line text (after continuation joining, comments removed).
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    Element(ElementStmt),
    Subckt(SubcktDef),
    Model(ModelStmt),
    Param(Vec<ParamDef>),
    Func(FuncDef),
    Include {
        path: String,
        path_span: Span,
    },
    /// `.lib file [section]`.
    Lib {
        path: String,
        section: Option<String>,
        path_span: Span,
    },
    /// `.lib name` ... `.endl` inside a library file.
    LibSection {
        name: String,
        body: Vec<Stmt>,
    },
    Step(StepStmt),
    /// `.temp t1 [t2 ...]`.
    Temp(Vec<Arg>),
    /// `.options` entries: (folded name, value).
    Options(Vec<(String, Option<Arg>)>),
    Analysis(AnalysisStmt),
    Ic(Vec<IcItem>),
    Nodeset(Vec<IcItem>),
    /// `.save` traces, raw text (e.g. `V(out)`, `I(*)`).
    Save(Vec<String>),
    Meas(MeasStmt),
    Four(Vec<Arg>),
    Global(Vec<String>),
    /// `.machine` ... `.endmachine`, kept as text lines.
    Machine(Vec<String>),
    /// `.digital` ... `.enddigital` (TurboSpice extension,
    /// docs/spec/digital.md), kept as text lines.
    Digital(Vec<String>),
    /// Directives we keep but do not interpret (`.backanno`, `.wave`, `.net`,
    /// `.savebias`, `.loadbias`, `.savestate`, `.loadstate`, `.keepnode`,
    /// `.text`, ...). Name is folded, without the dot.
    Other {
        name: String,
        args: Vec<Arg>,
    },
    End,
}

/// An element (device instance) line.
#[derive(Debug, Clone, PartialEq)]
pub struct ElementStmt {
    /// Instance name as written (`R1`, `Xu1`).
    pub name: String,
    pub name_span: Span,
    /// Case-folded first character (`r`, `x`, `@`, ...).
    pub letter: char,
    pub args: Vec<Arg>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubcktDef {
    pub name: String,
    pub name_span: Span,
    pub ports: Vec<(String, Span)>,
    /// `params:` defaults.
    pub params: Vec<ParamDef>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelStmt {
    /// Name as written, or a `{string expression}`.
    pub name: Arg,
    /// `ako:` source model name.
    pub ako: Option<String>,
    /// Folded type keyword (`d`, `npn`, `nmos`, ...), if given.
    pub kind: Option<String>,
    pub params: Vec<Arg>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParamDef {
    /// Folded name.
    pub name: String,
    pub value: Arg,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FuncDef {
    pub name: String,
    pub params: Vec<String>,
    pub body: ExprArg,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StepMode {
    Lin,
    Oct,
    Dec,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StepTarget {
    Param(String),
    Temp,
    /// Independent source name (folded).
    Source(String),
    /// `<type> <model>(<param>)`, all folded.
    Model {
        kind: String,
        model: String,
        param: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum StepValues {
    /// start, stop, increment (lin) or points per octave/decade.
    Range {
        mode: StepMode,
        start: Arg,
        stop: Arg,
        incr: Arg,
    },
    List(Vec<Arg>),
    File(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct StepStmt {
    pub target: StepTarget,
    pub values: StepValues,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SweepStmt {
    /// `.ac`/`.noise` `lin|oct|dec N fstart fstop`.
    Points {
        mode: StepMode,
        n: Arg,
        start: Arg,
        stop: Arg,
    },
    /// `.dc` `[lin|oct|dec] start stop incr`.
    Range {
        mode: StepMode,
        start: Arg,
        stop: Arg,
        incr: Arg,
    },
    List(Vec<Arg>),
    File(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum OutputSpec {
    Voltage(String, Option<String>),
    Current(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum AnalysisStmt {
    Op,
    Tran {
        values: Vec<Arg>,
        flags: Vec<String>,
        named: Vec<(String, Arg)>,
    },
    Ac(SweepStmt),
    Dc(Vec<(String, SweepStmt)>),
    Noise {
        output: OutputSpec,
        source: String,
        sweep: SweepStmt,
    },
    Tf {
        output: OutputSpec,
        source: String,
    },
    Fra {
        args: Vec<Arg>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum IcTarget {
    Voltage(String, Option<String>),
    Current(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct IcItem {
    pub target: IcTarget,
    pub value: Arg,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeasStmt {
    /// Folded analysis keyword if given (`tran`, `ac`, ...).
    pub analysis: Option<String>,
    /// Folded measurement name.
    pub name: String,
    /// Remainder of the statement, verbatim.
    pub body: String,
}
