//! `.four` vs real LTspice: recompute the Fourier blocks of golden circuits from
//! LTspice's own `.raw` and compare with its `.log`.
//! Golden dirs: `FOUR_GOLDEN_DIR` (':'-separated) or `conformance/golden/**`.

use std::path::{Path, PathBuf};
use tspice_wave::fft;
use tspice_wave::raw;

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "log") {
                out.push(p);
            }
        }
    }
}

/// `.four f0 [nharm [nperiods]] trace...` (numbers until the first V(/I( trace).
fn parse_four(line: &str) -> Option<(f64, usize, Option<f64>, Vec<String>)> {
    let toks: Vec<&str> = line.split_whitespace().skip(1).collect();
    let f0 = tspice_wave::meas::expr::parse_number(toks.first()?)?.0;
    let mut nums = Vec::new();
    let mut traces = Vec::new();
    for t in &toks[1..] {
        let (sign, body) = match t.strip_prefix('-') {
            Some(b) => (-1.0, b),
            None => (1.0, *t),
        };
        if traces.is_empty()
            && let Some((v, n)) = tspice_wave::meas::expr::parse_number(body)
            && n == body.len()
        {
            nums.push(sign * v);
            continue;
        }
        traces.push(t.to_string());
    }
    let nharm = nums.first().map_or(9, |v| *v as usize);
    let nper = nums.get(1).copied();
    Some((f0, nharm, nper, traces))
}

#[test]
fn four_matches_ltspice() {
    let dirs: Vec<PathBuf> = match std::env::var("FOUR_GOLDEN_DIR") {
        Ok(v) => v.split(':').map(PathBuf::from).collect(),
        Err(_) => vec![PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/golden")],
    };
    let circuits = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/circuits");
    let mut logs = Vec::new();
    for d in &dirs {
        walk(d, &mut logs);
    }
    let mut failures = Vec::new();
    let mut checked = 0;
    for log in logs {
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        let golden = fft::parse_four_log(&text);
        if golden.is_empty() {
            continue;
        }
        let stem = log.file_stem().unwrap().to_string_lossy().into_owned();
        let cir = log.with_extension("cir");
        let net = std::fs::read_to_string(&cir).ok().or_else(|| {
            // conformance layout: golden/<rel>/<stem>.log <- circuits/<rel>.cir
            let rel = log
                .parent()?
                .strip_prefix(dirs.iter().find(|d| log.starts_with(d))?)
                .ok()?;
            std::fs::read_to_string(circuits.join(rel).with_extension("cir")).ok()
        });
        let Some(net) = net else { continue };
        let Ok(rf) = raw::read_raw_file(log.with_extension("raw")) else {
            continue;
        };
        let ds = rf.dataset;
        let mut ours = Vec::new();
        for l in net
            .lines()
            .filter(|l| l.trim_start().to_ascii_lowercase().starts_with(".four"))
        {
            let Some((f0, nh, np, traces)) = parse_four(l) else {
                continue;
            };
            for run in &ds.runs {
                let t = run.axis();
                for tr in &traces {
                    let Some(i) = ds.var_index(tr) else { continue };
                    if let Some(f) = fft::fourier_from(
                        &t,
                        &run.columns.real(i),
                        &ds.variables[i].name,
                        f0,
                        nh,
                        np,
                        0.0,
                    ) {
                        ours.push(f);
                    }
                }
            }
        }
        // stepped runs: one block per step, in order
        let mut used = vec![false; ours.len()];
        for g in &golden {
            let Some((oi, o)) = ours.iter().enumerate().find(|(i, o)| {
                !used[*i]
                    && o.trace.eq_ignore_ascii_case(&g.trace)
                    && o.harmonics.len() == g.harmonics.len()
            }) else {
                failures.push(format!("{stem}: no match for {}", g.trace));
                continue;
            };
            used[oi] = true;
            checked += 1;
            let a1 = g.harmonics[0].0;
            for (k, (ga, gp)) in g.harmonics.iter().enumerate() {
                let (oa, op) = o.harmonics[k];
                // printed with 4 significant digits; tiny harmonics are noise
                if (oa - ga).abs() > 2e-3 * ga.abs() + 1e-4 * a1 {
                    failures.push(format!(
                        "{stem} {} h{}: amplitude {oa:.4e} vs {ga:.4e}",
                        g.trace,
                        k + 1
                    ));
                }
                let dp = ((op - gp + 180.0).rem_euclid(360.0) - 180.0).abs();
                if *ga > 1e-3 * a1 && dp > 0.1 {
                    failures.push(format!(
                        "{stem} {} h{}: phase {op:.2} vs {gp:.2}",
                        g.trace,
                        k + 1
                    ));
                }
            }
            if (o.dc - g.dc).abs() > 1e-4 * (g.dc.abs() + a1) {
                failures.push(format!("{stem} {}: DC {} vs {}", g.trace, o.dc, g.dc));
            }
            if (o.partial_thd - g.partial_thd).abs() > 1e-3 * g.partial_thd + 2e-3 {
                failures.push(format!(
                    "{stem} {}: partial THD {} vs {}",
                    g.trace, o.partial_thd, g.partial_thd
                ));
            }
            if (o.total_thd - g.total_thd).abs() > 1e-3 * g.total_thd + 2e-3 {
                failures.push(format!(
                    "{stem} {}: total THD {} vs {}",
                    g.trace, o.total_thd, g.total_thd
                ));
            }
        }
    }
    eprintln!("checked {checked} .four blocks");
    for f in &failures {
        eprintln!("{f}");
    }
    assert!(failures.is_empty(), "{} mismatches", failures.len());
}
