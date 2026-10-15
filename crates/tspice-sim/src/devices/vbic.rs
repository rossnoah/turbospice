//! Bipolar transistor, level 9 (and its synonym 4): VBIC 1.2, the
//! 4-terminal version without the excess-phase network and without
//! self-heating (McAndrew et al., "VBIC95, the vertical bipolar
//! inter-company model", IEEE JSSC 31(10), 1996).
//!
//! The temperature mapping and the current/charge equations are ported from
//! ngspice's VBIC implementation (`vbictemp.c` / `vbicload.c`, Spice3
//! implementation by Dietmar Warning, DAnalyse GmbH; Modified BSD license,
//! see `third_party/notices/berkeley-spice3.txt`). Only the function values
//! are ported: the Jacobian comes from dual-number arithmetic and the
//! stamping from the generic [`Kernel`].
//!
//! Model parameters are kept in ngspice's order (`p[0]` = Tnom ...
//! `p[106]` = Vers); [`NAMES`] maps them to the LTspice names.

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::ad::Dual;
use super::junction::{self, pnjlim};
use super::kernel::Kernel;
use super::{DeviceGroup, has_flag, mgiven, mp, mpa, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

const NC: usize = 15;
type D = Dual<NC>;

// local terminals
const TC: usize = 0;
const TB: usize = 1;
const TE: usize = 2;
const TS: usize = 3;
const TCX: usize = 4;
const TCI: usize = 5;
const TBX: usize = 6;
const TBI: usize = 7;
const TEI: usize = 8;
const TBP: usize = 9;
const TSI: usize = 10;
const NT: usize = 11;

// controls
const UBEI: usize = 0;
const UBEX: usize = 1;
const UBCI: usize = 2;
const UBCX: usize = 3;
const UBEP: usize = 4;
const UBCP: usize = 5;
const URCX: usize = 6;
const URCI: usize = 7;
const URBX: usize = 8;
const URBI: usize = 9;
const URE: usize = 10;
const URBP: usize = 11;
const URS: usize = 12;
const UBE: usize = 13;
const UBC: usize = 14;

const CTRL: [(usize, usize); NC] = [
    (TBI, TEI),
    (TBX, TEI),
    (TBI, TCI),
    (TBI, TCX),
    (TBX, TBP),
    (TSI, TBP),
    (TC, TCX),
    (TCX, TCI),
    (TB, TBX),
    (TBX, TBI),
    (TE, TEI),
    (TBP, TCX),
    (TS, TSI),
    (TB, TE),
    (TB, TC),
];

/// Charge branches: Qbe, Qbex, Qbc, Qbcx, Qbep, Qbcp, Qbeo, Qbco.
const QBR: [(usize, usize); 8] = [
    (TBI, TEI),
    (TBX, TEI),
    (TBI, TCI),
    (TBI, TCX),
    (TBX, TBP),
    (TSI, TBP),
    (TB, TE),
    (TB, TC),
];

const NP: usize = 107;

/// LTspice parameter names in ngspice's parameter-vector order, with the
/// defaults of LTspice's VBIC 1.2 (0 means "infinite" for Vo, Vef, Ver,
/// Ikf, Ikr, Ikp, Vtf, Itf and Hrcf). The seven resistances default to
/// 0.1 ohm and are clamped at 1 mOhm (oracle).
const NAMES: [(&str, f64); NP] = [
    ("tnom", 27.0),
    ("rcx", 0.1),
    ("rci", 0.1),
    ("vo", 0.0),
    ("gamm", 0.0),
    ("hrcf", 1.0),
    ("rbx", 0.1),
    ("rbi", 0.1),
    ("re", 0.1),
    ("rs", 0.1),
    ("rbp", 0.1),
    ("is", 1e-16),
    ("nf", 1.0),
    ("nr", 1.0),
    ("fc", 0.9),
    ("cbeo", 0.0),
    ("cje", 0.0),
    ("pe", 0.75),
    ("me", 0.33),
    ("aje", -0.5),
    ("cbco", 0.0),
    ("cjc", 0.0),
    ("qco", 0.0),
    ("cjep", 0.0),
    ("pc", 0.75),
    ("mc", 0.33),
    ("ajc", -0.5),
    ("cjcp", 0.0),
    ("ps", 0.75),
    ("ms", 0.33),
    ("ajs", -0.5),
    ("ibei", 1e-18),
    ("wbe", 1.0),
    ("nei", 1.0),
    ("iben", 0.0),
    ("nen", 2.0),
    ("ibci", 1e-16),
    ("nci", 1.0),
    ("ibcn", 0.0),
    ("ncn", 2.0),
    ("avc1", 0.0),
    ("avc2", 0.0),
    ("isp", 0.0),
    ("wsp", 1.0),
    ("nfp", 1.0),
    ("ibeip", 0.0),
    ("ibenp", 0.0),
    ("ibcip", 0.0),
    ("ncip", 1.0),
    ("ibcnp", 0.0),
    ("ncnp", 2.0),
    ("vef", 0.0),
    ("ver", 0.0),
    ("ikf", 0.0),
    ("ikr", 0.0),
    ("ikp", 0.0),
    ("tf", 0.0),
    ("qtf", 0.0),
    ("xtf", 0.0),
    ("vtf", 0.0),
    ("itf", 0.0),
    ("tr", 0.0),
    ("td", 0.0),
    ("kfn", 0.0),
    ("afn", 1.0),
    ("bfn", 1.0),
    ("xre", 0.0),
    ("xrbi", 0.0),
    ("xrci", 0.0),
    ("xrs", 0.0),
    ("xvo", 0.0),
    ("ea", 1.12),
    ("eaie", 1.12),
    ("eaic", 1.12),
    ("eais", 1.12),
    ("eane", 1.12),
    ("eanc", 1.12),
    ("eans", 1.12),
    ("xis", 3.0),
    ("xii", 3.0),
    ("xin", 3.0),
    ("tnf", 0.0),
    ("tavc", 0.0),
    ("rth", 0.0),
    ("cth", 0.0),
    ("vrt", 0.0),
    ("art", 0.1),
    ("ccso", 0.0),
    ("qbm", 0.0),
    ("nkf", 0.5),
    ("xikf", 0.0),
    ("xrcx", 0.0),
    ("xrbx", 0.0),
    ("xrbp", 0.0),
    ("isrr", 1.0),
    ("xisr", 0.0),
    ("dear", 0.0),
    ("eap", 1.12),
    ("vbbe", 0.0),
    ("nbbe", 1.0),
    ("ibbe", 1e-6),
    ("tvbbe1", 0.0),
    ("tvbbe2", 0.0),
    ("tnbbe", 0.0),
    ("ebbe", 0.0),
    ("dtemp", 0.0),
    ("vers", 1.2),
];

/// Thermal voltage with the constants of the VBIC reference code.
fn vtv(t_kelvin: f64) -> f64 {
    1.380662e-23 * t_kelvin / 1.602189e-19
}

/// Map the nominal parameters to the device temperature `tamb` (°C)
/// (ngspice `vbic_4T_et_cf_t`). `p[0]` becomes `tamb`.
fn temp_map(pn: &[f64; NP], tamb: f64) -> [f64; NP] {
    let mut p = *pn;
    let tini = 273.15 + pn[0];
    let tdev = 273.15 + tamb;
    let vtv = vtv(tdev);
    let rt = tdev / tini;
    let dt = tdev - tini;
    let pw = |x: f64| rt.powf(x);
    p[53] = pn[53] * pw(pn[90]);
    p[1] = pn[1] * pw(pn[91]);
    p[2] = pn[2] * pw(pn[68]);
    p[6] = pn[6] * pw(pn[92]);
    p[7] = pn[7] * pw(pn[67]);
    p[8] = pn[8] * pw(pn[66]);
    p[9] = pn[9] * pw(pn[69]);
    p[10] = pn[10] * pw(pn[93]);
    // saturation currents: (rT^X * exp(-Ea (1 - rT) / Vtv))^(1/N)
    let isat = |x: f64, ea: f64, n: f64| (pw(x) * (-ea * (1.0 - rt) / vtv).exp()).powf(1.0 / n);
    p[11] = pn[11] * isat(pn[78], pn[71], pn[12]);
    p[94] = pn[94] * isat(pn[95], pn[96], pn[13]);
    p[42] = pn[42] * isat(pn[78], pn[97], pn[44]);
    p[31] = pn[31] * isat(pn[79], pn[72], pn[33]);
    p[34] = pn[34] * isat(pn[80], pn[75], pn[35]);
    p[36] = pn[36] * isat(pn[79], pn[73], pn[37]);
    p[38] = pn[38] * isat(pn[80], pn[76], pn[39]);
    p[45] = pn[45] * isat(pn[79], pn[73], pn[37]);
    p[46] = pn[46] * isat(pn[80], pn[76], pn[39]);
    p[47] = pn[47] * isat(pn[79], pn[74], pn[48]);
    p[49] = pn[49] * isat(pn[80], pn[77], pn[50]);
    p[12] = pn[12] * (1.0 + dt * pn[81]);
    p[13] = pn[13] * (1.0 + dt * pn[81]);
    p[41] = pn[41] * (1.0 + dt * pn[82]);
    p[98] = pn[98] * (1.0 + dt * (pn[101] + dt * pn[102]));
    p[99] = pn[99] * (1.0 + dt * pn[103]);
    // built-in potentials
    let psi = |p0: f64, ea: f64| {
        let psiio =
            2.0 * (vtv / rt) * ((0.5 * p0 * rt / vtv).exp() - (-0.5 * p0 * rt / vtv).exp()).ln();
        let psiin = psiio * rt - 3.0 * vtv * rt.ln() - ea * (rt - 1.0);
        psiin + 2.0 * vtv * (0.5 * (1.0 + (1.0 + 4.0 * (-psiin / vtv).exp()).sqrt())).ln()
    };
    p[17] = psi(pn[17], pn[72]);
    p[24] = psi(pn[24], pn[73]);
    p[28] = psi(pn[28], pn[74]);
    p[16] = pn[16] * (pn[17] / p[17]).powf(pn[18]);
    p[21] = pn[21] * (pn[24] / p[24]).powf(pn[25]);
    p[23] = pn[23] * (pn[24] / p[24]).powf(pn[25]);
    p[27] = pn[27] * (pn[28] / p[28]).powf(pn[29]);
    p[4] = pn[4] * pw(pn[78]) * (-pn[71] * (1.0 - rt) / vtv).exp();
    p[3] = pn[3] * pw(pn[70]);
    p[104] = (-p[98] / (p[99] * vtv)).exp();
    p[0] = tamb;
    p
}

fn inv(x: f64) -> f64 {
    if x > 0.0 { 1.0 / x } else { 0.0 }
}

fn ex(x: D) -> D {
    x.minf(700.0).exp()
}

/// Depletion charge (normalized to the zero-bias capacitance) with the
/// VBIC smoothing (`aj > 0`) or SPICE-style linear continuation above
/// `fc*pt`, and the optional reach-through limit (`vrt`, `art`).
fn qdep(v: D, pt: f64, m: f64, aj: f64, fc: f64, vrt: f64, art: f64) -> D {
    let dv0 = -pt * fc;
    if aj <= 0.0 {
        let dvh = v + dv0;
        if dvh.v > 0.0 {
            let pwq = (1.0 - fc).powf(-1.0 - m);
            let qlo = pt * (1.0 - pwq * (1.0 - fc) * (1.0 - fc)) / (1.0 - m);
            let qhi = dvh * (1.0 - fc + 0.5 * m * dvh / pt) * pwq;
            qlo + qhi
        } else if vrt > 0.0 && v.v < -vrt {
            let x3 = (1.0 + vrt / pt).powf(1.0 - m);
            pt * (1.0 - x3 * (1.0 - ((1.0 - m) * (v + vrt)) / (pt + vrt))) / (1.0 - m)
        } else {
            pt * (1.0 - (1.0 - v / pt).powf(1.0 - m)) / (1.0 - m)
        }
    } else if vrt > 0.0 && art > 0.0 {
        let vnl_of = |vn: D| {
            2.0 * vn
                / (((vn - 1.0) * (vn - 1.0) + 4.0 * aj * aj).sqrt()
                    + ((vn + 1.0) * (vn + 1.0) + 4.0 * art * art).sqrt())
        };
        let vn0 = D::cst((vrt + dv0) / (vrt - dv0));
        let vnl0 = vnl_of(vn0);
        let vl0 = 0.5 * (vnl0 * (vrt - dv0) - vrt - dv0);
        let qlo0 = pt * (1.0 - (1.0 - vl0 / pt).powf(1.0 - m)) / (1.0 - m);
        let vn = (2.0 * v + vrt + dv0) / (vrt - dv0);
        let vnl = vnl_of(vn);
        let vl = 0.5 * (vnl * (vrt - dv0) - vrt - dv0);
        let qlo = pt * (1.0 - (1.0 - vl / pt).powf(1.0 - m)) / (1.0 - m);
        let sel = 0.5 * (vnl + 1.0);
        let crt = (1.0 + vrt / pt).powf(-m);
        let cmx = (1.0 + dv0 / pt).powf(-m);
        let cl = (1.0 - sel) * crt + sel * cmx;
        let ql = (v - vl + vl0) * cl;
        ql + qlo - qlo0
    } else {
        let mv0 = (dv0 * dv0 + 4.0 * aj * aj).sqrt();
        let vl0 = -0.5 * (dv0 + mv0);
        let q0 = -pt * (1.0 - vl0 / pt).powf(1.0 - m) / (1.0 - m);
        let dv = v + dv0;
        let mv = (dv * dv + 4.0 * aj * aj).sqrt();
        let vl = 0.5 * (dv - mv) - dv0;
        let qlo = -pt * (1.0 - vl / pt).powf(1.0 - m) / (1.0 - m);
        qlo + (1.0 - fc).powf(-m) * (v - vl + vl0) - q0
    }
}

/// Operating-point quantities kept for outputs and noise.
#[derive(Debug, Clone, Default)]
struct Op {
    /// Reported terminal currents `Ic`, `Ib`, `Ie`, `Is` in DC/transient:
    /// LTspice reports Irci - Ibep, Irbx, Ire and Irs, in the NPN frame
    /// also for PNP devices (oracle).
    rep: [D; 4],
    ibe: f64,
    ibep: f64,
    iciei: f64,
    iccp: f64,
    grci: f64,
    grbi: f64,
    grbp: f64,
}

#[derive(Debug, Clone)]
struct Vbic {
    name: String,
    pol: f64,
    scale: f64,
    m: f64,
    off: bool,
    temp: Option<f64>,
    dtemp: f64,
    pn: [f64; NP],
    p: [f64; NP],
    vtv: f64,
    vt: f64,
    vcrit: f64,
    k: Kernel<NC>,
    op: Op,
}

struct Eval {
    i: [D; NT],
    q: [D; 8],
    op: Op,
}

impl Vbic {
    fn update_temp(&mut self, temp: f64) {
        let t = self.temp.unwrap_or(temp + self.dtemp);
        self.p = temp_map(&self.pn, t);
        let tk = t + junction::CTOK;
        self.vtv = vtv(tk);
        self.vt = junction::vt(tk);
        self.vcrit =
            self.vt * (self.vt / (std::f64::consts::SQRT_2 * self.pn[11] * self.scale)).ln();
    }

    /// Currents into every terminal and the charges of [`QBR`] at the
    /// (polarity-normalized) controls `u` (ngspice `vbic_4T_et_cf_fj`).
    fn eval(&self, u: &[f64; NC], gmin: f64) -> Eval {
        let p = &self.p;
        let vtv = self.vtv;
        let x: [D; NC] = std::array::from_fn(|k| D::var(u[k], k));
        let (vbei, vbex, vbci, vbcx, vbep, vbcp) =
            (x[UBEI], x[UBEX], x[UBCI], x[UBCX], x[UBEP], x[UBCP]);
        let ivef = inv(p[51]);
        let iver = inv(p[52]);
        let iikf = inv(p[53]);
        let iikr = inv(p[54]);
        let iikp = inv(p[55]);
        let ivo = inv(p[3]);
        let ihrcf = inv(p[5]);
        let ivtf = inv(p[59]);
        let iitf = inv(p[60]);
        let sltf = if p[60] > 0.0 { 0.0 } else { 1.0 };
        let (fc, pe, me, aje, pc, mc, ajc, ps, ms, ajs) = (
            p[14], p[17], p[18], p[19], p[24], p[25], p[26], p[28], p[29], p[30],
        );
        let qdbe = qdep(vbei, pe, me, aje, fc, 0.0, 0.0);
        let qdbex = qdep(vbex, pe, me, aje, fc, 0.0, 0.0);
        let qdbc = qdep(vbci, pc, mc, ajc, fc, p[85], p[86]);
        let qdbep = qdep(vbep, pc, mc, ajc, fc, p[85], p[86]);
        let qdbcp = if p[27] > 0.0 {
            qdep(vbcp, ps, ms, ajs, fc, 0.0, 0.0)
        } else {
            D::cst(0.0)
        };
        // transport current
        let ifi = p[11] * (ex(vbei / (p[12] * vtv)) - 1.0);
        let iri = p[11] * p[94] * (ex(vbci / (p[13] * vtv)) - 1.0);
        let q1z = 1.0 + qdbe * iver + qdbc * ivef;
        let q1 = 0.5 * (((q1z - 1.0e-4) * (q1z - 1.0e-4) + 1.0e-8).sqrt() + q1z - 1.0e-4) + 1.0e-4;
        let q2 = ifi * iikf + iri * iikr;
        let nkf = p[89];
        let qb = if p[88] < 0.5 {
            0.5 * (q1 + (q1.powf(1.0 / nkf) + 4.0 * q2).powf(nkf))
        } else {
            0.5 * q1 * (1.0 + (1.0 + 4.0 * q2).powf(nkf))
        };
        let itzr = iri / qb;
        let itzf = ifi / qb;
        // parasitic transistor
        let (ifp, qbp, iccp) = if p[42] > 0.0 {
            let ifp = p[42]
                * (p[43] * ex(vbep / (p[44] * vtv)) + (1.0 - p[43]) * ex(vbci / (p[44] * vtv))
                    - 1.0);
            let q2p = ifp * iikp;
            let qbp = 0.5 * (1.0 + (1.0 + 4.0 * q2p).sqrt());
            let irp = p[42] * (ex(vbcp / (p[44] * vtv)) - 1.0);
            (ifp, qbp, (ifp - irp) / qbp)
        } else {
            (D::cst(0.0), D::cst(1.0), D::cst(0.0))
        };
        // base-emitter currents, split by Wbe between the intrinsic and
        // extrinsic junctions, with the optional breakdown term
        let jbe = |v: D| {
            let mut i =
                p[31] * (ex(v / (p[33] * vtv)) - 1.0) + p[34] * (ex(v / (p[35] * vtv)) - 1.0);
            if p[98] > 0.0 {
                let expx = ex((-p[98] - v) / (p[99] * vtv));
                i -= p[100] * (expx - p[104]);
            }
            i
        };
        let wbe = p[32];
        let (ibe, ibex) = if wbe == 1.0 {
            (jbe(vbei), D::cst(0.0))
        } else if wbe == 0.0 {
            (D::cst(0.0), jbe(vbex))
        } else {
            (wbe * jbe(vbei), (1.0 - wbe) * jbe(vbex))
        };
        let ibcj =
            p[36] * (ex(vbci / (p[37] * vtv)) - 1.0) + p[38] * (ex(vbci / (p[39] * vtv)) - 1.0);
        let ibep = if p[45] > 0.0 || p[46] > 0.0 {
            p[45] * (ex(vbep / (p[37] * vtv)) - 1.0) + p[46] * (ex(vbep / (p[39] * vtv)) - 1.0)
        } else {
            D::cst(0.0)
        };
        // weak avalanche
        let igc = if p[40] > 0.0 {
            let d = pc - vbci;
            let vl = 0.5 * ((d * d + 0.01).sqrt() + d);
            let avalf = p[40] * vl * (-p[41] * vl.powf(mc - 1.0)).exp();
            (itzf - itzr - ibcj) * avalf
        } else {
            D::cst(0.0)
        };
        let ibc = ibcj - igc;
        let ircx = if p[1] > 0.0 {
            x[URCX] / p[1]
        } else {
            D::cst(0.0)
        };
        // quasi-saturation (Kull) epi resistance
        let kbci = (1.0 + p[4] * ex(vbci / vtv)).sqrt();
        let kbcx = (1.0 + p[4] * ex(vbcx / vtv)).sqrt();
        let irci = if p[2] > 0.0 {
            let vrci = x[URCI];
            let rkp1 = (kbci + 1.0) / (kbcx + 1.0);
            let iohm = (vrci + vtv * (kbci - kbcx - rkp1.ln())) / p[2];
            let derf = ivo * p[2] * iohm / (1.0 + 0.5 * ivo * ihrcf * (vrci * vrci + 0.01).sqrt());
            iohm / (1.0 + derf * derf).sqrt()
        } else {
            D::cst(0.0)
        };
        let irbx = if p[6] > 0.0 {
            x[URBX] / p[6]
        } else {
            D::cst(0.0)
        };
        let irbi = if p[7] > 0.0 {
            x[URBI] * qb / p[7]
        } else {
            D::cst(0.0)
        };
        let ire = if p[8] > 0.0 {
            x[URE] / p[8]
        } else {
            D::cst(0.0)
        };
        let irbp = if p[10] > 0.0 {
            x[URBP] * qbp / p[10]
        } else {
            D::cst(0.0)
        };
        let ibcp = if p[47] > 0.0 || p[49] > 0.0 {
            p[47] * (ex(vbcp / (p[48] * vtv)) - 1.0) + p[49] * (ex(vbcp / (p[50] * vtv)) - 1.0)
        } else {
            D::cst(0.0)
        };
        let irs = if p[9] > 0.0 {
            x[URS] / p[9]
        } else {
            D::cst(0.0)
        };
        // charges
        let sgif = if ifi.v > 0.0 { 1.0 } else { 0.0 };
        let rif = ifi * sgif * iitf;
        let mif = rif / (rif + 1.0);
        let tff = p[56]
            * (1.0 + p[57] * q1)
            * (1.0 + p[58] * (vbci * ivtf / 1.44).exp() * (sltf + mif * mif) * sgif);
        let qbe = p[16] * qdbe * wbe + tff * ifi / qb;
        let qbex = p[16] * qdbex * (1.0 - wbe);
        let qbc = p[21] * qdbc + p[61] * iri + p[22] * kbci;
        let qbcx = p[22] * kbcx;
        let qbep = p[23] * qdbep + p[61] * ifp;
        let qbcp = p[27] * qdbcp + p[87] * vbcp;
        let qbeo = x[UBE] * p[15];
        let qbco = x[UBC] * p[20];

        let s = self.scale;
        let iciei = itzf - itzr;
        let mut i = [D::cst(0.0); NT];
        let mut br = |a: usize, b: usize, c: D| {
            i[a] += c;
            i[b] -= c;
        };
        br(TBI, TEI, s * ibe + gmin * vbei);
        br(TBX, TEI, s * ibex + gmin * vbex);
        br(TCI, TEI, s * iciei);
        br(TBI, TCI, s * ibc + gmin * vbci);
        br(TBX, TBP, s * ibep + gmin * vbep);
        br(TC, TCX, s * ircx);
        br(TCX, TCI, s * irci + gmin * x[URCI]);
        br(TB, TBX, s * irbx);
        br(TBX, TBI, s * irbi);
        br(TE, TEI, s * ire);
        br(TBP, TCX, s * irbp);
        br(TSI, TBP, s * ibcp + gmin * vbcp);
        br(TBX, TSI, s * iccp);
        br(TS, TSI, s * irs);
        let q = [qbe, qbex, qbc, qbcx, qbep, qbcp, qbeo, qbco].map(|q| s * q);
        Eval {
            i,
            q,
            op: Op {
                rep: [
                    s * irci + gmin * x[URCI] - (s * ibep + gmin * vbep),
                    s * irbx,
                    s * ire,
                    s * irs,
                ],
                // gmin included, as in the stored branch currents (oracle:
                // the parasitic shot/flicker noise of a reverse-biased Ibep
                // is that of gmin*Vbep)
                ibe: s * ibe.v + gmin * vbei.v,
                ibep: s * ibep.v + gmin * vbep.v,
                iciei: s * iciei.v,
                iccp: s * iccp.v,
                grci: s * irci.d[URCI],
                grbi: s * irbi.d[URBI],
                grbp: s * irbp.d[URBP],
            },
        }
    }
}

/// True if a BJT model card selects VBIC (`level=4` or `level=9`).
pub fn is_vbic(m: Option<&Model>) -> bool {
    m.is_some_and(|m| matches!(mp(Some(m), "level", 1.0).round() as i64, 4 | 9))
}

#[derive(Debug, Default)]
pub struct VbicGroup {
    devs: Vec<Vbic>,
}

impl VbicGroup {
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        let pol = if model.is_some_and(|m| {
            m.kind.eq_ignore_ascii_case("pnp") || m.kind.eq_ignore_ascii_case("lpnp")
        }) {
            -1.0
        } else {
            1.0
        };
        let mut pn = [0.0; NP];
        for (k, (name, def)) in NAMES.iter().enumerate() {
            pn[k] = mp(model, name, *def);
        }
        if !mgiven(model, "tnom") {
            pn[0] = p.tnom;
        }
        // In `.ac`/`.noise` runs LTspice's Rcx, Rbx and Re default to zero
        // (the 1 mOhm clamp) instead of 0.1 ohm, for the operating point
        // too (oracle).
        if p.small_signal {
            for k in [1, 6, 8] {
                if !mgiven(model, NAMES[k].0) {
                    pn[k] = 0.0;
                }
            }
        }
        // LTspice quirk (oracle): `Eaic` and `Eais` both set the IBCIP/IBCNP
        // activation energy; the one of IBCI/IBEIP (and of Pc) stays 1.12.
        pn[73] = 1.12;
        pn[74] = mpa(model, &["eais", "eaic"], 1.12);
        for k in [1, 2, 6, 7, 8, 9, 10] {
            pn[k] = pn[k].max(1e-3);
        }
        let (c, b, em) = (
            e.nodes[0] as usize,
            e.nodes[1] as usize,
            e.nodes[2] as usize,
        );
        let s = e.nodes.get(3).map_or(0, |&n| n as usize);
        let term = vec![c, b, em, s, c, 0, b, 0, em, 0, s];
        let mut k = Kernel::new(term, CTRL.to_vec(), QBR.to_vec());
        // LTspice leaves the overlap capacitances Cbeo/Cbco out of the AC
        // analysis (they act in transient only; oracle)
        k.no_ac = (1 << 6) | (1 << 7);
        k.n_check = 4;
        let area = param(e, &["area"]).unwrap_or(1.0);
        let m = param(e, &["m"]).unwrap_or(1.0);
        let mut d = Vbic {
            name: e.name.clone(),
            pol,
            scale: area * m,
            m,
            off: has_flag(e, "off"),
            temp: param(e, &["temp"]),
            dtemp: param(e, &["dtemp"]).unwrap_or(pn[105]),
            pn,
            p: pn,
            vtv: 0.0,
            vt: 0.0,
            vcrit: 0.0,
            k,
            op: Op::default(),
        };
        d.update_temp(p.temp);
        self.devs.push(d);
        Ok(())
    }
}

impl DeviceGroup for VbicGroup {
    fn kind(&self) -> &'static str {
        "Q"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let pn = d.pn;
            let term = &mut d.k.term;
            if pn[1] > 0.0 {
                term[TCX] = a.internal_node(format!("{}#cx", d.name));
            }
            term[TCI] = a.internal_node(format!("{}#ci", d.name));
            if pn[6] > 0.0 {
                term[TBX] = a.internal_node(format!("{}#bx", d.name));
            }
            term[TBI] = a.internal_node(format!("{}#bi", d.name));
            if pn[8] > 0.0 {
                term[TEI] = a.internal_node(format!("{}#ei", d.name));
            }
            term[TBP] = a.internal_node(format!("{}#bp", d.name));
            if pn[9] > 0.0 {
                term[TSI] = a.internal_node(format!("{}#si", d.name));
            }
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
            let pol = d.pol;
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
                    u[UBEI] = d.vcrit;
                    u[UBEX] = d.vcrit;
                    u[UBE] = d.vcrit;
                    u[UBCI] = -d.vcrit;
                    u[UBCP] = -d.vcrit;
                }
            } else {
                let mut old = d.k.old(ck.st);
                for v in old.iter_mut() {
                    *v *= pol;
                }
                for j in [UBEI, UBEX, UBCI, UBCX, UBEP, UBCP] {
                    let (v, l) = pnjlim(u[j], old[j], d.vt, d.vcrit);
                    u[j] = v;
                    limited |= l;
                }
            }
            let ev = d.eval(&u, gmin);
            let pz = |x: D| Dual {
                v: pol * x.v,
                d: x.d,
            };
            let i = ev.i.map(pz);
            let q = ev.q.map(pz);
            let up: [f64; NC] = std::array::from_fn(|k| pol * u[k]);
            let ur: [f64; NC] = std::array::from_fn(|k| pol * u_raw[k]);
            let conv = d.k.load(ck, &ur, &up, &i, &q, check);
            if limited || !conv {
                ck.noncon += 1;
            }
            d.op = ev.op;
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        for d in &self.devs {
            let o = &d.op;
            let p = &d.p;
            let t = &d.k.term;
            let mut push = |part: &'static str, a: usize, b: usize, psd: f64| {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part,
                    port: NoisePort::Current(a, b),
                    psd,
                })
            };
            let g = |r: f64| if r > 0.0 { d.scale / r } else { 0.0 };
            let fl = |i: f64| {
                if p[63] == 0.0 || c.freq <= 0.0 {
                    0.0
                } else {
                    d.m * p[63] * (i.abs() / d.m).max(1e-38).powf(p[64]) / c.freq.powf(p[65])
                }
            };
            // LTspice's names and order (oracle)
            push("rc", t[TCX], t[TC], c.thermal(g(p[1])));
            push("rci", t[TCX], t[TCI], c.thermal(o.grci));
            push("rb", t[TBX], t[TB], c.thermal(g(p[6])));
            push("rbi", t[TBX], t[TBI], c.thermal(o.grbi));
            push("re", t[TEI], t[TE], c.thermal(g(p[8])));
            // LTspice places the Rbp thermal noise across Re (oracle)
            push("rbp", t[TEI], t[TE], c.thermal(o.grbp));
            push("ic", t[TCI], t[TEI], c.shot(o.iciei));
            push("ib", t[TBI], t[TEI], c.shot(o.ibe));
            push("ibep", t[TBX], t[TBP], c.shot(o.ibep));
            push("1overfbe", t[TBI], t[TEI], fl(o.ibe));
            push("1overfbep", t[TBX], t[TBP], fl(o.ibep));
            push("rs", t[TSI], t[TS], c.thermal(g(p[9])));
            push("iccp", t[TBX], t[TSI], c.shot(o.iccp));
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        for d in &self.devs {
            d.k.load_ac(ck);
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
            for t in ["Ic", "Ib", "Ie", "Is"] {
                out.push(OutVar {
                    name: format!("{t}({n})"),
                    kind: VarKind::DeviceCurrent,
                });
            }
        }
    }
    fn eval_outputs(&self, _x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            for r in &d.op.rep {
                out.push(r.v);
            }
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        // AC: the terminal currents (oracle: Ic equals the current of the
        // collector load, unlike the DC/transient report)
        // LTspice reports them divided by the instance area (oracle,
        // coverage vbic_ac5: area=0.1 gives ten times the collector load
        // current, area=2 half of it; m is not divided out)
        for d in &self.devs {
            let i = d.k.ac_currents(x, w);
            let area = d.scale / d.m;
            for t in [TC, TB, TE, TS] {
                out.push(i[t] / area);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::testutil;

    fn dev(params: &[(&str, f64)]) -> Vbic {
        let m = testutil::model("npn", params);
        let e = testutil::element(
            "Q1",
            tspice_netlist::circuit::ElementKind::Bjt,
            &[1, 2, 3],
            &[],
        );
        let mut g = VbicGroup::default();
        g.add(&e, Some(&m), &SimParams::test_default()).unwrap();
        g.devs.pop().unwrap()
    }

    #[test]
    fn temperature_mapping_is_identity_at_tnom() {
        let d = dev(&[("level", 9.0), ("cje", 1e-12), ("pe", 0.8)]);
        let p = temp_map(&d.pn, d.pn[0]);
        for k in 1..NP {
            if k == 104 {
                continue;
            }
            assert!(
                (p[k] - d.pn[k]).abs() <= 1e-12 * d.pn[k].abs().max(1e-30),
                "{} {} {}",
                NAMES[k].0,
                p[k],
                d.pn[k]
            );
        }
    }

    #[test]
    fn forward_active_collector_current() {
        // ideal transistor: Ic = Is (exp(Vbe/Vt) - 1), Ib = Ibei (exp(Vbe/Vt) - 1)
        let d = dev(&[("level", 9.0), ("is", 1e-16), ("ibei", 1e-18)]);
        let mut u = [0.0; NC];
        u[UBEI] = 0.7;
        u[UBCI] = -2.0;
        u[UBCX] = -2.0;
        let ev = d.eval(&u, 0.0);
        let e = (0.7 / d.vtv).exp();
        let ic = ev.i[TCI].v + ev.i[TCX].v;
        assert!((ev.op.iciei / (1e-16 * (e - 1.0)) - 1.0).abs() < 1e-6);
        assert!(ic > 0.0);
        assert!((ev.op.ibe / (1e-18 * (e - 1.0)) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn smooth_depletion_charge_is_monotonic() {
        let mut last = f64::NEG_INFINITY;
        for k in 0..200 {
            let v = -5.0 + 0.04 * k as f64;
            let q = qdep(D::cst(v), 0.75, 0.33, -0.5, 0.9, 0.0, 0.0).v;
            let qs = qdep(D::cst(v), 0.75, 0.33, 0.1, 0.9, 0.0, 0.0).v;
            assert!(q > last);
            assert!(qs.is_finite());
            last = q;
        }
    }
}
