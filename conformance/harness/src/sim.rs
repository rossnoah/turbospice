//! The hook through which turbo-spice is run.
//!
//! The harness only needs [`Simulator::simulate`]: circuit in, datasets out.
//! Plugging in the real engine later is a one-liner, e.g.
//!
//! ```ignore
//! let sim = FnSimulator(|case: &Case| {
//!     let flat = tspice_netlist::elaborate_file(&case.circuit)?;
//!     let ds = tspice_sim::run(&flat)?;
//!     Ok(SimOutput { main: Some(ds), op: None, log: None })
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
        Ok(SimOutput {
            main: read(&rawp)?,
            op: read(&opp)?,
            log,
        })
    }
}
