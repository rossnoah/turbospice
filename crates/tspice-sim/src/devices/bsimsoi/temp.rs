//! BSIMSOI 3.2 temperature and size-dependent parameters (`b3soitemp.c`).
//!
//! Translated from the Berkeley BSIMSOI 3.2 reference source
//! (`b3soitemp.c`, release 02/24/04; Copyright 1990 Regents of the
//! University of California, all rights reserved). See the module
//! documentation of [`super`] for the terms of use.
#![allow(
    non_snake_case,
    non_upper_case_globals,
    dead_code,
    unused_parens,
    unused_assignments,
    unused_variables,
    unused_mut,
    clippy::all
)]

use super::defs::{Inst, Model, SizeDep};
use crate::devices::bsim_common::*;

const Kb: f64 = 1.3806226e-23;
const KboQ: f64 = 8.617087e-5;
const EPSOX: f64 = 3.453133e-11;
const EPSSI: f64 = 1.03594e-10;
const PI: f64 = 3.141592654;
const Charge_q: f64 = 1.60219e-19;
const Eg300: f64 = 1.115;
const MAX_EXPL: f64 = 2.688117142e+43;
const MIN_EXPL: f64 = 3.720075976e-44;
const EXPL_THRESHOLD: f64 = 100.0;

/// `DEXP(A, B)` of b3soitemp.c.
fn DEXP1(A: f64) -> f64 {
    if A > EXPL_THRESHOLD {
        MAX_EXPL * (1.0 + A - EXPL_THRESHOLD)
    } else if A < -EXPL_THRESHOLD {
        MIN_EXPL
    } else {
        exp(A)
    }
}

/// Temperature update of the model and the size-dependent parameters of
/// one instance (`Temp` in K). Warnings go to `msgs`.
pub fn temp(
    model: &mut Model,
    here: &mut Inst,
    Temp: f64,
    msgs: &mut Vec<String>,
) -> Result<SizeDep, String> {
    let mut B3SOIinstance: f64 = 0.0;
    let mut b3soiSizeDependParam: f64 = 0.0;
    let mut tmp: f64 = 0.0;
    let mut tmp1: f64 = 0.0;
    let mut tmp2: f64 = 0.0;
    let mut Eg: f64 = 0.0;
    let mut Eg0: f64 = 0.0;
    let mut ni: f64 = 0.0;
    let mut T0: f64 = 0.0;
    let mut T1: f64 = 0.0;
    let mut T2: f64 = 0.0;
    let mut T3: f64 = 0.0;
    let mut T4: f64 = 0.0;
    let mut T5: f64 = 0.0;
    let mut T6: f64 = 0.0;
    let mut Ldrn: f64 = 0.0;
    let mut Wdrn: f64 = 0.0;
    let mut TempRatio: f64 = 0.0;
    let mut Inv_L: f64 = 0.0;
    let mut Inv_W: f64 = 0.0;
    let mut Inv_LW: f64 = 0.0;
    let mut Dw: f64 = 0.0;
    let mut Dl: f64 = 0.0;
    let mut Vtm0: f64 = 0.0;
    let mut Tnom: f64 = 0.0;
    let mut SDphi: f64 = 0.0;
    let mut SDgamma: f64 = 0.0;
    let mut tmp3: f64 = 0.0;
    let mut T7: f64 = 0.0;
    let mut T8: f64 = 0.0;
    let mut T9: f64 = 0.0;
    let mut pParam = SizeDep::default();
    if model.GatesidewallJctPotential < 0.1 {
        model.GatesidewallJctPotential = 0.1;
    }

    Tnom = model.tnom;
    TempRatio = Temp / Tnom;

    model.vcrit = CONSTvt0 * log(CONSTvt0 / (CONSTroot2 * 1.0e-14));
    model.factor1 = sqrt(EPSSI / EPSOX * model.tox);

    Vtm0 = KboQ * Tnom;
    Eg0 = 1.16 - 7.02e-4 * Tnom * Tnom / (Tnom + 1108.0);
    model.eg0 = Eg0;
    model.vtm = KboQ * Temp;

    Eg = 1.16 - 7.02e-4 * Temp * Temp / (Temp + 1108.0);
    // ni is in cm^-3
    ni = 1.45e10 * (Temp / 300.15) * sqrt(Temp / 300.15) * exp(21.5565981 - Eg / (2.0 * model.vtm));

    // loop through all the instances of the model
    // MCJ: Length and Width not initialized
    here.rbodyext = here.bodySquares * model.rbsh;

    Ldrn = here.l;
    Wdrn = here.w;
    pParam.Length = Ldrn;
    pParam.Width = Wdrn;
    pParam.Rth0 = here.rth0;
    pParam.Cth0 = here.cth0;
    T0 = pow(Ldrn, model.Lln);
    T1 = pow(Wdrn, model.Lwn);
    tmp1 = model.Ll / T0 + model.Lw / T1 + model.Lwl / (T0 * T1);
    pParam.dl = model.Lint + tmp1;

    // v2.2.3
    tmp1 = model.Llc / T0 + model.Lwc / T1 + model.Lwlc / (T0 * T1);
    pParam.dlc = model.dlc + tmp1;

    // v3.0
    pParam.dlcig = model.dlcig + tmp1;

    T2 = pow(Ldrn, model.Wln);
    T3 = pow(Wdrn, model.Wwn);
    tmp2 = model.Wl / T2 + model.Ww / T3 + model.Wwl / (T2 * T3);
    pParam.dw = model.Wint + tmp2;

    // v2.2.3
    tmp2 = model.Wlc / T2 + model.Wwc / T3 + model.Wwlc / (T2 * T3);
    pParam.dwc = model.dwc + tmp2;

    pParam.leff = here.l - 2.0 * pParam.dl;
    if pParam.leff <= 0.0 {
        return Err("Effective channel length <= 0".to_string());
    }

    pParam.weff = here.w - here.nbc * model.dwbc - (2.0 - here.nbc) * pParam.dw;
    if pParam.weff <= 0.0 {
        return Err("Effective channel width <= 0".to_string());
    }

    pParam.wdiod = pParam.weff / here.nseg + here.pdbcp;
    pParam.wdios = pParam.weff / here.nseg + here.psbcp;

    pParam.leffCV = here.l - 2.0 * pParam.dlc;
    if pParam.leffCV <= 0.0 {
        return Err("Effective channel length for C-V <= 0".to_string());
    }

    pParam.weffCV = here.w - here.nbc * model.dwbc - (2.0 - here.nbc) * pParam.dwc;
    if pParam.weffCV <= 0.0 {
        return Err("Effective channel width for C-V <= 0".to_string());
    }

    pParam.wdiodCV = pParam.weffCV / here.nseg + here.pdbcp;
    pParam.wdiosCV = pParam.weffCV / here.nseg + here.psbcp;

    pParam.leffCVb = here.l - 2.0 * pParam.dlc - model.dlcb;
    if pParam.leffCVb <= 0.0 {
        return Err("Effective channel length for C-V (body) <= 0".to_string());
    }

    pParam.leffCVbg = pParam.leffCVb + 2.0 * model.dlbg;
    if pParam.leffCVbg <= 0.0 {
        return Err("Effective channel length for C-V (backgate) <= 0".to_string());
    }

    // Not binned - START
    pParam.gamma1 = model.gamma1;
    pParam.gamma2 = model.gamma2;
    pParam.vbx = model.vbx;
    pParam.vbm = model.vbm;
    pParam.xt = model.xt;
    // Not binned - END

    // CV model
    pParam.cf = model.cf;
    pParam.clc = model.clc;
    pParam.cle = model.cle;

    pParam.abulkCVfactor = 1.0 + pow((pParam.clc / pParam.leff), pParam.cle);

    // Added for binning - START
    if model.binUnit == 1.0 {
        Inv_L = 1.0e-6 / pParam.leff;
        Inv_W = 1.0e-6 / pParam.weff;
        Inv_LW = 1.0e-12 / (pParam.leff * pParam.weff);
    } else {
        Inv_L = 1.0 / pParam.leff;
        Inv_W = 1.0 / pParam.weff;
        Inv_LW = 1.0 / (pParam.leff * pParam.weff);
    }
    pParam.npeak =
        model.npeak + model.lnpeak * Inv_L + model.wnpeak * Inv_W + model.pnpeak * Inv_LW;
    pParam.nsub = model.nsub + model.lnsub * Inv_L + model.wnsub * Inv_W + model.pnsub * Inv_LW;
    pParam.ngate =
        model.ngate + model.lngate * Inv_L + model.wngate * Inv_W + model.pngate * Inv_LW;
    pParam.vth0 = model.vth0 + model.lvth0 * Inv_L + model.wvth0 * Inv_W + model.pvth0 * Inv_LW;
    pParam.k1 = model.k1 + model.lk1 * Inv_L + model.wk1 * Inv_W + model.pk1 * Inv_LW;
    pParam.k2 = model.k2 + model.lk2 * Inv_L + model.wk2 * Inv_W + model.pk2 * Inv_LW;
    pParam.k1w1 = model.k1w1 + model.lk1w1 * Inv_L + model.wk1w1 * Inv_W + model.pk1w1 * Inv_LW;
    pParam.k1w2 = model.k1w2 + model.lk1w2 * Inv_L + model.wk1w2 * Inv_W + model.pk1w2 * Inv_LW;
    pParam.k3 = model.k3 + model.lk3 * Inv_L + model.wk3 * Inv_W + model.pk3 * Inv_LW;
    pParam.k3b = model.k3b + model.lk3b * Inv_L + model.wk3b * Inv_W + model.pk3b * Inv_LW;
    pParam.kb1 = model.kb1 + model.lkb1 * Inv_L + model.wkb1 * Inv_W + model.pkb1 * Inv_LW;
    pParam.w0 = model.w0 + model.lw0 * Inv_L + model.ww0 * Inv_W + model.pw0 * Inv_LW;
    pParam.nlx = model.nlx + model.lnlx * Inv_L + model.wnlx * Inv_W + model.pnlx * Inv_LW;
    pParam.dvt0 = model.dvt0 + model.ldvt0 * Inv_L + model.wdvt0 * Inv_W + model.pdvt0 * Inv_LW;
    pParam.dvt1 = model.dvt1 + model.ldvt1 * Inv_L + model.wdvt1 * Inv_W + model.pdvt1 * Inv_LW;
    pParam.dvt2 = model.dvt2 + model.ldvt2 * Inv_L + model.wdvt2 * Inv_W + model.pdvt2 * Inv_LW;
    pParam.dvt0w =
        model.dvt0w + model.ldvt0w * Inv_L + model.wdvt0w * Inv_W + model.pdvt0w * Inv_LW;
    pParam.dvt1w =
        model.dvt1w + model.ldvt1w * Inv_L + model.wdvt1w * Inv_W + model.pdvt1w * Inv_LW;
    pParam.dvt2w =
        model.dvt2w + model.ldvt2w * Inv_L + model.wdvt2w * Inv_W + model.pdvt2w * Inv_LW;
    pParam.u0 = model.u0 + model.lu0 * Inv_L + model.wu0 * Inv_W + model.pu0 * Inv_LW;
    pParam.ua = model.ua + model.lua * Inv_L + model.wua * Inv_W + model.pua * Inv_LW;
    pParam.ub = model.ub + model.lub * Inv_L + model.wub * Inv_W + model.r#pub * Inv_LW;
    pParam.uc = model.uc + model.luc * Inv_L + model.wuc * Inv_W + model.puc * Inv_LW;
    pParam.vsat = model.vsat + model.lvsat * Inv_L + model.wvsat * Inv_W + model.pvsat * Inv_LW;
    pParam.a0 = model.a0 + model.la0 * Inv_L + model.wa0 * Inv_W + model.pa0 * Inv_LW;
    pParam.ags = model.ags + model.lags * Inv_L + model.wags * Inv_W + model.pags * Inv_LW;
    pParam.b0 = model.b0 + model.lb0 * Inv_L + model.wb0 * Inv_W + model.pb0 * Inv_LW;
    pParam.b1 = model.b1 + model.lb1 * Inv_L + model.wb1 * Inv_W + model.pb1 * Inv_LW;
    pParam.keta = model.keta + model.lketa * Inv_L + model.wketa * Inv_W + model.pketa * Inv_LW;
    pParam.ketas =
        model.ketas + model.lketas * Inv_L + model.wketas * Inv_W + model.pketas * Inv_LW;
    pParam.a1 = model.a1 + model.la1 * Inv_L + model.wa1 * Inv_W + model.pa1 * Inv_LW;
    pParam.a2 = model.a2 + model.la2 * Inv_L + model.wa2 * Inv_W + model.pa2 * Inv_LW;
    pParam.rdsw = model.rdsw + model.lrdsw * Inv_L + model.wrdsw * Inv_W + model.prdsw * Inv_LW;
    pParam.prwb = model.prwb + model.lprwb * Inv_L + model.wprwb * Inv_W + model.pprwb * Inv_LW;
    pParam.prwg = model.prwg + model.lprwg * Inv_L + model.wprwg * Inv_W + model.pprwg * Inv_LW;
    pParam.wr = model.wr + model.lwr * Inv_L + model.wwr * Inv_W + model.pwr * Inv_LW;
    pParam.nfactor =
        model.nfactor + model.lnfactor * Inv_L + model.wnfactor * Inv_W + model.pnfactor * Inv_LW;
    pParam.dwg = model.dwg + model.ldwg * Inv_L + model.wdwg * Inv_W + model.pdwg * Inv_LW;
    pParam.dwb = model.dwb + model.ldwb * Inv_L + model.wdwb * Inv_W + model.pdwb * Inv_LW;
    pParam.voff = model.voff + model.lvoff * Inv_L + model.wvoff * Inv_W + model.pvoff * Inv_LW;
    pParam.eta0 = model.eta0 + model.leta0 * Inv_L + model.weta0 * Inv_W + model.peta0 * Inv_LW;
    pParam.etab = model.etab + model.letab * Inv_L + model.wetab * Inv_W + model.petab * Inv_LW;
    pParam.dsub = model.dsub + model.ldsub * Inv_L + model.wdsub * Inv_W + model.pdsub * Inv_LW;
    pParam.cit = model.cit + model.lcit * Inv_L + model.wcit * Inv_W + model.pcit * Inv_LW;
    pParam.cdsc = model.cdsc + model.lcdsc * Inv_L + model.wcdsc * Inv_W + model.pcdsc * Inv_LW;
    pParam.cdscb =
        model.cdscb + model.lcdscb * Inv_L + model.wcdscb * Inv_W + model.pcdscb * Inv_LW;
    pParam.cdscd =
        model.cdscd + model.lcdscd * Inv_L + model.wcdscd * Inv_W + model.pcdscd * Inv_LW;
    pParam.pclm = model.pclm + model.lpclm * Inv_L + model.wpclm * Inv_W + model.ppclm * Inv_LW;
    pParam.pdibl1 =
        model.pdibl1 + model.lpdibl1 * Inv_L + model.wpdibl1 * Inv_W + model.ppdibl1 * Inv_LW;
    pParam.pdibl2 =
        model.pdibl2 + model.lpdibl2 * Inv_L + model.wpdibl2 * Inv_W + model.ppdibl2 * Inv_LW;
    pParam.pdiblb =
        model.pdiblb + model.lpdiblb * Inv_L + model.wpdiblb * Inv_W + model.ppdiblb * Inv_LW;
    pParam.drout =
        model.drout + model.ldrout * Inv_L + model.wdrout * Inv_W + model.pdrout * Inv_LW;
    pParam.pvag = model.pvag + model.lpvag * Inv_L + model.wpvag * Inv_W + model.ppvag * Inv_LW;
    pParam.delta =
        model.delta + model.ldelta * Inv_L + model.wdelta * Inv_W + model.pdelta * Inv_LW;
    pParam.alpha0 =
        model.alpha0 + model.lalpha0 * Inv_L + model.walpha0 * Inv_W + model.palpha0 * Inv_LW;
    pParam.fbjtii =
        model.fbjtii + model.lfbjtii * Inv_L + model.wfbjtii * Inv_W + model.pfbjtii * Inv_LW;
    pParam.beta0 =
        model.beta0 + model.lbeta0 * Inv_L + model.wbeta0 * Inv_W + model.pbeta0 * Inv_LW;
    pParam.beta1 =
        model.beta1 + model.lbeta1 * Inv_L + model.wbeta1 * Inv_W + model.pbeta1 * Inv_LW;
    pParam.beta2 =
        model.beta2 + model.lbeta2 * Inv_L + model.wbeta2 * Inv_W + model.pbeta2 * Inv_LW;
    pParam.vdsatii0 = model.vdsatii0
        + model.lvdsatii0 * Inv_L
        + model.wvdsatii0 * Inv_W
        + model.pvdsatii0 * Inv_LW;
    pParam.lii = model.lii + model.llii * Inv_L + model.wlii * Inv_W + model.plii * Inv_LW;
    pParam.esatii =
        model.esatii + model.lesatii * Inv_L + model.wesatii * Inv_W + model.pesatii * Inv_LW;
    pParam.sii0 = model.sii0 + model.lsii0 * Inv_L + model.wsii0 * Inv_W + model.psii0 * Inv_LW;
    pParam.sii1 = model.sii1 + model.lsii1 * Inv_L + model.wsii1 * Inv_W + model.psii1 * Inv_LW;
    pParam.sii2 = model.sii2 + model.lsii2 * Inv_L + model.wsii2 * Inv_W + model.psii2 * Inv_LW;
    pParam.siid = model.siid + model.lsiid * Inv_L + model.wsiid * Inv_W + model.psiid * Inv_LW;
    pParam.agidl =
        model.agidl + model.lagidl * Inv_L + model.wagidl * Inv_W + model.pagidl * Inv_LW;
    pParam.bgidl =
        model.bgidl + model.lbgidl * Inv_L + model.wbgidl * Inv_W + model.pbgidl * Inv_LW;
    pParam.ngidl =
        model.ngidl + model.lngidl * Inv_L + model.wngidl * Inv_W + model.pngidl * Inv_LW;
    pParam.ntun = model.ntun + model.lntun * Inv_L + model.wntun * Inv_W + model.pntun * Inv_LW;
    pParam.ndiode =
        model.ndiode + model.lndiode * Inv_L + model.wndiode * Inv_W + model.pndiode * Inv_LW;
    pParam.nrecf0 =
        model.nrecf0 + model.lnrecf0 * Inv_L + model.wnrecf0 * Inv_W + model.pnrecf0 * Inv_LW;
    pParam.nrecr0 =
        model.nrecr0 + model.lnrecr0 * Inv_L + model.wnrecr0 * Inv_W + model.pnrecr0 * Inv_LW;
    pParam.isbjt =
        model.isbjt + model.lisbjt * Inv_L + model.wisbjt * Inv_W + model.pisbjt * Inv_LW;
    pParam.isdif =
        model.isdif + model.lisdif * Inv_L + model.wisdif * Inv_W + model.pisdif * Inv_LW;
    pParam.isrec =
        model.isrec + model.lisrec * Inv_L + model.wisrec * Inv_W + model.pisrec * Inv_LW;
    pParam.istun =
        model.istun + model.listun * Inv_L + model.wistun * Inv_W + model.pistun * Inv_LW;
    pParam.vrec0 =
        model.vrec0 + model.lvrec0 * Inv_L + model.wvrec0 * Inv_W + model.pvrec0 * Inv_LW;
    pParam.vtun0 =
        model.vtun0 + model.lvtun0 * Inv_L + model.wvtun0 * Inv_W + model.pvtun0 * Inv_LW;
    pParam.nbjt = model.nbjt + model.lnbjt * Inv_L + model.wnbjt * Inv_W + model.pnbjt * Inv_LW;
    pParam.lbjt0 =
        model.lbjt0 + model.llbjt0 * Inv_L + model.wlbjt0 * Inv_W + model.plbjt0 * Inv_LW;
    pParam.vabjt =
        model.vabjt + model.lvabjt * Inv_L + model.wvabjt * Inv_W + model.pvabjt * Inv_LW;
    pParam.aely = model.aely + model.laely * Inv_L + model.waely * Inv_W + model.paely * Inv_LW;
    pParam.ahli = model.ahli + model.lahli * Inv_L + model.wahli * Inv_W + model.pahli * Inv_LW;

    // v3.1
    pParam.xj = model.xj + model.lxj * Inv_L + model.wxj * Inv_W + model.pxj * Inv_LW;
    pParam.alphaGB1 = model.alphaGB1
        + model.lalphaGB1 * Inv_L
        + model.walphaGB1 * Inv_W
        + model.palphaGB1 * Inv_LW;
    pParam.alphaGB2 = model.alphaGB2
        + model.lalphaGB2 * Inv_L
        + model.walphaGB2 * Inv_W
        + model.palphaGB2 * Inv_LW;
    pParam.betaGB1 =
        model.betaGB1 + model.lbetaGB1 * Inv_L + model.wbetaGB1 * Inv_W + model.pbetaGB1 * Inv_LW;
    pParam.betaGB2 =
        model.betaGB2 + model.lbetaGB2 * Inv_L + model.wbetaGB2 * Inv_W + model.pbetaGB2 * Inv_LW;
    pParam.ndif = model.ndif + model.lndif * Inv_L + model.wndif * Inv_W + model.pndif * Inv_LW;
    pParam.ntrecf =
        model.ntrecf + model.lntrecf * Inv_L + model.wntrecf * Inv_W + model.pntrecf * Inv_LW;
    pParam.ntrecr =
        model.ntrecr + model.lntrecr * Inv_L + model.wntrecr * Inv_W + model.pntrecr * Inv_LW;
    pParam.xbjt = model.xbjt + model.lxbjt * Inv_L + model.wxbjt * Inv_W + model.pxbjt * Inv_LW;
    pParam.xdif = model.xdif + model.lxdif * Inv_L + model.wxdif * Inv_W + model.pxdif * Inv_LW;
    pParam.xrec = model.xrec + model.lxrec * Inv_L + model.wxrec * Inv_W + model.pxrec * Inv_LW;
    pParam.xtun = model.xtun + model.lxtun * Inv_L + model.wxtun * Inv_W + model.pxtun * Inv_LW;
    pParam.cgdl = model.cgdl + model.lcgdl * Inv_L + model.wcgdl * Inv_W + model.pcgdl * Inv_LW;
    pParam.cgsl = model.cgsl + model.lcgsl * Inv_L + model.wcgsl * Inv_W + model.pcgsl * Inv_LW;
    pParam.ckappa =
        model.ckappa + model.lckappa * Inv_L + model.wckappa * Inv_W + model.pckappa * Inv_LW;
    pParam.ute = model.ute + model.lute * Inv_L + model.wute * Inv_W + model.pute * Inv_LW;
    pParam.kt1 = model.kt1 + model.lkt1 * Inv_L + model.wkt1 * Inv_W + model.pkt1 * Inv_LW;
    pParam.kt2 = model.kt2 + model.lkt2 * Inv_L + model.wkt2 * Inv_W + model.pkt2 * Inv_LW;
    pParam.kt1l = model.kt1l + model.lkt1l * Inv_L + model.wkt1l * Inv_W + model.pkt1l * Inv_LW;
    pParam.ua1 = model.ua1 + model.lua1 * Inv_L + model.wua1 * Inv_W + model.pua1 * Inv_LW;
    pParam.ub1 = model.ub1 + model.lub1 * Inv_L + model.wub1 * Inv_W + model.pub1 * Inv_LW;
    pParam.uc1 = model.uc1 + model.luc1 * Inv_L + model.wuc1 * Inv_W + model.puc1 * Inv_LW;
    pParam.at = model.at + model.lat * Inv_L + model.wat * Inv_W + model.pat * Inv_LW;
    pParam.prt = model.prt + model.lprt * Inv_L + model.wprt * Inv_W + model.pprt * Inv_LW;

    // v3.0
    pParam.nigc = model.nigc + model.lnigc * Inv_L + model.wnigc * Inv_W + model.pnigc * Inv_LW;
    pParam.aigc = model.aigc + model.laigc * Inv_L + model.waigc * Inv_W + model.paigc * Inv_LW;
    pParam.bigc = model.bigc + model.lbigc * Inv_L + model.wbigc * Inv_W + model.pbigc * Inv_LW;
    pParam.cigc = model.cigc + model.lcigc * Inv_L + model.wcigc * Inv_W + model.pcigc * Inv_LW;
    pParam.aigsd =
        model.aigsd + model.laigsd * Inv_L + model.waigsd * Inv_W + model.paigsd * Inv_LW;
    pParam.bigsd =
        model.bigsd + model.lbigsd * Inv_L + model.wbigsd * Inv_W + model.pbigsd * Inv_LW;
    pParam.cigsd =
        model.cigsd + model.lcigsd * Inv_L + model.wcigsd * Inv_W + model.pcigsd * Inv_LW;
    pParam.pigcd =
        model.pigcd + model.lpigcd * Inv_L + model.wpigcd * Inv_W + model.ppigcd * Inv_LW;
    pParam.poxedge =
        model.poxedge + model.lpoxedge * Inv_L + model.wpoxedge * Inv_W + model.ppoxedge * Inv_LW;
    // v3.0

    // v3.1 wanh added for RF
    pParam.xrcrg1 =
        model.xrcrg1 + model.lxrcrg1 * Inv_L + model.wxrcrg1 * Inv_W + model.pxrcrg1 * Inv_LW;
    pParam.xrcrg2 =
        model.xrcrg2 + model.lxrcrg2 * Inv_L + model.wxrcrg2 * Inv_W + model.pxrcrg2 * Inv_LW;
    // v3.1 wanh added for RF end

    // CV model
    pParam.vsdfb =
        model.vsdfb + model.lvsdfb * Inv_L + model.wvsdfb * Inv_W + model.pvsdfb * Inv_LW;
    pParam.vsdth =
        model.vsdth + model.lvsdth * Inv_L + model.wvsdth * Inv_W + model.pvsdth * Inv_LW;
    pParam.delvt =
        model.delvt + model.ldelvt * Inv_L + model.wdelvt * Inv_W + model.pdelvt * Inv_LW;
    pParam.acde = model.acde + model.lacde * Inv_L + model.wacde * Inv_W + model.pacde * Inv_LW;
    pParam.acde = pParam.acde * pow((pParam.npeak / 2.0e16), -0.25);
    // v3.2 bug fix

    pParam.moin = model.moin + model.lmoin * Inv_L + model.wmoin * Inv_W + model.pmoin * Inv_LW;
    pParam.noff = model.noff + model.lnoff * Inv_L + model.wnoff * Inv_W + model.pnoff * Inv_LW;
    // v3.2
    // Added for binning - END

    T0 = (TempRatio - 1.0);

    pParam.uatemp = pParam.ua;
    // save ua, ub, and uc for b3soild.c
    pParam.ubtemp = pParam.ub;
    pParam.uctemp = pParam.uc;
    pParam.rds0denom = pow(pParam.weff * 1E6, pParam.wr);

    // v2.2 release
    pParam.rth = here.rth0 / (pParam.weff + model.wth0) * here.nseg;
    pParam.cth = here.cth0 * (pParam.weff + model.wth0) / here.nseg;

    // v2.2.2 adding layout-dependent Frbody multiplier
    pParam.rbody = here.frbody * model.rbody * model.rhalo
        / (2.0 * model.rbody + model.rhalo * pParam.leff)
        * pParam.weff
        / here.nseg;

    pParam.oxideRatio = pow(model.toxref / model.toxqm, model.ntox) / model.toxqm / model.toxqm;
    // v2.2 release

    pParam.ua = pParam.ua + pParam.ua1 * T0;
    pParam.ub = pParam.ub + pParam.ub1 * T0;
    pParam.uc = pParam.uc + pParam.uc1 * T0;
    if pParam.u0 > 1.0 {
        pParam.u0 = pParam.u0 / 1.0e4;
    }

    pParam.u0temp = pParam.u0 * pow(TempRatio, pParam.ute);
    pParam.vsattemp = pParam.vsat - pParam.at * T0;
    pParam.rds0 = (pParam.rdsw + pParam.prt * T0) / pow(pParam.weff * 1E6, pParam.wr);

    if super::check::check(model, here, &mut pParam, msgs) {
        return Err("Fatal error(s) detected during B3SOIV3 parameter checking".to_string());
    }

    pParam.cgdo = (model.cgdo + pParam.cf) * pParam.wdiodCV;
    pParam.cgso = (model.cgso + pParam.cf) * pParam.wdiosCV;

    pParam.cgeo = model.cgeo * pParam.leffCV;

    if !(truth(model.npeakGiven)) && truth(model.gamma1Given) {
        T0 = pParam.gamma1 * model.cox;
        pParam.npeak = 3.021E22 * T0 * T0;
    }

    T4 = Eg300 / model.vtm * (TempRatio - 1.0);
    T7 = pParam.xbjt * T4 / pParam.ndiode;
    T0 = DEXP1(T7);
    T7 = pParam.xdif * T4 / pParam.ndiode;
    T1 = DEXP1(T7);
    T7 = pParam.xrec * T4 / pParam.nrecf0;
    T2 = DEXP1(T7);

    // v2.2.2 bug fix
    pParam.ahli0 = pParam.ahli * T0;
    pParam.jbjt = pParam.isbjt * T0;
    pParam.jdif = pParam.isdif * T1;
    pParam.jrec = pParam.isrec * T2;

    T7 = pParam.xtun * (TempRatio - 1.0);
    T0 = DEXP1(T7);
    pParam.jtun = pParam.istun * T0;

    if pParam.nsub > 0.0 {
        pParam.vfbb = -model.r#type * model.vtm * log(pParam.npeak / pParam.nsub);
    } else {
        pParam.vfbb = -model.r#type * model.vtm * log(-pParam.npeak * pParam.nsub / ni / ni);
    }

    if !(truth(model.vsdfbGiven)) {
        if pParam.nsub > 0.0 {
            pParam.vsdfb = -model.r#type * (model.vtm * log(1e20 * pParam.nsub / ni / ni) - 0.3);
        } else if pParam.nsub < 0.0 {
            pParam.vsdfb = -model.r#type * (model.vtm * log(-1e20 / pParam.nsub) + 0.3);
        }
    }
    // Phi  & Gamma
    SDphi = 2.0 * model.vtm * log(fabs(pParam.nsub) / ni);
    SDgamma = 5.753e-12 * sqrt(fabs(pParam.nsub)) / model.cbox;

    if !(truth(model.vsdthGiven)) {
        if pParam.nsub > 0.0 && model.r#type > 0.0 || pParam.nsub < 0.0 && model.r#type < 0.0 {
            pParam.vsdth = pParam.vsdfb + SDphi + SDgamma * sqrt(SDphi);
        } else {
            pParam.vsdth = pParam.vsdfb - SDphi - SDgamma * sqrt(SDphi);
        }
    }

    if !(truth(model.csdminGiven)) {
        // Cdmin
        tmp = sqrt(2.0 * EPSSI * SDphi / (Charge_q * fabs(pParam.nsub) * 1.0e6));
        tmp1 = EPSSI / tmp;
        model.csdmin = tmp1 * model.cbox / (tmp1 + model.cbox);
    }

    pParam.phi = 2.0 * model.vtm * log(pParam.npeak / ni);

    pParam.sqrtPhi = sqrt(pParam.phi);
    pParam.phis3 = pParam.sqrtPhi * pParam.phi;

    pParam.Xdep0 = sqrt(2.0 * EPSSI / (Charge_q * pParam.npeak * 1.0e6)) * pParam.sqrtPhi;
    pParam.sqrtXdep0 = sqrt(pParam.Xdep0);
    pParam.litl = sqrt(3.0 * pParam.xj * model.tox);
    pParam.vbi = model.vtm * log(1.0e20 * pParam.npeak / (ni * ni));
    pParam.cdep0 = sqrt(Charge_q * EPSSI * pParam.npeak * 1.0e6 / 2.0 / pParam.phi);

    // v3.0
    if pParam.ngate > 0.0 {
        pParam.vfbsd = Vtm0 * log(pParam.ngate / 1.0e20);
    } else {
        pParam.vfbsd = 0.0;
    }

    pParam.ToxRatio = exp(model.ntox * log(model.toxref / model.toxqm)) / model.toxqm / model.toxqm;
    pParam.ToxRatioEdge = exp(model.ntox * log(model.toxref / (model.toxqm * pParam.poxedge)))
        / model.toxqm
        / model.toxqm
        / pParam.poxedge
        / pParam.poxedge;
    pParam.Aechvb = if model.r#type == NMOS {
        4.97232e-7
    } else {
        3.42537e-7
    };
    pParam.Bechvb = if model.r#type == NMOS {
        7.45669e11
    } else {
        1.16645e12
    };
    pParam.AechvbEdge =
        pParam.Aechvb * pParam.weff / here.nseg * pParam.dlcig * pParam.ToxRatioEdge;
    // v3.1 bug fix
    pParam.BechvbEdge = -pParam.Bechvb * model.toxqm * pParam.poxedge;
    pParam.Aechvb *= pParam.weff / here.nseg * pParam.leff * pParam.ToxRatio;
    // v3.1 bug fix
    pParam.Bechvb *= -model.toxqm;
    // v3.0

    if truth(model.k1Given) || truth(model.k2Given) {
        if !(truth(model.k1Given)) {
            // C2RS printf: fprintf ( stdout , "Warning: k1 should be specified with k2.\n" )
            pParam.k1 = 0.53;
        }
        if !(truth(model.k2Given)) {
            // C2RS printf: fprintf ( stdout , "Warning: k2 should be specified with k1.\n" )
            pParam.k2 = -0.0186;
        }
        if truth(model.xtGiven) {
            // C2RS printf: fprintf ( stdout , "Warning: xt is ignored because k1 or k2 is given.\n" )
        }
        if truth(model.vbxGiven) {
            // C2RS printf: fprintf ( stdout , "Warning: vbx is ignored because k1 or k2 is given.\n" )
        }
        if truth(model.vbmGiven) {
            // C2RS printf: fprintf ( stdout , "Warning: vbm is ignored because k1 or k2 is given.\n" )
        }
        if truth(model.gamma1Given) {
            // C2RS printf: fprintf ( stdout , "Warning: gamma1 is ignored because k1 or k2 is given.\n" )
        }
        if truth(model.gamma2Given) {
            // C2RS printf: fprintf ( stdout , "Warning: gamma2 is ignored because k1 or k2 is given.\n" )
        }
    } else {
        if !(truth(model.vbxGiven)) {
            pParam.vbx = pParam.phi - 7.7348e-4 * pParam.npeak * pParam.xt * pParam.xt;
        }
        if pParam.vbx > 0.0 {
            pParam.vbx = -pParam.vbx;
        }
        if pParam.vbm > 0.0 {
            pParam.vbm = -pParam.vbm;
        }
        if !(truth(model.gamma1Given)) {
            pParam.gamma1 = 5.753e-12 * sqrt(pParam.npeak) / model.cox;
        }
        if !(truth(model.gamma2Given)) {
            pParam.gamma2 = 5.753e-12 * sqrt(pParam.nsub) / model.cox;
        }

        T0 = pParam.gamma1 - pParam.gamma2;
        T1 = sqrt(pParam.phi - pParam.vbx) - pParam.sqrtPhi;
        T2 = sqrt(pParam.phi * (pParam.phi - pParam.vbm)) - pParam.phi;
        pParam.k2 = T0 * T1 / (2.0 * T2 + pParam.vbm);
        pParam.k1 = pParam.gamma2 - 2.0 * pParam.k2 * sqrt(pParam.phi - pParam.vbm);
    }
    if pParam.k2 < 0.0 {
        T0 = 0.5 * pParam.k1 / pParam.k2;
        pParam.vbsc = 0.9 * (pParam.phi - T0 * T0);
        if pParam.vbsc > -3.0 {
            pParam.vbsc = -3.0;
        } else if pParam.vbsc < -30.0 {
            pParam.vbsc = -30.0;
        }
    } else {
        pParam.vbsc = -30.0;
    }
    if pParam.vbsc > pParam.vbm {
        pParam.vbsc = pParam.vbm;
    }

    T0 = pParam.weff + pParam.k1w2;
    if T0 < 1e-8 {
        T0 = 1e-8;
    }
    pParam.k1eff = pParam.k1 * (1.0 + pParam.k1w1 / T0);

    if truth(model.vth0Given) {
        pParam.vfb = model.r#type * pParam.vth0 - pParam.phi - pParam.k1eff * pParam.sqrtPhi;
    } else {
        pParam.vfb = -1.0;
        pParam.vth0 = model.r#type * (pParam.vfb + pParam.phi + pParam.k1eff * pParam.sqrtPhi);
    }

    // v3.2
    pParam.k1eff *= model.tox / model.toxm;
    pParam.k2 *= model.tox / model.toxm;

    T1 = sqrt(EPSSI / EPSOX * model.tox * pParam.Xdep0);
    T0 = exp(-0.5 * pParam.dsub * pParam.leff / T1);
    pParam.theta0vb0 = (T0 + 2.0 * T0 * T0);

    T0 = exp(-0.5 * pParam.drout * pParam.leff / T1);
    T2 = (T0 + 2.0 * T0 * T0);
    pParam.thetaRout = pParam.pdibl1 * T2 + pParam.pdibl2;

    here.csbox = model.cbox * here.sourceArea;
    here.csmin = model.csdmin * here.sourceArea;
    here.cdbox = model.cbox * here.drainArea;
    here.cdmin = model.csdmin * here.drainArea;

    if pParam.nsub > 0.0 && model.r#type > 0.0 || pParam.nsub < 0.0 && model.r#type < 0.0 {
        T0 = pParam.vsdth - pParam.vsdfb;
        pParam.sdt1 = pParam.vsdfb + model.asd * T0;
        T1 = here.csbox - here.csmin;
        T2 = T1 / T0 / T0;
        pParam.st2 = T2 / model.asd;
        pParam.st3 = T2 / (1.0 - model.asd);
        here.st4 = T0 * T1 * (1.0 + model.asd) / 3.0 - here.csmin * pParam.vsdfb;

        T1 = here.cdbox - here.cdmin;
        T2 = T1 / T0 / T0;
        pParam.dt2 = T2 / model.asd;
        pParam.dt3 = T2 / (1.0 - model.asd);
        here.dt4 = T0 * T1 * (1.0 + model.asd) / 3.0 - here.cdmin * pParam.vsdfb;
    } else {
        T0 = pParam.vsdfb - pParam.vsdth;
        pParam.sdt1 = pParam.vsdth + model.asd * T0;
        T1 = here.csmin - here.csbox;
        T2 = T1 / T0 / T0;
        pParam.st2 = T2 / model.asd;
        pParam.st3 = T2 / (1.0 - model.asd);
        here.st4 = T0 * T1 * (1.0 + model.asd) / 3.0 - here.csbox * pParam.vsdth;
        T1 = here.cdmin - here.cdbox;
        T2 = T1 / T0 / T0;
        pParam.dt2 = T2 / model.asd;
        pParam.dt3 = T2 / (1.0 - model.asd);
        here.dt4 = T0 * T1 * (1.0 + model.asd) / 3.0 - here.cdbox * pParam.vsdth;
    }

    // v2.2.2 bug fix
    T0 = model.csdesw * log(1.0 + model.tsi / model.tbox);
    T1 = here.sourcePerimeter - here.w;
    if T1 > 0.0 {
        here.csesw = T0 * T1;
    } else {
        here.csesw = 0.0;
    }
    T1 = here.drainPerimeter - here.w;
    if T1 > 0.0 {
        here.cdesw = T0 * T1;
    } else {
        here.cdesw = 0.0;
    }

    here.phi = pParam.phi;
    // process source/drain series resistance
    here.drainConductance = model.sheetResistance * here.drainSquares;
    if here.drainConductance > 0.0 {
        here.drainConductance = 1.0 / here.drainConductance;
    } else {
        here.drainConductance = 0.0;
    }
    here.sourceConductance = model.sheetResistance * here.sourceSquares;
    if here.sourceConductance > 0.0 {
        here.sourceConductance = 1.0 / here.sourceConductance;
    } else {
        here.sourceConductance = 0.0;
    }
    here.cgso = pParam.cgso;
    here.cgdo = pParam.cgdo;

    // v2.0 release
    if model.ln < 1e-15 {
        model.ln = 1e-15;
    }
    T0 = -0.5 * pParam.leff * pParam.leff / model.ln / model.ln;
    T1 = DEXP1(T0);
    pParam.arfabjt = T1;

    T0 = pParam.lbjt0 * (1.0 / pParam.leff + 1.0 / model.ln);
    pParam.lratio = pow(T0, pParam.nbjt);
    pParam.lratiodif = 1.0 + model.ldif0 * pow(T0, pParam.ndif);

    pParam.vearly = pParam.vabjt + pParam.aely * pParam.leff;
    if pParam.vearly < 1.0 {
        pParam.vearly = 1.0;
    }

    // vfbzb calculation for capMod 3
    tmp = sqrt(pParam.Xdep0);
    tmp1 = pParam.vbi - pParam.phi;
    tmp2 = model.factor1 * tmp;

    T0 = -0.5 * pParam.dvt1w * pParam.weff * pParam.leff / tmp2;
    if T0 > -EXPL_THRESHOLD {
        T1 = exp(T0);
        T2 = T1 * (1.0 + 2.0 * T1);
    } else {
        T1 = MIN_EXPL;
        T2 = T1 * (1.0 + 2.0 * T1);
    }
    T0 = pParam.dvt0w * T2;
    T2 = T0 * tmp1;

    T0 = -0.5 * pParam.dvt1 * pParam.leff / tmp2;
    if T0 > -EXPL_THRESHOLD {
        T1 = exp(T0);
        T3 = T1 * (1.0 + 2.0 * T1);
    } else {
        T1 = MIN_EXPL;
        T3 = T1 * (1.0 + 2.0 * T1);
    }
    T3 = pParam.dvt0 * T3 * tmp1;

    // v2.2.3
    T4 = (model.tox - model.dtoxcv) * pParam.phi / (pParam.weff + pParam.w0);

    T0 = sqrt(1.0 + pParam.nlx / pParam.leff);
    T5 = pParam.k1eff * (T0 - 1.0) * pParam.sqrtPhi
        + (pParam.kt1 + pParam.kt1l / pParam.leff) * (TempRatio - 1.0);

    tmp3 = model.r#type * pParam.vth0 - T2 - T3 + pParam.k3 * T4 + T5;
    pParam.vfbzb = tmp3 - pParam.phi - pParam.k1eff * pParam.sqrtPhi;
    // End of vfbzb

    // v3.2
    pParam.qsi = Charge_q * model.npeak * (1.0 + pParam.nlx / pParam.leff) * 1e6 * model.tsi;

    // v3.1 wanh added for RF
    here.grgeltd = model.rshg * (model.xgw + pParam.weff / here.nseg / 3.0 / model.ngcon)
        / (model.ngcon * (here.l - model.xgl));
    if here.grgeltd > 0.0 {
        here.grgeltd = 1.0 / here.grgeltd;
    } else {
        here.grgeltd = 1.0e3;
        // mho
        if here.rgateMod != 0.0 {
            // C2RS printf: printf ( "Warning: The gate conductance reset to 1.0e3 mho.\n" )
        }
    }
    // v3.1 wanh added for RF end

    pParam.ldeb = sqrt(EPSSI * Vtm0 / (Charge_q * pParam.npeak * 1.0e6)) / 3.0;
    Ok(pParam)
}
