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
pub mod engine;
pub mod expr;
pub mod netparams;
pub mod output;
pub mod state;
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
    let mut merged: Option<Dataset> = None;
    let n = circuits.len().max(1);
    for (k, c) in circuits.iter().enumerate() {
        let an = c
            .analyses
            .first()
            .ok_or_else(|| SimError::Setup("no analysis directive".into()))?;
        let sub = SimOptions {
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
        };
        let mut ds = simulate(c, an, &sub)?;
        // A stepped .op is an "Operating Point" plot whose first vector is
        // the innermost step value (LTspice; `temp` shows as `temperature`).
        if matches!(an, Analysis::Op)
            && let Some((name, v)) = c.step_params.first()
        {
            let name = if name.eq_ignore_ascii_case("temp") {
                "temperature".to_string()
            } else {
                name.clone()
            };
            ds.variables.insert(
                0,
                tspice_wave::dataset::Variable {
                    name,
                    kind: tspice_wave::dataset::VarKind::Other,
                },
            );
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
            && circuits.len() > 1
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
        match &mut merged {
            None => merged = Some(ds),
            Some(m) => {
                if m.variables != ds.variables {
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
    }
    merged.ok_or_else(|| SimError::Setup("empty run plan".into()))
}

/// Operating point preceding a `.tran`/`.ac` (LTspice's `.op.raw`).
pub fn simulate_op(circuit: &FlatCircuit) -> Result<Dataset, SimError> {
    analysis::op_dataset(circuit)
}
