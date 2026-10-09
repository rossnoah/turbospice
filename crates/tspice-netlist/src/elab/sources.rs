//! Independent sources: DC/AC values and PULSE/SINE/EXP/SFFM/PWL waveforms.

use tspice_expr::{Expr, fold};

use crate::ast::*;
use crate::circuit::{AcSpec, ElementKind, SourceSpec};
use crate::diag::DiagCode;
use crate::source::Span;

use super::build::{Builder, Inst};
use super::devices::apply_named;

fn is_value(a: &Arg) -> bool {
    match &a.kind {
        ArgKind::Word(w) => tspice_units::is_number(w),
        ArgKind::Expr(_) => true,
        _ => false,
    }
}

pub(crate) fn source<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, el: &ElementStmt, span: Span) {
    let kind = if el.letter == 'v' {
        ElementKind::VoltageSource
    } else {
        ElementKind::CurrentSource
    };
    let args = &el.args;
    if args.len() < 2
        || args[..2].iter().any(|a| {
            !matches!(
                a.kind,
                ArgKind::Word(_) | ArgKind::Expr(_) | ArgKind::Str(_)
            )
        })
    {
        b.error(
            DiagCode::NodeCount,
            format!("{}: Expected 2 node names here.", el.name),
            el.name_span,
        );
        return;
    }
    let (mut e, disp) = b.new_element(inst, el, kind);
    let (Some(n1), Some(n2)) = (b.node(inst, &args[0]), b.node(inst, &args[1])) else {
        return;
    };
    e.nodes = vec![n1, n2];
    let frame = inst.frame;
    let mut dc: Option<f64> = None;
    let mut dc_expr: Option<Expr> = None;
    let mut wave: Option<SourceSpec> = None;
    let rest = &args[2..];
    let mut i = 0;
    let set_wave = |b: &mut Builder<'s>, wave: &mut Option<SourceSpec>, w: SourceSpec, sp: Span| {
        if wave.is_some() {
            b.error(
                DiagCode::Syntax,
                "Only one waveform specification is allowed",
                sp,
            );
        }
        *wave = Some(w);
    };
    let mut r_span: Option<Span> = None;
    while i < rest.len() {
        let a = &rest[i];
        i += 1;
        match &a.kind {
            ArgKind::Word(w) => {
                let f = fold(w);
                match f.as_str() {
                    "dc" => match rest.get(i) {
                        Some(v) if is_value(v) => {
                            i += 1;
                            dc = frame.num(v).ok();
                        }
                        _ => b.error(DiagCode::BadValue, "Expected a value after DC", a.span),
                    },
                    "ac" => match rest.get(i) {
                        Some(v) if is_value(v) => {
                            i += 1;
                            let mag = frame.num(v).unwrap_or(0.0);
                            let mut phase = 0.0;
                            if let Some(p) = rest.get(i)
                                && is_value(p)
                            {
                                i += 1;
                                phase = frame.num(p).unwrap_or(0.0);
                            }
                            e.ac = Some(AcSpec {
                                mag,
                                phase_deg: phase,
                            });
                        }
                        _ => b.error(DiagCode::BadValue, "Expected a value after AC", a.span),
                    },
                    "pwl" => {
                        let start = i;
                        while i < rest.len() && pwl_token(&rest[i]) {
                            i += 1;
                        }
                        let toks: Vec<&Arg> = rest[start..i].iter().collect();
                        if let Some(p) = pwl(b, inst, &toks, a.span) {
                            set_wave(b, &mut wave, p, a.span);
                        }
                    }
                    _ if super::devices_flag(&f) => e.flags.push(f),
                    _ if tspice_units::is_number(w) || frame.lookup(&f).is_some() => {
                        if dc.is_some() || dc_expr.is_some() {
                            b.error(DiagCode::Syntax, "Unknown parameter", a.span);
                        } else {
                            dc = frame.num(a).ok();
                        }
                    }
                    _ => b.error(DiagCode::Syntax, format!("Unknown parameter `{w}`"), a.span),
                }
            }
            ArgKind::Expr(ea) => {
                if dc.is_some() || dc_expr.is_some() {
                    b.error(DiagCode::Syntax, "Unknown parameter", a.span);
                    continue;
                }
                match &ea.expr {
                    Some(x) if x.depends_on_circuit(&|n| n == "time") => {
                        dc_expr = b.behavioral(inst, x, a.span, &[]);
                    }
                    Some(_) => dc = frame.num(a).ok(),
                    None => {}
                }
            }
            ArgKind::Call { name, args: cargs } => {
                let fa: Vec<&Arg> = cargs.iter().collect();
                match name.as_str() {
                    "pulse" | "sin" | "sine" | "exp" | "sffm" => {
                        if let Some(w) = waveform(b, inst, name, &fa, a.span) {
                            set_wave(b, &mut wave, w, a.span);
                        }
                    }
                    "pwl" => {
                        // PWL(...) followed by more PWL tokens (REPEAT ...)
                        let mut toks = fa;
                        while i < rest.len() && pwl_token(&rest[i]) {
                            toks.push(&rest[i]);
                            i += 1;
                        }
                        if let Some(p) = pwl(b, inst, &toks, a.span) {
                            set_wave(b, &mut wave, p, a.span);
                        }
                    }
                    "step" => {
                        let mut uniq: Vec<f64> = Vec::new();
                        for (k, v) in cargs.iter().enumerate() {
                            if let Ok(x) = frame.num(v) {
                                e.params.insert(format!("step{}", k + 1), x);
                                if !uniq.contains(&x) {
                                    uniq.push(x);
                                }
                            }
                        }
                        // oracle (answers.md "Step loads")
                        if uniq.len() < 2 {
                            b.error(
                                DiagCode::BadValue,
                                "There must be at least two unique step currents in the step list.",
                                span,
                            );
                        }
                    }
                    _ => b.error(
                        DiagCode::Syntax,
                        format!("Unknown source function `{name}()`"),
                        a.span,
                    ),
                }
            }
            ArgKind::Assign { key, value } => match key.as_str() {
                "ac" => match &value.kind {
                    ArgKind::List(l) if !l.is_empty() => {
                        let mag = frame.num(&l[0]).unwrap_or(0.0);
                        let phase = l.get(1).and_then(|p| frame.num(p).ok()).unwrap_or(0.0);
                        e.ac = Some(AcSpec {
                            mag,
                            phase_deg: phase,
                        });
                    }
                    _ => {
                        if let Ok(mag) = frame.num(value) {
                            e.ac = Some(AcSpec {
                                mag,
                                phase_deg: 0.0,
                            });
                        }
                    }
                },
                "dc" => dc = frame.num(value).ok(),
                // oracle: current sources reject Trigger= ("Unknown parameter")
                "trigger" if el.letter == 'i' => {
                    b.error(DiagCode::Syntax, "Unknown parameter", a.span);
                }
                "trigger" => {
                    if let ArgKind::Expr(ea) = &value.kind
                        && let Some(x) = ea
                            .expr
                            .as_ref()
                            .and_then(|x| b.behavioral(inst, x, value.span, &[]))
                    {
                        e.exprs.insert("trigger".into(), x);
                    }
                }
                "wavefile" => {
                    if let Ok(t) = frame.text(value)
                        && let Some(p) = b.resolve_data_file(&t, value.span)
                    {
                        e.extra.push(format!("wavefile={}", p.display()));
                    }
                }
                "table" | "tbl" if el.letter == 'i' => {
                    if let ArgKind::Group(items) = &value.kind {
                        let vals: Result<Vec<f64>, ()> =
                            items.iter().map(|x| frame.num(x)).collect();
                        if let Ok(vals) = vals {
                            let (a1, a2) = (
                                b.c.nodes[n1 as usize].clone(),
                                b.c.nodes[n2 as usize].clone(),
                            );
                            let mut targs = vec![Expr::Voltage(a1, Some(a2))];
                            targs.extend(vals.into_iter().map(Expr::Num));
                            e.exprs
                                .insert("table".into(), Expr::Call("table".into(), targs));
                        }
                    } else {
                        apply_named(b, inst, &mut e, key, value);
                    }
                }
                // `I1 a b R=500`: a resistor (oracle: I = V(a,b)/R).
                "r" if el.letter == 'i' => match frame.num(value) {
                    Ok(r) => {
                        r_span = Some(a.span);
                        let (a1, a2) = (
                            b.c.nodes[n1 as usize].clone(),
                            b.c.nodes[n2 as usize].clone(),
                        );
                        e.exprs.insert(
                            "i".into(),
                            Expr::Binary(
                                tspice_expr::BinaryOp::Div,
                                Box::new(Expr::Voltage(a1, Some(a2))),
                                Box::new(Expr::Num(r)),
                            ),
                        );
                    }
                    Err(()) => return,
                },
                _ => apply_named(b, inst, &mut e, key, value),
            },
            ArgKind::Group(_) | ArgKind::Str(_) | ArgKind::List(_) => {
                b.error(DiagCode::Syntax, "Unknown parameter", a.span);
            }
        }
    }
    // `I1 a b 1m R=2k` is fatal in LTspice (oracle): R= makes the source a
    // resistor and cannot be combined with a current.
    if let Some(sp) = r_span
        && (dc.is_some() || dc_expr.is_some() || wave.is_some())
    {
        b.error(
            DiagCode::BadValue,
            "Current specified with a resistance for load current.",
            sp,
        );
        return;
    }
    // Source stepping (`.step V1 ...`) replaces the DC value.
    if let Some(v) = b.source_overrides.get(&e.name) {
        dc = Some(*v);
        dc_expr = None;
    }
    e.source = Some(match (wave, dc_expr) {
        (Some(w), _) => {
            if let Some(d) = dc {
                e.params.insert("dc".into(), d);
            }
            w
        }
        (None, Some(x)) => SourceSpec::Expr(x),
        (None, None) => SourceSpec::Dc(dc.unwrap_or(0.0)),
    });
    b.push(e, disp, span);
}

fn pwl_token(a: &Arg) -> bool {
    match &a.kind {
        ArgKind::Word(w) => {
            let f = fold(w);
            tspice_units::is_number(w)
                || w.starts_with('+')
                || matches!(f.as_str(), "repeat" | "for" | "forever" | "endrepeat")
        }
        ArgKind::Expr(_) | ArgKind::Group(_) => true,
        ArgKind::Call { name, .. } => name == "forever",
        ArgKind::Assign { key, .. } => {
            matches!(
                key.as_str(),
                "file" | "time_scale_factor" | "value_scale_factor" | "scopedata"
            )
        }
        _ => false,
    }
}

fn waveform<'s>(
    b: &mut Builder<'s>,
    inst: &Inst<'s, '_>,
    name: &str,
    args: &[&Arg],
    span: Span,
) -> Option<SourceSpec> {
    let mut v = Vec::with_capacity(args.len());
    for a in args {
        if let ArgKind::Word(w) = &a.kind
            && !tspice_units::is_number(w)
        {
            // oracle OQ-L12: bare names need braces inside PULSE(...) etc.
            b.error(
                DiagCode::Syntax,
                format!("Expected \")\" here. (use {{{w}}} for a parameter)"),
                a.span,
            );
            return None;
        }
        if a.is_assign() {
            b.error(
                DiagCode::Syntax,
                "Unexpected name=value inside a source function",
                a.span,
            );
            return None;
        }
        v.push(inst.frame.num(a).ok()?);
    }
    let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
    Some(match name {
        "pulse" => {
            if v.len() < 4 {
                b.error(
                    DiagCode::BadValue,
                    format!(
                        "Minimum of 4 parameters required. Only {} specified.",
                        v.len()
                    ),
                    span,
                );
                return None;
            }
            // 4 params: no Tfall -> stays high forever (oracle OQ-X2).
            let (tf, ton) = if v.len() == 4 {
                (0.0, f64::INFINITY)
            } else {
                (g(4), g(5))
            };
            SourceSpec::Pulse {
                v1: g(0),
                v2: g(1),
                td: g(2),
                tr: g(3),
                tf,
                ton,
                tper: g(6),
                ncycles: v.get(7).copied(),
            }
        }
        "sin" | "sine" => SourceSpec::Sin {
            voff: g(0),
            vamp: g(1),
            freq: g(2),
            td: g(3),
            theta: g(4),
            phi: g(5),
            ncycles: v.get(6).copied(),
        },
        "exp" => SourceSpec::Exp {
            v1: g(0),
            v2: g(1),
            td1: g(2),
            tau1: g(3),
            td2: g(4),
            tau2: g(5),
        },
        _ => SourceSpec::Sffm {
            voff: g(0),
            vamp: g(1),
            fcar: g(2),
            mdi: g(3),
            fsig: g(4),
        },
    })
}

/// Flatten groups / `PWL(...)` calls into one token stream.
fn flatten<'a>(toks: &[&'a Arg], out: &mut Vec<&'a Arg>) {
    for t in toks {
        match &t.kind {
            ArgKind::Group(items) => flatten(&items.iter().collect::<Vec<_>>(), out),
            ArgKind::Call { name, args } if name == "forever" || name == "pwl" => {
                if name == "forever" {
                    out.push(t); // marker; handled in pwl_seq
                }
                flatten(&args.iter().collect::<Vec<_>>(), out);
            }
            _ => out.push(t),
        }
    }
}

fn pwl<'s>(
    b: &mut Builder<'s>,
    inst: &Inst<'s, '_>,
    toks: &[&Arg],
    span: Span,
) -> Option<SourceSpec> {
    let mut flat = Vec::new();
    flatten(toks, &mut flat);
    let mut tscale = 1.0;
    let mut vscale = 1.0;
    let mut body = Vec::new();
    for t in flat {
        match t.assign() {
            Some(("time_scale_factor", v)) => tscale = inst.frame.num(v).ok()?,
            Some(("value_scale_factor", v)) => vscale = inst.frame.num(v).ok()?,
            _ => body.push(t),
        }
    }
    let mut pts = pwl_seq(b, inst, &body, span)?;
    for p in &mut pts {
        p.0 *= tscale;
        p.1 *= vscale;
    }
    if let Some(w) = pts.windows(2).find(|w| w[1].0 <= w[0].0) {
        let _ = w;
        b.error(
            DiagCode::BadValue,
            "PWL: Monotonically increasing value expected.",
            span,
        );
        return None;
    }
    Some(SourceSpec::Pwl { points: pts })
}

/// Parse a PWL token sequence; times relative to the sequence start.
fn pwl_seq<'s>(
    b: &mut Builder<'s>,
    inst: &Inst<'s, '_>,
    toks: &[&Arg],
    span: Span,
) -> Option<Vec<(f64, f64)>> {
    let frame = inst.frame;
    let mut pts: Vec<(f64, f64)> = Vec::new();
    let mut pending: Option<f64> = None;
    let mut relative = false;
    let mut i = 0;
    while i < toks.len() {
        let t = toks[i];
        i += 1;
        let word = t.word_folded();
        let is_forever_call = matches!(&t.kind, ArgKind::Call { name, .. } if name == "forever");
        if word.as_deref() == Some("repeat") || is_forever_call {
            // REPEAT FOR n ... ENDREPEAT | REPEAT FOREVER ... ENDREPEAT
            let count: Option<usize>;
            if is_forever_call {
                count = None;
            } else {
                match toks.get(i).and_then(|x| x.word_folded()).as_deref() {
                    Some("forever") => {
                        count = None;
                        i += 1;
                    }
                    Some("for") => {
                        let n = toks.get(i + 1).and_then(|x| frame.num(x).ok());
                        let Some(n) = n else {
                            b.error(DiagCode::Syntax, "PWL: expected REPEAT FOR <n>", t.span);
                            return None;
                        };
                        count = Some(n.max(0.0) as usize);
                        i += 2;
                    }
                    _ => {
                        if matches!(toks.get(i).map(|x| &x.kind), Some(ArgKind::Call { name, .. }) if name == "forever")
                        {
                            count = None;
                        } else {
                            b.error(
                                DiagCode::Syntax,
                                "PWL: expected FOR <n> or FOREVER after REPEAT",
                                t.span,
                            );
                            return None;
                        }
                    }
                }
            }
            // find the matching ENDREPEAT
            let start = i;
            let mut depth = 1;
            while i < toks.len() {
                match toks[i].word_folded().as_deref() {
                    Some("repeat") => depth += 1,
                    Some("endrepeat") => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            if depth != 0 {
                b.error(DiagCode::Syntax, "PWL: missing ENDREPEAT", t.span);
                return None;
            }
            let inner = pwl_seq(b, inst, &toks[start..i], span)?;
            i += 1; // ENDREPEAT
            let Some(&(period, _)) = inner.last() else {
                continue;
            };
            if period <= 0.0 {
                b.error(
                    DiagCode::BadValue,
                    "PWL: REPEAT block has zero length",
                    t.span,
                );
                return None;
            }
            let base = pts.last().map(|p| p.0).unwrap_or(0.0);
            let n = match count {
                Some(n) => n,
                None => match b.tstop {
                    Some(ts) => ((ts - base) / period).ceil().max(1.0) as usize + 1,
                    None => {
                        b.warn(
                            DiagCode::Other,
                            "PWL: REPEAT FOREVER without .tran; expanded once",
                            t.span,
                        );
                        1
                    }
                },
            };
            if n.saturating_mul(inner.len()) > 50_000_000 {
                b.error(
                    DiagCode::Other,
                    "PWL: too many points after REPEAT expansion",
                    t.span,
                );
                return None;
            }
            // A block whose first time is 0 starts on the previous point:
            // LTspice joins the two when their values agree and rejects the
            // source when they differ (oracle).
            for k in 0..n {
                for (j, p) in inner.iter().enumerate() {
                    let at = (base + k as f64 * period + p.0, p.1);
                    if let Some(last) = pts.last()
                        && at.0 == last.0
                    {
                        if at.1 != last.1 {
                            let msg = if k == 0 {
                                format!(
                                    "Conflict: This value differs from the previous value ({}) at the same time point.",
                                    last.1
                                )
                            } else {
                                "Conflict: Last value differs from first value.".to_string()
                            };
                            b.error(DiagCode::BadValue, msg, t.span);
                            return None;
                        }
                        if j == 0 {
                            continue;
                        }
                    }
                    pts.push(at);
                }
            }
            continue;
        }
        if let Some(("file" | "scopedata", v)) = t.assign() {
            let name = frame.text(v).ok()?;
            let path = b.resolve_data_file(&name, v.span)?;
            let text = crate::source::decode(&std::fs::read(&path).ok()?).0;
            let nums = match tspice_units::parse_number_list(&text) {
                Ok(n) => n,
                Err(e) => {
                    b.error(
                        DiagCode::BadValue,
                        format!("{}: {e}", path.display()),
                        v.span,
                    );
                    return None;
                }
            };
            if nums.len() % 2 != 0 {
                b.error(
                    DiagCode::BadValue,
                    format!("{}: odd number of values", path.display()),
                    v.span,
                );
                return None;
            }
            let base = pts.last().map(|p| p.0).unwrap_or(0.0);
            let _ = base;
            for c in nums.chunks(2) {
                pts.push((c[0], c[1]));
            }
            continue;
        }
        // `+` alone marks the next (braced) time value as relative.
        if word.as_deref() == Some("+") {
            relative = true;
            continue;
        }
        let x = match &t.kind {
            ArgKind::Word(w) if w.starts_with('+') && pending.is_none() => {
                relative = true;
                tspice_units::parse_number(&w[1..])
                    .ok()
                    .or_else(|| frame.num(t).ok())
            }
            ArgKind::Word(_) | ArgKind::Expr(_) => frame.num(t).ok(),
            _ => {
                b.error(DiagCode::Syntax, "PWL: unexpected token", t.span);
                return None;
            }
        };
        let x = x?;
        match pending.take() {
            None => {
                let tt = if relative {
                    pts.last().map(|p| p.0).unwrap_or(0.0) + x
                } else {
                    x
                };
                relative = false;
                pending = Some(tt);
            }
            Some(tt) => pts.push((tt, x)),
        }
    }
    if pending.is_some() {
        b.error(
            DiagCode::BadValue,
            "PWL: odd number of values (time without value)",
            span,
        );
        return None;
    }
    Some(pts)
}
