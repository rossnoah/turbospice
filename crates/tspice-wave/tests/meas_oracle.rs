//! `.meas` engine vs real LTspice: evaluate the `.meas` lines of each golden
//! circuit on LTspice's own `.raw` and compare with LTspice's `.db` and `.log`.
//!
//! Golden data: every directory under `conformance/golden/` holding a `.db`
//! (with the circuit copied next to it). Override with `MEAS_GOLDEN_DIR`
//! (':'-separated directories, searched recursively).

use std::path::{Path, PathBuf};
use tspice_wave::meas::{self, MeasOptions, db, format};
use tspice_wave::raw;

fn golden_dirs() -> Vec<PathBuf> {
    match std::env::var("MEAS_GOLDEN_DIR") {
        Ok(v) => v.split(':').map(PathBuf::from).collect(),
        Err(_) => {
            vec![PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/golden")]
        }
    }
}

fn circuit_for(golden: &Path, stem: &str) -> Option<String> {
    let c1 = golden.join(format!("{stem}.cir"));
    let c2 = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../conformance/circuits/meas/{stem}.cir"));
    std::fs::read_to_string(&c1)
        .or_else(|_| std::fs::read_to_string(&c2))
        .ok()
}

fn options_of(netlist: &str) -> MeasOptions {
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
    MeasOptions::from_options(kv.iter().map(|(k, v)| (k.as_str(), v.as_str())))
}

/// The `.meas` lines of an LTspice log (after `Files loaded:`), CRLF kept.
fn golden_meas_text(log: &str) -> String {
    let mut out = String::new();
    let mut started = false;
    let mut in_files = false;
    for l in log.split_inclusive('\n') {
        if l.starts_with("Files loaded:") {
            in_files = true;
            continue;
        }
        if in_files {
            if l.trim().is_empty() {
                in_files = false;
                started = true;
            }
            continue;
        }
        if started {
            out.push_str(l);
        }
    }
    out
}

/// Lines equal except for numbers that differ in the last printed digits
/// (summation-order rounding at the 1e-12 level).
fn same_modulo_last_digits(a: &str, b: &str) -> bool {
    fn split(s: &str) -> (String, Vec<f64>) {
        let mut text = String::new();
        let mut nums = Vec::new();
        let mut cur = String::new();
        for ch in s.chars().chain(std::iter::once(' ')) {
            let numeric = ch.is_ascii_digit()
                || ch == '.'
                || ((ch == '-' || ch == '+') && (cur.is_empty() || cur.ends_with('e')))
                || (ch == 'e' && !cur.is_empty());
            if numeric {
                cur.push(ch);
            } else {
                if let Ok(v) = cur.parse::<f64>() {
                    nums.push(v);
                    text.push('#');
                } else {
                    text.push_str(&cur);
                }
                cur.clear();
                text.push(ch);
            }
        }
        (text, nums)
    }
    let (ta, na) = split(a);
    let (tb, nb) = split(b);
    ta == tb && na.len() == nb.len() && na.iter().zip(&nb).all(|(x, y)| rel_close(*x, *y, 1e-11))
}

fn rel_close(a: f64, b: f64, tol: f64) -> bool {
    // Values at the 1e-16 level are rounding noise around zero (a PWL zero crossing).
    (a - b).abs() <= tol * a.abs().max(b.abs()) + 1e-14
}

#[test]
fn meas_matches_ltspice() {
    let mut failures = Vec::new();
    for dir in golden_dirs() {
        check_dir(&dir, &mut failures);
    }
    for f in &failures {
        eprintln!("{f}");
    }
    assert!(failures.is_empty(), "{} mismatches", failures.len());
}

fn check_dir(dir: &Path, failures: &mut Vec<String>) {
    let dir = dir.to_path_buf();
    let Ok(entries) = std::fs::read_dir(&dir) else {
        eprintln!("no golden dir {}", dir.display());
        return;
    };
    let paths: Vec<PathBuf> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    let mut subdirs: Vec<&PathBuf> = paths.iter().filter(|p| p.is_dir()).collect();
    subdirs.sort();
    for d in subdirs {
        check_dir(d, failures);
    }
    let mut stems: Vec<String> = paths
        .iter()
        .filter(|p| p.extension().is_some_and(|x| x == "db"))
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    stems.sort();
    if stems.is_empty() {
        return;
    }
    let mut checked = 0;
    for stem in &stems {
        let Some(net) = circuit_for(&dir, stem) else {
            continue;
        };
        // Conformance circuits marked known-diff document a .meas gap on purpose.
        if net.lines().any(|l| {
            let l = l.trim_start().to_ascii_lowercase();
            l.starts_with("* tspice:")
                && (l.contains("tier=known-diff") || l.contains("tier=known_diff"))
        }) {
            continue;
        }
        // `.fra` margins are stored like measurements but are not `.meas`
        if net
            .lines()
            .any(|l| l.trim_start().to_ascii_lowercase().starts_with(".fra"))
        {
            continue;
        }
        let rawp = dir.join(format!("{stem}.raw"));
        let rawp = if rawp.exists() {
            rawp
        } else {
            dir.join(format!("{stem}.op.raw"))
        };
        let Ok(rf) = raw::read_raw_file(&rawp) else {
            continue;
        };
        let mut ds = rf.dataset;
        let log = std::fs::read_to_string(dir.join(format!("{stem}.log"))).unwrap_or_default();
        raw::apply_log_steps(&mut ds, &log);
        // a stepped .op is measured per outer step (the log's .step lines)
        if let Some(mut g) = meas::stepped_op_plot(&ds) {
            raw::apply_log_steps(&mut g, &log);
            ds = g;
        }
        let stmts: Vec<_> = meas::parse_netlist_meas(&net)
            .into_iter()
            .filter_map(Result::ok)
            .collect();
        let opts = options_of(&net);
        let results = meas::evaluate(&stmts, &ds, &[]);
        let Ok((_, rows)) = db::read_db(dir.join(format!("{stem}.db"))) else {
            continue;
        };
        for row in &rows {
            let Some(r) = results
                .get(row.step as usize - 1)
                .and_then(|rs| rs.iter().find(|r| r.name == row.name))
            else {
                failures.push(format!("{stem}/{}: missing (step {})", row.name, row.step));
                continue;
            };
            checked += 1;
            if r.success != row.success {
                failures.push(format!(
                    "{stem}/{} step {}: success {} vs LTspice {} ({:?})",
                    row.name, row.step, r.success, row.success, r.error
                ));
                continue;
            }
            if !r.success {
                continue;
            }
            let tol = 2e-6;
            let mut cmp = |what: &str, ours: Option<f64>, theirs: Option<f64>| {
                if let (Some(a), Some(b)) = (ours, theirs)
                    && !rel_close(a, b, tol)
                {
                    failures.push(format!(
                        "{stem}/{} step {} {what}: {a:e} vs LTspice {b:e}",
                        row.name, row.step
                    ));
                }
            };
            if row.mtype == 3 {
                cmp("AT", r.at, row.at);
            } else {
                cmp("Re", r.value.map(|v| v.re), row.re);
                if row.complex {
                    cmp("Im", r.value.map(|v| v.im), row.im);
                }
                cmp("FROM", r.from, row.from);
                cmp("TO", r.to, row.to);
                cmp("AT", r.at, row.at);
            }
        }
        // log text
        // our .db must have LTspice's rows (same ids, names, types, NULL pattern)
        let tmp =
            std::env::temp_dir().join(format!("tspice-meas-{}-{stem}.db", std::process::id()));
        let steps: Vec<Vec<(String, f64)>> = ds.runs.iter().map(|r| r.params.clone()).collect();
        let ac = ds.analysis == tspice_wave::dataset::AnalysisKind::Ac;
        db::write_db(&tmp, &stmts, &steps, &results, &opts, ac).unwrap();
        let (our_steps, our_rows) = db::read_db(&tmp).unwrap();
        let (lt_steps, _) = db::read_db(dir.join(format!("{stem}.db"))).unwrap();
        let _ = std::fs::remove_file(&tmp);
        let steps_match = our_steps.len() == lt_steps.len()
            && our_steps.iter().zip(&lt_steps).all(|(a, b)| {
                a.0 == b.0
                    && a.1.len() == b.1.len()
                    && a.1
                        .iter()
                        .zip(&b.1)
                        .all(|(x, y)| x.0 == y.0 && rel_close(x.1, y.1, 1e-12))
            });
        if !steps_match {
            failures.push(format!(
                "{stem}: Steps {our_steps:?} vs LTspice {lt_steps:?}"
            ));
        }
        if our_rows.len() != rows.len() {
            failures.push(format!(
                "{stem}: {} db rows vs LTspice {}",
                our_rows.len(),
                rows.len()
            ));
        }
        for (o, t) in our_rows.iter().zip(&rows) {
            let shape = |r: &db::DbResult| {
                format!(
                    "{} {} {:?} type={} cplx={} step={} re={} im={} from={} to={} at={} ok={}",
                    r.id,
                    r.name,
                    r.expression,
                    r.mtype,
                    r.complex,
                    r.step,
                    r.re.is_some(),
                    r.im.is_some(),
                    r.from.is_some(),
                    r.to.is_some(),
                    r.at.is_some(),
                    r.success
                )
            };
            if shape(o) != shape(t) {
                failures.push(format!(
                    "{stem}: db row ours [{}] ltspice [{}]",
                    shape(o),
                    shape(t)
                ));
            }
        }
        let ours = format::meas_log(&stmts, &results, &opts);
        let theirs = golden_meas_text(&log);
        let ol: Vec<&str> = ours.lines().collect();
        let tl: Vec<&str> = theirs.lines().collect();
        for (i, (a, b)) in ol.iter().zip(&tl).enumerate() {
            if a != b && !same_modulo_last_digits(a, b) {
                failures.push(format!(
                    "{stem} log line {i}:\n   ours: {a:?}\n  ltspc: {b:?}"
                ));
            }
        }
        if ol.len() != tl.len() {
            failures.push(format!(
                "{stem}: {} log lines vs LTspice {}",
                ol.len(),
                tl.len()
            ));
        }
    }
    eprintln!(
        "{}: checked {checked} results in {} circuits",
        dir.display(),
        stems.len()
    );
}
