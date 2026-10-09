//! The event-driven logic parts (`library/sym/Logic`, `library/sub/tsd_logic.lib`)
//! through the whole pipeline: schematic -> netlist -> `.digital` subcircuits ->
//! simulation -> change lists in the store, and `.meas` on `D(...)` at exact
//! edge times. Uses the gallery example `examples/counter_dac_rc.asc`.

use std::path::{Path, PathBuf};

use tspice_session::SessionConfig;
use tspice_session::pipeline::{self, RunControl, RunOptions, RunStatus};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn counter_dac_example_runs_with_exact_edges() {
    let dir = std::env::temp_dir().join(format!("tspice-logic-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let asc = dir.join("counter_dac_rc.asc");
    std::fs::copy(repo().join("examples/counter_dac_rc.asc"), &asc).unwrap();
    let cfg = SessionConfig::builtin_only();
    let lib = cfg.symbol_library();
    let out = pipeline::run(
        &asc,
        None,
        &cfg,
        &lib,
        &RunOptions::default(),
        &RunControl::default(),
    );
    let s = &out.summary;
    assert_eq!(s.status, RunStatus::Ok, "{:?} {:?}", s.error, s.diagnostics);
    // .meas on the digital clock: exactly one period
    let m = |name: &str| {
        s.measurements
            .iter()
            .find(|m| m.name.eq_ignore_ascii_case(name))
            .unwrap_or_else(|| panic!("no {name}: {:?}", s.measurements))
            .clone()
    };
    let tclk = m("tclk").value.expect("tclk");
    assert!((tclk - 1e-6).abs() < 1e-18, "tclk = {tclk:e}");
    // the clock is high from t = 0 (its first edge is at 0, so it is high at
    // the operating point) and rises at 1u, 2u, ...: the counter's 16th
    // count wraps it to 0 (q3 falls) at exactly 16u
    let twrap = m("twrap").value.expect("twrap");
    assert!((twrap - 16e-6).abs() < 1e-18, "twrap = {twrap:e}");
    // the staircase average over a full count cycle: mid-scale of the DAC
    let vavg = m("vavg").value.expect("vavg");
    assert!((vavg - 1.5).abs() < 0.01, "vavg = {vavg}");
    // the change lists are in the store next to the .raw, for the viewer
    let raw = s.files.raw.clone().expect("raw");
    let v = tspice_wave::rpc::digital_json(&raw);
    let names: Vec<&str> = v["runs"][0]["traces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    for want in ["D(clk)", "D(q0)", "D(q3)"] {
        assert!(
            names.iter().any(|n| n.eq_ignore_ascii_case(want)),
            "{want} not in {names:?}"
        );
    }
    // no "no path to ground" noise for the logic-only nets
    let log = out.log;
    assert!(!log.contains("no path to ground"), "{log}");
    let _ = std::fs::remove_dir_all(&dir);
}
