//! Top-level directives: options, analyses, initial conditions, outputs.

use tspice_expr::fold;

use crate::ast::*;
use crate::circuit::*;
use crate::diag::{DiagCode, Diagnostic};
use crate::parser::arg_text;
use crate::source::Span;

use super::build::Builder;
use super::frame::Frame;

use super::param_tables::OptKind;

/// Options whose values are words.
const TEXT_OPTIONS: &[&str] = &["method", "solver", "meascplxfmt", "referencenode"];

pub(crate) fn options(b: &mut Builder, frame: &Frame, stmts: &[&Stmt]) {
    let o = &mut b.c.options;
    for s in stmts {
        let StmtKind::Options(list) = &s.kind else {
            continue;
        };
        for (name, value) in list {
            let span = value.as_ref().map(|v| v.span).unwrap_or(s.span);
            let Some(okind) = super::params::option_kind(name) else {
                b.sink.borrow_mut().push(Diagnostic::error(
                    DiagCode::Syntax,
                    format!("syntax error: unknown option `{name}`"),
                    Some(s.span),
                ));
                continue;
            };
            if okind == OptKind::Flag {
                if value.is_some() {
                    b.sink.borrow_mut().push(Diagnostic::error(
                        DiagCode::Syntax,
                        format!("syntax error: option `{name}` takes no value"),
                        Some(span),
                    ));
                    continue;
                }
                match name.as_str() {
                    "noopiter" => o.noopiter = true,
                    _ => {
                        o.other.insert(name.clone(), "1".into());
                    }
                }
                continue;
            }
            let Some(v) = value else {
                b.sink.borrow_mut().push(Diagnostic::error(
                    DiagCode::Syntax,
                    format!("syntax error: option `{name}` needs a value"),
                    Some(span),
                ));
                continue;
            };
            if okind == OptKind::Text || TEXT_OPTIONS.contains(&name.as_str()) {
                let t = fold(&arg_text(v));
                if name == "method" {
                    o.method = match t.as_str() {
                        "trap" | "trapezoidal" => IntegrationMethod::Trap,
                        "modtrap" | "modified" => IntegrationMethod::ModTrap,
                        "gear" => IntegrationMethod::Gear,
                        _ => {
                            b.sink.borrow_mut().push(Diagnostic::error(
                                DiagCode::BadValue,
                                "Unknown integration method",
                                Some(v.span),
                            ));
                            continue;
                        }
                    };
                } else {
                    o.other.insert(name.clone(), t);
                }
                continue;
            }
            let Ok(x) = frame.num(v) else { continue };
            match name.as_str() {
                "abstol" => o.abstol = x,
                "reltol" => o.reltol = x,
                "vntol" => o.vntol = x,
                "chgtol" => o.chgtol = x,
                "trtol" => o.trtol = x,
                "gmin" => o.gmin = x,
                "gshunt" => o.gshunt = x,
                "cshunt" => o.cshunt = x,
                "gfarad" => o.gfarad = x,
                "gfloat" => o.gfloat = x,
                "itl1" => o.itl1 = x as u32,
                "itl2" => o.itl2 = x as u32,
                "itl4" => o.itl4 = x as u32,
                "gminsteps" => o.gminsteps = x as u32,
                "srcsteps" | "itl6" => o.srcsteps = x as u32,
                "ptrantau" => o.ptrantau = x,
                "ptranmax" => o.ptranmax = x,
                "maxstep" => o.maxstep = Some(x),
                "temp" => o.temp = x,
                "tnom" => o.tnom = x,
                "numdgt" => o.numdgt = x as u32,
                "measdgt" => o.measdgt = x as u32,
                "thev_induc" => o.thev_induc = x >= 0.5,
                "topologycheck" => o.topologycheck = x >= 0.5,
                "pivrel" => o.pivrel = x,
                "pivtol" => o.pivtol = x,
                _ => {
                    o.other.insert(name.clone(), tspice_units::format_g(x, 17));
                }
            }
        }
    }
}

fn nums(frame: &Frame, args: &[Arg]) -> Option<Vec<f64>> {
    args.iter().map(|a| frame.num(a).ok()).collect()
}

fn sweep(
    b: &Builder,
    frame: &Frame,
    s: &SweepStmt,
    span: Span,
    points_form: bool,
) -> Option<Sweep> {
    Some(match s {
        SweepStmt::Points {
            mode,
            n,
            start,
            stop,
        } => {
            let (n, start, stop) = (
                frame.num(n).ok()?,
                frame.num(start).ok()?,
                frame.num(stop).ok()?,
            );
            match mode {
                StepMode::Dec => Sweep::Dec {
                    start,
                    stop,
                    points: n,
                },
                StepMode::Oct => Sweep::Oct {
                    start,
                    stop,
                    points: n,
                },
                StepMode::Lin => {
                    let step = if n > 1.0 {
                        (stop - start) / (n - 1.0)
                    } else {
                        0.0
                    };
                    Sweep::Lin { start, stop, step }
                }
            }
        }
        SweepStmt::Range {
            mode,
            start,
            stop,
            incr,
        } => {
            let incr_span = incr.span;
            let (start, stop, incr) = (
                frame.num(start).ok()?,
                frame.num(stop).ok()?,
                frame.num(incr).ok()?,
            );
            if incr == 0.0 {
                b.error(DiagCode::BadValue, "Increment must not be zero.", span);
                return None;
            }
            // LTspice flips an increment that points away from `stop`
            // (oracle: `.dc V1 0 1 -0.25` sweeps 0..1 in 5 points).
            let incr = if matches!(mode, StepMode::Lin) && (stop - start) * incr < 0.0 {
                b.warn(
                    DiagCode::BadValue,
                    "Corrected wrong sign of increment.",
                    incr_span,
                );
                -incr
            } else {
                incr
            };
            let _ = points_form;
            match mode {
                StepMode::Lin => Sweep::Lin {
                    start,
                    stop,
                    step: incr,
                },
                StepMode::Dec => Sweep::Dec {
                    start,
                    stop,
                    points: incr,
                },
                StepMode::Oct => Sweep::Oct {
                    start,
                    stop,
                    points: incr,
                },
            }
        }
        SweepStmt::List(v) => Sweep::List(nums(frame, v)?),
        SweepStmt::File(f) => {
            let p = b.resolve_data_file(f, span)?;
            let text = crate::source::decode(&std::fs::read(&p).ok()?).0;
            match tspice_units::parse_number_list(&text) {
                Ok(v) => Sweep::List(v),
                Err(e) => {
                    b.error(DiagCode::BadValue, format!("{}: {e}", p.display()), span);
                    return None;
                }
            }
        }
    })
}

fn output_nodes(b: &mut Builder, o: &OutputSpec) -> OutputVar {
    match o {
        OutputSpec::Voltage(a, r) => {
            let fa = top_node(b, a);
            let fr = r.as_deref().map(|r| top_node(b, r)).unwrap_or(GROUND);
            OutputVar::Voltage(fa, fr)
        }
        OutputSpec::Current(d) => OutputVar::Current(fold(d)),
    }
}

/// Node id for a top-level (possibly hierarchical `x1:n`) node name.
pub(crate) fn top_node(b: &mut Builder, name: &str) -> NodeId {
    let f = fold(name);
    let f = if f == "gnd" { "0".to_string() } else { f };
    b.node_id(&f)
}

/// Evaluate analyses; returns the transient stop time if any.
pub(crate) fn analyses(b: &mut Builder, frame: &Frame, stmts: &[&Stmt]) {
    let mut count = 0;
    for s in stmts {
        let StmtKind::Analysis(a) = &s.kind else {
            continue;
        };
        count += 1;
        if count == 2 {
            b.error(
                DiagCode::Syntax,
                "More than one analysis specified.",
                s.span,
            );
        }
        let an = match a {
            AnalysisStmt::Op => Some(Analysis::Op),
            AnalysisStmt::Tran {
                values,
                flags,
                named,
            } => (|| {
                let v = nums(frame, values)?;
                let (tstep, tstop, tstart, tmax) = match v.len() {
                    1 => (0.0, v[0], 0.0, None),
                    2 => (v[0], v[1], 0.0, None),
                    3 => (v[0], v[1], v[2], None),
                    4 => (v[0], v[1], v[2], Some(v[3])),
                    _ => {
                        b.error(
                            DiagCode::Syntax,
                            "Expected end of line here. (.tran takes at most 4 values)",
                            s.span,
                        );
                        return None;
                    }
                };
                let mut uic = false;
                let mut startup = false;
                let mut steady = false;
                let mut save_file: Option<Option<String>> = None;
                let mut save_time = None;
                for f in flags {
                    match f.as_str() {
                        "uic" => uic = true,
                        "startup" => startup = true,
                        "steady" => steady = true,
                        "loadstate" => {
                            b.c.loadstate = Some(StateLoad {
                                file: None,
                                reset: false,
                            })
                        }
                        "savestate" => save_file = Some(None),
                        "nodiscard" | "step" | "convreport" => {
                            b.c.options.other.insert(format!("tran_{f}"), "1".into());
                        }
                        _ => b.error(
                            DiagCode::Syntax,
                            format!("Unknown .tran modifier `{f}`"),
                            s.span,
                        ),
                    }
                }
                for (k, v) in named {
                    match k.as_str() {
                        // state file names must be quoted (oracle: "Expected
                        // quoted string here.")
                        "loadstate" | "savestate" => {
                            let ArgKind::Str(f) = &v.kind else {
                                b.error(DiagCode::Syntax, "Expected quoted string here.", v.span);
                                continue;
                            };
                            if k == "loadstate" {
                                b.c.loadstate = Some(StateLoad {
                                    file: Some(f.clone()),
                                    reset: false,
                                });
                            } else {
                                save_file = Some(Some(f.clone()));
                            }
                        }
                        "savestatetime" => save_time = frame.num(v).ok(),
                        _ => {
                            b.c.options.other.insert(format!("tran_{k}"), arg_text(v));
                        }
                    }
                }
                if let Some(file) = save_file {
                    b.c.savestates.push(StateSave {
                        file,
                        time: save_time,
                    });
                }
                b.tstop = Some(tstop);
                Some(Analysis::Tran {
                    tstep,
                    tstop,
                    tstart,
                    tmaxstep: tmax,
                    uic,
                    startup,
                    steady,
                })
            })(),
            AnalysisStmt::Ac(sw) => {
                sweep(b, frame, sw, s.span, true).map(|sweep| Analysis::Ac { sweep })
            }
            AnalysisStmt::Dc(sweeps) => {
                let mut out = Vec::new();
                for (src, sw) in sweeps {
                    match sweep(b, frame, sw, s.span, false) {
                        Some(sweep) => out.push(DcSweep {
                            source: fold(src),
                            sweep,
                        }),
                        None => return,
                    }
                }
                Some(Analysis::Dc { sweeps: out })
            }
            AnalysisStmt::Noise {
                output,
                source,
                sweep: sw,
            } => {
                let out = output_nodes(b, output);
                let OutputVar::Voltage(p, n) = out else {
                    b.error(
                        DiagCode::Syntax,
                        ".noise output must be V(node[,ref])",
                        s.span,
                    );
                    return;
                };
                sweep(b, frame, sw, s.span, true).map(|sweep| Analysis::Noise {
                    output: (p, n),
                    input_source: fold(source),
                    sweep,
                })
            }
            AnalysisStmt::Tf { output, source } => {
                let output = output_nodes(b, output);
                Some(Analysis::Tf {
                    output,
                    input_source: fold(source),
                })
            }
            AnalysisStmt::Fra { args } => (|| {
                // `.fra [Tstart=] [dTmax=] [Tstep=] [Tstop=] [uic] [startup]
                // [convreport] [loadstate[=f]] [savestate[=f]] [savestatetime=t]`;
                // anything else (`steady`, `step`, `nodiscard`, positional
                // numbers) is a syntax error (oracle).
                let (mut tstep, mut tstop, mut tstart, mut tmax) = (0.0, None, 0.0, None);
                let (mut uic, mut startup) = (false, false);
                let mut save_file: Option<Option<String>> = None;
                let mut save_time = None;
                for a in args {
                    match &a.kind {
                        ArgKind::Word(w) => match fold(w).as_str() {
                            "uic" => uic = true,
                            "startup" => startup = true,
                            "convreport" => {
                                b.c.options
                                    .other
                                    .insert("tran_convreport".into(), "1".into());
                            }
                            "loadstate" => {
                                b.c.loadstate = Some(StateLoad {
                                    file: None,
                                    reset: false,
                                })
                            }
                            "savestate" => save_file = Some(None),
                            _ => {
                                b.error(DiagCode::Syntax, "syntax error", a.span);
                                return None;
                            }
                        },
                        ArgKind::Assign { key, value } => {
                            let k = fold(key);
                            match k.as_str() {
                                "loadstate" | "savestate" => {
                                    let ArgKind::Str(f) = &value.kind else {
                                        b.error(
                                            DiagCode::Syntax,
                                            "Expected quoted string here.",
                                            value.span,
                                        );
                                        return None;
                                    };
                                    if k == "loadstate" {
                                        b.c.loadstate = Some(StateLoad {
                                            file: Some(f.clone()),
                                            reset: false,
                                        });
                                    } else {
                                        save_file = Some(Some(f.clone()));
                                    }
                                }
                                "tstart" | "dtmax" | "tmaxstep" | "tstep" | "dtstep" | "tstop"
                                | "savestatetime" => {
                                    let Ok(x) = frame.num(value) else {
                                        b.error(DiagCode::BadValue, "Bad value", value.span);
                                        return None;
                                    };
                                    match k.as_str() {
                                        "tstart" => tstart = x,
                                        "dtmax" | "tmaxstep" => tmax = Some(x),
                                        "tstep" | "dtstep" => tstep = x,
                                        "tstop" => tstop = Some(x),
                                        _ => save_time = Some(x),
                                    }
                                }
                                _ => {
                                    b.error(DiagCode::Syntax, "syntax error", a.span);
                                    return None;
                                }
                            }
                        }
                        _ => {
                            b.error(DiagCode::Syntax, "syntax error", a.span);
                            return None;
                        }
                    }
                }
                if let Some(file) = save_file {
                    b.c.savestates.push(StateSave {
                        file,
                        time: save_time,
                    });
                }
                if let Some(t) = tstop {
                    b.tstop = Some(t);
                }
                Some(Analysis::Fra {
                    tstep,
                    tstop,
                    tstart,
                    tmaxstep: tmax,
                    uic,
                    startup,
                })
            })(),
        };
        if let Some(an) = an {
            b.c.analyses.push(an);
        }
    }
}

/// Checks that need the instantiated circuit.
pub(crate) fn check_analyses(b: &Builder, stmts: &[&Stmt]) {
    let is_source = |name: &str| {
        b.c.elements.iter().any(|e| {
            e.name == name
                && matches!(
                    e.kind,
                    ElementKind::VoltageSource | ElementKind::CurrentSource
                )
        })
    };
    for a in &b.c.analyses {
        let span = stmts
            .iter()
            .find(|s| matches!(s.kind, StmtKind::Analysis(_)))
            .map(|s| s.span)
            .unwrap_or_default();
        match a {
            Analysis::Dc { sweeps } => {
                for sw in sweeps {
                    if sw.source != "temp" && !is_source(&sw.source) {
                        b.error(
                            DiagCode::BadValue,
                            format!(
                                "DC sweep source must be an independent source. (`{}`)",
                                sw.source
                            ),
                            span,
                        );
                    }
                }
            }
            Analysis::Noise { input_source, .. } | Analysis::Tf { input_source, .. }
                if !is_source(input_source) =>
            {
                b.error(
                    DiagCode::BadValue,
                    format!("`{input_source}` is not an independent source"),
                    span,
                );
            }
            _ => {}
        }
    }
}

pub(crate) fn outputs(b: &mut Builder, frame: &Frame, stmts: &[&Stmt]) {
    for s in stmts {
        match &s.kind {
            StmtKind::Ic(items) | StmtKind::Nodeset(items) => {
                ic_items(b, frame, matches!(s.kind, StmtKind::Ic(_)), items);
            }
            StmtKind::Other { name, args } if name == "loadbias" => {
                loadbias(b, frame, args, s.span)
            }
            StmtKind::Save(list) => b.c.saves.extend(list.iter().cloned()),
            StmtKind::Meas(m) => b.c.measures.push(MeasureSpec {
                analysis: m.analysis.clone(),
                name: m.name.clone(),
                body: m.body.clone(),
                span: s.span,
            }),
            StmtKind::Four(args) => four(b, frame, args, s.span),
            StmtKind::Other { name, args } if name == "net" => net(b, frame, args, s.span),
            StmtKind::Other { name, args } if name == "wave" => wave(b, frame, args, s.span),
            StmtKind::Other { name, args } if name == "savestate" || name == "loadstate" => {
                state_directive(b, frame, name == "savestate", args)
            }
            _ => {}
        }
    }
}

/// `.loadbias <file>`: the `.nodeset` lines of the file (as `.savebias`
/// writes them) apply (oracle, coverage/directives/loadbias; a missing
/// file is "File not found.").
fn loadbias(b: &mut Builder, frame: &Frame, args: &[Arg], span: Span) {
    let Some(a) = args.first() else {
        b.error(DiagCode::Syntax, ".loadbias: expected a file name", span);
        return;
    };
    let Ok(name) = frame.text(a) else { return };
    let Some(path) = b.resolve_data_file(&name, a.span) else {
        return;
    };
    let Ok(bytes) = std::fs::read(&path) else {
        b.error(DiagCode::FileNotFound, "File not found.", a.span);
        return;
    };
    let text = crate::source::decode(&bytes).0;
    // the file has no title line
    let nl = crate::parser::parse_str(&format!("*\n{text}"), &path);
    for st in &nl.stmts {
        if let StmtKind::Nodeset(items) = &st.kind {
            ic_items(b, frame, false, items);
        }
    }
}

/// `.ic` / `.nodeset` items.
fn ic_items(b: &mut Builder, frame: &Frame, is_ic: bool, items: &[IcItem]) {
    for it in items {
        let Ok(v) = frame.num(&it.value) else {
            continue;
        };
        match &it.target {
            IcTarget::Voltage(n, None) => {
                let id = top_node(b, n);
                if is_ic {
                    b.c.ics.push(InitialCondition::NodeVoltage(id, v));
                } else {
                    b.c.nodesets.push((id, v));
                }
            }
            IcTarget::Voltage(n, Some(r)) => {
                let (a, r) = (top_node(b, n), top_node(b, r));
                if is_ic {
                    b.c.ics.push(InitialCondition::NodeVoltageDiff(a, r, v));
                } else {
                    b.warn(
                        DiagCode::Unsupported,
                        "Differential V(a,b) .nodeset is not supported (ignored)",
                        it.span,
                    );
                }
            }
            IcTarget::Current(l) if is_ic => {
                b.c.ics.push(InitialCondition::InductorCurrent(fold(l), v))
            }
            IcTarget::Current(_) => b.warn(
                DiagCode::Unsupported,
                ".nodeset only accepts V(node)",
                it.span,
            ),
        }
    }
}

/// `.net [V(out[,ref])|I(Rout)] <Vin|Iin> [Rin=<val>] [Rout=<val>]`.
fn net(b: &mut Builder, frame: &Frame, args: &[Arg], span: Span) {
    let mut output = None;
    let mut input = None;
    let mut rin = None;
    let mut rout = None;
    for a in args {
        if let Some((k, v)) = a.assign() {
            let Ok(x) = frame.num(v) else { return };
            match k {
                "rin" => rin = Some(x),
                "rout" => rout = Some(x),
                _ => {
                    b.error(
                        DiagCode::Syntax,
                        format!("Unknown .net parameter `{k}`"),
                        a.span,
                    );
                    return;
                }
            }
        } else if let Some(o) = crate::parser::output_spec(a) {
            if output.is_some() || input.is_some() {
                b.error(DiagCode::Syntax, "Unexpected .net output port", a.span);
                return;
            }
            output = Some(output_nodes(b, &o));
        } else if let Some(w) = a.word_folded() {
            if input.is_some() {
                b.error(DiagCode::Syntax, "Expected end of line here.", a.span);
                return;
            }
            input = Some(w);
        } else {
            b.error(DiagCode::Syntax, "Unexpected .net argument", a.span);
            return;
        }
    }
    let Some(input_source) = input else {
        b.error(
            DiagCode::Syntax,
            ".net [V(out[,ref])|I(Rout)] <Vin|Iin> [Rin=<val>] [Rout=<val>]",
            span,
        );
        return;
    };
    let spec = NetSpec {
        output,
        input_source,
        rin,
        rout,
    };
    b.c.nets.push(spec.clone());
    b.c.net = Some(spec);
}

/// `.savestate [<file>] [time=<t>]` / `.loadstate [<file>] [reset]`.
fn state_directive(b: &mut Builder, frame: &Frame, save: bool, args: &[Arg]) {
    let mut file = None;
    let mut time = None;
    let mut reset = false;
    for a in args {
        match &a.kind {
            ArgKind::Str(s) if file.is_none() => file = Some(s.clone()),
            ArgKind::Word(w) if !save && w.eq_ignore_ascii_case("reset") => reset = true,
            // unquoted names are accepted (LTspice's help asks for quotes)
            ArgKind::Word(_) if file.is_none() => {
                file = Some(b.sources.snippet(a.span).to_string())
            }
            ArgKind::Assign { key, value } if save && key == "time" => {
                time = frame.num(value).ok();
            }
            _ => {
                b.error(DiagCode::Syntax, "Expected end of line here.", a.span);
                return;
            }
        }
    }
    if save {
        b.c.savestates.push(StateSave { file, time });
    } else {
        b.c.loadstate = Some(StateLoad { file, reset });
    }
}

/// `.wave <file.wav>|<string expression> <Nbits> <SampleRate> <trace> ...`.
fn wave(b: &mut Builder, frame: &Frame, args: &[Arg], span: Span) {
    if args.len() < 4 {
        b.error(
            DiagCode::Syntax,
            ".wave <filename.wav> <Nbits> <SampleRate> V(out) [V(out2) ...]",
            span,
        );
        return;
    }
    let file = match &args[0].kind {
        ArgKind::Str(s) => s.clone(),
        ArgKind::Word(_) => b.sources.snippet(args[0].span).to_string(),
        _ => match frame.text(&args[0]) {
            Ok(t) => t,
            Err(()) => return,
        },
    };
    let (Ok(bits), Ok(rate)) = (frame.num(&args[1]), frame.num(&args[2])) else {
        return;
    };
    if !(1.0..=32.0).contains(&bits) {
        b.error(
            DiagCode::BadValue,
            ".wave: the number of bits must be 1 to 32",
            args[1].span,
        );
        return;
    }
    if !(1.0..=4294967295.0).contains(&rate) {
        b.error(
            DiagCode::BadValue,
            ".wave: the sample rate must be 1 to 4294967295",
            args[2].span,
        );
        return;
    }
    // Only single-node voltages and device currents (`V(a,b)` is a syntax
    // error in LTspice).
    let mut traces = Vec::new();
    for a in &args[3..] {
        let ok = matches!(&a.kind, ArgKind::Call { name, args }
            if (name == "v" || name.starts_with('i')) && args.len() == 1);
        if !ok {
            b.error(DiagCode::Syntax, "Syntax error.", a.span);
            return;
        }
        traces.push(b.sources.snippet(a.span).to_string());
    }
    b.c.waves.push(WaveSpec {
        file,
        bits: bits as u32,
        sample_rate: rate,
        traces,
    });
}

fn four(b: &mut Builder, frame: &Frame, args: &[Arg], span: Span) {
    let mut vals = Vec::new();
    let mut i = 0;
    while i < args.len() && matches!(&args[i].kind, ArgKind::Word(w) if tspice_units::is_number(w))
        || i < args.len() && matches!(args[i].kind, ArgKind::Expr(_))
    {
        match frame.num(&args[i]) {
            Ok(v) => vals.push(v),
            Err(()) => return,
        }
        i += 1;
    }
    let outputs: Vec<String> = args[i..]
        .iter()
        .map(|a| b.sources.snippet(a.span).to_string())
        .collect();
    if vals.is_empty() || outputs.is_empty() {
        b.error(
            DiagCode::Syntax,
            ".four <freq> [Nharmonics] [Nperiods] <trace> ...",
            span,
        );
        return;
    }
    b.c.fourier.push(FourierSpec {
        freq: vals[0],
        nharmonics: vals.get(1).map(|x| *x as u32).unwrap_or(9),
        nperiods: vals.get(2).copied(),
        outputs,
    });
}
