//! Element lines -> [`Element`]s.

use tspice_expr::{BinaryOp, Expr, Value, fold};

use crate::ast::*;
use crate::circuit::{Element, ElementKind};
use crate::diag::DiagCode;
use crate::source::Span;

use super::build::{Builder, Inst};

/// Instance flags (present = on; `flag=0` turns them off).
const FLAGS: &[&str] = &[
    "off",
    "on",
    "noiseless",
    "load",
    "linear",
    "asym",
    "pchan",
    "nchan",
    "oneway",
    "zm",
    "halfsine",
    "noctrl",
];

fn split(args: &[Arg]) -> (Vec<&Arg>, Vec<(&str, &Arg)>) {
    let mut pos = Vec::new();
    let mut named = Vec::new();
    for a in args {
        match &a.kind {
            ArgKind::Assign { key, value } => named.push((key.as_str(), value.as_ref())),
            // `S1 90 91 (50,99) model`, `EZ (145 0) (45 0) 1`: node groups
            ArgKind::Group(items)
                if pos.len() < 4
                    && !items.is_empty()
                    && items.iter().all(|i| matches!(&i.kind, ArgKind::Word(w) if !tspice_units::is_number(w) || w.chars().all(|c| c.is_ascii_digit()))) =>
            {
                pos.extend(items.iter())
            }
            _ => pos.push(a),
        }
    }
    (pos, named)
}

fn is_number_word(a: &Arg) -> bool {
    matches!(&a.kind, ArgKind::Word(w) if tspice_units::is_number(w))
}

/// Does this expression need circuit state?
fn dynamic_expr(e: &Expr, dynamic: &[&str]) -> bool {
    e.depends_on_circuit(&|n| n == "time" || dynamic.contains(&n))
}

/// Free names allowed in instance-parameter expressions of an element.
fn special_dynamic(el: &Element) -> &'static [&'static str] {
    if el.kind == ElementKind::Special {
        &["freq"]
    } else {
        &[]
    }
}

/// Apply a `key=value` instance parameter.
pub(crate) fn apply_named<'s>(
    b: &mut Builder<'s>,
    inst: &Inst<'s, '_>,
    el: &mut Element,
    key: &str,
    v: &Arg,
) {
    let frame = inst.frame;
    if FLAGS.contains(&key) {
        if let Ok(x) = frame.num(v)
            && x >= 0.5
        {
            el.flags.push(key.to_string());
        }
        return;
    }
    match &v.kind {
        ArgKind::List(items) => {
            for (i, it) in items.iter().enumerate() {
                if let Ok(x) = frame.num(it) {
                    el.params.insert(format!("{key}{}", i + 1), x);
                }
            }
        }
        // A-device (OTA) noise densities may be functions of `freq`
        ArgKind::Expr(ea)
            if ea
                .expr
                .as_ref()
                .is_some_and(|e| dynamic_expr(e, special_dynamic(el))) =>
        {
            let dynamic = special_dynamic(el);
            if let Some(e) = b.behavioral(inst, ea.expr.as_ref().unwrap(), v.span, dynamic) {
                el.exprs.insert(key.to_string(), e);
            }
        }
        ArgKind::Str(s) => el.extra.push(format!("{key}={s}")),
        ArgKind::Word(w) if !tspice_units::is_number(w) && frame.lookup(&fold(w)).is_none() => {
            el.extra.push(format!("{key}={w}"))
        }
        ArgKind::Group(_) | ArgKind::Call { .. } => b.warn(
            DiagCode::Syntax,
            format!("Unexpected value for `{key}` (ignored)"),
            v.span,
        ),
        _ => match frame.eval_arg(v, v.span) {
            Ok(Value::Num(x)) => {
                let k = match key {
                    "tc" => "tc1",
                    // aliases of m on resistors and diodes (oracle,
                    // coverage res_temp4, diode_dc5)
                    "mfact" | "mfactor"
                        if matches!(el.kind, ElementKind::Resistor | ElementKind::Diode) =>
                    {
                        "m"
                    }
                    _ => key,
                };
                el.params.insert(k.to_string(), x);
            }
            Ok(Value::Str(s)) => el.extra.push(format!("{key}={s}")),
            Err(()) => {}
        },
    }
}

fn need_nodes(b: &Builder, el: &ElementStmt, pos: &[&Arg], n: usize) -> bool {
    if pos.len() < n
        || pos[..n].iter().any(|a| {
            !matches!(
                a.kind,
                ArgKind::Word(_) | ArgKind::Expr(_) | ArgKind::Str(_)
            )
        })
    {
        b.error(
            DiagCode::NodeCount,
            format!("{}: Expected {n} node names here.", el.name),
            el.name_span,
        );
        return false;
    }
    true
}

fn nodes<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, args: &[&Arg]) -> Option<Vec<u32>> {
    args.iter().map(|a| b.node(inst, a)).collect()
}

/// Value of a positional argument, keeping circuit-dependent expressions.
enum Val {
    Num(f64),
    Expr(Expr),
}

fn value<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, a: &Arg, dynamic: &[&str]) -> Option<Val> {
    if let ArgKind::Expr(ea) = &a.kind
        && let Some(e) = &ea.expr
        && dynamic_expr(e, dynamic)
    {
        return b.behavioral(inst, e, a.span, dynamic).map(Val::Expr);
    }
    inst.frame.num(a).ok().map(Val::Num)
}

pub(crate) fn element<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, el: &ElementStmt, span: Span) {
    match el.letter {
        'r' | 'c' | 'l' => passive(b, inst, el, span),
        'k' => coupling(b, inst, el, span),
        'v' | 'i' => super::sources::source(b, inst, el, span),
        'e' | 'g' => vc_source(b, inst, el, span),
        'f' | 'h' => cc_source(b, inst, el, span),
        'b' => behavioral_source(b, inst, el, span),
        'd' => semi(b, inst, el, span, ElementKind::Diode, 2, 2),
        'q' => semi(b, inst, el, span, ElementKind::Bjt, 3, 4),
        'j' => semi(b, inst, el, span, ElementKind::Jfet, 3, 3),
        'm' => semi(b, inst, el, span, ElementKind::Mosfet, 3, 6), // up to 7 terminals (BSIMSOI d g s e p b t)
        'z' => semi(b, inst, el, span, ElementKind::Mesfet, 3, 3),
        's' => semi(b, inst, el, span, ElementKind::VSwitch, 4, 4),
        'o' => semi(b, inst, el, span, ElementKind::Ltra, 4, 4),
        'u' => semi(b, inst, el, span, ElementKind::Urc, 3, 3),
        'y' => semi(b, inst, el, span, ElementKind::Txl, 4, 4),
        'p' => cpl(b, inst, el, span),
        'w' => cswitch(b, inst, el, span),
        't' => simple(b, inst, el, span, ElementKind::TLine, 4, false),
        'a' => simple(b, inst, el, span, ElementKind::Special, 8, true),
        '@' => fra_device(b, inst, el, span),
        '&' => simple(b, inst, el, span, ElementKind::FraProbe, 4, false),
        _ => b.error(
            DiagCode::UnknownElement,
            format!("Unsupported element `{}`", el.name),
            el.name_span,
        ),
    }
}

/// `x2` / `X3`: a capacitor's parallel count, and the length of the
/// `x<digits>` prefix.
fn parallel_count(w: &str) -> Option<(f64, usize)> {
    let rest = w.strip_prefix(['x', 'X'])?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let n = rest[..digits].parse::<f64>().ok()?;
    Some((n, 1 + digits))
}

fn passive<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, el: &ElementStmt, span: Span) {
    let (kind, vkey, bkey) = match el.letter {
        'r' => (ElementKind::Resistor, "r", ""),
        'c' => (ElementKind::Capacitor, "c", "q"),
        _ => (ElementKind::Inductor, "l", "flux"),
    };
    let (pos, named) = split(&el.args);
    if !need_nodes(b, el, &pos, 2) {
        return;
    }
    let (mut e, disp) = b.new_element(inst, el, kind);
    let Some(ns) = nodes(b, inst, &pos[..2]) else {
        return;
    };
    e.nodes = ns;
    let mut rest = &pos[2..];
    // `R17 0 62A REXP 1.09904`: a model name before the value (PSpice style).
    // A bare non-numeric word is a model name (oracle: `R1 a 0 r` -> Undefined model "r").
    if let Some(a) = rest.first()
        && let ArgKind::Word(w) = &a.kind
        && !tspice_units::is_number(w)
        && !w.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))
    {
        match b.model(inst, w, el.letter, a.span) {
            Some((m, _)) => e.model = Some(m),
            None => {
                b.error(
                    DiagCode::UndefinedModel,
                    format!("Undefined model \"{}\".", fold(w)),
                    a.span,
                );
                return;
            }
        }
        rest = &rest[1..];
    }
    let mut have_value = false;
    let mut xcount: Option<(f64, u32)> = None;
    if let Some(a) = rest.first() {
        match value(b, inst, a, &[]) {
            Some(Val::Num(x)) => {
                e.params.insert(vkey.into(), x);
            }
            Some(Val::Expr(x)) => {
                e.exprs.insert(vkey.into(), x);
            }
            None => return,
        }
        have_value = true;
        for extra in &rest[1..] {
            match &extra.kind {
                ArgKind::Word(w) if FLAGS.contains(&fold(w).as_str()) => e.flags.push(fold(w)),
                // `C1 a b 1u x2`: parallel count, a synonym for m= on capacitors
                // only (oracle: R and L reject it; the later of xN and m= wins).
                // Only decimal digits count: `x2.5`, `x2k` and `x2e1` are
                // "Unknown parameter" at the characters after the digits.
                ArgKind::Word(w) if el.letter == 'c' && parallel_count(w).is_some() => {
                    let (n, len) = parallel_count(w).unwrap_or_default();
                    xcount = Some((n, extra.span.start));
                    if len < w.len() {
                        let mut sp = extra.span;
                        sp.start += len as u32;
                        b.error(DiagCode::Syntax, "Unknown parameter", sp);
                    }
                }
                _ => b.error(DiagCode::Syntax, "Unknown parameter", extra.span),
            }
        }
    }
    if let Some((n, at)) = xcount
        && !named.iter().any(|(k, v)| *k == "m" && v.span.start > at)
    {
        e.params.insert("m".into(), n);
    }
    for (k, v) in named {
        if k == "m" && xcount.is_some_and(|(_, at)| v.span.start < at) {
            continue;
        }
        if k == vkey || (k == "value" && !have_value) {
            match value(b, inst, v, &[]) {
                Some(Val::Num(x)) => {
                    e.params.insert(vkey.into(), x);
                }
                Some(Val::Expr(x)) => {
                    e.exprs.insert(vkey.into(), x);
                }
                None => return,
            }
            have_value = true;
        } else if !bkey.is_empty() && k == bkey {
            // Q=f(x) / Flux=f(x): x is the device voltage / current.
            let ArgKind::Expr(ea) = &v.kind else {
                b.error(
                    DiagCode::BadValue,
                    format!("Expected an expression for {k}="),
                    v.span,
                );
                return;
            };
            let Some(ex) = ea
                .expr
                .as_ref()
                .and_then(|x| b.behavioral(inst, x, v.span, &["x"]))
            else {
                return;
            };
            e.exprs.insert(bkey.into(), ex);
            have_value = true;
        } else {
            apply_named(b, inst, &mut e, k, v);
        }
    }
    let hysteretic = el.letter == 'l'
        && el
            .args
            .iter()
            .any(|a| a.assign().is_some_and(|(k, _)| k == "hc"));
    if !have_value && !hysteretic && e.model.is_none() {
        b.error(
            DiagCode::BadValue,
            format!("{}: missing value", el.name),
            el.name_span,
        );
        return;
    }
    if el.letter == 'r' && e.params.get("r") == Some(&0.0) {
        b.error(
            DiagCode::BadValue,
            format!("{}: Resistance must not be zero.", el.name),
            span,
        );
        return;
    }
    b.push(e, disp, span);
}

fn coupling<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, el: &ElementStmt, span: Span) {
    let (pos, named) = split(&el.args);
    if pos.len() < 3 {
        b.error(
            DiagCode::NodeCount,
            format!(
                "{}: expected at least two inductor names and a coupling coefficient",
                el.name
            ),
            el.name_span,
        );
        return;
    }
    let (mut e, disp) = b.new_element(inst, el, ElementKind::MutualInductance);
    let (names, k) = pos.split_at(pos.len() - 1);
    for n in names {
        match n.word() {
            Some(w) => e.extra.push(inst.flat(w)),
            None => {
                b.error(DiagCode::Syntax, "Expected inductor name here.", n.span);
                return;
            }
        }
    }
    let Ok(kv) = inst.frame.num(k[0]) else { return };
    if !(-1.0..=1.0).contains(&kv) {
        // LTspice accepts it silently and simulates it as +-1 (oracle:
        // `K1 L1 L2 1.5` gives the same waveforms as `K1 L1 L2 1`)
        b.warn(
            DiagCode::BadValue,
            format!(
                "{}: coupling coefficient {kv} is outside [-1, 1]; using {}",
                el.name,
                kv.clamp(-1.0, 1.0)
            ),
            k[0].span,
        );
    }
    e.params.insert("k".into(), kv.clamp(-1.0, 1.0));
    for (key, v) in named {
        apply_named(b, inst, &mut e, key, v);
    }
    b.push(e, disp, span);
}

/// Polynomial in `vars` with SPICE coefficient order:
/// p0 + p1 x1 + .. + pN xN + p(N+1) x1^2 + x1 x2 + ... (OQ-X7).
pub(crate) fn poly_expr(vars: &[Expr], coeffs: &[f64]) -> Expr {
    let n = vars.len();
    let mut terms: Vec<Expr> = Vec::new();
    let mut idx = 0usize;
    // monomials in order of degree, then lexicographic index tuples i<=j<=k...
    let mut degree = 0usize;
    let mut combo: Vec<usize> = Vec::new();
    while idx < coeffs.len() {
        let c = coeffs[idx];
        idx += 1;
        if c != 0.0 {
            let mut t = Expr::Num(c);
            for &i in &combo {
                t = Expr::bin(BinaryOp::Mul, t, vars[i].clone());
            }
            terms.push(t);
        }
        // next combination (non-decreasing indices)
        if n == 0 {
            break;
        }
        if combo.is_empty() || combo.iter().all(|&x| x == n - 1) {
            degree += 1;
            combo = vec![0; degree];
        } else {
            let mut k = combo.len() - 1;
            while combo[k] == n - 1 {
                k -= 1;
            }
            combo[k] += 1;
            let v = combo[k];
            for x in combo.iter_mut().skip(k + 1) {
                *x = v;
            }
        }
    }
    terms
        .into_iter()
        .reduce(|a, t| Expr::bin(BinaryOp::Add, a, t))
        .unwrap_or(Expr::Num(0.0))
}

/// POLY coefficients. A word like `-2.128+00` (found in vendor models) is
/// read as two numbers, `-2.128` and `+00`.
fn poly_coeffs(inst: &Inst, args: &[&Arg]) -> Option<Vec<f64>> {
    let mut out = Vec::new();
    for a in args {
        if let ArgKind::Word(w) = &a.kind
            && !tspice_units::is_number(w)
        {
            let mut parts = Vec::new();
            let mut start = 0;
            let bytes = w.as_bytes();
            for i in 1..bytes.len() {
                if (bytes[i] == b'+' || bytes[i] == b'-') && !matches!(bytes[i - 1], b'e' | b'E') {
                    parts.push(&w[start..i]);
                    start = i;
                }
            }
            parts.push(&w[start..]);
            if parts.len() > 1 && parts.iter().all(|p| tspice_units::is_number(p)) {
                out.extend(parts.iter().map(|p| tspice_units::parse_number(p).unwrap()));
                continue;
            }
        }
        out.push(inst.frame.num(a).ok()?);
    }
    Some(out)
}

/// Table pairs from a group `(x0,y0,x1,y1,...)` or a file.
fn table_pairs<'s>(
    b: &mut Builder<'s>,
    inst: &Inst<'s, '_>,
    v: &Arg,
    span: Span,
) -> Option<Vec<f64>> {
    let mut out = Vec::new();
    match &v.kind {
        ArgKind::Group(items) => {
            for it in items {
                match &it.kind {
                    ArgKind::Group(inner) => {
                        for x in inner {
                            out.push(inst.frame.num(x).ok()?);
                        }
                    }
                    _ => out.push(inst.frame.num(it).ok()?),
                }
            }
        }
        _ => {
            let name = inst.frame.text(v).ok()?;
            let path = b.resolve_data_file(&name, span)?;
            let text = std::fs::read(&path)
                .ok()
                .map(|bytes| crate::source::decode(&bytes).0)?;
            match tspice_units::parse_number_list(&text.replace(['(', ')'], " ")) {
                Ok(v) => out = v,
                Err(e) => {
                    b.error(DiagCode::BadValue, format!("{}: {e}", path.display()), span);
                    return None;
                }
            }
        }
    }
    if out.len() < 2 || out.len() % 2 != 0 {
        b.error(
            DiagCode::BadValue,
            "table= needs an even number of values (x,y pairs)",
            v.span,
        );
        return None;
    }
    Some(out)
}

/// Normalize PSpice-style controlled-source spellings found in vendor
/// libraries: `VALUE {expr}` (no `=`), control nodes as a group `(a,b)`,
/// and `table(x0,y0,...)` after the control nodes.
fn normalize_controlled(args: &[Arg]) -> Vec<Arg> {
    let mut out: Vec<Arg> = Vec::with_capacity(args.len());
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if out.len() >= 2
            && a.word_folded().as_deref() == Some("value")
            && let Some(next) = args.get(i + 1)
            && matches!(next.kind, ArgKind::Expr(_))
        {
            out.push(Arg {
                kind: ArgKind::Assign {
                    key: "value".into(),
                    value: Box::new(next.clone()),
                },
                span: a.span.to(next.span),
            });
            i += 2;
            continue;
        }
        match &a.kind {
            ArgKind::Group(g) if out.len() == 2 && g.len() == 2 => out.extend(g.iter().cloned()),
            ArgKind::Call { name, args: inner }
                if (name == "table" || name == "tbl") && out.len() >= 4 =>
            {
                out.push(Arg {
                    kind: ArgKind::Assign {
                        key: "table".into(),
                        value: Box::new(Arg {
                            kind: ArgKind::Group(inner.clone()),
                            span: a.span,
                        }),
                    },
                    span: a.span,
                });
            }
            _ => out.push(a.clone()),
        }
        i += 1;
    }
    out
}

fn vc_source<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, el: &ElementStmt, span: Span) {
    let kind = if el.letter == 'e' {
        ElementKind::Vcvs
    } else {
        ElementKind::Vccs
    };
    let norm = normalize_controlled(&el.args);
    let (pos, named) = split(&norm);
    if !need_nodes(b, el, &pos, 2) {
        return;
    }
    let (mut e, disp) = b.new_element(inst, el, kind);
    let Some(out) = nodes(b, inst, &pos[..2]) else {
        return;
    };
    e.nodes = out;
    let named_has = |k: &str| named.iter().any(|(n, _)| *n == k);
    // POLY(N) form
    if let Some(ArgKind::Call { name, args }) = pos.get(2).map(|a| &a.kind)
        && name == "poly"
    {
        let Some(n) = args.first().and_then(|a| inst.frame.num(a).ok()) else {
            return;
        };
        let n = n as usize;
        let mut vars = Vec::new();
        let mut i = 3;
        while vars.len() < n {
            match pos.get(i).map(|a| &a.kind) {
                Some(ArgKind::Group(g)) if g.len() == 2 => {
                    let (Ok(a), Ok(c)) = (inst.frame.text(&g[0]), inst.frame.text(&g[1])) else {
                        return;
                    };
                    vars.push(Expr::Voltage(
                        b.flat_node(inst, &a),
                        Some(b.flat_node(inst, &c)),
                    ));
                    i += 1;
                }
                Some(ArgKind::Word(_)) if pos.get(i + 1).is_some() => {
                    let (Ok(a), Ok(c)) = (inst.frame.text(pos[i]), inst.frame.text(pos[i + 1]))
                    else {
                        return;
                    };
                    vars.push(Expr::Voltage(
                        b.flat_node(inst, &a),
                        Some(b.flat_node(inst, &c)),
                    ));
                    i += 2;
                }
                _ => {
                    b.error(
                        DiagCode::Syntax,
                        format!("{}: expected {n} controlling node pairs", el.name),
                        el.name_span,
                    );
                    return;
                }
            }
        }
        for v in &vars {
            if let Expr::Voltage(a, Some(c)) = v {
                b.node_id(a);
                b.node_id(c);
            }
        }
        let Some(coeffs) = poly_coeffs(inst, &pos[i..]) else {
            return;
        };
        e.exprs.insert("value".into(), poly_expr(&vars, &coeffs));
    } else if pos.get(2).and_then(|a| a.word_folded()).as_deref() == Some("table")
        && matches!(pos.get(3).map(|a| &a.kind), Some(ArgKind::Expr(_)))
    {
        let ArgKind::Expr(ea) = &pos[3].kind else {
            unreachable!()
        };
        let Some(x) = ea
            .expr
            .as_ref()
            .and_then(|x| b.behavioral(inst, x, pos[3].span, &[]))
        else {
            return;
        };
        let mut args = vec![x];
        fn flat<'a>(a: &'a Arg, out: &mut Vec<&'a Arg>) {
            match &a.kind {
                ArgKind::Group(items) => items.iter().for_each(|i| flat(i, out)),
                _ => out.push(a),
            }
        }
        let mut items = Vec::new();
        for g in &pos[4..] {
            flat(g, &mut items);
        }
        for it in items {
            let Ok(v) = inst.frame.num(it) else { return };
            args.push(Expr::Num(v));
        }
        e.exprs
            .insert("value".into(), Expr::Call("table".into(), args));
    } else if named_has("value") {
        let (_, v) = named.iter().find(|(k, _)| *k == "value").unwrap();
        let ex = match &v.kind {
            ArgKind::Expr(ea) => ea
                .expr
                .as_ref()
                .and_then(|x| b.behavioral(inst, x, v.span, &[])),
            _ => inst.frame.num(v).ok().map(Expr::Num),
        };
        let Some(ex) = ex else { return };
        e.exprs.insert("value".into(), ex);
        if pos.len() > 2 {
            b.error(
                DiagCode::NodeCount,
                format!("{}: Expected 2 node names here.", el.name),
                pos[2].span,
            );
            return;
        }
    } else {
        if !need_nodes(b, el, &pos, 4) {
            return;
        }
        let Some(ctl) = nodes(b, inst, &pos[2..4]) else {
            return;
        };
        e.nodes.extend(ctl);
        if let Some((_, v)) = named.iter().find(|(k, _)| *k == "table" || *k == "tbl") {
            let Some(pairs) = table_pairs(b, inst, v, span) else {
                return;
            };
            let (a, c) = (
                b.c.nodes[e.nodes[2] as usize].clone(),
                b.c.nodes[e.nodes[3] as usize].clone(),
            );
            let mut args = vec![Expr::Voltage(a, Some(c))];
            args.extend(pairs.into_iter().map(Expr::Num));
            e.exprs
                .insert("value".into(), Expr::Call("table".into(), args));
            e.nodes.truncate(2);
        } else if let Some((_, v)) = named.iter().find(|(k, _)| *k == "laplace") {
            let ArgKind::Expr(ea) = &v.kind else {
                b.error(DiagCode::BadValue, "Expected a Laplace expression", v.span);
                return;
            };
            let Some(ex) = ea
                .expr
                .as_ref()
                .and_then(|x| b.behavioral(inst, x, v.span, &["s"]))
            else {
                return;
            };
            e.exprs.insert("laplace".into(), ex);
        } else {
            match pos.get(4) {
                Some(a) => match value(b, inst, a, &[]) {
                    Some(Val::Num(x)) => {
                        e.params.insert("gain".into(), x);
                    }
                    Some(Val::Expr(x)) => {
                        e.exprs.insert("gain".into(), x);
                    }
                    None => return,
                },
                None => {
                    b.error(
                        DiagCode::BadValue,
                        format!("{}: missing gain", el.name),
                        el.name_span,
                    );
                    return;
                }
            }
        }
    }
    for (k, v) in named {
        if !matches!(k, "value" | "table" | "tbl" | "laplace") {
            apply_named(b, inst, &mut e, k, v);
        }
    }
    b.push(e, disp, span);
}

fn cc_source<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, el: &ElementStmt, span: Span) {
    let kind = if el.letter == 'f' {
        ElementKind::Cccs
    } else {
        ElementKind::Ccvs
    };
    let norm = normalize_controlled(&el.args);
    let (pos, named) = split(&norm);
    if !need_nodes(b, el, &pos, 2) {
        return;
    }
    let (mut e, disp) = b.new_element(inst, el, kind);
    let Some(out) = nodes(b, inst, &pos[..2]) else {
        return;
    };
    e.nodes = out;
    if let Some(ArgKind::Call { name, args }) = pos.get(2).map(|a| &a.kind)
        && name == "poly"
    {
        let Some(n) = args.first().and_then(|a| inst.frame.num(a).ok()) else {
            return;
        };
        let n = n as usize;
        if pos.len() < 3 + n {
            b.error(
                DiagCode::Syntax,
                format!("{}: expected {n} controlling sources", el.name),
                el.name_span,
            );
            return;
        }
        let vars: Vec<Expr> = pos[3..3 + n]
            .iter()
            .map(|a| Expr::Current("i".into(), inst.flat(a.word().unwrap_or(""))))
            .collect();
        let coeffs: Result<Vec<f64>, ()> = pos[3 + n..].iter().map(|a| inst.frame.num(a)).collect();
        let Ok(coeffs) = coeffs else { return };
        e.exprs.insert("value".into(), poly_expr(&vars, &coeffs));
    } else if let Some((_, v)) = named.iter().find(|(k, _)| *k == "value") {
        let ex = match &v.kind {
            ArgKind::Expr(ea) => ea
                .expr
                .as_ref()
                .and_then(|x| b.behavioral(inst, x, v.span, &[])),
            _ => inst.frame.num(v).ok().map(Expr::Num),
        };
        let Some(ex) = ex else { return };
        e.exprs.insert("value".into(), ex);
    } else {
        let (Some(ctl), Some(g)) = (pos.get(2), pos.get(3)) else {
            b.error(
                DiagCode::Syntax,
                format!("{}: expected <Vnam> <gain>", el.name),
                el.name_span,
            );
            return;
        };
        let Some(w) = ctl.word() else {
            b.error(
                DiagCode::Syntax,
                "Expected a voltage source name here.",
                ctl.span,
            );
            return;
        };
        e.control = Some(inst.flat(w));
        match value(b, inst, g, &[]) {
            Some(Val::Num(x)) => {
                e.params.insert("gain".into(), x);
            }
            Some(Val::Expr(x)) => {
                e.exprs.insert("gain".into(), x);
            }
            None => return,
        }
    }
    for (k, v) in named {
        if k != "value" {
            apply_named(b, inst, &mut e, k, v);
        }
    }
    b.push(e, disp, span);
}

fn behavioral_source<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, el: &ElementStmt, span: Span) {
    let (pos, named) = split(&el.args);
    if !need_nodes(b, el, &pos, 2) {
        return;
    }
    let (mut e, disp) = b.new_element(inst, el, ElementKind::Behavioral);
    let Some(ns) = nodes(b, inst, &pos[..2]) else {
        return;
    };
    e.nodes = ns;
    let mut main = None;
    for (k, v) in named {
        match k {
            "v" | "i" | "r" | "p" | "laplace" => {
                let dynamic: &[&str] = if k == "laplace" { &["s"] } else { &[] };
                let ex = match &v.kind {
                    ArgKind::Expr(ea) => ea
                        .expr
                        .as_ref()
                        .and_then(|x| b.behavioral(inst, x, v.span, dynamic)),
                    _ => inst.frame.num(v).ok().map(Expr::Num),
                };
                let Some(ex) = ex else { return };
                if k != "laplace" {
                    if main.is_some() {
                        b.error(
                            DiagCode::Syntax,
                            "Only one of V=, I=, R=, P= is allowed",
                            v.span,
                        );
                        return;
                    }
                    main = Some(k);
                }
                e.exprs.insert(k.to_string(), ex);
            }
            _ => apply_named(b, inst, &mut e, k, v),
        }
    }
    if main.is_none() {
        b.error(
            DiagCode::Syntax,
            format!("{}: a B-source needs V=, I=, R= or P=", el.name),
            el.name_span,
        );
        return;
    }
    if main == Some("v") && e.params.contains_key("rpar") {
        // oracle (analysis/noise_behavioral probe)
        b.error(
            DiagCode::BadValue,
            "Parallel resistance is only allowed for behavioral current sources, not voltage sources.",
            span,
        );
        return;
    }
    for extra in &pos[2..] {
        match extra.word_folded() {
            Some(w) if !tspice_units::is_number(&w) => e.flags.push(w),
            _ => b.error(DiagCode::Syntax, "Unknown parameter", extra.span),
        }
    }
    b.push(e, disp, span);
}

/// Semiconductor-like devices: nodes, model, [area], flags, params.
/// The first token (after the minimum node count) that names a defined
/// model is the model (oracle OQ-X10).
fn semi<'s>(
    b: &mut Builder<'s>,
    inst: &Inst<'s, '_>,
    el: &ElementStmt,
    span: Span,
    kind: ElementKind,
    min: usize,
    max: usize,
) {
    let (pos, named) = split(&el.args);
    let mut midx = None;
    for k in min..=max.min(pos.len().saturating_sub(1)) {
        let is_model = match &pos[k].kind {
            ArgKind::Word(w) => b.has_model(inst, w, el.letter),
            ArgKind::Expr(_) | ArgKind::Str(_) => true,
            _ => false,
        };
        // `M2 d g 0 NM NM`: a 4-terminal MOS model at position 3 is a node.
        if is_model
            && el.letter == 'm'
            && k == 3
            && pos.len() > 4
            && let Some(w) = pos[k].word()
            && b.model(inst, w, 'm', pos[k].span)
                .is_some_and(|(_, kind)| kind != "vdmos")
        {
            continue;
        }
        if is_model {
            midx = Some(k);
            break;
        }
    }
    let Some(k) = midx else {
        if pos.len() > min
            && let Some(w) = pos[min].word()
        {
            b.error(
                DiagCode::UndefinedModel,
                format!("Undefined model \"{}\".", fold(w)),
                pos[min].span,
            );
        } else {
            b.error(
                DiagCode::NodeCount,
                format!("{}: Node or model name expected.", el.name),
                el.name_span,
            );
        }
        return;
    };
    let (mut e, disp) = b.new_element(inst, el, kind);
    let Some(ns) = nodes(b, inst, &pos[..k]) else {
        return;
    };
    e.nodes = ns;
    for (key, v) in &named {
        apply_named(b, inst, &mut e, key, v);
    }
    let Ok(mname) = inst.frame.text(pos[k]) else {
        return;
    };
    let mut resolved = b.model(inst, &mname, el.letter, pos[k].span);
    if resolved.is_none() && el.letter == 'm' {
        resolved = binned_model(b, inst, &fold(&mname), &e, pos[k].span);
        if resolved.is_none() {
            return;
        }
    }
    let Some((mflat, mkind)) = resolved else {
        b.error(
            DiagCode::UndefinedModel,
            format!("Undefined model \"{}\".", fold(&mname)),
            pos[k].span,
        );
        return;
    };
    if el.letter == 'm' {
        let vd = mkind == "vdmos";
        if vd && e.nodes.len() == 4 {
            if e.nodes[3] != e.nodes[2] {
                b.error(
                    DiagCode::NodeCount,
                    "The Vertical DMOS FET requires the source and bulk to be the same node.",
                    span,
                );
                return;
            }
            e.nodes.truncate(3);
        } else if !vd && e.nodes.len() == 3 {
            b.error(
                DiagCode::NodeCount,
                format!("{}: Node or model name expected.", el.name),
                pos[k].span,
            );
            return;
        }
    }
    e.model = Some(mflat);
    let mut area_done = false;
    for a in &pos[k + 1..] {
        match &a.kind {
            ArgKind::Word(w) if FLAGS.contains(&fold(w).as_str()) => e.flags.push(fold(w)),
            _ if !area_done && (is_number_word(a) || matches!(a.kind, ArgKind::Expr(_))) => {
                if let Ok(x) = inst.frame.num(a) {
                    e.params.insert("area".into(), x);
                }
                area_done = true;
            }
            _ => b.error(DiagCode::Syntax, "Unknown parameter", a.span),
        }
    }
    b.push(e, disp, span);
}

/// `P name in1 .. inN ref_in out1 .. outN ref_out model [length=..]`:
/// KSPICE coupled lossy lines.
fn cpl<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, el: &ElementStmt, span: Span) {
    let (pos, named) = split(&el.args);
    if pos.len() < 5 || pos.len() % 2 == 0 {
        b.error(
            DiagCode::NodeCount,
            format!("{}: Even number of nodes expected.", el.name),
            el.name_span,
        );
        return;
    }
    let k = pos.len() - 1;
    let (mut e, disp) = b.new_element(inst, el, ElementKind::Cpl);
    let Some(ns) = nodes(b, inst, &pos[..k]) else {
        return;
    };
    e.nodes = ns;
    for (key, v) in &named {
        apply_named(b, inst, &mut e, key, v);
    }
    let Ok(mname) = inst.frame.text(pos[k]) else {
        return;
    };
    let Some((mflat, _)) = b.model(inst, &mname, 'p', pos[k].span) else {
        b.error(
            DiagCode::UndefinedModel,
            format!("Missing model name in CPL statement \"{}\".", fold(&mname)),
            pos[k].span,
        );
        return;
    };
    e.model = Some(mflat);
    b.push(e, disp, span);
}

/// `.machine` block: states, rules and outputs (dot-commands.md 6.2).
pub(crate) fn machine<'s>(
    b: &mut Builder<'s>,
    inst: &Inst<'s, '_>,
    k: usize,
    body: &[String],
    span: Span,
) {
    let mut states: Vec<(String, f64)> = Vec::new();
    let mut rules: Vec<(String, String, String)> = Vec::new();
    let mut outputs: Vec<(String, String, String)> = Vec::new();
    for line in body {
        let t = line.trim();
        let low = t.to_ascii_lowercase();
        let mut words = t.split_whitespace();
        let kw = words.next().unwrap_or("").to_ascii_lowercase();
        match kw.as_str() {
            ".state" => {
                let name = fold(words.next().unwrap_or(""));
                let v = words
                    .next()
                    .and_then(|w| tspice_units::parse_number(w).ok())
                    .unwrap_or(0.0);
                states.push((name, v));
            }
            ".rule" => {
                let from = fold(words.next().unwrap_or(""));
                let to = fold(words.next().unwrap_or(""));
                let cond: Vec<&str> = words.collect();
                rules.push((from, to, cond.join(" ")));
            }
            ".output" => {
                let (Some(open), Some(close)) = (low.find('('), low.find(')')) else {
                    b.error(DiagCode::Syntax, "Expected (node) after .output", span);
                    return;
                };
                let inner = &t[open + 1..close];
                let mut ns = inner
                    .split(|c: char| c == ',' || c.is_whitespace())
                    .filter(|w| !w.is_empty());
                let pos = ns.next().unwrap_or("0").to_string();
                let neg = ns.next().unwrap_or("0").to_string();
                outputs.push((pos, neg, t[close + 1..].trim().to_string()));
            }
            "" => {}
            _ if kw.starts_with('*') => {}
            _ => b.warn(
                DiagCode::Ignored,
                format!("Unknown statement in .machine: `{t}`"),
                span,
            ),
        }
    }
    let state_of = |n: &str| states.iter().position(|(s, _)| s == n);
    let compile = |b: &mut Builder<'s>, src: &str| -> Option<Expr> {
        let e = match tspice_expr::parse(src, tspice_expr::Profile::BEHAVIORAL) {
            Ok(e) => e,
            Err(err) => {
                b.error(DiagCode::Syntax, format!(".machine: {err}"), span);
                return None;
            }
        };
        let e = e.substitute(&mut |name: &str| {
            states
                .iter()
                .find(|(s, _)| s == name)
                .map(|(_, v)| Expr::Num(*v))
        });
        b.behavioral(inst, &e, span, &["state"])
    };
    let leaf = format!("§machine{k}");
    let name = inst.flat(&leaf);
    let mut el = Element {
        name,
        kind: ElementKind::Machine,
        nodes: Vec::new(),
        model: None,
        params: Default::default(),
        exprs: Default::default(),
        flags: Vec::new(),
        source: None,
        ac: None,
        control: None,
        extra: Vec::new(),
    };
    el.params.insert("nstates".into(), states.len() as f64);
    for (i, (_, v)) in states.iter().enumerate() {
        el.params.insert(format!("s{i}"), *v);
    }
    for (i, (from, to, cond)) in rules.iter().enumerate() {
        let f = if from == "*" {
            Some(-1)
        } else {
            state_of(from).map(|x| x as i64)
        };
        let (Some(f), Some(t)) = (f, state_of(to)) else {
            b.error(
                DiagCode::Syntax,
                format!(".machine: unknown state in `.rule {from} {to}`"),
                span,
            );
            return;
        };
        let Some(c) = compile(b, cond) else { return };
        el.exprs.insert(format!("c{i}"), c);
        el.extra.push(format!("rule {f} {t}"));
    }
    for (j, (pos, neg, expr)) in outputs.iter().enumerate() {
        let p = b.flat_node(inst, pos);
        let n = b.flat_node(inst, neg);
        let (p, n) = (b.node_id(&p), b.node_id(&n));
        el.nodes.push(p);
        el.nodes.push(n);
        let Some(o) = compile(b, expr) else { return };
        el.exprs.insert(format!("o{j}"), o);
    }
    let display = if inst.path.is_empty() {
        leaf
    } else {
        format!("{}:{leaf}", inst.path)
    };
    b.push(el, display, span);
}

/// MOSFET model binning: `name.1`, `name.2`, ... selected by L/W.
fn binned_model<'s>(
    b: &mut Builder<'s>,
    inst: &Inst<'s, '_>,
    base: &str,
    e: &Element,
    span: Span,
) -> Option<(String, String)> {
    let l = e.params.get("l").copied().unwrap_or(100e-6);
    let w = e.params.get("w").copied().unwrap_or(100e-6);
    let cands: Vec<String> = b
        .binned(inst, base)
        .filter_map(|(m, _, _)| super::build::model_name(m, inst.frame))
        .collect();
    if cands.is_empty() {
        b.error(
            DiagCode::UndefinedModel,
            format!("Undefined model \"{base}\"."),
            span,
        );
        return None;
    }
    for c in &cands {
        let (flat, _) = b.model(inst, c, 'm', span)?;
        let m = &b.c.models[&flat];
        let get = |k: &str, d: f64| m.params.get(k).copied().unwrap_or(d);
        let (lmin, lmax, wmin, wmax) = (
            get("lmin", 0.0),
            get("lmax", f64::INFINITY),
            get("wmin", 0.0),
            get("wmax", f64::INFINITY),
        );
        let lmax = if lmax == 0.0 { f64::INFINITY } else { lmax };
        let wmax = if wmax == 0.0 { f64::INFINITY } else { wmax };
        if l >= lmin && l <= lmax && w >= wmin && w <= wmax {
            return Some((flat, m.kind.clone()));
        }
    }
    b.error(
        DiagCode::UndefinedModel,
        format!("Node or model name expected. Note: Models {} are defined, but length ({l}) and/or width ({w}) don't match.", cands.iter().map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(" and ")),
        span,
    );
    None
}

fn cswitch<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, el: &ElementStmt, span: Span) {
    let (pos, named) = split(&el.args);
    if pos.len() < 4 {
        b.error(
            DiagCode::NodeCount,
            format!("{}: expected n1 n2 Vnam model", el.name),
            el.name_span,
        );
        return;
    }
    let (mut e, disp) = b.new_element(inst, el, ElementKind::ISwitch);
    let Some(ns) = nodes(b, inst, &pos[..2]) else {
        return;
    };
    e.nodes = ns;
    let Some(v) = pos[2].word() else {
        b.error(
            DiagCode::Syntax,
            "Expected a voltage source name here.",
            pos[2].span,
        );
        return;
    };
    e.control = Some(inst.flat(v));
    let Ok(mname) = inst.frame.text(pos[3]) else {
        return;
    };
    let Some((m, _)) = b.model(inst, &mname, 'w', pos[3].span) else {
        b.error(
            DiagCode::UndefinedModel,
            format!("Undefined model \"{}\".", fold(&mname)),
            pos[3].span,
        );
        return;
    };
    e.model = Some(m);
    for a in &pos[4..] {
        match a.word_folded() {
            Some(w) if FLAGS.contains(&w.as_str()) => e.flags.push(w),
            _ => b.error(DiagCode::Syntax, "Unknown parameter", a.span),
        }
    }
    for (k, v) in named {
        apply_named(b, inst, &mut e, k, v);
    }
    b.push(e, disp, span);
}

/// Fixed node count, then named params (A-devices: then a device-type word).
/// `@xxx in out [zm] fstart=.. fend=.. [flist=f1 f2 ..] [nmax=n | nmax=f n f n ..]
/// [pp=f v f v ..] [refnode=<node>] [intnode=<node>] ...`. Lists continue
/// with the bare numbers after `key=`; they are stored as `key.0`, `key.1`,
/// ...; `refnode`/`intnode` become nodes 3 and 4 (flags `refnode`,
/// `intnode`, and `intnode=<name>` in `extra` for the result name).
fn fra_device<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, el: &ElementStmt, span: Span) {
    let args = &el.args;
    let pos: Vec<&Arg> = args.iter().take_while(|a| !a.is_assign()).collect();
    if !need_nodes(b, el, &pos, 2) {
        return;
    }
    let (mut e, disp) = b.new_element(inst, el, ElementKind::Fra);
    let Some(ns) = nodes(b, inst, &pos[..2]) else {
        return;
    };
    e.nodes = ns;
    let mut refnode = None;
    let mut intnode = None;
    let mut last_list: Option<(String, usize)> = None;
    for a in &args[2..] {
        match &a.kind {
            ArgKind::Assign { key, value } => {
                last_list = None;
                match key.as_str() {
                    "refnode" | "intnode" => {
                        // assignment values parse as expressions; the
                        // node name is their text
                        let w = crate::parser::arg_text(value);
                        if w.is_empty() {
                            b.error(DiagCode::Syntax, "Expected a node name", value.span);
                            return;
                        }
                        let node_arg = Arg {
                            kind: ArgKind::Word(w.clone()),
                            span: value.span,
                        };
                        let Some(n) = nodes(b, inst, &[&node_arg]) else {
                            return;
                        };
                        if key == "refnode" {
                            refnode = Some(n[0]);
                        } else {
                            intnode = Some(n[0]);
                            e.extra.push(format!("intnode={}", fold(&w)));
                        }
                    }
                    "flist" | "nmax" | "pp" => {
                        let Ok(x) = inst.frame.num(value) else { return };
                        e.params.insert(format!("{key}.0"), x);
                        last_list = Some((key.clone(), 1));
                    }
                    _ => apply_named(b, inst, &mut e, key, value),
                }
            }
            ArgKind::Word(w) if tspice_units::is_number(w) || last_list.is_some() => {
                let Some((key, n)) = last_list.as_mut() else {
                    b.error(DiagCode::Syntax, "Unexpected value", a.span);
                    return;
                };
                let Ok(x) = inst.frame.num(a) else { return };
                e.params.insert(format!("{key}.{n}"), x);
                *n += 1;
            }
            ArgKind::Word(w) => {
                last_list = None;
                e.flags.push(fold(w));
            }
            _ => {
                b.error(DiagCode::Syntax, "Unexpected value", a.span);
                return;
            }
        }
    }
    // a single list value is a plain parameter
    for key in ["flist", "nmax", "pp"] {
        if e.params.contains_key(&format!("{key}.0")) && !e.params.contains_key(&format!("{key}.1"))
        {
            let v = e.params.remove(&format!("{key}.0")).unwrap_or_default();
            if key == "flist" {
                e.params.insert("flist.0".into(), v);
            } else {
                e.params.insert(key.into(), v);
            }
        }
    }
    e.nodes.push(refnode.unwrap_or(0));
    if refnode.is_some() {
        e.flags.push("refnode".into());
    }
    if let Some(n) = intnode {
        e.nodes.push(n);
        e.flags.push("intnode".into());
    }
    b.push(e, disp, span);
}

fn simple<'s>(
    b: &mut Builder<'s>,
    inst: &Inst<'s, '_>,
    el: &ElementStmt,
    span: Span,
    kind: ElementKind,
    n: usize,
    typed: bool,
) {
    let (pos, named) = split(&el.args);
    if !need_nodes(b, el, &pos, n) {
        return;
    }
    let (mut e, disp) = b.new_element(inst, el, kind);
    let Some(ns) = nodes(b, inst, &pos[..n]) else {
        return;
    };
    e.nodes = ns;
    let mut rest = &pos[n..];
    if typed {
        match rest.first().and_then(|a| a.word_folded()) {
            Some(t) => {
                e.model = Some(t);
                rest = &rest[1..];
            }
            None => {
                b.error(
                    DiagCode::Syntax,
                    format!("{}: missing device type", el.name),
                    el.name_span,
                );
                return;
            }
        }
    }
    for a in rest {
        match a.word_folded() {
            Some(w) => e.flags.push(w),
            None => e.extra.push(b.sources.snippet(a.span).to_string()),
        }
    }
    for (k, v) in named {
        if kind == ElementKind::Special && k.eq_ignore_ascii_case("eaclk") {
            // OTA steady-state clock: a gate's reference designator
            e.extra
                .push(format!("eaclk={}", fold(&crate::parser::arg_text(v))));
            continue;
        }
        apply_named(b, inst, &mut e, k, v);
    }
    b.push(e, disp, span);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poly_order() {
        let x = Expr::Ident("x".into());
        let y = Expr::Ident("y".into());
        // p0 + p1 x + p2 y + p3 x^2 + p4 x y + p5 y^2 (oracle: 964321 for x=10,y=100)
        let e = poly_expr(&[x, y], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let env = tspice_expr::MapEnv::new().with("x", 10.0).with("y", 100.0);
        let v = tspice_expr::eval(&e, tspice_expr::Profile::BEHAVIORAL, &env).unwrap();
        assert_eq!(v, 1.0 + 20.0 + 300.0 + 400.0 + 5000.0 + 60000.0);
        // one variable: c0 + c1 x + c2 x^2 + c3 x^3
        let e = poly_expr(&[Expr::Ident("x".into())], &[1.0, 1.0, 1.0, 1.0]);
        assert_eq!(
            tspice_expr::eval(&e, tspice_expr::Profile::BEHAVIORAL, &env).unwrap(),
            1111.0
        );
    }
}
