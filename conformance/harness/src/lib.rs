//! Differential conformance harness: run turbo-spice on each corpus circuit and
//! compare with LTspice's golden outputs.
//!
//! - [`corpus`]: discovers `conformance/circuits/**.cir` and `conformance/golden/<rel>/`.
//! - [`sim`]: the [`sim::Simulator`] hook (closure, external command, golden echo).
//! - [`compare`]: OP/point values, waveforms (NRMS, max error, edge timing), `.meas`, `.four`.
//! - [`report`]: per-test JSON and a markdown summary with exact/tolerance/known-diff tiers.

pub mod compare;
pub mod corpus;
pub mod report;
pub mod sim;

use compare::Check;
use corpus::{Case, Tier};
use serde::{Deserialize, Serialize};
use sim::{SimError, Simulator};
use std::time::Instant;
use tspice_wave::dataset::{AnalysisKind, Dataset};
use tspice_wave::meas;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    Pass,
    Fail,
    /// Failed checks on a `known-diff` test (does not fail the run).
    KnownDiff,
    /// Simulator doesn't support the circuit yet, or no golden.
    Skipped,
    /// The simulator errored.
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestReport {
    pub rel: String,
    pub feature: String,
    pub tier: Tier,
    pub reason: Option<String>,
    pub status: Status,
    pub message: Option<String>,
    pub simulator: String,
    pub checks: Vec<Check>,
    pub millis: u128,
}

impl TestReport {
    /// The failing check with the largest error/limit ratio (or the largest ratio overall).
    pub fn worst(&self) -> Option<&Check> {
        let ratio = |c: &Check| {
            if c.pass {
                c.error / c.limit.max(1e-300)
            } else {
                f64::INFINITY
            }
        };
        self.checks
            .iter()
            .filter(|c| !c.pass)
            .max_by(|a, b| a.error.total_cmp(&b.error))
            .or_else(|| {
                self.checks
                    .iter()
                    .max_by(|a, b| ratio(a).total_cmp(&ratio(b)))
            })
    }
}

fn one_point_per_run(ds: &Dataset) -> bool {
    matches!(
        ds.analysis,
        AnalysisKind::Operating | AnalysisKind::TransferFunction
    ) || ds.runs.iter().all(|r| r.len() <= 1)
}

/// `.options key=value` pairs of a netlist.
pub fn netlist_options(netlist: &str) -> Vec<(String, String)> {
    let mut kv = Vec::new();
    for l in netlist.lines() {
        let t = l.trim();
        if t.to_ascii_lowercase().starts_with(".option") {
            for tok in t.split_whitespace().skip(1) {
                if let Some((k, v)) = tok.split_once('=') {
                    kv.push((k.to_string(), v.to_string()));
                }
            }
        }
    }
    kv
}

/// `.four` statements: (f0, nharm, nperiods, traces).
pub fn four_statements(netlist: &str) -> Vec<(f64, usize, Option<f64>, Vec<String>)> {
    let mut out = Vec::new();
    for l in netlist
        .lines()
        .filter(|l| l.trim_start().to_ascii_lowercase().starts_with(".four"))
    {
        let toks: Vec<&str> = l.split_whitespace().skip(1).collect();
        let Some(f0) = toks
            .first()
            .and_then(|t| meas::expr::parse_number(t))
            .map(|x| x.0)
        else {
            continue;
        };
        let mut nums = Vec::new();
        let mut traces = Vec::new();
        for t in &toks[1..] {
            let (sign, body) = match t.strip_prefix('-') {
                Some(b) => (-1.0, b),
                None => (1.0, t.strip_prefix('+').unwrap_or(t)),
            };
            if traces.is_empty()
                && let Some((v, n)) = meas::expr::parse_number(body)
                && n == body.len()
            {
                nums.push(sign * v);
                continue;
            }
            traces.push(t.to_string());
        }
        out.push((
            f0,
            nums.first().map_or(9, |v| *v as usize),
            nums.get(1).copied(),
            traces,
        ));
    }
    out
}

/// Concatenate all runs of a dataset into one.
fn merge_runs(ds: &Dataset) -> Dataset {
    use tspice_wave::dataset::Columns;
    let mut out = ds.clone();
    let mut first = out.runs[0].clone();
    for r in &ds.runs[1..] {
        match (&mut first.columns, &r.columns) {
            (Columns::Real(a), Columns::Real(b)) => {
                for (x, y) in a.iter_mut().zip(b) {
                    x.extend_from_slice(y);
                }
            }
            (Columns::Complex(a), Columns::Complex(b)) => {
                for (x, y) in a.iter_mut().zip(b) {
                    x.extend_from_slice(y);
                }
            }
            _ => {}
        }
    }
    first.params.clear();
    out.runs = vec![first];
    out
}

/// Run one conformance test.
pub fn run_case(case: &Case, sim: &dyn Simulator) -> TestReport {
    let t0 = Instant::now();
    let mut rep = TestReport {
        rel: case.rel.clone(),
        feature: case.feature().to_string(),
        tier: case.meta.tier,
        reason: case.meta.reason.clone(),
        status: Status::Skipped,
        message: None,
        simulator: sim.name(),
        checks: Vec::new(),
        millis: 0,
    };
    if !case.has_golden() {
        rep.message = Some("no golden (run conformance/generate-goldens.sh)".into());
        return rep;
    }
    let golden = match case.golden() {
        Ok(g) => g,
        Err(e) => {
            rep.status = Status::Error;
            rep.message = Some(format!("golden unreadable: {e}"));
            return rep;
        }
    };
    let ours = match sim.simulate(case) {
        Ok(o) => o,
        Err(SimError::Unsupported(m)) => {
            rep.message = Some(m);
            rep.millis = t0.elapsed().as_millis();
            return rep;
        }
        Err(SimError::Failed(m)) => {
            rep.status = Status::Error;
            rep.message = Some(m);
            rep.millis = t0.elapsed().as_millis();
            return rep;
        }
    };
    let l = &case.meta.limits;
    let mut checks = Vec::new();

    // main analysis
    if let Some(g) = &golden.main {
        match &ours.main {
            None => checks.push(Check {
                kind: "struct".into(),
                name: "analysis".into(),
                pass: false,
                error: f64::INFINITY,
                limit: 0.0,
                detail: "simulator produced no main dataset".into(),
            }),
            Some(o) if one_point_per_run(g) => {
                let kind = if g.analysis == AnalysisKind::TransferFunction {
                    "tf"
                } else {
                    "op"
                };
                checks.extend(compare::compare_points(kind, o, g, l));
            }
            Some(o)
                if g.runs.len() == 1 && o.runs.len() > 1 && o.runs.iter().all(|r| r.len() == 1) =>
            {
                // a stepped single-point sweep (.ac/.noise at one frequency):
                // LTspice's file holds one run over the step axis
                checks.extend(compare::compare_waves(&merge_runs(o), g, &case.meta))
            }
            Some(o) => checks.extend(compare::compare_waves(o, g, &case.meta)),
        }
    }
    // initial operating point (optional on our side)
    // (restricted to the `signals=` list when there is one: LTspice also
    // writes sub-device currents such as `Id(m1:Z1)` of an IGBT)
    if let (Some(g), Some(o)) = (&golden.op, &ours.op) {
        checks.extend(compare::compare_points_only(
            "op",
            o,
            g,
            l,
            &case.meta.signals,
        ));
    }
    if case.meta.exact_vars {
        checks.extend(compare::compare_var_names(
            "raw",
            ours.main.as_ref(),
            golden.main.as_ref(),
        ));
        checks.extend(compare::compare_var_names(
            "op.raw",
            ours.op.as_ref(),
            golden.op.as_ref(),
        ));
    }
    // .meas against LTspice's database, evaluated by tspice-wave on our data
    if let (Some(dbp), Some(o)) = (case.golden_db(), &ours.main)
        && let Ok((_, rows)) = meas::db::read_db(&dbp)
    {
        let stmts: Vec<_> = meas::parse_netlist_meas(&case.netlist)
            .into_iter()
            .filter_map(Result::ok)
            .collect();
        // the simulator's own results when it has them (they see the data
        // as LTspice's measurements do: stepped .op plot, stored precision)
        let mut results = match &ours.meas {
            Some(r) if !r.is_empty() => r.clone(),
            _ => meas::evaluate(&stmts, o, &[]),
        };
        // `.fra` margins (LTspice stores them as measurements)
        if results.is_empty() {
            results.push(Vec::new());
        }
        for f in ours.files.iter().filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.contains(".fra_") && n.ends_with(".raw"))
        }) {
            let Ok(r) = tspice_wave::raw::read_raw_file(f) else {
                continue;
            };
            let d = r.dataset;
            let Some(sfx) = d
                .variables
                .get(1)
                .and_then(|v| v.name.strip_prefix("gain_"))
            else {
                continue;
            };
            let Some(run) = d.runs.last() else { continue };
            let ((pm, fc), gm) =
                tspice_sim::devices::fra::margin_values(&run.axis(), &run.columns.complex(1));
            let (gm, fg) = gm.unwrap_or((f64::INFINITY, f64::INFINITY));
            for (n, v, at) in [("PhaseMargin", pm, fc), ("GainMargin", gm, fg)] {
                results[0].push(meas::MeasResult {
                    name: format!("{n}_{sfx}").to_ascii_lowercase(),
                    value: Some(num_complex::Complex64::new(v, 0.0)),
                    complex: false,
                    at: Some(at),
                    from: None,
                    to: None,
                    success: true,
                    error: None,
                });
            }
        }
        checks.extend(compare::compare_meas(&results, &rows, l));
    }
    // .four
    if let (Some(log), Some(o)) = (&golden.log, &ours.main) {
        let g4 = tspice_wave::fft::parse_four_log(log);
        if !g4.is_empty() {
            let mut ours4 = Vec::new();
            for (f0, nh, np, traces) in four_statements(&case.netlist) {
                for run in &o.runs {
                    let t = run.axis();
                    for tr in &traces {
                        if let Some(i) = o.var_index(tr)
                            && let Some(f) = tspice_wave::fft::fourier_from(
                                &t,
                                &run.columns.real(i),
                                &o.variables[i].name,
                                f0,
                                nh,
                                np,
                                0.0,
                            )
                        {
                            ours4.push(f);
                        }
                    }
                }
            }
            checks.extend(compare::compare_four(&ours4, &g4, l));
        }
    }
    // other output files: .wav
    let golden_files = case.golden_extra_files();
    for g in golden_files
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav")))
    {
        let name = g
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let mine = ours.files.iter().find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case(&name))
        });
        match (
            mine.map(tspice_wave::wav::read_wav),
            tspice_wave::wav::read_wav(g),
        ) {
            (Some(Ok(o)), Ok(gw)) => checks.extend(compare::compare_wav(&name, &o, &gw, l)),
            (None, _) => checks.push(compare::Check {
                kind: "wav".into(),
                name,
                pass: false,
                error: f64::INFINITY,
                limit: 0.0,
                detail: "simulator wrote no such file".into(),
            }),
            (Some(Err(e)), _) | (_, Err(e)) => checks.push(compare::Check {
                kind: "wav".into(),
                name,
                pass: false,
                error: f64::INFINITY,
                limit: 0.0,
                detail: e,
            }),
        }
    }
    // `.fra` results: complex values per frequency, relative error <= maxerr
    for g in golden_files.iter().filter(|p| {
        p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.contains(".fra_") && n.ends_with(".raw"))
    }) {
        let name = g
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let mine = ours.files.iter().find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case(&name))
        });
        match (
            mine.map(|p| tspice_wave::raw::read_raw_file(p).map(|r| r.dataset)),
            tspice_wave::raw::read_raw_file(g).map(|r| r.dataset),
        ) {
            (Some(Ok(o)), Ok(gd)) => checks.extend(compare::compare_fra(&name, &o, &gd, l)),
            (None, _) => checks.push(compare::Check {
                kind: "fra".into(),
                name,
                pass: false,
                error: f64::INFINITY,
                limit: 0.0,
                detail: "simulator wrote no such file".into(),
            }),
            (Some(Err(e)), _) | (_, Err(e)) => checks.push(compare::Check {
                kind: "fra".into(),
                name,
                pass: false,
                error: f64::INFINITY,
                limit: 0.0,
                detail: e.to_string(),
            }),
        }
    }
    rep.status = if checks.iter().all(|c| c.pass) {
        Status::Pass
    } else if case.meta.tier == Tier::KnownDiff {
        Status::KnownDiff
    } else {
        Status::Fail
    };
    rep.checks = checks;
    rep.millis = t0.elapsed().as_millis();
    rep
}

/// Run every case.
pub fn run_all(cases: &[Case], sim: &dyn Simulator) -> Vec<TestReport> {
    cases.iter().map(|c| run_case(c, sim)).collect()
}
