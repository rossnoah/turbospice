//! Run the whole `conformance/` corpus through tspice-sim via the
//! `tspice-conformance` harness hook and print the pass rate per category.
//!
//! The `sim/` category (this crate's own goldens) must pass; other
//! categories are reported only (`--nocapture` shows the table). Reports
//! are written to `conformance/work/report-sim/`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tspice_conformance::corpus::Case;
use tspice_conformance::sim::{FnSimulator, SimError, SimOutput};
use tspice_conformance::{Status, corpus, report, run_all};
use tspice_netlist::circuit::Analysis;

const CASE_TIMEOUT: Duration = Duration::from_secs(60);

fn run_tspice(case: &Case) -> Result<SimOutput, SimError> {
    let n =
        tspice_netlist::parse_file(&case.circuit).map_err(|e| SimError::Failed(e.to_string()))?;
    let elab = tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default())
        .map_err(|e| SimError::Unsupported(format!("elaboration: {e}")))?;
    let cancel = Arc::new(AtomicBool::new(false));
    let opts = tspice_sim::SimOptions {
        progress: None,
        cancel: Some(cancel.clone()),
        ..Default::default()
    };
    // watchdog: cancel runaway simulations
    let done = Arc::new(AtomicBool::new(false));
    {
        let (cancel, done) = (cancel.clone(), done.clone());
        std::thread::spawn(move || {
            let t0 = std::time::Instant::now();
            while !done.load(Ordering::Relaxed) {
                if t0.elapsed() > CASE_TIMEOUT {
                    cancel.store(true, Ordering::Relaxed);
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        });
    }
    let main = tspice_sim::simulate_plan(&elab.circuits, &opts);
    let op = match elab.circuits.first().and_then(|c| c.analyses.first()) {
        Some(Analysis::Tran { uic: false, .. })
        | Some(Analysis::Ac { .. })
        | Some(Analysis::Noise { .. })
        | Some(Analysis::Tf { .. })
            if elab.circuits.len() == 1 =>
        {
            tspice_sim::simulate_op(&elab.circuits[0]).ok()
        }
        _ => None,
    };
    done.store(true, Ordering::Relaxed);
    match main {
        Ok(ds) => Ok(SimOutput {
            main: Some(ds),
            op,
            log: None,
            files: Vec::new(),
            meas: None,
        }),
        Err(tspice_sim::SimError::Unsupported(m)) => Err(SimError::Unsupported(m)),
        Err(tspice_sim::SimError::Setup(m)) if m.contains("no analysis") => {
            Err(SimError::Unsupported(m))
        }
        Err(e) => Err(SimError::Failed(e.to_string())),
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance")
        .canonicalize()
        .unwrap()
}

#[test]
fn corpus_through_tspice_sim() {
    let root = root();
    let filters: Vec<String> = std::env::var("CORPUS_FILTER").ok().into_iter().collect();
    let cases = corpus::discover(&root.join("circuits"), &root.join("golden"), &filters);
    assert!(!cases.is_empty(), "no conformance circuits found");
    let sim = FnSimulator(run_tspice);
    let reports = run_all(&cases, &sim);
    let _ = report::write(&root.join("work/report-sim"), &reports);
    let s = report::summarize(&reports);
    eprintln!(
        "\n{:<12} {:>5} {:>5} {:>5} {:>6} {:>5} {:>5}  pass%",
        "category", "tests", "pass", "fail", "kdiff", "error", "skip"
    );
    for (f, fs) in &s.features {
        eprintln!(
            "{:<12} {:>5} {:>5} {:>5} {:>6} {:>5} {:>5}  {:>5.1}",
            f,
            fs.tests,
            fs.pass,
            fs.fail,
            fs.known_diff,
            fs.error,
            fs.skipped,
            fs.pass_pct()
        );
    }
    let t = &s.total;
    eprintln!(
        "{:<12} {:>5} {:>5} {:>5} {:>6} {:>5} {:>5}  {:>5.1}",
        "TOTAL",
        t.tests,
        t.pass,
        t.fail,
        t.known_diff,
        t.error,
        t.skipped,
        t.pass_pct()
    );
    if std::env::var_os("CORPUS_VERBOSE").is_some() {
        for r in &reports {
            if r.status != Status::Pass {
                let worst = r.worst().map(|c| {
                    format!(
                        "{} {} err {:.3e} lim {:.1e}",
                        c.kind, c.name, c.error, c.limit
                    )
                });
                eprintln!(
                    "{:?} {} {} {}",
                    r.status,
                    r.rel,
                    r.message.clone().unwrap_or_default(),
                    worst.unwrap_or_default()
                );
            }
        }
    }
    if let Some(sim) = s.features.get("sim") {
        assert_eq!(
            sim.fail + sim.error,
            0,
            "tspice-sim's own conformance circuits must pass"
        );
    }
}
