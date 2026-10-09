//! The run pipeline: schematic → netlist → parse/elaborate → simulate →
//! LTspice-style output files (`.net`, `.raw`, `.op.raw`, `.log`, `.db`) plus
//! the native results store (`.tsw`).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use serde::{Deserialize, Serialize};
use tspice_netlist::circuit::{Analysis, FlatCircuit};
use tspice_netlist::kicad::{self, Dialect};
use tspice_schematic::Schematic;
use tspice_schematic::library::SymbolLibrary;
use tspice_schematic::netlist::{NetlistOptions, netlist as netlist_schematic};
use tspice_wave::cfmt;
use tspice_wave::dataset::Dataset;
use tspice_wave::meas::{self, MeasReport};
use tspice_wave::raw::{self, RawFormat, RawWriteOptions};

use crate::config::SessionConfig;
use crate::diag::{self, Diagnostic, Severity};

/// What a file is, by extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum FileKind {
    Schematic,
    Netlist,
    Results,
    Symbol,
}

impl FileKind {
    pub fn of(path: &Path) -> Option<FileKind> {
        let name = path.file_name()?.to_string_lossy().to_ascii_lowercase();
        let ext = name.rsplit('.').next().unwrap_or("");
        Some(match ext {
            "asc" => FileKind::Schematic,
            "cir" | "net" | "sp" | "spi" | "spice" | "ckt" | "lib" | "sub" | "inc" | "mod" => {
                FileKind::Netlist
            }
            "raw" | "tsw" => FileKind::Results,
            "asy" => FileKind::Symbol,
            _ => return None,
        })
    }
}

/// Settings for one run.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct RunOptions {
    /// Write the `.raw` file in ASCII instead of binary.
    pub ascii: bool,
    /// Output directory (default: next to the input, like LTspice).
    pub out_dir: Option<PathBuf>,
    /// Write output files at all (`false`: in-memory results only).
    pub write_files: bool,
    /// Also write the native results store (`<name>.tsw`).
    pub native_store: bool,
    /// Cancel the simulation after this many seconds.
    pub timeout_s: Option<f64>,
    /// Which analysis to run when the netlist has several: a directive line
    /// as written (`.ac dec 10 1 1meg`) or a kind (`.ac`). `None` runs the
    /// first, like LTspice in batch mode.
    pub analysis: Option<String>,
    /// Default directives from the front end's settings (`.options
    /// method=gear reltol=1e-4`, `.save ...`). The netlist overrides them:
    /// options it sets itself and a `.save` of its own win.
    pub default_lines: Vec<String>,
    /// Which vectors to save when the netlist has no `.save`.
    pub save_defaults: Option<crate::prep::SaveDefaults>,
}

impl Default for RunOptions {
    fn default() -> Self {
        RunOptions {
            ascii: false,
            out_dir: None,
            write_files: true,
            native_store: true,
            timeout_s: None,
            analysis: None,
            default_lines: Vec::new(),
            save_defaults: None,
        }
    }
}

/// Progress callback and cancellation flag for a run.
#[derive(Clone, Default)]
pub struct RunControl {
    pub progress: Option<tspice_sim::ProgressFn>,
    pub cancel: Option<Arc<AtomicBool>>,
    /// While set, the simulation waits at the next accepted point (Pause).
    /// Clearing it resumes exactly where it stopped; cancelling also ends a
    /// pause.
    pub pause: Option<Arc<AtomicBool>>,
    /// Progress with the `.step` position, called alongside `progress`.
    pub detail: Option<ProgressDetailFn>,
}

/// Progress of a run including its place in a `.step` plan.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ProgressDetail {
    /// Fraction of the whole run (all steps) in [0, 1].
    pub fraction: f64,
    /// Independent variable of the current step (time, frequency, sweep value).
    pub x: f64,
    /// End of the current analysis's axis (`tstop`, last frequency), when known.
    pub x_end: Option<f64>,
    /// 1-based `.step` point being simulated.
    pub step: usize,
    /// Number of `.step` points (1 when not stepped).
    pub steps: usize,
}

pub type ProgressDetailFn = Arc<dyn Fn(ProgressDetail) + Send + Sync>;

/// Block while `pause` is set (and the run isn't cancelled).
fn wait_while_paused(pause: &AtomicBool, cancel: &AtomicBool) {
    use std::sync::atomic::Ordering;
    while pause.load(Ordering::Relaxed) && !cancel.load(Ordering::Relaxed) {
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
}

/// Collects streamed points in memory, so a cancelled run still has the data
/// it computed (used when no live store is written).
#[derive(Default)]
struct Collector {
    analysis: Option<tspice_wave::dataset::AnalysisKind>,
    variables: Vec<tspice_wave::dataset::Variable>,
    runs: Vec<tspice_wave::dataset::Run>,
    broken: bool,
}

impl Collector {
    fn on_event(&mut self, ev: tspice_sim::StreamEvent<'_>) {
        use tspice_sim::StreamEvent;
        use tspice_wave::dataset::{Columns, Run};
        if self.broken {
            return;
        }
        match ev {
            StreamEvent::Begin {
                analysis,
                variables,
                params,
            } => {
                if self.analysis.is_none() {
                    self.analysis = Some(analysis);
                    self.variables = variables.to_vec();
                } else if self.variables != variables {
                    self.broken = true;
                    return;
                }
                let n = variables.len();
                let columns = if analysis == tspice_wave::dataset::AnalysisKind::Ac {
                    Columns::Complex(vec![Vec::new(); n])
                } else {
                    Columns::Real(vec![Vec::new(); n])
                };
                self.runs.push(Run {
                    params: params.to_vec(),
                    columns,
                    digital: Vec::new(),
                });
            }
            StreamEvent::Point(v) => {
                if let Some(Run {
                    columns: Columns::Real(c),
                    ..
                }) = self.runs.last_mut()
                    && c.len() == v.len()
                {
                    for (col, x) in c.iter_mut().zip(v) {
                        col.push(*x);
                    }
                }
            }
            StreamEvent::PointComplex(v) => {
                if let Some(Run {
                    columns: Columns::Complex(c),
                    ..
                }) = self.runs.last_mut()
                    && c.len() == v.len()
                {
                    for (col, x) in c.iter_mut().zip(v) {
                        col.push(*x);
                    }
                }
            }
        }
    }

    fn dataset(&mut self, title: &str) -> Option<Dataset> {
        let analysis = self.analysis?;
        let runs: Vec<_> = std::mem::take(&mut self.runs)
            .into_iter()
            .filter(|r| !r.is_empty())
            .collect();
        if self.broken || runs.is_empty() {
            return None;
        }
        Some(Dataset {
            title: title.to_string(),
            analysis,
            variables: std::mem::take(&mut self.variables),
            runs,
            meta: Vec::new(),
        })
    }
}

/// Output file locations (only files that were written).
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct OutputFiles {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op_raw: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub db: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<PathBuf>,
    /// Other outputs (`.wave` files, `.fra` results, state files).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<PathBuf>,
}

/// Wall-clock time of each stage, in milliseconds.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Timing {
    pub netlist_ms: f64,
    /// Parse + elaborate.
    pub elaborate_ms: f64,
    pub simulate_ms: f64,
    /// `.meas` and `.four` evaluation.
    pub meas_ms: f64,
    pub write_ms: f64,
    pub total_ms: f64,
}

pub use crate::measure::{MeasValue, meas_values};

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RunStatus {
    Ok,
    /// Netlist/elaboration errors: nothing was simulated.
    Invalid,
    /// The simulator failed (convergence, singular matrix, ...).
    Failed,
    /// The simulator does not support something in the circuit.
    Unsupported,
    Cancelled,
}

/// Serializable summary of a run.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RunSummary {
    pub input: PathBuf,
    pub status: RunStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// LTspice plot name (`Transient Analysis`, ...).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analysis: Option<String>,
    pub steps: usize,
    /// Total points over all steps.
    pub points: usize,
    pub variables: usize,
    /// `.raw` data precision: `double` with `.options numdgt>6` (or complex data), else `single`.
    pub precision: String,
    pub timing: Timing,
    pub measurements: Vec<MeasValue>,
    pub diagnostics: Vec<Diagnostic>,
    pub files: OutputFiles,
    /// Analysis directives found in the netlist, in order (the app offers a
    /// choice when there are several).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub analyses: Vec<String>,
    /// The analysis directive that was simulated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_analysis: Option<String>,
    /// For a stopped run: the axis value reached (results up to it are kept).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped_at: Option<f64>,
}

impl RunSummary {
    pub fn ok(&self) -> bool {
        self.status == RunStatus::Ok
    }
}

/// Everything a run produced.
#[derive(Debug, Clone)]
pub struct RunOutput {
    pub summary: RunSummary,
    /// The netlist that was simulated.
    pub netlist: Option<String>,
    pub main: Option<Dataset>,
    /// Initial operating point (`.op.raw`) of a `.tran`/`.ac`.
    pub op: Option<Dataset>,
    pub meas: Option<MeasReport>,
    /// `.log` text.
    pub log: String,
}

/// Base output path (`<dir>/<stem>`) for an input file.
pub fn output_base(input: &Path, out_dir: Option<&Path>) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "circuit".into());
    let dir = out_dir
        .map(Path::to_path_buf)
        .or_else(|| input.parent().map(Path::to_path_buf))
        .unwrap_or_default();
    dir.join(stem)
}

fn with_ext(base: &Path, ext: &str) -> PathBuf {
    let mut s = base.as_os_str().to_owned();
    s.push(".");
    s.push(ext);
    PathBuf::from(s)
}

/// The native results store a run of `input` writes (`<base>.tsw`). While the
/// simulation runs it grows point by point, so readers can follow it with
/// `tspice_wave::store::StoreReader::refresh` (marching waveforms).
pub fn store_path_for(input: &Path, out_dir: Option<&Path>) -> PathBuf {
    let input = std::path::absolute(input).unwrap_or_else(|_| input.to_path_buf());
    with_ext(&output_base(&input, out_dir), "tsw")
}

/// Writes the simulator's streamed points to the store as they arrive,
/// flushing at most every [`LiveStore::FLUSH`] so readers see recent data.
struct LiveStore {
    path: PathBuf,
    writer: Option<tspice_wave::store::StoreWriter>,
    variables: Vec<tspice_wave::dataset::Variable>,
    pacer: FlushPacer,
    failed: bool,
}

/// When [`LiveStore`] flushes: at most every [`FlushPacer::FLUSH`], reading
/// the clock only every `every` points. Reading it on every point costs more
/// than storing a small point, but a fixed stride would hold back the live
/// view of a slow simulation (32 points of 100 ms each: 3.2 s between
/// updates), so the stride follows the measured time per point: the clock is
/// read about every [`FlushPacer::CHECK`], and on every point once a point
/// takes that long.
struct FlushPacer {
    /// Points between clock reads.
    every: u32,
    /// Points since the clock was last read.
    since: u32,
    last_check: Instant,
    last_flush: Instant,
}

impl FlushPacer {
    const FLUSH: std::time::Duration = std::time::Duration::from_millis(50);
    /// Target time between clock reads.
    const CHECK: std::time::Duration = std::time::Duration::from_millis(5);
    /// Most points between clock reads.
    const MAX_EVERY: u32 = 32;

    fn new(now: Instant) -> Self {
        Self {
            every: 1,
            since: 0,
            last_check: now,
            last_flush: now,
        }
    }

    /// Count a point; true when the clock should be read for it.
    fn count(&mut self) -> bool {
        self.since += 1;
        self.since >= self.every
    }

    /// The clock reads `now` (after [`FlushPacer::count`] said so, or on any
    /// other event): whether to flush.
    fn due(&mut self, now: Instant) -> bool {
        if self.since > 0 {
            let per_point = now.saturating_duration_since(self.last_check) / self.since;
            self.every = if per_point.is_zero() {
                Self::MAX_EVERY
            } else {
                (Self::CHECK.as_nanos() / per_point.as_nanos()).clamp(1, Self::MAX_EVERY as u128)
                    as u32
            };
        }
        self.since = 0;
        self.last_check = now;
        if now.saturating_duration_since(self.last_flush) >= Self::FLUSH {
            self.last_flush = now;
            true
        } else {
            false
        }
    }
}

impl LiveStore {
    fn on_event(&mut self, ev: tspice_sim::StreamEvent<'_>) {
        use tspice_sim::StreamEvent;
        if self.failed {
            return;
        }
        let r = match ev {
            StreamEvent::Begin {
                analysis,
                variables,
                params,
            } => {
                if self.writer.is_none() {
                    match tspice_wave::store::StoreWriter::create(
                        &self.path,
                        "",
                        analysis,
                        variables,
                        analysis == tspice_wave::dataset::AnalysisKind::Ac,
                        &[],
                    ) {
                        Ok(mut w) => {
                            // Small chunks: the reader sees data within a frame or two.
                            w.set_chunk_points(256);
                            self.variables = variables.to_vec();
                            self.writer = Some(w);
                        }
                        Err(_) => {
                            self.failed = true;
                            return;
                        }
                    }
                } else if self.variables != variables {
                    self.failed = true;
                    return;
                }
                let w = self.writer.as_mut().expect("writer");
                w.begin_run(params).and_then(|_| w.flush())
            }
            StreamEvent::Point(v) => match self.writer.as_mut() {
                Some(w) => w.push(v),
                None => Ok(()),
            },
            StreamEvent::PointComplex(v) => match self.writer.as_mut() {
                Some(w) => w.push_complex(v),
                None => Ok(()),
            },
        };
        if r.is_err() {
            self.failed = true;
            return;
        }
        if matches!(ev, StreamEvent::Point(_) | StreamEvent::PointComplex(_)) && !self.pacer.count()
        {
            return;
        }
        if self.pacer.due(Instant::now())
            && let Some(w) = self.writer.as_mut()
        {
            let _ = w.flush();
        }
    }

    fn finish(&mut self) {
        if let Some(w) = self.writer.take() {
            let _ = w.finish();
        }
    }
}

/// Replace a file without truncating it in place: live readers may have the
/// old one memory-mapped (truncation would fault them), so write a sibling
/// and rename it over.
fn write_store_atomically(path: &Path, ds: &Dataset) -> bool {
    let tmp = with_ext(path, "tmp");
    if tspice_wave::store::write_dataset(&tmp, ds).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return false;
    }
    std::fs::rename(&tmp, path).is_ok()
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}

/// Netlist a schematic (from `text`, or the file at `path`).
pub fn netlist_schematic_text(
    path: &Path,
    text: Option<&str>,
    library: &SymbolLibrary,
) -> std::io::Result<(String, Vec<Diagnostic>)> {
    let sch = match text {
        Some(t) => Schematic::parse_str(t),
        None => Schematic::read(path)?,
    };
    Ok(netlist_from_schematic(&sch, path, library))
}

/// Netlist a parsed schematic.
pub fn netlist_from_schematic(
    sch: &Schematic,
    path: &Path,
    library: &SymbolLibrary,
) -> (String, Vec<Diagnostic>) {
    let mut diags: Vec<Diagnostic> = sch
        .diagnostics
        .iter()
        .map(|d| {
            Diagnostic::warning("schematic", d.message.clone())
                .with_file(path.display().to_string())
                .with_line(d.line)
        })
        .collect();
    // `.lib <root>/cmp/standard.*` lines only make sense with an LTspice
    // library (we do not ship ADI's model files); `.model D D` etc. stay.
    let has_cmp = library
        .config
        .lib_sym_root
        .as_ref()
        .and_then(|r| r.parent())
        .is_some_and(|p| p.join("cmp").is_dir());
    let opts = NetlistOptions {
        default_libraries: has_cmp,
        ..Default::default()
    };
    let r = netlist_schematic(sch, Some(path), library, &opts);
    for d in r.diagnostics {
        diags.push(Diagnostic::warning("netlist", d).with_file(path.display().to_string()));
    }
    (r.text, diags)
}

/// Read a netlist file as text (with encoding detection).
pub fn read_netlist_text(path: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(path)?;
    Ok(tspice_netlist::decode(&bytes).0)
}

/// Result of parsing + elaborating.
pub struct Elaborated {
    pub result: Option<tspice_netlist::ElabResult>,
    pub diagnostics: Vec<Diagnostic>,
}

/// Parse and elaborate netlist text whose file is (or would be) at `path`.
pub fn elaborate_text(text: &str, path: &Path, config: &SessionConfig) -> Elaborated {
    let e = elaborate_once(text, path, config);
    // A bundled symbol's subcircuit (e.g. `opamp`) called without a `.lib`:
    // include our own clean-room model for it, so the part works without an
    // LTspice installation, and say so.
    let missing = undefined_subckts(&e);
    if missing.is_empty() {
        return e;
    }
    let files: Vec<(String, PathBuf)> = missing
        .iter()
        .filter_map(|n| config.builtin_subckt_file(n).map(|f| (n.clone(), f)))
        .collect();
    if files.is_empty() {
        return e;
    }
    let lines: String = files
        .iter()
        .map(|(_, f)| format!(".lib \"{}\"\n", f.display()))
        .collect();
    let mut retry = elaborate_once(&insert_before_end(text, &lines), path, config);
    for (n, f) in &files {
        retry.diagnostics.push(Diagnostic::new(
            Severity::Note,
            "builtin-model",
            format!(
                "subcircuit \"{n}\" isn't defined; using turbo-spice's ideal model {}",
                f.display()
            ),
        ));
    }
    retry
}

/// Names of subcircuits that elaboration reported as undefined.
fn undefined_subckts(e: &Elaborated) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for d in &e.diagnostics {
        if d.code != "undefined-subckt" {
            continue;
        }
        let name = d.message.rsplit('`').nth(1).map(str::to_string);
        if let Some(n) = name.filter(|n| !n.is_empty())
            && !out.iter().any(|o| o.eq_ignore_ascii_case(&n))
        {
            out.push(n);
        }
    }
    out
}

/// `text` with `lines` inserted before its final `.end` (or appended), so the
/// line numbers of the original text are unchanged.
fn insert_before_end(text: &str, lines: &str) -> String {
    let mut off = 0;
    let mut end_at = None;
    for l in text.split_inclusive('\n') {
        if l.trim().eq_ignore_ascii_case(".end") {
            end_at = Some(off);
        }
        off += l.len();
    }
    match end_at {
        Some(i) => format!("{}{}{}", &text[..i], lines, &text[i..]),
        None if text.ends_with('\n') || text.is_empty() => format!("{text}{lines}"),
        None => format!("{text}\n{lines}"),
    }
}

fn elaborate_once(text: &str, path: &Path, config: &SessionConfig) -> Elaborated {
    let abs = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let n = tspice_netlist::parse_str(text, &abs);
    let opts = config.elab_options(abs.parent());
    match tspice_netlist::elaborate(&n, &opts) {
        Ok(r) => {
            let diagnostics = diag::from_netlist_all(&r.diagnostics, &r.sources);
            Elaborated {
                result: Some(r),
                diagnostics,
            }
        }
        Err(e) => Elaborated {
            result: None,
            diagnostics: diag::from_netlist_all(&e.diagnostics, &e.sources),
        },
    }
}

/// Get netlist text for any input: generated for schematics, read for netlists.
/// KiCad SPICE exports are detected and lowered (see [`netlist_for_dialect`]).
pub fn netlist_for(
    path: &Path,
    text: Option<&str>,
    library: &SymbolLibrary,
) -> std::io::Result<(String, Vec<Diagnostic>)> {
    netlist_for_dialect(path, text, library, Dialect::Auto)
}

/// [`netlist_for`] with an explicit netlist dialect. A KiCad netlist is
/// lowered with [`tspice_netlist::kicad::lower`]; the text keeps its line
/// count, and what the lowering did comes back as diagnostics.
pub fn netlist_for_dialect(
    path: &Path,
    text: Option<&str>,
    library: &SymbolLibrary,
    dialect: Dialect,
) -> std::io::Result<(String, Vec<Diagnostic>)> {
    match FileKind::of(path) {
        Some(FileKind::Schematic) => netlist_schematic_text(path, text, library),
        _ => {
            let t = match text {
                Some(t) => t.to_string(),
                None => read_netlist_text(path)?,
            };
            if dialect.is_kicad_for(&t) {
                let l = kicad::lower(&t, kicad::LowerOptions::default());
                let diags = lowering_diagnostics(&l, &t, path);
                Ok((l.text, diags))
            } else {
                Ok((t, Vec::new()))
            }
        }
    }
}

/// Diagnostics for what [`kicad::lower`] did to `original` (the file at `path`).
pub fn lowering_diagnostics(l: &kicad::Lowered, original: &str, path: &Path) -> Vec<Diagnostic> {
    l.notes
        .iter()
        .map(|n| {
            let sev = match n.severity {
                kicad::LowerSeverity::Note => Severity::Note,
                kicad::LowerSeverity::Warning => Severity::Warning,
                kicad::LowerSeverity::Error => Severity::Error,
            };
            let mut d = Diagnostic::new(sev, n.code, n.message.clone())
                .with_file(path.display().to_string())
                .with_line(n.line);
            d.source = original.lines().nth(n.line - 1).map(str::to_string);
            d.element = n.element.clone();
            d
        })
        .collect()
}

/// Whether diagnostics include constructs the KiCad lowering could not
/// handle (unmodeled parts, XSPICE): the run is `Unsupported`.
pub fn has_unsupported_kicad(diags: &[Diagnostic]) -> bool {
    diags
        .iter()
        .any(|d| d.is_error() && (d.code == "unmodeled-part" || d.code == "unsupported-xspice"))
}

/// Parse + elaborate without simulating (`tspice check`).
pub fn check(
    path: &Path,
    text: Option<&str>,
    config: &SessionConfig,
    library: &SymbolLibrary,
) -> std::io::Result<Vec<Diagnostic>> {
    let (net, mut diags) = netlist_for_dialect(path, text, library, config.dialect)?;
    let net_path = netlist_path_for(path, None);
    let e = elaborate_text(&net, &net_path, config);
    diags.extend(e.diagnostics);
    if let Some(r) = &e.result
        && let Some(c) = r.circuits.first()
    {
        diags.extend(crate::measure::plan(c, &r.sources).diagnostics);
    }
    if let Some(r) = &e.result
        && r.circuits.first().is_none_or(|c| c.analyses.is_empty())
    {
        diags.push(
            Diagnostic::warning(
                "no-analysis",
                "no simulation command (.tran, .ac, .op, ...)",
            )
            .with_file(path.display().to_string()),
        );
    }
    Ok(diags)
}

/// The expanded listing of a schematic or netlist: the flattened circuit
/// after parameter evaluation and subcircuit expansion (see
/// [`crate::prep::expanded_listing`]), plus any elaboration diagnostics.
pub fn expanded_listing(
    path: &Path,
    text: Option<&str>,
    config: &SessionConfig,
    library: &SymbolLibrary,
) -> std::io::Result<(String, Vec<Diagnostic>)> {
    let (net, mut diags) = netlist_for_dialect(path, text, library, config.dialect)?;
    let (net, _) = crate::prep::fix_step_signs(&net);
    let e = elaborate_text(&net, &netlist_path_for(path, None), config);
    diags.extend(e.diagnostics);
    let listing = e
        .result
        .map(|r| crate::prep::expanded_listing(&r.circuits))
        .unwrap_or_default();
    Ok((listing, diags))
}

/// The netlist path used for a schematic (`<name>.net` in the output dir).
pub fn netlist_path_for(input: &Path, out_dir: Option<&Path>) -> PathBuf {
    match FileKind::of(input) {
        Some(FileKind::Schematic) => with_ext(&output_base(input, out_dir), "net"),
        _ => input.to_path_buf(),
    }
}

/// Run the whole pipeline on a file (or on in-memory `text` for it).
pub fn run(
    input: &Path,
    text: Option<&str>,
    config: &SessionConfig,
    library: &SymbolLibrary,
    opts: &RunOptions,
    ctl: &RunControl,
) -> RunOutput {
    let t_total = Instant::now();
    let input = std::path::absolute(input).unwrap_or_else(|_| input.to_path_buf());
    let base = output_base(&input, opts.out_dir.as_deref());
    let mut summary = RunSummary {
        input: input.clone(),
        status: RunStatus::Ok,
        error: None,
        analysis: None,
        steps: 0,
        points: 0,
        variables: 0,
        precision: "single".into(),
        timing: Timing::default(),
        measurements: Vec::new(),
        diagnostics: Vec::new(),
        files: OutputFiles::default(),
        analyses: Vec::new(),
        selected_analysis: None,
        stopped_at: None,
    };
    let mut out = RunOutput {
        summary: summary.clone(),
        netlist: None,
        main: None,
        op: None,
        meas: None,
        log: String::new(),
    };
    if opts.write_files
        && let Some(d) = &opts.out_dir
        && let Err(e) = std::fs::create_dir_all(d)
    {
        summary.status = RunStatus::Invalid;
        summary.error = Some(format!("cannot create {}: {e}", d.display()));
        out.summary = summary;
        return out;
    }

    // 1. netlist
    let t = Instant::now();
    let kind = FileKind::of(&input);
    let net_path = netlist_path_for(&input, opts.out_dir.as_deref());
    let net_text = match netlist_for_dialect(&input, text, library, config.dialect) {
        Ok((n, d)) => {
            summary.diagnostics.extend(d);
            n
        }
        Err(e) => {
            summary.status = RunStatus::Invalid;
            summary.error = Some(format!("{}: {e}", input.display()));
            summary.diagnostics.push(
                Diagnostic::error("io", e.to_string()).with_file(input.display().to_string()),
            );
            out.summary = summary;
            return out;
        }
    };
    if kind == Some(FileKind::Schematic)
        && opts.write_files
        && std::fs::write(&net_path, &net_text).is_ok()
    {
        summary.files.net = Some(net_path.clone());
    }
    summary.timing.netlist_ms = ms(t);
    out.netlist = Some(net_text.clone());

    // 2. parse + elaborate
    let t = Instant::now();
    // Includes resolve against the source's folder, not the output folder.
    let elab_path = netlist_path_for(&input, None);
    let (sim_text, step_fixes) = crate::prep::fix_step_signs(&net_text);
    let mut sim_text = crate::prep::apply_default_lines(&sim_text, &opts.default_lines);
    summary.analyses = crate::prep::analysis_lines(&net_text);
    summary.selected_analysis = summary.analyses.first().cloned();
    if let Some(w) = opts.analysis.as_deref().filter(|w| !w.trim().is_empty()) {
        match crate::prep::find_analysis(&summary.analyses, w) {
            Some(k) => {
                sim_text = crate::prep::keep_only_analysis(&sim_text, k);
                summary.selected_analysis = Some(summary.analyses[k].clone());
            }
            None => summary.diagnostics.push(Diagnostic::warning(
                "analysis-choice",
                format!("the chosen analysis \"{}\" isn't in the netlist", w.trim()),
            )),
        }
    }
    let mut e = elaborate_text(&sim_text, &elab_path, config);
    summary.timing.elaborate_ms = ms(t);
    for f in &step_fixes {
        summary.diagnostics.push(crate::prep::step_fix_diagnostic(
            f,
            &elab_path.display().to_string(),
            &net_text,
        ));
    }
    if let Some(r) = e.result.as_mut() {
        prepare_circuits(&mut r.circuits, opts);
    }
    summary.diagnostics.extend(e.diagnostics);
    let start_time = raw::ctime_now();
    // `.meas` syntax errors stop the run, as in LTspice
    let plan = e
        .result
        .as_ref()
        .and_then(|r| Some(crate::measure::plan(r.circuits.first()?, &r.sources)));
    let meas_errors = plan.as_ref().is_some_and(|p| !p.diagnostics.is_empty());
    if let Some(p) = &plan {
        summary.diagnostics.extend(p.diagnostics.iter().cloned());
    }
    let kicad_unsupported = has_unsupported_kicad(&summary.diagnostics);
    let elab = if meas_errors || kicad_unsupported {
        None
    } else {
        e.result
    };
    let Some(elab) = elab else {
        summary.status = if kicad_unsupported {
            RunStatus::Unsupported
        } else {
            RunStatus::Invalid
        };
        summary.error = Some(
            if kicad_unsupported {
                "KiCad parts without a usable SPICE model (see diagnostics)"
            } else if meas_errors {
                ".meas syntax errors"
            } else {
                "netlist errors"
            }
            .into(),
        );
        out.log = log_text(&LogInput {
            input: &input,
            netlist: &net_text,
            kind,
            start_time: &start_time,
            circuits: &[],
            files: &[],
            diagnostics: &summary.diagnostics,
            failure: summary.error.as_deref(),
            meas: None,
            four: "",
            fra: "",
            sim_meta: &[],
            elapsed: t_total.elapsed().as_secs_f64(),
        });
        write_log(&base, opts, &out.log, &mut summary);
        summary.timing.total_ms = ms(t_total);
        out.summary = summary;
        return out;
    };
    let files: Vec<PathBuf> = elab.sources.files.iter().map(|f| f.path.clone()).collect();
    let has_analysis = elab
        .circuits
        .first()
        .is_some_and(|c| !c.analyses.is_empty());
    if !has_analysis {
        summary.status = RunStatus::Invalid;
        summary.error = Some("no simulation command (.tran, .ac, .dc, .op, .noise, .tf)".into());
        summary.diagnostics.push(
            Diagnostic::error("no-analysis", summary.error.clone().unwrap_or_default())
                .with_file(net_path.display().to_string()),
        );
    }

    // 3. simulate
    let t = Instant::now();
    let cancel = ctl
        .cancel
        .clone()
        .unwrap_or_else(|| Arc::new(AtomicBool::new(false)));
    let watchdog = opts.timeout_s.map(|s| spawn_watchdog(cancel.clone(), s));
    // Marching waveforms: stream points into the native store while simulating.
    let store_path = with_ext(&base, "tsw");
    let live = (opts.write_files && opts.native_store && has_analysis).then(|| {
        for p in [&store_path, &with_ext(&base, "raw")] {
            let _ = std::fs::remove_file(p);
        }
        Arc::new(std::sync::Mutex::new(LiveStore {
            path: store_path.clone(),
            writer: None,
            variables: Vec::new(),
            pacer: FlushPacer::new(Instant::now()),
            failed: false,
        }))
    });
    // Without a live store, keep streamed points in memory so Stop keeps them.
    let collector = (live.is_none() && has_analysis)
        .then(|| Arc::new(std::sync::Mutex::new(Collector::default())));
    let last_x = Arc::new(std::sync::Mutex::new(None::<f64>));
    let steps = elab.circuits.len().max(1);
    let x_end = elab
        .circuits
        .first()
        .and_then(|c| axis_end(c.analyses.first()?));
    let progress: Option<tspice_sim::ProgressFn> = {
        let (user, detail, pause, cancel, last_x) = (
            ctl.progress.clone(),
            ctl.detail.clone(),
            ctl.pause.clone(),
            cancel.clone(),
            last_x.clone(),
        );
        Some(Arc::new(move |p: tspice_sim::Progress| {
            if let Ok(mut l) = last_x.lock() {
                *l = Some(p.x);
            }
            if let Some(u) = &user {
                u(p);
            }
            if let Some(d) = &detail {
                let k =
                    ((p.fraction * steps as f64 - 1e-9).floor() as i64 + 1).clamp(1, steps as i64);
                d(ProgressDetail {
                    fraction: p.fraction,
                    x: p.x,
                    x_end,
                    step: k as usize,
                    steps,
                });
            }
            if let Some(pause) = &pause {
                wait_while_paused(pause, &cancel);
            }
        }))
    };
    let stream: Option<tspice_sim::StreamFn> =
        if live.is_some() || collector.is_some() || ctl.pause.is_some() {
            let (live, collector, pause, cancel, last_x) = (
                live.clone(),
                collector.clone(),
                ctl.pause.clone(),
                cancel.clone(),
                last_x.clone(),
            );
            Some(Arc::new(move |ev: tspice_sim::StreamEvent<'_>| {
                if let tspice_sim::StreamEvent::Point(v) = ev
                    && let Some(x) = v.first()
                    && let Ok(mut l) = last_x.lock()
                {
                    *l = Some(*x);
                }
                if let Some(l) = &live
                    && let Ok(mut l) = l.lock()
                {
                    l.on_event(ev);
                }
                if let Some(c) = &collector
                    && let Ok(mut c) = c.lock()
                {
                    c.on_event(ev);
                }
                // Pause between accepted points: the solver state is untouched,
                // so resuming continues the same run.
                if let Some(pause) = &pause {
                    wait_while_paused(pause, &cancel);
                }
            }))
        } else {
            None
        };
    let sim_opts = tspice_sim::SimOptions {
        progress,
        cancel: Some(cancel.clone()),
        output_base: Some(base.clone()),
        input_dir: input.parent().map(Path::to_path_buf),
        stream,
    };
    let mut failure: Option<String> = None;
    let mut partial_from_stream = false;
    if has_analysis {
        match tspice_sim::simulate_plan(&elab.circuits, &sim_opts) {
            Ok(mut ds) => {
                if ds.title.is_empty() {
                    ds.title = elab.circuits[0].title.clone();
                }
                out.main = Some(ds);
            }
            Err(tspice_sim::SimError::Cancelled) => {
                // Stopping isn't a failure: keep what was computed.
                summary.status = RunStatus::Cancelled;
                summary.error = Some("stopped".into());
                summary.stopped_at = last_x.lock().ok().and_then(|l| *l);
                partial_from_stream = true;
            }
            Err(err) => {
                summary.status = match err {
                    tspice_sim::SimError::Unsupported(_) => RunStatus::Unsupported,
                    _ => RunStatus::Failed,
                };
                let d = sim_error_diagnostic(&err, &elab, &net_text, &net_path);
                failure = Some(d.message.clone());
                summary.diagnostics.push(d);
                // A transient that failed part-way keeps what it computed.
                if let Some(data) = err.partial_data() {
                    out.main = Some(data.clone());
                }
            }
        }
        if out.main.is_some() && needs_op_raw(&elab.circuits) {
            out.op = tspice_sim::simulate_op(&elab.circuits[0]).ok();
            // Stepped: the first step's operating point, flagged `stepped`
            // (oracle: `Flags: real stepped`, one point).
            if elab.circuits.len() > 1
                && let Some(op) = &mut out.op
            {
                let flags = op.meta_get("Flags").unwrap_or("").to_string();
                op.meta_set("Flags", format!("{flags} stepped").trim().to_string());
            }
        }
    }
    if let Some(w) = watchdog {
        w.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    if let Some(l) = &live
        && let Ok(mut l) = l.lock()
    {
        l.finish();
    }
    if partial_from_stream {
        let title = elab.circuits[0].title.clone();
        out.main = match &collector {
            Some(c) => c.lock().ok().and_then(|mut c| c.dataset(&title)),
            None => tspice_wave::store::StoreReader::open(&store_path)
                .ok()
                .map(|r| r.to_dataset())
                .filter(|d| d.total_points() > 0)
                .map(|mut d| {
                    d.title = title.clone();
                    d
                }),
        };
        if let Some(ds) = out.main.as_mut() {
            ds.meta_set("Stopped", "user");
        }
    }
    summary.timing.simulate_ms = ms(t);
    summary.error = summary.error.take().or(failure.clone());

    // 4. measurements and .four
    let t = Instant::now();
    let mut four = String::new();
    let mut fra_out = Vec::new();
    let mut fra_log = String::new();
    if let Some(ds) = &out.main {
        summary.analysis = Some(ds.analysis.plotname().to_string());
        summary.steps = ds.runs.len();
        summary.points = ds.total_points();
        summary.variables = ds.variables.len();
        if ds.is_complex() || elab.circuits[0].options.numdgt > 6 {
            summary.precision = "double".into();
        }
        // A stopped run's partial data isn't measured (LTspice doesn't either).
        if summary.status != RunStatus::Cancelled {
            let mut missing = None;
            // LTspice measures the stored data: single precision unless
            // numdgt > 6 (the time/frequency axis stays double; oracle)
            let single;
            let ds = if summary.precision == "single" && has_meas(&plan) {
                single = single_precision(ds);
                &single
            } else {
                ds
            };
            let report = match plan {
                Some(p) => {
                    let r =
                        meas::measure_statements(p.statements, p.syntax_errors, p.options, ds, &[]);
                    missing = crate::measure::missing_trace(&r, &p.locations);
                    if missing.is_none() {
                        summary
                            .diagnostics
                            .extend(crate::measure::failure_warnings(&r, &p.locations));
                    }
                    r
                }
                None => meas::measure_netlist(&net_text, ds, &[]),
            };
            if let Some(d) = missing {
                // LTspice: a .meas naming a vector that isn't in the results
                // is an error that suppresses every measurement of the run
                // (empty .db); the .raw is still written
                summary.diagnostics.push(d);
            } else {
                summary.measurements = meas_values(&report);
                if !report.statements.is_empty() || !report.syntax_errors.is_empty() {
                    out.meas = Some(report);
                }
            }
            four = four_text(&elab.circuits, ds);
            if matches!(
                elab.circuits[0].analyses.first(),
                Some(Analysis::Fra { .. })
            ) {
                match tspice_sim::devices::fra::results(&elab.circuits[0], ds) {
                    Ok((outs, lines)) => {
                        fra_out = outs;
                        for l in lines {
                            fra_log += &l;
                            fra_log += "\n";
                        }
                    }
                    Err(e) => summary
                        .diagnostics
                        .push(Diagnostic::error("simulation", format!(".fra: {e}"))),
                }
            }
        }
    }
    summary.timing.meas_ms = ms(t);

    // 5. outputs
    let t = Instant::now();
    out.log = log_text(&LogInput {
        input: &input,
        netlist: &net_text,
        kind,
        start_time: &start_time,
        circuits: &elab.circuits,
        files: &files,
        diagnostics: &summary.diagnostics,
        failure: failure.as_deref(),
        meas: out.meas.as_ref(),
        four: &four,
        fra: &fra_log,
        sim_meta: out.main.as_ref().map_or(&[][..], |d| &d.meta[..]),
        elapsed: t_total.elapsed().as_secs_f64(),
    });
    if summary.status == RunStatus::Cancelled {
        out.log += &match summary.stopped_at {
            Some(x) => format!("\nSimulation stopped by the user at {}.\n", cfmt::g(x, 6)),
            None => "\nSimulation stopped by the user.\n".to_string(),
        };
    }
    if opts.write_files {
        let c0 = &elab.circuits[0];
        let wopts = RawWriteOptions {
            format: if opts.ascii {
                RawFormat::Ascii
            } else {
                RawFormat::Binary
            },
            double: Some(c0.options.numdgt > 6),
            fastaccess: false,
            nocompression: c0
                .options
                .other
                .get("plotwinsize")
                .is_some_and(|v| v.trim().parse::<f64>().ok() == Some(0.0)),
            date: Some(start_time.clone()),
            command: Some(format!("TurboSpice {}", env!("CARGO_PKG_VERSION"))),
        };
        let raw_path = with_ext(&base, "raw");
        let op_path = with_ext(&base, "op.raw");
        let db_path = with_ext(&base, "db");
        // The streamed store is replaced by the complete one below (with
        // title and metadata), or removed if the run produced nothing.
        for p in [&raw_path, &op_path, &db_path] {
            let _ = std::fs::remove_file(p);
        }
        if out.main.is_none() || !opts.native_store {
            let _ = std::fs::remove_file(&store_path);
        }
        if let Some(ds) = &out.main {
            match raw::write_raw_file(&raw_path, ds, &wopts) {
                Ok(()) => summary.files.raw = Some(raw_path),
                Err(e) => summary
                    .diagnostics
                    .push(Diagnostic::error("io", format!("writing .raw: {e}"))),
            }
            if opts.native_store && write_store_atomically(&store_path, ds) {
                summary.files.store = Some(store_path);
            }
        }
        if let Some(op) = &out.op
            && raw::write_raw_file(&op_path, op, &wopts).is_ok()
        {
            summary.files.op_raw = Some(op_path);
        }
        if let Some(m) = &out.meas
            && m.write_db(&db_path).is_ok()
        {
            summary.files.db = Some(db_path);
        }
        if let Some(ds) = &out.main {
            write_waves(&base, c0, ds, &mut summary);
        }
        for f in &fra_out {
            let p = with_ext(&base, &format!("fra_{}.raw", f.suffix));
            match raw::write_raw_file(&p, &f.dataset, &wopts) {
                Ok(()) => summary.files.extra.push(p),
                Err(e) => summary.diagnostics.push(Diagnostic::error(
                    "io",
                    format!("writing {}: {e}", p.display()),
                )),
            }
        }
        write_log(&base, opts, &out.log, &mut summary);
    }
    summary.timing.write_ms = ms(t);
    summary.timing.total_ms = ms(t_total);
    out.summary = summary;
    out
}

/// Apply the run's `.save` defaults to the elaborated circuits.
fn prepare_circuits(circuits: &mut [FlatCircuit], opts: &RunOptions) {
    if let Some(d) = &opts.save_defaults {
        for c in circuits.iter_mut() {
            if c.saves.is_empty()
                && let Some(p) = crate::prep::save_patterns(c, d)
            {
                // An empty pattern list would mean "everything": keep one
                // that matches nothing instead.
                c.saves = if p.is_empty() {
                    vec!["\u{0}".into()]
                } else {
                    p
                };
            }
        }
    }
}

/// Where the axis of an analysis ends (for "t = 412 µs / 1.2 ms" progress).
fn axis_end(a: &Analysis) -> Option<f64> {
    match a {
        Analysis::Tran { tstop, .. } => Some(*tstop),
        Analysis::Ac { sweep } | Analysis::Noise { sweep, .. } => sweep_end(sweep),
        Analysis::Dc { sweeps } => sweeps.first().and_then(|s| sweep_end(&s.sweep)),
        _ => None,
    }
}

fn sweep_end(s: &tspice_netlist::circuit::Sweep) -> Option<f64> {
    use tspice_netlist::circuit::Sweep;
    match s {
        Sweep::Lin { stop, .. } | Sweep::Dec { stop, .. } | Sweep::Oct { stop, .. } => Some(*stop),
        Sweep::List(v) => v.last().copied(),
    }
}

/// A simulator error as a diagnostic: without the "setup error:" prefix, and
/// located at the element it names (its netlist line).
fn sim_error_diagnostic(
    err: &tspice_sim::SimError,
    elab: &tspice_netlist::ElabResult,
    net_text: &str,
    net_path: &Path,
) -> Diagnostic {
    let inner = err.inner();
    let msg = match inner {
        tspice_sim::SimError::Setup(m) => m.clone(),
        e => e.to_string(),
    };
    let mut d = Diagnostic::error("simulation", msg.clone());
    let Some(c) = elab.circuits.first() else {
        return d;
    };
    let named = |cand: &str| -> Option<String> {
        let low = cand
            .trim_matches(|ch: char| !ch.is_alphanumeric() && ch != ':' && ch != '_')
            .to_ascii_lowercase();
        if low.is_empty() {
            return None;
        }
        c.elements.iter().find(|e| e.name == low).map(|e| {
            c.display_names
                .get(&e.name)
                .cloned()
                .unwrap_or(e.name.clone())
        })
    };
    let element = match inner {
        tspice_sim::SimError::TimestepTooSmall { culprit, .. } => {
            culprit.split_whitespace().find_map(named)
        }
        _ => msg
            .split_once(": ")
            .and_then(|(head, _)| named(head))
            .or_else(|| {
                msg.split(|ch: char| ch.is_whitespace() || ch == '(' || ch == ')' || ch == ',')
                    .find_map(named)
            }),
    };
    if let Some(el) = element {
        let top = el.split(':').next().unwrap_or(&el).to_string();
        if let Some((line, text)) = definition_line(net_text, &top) {
            d.file = Some(net_path.display().to_string());
            d.line = Some(line);
            d.col = Some(1);
            d.source = Some(text);
        }
        d.element = Some(el);
    }
    d
}

/// 1-based line (and text) where top-level element `name` is defined.
pub fn definition_line(net_text: &str, name: &str) -> Option<(usize, String)> {
    let mut depth = 0usize;
    for (i, l) in net_text.lines().enumerate() {
        let first = l.split_whitespace().next().unwrap_or("");
        let low = first.to_ascii_lowercase();
        match low.as_str() {
            ".subckt" | ".macro" => depth += 1,
            ".ends" | ".eom" => depth = depth.saturating_sub(1),
            _ if depth == 0 && i > 0 && first.eq_ignore_ascii_case(name) => {
                return Some((i + 1, l.to_string()));
            }
            _ => {}
        }
    }
    None
}

fn write_log(base: &Path, opts: &RunOptions, log: &str, summary: &mut RunSummary) {
    if !opts.write_files {
        return;
    }
    let p = with_ext(base, "log");
    if std::fs::write(&p, log).is_ok() {
        summary.files.log = Some(p);
    }
}

fn spawn_watchdog(cancel: Arc<AtomicBool>, seconds: f64) -> Arc<AtomicBool> {
    use std::sync::atomic::Ordering;
    let done = Arc::new(AtomicBool::new(false));
    let d = done.clone();
    std::thread::spawn(move || {
        let t0 = Instant::now();
        while !d.load(Ordering::Relaxed) {
            if t0.elapsed().as_secs_f64() > seconds {
                cancel.store(true, Ordering::Relaxed);
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    });
    done
}

/// `.wave` files: relative names resolve against the output directory (the
/// netlist's directory unless an output directory was chosen).
fn write_waves(base: &Path, c: &FlatCircuit, ds: &Dataset, summary: &mut RunSummary) {
    let Some(Analysis::Tran { tstop, tstart, .. }) = c.analyses.first() else {
        return;
    };
    if c.waves.is_empty() || ds.analysis != tspice_wave::dataset::AnalysisKind::Transient {
        return;
    }
    let dir = base.parent().unwrap_or(Path::new("."));
    for w in &c.waves {
        let name = w.file.replace('\\', "/");
        let p = Path::new(&name);
        let path = if p.is_absolute() {
            p.to_path_buf()
        } else {
            dir.join(p)
        };
        // the last run (one file per .wave; later steps overwrite earlier ones)
        let run = ds.runs.len().saturating_sub(1);
        let res = tspice_wave::wav::render(ds, run, &w.traces, *tstart, *tstop, w.sample_rate)
            .and_then(|ch| {
                tspice_wave::wav::write_wav(&path, w.bits, w.sample_rate as u32, &ch)
                    .map_err(|e| e.to_string())
            });
        match res {
            Ok(()) => summary.files.extra.push(path),
            Err(e) => summary.diagnostics.push(Diagnostic::warning(
                "wave",
                format!(".wave {}: {e}", w.file),
            )),
        }
    }
}

/// LTspice writes `<name>.op.raw` for the operating point that precedes a
/// `.tran` (without `uic`), `.ac`, `.noise`, `.tf` or `.fra`; when stepped, the
/// first step's.
fn needs_op_raw(circuits: &[FlatCircuit]) -> bool {
    !circuits.is_empty()
        && matches!(
            circuits[0].analyses.first(),
            Some(Analysis::Tran { uic: false, .. })
                | Some(Analysis::Ac { .. })
                | Some(Analysis::Noise { .. })
                | Some(Analysis::Tf { .. })
                | Some(Analysis::Fra { uic: false, .. })
        )
}

fn has_meas(plan: &Option<crate::measure::MeasPlan>) -> bool {
    plan.as_ref().is_none_or(|p| !p.statements.is_empty())
}

/// The data as a single-precision `.raw` holds it: every real value rounded
/// to f32 except the time/frequency/sweep axis.
fn single_precision(ds: &Dataset) -> Dataset {
    use tspice_wave::dataset::{AnalysisKind, Columns};
    let mut out = ds.clone();
    // a stepped .op's step-value axis stays double too (oracle)
    let skip = usize::from(
        !matches!(
            ds.analysis,
            AnalysisKind::Operating | AnalysisKind::TransferFunction
        ) || (ds.analysis == AnalysisKind::Operating && ds.total_points() > 1),
    );
    for r in out.runs.iter_mut() {
        if let Columns::Real(cols) = &mut r.columns {
            for c in cols.iter_mut().skip(skip) {
                for v in c.iter_mut() {
                    *v = *v as f32 as f64;
                }
            }
        }
    }
    out
}

/// `.four` blocks for every run: one `Fourier components of` line per trace,
/// then (stepped) one `step k` block per run, like LTspice.
fn four_text(circuits: &[FlatCircuit], ds: &Dataset) -> String {
    let Some(c) = circuits.first() else {
        return String::new();
    };
    let stepped = ds.runs.len() > 1;
    let mut s = String::new();
    for spec in &c.fourier {
        for name in &spec.outputs {
            let Some(i) = ds.var_index(name) else {
                continue;
            };
            let mut header = false;
            for (k, run) in ds.runs.iter().enumerate() {
                let t = run.axis();
                let Some(f) = tspice_wave::fft::fourier_from(
                    &t,
                    &run.columns.real(i),
                    &ds.variables[i].name,
                    spec.freq,
                    spec.nharmonics as usize,
                    spec.nperiods,
                    0.0,
                ) else {
                    continue;
                };
                if !header {
                    s += &format!("Fourier components of {}\n", f.trace);
                    header = true;
                }
                if stepped {
                    s += &format!("step {}\n", k + 1);
                }
                s += &f.log_body();
            }
        }
    }
    s
}

/// `.step` line of a run: `.step r=1000 temp=25°`.
pub fn step_line(params: &[(String, f64)]) -> String {
    let parts: Vec<String> = params
        .iter()
        .map(|(k, v)| {
            let k = k.to_ascii_lowercase();
            let deg = if k == "temp" || k == "temperature" {
                "\u{b0}"
            } else {
                ""
            };
            format!("{k}={}{deg}", cfmt::g(*v, 6))
        })
        .collect();
    format!(".step {}", parts.join(" "))
}

struct LogInput<'a> {
    input: &'a Path,
    netlist: &'a str,
    kind: Option<FileKind>,
    start_time: &'a str,
    circuits: &'a [FlatCircuit],
    files: &'a [PathBuf],
    diagnostics: &'a [Diagnostic],
    failure: Option<&'a str>,
    meas: Option<&'a MeasReport>,
    four: &'a str,
    /// `.fra` report lines (after the file list).
    fra: &'a str,
    /// Simulator messages (`Dataset::meta`): OP method, warnings, state files.
    sim_meta: &'a [(String, String)],
    elapsed: f64,
}

/// The `.log` text, laid out like LTspice 26's.
fn log_text(l: &LogInput) -> String {
    let mut s = format!("TurboSpice {}\n", env!("CARGO_PKG_VERSION"));
    let circuit = match l.kind {
        Some(FileKind::Schematic) => format!("* {}", l.input.display()),
        _ => l.input.display().to_string(),
    };
    s += &format!("Circuit: {circuit}\n");
    s += &format!("Start Time: {}\n", l.start_time);
    // a .meas naming a missing vector is reported where the measurements
    // would be, after "Files loaded:" (oracle)
    let late = |d: &&Diagnostic| d.code == "meas-missing-trace";
    for d in l
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error && !late(d))
    {
        s += &d.render();
        s += "\n";
    }
    let Some(c0) = l.circuits.first() else {
        if let Some(f) = l.failure {
            s += &format!("\nSimulation Failed: {f}\n\n");
        }
        return s;
    };
    let opts = options_echo(l.netlist);
    if !opts.is_empty() {
        s += &format!("Options:{opts}\n");
    }
    // a one-point analysis (.op, .tf, a one-frequency .noise/.ac) makes its
    // first .step dimension the plot axis, so the log lists only the outer
    // dimensions, once per group (oracle: step/dec_op and
    // analysis/noise_diode_bias list nothing, meas/stepped_op_plot lists
    // `.step q=1` before three operating points)
    let fold = match c0.analyses.first() {
        Some(Analysis::Op | Analysis::Tf { .. }) => true,
        Some(Analysis::Noise { sweep, .. } | Analysis::Ac { sweep, .. }) => {
            sweep.points().len() == 1
        }
        _ => false,
    };
    let listed = |c: &FlatCircuit| -> Vec<(String, f64)> {
        if fold {
            c.step_params.iter().skip(1).cloned().collect()
        } else {
            c.step_params.clone()
        }
    };
    let stepped = if fold {
        !listed(c0).is_empty()
    } else {
        l.circuits.len() > 1 || !c0.step_params.is_empty()
    };
    // a stepped .dc lists its steps after the header, without blank lines
    let dc = matches!(c0.analyses.first(), Some(Analysis::Dc { .. }));
    if stepped && !dc {
        s += &format!("\n{}\n", step_line(&listed(c0)));
    }
    let other_num = |k: &str| {
        c0.options
            .other
            .get(k)
            .and_then(|v| v.trim().parse::<f64>().ok())
    };
    // LTspice clamps trapdamp (it says so three times, without newlines)
    if other_num("trapdamp").is_some_and(|v| v > 0.1) {
        s += &"Limiting TrapDamp to .1".repeat(3);
    }
    s += "solver = Normal\n";
    s += &format!(
        "Maximum thread count: {}\n",
        other_num("threads").filter(|n| *n >= 1.0).map_or_else(
            || std::thread::available_parallelism().map_or(1, |n| n.get()),
            |n| n as usize
        )
    );
    s += &format!("tnom = {}\n", cfmt::g(c0.options.tnom, 6));
    s += &format!("temp = {}\n", cfmt::g(c0.temp, 6));
    s += &format!(
        "method = {}\n",
        match c0.options.method {
            tspice_netlist::circuit::IntegrationMethod::Trap => "trap",
            tspice_netlist::circuit::IntegrationMethod::ModTrap => "modified trap",
            tspice_netlist::circuit::IntegrationMethod::Gear => "gear",
        }
    );
    // tolerances that differ from their defaults are echoed (oracle)
    let o = &c0.options;
    for (name, v, def) in [
        ("gmin", Some(o.gmin), 1e-12),
        ("abstol", Some(o.abstol), 1e-12),
        ("reltol", Some(o.reltol), 1e-3),
        ("chgtol", Some(o.chgtol), 1e-14),
        ("trtol", Some(o.trtol), 2.0),
        ("volttol", Some(o.vntol), 1e-6),
        ("sstol", other_num("sstol"), 1e-3),
        ("MinDeltaGmin", other_num("mindeltagmin"), 1e-4),
    ] {
        if let Some(v) = v
            && v != def
        {
            s += &format!("{name} = {}\n", cfmt::g(v, 6));
        }
    }
    if o.noopiter {
        s += "noOpIter = true\n";
    }
    if other_num("bypass").is_some_and(|v| v != 0.0) {
        s += "bypass = true\n";
    }
    for d in l
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Warning && d.code != "meas-failed")
    {
        s += &format!("WARNING: {}\n", d.message);
    }
    for (k, v) in l.sim_meta {
        match k.as_str() {
            "OpMethod" => {
                if c0.options.noopiter && v.starts_with("Gmin stepping") {
                    s += "Direct Newton iteration for .op point skipped.\nStarting Gmin stepping\n";
                }
                s += &format!("{v}\n");
            }
            "Fra" => s += &format!("{v}\n"),
            "SteadyInfo" => {
                s += "\nSteady state detection information:\n";
                if !v.is_empty() {
                    s += &format!("{v}\n");
                }
            }
            "Warning" => s += &format!("WARNING: {v}\n"),
            "StateLoaded" => s += &format!("State file \"{v}\" loaded successfully.\n"),
            "StateSaved" => s += &format!("\nSimulation state saved to file {v}\n"),
            _ => {}
        }
    }
    // a nested .dc lists each value of its outer sweep, before the .step
    // parameters: `.step Vg=0.5 vb=-1`, or `.step Vd=0.5 ` (trailing space)
    // without .step (oracle, conformance bsim3/dc_basic, bsim1/dc_iv)
    let outer = match c0.analyses.first() {
        Some(Analysis::Dc { sweeps }) if sweeps.len() == 2 => Some(&sweeps[1]),
        _ => None,
    };
    if let Some(sw) = outer {
        let name = c0
            .display_names
            .get(&sw.source)
            .cloned()
            .unwrap_or_else(|| sw.source.clone());
        let name = name.rsplit(':').next().unwrap_or(&name).to_string();
        for c in l.circuits {
            let rest = if c.step_params.is_empty() {
                String::new()
            } else {
                step_line(&c.step_params)[".step ".len()..].to_string()
            };
            let pts = sw.sweep.points();
            let span = pts.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            for v in pts {
                // accumulated round-off prints as 0 (mesfet/statz_dc: -2 + 5*0.4)
                let v = if v.abs() < 1e-12 * span { 0.0 } else { v };
                s += &format!(".step {}={} {rest}\n", name, cfmt::g(v, 6));
            }
        }
    } else if stepped && dc {
        for c in l.circuits {
            s += &format!("{}\n", step_line(&c.step_params));
        }
    } else if fold {
        for (k, c) in l.circuits.iter().enumerate().skip(1) {
            let p = listed(c);
            if stepped && p != listed(&l.circuits[k - 1]) {
                s += &format!("\n{}\n", step_line(&p));
            }
            let key = format!("Step{k}.OpMethod");
            for (_, v) in l.sim_meta.iter().filter(|(m, _)| *m == key) {
                s += &format!("{v}\n");
            }
        }
    } else if stepped {
        for (k, c) in l.circuits.iter().enumerate().skip(1) {
            s += &format!("\n{}\n", step_line(&c.step_params));
            let key = format!("Step{k}.OpMethod");
            for (_, v) in l.sim_meta.iter().filter(|(m, _)| *m == key) {
                s += &format!("{v}\n");
            }
        }
    }
    if let Some(f) = l.failure {
        s += &format!("\nSimulation Failed: {f}\n\n");
    }
    s += &format!("Total elapsed time: {:.3} seconds.\n", l.elapsed);
    if !l.files.is_empty() {
        s += "\nFiles loaded:\n";
        for f in l.files {
            s += &format!("{}\n", f.display());
        }
        s += "\n";
    }
    s += l.fra;
    if let Some(m) = l.meas {
        s += &m.log_text();
    }
    for d in l.diagnostics.iter().filter(late) {
        s += &d.render();
        s += "\n\n";
    }
    if !l.four.is_empty() {
        s += "\n";
        s += l.four;
    }
    s
}

/// The `.options` assignments, as LTspice echoes them (`numdgt=16 plotwinsize=0`).
fn options_echo(netlist: &str) -> String {
    let mut toks = Vec::new();
    for l in meas::parse::join_continuations(netlist) {
        let t = l.trim();
        let lower = t.to_ascii_lowercase();
        if lower.starts_with(".option") {
            toks.extend(t.split_whitespace().skip(1).map(str::to_string));
        }
    }
    toks.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Feed `points` points `step` apart; returns (clock reads, flushes, and
    /// the longest time between flushes).
    fn pace(
        p: &mut FlushPacer,
        t: &mut Instant,
        step: std::time::Duration,
        points: u32,
    ) -> (u32, u32, std::time::Duration) {
        let (mut reads, mut flushes) = (0, 0);
        let mut last = *t;
        let mut gap = std::time::Duration::ZERO;
        for _ in 0..points {
            *t += step;
            if p.count() {
                reads += 1;
                if p.due(*t) {
                    flushes += 1;
                    gap = gap.max(*t - last);
                    last = *t;
                }
            }
        }
        (reads, flushes, gap)
    }

    #[test]
    fn live_flush_pacing() {
        use std::time::Duration;
        let t0 = Instant::now();
        let mut t = t0;
        let mut p = FlushPacer::new(t0);
        // fast points (1 us): the clock is read about every 32 points, and
        // the store still flushes every 50 ms
        let (reads, flushes, gap) = pace(&mut p, &mut t, Duration::from_micros(1), 200_000);
        assert!(reads < 200_000 / 16, "{reads} clock reads");
        assert_eq!(flushes, 3);
        assert!(gap <= Duration::from_millis(51), "{gap:?}");
        // slow points (100 ms): every point is flushed (at most one fast
        // stride of points goes by before the pacer notices)
        let (_, flushes, _) = pace(&mut p, &mut t, Duration::from_millis(100), 40);
        assert!(flushes >= 39, "{flushes} flushes");
        let (reads, flushes, gap) = pace(&mut p, &mut t, Duration::from_millis(100), 20);
        assert_eq!((reads, flushes), (20, 20));
        assert_eq!(gap, Duration::from_millis(100));
        // 2 ms points: read every 2-3 points, flush every 50 ms
        let (reads, flushes, gap) = pace(&mut p, &mut t, Duration::from_millis(2), 1000);
        assert!((300..=1000).contains(&reads), "{reads}");
        assert!((38..=40).contains(&flushes), "{flushes}");
        assert!(gap <= Duration::from_millis(56), "{gap:?}");
    }

    #[test]
    fn kinds_and_paths() {
        assert_eq!(
            FileKind::of(Path::new("a/b.ASC")),
            Some(FileKind::Schematic)
        );
        assert_eq!(FileKind::of(Path::new("x.sp")), Some(FileKind::Netlist));
        assert_eq!(FileKind::of(Path::new("x.op.raw")), Some(FileKind::Results));
        assert_eq!(
            output_base(Path::new("/a/b/c.asc"), Some(Path::new("/o"))),
            PathBuf::from("/o/c")
        );
        assert_eq!(
            netlist_path_for(Path::new("/a/c.asc"), None),
            PathBuf::from("/a/c.net")
        );
        assert_eq!(
            step_line(&[("R".into(), 2200.0), ("temp".into(), -25.0)]),
            ".step r=2200 temp=-25\u{b0}"
        );
    }

    #[test]
    fn run_in_memory() {
        let dir = std::env::temp_dir().join(format!("tspice-pipe-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("rc.cir");
        let text = "* rc\nV1 in 0 PULSE(0 1 0 1u 1u 1m 2m)\nR1 in out 1k\nC1 out 0 100n\n.tran 1m\n.meas tran vmax MAX V(out)\n.end\n";
        let cfg = SessionConfig::builtin_only();
        let lib = cfg.symbol_library();
        let out = run(
            &p,
            Some(text),
            &cfg,
            &lib,
            &RunOptions::default(),
            &RunControl::default(),
        );
        assert!(out.summary.ok(), "{:?}", out.summary);
        assert_eq!(out.summary.steps, 1);
        assert!(out.summary.points > 10);
        assert!(out.summary.files.raw.as_ref().unwrap().exists());
        assert!(out.summary.files.op_raw.is_some());
        assert!(out.summary.files.db.is_some());
        let m = &out.summary.measurements[0];
        assert_eq!(m.name, "vmax");
        assert!(m.value.unwrap() > 0.9);
        assert!(out.log.contains("vmax: MAX(V(out))="), "{}", out.log);
        let back = raw::read_raw_file(out.summary.files.raw.as_ref().unwrap()).unwrap();
        assert_eq!(back.dataset.total_points(), out.summary.points);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Oracle: a `.meas` naming a missing vector is "Voltage not found." and
    /// no measurement of the run is reported; the waveforms still are.
    #[test]
    fn missing_meas_vector_suppresses_all_measurements() {
        let out = run_text(
            "mm.cir",
            "* mm\nV1 a 0 SINE(0 1 1k)\nR1 a 0 1k\n.tran 0 1m\n.meas tran m1 MAX V(a)\n.meas tran m2 MAX V(nonexist)\n.meas tran m4 MAX I(Rnone)\n.end\n",
        );
        assert!(out.summary.measurements.is_empty());
        assert!(out.main.is_some());
        assert!(out.log.contains("Voltage not found."), "{}", out.log);
        assert!(!out.log.contains("Current not found."), "{}", out.log);
        assert!(!out.log.contains("m1:"), "{}", out.log);
    }

    /// Oracle: which `.step` lines the log lists (conformance step/dec_op,
    /// meas/stepped_op_plot, bsim1/dc_iv, bsim3/dc_basic).
    #[test]
    fn log_step_lines() {
        let steps = |text: &str| -> Vec<String> {
            run_text("s.cir", text)
                .log
                .lines()
                .filter(|l| l.starts_with(".step"))
                .map(str::to_string)
                .collect()
        };
        let ckt = "* s\nV1 a 0 {q}\nR1 a 0 {r}\n";
        // .op folds the first dimension
        assert!(
            steps(&format!(
                "{ckt}.param q=1\n.step param r list 1 2\n.op\n.end\n"
            ))
            .is_empty()
        );
        assert_eq!(
            steps(&format!(
                "{ckt}.step param r list 1 2\n.step param q list 1 2\n.op\n.end\n"
            )),
            [".step q=1", ".step q=2"]
        );
        // a nested .dc lists its outer sweep, then the .step parameters
        assert_eq!(
            steps(&format!(
                "{ckt}.param r=1 q=1\n.dc V1 0 1 0.5 V2 -0.2 0 0.1\nV2 b 0 0\nR2 b 0 1\n.end\n"
            )),
            [".step V2=-0.2 ", ".step V2=-0.1 ", ".step V2=0 "]
        );
        assert_eq!(
            steps(&format!(
                "{ckt}.param q=1\nV2 b 0 0\nR2 b 0 1\n.dc V1 0 1 0.5 V2 0 1 1\n.step param r list 1 2\n.end\n"
            )),
            [
                ".step V2=0 r=1",
                ".step V2=1 r=1",
                ".step V2=0 r=2",
                ".step V2=1 r=2"
            ]
        );
    }

    fn run_text(name: &str, text: &str) -> RunOutput {
        let cfg = SessionConfig::builtin_only();
        let lib = cfg.symbol_library();
        let opts = RunOptions {
            write_files: false,
            ..Default::default()
        };
        run(
            Path::new(name),
            Some(text),
            &cfg,
            &lib,
            &opts,
            &RunControl::default(),
        )
    }

    #[test]
    fn bundled_opamp_model_is_used_without_a_lib_line() {
        // The bundled `opamp` symbol's subcircuit, called with no `.lib`.
        let text = "* inv amp\nV1 in 0 1\nR1 in n 1k\nR2 n out 10k\nX1 n 0 out opamp Aol=100K GBW=10Meg\n.op\n.end\n";
        let out = run_text("/tmp/opamp_builtin.cir", text);
        assert!(out.summary.ok(), "{:?}", out.summary.diagnostics);
        assert!(
            out.summary
                .diagnostics
                .iter()
                .any(|d| d.code == "builtin-model" && d.message.contains("opamp.sub")),
            "{:?}",
            out.summary.diagnostics
        );
        let ds = out.main.expect("op dataset");
        let v = ds.runs[0]
            .columns
            .get(ds.var_index("V(out)").expect("V(out)"), 0)
            .re;
        assert!((v + 10.0).abs() < 0.01, "V(out) = {v}");
        // An explicit `.lib opamp.sub` also resolves to ours without LTspice.
        let text = "* inv amp\nV1 in 0 1\nR1 in n 1k\nR2 n out 10k\nX1 n 0 out opamp\n.lib opamp.sub\n.op\n.end\n";
        let out = run_text("/tmp/opamp_lib.cir", text);
        assert!(out.summary.ok(), "{:?}", out.summary.diagnostics);
        // An unknown subcircuit still fails.
        let out = run_text(
            "/tmp/x.cir",
            "* t\nX1 a 0 nosuchamp\nR1 a 0 1k\n.op\n.end\n",
        );
        assert!(!out.summary.ok());
    }

    #[test]
    fn insert_before_end_keeps_line_numbers() {
        assert_eq!(
            insert_before_end("t\nR1 a 0 1\n.end\n", ".lib x\n"),
            "t\nR1 a 0 1\n.lib x\n.end\n"
        );
        assert_eq!(
            insert_before_end("t\nR1 a 0 1", ".lib x\n"),
            "t\nR1 a 0 1\n.lib x\n"
        );
    }

    #[test]
    fn meas_syntax_errors_are_located_and_stop_the_run() {
        let text = "* t\nV1 a 0 SINE(0 1 1k)\nR1 a b 1k\nC1 b 0 100n\n.tran 5m\n.meas tran m1 MAXX V(b)\n.meas tran m4 AVG V(b\n.end\n";
        let out = run_text("/tmp/x.cir", text);
        assert_eq!(out.summary.status, RunStatus::Invalid);
        let d: Vec<&Diagnostic> = out
            .summary
            .diagnostics
            .iter()
            .filter(|d| d.code == "meas-syntax")
            .collect();
        assert_eq!(d.len(), 2);
        assert_eq!((d[0].line, d[0].col), (Some(6), Some(15)));
        assert!(d[0].message.contains("MAXX"), "{}", d[0].message);
        assert_eq!((d[1].line, d[1].col), (Some(7), Some(19)));
        assert!(!d[1].render().contains("MeasSyntaxError"));
        // `check` finds them too
        let cfg = SessionConfig::builtin_only();
        let diags = check(
            Path::new("/tmp/x.cir"),
            Some(text),
            &cfg,
            &cfg.symbol_library(),
        )
        .unwrap();
        assert_eq!(diags.iter().filter(|d| d.code == "meas-syntax").count(), 2);
    }

    #[test]
    fn meas_after_end_ignored_failures_warn_and_steps_have_params() {
        let text = "* t\nV1 in 0 AC 1\nR1 in out {r}\nC1 out 0 100n\n.step param r list 1k 2k\n.ac dec 10 10 100k\n.meas ac g FIND V(out) AT 1k\n.meas ac bad FIND V(out)\n+ AT 1meg\n.end\n.meas ac after FIND V(out) AT 1k\n";
        let out = run_text("/tmp/y.cir", text);
        assert!(out.summary.ok(), "{:?}", out.summary);
        let m = &out.summary.measurements;
        assert!(m.iter().all(|v| v.name != "after"));
        let g1 = m.iter().find(|v| v.name == "g" && v.step == 1).unwrap();
        assert_eq!(g1.params.get("r"), Some(&2000.0));
        // explicit complex fields, no ambiguous `value`
        assert!(g1.value.is_none());
        let wrc = 2e3 * 2.0 * std::f64::consts::PI * 1e-7 * 1e3_f64;
        assert!((g1.mag.unwrap() - 1.0 / (1.0 + wrc * wrc).sqrt()).abs() < 1e-4);
        assert!((g1.mag_db.unwrap() - 20.0 * g1.mag.unwrap().log10()).abs() < 1e-12);
        assert!(g1.phase_deg.unwrap() < -45.0);
        let w: Vec<&Diagnostic> = out
            .summary
            .diagnostics
            .iter()
            .filter(|d| d.code == "meas-failed")
            .collect();
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].severity, Severity::Warning);
        assert_eq!(w[0].line, Some(8));
        assert!(w[0].message.contains("2 of 2 steps"), "{}", w[0].message);
        // the LTspice log is unchanged: no WARNING line for it
        assert!(!out.log.contains("WARNING: measurement"));
    }

    #[test]
    fn store_grows_while_simulating() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let dir = std::env::temp_dir().join(format!("tspice-live-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("rc.cir");
        let text = "* rc\nV1 in 0 SINE(0 1 1k)\nR1 in out 1k\nC1 out 0 100n\n.step param r list 1 2\n.tran 0 5m 0 1u\n.end\n";
        let cfg = SessionConfig::builtin_only();
        let lib = cfg.symbol_library();
        let store = store_path_for(&p, None);
        // Sample the store from the progress callback (the simulator thread).
        let seen = Arc::new(AtomicUsize::new(0));
        let (s, st) = (seen.clone(), store.clone());
        let ctl = RunControl {
            progress: Some(Arc::new(move |pr: tspice_sim::Progress| {
                if pr.fraction > 0.3
                    && pr.fraction < 0.9
                    && let Ok(r) = tspice_wave::store::StoreReader::open(&st)
                {
                    let n: usize = r.runs().iter().map(|r| r.len).sum();
                    s.fetch_max(n, Ordering::Relaxed);
                }
            })),
            ..Default::default()
        };
        let out = run(&p, Some(text), &cfg, &lib, &RunOptions::default(), &ctl);
        assert!(out.summary.ok(), "{:?}", out.summary);
        let partial = seen.load(Ordering::Relaxed);
        assert!(
            partial > 0 && partial < out.summary.points,
            "{partial} of {}",
            out.summary.points
        );
        let r = tspice_wave::store::StoreReader::open(&store).unwrap();
        assert_eq!(r.runs().len(), 2);
        assert_eq!(r.runs()[1].params[0].0, "r");
        assert_eq!(
            r.runs().iter().map(|r| r.len).sum::<usize>(),
            out.summary.points
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
