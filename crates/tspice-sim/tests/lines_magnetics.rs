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
fn bsource_sees_reported_switch_current() {
    // LTspice: I(S) flows n2 -> n1 and a B-source sees the same value
    let ds = run("* sense\n\
        V1 a 0 1\n\
        S1 a b c 0 SW1\n\
        R1 b 0 10\n\
        V2 c 0 1\n\
        B1 x 0 V=I(S1)\n\
        W1 a d V2 CS1\n\
        R2 d 0 10\n\
        B2 y 0 V=I(W1)\n\
        .model SW1 SW(Ron=1 Roff=1Meg Vt=0.5)\n\
        .model CS1 CSW(Ron=1 Roff=1Meg It=-1)\n\
        .op\n\
        .end\n")
    .unwrap();
    let is = col(&ds, "I(S1)")[0];
    assert!((is + 1.0 / 11.0).abs() < 1e-9, "{is}");
    assert!((col(&ds, "V(x)")[0] - is).abs() < 1e-12);
    let iw = col(&ds, "I(W1)")[0];
    assert!((iw - 1.0 / 11.0).abs() < 1e-9, "{iw}");
    assert!((col(&ds, "V(y)")[0] - iw).abs() < 1e-12);
}

#[test]
fn switch_lser_is_a_series_inductor() {
    let ds = run("* lser\n\
        V1 in 0 PULSE(0 10 0 1u 1u 1 2)\n\
        S1 in o in 0 SWL\n\
        R1 o 0 10\n\
        .model SWL SW(Ron=1 Roff=1Meg Vt=0.5 Vh=-.2 Lser=1u)\n\
        .tran 0 20u 0 10n\n\
        .end\n")
    .unwrap();
    let t = col(&ds, "time");
    let v = col(&ds, "V(o)");
    // final value 10*10/11; time constant L/R = 1u/11
    assert!((at(&t, &v, 19e-6) - 100.0 / 11.0).abs() < 1e-6);
    assert!(at(&t, &v, 1.02e-6) < 9.0);
}

#[test]
fn ltra_rlc_settles_to_series_resistance() {
    // DC: an RLC line is its series resistance R*len
    let ds = run("* ltra\n\
        V1 in 0 PULSE(0 1 0 1n 1n 1 2)\n\
        R1 in a 50\n\
        O1 a 0 b 0 RLC\n\
        R2 b 0 50\n\
        .model RLC LTRA(R=10 L=250n C=100p len=2)\n\
        .tran 0 2u\n\
        .end\n")
    .unwrap();
    let vb = *col(&ds, "V(b)").last().unwrap();
    assert!((vb - 50.0 / 120.0).abs() < 2e-3, "{vb}");
}

#[test]
fn ltra_rejects_rlcg() {
    let e = run("* ltra\n\
        V1 a 0 1\n\
        O1 a 0 b 0 X\n\
        R2 b 0 50\n\
        .model X LTRA(R=10 L=250n C=100p G=1m len=1)\n\
        .tran 0 10n\n\
        .end\n")
    .unwrap_err();
    assert!(e.to_string().contains("Nonzero G"), "{e}");
}

#[test]
fn urc_expands_into_lumps() {
    let ds = run("* urc\n\
        V1 a 0 1\n\
        U1 a b 0 M L=1m\n\
        R2 b 0 10k\n\
        .model M URC(Rperl=10Meg Cperl=1n)\n\
        .op\n\
        .end\n")
    .unwrap();
    // DC: the line is 10k in series
    assert!((col(&ds, "V(b)")[0] - 0.5).abs() < 1e-9);
    assert!(ds.variables.iter().any(|v| v.name == "I(U1#rlo4)"));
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
