//! tspice-sim: MNA circuit simulator (`FlatCircuit` → `Dataset`).
//!
//! Architecture:
//! * [`engine::Engine`] owns the unknowns, the sparse Jacobian (pattern fixed
//!   at setup, LU symbolic analysis reused), device state history and the
//!   device groups.
//! * [`devices`] contains one [`devices::DeviceGroup`] per device type
//!   (batched; see the module docs for the instance-parameter keys).
//! * [`analysis`] implements `.op` (direct Newton → gmin stepping → source
//!   stepping → pseudo-transient), `.dc`, `.tran`, `.ac` and `.tf`.
//!
//! Numerical methods are the standard SPICE ones (Nagel 1975; Quarles 1989;
//! Kundert, *The Designer's Guide to SPICE and Spectre*): modified nodal
//! analysis, Newton–Raphson with junction limiting, trapezoidal / Gear-2
//! integration with divided-difference LTE control.

#![allow(clippy::needless_range_loop)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tspice_netlist::circuit::{Analysis, FlatCircuit};
use tspice_wave::dataset::Dataset;

pub mod analysis;
pub mod ctx;
pub mod devices;
pub mod digital;
pub mod engine;
pub mod expr;
pub mod netparams;
pub mod output;
pub mod state;
pub mod stats;
pub mod steady;
pub mod topology;
pub mod wav;
pub mod waveform;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum SimError {
    #[error("setup error: {0}")]
    Setup(String),
    #[error("singular matrix: check node {node}")]
    Singular { node: String },
    #[error("{analysis}: failed to converge ({detail})")]
    NoConvergence { analysis: String, detail: String },
    #[error("time step too small at t={time:e}{}", if culprit.is_empty() { String::new() } else { format!(": trouble with {culprit}") })]
    TimestepTooSmall { time: f64, culprit: String },
    #[error("unsupported: {0}")]
    Unsupported(String),
    #[error("simulation cancelled")]
    Cancelled,
    /// A transient that failed part-way: the error, and the points computed
    /// up to the failure (for plotting/diagnosis).
    #[error("{error}")]
    Partial {
        error: Box<SimError>,
        data: Box<Dataset>,
    },
}

impl SimError {
    /// The underlying error (unwraps [`SimError::Partial`]).
    pub fn inner(&self) -> &SimError {
        match self {
            SimError::Partial { error, .. } => error.inner(),
            e => e,
        }
    }
    /// Results computed before the failure, if any.
    pub fn partial_data(&self) -> Option<&Dataset> {
        match self {
            SimError::Partial { data, .. } => Some(data),
            _ => None,
        }
    }
}

/// Progress report passed to the progress callback.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Progress {
    /// Fraction complete in [0, 1].
    pub fraction: f64,
    /// Current value of the independent variable (time, frequency, sweep value).
    pub x: f64,
}

pub type ProgressFn = Arc<dyn Fn(Progress) + Send + Sync>;

/// Output streamed while an analysis runs ("marching waveforms"). The
/// points are the same ones that end up in the returned [`Dataset`].
#[derive(Debug, Clone, Copy)]
pub enum StreamEvent<'a> {
    /// A run (one `.step` point, or one outer `.dc` sweep value) starts.
    Begin {
        analysis: tspice_wave::dataset::AnalysisKind,
        /// Axis first, as in the dataset.
        variables: &'a [tspice_wave::dataset::Variable],
        params: &'a [(String, f64)],
    },
    /// One real point: the axis value, then each variable.
    Point(&'a [f64]),
    /// One complex point (`.ac`): the axis (frequency) as the first value.
    PointComplex(&'a [num_complex::Complex64]),
}

pub type StreamFn = Arc<dyn Fn(StreamEvent<'_>) + Send + Sync>;

/// Run-time options of [`simulate`] (simulator *numeric* options come from
/// `circuit.options`).
#[derive(Clone, Default)]
pub struct SimOptions {
    /// Called periodically with the progress of the analysis.
    pub progress: Option<ProgressFn>,
    /// Set to `true` to cancel the simulation (checked between points).
    pub cancel: Option<Arc<AtomicBool>>,
    /// Receives every output point as it is accepted (`.tran`, `.dc`, `.ac`).
    pub stream: Option<StreamFn>,
    /// Output base path (`<dir>/<name>`, no extension): `.savestate` and
    /// `.loadstate` files resolve against its directory, and the default
    /// state file is `<name>.state`.
    pub output_base: Option<std::path::PathBuf>,
    /// Directory of the netlist: `.loadstate` also looks there when the
    /// file is not in the output directory (LTspice resolves state files
    /// relative to the netlist).
    pub input_dir: Option<std::path::PathBuf>,
}

impl std::fmt::Debug for SimOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SimOptions")
            .field("progress", &self.progress.is_some())
            .field("cancel", &self.cancel)
            .field("stream", &self.stream.is_some())
            .field("output_base", &self.output_base)
            .field("input_dir", &self.input_dir)
            .finish()
    }
}

impl SimOptions {
    pub fn cancelled(&self) -> bool {
        self.cancel
            .as_ref()
            .is_some_and(|c| c.load(Ordering::Relaxed))
    }
    pub fn report(&self, fraction: f64, x: f64) {
        if let Some(p) = &self.progress {
            p(Progress { fraction, x });
        }
    }
    pub(crate) fn stream_begin(
        &self,
        analysis: tspice_wave::dataset::AnalysisKind,
        variables: &[tspice_wave::dataset::Variable],
        params: &[(String, f64)],
    ) {
        if let Some(s) = &self.stream {
            s(StreamEvent::Begin {
                analysis,
                variables,
                params,
            });
        }
    }
    /// Stream one real point (`buf` is scratch space reused between calls).
    pub(crate) fn stream_point(&self, axis: f64, vals: &[f64], buf: &mut Vec<f64>) {
        if let Some(s) = &self.stream {
            buf.clear();
            buf.push(axis);
            buf.extend_from_slice(vals);
            s(StreamEvent::Point(buf));
        }
    }
}

/// Simulate one analysis of a circuit.
pub fn simulate(
    circuit: &FlatCircuit,
    analysis: &Analysis,
    opts: &SimOptions,
) -> Result<Dataset, SimError> {
    analysis::run(circuit, analysis, opts)
}

/// Simulate a `.step` run plan (one `FlatCircuit` per run point, as produced
/// by `tspice_netlist::elaborate`) with each circuit's first analysis, and
/// merge the results into one dataset with one run per step point
/// (`Run::params` = the circuit's `step_params`).
pub fn simulate_plan(circuits: &[FlatCircuit], opts: &SimOptions) -> Result<Dataset, SimError> {
    let threads = rayon::current_num_threads();
    if circuits.len() >= 2 && threads > 1 && std::env::var_os("TSPICE_SERIAL_STEP").is_none() {
        return simulate_plan_parallel(circuits, opts, threads);
    }
    let mut merged: Option<Dataset> = None;
    let n = circuits.len().max(1);
    for (k, c) in circuits.iter().enumerate() {
        let sub = step_options(opts, c, k, n);
        let ds = run_step(c, &sub, n > 1)?;
        merge_step(&mut merged, ds, k)?;
    }
    merged.ok_or_else(|| SimError::Setup("empty run plan".into()))
}

/// Options of step `k` of `n` run in sequence: progress scaled into the
/// plan's range, stream events carrying the step parameters first.
fn step_options(opts: &SimOptions, c: &FlatCircuit, k: usize, n: usize) -> SimOptions {
    SimOptions {
        progress: opts.progress.clone().map(|p| {
            let f: ProgressFn = Arc::new(move |pr: Progress| {
                p(Progress {
                    fraction: (k as f64 + pr.fraction) / n as f64,
                    x: pr.x,
                })
            });
            f
        }),
        cancel: opts.cancel.clone(),
        output_base: opts.output_base.clone(),
        input_dir: opts.input_dir.clone(),
        // Each step's runs carry the step parameters first (as in the merged dataset).
        stream: opts.stream.clone().map(|s| {
            let step = c.step_params.clone();
            let f: StreamFn = Arc::new(move |ev: StreamEvent<'_>| match ev {
                StreamEvent::Begin {
                    analysis,
                    variables,
                    params,
                } if !step.is_empty() => {
                    let mut p = step.clone();
                    p.extend_from_slice(params);
                    s(StreamEvent::Begin {
                        analysis,
                        variables,
                        params: &p,
                    })
                }
                other => s(other),
            });
            f
        }),
    }
}

/// `.step` runs are independent: simulate them on the rayon pool, a chunk
/// of runs at a time, then merge (and stream) the chunk's results in step
/// order, so the output is identical to the sequential plan.
fn simulate_plan_parallel(
    circuits: &[FlatCircuit],
    opts: &SimOptions,
    threads: usize,
) -> Result<Dataset, SimError> {
    use rayon::prelude::*;
    let n = circuits.len();
    // Without streaming nothing is shown before the end: one parallel batch.
    let chunk = if opts.stream.is_some() || opts.progress.is_some() {
        (8 * threads).max(2)
    } else {
        n
    };
    let mut merged: Option<Dataset> = None;
    let mut done = 0usize;
    let mut sbuf: Vec<f64> = Vec::new();
    let mut cbuf: Vec<num_complex::Complex64> = Vec::new();
    // With a live display, the first step runs alone with live streaming and
    // progress, so waveforms appear right away.
    let mut rest = circuits;
    if opts.stream.is_some() || opts.progress.is_some() {
        let ds = run_step(&circuits[0], &step_options(opts, &circuits[0], 0, n), true)?;
        merge_step(&mut merged, ds, 0)?;
        done = 1;
        rest = &circuits[1..];
    }
    for group in rest.chunks(chunk) {
        if opts.cancelled() {
            return Err(SimError::Cancelled);
        }
        let sub = SimOptions {
            progress: None,
            cancel: opts.cancel.clone(),
            output_base: opts.output_base.clone(),
            input_dir: opts.input_dir.clone(),
            stream: None,
        };
        let results: Vec<Result<Dataset, SimError>> =
            group.par_iter().map(|c| run_step(c, &sub, true)).collect();
        for r in results {
            let ds = r?;
            if let Some(s) = &opts.stream {
                replay_stream(s, &ds, &mut sbuf, &mut cbuf);
            }
            merge_step(&mut merged, ds, done)?;
            done += 1;
            opts.report(done as f64 / n as f64, 0.0);
        }
    }
    merged.ok_or_else(|| SimError::Setup("empty run plan".into()))
}

/// Re-emit the stream events of a finished step (analyses that stream
/// while running: `.tran`, `.dc`, `.ac`).
fn replay_stream(
    s: &StreamFn,
    ds: &Dataset,
    sbuf: &mut Vec<f64>,
    cbuf: &mut Vec<num_complex::Complex64>,
) {
    use tspice_wave::dataset::{AnalysisKind, Columns};
    if !matches!(
        ds.analysis,
        AnalysisKind::Transient | AnalysisKind::DcSweep | AnalysisKind::Ac
    ) {
        return;
    }
    for run in &ds.runs {
        s(StreamEvent::Begin {
            analysis: ds.analysis,
            variables: &ds.variables,
            params: &run.params,
        });
        match &run.columns {
            Columns::Real(cols) => {
                let npts = cols.first().map_or(0, |c| c.len());
                for i in 0..npts {
                    sbuf.clear();
                    sbuf.extend(cols.iter().map(|c| c[i]));
                    s(StreamEvent::Point(sbuf));
                }
            }
            Columns::Complex(cols) => {
                let npts = cols.first().map_or(0, |c| c.len());
                for i in 0..npts {
                    cbuf.clear();
                    cbuf.extend(cols.iter().map(|c| c[i]));
                    s(StreamEvent::PointComplex(cbuf));
                }
            }
        }
    }
}

/// Simulate one step of a plan: the circuit's first analysis, with the step
/// parameters prepended to each run's parameters (`stepped`: the plan has
/// more than one step).
fn run_step(c: &FlatCircuit, sub: &SimOptions, stepped: bool) -> Result<Dataset, SimError> {
    let an = c
        .analyses
        .first()
        .ok_or_else(|| SimError::Setup("no analysis directive".into()))?;
    let mut ds = simulate(c, an, sub)?;
    // A stepped .op is an "Operating Point" plot whose first vector is
    // the innermost step value (LTspice; `temp` shows as `temperature`).
    if matches!(an, Analysis::Op)
        && let Some((name, v)) = c.step_params.first()
    {
        use tspice_wave::dataset::VarKind;
        // typed `param` / `temperature` in the .raw (oracle)
        let (name, kind) = if name.eq_ignore_ascii_case("temp") {
            ("temperature".to_string(), VarKind::Temperature)
        } else if c.stepped_sources.contains(name) {
            let current = c.elements.iter().any(|e| {
                e.name.eq_ignore_ascii_case(name)
                    && e.kind == tspice_netlist::circuit::ElementKind::CurrentSource
            });
            let kind = if current {
                VarKind::Current
            } else {
                VarKind::Voltage
            };
            (name.clone(), kind)
        } else {
            (name.clone(), VarKind::Param)
        };
        // A stepped model parameter `dd(n)` is the vector `n`, typed with the
        // model type (`d`, `npn`; oracle, coverage/directives/step_model).
        let model_step = name
            .strip_suffix(')')
            .and_then(|s| s.split_once('('))
            .and_then(|(m, p)| c.models.get(m).map(|md| (p.to_string(), md.kind.clone())));
        let name = match &model_step {
            Some((p, _)) => p.clone(),
            None => name,
        };
        ds.variables
            .insert(0, tspice_wave::dataset::Variable { name, kind });
        if let Some((_, mtype)) = model_step {
            let types: Vec<String> = std::iter::once(mtype.to_ascii_lowercase())
                .chain(
                    ds.variables[1..]
                        .iter()
                        .map(|v| v.kind.raw_type_name().to_string()),
                )
                .collect();
            ds.meta_set("VarTypes", types.join("\t"));
        }
        for r in ds.runs.iter_mut() {
            if let tspice_wave::dataset::Columns::Real(cols) = &mut r.columns {
                cols.insert(0, vec![*v]);
            }
        }
    }
    // A stepped single-frequency .ac/.noise uses the innermost step value
    // as its axis instead of the frequency (oracle, analysis/noise_step1).
    let single_point = match an {
        Analysis::Ac { sweep } | Analysis::Noise { sweep, .. } => sweep.points().len() == 1,
        _ => false,
    };
    if single_point
        && stepped
        && let Some((name, v)) = c.step_params.first()
        && let Some(axis) = ds.variables.first_mut()
    {
        axis.name = if name.eq_ignore_ascii_case("temp") {
            "temperature".to_string()
        } else {
            name.clone()
        };
        axis.kind = tspice_wave::dataset::VarKind::Param;
        for r in ds.runs.iter_mut() {
            match &mut r.columns {
                tspice_wave::dataset::Columns::Real(cols) => cols[0] = vec![*v],
                tspice_wave::dataset::Columns::Complex(cols) => {
                    cols[0] = vec![num_complex::Complex64::new(*v, 0.0)]
                }
            }
        }
    }
    for r in ds.runs.iter_mut() {
        let mut p = c.step_params.clone();
        p.append(&mut r.params);
        r.params = p;
    }
    Ok(ds)
}

/// Append step `k`'s runs to the merged dataset.
fn merge_step(merged: &mut Option<Dataset>, ds: Dataset, k: usize) -> Result<(), SimError> {
    match merged {
        None => *merged = Some(ds),
        Some(m) => {
            if m.variables != ds.variables {
                if m.analysis == tspice_wave::dataset::AnalysisKind::Noise {
                    merge_noise_vars(m, ds)?;
                    return Ok(());
                }
                return Err(SimError::Setup(
                    "stepped runs produced different variables".into(),
                ));
            }
            m.runs.extend(ds.runs);
            // later steps' OP reports, for the stepped log
            m.meta.extend(
                ds.meta
                    .into_iter()
                    .filter(|(key, _)| key == "OpMethod")
                    .map(|(key, v)| (format!("Step{k}.{key}"), v)),
            );
        }
    }
    Ok(())
}

/// Stepped `.noise` runs whose noise sources differ (a resistor with
/// `noise={p}` stepped between 0 and 1): the vector set is the union, the
/// first run's order with later devices inserted before `v(onoise)`, and a
/// device's vector is 0 in the runs where it has no noise (oracle:
/// coverage/models/res/res_noise_ipnoise lists v(R2) before v(R1)).
fn merge_noise_vars(m: &mut Dataset, ds: Dataset) -> Result<(), SimError> {
    use tspice_wave::dataset::Columns;
    let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    for v in &ds.variables {
        if !m.variables.iter().any(|x| same(&x.name, &v.name)) {
            let at = m
                .variables
                .iter()
                .position(|x| same(&x.name, "v(onoise)"))
                .unwrap_or(m.variables.len());
            m.variables.insert(at, v.clone());
            for r in &mut m.runs {
                match &mut r.columns {
                    Columns::Real(c) => {
                        let n = c.first().map_or(0, |c| c.len());
                        c.insert(at, vec![0.0; n]);
                    }
                    Columns::Complex(c) => {
                        let n = c.first().map_or(0, |c| c.len());
                        c.insert(at, vec![Default::default(); n]);
                    }
                }
            }
        }
    }
    for mut r in ds.runs {
        let Columns::Real(cols) = &mut r.columns else {
            return Err(SimError::Setup(
                "stepped runs produced different variables".into(),
            ));
        };
        let n = cols.first().map_or(0, |c| c.len());
        let mut out = Vec::with_capacity(m.variables.len());
        for v in &m.variables {
            match ds.variables.iter().position(|x| same(&x.name, &v.name)) {
                Some(i) => out.push(std::mem::take(&mut cols[i])),
                None => out.push(vec![0.0; n]),
            }
        }
        r.columns = Columns::Real(out);
        m.runs.push(r);
    }
    Ok(())
}

/// Operating point preceding a `.tran`/`.ac` (LTspice's `.op.raw`).
pub fn simulate_op(circuit: &FlatCircuit) -> Result<Dataset, SimError> {
    analysis::op_dataset(circuit)
}
