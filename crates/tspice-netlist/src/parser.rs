//! Statement parser for the LTspice netlist dialect.

use std::path::{Path, PathBuf};

use tspice_expr::{Profile, fold, parse_prefix};

use crate::ast::*;
use crate::diag::{DiagCode, Diagnostic};
use crate::lines::{LogicalLine, split};
use crate::source::{FileId, SourceFile, SourceMap, Span, decode};

/// Element letters LTspice documents (lexical.md §2).
pub const ELEMENT_LETTERS: &str = "abcdefghijklmopqrstuvwxyz@&";

/// Parse netlist text. The first line is the title.
pub fn parse_str(text: &str, path: impl Into<PathBuf>) -> Netlist {
    let mut sources = SourceMap::default();
    let root = sources.add(SourceFile::new(
        path.into(),
        text.to_string(),
        crate::source::Encoding::Utf8,
    ));
    let (title, stmts, diagnostics) = parse_source(&sources, root, true);
    Netlist {
        sources,
        root,
        title,
        stmts,
        diagnostics,
    }
}

/// Read (with encoding detection) and parse a netlist file.
pub fn parse_file(path: impl AsRef<Path>) -> std::io::Result<Netlist> {
    let path = path.as_ref();
    let bytes = std::fs::read(path)?;
    let (text, enc) = decode(&bytes);
    let mut sources = SourceMap::default();
    let abs = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let root = sources.add(SourceFile::new(abs, text, enc));
    let (title, stmts, diagnostics) = parse_source(&sources, root, true);
    Ok(Netlist {
        sources,
        root,
        title,
        stmts,
        diagnostics,
    })
}

/// Parse one file of a source map into statements.
pub fn parse_source(
    sources: &SourceMap,
    file: FileId,
    has_title: bool,
) -> (String, Vec<Stmt>, Vec<Diagnostic>) {
    let f = sources.get(file);
    let split = split(file, &f.text, has_title);
    let title = split.title.map(|t| t.0).unwrap_or_default();
    let has_endl = split.lines.iter().any(|l| {
        let t: String = l.text.trim_start().chars().take(5).collect();
        fold(&t) == ".endl"
    });
    let mut p = StmtParser {
        diags: Vec::new(),
        has_endl,
        src: &f.text,
    };
    let stmts = p.parse_lines(&split.lines);
    (title, stmts, p.diags)
}

struct Frame {
    kind: FrameKind,
    stmts: Vec<Stmt>,
    span: Span,
    text: String,
}

enum FrameKind {
    Root,
    Subckt(SubcktDef),
    Section(String),
}

struct StmtParser<'a> {
    diags: Vec<Diagnostic>,
    has_endl: bool,
    /// The file's text (for what the line splitter dropped: comments).
    src: &'a str,
}

/// What a single line parsed to.
#[allow(clippy::large_enum_variant)]
enum Parsed {
    Stmt(StmtKind),
    SubcktStart(SubcktDef),
    Ends(Option<String>),
    SectionStart(String),
    Endl,
    MachineStart,
    DigitalStart,
    Nothing,
}

impl StmtParser<'_> {
    /// `.digital` lines: warn about a `;` used as a list separator
    /// (`data=1;2;3`), which starts a comment and silently cuts the list.
    /// Each physical piece of the line is checked (`data=3,` then
    /// `+ 4;5` on a continuation line).
    fn semicolon_list(&mut self, l: &LogicalLine) {
        for (i, &(t0, _)) in l.map.iter().enumerate() {
            let t1 = l.map.get(i + 1).map_or(l.text.len(), |m| m.0 as usize);
            let piece = l.text.get(t0 as usize..t1).unwrap_or("");
            let end = t0 as usize + piece.trim_end().len();
            if end <= t0 as usize {
                continue;
            }
            let at = l.file_offset(end - 1) + 1;
            let Some(tail) = self.src.get(at..) else {
                continue;
            };
            let tail = tail.split('\n').next().unwrap_or("");
            let Some(comment) = tail.strip_prefix(';') else {
                continue; // nothing dropped, or whitespace before the `;`
            };
            if let Some(w) = crate::elab::digital_semicolon_list(&l.text[..end], comment) {
                self.diags.push(Diagnostic::warning(
                    DiagCode::Syntax,
                    w,
                    Some(l.full_span()),
                ));
                return;
            }
        }
    }

    fn parse_lines(&mut self, lines: &[LogicalLine]) -> Vec<Stmt> {
        let mut stack = vec![Frame {
            kind: FrameKind::Root,
            stmts: Vec::new(),
            span: Span::default(),
            text: String::new(),
        }];
        let mut i = 0;
        while i < lines.len() {
            let line = &lines[i];
            i += 1;
            let span = line.full_span();
            match self.parse_line(line) {
                Parsed::Stmt(StmtKind::End) => {
                    // LTspice ignores everything after `.end` (in an included
                    // file, only the rest of that file; oracle, answers.md).
                    let rest = lines.len() - i;
                    if rest > 0 {
                        self.diags.push(Diagnostic {
                            severity: crate::diag::Severity::Note,
                            code: DiagCode::Ignored,
                            message: format!(
                                "{rest} statement{} after .end ignored",
                                if rest == 1 { "" } else { "s" }
                            ),
                            span: Some(lines[i].full_span()),
                            notes: Vec::new(),
                        });
                    }
                    break;
                }
                Parsed::Stmt(kind) => stack.last_mut().unwrap().stmts.push(Stmt {
                    kind,
                    span,
                    text: line.text.clone(),
                }),
                Parsed::SubcktStart(def) => stack.push(Frame {
                    kind: FrameKind::Subckt(def),
                    stmts: Vec::new(),
                    span,
                    text: line.text.clone(),
                }),
                Parsed::SectionStart(name) => stack.push(Frame {
                    kind: FrameKind::Section(name),
                    stmts: Vec::new(),
                    span,
                    text: line.text.clone(),
                }),
                Parsed::Ends(name) => {
                    if matches!(stack.last().unwrap().kind, FrameKind::Subckt(_)) {
                        let fr = stack.pop().unwrap();
                        if let (FrameKind::Subckt(def), Some(n)) = (&fr.kind, &name)
                            && fold(n) != def.name
                        {
                            self.diags.push(Diagnostic::warning(
                                DiagCode::Syntax,
                                format!(".ends {n} does not match .subckt {}", def.name),
                                Some(span),
                            ));
                        }
                        close_frame(fr, &mut stack);
                    } else {
                        self.diags.push(Diagnostic::warning(
                            DiagCode::Syntax,
                            ".ends without .subckt (ignored)",
                            Some(span),
                        ));
                    }
                }
                Parsed::Endl => {
                    if matches!(stack.last().unwrap().kind, FrameKind::Section(_)) {
                        let fr = stack.pop().unwrap();
                        close_frame(fr, &mut stack);
                    } else if stack
                        .iter()
                        .any(|f| matches!(f.kind, FrameKind::Section(_)))
                    {
                        // Unterminated subckt inside a section: close up to the section.
                        while !matches!(stack.last().unwrap().kind, FrameKind::Section(_)) {
                            let fr = stack.pop().unwrap();
                            self.diags.push(Diagnostic::error(
                                DiagCode::Syntax,
                                "missing .ends",
                                Some(fr.span),
                            ));
                            close_frame(fr, &mut stack);
                        }
                        let fr = stack.pop().unwrap();
                        close_frame(fr, &mut stack);
                    }
                    // A stray .endl is ignored.
                }
                Parsed::MachineStart => {
                    let mut body = Vec::new();
                    let start_span = span;
                    let mut closed = false;
                    while i < lines.len() {
                        let l = &lines[i];
                        i += 1;
                        let t = fold(l.text.trim());
                        if t.starts_with(".endmach") {
                            closed = true;
                            break;
                        }
                        body.push(l.text.clone());
                    }
                    if !closed {
                        self.diags.push(Diagnostic::error(
                            DiagCode::Syntax,
                            "missing .endmachine",
                            Some(start_span),
                        ));
                    }
                    stack.last_mut().unwrap().stmts.push(Stmt {
                        kind: StmtKind::Machine(body),
                        span: start_span,
                        text: line.text.clone(),
                    });
                }
                Parsed::DigitalStart => {
                    // TurboSpice extension (docs/spec/digital.md): the body is
                    // our own syntax, kept as text lines for the elaborator
                    let mut body = Vec::new();
                    let start_span = span;
                    let mut closed = false;
                    while i < lines.len() {
                        let l = &lines[i];
                        i += 1;
                        let t = fold(l.text.trim());
                        if t.starts_with(".enddigital") {
                            closed = true;
                            break;
                        }
                        self.semicolon_list(l);
                        body.push(l.text.clone());
                    }
                    if !closed {
                        self.diags.push(Diagnostic::error(
                            DiagCode::Syntax,
                            "missing .enddigital",
                            Some(start_span),
                        ));
                    }
                    stack.last_mut().unwrap().stmts.push(Stmt {
                        kind: StmtKind::Digital(body),
                        span: start_span,
                        text: line.text.clone(),
                    });
                }
                Parsed::Nothing => {}
            }
        }
        while stack.len() > 1 {
            let fr = stack.pop().unwrap();
            let msg = match &fr.kind {
                FrameKind::Subckt(d) => format!("missing .ends for .subckt {}", d.name),
                FrameKind::Section(n) => format!("missing .endl for .lib section {n}"),
                FrameKind::Root => unreachable!(),
            };
            self.diags
                .push(Diagnostic::error(DiagCode::Syntax, msg, Some(fr.span)));
            close_frame(fr, &mut stack);
        }
        stack.pop().unwrap().stmts
    }

    fn parse_line(&mut self, line: &LogicalLine) -> Parsed {
        let text = line.text.as_str();
        let first = text.chars().next().unwrap_or(' ');
        if first == '.' {
            return self.directive(line);
        }
        let letter = fold(&first.to_string()).chars().next().unwrap_or(first);
        let mut c = Cursor::new(line);
        let (name, s, e) = c.read_name();
        let name_span = line.span(s, e);
        if !first.is_ascii() && first.is_alphabetic() {
            self.diags.push(Diagnostic::warning(
                DiagCode::UnknownElement,
                format!("Unsupported proprietary element `{name}`"),
                Some(name_span),
            ));
            let args = c.args(letter, &mut self.diags);
            return Parsed::Stmt(StmtKind::Element(ElementStmt {
                name,
                name_span,
                letter,
                args,
            }));
        }
        if !ELEMENT_LETTERS.contains(letter) {
            let msg = if first.is_alphabetic() {
                format!(
                    "Expected device instantiation or directive here. (unknown element type `{first}` in `{name}`)"
                )
            } else {
                format!("Unrecognized statement starting with `{first}`")
            };
            self.diags.push(Diagnostic::error(
                DiagCode::UnknownElement,
                msg,
                Some(name_span),
            ));
            return Parsed::Nothing;
        }
        let args = c.args(letter, &mut self.diags);
        Parsed::Stmt(StmtKind::Element(ElementStmt {
            name,
            name_span,
            letter,
            args,
        }))
    }

    fn directive(&mut self, line: &LogicalLine) -> Parsed {
        let mut c = Cursor::new(line);
        c.pos = 1;
        let (raw, s, e) = c.read_name();
        let name = fold(&raw);
        let name_span = line.span(s.saturating_sub(1), e);
        let d = &mut self.diags;
        match name.as_str() {
            "end" => Parsed::Stmt(StmtKind::End),
            "ends" => {
                c.skip_ws();
                let (n, _, _) = c.read_name();
                Parsed::Ends((!n.is_empty()).then_some(n))
            }
            "endl" => Parsed::Endl,
            n if n.starts_with("ends") => {
                d.push(Diagnostic::warning(
                    DiagCode::Syntax,
                    format!("`.{raw}` read as `.ends`"),
                    Some(name_span),
                ));
                Parsed::Ends(None)
            }
            "mach" | "machine" => Parsed::MachineStart,
            "digital" => Parsed::DigitalStart,
            "enddigital" => {
                d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    ".enddigital without .digital",
                    Some(name_span),
                ));
                Parsed::Nothing
            }
            "endmach" | "endmachine" => {
                d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    ".endmachine without .machine",
                    Some(name_span),
                ));
                Parsed::Nothing
            }
            "param" | "params" => Parsed::Stmt(StmtKind::Param(c.param_defs(d))),
            "func" => match c.func_def(d) {
                Some(f) => Parsed::Stmt(StmtKind::Func(f)),
                None => Parsed::Nothing,
            },
            "subckt" => match c.subckt_header(d) {
                Some(def) => Parsed::SubcktStart(def),
                None => Parsed::Nothing,
            },
            "model" => match c.model(d) {
                Some(m) => Parsed::Stmt(StmtKind::Model(m)),
                None => Parsed::Nothing,
            },
            // `.loadbias file` reads the `.nodeset` (or user-edited `.ic`)
            // lines written by `.savebias`: the file is included
            "include" | "inc" | "loadbias" => {
                let (path, sp) = c.rest_path();
                if path.is_empty() {
                    d.push(Diagnostic::error(
                        DiagCode::Syntax,
                        "missing file name",
                        Some(name_span),
                    ));
                    return Parsed::Nothing;
                }
                Parsed::Stmt(StmtKind::Include {
                    path,
                    path_span: sp,
                })
            }
            "lib" => {
                c.skip_ws();
                let quoted = matches!(c.peek(), Some('"') | Some('\''));
                if quoted {
                    let (path, sp) = c.quoted_path();
                    c.skip_ws();
                    let (sec, _, _) = c.read_name();
                    return Parsed::Stmt(StmtKind::Lib {
                        path,
                        section: (!sec.is_empty()).then(|| fold(&sec)),
                        path_span: sp,
                    });
                }
                let (rest, sp) = c.rest_path();
                if rest.is_empty() {
                    d.push(Diagnostic::error(
                        DiagCode::Syntax,
                        "missing library name",
                        Some(name_span),
                    ));
                    return Parsed::Nothing;
                }
                if self.has_endl && !rest.contains(char::is_whitespace) {
                    return Parsed::SectionStart(fold(&rest));
                }
                // Oracle: an unquoted name takes the whole rest of the line
                // (`.lib a.lib sec` looks for a file named "a.lib sec").
                Parsed::Stmt(StmtKind::Lib {
                    path: rest,
                    section: None,
                    path_span: sp,
                })
            }
            "step" => match c.step(d, name_span) {
                Some(s) => Parsed::Stmt(StmtKind::Step(s)),
                None => Parsed::Nothing,
            },
            "temp" => Parsed::Stmt(StmtKind::Temp(c.args('.', d))),
            "option" | "options" | "opt" | "opts" => {
                let mut out: Vec<(String, Option<Arg>)> = Vec::new();
                for a in c.args('.', d) {
                    match a.kind {
                        // `.option reltol 1e-4` (no `=`) is accepted (oracle).
                        ArgKind::Word(ref w)
                            if tspice_units::is_number(w)
                                && matches!(out.last(), Some((_, None))) =>
                        {
                            out.last_mut().unwrap().1 = Some(a);
                        }
                        ArgKind::Word(w) => out.push((fold(&w), None)),
                        ArgKind::Assign { key, value } => out.push((key, Some(*value))),
                        _ => d.push(Diagnostic::error(
                            DiagCode::Syntax,
                            "expected option name",
                            Some(a.span),
                        )),
                    }
                }
                Parsed::Stmt(StmtKind::Options(out))
            }
            "op" => Parsed::Stmt(StmtKind::Analysis(AnalysisStmt::Op)),
            "tran" => {
                let mut values = Vec::new();
                let mut flags = Vec::new();
                let mut named = Vec::new();
                for a in c.args('.', d) {
                    match &a.kind {
                        ArgKind::Word(w) if tspice_units::is_number(w) => values.push(a),
                        ArgKind::Word(w) => flags.push(fold(w)),
                        ArgKind::Expr(_) => values.push(a),
                        ArgKind::Assign { key, value } => {
                            named.push((key.clone(), (**value).clone()))
                        }
                        _ => d.push(Diagnostic::error(
                            DiagCode::Syntax,
                            "unexpected argument to .tran",
                            Some(a.span),
                        )),
                    }
                }
                if values.is_empty() {
                    d.push(Diagnostic::error(
                        DiagCode::Syntax,
                        ".tran requires a stop time",
                        Some(name_span),
                    ));
                }
                Parsed::Stmt(StmtKind::Analysis(AnalysisStmt::Tran {
                    values,
                    flags,
                    named,
                }))
            }
            "ac" => {
                let args = c.args('.', d);
                match freq_sweep(&args, 0, name_span, d) {
                    Some((sw, _)) => Parsed::Stmt(StmtKind::Analysis(AnalysisStmt::Ac(sw))),
                    None => Parsed::Nothing,
                }
            }
            "dc" => {
                let args = c.args('.', d);
                match dc_sweeps(&args, name_span, d) {
                    Some(s) => Parsed::Stmt(StmtKind::Analysis(AnalysisStmt::Dc(s))),
                    None => Parsed::Nothing,
                }
            }
            "noise" => {
                let args = c.args('.', d);
                let out = args.first().and_then(output_spec);
                let src = args.get(1).and_then(|a| a.word_folded());
                match (out, src) {
                    (Some(output), Some(source)) => match freq_sweep(&args, 2, name_span, d) {
                        Some((sweep, _)) => Parsed::Stmt(StmtKind::Analysis(AnalysisStmt::Noise {
                            output,
                            source,
                            sweep,
                        })),
                        None => Parsed::Nothing,
                    },
                    _ => {
                        d.push(Diagnostic::error(
                            DiagCode::Syntax,
                            "expected .noise V(out[,ref]) <src> <sweep>",
                            Some(name_span),
                        ));
                        Parsed::Nothing
                    }
                }
            }
            "tf" => {
                let args = c.args('.', d);
                let out = args.first().and_then(output_spec);
                let src = args.get(1).and_then(|a| a.word_folded());
                match (out, src) {
                    (Some(output), Some(source)) => {
                        Parsed::Stmt(StmtKind::Analysis(AnalysisStmt::Tf { output, source }))
                    }
                    _ => {
                        d.push(Diagnostic::error(
                            DiagCode::Syntax,
                            "expected .tf V(out[,ref])|I(Vx) <src>",
                            Some(name_span),
                        ));
                        Parsed::Nothing
                    }
                }
            }
            "fra" => Parsed::Stmt(StmtKind::Analysis(AnalysisStmt::Fra {
                args: c.args('.', d),
            })),
            "ic" | "nodeset" => {
                let items = c.ic_items(d);
                if name == "ic" {
                    Parsed::Stmt(StmtKind::Ic(items))
                } else {
                    Parsed::Stmt(StmtKind::Nodeset(items))
                }
            }
            "save" => {
                let traces = split_traces(&line.text[c.pos..]);
                if traces.iter().any(|t| fold(t) == "all") {
                    d.push(Diagnostic::error(
                        DiagCode::Syntax,
                        "syntax error: `.save all` is not supported in the LTspice dialect",
                        Some(name_span),
                    ));
                }
                Parsed::Stmt(StmtKind::Save(traces))
            }
            "meas" | "measure" => {
                c.skip_ws();
                let (w1, _, _) = c.read_name();
                let f1 = fold(&w1);
                let (analysis, name) =
                    if matches!(f1.as_str(), "tran" | "ac" | "dc" | "op" | "tf" | "noise") {
                        c.skip_ws();
                        let (w2, _, _) = c.read_name();
                        (Some(f1), fold(&w2))
                    } else {
                        (None, f1)
                    };
                if name.is_empty() {
                    d.push(Diagnostic::error(
                        DiagCode::Syntax,
                        "missing .meas name",
                        Some(name_span),
                    ));
                    return Parsed::Nothing;
                }
                let body = line.text[c.pos..].trim().to_string();
                Parsed::Stmt(StmtKind::Meas(MeasStmt {
                    analysis,
                    name,
                    body,
                }))
            }
            "four" | "fourier" => Parsed::Stmt(StmtKind::Four(c.args('.', d))),
            "global" => {
                let names = c
                    .args('.', d)
                    .into_iter()
                    .filter_map(|a| a.word_folded())
                    .collect();
                Parsed::Stmt(StmtKind::Global(names))
            }
            "backanno" | "wave" | "net" | "savebias" | "savestate" | "loadstate" | "timedomain"
            | "keepnode" | "text" | "print" | "plot" | "width" | "probe" | "state" | "rule"
            | "output" => Parsed::Stmt(StmtKind::Other {
                name,
                args: c.args('.', d),
            }),
            _ => {
                d.push(Diagnostic::error(
                    DiagCode::UnknownDirective,
                    format!("Expected device instantiation or directive here. (unknown dot command `.{raw}`)"),
                    Some(name_span),
                ));
                Parsed::Stmt(StmtKind::Other {
                    name,
                    args: c.args('.', d),
                })
            }
        }
    }
}

fn close_frame(fr: Frame, stack: &mut [Frame]) {
    let parent = stack.last_mut().unwrap();
    let kind = match fr.kind {
        FrameKind::Subckt(mut def) => {
            def.body = fr.stmts;
            StmtKind::Subckt(def)
        }
        FrameKind::Section(name) => StmtKind::LibSection {
            name,
            body: fr.stmts,
        },
        FrameKind::Root => unreachable!(),
    };
    parent.stmts.push(Stmt {
        kind,
        span: fr.span,
        text: fr.text,
    });
}

/// `V(out)`, `V(a,b)` or `I(Vx)` argument.
pub(crate) fn output_spec(a: &Arg) -> Option<OutputSpec> {
    match &a.kind {
        ArgKind::Call { name, args } if name == "v" => {
            let n1 = args.first()?.word_folded()?;
            let n2 = args.get(1).and_then(|x| x.word_folded());
            Some(OutputSpec::Voltage(n1, n2))
        }
        ArgKind::Call { name, args } if name == "i" => {
            Some(OutputSpec::Current(args.first()?.word_folded()?))
        }
        _ => None,
    }
}

/// `.ac`/`.noise` sweep starting at `args[i]`. Returns the sweep and the
/// index after it.
fn freq_sweep(
    args: &[Arg],
    i: usize,
    span: Span,
    d: &mut Vec<Diagnostic>,
) -> Option<(SweepStmt, usize)> {
    let Some(first) = args.get(i) else {
        d.push(Diagnostic::error(
            DiagCode::Syntax,
            "expected oct|dec|lin|list|file=",
            Some(span),
        ));
        return None;
    };
    if let Some(("file", v)) = first.assign() {
        return Some((SweepStmt::File(arg_text(v)), i + 1));
    }
    let mode = match first.word_folded().as_deref() {
        Some("dec") => StepMode::Dec,
        Some("oct") => StepMode::Oct,
        Some("lin") => StepMode::Lin,
        Some("list") => {
            let vals: Vec<Arg> = args[i + 1..].to_vec();
            if vals.is_empty() {
                d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    "Expected list of expressions/numbers here.",
                    Some(first.span),
                ));
                return None;
            }
            return Some((SweepStmt::List(vals), args.len()));
        }
        _ => {
            d.push(Diagnostic::error(
                DiagCode::Syntax,
                "expected oct, dec, lin, list or file=",
                Some(first.span),
            ));
            return None;
        }
    };
    if args.len() < i + 4 {
        d.push(Diagnostic::error(
            DiagCode::Syntax,
            "expected <Nsteps> <StartFreq> <EndFreq>",
            Some(first.span),
        ));
        return None;
    }
    Some((
        SweepStmt::Points {
            mode,
            n: args[i + 1].clone(),
            start: args[i + 2].clone(),
            stop: args[i + 3].clone(),
        },
        i + 4,
    ))
}

fn is_value_arg(a: &Arg) -> bool {
    match &a.kind {
        ArgKind::Word(w) => tspice_units::is_number(w),
        ArgKind::Expr(_) => true,
        _ => false,
    }
}

fn dc_sweeps(
    args: &[Arg],
    span: Span,
    d: &mut Vec<Diagnostic>,
) -> Option<Vec<(String, SweepStmt)>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let mut mode = StepMode::Lin;
        if let Some(m) = args[i].word_folded() {
            match m.as_str() {
                "lin" => {
                    i += 1;
                }
                "oct" => {
                    mode = StepMode::Oct;
                    i += 1;
                }
                "dec" => {
                    mode = StepMode::Dec;
                    i += 1;
                }
                _ => {}
            }
        }
        let Some(src) = args.get(i).and_then(|a| a.word_folded()) else {
            d.push(Diagnostic::error(
                DiagCode::Syntax,
                "expected a source name in .dc",
                Some(args.get(i).map(|a| a.span).unwrap_or(span)),
            ));
            return None;
        };
        i += 1;
        match args.get(i) {
            Some(a) if a.word_folded().as_deref() == Some("list") => {
                i += 1;
                let start = i;
                while i < args.len() && is_value_arg(&args[i]) {
                    i += 1;
                }
                if i == start {
                    d.push(Diagnostic::error(
                        DiagCode::Syntax,
                        "Expected list of expressions/numbers here.",
                        Some(a.span),
                    ));
                    return None;
                }
                out.push((src, SweepStmt::List(args[start..i].to_vec())));
            }
            Some(a) if matches!(a.assign(), Some(("file", _))) => {
                out.push((src, SweepStmt::File(arg_text(a.assign().unwrap().1))));
                i += 1;
            }
            _ => {
                if i + 3 > args.len() || !args[i..i + 3].iter().all(is_value_arg) {
                    d.push(Diagnostic::error(
                        DiagCode::Syntax,
                        "Expected expression or literal here.",
                        Some(args.get(i).map(|a| a.span).unwrap_or(span)),
                    ));
                    return None;
                }
                out.push((
                    src,
                    SweepStmt::Range {
                        mode,
                        start: args[i].clone(),
                        stop: args[i + 1].clone(),
                        incr: args[i + 2].clone(),
                    },
                ));
                i += 3;
            }
        }
    }
    if out.is_empty() {
        d.push(Diagnostic::error(
            DiagCode::Syntax,
            ".dc requires a sweep",
            Some(span),
        ));
        return None;
    }
    if out.len() > 3 {
        d.push(Diagnostic::error(
            DiagCode::Syntax,
            "syntax error: at most three nested .dc sweeps",
            Some(span),
        ));
    }
    Some(out)
}

/// Raw text of an argument (for file names etc.).
pub fn arg_text(a: &Arg) -> String {
    match &a.kind {
        ArgKind::Word(w) => w.clone(),
        ArgKind::Str(s) => s.clone(),
        ArgKind::Expr(e) => e.src.clone(),
        _ => String::new(),
    }
}

/// Split `.save` arguments: whitespace/commas outside parentheses.
fn split_traces(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0;
    for c in s.chars() {
        match c {
            '(' => {
                depth += 1;
                cur.push(c);
            }
            ')' => {
                depth -= 1;
                cur.push(c);
            }
            c if (c.is_whitespace() || c == ',') && depth <= 0 => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Word characters: anything except whitespace and `= ( ) , { } "`.
fn is_word_char(c: char) -> bool {
    !(c.is_whitespace() || matches!(c, '=' | '(' | ')' | ',' | '{' | '}' | '"'))
}

/// Keywords after which a space-separated `(` starts a group, not a call.
fn never_call(word: &str) -> bool {
    let f = fold(word);
    matches!(f.as_str(), "forever" | "for" | "endrepeat" | "repeat")
        || f.chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit() || c == '.' || c == '-' || c == '+')
}

/// Choose the expression profile for `key=` on an element of type `letter`.
fn profile_for(letter: char, key: &str) -> Profile {
    match key {
        "laplace" => Profile::LAPLACE,
        "value" if matches!(letter, 'e' | 'f' | 'g' | 'h') => Profile::VALUE,
        _ => Profile::BEHAVIORAL,
    }
}

/// Scanner over one logical line.
struct Cursor<'a> {
    line: &'a LogicalLine,
    text: &'a str,
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(line: &'a LogicalLine) -> Self {
        Cursor {
            line,
            text: &line.text,
            pos: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.text[self.pos..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn skip_ws(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.pos += c.len_utf8();
            } else {
                break;
            }
        }
    }

    fn skip_sep(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() || c == ',' {
                self.pos += c.len_utf8();
            } else {
                break;
            }
        }
    }

    fn span(&self, s: usize, e: usize) -> Span {
        self.line.span(s, e)
    }

    /// Read a name token: everything up to whitespace (used for instance
    /// names and dot-command names).
    fn read_name(&mut self) -> (String, usize, usize) {
        let s = self.pos;
        while let Some(c) = self.peek() {
            if c.is_whitespace() || (s != self.pos && matches!(c, '(' | '=' | '{')) {
                break;
            }
            self.pos += c.len_utf8();
        }
        (self.text[s..self.pos].to_string(), s, self.pos)
    }

    fn read_word(&mut self) -> (String, usize, usize) {
        let s = self.pos;
        while let Some(c) = self.peek() {
            if !is_word_char(c) {
                break;
            }
            self.pos += c.len_utf8();
        }
        (self.text[s..self.pos].to_string(), s, self.pos)
    }

    /// Rest of the line as a path (quotes stripped).
    fn rest_path(&mut self) -> (String, Span) {
        self.skip_ws();
        let s = self.pos;
        let rest = self.text[s..].trim_end();
        self.pos = self.text.len();
        let t = rest.trim_matches(|c| c == '"' || c == '\'');
        (t.to_string(), self.span(s, s + rest.len()))
    }

    fn quoted_path(&mut self) -> (String, Span) {
        let q = self.bump().unwrap();
        let s = self.pos;
        let end = self.text[s..]
            .find(q)
            .map(|i| s + i)
            .unwrap_or(self.text.len());
        self.pos = (end + 1).min(self.text.len());
        (self.text[s..end].to_string(), self.span(s - 1, self.pos))
    }

    /// Read a `{...}` expression (balanced) or `'...'`.
    fn braced(&mut self, profile: Profile, d: &mut Vec<Diagnostic>) -> Arg {
        let s = self.pos;
        let open = self.bump().unwrap();
        let inner_start = self.pos;
        let inner_end;
        if open == '{' {
            let mut depth = 1;
            let mut in_q = false;
            loop {
                match self.bump() {
                    None => {
                        d.push(Diagnostic::error(
                            DiagCode::Syntax,
                            "missing `}`",
                            Some(self.span(s, self.pos)),
                        ));
                        inner_end = self.pos;
                        break;
                    }
                    Some('"') => in_q = !in_q,
                    Some('{') if !in_q => depth += 1,
                    Some('}') if !in_q => {
                        depth -= 1;
                        if depth == 0 {
                            inner_end = self.pos - 1;
                            break;
                        }
                    }
                    _ => {}
                }
            }
        } else {
            match self.text[self.pos..].find('\'') {
                Some(i) => {
                    inner_end = self.pos + i;
                    self.pos = inner_end + 1;
                }
                None => {
                    d.push(Diagnostic::error(
                        DiagCode::Syntax,
                        "missing closing `'`",
                        Some(self.span(s, self.text.len())),
                    ));
                    inner_end = self.text.len();
                    self.pos = inner_end;
                }
            }
        }
        let mut src = self.text[inner_start..inner_end].to_string();
        // Quotes inside braces group like parentheses: `{'a+2'}` is a+2
        // (oracle, coverage/directives/expr_brace_quote), `{'a'/'b'}` is a/b
        // and `{2*'a+1'}` 2*(a+1) (oracle: 1.5 and 8 with a=3, b=2). Same
        // length, so spans stay valid.
        if open == '{' && src.contains('\'') && src.matches('\'').count().is_multiple_of(2) {
            let mut opening = true;
            src = src
                .chars()
                .map(|c| {
                    if c == '\'' {
                        let r = if opening { '(' } else { ')' };
                        opening = !opening;
                        r
                    } else {
                        c
                    }
                })
                .collect();
        }
        let expr = self.parse_expr_text(&src, inner_start, profile, d);
        Arg {
            kind: ArgKind::Expr(ExprArg { src, expr }),
            span: self.span(s, self.pos),
        }
    }

    fn parse_expr_text(
        &self,
        src: &str,
        at: usize,
        profile: Profile,
        d: &mut Vec<Diagnostic>,
    ) -> Option<tspice_expr::Expr> {
        match tspice_expr::parse(src, profile) {
            Ok(e) => Some(e),
            Err(err) => {
                let off = at + err.offset.min(src.len());
                let end = (off + err.len.max(1)).min(at + src.len()).max(off);
                d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    format!("syntax error in expression: {}", err.message),
                    Some(self.span(off, end)),
                ));
                None
            }
        }
    }

    fn quoted(&mut self) -> Arg {
        let s = self.pos;
        self.bump();
        let end = self.text[self.pos..]
            .find('"')
            .map(|i| self.pos + i)
            .unwrap_or(self.text.len());
        let v = self.text[self.pos..end].to_string();
        self.pos = (end + 1).min(self.text.len());
        Arg {
            kind: ArgKind::Str(v),
            span: self.span(s, self.pos),
        }
    }

    /// Lookahead: is there `=` (not `==`) after optional whitespace?
    fn at_assign(&self) -> bool {
        let rest = self.text[self.pos..].trim_start();
        rest.starts_with('=') && !rest.starts_with("==")
    }

    /// Parse all remaining arguments.
    fn args(&mut self, letter: char, d: &mut Vec<Diagnostic>) -> Vec<Arg> {
        let mut out = Vec::new();
        loop {
            let before = self.pos;
            self.skip_sep();
            if letter != '.' && self.text[before..self.pos].contains(',') {
                let at = before + self.text[before..self.pos].find(',').unwrap();
                d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    "Expected node name here. (commas do not separate element fields)",
                    Some(self.span(at, at + 1)),
                ));
            }
            match self.peek() {
                None => break,
                Some(')') => {
                    let s = self.pos;
                    self.bump();
                    d.push(Diagnostic::warning(
                        DiagCode::Syntax,
                        "unbalanced `)` (ignored)",
                        Some(self.span(s, self.pos)),
                    ));
                }
                Some(_) => {
                    if let Some(a) = self.arg(letter, d) {
                        out.push(a);
                    }
                }
            }
        }
        out
    }

    /// Arguments inside `( ... )`; consumes the closing paren.
    fn group_args(&mut self, letter: char, d: &mut Vec<Diagnostic>, open_at: usize) -> Vec<Arg> {
        let mut out = Vec::new();
        loop {
            self.skip_sep();
            match self.peek() {
                None => {
                    d.push(Diagnostic::warning(
                        DiagCode::Syntax,
                        "missing `)` at end of line",
                        Some(self.span(open_at, self.pos)),
                    ));
                    break;
                }
                Some(')') => {
                    self.bump();
                    break;
                }
                Some(_) => {
                    if let Some(a) = self.arg(letter, d) {
                        out.push(a);
                    }
                }
            }
        }
        out
    }

    fn arg(&mut self, letter: char, d: &mut Vec<Diagnostic>) -> Option<Arg> {
        let s = self.pos;
        match self.peek()? {
            '{' | '\'' => Some(self.braced(Profile::PARAM, d)),
            '"' => Some(self.quoted()),
            '(' => {
                self.bump();
                let args = self.group_args(letter, d, s);
                Some(Arg {
                    kind: ArgKind::Group(args),
                    span: self.span(s, self.pos),
                })
            }
            '=' if self.text[..s].trim_end().ends_with('}') => {
                // PSpice `TABLE {expr} = (x,y) ...`
                self.bump();
                None
            }
            '=' => {
                self.bump();
                d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    "unexpected `=`",
                    Some(self.span(s, self.pos)),
                ));
                None
            }
            '}' => {
                self.bump();
                d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    "unbalanced `}`",
                    Some(self.span(s, self.pos)),
                ));
                None
            }
            _ => {
                let (w, ws, we) = self.read_word();
                if w.is_empty() {
                    self.bump();
                    return None;
                }
                if self.at_assign() {
                    self.skip_ws();
                    self.bump(); // '='
                    let key = fold(&w);
                    let value = self.value(letter, &key, d);
                    return Some(Arg {
                        kind: ArgKind::Assign {
                            key,
                            value: Box::new(value),
                        },
                        span: self.span(ws, self.pos),
                    });
                }
                let adjacent = self.peek() == Some('(');
                let spaced = !adjacent
                    && self.text[self.pos..].trim_start().starts_with('(')
                    && w.chars().next().is_some_and(char::is_alphabetic)
                    && !never_call(&w);
                if adjacent || spaced {
                    self.skip_ws();
                    let open = self.pos;
                    self.bump();
                    let args = self.group_args(letter, d, open);
                    return Some(Arg {
                        kind: ArgKind::Call {
                            name: fold(&w),
                            args,
                        },
                        span: self.span(ws, self.pos),
                    });
                }
                Some(Arg {
                    kind: ArgKind::Word(w),
                    span: self.span(ws, we),
                })
            }
        }
    }

    /// Value after `key=`.
    fn value(&mut self, letter: char, key: &str, d: &mut Vec<Diagnostic>) -> Arg {
        self.skip_ws();
        if key == "tc" && letter == 'r' {
            // `tc = 0 -.25u 0 30p` and `tc=1m, 2u`: a list of numbers
            let mut list = Vec::new();
            loop {
                let save = self.pos;
                self.skip_sep();
                let mut look = Cursor {
                    line: self.line,
                    text: self.text,
                    pos: self.pos,
                };
                let (w, ws, we) = look.read_word();
                if w.is_empty() || !tspice_units::is_number(&w) || look.at_assign() {
                    self.pos = save;
                    break;
                }
                self.pos = look.pos;
                list.push(Arg {
                    kind: ArgKind::Word(w),
                    span: self.span(ws, we),
                });
            }
            if list.len() > 1 {
                let span = list[0].span.to(list[list.len() - 1].span);
                return Arg {
                    kind: ArgKind::List(list),
                    span,
                };
            }
            if let Some(a) = list.pop() {
                return a;
            }
        }
        let first = self.single_value(letter, key, d);
        // `tc=1m, 2u` / `IC=1,2,3` lists
        let mut list = vec![first];
        loop {
            let save = self.pos;
            self.skip_ws();
            if self.peek() != Some(',') {
                self.pos = save;
                break;
            }
            self.bump();
            self.skip_ws();
            let mut look = Cursor {
                line: self.line,
                text: self.text,
                pos: self.pos,
            };
            let (w, _, _) = look.read_word();
            let is_key = !w.is_empty() && look.at_assign();
            if is_key || matches!(self.peek(), None | Some(')')) {
                break;
            }
            list.push(self.single_value(letter, key, d));
        }
        if list.len() == 1 {
            list.pop().unwrap()
        } else {
            let span = list[0].span.to(list[list.len() - 1].span);
            Arg {
                kind: ArgKind::List(list),
                span,
            }
        }
    }

    fn single_value(&mut self, letter: char, key: &str, d: &mut Vec<Diagnostic>) -> Arg {
        let s = self.pos;
        let profile = profile_for(letter, key);
        match self.peek() {
            Some('{') => {
                let rest = &self.text[s..];
                if let Ok((e, n)) = parse_prefix(rest, profile)
                    && rest[n..]
                        .chars()
                        .next()
                        .is_none_or(|c| c.is_whitespace() || matches!(c, ',' | ')' | ';'))
                {
                    self.pos = s + n;
                    return Arg {
                        kind: ArgKind::Expr(ExprArg {
                            src: rest[..n].to_string(),
                            expr: Some(e),
                        }),
                        span: self.span(s, self.pos),
                    };
                }
                return self.braced(profile, d);
            }
            Some('\'') => return self.braced(profile, d),
            Some('"') => {
                let rest = &self.text[s..];
                if let Ok((e, n)) = parse_prefix(rest, profile)
                    && !matches!(e, tspice_expr::Expr::Str(_))
                    && rest[n..]
                        .chars()
                        .next()
                        .is_none_or(|c| c.is_whitespace() || matches!(c, ',' | ')' | ';'))
                {
                    self.pos = s + n;
                    return Arg {
                        kind: ArgKind::Expr(ExprArg {
                            src: rest[..n].to_string(),
                            expr: Some(e),
                        }),
                        span: self.span(s, self.pos),
                    };
                }
                return self.quoted();
            }
            Some('(') => {
                let rest = &self.text[s..];
                if let Ok((e, n)) = parse_prefix(rest, profile)
                    && rest[n..]
                        .chars()
                        .next()
                        .is_none_or(|c| c.is_whitespace() || matches!(c, ',' | ')' | ';'))
                {
                    self.pos = s + n;
                    return Arg {
                        kind: ArgKind::Expr(ExprArg {
                            src: rest[..n].to_string(),
                            expr: Some(e),
                        }),
                        span: self.span(s, self.pos),
                    };
                }
                self.bump();
                let args = self.group_args(letter, d, s);
                return Arg {
                    kind: ArgKind::Group(args),
                    span: self.span(s, self.pos),
                };
            }
            None | Some(')') | Some(',') => {
                d.push(Diagnostic::error(
                    DiagCode::BadValue,
                    format!("missing value for `{key}`"),
                    Some(self.span(s, s)),
                ));
                return Arg {
                    kind: ArgKind::Word(String::new()),
                    span: self.span(s, s),
                };
            }
            _ => {}
        }
        let rest = &self.text[s..];
        if let Ok((e, n)) = parse_prefix(rest, profile) {
            let boundary = rest[n..]
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || matches!(c, ',' | ')' | ';'));
            if n > 0 && boundary {
                self.pos = s + n;
                return Arg {
                    kind: ArgKind::Expr(ExprArg {
                        src: rest[..n].to_string(),
                        expr: Some(e),
                    }),
                    span: self.span(s, self.pos),
                };
            }
        }
        let (w, ws, we) = self.read_word();
        Arg {
            kind: ArgKind::Word(w),
            span: self.span(ws, we),
        }
    }

    fn param_defs(&mut self, d: &mut Vec<Diagnostic>) -> Vec<ParamDef> {
        let mut out = Vec::new();
        loop {
            self.skip_sep();
            if self.peek().is_none() {
                break;
            }
            let (w, ws, we) = self.read_word();
            if w.is_empty() {
                let s = self.pos;
                self.bump();
                d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    "expected parameter name",
                    Some(self.span(s, self.pos)),
                ));
                continue;
            }
            if !self.at_assign() {
                // `.param X table(...)` (no `=`) appears in bundled libraries.
                let mut look = Cursor {
                    line: self.line,
                    text: self.text,
                    pos: self.pos,
                };
                look.skip_ws();
                let rest = &self.text[look.pos..];
                let ok = !rest.is_empty()
                    && parse_prefix(rest, Profile::PARAM).is_ok_and(|(_, n)| {
                        rest[n..].chars().next().is_none_or(char::is_whitespace)
                    });
                if !ok {
                    d.push(Diagnostic::error(
                        DiagCode::Syntax,
                        format!("expected `=` after parameter name `{w}`"),
                        Some(self.span(ws, we)),
                    ));
                    continue;
                }
                let key = fold(&w);
                self.skip_ws();
                let value = self.value('.', &key, d);
                out.push(ParamDef {
                    span: self.span(ws, self.pos),
                    name: key,
                    value,
                });
                continue;
            }
            self.skip_ws();
            self.bump();
            let key = fold(&w);
            let value = self.value('.', &key, d);
            out.push(ParamDef {
                span: self.span(ws, self.pos),
                name: key,
                value,
            });
        }
        out
    }

    fn func_def(&mut self, d: &mut Vec<Diagnostic>) -> Option<FuncDef> {
        self.skip_ws();
        let s = self.pos;
        let open = self.text[s..].find('(').map(|i| s + i);
        let Some(open) = open else {
            d.push(Diagnostic::error(
                DiagCode::Syntax,
                "expected .func name(args) {body}",
                Some(self.span(s, self.text.len())),
            ));
            return None;
        };
        let name = fold(self.text[s..open].trim());
        let close = self.text[open..].find(')').map(|i| open + i);
        let Some(close) = close else {
            d.push(Diagnostic::error(
                DiagCode::Syntax,
                "missing `)` in .func",
                Some(self.span(open, self.text.len())),
            ));
            return None;
        };
        let params: Vec<String> = self.text[open + 1..close]
            .split(',')
            .map(|p| fold(p.trim()))
            .filter(|p| !p.is_empty())
            .collect();
        self.pos = close + 1;
        self.skip_ws();
        if self.peek() == Some('=') {
            self.bump();
            self.skip_ws();
        }
        let body = match self.peek() {
            Some('{') | Some('\'') => match self.braced(Profile::BEHAVIORAL, d).kind {
                ArgKind::Expr(e) => e,
                _ => unreachable!(),
            },
            Some(_) => {
                let at = self.pos;
                let src = self.text[at..].trim_end().to_string();
                self.pos = self.text.len();
                let expr = self.parse_expr_text(&src, at, Profile::BEHAVIORAL, d);
                ExprArg { src, expr }
            }
            None => {
                d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    "missing .func body",
                    Some(self.span(s, self.pos)),
                ));
                return None;
            }
        };
        if name.is_empty() {
            d.push(Diagnostic::error(
                DiagCode::Syntax,
                "missing .func name",
                Some(self.span(s, open)),
            ));
            return None;
        }
        Some(FuncDef { name, params, body })
    }

    fn subckt_header(&mut self, d: &mut Vec<Diagnostic>) -> Option<SubcktDef> {
        self.skip_ws();
        let (name, s, e) = self.read_name();
        if name.is_empty() {
            d.push(Diagnostic::error(
                DiagCode::Syntax,
                "missing subcircuit name",
                Some(self.span(s, e)),
            ));
            return None;
        }
        let mut def = SubcktDef {
            name: fold(&name),
            name_span: self.span(s, e),
            ports: Vec::new(),
            params: Vec::new(),
            body: Vec::new(),
        };
        let mut in_params = false;
        for a in self.args('x', d) {
            match &a.kind {
                ArgKind::Word(w) => {
                    let f = fold(w);
                    if f == "params:" || f == "param:" {
                        in_params = true;
                    } else if in_params {
                        d.push(Diagnostic::error(
                            DiagCode::Syntax,
                            format!("expected name=value after params:, found `{w}`"),
                            Some(a.span),
                        ));
                    } else {
                        def.ports.push((f, a.span));
                    }
                }
                ArgKind::Assign { key, value } => {
                    let key = key.strip_prefix("params:").unwrap_or(key).to_string();
                    def.params.push(ParamDef {
                        name: key,
                        value: (**value).clone(),
                        span: a.span,
                    });
                }
                _ => d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    "unexpected token in .subckt header",
                    Some(a.span),
                )),
            }
        }
        if def.ports.is_empty() {
            // LTspice 26.1.1 rejects `.subckt NAME` with no pins ("Expected
            // device instantiation or directive here", re/docs/spec/answers.md).
            d.push(Diagnostic::warning(
                DiagCode::NodeCount,
                format!(".subckt {name} has no pins; LTspice rejects a subcircuit without pins"),
                Some(def.name_span),
            ));
        }
        Some(def)
    }

    fn model(&mut self, d: &mut Vec<Diagnostic>) -> Option<ModelStmt> {
        self.skip_ws();
        let s = self.pos;
        let name = match self.peek() {
            Some('{') => self.braced(Profile::PARAM, d),
            Some(_) => {
                let (w, ws, we) = self.read_name();
                Arg {
                    kind: ArgKind::Word(w),
                    span: self.span(ws, we),
                }
            }
            None => {
                d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    "missing model name",
                    Some(self.span(s, s)),
                ));
                return None;
            }
        };
        let mut args = self.args('.', d);
        let mut ako = None;
        // ako:name / ako: name / AKO:name
        if let Some(w) = args.first().and_then(|a| a.word_folded())
            && w.starts_with("ako:")
        {
            let rest = w["ako:".len()..].to_string();
            args.remove(0);
            if rest.is_empty() {
                if let Some(n) = args.first().and_then(|a| a.word_folded()) {
                    ako = Some(n);
                    args.remove(0);
                } else if let Some(ArgKind::Call { name: base, .. }) = args.first().map(|a| &a.kind)
                {
                    // `ako: base(params)` with no type
                    ako = Some(base.clone());
                    let a = args.remove(0);
                    if let ArgKind::Call { args: inner, .. } = a.kind {
                        let mut v = inner;
                        v.extend(args);
                        return Some(ModelStmt {
                            name,
                            ako,
                            kind: None,
                            params: v,
                        });
                    }
                }
            } else {
                ako = Some(rest);
            }
        }
        let mut kind = None;
        let mut params = Vec::new();
        let mut it = args.into_iter();
        if let Some(first) = it.next() {
            match first.kind {
                ArgKind::Word(w) => kind = Some(fold(&w)),
                ArgKind::Call { name, args } => {
                    kind = Some(name);
                    params.extend(args);
                }
                ArgKind::Group(args) if ako.is_some() => params.extend(args),
                _ => params.push(first),
            }
        }
        for a in it {
            match a.kind {
                ArgKind::Group(inner) => params.extend(inner),
                _ => params.push(a),
            }
        }
        if kind.is_none() && ako.is_none() {
            d.push(Diagnostic::error(
                DiagCode::Syntax,
                "missing model type",
                Some(name.span),
            ));
        }
        Some(ModelStmt {
            name,
            ako,
            kind,
            params,
        })
    }

    fn step(&mut self, d: &mut Vec<Diagnostic>, span: Span) -> Option<StepStmt> {
        let args = self.args('.', d);
        let mut i = 0;
        let mut mode = StepMode::Lin;
        match args.first().and_then(|a| a.word_folded()).as_deref() {
            Some("lin") => i = 1,
            Some("oct") => {
                mode = StepMode::Oct;
                i = 1
            }
            Some("dec") => {
                mode = StepMode::Dec;
                i = 1
            }
            _ => {}
        }
        let err = |d: &mut Vec<Diagnostic>, msg: &str, sp: Option<Span>| {
            d.push(Diagnostic::error(DiagCode::Step, msg, sp.or(Some(span))));
        };
        let Some(t) = args.get(i) else {
            err(d, "missing .step target", None);
            return None;
        };
        let target = match (&t.kind, args.get(i + 1).map(|a| &a.kind)) {
            (ArgKind::Word(w), Some(ArgKind::Word(p))) if fold(w) == "param" => {
                i += 2;
                StepTarget::Param(fold(p))
            }
            (ArgKind::Word(w), _) if fold(w) == "temp" => {
                i += 1;
                StepTarget::Temp
            }
            (ArgKind::Word(w), Some(ArgKind::Call { name, args: inner })) if inner.len() == 1 => {
                let Some(p) = inner[0].word_folded() else {
                    err(d, "expected model parameter name", Some(inner[0].span));
                    return None;
                };
                i += 2;
                StepTarget::Model {
                    kind: fold(w),
                    model: name.clone(),
                    param: p,
                }
            }
            (ArgKind::Word(w), _) => {
                i += 1;
                StepTarget::Source(fold(w))
            }
            _ => {
                err(
                    d,
                    "expected a .step target (param, temp, source or model parameter)",
                    Some(t.span),
                );
                return None;
            }
        };
        let rest = &args[i..];
        let values = match rest.first() {
            Some(a) if a.word_folded().as_deref() == Some("list") => {
                if rest.len() < 2 {
                    err(d, "Expected list numbers here.", Some(a.span));
                    return None;
                }
                StepValues::List(rest[1..].to_vec())
            }
            Some(a) if matches!(a.assign(), Some(("file", _))) => {
                StepValues::File(arg_text(a.assign().unwrap().1))
            }
            _ if rest
                .iter()
                .any(|a| matches!(a.word_folded().as_deref(), Some("lin" | "oct" | "dec"))) =>
            {
                let a = rest
                    .iter()
                    .find(|a| matches!(a.word_folded().as_deref(), Some("lin" | "oct" | "dec")))
                    .unwrap();
                err(d, "Expected number here.", Some(a.span));
                return None;
            }
            _ => {
                if rest.len() < 3 {
                    err(
                        d,
                        "expected <start> <stop> <increment>",
                        rest.first().map(|a| a.span),
                    );
                    return None;
                }
                StepValues::Range {
                    mode,
                    start: rest[0].clone(),
                    stop: rest[1].clone(),
                    incr: rest[2].clone(),
                }
            }
        };
        Some(StepStmt { target, values })
    }

    fn ic_items(&mut self, d: &mut Vec<Diagnostic>) -> Vec<IcItem> {
        let mut out = Vec::new();
        loop {
            self.skip_sep();
            if self.peek().is_none() {
                break;
            }
            let s = self.pos;
            let (w, _, _) = self.read_word();
            let f = fold(&w);
            self.skip_ws();
            if self.peek() != Some('(') || !(f == "v" || f == "i") {
                let e = self.text[self.pos..]
                    .find(char::is_whitespace)
                    .map(|i| self.pos + i)
                    .unwrap_or(self.text.len());
                self.pos = e.max(self.pos + 1).min(self.text.len());
                d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    "expected V(node)=value or I(inductor)=value",
                    Some(self.span(s, self.pos)),
                ));
                continue;
            }
            self.bump();
            let close = self.text[self.pos..]
                .find(')')
                .map(|i| self.pos + i)
                .unwrap_or(self.text.len());
            let inner: Vec<String> = self.text[self.pos..close]
                .split(',')
                .map(|x| fold(x.trim()))
                .collect();
            self.pos = (close + 1).min(self.text.len());
            self.skip_ws();
            if self.peek() != Some('=') {
                d.push(Diagnostic::error(
                    DiagCode::Syntax,
                    "expected `=`",
                    Some(self.span(s, self.pos)),
                ));
                continue;
            }
            self.bump();
            let value = self.value('.', "ic", d);
            let target = if f == "v" {
                IcTarget::Voltage(inner[0].clone(), inner.get(1).cloned())
            } else {
                IcTarget::Current(inner[0].clone())
            };
            out.push(IcItem {
                target,
                value,
                span: self.span(s, self.pos),
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(src: &str) -> Netlist {
        parse_str(src, "test.cir")
    }

    fn elem(n: &Netlist, i: usize) -> &ElementStmt {
        match &n.stmts[i].kind {
            StmtKind::Element(e) => e,
            k => panic!("not an element: {k:?}"),
        }
    }

    fn words(e: &ElementStmt) -> Vec<String> {
        e.args.iter().map(arg_text).collect()
    }

    #[test]
    fn title_is_ignored() {
        let n = parse("R1 a b 1k\nR2 a b 2k\n");
        assert_eq!(n.title, "R1 a b 1k");
        assert_eq!(n.stmts.len(), 1);
        assert!(n.diagnostics.is_empty());
    }

    #[test]
    fn element_args() {
        let n = parse(
            "t\nC1 a b 10u Rser=1 Lser=2n ic=0.5\nD1 a k dmod 2 off\nR1 a b {x*2} tc=1m, 2u\n",
        );
        assert!(n.diagnostics.is_empty(), "{:?}", n.diagnostics);
        let c = elem(&n, 0);
        assert_eq!(c.name, "C1");
        assert_eq!(c.letter, 'c');
        assert_eq!(c.args.len(), 6);
        assert_eq!(c.args[3].assign().unwrap().0, "rser");
        let d = elem(&n, 1);
        assert_eq!(words(d), vec!["a", "k", "dmod", "2", "off"]);
        let r = elem(&n, 2);
        assert!(matches!(&r.args[2].kind, ArgKind::Expr(e) if e.src == "x*2"));
        let (k, v) = r.args[3].assign().unwrap();
        assert_eq!(k, "tc");
        assert!(matches!(&v.kind, ArgKind::List(l) if l.len() == 2));
    }

    #[test]
    fn sources_and_calls() {
        let n = parse(
            "t\nV1 in 0 PULSE(0 1 0 1n 1n {ton} 2u) AC 1 Rser=50\nE1 o 0 POLY(2) (a,0) (b,0) 0 1 1\nB1 o 0 V=V(a)*2 + 1 ic=0\n",
        );
        assert!(n.diagnostics.is_empty(), "{:?}", n.diagnostics);
        let v = elem(&n, 0);
        match &v.args[2].kind {
            ArgKind::Call { name, args } => {
                assert_eq!(name, "pulse");
                assert_eq!(args.len(), 7);
                assert!(matches!(args[5].kind, ArgKind::Expr(_)));
            }
            k => panic!("{k:?}"),
        }
        let e = elem(&n, 1);
        assert!(matches!(&e.args[2].kind, ArgKind::Call { name, .. } if name == "poly"));
        assert!(matches!(&e.args[3].kind, ArgKind::Group(g) if g.len() == 2));
        let b = elem(&n, 2);
        let (k, v) = b.args[2].assign().unwrap();
        assert_eq!(k, "v");
        assert!(matches!(&v.kind, ArgKind::Expr(e) if e.src == "V(a)*2 + 1"));
        assert_eq!(b.args[3].assign().unwrap().0, "ic");
    }

    #[test]
    fn unknown_element_letter() {
        // Y (TXL) and P (CPL) are known elements now
        let n = parse("t\nN1 a 0 1k\n?x\n");
        assert_eq!(n.diagnostics.len(), 2);
        assert!(
            n.diagnostics
                .iter()
                .all(|d| d.code == DiagCode::UnknownElement)
        );
        let r = n.diagnostics[0].render(&n.sources);
        assert!(r.contains("test.cir(2:1)"), "{r}");
    }

    #[test]
    fn subckt_blocks() {
        let n = parse(
            "t\n.subckt div in out params: top=1k bot={2*top}\nR1 in out {top}\n.subckt inner a\nR9 a 0 1\n.ends\n.ends div\nX1 1 2 div top=3k\n.end\nR99 x y 1\n",
        );
        assert!(
            n.diagnostics.iter().all(|d| d.code == DiagCode::Ignored),
            "{:?}",
            n.diagnostics
        );
        assert_eq!(n.stmts.len(), 2);
        let StmtKind::Subckt(def) = &n.stmts[0].kind else {
            panic!()
        };
        assert_eq!(def.name, "div");
        assert_eq!(
            def.ports.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(),
            vec!["in", "out"]
        );
        assert_eq!(def.params.len(), 2);
        assert_eq!(def.body.len(), 2);
        assert!(matches!(def.body[1].kind, StmtKind::Subckt(_)));
    }

    #[test]
    fn missing_ends() {
        let n = parse("t\n.subckt a x\nR1 x 0 1\n");
        assert_eq!(n.diagnostics.len(), 1);
        assert!(n.diagnostics[0].message.contains("missing .ends"));
        let n = parse("t\n.ends\n");
        assert_eq!(n.diagnostics.len(), 1);
    }

    #[test]
    fn subckt_without_pins_warns() {
        // LTspice rejects it (answers.md); we warn and still accept it
        let n = parse("t\n.subckt dut params: r=1k\nR1 a 0 {r}\n.ends dut\nXd dut\n");
        assert_eq!(n.diagnostics.len(), 1, "{:?}", n.diagnostics);
        assert_eq!(n.diagnostics[0].severity, crate::diag::Severity::Warning);
        assert!(n.diagnostics[0].message.contains("no pins"));
        assert!(parse("t\n.subckt dut p\n.ends\n").diagnostics.is_empty());
    }

    #[test]
    fn models() {
        let n = parse(
            "t\n.model D1 D(Is=1e-14 N=1.05)\n.MODEL BS170 NMOS (Level=3 W=200u)\n.MODEL DN1 D   IS=1P KF=5.00N AF=1\n.model POX PMOS (LEVEL=2,KP=4.00E-05,VTO=-0.7)\n.model SLOW ako:NORMAL D(tt=10n)\n.model P2 AKO: P1 PNP IS =14.0E-18\n.model X VDMOS(pchan Rd=1 noiseless)\n",
        );
        assert!(n.diagnostics.is_empty(), "{:?}", n.diagnostics);
        let ms: Vec<&ModelStmt> = n
            .stmts
            .iter()
            .map(|s| match &s.kind {
                StmtKind::Model(m) => m,
                _ => panic!(),
            })
            .collect();
        assert_eq!(ms[0].kind.as_deref(), Some("d"));
        assert_eq!(ms[0].params.len(), 2);
        assert_eq!(ms[1].kind.as_deref(), Some("nmos"));
        assert_eq!(ms[1].params.len(), 2);
        assert_eq!(ms[2].params.len(), 3);
        assert_eq!(ms[3].params.len(), 3);
        assert_eq!(
            ms[3].params[2].assign().map(|(_, v)| arg_text(v)),
            Some("-0.7".into())
        );
        assert_eq!(ms[4].ako.as_deref(), Some("normal"));
        assert_eq!(ms[4].kind.as_deref(), Some("d"));
        assert_eq!(ms[5].ako.as_deref(), Some("p1"));
        assert_eq!(ms[5].kind.as_deref(), Some("pnp"));
        assert_eq!(ms[5].params.len(), 1);
        assert_eq!(ms[6].params.len(), 3);
    }

    #[test]
    fn params_and_funcs() {
        let n = parse(
            "t\n.param g1=1 + 2 * 3 g2 = 10/2 s=\"a;b\"\n.param length = 20µ\n.func Pythag(x,y) {sqrt(x*x+y*y)}\n.func doubled() { 2 * voltage }\n",
        );
        assert!(n.diagnostics.is_empty(), "{:?}", n.diagnostics);
        let StmtKind::Param(ps) = &n.stmts[0].kind else {
            panic!()
        };
        assert_eq!(
            ps.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            vec!["g1", "g2", "s"]
        );
        assert_eq!(arg_text(&ps[0].value), "1 + 2 * 3");
        assert_eq!(ps[2].value.kind, ArgKind::Str("a;b".into()));
        let StmtKind::Func(f) = &n.stmts[2].kind else {
            panic!()
        };
        assert_eq!(f.name, "pythag");
        assert_eq!(f.params, vec!["x", "y"]);
        let StmtKind::Func(f) = &n.stmts[3].kind else {
            panic!()
        };
        assert!(f.params.is_empty());
    }

    #[test]
    fn steps() {
        let n = parse(
            "t\n.step param R list 1k 2k 3k\n.step oct v1 1 20 5\n.step NPN 2N2222(VAF) 50 100 25\n.step temp -55 125 10\n.step param x file=vals.txt\n",
        );
        assert!(n.diagnostics.is_empty(), "{:?}", n.diagnostics);
        let st: Vec<&StepStmt> = n
            .stmts
            .iter()
            .map(|s| match &s.kind {
                StmtKind::Step(x) => x,
                _ => panic!(),
            })
            .collect();
        assert_eq!(st[0].target, StepTarget::Param("r".into()));
        assert!(matches!(&st[0].values, StepValues::List(v) if v.len() == 3));
        assert_eq!(st[1].target, StepTarget::Source("v1".into()));
        assert!(matches!(
            &st[1].values,
            StepValues::Range {
                mode: StepMode::Oct,
                ..
            }
        ));
        assert_eq!(
            st[2].target,
            StepTarget::Model {
                kind: "npn".into(),
                model: "2n2222".into(),
                param: "vaf".into()
            }
        );
        assert_eq!(st[3].target, StepTarget::Temp);
        assert_eq!(st[4].values, StepValues::File("vals.txt".into()));
        let n = parse("t\n.step param x 1 2 lin\n");
        assert_eq!(n.diagnostics.len(), 1);
    }

    #[test]
    fn analyses() {
        let n = parse(
            "t\n.tran 0 1m 0 1u uic\n.tran 5u\n.ac dec 10 1 1meg\n.dc V1 0 5 0.1 V2 list 1 2 3\n.noise V(out,ref) V1 oct 5 1k 1meg\n.tf I(Vload) Vin\n.op\n.ac list 1k\n",
        );
        assert!(n.diagnostics.is_empty(), "{:?}", n.diagnostics);
        let an: Vec<&AnalysisStmt> = n
            .stmts
            .iter()
            .map(|s| match &s.kind {
                StmtKind::Analysis(a) => a,
                _ => panic!(),
            })
            .collect();
        assert!(
            matches!(an[0], AnalysisStmt::Tran { values, flags, .. } if values.len() == 4 && flags == &vec!["uic".to_string()])
        );
        assert!(matches!(an[1], AnalysisStmt::Tran { values, .. } if values.len() == 1));
        assert!(matches!(
            an[2],
            AnalysisStmt::Ac(SweepStmt::Points {
                mode: StepMode::Dec,
                ..
            })
        ));
        assert!(
            matches!(an[3], AnalysisStmt::Dc(s) if s.len() == 2 && matches!(s[1].1, SweepStmt::List(ref l) if l.len() == 3))
        );
        assert!(
            matches!(an[4], AnalysisStmt::Noise { output: OutputSpec::Voltage(a, Some(b)), source, .. } if a == "out" && b == "ref" && source == "v1")
        );
        assert!(
            matches!(an[5], AnalysisStmt::Tf { output: OutputSpec::Current(c), .. } if c == "vload")
        );
        assert!(matches!(an[6], AnalysisStmt::Op));
        assert!(matches!(an[7], AnalysisStmt::Ac(SweepStmt::List(l)) if l.len() == 1));
    }

    #[test]
    fn misc_directives() {
        let n = parse(
            "t\n.ic V(in)=2 V(out)=5 I(L1)=300m\n.save V(out) I(R1), V(x1:*)\n.meas TRAN res1 FIND V(out) AT=5m\n.meas vmax MAX V(out)\n.global vcc $G_x\n.options reltol=1e-4 noopiter method=gear\n.four 1k 5 V(out)\n.backanno\n.include \"my dir/file.lib\"\n.lib standard.dio\n.lib 'x.lib' TT\n.frobnicate\n",
        );
        let kinds: Vec<&StmtKind> = n.stmts.iter().map(|s| &s.kind).collect();
        assert!(matches!(kinds[0], StmtKind::Ic(v) if v.len() == 3));
        assert!(
            matches!(kinds[1], StmtKind::Save(v) if v == &vec!["V(out)".to_string(), "I(R1)".into(), "V(x1:*)".into()])
        );
        assert!(
            matches!(kinds[2], StmtKind::Meas(m) if m.analysis.as_deref() == Some("tran") && m.name == "res1" && m.body == "FIND V(out) AT=5m")
        );
        assert!(matches!(kinds[3], StmtKind::Meas(m) if m.analysis.is_none() && m.name == "vmax"));
        assert!(
            matches!(kinds[4], StmtKind::Global(v) if v == &vec!["vcc".to_string(), "$g_x".into()])
        );
        assert!(matches!(kinds[5], StmtKind::Options(v) if v.len() == 3 && v[1].1.is_none()));
        assert!(matches!(kinds[6], StmtKind::Four(v) if v.len() == 3));
        assert!(matches!(kinds[7], StmtKind::Other { name, .. } if name == "backanno"));
        assert!(matches!(kinds[8], StmtKind::Include { path, .. } if path == "my dir/file.lib"));
        assert!(
            matches!(kinds[9], StmtKind::Lib { path, section: None, .. } if path == "standard.dio")
        );
        assert!(
            matches!(kinds[10], StmtKind::Lib { path, section: Some(s), .. } if path == "x.lib" && s == "tt")
        );
        assert_eq!(n.diagnostics.len(), 1);
        assert_eq!(n.diagnostics[0].code, DiagCode::UnknownDirective);
    }

    #[test]
    fn lib_sections() {
        let n = parse(
            "* lib\n.lib slow\n.model d1 d(is=1)\n.endl slow\n.lib fast\n.model d1 d(is=2)\n.endl\n",
        );
        assert!(n.diagnostics.is_empty(), "{:?}", n.diagnostics);
        assert_eq!(n.stmts.len(), 2);
        assert!(
            matches!(&n.stmts[1].kind, StmtKind::LibSection { name, body } if name == "fast" && body.len() == 1)
        );
    }

    #[test]
    fn digital_block() {
        let n = parse("t\n.digital\nu1 inv y a\n+ tpd=1n\n.enddigital\nR1 o 0 1k\n");
        assert!(n.diagnostics.is_empty(), "{:?}", n.diagnostics);
        assert!(
            matches!(&n.stmts[0].kind, StmtKind::Digital(b) if b.len() == 1 && b[0].contains("tpd"))
        );
        assert!(matches!(&n.stmts[1].kind, StmtKind::Element(_)));
    }

    #[test]
    fn machine_block() {
        let n = parse(
            "t\n.machine\n.state a 0\n.rule a b V(x)>1\n.output (o) state\n.endmachine\nR1 o 0 1k\n",
        );
        assert!(n.diagnostics.is_empty());
        assert!(matches!(&n.stmts[0].kind, StmtKind::Machine(b) if b.len() == 3));
        assert_eq!(n.stmts.len(), 2);
    }

    #[test]
    fn expression_errors_have_spans() {
        let n = parse("t\nR1 a b {1+*2}\n");
        assert_eq!(n.diagnostics.len(), 1);
        let r = n.diagnostics[0].render(&n.sources);
        assert!(r.contains("test.cir(2:"), "{r}");
        assert!(r.contains("syntax error in expression"), "{r}");
    }

    #[test]
    fn lines_after_end_are_ignored() {
        let n = parse("t\nR1 a 0 1\n.end\n* comment\n.meas op x FIND V(a)\nR2 a 0 1\n");
        assert_eq!(n.stmts.len(), 1);
        assert_eq!(n.diagnostics.len(), 1);
        let d = &n.diagnostics[0];
        assert_eq!(d.severity, crate::diag::Severity::Note);
        assert!(
            d.message.contains("2 statements after .end"),
            "{}",
            d.message
        );
        assert!(d.render(&n.sources).contains("test.cir(5:"));
        // nothing after .end: no note
        assert!(parse("t\nR1 a 0 1\n.end\n\n* c\n").diagnostics.is_empty());
    }
}
