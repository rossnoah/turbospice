//! BSIMSOI 3.2 DC/transient load (`b3soild.c`).
//!
//! Translated from the Berkeley BSIMSOI 3.2 reference source (`b3soild.c`,
//! release 02/24/04, Hui Wan; Copyright 1990 Regents of the University of
//! California, all rights reserved; authors Samuel Fung, Dennis Sinitsky,
//! Stephen Tang, Pin Su, Weidong Liu, Jan Feng, Wei Jin, Hui Wan). See the
//! module documentation of [`super`] for the terms of use. The SPICE shell
//! (mode handling, integration, stamping) is adapted to tspice's device
//! interface; device bypass, the predictor and the debug nodes are not
//! included. LTspice's instance multiplier scales every stamp.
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

use super::H;
use super::defs::{Inst, Model, SizeDep};
use crate::ctx::{InitMode, LoadCtx};
use crate::devices::bsim_common::*;

const EPSOX: f64 = 3.453133e-11;
const EPSSI: f64 = 1.03594e-10;
const Charge_q: f64 = 1.60219e-19;
const KboQ: f64 = 8.617087e-5;
const Eg300: f64 = 1.115;
const DELTA_1: f64 = 0.02;
const DELTA_2: f64 = 0.02;
const DELTA_3: f64 = 0.02;
const DELTA_3_SOI: f64 = 0.08;
const DELTA_4: f64 = 0.02;
const DELT_Vbseff: f64 = 0.005;
const DELTA_VFB: f64 = 0.02;
const OFF_Vbsitf: f64 = 0.02;
const CONST_2OV3: f64 = 0.6666666666;
const MAX_EXPL: f64 = 2.688117142e+43;
const MIN_EXPL: f64 = 3.720075976e-44;
const EXPL_THRESHOLD: f64 = 100.0;

/// `DEXP(A, B, C)` of b3soild.c: `(exp(A), d exp(A)/dA)` with linear
/// extrapolation above `EXPL_THRESHOLD`.
#[inline]
fn DEXP(A: f64) -> (f64, f64) {
    if A > EXPL_THRESHOLD {
        (MAX_EXPL * (1.0 + A - EXPL_THRESHOLD), MAX_EXPL)
    } else if A < -EXPL_THRESHOLD {
        (MIN_EXPL, 0.0)
    } else {
        let b = exp(A);
        (b, b)
    }
}

#[inline]
fn FLOG(A: f64) -> f64 {
    fabs(A) + 1e-14
}

/// `B3SOIlimit`: limits the per-iteration change of an absolute voltage.
pub fn B3SOIlimit(mut vnew: f64, vold: f64, limit: f64, check: &mut f64) -> f64 {
    if vnew.is_nan() || vold.is_nan() {
        vnew = 0.0;
        *check = 1.0;
    }
    let T0 = vnew - vold;
    let T1 = fabs(T0);
    if T1 > limit {
        if T0 > 0.0 {
            vnew = vold + limit;
        } else {
            vnew = vold - limit;
        }
        *check = 1.0;
    }
    vnew
}

/// Load one BSIMSOI instance.
pub fn load(model: &Model, pParam: &SizeDep, here: &mut Inst, h: &H, mult: f64, ck: &mut LoadCtx) {
    let mut B3SOImodel: f64 = 0.0;
    let mut B3SOIinstance: f64 = 0.0;
    let mut selfheat: f64 = 0.0;
    let mut SourceSatCurrent: f64 = 0.0;
    let mut DrainSatCurrent: f64 = 0.0;
    let mut Gmin: f64 = 0.0;
    let mut ag0: f64 = 0.0;
    let mut qgd: f64 = 0.0;
    let mut qgs: f64 = 0.0;
    let mut qgb: f64 = 0.0;
    let mut von: f64 = 0.0;
    let mut cbhat: f64 = 0.0;
    let mut VgstNVt: f64 = 0.0;
    let mut ExpVgst: f64 = 0.0;
    let mut cdhat: f64 = 0.0;
    let mut cdreq: f64 = 0.0;
    let mut ceqbd: f64 = 0.0;
    let mut ceqbs: f64 = 0.0;
    let mut ceqqb: f64 = 0.0;
    let mut ceqqd: f64 = 0.0;
    let mut ceqqg: f64 = 0.0;
    let mut ceq: f64 = 0.0;
    let mut geq: f64 = 0.0;
    let mut evbd: f64 = 0.0;
    let mut evbs: f64 = 0.0;
    let mut arg: f64 = 0.0;
    let mut sarg: f64 = 0.0;
    let mut delvbd: f64 = 0.0;
    let mut delvbs: f64 = 0.0;
    let mut delvds: f64 = 0.0;
    let mut delvgd: f64 = 0.0;
    let mut delvgs: f64 = 0.0;
    let mut Vfbeff: f64 = 0.0;
    let mut dVfbeff_dVg: f64 = 0.0;
    let mut dVfbeff_dVd: f64 = 0.0;
    let mut dVfbeff_dVb: f64 = 0.0;
    let mut V3: f64 = 0.0;
    let mut V4: f64 = 0.0;
    let mut tol: f64 = 0.0;
    let mut PhiB: f64 = 0.0;
    let mut PhiBSWG: f64 = 0.0;
    let mut MJSWG: f64 = 0.0;
    let mut gcgdb: f64 = 0.0;
    let mut gcggb: f64 = 0.0;
    let mut gcgsb: f64 = 0.0;
    let mut gcgeb: f64 = 0.0;
    let mut gcgT: f64 = 0.0;
    let mut gcsdb: f64 = 0.0;
    let mut gcsgb: f64 = 0.0;
    let mut gcssb: f64 = 0.0;
    let mut gcseb: f64 = 0.0;
    let mut gcsT: f64 = 0.0;
    let mut gcddb: f64 = 0.0;
    let mut gcdgb: f64 = 0.0;
    let mut gcdsb: f64 = 0.0;
    let mut gcdeb: f64 = 0.0;
    let mut gcdT: f64 = 0.0;
    let mut gcbdb: f64 = 0.0;
    let mut gcbgb: f64 = 0.0;
    let mut gcbsb: f64 = 0.0;
    let mut gcbeb: f64 = 0.0;
    let mut gcbT: f64 = 0.0;
    let mut gcedb: f64 = 0.0;
    let mut gcegb: f64 = 0.0;
    let mut gcesb: f64 = 0.0;
    let mut gceeb: f64 = 0.0;
    let mut gceT: f64 = 0.0;
    let mut gcTt: f64 = 0.0;
    let mut gTtg: f64 = 0.0;
    let mut gTtb: f64 = 0.0;
    let mut gTtdp: f64 = 0.0;
    let mut gTtt: f64 = 0.0;
    let mut gTtsp: f64 = 0.0;
    let mut vbd: f64 = 0.0;
    let mut vbs: f64 = 0.0;
    let mut vds: f64 = 0.0;
    let mut vgb: f64 = 0.0;
    let mut vgd: f64 = 0.0;
    let mut vgs: f64 = 0.0;
    let mut vgdo: f64 = 0.0;
    let mut xfact: f64 = 0.0;
    let mut vg: f64 = 0.0;
    let mut vd: f64 = 0.0;
    let mut vs: f64 = 0.0;
    let mut vp: f64 = 0.0;
    let mut ve: f64 = 0.0;
    let mut vb: f64 = 0.0;
    let mut Vds: f64 = 0.0;
    let mut Vgs: f64 = 0.0;
    let mut Vbs: f64 = 0.0;
    let mut Gmbs: f64 = 0.0;
    let mut FwdSum: f64 = 0.0;
    let mut RevSum: f64 = 0.0;
    let mut Vgs_eff: f64 = 0.0;
    let mut Vfb: f64 = 0.0;
    let mut dVfb_dVb: f64 = 0.0;
    let mut dVfb_dVd: f64 = 0.0;
    let mut dVfb_dT: f64 = 0.0;
    let mut Phis: f64 = 0.0;
    let mut dPhis_dVb: f64 = 0.0;
    let mut sqrtPhis: f64 = 0.0;
    let mut dsqrtPhis_dVb: f64 = 0.0;
    let mut Vth: f64 = 0.0;
    let mut dVth_dVb: f64 = 0.0;
    let mut dVth_dVd: f64 = 0.0;
    let mut dVth_dT: f64 = 0.0;
    let mut Vgst: f64 = 0.0;
    let mut dVgst_dVg: f64 = 0.0;
    let mut dVgst_dVb: f64 = 0.0;
    let mut dVgs_eff_dVg: f64 = 0.0;
    let mut Nvtm: f64 = 0.0;
    let mut Vgdt: f64 = 0.0;
    let mut Vgsaddvth: f64 = 0.0;
    let mut Vgsaddvth2: f64 = 0.0;
    let mut Vgsaddvth1o3: f64 = 0.0;
    let mut n: f64 = 0.0;
    let mut dn_dVb: f64 = 0.0;
    let mut Vtm: f64 = 0.0;
    let mut ExpArg: f64 = 0.0;
    let mut V0: f64 = 0.0;
    let mut ueff: f64 = 0.0;
    let mut dueff_dVg: f64 = 0.0;
    let mut dueff_dVd: f64 = 0.0;
    let mut dueff_dVb: f64 = 0.0;
    let mut dueff_dT: f64 = 0.0;
    let mut Esat: f64 = 0.0;
    let mut dEsat_dVg: f64 = 0.0;
    let mut dEsat_dVd: f64 = 0.0;
    let mut dEsat_dVb: f64 = 0.0;
    let mut Vdsat: f64 = 0.0;
    let mut Vdsat0: f64 = 0.0;
    let mut EsatL: f64 = 0.0;
    let mut dEsatL_dVg: f64 = 0.0;
    let mut dEsatL_dVd: f64 = 0.0;
    let mut dEsatL_dVb: f64 = 0.0;
    let mut dEsatL_dT: f64 = 0.0;
    let mut dVdsat_dVg: f64 = 0.0;
    let mut dVdsat_dVb: f64 = 0.0;
    let mut dVdsat_dVd: f64 = 0.0;
    let mut dVdsat_dT: f64 = 0.0;
    let mut Vasat: f64 = 0.0;
    let mut dAlphaz_dVg: f64 = 0.0;
    let mut dAlphaz_dVb: f64 = 0.0;
    let mut dVasat_dVg: f64 = 0.0;
    let mut dVasat_dVb: f64 = 0.0;
    let mut dVasat_dVd: f64 = 0.0;
    let mut dVasat_dT: f64 = 0.0;
    let mut Va: f64 = 0.0;
    let mut Va2: f64 = 0.0;
    let mut dVa_dVd: f64 = 0.0;
    let mut dVa_dVg: f64 = 0.0;
    let mut dVa_dVb: f64 = 0.0;
    let mut dVa_dT: f64 = 0.0;
    let mut Vbseff: f64 = 0.0;
    let mut dVbseff_dVb: f64 = 0.0;
    let mut Alphaz: f64 = 0.0;
    let mut CoxWL: f64 = 0.0;
    let mut dVgdt_dVg: f64 = 0.0;
    let mut dVgdt_dVd: f64 = 0.0;
    let mut dVgdt_dVb: f64 = 0.0;
    let mut T0: f64 = 0.0;
    let mut dT0_dVg: f64 = 0.0;
    let mut dT0_dVd: f64 = 0.0;
    let mut dT0_dVb: f64 = 0.0;
    let mut dT0_dVrg: f64 = 0.0;
    let mut dT0_dT: f64 = 0.0;
    let mut T1: f64 = 0.0;
    let mut dT1_dVg: f64 = 0.0;
    let mut dT1_dVd: f64 = 0.0;
    let mut dT1_dVb: f64 = 0.0;
    let mut dT1_dT: f64 = 0.0;
    let mut T2: f64 = 0.0;
    let mut dT2_dVg: f64 = 0.0;
    let mut dT2_dVd: f64 = 0.0;
    let mut dT2_dVb: f64 = 0.0;
    let mut dT2_dT: f64 = 0.0;
    let mut T3: f64 = 0.0;
    let mut dT3_dVg: f64 = 0.0;
    let mut dT3_dVd: f64 = 0.0;
    let mut dT3_dVb: f64 = 0.0;
    let mut dT3_dT: f64 = 0.0;
    let mut T4: f64 = 0.0;
    let mut dT4_dVg: f64 = 0.0;
    let mut dT4_dVd: f64 = 0.0;
    let mut dT4_dVb: f64 = 0.0;
    let mut dT4_dT: f64 = 0.0;
    let mut T5: f64 = 0.0;
    let mut dT5_dVg: f64 = 0.0;
    let mut dT5_dVd: f64 = 0.0;
    let mut dT5_dVb: f64 = 0.0;
    let mut dT5_dT: f64 = 0.0;
    let mut T6: f64 = 0.0;
    let mut dT6_dVg: f64 = 0.0;
    let mut dT6_dVd: f64 = 0.0;
    let mut dT6_dVb: f64 = 0.0;
    let mut dT6_dT: f64 = 0.0;
    let mut T7: f64 = 0.0;
    let mut dT7_dVg: f64 = 0.0;
    let mut dT7_dVd: f64 = 0.0;
    let mut dT7_dVb: f64 = 0.0;
    let mut T8: f64 = 0.0;
    let mut dT8_dVg: f64 = 0.0;
    let mut dT8_dVd: f64 = 0.0;
    let mut dT8_dVb: f64 = 0.0;
    let mut dT8_dVrg: f64 = 0.0;
    let mut T9: f64 = 0.0;
    let mut dT9_dVg: f64 = 0.0;
    let mut dT9_dVd: f64 = 0.0;
    let mut dT9_dVb: f64 = 0.0;
    let mut dT9_dVrg: f64 = 0.0;
    let mut T10: f64 = 0.0;
    let mut dT10_dVg: f64 = 0.0;
    let mut dT10_dVb: f64 = 0.0;
    let mut dT10_dVd: f64 = 0.0;
    let mut T11: f64 = 0.0;
    let mut T12: f64 = 0.0;
    let mut tmp: f64 = 0.0;
    let mut Abulk: f64 = 0.0;
    let mut dAbulk_dVb: f64 = 0.0;
    let mut Abulk0: f64 = 0.0;
    let mut dAbulk0_dVb: f64 = 0.0;
    let mut T100: f64 = 0.0;
    let mut T101: f64 = 0.0;
    let mut VACLM: f64 = 0.0;
    let mut dVACLM_dVg: f64 = 0.0;
    let mut dVACLM_dVd: f64 = 0.0;
    let mut dVACLM_dVb: f64 = 0.0;
    let mut dVACLM_dT: f64 = 0.0;
    let mut VADIBL: f64 = 0.0;
    let mut dVADIBL_dVg: f64 = 0.0;
    let mut dVADIBL_dVd: f64 = 0.0;
    let mut dVADIBL_dVb: f64 = 0.0;
    let mut dVADIBL_dT: f64 = 0.0;
    let mut VAHCE: f64 = 0.0;
    let mut dVAHCE_dVg: f64 = 0.0;
    let mut dVAHCE_dVd: f64 = 0.0;
    let mut dVAHCE_dVb: f64 = 0.0;
    let mut Xdep: f64 = 0.0;
    let mut dXdep_dVb: f64 = 0.0;
    let mut lt1: f64 = 0.0;
    let mut dlt1_dVb: f64 = 0.0;
    let mut ltw: f64 = 0.0;
    let mut dltw_dVb: f64 = 0.0;
    let mut Delt_vth: f64 = 0.0;
    let mut dDelt_vth_dVb: f64 = 0.0;
    let mut dDelt_vth_dT: f64 = 0.0;
    let mut Theta0: f64 = 0.0;
    let mut dTheta0_dVb: f64 = 0.0;
    let mut Theta1: f64 = 0.0;
    let mut dTheta1_dVb: f64 = 0.0;
    let mut Thetarout: f64 = 0.0;
    let mut dThetarout_dVb: f64 = 0.0;
    let mut TempRatio: f64 = 0.0;
    let mut tmp1: f64 = 0.0;
    let mut tmp2: f64 = 0.0;
    let mut tmp3: f64 = 0.0;
    let mut tmp4: f64 = 0.0;
    let mut DIBL_Sft: f64 = 0.0;
    let mut dDIBL_Sft_dVd: f64 = 0.0;
    let mut DIBL_fact: f64 = 0.0;
    let mut Lambda: f64 = 0.0;
    let mut dLambda_dVg: f64 = 0.0;
    let mut Rout_Vgs_factor: f64 = 0.0;
    let mut dRout_Vgs_factor_dVg: f64 = 0.0;
    let mut dRout_Vgs_factor_dVb: f64 = 0.0;
    let mut dRout_Vgs_factor_dVd: f64 = 0.0;
    let mut tempv: f64 = 0.0;
    let mut a1: f64 = 0.0;
    let mut Vgsteff: f64 = 0.0;
    let mut dVgsteff_dVg: f64 = 0.0;
    let mut dVgsteff_dVd: f64 = 0.0;
    let mut dVgsteff_dVb: f64 = 0.0;
    let mut dVgsteff_dT: f64 = 0.0;
    let mut Vdseff: f64 = 0.0;
    let mut dVdseff_dVg: f64 = 0.0;
    let mut dVdseff_dVd: f64 = 0.0;
    let mut dVdseff_dVb: f64 = 0.0;
    let mut dVdseff_dT: f64 = 0.0;
    let mut VdseffCV: f64 = 0.0;
    let mut dVdseffCV_dVg: f64 = 0.0;
    let mut dVdseffCV_dVd: f64 = 0.0;
    let mut dVdseffCV_dVb: f64 = 0.0;
    let mut diffVds: f64 = 0.0;
    let mut diffVdsCV: f64 = 0.0;
    let mut dAbulk_dVg: f64 = 0.0;
    let mut dn_dVd: f64 = 0.0;
    let mut beta: f64 = 0.0;
    let mut dbeta_dVg: f64 = 0.0;
    let mut dbeta_dVd: f64 = 0.0;
    let mut dbeta_dVb: f64 = 0.0;
    let mut dbeta_dT: f64 = 0.0;
    let mut gche: f64 = 0.0;
    let mut dgche_dVg: f64 = 0.0;
    let mut dgche_dVd: f64 = 0.0;
    let mut dgche_dVb: f64 = 0.0;
    let mut dgche_dT: f64 = 0.0;
    let mut fgche1: f64 = 0.0;
    let mut dfgche1_dVg: f64 = 0.0;
    let mut dfgche1_dVd: f64 = 0.0;
    let mut dfgche1_dVb: f64 = 0.0;
    let mut dfgche1_dT: f64 = 0.0;
    let mut fgche2: f64 = 0.0;
    let mut dfgche2_dVg: f64 = 0.0;
    let mut dfgche2_dVd: f64 = 0.0;
    let mut dfgche2_dVb: f64 = 0.0;
    let mut dfgche2_dT: f64 = 0.0;
    let mut Idl: f64 = 0.0;
    let mut dIdl_dVg: f64 = 0.0;
    let mut dIdl_dVd: f64 = 0.0;
    let mut dIdl_dVb: f64 = 0.0;
    let mut dIdl_dT: f64 = 0.0;
    let mut Ids: f64 = 0.0;
    let mut Gm: f64 = 0.0;
    let mut Gds: f64 = 0.0;
    let mut Gmb: f64 = 0.0;
    let mut CoxWovL: f64 = 0.0;
    let mut Rds: f64 = 0.0;
    let mut dRds_dVg: f64 = 0.0;
    let mut dRds_dVb: f64 = 0.0;
    let mut dRds_dT: f64 = 0.0;
    let mut WVCox: f64 = 0.0;
    let mut WVCoxRds: f64 = 0.0;
    let mut Vgst2Vtm: f64 = 0.0;
    let mut dVgst2Vtm_dT: f64 = 0.0;
    let mut VdsatCV: f64 = 0.0;
    let mut dVdsatCV_dVd: f64 = 0.0;
    let mut dVdsatCV_dVg: f64 = 0.0;
    let mut dVdsatCV_dVb: f64 = 0.0;
    let mut Leff: f64 = 0.0;
    let mut Weff: f64 = 0.0;
    let mut dWeff_dVg: f64 = 0.0;
    let mut dWeff_dVb: f64 = 0.0;
    let mut AbulkCV: f64 = 0.0;
    let mut dAbulkCV_dVb: f64 = 0.0;
    let mut qgdo: f64 = 0.0;
    let mut qgso: f64 = 0.0;
    let mut cgdo: f64 = 0.0;
    let mut cgso: f64 = 0.0;
    let mut dxpart: f64 = 0.0;
    let mut sxpart: f64 = 0.0;
    let mut b3soiSizeDependParam: f64 = 0.0;
    let mut ByPass: f64 = 0.0;
    let mut Check: f64 = 0.0;
    let mut ChargeComputationNeeded: f64 = 0.0;
    let mut J: f64 = 0.0;
    let mut error: f64 = 0.0;
    let mut I: f64 = 0.0;
    let mut gbbsp: f64 = 0.0;
    let mut gbbdp: f64 = 0.0;
    let mut gbbg: f64 = 0.0;
    let mut gbbb: f64 = 0.0;
    let mut gbbp: f64 = 0.0;
    let mut gbbT: f64 = 0.0;
    let mut gddpsp: f64 = 0.0;
    let mut gddpdp: f64 = 0.0;
    let mut gddpg: f64 = 0.0;
    let mut gddpb: f64 = 0.0;
    let mut gddpT: f64 = 0.0;
    let mut gsspsp: f64 = 0.0;
    let mut gsspdp: f64 = 0.0;
    let mut gsspg: f64 = 0.0;
    let mut gsspb: f64 = 0.0;
    let mut gsspT: f64 = 0.0;
    let mut Gbpbs: f64 = 0.0;
    let mut Gbpps: f64 = 0.0;
    let mut vse: f64 = 0.0;
    let mut vde: f64 = 0.0;
    let mut ves: f64 = 0.0;
    let mut ved: f64 = 0.0;
    let mut veb: f64 = 0.0;
    let mut vge: f64 = 0.0;
    let mut delves: f64 = 0.0;
    let mut vedo: f64 = 0.0;
    let mut delved: f64 = 0.0;
    let mut vps: f64 = 0.0;
    let mut vpd: f64 = 0.0;
    let mut Vps: f64 = 0.0;
    let mut delvps: f64 = 0.0;
    let mut Vbd: f64 = 0.0;
    let mut Ves: f64 = 0.0;
    let mut Vesfb: f64 = 0.0;
    let mut sqrtXdep: f64 = 0.0;
    let mut DeltVthtemp: f64 = 0.0;
    let mut dDeltVthtemp_dT: f64 = 0.0;
    let mut Vbp: f64 = 0.0;
    let mut dVbp_dVb: f64 = 0.0;
    let mut DeltVthw: f64 = 0.0;
    let mut dDeltVthw_dVb: f64 = 0.0;
    let mut dDeltVthw_dT: f64 = 0.0;
    let mut Gm0: f64 = 0.0;
    let mut Gds0: f64 = 0.0;
    let mut Gmb0: f64 = 0.0;
    let mut GmT0: f64 = 0.0;
    let mut Gmc: f64 = 0.0;
    let mut GmT: f64 = 0.0;
    let mut dDIBL_Sft_dVb: f64 = 0.0;
    let mut diffVdsii: f64 = 0.0;
    let mut Idgidl: f64 = 0.0;
    let mut Gdgidld: f64 = 0.0;
    let mut Gdgidlg: f64 = 0.0;
    let mut Isgidl: f64 = 0.0;
    let mut Gsgidlg: f64 = 0.0;
    let mut Gjsd: f64 = 0.0;
    let mut Gjss: f64 = 0.0;
    let mut Gjsb: f64 = 0.0;
    let mut GjsT: f64 = 0.0;
    let mut Gjdd: f64 = 0.0;
    let mut Gjdb: f64 = 0.0;
    let mut GjdT: f64 = 0.0;
    let mut Ibp: f64 = 0.0;
    let mut Iii: f64 = 0.0;
    let mut Giid: f64 = 0.0;
    let mut Giig: f64 = 0.0;
    let mut Giib: f64 = 0.0;
    let mut GiiT: f64 = 0.0;
    let mut Gcd: f64 = 0.0;
    let mut Gcb: f64 = 0.0;
    let mut GcT: f64 = 0.0;
    let mut ceqbody: f64 = 0.0;
    let mut ceqbodcon: f64 = 0.0;
    let mut gppb: f64 = 0.0;
    let mut gppp: f64 = 0.0;
    let mut delTemp: f64 = 0.0;
    let mut deldelTemp: f64 = 0.0;
    let mut Temp: f64 = 0.0;
    let mut ceqth: f64 = 0.0;
    let mut ceqqth: f64 = 0.0;
    let mut K1: f64 = 0.0;
    let mut WL: f64 = 0.0;
    let mut qjs: f64 = 0.0;
    let mut gcjsbs: f64 = 0.0;
    let mut gcjsT: f64 = 0.0;
    let mut qjd: f64 = 0.0;
    let mut gcjdbs: f64 = 0.0;
    let mut gcjdds: f64 = 0.0;
    let mut gcjdT: f64 = 0.0;
    let mut qge: f64 = 0.0;
    let mut ceqqe: f64 = 0.0;
    let mut ni: f64 = 0.0;
    let mut Eg: f64 = 0.0;
    let mut Cbox: f64 = 0.0;
    let mut Nfb: f64 = 0.0;
    let mut CboxWL: f64 = 0.0;
    let mut cjsbs: f64 = 0.0;
    let mut dVfbeff_dVrg: f64 = 0.0;
    let mut qinv: f64 = 0.0;
    let mut qgate: f64 = 0.0;
    let mut qbody: f64 = 0.0;
    let mut qdrn: f64 = 0.0;
    let mut qsrc: f64 = 0.0;
    let mut qsub: f64 = 0.0;
    let mut cqgate: f64 = 0.0;
    let mut cqbody: f64 = 0.0;
    let mut cqdrn: f64 = 0.0;
    let mut cqsub: f64 = 0.0;
    let mut cqtemp: f64 = 0.0;
    let mut Cgg: f64 = 0.0;
    let mut Cgd: f64 = 0.0;
    let mut Cgs: f64 = 0.0;
    let mut Cgb: f64 = 0.0;
    let mut Cdg: f64 = 0.0;
    let mut Cdd: f64 = 0.0;
    let mut Cds: f64 = 0.0;
    let mut Cdb: f64 = 0.0;
    let mut Qg: f64 = 0.0;
    let mut Qd: f64 = 0.0;
    let mut Csg: f64 = 0.0;
    let mut Csd: f64 = 0.0;
    let mut Css: f64 = 0.0;
    let mut Csb: f64 = 0.0;
    let mut Cbg: f64 = 0.0;
    let mut Cbd: f64 = 0.0;
    let mut Cbs: f64 = 0.0;
    let mut Cbb: f64 = 0.0;
    let mut Qs: f64 = 0.0;
    let mut Qb: f64 = 0.0;
    let mut Cgg1: f64 = 0.0;
    let mut Cgb1: f64 = 0.0;
    let mut Cgd1: f64 = 0.0;
    let mut Cbg1: f64 = 0.0;
    let mut Cbb1: f64 = 0.0;
    let mut Cbd1: f64 = 0.0;
    let mut Csg1: f64 = 0.0;
    let mut Csd1: f64 = 0.0;
    let mut Csb1: f64 = 0.0;
    let mut Vbseff0: f64 = 0.0;
    let mut Vdsatii: f64 = 0.0;
    let mut dVdsatii_dVg: f64 = 0.0;
    let mut dVdsatii_dVd: f64 = 0.0;
    let mut dVdsatii_dVb: f64 = 0.0;
    let mut dVdsatii_dT: f64 = 0.0;
    let mut Ibjt: f64 = 0.0;
    let mut dIbjt_dVb: f64 = 0.0;
    let mut dIbjt_dVd: f64 = 0.0;
    let mut dIbjt_dT: f64 = 0.0;
    let mut Ibs1: f64 = 0.0;
    let mut dIbs1_dVb: f64 = 0.0;
    let mut dIbs1_dT: f64 = 0.0;
    let mut Ibs2: f64 = 0.0;
    let mut dIbs2_dVb: f64 = 0.0;
    let mut dIbs2_dT: f64 = 0.0;
    let mut Ibs3: f64 = 0.0;
    let mut dIbs3_dVb: f64 = 0.0;
    let mut dIbs3_dVd: f64 = 0.0;
    let mut dIbs3_dT: f64 = 0.0;
    let mut Ibs4: f64 = 0.0;
    let mut dIbs4_dVb: f64 = 0.0;
    let mut dIbs4_dT: f64 = 0.0;
    let mut Ibd1: f64 = 0.0;
    let mut dIbd1_dVb: f64 = 0.0;
    let mut dIbd1_dVd: f64 = 0.0;
    let mut dIbd1_dT: f64 = 0.0;
    let mut Ibd2: f64 = 0.0;
    let mut dIbd2_dVb: f64 = 0.0;
    let mut dIbd2_dVd: f64 = 0.0;
    let mut dIbd2_dT: f64 = 0.0;
    let mut Ibd3: f64 = 0.0;
    let mut dIbd3_dVb: f64 = 0.0;
    let mut dIbd3_dVd: f64 = 0.0;
    let mut dIbd3_dT: f64 = 0.0;
    let mut Ibd4: f64 = 0.0;
    let mut dIbd4_dVb: f64 = 0.0;
    let mut dIbd4_dVd: f64 = 0.0;
    let mut dIbd4_dT: f64 = 0.0;
    let mut ExpVbs1: f64 = 0.0;
    let mut dExpVbs1_dVb: f64 = 0.0;
    let mut dExpVbs1_dT: f64 = 0.0;
    let mut ExpVbs2: f64 = 0.0;
    let mut dExpVbs2_dVb: f64 = 0.0;
    let mut dExpVbs2_dT: f64 = 0.0;
    let mut ExpVbs4: f64 = 0.0;
    let mut dExpVbs4_dVb: f64 = 0.0;
    let mut dExpVbs4_dT: f64 = 0.0;
    let mut ExpVbd1: f64 = 0.0;
    let mut dExpVbd1_dVb: f64 = 0.0;
    let mut dExpVbd1_dT: f64 = 0.0;
    let mut ExpVbd2: f64 = 0.0;
    let mut dExpVbd2_dVb: f64 = 0.0;
    let mut dExpVbd2_dT: f64 = 0.0;
    let mut ExpVbd4: f64 = 0.0;
    let mut dExpVbd4_dVb: f64 = 0.0;
    let mut dExpVbd4_dT: f64 = 0.0;
    let mut WTsi: f64 = 0.0;
    let mut NVtm1: f64 = 0.0;
    let mut NVtm2: f64 = 0.0;
    let mut Ic: f64 = 0.0;
    let mut dIc_dVb: f64 = 0.0;
    let mut dIc_dVd: f64 = 0.0;
    let mut Ibs: f64 = 0.0;
    let mut dIbs_dVb: f64 = 0.0;
    let mut dIbs_dVd: f64 = 0.0;
    let mut Ibd: f64 = 0.0;
    let mut dIbd_dVb: f64 = 0.0;
    let mut Denomi: f64 = 0.0;
    let mut dDenomi_dVg: f64 = 0.0;
    let mut dDenomi_dVd: f64 = 0.0;
    let mut dDenomi_dVb: f64 = 0.0;
    let mut dDenomi_dT: f64 = 0.0;
    let mut Qsub0: f64 = 0.0;
    let mut dQsub0_dVg: f64 = 0.0;
    let mut dQsub0_dVb: f64 = 0.0;
    let mut dQsub0_dVd: f64 = 0.0;
    let mut Qac0: f64 = 0.0;
    let mut dQac0_dVb: f64 = 0.0;
    let mut dQac0_dVd: f64 = 0.0;
    let mut Qdep0: f64 = 0.0;
    let mut dQdep0_dVb: f64 = 0.0;
    let mut Qe1: f64 = 0.0;
    let mut dQe1_dVb: f64 = 0.0;
    let mut dQe1_dVe: f64 = 0.0;
    let mut dQe1_dT: f64 = 0.0;
    let mut Ce1b: f64 = 0.0;
    let mut Ce1e: f64 = 0.0;
    let mut Ce1T: f64 = 0.0;
    let mut dQac0_dVrg: f64 = 0.0;
    let mut dQsub0_dVrg: f64 = 0.0;
    let mut vbi: f64 = 0.0;
    let mut vfbb: f64 = 0.0;
    let mut phi: f64 = 0.0;
    let mut sqrtPhi: f64 = 0.0;
    let mut Xdep0: f64 = 0.0;
    let mut jbjt: f64 = 0.0;
    let mut jdif: f64 = 0.0;
    let mut jrec: f64 = 0.0;
    let mut jtun: f64 = 0.0;
    let mut u0temp: f64 = 0.0;
    let mut vsattemp: f64 = 0.0;
    let mut rds0: f64 = 0.0;
    let mut ua: f64 = 0.0;
    let mut ub: f64 = 0.0;
    let mut uc: f64 = 0.0;
    let mut dvbi_dT: f64 = 0.0;
    let mut dvfbb_dT: f64 = 0.0;
    let mut djbjt_dT: f64 = 0.0;
    let mut djdif_dT: f64 = 0.0;
    let mut djrec_dT: f64 = 0.0;
    let mut djtun_dT: f64 = 0.0;
    let mut du0temp_dT: f64 = 0.0;
    let mut dvsattemp_dT: f64 = 0.0;
    let mut drds0_dT: f64 = 0.0;
    let mut dua_dT: f64 = 0.0;
    let mut dub_dT: f64 = 0.0;
    let mut duc_dT: f64 = 0.0;
    let mut dni_dT: f64 = 0.0;
    let mut dVtm_dT: f64 = 0.0;
    let mut dVfbeff_dT: f64 = 0.0;
    let mut dQac0_dT: f64 = 0.0;
    let mut dQsub0_dT: f64 = 0.0;
    let mut CbT: f64 = 0.0;
    let mut CsT: f64 = 0.0;
    let mut CgT: f64 = 0.0;
    let mut CeT: f64 = 0.0;
    let mut Vbsh: f64 = 0.0;
    let mut dVbsh_dVb: f64 = 0.0;
    let mut sqrtPhisExt: f64 = 0.0;
    let mut dsqrtPhisExt_dVb: f64 = 0.0;
    let mut T13: f64 = 0.0;
    let mut T14: f64 = 0.0;
    let mut dT11_dVb: f64 = 0.0;
    let mut dT13_dVb: f64 = 0.0;
    let mut dT14_dVb: f64 = 0.0;
    let mut dVgst_dVd: f64 = 0.0;
    let mut Vdsatii0: f64 = 0.0;
    let mut dVdsatii0_dT: f64 = 0.0;
    let mut VgsStep: f64 = 0.0;
    let mut dVgsStep_dT: f64 = 0.0;
    let mut Ratio: f64 = 0.0;
    let mut dRatio_dVg: f64 = 0.0;
    let mut dRatio_dVb: f64 = 0.0;
    let mut dRatio_dVd: f64 = 0.0;
    let mut dRatio_dT: f64 = 0.0;
    let mut dTempRatio_dT: f64 = 0.0;
    let mut Vdiff: f64 = 0.0;
    let mut dVdiff_dVg: f64 = 0.0;
    let mut dVdiff_dVb: f64 = 0.0;
    let mut dVdiff_dVd: f64 = 0.0;
    let mut dVdiff_dT: f64 = 0.0;
    let mut dNVtm1_dT: f64 = 0.0;
    let mut dNVtm2_dT: f64 = 0.0;
    let mut NVtmf: f64 = 0.0;
    let mut NVtmr: f64 = 0.0;
    let mut dNVtmf_dT: f64 = 0.0;
    let mut dNVtmr_dT: f64 = 0.0;
    let mut TempRatioMinus1: f64 = 0.0;
    let mut Ahli: f64 = 0.0;
    let mut dAhli_dT: f64 = 0.0;
    let mut WsTsi: f64 = 0.0;
    let mut WdTsi: f64 = 0.0;
    let mut dPhiBSWG_dT: f64 = 0.0;
    let mut dcjsbs_dT: f64 = 0.0;
    let mut darg_dT: f64 = 0.0;
    let mut ddT3_dVb_dT: f64 = 0.0;
    let mut dT7_dT: f64 = 0.0;
    let mut dT0_dT7: f64 = 0.0;
    let mut dT1_dT7: f64 = 0.0;
    let mut dT2_dT7: f64 = 0.0;
    let mut CoxWLb: f64 = 0.0;
    let mut CoxWLcenb: f64 = 0.0;
    let mut ExpVbsNVtm: f64 = 0.0;
    let mut dExpVbsNVtm_dVb: f64 = 0.0;
    let mut dExpVbsNVtm_dT: f64 = 0.0;
    let mut ExpVbdNVtm: f64 = 0.0;
    let mut dExpVbdNVtm_dVb: f64 = 0.0;
    let mut dExpVbdNVtm_dVd: f64 = 0.0;
    let mut dExpVbdNVtm_dT: f64 = 0.0;
    let mut Ien: f64 = 0.0;
    let mut dIen_dT: f64 = 0.0;
    let mut Iendif: f64 = 0.0;
    let mut dIendif_dT: f64 = 0.0;
    let mut Ibsdif: f64 = 0.0;
    let mut dIbsdif_dVb: f64 = 0.0;
    let mut dIbsdif_dT: f64 = 0.0;
    let mut Ibddif: f64 = 0.0;
    let mut dIbddif_dVb: f64 = 0.0;
    let mut dIbddif_dVd: f64 = 0.0;
    let mut dIbddif_dT: f64 = 0.0;
    let mut Ehlis: f64 = 0.0;
    let mut dEhlis_dVb: f64 = 0.0;
    let mut dEhlis_dT: f64 = 0.0;
    let mut EhlisFactor: f64 = 0.0;
    let mut dEhlisFactor_dVb: f64 = 0.0;
    let mut dEhlisFactor_dT: f64 = 0.0;
    let mut Ehlid: f64 = 0.0;
    let mut dEhlid_dVb: f64 = 0.0;
    let mut dEhlid_dVd: f64 = 0.0;
    let mut dEhlid_dT: f64 = 0.0;
    let mut EhlidFactor: f64 = 0.0;
    let mut dEhlidFactor_dVb: f64 = 0.0;
    let mut dEhlidFactor_dVd: f64 = 0.0;
    let mut dEhlidFactor_dT: f64 = 0.0;
    let mut E2ndFactor: f64 = 0.0;
    let mut dE2ndFactor_dVb: f64 = 0.0;
    let mut dE2ndFactor_dVd: f64 = 0.0;
    let mut dE2ndFactor_dT: f64 = 0.0;
    let mut dT10_dT: f64 = 0.0;
    let mut dT11_dT: f64 = 0.0;
    let mut DioMax: f64 = 0.0;
    let mut cjdbs: f64 = 0.0;
    let mut dcjdbs_dT: f64 = 0.0;
    let mut wdios: f64 = 0.0;
    let mut wdiod: f64 = 0.0;
    let mut wdiosCV: f64 = 0.0;
    let mut wdiodCV: f64 = 0.0;
    let mut Cox: f64 = 0.0;
    let mut Tox: f64 = 0.0;
    let mut Tcen: f64 = 0.0;
    let mut dTcen_dVg: f64 = 0.0;
    let mut dTcen_dVb: f64 = 0.0;
    let mut LINK: f64 = 0.0;
    let mut Ccen: f64 = 0.0;
    let mut Coxeff: f64 = 0.0;
    let mut dCoxeff_dVg: f64 = 0.0;
    let mut dCoxeff_dVb: f64 = 0.0;
    let mut CoxWLcen: f64 = 0.0;
    let mut QovCox: f64 = 0.0;
    let mut dQac0_dVg: f64 = 0.0;
    let mut DeltaPhi: f64 = 0.0;
    let mut dDeltaPhi_dVg: f64 = 0.0;
    let mut dDeltaPhi_dVd: f64 = 0.0;
    let mut dDeltaPhi_dVb: f64 = 0.0;
    let mut dTcen_dVd: f64 = 0.0;
    let mut dTcen_dT: f64 = 0.0;
    let mut dCoxeff_dVd: f64 = 0.0;
    let mut dCoxeff_dT: f64 = 0.0;
    let mut dCoxWLcenb_dT: f64 = 0.0;
    let mut qinoi: f64 = 0.0;
    let mut qbulk: f64 = 0.0;
    let mut T3zb: f64 = 0.0;
    let mut lt1zb: f64 = 0.0;
    let mut ltwzb: f64 = 0.0;
    let mut Theta0zb: f64 = 0.0;
    let mut Delt_vthzb: f64 = 0.0;
    let mut dDelt_vthzb_dT: f64 = 0.0;
    let mut DeltVthwzb: f64 = 0.0;
    let mut dDeltVthwzb_dT: f64 = 0.0;
    let mut DeltVthtempzb: f64 = 0.0;
    let mut dDeltVthtempzb_dT: f64 = 0.0;
    let mut Vthzb: f64 = 0.0;
    let mut dVthzb_dT: f64 = 0.0;
    let mut Vfbzb: f64 = 0.0;
    let mut dVfbzb_dT: f64 = 0.0;
    let mut noff: f64 = 0.0;
    let mut dnoff_dVd: f64 = 0.0;
    let mut dnoff_dVb: f64 = 0.0;
    let mut vgmb: f64 = 0.0;
    let mut geltd: f64 = 0.0;
    let mut gcrg: f64 = 0.0;
    let mut gcrgg: f64 = 0.0;
    let mut gcrgd: f64 = 0.0;
    let mut gcrgs: f64 = 0.0;
    let mut gcrgb: f64 = 0.0;
    let mut ceqgcrg: f64 = 0.0;
    let mut vges: f64 = 0.0;
    let mut vgms: f64 = 0.0;
    let mut vgedo: f64 = 0.0;
    let mut vgmdo: f64 = 0.0;
    let mut vged: f64 = 0.0;
    let mut vgmd: f64 = 0.0;
    let mut delvged: f64 = 0.0;
    let mut delvgmd: f64 = 0.0;
    let mut delvges: f64 = 0.0;
    let mut delvgms: f64 = 0.0;
    let mut vgme: f64 = 0.0;
    let mut gcgmgmb: f64 = 0.0;
    let mut gcgmdb: f64 = 0.0;
    let mut gcgmsb: f64 = 0.0;
    let mut gcdgmb: f64 = 0.0;
    let mut gcsgmb: f64 = 0.0;
    let mut gcgmeb: f64 = 0.0;
    let mut gcegmb: f64 = 0.0;
    let mut qgme: f64 = 0.0;
    let mut qgmid: f64 = 0.0;
    let mut ceqqgmid: f64 = 0.0;
    let mut gcgbb: f64 = 0.0;
    let mut vgge: f64 = 0.0;
    let mut vggm: f64 = 0.0;
    let mut wdiosCV_NoSwap: f64 = 0.0;
    let mut wdiodCV_NoSwap: f64 = 0.0;
    let mut Igc: f64 = 0.0;
    let mut dIgc_dVg: f64 = 0.0;
    let mut dIgc_dVd: f64 = 0.0;
    let mut dIgc_dVb: f64 = 0.0;
    let mut Igs: f64 = 0.0;
    let mut dIgs_dVg: f64 = 0.0;
    let mut dIgs_dVs: f64 = 0.0;
    let mut Igd: f64 = 0.0;
    let mut dIgd_dVg: f64 = 0.0;
    let mut dIgd_dVd: f64 = 0.0;
    let mut Igcs: f64 = 0.0;
    let mut dIgcs_dVg: f64 = 0.0;
    let mut dIgcs_dVd: f64 = 0.0;
    let mut dIgcs_dVb: f64 = 0.0;
    let mut Igcd: f64 = 0.0;
    let mut dIgcd_dVg: f64 = 0.0;
    let mut dIgcd_dVd: f64 = 0.0;
    let mut dIgcd_dVb: f64 = 0.0;
    let mut vgs_eff: f64 = 0.0;
    let mut dvgs_eff_dvg: f64 = 0.0;
    let mut vgd_eff: f64 = 0.0;
    let mut dvgd_eff_dvg: f64 = 0.0;
    let mut VxNVt: f64 = 0.0;
    let mut ExpVxNVt: f64 = 0.0;
    let mut gIstotg: f64 = 0.0;
    let mut gIstotd: f64 = 0.0;
    let mut gIstotb: f64 = 0.0;
    let mut gIstots: f64 = 0.0;
    let mut Istoteq: f64 = 0.0;
    let mut gIdtotg: f64 = 0.0;
    let mut gIdtotd: f64 = 0.0;
    let mut gIdtotb: f64 = 0.0;
    let mut gIdtots: f64 = 0.0;
    let mut Idtoteq: f64 = 0.0;
    let mut gIgtotg: f64 = 0.0;
    let mut gIgtotd: f64 = 0.0;
    let mut gIgtotb: f64 = 0.0;
    let mut gIgtots: f64 = 0.0;
    let mut Igtoteq: f64 = 0.0;
    let mut Vbsitf: f64 = 0.0;
    let mut dVbsitf_dVg: f64 = 0.0;
    let mut dVbsitf_dVd: f64 = 0.0;
    let mut dVbsitf_dVb: f64 = 0.0;
    let mut dVbsitf_dVe: f64 = 0.0;
    let mut dVbsitf_dT: f64 = 0.0;
    let mut dIgb1_dVe: f64 = 0.0;
    let mut gige: f64 = 0.0;
    let mut Giie: f64 = 0.0;
    let mut dT0_dVe: f64 = 0.0;
    let mut dRatio_dVe: f64 = 0.0;
    let mut dVdiff_dVe: f64 = 0.0;
    let mut dT1_dVe: f64 = 0.0;
    let mut dT5_dVe: f64 = 0.0;
    let mut dIgb_dVe: f64 = 0.0;
    let mut dVox_dVe: f64 = 0.0;
    let mut dVoxdepinv_dVe: f64 = 0.0;
    let mut dVaux_dVe: f64 = 0.0;
    let mut Gme: f64 = 0.0;
    let mut gTte: f64 = 0.0;
    let mut gbbe: f64 = 0.0;
    let mut gddpe: f64 = 0.0;
    let mut gsspe: f64 = 0.0;
    let mut Vbsdio: f64 = 0.0;
    let mut dVbsdio_dVg: f64 = 0.0;
    let mut dVbsdio_dVd: f64 = 0.0;
    let mut dVbsdio_dVe: f64 = 0.0;
    let mut dVbsdio_dVb: f64 = 0.0;
    let mut dVbsdio_dT: f64 = 0.0;
    let mut Vbs0: f64 = 0.0;
    let mut dVbs0_dVg: f64 = 0.0;
    let mut dVbs0_dVd: f64 = 0.0;
    let mut dVbs0_dVb: f64 = 0.0;
    let mut dVbs0_dVe: f64 = 0.0;
    let mut dVbs0_dT: f64 = 0.0;
    let mut Vbs0mos: f64 = 0.0;
    let mut dVbs0mos_dVe: f64 = 0.0;
    let mut dVbs0mos_dT: f64 = 0.0;
    let mut Vbsmos: f64 = 0.0;
    let mut dVbsmos_dVg: f64 = 0.0;
    let mut dVbsmos_dVd: f64 = 0.0;
    let mut dVbsmos_dVb: f64 = 0.0;
    let mut dVbsmos_dVe: f64 = 0.0;
    let mut dVbsmos_dT: f64 = 0.0;
    let mut PhiON: f64 = 0.0;
    let mut dPhiON_dVg: f64 = 0.0;
    let mut dPhiON_dVd: f64 = 0.0;
    let mut dPhiON_dVb: f64 = 0.0;
    let mut dPhiON_dVe: f64 = 0.0;
    let mut dPhiON_dT: f64 = 0.0;
    let mut PhiFD: f64 = 0.0;
    let mut dPhiFD_dVg: f64 = 0.0;
    let mut dPhiFD_dVd: f64 = 0.0;
    let mut dPhiFD_dVb: f64 = 0.0;
    let mut dPhiFD_dVe: f64 = 0.0;
    let mut dPhiFD_dT: f64 = 0.0;
    let mut Vbs0t: f64 = 0.0;
    let mut dVbs0t_dVg: f64 = 0.0;
    let mut dVbs0t_dVd: f64 = 0.0;
    let mut dVbs0t_dVb: f64 = 0.0;
    let mut dVbs0t_dVe: f64 = 0.0;
    let mut dVbs0t_dT: f64 = 0.0;
    let mut VthFD: f64 = 0.0;
    let mut dVthFD_dVd: f64 = 0.0;
    let mut dVthFD_dVb: f64 = 0.0;
    let mut dVthFD_dVe: f64 = 0.0;
    let mut dVthFD_dT: f64 = 0.0;
    let mut VtgsFD: f64 = 0.0;
    let mut ExpVtgsFD: f64 = 0.0;
    let mut VgstFD: f64 = 0.0;
    let mut ExpVgstFD: f64 = 0.0;
    let mut VtgseffFD: f64 = 0.0;
    let mut dVtgseffFD_dVd: f64 = 0.0;
    let mut dVtgseffFD_dVg: f64 = 0.0;
    let mut dVtgseffFD_dVe: f64 = 0.0;
    let mut dVtgseffFD_dT: f64 = 0.0;
    let mut VgsteffFD: f64 = 0.0;
    let mut dVgsteffFD_dVd: f64 = 0.0;
    let mut dVgsteffFD_dVg: f64 = 0.0;
    let mut dVgsteffFD_dVe: f64 = 0.0;
    let mut dVgsteffFD_dT: f64 = 0.0;
    let mut dT2_dVe: f64 = 0.0;
    let mut dVbsh_dVg: f64 = 0.0;
    let mut dVbsh_dVd: f64 = 0.0;
    let mut dVbsh_dVe: f64 = 0.0;
    let mut dVbsh_dT: f64 = 0.0;
    let mut dVgsteff_dVe: f64 = 0.0;
    let mut dVbseff_dVg: f64 = 0.0;
    let mut dVbseff_dVd: f64 = 0.0;
    let mut dVbseff_dVe: f64 = 0.0;
    let mut dVbseff_dT: f64 = 0.0;
    let mut Vgb: f64 = 0.0;
    let mut dVgb_dVg: f64 = 0.0;
    let mut dVgb_dVb: f64 = 0.0;
    let mut Vox: f64 = 0.0;
    let mut dVox_dVg: f64 = 0.0;
    let mut dVox_dVd: f64 = 0.0;
    let mut dVox_dVb: f64 = 0.0;
    let mut OxideRatio: f64 = 0.0;
    let mut Vaux: f64 = 0.0;
    let mut dVaux_dVg: f64 = 0.0;
    let mut dVaux_dVd: f64 = 0.0;
    let mut dVaux_dVb: f64 = 0.0;
    let mut Igb: f64 = 0.0;
    let mut dIgb_dVg: f64 = 0.0;
    let mut dIgb_dVd: f64 = 0.0;
    let mut dIgb_dVb: f64 = 0.0;
    let mut ceqgate: f64 = 0.0;
    let mut dT0_dVox: f64 = 0.0;
    let mut Voxeff: f64 = 0.0;
    let mut dVoxeff_dVox: f64 = 0.0;
    let mut dVox_dT: f64 = 0.0;
    let mut dVaux_dT: f64 = 0.0;
    let mut dIgb_dT: f64 = 0.0;
    let mut Voxacc: f64 = 0.0;
    let mut dVoxacc_dVg: f64 = 0.0;
    let mut dVoxacc_dVd: f64 = 0.0;
    let mut dVoxacc_dVb: f64 = 0.0;
    let mut dVoxacc_dT: f64 = 0.0;
    let mut Voxdepinv: f64 = 0.0;
    let mut dVoxdepinv_dVg: f64 = 0.0;
    let mut dVoxdepinv_dVb: f64 = 0.0;
    let mut dVoxdepinv_dVd: f64 = 0.0;
    let mut dVoxdepinv_dT: f64 = 0.0;
    let mut Igb1: f64 = 0.0;
    let mut dIgb1_dVg: f64 = 0.0;
    let mut dIgb1_dVd: f64 = 0.0;
    let mut dIgb1_dVb: f64 = 0.0;
    let mut dIgb1_dT: f64 = 0.0;
    let mut Igb2: f64 = 0.0;
    let mut dIgb2_dVg: f64 = 0.0;
    let mut dIgb2_dVd: f64 = 0.0;
    let mut dIgb2_dVb: f64 = 0.0;
    let mut dIgb2_dT: f64 = 0.0;
    let mut gigs: f64 = 0.0;
    let mut gigd: f64 = 0.0;
    let mut gigb: f64 = 0.0;
    let mut gigg: f64 = 0.0;
    let mut gigT: f64 = 0.0;

    let ag0v = ck.integ.map(|i| i.ag[0]).unwrap_or(0.0);
    let x = ck.x;
    let ty = model.r#type;
    Check = 0.0;
    ByPass = 0.0;
    selfheat = if model.shMod == 1.0 && here.rth0 != 0.0 {
        1.0
    } else {
        0.0
    };

    if ck.init == InitMode::Junction && here.off == 0.0 {
        vds = ty * here.icVDS;
        vgs = ty * here.icVGS;
        ves = ty * here.icVES;
        vbs = ty * here.icVBS;
        vps = ty * here.icVPS;

        vg = 0.0;
        vd = 0.0;
        vs = 0.0;
        vp = 0.0;
        ve = 0.0;

        // v3.1 wanh added for RF
        vges = vgs;
        vgms = vgs;
        vgge = 0.0;
        vggm = 0.0;

        delTemp = 0.0;
        here.phi = pParam.phi;

        if vds == 0.0 && vgs == 0.0 && vbs == 0.0 && !ck.uic {
            vbs = 0.0;
            vgs = ty * 0.1 + pParam.vth0;
            vds = 0.0;
            ves = 0.0;
            vps = 0.0;
            vges = vgs;
            vgms = vgs;
        }
    } else if ck.init == InitMode::Junction && here.off != 0.0 {
        delTemp = 0.0;
        vps = 0.0;
        vbs = 0.0;
        vgs = 0.0;
        vds = 0.0;
        ves = 0.0;
        vg = 0.0;
        vd = 0.0;
        vs = 0.0;
        vp = 0.0;
        ve = 0.0;
        vgge = 0.0;
        vggm = 0.0;
        vges = 0.0;
        vgms = 0.0;
    } else {
        let s0 = &ck.st.s[0];
        vg = B3SOIlimit(x[here.gNode], s0[here.vg], 3.0, &mut Check);
        vd = B3SOIlimit(x[here.dNodePrime], s0[here.vd], 3.0, &mut Check);
        vs = B3SOIlimit(x[here.sNodePrime], s0[here.vs], 3.0, &mut Check);
        vp = B3SOIlimit(x[here.pNode], s0[here.vp], 3.0, &mut Check);
        ve = B3SOIlimit(x[here.eNode], s0[here.ve], 3.0, &mut Check);
        // v3.1 wanh added for RF
        vgge = B3SOIlimit(x[here.gNodeExt], s0[here.vgge], 3.0, &mut Check);
        vggm = B3SOIlimit(x[here.gNodeMid], s0[here.vggm], 3.0, &mut Check);

        delTemp = x[here.tempNode];

        vbs = ty * (x[here.bNode] - x[here.sNodePrime]);

        vps = ty * (vp - vs);
        vgs = ty * (vg - vs);
        ves = ty * (ve - vs);
        vds = ty * (vd - vs);

        // v3.1 wanh added for RF
        vges = ty * (vgge - vs);
        vgms = ty * (vggm - vs);

        vbd = vbs - vds;
        vgd = vgs - vds;
        ved = ves - vds;
        vgdo = s0[here.vgs] - s0[here.vds];
        vedo = s0[here.ves] - s0[here.vds];

        // v3.1 wanh added for RF
        vgedo = s0[here.vges] - s0[here.vds];
        vgmdo = s0[here.vgms] - s0[here.vds];
        vged = vges - vds;
        vgmd = vgms - vds;
        delvged = vged - vgedo;
        delvgmd = vgmd - vgmdo;

        delvbs = vbs - s0[here.vbs];
        delvbd = vbd - s0[here.vbd];
        delvgs = vgs - s0[here.vgs];
        delves = ves - s0[here.ves];
        delvps = vps - s0[here.vps];
        deldelTemp = delTemp - s0[here.deltemp];
        delvds = vds - s0[here.vds];
        delvgd = vgd - vgdo;
        delved = ved - vedo;

        // v3.1 wanh added for RF
        delvges = vges - s0[here.vges];
        delvgms = vgms - s0[here.vgms];

        if here.mode >= 0.0 {
            cdhat = here.cd
                + (here.gm - here.gjdg) * delvgs
                + (here.gds - here.gjdd) * delvds
                + (here.gmbs - here.gjdb) * delvbs
                + (here.gme - here.gjde) * delves
                + (here.gmT - here.gjdT) * deldelTemp; // v3.0
        } else {
            cdhat = here.cd + (here.gm - here.gjdg) * delvgd - (here.gds - here.gjdd) * delvds
                + (here.gmbs - here.gjdb) * delvbd
                + (here.gme - here.gjde) * delved
                + (here.gmT - here.gjdT) * deldelTemp; // v3.0
        }
        cbhat = here.cb
            + here.gbgs * delvgs
            + here.gbbs * delvbs
            + here.gbds * delvds
            + here.gbes * delves
            + here.gbps * delvps
            + here.gbT * deldelTemp; // v3.0

        // (device bypass is not included)
        von = here.von;

        if s0[here.vds] >= 0.0 {
            T0 = s0[here.vbs];

            // v3.1 wanh added for RF
            if here.rgateMod == 3.0 {
                vged = vges - vds;
                vgmd = vgms - vds;
            } else if here.rgateMod == 1.0 || here.rgateMod == 2.0 {
                vged = vges - vds;
            }
        } else {
            T0 = s0[here.vbd];

            // added for RF by wanh on 09/23/02
            if here.rgateMod == 3.0 {
                vges = vged + vds;
                vgms = vgmd + vds;
            }
            if here.rgateMod == 1.0 || here.rgateMod == 2.0 {
                vges = vged + vds;
            }
        }

        if vds >= 0.0 {
            vbs = B3SOIlimit(vbs, T0, 0.2, &mut Check);
            vbd = vbs - vds;
            vb = ty * vbs + vs;
        } else {
            vbd = B3SOIlimit(vbd, T0, 0.2, &mut Check);
            vbs = vbd + vds;
            vb = ty * vbs + vd;
        }

        delTemp = B3SOIlimit(delTemp, s0[here.deltemp], 5.0, &mut Check);
    }

    // Calculate temperature dependent values for self-heating effect

    // Calculate temperature dependent values for self-heating effect
    Temp = delTemp + (ck.p.temp + CONSTCtoK);
    dTempRatio_dT = 1.0 / model.tnom;
    TempRatio = Temp * dTempRatio_dT;

    if truth(selfheat) {
        Vtm = KboQ * Temp;

        T0 = 1108.0 + Temp;
        T5 = Temp * Temp;
        Eg = 1.16 - 7.02e-4 * T5 / T0;
        T1 = ((7.02e-4 * T5) - T0 * (14.04e-4 * Temp)) / T0 / T0;
        // T1 = dEg / dT

        T2 = 1.9230584e-4;
        // T2 = 1 / 300.15^(3/2)
        T5 = sqrt(Temp);
        T3 = 1.45e10 * Temp * T5 * T2;
        T4 = exp(21.5565981 - Eg / (2.0 * Vtm));
        ni = T3 * T4;
        dni_dT = 2.175e10 * T2 * T5 * T4 + T3 * T4 * (-Vtm * T1 + Eg * KboQ) / (2.0 * Vtm * Vtm);

        T0 = log(1.0e20 * pParam.npeak / (ni * ni));
        vbi = Vtm * T0;
        dvbi_dT = KboQ * T0 + Vtm * (-2.0 * dni_dT / ni);

        if pParam.nsub > 0.0 {
            T0 = log(pParam.npeak / pParam.nsub);
            vfbb = -model.r#type * Vtm * T0;
            dvfbb_dT = -model.r#type * KboQ * T0;
        } else {
            T0 = log(-pParam.npeak * pParam.nsub / ni / ni);
            vfbb = -model.r#type * Vtm * T0;
            dvfbb_dT = -model.r#type * (KboQ * T0 - Vtm * 2.0 * dni_dT / ni);
        }

        // phi = 2.0 * Vtm * log(pParam->B3SOInpeak / ni);
        phi = here.phi;
        sqrtPhi = sqrt(phi);
        Xdep0 = sqrt(2.0 * EPSSI / (Charge_q * pParam.npeak * 1.0e6)) * sqrtPhi;
        // Save the values below for phi calculation in B3SOIaccept()
        here.vtm = Vtm;
        here.ni = ni;

        T3 = TempRatio - 1.0;
        T8 = 1.0 / model.tnom;
        T4 = Eg300 / Vtm * T3;
        dT4_dT = Eg300 / Vtm / Vtm * (Vtm * T8 - T3 * KboQ);

        T7 = pParam.xbjt * T4 / pParam.ndiode;
        dT7_dT = pParam.xbjt * dT4_dT / pParam.ndiode;
        (T0, dT0_dT7) = DEXP(T7);
        dT0_dT = dT0_dT7 * dT7_dT;
        if pParam.xbjt == pParam.xdif {
            T1 = T0;
            dT1_dT = dT0_dT;
        } else {
            T7 = pParam.xdif * T4 / pParam.ndiode;
            dT7_dT = pParam.xdif * dT4_dT / pParam.ndiode;
            (T1, dT1_dT7) = DEXP(T7);
            dT1_dT = dT1_dT7 * dT7_dT;
        }

        T7 = pParam.xrec * T4 / pParam.nrecf0;
        dT7_dT = pParam.xrec * dT4_dT / pParam.nrecf0;
        (T2, dT2_dT7) = DEXP(T7);
        dT2_dT = dT2_dT7 * dT7_dT;
        // high level injection
        Ahli = pParam.ahli * T0;
        dAhli_dT = pParam.ahli * dT0_dT;
        jbjt = pParam.isbjt * T0;
        jdif = pParam.isdif * T1;
        jrec = pParam.isrec * T2;
        djbjt_dT = pParam.isbjt * dT0_dT;
        djdif_dT = pParam.isdif * dT1_dT;
        djrec_dT = pParam.isrec * dT2_dT;
        T7 = pParam.xtun * T3;
        dT7_dT = pParam.xtun * T8;
        (T0, dT0_dT7) = DEXP(T7);
        dT0_dT = dT0_dT7 * dT7_dT;
        jtun = pParam.istun * T0;
        djtun_dT = pParam.istun * dT0_dT;

        u0temp = pParam.u0 * pow(TempRatio, pParam.ute);
        du0temp_dT = pParam.u0 * pParam.ute * pow(TempRatio, pParam.ute - 1.0) * T8;

        vsattemp = pParam.vsat - pParam.at * T3;
        dvsattemp_dT = -pParam.at * T8;

        rds0 = (pParam.rdsw + pParam.prt * T3) / pParam.rds0denom;
        drds0_dT = pParam.prt / pParam.rds0denom * T8;

        ua = pParam.uatemp + pParam.ua1 * T3;
        ub = pParam.ubtemp + pParam.ub1 * T3;
        uc = pParam.uctemp + pParam.uc1 * T3;
        dua_dT = pParam.ua1 * T8;
        dub_dT = pParam.ub1 * T8;
        duc_dT = pParam.uc1 * T8;
    } else {
        vbi = pParam.vbi;
        vfbb = pParam.vfbb;
        phi = pParam.phi;
        sqrtPhi = pParam.sqrtPhi;
        Xdep0 = pParam.Xdep0;
        jbjt = pParam.jbjt;
        jdif = pParam.jdif;
        jrec = pParam.jrec;
        jtun = pParam.jtun;

        // v2.2.2 bug fix
        Ahli = pParam.ahli0;

        u0temp = pParam.u0temp;
        vsattemp = pParam.vsattemp;
        rds0 = pParam.rds0;
        ua = pParam.ua;
        ub = pParam.ub;
        uc = pParam.uc;
        djdif_dT = 0.0;
        djbjt_dT = djdif_dT;
        dvfbb_dT = djbjt_dT;
        dvbi_dT = dvfbb_dT;
        dni_dT = dvbi_dT;
        dvsattemp_dT = 0.0;
        du0temp_dT = dvsattemp_dT;
        djtun_dT = du0temp_dT;
        djrec_dT = djtun_dT;
        duc_dT = 0.0;
        dub_dT = duc_dT;
        dua_dT = dub_dT;
        drds0_dT = dua_dT;
        dAhli_dT = 0.0;
    }
    // TempRatio used for Vth and mobility
    if truth(selfheat) {
        TempRatioMinus1 = Temp / model.tnom - 1.0;
    } else {
        TempRatioMinus1 = (ck.p.temp + CONSTCtoK) / model.tnom - 1.0;
    }

    // determine DC current and derivatives
    vbd = vbs - vds;
    vgd = vgs - vds;
    vgb = vgs - vbs;
    ved = ves - vds;
    veb = ves - vbs;
    vge = vgs - ves;
    vpd = vps - vds;

    // v3.1 wanh added for RF
    vged = vges - vds;
    vgmd = vgms - vds;
    vgme = vgms - ves;
    // v3.1 wanh added for RF end
    vgmb = vgms - vbs;
    // v3.2 bug fix

    // v3.1 bug fix
    wdiosCV_NoSwap = pParam.wdiosCV;
    wdiodCV_NoSwap = pParam.wdiodCV;

    if vds >= 0.0 {
        // normal mode
        here.mode = 1.0;
        Vds = vds;
        Vgs = vgs;
        Vbs = vbs;
        Vbd = vbd;
        Ves = ves;
        Vps = vps;

        wdios = pParam.wdios;
        wdiod = pParam.wdiod;
        wdiosCV = pParam.wdiosCV;
        wdiodCV = pParam.wdiodCV;
    } else {
        // inverse mode
        here.mode = -1.0;
        Vds = -vds;
        Vgs = vgd;
        Vbs = vbd;
        Vbd = vbs;
        Ves = ved;
        Vps = vpd;

        wdios = pParam.wdiod;
        wdiod = pParam.wdios;
        wdiosCV = pParam.wdiodCV;
        wdiodCV = pParam.wdiosCV;
    }

    Vesfb = Ves - vfbb;
    Cbox = model.cbox;
    K1 = pParam.k1eff;

    // the small-signal capacitances are needed at every operating point
    // (.ac follows the last load); with ag0 = 0 the charge terms vanish in DC
    ChargeComputationNeeded = 1.0;

    if here.debugMod < 0.0 {
        ChargeComputationNeeded = 1.0;
    }

    // Poly Gate Si Depletion Effect
    T0 = pParam.vfb + phi;
    if pParam.ngate > 1.0e18 && pParam.ngate < 1.0e25 && Vgs > T0 {
        T1 = 1.0e6 * Charge_q * EPSSI * pParam.ngate / (model.cox * model.cox);
        T4 = sqrt(1.0 + 2.0 * (Vgs - T0) / T1);
        T2 = T1 * (T4 - 1.0);
        T3 = 0.5 * T2 * T2 / T1;
        // T3 = Vpoly
        T7 = 1.12 - T3 - 0.05;
        T6 = sqrt(T7 * T7 + 0.224);
        T5 = 1.12 - 0.5 * (T7 + T6);
        Vgs_eff = Vgs - T5;
        dVgs_eff_dVg = 1.0 - (0.5 - 0.5 / T4) * (1.0 + T7 / T6);
    } else {
        Vgs_eff = Vgs;
        dVgs_eff_dVg = 1.0;
    }

    Leff = pParam.leff;

    if truth(selfheat) {
        Vtm = KboQ * Temp;
        dVtm_dT = KboQ;
    } else {
        Vtm = model.vtm;
        dVtm_dT = 0.0;
    }

    V0 = vbi - phi;

    // begin of v3.0 block addition
    // B/S built-in potential lowering calculation
    if here.soiMod == 0.0 {
        Vbsmos = Vbs;
        dVbsmos_dVg = 0.0;
        dVbsmos_dVd = 0.0;
        dVbsmos_dVb = 1.0;
        dVbsmos_dVe = 0.0;
        if truth(selfheat) {
            dVbsmos_dT = 0.0;
        } else {
            dVbsmos_dT = 0.0;
        }

        Vbp = Vbs - Vps;
        dVbp_dVb = 1.0;
    } else {
        // prepare Vbs0 & Vbs0mos for VthFD calculation
        T0 = -model.dvbd1 * pParam.leff / pParam.litl;
        T1 = model.dvbd0 * (exp(0.5 * T0) + 2.0 * exp(T0));
        T2 = T1 * (vbi - phi);
        T3 = 0.5 * pParam.qsi / model.csi;
        // v3.2
        Vbs0t = phi - T3 + model.vbsa + T2;
        if truth(selfheat) {
            dVbs0t_dT = T1 * dvbi_dT;
        } else {
            dVbs0t_dT = 0.0;
        }

        T0 = 1.0 + model.csi / Cbox;
        T3 = -model.dk2b * pParam.leff / pParam.litl;
        T5 = model.k2b * (exp(0.5 * T3) + 2.0 * exp(T3));
        T1 = (model.k1b - T5) / T0;
        T2 = T1 * Vesfb;
        T4 = 1.0 / (1.0 + Cbox / model.csi);
        Vbs0 = T4 * Vbs0t + T2;
        dVbs0_dVe = T1;
        if truth(selfheat) {
            dVbs0_dT = T4 * dVbs0t_dT - T1 * dvfbb_dT;
        } else {
            dVbs0_dT = 0.0;
        }

        // zero field body potential cal.
        T1 = Vbs0t - Vbs0 - 0.005;
        T2 = sqrt(T1 * T1 + (2.5e-5));
        T3 = 0.5 * (T1 + T2);
        T4 = T3 * model.csi / pParam.qsi;
        // v3.2
        Vbs0mos = Vbs0 - 0.5 * T3 * T4;
        T5 = 0.5 * T4 * (1.0 + T1 / T2);
        dVbs0mos_dVe = dVbs0_dVe * (1.0 + T5);
        if truth(selfheat) {
            dVbs0mos_dT = dVbs0_dT * (1.0 + T5) - T5 * dVbs0t_dT;
        } else {
            dVbs0mos_dT = 0.0;
        }

        // set the upperbound of Vbs0mos to be phi for square root calc.
        T1 = phi - 0.02;
        T2 = T1 - Vbs0mos - 0.005;
        T3 = sqrt(T2 * T2 + 4.0 * 0.005);
        Vbs0mos = T1 - 0.5 * (T2 + T3);
        T4 = 0.5 * (1.0 + T2 / T3);
        dVbs0mos_dVe = T4 * dVbs0mos_dVe;
        if truth(selfheat) {
            dVbs0mos_dT = T4 * dVbs0mos_dT;
        } else {
            dVbs0mos_dT = 0.0;
        }

        // VthFD calculation
        Phis = phi - Vbs0mos;
        dPhis_dVb = -1.0;
        // w.r.t Vbs0mos
        sqrtPhis = sqrt(Phis);
        dsqrtPhis_dVb = -0.5 / sqrtPhis;
        Xdep = Xdep0 * sqrtPhis / sqrtPhi;
        dXdep_dVb = (Xdep0 / sqrtPhi) * dsqrtPhis_dVb;
        T3 = sqrt(Xdep);

        T0 = pParam.dvt2 * Vbs0mos;
        if T0 >= -0.5 {
            T1 = 1.0 + T0;
            T2 = pParam.dvt2;
        } else {
            T4 = 1.0 / (3.0 + 8.0 * T0);
            T1 = (1.0 + 3.0 * T0) * T4;
            T2 = pParam.dvt2 * T4 * T4;
        }
        lt1 = model.factor1 * T3 * T1;
        dlt1_dVb = model.factor1 * (0.5 / T3 * T1 * dXdep_dVb + T3 * T2);

        T0 = pParam.dvt2w * Vbs0mos;
        if T0 >= -0.5 {
            T1 = 1.0 + T0;
            T2 = pParam.dvt2w;
        } else {
            T4 = 1.0 / (3.0 + 8.0 * T0);
            T1 = (1.0 + 3.0 * T0) * T4;
            T2 = pParam.dvt2w * T4 * T4;
        }
        ltw = model.factor1 * T3 * T1;
        dltw_dVb = model.factor1 * (0.5 / T3 * T1 * dXdep_dVb + T3 * T2);

        T0 = -0.5 * pParam.dvt1 * Leff / lt1;
        if T0 > -EXPL_THRESHOLD {
            T1 = exp(T0);
            Theta0 = T1 * (1.0 + 2.0 * T1);
            dT1_dVb = -T0 / lt1 * T1 * dlt1_dVb;
            dTheta0_dVb = (1.0 + 4.0 * T1) * dT1_dVb;
        } else {
            T1 = MIN_EXPL;
            Theta0 = T1 * (1.0 + 2.0 * T1);
            dTheta0_dVb = 0.0;
        }

        here.thetavth = pParam.dvt0 * Theta0;
        Delt_vth = here.thetavth * V0;
        dDelt_vth_dVb = pParam.dvt0 * dTheta0_dVb * V0;
        if truth(selfheat) {
            dDelt_vth_dT = here.thetavth * dvbi_dT;
        } else {
            dDelt_vth_dT = 0.0;
        }

        T0 = -0.5 * pParam.dvt1w * pParam.weff * Leff / ltw;
        if T0 > -EXPL_THRESHOLD {
            T1 = exp(T0);
            T2 = T1 * (1.0 + 2.0 * T1);
            dT1_dVb = -T0 / ltw * T1 * dltw_dVb;
            dT2_dVb = (1.0 + 4.0 * T1) * dT1_dVb;
        } else {
            T1 = MIN_EXPL;
            T2 = T1 * (1.0 + 2.0 * T1);
            dT2_dVb = 0.0;
        }

        T0 = pParam.dvt0w * T2;
        DeltVthw = T0 * V0;
        dDeltVthw_dVb = pParam.dvt0w * dT2_dVb * V0;
        if truth(selfheat) {
            dDeltVthw_dT = T0 * dvbi_dT;
        } else {
            dDeltVthw_dT = 0.0;
        }

        T0 = sqrt(1.0 + pParam.nlx / Leff);
        T1 = (pParam.kt1 + pParam.kt1l / Leff + pParam.kt2 * Vbs0mos);
        DeltVthtemp = pParam.k1eff * (T0 - 1.0) * sqrtPhi + T1 * TempRatioMinus1;
        if truth(selfheat) {
            dDeltVthtemp_dT = T1 / model.tnom;
        } else {
            dDeltVthtemp_dT = 0.0;
        }

        tmp2 = model.tox * phi / (pParam.weff + pParam.w0);

        T3 = pParam.eta0 + pParam.etab * Vbs0mos;
        if T3 < 1.0e-4 {
            T9 = 1.0 / (3.0 - 2.0e4 * T3);
            T3 = (2.0e-4 - T3) * T9;
            T4 = T9 * T9 * pParam.etab;
            dT3_dVb = T4;
        } else {
            dT3_dVb = pParam.etab;
        }
        DIBL_Sft = T3 * pParam.theta0vb0 * Vds;
        dDIBL_Sft_dVd = pParam.theta0vb0 * T3;
        dDIBL_Sft_dVb = pParam.theta0vb0 * Vds * dT3_dVb;

        VthFD = model.r#type * pParam.vth0 + pParam.k1eff * (sqrtPhis - sqrtPhi)
            - pParam.k2 * Vbs0mos
            - Delt_vth
            - DeltVthw
            + (pParam.k3 + pParam.k3b * Vbs0mos) * tmp2
            + DeltVthtemp
            - DIBL_Sft;

        T6 = pParam.k3b * tmp2 - pParam.k2 + pParam.kt2 * TempRatioMinus1;
        dVthFD_dVb =
            pParam.k1eff * dsqrtPhis_dVb - dDelt_vth_dVb - dDeltVthw_dVb + T6 - dDIBL_Sft_dVb;
        // this is actually dVth_dVbs0mos
        dVthFD_dVe = dVthFD_dVb * dVbs0mos_dVe;
        dVthFD_dVd = -dDIBL_Sft_dVd;
        if truth(selfheat) {
            dVthFD_dT = dDeltVthtemp_dT - dDelt_vth_dT - dDeltVthw_dT + dVthFD_dVb * dVbs0mos_dT;
        } else {
            dVthFD_dT = 0.0;
        }

        // VtgseffFD calculation for PhiFD
        VtgsFD = VthFD - Vgs_eff;
        T10 = model.nofffd * Vtm;
        (ExpVtgsFD, T0) = DEXP((VtgsFD - model.vofffd) / T10);
        VtgseffFD = T10 * log(1.0 + ExpVtgsFD);
        T0 /= (1.0 + ExpVtgsFD);
        dVtgseffFD_dVd = T0 * dVthFD_dVd;
        dVtgseffFD_dVg = -T0 * dVgs_eff_dVg;
        dVtgseffFD_dVe = T0 * dVthFD_dVe;
        if truth(selfheat) {
            dVtgseffFD_dT = T0 * (dVthFD_dT - (VtgsFD - model.vofffd) / Temp) + VtgseffFD / Temp;
        } else {
            dVtgseffFD_dT = 0.0;
        }

        // surface potential modeling at strong inversion: PhiON
        VgstFD = Vgs_eff - VthFD;
        (ExpVgstFD, T0) = DEXP((VgstFD - model.vofffd) / T10);
        VgsteffFD = T10 * log(1.0 + ExpVgstFD);
        T0 /= (1.0 + ExpVgstFD);
        dVgsteffFD_dVd = -T0 * dVthFD_dVd;
        dVgsteffFD_dVg = T0 * dVgs_eff_dVg;
        dVgsteffFD_dVe = -T0 * dVthFD_dVe;
        if truth(selfheat) {
            dVgsteffFD_dT = T0 * (-dVthFD_dT - (VgstFD - model.vofffd) / Temp) + VgsteffFD / Temp;
        } else {
            dVgsteffFD_dT = 0.0;
        }

        T1 = model.moinFD * pParam.k1eff * Vtm * Vtm;
        if truth(selfheat) {
            dT1_dT = 2.0 * T1 / Temp;
        } else {
            dT1_dT = 0.0;
        }

        T2 = VgsteffFD + 2.0 * pParam.k1eff * sqrt(phi);
        dT2_dVg = dVgsteffFD_dVg;
        dT2_dVd = dVgsteffFD_dVd;
        dT2_dVe = dVgsteffFD_dVe;
        if truth(selfheat) {
            dT2_dT = dVgsteffFD_dT;
        } else {
            dT2_dT = 0.0;
        }

        T0 = 1.0 + VgsteffFD * T2 / T1;
        dT0_dVg = (VgsteffFD * dT2_dVg + T2 * dVgsteffFD_dVg) / T1;
        dT0_dVd = (VgsteffFD * dT2_dVd + T2 * dVgsteffFD_dVd) / T1;
        dT0_dVe = (VgsteffFD * dT2_dVe + T2 * dVgsteffFD_dVe) / T1;
        if truth(selfheat) {
            dT0_dT = (VgsteffFD * (dT2_dT - T2 / T1 * dT1_dT) + T2 * dVgsteffFD_dT) / T1;
        } else {
            dT0_dT = 0.0;
        }

        PhiON = phi + Vtm * log(T0);
        dPhiON_dVg = Vtm * dT0_dVg / T0;
        dPhiON_dVd = Vtm * dT0_dVd / T0;
        dPhiON_dVe = Vtm * dT0_dVe / T0;
        if truth(selfheat) {
            dPhiON_dT = Vtm * dT0_dT / T0 + (PhiON - phi) / Temp;
        } else {
            dPhiON_dT = 0.0;
        }

        // surface potential from subthreshold to inversion: PhiFD
        T0 = model.cox / (model.cox + 1.0 / (1.0 / model.csi + 1.0 / Cbox));
        PhiFD = PhiON - T0 * VtgseffFD;
        dPhiFD_dVg = dPhiON_dVg - T0 * dVtgseffFD_dVg;
        dPhiFD_dVd = dPhiON_dVd - T0 * dVtgseffFD_dVd;
        dPhiFD_dVe = dPhiON_dVe - T0 * dVtgseffFD_dVe;
        if truth(selfheat) {
            dPhiFD_dT = dPhiON_dT - T0 * dVtgseffFD_dT;
        } else {
            dPhiFD_dT = 0.0;
        }

        // built-in potential lowering: Vbs0
        T0 = -model.dvbd1 * pParam.leff / pParam.litl;
        T1 = model.dvbd0 * (exp(0.5 * T0) + 2.0 * exp(T0));
        T2 = T1 * (vbi - phi);
        T3 = 0.5 * pParam.qsi / model.csi;
        // v3.2
        Vbs0t = PhiFD - T3 + model.vbsa + T2;
        dVbs0t_dVg = dPhiFD_dVg;
        dVbs0t_dVd = dPhiFD_dVd;
        dVbs0t_dVe = dPhiFD_dVe;
        if truth(selfheat) {
            dVbs0t_dT = dPhiFD_dT + T1 * dvbi_dT;
        } else {
            dVbs0t_dT = 0.0;
        }

        T0 = 1.0 + model.csi / Cbox;
        T3 = -model.dk2b * pParam.leff / pParam.litl;
        T5 = model.k2b * (exp(0.5 * T3) + 2.0 * exp(T3));
        T1 = (model.k1b - T5) / T0;
        T2 = T1 * Vesfb;
        T0 = 1.0 / (1.0 + Cbox / model.csi);
        Vbs0 = T0 * Vbs0t + T2;
        dVbs0_dVg = T0 * dVbs0t_dVg;
        dVbs0_dVd = T0 * dVbs0t_dVd;
        dVbs0_dVe = T0 * dVbs0t_dVe + T1;
        if truth(selfheat) {
            dVbs0_dT = T0 * dVbs0t_dT - T1 * dvfbb_dT;
        } else {
            dVbs0_dT = 0.0;
        }

        // set lowerbound of Vbs (from SPICE) to Vbs0: Vbsitf (Vbs at back interface)
        if here.soiMod == 2.0 {
            Vbsitf = Vbs0 + OFF_Vbsitf;
            Vbs = Vbsitf;
            dVbsitf_dVg = dVbs0_dVg;
            dVbsitf_dVd = dVbs0_dVd;
            dVbsitf_dVe = dVbs0_dVe;
            dVbsitf_dVb = 0.0;
            if truth(selfheat) {
                dVbsitf_dT = dVbs0_dT;
            } else {
                dVbsitf_dT = 0.0;
            }
        } else {
            T1 = Vbs - (Vbs0 + OFF_Vbsitf) - 0.01;
            T2 = sqrt(T1 * T1 + 0.0001);
            T3 = 0.5 * (1.0 + T1 / T2);
            Vbsitf = (Vbs0 + OFF_Vbsitf) + 0.5 * (T1 + T2);
            dVbsitf_dVg = (1.0 - T3) * dVbs0_dVg;
            dVbsitf_dVd = (1.0 - T3) * dVbs0_dVd;
            dVbsitf_dVe = (1.0 - T3) * dVbs0_dVe;
            dVbsitf_dVb = T3;
            if truth(selfheat) {
                dVbsitf_dT = (1.0 - T3) * dVbs0_dT;
            } else {
                dVbsitf_dT = 0.0;
            }
        }

        // Based on Vbsitf, calculate zero-field body potential for MOS: Vbsmos
        T1 = Vbs0t - Vbsitf - 0.005;
        T2 = sqrt(T1 * T1 + (2.5e-5));
        T3 = 0.5 * (T1 + T2);
        T4 = T3 * model.csi / pParam.qsi;
        // v3.2
        Vbsmos = Vbsitf - 0.5 * T3 * T4;
        T5 = 0.5 * T4 * (1.0 + T1 / T2);
        dVbsmos_dVg = dVbsitf_dVg * (1.0 + T5) - T5 * dVbs0t_dVg;
        dVbsmos_dVd = dVbsitf_dVd * (1.0 + T5) - T5 * dVbs0t_dVd;
        dVbsmos_dVb = dVbsitf_dVb * (1.0 + T5);
        dVbsmos_dVe = dVbsitf_dVe * (1.0 + T5) - T5 * dVbs0t_dVe;
        if truth(selfheat) {
            dVbsmos_dT = dVbsitf_dT * (1.0 + T5) - T5 * dVbs0t_dT;
        } else {
            dVbsmos_dT = 0.0;
        }
        // Vbsmos should be used in MOS after some limiting (Vbseff)

        Vbp = Vbs - Vps;
        dVbp_dVb = 1.0;
    }
    // end of v3.0 block edition

    // v3.0 modification
    // T2 is Vbsmos limited above Vbsc=-5
    T0 = Vbsmos + 5.0 - 0.001;
    T1 = sqrt(T0 * T0 - 0.004 * (-5.0));
    T2 = (-5.0) + 0.5 * (T0 + T1);
    dT2_dVb = (0.5 * (1.0 + T0 / T1)) * dVbsmos_dVb;
    dT2_dVg = (0.5 * (1.0 + T0 / T1)) * dVbsmos_dVg;
    dT2_dVd = (0.5 * (1.0 + T0 / T1)) * dVbsmos_dVd;
    dT2_dVe = (0.5 * (1.0 + T0 / T1)) * dVbsmos_dVe;
    if truth(selfheat) {
        dT2_dT = (0.5 * (1.0 + T0 / T1)) * dVbsmos_dT;
    } else {
        dT2_dT = 0.0;
    }

    // Vbsh is T2 limited below 1.5
    T0 = 1.5;
    T1 = T0 - T2 - 0.002;
    T3 = sqrt(T1 * T1 + 0.008 * T0);
    Vbsh = T0 - 0.5 * (T1 + T3);
    dVbsh_dVb = 0.5 * (1.0 + T1 / T3) * dT2_dVb;
    dVbsh_dVg = 0.5 * (1.0 + T1 / T3) * dT2_dVg;
    dVbsh_dVd = 0.5 * (1.0 + T1 / T3) * dT2_dVd;
    dVbsh_dVe = 0.5 * (1.0 + T1 / T3) * dT2_dVe;
    if truth(selfheat) {
        dVbsh_dT = 0.5 * (1.0 + T1 / T3) * dT2_dT;
    } else {
        dVbsh_dT = 0.0;
    }

    // Vbseff is Vbsh limited to 0.95*phi
    T0 = 0.95 * phi;
    T1 = T0 - Vbsh - 0.002;
    T2 = sqrt(T1 * T1 + 0.008 * T0);
    Vbseff = T0 - 0.5 * (T1 + T2);
    dVbseff_dVb = 0.5 * (1.0 + T1 / T2) * dVbsh_dVb;
    dVbseff_dVg = 0.5 * (1.0 + T1 / T2) * dVbsh_dVg;
    dVbseff_dVd = 0.5 * (1.0 + T1 / T2) * dVbsh_dVd;
    dVbseff_dVe = 0.5 * (1.0 + T1 / T2) * dVbsh_dVe;
    if truth(selfheat) {
        dVbseff_dT = 0.5 * (1.0 + T1 / T2) * dVbsh_dT;
    } else {
        dVbseff_dT = 0.0;
    }
    here.vbseff = Vbseff;
    // SPICE sol.
    // end of v3.0 modification

    // Below all the variables refer to Vbseff
    if dVbseff_dVb < 1e-20 {
        dVbseff_dVb = 1e-20;
        dVbsh_dVb *= 1e20;
    } else {
        dVbsh_dVb /= dVbseff_dVb;
    }
    Phis = phi - Vbseff;
    dPhis_dVb = -1.0;
    sqrtPhis = sqrt(Phis);
    dsqrtPhis_dVb = -0.5 / sqrtPhis;

    Xdep = Xdep0 * sqrtPhis / sqrtPhi;
    dXdep_dVb = (Xdep0 / sqrtPhi) * dsqrtPhis_dVb;

    // Vth Calculation
    T3 = sqrt(Xdep);
    T0 = pParam.dvt2 * Vbseff;
    if T0 >= -0.5 {
        T1 = 1.0 + T0;
        T2 = pParam.dvt2;
    } else {
        T4 = 1.0 / (3.0 + 8.0 * T0);
        T1 = (1.0 + 3.0 * T0) * T4;
        T2 = pParam.dvt2 * T4 * T4;
    }
    lt1 = model.factor1 * T3 * T1;
    dlt1_dVb = model.factor1 * (0.5 / T3 * T1 * dXdep_dVb + T3 * T2);

    T0 = pParam.dvt2w * Vbseff;
    if T0 >= -0.5 {
        T1 = 1.0 + T0;
        T2 = pParam.dvt2w;
    } else {
        T4 = 1.0 / (3.0 + 8.0 * T0);
        T1 = (1.0 + 3.0 * T0) * T4;
        T2 = pParam.dvt2w * T4 * T4;
    }
    ltw = model.factor1 * T3 * T1;
    dltw_dVb = model.factor1 * (0.5 / T3 * T1 * dXdep_dVb + T3 * T2);

    T0 = -0.5 * pParam.dvt1 * Leff / lt1;
    if T0 > -EXPL_THRESHOLD {
        T1 = exp(T0);
        Theta0 = T1 * (1.0 + 2.0 * T1);
        dT1_dVb = -T0 / lt1 * T1 * dlt1_dVb;
        dTheta0_dVb = (1.0 + 4.0 * T1) * dT1_dVb;
    } else {
        T1 = MIN_EXPL;
        Theta0 = T1 * (1.0 + 2.0 * T1);
        dTheta0_dVb = 0.0;
    }

    here.thetavth = pParam.dvt0 * Theta0;
    Delt_vth = here.thetavth * V0;
    dDelt_vth_dVb = pParam.dvt0 * dTheta0_dVb * V0;
    if truth(selfheat) {
        dDelt_vth_dT = here.thetavth * dvbi_dT;
    } else {
        dDelt_vth_dT = 0.0;
    }

    T0 = -0.5 * pParam.dvt1w * pParam.weff * Leff / ltw;
    if T0 > -EXPL_THRESHOLD {
        T1 = exp(T0);
        T2 = T1 * (1.0 + 2.0 * T1);
        dT1_dVb = -T0 / ltw * T1 * dltw_dVb;
        dT2_dVb = (1.0 + 4.0 * T1) * dT1_dVb;
    } else {
        T1 = MIN_EXPL;
        T2 = T1 * (1.0 + 2.0 * T1);
        dT2_dVb = 0.0;
    }

    T0 = pParam.dvt0w * T2;
    DeltVthw = T0 * V0;
    dDeltVthw_dVb = pParam.dvt0w * dT2_dVb * V0;
    if truth(selfheat) {
        dDeltVthw_dT = T0 * dvbi_dT;
    } else {
        dDeltVthw_dT = 0.0;
    }

    T0 = sqrt(1.0 + pParam.nlx / Leff);
    T1 = (pParam.kt1 + pParam.kt1l / Leff + pParam.kt2 * Vbseff);
    DeltVthtemp = pParam.k1eff * (T0 - 1.0) * sqrtPhi + T1 * TempRatioMinus1;
    if truth(selfheat) {
        dDeltVthtemp_dT = T1 / model.tnom;
    } else {
        dDeltVthtemp_dT = 0.0;
    }

    tmp2 = model.tox * phi / (pParam.weff + pParam.w0);

    T3 = pParam.eta0 + pParam.etab * Vbseff;
    if T3 < 1.0e-4 {
        T9 = 1.0 / (3.0 - 2.0e4 * T3);
        T3 = (2.0e-4 - T3) * T9;
        T4 = T9 * T9 * pParam.etab;
        dT3_dVb = T4;
    } else {
        dT3_dVb = pParam.etab;
    }
    DIBL_Sft = T3 * pParam.theta0vb0 * Vds;
    dDIBL_Sft_dVd = pParam.theta0vb0 * T3;
    dDIBL_Sft_dVb = pParam.theta0vb0 * Vds * dT3_dVb;

    T9 = 2.2361 / sqrtPhi;
    sqrtPhisExt = sqrtPhis - T9 * (Vbsh - Vbseff);
    dsqrtPhisExt_dVb = dsqrtPhis_dVb - T9 * (dVbsh_dVb - 1.0);

    Vth = model.r#type * pParam.vth0 + pParam.k1eff * (sqrtPhisExt - sqrtPhi)
        - pParam.k2 * Vbseff
        - Delt_vth
        - DeltVthw
        + (pParam.k3 + pParam.k3b * Vbseff) * tmp2
        + DeltVthtemp
        - DIBL_Sft;
    here.von = Vth;

    T6 = pParam.k3b * tmp2 - pParam.k2 + pParam.kt2 * TempRatioMinus1;
    dVth_dVb = pParam.k1eff * dsqrtPhisExt_dVb - dDelt_vth_dVb - dDeltVthw_dVb + T6 - dDIBL_Sft_dVb;
    // this is actually dVth_dVbseff

    dVth_dVd = -dDIBL_Sft_dVd;
    if truth(selfheat) {
        dVth_dT = dDeltVthtemp_dT - dDelt_vth_dT - dDeltVthw_dT;
    } else {
        dVth_dT = 0.0;
    }

    // dVthzb_dT calculation
    if model.capMod == 3.0 && selfheat == 1.0 {
        T3zb = sqrt(Xdep0);
        lt1zb = model.factor1 * T3zb;
        ltwzb = lt1zb;

        T0 = -0.5 * pParam.dvt1 * Leff / lt1zb;
        if T0 > -EXPL_THRESHOLD {
            T1 = exp(T0);
            Theta0zb = T1 * (1.0 + 2.0 * T1);
        } else {
            T1 = MIN_EXPL;
            Theta0zb = T1 * (1.0 + 2.0 * T1);
        }
        Delt_vthzb = pParam.dvt0 * Theta0zb * V0;
        dDelt_vthzb_dT = pParam.dvt0 * Theta0zb * dvbi_dT;
        T0 = -0.5 * pParam.dvt1w * pParam.weff * Leff / ltwzb;
        if T0 > -EXPL_THRESHOLD {
            T1 = exp(T0);
            T2 = T1 * (1.0 + 2.0 * T1);
        } else {
            T1 = MIN_EXPL;
            T2 = T1 * (1.0 + 2.0 * T1);
        }
        T0 = pParam.dvt0w * T2;
        DeltVthwzb = T0 * V0;
        dDeltVthwzb_dT = T0 * dvbi_dT;

        T0 = sqrt(1.0 + pParam.nlx / Leff);
        T1 = (pParam.kt1 + pParam.kt1l / Leff);
        DeltVthtempzb = pParam.k1eff * (T0 - 1.0) * sqrtPhi + T1 * TempRatioMinus1;
        dDeltVthtempzb_dT = T1 / model.tnom;

        Vthzb =
            model.r#type * pParam.vth0 - Delt_vthzb - DeltVthwzb + pParam.k3 * tmp2 + DeltVthtempzb;
        dVthzb_dT = dDeltVthtempzb_dT - dDelt_vthzb_dT - dDeltVthwzb_dT;
    }

    // Calculate nstar v3.2
    here.nstar = model.vtm / Charge_q * (model.cox + EPSSI / Xdep + pParam.cit);
    // Calculate n
    T2 = pParam.nfactor * EPSSI / Xdep;
    dT2_dVb = -T2 / Xdep * dXdep_dVb;

    T3 = pParam.cdsc + pParam.cdscb * Vbseff + pParam.cdscd * Vds;
    dT3_dVb = pParam.cdscb;
    dT3_dVd = pParam.cdscd;

    T4 = (T2 + T3 * Theta0 + pParam.cit) / model.cox;
    dT4_dVb = (dT2_dVb + Theta0 * dT3_dVb + dTheta0_dVb * T3) / model.cox;
    dT4_dVd = Theta0 * dT3_dVd / model.cox;

    if T4 >= -0.5 {
        n = 1.0 + T4;
        dn_dVb = dT4_dVb;
        dn_dVd = dT4_dVd;
    } else {
        T0 = 1.0 / (3.0 + 8.0 * T4);
        n = (1.0 + 3.0 * T4) * T0;
        T0 *= T0;
        dn_dVb = T0 * dT4_dVb;
        dn_dVd = T0 * dT4_dVd;
    }

    // Effective Vgst (Vgsteff) Calculation

    Vgst = Vgs_eff - Vth;
    dVgst_dVg = dVgs_eff_dVg;
    dVgst_dVd = -dVth_dVd;
    dVgst_dVb = -dVth_dVb;

    T10 = 2.0 * n * Vtm;
    VgstNVt = Vgst / T10;
    ExpArg = (2.0 * pParam.voff - Vgst) / T10;

    // MCJ: Very small Vgst
    if VgstNVt > EXPL_THRESHOLD {
        Vgsteff = Vgst;
        // T0 is dVgsteff_dVbseff
        T0 = -dVth_dVb;
        dVgsteff_dVg = dVgs_eff_dVg + T0 * dVbseff_dVg;
        // v3.0
        dVgsteff_dVd = -dVth_dVd + T0 * dVbseff_dVd;
        // v3.0
        dVgsteff_dVb = T0 * dVbseff_dVb;
        dVgsteff_dVe = T0 * dVbseff_dVe;
        // v3.0
        if truth(selfheat) {
            dVgsteff_dT = -dVth_dT + T0 * dVbseff_dT;
            // v3.0
        } else {
            dVgsteff_dT = 0.0;
        }
    } else if ExpArg > EXPL_THRESHOLD {
        T0 = (Vgst - pParam.voff) / (n * Vtm);
        ExpVgst = exp(T0);
        Vgsteff = Vtm * pParam.cdep0 / model.cox * ExpVgst;
        T3 = Vgsteff / (n * Vtm);
        // T1 is dVgsteff_dVbseff
        T1 = -T3 * (dVth_dVb + T0 * Vtm * dn_dVb);
        dVgsteff_dVg = T3 * dVgs_eff_dVg + T1 * dVbseff_dVg;
        // v3.0
        dVgsteff_dVd = -T3 * (dVth_dVd + T0 * Vtm * dn_dVd) + T1 * dVbseff_dVd;
        // v3.0
        dVgsteff_dVe = T1 * dVbseff_dVe;
        // v3.0
        dVgsteff_dVb = T1 * dVbseff_dVb;
        if truth(selfheat) {
            dVgsteff_dT = -T3 * (dVth_dT + T0 * dVtm_dT * n) + Vgsteff / Temp + T1 * dVbseff_dT;
            // v3.0
        } else {
            dVgsteff_dT = 0.0;
        }
    } else {
        ExpVgst = exp(VgstNVt);
        T1 = T10 * log(1.0 + ExpVgst);
        dT1_dVg = ExpVgst / (1.0 + ExpVgst);
        dT1_dVb = -dT1_dVg * (dVth_dVb + Vgst / n * dn_dVb) + T1 / n * dn_dVb;
        dT1_dVd = -dT1_dVg * (dVth_dVd + Vgst / n * dn_dVd) + T1 / n * dn_dVd;
        T3 = (1.0 / Temp);
        if truth(selfheat) {
            dT1_dT = -dT1_dVg * (dVth_dT + Vgst * T3) + T1 * T3;
        } else {
            dT1_dT = 0.0;
        }

        dT2_dVg = -model.cox / (Vtm * pParam.cdep0) * exp(ExpArg);
        T2 = 1.0 - T10 * dT2_dVg;
        dT2_dVd = -dT2_dVg * (dVth_dVd - 2.0 * Vtm * ExpArg * dn_dVd) + (T2 - 1.0) / n * dn_dVd;
        dT2_dVb = -dT2_dVg * (dVth_dVb - 2.0 * Vtm * ExpArg * dn_dVb) + (T2 - 1.0) / n * dn_dVb;
        if truth(selfheat) {
            dT2_dT = -dT2_dVg * (dVth_dT - ExpArg * T10 * T3);
        } else {
            dT2_dT = 0.0;
        }

        Vgsteff = T1 / T2;
        T3 = T2 * T2;
        // T4 is dVgsteff_dVbseff
        T4 = (T2 * dT1_dVb - T1 * dT2_dVb) / T3;
        dVgsteff_dVb = T4 * dVbseff_dVb;
        dVgsteff_dVe = T4 * dVbseff_dVe;
        // v3.0
        dVgsteff_dVg = (T2 * dT1_dVg - T1 * dT2_dVg) / T3 * dVgs_eff_dVg + T4 * dVbseff_dVg;
        // v3.0
        dVgsteff_dVd = (T2 * dT1_dVd - T1 * dT2_dVd) / T3 + T4 * dVbseff_dVd;
        // v3.0
        if truth(selfheat) {
            dVgsteff_dT = (T2 * dT1_dT - T1 * dT2_dT) / T3 + T4 * dVbseff_dT;
            // v3.0
        } else {
            dVgsteff_dT = 0.0;
        }
    }
    Vgst2Vtm = Vgsteff + 2.0 * Vtm;
    if truth(selfheat) {
        dVgst2Vtm_dT = dVgsteff_dT + 2.0 * dVtm_dT;
        // v3.1.1 bug fix
    } else {
        dVgst2Vtm_dT = 0.0;
    }
    here.Vgsteff = Vgsteff;
    // v2.2.3 bug fix

    // Calculate Effective Channel Geometry
    T9 = sqrtPhis - sqrtPhi;
    Weff = pParam.weff - (2.0 - here.nbc) * (pParam.dwg * Vgsteff + pParam.dwb * T9);
    dWeff_dVg = -(2.0 - here.nbc) * pParam.dwg;
    dWeff_dVb = -(2.0 - here.nbc) * pParam.dwb * dsqrtPhis_dVb;

    if Weff < 2.0e-8 {
        T0 = 1.0 / (6.0e-8 - 2.0 * Weff);
        Weff = 2.0e-8 * (4.0e-8 - Weff) * T0;
        T0 *= T0 * 4.0e-16;
        dWeff_dVg *= T0;
        dWeff_dVb *= T0;
    }

    T0 = pParam.prwg * Vgsteff + pParam.prwb * T9;
    if T0 >= -0.9 {
        Rds = rds0 * (1.0 + T0);
        dRds_dVg = rds0 * pParam.prwg;
        dRds_dVb = rds0 * pParam.prwb * dsqrtPhis_dVb;

        if truth(selfheat) && Rds != 0.0 {
            dRds_dT = (1.0 + T0) * drds0_dT;
        } else {
            dRds_dT = 0.0;
        }
    } else {
        T1 = 1.0 / (17.0 + 20.0 * T0);
        Rds = rds0 * (0.8 + T0) * T1;
        T1 *= T1;
        dRds_dVg = rds0 * pParam.prwg * T1;
        dRds_dVb = rds0 * pParam.prwb * dsqrtPhis_dVb * T1;

        if truth(selfheat) && Rds != 0.0 {
            dRds_dT = (0.8 + T0) * T1 * drds0_dT;
        } else {
            dRds_dT = 0.0;
        }
    }
    here.rds = Rds;
    // v2.2.3 bug fix

    // Calculate Abulk
    if pParam.a0 == 0.0 {
        Abulk = 1.0;
        Abulk0 = Abulk;

        dAbulk_dVb = 0.0;
        dAbulk_dVg = dAbulk_dVb;
        dAbulk0_dVb = dAbulk_dVg;
    } else {
        T10 = pParam.keta * Vbsh;
        if T10 >= -0.9 {
            T11 = 1.0 / (1.0 + T10);
            dT11_dVb = -pParam.keta * T11 * T11 * dVbsh_dVb;
        } else {
            // added to avoid the problems caused by Keta
            T12 = 1.0 / (0.8 + T10);
            T11 = (17.0 + 20.0 * T10) * T12;
            dT11_dVb = -pParam.keta * T12 * T12 * dVbsh_dVb;
        }

        // v3.0 bug fix
        T10 = phi + pParam.ketas;

        T13 = (Vbsh * T11) / T10;
        dT13_dVb = (Vbsh * dT11_dVb + T11 * dVbsh_dVb) / T10;

        // limit 1/sqrt(1-T13) to 6, starting at T13=0.96
        if T13 < 0.96 {
            T14 = 1.0 / sqrt(1.0 - T13);
            T10 = 0.5 * T14 / (1.0 - T13);
            dT14_dVb = T10 * dT13_dVb;
        } else {
            T11 = 1.0 / (1.0 - 1.043406 * T13);
            T14 = (6.00167 - 6.26044 * T13) * T11;
            T10 = 0.001742 * T11 * T11;
            dT14_dVb = T10 * dT13_dVb;
        }

        // v3.0 bug fix
        T10 = 0.5 * pParam.k1eff / sqrt(phi + pParam.ketas);

        T1 = T10 * T14;
        dT1_dVb = T10 * dT14_dVb;

        T9 = sqrt(pParam.xj * Xdep);
        tmp1 = Leff + 2.0 * T9;
        T5 = Leff / tmp1;
        tmp2 = pParam.a0 * T5;
        tmp3 = pParam.weff + pParam.b1;
        tmp4 = pParam.b0 / tmp3;
        T2 = tmp2 + tmp4;
        dT2_dVb = -T9 * tmp2 / tmp1 / Xdep * dXdep_dVb;
        T6 = T5 * T5;
        T7 = T5 * T6;
        Abulk0 = 1.0 + T1 * T2;
        dAbulk0_dVb = T1 * dT2_dVb + T2 * dT1_dVb;
        T8 = pParam.ags * pParam.a0 * T7;
        dAbulk_dVg = -T1 * T8;
        Abulk = Abulk0 + dAbulk_dVg * Vgsteff;
        dAbulk_dVb = dAbulk0_dVb - T8 * Vgsteff * (dT1_dVb + 3.0 * T1 * dT2_dVb / tmp2);
    }

    if Abulk0 < 0.01 {
        T9 = 1.0 / (3.0 - 200.0 * Abulk0);
        Abulk0 = (0.02 - Abulk0) * T9;
        dAbulk0_dVb *= T9 * T9;
    }

    if Abulk < 0.01 {
        T9 = 1.0 / (3.0 - 200.0 * Abulk);
        Abulk = (0.02 - Abulk) * T9;
        dAbulk_dVb *= T9 * T9;
        T10 = T9 * T9;
        // 3.2 bug fix
        dAbulk_dVg *= T10;
        // 3.2 bug fix
    }

    here.Abulk = Abulk;
    // v3.2 for noise

    // Mobility calculation
    if model.mobMod == 1.0 {
        T0 = Vgsteff + Vth + Vth;
        T2 = ua + uc * Vbseff;
        T3 = T0 / model.tox;
        T5 = T3 * (T2 + ub * T3);
        dDenomi_dVg = (T2 + 2.0 * ub * T3) / model.tox;
        dDenomi_dVd = dDenomi_dVg * 2.0 * dVth_dVd;
        dDenomi_dVb = dDenomi_dVg * 2.0 * dVth_dVb + uc * T3;
        if truth(selfheat) {
            dDenomi_dT =
                dDenomi_dVg * 2.0 * dVth_dT + (dua_dT + Vbseff * duc_dT + dub_dT * T3) * T3;
        } else {
            dDenomi_dT = 0.0;
        }
    } else if model.mobMod == 2.0 {
        T5 = Vgsteff / model.tox * (ua + uc * Vbseff + ub * Vgsteff / model.tox);
        dDenomi_dVg = (ua + uc * Vbseff + 2.0 * ub * Vgsteff / model.tox) / model.tox;
        dDenomi_dVd = 0.0;
        dDenomi_dVb = Vgsteff * uc / model.tox;
        if truth(selfheat) {
            dDenomi_dT =
                Vgsteff / model.tox * (dua_dT + Vbseff * duc_dT + dub_dT * Vgsteff / model.tox);
        } else {
            dDenomi_dT = 0.0;
        }
    } else {
        T0 = Vgsteff + Vth + Vth;
        T2 = 1.0 + uc * Vbseff;
        T3 = T0 / model.tox;
        T4 = T3 * (ua + ub * T3);
        T5 = T4 * T2;
        dDenomi_dVg = (ua + 2.0 * ub * T3) * T2 / model.tox;
        dDenomi_dVd = dDenomi_dVg * 2.0 * dVth_dVd;
        dDenomi_dVb = dDenomi_dVg * 2.0 * dVth_dVb + uc * T4;
        if truth(selfheat) {
            dDenomi_dT = dDenomi_dVg * 2.0 * dVth_dT
                + (dua_dT + dub_dT * T3) * T3 * T2
                + T4 * Vbseff * duc_dT;
        } else {
            dDenomi_dT = 0.0;
        }
    }

    if T5 >= -0.8 {
        Denomi = 1.0 + T5;
    } else {
        T9 = 1.0 / (7.0 + 10.0 * T5);
        Denomi = (0.6 + T5) * T9;
        T9 *= T9;
        dDenomi_dVg *= T9;
        dDenomi_dVd *= T9;
        dDenomi_dVb *= T9;
        if truth(selfheat) {
            dDenomi_dT *= T9;
        } else {
            dDenomi_dT = 0.0;
        }
    }

    ueff = u0temp / Denomi;
    here.ueff = ueff;
    T9 = -ueff / Denomi;
    dueff_dVg = T9 * dDenomi_dVg;
    dueff_dVd = T9 * dDenomi_dVd;
    dueff_dVb = T9 * dDenomi_dVb;
    if truth(selfheat) {
        dueff_dT = T9 * dDenomi_dT + du0temp_dT / Denomi;
    } else {
        dueff_dT = 0.0;
    }

    // Saturation Drain Voltage  Vdsat
    WVCox = Weff * vsattemp * model.cox;
    WVCoxRds = WVCox * Rds;

    // dWVCoxRds_dT = WVCox * dRds_dT
    // + Weff * model->B3SOIcox * Rds * dvsattemp_dT;

    Esat = 2.0 * vsattemp / ueff;
    EsatL = Esat * Leff;
    T0 = -EsatL / ueff;
    dEsatL_dVg = T0 * dueff_dVg;
    dEsatL_dVd = T0 * dueff_dVd;
    dEsatL_dVb = T0 * dueff_dVb;
    if truth(selfheat) {
        dEsatL_dT = T0 * dueff_dT + EsatL / vsattemp * dvsattemp_dT;
    } else {
        dEsatL_dT = 0.0;
    }
    // Sqrt()
    a1 = pParam.a1;
    if a1 == 0.0 {
        Lambda = pParam.a2;
        dLambda_dVg = 0.0;
    } else if a1 > 0.0 {
        T0 = 1.0 - pParam.a2;
        T1 = T0 - pParam.a1 * Vgsteff - 0.0001;
        T2 = sqrt(T1 * T1 + 0.0004 * T0);
        Lambda = pParam.a2 + T0 - 0.5 * (T1 + T2);
        dLambda_dVg = 0.5 * pParam.a1 * (1.0 + T1 / T2);
    } else {
        T1 = pParam.a2 + pParam.a1 * Vgsteff - 0.0001;
        T2 = sqrt(T1 * T1 + 0.0004 * pParam.a2);
        Lambda = 0.5 * (T1 + T2);
        dLambda_dVg = 0.5 * pParam.a1 * (1.0 + T1 / T2);
    }

    here.AbovVgst2Vtm = Abulk / Vgst2Vtm;
    // v2.2.3 bug fix

    if Rds > 0.0 {
        tmp2 = dRds_dVg / Rds + dWeff_dVg / Weff;
        tmp3 = dRds_dVb / Rds + dWeff_dVb / Weff;
    } else {
        tmp2 = dWeff_dVg / Weff;
        tmp3 = dWeff_dVb / Weff;
    }
    if Rds == 0.0 && Lambda == 1.0 {
        T0 = 1.0 / (Abulk * EsatL + Vgst2Vtm);
        tmp1 = 0.0;
        T1 = T0 * T0;
        T2 = Vgst2Vtm * T0;
        T3 = EsatL * Vgst2Vtm;
        Vdsat = T3 * T0;
        dT0_dVg = -(Abulk * dEsatL_dVg + EsatL * dAbulk_dVg + 1.0) * T1;
        dT0_dVd = -(Abulk * dEsatL_dVd) * T1;
        dT0_dVb = -(Abulk * dEsatL_dVb + EsatL * dAbulk_dVb) * T1;
        if truth(selfheat) {
            dT0_dT = -(Abulk * dEsatL_dT + dVgst2Vtm_dT) * T1;
        } else {
            dT0_dT = 0.0;
        }

        dVdsat_dVg = T3 * dT0_dVg + T2 * dEsatL_dVg + EsatL * T0;
        dVdsat_dVd = T3 * dT0_dVd + T2 * dEsatL_dVd;
        dVdsat_dVb = T3 * dT0_dVb + T2 * dEsatL_dVb;
        if truth(selfheat) {
            dVdsat_dT = T3 * dT0_dT + T2 * dEsatL_dT + EsatL * T0 * dVgst2Vtm_dT;
        } else {
            dVdsat_dT = 0.0;
        }
    } else {
        tmp1 = dLambda_dVg / (Lambda * Lambda);
        T9 = Abulk * WVCoxRds;
        T8 = Abulk * T9;
        T7 = Vgst2Vtm * T9;
        T6 = Vgst2Vtm * WVCoxRds;
        T0 = 2.0 * Abulk * (T9 - 1.0 + 1.0 / Lambda);
        dT0_dVg = 2.0 * (T8 * tmp2 - Abulk * tmp1 + (2.0 * T9 + 1.0 / Lambda - 1.0) * dAbulk_dVg);
        // dT0_dVb = 2.0 * (T8 * tmp3  this is equivalent to one below, but simpler
        // + (2.0 * T9 + 1.0 / Lambda - 1.0) * dAbulk_dVg);
        dT0_dVb =
            2.0 * (T8 * (2.0 / Abulk * dAbulk_dVb + tmp3) + (1.0 / Lambda - 1.0) * dAbulk_dVb);
        dT0_dVd = 0.0;

        if truth(selfheat) {
            if Rds != 0.0 {
                tmp4 = dRds_dT / Rds + dvsattemp_dT / vsattemp;
            } else {
                tmp4 = dvsattemp_dT / vsattemp;
            }

            dT0_dT = 2.0 * T8 * tmp4;
        } else {
            dT0_dT = 0.0;
            tmp4 = dT0_dT;
        }

        T1 = Vgst2Vtm * (2.0 / Lambda - 1.0) + Abulk * EsatL + 3.0 * T7;
        dT1_dVg = (2.0 / Lambda - 1.0) - 2.0 * Vgst2Vtm * tmp1
            + Abulk * dEsatL_dVg
            + EsatL * dAbulk_dVg
            + 3.0 * (T9 + T7 * tmp2 + T6 * dAbulk_dVg);
        dT1_dVb = Abulk * dEsatL_dVb + EsatL * dAbulk_dVb + 3.0 * (T6 * dAbulk_dVb + T7 * tmp3);
        dT1_dVd = Abulk * dEsatL_dVd;

        if truth(selfheat) {
            tmp4 += dVgst2Vtm_dT / Vgst2Vtm;
            dT1_dT = (2.0 / Lambda - 1.0) * dVgst2Vtm_dT + Abulk * dEsatL_dT + 3.0 * T7 * tmp4;
        } else {
            dT1_dT = 0.0;
        }

        T2 = Vgst2Vtm * (EsatL + 2.0 * T6);
        dT2_dVg = EsatL + Vgst2Vtm * dEsatL_dVg + T6 * (4.0 + 2.0 * Vgst2Vtm * tmp2);
        dT2_dVb = Vgst2Vtm * (dEsatL_dVb + 2.0 * T6 * tmp3);
        dT2_dVd = Vgst2Vtm * dEsatL_dVd;
        if truth(selfheat) {
            dT2_dT = Vgst2Vtm * dEsatL_dT
                + EsatL * dVgst2Vtm_dT
                + 2.0 * T6 * (dVgst2Vtm_dT + Vgst2Vtm * tmp4);
        } else {
            dT2_dT = 0.0;
        }

        T3 = sqrt(T1 * T1 - 2.0 * T0 * T2);
        Vdsat = (T1 - T3) / T0;

        dVdsat_dVg =
            (dT1_dVg - (T1 * dT1_dVg - dT0_dVg * T2 - T0 * dT2_dVg) / T3 - Vdsat * dT0_dVg) / T0;
        dVdsat_dVb =
            (dT1_dVb - (T1 * dT1_dVb - dT0_dVb * T2 - T0 * dT2_dVb) / T3 - Vdsat * dT0_dVb) / T0;
        dVdsat_dVd = (dT1_dVd - (T1 * dT1_dVd - T0 * dT2_dVd) / T3) / T0;
        if truth(selfheat) {
            dVdsat_dT =
                (dT1_dT - (T1 * dT1_dT - dT0_dT * T2 - T0 * dT2_dT) / T3 - Vdsat * dT0_dT) / T0;
        } else {
            dVdsat_dT = 0.0;
        }
    }
    here.vdsat = Vdsat;

    // Effective Vds (Vdseff) Calculation
    T1 = Vdsat - Vds - pParam.delta;
    dT1_dVg = dVdsat_dVg;
    dT1_dVd = dVdsat_dVd - 1.0;
    dT1_dVb = dVdsat_dVb;
    dT1_dT = dVdsat_dT;

    T2 = sqrt(T1 * T1 + 4.0 * pParam.delta * Vdsat);
    T0 = T1 / T2;
    T3 = 2.0 * pParam.delta / T2;
    dT2_dVg = T0 * dT1_dVg + T3 * dVdsat_dVg;
    dT2_dVd = T0 * dT1_dVd + T3 * dVdsat_dVd;
    dT2_dVb = T0 * dT1_dVb + T3 * dVdsat_dVb;
    if truth(selfheat) {
        dT2_dT = T0 * dT1_dT + T3 * dVdsat_dT;
    } else {
        dT2_dT = 0.0;
    }

    Vdseff = Vdsat - 0.5 * (T1 + T2);
    dVdseff_dVg = dVdsat_dVg - 0.5 * (dT1_dVg + dT2_dVg);
    dVdseff_dVd = dVdsat_dVd - 0.5 * (dT1_dVd + dT2_dVd);
    dVdseff_dVb = dVdsat_dVb - 0.5 * (dT1_dVb + dT2_dVb);
    if truth(selfheat) {
        dVdseff_dT = dVdsat_dT - 0.5 * (dT1_dT + dT2_dT);
    } else {
        dVdseff_dT = 0.0;
    }

    if Vdseff > Vds {
        Vdseff = Vds;
    }
    // This code is added to fixed the problem
    // caused by computer precision when
    // Vds is very close to Vdseff.
    diffVds = Vds - Vdseff;
    here.Vdseff = Vdseff;
    // v2.2.3 bug fix

    // Calculate VAsat
    tmp4 = 1.0 - 0.5 * Abulk * Vdsat / Vgst2Vtm;
    T9 = WVCoxRds * Vgsteff;
    T8 = T9 / Vgst2Vtm;
    T0 = EsatL + Vdsat + 2.0 * T9 * tmp4;
    T7 = 2.0 * WVCoxRds * tmp4;
    dT0_dVg = dEsatL_dVg + dVdsat_dVg + T7 * (1.0 + tmp2 * Vgsteff)
        - T8 * (Abulk * dVdsat_dVg - Abulk * Vdsat / Vgst2Vtm + Vdsat * dAbulk_dVg);
    dT0_dVb = dEsatL_dVb + dVdsat_dVb + T7 * tmp3 * Vgsteff
        - T8 * (dAbulk_dVb * Vdsat + Abulk * dVdsat_dVb);
    dT0_dVd = dEsatL_dVd + dVdsat_dVd - T8 * Abulk * dVdsat_dVd;

    if truth(selfheat) {
        if Rds != 0.0 {
            tmp4 = dRds_dT / Rds + dvsattemp_dT / vsattemp;
        } else {
            tmp4 = dvsattemp_dT / vsattemp;
        }
        dT0_dT = dEsatL_dT + dVdsat_dT + T7 * tmp4 * Vgsteff
            - T8 * (Abulk * dVdsat_dT - Abulk * Vdsat * dVgst2Vtm_dT / Vgst2Vtm);
    } else {
        dT0_dT = 0.0;
    }

    T9 = WVCoxRds * Abulk;
    T1 = 2.0 / Lambda - 1.0 + T9;
    dT1_dVg = -2.0 * tmp1 + WVCoxRds * (Abulk * tmp2 + dAbulk_dVg);
    dT1_dVb = dAbulk_dVb * WVCoxRds + T9 * tmp3;
    if truth(selfheat) {
        dT1_dT = T9 * tmp4;
    } else {
        dT1_dT = 0.0;
    }

    Vasat = T0 / T1;
    dVasat_dVg = (dT0_dVg - Vasat * dT1_dVg) / T1;
    dVasat_dVb = (dT0_dVb - Vasat * dT1_dVb) / T1;
    dVasat_dVd = dT0_dVd / T1;
    if truth(selfheat) {
        dVasat_dT = (dT0_dT - Vasat * dT1_dT) / T1;
    } else {
        dVasat_dT = 0.0;
    }

    // Calculate VACLM
    if pParam.pclm > 0.0 && diffVds > 1.0e-10 {
        T0 = 1.0 / (pParam.pclm * Abulk * pParam.litl);
        dT0_dVb = -T0 / Abulk * dAbulk_dVb;
        dT0_dVg = -T0 / Abulk * dAbulk_dVg;
        T2 = Vgsteff / EsatL;
        T1 = Leff * (Abulk + T2);
        dT1_dVg = Leff * ((1.0 - T2 * dEsatL_dVg) / EsatL + dAbulk_dVg);
        dT1_dVb = Leff * (dAbulk_dVb - T2 * dEsatL_dVb / EsatL);
        dT1_dVd = -T2 * dEsatL_dVd / Esat;
        if truth(selfheat) {
            dT1_dT = -T2 * dEsatL_dT / Esat;
        } else {
            dT1_dT = 0.0;
        }

        T9 = T0 * T1;
        VACLM = T9 * diffVds;
        dVACLM_dVg = T0 * dT1_dVg * diffVds - T9 * dVdseff_dVg + T1 * diffVds * dT0_dVg;
        dVACLM_dVb = (dT0_dVb * T1 + T0 * dT1_dVb) * diffVds - T9 * dVdseff_dVb;
        dVACLM_dVd = T0 * dT1_dVd * diffVds + T9 * (1.0 - dVdseff_dVd);
        if truth(selfheat) {
            dVACLM_dT = T0 * dT1_dT * diffVds - T9 * dVdseff_dT;
        } else {
            dVACLM_dT = 0.0;
        }
    } else {
        VACLM = MAX_EXPL;
        dVACLM_dT = 0.0;
        dVACLM_dVb = dVACLM_dT;
        dVACLM_dVg = dVACLM_dVb;
        dVACLM_dVd = dVACLM_dVg;
    }

    // Calculate VADIBL
    if pParam.thetaRout > 0.0 {
        T8 = Abulk * Vdsat;
        T0 = Vgst2Vtm * T8;
        T1 = Vgst2Vtm + T8;
        dT0_dVg = Vgst2Vtm * Abulk * dVdsat_dVg + T8 + Vgst2Vtm * Vdsat * dAbulk_dVg;
        dT1_dVg = 1.0 + Abulk * dVdsat_dVg + Vdsat * dAbulk_dVg;
        dT1_dVb = dAbulk_dVb * Vdsat + Abulk * dVdsat_dVb;
        dT0_dVb = Vgst2Vtm * dT1_dVb;
        dT1_dVd = Abulk * dVdsat_dVd;
        dT0_dVd = Vgst2Vtm * dT1_dVd;
        if truth(selfheat) {
            dT0_dT = dVgst2Vtm_dT * T8 + Abulk * Vgst2Vtm * dVdsat_dT;
            dT1_dT = dVgst2Vtm_dT + Abulk * dVdsat_dT;
        } else {
            dT1_dT = 0.0;
            dT0_dT = dT1_dT;
        }

        T9 = T1 * T1;
        T2 = pParam.thetaRout;
        VADIBL = (Vgst2Vtm - T0 / T1) / T2;
        dVADIBL_dVg = (1.0 - dT0_dVg / T1 + T0 * dT1_dVg / T9) / T2;
        dVADIBL_dVb = (-dT0_dVb / T1 + T0 * dT1_dVb / T9) / T2;
        dVADIBL_dVd = (-dT0_dVd / T1 + T0 * dT1_dVd / T9) / T2;
        if truth(selfheat) {
            dVADIBL_dT = (dVgst2Vtm_dT - dT0_dT / T1 + T0 * dT1_dT / T9) / T2;
        } else {
            dVADIBL_dT = 0.0;
        }

        T7 = pParam.pdiblb * Vbseff;
        if T7 >= -0.9 {
            T3 = 1.0 / (1.0 + T7);
            VADIBL *= T3;
            dVADIBL_dVg *= T3;
            dVADIBL_dVb = (dVADIBL_dVb - VADIBL * pParam.pdiblb) * T3;
            dVADIBL_dVd *= T3;
            if truth(selfheat) {
                dVADIBL_dT *= T3;
            } else {
                dVADIBL_dT = 0.0;
            }
        } else {
            T4 = 1.0 / (0.8 + T7);
            T3 = (17.0 + 20.0 * T7) * T4;
            dVADIBL_dVg *= T3;
            dVADIBL_dVb = dVADIBL_dVb * T3 - VADIBL * pParam.pdiblb * T4 * T4;
            dVADIBL_dVd *= T3;
            if truth(selfheat) {
                dVADIBL_dT *= T3;
            } else {
                dVADIBL_dT = 0.0;
            }
            VADIBL *= T3;
        }
    } else {
        VADIBL = MAX_EXPL;
        dVADIBL_dT = 0.0;
        dVADIBL_dVb = dVADIBL_dT;
        dVADIBL_dVg = dVADIBL_dVb;
        dVADIBL_dVd = dVADIBL_dVg;
    }

    // Calculate VA
    T8 = pParam.pvag / EsatL;
    T9 = T8 * Vgsteff;
    if T9 > -0.9 {
        T0 = 1.0 + T9;
        dT0_dVg = T8 * (1.0 - Vgsteff * dEsatL_dVg / EsatL);
        dT0_dVb = -T9 * dEsatL_dVb / EsatL;
        dT0_dVd = -T9 * dEsatL_dVd / EsatL;
        if truth(selfheat) {
            dT0_dT = -T9 * dEsatL_dT / EsatL;
        } else {
            dT0_dT = 0.0;
        }
    } else {
        T1 = 1.0 / (17.0 + 20.0 * T9);
        T0 = (0.8 + T9) * T1;
        T1 *= T1;
        dT0_dVg = T8 * (1.0 - Vgsteff * dEsatL_dVg / EsatL) * T1;

        T9 *= T1 / EsatL;
        dT0_dVb = -T9 * dEsatL_dVb;
        dT0_dVd = -T9 * dEsatL_dVd;
        if truth(selfheat) {
            dT0_dT = -T9 * dEsatL_dT;
        } else {
            dT0_dT = 0.0;
        }
    }
    tmp1 = VACLM * VACLM;
    tmp2 = VADIBL * VADIBL;
    tmp3 = VACLM + VADIBL;

    T1 = VACLM * VADIBL / tmp3;
    tmp3 *= tmp3;
    dT1_dVg = (tmp1 * dVADIBL_dVg + tmp2 * dVACLM_dVg) / tmp3;
    dT1_dVd = (tmp1 * dVADIBL_dVd + tmp2 * dVACLM_dVd) / tmp3;
    dT1_dVb = (tmp1 * dVADIBL_dVb + tmp2 * dVACLM_dVb) / tmp3;
    if truth(selfheat) {
        dT1_dT = (tmp1 * dVADIBL_dT + tmp2 * dVACLM_dT) / tmp3;
    } else {
        dT1_dT = 0.0;
    }

    Va = Vasat + T0 * T1;
    dVa_dVg = dVasat_dVg + T1 * dT0_dVg + T0 * dT1_dVg;
    dVa_dVd = dVasat_dVd + T1 * dT0_dVd + T0 * dT1_dVd;
    dVa_dVb = dVasat_dVb + T1 * dT0_dVb + T0 * dT1_dVb;
    if truth(selfheat) {
        dVa_dT = dVasat_dT + T1 * dT0_dT + T0 * dT1_dT;
    } else {
        dVa_dT = 0.0;
    }

    // Calculate Ids
    CoxWovL = model.cox * Weff / Leff;
    beta = ueff * CoxWovL;
    dbeta_dVg = CoxWovL * dueff_dVg + beta * dWeff_dVg / Weff;
    dbeta_dVd = CoxWovL * dueff_dVd;
    dbeta_dVb = CoxWovL * dueff_dVb + beta * dWeff_dVb / Weff;
    if truth(selfheat) {
        dbeta_dT = CoxWovL * dueff_dT;
    } else {
        dbeta_dT = 0.0;
    }

    T0 = 1.0 - 0.5 * Abulk * Vdseff / Vgst2Vtm;
    dT0_dVg =
        -0.5 * (Abulk * dVdseff_dVg - Abulk * Vdseff / Vgst2Vtm + Vdseff * dAbulk_dVg) / Vgst2Vtm;
    dT0_dVd = -0.5 * Abulk * dVdseff_dVd / Vgst2Vtm;
    dT0_dVb = -0.5 * (Abulk * dVdseff_dVb + dAbulk_dVb * Vdseff) / Vgst2Vtm;
    if truth(selfheat) {
        dT0_dT = -0.5 * (Abulk * dVdseff_dT - Abulk * Vdseff / Vgst2Vtm * dVgst2Vtm_dT) / Vgst2Vtm;
    } else {
        dT0_dT = 0.0;
    }

    fgche1 = Vgsteff * T0;
    dfgche1_dVg = Vgsteff * dT0_dVg + T0;
    dfgche1_dVd = Vgsteff * dT0_dVd;
    dfgche1_dVb = Vgsteff * dT0_dVb;
    if truth(selfheat) {
        dfgche1_dT = Vgsteff * dT0_dT;
    } else {
        dfgche1_dT = 0.0;
    }

    T9 = Vdseff / EsatL;
    fgche2 = 1.0 + T9;
    dfgche2_dVg = (dVdseff_dVg - T9 * dEsatL_dVg) / EsatL;
    dfgche2_dVd = (dVdseff_dVd - T9 * dEsatL_dVd) / EsatL;
    dfgche2_dVb = (dVdseff_dVb - T9 * dEsatL_dVb) / EsatL;
    if truth(selfheat) {
        dfgche2_dT = (dVdseff_dT - T9 * dEsatL_dT) / EsatL;
    } else {
        dfgche2_dT = 0.0;
    }

    gche = beta * fgche1 / fgche2;
    dgche_dVg = (beta * dfgche1_dVg + fgche1 * dbeta_dVg - gche * dfgche2_dVg) / fgche2;
    dgche_dVd = (beta * dfgche1_dVd + fgche1 * dbeta_dVd - gche * dfgche2_dVd) / fgche2;
    dgche_dVb = (beta * dfgche1_dVb + fgche1 * dbeta_dVb - gche * dfgche2_dVb) / fgche2;
    if truth(selfheat) {
        dgche_dT = (beta * dfgche1_dT + fgche1 * dbeta_dT - gche * dfgche2_dT) / fgche2;
    } else {
        dgche_dT = 0.0;
    }

    T0 = 1.0 + gche * Rds;
    T9 = Vdseff / T0;
    Idl = gche * T9;

    // Whoa, these formulas for the derivatives of Idl are convoluted, but I
    // verified them to be correct

    dIdl_dVg = (gche * dVdseff_dVg + T9 * dgche_dVg) / T0 - Idl * gche / T0 * dRds_dVg;
    dIdl_dVd = (gche * dVdseff_dVd + T9 * dgche_dVd) / T0;
    dIdl_dVb = (gche * dVdseff_dVb + T9 * dgche_dVb - Idl * dRds_dVb * gche) / T0;
    if truth(selfheat) {
        dIdl_dT = (gche * dVdseff_dT + T9 * dgche_dT - Idl * dRds_dT * gche) / T0;
    } else {
        dIdl_dT = 0.0;
    }

    T9 = diffVds / Va;
    T0 = 1.0 + T9;
    Ids = Idl * T0 / here.nseg;
    here.ids = Ids;

    Gm0 = T0 * dIdl_dVg - Idl * (dVdseff_dVg + T9 * dVa_dVg) / Va;
    Gds0 = T0 * dIdl_dVd + Idl * (1.0 - dVdseff_dVd - T9 * dVa_dVd) / Va;
    Gmb0 = T0 * dIdl_dVb - Idl * (dVdseff_dVb + T9 * dVa_dVb) / Va;
    Gmc = 0.0;

    // v3.1 wanh added for RF
    tmp1 = Gds0 + Gm0 * dVgsteff_dVd;
    tmp2 = Gmb0 + Gm0 * dVgsteff_dVb;
    tmp3 = Gm0;
    // v3.1 wanh added for RF end

    if truth(selfheat) {
        GmT0 = T0 * dIdl_dT - Idl * (dVdseff_dT + T9 * dVa_dT) / Va;
    } else {
        GmT0 = 0.0;
    }

    // This includes all dependencies from Vgsteff, Vbseff

    Gm = (Gm0 * dVgsteff_dVg + Gmb0 * dVbseff_dVg) / here.nseg;
    // v3.0
    Gmb = (Gm0 * dVgsteff_dVb + Gmb0 * dVbseff_dVb) / here.nseg;
    Gds = (Gm0 * dVgsteff_dVd + Gmb0 * dVbseff_dVd + Gds0) / here.nseg;
    // v3.0
    Gme = (Gm0 * dVgsteff_dVe + Gmb0 * dVbseff_dVe) / here.nseg;
    // v3.0
    if truth(selfheat) {
        GmT = (Gm0 * dVgsteff_dT + Gmb0 * dVbseff_dT + GmT0) / here.nseg;
        // v3.0
    } else {
        GmT = 0.0;
    }

    // v3.1
    if here.soiMod != 2.0 {
        // calculate GIDL current
        T0 = 3.0 * model.tox;
        // For drain side
        T1 = (Vds - Vgs_eff - pParam.ngidl) / T0;
        if pParam.agidl <= 0.0 || pParam.bgidl <= 0.0 || T1 <= 0.0 {
            Gdgidlg = 0.0;
            Gdgidld = Gdgidlg;
            Idgidl = Gdgidld;
        } else {
            dT1_dVd = 1.0 / T0;
            dT1_dVg = -dT1_dVd * dVgs_eff_dVg;
            T2 = pParam.bgidl / T1;
            if T2 < EXPL_THRESHOLD {
                Idgidl = wdiod * pParam.agidl * T1 * exp(-T2);
                T3 = Idgidl / T1 * (T2 + 1.0);
                Gdgidld = T3 * dT1_dVd;
                Gdgidlg = T3 * dT1_dVg;
            } else {
                T3 = wdiod * pParam.agidl * MIN_EXPL;
                Idgidl = T3 * T1;
                Gdgidld = T3 * dT1_dVd;
                Gdgidlg = T3 * dT1_dVg;
            }
        }
        here.igidl = Idgidl;

        // For source side
        T1 = (-Vgs_eff - pParam.ngidl) / T0;
        if pParam.agidl <= 0.0 || pParam.bgidl <= 0.0 || T1 <= 0.0 {
            Gsgidlg = 0.0;
            Isgidl = Gsgidlg;
        } else {
            dT1_dVg = -dVgs_eff_dVg / T0;
            T2 = pParam.bgidl / T1;
            if T2 < EXPL_THRESHOLD {
                Isgidl = wdios * pParam.agidl * T1 * exp(-T2);
                T3 = Isgidl / T1 * (T2 + 1.0);
                Gsgidlg = T3 * dT1_dVg;
            } else {
                T3 = wdios * pParam.agidl * MIN_EXPL;
                Isgidl = T3 * T1;
                Gsgidlg = T3 * dT1_dVg;
            }
        }

        // calculate diode and BJT current
        WsTsi = wdios * model.tsi;
        WdTsi = wdiod * model.tsi;

        NVtm1 = Vtm * pParam.ndiode;
        if truth(selfheat) {
            dNVtm1_dT = pParam.ndiode * dVtm_dT;
        } else {
            dNVtm1_dT = 0.0;
        }

        T0 = Vbs / NVtm1;
        dT0_dVb = 1.0 / NVtm1;
        if truth(selfheat) {
            dT0_dT = -Vbs / NVtm1 / NVtm1 * dNVtm1_dT;
        } else {
            dT0_dT = 0.0;
        }
        (ExpVbsNVtm, T1) = DEXP(T0);
        dExpVbsNVtm_dVb = T1 * dT0_dVb;
        if truth(selfheat) {
            dExpVbsNVtm_dT = T1 * dT0_dT;
        } else {
            dExpVbsNVtm_dT = 0.0;
        }

        T0 = Vbd / NVtm1;
        dT0_dVb = 1.0 / NVtm1;
        dT0_dVd = -dT0_dVb;
        if truth(selfheat) {
            dT0_dT = -Vbd / NVtm1 / NVtm1 * dNVtm1_dT;
        } else {
            dT0_dT = 0.0;
        }
        (ExpVbdNVtm, T1) = DEXP(T0);
        dExpVbdNVtm_dVb = T1 * dT0_dVb;
        dExpVbdNVtm_dVd = -dExpVbdNVtm_dVb;
        if truth(selfheat) {
            dExpVbdNVtm_dT = T1 * dT0_dT;
        } else {
            dExpVbdNVtm_dT = 0.0;
        }
        // Ibs1 / Ibd1 : diffusion current
        if jdif == 0.0 {
            dIbd1_dT = 0.0;
            dIbd1_dVd = dIbd1_dT;
            dIbd1_dVb = dIbd1_dVd;
            Ibd1 = dIbd1_dVb;
            dIbs1_dT = Ibd1;
            dIbs1_dVb = dIbs1_dT;
            Ibs1 = dIbs1_dVb;
        } else {
            T0 = WsTsi * jdif;
            if truth(selfheat) {
                dT0_dT = WsTsi * djdif_dT;
            } else {
                dT0_dT = 0.0;
            }
            Ibs1 = T0 * (ExpVbsNVtm - 1.0);
            dIbs1_dVb = T0 * dExpVbsNVtm_dVb;
            if truth(selfheat) {
                dIbs1_dT = T0 * dExpVbsNVtm_dT + (ExpVbsNVtm - 1.0) * dT0_dT;
            } else {
                dIbs1_dT = 0.0;
            }

            T0 = WdTsi * jdif;
            if truth(selfheat) {
                dT0_dT = WdTsi * djdif_dT;
            } else {
                dT0_dT = 0.0;
            }
            Ibd1 = T0 * (ExpVbdNVtm - 1.0);
            dIbd1_dVb = T0 * dExpVbdNVtm_dVb;
            dIbd1_dVd = -dIbd1_dVb;
            if truth(selfheat) {
                dIbd1_dT = T0 * dExpVbdNVtm_dT + (ExpVbdNVtm - 1.0) * dT0_dT;
            } else {
                dIbd1_dT = 0.0;
            }
        }

        // Ibs2:recombination/trap-assisted tunneling current
        NVtmf = 0.026 * pParam.nrecf0 * (1.0 + pParam.ntrecf * (TempRatio - 1.0));
        NVtmr =
            0.026 * pParam.nrecr0 /* v2.2.2 bug fix */ * (1.0 + pParam.ntrecr * (TempRatio - 1.0));
        if truth(selfheat) {
            dNVtmf_dT = pParam.nrecf0 * 0.026 * pParam.ntrecf * dTempRatio_dT;
            dNVtmr_dT = pParam.nrecr0 * 0.026 /* v2.2.2 bug fix */ * pParam.ntrecr * dTempRatio_dT;
        } else {
            dNVtmr_dT = 0.0;
            dNVtmf_dT = dNVtmr_dT;
        }

        if jrec == 0.0 {
            dIbs2_dT = 0.0;
            dIbs2_dVb = dIbs2_dT;
            Ibs2 = dIbs2_dVb;
            dIbd2_dT = 0.0;
            dIbd2_dVd = dIbd2_dT;
            dIbd2_dVb = dIbd2_dVd;
            Ibd2 = dIbd2_dVb;
        } else {
            // forward bias
            T0 = Vbs / NVtmf;
            (T10, T2) = DEXP(T0);
            T4 = 1.0 / NVtmf;
            dT10_dVb = T4 * T2;
            if truth(selfheat) {
                dT10_dT = -T4 * T2 * Vbs / NVtmf * dNVtmf_dT;
            } else {
                dT10_dT = 0.0;
            }

            // reverse bias
            if (pParam.vrec0 - Vbs) < 1e-3 {
                // v2.2.3 bug fix
                T1 = 1e3;
                T0 = -Vbs / NVtmr * pParam.vrec0 * T1;
                T11 = -exp(T0);

                dT11_dT = 0.0;
                dT11_dVb = dT11_dT;
            } else {
                T1 = 1.0 / (pParam.vrec0 - Vbs);
                T0 = -Vbs / NVtmr * pParam.vrec0 * T1;
                dT0_dVb = -pParam.vrec0 / NVtmr * (T1 + Vbs * T1 * T1);
                if truth(selfheat) {
                    dT0_dT = -T0 / NVtmr * dNVtmr_dT;
                } else {
                    dT0_dT = 0.0;
                }

                (T11, T2) = DEXP(T0);
                T11 = -T11;
                dT11_dVb = -T2 * dT0_dVb;
                if truth(selfheat) {
                    dT11_dT = -T2 * dT0_dT;
                } else {
                    dT11_dT = 0.0;
                }
            }
            T3 = WsTsi * jrec;
            Ibs2 = T3 * (T10 + T11);
            dIbs2_dVb = T3 * (dT10_dVb + dT11_dVb);
            if truth(selfheat) {
                dIbs2_dT = T3 * (dT10_dT + dT11_dT) + WsTsi * (T10 + T11) * djrec_dT;
            } else {
                dIbs2_dT = 0.0;
            }

            // Ibd2
            T0 = Vbd / NVtmf;
            (T10, T2) = DEXP(T0);
            T4 = 1.0 / NVtmf;
            dT10_dVb = T4 * T2;
            if truth(selfheat) {
                dT10_dT = -T4 * T2 * Vbd / NVtmf * dNVtmf_dT;
            } else {
                dT10_dT = 0.0;
            }

            if (pParam.vrec0 - Vbd) < 1e-3 {
                // v2.2.3 bug fix
                T1 = 1e3;
                T0 = -Vbd / NVtmr * pParam.vrec0 * T1;
                T11 = -exp(T0);

                dT11_dT = 0.0;
                dT11_dVb = dT11_dT;
            } else {
                T1 = 1.0 / (pParam.vrec0 - Vbd);
                T0 = -Vbd / NVtmr * pParam.vrec0 * T1;
                dT0_dVb = -pParam.vrec0 / NVtmr * (T1 + Vbd * T1 * T1);
                if truth(selfheat) {
                    dT0_dT = -T0 / NVtmr * dNVtmr_dT;
                } else {
                    dT0_dT = 0.0;
                }
                (T11, T2) = DEXP(T0);
                T11 = -T11;
                dT11_dVb = -T2 * dT0_dVb;
                if truth(selfheat) {
                    dT11_dT = -T2 * dT0_dT;
                } else {
                    dT11_dT = 0.0;
                }
            }
            T3 = WdTsi * jrec;
            Ibd2 = T3 * (T10 + T11);
            dIbd2_dVb = T3 * (dT10_dVb + dT11_dVb);
            dIbd2_dVd = -dIbd2_dVb;
            if truth(selfheat) {
                dIbd2_dT = T3 * (dT10_dT + dT11_dT) + WdTsi * (T10 + T11) * djrec_dT;
            } else {
                dIbd2_dT = 0.0;
            }
        }

        // Ibs3/Ibd3:  recombination current in neutral body
        WTsi = pParam.weff / here.nseg * model.tsi;
        if jbjt == 0.0 {
            dIbs3_dT = 0.0;
            dIbs3_dVd = dIbs3_dT;
            dIbs3_dVb = dIbs3_dVd;
            Ibs3 = dIbs3_dVb;
            dIbd3_dT = 0.0;
            dIbd3_dVd = dIbd3_dT;
            dIbd3_dVb = dIbd3_dVd;
            Ibd3 = dIbd3_dVb;
            dIbsdif_dT = 0.0;
            dIbsdif_dVb = dIbsdif_dT;
            Ibsdif = dIbsdif_dVb;
            dIbddif_dT = 0.0;
            dIbddif_dVd = dIbddif_dT;
            dIbddif_dVb = dIbddif_dVd;
            Ibddif = dIbddif_dVb;
            GcT = 0.0;
            Gcb = GcT;
            Gcd = Gcb;
            Ic = Gcd;
            here.ic = Ic;
        } else {
            Ien = WTsi * jbjt * pParam.lratio;
            if truth(selfheat) {
                dIen_dT = WTsi * djbjt_dT * pParam.lratio;
            } else {
                dIen_dT = 0.0;
            }

            // high level injection of source side
            Ehlis = Ahli * (ExpVbsNVtm - 1.0);
            if Ehlis < 1e-5 {
                dEhlis_dT = 0.0;
                dEhlis_dVb = dEhlis_dT;
                Ehlis = dEhlis_dVb;
                EhlisFactor = 1.0;
                dEhlisFactor_dT = 0.0;
                dEhlisFactor_dVb = dEhlisFactor_dT;
            } else {
                dEhlis_dVb = Ahli * dExpVbsNVtm_dVb;
                if truth(selfheat) {
                    dEhlis_dT = Ahli * dExpVbsNVtm_dT + (ExpVbsNVtm - 1.0) * dAhli_dT;
                } else {
                    dEhlis_dT = 0.0;
                }
                EhlisFactor = 1.0 / sqrt(1.0 + Ehlis);
                T0 = -0.5 * EhlisFactor / (1.0 + Ehlis);
                dEhlisFactor_dVb = T0 * dEhlis_dVb;
                if truth(selfheat) {
                    dEhlisFactor_dT = T0 * dEhlis_dT;
                } else {
                    dEhlisFactor_dT = 0.0;
                }
            }
            // high level injection of drain side
            Ehlid = Ahli * (ExpVbdNVtm - 1.0);
            if Ehlid < 1e-5 {
                dEhlid_dT = 0.0;
                dEhlid_dVd = dEhlid_dT;
                dEhlid_dVb = dEhlid_dVd;
                Ehlid = dEhlid_dVb;
                EhlidFactor = 1.0;
                dEhlidFactor_dT = 0.0;
                dEhlidFactor_dVd = dEhlidFactor_dT;
                dEhlidFactor_dVb = dEhlidFactor_dVd;
            } else {
                dEhlid_dVb = Ahli * dExpVbdNVtm_dVb;
                dEhlid_dVd = -dEhlid_dVb;
                if truth(selfheat) {
                    dEhlid_dT = Ahli * dExpVbdNVtm_dT + (ExpVbdNVtm - 1.0) * dAhli_dT;
                } else {
                    dEhlid_dT = 0.0;
                }
                EhlidFactor = 1.0 / sqrt(1.0 + Ehlid);
                T0 = -0.5 * EhlidFactor / (1.0 + Ehlid);
                dEhlidFactor_dVb = T0 * dEhlid_dVb;
                dEhlidFactor_dVd = -dEhlidFactor_dVb;
                if truth(selfheat) {
                    dEhlidFactor_dT = T0 * dEhlid_dT;
                } else {
                    dEhlidFactor_dT = 0.0;
                }
            }

            // v3.1.1 bug fix for Ibjt(L) discontinuity
            T0 = 1.0 - pParam.arfabjt;
            T1 = T0 * Ien;
            if truth(selfheat) {
                dT1_dT = T0 * dIen_dT;
            } else {
                dT1_dT = 0.0;
            }

            Ibs3 = T1 * (ExpVbsNVtm - 1.0) * EhlisFactor;
            dIbs3_dVb =
                T1 * (dExpVbsNVtm_dVb * EhlisFactor + (ExpVbsNVtm - 1.0) * dEhlisFactor_dVb);
            dIbs3_dVd = 0.0;
            if truth(selfheat) {
                dIbs3_dT = dT1_dT * (ExpVbsNVtm - 1.0) * EhlisFactor
                    + T1 * (dExpVbsNVtm_dT * EhlisFactor + (ExpVbsNVtm - 1.0) * dEhlisFactor_dT);
            } else {
                dIbs3_dT = 0.0;
            }

            Ibd3 = T1 * (ExpVbdNVtm - 1.0) * EhlidFactor;
            dIbd3_dVb =
                T1 * (dExpVbdNVtm_dVb * EhlidFactor + (ExpVbdNVtm - 1.0) * dEhlidFactor_dVb);
            dIbd3_dVd = -dIbd3_dVb;
            if truth(selfheat) {
                dIbd3_dT = dT1_dT * (ExpVbdNVtm - 1.0) * EhlidFactor
                    + T1 * (dExpVbdNVtm_dT * EhlidFactor + (ExpVbdNVtm - 1.0) * dEhlidFactor_dT);
            } else {
                dIbd3_dT = 0.0;
            }

            // effective diffusion current for capacitance calcu.
            Iendif = WTsi * jbjt * pParam.lratiodif;
            if truth(selfheat) {
                dIendif_dT = WTsi * djbjt_dT * pParam.lratiodif;
            } else {
                dIendif_dT = 0.0;
            }

            Ibsdif = Iendif * (ExpVbsNVtm - 1.0) * EhlisFactor;
            dIbsdif_dVb =
                Iendif * (dExpVbsNVtm_dVb * EhlisFactor + (ExpVbsNVtm - 1.0) * dEhlisFactor_dVb);
            if truth(selfheat) {
                dIbsdif_dT = dIendif_dT * (ExpVbsNVtm - 1.0) * EhlisFactor
                    + Iendif
                        * (dExpVbsNVtm_dT * EhlisFactor + (ExpVbsNVtm - 1.0) * dEhlisFactor_dT);
            } else {
                dIbsdif_dT = 0.0;
            }

            Ibddif = Iendif * (ExpVbdNVtm - 1.0) * EhlidFactor;
            dIbddif_dVb =
                Iendif * (dExpVbdNVtm_dVb * EhlidFactor + (ExpVbdNVtm - 1.0) * dEhlidFactor_dVb);
            dIbddif_dVd = -dIbddif_dVb;
            if truth(selfheat) {
                dIbddif_dT = dIendif_dT * (ExpVbdNVtm - 1.0) * EhlidFactor
                    + Iendif
                        * (dExpVbdNVtm_dT * EhlidFactor + (ExpVbdNVtm - 1.0) * dEhlidFactor_dT);
            } else {
                dIbddif_dT = 0.0;
            }

            // Ic: Bjt collector current
            if here.bjtoff == 1.0 || Vds == 0.0 {
                GcT = 0.0;
                Gcb = GcT;
                Gcd = Gcb;
                Ic = Gcd;
                here.ic = Ic;
            } else {
                // second order effects
                T0 = 1.0 + (Vbs + Vbd) / pParam.vearly;
                dT0_dVb = 2.0 / pParam.vearly;
                dT0_dVd = -1.0 / pParam.vearly;

                T1 = Ehlis + Ehlid;
                dT1_dVb = dEhlis_dVb + dEhlid_dVb;
                dT1_dVd = dEhlid_dVd;
                if truth(selfheat) {
                    dT1_dT = dEhlis_dT + dEhlid_dT;
                } else {
                    dT1_dT = 0.0;
                }

                T3 = sqrt(T0 * T0 + 4.0 * T1);
                dT3_dVb = 0.5 / T3 * (2.0 * T0 * dT0_dVb + 4.0 * dT1_dVb);
                dT3_dVd = 0.5 / T3 * (2.0 * T0 * dT0_dVd + 4.0 * dT1_dVd);
                if truth(selfheat) {
                    dT3_dT = 2.0 * dT1_dT / T3;
                } else {
                    dT3_dT = 0.0;
                }

                T2 = (T0 + T3) / 2.0;
                dT2_dVb = (dT0_dVb + dT3_dVb) / 2.0;
                dT2_dVd = (dT0_dVd + dT3_dVd) / 2.0;
                if truth(selfheat) {
                    dT2_dT = dT3_dT / 2.0;
                } else {
                    dT2_dT = 0.0;
                }

                if T2 < 0.1 {
                    E2ndFactor = 10.0;
                    dE2ndFactor_dT = 0.0;
                    dE2ndFactor_dVd = dE2ndFactor_dT;
                    dE2ndFactor_dVb = dE2ndFactor_dVd;
                } else {
                    E2ndFactor = 1.0 / T2;
                    dE2ndFactor_dVb = -E2ndFactor / T2 * dT2_dVb;
                    dE2ndFactor_dVd = -E2ndFactor / T2 * dT2_dVd;
                    if truth(selfheat) {
                        dE2ndFactor_dT = -E2ndFactor / T2 * dT2_dT;
                    } else {
                        dE2ndFactor_dT = 0.0;
                    }
                }

                T0 = pParam.arfabjt * Ien;
                if truth(selfheat) {
                    dT0_dT = pParam.arfabjt * dIen_dT;
                } else {
                    dT0_dT = 0.0;
                }
                Ic = T0 * (ExpVbsNVtm - ExpVbdNVtm) * E2ndFactor;
                here.ic = Ic;
                dIc_dVb = T0
                    * ((dExpVbsNVtm_dVb - dExpVbdNVtm_dVb) * E2ndFactor
                        + (ExpVbsNVtm - ExpVbdNVtm) * dE2ndFactor_dVb);
                Gcb = dIc_dVb;
                dIc_dVd = T0
                    * (-dExpVbdNVtm_dVd * E2ndFactor + (ExpVbsNVtm - ExpVbdNVtm) * dE2ndFactor_dVd);
                Gcd = dIc_dVd;
                if truth(selfheat) {
                    GcT = T0 * (dExpVbsNVtm_dT - dExpVbdNVtm_dT) * E2ndFactor
                        + dT0_dT * (ExpVbsNVtm - ExpVbdNVtm) * E2ndFactor
                        + T0 * (ExpVbsNVtm - ExpVbdNVtm) * dE2ndFactor_dT;
                } else {
                    GcT = 0.0;
                }
            }
        }

        // Ibs4/Ibd4 : tunneling
        NVtm2 = 0.026 * pParam.ntun;
        if jtun == 0.0 {
            dIbd4_dT = 0.0;
            dIbd4_dVd = dIbd4_dT;
            dIbd4_dVb = dIbd4_dVd;
            dIbs4_dT = dIbd4_dVb;
            dIbs4_dVb = dIbs4_dT;
            Ibd4 = dIbs4_dVb;
            Ibs4 = Ibd4;
        } else {
            if (pParam.vtun0 - Vbs) < 1e-3 {
                // v2.2.3 bug fix
                T1 = 1e3;
                T0 = -Vbs / NVtm2 * pParam.vtun0 * T1;
                T1 = exp(T0);
                T3 = WsTsi * jtun;
                Ibs4 = T3 * (1.0 - T1);

                dIbs4_dT = 0.0;
                dIbs4_dVb = dIbs4_dT;
            } else {
                T1 = 1.0 / (pParam.vtun0 - Vbs);
                T0 = -Vbs / NVtm2 * pParam.vtun0 * T1;
                dT0_dVb = -pParam.vtun0 / NVtm2 * (T1 + Vbs * T1 * T1);

                (T1, T2) = DEXP(T0);
                T3 = WsTsi * jtun;
                Ibs4 = T3 * (1.0 - T1);
                dIbs4_dVb = -T3 * T2 * dT0_dVb;
                if truth(selfheat) {
                    dIbs4_dT = (1.0 - T1) * WsTsi * djtun_dT;
                } else {
                    dIbs4_dT = 0.0;
                }
            }

            if (pParam.vtun0 - Vbd) < 1e-3 {
                // v2.2.3 bug fix
                T1 = 1e3;
                T0 = -Vbd / NVtm2 * pParam.vtun0 * T1;
                T1 = exp(T0);
                T3 = WdTsi * jtun;
                Ibd4 = T3 * (1.0 - T1);

                dIbd4_dT = 0.0;
                dIbd4_dVb = dIbd4_dT;
                dIbd4_dVd = 0.0;
            } else {
                T1 = 1.0 / (pParam.vtun0 - Vbd);
                T0 = -Vbd / NVtm2 * pParam.vtun0 * T1;
                dT0_dVb = -pParam.vtun0 / NVtm2 * (T1 + Vbd * T1 * T1);

                (T1, T2) = DEXP(T0);
                T3 = WdTsi * jtun;
                Ibd4 = T3 * (1.0 - T1);
                dIbd4_dVb = -T3 * T2 * dT0_dVb;

                dIbd4_dVd = -dIbd4_dVb;

                if truth(selfheat) {
                    dIbd4_dT = (1.0 - T1) * WdTsi * djtun_dT;
                } else {
                    dIbd4_dT = 0.0;
                }
            }
        }

        here.itun = -Ibd3 - Ibd4;
        Ibs = Ibs1 + Ibs2 + Ibs3 + Ibs4;
        here.ibs = Ibs;
        Ibd = Ibd1 + Ibd2 + Ibd3 + Ibd4;
        here.ibd = Ibd;

        Gjsb = dIbs1_dVb + dIbs2_dVb + dIbs3_dVb + dIbs4_dVb;
        Gjsd = dIbs3_dVd;
        if truth(selfheat) {
            GjsT = dIbs1_dT + dIbs2_dT + dIbs3_dT + dIbs4_dT;
        } else {
            GjsT = 0.0;
        }

        Gjdb = dIbd1_dVb + dIbd2_dVb + dIbd3_dVb + dIbd4_dVb;
        Gjdd = dIbd1_dVd + dIbd2_dVd + dIbd3_dVd + dIbd4_dVd;
        if truth(selfheat) {
            GjdT = dIbd1_dT + dIbd2_dT + dIbd3_dT + dIbd4_dT;
        } else {
            GjdT = 0.0;
        }
    } else {
        Gdgidlg = 0.0;
        Gdgidld = Gdgidlg;
        Idgidl = Gdgidld;
        here.igidl = Idgidl;
        Gsgidlg = 0.0;
        Isgidl = Gsgidlg;

        here.itun = 0.0;
        Ibs = 0.0;
        here.ibs = Ibs;
        Ibd = 0.0;
        here.ibd = Ibd;
        GcT = 0.0;
        Gcb = GcT;
        Gcd = Gcb;
        Ic = Gcd;
        here.ic = Ic;

        Gjsb = 0.0;
        Gjsd = 0.0;
        GjsT = 0.0;

        Gjdb = 0.0;
        Gjdd = 0.0;
        GjdT = 0.0;
    }

    // v3.0: gate-tunneling
    if model.igbMod != 0.0 || model.igcMod != 0.0 {
        Vgb = Vgs_eff - Vbs;
        dVgb_dVg = dVgs_eff_dVg;
        dVgb_dVb = -1.0;

        // Calculate Vox first
        Vfb = model.r#type * pParam.vth0 - phi - pParam.k1eff * sqrtPhi;

        T3 = Vfb - Vgs_eff + Vbs - DELTA_3;
        dT3_dVg = -dVgs_eff_dVg;
        dT3_dVd = 0.0;
        dT3_dVb = 1.0;

        if Vfb <= 0.0 {
            T0 = sqrt(T3 * T3 - 4.0 * DELTA_3 * Vfb);
            dT0_dVg = 1.0 / (2.0 * T0) * 2.0 * T3 * dT3_dVg;
            dT0_dVb = 0.5 * (1.0 / T0) * 2.0 * T3 * dT3_dVb;
        } else {
            T0 = sqrt(T3 * T3 + 4.0 * DELTA_3 * Vfb);
            dT0_dVg = 1.0 / (2.0 * T0) * 2.0 * T3 * dT3_dVg;
            dT0_dVb = 0.5 * (1.0 / T0) * 2.0 * T3 * dT3_dVb;
        }

        Vfbeff = Vfb - 0.5 * (T3 + T0);
        dVfbeff_dVg = -0.5 * (dT3_dVg + dT0_dVg);
        dVfbeff_dVb = -0.5 * (dT3_dVb + dT0_dVb);

        Voxacc = Vfb - Vfbeff;
        dVoxacc_dVg = -dVfbeff_dVg;
        dVoxacc_dVd = 0.0;
        dVoxacc_dVb = -dVfbeff_dVb;
        if Voxacc < 0.0 {
            dVoxacc_dVb = 0.0;
            dVoxacc_dVg = dVoxacc_dVb;
            Voxacc = dVoxacc_dVg;
        }

        T0 = Vgs_eff - Vgsteff - Vfbeff - Vbseff;
        dT0_dVg = dVgs_eff_dVg - dVgsteff_dVg - dVfbeff_dVg - dVbseff_dVg;
        // v3.0
        dT0_dVd = -dVgsteff_dVd - dVbseff_dVd;
        // v3.0
        dT0_dVb = -dVgsteff_dVb - dVfbeff_dVb - dVbseff_dVb;
        // v3.0
        dT0_dVe = -dVgsteff_dVe - dVbseff_dVe;

        if truth(selfheat) {
            dT0_dT = -dVgsteff_dT - dVbseff_dT;
        }
        // v3.0

        if pParam.k1eff == 0.0 {
            dVoxdepinv_dT = 0.0;
            dVoxdepinv_dVb = dVoxdepinv_dT;
            dVoxdepinv_dVd = dVoxdepinv_dVb;
            dVoxdepinv_dVg = dVoxdepinv_dVd;
            Voxdepinv = dVoxdepinv_dVg;
        } else {
            if T0 < 0.0 {
                T1 = T0 / pParam.k1eff;
                dT1_dVg = dT0_dVg / pParam.k1eff;
                dT1_dVd = dT0_dVd / pParam.k1eff;
                dT1_dVb = dT0_dVb / pParam.k1eff;
                dT1_dVe = dT0_dVe / pParam.k1eff;
                // v3.0
                if truth(selfheat) {
                    dT1_dT = dT0_dT / pParam.k1eff;
                }
            } else {
                T1 = pParam.k1eff / 2.0
                    * (-1.0 + sqrt(1.0 + 4.0 * T0 / pParam.k1eff / pParam.k1eff));
                T2 = pParam.k1eff / 2.0 * 0.5 / sqrt(1.0 + 4.0 * T0 / pParam.k1eff / pParam.k1eff)
                    * 4.0
                    / pParam.k1eff
                    / pParam.k1eff;
                dT1_dVg = T2 * dT0_dVg;
                dT1_dVd = T2 * dT0_dVd;
                dT1_dVb = T2 * dT0_dVb;
                dT1_dVe = T2 * dT0_dVe;
                // v3.0
                if truth(selfheat) {
                    dT1_dT = T2 * dT0_dT;
                }
            }

            Voxdepinv = Vgs_eff - (T1 * T1 + Vbs) - Vfb;
            dVoxdepinv_dVg = dVgs_eff_dVg - (2.0 * T1 * dT1_dVg);
            dVoxdepinv_dVd = -(2.0 * T1 * dT1_dVd);
            dVoxdepinv_dVb = -(2.0 * T1 * dT1_dVb + 1.0);
            dVoxdepinv_dVe = -(2.0 * T1 * dT1_dVe);
            // v3.0
            if truth(selfheat) {
                dVoxdepinv_dT = -(2.0 * T1 * dT1_dT);
            }
        }
    }

    // gate-channel tunneling component
    if truth(model.igcMod) {
        T0 = Vtm * pParam.nigc;
        VxNVt = (Vgs_eff - model.r#type * pParam.vth0) / T0;
        // Vth instead of Vth0 may be used
        if VxNVt > EXPL_THRESHOLD {
            Vaux = Vgs_eff - model.r#type * pParam.vth0;
            dVaux_dVg = dVgs_eff_dVg;
            dVaux_dVd = 0.0;
            dVaux_dVb = 0.0;
        } else if VxNVt < -EXPL_THRESHOLD {
            Vaux = T0 * log(1.0 + MIN_EXPL);
            dVaux_dVb = 0.0;
            dVaux_dVd = dVaux_dVb;
            dVaux_dVg = dVaux_dVd;
        } else {
            ExpVxNVt = exp(VxNVt);
            Vaux = T0 * log(1.0 + ExpVxNVt);
            dVaux_dVg = ExpVxNVt / (1.0 + ExpVxNVt);
            dVaux_dVd = -dVaux_dVg * 0.0;
            dVaux_dVb = -dVaux_dVg * 0.0;
            dVaux_dVg *= dVgs_eff_dVg;
        }

        T2 = Vgs_eff * Vaux;
        dT2_dVg = dVgs_eff_dVg * Vaux + Vgs_eff * dVaux_dVg;
        dT2_dVd = Vgs_eff * dVaux_dVd;
        dT2_dVb = Vgs_eff * dVaux_dVb;

        T11 = pParam.Aechvb;
        T12 = pParam.Bechvb;
        T3 = pParam.aigc * pParam.cigc - pParam.bigc;
        T4 = pParam.bigc * pParam.cigc;
        T5 = T12 * (pParam.aigc + T3 * Voxdepinv - T4 * Voxdepinv * Voxdepinv);

        if T5 > EXPL_THRESHOLD {
            T6 = MAX_EXPL;
            dT6_dVb = 0.0;
            dT6_dVd = dT6_dVb;
            dT6_dVg = dT6_dVd;
        } else if T5 < -EXPL_THRESHOLD {
            T6 = MIN_EXPL;
            dT6_dVb = 0.0;
            dT6_dVd = dT6_dVb;
            dT6_dVg = dT6_dVd;
        } else {
            T6 = exp(T5);
            dT6_dVg = T6 * T12 * (T3 - 2.0 * T4 * Voxdepinv);
            dT6_dVd = dT6_dVg * dVoxdepinv_dVd;
            dT6_dVb = dT6_dVg * dVoxdepinv_dVb;
            dT6_dVg *= dVoxdepinv_dVg;
        }

        Igc = T11 * T2 * T6;
        dIgc_dVg = T11 * (T2 * dT6_dVg + T6 * dT2_dVg);
        dIgc_dVd = T11 * (T2 * dT6_dVd + T6 * dT2_dVd);
        dIgc_dVb = T11 * (T2 * dT6_dVb + T6 * dT2_dVb);

        T7 = -pParam.pigcd * Vds;
        T8 = T7 * T7 + 2.0e-4;
        dT8_dVd = -2.0 * pParam.pigcd * T7;
        if T7 > EXPL_THRESHOLD {
            T9 = MAX_EXPL;
            dT9_dVd = 0.0;
        } else if T7 < -EXPL_THRESHOLD {
            T9 = MIN_EXPL;
            dT9_dVd = 0.0;
        } else {
            T9 = exp(T7);
            dT9_dVd = -T9 * pParam.pigcd;
        }

        T0 = T8 * T8;
        T1 = T9 - 1.0 + 1.0e-4;
        T10 = (T1 - T7) / T8;
        dT10_dVd = ((pParam.pigcd + dT9_dVd) * T8 - (T1 - T7) * dT8_dVd) / T0;
        Igcs = Igc * T10;
        dIgcs_dVg = dIgc_dVg * T10;
        dIgcs_dVd = dIgc_dVd * T10 + Igc * dT10_dVd;
        dIgcs_dVb = dIgc_dVb * T10;

        T1 = T9 - 1.0 - 1.0e-4;
        T10 = (T7 * T9 - T1) / T8;
        dT10_dVd = (-pParam.pigcd * T9 + (T7 - 1.0) * dT9_dVd - T10 * dT8_dVd) / T8;
        Igcd = Igc * T10;
        dIgcd_dVg = dIgc_dVg * T10;
        dIgcd_dVd = dIgc_dVd * T10 + Igc * dT10_dVd;
        dIgcd_dVb = dIgc_dVb * T10;

        here.Igcs = Igcs;
        here.gIgcsg = dIgcs_dVg;
        here.gIgcsd = dIgcs_dVd;
        here.gIgcsb = dIgcs_dVb * dVbseff_dVb;
        here.Igcd = Igcd;
        here.gIgcdg = dIgcd_dVg;
        here.gIgcdd = dIgcd_dVd;
        here.gIgcdb = dIgcd_dVb * dVbseff_dVb;

        T0 = vgs - pParam.vfbsd;
        vgs_eff = sqrt(T0 * T0 + 1.0e-4);
        dvgs_eff_dvg = T0 / vgs_eff;

        T2 = vgs * vgs_eff;
        dT2_dVg = vgs * dvgs_eff_dvg + vgs_eff;
        T11 = pParam.AechvbEdge;
        T12 = pParam.BechvbEdge;
        T3 = pParam.aigsd * pParam.cigsd - pParam.bigsd;
        T4 = pParam.bigsd * pParam.cigsd;
        T5 = T12 * (pParam.aigsd + T3 * vgs_eff - T4 * vgs_eff * vgs_eff);
        if T5 > EXPL_THRESHOLD {
            T6 = MAX_EXPL;
            dT6_dVg = 0.0;
        } else if T5 < -EXPL_THRESHOLD {
            T6 = MIN_EXPL;
            dT6_dVg = 0.0;
        } else {
            T6 = exp(T5);
            dT6_dVg = T6 * T12 * (T3 - 2.0 * T4 * vgs_eff) * dvgs_eff_dvg;
        }
        Igs = T11 * T2 * T6;
        dIgs_dVg = T11 * (T2 * dT6_dVg + T6 * dT2_dVg);
        dIgs_dVs = -dIgs_dVg;

        T0 = vgd - pParam.vfbsd;
        vgd_eff = sqrt(T0 * T0 + 1.0e-4);
        dvgd_eff_dvg = T0 / vgd_eff;

        T2 = vgd * vgd_eff;
        dT2_dVg = vgd * dvgd_eff_dvg + vgd_eff;
        T5 = T12 * (pParam.aigsd + T3 * vgd_eff - T4 * vgd_eff * vgd_eff);
        if T5 > EXPL_THRESHOLD {
            T6 = MAX_EXPL;
            dT6_dVg = 0.0;
        } else if T5 < -EXPL_THRESHOLD {
            T6 = MIN_EXPL;
            dT6_dVg = 0.0;
        } else {
            T6 = exp(T5);
            dT6_dVg = T6 * T12 * (T3 - 2.0 * T4 * vgd_eff) * dvgd_eff_dvg;
        }
        Igd = T11 * T2 * T6;
        dIgd_dVg = T11 * (T2 * dT6_dVg + T6 * dT2_dVg);
        dIgd_dVd = -dIgd_dVg;

        here.Igs = Igs;
        here.gIgsg = dIgs_dVg;
        here.gIgss = dIgs_dVs;
        here.Igd = Igd;
        here.gIgdg = dIgd_dVg;
        here.gIgdd = dIgd_dVd;
    } else {
        here.gIgcsb = 0.0;
        here.gIgcsd = here.gIgcsb;
        here.gIgcsg = here.gIgcsd;
        here.Igcs = here.gIgcsg;
        here.gIgcdb = 0.0;
        here.gIgcdd = here.gIgcdb;
        here.gIgcdg = here.gIgcdd;
        here.Igcd = here.gIgcdg;
        here.gIgss = 0.0;
        here.gIgsg = here.gIgss;
        here.Igs = here.gIgsg;
        here.gIgdd = 0.0;
        here.gIgdg = here.gIgdd;
        here.Igd = here.gIgdg;
    }

    here.gIgcss = -(here.gIgcsg + here.gIgcsd + here.gIgcsb);
    here.gIgcds = -(here.gIgcdg + here.gIgcdd + here.gIgcdb);
    // gate-body tunneling component
    if model.igbMod != 0.0 && here.soiMod != 2.0 {
        OxideRatio = pParam.oxideRatio;

        Vox = Voxdepinv;
        // Voxeff is Vox limited below Voxh
        T0 = model.voxh;
        T1 = T0 - Vox - model.deltavox;
        T3 = sqrt(T1 * T1 + 4.0 * model.deltavox * T0);
        Voxeff = T0 - 0.5 * (T1 + T3);
        dVoxeff_dVox = 0.5 * (1.0 + T1 / T3);

        Vox = Voxeff;
        dVox_dVg = dVoxdepinv_dVg * dVoxeff_dVox;
        dVox_dVd = dVoxdepinv_dVd * dVoxeff_dVox;
        dVox_dVb = dVoxdepinv_dVb * dVoxeff_dVox;
        dVox_dVe = dVoxdepinv_dVe * dVoxeff_dVox;
        // v3.0
        dVox_dT = dVoxdepinv_dT * dVoxeff_dVox;

        T0 = (Vox - model.ebg) / model.vevb;
        if truth(selfheat) {
            dT0_dT = dVox_dT / model.vevb;
        }

        (T1, T2) = DEXP(T0);
        // T1=exp(T0), T2=dT1_dT0
        if truth(selfheat) {
            dT1_dT = T2 * dT0_dT;
        }

        Vaux = model.vevb * log(1.0 + T1);
        dVaux_dVg = T2 / (1.0 + T1) * dVox_dVg;
        dVaux_dVd = T2 / (1.0 + T1) * dVox_dVd;
        dVaux_dVb = T2 / (1.0 + T1) * dVox_dVb;
        dVaux_dVe = T2 / (1.0 + T1) * dVox_dVe;
        // v3.0
        if truth(selfheat) {
            dVaux_dT = T2 / (1.0 + T1) * dVox_dT;
        }

        if model.vgb1 != 0.0 {
            T0 = 1.0 - Vox / model.vgb1;
            dT0_dVox = -1.0 / model.vgb1;
            if truth(selfheat) {
                dT0_dT = -dVox_dT / model.vgb1;
            }
        } else {
            T0 = 1.0;
            dT0_dT = 0.0;
            dT0_dVox = dT0_dT;
        }

        if T0 < 0.01 {
            T0 = 0.01;
            dT0_dT = 0.0;
            dT0_dVox = dT0_dT;
        }

        // v2.2.3 bug fix
        T1 = Leff * Weff * 3.7622e-7 * OxideRatio / here.nseg;

        T2 = -3.1051e10 * model.toxqm;
        T3 = pParam.alphaGB1;
        T4 = pParam.betaGB1;

        T6 = T2 * (T3 - T4 * Vox) / T0;
        if truth(selfheat) {
            dT6_dT = -T2 * T4 * dVox_dT / T0 - T6 / T0 * dT0_dT;
        }

        (T5, T7) = DEXP(T6);
        // T5=exp(T6), T7=dT5_dT6
        dT5_dVg = -T7 * dVox_dVg * T2 / T0 * (T4 + (T3 - T4 * Vox) / T0 * dT0_dVox);
        dT5_dVd = -T7 * dVox_dVd * T2 / T0 * (T4 + (T3 - T4 * Vox) / T0 * dT0_dVox);
        dT5_dVb = -T7 * dVox_dVb * T2 / T0 * (T4 + (T3 - T4 * Vox) / T0 * dT0_dVox);
        dT5_dVe = -T7 * dVox_dVe * T2 / T0 * (T4 + (T3 - T4 * Vox) / T0 * dT0_dVox);
        // v3.0
        if truth(selfheat) {
            dT5_dT = T7 * dT6_dT;
        }
        Igb1 = T1 * Vgb * Vaux * T5;
        dIgb1_dVg = T1 * (Vgb * Vaux * dT5_dVg + dVgb_dVg * Vaux * T5 + Vgb * T5 * dVaux_dVg);
        dIgb1_dVd = T1 * (Vgb * Vaux * dT5_dVd + Vgb * T5 * dVaux_dVd);
        dIgb1_dVb = T1 * (Vgb * Vaux * dT5_dVb + dVgb_dVb * Vaux * T5 + Vgb * T5 * dVaux_dVb);
        dIgb1_dVe = T1 * (Vgb * Vaux * dT5_dVe + Vgb * T5 * dVaux_dVe);
        // v3.0
        if truth(selfheat) {
            dIgb1_dT = T1 * Vgb * (Vaux * dT5_dT + T5 * dVaux_dT);
        } else {
            dIgb1_dT = 0.0;
        }

        Vox = Voxacc;
        // Voxeff is Vox limited below Voxh
        T0 = model.voxh;
        T1 = T0 - Vox - model.deltavox;
        T3 = sqrt(T1 * T1 + 4.0 * model.deltavox * T0);
        Voxeff = T0 - 0.5 * (T1 + T3);
        dVoxeff_dVox = 0.5 * (1.0 + T1 / T3);

        Vox = Voxeff;
        dVox_dVg = dVoxacc_dVg * dVoxeff_dVox;
        dVox_dVd = dVoxacc_dVd * dVoxeff_dVox;
        dVox_dVb = dVoxacc_dVb * dVoxeff_dVox;
        dVox_dT = 0.0;

        T0 = (-Vgb + (Vfb)) / model.vecb;
        if truth(selfheat) {
            dT0_dT = 0.0;
        }

        (T1, T2) = DEXP(T0);
        // T1=exp(T0), T2=dT1_dT0
        if truth(selfheat) {
            dT1_dT = 0.0;
        }

        Vaux = model.vecb * log(1.0 + T1);
        dVaux_dVg = -T2 / (1.0 + T1);
        dVaux_dVd = 0.0;
        dVaux_dVb = -dVaux_dVg;
        if truth(selfheat) {
            dVaux_dT = 0.0;
        }

        if model.vgb2 != 0.0 {
            T0 = 1.0 - Vox / model.vgb2;
            dT0_dVox = -1.0 / model.vgb2;
            if truth(selfheat) {
                dT0_dT = -dVox_dT / model.vgb2;
            }
        } else {
            T0 = 1.0;
            dT0_dT = 0.0;
            dT0_dVox = dT0_dT;
        }

        if T0 < 0.01 {
            T0 = 0.01;
            dT0_dT = 0.0;
            dT0_dVox = dT0_dT;
        }

        // v2.2.3 bug fix
        T1 = Leff * Weff * 4.9758e-7 * OxideRatio / here.nseg;

        T2 = -2.357e10 * model.toxqm;
        T3 = pParam.alphaGB2;
        T4 = pParam.betaGB2;

        T6 = T2 * (T3 - T4 * Vox) / T0;
        if truth(selfheat) {
            dT6_dT = -T2 * T4 * dVox_dT / T0 - T6 / T0 * dT0_dT;
        }

        (T5, T7) = DEXP(T6);
        // T5=exp(T6), T7=dT5_dT6
        dT5_dVg = -T7 * dVox_dVg * T2 / T0 * (T4 + (T3 - T4 * Vox) / T0 * dT0_dVox);
        dT5_dVd = -T7 * dVox_dVd * T2 / T0 * (T4 + (T3 - T4 * Vox) / T0 * dT0_dVox);
        dT5_dVb = -T7 * dVox_dVb * T2 / T0 * (T4 + (T3 - T4 * Vox) / T0 * dT0_dVox);
        if truth(selfheat) {
            dT5_dT = T7 * dT6_dT;
        }

        Igb2 = T1 * Vgb * Vaux * T5;
        dIgb2_dVg = T1 * (Vgb * Vaux * dT5_dVg + dVgb_dVg * Vaux * T5 + Vgb * T5 * dVaux_dVg);
        dIgb2_dVd = T1 * (Vgb * Vaux * dT5_dVd + Vgb * T5 * dVaux_dVd);
        dIgb2_dVb = T1 * (Vgb * Vaux * dT5_dVb + dVgb_dVb * Vaux * T5 + Vgb * T5 * dVaux_dVb);
        if truth(selfheat) {
            dIgb2_dT = T1 * Vgb * (Vaux * dT5_dT + T5 * dVaux_dT);
        } else {
            dIgb2_dT = 0.0;
        }

        // Igb1 dominates in inversion region, while Igb2 doninates in accumulation
        // v2.2.3 bug fix for residue at low Vgb
        if Vgb >= 0.0 {
            Igb = Igb1;
            dIgb_dVg = dIgb1_dVg;
            dIgb_dVd = dIgb1_dVd;
            dIgb_dVb = dIgb1_dVb;
            dIgb_dVe = dIgb1_dVe;
            // v3.0
            dIgb_dT = dIgb1_dT;
        } else {
            Igb = Igb2;
            dIgb_dVg = dIgb2_dVg;
            dIgb_dVd = dIgb2_dVd;
            dIgb_dVb = dIgb2_dVb;
            dIgb_dVe = 0.0;
            // v3.0
            dIgb_dT = dIgb2_dT;
        }
    } else {
        Igb = 0.0;
        dIgb_dVg = 0.0;
        dIgb_dVd = 0.0;
        dIgb_dVb = 0.0;
        dIgb_dVe = 0.0;
        // v3.0
        dIgb_dT = 0.0;
    }

    here.ig = Igb;
    here.gigg = dIgb_dVg;
    here.gigd = dIgb_dVd;
    here.gigb = dIgb_dVb;
    here.gige = dIgb_dVe;
    // v3.0
    here.gigs = -(dIgb_dVg + dIgb_dVd + dIgb_dVb + dIgb_dVe);
    // v3.0
    here.gigT = dIgb_dT;
    // end of gate-body tunneling
    // end of v3.0 gate-tunneling

    // v3.1
    if here.soiMod != 2.0 {
        // calculate substrate current Iii
        if pParam.alpha0 <= 0.0 {
            GiiT = 0.0;
            Giid = GiiT;
            Giib = Giid;
            Giig = Giib;
            Giie = 0.0;
            // v3.0
            Iii = 0.0;
            here.iii = Iii;
        } else {
            Vdsatii0 = pParam.vdsatii0 * (1.0 + model.tii * (TempRatio - 1.0)) - pParam.lii / Leff;
            if truth(selfheat) {
                dVdsatii0_dT = pParam.vdsatii0 * model.tii * dTempRatio_dT;
            } else {
                dVdsatii0_dT = 0.0;
            }

            // Calculate VgsStep
            T0 = pParam.esatii * Leff;
            // v3.0 bug fix: T0 is dimentionless (i.e., scaled by 1V)
            T1 = pParam.sii0 * T0 / (1.0 + T0);

            T0 = 1.0 / (1.0 + pParam.sii1 * Vgsteff);
            if truth(selfheat) {
                dT0_dT = -pParam.sii1 * T0 * T0 * dVgsteff_dT;
            } else {
                dT0_dT = 0.0;
            }
            T3 = T0 + pParam.sii2;
            T4 = Vgst * pParam.sii1 * T0 * T0;
            T2 = Vgst * T3;
            dT2_dVg = T3 * (dVgst_dVg - dVth_dVb * dVbseff_dVg) - T4 * dVgsteff_dVg;
            // v3.0
            dT2_dVb = T3 * dVgst_dVb * dVbseff_dVb - T4 * dVgsteff_dVb;
            dT2_dVe = T3 * dVgst_dVb * dVbseff_dVe - T4 * dVgsteff_dVe;
            // v3.0
            dT2_dVd = T3 * (dVgst_dVd - dVth_dVb * dVbseff_dVd) - T4 * dVgsteff_dVd;
            // v3.0
            if truth(selfheat) {
                dT2_dT = -(dVth_dT + dVth_dVb * dVbseff_dT) * T3 + Vgst * dT0_dT;
                // v3.0
            } else {
                dT2_dT = 0.0;
            }

            T3 = 1.0 / (1.0 + pParam.siid * Vds);
            dT3_dVd = -pParam.siid * T3 * T3;

            VgsStep = T1 * T2 * T3;
            if truth(selfheat) {
                dVgsStep_dT = T1 * T3 * dT2_dT;
            } else {
                dVgsStep_dT = 0.0;
            }
            Vdsatii = Vdsatii0 + VgsStep;
            Vdiff = Vds - Vdsatii;
            dVdiff_dVg = -T1 * T3 * dT2_dVg;
            dVdiff_dVb = -T1 * T3 * dT2_dVb;
            dVdiff_dVe = -T1 * T3 * dT2_dVe;
            // v3.0
            dVdiff_dVd = 1.0 - T1 * (T3 * dT2_dVd + T2 * dT3_dVd);
            if truth(selfheat) {
                dVdiff_dT = -(dVdsatii0_dT + dVgsStep_dT);
            } else {
                dVdiff_dT = 0.0;
            }

            T0 = pParam.beta2 + pParam.beta1 * Vdiff + pParam.beta0 * Vdiff * Vdiff;
            if T0 < 1e-5 {
                T0 = 1e-5;
                dT0_dT = 0.0;
                dT0_dVb = dT0_dT;
                dT0_dVd = dT0_dVb;
                dT0_dVg = dT0_dVd;
                dT0_dVe = 0.0;
                // v3.0
            } else {
                T1 = pParam.beta1 + 2.0 * pParam.beta0 * Vdiff;
                dT0_dVg = T1 * dVdiff_dVg;
                dT0_dVb = T1 * dVdiff_dVb;
                dT0_dVd = T1 * dVdiff_dVd;
                dT0_dVe = T1 * dVdiff_dVe;
                // v3.0
                if truth(selfheat) {
                    dT0_dT = T1 * dVdiff_dT;
                } else {
                    dT0_dT = 0.0;
                }
            }

            if T0 < Vdiff / EXPL_THRESHOLD && Vdiff > 0.0 {
                Ratio = pParam.alpha0 * MAX_EXPL;
                dRatio_dT = 0.0;
                dRatio_dVd = dRatio_dT;
                dRatio_dVb = dRatio_dVd;
                dRatio_dVg = dRatio_dVb;
                dRatio_dVe = 0.0;
                // v3.0
            } else if T0 < -Vdiff / EXPL_THRESHOLD && Vdiff < 0.0 {
                Ratio = pParam.alpha0 * MIN_EXPL;
                dRatio_dT = 0.0;
                dRatio_dVd = dRatio_dT;
                dRatio_dVb = dRatio_dVd;
                dRatio_dVg = dRatio_dVb;
                dRatio_dVe = 0.0;
                // v3.0
            } else {
                Ratio = pParam.alpha0 * exp(Vdiff / T0);
                T1 = Ratio / T0 / T0;
                dRatio_dVg = T1 * (T0 * dVdiff_dVg - Vdiff * dT0_dVg);
                dRatio_dVb = T1 * (T0 * dVdiff_dVb - Vdiff * dT0_dVb);
                dRatio_dVd = T1 * (T0 * dVdiff_dVd - Vdiff * dT0_dVd);
                // v3.0
                dRatio_dVe = T1 * (T0 * dVdiff_dVe - Vdiff * dT0_dVe);

                if truth(selfheat) {
                    dRatio_dT = T1 * (T0 * dVdiff_dT - Vdiff * dT0_dT);
                } else {
                    dRatio_dT = 0.0;
                }
            }

            // Avoid too high ratio
            if Ratio > 10.0 {
                Ratio = 10.0;
                dRatio_dT = 0.0;
                dRatio_dVd = dRatio_dT;
                dRatio_dVb = dRatio_dVd;
                dRatio_dVg = dRatio_dVb;
                dRatio_dVe = 0.0;
                // v3.0
            }

            T0 = Ids + pParam.fbjtii * Ic;
            Iii = Ratio * T0;
            here.iii = Iii;
            Giig = Ratio * Gm + T0 * dRatio_dVg;
            Giib = Ratio * (Gmb + pParam.fbjtii * Gcb) + T0 * dRatio_dVb;
            Giid = Ratio * (Gds + pParam.fbjtii * Gcd) + T0 * dRatio_dVd;
            // v3.0
            Giie = Ratio * Gme + T0 * dRatio_dVe;

            if truth(selfheat) {
                GiiT = Ratio * (GmT + pParam.fbjtii * GcT) + T0 * dRatio_dT;
            } else {
                GiiT = 0.0;
            }
        }

        // Current through body resistor
        // Current going out is +ve
        if here.bodyMod == 0.0 || here.bodyMod == 2.0 {
            Gbpps = 0.0;
            Gbpbs = Gbpps;
            Ibp = Gbpbs;
        } else {
            // here->B3SOIbodyMod == 1
            if pParam.rbody < 1e-3 {
                if here.rbodyext <= 1e-3 {
                    T0 = 1.0 / 1e-3;
                    // 3.2 bug fix
                } else {
                    T0 = 1.0 / here.rbodyext;
                }
                Ibp = Vbp * T0;
                Gbpbs = T0 * dVbp_dVb;
                Gbpps = -T0 * dVbp_dVb;
            } else {
                Gbpbs = 1.0 / (pParam.rbody + here.rbodyext);
                Ibp = Vbp * Gbpbs;
                Gbpps = -Gbpbs;
            }
        }

        here.ibp = Ibp;
        here.gbpbs = Gbpbs;
        here.gbpps = Gbpps;
        here.gbpT = 0.0;
        here.cbodcon = Ibp - (Gbpbs * Vbs + Gbpps * Vps);
    } else {
        GiiT = 0.0;
        Giie = GiiT;
        Giid = Giie;
        Giib = Giid;
        Giig = Giib;
        Iii = 0.0;
        here.iii = Iii;

        Ibp = 0.0;
        here.ibp = Ibp;
        here.gbpbs = 0.0;
        here.cbodcon = 0.0;
        here.gbpT = here.cbodcon;
        here.gbpps = here.gbpT;
        Gbpps = 0.0;
        Gbpbs = Gbpps;
    }
    // v3.1

    // Current going out of drainprime node into the drain of device
    // "node" means the SPICE circuit node

    here.cdrain = Ids + Ic;
    here.cd = Ids + Ic - Ibd + Iii + Idgidl;
    here.cb = Ibs + Ibd + Ibp - Iii - Idgidl - Isgidl - Igb;

    here.gds = Gds + Gcd;
    here.gm = Gm;
    here.gmbs = Gmb + Gcb;
    // v3.0
    here.gme = Gme;

    // v3.1 wanh added Rg for RF
    // Calculate Rg
    if here.rgateMod > 1.0 {
        T9 = pParam.xrcrg2 * model.vtm;
        T0 = T9 * beta;
        dT0_dVd = (dbeta_dVd + dbeta_dVg * dVgsteff_dVd) * T9;
        dT0_dVb = (dbeta_dVb + dbeta_dVg * dVgsteff_dVb) * T9;
        dT0_dVg = dbeta_dVg * T9;

        here.gcrg = pParam.xrcrg1 * (T0 + Ids);
        here.gcrgd = pParam.xrcrg1 * (dT0_dVd + tmp1);
        here.gcrgb = pParam.xrcrg1 * (dT0_dVb + tmp2) * dVbseff_dVb;
        here.gcrgg = pParam.xrcrg1 * (dT0_dVg + tmp3) * dVgsteff_dVg;

        if here.rgateMod == 2.0 {
            T10 = here.grgeltd * here.grgeltd;
            T11 = here.grgeltd + here.gcrg;
            here.gcrg = here.grgeltd * here.gcrg / T11;
            T12 = T10 / T11 / T11;
            here.gcrgg *= T12;
            here.gcrgd *= T12;
            here.gcrgb *= T12;
        }

        here.gcrgs = -(here.gcrgg + here.gcrgd + here.gcrgb);
    }
    // v3.1 wanh added Rg for RF end

    if truth(selfheat) {
        here.gmT = GmT + GcT;
    } else {
        here.gmT = 0.0;
    }

    // note that sign is switched because power flows out
    // of device into the temperature node.
    // Currently ommit self-heating due to bipolar current
    // because it can cause convergence problem

    here.gtempg = -Gm * Vds;
    here.gtempb = -Gmb * Vds;
    // v3.0
    here.gtempe = -Gme * Vds;

    here.gtempT = -GmT * Vds;
    here.gtempd = -Gds * Vds - Ids;
    here.cth = -Ids * Vds
        - model.r#type
            * (here.gtempg * Vgs + here.gtempb * Vbs + here.gtempe * Ves + here.gtempd * Vds)
        - here.gtempT * delTemp;
    // v3.0

    // Body current which flows into drainprime node from the drain of device

    here.gjdb = Gjdb - Giib;
    here.gjdd = Gjdd - (Giid + Gdgidld);
    here.gjdg = -(Giig + Gdgidlg);
    // v3.0
    here.gjde = -Giie;

    if truth(selfheat) {
        here.gjdT = GjdT - GiiT;
    } else {
        here.gjdT = 0.0;
    }
    here.cjd = Ibd
        - Iii
        - Idgidl
        - (here.gjdb * Vbs
            + here.gjdd * Vds
            + here.gjdg * Vgs
            + here.gjde * Ves
            + here.gjdT * delTemp);
    // v3.0

    // Body current which flows into sourceprime node from the source of device

    here.gjsb = Gjsb;
    here.gjsd = Gjsd;
    here.gjsg = -Gsgidlg;
    if truth(selfheat) {
        here.gjsT = GjsT;
    } else {
        here.gjsT = 0.0;
    }
    here.cjs =
        Ibs - Isgidl - (here.gjsb * Vbs + here.gjsd * Vds + here.gjsg * Vgs + here.gjsT * delTemp);

    // Current flowing into body node

    here.gbbs = Giib - Gjsb - Gjdb - Gbpbs;
    here.gbgs = Giig + Gdgidlg + Gsgidlg;
    here.gbds = Giid + Gdgidld - Gjsd - Gjdd;
    // v3.0
    here.gbes = Giie;

    here.gbps = -Gbpps;
    if truth(selfheat) {
        here.gbT = GiiT - GjsT - GjdT;
    } else {
        here.gbT = 0.0;
    }

    here.cbody = Iii + Idgidl + Isgidl - Ibs - Ibd - Ibp + Igb
        - ((here.gbbs + dIgb_dVb) * Vbs
            + (here.gbgs + dIgb_dVg) * Vgs
            + (here.gbds + dIgb_dVd) * Vds
            + here.gbps * Vps
            + (here.gbes + dIgb_dVe) * Ves
            + (here.gbT + dIgb_dT) * delTemp);
    // v3.0

    here.cgate = Igb
        - (dIgb_dVb * Vbs + dIgb_dVe * Ves + dIgb_dVg * Vgs + dIgb_dVd * Vds + dIgb_dT * delTemp);
    // v3.0

    // Calculate Qinv for Noise analysis

    T1 = Vgsteff * (1.0 - 0.5 * Abulk * Vdseff / Vgst2Vtm);
    here.qinv = -model.cox * pParam.weff * Leff * T1;

    // Begin CV (charge) model

    if model.xpart < 0.0 || !(truth(ChargeComputationNeeded)) {
        qsub = 0.0;
        qbody = qsub;
        qsrc = qbody;
        qdrn = qsrc;
        qgate = qdrn;
        // v2.2.3 bug fix
        here.cgdb = 0.0;
        here.cgsb = here.cgdb;
        here.cggb = here.cgsb;
        here.cddb = 0.0;
        here.cdsb = here.cddb;
        here.cdgb = here.cdsb;
        here.cbdb = 0.0;
        here.cbsb = here.cbdb;
        here.cbgb = here.cbsb;
    } else {
        CoxWL = model.cox * (pParam.weffCV / here.nseg * pParam.leffCV + here.agbcp);
        CoxWLb =
            model.fbody * model.cox * (pParam.weffCV / here.nseg * pParam.leffCVb + here.agbcp);

        // v3.2 Seperate VgsteffCV with noff
        noff = n * pParam.noff;
        dnoff_dVd = pParam.noff * dn_dVd;
        dnoff_dVb = pParam.noff * dn_dVb;

        if VgstNVt > -EXPL_THRESHOLD && VgstNVt < EXPL_THRESHOLD {
            ExpVgst *= ExpVgst;
            ExpVgst *= exp(-(pParam.delvt / (noff * Vtm)));
            Vgsteff = noff * Vtm * log(1.0 + ExpVgst);
            T0 = ExpVgst / (1.0 + ExpVgst);
            T1 = -T0 * (dVth_dVb + (Vgst - pParam.delvt) / noff * dnoff_dVb)
                + Vgsteff / noff * dnoff_dVb;
            dVgsteff_dVd = -T0 * (dVth_dVd + dVth_dVb * dVbseff_dVd + Vgst / noff * dnoff_dVd)
                + Vgsteff / noff * dnoff_dVd;
            dVgsteff_dVg = T0 * (dVgs_eff_dVg - dVth_dVb * dVbseff_dVg);
            dVgsteff_dVb = T1 * dVbseff_dVb;
            dVgsteff_dVe = T1 * dVbseff_dVe;
            if truth(selfheat) {
                dVgsteff_dT = -T0
                    * (dVth_dT + dVth_dVb * dVbseff_dT + (Vgst - pParam.delvt) / Temp)
                    + Vgsteff / Temp;
            } else {
                dVgsteff_dT = 0.0;
            }
        }
        // v3.2

        if model.capMod == 2.0 {
            // v3.1
            if here.soiMod == 2.0 {
                dQac0_dT = 0.0;
                dQac0_dVb = dQac0_dT;
                dQac0_dVd = dQac0_dVb;
                dQac0_dVrg = dQac0_dVd;
                Qac0 = dQac0_dVrg;
                dQsub0_dT = 0.0;
                dQsub0_dVb = dQsub0_dT;
                dQsub0_dVd = dQsub0_dVb;
                dQsub0_dVg = dQsub0_dVd;
                dQsub0_dVrg = dQsub0_dVg;
                Qsub0 = dQsub0_dVrg;
            } else {
                Vfb = Vth - phi - pParam.k1eff * sqrtPhis + pParam.delvt;
                dVfb_dVb = dVth_dVb - pParam.k1eff * dsqrtPhis_dVb;
                dVfb_dVd = dVth_dVd;
                dVfb_dT = dVth_dT;

                V3 = Vfb - Vgs_eff + Vbseff - DELTA_3_SOI;
                if Vfb <= 0.0 {
                    T0 = sqrt(V3 * V3 - 4.0 * DELTA_3_SOI * Vfb);
                    T2 = -DELTA_3_SOI / T0;
                } else {
                    T0 = sqrt(V3 * V3 + 4.0 * DELTA_3_SOI * Vfb);
                    T2 = DELTA_3_SOI / T0;
                }

                T1 = 0.5 * (1.0 + V3 / T0);
                Vfbeff = Vfb - 0.5 * (V3 + T0);
                dVfbeff_dVd = (1.0 - T1 - T2) * dVfb_dVd;
                dVfbeff_dVb = (1.0 - T1 - T2) * dVfb_dVb - T1;
                dVfbeff_dVrg = T1 * dVgs_eff_dVg;
                if truth(selfheat) {
                    dVfbeff_dT = (1.0 - T1 - T2) * dVfb_dT;
                } else {
                    dVfbeff_dT = 0.0;
                }

                Qac0 = CoxWLb * (Vfbeff - Vfb);
                dQac0_dVrg = CoxWLb * dVfbeff_dVrg;
                dQac0_dVd = CoxWLb * (dVfbeff_dVd - dVfb_dVd);
                dQac0_dVb = CoxWLb * (dVfbeff_dVb - dVfb_dVb);
                if truth(selfheat) {
                    dQac0_dT = CoxWLb * (dVfbeff_dT - dVfb_dT);
                } else {
                    dQac0_dT = 0.0;
                }

                T0 = 0.5 * K1;
                T3 = Vgs_eff - Vfbeff - Vbseff - Vgsteff;
                if pParam.k1eff == 0.0 {
                    T1 = 0.0;
                    T2 = 0.0;
                } else if T3 < 0.0 {
                    T1 = T0 + T3 / pParam.k1eff;
                    T2 = CoxWLb;
                } else {
                    T1 = sqrt(T0 * T0 + T3);
                    T2 = CoxWLb * T0 / T1;
                }

                Qsub0 = CoxWLb * K1 * (T1 - T0);
                dQsub0_dVrg = T2 * (dVgs_eff_dVg - dVfbeff_dVrg);
                dQsub0_dVg = -T2;
                dQsub0_dVd = -T2 * dVfbeff_dVd;
                dQsub0_dVb = -T2 * (dVfbeff_dVb + 1.0);
                if truth(selfheat) {
                    dQsub0_dT = -T2 * dVfbeff_dT;
                } else {
                    dQsub0_dT = 0.0;
                }
            }
            // v3.1

            AbulkCV = Abulk0 * pParam.abulkCVfactor;
            dAbulkCV_dVb = pParam.abulkCVfactor * dAbulk0_dVb;

            VdsatCV = Vgsteff / AbulkCV;
            dVdsatCV_dVg = 1.0 / AbulkCV;
            dVdsatCV_dVb = -VdsatCV * dAbulkCV_dVb / AbulkCV;

            V4 = VdsatCV - Vds - DELTA_4;
            T0 = sqrt(V4 * V4 + 4.0 * DELTA_4 * VdsatCV);
            VdseffCV = VdsatCV - 0.5 * (V4 + T0);
            T1 = 0.5 * (1.0 + V4 / T0);
            T2 = DELTA_4 / T0;
            T3 = (1.0 - T1 - T2) / AbulkCV;
            dVdseffCV_dVg = T3;
            dVdseffCV_dVd = T1;
            dVdseffCV_dVb = -T3 * VdsatCV * dAbulkCV_dVb;

            // v3.1
            if here.soiMod == 2.0 {
                Cbb1 = 0.0;
                Cbd1 = Cbb1;
                Cbg1 = Cbd1;
                qbulk = Cbg1;
            } else {
                T0 = AbulkCV * VdseffCV;
                T1 = 12.0 * (Vgsteff - 0.5 * T0 + 1e-20);
                T2 = VdseffCV / T1;
                T3 = T0 * T2;
                T4 = (1.0 - 12.0 * T2 * T2 * AbulkCV);
                T5 = (6.0 * T0 * (4.0 * Vgsteff - T0) / (T1 * T1) - 0.5);
                T6 = 12.0 * T2 * T2 * Vgsteff;

                T7 = 1.0 - AbulkCV;
                qbulk = CoxWLb * T7 * (0.5 * VdseffCV - T3);
                T4 = -T7 * (T4 - 1.0);
                T5 = -T7 * T5;
                T6 = -(T7 * T6 + (0.5 * VdseffCV - T3));

                Cbg1 = CoxWLb * (T4 + T5 * dVdseffCV_dVg);
                Cbd1 = CoxWLb * T5 * dVdseffCV_dVd;
                Cbb1 = CoxWLb * (T5 * dVdseffCV_dVb + T6 * dAbulkCV_dVb);
            }
            // v3.1

            // Total inversion charge
            T0 = AbulkCV * VdseffCV;
            T1 = 12.0 * (Vgsteff - 0.5 * T0 + 1e-20);
            // T2 = VdseffCV / T1;
            //
            T2 = T0 / T1;
            T3 = T0 * T2;

            // T4 = (1.0 - 12.0 * T2 * T2 * AbulkCV);
            // T5 = (6.0 * T0 * (4.0 * Vgsteff - T0) / (T1 * T1) - 0.5);
            // T6 = 12.0 * T2 * T2 * Vgsteff;
            //
            T4 = (1.0 - 12.0 * T2 * T2);
            // bug fix by wanh
            T7 = T2 * (2.0 + 6.0 * T2) - 0.5;
            // bug fix by wanh

            T5 = T7 * AbulkCV;
            T6 = T7 * VdseffCV;

            // qinv = CoxWL * (Vgsteff - 0.5 * VdseffCV + T3);
            //
            qinv = CoxWL * (Vgsteff - 0.5 * T0 + T3);
            here.qinv = -qinv;
            // for noise v3.2
            Cgg1 = CoxWL * (T4 + T5 * dVdseffCV_dVg);
            Cgd1 = CoxWL * T5 * dVdseffCV_dVd;
            Cgb1 = CoxWL * (T5 * dVdseffCV_dVb + T6 * dAbulkCV_dVb);
            // Inversion charge partitioning into S / D
            if model.xpart > 0.5 {
                // 0/100 Charge partition model
                T1 = T1 + T1;
                qsrc = -CoxWL * (0.5 * Vgsteff + 0.25 * T0 - T0 * T0 / T1);
                T7 = (4.0 * Vgsteff - T0) / (T1 * T1);
                T4 = -(0.5 + 24.0 * T0 * T0 / (T1 * T1));
                T5 = -(0.25 * AbulkCV - 12.0 * AbulkCV * T0 * T7);
                T6 = -(0.25 * VdseffCV - 12.0 * T0 * VdseffCV * T7);
                Csg1 = CoxWL * (T4 + T5 * dVdseffCV_dVg);
                Csd1 = CoxWL * T5 * dVdseffCV_dVd;
                Csb1 = CoxWL * (T5 * dVdseffCV_dVb + T6 * dAbulkCV_dVb);
            } else if model.xpart < 0.5 {
                // 40/60 Charge partition model
                T1 = T1 / 12.0;
                T2 = 0.5 * CoxWL / (T1 * T1);
                T3 = Vgsteff * (2.0 * T0 * T0 / 3.0 + Vgsteff * (Vgsteff - 4.0 * T0 / 3.0))
                    - 2.0 * T0 * T0 * T0 / 15.0;
                qsrc = -T2 * T3;
                T7 = 4.0 / 3.0 * Vgsteff * (Vgsteff - T0) + 0.4 * T0 * T0;
                T4 = -2.0 * qsrc / T1
                    - T2 * (Vgsteff * (3.0 * Vgsteff - 8.0 * T0 / 3.0) + 2.0 * T0 * T0 / 3.0);
                T5 = (qsrc / T1 + T2 * T7) * AbulkCV;
                T6 = (qsrc / T1 * VdseffCV + T2 * T7 * VdseffCV);
                Csg1 = T4 + T5 * dVdseffCV_dVg;
                Csd1 = T5 * dVdseffCV_dVd;
                Csb1 = T5 * dVdseffCV_dVb + T6 * dAbulkCV_dVb;
            } else {
                // 50/50 Charge partition model
                qsrc = -0.5 * (qinv + qbulk);
                Csg1 = -0.5 * (Cgg1 + Cbg1);
                Csb1 = -0.5 * (Cgb1 + Cbb1);
                Csd1 = -0.5 * (Cgd1 + Cbd1);
            }

            // Backgate charge
            // v3.1
            if here.soiMod == 2.0 {
                dQe1_dT = 0.0;
                dQe1_dVe = dQe1_dT;
                dQe1_dVb = dQe1_dVe;
                Qe1 = dQe1_dVb;
            } else {
                CboxWL = pParam.kb1
                    * model.fbody
                    * Cbox
                    * (pParam.weffCV / here.nseg * pParam.leffCVbg + here.aebcp);
                Qe1 = CboxWL * (Vesfb - Vbs);
                dQe1_dVb = -CboxWL;
                dQe1_dVe = CboxWL;
                if truth(selfheat) {
                    dQe1_dT = -CboxWL * dvfbb_dT;
                } else {
                    dQe1_dT = 0.0;
                }
            }
            // v3.1

            qgate = qinv + Qac0 + Qsub0;
            qbody = (qbulk - Qac0 - Qsub0 - Qe1);
            qsub = Qe1;
            qdrn = -(qgate + qsrc + qbody + qsub);

            // This transform all the dependency on Vgsteff, Vbseff
            // into real ones
            Ce1b = dQe1_dVb;
            Ce1e = dQe1_dVe;

            Csg = Csg1 * dVgsteff_dVg;
            Csd = Csd1 + Csg1 * dVgsteff_dVd;
            Csb = Csg1 * dVgsteff_dVb + Csb1 * dVbseff_dVb;
            if truth(selfheat) {
                CsT = Csg1 * dVgsteff_dT;
            } else {
                CsT = 0.0;
            }
            Cgg = (Cgg1 + dQsub0_dVg) * dVgsteff_dVg + dQac0_dVrg + dQsub0_dVrg;
            Cgd = (Cgg1 + dQsub0_dVg) * dVgsteff_dVd + Cgd1 + dQac0_dVd + dQsub0_dVd;
            Cgb =
                (Cgg1 + dQsub0_dVg) * dVgsteff_dVb + (Cgb1 + dQsub0_dVb + dQac0_dVb) * dVbseff_dVb;
            if truth(selfheat) {
                CgT = (Cgg1 + dQsub0_dVg) * dVgsteff_dT + dQac0_dT + dQsub0_dT;
            } else {
                CgT = 0.0;
            }

            Cbg = (Cbg1 - dQsub0_dVg) * dVgsteff_dVg - dQac0_dVrg - dQsub0_dVrg;
            Cbd = (Cbg1 - dQsub0_dVg) * dVgsteff_dVd + Cbd1 - dQac0_dVd - dQsub0_dVd;
            Cbb = (Cbg1 - dQsub0_dVg) * dVgsteff_dVb - dQe1_dVb
                + (Cbb1 - dQsub0_dVb - dQac0_dVb) * dVbseff_dVb;
            if truth(selfheat) {
                CbT = (Cbg1 - dQsub0_dVg) * dVgsteff_dT - dQac0_dT - dQsub0_dT - dQe1_dT;
            } else {
                CbT = 0.0;
            }

            here.cggb = Cgg;
            here.cgsb = -(Cgg + Cgd + Cgb);
            here.cgdb = Cgd;
            here.cgT = CgT;

            here.cbgb = Cbg;
            here.cbsb = -(Cbg + Cbd + Cbb) + Ce1e;
            here.cbdb = Cbd;
            here.cbeb = -Ce1e;
            here.cbT = CbT;

            here.ceeb = Ce1e;
            here.ceT = dQe1_dT;
            here.cdgb = -(Cgg + Cbg + Csg);
            here.cddb = -(Cgd + Cbd + Csd);
            here.cdeb = 0.0;
            here.cdT = -(CgT + CbT + CsT) - dQe1_dT;
            here.cdsb = (Cgg + Cgd + Cgb + Cbg + Cbd + Cbb + Csg + Csd + Csb) + Ce1b;
            // End of if capMod == 2
        } else if model.capMod == 3.0 {
            dVgsteff_dVb /= dVbseff_dVb;
            Cox = 3.453133e-11 / (model.tox - model.dtoxcv);
            // v2.2.3
            CoxWL *= model.tox / (model.tox - model.dtoxcv);
            CoxWLb *= model.tox / (model.tox - model.dtoxcv);
            Tox = 1.0e8 * (model.tox - model.dtoxcv);

            // v3.1
            if here.soiMod == 2.0 {
                dQac0_dT = 0.0;
                dQac0_dVb = dQac0_dT;
                dQac0_dVg = dQac0_dVb;
                Qac0 = dQac0_dVg;
                dQsub0_dT = 0.0;
                dQsub0_dVb = dQsub0_dT;
                dQsub0_dVd = dQsub0_dVb;
                dQsub0_dVg = dQsub0_dVd;
                Qsub0 = dQsub0_dVg;
            } else {
                if truth(selfheat) {
                    Vfbzb = Vthzb - phi - pParam.k1eff * sqrtPhi + pParam.delvt;
                    dVfbzb_dT = dVthzb_dT;
                } else {
                    Vfbzb = pParam.vfbzb + pParam.delvt;
                    dVfbzb_dT = 0.0;
                }

                V3 = Vfbzb - Vgs_eff + Vbseff - DELTA_3;
                if Vfbzb <= 0.0 {
                    T0 = sqrt(V3 * V3 - 4.0 * DELTA_3 * Vfbzb);
                    T2 = -DELTA_3 / T0;
                } else {
                    T0 = sqrt(V3 * V3 + 4.0 * DELTA_3 * Vfbzb);
                    T2 = DELTA_3 / T0;
                }

                T1 = 0.5 * (1.0 + V3 / T0);
                Vfbeff = Vfbzb - 0.5 * (V3 + T0);
                dVfbeff_dVg = T1 * dVgs_eff_dVg;
                dVfbeff_dVb = -T1;
                if truth(selfheat) {
                    dVfbeff_dT = (1.0 - T1 - T2) * dVfbzb_dT;
                } else {
                    dVfbeff_dT = 0.0;
                }

                T0 = (Vgs_eff - Vbseff - Vfbzb) / Tox;
                dT0_dVg = dVgs_eff_dVg / Tox;
                dT0_dVb = -1.0 / Tox;

                tmp = T0 * pParam.acde;
                if -EXPL_THRESHOLD < tmp && tmp < EXPL_THRESHOLD {
                    Tcen = pParam.ldeb * exp(tmp);
                    dTcen_dVg = pParam.acde * Tcen;
                    dTcen_dVb = dTcen_dVg * dT0_dVb;
                    dTcen_dVg *= dT0_dVg;
                    if truth(selfheat) {
                        dTcen_dT = -Tcen * pParam.acde * dVfbzb_dT / Tox;
                    } else {
                        dTcen_dT = 0.0;
                    }
                } else if tmp <= -EXPL_THRESHOLD {
                    Tcen = pParam.ldeb * MIN_EXPL;
                    dTcen_dT = 0.0;
                    dTcen_dVb = dTcen_dT;
                    dTcen_dVg = dTcen_dVb;
                } else {
                    Tcen = pParam.ldeb * MAX_EXPL;
                    dTcen_dT = 0.0;
                    dTcen_dVb = dTcen_dT;
                    dTcen_dVg = dTcen_dVb;
                }

                LINK = 1.0e-3 * (model.tox - model.dtoxcv);
                // v2.2.3
                V3 = pParam.ldeb - Tcen - LINK;
                V4 = sqrt(V3 * V3 + 4.0 * LINK * pParam.ldeb);
                Tcen = pParam.ldeb - 0.5 * (V3 + V4);
                T1 = 0.5 * (1.0 + V3 / V4);
                dTcen_dVg *= T1;
                dTcen_dVb *= T1;
                if truth(selfheat) {
                    dTcen_dT *= T1;
                } else {
                    dTcen_dT = 0.0;
                }

                Ccen = EPSSI / Tcen;
                T2 = Cox / (Cox + Ccen);
                Coxeff = T2 * Ccen;
                T3 = -Ccen / Tcen;
                dCoxeff_dVg = T2 * T2 * T3;
                dCoxeff_dVb = dCoxeff_dVg * dTcen_dVb;
                dCoxeff_dVg *= dTcen_dVg;
                if truth(selfheat) {
                    dCoxeff_dT = T3 * dTcen_dT * (T2 - Coxeff / (Cox + Ccen));
                } else {
                    dCoxeff_dT = 0.0;
                }
                CoxWLcenb = CoxWLb * Coxeff / Cox;
                if truth(selfheat) {
                    dCoxWLcenb_dT = CoxWLb * dCoxeff_dT / Cox;
                } else {
                    dCoxWLcenb_dT = 0.0;
                }

                Qac0 = CoxWLcenb * (Vfbeff - Vfbzb);
                QovCox = Qac0 / Coxeff;
                dQac0_dVg = CoxWLcenb * dVfbeff_dVg + QovCox * dCoxeff_dVg;
                dQac0_dVb = CoxWLcenb * dVfbeff_dVb + QovCox * dCoxeff_dVb;
                if truth(selfheat) {
                    dQac0_dT =
                        CoxWLcenb * (dVfbeff_dT - dVfbzb_dT) + dCoxWLcenb_dT * (Vfbeff - Vfbzb);
                } else {
                    dQac0_dT = 0.0;
                }

                T0 = 0.5 * pParam.k1eff;
                T3 = Vgs_eff - Vfbeff - Vbseff - Vgsteff;
                if pParam.k1eff == 0.0 {
                    T1 = 0.0;
                    T2 = 0.0;
                } else if T3 < 0.0 {
                    T1 = T0 + T3 / pParam.k1eff;
                    T2 = CoxWLcenb;
                } else {
                    T1 = sqrt(T0 * T0 + T3);
                    T2 = CoxWLcenb * T0 / T1;
                }

                Qsub0 = CoxWLcenb * pParam.k1eff * (T1 - T0);
                QovCox = Qsub0 / Coxeff;
                dQsub0_dVg =
                    T2 * (dVgs_eff_dVg - dVfbeff_dVg - dVgsteff_dVg) + QovCox * dCoxeff_dVg;
                dQsub0_dVd = -T2 * dVgsteff_dVd;
                dQsub0_dVb = -T2 * (dVfbeff_dVb + 1.0 + dVgsteff_dVb) + QovCox * dCoxeff_dVb;
                if truth(selfheat) {
                    dQsub0_dT =
                        -T2 * (dVfbeff_dT + dVgsteff_dT) + dCoxWLcenb_dT * pParam.k1eff * (T1 - T0);
                } else {
                    dQsub0_dT = 0.0;
                }
            }
            // v3.1

            // Gate-bias dependent delta Phis begins
            if pParam.k1eff <= 0.0 {
                Denomi = 0.25 * pParam.moin * Vtm;
                T0 = 0.5 * pParam.sqrtPhi;
            } else {
                Denomi = pParam.moin * Vtm * pParam.k1eff * pParam.k1eff;
                T0 = pParam.k1eff * pParam.sqrtPhi;
            }
            T1 = 2.0 * T0 + Vgsteff;

            DeltaPhi = Vtm * log(1.0 + T1 * Vgsteff / Denomi);
            dDeltaPhi_dVg = 2.0 * Vtm * (T1 - T0) / (Denomi + T1 * Vgsteff);
            dDeltaPhi_dVd = dDeltaPhi_dVg * dVgsteff_dVd;
            dDeltaPhi_dVb = dDeltaPhi_dVg * dVgsteff_dVb;
            // End of delta Phis

            // v3.1.1 bug fix for discontinuity
            T3 = 4.0 * (Vth - Vfbzb - phi);
            T2 = sqrt(T3 * T3 + 0.0001);
            T5 = 0.5 * (1.0 + T3 / T2);
            T4 = 0.5 * (T3 + T2);

            Tox += Tox;
            T0 = (Vgsteff + T4) / Tox;
            tmp = exp(0.7 * log(T0));
            T1 = 1.0 + tmp;
            T2 = 0.7 * tmp / (T0 * Tox);
            Tcen = 1.9e-9 / T1;
            dTcen_dVg = -Tcen * T2 / T1;
            dTcen_dVd = dTcen_dVg * (T5 * 4.0 * dVth_dVd + dVgsteff_dVd);
            dTcen_dVb = dTcen_dVg * (T5 * 4.0 * dVth_dVb + dVgsteff_dVb);
            dTcen_dVg *= dVgsteff_dVg;
            if truth(selfheat) {
                dTcen_dT = -Tcen * T2 / T1 * (T5 * 4.0 * (dVth_dT - dVfbzb_dT) + dVgsteff_dT);
            } else {
                dTcen_dT = 0.0;
            }

            Ccen = EPSSI / Tcen;
            T0 = Cox / (Cox + Ccen);
            Coxeff = T0 * Ccen;
            T1 = -Ccen / Tcen;
            dCoxeff_dVg = T0 * T0 * T1;
            dCoxeff_dVd = dCoxeff_dVg * dTcen_dVd;
            dCoxeff_dVb = dCoxeff_dVg * dTcen_dVb;
            dCoxeff_dVg *= dTcen_dVg;
            if truth(selfheat) {
                dCoxeff_dT = T1 * dTcen_dT * (T0 - Coxeff / (Cox + Ccen));
            } else {
                dCoxeff_dT = 0.0;
            }
            CoxWLcen = CoxWL * Coxeff / Cox;
            CoxWLcenb = CoxWLb * Coxeff / Cox;

            AbulkCV = Abulk0 * pParam.abulkCVfactor;
            dAbulkCV_dVb = pParam.abulkCVfactor * dAbulk0_dVb;
            VdsatCV = (Vgsteff - DeltaPhi) / AbulkCV;
            V4 = VdsatCV - Vds - DELTA_4;
            T0 = sqrt(V4 * V4 + 4.0 * DELTA_4 * VdsatCV);
            VdseffCV = VdsatCV - 0.5 * (V4 + T0);
            T1 = 0.5 * (1.0 + V4 / T0);
            T2 = DELTA_4 / T0;
            T3 = (1.0 - T1 - T2) / AbulkCV;
            T4 = T3 * (1.0 - dDeltaPhi_dVg);
            dVdseffCV_dVg = T4;
            dVdseffCV_dVd = T1;
            dVdseffCV_dVb = -T3 * VdsatCV * dAbulkCV_dVb;

            T0 = AbulkCV * VdseffCV;
            T1 = Vgsteff - DeltaPhi;
            T2 = 12.0 * (T1 - 0.5 * T0 + 1.0e-20);
            T3 = T0 / T2;
            T4 = 1.0 - 12.0 * T3 * T3;
            T5 = AbulkCV * (6.0 * T0 * (4.0 * T1 - T0) / (T2 * T2) - 0.5);
            T6 = T5 * VdseffCV / AbulkCV;

            qinoi = CoxWLcen * (T1 - T0 * (0.5 - T3));
            qgate = qinoi;
            qinv = qgate;
            QovCox = qgate / Coxeff;
            Cgg1 = CoxWLcen * (T4 * (1.0 - dDeltaPhi_dVg) + T5 * dVdseffCV_dVg);
            Cgd1 = CoxWLcen * T5 * dVdseffCV_dVd + Cgg1 * dVgsteff_dVd + QovCox * dCoxeff_dVd;
            Cgb1 = CoxWLcen * (T5 * dVdseffCV_dVb + T6 * dAbulkCV_dVb)
                + Cgg1 * dVgsteff_dVb
                + QovCox * dCoxeff_dVb;
            // LTspice leaves the Coxeff term out of the gate capacitance
            // (`+ QovCox * dCoxeff_dVg` of b3soild.c; oracle, conformance
            // bsimsoi/ac_caps: Cgg and Cdg are higher by exactly that term)
            Cgg1 = Cgg1 * dVgsteff_dVg;

            // v3.1
            if here.soiMod == 2.0 {
                Cbg1 = 0.0;
                Cbb1 = Cbg1;
                Cbd1 = Cbb1;
                Cbg1 = Cbd1;
                qbulk = Cbg1;
            } else {
                T7 = 1.0 - AbulkCV;
                T8 = T2 * T2;
                T9 = 12.0 * T7 * T0 * T0 / (T8 * AbulkCV);
                T10 = T9 * (1.0 - dDeltaPhi_dVg);
                T11 = -T7 * T5 / AbulkCV;
                T12 = -(T9 * T1 / AbulkCV + VdseffCV * (0.5 - T0 / T2));

                qbulk = CoxWLcenb * T7 * (0.5 * VdseffCV - T0 * VdseffCV / T2);
                QovCox = qbulk / Coxeff;
                Cbg1 = CoxWLcenb * (T10 + T11 * dVdseffCV_dVg);
                Cbd1 = CoxWLcenb * T11 * dVdseffCV_dVd + Cbg1 * dVgsteff_dVd + QovCox * dCoxeff_dVd;
                Cbb1 = CoxWLcenb * (T11 * dVdseffCV_dVb + T12 * dAbulkCV_dVb)
                    + Cbg1 * dVgsteff_dVb
                    + QovCox * dCoxeff_dVb;
                Cbg1 = Cbg1 * dVgsteff_dVg + QovCox * dCoxeff_dVg;
            }
            // v3.1

            if model.xpart > 0.5 {
                // 0/100 partition
                qsrc = -CoxWLcen * (T1 / 2.0 + T0 / 4.0 - 0.5 * T0 * T0 / T2);
                QovCox = qsrc / Coxeff;
                T2 += T2;
                T3 = T2 * T2;
                T7 = -(0.25 - 12.0 * T0 * (4.0 * T1 - T0) / T3);
                T4 = -(0.5 + 24.0 * T0 * T0 / T3) * (1.0 - dDeltaPhi_dVg);
                T5 = T7 * AbulkCV;
                T6 = T7 * VdseffCV;

                Csg = CoxWLcen * (T4 + T5 * dVdseffCV_dVg);
                Csd = CoxWLcen * T5 * dVdseffCV_dVd + Csg * dVgsteff_dVd + QovCox * dCoxeff_dVd;
                Csb = CoxWLcen * (T5 * dVdseffCV_dVb + T6 * dAbulkCV_dVb)
                    + Csg * dVgsteff_dVb
                    + QovCox * dCoxeff_dVb;
                Csg = Csg * dVgsteff_dVg + QovCox * dCoxeff_dVg;
            } else if model.xpart < 0.5 {
                // 40/60 partition
                T2 = T2 / 12.0;
                T3 = 0.5 * CoxWLcen / (T2 * T2);
                T4 = T1 * (2.0 * T0 * T0 / 3.0 + T1 * (T1 - 4.0 * T0 / 3.0))
                    - 2.0 * T0 * T0 * T0 / 15.0;
                qsrc = -T3 * T4;
                QovCox = qsrc / Coxeff;
                T8 = 4.0 / 3.0 * T1 * (T1 - T0) + 0.4 * T0 * T0;
                T5 = -2.0 * qsrc / T2
                    - T3 * (T1 * (3.0 * T1 - 8.0 * T0 / 3.0) + 2.0 * T0 * T0 / 3.0);
                T6 = AbulkCV * (qsrc / T2 + T3 * T8);
                T7 = T6 * VdseffCV / AbulkCV;

                Csg = T5 * (1.0 - dDeltaPhi_dVg) + T6 * dVdseffCV_dVg;
                Csd = Csg * dVgsteff_dVd + T6 * dVdseffCV_dVd + QovCox * dCoxeff_dVd;
                Csb = Csg * dVgsteff_dVb
                    + T6 * dVdseffCV_dVb
                    + T7 * dAbulkCV_dVb
                    + QovCox * dCoxeff_dVb;
                Csg = Csg * dVgsteff_dVg + QovCox * dCoxeff_dVg;
            } else {
                // 50/50 partition
                qsrc = -0.5 * qgate;
                Csg = -0.5 * Cgg1;
                Csd = -0.5 * Cgd1;
                Csb = -0.5 * Cgb1;
            }

            // Backgate charge
            // v3.1
            if here.soiMod == 2.0 {
                dQe1_dT = 0.0;
                Ce1T = dQe1_dT;
                Ce1e = Ce1T;
                Ce1b = Ce1e;
                Qe1 = Ce1b;
            } else {
                CboxWL = pParam.kb1
                    * model.fbody
                    * Cbox
                    * (pParam.weffCV / here.nseg * pParam.leffCVbg + here.aebcp);
                Qe1 = CboxWL * (Vesfb - Vbs);
                dQe1_dVb = -CboxWL;
                Ce1b = dQe1_dVb;
                dQe1_dVe = CboxWL;
                Ce1e = dQe1_dVe;
                if truth(selfheat) {
                    dQe1_dT = -CboxWL * dvfbb_dT;
                    Ce1T = dQe1_dT;
                } else {
                    dQe1_dT = 0.0;
                    Ce1T = dQe1_dT;
                }
            }
            // v3.1

            qgate += Qac0 + Qsub0 - qbulk;
            qbody = qbulk - Qac0 - Qsub0 - Qe1;
            qsub = Qe1;
            qdrn = -(qgate + qbody + qsub + qsrc);

            Cbg = Cbg1 - dQac0_dVg - dQsub0_dVg;
            Cbd = Cbd1 - dQsub0_dVd;
            Cbb = Cbb1 - dQac0_dVb - dQsub0_dVb - Ce1b / dVbseff_dVb;
            if truth(selfheat) {
                CbT = Cbg1 * dVgsteff_dT - dQac0_dT - dQsub0_dT - dQe1_dT;
            } else {
                CbT = 0.0;
            }

            Cgg = Cgg1 - Cbg;
            Cgd = Cgd1 - Cbd;
            Cgb = Cgb1 - Cbb - Ce1b / dVbseff_dVb;
            if truth(selfheat) {
                CgT = Cgg1 * dVgsteff_dT + dQac0_dT + dQsub0_dT;
            } else {
                CgT = 0.0;
            }

            Cgb *= dVbseff_dVb;
            Cbb *= dVbseff_dVb;
            Csb *= dVbseff_dVb;
            if truth(selfheat) {
                CsT = Csg * dVgsteff_dT;
            } else {
                CsT = 0.0;
            }
            here.cggb = Cgg;
            here.cgsb = -(Cgg + Cgd + Cgb);
            here.cgdb = Cgd;
            here.cgT = CgT;

            here.cbgb = Cbg;
            here.cbsb = -(Cbg + Cbd + Cbb) + Ce1e;
            here.cbdb = Cbd;
            here.cbeb = -Ce1e;
            here.cbT = CbT;

            here.ceT = Ce1T;
            here.ceeb = Ce1e;

            here.cdgb = -(Cgg + Cbg + Csg);
            here.cddb = -(Cgd + Cbd + Csd);
            here.cdeb = 0.0;
            here.cdT = -(CgT + CbT + CsT) - Ce1T;
            here.cdsb = (Cgg + Cgd + Cgb + Cbg + Cbd + Cbb + Csg + Csd + Csb) + Ce1b;
            here.qinv = -qinoi;
        }
        // End of if capMod ==3
    }

    // LABEL finished:
    // returning Values to Calling Routine
    //
    // *  COMPUTE EQUIVALENT DRAIN CURRENT SOURCE
    //
    if truth(ChargeComputationNeeded) {
        // Intrinsic S/D junction charge

        // v3.1
        if here.soiMod == 2.0 {
            qjd = 0.0;
            qjs = qjd;
            gcjdT = 0.0;
            gcjdbs = gcjdT;
            gcjdds = gcjdbs;
            gcjsT = 0.0;
            gcjsbs = gcjsT;
        } else {
            PhiBSWG = model.GatesidewallJctPotential;
            dPhiBSWG_dT = -model.tpbswg;
            PhiBSWG += dPhiBSWG_dT * (Temp - model.tnom);
            MJSWG = model.bodyJctGateSideGradingCoeff;

            cjsbs = model.unitLengthGateSidewallJctCap * wdiosCV * model.tsi / 1e-7;
            dcjsbs_dT = cjsbs * model.tcjswg;
            cjsbs += dcjsbs_dT * (Temp - model.tnom);

            cjdbs = model.unitLengthGateSidewallJctCap * wdiodCV * model.tsi / 1e-7;
            dcjdbs_dT = cjdbs * model.tcjswg;
            cjdbs += dcjdbs_dT * (Temp - model.tnom);

            DioMax = 0.9 * (PhiBSWG);

            arg = 1.0 - (if Vbs > DioMax { DioMax } else { Vbs }) / PhiBSWG;

            if truth(selfheat) {
                darg_dT = (1.0 - arg) / PhiBSWG * dPhiBSWG_dT;
            }

            if MJSWG == 0.5 {
                dT3_dVb = 1.0 / sqrt(arg);

                if truth(selfheat) {
                    ddT3_dVb_dT = -0.5 * dT3_dVb / arg * darg_dT;
                }
            } else {
                dT3_dVb = exp(-MJSWG * log(arg));

                if truth(selfheat) {
                    ddT3_dVb_dT = -MJSWG * dT3_dVb / arg * darg_dT;
                }
            }
            T3 = (1.0 - arg * dT3_dVb) * PhiBSWG / (1.0 - MJSWG);

            if truth(selfheat) {
                dT3_dT = (1.0 - arg * dT3_dVb) * dPhiBSWG_dT / (1.0 - MJSWG)
                    - (arg * ddT3_dVb_dT + darg_dT * dT3_dVb) * PhiBSWG / (1.0 - MJSWG);
            }

            if Vbs > DioMax {
                T3 += dT3_dVb * (Vbs - DioMax);
            }

            qjs = cjsbs * T3 + model.tt * Ibsdif;
            gcjsbs = cjsbs * dT3_dVb + model.tt * dIbsdif_dVb;

            if truth(selfheat) {
                gcjsT = model.tt * dIbsdif_dT + dcjsbs_dT * T3 + dT3_dT * cjsbs;
            } else {
                gcjsT = 0.0;
            }

            arg = 1.0 - (if Vbd > DioMax { DioMax } else { Vbd }) / PhiBSWG;

            if truth(selfheat) {
                darg_dT = (1.0 - arg) / PhiBSWG * dPhiBSWG_dT;
            }

            if MJSWG == 0.5 {
                dT3_dVb = 1.0 / sqrt(arg);

                if truth(selfheat) {
                    ddT3_dVb_dT = -0.5 * dT3_dVb / arg * darg_dT;
                }
            } else {
                dT3_dVb = exp(-MJSWG * log(arg));

                if truth(selfheat) {
                    ddT3_dVb_dT = -MJSWG * dT3_dVb / arg * darg_dT;
                }
            }
            T3 = (1.0 - arg * dT3_dVb) * PhiBSWG / (1.0 - MJSWG);

            if truth(selfheat) {
                dT3_dT = (1.0 - arg * dT3_dVb) * dPhiBSWG_dT / (1.0 - MJSWG)
                    - (arg * ddT3_dVb_dT + darg_dT * dT3_dVb) * PhiBSWG / (1.0 - MJSWG);
            }

            if Vbd > DioMax {
                T3 += dT3_dVb * (Vbd - DioMax);
            }

            dT3_dVd = -dT3_dVb;

            qjd = cjdbs * T3 + model.tt * Ibddif;
            gcjdbs = cjdbs * dT3_dVb + model.tt * dIbddif_dVb;
            gcjdds = cjdbs * dT3_dVd + model.tt * dIbddif_dVd;

            if truth(selfheat) {
                gcjdT = model.tt * dIbddif_dT + dcjdbs_dT * T3 + dT3_dT * cjdbs;
            } else {
                gcjdT = 0.0;
            }
        }
        // v3.1

        qdrn -= qjd;
        qbody += (qjs + qjd);
        qsrc = -(qgate + qbody + qdrn + qsub);

        // Update the conductance
        here.cddb -= gcjdds;
        here.cdT -= gcjdT;
        here.cdsb += gcjdds + gcjdbs;

        here.cbdb += (gcjdds);
        here.cbT += (gcjdT + gcjsT);
        here.cbsb -= (gcjdds + gcjdbs + gcjsbs);

        // Extrinsic Bottom S/D to substrate charge
        T10 = -model.r#type * ves;
        // T10 is vse without type conversion
        T11 = model.r#type * (vds - ves);
        // T11 is vde without type conversion

        if model.csdmin != 0.0 {
            if pParam.nsub > 0.0 && model.r#type > 0.0 || pParam.nsub < 0.0 && model.r#type < 0.0 {
                if T10 < pParam.vsdfb {
                    here.qse = here.csbox * (T10 - pParam.vsdfb);
                    here.gcse = here.csbox;
                } else if T10 < pParam.sdt1 {
                    T0 = T10 - pParam.vsdfb;
                    T1 = T0 * T0;
                    here.qse = T0 * (here.csbox - pParam.st2 / 3.0 * T1);
                    here.gcse = here.csbox - pParam.st2 * T1;
                } else if T10 < pParam.vsdth {
                    T0 = T10 - pParam.vsdth;
                    T1 = T0 * T0;
                    here.qse = here.csmin * T10 + here.st4 + pParam.st3 / 3.0 * T0 * T1;
                    here.gcse = here.csmin + pParam.st3 * T1;
                } else {
                    here.qse = here.csmin * T10 + here.st4;
                    here.gcse = here.csmin;
                }
            } else {
                if T10 < pParam.vsdth {
                    here.qse = here.csmin * (T10 - pParam.vsdth);
                    here.gcse = here.csmin;
                } else if T10 < pParam.sdt1 {
                    T0 = T10 - pParam.vsdth;
                    T1 = T0 * T0;
                    here.qse = T0 * (here.csmin - pParam.st2 / 3.0 * T1);
                    here.gcse = here.csmin - pParam.st2 * T1;
                } else if T10 < pParam.vsdfb {
                    T0 = T10 - pParam.vsdfb;
                    T1 = T0 * T0;
                    here.qse = here.csbox * T10 + here.st4 + pParam.st3 / 3.0 * T0 * T1;
                    here.gcse = here.csbox + pParam.st3 * T1;
                } else {
                    here.qse = here.csbox * T10 + here.st4;
                    here.gcse = here.csbox;
                }
            }

            if pParam.nsub > 0.0 && model.r#type > 0.0 || pParam.nsub < 0.0 && model.r#type < 0.0 {
                if T11 < pParam.vsdfb {
                    here.qde = here.cdbox * (T11 - pParam.vsdfb);
                    here.gcde = here.cdbox;
                } else if T11 < pParam.sdt1 {
                    T0 = T11 - pParam.vsdfb;
                    T1 = T0 * T0;
                    here.qde = T0 * (here.cdbox - pParam.dt2 / 3.0 * T1);
                    here.gcde = here.cdbox - pParam.dt2 * T1;
                } else if T11 < pParam.vsdth {
                    T0 = T11 - pParam.vsdth;
                    T1 = T0 * T0;
                    here.qde = here.cdmin * T11 + here.dt4 + pParam.dt3 / 3.0 * T0 * T1;
                    here.gcde = here.cdmin + pParam.dt3 * T1;
                } else {
                    here.qde = here.cdmin * T11 + here.dt4;
                    here.gcde = here.cdmin;
                }
            } else {
                if T11 < pParam.vsdth {
                    here.qde = here.cdmin * (T11 - pParam.vsdth);
                    here.gcde = here.cdmin;
                } else if T11 < pParam.sdt1 {
                    T0 = T11 - pParam.vsdth;
                    T1 = T0 * T0;
                    here.qde = T0 * (here.cdmin - pParam.dt2 / 3.0 * T1);
                    here.gcde = here.cdmin - pParam.dt2 * T1;
                } else if T11 < pParam.vsdfb {
                    T0 = T11 - pParam.vsdfb;
                    T1 = T0 * T0;
                    here.qde = here.cdbox * T11 + here.dt4 + pParam.dt3 / 3.0 * T0 * T1;
                    here.gcde = here.cdbox + pParam.dt3 * T1;
                } else {
                    here.qde = here.cdbox * T11 + here.dt4;
                    here.gcde = here.cdbox;
                }
            }
        } else {
            here.qse = here.csbox * T10;
            here.gcse = here.csbox;
            here.qde = here.cdbox * T11;
            here.gcde = here.cdbox;
        }

        // Extrinsic : Sidewall fringing S/D charge
        here.qse += here.csesw * T10;
        here.gcse += here.csesw;
        here.qde += here.cdesw * T11;
        here.gcde += here.cdesw;

        // All charge are mutliplied with type at the end, but qse and qde
        // have true polarity => so pre-mutliplied with type
        here.qse *= model.r#type;
        here.qde *= model.r#type;
    }

    here.cbb = Cbb;
    here.cbd = Cbd;
    here.cbg = Cbg;
    here.qbf = -Qsub0 - Qac0;
    here.qjs = qjs;
    here.qjd = qjd;

    //
    // *  check convergence
    //
    {
        // NEWCONV (as the reference build): only limiting marks the
        // iteration unconverged; here.cd/cb carry the previous charge
        // currents, so the cdhat test of the #ifndef NEWCONV branch would
        // never pass in a transient
        if ck.init == InitMode::Junction || Check == 1.0 {
            ck.noncon += 1;
        }
    }

    ck.st.s[0][here.vg] = vg;
    ck.st.s[0][here.vd] = vd;
    ck.st.s[0][here.vs] = vs;
    ck.st.s[0][here.vp] = vp;
    ck.st.s[0][here.ve] = ve;

    ck.st.s[0][here.vbs] = vbs;
    ck.st.s[0][here.vbd] = vbd;
    ck.st.s[0][here.vgs] = vgs;
    ck.st.s[0][here.vds] = vds;
    ck.st.s[0][here.ves] = ves;
    ck.st.s[0][here.vps] = vps;
    ck.st.s[0][here.deltemp] = delTemp;

    // v3.1 wanh added for RF
    ck.st.s[0][here.vgge] = vgge;
    ck.st.s[0][here.vggm] = vggm;
    ck.st.s[0][here.vges] = vges;
    ck.st.s[0][here.vgms] = vgms;
    // v3.1 wanh added for RF end

    // bulk and channel charge plus overlaps

    let mut go850 = !truth(ChargeComputationNeeded);
    if !go850 {
        // LABEL line755:
        ag0 = ag0v;

        T0 = vgd + DELTA_1;
        if here.rgateMod == 3.0 {
            T0 = vgmd + DELTA_1;
        }
        // v3.2 bug fix
        T1 = sqrt(T0 * T0 + 4.0 * DELTA_1);
        T2 = 0.5 * (T0 - T1);

        // v2.2.3 bug fix
        T3 = wdiodCV_NoSwap * pParam.cgdl;
        // v3.1 bug fix

        T4 = sqrt(1.0 - 4.0 * T2 / pParam.ckappa);
        cgdo = pParam.cgdo + T3 - T3 * (1.0 - 1.0 / T4) * (0.5 - 0.5 * T0 / T1);
        qgdo = (pParam.cgdo + T3) * vgd - T3 * (T2 + 0.5 * pParam.ckappa * (T4 - 1.0));
        if here.rgateMod == 3.0 {
            qgdo = (pParam.cgdo + T3) * vgmd - T3 * (T2 + 0.5 * pParam.ckappa * (T4 - 1.0));
        }
        // v3.2 bug fix

        T0 = vgs + DELTA_1;
        if here.rgateMod == 3.0 {
            T0 = vgms + DELTA_1;
        }
        // v3.2 bug fix
        T1 = sqrt(T0 * T0 + 4.0 * DELTA_1);
        T2 = 0.5 * (T0 - T1);

        // v2.2.3 bug fix
        T3 = wdiosCV_NoSwap * pParam.cgsl;
        // v3.1 bug fix

        T4 = sqrt(1.0 - 4.0 * T2 / pParam.ckappa);
        cgso = pParam.cgso + T3 - T3 * (1.0 - 1.0 / T4) * (0.5 - 0.5 * T0 / T1);
        qgso = (pParam.cgso + T3) * vgs - T3 * (T2 + 0.5 * pParam.ckappa * (T4 - 1.0));

        if here.rgateMod == 3.0 {
            qgso = (pParam.cgso + T3) * vgms - T3 * (T2 + 0.5 * pParam.ckappa * (T4 - 1.0));
        }
        // v3.2 bug fix

        if here.debugMod < 0.0 {
            go850 = true;
        } else {
            if here.mode > 0.0 {
                // v3.1 wanh added for RF
                if here.rgateMod == 3.0 {
                    gcgmgmb = (cgdo + cgso + pParam.cgeo) * ag0;

                    gcgmdb = -cgdo * ag0;
                    gcgmsb = -cgso * ag0;
                    gcgmeb = -pParam.cgeo * ag0;
                    gcdgmb = gcgmdb;
                    gcsgmb = gcgmsb;
                    gcegmb = gcgmeb;

                    gcggb = here.cggb * ag0;
                    gcgdb = here.cgdb * ag0;
                    gcgsb = here.cgsb * ag0;
                    gcgeb = 0.0;
                    // v3.1 wanh changed
                    gcgbb = -(gcggb + gcgdb + gcgsb + gcgeb);

                    gcdgb = here.cdgb * ag0;
                    gcegb = gcgeb;
                    // v3.1 wanh added
                    gcsgb = -(here.cggb + here.cbgb + here.cdgb) * ag0 - gcegb;
                    gcbgb = here.cbgb * ag0;

                    qgd = qgdo;
                    qgs = qgso;
                    qge = 0.0;
                    // v3.1 wanh changed

                    qgme = pParam.cgeo * vgme;
                    qgmid = qgdo + qgso + qgme;
                    qgate += qge;
                    qbody -= 0.0;
                    qdrn += here.qde - qgd;
                    qsub -= qgme + here.qse + here.qde;
                    qsrc = -(qgate + qgmid + qbody + qdrn + qsub);
                } else {
                    gcggb = (here.cggb + cgdo + cgso + pParam.cgeo) * ag0;
                    gcgdb = (here.cgdb - cgdo) * ag0;
                    gcgsb = (here.cgsb - cgso) * ag0;
                    gcgeb = (-pParam.cgeo) * ag0;
                    gcgbb = -(gcggb + gcgdb + gcgsb + gcgeb);

                    // LTspice: in forward mode the gate-substrate overlap charge
                    // `qge` is returned through the source instead of the
                    // substrate node `e` (oracle, conformance bsimsoi/tran_cgeo:
                    // no `e` current from Cgeo while Vds >= 0)
                    gcegb = 0.0;
                    gcdgb = (here.cdgb - cgdo) * ag0;
                    gcsgb = -(here.cggb + here.cbgb + here.cdgb + cgso + pParam.cgeo) * ag0;
                    gcbgb = here.cbgb * ag0;

                    gcegmb = 0.0;
                    gcsgmb = gcegmb;
                    gcdgmb = gcsgmb;
                    gcgmeb = 0.0;
                    gcgmsb = gcgmeb;
                    gcgmdb = gcgmsb;

                    // Lump the overlap capacitance and S/D parasitics
                    qgd = qgdo;
                    qgs = qgso;
                    qge = pParam.cgeo * vge;
                    qgate += qgd + qgs + qge;
                    qdrn += here.qde - qgd;
                    qsub -= here.qse + here.qde;
                    qsrc = -(qgate + qbody + qdrn + qsub);
                }

                gcddb = (here.cddb + cgdo + here.gcde) * ag0;
                gcdsb = here.cdsb * ag0;
                gcdeb = (here.cdeb - here.gcde) * ag0;
                gcdT = model.r#type * here.cdT * ag0;

                gcsdb = -(here.cgdb + here.cbdb + here.cddb) * ag0;
                gcssb = (cgso + here.gcse - (here.cgsb + here.cbsb + here.cdsb)) * ag0;
                gcseb = -(here.gcse + here.cbeb + here.cdeb + here.ceeb) * ag0;
                if here.rgateMod != 3.0 {
                    gcseb += pParam.cgeo * ag0;
                }
                gcsT = -model.r#type * (here.cgT + here.cbT + here.cdT + here.ceT) * ag0;

                gcgT = model.r#type * here.cgT * ag0;

                gcbdb = here.cbdb * ag0;
                gcbsb = here.cbsb * ag0;
                gcbeb = here.cbeb * ag0;
                gcbT = model.r#type * here.cbT * ag0;

                gcedb = (-here.gcde) * ag0;
                gcesb = (-here.gcse) * ag0;
                gceeb = (here.gcse + here.gcde + here.ceeb) * ag0;

                gceT = model.r#type * here.ceT * ag0;

                gcTt = pParam.cth * ag0;

                sxpart = 0.6;
                dxpart = 0.4;

                // v3.1 wanh moved the following original code ahead
                // Lump the overlap capacitance and S/D parasitics
                // qgd = qgdo;
                // qgs = qgso;
                // qge = pParam->B3SOIcgeo * vge;
                // qgate += qgd + qgs + qge;
                // qdrn += here->B3SOIqde - qgd;
                // qsub -= qge + here->B3SOIqse + here->B3SOIqde;
                // qsrc = -(qgate + qbody + qdrn + qsub);
                //
                // v3.1 wanh end
            } else {
                if here.rgateMod == 3.0 {
                    gcgmgmb = (cgdo + cgso + pParam.cgeo) * ag0;
                    gcgmdb = -cgdo * ag0;
                    gcgmsb = -cgso * ag0;
                    gcgmeb = -pParam.cgeo * ag0;
                    gcdgmb = gcgmdb;
                    gcsgmb = gcgmsb;
                    gcegmb = gcgmeb;

                    gcggb = here.cggb * ag0;
                    gcgsb = here.cgdb * ag0;
                    gcgdb = here.cgsb * ag0;
                    gcgeb = 0.0;
                    // v3.1 wanh changed
                    gcgbb = -(gcggb + gcgdb + gcgsb + gcgeb);
                    // v3.1 wanh added gcgeb

                    gcsgb = here.cdgb * ag0;
                    gcegb = gcgeb;
                    // v3.1 wanh added
                    gcdgb = -(here.cggb + here.cbgb + here.cdgb) * ag0 - gcegb;
                    // v3.1 wanh added gcegb
                    gcbgb = here.cbgb * ag0;

                    qgd = qgdo;
                    qgs = qgso;
                    qge = 0.0;
                    // v3.1 wanh changed
                    qgme = pParam.cgeo * vgme;
                    qgmid = qgdo + qgso + qgme;
                    qgate += qge;
                    qbody -= 0.0;
                    qsrc = qdrn - qgs + here.qse;
                    qsub -= qgme + here.qse + here.qde;
                    qdrn = -(qgate + qgmid + qbody + qsrc + qsub);
                } else {
                    gcggb = (here.cggb + cgdo + cgso + pParam.cgeo) * ag0;
                    gcgdb = (here.cgsb - cgdo) * ag0;
                    gcgsb = (here.cgdb - cgso) * ag0;
                    gcgeb = (-pParam.cgeo) * ag0;
                    gcgbb = -(gcggb + gcgdb + gcgsb + gcgeb);
                    // wanh added gcgbb

                    gcegb = gcgeb;
                    // v3.1 wanh added
                    gcsgb = (here.cdgb - cgso) * ag0;
                    gcdgb = -(here.cggb + here.cbgb + here.cdgb + cgdo) * ag0;
                    gcegmb = 0.0;
                    gcsgmb = gcegmb;
                    gcdgmb = gcsgmb;
                    gcgmeb = 0.0;
                    gcgmsb = gcgmeb;
                    gcgmdb = gcgmsb;

                    // Lump the overlap capacitance and S/D parasitics
                    qgd = qgdo;
                    qgs = qgso;
                    qge = pParam.cgeo * vge;
                    qgate += qgd + qgs + qge;
                    qsrc = qdrn - qgs + here.qse;
                    qsub -= qge + here.qse + here.qde;
                    qdrn = -(qgate + qbody + qsrc + qsub);
                }

                gcssb = (here.cddb + cgso + here.gcse) * ag0;
                gcsdb = here.cdsb * ag0;
                gcseb = (here.cdeb - here.gcse) * ag0;
                gcsT = model.r#type * here.cdT * ag0;
                gcdsb = -(here.cgdb + here.cbdb + here.cddb) * ag0;
                gcddb = (cgdo + here.gcde - (here.cgsb + here.cbsb + here.cdsb)) * ag0;
                gcdeb = -(here.gcde + here.cbeb + here.cdeb + here.ceeb) * ag0;
                gcdT = -model.r#type * (here.cgT + here.cbT + here.cdT + here.ceT) * ag0;

                gcgT = model.r#type * here.cgT * ag0;

                gcbgb = here.cbgb * ag0;
                gcbsb = here.cbdb * ag0;
                gcbdb = here.cbsb * ag0;
                gcbeb = here.cbeb * ag0;
                gcbT = model.r#type * here.cbT * ag0;

                // gcegb = (-pParam->B3SOIcgeo) * ag0; V3.2 bug fix
                gcesb = (-here.gcse) * ag0;
                gcedb = (-here.gcde) * ag0;
                gceeb = (here.ceeb + pParam.cgeo + here.gcse + here.gcde) * ag0;
                gceT = model.r#type * here.ceT * ag0;

                gcTt = pParam.cth * ag0;

                dxpart = 0.6;
                sxpart = 0.4;

                // v3.1 wanh moved the following code ahead
                // Lump the overlap capacitance
                //
                // qgd = qgdo;
                // gs = qgso;
                // qge = pParam->B3SOIcgeo * vge;
                // qgate += qgd + qgs + qge;
                // qsrc = qdrn - qgs + here->B3SOIqse;
                // qsub -= qge + here->B3SOIqse + here->B3SOIqde;
                // qdrn = -(qgate + qbody + qsrc + qsub);
                //
                // v3.1 wanh end
            }

            here.cgdo = cgdo;
            here.cgso = cgso;

            ck.st.s[0][here.qe] = qsub;
            ck.st.s[0][here.qg] = qgate;
            ck.st.s[0][here.qd] = qdrn;
            ck.st.s[0][here.qb] = qbody;
            if model.shMod == 1.0 && here.rth0 != 0.0 {
                ck.st.s[0][here.qth] = pParam.cth * delTemp;
            }
            if here.rgateMod == 3.0 {
                ck.st.s[0][here.qgmid] = qgmid;
            }
            // 3.1 bug fix

            ck.integrate(here.qb);
            ck.integrate(here.qg);
            ck.integrate(here.qd);
            ck.integrate(here.qe);
            if model.shMod == 1.0 && here.rth0 != 0.0 {
                ck.integrate(here.qth);
            }
            if here.rgateMod == 3.0 {
                ck.integrate(here.qgmid);
            }
        } // debugMod
    } // ChargeComputationNeeded

    if go850 {
        // LABEL line850:
        // initialize to zero charge conductance and current
        ceqqth = 0.0;
        ceqqd = ceqqth;
        ceqqb = ceqqd;
        ceqqg = ceqqb;
        ceqqe = ceqqg;

        gcdT = 0.0;
        gcdeb = gcdT;
        gcdsb = gcdeb;
        gcddb = gcdsb;
        gcdgb = gcddb;
        gcsT = 0.0;
        gcseb = gcsT;
        gcssb = gcseb;
        gcsdb = gcssb;
        gcsgb = gcsdb;
        gcgT = 0.0;
        gcgeb = gcgT;
        gcgsb = gcgeb;
        gcgdb = gcgsb;
        gcggb = gcgdb;
        gcbT = 0.0;
        gcbeb = gcbT;
        gcbsb = gcbeb;
        gcbdb = gcbsb;
        gcbgb = gcbdb;
        gceT = 0.0;
        gcesb = gceT;
        gceeb = gcesb;
        gcedb = gceeb;
        gcegb = gcedb;
        gcTt = 0.0;

        // v3.1 wanh added for RF
        gcgmeb = 0.0;
        gcgmsb = gcgmeb;
        gcgmdb = gcgmsb;
        gcgmgmb = gcgmdb;
        ceqqgmid = 0.0;
        gcegmb = ceqqgmid;
        gcsgmb = gcegmb;
        gcdgmb = gcsgmb;
        gcgbb = 0.0;
        // v3.1 wanh added for RF end

        dxpart = if here.mode > 0.0 { 0.4 } else { 0.6 };
        sxpart = 1.0 - dxpart;
    } else {
        // LABEL line860:
        // evaluate equivalent charge current

        cqgate = ck.st.s[0][here.cqg];
        cqbody = ck.st.s[0][here.cqb];
        cqdrn = ck.st.s[0][here.cqd];
        cqsub = ck.st.s[0][here.cqe];
        cqtemp = ck.st.s[0][here.cqth];

        here.cb += cqbody;
        here.cd += cqdrn;
        ceqqg = cqgate - gcggb * vgb + gcgdb * vbd + gcgsb * vbs - gcgeb * veb - gcgT * delTemp;

        ceqqb = cqbody - gcbgb * vgb + gcbdb * vbd + gcbsb * vbs - gcbeb * veb - gcbT * delTemp;
        // v3.2 bug fix
        ceqqd = cqdrn - gcdgb * vgb + gcddb * vbd + gcdsb * vbs
            - gcdeb * veb
            - gcdT * delTemp
            - gcdgmb * vgmb;
        // 3.2 bug fix

        ceqqe = cqsub - gcegb * vgb + gcedb * vbd + gcesb * vbs
            - gceeb * veb
            - gceT * delTemp
            - gcegmb * vgmb;
        // 3.2 bug fix
        ceqqth = cqtemp - gcTt * delTemp;
        // v3.1 wanh added for RF
        if here.rgateMod == 3.0 {
            ceqqgmid = ck.st.s[0][here.cqgmid] + gcgmdb * vbd + gcgmsb * vbs - gcgmgmb * vgmb;
            // 3.2 bug fix
        } else {
            ceqqgmid = 0.0;
        }
        // v3.1 wanh added for RF end
    }

    // LABEL line900:
    if here.mode >= 0.0 {
        Gm = here.gm;
        Gmbs = here.gmbs;
        // v3.0
        Gme = here.gme;

        GmT = model.r#type * here.gmT;
        FwdSum = Gm + Gmbs + Gme;
        // v3.0
        RevSum = 0.0;

        // v2.2.2 bug fix
        cdreq = model.r#type * (here.cdrain - here.gds * vds - Gm * vgs - Gmbs * vbs - Gme * ves)
            - GmT * delTemp;
        // v3.0

        // ceqbs now is compatible with cdreq, ie. going in is +ve
        // Equivalent current source from the diode
        ceqbs = here.cjs;
        ceqbd = here.cjd;
        // Current going in is +ve
        ceqbody = -here.cbody;

        ceqgate = here.cgate;
        gigg = here.gigg;
        gigb = here.gigb;
        gige = here.gige;
        // v3.0
        gigs = here.gigs;
        gigd = here.gigd;
        gigT = model.r#type * here.gigT;

        ceqth = here.cth;
        ceqbodcon = here.cbodcon;

        gbbg = -here.gbgs;
        gbbdp = -here.gbds;
        gbbb = -here.gbbs;
        gbbp = -here.gbps;
        gbbT = -model.r#type * here.gbT;
        // v3.0
        gbbe = -here.gbes;
        gbbsp = -(gbbg + gbbdp + gbbb + gbbp + gbbe);

        gddpg = -here.gjdg;
        gddpdp = -here.gjdd;
        gddpb = -here.gjdb;
        gddpT = -model.r#type * here.gjdT;
        // v3.0
        gddpe = -here.gjde;
        gddpsp = -(gddpg + gddpdp + gddpb + gddpe);

        gsspg = -here.gjsg;
        gsspdp = -here.gjsd;
        gsspb = -here.gjsb;
        gsspT = -model.r#type * here.gjsT;
        // v3.0
        gsspe = 0.0;
        gsspsp = -(gsspg + gsspdp + gsspb + gsspe);

        gppb = -here.gbpbs;
        gppp = -here.gbpps;

        gTtg = here.gtempg;
        gTtb = here.gtempb;
        gTtdp = here.gtempd;
        gTtt = here.gtempT;

        // v3.0
        gTte = here.gtempe;
        gTtsp = -(gTtg + gTtb + gTtdp + gTte);

        // v3.0
        if truth(model.igcMod) {
            gIstotg = here.gIgsg + here.gIgcsg;
            gIstotd = here.gIgcsd;
            gIstots = here.gIgss + here.gIgcss;
            gIstotb = here.gIgcsb;
            Istoteq = model.r#type
                * (here.Igs + here.Igcs - gIstotg * vgs - here.gIgcsd * vds - here.gIgcsb * vbs);

            gIdtotg = here.gIgdg + here.gIgcdg;
            gIdtotd = here.gIgdd + here.gIgcdd;
            gIdtots = here.gIgcds;
            gIdtotb = here.gIgcdb;
            Idtoteq = model.r#type
                * (here.Igd + here.Igcd
                    - here.gIgdg * vgd
                    - here.gIgcdg * vgs
                    - here.gIgcdd * vds
                    - here.gIgcdb * vbs);

            gIgtotg = gIstotg + gIdtotg;
            gIgtotd = gIstotd + gIdtotd;
            gIgtots = gIstots + gIdtots;
            gIgtotb = gIstotb + gIdtotb;
            Igtoteq = Istoteq + Idtoteq;
        } else {
            Istoteq = 0.0;
            gIstotb = Istoteq;
            gIstots = gIstotb;
            gIstotd = gIstots;
            gIstotg = gIstotd;
            Idtoteq = 0.0;
            gIdtotb = Idtoteq;
            gIdtots = gIdtotb;
            gIdtotd = gIdtots;
            gIdtotg = gIdtotd;

            Igtoteq = 0.0;
            gIgtotb = Igtoteq;
            gIgtots = gIgtotb;
            gIgtotd = gIgtots;
            gIgtotg = gIgtotd;
        }

        // v3.1 wanh added for RF
        if here.rgateMod == 2.0 {
            T0 = vges - vgs;
        } else if here.rgateMod == 3.0 {
            T0 = vgms - vgs;
        }
        if here.rgateMod > 1.0 {
            gcrgd = here.gcrgd * T0;
            gcrgg = here.gcrgg * T0;
            gcrgs = here.gcrgs * T0;
            gcrgb = here.gcrgb * T0;

            ceqgcrg = -(gcrgd * vds + gcrgg * vgs + gcrgb * vbs);
            gcrgg -= here.gcrg;
            gcrg = here.gcrg;
        } else {
            gcrgb = 0.0;
            gcrgs = gcrgb;
            gcrgg = gcrgs;
            gcrgd = gcrgg;
            gcrg = gcrgd;
            ceqgcrg = gcrg;
        }
        // v3.1 wanh added for RF end

        // end of soimod>=0
    } else {
        Gm = -here.gm;
        Gmbs = -here.gmbs;
        // v3.0
        Gme = -here.gme;

        GmT = -model.r#type * here.gmT;
        FwdSum = 0.0;
        RevSum = -(Gm + Gmbs + Gme);
        // v3.0

        // v3.1 bug fix
        cdreq = -model.r#type
            * (here.cdrain + here.gds * vds + Gm * vgd + Gmbs * vbd + Gme * (ves - vds))
            - GmT * delTemp;

        ceqbs = here.cjd;
        ceqbd = here.cjs;
        // Current going in is +ve
        ceqbody = -here.cbody;

        ceqgate = here.cgate;
        gigg = here.gigg;
        gigb = here.gigb;
        gige = here.gige;
        // v3.0
        gigs = here.gigd;
        gigd = here.gigs;
        gigT = model.r#type * here.gigT;

        ceqth = here.cth;
        ceqbodcon = here.cbodcon;

        gbbg = -here.gbgs;
        gbbb = -here.gbbs;
        gbbp = -here.gbps;
        gbbsp = -here.gbds;
        gbbT = -model.r#type * here.gbT;
        // v3.0
        gbbe = -here.gbes;
        gbbdp = -(gbbg + gbbsp + gbbb + gbbp + gbbe);

        gddpg = -here.gjsg;
        gddpsp = -here.gjsd;
        gddpb = -here.gjsb;
        gddpT = -model.r#type * here.gjsT;
        // v3.0
        gddpe = 0.0;
        gddpdp = -(gddpg + gddpsp + gddpb + gddpe);

        gsspg = -here.gjdg;
        gsspsp = -here.gjdd;
        gsspb = -here.gjdb;
        gsspT = -model.r#type * here.gjdT;
        // v3.0
        gsspe = -here.gjde;
        gsspdp = -(gsspg + gsspsp + gsspb + gsspe);

        gppb = -here.gbpbs;
        gppp = -here.gbpps;

        gTtg = here.gtempg;
        gTtb = here.gtempb;
        gTtsp = here.gtempd;
        gTtt = here.gtempT;

        // v3.0
        gTte = here.gtempe;
        gTtdp = -(gTtg + gTtb + gTtsp + gTte);

        // v3.0
        if truth(model.igcMod) {
            gIstotg = here.gIgsg + here.gIgcdg;
            gIstotd = here.gIgcds;
            gIstots = here.gIgss + here.gIgcdd;
            gIstotb = here.gIgcdb;
            Istoteq = model.r#type
                * (here.Igs + here.Igcd - here.gIgsg * vgs - here.gIgcdg * vgd + here.gIgcdd * vds
                    - here.gIgcdb * vbd);

            gIdtotg = here.gIgdg + here.gIgcsg;
            gIdtotd = here.gIgdd + here.gIgcss;
            gIdtots = here.gIgcsd;
            gIdtotb = here.gIgcsb;
            Idtoteq = model.r#type
                * (here.Igd + here.Igcs - (here.gIgdg + here.gIgcsg) * vgd + here.gIgcsd * vds
                    - here.gIgcsb * vbd);

            gIgtotg = gIstotg + gIdtotg;
            gIgtotd = gIstotd + gIdtotd;
            gIgtots = gIstots + gIdtots;
            gIgtotb = gIstotb + gIdtotb;
            Igtoteq = Istoteq + Idtoteq;
        } else {
            Istoteq = 0.0;
            gIstotb = Istoteq;
            gIstots = gIstotb;
            gIstotd = gIstots;
            gIstotg = gIstotd;
            Idtoteq = 0.0;
            gIdtotb = Idtoteq;
            gIdtots = gIdtotb;
            gIdtotd = gIdtots;
            gIdtotg = gIdtotd;

            Igtoteq = 0.0;
            gIgtotb = Igtoteq;
            gIgtots = gIgtotb;
            gIgtotd = gIgtots;
            gIgtotg = gIgtotd;
        }

        // v3.1 wanh added for RF
        if here.rgateMod == 2.0 {
            T0 = vges - vgs;
        } else if here.rgateMod == 3.0 {
            T0 = vgms - vgs;
        }
        if here.rgateMod > 1.0 {
            gcrgd = here.gcrgs * T0;
            gcrgg = here.gcrgg * T0;
            gcrgs = here.gcrgd * T0;
            gcrgb = here.gcrgb * T0;
            ceqgcrg = -(gcrgg * vgd - gcrgs * vds + gcrgb * vbd);
            gcrgg -= here.gcrg;
            gcrg = here.gcrg;
        } else {
            gcrgb = 0.0;
            gcrgs = gcrgb;
            gcrgg = gcrgs;
            gcrgd = gcrgg;
            gcrg = gcrgd;
            ceqgcrg = gcrg;
        }
        // v3.1 wanh added for RF end
    }
    // end of soimod<0

    if model.r#type > 0.0 {
        ceqqg = ceqqg;
        ceqqb = ceqqb;
        ceqqe = ceqqe;
        ceqqd = ceqqd;
    } else {
        ceqbodcon = -ceqbodcon;
        ceqbody = -ceqbody;
        ceqgate = -ceqgate;
        ceqbs = -ceqbs;
        ceqbd = -ceqbd;
        ceqqg = -ceqqg;
        ceqqb = -ceqqb;
        ceqqd = -ceqqd;
        ceqqe = -ceqqe;

        // v3.1 wanh added for RF
        ceqgcrg = -ceqgcrg;
        if here.rgateMod == 3.0 {
            ceqqgmid = -ceqqgmid;
        }
        // v3.1 wanh added for RF end
    }

    // v3.1
    if here.soiMod != 2.0 {
        ck.rhs[here.bNode] -= mult * (ceqbody + ceqqb);
    }

    // v3.1 wanh added ceqgcrg for RF
    ck.rhs[here.gNode] -= mult * ((ceqgate + ceqqg) + Igtoteq - ceqgcrg);
    // v3.1
    // v3.1 wanh added ceqgcrg for RF end

    ck.rhs[here.dNodePrime] += mult * ((ceqbd - cdreq - ceqqd) + Idtoteq);
    // v3.0
    // v3.1 wanh added ceqqgmid for RF
    ck.rhs[here.sNodePrime] +=
        mult * ((cdreq + ceqbs + ceqqg + ceqqb + ceqqd + ceqqe) + Istoteq + ceqqgmid);
    // v3.0
    // v3.1 wanh added ceqqgmid for RF end

    ck.rhs[here.eNode] -= mult * (ceqqe);

    // v3.1 wanh added for RF
    if here.rgateMod == 2.0 {
        ck.rhs[here.gNodeExt] -= mult * (ceqgcrg);
    } else if here.rgateMod == 3.0 {
        ck.rhs[here.gNodeMid] -= mult * (ceqqgmid + ceqgcrg);
    }
    // v3.1 wanh added for RF end

    if here.bodyMod == 1.0 {
        ck.rhs[here.pNode] += mult * (ceqbodcon);
    }

    if truth(selfheat) {
        ck.rhs[here.tempNode] -= mult * (ceqth + ceqqth);
    }

    //
    // *  load y matrix
    let mat = &mut *ck.mat;
    //
    Gmin = ck.p.gmin * 1e-6;

    // v3.1 wanh added for RF
    geltd = here.grgeltd;
    if here.rgateMod == 1.0 {
        mat[h.GEgePtr] += mult * (geltd);
        mat[h.GgePtr] -= mult * (geltd);
        mat[h.GEgPtr] -= mult * (geltd);
    } else if here.rgateMod == 2.0 {
        mat[h.GEgePtr] += mult * (gcrg);
        mat[h.GEgPtr] += mult * (gcrgg);
        mat[h.GEdpPtr] += mult * (gcrgd);
        mat[h.GEspPtr] += mult * (gcrgs);
        mat[h.GgePtr] -= mult * (gcrg);
        if here.soiMod != 2.0 {
            mat[h.GEbPtr] += mult * (gcrgb);
        }
    } else if here.rgateMod == 3.0 {
        mat[h.GEgePtr] += mult * (geltd);
        mat[h.GEgmPtr] -= mult * (geltd);
        mat[h.GMgePtr] -= mult * (geltd);
        mat[h.GMgmPtr] += mult * (geltd + gcrg + gcgmgmb);

        mat[h.GMdpPtr] += mult * (gcrgd + gcgmdb);
        mat[h.GMgPtr] += mult * (gcrgg);
        mat[h.GMspPtr] += mult * (gcrgs + gcgmsb);
        mat[h.GMePtr] += mult * (gcgmeb);
        if here.soiMod != 2.0 {
            mat[h.GMbPtr] += mult * (gcrgb);
        }

        mat[h.DPgmPtr] += mult * (gcdgmb);
        mat[h.GgmPtr] -= mult * (gcrg);
        mat[h.SPgmPtr] += mult * (gcsgmb);
        mat[h.EgmPtr] += mult * (gcegmb);
    }
    // v3.1 wanh added for RF end

    // v3.0
    if here.soiMod != 0.0 {
        mat[h.DPePtr] += mult * (Gme + gddpe);
        mat[h.SPePtr] += mult * (gsspe - Gme);

        if here.soiMod != 2.0 {
            mat[h.GePtr] += mult * (gige);
            mat[h.BePtr] -= mult * (gige);
        }
    }

    mat[h.EdpPtr] += mult * (gcedb);
    mat[h.EspPtr] += mult * (gcesb);
    mat[h.DPePtr] += mult * (gcdeb);
    mat[h.SPePtr] += mult * (gcseb);
    mat[h.EgPtr] += mult * (gcegb);
    mat[h.GePtr] += mult * (gcgeb);

    // v3.1
    if here.soiMod != 2.0 {
        mat[h.EbPtr] -= mult * (gcegb + gcedb + gcesb + gceeb + gcegmb);
        // 3.2 bug fix

        // v3.1 wanh changed GbPtr for RF
        if here.rgateMod == 0.0 || here.rgateMod == 1.0 {
            mat[h.GbPtr] -= mult * (-gigb + gcggb + gcgdb + gcgsb + gcgeb - gIgtotb);
        } else {
            mat[h.GbPtr] += mult * (gigb + gcgbb + gIgtotb - gcrgb);
        }

        mat[h.DPbPtr] -=
            mult * ((-gddpb - Gmbs + gcdgb + gcddb + gcdeb + gcdsb) + gcdgmb + gIdtotb);
        // v3.2 bug fix

        mat[h.SPbPtr] -=
            mult * ((-gsspb + Gmbs + gcsgb + gcsdb + gcseb + gcssb) + gcsgmb + Gmin + gIstotb);
        // v3.2 bug fix
        mat[h.BePtr] += mult * (gbbe + gcbeb);
        // v3.0
        mat[h.BgPtr] += mult * (-gigg + gcbgb + gbbg);
        mat[h.BdpPtr] += mult * (-gigd + gcbdb + gbbdp);
        mat[h.BspPtr] += mult * (gcbsb + gbbsp - Gmin - gigs);
        mat[h.BbPtr] += mult * (-gigb + gbbb - gcbgb - gcbdb - gcbsb - gcbeb + Gmin);
    }
    // v3.1

    mat[h.EePtr] += mult * (gceeb);

    if here.rgateMod == 0.0 {
        mat[h.GgPtr] += mult * (gigg + gcggb + Gmin + gIgtotg);
        mat[h.GdpPtr] += mult * (gigd + gcgdb - Gmin + gIgtotd);
        mat[h.GspPtr] += mult * (gcgsb + gigs + gIgtots);
    } else if here.rgateMod == 1.0 {
        mat[h.GgPtr] += mult * (gigg + gcggb + Gmin + gIgtotg + geltd);
        mat[h.GdpPtr] += mult * (gigd + gcgdb - Gmin + gIgtotd);
        mat[h.GspPtr] += mult * (gcgsb + gigs + gIgtots);
    } else {
        mat[h.GgPtr] += mult * (gigg + gcggb + Gmin + gIgtotg - gcrgg);
        mat[h.GdpPtr] += mult * (gigd + gcgdb - Gmin + gIgtotd - gcrgd);
        mat[h.GspPtr] += mult * (gcgsb + gigs + gIgtots - gcrgs);
    }

    mat[h.DPgPtr] += mult * ((Gm + gcdgb) + gddpg - Gmin - gIdtotg);
    // v3.0
    mat[h.DPdpPtr] +=
        mult * ((here.drainConductance + here.gds + gddpdp + RevSum + gcddb) + Gmin - gIdtotd);
    // v3.0
    mat[h.DPspPtr] -= mult * ((-gddpsp + here.gds + FwdSum - gcdsb) + gIdtots);
    // v3.0
    mat[h.DPdPtr] -= mult * (here.drainConductance);

    mat[h.SPgPtr] += mult * (gcsgb - Gm + gsspg - gIstotg);
    // v3.0
    mat[h.SPdpPtr] -= mult * (here.gds - gsspdp + RevSum - gcsdb + gIstotd);
    // v3.0

    mat[h.SPspPtr] +=
        mult * ((here.sourceConductance + here.gds + gsspsp + FwdSum + gcssb) + Gmin - gIstots);
    // v3.0

    mat[h.SPsPtr] -= mult * (here.sourceConductance);

    mat[h.DdPtr] += mult * (here.drainConductance);
    mat[h.DdpPtr] -= mult * (here.drainConductance);

    mat[h.SsPtr] += mult * (here.sourceConductance);
    mat[h.SspPtr] -= mult * (here.sourceConductance);

    if here.bodyMod == 1.0 {
        mat[h.BpPtr] -= mult * (gppp);
        mat[h.PbPtr] += mult * (gppb);
        mat[h.PpPtr] += mult * (gppp);
    }

    if truth(selfheat) {
        mat[h.DPtempPtr] += mult * (GmT + gddpT + gcdT);
        mat[h.SPtempPtr] += mult * (-GmT + gsspT + gcsT);
        mat[h.BtempPtr] += mult * (gbbT + gcbT - gigT);
        mat[h.EtempPtr] += mult * (gceT);
        mat[h.GtempPtr] += mult * (gcgT + gigT);
        mat[h.TemptempPtr] += mult * (gTtt + 1.0 / pParam.rth + gcTt);
        mat[h.TempgPtr] += mult * (gTtg);
        mat[h.TempbPtr] += mult * (gTtb);
        mat[h.TempdpPtr] += mult * (gTtdp);
        mat[h.TempspPtr] += mult * (gTtsp);

        // v3.0
        if here.soiMod != 0.0 {
            mat[h.TempePtr] += mult * (gTte);
        }
    }

    // LABEL line1000:
}
