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

fn tran_case(name: &str, tol_nrms: f64, skip: &[&str]) {
    let p = load(name);
    let ds = simulate(&p);
    let (r, m) = compare_tran(name, &ds, &raw(name), skip);
    eprintln!("{name}: worst nrms {r:.2e}, worst max {m:.2e}");
    assert!(r < tol_nrms, "{name}: waveform nrms {r:.2e}");
}

#[test]
fn rc_tran() {
    tran_case("rc_tran", 2e-3, &[]);
}

#[test]
fn rl_tran() {
    tran_case("rl_tran", 2e-3, &[]);
}

#[test]
fn rlc_tran() {
    tran_case("rlc_tran", 5e-3, &[]);
}

#[test]
fn xfmr_tran() {
    tran_case("xfmr_tran", 5e-3, &[]);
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
    tran_case("diode_rect", 1e-2, &[]);
}

#[test]
fn switch_hyst() {
    tran_case("switch_hyst", 1e-2, &[]);
}

#[test]
fn buck() {
    // LTspice rings for a few samples at DCM onset (its own trap ringing); we stay smooth.
    tran_case("buck", 5e-2, &[]);
}
