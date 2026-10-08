//! Differential tests against LTspice 26.1.1 goldens in `conformance/golden/sim/`.
//! Run with `--nocapture` to see the per-variable agreement table.

mod common;

use common::*;

fn raw(name: &str) -> Raw {
    Raw::read(&golden_path(name, "raw"))
}

fn op_case(name: &str, floor: f64, tol: f64) {
    let p = load(name);
    let ds = simulate(&p);
    let worst = compare_op(name, &ds, &raw(name), floor);
    eprintln!("{name}: worst OP rel err {worst:.2e}");
    assert!(worst < tol, "{name}: OP mismatch {worst:.2e}");
}

/// `tol_v`: NRMS limit for node voltages; `tol_all`: limit for every vector
/// (device currents include capacitive spikes at edges, which are sensitive
/// to time-point placement).
fn tran_case(name: &str, tol_v: f64, tol_all: f64, skip: &[&str]) {
    let p = load(name);
    let ds = simulate(&p);
    let (v, a) = compare_tran(name, &ds, &raw(name), skip);
    eprintln!("{name}: worst nrms voltages {v:.2e}, all vectors {a:.2e}");
    assert!(
        v < tol_v && a < tol_all,
        "{name}: waveform nrms V {v:.2e} all {a:.2e}"
    );
}

#[test]
fn rc_tran() {
    tran_case("rc_tran", 2e-3, 2e-3, &[]);
}

#[test]
fn rl_tran() {
    tran_case("rl_tran", 2e-3, 2e-3, &[]);
}

#[test]
fn rlc_tran() {
    tran_case("rlc_tran", 5e-3, 5e-3, &[]);
}

#[test]
fn xfmr_tran() {
    tran_case("xfmr_tran", 5e-3, 5e-3, &[]);
}

#[test]
fn rlc_ac() {
    let p = load("rlc_ac");
    let ds = simulate(&p);
    let (db, deg) = compare_ac(
        "rlc_ac",
        &ds,
        &raw("rlc_ac"),
        &["V(out)", "V(b)", "V(a)", "I(L1)", "I(V1)", "I(C2)"],
    );
    assert!(db < 1e-6 && deg < 1e-5, "ac mismatch {db} dB {deg} deg");
}

#[test]
fn ctrl_op() {
    op_case("ctrl_op", 1e-12, 1e-6);
}

#[test]
fn diode_op() {
    op_case("diode_op", 1e-12, 1e-5);
}

#[test]
fn diode_rect() {
    tran_case("diode_rect", 1e-2, 1e-2, &[]);
}

#[test]
fn switch_hyst() {
    tran_case("switch_hyst", 1e-2, 1e-2, &[]);
}

#[test]
fn buck() {
    // LTspice rings for a few samples at DCM onset (its own trap ringing); we stay smooth.
    // Most of the V(sw) error is one sample per cycle at t = n*10u + 4.015u,
    // where the gate lands exactly on Vt: LTspice still has the switch on
    // there (round-off), tspice has it off.
    tran_case("buck", 6e-2, 6e-2, &[]);
}

fn dc_case(name: &str, tol: f64) {
    let p = load(name);
    let ds = simulate(&p);
    let w = compare_dc(name, &ds, &raw(name));
    eprintln!("{name}: worst DC err/range {w:.2e}");
    assert!(w < tol, "{name}: dc mismatch {w:.2e}");
}

#[test]
fn bjt_op() {
    op_case("bjt_op", 1e-12, 2e-4);
}

#[test]
fn jfet_op() {
    op_case("jfet_op", 1e-12, 1e-5);
}

#[test]
fn bjt_ac() {
    let p = load("bjt_ac");
    let ds = simulate(&p);
    let (db, deg) = compare_ac(
        "bjt_ac",
        &ds,
        &raw("bjt_ac"),
        &[
            "V(out)", "V(c)", "V(b)", "V(e)", "Ic(Q1)", "Ib(Q1)", "I(Vin)",
        ],
    );
    assert!(db < 1e-3 && deg < 1e-2, "bjt ac mismatch {db} dB {deg} deg");
}

#[test]
fn bjt_switch() {
    tran_case("bjt_switch", 2e-3, 1e-1, &[]);
}

#[test]
fn mos_inv_dc() {
    dc_case("mos_inv_dc", 1e-3);
}

#[test]
fn mos_tran() {
    tran_case("mos_tran", 2e-3, 1.5e-1, &[]);
}

#[test]
fn vdmos_dc() {
    dc_case("vdmos_dc", 1e-4);
}

#[test]
fn vdmos_switch() {
    // the turn-off edge of V(d) lands one step apart from LTspice's (the
    // LTE grid diverges by 10% at the turn-on, 1.0135 us), which alone is
    // 1.2e-2 nrms
    tran_case("vdmos_switch", 1.5e-2, 2e-1, &[]);
}

#[test]
fn tf_v() {
    op_case("tf_v", 1e-12, 1e-9);
}

#[test]
fn tf_i() {
    op_case("tf_i", 1e-12, 1e-4);
}
