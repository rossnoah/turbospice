//! Run preparation that sits between the netlist text and the simulator:
//! LTspice's lenient `.step` sign correction, default `.options` from the
//! app's settings, `.save` defaults, choosing one of several analyses, and
//! the expanded (flattened) listing.
//!
//! Everything here works on text the user wrote or on the elaborated
//! [`FlatCircuit`]; nothing changes the netlist file on disk.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use tspice_netlist::circuit::{Analysis, ElementKind, FlatCircuit};
use tspice_wave::meas::parse::join_continuations;

use crate::diag::Diagnostic;

/// Which vectors to keep when the netlist has no `.save` (LTspice's "Save
/// Defaults" settings page).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct SaveDefaults {
    /// Currents of top-level devices (`I(R1)`, `Ic(Q1)`, ...).
    pub device_currents: bool,
    /// Voltages of nodes inside subcircuits (`V(x1:n001)`).
    pub subckt_voltages: bool,
    /// Currents of devices inside subcircuits (`I(x1:R2)`).
    pub subckt_currents: bool,
}

impl Default for SaveDefaults {
    /// What the simulator keeps when nothing is configured.
    fn default() -> Self {
        SaveDefaults {
            device_currents: true,
            subckt_voltages: false,
            subckt_currents: false,
        }
    }
}

// ---------------------------------------------------------------- numbers

/// Parse a plain LTspice number (`1k`, `2.2u`, `3k3`, `1meg`, `-5`); `None`
/// for expressions and anything else.
fn spice_number(t: &str) -> Option<f64> {
    if t.starts_with('{') || t.starts_with('\'') {
        return None;
    }
    tspice_units::parse_number(t).ok()
}

// ---------------------------------------------------------------- .step sign

/// One `.step` whose increment pointed away from its stop value.
#[derive(Debug, Clone, PartialEq)]
pub struct StepFix {
    /// 1-based line in the text.
    pub line: usize,
    /// 1-based column range of the increment token.
    pub col: usize,
    pub end_col: usize,
}

/// LTspice negates a linear `.step` increment whose sign points away from the
/// stop value (`.step param r 3k 1k 1k` runs 3k, 2k, 1k) and warns
/// "Corrected wrong sign of increment." (oracle: re/docs/spec/answers.md).
/// Returns the corrected text (same line structure) and the fixes made.
pub fn fix_step_signs(text: &str) -> (String, Vec<StepFix>) {
    let mut fixes = Vec::new();
    let mut out = String::with_capacity(text.len());
    for (i, raw) in text.split_inclusive('\n').enumerate() {
        let (line, nl) = match raw.strip_suffix('\n') {
            Some(l) => (l, "\n"),
            None => (raw, ""),
        };
        match fix_step_line(line) {
            Some((fixed, col, end_col)) => {
                out += &fixed;
                fixes.push(StepFix {
                    line: i + 1,
                    col,
                    end_col,
                });
            }
            None => out += line,
        }
        out += nl;
    }
    (out, fixes)
}

/// Tokens of a line with their byte offsets, stopping at a `;` comment.
fn tokens(line: &str) -> Vec<(usize, &str)> {
    let mut v = Vec::new();
    let mut start = None;
    for (i, c) in line.char_indices() {
        if c == ';' && start.is_none() {
            break;
        }
        if c.is_whitespace() || c == ',' {
            if let Some(s) = start.take() {
                v.push((s, &line[s..i]));
            }
            if c == ';' {
                break;
            }
        } else if start.is_none() {
            start = Some(i);
        }
    }
    if let Some(s) = start {
        v.push((s, &line[s..]));
    }
    v
}

fn fix_step_line(line: &str) -> Option<(String, usize, usize)> {
    let toks = tokens(line);
    let first = toks.first()?.1;
    if !first.eq_ignore_ascii_case(".step") {
        return None;
    }
    let lower: Vec<String> = toks.iter().map(|(_, t)| t.to_ascii_lowercase()).collect();
    if lower.iter().any(|t| t == "list") {
        return None;
    }
    // Only linear sweeps have a signed increment.
    let mut i = 1;
    if let Some(t) = lower.get(i) {
        if t == "oct" || t == "dec" {
            return None;
        }
        if t == "lin" {
            i += 1;
        }
    }
    // The last three tokens are start, stop, increment.
    if toks.len() < i + 4 {
        return None;
    }
    let n = toks.len();
    let start = spice_number(toks[n - 3].1)?;
    let stop = spice_number(toks[n - 2].1)?;
    let (off, inc_tok) = toks[n - 1];
    let inc = spice_number(inc_tok)?;
    if inc == 0.0 || stop == start || (stop - start).signum() == inc.signum() {
        return None;
    }
    let fixed_tok = match inc_tok.strip_prefix('-') {
        Some(rest) => rest.to_string(),
        None => format!("-{}", inc_tok.strip_prefix('+').unwrap_or(inc_tok)),
    };
    let mut s = String::with_capacity(line.len() + 1);
    s += &line[..off];
    s += &fixed_tok;
    s += &line[off + inc_tok.len()..];
    let col = line[..off].chars().count() + 1;
    Some((s, col, col + inc_tok.chars().count()))
}

/// The warning for a corrected `.step` increment.
pub fn step_fix_diagnostic(f: &StepFix, file: &str, source: &str) -> Diagnostic {
    let mut d = Diagnostic::warning("step-sign", "Corrected wrong sign of increment.");
    d.file = Some(file.to_string());
    d.line = Some(f.line);
    d.col = Some(f.col);
    d.end_line = Some(f.line);
    d.end_col = Some(f.end_col);
    d.source = source.lines().nth(f.line - 1).map(str::to_string);
    d
}

// ---------------------------------------------------------------- default options

/// Option names set on the netlist's own `.options` lines (lower case).
pub fn netlist_option_names(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for l in join_continuations(text) {
        let t = l.trim();
        let low = t.to_ascii_lowercase();
        if !(low.starts_with(".option") || low.starts_with(".opt ")) {
            continue;
        }
        let body = t.split_once(char::is_whitespace).map_or("", |x| x.1);
        names.extend(option_names(body));
    }
    names
}

/// `name=value`, `name = value` and bare flags on an `.options` line.
fn option_names(body: &str) -> Vec<String> {
    let body = body.split(';').next().unwrap_or("");
    let mut norm = String::new();
    let mut prev_space = false;
    for c in body.chars() {
        if c == '=' {
            while norm.ends_with(' ') {
                norm.pop();
            }
            norm.push('=');
            prev_space = true;
            continue;
        }
        if c.is_whitespace() {
            if !prev_space {
                norm.push(' ');
            }
            continue;
        }
        prev_space = false;
        norm.push(c);
    }
    norm.split_whitespace()
        .filter_map(|tok| {
            let name = tok.split('=').next()?.to_ascii_lowercase();
            (!name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
                .then_some(name)
        })
        .collect()
}

/// Apply default directive lines (from the app's settings) to netlist text.
///
/// `.options` assignments are kept only for names the netlist doesn't set
/// itself (the netlist always wins); a `.save` default is dropped when the
/// netlist has a `.save`. The lines go just before `.end` (or at the end), so
/// the line numbers of everything the user wrote are unchanged.
pub fn apply_default_lines(text: &str, defaults: &[String]) -> String {
    if defaults.iter().all(|l| l.trim().is_empty()) {
        return text.to_string();
    }
    let own = netlist_option_names(text);
    let has_save = join_continuations(text)
        .iter()
        .any(|l| l.trim_start().to_ascii_lowercase().starts_with(".save"));
    let mut add = Vec::new();
    for d in defaults {
        let t = d.trim();
        let low = t.to_ascii_lowercase();
        if low.starts_with(".opt") {
            let body = t.split_once(char::is_whitespace).map_or("", |x| x.1);
            let kept: Vec<String> = split_assignments(body)
                .into_iter()
                .filter(|a| {
                    let n = a
                        .split('=')
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_ascii_lowercase();
                    !own.contains(&n)
                })
                .collect();
            if !kept.is_empty() {
                add.push(format!(".options {}", kept.join(" ")));
            }
        } else if low.starts_with(".save") {
            if !has_save {
                add.push(t.to_string());
            }
        } else if !t.is_empty() {
            add.push(t.to_string());
        }
    }
    if add.is_empty() {
        return text.to_string();
    }
    let block = add.join("\n");
    // Insert before a top-level `.end` line.
    let mut offset = 0;
    let mut end_at = None;
    for l in text.split_inclusive('\n') {
        if l.trim().eq_ignore_ascii_case(".end") {
            end_at = Some(offset);
        }
        offset += l.len();
    }
    match end_at {
        Some(at) => format!("{}{block}\n{}", &text[..at], &text[at..]),
        None if text.ends_with('\n') || text.is_empty() => format!("{text}{block}\n"),
        None => format!("{text}\n{block}\n"),
    }
}

/// `a=1 b = 2 flag` → `["a=1", "b=2", "flag"]`.
fn split_assignments(body: &str) -> Vec<String> {
    let body = body.split(';').next().unwrap_or("");
    let mut glued = String::new();
    for part in body.split('=') {
        if !glued.is_empty() {
            while glued.ends_with(char::is_whitespace) {
                glued.pop();
            }
            glued.push('=');
            glued += part.trim_start();
        } else {
            glued += part;
        }
    }
    glued.split_whitespace().map(str::to_string).collect()
}

// ---------------------------------------------------------------- .save defaults

/// `.save` patterns implementing `d` for a circuit without its own `.save`;
/// `None` when the simulator's default output already matches.
pub fn save_patterns(c: &FlatCircuit, d: &SaveDefaults) -> Option<Vec<String>> {
    if *d == SaveDefaults::default() {
        return None;
    }
    let mut pats = Vec::new();
    if d.subckt_voltages {
        pats.push("V(*)".to_string());
    } else {
        pats.extend(
            c.nodes
                .iter()
                .skip(1)
                .filter(|n| !n.contains(':'))
                .map(|n| format!("V({n})")),
        );
    }
    match (d.device_currents, d.subckt_currents) {
        (true, true) => {
            pats.push("I*(*)".into());
        }
        (false, false) => {}
        (top, sub) => {
            for e in &c.elements {
                if matches!(e.kind, ElementKind::MutualInductance) {
                    continue;
                }
                let hier = e.name.contains(':');
                if hier == sub && hier != top {
                    pats.push(format!("I*({})", e.name));
                }
            }
            if top {
                // pin currents of top-level subcircuit instances
                let inst: BTreeSet<&str> = c
                    .subckt_pins
                    .iter()
                    .filter(|p| !p.instance.contains(':'))
                    .map(|p| p.instance.as_str())
                    .collect();
                pats.extend(inst.into_iter().map(|i| format!("Ix({i}:*)")));
            }
        }
    }
    Some(pats)
}

// ---------------------------------------------------------------- analysis choice

const ANALYSIS_WORDS: [&str; 6] = [".tran", ".ac", ".dc", ".op", ".noise", ".tf"];

/// An analysis directive of netlist text.
#[derive(Debug, Clone, PartialEq)]
pub struct AnalysisDirective {
    /// The directive with continuation lines joined.
    pub text: String,
    /// 0-based first line and one past its last (continuation) line.
    pub lines: std::ops::Range<usize>,
}

/// The analysis directives of netlist text, in order (top level only:
/// lines inside `.subckt` blocks and after `.end` are skipped).
pub fn analysis_directives(text: &str) -> Vec<AnalysisDirective> {
    let lines: Vec<&str> = text.lines().collect();
    let mut depth = 0usize;
    let mut out = Vec::new();
    let mut i = 1; // the first line is the title
    while i < lines.len() {
        let t = lines[i].trim();
        let mut j = i + 1;
        while j < lines.len() && lines[j].trim_start().starts_with('+') {
            j += 1;
        }
        let word = t
            .split(|c: char| c.is_whitespace())
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match word.as_str() {
            ".subckt" | ".macro" => depth += 1,
            ".ends" | ".eom" => depth = depth.saturating_sub(1),
            ".end" if depth == 0 => break,
            w if depth == 0 && ANALYSIS_WORDS.contains(&w) => {
                let mut full = t.to_string();
                for c in &lines[i + 1..j] {
                    full.push(' ');
                    full += c.trim_start().trim_start_matches('+').trim();
                }
                out.push(AnalysisDirective {
                    text: full,
                    lines: i..j,
                });
            }
            _ => {}
        }
        i = j;
    }
    out
}

/// The analysis directive lines of netlist text, in order.
pub fn analysis_lines(text: &str) -> Vec<String> {
    analysis_directives(text)
        .into_iter()
        .map(|d| d.text)
        .collect()
}

fn norm(s: &str) -> String {
    let s = s.split(';').next().unwrap_or("");
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

/// Index (into the analysis lines) of `wanted`: an exact directive line
/// (whitespace and case don't matter), or just a kind (`.ac`, `ac`).
pub fn find_analysis(lines: &[String], wanted: &str) -> Option<usize> {
    let w = norm(wanted);
    if let Some(i) = lines.iter().position(|l| norm(l) == w) {
        return Some(i);
    }
    let kind = if w.starts_with('.') {
        w.clone()
    } else {
        format!(".{w}")
    };
    if ANALYSIS_WORDS.contains(&kind.as_str()) {
        return lines
            .iter()
            .position(|l| norm(l).split(' ').next() == Some(kind.as_str()));
    }
    None
}

/// Comment out every analysis directive except number `k`, so the simulator
/// runs that one. Line numbers are unchanged (each line gets a leading `*`).
pub fn keep_only_analysis(text: &str, k: usize) -> String {
    let dirs = analysis_directives(text);
    let mut drop = vec![false; text.lines().count()];
    for (i, d) in dirs.iter().enumerate() {
        if i != k {
            for l in d.lines.clone() {
                drop[l] = true;
            }
        }
    }
    let mut out = String::with_capacity(text.len() + dirs.len());
    for (i, l) in text.split_inclusive('\n').enumerate() {
        if drop.get(i).copied().unwrap_or(false) {
            out.push('*');
        }
        out += l;
    }
    out
}

/// The kind word of an elaborated analysis (`.tran`, ...).
pub fn analysis_word(a: &Analysis) -> &'static str {
    match a {
        Analysis::Op => ".op",
        Analysis::Dc { .. } => ".dc",
        Analysis::Tran { .. } => ".tran",
        Analysis::Ac { .. } => ".ac",
        Analysis::Noise { .. } => ".noise",
        Analysis::Tf { .. } => ".tf",
    }
}

// ---------------------------------------------------------------- expanded listing

fn fmt_num(v: f64) -> String {
    tspice_wave::cfmt::g(v, 6)
}

/// A readable dump of the flattened circuit (LTspice's "expanded listing"):
/// every element with its resolved nodes, model and evaluated parameters.
pub fn expanded_listing(circuits: &[FlatCircuit]) -> String {
    let Some(c) = circuits.first() else {
        return String::new();
    };
    let mut s = String::new();
    let _ = writeln!(s, "* Expanded listing: {}", c.title.trim());
    let _ = writeln!(
        s,
        "* {} nodes, {} elements, {} models{}",
        c.nodes.len().saturating_sub(1),
        c.elements.len(),
        c.models.len(),
        if circuits.len() > 1 {
            format!(", {} step points (first shown)", circuits.len())
        } else {
            String::new()
        }
    );
    if !c.step_params.is_empty() {
        let _ = writeln!(s, "{}", crate::pipeline::step_line(&c.step_params));
    }
    s += "\n";
    for e in &c.elements {
        let name = c.display_names.get(&e.name).unwrap_or(&e.name);
        let nodes: Vec<&str> = e
            .nodes
            .iter()
            .map(|n| c.nodes.get(*n as usize).map_or("?", String::as_str))
            .collect();
        let mut line = format!("{name} {}", nodes.join(" "));
        if let Some(m) = &e.model {
            line += " ";
            line += m;
        }
        for (k, v) in &e.params {
            let _ = write!(line, " {k}={}", fmt_num(*v));
        }
        if !matches!(
            e.kind,
            ElementKind::Resistor | ElementKind::Capacitor | ElementKind::Inductor
        ) {
            let _ = write!(line, "    ; {:?}", e.kind);
        }
        s += &line;
        s += "\n";
    }
    if !c.models.is_empty() {
        s += "\n";
        for (name, m) in &c.models {
            let _ = writeln!(s, ".model {name} {}", model_text(m));
        }
    }
    s += "\n";
    for a in &c.analyses {
        let _ = writeln!(s, "{}", analysis_text(a));
    }
    if !c.saves.is_empty() {
        let _ = writeln!(s, ".save {}", c.saves.join(" "));
    }
    let o = &c.options;
    let _ = writeln!(
        s,
        "* options: reltol={} abstol={} vntol={} gmin={} method={:?} temp={} tnom={}",
        fmt_num(o.reltol),
        fmt_num(o.abstol),
        fmt_num(o.vntol),
        fmt_num(o.gmin),
        o.method,
        fmt_num(c.temp),
        fmt_num(o.tnom)
    );
    s += ".end\n";
    s
}

fn model_text(m: &tspice_netlist::circuit::Model) -> String {
    let dbg = format!("{m:?}");
    // Keep it on one line; the model's own Debug is the most complete view.
    dbg.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn analysis_text(a: &Analysis) -> String {
    match a {
        Analysis::Op => ".op".into(),
        Analysis::Tran {
            tstep,
            tstop,
            tstart,
            tmaxstep,
            uic,
            startup,
            steady,
        } => {
            let mut s = format!(
                ".tran {} {} {}",
                fmt_num(*tstep),
                fmt_num(*tstop),
                fmt_num(*tstart)
            );
            if let Some(m) = tmaxstep {
                s += &format!(" {}", fmt_num(*m));
            }
            for (on, w) in [(*uic, "uic"), (*startup, "startup"), (*steady, "steady")] {
                if on {
                    s += " ";
                    s += w;
                }
            }
            s
        }
        other => format!("{} ; {other:?}", analysis_word(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_signs_are_corrected() {
        let (t, f) = fix_step_signs("* x\n.step param r 3k 1k 1k\n.op\n");
        assert_eq!(t, "* x\n.step param r 3k 1k -1k\n.op\n");
        assert_eq!(
            f,
            vec![StepFix {
                line: 2,
                col: 21,
                end_col: 23
            }]
        );
        // already right, list, log and expression sweeps are left alone
        for l in [
            ".step param r 1k 3k 1k",
            ".step param r 3k 1k -1k",
            ".step param r list 3 2 1",
            ".step dec param r 10k 1k 3",
            ".step param r {a} 1k 1k",
            ".step temp 100 0 25 ; comment",
        ] {
            let (t, f) = fix_step_signs(l);
            if l.starts_with(".step temp") {
                assert_eq!(t, ".step temp 100 0 -25 ; comment");
                assert_eq!(f.len(), 1);
            } else {
                assert_eq!(t, l);
                assert!(f.is_empty(), "{l}");
            }
        }
        let (t, _) = fix_step_signs(".STEP LIN V1 5 0 -1\n.step oct v1 1 2 3\n.step V1 5 0 +1\n");
        assert_eq!(
            t,
            ".STEP LIN V1 5 0 -1\n.step oct v1 1 2 3\n.step V1 5 0 -1\n"
        );
    }

    #[test]
    fn default_lines_never_override_the_netlist() {
        let net = "* t\nR1 a 0 1k\n.options reltol=1e-4\n.op\n.end\n";
        let out = apply_default_lines(
            net,
            &[
                ".options reltol=1e-2 gmin = 1e-10 method=gear".into(),
                ".save V(*)".into(),
            ],
        );
        assert_eq!(
            out,
            "* t\nR1 a 0 1k\n.options reltol=1e-4\n.op\n.options gmin=1e-10 method=gear\n.save V(*)\n.end\n"
        );
        // a netlist .save wins over the default one
        let out = apply_default_lines("* t\n.save V(a)\n.op", &[".save V(*)".into()]);
        assert_eq!(out, "* t\n.save V(a)\n.op");
        assert_eq!(apply_default_lines("x\n", &[]), "x\n");
        assert_eq!(
            netlist_option_names(".opt numdgt=16 plotwinsize = 0 noopiter\n.options\n+ gmin=1"),
            ["gmin", "noopiter", "numdgt", "plotwinsize"]
                .into_iter()
                .map(String::from)
                .collect()
        );
    }

    #[test]
    fn analysis_lines_and_lookup() {
        let net = "* t\n.subckt a 1 2\n.op\n.ends\n.tran 1m\n.ac dec 10\n+ 1 1k ; c\n.end\n.dc v1 0 1 1\n";
        let l = analysis_lines(net);
        assert_eq!(l, vec![".tran 1m", ".ac dec 10 1 1k ; c"]);
        assert_eq!(
            keep_only_analysis(net, 0),
            "* t\n.subckt a 1 2\n.op\n.ends\n.tran 1m\n*.ac dec 10\n*+ 1 1k ; c\n.end\n.dc v1 0 1 1\n"
        );
        assert_eq!(
            keep_only_analysis(net, 1),
            "* t\n.subckt a 1 2\n.op\n.ends\n*.tran 1m\n.ac dec 10\n+ 1 1k ; c\n.end\n.dc v1 0 1 1\n"
        );
        assert_eq!(find_analysis(&l, ".AC  dec 10 1 1k"), Some(1));
        assert_eq!(find_analysis(&l, "tran"), Some(0));
        assert_eq!(find_analysis(&l, ".noise"), None);
    }
}
