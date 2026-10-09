//! Per-case scoring: build the reference (analytic, or a leave-one-out consensus of
//! converged high-precision runs), then grade every engine's default run against it.

use crate::case::{Analysis, Case, Compare};
use crate::dialect::Mode;
use crate::engine::{RunResult, Status};
use crate::metrics::{self, WaveErr, WaveRef};
use crate::truth::Truth;
use crate::wave::{self, Wave};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Runs = BTreeMap<(String, Mode), RunResult>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Grade {
    /// error <= tol
    Good,
    /// tol < error <= 10 tol
    Acceptable,
    /// error > 10 tol while the engine reported success: "silently wrong"
    Wrong,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureVal {
    pub name: String,
    pub value: Option<f64>,
    pub reference: Option<f64>,
    pub err: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineScore {
    pub engine: String,
    pub status: Status,
    pub message: String,
    /// Time used for the speed comparison (see `RunResult::wall_s`).
    pub wall_s: f64,
    /// Whole-process wall time (LTspice: including Wine start-up).
    #[serde(default)]
    pub proc_s: Option<f64>,
    #[serde(default)]
    pub load1: Option<f64>,
    pub engine_s: Option<f64>,
    pub points: usize,
    pub iterations: Option<u64>,
    /// Primary error vs the reference (see METHODOLOGY.md); None when unscored.
    pub err: Option<f64>,
    pub wave: Option<WaveErr>,
    pub features: Vec<FeatureVal>,
    pub reference: String,
    pub grade: Option<Grade>,
    pub physics: Vec<(String, Option<f64>)>,
    /// Richardson check of this engine's own reference runs: distance(tight, tight2).
    pub ref_conv: Option<f64>,
    /// This engine's reference run vs the analytic truth (validates the reference method).
    pub ref_vs_truth: Option<f64>,
    pub mc: Option<(f64, f64)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaseReport {
    pub name: String,
    pub category: String,
    pub family: String,
    pub description: String,
    pub analysis: Analysis,
    pub compare: Compare,
    pub tol: f64,
    pub truth: bool,
    pub engines: Vec<EngineScore>,
}

pub enum Reference<'a> {
    Truth,
    Run(&'a RunResult),
}

fn truth_for(case: &Case, run: usize, probe: &str) -> Option<Truth> {
    let list = if case.meta.truth_runs.is_empty() {
        &case.meta.truth
    } else {
        case.meta.truth_runs.get(run)?
    };
    let p = probe.to_ascii_lowercase();
    for t in list {
        if t.get("kind").and_then(|k| k.as_str()) == Some("op") {
            return Truth::parse(t);
        }
        if t.get("signal")
            .and_then(|s| s.as_str())
            .map(str::to_ascii_lowercase)
            == Some(p.clone())
        {
            return Truth::parse(t);
        }
    }
    None
}

fn window(case: &Case, w: &Wave, r: Option<&Wave>) -> (f64, f64) {
    if let Some([a, b]) = case.meta.window {
        return (a, b);
    }
    if case.meta.analysis == Analysis::Tran
        && let Some(t) = case.meta.tstop
    {
        return (0.0, t);
    }
    let src = r.unwrap_or(w);
    (src.x[0], *src.x.last().unwrap())
}

/// Waveform-error of `run` against `reference` over all probes and runs (worst case).
fn wave_err(case: &Case, run: &RunResult, reference: &Reference) -> Option<WaveErr> {
    let an = case.meta.analysis;
    let mut worst: Option<WaveErr> = None;
    let mut any = false;
    for p in &case.meta.probes {
        let Some(ws) = wave::probe(&run.signals, p) else {
            return Some(inf_err());
        };
        let rws = match reference {
            Reference::Run(r) => match wave::probe(&r.signals, p) {
                Some(x) => Some(x),
                None => continue,
            },
            Reference::Truth => None,
        };
        if let Some(r) = &rws
            && r.len() != ws.len()
        {
            return Some(inf_err());
        }
        for (k, w) in ws.iter().enumerate() {
            if w.is_empty() {
                return Some(inf_err());
            }
            let e = if an == Analysis::Op {
                let a = w.re[0];
                let rv = match reference {
                    Reference::Truth => match truth_for(case, k, p)? {
                        Truth::Op(vals) => {
                            vals.iter().find(|(n, _)| *n == p.to_ascii_lowercase())?.1
                        }
                        _ => continue,
                    },
                    Reference::Run(_) => rws.as_ref()?[k].re[0],
                };
                let e = (a - rv).abs() / rv.abs().max(1e-6);
                WaveErr {
                    nrmse: e,
                    max: e,
                    nrmse_interp: e,
                }
            } else {
                match reference {
                    Reference::Truth => {
                        let Some(t) = truth_for(case, k, p) else {
                            continue;
                        };
                        let (a, b) = window(case, w, None);
                        metrics::wave_error(w, &t, a, b, an)?
                    }
                    Reference::Run(_) => {
                        let r = &rws.as_ref()?[k];
                        if r.is_empty() {
                            continue;
                        }
                        let (a, b) = window(case, w, Some(r));
                        let logx = matches!(an, Analysis::Ac | Analysis::Noise);
                        metrics::wave_error(w, &WaveRef { w: r, logx }, a, b, an)?
                    }
                }
            };
            any = true;
            worst = Some(worst.map_or(e, |x: WaveErr| x.worst(e)));
        }
    }
    if any { worst } else { None }
}

fn inf_err() -> WaveErr {
    WaveErr {
        nrmse: f64::INFINITY,
        max: f64::INFINITY,
        nrmse_interp: f64::INFINITY,
    }
}

/// Feature values per run, flattened as (name#run, value).
fn feature_values(case: &Case, sigs: &wave::Signals) -> Vec<(String, Option<f64>)> {
    let mut out = Vec::new();
    for f in &case.meta.features {
        let runs = wave::probe(sigs, &f.probe).unwrap_or_default();
        if runs.is_empty() {
            out.push((f.name.clone(), None));
        }
        for (k, w) in runs.iter().enumerate() {
            let name = if runs.len() > 1 {
                format!("{}#{k}", f.name)
            } else {
                f.name.clone()
            };
            out.push((name, metrics::feature(w, f)));
        }
    }
    out
}

fn truth_feature_values(case: &Case) -> Vec<(String, Option<f64>)> {
    let mut out = Vec::new();
    for f in &case.meta.features {
        let Some(t) = truth_for(case, 0, &f.probe) else {
            out.push((f.name.clone(), None));
            continue;
        };
        let tstop = case.meta.tstop.unwrap_or(1.0);
        let xs: Vec<f64> = (0..=200_000)
            .map(|i| tstop * i as f64 / 200_000.0)
            .collect();
        let w = t.sample(&xs, false);
        out.push((f.name.clone(), metrics::feature(&w, f)));
    }
    out
}

fn feature_errs(
    case: &Case,
    vals: &[(String, Option<f64>)],
    refs: &[(String, Option<f64>)],
) -> (Vec<FeatureVal>, Option<f64>) {
    let mut out = Vec::new();
    let mut worst: Option<f64> = None;
    for (name, v) in vals {
        let base = name.split('#').next().unwrap_or(name);
        let f = case.meta.features.iter().find(|f| f.name == base);
        let r = refs.iter().find(|(n, _)| n == name).and_then(|(_, r)| *r);
        let err = match (v, r, f) {
            (Some(a), Some(r), Some(f)) => Some(metrics::feature_err(*a, r, f)),
            (None, Some(_), _) => Some(f64::INFINITY),
            _ => None,
        };
        if let Some(e) = err {
            worst = Some(worst.map_or(e, |w: f64| w.max(e)));
        }
        if !name.contains('#') || out.len() < 8 {
            out.push(FeatureVal {
                name: name.clone(),
                value: *v,
                reference: r,
                err,
            });
        }
    }
    (out, worst)
}

/// Primary error of `run` vs `reference`, per the case's compare mode.
pub fn primary(
    case: &Case,
    run: &RunResult,
    reference: &Reference,
) -> (Option<f64>, Option<WaveErr>, Vec<FeatureVal>) {
    let w = match case.meta.compare {
        Compare::Waveform | Compare::Both => wave_err(case, run, reference),
        _ => None,
    };
    let (fv, fe) = if case.meta.features.is_empty() {
        (vec![], None)
    } else {
        let vals = feature_values(case, &run.signals);
        let refs = match reference {
            Reference::Truth => truth_feature_values(case),
            Reference::Run(r) => feature_values(case, &r.signals),
        };
        feature_errs(case, &vals, &refs)
    };
    let err = match case.meta.compare {
        Compare::Waveform => w.map(|w| w.nrmse),
        Compare::Features => fe,
        Compare::Both => match (w, fe) {
            (Some(w), Some(f)) => Some(w.nrmse.max(f)),
            (Some(w), None) => Some(w.nrmse),
            (None, f) => f,
        },
        Compare::Stats => None,
    };
    (err, w, fv)
}

/// Distance of one run from another taken as the reference (used for consensus).
fn dist(case: &Case, a: &RunResult, b: &RunResult) -> Option<f64> {
    primary(case, a, &Reference::Run(b)).0
}

fn ref_run<'a>(
    case: &Case,
    runs: &'a Runs,
    engine: &str,
) -> Option<(&'a RunResult, bool, Option<f64>)> {
    let get = |m: Mode| runs.get(&(engine.to_string(), m)).filter(|r| r.status.ok());
    if !case.meta.wants_tight() {
        return get(Mode::Default).map(|r| (r, false, None));
    }
    if case.meta.analysis == Analysis::Tran {
        let t1 = get(Mode::Tight);
        let t2 = get(Mode::Tight2);
        match (t1, t2) {
            (Some(a), Some(b)) => {
                let d = dist(case, a, b);
                let conv = d.is_some_and(|d| d <= case.meta.tol() / 10.0);
                Some((b, conv, d))
            }
            (None, Some(b)) => Some((b, false, None)),
            (Some(a), None) => Some((a, false, None)),
            _ => get(Mode::Capped).map(|r| (r, false, None)),
        }
    } else {
        get(Mode::Tight).map(|r| (r, true, Some(0.0)))
    }
}

pub struct RefChoice<'a> {
    pub run: &'a RunResult,
    pub label: String,
    /// Richardson distance(tight, tight2) of the chosen run, when it has both.
    pub conv_d: Option<f64>,
}

/// Consensus reference from the engines in `pool` (excluding `exclude`).
pub fn build_ref<'a>(
    case: &Case,
    runs: &'a Runs,
    engines: &[String],
    exclude: Option<&str>,
) -> Option<RefChoice<'a>> {
    let mut cands: Vec<(String, &RunResult, bool, Option<f64>)> = engines
        .iter()
        .filter(|e| Some(e.as_str()) != exclude)
        .filter(|e| !crate::engine::SCORE_ONLY.contains(&e.as_str()))
        .filter_map(|e| ref_run(case, runs, e).map(|(r, c, d)| (e.clone(), r, c, d)))
        .collect();
    if cands.iter().any(|c| c.2) {
        cands.retain(|c| c.2);
    }
    let conv = cands.first().is_some_and(|c| c.2);
    let tag = |s: String| {
        if !case.meta.wants_tight() {
            format!("{s} (default runs)")
        } else if cands.iter().all(|c| c.1.mode == "capped") {
            format!("{s} (step-capped fallback)")
        } else if conv {
            s
        } else {
            format!("{s} (unconverged)")
        }
    };
    match cands.len() {
        0 => None,
        1 => Some(RefChoice {
            run: cands[0].1,
            label: tag(format!("single:{}", cands[0].0)),
            conv_d: cands[0].3,
        }),
        n => {
            let agree = case.meta.tol() / 3.0;
            let mut best: Option<(usize, usize, f64)> = None; // (idx, agreements, conv d)
            let mut agreeing: Vec<Vec<usize>> = vec![vec![]; n];
            for i in 0..n {
                for j in 0..n {
                    if i == j {
                        continue;
                    }
                    let d1 = dist(case, cands[i].1, cands[j].1).unwrap_or(f64::INFINITY);
                    let d2 = dist(case, cands[j].1, cands[i].1).unwrap_or(f64::INFINITY);
                    if d1.max(d2) <= agree {
                        agreeing[i].push(j);
                    }
                }
                let k = agreeing[i].len();
                let d = cands[i].3.unwrap_or(f64::INFINITY);
                if k > 0 && best.is_none_or(|(_, bk, bd)| k > bk || (k == bk && d < bd)) {
                    best = Some((i, k, d));
                }
            }
            let (i, _, _) = best?;
            let mut names = vec![cands[i].0.clone()];
            names.extend(agreeing[i].iter().map(|&j| cands[j].0.clone()));
            Some(RefChoice {
                run: cands[i].1,
                label: tag(format!("consensus:{}", names.join("+"))),
                conv_d: cands[i].3,
            })
        }
    }
}

pub fn score_case(case: &Case, runs: &Runs, engines: &[String]) -> CaseReport {
    let tol = if case.meta.compare == Compare::Stats {
        1.0
    } else {
        case.meta.tol()
    };
    let mut out = Vec::new();
    let supported: Vec<String> = engines
        .iter()
        .filter(|e| case.supports(e))
        .cloned()
        .collect();
    for e in &supported {
        let Some(d) = runs.get(&(e.clone(), Mode::Default)) else {
            continue;
        };
        let mut s = EngineScore {
            engine: e.clone(),
            status: d.status,
            message: d.message.clone(),
            wall_s: d.wall_s,
            proc_s: d.proc_s,
            load1: d.load1,
            engine_s: d.engine_s,
            points: d.points,
            iterations: d.iterations,
            err: None,
            wave: None,
            features: vec![],
            reference: "none".into(),
            grade: None,
            physics: vec![],
            ref_conv: ref_run(case, runs, e).and_then(|x| x.2),
            ref_vs_truth: None,
            mc: None,
        };
        if case.meta.has_truth()
            && let Some((r, _, _)) = ref_run(case, runs, e)
            && case.meta.wants_tight()
        {
            s.ref_vs_truth = primary(case, r, &Reference::Truth).0;
        }
        if d.status.ok() {
            if case.meta.compare == Compare::Stats {
                if let Some(st) = &case.meta.stats
                    && let Some((err, m, sd)) = metrics::stats_error(&d.signals, st)
                {
                    s.err = Some(err);
                    s.mc = Some((m, sd));
                    s.reference = "analytic distribution".into();
                }
            } else if case.meta.has_truth() {
                let (err, w, fv) = primary(case, d, &Reference::Truth);
                s.err = err;
                s.wave = w;
                s.features = fv;
                s.reference = "analytic".into();
            } else {
                let choice = build_ref(case, runs, &supported, Some(e)).or_else(|| {
                    build_ref(case, runs, &supported, None).map(|c| RefChoice {
                        label: format!("{} (incl. self)", c.label),
                        run: c.run,
                        conv_d: c.conv_d,
                    })
                });
                if let Some(c) = choice {
                    let (err, w, fv) = primary(case, d, &Reference::Run(c.run));
                    s.err = err;
                    s.wave = w;
                    s.features = fv;
                    s.reference = c.label;
                } else {
                    s.reference = "contested".into();
                }
            }
            s.grade = s.err.map(|e| {
                if e <= tol {
                    Grade::Good
                } else if e <= 10.0 * tol {
                    Grade::Acceptable
                } else {
                    Grade::Wrong
                }
            });
            let fvals: Vec<(String, f64)> = feature_values(case, &d.signals)
                .into_iter()
                .filter_map(|(n, v)| Some((n, v?)))
                .collect();
            for ph in &case.meta.physics {
                let kind = ph
                    .get("kind")
                    .and_then(|k| k.as_str())
                    .unwrap_or("?")
                    .to_string();
                s.physics
                    .push((kind, metrics::physics(&d.signals, ph, &fvals)));
            }
        }
        out.push(s);
    }
    CaseReport {
        name: case.meta.name.clone(),
        category: case.meta.category.clone(),
        family: case.meta.family.clone(),
        description: case.meta.description.clone(),
        analysis: case.meta.analysis,
        compare: case.meta.compare,
        tol,
        truth: case.meta.has_truth(),
        engines: out,
    }
}
