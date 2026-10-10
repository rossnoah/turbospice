//! VDMOS: vertical double-diffused power MOSFET (LTspice dialect)
//! (re/docs/spec/models.md §6.3).
//!
//! * Channel: level-1 square law with `Kp` used directly (L = W = 1), channel
//!   length modulation `Lambda`, triode multiplier `mtriode` (saturation at
//!   `Vds = Vgst/mtriode`) and optional subthreshold smoothing `Ksubthres`.
//! * Gate: constant `Cgs`; nonlinear `Cgd` between `Cgdmin` and `Cgdmax`
//!   with shape parameter `A` (`tanh` for Vgd > 0, `atan` below, continuous
//!   in value and slope; the form was fitted to oracle AC measurements).
//! * Body diode across the external source/drain terminals (outside Rs/Rd)
//!   with series `Rb`, junction capacitance and transit time.

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::junction::{self, depletion, fetlim, limvds, pnjlim};
use super::{DeviceGroup, has_flag, mflag, mgiven, mp, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

#[derive(Debug, Clone)]
struct VModel {
    pol: f64,
    vto: f64,
    kp: f64,
    lambda: f64,
    theta: f64,
    mtriode: f64,
    ksub: f64,
    /// LTspice's undocumented `subthres` (mapped to a Ksubthres per device).
    subthres: f64,
    tksub1: f64,
    tksub2: f64,
    rd: f64,
    rs: f64,
    rg: f64,
    rds: f64,
    rb: f64,
    /// Linear/quadratic tempcos of Rd, Rs, Rg, Rb.
    tr: [[f64; 2]; 4],
    cgs: f64,
    cgdmin: f64,
    cgdmax: f64,
    a: f64,
    cjo: f64,
    is: f64,
    n: f64,
    vj: f64,
    m: f64,
    fc: f64,
    tt: f64,
    bv: f64,
    ibv: f64,
    nbv: f64,
    eg: f64,
    xti: f64,
    bex: f64,
    vtotc: Option<f64>,
    phi: f64,
    oneway: bool,
    /// Noise model selector (LTspice `nlev`, default 2) and `gdsnoi`.
    nlev: f64,
    gdsnoi: f64,
    tnom: f64,
    kf: f64,
    af: f64,
}

#[derive(Debug, Clone, Default)]
struct Op {
    gm: f64,
    gds: f64,
    rev: bool,
    gdio: f64,
    capdio: f64,
    capgs: f64,
    capgd: f64,
    id: f64,
    ig: f64,
    is: f64,
}

#[derive(Debug, Clone, Default)]
struct H {
    /// channel VCCS + gds between di/si controlled by gi/si
    dpdp: usize,
    spsp: usize,
    dpsp: usize,
    spdp: usize,
    dpg: usize,
    spg: usize,
    // gate caps
    gg: usize,
    gsp: usize,
    spgg: usize,
    gdp: usize,
    dpgg: usize,
    // series resistors
    rd: [usize; 4],
    rs: [usize; 4],
    rg: [usize; 4],
    rb: [usize; 4],
    rds: [usize; 4],
    dio: [usize; 4],
}

#[derive(Debug, Clone)]
struct Vdmos {
    name: String,
    d: usize,
    g: usize,
    s: usize,
    di: usize,
    si: usize,
    gi: usize,
    /// body-diode anode internal node (after Rb)
    ba: usize,
    mult: f64,
    /// W/L (without the multiplier m).
    wl: f64,
    /// W*L and L of the flicker-noise formulas.
    noise_wl: f64,
    noise_l: f64,
    /// The instance multiplier m.
    mult_m: f64,
    /// Rd, Rs, Rg, Rb at the device temperature.
    rt: [f64; 4],
    temp: Option<f64>,
    off: bool,
    m: VModel,
    vt: f64,
    beta: f64,
    vto: f64,
    /// Ksubthres at the device temperature.
    ksub: f64,
    t_is: f64,
    vj: f64,
    cj: f64,
    vcrit: f64,
    st: usize,
    h: H,
    op: Op,
}

const VGS: usize = 0;
const VDS: usize = 1;
const VBD: usize = 2;
const CD: usize = 3;
const GM: usize = 4;
const GDS: usize = 5;
const IDIO: usize = 6;
const GDIO: usize = 7;
const QGS: usize = 8;
const QGD: usize = 10;
const QDIO: usize = 12;
const NST: usize = 14;

const F0: f64 = std::f64::consts::PI / (std::f64::consts::PI + 2.0);

/// Normalized Cgd shape: returns (q/Δ, frac) where C = Cgdmin + Δ·frac.
fn cgd_shape(v: f64, a: f64) -> (f64, f64) {
    let two_pi = 2.0 / std::f64::consts::PI;
    if v > 0.0 {
        let frac = F0 + (1.0 - F0) * (a * v).tanh();
        // ∫ tanh(a v) dv = ln(cosh(a v))/a, computed stably
        let av = a * v;
        let lncosh = av.abs() + (-2.0 * av.abs()).exp().ln_1p() - std::f64::consts::LN_2;
        (F0 * v + (1.0 - F0) * lncosh / a, frac)
    } else {
        let frac = F0 * (1.0 + two_pi * (a * v).atan());
        let q = F0 * (v + two_pi * (v * (a * v).atan() - (a * a * v * v).ln_1p() / (2.0 * a)));
        (q, frac)
    }
}

/// LTspice limits the conductance of the body diode's exponentials to
/// 1e12 S and continues them linearly (oracle: breakdown current grows by
/// 1e12 A/V once Ibv*exp(..)/(Nbv*Vt) reaches 1e12).
const GMAX_DIODE: f64 = 1e12;

/// `is*exp(v/vte)` and its derivative, linear beyond conductance GMAX_DIODE.
fn lim_exp(v: f64, is: f64, vte: f64) -> (f64, f64) {
    if is <= 0.0 {
        return (0.0, 0.0);
    }
    let v0 = vte * (GMAX_DIODE * vte / is).ln();
    if v <= v0 {
        let e = is * (v / vte).exp();
        (e, e / vte)
    } else {
        (GMAX_DIODE * vte + GMAX_DIODE * (v - v0), GMAX_DIODE)
    }
}

/// Ksubthres for `subthres/(beta (1 + lambda/mtriode))` (oracle table,
/// log-log interpolation; LTspice clamps the argument to [3.9e-4, 0.5] and
/// disables the subthreshold model below 3.75e-6).
fn subthres_k(x: f64) -> f64 {
    use super::vdmos_subthres_table::SUBTHRES_K as T;
    if x.is_nan() || x < 3.75e-6 {
        return 0.0;
    }
    if x < T[0].0 {
        return 0.027_220_661_5;
    }
    let last = T[T.len() - 1];
    if x >= last.0 {
        return last.1;
    }
    let i = T.partition_point(|p| p.0 <= x).max(1);
    let (x0, k0) = T[i - 1];
    let (x1, k1) = T[i];
    let f = (x / x0).ln() / (x1 / x0).ln();
    (k0.ln() + f * (k1 / k0).ln()).exp()
}

impl Vdmos {
    fn update_temp(&mut self, global: f64) {
        let t = self.temp.unwrap_or(global) + junction::CTOK;
        let m = &self.m;
        let tnom = m.tnom;
        self.vt = junction::vt(t);
        let ratio = t / tnom;
        self.beta = m.kp * ratio.powf(m.bex) * self.mult * self.wl;
        let dt = t - tnom;
        let r0 = [m.rd, m.rs, m.rg, m.rb];
        for (i, r) in r0.iter().enumerate() {
            let [a, b] = m.tr[i];
            self.rt[i] = r * (1.0 + a * dt + b * dt * dt);
        }
        let ksub = if m.ksub > 0.0 {
            m.ksub
        } else if m.subthres > 0.0 {
            // `subthres` is a current: LTspice converts it to a Ksubthres
            // through the device's square-law current at Vds = 1/mtriode
            let beta = m.kp * ratio.powf(m.bex) * self.wl;
            subthres_k(m.subthres / (beta * (1.0 + m.lambda / m.mtriode)))
        } else {
            0.0
        };
        self.ksub = ksub * (1.0 + m.tksub1 * dt + m.tksub2 * dt * dt);
        // Vto is given in the device's own polarity (a P-channel has a
        // negative Vto; oracle); self.vto is in the normalized frame
        let vto_t = match m.vtotc {
            Some(tc) => m.vto + tc * (t - tnom),
            None if (t - tnom).abs() < 1e-12 => m.vto,
            // first principles (SPICE3 MOS1 temperature dependence with
            // gamma = 0): band gap and surface potential shifts
            None => {
                let fact1 = tnom / junction::REFTEMP;
                let fact2 = t / junction::REFTEMP;
                let phio = (m.phi - super::mos::pbfact(tnom)) / fact1;
                let phi_t = fact2 * phio + super::mos::pbfact(t);
                m.vto
                    + 0.5 * (junction::egfet(tnom) - junction::egfet(t))
                    + m.pol * 0.5 * (phi_t - m.phi)
            }
        };
        self.vto = m.pol * vto_t;
        self.t_is = junction::is_temp(m.is, m.eg, m.xti, m.n, tnom, t) * self.mult;
        let (vj, cj) = junction::junction_temp(m.vj, m.cjo, m.m, tnom, t);
        self.vj = vj;
        self.cj = cj * self.mult;
        self.vcrit = junction::vcrit(m.n * self.vt, self.t_is.max(1e-30));
    }

    /// Normal-mode channel current: (id, gm, gds) at vgs, vds >= 0.
    fn channel(&self, vgs: f64, vds: f64) -> (f64, f64, f64) {
        let m = &self.m;
        let mut vgst = vgs - self.vto;
        let mut dvgst = 1.0;
        let ksub = self.ksub;
        if ksub > 0.0 {
            let x = vgst / ksub;
            if x < 40.0 {
                let e = x.exp();
                vgst = ksub * e.ln_1p();
                dvgst = e / (1.0 + e);
            }
        } else if vgst <= 0.0 {
            return (0.0, 0.0, 0.0);
        }
        let mt = m.mtriode;
        let lam = m.lambda;
        let b = self.beta;
        let clm = 1.0 + lam * vds;
        let (i, gm, gds) = if vds * mt >= vgst {
            // saturation
            let i0 = 0.5 * b * vgst * vgst;
            (i0 * clm, b * vgst * clm * dvgst, i0 * lam)
        } else {
            let i0 = b * vds * mt * (vgst - 0.5 * mt * vds);
            let gm0 = b * vds * mt;
            let gds0 = b * mt * (vgst - mt * vds);
            (i0 * clm, gm0 * clm * dvgst, gds0 * clm + i0 * lam)
        };
        if m.theta != 0.0 {
            // mobility degradation 1/(1 + Theta*Vgst) (oracle)
            let f = 1.0 / (1.0 + m.theta * vgst);
            (i * f, (gm - i * f * m.theta * dvgst) * f, gds * f)
        } else {
            (i, gm, gds)
        }
    }

    /// Effective gate overdrive (with the subthreshold smoothing).
    fn vgst_eff(&self, vgs: f64) -> f64 {
        let vgst = vgs - self.vto;
        let k = self.ksub;
        if k > 0.0 {
            let x = vgst / k;
            if x < 40.0 { k * x.exp().ln_1p() } else { vgst }
        } else {
            vgst.max(0.0)
        }
    }

    fn diode(&self, v: f64, gmin: f64) -> (f64, f64) {
        let m = &self.m;
        let vte = m.n * self.vt;
        let (ef, gf) = lim_exp(v, self.t_is, vte);
        let mut i = ef - self.t_is + gmin * v;
        let mut g = gf + gmin;
        if m.bv.is_finite() {
            let vtb = m.nbv * self.vt;
            // Ibv is not scaled by m (oracle: the breakdown current through
            // the source is the same for m=1 and m=2)
            let (eb, gb) = lim_exp(-(m.bv + v), m.ibv, vtb);
            i -= eb;
            g += gb;
        }
        (i, g)
    }
}

#[derive(Debug, Default)]
pub struct VdmosGroup {
    devs: Vec<Vdmos>,
    /// Reporting a stand-alone operating point (see `set_op_report`).
    op_report: bool,
}

impl VdmosGroup {
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        let mm = model;
        if e.nodes.len() >= 4 && e.nodes[3] != e.nodes[2] {
            return Err(SimError::Setup(format!(
                "{}: the vertical DMOS FET requires the source and bulk to be the same node",
                e.name
            )));
        }
        // `pchannel` is a synonym of `pchan` (oracle: coverage/models/types/types_vdmos)
        let pol = if mflag(mm, "pchan") || mflag(mm, "pchannel") {
            -1.0
        } else {
            1.0
        };
        let vm = VModel {
            pol,
            vto: mp(mm, "vto", 0.0),
            kp: mp(mm, "kp", 1.0),
            lambda: mp(mm, "lambda", 0.0),
            theta: mp(mm, "theta", 0.0),
            mtriode: mp(mm, "mtriode", 1.0),
            // `ksubthres` and `subthres` are different parameters (oracle)
            ksub: mm
                .and_then(|m| m.params.get("ksubthres").copied())
                .unwrap_or(0.0),
            subthres: mm
                .and_then(|m| m.params.get("subthres").copied())
                .unwrap_or(0.0),
            tksub1: mp(mm, "tksubthres1", 0.0),
            tksub2: mp(mm, "tksubthres2", 0.0),
            rd: mp(mm, "rd", 0.0),
            rs: mp(mm, "rs", 0.0),
            rg: mp(mm, "rg", 0.0),
            rds: mp(mm, "rds", f64::INFINITY),
            rb: mp(mm, "rb", 0.0),
            tr: [
                [mp(mm, "trd1", 0.0), mp(mm, "trd2", 0.0)],
                [mp(mm, "trs1", 0.0), mp(mm, "trs2", 0.0)],
                [mp(mm, "trg1", 0.0), mp(mm, "trg2", 0.0)],
                [mp(mm, "trb1", 0.0), mp(mm, "trb2", 0.0)],
            ],
            cgs: mp(mm, "cgs", 0.0),
            cgdmin: mp(mm, "cgdmin", 0.0),
            cgdmax: mp(mm, "cgdmax", 0.0),
            a: mp(mm, "a", 1.0),
            cjo: mp(mm, "cjo", 0.0),
            is: mp(mm, "is", 1e-14),
            n: mp(mm, "n", 1.0),
            vj: mp(mm, "vj", 1.0),
            m: mp(mm, "m", 0.5),
            fc: mp(mm, "fc", 0.5),
            tt: mp(mm, "tt", 0.0),
            bv: mp(mm, "bv", f64::INFINITY),
            ibv: mp(mm, "ibv", 1e-10),
            nbv: mp(mm, "nbv", 1.0),
            eg: mp(mm, "eg", 1.11),
            xti: mp(mm, "xti", 3.0),
            bex: mp(mm, "bex", -1.5),
            vtotc: mm.and_then(|m| m.params.get("vtotc").copied()),
            phi: mp(mm, "phi", 0.6),
            oneway: mflag(mm, "oneway"),
            nlev: mp(mm, "nlev", 2.0),
            gdsnoi: mp(mm, "gdsnoi", 1.0),
            tnom: mp(mm, "tnom", p.tnom) + junction::CTOK,
            kf: mp(mm, "kf", 0.0),
            af: mp(mm, "af", 1.0),
        };
        // L and W default to 1 (Kp used directly), but once the instance
        // gives one of them the other takes the .options defl/defw default
        // (oracle: `W=4` alone scales Kp by 4/100u)
        let (il, iw) = (param(e, &["l"]), param(e, &["w"]));
        // (the same when the model gives one: model `l=1u` alone gives
        // W/L = 100u/1u, oracle coverage/models/vdmos/vdmos_dc4)
        let (l, w) = if il.is_none() && iw.is_none() && !mgiven(mm, "l") && !mgiven(mm, "w") {
            (1.0, 1.0)
        } else {
            (
                il.unwrap_or_else(|| mp(mm, "l", p.defl)),
                iw.unwrap_or_else(|| mp(mm, "w", p.defw)),
            )
        };
        // W/L scales the channel only; m scales the channel, the body
        // diode (Is, Cjo), the capacitances and the series resistances
        // (oracle, re/docs/spec/answers.md "VDMOS l, w and m")
        let wl = w / l;
        let mult = param(e, &["m"]).unwrap_or(1.0);
        let mut d = Vdmos {
            name: e.name.clone(),
            d: e.nodes[0] as usize,
            g: e.nodes[1] as usize,
            s: e.nodes[2] as usize,
            di: e.nodes[0] as usize,
            si: e.nodes[2] as usize,
            gi: e.nodes[1] as usize,
            ba: e.nodes[2] as usize,
            mult,
            wl,
            noise_wl: iw.unwrap_or_else(|| mp(mm, "w", p.defw))
                * il.unwrap_or_else(|| mp(mm, "l", p.defl)),
            noise_l: il.unwrap_or_else(|| mp(mm, "l", p.defl)),
            mult_m: param(e, &["m"]).unwrap_or(1.0),
            rt: [0.0; 4],
            temp: param(e, &["temp"]),
            off: has_flag(e, "off"),
            m: vm,
            vt: 0.0,
            beta: 0.0,
            vto: 0.0,
            ksub: 0.0,
            t_is: 0.0,
            vj: 0.0,
            cj: 0.0,
            vcrit: 0.0,
            st: 0,
            h: H::default(),
            op: Op::default(),
        };
        d.update_temp(p.temp);
        self.devs.push(d);
        Ok(())
    }
}

impl DeviceGroup for VdmosGroup {
    fn kind(&self) -> &'static str {
        "VDMOS"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if d.m.rd > 0.0 {
                d.di = a.internal_node(format!("{}#drain", d.name));
            }
            if d.m.rs > 0.0 {
                d.si = a.internal_node(format!("{}#source", d.name));
            }
            if d.m.rg > 0.0 {
                d.gi = a.internal_node(format!("{}#gate", d.name));
            }
            if d.m.rb > 0.0 {
                d.ba = a.internal_node(format!("{}#body", d.name));
            }
            d.st = a.states(NST);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let (dp, sp, gp) = (d.di, d.si, d.gi);
            // body diode: anode = source side (n-channel), cathode = drain
            let (an, ca) = if d.m.pol > 0.0 {
                (d.ba, d.d)
            } else {
                (d.d, d.ba)
            };
            d.h = H {
                dpdp: m.entry(dp, dp),
                spsp: m.entry(sp, sp),
                dpsp: m.entry(dp, sp),
                spdp: m.entry(sp, dp),
                dpg: m.entry(dp, gp),
                spg: m.entry(sp, gp),
                gg: m.entry(gp, gp),
                gsp: m.entry(gp, sp),
                spgg: m.entry(sp, gp),
                gdp: m.entry(gp, dp),
                dpgg: m.entry(dp, gp),
                rd: m.conductance(d.d, dp),
                rs: m.conductance(d.s, sp),
                rg: m.conductance(d.g, gp),
                rb: m.conductance(d.s, d.ba),
                rds: m.conductance(d.d, d.s),
                dio: m.conductance(an, ca),
            };
        }
        Ok(())
    }
    fn load(&mut self, ck: &mut LoadCtx) {
        let gmin = ck.p.gmin;
        for d in &mut self.devs {
            let pol = d.m.pol;
            let st = d.st;
            let x = ck.x;
            let mut vgs = pol * (x[d.gi] - x[d.si]);
            let mut vds = pol * (x[d.di] - x[d.si]);
            // body diode: v = V(anode) - V(cathode) in its own polarity
            let mut vbd = pol * (x[d.ba] - x[d.d]);
            if ck.init == InitMode::Junction {
                if d.off {
                    vgs = 0.0;
                    vds = 0.0;
                } else {
                    vgs = d.vto;
                    vds = 0.0;
                }
                vbd = 0.0;
            } else {
                let s0 = &ck.st.s[0];
                let (vgs_o, vds_o, vbd_o) = (s0[st + VGS], s0[st + VDS], s0[st + VBD]);
                let (g0, d0) = (vgs, vds);
                let mut vgd = vgs - vds;
                if vds_o >= 0.0 {
                    vgs = fetlim(vgs, vgs_o, d.vto);
                    vds = vgs - vgd;
                    vds = limvds(vds, vds_o);
                } else {
                    vgd = fetlim(vgd, vgs_o - vds_o, d.vto);
                    vds = vgs - vgd;
                    vds = -limvds(-vds, -vds_o);
                    vgs = vgd + vds;
                }
                // `Is=0` removes the forward body diode: nothing to limit
                // (limiting would only crawl towards the solution)
                let (vb, lim) = if d.t_is > 0.0 {
                    pnjlim(vbd, vbd_o, d.m.n * d.vt, d.vcrit)
                } else {
                    (vbd, false)
                };
                vbd = vb;
                let cdhat =
                    s0[st + CD] + s0[st + GM] * (vgs - vgs_o) + s0[st + GDS] * (vds - vds_o);
                let idhat = s0[st + IDIO] + s0[st + GDIO] * (vbd - vbd_o);
                if lim || (g0 - vgs).abs() > 1e-9 || (d0 - vds).abs() > 1e-9 {
                    ck.noncon += 1;
                }
                d.op.id = cdhat;
                d.op.is = idhat;
            }
            let check = ck.init != InitMode::Junction;
            let (cdhat, idhat) = (d.op.id, d.op.is);
            let rev = vds < 0.0 && !d.m.oneway;
            let (cdrain, gm, gds) = if vds >= 0.0 {
                d.channel(vgs, vds)
            } else if d.m.oneway {
                (0.0, 0.0, 0.0)
            } else {
                let (c, gm, gds) = d.channel(vgs - vds, -vds);
                (-c, gm, gds)
            };
            let (idio_dc, gdio_dc) = d.diode(vbd, gmin);
            if check {
                let t1 = ck.p.reltol * cdhat.abs().max(cdrain.abs()) + ck.p.abstol;
                let t2 = ck.p.reltol * idhat.abs().max(idio_dc.abs()) + ck.p.abstol;
                if (cdhat - cdrain).abs() > t1 || (idhat - idio_dc).abs() > t2 {
                    ck.noncon += 1;
                }
            }
            // charges
            let vgd = vgs - vds;
            let dcg = d.m.cgdmax - d.m.cgdmin;
            let (qn, frac) = cgd_shape(vgd, d.m.a);
            let qgd = (d.m.cgdmin * vgd + dcg * qn) * d.mult;
            let capgd = (d.m.cgdmin + dcg * frac) * d.mult;
            let capgs = d.m.cgs * d.mult;
            let qgs = capgs * vgs;
            let (qdep, cdep) = depletion(vbd, d.cj, d.vj, d.m.m, d.m.fc);
            let qdio = qdep + d.m.tt * (idio_dc - gmin * vbd);
            let capdio = cdep + d.m.tt * (gdio_dc - gmin);
            {
                let s0 = &mut ck.st.s[0];
                s0[st + VGS] = vgs;
                s0[st + VDS] = vds;
                s0[st + VBD] = vbd;
                s0[st + CD] = cdrain;
                s0[st + GM] = gm;
                s0[st + GDS] = gds;
                s0[st + IDIO] = idio_dc;
                s0[st + GDIO] = gdio_dc;
                s0[st + QGS] = qgs;
                s0[st + QGD] = qgd;
                s0[st + QDIO] = qdio;
            }
            let ag0 = ck.integrate(st + QGS);
            ck.integrate(st + QGD);
            ck.integrate(st + QDIO);
            let s0 = &ck.st.s[0];
            let (cqgs, cqgd, cqdio) = (s0[st + QGS + 1], s0[st + QGD + 1], s0[st + QDIO + 1]);
            let (gcgs, gcgd) = (capgs * ag0, capgd * ag0);
            let idio = idio_dc + cqdio;
            let gdio = gdio_dc + capdio * ag0;
            d.op = Op {
                gm,
                gds,
                rev,
                gdio: gdio_dc,
                capdio,
                capgs,
                capgd,
                // terminal currents (into the device, real polarity); with
                // Rb = 0 LTspice reports the body-diode current multiplied by
                // m once more (oracle: m=2 reports 4x the forward current
                // while the source supplies 2x; m=0.5 gives 0.25x)
                id: pol * (cdrain - cqgd - if d.ba == d.s { idio * d.mult } else { idio }),
                ig: pol * (cqgs + cqgd),
                is: 0.0,
            };
            d.op.is = -(d.op.id + d.op.ig);
            // channel: current from di to si
            let cdreq = if vds >= 0.0 {
                pol * (cdrain - gm * vgs - gds * vds)
            } else {
                // i = -f(vgd, -vds) => di = -gm dvgd + gds dvds
                pol * (cdrain + gm * vgd - gds * vds)
            };
            ck.rhs[d.di] -= cdreq;
            ck.rhs[d.si] += cdreq;
            let h = &d.h;
            let mat = &mut *ck.mat;
            if !rev {
                // i = gm vgs + gds vds
                mat[h.dpg] += gm;
                mat[h.dpsp] -= gm + gds;
                mat[h.dpdp] += gds;
                mat[h.spg] -= gm;
                mat[h.spsp] += gm + gds;
                mat[h.spdp] -= gds;
            } else {
                // i = -gm (vg - vd) + gds (vd - vs)
                mat[h.dpg] -= gm;
                mat[h.dpdp] += gm + gds;
                mat[h.dpsp] -= gds;
                mat[h.spg] += gm;
                mat[h.spdp] -= gm + gds;
                mat[h.spsp] += gds;
            }
            // gate capacitances
            if ag0 != 0.0 {
                let ceqgs = pol * (cqgs - gcgs * vgs);
                let ceqgd = pol * (cqgd - gcgd * vgd);
                mat[h.gg] += gcgs + gcgd;
                mat[h.gsp] -= gcgs;
                mat[h.spgg] -= gcgs;
                mat[h.spsp] += gcgs;
                mat[h.gdp] -= gcgd;
                mat[h.dpgg] -= gcgd;
                mat[h.dpdp] += gcgd;
                ck.rhs[d.gi] -= ceqgs + ceqgd;
                ck.rhs[d.si] += ceqgs;
                ck.rhs[d.di] += ceqgd;
            }
            // body diode (anode/cathode by polarity)
            let (an, ca) = if pol > 0.0 { (d.ba, d.d) } else { (d.d, d.ba) };
            ck.stamp_g(&h.dio, gdio);
            ck.stamp_i(an, ca, idio - gdio * vbd);
            let gs = |r: f64| {
                if r > 0.0 && r.is_finite() {
                    1.0 / r
                } else {
                    0.0
                }
            };
            if d.di != d.d {
                ck.stamp_g(&h.rd, gs(d.rt[0]) * d.mult);
            }
            if d.si != d.s {
                ck.stamp_g(&h.rs, gs(d.rt[1]) * d.mult);
            }
            if d.gi != d.g {
                ck.stamp_g(&h.rg, gs(d.rt[2]) * d.mult);
            }
            if d.ba != d.s {
                ck.stamp_g(&h.rb, gs(d.rt[3]) * d.mult);
            }
            if d.m.rds.is_finite() {
                ck.stamp_g(&h.rds, gs(d.m.rds) * d.mult);
            }
            // LTspice shunts drain-source with gmin; the shunt current is
            // not part of the reported Id/Is (oracle: an off device at
            // Vds = 5 V draws gmin*5 V more from the supply than Id)
            ck.stamp_g(&h.rds, gmin);
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // rd/rs/rg/rb thermal (rds folded into rd), channel 8kT*gm/3,
        // flicker kf*gm^2/(f^af*Cox'*W*L) with the default oxide
        // (Tox = 100nm) and the instance W, L (defw/defl when not given;
        // oracle)
        let gs = |r: f64| {
            if r > 0.0 && r.is_finite() {
                1.0 / r
            } else {
                0.0
            }
        };
        for d in &self.devs {
            let o = &d.op;
            let mut push = |part: &'static str, a: usize, b: usize, psd: f64| {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part,
                    port: NoisePort::Current(a, b),
                    psd,
                })
            };
            let th = |on: bool, g: f64| if on { c.thermal(g) } else { 0.0 };
            push("rd", d.d, d.di, th(d.di != d.d, gs(d.rt[0]) * d.mult));
            if d.m.rds.is_finite() {
                push("rd", d.d, d.s, c.thermal(gs(d.m.rds) * d.mult));
            }
            push("rs", d.s, d.si, th(d.si != d.s, gs(d.rt[1]) * d.mult));
            push("rg", d.g, d.gi, th(d.gi != d.g, gs(d.rt[2]) * d.mult));
            push("rb", d.s, d.ba, th(d.ba != d.s, gs(d.rt[3]) * d.mult));
            // operating point in the normal-mode frame
            let s0 = &c.st.s[0];
            let (mut vgs, mut vds) = (s0[d.st + VGS], s0[d.st + VDS]);
            if vds < 0.0 {
                vgs -= vds;
                vds = -vds;
            }
            let sid = if d.m.nlev == 3.0 {
                // HSPICE-style NLEV=3 channel noise (oracle):
                // 8kT/3 * beta*Vgst * (1+a+a^2)/(1+a) * Gdsnoi,
                // a = 1 - Vds/Vgst in the linear region
                let vgst = d.vgst_eff(vgs);
                let a = if vgst > 0.0 && vds < vgst {
                    1.0 - vds / vgst
                } else {
                    0.0
                };
                8.0 / 3.0 * c.kt() * d.beta * vgst * (1.0 + a + a * a) / (1.0 + a) * d.m.gdsnoi
            } else {
                8.0 / 3.0 * c.kt() * o.gm.abs()
            };
            push("sid", d.di, d.si, sid);
            let cox_a = junction::EPS_OX / 1e-7;
            let fl = if c.freq <= 0.0 || d.m.kf == 0.0 {
                0.0
            } else if d.m.nlev < 2.0 {
                // SPICE2: Kf*Id^Af/(f*Cox'*L^2)
                let (ich, _, _) = d.channel(vgs, vds);
                d.mult_m * d.m.kf * (ich.abs() / d.mult_m).powf(d.m.af)
                    / (c.freq * cox_a * d.noise_l * d.noise_l)
            } else {
                d.m.kf * o.gm * o.gm / (d.mult_m * cox_a * d.noise_wl * c.freq.powf(d.m.af))
            };
            push("fid", d.di, d.si, fl);
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        let w = ck.omega;
        for d in &self.devs {
            let o = &d.op;
            let h = &d.h;
            let (gm, gds) = (o.gm, o.gds);
            let mat = &mut *ck.mat;
            if !o.rev {
                mat[h.dpg] += gm;
                mat[h.dpsp] -= gm + gds;
                mat[h.dpdp] += gds;
                mat[h.spg] -= gm;
                mat[h.spsp] += gm + gds;
                mat[h.spdp] -= gds;
            } else {
                mat[h.dpg] -= gm;
                mat[h.dpdp] += gm + gds;
                mat[h.dpsp] -= gds;
                mat[h.spg] += gm;
                mat[h.spdp] -= gm + gds;
                mat[h.spsp] += gds;
            }
            let ygs = Complex64::new(0.0, w * o.capgs);
            let ygd = Complex64::new(0.0, w * o.capgd);
            mat[h.gg] += ygs + ygd;
            mat[h.gsp] -= ygs;
            mat[h.spgg] -= ygs;
            mat[h.spsp] += ygs;
            mat[h.gdp] -= ygd;
            mat[h.dpgg] -= ygd;
            mat[h.dpdp] += ygd;
            // LTspice stamps the body diode's small-signal admittance
            // multiplied by m once more (oracle: AC current m^2 times that
            // of m=1, with and without Rb, while the DC current scales by m)
            ck.stamp_y(&h.dio, Complex64::new(o.gdio, w * o.capdio) * d.mult);
            let gs = |r: f64| {
                if r > 0.0 && r.is_finite() {
                    1.0 / r
                } else {
                    0.0
                }
            };
            if d.di != d.d {
                ck.stamp_g(&h.rd, gs(d.rt[0]) * d.mult);
            }
            if d.si != d.s {
                ck.stamp_g(&h.rs, gs(d.rt[1]) * d.mult);
            }
            if d.gi != d.g {
                ck.stamp_g(&h.rg, gs(d.rt[2]) * d.mult);
            }
            if d.ba != d.s {
                ck.stamp_g(&h.rb, gs(d.rt[3]) * d.mult);
            }
            if d.m.rds.is_finite() {
                ck.stamp_g(&h.rds, gs(d.m.rds) * d.mult);
            }
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            for q in [QGS, QGD, QDIO] {
                dt = dt.min(c.charge_step(d.st + q));
            }
        }
        dt
    }
    fn set_temp(&mut self, temp: f64, _p: &SimParams) {
        for d in &mut self.devs {
            d.update_temp(temp);
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            let n = dev_display(&d.name);
            for t in ["Id", "Ig", "Is"] {
                out.push(OutVar {
                    name: format!("{t}({n})"),
                    kind: VarKind::DeviceCurrent,
                });
            }
        }
    }
    fn set_op_report(&mut self, on: bool) {
        self.op_report = on;
    }
    fn eval_outputs(&self, x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            // Rds shunt current is part of the drain/source terminal currents
            let irds = if d.m.rds.is_finite() && d.m.rds > 0.0 {
                (x[d.d] - x[d.s]) / d.m.rds * d.mult
            } else {
                0.0
            };
            // At a stand-alone operating point (`.op`, the OP of `.ac`)
            // LTspice reports a gate current of -Cgd(Vgd) * 1 V/s, added to
            // Id, for either polarity; Is and the circuit are unaffected
            // (oracle, re/docs/spec/answers.md "VDMOS gate current at .op").
            let icgd = if self.op_report { d.op.capgd } else { 0.0 };
            out.push(d.op.id + irds + icgd);
            out.push(d.op.ig - icgd);
            out.push(d.op.is - irds);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let o = &d.op;
            let vgs = x[d.gi] - x[d.si];
            let vds = x[d.di] - x[d.si];
            let vgd = vgs - vds;
            let ich = if o.rev {
                -vgd * o.gm + vds * o.gds
            } else {
                vgs * o.gm + vds * o.gds
            };
            let igs = vgs * Complex64::new(0.0, w * o.capgs);
            let igd = vgd * Complex64::new(0.0, w * o.capgd);
            let vdio = if d.m.pol > 0.0 {
                x[d.ba] - x[d.d]
            } else {
                x[d.d] - x[d.ba]
            };
            let idio = vdio * Complex64::new(o.gdio, w * o.capdio) * d.mult;
            let idio_into_drain = if d.m.pol > 0.0 { -idio } else { idio };
            let irds = if d.m.rds.is_finite() && d.m.rds > 0.0 {
                (x[d.d] - x[d.s]) / d.m.rds * d.mult
            } else {
                Complex64::new(0.0, 0.0)
            };
            let id = ich - igd + idio_into_drain + irds;
            let ig = igs + igd;
            out.push(id);
            out.push(ig);
            out.push(-(id + ig));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subthres_mapping() {
        // oracle points (LTspice 26.1.1): Kp=1, Lambda=0
        for (x, k) in [(0.01, 0.125734), (0.05, 0.254183), (0.2, 0.454866)] {
            assert!((subthres_k(x) - k).abs() < 2e-6, "{x}: {}", subthres_k(x));
        }
        assert_eq!(subthres_k(1.0), subthres_k(0.5));
        assert!((subthres_k(1e-4) - 0.0272206615).abs() < 1e-12);
        assert_eq!(subthres_k(3e-6), 0.0);
    }

    #[test]
    fn diode_conductance_limit() {
        let vt = 0.025852;
        let (i1, g1) = lim_exp(1.2, 1e-6, vt);
        let (i2, g2) = lim_exp(1.3, 1e-6, vt);
        assert_eq!(g1, GMAX_DIODE);
        assert_eq!(g2, GMAX_DIODE);
        assert!(((i2 - i1) - 0.1 * GMAX_DIODE).abs() < 1.0);
        let (_, g) = lim_exp(0.5, 1e-10, vt);
        assert!(g < GMAX_DIODE);
    }

    #[test]
    fn cgd_shape_consistent() {
        let a = 0.7;
        let h = 1e-6;
        for v in [-20.0, -2.0, -0.3, 0.0, 0.2, 1.0, 5.0] {
            let (q1, _) = cgd_shape(v - h, a);
            let (q2, _) = cgd_shape(v + h, a);
            let (_, f) = cgd_shape(v, a);
            assert!(((q2 - q1) / (2.0 * h) - f).abs() < 1e-6, "v={v}");
        }
        // oracle-fitted values (Cgdmin=100p, Cgdmax=1n, A=0.7)
        let c = |v: f64| 100e-12 + 900e-12 * cgd_shape(v, 0.7).1;
        assert!((c(0.0) - 6.499139e-10).abs() < 1e-15);
        assert!((c(-1.0) - 4.361073e-10).abs() < 1e-15);
        assert!((c(2.0) - 9.598632e-10).abs() < 1e-15);
    }
}
