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

fn run_in(netlist: &str, base: &std::path::Path) -> Dataset {
    let n = tspice_netlist::parse_str(netlist, "t.cir");
    let elab = tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default())
        .unwrap_or_else(|e| panic!("elaboration failed: {e}"));
    let opts = tspice_sim::SimOptions {
        output_base: Some(base.to_path_buf()),
        ..Default::default()
    };
    tspice_sim::simulate_plan(&elab.circuits, &opts).expect("simulation")
}

fn interp(x: &[f64], y: &[f64], q: f64) -> f64 {
    let i = x.partition_point(|&v| v <= q).clamp(1, x.len() - 1);
    y[i - 1] + (q - x[i - 1]) / (x[i] - x[i - 1]) * (y[i] - y[i - 1])
}

#[test]
fn savestate_then_loadstate_continues_the_run() {
    let dir = std::env::temp_dir().join(format!("tspice-state-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ckt = "t
V1 in 0 PULSE(0 1 0 1u 1u 0.5m 1m)
R1 in out 1k
C1 out 0 1u
L1 out x 10m
R2 x 0 100
.tran 0 2.3m 0 5u
";
    let full = run_in(
        &format!("{ckt}.savestate \"mid.state\" time=1.25m\n.savestate\n.end\n"),
        &dir.join("full"),
    );
    assert!(
        full.meta
            .iter()
            .any(|(k, v)| k == "StateSaved" && v.contains("mid.state"))
    );
    assert!(dir.join("mid.state").exists() && dir.join("full.state").exists());
    let tf = full.runs[0].axis();
    // a save time is a hard breakpoint
    assert!(tf.iter().any(|&t| (t - 1.25e-3).abs() < 1e-15));
    let part = run_in(
        &format!("{ckt}.loadstate \"mid.state\"\n.end\n"),
        &dir.join("part"),
    );
    let tp = part.runs[0].axis();
    assert_eq!(tp[0], 1.25e-3);
    // first step: a tenth of the step planned at the save (5e-7), taken twice
    assert!(((tp[1] - tp[0]) - 5e-8).abs() < 1e-15, "{}", tp[1] - tp[0]);
    assert!(((tp[2] - tp[1]) - 5e-8).abs() < 1e-15);
    let i = full.var_index("V(out)").unwrap();
    let (yf, yp) = (full.runs[0].columns.real(i), part.runs[0].columns.real(i));
    for (k, &t) in tp.iter().enumerate().step_by(7) {
        let want = interp(&tf, &yf, t);
        assert!((yp[k] - want).abs() < 2e-4, "t={t}: {} vs {want}", yp[k]);
    }
    assert_eq!(*tp.last().unwrap(), 2.3e-3);
    // a missing default state file is only a warning
    let fresh = run_in(&format!("{ckt}.loadstate\n.end\n"), &dir.join("nofile"));
    assert_eq!(fresh.runs[0].axis()[0], 0.0);
    assert!(
        fresh
            .meta
            .iter()
            .any(|(k, v)| k == "Warning" && v.contains("loadstate"))
    );
    // reset: the raw is offset by the saved time
    let reset = run_in(
        &format!("{ckt}.loadstate \"mid.state\" reset\n.end\n"),
        &dir.join("reset"),
    );
    assert_eq!(
        reset.meta_get("Offset").map(|s| s.parse::<f64>().unwrap()),
        Some(1.25e-3)
    );
    let _ = std::fs::remove_dir_all(&dir);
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

/// Oracle: with every source zero the OP is "found by inspection", except
/// when the circuit has an A-device (then "Direct Newton iteration").
#[test]
fn op_by_inspection_unless_a_device() {
    let method = |ds: &Dataset| ds.meta_get("OpMethod").unwrap_or("").to_string();
    let plain = run("t\nV1 a 0 0\nR1 a o 1k\nR2 o 0 1k\n.op\n");
    assert_eq!(method(&plain), ".OP point found by inspection.");
    let adev = run("t\nV1 a 0 0\nA1 a 0 0 0 0 0 o 0 OTA G=1m\nR1 o 0 1k\n.op\n");
    assert!(
        method(&adev).starts_with("Direct Newton"),
        "{}",
        method(&adev)
    );
}

/// Oracle: `.tf` types its vectors transfer / impedance / impedance and
/// rejects a non-voltage-source output current.
#[test]
fn tf_vector_types() {
    let ds = run("t\nV1 in 0 1\nR1 in a 1k\nV2 a b 0\nR2 b 0 2k\n.tf I(V2) V1\n");
    assert_eq!(
        ds.meta_get("VarTypes"),
        Some("transfer\timpedance\timpedance")
    );
    assert_eq!(ds.variables[2].name, "V2#Output_impedance");
}

/// A 5-stage level-3 CMOS ring at reltol=1e-5 (bench issue 2): the gate
/// charge steps at threshold under forward body bias and the step becomes
/// too small (LTspice aborts too). The run completes with the smoothed
/// charge as a fallback and says so; at the default reltol the fallback is
/// not needed and LTspice's charge is kept.
#[test]
fn mos_charge_smoothing_is_a_fallback_only() {
    let ring = |reltol: &str| {
        let mut s = String::from(
            "ring\nVdd vdd 0 3.3\n\
             .model NM3 NMOS(Level=3 Vto=0.65 Kp=100e-6 Gamma=0.5 Phi=0.7 Tox=15e-9 Nsub=1e16 Uo=550 Vmax=1.5e5 Theta=0.1 Eta=0.02 Kappa=0.2 Xj=0.2e-6 Ld=0.05e-6 Cgso=2.5e-10 Cgdo=2.5e-10 Cj=2e-4 Cjsw=1e-9 Pb=0.8)\n\
             .model PM3 PMOS(Level=3 Vto=-0.7 Kp=40e-6 Gamma=0.55 Phi=0.7 Tox=15e-9 Nsub=1.5e16 Uo=200 Vmax=1.2e5 Theta=0.12 Eta=0.02 Kappa=0.2 Xj=0.2e-6 Ld=0.05e-6 Cgso=2.5e-10 Cgdo=2.5e-10 Cj=3e-4 Cjsw=1.2e-9 Pb=0.8)\n",
        );
        for k in 0..5 {
            let (a, b) = (format!("n{k}"), format!("n{}", (k + 1) % 5));
            s += &format!(
                "Mn{k} {b} {a} 0 0 NM3 W=2e-06 L=1e-06\nMp{k} {b} {a} vdd vdd PM3 W=5e-06 L=1e-06\nCl{k} {b} 0 10e-15\n"
            );
        }
        s += &format!(".ic V(n0)=0\n.tran 1.2e-10 3e-8\n.options reltol={reltol}\n.end\n");
        run(&s)
    };
    let smoothed = |ds: &Dataset| {
        ds.meta
            .iter()
            .any(|(k, v)| k == "Warning" && v.contains("gate charge smoothed"))
    };
    let tight = ring("1e-5");
    assert!(smoothed(&tight), "{:?}", tight.meta);
    let t = real(&tight, "time", 0);
    assert!((t.last().unwrap() - 3e-8).abs() < 1e-15);
    let normal = ring("1e-3");
    assert!(!smoothed(&normal), "{:?}", normal.meta);
}

#[test]
fn topologycheck0_island_sits_at_the_leak_balance() {
    // oracle (answers.md "topologycheck=0"): the c-d island follows the
    // capacitor leaks C*min(gfarad, gmin), whatever R2 is
    for (r2, want) in [("1u", 0.25), ("1k", 0.25), ("1meg", 0.25)] {
        let ds = run(&format!(
            "t
V1 a 0 1
R1 a b 1k
C1 b c 1n
R2 c d {r2}
C2 d 0 3n
.options topologycheck=0
.op
.end
"
        ));
        for n in ["V(c)", "V(d)"] {
            let v = real(&ds, n, 0)[0];
            assert!(close(v, want, 1e-6), "R2={r2} {n}={v}");
        }
        assert!(close(real(&ds, "V(b)", 0)[0], 1.0, 1e-9));
    }
    // a current into the island: 1p / (1e-21 + 3e-21)
    let ds = run("t
V1 a 0 1
R1 a b 1k
C1 b c 1n
R2 c d 1k
C2 d 0 3n
I1 0 d 1p
.options topologycheck=0
.op
.end
");
    assert!(close(real(&ds, "V(d)", 0)[0], 2.5e8, 1e-6));
}

#[test]
fn capacitor_leak_uses_gfarad_limited_to_gmin() {
    // oracle: 1 nF with gfarad=1e-3 gmin=1e-9 leaks 1e-18 S
    let ds = run("t
I1 0 a 1n
C1 a 0 1n
R1 a 0 1e15
.options gfarad=1e-3 gmin=1e-9
.op
.end
");
    assert!(close(real(&ds, "V(a)", 0)[0], 1e-9 / 1.001e-15, 1e-6));
}

#[test]
fn triggered_pulse_time_grid() {
    // oracle (answers.md "Trigger= time grid"): no negative-time PULSE
    // corners after the trigger; turned off at its fall start, the source
    // still lands on its fall end
    let ds = run("t
Vt t 0 PULSE(0 1 2u 10n 10n 3u 8u)
V2 b 0 PULSE(0 1 0.5u 10n 10n 0.5u 1u) Trigger=V(t)
R2 b 0 1k
.tran 0 8u 0 40n
.end
");
    let t = real(&ds, "time", 0);
    let has = |x: f64| t.iter().any(|v| (v - x).abs() < 1e-14);
    assert!(has(2.01e-6) && has(2.05e-6));
    assert!(!has(2.02e-6) && !has(2.03e-6));
    assert!(has(5.02e-6) && has(5.03e-6) && has(5.07e-6));
}

#[test]
fn diode_charge_current_settles_after_recovery_snap() {
    // A buck rectifier with transit time: after the recovery snaps within a
    // step the trapezoidal charge current must not keep alternating while the
    // diode is off (it did at +/-0.38 A; LTspice stays within +/-45 uA,
    // conformance diode/trr_ring).
    let ds = run("t
.model DX D(Is=1e-9 N=1.5 Rs=0.05 Cjo=100p M=0.4 Vj=0.6 Tt=50n BV=60 IBV=1e-6)
.model SW SW(Ron=50m Roff=1Meg Vt=0.5 Vh=-0.1)
V1 vin 0 24
Vg g 0 PULSE(0 1 0 5n 5n 2u 5u)
S1 vin sw g 0 SW
D1 0 sw DX
L1 sw out 22u Rser=10m
C1 out 0 10u
R1 out 0 5
.tran 0 100u 0
.end
");
    let t = real(&ds, "time", 0);
    let id = real(&ds, "I(D1)", 0);
    let worst = t
        .iter()
        .zip(&id)
        .filter(|(t, _)| (95.5e-6..=96.9e-6).contains(&t.abs()))
        .map(|(_, i)| i.abs())
        .fold(0.0, f64::max);
    assert!(
        worst < 1e-3,
        "I(D1) rings at {worst} A while the diode is off"
    );
}

/// A long chain of inverters built like the library's 74LVC1G macromodels
/// (supply-normalised B-source input, A-device with Trise, B-source push-pull
/// output). At the operating point a current-limited Trise output used to
/// give its pin no conductance (singular matrix from 22 stages on), and the
/// chain's thresholds, all crossed at the same supply level, needed more
/// Newton iterations than one source step allows (LTspice: source stepping
/// succeeds, 100 stages). Every other node is high.
#[test]
fn op_of_long_adev_trise_inverter_chain() {
    let n = 100;
    let mut net = String::from(
        "chain
.subckt inv a y vcc gnd
Bna na 0 V=V(a,gnd)/max(V(vcc,gnd),0.5)/0.9
A1 na 0 0 0 0 l 0 0 BUF Vhigh=1 Vlow=0 Td=1.5n Trise=1n
Bup vcc y I=V(l)*V(vcc,y)/18
Bdn y gnd I=(1-V(l))*V(y,gnd)/13
.ends inv
Vcc vcc 0 3.3
V0 n0 0 0
",
    );
    for i in 0..n {
        net.push_str(&format!("X{i} n{i} n{} vcc 0 inv\n", i + 1));
    }
    net.push_str(".op\n.end\n");
    let ds = run(&net);
    for i in 1..=n {
        let v = real(&ds, &format!("V(n{i})"), 0)[0];
        let want = if i % 2 == 1 { 3.3 } else { 0.0 };
        assert!((v - want).abs() < 1e-6, "V(n{i}) = {v}, want {want}");
    }
}

/// A-device outputs with Trise keep the inertial delay of Td: an output
/// pulse shorter than Td is absorbed, a longer one passes (oracle:
/// conformance/circuits/behavioral/adev_trise_inertial, max V(y) 0 for
/// overlaps of 0.5 and 1.5 ns, 1 for 2.5 and 4 ns at Td = 2 ns).
#[test]
fn adev_trise_output_rejects_pulses_shorter_than_td() {
    let ds = run("inertial
Va a 0 PWL(0 0 10n 0 10.01n 1)
Vb1 b1 0 PWL(0 1 11.5n 1 11.51n 0)
Vb2 b2 0 PWL(0 1 12.5n 1 12.51n 0)
A1 a b1 0 0 0 0 y1 0 AND Vhigh=1 Vlow=0 Td=2n Trise=1n
A2 a b2 0 0 0 0 y2 0 AND Vhigh=1 Vlow=0 Td=2n Trise=1n
.tran 0 30n 0 0.01n
.end
");
    let max = |n: &str| real(&ds, n, 0).into_iter().fold(f64::MIN, f64::max);
    assert!(max("V(y1)") < 1e-3, "1.5 ns pulse passed: {}", max("V(y1)"));
    assert!(
        max("V(y2)") > 0.99,
        "2.5 ns pulse absorbed: {}",
        max("V(y2)")
    );
}

/// A closed PWM loop with no DC equilibrium (bench power/buck_adev_loop):
/// the switch on drives the OTA to its low clamp, which turns the SCHMITT
/// off, and so on. LTspice still reports an operating point with the
/// switch on and V(out) = 11.875 V; the logic is held at its last state
/// instead of failing, and the run continues with a warning.
#[test]
fn op_of_logic_loop_without_equilibrium() {
    let ds = run("t
Vin vin 0 12
.model SWM SW(Ron=0.02 Roff=1e7 Vt=2.5 Vh=0)
Vref ref 0 1.25
Vramp ramp 0 PULSE(0 1 0 9.99e-06 1e-8 0 1e-05)
A1 fb ref 0 0 0 0 comp 0 OTA G=1e-4 Iout=100e-6 Vhigh=1.2 Vlow=-0.2
Rc comp cz 50e3
Cc cz 0 2e-9
A2 comp ramp 0 0 0 0 pwm 0 SCHMITT Vt=0 Vh=1e-3 Vhigh=5 Vlow=0
S1 vin sw pwm 0 SWM
D1 0 sw DD
.model DD D(Is=1e-12)
L1 sw out 33e-6
C1 out 0 100e-6
RL out 0 2
R1 out fb 3e3
R2 fb 0 1e3
.tran 2e-07 20u
.end
");
    let out = real(&ds, "V(out)", 0);
    assert!(close(out[0], 11.875, 1e-3), "{}", out[0]);
}

/// Mains bridge with Rs = 1 uOhm into 2.2 mF (bench stiff/bridge_tiny_rs_1u):
/// at 0.1 ns steps the node voltages (322 V behind 2C/h = 2e7 S) dither by
/// nanovolts, which the reverse-biased junctions' charge-current test
/// counted as non-convergence on every iteration, so the run stalled at
/// 5.3 ms. LTspice: 6381 points, V(p2,n) averages 311.5105 V over 60-100 ms.
#[test]
fn bridge_with_micro_ohm_rs_completes() {
    let ds = run("t
V1 a b SIN(0 325 50)
Rg b 0 1e9
.model DB D(Is=1e-12 N=1.1 Rs=1e-06 Cjo=100e-12 Tt=5e-6)
D1 a p DB
D2 b p DB
D3 n a DB
D4 n b DB
Rn n 0 1e-3
Rsrc p p2 1e-05
C1 p2 n 2200e-6
RL p2 n 50
.tran 0.0005 0.1
.end
");
    let t = real(&ds, "time", 0);
    assert!(t.len() < 20_000, "{} points", t.len());
    let (p2, n) = (real(&ds, "V(p2)", 0), real(&ds, "V(n)", 0));
    let (mut area, mut span) = (0.0, 0.0);
    for k in 1..t.len() {
        if t[k - 1] >= 0.06 {
            let dt = t[k] - t[k - 1];
            area += 0.5 * dt * (p2[k] - n[k] + p2[k - 1] - n[k - 1]);
            span += dt;
        }
    }
    assert!(close(area / span, 311.5105, 1e-3), "{}", area / span);
}
