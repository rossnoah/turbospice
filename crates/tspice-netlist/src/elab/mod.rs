//! Elaboration: a parsed [`Netlist`] plus search paths in, a run plan of
//! [`FlatCircuit`]s (one per `.step`/`.temp` point) plus diagnostics out.

mod build;
mod devices;
mod digital;
pub(crate) use digital::semicolon_list as digital_semicolon_list;
mod directives;
mod frame;
mod load;
mod machine;
mod param_tables;
mod params;
mod sources;

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::PathBuf;

use tspice_expr::{Value, fold, is_builtin};

use crate::ast::*;
use crate::circuit::FlatCircuit;
use crate::diag::{DiagCode, Diagnostic, Severity};
use crate::source::{SourceMap, Span};

use build::{Builder, Inst};
use frame::{Frame, Rng};
use load::{Loader, Mode, Scope};

/// Elaboration settings.
#[derive(Debug, Clone)]
pub struct ElabOptions {
    /// Extra directories searched for `.include` (after the including file's
    /// directory) and `.lib`.
    pub search_paths: Vec<PathBuf>,
    /// Library directories searched by `.lib` after the netlist directory
    /// (LTspice: user lib dir, `lib/cmp`, `lib/sub`).
    pub lib_paths: Vec<PathBuf>,
    /// Directory used for relative paths when the netlist has no file path
    /// (e.g. parsed from a string).
    pub base_dir: Option<PathBuf>,
    /// Upper bound on the number of run points (`.step` explosion guard).
    pub max_runs: usize,
    /// Seed for Monte-Carlo functions (`mc`, `gauss`, `flat`); each run
    /// point uses `seed + run index`.
    pub seed: u64,
}

impl Default for ElabOptions {
    fn default() -> Self {
        ElabOptions {
            search_paths: Vec::new(),
            lib_paths: Vec::new(),
            base_dir: None,
            max_runs: 100_000,
            seed: 1,
        }
    }
}

impl ElabOptions {
    /// Add an LTspice library tree (the directory holding `cmp/` and `sub/`)
    /// to the `.lib` search path, in LTspice's order (`cmp` then `sub`).
    pub fn with_ltspice_lib(mut self, lib_root: impl Into<PathBuf>) -> Self {
        let root = lib_root.into();
        self.lib_paths.push(root.join("cmp"));
        self.lib_paths.push(root.join("sub"));
        self
    }
}

/// One `.step` dimension, in nesting order (index 0 = innermost).
#[derive(Debug, Clone, PartialEq)]
pub struct StepDimension {
    /// Display name: param name, `temp`, source name or `model(param)`.
    pub name: String,
    pub target: StepTarget,
    pub values: Vec<f64>,
}

/// Successful elaboration.
#[derive(Debug, Clone)]
pub struct ElabResult {
    /// One circuit per run point; the first `.step` dimension varies fastest.
    pub circuits: Vec<FlatCircuit>,
    pub steps: Vec<StepDimension>,
    /// Warnings and notes.
    pub diagnostics: Vec<Diagnostic>,
    /// All files read (netlist, includes, libraries), for rendering spans.
    pub sources: SourceMap,
}

/// Elaboration failed; `diagnostics` holds at least one error.
#[derive(Debug, Clone)]
pub struct ElabError {
    pub diagnostics: Vec<Diagnostic>,
    pub sources: SourceMap,
}

impl std::fmt::Display for ElabError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            crate::diag::render_all(&self.diagnostics, &self.sources)
        )
    }
}

impl std::error::Error for ElabError {}

pub(crate) fn devices_flag(f: &str) -> bool {
    matches!(f, "off" | "on" | "noiseless" | "load" | "halfsine")
}

struct Overrides {
    params: Vec<(String, f64)>,
    temp: Option<f64>,
    sources: Vec<(String, f64)>,
    models: Vec<(String, String, f64)>,
    record: Vec<(String, f64)>,
    stepped_sources: Vec<String>,
}

/// Elaborate a parsed netlist into its run plan.
pub fn elaborate(netlist: &Netlist, opts: &ElabOptions) -> Result<ElabResult, ElabError> {
    let mut loader = Loader::new(opts, netlist.sources.clone());
    let mut root = Scope::default();
    loader.add(&mut root, &netlist.stmts, Mode::Full, true);
    let mut diags = netlist.diagnostics.clone();
    diags.append(&mut loader.diags);
    let sources = loader.sources;

    let sink = RefCell::new(Vec::new());
    check_duplicates(&root, &sink);

    // Step plan (evaluated with the global parameters only).
    let dims = {
        let rng = Rng::new(opts.seed);
        let frame = root_frame(&root, &sink, &rng, &[], 27.0);
        step_dimensions(&root, &frame, &sources, opts)
    };
    let total: usize = dims.iter().map(|d| d.values.len().max(1)).product();
    let mut circuits = Vec::new();
    if total > opts.max_runs {
        sink.borrow_mut().push(Diagnostic::error(
            DiagCode::Step,
            format!(
                "The .step plan has {total} points, more than the limit of {}",
                opts.max_runs
            ),
            None,
        ));
    } else if !sink.borrow().iter().any(|d| d.is_error()) {
        for idx in 0..total {
            let mut ov = Overrides {
                params: Vec::new(),
                temp: None,
                sources: Vec::new(),
                models: Vec::new(),
                record: Vec::new(),
                stepped_sources: Vec::new(),
            };
            let mut rem = idx;
            for d in &dims {
                let n = d.values.len();
                let v = d.values[rem % n];
                rem /= n;
                ov.record.push((d.name.clone(), v));
                match &d.target {
                    StepTarget::Param(p) => ov.params.push((p.clone(), v)),
                    StepTarget::Temp => ov.temp = Some(v),
                    StepTarget::Source(s) => {
                        ov.sources.push((s.clone(), v));
                        ov.stepped_sources.push(d.name.clone());
                    }
                    StepTarget::Model { model, param, .. } => {
                        ov.models.push((model.clone(), param.clone(), v))
                    }
                }
            }
            let c = build_run(&root, netlist, &sources, opts, &sink, &ov, idx);
            circuits.push(c);
            if idx == 0 && sink.borrow().iter().any(|d| d.is_error()) {
                break; // errors repeat for every point; stop early
            }
        }
    }
    diags.extend(sink.into_inner());
    let diags = dedupe(diags);
    if diags.iter().any(|d| d.severity == Severity::Error) {
        return Err(ElabError {
            diagnostics: diags,
            sources,
        });
    }
    Ok(ElabResult {
        circuits,
        steps: dims,
        diagnostics: diags,
        sources,
    })
}

fn dedupe(diags: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let mut seen = HashSet::new();
    diags
        .into_iter()
        .filter(|d| seen.insert((d.message.clone(), d.span.map(|s| (s.file, s.start, s.end)))))
        .collect()
}

fn check_duplicates(root: &Scope, sink: &RefCell<Vec<Diagnostic>>) {
    let mut seen: std::collections::HashMap<&str, Span> = std::collections::HashMap::new();
    for p in &root.params {
        if let Some(prev) = seen.get(p.name.as_str()) {
            if *prev != p.span {
                sink.borrow_mut().push(
                    Diagnostic::error(
                        DiagCode::Duplicate,
                        "A parameter with this name is already defined elsewhere.",
                        Some(p.span),
                    )
                    .note("first defined here", Some(*prev)),
                );
            }
        } else {
            seen.insert(&p.name, p.span);
        }
    }
    let mut fseen: std::collections::HashMap<&str, (usize, Span)> =
        std::collections::HashMap::new();
    for (f, span) in &root.funcs {
        if let Some((n, prev)) = fseen.get(f.name.as_str()) {
            if *prev != *span && *n != f.params.len() {
                sink.borrow_mut().push(Diagnostic::error(
                    DiagCode::Duplicate,
                    "A function with this name is already defined elsewhere.",
                    Some(*span),
                ));
            }
        } else {
            fseen.insert(&f.name, (f.params.len(), *span));
        }
    }
}

fn root_frame<'a>(
    root: &Scope,
    sink: &'a RefCell<Vec<Diagnostic>>,
    rng: &'a Rng,
    params: &[(String, f64)],
    temp: f64,
) -> Frame<'a> {
    let mut f = Frame::new(None, sink, rng);
    f.monte_carlo = true;
    for p in &root.params {
        f.defs
            .entry(p.name.clone())
            .or_insert((p.value.clone(), p.span));
    }
    for (f2, span) in &root.funcs {
        if is_builtin(&f2.name) || tspice_expr::is_host_function(&f2.name) {
            sink.borrow_mut().push(Diagnostic::error(
                DiagCode::Duplicate,
                "This is the name of a built-in function and may not be used here.",
                Some(*span),
            ));
            continue;
        }
        if let Some(body) = &f2.body.expr {
            f.funcs
                .entry(f2.name.clone())
                .or_insert(tspice_expr::UserFunc {
                    name: f2.name.clone(),
                    params: f2.params.clone(),
                    body: body.clone(),
                });
        }
    }
    f.values.insert("temp".into(), Value::Num(temp));
    for (k, v) in params {
        f.values.insert(k.clone(), Value::Num(*v));
    }
    f
}

fn directives(root: &Scope) -> Vec<&Stmt> {
    root.directives.iter().collect()
}

fn step_dimensions(
    root: &Scope,
    frame: &Frame,
    sources: &SourceMap,
    opts: &ElabOptions,
) -> Vec<StepDimension> {
    let mut dims = Vec::new();
    for s in &root.directives {
        match &s.kind {
            StmtKind::Step(st) => {
                if let Some(values) = step_values(st, frame, sources, opts, s.span) {
                    let name = match &st.target {
                        StepTarget::Param(p) => p.clone(),
                        StepTarget::Temp => "temp".into(),
                        StepTarget::Source(n) => n.clone(),
                        StepTarget::Model { model, param, .. } => format!("{model}({param})"),
                    };
                    if values.len() < 2 {
                        frame.error(DiagCode::Step, "This results in only one step.", s.span);
                        continue;
                    }
                    if values.iter().all(|v| *v == values[0]) {
                        frame.error(DiagCode::Step, "Only duplicate values listed.", s.span);
                        continue;
                    }
                    dims.push(StepDimension {
                        name,
                        target: st.target.clone(),
                        values,
                    });
                }
            }
            StmtKind::Temp(args) => {
                let vals: Result<Vec<f64>, ()> = args.iter().map(|a| frame.num(a)).collect();
                if let Ok(vals) = vals
                    && vals.len() > 1
                {
                    dims.push(StepDimension {
                        name: "temp".into(),
                        target: StepTarget::Temp,
                        values: vals,
                    });
                }
            }
            _ => {}
        }
    }
    // "The first .step dimension is sorted to be in increasing order."
    if let Some(d) = dims.first_mut() {
        d.values.sort_by(f64::total_cmp);
    }
    if dims.len() > 3 {
        frame.sink.borrow_mut().push(Diagnostic::warning(
            DiagCode::Step,
            "More than three nested .step dimensions (not portable to LTspice, which supports three)",
            None,
        ));
    }
    dims
}

fn step_values(
    st: &StepStmt,
    frame: &Frame,
    sources: &SourceMap,
    opts: &ElabOptions,
    span: Span,
) -> Option<Vec<f64>> {
    use crate::circuit::Sweep;
    match &st.values {
        StepValues::List(v) => v.iter().map(|a| frame.num(a).ok()).collect(),
        StepValues::Range {
            mode,
            start,
            stop,
            incr,
        } => {
            let (a, b, c) = (
                frame.num(start).ok()?,
                frame.num(stop).ok()?,
                frame.num(incr).ok()?,
            );
            if c == 0.0 {
                frame.error(DiagCode::Step, "Increment must not be zero.", span);
                return None;
            }
            // LTspice flips an increment that points away from `stop`
            // (oracle: `.step param r 1k 2k -250` runs 1k..2k in 5 steps).
            let c = if matches!(mode, StepMode::Lin) && (b - a) * c < 0.0 {
                frame.warn(
                    DiagCode::Step,
                    "Corrected wrong sign of increment.",
                    incr.span,
                );
                -c
            } else {
                c
            };
            let sw = match mode {
                StepMode::Lin => Sweep::Lin {
                    start: a,
                    stop: b,
                    step: c,
                },
                StepMode::Dec => Sweep::Dec {
                    start: a,
                    stop: b,
                    points: c,
                },
                StepMode::Oct => Sweep::Oct {
                    start: a,
                    stop: b,
                    points: c,
                },
            };
            Some(sw.points())
        }
        StepValues::File(f) => {
            let dir = if (span.file.0 as usize) < sources.files.len() {
                sources.get(span.file).dir()
            } else {
                PathBuf::new()
            };
            let dir = match (&opts.base_dir, dir.is_absolute()) {
                (Some(b), false) => b.join(dir),
                _ => dir,
            };
            let p = dir.join(f.replace('\\', "/"));
            let Ok(bytes) = std::fs::read(&p) else {
                frame.error(
                    DiagCode::FileNotFound,
                    format!("File not found: `{f}`"),
                    span,
                );
                return None;
            };
            match tspice_units::parse_number_list(&crate::source::decode(&bytes).0) {
                Ok(v) => Some(v),
                Err(e) => {
                    frame.error(DiagCode::Step, format!("{f}: {e}"), span);
                    None
                }
            }
        }
    }
}

fn build_run(
    root: &Scope,
    netlist: &Netlist,
    sources: &SourceMap,
    opts: &ElabOptions,
    sink: &RefCell<Vec<Diagnostic>>,
    ov: &Overrides,
    idx: usize,
) -> FlatCircuit {
    let rng = Rng::new(opts.seed.wrapping_add(idx as u64));
    let dirs = directives(root);
    let mut b = Builder::new(opts, sources, sink);
    b.c.title = netlist.title.clone();
    b.globals = root.globals.iter().map(|g| fold(g)).collect();

    // Options first (they affect number parsing and model resolution).
    {
        let tmp = root_frame(root, sink, &rng, &ov.params, 27.0);
        directives::options(&mut b, &tmp, &dirs);
    }
    // Temperature: .step temp > single-valued .temp > .options temp > 27.
    let single_temp = dirs.iter().find_map(|s| match &s.kind {
        StmtKind::Temp(a) if a.len() == 1 => Some(&a[0]),
        _ => None,
    });
    let mut temp = b.c.options.temp;
    if let Some(a) = single_temp {
        let tmp = root_frame(root, sink, &rng, &ov.params, 27.0);
        if let Ok(t) = tmp.num(a) {
            temp = t;
        }
    }
    if let Some(t) = ov.temp {
        temp = t;
    }
    b.c.temp = temp;
    b.c.options.temp = temp;
    b.allow_ambiguous = b.c.options.other.contains_key("allow_ambiguous_models");
    b.source_overrides = ov.sources.iter().cloned().collect();
    b.model_overrides = ov.models.clone();

    let mut frame = root_frame(root, sink, &rng, &ov.params, temp);
    frame.reject_tails = b.c.options.other.contains_key("reject_number_tails");
    directives::analyses(&mut b, &frame, &dirs);
    let inst = Inst {
        path: String::new(),
        ports: Default::default(),
        chain: vec![root],
        frame: &frame,
        frames: vec![&frame],
        depth: 0,
    };
    b.instantiate(&inst);
    machine::machines(&mut b, &inst, &dirs);
    digital::blocks(&mut b, &inst, &dirs);
    directives::outputs(&mut b, &frame, &dirs);
    b.collapse_pins();
    directives::check_analyses(&b, &dirs);
    b.c.step_params = ov.record.clone();
    b.c.stepped_sources = ov.stepped_sources.clone();
    b.c
}

#[cfg(test)]
mod tests;
