//! Harness self-test on the real corpus: LTspice's own output must pass every
//! test, and a deliberately wrong "simulator" must be caught.

use num_complex::Complex64;
use std::path::PathBuf;
use tspice_conformance::corpus::{self, Case};
use tspice_conformance::sim::{FnSimulator, GoldenEcho, SimError, SimOutput, Unavailable};
use tspice_conformance::{Status, report, run_all, run_case};
use tspice_wave::dataset::{Columns, Dataset};

fn cases(filters: &[&str]) -> Vec<Case> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let f: Vec<String> = filters.iter().map(|s| s.to_string()).collect();
    corpus::discover(&root.join("circuits"), &root.join("golden"), &f)
}

#[test]
fn golden_echo_passes_everything() {
    // Library goldens are generated locally and not committed; skip cases
    // whose goldens are missing.
    let cs: Vec<_> = cases(&[]).into_iter().filter(|c| c.has_golden()).collect();
    assert!(cs.len() >= 40, "corpus has {} circuits", cs.len());
    let reps = run_all(&cs, &GoldenEcho);
    // Known-diff circuits document gaps in our .meas evaluation, which also
    // shows when it re-measures LTspice's own waveforms.
    let bad: Vec<_> = reps
        .iter()
        .filter(|r| r.status != Status::Pass && r.status != Status::KnownDiff)
        .collect();
    for r in &bad {
        eprintln!("{} {:?} {:?} {:?}", r.rel, r.status, r.message, r.worst());
    }
    assert!(bad.is_empty());
    // every test compared something
    assert!(reps.iter().all(|r| !r.checks.is_empty()));
    let md = report::markdown(&reps);
    assert!(md.contains("| **total** |"));
}

fn scaled(ds: &Dataset, k: f64) -> Dataset {
    let mut d = ds.clone();
    for run in &mut d.runs {
        match &mut run.columns {
            Columns::Real(c) => c
                .iter_mut()
                .skip(1)
                .for_each(|col| col.iter_mut().for_each(|v| *v *= k)),
            Columns::Complex(c) => c
                .iter_mut()
                .skip(1)
                .for_each(|col| col.iter_mut().for_each(|v| *v *= Complex64::new(k, 0.0))),
        }
    }
    d
}

#[test]
fn perturbed_results_fail() {
    // 1% gain error: beyond the 1e-3 tolerance tier
    let sim = FnSimulator(|case: &Case| {
        let g = case.golden().map_err(SimError::Failed)?;
        Ok(SimOutput {
            main: g.main.map(|d| scaled(&d, 1.01)),
            op: g.op.map(|d| scaled(&d, 1.01)),
            log: None,
            files: Vec::new(),
            meas: None,
        })
    });
    for c in cases(&[
        "sources/pulse_rc",
        "analysis/ac_rlc",
        "param/expressions",
        "meas/tran_all",
    ]) {
        let r = run_case(&c, &sim);
        assert_eq!(r.status, Status::Fail, "{} should fail", c.rel);
    }
    // a 10 ns delay of a switching node is caught by edge timing
    let shift = FnSimulator(|case: &Case| {
        let mut g = case.golden().map_err(SimError::Failed)?;
        if let Some(d) = &mut g.main
            && let Columns::Real(c) = &mut d.runs[0].columns
        {
            c[0].iter_mut().for_each(|t| *t += 1e-7);
        }
        Ok(g)
    });
    let c = &cases(&["devices/buck_ideal"])[0];
    let r = run_case(c, &shift);
    assert_eq!(r.status, Status::Fail);
    assert!(
        r.checks.iter().any(|k| k.kind == "edge" && !k.pass),
        "{:#?}",
        r.worst()
    );
}

#[test]
fn unavailable_simulator_skips() {
    let r = run_all(&cases(&["param/"]), &Unavailable);
    assert!(r.iter().all(|r| r.status == Status::Skipped));
}
