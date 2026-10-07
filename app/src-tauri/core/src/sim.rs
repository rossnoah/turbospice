//! In-process simulation through `tspice-session`'s run pipeline:
//! schematic/netlist → netlist → elaborate → simulate → `.raw`/`.op.raw`/
//! `.log` next to the input.
//!
//! One job at a time. `sim_run` blocks its (worker) thread until the run
//! ends; `sim_progress` and `sim_stop` can be called meanwhile from other
//! threads (the Tauri command pool, or the dev RPC helper's request threads).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use tspice_session::pipeline::{self, RunControl, RunOptions, RunStatus};
use tspice_session::{Diagnostic, SessionConfig};

use crate::LibArgs;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RunArgs {
    path: String,
    /// Current document text (unsaved edits); read from `path` when absent.
    text: Option<String>,
    /// Unsaved contents of other open documents (`path → text`): block
    /// sheets and symbols are netlisted from these instead of the disk.
    #[serde(default)]
    overlays: std::collections::HashMap<String, String>,
    #[serde(flatten)]
    lib: LibArgs,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RunResult {
    pub ok: bool,
    pub status: RunStatus,
    pub error: Option<String>,
    pub analysis: Option<String>,
    pub raw_path: Option<String>,
    pub op_raw_path: Option<String>,
    pub log_path: Option<String>,
    pub log: String,
    pub diagnostics: Vec<Diagnostic>,
    pub elapsed_ms: f64,
    pub steps: usize,
    pub points: usize,
}

#[derive(Serialize, Default, Clone, Copy)]
pub struct ProgressInfo {
    pub running: bool,
    pub fraction: f64,
    pub x: f64,
    pub elapsed_ms: f64,
}

struct Job {
    cancel: Arc<AtomicBool>,
    started: Instant,
    progress: Arc<Mutex<(f64, f64)>>,
}

static JOB: Mutex<Option<Job>> = Mutex::new(None);

pub(crate) fn session_config(lib: &LibArgs) -> SessionConfig {
    let mut c = SessionConfig::discover();
    if let Some(b) = crate::bundled_sym_dir() {
        c.builtin_sym = Some(b);
    }
    c.ltspice_lib = lib
        .lib_root
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.join("sym").is_dir() || p.join("cmp").is_dir());
    c.symbol_paths = lib.search_paths.iter().map(PathBuf::from).collect();
    c
}

fn path_str(p: &Option<PathBuf>) -> Option<String> {
    p.as_ref()
        .filter(|p| p.exists())
        .map(|p| p.to_string_lossy().into_owned())
}

pub(crate) fn run(a: RunArgs) -> Result<RunResult, String> {
    let cancel = Arc::new(AtomicBool::new(false));
    let progress = Arc::new(Mutex::new((0.0, 0.0)));
    {
        let mut g = JOB.lock().map_err(|e| e.to_string())?;
        if g.is_some() {
            return Err("a simulation is already running".into());
        }
        *g = Some(Job {
            cancel: cancel.clone(),
            started: Instant::now(),
            progress: progress.clone(),
        });
    }
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            if let Ok(mut g) = JOB.lock() {
                *g = None;
            }
        }
    }
    let _clear = Clear;
    let t0 = Instant::now();
    let config = session_config(&a.lib);
    let library = config.symbol_library();
    library.set_overlays(a.overlays.iter().map(|(p, t)| (Path::new(p), t.clone())));
    let p = progress.clone();
    let ctl = RunControl {
        progress: Some(Arc::new(move |pr: tspice_sim::Progress| {
            if let Ok(mut g) = p.lock() {
                *g = (pr.fraction, pr.x);
            }
        })),
        cancel: Some(cancel),
    };
    let input = Path::new(&a.path);
    let out = pipeline::run(
        input,
        a.text.as_deref(),
        &config,
        &library,
        &RunOptions::default(),
        &ctl,
    );
    let s = out.summary;
    Ok(RunResult {
        ok: s.status == RunStatus::Ok,
        status: s.status,
        error: s.error,
        analysis: s.analysis,
        raw_path: path_str(&s.files.raw),
        op_raw_path: path_str(&s.files.op_raw),
        log_path: path_str(&s.files.log),
        log: out.log,
        diagnostics: s.diagnostics,
        elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
        steps: s.steps,
        points: s.points,
    })
}

pub(crate) fn progress() -> ProgressInfo {
    let g = JOB.lock().unwrap_or_else(|e| e.into_inner());
    match g.as_ref() {
        Some(j) => {
            let (fraction, x) = *j.progress.lock().unwrap_or_else(|e| e.into_inner());
            ProgressInfo {
                running: true,
                fraction,
                x,
                elapsed_ms: j.started.elapsed().as_secs_f64() * 1000.0,
            }
        }
        None => ProgressInfo::default(),
    }
}

/// Ask the running job to stop; true if one was running.
pub(crate) fn stop() -> bool {
    let g = JOB.lock().unwrap_or_else(|e| e.into_inner());
    match g.as_ref() {
        Some(j) => {
            j.cancel.store(true, Ordering::SeqCst);
            true
        }
        None => false,
    }
}
