//! IGBT (`Z` element with an `NIGBT`/`PIGBT` model): the Hefner model
//! (A. R. Hefner and D. M. Diebolt, "An experimentally verified IGBT model
//! implemented in the Saber circuit simulator", IEEE Trans. Power Electron.
//! 9(5), 1994; equations as published, e.g. in the MathWorks "SPICE NIGBT"
//! reference page), with LTspice's subthreshold smoothing of the MOS channel.
//!
//! Structure (N-channel; a PIGBT is the polarity mirror):
//!
//! ```text
//!  C (anode) --Rb(Q)--> e --[emitter-base, charge Q]--> b (MOS drain)
//!                       e --[Icss + Iccer]-----------> E (cathode)
//!                       b --[Imos + Imult, Cds]------> E
//!  G --Cgs--> E,  G --Cdg(Vdg)--> b
//! ```
//!
//! The emitter-base voltage fixes the excess base charge `Q` through the
//! Hefner diffusion law; the conductivity-modulated base resistance `Rb`
//! carries the anode current. Everything not stated in the references was
//! measured on the oracle (re/docs/spec/answers.md, IGBT):
//!
//! * `ni` is 1.45e10 cm^-3 and the mobilities and `Tau` do not depend on
//!   temperature; only the thermal voltage, `KP*(300.15/T)^1.5` and the
//!   threshold `Vt(T)` do. `Tnom` is accepted and ignored.
//! * The channel overdrive is smoothed as `subthres*ln(1+exp(Vgst/subthres))`.
//! * The low-charge depletion law `Vebj` is not used for `Q >= 0`.
//! * Instance `area` replaces the model's (in m^2); `m` scales everything.

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::ad::Dual;
use super::junction::{self, fetlim, limvds, pnjlim};
use super::kernel::Kernel;
use super::{DeviceGroup, has_flag, mp, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

const NC: usize = 4;
type D = Dual<NC>;

// terminals
const TA: usize = 0; // collector (anode)
const TG: usize = 1;
const TK: usize = 2; // emitter (cathode)
const TE: usize = 3; // internal: bipolar emitter
const TB: usize = 4; // internal: bipolar base = MOS drain
// controls
const UGS: usize = 0; // g - k
const UDS: usize = 1; // b - k
const UEB: usize = 2; // e - b
const UAE: usize = 3; // a - e
// charge branches
const QGS: usize = 0;
const QDG: usize = 1;
const QDS: usize = 2;
const QEB: usize = 3;
const QCER: usize = 4;

const Q_E: f64 = 1.602_176_634e-19;
const K_B: f64 = 1.380_649e-23;
/// Silicon permittivity (F/cm) of the Hefner model.
const EPS: f64 = 1.05e-12;
/// Built-in potential of the base-collector and emitter-base junctions.
const VBI: f64 = 0.6;
/// Intrinsic carrier density (cm^-3), temperature independent in LTspice.
const NI: f64 = 1.45e10;
const T0: f64 = 300.15;

#[derive(Debug, Clone)]
struct IModel {
    pol: f64,
    agd: f64,  // cm^2
    area: f64, // cm^2
    bvf: f64,
    bvn: f64,
    cgs: f64,  // F/cm^2
    coxd: f64, // F/cm^2
    jsne: f64,
    kf: f64,
    kp: f64,
    mun: f64,
    mup: f64,
    nb: f64,
    tau: f64,
    theta: f64,
    vt: f64,
    vtd: f64,
    wb: f64, // cm
    sub: f64,
    /// Flicker noise coefficient and exponent.
    kfn: f64,
    afn: f64,
}

#[derive(Debug, Clone)]
struct Igbt {
    name: String,
    scale: f64,
    off: bool,
    temp: Option<f64>,
    m: IModel,
    // temperature-dependent values
    vth: f64,
    kp: f64,
    vtt: f64,
    dp: f64,
    dc: f64,
    l: f64,
    vcrit: f64,
    gmin: f64,
    /// Normalized (Vgs, Vds) at the last load, for the AC internal vectors.
    op_u: [f64; 2],
    k: Kernel<NC>,
}

fn sinh(x: D) -> D {
    let e = x.exp();
    0.5 * (e - e.recip())
}

fn atanh(x: D) -> D {
    0.5 * ((1.0 + x) / (1.0 - x)).ln()
}

impl Igbt {
    fn update_temp(&mut self, global: f64) {
        let t = self.temp.unwrap_or(global) + junction::CTOK;
        let m = &self.m;
        self.vtt = K_B * t / Q_E;
        self.kp = m.kp * (T0 / t).powf(1.5);
        // oracle: linear plus -1.5 k/q T ln T (the ni ~ T^1.5 law)
        self.vth =
            m.pol * m.vt - 1.207_649e-4 * (t - T0) - 1.5 * K_B / Q_E * (t * t.ln() - T0 * T0.ln());
        self.dp = m.mup * self.vtt;
        self.dc = 2.0 * self.vtt * m.mun * m.mup / (m.mun + m.mup);
        self.l = (self.dc * m.tau).sqrt();
        // low-injection saturation current of the emitter-base diode
        let w0 = m.wb - (2.0 * EPS * VBI / (Q_E * m.nb)).sqrt();
        let q1 = Q_E * m.area * self.l * (w0 / (2.0 * self.l)).tanh() * NI * NI / m.nb;
        let gain = 1.0 + m.mup / m.mun + 4.0 * self.dp * m.tau / (w0 * w0);
        let is = (q1 / m.tau * gain).max(1e-30);
        self.vcrit = junction::vcrit(self.vtt, is);
    }

    /// Emitter-base voltage of the diffusion law at carrier density `p`
    /// (cm^-3) and its derivative.
    fn vebd(&self, p: f64) -> (f64, f64) {
        let nb = self.m.nb;
        let a = p / (NI * NI) + 1.0 / nb;
        let bb = nb + p;
        let dem = self.dc / self.m.mun;
        // a*bb = (1 + p*nb/ni^2)(1 + p/nb): with ln_1p the law stays
        // accurate at low injection, where bb/nb rounds to 1 + 1e-7 and
        // its log carried a 1e-10 relative error (the root in p was then
        // only defined to 1e-7 and its solve bisected down to 1e-15)
        let lp = (p / nb).ln_1p();
        let v = self.vtt * ((p * nb / (NI * NI)).ln_1p() + lp) - dem * lp;
        let dv = self.vtt * (bb / (NI * NI) + a) / (a * bb) - dem / bb;
        (v, dv)
    }

    /// Carrier density at the emitter edge for `veb >= 0` (inverse of `vebd`).
    fn p0_of(&self, veb: f64) -> f64 {
        if veb <= 0.0 {
            return 0.0;
        }
        let nb = self.m.nb;
        let x = veb / self.vtt;
        // low- and high-injection estimates (no Dember term)
        let lo = NI * NI / nb * x.min(700.0).exp_m1();
        let hi = NI * (0.5 * x).min(700.0).exp();
        // Newton in ln(p), where the law is nearly linear, brackets the
        // root within a few iterations; Newton in p (below) then polishes
        // it to full precision. (Newton in p alone overshoots the concave
        // law from the low estimate and bisects across decades: 27
        // iterations per call on the Educational IGBT sweep.)
        let mut y = lo.min(hi).max(f64::MIN_POSITIVE).ln();
        let (mut ya, mut yb) = (f64::NEG_INFINITY, f64::INFINITY);
        for _ in 0..100 {
            let p = y.exp();
            let (v, dv) = self.vebd(p);
            let f = v - veb;
            if f > 0.0 {
                yb = yb.min(y);
            } else {
                ya = ya.max(y);
            }
            let mut yn = y - f / (dv * p);
            if f == 0.0 || (yn - y).abs() <= 1e-9 {
                y = yn;
                break;
            }
            if !(yn > ya && yn < yb) {
                yn = match (ya.is_finite(), yb.is_finite()) {
                    (true, true) => 0.5 * (ya + yb),
                    (_, true) => y - 1.0,
                    _ => y + 1.0,
                };
            }
            y = yn;
        }
        let mut p = y.exp();
        let (mut a, mut b) = (0.0f64, f64::INFINITY);
        for _ in 0..100 {
            let (v, dv) = self.vebd(p);
            let f = v - veb;
            if f > 0.0 {
                b = b.min(p);
            } else {
                a = a.max(p);
            }
            let mut pn = p - f / dv;
            // converged (also when the step is below the resolution of
            // the bracket, where the bracket test would bisect instead)
            if f == 0.0 || (pn - p).abs() <= 1e-15 * p.abs() {
                return pn;
            }
            if !(pn > a && pn < b) {
                pn = if b.is_finite() {
                    0.5 * (a + b)
                } else {
                    2.0 * p.max(1.0)
                };
            }
            if (pn - p).abs() <= 1e-15 * p.abs() {
                return pn;
            }
            p = pn;
        }
        p
    }

    /// MOS channel current at vds >= 0.
    fn channel(&self, vgs: D, vds: D) -> D {
        let m = &self.m;
        let mut vov = vgs - self.vth;
        if m.sub > 0.0 {
            let x = vov / m.sub;
            if x.v < 40.0 {
                vov = m.sub * (1.0 + x.exp()).ln();
            }
        } else if vov.v <= 0.0 {
            return D::cst(0.0);
        }
        let kp = self.kp / (1.0 + m.theta * vov);
        // triode factor KF (Hefner): saturation at Vds = Vgst/KF
        if vds.v * m.kf < vov.v {
            m.kf * kp * (vov * vds - 0.5 * m.kf * vds * vds)
        } else {
            0.5 * kp * vov * vov
        }
    }

    /// Gate-drain charge at `vdg` (Hefner): oxide capacitance below the
    /// depletion threshold, oxide in series with the depletion layer above.
    fn qdg(&self, vdg: D) -> D {
        let m = &self.m;
        let cgdo = m.coxd * m.agd;
        if vdg.v + m.vtd <= 0.0 {
            return cgdo * vdg;
        }
        let w = (2.0 * EPS * (vdg + m.vtd) / (Q_E * m.nb)).sqrt();
        let x = m.coxd * w / EPS;
        Q_E * m.nb * EPS * m.agd / m.coxd * (x - (1.0 + x).ln()) - cgdo * m.vtd
    }

    /// Depletion width at base-collector voltage `v` (continued linearly
    /// near -Vbi to keep the derivative finite).
    fn wdep(&self, v: D) -> D {
        let k = 2.0 * EPS / (Q_E * self.m.nb);
        let v0 = -0.5 * VBI;
        if v.v >= v0 {
            (k * (v + VBI)).sqrt()
        } else {
            let w0 = (k * (v0 + VBI)).sqrt();
            w0 + 0.5 * k / w0 * (v - v0)
        }
    }

    /// `prev` = (Vds, Qcer) at the last accepted point (DC: present Vds, 0).
    fn eval(&self, u: &[f64; NC], gmin: f64, prev: [f64; 2]) -> ([D; 5], [D; 5]) {
        let m = &self.m;
        let x: [D; NC] = std::array::from_fn(|k| D::var(u[k], k));
        let (vgs, vds, veb, vae) = (x[UGS], x[UDS], x[UEB], x[UAE]);
        let vdg = vds - vgs;
        let a = m.area;
        let nb = m.nb;
        let b = m.mun / m.mup;

        // MOS channel (symmetric) with gmin
        let imos = if vds.v >= 0.0 {
            self.channel(vgs, vds)
        } else {
            -self.channel(vgs - vds, -vds)
        } + gmin * vds;

        // base geometry
        let wbcj = self.wdep(vds);
        let w = (m.wb - wbcj).maxf(0.01 * m.wb);
        let qb = Q_E * a * w * nb;
        let l = self.l;
        let th = (w / (2.0 * l)).tanh();

        // excess base charge from the emitter-base voltage
        let (q, p0) = if veb.v >= 0.0 {
            let p = self.p0_of(veb.v);
            let (_, dv) = self.vebd(p);
            let mut pd = D::cst(p);
            for k in 0..NC {
                pd.d[k] = veb.d[k] / dv;
            }
            (Q_E * a * l * th * pd, pd)
        } else {
            let kk = 2.0 * Q_E * nb * EPS * a * a;
            let qbi = a * (2.0 * EPS * Q_E * nb * VBI).sqrt();
            (qbi - (kk * (VBI - veb)).sqrt(), D::cst(0.0))
        };
        let pos = q.v > 0.0;

        let (ibss, icss_q, rb) = if pos {
            let isne = m.jsne * a;
            let r = q / qb;
            let ibss = q / m.tau + r * r * (4.0 * nb * nb / (NI * NI)) * isne;
            let icq = (b / (1.0 + b)) * 4.0 * self.dp * q / (w * w);
            // effective doping: W / integral of dx/(NB + p(x))
            let c = nb;
            let sh = sinh(w / l);
            let aa = p0 / sh;
            let s = (aa * aa + c * c).sqrt();
            let arg = s * th / (c + aa * th);
            let neff = (w / (2.0 * l)) * s / atanh(arg);
            let mueff = m.mun + m.mup * q / (q + qb);
            (ibss, icq, w / (Q_E * mueff * a * neff))
        } else {
            (D::cst(0.0), D::cst(0.0), w / (Q_E * m.mun * a * nb))
        };
        let ibss = ibss + gmin * veb;
        let it = vae / rb;
        let icss = if pos {
            it / (1.0 + b) + icss_q
        } else {
            D::cst(0.0)
        };

        // avalanche multiplication and generation in the base-collector
        // depletion layer
        // sqrt(Vbc), rounded within 10 mV of zero and continued as an odd
        // function so that its slope stays finite and continuous
        let v0 = 0.01;
        let av = vds.abs();
        let sq = if av.v >= v0 {
            av.sqrt()
        } else {
            let x = av / v0;
            v0.sqrt() * x * (1.5 - 0.5 * x)
        };
        let sq = if vds.v < 0.0 { -sq } else { sq };
        let igen = Q_E * NI * a / m.tau * (2.0 * EPS / (Q_E * nb)).sqrt() * sq;
        let imult = if vds.v > 0.0 {
            let bvcb = m.bvf * 5.34e13 * nb.powf(-0.75);
            let mut ratio = (vds / bvcb).powf(m.bvn);
            if ratio.v > 0.99 {
                ratio = D::cst(0.99);
            }
            let mm = 1.0 / (1.0 - ratio);
            (mm - 1.0) * (imos + icss) + mm * igen
        } else {
            igen
        };

        let s = self.scale;
        let mut i = [D::cst(0.0); 5];
        i[TA] = s * it;
        i[TE] = s * (ibss + icss - it);
        i[TB] = s * (imos + imult - ibss);
        i[TK] = s * (-(icss + imos + imult));

        // charges
        let cbcj = a * EPS / wbcj;
        let ccer = if pos {
            q * cbcj / (3.0 * qb)
        } else {
            D::cst(0.0)
        };
        let [vds1, qcer1] = prev;
        let mut qs = [D::cst(0.0); 5];
        qs[QGS] = s * (m.cgs * (a - m.agd).max(0.0)) * vgs;
        // Beside Hefner's Cdg, LTspice couples the gate to the MOS drain
        // with 1% of the gate-source capacitance (oracle: off-state .ac with
        // the collector driven, gate current minus I(cdg) = 0.0100 Cgs
        // (A - Agd) v(b) at 10-200 V; it scales with Cgs and Area - Agd, not
        // with Coxd or Agd alone). In a gate-charge test it is most of the
        // Miller capacitance at high Vce.
        qs[QDG] = s * (self.qdg(vdg) + 0.01 * m.cgs * (a - m.agd).max(0.0) * vdg);
        qs[QDS] = s * (Q_E * (a - m.agd).max(0.0) * nb * wbcj);
        // emitter-base depletion charge (the Vebj law of the reference,
        // continued linearly above Vbi/2): below zero bias it is Q itself
        let qeb = if veb.v >= 0.0 {
            let kk = 2.0 * Q_E * nb * EPS * a * a;
            let qbi = a * (2.0 * EPS * Q_E * nb * VBI).sqrt();
            let vf = 0.5 * VBI;
            let qdep = if veb.v <= vf {
                qbi - (kk * (VBI - veb)).sqrt()
            } else {
                let r = (kk * (VBI - vf)).sqrt();
                (qbi - r) + 0.5 * kk / r * (veb - vf)
            };
            q + qdep
        } else {
            q
        };
        qs[QEB] = s * qeb;
        qs[QCER] = qcer1 + s * ccer * (vds - vds1);
        (i, qs)
    }
}

impl Igbt {
    /// Emitter-base voltage at which the emitter-node KCL holds for the
    /// anode-base voltage `vab` (other controls from `u`). `dq` holds, for
    /// the base charge and the redistribution charge, the companion
    /// `(ag0, i(q = 0))` of the integrator (zeros in DC).
    fn project(
        &self,
        u: &[f64; NC],
        vab: f64,
        gmin: f64,
        prev: [f64; 2],
        dq: [(f64, f64); 2],
        guess: f64,
    ) -> f64 {
        let f = |veb: f64| -> (f64, f64) {
            let mut v = *u;
            v[UEB] = veb;
            v[UAE] = vab - veb;
            let (i, q) = self.eval(&v, gmin, prev);
            let mut r = i[TE].v;
            let mut dr = i[TE].d[UEB] - i[TE].d[UAE];
            for (k, &(ag0, c)) in [QEB, QCER].iter().zip(dq.iter()) {
                r += ag0 * q[*k].v + c;
                dr += ag0 * (q[*k].d[UEB] - q[*k].d[UAE]);
            }
            (r, dr)
        };
        // r(veb) increases with veb: bracket the root
        let mut x = guess.clamp(vab.min(0.0) - 1.0, vab.max(0.0) + 1.0);
        let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
        let (mut a, mut b) = (x - 0.1, x + 0.1);
        for k in 0..60 {
            if f(a).0 <= 0.0 {
                lo = a;
                break;
            }
            if k < 59 {
                a -= 2.0 * (x - a);
            }
        }
        for k in 0..60 {
            if f(b).0 >= 0.0 {
                hi = b;
                break;
            }
            if k < 59 {
                b += 2.0 * (b - x);
            }
        }
        if !(lo.is_finite() && hi.is_finite()) {
            return guess;
        }
        for _ in 0..200 {
            let (r, dr) = f(x);
            if r == 0.0 {
                return x;
            }
            if r < 0.0 {
                lo = lo.max(x);
            } else {
                hi = hi.min(x);
            }
            let mut xn = if dr > 0.0 { x - r / dr } else { f64::NAN };
            if !(xn > lo && xn < hi) {
                xn = 0.5 * (lo + hi);
            }
            if (xn - x).abs() <= 1e-13 * (1.0 + x.abs()) || hi - lo <= 1e-13 {
                return xn;
            }
            x = xn;
        }
        x
    }
}

#[derive(Debug, Default)]
pub struct IgbtGroup {
    devs: Vec<Igbt>,
}

impl IgbtGroup {
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        let mm = model;
        let pol = if mm.is_some_and(|m| m.kind.eq_ignore_ascii_case("pigbt")) {
            -1.0
        } else {
            1.0
        };
        // instance values override the model's (areas in m^2, WB in m)
        let ip = |k: &str, d: f64| param(e, &[k]).unwrap_or_else(|| mp(mm, k, d));
        let m = IModel {
            pol,
            agd: ip("agd", 5e-6) * 1e4,
            area: ip("area", 1e-5) * 1e4,
            bvf: mp(mm, "bvf", 1.0),
            bvn: mp(mm, "bvn", 4.0),
            cgs: mp(mm, "cgs", 1.24e-8),
            coxd: mp(mm, "coxd", 3.5e-8),
            jsne: mp(mm, "jsne", 6.5e-13),
            kf: mp(mm, "kf", 1.0),
            // an instance `kp=` is ignored (oracle: coverage/models/igbt/igbt_dc4)
            kp: mp(mm, "kp", 0.38),
            mun: mp(mm, "mun", 1500.0),
            mup: mp(mm, "mup", 450.0),
            nb: mp(mm, "nb", 2e14),
            tau: ip("tau", 7.1e-6),
            theta: mp(mm, "theta", 0.02),
            // Vt is in the device's own polarity: a PIGBT defaults to -4.7,
            // and an explicit `vt=4.7` on a PIGBT conducts at Vg = 0 (oracle:
            // coverage/models/types/types_igbt, 9.5 A at Vc = -15 V)
            vt: mp(mm, "vt", 4.7 * pol),
            vtd: mp(mm, "vtd", 1e-3),
            wb: ip("wb", 9e-5) * 100.0,
            sub: mp(mm, "ksubthres", 0.02),
            kfn: mp(mm, "kfn", 0.0),
            afn: mp(mm, "afn", 1.0),
        };
        if !(m.area > 0.0 && m.nb > 0.0 && m.tau > 0.0 && m.wb > 0.0 && m.mun > 0.0 && m.mup > 0.0)
        {
            return Err(SimError::Setup(format!(
                "{}: IGBT area, NB, Tau, WB, MUN and MUP must be positive",
                e.name
            )));
        }
        let (c, g, k) = (
            e.nodes[0] as usize,
            e.nodes[1] as usize,
            e.nodes[2] as usize,
        );
        let mut kern = Kernel::new(
            vec![c, g, k, c, k],
            vec![(TG, TK), (TB, TK), (TE, TB), (TA, TE)],
            vec![(TG, TK), (TB, TG), (TB, TK), (TE, TB), (TE, TK)],
        );
        kern.no_check = (1 << TE) | (1 << TB);
        let mut dev = Igbt {
            name: e.name.clone(),
            scale: param(e, &["m"]).unwrap_or(1.0),
            off: has_flag(e, "off"),
            temp: param(e, &["temp"]),
            m,
            vth: 0.0,
            kp: 0.0,
            vtt: 0.0,
            dp: 0.0,
            dc: 0.0,
            l: 0.0,
            vcrit: 0.0,
            gmin: p.gmin,
            op_u: [0.0; 2],
            k: kern,
        };
        dev.update_temp(p.temp);
        self.devs.push(dev);
        Ok(())
    }
}

impl DeviceGroup for IgbtGroup {
    fn kind(&self) -> &'static str {
        "Z"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.k.term[TE] = a.internal_node(format!("{}#emitter", d.name));
            d.k.term[TB] = a.internal_node(format!("{}#base", d.name));
            d.k.alloc_states(a);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.k.alloc_matrix(m);
        }
        Ok(())
    }
    fn load(&mut self, ck: &mut LoadCtx) {
        let gmin = ck.p.gmin;
        for d in &mut self.devs {
            let pol = d.m.pol;
            let mut u = d.k.controls(ck.x);
            for v in u.iter_mut() {
                *v *= pol;
            }
            let u_raw = u;
            let check = ck.init != InitMode::Junction;
            let mut limited = false;
            if ck.init == InitMode::Junction {
                u = [0.0; NC];
                if !d.off {
                    u[UGS] = d.vth;
                    u[UEB] = 0.0;
                }
            } else {
                let mut old = d.k.old(ck.st);
                for v in old.iter_mut() {
                    *v *= pol;
                }
                let vgs = fetlim(u[UGS], old[UGS], d.vth);
                let vds = limvds(u[UDS], old[UDS]);
                // limvds only bounds big steps of a conducting channel
                let vds = if old[UDS].abs() > 3.5 || vds.abs() < 4.0 {
                    vds
                } else {
                    u[UDS]
                };
                limited |= vgs != u[UGS] || vds != u[UDS];
                u[UGS] = vgs;
                u[UDS] = vds;
            }
            let prev = if ck.integ.is_some() {
                let s1 = &ck.st.s[1];
                [pol * s1[d.k.st + UDS], pol * s1[d.k.q_slot(QCER)]]
            } else {
                [u[UDS], 0.0]
            };
            if ck.init != InitMode::Junction {
                // The emitter-base junction sits in series with the strongly
                // conductivity-modulated Rb, which defeats junction limiting
                // of Veb alone. Limit the composite anode-base voltage like
                // a junction, then place the internal emitter node where the
                // emitter-node KCL (with the charge currents) holds.
                let mut old = d.k.old(ck.st);
                for v in old.iter_mut() {
                    *v *= pol;
                }
                let vab_raw = u[UEB] + u[UAE];
                let (vab, l) = pnjlim(vab_raw, old[UEB] + old[UAE], d.vtt, d.vcrit);
                limited |= l;
                let dynq = |ck: &mut LoadCtx, slot: usize| -> (f64, f64) {
                    if ck.integ.is_none() {
                        return (0.0, 0.0);
                    }
                    let keep = ck.st.s[0][slot];
                    ck.st.s[0][slot] = 0.0;
                    let ag0 = ck.integrate(slot);
                    let c = ck.st.s[0][slot + 1];
                    ck.st.s[0][slot] = keep;
                    (ag0, pol * c)
                };
                let dq = [dynq(ck, d.k.q_slot(QEB)), dynq(ck, d.k.q_slot(QCER))];
                let veb = d.project(&u, vab, gmin, prev, dq, u[UEB]);
                let tol = ck.p.vntol + ck.p.reltol * veb.abs().max(u[UEB].abs());
                if (veb - u[UEB]).abs() > tol || l {
                    limited = true;
                }
                u[UEB] = veb;
                u[UAE] = vab - veb;
            }
            d.op_u = [u[UGS], u[UDS]];
            let (i, q) = d.eval(&u, gmin, prev);
            let pz = |x: D| Dual {
                v: pol * x.v,
                d: x.d,
            };
            let i: Vec<D> = i.iter().map(|&x| pz(x)).collect();
            let q: Vec<D> = q.iter().map(|&x| pz(x)).collect();
            let up: [f64; NC] = std::array::from_fn(|k| pol * u[k]);
            let ur: [f64; NC] = std::array::from_fn(|k| pol * u_raw[k]);
            let conv = d.k.load(ck, &ur, &up, &i, &q, check);
            if limited || !conv {
                ck.noncon += 1;
            }
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        for d in &self.devs {
            d.k.load_ac(ck);
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // collector-emitter shot noise 2q|Ic| (`sid`) and flicker
        // Kfn |Ic|^Afn / f (`fid`) (oracle: coverage/models/igbt/
        // igbt_noise_*; both sit where Rc's noise does, and scale with the
        // total collector current, not the MOS channel's)
        for d in &self.devs {
            let ic = d.k.itot[TA];
            let port = NoisePort::Current(d.k.term[TA], d.k.term[TK]);
            out.push(NoiseSrc {
                dev: d.name.clone(),
                part: "sid",
                port,
                psd: c.shot(ic),
            });
            out.push(NoiseSrc {
                dev: d.name.clone(),
                part: "fid",
                port,
                psd: c.flicker(d.m.kfn, d.m.afn, ic),
            });
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        self.devs
            .iter()
            .map(|d| d.k.trunc(c))
            .fold(f64::INFINITY, f64::min)
    }
    fn set_temp(&mut self, temp: f64, _p: &SimParams) {
        for d in &mut self.devs {
            d.update_temp(temp);
            d.k.reset();
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            let n = dev_display(&d.name);
            for t in ["Ic", "Ig", "Ie"] {
                out.push(OutVar {
                    name: format!("{t}({n})"),
                    kind: VarKind::DeviceCurrent,
                });
            }
            for t in ["I(cdg", "Id(m1", "Ig(m1", "Is(m1"] {
                out.push(OutVar {
                    name: format!("{t}:{n})"),
                    kind: VarKind::DeviceCurrent,
                });
            }
        }
    }
    fn eval_outputs(&self, x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let i = &d.k.itot;
            out.push(i[TA]);
            out.push(i[TG]);
            out.push(i[TK]);
            let pol = d.m.pol;
            let u = d.k.controls(x);
            let (vgs, vds) = (pol * u[UGS], pol * u[UDS]);
            let imos = if vds >= 0.0 {
                d.channel(D::cst(vgs), D::cst(vds)).v
            } else {
                -d.channel(D::cst(vgs - vds), D::cst(-vds)).v
            } + d.gmin * vds;
            // LTspice's internal vectors: `I(cdg:Z)` the gate-drain
            // capacitance current (base -> gate), `Ig(m1:Z)` the gate-source
            // capacitance current, `Id(m1:Z)` the MOS channel (with gmin),
            // `Is(m1:Z) = -(Id + Ig)`. Exact at an operating point (oracle,
            // igbt_noise_kfn: Id(m1) = 0.03737 A of Ic = 0.193 A, the others
            // 0); in a transient LTspice's values ring about these
            // (re/docs/spec/answers.md "IGBT internal vectors").
            let iq = &d.k.iq;
            let id_m1 = pol * d.scale * imos + iq[QDS];
            out.push(iq[QDG]);
            out.push(id_m1);
            out.push(iq[QGS]);
            out.push(-(id_m1 + iq[QGS]));
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let i = d.k.ac_currents(x, w);
            out.push(i[TA]);
            out.push(i[TG]);
            out.push(i[TK]);
            // internal vectors (see eval_outputs): small-signal channel
            // current plus the Cds current, Cgs and Cdg currents
            let [vgs, vds] = d.op_u;
            let (g, b, k) = (d.k.term[TG], d.k.term[TB], d.k.term[TK]);
            let (vgs_ac, vds_ac) = (x[g] - x[k], x[b] - x[k]);
            let ch = if vds >= 0.0 {
                d.channel(D::var(vgs, 0), D::var(vds, 1))
            } else {
                -d.channel(D::var(vgs - vds, 0), D::var(-vds, 1))
            };
            let (gm, gds) = if vds >= 0.0 {
                (ch.d[0], ch.d[1] + d.gmin)
            } else {
                // i = -f(vgs - vds, -vds)
                (ch.d[0], -ch.d[0] - ch.d[1] + d.gmin)
            };
            let s = d.scale;
            let m = &d.m;
            let cgs = s * m.cgs * (m.area - m.agd).max(0.0);
            let cdg = s * d.qdg(D::var(vds - vgs, 0)).d[0];
            let cds = s * (Q_E * (m.area - m.agd).max(0.0) * m.nb) * d.wdep(D::var(vds, 0)).d[0];
            let jw = Complex64::new(0.0, w);
            let icdg = jw * cdg * (vds_ac - vgs_ac);
            let ig_m1 = jw * cgs * vgs_ac;
            let id_m1 = s * (gm * vgs_ac + gds * vds_ac) + jw * cds * vds_ac;
            out.push(icdg);
            out.push(id_m1);
            out.push(ig_m1);
            out.push(-(id_m1 + ig_m1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::testutil;

    fn dev(params: &[(&str, f64)]) -> Igbt {
        let m = testutil::model("nigbt", params);
        let e = testutil::element(
            "Z1",
            tspice_netlist::circuit::ElementKind::Mesfet,
            &[1, 2, 3],
            &[],
        );
        let mut g = IgbtGroup::default();
        g.add(&e, Some(&m), &SimParams::test_default()).unwrap();
        g.devs.pop().unwrap()
    }

    #[test]
    fn diffusion_law_inverts() {
        let d = dev(&[]);
        for veb in [1e-6, 0.01, 0.3, 0.6, 0.8, 1.0, 1.3] {
            let p = d.p0_of(veb);
            let (v, _) = d.vebd(p);
            assert!((v - veb).abs() < 1e-12, "{veb}: {v}");
        }
    }

    #[test]
    fn saturated_channel_current() {
        // Vge = 10: KP (Vge-Vt)^2 / (2 (1 + theta (Vge-Vt))) = 4.8256 A
        let d = dev(&[]);
        let i = d.channel(D::cst(10.0), D::cst(20.0));
        assert!((i.v - 4.825_587_7).abs() < 1e-6, "{}", i.v);
    }
}
