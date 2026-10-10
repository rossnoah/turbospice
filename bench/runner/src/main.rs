//! `tspice-bench`: run the benchmark circuit set on several SPICE engines and score them.
//!
//! ```text
//! cargo run --release -p tspice-bench -- --engines tspice,ltspice,ngspice --report docs/bench/REPORT.md
//! ```
//!
//! See docs/bench/METHODOLOGY.md for what is measured and how verdicts are reached.

mod analyze;
mod cache;
mod case;
mod dialect;
mod engine;
mod metrics;
mod pareto;
mod report;
mod svgplot;
mod truth;
mod wave;

use anyhow::{Context, Result};
use case::{Analysis, Case};
use clap::Parser;
use dialect::Mode;
use engine::{Ctx, EngineInfo, RunResult};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Parser)]
#[command(about = "TurboSpice multi-engine benchmark")]
struct Args {
    /// Engines to run (tspice, ltspice, ngspice, xyce). Default: all that are available.
    #[arg(long, value_delimiter = ',')]
    engines: Vec<String>,
    /// Only cases whose "category/name" contains one of these substrings.
    #[arg(long, value_delimiter = ',')]
    filter: Vec<String>,
    /// Markdown report path (a .json with the same stem is written next to it).
    #[arg(long, default_value = "docs/bench/REPORT.md")]
    report: PathBuf,
    /// Circuit directory.
    #[arg(long, default_value = "bench/circuits")]
    circuits: PathBuf,
    /// Cache directory.
    #[arg(long, default_value = "bench/.cache")]
    cache: PathBuf,
    /// Parallel jobs for the reference runs of the native engines.
    #[arg(long, default_value_t = 8)]
    jobs: usize,
    /// Parallel LTspice runs (Wine; keep small).
    #[arg(long, default_value_t = 2)]
    lt_jobs: usize,
    /// Skip the high-precision reference runs.
    #[arg(long)]
    no_tight: bool,
    /// Ignore the cache for these engines (or "all").
    #[arg(long, value_delimiter = ',')]
    force: Vec<String>,
    /// Ignore the cache for the default (timed) runs of these engines (or "all"); the
    /// reference runs stay cached. Use it to re-measure speed.
    #[arg(long, value_delimiter = ',')]
    force_default: Vec<String>,
    /// Run each timed default run this many times and keep the fastest (runs over 30 s
    /// are not repeated).
    #[arg(long, default_value_t = 1)]
    timing_reps: usize,
    /// Timing calibration written by bench/calib/calibrate.py (emulation factor of LTspice).
    #[arg(long, default_value = "docs/bench/CALIBRATION.json")]
    calibration: PathBuf,
    /// Number of worst cases to plot.
    #[arg(long, default_value_t = 8)]
    plots: usize,
    /// TurboSpice binary.
    #[arg(long, default_value = "target/release/tspice")]
    tspice: PathBuf,
    /// Don't run anything: score only what is already in the cache.
    #[arg(long)]
    cached_only: bool,
    /// Only run the engines (fill the cache); don't write a report.
    #[arg(long)]
    no_report: bool,
    /// Error-vs-runtime (Pareto) evaluation instead of the default-settings benchmark: run
    /// every engine on the accuracy-setting ladder (`dialect::SWEEP`) on the transient cases
    /// of the representative subset (`pareto::SUBSET`, or the `--filter` matches), write
    /// docs/bench/PARETO.md/.json and plots/pareto/, and splice the summary into the report.
    #[arg(long)]
    pareto: bool,
    /// Pareto mode: timed runs under 2 s are repeated this many times (fastest kept).
    #[arg(long, default_value_t = 3)]
    pareto_reps: usize,
    /// Pareto mode: cases run concurrently (each lane runs one engine at a time; max 2).
    #[arg(long, default_value_t = 2)]
    pareto_lanes: usize,
    /// Pareto mode: time limit per ladder run, seconds.
    #[arg(long, default_value_t = 120.0)]
    pareto_timeout: f64,
    /// Pareto mode: output markdown (a .json with the same stem is written next to it).
    #[arg(long, default_value = "docs/bench/PARETO.md")]
    pareto_out: PathBuf,
    /// Checkout holding the local oracles (re/scripts/*-run and re/runtime). Default: this
    /// checkout. Set it to the main checkout when running from a separate working copy.
    #[arg(long)]
    oracle_root: Option<PathBuf>,
    /// Read-only second cache consulted on a miss (e.g. the main checkout's bench/.cache).
    #[arg(long)]
    ref_cache: Option<PathBuf>,
}

fn repo_root() -> PathBuf {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    here.parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or(here)
}

fn now_string() -> String {
    let o = std::process::Command::new("date")
        .arg("+%Y-%m-%d %H:%M %Z")
        .output();
    o.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn machine_string() -> String {
    let cpu = std::process::Command::new("sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let n = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    format!(
        "{} ({} threads), {}",
        if cpu.is_empty() {
            "unknown CPU".into()
        } else {
            cpu
        },
        n,
        std::env::consts::OS
    )
}

struct Job<'a> {
    case: &'a Case,
    engine: String,
    mode: Mode,
    key: String,
}

fn job_key(info: &EngineInfo, stamp: &str, case: &Case, mode: Mode) -> String {
    let net = dialect::translate(&info.name, mode, case);
    let sigs = case.needed_signals().join(",");
    format!(
        "{:016x}",
        cache::fnv64(&[
            info.name.as_bytes(),
            info.version.as_bytes(),
            stamp.as_bytes(),
            net.as_bytes(),
            sigs.as_bytes()
        ])
    )
}

fn binary_stamp(p: &Path) -> String {
    std::fs::metadata(p)
        .ok()
        .map(|m| {
            let t = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs());
            format!("{}:{}", m.len(), t)
        })
        .unwrap_or_default()
}

fn main() -> Result<()> {
    let args = Args::parse();
    let root = repo_root();
    let abs = |p: &Path| {
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            root.join(p)
        }
    };
    let ctx = Ctx {
        tspice: abs(&args.tspice),
        work: abs(Path::new("bench/work")),
        oracle: args
            .oracle_root
            .as_deref()
            .map_or_else(|| root.clone(), abs),
    };
    std::fs::create_dir_all(&ctx.work)?;
    let cache = cache::Cache {
        dir: abs(&args.cache),
        fallback: args.ref_cache.as_deref().map(abs),
    };
    let cases = case::load_cases(&abs(&args.circuits), &args.filter)?;
    eprintln!("{} cases", cases.len());

    let wanted: Vec<String> = if args.engines.is_empty() {
        engine::ALL_ENGINES.iter().map(|s| s.to_string()).collect()
    } else {
        args.engines.clone()
    };
    let mut infos: Vec<EngineInfo> = Vec::new();
    for e in engine::ALL_ENGINES
        .iter()
        .map(|s| s.to_string())
        .chain(wanted.iter().cloned())
    {
        if infos.iter().any(|i| i.name == e) {
            continue;
        }
        let mut i = engine::detect(&ctx, &e);
        if i.available && !wanted.contains(&e) {
            i.note = "available, not selected for this run".into();
        }
        eprintln!(
            "engine {:8} available={} {} {}",
            i.name, i.available, i.version, i.note
        );
        infos.push(i);
    }
    let engines: Vec<String> = wanted
        .iter()
        .filter(|e| infos.iter().any(|i| &i.name == *e && i.available))
        .cloned()
        .collect();
    // Emulation factor of LTspice (x86-64 under Rosetta 2), from the calibration run.
    let calibration: Option<serde_json::Value> = std::fs::read_to_string(abs(&args.calibration))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok());
    if let Some(f) = calibration
        .as_ref()
        .and_then(|c| c.pointer("/summary/emulation_factor"))
        .and_then(|v| v.as_f64())
    {
        eprintln!("LTspice emulation factor (Rosetta 2): {f:.2}");
        for i in infos.iter_mut().filter(|i| engine::is_wine(&i.name)) {
            i.emulation = Some(f);
        }
    }
    let info_of = |e: &str| infos.iter().find(|i| i.name == e).unwrap().clone();
    let stamps: BTreeMap<String, String> = engines
        .iter()
        .map(|e| {
            (
                e.clone(),
                if e == "tspice" {
                    binary_stamp(&ctx.tspice)
                } else {
                    String::new()
                },
            )
        })
        .collect();

    if args.pareto {
        let opts = pareto::Opts {
            reps: args.pareto_reps,
            lanes: args.pareto_lanes.min(args.lt_jobs.max(1)),
            jobs: args.jobs,
            lt_jobs: args.lt_jobs,
            timeout: args.pareto_timeout,
            out_md: abs(&args.pareto_out),
            main_report: abs(&args.report),
            force: args.force.clone(),
            cached_only: args.cached_only,
            date: now_string(),
            machine: machine_string(),
        };
        return pareto::run(
            &ctx,
            &cache,
            &cases,
            !args.filter.is_empty(),
            &engines,
            &infos,
            &stamps,
            &opts,
        );
    }

    // ---- plan jobs
    let mut results: BTreeMap<String, analyze::Runs> = BTreeMap::new();
    let mut todo: Vec<Job> = Vec::new();
    for c in &cases {
        let mut modes = vec![Mode::Default];
        if !args.no_tight {
            modes.extend(dialect::reference_modes(c));
        }
        for e in &engines {
            if !c.supports(e) {
                continue;
            }
            let info = info_of(e);
            let score_only = engine::SCORE_ONLY.contains(&e.as_str());
            for &m in modes.iter().filter(|&&m| m == Mode::Default || !score_only) {
                let key = job_key(&info, &stamps[e], c, m);
                let forced = args.force.iter().any(|f| f == e || f == "all")
                    || (m == Mode::Default
                        && args.force_default.iter().any(|f| f == e || f == "all"));
                if !forced && let Some(r) = cache.get(e, c.name(), m.name(), &key) {
                    results
                        .entry(c.name().to_string())
                        .or_default()
                        .insert((e.clone(), m), r);
                    continue;
                }
                if args.cached_only {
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
    eprintln!(
        "{} runs to do ({} cached)",
        todo.len(),
        results.values().map(|r| r.len()).sum::<usize>()
    );
    let results = Mutex::new(results);
    let done = AtomicUsize::new(0);
    let total = todo.len();
    let record = |j: &Job, r: Result<RunResult>| {
        let n = done.fetch_add(1, Ordering::SeqCst) + 1;
        match r {
            Ok(r) => {
                eprintln!(
                    "[{n}/{total}] {:8} {:7} {:28} {:?} {:.3}s {}",
                    j.engine,
                    j.mode.name(),
                    j.case.name(),
                    r.status,
                    r.wall_s,
                    r.message.chars().take(80).collect::<String>()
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

    // Phase A: default runs, one at a time (clean timings). Interleaved case by case, so
    // every engine sees about the same machine load on the same circuit.
    for c in &cases {
        for j in todo
            .iter()
            .filter(|j| j.mode == Mode::Default && j.case.name() == c.name())
        {
            let info = info_of(&j.engine);
            let timeout = j.case.meta.timeout();
            let mut r = engine::run(&ctx, &info, j.case, j.mode, timeout);
            for _ in 1..args.timing_reps.max(1) {
                let Ok(best) = r.as_mut() else { break };
                if !best.status.ok() || best.wall_s > 30.0 {
                    break;
                }
                if let Ok(again) = engine::run(&ctx, &info, j.case, j.mode, timeout)
                    && again.status.ok()
                {
                    keep_fastest(best, &again);
                }
            }
            record(j, r);
        }
    }
    // Phase B: reference runs in parallel (LTspice in its own small pool).
    // Reference-run timeout: 100x the engine's own default run, within [120 s, 3x case timeout].
    let ref_timeout = |j: &Job| -> f64 {
        let r = results.lock().unwrap();
        let d = r
            .get(j.case.name())
            .and_then(|m| m.get(&(j.engine.clone(), Mode::Default)))
            .map_or(0.0, |r| r.wall_s);
        (100.0 * d).clamp(120.0, 3.0 * j.case.meta.timeout())
    };
    let refs: Vec<&Job> = todo.iter().filter(|j| j.mode != Mode::Default).collect();
    let (lt, native): (Vec<&Job>, Vec<&Job>) =
        refs.into_iter().partition(|j| engine::is_wine(&j.engine));
    std::thread::scope(|s| {
        let lt_pool = rayon::ThreadPoolBuilder::new()
            .num_threads(args.lt_jobs.max(1))
            .build()
            .unwrap();
        let nat_pool = rayon::ThreadPoolBuilder::new()
            .num_threads(args.jobs.max(1))
            .build()
            .unwrap();
        let rec = &record;
        let ref_timeout = &ref_timeout;
        let ctx = &ctx;
        let info_of = &info_of;
        s.spawn(move || {
            use rayon::prelude::*;
            lt_pool.install(|| {
                lt.par_iter().for_each(|j| {
                    rec(
                        j,
                        engine::run(ctx, &info_of(&j.engine), j.case, j.mode, ref_timeout(j)),
                    )
                })
            });
        });
        s.spawn(move || {
            use rayon::prelude::*;
            // biggest first so the long ones overlap
            let mut native = native;
            native.sort_by_key(|j| std::cmp::Reverse(j.case.netlist.len()));
            nat_pool.install(|| {
                native.par_iter().for_each(|j| {
                    rec(
                        j,
                        engine::run(ctx, &info_of(&j.engine), j.case, j.mode, ref_timeout(j)),
                    )
                })
            });
        });
    });
    if args.no_report {
        return Ok(());
    }

    // ---- score
    let results = results.into_inner().unwrap();
    let empty = analyze::Runs::new();
    let reports: Vec<analyze::CaseReport> = {
        use rayon::prelude::*;
        cases
            .par_iter()
            .map(|c| analyze::score_case(c, results.get(c.name()).unwrap_or(&empty), &engines))
            .collect()
    };

    // ---- plots of the worst TurboSpice cases
    let report_path = abs(&args.report);
    let report_dir = report_path.parent().context("report dir")?.to_path_buf();
    let plot_dir = report_dir.join("plots");
    std::fs::create_dir_all(&plot_dir)?;
    let mut worst: Vec<(f64, usize)> = reports
        .iter()
        .enumerate()
        .filter_map(|(i, r)| {
            let t = r.engines.iter().find(|s| s.engine == "tspice")?;
            Some((t.err? / r.tol, i))
        })
        .filter(|(e, _)| e.is_finite())
        .collect();
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut plots = Vec::new();
    for &(_, i) in worst.iter().take(args.plots) {
        let c = &cases[i];
        let r = &reports[i];
        match plot_case(
            &ctx,
            c,
            r,
            results.get(c.name()).unwrap_or(&empty),
            &engines,
            &plot_dir,
        ) {
            Ok(Some(p)) => plots.push((c.name().to_string(), format!("plots/{}", p))),
            Ok(None) => {}
            Err(e) => eprintln!("plot {}: {e:#}", c.name()),
        }
    }

    // ---- write
    let inp = report::ReportInput {
        cases: &reports,
        engines: &engines,
        infos: &infos,
        date: now_string(),
        machine: machine_string(),
        plots,
        total_cases: cases.len(),
        calibration: calibration.as_ref(),
        pareto: pareto::load_summary(&report_dir),
    };
    let md = report::markdown(&inp);
    std::fs::write(&report_path, &md)?;
    let all: Vec<&analyze::CaseReport> = reports.iter().collect();
    let mut categories: BTreeMap<String, BTreeMap<String, report::EngineCat>> = BTreeMap::new();
    let mut cats: Vec<String> = reports.iter().map(|r| r.category.clone()).collect();
    cats.sort();
    cats.dedup();
    cats.push("ALL".into());
    for cat in &cats {
        let cs: Vec<&analyze::CaseReport> = reports
            .iter()
            .filter(|r| cat == "ALL" || &r.category == cat)
            .collect();
        for e in &engines {
            categories
                .entry(cat.clone())
                .or_default()
                .insert(e.clone(), report::engine_cat(&cs, e, &engines));
        }
    }
    let js = report::JsonReport {
        date: inp.date.clone(),
        machine: inp.machine.clone(),
        engines: infos
            .iter()
            .map(|i| serde_json::json!({"name": i.name, "available": i.available, "version": i.version, "emulation": i.emulation, "note": i.note}))
            .collect(),
        pairs: engines
            .iter()
            .filter(|e| *e != "tspice")
            .map(|o| {
                report::pair_stats(
                    &all,
                    "tspice",
                    o,
                    report::emulation_between(&infos, "tspice", o),
                )
            })
            .collect(),
        categories,
        cases: &reports,
        calibration: calibration.clone(),
    };
    std::fs::write(
        report_path.with_extension("json"),
        serde_json::to_string_pretty(&js)?,
    )?;
    eprintln!("wrote {}", report_path.display());
    // console headline
    for o in engines.iter().filter(|e| *e != "tspice") {
        let p = report::pair_stats(
            &all,
            "tspice",
            o,
            report::emulation_between(&infos, "tspice", o),
        );
        let (a, r) = report::verdict(&p);
        eprintln!(
            "tspice vs {o}: accuracy {a}; robustness {r}; speed ratio {:?} (native estimate {:?})",
            p.speed_ratio, p.speed_ratio_native
        );
    }
    Ok(())
}

/// Keep the fastest of repeated timed runs (the waveforms of the first run are kept).
fn keep_fastest(best: &mut RunResult, again: &RunResult) {
    let min_opt = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    };
    best.wall_s = best.wall_s.min(again.wall_s);
    best.proc_s = min_opt(best.proc_s, again.proc_s);
    best.engine_s = min_opt(best.engine_s, again.engine_s);
}

/// Overlay of every engine's default run (first probe, first run) and the reference.
fn plot_case(
    ctx: &Ctx,
    c: &Case,
    r: &analyze::CaseReport,
    runs: &analyze::Runs,
    engines: &[String],
    dir: &Path,
) -> Result<Option<String>> {
    use tspice_wave::dataset::{AnalysisKind, Columns, Dataset, Run, VarKind, Variable};
    let Some(probe) = c
        .meta
        .probes
        .first()
        .or_else(|| c.meta.features.first().map(|f| &f.probe))
    else {
        return Ok(None);
    };
    if c.meta.analysis == Analysis::Op {
        return Ok(None);
    }
    let complex = c.meta.analysis == Analysis::Ac;
    let logx = matches!(c.meta.analysis, Analysis::Ac | Analysis::Noise);
    let mut series: Vec<(String, wave::Wave)> = Vec::new();
    for e in engines {
        if let Some(rr) = runs
            .get(&(e.clone(), Mode::Default))
            .filter(|x| x.status.ok())
            && let Some(w) = wave::probe(&rr.signals, probe).and_then(|v| v.into_iter().next())
        {
            series.push((e.clone(), w));
        }
    }
    // reference: analytic, else the engine named in TurboSpice's reference label
    let tref = r
        .engines
        .iter()
        .find(|s| s.engine == "tspice")
        .map(|s| s.reference.clone())
        .unwrap_or_default();
    let ref_wave: Option<wave::Wave> = if c.meta.has_truth() {
        None
    } else {
        let name = tref
            .split(':')
            .nth(1)
            .and_then(|s| s.split(['+', ' ']).next())
            .unwrap_or("");
        [Mode::Tight2, Mode::Tight, Mode::Capped, Mode::Default]
            .iter()
            .find_map(|m| runs.get(&(name.to_string(), *m)).filter(|x| x.status.ok()))
            .and_then(|rr| wave::probe(&rr.signals, probe))
            .and_then(|v| v.into_iter().next())
    };
    let Some(first) = series.first().map(|s| s.1.clone()).or(ref_wave.clone()) else {
        return Ok(None);
    };
    let (a, b) = match c.meta.window {
        Some([a, b]) => (a, b),
        None => (first.x[0], *first.x.last().unwrap()),
    };
    let n = 3000;
    let xs: Vec<f64> = (0..n)
        .map(|i| {
            let u = i as f64 / (n - 1) as f64;
            if logx && a > 0.0 {
                a * (b / a).powf(u)
            } else {
                a + (b - a) * u
            }
        })
        .collect();
    let mut cols_c: Vec<Vec<num_complex::Complex64>> = vec![
        xs.iter()
            .map(|&x| num_complex::Complex64::new(x, 0.0))
            .collect(),
    ];
    let mut vars = vec![Variable {
        name: match c.meta.analysis {
            Analysis::Tran => "time".into(),
            Analysis::Ac | Analysis::Noise => "frequency".into(),
            _ => "sweep".into(),
        },
        kind: match c.meta.analysis {
            Analysis::Tran => VarKind::Time,
            Analysis::Ac | Analysis::Noise => VarKind::Frequency,
            _ => VarKind::Voltage,
        },
    }];
    let mut names = Vec::new();
    for (e, w) in &series {
        cols_c.push(xs.iter().map(|&x| w.at(x, logx)).collect());
        vars.push(Variable {
            name: format!("V({e})"),
            kind: VarKind::Voltage,
        });
        names.push(format!("V({e})"));
    }
    if c.meta.has_truth() {
        let tv = c.meta.truth.iter().find(|t| {
            t.get("signal")
                .and_then(|s| s.as_str())
                .is_some_and(|s| s.eq_ignore_ascii_case(probe))
        });
        if let Some(t) = tv.and_then(truth::Truth::parse) {
            cols_c.push(xs.iter().map(|&x| t.eval(x)).collect());
            vars.push(Variable {
                name: "V(exact)".into(),
                kind: VarKind::Voltage,
            });
            names.push("V(exact)".into());
        }
    } else if let Some(w) = &ref_wave {
        cols_c.push(xs.iter().map(|&x| w.at(x, logx)).collect());
        vars.push(Variable {
            name: "V(reference)".into(),
            kind: VarKind::Voltage,
        });
        names.push("V(reference)".into());
    }
    let columns = if complex {
        Columns::Complex(cols_c)
    } else {
        Columns::Real(
            cols_c
                .into_iter()
                .map(|c| c.into_iter().map(|z| z.re).collect())
                .collect(),
        )
    };
    let ds = Dataset {
        title: c.meta.name.clone(),
        analysis: match c.meta.analysis {
            Analysis::Tran => AnalysisKind::Transient,
            Analysis::Ac => AnalysisKind::Ac,
            Analysis::Noise => AnalysisKind::Noise,
            _ => AnalysisKind::DcSweep,
        },
        variables: vars,
        runs: vec![Run {
            params: vec![],
            columns,
            digital: Vec::new(),
        }],
        meta: vec![],
    };
    let raw = ctx.work.join(format!("plot_{}.raw", c.meta.name));
    tspice_wave::raw::write_raw_file(
        &raw,
        &ds,
        &tspice_wave::raw::RawWriteOptions {
            double: Some(true),
            ..Default::default()
        },
    )?;
    let png = format!("{}.png", c.meta.name);
    let out = std::process::Command::new(&ctx.tspice)
        .arg("plot")
        .arg(&raw)
        .args(&names)
        .arg("-o")
        .arg(dir.join(&png))
        .args(["--width", "900", "--height", "420", "--title"])
        .arg(format!(
            "{}: {} ({})",
            c.meta.name, probe, c.meta.description
        ))
        .output()?;
    if !out.status.success() {
        anyhow::bail!("tspice plot: {}", String::from_utf8_lossy(&out.stderr));
    }
    Ok(Some(png))
}
