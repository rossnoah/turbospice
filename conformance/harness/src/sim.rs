//! The hook through which turbo-spice is run.
//!
//! The harness only needs [`Simulator::simulate`]: circuit in, datasets out.
//! Plugging in the real engine later is a one-liner, e.g.
//!
//! ```ignore
//! let sim = FnSimulator(|case: &Case| {
//!     let flat = tspice_netlist::elaborate_file(&case.circuit)?;
//!     let ds = tspice_sim::run(&flat)?;
//!     Ok(SimOutput { main: Some(ds), op: None, log: None, files: vec![] })
//! });
//! ```
//!
//! or, once the CLI exists, `CommandSimulator::new("tspice run {cir} --raw {raw}")`.

use crate::corpus::Case;
use std::path::PathBuf;
use std::process::Command;
use tspice_wave::dataset::Dataset;
use tspice_wave::raw;

/// What a simulator produced for one circuit.
#[derive(Debug, Clone, Default)]
pub struct SimOutput {
    /// The analysis result (the `.raw` equivalent).
    pub main: Option<Dataset>,
    /// The initial operating point (the `.op.raw` equivalent), if separate.
    pub op: Option<Dataset>,
    /// Log text (used for `.four` and `.step` information), if any.
    pub log: Option<String>,
    /// Other output files (`.wav`, `.fra_*.raw`, ...).
    pub files: Vec<PathBuf>,
    /// The simulator's own `.meas` results (`[run][statement]`), if it
    /// reports them; otherwise the harness measures `main` itself.
    pub meas: Option<Vec<Vec<tspice_wave::meas::MeasResult>>>,
}

#[derive(Debug, thiserror::Error)]
pub enum SimError {
    /// The simulator can't handle this circuit yet: the test is skipped.
    #[error("unsupported: {0}")]
    Unsupported(String),
    #[error("simulation failed: {0}")]
    Failed(String),
}

pub trait Simulator {
    fn name(&self) -> String;
    fn simulate(&self, case: &Case) -> Result<SimOutput, SimError>;
}

/// Wrap a closure as a simulator.
pub struct FnSimulator<F>(pub F);

impl<F: Fn(&Case) -> Result<SimOutput, SimError>> Simulator for FnSimulator<F> {
    fn name(&self) -> String {
        "fn".into()
    }
    fn simulate(&self, case: &Case) -> Result<SimOutput, SimError> {
        (self.0)(case)
    }
}

/// Returns LTspice's own golden output. Every test must pass exactly:
/// this validates the harness and the corpus.
pub struct GoldenEcho;

impl Simulator for GoldenEcho {
    fn name(&self) -> String {
        "golden-echo".into()
    }
    fn simulate(&self, case: &Case) -> Result<SimOutput, SimError> {
        case.golden().map_err(SimError::Failed)
    }
}

/// Not implemented yet: every test is skipped. The default until the engine lands.
pub struct Unavailable;

impl Simulator for Unavailable {
    fn name(&self) -> String {
        "unavailable".into()
    }
    fn simulate(&self, _case: &Case) -> Result<SimOutput, SimError> {
        Err(SimError::Unsupported("no simulator configured".into()))
    }
}

/// Runs an external command. The template's `{cir}` is replaced by the circuit
/// path and `{raw}`/`{log}` by output paths in a scratch directory; `{dir}` is
/// that directory. After the command, `<raw>`, `<raw stem>.op.raw` and `{log}`
/// are read back.
pub struct CommandSimulator {
    pub template: String,
    pub work: PathBuf,
}

impl CommandSimulator {
    pub fn new(template: &str, work: PathBuf) -> CommandSimulator {
        CommandSimulator {
            template: template.to_string(),
            work,
        }
    }
}

impl Simulator for CommandSimulator {
    fn name(&self) -> String {
        format!("cmd: {}", self.template)
    }
    fn simulate(&self, case: &Case) -> Result<SimOutput, SimError> {
        let dir = self.work.join(&case.rel);
        std::fs::create_dir_all(&dir).map_err(|e| SimError::Failed(e.to_string()))?;
        let stem = case.stem();
        let rawp = dir.join(format!("{stem}.raw"));
        let opp = dir.join(format!("{stem}.op.raw"));
        let logp = dir.join(format!("{stem}.log"));
        for p in [&rawp, &opp, &logp] {
            let _ = std::fs::remove_file(p);
        }
        let cmd = self
            .template
            .replace("{cir}", &case.circuit.to_string_lossy())
            .replace("{raw}", &rawp.to_string_lossy())
            .replace("{log}", &logp.to_string_lossy())
            .replace("{dir}", &dir.to_string_lossy());
        let out = Command::new("sh")
            .arg("-c")
            .arg(&cmd)
            .output()
            .map_err(|e| SimError::Failed(e.to_string()))?;
        if !out.status.success() {
            let msg = String::from_utf8_lossy(&out.stderr)
                .lines()
                .last()
                .unwrap_or("")
                .to_string();
            return Err(if out.status.code() == Some(2) {
                SimError::Unsupported(msg)
            } else {
                SimError::Failed(format!("exit {:?}: {msg}", out.status.code()))
            });
        }
        let log = std::fs::read_to_string(&logp).ok();
        let read = |p: &PathBuf| -> Result<Option<Dataset>, SimError> {
            if !p.exists() {
                return Ok(None);
            }
            let mut ds = raw::read_raw_file(p)
                .map_err(|e| SimError::Failed(e.to_string()))?
                .dataset;
            if let Some(l) = &log {
                raw::apply_log_steps(&mut ds, l);
            }
            Ok(Some(ds))
        };
        let files = std::fs::read_dir(&dir)
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.path())
                    .filter(|p| {
                        p.file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n.starts_with(&format!("{stem}.")))
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(SimOutput {
            main: read(&rawp)?,
            op: read(&opp)?,
            log,
            files,
            meas: None,
        })
    }
}

/// Runs each circuit through `tspice-session`'s full pipeline (parse,
/// elaborate, simulate, `.meas`, LTspice-style output files written under
/// `work/<rel>/`). This is how `tspice run` behaves.
pub struct SessionSimulator {
    pub work: PathBuf,
    pub timeout_s: f64,
    pub config: tspice_session::SessionConfig,
    library: tspice_session::SymbolLibrary,
}

impl SessionSimulator {
    pub fn new(work: PathBuf) -> SessionSimulator {
        let config = tspice_session::SessionConfig::builtin_only();
        let library = config.symbol_library();
        SessionSimulator {
            work,
            timeout_s: 60.0,
            config,
            library,
        }
    }
}

impl Simulator for SessionSimulator {
    fn name(&self) -> String {
        "tspice-session".into()
    }
    fn simulate(&self, case: &Case) -> Result<SimOutput, SimError> {
        use tspice_session::RunStatus;
        let dir = self.work.join(&case.rel);
        let opts = tspice_session::RunOptions {
            out_dir: dir.parent().map(PathBuf::from),
            timeout_s: Some(self.timeout_s),
            native_store: false,
            ..Default::default()
        };
        let out = tspice_session::pipeline::run(
            &case.circuit,
            None,
            &self.config,
            &self.library,
            &opts,
            &tspice_session::RunControl::default(),
        );
        let msg = || {
            out.summary.error.clone().unwrap_or_else(|| {
                out.summary
                    .diagnostics
                    .iter()
                    .find(|d| d.is_error())
                    .map(|d| d.render())
                    .unwrap_or_default()
            })
        };
        match out.summary.status {
            RunStatus::Ok => Ok(SimOutput {
                main: out.main,
                op: out.op,
                log: Some(out.log),
                files: out.summary.files.extra.clone(),
                meas: out.meas.as_ref().map(|m| m.results.clone()),
            }),
            RunStatus::Unsupported => Err(SimError::Unsupported(msg())),
            RunStatus::Invalid => Err(SimError::Unsupported(format!("elaboration: {}", msg()))),
            RunStatus::Failed => Err(SimError::Failed(msg())),
            RunStatus::Cancelled => Err(SimError::Failed(format!(
                "timed out after {} s",
                self.timeout_s
            ))),
        }
    }
}
