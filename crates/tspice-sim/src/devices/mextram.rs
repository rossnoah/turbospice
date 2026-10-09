//! Bipolar transistor, level 504 (and its synonym 2): Mextram 504.8, the
//! 4-terminal version (substrate node, no self-heating: LTspice accepts
//! `Rth`/`Cth`/`Ath` but has no thermal node).
//!
//! The equations are translated from the Mextram Verilog-A reference code
//! and the Mextram definition document:
//!
//! - Mextram 504.12.1 Verilog-A (`bjt504.va`, `tscaling.inc`,
//!   `evaluate.inc`): Copyright (c) 2000-2007, NXP Semiconductors;
//!   Copyright (c) 2007-2014, Delft University of Technology; Copyright (c)
//!   2015, Auburn University. Distributed under the Mextram "Intellectual
//!   property notice, disclaimer and license": users may modify, copy and
//!   redistribute the Model provided they (1) do not charge for the code
//!   itself, (2) acknowledge NXP Semiconductors, Delft University of
//!   Technology and Auburn University, which developed the Model, in the
//!   product documentation, (3) obey the export restrictions and (4)
//!   reproduce the copyright notices on any copy or modification.
//! - The version differences back to 504.8 (the version LTspice's
//!   parameter set matches: Zener tunneling `IZEB`/`NZEB`/`VGZEB`, buried
//!   layer `RCBLX`/`RCBLI`, no `ICSS`/`EXSUB`/`XQB`/`KE`) follow the
//!   change notes in the 504.12.1 sources ("until and including MXT
//!   504.9: ...") and the history table of the Mextram 504.11 definition
//!   document (NXP / Delft University of Technology, December 2012).
//!
//! The Jacobian comes from dual-number arithmetic and the stamping from the
//! generic [`Kernel`].

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::ad::Dual;
use super::junction::pnjlim;
use super::kernel::Kernel;
use super::{DeviceGroup, has_flag, mgiven, mp, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

const NC: usize = 13;
type D = Dual<NC>;

// local terminals
const TC: usize = 0;
const TB: usize = 1;
const TE: usize = 2;
const TS: usize = 3;
const TE1: usize = 4;
const TB1: usize = 5;
const TB2: usize = 6;
const TC1: usize = 7;
const TC2: usize = 8;
const TC3: usize = 9;
const TC4: usize = 10;
const NT: usize = 11;

// controls (raw node-voltage differences; the polarity is applied inside
// the model, as `TYPE * V(a, b)` in the reference code)
const UB2C1: usize = 0;
const UB2C2: usize = 1;
const UB2E1: usize = 2;
const UB1E1: usize = 3;
const UB1B2: usize = 4;
const USC1: usize = 5;
const UC1C2: usize = 6;
const UEE1: usize = 7;
const UBB1: usize = 8;
const UBE: usize = 9;
const UBC: usize = 10;
const UC4C1: usize = 11;
const UC3C4: usize = 12;

const CTRL: [(usize, usize); NC] = [
    (TB2, TC1),
    (TB2, TC2),
    (TB2, TE1),
    (TB1, TE1),
    (TB1, TB2),
    (TS, TC1),
    (TC1, TC2),
    (TE, TE1),
    (TB, TB1),
    (TB, TE),
    (TB, TC),
    (TC4, TC1),
    (TC3, TC4),
];

/// The junction controls that get pn-junction limiting.
const LIMITED: [usize; 6] = [UB2C1, UB2C2, UB2E1, UB1E1, UB1B2, USC1];

/// Charge branches: Qb2e1 (Qte+Qbe+Qe), Qb1e1 (Qte_s), Qb2c2
/// (Qtc+Qbc+Qepi), Qsc1 (Qts), Qb1b2, Qbe overlap, Qbc overlap, Qbc3
/// (XQtex+XQex), Qb1c4 (Qtex+Qex).
const QBR: [(usize, usize); 9] = [
    (TB2, TE1),
    (TB1, TE1),
    (TB2, TC2),
    (TS, TC1),
    (TB1, TB2),
    (TB, TE),
    (TB, TC),
    (TB, TC3),
    (TB1, TC4),
];

const KB_DIV_QQ: f64 = 8.617_086_918_058_125e-5;
const C2K: f64 = 273.15;
const VDLOW: f64 = 0.05;
const AJE: f64 = 3.0;
const AJC: f64 = 2.0;
const AJS: f64 = 2.0;
/// Linear continuation of the exponentials (200 up to Mextram 504.9).
const VEXLIM: f64 = 200.0;
const TEN_M40: f64 = 1.0e-40;
const TEN_M07: f64 = 1.0e-7;

/// Model parameters (LTspice names) with the Mextram defaults, except the
/// substrate parameters: LTspice's defaults of `ISS`, `IKS`, `CJS`, `VDS`,
/// `PS`, `VGS` and `AS` are 0, 1e-12, 0, 0.05, 0.01, 0.1 and 0 (oracle;
/// the reference code's lower bounds) instead of 48e-18, 250e-6, 315e-15,
/// 0.62, 0.34, 1.20 and 1.58.
#[derive(Debug, Clone)]
struct P {
    tnom: f64,
    dta: f64,
    exmod: f64,
    exphi: f64,
    exavl: f64,
    is: f64,
    ik: f64,
    ver: f64,
    vef: f64,
    bf: f64,
    ibf: f64,
    mlf: f64,
    xibi: f64,
    izeb: f64,
    nzeb: f64,
    bri: f64,
    ibr: f64,
    vlr: f64,
    xext: f64,
    wavl: f64,
    vavl: f64,
    sfh: f64,
    re: f64,
    rbc: f64,
    rbv: f64,
    rcc: f64,
    rcv: f64,
    scrcv: f64,
    ihc: f64,
    axi: f64,
    cje: f64,
    vde: f64,
    pe: f64,
    xcje: f64,
    cbeo: f64,
    cjc: f64,
    vdc: f64,
    pc: f64,
    xp: f64,
    mc: f64,
    xcjc: f64,
    rcblx: f64,
    rcbli: f64,
    cbco: f64,
    mtau: f64,
    taue: f64,
    taub: f64,
    tepi: f64,
    taur: f64,
    deg: f64,
    xrec: f64,
    aqbo: f64,
    ae: f64,
    ab: f64,
    aepi: f64,
    aex: f64,
    ac: f64,
    acbl: f64,
    dvgbf: f64,
    dvgbr: f64,
    vgb: f64,
    vgc: f64,
    vgj: f64,
    vgzeb: f64,
    avgeb: f64,
    tvgeb: f64,
    dvgte: f64,
    dais: f64,
    iss: f64,
    iks: f64,
    cjs: f64,
    vds: f64,
    ps: f64,
    vgs: f64,
    as_: f64,
    af: f64,
    kf: f64,
    kfn: f64,
    kavl: f64,
}

impl P {
    fn from_model(m: Option<&Model>, p: &SimParams) -> Self {
        let g = |k: &str, d: f64| mp(m, k, d);
        let mut r = P {
            tnom: if mgiven(m, "tnom") {
                g("tnom", 27.0)
            } else {
                p.tnom
            },
            dta: g("dta", 0.0),
            exmod: g("exmod", 1.0),
            exphi: g("exphi", 1.0),
            exavl: g("exavl", 0.0),
            is: g("is", 22.0e-18),
            ik: g("ik", 0.1),
            ver: g("ver", 2.5),
            vef: g("vef", 44.0),
            bf: g("bf", 215.0),
            ibf: g("ibf", 2.7e-15),
            mlf: g("mlf", 2.0),
            xibi: g("xibi", 0.0),
            izeb: g("izeb", 0.0),
            nzeb: g("nzeb", 22.0),
            bri: g("bri", 7.0),
            ibr: g("ibr", 1.0e-15),
            vlr: g("vlr", 0.2),
            xext: g("xext", 0.63),
            wavl: g("wavl", 1.1e-6),
            vavl: g("vavl", 3.0),
            sfh: g("sfh", 0.3),
            re: g("re", 5.0),
            rbc: g("rbc", 23.0),
            rbv: g("rbv", 18.0),
            rcc: g("rcc", 12.0),
            rcv: g("rcv", 150.0),
            scrcv: g("scrcv", 1250.0),
            ihc: g("ihc", 4.0e-3),
            axi: g("axi", 0.3),
            cje: g("cje", 73.0e-15),
            vde: g("vde", 0.95),
            pe: g("pe", 0.4),
            xcje: g("xcje", 0.4),
            cbeo: g("cbeo", 0.0),
            cjc: g("cjc", 78.0e-15),
            vdc: g("vdc", 0.68),
            pc: g("pc", 0.5),
            xp: g("xp", 0.35),
            mc: g("mc", 0.5),
            xcjc: g("xcjc", 32.0e-3),
            rcblx: g("rcblx", 0.0),
            rcbli: g("rcbli", 0.0),
            cbco: g("cbco", 0.0),
            mtau: g("mtau", 1.0),
            taue: g("taue", 2.0e-12),
            taub: g("taub", 4.2e-12),
            tepi: g("tepi", 41.0e-12),
            taur: g("taur", 520.0e-12),
            deg: g("deg", 0.0),
            xrec: g("xrec", 0.0),
            aqbo: g("aqbo", 0.3),
            ae: g("ae", 0.0),
            ab: g("ab", 1.0),
            aepi: g("aepi", 2.5),
            aex: g("aex", 0.62),
            ac: g("ac", 2.0),
            acbl: g("acbl", 2.0),
            dvgbf: g("dvgbf", 50.0e-3),
            dvgbr: g("dvgbr", 45.0e-3),
            vgb: g("vgb", 1.17),
            vgc: g("vgc", 1.18),
            vgj: g("vgj", 1.15),
            vgzeb: g("vgzeb", 1.15),
            avgeb: g("avgeb", 4.73e-4),
            tvgeb: g("tvgeb", 636.0),
            dvgte: g("dvgte", 0.05),
            dais: g("dais", 0.0),
            iss: g("iss", 0.0),
            iks: g("iks", 1.0e-12),
            cjs: g("cjs", 0.0),
            vds: g("vds", 0.05),
            ps: g("ps", 0.01),
            vgs: g("vgs", 0.1),
            as_: g("as", 0.0),
            af: g("af", 2.0),
            kf: g("kf", 20.0e-12),
            kfn: g("kfn", 20.0e-12),
            kavl: g("kavl", 0.0),
        };
        // parameter clipping of the reference code (`from [lo:hi)`)
        let lo = |x: &mut f64, l: f64| *x = x.max(l);
        lo(&mut r.ik, 1.0e-12);
        lo(&mut r.ver, 0.01);
        lo(&mut r.vef, 0.01);
        lo(&mut r.bf, 1.0e-4);
        lo(&mut r.mlf, 0.1);
        lo(&mut r.bri, 1.0e-4);
        lo(&mut r.wavl, 1.0e-9);
        lo(&mut r.vavl, 0.01);
        for x in [
            &mut r.re,
            &mut r.rbc,
            &mut r.rbv,
            &mut r.rcc,
            &mut r.rcv,
            &mut r.scrcv,
        ] {
            lo(x, 1.0e-3);
        }
        lo(&mut r.ihc, 1.0e-12);
        lo(&mut r.axi, 0.02);
        lo(&mut r.vde, 0.05);
        lo(&mut r.vdc, 0.05);
        lo(&mut r.vds, 0.05);
        r.pe = r.pe.clamp(0.01, 0.99);
        r.pc = r.pc.clamp(0.01, 0.99);
        r.ps = r.ps.clamp(0.01, 0.99);
        r.xp = r.xp.clamp(0.0, 0.99);
        r.mc = r.mc.clamp(0.0, 1.0);
        r.xext = r.xext.clamp(0.0, 1.0);
        r.xibi = r.xibi.clamp(0.0, 1.0);
        r.xcje = r.xcje.clamp(0.0, 1.0);
        r.xcjc = r.xcjc.clamp(0.0, 1.0);
        lo(&mut r.mtau, 0.1);
        lo(&mut r.iks, 1.0e-12);
        lo(&mut r.vgb, 0.1);
        lo(&mut r.vgc, 0.1);
        lo(&mut r.vgj, 0.1);
        lo(&mut r.vgs, 0.1);
        lo(&mut r.vgzeb, 0.1);
        lo(&mut r.tvgeb, 0.0);
        lo(&mut r.af, 0.01);
        lo(&mut r.kf, 0.0);
        lo(&mut r.kfn, 0.0);
        r.kavl = r.kavl.clamp(0.0, 1.0);
        r
    }
}

fn max_logexp(x: f64, x0: f64, a: f64) -> f64 {
    let dxa = (x - x0) / a;
    if x < x0 {
        x0 + a * (1.0 + dxa.exp()).ln()
    } else {
        x + a * (1.0 + (-dxa).exp()).ln()
    }
}

fn dmax_logexp(x: D, x0: f64, a: f64) -> D {
    let dxa = (x - x0) / a;
    if x.v < x0 {
        x0 + a * (1.0 + dxa.exp()).ln()
    } else {
        x + a * (1.0 + (-dxa).exp()).ln()
    }
}

fn dmin_logexp(x: D, x0: f64, a: f64) -> D {
    let dxa = (x - x0) / a;
    if x.v < x0 {
        x - a * (1.0 + dxa.exp()).ln()
    } else {
        x0 - a * (1.0 + (-dxa).exp()).ln()
    }
}

/// `min_logexp` with a bias-dependent smoothing width `a`.
fn dmin_logexp_d(x: D, x0: f64, a: D) -> D {
    let dxa = (x - x0) / a;
    if x.v < x0 {
        x - a * (1.0 + dxa.exp()).ln()
    } else {
        x0 - a * (1.0 + (-dxa).exp()).ln()
    }
}

fn max_hyp0(x: D, eps: f64) -> D {
    let eps2 = eps * eps;
    let x2 = x * x;
    if x.v < 0.0 {
        0.5 * eps2 / ((x2 + eps2).sqrt() - x)
    } else {
        0.5 * ((x2 + eps2).sqrt() + x)
    }
}

fn exp_lin(x: D) -> D {
    if x.v < VEXLIM {
        x.exp()
    } else {
        let e = VEXLIM.exp();
        e * (1.0 + (x - VEXLIM))
    }
}

fn lin_log(x: D, vlim: f64) -> D {
    if x.v < vlim {
        x
    } else {
        vlim + (1.0 + (x - vlim)).ln()
    }
}

/// Temperature-scaled (and MULT-scaled) parameters.
#[derive(Debug, Clone, Default)]
struct Tp {
    /// Device temperature (K).
    tk: f64,
    vt: f64,
    vde_t: f64,
    vdc_t: f64,
    vds_t: f64,
    inv_vde_t: f64,
    xp_t: f64,
    re_tm: f64,
    rbc_tm: f64,
    rbv_tm: f64,
    rccxx_tm: f64,
    rcv_tm: f64,
    gccxx_tm: f64,
    gccex_tm: f64,
    gccin_tm: f64,
    bf_t: f64,
    bri_t: f64,
    is_tm: f64,
    is_t: f64,
    ik_tm: f64,
    ibf_tm: f64,
    ibr_tm: f64,
    izeb_tm: f64,
    nzeb_t: f64,
    vgzeb_t: f64,
    ver_t: f64,
    vef_t: f64,
    iss_tm: f64,
    iks_tm: f64,
    iks_t: f64,
    taue_t: f64,
    taub_t: f64,
    tepi_t: f64,
    taur_t: f64,
    bnt: f64,
    an: f64,
    deg_t: f64,
    ihc_m: f64,
    scrcv_m: f64,
    cje_tm: f64,
    cjc_tm: f64,
    cjs_tm: f64,
    cbeo_m: f64,
    cbco_m: f64,
    pow2_2m_pe: f64,
    pow2_pem2: f64,
    vcrit: f64,
}

/// Temperature scaling (`tscaling.inc`) at the ambient temperature `t`
/// (°C, `DTA` included) for the multiplicity `mult`.
fn tscale(p: &P, t: f64, mult: f64, npn: bool) -> Tp {
    let (an, bn) = if npn {
        (7.03e7, 1.23e8)
    } else {
        (1.58e8, 2.04e8)
    };
    let trk = p.tnom + C2K;
    let tk = t + C2K;
    let pow2_2m_pe = 2.0f64.powf(2.0 - p.pe);
    let vgzebok = max_logexp(p.vgzeb + p.avgeb * trk * trk / (trk + p.tvgeb), 0.05, 0.1);
    let vgzeb_tr = p.vgzeb;
    let inv_vgzeb_tr = 1.0 / vgzeb_tr;
    let inv_vde = 1.0 / p.vde;

    let tn = tk / trk;
    let vt = KB_DIV_QQ * tk;
    let vtr = KB_DIV_QQ * trk;
    let vdt_inv = 1.0 / vt - 1.0 / vtr;
    let ln_tn = tn.ln();
    let vgzeb_t = max_logexp(vgzebok - p.avgeb * tk * tk / (tk + p.tvgeb), 0.05, 0.1);

    let ude_t = -3.0 * vt * ln_tn + p.vde * tn + (1.0 - tn) * p.vgb;
    let vde_t = max_logexp(ude_t, VDLOW, vt);
    let udc_t = -3.0 * vt * ln_tn + p.vdc * tn + (1.0 - tn) * p.vgc;
    let vdc_t = max_logexp(udc_t, VDLOW, vt);
    let uds_t = -3.0 * vt * ln_tn + p.vds * tn + (1.0 - tn) * p.vgs;
    let vds_t = max_logexp(uds_t, VDLOW, vt);
    let inv_vde_t = 1.0 / vde_t;
    let cje_t_div_cje = (p.vde * inv_vde_t).powf(p.pe);
    let cje_t = p.cje * cje_t_div_cje;
    let cjs_t = p.cjs * (p.vds / vds_t).powf(p.ps);
    let cjcscale = (1.0 - p.xp) * (p.vdc / vdc_t).powf(p.pc) + p.xp;
    let cjcscale_inv = 1.0 / cjcscale;
    let cjc_t = p.cjc * cjcscale;
    let xp_t = p.xp * cjcscale_inv;

    let re_t = p.re * (ln_tn * p.ae).exp();
    let rbv_t = p.rbv * (ln_tn * (p.ab - p.aqbo)).exp();
    let rbc_t = p.rbc * (ln_tn * p.aex).exp();
    let rccxx_t = p.rcc * (ln_tn * p.ac).exp();
    let rccex_t = p.rcblx * (ln_tn * p.acbl).exp();
    let rccin_t = p.rcbli * (ln_tn * p.acbl).exp();
    let rcv_t = p.rcv * (ln_tn * p.aepi).exp();

    let bf_t = p.bf * (ln_tn * (p.ae - p.ab - p.aqbo)).exp() * (-p.dvgbf * vdt_inv).exp();
    let bri_t = p.bri * (-p.dvgbr * vdt_inv).exp();

    let is_t = p.is * (ln_tn * (4.0 - p.ab - p.aqbo + p.dais)).exp() * (-p.vgb * vdt_inv).exp();
    let ik_t = p.ik * (ln_tn * (1.0 - p.ab)).exp();
    let ibf_t = p.ibf * (ln_tn * (6.0 - 2.0 * p.mlf)).exp() * (-p.vgj * vdt_inv / p.mlf).exp();
    let ibr_t = p.ibr * tn * tn * (-p.vgc * vdt_inv / 2.0).exp();

    let x = (vgzeb_t * inv_vgzeb_tr).powf(-0.5);
    let y = 1.0 / cje_t_div_cje;
    let nzeb_t =
        p.nzeb * vgzeb_t * vgzeb_t * x * y * p.vde * inv_vde_t * inv_vgzeb_tr * inv_vgzeb_tr;
    let izeb_t =
        p.izeb * x * vde_t * vde_t * inv_vde * inv_vde * cje_t_div_cje * (p.nzeb - nzeb_t).exp();

    let x = (ln_tn * p.aqbo).exp();
    let vef_t = p.vef * x * cjcscale_inv;
    let ver_t = p.ver * x * y;

    let iss_t = p.iss * (ln_tn * (4.0 - p.as_)).exp() * (-p.vgs * vdt_inv).exp();
    let iks_t = if iss_t > 0.0 {
        p.iks * (ln_tn * (1.0 - p.as_)).exp() * (is_t / p.is) * (p.iss / iss_t)
    } else {
        p.iks * (ln_tn * (1.0 - p.as_)).exp()
    };

    let taue_t = p.taue * (ln_tn * (p.ab - 2.0)).exp() * (-p.dvgte * vdt_inv).exp();
    let taub_t = p.taub * (ln_tn * (p.aqbo + p.ab - 1.0)).exp();
    let tepi_t = p.tepi * (ln_tn * (p.aepi - 1.0)).exp();
    let taur_t = p.taur * (taub_t + tepi_t) / (p.taub + p.tepi);

    let tk300 = tk - 300.0;
    let bnt = if tk < 525.0 {
        bn * (1.0 + 7.2e-4 * tk300 - 1.6e-6 * tk300 * tk300)
    } else {
        bn * 1.081
    };
    let deg_t = p.deg * (ln_tn * p.aqbo).exp();

    let inv_mult = 1.0 / mult;
    let is_tm = is_t * mult;
    let rccxx_tm = rccxx_t * inv_mult;
    let g = |r: f64, rt: f64| if r > 0.0 { 1.0 / (rt * inv_mult) } else { 0.0 };
    Tp {
        tk,
        vt,
        vde_t,
        vdc_t,
        vds_t,
        inv_vde_t,
        xp_t,
        re_tm: re_t * inv_mult,
        rbc_tm: rbc_t * inv_mult,
        rbv_tm: rbv_t * inv_mult,
        rccxx_tm,
        rcv_tm: rcv_t * inv_mult,
        gccxx_tm: g(p.rcc, rccxx_t),
        gccex_tm: g(p.rcblx, rccex_t),
        gccin_tm: g(p.rcbli, rccin_t),
        bf_t,
        bri_t,
        is_tm,
        is_t,
        ik_tm: ik_t * mult,
        ibf_tm: ibf_t * mult,
        ibr_tm: ibr_t * mult,
        izeb_tm: izeb_t * mult,
        nzeb_t,
        vgzeb_t,
        ver_t,
        vef_t,
        iss_tm: iss_t * mult,
        iks_tm: iks_t * mult,
        iks_t,
        taue_t,
        taub_t,
        tepi_t,
        taur_t,
        bnt,
        an,
        deg_t,
        ihc_m: p.ihc * mult,
        scrcv_m: p.scrcv * inv_mult,
        cje_tm: cje_t * mult,
        cjc_tm: cjc_t * mult,
        cjs_tm: cjs_t * mult,
        cbeo_m: p.cbeo * mult,
        cbco_m: p.cbco * mult,
        pow2_2m_pe,
        pow2_pem2: 1.0 / pow2_2m_pe,
        vcrit: vt * (vt / (std::f64::consts::SQRT_2 * is_tm)).ln(),
    }
}

#[derive(Debug, Clone)]
struct Mextram {
    name: String,
    /// TYPE: +1 NPN, -1 PNP.
    ty: f64,
    mult: f64,
    off: bool,
    temp: Option<f64>,
    p: P,
    t: Tp,
    k: Kernel<NC>,
    op: Op,
}

struct Eval {
    i: [D; NT],
    q: [D; 9],
    op: Op,
}

/// Operating-point quantities for the noise model (`noise.inc`).
#[derive(Debug, Clone, Default)]
struct Op {
    /// Collector shot-noise current (If + Ir) / qBI.
    icn: f64,
    ib1: f64,
    ib2: f64,
    izteb: f64,
    ib1_s: f64,
    ib3: f64,
    iex: f64,
    xiex: f64,
    isub: f64,
    xisub: f64,
    rb2: f64,
    e_vb1b2: f64,
    iavl: f64,
    gem: f64,
}

impl Mextram {
    fn update_temp(&mut self, temp: f64) {
        let t = self.temp.unwrap_or(temp) + self.p.dta;
        self.t = tscale(&self.p, t, self.mult, self.ty > 0.0);
    }

    /// Currents into every terminal and the charges of [`QBR`] at the raw
    /// controls `u` (`evaluate.inc`).
    fn eval(&self, u: &[f64; NC], gmin: f64) -> Eval {
        let p = &self.p;
        let t = &self.t;
        let ty = self.ty;
        let x: [D; NC] = std::array::from_fn(|k| D::var(u[k], k));
        let vt = t.vt;
        let vt_inv = 1.0 / vt;
        let vb2c1 = ty * x[UB2C1];
        let vb2c2 = ty * x[UB2C2];
        let vb2e1 = ty * x[UB2E1];
        let vb1e1 = ty * x[UB1E1];
        let vb1b2 = ty * x[UB1B2];
        let vsc1 = ty * x[USC1];
        let vc1c2 = ty * x[UC1C2];
        let vee1 = ty * x[UEE1];
        let vbb1 = ty * x[UBB1];
        let vbe = ty * x[UBE];
        let vbc = ty * x[UBC];
        let vc4c1 = if p.rcbli > 0.0 {
            ty * x[UC4C1]
        } else {
            D::cst(0.0)
        };
        let vc3c4 = if p.rcblx > 0.0 {
            ty * x[UC3C4]
        } else {
            D::cst(0.0)
        };
        let vb1c4 = vb1b2 + vb2c2 - vc1c2 - vc4c1;
        let vcc3 = -vbc + vbb1 + vb1c4 - vc3c4;
        let vbc3 = vbc + vcc3;

        let e_vb2c2 = exp_lin(vb2c2 * vt_inv);
        let e_vb2e1 = exp_lin(vb2e1 * vt_inv);
        let e_vb1e1 = exp_lin(vb1e1 * vt_inv);
        let e_vb1c4 = exp_lin(vb1c4 * vt_inv);
        let e_vb1b2 = exp_lin(vb1b2 * vt_inv);
        let e_vbc3 = exp_lin(vbc3 * vt_inv);
        let e_vsc1 = exp_lin(vsc1 * vt_inv);
        let vdc_t = t.vdc_t;
        let e_vbc3_vdc = exp_lin((vbc3 - vdc_t) * vt_inv);
        let e_vb1c4_vdc = exp_lin((vb1c4 - vdc_t) * vt_inv);
        let e_vb2c2_vdc = exp_lin((vb2c2 - vdc_t) * vt_inv);
        let e_vb2c1_vdc = exp_lin((vb2c1 - vdc_t) * vt_inv);

        // epilayer model
        let k0 = (1.0 + 4.0 * e_vb2c2_vdc).sqrt();
        let kw = (1.0 + 4.0 * e_vb2c1_vdc).sqrt();
        let mut pw = 2.0 * e_vb2c1_vdc / (1.0 + kw);
        if pw.v < TEN_M40 {
            pw = D::cst(0.0);
        }
        let ec = vt * (k0 - kw - ((k0 + 1.0) / (kw + 1.0)).ln());
        let ic1c2 = (ec + vc1c2) / t.rcv_tm;
        let (ihc_m, scrcv_m, rcv_tm) = (t.ihc_m, t.scrcv_m, t.rcv_tm);
        let (iqs, p0star, e_vb2c2star, xi_w, vxi0, vch, icap, icap_ihc);
        if ic1c2.v > 0.0 {
            let tmp_v = lin_log(vb2c1, 100.0);
            let vqs_th = vdc_t + 2.0 * vt * (0.5 * ic1c2 * rcv_tm * vt_inv + 1.0).ln() - tmp_v;
            let eps_vdc = 0.2 * vdc_t;
            let vqs = max_hyp0(vqs_th, eps_vdc);
            iqs = vqs * (vqs + ihc_m * scrcv_m) / (scrcv_m * (vqs + ihc_m * rcv_tm));
            let ic1c2_iqs = ic1c2 / iqs;
            let alpha1 = dmax_logexp(ic1c2_iqs, 1.0, p.axi);
            let alpha = alpha1 / (1.0 + p.axi * (1.0 + (-1.0 / p.axi).exp()).ln());
            let vyi = vqs / (ihc_m * scrcv_m);
            let yi = (1.0 + (1.0 + 4.0 * alpha * vyi * (1.0 + vyi)).sqrt())
                / (2.0 * alpha * (1.0 + vyi));
            xi_w = 1.0 - yi / (1.0 + pw * yi);
            let gp0 = 0.5 * ic1c2 * rcv_tm * xi_w * vt_inv;
            let gp0_help = 2.0 * gp0 + pw * (pw + gp0 + 1.0);
            let gp02 = 0.5 * (gp0 - 1.0);
            let sqr_arg = gp02 * gp02 + gp0_help;
            let mut p0 = if gp0.v >= 1.0 {
                gp02 + sqr_arg.sqrt()
            } else {
                gp0_help / (sqr_arg.sqrt() - gp02)
            };
            if p0.v < TEN_M40 {
                p0 = D::cst(0.0);
            }
            p0star = p0;
            e_vb2c2star = p0star * (p0star + 1.0) * (vdc_t * vt_inv).exp();
            let b1 = 0.5 * scrcv_m * (ic1c2 - ihc_m);
            let b2 = scrcv_m * rcv_tm * ihc_m * ic1c2;
            vxi0 = b1 + (b1 * b1 + b2).sqrt();
            vch = vdc_t * (0.1 + 2.0 * ic1c2 / (ic1c2 + iqs));
            icap = ihc_m * ic1c2 / (ihc_m + ic1c2);
            icap_ihc = ihc_m / (ihc_m + ic1c2);
        } else {
            iqs = D::cst(0.0);
            p0star = 2.0 * e_vb2c2_vdc / (1.0 + k0);
            e_vb2c2star = e_vb2c2;
            xi_w = if vc1c2.v.abs() < 1.0e-5 * vt || ec.v.abs() < TEN_M40 * vt * (k0.v + kw.v) {
                let pav = 0.5 * (p0star + pw);
                pav / (pav + 1.0)
            } else {
                ec / (ec + vb2c2 - vb2c1)
            };
            vxi0 = vc1c2;
            vch = D::cst(0.1 * vdc_t);
            icap = ic1c2;
            icap_ihc = 1.0 - icap / ihc_m;
        }
        let _ = iqs;

        // effective emitter junction capacitance bias
        let vde_t = t.vde_t;
        let vfe = vde_t * (1.0 - AJE.powf(-1.0 / p.pe));
        let a_vde = 0.1 * vde_t;
        let vje = dmin_logexp(vb2e1, vfe, a_vde);
        let e0be = (1.0 - vje * t.inv_vde_t).powf(1.0 - p.pe);
        let vte = vde_t / (1.0 - p.pe) * (1.0 - e0be) + AJE * (vb2e1 - vje);

        // effective collector junction capacitance bias
        let vjunc = vb2c1 + vxi0;
        let bjc = (AJC - t.xp_t) / (1.0 - t.xp_t);
        let vfc = vdc_t * (1.0 - bjc.powf(-1.0 / p.pc));
        let vjc = dmin_logexp_d(vjunc, vfc, vch);
        let f_i = icap_ihc.powf(p.mc);
        let vcv = vdc_t / (1.0 - p.pc) * (1.0 - f_i * (1.0 - vjc / vdc_t).powf(1.0 - p.pc))
            + f_i * bjc * (vjunc - vjc);
        let vtc = (1.0 - t.xp_t) * vcv + t.xp_t * vb2c1;

        // transfer current
        let (is_tm, ik_tm) = (t.is_tm, t.ik_tm);
        let if0 = 4.0 * is_tm / ik_tm;
        let f1 = if0 * e_vb2e1;
        let n0 = f1 / (1.0 + (1.0 + f1).sqrt());
        let f2 = if0 * e_vb2c2star;
        let nb = f2 / (1.0 + (1.0 + f2).sqrt());
        let q0i = if p.deg == 0.0 {
            1.0 + vte / t.ver_t + vtc / t.vef_t
        } else {
            let term_e = (vte / t.ver_t + 1.0) * t.deg_t * vt_inv;
            let term_c = -vtc / t.vef_t * t.deg_t * vt_inv;
            (term_e.exp() - term_c.exp()) / ((t.deg_t * vt_inv).exp() - 1.0)
        };
        let q1i = max_hyp0(q0i, 0.1);
        let qbi = q1i * (1.0 + 0.5 * (n0 + nb));
        let ir = is_tm * e_vb2c2star;
        let if_ = is_tm * e_vb2e1;
        let in_ = (if_ - ir) / qbi;

        // base and substrate currents
        let ibf0 = is_tm / t.bf_t;
        let ib1 = if p.xrec == 0.0 {
            (1.0 - p.xibi) * ibf0 * (e_vb2e1 - 1.0)
        } else {
            (1.0 - p.xibi)
                * ibf0
                * ((1.0 - p.xrec) * (e_vb2e1 - 1.0)
                    + p.xrec * (e_vb2e1 + e_vb2c2star - 2.0) * (1.0 + vtc / t.vef_t))
        };
        let ib1_s = p.xibi * ibf0 * (e_vb1e1 - 1.0);
        let tmp_exp = exp_lin(vb2e1 * vt_inv / p.mlf);
        let ib2 = t.ibf_tm * (tmp_exp - 1.0) + gmin * vb2e1;
        let tmp_exp = exp_lin(0.5 * vb1c4 * vt_inv);
        let ib3 =
            t.ibr_tm * (e_vb1c4 - 1.0) / (tmp_exp + (0.5 * p.vlr * vt_inv).exp()) + gmin * vb1c4;

        // emitter-base Zener tunneling current
        let izteb = if p.izeb > 0.0 && p.nzeb > 0.0 && vb2e1.v < 0.0 {
            let pe = p.pe;
            let e_zeb = exp_lin(t.nzeb_t * (1.0 - (t.pow2_2m_pe / (2.0 * e0be))));
            let xx = vb2e1 * t.inv_vde_t;
            let de0be = (-xx).powf(-2.0 - pe)
                * (pe * (1.0 - pe * pe - 3.0 * xx * (pe - 1.0)) - 6.0 * xx * xx * (pe - 1.0 + xx))
                * (1.0 / 6.0);
            let ed_zeb = exp_lin(vb2e1 * t.pow2_2m_pe * t.nzeb_t / (t.vgzeb_t * de0be));
            let dzeb = -vb2e1 - t.vgzeb_t * de0be * (1.0 - ed_zeb) / (t.pow2_2m_pe * t.nzeb_t);
            2.0 * t.izeb_tm * dzeb * e0be * e_zeb * t.inv_vde_t * t.pow2_pem2
        } else {
            D::cst(0.0)
        };

        // Iex, Isub (XIex, XIsub): Mextram 504.9 and earlier
        let g1 = if0 * e_vb1c4;
        let g2 = 4.0 * e_vb1c4_vdc;
        let nbex = g1 / (1.0 + (1.0 + g1).sqrt());
        let pwex = g2 / (1.0 + (1.0 + g2).sqrt());
        let mut iex = (1.0 / t.bri_t) * (0.5 * ik_tm * nbex - is_tm);
        let mut isub = 2.0 * t.iss_tm * (e_vb1c4 - 1.0)
            / (1.0 + (1.0 + 4.0 * (is_tm / t.iks_tm) * e_vb1c4).sqrt());
        let isf = t.iss_tm * (e_vsc1 - 1.0);
        let mut xiex = D::cst(0.0);
        let mut xisub = D::cst(0.0);
        let (fex, xnbex);
        // any non-zero EXMOD is the extended model (504.8 has only 0 and 1;
        // oracle: LTspice gives exmod=2 the exmod=1 currents, mextram_dc2)
        if p.exmod != 0.0 {
            iex *= 1.0 - p.xext;
            isub *= 1.0 - p.xext;
            let xg1 = if0 * e_vbc3;
            xnbex = xg1 / (1.0 + (1.0 + xg1).sqrt());
            let ximex = p.xext * (0.5 * ik_tm * xnbex - is_tm) / t.bri_t;
            let ximsub = p.xext * 2.0 * t.iss_tm * (e_vbc3 - 1.0)
                / (1.0 + (1.0 + 4.0 * t.is_t / t.iks_t * e_vbc3).sqrt());
            let vex_bias = p.xext * (is_tm / t.bri_t + t.iss_tm) * t.rccxx_tm;
            let vex = vt * (2.0 - (vex_bias * vt_inv).ln());
            let vdif = vbc3 - vex;
            let vbex = max_hyp0(vdif, 0.11);
            fex = vbex / (vex_bias + (ximex + ximsub) * t.rccxx_tm + vbex);
            xiex = fex * ximex;
            xisub = fex * ximsub;
        } else {
            fex = D::cst(0.0);
            xnbex = D::cst(0.0);
        }

        // variable base resistance
        let q0q = 1.0 + vte / t.ver_t + vtc / t.vef_t;
        let q1q = max_hyp0(q0q, 0.1);
        let qbq = q1q * (1.0 + 0.5 * (n0 + nb));
        let rb2 = 3.0 * t.rbv_tm / qbq;
        let ib1b2 = (2.0 * vt * (e_vb1b2 - 1.0) + vb1b2) / rb2;

        // weak-avalanche current
        let mut iavl = D::cst(0.0);
        let mut gem_v = 0.0;
        if ic1c2.v > 0.0 && vb2c1.v < vdc_t {
            let de_dx0 = 2.0 * p.vavl / (p.wavl * p.wavl);
            let sqr_arg = (vdc_t - vb2c1) / icap_ihc;
            let xd = (2.0 * sqr_arg / de_dx0).sqrt();
            let weff = if p.exavl == 0.0 {
                D::cst(p.wavl)
            } else {
                let xi_w1 = 1.0 - 0.5 * xi_w;
                p.wavl * xi_w1 * xi_w1
            };
            let wd = xd * weff / (xd * xd + weff * weff).sqrt();
            let eav = (vdc_t - vb2c1) / wd;
            let e0 = eav + 0.5 * wd * de_dx0 * icap_ihc;
            let em = if p.exavl == 0.0 {
                e0
            } else {
                let shw = 1.0 + 2.0 * p.sfh * (1.0 + 2.0 * xi_w);
                let efi = (1.0 + p.sfh) / (1.0 + 2.0 * p.sfh);
                let ew = eav - 0.5 * wd * de_dx0 * (efi - ic1c2 / (ihc_m * shw));
                let sqr_arg = (ew - e0) * (ew - e0) + 0.1 * eav * eav * icap / ihc_m;
                0.5 * (ew + e0 + sqr_arg.sqrt())
            };
            let em_eav_em = (em - eav) / em;
            let bnt = t.bnt;
            let gem = if em_eav_em.v.abs() > TEN_M07 {
                let lambda = 0.5 * wd / em_eav_em;
                t.an / bnt
                    * em
                    * lambda
                    * ((-bnt / em).exp() - (-bnt / em * (1.0 + weff / lambda)).exp())
            } else {
                t.an * weff * (-bnt / em).exp()
            };
            let gmax = vt / (ic1c2 * (t.rbc_tm + rb2)) + qbi / t.bf_t + t.re_tm / (t.rbc_tm + rb2);
            iavl = ic1c2 * gem / (gem + gem / gmax + 1.0);
            gem_v = gem.v;
        }

        // charges
        let qte = (1.0 - p.xcje) * t.cje_tm * vte;
        let vje_s = dmin_logexp(vb1e1, vfe, a_vde);
        let qte_s = p.xcje
            * t.cje_tm
            * (vde_t / (1.0 - p.pe) * (1.0 - (1.0 - vje_s * t.inv_vde_t).powf(1.0 - p.pe))
                + AJE * (vb1e1 - vje_s));
        let qtc = p.xcjc * t.cjc_tm * vtc;
        let qb0 = t.taub_t * ik_tm;
        let qbe_qs = 0.5 * qb0 * n0 * q1q;
        let qbc_qs = 0.5 * qb0 * nb * q1q;
        let a_vdc = 0.1 * vdc_t;
        let vjcex = dmin_logexp(vb1c4, vfc, a_vdc);
        let vtexv = vdc_t / (1.0 - p.pc) * (1.0 - (1.0 - vjcex / vdc_t).powf(1.0 - p.pc))
            + bjc * (vb1c4 - vjcex);
        let qtex =
            t.cjc_tm * ((1.0 - t.xp_t) * vtexv + t.xp_t * vb1c4) * (1.0 - p.xcjc) * (1.0 - p.xext);
        let xvjcex = dmin_logexp(vbc3, vfc, a_vdc);
        let xvtexv = vdc_t / (1.0 - p.pc) * (1.0 - (1.0 - xvjcex / vdc_t).powf(1.0 - p.pc))
            + bjc * (vbc3 - xvjcex);
        let xqtex = t.cjc_tm * ((1.0 - t.xp_t) * xvtexv + t.xp_t * vbc3) * (1.0 - p.xcjc) * p.xext;
        let vds_t = t.vds_t;
        let a_vds = 0.1 * vds_t;
        let vfs = vds_t * (1.0 - AJS.powf(-1.0 / p.ps));
        let vjs = dmin_logexp(vsc1, vfs, a_vds);
        let qts = t.cjs_tm
            * (vds_t / (1.0 - p.ps) * (1.0 - (1.0 - vjs / vds_t).powf(1.0 - p.ps))
                + AJS * (vsc1 - vjs));
        let qe0 = t.taue_t * ik_tm * (is_tm / ik_tm).powf(1.0 / p.mtau);
        let tmp_exp = exp_lin(vb2e1 / (p.mtau * vt));
        let qe_ = qe0 * (tmp_exp - 1.0);
        let qepi0 = 4.0 * t.tepi_t * vt / rcv_tm;
        let qepi = 0.5 * qepi0 * xi_w * (p0star + pw + 2.0);
        let mut qex = t.taur_t * 0.5 * (qb0 * nbex + qepi0 * pwex) / (t.taub_t + t.tepi_t);
        let mut xqex = D::cst(0.0);
        if p.exmod != 0.0 {
            qex *= 1.0 - p.xext;
            let xg2 = 4.0 * e_vbc3_vdc;
            let xpwex = xg2 / (1.0 + (1.0 + xg2).sqrt());
            xqex = 0.5 * fex * p.xext * t.taur_t * (qb0 * xnbex + qepi0 * xpwex)
                / (t.taub_t + t.tepi_t);
        }
        let (qb1b2, qbe, qbc);
        if p.exphi == 1.0 {
            let dvte_vje = (1.0 - vje * t.inv_vde_t).powf(-p.pe) - AJE;
            let vb2e1_vfe = (vb2e1 - vfe) / a_vde;
            let dvje_vb2e1 = if vb2e1_vfe.v < 0.0 {
                1.0 / (1.0 + vb2e1_vfe.exp())
            } else {
                (-vb2e1_vfe).exp() / (1.0 + (-vb2e1_vfe).exp())
            };
            let dvte_vb2e1 = dvte_vje * dvje_vb2e1 + AJE;
            let dqte_vb2e1 = (1.0 - p.xcje) * t.cje_tm * dvte_vb2e1;
            let dn0_vb2e1 = if0 * e_vb2e1 * vt_inv * (0.5 / (1.0 + f1).sqrt());
            let dqbe_vb2e1 = 0.5 * qb0 * q1q * dn0_vb2e1;
            let dqe_vb2e1 = (qe_ + qe0) / (p.mtau * vt);
            qb1b2 = 0.2 * vb1b2 * (dqte_vb2e1 + dqbe_vb2e1 + dqe_vb2e1);
            // LTspice's small-signal capacitances leave out the derivative of
            // the partitioned 1/3 QBE in QBC with respect to Vb2e1 (oracle:
            // base-driven .ac currents; collector drive is unaffected)
            let mut qbe_part = qbe_qs;
            qbe_part.d[UB2E1] = 0.0;
            qbc = qbe_part * (1.0 / 3.0) + qbc_qs;
            qbe = 2.0 * qbe_qs * (1.0 / 3.0);
        } else {
            qb1b2 = D::cst(0.0);
            qbe = qbe_qs;
            qbc = qbc_qs;
        }

        // branch currents (into the device at the first node)
        let mut i = [D::cst(0.0); NT];
        let mut br = |a: usize, b: usize, c: D| {
            let c = ty * c;
            i[a] += c;
            i[b] -= c;
        };
        // LTspice puts gmin in parallel with every nonlinear current
        // branch (oracle: the reference code has it in Ib2 and Ib3 only)
        let vc2e1 = vb2e1 - vb2c2;
        let vb1s = vb1c4 - vsc1 + vc4c1;
        let vbs = vbc3 - vsc1 + vc4c1 + vc3c4;
        br(TC1, TC2, ic1c2);
        br(TC2, TE1, in_ + gmin * vc2e1);
        br(TB1, TE1, ib1_s + gmin * vb1e1);
        br(TB2, TE1, ib1 + ib2 - izteb);
        br(TB1, TS, isub + gmin * vb1s);
        br(TB, TS, xisub + gmin * vbs);
        br(TS, TC1, isf + gmin * vsc1);
        br(TB1, TB2, ib1b2);
        br(TB2, TC2, -iavl + gmin * vb2c2);
        br(TE, TE1, vee1 / t.re_tm);
        br(TB, TB1, vbb1 / t.rbc_tm);
        // collector network (collapsed nodes share an unknown)
        br(TB, TC3, xiex + gmin * vbc3);
        br(TC, TC3, vcc3 * t.gccxx_tm);
        br(TC4, TC1, vc4c1 * t.gccin_tm);
        br(TB1, TC4, ib3 + iex);
        br(TC3, TC4, vc3c4 * t.gccex_tm);
        let q = [
            qte + qbe + qe_,
            qte_s,
            qtc + qbc + qepi,
            qts,
            qb1b2,
            t.cbeo_m * vbe,
            t.cbco_m * vbc,
            xqtex + xqex,
            qtex + qex,
        ]
        .map(|q| ty * q);
        let op = Op {
            icn: ((if_ + ir) / qbi).v,
            ib1: ib1.v,
            // the noise of Ib2 and Ib3 excludes their gmin terms (oracle)
            ib2: ib2.v - gmin * vb2e1.v,
            izteb: izteb.v,
            ib1_s: ib1_s.v,
            ib3: ib3.v - gmin * vb1c4.v,
            iex: iex.v,
            xiex: xiex.v,
            isub: isub.v,
            xisub: xisub.v,
            rb2: rb2.v,
            e_vb1b2: e_vb1b2.v,
            iavl: iavl.v,
            gem: gem_v,
        };
        Eval { i, q, op }
    }
}

/// True if a BJT model card selects Mextram (`level=504` or `level=2`).
pub fn is_mextram(m: Option<&Model>) -> bool {
    m.is_some_and(|m| matches!(mp(Some(m), "level", 1.0).round() as i64, 2 | 504))
}

#[derive(Debug, Default)]
pub struct MextramGroup {
    devs: Vec<Mextram>,
}

impl MextramGroup {
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        sp: &SimParams,
    ) -> Result<(), SimError> {
        let ty = if model.is_some_and(|m| {
            m.kind.eq_ignore_ascii_case("pnp") || m.kind.eq_ignore_ascii_case("lpnp")
        }) {
            -1.0
        } else {
            1.0
        };
        let p = P::from_model(model, sp);
        let (c, b, em) = (
            e.nodes[0] as usize,
            e.nodes[1] as usize,
            e.nodes[2] as usize,
        );
        let s = e.nodes.get(3).map_or(0, |&n| n as usize);
        let term = vec![c, b, em, s, 0, 0, 0, 0, 0, 0, 0];
        let mut k = Kernel::new(term, CTRL.to_vec(), QBR.to_vec());
        k.n_check = 4;
        // the internal nodes' net currents are KCL residuals of large
        // branch currents; with DEG=1e-9 their round-off alone exceeds
        // abstol at the operating point (coverage `mextram_dcauto1`)
        k.no_check = (1 << TE1)
            | (1 << TB1)
            | (1 << TB2)
            | (1 << TC1)
            | (1 << TC2)
            | (1 << TC3)
            | (1 << TC4);
        let area = param(e, &["area"]).unwrap_or(1.0);
        let m = param(e, &["m"]).unwrap_or(1.0);
        let mut d = Mextram {
            name: e.name.clone(),
            ty,
            mult: area * m,
            off: has_flag(e, "off"),
            // LTspice ignores the instance temperature of a Mextram
            // device (oracle: `temp=60` changes nothing)
            temp: None,
            p,
            t: Tp::default(),
            k,
            op: Op::default(),
        };
        d.update_temp(sp.temp);
        self.devs.push(d);
        Ok(())
    }
}

impl DeviceGroup for MextramGroup {
    fn kind(&self) -> &'static str {
        "Q"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let n = d.name.clone();
            let term = &mut d.k.term;
            term[TE1] = a.internal_node(format!("{n}#e1"));
            term[TB1] = a.internal_node(format!("{n}#b1"));
            term[TB2] = a.internal_node(format!("{n}#b2"));
            term[TC1] = a.internal_node(format!("{n}#c1"));
            term[TC2] = a.internal_node(format!("{n}#c2"));
            term[TC4] = if d.p.rcbli > 0.0 {
                a.internal_node(format!("{n}#c4"))
            } else {
                term[TC1]
            };
            term[TC3] = if d.p.rcblx > 0.0 {
                a.internal_node(format!("{n}#c3"))
            } else {
                term[TC4]
            };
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
            let ty = d.ty;
            let u_raw = d.k.controls(ck.x);
            let mut u = u_raw;
            let check = ck.init != InitMode::Junction;
            let mut limited = false;
            if ck.init == InitMode::Junction {
                u = [0.0; NC];
                if !d.off {
                    u[UB2E1] = ty * d.t.vcrit;
                    u[UB1E1] = ty * d.t.vcrit;
                    u[UBE] = ty * d.t.vcrit;
                }
            } else {
                let old = d.k.old(ck.st);
                for j in LIMITED {
                    let (v, l) = pnjlim(ty * u[j], ty * old[j], d.t.vt, d.t.vcrit);
                    u[j] = ty * v;
                    limited |= l;
                }
            }
            let ev = d.eval(&u, gmin);
            let conv = d.k.load(ck, &u_raw, &u, &ev.i, &ev.q, check);
            d.op = ev.op;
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
        // constants of the reference code
        const KB: f64 = 1.3806226e-23;
        const QQ: f64 = 1.6021918e-19;
        for d in &self.devs {
            let (p, t, o) = (&d.p, &d.t, &d.op);
            let n = &d.k.term;
            let mut push = |part: &'static str, port: NoisePort, psd: f64| {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part,
                    port,
                    psd,
                })
            };
            let cur = |a: usize, b: usize| NoisePort::Current(n[a], n[b]);
            let common = 4.0 * KB * t.tk;
            let f = c.freq;
            let fl = |k: f64, i: f64, a: f64| {
                if f <= 0.0 || k == 0.0 {
                    0.0
                } else {
                    k * i.abs().max(1e-300).powf(a) / f
                }
            };
            let kf_m = p.kf * d.mult.powf(1.0 - p.af);
            let ex_fn = 2.0 * (p.mlf - 1.0) + p.af * (2.0 - p.mlf);
            let kfn_m = p.kfn * d.mult.powf(1.0 - ex_fn);
            // LTspice's names and order (oracle)
            push("Rcc", cur(TC, TC3), common * t.gccxx_tm);
            push("Rcblx", cur(TC3, TC4), common * t.gccex_tm);
            push("Rcbli", cur(TC4, TC1), common * t.gccin_tm);
            push("Rbc", cur(TB, TB1), common / t.rbc_tm);
            push(
                "Rbv",
                cur(TB1, TB2),
                common / o.rb2 * (4.0 * o.e_vb1b2 + 5.0) / 3.0,
            );
            push("Re", cur(TE, TE1), common / t.re_tm);
            let two_q = 2.0 * QQ;
            let navl = p.kavl * two_q * o.iavl;
            let g = o.gem;
            push("Ic", cur(TC2, TE1), two_q * o.icn.abs());
            // avalanche noise (Kavl): the collector and base parts of the
            // definition document; its correlation term iNB iNC* = -Kavl 2q
            // Iavl (2 + 2 Gem) is an uncorrelated collector generator of that
            // magnitude in LTspice (oracle: the IavlBC output equals it
            // through the collector transfer function at every frequency)
            push("IavlCC", cur(TC2, TE1), navl * (3.0 + 2.0 * g));
            push("IavlBB", cur(TB2, TE1), navl * (1.0 + 2.0 * g));
            push("IavlBC", cur(TC2, TE1), navl * (2.0 + 2.0 * g));
            push(
                "Ib",
                cur(TB2, TE1),
                two_q * (o.ib1.abs() + o.ib2.abs() + o.izteb.abs()),
            );
            let xibi1 = 1.0 - p.xibi;
            push(
                "Ibfl",
                cur(TB2, TE1),
                if xibi1 > 0.0 {
                    xibi1 * fl(kf_m, o.ib1 / xibi1, p.af)
                } else {
                    0.0
                } + fl(kfn_m, o.ib2, ex_fn),
            );
            push("Ib3", cur(TB1, TC4), two_q * o.ib3.abs());
            push("Ib3fl", cur(TB1, TC4), fl(kf_m, o.ib3, p.af));
            push("SIb1", cur(TE1, TB1), two_q * o.ib1_s.abs());
            push(
                "SIb1fl",
                cur(TE1, TB1),
                if p.xibi > 0.0 {
                    p.xibi * fl(kf_m, o.ib1_s / p.xibi, p.af)
                } else {
                    0.0
                },
            );
            push("Iex", cur(TB1, TC4), two_q * o.iex.abs());
            let xe = if p.exmod != 0.0 { p.xext } else { 0.0 };
            push(
                "Iexfl",
                cur(TB1, TC4),
                if xe < 1.0 {
                    (1.0 - xe) * fl(kf_m, o.iex / (1.0 - xe), p.af)
                } else {
                    0.0
                },
            );
            push("XIex", cur(TB, TC3), two_q * o.xiex.abs());
            push(
                "XIexfl",
                cur(TB, TC3),
                if xe > 0.0 {
                    xe * fl(kf_m, o.xiex / xe, p.af)
                } else {
                    0.0
                },
            );
            push("Isub", cur(TB1, TS), two_q * o.isub.abs());
            push("XIsub", cur(TB, TS), two_q * o.xisub.abs());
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
            for t in [TC, TB, TE, TS] {
                out.push(d.k.itot[t]);
            }
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let i = d.k.ac_currents(x, w);
            for t in [TC, TB, TE, TS] {
                out.push(i[t]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::testutil;

    fn dev(params: &[(&str, f64)]) -> Mextram {
        let m = testutil::model("npn", params);
        let e = testutil::element(
            "Q1",
            tspice_netlist::circuit::ElementKind::Bjt,
            &[1, 2, 3],
            &[],
        );
        let mut g = MextramGroup::default();
        g.add(&e, Some(&m), &SimParams::test_default()).unwrap();
        g.devs.pop().unwrap()
    }

    #[test]
    fn temperature_scaling_is_identity_at_tref() {
        let d = dev(&[("level", 504.0)]);
        assert!((d.t.vde_t / 0.95 - 1.0).abs() < 1e-3);
        assert!((d.t.is_tm / 22e-18 - 1.0).abs() < 1e-12);
        assert!((d.t.bf_t / 215.0 - 1.0).abs() < 1e-12);
    }

    #[test]
    fn kcl_and_forward_current() {
        let d = dev(&[("level", 504.0)]);
        let mut u = [0.0; NC];
        u[UB2E1] = 0.7;
        u[UB1E1] = 0.7;
        u[UBE] = 0.7;
        u[UB2C1] = -2.0;
        u[UB2C2] = -2.0;
        u[UBC] = -2.0;
        u[USC1] = -2.0;
        let ev = d.eval(&u, 0.0);
        let sum: f64 = ev.i.iter().map(|x| x.v).sum();
        assert!(sum.abs() < 1e-18);
        // the transfer current leaves the emitter
        assert!(ev.i[TE1].v < 0.0);
    }
}
