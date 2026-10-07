//! Hysteretic-core inductor (`L n1 n2 Hc= Bs= Br= A= Lm= Lg= N=`): the
//! Chan model (J. H. Chan, A. Vladimirescu, X.-C. Gao, P. Liebmann,
//! J. Valainis, "Nonlinear transformer model for circuit simulation", IEEE
//! TCAD 10(4), 1991) with the minor-loop construction of US patent
//! 7,502,723, as specified in re/docs/spec/models.md §11.1 and confirmed
//! black-box on LTspice (re/docs/spec/answers.md, "Hysteretic core").
//!
//! Major loop (B in tesla, H in A-turns/m):
//!
//! ```text
//! Upper(H) = Bs (H+Hc)/(|H+Hc| + Hc (Bs/Br-1)) + mu0 H     (descending)
//! Lower(H) = Bs (H-Hc)/(|H-Hc| + Hc (Bs/Br-1)) + mu0 H     (ascending)
//! Binit(H) = (Upper(H) + Lower(H))/2                        (virgin curve)
//! ```
//!
//! A symmetric minor loop is the major loop translated vertically by `Bd`
//! (`Lower + Bd` rising, `Upper - Bd` falling); its tips lie on `Binit`,
//! beyond which the trajectory follows `Binit`. A turning point that no
//! symmetric loop passes through starts an "asymmetric" branch: an affine
//! map of a basis curve that runs from the turning point to the tip of the
//! loop it came from, bounded by that loop's branch.
//!
//! With a gap the core field obeys `N I = H Lm + B Lg / mu0`; the flux
//! linkage is `N A B`.

use num_complex::Complex64;
use tspice_netlist::circuit::Element;
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, OutVar, States, TruncCtx, UnknownAlloc, dev_display,
};

const MU0: f64 = 4e-7 * std::f64::consts::PI;

/// Core material (major loop).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Core {
    pub hc: f64,
    pub bs: f64,
    pub br: f64,
}

/// The branch a trajectory is on.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Branch {
    /// Initial magnetization curve (no reversal yet).
    Init,
    /// Major loop translated by `bd`.
    Sym { bd: f64 },
    /// Asymmetric branch: `scale * basis(H) + off`, bounded by the branch
    /// of the loop (offset `bd`) it came from, joining `Binit` at `ho`.
    Latched {
        bd: f64,
        scale: f64,
        off: f64,
        ho: f64,
    },
}

/// Committed magnetic history.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hyst {
    h: f64,
    b: f64,
    /// +1 rising, -1 falling, 0 no motion yet.
    dir: i8,
    branch: Branch,
}

impl Default for Hyst {
    fn default() -> Self {
        Hyst {
            h: 0.0,
            b: 0.0,
            dir: 0,
            branch: Branch::Init,
        }
    }
}

impl Core {
    fn k(&self) -> f64 {
        self.hc * (self.bs / self.br - 1.0)
    }
    /// `Bs u/(|u| + k) + mu0 H` and its derivative.
    fn curve(&self, h: f64, u: f64) -> (f64, f64) {
        let k = self.k();
        let d = u.abs() + k;
        (self.bs * u / d + MU0 * h, self.bs * k / (d * d) + MU0)
    }
    pub fn upper(&self, h: f64) -> (f64, f64) {
        self.curve(h, h + self.hc)
    }
    pub fn lower(&self, h: f64) -> (f64, f64) {
        self.curve(h, h - self.hc)
    }
    pub fn init(&self, h: f64) -> (f64, f64) {
        let (u, du) = self.upper(h);
        let (l, dl) = self.lower(h);
        (0.5 * (u + l), 0.5 * (du + dl))
    }
    /// Basis of rising asymmetric branches.
    fn ubm(&self, h: f64) -> (f64, f64) {
        if h < 0.0 {
            let (l, dl) = self.lower(h);
            (l + self.br, dl)
        } else {
            self.init(h)
        }
    }
    /// Basis of falling asymmetric branches.
    fn lbm(&self, h: f64) -> (f64, f64) {
        if h > 0.0 {
            let (u, du) = self.upper(h);
            (u - self.br, du)
        } else {
            self.init(h)
        }
    }
    /// Half-width (Upper - Lower)/2 at `h`; even in `h`, decreasing in |h|.
    fn half_width(&self, h: f64) -> f64 {
        0.5 * (self.upper(h).0 - self.lower(h).0)
    }
    /// |H| of the tip of the symmetric loop with offset `bd`.
    fn tip(&self, bd: f64) -> f64 {
        if bd >= self.br {
            return 0.0;
        }
        if bd <= 0.0 {
            return f64::INFINITY;
        }
        let mut hi = self.hc.max(1e-30);
        let mut n = 0;
        while self.half_width(hi) > bd {
            hi *= 2.0;
            n += 1;
            if n > 200 {
                return f64::INFINITY;
            }
        }
        let mut lo = 0.0;
        for _ in 0..200 {
            let m = 0.5 * (lo + hi);
            if self.half_width(m) > bd {
                lo = m;
            } else {
                hi = m;
            }
            if hi - lo <= 1e-15 * hi {
                break;
            }
        }
        0.5 * (lo + hi)
    }

    /// Offset of the loop a branch belongs to.
    fn bd_of(&self, br: Branch) -> f64 {
        match br {
            Branch::Init => self.br,
            Branch::Sym { bd } | Branch::Latched { bd, .. } => bd,
        }
    }

    /// New branch after a reversal at (hr, bt) into direction `dir`.
    fn reverse(&self, from: Branch, dir: i8, hr: f64, bt: f64) -> Branch {
        // A symmetric loop through the turning point exists when its offset
        // is at most Br (the offset of the degenerate loop at the origin).
        let eps = 1e-12 * self.bs;
        let cur = self.bd_of(from);
        if dir > 0 {
            let bd = bt - self.lower(hr).0;
            if bd <= self.br + eps {
                return Branch::Sym { bd: bd.max(0.0) };
            }
            let ho = self.tip(cur);
            let (bo, _) = self.init(ho);
            let (u0, _) = self.ubm(hr);
            let (bscale, off) = if ho.is_finite() && ho > hr {
                let (u1, _) = self.ubm(ho);
                let s = (bo - bt) / (u1 - u0);
                (s, bt - s * u0)
            } else {
                (1.0, bt - u0)
            };
            Branch::Latched {
                bd: cur,
                scale: bscale,
                off,
                ho,
            }
        } else {
            let bd = self.upper(hr).0 - bt;
            if bd <= self.br + eps {
                return Branch::Sym { bd: bd.max(0.0) };
            }
            let ho = -self.tip(cur);
            let (bo, _) = self.init(ho);
            let (l0, _) = self.lbm(hr);
            let (bscale, off) = if ho.is_finite() && ho < hr {
                let (l1, _) = self.lbm(ho);
                let s = (bo - bt) / (l1 - l0);
                (s, bt - s * l0)
            } else {
                (1.0, bt - l0)
            };
            Branch::Latched {
                bd: cur,
                scale: bscale,
                off,
                ho,
            }
        }
    }

    /// B(H) and dB/dH on a branch moving in direction `dir`.
    fn on_branch(&self, br: Branch, dir: i8, h: f64) -> (f64, f64) {
        match br {
            Branch::Init => self.init(h),
            Branch::Sym { bd } => {
                if dir >= 0 {
                    let (l, dl) = self.lower(h);
                    let b = (l + bd, dl);
                    if h >= 0.0 {
                        let bi = self.init(h);
                        if b.0 > bi.0 {
                            return bi;
                        }
                    }
                    b
                } else {
                    let (u, du) = self.upper(h);
                    let b = (u - bd, du);
                    if h <= 0.0 {
                        let bi = self.init(h);
                        if b.0 < bi.0 {
                            return bi;
                        }
                    }
                    b
                }
            }
            Branch::Latched { bd, scale, off, ho } => {
                if dir >= 0 {
                    if h >= ho {
                        return self.init(h);
                    }
                    let (m, dm) = self.ubm(h);
                    let a = (scale * m + off, scale * dm);
                    let (u, du) = self.upper(h);
                    let lim = (u - bd, du);
                    if a.0 <= lim.0 { a } else { lim }
                } else {
                    if h <= ho {
                        return self.init(h);
                    }
                    let (m, dm) = self.lbm(h);
                    let a = (scale * m + off, scale * dm);
                    let (l, dl) = self.lower(h);
                    let lim = (l + bd, dl);
                    if a.0 >= lim.0 { a } else { lim }
                }
            }
        }
    }

    /// B and dB/dH at `h` given the committed history, plus the history
    /// that results if this point is accepted.
    pub fn eval(&self, st: &Hyst, h: f64) -> (f64, f64, Hyst) {
        if h == st.h && st.dir != 0 {
            let (_, d) = self.on_branch(st.branch, st.dir, h);
            return (st.b, d, *st);
        }
        let dir: i8 = if h > st.h {
            1
        } else if h < st.h {
            -1
        } else {
            0
        };
        let branch = if st.dir == 0 || dir == 0 || dir == st.dir {
            st.branch
        } else {
            self.reverse(st.branch, dir, st.h, st.b)
        };
        let (b, db) = self.on_branch(branch, dir, h);
        let nd = if dir == 0 { st.dir } else { dir };
        (
            b,
            db,
            Hyst {
                h,
                b,
                dir: nd,
                branch,
            },
        )
    }
}

/// Core with geometry.
#[derive(Debug, Clone, Copy)]
pub struct Geometry {
    pub core: Core,
    pub area: f64,
    pub lm: f64,
    pub lg: f64,
    pub turns: f64,
}

impl Geometry {
    /// Solve `N I = H Lm + B(H) Lg/mu0` for H; returns (flux linkage,
    /// d(flux)/dI, history if accepted).
    pub fn flux(&self, st: &Hyst, i: f64) -> (f64, f64, Hyst) {
        let ni = self.turns * i;
        let g = self.lg / MU0;
        let f = |h: f64| {
            let (b, db, s) = self.core.eval(st, h);
            (h * self.lm + b * g - ni, self.lm + db * g, b, db, s)
        };
        let finish = |b: f64, db: f64, s: Hyst| {
            let dh_di = self.turns / (self.lm + g * db);
            let na = self.turns * self.area;
            (na * b, na * db * dh_di, s)
        };
        if g == 0.0 {
            let (b, db, s) = self.core.eval(st, ni / self.lm);
            return finish(b, db, s);
        }
        // bracket around the last H (F is increasing in H)
        let mut h0 = st.h;
        let (f0, ..) = f(h0);
        if f0 == 0.0 {
            let (_, _, b, db, s) = f(h0);
            return finish(b, db, s);
        }
        let mut step = (f0.abs() / self.lm).max(self.core.hc * 1e-6).max(1e-12);
        let mut h1 = h0 - f0.signum() * step;
        let mut n = 0;
        while f(h1).0.signum() == f0.signum() && n < 200 {
            h0 = h1;
            step *= 2.0;
            h1 = h0 - f0.signum() * step;
            n += 1;
        }
        let (mut lo, mut hi) = if h0 < h1 { (h0, h1) } else { (h1, h0) };
        let mut h = 0.5 * (lo + hi);
        for _ in 0..200 {
            let (fv, dfv, ..) = f(h);
            if fv == 0.0 {
                break;
            }
            if fv > 0.0 {
                hi = h;
            } else {
                lo = h;
            }
            let mut hn = h - fv / dfv;
            if !(hn > lo && hn < hi) {
                hn = 0.5 * (lo + hi);
            }
            if (hn - h).abs() <= 1e-14 * h.abs().max(self.core.hc) || hi - lo <= 1e-15 * hi.abs() {
                h = hn;
                break;
            }
            h = hn;
        }
        let (_, _, b, db, s) = f(h);
        finish(b, db, s)
    }
}

#[derive(Debug, Clone)]
struct ChanDev {
    name: String,
    a: usize,
    b: usize,
    geo: Geometry,
    rser: f64,
    gpar: f64,
    cpar: f64,
    br: usize,
    st: usize,
    qpar: usize,
    hkcl: [usize; 4],
    hbb: usize,
    hab: [usize; 4],
    hyst: Hyst,
    // linearization at the last load
    flux: f64,
    dflux: f64,
    prev: Option<(f64, f64, f64)>,
    /// Current and flux of the last accepted time point.
    accepted: Option<(f64, f64)>,
}

#[derive(Debug, Default)]
pub struct ChanGroup {
    devs: Vec<ChanDev>,
    dc_mode: bool,
}

/// True if the element is a hysteretic-core inductor.
pub fn is_chan(e: &Element) -> bool {
    ["hc", "bs", "br"].iter().any(|k| e.params.contains_key(*k))
}

impl ChanGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        let need = |k: &str, what: &str| -> Result<f64, SimError> {
            match param(e, &[k]) {
                Some(v) if v != 0.0 => Ok(v),
                _ => Err(SimError::Setup(format!(
                    "{}: Missing(or zero) {what} for non-linear inductor.",
                    e.name
                ))),
            }
        };
        let hc = need("hc", "coercive force")?;
        let bs = need("bs", "saturation flux density")?;
        let br = need("br", "remnant flux density")?;
        if !(hc > 0.0 && bs > 0.0 && br > 0.0 && br < bs) {
            return Err(SimError::Setup(format!(
                "{}: hysteretic core needs Hc > 0 and 0 < Br < Bs",
                e.name
            )));
        }
        let area = need("a", "cross sectional area")?;
        let lm = need("lm", "length of magnetic of core")?;
        let turns = need("n", "number of turns")?;
        let lg = param(e, &["lg"]).unwrap_or(0.0).max(0.0);
        let rpar = param(e, &["rpar"]);
        self.devs.push(ChanDev {
            name: e.name.clone(),
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            geo: Geometry {
                core: Core { hc, bs, br },
                area,
                lm,
                lg,
                turns,
            },
            // no default series resistance (oracle: V = dflux/dt exactly)
            rser: param(e, &["rser"]).unwrap_or(0.0),
            gpar: rpar.filter(|r| *r != 0.0).map(|r| 1.0 / r).unwrap_or(0.0),
            cpar: param(e, &["cpar"]).unwrap_or(0.0),
            br: 0,
            st: 0,
            qpar: 0,
            hkcl: [0; 4],
            hbb: 0,
            hab: [0; 4],
            hyst: Hyst::default(),
            flux: 0.0,
            dflux: 0.0,
            prev: None,
            accepted: None,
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
            if d.cpar != 0.0 {
                d.qpar = a.states(2);
            }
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
            d.hab = m.conductance(d.a, d.b);
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        self.dc_mode = !c.is_tran();
        for d in &mut self.devs {
            c.add(d.hkcl[0], 1.0);
            c.add(d.hkcl[1], -1.0);
            c.add(d.hkcl[2], 1.0);
            c.add(d.hkcl[3], -1.0);
            c.add(d.hbb, -d.rser);
            let i = c.x[d.br];
            let (mut flux, dflux, _) = d.geo.flux(&d.hyst, i);
            // an unchanged current (to round-off) keeps the accepted flux
            // exactly (the branch formulas of the new hysteresis state can
            // differ from it by round-off, which trap turns into a ringing V)
            if let Some((ia, fa)) = d.accepted
                && (ia - i).abs() <= 1e-13 * i.abs()
            {
                flux = fa;
            }
            d.flux = flux;
            d.dflux = dflux;
            let miss = match d.prev {
                Some((f0, g0, i0)) => (f0 + g0 * (i - i0) - flux).abs(),
                None => 0.0,
            };
            d.prev = Some((flux, dflux, i));
            c.st.s[0][d.st] = flux;
            let ag0 = c.integrate(d.st);
            if d.gpar != 0.0 {
                c.stamp_g(&d.hab, d.gpar);
            }
            if d.cpar != 0.0 {
                let vab = c.x[d.a] - c.x[d.b];
                c.st.s[0][d.qpar] = d.cpar * vab;
                let a0 = c.integrate(d.qpar);
                if a0 != 0.0 {
                    let geq = a0 * d.cpar;
                    let ceq = c.st.s[0][d.qpar + 1] - geq * vab;
                    c.stamp_g(&d.hab, geq);
                    c.stamp_i(d.a, d.b, ceq);
                }
            }
            if ag0 == 0.0 {
                continue; // short at DC (plus Rser)
            }
            let v = c.st.s[0][d.st + 1];
            if ag0 * miss > c.p.reltol * v.abs() + c.p.vntol {
                c.noncon += 1;
            }
            let r = ag0 * dflux;
            c.add(d.hbb, -r);
            c.rhs[d.br] += v - r * i;
        }
    }
    fn accept(&mut self, x: &[f64], _st: &States, _time: f64) {
        for d in &mut self.devs {
            let (_, _, s) = d.geo.flux(&d.hyst, x[d.br]);
            d.accepted = Some((x[d.br], d.flux));
            d.hyst = s;
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            c.add_re(d.hkcl[0], 1.0);
            c.add_re(d.hkcl[1], -1.0);
            c.add_re(d.hkcl[2], 1.0);
            c.add_re(d.hkcl[3], -1.0);
            c.add(d.hbb, -Complex64::new(d.rser, c.omega * d.dflux));
            if d.gpar != 0.0 {
                c.stamp_g(&d.hab, d.gpar);
            }
            if d.cpar != 0.0 {
                c.stamp_c(&d.hab, d.cpar);
            }
        }
    }
    fn init_uic(&mut self, x: &[f64], st: &mut States) {
        for d in &mut self.devs {
            let (f, _, _) = d.geo.flux(&d.hyst, x[d.br]);
            st.s[0][d.st] = f;
            st.s[0][d.st + 1] = 0.0;
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            dt = dt.min(c.charge_step(d.st));
            if d.cpar != 0.0 {
                dt = dt.min(c.charge_step(d.qpar));
            }
        }
        dt
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            out.push(OutVar {
                name: format!("I({})", dev_display(&d.name)),
                kind: VarKind::DeviceCurrent,
            });
            out.push(OutVar {
                name: format!("{}:flux", dev_display(&d.name)),
                kind: VarKind::Voltage,
            });
        }
    }
    fn eval_outputs(&self, x: &[f64], st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let mut i = x[d.br] + d.gpar * (x[d.a] - x[d.b]);
            if d.cpar != 0.0 {
                i += st.s[0][d.qpar + 1];
            }
            out.push(i);
            // LTspice reports the flux of a nonlinear inductor as 0 at the
            // operating point (and the t = 0 point of a transient)
            out.push(if self.dc_mode { 0.0 } else { st.s[0][d.st] });
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], omega: f64, out: &mut Vec<Complex64>) {
        let j = Complex64::new(0.0, omega);
        for d in &self.devs {
            out.push(x[d.br] + (x[d.a] - x[d.b]) * (j * d.cpar + d.gpar));
            out.push(x[d.br] * d.dflux);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORE: Core = Core {
        hc: 16.0,
        bs: 0.44,
        br: 0.10,
    };

    fn walk(path: &[f64], steps: usize) -> Vec<(f64, f64)> {
        let mut st = Hyst::default();
        let mut out = Vec::new();
        let mut h0 = 0.0;
        for &h1 in path {
            for k in 1..=steps {
                let h = h0 + (h1 - h0) * k as f64 / steps as f64;
                let (b, _, s) = CORE.eval(&st, h);
                st = s;
                out.push((h, b));
            }
            h0 = h1;
        }
        out
    }

    fn at(v: &[(f64, f64)], from: usize, h: f64) -> f64 {
        v[from..]
            .iter()
            .find(|p| (p.0 - h).abs() < 1e-9)
            .map(|p| p.1)
            .unwrap()
    }

    #[test]
    fn major_loop_points() {
        // Upper(0) = Br, Lower(Hc) = mu0 Hc, Binit(0) = 0
        assert!((CORE.upper(0.0).0 - 0.1).abs() < 1e-15);
        assert!((CORE.lower(16.0).0 - MU0 * 16.0).abs() < 1e-15);
        assert_eq!(CORE.init(0.0).0, 0.0);
    }

    // Values read from LTspice 26.1.1 (scratch circuit `c2`, gapless core
    // with A = N = Lm = 1 so flux = B and I = H).
    #[test]
    fn virgin_and_symmetric_loop() {
        let v = walk(&[100.0, -100.0], 1000);
        // virgin curve
        assert!((at(&v, 0, 55.8) - CORE.init(55.8).0).abs() < 1e-12);
        // falling from the tip at 100: Upper - Bd, Bd = 0.016239
        let b = at(&v, 1000, -10.6);
        assert!((b - 0.023480).abs() < 2e-6, "{b}");
    }

    #[test]
    fn asymmetric_rising_branch() {
        let v = walk(&[100.0, -100.0, 100.0, 0.0, -5.0, 30.0], 7000);
        let n = 7000 * 5;
        // oracle: H=10.715 -> B=0.113474, H=19.115 -> B=0.146847
        let b = at(&v, n, 10.715);
        assert!((b - 0.113474).abs() < 1e-5, "{b}");
        let b = at(&v, n, 19.115);
        assert!((b - 0.146847).abs() < 1e-5, "{b}");
    }

    #[test]
    fn gap_solution_matches_virgin_curve() {
        let g = Geometry {
            core: CORE,
            area: 0.0000251,
            lm: 0.0198,
            lg: 0.0006858,
            turns: 1000.0,
        };
        let (f, df, _) = g.flux(&Hyst::default(), 0.05053088882344852);
        // oracle (gapped sine, first quarter): 2.3077308394394342e-3
        assert!((f - 2.3077308394394342e-3).abs() < 1e-12, "{f}");
        assert!(df > 0.0);
    }
}
