//! Mixed-signal simulation (`.digital` blocks, docs/spec/digital.md):
//! exact edge timing across the analog/digital boundary, and small
//! mixed-signal systems (ring counter into an RC, ADC/DAC loop, digital
//! PWM driving a buck converter).

use tspice_wave::dataset::{Dataset, DigitalTrace, Logic};

fn run(netlist: &str) -> Dataset {
    let n = tspice_netlist::parse_str(netlist, "t.cir");
    let elab = tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default())
        .unwrap_or_else(|e| panic!("elaboration failed: {e}"));
    assert!(
        elab.diagnostics
            .iter()
            .all(|d| d.severity != tspice_netlist::diag::Severity::Error),
        "{:?}",
        elab.diagnostics
    );
    tspice_sim::simulate_plan(&elab.circuits, &Default::default()).expect("simulation")
}

fn real(ds: &Dataset, name: &str) -> Vec<f64> {
    let i = ds
        .var_index(name)
        .unwrap_or_else(|| panic!("no vector {name}; have {:?}", ds.variables));
    ds.runs[0].columns.real(i)
}

fn trace<'a>(ds: &'a Dataset, name: &str) -> &'a DigitalTrace {
    ds.runs[0]
        .digital
        .iter()
        .find(|t| t.name.eq_ignore_ascii_case(name))
        .unwrap_or_else(|| {
            panic!(
                "no digital trace {name}; have {:?}",
                ds.runs[0]
                    .digital
                    .iter()
                    .map(|t| &t.name)
                    .collect::<Vec<_>>()
            )
        })
}

/// Analog value at `t` by linear interpolation.
fn at(t: &[f64], y: &[f64], x: f64) -> f64 {
    let k = t.partition_point(|&v| v < x);
    if k == 0 {
        return y[0];
    }
    if k >= t.len() {
        return *y.last().unwrap();
    }
    let f = (x - t[k - 1]) / (t[k] - t[k - 1]);
    y[k - 1] + f * (y[k] - y[k - 1])
}

#[test]
fn edge_lands_at_the_exact_crossing_time() {
    // a 0.1 V/us ramp crosses the 0.5 V threshold at exactly 5 us; the
    // buffer's output edge reaches the analog side 100 ns later
    let ds = run("* timing\n\
         V1 in 0 PWL(0 0 10u 1)\n\
         R1 out 0 1k\n\
         .digital\n\
         u1 a2d a in\n\
         u2 buf y a tpd=100n\n\
         u3 d2a out y trise=1n\n\
         .enddigital\n\
         .tran 10u\n");
    let a = trace(&ds, "D(a)");
    let rise = a.edges(Logic::One);
    assert_eq!(rise.len(), 1, "{:?}", a.changes);
    assert!((rise[0] - 5e-6).abs() < 1e-15, "crossing at {:e}", rise[0]);
    let y = trace(&ds, "D(y)");
    let ry = y.edges(Logic::One);
    assert_eq!(ry.len(), 1);
    assert!((ry[0] - 5.1e-6).abs() < 1e-15, "edge at {:e}", ry[0]);
    // the analog side lands on the edge and on the end of its ramp
    let t = real(&ds, "time");
    let out = real(&ds, "V(out)");
    let k = t
        .iter()
        .position(|&x| (x - 5.1e-6).abs() < 1e-18)
        .expect("a time point at the edge");
    assert!(out[k].abs() < 1e-9, "V(out) at the edge {}", out[k]);
    let k2 = t
        .iter()
        .position(|&x| (x - 5.101e-6).abs() < 1e-18)
        .expect("a time point at the end of the ramp");
    assert!((out[k2] - 1.0 / 1.001).abs() < 1e-6, "{}", out[k2]);
    // the analog-equivalent vector of the digital net
    let dy = real(&ds, "D(y)");
    assert_eq!(dy[0], 0.0);
    assert_eq!(*dy.last().unwrap(), 1.0);
}

#[test]
fn sine_crossings_are_located_to_the_interpolation_error() {
    // 100 kHz sine of 1 V: crossings of 0.5 V at (1/12 + k)/f (rising) and
    // (5/12 + k)/f (falling)
    let ds = run("* sine\n\
         V1 in 0 SIN(0 1 100k)\n\
         R1 in 0 1k\n\
         .digital\n\
         u1 a2d a in vil=0.5 vih=0.5 ttol=1n\n\
         .enddigital\n\
         .tran 30u\n");
    let a = trace(&ds, "D(a)");
    let f = 1e5;
    let rise = a.edges(Logic::One);
    let fall = a.edges(Logic::Zero);
    assert_eq!(rise.len(), 3, "{:?}", a.changes);
    assert_eq!(fall.len(), 3);
    for (k, t) in rise.iter().enumerate() {
        let exact = (1.0 / 12.0 + k as f64) / f;
        assert!((t - exact).abs() < 2e-12, "rise {k}: {t:e} vs {exact:e}");
    }
    for (k, t) in fall.iter().enumerate() {
        let exact = (5.0 / 12.0 + k as f64) / f;
        assert!((t - exact).abs() < 2e-12, "fall {k}: {t:e} vs {exact:e}");
    }
}
