//! Monolithic MOSFETs, SPICE levels 1, 2, 3 and 6.
//!
//! The device shell (terminal resistances, Newton limiting, bulk junction
//! diodes and depletion capacitances, overlap capacitances, stamping) is
//! shared; the drain current comes from the level's equations:
//!
//! * level 1: Shichman-Hodges with body effect and channel-length
//!   modulation (SPICE3 MOS1);
//! * level 2, 3, 6: [`super::mos_eq`] (ported from Berkeley SPICE3).
//!
//! Model preprocessing (VTO/KP/PHI/GAMMA from NSUB, TOX, ... and the
//! temperature dependence) follows SPICE3 `mos{1,2,3,6}temp.c`.
//! Intrinsic gate capacitance: Meyer (SPICE3 `DEVqmeyer`) when `Tox` is
//! given (always for levels 2 and 3, whose `Tox` defaults to 1e-7).

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::junction::{self, BOLTZ, CHARGE, EPS_OX, EPS_SI, KOQ, REFTEMP, depletion};
use super::junction::{fetlim, limvds, pnjlim};
use super::mos_charge::{ChargePar, charges};
use super::mos_eq::{ChanOut, Mos2Par, Mos3Par, Mos6Par, moseq2, moseq3, moseq6};
use super::{DeviceGroup, has_flag, mgiven, mp, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Level {
    L1,
    L2,
    L3,
    L6,
}

/// Model card after SPICE3 preprocessing (temperature independent part).
#[derive(Debug, Clone)]
struct MModel {
    level: Level,
    pol: f64,
    vto: f64,
    kp: f64,
    gamma: f64,
    phi: f64,
    lambda: f64,
    rd: f64,
    rs: f64,
    rd_given: bool,
    rs_given: bool,
    rsh: f64,
    rg: f64,
    rb: f64,
    rds: f64,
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
    /// Oxide capacitance per area (F/m^2); 0 when there is no oxide.
    cox_a: f64,
    /// Intrinsic capacitances enabled.
    caps: bool,
    /// Cox' used by the flicker-noise formulas: the table default Tox=1e-7
    /// applies here even when it does not enable the capacitances
    /// (oracle, coverage mos1_noise_kf).
    noise_cox_a: f64,
    ld: f64,
    wd: f64,
    fc: f64,
    /// Bulk-junction transit time (levels 1-3; LTspice extension).
    tt: f64,
    /// Kelvin.
    tnom: f64,
    /// `t_abs` / `t_rel_gobal` device-temperature overrides.
    mtemp: (Option<f64>, f64),
    kf: f64,
    af: f64,
    /// Noise model selector `nlev` (default 2) and `gdsnoi`.
    nlev: f64,
    gdsnoi: f64,
    uo: f64,
    /// Body coefficient of the charge model (levels 1-3).
    k1: f64,
    // level 2/3
    nsub: f64,
    nfs: f64,
    xj: f64,
    xd: f64,
    alpha: f64,
    ucrit: f64,
    uexp: f64,
    vmax: f64,
    neff: f64,
    delta: f64,
    theta: f64,
    eta: f64,
    kappa: f64,
    narrow3: f64,
    // level 6
    kv: f64,
    nv: f64,
    kc: f64,
    nc: f64,
    gamma1: f64,
    sigma: f64,
    lambda0: f64,
    lambda1: f64,
}

/// Silicon band gap (SPICE3 MOS formula).
fn egfet(t: f64) -> f64 {
    1.16 - (7.02e-4 * t * t) / (t + 1108.0)
}

/// `pbfact` of SPICE3 (surface/junction potential temperature shift).
pub(crate) fn pbfact(t: f64) -> f64 {
    let vt = KOQ * t;
    let fact = t / REFTEMP;
    let kt = BOLTZ * t;
    let arg = -egfet(t) / (kt + kt) + 1.115_087_7 / (BOLTZ * (REFTEMP + REFTEMP));
    -2.0 * vt * (1.5 * fact.ln() + CHARGE * arg)
}

impl MModel {
    fn new(m: Option<&Model>, p: &SimParams) -> Result<Self, String> {
        let l = m
            .and_then(|m| m.params.get("level").copied())
            .unwrap_or(1.0);
        let level = [
            (1.0, Level::L1),
            (2.0, Level::L2),
            (3.0, Level::L3),
            (6.0, Level::L6),
        ]
        .into_iter()
        .find(|(n, _)| *n == l)
        .map(|(_, lv)| lv)
        .ok_or_else(|| format!("MOSFET level {l}"))?;
        let pol = if m.is_some_and(|m| m.kind.eq_ignore_ascii_case("pmos")) {
            -1.0
        } else {
            1.0
        };
        // At level 2 LTspice accepts `tnom` (alias `tref`) but not
        // `t_measured`, `t_abs` or `t_rel_gobal`: those are ignored there
        // (oracle, coverage mos2_temp1)
        let tnom = if level == Level::L2 {
            m.and_then(|m| m.params.get("tnom").or_else(|| m.params.get("tref")))
                .copied()
                .unwrap_or(p.tnom)
        } else {
            mp(m, "tnom", p.tnom)
        } + junction::CTOK;
        let vtnom = KOQ * tnom;
        let egfet1 = egfet(tnom);
        // oxide: levels 2/3 default Tox = 1e-7, levels 1/6 have none
        let tox_given = m.and_then(|m| super::lookup(m, "tox")).filter(|t| *t > 0.0);
        let tox = match level {
            Level::L2 | Level::L3 => Some(tox_given.unwrap_or(1e-7)),
            _ => tox_given,
        };
        let cox_a = tox.map(|t| EPS_OX / t).unwrap_or(0.0);
        let uo = mp(m, "uo", 600.0);
        let kp_given = mgiven(m, "kp");
        let mut kp = mp(m, "kp", 2e-5);
        if !kp_given && cox_a > 0.0 {
            kp = uo * 1e-4 * cox_a;
        }
        let mut phi = mp(m, "phi", 0.6);
        let mut gamma = mp(m, "gamma", 0.0);
        let mut vto = mp(m, "vto", 0.0);
        let nsub = mp(m, "nsub", 0.0);
        let mut xd = 0.0;
        let mut alpha = 0.0;
        let nsub_used = nsub > 0.0 && (cox_a > 0.0 || matches!(level, Level::L2 | Level::L3));
        if nsub_used {
            // intrinsic density: level 3 uses ni(Tnom) (as SPICE3), others 1.45e16
            let ni = 1.45e16;
            if nsub * 1e6 > ni {
                if !mgiven(m, "phi") {
                    phi = (2.0 * vtnom * (nsub * 1e6 / ni).ln()).max(0.1);
                }
                let fermis = pol * 0.5 * phi;
                let mut wkfng = 3.2;
                let tpg = mp(m, "tpg", 1.0);
                if tpg != 0.0 {
                    let fermig = pol * tpg * 0.5 * egfet1;
                    wkfng = 3.25 + 0.5 * egfet1 - fermig;
                }
                let wkfngs = wkfng - (3.25 + 0.5 * egfet1 + fermis);
                if !mgiven(m, "gamma") && cox_a > 0.0 {
                    gamma = (2.0 * EPS_SI * CHARGE * nsub * 1e6).sqrt() / cox_a;
                }
                if !mgiven(m, "vto") && cox_a > 0.0 {
                    let nss = mp(m, "nss", 0.0);
                    let vfb = wkfngs - nss * 1e4 * CHARGE / cox_a;
                    vto = vfb + pol * (gamma * phi.sqrt() + phi);
                }
                alpha = (EPS_SI + EPS_SI) / (CHARGE * nsub * 1e6);
                xd = alpha.sqrt();
            } else {
                return Err("Nsub < Ni".into());
            }
        }
        if phi <= 0.0 {
            return Err("Phi is not positive".into());
        }
        let mjsw_default = match level {
            Level::L2 | Level::L3 => 0.33,
            _ => 0.5,
        };
        let delta = mp(m, "delta", 0.0);
        let narrow3 = if cox_a > 0.0 {
            delta * 0.5 * std::f64::consts::PI * EPS_SI / cox_a
        } else {
            0.0
        };
        let lambda = mp(m, "lambda", 0.0);
        let kc = if mgiven(m, "kc") {
            mp(m, "kc", 5e-5)
        } else if cox_a > 0.0 {
            0.5 * uo * cox_a * 1e-4
        } else {
            5e-5
        };
        let _ = egfet1;
        Ok(Self {
            level,
            pol,
            vto,
            kp,
            gamma,
            phi,
            lambda,
            rd: mp(m, "rd", 0.0),
            rs: mp(m, "rs", 0.0),
            rd_given: mgiven(m, "rd"),
            rs_given: mgiven(m, "rs"),
            rsh: mp(m, "rsh", 0.0),
            rg: mp(m, "rg", 0.0),
            rb: mp(m, "rb", 0.0),
            rds: mp(m, "rds", 0.0),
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
            mjsw: mp(m, "mjsw", mjsw_default),
            cox_a,
            caps: cox_a > 0.0,
            noise_cox_a: EPS_OX / tox.unwrap_or(1e-7),
            ld: mp(m, "ld", 0.0),
            wd: mp(m, "wd", mp(m, "dw", 0.0)),
            fc: mp(m, "fc", 0.5),
            tt: if level == Level::L6 {
                0.0
            } else {
                mp(m, "tt", 0.0)
            },
            tnom,
            // level 2 ignores t_abs / t_rel_gobal (see tnom above; levels
            // 1, 3 and 6 honour them)
            mtemp: if level == Level::L2 {
                (None, 0.0)
            } else {
                super::model_temp(m)
            },
            kf: mp(m, "kf", 0.0),
            af: mp(m, "af", 1.0),
            nlev: mp(m, "nlev", 2.0),
            gdsnoi: mp(m, "gdsnoi", 1.0),
            uo,
            k1: mp(m, "k1", 0.25),
            nsub: if nsub_used { nsub } else { 0.0 },
            nfs: mp(m, "nfs", 0.0),
            xj: mp(m, "xj", 0.0),
            xd,
            alpha,
            ucrit: mp(m, "ucrit", 1e4),
            uexp: mp(m, "uexp", 0.0),
            vmax: mp(m, "vmax", 0.0),
            neff: mp(m, "neff", 1.0),
            delta,
            theta: mp(m, "theta", 0.0),
            eta: mp(m, "eta", 0.0),
            kappa: mp(m, "kappa", 0.2),
            narrow3,
            kv: mp(m, "kv", 2.0),
            nv: mp(m, "nv", 0.5),
            kc,
            nc: mp(m, "nc", 1.0),
            gamma1: mp(m, "gamma1", 0.0),
            // LTspice accepts `Sigma` but it has no effect (oracle, level 6)
            sigma: 0.0,
            lambda0: mp(m, "lambda0", lambda),
            lambda1: mp(m, "lambda1", 0.0),
        })
    }
}

/// Level-specific channel constants at the device temperature.
#[derive(Debug, Clone)]
enum Chan {
    L1 { beta: f64 },
    L2(Mos2Par),
    L3(Mos3Par),
    L6(Mos6Par),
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
    /// Gate-charge matrix (rows g, d, b; columns d/dvgs, d/dvds, d/dvbs),
    /// overlaps included, when `charge`.
    cm: [[f64; 3]; 3],
    charge: bool,
    rev: bool,
    id: f64,
    ig: f64,
    ib: f64,
    /// Bulk-source junction current without its gmin shunt (level 6 report).
    ibs: f64,
    /// Polarity-normalized turn-on voltage of the last evaluation.
    von: f64,
    /// Channel current and (vgs, vds) in the normal-mode frame (noise).
    ich: f64,
    nvgs: f64,
    nvds: f64,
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
    rg: [usize; 4],
    rb: [usize; 4],
    rds: [usize; 4],
    /// Full (g, d', s', b) x (g, d', s', b) block for the charge model.
    m4: [[usize; 4]; 4],
}

#[derive(Debug, Clone)]
struct Mos {
    name: String,
    /// External terminals.
    d: usize,
    g: usize,
    s: usize,
    b: usize,
    /// Internal nodes (equal to the external ones without resistances).
    di: usize,
    si: usize,
    gi: usize,
    bi: usize,
    w: f64,
    l: f64,
    leff: f64,
    weff: f64,
    mult: f64,
    ad: f64,
    as_: f64,
    pd: f64,
    ps: f64,
    gdpr: f64,
    gspr: f64,
    temp: Option<f64>,
    off: bool,
    ic: [Option<f64>; 3],
    m: MModel,
    vt: f64,
    /// SPICE `tVto`, `tPhi`, `tVbi` (signed like the model card).
    vto: f64,
    phi: f64,
    vbi: f64,
    chan: Chan,
    isd: f64,
    iss: f64,
    pb: f64,
    czbd: f64,
    czbs: f64,
    czbdsw: f64,
    czbssw: f64,
    /// Total oxide capacitance (with multiplier).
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

/// Meyer gate capacitances (half values: the stamped capacitance is the sum
/// of this and the previous time point's), Meyer 1971 / SPICE `DEVqmeyer`.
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
        let t = super::device_temp(self.temp, self.m.mtemp, global) + junction::CTOK;
        let m = &self.m;
        let tnom = m.tnom;
        let vt = KOQ * t;
        self.vt = vt;
        let vtnom = KOQ * tnom;
        let fact1 = tnom / REFTEMP;
        let fact2 = t / REFTEMP;
        let ratio = t / tnom;
        let ratio4 = ratio * ratio.sqrt();
        let egfet1 = egfet(tnom);
        let eg = egfet(t);
        let pbfact1 = pbfact(tnom);
        let pbf = pbfact(t);
        let same = (t - tnom).abs() < 1e-12;
        let kp_t = m.kp / ratio4;
        let uo_t = m.uo / ratio4;
        let phio = (m.phi - pbfact1) / fact1;
        let phi_t = if same { m.phi } else { fact2 * phio + pbf };
        let vbi = m.vto - m.pol * m.gamma * m.phi.sqrt()
            + 0.5 * (egfet1 - eg)
            + m.pol * 0.5 * (phi_t - m.phi);
        let vbi = if same {
            m.vto - m.pol * m.gamma * m.phi.sqrt()
        } else {
            vbi
        };
        self.phi = phi_t;
        self.vbi = vbi;
        // phi(T) < 0 far above room temperature: no body term (instead of
        // NaN; oracle: levels 3 and 6 run at 300-500 C)
        self.vto = vbi + m.pol * m.gamma * phi_t.max(0.0).sqrt();
        let isfac = if same {
            1.0
        } else {
            (-eg / vt + egfet1 / vtnom).exp()
        };
        if m.js > 0.0 && self.ad > 0.0 && self.as_ > 0.0 {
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
        let leff = self.leff;
        let weff = self.weff;
        // the charge model uses the drawn width (oracle: `Wd` leaves the
        // capacitances unchanged)
        self.cox = if m.caps {
            m.cox_a * self.w * leff * self.mult
        } else {
            0.0
        };
        let vbi_n = m.pol * vbi;
        self.chan = match m.level {
            Level::L1 => Chan::L1 {
                beta: kp_t * weff / leff * self.mult,
            },
            Level::L2 => Chan::L2(Mos2Par {
                phi: phi_t,
                vbi: vbi_n,
                gamma: m.gamma,
                nsub: m.nsub,
                xd: m.xd,
                xj: m.xj,
                nfs: m.nfs,
                leff,
                w: weff,
                cox_a: m.cox_a,
                ucrit: m.ucrit,
                uexp: m.uexp,
                uo: m.uo,
                vmax: m.vmax,
                neff: m.neff,
                lambda: m.lambda,
                beta: kp_t * weff / leff * self.mult,
                pb,
                delta: m.delta,
            }),
            Level::L3 => Chan::L3(Mos3Par {
                phi: phi_t,
                vbi: vbi_n,
                gamma: m.gamma,
                xj: m.xj,
                xd: m.xd,
                alpha: m.alpha,
                ld: m.ld,
                narrow: m.narrow3,
                weff,
                leff,
                eta: m.eta,
                cox_a: m.cox_a,
                nfs: m.nfs,
                theta: m.theta,
                us0: uo_t,
                vmax: m.vmax,
                kappa: m.kappa,
                beta: kp_t * weff / leff * self.mult,
                classic_clm: false,
            }),
            Level::L6 => Chan::L6(Mos6Par {
                phi: phi_t,
                vbi: vbi_n,
                gamma: m.gamma,
                gamma1: m.gamma1,
                sigma: m.sigma,
                kv: m.kv,
                nv: m.nv,
                betac: m.kc / ratio4 * weff / leff * self.mult,
                nc: m.nc,
                lambda0: m.lambda0,
                lambda1: m.lambda1,
            }),
        };
        self.vcrit = junction::vcrit(vt, self.iss.max(1e-30));
    }

    fn bulk_diode(&self, v: f64, isat: f64, gmin: f64) -> (f64, f64) {
        let vte = self.m.n * self.vt;
        if self.m.level == Level::L6 && v <= 0.0 {
            // level 6 keeps SPICE2's linearized reverse junction (oracle)
            let g = isat / vte;
            return (g * v + gmin * v, g + gmin);
        }
        let e = (v / vte).min(700.0).exp();
        (isat * (e - 1.0) + gmin * v, isat * e / vte + gmin)
    }

    /// Channel current in normal-mode coordinates.
    fn channel(&self, vgs: f64, vds: f64, vbs: f64) -> ChanOut {
        match &self.chan {
            Chan::L1 { beta } => {
                let phi = self.phi;
                let gamma = self.m.gamma;
                let sarg = if vbs <= 0.0 {
                    (phi - vbs).sqrt()
                } else {
                    let s = phi.sqrt();
                    (s - vbs / (s + s)).max(0.0)
                };
                let von = self.m.pol * self.vbi + gamma * sarg;
                let vgst = vgs - von;
                let vdsat = vgst.max(0.0);
                let arg = if sarg > 0.0 {
                    gamma / (sarg + sarg)
                } else {
                    0.0
                };
                let mut o = ChanOut {
                    von,
                    vdsat,
                    ..Default::default()
                };
                if vgst > 0.0 {
                    let lam = self.m.lambda;
                    let betap = beta * (1.0 + lam * vds);
                    if vgst <= vds {
                        o.cdrain = betap * vgst * vgst * 0.5;
                        o.gm = betap * vgst;
                        o.gds = lam * beta * vgst * vgst * 0.5;
                    } else {
                        o.cdrain = betap * vds * (vgst - 0.5 * vds);
                        o.gm = betap * vds;
                        o.gds = betap * (vgst - vds) + lam * beta * vds * (vgst - 0.5 * vds);
                    }
                    o.gmbs = o.gm * arg;
                }
                o
            }
            Chan::L2(p) => moseq2(p, vgs, vds, vbs, self.vt),
            Chan::L3(p) => moseq3(p, vgs, vds, vbs, self.vt),
            Chan::L6(p) => moseq6(p, vgs, vds, vbs),
        }
    }
}

#[derive(Debug, Default)]
pub struct MosGroup {
    devs: Vec<Mos>,
    /// `.options cshuntintern` is set: the terminal currents follow
    /// LTspice's attribution of the internal-node shunt capacitance current
    /// (oracle, re/docs/spec/answers.md "cshuntintern terminal currents").
    shunt_int: bool,
}

/// HSPICE NLEV=3 channel-noise density.
fn nlev3(c: &NoiseCtx, beta: f64, o: &Op, gdsnoi: f64) -> f64 {
    let vgst = o.nvgs - o.von;
    if vgst <= 0.0 {
        return 0.0;
    }
    let a = if o.nvds < vgst {
        1.0 - o.nvds / vgst
    } else {
        0.0
    };
    8.0 / 3.0 * c.kt() * beta * vgst * (1.0 + a + a * a) / (1.0 + a) * gdsnoi
}

/// Monolithic MOSFET levels that [`MosGroup`] simulates.
pub fn supports_level(level: f64) -> bool {
    [1.0, 2.0, 3.0, 6.0].contains(&level)
}

impl MosGroup {
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        self.shunt_int |= p.cshunt_int > 0.0;
        if e.nodes.len() < 4 {
            return Err(SimError::Setup(format!("{}: MOSFET needs 4 nodes", e.name)));
        }
        let mm = MModel::new(model, p).map_err(|msg| {
            if msg.starts_with("MOSFET level") {
                SimError::Unsupported(format!("{}: {msg}", e.name))
            } else {
                SimError::Setup(format!("{}: {msg}", e.name))
            }
        })?;
        let l = param(e, &["l"]).unwrap_or_else(|| mp(model, "l", p.defl));
        let w = param(e, &["w"]).unwrap_or_else(|| mp(model, "w", p.defw));
        let ad = param(e, &["ad"]).unwrap_or_else(|| mp(model, "ad", p.defad));
        let as_ = param(e, &["as"]).unwrap_or_else(|| mp(model, "as", p.defas));
        let pd = param(e, &["pd"]).unwrap_or_else(|| mp(model, "pd", 0.0));
        let ps = param(e, &["ps"]).unwrap_or_else(|| mp(model, "ps", 0.0));
        let nrd = param(e, &["nrd"]).unwrap_or_else(|| mp(model, "nrd", 0.0));
        let nrs = param(e, &["nrs"]).unwrap_or_else(|| mp(model, "nrs", 0.0));
        let mult = param(e, &["m"]).unwrap_or(1.0);
        let rd = if mm.rd_given { mm.rd } else { mm.rsh * nrd };
        let rs = if mm.rs_given { mm.rs } else { mm.rsh * nrs };
        let leff = (l - 2.0 * mm.ld).max(1e-12);
        let weff = (w - 2.0 * mm.wd).max(1e-12);
        let ic = [
            param(e, &["ic1", "icvds"]),
            param(e, &["ic2", "icvgs"]),
            param(e, &["ic3", "icvbs"]),
        ];
        let mut d = Mos {
            name: e.name.clone(),
            d: e.nodes[0] as usize,
            g: e.nodes[1] as usize,
            s: e.nodes[2] as usize,
            b: e.nodes[3] as usize,
            di: e.nodes[0] as usize,
            si: e.nodes[2] as usize,
            gi: e.nodes[1] as usize,
            bi: e.nodes[3] as usize,
            w,
            l,
            leff,
            weff,
            mult,
            ad,
            as_,
            pd,
            ps,
            gdpr: if rd > 0.0 { mult / rd } else { 0.0 },
            gspr: if rs > 0.0 { mult / rs } else { 0.0 },
            temp: param(e, &["temp"]),
            off: has_flag(e, "off"),
            ic,
            m: mm,
            vt: 0.0,
            vto: 0.0,
            phi: 0.0,
            vbi: 0.0,
            chan: Chan::L1 { beta: 0.0 },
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
        let _ = d.l;
        d.update_temp(p.temp);
        d.op.von = d.m.pol * d.vto;
        self.devs.push(d);
        Ok(())
    }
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

/// Rows (g, d, s, b) of a gate-charge matrix given for (g, d, b).
fn charge_rows(cm: &[[f64; 3]; 3]) -> [[f64; 3]; 4] {
    let s: [f64; 3] = std::array::from_fn(|j| -(cm[0][j] + cm[1][j] + cm[2][j]));
    [cm[0], cm[1], s, cm[2]]
}

/// Capacitances of one charge row w.r.t. the node voltages (g, d', s', b).
fn charge_cols(row: &[f64; 3]) -> [f64; 4] {
    [row[0], row[1], -(row[0] + row[1] + row[2]), row[2]]
}

fn gr(r: f64, mult: f64) -> f64 {
    if r > 0.0 && r.is_finite() {
        mult / r
    } else {
        0.0
    }
}

impl DeviceGroup for MosGroup {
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
            if d.m.rg > 0.0 {
                d.gi = a.internal_node(format!("{}#gate", d.name));
            }
            if d.m.rb > 0.0 {
                d.bi = a.internal_node(format!("{}#bulk", d.name));
            }
            d.st = a.states(NST);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let (dn, s, dp, sp) = (d.d, d.s, d.di, d.si);
            let (g, b) = (d.gi, d.bi);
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
                rg: m.conductance(d.g, d.gi),
                rb: m.conductance(d.b, d.bi),
                rds: m.conductance(d.di, d.si),
                m4: {
                    let n = [g, dp, sp, b];
                    std::array::from_fn(|i| std::array::from_fn(|j| m.entry(n[i], n[j])))
                },
            };
        }
        Ok(())
    }
    fn load(&mut self, ck: &mut LoadCtx) {
        for d in &mut self.devs {
            // the junction and drain-source gmin shunts scale with the
            // instance multiplier like the rest of the device (oracle,
            // coverage mos1_dc7/m_mult: Ib = m*gmin*V)
            let gmin = ck.p.gmin * d.mult;
            let pol = d.m.pol;
            let st = d.st;
            // the first iteration of a time step is linearized at the
            // linear extrapolation of the device voltages, not at the node
            // predictor (oracle: single-device level 1/2 transients follow
            // LTspice's time grid exactly this way, with the quadratic node
            // predictor they leave it at the first sharp corner)
            let x = ck.x_lin.unwrap_or(ck.x);
            let mut vbs = pol * (x[d.bi] - x[d.si]);
            let mut vgs = pol * (x[d.gi] - x[d.si]);
            let mut vds = pol * (x[d.di] - x[d.si]);
            if ck.init == InitMode::Junction {
                if d.off {
                    vbs = 0.0;
                    vgs = 0.0;
                    vds = 0.0;
                } else {
                    let [icd, icg, icb] = d.ic;
                    if icd.is_some() || icg.is_some() || icb.is_some() {
                        vds = pol * icd.unwrap_or(0.0);
                        vgs = pol * icg.unwrap_or(0.0);
                        vbs = pol * icb.unwrap_or(0.0);
                    } else {
                        vbs = -1.0;
                        vgs = d.vto * pol;
                        vds = 0.0;
                    }
                }
            } else {
                let s0 = &ck.st.s[0];
                let (vbs_o, vgs_o, vds_o) = (s0[st + VBS], s0[st + VGS], s0[st + VDS]);
                let vbd_o = vbs_o - vds_o;
                let vgd_o = vgs_o - vds_o;
                let von = d.op.von;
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
            let co = if rev {
                d.channel(vgd, -vds, vbd)
            } else {
                d.channel(vgs, vds, vbs)
            };
            let (nvgs, nvds) = if rev { (vgd, -vds) } else { (vgs, vds) };
            let ich = co.cdrain;
            let ChanOut {
                cdrain,
                gm,
                gds,
                gmbs,
                von,
                vdsat,
            } = co;
            // LTspice adds gmin across drain-source for levels 1-3 (oracle;
            // level 6 does not)
            let gds_min = if d.m.level == Level::L6 { 0.0 } else { gmin };
            // the small-signal (AC) gds leaves the gmin shunt out (oracle)
            let gds_ac = gds;
            let gds = gds + gds_min;
            let cdrain = cdrain + gds_min * vds.abs();
            let mode = if rev { -1.0 } else { 1.0 };
            let cd_dc = mode * cdrain - cbd_dc;
            if check {
                let tol = ck.p.reltol * cdhat.abs().max(cd_dc.abs()) + ck.p.abstol;
                if (cdhat - cd_dc).abs() > tol {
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
            // diffusion charge tt*I of the bulk junctions, the gmin shunt
            // included (oracle, coverage mos1_ac2: C = tt*gmin at reverse
            // bias)
            let (qbd, capbd) = (qbd + d.m.tt * cbd_dc, capbd + d.m.tt * gbd_dc);
            let (qbs, capbs) = (qbs + d.m.tt * cbs_dc, capbs + d.m.tt * gbs_dc);
            let ovgs = d.m.cgso * d.weff * d.mult;
            let ovgd = d.m.cgdo * d.weff * d.mult;
            let ovgb = d.m.cgbo * d.leff * d.mult;
            let tran = ck.is_tran();
            // Gate charge: the charge model (levels 1-3, overlaps included in
            // the matrix) or Meyer capacitances (level 6).
            let charge_model = d.m.level != Level::L6;
            let mut cm = [[0.0f64; 3]; 3];
            let (mut hgs, mut hgd, mut hgb) = (0.0, 0.0, 0.0);
            let (mut capgs, mut capgd, mut capgb) = (0.0, 0.0, 0.0);
            if charge_model {
                let mut q = [0.0f64; 3];
                if d.cox > 0.0 {
                    // LTspice applies the polarity twice to the flat-band
                    // voltage of the charge model: vfb = type*(type*vbi - phi)
                    // (oracle, PMOS capacitance matrices); same as SPICE for NMOS
                    let vfb = pol * (pol * d.vbi - d.phi);
                    let p = ChargePar {
                        cox: d.cox,
                        vbi: vfb + d.phi,
                        phi: d.phi,
                        k1: d.m.k1,
                        exact: tran && ck.p.smooth_charge,
                    };
                    if !rev {
                        let ch = charges(&p, vgs, vds, vbs);
                        q = ch.q;
                        cm = ch.c;
                    } else {
                        // swapped roles: the computed "source" charge sits on
                        // the drain; inputs are (vgd, vsd, vbd)
                        let ch = charges(&p, vgd, -vds, vbd);
                        let qs = -(ch.q[0] + ch.q[1] + ch.q[2]);
                        let cs: [f64; 3] =
                            std::array::from_fn(|j| -(ch.c[0][j] + ch.c[1][j] + ch.c[2][j]));
                        q = [ch.q[0], qs, ch.q[2]];
                        for (i, r) in [ch.c[0], cs, ch.c[2]].into_iter().enumerate() {
                            cm[i] = [r[0], -r[0] - r[1] - r[2], r[2]];
                        }
                    }
                }
                q[0] += ovgs * vgs + ovgd * vgd + ovgb * vgb;
                q[1] -= ovgd * vgd;
                q[2] -= ovgb * vgb;
                cm[0][0] += ovgs + ovgd + ovgb;
                cm[0][1] -= ovgd;
                cm[0][2] -= ovgb;
                cm[1][0] -= ovgd;
                cm[1][1] += ovgd;
                cm[2][0] -= ovgb;
                cm[2][2] += ovgb;
                let s0 = &mut ck.st.s[0];
                s0[st + QGS] = q[0];
                s0[st + QGD] = q[1];
                s0[st + QGB] = q[2];
            } else {
                (hgs, hgd, hgb) = if d.cox > 0.0 {
                    if rev {
                        let (a, b, c) = qmeyer(vgd, vgs, von, vdsat, d.phi, d.cox);
                        (b, a, c)
                    } else {
                        qmeyer(vgs, vgd, von, vdsat, d.phi, d.cox)
                    }
                } else {
                    (0.0, 0.0, 0.0)
                };
                let s1 = &ck.st.s[1];
                (capgs, capgd, capgb) = if tran {
                    (
                        hgs + s1[st + CAPGS] + ovgs,
                        hgd + s1[st + CAPGD] + ovgd,
                        hgb + s1[st + CAPGB] + ovgb,
                    )
                } else {
                    (2.0 * hgs + ovgs, 2.0 * hgd + ovgd, 2.0 * hgb + ovgb)
                };
                let s1v = (s1[st + VGS], s1[st + VDS], s1[st + VGB]);
                let s1q = (s1[st + QGS], s1[st + QGD], s1[st + QGB]);
                let s0 = &mut ck.st.s[0];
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
            {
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
            }
            let ag0 = ck.integrate(st + QBD);
            ck.integrate(st + QBS);
            ck.integrate(st + QGS);
            ck.integrate(st + QGD);
            ck.integrate(st + QGB);
            let s0 = &ck.st.s[0];
            let (cqbd, cqbs, cq0, cq1, cq2) = (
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
                if !charge_model {
                    gcgs = capgs * ag0;
                    gcgd = capgd * ag0;
                    gcgb = capgb * ag0;
                    ceqgs = cq0 - gcgs * vgs;
                    ceqgd = cq1 - gcgd * vgd;
                    ceqgb = cq2 - gcgb * vgb;
                }
            }
            // terminal currents of the gate charge network (into g, d, s, b)
            let (ig_c, id_c, ib_c) = if charge_model {
                (cq0, cq1, cq2)
            } else {
                // level 6 reports Id without the gate-capacitance current
                // (oracle)
                (cq0 + cq1 + cq2, 0.0, -cq2)
            };
            let is_c = if charge_model {
                -(cq0 + cq1 + cq2)
            } else {
                -cq0
            };
            let rds_g = gr(d.m.rds, d.mult);
            let irds = rds_g * (x[d.di] - x[d.si]);
            // level 6 reports its junction currents without the gmin shunts
            // (they are separate elements in LTspice; oracle)
            let (gmin_d, gmin_b) = if d.m.level == Level::L6 {
                (gmin * vbd, gmin * (vbd + vbs))
            } else {
                (0.0, 0.0)
            };
            let _ = is_c;
            d.op = Op {
                gm,
                gds: gds_ac,
                gmbs,
                gbd: gbd_dc,
                gbs: gbs_dc,
                capbd,
                capbs,
                capgs,
                capgd,
                capgb,
                cm,
                charge: charge_model,
                rev,
                id: pol * (mode * cdrain - cbd + gmin_d + id_c) + irds,
                ig: pol * ig_c,
                ib: pol * (cbs + cbd - gmin_b + ib_c),
                ibs: pol * (cbs - gmin * vbs),
                von,
                ich,
                nvgs,
                nvds,
            };
            let ceqbs = pol * (cbs - gbs * vbs);
            let ceqbd = pol * (cbd - gbd * vbd);
            let cdreq = if !rev {
                pol * (cdrain - gds * vds - gm * vgs - gmbs * vbs)
            } else {
                -pol * (cdrain - gds * (-vds) - gm * vgd - gmbs * vbd)
            };
            ck.rhs[d.gi] -= pol * (ceqgs + ceqgb + ceqgd);
            ck.rhs[d.bi] -= ceqbs + ceqbd - pol * ceqgb;
            ck.rhs[d.di] += ceqbd - cdreq + pol * ceqgd;
            ck.rhs[d.si] += cdreq + ceqbs + pol * ceqgs;
            stamp(
                ck.mat, &d.h, d.gdpr, d.gspr, gm, gds, gmbs, gbd, gbs, gcgs, gcgd, gcgb, rev,
            );
            if charge_model && ag0 != 0.0 {
                let nodes = [d.gi, d.di, d.si, d.bi];
                let rows = charge_rows(&cm);
                let cqs = [cq0, cq1, -(cq0 + cq1 + cq2), cq2];
                for (i, row) in rows.iter().enumerate() {
                    let lin = row[0] * vgs + row[1] * vds + row[2] * vbs;
                    ck.rhs[nodes[i]] -= pol * (cqs[i] - ag0 * lin);
                    let cols = charge_cols(row);
                    for (j, c) in cols.iter().enumerate() {
                        ck.mat[d.h.m4[i][j]] += ag0 * c;
                    }
                }
            }
            if d.gi != d.g {
                ck.stamp_g(&d.h.rg, gr(d.m.rg, d.mult));
            }
            if d.bi != d.b {
                ck.stamp_g(&d.h.rb, gr(d.m.rb, d.mult));
            }
            if rds_g > 0.0 {
                ck.stamp_g(&d.h.rds, rds_g);
            }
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
            push(
                "rg",
                d.g,
                d.gi,
                if d.gi != d.g {
                    c.thermal(gr(d.m.rg, d.mult))
                } else {
                    0.0
                },
            );
            push(
                "rb",
                d.b,
                d.bi,
                if d.bi != d.b {
                    c.thermal(gr(d.m.rb, d.mult))
                } else {
                    0.0
                },
            );
            // channel noise: 8kT*gm/3, or with nlev=3 the HSPICE form
            // 8kT/3*beta*Vgst*(1+a+a^2)/(1+a)*gdsnoi, a = 1 - Vds/Vgst in the
            // linear region (LTspice's level 3 has it only in the linear
            // region; oracle)
            let sid = if d.m.nlev == 3.0 {
                match &d.chan {
                    Chan::L1 { beta } => nlev3(c, *beta, o, d.m.gdsnoi),
                    Chan::L2(p) => nlev3(c, p.beta, o, d.m.gdsnoi),
                    // level 3: the same form in the linear region, nothing
                    // in saturation (oracle, coverage mos3_noise_gdsnoi and
                    // conformance/mos/noise_nlev3)
                    Chan::L3(p) if o.nvds < o.nvgs - o.von => nlev3(c, p.beta, o, d.m.gdsnoi),
                    Chan::L3(_) => 0.0,
                    Chan::L6(_) => 8.0 / 3.0 * c.kt() * o.gm.abs(),
                }
            } else {
                8.0 / 3.0 * c.kt() * o.gm.abs()
            };
            push("sid", d.di, d.si, sid);
            let coxa = d.m.noise_cox_a;
            let fl = if coxa <= 0.0 || d.leff <= 0.0 || c.freq <= 0.0 || d.m.kf == 0.0 {
                0.0
            } else if d.m.nlev < 1.0 {
                // SPICE2: kf*Id^af/(f*Cox'*Leff^2) (oracle)
                d.mult * d.m.kf * (o.ich.abs() / d.mult).powf(d.m.af)
                    / (c.freq * coxa * d.leff * d.leff)
            } else if d.m.nlev < 2.0 {
                // nlev=1: the area form kf*Id^af/(f*Cox'*Weff*Leff) (oracle,
                // coverage mos{1,2,3}_noise_nlev: W/L = 10 gives exactly 10x)
                d.mult * d.m.kf * (o.ich.abs() / d.mult).powf(d.m.af)
                    / (c.freq * coxa * d.weff * d.leff)
            } else {
                d.m.kf * o.gm * o.gm / (d.mult * coxa * d.weff * d.leff * c.freq.powf(d.m.af))
            };
            push("fid", d.di, d.si, fl);
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        let w = ck.omega;
        for d in &self.devs {
            let o = &d.op;
            if d.m.level == Level::L6 {
                // LTspice's level 6 has no small-signal model: it contributes
                // nothing to .ac (oracle: all terminal currents are zero).
                // The terminal resistances stay so internal nodes are tied.
                let z = Complex64::new(0.0, 0.0);
                stamp(
                    ck.mat, &d.h, d.gdpr, d.gspr, 0.0, 0.0, 0.0, z, z, z, z, z, false,
                );
                if d.gi != d.g {
                    ck.stamp_g(&d.h.rg, gr(d.m.rg, d.mult));
                }
                if d.bi != d.b {
                    ck.stamp_g(&d.h.rb, gr(d.m.rb, d.mult));
                }
                continue;
            }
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
            if o.charge {
                for (i, row) in charge_rows(&o.cm).iter().enumerate() {
                    for (j, c) in charge_cols(row).iter().enumerate() {
                        ck.mat[d.h.m4[i][j]] += Complex64::new(0.0, w * c);
                    }
                }
            }
            if d.gi != d.g {
                ck.stamp_g(&d.h.rg, gr(d.m.rg, d.mult));
            }
            if d.bi != d.b {
                ck.stamp_g(&d.h.rb, gr(d.m.rb, d.mult));
            }
            let rds_g = gr(d.m.rds, d.mult);
            if rds_g > 0.0 {
                ck.stamp_g(&d.h.rds, rds_g);
            }
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            // charge model: LTspice's step control uses the gate and drain
            // charges, and the bulk charge only for level 1 (oracle time
            // points: level 2 charge_tran without it, a level-1 Tox=10n
            // inverter with it)
            let qs: &[usize] = if d.op.charge && d.m.level != Level::L1 {
                &[QBD, QBS, QGS, QGD]
            } else {
                &[QBD, QBS, QGS, QGD, QGB]
            };
            for &q in qs {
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
    fn eval_outputs(&self, x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let o = &d.op;
            // LTspice's level 6 reports Is with the sign of the bulk-source
            // junction current flipped (oracle)
            let mut is = if d.m.level == Level::L6 {
                -(o.id + o.ig + o.ib) + 2.0 * o.ibs
            } else {
                -(o.id + o.ig + o.ib)
            };
            let mut id = o.id;
            // with `cshuntintern` Id and Is are the currents through Rd and
            // Rs, so they carry the shunt current of the internal node; Ig
            // and Ib stay the device's own (oracle: a level-1 MOS with
            // Rd=10 Rs=5 and cshuntintern=1n in a transient). Without Rs, Is
            // closes KCL with the Rd current (oracle: level 1 with Rd=20
            // only reports Is = -Id; with Rs only, Id stays the device's)
            if self.shunt_int {
                if d.di != d.d {
                    id = d.gdpr * (x[d.d] - x[d.di]);
                }
                if d.si != d.s {
                    is = d.gspr * (x[d.s] - x[d.si]);
                } else {
                    is -= id - o.id;
                }
            }
            out.push(id);
            out.push(o.ig);
            out.push(o.ib);
            out.push(is);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let o = &d.op;
            if d.m.level == Level::L6 {
                out.extend([Complex64::new(0.0, 0.0); 4]);
                continue;
            }
            let vgs = x[d.gi] - x[d.si];
            let vds = x[d.di] - x[d.si];
            let vbs = x[d.bi] - x[d.si];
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
            let irds = (x[d.di] - x[d.si]) * gr(d.m.rds, d.mult);
            // gate charge network currents into (g, d, b)
            let (qg, qd, qb) = if o.charge {
                let r = |i: usize| j(o.cm[i][0]) * vgs + j(o.cm[i][1]) * vds + j(o.cm[i][2]) * vbs;
                (r(0), r(1), r(2))
            } else {
                (igs + igd + igb, -igd, -igb)
            };
            let mut id = ich - ibd + qd + irds;
            let ig = qg;
            let mut ib = ibs + ibd + qb;
            let mut is = -(id + ig + ib);
            // with `cshuntintern` the small-signal Id and Is are the
            // currents through Rd and Rs and Ib closes KCL, so the shunt
            // current of the internal nodes shows in Ib (oracle: a level-1
            // MOS with Rd=10 Rs=5 and cshuntintern=1n, bulk grounded, at 1
            // and 100 MHz)
            if self.shunt_int {
                if d.di != d.d {
                    id = (x[d.d] - x[d.di]) * d.gdpr;
                }
                if d.si != d.s {
                    is = (x[d.s] - x[d.si]) * d.gspr;
                }
                ib = -(id + ig + is);
            }
            out.push(id);
            out.push(ig);
            out.push(ib);
            out.push(is);
        }
    }
}
