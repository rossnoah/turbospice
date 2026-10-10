//! Error-vs-runtime (Pareto) evaluation.
//!
//! The main benchmark scores each engine at its *default* settings, so its accuracy and speed
//! verdicts partly measure the choice of defaults (one engine may default to a looser step
//! control than another). Here every engine is run on a ladder of accuracy settings
//! (`dialect::SWEEP`: `reltol` from 1e-2 to 1e-6, a max-step cap from span/100 to
//! span/30 000, and both together) on transient cases. Each run gives one (runtime, error)
//! point against the same reference as the main benchmark (analytic, else the leave-one-out
//! consensus of converged reference runs). The non-dominated points form the engine's
//! Pareto front, and engines are compared by the time each needs to reach a given error
//! ("time to X% error"), which doesn't depend on where the defaults sit on the curve.
//! See docs/bench/METHODOLOGY.md, section 9.

use crate::analyze::{self, Reference, Runs};
use crate::cache::Cache;
use crate::case::{Analysis, Case, Compare};
use crate::dialect::{self, Mode, SWEEP};
use crate::engine::{self, Ctx, EngineInfo, RunResult};
use crate::report::{emulation_between, geomean, percentile, speed_cell};
use crate::svgplot::{self, AxisFmt, Chart, Rule, Series};
use anyhow::{Context, Result};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The representative subset run by `--pareto` when no `--filter` is given: transient cases
/// from every category, with an exact answer where one exists, and small enough that the
/// tightest ladder points finish in seconds on every engine.
pub const SUBSET: [&str; 23] = [
    // exact reference (analytic category, and stiff_two_tau)
    "rc_ladder_tran_8",
    "rlc_series_q2p0",
    "rlc_series_q20p0",
    "lc_tank_100per",
    "lc_cheby5_step",
    "sallenkey_step",
    "stiff_two_tau",
    // stiff
    "rc_line_1000",
    "rc_mesh_32",
    "schmitt_bjt",
    // analog
    "bjt_classab",
    "jfet_follower",
    "opamp_noninv_g11",
    "osc_colpitts",
    // digital
    "invchain_bsim4_20",
    "ring_bsim4_11",
    "ring_l1_5",
    "ring_mesfet_5",
    // power
    "boost_ideal_ccm",
    "buckboost_inv",
    "cuk",
    "dickson_pump",
    "bridge_rectifier",
];

/// Error targets of the "time to X error" tables.
pub const TARGETS: [f64; 4] = [1e-2, 1e-3, 1e-4, 1e-5];
/// Floor of the error scale on analytic cases (the exact solutions are evaluated in double
/// precision, so errors below this are not distinguished).
const ANALYTIC_FLOOR: f64 = 1e-7;
/// A run of an engine slower than this is not repeated for timing.
const REPEAT_BELOW_S: f64 = 2.0;
/// "Heavy": the slower engine needed at least this long to reach the target.
const HEAVY_S: f64 = 0.1;

/// The ladders, loosest to tightest, as indices into `SWEEP`. The engine-default point sits
/// in the `reltol` ladder between 3e-3 and 3e-4 (all four engines default to reltol=1e-3).
fn ladders() -> Vec<Vec<usize>> {
    let idx = |n: &str| SWEEP.iter().position(|s| s.name == n).unwrap();
    vec![
        [
            "sw_rt1e-2",
            "sw_rt3e-3",
            "sw_default",
            "sw_rt3e-4",
            "sw_rt1e-4",
            "sw_rt3e-5",
            "sw_rt1e-5",
            "sw_rt1e-6",
        ]
        .iter()
        .map(|n| idx(n))
        .collect(),
        SWEEP
            .iter()
            .enumerate()
            .filter(|(_, s)| s.ladder == "maxstep")
            .map(|(i, _)| i)
            .collect(),
        SWEEP
            .iter()
            .enumerate()
            .filter(|(_, s)| s.ladder == "both")
            .map(|(i, _)| i)
            .collect(),
    ]
}

pub struct Opts {
    pub reps: usize,
    pub lanes: usize,
    pub jobs: usize,
    pub lt_jobs: usize,
    pub timeout: f64,
    /// docs/bench/PARETO.md (PARETO.json and plots/pareto/ next to it).
    pub out_md: PathBuf,
    /// docs/bench/REPORT.md: the summary section is spliced into it.
    pub main_report: PathBuf,
    pub force: Vec<String>,
    pub cached_only: bool,
    pub date: String,
    pub machine: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Point {
    pub setting: String,
    pub ladder: String,
    pub status: engine::Status,
    /// Anchored time: `raw_s` x the curve's `anchor` (raw when there is no anchor).
    pub time_s: f64,
    /// Measured time as in the main benchmark (`RunResult::wall_s`): process wall time for
    /// native engines, the engine's own elapsed time for the Wine ones.
    pub raw_s: f64,
    pub proc_s: Option<f64>,
    pub load1: Option<f64>,
    pub points: usize,
    /// Error vs the reference (None: run failed).
    pub err: Option<f64>,
    /// max(err of this point, err of every tighter point of the same ladder), clamped at the
    /// case floor: the accuracy the setting can be *relied* on for.
    pub robust: Option<f64>,
    pub on_front: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineCurve {
    pub engine: String,
    pub reference: String,
    /// Errors below this are not resolved by the reference (analytic: 1e-7; consensus: the
    /// Richardson distance of the reference run, about 3x its own error).
    pub floor: f64,
    pub points: Vec<Point>,
    /// main-report default-run time / this run's default-setting time (same netlist): scales
    /// this engine's ladder times on this case to the main report's machine load. None when
    /// either default run is missing.
    pub anchor: Option<f64>,
    /// Anchored time to reach each of `TARGETS` (None: not reached).
    pub reach: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CaseCurves {
    pub name: String,
    pub category: String,
    pub description: String,
    pub compare: Compare,
    pub truth: bool,
    pub engines: Vec<EngineCurve>,
}

impl CaseCurves {
    fn engine(&self, e: &str) -> Option<&EngineCurve> {
        self.engines.iter().find(|c| c.engine == e)
    }
}

/// Time for `c` to reach error `x` (front lookup), if `x` is resolvable.
fn time_to(c: &EngineCurve, x: f64) -> Option<f64> {
    if x < c.floor {
        return None;
    }
    c.points
        .iter()
        .filter(|p| p.robust.is_some_and(|r| r <= x))
        .map(|p| p.time_s)
        .min_by(f64::total_cmp)
}

/// Time to reach `x`: anchored, or as measured (`raw`). Anchored times need an anchor.
fn time_to_mode(c: &EngineCurve, x: f64, raw: bool) -> Option<f64> {
    if raw {
        time_to(c, x).map(|t| t / c.anchor.unwrap_or(1.0))
    } else {
        c.anchor.and(time_to(c, x))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PairTarget {
    pub other: String,
    pub target: f64,
    /// Cases both engines ran and where the target is above both references' floors.
    pub eligible: usize,
    pub both: usize,
    pub only_tspice: usize,
    pub only_other: usize,
    pub neither: usize,
    /// Cases left out because an engine that didn't reach the target had a timed-out ladder
    /// point (the timeout may have hidden the setting that reaches it).
    pub unknown: usize,
    /// Geometric mean of T_tspice / T_other over the cases both reached (as run).
    pub ratio: Option<f64>,
    /// The same with the other engine's time divided by its emulation factor.
    pub ratio_native: Option<f64>,
    pub heavy_n: usize,
    pub heavy_ratio: Option<f64>,
    pub tspice_faster: usize,
    /// Times as measured in this run (not anchored).
    pub raw: bool,
}

fn pair_target(cases: &[CaseCurves], other: &str, x: f64, emulation: f64, raw: bool) -> PairTarget {
    let mut p = PairTarget {
        raw,
        other: other.into(),
        target: x,
        eligible: 0,
        both: 0,
        only_tspice: 0,
        only_other: 0,
        neither: 0,
        unknown: 0,
        ratio: None,
        ratio_native: None,
        heavy_n: 0,
        heavy_ratio: None,
        tspice_faster: 0,
    };
    let (mut rs, mut heavy) = (Vec::new(), Vec::new());
    for c in cases {
        let (Some(a), Some(b)) = (c.engine("tspice"), c.engine(other)) else {
            continue;
        };
        if x < a.floor.max(b.floor) || !scored(a) || !scored(b) {
            continue;
        }
        if !raw && (a.anchor.is_none() || b.anchor.is_none()) {
            continue;
        }
        let (ta, tb) = (time_to_mode(a, x, raw), time_to_mode(b, x, raw));
        if (ta.is_none() && timed_out(a)) || (tb.is_none() && timed_out(b)) {
            p.unknown += 1;
            continue;
        }
        p.eligible += 1;
        match (ta, tb) {
            (Some(ta), Some(tb)) => {
                p.both += 1;
                let r = ta / tb;
                rs.push(r);
                if ta.max(tb) >= HEAVY_S {
                    heavy.push(r);
                }
                if ta < tb {
                    p.tspice_faster += 1;
                }
            }
            (Some(_), None) => p.only_tspice += 1,
            (None, Some(_)) => p.only_other += 1,
            (None, None) => p.neither += 1,
        }
    }
    p.ratio = geomean(&rs);
    p.ratio_native = p.ratio.map(|r| r * emulation);
    p.heavy_n = heavy.len();
    p.heavy_ratio = geomean(&heavy);
    p
}

/// Some ladder point of the curve timed out.
fn timed_out(c: &EngineCurve) -> bool {
    c.points.iter().any(|p| p.status == engine::Status::Timeout)
}

/// The engine has at least one successful, scored ladder point.
fn scored(c: &EngineCurve) -> bool {
    c.points.iter().any(|p| p.err.is_some())
}

#[derive(Serialize)]
struct ParetoJson<'a> {
    date: String,
    machine: String,
    engines: &'a [String],
    settings: Vec<serde_json::Value>,
    targets: &'a [f64],
    pairs: Vec<PairTarget>,
    cases: &'a [CaseCurves],
    /// The section spliced into REPORT.md (also read by the main report generator).
    summary_md: String,
}

struct Job<'a> {
    case: &'a Case,
    engine: String,
    mode: Mode,
    key: String,
}

/// Run (or load from the cache) every ladder point and reference run, score, plot, write.
#[allow(clippy::too_many_arguments)]
pub fn run(
    ctx: &Ctx,
    cache: &Cache,
    all_cases: &[Case],
    filtered: bool,
    engines: &[String],
    infos: &[EngineInfo],
    stamps: &BTreeMap<String, String>,
    opts: &Opts,
) -> Result<()> {
    let cases: Vec<&Case> = all_cases
        .iter()
        .filter(|c| filtered || SUBSET.contains(&c.name()))
        .filter(|c| c.meta.analysis == Analysis::Tran && c.meta.compare != Compare::Stats)
        .filter(|c| c.meta.has_truth() || c.meta.wants_tight())
        .collect();
    eprintln!(
        "pareto: {} transient cases x {} settings x {} engines",
        cases.len(),
        SWEEP.len(),
        engines.len()
    );
    let info_of = |e: &str| infos.iter().find(|i| i.name == e).unwrap().clone();

    // ---- plan
    let results: Mutex<BTreeMap<String, Runs>> = Mutex::new(BTreeMap::new());
    let mut todo: Vec<Job> = Vec::new();
    let mut cached = 0usize;
    for c in &cases {
        for e in engines.iter().filter(|e| c.supports(e)) {
            let info = info_of(e);
            let mut modes: Vec<Mode> = Vec::new();
            if !engine::SCORE_ONLY.contains(&e.as_str()) && !c.meta.has_truth() {
                modes.extend(dialect::reference_modes(c));
            }
            modes.extend((0..SWEEP.len()).map(|k| Mode::Sweep(k as u8)));
            for m in modes {
                let key = crate::job_key(&info, &stamps[e], c, m);
                let forced = m.timed() && opts.force.iter().any(|f| f == e || f == "all");
                // A cached timeout is retried (unless --cached-only): on the shared Wine oracles a
                // timeout is more often a stalled bottle than the engine's own behaviour.
                if !forced
                    && let Some(r) = cache.get(e, c.name(), m.name(), &key)
                    && (r.status != engine::Status::Timeout || opts.cached_only)
                {
                    results
                        .lock()
                        .unwrap()
                        .entry(c.name().to_string())
                        .or_default()
                        .insert((e.clone(), m), r);
                    cached += 1;
                    continue;
                }
                if opts.cached_only {
                    continue;
                }
                todo.push(Job {
                    case: c,
                    engine: e.clone(),
                    mode: m,
                    key,
                });
            }
        }
    }
    eprintln!("pareto: {} runs to do ({cached} cached)", todo.len());
    let done = AtomicUsize::new(0);
    let total = todo.len();
    let record = |j: &Job, r: Result<RunResult>| {
        let n = done.fetch_add(1, Ordering::SeqCst) + 1;
        match r {
            Ok(r) => {
                eprintln!(
                    "[{n}/{total}] {:8} {:15} {:22} {:?} {:.3}s {}",
                    j.engine,
                    j.mode.name(),
                    j.case.name(),
                    r.status,
                    r.wall_s,
                    r.message.chars().take(60).collect::<String>()
                );
                if let Err(e) = cache.put(j.case.name(), &j.key, &r) {
                    eprintln!("cache write failed: {e}");
                }
                results
                    .lock()
                    .unwrap()
                    .entry(j.case.name().to_string())
                    .or_default()
                    .insert((j.engine.clone(), j.mode), r);
            }
            Err(e) => eprintln!(
                "[{n}/{total}] {} {} {}: runner error {e:#}",
                j.engine,
                j.mode.name(),
                j.case.name()
            ),
        }
    };

    // ---- phase A: reference runs (untimed), in parallel; Wine engines in their own pool
    let refs: Vec<&Job> = todo.iter().filter(|j| !j.mode.timed()).collect();
    let (wine, native): (Vec<&Job>, Vec<&Job>) =
        refs.into_iter().partition(|j| engine::is_wine(&j.engine));
    std::thread::scope(|s| {
        let rec = &record;
        let info_of = &info_of;
        let pools = [(wine, opts.lt_jobs.clamp(1, 2)), (native, opts.jobs.max(1))];
        for (list, threads) in pools {
            s.spawn(move || {
                use rayon::prelude::*;
                let pool = rayon::ThreadPoolBuilder::new()
                    .num_threads(threads)
                    .build()
                    .unwrap();
                pool.install(|| {
                    list.par_iter().for_each(|j| {
                        let t = j.case.meta.timeout().clamp(120.0, 600.0);
                        rec(j, engine::run(ctx, &info_of(&j.engine), j.case, j.mode, t))
                    })
                });
            });
        }
    });

    // ---- phase B: the timed ladder runs. `lanes` cases at a time (at most 2, so at most 2
    // concurrent Wine runs); inside a lane one run at a time, interleaved setting by setting
    // across the engines so they see about the same machine load.
    let timed: Vec<&Job> = todo.iter().filter(|j| j.mode.timed()).collect();
    let mut by_case: Vec<(&str, Vec<&Job>)> = Vec::new();
    for j in timed {
        match by_case.iter_mut().find(|(n, _)| *n == j.case.name()) {
            Some((_, v)) => v.push(j),
            None => by_case.push((j.case.name(), vec![j])),
        }
    }
    for (_, v) in by_case.iter_mut() {
        v.sort_by_key(|j| (j.mode, engines.iter().position(|e| *e == j.engine)));
    }
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..opts.lanes.clamp(1, 2) {
            let (by_case, next, rec, info_of) = (&by_case, &next, &record, &info_of);
            s.spawn(move || {
                loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    let Some((_, jobs)) = by_case.get(i) else {
                        break;
                    };
                    for j in jobs {
                        let info = info_of(&j.engine);
                        let t = j.case.meta.timeout().min(opts.timeout);
                        let mut r = engine::run(ctx, &info, j.case, j.mode, t);
                        for _ in 1..opts.reps.max(1) {
                            let Ok(best) = r.as_mut() else { break };
                            if !best.status.ok() || best.wall_s > REPEAT_BELOW_S {
                                break;
                            }
                            if let Ok(again) = engine::run(ctx, &info, j.case, j.mode, t)
                                && again.status.ok()
                            {
                                crate::keep_fastest(best, &again);
                            }
                        }
                        rec(j, r);
                    }
                }
            });
        }
    });

    // ---- score
    let results = results.into_inner().unwrap();
    let empty = Runs::new();
    let dir = opts.out_md.parent().context("output dir")?;
    let (main, _) = main_report_times(dir);
    let curves: Vec<CaseCurves> = cases
        .iter()
        .map(|c| score_case(c, results.get(c.name()).unwrap_or(&empty), engines, &main))
        .collect();
    write_outputs(&curves, engines, infos, opts)
}

/// (case, engine) -> time of the main report's successful default run, and the main report's
/// load averages (from REPORT.json next to the output).
type MainTimes = BTreeMap<(String, String), f64>;

fn main_report_times(dir: &Path) -> (MainTimes, Vec<f64>) {
    let mut out = MainTimes::new();
    let mut loads = Vec::new();
    let v: serde_json::Value = std::fs::read_to_string(dir.join("REPORT.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    for c in v
        .get("cases")
        .and_then(|c| c.as_array())
        .into_iter()
        .flatten()
    {
        let Some(name) = c.get("name").and_then(|n| n.as_str()) else {
            continue;
        };
        for s in c
            .get("engines")
            .and_then(|e| e.as_array())
            .into_iter()
            .flatten()
        {
            if let Some(l) = s.get("load1").and_then(|l| l.as_f64()) {
                loads.push(l);
            }
            if s.get("status").and_then(|x| x.as_str()) != Some("ok") {
                continue;
            }
            if let (Some(e), Some(t)) = (
                s.get("engine").and_then(|x| x.as_str()),
                s.get("wall_s").and_then(|x| x.as_f64()),
            ) && t > 0.0
            {
                out.insert((name.to_string(), e.to_string()), t);
            }
        }
    }
    (out, loads)
}

/// Score every ladder point of every engine on one case.
pub fn score_case(c: &Case, runs: &Runs, engines: &[String], main: &MainTimes) -> CaseCurves {
    let supported: Vec<String> = engines.iter().filter(|e| c.supports(e)).cloned().collect();
    let mut out = Vec::new();
    for e in &supported {
        let (reference, label, floor) = if c.meta.has_truth() {
            (Reference::Truth, "analytic".to_string(), ANALYTIC_FLOOR)
        } else {
            // Leave-one-out: never graded against its own runs (no "incl. self" fallback).
            match analyze::build_ref(c, runs, &supported, Some(e)) {
                Some(ch) => {
                    let floor = ch.conv_d.unwrap_or(c.meta.tol() / 3.0).max(ANALYTIC_FLOOR);
                    (Reference::Run(ch.run), ch.label, floor)
                }
                None => {
                    out.push(EngineCurve {
                        engine: e.clone(),
                        reference: "none (no independent reference)".into(),
                        floor: f64::INFINITY,
                        points: vec![],
                        anchor: None,
                        reach: vec![None; TARGETS.len()],
                    });
                    continue;
                }
            }
        };
        let mut points: Vec<Point> = Vec::new();
        for (k, s) in SWEEP.iter().enumerate() {
            let Some(r) = runs.get(&(e.clone(), Mode::Sweep(k as u8))) else {
                continue;
            };
            let err = if r.status.ok() {
                Some(
                    analyze::primary(c, r, &reference)
                        .0
                        .unwrap_or(f64::INFINITY),
                )
            } else {
                None
            };
            points.push(Point {
                setting: s.name.into(),
                ladder: s.ladder.into(),
                status: r.status,
                time_s: r.wall_s,
                raw_s: r.wall_s,
                proc_s: r.proc_s,
                load1: r.load1,
                points: r.points,
                err,
                robust: None,
                on_front: false,
            });
        }
        robust_and_front(&mut points, floor);
        let anchor = points
            .iter()
            .find(|p| p.setting == "sw_default" && p.status.ok() && p.raw_s > 0.0)
            .zip(main.get(&(c.meta.name.clone(), e.clone())))
            .map(|(p, &t)| t / p.raw_s);
        if let Some(a) = anchor {
            for p in points.iter_mut() {
                p.time_s = p.raw_s * a;
            }
        }
        let mut curve = EngineCurve {
            engine: e.clone(),
            reference: label,
            floor,
            points,
            anchor,
            reach: vec![],
        };
        curve.reach = TARGETS.iter().map(|&x| time_to(&curve, x)).collect();
        out.push(curve);
    }
    CaseCurves {
        name: c.meta.name.clone(),
        category: c.meta.category.clone(),
        description: c.meta.description.clone(),
        compare: c.meta.compare,
        truth: c.meta.has_truth(),
        engines: out,
    }
}

/// Fill `robust` (max error over the point and every tighter point of its ladder that ran,
/// clamped at `floor`) and mark the Pareto front (non-dominated in time and robust error).
fn robust_and_front(points: &mut [Point], floor: f64) {
    let err_of = |pts: &[Point], name: &str| {
        pts.iter()
            .find(|p| p.setting == name)
            .and_then(|p| p.err)
            .map(|e| e.max(floor))
    };
    for ladder in ladders() {
        let names: Vec<&str> = ladder.iter().map(|&i| SWEEP[i].name).collect();
        for (pos, name) in names.iter().enumerate() {
            let Some(own) = err_of(points, name) else {
                continue;
            };
            let worst = names[pos + 1..]
                .iter()
                .filter_map(|n| err_of(points, n))
                .fold(own, f64::max);
            if let Some(p) = points.iter_mut().find(|p| p.setting == *name) {
                p.robust = Some(worst);
            }
        }
    }
    let mut order: Vec<usize> = (0..points.len())
        .filter(|&i| points[i].robust.is_some_and(f64::is_finite))
        .collect();
    order.sort_by(|&a, &b| {
        points[a].time_s.total_cmp(&points[b].time_s).then(
            points[a]
                .robust
                .unwrap()
                .total_cmp(&points[b].robust.unwrap()),
        )
    });
    let mut best = f64::INFINITY;
    for i in order {
        let r = points[i].robust.unwrap();
        if r < best {
            points[i].on_front = true;
            best = r;
        }
    }
}

fn pct(x: f64) -> String {
    let p = 100.0 * x;
    if p >= 1.0 {
        format!("{p:.0}%")
    } else {
        let s = format!("{p:.6}");
        format!("{}%", s.trim_end_matches('0').trim_end_matches('.'))
    }
}

fn secs(t: Option<f64>) -> String {
    match t {
        None => "-".into(),
        Some(t) if t < 0.1 => format!("{:.1} ms", 1e3 * t),
        Some(t) => format!("{t:.2} s"),
    }
}

fn sci(e: Option<f64>) -> String {
    match e {
        None => "fail".into(),
        Some(e) if !e.is_finite() => "inf".into(),
        Some(e) => format!("{e:.1e}"),
    }
}

fn write_outputs(
    curves: &[CaseCurves],
    engines: &[String],
    infos: &[EngineInfo],
    opts: &Opts,
) -> Result<()> {
    let dir = opts.out_md.parent().context("output dir")?.to_path_buf();
    let plot_dir = dir.join("plots/pareto");
    std::fs::create_dir_all(&plot_dir)?;
    let others: Vec<&String> = engines.iter().filter(|e| *e != "tspice").collect();
    let pairs: Vec<PairTarget> = others
        .iter()
        .flat_map(|o| {
            let em = emulation_between(infos, "tspice", o);
            TARGETS
                .iter()
                .flat_map(move |&x| [false, true].map(|raw| pair_target(curves, o, x, em, raw)))
        })
        .collect();

    // ---- plots
    let ratio_png = ratio_plot(curves, &others, infos, &plot_dir)?;
    let agg_png = aggregate_plot(curves, engines, &plot_dir)?;
    let mut case_pngs: Vec<(String, String)> = Vec::new();
    for c in curves {
        if let Some(p) = case_plot(c, &plot_dir)? {
            case_pngs.push((c.name.clone(), p));
        }
    }

    // ---- summary (REPORT.md section)
    let loads: Vec<f64> = curves
        .iter()
        .flat_map(|c| c.engines.iter().flat_map(|e| e.points.iter()))
        .filter_map(|p| p.load1)
        .collect();
    let n_runs: usize = curves
        .iter()
        .flat_map(|c| c.engines.iter())
        .map(|e| e.points.len())
        .sum();
    let mut sm = String::new();
    let _ = writeln!(sm, "## Error vs runtime (Pareto)\n");
    let _ = writeln!(
        sm,
        "The tables above score every engine at its default settings, so they partly compare the defaults. Here each engine \
         is run on a ladder of {} accuracy settings (`reltol` 1e-2 to 1e-6, a max-step cap of span/100 to span/30 000, and \
         both together) on {} transient cases ({} runs), and engines are compared by the **time each needs to reach a given \
         error** on its own error-vs-runtime front. A setting counts as reaching an error only if every tighter setting of \
         the same ladder stays within it too, so lucky points don't count. Ratios are TurboSpice time / other engine's time \
         (<1 = TurboSpice faster), geometric mean over the cases both reached; for the Wine engines \"as run / native x86 \
         estimate\" as in Speed. The ladder runs were made on a heavily loaded machine (median load average {:.0}), which \
         inflated the engines' times unevenly, so each engine's times on a case are **anchored**: scaled so that its \
         default-settings point matches its timed default run in this report (same netlist). The anchored ratios rest on \
         each engine's *relative* cost of tighter settings, measured here, and on the absolute default-run times above; the \
         last column gives the unanchored ratio as measured. Details, per-case curves and the subset: [PARETO.md](PARETO.md). Method: \
         [METHODOLOGY.md](METHODOLOGY.md#9-error-vs-runtime-pareto).\n",
        SWEEP.len(),
        curves.len(),
        n_runs,
        percentile(&loads, 0.5)
    );
    let mut caveat = load_caveat(percentile(&loads, 0.5));
    for e in engines {
        let missing: Vec<&str> = curves
            .iter()
            .filter(|c| {
                c.engine(e)
                    .is_some_and(|ec| ec.points.is_empty() && ec.floor.is_finite())
            })
            .map(|c| c.name.as_str())
            .collect();
        if !missing.is_empty() {
            let _ = writeln!(
                caveat,
                "**Incomplete:** the {e} ladder was not run on {} of the cases ({}); they are left out of every \
                 comparison with {e}. Rerunning `--pareto` fills them in from the cache.\n",
                missing.len(),
                missing.join(", ")
            );
        }
    }
    sm.push_str(&caveat);
    pair_table(&mut sm, &pairs);
    let _ = writeln!(
        sm,
        "\n![Time to reach an error target, TurboSpice / other]({})\n",
        rel(&dir, &plot_dir.join(&ratio_png))
    );

    // ---- PARETO.md
    let mut m = String::new();
    let _ = writeln!(m, "# Error vs runtime (Pareto) benchmark\n");
    let _ = writeln!(
        m,
        "Generated {} on {} by `cargo run --release -p tspice-bench -- --pareto`. Method: \
         [METHODOLOGY.md](METHODOLOGY.md#9-error-vs-runtime-pareto). Raw data: [PARETO.json](PARETO.json). \
         Main report: [REPORT.md](REPORT.md).\n",
        opts.date, opts.machine
    );
    let _ = writeln!(
        m,
        "{} transient cases, {} engines, {} settings per engine, {} runs. Timed runs: fastest of {} for runs under {} s, \
         at most 2 Wine runs at a time; median 1-minute load average {:.1} (90th percentile {:.1}) on {} hardware threads.\n",
        curves.len(),
        engines.len(),
        SWEEP.len(),
        n_runs,
        opts.reps.max(1),
        REPEAT_BELOW_S,
        percentile(&loads, 0.5),
        percentile(&loads, 0.9),
        std::thread::available_parallelism().map_or(0, |n| n.get())
    );
    m.push_str(&caveat);
    let _ = writeln!(m, "## Time to reach an error target\n");
    let _ = writeln!(
        m,
        "Per error target X: *eligible* = cases both engines ran where X is above both references' floors, less the cases \
         where an engine that didn't reach X had a timed-out ladder point (in parentheses: the timeout may have hidden \
         the setting that reaches X, so the case is left out rather than counted against it); then how many \
         both reached, only TurboSpice, only the other engine, or neither (within the ladder); the geometric mean of \
         T_TurboSpice(X) / T_other(X) over the cases both reached; the same over the heavy cases (the slower engine needed \
         >= {HEAVY_S} s); and the cases where TurboSpice got there first. Times are anchored (see the load check below; \
         cases where either engine has no successful default run in the main report are left out); the last column is the \
         ratio of the times as measured here, over every case both reached.\n"
    );
    pair_table(&mut m, &pairs);
    let _ = writeln!(
        m,
        "\n![time ratio vs error target](plots/pareto/{ratio_png})\n\n\
         ![aggregate front](plots/pareto/{agg_png})\n"
    );
    let _ = writeln!(
        m,
        "The aggregate front: per engine and setting, the geometric mean over the cases every engine was scored on of the \
         run time (normalized by TurboSpice's default-settings time on the same case) and of the error (clamped at the \
         case's floor). A setting is shown only if it succeeded on all of those cases. Hollow markers are off the \
         engine's front.\n"
    );
    if let Some(t) = load_check(curves, engines, &dir) {
        let _ = writeln!(m, "{t}");
    }

    // per-case table
    let _ = writeln!(m, "## Per case\n");
    let _ = writeln!(
        m,
        "Per engine: error at the default settings, its (anchored) time, and the anchored time to reach 1% / 0.1% / 0.01% / 0.001% \
         error (`-`: not reached on the ladder; `n/a`: below the floor of that engine's reference). Floor: the smallest \
         error the reference resolves (analytic 1e-7; consensus: the Richardson distance of the reference run).\n"
    );
    let mut hdr = "| case | reference (TurboSpice) | floor |".to_string();
    let mut sep = "|---|---|---|".to_string();
    for e in engines {
        let _ = write!(hdr, " {e} default err | {e} default time |");
        sep.push_str("---|---|");
        for &x in &TARGETS {
            let _ = write!(hdr, " {e} T({}) |", pct(x));
            sep.push_str("---|");
        }
    }
    let _ = writeln!(m, "{hdr}\n{sep}");
    for c in curves {
        let ts = c.engine("tspice");
        let mut row = format!(
            "| {} | {} | {} |",
            c.name,
            ts.map_or("-".into(), |t| t.reference.clone()),
            ts.map_or("-".into(), |t| format!("{:.0e}", t.floor))
        );
        for e in engines {
            match c.engine(e) {
                Some(ec) if scored(ec) => {
                    let d = ec.points.iter().find(|p| p.setting == "sw_default");
                    let _ = write!(
                        row,
                        " {} | {} |",
                        sci(d.and_then(|p| p.err)),
                        secs(d.map(|p| p.time_s))
                    );
                    for (i, &x) in TARGETS.iter().enumerate() {
                        let cell = if x < ec.floor {
                            "n/a".into()
                        } else {
                            secs(ec.reach[i])
                        };
                        let _ = write!(row, " {cell} |");
                    }
                }
                Some(ec) if ec.points.is_empty() && ec.floor.is_infinite() => {
                    row.push_str(" no ref | |");
                    row.push_str(&" |".repeat(TARGETS.len()));
                }
                Some(ec) if ec.points.is_empty() => {
                    row.push_str(" not run | |");
                    row.push_str(&" |".repeat(TARGETS.len()));
                }
                Some(_) => {
                    row.push_str(" fail | |");
                    row.push_str(&" |".repeat(TARGETS.len()));
                }
                None => {
                    row.push_str(" - | |");
                    row.push_str(&" |".repeat(TARGETS.len()));
                }
            }
        }
        let _ = writeln!(m, "{row}");
    }

    // failures per setting
    let _ = writeln!(m, "\n## Failed ladder points\n");
    let _ = writeln!(
        m,
        "Runs that ended in an error, a time-step abort or a timeout ({} s cap per run). A failed point is left off the \
         front; it doesn't count against the looser settings of its ladder.\n",
        opts.timeout
    );
    let _ = writeln!(m, "| engine | failed / run | settings with failures |");
    let _ = writeln!(m, "|---|---|---|");
    for e in engines {
        let pts: Vec<&Point> = curves
            .iter()
            .filter_map(|c| c.engine(e))
            .flat_map(|c| c.points.iter())
            .collect();
        let mut by: BTreeMap<&str, usize> = BTreeMap::new();
        for p in pts.iter().filter(|p| !p.status.ok()) {
            *by.entry(p.setting.as_str()).or_default() += 1;
        }
        let list: Vec<String> = by.iter().map(|(k, v)| format!("{k} ({v})")).collect();
        let _ = writeln!(
            m,
            "| {e} | {} / {} | {} |",
            pts.iter().filter(|p| !p.status.ok()).count(),
            pts.len(),
            list.join(", ")
        );
    }

    // settings
    let _ = writeln!(m, "\n## Settings ladder\n");
    let _ = writeln!(
        m,
        "| setting | ladder | reltol | max step |\n|---|---|---|---|"
    );
    for s in SWEEP {
        let _ = writeln!(
            m,
            "| `{}` | {} | {} | {} |",
            s.name,
            s.ladder,
            s.reltol.map_or("default".into(), |r| format!(
                "{r:.0e} (vntol {:.0e})",
                1e-6 * r.min(1e-3) / 1e-3
            )),
            s.n.map_or("default".into(), |n| format!("span / {n}"))
        );
    }
    let _ = writeln!(m, "\n## Subset\n");
    let names: Vec<String> = curves
        .iter()
        .map(|c| {
            format!(
                "`{}` ({}{})",
                c.name,
                c.category,
                if c.truth { ", exact" } else { "" }
            )
        })
        .collect();
    let _ = writeln!(m, "{}\n", names.join(", "));

    let _ = writeln!(m, "## Per-case curves\n");
    let _ = writeln!(
        m,
        "x: run time; y: error vs the reference. Filled markers joined by a line: the engine's front (robust error); hollow: \
         every ladder point's own error; the large ringed marker is the default setting. Grey band: below the reference's \
         floor.\n"
    );
    for (name, p) in &case_pngs {
        let _ = writeln!(m, "### {name}\n\n![{name}](plots/pareto/{p})\n");
    }
    std::fs::write(&opts.out_md, &m)?;

    let js = ParetoJson {
        date: opts.date.clone(),
        machine: opts.machine.clone(),
        engines,
        settings: SWEEP
            .iter()
            .map(|s| serde_json::json!({"name": s.name, "ladder": s.ladder, "reltol": s.reltol, "n": s.n}))
            .collect(),
        targets: &TARGETS,
        pairs,
        cases: curves,
        summary_md: sm.clone(),
    };
    std::fs::write(
        opts.out_md.with_extension("json"),
        serde_json::to_string_pretty(&js)?,
    )?;
    splice_summary(&opts.main_report, &sm)?;
    eprintln!("wrote {}", opts.out_md.display());
    Ok(())
}

/// Load check: the default-settings ladder point is the same netlist as the main report's
/// timed default run, so the ratio of the two times shows how much the machine load during
/// this run inflated each engine's times (and so the ratios between engines).
fn load_check(curves: &[CaseCurves], engines: &[String], dir: &Path) -> Option<String> {
    let (main, main_load) = main_report_times(dir);
    if main.is_empty() {
        return None;
    }
    let main_time = |case: &str, e: &str| main.get(&(case.to_string(), e.to_string())).copied();
    let mut m = String::new();
    let _ = writeln!(
        m,
        "### Load check and anchoring\n\nThe default-settings ladder point runs the same netlist as the main report's timed \
         default run (made at a median load average of {:.1}). Per engine, over the cases of this subset: the geometric mean \
         of (time here / time in the main report), and the default-settings time ratio TurboSpice / engine here and in the \
         main report. Uneven inflation shifts every as-measured ratio, which is why the headline tables use anchored times \
         (each engine's ladder times on a case scaled by main-report default time / default time here).\n",
        percentile(&main_load, 0.5)
    );
    let _ = writeln!(
        m,
        "| engine | cases | time here / main report | TurboSpice / engine, default settings, here | same, main report |\n|---|---|---|---|---|"
    );
    for e in engines {
        let (mut infl, mut here, mut mainr) = (Vec::new(), Vec::new(), Vec::new());
        for c in curves {
            let d = |eng: &str| {
                c.engine(eng)?
                    .points
                    .iter()
                    .find(|p| p.setting == "sw_default" && p.status.ok())
                    .map(|p| p.raw_s)
            };
            let (Some(t), Some(tm)) = (d(e), main_time(&c.name, e)) else {
                continue;
            };
            infl.push(t / tm);
            if let (Some(ts), Some(tsm)) = (d("tspice"), main_time(&c.name, "tspice")) {
                here.push(ts / t);
                mainr.push(tsm / tm);
            }
        }
        let f = |x: Option<f64>| x.map_or("-".into(), |x| format!("{x:.2}"));
        let _ = writeln!(
            m,
            "| {e} | {} | {} | {} | {} |",
            infl.len(),
            f(geomean(&infl)),
            f(geomean(&here)),
            f(geomean(&mainr))
        );
    }
    Some(m)
}

/// A warning paragraph when the ladder ran on a loaded machine (empty otherwise).
fn load_caveat(median_load: f64) -> String {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
    if median_load.is_nan() || median_load <= threads {
        return String::new();
    }
    format!(
        "**Provisional speed numbers.** The ladder ran at a median load average of {median_load:.0} on {threads:.0} \
         hardware threads (the machine was shared with other jobs), so every engine's times were inflated several-fold \
         and unevenly (see the load check in PARETO.md). Which errors each engine reaches, and at which settings, does not \
         depend on load; the time ratios do, even anchored. Re-time on a quiet machine with \
         `cargo run --release -p tspice-bench -- --pareto --force all` (the reference runs stay cached).\n\n"
    )
}

fn rel(base: &Path, p: &Path) -> String {
    p.strip_prefix(base)
        .map(|r| r.display().to_string())
        .unwrap_or_else(|_| p.display().to_string())
}

/// Anchored rows, with the as-measured ratio of the matching raw row as the last column.
fn pair_table(m: &mut String, pairs: &[PairTarget]) {
    let _ = writeln!(
        m,
        "| TurboSpice vs | error target | eligible (left out: timeouts) | both reached | only TurboSpice | only other | neither | time ratio (as run / native x86 est.) | heavy cases | TurboSpice first | as measured under load (unanchored) |"
    );
    let _ = writeln!(m, "|---|---|---|---|---|---|---|---|---|---|---|");
    for p in pairs.iter().filter(|p| !p.raw) {
        let raw = pairs
            .iter()
            .find(|r| r.raw && r.other == p.other && r.target == p.target);
        let em = p
            .ratio
            .zip(p.ratio_native)
            .map_or(1.0, |(a, b)| if a > 0.0 { b / a } else { 1.0 });
        let _ = writeln!(
            m,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            p.other,
            pct(p.target),
            if p.unknown > 0 {
                format!("{} ({})", p.eligible, p.unknown)
            } else {
                p.eligible.to_string()
            },
            p.both,
            p.only_tspice,
            p.only_other,
            p.neither,
            speed_cell(p.ratio, em),
            if p.heavy_n > 0 {
                format!("{} ({} cases)", speed_cell(p.heavy_ratio, em), p.heavy_n)
            } else {
                "-".into()
            },
            if p.both > 0 {
                format!("{}/{}", p.tspice_faster, p.both)
            } else {
                "-".into()
            },
            raw.map_or("-".into(), |r| format!(
                "{} ({} cases)",
                speed_cell(r.ratio, em),
                r.both
            ))
        );
    }
}

pub const BEGIN: &str = "<!-- pareto:begin -->";
pub const END: &str = "<!-- pareto:end -->";

/// The summary wrapped in markers, as it appears in REPORT.md.
pub fn wrapped(summary: &str) -> String {
    format!("{BEGIN}\n{}\n{END}\n", summary.trim_end())
}

/// Replace the marked section of REPORT.md, or insert it before "## Reference validation".
fn splice_summary(report: &Path, summary: &str) -> Result<()> {
    let Ok(text) = std::fs::read_to_string(report) else {
        return Ok(());
    };
    let block = wrapped(summary);
    let out = if let (Some(a), Some(b)) = (text.find(BEGIN), text.find(END)) {
        let mut b = b + END.len();
        if text[b..].starts_with('\n') {
            b += 1;
        }
        format!("{}{}{}", &text[..a], block, &text[b..])
    } else if let Some(i) = text.find("\n## Reference validation") {
        format!("{}\n{}{}", &text[..i], block, &text[i..])
    } else {
        format!("{}\n{}", text.trim_end(), block)
    };
    std::fs::write(report, out)?;
    Ok(())
}

/// The summary from a previous `--pareto` run (PARETO.json next to the report), for the
/// main report generator.
pub fn load_summary(dir: &Path) -> Option<String> {
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("PARETO.json")).ok()?).ok()?;
    v.get("summary_md")?.as_str().map(str::to_string)
}

// ---------------------------------------------------------------- plots

fn style_series(e: &str) -> (String, svgplot::Marker) {
    let (c, m) = svgplot::engine_style(e);
    (c.to_string(), m)
}

fn case_plot(c: &CaseCurves, dir: &Path) -> Result<Option<String>> {
    let mut series = Vec::new();
    let mut floor = 0.0f64;
    for ec in &c.engines {
        if !scored(ec) {
            continue;
        }
        floor = floor.max(ec.floor);
        let (color, mk) = style_series(&ec.engine);
        let label = svgplot::engine_label(&ec.engine).to_string();
        series.push(Series {
            label: format!("{label} (all points)"),
            color: color.clone(),
            marker: Some(mk),
            points: ec
                .points
                .iter()
                .filter_map(|p| Some((p.time_s, p.err?.max(ec.floor))))
                .collect(),
            line: false,
            dashed: false,
            faint: true,
            marker_size: 3.5,
            legend: false,
        });
        let mut front: Vec<(f64, f64)> = ec
            .points
            .iter()
            .filter(|p| p.on_front)
            .filter_map(|p| Some((p.time_s, p.robust?)))
            .collect();
        front.sort_by(|a, b| a.0.total_cmp(&b.0));
        series.push(Series {
            label,
            color: color.clone(),
            marker: Some(mk),
            points: staircase(&front),
            line: true,
            dashed: false,
            faint: false,
            marker_size: 0.0,
            legend: true,
        });
        series.push(Series {
            label: String::new(),
            color: color.clone(),
            marker: Some(mk),
            points: front,
            line: false,
            dashed: false,
            faint: false,
            marker_size: 4.5,
            legend: false,
        });
        if let Some(d) = ec
            .points
            .iter()
            .find(|p| p.setting == "sw_default")
            .and_then(|p| Some((p.time_s, p.err?.max(ec.floor))))
        {
            series.push(Series {
                label: String::new(),
                color,
                marker: Some(mk),
                points: vec![d],
                line: false,
                dashed: false,
                faint: false,
                marker_size: 7.5,
                legend: false,
            });
        }
    }
    if series.is_empty() {
        return Ok(None);
    }
    let reference = c
        .engine("tspice")
        .map_or(String::new(), |t| t.reference.clone());
    let chart = Chart {
        title: format!("{}: error vs run time", c.name),
        subtitle: format!(
            "{} ({}); reference: {}",
            c.description,
            c.category,
            if c.truth { "exact" } else { &reference }
        ),
        xlabel: "run time, anchored to the main report's default run (s; LTspice/QSPICE: own elapsed time under Wine)".into(),
        ylabel: if c.compare == Compare::Waveform {
            "waveform error (RMS, % of range)".into()
        } else {
            "error (worst feature / waveform, relative)".into()
        },
        x_fmt: AxisFmt::Seconds,
        y_fmt: AxisFmt::Percent,
        series,
        rules: TARGETS
            .iter()
            .map(|&x| Rule {
                horizontal: true,
                at: x,
                label: pct(x),
            })
            .collect(),
        shade_below: (floor > ANALYTIC_FLOOR)
            .then(|| (floor, "below the reference's accuracy".into())),
        x_reversed: false,
        width: 860.0,
        height: 440.0,
        x_range: None,
        y_range: None,
    };
    Ok(Some(chart.write(dir, &c.name)?))
}

/// Staircase through the front points: a vertical drop at each faster-and-better point, so
/// the line shows the best error reachable within a time budget.
fn staircase(front: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for (i, &(t, e)) in front.iter().enumerate() {
        if i > 0 {
            out.push((t, front[i - 1].1));
        }
        out.push((t, e));
    }
    out
}

fn ratio_plot(
    curves: &[CaseCurves],
    others: &[&String],
    infos: &[EngineInfo],
    dir: &Path,
) -> Result<String> {
    let grid: Vec<f64> = (0..=16)
        .map(|i| 10f64.powf(-1.0 - 0.25 * i as f64))
        .collect();
    let mut series = Vec::new();
    for o in others {
        let (color, mk) = style_series(o);
        let em = emulation_between(infos, "tspice", o);
        let pts: Vec<(f64, f64)> = grid
            .iter()
            .filter_map(|&x| {
                let p = pair_target(curves, o, x, em, false);
                (p.both >= 3).then_some((x, p.ratio?))
            })
            .collect();
        series.push(Series {
            label: format!("vs {}", svgplot::engine_label(o)),
            color: color.clone(),
            marker: Some(mk),
            points: pts.clone(),
            line: true,
            dashed: false,
            faint: false,
            marker_size: 4.0,
            legend: true,
        });
        if (em - 1.0).abs() > 1e-9 {
            series.push(Series {
                label: format!("vs {} (native x86 est.)", svgplot::engine_label(o)),
                color,
                marker: None,
                points: pts.iter().map(|&(x, r)| (x, r * em)).collect(),
                line: true,
                dashed: true,
                faint: false,
                marker_size: 0.0,
                legend: true,
            });
        }
    }
    let chart = Chart {
        title: "Time to reach an error target: TurboSpice / other engine".into(),
        subtitle: "geometric mean over the cases both engines reached (at least 3); below 1 = TurboSpice faster".into(),
        xlabel: "error target (tighter to the right)".into(),
        ylabel: "time ratio TurboSpice / other".into(),
        x_fmt: AxisFmt::Percent,
        y_fmt: AxisFmt::Ratio,
        series,
        rules: vec![Rule {
            horizontal: true,
            at: 1.0,
            label: "equal time".into(),
        }],
        shade_below: None,
        x_reversed: true,
        width: 860.0,
        height: 440.0,
        x_range: Some((1e-5, 1e-1)),
        y_range: None,
    };
    chart.write(dir, "time_ratio_vs_error")
}

fn aggregate_plot(curves: &[CaseCurves], engines: &[String], dir: &Path) -> Result<String> {
    // cases scored on every engine that supports them, with a TurboSpice default time
    let common: Vec<&CaseCurves> = curves
        .iter()
        .filter(|c| {
            engines.iter().all(|e| c.engine(e).is_some_and(scored))
                && c.engine("tspice").is_some_and(|t| {
                    t.points
                        .iter()
                        .any(|p| p.setting == "sw_default" && p.status.ok())
                })
        })
        .collect();
    let mut series = Vec::new();
    for e in engines {
        let (color, mk) = style_series(e);
        let mut pts: Vec<(String, f64, f64)> = Vec::new();
        for s in SWEEP {
            let mut ts = Vec::new();
            let mut es = Vec::new();
            let mut ok = true;
            for c in &common {
                let ec = c.engine(e).unwrap();
                let base = c
                    .engine("tspice")
                    .and_then(|t| t.points.iter().find(|p| p.setting == "sw_default"))
                    .map(|p| p.time_s)
                    .unwrap_or(f64::NAN);
                match ec
                    .points
                    .iter()
                    .find(|p| p.setting == s.name)
                    .and_then(|p| Some((p.time_s, p.err?)))
                {
                    Some((t, err)) if err.is_finite() => {
                        ts.push(t / base);
                        es.push(err.max(ec.floor));
                    }
                    _ => ok = false,
                }
            }
            if ok
                && !common.is_empty()
                && let (Some(t), Some(er)) = (geomean(&ts), geomean(&es))
            {
                pts.push((s.name.to_string(), t, er));
            }
        }
        // front
        let mut sorted = pts.clone();
        sorted.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut front = Vec::new();
        let mut best = f64::INFINITY;
        for p in &sorted {
            if p.2 < best {
                best = p.2;
                front.push((p.1, p.2));
            }
        }
        let label = svgplot::engine_label(e).to_string();
        series.push(Series {
            label: String::new(),
            color: color.clone(),
            marker: Some(mk),
            points: pts.iter().map(|p| (p.1, p.2)).collect(),
            line: false,
            dashed: false,
            faint: true,
            marker_size: 3.5,
            legend: false,
        });
        series.push(Series {
            label: label.clone(),
            color: color.clone(),
            marker: Some(mk),
            points: staircase(&front),
            line: true,
            dashed: false,
            faint: false,
            marker_size: 0.0,
            legend: true,
        });
        series.push(Series {
            label: String::new(),
            color: color.clone(),
            marker: Some(mk),
            points: front,
            line: false,
            dashed: false,
            faint: false,
            marker_size: 4.5,
            legend: false,
        });
        if let Some(d) = pts.iter().find(|p| p.0 == "sw_default") {
            series.push(Series {
                label: String::new(),
                color,
                marker: Some(mk),
                points: vec![(d.1, d.2)],
                line: false,
                dashed: false,
                faint: false,
                marker_size: 7.5,
                legend: false,
            });
        }
    }
    let chart = Chart {
        title: format!(
            "Aggregate error vs run time ({} cases scored on every engine)",
            common.len()
        ),
        subtitle: "geometric means per setting; large marker = default settings".into(),
        xlabel: "run time / TurboSpice default-settings time (anchored, as run)".into(),
        ylabel: "error (geometric mean)".into(),
        x_fmt: AxisFmt::Ratio,
        y_fmt: AxisFmt::Percent,
        series,
        rules: vec![],
        shade_below: None,
        x_reversed: false,
        width: 860.0,
        height: 440.0,
        x_range: None,
        y_range: None,
    };
    chart.write(dir, "aggregate_front")
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::Status;

    fn pt(name: &str, t: f64, err: Option<f64>) -> Point {
        Point {
            setting: name.into(),
            ladder: SWEEP.iter().find(|s| s.name == name).unwrap().ladder.into(),
            status: if err.is_some() {
                Status::Ok
            } else {
                Status::Timestep
            },
            time_s: t,
            raw_s: t,
            proc_s: None,
            load1: None,
            points: 0,
            err,
            robust: None,
            on_front: false,
        }
    }

    #[test]
    fn robust_error_and_front() {
        // rt1e-2 is "lucky" (1e-5) but tighter settings are worse: its robust error is the
        // worst of the tighter ones.
        let mut p = vec![
            pt("sw_rt1e-2", 0.01, Some(1e-5)),
            pt("sw_default", 0.02, Some(1e-3)),
            pt("sw_rt1e-4", 0.04, Some(1e-4)),
            pt("sw_rt1e-6", 0.08, None), // failed: ignored
            pt("sw_n1k", 0.03, Some(2e-3)),
            pt("sw_n30k", 0.5, Some(1e-6)),
        ];
        robust_and_front(&mut p, 1e-7);
        assert_eq!(p[0].robust, Some(1e-3));
        assert_eq!(p[1].robust, Some(1e-3));
        assert_eq!(p[2].robust, Some(1e-4));
        assert_eq!(p[3].robust, None);
        assert_eq!(p[4].robust, Some(2e-3));
        let front: Vec<&str> = p
            .iter()
            .filter(|x| x.on_front)
            .map(|x| x.setting.as_str())
            .collect();
        assert_eq!(front, vec!["sw_rt1e-2", "sw_rt1e-4", "sw_n30k"]);
        let c = EngineCurve {
            engine: "tspice".into(),
            reference: "analytic".into(),
            floor: 1e-7,
            points: p,
            anchor: None,
            reach: vec![],
        };
        assert_eq!(time_to(&c, 1e-2), Some(0.01));
        assert_eq!(time_to(&c, 1e-4), Some(0.04));
        assert_eq!(time_to(&c, 1e-5), Some(0.5));
        assert_eq!(time_to(&c, 1e-8), None);
        // without an anchor there is no anchored time; the raw time is the measured one
        assert_eq!(time_to_mode(&c, 1e-2, false), None);
        assert_eq!(time_to_mode(&c, 1e-2, true), Some(0.01));
        let c = EngineCurve {
            anchor: Some(0.5),
            ..c
        };
        // time_s already holds the anchored time; raw divides the anchor back out
        assert_eq!(time_to_mode(&c, 1e-2, false), Some(0.01));
        assert_eq!(time_to_mode(&c, 1e-2, true), Some(0.02));
    }

    #[test]
    fn floor_clamps() {
        let mut p = vec![pt("sw_default", 0.02, Some(1e-9))];
        robust_and_front(&mut p, 1e-4);
        assert_eq!(p[0].robust, Some(1e-4));
    }

    #[test]
    fn splice_replaces_or_inserts() {
        let d = std::env::temp_dir().join(format!("tsb_pareto_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("R.md");
        std::fs::write(&f, "# R\n\n## Speed\n\nx\n\n## Reference validation\n\ny\n").unwrap();
        splice_summary(&f, "## Error vs runtime (Pareto)\n\nA\n").unwrap();
        let t = std::fs::read_to_string(&f).unwrap();
        assert!(t.contains("x\n\n<!-- pareto:begin -->\n## Error vs runtime (Pareto)\n\nA\n<!-- pareto:end -->\n\n## Reference validation"), "{t}");
        splice_summary(&f, "## Error vs runtime (Pareto)\n\nB\n").unwrap();
        let t = std::fs::read_to_string(&f).unwrap();
        assert!(t.contains("\nB\n") && !t.contains("\nA\n"), "{t}");
        assert_eq!(t.matches(BEGIN).count(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn staircase_shape() {
        let s = staircase(&[(1.0, 1e-2), (2.0, 1e-3)]);
        assert_eq!(s, vec![(1.0, 1e-2), (2.0, 1e-2), (2.0, 1e-3)]);
    }
}
