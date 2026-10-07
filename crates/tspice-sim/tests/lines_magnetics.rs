//! Unit-level circuit tests for transmission lines, magnetics and switches
//! (netlists inline; oracle comparisons live in conformance/).

use tspice_wave::dataset::{Columns, Dataset};

fn run(net: &str) -> Result<Dataset, tspice_sim::SimError> {
    let n = tspice_netlist::parse_str(net, "test.cir");
    let r = tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default())
        .unwrap_or_else(|e| panic!("elaboration failed:\n{e}"));
    tspice_sim::simulate_plan(&r.circuits, &tspice_sim::SimOptions::default())
}

/// Real column `name` (case-insensitive) of the first run.
fn col(ds: &Dataset, name: &str) -> Vec<f64> {
    let i = ds
        .variables
        .iter()
        .position(|v| v.name.eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("no variable {name}"));
    match &ds.runs[0].columns {
        Columns::Real(c) => c[i].clone(),
        _ => panic!("complex data"),
    }
}

/// Linear interpolation of `y(x)` at `t`.
fn at(x: &[f64], y: &[f64], t: f64) -> f64 {
    let k = x.partition_point(|v| *v < t);
    if k == 0 {
        return y[0];
    }
    if k >= x.len() {
        return y[y.len() - 1];
    }
    let f = (t - x[k - 1]) / (x[k] - x[k - 1]);
    y[k - 1] + f * (y[k] - y[k - 1])
}

#[test]
fn k_statement_finds_schematic_named_inductor() {
    // `L§T1a` is how a schematic inductor named T1a is netlisted; LTspice's
    // K statement accepts the bare InstName.
    let ds = run("* k\n\
        V1 a 0 SINE(0 1 1k)\n\
        R1 a b 1\n\
        L§T1a b 0 1m\n\
        L§T1b c 0 1m\n\
        R2 c 0 1k\n\
        K1 T1a T1b 1\n\
        .tran 0 2m 0 1u\n\
        .end\n")
    .unwrap();
    let t = col(&ds, "time");
    let vc = col(&ds, "V(c)");
    let peak = vc.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    assert!(peak > 0.5, "secondary not coupled: {peak}");
    assert!(t.len() > 10);
}

#[test]
fn chan_core_follows_virgin_curve_then_minor_loop() {
    // gapless, A = N = Lm = 1: flux = B, I = H (oracle-confirmed formulas)
    let ds = run("* chan\n\
        I1 0 a PWL(0 0 1 100 2 -100)\n\
        L1 a 0 Hc=16 Bs=.44 Br=.10 A=1 Lm=1 Lg=0 N=1\n\
        .tran 0 2 0 2m\n\
        .end\n")
    .unwrap();
    let t = col(&ds, "time");
    let f = col(&ds, "L1:flux");
    // virgin curve at H = 50: Binit(50)
    let b = at(&t, &f, 0.5);
    assert!((b - 0.205276).abs() < 2e-5, "{b}");
    // LTspice: H=-10.6 on the way down -> B=+0.023480
    let b = at(&t, &f, 1.553);
    assert!((b - 0.023480).abs() < 2e-5, "{b}");
}

#[test]
fn k_rejects_nonlinear_inductor() {
    let e = run("* k\n\
        V1 a 0 SINE(0 1 1k)\n\
        R1 a b 1\n\
        L1 b 0 Hc=16 Bs=.44 Br=.10 A=1e-4 Lm=0.1 N=100\n\
        L2 c 0 1m\n\
        R2 c 0 1k\n\
        K1 L1 L2 1\n\
        .tran 0 2m 0 1u\n\
        .end\n")
    .unwrap_err();
    assert!(e.to_string().contains("non-linear inductors"), "{e}");
}

#[test]
fn chan_core_requires_geometry() {
    let e = run("* chan\n\
        I1 0 a 1\n\
        L1 a 0 Hc=16 Bs=.44 Br=.10 Lm=1 N=1\n\
        .tran 1\n\
        .end\n")
    .unwrap_err();
    assert!(e.to_string().contains("cross sectional area"), "{e}");
}
