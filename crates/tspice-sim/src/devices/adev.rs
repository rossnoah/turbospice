//! LTspice special-function devices (`A` elements, 8 pins), implemented
//! from the help text (re/docs/spec/elements.md §1) and black-box oracle
//! runs (re/docs/spec/answers.md, "A-devices"):
//!
//! * Pin 8 is the common terminal; output currents return through it and
//!   input voltages are measured against it. An input pin tied to pin 8 is
//!   absent.
//! * Gates `BUF`, `AND`, `OR`, `XOR` (inputs pins 1..5), `SCHMITT` (input
//!   pin 1, trips at Vt±Vh), `DFLOP` (D=1, CLK=3, PRE=4, CLR=5): pin 7 is
//!   the true output (Q), pin 6 the complement. Outputs are Vhigh/Vlow
//!   behind Rhigh/Rlow (default Rout = 1 Ohm); Td delays, Trise/Tfall slew,
//!   Tau/Cout load the output.
//! * `SAMPLEHOLD`: input V(1,2); a rising edge on pin 3 samples, pin 4 high
//!   tracks; output on pin 7.
//! * `VARISTOR`: the pin 7–8 voltage is clamped at ±V(1,2) through Rclamp.
//! * `MODULATOR`: frequency space + (mark−space)·V(1); pin 7 = sin, pin 6 =
//!   cos of the phase, amplitude V(2) (1 when unused).
//! * `OTA`: I(7→8) = Iout·tanh(G·m·(V(1,2)−ref)/Iout) (or linear), with
//!   m = V(3,4) when pin 3 or 4 is used, clamps at Vhigh/Vlow (relative to
//!   pin 8) through Rclamp, optional Rout/Cout; `asym` uses Isink for the
//!   sinking side.

use num_complex::Complex64;
use tspice_netlist::circuit::Element;
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, has_flag, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, OutVar, States, TruncCtx, UnknownAlloc, dev_display,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Buf,
    And,
    Or,
    Xor,
    Schmitt,
    Dflop,
    SampleHold,
    Varistor,
    Modulator,
    Ota,
}

impl Kind {
    fn digital(self) -> bool {
        matches!(
            self,
            Kind::Buf | Kind::And | Kind::Or | Kind::Xor | Kind::Schmitt | Kind::Dflop
        )
    }
}

// state slots
const S_L: usize = 0; // logic decision (digital) / held value (S/H) / phase (mod)
const S_A: usize = 1; // clk(3) value (DFLOP, S/H) / fm value (mod)
const S_Q6: usize = 3; // Cout charge pin 6 (+1 current)
const S_Q7: usize = 5; // Cout charge pin 7 (+1 current)
const NST: usize = 7;

#[derive(Debug, Clone)]
struct ADev {
    name: String,
    kind: Kind,
    n: [usize; 8],
    /// Input pins (1-based) that are used (not tied to pin 8).
    used: [bool; 8],
    vhigh: f64,
    vlow: f64,
    vref: f64,
    rhigh: f64,
    rlow: f64,
    td: f64,
    trise: f64,
    tfall: f64,
    cout: f64,
    vt: f64,
    vh: f64,
    // OTA / varistor
    g: f64,
    iout: f64,
    isink: f64,
    rclamp: f64,
    oref: f64,
    rout: f64,
    linear: bool,
    asym: bool,
    // modulator
    mark: f64,
    space: f64,
    st: usize,
    /// conductance handles pin6-com, pin7-com
    h6: [usize; 4],
    h7: [usize; 4],
    /// handles (row pin p, col node k) for p in {6,7} and k in 1..=4 plus com
    hdep: [[[usize; 2]; 5]; 2],
    /// timed output transitions: (start, from, to, duration) of pin 7
    tr: Option<(f64, f64, f64, f64)>,
    /// pending logic change detected at accept (time of crossing)
    last_l: f64,
    /// output currents of pins 6 and 7 at the last load (into the device)
    i6: f64,
    i7: f64,
    // AC linearization: output pin conductances and dependency gains
    g6: f64,
    g7: f64,
    /// d(I into pin7 from device)/dV(node k) for k = pin1..pin4, com
    dep7: [f64; 5],
}

#[derive(Debug, Default)]
pub struct ADevGroup {
    devs: Vec<ADev>,
    event: bool,
}

impl ADevGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        let model = e.model.clone().unwrap_or_default().to_ascii_lowercase();
        let kind = match model.as_str() {
            "buf" | "inv" => Kind::Buf,
            "and" => Kind::And,
            "or" => Kind::Or,
            "xor" => Kind::Xor,
            "schmitt" | "schmtbuf" | "schmtinv" => Kind::Schmitt,
            "dflop" => Kind::Dflop,
            "samplehold" => Kind::SampleHold,
            "varistor" => Kind::Varistor,
            "modulator" | "modulate" => Kind::Modulator,
            "ota" => Kind::Ota,
            other => {
                return Err(SimError::Unsupported(format!(
                    "{}: special function {other}",
                    e.name
                )));
            }
        };
        if e.nodes.len() != 8 {
            return Err(SimError::Setup(format!("{}: expected 8 nodes", e.name)));
        }
        let mut n = [0usize; 8];
        for (i, v) in e.nodes.iter().enumerate() {
            n[i] = *v as usize;
        }
        let com = n[7];
        let mut used = [false; 8];
        for i in 0..7 {
            used[i] = n[i] != com;
        }
        let p = |k: &str| param(e, &[k]);
        let ota = kind == Kind::Ota;
        let vhigh = p("vhigh").unwrap_or(if ota { 2.0 } else { 1.0 });
        let vlow = p("vlow").unwrap_or(0.0);
        let rout = p("rout");
        let rdig = rout.unwrap_or(1.0);
        let trise = p("trise").unwrap_or(0.0);
        let tau = p("tau").unwrap_or(0.0);
        let cout = p("cout").unwrap_or(0.0)
            + if tau > 0.0 && !ota {
                tau / rdig.max(1e-9)
            } else {
                0.0
            };
        let iout = p("iout").unwrap_or(10e-6);
        self.devs.push(ADev {
            name: e.name.clone(),
            kind,
            n,
            used,
            vhigh,
            vlow,
            vref: p("ref").unwrap_or(0.5 * (vhigh + vlow)),
            rhigh: p("rhigh").unwrap_or(rdig).max(1e-9),
            rlow: p("rlow").unwrap_or(rdig).max(1e-9),
            td: p("td").unwrap_or(0.0).max(0.0),
            trise,
            tfall: p("tfall").unwrap_or(trise),
            cout,
            vt: p("vt").unwrap_or(0.5 * (vhigh + vlow)),
            vh: p("vh").unwrap_or(0.0).abs(),
            g: p("g").unwrap_or(1.0),
            iout,
            isink: p("isink").unwrap_or(-iout),
            rclamp: p("rclamp").unwrap_or(1.0).max(1e-9),
            oref: p("ref").unwrap_or(0.0),
            rout: rout.unwrap_or(f64::INFINITY),
            linear: has_flag(e, "linear"),
            asym: has_flag(e, "asym"),
            mark: p("mark").unwrap_or(1e3),
            space: p("space").unwrap_or(0.0),
            st: 0,
            h6: [0; 4],
            h7: [0; 4],
            hdep: [[[0; 2]; 5]; 2],
            tr: None,
            last_l: f64::NAN,
            i6: 0.0,
            i7: 0.0,
            g6: 0.0,
            g7: 0.0,
            dep7: [0.0; 5],
        });
        Ok(())
    }
}

impl ADev {
    fn com(&self) -> usize {
        self.n[7]
    }
    /// Voltage of pin `k` (0-based) relative to the common pin.
    fn v(&self, x: &[f64], k: usize) -> f64 {
        x[self.n[k]] - x[self.com()]
    }
    fn timed(&self) -> bool {
        self.td > 0.0 || self.trise > 0.0 || self.tfall > 0.0
    }
    /// Logic decision at `x` given the previous accepted state.
    fn decide(&self, x: &[f64], s1: &[f64]) -> f64 {
        let hi = |k: usize| self.used[k] && self.v(x, k) > self.vref;
        let prev = s1[self.st + S_L] > 0.5;
        let l = match self.kind {
            Kind::Buf => hi(0),
            Kind::And => {
                let ins: Vec<usize> = (0..5).filter(|&k| self.used[k]).collect();
                !ins.is_empty() && ins.iter().all(|&k| hi(k))
            }
            Kind::Or => (0..5).any(hi),
            Kind::Xor => (0..5).filter(|&k| hi(k)).count() == 1,
            Kind::Schmitt => {
                let v = if self.used[0] { self.v(x, 0) } else { 0.0 };
                if v > self.vt + self.vh {
                    true
                } else if v < self.vt - self.vh {
                    false
                } else {
                    prev
                }
            }
            Kind::Dflop => {
                let clk_prev = s1[self.st + S_A] > self.vref;
                let clk = hi(2);
                let mut q = if clk && !clk_prev { hi(0) } else { prev };
                if hi(3) {
                    q = true;
                }
                if hi(4) {
                    q = false;
                }
                q
            }
            _ => false,
        };
        if l { 1.0 } else { 0.0 }
    }
    /// Internal output level of pin 7 at time `t` (pin 6 is the complement).
    fn level7(&self, l: f64, t: f64, tran: bool) -> f64 {
        let lv = |l: f64| if l > 0.5 { self.vhigh } else { self.vlow };
        if !(tran && self.timed()) {
            return lv(l);
        }
        match self.tr {
            None => lv(self.last_l),
            Some((start, from, to, dur)) => {
                if t <= start {
                    from
                } else if dur <= 0.0 || t >= start + dur {
                    to
                } else {
                    from + (to - from) * (t - start) / dur
                }
            }
        }
    }
    fn r_of(&self, v: f64) -> f64 {
        if v > 0.5 * (self.vhigh + self.vlow) {
            self.rhigh
        } else {
            self.rlow
        }
    }
}

/// OTA current I(7→8) and its derivatives wrt (vin, mult).
fn ota_i(d: &ADev, vin: f64, m: f64) -> (f64, f64, f64) {
    let u = d.g * m * (vin - d.oref);
    if d.linear {
        return (u, d.g * m, d.g * (vin - d.oref));
    }
    let lim = if d.asym && u > 0.0 {
        d.isink.abs()
    } else {
        d.iout.abs()
    }
    .max(1e-30);
    let t = (u / lim).tanh();
    let i = lim * t;
    let di_du = 1.0 - t * t;
    (i, di_du * d.g * m, di_du * d.g * (vin - d.oref))
}

impl DeviceGroup for ADevGroup {
    fn kind(&self) -> &'static str {
        "A"
    }
    fn save_extra(&self) -> Vec<f64> {
        // per device: last level, transition (flag, start, from, to, duration)
        let mut v = Vec::with_capacity(self.devs.len() * 6);
        for d in &self.devs {
            v.push(d.last_l);
            match d.tr {
                Some((a, b, c, e)) => v.extend_from_slice(&[1.0, a, b, c, e]),
                None => v.extend_from_slice(&[0.0; 5]),
            }
        }
        v
    }
    fn load_extra(&mut self, data: &[f64]) {
        for (d, c) in self.devs.iter_mut().zip(data.chunks_exact(6)) {
            d.last_l = c[0];
            d.tr = (c[1] != 0.0).then_some((c[2], c[3], c[4], c[5]));
        }
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.st = a.states(NST);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let com = d.com();
            d.h6 = m.conductance(d.n[5], com);
            d.h7 = m.conductance(d.n[6], com);
            for (pi, p) in [d.n[5], d.n[6]].into_iter().enumerate() {
                for k in 0..4 {
                    d.hdep[pi][k] = [m.entry(p, d.n[k]), m.entry(com, d.n[k])];
                }
                d.hdep[pi][4] = [m.entry(p, com), m.entry(com, com)];
            }
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        let tran = c.is_tran();
        for d in &mut self.devs {
            let st = d.st;
            let com = d.com();
            let (p6, p7) = (d.n[5], d.n[6]);
            let x = c.x;
            d.dep7 = [0.0; 5];
            let mut v7 = 0.0;
            let mut v6 = 0.0;
            let mut g7 = 0.0;
            let mut g6 = 0.0;
            // dependent current into pin 7 (from the device) for analog kinds
            let mut iext7 = 0.0;
            match d.kind {
                k if k.digital() => {
                    let l = d.decide(x, &c.st.s[1]);
                    c.st.s[0][st + S_L] = l;
                    c.st.s[0][st + S_A] = d.v(x, 2);
                    if !tran {
                        d.last_l = l;
                    }
                    v7 = d.level7(l, c.time, tran);
                    v6 = d.vhigh + d.vlow - v7;
                    g7 = 1.0 / d.r_of(v7);
                    g6 = 1.0 / d.r_of(v6);
                }
                Kind::SampleHold => {
                    let vin = d.v(x, 0) - if d.used[1] { 0.0 } else { 0.0 };
                    let vin = if d.used[1] {
                        d.v(x, 0) - d.v(x, 1)
                    } else {
                        vin
                    };
                    let clk = d.used[2] && d.v(x, 2) > 0.5;
                    let clk_prev = c.st.s[1][st + S_A] > 0.5;
                    let track = d.used[3] && d.v(x, 3) > 0.5;
                    let held = c.st.s[1][st + S_L];
                    let (val, follows) = if !tran {
                        (if track { vin } else { 0.0 }, track)
                    } else if track || (clk && !clk_prev) {
                        (vin, true)
                    } else {
                        (held, false)
                    };
                    c.st.s[0][st + S_L] = val;
                    c.st.s[0][st + S_A] = if d.used[2] { d.v(x, 2) } else { 0.0 };
                    v7 = val;
                    g7 = 1.0;
                    if follows {
                        // V7int = V(1) - V(2): current g7*vint injected
                        d.dep7[0] = g7;
                        if d.used[1] {
                            d.dep7[1] = -g7;
                        }
                        d.dep7[4] = -d.dep7[0] - d.dep7[1];
                        iext7 =
                            (0..4).map(|k| d.dep7[k] * x[d.n[k]]).sum::<f64>() + d.dep7[4] * x[com];
                    }
                }
                Kind::Modulator => {
                    let fm = d.v(x, 0);
                    let am = if d.used[1] { d.v(x, 1) } else { 1.0 };
                    let f = |v: f64| d.space + (d.mark - d.space) * v;
                    let phase = match c.integ {
                        Some(ig) => {
                            let h = ig.h[0];
                            c.st.s[1][st + S_L]
                                + std::f64::consts::PI * h * (f(c.st.s[1][st + S_A]) + f(fm))
                        }
                        None => 0.0,
                    };
                    c.st.s[0][st + S_L] = phase;
                    c.st.s[0][st + S_A] = fm;
                    v7 = am * phase.sin();
                    v6 = am * phase.cos();
                    g7 = 1.0;
                    g6 = 1.0;
                }
                Kind::Varistor => {
                    let vc = (d.v(x, 0) - if d.used[1] { d.v(x, 1) } else { 0.0 }).abs();
                    let v = d.v(x, 6);
                    let gc = 1.0 / d.rclamp;
                    // current into pin 7 from the device = -I(7->8)
                    if v > vc {
                        iext7 = -(v - vc) * gc;
                        g7 = gc;
                    } else if v < -vc {
                        iext7 = -(v + vc) * gc;
                        g7 = gc;
                    }
                    // the clamp level depends on V(1,2): ignore that
                    // (control inputs change slowly)
                    if g7 > 0.0 {
                        // Norton: I = -g7*(v - vlim) -> internal level vlim
                        v7 = v + iext7 / g7;
                        iext7 = 0.0;
                    }
                }
                Kind::Ota => {
                    let vin = d.v(x, 0) - d.v(x, 1);
                    // the multiplier input V(3,4) is used when pins 3 and 4
                    // are different nodes (oracle, sim2/adev_ota)
                    let mult_used = d.n[2] != d.n[3];
                    let mm = if mult_used {
                        d.v(x, 2) - d.v(x, 3)
                    } else {
                        1.0
                    };
                    let (i, di_dvin, di_dm) = ota_i(d, vin, mm);
                    // I flows 7 -> 8 through the device: into pin 7 = -i
                    iext7 = -i;
                    d.dep7[0] = -di_dvin;
                    d.dep7[1] = di_dvin;
                    if mult_used {
                        d.dep7[2] = -di_dm;
                        d.dep7[3] = di_dm;
                    }
                    d.dep7[4] = -(d.dep7[0] + d.dep7[1] + d.dep7[2] + d.dep7[3]);
                    // clamps and Rout act on V(7,8)
                    let vo = d.v(x, 6);
                    let gc = 1.0 / d.rclamp;
                    let mut gl = 0.0;
                    let mut il = 0.0; // current into pin 7 from the clamp
                    if vo > d.vhigh {
                        gl += gc;
                        il -= gc * (vo - d.vhigh);
                    } else if vo < d.vlow {
                        gl += gc;
                        il -= gc * (vo - d.vlow);
                    }
                    if d.rout.is_finite() && d.rout > 0.0 {
                        gl += 1.0 / d.rout;
                        il -= vo / d.rout;
                    }
                    // linearized: I7 = iext7 + il; il = -gl*vo + (il + gl*vo)
                    g7 = gl;
                    v7 = if gl > 0.0 { (il + gl * vo) / gl } else { 0.0 };
                    // a used pin 6 draws a constant Iout into the device,
                    // returned through pin 8 (oracle)
                    if d.n[5] != com {
                        c.stamp_i(d.n[5], com, d.iout.abs());
                        d.i6 = d.iout.abs();
                    }
                }
                _ => {}
            }
            // stamp the dependent source part for pin 7 (OTA/S&H)
            let dep_i0 =
                iext7 - (0..4).map(|k| d.dep7[k] * x[d.n[k]]).sum::<f64>() - d.dep7[4] * x[com];
            if d.kind == Kind::Ota || d.kind == Kind::SampleHold {
                if p7 != com {
                    for k in 0..5 {
                        if d.dep7[k] != 0.0 {
                            // current into node p7 = dep7[k]*V(k): matrix gets -dep
                            c.add(d.hdep[1][k][0], -d.dep7[k]);
                            c.add(d.hdep[1][k][1], d.dep7[k]);
                        }
                    }
                    c.stamp_i(com, p7, dep_i0);
                }
            }
            // Norton output stages: current into pin = g*(vint - vpin)
            let i_follow = |v: f64, g: f64| g * v;
            if p7 != com && g7 > 0.0 {
                if d.kind == Kind::SampleHold && d.dep7.iter().any(|v| *v != 0.0) {
                    c.stamp_g(&d.h7, g7);
                } else {
                    c.stamp_g(&d.h7, g7);
                    c.stamp_i(com, p7, i_follow(v7, g7));
                }
            }
            if p6 != com && g6 > 0.0 && d.kind != Kind::SampleHold {
                c.stamp_g(&d.h6, g6);
                c.stamp_i(com, p6, i_follow(v6, g6));
            }
            d.g6 = g6;
            d.g7 = g7;
            // output capacitance
            if d.cout > 0.0 {
                for (pin, slot, h) in [(p6, S_Q6, d.h6), (p7, S_Q7, d.h7)] {
                    if pin == com {
                        continue;
                    }
                    let v = x[pin] - x[com];
                    c.st.s[0][st + slot] = d.cout * v;
                    let ag0 = c.integrate(st + slot);
                    if ag0 != 0.0 {
                        let geq = ag0 * d.cout;
                        let ieq = c.st.s[0][st + slot + 1] - geq * v;
                        c.stamp_g(&h, geq);
                        c.stamp_i(pin, com, ieq);
                    }
                }
            }
            // output currents (into the device) for the vectors
            let vp7 = x[p7] - x[com];
            let vp6 = x[p6] - x[com];
            d.i7 = if p7 != com {
                -(iext7 + g7 * (v7 - vp7) + (0..5).map(|k| 0.0 * d.dep7[k]).sum::<f64>())
            } else {
                0.0
            };
            if d.kind == Kind::SampleHold {
                d.i7 = if p7 != com { -(g7 * (v7 - vp7)) } else { 0.0 };
            }
            d.i6 = if p6 != com && g6 > 0.0 {
                -(g6 * (v6 - vp6))
            } else if d.kind == Kind::Ota && p6 != com {
                d.iout.abs()
            } else {
                0.0
            };
            if d.cout > 0.0 && c.is_tran() {
                if p7 != com {
                    d.i7 += c.st.s[0][st + S_Q7 + 1];
                }
                if p6 != com {
                    d.i6 += c.st.s[0][st + S_Q6 + 1];
                }
            }
        }
    }
    fn accept(&mut self, _x: &[f64], st: &States, time: f64) {
        for d in &mut self.devs {
            if !d.kind.digital() {
                continue;
            }
            let (l_now, l_prev) = (st.s[1][d.st + S_L], st.s[2][d.st + S_L]);
            if d.last_l.is_nan() {
                d.last_l = l_prev;
            }
            if (l_now > 0.5) != (l_prev > 0.5) {
                if !d.timed() {
                    self.event = true;
                }
                if d.timed() {
                    let lv = |l: f64| if l > 0.5 { d.vhigh } else { d.vlow };
                    let from = d.level7(l_prev, time, true);
                    let to = lv(l_now);
                    let dur = if to > from { d.trise } else { d.tfall };
                    // ramp over the full swing: scale by the remaining part
                    let swing = (d.vhigh - d.vlow).abs().max(1e-30);
                    let dur = dur * ((to - from).abs() / swing);
                    d.tr = Some((time + d.td, from, to, dur));
                }
                d.last_l = l_now;
            }
        }
    }
    fn take_event(&mut self) -> bool {
        std::mem::take(&mut self.event)
    }
    fn next_breakpoint(&self, t: f64) -> f64 {
        let mut b = f64::INFINITY;
        for d in &self.devs {
            if let Some((start, _, _, dur)) = d.tr {
                for x in [start, start + dur] {
                    if x > t * (1.0 + 1e-12) + 1e-21 {
                        b = b.min(x);
                    }
                }
            }
        }
        b
    }
    fn time_hints(&self) -> (f64, f64) {
        let mut m = f64::INFINITY;
        for d in &self.devs {
            if d.kind == Kind::Modulator {
                let fmax = d.mark.abs().max(d.space.abs()).max(1.0);
                m = m.min(1.0 / (fmax * 50.0));
            }
        }
        (f64::INFINITY, m)
    }
    fn trunc(&self, c: &TruncCtx, x: &[f64], xp: &[f64]) -> f64 {
        let h = c.integ.h[0];
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            let mut lte = |slot: usize| dt = dt.min(c.charge_step(d.st + slot));
            if d.cout > 0.0 {
                lte(S_Q6);
                lte(S_Q7);
            }
            if !d.kind.digital() {
                continue;
            }
            let (l0, l1) = (c.st.s[0][d.st + S_L], c.st.s[1][d.st + S_L]);
            if (l0 > 0.5) == (l1 > 0.5) {
                continue;
            }
            c.event.set(true);
            // earliest crossing among the watched inputs
            let thr: Vec<(usize, f64)> = match d.kind {
                Kind::Schmitt => vec![(0, if l0 > 0.5 { d.vt + d.vh } else { d.vt - d.vh })],
                Kind::Dflop => vec![(2, d.vref), (3, d.vref), (4, d.vref)],
                _ => (0..5).map(|k| (k, d.vref)).collect(),
            };
            let mut frac = 1.0f64;
            for (k, th) in thr {
                if !d.used[k] {
                    continue;
                }
                let (a, b) = (d.v(xp, k) - th, d.v(x, k) - th);
                if (a <= 0.0) != (b <= 0.0) && b != a {
                    frac = frac.min((a / (a - b)).clamp(0.0, 1.0));
                }
            }
            let est = frac * h;
            if h - est <= 0.01 * h || h <= c.hmin * 10.0 {
                continue; // crossing near the end of the step: accept
            }
            dt = dt.min((est * 1.005).max(c.hmin));
            c.reject.set(true);
        }
        dt
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            let com = d.com();
            let (p6, p7) = (d.n[5], d.n[6]);
            if p7 != com && d.g7 > 0.0 {
                c.stamp_g(&d.h7, d.g7);
            }
            if p6 != com && d.g6 > 0.0 && d.kind != Kind::SampleHold {
                c.stamp_g(&d.h6, d.g6);
            }
            if p7 != com && (d.kind == Kind::Ota || d.kind == Kind::SampleHold) {
                for k in 0..5 {
                    if d.dep7[k] != 0.0 {
                        c.add_re(d.hdep[1][k][0], -d.dep7[k]);
                        c.add_re(d.hdep[1][k][1], d.dep7[k]);
                    }
                }
            }
            if d.cout > 0.0 {
                if p7 != com {
                    c.stamp_c(&d.h7, d.cout);
                }
                if p6 != com {
                    c.stamp_c(&d.h6, d.cout);
                }
            }
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            for p in [1, 2, 6, 7, 8] {
                out.push(OutVar {
                    name: format!("I{p}({})", dev_display(&d.name)),
                    kind: VarKind::DeviceCurrent,
                });
            }
        }
    }
    fn eval_outputs(&self, _x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            out.extend([0.0, 0.0, d.i6, d.i7, -(d.i6 + d.i7)]);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let com = d.com();
            let jw = Complex64::new(0.0, omega * d.cout);
            let i7 = if d.n[6] != com {
                let mut i = (x[d.n[6]] - x[com]) * (d.g7 + jw);
                for k in 0..4 {
                    i -= x[d.n[k]] * d.dep7[k];
                }
                i - x[com] * d.dep7[4]
            } else {
                Complex64::new(0.0, 0.0)
            };
            let i6 = if d.n[5] != com {
                (x[d.n[5]] - x[com]) * (d.g6 + jw)
            } else {
                Complex64::new(0.0, 0.0)
            };
            let z = Complex64::new(0.0, 0.0);
            out.extend([z, z, i6, i7, -(i6 + i7)]);
        }
    }
}
