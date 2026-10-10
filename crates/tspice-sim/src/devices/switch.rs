//! Voltage- (S) and current-controlled (W) switches, LTspice-dialect semantics
//! (re/docs/spec/models.md §8; black-box answers in re/docs/spec/answers.md,
//! "Switches"):
//!
//! Control (conductance `g` from the control voltage/current):
//! * `Vh = 0`: hard switch at `Vt`;
//! * `Vh > 0`: hysteresis, trip points `Vt ± Vh`, state kept between time points;
//! * `Vh < 0`: smooth transition of `log(G)` between `Vt - |Vh|` and `Vt + |Vh|`;
//! * `level=2`: `g = exp(A atan((Vc-Vt)/|Vh|) + B)`.
//!
//! Current law, S switches (W has only the plain `I = g V`):
//! * level 1: `I = g (V + Vser)`, clamped to `±Ilimit`; with `Vh < 0` and
//!   `Vser != 0` the switch only conducts when `(V + Vser) Vser < 0` (Roff
//!   otherwise). In a transient the clamp is the conductance
//!   `Ilimit/|V_pred|`, `V_pred` extrapolated from the two last time points
//!   (this reproduces LTspice's settling, `e[n+1] = e[n] - e[n-1]/2` for a
//!   matched resistive load).
//! * level 2: `I = Ilimit tanh(g V / Ilimit)`; with `oneway` or `Vser != 0`
//!   it conducts only from n2 to n1, for `d = -(V + Vser) > 0`, the knee
//!   smoothed over `epsilon` by a quadratic that matches the shifted tanh in
//!   value and slope.
//! * S switches have gmin in parallel (on `V + Vser` for level 1);
//!   `Lser` is a series inductance.
//!
//! The reported current `I(S)` flows from n2 to n1; `I(W)` from n1 to n2
//! (oracle). B-sources referencing `I(S)` see the reported value; such
//! switches get a branch-current unknown.

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, ElementKind, Model};
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, has_flag, mflag, mgiven, mp, mpa};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams, States,
    TruncCtx, UnknownAlloc, dev_display,
};

/// Current law of one switch, independent of the circuit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Law {
    pub vt: f64,
    pub vh: f64,
    pub gon: f64,
    pub goff: f64,
    pub level: u32,
    pub ilimit: f64,
    pub vser: f64,
    pub oneway: bool,
    pub eps: f64,
    /// Parallel conductance (gmin for S, 0 for W).
    pub gpar: f64,
}

/// Value and partial derivatives of the switch current `I(n1 -> n2)`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Iv {
    pub i: f64,
    pub di_dv: f64,
    pub di_dvc: f64,
}

/// Conducting current `F(d)` of a one-way level-2 switch for an overdrive
/// `d > 0`, with its derivatives in `d` and `g`.
fn oneway_current(d: f64, g: f64, ilim: f64, eps: f64) -> (f64, f64, f64) {
    let k = g / ilim;
    if eps <= 0.0 {
        let t = (k * d).tanh();
        let s = 1.0 - t * t;
        return (ilim * t, g * s, d * s);
    }
    let f = |g: f64| -> (f64, f64) {
        let k = g / ilim;
        // shifted tanh, tangent-continuous with a d^2 law below eps
        let z = (k * eps).asinh() / (2.0 * k);
        if d >= eps {
            let t = (k * (d - eps + z)).tanh();
            (ilim * t, g * (1.0 - t * t))
        } else {
            let a = ilim * (k * z).tanh() / (eps * eps);
            (a * d * d, 2.0 * a * d)
        }
    };
    let (i, di) = f(g);
    let dg = g * 1e-6;
    let didg = (f(g + dg).0 - f(g - dg).0) / (2.0 * dg);
    (i, di, didg)
}

impl Law {
    /// Smooth (non-hysteretic) control conductance and d(g)/d(vc).
    pub fn smooth_g(&self, vc: f64) -> (f64, f64) {
        if self.level == 2 {
            let w = self.vh.abs().max(1e-30);
            let a = (self.gon / self.goff).ln() / std::f64::consts::PI;
            let bb = (self.gon * self.goff).ln() / 2.0;
            let u = (vc - self.vt) / w;
            let g = (a * u.atan() + bb).exp();
            return (g, g * a / (w * (1.0 + u * u)));
        }
        let w = self.vh.abs();
        let lo = self.vt - w;
        let x = ((vc - lo) / (2.0 * w)).clamp(0.0, 1.0);
        let lgoff = self.goff.ln();
        let span = self.gon.ln() - lgoff;
        let sx = x * x * (3.0 - 2.0 * x);
        let g = (lgoff + span * sx).exp();
        let dsx = if x > 0.0 && x < 1.0 {
            6.0 * x * (1.0 - x) / (2.0 * w)
        } else {
            0.0
        };
        (g, g * span * dsx)
    }

    /// Hard or hysteretic switch (state-based control).
    pub fn hard(&self) -> bool {
        self.vh >= 0.0 && self.level != 2
    }

    /// Current for conductance `g` (d(g)/d(vc) = `dg`) at switch voltage
    /// `v`. `vpred`: transient prediction of `v + vser` for the level-1
    /// current limit (`None` at DC: exact clamp).
    pub fn current(&self, g: f64, dg: f64, v: f64, vpred: Option<f64>) -> Iv {
        if self.level == 2 {
            let ilim = self.ilimit;
            if self.oneway {
                let d = -(v + self.vser);
                let mut r = Iv {
                    i: self.gpar * v,
                    di_dv: self.gpar,
                    di_dvc: 0.0,
                };
                if d > 0.0 {
                    let (f, df, dfg) = oneway_current(d, g, ilim, self.eps);
                    r.i -= f;
                    r.di_dv += df;
                    r.di_dvc -= dfg * dg;
                }
                return r;
            }
            let (i, gi, dvc) = if ilim.is_finite() {
                let t = (g * v / ilim).tanh();
                let s = 1.0 - t * t;
                (ilim * t, g * s, v * s * dg)
            } else {
                (g * v, g, v * dg)
            };
            return Iv {
                i: i + self.gpar * v,
                di_dv: gi + self.gpar,
                di_dvc: dvc,
            };
        }
        let ve = v + self.vser;
        let (g, dg) = if self.vser != 0.0 && self.vh < 0.0 && ve * self.vser >= 0.0 {
            (self.goff, 0.0) // one-way smooth switch, blocking
        } else {
            (g, dg)
        };
        let mut r = Iv {
            i: g * ve,
            di_dv: g,
            di_dvc: dg * ve,
        };
        if self.ilimit.is_finite() && g * ve.abs() > self.ilimit {
            r = match vpred {
                Some(vp) if vp * ve > 0.0 => {
                    let geff = self.ilimit / vp.abs();
                    Iv {
                        i: geff * ve,
                        di_dv: geff,
                        di_dvc: 0.0,
                    }
                }
                _ => Iv {
                    i: self.ilimit * ve.signum(),
                    di_dv: 0.0,
                    di_dvc: 0.0,
                },
            };
        }
        r.i += self.gpar * ve;
        r.di_dv += self.gpar;
        r
    }
}

#[derive(Debug, Clone)]
struct Switch {
    name: String,
    a: usize,
    b: usize,
    cp: usize,
    cn: usize,
    /// Controlling source (W).
    ctl: Option<String>,
    cbr: usize,
    law: Law,
    lser: f64,
    init_on: bool,
    noiseless: bool,
    /// Referenced as `I(S)` in an expression: own branch current.
    sense: bool,
    s: usize,
    /// Internal node between the switch and Lser (`b` without Lser).
    m: usize,
    /// Branch current (sense or Lser), `I(a -> b)`.
    br: usize,
    /// Lser flux state.
    fl: usize,
    h: [usize; 4],
    hc: [usize; 4],
    /// Branch form: [a,br], [m,br], [br,br], [br,a], [br,m], [br,cp|cbr], [br,cn], [m,br'], [b,br'], [br',m], [br',b], [br',br']
    hb: [usize; 7],
    hl: [usize; 5],
    // linearization at the last load
    g: f64,
    iv: Iv,
    /// V + Vser at the last DC load (the operating point).
    vdc: f64,
    /// Prediction used at the last load.
    vp: Option<f64>,
    /// Control values at the last two converged `.dc` sweep points (oldest
    /// first) and how many of them are known.
    dc_hist: [f64; 2],
    dc_n: u8,
    /// The next DC load is the first iteration of a new sweep point.
    dc_pred: bool,
    /// Hard switch state at the last load, and at the last converged `.dc`
    /// sweep point.
    on: bool,
    dc_on: bool,
}

#[derive(Debug, Default)]
pub struct SwitchGroup {
    devs: Vec<Switch>,
    event: bool,
    /// Rejected steps that ended exactly on a threshold, since the last
    /// accepted point.
    landings: std::cell::Cell<u32>,
}

impl SwitchGroup {
    /// `sense`: the switch current is referenced by an expression.
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
        sense: bool,
    ) -> Result<(), SimError> {
        let m = model;
        let is_w = e.kind == ElementKind::ISwitch;
        // PSpice VSWITCH (von/voff) and ISWITCH (ion/ioff) compatibility:
        // either one given selects the smooth switch between the two
        // (defaults von=1 voff=0, ion=1m ioff=0) and overrides Vt/Vh or
        // It/Ih (oracle, answers.md "Switches").
        let (on_key, off_key, on_def) = if is_w {
            ("ion", "ioff", 1e-3)
        } else {
            ("von", "voff", 1.0)
        };
        let (vt, vh) = if mgiven(m, on_key) || mgiven(m, off_key) {
            let von = mp(m, on_key, on_def);
            let voff = mp(m, off_key, 0.0);
            ((von + voff) / 2.0, -(von - voff).abs() / 2.0)
        } else if is_w {
            (mpa(m, &["it"], 0.0), mpa(m, &["ih"], 0.0))
        } else {
            (mp(m, "vt", 0.0), mp(m, "vh", 0.0))
        };
        let ron = mp(m, "ron", 1.0);
        let roff = mp(m, "roff", 1.0 / p.gmin);
        // CSW only knows It/Ih/Ron/Roff (LTspice ignores the rest)
        let level = if is_w { 1 } else { mp(m, "level", 1.0) as u32 };
        let ilimit = if is_w {
            f64::INFINITY
        } else {
            mp(m, "ilimit", if level == 2 { 10.0 } else { f64::INFINITY })
        };
        let vser = if is_w { 0.0 } else { mp(m, "vser", 0.0) };
        // a positive epsilon also makes a level-2 switch one-way (oracle,
        // answers.md "Switches"; epsilon=0 stays bidirectional)
        let oneway =
            level == 2 && (vser != 0.0 || mflag(m, "oneway") || mp(m, "epsilon", 0.0) > 0.0);
        if level == 2 && vh >= 0.0 {
            return Err(SimError::Setup(format!(
                "{}: Missing negative hysteresis in model {}",
                e.name,
                e.model.clone().unwrap_or_default()
            )));
        }
        let (a, b) = (e.nodes[0] as usize, e.nodes[1] as usize);
        let (cp, cn, ctl) = if is_w {
            let c = e
                .control
                .clone()
                .or_else(|| e.extra.first().cloned())
                .ok_or_else(|| {
                    SimError::Setup(format!("{}: missing controlling source", e.name))
                })?;
            (0, 0, Some(c))
        } else {
            if e.nodes.len() < 4 {
                return Err(SimError::Setup(format!("{}: expected 4 nodes", e.name)));
            }
            (e.nodes[2] as usize, e.nodes[3] as usize, None)
        };
        self.devs.push(Switch {
            name: e.name.clone(),
            a,
            b,
            cp,
            cn,
            ctl,
            cbr: 0,
            law: Law {
                vt,
                vh,
                gon: 1.0 / ron,
                goff: 1.0 / roff,
                level,
                ilimit,
                vser,
                oneway,
                eps: if level == 2 {
                    mp(m, "epsilon", 0.0).max(0.0)
                } else {
                    0.0
                },
                gpar: if is_w { 0.0 } else { p.gmin },
            },
            // W and level-2 switches ignore Lser (oracle: identical
            // waveforms with and without it, switches/adv_sw_lser_l2)
            lser: if is_w || level == 2 {
                0.0
            } else {
                mp(m, "lser", 0.0).max(0.0)
            },
            init_on: has_flag(e, "on"),
            noiseless: mflag(m, "noiseless"),
            sense,
            s: 0,
            m: b,
            br: 0,
            fl: 0,
            h: [0; 4],
            hc: [0; 4],
            hb: [0; 7],
            hl: [0; 5],
            g: 0.0,
            iv: Iv::default(),
            vdc: 0.0,
            vp: None,
            dc_hist: [0.0; 2],
            dc_n: 0,
            dc_pred: false,
            on: false,
            dc_on: false,
        });
        Ok(())
    }
}

impl Switch {
    fn control(&self, x: &[f64]) -> f64 {
        if self.ctl.is_some() {
            x[self.cbr]
        } else {
            x[self.cp] - x[self.cn]
        }
    }

    /// Thresholds for state transitions (on, off).
    fn trips(&self) -> (f64, f64) {
        if self.law.vh > 0.0 {
            (self.law.vt + self.law.vh, self.law.vt - self.law.vh)
        } else {
            (self.law.vt, self.law.vt)
        }
    }

    fn branch_form(&self) -> bool {
        self.sense || self.lser > 0.0
    }

    /// Reported current from the current a -> b.
    fn reported(&self, i_ab: f64) -> f64 {
        if self.ctl.is_some() { i_ab } else { -i_ab }
    }

    fn reported_c(&self, i_ab: Complex64) -> Complex64 {
        if self.ctl.is_some() { i_ab } else { -i_ab }
    }
}

impl DeviceGroup for SwitchGroup {
    fn kind(&self) -> &'static str {
        "S"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.s = a.states(1);
            if d.lser > 0.0 {
                d.m = a.internal_node(format!("{}#lser", d.name));
                d.fl = a.states(2);
            }
            if d.branch_form() {
                // the reported current is what expressions see: register the
                // branch only when its sign matches (W, or via the output)
                let n = sense_branch_name(&d.name);
                d.br = a.branch(n.clone(), Some(&n));
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if let Some(c) = &d.ctl {
                d.cbr = m.branch_of(c).ok_or_else(|| {
                    SimError::Setup(format!("{}: unknown controlling source {c}", d.name))
                })?;
            }
            let ctl_p = if d.ctl.is_some() { d.cbr } else { d.cp };
            if d.branch_form() {
                // switch current as a branch unknown: KCL at a/m, and the
                // law I(a -> m) = br in the branch row
                d.hb = [
                    m.entry(d.a, d.br),
                    m.entry(d.m, d.br),
                    m.entry(d.br, d.br),
                    m.entry(d.br, d.a),
                    m.entry(d.br, d.m),
                    m.entry(d.br, ctl_p),
                    m.entry(d.br, d.cn),
                ];
            } else {
                if d.ctl.is_some() {
                    d.hc = [m.entry(d.a, d.cbr), 0, m.entry(d.b, d.cbr), 0];
                } else {
                    d.hc = m.vccs(d.a, d.b, d.cp, d.cn);
                }
                d.h = m.conductance(d.a, d.b);
            }
            if d.lser > 0.0 {
                // inductor m -> b carries the branch current: KCL at b, and
                // V(m) - V(b) - d(Lser i)/dt = 0 in an extra row (internal
                // node m's KCL row holds the Lser equation)
                d.hl = [
                    m.entry(d.b, d.br),
                    m.entry(d.m, d.m),
                    m.entry(d.m, d.b),
                    m.entry(d.m, d.br),
                    0,
                ];
            }
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        let tran = c.is_tran();
        for d in &mut self.devs {
            let vc = d.control(c.x);
            let v = c.x[d.a] - c.x[d.m];
            let (g, dg) = if d.law.hard() {
                let prev = if tran {
                    c.st.s[1][d.s] > 0.5
                } else if c.init == crate::ctx::InitMode::Junction {
                    d.init_on
                } else if d.law.vh > 0.0 && d.dc_n > 0 {
                    // a hysteretic switch in a `.dc` sweep keeps the state of
                    // the last converged point inside the band
                    d.dc_on
                } else {
                    c.st.s[0][d.s] > 0.5
                };
                let (ton, toff) = d.trips();
                // The first iteration of a `.dc` sweep point decides the
                // state on the control extrapolated linearly from the last
                // two points, and a control exactly at a trip point keeps
                // the state (also for Vh = 0). Oracle: sweeping -2..3 by
                // 0.05, vt = -1 (predicted -0.9999999999999996) is on at
                // Vc = -1 while vt = 0.5 (predicted 0.5) is off at 0.5;
                // sweeping down, vt = 0.5 stays on at 0.5 and vt = 1
                // (predicted 0.9999999999999998) turns off at 1
                // (re/docs/spec/answers.md "SW at Vc = Vt in .dc"). A
                // hysteretic switch (Vh > 0) does not use the prediction:
                // with vt = -1.25, vh = 0.25 it stays off at Vc = -1.
                let vc_state =
                    if !tran && std::mem::take(&mut d.dc_pred) && d.dc_n >= 2 && d.law.vh == 0.0 {
                        2.0 * d.dc_hist[1] - d.dc_hist[0]
                    } else {
                        vc
                    };
                let vc = vc_state;
                // the first OP iteration (all nodes at 0) takes the state
                // from the instance flag (`on`; default off), so a control
                // inside the hysteresis band keeps it (oracle:
                // switches/sw_init)
                let on = if !tran && c.init == crate::ctx::InitMode::Junction {
                    d.init_on
                } else if d.law.vh == 0.0 && tran {
                    vc > d.law.vt
                } else if vc > ton {
                    true
                } else if vc < toff {
                    false
                } else {
                    prev
                };
                let was = c.st.s[0][d.s] > 0.5;
                if on != was && c.init != crate::ctx::InitMode::Junction {
                    c.noncon += 1;
                }
                c.st.s[0][d.s] = if on { 1.0 } else { 0.0 };
                d.on = on;
                (if on { d.law.gon } else { d.law.goff }, 0.0)
            } else {
                d.law.smooth_g(vc)
            };
            // level-1 Ilimit in a transient: the clamp is stamped as its
            // chord conductance Ilimit/|V| at the Newton iterate, without
            // derivative terms, so Newton becomes a fixed-point iteration
            // that halves the error (oracle, re/docs/spec/answers.md
            // "Switch current limit"; the Newton start is the transient
            // predictor's extrapolation)
            let vpred = if tran && d.law.ilimit.is_finite() && d.law.level == 1 {
                Some(v + d.law.vser)
            } else {
                None
            };
            if !tran {
                d.vdc = v + d.law.vser;
            }
            let iv = d.law.current(g, dg, v, vpred);
            d.g = g;
            d.iv = iv;
            d.vp = vpred;
            let ieq = iv.i - iv.di_dv * v - iv.di_dvc * vc;
            if d.branch_form() {
                let h = d.hb;
                c.add(h[0], 1.0);
                if d.lser == 0.0 {
                    c.add(h[1], -1.0);
                }
                // br - di_dv (Va - Vm) - di_dvc vc = ieq
                c.add(h[2], 1.0);
                c.add(h[3], -iv.di_dv);
                c.add(h[4], iv.di_dv);
                if iv.di_dvc != 0.0 {
                    c.add(h[5], -iv.di_dvc);
                    if d.ctl.is_none() {
                        c.add(h[6], iv.di_dvc);
                    }
                }
                c.rhs[d.br] += ieq;
            } else {
                c.stamp_g(&d.h, iv.di_dv);
                if iv.di_dvc != 0.0 {
                    if d.ctl.is_some() {
                        c.add(d.hc[0], iv.di_dvc);
                        c.add(d.hc[2], -iv.di_dvc);
                    } else {
                        c.stamp_vccs(&d.hc, iv.di_dvc);
                    }
                }
                c.stamp_i(d.a, d.b, ieq);
            }
            if d.lser > 0.0 {
                let i = c.x[d.br];
                c.add(d.hl[0], -1.0);
                c.st.s[0][d.fl] = d.lser * i;
                let ag0 = c.integrate(d.fl);
                // row m: V(m) - V(b) - Lser di/dt = 0 (a short at DC)
                c.add(d.hl[1], 1.0);
                c.add(d.hl[2], -1.0);
                c.add(d.hl[3], -ag0 * d.lser);
                let veq = c.st.s[0][d.fl + 1];
                c.rhs[d.m] += veq - ag0 * d.lser * i;
            }
        }
    }
    fn dc_point(&mut self, x: Option<&[f64]>) {
        for d in &mut self.devs {
            match x {
                Some(x) => {
                    d.dc_hist = [d.dc_hist[1], d.control(x)];
                    d.dc_n = (d.dc_n + 1).min(2);
                    d.dc_pred = true;
                    d.dc_on = d.on;
                }
                None => {
                    d.dc_n = 0;
                    d.dc_pred = false;
                }
            }
        }
    }
    fn accept(&mut self, _x: &[f64], st: &States, _time: f64) {
        // after rotation s[1] is the accepted point and s[2] the one before
        self.landings.set(0);
        for d in &mut self.devs {
            if d.law.hard() && d.ctl.is_none() && (st.s[1][d.s] > 0.5) != (st.s[2][d.s] > 0.5) {
                self.event = true;
            }
        }
    }
    // A located switch event restarts the step size (`take_restart`) but
    // keeps the integration order: LTspice stays trapezoidal, and an Lser
    // that the switch opens into Roff rings from step to step (oracle:
    // coverage/models/sw/sw_tran_lser, V = 0.334, 1.516, 0.542, 1.428 ...
    // after the 1 ns crossing step and 16, 32, 64 ns steps).
    fn take_event(&mut self) -> bool {
        false
    }
    fn take_restart(&mut self) -> bool {
        std::mem::take(&mut self.event)
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            let iv = d.iv;
            if d.branch_form() {
                let h = d.hb;
                c.add_re(h[0], 1.0);
                if d.lser == 0.0 {
                    c.add_re(h[1], -1.0);
                }
                c.add_re(h[2], 1.0);
                c.add_re(h[3], -iv.di_dv);
                c.add_re(h[4], iv.di_dv);
                if iv.di_dvc != 0.0 {
                    c.add_re(h[5], -iv.di_dvc);
                    if d.ctl.is_none() {
                        c.add_re(h[6], iv.di_dvc);
                    }
                }
            } else {
                c.stamp_g(&d.h, iv.di_dv);
                if iv.di_dvc != 0.0 {
                    if d.ctl.is_some() {
                        c.add_re(d.hc[0], iv.di_dvc);
                        c.add_re(d.hc[2], -iv.di_dvc);
                    } else {
                        c.stamp_vccs(&d.hc, Complex64::new(iv.di_dvc, 0.0));
                    }
                }
            }
            if d.lser > 0.0 {
                c.add_re(d.hl[0], -1.0);
                c.add_re(d.hl[1], 1.0);
                c.add_re(d.hl[2], -1.0);
                c.add(d.hl[3], Complex64::new(0.0, -c.omega * d.lser));
            }
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // thermal noise of the switch resistance (oracle, sim2/noise_passive)
        for d in &self.devs {
            if d.noiseless {
                continue;
            }
            out.push(NoiseSrc {
                dev: d.name.clone(),
                part: "",
                port: NoisePort::Current(d.a, d.m),
                psd: c.thermal(d.g),
            });
        }
    }
    fn trunc(&self, c: &TruncCtx, x: &[f64], xp: &[f64]) -> f64 {
        // Event location (as observed on LTspice): a step in which a hard
        // switch changes state is rejected and retried up to just before
        // the crossing (secant estimate from the control voltage); the
        // state change then happens in a short crossing step (>= 1 ns),
        // after which the integration restarts (see the transient loop).
        let mut dt = f64::INFINITY;
        let h = c.integ.h[0];
        // 1 ns (oracle: also with dTmax = 0.2 us and 0.5 us), shorter only
        // for very small maximum steps (hmin here is hmax * 1e-4)
        let hcross = (1e-9f64).min(c.hmin * 100.0);
        for d in &self.devs {
            if d.lser > 0.0 {
                // Lser does not limit the step: LTspice steps 1 ns, 16 ns,
                // 32 ns ... after the switch opens a 1 mH Lser into Roff
                // (L/R = 1 ns) and rings with the trapezoidal rule
                // (coverage/models/sw/sw_tran_lser). Its estimate still lets
                // the order rise to 2.
                dt = dt.min(c.charge_step(d.fl) * 1e12);
            }
            // W switches are not event-located (oracle: the state just
            // changes at the next time point)
            if !d.law.hard() || d.ctl.is_some() {
                continue;
            }
            let now = c.st.s[0][d.s] > 0.5;
            let before = c.st.s[1][d.s] > 0.5;
            if now == before {
                continue;
            }
            c.event.set(true);
            let v0 = d.control(xp);
            let v1 = d.control(x);
            let (ton, toff) = d.trips();
            let thr = if now { ton } else { toff };
            let frac = if (v1 - v0).abs() > 0.0 {
                ((thr - v0) / (v1 - v0)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let est = frac * h;
            let on_crossing = h - est <= 1e-9 * h;
            // Without hysteresis a step that ends on the threshold is a
            // crossing step only if it is 1 ns: a longer one (a PULSE edge
            // whose Vt point the secant lands on exactly) would put the
            // state change into that long step, and the edge early by half
            // of it (bench issue 1: 5 ns step, the edge of an inductive
            // load 3 ns early). LTspice lands on the threshold too, and
            // whether it has toggled there is decided by round-off of the
            // landing time; it had not at 117 of 134 such landings
            // (oracle: six ideal-switch bucks; `switches/sw_edge_on_vt`,
            // `switches/sw_edge_on_vt_multi`), so tspice lands just before
            // and crosses in 1 ns. Hysteretic
            // switches keep a landing step of up to 16 ns as the crossing
            // (oracle: `switches/adv_csw_hyst`). A few retries at most, in
            // case a nonlinear control keeps the landing past the threshold.
            let retry = on_crossing
                && d.law.vh == 0.0
                && h > hcross * (1.0 + 1e-9)
                && self.landings.get() < 4;
            if h <= hcross * (1.0 + 1e-9) || (on_crossing && h <= 16.0 * hcross && !retry) {
                continue; // crossing step, or a short step landing on it
            }
            if on_crossing {
                self.landings.set(self.landings.get() + 1);
            }
            // land on the estimated crossing (secant refinement; just
            // before it after a long step); if the state has not changed
            // there, cross with a short step (1 ns)
            let want = if on_crossing {
                est * (1.0 - 1e-6)
            } else {
                est.max(hcross)
            };
            dt = dt.min(want);
            c.reject.set(true);
        }
        dt
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            out.push(OutVar {
                name: format!("I({})", dev_display(&d.name)),
                kind: VarKind::DeviceCurrent,
            });
        }
    }
    fn eval_outputs(&self, x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let i = if d.branch_form() {
                x[d.br]
            } else {
                d.law.current(d.g, 0.0, x[d.a] - x[d.b], d.vp).i
            };
            out.push(d.reported(i));
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let i = if d.branch_form() {
                x[d.br]
            } else {
                let mut i = (x[d.a] - x[d.b]) * d.iv.di_dv;
                if d.iv.di_dvc != 0.0 {
                    let vc = if d.ctl.is_some() {
                        x[d.cbr]
                    } else {
                        x[d.cp] - x[d.cn]
                    };
                    i += vc * d.iv.di_dvc;
                }
                i
            };
            out.push(d.reported_c(i));
        }
    }
}

/// Sense branch of a switch for expressions `I(S)`: the expression sees the
/// reported current, so the engine rewrites `I(S)` to `-I(S#i)` for S and
/// `I(W#i)` for W (see `Engine::new`).
pub fn sense_branch_name(name: &str) -> String {
    format!("{name}#i")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn law() -> Law {
        Law {
            vt: 0.0,
            vh: -0.1,
            gon: 1.0,
            goff: 1e-6,
            level: 2,
            ilimit: 0.2,
            vser: 0.3,
            oneway: true,
            eps: 0.1,
            gpar: 1e-12,
        }
    }

    #[test]
    fn level2_oneway_epsilon_matches_oracle() {
        // LTspice 26.1.1 .dc sweep (scratch dc2): Ron=1 Roff=1Meg Vt=0 Vh=-.1
        // Vser=.3 Ilimit=.2 level=2 epsilon=.1, Vc=1
        let l = law();
        let (g, dg) = l.smooth_g(1.0);
        for (v, want) in [
            (-1.0, 1.9402008034461796e-1),
            (-0.4, 3.145842325007536e-2),
            (-0.32, 1.2583369303070108e-3),
        ] {
            let i = -l.current(g, dg, v, None).i;
            assert!(
                (i - want).abs() < 1e-9 * want.max(1e-3),
                "{v}: {i} vs {want}"
            );
        }
        // blocking: gmin only
        let i = l.current(g, dg, 0.5, None).i;
        assert!((i - 0.5e-12).abs() < 1e-20);
    }

    #[test]
    fn level1_clamp_and_vser() {
        let l = Law {
            level: 1,
            vh: 0.0,
            vt: 0.5,
            vser: 0.3,
            oneway: false,
            eps: 0.0,
            ilimit: 0.2,
            ..law()
        };
        // hard switch with Vser conducts both ways, clamped
        let r = l.current(1.0, 0.0, 1.0, None);
        assert!((r.i - (0.2 + 1.3e-12)).abs() < 1e-15);
        let r = l.current(1.0, 0.0, -0.4, None);
        assert!((r.i - (-0.1 - 0.1e-12)).abs() < 1e-15);
        // smooth switch with Vser: one way (conducts for V + Vser < 0)
        let s = Law { vh: -0.1, ..l };
        let r = s.current(1.0, 0.0, 0.3, None);
        assert!((r.i - 0.6 * (1e-6 + 1e-12)).abs() < 1e-18);
        // transient limit: conductance Ilimit/|Vpred|
        let r = l.current(1.0, 0.0, 1.0, Some(2.0));
        assert!((r.di_dv - (0.1 + 1e-12)).abs() < 1e-15);
    }

    #[test]
    fn oneway_derivatives_consistent() {
        let l = law();
        let (g, dg) = l.smooth_g(0.02);
        for v in [-0.33, -0.37, -0.45, -0.9] {
            let r = l.current(g, dg, v, None);
            let h = 1e-7;
            let num =
                (l.current(g, dg, v + h, None).i - l.current(g, dg, v - h, None).i) / (2.0 * h);
            assert!(
                (num - r.di_dv).abs() < 1e-5 * r.di_dv.abs().max(1e-6),
                "{v}"
            );
            let (g2, dg2) = l.smooth_g(0.02 + h);
            let (g1, dg1) = l.smooth_g(0.02 - h);
            let numc = (l.current(g2, dg2, v, None).i - l.current(g1, dg1, v, None).i) / (2.0 * h);
            assert!(
                (numc - r.di_dvc).abs() < 1e-4 * numc.abs().max(1e-6),
                "{v}: {numc} {}",
                r.di_dvc
            );
        }
    }
}
