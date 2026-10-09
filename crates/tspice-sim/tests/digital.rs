//! Mixed-signal simulation (`.digital` blocks, docs/spec/digital.md):
//! exact edge timing across the analog/digital boundary, and small
//! mixed-signal systems (ring counter into an RC, ADC/DAC loop, digital
//! PWM driving a buck converter).

use tspice_wave::dataset::{Dataset, DigitalTrace, Logic, LogicWord};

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

#[test]
fn ring_counter_drives_an_rc() {
    // a 4-bit ring counter (a shift register fed back on itself) clocked at
    // 1 MHz; its bit 0 drives an RC low-pass (tau = 100 ns) through a D->A
    // bridge
    let ds = run("* ring counter into an RC\n\
         R1 drv rc 1k\n\
         C1 rc 0 100p\n\
         .digital\n\
         uc clock clk period=1u delay=0.5u\n\
         ur shift q[3:0] clk q[3] ic=1 tpd=10n\n\
         ud d2a drv q[0] rout=1m trise=1n tfall=1n\n\
         .enddigital\n\
         .tran 9u\n");
    // the bus walks 1, 2, 4, 8, 1, ... on the clock edges (+10 ns)
    let q = trace(&ds, "D(q)");
    assert_eq!(q.width, 4);
    let vals: Vec<u64> = q.changes.iter().map(|c| c.1.value(4).unwrap()).collect();
    assert_eq!(vals, vec![1, 2, 4, 8, 1, 2, 4, 8, 1, 2]);
    for (k, c) in q.changes.iter().enumerate().skip(1) {
        let edge = 0.5e-6 + (k - 1) as f64 * 1e-6 + 10e-9;
        assert!((c.0 - edge).abs() < 1e-15, "change {k} at {:e}", c.0);
    }
    // bit 0 is high again from 3.51 us and 7.51 us
    let q0 = trace(&ds, "D(q[0])");
    let rise = q0.edges(Logic::One);
    assert_eq!(rise.len(), 2);
    assert!((rise[0] - 3.51e-6).abs() < 1e-15 && (rise[1] - 7.51e-6).abs() < 1e-15);
    // the RC follows: the operating point has q[0] = 1 (C charged), then
    // exponential decay and charge with tau = 100 ns (a 1 ns ramp delays
    // the exponential by 0.5 ns)
    let t = real(&ds, "time");
    let v = real(&ds, "V(rc)");
    assert!((v[0] - 1.0).abs() < 1e-6, "op {}", v[0]);
    let tau: f64 = 1e-7 * (1.0 + 1e-6);
    let expect_fall = (-(0.3e-6 - 0.5e-9) / tau).exp();
    let got = at(&t, &v, 0.51e-6 + 0.3e-6);
    assert!((got - expect_fall).abs() < 2e-3, "{got} vs {expect_fall}");
    let expect_rise = 1.0 - (-(0.2e-6 - 0.5e-9) / tau).exp() * (1.0 - at(&t, &v, 3.51e-6));
    let got = at(&t, &v, 3.51e-6 + 0.2e-6);
    assert!((got - expect_rise).abs() < 2e-3, "{got} vs {expect_rise}");
    // the analog-equivalent bus vector holds the count
    let dq = real(&ds, "D(q)");
    assert_eq!(at(&t, &dq, 2.0e-6), 4.0);
}

#[test]
fn tracking_adc_loop_follows_the_input() {
    // a tracking ADC: an up/down counter steered by a comparator on
    // V(in) - V(dac) and a DAC closing the loop. The input moves at most
    // 1.9 mV/us; the DAC steps 3.9 mV per 1 us clock
    let ds = run("* tracking ADC\n\
         V1 in 0 SIN(0.5 0.3 1k)\n\
         E1 e 0 in dac 1\n\
         R1 dac 0 1meg\n\
         .digital\n\
         .model lvl logic vol=0 voh=1 vth=0\n\
         uc clock clk period=1u\n\
         uone const one value=1\n\
         ucmp a2d up e model=lvl\n\
         ucnt counter q[7:0] clk zero one up ic=128 tpd=5n\n\
         uzero const zero value=0\n\
         udac dac dac q[7:0] vlsb={1/256} voffset=0 rout=1m trise=2n\n\
         .enddigital\n\
         .tran 1m\n");
    let t = real(&ds, "time");
    let vin = real(&ds, "V(in)");
    let vdac = real(&ds, "V(dac)");
    let lsb = 1.0 / 256.0;
    let mut worst = 0.0f64;
    for k in 0..t.len() {
        if t[k] > 50e-6 {
            worst = worst.max((vdac[k] - vin[k]).abs());
        }
    }
    assert!(worst < 2.5 * lsb, "tracking error {worst} V");
    // the code is a change list too: one change per clock at most
    let q = trace(&ds, "D(q)");
    assert!(
        q.changes.len() > 500 && q.changes.len() <= 1001,
        "{}",
        q.changes.len()
    );
}

#[test]
fn clocked_adc_samples_at_the_clock_edge() {
    // an 8-bit ADC sampling a sine on the rising edges of a 50 kHz clock,
    // and a DAC rebuilding it
    let ds = run("* sampled ADC -> DAC\n\
         V1 in 0 SIN(1 0.9 3.3k)\n\
         R1 in 0 1k\n\
         R2 out 0 1k\n\
         .digital\n\
         uc clock clk period=20u delay=7u\n\
         ua adc q[7:0] in clk vlsb=10m\n\
         ud dac out q[7:0] vlsb=10m rout=1m trise=0 tfall=0\n\
         .enddigital\n\
         .tran 200u\n");
    let q = trace(&ds, "D(q)");
    let vin = |t: f64| 1.0 + 0.9 * (2.0 * std::f64::consts::PI * 3.3e3 * t).sin();
    for k in 0..10 {
        let te = 7e-6 + k as f64 * 20e-6;
        let code = q.value_at(te).unwrap().value(8).unwrap();
        let want = (vin(te) / 10e-3).round() as u64;
        assert_eq!(code, want, "sample {k} at {te:e}");
    }
    // the DAC output between samples
    let t = real(&ds, "time");
    let out = real(&ds, "V(out)");
    let te = 7e-6 + 3.0 * 20e-6;
    let code = q.value_at(te).unwrap().value(8).unwrap() as f64;
    let want = code * 10e-3 * (1e3 / (1e3 + 1e-3));
    assert!((at(&t, &out, te + 10e-6) - want).abs() < 1e-6);
}

#[test]
fn digital_pwm_drives_a_buck() {
    // 6-bit counter PWM at 100 kHz (6.4 MHz clock), duty 32/64, with
    // 20 ns dead time made from gates, driving a synchronous buck from 12 V
    let ds = run("* digital PWM buck\n\
         Vin vin 0 12\n\
         S1 vin sw gh 0 swm\n\
         S2 sw 0 gl 0 swm\n\
         D2 0 sw dbody\n\
         L1 sw out 22u\n\
         C1 out 0 22u\n\
         Rload out 0 5\n\
         .model swm SW(Ron=10m Roff=1meg Vt=0.5 Vh=0)\n\
         .model dbody D(Is=1e-12 Rs=10m)\n\
         .digital\n\
         uc clock clk period={1/6.4meg}\n\
         ucnt counter n[5:0] clk tpd=2n\n\
         uduty const d[5:0] value=32\n\
         ucmp cmp pwm n[5:0] d[5:0] op=lt\n\
         udly buf pwmd pwm tpd=20n\n\
         uh and hs pwm pwmd\n\
         ul nor ls pwm pwmd\n\
         udh d2a gh hs trise=1n\n\
         udl d2a gl ls trise=1n\n\
         .enddigital\n\
         .tran 1m\n");
    let p = 1.0 / 6.4e6;
    let pwm = trace(&ds, "D(pwm)");
    // edges: falls when the count reaches 32, rises when it wraps to 0
    let fall = pwm.edges(Logic::Zero);
    let rise = pwm.edges(Logic::One);
    assert!(
        fall.len() >= 99 && rise.len() >= 99,
        "{} {}",
        fall.len(),
        rise.len()
    );
    for (k, &tf) in fall.iter().take(5).enumerate() {
        let want = (32.0 + 64.0 * k as f64) * p + 2e-9;
        assert!((tf - want).abs() < 1e-14, "fall {k}: {tf:e} vs {want:e}");
    }
    let hs = trace(&ds, "D(hs)");
    let hr = hs.edges(Logic::One);
    assert!(
        (hr[0] - (64.0 * p + 2e-9 + 20e-9)).abs() < 1e-14,
        "{:e}",
        hr[0]
    );
    // the analog gate drive starts exactly at the digital edge
    let t = real(&ds, "time");
    assert!(
        t.iter().any(|&x| (x - hr[0]).abs() < 1e-18),
        "no time point at the gate edge"
    );
    // output: about duty * Vin, settled after 0.8 ms
    let vout = real(&ds, "V(out)");
    let mut sum = 0.0;
    for k in 1..t.len() {
        if t[k] > 0.8e-3 {
            sum += 0.5 * (vout[k] + vout[k - 1]) * (t[k] - t[k - 1]);
        }
    }
    let avg = sum / (t[t.len() - 1] - 0.8e-3);
    // high side on (32 periods - 20 ns) of 64
    let duty = (32.0 * p - 20e-9) / (64.0 * p);
    assert!((avg - duty * 12.0).abs() < 0.03 * 12.0 * duty, "Vout {avg}");
}

#[test]
fn schmitt_relaxation_oscillator_period() {
    // a Schmitt-trigger inverter (thresholds 0.3/0.7 of a 1 V swing) with RC
    // feedback: period 2 RC ln(7/3). The loop has no delay, so each output
    // edge lags its input crossing by the crossing tolerance at most.
    let ds = run("* relaxation oscillator\n\
         R1 drv cap 1k\n\
         C1 cap 0 1n\n\
         .digital\n\
         u1 a2d a cap vil=0.3 vih=0.7 ttol=1n\n\
         u2 inv y a\n\
         u3 d2a drv y rout=1m trise=0 tfall=0\n\
         .enddigital\n\
         .tran 10u\n");
    let a = trace(&ds, "D(a)");
    let rise = a.edges(Logic::One);
    assert!(rise.len() >= 5, "{:?}", a.changes);
    let rc: f64 = 1e-6 * (1.0 + 1e-6);
    let want = 2.0 * rc * (7.0f64 / 3.0).ln();
    for w in rise.windows(2).skip(1) {
        let per = w[1] - w[0];
        assert!((per - want).abs() < 0.5e-9, "period {per:e} vs {want:e}");
    }
    // no fixed point at the operating point: reported, not fatal
    assert!(
        ds.meta
            .iter()
            .any(|(k, v)| k == "Warning" && v.contains("does not settle")),
        "{:?}",
        ds.meta
    );
}

#[test]
fn dc_sweep_keeps_the_hysteresis_state() {
    let ds = run("* dc hysteresis\n\
         V1 in 0 0\n\
         R1 out 0 1k\n\
         .digital\n\
         u1 a2d a in vil=0.3 vih=0.7\n\
         u2 d2a out a rout=1m\n\
         .enddigital\n\
         .dc V1 list 0 0.5 0.8 0.5 0.2 0.5\n");
    let a = real(&ds, "D(a)");
    assert_eq!(a, vec![0.0, 0.0, 1.0, 1.0, 0.0, 0.0]);
    let out = real(&ds, "V(out)");
    assert!(
        (out[2] - 1.0).abs() < 1e-5 && out[4].abs() < 1e-9,
        "{out:?}"
    );
}

#[test]
fn tristate_bus_and_x_propagation() {
    // two tri-state buffers share `bus`: enabled one at a time it carries
    // their data; both enabled with different data it is X (midpoint);
    // neither enabled it is Z and the D->A output lets the 1k load pull the
    // node to 0.3 V
    let ds = run("* tri-state\n\
         Vp p 0 0.3\n\
         Rp p out 1k\n\
         .digital\n\
         u0 const one value=1\n\
         u1 const zero value=0\n\
         ue1 clock en1 period=4u duty=0.5 delay=1u\n\
         ue2 clock en2 period=4u duty=0.5 delay=2u\n\
         ub1 tbuf bus one en1\n\
         ub2 tbuf bus zero en2\n\
         ud d2a out bus rout=1m rz=1g trise=0 tfall=0\n\
         .enddigital\n\
         .tran 4.5u\n");
    let bus = trace(&ds, "D(bus)");
    let at_t = |t: f64| bus.value_at(t).unwrap().bit(0);
    assert_eq!(at_t(0.5e-6), Logic::Z);
    assert_eq!(at_t(1.5e-6), Logic::One);
    assert_eq!(at_t(2.5e-6), Logic::X);
    assert_eq!(at_t(3.5e-6), Logic::Zero);
    assert_eq!(at_t(4.2e-6), Logic::Z);
    let t = real(&ds, "time");
    let out = real(&ds, "V(out)");
    assert!((at(&t, &out, 0.5e-6) - 0.3).abs() < 1e-5);
    assert!((at(&t, &out, 1.5e-6) - 1.0).abs() < 1e-5);
    assert!((at(&t, &out, 2.5e-6) - 0.5).abs() < 1e-5);
    assert!(at(&t, &out, 3.5e-6).abs() < 1e-5);
}

#[test]
fn rom_waveform_generator_and_ram() {
    // a counter addresses a ROM holding a staircase; a DAC plays it. A RAM
    // written once with the ROM's word 2 reads it back.
    let ds = run("* ROM player\n\
         R1 out 0 1k\n\
         .digital\n\
         uc clock clk period=1u delay=1u\n\
         ua counter a[1:0] clk tpd=1n\n\
         ur rom w[3:0] a[1:0] data=3,7,0x0f,0b0001\n\
         ud dac out w[3:0] vlsb=0.1 rout=1m trise=0 tfall=0\n\
         uwe const we value=1\n\
         um ram m[3:0] a[1:0] w[3:0] we clk\n\
         .enddigital\n\
         .tran 6u\n");
    let w = trace(&ds, "D(w)");
    let vals: Vec<u64> = w.changes.iter().map(|c| c.1.value(4).unwrap()).collect();
    assert_eq!(vals, vec![3, 7, 15, 1, 3, 7]);
    let t = real(&ds, "time");
    let out = real(&ds, "V(out)");
    assert!((at(&t, &out, 2.5e-6) - 1.5 * (1e3 / (1e3 + 1e-3))).abs() < 1e-9);
    // the RAM writes w at the clock edge, before the counter (1 ns later)
    // moves on: word a gets what the ROM has at a, read back on the next
    // pass of the address
    let m = trace(&ds, "D(m)");
    let word_at = |t: f64| m.value_at(t).unwrap().value(4);
    assert_eq!(word_at(1.5e-6), Some(0));
    assert_eq!(word_at(4.5e-6), Some(3));
    assert_eq!(word_at(5.5e-6), Some(7));
}

#[test]
fn digital_block_in_a_subcircuit() {
    // each instance of a subcircuit gets its own logic; the clock comes in
    // through a port as a digital net
    let ds = run("* subcircuit\n\
         X1 clk o1 tog\n\
         X2 clk o2 tog\n\
         R1 o1 0 1k\n\
         R2 o2 0 1k\n\
         .subckt tog c y\n\
         .digital\n\
         u1 tff q qb one c ic=0\n\
         u2 const one value=1\n\
         u3 d2a y q rout=1m\n\
         .enddigital\n\
         .ends\n\
         .digital\n\
         uc clock clk period=1u delay=0.5u\n\
         .enddigital\n\
         .tran 3u\n");
    let q1 = trace(&ds, "D(x1:q)");
    let q2 = trace(&ds, "D(x2:q)");
    assert_eq!(q1.edges(Logic::One).len(), 2);
    assert_eq!(q1.changes, q2.changes);
    let t = real(&ds, "time");
    let o1 = real(&ds, "V(o1)");
    assert!((at(&t, &o1, 1.0e-6) - 1.0).abs() < 1e-5);
    assert!(at(&t, &o1, 2.0e-6).abs() < 1e-5);
}

#[test]
fn inertial_delay_and_unknown_state() {
    // 3 ns pulses through a 5 ns buffer are swallowed; through a 2 ns one
    // they pass, shifted. A flip-flop starting at X stays X until reset.
    let ds = run("* inertial delays, X\n\
         .digital\n\
         uc clock p period=10n duty=0.3 delay=5n\n\
         u1 buf slow p tpd=5n\n\
         u2 buf fast p tpd=2n\n\
         ur clock r period=100n duty=0.1 delay=50n\n\
         uf dff q qb qb clk r ic=x\n\
         uk clock clk period=20n delay=10n\n\
         .enddigital\n\
         .tran 100n\n");
    let slow = trace(&ds, "D(slow)");
    assert!(slow.edges(Logic::One).is_empty(), "{:?}", slow.changes);
    let fast = trace(&ds, "D(fast)");
    let r = fast.edges(Logic::One);
    assert_eq!(r.len(), 10);
    assert!((r[0] - 7e-9).abs() < 1e-18 && (r[1] - 17e-9).abs() < 1e-18);
    let f = fast.edges(Logic::Zero);
    assert!((f[0] - 10e-9).abs() < 1e-18, "{f:?}");
    // q (d = qb): X until the reset from 50 ns, then it toggles on the
    // clock edges at 70 and 90 ns
    let q = trace(&ds, "D(q)");
    assert_eq!(q.value_at(40e-9).unwrap().bit(0), Logic::X);
    assert_eq!(q.value_at(55e-9).unwrap().bit(0), Logic::Zero);
    assert_eq!(q.value_at(75e-9).unwrap().bit(0), Logic::One);
    assert_eq!(q.value_at(95e-9).unwrap().bit(0), Logic::Zero);
}

#[cfg(not(feature = "blocks"))]
#[test]
fn user_blocks_need_the_feature() {
    let n = tspice_netlist::parse_str(
        "* block\nR1 o 0 1k\n.digital\nu1 block y d[7:0] type=pwm period=1u\n.enddigital\n.tran 1u\n",
        "t.cir",
    );
    let elab = tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default()).unwrap();
    let e = tspice_sim::simulate_plan(&elab.circuits, &Default::default()).unwrap_err();
    assert!(e.to_string().contains("`blocks` feature"), "{e}");
}

#[cfg(feature = "blocks")]
#[test]
fn pwm_block_edges_are_exact() {
    // the built-in example block: duty 64/256 of a 10 us period
    let ds = run("* PWM block\n\
         R1 drv rc 1k\n\
         C1 rc 0 1n\n\
         .digital\n\
         ud const d[7:0] value=64\n\
         up block pwm d[7:0] type=pwm period=10u bits=8\n\
         uo d2a drv pwm rout=1m\n\
         .enddigital\n\
         .tran 50u\n");
    let pwm = trace(&ds, "D(pwm)");
    let rise = pwm.edges(Logic::One);
    let fall = pwm.edges(Logic::Zero);
    assert_eq!(rise.len(), 5, "{:?}", pwm.changes);
    for (k, &t) in rise.iter().enumerate() {
        assert!((t - (k + 1) as f64 * 10e-6).abs() < 1e-15, "{t:e}");
    }
    for (k, &t) in fall.iter().enumerate() {
        assert!((t - (k as f64 * 10e-6 + 2.5e-6)).abs() < 1e-15, "{t:e}");
    }
    let t = real(&ds, "time");
    assert!(t.iter().any(|&x| (x - 22.5e-6).abs() < 1e-18));
}

#[test]
fn a2d_without_hysteresis_on_the_threshold_is_stable() {
    // vil == vih == 0.5 and the node sits exactly at 0.5 V: the receiver
    // reads 1 and stays there (no endless 0/1 toggling)
    let ds = run("* node on the threshold\n\
         V1 in 0 1\n\
         R1 in n 1k\n\
         R2 n 0 1k\n\
         .digital\n\
         u1 a2d a n vth=0.5\n\
         .enddigital\n\
         .tran 10u\n");
    let a = trace(&ds, "D(a)");
    assert!(
        a.changes.len() <= 1,
        "{:?}",
        &a.changes[..a.changes.len().min(8)]
    );
    assert_eq!(a.value_at(5e-6), Some(LogicWord::from_bits([Logic::One])));
    // an X driven onto the node puts it at the default threshold
    let ds = run("* X midpoint on the threshold\n\
         .digital\n\
         uf dff q qb d clk ic=x\n\
         ud const d value=x\n\
         uc const clk value=0\n\
         ux d2a n q\n\
         ur a2d a n\n\
         .enddigital\n\
         .tran 1u\n");
    assert!(trace(&ds, "D(a)").changes.len() <= 2);
}

#[test]
fn dc_sweep_through_the_threshold_without_hysteresis() {
    let ds = run("* dc on the threshold\n\
         V1 in 0 0\n\
         R1 out 0 1k\n\
         .digital\n\
         u1 a2d a in\n\
         u2 d2a out a rout=1m\n\
         .enddigital\n\
         .dc V1 list 0 0.5 1 0.5 0\n");
    let a = real(&ds, "D(a)");
    assert_eq!(a, vec![0.0, 1.0, 1.0, 1.0, 0.0]);
}

#[test]
fn idle_clock_does_not_slow_the_lookahead() {
    // a clock that reaches no D->A bridge must not make every lookahead
    // run to its event budget
    let net = |clock: &str| {
        format!(
            "* comparator\n\
             V1 in 0 SIN(0.5 0.4 10k)\n\
             R1 out 0 1k\n\
             .digital\n\
             u1 a2d a in\n\
             u2 d2a out a\n\
             {clock}\n\
             .enddigital\n\
             .tran 2m\n"
        )
    };
    let t0 = std::time::Instant::now();
    let plain = run(&net(""));
    let d_plain = t0.elapsed();
    let t0 = std::time::Instant::now();
    let clocked = run(&net("uc clock clk period=1u"));
    let d_clocked = t0.elapsed();
    assert_eq!(
        trace(&plain, "D(a)").changes.len(),
        trace(&clocked, "D(a)").changes.len()
    );
    assert!(
        d_clocked < d_plain * 5 + std::time::Duration::from_millis(30),
        "{d_plain:?} without the clock, {d_clocked:?} with it"
    );
}

#[test]
fn bad_counter_params_fail() {
    for bad in ["modulus=2.7", "modulus=10 ic=20", "ic=1.5"] {
        let n = tspice_netlist::parse_str(
            &format!(
                "* cnt\n.digital\nuc clock clk period=1u\nun counter q[3:0] clk {bad}\n.enddigital\n.tran 1u\n"
            ),
            "t.cir",
        );
        let elab = tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default()).unwrap();
        assert!(
            tspice_sim::simulate_plan(&elab.circuits, &Default::default()).is_err(),
            "{bad} accepted"
        );
    }
}

#[test]
fn blocked_clock_does_not_slow_the_lookahead() {
    // a fast clock that does reach a D->A bridge, but through an AND whose
    // other input is a steady 0: every lookahead used to run to its event
    // budget (docs/spec/digital.md 4.4)
    let net = |gate: &str| {
        format!(
            "* comparator\n\
             V1 in 0 SIN(0.5 0.4 10k)\n\
             R1 out 0 1k\n\
             R2 blk 0 1k\n\
             .digital\n\
             u1 a2d a in\n\
             u2 d2a out a\n\
             {gate}\n\
             .enddigital\n\
             .tran 2m\n"
        )
    };
    // the same clock and gate, with no path to the analog side: the kernel
    // still runs every clock event, but no lookahead does
    let t0 = std::time::Instant::now();
    let plain = run(&net(
        "uc clock clk period=10n\nuz const en value=0\nug and g clk en\nub d2a blk a",
    ));
    let d_plain = t0.elapsed();
    let t0 = std::time::Instant::now();
    let blocked = run(&net(
        "uc clock clk period=10n\nuz const en value=0\nug and g clk en\nub d2a blk g",
    ));
    let d_blocked = t0.elapsed();
    assert_eq!(
        trace(&plain, "D(a)").changes.len(),
        trace(&blocked, "D(a)").changes.len()
    );
    assert_eq!(trace(&blocked, "D(g)").changes.len(), 1);
    // was 3x slower (each lookahead after an input crossing ran 50,000
    // clock events)
    assert!(
        d_blocked < d_plain * 2 + std::time::Duration::from_millis(20),
        "{d_plain:?} without the gated clock, {d_blocked:?} with it"
    );
}

#[test]
fn gated_clock_edges_stay_exact_once_enabled() {
    // the enable comes from an analog ramp crossing 0.5 V at 5 us; the
    // gated clock reaches the analog side at its exact edges after that,
    // although the lookahead skipped the clock while the gate was closed
    let ds = run("* gated clock\n\
         V1 in 0 PWL(0 0 10u 1)\n\
         R1 out 0 1k\n\
         .digital\n\
         u1 a2d en in\n\
         uc clock clk period=1u delay=0.25u\n\
         ug and g clk en\n\
         ud d2a out g trise=1n\n\
         .enddigital\n\
         .tran 8u\n");
    let g = trace(&ds, "D(g)");
    let rise = g.edges(Logic::One);
    assert_eq!(rise.len(), 3, "{:?}", g.changes);
    for (k, &t) in rise.iter().enumerate() {
        let want = 5.25e-6 + k as f64 * 1e-6;
        assert!((t - want).abs() < 1e-15, "edge {k} at {t:e}");
    }
    // the analog solver lands on each edge: a time point there, with the
    // output still low
    let time = real(&ds, "time");
    let out = real(&ds, "V(out)");
    for &t in &rise {
        let k = time
            .iter()
            .position(|&x| (x - t).abs() < 1e-15)
            .unwrap_or_else(|| panic!("no time point at {t:e}"));
        assert!(out[k].abs() < 1e-6, "{}", out[k]);
    }
}

fn warnings(ds: &Dataset) -> Vec<&str> {
    ds.meta
        .iter()
        .filter(|(k, _)| k == "Warning")
        .map(|(_, v)| v.as_str())
        .collect()
}

#[test]
fn analog_element_on_a_digital_net_warns() {
    // R1 sits on the analog node `clk`, which is not the digital net `clk`
    let ds = run("* t\n\
         R1 clk 0 1k\n\
         R2 out 0 1k\n\
         .digital\n\
         uc clock clk period=1u\n\
         ud d2a out clk\n\
         .enddigital\n\
         .tran 3u\n");
    let w = warnings(&ds);
    assert!(
        w.iter()
            .any(|w| w.contains("R1 on node clk") && w.contains("D(clk)")),
        "{w:?}"
    );
    // the bridge's analog node `out` is fine
    assert!(!w.iter().any(|w| w.contains("node out,")), "{w:?}");
    assert!(
        ds.meta.iter().any(|(k, v)| k == "MixedNets" && v == "clk"),
        "{:?}",
        ds.meta
    );
}

#[test]
fn no_mixed_net_warning_for_bridges_and_separate_names() {
    let ds = run("* t\n\
         R1 out 0 1k\n\
         .digital\n\
         uc clock clk period=1u\n\
         ud d2a out clk\n\
         .enddigital\n\
         .tran 3u\n");
    assert!(!ds.meta.iter().any(|(k, _)| k == "MixedNets"));
    assert!(warnings(&ds).iter().all(|w| !w.contains("digital net")));
}

#[test]
fn undriven_logic_inputs_warn() {
    let ds = run("* t\n\
         R1 out 0 1k\n\
         .digital\n\
         uc clock clk period=1u\n\
         ug and y a b\n\
         ud d2a out y\n\
         .enddigital\n\
         .tran 3u\n");
    let w = warnings(&ds);
    assert!(
        w.iter()
            .any(|w| w.contains("Digital net(s) a, b have no driver")),
        "{w:?}"
    );
}
