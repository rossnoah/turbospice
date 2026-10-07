//! Voltage- (S) and current-controlled (W) switches, LTspice semantics
//! (re/docs/spec/models.md §8):
//!
//! * `Vh = 0`: hard switch at `Vt`;
//! * `Vh > 0`: hysteresis, trip points `Vt ± Vh`, state kept between time points;
//! * `Vh < 0`: smooth transition of `log(G)` between `Vt - |Vh|` and `Vt + |Vh|`;
//! * `level=2`: `g = exp(A atan((Vc-Vt)/|Vh|) + B)`, `I = Ilimit tanh(g V)`;
//! * level 1 `Ilimit`: `|I| = min(g|V|, Ilimit)`.

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, ElementKind, Model};
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, has_flag, mp, mpa};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams, States,
    TruncCtx, UnknownAlloc, dev_display,
};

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
    vt: f64,
    vh: f64,
    gon: f64,
    goff: f64,
    level: u32,
    ilimit: f64,
    init_on: bool,
    s: usize,
    h: [usize; 4],
    hc: [usize; 4],
    // linearization at the last load
    g: f64,
    dg: f64,
    i: f64,
    di_dv: f64,
}

#[derive(Debug, Default)]
pub struct SwitchGroup {
    devs: Vec<Switch>,
    event: bool,
}

impl SwitchGroup {
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        let m = model;
        let is_w = e.kind == ElementKind::ISwitch;
        let (vt, vh) = if is_w {
            (mpa(m, &["it"], 0.0), mpa(m, &["ih"], 0.0))
        } else {
            // PSpice VSWITCH (von/voff) compatibility
            if let (Some(von), Some(voff)) = (
                m.and_then(|m| m.params.get("von").copied()),
                m.and_then(|m| m.params.get("voff").copied()),
            ) {
                ((von + voff) / 2.0, -(von - voff).abs() / 2.0)
            } else {
                (mp(m, "vt", 0.0), mp(m, "vh", 0.0))
            }
        };
        let ron = mp(m, "ron", 1.0);
        let roff = mp(m, "roff", 1.0 / p.gmin);
        let level = mp(m, "level", 1.0) as u32;
        let ilimit = mp(m, "ilimit", if level == 2 { 10.0 } else { f64::INFINITY });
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
            vt,
            vh,
            gon: 1.0 / ron,
            goff: 1.0 / roff,
            level,
            ilimit,
            init_on: has_flag(e, "on"),
            s: 0,
            h: [0; 4],
            hc: [0; 4],
            g: 0.0,
            dg: 0.0,
            i: 0.0,
            di_dv: 0.0,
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

    /// Conductance and d(g)/d(vc) for the non-hysteretic modes.
    fn smooth_g(&self, vc: f64) -> (f64, f64) {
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

    /// Thresholds for state transitions (on, off).
    fn trips(&self) -> (f64, f64) {
        if self.vh > 0.0 {
            (self.vt + self.vh, self.vt - self.vh)
        } else {
            (self.vt, self.vt)
        }
    }

    fn hard(&self) -> bool {
        self.vh >= 0.0 && self.level != 2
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
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if let Some(c) = &d.ctl {
                d.cbr = m.branch_of(c).ok_or_else(|| {
                    SimError::Setup(format!("{}: unknown controlling source {c}", d.name))
                })?;
                d.hc = [m.entry(d.a, d.cbr), 0, m.entry(d.b, d.cbr), 0];
            } else {
                d.hc = m.vccs(d.a, d.b, d.cp, d.cn);
            }
            d.h = m.conductance(d.a, d.b);
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &mut self.devs {
            let vc = d.control(c.x);
            let v = c.x[d.a] - c.x[d.b];
            let (g, dg) = if d.hard() {
                let prev = if c.is_tran() {
                    c.st.s[1][d.s] > 0.5
                } else if c.init == crate::ctx::InitMode::Junction {
                    d.init_on
                } else {
                    c.st.s[0][d.s] > 0.5
                };
                let (ton, toff) = d.trips();
                let on = if d.vh == 0.0 {
                    vc > d.vt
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
                (if on { d.gon } else { d.goff }, 0.0)
            } else {
                d.smooth_g(vc)
            };
            // current law
            let (i, gi, dvc) = if d.ilimit.is_finite() && d.level == 2 {
                let t = (g * v / d.ilimit).tanh();
                let sech2 = 1.0 - t * t;
                (d.ilimit * t, g * sech2, v * sech2 * dg)
            } else if d.ilimit.is_finite() && (g * v).abs() > d.ilimit {
                // level 1: an abrupt clamp, stamped as its chord conductance
                // Ilimit/|V| without derivative terms, so Newton turns into a
                // fixed-point iteration that halves the error (oracle,
                // re/docs/spec/answers.md "Switch current limit")
                let gs = d.ilimit / v.abs();
                (gs * v, gs, 0.0)
            } else {
                (g * v, g, v * dg)
            };
            d.g = g;
            d.dg = dg;
            d.i = i;
            d.di_dv = gi;
            c.stamp_g(&d.h, gi);
            let mut ieq = i - gi * v;
            if dvc != 0.0 {
                if d.ctl.is_some() {
                    c.add(d.hc[0], dvc);
                    c.add(d.hc[2], -dvc);
                } else {
                    c.stamp_vccs(&d.hc, dvc);
                }
                ieq -= dvc * vc;
            }
            c.stamp_i(d.a, d.b, ieq);
        }
    }
    fn accept(&mut self, _x: &[f64], st: &States, _time: f64) {
        // after rotation s[1] is the accepted point and s[2] the one before
        for d in &self.devs {
            if d.hard() && d.ctl.is_none() && (st.s[1][d.s] > 0.5) != (st.s[2][d.s] > 0.5) {
                self.event = true;
            }
        }
    }
    fn take_event(&mut self) -> bool {
        self.event
    }
    fn take_restart(&mut self) -> bool {
        std::mem::take(&mut self.event)
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            c.stamp_g(&d.h, d.di_dv);
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // thermal noise of the switch resistance (oracle, sim2/noise_passive)
        for d in &self.devs {
            out.push(NoiseSrc {
                dev: d.name.clone(),
                part: "",
                port: NoisePort::Current(d.a, d.b),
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
        let hcross = (1e-9f64).min(c.hmin * 10.0);
        for d in &self.devs {
            // W switches are not event-located (oracle: the state just
            // changes at the next time point)
            if !d.hard() || d.ctl.is_some() {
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
            if h <= hcross * (1.0 + 1e-9) || (on_crossing && h <= 16.0 * hcross) {
                continue; // crossing step, or a short step landing on it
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
            let v = x[d.a] - x[d.b];
            let i = if d.ilimit.is_finite() && d.level == 2 {
                d.ilimit * (d.g * v / d.ilimit).tanh()
            } else if d.ilimit.is_finite() {
                (d.g * v).clamp(-d.ilimit, d.ilimit)
            } else {
                d.g * v
            };
            // LTspice reports switch current flowing from n2 to n1 (oracle)
            out.push(if d.ctl.is_some() { i } else { -i });
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            out.push((x[d.a] - x[d.b]) * if d.ctl.is_some() { d.di_dv } else { -d.di_dv });
        }
    }
}
