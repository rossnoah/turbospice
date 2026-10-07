//! Analysis-level checks on small circuits with closed-form answers:
//! `.noise` generators, `.net` network parameters, stepped single-point axes.

use num_complex::Complex64;
use tspice_wave::dataset::{Dataset, VarKind};

fn run(netlist: &str) -> Dataset {
    let n = tspice_netlist::parse_str(netlist, "t.cir");
    let elab = tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default())
        .unwrap_or_else(|e| panic!("elaboration failed: {e}"));
    tspice_sim::simulate_plan(&elab.circuits, &Default::default()).expect("simulation")
}

fn real(ds: &Dataset, name: &str, run: usize) -> Vec<f64> {
    let i = ds
        .var_index(name)
        .unwrap_or_else(|| panic!("no vector {name}; have {:?}", ds.variables));
    ds.runs[run].columns.real(i)
}

fn cplx(ds: &Dataset, name: &str) -> Vec<Complex64> {
    let i = ds
        .var_index(name)
        .unwrap_or_else(|| panic!("no vector {name}; have {:?}", ds.variables));
    ds.runs[0].columns.complex(i)
}

const K: f64 = 1.380649e-23;
const Q: f64 = 1.602176634e-19;
const T: f64 = 300.15;

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-300)
}

#[test]
fn noise_of_source_rser_inductor_rpar_and_bsource() {
    // every generator sees the same 1k || 1k = 500 ohm at `out` (low frequency)
    let ds = run("t
V1 in 0 0 AC 1 Rser=1k
L1 in out 1n Rser=0.001 Rpar=1G
B1 out 0 R=1k
R2 out 0 1k
.noise V(out) V1 list 1
.end
");
    let names: Vec<&str> = ds.variables.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "frequency",
            "gain",
            "v(B1)",
            "v(L1)",
            "v(R2)",
            "v(V1)",
            "v(onoise)",
            "v(inoise)"
        ]
    );
    // B1 R= only contributes gmin noise; it still loads the node with 1k
    let z = 1.0 / (1.0 / 1000.0 + 1.0 / 1000.0 + 1.0 / 1000.0);
    let vb1 = real(&ds, "v(B1)", 0)[0];
    assert!(close(vb1, (4.0 * K * T * 1e-12).sqrt() * z, 1e-4), "{vb1}");
    let vr2 = real(&ds, "v(R2)", 0)[0];
    assert!(close(vr2, (4.0 * K * T / 1000.0).sqrt() * z, 1e-4), "{vr2}");
    // V1's Rser=1k: its noise current is the same as R2's
    let vv1 = real(&ds, "v(V1)", 0)[0];
    assert!(close(vv1, vr2, 1e-4), "{vv1} vs {vr2}");
    assert_eq!(ds.variables[1].kind, VarKind::Gain);
}

#[test]
fn plain_inductor_is_noiseless_and_isource_gain_is_impedance() {
    let ds = run("t
I1 0 out AC 1
L1 out a 1m
R1 a 0 1k
.noise V(out) I1 list 1k
.end
");
    assert!(ds.var_index("v(L1)").is_none());
    assert!(ds.var_index("i(inoise)").is_some());
    assert_eq!(ds.variables[1].kind, VarKind::Impedance);
}

#[test]
fn diode_shot_noise_at_zero_bias_is_thermal_of_gd_plus_gmin() {
    // zero bias: 2q(Id + 2 Is/N) + 4kT gmin = 4kT (Is/(N Vt) + gmin)
    let ds = run("t
Vin in 0 0 AC 1
Rin in d 1G
D1 d 0 DN
.model DN D(Is=1e-14 N=1.5)
.noise V(d) Vin list 1
.end
");
    let vs = real(&ds, "v(D1.sid)", 0)[0];
    let vr = real(&ds, "v(Rin)", 0)[0];
    let psd = (vs / vr).powi(2) * 4.0 * K * T / 1e9;
    let vt = K * T / Q;
    let want = 4.0 * K * T * (1e-14 / (1.5 * vt) + 1e-12);
    assert!(close(psd, want, 1e-3), "{psd} vs {want}");
}

#[test]
fn net_one_port_resistor() {
    // Zin of a 50 ohm load seen from a current source; S11 against 1 ohm
    let ds = run("t
I1 0 a AC 1
R1 a 0 50
.ac list 1k
.net I1
.end
");
    let z = cplx(&ds, "Zin(I1)")[0];
    assert!((z - 50.0).norm() < 1e-9, "{z}");
    let y = cplx(&ds, "Yin(I1)")[0];
    assert!((y - 0.02).norm() < 1e-12, "{y}");
    let s = cplx(&ds, "S11(I1)")[0];
    assert!((s - 49.0 / 51.0).norm() < 1e-12, "{s}");
}

#[test]
fn net_two_port_attenuator_is_matched() {
    // 50 ohm T attenuator (6 dB): Rs/Rout = 50 -> S11 = S22 = 0, S21 = 0.5
    let ds = run("t
V1 in 0 AC 1 Rser=50
Ra in m 16.6667
Rb m out 16.6667
Rc m 0 66.6667
Rout out 0 50
.ac list 1Meg
.net I(Rout) V1
.end
");
    let s11 = cplx(&ds, "S11(V1)")[0];
    let s21 = cplx(&ds, "S21(V1)")[0];
    let s22 = cplx(&ds, "S22(V1)")[0];
    assert!(s11.norm() < 1e-5, "{s11}");
    assert!(s22.norm() < 1e-5, "{s22}");
    assert!((s21 - 0.5).norm() < 1e-5, "{s21}");
    let zin = cplx(&ds, "Zin(V1)")[0];
    assert!((zin - 50.0).norm() < 1e-3, "{zin}");
    // the ordinary .ac vectors follow
    assert!(ds.var_index("V(out)").unwrap() > ds.var_index("Yin(V1)").unwrap());
}

#[test]
fn stepped_single_frequency_uses_step_axis() {
    let ds = run("t
V1 in 0 0 AC 1
R1 in out {r}
C1 out 0 1u
.step param r list 1k 2k
.ac list 1k
.end
");
    assert_eq!(ds.variables[0].name, "r");
    assert_eq!(ds.variables[0].kind, VarKind::Param);
    assert_eq!(ds.runs.len(), 2);
    assert_eq!(ds.runs[1].columns.complex(0)[0].re, 2000.0);
}
