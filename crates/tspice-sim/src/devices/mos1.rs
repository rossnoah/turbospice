//! MOSFET level 1: Shichman–Hodges with body effect and channel-length
//! modulation (SPICE3 MOS1), bulk junction diodes and depletion
//! capacitances, overlap capacitances and Meyer gate capacitances (when
//! `Tox` is given).

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::junction::{self, depletion, fetlim, limvds, pnjlim};
use super::{DeviceGroup, has_flag, mgiven, mp, mpa, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

#[derive(Debug, Clone)]
struct MModel {
    pol: f64,
    vto: f64,
    kp: f64,
    gamma: f64,
    phi: f64,
    lambda: f64,
    rd: f64,
    rs: f64,
    rsh: f64,
    cbd: f64,
    cbs: f64,
    cbd_given: bool,
    cbs_given: bool,
    is: f64,
    js: f64,
    n: f64,
    pb: f64,
    cgso: f64,
    cgdo: f64,
    cgbo: f64,
    cj: f64,
    mj: f64,
    cjsw: f64,
    mjsw: f64,
    tox: Option<f64>,
    ld: f64,
    fc: f64,
    tnom: f64,
    kf: f64,
    af: f64,
}

impl MModel {
    fn new(m: Option<&Model>, p: &SimParams) -> Self {
        let pol = if m.is_some_and(|m| m.kind.eq_ignore_ascii_case("pmos")) {
            -1.0
        } else {
            1.0
        };
        let tox = m
            .and_then(|m| m.params.get("tox").copied())
            .filter(|t| *t > 0.0);
        let cox = tox.map(|t| junction::EPS_OX / t);
        let uo = mpa(m, &["uo", "u0"], 600.0);
        let kp = if mgiven(m, "kp") {
            mp(m, "kp", 2e-5)
        } else if let Some(c) = cox {
            uo * 1e-4 * c
        } else {
            2e-5
        };
        let mut gamma = mp(m, "gamma", 0.0);
        let mut phi = mp(m, "phi", 0.6);
        let nsub = mp(m, "nsub", 0.0);
        let tnom = mp(m, "tnom", p.tnom) + junction::CTOK;
        if nsub > 0.0 {
            let vt = junction::vt(tnom);
            if !mgiven(m, "phi") {
                phi = (2.0 * vt * (nsub * 1e6 / 1.45e16).ln()).max(0.1);
            }
            if !mgiven(m, "gamma")
                && let Some(c) = cox
            {
                gamma = (2.0 * junction::EPS_SI * junction::CHARGE * nsub * 1e6).sqrt() / c;
            }
        }
        Self {
            pol,
            vto: mpa(m, &["vto", "vt0"], 0.0),
            kp,
            gamma,
            phi,
            lambda: mp(m, "lambda", 0.0),
            rd: mp(m, "rd", 0.0),
            rs: mp(m, "rs", 0.0),
            rsh: mp(m, "rsh", 0.0),
            cbd: mp(m, "cbd", 0.0),
            cbs: mp(m, "cbs", 0.0),
            cbd_given: mgiven(m, "cbd"),
            cbs_given: mgiven(m, "cbs"),
            is: mp(m, "is", 1e-14),
            js: mp(m, "js", 0.0),
            n: mp(m, "n", 1.0),
            pb: mp(m, "pb", 0.8),
            cgso: mp(m, "cgso", 0.0),
            cgdo: mp(m, "cgdo", 0.0),
            cgbo: mp(m, "cgbo", 0.0),
            cj: mp(m, "cj", 0.0),
            mj: mp(m, "mj", 0.5),
            cjsw: mp(m, "cjsw", 0.0),
            mjsw: mp(m, "mjsw", 0.5),
            tox,
            ld: mp(m, "ld", 0.0),
            fc: mp(m, "fc", 0.5),
            tnom,
            kf: mp(m, "kf", 0.0),
            af: mp(m, "af", 1.0),
        }
    }
}

#[derive(Debug, Clone, Default)]
struct Op {
    gm: f64,
    gds: f64,
    gmbs: f64,
    gbd: f64,
    gbs: f64,
    capbd: f64,
    capbs: f64,
    capgs: f64,
    capgd: f64,
    capgb: f64,
    rev: bool,
    id: f64,
    ig: f64,
    ib: f64,
}

#[derive(Debug, Clone, Default)]
struct H {
    dd: usize,
    gg: usize,
    ss: usize,
    bb: usize,
    dpdp: usize,
    spsp: usize,
    ddp: usize,
    gb: usize,
    gdp: usize,
    gsp: usize,
    ssp: usize,
    bdp: usize,
    bsp: usize,
    dpsp: usize,
    dpd: usize,
    bg: usize,
    dpg: usize,
    spg: usize,
    sps: usize,
    dpb: usize,
    spb: usize,
    spdp: usize,
}

#[derive(Debug, Clone)]
struct Mos {
    name: String,
    d: usize,
    g: usize,
    s: usize,
    b: usize,
    di: usize,
    si: usize,
    w: f64,
    leff: f64,
    mult: f64,
    ad: f64,
    as_: f64,
    pd: f64,
    ps: f64,
    gdpr: f64,
    gspr: f64,
    temp: Option<f64>,
    off: bool,
    m: MModel,
    vt: f64,
    beta: f64,
    vto: f64,
    phi: f64,
    isd: f64,
    iss: f64,
    pb: f64,
    czbd: f64,
    czbs: f64,
    czbdsw: f64,
    czbssw: f64,
    cox: f64,
    vcrit: f64,
    st: usize,
    h: H,
    op: Op,
}

const VBD: usize = 0;
const VBS: usize = 1;
const VGS: usize = 2;
const VDS: usize = 3;
const CBD: usize = 4;
const CBS: usize = 5;
const CD: usize = 6;
const GM: usize = 7;
const GDS: usize = 8;
const GMBS: usize = 9;
const GBD: usize = 10;
const GBS: usize = 11;
const CAPGS: usize = 12; // half Meyer caps (SPICE3 DEVqmeyer convention)
const CAPGD: usize = 13;
const CAPGB: usize = 14;
const VGB: usize = 15;
const QBD: usize = 16;
const QBS: usize = 18;
const QGS: usize = 20;
const QGD: usize = 22;
const QGB: usize = 24;
const NST: usize = 26;

/// Meyer gate capacitances (half values), Meyer 1971 / SPICE `DEVqmeyer`.
fn qmeyer(vgs: f64, vgd: f64, von: f64, vdsat: f64, phi: f64, cox: f64) -> (f64, f64, f64) {
    let vgst = vgs - von;
    let (capgs, capgd, capgb);
    if vgst <= -phi {
        capgb = cox / 2.0;
        capgs = 0.0;
        capgd = 0.0;
    } else if vgst <= -phi / 2.0 {
        capgb = -vgst * cox / (2.0 * phi);
        capgs = 0.0;
        capgd = 0.0;
    } else if vgst <= 0.0 {
        capgb = -vgst * cox / (2.0 * phi);
        capgs = vgst * cox / (1.5 * phi) + cox / 3.0;
        capgd = 0.0;
    } else {
        let vds = vgs - vgd;
        if vdsat <= vds {
            capgs = cox / 3.0;
            capgd = 0.0;
            capgb = 0.0;
        } else {
            let vddif = 2.0 * vdsat - vds;
            let vddif1 = vdsat - vds;
            let vddif2 = vddif * vddif;
            capgd = cox * (1.0 - vdsat * vdsat / vddif2) / 3.0;
            capgs = cox * (1.0 - vddif1 * vddif1 / vddif2) / 3.0;
            capgb = 0.0;
        }
    }
    (capgs, capgd, capgb)
}

impl Mos {
    fn update_temp(&mut self, global: f64) {
        let t = self.temp.unwrap_or(global) + junction::CTOK;
        let m = &self.m;
        let tnom = m.tnom;
        self.vt = junction::vt(t);
        let ratio = t / tnom;
        let kp = m.kp * ratio.powf(-1.5);
        // surface potential and threshold temperature dependence (SPICE3 mos1temp)
        let vtnom = junction::vt(tnom);
        let eg_nom = junction::egfet(tnom);
        let eg = junction::egfet(t);
        let pbfact = -2.0
            * self.vt
            * (1.5 * ratio.ln()
                + junction::CHARGE
                    * (-eg / (2.0 * junction::BOLTZ * t)
                        + eg_nom / (2.0 * junction::BOLTZ * tnom)));
        let _ = vtnom;
        let phio = (m.phi - 0.0) / ratio;
        let phi_t = if (t - tnom).abs() < 1e-12 {
            m.phi
        } else {
            ratio * phio + pbfact
        };
        let vbi = m.vto - m.pol * m.gamma * m.phi.sqrt();
        let vbi_t = if (t - tnom).abs() < 1e-12 {
            vbi
        } else {
            vbi + m.pol * (eg_nom - eg) / 2.0 + m.pol * (phi_t - m.phi) / 2.0
        };
        self.vto = vbi_t + m.pol * m.gamma * phi_t.sqrt();
        self.phi = phi_t;
        self.beta = kp * self.w / self.leff * self.mult;
        let isfac = if (t - tnom).abs() < 1e-12 {
            1.0
        } else {
            ((-eg / self.vt) + eg_nom / vtnom).exp()
        };
        if m.js > 0.0 && (self.ad > 0.0 || self.as_ > 0.0) {
            self.isd = m.js * self.ad * isfac * self.mult;
            self.iss = m.js * self.as_ * isfac * self.mult;
        } else {
            self.isd = m.is * isfac * self.mult;
            self.iss = m.is * isfac * self.mult;
        }
        let (pb, _) = junction::junction_temp(m.pb, 0.0, m.mj, tnom, t);
        self.pb = pb;
        let cbd = if m.cbd_given { m.cbd } else { m.cj * self.ad };
        let cbs = if m.cbs_given { m.cbs } else { m.cj * self.as_ };
        self.czbd = junction::junction_temp(m.pb, cbd, m.mj, tnom, t).1 * self.mult;
        self.czbs = junction::junction_temp(m.pb, cbs, m.mj, tnom, t).1 * self.mult;
        self.czbdsw =
            junction::junction_temp(m.pb, m.cjsw * self.pd, m.mjsw, tnom, t).1 * self.mult;
        self.czbssw =
            junction::junction_temp(m.pb, m.cjsw * self.ps, m.mjsw, tnom, t).1 * self.mult;
        self.cox = m
            .tox
            .map(|tox| junction::EPS_OX / tox * self.w * self.leff * self.mult)
            .unwrap_or(0.0);
        self.vcrit = junction::vcrit(self.vt, self.iss.max(1e-30));
    }

    fn bulk_diode(&self, v: f64, isat: f64, gmin: f64) -> (f64, f64) {
        let vte = self.m.n * self.vt;
        let e = (v / vte).min(700.0).exp();
        (isat * (e - 1.0) + gmin * v, isat * e / vte + gmin)
    }
}

#[derive(Debug, Default)]
pub struct Mos1Group {
    devs: Vec<Mos>,
}

impl Mos1Group {
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        if e.nodes.len() < 4 {
            return Err(SimError::Setup(format!("{}: MOSFET needs 4 nodes", e.name)));
        }
        let mm = MModel::new(model, p);
        let level = model
            .and_then(|m| m.params.get("level").copied())
            .unwrap_or(1.0);
        if level != 1.0 {
            return Err(SimError::Unsupported(format!(
                "{}: MOSFET level {level}",
                e.name
            )));
        }
        let l = param(e, &["l"]).unwrap_or_else(|| mp(model, "l", p.defl));
        let w = param(e, &["w"]).unwrap_or_else(|| mp(model, "w", p.defw));
        let ad = param(e, &["ad"]).unwrap_or_else(|| mp(model, "ad", p.defad));
        let as_ = param(e, &["as"]).unwrap_or_else(|| mp(model, "as", p.defas));
        let pd = param(e, &["pd"]).unwrap_or_else(|| mp(model, "pd", 0.0));
        let ps = param(e, &["ps"]).unwrap_or_else(|| mp(model, "ps", 0.0));
        let nrd = param(e, &["nrd"]).unwrap_or_else(|| mp(model, "nrd", 0.0));
        let nrs = param(e, &["nrs"]).unwrap_or_else(|| mp(model, "nrs", 0.0));
        let mult = param(e, &["m"]).unwrap_or(1.0);
        let rd = if mm.rd > 0.0 { mm.rd } else { mm.rsh * nrd };
        let rs = if mm.rs > 0.0 { mm.rs } else { mm.rsh * nrs };
        let leff = (l - 2.0 * mm.ld).max(1e-12);
        let mut d = Mos {
            name: e.name.clone(),
            d: e.nodes[0] as usize,
            g: e.nodes[1] as usize,
            s: e.nodes[2] as usize,
            b: e.nodes[3] as usize,
            di: e.nodes[0] as usize,
            si: e.nodes[2] as usize,
            w,
            leff,
            mult,
            ad,
            as_,
            pd,
            ps,
            gdpr: if rd > 0.0 { mult / rd } else { 0.0 },
            gspr: if rs > 0.0 { mult / rs } else { 0.0 },
            temp: param(e, &["temp"]),
            off: has_flag(e, "off"),
            m: mm,
            vt: 0.0,
            beta: 0.0,
            vto: 0.0,
            phi: 0.0,
            isd: 0.0,
            iss: 0.0,
            pb: 0.0,
            czbd: 0.0,
            czbs: 0.0,
            czbdsw: 0.0,
            czbssw: 0.0,
            cox: 0.0,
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

/// `TSPICE_DEBUG_DEV` (read once).
fn debug_dev() -> bool {
    static D: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *D.get_or_init(|| std::env::var_os("TSPICE_DEBUG_DEV").is_some())
}

#[allow(clippy::too_many_arguments)]
fn stamp<T>(
    mat: &mut [T],
    h: &H,
    gdpr: f64,
    gspr: f64,
    gm: f64,
    gds: f64,
    gmbs: f64,
    gbd: T,
    gbs: T,
    gcgs: T,
    gcgd: T,
    gcgb: T,
    rev: bool,
) where
    T: Copy
        + std::ops::AddAssign
        + std::ops::SubAssign
        + std::ops::Add<Output = T>
        + std::ops::Neg<Output = T>
        + std::ops::Sub<Output = T>
        + From<f64>,
{
    let f = T::from;
    let (xnrm, xrev) = if rev { (0.0, 1.0) } else { (1.0, 0.0) };
    mat[h.dd] += f(gdpr);
    mat[h.gg] += gcgd + gcgs + gcgb;
    mat[h.ss] += f(gspr);
    mat[h.bb] += gbd + gbs + gcgb;
    mat[h.dpdp] += f(gdpr + gds + xrev * (gm + gmbs)) + gbd + gcgd;
    mat[h.spsp] += f(gspr + gds + xnrm * (gm + gmbs)) + gbs + gcgs;
    mat[h.ddp] -= f(gdpr);
    mat[h.gb] -= gcgb;
    mat[h.gdp] -= gcgd;
    mat[h.gsp] -= gcgs;
    mat[h.ssp] -= f(gspr);
    mat[h.bg] -= gcgb;
    mat[h.bdp] -= gbd;
    mat[h.bsp] -= gbs;
    mat[h.dpd] -= f(gdpr);
    mat[h.dpg] += f((xnrm - xrev) * gm) - gcgd;
    mat[h.dpb] += -gbd + f((xnrm - xrev) * gmbs);
    mat[h.dpsp] += f(-gds - xnrm * (gm + gmbs));
    mat[h.spg] += f(-(xnrm - xrev) * gm) - gcgs;
    mat[h.sps] -= f(gspr);
    mat[h.spb] += -gbs - f((xnrm - xrev) * gmbs);
    mat[h.spdp] += f(-gds - xrev * (gm + gmbs));
}

impl DeviceGroup for Mos1Group {
    fn kind(&self) -> &'static str {
        "M"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if d.gdpr > 0.0 {
                d.di = a.internal_node(format!("{}#drain", d.name));
            }
            if d.gspr > 0.0 {
                d.si = a.internal_node(format!("{}#source", d.name));
            }
            d.st = a.states(NST);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let (dn, g, s, b, dp, sp) = (d.d, d.g, d.s, d.b, d.di, d.si);
            d.h = H {
                dd: m.entry(dn, dn),
                gg: m.entry(g, g),
                ss: m.entry(s, s),
                bb: m.entry(b, b),
                dpdp: m.entry(dp, dp),
                spsp: m.entry(sp, sp),
                ddp: m.entry(dn, dp),
                gb: m.entry(g, b),
                gdp: m.entry(g, dp),
                gsp: m.entry(g, sp),
                ssp: m.entry(s, sp),
                bdp: m.entry(b, dp),
                bsp: m.entry(b, sp),
                dpsp: m.entry(dp, sp),
                dpd: m.entry(dp, dn),
                bg: m.entry(b, g),
                dpg: m.entry(dp, g),
                spg: m.entry(sp, g),
                sps: m.entry(sp, s),
                dpb: m.entry(dp, b),
                spb: m.entry(sp, b),
                spdp: m.entry(sp, dp),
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
            let mut vbs = pol * (x[d.b] - x[d.si]);
            let mut vgs = pol * (x[d.g] - x[d.si]);
            let mut vds = pol * (x[d.di] - x[d.si]);
            if ck.init == InitMode::Junction {
                if d.off {
                    vbs = 0.0;
                    vgs = 0.0;
                    vds = 0.0;
                } else {
                    vbs = -1.0;
                    vgs = d.vto * pol;
                    vds = 0.0;
                }
            } else {
                let s0 = &ck.st.s[0];
                let (vbs_o, vgs_o, vds_o) = (s0[st + VBS], s0[st + VGS], s0[st + VDS]);
                let vbd_o = vbs_o - vds_o;
                let vgd_o = vgs_o - vds_o;
                let von = pol * d.vto; // approximate von for limiting
                let (gs0, ds0, bs0) = (vgs, vds, vbs);
                let mut vgd = vgs - vds;
                if vds_o >= 0.0 {
                    vgs = fetlim(vgs, vgs_o, von);
                    vds = vgs - vgd;
                    vds = limvds(vds, vds_o);
                    vgd = vgs - vds;
                } else {
                    vgd = fetlim(vgd, vgd_o, von);
                    vds = vgs - vgd;
                    vds = -limvds(-vds, -vds_o);
                    vgs = vgd + vds;
                }
                let lim;
                if vds >= 0.0 {
                    (vbs, lim) = pnjlim(vbs, vbs_o, d.vt, d.vcrit);
                } else {
                    let (vbd, l) = pnjlim(vbs - vds, vbd_o, d.vt, d.vcrit);
                    lim = l;
                    vbs = vbd + vds;
                }
                if lim
                    || (gs0 - vgs).abs() > 1e-9
                    || (ds0 - vds).abs() > 1e-9
                    || (bs0 - vbs).abs() > 1e-9
                {
                    if debug_dev() {
                        eprintln!(
                            "{} lim {lim} vgs {gs0}->{vgs} vds {ds0}->{vds} vbs {bs0}->{vbs}",
                            d.name
                        );
                    }
                    ck.noncon += 1;
                }
                // drain-current convergence check
                let cdhat = if vds_o >= 0.0 {
                    s0[st + CD] - s0[st + GBD] * (vbs - vds - vbd_o)
                        + s0[st + GMBS] * (vbs - vbs_o)
                        + s0[st + GM] * (vgs - vgs_o)
                        + s0[st + GDS] * (vds - vds_o)
                } else {
                    s0[st + CD]
                        - (s0[st + GBD] - s0[st + GMBS]) * (vbs - vds - vbd_o)
                        - s0[st + GM] * (vgd - vgd_o)
                        + s0[st + GDS] * (vds - vds_o)
                };
                d.op.id = cdhat;
            }
            let check = ck.init != InitMode::Junction;
            let cdhat = d.op.id;
            let vbd = vbs - vds;
            let vgd = vgs - vds;
            let vgb = vgs - vbs;
            let (cbs_dc, gbs_dc) = d.bulk_diode(vbs, d.iss, gmin);
            let (cbd_dc, gbd_dc) = d.bulk_diode(vbd, d.isd, gmin);
            let rev = vds < 0.0;
            let (vgs_m, vds_m, vbs_m) = if rev {
                (vgd, -vds, vbd)
            } else {
                (vgs, vds, vbs)
            };
            // Shichman-Hodges
            let phi = d.phi;
            let gamma = d.m.gamma;
            let sarg = if vbs_m <= 0.0 {
                (phi - vbs_m).sqrt()
            } else {
                let s = phi.sqrt();
                (s - vbs_m / (s + s)).max(0.0)
            };
            let vbi = pol * d.vto - gamma * phi.sqrt();
            let von = vbi + gamma * sarg;
            let vgst = vgs_m - von;
            let vdsat = vgst.max(0.0);
            let arg = if sarg > 0.0 {
                gamma / (sarg + sarg)
            } else {
                0.0
            };
            let (cdrain, gm, gds, gmbs) = if vgst <= 0.0 {
                (0.0, 0.0, 0.0, 0.0)
            } else {
                let lam = d.m.lambda;
                let betap = d.beta * (1.0 + lam * vds_m);
                if vgst <= vds_m {
                    let cd = betap * vgst * vgst * 0.5;
                    let gm = betap * vgst;
                    let gds = lam * d.beta * vgst * vgst * 0.5;
                    (cd, gm, gds, gm * arg)
                } else {
                    let cd = betap * vds_m * (vgst - 0.5 * vds_m);
                    let gm = betap * vds_m;
                    let gds = betap * (vgst - vds_m) + lam * d.beta * vds_m * (vgst - 0.5 * vds_m);
                    (cd, gm, gds, gm * arg)
                }
            };
            // LTspice adds gmin across drain-source (observed with the oracle)
            let gds = gds + gmin;
            let cdrain = cdrain + gmin * vds_m;
            let mode = if rev { -1.0 } else { 1.0 };
            let cd_dc = mode * cdrain - cbd_dc;
            if check {
                let tol = ck.p.reltol * cdhat.abs().max(cd_dc.abs()) + ck.p.abstol;
                if (cdhat - cd_dc).abs() > tol {
                    if debug_dev() {
                        eprintln!("{} cdhat {cdhat} cd {cd_dc}", d.name);
                    }
                    ck.noncon += 1;
                }
            }
            // --- capacitances
            let (qbd, capbd) = {
                let (q1, c1) = depletion(vbd, d.czbd, d.pb, d.m.mj, d.m.fc);
                let (q2, c2) = depletion(vbd, d.czbdsw, d.pb, d.m.mjsw, d.m.fc);
                (q1 + q2, c1 + c2)
            };
            let (qbs, capbs) = {
                let (q1, c1) = depletion(vbs, d.czbs, d.pb, d.m.mj, d.m.fc);
                let (q2, c2) = depletion(vbs, d.czbssw, d.pb, d.m.mjsw, d.m.fc);
                (q1 + q2, c1 + c2)
            };
            let (hgs, hgd, hgb) = if d.cox > 0.0 {
                if rev {
                    let (a, b, c) = qmeyer(vgd, vgs, von, vdsat, phi, d.cox);
                    (b, a, c)
                } else {
                    qmeyer(vgs, vgd, von, vdsat, phi, d.cox)
                }
            } else {
                (0.0, 0.0, 0.0)
            };
            let ovgs = d.m.cgso * d.w * d.mult;
            let ovgd = d.m.cgdo * d.w * d.mult;
            let ovgb = d.m.cgbo * d.leff * d.mult;
            let tran = ck.is_tran();
            let (capgs, capgd, capgb) = {
                let s1 = &ck.st.s[1];
                if tran {
                    (
                        hgs + s1[st + CAPGS] + ovgs,
                        hgd + s1[st + CAPGD] + ovgd,
                        hgb + s1[st + CAPGB] + ovgb,
                    )
                } else {
                    (2.0 * hgs + ovgs, 2.0 * hgd + ovgd, 2.0 * hgb + ovgb)
                }
            };
            {
                let s1v = (
                    ck.st.s[1][st + VGS],
                    ck.st.s[1][st + VDS],
                    ck.st.s[1][st + VGB],
                );
                let s1q = (
                    ck.st.s[1][st + QGS],
                    ck.st.s[1][st + QGD],
                    ck.st.s[1][st + QGB],
                );
                let s0 = &mut ck.st.s[0];
                s0[st + VBS] = vbs;
                s0[st + VGS] = vgs;
                s0[st + VDS] = vds;
                s0[st + VBD] = vbd;
                s0[st + VGB] = vgb;
                s0[st + CBD] = cbd_dc;
                s0[st + CBS] = cbs_dc;
                s0[st + CD] = cd_dc;
                s0[st + GM] = gm;
                s0[st + GDS] = gds;
                s0[st + GMBS] = gmbs;
                s0[st + GBD] = gbd_dc;
                s0[st + GBS] = gbs_dc;
                s0[st + CAPGS] = hgs;
                s0[st + CAPGD] = hgd;
                s0[st + CAPGB] = hgb;
                s0[st + QBD] = qbd;
                s0[st + QBS] = qbs;
                if tran {
                    let vgd1 = s1v.0 - s1v.1;
                    s0[st + QGS] = s1q.0 + capgs * (vgs - s1v.0);
                    s0[st + QGD] = s1q.1 + capgd * (vgd - vgd1);
                    s0[st + QGB] = s1q.2 + capgb * (vgb - s1v.2);
                } else {
                    s0[st + QGS] = capgs * vgs;
                    s0[st + QGD] = capgd * vgd;
                    s0[st + QGB] = capgb * vgb;
                }
            }
            let ag0 = ck.integrate(st + QBD);
            ck.integrate(st + QBS);
            ck.integrate(st + QGS);
            ck.integrate(st + QGD);
            ck.integrate(st + QGB);
            let s0 = &ck.st.s[0];
            let (cqbd, cqbs, cqgs, cqgd, cqgb) = (
                s0[st + QBD + 1],
                s0[st + QBS + 1],
                s0[st + QGS + 1],
                s0[st + QGD + 1],
                s0[st + QGB + 1],
            );
            let (mut cbd, mut gbd, mut cbs, mut gbs) = (cbd_dc, gbd_dc, cbs_dc, gbs_dc);
            let (mut gcgs, mut gcgd, mut gcgb) = (0.0, 0.0, 0.0);
            let (mut ceqgs, mut ceqgd, mut ceqgb) = (0.0, 0.0, 0.0);
            if ag0 != 0.0 {
                cbd += cqbd;
                gbd += capbd * ag0;
                cbs += cqbs;
                gbs += capbs * ag0;
                gcgs = capgs * ag0;
                gcgd = capgd * ag0;
                gcgb = capgb * ag0;
                ceqgs = cqgs - gcgs * vgs;
                ceqgd = cqgd - gcgd * vgd;
                ceqgb = cqgb - gcgb * vgb;
            }
            d.op = Op {
                gm,
                gds,
                gmbs,
                gbd: gbd_dc,
                gbs: gbs_dc,
                capbd,
                capbs,
                capgs,
                capgd,
                capgb,
                rev,
                id: pol * (mode * cdrain - cbd - cqgd),
                ig: pol * (cqgs + cqgd + cqgb),
                ib: pol * (cbs + cbd - cqgb),
            };
            let ceqbs = pol * (cbs - gbs * vbs);
            let ceqbd = pol * (cbd - gbd * vbd);
            let cdreq = if !rev {
                pol * (cdrain - gds * vds - gm * vgs - gmbs * vbs)
            } else {
                -pol * (cdrain - gds * (-vds) - gm * vgd - gmbs * vbd)
            };
            ck.rhs[d.g] -= pol * (ceqgs + ceqgb + ceqgd);
            ck.rhs[d.b] -= ceqbs + ceqbd - pol * ceqgb;
            ck.rhs[d.di] += ceqbd - cdreq + pol * ceqgd;
            ck.rhs[d.si] += cdreq + ceqbs + pol * ceqgs;
            stamp(
                ck.mat, &d.h, d.gdpr, d.gspr, gm, gds, gmbs, gbd, gbs, gcgs, gcgd, gcgb, rev,
            );
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // rd/rs thermal, channel 8kT*gm/3; flicker (oracle, sim2/noise_mos,
        // noise_mix): kf*gm^2/(Cox'*W*Leff*f^af)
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
            push(
                "rd",
                d.d,
                d.di,
                if d.di != d.d { c.thermal(d.gdpr) } else { 0.0 },
            );
            push(
                "rs",
                d.s,
                d.si,
                if d.si != d.s { c.thermal(d.gspr) } else { 0.0 },
            );
            push("rg", d.g, d.g, 0.0);
            push("rb", d.b, d.b, 0.0);
            push("sid", d.di, d.si, 8.0 / 3.0 * c.kt() * o.gm.abs());
            let coxa = d.m.tox.map(|t| junction::EPS_OX / t).unwrap_or(0.0);
            let fl = if coxa > 0.0 && d.leff > 0.0 && c.freq > 0.0 && d.m.kf != 0.0 {
                d.m.kf * o.gm * o.gm * d.mult / (coxa * d.w * d.leff * c.freq.powf(d.m.af))
            } else {
                0.0
            };
            push("fid", d.di, d.si, fl);
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        let w = ck.omega;
        for d in &self.devs {
            let o = &d.op;
            let c = |g: f64, cap: f64| Complex64::new(g, w * cap);
            stamp(
                ck.mat,
                &d.h,
                d.gdpr,
                d.gspr,
                o.gm,
                o.gds,
                o.gmbs,
                c(o.gbd, o.capbd),
                c(o.gbs, o.capbs),
                c(0.0, o.capgs),
                c(0.0, o.capgd),
                c(0.0, o.capgb),
                o.rev,
            );
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            for q in [QBD, QBS, QGS, QGD, QGB] {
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
            for t in ["Id", "Ig", "Ib", "Is"] {
                out.push(OutVar {
                    name: format!("{t}({n})"),
                    kind: VarKind::DeviceCurrent,
                });
            }
        }
    }
    fn eval_outputs(&self, _x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let o = &d.op;
            out.push(o.id);
            out.push(o.ig);
            out.push(o.ib);
            out.push(-(o.id + o.ig + o.ib));
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let o = &d.op;
            let vgs = x[d.g] - x[d.si];
            let vds = x[d.di] - x[d.si];
            let vbs = x[d.b] - x[d.si];
            let vgd = vgs - vds;
            let vbd = vbs - vds;
            let vgb = vgs - vbs;
            let j = |c: f64| Complex64::new(0.0, w * c);
            let ich = if o.rev {
                -(vgd * o.gm + vbd * o.gmbs) + vds * o.gds
            } else {
                vgs * o.gm + vbs * o.gmbs + vds * o.gds
            };
            let ibd = vbd * Complex64::new(o.gbd, w * o.capbd);
            let ibs = vbs * Complex64::new(o.gbs, w * o.capbs);
            let igs = vgs * j(o.capgs);
            let igd = vgd * j(o.capgd);
            let igb = vgb * j(o.capgb);
            let id = ich - ibd - igd;
            let ig = igs + igd + igb;
            let ib = ibs + ibd - igb;
            out.push(id);
            out.push(ig);
            out.push(ib);
            out.push(-(id + ig + ib));
        }
    }
}
