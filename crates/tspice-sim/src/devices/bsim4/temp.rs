//! BSIM4.6.1 temperature and size-dependent parameters (`b4temp.c`).
//!
//! Translated from the Berkeley BSIM4.6.1 reference source
//! (third_party/bsim/bsim4.6.1/b4temp.c, Copyright 2006 Regents of the
//! University of California; see third_party/bsim/README.md).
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
use super::geo;
use crate::devices::bsim_common::*;

const Kb: f64 = 1.3806226e-23;
const KboQ: f64 = 8.617087e-5;
const EPS0: f64 = 8.85418e-12;
const EPSSI: f64 = 1.03594e-10;
const PI: f64 = 3.141592654;
const MAX_EXP: f64 = 5.834617425e14;
const MIN_EXP: f64 = 1.713908431e-15;
const EXP_THRESHOLD: f64 = 34.0;
const Charge_q: f64 = 1.60219e-19;
const DELTA: f64 = 1.0E-9;

fn DEXP(A: f64) -> f64 {
    if A > EXP_THRESHOLD {
        MAX_EXP * (1.0 + (A) - EXP_THRESHOLD)
    } else if A < -EXP_THRESHOLD {
        MIN_EXP
    } else {
        exp(A)
    }
}

/// `BSIM4DioIjthVjmEval`: Vjm.
fn DioIjthVjmEval(Nvtm: f64, Ijth: f64, Isb: f64, XExpBV: f64) -> f64 {
    let Tc = XExpBV;
    let Tb = 1.0 + Ijth / Isb - Tc;
    let EVjmovNv = 0.5 * (Tb + sqrt(Tb * Tb + 4.0 * Tc));
    Nvtm * log(EVjmovNv)
}

/// Temperature update of the model and the size-dependent parameters of
/// one instance (`Temp` in K).
pub fn temp(
    model: &mut Model,
    here: &mut Inst,
    Temp: f64,
    msgs: &mut Vec<String>,
) -> Result<SizeDep, String> {
    let mut pParam = SizeDep::default();
    let mut Nvtm: f64 = 0.0;
    let mut Ijth: f64 = 0.0;
    let mut Isb: f64 = 0.0;
    let mut XExpBV: f64 = 0.0;
    let mut Tb: f64 = 0.0;
    let mut Tc: f64 = 0.0;
    let mut EVjmovNv: f64 = 0.0;
    let mut tmp: f64 = 0.0;
    let mut tmp1: f64 = 0.0;
    let mut tmp2: f64 = 0.0;
    let mut tmp3: f64 = 0.0;
    let mut Eg: f64 = 0.0;
    let mut Eg0: f64 = 0.0;
    let mut ni: f64 = 0.0;
    let mut epssub: f64 = 0.0;
    let mut T0: f64 = 0.0;
    let mut T1: f64 = 0.0;
    let mut T2: f64 = 0.0;
    let mut T3: f64 = 0.0;
    let mut T4: f64 = 0.0;
    let mut T5: f64 = 0.0;
    let mut T6: f64 = 0.0;
    let mut T7: f64 = 0.0;
    let mut T8: f64 = 0.0;
    let mut T9: f64 = 0.0;
    let mut Lnew: f64 = 0.0;
    let mut Wnew: f64 = 0.0;
    let mut delTemp: f64 = 0.0;
    let mut TRatio: f64 = 0.0;
    let mut Inv_L: f64 = 0.0;
    let mut Inv_W: f64 = 0.0;
    let mut Inv_LW: f64 = 0.0;
    let mut Dw: f64 = 0.0;
    let mut Dl: f64 = 0.0;
    let mut Vtm0: f64 = 0.0;
    let mut Tnom: f64 = 0.0;
    let mut dumPs: f64 = 0.0;
    let mut dumPd: f64 = 0.0;
    let mut dumAs: f64 = 0.0;
    let mut dumAd: f64 = 0.0;
    let mut PowWeffWr: f64 = 0.0;
    let mut DMCGeff: f64 = 0.0;
    let mut DMCIeff: f64 = 0.0;
    let mut DMDGeff: f64 = 0.0;
    let mut Nvtms: f64 = 0.0;
    let mut Nvtmd: f64 = 0.0;
    let mut SourceSatCurrent: f64 = 0.0;
    let mut DrainSatCurrent: f64 = 0.0;
    let mut T10: f64 = 0.0;
    let mut Inv_saref: f64 = 0.0;
    let mut Inv_sbref: f64 = 0.0;
    let mut Inv_sa: f64 = 0.0;
    let mut Inv_sb: f64 = 0.0;
    let mut rho: f64 = 0.0;
    let mut Ldrn: f64 = 0.0;
    let mut dvth0_lod: f64 = 0.0;
    let mut W_tmp: f64 = 0.0;
    let mut Inv_ODeff: f64 = 0.0;
    let mut OD_offset: f64 = 0.0;
    let mut dk2_lod: f64 = 0.0;
    let mut deta0_lod: f64 = 0.0;
    let mut lnl: f64 = 0.0;
    let mut lnw: f64 = 0.0;
    let mut lnnf: f64 = 0.0;
    let mut rbpbx: f64 = 0.0;
    let mut rbpby: f64 = 0.0;
    let mut rbsbx: f64 = 0.0;
    let mut rbsby: f64 = 0.0;
    let mut rbdbx: f64 = 0.0;
    let mut rbdby: f64 = 0.0;
    let mut bodymode: f64 = 0.0;
    let mut kvsat: f64 = 0.0;
    let mut wlod: f64 = 0.0;
    let mut sceff: f64 = 0.0;
    let mut Wdrn: f64 = 0.0;
    let mut V0: f64 = 0.0;
    let mut lt1: f64 = 0.0;
    let mut ltw: f64 = 0.0;
    let mut Theta0: f64 = 0.0;
    let mut Delt_vth: f64 = 0.0;
    let mut TempRatio: f64 = 0.0;
    let mut Vth_NarrowW: f64 = 0.0;
    let mut Lpe_Vb: f64 = 0.0;
    let mut Vth: f64 = 0.0;
    let mut n: f64 = 0.0;
    let mut Vtm: f64 = 0.0;
    let mut Vgsteff: f64 = 0.0;
    let mut Vgs_eff: f64 = 0.0;
    let mut niter: f64 = 0.0;
    let mut toxpf: f64 = 0.0;
    let mut toxpi: f64 = 0.0;
    let mut Tcen: f64 = 0.0;
    let mut toxe: f64 = 0.0;
    let mut epsrox: f64 = 0.0;
    let mut vddeot: f64 = 0.0;
    let mut Size_Not_Found: i32 = 0;
    let mut i: i32 = 0;

    if (model.SbulkJctPotential < 0.1) {
        model.SbulkJctPotential = 0.1;
        /* msg */
    }
    if (model.SsidewallJctPotential < 0.1) {
        model.SsidewallJctPotential = 0.1;
        /* msg */
    }
    if (model.SGatesidewallJctPotential < 0.1) {
        model.SGatesidewallJctPotential = 0.1;
        /* msg */
    }

    if (model.DbulkJctPotential < 0.1) {
        model.DbulkJctPotential = 0.1;
        /* msg */
    }
    if (model.DsidewallJctPotential < 0.1) {
        model.DsidewallJctPotential = 0.1;
        /* msg */
    }
    if (model.DGatesidewallJctPotential < 0.1) {
        model.DGatesidewallJctPotential = 0.1;
        /* msg */
    }

    if (model.mtrlMod == 0.0) {
        if ((model.toxeGiven)
            && (model.toxpGiven)
            && (model.dtoxGiven)
            && (model.toxe != (model.toxp + model.dtox)))
        {
            /* msg */
        } else if ((model.toxeGiven) && (!truth(model.toxpGiven))) {
            model.toxp = model.toxe - model.dtox;
        } else if ((!truth(model.toxeGiven)) && (model.toxpGiven)) {
            model.toxe = model.toxp + model.dtox;
        }
    }

    if truth(model.mtrlMod) {
        epsrox = 3.9;
        toxe = model.eot;
        epssub = EPS0 * model.epsrsub;
    } else {
        epsrox = model.epsrox;
        toxe = model.toxe;
        epssub = EPSSI;
    }

    model.coxe = epsrox * EPS0 / toxe;
    if (model.mtrlMod == 0.0) {
        model.coxp = model.epsrox * EPS0 / model.toxp;
    }

    if (!truth(model.cgdoGiven)) {
        if (model.dlcGiven && (model.dlc > 0.0)) {
            model.cgdo = model.dlc * model.coxe - model.cgdl;
        } else {
            model.cgdo = 0.6 * model.xj * model.coxe;
        }
    }
    if (!truth(model.cgsoGiven)) {
        if (model.dlcGiven && (model.dlc > 0.0)) {
            model.cgso = model.dlc * model.coxe - model.cgsl;
        } else {
            model.cgso = 0.6 * model.xj * model.coxe;
        }
    }
    if (!truth(model.cgboGiven)) {
        model.cgbo = 2.0 * model.dwc * model.coxe;
    }

    Tnom = model.tnom;
    TRatio = Temp / Tnom;

    model.vcrit = CONSTvt0 * log(CONSTvt0 / (CONSTroot2 * 1.0e-14));
    model.factor1 = sqrt(epssub / (epsrox * EPS0) * toxe);

    model.vtm0 = KboQ * Tnom;
    Vtm0 = model.vtm0;

    if (model.mtrlMod == 0.0) {
        Eg0 = 1.16 - 7.02e-4 * Tnom * Tnom / (Tnom + 1108.0);
        ni = 1.45e10 * (Tnom / 300.15) * sqrt(Tnom / 300.15) * exp(21.5565981 - Eg0 / (2.0 * Vtm0));
    } else {
        Eg0 = model.bg0sub - model.tbgasub * Tnom * Tnom / (Tnom + model.tbgbsub);
        T0 = model.bg0sub - model.tbgasub * 90090.0225 / (300.15 + model.tbgbsub);
        ni = model.ni0sub * (Tnom / 300.15) * sqrt(Tnom / 300.15) * exp((T0 - Eg0) / (2.0 * Vtm0));
    }

    model.Eg0 = Eg0;
    model.vtm = KboQ * Temp;
    if (model.mtrlMod == 0.0) {
        Eg = 1.16 - 7.02e-4 * Temp * Temp / (Temp + 1108.0);
    } else {
        Eg = model.bg0sub - model.tbgasub * Temp * Temp / (Temp + model.tbgbsub);
    }
    if (Temp != Tnom) {
        T0 = Eg0 / Vtm0 - Eg / model.vtm;
        T1 = log(Temp / Tnom);
        T2 = T0 + model.SjctTempExponent * T1;
        T3 = exp(T2 / model.SjctEmissionCoeff);
        model.SjctTempSatCurDensity = model.SjctSatCurDensity * T3;
        model.SjctSidewallTempSatCurDensity = model.SjctSidewallSatCurDensity * T3;
        model.SjctGateSidewallTempSatCurDensity = model.SjctGateSidewallSatCurDensity * T3;

        T2 = T0 + model.DjctTempExponent * T1;
        T3 = exp(T2 / model.DjctEmissionCoeff);
        model.DjctTempSatCurDensity = model.DjctSatCurDensity * T3;
        model.DjctSidewallTempSatCurDensity = model.DjctSidewallSatCurDensity * T3;
        model.DjctGateSidewallTempSatCurDensity = model.DjctGateSidewallSatCurDensity * T3;
    } else {
        model.SjctTempSatCurDensity = model.SjctSatCurDensity;
        model.SjctSidewallTempSatCurDensity = model.SjctSidewallSatCurDensity;
        model.SjctGateSidewallTempSatCurDensity = model.SjctGateSidewallSatCurDensity;
        model.DjctTempSatCurDensity = model.DjctSatCurDensity;
        model.DjctSidewallTempSatCurDensity = model.DjctSidewallSatCurDensity;
        model.DjctGateSidewallTempSatCurDensity = model.DjctGateSidewallSatCurDensity;
    }

    if (model.SjctTempSatCurDensity < 0.0) {
        model.SjctTempSatCurDensity = 0.0;
    }
    if (model.SjctSidewallTempSatCurDensity < 0.0) {
        model.SjctSidewallTempSatCurDensity = 0.0;
    }
    if (model.SjctGateSidewallTempSatCurDensity < 0.0) {
        model.SjctGateSidewallTempSatCurDensity = 0.0;
    }
    if (model.DjctTempSatCurDensity < 0.0) {
        model.DjctTempSatCurDensity = 0.0;
    }
    if (model.DjctSidewallTempSatCurDensity < 0.0) {
        model.DjctSidewallTempSatCurDensity = 0.0;
    }
    if (model.DjctGateSidewallTempSatCurDensity < 0.0) {
        model.DjctGateSidewallTempSatCurDensity = 0.0;
    }

    delTemp = Temp - model.tnom;
    T0 = model.tcj * delTemp;
    if (T0 >= -1.0) {
        model.SunitAreaTempJctCap = model.SunitAreaJctCap * (1.0 + T0);
        model.DunitAreaTempJctCap = model.DunitAreaJctCap * (1.0 + T0);
    } else {
        if (model.SunitAreaJctCap > 0.0) {
            model.SunitAreaTempJctCap = 0.0;
            /* msg */
        }
        if (model.DunitAreaJctCap > 0.0) {
            model.DunitAreaTempJctCap = 0.0;
            /* msg */
        }
    }
    T0 = model.tcjsw * delTemp;
    if (T0 >= -1.0) {
        model.SunitLengthSidewallTempJctCap = model.SunitLengthSidewallJctCap * (1.0 + T0);
        model.DunitLengthSidewallTempJctCap = model.DunitLengthSidewallJctCap * (1.0 + T0);
    } else {
        if (model.SunitLengthSidewallJctCap > 0.0) {
            model.SunitLengthSidewallTempJctCap = 0.0;
            /* msg */
        }
        if (model.DunitLengthSidewallJctCap > 0.0) {
            model.DunitLengthSidewallTempJctCap = 0.0;
            /* msg */
        }
    }
    T0 = model.tcjswg * delTemp;
    if (T0 >= -1.0) {
        model.SunitLengthGateSidewallTempJctCap = model.SunitLengthGateSidewallJctCap * (1.0 + T0);
        model.DunitLengthGateSidewallTempJctCap = model.DunitLengthGateSidewallJctCap * (1.0 + T0);
    } else {
        if (model.SunitLengthGateSidewallJctCap > 0.0) {
            model.SunitLengthGateSidewallTempJctCap = 0.0;
            /* msg */
        }
        if (model.DunitLengthGateSidewallJctCap > 0.0) {
            model.DunitLengthGateSidewallTempJctCap = 0.0;
            /* msg */
        }
    }

    model.PhiBS = model.SbulkJctPotential - model.tpb * delTemp;
    if (model.PhiBS < 0.01) {
        model.PhiBS = 0.01;
        /* msg */
    }
    model.PhiBD = model.DbulkJctPotential - model.tpb * delTemp;
    if (model.PhiBD < 0.01) {
        model.PhiBD = 0.01;
        /* msg */
    }

    model.PhiBSWS = model.SsidewallJctPotential - model.tpbsw * delTemp;
    if (model.PhiBSWS <= 0.01) {
        model.PhiBSWS = 0.01;
        /* msg */
    }
    model.PhiBSWD = model.DsidewallJctPotential - model.tpbsw * delTemp;
    if (model.PhiBSWD <= 0.01) {
        model.PhiBSWD = 0.01;
        /* msg */
    }

    model.PhiBSWGS = model.SGatesidewallJctPotential - model.tpbswg * delTemp;
    if (model.PhiBSWGS <= 0.01) {
        model.PhiBSWGS = 0.01;
        /* msg */
    }
    model.PhiBSWGD = model.DGatesidewallJctPotential - model.tpbswg * delTemp;
    if (model.PhiBSWGD <= 0.01) {
        model.PhiBSWGD = 0.01;
        /* msg */
    }

    if (model.ijthdfwd <= 0.0) {
        model.ijthdfwd = 0.1;
        /* msg */
    }
    if (model.ijthsfwd <= 0.0) {
        model.ijthsfwd = 0.1;
        /* msg */
    }
    if (model.ijthdrev <= 0.0) {
        model.ijthdrev = 0.1;
        /* msg */
    }
    if (model.ijthsrev <= 0.0) {
        model.ijthsrev = 0.1;
        /* msg */
    }

    if ((model.xjbvd <= 0.0) && (model.dioMod == 2.0)) {
        model.xjbvd = 1.0;
        /* msg */
    } else if ((model.xjbvd < 0.0) && (model.dioMod == 0.0)) {
        model.xjbvd = 1.0;
        /* msg */
    }

    if (model.bvd <= 0.0) {
        model.bvd = 10.0;
        /* msg */
    }

    if ((model.xjbvs <= 0.0) && (model.dioMod == 2.0)) {
        model.xjbvs = 1.0;
        /* msg */
    } else if ((model.xjbvs < 0.0) && (model.dioMod == 0.0)) {
        model.xjbvs = 1.0;
        /* msg */
    }

    if (model.bvs <= 0.0) {
        model.bvs = 10.0;
        /* msg */
    }

    Ldrn = here.l;
    Wdrn = here.w / here.nf;

    pParam.Length = here.l;
    pParam.Width = here.w;
    pParam.NFinger = here.nf;
    Lnew = here.l + model.xl;
    Wnew = here.w / here.nf + model.xw;

    T0 = pow(Lnew, model.Lln);
    T1 = pow(Wnew, model.Lwn);
    tmp1 = model.Ll / T0 + model.Lw / T1 + model.Lwl / (T0 * T1);
    pParam.dl = model.Lint + tmp1;
    tmp2 = model.Llc / T0 + model.Lwc / T1 + model.Lwlc / (T0 * T1);
    pParam.dlc = model.dlc + tmp2;

    T2 = pow(Lnew, model.Wln);
    T3 = pow(Wnew, model.Wwn);
    tmp1 = model.Wl / T2 + model.Ww / T3 + model.Wwl / (T2 * T3);
    pParam.dw = model.Wint + tmp1;
    tmp2 = model.Wlc / T2 + model.Wwc / T3 + model.Wwlc / (T2 * T3);
    pParam.dwc = model.dwc + tmp2;
    pParam.dwj = model.dwj + tmp2;

    pParam.leff = Lnew - 2.0 * pParam.dl;
    if (pParam.leff <= 0.0) {
        return Err("BSIM4: Effective channel length <= 0.0".into());
    }

    pParam.weff = Wnew - 2.0 * pParam.dw;
    if (pParam.weff <= 0.0) {
        return Err("BSIM4: Effective channel width <= 0.0".into());
    }

    pParam.leffCV = Lnew - 2.0 * pParam.dlc;
    if (pParam.leffCV <= 0.0) {
        return Err("BSIM4: Effective channel length for C-V <= 0.0".into());
    }

    pParam.weffCV = Wnew - 2.0 * pParam.dwc;
    if (pParam.weffCV <= 0.0) {
        return Err("BSIM4: Effective channel width for C-V <= 0.0".into());
    }

    pParam.weffCJ = Wnew - 2.0 * pParam.dwj;
    if (pParam.weffCJ <= 0.0) {
        return Err("BSIM4: Effective channel width for S/D junctions <= 0.0".into());
    }

    if (model.binUnit == 1.0) {
        Inv_L = 1.0e-6 / pParam.leff;
        Inv_W = 1.0e-6 / pParam.weff;
        Inv_LW = 1.0e-12 / (pParam.leff * pParam.weff);
    } else {
        Inv_L = 1.0 / pParam.leff;
        Inv_W = 1.0 / pParam.weff;
        Inv_LW = 1.0 / (pParam.leff * pParam.weff);
    }
    pParam.cdsc = model.cdsc + model.lcdsc * Inv_L + model.wcdsc * Inv_W + model.pcdsc * Inv_LW;
    pParam.cdscb =
        model.cdscb + model.lcdscb * Inv_L + model.wcdscb * Inv_W + model.pcdscb * Inv_LW;

    pParam.cdscd =
        model.cdscd + model.lcdscd * Inv_L + model.wcdscd * Inv_W + model.pcdscd * Inv_LW;

    pParam.cit = model.cit + model.lcit * Inv_L + model.wcit * Inv_W + model.pcit * Inv_LW;
    pParam.nfactor =
        model.nfactor + model.lnfactor * Inv_L + model.wnfactor * Inv_W + model.pnfactor * Inv_LW;
    pParam.xj = model.xj + model.lxj * Inv_L + model.wxj * Inv_W + model.pxj * Inv_LW;
    pParam.vsat = model.vsat + model.lvsat * Inv_L + model.wvsat * Inv_W + model.pvsat * Inv_LW;
    pParam.at = model.at + model.lat * Inv_L + model.wat * Inv_W + model.pat * Inv_LW;
    pParam.a0 = model.a0 + model.la0 * Inv_L + model.wa0 * Inv_W + model.pa0 * Inv_LW;

    pParam.ags = model.ags + model.lags * Inv_L + model.wags * Inv_W + model.pags * Inv_LW;

    pParam.a1 = model.a1 + model.la1 * Inv_L + model.wa1 * Inv_W + model.pa1 * Inv_LW;
    pParam.a2 = model.a2 + model.la2 * Inv_L + model.wa2 * Inv_W + model.pa2 * Inv_LW;
    pParam.keta = model.keta + model.lketa * Inv_L + model.wketa * Inv_W + model.pketa * Inv_LW;
    pParam.nsub = model.nsub + model.lnsub * Inv_L + model.wnsub * Inv_W + model.pnsub * Inv_LW;
    pParam.ndep = model.ndep + model.lndep * Inv_L + model.wndep * Inv_W + model.pndep * Inv_LW;
    pParam.nsd = model.nsd + model.lnsd * Inv_L + model.wnsd * Inv_W + model.pnsd * Inv_LW;
    pParam.phin = model.phin + model.lphin * Inv_L + model.wphin * Inv_W + model.pphin * Inv_LW;
    pParam.ngate =
        model.ngate + model.lngate * Inv_L + model.wngate * Inv_W + model.pngate * Inv_LW;
    pParam.gamma1 =
        model.gamma1 + model.lgamma1 * Inv_L + model.wgamma1 * Inv_W + model.pgamma1 * Inv_LW;
    pParam.gamma2 =
        model.gamma2 + model.lgamma2 * Inv_L + model.wgamma2 * Inv_W + model.pgamma2 * Inv_LW;
    pParam.vbx = model.vbx + model.lvbx * Inv_L + model.wvbx * Inv_W + model.pvbx * Inv_LW;
    pParam.vbm = model.vbm + model.lvbm * Inv_L + model.wvbm * Inv_W + model.pvbm * Inv_LW;
    pParam.xt = model.xt + model.lxt * Inv_L + model.wxt * Inv_W + model.pxt * Inv_LW;
    pParam.vfb = model.vfb + model.lvfb * Inv_L + model.wvfb * Inv_W + model.pvfb * Inv_LW;
    pParam.k1 = model.k1 + model.lk1 * Inv_L + model.wk1 * Inv_W + model.pk1 * Inv_LW;
    pParam.kt1 = model.kt1 + model.lkt1 * Inv_L + model.wkt1 * Inv_W + model.pkt1 * Inv_LW;
    pParam.kt1l = model.kt1l + model.lkt1l * Inv_L + model.wkt1l * Inv_W + model.pkt1l * Inv_LW;
    pParam.k2 = model.k2 + model.lk2 * Inv_L + model.wk2 * Inv_W + model.pk2 * Inv_LW;
    pParam.kt2 = model.kt2 + model.lkt2 * Inv_L + model.wkt2 * Inv_W + model.pkt2 * Inv_LW;
    pParam.k3 = model.k3 + model.lk3 * Inv_L + model.wk3 * Inv_W + model.pk3 * Inv_LW;
    pParam.k3b = model.k3b + model.lk3b * Inv_L + model.wk3b * Inv_W + model.pk3b * Inv_LW;
    pParam.w0 = model.w0 + model.lw0 * Inv_L + model.ww0 * Inv_W + model.pw0 * Inv_LW;
    pParam.lpe0 = model.lpe0 + model.llpe0 * Inv_L + model.wlpe0 * Inv_W + model.plpe0 * Inv_LW;
    pParam.lpeb = model.lpeb + model.llpeb * Inv_L + model.wlpeb * Inv_W + model.plpeb * Inv_LW;
    pParam.dvtp0 =
        model.dvtp0 + model.ldvtp0 * Inv_L + model.wdvtp0 * Inv_W + model.pdvtp0 * Inv_LW;
    pParam.dvtp1 =
        model.dvtp1 + model.ldvtp1 * Inv_L + model.wdvtp1 * Inv_W + model.pdvtp1 * Inv_LW;
    pParam.dvt0 = model.dvt0 + model.ldvt0 * Inv_L + model.wdvt0 * Inv_W + model.pdvt0 * Inv_LW;
    pParam.dvt1 = model.dvt1 + model.ldvt1 * Inv_L + model.wdvt1 * Inv_W + model.pdvt1 * Inv_LW;
    pParam.dvt2 = model.dvt2 + model.ldvt2 * Inv_L + model.wdvt2 * Inv_W + model.pdvt2 * Inv_LW;
    pParam.dvt0w =
        model.dvt0w + model.ldvt0w * Inv_L + model.wdvt0w * Inv_W + model.pdvt0w * Inv_LW;
    pParam.dvt1w =
        model.dvt1w + model.ldvt1w * Inv_L + model.wdvt1w * Inv_W + model.pdvt1w * Inv_LW;
    pParam.dvt2w =
        model.dvt2w + model.ldvt2w * Inv_L + model.wdvt2w * Inv_W + model.pdvt2w * Inv_LW;
    pParam.drout =
        model.drout + model.ldrout * Inv_L + model.wdrout * Inv_W + model.pdrout * Inv_LW;
    pParam.dsub = model.dsub + model.ldsub * Inv_L + model.wdsub * Inv_W + model.pdsub * Inv_LW;
    pParam.vth0 = model.vth0 + model.lvth0 * Inv_L + model.wvth0 * Inv_W + model.pvth0 * Inv_LW;
    pParam.ua = model.ua + model.lua * Inv_L + model.wua * Inv_W + model.pua * Inv_LW;
    pParam.ua1 = model.ua1 + model.lua1 * Inv_L + model.wua1 * Inv_W + model.pua1 * Inv_LW;
    pParam.ub = model.ub + model.lub * Inv_L + model.wub * Inv_W + model.r#pub * Inv_LW;
    pParam.ub1 = model.ub1 + model.lub1 * Inv_L + model.wub1 * Inv_W + model.pub1 * Inv_LW;
    pParam.uc = model.uc + model.luc * Inv_L + model.wuc * Inv_W + model.puc * Inv_LW;
    pParam.uc1 = model.uc1 + model.luc1 * Inv_L + model.wuc1 * Inv_W + model.puc1 * Inv_LW;
    pParam.ud = model.ud + model.lud * Inv_L + model.wud * Inv_W + model.pud * Inv_LW;
    pParam.ud1 = model.ud1 + model.lud1 * Inv_L + model.wud1 * Inv_W + model.pud1 * Inv_LW;
    pParam.up = model.up + model.lup * Inv_L + model.wup * Inv_W + model.pup * Inv_LW;
    pParam.lp = model.lp + model.llp * Inv_L + model.wlp * Inv_W + model.plp * Inv_LW;
    pParam.eu = model.eu + model.leu * Inv_L + model.weu * Inv_W + model.peu * Inv_LW;
    pParam.u0 = model.u0 + model.lu0 * Inv_L + model.wu0 * Inv_W + model.pu0 * Inv_LW;
    pParam.ute = model.ute + model.lute * Inv_L + model.wute * Inv_W + model.pute * Inv_LW;
    pParam.voff = model.voff + model.lvoff * Inv_L + model.wvoff * Inv_W + model.pvoff * Inv_LW;
    pParam.tvoff =
        model.tvoff + model.ltvoff * Inv_L + model.wtvoff * Inv_W + model.ptvoff * Inv_LW;
    pParam.minv = model.minv + model.lminv * Inv_L + model.wminv * Inv_W + model.pminv * Inv_LW;
    pParam.minvcv =
        model.minvcv + model.lminvcv * Inv_L + model.wminvcv * Inv_W + model.pminvcv * Inv_LW;
    pParam.fprout =
        model.fprout + model.lfprout * Inv_L + model.wfprout * Inv_W + model.pfprout * Inv_LW;
    pParam.pdits =
        model.pdits + model.lpdits * Inv_L + model.wpdits * Inv_W + model.ppdits * Inv_LW;
    pParam.pditsd =
        model.pditsd + model.lpditsd * Inv_L + model.wpditsd * Inv_W + model.ppditsd * Inv_LW;
    pParam.delta =
        model.delta + model.ldelta * Inv_L + model.wdelta * Inv_W + model.pdelta * Inv_LW;
    pParam.rdsw = model.rdsw + model.lrdsw * Inv_L + model.wrdsw * Inv_W + model.prdsw * Inv_LW;
    pParam.rdw = model.rdw + model.lrdw * Inv_L + model.wrdw * Inv_W + model.prdw * Inv_LW;
    pParam.rsw = model.rsw + model.lrsw * Inv_L + model.wrsw * Inv_W + model.prsw * Inv_LW;
    pParam.prwg = model.prwg + model.lprwg * Inv_L + model.wprwg * Inv_W + model.pprwg * Inv_LW;
    pParam.prwb = model.prwb + model.lprwb * Inv_L + model.wprwb * Inv_W + model.pprwb * Inv_LW;
    pParam.prt = model.prt + model.lprt * Inv_L + model.wprt * Inv_W + model.pprt * Inv_LW;
    pParam.eta0 = model.eta0 + model.leta0 * Inv_L + model.weta0 * Inv_W + model.peta0 * Inv_LW;
    pParam.etab = model.etab + model.letab * Inv_L + model.wetab * Inv_W + model.petab * Inv_LW;
    pParam.pclm = model.pclm + model.lpclm * Inv_L + model.wpclm * Inv_W + model.ppclm * Inv_LW;
    pParam.pdibl1 =
        model.pdibl1 + model.lpdibl1 * Inv_L + model.wpdibl1 * Inv_W + model.ppdibl1 * Inv_LW;
    pParam.pdibl2 =
        model.pdibl2 + model.lpdibl2 * Inv_L + model.wpdibl2 * Inv_W + model.ppdibl2 * Inv_LW;
    pParam.pdiblb =
        model.pdiblb + model.lpdiblb * Inv_L + model.wpdiblb * Inv_W + model.ppdiblb * Inv_LW;
    pParam.pscbe1 =
        model.pscbe1 + model.lpscbe1 * Inv_L + model.wpscbe1 * Inv_W + model.ppscbe1 * Inv_LW;
    pParam.pscbe2 =
        model.pscbe2 + model.lpscbe2 * Inv_L + model.wpscbe2 * Inv_W + model.ppscbe2 * Inv_LW;
    pParam.pvag = model.pvag + model.lpvag * Inv_L + model.wpvag * Inv_W + model.ppvag * Inv_LW;
    pParam.wr = model.wr + model.lwr * Inv_L + model.wwr * Inv_W + model.pwr * Inv_LW;
    pParam.dwg = model.dwg + model.ldwg * Inv_L + model.wdwg * Inv_W + model.pdwg * Inv_LW;
    pParam.dwb = model.dwb + model.ldwb * Inv_L + model.wdwb * Inv_W + model.pdwb * Inv_LW;
    pParam.b0 = model.b0 + model.lb0 * Inv_L + model.wb0 * Inv_W + model.pb0 * Inv_LW;
    pParam.b1 = model.b1 + model.lb1 * Inv_L + model.wb1 * Inv_W + model.pb1 * Inv_LW;
    pParam.alpha0 =
        model.alpha0 + model.lalpha0 * Inv_L + model.walpha0 * Inv_W + model.palpha0 * Inv_LW;
    pParam.alpha1 =
        model.alpha1 + model.lalpha1 * Inv_L + model.walpha1 * Inv_W + model.palpha1 * Inv_LW;
    pParam.beta0 =
        model.beta0 + model.lbeta0 * Inv_L + model.wbeta0 * Inv_W + model.pbeta0 * Inv_LW;
    pParam.agidl =
        model.agidl + model.lagidl * Inv_L + model.wagidl * Inv_W + model.pagidl * Inv_LW;
    pParam.bgidl =
        model.bgidl + model.lbgidl * Inv_L + model.wbgidl * Inv_W + model.pbgidl * Inv_LW;
    pParam.cgidl =
        model.cgidl + model.lcgidl * Inv_L + model.wcgidl * Inv_W + model.pcgidl * Inv_LW;
    pParam.egidl =
        model.egidl + model.legidl * Inv_L + model.wegidl * Inv_W + model.pegidl * Inv_LW;
    pParam.agisl =
        model.agisl + model.lagisl * Inv_L + model.wagisl * Inv_W + model.pagisl * Inv_LW;
    pParam.bgisl =
        model.bgisl + model.lbgisl * Inv_L + model.wbgisl * Inv_W + model.pbgisl * Inv_LW;
    pParam.cgisl =
        model.cgisl + model.lcgisl * Inv_L + model.wcgisl * Inv_W + model.pcgisl * Inv_LW;
    pParam.egisl =
        model.egisl + model.legisl * Inv_L + model.wegisl * Inv_W + model.pegisl * Inv_LW;
    pParam.aigc = model.aigc + model.laigc * Inv_L + model.waigc * Inv_W + model.paigc * Inv_LW;
    pParam.bigc = model.bigc + model.lbigc * Inv_L + model.wbigc * Inv_W + model.pbigc * Inv_LW;
    pParam.cigc = model.cigc + model.lcigc * Inv_L + model.wcigc * Inv_W + model.pcigc * Inv_LW;
    pParam.aigs = model.aigs + model.laigs * Inv_L + model.waigs * Inv_W + model.paigs * Inv_LW;
    pParam.bigs = model.bigs + model.lbigs * Inv_L + model.wbigs * Inv_W + model.pbigs * Inv_LW;
    pParam.cigs = model.cigs + model.lcigs * Inv_L + model.wcigs * Inv_W + model.pcigs * Inv_LW;
    pParam.aigd = model.aigd + model.laigd * Inv_L + model.waigd * Inv_W + model.paigd * Inv_LW;
    pParam.bigd = model.bigd + model.lbigd * Inv_L + model.wbigd * Inv_W + model.pbigd * Inv_LW;
    pParam.cigd = model.cigd + model.lcigd * Inv_L + model.wcigd * Inv_W + model.pcigd * Inv_LW;
    pParam.aigbacc =
        model.aigbacc + model.laigbacc * Inv_L + model.waigbacc * Inv_W + model.paigbacc * Inv_LW;
    pParam.bigbacc =
        model.bigbacc + model.lbigbacc * Inv_L + model.wbigbacc * Inv_W + model.pbigbacc * Inv_LW;
    pParam.cigbacc =
        model.cigbacc + model.lcigbacc * Inv_L + model.wcigbacc * Inv_W + model.pcigbacc * Inv_LW;
    pParam.aigbinv =
        model.aigbinv + model.laigbinv * Inv_L + model.waigbinv * Inv_W + model.paigbinv * Inv_LW;
    pParam.bigbinv =
        model.bigbinv + model.lbigbinv * Inv_L + model.wbigbinv * Inv_W + model.pbigbinv * Inv_LW;
    pParam.cigbinv =
        model.cigbinv + model.lcigbinv * Inv_L + model.wcigbinv * Inv_W + model.pcigbinv * Inv_LW;
    pParam.nigc = model.nigc + model.lnigc * Inv_L + model.wnigc * Inv_W + model.pnigc * Inv_LW;
    pParam.nigbacc =
        model.nigbacc + model.lnigbacc * Inv_L + model.wnigbacc * Inv_W + model.pnigbacc * Inv_LW;
    pParam.nigbinv =
        model.nigbinv + model.lnigbinv * Inv_L + model.wnigbinv * Inv_W + model.pnigbinv * Inv_LW;
    pParam.ntox = model.ntox + model.lntox * Inv_L + model.wntox * Inv_W + model.pntox * Inv_LW;
    pParam.eigbinv =
        model.eigbinv + model.leigbinv * Inv_L + model.weigbinv * Inv_W + model.peigbinv * Inv_LW;
    pParam.pigcd =
        model.pigcd + model.lpigcd * Inv_L + model.wpigcd * Inv_W + model.ppigcd * Inv_LW;
    pParam.poxedge =
        model.poxedge + model.lpoxedge * Inv_L + model.wpoxedge * Inv_W + model.ppoxedge * Inv_LW;
    pParam.xrcrg1 =
        model.xrcrg1 + model.lxrcrg1 * Inv_L + model.wxrcrg1 * Inv_W + model.pxrcrg1 * Inv_LW;
    pParam.xrcrg2 =
        model.xrcrg2 + model.lxrcrg2 * Inv_L + model.wxrcrg2 * Inv_W + model.pxrcrg2 * Inv_LW;
    pParam.lambda =
        model.lambda + model.llambda * Inv_L + model.wlambda * Inv_W + model.plambda * Inv_LW;
    pParam.vtl = model.vtl + model.lvtl * Inv_L + model.wvtl * Inv_W + model.pvtl * Inv_LW;
    pParam.xn = model.xn + model.lxn * Inv_L + model.wxn * Inv_W + model.pxn * Inv_LW;
    pParam.vfbsdoff = model.vfbsdoff
        + model.lvfbsdoff * Inv_L
        + model.wvfbsdoff * Inv_W
        + model.pvfbsdoff * Inv_LW;
    pParam.tvfbsdoff = model.tvfbsdoff
        + model.ltvfbsdoff * Inv_L
        + model.wtvfbsdoff * Inv_W
        + model.ptvfbsdoff * Inv_LW;

    pParam.cgsl = model.cgsl + model.lcgsl * Inv_L + model.wcgsl * Inv_W + model.pcgsl * Inv_LW;
    pParam.cgdl = model.cgdl + model.lcgdl * Inv_L + model.wcgdl * Inv_W + model.pcgdl * Inv_LW;
    pParam.ckappas =
        model.ckappas + model.lckappas * Inv_L + model.wckappas * Inv_W + model.pckappas * Inv_LW;
    pParam.ckappad =
        model.ckappad + model.lckappad * Inv_L + model.wckappad * Inv_W + model.pckappad * Inv_LW;
    pParam.cf = model.cf + model.lcf * Inv_L + model.wcf * Inv_W + model.pcf * Inv_LW;
    pParam.clc = model.clc + model.lclc * Inv_L + model.wclc * Inv_W + model.pclc * Inv_LW;
    pParam.cle = model.cle + model.lcle * Inv_L + model.wcle * Inv_W + model.pcle * Inv_LW;
    pParam.vfbcv =
        model.vfbcv + model.lvfbcv * Inv_L + model.wvfbcv * Inv_W + model.pvfbcv * Inv_LW;
    pParam.acde = model.acde + model.lacde * Inv_L + model.wacde * Inv_W + model.pacde * Inv_LW;
    pParam.moin = model.moin + model.lmoin * Inv_L + model.wmoin * Inv_W + model.pmoin * Inv_LW;
    pParam.noff = model.noff + model.lnoff * Inv_L + model.wnoff * Inv_W + model.pnoff * Inv_LW;
    pParam.voffcv =
        model.voffcv + model.lvoffcv * Inv_L + model.wvoffcv * Inv_W + model.pvoffcv * Inv_LW;
    pParam.kvth0we =
        model.kvth0we + model.lkvth0we * Inv_L + model.wkvth0we * Inv_W + model.pkvth0we * Inv_LW;
    pParam.k2we = model.k2we + model.lk2we * Inv_L + model.wk2we * Inv_W + model.pk2we * Inv_LW;
    pParam.ku0we =
        model.ku0we + model.lku0we * Inv_L + model.wku0we * Inv_W + model.pku0we * Inv_LW;

    pParam.abulkCVfactor = 1.0 + pow((pParam.clc / pParam.leffCV), pParam.cle);

    T0 = (TRatio - 1.0);

    PowWeffWr = pow(pParam.weffCJ * 1.0e6, pParam.wr) * here.nf;

    T4 = 0.0;
    T3 = T4;
    T2 = T4;
    T1 = T4;
    if (model.tempMod == 0.0) {
        pParam.ua = pParam.ua + pParam.ua1 * T0;
        pParam.ub = pParam.ub + pParam.ub1 * T0;
        pParam.uc = pParam.uc + pParam.uc1 * T0;
        pParam.ud = pParam.ud + pParam.ud1 * T0;
        pParam.vsattemp = pParam.vsat - pParam.at * T0;
        T10 = pParam.prt * T0;
        if truth(model.rdsMod) {
            T1 = pParam.rdw + T10;
            T2 = model.rdwmin + T10;

            T3 = pParam.rsw + T10;
            T4 = model.rswmin + T10;
        }

        pParam.rds0 = (pParam.rdsw + T10) * here.nf / PowWeffWr;
        pParam.rdswmin = (model.rdswmin + T10) * here.nf / PowWeffWr;
    } else {
        pParam.ua = pParam.ua * (1.0 + pParam.ua1 * delTemp);
        pParam.ub = pParam.ub * (1.0 + pParam.ub1 * delTemp);
        pParam.uc = pParam.uc * (1.0 + pParam.uc1 * delTemp);
        pParam.ud = pParam.ud * (1.0 + pParam.ud1 * delTemp);
        pParam.vsattemp = pParam.vsat * (1.0 - pParam.at * delTemp);
        T10 = 1.0 + pParam.prt * delTemp;
        if truth(model.rdsMod) {
            T1 = pParam.rdw * T10;
            T2 = model.rdwmin * T10;

            T3 = pParam.rsw * T10;
            T4 = model.rswmin * T10;
        }

        pParam.rds0 = pParam.rdsw * T10 * here.nf / PowWeffWr;
        pParam.rdswmin = model.rdswmin * T10 * here.nf / PowWeffWr;
    }
    if (T1 < 0.0) {
        T1 = 0.0;
        /* msg */
    }
    if (T2 < 0.0) {
        T2 = 0.0;
        /* msg */
    }
    pParam.rd0 = T1 / PowWeffWr;
    pParam.rdwmin = T2 / PowWeffWr;
    if (T3 < 0.0) {
        T3 = 0.0;
        /* msg */
    }
    if (T4 < 0.0) {
        T4 = 0.0;
        /* msg */
    }
    pParam.rs0 = T3 / PowWeffWr;
    pParam.rswmin = T4 / PowWeffWr;

    if (pParam.u0 > 1.0) {
        pParam.u0 = pParam.u0 / 1.0e4;
    }

    T5 = 1.0 - pParam.up * exp(-pParam.leff / pParam.lp);
    pParam.u0temp = pParam.u0 * T5 * pow(TRatio, pParam.ute);
    if (pParam.eu < 0.0) {
        pParam.eu = 0.0;
        /* msg */
    }

    pParam.vfbsdoff = pParam.vfbsdoff * (1.0 + pParam.tvfbsdoff * delTemp);
    pParam.voff = pParam.voff * (1.0 + pParam.tvoff * delTemp);

    if ((model.vtlGiven) && (model.vtl > 0.0)) {
        if (model.lc < 0.0) {
            pParam.lc = 0.0;
        } else {
            pParam.lc = model.lc;
        }
        T0 = pParam.leff / (pParam.xn * pParam.leff + pParam.lc);
        pParam.tfactor = (1.0 - T0) / (1.0 + T0);
    }

    pParam.cgdo = (model.cgdo + pParam.cf) * pParam.weffCV;
    pParam.cgso = (model.cgso + pParam.cf) * pParam.weffCV;
    pParam.cgbo = model.cgbo * pParam.leffCV * here.nf;

    if (!model.ndepGiven && model.gamma1Given) {
        T0 = pParam.gamma1 * model.coxe;
        pParam.ndep = 3.01248e22 * T0 * T0;
    }

    pParam.phi = Vtm0 * log(pParam.ndep / ni) + pParam.phin + 0.4;

    pParam.sqrtPhi = sqrt(pParam.phi);
    pParam.phis3 = pParam.sqrtPhi * pParam.phi;

    pParam.Xdep0 = sqrt(2.0 * epssub / (Charge_q * pParam.ndep * 1.0e6)) * pParam.sqrtPhi;
    pParam.sqrtXdep0 = sqrt(pParam.Xdep0);

    if (model.mtrlMod == 0.0) {
        pParam.litl = sqrt(3.0 * pParam.xj * toxe);
    } else {
        pParam.litl = sqrt(model.epsrsub / epsrox * pParam.xj * toxe);
    }

    pParam.vbi = Vtm0 * log(pParam.nsd * pParam.ndep / (ni * ni));

    if (model.mtrlMod == 0.0) {
        if (pParam.ngate > 0.0) {
            pParam.vfbsd = Vtm0 * log(pParam.ngate / pParam.nsd);
        } else {
            pParam.vfbsd = 0.0;
        }
    } else {
        T0 = Vtm0 * log(pParam.nsd / ni);
        T1 = 0.5 * Eg0;
        if (T0 > T1) {
            T0 = T1;
        }
        T2 = model.easub + T1 - model.r#type * T0;
        pParam.vfbsd = model.phig - T2;
    }

    pParam.cdep0 = sqrt(Charge_q * epssub * pParam.ndep * 1.0e6 / 2.0 / pParam.phi);

    pParam.ToxRatio = exp(pParam.ntox * log(model.toxref / toxe)) / toxe / toxe;
    pParam.ToxRatioEdge = exp(pParam.ntox * log(model.toxref / (toxe * pParam.poxedge)))
        / toxe
        / toxe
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
    pParam.AechvbEdgeS = pParam.Aechvb * pParam.weff * model.dlcig * pParam.ToxRatioEdge;
    pParam.AechvbEdgeD = pParam.Aechvb * pParam.weff * model.dlcigd * pParam.ToxRatioEdge;
    pParam.BechvbEdge = -pParam.Bechvb * toxe * pParam.poxedge;
    pParam.Aechvb *= pParam.weff * pParam.leff * pParam.ToxRatio;
    pParam.Bechvb *= -toxe;

    pParam.mstar = 0.5 + atan(pParam.minv) / PI;
    pParam.mstarcv = 0.5 + atan(pParam.minvcv) / PI;
    pParam.voffcbn = pParam.voff + model.voffl / pParam.leff;
    pParam.voffcbncv = pParam.voffcv + model.voffcvl / pParam.leff;

    pParam.ldeb = sqrt(epssub * Vtm0 / (Charge_q * pParam.ndep * 1.0e6)) / 3.0;
    pParam.acde *= pow((pParam.ndep / 2.0e16), -0.25);

    if (model.k1Given || model.k2Given) {
        if (!truth(model.k1Given)) {
            /* msg */
            pParam.k1 = 0.53;
        }
        if (!truth(model.k2Given)) {
            /* msg */
            pParam.k2 = -0.0186;
        }
        if truth(model.nsubGiven) { /* msg */ }
        if truth(model.xtGiven) { /* msg */ }
        if truth(model.vbxGiven) { /* msg */ }
        if truth(model.gamma1Given) { /* msg */ }
        if truth(model.gamma2Given) { /* msg */ }
    } else {
        if (!truth(model.vbxGiven)) {
            pParam.vbx = pParam.phi - 7.7348e-4 * pParam.ndep * pParam.xt * pParam.xt;
        }
        if (pParam.vbx > 0.0) {
            pParam.vbx = -pParam.vbx;
        }
        if (pParam.vbm > 0.0) {
            pParam.vbm = -pParam.vbm;
        }

        if (!truth(model.gamma1Given)) {
            pParam.gamma1 = 5.753e-12 * sqrt(pParam.ndep) / model.coxe;
        }
        if (!truth(model.gamma2Given)) {
            pParam.gamma2 = 5.753e-12 * sqrt(pParam.nsub) / model.coxe;
        }

        T0 = pParam.gamma1 - pParam.gamma2;
        T1 = sqrt(pParam.phi - pParam.vbx) - pParam.sqrtPhi;
        T2 = sqrt(pParam.phi * (pParam.phi - pParam.vbm)) - pParam.phi;
        pParam.k2 = T0 * T1 / (2.0 * T2 + pParam.vbm);
        pParam.k1 = pParam.gamma2 - 2.0 * pParam.k2 * sqrt(pParam.phi - pParam.vbm);
    }

    if (!truth(model.vfbGiven)) {
        if truth(model.vth0Given) {
            pParam.vfb = model.r#type * pParam.vth0 - pParam.phi - pParam.k1 * pParam.sqrtPhi;
        } else {
            if (truth(model.mtrlMod) && (model.phigGiven) && (model.nsubGiven)) {
                T0 = Vtm0 * log(pParam.nsub / ni);
                T1 = 0.5 * Eg0;
                if (T0 > T1) {
                    T0 = T1;
                }
                T2 = model.easub + T1 + model.r#type * T0;
                pParam.vfb = model.phig - T2;
            } else {
                pParam.vfb = -1.0;
            }
        }
    }
    if (!truth(model.vth0Given)) {
        pParam.vth0 = model.r#type * (pParam.vfb + pParam.phi + pParam.k1 * pParam.sqrtPhi);
    }

    pParam.k1ox = pParam.k1 * toxe / model.toxm;

    tmp = sqrt(epssub / (epsrox * EPS0) * toxe * pParam.Xdep0);
    T0 = pParam.dsub * pParam.leff / tmp;
    if (T0 < EXP_THRESHOLD) {
        T1 = exp(T0);
        T2 = T1 - 1.0;
        T3 = T2 * T2;
        T4 = T3 + 2.0 * T1 * MIN_EXP;
        pParam.theta0vb0 = T1 / T4;
    } else {
        pParam.theta0vb0 = 1.0 / (MAX_EXP - 2.0);
    }

    T0 = pParam.drout * pParam.leff / tmp;
    if (T0 < EXP_THRESHOLD) {
        T1 = exp(T0);
        T2 = T1 - 1.0;
        T3 = T2 * T2;
        T4 = T3 + 2.0 * T1 * MIN_EXP;
        T5 = T1 / T4;
    } else {
        T5 = 1.0 / (MAX_EXP - 2.0);
    }
    pParam.thetaRout = pParam.pdibl1 * T5 + pParam.pdibl2;

    tmp = sqrt(pParam.Xdep0);
    tmp1 = pParam.vbi - pParam.phi;
    tmp2 = model.factor1 * tmp;

    T0 = pParam.dvt1w * pParam.weff * pParam.leff / tmp2;
    if (T0 < EXP_THRESHOLD) {
        T1 = exp(T0);
        T2 = T1 - 1.0;
        T3 = T2 * T2;
        T4 = T3 + 2.0 * T1 * MIN_EXP;
        T8 = T1 / T4;
    } else {
        T8 = 1.0 / (MAX_EXP - 2.0);
    }
    T0 = pParam.dvt0w * T8;
    T8 = T0 * tmp1;

    T0 = pParam.dvt1 * pParam.leff / tmp2;
    if (T0 < EXP_THRESHOLD) {
        T1 = exp(T0);
        T2 = T1 - 1.0;
        T3 = T2 * T2;
        T4 = T3 + 2.0 * T1 * MIN_EXP;
        T9 = T1 / T4;
    } else {
        T9 = 1.0 / (MAX_EXP - 2.0);
    }
    T9 = pParam.dvt0 * T9 * tmp1;

    T4 = toxe * pParam.phi / (pParam.weff + pParam.w0);

    T0 = sqrt(1.0 + pParam.lpe0 / pParam.leff);
    if ((model.tempMod == 1.0) || (model.tempMod == 0.0)) {
        T3 = (pParam.kt1 + pParam.kt1l / pParam.leff) * (TRatio - 1.0);
    }
    if (model.tempMod == 2.0) {
        T3 = -pParam.kt1 * (TRatio - 1.0);
    }

    T5 = pParam.k1ox * (T0 - 1.0) * pParam.sqrtPhi + T3;
    pParam.vfbzbfactor = -T8 - T9 + pParam.k3 * T4 + T5 - pParam.phi - pParam.k1 * pParam.sqrtPhi;

    wlod = model.wlod;
    if (model.wlod < 0.0) {
        /* msg */
        wlod = 0.0;
    }
    T0 = pow(Lnew, model.llodku0);
    W_tmp = Wnew + wlod;
    T1 = pow(W_tmp, model.wlodku0);
    tmp1 = model.lku0 / T0 + model.wku0 / T1 + model.pku0 / (T0 * T1);
    pParam.ku0 = 1.0 + tmp1;

    T0 = pow(Lnew, model.llodvth);
    T1 = pow(W_tmp, model.wlodvth);
    tmp1 = model.lkvth0 / T0 + model.wkvth0 / T1 + model.pkvth0 / (T0 * T1);
    pParam.kvth0 = 1.0 + tmp1;
    pParam.kvth0 = sqrt(pParam.kvth0 * pParam.kvth0 + DELTA);

    T0 = (TRatio - 1.0);
    pParam.ku0temp = pParam.ku0 * (1.0 + model.tku0 * T0) + DELTA;

    Inv_saref = 1.0 / (model.saref + 0.5 * Ldrn);
    Inv_sbref = 1.0 / (model.sbref + 0.5 * Ldrn);
    pParam.inv_od_ref = Inv_saref + Inv_sbref;
    pParam.rho_ref = model.ku0 / pParam.ku0temp * pParam.inv_od_ref;

    // end of size-dependent block

    if ((here.sa > 0.0)
        && (here.sb > 0.0)
        && ((here.nf == 1.0) || ((here.nf > 1.0) && (here.sd > 0.0))))
    {
        Inv_sa = 0.0;
        Inv_sb = 0.0;

        kvsat = model.kvsat;
        if (model.kvsat < -1.0) {
            /* msg */
            kvsat = -1.0;
        }
        if (model.kvsat > 1.0) {
            /* msg */
            kvsat = 1.0;
        }

        let mut fi = 0.0;
        while fi < here.nf {
            T0 = 1.0 / here.nf / (here.sa + 0.5 * Ldrn + fi * (here.sd + Ldrn));
            T1 = 1.0 / here.nf / (here.sb + 0.5 * Ldrn + fi * (here.sd + Ldrn));
            Inv_sa += T0;
            Inv_sb += T1;
            fi += 1.0;
        }
        Inv_ODeff = Inv_sa + Inv_sb;
        rho = model.ku0 / pParam.ku0temp * Inv_ODeff;
        T0 = (1.0 + rho) / (1.0 + pParam.rho_ref);
        here.u0temp = pParam.u0temp * T0;

        T1 = (1.0 + kvsat * rho) / (1.0 + kvsat * pParam.rho_ref);
        here.vsattemp = pParam.vsattemp * T1;

        OD_offset = Inv_ODeff - pParam.inv_od_ref;
        dvth0_lod = model.kvth0 / pParam.kvth0 * OD_offset;
        dk2_lod = model.stk2 / pow(pParam.kvth0, model.lodk2) * OD_offset;
        deta0_lod = model.steta0 / pow(pParam.kvth0, model.lodeta0) * OD_offset;
        here.vth0 = pParam.vth0 + dvth0_lod;

        here.eta0 = pParam.eta0 + deta0_lod;
        here.k2 = pParam.k2 + dk2_lod;
    } else {
        here.u0temp = pParam.u0temp;
        here.vth0 = pParam.vth0;
        here.vsattemp = pParam.vsattemp;
        here.eta0 = pParam.eta0;
        here.k2 = pParam.k2;
    }

    if truth(model.wpemod) {
        if ((!truth(here.scaGiven)) && (!truth(here.scbGiven)) && (!truth(here.sccGiven))) {
            if ((here.scGiven) && (here.sc > 0.0)) {
                T1 = here.sc + Wdrn;
                T2 = 1.0 / model.scref;
                here.sca = model.scref * model.scref / (here.sc * T1);
                here.scb = ((0.1 * here.sc + 0.01 * model.scref) * exp(-10.0 * here.sc * T2)
                    - (0.1 * T1 + 0.01 * model.scref) * exp(-10.0 * T1 * T2))
                    / Wdrn;
                here.scc = ((0.05 * here.sc + 0.0025 * model.scref) * exp(-20.0 * here.sc * T2)
                    - (0.05 * T1 + 0.0025 * model.scref) * exp(-20.0 * T1 * T2))
                    / Wdrn;
            } else {
                /* msg */
            }
        }
        sceff = here.sca + model.web * here.scb + model.wec * here.scc;
        here.vth0 += pParam.kvth0we * sceff;
        here.k2 += pParam.k2we * sceff;
        T3 = 1.0 + pParam.ku0we * sceff;
        if (T3 <= 0.0) {
            T3 = 0.0;
            /* msg */
        }
        here.u0temp *= T3;
    }

    here.vth0 += here.delvto;
    here.vfb = pParam.vfb + model.r#type * here.delvto;

    T3 = model.r#type * here.vth0 - here.vfb - pParam.phi;
    T4 = T3 + T3;
    T5 = 2.5 * T3;
    here.vtfbphi1 = if model.r#type == NMOS { T4 } else { T5 };
    if (here.vtfbphi1 < 0.0) {
        here.vtfbphi1 = 0.0;
    }

    here.vtfbphi2 = 4.0 * T3;
    if (here.vtfbphi2 < 0.0) {
        here.vtfbphi2 = 0.0;
    }

    if (here.k2 < 0.0) {
        T0 = 0.5 * pParam.k1 / here.k2;
        here.vbsc = 0.9 * (pParam.phi - T0 * T0);
        if (here.vbsc > -3.0) {
            here.vbsc = -3.0;
        } else if (here.vbsc < -30.0) {
            here.vbsc = -30.0;
        }
    } else {
        here.vbsc = -30.0;
    }
    if (here.vbsc > pParam.vbm) {
        here.vbsc = pParam.vbm;
    }
    here.k2ox = here.k2 * toxe / model.toxm;

    here.vfbzb = pParam.vfbzbfactor + model.r#type * here.vth0;

    here.cgso = pParam.cgso;
    here.cgdo = pParam.cgdo;

    lnl = log(pParam.leff * 1.0e6);
    lnw = log(pParam.weff * 1.0e6);
    lnnf = log(here.nf);

    bodymode = 5.0;
    if ((!truth(model.rbps0Given)) || (!truth(model.rbpd0Given))) {
        bodymode = 1.0;
    } else if ((!model.rbsbx0Given && !model.rbsby0Given)
        || (!model.rbdbx0Given && !model.rbdby0Given))
    {
        bodymode = 3.0;
    }

    if (here.rbodyMod == 2.0) {
        if (bodymode == 5.0) {
            rbsbx = exp(log(model.rbsbx0)
                + model.rbsdbxl * lnl
                + model.rbsdbxw * lnw
                + model.rbsdbxnf * lnnf);
            rbsby = exp(log(model.rbsby0)
                + model.rbsdbyl * lnl
                + model.rbsdbyw * lnw
                + model.rbsdbynf * lnnf);
            here.rbsb = rbsbx * rbsby / (rbsbx + rbsby);

            rbdbx = exp(log(model.rbdbx0)
                + model.rbsdbxl * lnl
                + model.rbsdbxw * lnw
                + model.rbsdbxnf * lnnf);
            rbdby = exp(log(model.rbdby0)
                + model.rbsdbyl * lnl
                + model.rbsdbyw * lnw
                + model.rbsdbynf * lnnf);
            here.rbdb = rbdbx * rbdby / (rbdbx + rbdby);
        }

        if ((bodymode == 3.0) || (bodymode == 5.0)) {
            here.rbps =
                exp(log(model.rbps0) + model.rbpsl * lnl + model.rbpsw * lnw + model.rbpsnf * lnnf);
            here.rbpd =
                exp(log(model.rbpd0) + model.rbpdl * lnl + model.rbpdw * lnw + model.rbpdnf * lnnf);
        }

        rbpbx =
            exp(log(model.rbpbx0) + model.rbpbxl * lnl + model.rbpbxw * lnw + model.rbpbxnf * lnnf);
        rbpby =
            exp(log(model.rbpby0) + model.rbpbyl * lnl + model.rbpbyw * lnw + model.rbpbynf * lnnf);
        here.rbpb = rbpbx * rbpby / (rbpbx + rbpby);
    }

    if ((here.rbodyMod == 1.0) || ((here.rbodyMod == 2.0) && (bodymode == 5.0))) {
        if (here.rbdb < 1.0e-3) {
            here.grbdb = 1.0e3;
        } else {
            here.grbdb = model.gbmin + 1.0 / here.rbdb;
        }
        if (here.rbpb < 1.0e-3) {
            here.grbpb = 1.0e3;
        } else {
            here.grbpb = model.gbmin + 1.0 / here.rbpb;
        }
        if (here.rbps < 1.0e-3) {
            here.grbps = 1.0e3;
        } else {
            here.grbps = model.gbmin + 1.0 / here.rbps;
        }
        if (here.rbsb < 1.0e-3) {
            here.grbsb = 1.0e3;
        } else {
            here.grbsb = model.gbmin + 1.0 / here.rbsb;
        }
        if (here.rbpd < 1.0e-3) {
            here.grbpd = 1.0e3;
        } else {
            here.grbpd = model.gbmin + 1.0 / here.rbpd;
        }
    }

    if ((here.rbodyMod == 2.0) && (bodymode == 3.0)) {
        here.grbsb = model.gbmin;
        here.grbdb = here.grbsb;
        if (here.rbpb < 1.0e-3) {
            here.grbpb = 1.0e3;
        } else {
            here.grbpb = model.gbmin + 1.0 / here.rbpb;
        }
        if (here.rbps < 1.0e-3) {
            here.grbps = 1.0e3;
        } else {
            here.grbps = model.gbmin + 1.0 / here.rbps;
        }
        if (here.rbpd < 1.0e-3) {
            here.grbpd = 1.0e3;
        } else {
            here.grbpd = model.gbmin + 1.0 / here.rbpd;
        }
    }

    if ((here.rbodyMod == 2.0) && (bodymode == 1.0)) {
        here.grbsb = model.gbmin;
        here.grbdb = here.grbsb;
        here.grbpd = 1.0e3;
        here.grbps = here.grbpd;
        if (here.rbpb < 1.0e-3) {
            here.grbpb = 1.0e3;
        } else {
            here.grbpb = model.gbmin + 1.0 / here.rbpb;
        }
    }

    here.grgeltd = model.rshg * (here.xgw + pParam.weffCJ / 3.0 / here.ngcon)
        / (here.ngcon * here.nf * (Lnew - model.xgl));
    if (here.grgeltd > 0.0) {
        here.grgeltd = 1.0 / here.grgeltd;
    } else {
        here.grgeltd = 1.0e3;
        if (here.rgateMod != 0.0) { /* msg */ }
    }

    DMCGeff = model.dmcg - model.dmcgt;
    DMCIeff = model.dmci;
    DMDGeff = model.dmdg - model.dmcgt;

    if truth(here.sourcePerimeterGiven) {
        if (model.perMod == 0.0) {
            here.Pseff = here.sourcePerimeter;
        } else {
            here.Pseff = here.sourcePerimeter - pParam.weffCJ * here.nf;
        }
    } else {
        here.Pseff = geo::pa_eff_geo(
            here.nf,
            here.geoMod as i64,
            here.min as i64,
            pParam.weffCJ,
            DMCGeff,
            DMCIeff,
            DMDGeff,
        )
        .0;
    }

    if truth(here.drainPerimeterGiven) {
        if (model.perMod == 0.0) {
            here.Pdeff = here.drainPerimeter;
        } else {
            here.Pdeff = here.drainPerimeter - pParam.weffCJ * here.nf;
        }
    } else {
        here.Pdeff = geo::pa_eff_geo(
            here.nf,
            here.geoMod as i64,
            here.min as i64,
            pParam.weffCJ,
            DMCGeff,
            DMCIeff,
            DMDGeff,
        )
        .1;
    }

    if truth(here.sourceAreaGiven) {
        here.Aseff = here.sourceArea;
    } else {
        here.Aseff = geo::pa_eff_geo(
            here.nf,
            here.geoMod as i64,
            here.min as i64,
            pParam.weffCJ,
            DMCGeff,
            DMCIeff,
            DMDGeff,
        )
        .2;
    }

    if truth(here.drainAreaGiven) {
        here.Adeff = here.drainArea;
    } else {
        here.Adeff = geo::pa_eff_geo(
            here.nf,
            here.geoMod as i64,
            here.min as i64,
            pParam.weffCJ,
            DMCGeff,
            DMCIeff,
            DMDGeff,
        )
        .3;
    }

    if (here.sNodePrime != here.sNode) {
        here.sourceConductance = 0.0;
        if truth(here.sourceSquaresGiven) {
            here.sourceConductance = model.sheetResistance * here.sourceSquares;
        } else if (here.rgeoMod > 0.0) {
            here.sourceConductance = geo::rds_eff_geo(
                here.nf,
                here.geoMod as i64,
                here.rgeoMod as i64,
                here.min as i64,
                pParam.weffCJ,
                model.sheetResistance,
                DMCGeff,
                DMCIeff,
                DMDGeff,
                1.0 as i64,
            );
        } else {
            here.sourceConductance = 0.0;
        }

        if (here.sourceConductance > 0.0) {
            here.sourceConductance = 1.0 / here.sourceConductance;
        } else {
            here.sourceConductance = 1.0e3;
            /* msg */
        }
    } else {
        here.sourceConductance = 0.0;
    }

    if (here.dNodePrime != here.dNode) {
        here.drainConductance = 0.0;
        if truth(here.drainSquaresGiven) {
            here.drainConductance = model.sheetResistance * here.drainSquares;
        } else if (here.rgeoMod > 0.0) {
            here.drainConductance = geo::rds_eff_geo(
                here.nf,
                here.geoMod as i64,
                here.rgeoMod as i64,
                here.min as i64,
                pParam.weffCJ,
                model.sheetResistance,
                DMCGeff,
                DMCIeff,
                DMDGeff,
                0.0 as i64,
            );
        } else {
            here.drainConductance = 0.0;
        }

        if (here.drainConductance > 0.0) {
            here.drainConductance = 1.0 / here.drainConductance;
        } else {
            here.drainConductance = 1.0e3;
            /* msg */
        }
    } else {
        here.drainConductance = 0.0;
    }

    Nvtms = model.vtm * model.SjctEmissionCoeff;
    if ((here.Aseff <= 0.0) && (here.Pseff <= 0.0)) {
        SourceSatCurrent = 1.0e-14;
    } else {
        SourceSatCurrent = here.Aseff * model.SjctTempSatCurDensity
            + here.Pseff * model.SjctSidewallTempSatCurDensity
            + pParam.weffCJ * here.nf * model.SjctGateSidewallTempSatCurDensity;
    }
    if (SourceSatCurrent > 0.0) {
        match (model.dioMod) as i64 {
            0 => {
                if ((model.bvs / Nvtms) > EXP_THRESHOLD) {
                    here.XExpBVS = model.xjbvs * MIN_EXP;
                } else {
                    here.XExpBVS = model.xjbvs * exp(-model.bvs / Nvtms);
                }
            }
            1 => {
                here.vjsmFwd = DioIjthVjmEval(Nvtms, model.ijthsfwd, SourceSatCurrent, 0.0);
                here.IVjsmFwd = SourceSatCurrent * exp(here.vjsmFwd / Nvtms);
            }
            2 => {
                if ((model.bvs / Nvtms) > EXP_THRESHOLD) {
                    here.XExpBVS = model.xjbvs * MIN_EXP;
                    tmp = MIN_EXP;
                } else {
                    here.XExpBVS = exp(-model.bvs / Nvtms);
                    tmp = here.XExpBVS;
                    here.XExpBVS *= model.xjbvs;
                }

                here.vjsmFwd =
                    DioIjthVjmEval(Nvtms, model.ijthsfwd, SourceSatCurrent, here.XExpBVS);
                T0 = exp(here.vjsmFwd / Nvtms);
                here.IVjsmFwd = SourceSatCurrent * (T0 - here.XExpBVS / T0 + here.XExpBVS - 1.0);
                here.SslpFwd = SourceSatCurrent * (T0 + here.XExpBVS / T0) / Nvtms;

                T2 = model.ijthsrev / SourceSatCurrent;
                if (T2 < 1.0) {
                    T2 = 10.0;
                    /* msg */
                }
                here.vjsmRev = -model.bvs - Nvtms * log((T2 - 1.0) / model.xjbvs);
                T1 = model.xjbvs * exp(-(model.bvs + here.vjsmRev) / Nvtms);
                here.IVjsmRev = SourceSatCurrent * (1.0 + T1);
                here.SslpRev = -SourceSatCurrent * T1 / Nvtms;
            }
            _ => { /* msg */ }
        }
    }

    Nvtmd = model.vtm * model.DjctEmissionCoeff;
    if ((here.Adeff <= 0.0) && (here.Pdeff <= 0.0)) {
        DrainSatCurrent = 1.0e-14;
    } else {
        DrainSatCurrent = here.Adeff * model.DjctTempSatCurDensity
            + here.Pdeff * model.DjctSidewallTempSatCurDensity
            + pParam.weffCJ * here.nf * model.DjctGateSidewallTempSatCurDensity;
    }
    if (DrainSatCurrent > 0.0) {
        match (model.dioMod) as i64 {
            0 => {
                if ((model.bvd / Nvtmd) > EXP_THRESHOLD) {
                    here.XExpBVD = model.xjbvd * MIN_EXP;
                } else {
                    here.XExpBVD = model.xjbvd * exp(-model.bvd / Nvtmd);
                }
            }
            1 => {
                here.vjdmFwd = DioIjthVjmEval(Nvtmd, model.ijthdfwd, DrainSatCurrent, 0.0);
                here.IVjdmFwd = DrainSatCurrent * exp(here.vjdmFwd / Nvtmd);
            }
            2 => {
                if ((model.bvd / Nvtmd) > EXP_THRESHOLD) {
                    here.XExpBVD = model.xjbvd * MIN_EXP;
                    tmp = MIN_EXP;
                } else {
                    here.XExpBVD = exp(-model.bvd / Nvtmd);
                    tmp = here.XExpBVD;
                    here.XExpBVD *= model.xjbvd;
                }

                here.vjdmFwd = DioIjthVjmEval(Nvtmd, model.ijthdfwd, DrainSatCurrent, here.XExpBVD);
                T0 = exp(here.vjdmFwd / Nvtmd);
                here.IVjdmFwd = DrainSatCurrent * (T0 - here.XExpBVD / T0 + here.XExpBVD - 1.0);
                here.DslpFwd = DrainSatCurrent * (T0 + here.XExpBVD / T0) / Nvtmd;

                T2 = model.ijthdrev / DrainSatCurrent;
                if (T2 < 1.0) {
                    T2 = 10.0;
                    /* msg */
                }
                here.vjdmRev = -model.bvd - Nvtmd * log((T2 - 1.0) / model.xjbvd);
                T1 = model.xjbvd * exp(-(model.bvd + here.vjdmRev) / Nvtmd);
                here.IVjdmRev = DrainSatCurrent * (1.0 + T1);
                here.DslpRev = -DrainSatCurrent * T1 / Nvtmd;
            }
            _ => { /* msg */ }
        }
    }

    T0 = (TRatio - 1.0);
    model.njtsstemp = model.njts * (1.0 + model.tnjts * T0);
    model.njtsswstemp = model.njtssw * (1.0 + model.tnjtssw * T0);
    model.njtsswgstemp = model.njtsswg * (1.0 + model.tnjtsswg * T0);
    model.njtsdtemp = model.njtsd * (1.0 + model.tnjtsd * T0);
    model.njtsswdtemp = model.njtsswd * (1.0 + model.tnjtsswd * T0);
    model.njtsswgdtemp = model.njtsswgd * (1.0 + model.tnjtsswgd * T0);
    T7 = Eg0 / model.vtm * T0;
    T9 = model.xtss * T7;
    T1 = DEXP(T9);
    T9 = model.xtsd * T7;
    T2 = DEXP(T9);
    T9 = model.xtssws * T7;
    T3 = DEXP(T9);
    T9 = model.xtsswd * T7;
    T4 = DEXP(T9);
    T9 = model.xtsswgs * T7;
    T5 = DEXP(T9);
    T9 = model.xtsswgd * T7;
    T6 = DEXP(T9);

    T10 = pParam.weffCJ * here.nf;
    here.SjctTempRevSatCur = T1 * here.Aseff * model.jtss;
    here.DjctTempRevSatCur = T2 * here.Adeff * model.jtsd;
    here.SswTempRevSatCur = T3 * here.Pseff * model.jtssws;
    here.DswTempRevSatCur = T4 * here.Pdeff * model.jtsswd;
    here.SswgTempRevSatCur = T5 * T10 * model.jtsswgs;
    here.DswgTempRevSatCur = T6 * T10 * model.jtsswgd;

    if truth(model.mtrlMod) {
        tmp2 = here.vfb + pParam.phi;
        vddeot = model.r#type * model.vddeot;
        T0 = model.epsrgate * EPS0;
        if ((pParam.ngate > 1.0e18) && (pParam.ngate < 1.0e25) && (vddeot > tmp2) && (T0 != 0.0)) {
            T1 = 1.0e6 * CHARGE * T0 * pParam.ngate / (model.coxe * model.coxe);
            T8 = vddeot - tmp2;
            T4 = sqrt(1.0 + 2.0 * T8 / T1);
            T2 = 2.0 * T8 / (T4 + 1.0);
            T3 = 0.5 * T2 * T2 / T1;
            T7 = 1.12 - T3 - 0.05;
            T6 = sqrt(T7 * T7 + 0.224);
            T5 = 1.12 - 0.5 * (T7 + T6);
            Vgs_eff = vddeot - T5;
        } else {
            Vgs_eff = vddeot;
        }

        V0 = pParam.vbi - pParam.phi;
        lt1 = model.factor1 * pParam.sqrtXdep0;
        ltw = lt1;
        T0 = pParam.dvt1 * pParam.leff / lt1;
        if (T0 < EXP_THRESHOLD) {
            T1 = exp(T0);
            T2 = T1 - 1.0;
            T3 = T2 * T2;
            T4 = T3 + 2.0 * T1 * MIN_EXP;
            Theta0 = T1 / T4;
        } else {
            Theta0 = 1.0 / (MAX_EXP - 2.0);
        }
        Delt_vth = pParam.dvt0 * Theta0 * V0;
        T0 = pParam.dvt1w * pParam.weff * pParam.leff / ltw;
        if (T0 < EXP_THRESHOLD) {
            T1 = exp(T0);
            T2 = T1 - 1.0;
            T3 = T2 * T2;
            T4 = T3 + 2.0 * T1 * MIN_EXP;
            T5 = T1 / T4;
        } else {
            T5 = 1.0 / (MAX_EXP - 2.0);
        }
        T2 = pParam.dvt0w * T5 * V0;
        TempRatio = Temp / model.tnom - 1.0;
        T0 = sqrt(1.0 + pParam.lpe0 / pParam.leff);
        T1 = pParam.k1ox * (T0 - 1.0) * pParam.sqrtPhi
            + (pParam.kt1 + pParam.kt1l / pParam.leff) * TempRatio;
        Vth_NarrowW = toxe * pParam.phi / (pParam.weff + pParam.w0);
        Lpe_Vb = sqrt(1.0 + pParam.lpeb / pParam.leff);
        Vth = model.r#type * here.vth0 + (pParam.k1ox - pParam.k1) * pParam.sqrtPhi * Lpe_Vb
            - Delt_vth
            - T2
            + pParam.k3 * Vth_NarrowW
            + T1;

        tmp1 = epssub / pParam.Xdep0;
        here.nstar = model.vtm / Charge_q * (model.coxe + tmp1 + pParam.cit);
        tmp2 = pParam.nfactor * tmp1;
        tmp3 = (tmp2 + pParam.cdsc * Theta0 + pParam.cit) / model.coxe;
        if (tmp3 >= -0.5) {
            n = 1.0 + tmp3;
        } else {
            T0 = 1.0 / (3.0 + 8.0 * tmp3);
            n = (1.0 + 3.0 * tmp3) * T0;
        }

        if (pParam.dvtp0 > 0.0) {
            T3 = pParam.leff + pParam.dvtp0 * 2.0;
            if (model.tempMod < 2.0) {
                T4 = model.vtm * log(pParam.leff / T3);
            } else {
                T4 = model.vtm0 * log(pParam.leff / T3);
            }
            Vth -= n * T4;
        }
        Vgsteff = Vgs_eff - Vth;

        niter = 0.0;
        toxpf = toxe;
        loop {
            toxpi = toxpf;
            tmp2 = 2.0e8 * toxpf;
            T0 = (Vgsteff + here.vtfbphi2) / tmp2;
            T1 = 1.0 + exp(model.bdos * 0.7 * log(T0));
            Tcen = model.ados * 1.9e-9 / T1;
            toxpf = toxe - epsrox / model.epsrsub * Tcen;
            niter += 1.0;
            if !((niter <= 4.0) && (fabs(toxpf - toxpi) > 1.0e-12)) {
                break;
            }
        }
        model.toxp = toxpf;
        model.coxp = epsrox * EPS0 / model.toxp;
    }

    if super::check::check(model, here, &mut pParam, msgs) {
        return Err(crate::devices::bsim3::temp::fatal_message(
            msgs,
            "BSIM4.6.1",
        ));
    }
    Ok(pParam)
}
