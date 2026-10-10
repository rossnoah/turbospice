//! Transient accuracy beyond plain truncation-error step control: comparator
//! transitions located inside a step, ripple peaks landed on, and a
//! comparator fold crossed at tight tolerances.

use tspice_wave::dataset::Dataset;

fn run(netlist: &str) -> Dataset {
    let n = tspice_netlist::parse_str(netlist, "t.cir");
    let elab = tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default())
        .unwrap_or_else(|e| panic!("elaboration failed: {e}"));
    tspice_sim::simulate_plan(&elab.circuits, &Default::default()).expect("simulation")
}

fn real(ds: &Dataset, name: &str) -> Vec<f64> {
    let i = ds
        .var_index(name)
        .unwrap_or_else(|| panic!("no vector {name}; have {:?}", ds.variables));
    ds.runs[0].columns.real(i)
}

/// Times where `y` crosses `level`, by linear interpolation between points.
fn crossings(t: &[f64], y: &[f64], level: f64, rising: bool) -> Vec<f64> {
    let mut out = Vec::new();
    for k in 1..t.len() {
        let (a, b) = (y[k - 1] - level, y[k] - level);
        let hit = if rising {
            a < 0.0 && b >= 0.0
        } else {
            a > 0.0 && b <= 0.0
        };
        if hit {
            out.push(t[k - 1] + (t[k] - t[k - 1]) * a / (a - b));
        }
    }
    out
}

#[test]
fn comparator_transition_is_located() {
    // A tanh comparator on a 1 V/ms ramp switches in about 0.1 us, where the
    // default steps are about 1 us long: unlocated, the points put the edge
    // 99 ns late.
    let ds = run("t
V1 a 0 PWL(0 0 1m 1)
B1 o 0 V=tanh(1e4*(V(a)-0.3))
R1 o 0 1k
.tran 1m
.end
");
    let (t, o) = (real(&ds, "time"), real(&ds, "V(o)"));
    let x = crossings(&t, &o, 0.0, true);
    assert_eq!(x.len(), 1, "{x:?}");
    assert!((x[0] - 0.3e-3).abs() < 40e-9, "edge at {:e}", x[0]);
}

#[test]
fn discontinuous_comparator_transition_is_located() {
    // `if` and `?:` switch in zero time. A 10 kHz, 1 V sine crosses 0.3 V
    // rising at asin(0.3)/(2 pi f) = 4.849 us into each period; unlocated,
    // the 40th edge lands about 0.5 us late.
    let ds = run("t
Va a 0 SIN(0 1 10k)
B1 o 0 V=if(V(a)>0.3,1,0)
B2 q 0 V=V(a)>-0.5 ? 2 : -2
R1 o x 1k
C1 x 0 10n
R2 q y 1k
C2 y 0 10n
.tran 5m
.end
");
    let t = real(&ds, "time");
    let exact = 0.3f64.asin() / (2.0 * std::f64::consts::PI * 1e4);
    let o = crossings(&t, &real(&ds, "V(o)"), 0.5, true);
    assert_eq!(o.len(), 50, "{o:?}");
    for (k, x) in o.iter().enumerate() {
        let want = k as f64 * 1e-4 + exact;
        assert!((x - want).abs() < 5e-9, "edge {k} at {x:e}, want {want:e}");
    }
    // falling edge of B2: sin = -0.5 falling, 7/12 of a period in
    let q = crossings(&t, &real(&ds, "V(q)"), 0.0, false);
    assert_eq!(q.len(), 50, "{q:?}");
    let want = 39e-4 + 7.0 / 12.0 * 1e-4;
    assert!((q[39] - want).abs() < 5e-9, "q edge at {:e}", q[39]);
}

#[test]
fn smooth_behavioral_source_keeps_the_default_steps() {
    // a square law is not a transition: the same grid as the plain source
    let a = run("t
V1 a 0 SINE(0 1 1k)
B1 o 0 V=V(a)*V(a)
R1 o 0 1k
C1 o 0 1u
.tran 5m
.end
");
    let b = run("t
V1 a 0 SINE(0 1 1k)
B1 o 0 V=V(a)*V(a) tripdv=1
R1 o 0 1k
C1 o 0 1u
.tran 5m
.end
");
    assert_eq!(real(&a, "time"), real(&b, "time"));
}

#[test]
fn ripple_peaks_are_captured() {
    // A triangle current into a large capacitor: a 12.5 mV parabolic ripple
    // on 1 V. The truncation-error control alone steps across the peaks
    // (11.96 mV from the points); the extremum landing ends steps on them.
    let ds = run("t
I1 0 out PULSE(0.5 1.5 0 5u 5u 0 10u)
C1 out 0 100u
R1 out 0 1
.tran 0 2m
.end
");
    let (t, v) = (real(&ds, "time"), real(&ds, "V(out)"));
    let w: Vec<f64> = t
        .iter()
        .zip(&v)
        .filter(|(t, _)| **t >= 1.9e-3)
        .map(|(_, v)| *v)
        .collect();
    let pp =
        w.iter().cloned().fold(f64::MIN, f64::max) - w.iter().cloned().fold(f64::MAX, f64::min);
    // converged (10 ns steps): 12.4987 mV
    assert!((pp - 12.4987e-3).abs() < 0.01 * 12.4987e-3, "pp {pp:e}");
}

#[test]
fn relaxation_oscillator_crosses_the_comparator_fold() {
    // At reference tolerances the steps shrank onto the fold of the
    // comparator (its state ceases to exist there) until the run aborted;
    // the step is now retried with gmin stepping, which lands on the other
    // state. The half period is RC ln 3.
    let ds = run("t
R1 out n 10k
C1 n 0 1n
R2 out p 10k
R3 p 0 10k
Ik 0 p PULSE(0 1e-5 0 1e-8 1e-8 1e-7 1)
B1 out 0 V=5*tanh(1e5*(V(p)-V(n)))
.tran 0 200u
.options reltol=2.5e-7 vntol=2.5e-10 chgtol=1e-16 trtol=1
.end
");
    let (t, o) = (real(&ds, "time"), real(&ds, "V(out)"));
    assert!(*t.last().unwrap() >= 200e-6 * (1.0 - 1e-9));
    let up = crossings(&t, &o, 0.0, true);
    let down = crossings(&t, &o, 0.0, false);
    assert!(up.len() >= 5 && down.len() >= 5, "{up:?} {down:?}");
    let half = 1e-5 * 3f64.ln();
    for w in up.windows(2) {
        let period = w[1] - w[0];
        assert!(
            (period - 2.0 * half).abs() < 0.01 * half,
            "period {period:e}"
        );
    }
}
