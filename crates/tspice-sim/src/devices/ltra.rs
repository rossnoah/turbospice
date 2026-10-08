//! Lossy transmission line `O a1 b1 a2 b2 model` (model type `LTRA`,
//! re/docs/spec/elements.md §14, models.md §9.1): single conductor with
//! per-unit-length R, L, G, C and length `Len`, the cases of the SPICE3 LTRA
//! (Roychowdhury and Pederson, "Efficient transient simulation of lossy
//! interconnect", DAC 1991): RLC, RC, LC (lossless) and RG. Other
//! combinations are rejected like LTspice ("Nonzero G (except RG) line not
//! supported yet").
//!
//! Port relations (currents into the ports, `*` = convolution):
//!
//! ```text
//! i1 = Yc * v1 - (Yc e^-gl) * v2 - (e^-gl) * i2
//! i2 = Yc * v2 - (Yc e^-gl) * v1 - (e^-gl) * i1
//! ```
//!
//! with `Yc = sqrt((G+sC)/(R+sL))` and `gl = Len sqrt((R+sL)(G+sC))`. Port
//! waveforms are piecewise linear between time points, so each convolution
//! is a sum over history segments of `slope * (Rf(t-tk) - Rf(t-tk+1))`,
//! `Rf` the ramp response of the transfer function (the "twice-integrated
//! impulse response" of SPICE3 LTRA). Ramp responses:
//!
//! * RLC (`a = R/2L`, `T = Len sqrt(LC)`, `Y0 = sqrt(C/L)`, `u = sqrt(t^2-T^2)`):
//!   `Yc`: `Y0 t e^-at (I0(at) + I1(at))` (closed form);
//!   `e^-gl` and `Yc e^-gl`: integrals of the step responses
//!   `e^-aT + int_T^t aT e^-ax I1(a u)/u dx` and `Y0 e^-at I0(a u)` (t > T),
//!   tabulated numerically;
//! * RC (`k = Len sqrt(RC)`): `sqrt(C/R) 2 sqrt(t/pi)`,
//!   `(t + k^2/2) erfc(k/2sqrt t) - k sqrt(t/pi) e^(-k^2/4t)` and
//!   `sqrt(C/R) (2 sqrt(t/pi) e^(-k^2/4t) - k erfc(k/2sqrt t))`;
//! * LC: `Y0 t`, `(t-T)+`, `Y0 (t-T)+`; RG: algebraic.
//!
//! DC and AC use the two-port chain matrix `[cosh gl, Zc sinh gl; sinh gl/Zc, cosh gl]`.
//! The time step is limited to the delay `T` (as LTspice without `NoStepLimit`).

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, mflag, mp};
use crate::SimError;
use crate::ctx::{AcCtx, LoadCtx, MatrixAlloc, OutVar, States, UnknownAlloc, dev_display};

// ------------------------------------------------------------ special functions

/// `e^-x I0(x)` and `e^-x I1(x)` for x >= 0.
pub fn bessel_i01e(x: f64) -> (f64, f64) {
    let x = x.abs();
    if x < 20.0 {
        // power series
        let q = x * x / 4.0;
        let (mut t0, mut s0) = (1.0f64, 1.0f64);
        let (mut t1, mut s1) = (x / 2.0, x / 2.0);
        let mut k = 1.0;
        loop {
            t0 *= q / (k * k);
            t1 *= q / (k * (k + 1.0));
            s0 += t0;
            s1 += t1;
            if t0 < 1e-17 * s0 && t1 < 1e-17 * s1.max(1e-300) {
                break;
            }
            k += 1.0;
            if k > 500.0 {
                break;
            }
        }
        let e = (-x).exp();
        (s0 * e, s1 * e)
    } else {
        // asymptotic expansion
        let f = |nu: f64| {
            let mu = 4.0 * nu * nu;
            let mut term = 1.0f64;
            let mut sum = 1.0f64;
            for k in 1..40 {
                let kf = k as f64;
                let next = -term * (mu - (2.0 * kf - 1.0).powi(2)) / (kf * 8.0 * x);
                if next.abs() > term.abs() {
                    break;
                }
                term = next;
                sum += term;
                if term.abs() < 1e-17 * sum.abs() {
                    break;
                }
            }
            sum / (2.0 * std::f64::consts::PI * x).sqrt()
        };
        (f(0.0), f(1.0))
    }
}

/// Complementary error function (relative accuracy ~1e-14).
pub fn erfc(x: f64) -> f64 {
    if x < 0.0 {
        return 2.0 - erfc(-x);
    }
    if x < 3.0 {
        // erf(x) = 2x/sqrt(pi) e^-x^2 sum (2x^2)^n / (1*3*...*(2n+1))
        let x2 = x * x;
        let mut term = 1.0f64;
        let mut sum = 1.0f64;
        let mut n = 0.0;
        loop {
            n += 1.0;
            term *= 2.0 * x2 / (2.0 * n + 1.0);
            sum += term;
            if term < 1e-17 * sum {
                break;
            }
        }
        1.0 - 2.0 * x / std::f64::consts::PI.sqrt() * (-x2).exp() * sum
    } else {
        // continued fraction (modified Lentz)
        let tiny = 1e-300;
        let mut f = x;
        let mut c = x;
        let mut d = 0.0f64;
        for n in 1..300 {
            let a = n as f64 / 2.0;
            d = x + a * d;
            if d.abs() < tiny {
                d = tiny;
            }
            c = x + a / c;
            if c.abs() < tiny {
                c = tiny;
            }
            d = 1.0 / d;
            let delta = c * d;
            f *= delta;
            if (delta - 1.0).abs() < 1e-16 {
                break;
            }
        }
        (-x * x).exp() / (std::f64::consts::PI.sqrt() * f)
    }
}

// ------------------------------------------------------------ kernels

/// Line type.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Rlc,
    Rc,
    Lc,
    Rg,
}

/// Tabulated ramp response of a delayed kernel (zero below `t0`): values
/// `r` and slopes `s` (the step response) at increasing times `t`.
#[derive(Debug, Clone, Default)]
struct Table {
    t: Vec<f64>,
    r: Vec<f64>,
    s: Vec<f64>,
}

impl Table {
    /// Build from the smooth impulse response `h` on (t0, tmax] plus a step
    /// of height `s0` at `t0` (delta part).
    fn build(t0: f64, tmax: f64, scale: f64, s0: f64, h: &dyn Fn(f64) -> f64) -> Table {
        let mut tab = Table {
            t: vec![t0],
            r: vec![0.0],
            s: vec![s0],
        };
        let mut dt = scale / 400.0;
        let mut t = t0;
        let (mut r, mut s) = (0.0f64, s0);
        // 4-point Gauss-Legendre on each interval for S = int h and
        // R = int S (S integrated by the same rule on its own expansion)
        let gx = [
            -0.861_136_311_594_052_6,
            -0.339_981_043_584_856_3,
            0.339_981_043_584_856_3,
            0.861_136_311_594_052_6,
        ];
        let gw = [
            0.347_854_845_137_453_9,
            0.652_145_154_862_546_1,
            0.652_145_154_862_546_1,
            0.347_854_845_137_453_9,
        ];
        while t < tmax {
            let t1 = t + dt;
            let hw = 0.5 * (t1 - t);
            let mid = 0.5 * (t1 + t);
            // S(t1) = S(t) + int_t^t1 h; R(t1) = R(t) + S(t) dt + int_t^t1 (t1 - x) h(x) dx
            let (mut ih, mut ixh) = (0.0, 0.0);
            for k in 0..4 {
                let x = mid + hw * gx[k];
                let hv = h(x);
                ih += gw[k] * hv;
                ixh += gw[k] * (t1 - x) * hv;
            }
            ih *= hw;
            ixh *= hw;
            r += s * (t1 - t) + ixh;
            s += ih;
            t = t1;
            tab.t.push(t);
            tab.r.push(r);
            tab.s.push(s);
            dt *= 1.03;
            if t - t0 > 0.0 {
                dt = dt.min((t - t0).max(scale) * 0.05);
            }
        }
        tab
    }

    fn eval(&self, t: f64) -> f64 {
        let n = self.t.len();
        if n == 0 || t <= self.t[0] {
            return 0.0;
        }
        if t >= self.t[n - 1] {
            // linear continuation with the final step response
            return self.r[n - 1] + self.s[n - 1] * (t - self.t[n - 1]);
        }
        let k = self.t.partition_point(|x| *x <= t);
        let (t0, t1) = (self.t[k - 1], self.t[k]);
        let hh = t1 - t0;
        let u = (t - t0) / hh;
        // cubic Hermite with derivatives = step response
        let (y0, y1, m0, m1) = (self.r[k - 1], self.r[k], self.s[k - 1] * hh, self.s[k] * hh);
        let u2 = u * u;
        let u3 = u2 * u;
        (2.0 * u3 - 3.0 * u2 + 1.0) * y0
            + (u3 - 2.0 * u2 + u) * m0
            + (-2.0 * u3 + 3.0 * u2) * y1
            + (u3 - u2) * m1
    }
}

/// Ramp responses of `Yc`, `e^-gl` and `Yc e^-gl`, and their DC gains.
#[derive(Debug, Clone)]
struct Kernels {
    kind: Kind,
    y0: f64,
    alpha: f64,
    td: f64,
    /// RC: k = Len sqrt(RC), sqrt(C/R)
    k: f64,
    yrc: f64,
    e_tab: Table,
    ye_tab: Table,
}

impl Kernels {
    fn ramp_y(&self, t: f64) -> f64 {
        if t <= 0.0 {
            return 0.0;
        }
        match self.kind {
            Kind::Rlc => {
                let x = self.alpha * t;
                let (i0, i1) = bessel_i01e(x);
                self.y0 * t * (i0 + i1)
            }
            Kind::Lc => self.y0 * t,
            Kind::Rc => self.yrc * 2.0 * (t / std::f64::consts::PI).sqrt(),
            Kind::Rg => 0.0,
        }
    }
    fn ramp_e(&self, t: f64) -> f64 {
        match self.kind {
            Kind::Rlc => self.e_tab.eval(t),
            Kind::Lc => (t - self.td).max(0.0),
            Kind::Rc => {
                if t <= 0.0 {
                    return 0.0;
                }
                let z = self.k / (2.0 * t.sqrt());
                (t + self.k * self.k / 2.0) * erfc(z)
                    - self.k * (t / std::f64::consts::PI).sqrt() * (-z * z).exp()
            }
            Kind::Rg => 0.0,
        }
    }
    fn ramp_ye(&self, t: f64) -> f64 {
        match self.kind {
            Kind::Rlc => self.ye_tab.eval(t),
            Kind::Lc => self.y0 * (t - self.td).max(0.0),
            Kind::Rc => {
                if t <= 0.0 {
                    return 0.0;
                }
                let z = self.k / (2.0 * t.sqrt());
                self.yrc
                    * (2.0 * (t / std::f64::consts::PI).sqrt() * (-z * z).exp() - self.k * erfc(z))
            }
            Kind::Rg => 0.0,
        }
    }
    /// DC gains (Yc(0), E(0), YcE(0)).
    fn dc(&self) -> (f64, f64, f64) {
        match self.kind {
            Kind::Lc => (self.y0, 1.0, self.y0),
            _ => (0.0, 1.0, 0.0),
        }
    }
}

/// Old history is merged into blocks of at most this fraction of their age.
const OLD_BLOCK: f64 = 0.005;

// ------------------------------------------------------------ device

#[derive(Debug, Clone)]
struct Ltra {
    name: String,
    n: [usize; 4],
    r: f64,
    l: f64,
    g: f64,
    c: f64,
    len: f64,
    no_step_limit: bool,
    /// Y element (KSPICE TXL syntax): no output currents.
    txl: bool,
    /// History compaction tolerances (CompactRel, CompactAbs).
    compact: (f64, f64),
    ker: Option<Kernels>,
    /// Y element: KSPICE TXL transient state.
    ktxl: Option<super::txl::Ktxl>,
    kind: Kind,
    br1: usize,
    br2: usize,
    h1: [usize; 6],
    h2: [usize; 6],
    hk: [usize; 4],
    /// Accepted (t, v1, i1, v2, i2), starting with the operating point.
    hist: Vec<(f64, f64, f64, f64, f64)>,
    trial_t: f64,
    /// Known parts and current-point coefficients at the trial time.
    known: [f64; 6],
    coef: [f64; 3],
}

#[derive(Debug, Default)]
pub struct LtraGroup {
    devs: Vec<Ltra>,
}

impl LtraGroup {
    pub fn add(
        &mut self,
        e: &Element,
        m: Option<&Model>,
        p: &crate::ctx::SimParams,
    ) -> Result<(), SimError> {
        if e.nodes.len() < 4 {
            return Err(SimError::Setup(format!("{}: expected 4 nodes", e.name)));
        }
        let m = m.ok_or_else(|| SimError::Setup(format!("{}: missing LTRA model", e.name)))?;
        // Y (TXL): same telegrapher line; LTspice lists no device currents
        let txl = e.kind == tspice_netlist::circuit::ElementKind::Txl;
        let (r, l, g, c) = (
            mp(Some(m), "r", 0.0),
            mp(Some(m), "l", 0.0),
            mp(Some(m), "g", 0.0),
            mp(Some(m), "c", 0.0),
        );
        let len = super::param(e, &["len", "length"]).unwrap_or(mp(Some(m), "len", 0.0));
        if len <= 0.0 {
            return Err(SimError::Setup(format!(
                "{}: lossy line length must be given",
                e.name
            )));
        }
        let kind = match (r != 0.0, l != 0.0, g != 0.0, c != 0.0) {
            // Y (KSPICE TXL) has its own transient solver for any R, L, G, C
            _ if txl => Kind::Rlc,
            (true, true, false, true) => Kind::Rlc,
            (true, false, false, true) => Kind::Rc,
            (false, true, false, true) => Kind::Lc,
            (true, false, true, false) => Kind::Rg,
            (_, _, true, _) => {
                return Err(SimError::Unsupported(format!(
                    "{}: Nonzero G (except RG) line not supported yet",
                    m.name
                )));
            }
            _ => {
                return Err(SimError::Unsupported(format!(
                    "{}: lossy line type (R={r}, L={l}, G={g}, C={c}) not supported",
                    m.name
                )));
            }
        };
        self.devs.push(Ltra {
            name: e.name.clone(),
            n: [
                e.nodes[0] as usize,
                e.nodes[1] as usize,
                e.nodes[2] as usize,
                e.nodes[3] as usize,
            ],
            r,
            l,
            g,
            c,
            len,
            no_step_limit: mflag(Some(m), "nosteplimit"),
            txl,
            compact: (
                mp(Some(m), "compactrel", p.reltol),
                mp(Some(m), "compactabs", p.abstol),
            ),
            ker: None,
            ktxl: if txl {
                Some(
                    super::txl::Ktxl::new(r, l, g, c, len)
                        .map_err(|msg| SimError::Setup(format!("{}: {msg}", e.name)))?,
                )
            } else {
                None
            },
            kind,
            br1: 0,
            br2: 0,
            h1: [0; 6],
            h2: [0; 6],
            hk: [0; 4],
            hist: Vec::new(),
            trial_t: f64::NAN,
            known: [0.0; 6],
            coef: [0.0; 3],
        });
        Ok(())
    }
}

impl Ltra {
    fn delay(&self) -> f64 {
        self.len * (self.l * self.c).sqrt()
    }

    fn build_kernels(&mut self, tstop: f64) {
        let (r, l, c, len) = (self.r, self.l, self.c, self.len);
        let mut k = Kernels {
            kind: self.kind,
            y0: if l > 0.0 { (c / l).sqrt() } else { 0.0 },
            alpha: if l > 0.0 { r / (2.0 * l) } else { 0.0 },
            td: self.delay(),
            k: len * (r * c).sqrt(),
            yrc: if r > 0.0 { (c / r).sqrt() } else { 0.0 },
            e_tab: Table::default(),
            ye_tab: Table::default(),
        };
        if self.kind == Kind::Rlc {
            let (a, td, y0) = (k.alpha, k.td, k.y0);
            let tmax = tstop * 1.01 + td;
            let scale = td.min(1.0 / a);
            let ea = (-a * td).exp();
            // e^-gl: delta e^-aT at T plus aT e^-at I1(a u)/u
            let he = move |t: f64| {
                let u = (t * t - td * td).max(0.0).sqrt();
                let au = a * u;
                let (_, i1e) = bessel_i01e(au);
                // e^-at I1(au) = e^-a(t-u) I1e(au); I1(au)/u -> a/2 at u = 0
                let ratio = if au < 1e-8 { a / 2.0 } else { i1e / u };
                a * td * (-a * (t - u)).exp() * ratio
            };
            k.e_tab = Table::build(td, tmax, scale, ea, &he);
            // Yc e^-gl: Y0 [delta e^-aT at T + a e^-at (t I1(au)/u - I0(au))]
            let hye = move |t: f64| {
                let u = (t * t - td * td).max(0.0).sqrt();
                let au = a * u;
                let (i0e, i1e) = bessel_i01e(au);
                let ratio = if au < 1e-8 { a / 2.0 } else { i1e / u };
                y0 * a * (-a * (t - u)).exp() * (t * ratio - i0e)
            };
            k.ye_tab = Table::build(td, tmax, scale, y0 * ea, &hye);
        }
        self.ker = Some(k);
    }

    /// Drop the middle of the last three history points when it lies on
    /// the line through its neighbours (SPICE3 LTRA history compaction,
    /// `.options trytocompact`, on in LTspice).
    fn compact_tail(&mut self) {
        let n = self.hist.len();
        if n < 4 {
            return; // keep the operating point and the first step
        }
        let (a, b, c) = (self.hist[n - 3], self.hist[n - 2], self.hist[n - 1]);
        let f = (b.0 - a.0) / (c.0 - a.0);
        let (rel, abs) = (self.compact.0 * 1e-3, self.compact.1);
        let ok = |xa: f64, xb: f64, xc: f64| {
            let lin = xa + (xc - xa) * f;
            (xb - lin).abs() <= rel * xa.abs().max(xb.abs()).max(xc.abs()) + abs
        };
        if ok(a.1, b.1, c.1) && ok(a.2, b.2, c.2) && ok(a.3, b.3, c.3) && ok(a.4, b.4, c.4) {
            self.hist.remove(n - 2);
        }
    }

    fn port(&self, x: &[f64]) -> (f64, f64) {
        (x[self.n[0]] - x[self.n[1]], x[self.n[2]] - x[self.n[3]])
    }

    /// Chain matrix at complex frequency `s`.
    fn abcd(&self, s: Complex64) -> (Complex64, Complex64, Complex64) {
        let z = Complex64::new(self.r, 0.0) + s * self.l;
        let y = Complex64::new(self.g, 0.0) + s * self.c;
        let gl = (z * y).sqrt() * self.len;
        if y.norm() == 0.0 {
            // G = C = 0 (not reachable: rejected) or s = 0 with G = 0
            return (
                Complex64::new(1.0, 0.0),
                z * self.len,
                Complex64::new(0.0, 0.0),
            );
        }
        if z.norm() == 0.0 {
            return (
                Complex64::new(1.0, 0.0),
                Complex64::new(0.0, 0.0),
                y * self.len,
            );
        }
        let zc = (z / y).sqrt();
        (gl.cosh(), zc * gl.sinh(), gl.sinh() / zc)
    }

    /// Known parts and coefficients of the convolutions at time `t`.
    fn prepare(&mut self, t: f64) {
        let Some(k) = &self.ker else { return };
        let h = &self.hist;
        let n = h.len();
        let (y0dc, e0dc, ye0dc) = k.dc();
        let p0 = h[0];
        // [Yc*v1, Yc*v2, YcE*v1, YcE*v2, E*i1, E*i2]
        let mut acc = [
            p0.1 * y0dc,
            p0.3 * y0dc,
            p0.1 * ye0dc,
            p0.3 * ye0dc,
            p0.2 * e0dc,
            p0.4 * e0dc,
        ];
        // Segments from the newest backwards: exact while young, then
        // merged into blocks no longer than OLD_BLOCK x their age (the
        // kernels are smooth there, so a block acts as one linear segment).
        let a0 = k.td.max(if k.alpha > 0.0 { 1.0 / k.alpha } else { 0.0 }) * 20.0;
        let mut hi = n - 1;
        while hi > 0 {
            let age = t - h[hi].0;
            let lo = if age > a0 && hi > 1 {
                let start = h[hi].0 - OLD_BLOCK * age;
                h[..hi].partition_point(|p| p.0 < start).min(hi - 1)
            } else {
                hi - 1
            };
            let (a, b) = (h[lo], h[hi]);
            hi = lo;
            let dt = b.0 - a.0;
            if dt <= 0.0 {
                continue;
            }
            let (ta, tb) = (t - a.0, t - b.0);
            let dy = k.ramp_y(ta) - k.ramp_y(tb);
            let de = k.ramp_e(ta) - k.ramp_e(tb);
            let dye = k.ramp_ye(ta) - k.ramp_ye(tb);
            let sv1 = (b.1 - a.1) / dt;
            let si1 = (b.2 - a.2) / dt;
            let sv2 = (b.3 - a.3) / dt;
            let si2 = (b.4 - a.4) / dt;
            acc[0] += sv1 * dy;
            acc[1] += sv2 * dy;
            acc[2] += sv1 * dye;
            acc[3] += sv2 * dye;
            acc[4] += si1 * de;
            acc[5] += si2 * de;
        }
        // last segment: slope (x_n - x_last)/hn
        let last = h[n - 1];
        let hn = t - last.0;
        let (cy, ce, cye) = if hn > 0.0 {
            (k.ramp_y(hn) / hn, k.ramp_e(hn) / hn, k.ramp_ye(hn) / hn)
        } else {
            (0.0, 0.0, 0.0)
        };
        acc[0] -= last.1 * cy;
        acc[1] -= last.3 * cy;
        acc[2] -= last.1 * cye;
        acc[3] -= last.3 * cye;
        acc[4] -= last.2 * ce;
        acc[5] -= last.4 * ce;
        self.known = acc;
        self.coef = [cy, cye, ce];
    }
}

impl DeviceGroup for LtraGroup {
    fn kind(&self) -> &'static str {
        "O"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn resolve_tran(&mut self, _tstep: f64, tstop: f64) {
        for d in &mut self.devs {
            if let Some(k) = &mut d.ktxl {
                k.reset();
                continue;
            }
            d.build_kernels(tstop);
            d.hist.clear();
            d.trial_t = f64::NAN;
        }
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.br1 = a.branch(format!("{}#i1", d.name), None);
            d.br2 = a.branch(format!("{}#i2", d.name), None);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let [a1, b1, a2, b2] = d.n;
            let row = |m: &mut MatrixAlloc, r: usize| {
                [
                    m.entry(r, a1),
                    m.entry(r, b1),
                    m.entry(r, d.br1),
                    m.entry(r, a2),
                    m.entry(r, b2),
                    m.entry(r, d.br2),
                ]
            };
            d.h1 = row(m, d.br1);
            d.h2 = row(m, d.br2);
            d.hk = [
                m.entry(a1, d.br1),
                m.entry(b1, d.br1),
                m.entry(a2, d.br2),
                m.entry(b2, d.br2),
            ];
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &mut self.devs {
            c.add(d.hk[0], 1.0);
            c.add(d.hk[1], -1.0);
            c.add(d.hk[2], 1.0);
            c.add(d.hk[3], -1.0);
            if c.is_tran()
                && let Some(Some(h)) = c.integ.map(|ig| (ig.h[0] > 0.0).then_some(ig.h[0]))
                && let Some(k) = &mut d.ktxl
            {
                let (v1, v2) = (c.x[d.n[0]] - c.x[d.n[1]], c.x[d.n[2]] - c.x[d.n[3]]);
                let st = k.load(c.time, h, (v1, v2, c.x[d.br1], c.x[d.br2]));
                // -i1 + y0 v1 - f3 v2 - f2 i2 = ff (and the mirror row)
                c.add(d.h1[2], -1.0);
                c.add(d.h1[0], st.y0);
                c.add(d.h1[1], -st.y0);
                c.add(d.h1[3], -st.f3);
                c.add(d.h1[4], st.f3);
                c.add(d.h1[5], -st.f2);
                c.rhs[d.br1] += st.ff;
                c.add(d.h2[5], -1.0);
                c.add(d.h2[3], st.y0);
                c.add(d.h2[4], -st.y0);
                c.add(d.h2[0], -st.f3);
                c.add(d.h2[1], st.f3);
                c.add(d.h2[2], -st.f2);
                c.rhs[d.br2] += st.gg;
                continue;
            }
            let dynamic = c.is_tran() && d.kind != Kind::Rg && d.ker.is_some();
            if !dynamic {
                // chain matrix at s = 0: V1 - A V2 + B I2 = 0, I1 - C V2 + D I2 = 0
                let (a, b, cc) = d.abcd(Complex64::new(0.0, 0.0));
                let (a, b, cc) = (a.re, b.re, cc.re);
                c.add(d.h1[0], 1.0);
                c.add(d.h1[1], -1.0);
                c.add(d.h1[3], -a);
                c.add(d.h1[4], a);
                c.add(d.h1[5], b);
                c.add(d.h2[2], 1.0);
                c.add(d.h2[3], -cc);
                c.add(d.h2[4], cc);
                c.add(d.h2[5], a);
                continue;
            }
            if d.hist.is_empty() {
                let (v1, v2) = d.port(c.x);
                d.hist.push((0.0, v1, c.x[d.br1], v2, c.x[d.br2]));
            }
            if c.time != d.trial_t {
                d.trial_t = c.time;
                d.prepare(c.time);
            }
            let [cy, cye, ce] = d.coef;
            let kn = d.known;
            // i1 - cy v1 + cye v2 + ce i2 = Yc*v1|known - YcE*v2|known - E*i2|known
            c.add(d.h1[2], 1.0);
            c.add(d.h1[0], -cy);
            c.add(d.h1[1], cy);
            c.add(d.h1[3], cye);
            c.add(d.h1[4], -cye);
            c.add(d.h1[5], ce);
            c.rhs[d.br1] += kn[0] - kn[3] - kn[5];
            c.add(d.h2[5], 1.0);
            c.add(d.h2[3], -cy);
            c.add(d.h2[4], cy);
            c.add(d.h2[0], cye);
            c.add(d.h2[1], -cye);
            c.add(d.h2[2], ce);
            c.rhs[d.br2] += kn[1] - kn[2] - kn[4];
        }
    }
    fn accept(&mut self, x: &[f64], _st: &States, time: f64) {
        for d in &mut self.devs {
            let (v1, v2) = d.port(x);
            if let Some(k) = &mut d.ktxl {
                k.accept(v1, v2, x[d.br1], x[d.br2]);
                continue;
            }
            if d.kind == Kind::Rg || d.ker.is_none() {
                continue;
            }
            let (v1, v2) = d.port(x);
            if d.hist.is_empty() {
                d.hist.push((0.0, v1, x[d.br1], v2, x[d.br2]));
            }
            if time > d.hist.last().map(|p| p.0).unwrap_or(0.0) {
                d.hist.push((time, v1, x[d.br1], v2, x[d.br2]));
                d.compact_tail();
            }
            d.trial_t = f64::NAN;
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            let (a, b, cc) = d.abcd(Complex64::new(0.0, c.omega));
            c.add_re(d.hk[0], 1.0);
            c.add_re(d.hk[1], -1.0);
            c.add_re(d.hk[2], 1.0);
            c.add_re(d.hk[3], -1.0);
            c.add_re(d.h1[0], 1.0);
            c.add_re(d.h1[1], -1.0);
            c.add(d.h1[3], -a);
            c.add(d.h1[4], a);
            c.add(d.h1[5], b);
            c.add_re(d.h2[2], 1.0);
            c.add(d.h2[3], -cc);
            c.add(d.h2[4], cc);
            c.add(d.h2[5], a);
        }
    }
    fn time_hints(&self) -> (f64, f64) {
        let m = self
            .devs
            .iter()
            .filter(|d| !d.no_step_limit)
            .map(|d| match &d.ktxl {
                Some(k) => k.max_step(),
                // half the delay (oracle: three LTRA lines with delays
                // 0.25, 1 and 5 ns step every 125 ps, coverage ltra_tran_len)
                None => 0.5 * d.delay(),
            })
            .filter(|t| *t > 0.0)
            .fold(f64::INFINITY, f64::min);
        (f64::INFINITY, m)
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in self.devs.iter().filter(|d| !d.txl) {
            for p in ["Ia", "Ib", "Ic", "Id"] {
                out.push(OutVar {
                    name: format!("{p}({})", dev_display(&d.name)),
                    kind: VarKind::DeviceCurrent,
                });
            }
        }
    }
    fn eval_outputs(&self, x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in self.devs.iter().filter(|d| !d.txl) {
            out.extend([x[d.br1], x[d.br2], -x[d.br1], -x[d.br2]]);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in self.devs.iter().filter(|d| !d.txl) {
            out.extend([x[d.br1], x[d.br2], -x[d.br1], -x[d.br2]]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bessel_values() {
        // I0(1) = 1.2660658777520082, I1(1) = 0.5651591039924851
        let (a, b) = bessel_i01e(1.0);
        assert!((a * 1f64.exp() - 1.2660658777520082).abs() < 1e-14);
        assert!((b * 1f64.exp() - 0.5651591039924851).abs() < 1e-14);
        // I0(30) e^-30 = 0.07303284...; check continuity at the switch
        let (lo0, lo1) = bessel_i01e(19.999999);
        let (hi0, hi1) = bessel_i01e(20.000001);
        assert!((lo0 - hi0).abs() < 1e-8 && (lo1 - hi1).abs() < 1e-8);
    }

    #[test]
    fn erfc_values() {
        assert!((erfc(0.5) - 0.4795001221869535).abs() < 1e-15);
        assert!((erfc(2.0) / 0.004677734981047266 - 1.0).abs() < 1e-12);
        assert!((erfc(4.0) / 1.541725790028002e-8 - 1.0).abs() < 1e-12);
        assert!((erfc(2.999999) - erfc(3.000001)).abs() < 1e-9);
    }

    #[test]
    fn rlc_ramp_responses_converge_to_dc() {
        // For large t, the RLC line's step responses approach the DC gains:
        // Yc -> 0, e^-gl -> 1, Yc e^-gl -> 0
        let mut d = Ltra {
            name: "o1".into(),
            n: [0; 4],
            r: 10.0,
            l: 250e-9,
            g: 0.0,
            c: 100e-12,
            len: 1.0,
            no_step_limit: false,
            txl: false,
            compact: (1e-3, 1e-12),
            ker: None,
            ktxl: None,
            kind: Kind::Rlc,
            br1: 0,
            br2: 0,
            h1: [0; 6],
            h2: [0; 6],
            hk: [0; 4],
            hist: vec![],
            trial_t: 0.0,
            known: [0.0; 6],
            coef: [0.0; 3],
        };
        d.build_kernels(1e-6);
        let k = d.ker.as_ref().unwrap();
        let slope = |f: &dyn Fn(f64) -> f64, t: f64| (f(t + 1e-10) - f(t - 1e-10)) / 2e-10;
        // small-s expansion e^-gl ~ 1 - T sqrt(2 a s): step response
        // 1 - T sqrt(2a/(pi t)) for t >> T, 1/a
        let s_e = slope(&|t| k.ramp_e(t), 9e-7);
        let want = 1.0 - d.delay() * (2.0 * k.alpha / (std::f64::consts::PI * 9e-7)).sqrt();
        assert!((s_e - want).abs() < 2e-3, "{s_e} vs {want}");
        let s_ye = slope(&|t| k.ramp_ye(t), 9e-7);
        // Yc e^-gl ~ Y0 sqrt(s/2a): step response Y0/sqrt(2 a pi t)
        let want = k.y0 / (2.0 * k.alpha * std::f64::consts::PI * 9e-7).sqrt();
        assert!((s_ye / want - 1.0).abs() < 0.02, "{s_ye} vs {want}");
        // just after the delay the step response of e^-gl is e^-aT
        let t = d.delay();
        let s = slope(&|x| k.ramp_e(x), t + 2e-10);
        assert!((s - (-k.alpha * t).exp()).abs() < 1e-3, "{s}");
    }
}
