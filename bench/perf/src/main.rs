//! tspice-perf: release-mode performance regression suite.
//!
//! Runs a fixed set of circuits through the same pipeline as `tspice run`
//! (in process) and records, per case:
//!
//! * the solver work counters from [`tspice_sim::stats`]: Newton
//!   iterations, LU factorizations and refactorizations, accepted and
//!   rejected time steps. They are deterministic for a given build, so any
//!   change means the numerical path changed (an optimization that is meant
//!   to be accuracy-neutral must leave them all equal);
//! * wall time (best of `--repeat` runs), which depends on the machine and
//!   its load, so each case's ratio to the baseline is compared with the
//!   geometric mean ratio of the whole suite (see `slower_cases`);
//! * heap allocations (reported only).
//!
//! `cargo run --release -p tspice-perf` compares with `bench/perf/baseline.json`
//! and exits 1 if a counter changed (or, with `--strict-time`, if a case got
//! slower than the tolerance). `--update-baseline` rewrites the baseline.
//! See `bench/perf/README.md`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use anyhow::{Context, Result, bail};
use clap::Parser;
use serde::{Deserialize, Serialize};
use tspice_session::{RunControl, RunOptions, SessionConfig, pipeline};
use tspice_sim::stats::{self, SolverStats};

/// Counts heap allocations (and reallocations), to check that the solver
/// loops do not allocate: the count of a case should not grow with its
/// Newton iterations.
struct CountingAlloc;

static ALLOCS: AtomicU64 = AtomicU64::new(0);

// SAFETY: forwards every call unchanged to the system allocator; the counter
// is a relaxed atomic.
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: same contract as the caller's
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: same contract as the caller's
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        // SAFETY: same contract as the caller's
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: same contract as the caller's
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

/// The default suite: one or more cases per hot path, each well under 2 s.
const SUITE: &[(&str, &str)] = &[
    // large linear networks: sparse LU solve, refactorization skipping
    ("rc_mesh_71", "bench/circuits/stiff/rc_mesh_71.cir"),
    ("rc_line_5000", "bench/circuits/stiff/rc_line_5000.cir"),
    // MOSFET level 1/3 device evaluation
    ("ring_l1_21", "bench/circuits/digital/ring_l1_21.cir"),
    (
        "invchain_l1_100",
        "bench/circuits/digital/invchain_l1_100.cir",
    ),
    ("ring_l3_11", "bench/circuits/digital/ring_l3_11.cir"),
    // BSIM device evaluation
    (
        "invchain_bsim4_20",
        "bench/circuits/digital/invchain_bsim4_20.cir",
    ),
    ("ring_bsim3_11", "bench/circuits/digital/ring_bsim3_11.cir"),
    // switching converters: tiny matrices, many steps (per-step overhead)
    (
        "boost_ideal_dcm",
        "bench/circuits/power/boost_ideal_dcm.cir",
    ),
    ("buck_vdmos", "bench/circuits/power/buck_vdmos.cir"),
    ("cuk", "bench/circuits/power/cuk.cir"),
    ("igbt_chopper", "bench/circuits/power/igbt_chopper.cir"),
    // BJT oscillator
    ("osc_colpitts", "bench/circuits/analog/osc_colpitts.cir"),
    // .step on the rayon pool
    ("step_rlc_500", "bench/circuits/stiff/step_rlc_500.cir"),
    ("mc_divider", "bench/circuits/stiff/mc_divider.cir"),
    // .noise
    (
        "cmos_opamp_noise",
        "bench/circuits/acnoise/cmos_opamp_noise.cir",
    ),
];

/// `--heavy` adds the longest bench cases (several seconds each).
const HEAVY: &[(&str, &str)] = &[
    ("rc_mesh_100", "bench/circuits/stiff/rc_mesh_100.cir"),
    ("ring_l1_51", "bench/circuits/digital/ring_l1_51.cir"),
    ("pfc_boost", "bench/circuits/power/pfc_boost.cir"),
    ("flyback_k0999", "bench/circuits/power/flyback_k0999.cir"),
    (
        "flyback_k098_snub",
        "bench/circuits/power/flyback_k098_snub.cir",
    ),
];

/// Synthetic cases generated at run time (analyses the bench corpus has
/// only in tiny sizes).
fn synthetic() -> Vec<(&'static str, String)> {
    // .ac of a 2000-section RC ladder: complex LU, 801 frequencies
    let mut ladder = String::from("* ac_ladder_2000: RC ladder, 2000 sections\nV1 n0 0 AC 1\n");
    for i in 0..2000 {
        ladder += &format!("R{i} n{i} n{} 10\nC{i} n{} 0 1p\n", i + 1, i + 1);
    }
    ladder += "Rl n2000 0 1k\n.ac dec 100 1k 100G\n.end\n";
    // .dc sweep of a 10-stage level-1 CMOS inverter chain, 5001 points
    let mut dc = String::from(
        "* dc_invchain_l1_10: inverter chain transfer curve\nVdd vdd 0 5\n\
         .model NM1 NMOS(Level=1 Vto=0.7 Kp=110e-6 Gamma=0.45 Phi=0.7 Lambda=0.03)\n\
         .model PM1 PMOS(Level=1 Vto=-0.75 Kp=45e-6 Gamma=0.5 Phi=0.7 Lambda=0.04)\n\
         V1 n0 0 0\n",
    );
    for i in 0..10 {
        dc += &format!(
            "Mn{i} n{o} n{i} 0 0 NM1 W=2u L=1u\nMp{i} n{o} n{i} vdd vdd PM1 W=5u L=1u\n",
            o = i + 1
        );
    }
    dc += ".dc V1 0 5 1m\n.end\n";
    vec![("ac_ladder_2000", ladder), ("dc_invchain_l1_10", dc)]
}

#[derive(Parser)]
#[command(about = "TurboSpice performance regression suite")]
struct Args {
    /// Also run the long cases (several seconds each).
    #[arg(long)]
    heavy: bool,
    /// Only cases whose name contains one of these.
    #[arg(long)]
    only: Vec<String>,
    /// Extra circuits or folders of circuits (.cir/.net/.asc), e.g. local
    /// LTspice examples. They are timed and reported; they are compared
    /// with the baseline only if it has them.
    #[arg(long)]
    extra: Vec<PathBuf>,
    /// Runs per case; the best wall time is kept.
    #[arg(long, default_value_t = 3)]
    repeat: usize,
    /// Also write the output files (.raw, .tsw, .log) into this folder, so
    /// the output path is timed as `tspice run` does it.
    #[arg(long)]
    write_files: Option<PathBuf>,
    /// Baseline to compare with.
    #[arg(long, default_value = "bench/perf/baseline.json")]
    baseline: PathBuf,
    /// Write this run as the new baseline (keeps cases it did not run).
    #[arg(long)]
    update_baseline: bool,
    /// Relative wall-time tolerance before a case counts as slower.
    #[arg(long, default_value_t = 0.25)]
    time_tol: f64,
    /// Fail (exit 1) when a case is slower than the tolerance.
    #[arg(long)]
    strict_time: bool,
    /// Do not fail when a counter changed (an intended numerical change).
    #[arg(long)]
    allow_changed: bool,
    /// Write the markdown report here too.
    #[arg(long)]
    report: Option<PathBuf>,
    /// Write the results as JSON here.
    #[arg(long)]
    json: Option<PathBuf>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
struct Counters {
    iterations: u64,
    factorizations: u64,
    refactorizations: u64,
    refactor_skipped: u64,
    steps_accepted: u64,
    steps_rejected: u64,
    points: u64,
}

impl Counters {
    fn new(s: &SolverStats, points: usize) -> Counters {
        Counters {
            iterations: s.iterations,
            factorizations: s.factorizations,
            refactorizations: s.refactorizations,
            refactor_skipped: s.refactor_skipped,
            steps_accepted: s.steps_accepted,
            steps_rejected: s.steps_rejected,
            points: points as u64,
        }
    }
    /// Names of the fields that differ.
    fn diff(&self, o: &Counters) -> Vec<String> {
        let a = serde_json::to_value(self).unwrap_or_default();
        let b = serde_json::to_value(o).unwrap_or_default();
        let (Some(a), Some(b)) = (a.as_object(), b.as_object()) else {
            return vec![];
        };
        a.iter()
            .filter(|(k, v)| b.get(*k) != Some(v))
            .map(|(k, v)| format!("{k} {} -> {v}", b.get(k).cloned().unwrap_or_default()))
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CaseResult {
    status: String,
    counters: Counters,
    /// Best wall time of the whole in-process run (netlist to results).
    wall_s: f64,
    /// Best simulation time alone.
    simulate_s: f64,
    /// Heap allocations of the last run (whole pipeline; informational,
    /// not compared).
    #[serde(default)]
    allocations: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Baseline {
    machine: String,
    note: String,
    cases: BTreeMap<String, CaseResult>,
}

fn machine() -> String {
    let cpu = std::process::Command::new("sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| std::env::consts::ARCH.to_string());
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    format!("{cpu}, {threads} threads, {}", std::env::consts::OS)
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn collect_extra(p: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<()> {
    if p.is_dir() {
        let mut v: Vec<_> = std::fs::read_dir(p)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        v.sort();
        for f in v {
            let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("");
            if matches!(ext, "cir" | "net" | "asc" | "sp") {
                out.push((stem(&f), f));
            }
        }
    } else if p.is_file() {
        out.push((stem(p), p.to_path_buf()));
    } else {
        bail!("{}: not found", p.display());
    }
    Ok(())
}

fn stem(p: &Path) -> String {
    p.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("?")
        .to_string()
}

fn run_case(
    path: &Path,
    cfg: &SessionConfig,
    lib: &tspice_session::SymbolLibrary,
    out_dir: Option<&Path>,
    repeat: usize,
) -> CaseResult {
    let opts = RunOptions {
        write_files: out_dir.is_some(),
        out_dir: out_dir.map(Path::to_path_buf),
        ..Default::default()
    };
    let mut best = (f64::INFINITY, f64::INFINITY);
    let mut first: Option<(String, Counters)> = None;
    let mut allocs = 0;
    for _ in 0..repeat.max(1) {
        let before = stats::snapshot();
        let a0 = ALLOCS.load(Ordering::Relaxed);
        let t = Instant::now();
        let out = pipeline::run(path, None, cfg, lib, &opts, &RunControl::default());
        let wall = t.elapsed().as_secs_f64();
        let st = stats::snapshot().since(&before);
        allocs = ALLOCS.load(Ordering::Relaxed) - a0;
        let s = &out.summary;
        let status = match &s.error {
            None => format!("{:?}", s.status).to_lowercase(),
            Some(e) => format!("{:?}: {e}", s.status).to_lowercase(),
        };
        let c = Counters::new(&st, s.points);
        match &first {
            None => first = Some((status, c)),
            Some((_, c0)) if *c0 != c => {
                eprintln!(
                    "warning: {}: counters differ between repeats ({})",
                    path.display(),
                    c.diff(c0).join(", ")
                );
            }
            _ => {}
        }
        best.0 = best.0.min(wall);
        best.1 = best.1.min(s.timing.simulate_ms / 1e3);
    }
    let (status, counters) = first.unwrap_or_default();
    CaseResult {
        status,
        counters,
        wall_s: best.0,
        simulate_s: best.1,
        allocations: allocs,
    }
}

fn main() -> Result<()> {
    let args = Args::parse();
    let root = repo_root();
    let cfg = SessionConfig::discover();
    let lib = cfg.symbol_library();

    let mut cases: Vec<(String, PathBuf)> = SUITE
        .iter()
        .chain(if args.heavy { HEAVY } else { &[] })
        .map(|(n, p)| (n.to_string(), root.join(p)))
        .collect();
    let synth_dir = std::env::temp_dir().join(format!("tspice-perf-{}", std::process::id()));
    std::fs::create_dir_all(&synth_dir)?;
    for (name, text) in synthetic() {
        let p = synth_dir.join(format!("{name}.cir"));
        std::fs::write(&p, text)?;
        cases.push((name.to_string(), p));
    }
    for e in &args.extra {
        collect_extra(e, &mut cases)?;
    }
    if !args.only.is_empty() {
        cases.retain(|(n, _)| args.only.iter().any(|o| n.contains(o.as_str())));
    }

    let baseline_path = if args.baseline.is_absolute() {
        args.baseline.clone()
    } else {
        root.join(&args.baseline)
    };
    let baseline: Option<Baseline> = std::fs::read_to_string(&baseline_path)
        .ok()
        .map(|s| serde_json::from_str(&s))
        .transpose()
        .with_context(|| format!("reading {}", baseline_path.display()))?;

    let mut results: BTreeMap<String, CaseResult> = BTreeMap::new();
    let mut order = Vec::new();
    for (name, path) in &cases {
        let out_dir = args.write_files.as_ref().map(|d| d.join(name));
        eprint!("{name:<24} ");
        let r = run_case(path, &cfg, &lib, out_dir.as_deref(), args.repeat);
        eprintln!("{:>9.3} s  {}", r.wall_s, r.status);
        results.insert(name.clone(), r);
        order.push(name.clone());
    }
    let _ = std::fs::remove_dir_all(&synth_dir);

    // report
    let mut md = String::new();
    md += &format!(
        "# tspice-perf\n\nMachine: {}. Best of {} runs{}.\n\n",
        machine(),
        args.repeat,
        if args.write_files.is_some() {
            ", output files written"
        } else {
            ", in memory (no output files)"
        }
    );
    md += "| case | status | wall s | simulate s | base wall s | ratio | relative | iterations | steps acc/rej | factor | refactor (skipped) | allocations | counters |\n";
    md += "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|\n";
    let mut changed = Vec::new();
    // wall-time ratios to the baseline, and each relative to their
    // geometric mean (see `slower_cases`)
    let timed: Vec<(String, f64, f64)> = order
        .iter()
        .filter_map(|name| {
            let b = baseline.as_ref()?.cases.get(name)?;
            let r = &results[name];
            Some((name.clone(), r.wall_s, b.wall_s))
        })
        .collect();
    let (g, slower) = slower_cases(&timed, args.time_tol);
    for name in &order {
        let r = &results[name];
        let base = baseline.as_ref().and_then(|b| b.cases.get(name));
        let (bw, ratio, rel, cmp) = match base {
            Some(b) => {
                let ratio = r.wall_s / b.wall_s;
                let d = r.counters.diff(&b.counters);
                if !d.is_empty() || b.status != r.status {
                    changed.push(name.clone());
                }
                let cmp = if b.status != r.status {
                    format!("status was {}", b.status)
                } else if d.is_empty() {
                    "same".to_string()
                } else {
                    d.join("; ")
                };
                (
                    format!("{:.3}", b.wall_s),
                    format!("{ratio:.2}"),
                    format!("{:.2}", ratio / g),
                    cmp,
                )
            }
            None => ("-".into(), "-".into(), "-".into(), "no baseline".into()),
        };
        let c = &r.counters;
        md += &format!(
            "| {name} | {} | {:.3} | {:.3} | {bw} | {ratio} | {rel} | {} | {}/{} | {} | {} ({}) | {} | {cmp} |\n",
            r.status,
            r.wall_s,
            r.simulate_s,
            c.iterations,
            c.steps_accepted,
            c.steps_rejected,
            c.factorizations,
            c.refactorizations,
            c.refactor_skipped,
            r.allocations,
        );
    }
    if !timed.is_empty() {
        md += &format!(
            "\nGeometric mean wall-time ratio against the baseline: **{g:.3}** ({} cases). \
             It moves with the machine's speed and load; \"relative\" is each case's ratio \
             divided by it.\n",
            timed.len()
        );
    }
    if !changed.is_empty() {
        md += &format!(
            "\n**Counters changed** (the numerical path differs from the baseline): {}\n",
            changed.join(", ")
        );
    }
    if !slower.is_empty() {
        md += &format!(
            "\n**Slower than the other cases by more than {:.0}%** (relative to the geometric mean ratio): {}\n",
            args.time_tol * 100.0,
            slower.join(", ")
        );
    }
    println!("{md}");
    if let Some(p) = &args.report {
        std::fs::write(p, &md)?;
    }
    if let Some(p) = &args.json {
        std::fs::write(p, serde_json::to_string_pretty(&results)?)?;
    }
    if args.update_baseline {
        let mut b = baseline.unwrap_or_default();
        b.machine = machine();
        b.note = "Written by `cargo run --release -p tspice-perf -- --update-baseline`. \
                  Counters must match exactly; wall times are this machine's."
            .into();
        for (k, v) in results {
            b.cases.insert(k, v);
        }
        std::fs::write(&baseline_path, serde_json::to_string_pretty(&b)? + "\n")?;
        eprintln!("baseline written: {}", baseline_path.display());
        return Ok(());
    }
    if (!changed.is_empty() && !args.allow_changed) || (!slower.is_empty() && args.strict_time) {
        std::process::exit(1);
    }
    Ok(())
}

/// Cases that got slower than the rest of the suite: `(name, wall, base
/// wall)` per case. The machine's speed and load scale every case alike, so
/// each case's ratio to its baseline is compared with the geometric mean of
/// all the ratios, not with 1: a case is slower when its ratio exceeds the
/// mean by more than `tol` (and by more than 20 ms). Returns the mean and the
/// slower cases. A change that slows every case alike shows in the mean
/// only; compare two binaries back to back for that.
fn slower_cases(timed: &[(String, f64, f64)], tol: f64) -> (f64, Vec<String>) {
    if timed.is_empty() {
        return (1.0, Vec::new());
    }
    let g = (timed.iter().map(|(_, w, b)| (w / b).ln()).sum::<f64>() / timed.len() as f64).exp();
    let slower = timed
        .iter()
        .filter(|(_, w, b)| w / b > g * (1.0 + tol) && w - b * g > 0.02)
        .map(|(n, _, _)| n.clone())
        .collect();
    (g, slower)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(n: &str, w: f64, b: f64) -> (String, f64, f64) {
        (n.to_string(), w, b)
    }

    #[test]
    fn slower_relative_to_the_suite() {
        // a loaded machine: everything 2x slower, nothing flagged
        let t = [
            case("a", 2.0, 1.0),
            case("b", 0.6, 0.3),
            case("c", 4.0, 2.0),
        ];
        let (g, s) = slower_cases(&t, 0.25);
        assert!((g - 2.0).abs() < 1e-12);
        assert!(s.is_empty());
        // a fast machine (everything 3x faster) and one case regressed 2x:
        // flagged although it is still faster than its baseline
        let t = [
            case("a", 1.0 / 3.0, 1.0),
            case("b", 0.1, 0.3),
            case("c", 2.0 / 3.0, 2.0),
            case("d", 2.0 / 3.0, 1.0),
        ];
        let (_, s) = slower_cases(&t, 0.25);
        assert_eq!(s, vec!["d".to_string()]);
        // tiny cases are never flagged on noise
        let t = [case("a", 1.0, 1.0), case("b", 0.004, 0.002)];
        assert!(slower_cases(&t, 0.25).1.is_empty());
    }
}
