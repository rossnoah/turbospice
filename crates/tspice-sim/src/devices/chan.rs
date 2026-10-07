//! Hysteretic-core inductor `L n+ n- Hc= Bs= Br= A= Lm= Lg= N=` (Chan
//! model as extended in US patent 7,502,723; re/docs/spec/elements.md
//! §12.5), checked against the oracle (scratch probes recorded in
//! re/docs/spec/answers.md, "Hysteretic core").
//!
//! Major loop branches (patent Table 1):
//! `Upper(H) = Bs·(H+Hc)/(|H+Hc| + Hc·(Bs/Br−1)) + µ0·H`,
//! `Lower(H) = Bs·(H−Hc)/(|H−Hc| + Hc·(Bs/Br−1)) + µ0·H`, the initial
//! magnetization curve `Binit = (Upper+Lower)/2`.
//!
//! Trajectories after a reversal at (Ht, Bt):
//! * symmetric minor loop: `Lower(H)+Bd` rising / `Upper(H)−Bd` falling
//!   with Bd through the turning point, when such a loop exists (Bd ≤ Br,
//!   the half-width at H=0; the branch may start beyond the near tip); the
//!   trajectory joins `Binit` at the far tip;
//! * otherwise an affine map `scale·UpperBmag(H)+offset` (rising) of the
//!   Bd=Br loop, `UpperBmag(H) = H<0 ? Lower(H)+Br : Binit(H)`, through the
//!   turning point and the tip Ho of the loop it came from
//!   (`Binit(Ho) = Upper(Ho) − Bd_turn`), limited by that loop
//!   (`min(…, Upper(H) − Bd_turn)`); mirrored when falling.
//!
//! With a gap the core field solves `N·I = H·Lm + B(H)·Lg/µ0`; the flux
//! linkage is `N·A·B`.

use num_complex::Complex64;
use tspice_netlist::circuit::Element;
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, OutVar, States, TruncCtx, UnknownAlloc, dev_display,
};

const MU0: f64 = 4e-7 * std::f64::consts::PI;

/// Core material.
#[derive(Debug, Clone, Copy)]
struct Core {
    hc: f64,
    bs: f64,
    br: f64,
    k: f64,
}

impl Core {
    fn new(hc: f64, bs: f64, br: f64) -> Core {
        Core {
            hc,
            bs,
            br,
            k: hc * (bs / br - 1.0),
        }
    }
    fn upper(&self, h: f64) -> f64 {
        self.bs * (h + self.hc) / ((h + self.hc).abs() + self.k) + MU0 * h
    }
    fn lower(&self, h: f64) -> f64 {
        self.bs * (h - self.hc) / ((h - self.hc).abs() + self.k) + MU0 * h
    }
    fn binit(&self, h: f64) -> f64 {
        0.5 * (self.upper(h) + self.lower(h))
    }
    fn halfw(&self, h: f64) -> f64 {
        0.5 * (self.upper(h) - self.lower(h))
    }
    fn upper_bmag(&self, h: f64) -> f64 {
        if h < 0.0 {
            self.lower(h) + self.br
        } else {
            self.binit(h)
        }
    }
    fn lower_bmag(&self, h: f64) -> f64 {
        if h > 0.0 {
            self.upper(h) - self.br
        } else {
            self.binit(h)
        }
    }
    /// H >= 0 where the half-width equals `bd` (the tip of the symmetric
    /// loop with translation bd). The half-width falls from Br at H=0.
    fn tip(&self, bd: f64) -> f64 {
        if bd >= self.halfw(0.0) {
            return 0.0;
        }
        let mut hi = self.hc.max(1e-12);
        let mut n = 0;
        while self.halfw(hi) > bd && n < 200 {
            hi *= 2.0;
            n += 1;
        }
        let mut lo = 0.0;
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if self.halfw(mid) > bd {
                lo = mid;
            } else {
                hi = mid;
            }
            if hi - lo <= 1e-12 * hi.abs().max(1e-30) {
                break;
            }
        }
        0.5 * (lo + hi)
    }
}

/// Magnetization state (committed at accepted time points).
#[derive(Debug, Clone, Copy)]
struct Mag {
    on_init: bool,
    /// +1 rising, -1 falling, 0 not moved yet.
    dir: i8,
    bd: f64,
    latched: bool,
    scale: f64,
    offset: f64,
    ho: f64,
    bd_turn: f64,
    hlast: f64,
    blast: f64,
}

impl Mag {
    fn virgin() -> Mag {
        Mag {
            on_init: true,
            dir: 0,
            bd: 0.0,
            latched: false,
            scale: 1.0,
            offset: 0.0,
            ho: 0.0,
            bd_turn: 0.0,
            hlast: 0.0,
            blast: 0.0,
        }
    }

    /// State after moving towards `h` (handles a reversal at the last point).
    fn advance(&self, c: &Core, h: f64) -> Mag {
        let mut s = *self;
        let dir: i8 = if h > s.hlast {
            1
        } else if h < s.hlast {
            -1
        } else {
            return s;
        };
        if s.dir != 0 && dir != s.dir {
            let (ht, bt) = (s.hlast, s.blast);
            // a symmetric loop exists for |Bd| up to the half-width at H=0
            // (Br); its branch may extend past the near tip (oracle)
            let hw = c.halfw(0.0);
            if dir > 0 {
                let bd = bt - c.lower(ht);
                if bd <= hw * (1.0 + 1e-9) {
                    s.bd = bd;
                    s.latched = false;
                } else {
                    s.bd_turn = c.upper(ht) - bt;
                    s.ho = c.tip(s.bd_turn).max(ht);
                    let (u0, u1) = (c.upper_bmag(ht), c.upper_bmag(s.ho));
                    let target = c.binit(s.ho);
                    s.scale = if (u1 - u0).abs() > 1e-300 {
                        (target - bt) / (u1 - u0)
                    } else {
                        1.0
                    };
                    s.offset = bt - s.scale * u0;
                    s.latched = true;
                }
            } else {
                let bd = c.upper(ht) - bt;
                if bd <= hw * (1.0 + 1e-9) {
                    s.bd = bd;
                    s.latched = false;
                } else {
                    s.bd_turn = bt - c.lower(ht);
                    s.ho = (-c.tip(s.bd_turn)).min(ht);
                    let (l0, l1) = (c.lower_bmag(ht), c.lower_bmag(s.ho));
                    let target = c.binit(s.ho);
                    s.scale = if (l1 - l0).abs() > 1e-300 {
                        (target - bt) / (l1 - l0)
                    } else {
                        1.0
                    };
                    s.offset = bt - s.scale * l0;
                    s.latched = true;
                }
            }
            s.on_init = false;
        }
        s.dir = dir;
        s
    }

    /// B on the current trajectory at `h` (no reversal); also returns
    /// whether the trajectory has joined the initial magnetization curve.
    fn b(&self, c: &Core, h: f64) -> (f64, bool) {
        if self.on_init || self.dir == 0 {
            return (c.binit(h), true);
        }
        if self.dir > 0 {
            if self.latched {
                if h < self.ho {
                    let v = self.scale * c.upper_bmag(h) + self.offset;
                    return (v.min(c.upper(h) - self.bd_turn), false);
                }
                return (c.binit(h), true);
            }
            // joins the initial magnetization curve at the far tip
            if h > 0.0 && self.bd >= c.halfw(h) {
                return (c.binit(h), true);
            }
            (c.lower(h) + self.bd, false)
        } else {
            if self.latched {
                if h > self.ho {
                    let v = self.scale * c.lower_bmag(h) + self.offset;
                    return (v.max(c.lower(h) + self.bd_turn), false);
                }
                return (c.binit(h), true);
            }
            if h < 0.0 && self.bd >= c.halfw(h) {
                return (c.binit(h), true);
            }
            (c.upper(h) - self.bd, false)
        }
    }

    /// B and dB/dH at `h` from this (committed) state.
    fn eval(&self, c: &Core, h: f64) -> (f64, f64, Mag) {
        let s = self.advance(c, h);
        let (b, init) = s.b(c, h);
        let mut s2 = s;
        if init {
            s2.on_init = true;
        }
        // slope along the trajectory in the direction of motion
        let dh = 1e-7 * (h.abs() + c.hc);
        let sgn = if s.dir < 0 { -1.0 } else { 1.0 };
        let (b2, _) = s.b(c, h + sgn * dh);
        let db = ((b2 - b) / (sgn * dh)).max(MU0);
        (b, db, s2)
    }
}

#[derive(Debug, Clone)]
struct ChanDev {
    name: String,
    a: usize,
    b: usize,
    br: usize,
    st: usize,
    core: Core,
    area: f64,
    lm: f64,
    lg: f64,
    turns: f64,
    rser: f64,
    mag: Mag,
    /// Tentative state at the last load.
    next: Mag,
    hkcl: [usize; 4],
    hbb: usize,
    /// dλ/di at the last load (AC).
    dl: f64,
}

impl ChanDev {
    /// Core field for the winding current `i` (gap: N·i = H·Lm + B·Lg/µ0).
    /// Returns (H, B, dB/dH, dH/di, state).
    fn solve(&self, i: f64) -> (f64, f64, f64, f64, Mag) {
        let ni = self.turns * i;
        if self.lg <= 0.0 {
            let h = ni / self.lm;
            let (b, db, s) = self.mag.eval(&self.core, h);
            return (h, b, db, self.turns / self.lm, s);
        }
        let g = |h: f64| {
            let (b, db, s) = self.mag.eval(&self.core, h);
            (
                h * self.lm + b * self.lg / MU0 - ni,
                self.lm + db * self.lg / MU0,
                b,
                db,
                s,
            )
        };
        // the residual increases with H: bracket, then safeguarded Newton
        let mut lo = self.mag.hlast;
        let mut hi = self.mag.hlast;
        let mut step = (ni.abs() / self.lm).max(self.core.hc).max(1e-9);
        let (r0, ..) = g(lo);
        if r0 > 0.0 {
            loop {
                lo -= step;
                step *= 2.0;
                if g(lo).0 <= 0.0 || step > 1e30 {
                    break;
                }
            }
        } else {
            loop {
                hi += step;
                step *= 2.0;
                if g(hi).0 >= 0.0 || step > 1e30 {
                    break;
                }
            }
        }
        let mut h = 0.5 * (lo + hi);
        for _ in 0..200 {
            let (r, dr, ..) = g(h);
            if r > 0.0 {
                hi = h;
            } else {
                lo = h;
            }
            let mut hn = h - r / dr;
            if !(hn > lo && hn < hi) {
                hn = 0.5 * (lo + hi);
            }
            if (hn - h).abs() <= 1e-13 * (h.abs() + self.core.hc) {
                h = hn;
                break;
            }
            h = hn;
        }
        let (_, dr, b, db, s) = g(h);
        (h, b, db, self.turns / dr, s)
    }
}

#[derive(Debug, Default)]
pub struct ChanGroup {
    devs: Vec<ChanDev>,
}

impl ChanGroup {
    pub fn add(&mut self, e: &Element, thev_induc: bool) -> Result<(), SimError> {
        let p = |k: &str| param(e, &[k]);
        let need = |k: &str| {
            p(k).ok_or_else(|| SimError::Setup(format!("{}: hysteretic core needs {k}=", e.name)))
        };
        let hc = need("hc")?;
        let bs = need("bs")?;
        let br = need("br")?;
        if hc <= 0.0 || bs <= 0.0 || br <= 0.0 || br >= bs {
            return Err(SimError::Setup(format!(
                "{}: need Hc > 0, Bs > 0 and 0 < Br < Bs",
                e.name
            )));
        }
        let lm = need("lm")?;
        if lm <= 0.0 {
            return Err(SimError::Setup(format!("{}: Lm must be positive", e.name)));
        }
        self.devs.push(ChanDev {
            name: e.name.clone(),
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            br: 0,
            st: 0,
            core: Core::new(hc, bs, br),
            area: need("a")?,
            lm,
            lg: p("lg").unwrap_or(0.0).max(0.0),
            turns: p("n").unwrap_or(1.0),
            rser: p("rser").unwrap_or(if thev_induc { 0.0 } else { 1e-3 }),
            mag: Mag::virgin(),
            next: Mag::virgin(),
            hkcl: [0; 4],
            hbb: 0,
            dl: 0.0,
        });
        Ok(())
    }
}

impl DeviceGroup for ChanGroup {
    fn kind(&self) -> &'static str {
        "L(core)"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.br = a.branch(format!("I({})", dev_display(&d.name)), Some(&d.name));
            d.st = a.states(2);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.hkcl = [
                m.entry(d.a, d.br),
                m.entry(d.b, d.br),
                m.entry(d.br, d.a),
                m.entry(d.br, d.b),
            ];
            d.hbb = m.entry(d.br, d.br);
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &mut self.devs {
            c.add(d.hkcl[0], 1.0);
            c.add(d.hkcl[1], -1.0);
            c.add(d.hkcl[2], 1.0);
            c.add(d.hkcl[3], -1.0);
            c.add(d.hbb, -d.rser);
            let i = c.x[d.br];
            if !c.is_tran() {
                // the operating point magnetizes the virgin core
                d.mag = Mag::virgin();
            }
            let (h, b, db, dhdi, s) = d.solve(i);
            d.next = s;
            if !c.is_tran() {
                d.mag = s;
                d.mag.hlast = h;
                d.mag.blast = b;
            }
            let nab = d.turns * d.area;
            d.dl = nab * db * dhdi;
            c.st.s[0][d.st] = nab * b;
            let ag0 = c.integrate(d.st);
            if ag0 == 0.0 {
                continue; // short at DC (plus Rser)
            }
            // V(a,b) - Rser*i - dλ/dt = 0, dλ/dt linearized in i
            let v = c.st.s[0][d.st + 1];
            let r = ag0 * d.dl;
            c.add(d.hbb, -r);
            c.rhs[d.br] += v - r * i;
        }
    }
    fn accept(&mut self, x: &[f64], _st: &States, _time: f64) {
        for d in &mut self.devs {
            let (h, b, _, _, s) = d.solve(x[d.br]);
            let mut s = s;
            if h != s.hlast {
                s.hlast = h;
                s.blast = b;
            }
            d.mag = s;
        }
    }
    fn init_uic(&mut self, x: &[f64], st: &mut States) {
        for d in &mut self.devs {
            d.mag = Mag::virgin();
            let (_, b, ..) = d.solve(x[d.br]);
            st.s[0][d.st] = d.turns * d.area * b;
            st.s[0][d.st + 1] = 0.0;
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        self.devs
            .iter()
            .map(|d| c.charge_step(d.st))
            .fold(f64::INFINITY, f64::min)
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            c.add_re(d.hkcl[0], 1.0);
            c.add_re(d.hkcl[1], -1.0);
            c.add_re(d.hkcl[2], 1.0);
            c.add_re(d.hkcl[3], -1.0);
            c.add(d.hbb, Complex64::new(-d.rser, -c.omega * d.dl));
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            out.push(OutVar {
                name: format!("I({})", dev_display(&d.name)),
                kind: VarKind::DeviceCurrent,
            });
            // LTspice saves the flux linkage N·A·B of a hysteretic core
            out.push(OutVar {
                name: format!("{}:flux", dev_display(&d.name)),
                kind: VarKind::Voltage,
            });
        }
    }
    fn eval_outputs(&self, x: &[f64], st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            out.push(x[d.br]);
            out.push(st.s[0][d.st]);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            out.push(x[d.br]);
            out.push(x[d.br] * d.dl);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn major_loop_and_minor_loops_match_oracle() {
        let c = Core::new(16.0, 0.44, 0.10);
        let mut m = Mag::virgin();
        let go = |m: &mut Mag, h: f64| {
            let (b, _, s) = m.eval(&c, h);
            *m = s;
            m.hlast = h;
            m.blast = b;
            b
        };
        // virgin rise to 101.01 follows Binit, then down: Upper - halfwidth
        let mut b = 0.0;
        for k in 1..=100 {
            b = go(&mut m, 101.0101 * k as f64 / 100.0);
        }
        assert!((b - c.binit(101.0101)).abs() < 1e-12);
        let mut h = 101.0101;
        while h > 20.2 {
            h -= 1.0;
            b = go(&mut m, h);
        }
        // oracle: B - Upper(H) = -0.016013 on this branch
        assert!(
            (b - c.upper(h) + 0.016013).abs() < 2e-4,
            "{}",
            b - c.upper(h)
        );
        // down to -10.1 and back up: the affine (latched) branch
        let mut m2 = m;
        let mut hh = h;
        while hh > -10.10101 {
            hh = (hh - 1.0).max(-10.10101);
            go(&mut m2, hh);
        }
        let b9 = {
            let mut m3 = m2;
            let mut x = hh;
            let mut bb = 0.0;
            while x < 28.9091 {
                x = (x + 0.5).min(28.9091);
                bb = go(&mut m3, x);
            }
            bb
        };
        assert!((b9 - 0.172095).abs() < 3e-3, "{b9}");
    }
}
