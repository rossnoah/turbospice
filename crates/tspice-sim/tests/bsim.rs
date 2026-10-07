//! BSIM3/BSIM4 spot checks against LTspice operating points (oracle values
//! recorded in re/docs/spec/answers.md). The full sweeps are in
//! conformance/circuits/bsim3 and bsim4.

fn dc(src: &str) -> tspice_wave::dataset::Dataset {
    let n = tspice_netlist::parse_str(src, "t.cir");
    let elab =
        tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default()).expect("elaborate");
    tspice_sim::simulate_plan(&elab.circuits, &tspice_sim::SimOptions::default()).expect("simulate")
}

fn col(ds: &tspice_wave::dataset::Dataset, name: &str) -> Vec<f64> {
    let i = ds.var_index(name).unwrap_or_else(|| panic!("no {name}"));
    ds.runs[0].columns.real(i)
}

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-30)
}

#[test]
fn bsim3_defaults_match_ltspice() {
    let ds = dc(
        "* bsim3\nVg g 0 1.2\nVd d 0 1.5\nM1 d g 0 0 N8 L=1u W=10u\nM3 d g 0 0 N49 L=1u W=10u\n\
        .model N8 NMOS(Level=8)\n.model N49 NMOS(Level=49 tox=1e-8 vth0=0.5)\n.dc Vg 0 3 0.5\n.end\n",
    );
    let m1 = col(&ds, "Id(M1)");
    let m3 = col(&ds, "Id(M3)");
    // LTspice 26.1.1
    assert!(close(m1[6], 3.1579282051098035e-4, 1e-9), "{}", m1[6]);
    assert!(close(m1[4], 1.1782421512429783e-5, 1e-9), "{}", m1[4]);
    assert!(close(m3[3], 3.450387773399384e-4, 1e-9), "{}", m3[3]);
    assert!(close(m3[1], 4.21528271054229e-8, 1e-8), "{}", m3[1]);
}

#[test]
fn bsim4_defaults_match_ltspice() {
    let ds = dc(
        "* bsim4\nVg g 0 1.2\nVd d 0 1.5\nM1 d g 0 0 N14 L=1u W=10u\nM2 d g 0 0 N54 L=0.1u W=1u\n\
        .model N14 NMOS(Level=14)\n.model N54 NMOS(Level=54 toxe=2n vth0=0.35)\n.dc Vg 0 3 0.5\n.end\n",
    );
    let m1 = col(&ds, "Id(M1)");
    let m2 = col(&ds, "Id(M2)");
    // LTspice 26.1.1
    assert!(close(m1[2], 1.3282800094881774e-3, 1e-9), "{}", m1[2]);
    assert!(close(m1[6], 7.48491786660416e-3, 1e-9), "{}", m1[6]);
    assert!(close(m2[1], 2.0809210014624337e-5, 1e-9), "{}", m2[1]);
    assert!(close(m2[5], 2.2784022381878077e-3, 1e-9), "{}", m2[5]);
}

#[test]
fn bsim_default_geometry_is_5u() {
    let ds = dc(
        "* l/w\nVg g 0 1.5\nVd d 0 1.5\nM1 d g 0 0 N8\nM2 d g 0 0 N14\n\
        .model N8 NMOS(Level=8)\n.model N14 NMOS(Level=14)\n.dc Vg 1.5 1.5 1\n.end\n",
    );
    // LTspice 26.1.1 (= L=W=5u)
    assert!(close(col(&ds, "Id(M1)")[0], 2.234743646e-10, 1e-8));
    assert!(close(col(&ds, "Id(M2)")[0], 3.359067015e-4, 1e-8));
}

#[test]
fn bsim4_fatal_check_stops_the_run() {
    // LTspice: "Fatal: Vsat at current temperature = -5.27992e+09 is not positive."
    let n = tspice_netlist::parse_str(
        "* fatal\nVd d 0 1\nVg g 0 1\nM1 d g 0 0 T3 L=0.1u W=2u\n\
         .model T3 NMOS(Level=14 tempMod=1 Toxe=2n Tnom=25)\n.op\n.end\n",
        "t.cir",
    );
    let elab = tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default()).unwrap();
    let err = tspice_sim::simulate_plan(&elab.circuits, &tspice_sim::SimOptions::default())
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("Vsat at current temperature = -5.27992e+09"),
        "{err}"
    );
}
