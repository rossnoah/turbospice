//! In-process simulation through `tspice-session`'s run pipeline:
//! schematic/netlist → netlist → elaborate → simulate → `.raw`/`.op.raw`/
//! `.log` next to the input.
//!
//! One job per document (keyed by its path), so several documents can
//! simulate at once. `sim_run` blocks its (worker) thread until the run ends;
//! `sim_progress`, `sim_pause` and `sim_stop` can be called meanwhile from
//! other threads (the Tauri command pool, or the dev RPC helper's request
//! threads). Calls without a `path` act on every running job.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use tspice_session::pipeline::{
    self, MeasValue, ProgressDetail, RunControl, RunOptions, RunStatus,
};
use tspice_session::prep::SaveDefaults;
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
    /// Which analysis directive to run when there are several.
    #[serde(default)]
    analysis: Option<String>,
    /// Default directives from the Simulation settings (the netlist wins).
    #[serde(default)]
    default_lines: Vec<String>,
    /// `.save` defaults from the Simulation settings.
    #[serde(default)]
    save_defaults: Option<SaveDefaults>,
    /// Write the `.raw` in ASCII (Compression settings).
    #[serde(default)]
    ascii: bool,
    /// Output folder instead of the input's folder.
    #[serde(default)]
    out_dir: Option<String>,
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
    /// Analysis directives in the netlist (several: the app asks which).
    pub analyses: Vec<String>,
    pub selected_analysis: Option<String>,
    /// Where a stopped run got to (its results up to there are kept).
    pub stopped_at: Option<f64>,
    pub measurements: Vec<MeasValue>,
    /// The netlist that was simulated (for schematics: the generated one).
    pub netlist_path: Option<String>,
}

#[derive(Serialize, Default, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ProgressInfo {
    pub running: bool,
    pub path: Option<String>,
    pub fraction: f64,
    pub x: f64,
    /// End of the analysis axis (`tstop`, ...), when known.
    pub x_end: Option<f64>,
    pub step: usize,
    pub steps: usize,
    pub paused: bool,
    /// Wall time, not counting time spent paused.
    pub elapsed_ms: f64,
    /// Number of running jobs.
    pub jobs: usize,
    // Older field name kept for existing callers.
    #[serde(rename = "elapsed_ms")]
    pub elapsed_ms_legacy: f64,
}

struct Job {
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
    started: Instant,
    /// Time spent paused (closed intervals) and the start of the open one.
    paused_total: f64,
    paused_since: Option<Instant>,
    detail: Arc<Mutex<ProgressDetail>>,
}

impl Job {
    fn active_ms(&self) -> f64 {
        let open = self
            .paused_since
            .map_or(0.0, |t| t.elapsed().as_secs_f64() * 1000.0);
        (self.started.elapsed().as_secs_f64() * 1000.0 - self.paused_total - open).max(0.0)
    }
}

static JOBS: Mutex<Option<HashMap<String, Job>>> = Mutex::new(None);

/// Watches runs from outside the job table. The browser build has no
/// threads: `sim_run` blocks its Web Worker, so `sim_progress`, `sim_stop`
/// and `sim_pause` can't reach it as calls. Instead the host is handed the
/// run's flags (and sets them between solver steps) and pushed its progress.
pub struct RunObserver {
    /// A run started: its cancel and pause flags.
    pub start: fn(cancel: &AtomicBool, pause: &AtomicBool),
    /// Progress of the running simulation (called every solver step).
    pub progress: fn(&ProgressDetail),
}

static OBSERVER: std::sync::OnceLock<RunObserver> = std::sync::OnceLock::new();

/// Install the [`RunObserver`] (once per process).
pub fn set_observer(o: RunObserver) {
    let _ = OBSERVER.set(o);
}

/// The engine summary of each document's last finished run (by job key),
/// for agents attached to the app.
static LAST: Mutex<Option<HashMap<String, tspice_session::RunSummary>>> = Mutex::new(None);

/// The engine summary of the last finished run of `path` in this process.
pub fn last_summary(path: &Path) -> Option<tspice_session::RunSummary> {
    let k = key(&path.to_string_lossy());
    LAST.lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()?
        .get(&k)
        .cloned()
}

/// Progress of the running simulation of `path` (None when it isn't running).
pub fn running(path: &Path) -> Option<ProgressInfo> {
    let p = progress(JobArgs {
        path: Some(path.to_string_lossy().into_owned()),
    });
    p.running.then_some(p)
}

/// Stop the simulation of `path`; true if one was running.
pub fn stop_path(path: &Path) -> bool {
    stop(JobArgs {
        path: Some(path.to_string_lossy().into_owned()),
    })
}

/// The session configuration for the app's library settings (`LibArgs` JSON).
pub fn config_for(lib: &serde_json::Value) -> SessionConfig {
    session_config(&serde_json::from_value(lib.clone()).unwrap_or_default())
}

fn with_jobs<R>(f: impl FnOnce(&mut HashMap<String, Job>) -> R) -> R {
    let mut g = JOBS.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(HashMap::new))
}

/// The job key of a document path (absolute, so the same file always maps
/// to the same job).
fn key(path: &str) -> String {
    std::path::absolute(path)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| path.to_string())
}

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
    let pause = Arc::new(AtomicBool::new(false));
    let detail = Arc::new(Mutex::new(ProgressDetail::default()));
    let k = key(&a.path);
    with_jobs(|jobs| {
        if jobs.contains_key(&k) {
            return Err(format!("{} is already simulating", a.path));
        }
        jobs.insert(
            k.clone(),
            Job {
                cancel: cancel.clone(),
                pause: pause.clone(),
                started: Instant::now(),
                paused_total: 0.0,
                paused_since: None,
                detail: detail.clone(),
            },
        );
        Ok(())
    })?;
    struct Clear(String);
    impl Drop for Clear {
        fn drop(&mut self) {
            with_jobs(|j| j.remove(&self.0));
        }
    }
    let _clear = Clear(k);
    let t0 = Instant::now();
    let config = session_config(&a.lib);
    let library = config.symbol_library();
    library.set_overlays(a.overlays.iter().map(|(p, t)| (Path::new(p), t.clone())));
    if let Some(o) = OBSERVER.get() {
        (o.start)(&cancel, &pause);
    }
    let d = detail.clone();
    let ctl = RunControl {
        cancel: Some(cancel),
        pause: Some(pause),
        detail: Some(Arc::new(move |p: ProgressDetail| {
            if let Some(o) = OBSERVER.get() {
                (o.progress)(&p);
            }
            if let Ok(mut g) = d.lock() {
                *g = p;
            }
        })),
        ..Default::default()
    };
    let input = Path::new(&a.path);
    let opts = RunOptions {
        ascii: a.ascii,
        out_dir: a
            .out_dir
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from),
        analysis: a.analysis.clone(),
        default_lines: a.default_lines.clone(),
        save_defaults: a.save_defaults,
        ..Default::default()
    };
    let out = pipeline::run(input, a.text.as_deref(), &config, &library, &opts, &ctl);
    LAST.lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(HashMap::new)
        .insert(key(&a.path), out.summary.clone());
    let s = out.summary;
    let netlist_path = s
        .files
        .net
        .as_ref()
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|| Some(a.path.clone()));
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
        analyses: s.analyses,
        selected_analysis: s.selected_analysis,
        stopped_at: s.stopped_at,
        measurements: s.measurements,
        netlist_path,
    })
}

#[derive(Deserialize, Default)]
pub(crate) struct JobArgs {
    #[serde(default)]
    path: Option<String>,
}

fn info(path: &str, j: &Job, jobs: usize) -> ProgressInfo {
    let d = *j.detail.lock().unwrap_or_else(|e| e.into_inner());
    let ms = j.active_ms();
    ProgressInfo {
        running: true,
        path: Some(path.to_string()),
        fraction: d.fraction,
        x: d.x,
        x_end: d.x_end,
        step: d.step,
        steps: d.steps,
        paused: j.pause.load(Ordering::Relaxed),
        elapsed_ms: ms,
        jobs,
        elapsed_ms_legacy: ms,
    }
}

/// Progress of the job for `path` (or of the most recently started job).
pub(crate) fn progress(a: JobArgs) -> ProgressInfo {
    with_jobs(|jobs| {
        let n = jobs.len();
        let pick = match a.path.as_deref() {
            Some(p) => {
                let k = key(p);
                jobs.get_key_value(&k)
            }
            None => jobs.iter().max_by_key(|(_, j)| j.started),
        };
        match pick {
            Some((p, j)) => info(p, j, n),
            None => ProgressInfo {
                jobs: n,
                ..Default::default()
            },
        }
    })
}

/// Every running job.
pub(crate) fn jobs() -> Vec<ProgressInfo> {
    with_jobs(|jobs| {
        let n = jobs.len();
        jobs.iter().map(|(p, j)| info(p, j, n)).collect()
    })
}

/// Ask the job for `path` (or every job) to stop; true if one was running.
pub(crate) fn stop(a: JobArgs) -> bool {
    with_jobs(|jobs| {
        let mut any = false;
        let want = a.path.as_deref().map(key);
        for (p, j) in jobs.iter() {
            if want.as_ref().is_none_or(|w| w == p) {
                j.cancel.store(true, Ordering::SeqCst);
                any = true;
            }
        }
        any
    })
}

#[derive(Deserialize)]
pub(crate) struct PauseArgs {
    #[serde(default)]
    path: Option<String>,
    paused: bool,
}

/// Pause or resume the job for `path` (or every job); true if one was running.
pub(crate) fn pause(a: PauseArgs) -> bool {
    with_jobs(|jobs| {
        let mut any = false;
        let want = a.path.as_deref().map(key);
        for (p, j) in jobs.iter_mut() {
            if want.as_ref().is_some_and(|w| w != p) {
                continue;
            }
            any = true;
            let was = j.pause.swap(a.paused, Ordering::SeqCst);
            match (was, a.paused) {
                (false, true) => j.paused_since = Some(Instant::now()),
                (true, false) => {
                    if let Some(t) = j.paused_since.take() {
                        j.paused_total += t.elapsed().as_secs_f64() * 1000.0;
                    }
                }
                _ => {}
            }
        }
        any
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListingArgs {
    path: String,
    text: Option<String>,
    #[serde(flatten)]
    lib: LibArgs,
}

#[derive(Serialize)]
pub(crate) struct ListingResult {
    text: String,
    diagnostics: Vec<Diagnostic>,
}

/// The expanded (flattened) listing of a schematic or netlist.
pub(crate) fn expanded_listing(a: ListingArgs) -> Result<ListingResult, String> {
    let config = session_config(&a.lib);
    let library = config.symbol_library();
    let (text, diagnostics) =
        pipeline::expanded_listing(Path::new(&a.path), a.text.as_deref(), &config, &library)
            .map_err(|e| format!("{}: {e}", a.path))?;
    Ok(ListingResult { text, diagnostics })
}

#[derive(Deserialize)]
pub(crate) struct LiveArgs {
    path: String,
    #[serde(default)]
    have: Vec<usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LiveRun {
    params: Vec<(String, f64)>,
    start: usize,
    points: usize,
    re: Vec<Vec<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    im: Option<Vec<Vec<f64>>>,
}

#[derive(Serialize)]
pub(crate) struct LiveVar {
    name: String,
    kind: &'static str,
}

#[derive(Serialize)]
pub(crate) struct LiveJson {
    analysis: &'static str,
    complex: bool,
    variables: Vec<LiveVar>,
    runs: Vec<LiveRun>,
}

/// New points of the running simulation of `path` as JSON (marching
/// waveforms in the browser dev bridge; the desktop app uses the binary
/// `wave_live` command).
pub(crate) fn live(a: LiveArgs) -> Result<LiveJson, String> {
    use tspice_wave::dataset::{AnalysisKind, VarKind};
    use tspice_wave::store::StoreReader;
    let store = crate::store_path_for(Path::new(&a.path));
    let r = StoreReader::open(&store).map_err(|e| e.to_string())?;
    let complex = r.is_complex();
    let nv = r.variables().len();
    let analysis = match r.analysis() {
        AnalysisKind::Operating => "op",
        AnalysisKind::Transient => "tran",
        AnalysisKind::Ac => "ac",
        AnalysisKind::DcSweep => "dc",
        AnalysisKind::Noise => "noise",
        AnalysisKind::TransferFunction => "tf",
    };
    let variables = r
        .variables()
        .iter()
        .map(|v| LiveVar {
            name: v.name.clone(),
            kind: match v.kind {
                VarKind::Time => "time",
                VarKind::Frequency => "frequency",
                VarKind::Voltage => "voltage",
                VarKind::DeviceCurrent | VarKind::SubcktCurrent => "device_current",
                VarKind::Current => "current",
                _ => "other",
            },
        })
        .collect();
    let runs = r
        .runs()
        .iter()
        .enumerate()
        .map(|(i, run)| {
            let start = a.have.get(i).copied().unwrap_or(0).min(run.len);
            let end = run.len;
            let (re, im) = if complex {
                let cols: Vec<_> = (0..nv).map(|v| r.read_column_complex(i, v)).collect();
                (
                    cols.iter()
                        .map(|c| c[start..end].iter().map(|z| z.re).collect())
                        .collect(),
                    Some(
                        cols.iter()
                            .map(|c| c[start..end].iter().map(|z| z.im).collect())
                            .collect(),
                    ),
                )
            } else {
                (
                    (0..nv).map(|v| r.read_range(i, v, start, end)).collect(),
                    None,
                )
            };
            LiveRun {
                params: run.params.clone(),
                start,
                points: end - start,
                re,
                im,
            }
        })
        .collect();
    Ok(LiveJson {
        analysis,
        complex,
        variables,
        runs,
    })
}

#[derive(Deserialize)]
pub(crate) struct MeasArgs {
    /// Results file (`.raw`/`.tsw`).
    raw: String,
    /// Text holding `.meas` statements (other lines are ignored).
    script: String,
}

#[derive(Serialize)]
pub(crate) struct MeasResult {
    log: String,
    measurements: Vec<MeasValue>,
}

/// Evaluate `.meas` statements against existing results ("Run .meas file").
pub(crate) fn meas_run(a: MeasArgs) -> Result<MeasResult, String> {
    let ds = crate::read_waveform(Path::new(&a.raw))?;
    let report = tspice_wave::meas::measure_netlist(&a.script, &ds, &[]);
    Ok(MeasResult {
        log: report.log_text(),
        measurements: tspice_session::pipeline::meas_values(&report),
    })
}
