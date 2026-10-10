//! Scorecards: head-to-head accuracy, robustness, physics and speed, per category and overall.

use crate::analyze::{CaseReport, EngineScore, Grade};
use crate::engine::{EngineInfo, Status};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write;

/// Head-to-head thresholds (fixed before the results were seen; see METHODOLOGY.md).
pub const WIN_FACTOR: f64 = 2.0;
pub const FLOOR_FRAC: f64 = 0.1;
pub const PARITY_NONLOSS: f64 = 0.90;
pub const SIGN_ALPHA: f64 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum H2h {
    Win,
    Tie,
    Loss,
}

/// Compare engine A's error with engine B's on one case.
pub fn h2h(a: f64, b: f64, tol: f64) -> H2h {
    let floor = FLOOR_FRAC * tol;
    if a <= floor && b <= floor {
        H2h::Tie
    } else if a * WIN_FACTOR <= b {
        H2h::Win
    } else if b * WIN_FACTOR <= a {
        H2h::Loss
    } else {
        H2h::Tie
    }
}

/// One-sided exact sign test: P(X >= k) for X ~ Binomial(n, 1/2).
pub fn sign_test_p(k: usize, n: usize) -> f64 {
    if n == 0 {
        return 1.0;
    }
    let ln_half_n = -(n as f64) * std::f64::consts::LN_2;
    let mut lc = 0.0f64; // ln C(n, 0)
    let mut p = 0.0;
    for i in 0..=n {
        if i > 0 {
            lc += ((n - i + 1) as f64).ln() - (i as f64).ln();
        }
        if i >= k {
            p += (lc + ln_half_n).exp();
        }
    }
    p.min(1.0)
}

pub(crate) fn geomean(v: &[f64]) -> Option<f64> {
    let v: Vec<f64> = v
        .iter()
        .copied()
        .filter(|x| x.is_finite() && *x > 0.0)
        .collect();
    if v.is_empty() {
        return None;
    }
    Some((v.iter().map(|x| x.ln()).sum::<f64>() / v.len() as f64).exp())
}

fn median(v: &mut [f64]) -> Option<f64> {
    let mut v: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    Some(v[v.len() / 2])
}

/// Emulation factor of `b` relative to `a` (from the engine infos).
pub fn emulation_between(infos: &[EngineInfo], a: &str, b: &str) -> f64 {
    let f = |n: &str| {
        infos
            .iter()
            .find(|i| i.name == n)
            .and_then(|i| i.emulation)
            .unwrap_or(1.0)
    };
    f(b) / f(a)
}

/// "0.07" or, with an emulation factor, the bracket "0.07 / 0.10" (as run / native estimate).
pub(crate) fn speed_cell(r: Option<f64>, emulation: f64) -> String {
    match r {
        None => "-".into(),
        Some(x) if (emulation - 1.0).abs() > 1e-9 => format!("{x:.2} / {:.2}", x * emulation),
        Some(x) => format!("{x:.2}"),
    }
}

fn eng<'a>(c: &'a CaseReport, e: &str) -> Option<&'a EngineScore> {
    c.engines.iter().find(|s| s.engine == e)
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct PairStats {
    pub a: String,
    pub b: String,
    pub cases: usize,
    pub wins: usize,
    pub ties: usize,
    pub losses: usize,
    pub nonloss_rate: f64,
    pub p_better: f64,
    pub p_worse: f64,
    pub a_fail: usize,
    pub b_fail: usize,
    pub common_supported: usize,
    /// Geometric mean of t_a / t_b as run on this machine (LTspice: its own elapsed time,
    /// under Rosetta 2 + Wine).
    pub speed_ratio: Option<f64>,
    pub speed_cases: usize,
    pub faster_share: f64,
    /// `speed_ratio` with the emulated engine's times divided by its emulation factor:
    /// the estimate for native x86 hardware of the same speed.
    pub speed_ratio_native: Option<f64>,
    /// Emulation factor applied (time_b / time_a scale), 1 when both are native.
    pub emulation: f64,
    /// Same as `speed_ratio`, only over cases where the slower engine took at least `HEAVY_S`.
    pub speed_ratio_heavy: Option<f64>,
    pub speed_cases_heavy: usize,
    /// t_a / whole-process wall time of b (LTspice: including Wine start-up).
    pub proc_ratio: Option<f64>,
    pub engine_time_ratio: Option<f64>,
    pub physics_wins: usize,
    pub physics_ties: usize,
    pub physics_losses: usize,
}

/// Cases where the slower engine takes at least this long are "heavy" (compute dominates
/// fixed per-run costs).
pub const HEAVY_S: f64 = 0.1;

/// `emulation` = emulation factor of b / that of a (1 when both run natively).
pub fn pair_stats(cases: &[&CaseReport], a: &str, b: &str, emulation: f64) -> PairStats {
    let mut s = PairStats {
        a: a.into(),
        b: b.into(),
        emulation,
        ..Default::default()
    };
    let mut ratios = Vec::new();
    let mut heavy = Vec::new();
    let mut pratios = Vec::new();
    let mut eratios = Vec::new();
    let mut faster = 0;
    for c in cases {
        let (Some(x), Some(y)) = (eng(c, a), eng(c, b)) else {
            continue;
        };
        s.common_supported += 1;
        if !x.status.ok() {
            s.a_fail += 1;
        }
        if !y.status.ok() {
            s.b_fail += 1;
        }
        if x.status.ok() && y.status.ok() {
            if x.wall_s > 0.0 && y.wall_s > 0.0 {
                ratios.push(x.wall_s / y.wall_s);
                if x.wall_s < y.wall_s {
                    faster += 1;
                }
                if x.wall_s.max(y.wall_s) >= HEAVY_S {
                    heavy.push(x.wall_s / y.wall_s);
                }
                if let Some(p) = y.proc_s.filter(|p| *p > 0.0) {
                    pratios.push(x.wall_s / p);
                }
            }
            if let (Some(p), Some(q)) = (x.engine_s, y.engine_s)
                && p > 0.0
                && q > 0.0
            {
                eratios.push(p / q);
            }
            for ((_, pa), (_, pb)) in x.physics.iter().zip(&y.physics) {
                if let (Some(pa), Some(pb)) = (pa, pb) {
                    match h2h(*pa, *pb, 1e-3) {
                        H2h::Win => s.physics_wins += 1,
                        H2h::Tie => s.physics_ties += 1,
                        H2h::Loss => s.physics_losses += 1,
                    }
                }
            }
        }
        if let (Some(ea), Some(eb)) = (x.err, y.err) {
            s.cases += 1;
            match h2h(ea, eb, c.tol) {
                H2h::Win => s.wins += 1,
                H2h::Tie => s.ties += 1,
                H2h::Loss => s.losses += 1,
            }
        }
    }
    s.nonloss_rate = if s.cases > 0 {
        (s.wins + s.ties) as f64 / s.cases as f64
    } else {
        f64::NAN
    };
    let n = s.wins + s.losses;
    s.p_better = sign_test_p(s.wins, n);
    s.p_worse = sign_test_p(s.losses, n);
    s.speed_ratio = geomean(&ratios);
    s.speed_cases = ratios.len();
    s.speed_ratio_native = s.speed_ratio.map(|r| r * emulation);
    s.speed_ratio_heavy = geomean(&heavy);
    s.speed_cases_heavy = heavy.len();
    s.proc_ratio = geomean(&pratios);
    s.faster_share = if ratios.is_empty() {
        f64::NAN
    } else {
        faster as f64 / ratios.len() as f64
    };
    s.engine_time_ratio = geomean(&eratios);
    s
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct EngineCat {
    pub supported: usize,
    pub ok: usize,
    pub timestep: usize,
    pub fail: usize,
    pub timeout: usize,
    pub scored: usize,
    pub good: usize,
    pub acceptable: usize,
    pub wrong: usize,
    pub median_err_over_tol: Option<f64>,
    pub mean_rank: Option<f64>,
}

pub fn engine_cat(cases: &[&CaseReport], e: &str, all: &[String]) -> EngineCat {
    let mut s = EngineCat::default();
    let mut rel = Vec::new();
    let mut ranks = Vec::new();
    for c in cases {
        let Some(x) = eng(c, e) else { continue };
        s.supported += 1;
        match x.status {
            Status::Ok => s.ok += 1,
            Status::Timestep => s.timestep += 1,
            Status::Fail => s.fail += 1,
            Status::Timeout => s.timeout += 1,
        }
        if let Some(err) = x.err {
            s.scored += 1;
            rel.push(err / c.tol);
            match x.grade {
                Some(Grade::Good) => s.good += 1,
                Some(Grade::Acceptable) => s.acceptable += 1,
                Some(Grade::Wrong) => s.wrong += 1,
                None => {}
            }
            // rank: 1 + number of engines that beat this one head-to-head on this case
            let mut rank = 1.0;
            for o in all {
                if o == e {
                    continue;
                }
                if let Some(oe) = eng(c, o).and_then(|y| y.err)
                    && h2h(oe, err, c.tol) == H2h::Win
                {
                    rank += 1.0;
                }
            }
            ranks.push(rank);
        }
    }
    s.median_err_over_tol = median(&mut rel);
    s.mean_rank = (!ranks.is_empty()).then(|| ranks.iter().sum::<f64>() / ranks.len() as f64);
    s
}

fn fe(v: Option<f64>) -> String {
    match v {
        None => "-".into(),
        Some(x) if !x.is_finite() => "inf".into(),
        Some(0.0) => "0".into(),
        Some(x) => format!("{x:.2e}"),
    }
}

fn fr(v: Option<f64>) -> String {
    v.map_or("-".into(), |x| format!("{x:.2}"))
}

fn pct(n: usize, d: usize) -> String {
    if d == 0 {
        "-".into()
    } else {
        format!("{:.0}%", 100.0 * n as f64 / d as f64)
    }
}

pub struct ReportInput<'a> {
    pub cases: &'a [CaseReport],
    pub engines: &'a [String],
    pub infos: &'a [EngineInfo],
    pub date: String,
    pub machine: String,
    pub plots: Vec<(String, String)>,
    pub total_cases: usize,
    pub calibration: Option<&'a serde_json::Value>,
    /// Summary of the last `--pareto` run (PARETO.json), placed after the Speed section.
    pub pareto: Option<String>,
}

pub fn verdict(p: &PairStats) -> (String, String) {
    let acc = if p.cases == 0 {
        "no scored cases".to_string()
    } else if p.wins > p.losses && p.p_better < SIGN_ALPHA {
        format!(
            "**better** (W/T/L {}/{}/{}, sign test p={:.3})",
            p.wins, p.ties, p.losses, p.p_better
        )
    } else if p.nonloss_rate >= PARITY_NONLOSS && p.p_worse >= SIGN_ALPHA {
        format!(
            "**at least as good** (non-loss {:.0}% >= 90%, p_worse={:.2})",
            100.0 * p.nonloss_rate,
            p.p_worse
        )
    } else {
        format!(
            "**worse** (non-loss {:.0}%, W/T/L {}/{}/{}, p_worse={:.3})",
            100.0 * p.nonloss_rate,
            p.wins,
            p.ties,
            p.losses,
            p.p_worse
        )
    };
    let rob = if p.a_fail < p.b_fail {
        format!("**more robust** ({} vs {} failures)", p.a_fail, p.b_fail)
    } else if p.a_fail == p.b_fail {
        format!("**equal** ({} vs {} failures)", p.a_fail, p.b_fail)
    } else {
        format!("**less robust** ({} vs {} failures)", p.a_fail, p.b_fail)
    };
    (acc, rob)
}

pub fn markdown(inp: &ReportInput) -> String {
    let mut m = String::new();
    let cats: Vec<String> = {
        let mut v: Vec<String> = inp.cases.iter().map(|c| c.category.clone()).collect();
        v.sort();
        v.dedup();
        v
    };
    let all: Vec<&CaseReport> = inp.cases.iter().collect();
    let others: Vec<&String> = inp.engines.iter().filter(|e| *e != "tspice").collect();
    let _ = writeln!(m, "# TurboSpice benchmark report\n");
    let _ = writeln!(
        m,
        "Generated {} on {} by `cargo run --release -p tspice-bench`. Methodology: [METHODOLOGY.md](METHODOLOGY.md). \
         Engine issues found: [ISSUES.md](ISSUES.md). Raw results: [REPORT.json](REPORT.json).\n",
        inp.date, inp.machine
    );
    let _ = writeln!(
        m,
        "## Engines\n\n| engine | available | version | note |\n|---|---|---|---|"
    );
    for i in inp.infos {
        let note = if i.name == "ltspice" && i.available {
            format!(
                "x86-64 Windows build under Wine + Rosetta 2. Timed by its own \"Total elapsed time\" (no Wine start-up){}",
                i.emulation.map_or(String::new(), |f| format!(
                    "; estimated Rosetta slow-down {f:.2}x (see Speed)"
                ))
            )
        } else if i.name == "qspice" && i.available {
            format!(
                "x86-64 Windows build (QSPICE64.exe) under Wine + Rosetta 2, run by `re/scripts/qspice-run`. Timed by its own \
                 \"Total elapsed time\" (no Wine start-up){}. Scored only: it gets no reference runs and does not vote in the \
                 reference consensus (see METHODOLOGY.md)",
                i.emulation.map_or(String::new(), |f| format!(
                    "; the LTspice Rosetta slow-down estimate {f:.2}x is applied (see Speed)"
                ))
            )
        } else {
            i.note.clone()
        };
        let _ = writeln!(
            m,
            "| {} | {} | {} | {} |",
            i.name,
            if i.available { "yes" } else { "no" },
            i.version,
            note
        );
    }
    let _ = writeln!(
        m,
        "\n{} cases in {} categories ({} with an analytic reference).\n",
        inp.total_cases,
        cats.len(),
        inp.cases.iter().filter(|c| c.truth).count()
    );

    // ---- headline
    let _ = writeln!(m, "## Headline: TurboSpice vs each engine\n");
    let _ = writeln!(
        m,
        "| vs | scored cases | W / T / L | non-loss | accuracy verdict | robustness | physics W/T/L | speed (geomean time ratio, <1 = TurboSpice faster; as run / native x86 estimate) | TurboSpice faster in (as run) |\n|---|---|---|---|---|---|---|---|---|"
    );
    for o in &others {
        let p = pair_stats(&all, "tspice", o, emulation_between(inp.infos, "tspice", o));
        let (acc, rob) = verdict(&p);
        let _ = writeln!(
            m,
            "| {} | {} | {} / {} / {} | {:.0}% | {} | {} | {}/{}/{} | {} ({} cases; engine-reported time {}) | {:.0}% |",
            o,
            p.cases,
            p.wins,
            p.ties,
            p.losses,
            100.0 * p.nonloss_rate,
            acc,
            rob,
            p.physics_wins,
            p.physics_ties,
            p.physics_losses,
            speed_cell(p.speed_ratio, p.emulation),
            p.speed_cases,
            speed_cell(p.engine_time_ratio, p.emulation),
            100.0 * p.faster_share
        );
    }
    // absolute fitness
    let t = engine_cat(&all, "tspice", inp.engines);
    let analytic_wrong = inp
        .cases
        .iter()
        .filter(|c| c.truth)
        .filter(|c| eng(c, "tspice").and_then(|s| s.grade) == Some(Grade::Wrong))
        .count();
    let good_enough = t.scored > 0
        && (t.good + t.acceptable) as f64 >= 0.95 * t.scored as f64
        && t.good as f64 >= 0.80 * t.scored as f64
        && analytic_wrong == 0;
    let _ = writeln!(
        m,
        "\n**Good enough (absolute)**: {}. TurboSpice is within tolerance on {} of {} scored cases ({}), within 10x tolerance on {} ({}), \
         and silently wrong (>10x tolerance while reporting success) on {} analytic cases. Criteria: >=80% within tol, >=95% within 10x tol, 0 wrong on analytic cases.\n",
        if good_enough { "**yes**" } else { "**no**" },
        t.good,
        t.scored,
        pct(t.good, t.scored),
        t.good + t.acceptable,
        pct(t.good + t.acceptable, t.scored),
        analytic_wrong
    );

    // ---- per-category scorecards
    let _ = writeln!(m, "## Per-category scorecards\n");
    let _ = writeln!(
        m,
        "Per engine: runs OK / supported, scored cases within tolerance, median error/tol, mean accuracy rank (1 = best). Then TurboSpice vs each engine: W/T/L and speed ratio \
         (geometric mean of time ratios, <1 = TurboSpice faster; for LTspice \"as run / native x86 estimate\", see Speed).\n"
    );
    let mut hdr = "| category | cases |".to_string();
    let mut sep = "|---|---|".to_string();
    for e in inp.engines {
        let _ = write!(hdr, " {e} ok | {e} good | {e} med err/tol | {e} rank |");
        sep.push_str("---|---|---|---|");
    }
    for o in &others {
        let _ = write!(hdr, " vs {o} W/T/L | vs {o} speed |");
        sep.push_str("---|---|");
    }
    let _ = writeln!(m, "{hdr}\n{sep}");
    for cat in cats
        .iter()
        .map(String::as_str)
        .chain(std::iter::once("ALL"))
    {
        let cs: Vec<&CaseReport> = inp
            .cases
            .iter()
            .filter(|c| cat == "ALL" || c.category == cat)
            .collect();
        let mut row = format!(
            "| {} | {} |",
            if cat == "ALL" { "**all**" } else { cat },
            cs.len()
        );
        for e in inp.engines {
            let s = engine_cat(&cs, e, inp.engines);
            let _ = write!(
                row,
                " {}/{} | {}/{} | {} | {} |",
                s.ok,
                s.supported,
                s.good,
                s.scored,
                fe(s.median_err_over_tol),
                fr(s.mean_rank)
            );
        }
        for o in &others {
            let p = pair_stats(&cs, "tspice", o, emulation_between(inp.infos, "tspice", o));
            let _ = write!(
                row,
                " {}/{}/{} | {} |",
                p.wins,
                p.ties,
                p.losses,
                speed_cell(p.speed_ratio, p.emulation)
            );
        }
        let _ = writeln!(m, "{row}");
    }

    speed_section(&mut m, inp, &all, &others);
    if let Some(p) = &inp.pareto {
        let _ = write!(m, "\n{}", crate::pareto::wrapped(p));
    }

    // ---- reference validation
    let _ = writeln!(m, "\n## Reference validation\n");
    let _ = writeln!(
        m,
        "On the analytic cases, each engine's own high-precision reference run (tight tolerances, capped step, Richardson-refined) is compared \
         with the exact answer. This measures how trustworthy the converged-reference method is on the cases where we *cannot* check it.\n"
    );
    let _ = writeln!(
        m,
        "| engine | analytic cases | median ref error/tol | worst ref error/tol | ref within tol/10 | Richardson-converged (all cases with a reference) |\n|---|---|---|---|---|---|"
    );
    for e in inp.engines {
        let mut v: Vec<f64> = Vec::new();
        let mut within = 0;
        for c in inp.cases.iter().filter(|c| c.truth) {
            if let Some(r) = eng(c, e).and_then(|s| s.ref_vs_truth) {
                v.push(r / c.tol);
                if r <= c.tol / 10.0 {
                    within += 1;
                }
            }
        }
        let mut conv = 0;
        let mut have = 0;
        for c in inp.cases.iter() {
            if let Some(d) = eng(c, e).and_then(|s| s.ref_conv) {
                have += 1;
                if d <= c.tol / 10.0 {
                    conv += 1;
                }
            }
        }
        let worst = v.iter().copied().fold(f64::NAN, f64::max);
        let _ = writeln!(
            m,
            "| {e} | {} | {} | {} | {} | {}/{} |",
            v.len(),
            fe(median(&mut v.clone())),
            fe((!v.is_empty()).then_some(worst)),
            pct(within, v.len()),
            conv,
            have
        );
    }

    // ---- where TurboSpice loses / wins
    let mut losses: Vec<(f64, String)> = Vec::new();
    let mut wins: Vec<(f64, String)> = Vec::new();
    for c in inp.cases {
        let Some(t) = eng(c, "tspice") else { continue };
        let Some(te) = t.err else { continue };
        for o in &others {
            if let Some(oe) = eng(c, o).and_then(|s| s.err) {
                let line = format!(
                    "| {} | {} | {} | {} | {} | {} |",
                    c.name,
                    c.category,
                    o,
                    fe(Some(te / c.tol)),
                    fe(Some(oe / c.tol)),
                    t.reference
                );
                match h2h(te, oe, c.tol) {
                    H2h::Loss => losses.push((te / oe.max(1e-300), line)),
                    H2h::Win => wins.push((oe / te.max(1e-300), line)),
                    H2h::Tie => {}
                }
            }
        }
    }
    losses.sort_by(|a, b| b.0.total_cmp(&a.0));
    wins.sort_by(|a, b| b.0.total_cmp(&a.0));
    let _ = writeln!(
        m,
        "\n## Where TurboSpice loses on accuracy ({} case-engine pairs)\n",
        losses.len()
    );
    let _ = writeln!(
        m,
        "| case | category | vs | TurboSpice err/tol | other err/tol | reference |\n|---|---|---|---|---|---|"
    );
    for (_, l) in losses.iter().take(40) {
        let _ = writeln!(m, "{l}");
    }
    let _ = writeln!(
        m,
        "\n## Where TurboSpice wins on accuracy ({} case-engine pairs, top 25)\n",
        wins.len()
    );
    let _ = writeln!(
        m,
        "| case | category | vs | TurboSpice err/tol | other err/tol | reference |\n|---|---|---|---|---|---|"
    );
    for (_, l) in wins.iter().take(25) {
        let _ = writeln!(m, "{l}");
    }

    // ---- failures
    let _ = writeln!(
        m,
        "\n## Failures (default runs)\n\n| case | engine | status | message |\n|---|---|---|---|"
    );
    for c in inp.cases {
        for s in &c.engines {
            if !s.status.ok() {
                let msg: String = s
                    .message
                    .replace('|', "/")
                    .replace('\n', " ")
                    .chars()
                    .take(160)
                    .collect();
                let _ = writeln!(
                    m,
                    "| {} | {} | {:?} | {} |",
                    c.name, s.engine, s.status, msg
                );
            }
        }
    }

    // ---- physics
    let _ = writeln!(
        m,
        "\n## Physics checks (default runs, residual; 0 = exact)\n"
    );
    let mut hdr = "| case | check |".to_string();
    let mut sep = "|---|---|".to_string();
    for e in inp.engines {
        let _ = write!(hdr, " {e} |");
        sep.push_str("---|");
    }
    let _ = writeln!(m, "{hdr}\n{sep}");
    for c in inp.cases {
        let kinds: Vec<String> = c
            .engines
            .iter()
            .flat_map(|s| s.physics.iter().map(|p| p.0.clone()))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        for (ki, k) in kinds.iter().enumerate() {
            let mut row = format!("| {} | {} |", c.name, k);
            for e in inp.engines {
                let v =
                    eng(c, e).and_then(|s| s.physics.iter().find(|p| &p.0 == k).and_then(|p| p.1));
                let _ = write!(row, " {} |", fe(v));
            }
            let _ = ki;
            let _ = writeln!(m, "{row}");
        }
    }

    // ---- plots
    if !inp.plots.is_empty() {
        let _ = writeln!(m, "\n## Worst cases (plots)\n");
        for (name, path) in &inp.plots {
            let _ = writeln!(m, "### {name}\n\n![{name}]({path})\n");
        }
    }

    // ---- full table
    let _ = writeln!(m, "\n## All cases\n");
    let _ = writeln!(
        m,
        "Error columns are error/tol (primary metric; <=1 is within tolerance). Time columns are seconds: wall time of the \
         process for TurboSpice and ngspice, LTspice's own \"Total elapsed time\" (as run, emulated) for LTspice.\n"
    );
    let mut hdr = "| case | cat | analysis | tol | reference (tspice) |".to_string();
    let mut sep = "|---|---|---|---|---|".to_string();
    for e in inp.engines {
        let _ = write!(hdr, " {e} err/tol | {e} s | {e} pts |");
        sep.push_str("---|---|---|");
    }
    let _ = writeln!(m, "{hdr}\n{sep}");
    for c in inp.cases {
        let refl = eng(c, "tspice")
            .map(|s| s.reference.clone())
            .unwrap_or_default();
        let mut row = format!(
            "| {} | {} | {:?} | {:.0e} | {} |",
            c.name, c.category, c.analysis, c.tol, refl
        );
        for e in inp.engines {
            match eng(c, e) {
                None => row.push_str(" n/a | | |"),
                Some(s) if !s.status.ok() => {
                    let _ = write!(row, " {:?} | {:.3} | |", s.status, s.wall_s);
                }
                Some(s) => {
                    let _ = write!(
                        row,
                        " {} | {:.3} | {} |",
                        fe(s.err.map(|x| x / c.tol)),
                        s.wall_s,
                        s.points
                    );
                }
            }
        }
        let _ = writeln!(m, "{row}");
    }
    m
}

/// Least-squares fit y = a + b x.
fn linfit(xy: &[(f64, f64)]) -> Option<(f64, f64)> {
    if xy.len() < 3 {
        return None;
    }
    let n = xy.len() as f64;
    let mx = xy.iter().map(|p| p.0).sum::<f64>() / n;
    let my = xy.iter().map(|p| p.1).sum::<f64>() / n;
    let sxx: f64 = xy.iter().map(|p| (p.0 - mx).powi(2)).sum();
    let sxy: f64 = xy.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
    if sxx <= 0.0 {
        return None;
    }
    let b = sxy / sxx;
    Some((my - b * mx, b))
}

pub(crate) fn percentile(v: &[f64], q: f64) -> f64 {
    let mut v: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * q).round() as usize]
}

/// "; the median 1-minute load average while they ran was X ..." (empty without data).
fn timing_note(all: &[&CaseReport]) -> String {
    let loads: Vec<f64> = all
        .iter()
        .flat_map(|c| c.engines.iter().filter_map(|s| s.load1))
        .collect();
    if loads.is_empty() {
        return String::new();
    }
    format!(
        "; the median 1-minute load average while they ran was {:.1} (90th percentile {:.1}) on {} hardware threads, \
         because the machine was shared with other jobs",
        percentile(&loads, 0.5),
        percentile(&loads, 0.9),
        std::thread::available_parallelism().map_or(0, |n| n.get())
    )
}

/// The speed section: how times are measured, the calibration, the bracketed ratios.
fn speed_section(m: &mut String, inp: &ReportInput, all: &[&CaseReport], others: &[&String]) {
    let _ = writeln!(m, "\n## Speed\n");
    let _ = writeln!(
        m,
        "TurboSpice and ngspice run natively (arm64) and are timed by the wall time of the whole process (parse, simulate, write \
         the .raw). LTspice is a Windows x86-64 program; here it runs under Wine (CrossOver) with Rosetta 2 translating its code. \
         It is timed by its own \"Total elapsed time\" from the .log, which leaves out the Wine and process start-up (about a \
         second per run). What is left is still slowed down by the x86 emulation, so each LTspice ratio is given as a bracket: \
         **as run** on this Mac, and the **native x86 estimate**, with LTspice's times divided by the emulation factor measured \
         below (what LTspice would take natively on an x86 machine as fast as this one). Timed runs are made one at a time, \
         interleaved case by case across the engines{}.{}\n",
        timing_note(all),
        if inp.engines.iter().any(|e| e == "qspice") {
            " QSPICE (QSPICE64.exe) is also a Windows x86-64 program run the same way (Wine + Rosetta 2, timed by its own \
             \"Total elapsed time\"); its ratios get the same bracket with the same emulation factor, which assumes its code \
             suffers from Rosetta like the calibration code does."
        } else {
            ""
        }
    );
    if let Some(c) = inp.calibration {
        let g = |p: &str| c.pointer(p).and_then(|v| v.as_f64());
        let _ = writeln!(
            m,
            "### Calibration (`bench/calib/calibrate.py` -> `CALIBRATION.json`)\n"
        );
        let _ = writeln!(
            m,
            "The same code compiled for arm64 and for x86-64, the x86-64 build running under Rosetta 2, on {} ({}). \
             Ratio = x86-64 time / arm64 time, best of {} runs each.\n",
            c.get("machine")
                .and_then(|v| v.as_str())
                .unwrap_or("this machine"),
            c.get("date").and_then(|v| v.as_str()).unwrap_or(""),
            c.get("reps").and_then(|v| v.as_u64()).unwrap_or(0)
        );
        let _ = writeln!(m, "| workload | x86-64 / arm64 |\n|---|---|");
        if let Some(k) = c.get("kernels").and_then(|v| v.as_object()) {
            for (name, v) in k {
                if let Some(f) = v.get("factor").and_then(|x| x.as_f64()) {
                    let _ = writeln!(m, "| C kernel `{name}` | {f:.2} |");
                }
            }
        }
        if let Some(cs) = c.get("tspice_circuits").and_then(|v| v.as_array()) {
            for v in cs {
                if let (Some(n), Some(f)) = (
                    v.get("case").and_then(|x| x.as_str()),
                    v.get("factor").and_then(|x| x.as_f64()),
                ) {
                    let _ = writeln!(
                        m,
                        "| TurboSpice simulating `{n}` ({:.3} s on arm64) | {f:.2} |",
                        v.get("arm64_s")
                            .and_then(|x| x.as_f64())
                            .unwrap_or(f64::NAN)
                    );
                }
            }
        }
        if let Some(f) = g("/summary/emulation_factor") {
            let _ = writeln!(
                m,
                "| **emulation factor used**: geometric mean over the TurboSpice circuits (a whole SPICE engine is the closest \
                 stand-in for LTspice's mix of matrix, device and bookkeeping code) | **{f:.2}** (C kernels {} to {}) |",
                fr(g("/summary/kernel_min")),
                fr(g("/summary/kernel_max"))
            );
        }
        let _ = writeln!(m);
        if let (Some(w), Some(e)) = (g("/wine/trivial_wall_s"), g("/wine/trivial_elapsed_s")) {
            let _ = writeln!(
                m,
                "Wine start-up: a one-resistor `.op` circuit takes {w:.2} s of process wall time through `ltspice-run` \
                 (median of {} runs), of which LTspice reports {e:.3} s as its elapsed time.\n",
                c.pointer("/wine/runs")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0)
            );
        }
    }
    // Wine overhead seen on every default run of each Wine engine in this report
    for (wine_engine, label, out_file) in [
        ("ltspice", "LTspice", ".raw"),
        ("qspice", "QSPICE", ".qraw"),
    ] {
        if !inp.engines.iter().any(|e| e == wine_engine) {
            continue;
        }
        let mut ov = Vec::new();
        let mut fit = Vec::new();
        for c in all {
            if let Some(s) = eng(c, wine_engine).filter(|s| s.status.ok())
                && let (Some(p), Some(e)) = (s.proc_s, s.engine_s)
            {
                ov.push(p - e);
                fit.push((e, p));
            }
        }
        if !ov.is_empty() {
            let line = linfit(&fit).map_or(String::new(), |(a, b)| {
            format!(
                " A least-squares fit over these runs gives process wall time = {a:.2} s + {b:.3} x elapsed time \
                 (the slope above 1 is the copy of the {out_file} out of the bottle)."
            )
        });
            let _ = writeln!(
                m,
                "Wine overhead on the {} {label} runs of this report (process wall time minus {label}'s elapsed time): median \
             {:.2} s, 10th to 90th percentile {:.2} to {:.2} s.{line}\n",
                ov.len(),
                percentile(&ov, 0.5),
                percentile(&ov, 0.1),
                percentile(&ov, 0.9)
            );
        }
    }
    let _ = writeln!(
        m,
        "| TurboSpice vs | cases | geomean time ratio (as run / native x86 est.) | heavy cases: slower engine >= {HEAVY_S} s \
         (as run / native x86 est.) | engine-reported time ratio | vs whole-process wall time (incl. Wine start-up) | \
         TurboSpice faster in (as run) |\n|---|---|---|---|---|---|---|"
    );
    for o in others {
        let p = pair_stats(all, "tspice", o, emulation_between(inp.infos, "tspice", o));
        let _ = writeln!(
            m,
            "| {o} | {} | {} | {} ({} cases) | {} | {} | {:.0}% |",
            p.speed_cases,
            speed_cell(p.speed_ratio, p.emulation),
            speed_cell(p.speed_ratio_heavy, p.emulation),
            p.speed_cases_heavy,
            speed_cell(p.engine_time_ratio, p.emulation),
            fr(p.proc_ratio),
            100.0 * p.faster_share
        );
    }
    let _ = writeln!(
        m,
        "\nThe engine-reported ratio compares TurboSpice's `simulate_ms` (simulation only) with the other engine's own clock. \
         LTspice's elapsed time has a floor of several tens of milliseconds even for a one-resistor circuit, so on the many \
         small cases the ratios mostly measure fixed per-run costs; the heavy-case column is the better measure of solver speed.\n"
    );
    let mut heavy: Vec<(f64, &CaseReport)> = all
        .iter()
        .filter_map(|c| {
            let t = eng(c, "tspice").filter(|s| s.status.ok())?.wall_s;
            let mx = c
                .engines
                .iter()
                .filter(|s| s.status.ok())
                .map(|s| s.wall_s)
                .fold(t, f64::max);
            Some((mx, *c))
        })
        .collect();
    heavy.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut hdr = "| case (15 longest) | tspice s |".to_string();
    let mut sep = "|---|---|".to_string();
    for o in others {
        let _ = write!(hdr, " {o} s | tspice / {o} |");
        sep.push_str("---|---|");
    }
    let _ = writeln!(m, "{hdr}\n{sep}");
    for (_, c) in heavy.iter().take(15) {
        let t = eng(c, "tspice").map_or(f64::NAN, |s| s.wall_s);
        let mut row = format!("| {} | {:.3} |", c.name, t);
        for o in others {
            let emu = emulation_between(inp.infos, "tspice", o);
            match eng(c, o).filter(|s| s.status.ok()) {
                Some(s) if s.wall_s > 0.0 => {
                    let _ = write!(
                        row,
                        " {:.3} | {} |",
                        s.wall_s,
                        speed_cell(Some(t / s.wall_s), emu)
                    );
                }
                _ => row.push_str(" - | - |"),
            }
        }
        let _ = writeln!(m, "{row}");
    }
}

#[derive(Serialize)]
pub struct JsonReport<'a> {
    pub date: String,
    pub machine: String,
    pub engines: Vec<serde_json::Value>,
    pub pairs: Vec<PairStats>,
    pub categories: BTreeMap<String, BTreeMap<String, EngineCat>>,
    pub cases: &'a [CaseReport],
    pub calibration: Option<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_test_values() {
        assert!((sign_test_p(0, 10) - 1.0).abs() < 1e-12);
        assert!((sign_test_p(10, 10) - 1.0 / 1024.0).abs() < 1e-12);
        assert!((sign_test_p(9, 10) - 11.0 / 1024.0).abs() < 1e-12);
    }

    #[test]
    fn head_to_head_rules() {
        assert_eq!(h2h(1e-6, 1e-6, 1e-3), H2h::Tie);
        assert_eq!(h2h(1e-5, 9e-5, 1e-3), H2h::Tie); // both below the floor (1e-4)
        assert_eq!(h2h(1e-4, 5e-4, 1e-3), H2h::Win);
        assert_eq!(h2h(5e-4, 1e-4, 1e-3), H2h::Loss);
        assert_eq!(h2h(5e-4, 6e-4, 1e-3), H2h::Tie);
    }

    #[test]
    fn speed_bracket_and_fit() {
        assert_eq!(speed_cell(Some(0.1), 1.0), "0.10");
        assert_eq!(speed_cell(Some(0.1), 1.5), "0.10 / 0.15");
        let (a, b) = linfit(&[(0.0, 1.0), (1.0, 3.0), (2.0, 5.0)]).unwrap();
        assert!((a - 1.0).abs() < 1e-12 && (b - 2.0).abs() < 1e-12);
        assert_eq!(percentile(&[3.0, 1.0, 2.0], 0.5), 2.0);
    }
}
