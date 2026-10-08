//! HiSIM_HV 1.2.1 DC/transient load (`hsmhvld.c`).
//!
//! Translated from the HiSIM_HV 1.2.1 source (Hiroshima University & STARC);
//! see the module documentation of [`super`] for the copyright notice and the
//! distribution statement.
#![allow(
    non_snake_case,
    non_upper_case_globals,
    dead_code,
    unused_parens,
    unused_assignments,
    unused_variables,
    unused_mut,
    unreachable_code,
    clippy::all
)]

use super::H;
use super::defs::*;
use super::util::*;
use crate::ctx::{InitMode, LoadCtx};
use crate::devices::bsim_common::*;

// local node numbers of the stamps (hsmhvld.c)
const dNode: usize = 0;
const dNodePrime: usize = 1;
const gNode: usize = 2;
const gNodePrime: usize = 3;
const sNode: usize = 4;
const sNodePrime: usize = 5;
const bNodePrime: usize = 6;
const bNode: usize = 7;
const dbNode: usize = 8;
const sbNode: usize = 9;
const subNode: usize = 10;
const tempNode: usize = 11;
const qiNode: usize = 12;
const qbNode: usize = 13;
const lastNode: usize = 13;
const SPICE_rhs: f64 = 1.0;
const LIM_TOL: f64 = 1.0e0;
const LIM_TOL2: f64 = 1.0e0;
const SHE_MAX_dlt: f64 = 0.1;
const C_RTH_MIN: f64 = 1.0e-4;

/// Load one HiSIM_HV instance.
pub fn load(
    model: &Model,
    modelMKS: &ModelMks,
    here: &mut Inst,
    pParam: &mut Binning,
    hereMKS: &HereMks,
    h: &H,
    ck: &mut LoadCtx,
) -> Result<(), String> {
    let xo = ck.x;
    let mut x = [0.0f64; XDIM];
    let mut isFirst: f64 = 0.0;
    let mut ydc_d = [0.0f64; XDIM];
    let mut ydc_dP = [0.0f64; XDIM];
    let mut ydc_g = [0.0f64; XDIM];
    let mut ydc_gP = [0.0f64; XDIM];
    let mut ydc_s = [0.0f64; XDIM];
    let mut ydc_sP = [0.0f64; XDIM];
    let mut ydc_bP = [0.0f64; XDIM];
    let mut ydc_b = [0.0f64; XDIM];
    let mut ydc_db = [0.0f64; XDIM];
    let mut ydc_sb = [0.0f64; XDIM];
    let mut ydc_t = [0.0f64; XDIM];
    let mut ydc_qi = [0.0f64; XDIM];
    let mut ydc_qb = [0.0f64; XDIM];
    let mut ydyn_d = [0.0f64; XDIM];
    let mut ydyn_dP = [0.0f64; XDIM];
    let mut ydyn_g = [0.0f64; XDIM];
    let mut ydyn_gP = [0.0f64; XDIM];
    let mut ydyn_s = [0.0f64; XDIM];
    let mut ydyn_sP = [0.0f64; XDIM];
    let mut ydyn_bP = [0.0f64; XDIM];
    let mut ydyn_b = [0.0f64; XDIM];
    let mut ydyn_db = [0.0f64; XDIM];
    let mut ydyn_sb = [0.0f64; XDIM];
    let mut ydyn_t = [0.0f64; XDIM];
    let mut ydyn_qi = [0.0f64; XDIM];
    let mut ydyn_qb = [0.0f64; XDIM];
    let mut vbd: f64 = 0.0;
    let mut vbs: f64 = 0.0;
    let mut vds: f64 = 0.0;
    let mut vgb: f64 = 0.0;
    let mut vgd: f64 = 0.0;
    let mut vgdo: f64 = 0.0;
    let mut vgs: f64 = 0.0;
    let mut vdbs: f64 = 0.0;
    let mut vsbs: f64 = 0.0;
    let mut vdbd: f64 = 0.0;
    let mut vges: f64 = 0.0;
    let mut vged: f64 = 0.0;
    let mut vgedo: f64 = 0.0;
    let mut vbs_jct: f64 = 0.0;
    let mut vbd_jct: f64 = 0.0;
    let mut deltemp: f64 = 0.0;
    let mut deltemp_old: f64 = 0.0;
    let mut vggp: f64 = 0.0;
    let mut vddp: f64 = 0.0;
    let mut vssp: f64 = 0.0;
    let mut vbpb: f64 = 0.0;
    let mut vbpsb: f64 = 0.0;
    let mut vbpdb: f64 = 0.0;
    let mut vdse: f64 = 0.0;
    let mut vgse: f64 = 0.0;
    let mut vbse: f64 = 0.0;
    let mut vsubs: f64 = 0.0;
    let mut ivds: f64 = 0.0;
    let mut ivgs: f64 = 0.0;
    let mut ivbs: f64 = 0.0;
    let mut ivgse: f64 = 0.0;
    let mut ivdse: f64 = 0.0;
    let mut ivbse: f64 = 0.0;
    let mut delvbs: f64 = 0.0;
    let mut delvds: f64 = 0.0;
    let mut delvgs: f64 = 0.0;
    let mut delvsbs: f64 = 0.0;
    let mut delvdbd: f64 = 0.0;
    let mut deldeltemp: f64 = 0.0;
    let mut delvdse: f64 = 0.0;
    let mut delvgse: f64 = 0.0;
    let mut delvbse: f64 = 0.0;
    let mut delvddp: f64 = 0.0;
    let mut delvssp: f64 = 0.0;
    let mut delvggp: f64 = 0.0;
    let mut delvbpb: f64 = 0.0;
    let mut delvbpdb: f64 = 0.0;
    let mut delvbpsb: f64 = 0.0;
    let mut delvsubs: f64 = 0.0;
    let mut Ids: f64 = 0.0;
    let mut gds: f64 = 0.0;
    let mut gm: f64 = 0.0;
    let mut gmbs: f64 = 0.0;
    let mut gmT: f64 = 0.0;
    let mut gds_ext: f64 = 0.0;
    let mut gm_ext: f64 = 0.0;
    let mut gmbs_ext: f64 = 0.0;
    let mut Igd: f64 = 0.0;
    let mut dIgd_dVd: f64 = 0.0;
    let mut dIgd_dVg: f64 = 0.0;
    let mut dIgd_dVb: f64 = 0.0;
    let mut dIgd_dVs: f64 = 0.0;
    let mut dIgd_dT: f64 = 0.0;
    let mut Igs: f64 = 0.0;
    let mut dIgs_dVd: f64 = 0.0;
    let mut dIgs_dVg: f64 = 0.0;
    let mut dIgs_dVb: f64 = 0.0;
    let mut dIgs_dVs: f64 = 0.0;
    let mut dIgs_dT: f64 = 0.0;
    let mut Igb: f64 = 0.0;
    let mut dIgb_dVd: f64 = 0.0;
    let mut dIgb_dVg: f64 = 0.0;
    let mut dIgb_dVb: f64 = 0.0;
    let mut dIgb_dVs: f64 = 0.0;
    let mut dIgb_dT: f64 = 0.0;
    let mut Isub: f64 = 0.0;
    let mut dIsub_dVds: f64 = 0.0;
    let mut dIsub_dVgs: f64 = 0.0;
    let mut dIsub_dVbs: f64 = 0.0;
    let mut dIsub_dT: f64 = 0.0;
    let mut Isubs: f64 = 0.0;
    let mut dIsubs_dVds: f64 = 0.0;
    let mut dIsubs_dVgs: f64 = 0.0;
    let mut dIsubs_dVbs: f64 = 0.0;
    let mut dIsubs_dT: f64 = 0.0;
    let mut dIsub_dVdse: f64 = 0.0;
    let mut dIsubs_dVdse: f64 = 0.0;
    let mut Igidl: f64 = 0.0;
    let mut dIgidl_dVds: f64 = 0.0;
    let mut dIgidl_dVgs: f64 = 0.0;
    let mut dIgidl_dVbs: f64 = 0.0;
    let mut dIgidl_dT: f64 = 0.0;
    let mut Igisl: f64 = 0.0;
    let mut dIgisl_dVds: f64 = 0.0;
    let mut dIgisl_dVgs: f64 = 0.0;
    let mut dIgisl_dVbs: f64 = 0.0;
    let mut dIgisl_dT: f64 = 0.0;
    let mut Ibd: f64 = 0.0;
    let mut Gbd: f64 = 0.0;
    let mut Gbdt: f64 = 0.0;
    let mut Ibs: f64 = 0.0;
    let mut Gbs: f64 = 0.0;
    let mut Gbst: f64 = 0.0;
    let mut Iddp: f64 = 0.0;
    let mut dIddp_dVddp: f64 = 0.0;
    let mut dIddp_dVdse: f64 = 0.0;
    let mut dIddp_dVgse: f64 = 0.0;
    let mut dIddp_dVbse: f64 = 0.0;
    let mut dIddp_dVsubs: f64 = 0.0;
    let mut dIddp_dT: f64 = 0.0;
    let mut Issp: f64 = 0.0;
    let mut dIssp_dVssp: f64 = 0.0;
    let mut dIssp_dVdse: f64 = 0.0;
    let mut dIssp_dVgse: f64 = 0.0;
    let mut dIssp_dVbse: f64 = 0.0;
    let mut dIssp_dVsubs: f64 = 0.0;
    let mut dIssp_dT: f64 = 0.0;
    let mut Iggp: f64 = 0.0;
    let mut dIggp_dVggp: f64 = 0.0;
    let mut Ibpb: f64 = 0.0;
    let mut dIbpb_dVbpb: f64 = 0.0;
    let mut Ibpdb: f64 = 0.0;
    let mut dIbpdb_dVbpdb: f64 = 0.0;
    let mut Ibpsb: f64 = 0.0;
    let mut dIbpsb_dVbpsb: f64 = 0.0;
    let mut Ith: f64 = 0.0;
    let mut dIth_dT: f64 = 0.0;
    let mut cq_d: f64 = 0.0;
    let mut cq_dP: f64 = 0.0;
    let mut cq_g: f64 = 0.0;
    let mut cq_gP: f64 = 0.0;
    let mut cq_s: f64 = 0.0;
    let mut cq_sP: f64 = 0.0;
    let mut cq_bP: f64 = 0.0;
    let mut cq_b: f64 = 0.0;
    let mut cq_db: f64 = 0.0;
    let mut cq_sb: f64 = 0.0;
    let mut cq_t: f64 = 0.0;
    let mut cur_d: f64 = 0.0;
    let mut cur_dP: f64 = 0.0;
    let mut cur_g: f64 = 0.0;
    let mut cur_gP: f64 = 0.0;
    let mut cur_s: f64 = 0.0;
    let mut cur_sP: f64 = 0.0;
    let mut cur_bP: f64 = 0.0;
    let mut cur_b: f64 = 0.0;
    let mut cur_db: f64 = 0.0;
    let mut cur_sb: f64 = 0.0;
    let mut cur_t: f64 = 0.0;
    let mut i_d: f64 = 0.0;
    let mut i_dP: f64 = 0.0;
    let mut i_g: f64 = 0.0;
    let mut i_gP: f64 = 0.0;
    let mut i_s: f64 = 0.0;
    let mut i_sP: f64 = 0.0;
    let mut i_bP: f64 = 0.0;
    let mut i_b: f64 = 0.0;
    let mut i_db: f64 = 0.0;
    let mut i_sb: f64 = 0.0;
    let mut i_t: f64 = 0.0;
    let mut Rd: f64 = 0.0;
    let mut dRd_dVdse: f64 = 0.0;
    let mut dRd_dVgse: f64 = 0.0;
    let mut dRd_dVbse: f64 = 0.0;
    let mut dRd_dVsubs: f64 = 0.0;
    let mut dRd_dT: f64 = 0.0;
    let mut Rs: f64 = 0.0;
    let mut dRs_dVdse: f64 = 0.0;
    let mut dRs_dVgse: f64 = 0.0;
    let mut dRs_dVbse: f64 = 0.0;
    let mut dRs_dVsubs: f64 = 0.0;
    let mut dRs_dT: f64 = 0.0;
    let mut GD: f64 = 0.0;
    let mut GD_dVds: f64 = 0.0;
    let mut GD_dVgs: f64 = 0.0;
    let mut GD_dVbs: f64 = 0.0;
    let mut GD_dVsubs: f64 = 0.0;
    let mut GD_dT: f64 = 0.0;
    let mut GS: f64 = 0.0;
    let mut GS_dVds: f64 = 0.0;
    let mut GS_dVgs: f64 = 0.0;
    let mut GS_dVbs: f64 = 0.0;
    let mut GS_dVsubs: f64 = 0.0;
    let mut GS_dT: f64 = 0.0;
    let mut Gth: f64 = 0.0;
    let mut GG: f64 = 0.0;
    let mut GRBPD: f64 = 0.0;
    let mut GRBPS: f64 = 0.0;
    let mut GRBPB: f64 = 0.0;
    let mut Qd: f64 = 0.0;
    let mut dQd_dVds: f64 = 0.0;
    let mut dQd_dVgs: f64 = 0.0;
    let mut dQd_dVbs: f64 = 0.0;
    let mut dQd_dT: f64 = 0.0;
    let mut Qg: f64 = 0.0;
    let mut dQg_dVds: f64 = 0.0;
    let mut dQg_dVgs: f64 = 0.0;
    let mut dQg_dVbs: f64 = 0.0;
    let mut dQg_dT: f64 = 0.0;
    let mut Qs: f64 = 0.0;
    let mut dQs_dVds: f64 = 0.0;
    let mut dQs_dVgs: f64 = 0.0;
    let mut dQs_dVbs: f64 = 0.0;
    let mut dQs_dT: f64 = 0.0;
    let mut Qb: f64 = 0.0;
    let mut dQb_dVds: f64 = 0.0;
    let mut dQb_dVgs: f64 = 0.0;
    let mut dQb_dVbs: f64 = 0.0;
    let mut dQb_dT: f64 = 0.0;
    let mut Qbd: f64 = 0.0;
    let mut Cbd: f64 = 0.0;
    let mut Cbdt: f64 = 0.0;
    let mut Qbs: f64 = 0.0;
    let mut Cbs: f64 = 0.0;
    let mut Cbst: f64 = 0.0;
    let mut Qth: f64 = 0.0;
    let mut Cth: f64 = 0.0;
    let mut Qfd: f64 = 0.0;
    let mut dQfd_dVdse: f64 = 0.0;
    let mut dQfd_dVgse: f64 = 0.0;
    let mut dQfd_dVbse: f64 = 0.0;
    let mut dQfd_dT: f64 = 0.0;
    let mut Qfs: f64 = 0.0;
    let mut dQfs_dVdse: f64 = 0.0;
    let mut dQfs_dVgse: f64 = 0.0;
    let mut dQfs_dVbse: f64 = 0.0;
    let mut dQfs_dT: f64 = 0.0;
    let mut flg_subNode: f64 = 0.0;
    let mut Veffpower: f64 = 0.0;
    let mut dVeffpower_dVds: f64 = 0.0;
    let mut dVeffpower_dVdse: f64 = 0.0;
    let mut P: f64 = 0.0;
    let mut dP_dVds: f64 = 0.0;
    let mut dP_dVgs: f64 = 0.0;
    let mut dP_dVbs: f64 = 0.0;
    let mut dP_dT: f64 = 0.0;
    let mut dP_dVdse: f64 = 0.0;
    let mut dP_dVgse: f64 = 0.0;
    let mut dP_dVbse: f64 = 0.0;
    let mut flg_tempNode: f64 = 0.0;
    let mut T0: f64 = 0.0;
    let mut T1: f64 = 0.0;
    let mut T2: f64 = 0.0;
    let mut TMF1: f64 = 0.0;
    let mut TMF2: f64 = 0.0;
    let mut flg_nqs: f64 = 0.0;
    let mut Qi_nqs: f64 = 0.0;
    let mut Qb_nqs: f64 = 0.0;
    let mut delQi_nqs: f64 = 0.0;
    let mut delQb_nqs: f64 = 0.0;
    let mut i_qi: f64 = 0.0;
    let mut i_qb: f64 = 0.0;
    let mut cq_qi: f64 = 0.0;
    let mut cq_qb: f64 = 0.0;
    let mut cur_qi: f64 = 0.0;
    let mut cur_qb: f64 = 0.0;
    let mut Iqi_nqs: f64 = 0.0;
    let mut dIqi_nqs_dVds: f64 = 0.0;
    let mut dIqi_nqs_dVgs: f64 = 0.0;
    let mut dIqi_nqs_dVbs: f64 = 0.0;
    let mut dIqi_nqs_dT: f64 = 0.0;
    let mut dIqi_nqs_dQi_nqs: f64 = 0.0;
    let mut Iqb_nqs: f64 = 0.0;
    let mut dIqb_nqs_dVds: f64 = 0.0;
    let mut dIqb_nqs_dVgs: f64 = 0.0;
    let mut dIqb_nqs_dVbs: f64 = 0.0;
    let mut dIqb_nqs_dT: f64 = 0.0;
    let mut dIqb_nqs_dQb_nqs: f64 = 0.0;
    let mut Qd_nqs: f64 = 0.0;
    let mut dQd_nqs_dVds: f64 = 0.0;
    let mut dQd_nqs_dVgs: f64 = 0.0;
    let mut dQd_nqs_dVbs: f64 = 0.0;
    let mut dQd_nqs_dT: f64 = 0.0;
    let mut dQd_nqs_dQi_nqs: f64 = 0.0;
    let mut Qs_nqs: f64 = 0.0;
    let mut dQs_nqs_dVds: f64 = 0.0;
    let mut dQs_nqs_dVgs: f64 = 0.0;
    let mut dQs_nqs_dVbs: f64 = 0.0;
    let mut dQs_nqs_dT: f64 = 0.0;
    let mut dQs_nqs_dQi_nqs: f64 = 0.0;
    let mut Qg_nqs: f64 = 0.0;
    let mut dQg_nqs_dQi_nqs: f64 = 0.0;
    let mut dQg_nqs_dQb_nqs: f64 = 0.0;
    let mut tau: f64 = 0.0;
    let mut dtau_dVds: f64 = 0.0;
    let mut dtau_dVgs: f64 = 0.0;
    let mut dtau_dVbs: f64 = 0.0;
    let mut dtau_dT: f64 = 0.0;
    let mut taub: f64 = 0.0;
    let mut dtaub_dVds: f64 = 0.0;
    let mut dtaub_dVgs: f64 = 0.0;
    let mut dtaub_dVbs: f64 = 0.0;
    let mut dtaub_dT: f64 = 0.0;
    let mut Qdrat: f64 = 0.0;
    let mut dQdrat_dVds: f64 = 0.0;
    let mut dQdrat_dVgs: f64 = 0.0;
    let mut dQdrat_dVbs: f64 = 0.0;
    let mut dQdrat_dT: f64 = 0.0;
    let mut Qi: f64 = 0.0;
    let mut dQi_dVds: f64 = 0.0;
    let mut dQi_dVgs: f64 = 0.0;
    let mut dQi_dVbs: f64 = 0.0;
    let mut dQi_dT: f64 = 0.0;
    let mut Qbulk: f64 = 0.0;
    let mut dQbulk_dVds: f64 = 0.0;
    let mut dQbulk_dVgs: f64 = 0.0;
    let mut dQbulk_dVbs: f64 = 0.0;
    let mut dQbulk_dT: f64 = 0.0;
    let mut dQi_nqs_dVds: f64 = 0.0;
    let mut dQi_nqs_dVgs: f64 = 0.0;
    let mut dQi_nqs_dVbs: f64 = 0.0;
    let mut dQb_nqs_dVds: f64 = 0.0;
    let mut dQb_nqs_dVgs: f64 = 0.0;
    let mut dQb_nqs_dVbs: f64 = 0.0;
    let mut cgdb_nqs: f64 = 0.0;
    let mut cggb_nqs: f64 = 0.0;
    let mut cgsb_nqs: f64 = 0.0;
    let mut cbdb_nqs: f64 = 0.0;
    let mut cbgb_nqs: f64 = 0.0;
    let mut cbsb_nqs: f64 = 0.0;
    let mut cddb_nqs: f64 = 0.0;
    let mut cdgb_nqs: f64 = 0.0;
    let mut cdsb_nqs: f64 = 0.0;
    let mut cgdb: f64 = 0.0;
    let mut cggb: f64 = 0.0;
    let mut cgsb: f64 = 0.0;
    let mut cbdb: f64 = 0.0;
    let mut cbgb: f64 = 0.0;
    let mut cbsb: f64 = 0.0;
    let mut cddb: f64 = 0.0;
    let mut cdgb: f64 = 0.0;
    let mut cdsb: f64 = 0.0;
    let mut ByPass: f64 = 0.0;
    let mut Check: f64 = 0.0;
    let mut Check1: f64 = 0.0;
    let mut Check2: f64 = 0.0;
    let mut Check3: f64 = 0.0;
    let mut error: f64 = 0.0;
    let mut von: f64 = 0.0;
    let mut limval: f64 = 0.0;
    let mut i_dP_hat: f64 = 0.0;
    let mut i_gP_hat: f64 = 0.0;
    let mut i_sP_hat: f64 = 0.0;
    let mut i_db_hat: f64 = 0.0;
    let mut i_sb_hat: f64 = 0.0;
    let mut ag0: f64 = 0.0;
    let mut xfact: f64 = 0.0;
    let mut ceq: f64 = 0.0;
    let mut geq: f64 = 0.0;
    let mut ChargeComputationNeeded: f64 = 0.0;
    let mut showPhysVal: f64 = 0.0;
    let mut isConv: f64 = 0.0;
    let mut vds_pre: f64 = 0.0;
    let mut i: usize = 0;
    let mut noncon_old: f64 = 0.0;

    // node voltages

    // branch voltages
    vbd = 0.0;
    vbs = 0.0;
    vds = 0.0;
    vgb = 0.0;
    vgd = 0.0;
    vgdo = 0.0;
    vgs = 0.0;
    vdbs = 0.0;
    vsbs = 0.0;
    vdbd = 0.0;
    vges = 0.0;
    vged = 0.0;
    vgedo = 0.0;
    vbs_jct = 0.0;
    vbd_jct = 0.0;
    deltemp = 0.0;
    deltemp_old = 0.0;
    vggp = 0.0;
    vddp = 0.0;
    vssp = 0.0;
    vbpb = 0.0;
    vbpsb = 0.0;
    vbpdb = 0.0;
    vdse = 0.0;
    vgse = 0.0;
    vbse = 0.0;
    vsubs = 0.0;
    // substrate bias
    ivds = 0.0;
    ivgs = 0.0;
    ivbs = 0.0;
    ivgse = 0.0;
    ivdse = 0.0;
    ivbse = 0.0;

    // delta of branch voltages
    delvbs = 0.0;
    delvds = 0.0;
    delvgs = 0.0;
    delvsbs = 0.0;
    delvdbd = 0.0;
    deldeltemp = 0.0;
    delvdse = 0.0;
    delvgse = 0.0;
    delvbse = 0.0;
    delvddp = 0.0;
    delvssp = 0.0;
    delvggp = 0.0;
    delvbpb = 0.0;
    delvbpdb = 0.0;
    delvbpsb = 0.0;
    delvsubs = 0.0;
    // substrate bias change

    // branch currents
    Ids = 0.0;
    gds = 0.0;
    gm = 0.0;
    gmbs = 0.0;
    gmT = 0.0;
    gds_ext = 0.0;
    gm_ext = 0.0;
    gmbs_ext = 0.0;
    Igd = 0.0;
    dIgd_dVd = 0.0;
    dIgd_dVg = 0.0;
    dIgd_dVb = 0.0;
    dIgd_dVs = 0.0;
    dIgd_dT = 0.0;
    Igs = 0.0;
    dIgs_dVd = 0.0;
    dIgs_dVg = 0.0;
    dIgs_dVb = 0.0;
    dIgs_dVs = 0.0;
    dIgs_dT = 0.0;
    Igb = 0.0;
    dIgb_dVd = 0.0;
    dIgb_dVg = 0.0;
    dIgb_dVb = 0.0;
    dIgb_dVs = 0.0;
    dIgb_dT = 0.0;
    Isub = 0.0;
    dIsub_dVds = 0.0;
    dIsub_dVgs = 0.0;
    dIsub_dVbs = 0.0;
    dIsub_dT = 0.0;
    Isubs = 0.0;
    dIsubs_dVds = 0.0;
    dIsubs_dVgs = 0.0;
    dIsubs_dVbs = 0.0;
    dIsubs_dT = 0.0;
    dIsub_dVdse = 0.0;
    dIsubs_dVdse = 0.0;
    Igidl = 0.0;
    dIgidl_dVds = 0.0;
    dIgidl_dVgs = 0.0;
    dIgidl_dVbs = 0.0;
    dIgidl_dT = 0.0;
    Igisl = 0.0;
    dIgisl_dVds = 0.0;
    dIgisl_dVgs = 0.0;
    dIgisl_dVbs = 0.0;
    dIgisl_dT = 0.0;
    Ibd = 0.0;
    Gbd = 0.0;
    Gbdt = 0.0;
    Ibs = 0.0;
    Gbs = 0.0;
    Gbst = 0.0;
    Iddp = 0.0;
    dIddp_dVddp = 0.0;
    dIddp_dVdse = 0.0;
    dIddp_dVgse = 0.0;
    dIddp_dVbse = 0.0;
    dIddp_dVsubs = 0.0;
    dIddp_dT = 0.0;
    Issp = 0.0;
    dIssp_dVssp = 0.0;
    dIssp_dVdse = 0.0;
    dIssp_dVgse = 0.0;
    dIssp_dVbse = 0.0;
    dIssp_dVsubs = 0.0;
    dIssp_dT = 0.0;
    Iggp = 0.0;
    dIggp_dVggp = 0.0;
    Ibpb = 0.0;
    dIbpb_dVbpb = 0.0;
    Ibpdb = 0.0;
    dIbpdb_dVbpdb = 0.0;
    Ibpsb = 0.0;
    dIbpsb_dVbpsb = 0.0;
    Ith = 0.0;
    dIth_dT = 0.0;

    // displacement currents
    cq_d = 0.0;
    cq_dP = 0.0;
    cq_g = 0.0;
    cq_gP = 0.0;
    cq_s = 0.0;
    cq_sP = 0.0;
    cq_bP = 0.0;
    cq_b = 0.0;
    cq_db = 0.0;
    cq_sb = 0.0;
    cq_t = 0.0;

    // node currents
    cur_d = 0.0;
    cur_dP = 0.0;
    cur_g = 0.0;
    cur_gP = 0.0;
    cur_s = 0.0;
    cur_sP = 0.0;
    cur_bP = 0.0;
    cur_b = 0.0;
    cur_db = 0.0;
    cur_sb = 0.0;
    cur_t = 0.0;
    i_d = 0.0;
    i_dP = 0.0;
    i_g = 0.0;
    i_gP = 0.0;
    i_s = 0.0;
    i_sP = 0.0;
    i_bP = 0.0;
    i_b = 0.0;
    i_db = 0.0;
    i_sb = 0.0;
    i_t = 0.0;

    // resistances and conductances
    Rd = 0.0;
    dRd_dVdse = 0.0;
    dRd_dVgse = 0.0;
    dRd_dVbse = 0.0;
    dRd_dVsubs = 0.0;
    dRd_dT = 0.0;
    Rs = 0.0;
    dRs_dVdse = 0.0;
    dRs_dVgse = 0.0;
    dRs_dVbse = 0.0;
    dRs_dVsubs = 0.0;
    dRs_dT = 0.0;

    GD = 0.0;
    GD_dVds = 0.0;
    GD_dVgs = 0.0;
    GD_dVbs = 0.0;
    GD_dVsubs = 0.0;
    GD_dT = 0.0;
    GS = 0.0;
    GS_dVds = 0.0;
    GS_dVgs = 0.0;
    GS_dVbs = 0.0;
    GS_dVsubs = 0.0;
    GS_dT = 0.0;
    Gth = 0.0;
    GG = 0.0;
    GRBPD = 0.0;
    GRBPS = 0.0;
    GRBPB = 0.0;
    // charges
    Qd = 0.0;
    dQd_dVds = 0.0;
    dQd_dVgs = 0.0;
    dQd_dVbs = 0.0;
    dQd_dT = 0.0;
    Qg = 0.0;
    dQg_dVds = 0.0;
    dQg_dVgs = 0.0;
    dQg_dVbs = 0.0;
    dQg_dT = 0.0;
    Qs = 0.0;
    dQs_dVds = 0.0;
    dQs_dVgs = 0.0;
    dQs_dVbs = 0.0;
    dQs_dT = 0.0;
    Qb = 0.0;
    dQb_dVds = 0.0;
    dQb_dVgs = 0.0;
    dQb_dVbs = 0.0;
    dQb_dT = 0.0;
    Qbd = 0.0;
    Cbd = 0.0;
    Cbdt = 0.0;
    Qbs = 0.0;
    Cbs = 0.0;
    Cbst = 0.0;
    Qth = 0.0;
    Cth = 0.0;
    Qfd = 0.0;
    dQfd_dVdse = 0.0;
    dQfd_dVgse = 0.0;
    dQfd_dVbse = 0.0;
    dQfd_dT = 0.0;
    Qfs = 0.0;
    dQfs_dVdse = 0.0;
    dQfs_dVgse = 0.0;
    dQfs_dVbse = 0.0;
    dQfs_dT = 0.0;

    // 5th substrate node
    flg_subNode = 0.0;
    // self heating
    Veffpower = 0.0;
    dVeffpower_dVds = 0.0;
    dVeffpower_dVdse = 0.0;
    P = 0.0;
    dP_dVds = 0.0;
    dP_dVgs = 0.0;
    dP_dVbs = 0.0;
    dP_dT = 0.0;
    dP_dVdse = 0.0;
    dP_dVgse = 0.0;
    dP_dVbse = 0.0;
    flg_tempNode = 0.0;

    // ---------------------------------------------------*
    // * smoothUpper: ceiling.
    // *      y = xmax - 0.5 ( arg + sqrt( arg^2 + 4 xmax delta ) )
    // *    arg = xmax - x - delta
    // *-----------------

    // NQS related variables
    flg_nqs = 0.0;
    Qi_nqs = 0.0;
    Qb_nqs = 0.0;
    delQi_nqs = 0.0;
    delQb_nqs = 0.0;
    i_qi = 0.0;
    i_qb = 0.0;
    cq_qi = 0.0;
    cq_qb = 0.0;
    cur_qi = 0.0;
    cur_qb = 0.0;
    Iqi_nqs = 0.0;
    dIqi_nqs_dVds = 0.0;
    dIqi_nqs_dVgs = 0.0;
    dIqi_nqs_dVbs = 0.0;
    dIqi_nqs_dT = 0.0;
    dIqi_nqs_dQi_nqs = 0.0;
    Iqb_nqs = 0.0;
    dIqb_nqs_dVds = 0.0;
    dIqb_nqs_dVgs = 0.0;
    dIqb_nqs_dVbs = 0.0;
    dIqb_nqs_dT = 0.0;
    dIqb_nqs_dQb_nqs = 0.0;
    Qd_nqs = 0.0;
    dQd_nqs_dVds = 0.0;
    dQd_nqs_dVgs = 0.0;
    dQd_nqs_dVbs = 0.0;
    dQd_nqs_dT = 0.0;
    dQd_nqs_dQi_nqs = 0.0;
    Qs_nqs = 0.0;
    dQs_nqs_dVds = 0.0;
    dQs_nqs_dVgs = 0.0;
    dQs_nqs_dVbs = 0.0;
    dQs_nqs_dT = 0.0;
    dQs_nqs_dQi_nqs = 0.0;
    Qg_nqs = 0.0;
    dQg_nqs_dQi_nqs = 0.0;
    dQg_nqs_dQb_nqs = 0.0;
    tau = 0.0;
    dtau_dVds = 0.0;
    dtau_dVgs = 0.0;
    dtau_dVbs = 0.0;
    dtau_dT = 0.0;
    taub = 0.0;
    dtaub_dVds = 0.0;
    dtaub_dVgs = 0.0;
    dtaub_dVbs = 0.0;
    dtaub_dT = 0.0;
    Qdrat = 0.0;
    dQdrat_dVds = 0.0;
    dQdrat_dVgs = 0.0;
    dQdrat_dVbs = 0.0;
    dQdrat_dT = 0.0;
    Qi = 0.0;
    dQi_dVds = 0.0;
    dQi_dVgs = 0.0;
    dQi_dVbs = 0.0;
    dQi_dT = 0.0;
    Qbulk = 0.0;
    dQbulk_dVds = 0.0;
    dQbulk_dVgs = 0.0;
    dQbulk_dVbs = 0.0;
    dQbulk_dT = 0.0;

    // output related variables
    dQi_nqs_dVds = 0.0;
    dQi_nqs_dVgs = 0.0;
    dQi_nqs_dVbs = 0.0;
    dQb_nqs_dVds = 0.0;
    dQb_nqs_dVgs = 0.0;
    dQb_nqs_dVbs = 0.0;
    cgdb_nqs = 0.0;
    cggb_nqs = 0.0;
    cgsb_nqs = 0.0;
    cbdb_nqs = 0.0;
    cbgb_nqs = 0.0;
    cbsb_nqs = 0.0;
    cddb_nqs = 0.0;
    cdgb_nqs = 0.0;
    cdsb_nqs = 0.0;
    cgdb = 0.0;
    cggb = 0.0;
    cgsb = 0.0;
    cbdb = 0.0;
    cbgb = 0.0;
    cbsb = 0.0;
    cddb = 0.0;
    cdgb = 0.0;
    cdsb = 0.0;

    // rows of conductance and capacitance matrix stamp

    // limiter, bypass, and convergence
    ByPass = 0.0;
    Check = 0.0;
    Check1 = 0.0;
    Check2 = 0.0;
    Check3 = 0.0;
    error = 0.0;
    von = 0.0;
    limval = 0.0;
    i_dP_hat = 0.0;
    i_gP_hat = 0.0;
    i_sP_hat = 0.0;
    i_db_hat = 0.0;
    i_sb_hat = 0.0;

    // predictor and numerical integration stuff
    ag0 = 0.0;
    xfact = 0.0;
    ceq = 0.0;
    geq = 0.0;
    ChargeComputationNeeded = 1.0; // .ac reads the capacitances of the last load
    showPhysVal = 0.0;
    isConv = 0.0;
    vds_pre = 0.0;
    i = 0;
    noncon_old = 0.0;

    showPhysVal = 0.0;
    Check = 1.0;
    ByPass = 0.0;
    vsubs = 0.0;
    // substrate bias
    deltemp = 0.0;
    noncon_old = ck.noncon as f64;
    flg_nqs = model.conqs;
    flg_subNode = here.subNode as f64;
    // if flg_subNode > 0, external(/internal) substrate node exists
    flg_tempNode = here.tempNode as f64;
    // if flg_tempNode > 0, external/internal temperature node exists

    // C2RS printf: printf ( "mode = %x\n" , ck.CKTmode )
    // C2RS printf: printf ( "Vd Vg Vs Vb %e %e %e %e\n" , xo[here.dNodePrime] , xo[here.gNodePrime] , xo[here.sNodePrime] , xo[here.bNodePrime] )

    if false {
        vbs = ck.st.s[0][here.s_vbs];
        vgs = ck.st.s[0][here.s_vgs];
        vds = ck.st.s[0][here.s_vds];

        vges = ck.st.s[0][here.s_vges];
        vdbd = ck.st.s[0][here.s_vdbd];
        vsbs = ck.st.s[0][here.s_vsbs];
        if flg_subNode > 0.0 {
            vsubs = ck.st.s[0][here.s_vsubs];
        }
        if flg_tempNode > 0.0 {
            deltemp = ck.st.s[0][here.s_deltemp];
        }
        vdse = ck.st.s[0][here.s_vdse];
        vgse = ck.st.s[0][here.s_vgse];
        vbse = ck.st.s[0][here.s_vbse];
        if truth(flg_nqs) {
            Qi_nqs = ck.st.s[0][here.s_qi_nqs];
            Qb_nqs = ck.st.s[0][here.s_qb_nqs];
        } else {
            Qi_nqs = 0.0;
            Qb_nqs = 0.0;
        }
        // printf("HSMHV_load: (from state0) vds.. = %e %e %e %e %e %e\n",
        // vds,vgs,vbs,vdse,vgse,vbse);
    } else if false {
        // #include "printf_ld_converged.inc"
        vbs = ck.st.s[1][here.s_vbs];
        vgs = ck.st.s[1][here.s_vgs];
        vds = ck.st.s[1][here.s_vds];

        vges = ck.st.s[1][here.s_vges];
        vdbd = ck.st.s[1][here.s_vdbd];
        vsbs = ck.st.s[1][here.s_vsbs];
        if flg_subNode > 0.0 {
            vsubs = ck.st.s[1][here.s_vsubs];
        }
        if flg_tempNode > 0.0 {
            deltemp = ck.st.s[1][here.s_deltemp];
        }
        vdse = ck.st.s[1][here.s_vdse];
        vgse = ck.st.s[1][here.s_vgse];
        vbse = ck.st.s[1][here.s_vbse];
        if truth(flg_nqs) {
            Qi_nqs = ck.st.s[1][here.s_qi_nqs];
            Qb_nqs = ck.st.s[1][here.s_qb_nqs];
        } else {
            Qi_nqs = 0.0;
            Qb_nqs = 0.0;
        }
    } else if ck.init == InitMode::Junction && here.off == 0.0 {
        vds = model.r#type * here.icVDS;
        vges = model.r#type * here.icVGS;
        vgs = vges;
        vsbs = model.r#type * here.icVBS;
        vbs = vsbs;
        vdbd = 0.0;
        if vds == 0.0 && vgs == 0.0 && vbs == 0.0 && !ck.uic {
            // set biases for starting analysis
            vsbs = 0.0;
            vdbd = vsbs;
            vbs = vdbd;
            vges = 0.1;
            vgs = vges;
            vds = 0.1;
        }
        if flg_subNode > 0.0 {
            vsubs = 0.0;
        }
        if flg_tempNode > 0.0 {
            deltemp = 0.0;
        }
        vdse = vds;
        vgse = vgs;
        Qb_nqs = 0.0;
        Qi_nqs = Qb_nqs;
    } else if ck.init == InitMode::Junction && here.off != 0.0 {
        vds = 0.0;
        vgs = vds;
        vbs = vgs;
        vges = 0.0;
        vsbs = 0.0;
        vdbd = vsbs;
        if flg_subNode > 0.0 {
            vsubs = 0.0;
        }
        if flg_tempNode > 0.0 {
            deltemp = 0.0;
        }
        vdse = vds;
        vgse = vgs;
        Qb_nqs = 0.0;
        Qi_nqs = Qb_nqs;
    } else {
        if false {
            // #include "printf_ld_converged.inc"
            // if (here->HSMHV_mode > 0) {
            // gds_ext = here->HSMHV_dIds_dVdse ;
            // } else {
            // gds_ext = + (here->HSMHV_dIds_dVdse + here->HSMHV_dIds_dVgse + here->HSMHV_dIds_dVbse) ;
            // }
            // printf("zzz %e %e\n",ckt->CKTtime,gds_ext) ;
            xfact = ck.integ.map(|i| i.h[0]).unwrap_or(0.0) / 1.0;
            ck.st.s[0][here.s_vbs] = ck.st.s[1][here.s_vbs];
            vbs = (1.0 + xfact) * (ck.st.s[1][here.s_vbs]) - (xfact * (ck.st.s[2][here.s_vbs]));
            ck.st.s[0][here.s_vgs] = ck.st.s[1][here.s_vgs];
            vgs = (1.0 + xfact) * (ck.st.s[1][here.s_vgs]) - (xfact * (ck.st.s[2][here.s_vgs]));
            ck.st.s[0][here.s_vds] = ck.st.s[1][here.s_vds];
            vds = (1.0 + xfact) * (ck.st.s[1][here.s_vds]) - (xfact * (ck.st.s[2][here.s_vds]));
            ck.st.s[0][here.s_vbd] = ck.st.s[0][here.s_vbs] - ck.st.s[0][here.s_vds];

            ck.st.s[0][here.s_vges] = ck.st.s[1][here.s_vges];
            vges = (1.0 + xfact) * (ck.st.s[1][here.s_vges]) - (xfact * (ck.st.s[2][here.s_vges]));
            ck.st.s[0][here.s_vdbd] = ck.st.s[1][here.s_vdbd];
            vdbd = (1.0 + xfact) * (ck.st.s[1][here.s_vdbd]) - (xfact * (ck.st.s[2][here.s_vdbd]));
            ck.st.s[0][here.s_vdbs] = ck.st.s[0][here.s_vdbd] + ck.st.s[0][here.s_vds];
            ck.st.s[0][here.s_vsbs] = ck.st.s[1][here.s_vsbs];
            vsbs = (1.0 + xfact) * (ck.st.s[1][here.s_vsbs]) - (xfact * (ck.st.s[2][here.s_vsbs]));
            if flg_subNode > 0.0 {
                vsubs = (1.0 + xfact) * (ck.st.s[1][here.s_vsubs])
                    - (xfact * (ck.st.s[2][here.s_vsubs]));
            }
            if flg_tempNode > 0.0 {
                deltemp = (1.0 + xfact) * (ck.st.s[1][here.s_deltemp])
                    - (xfact * (ck.st.s[2][here.s_deltemp]));
                ck.st.s[0][here.s_deltemp] = ck.st.s[1][here.s_deltemp];
            }
            ck.st.s[0][here.s_vdse] = ck.st.s[1][here.s_vdse];
            vdse = (1.0 + xfact) * (ck.st.s[1][here.s_vdse]) - (xfact * (ck.st.s[2][here.s_vdse]));
            ck.st.s[0][here.s_vgse] = ck.st.s[1][here.s_vgse];
            vgse = (1.0 + xfact) * (ck.st.s[1][here.s_vgse]) - (xfact * (ck.st.s[2][here.s_vgse]));
            ck.st.s[0][here.s_vbse] = ck.st.s[1][here.s_vbse];
            vbse = (1.0 + xfact) * (ck.st.s[1][here.s_vbse]) - (xfact * (ck.st.s[2][here.s_vbse]));
            if truth(flg_nqs) {
                ck.st.s[0][here.s_qi_nqs] = ck.st.s[1][here.s_qi_nqs];
                Qi_nqs = (1.0 + xfact) * (ck.st.s[1][here.s_qi_nqs])
                    - (xfact * (ck.st.s[2][here.s_qi_nqs]));
                ck.st.s[0][here.s_qb_nqs] = ck.st.s[1][here.s_qb_nqs];
                Qb_nqs = (1.0 + xfact) * (ck.st.s[1][here.s_qb_nqs])
                    - (xfact * (ck.st.s[2][here.s_qb_nqs]));
            } else {
                Qb_nqs = 0.0;
                Qi_nqs = Qb_nqs;
            }
        } else {
            // here->HSMHV_time = ckt->CKTtime; /\* for debug print *\/
            // get biases from CKT
            vbs = model.r#type * (xo[here.bNodePrime] - xo[here.sNodePrime]);
            vgs = model.r#type * (xo[here.gNodePrime] - xo[here.sNodePrime]);
            vds = model.r#type * (xo[here.dNodePrime] - xo[here.sNodePrime]);

            vges = model.r#type * (xo[here.gNode] - xo[here.sNodePrime]);
            vdbd = model.r#type * (xo[here.dbNode] - xo[here.dNode]);
            vsbs = model.r#type * (xo[here.sbNode] - xo[here.sNode]);
            if flg_subNode > 0.0 {
                vsubs = model.r#type * (xo[here.subNode] - xo[here.sNode]);
            }
            if flg_tempNode > 0.0 {
                deltemp = xo[here.tempNode];
            }
            vbse = model.r#type * (xo[here.bNodePrime] - xo[here.sNode]);
            vgse = model.r#type * (xo[here.gNodePrime] - xo[here.sNode]);
            vdse = model.r#type * (xo[here.dNode] - xo[here.sNode]);
            if truth(flg_nqs) {
                Qi_nqs = xo[here.qiNode];
                Qb_nqs = xo[here.qbNode];
            } else {
                Qb_nqs = 0.0;
                Qi_nqs = Qb_nqs;
            }
        }

        // printf("HSMHV_load: (from rhs   ) vds.. = %e %e %e %e %e %e\n",
        // vds,vgs,vbs,vdse,vgse,vbse);

        vbd = vbs - vds;
        vgd = vgs - vds;
        vged = vges - vds;
        vdbs = vdbd + vdse;
        vgdo = ck.st.s[0][here.s_vgs] - ck.st.s[0][here.s_vds];
        vgedo = ck.st.s[0][here.s_vges] - ck.st.s[0][here.s_vds];

        vds_pre = vds;

        // start of bypass section
        // ... no bypass in case of selfheating
        if false && !(truth(model.coselfheat)) {
            delvds = vds - ck.st.s[0][here.s_vds];
            delvgs = vgs - ck.st.s[0][here.s_vgs];
            delvbs = vbs - ck.st.s[0][here.s_vbs];
            delvdse = vdse - ck.st.s[0][here.s_vdse];
            delvgse = vgse - ck.st.s[0][here.s_vgse];
            delvbse = vbse - ck.st.s[0][here.s_vbse];
            delvdbd = vdbd - ck.st.s[0][here.s_vdbd];
            delvsbs = vsbs - ck.st.s[0][here.s_vsbs];
            if flg_subNode > 0.0 {
                delvsubs = vsubs - ck.st.s[0][here.s_vsubs];
            }
            // substrate bias change
            deldeltemp = deltemp - ck.st.s[0][here.s_deltemp];
            if truth(flg_nqs) {
                delQi_nqs = Qi_nqs - ck.st.s[0][here.s_qi_nqs];
                delQb_nqs = Qb_nqs - ck.st.s[0][here.s_qb_nqs];
            } else {
                delQb_nqs = 0.0;
                delQi_nqs = delQb_nqs;
            }

            // now let's see if we can bypass
            // ... first perform the easy cheap bypass checks ...
            // 1 2     3       3                       3    4    4     4 5                               543                   2    1
            if fabs(delvds)
                < ck.p.reltol * MAX(fabs(vds), fabs(ck.st.s[0][here.s_vds])) + ck.p.vntol
                && fabs(delvgs)
                    < ck.p.reltol * MAX(fabs(vgs), fabs(ck.st.s[0][here.s_vgs])) + ck.p.vntol
                && fabs(delvbs)
                    < ck.p.reltol * MAX(fabs(vbs), fabs(ck.st.s[0][here.s_vbs])) + ck.p.vntol
                && fabs(delvdse)
                    < ck.p.reltol * MAX(fabs(vdse), fabs(ck.st.s[0][here.s_vdse])) + ck.p.vntol
                && fabs(delvgse)
                    < ck.p.reltol * MAX(fabs(vgse), fabs(ck.st.s[0][here.s_vgse])) + ck.p.vntol
                && fabs(delvbse)
                    < ck.p.reltol * MAX(fabs(vbse), fabs(ck.st.s[0][here.s_vbse])) + ck.p.vntol
                && fabs(delvdbd)
                    < ck.p.reltol * MAX(fabs(vdbd), fabs(ck.st.s[0][here.s_vdbd])) + ck.p.vntol
                && fabs(delvsbs)
                    < ck.p.reltol * MAX(fabs(vsbs), fabs(ck.st.s[0][here.s_vsbs])) + ck.p.vntol
                && fabs(delvsubs)
                    < ck.p.reltol * MAX(fabs(vsubs), fabs(ck.st.s[0][here.s_vsubs])) + ck.p.vntol
                && fabs(delQi_nqs)
                    < ck.p.reltol * fabs(Qi_nqs) + ck.p.chgtol * ck.p.abstol + 1.0e-20
                && fabs(delQb_nqs)
                    < ck.p.reltol * fabs(Qb_nqs) + ck.p.chgtol * ck.p.abstol + 1.0e-20
            {
                // ... the first bypass checks are passed -> now do the more expensive checks ...
                if here.mode > 0.0 {
                    // forward mode
                    Ids = here.ids;
                    gds = here.dIds_dVdsi;
                    gm = here.dIds_dVgsi;
                    gmbs = here.dIds_dVbsi;
                    gmT = if flg_tempNode > 0.0 {
                        here.dIds_dTi
                    } else {
                        0.0
                    };
                    gmbs_ext = here.dIds_dVbse;
                    gds_ext = here.dIds_dVdse;
                    gm_ext = here.dIds_dVgse;
                    Isub = here.isub;
                    dIsub_dVds = here.dIsub_dVdsi;
                    dIsub_dVgs = here.dIsub_dVgsi;
                    dIsub_dVbs = here.dIsub_dVbsi;
                    dIsub_dT = if flg_tempNode > 0.0 {
                        here.dIsub_dTi
                    } else {
                        0.0
                    };
                    dIsub_dVdse = here.dIsub_dVdse;
                    Isubs = 0.0;
                    dIsubs_dVds = 0.0;
                    dIsubs_dVgs = 0.0;
                    dIsubs_dVbs = 0.0;
                    dIsubs_dT = 0.0;
                    dIsubs_dVdse = 0.0;
                    Igidl = here.igidl;
                    dIgidl_dVds = here.dIgidl_dVdsi;
                    dIgidl_dVgs = here.dIgidl_dVgsi;
                    dIgidl_dVbs = here.dIgidl_dVbsi;
                    dIgidl_dT = if flg_tempNode > 0.0 {
                        here.dIgidl_dTi
                    } else {
                        0.0
                    };
                    Igisl = here.igisl;
                    dIgisl_dVds = here.dIgisl_dVdsi;
                    dIgisl_dVgs = here.dIgisl_dVgsi;
                    dIgisl_dVbs = here.dIgisl_dVbsi;
                    dIgisl_dT = if flg_tempNode > 0.0 {
                        here.dIgisl_dTi
                    } else {
                        0.0
                    };
                    Igd = here.igd;
                    dIgd_dVd = here.dIgd_dVdsi;
                    dIgd_dVg = here.dIgd_dVgsi;
                    dIgd_dVb = here.dIgd_dVbsi;
                    dIgd_dT = if flg_tempNode > 0.0 {
                        here.dIgd_dTi
                    } else {
                        0.0
                    };
                    Igs = here.igs;
                    dIgs_dVd = here.dIgs_dVdsi;
                    dIgs_dVg = here.dIgs_dVgsi;
                    dIgs_dVb = here.dIgs_dVbsi;
                    dIgs_dT = if flg_tempNode > 0.0 {
                        here.dIgs_dTi
                    } else {
                        0.0
                    };
                    Igb = here.igb;
                    dIgb_dVd = here.dIgb_dVdsi;
                    dIgb_dVg = here.dIgb_dVgsi;
                    dIgb_dVb = here.dIgb_dVbsi;
                    dIgb_dT = if flg_tempNode > 0.0 {
                        here.dIgb_dTi
                    } else {
                        0.0
                    };
                    Ibd = here.ibd;
                    Gbd = here.gbd;
                    Gbdt = if flg_tempNode > 0.0 { here.gbdT } else { 0.0 };
                    Ibs = here.ibs;
                    Gbs = here.gbs;
                    Gbst = if flg_tempNode > 0.0 { here.gbsT } else { 0.0 };
                } else {
                    // reverse mode
                    Ids = -here.ids;
                    gds = (here.dIds_dVdsi + here.dIds_dVgsi + here.dIds_dVbsi);
                    gm = -here.dIds_dVgsi;
                    gmbs = -here.dIds_dVbsi;
                    gmT = if flg_tempNode > 0.0 {
                        -here.dIds_dTi
                    } else {
                        0.0
                    };
                    gds_ext = (here.dIds_dVdse + here.dIds_dVgse + here.dIds_dVbse);
                    gm_ext = -here.dIds_dVgse;
                    gmbs_ext = -here.dIds_dVbse;
                    Isub = 0.0;
                    dIsub_dVds = 0.0;
                    dIsub_dVgs = 0.0;
                    dIsub_dVbs = 0.0;
                    dIsub_dT = 0.0;
                    dIsub_dVdse = 0.0;
                    Isubs = here.isub;
                    dIsubs_dVds = -(here.dIsub_dVdsi + here.dIsub_dVgsi + here.dIsub_dVbsi);
                    dIsubs_dVgs = here.dIsub_dVgsi;
                    dIsubs_dVbs = here.dIsub_dVbsi;
                    dIsubs_dT = if flg_tempNode > 0.0 {
                        here.dIsub_dTi
                    } else {
                        0.0
                    };
                    dIsubs_dVdse = -here.dIsub_dVdse;
                    // = - (dIsub_dVdse + dIsub_dVbse + dIsub_dVgse)
                    Igidl = here.igisl;
                    dIgidl_dVds = -(here.dIgisl_dVdsi + here.dIgisl_dVgsi + here.dIgisl_dVbsi);
                    dIgidl_dVgs = here.dIgisl_dVgsi;
                    dIgidl_dVbs = here.dIgisl_dVbsi;
                    dIgidl_dT = if flg_tempNode > 0.0 {
                        here.dIgisl_dTi
                    } else {
                        0.0
                    };
                    Igisl = here.igidl;
                    dIgisl_dVds = -(here.dIgidl_dVdsi + here.dIgidl_dVgsi + here.dIgidl_dVbsi);
                    dIgisl_dVgs = here.dIgidl_dVgsi;
                    dIgisl_dVbs = here.dIgidl_dVbsi;
                    dIgisl_dT = if flg_tempNode > 0.0 {
                        here.dIgidl_dTi
                    } else {
                        0.0
                    };
                    Igd = here.igd;
                    dIgd_dVd = -(here.dIgs_dVdsi + here.dIgs_dVgsi + here.dIgs_dVbsi);
                    dIgd_dVg = here.dIgs_dVgsi;
                    dIgd_dVb = here.dIgs_dVbsi;
                    dIgd_dT = if flg_tempNode > 0.0 {
                        here.dIgs_dTi
                    } else {
                        0.0
                    };
                    Igs = here.igs;
                    dIgs_dVd = -(here.dIgd_dVdsi + here.dIgd_dVgsi + here.dIgd_dVbsi);
                    dIgs_dVg = here.dIgd_dVgsi;
                    dIgs_dVb = here.dIgd_dVbsi;
                    dIgs_dT = if flg_tempNode > 0.0 {
                        here.dIgd_dTi
                    } else {
                        0.0
                    };
                    Igb = here.igb;
                    dIgb_dVd = -(here.dIgb_dVdsi + here.dIgb_dVgsi + here.dIgb_dVbsi);
                    dIgb_dVg = here.dIgb_dVgsi;
                    dIgb_dVb = here.dIgb_dVbsi;
                    dIgb_dT = if flg_tempNode > 0.0 {
                        here.dIgb_dTi
                    } else {
                        0.0
                    };
                    Ibd = here.ibd;
                    Gbd = here.gbd;
                    Gbdt = if flg_tempNode > 0.0 { here.gbdT } else { 0.0 };
                    Ibs = here.ibs;
                    Gbs = here.gbs;
                    Gbst = if flg_tempNode > 0.0 { here.gbsT } else { 0.0 };
                }
                // end of reverse mode

                // for bypass control, only nonlinear static currents are considered:
                i_dP = Ids + Isub + Igidl - Igd;
                i_dP_hat = i_dP
                    + gm * delvgs
                    + gds * delvds
                    + gmbs * delvbs
                    + gmT * deldeltemp
                    + dIsub_dVgs * delvgs
                    + dIsub_dVds * delvds
                    + dIsub_dVbs * delvbs
                    + dIsub_dT * deldeltemp
                    + dIsub_dVdse * delvdse
                    + dIgidl_dVgs * delvgs
                    + dIgidl_dVds * delvds
                    + dIgidl_dVbs * delvbs
                    + dIgidl_dT * deldeltemp
                    - (dIgd_dVg * delvgs
                        + dIgd_dVd * delvds
                        + dIgd_dVb * delvbs
                        + dIgd_dT * deldeltemp)
                    + gm_ext * delvgse
                    + gds_ext * delvdse
                    + gmbs_ext * delvbse;

                i_gP = Igd + Igs + Igb;
                i_gP_hat = i_gP
                    + dIgd_dVg * delvgs
                    + dIgd_dVd * delvds
                    + dIgd_dVb * delvbs
                    + dIgd_dT * deldeltemp
                    + dIgs_dVg * delvgs
                    + dIgs_dVd * delvds
                    + dIgs_dVb * delvbs
                    + dIgs_dT * deldeltemp
                    + dIgb_dVg * delvgs
                    + dIgb_dVd * delvds
                    + dIgb_dVb * delvbs
                    + dIgb_dT * deldeltemp;

                i_sP = -Ids + Isubs + Igisl - Igs;
                i_sP_hat = i_sP - (gm * delvgs + gds * delvds + gmbs * delvbs + gmT * deldeltemp)
                    + dIsubs_dVgs * delvgs
                    + dIsubs_dVds * delvds
                    + dIsubs_dVbs * delvbs
                    + dIsubs_dT * deldeltemp
                    + dIsubs_dVdse * delvdse
                    + dIgisl_dVgs * delvgs
                    + dIgisl_dVds * delvds
                    + dIgisl_dVbs * delvbs
                    + dIgisl_dT * deldeltemp
                    - (dIgs_dVg * delvgs
                        + dIgs_dVd * delvds
                        + dIgs_dVb * delvbs
                        + dIgs_dT * deldeltemp)
                    - (gm_ext * delvgse + gds_ext * delvdse + gmbs_ext * delvbse);

                i_db = Ibd;
                i_db_hat = i_db + Gbd * delvdbd + Gbdt * deldeltemp;

                i_sb = Ibs;
                i_sb_hat = i_sb + Gbs * delvsbs + Gbst * deldeltemp;

                // ... second part of bypass checks:
                // 1 2     3               3                       3    4        4     4    43                  2    1
                if fabs(i_dP_hat - i_dP)
                    < ck.p.reltol * MAX(fabs(i_dP_hat), fabs(i_dP)) + ck.p.abstol
                    && fabs(i_gP_hat - i_gP)
                        < ck.p.reltol * MAX(fabs(i_gP_hat), fabs(i_gP)) + ck.p.abstol
                    && fabs(i_sP_hat - i_sP)
                        < ck.p.reltol * MAX(fabs(i_sP_hat), fabs(i_sP)) + ck.p.abstol
                    && fabs(i_db_hat - i_db)
                        < ck.p.reltol * MAX(fabs(i_db_hat), fabs(i_db)) + ck.p.abstol
                    && fabs(i_sb_hat - i_sb)
                        < ck.p.reltol * MAX(fabs(i_sb_hat), fabs(i_sb)) + ck.p.abstol
                {
                    // bypass code
                    vds = ck.st.s[0][here.s_vds];
                    vgs = ck.st.s[0][here.s_vgs];
                    vbs = ck.st.s[0][here.s_vbs];
                    vdse = ck.st.s[0][here.s_vdse];
                    vgse = ck.st.s[0][here.s_vgse];
                    vbse = ck.st.s[0][here.s_vbse];
                    vdbd = ck.st.s[0][here.s_vdbd];
                    vsbs = ck.st.s[0][here.s_vsbs];
                    vsubs = ck.st.s[0][here.s_vsubs];
                    deltemp = ck.st.s[0][here.s_deltemp];
                    if truth(flg_nqs) {
                        Qi_nqs = ck.st.s[0][here.s_qi_nqs];
                        Qb_nqs = ck.st.s[0][here.s_qb_nqs];
                    }

                    vges = ck.st.s[0][here.s_vges];

                    vbd = vbs - vds;
                    vgd = vgs - vds;
                    vgb = vgs - vbs;
                    vged = vges - vds;

                    vbs_jct = vsbs;
                    vbd_jct = vdbd;

                    // linear branch currents
                    vddp = model.r#type * (xo[here.dNode] - xo[here.dNodePrime]);
                    vggp = model.r#type * (xo[here.gNode] - xo[here.gNodePrime]);
                    vssp = model.r#type * (xo[here.sNode] - xo[here.sNodePrime]);
                    vbpb = model.r#type * (xo[here.bNodePrime] - xo[here.bNode]);
                    vbpdb = model.r#type * (xo[here.bNodePrime] - xo[here.dbNode]);
                    vbpsb = model.r#type * (xo[here.bNodePrime] - xo[here.sbNode]);

                    ByPass = 1.0;
                    // (bypass not included)
                }
            }
        }
        // end of Bypass section

        // C2RS printf: printf ( "vbd_p    = %12.5e\n" , vbd )
        // C2RS printf: printf ( "vbs_p    = %12.5e\n" , vbs )
        // C2RS printf: printf ( "vgs_p    = %12.5e\n" , vgs )
        // C2RS printf: printf ( "vds_p    = %12.5e\n" , vds )

        // start limiting of nonlinear branch voltages

        von = here.von;
        Check3 = 0.0;
        if ck.st.s[0][here.s_vds] >= 0.0 {
            // case vds>=0 for limiting
            limval = crate::devices::junction::fetlim(vgs, ck.st.s[0][here.s_vgs], von);
            if vgs != limval {
                vgs = limval;
                Check3 = 1.0;
            }
            if truth(Check3) {
                vds = vgs - vgd;
            }
            limval = crate::devices::junction::limvds(vds, ck.st.s[0][here.s_vds]);
            if vds != limval {
                vds = limval;
                Check3 = 2.0;
            }
            vgd = vgs - vds;

            if here.corg == 1.0 {
                limval = crate::devices::junction::fetlim(vges, ck.st.s[0][here.s_vges], von);
                if vges != limval {
                    vges = limval;
                    Check3 = 3.0;
                }
                vged = vges - vds;
            }
        } else {
            // case vds < 0 for limiting
            limval = crate::devices::junction::fetlim(vgd, vgdo, von);
            if vgd != limval {
                vgd = limval;
                Check3 = 4.0;
            }
            if truth(Check3) {
                vds = vgs - vgd;
            }
            limval = -crate::devices::junction::limvds(-vds, -(ck.st.s[0][here.s_vds]));
            if vds != limval {
                vds = limval;
                Check3 = 5.0;
            }
            vgs = vgd + vds;

            if here.corg == 1.0 {
                limval = crate::devices::junction::fetlim(vged, vgedo, von);
                if vged != limval {
                    vged = limval;
                    Check3 = 6.0;
                }
                vges = vged + vds;
            }
        }
        // end of case vds< 0 for limiting

        if vds >= 0.0 {
            // case vds >=0 for limiting of junctions
            (vbs, Check1) = pnj(vbs, ck.st.s[0][here.s_vbs], CONSTvt0, model.vcrit);
            if truth(Check1) {
                Check3 = 7.0;
            }
            vbd = vbs - vds;
            if truth(here.corbnet) {
                (vsbs, Check2) = pnj(vsbs, ck.st.s[0][here.s_vsbs], CONSTvt0, model.vcrit);
                if truth(Check2) {
                    Check3 = 8.0;
                }
            }
        } else {
            // case vds < 0 for limiting of junctions
            (vbd, Check1) = pnj(vbd, ck.st.s[0][here.s_vbd], CONSTvt0, model.vcrit);
            if truth(Check1) {
                Check3 = 9.0;
            }
            vbs = vbd + vds;
            if truth(here.corbnet) {
                (vdbd, Check2) = pnj(vdbd, ck.st.s[0][here.s_vdbd], CONSTvt0, model.vcrit);
                if truth(Check2) {
                    Check3 = 10.0;
                    vdbs = vdbd + vdse;
                }
            }
        }

        if flg_tempNode > 0.0 {
            // Logarithmic damping of deltemp beyond LIM_TOL
            deltemp_old = ck.st.s[0][here.s_deltemp];
            if deltemp > deltemp_old + LIM_TOL {
                deltemp = deltemp_old + LIM_TOL + log10((deltemp - deltemp_old) / LIM_TOL);
                Check3 = 11.0;
            } else if deltemp < deltemp_old - LIM_TOL {
                deltemp = deltemp_old - LIM_TOL - log10((deltemp_old - deltemp) / LIM_TOL);
                Check3 = 12.0;
            }
        }

        // if (Check3) printf("HSMHV_load: Check3=%d\n",Check3) ;

        // limiting completed
        if Check3 == 0.0 {
            Check = 0.0;
        }
    }
    // loading and limiting of nonlinear branch voltages is completed

    vbd = vbs - vds;
    vgd = vgs - vds;
    vgb = vgs - vbs;
    vged = vges - vds;

    vbs_jct = vsbs;
    vbd_jct = vdbd;

    // linear branch voltages
    vddp = model.r#type * (xo[here.dNode] - xo[here.dNodePrime]);

    vggp = model.r#type * (xo[here.gNode] - xo[here.gNodePrime]);

    vssp = model.r#type * (xo[here.sNode] - xo[here.sNodePrime]);

    vbpdb = model.r#type * (xo[here.bNodePrime] - xo[here.dbNode]);

    vbpb = model.r#type * (xo[here.bNodePrime] - xo[here.bNode]);

    vbpsb = model.r#type * (xo[here.bNodePrime] - xo[here.sbNode]);

    // C2RS printf: printf ( "vbd    = %12.5e\n" , vbd )
    // C2RS printf: printf ( "vbs    = %12.5e\n" , vbs )
    // C2RS printf: printf ( "vgs    = %12.5e\n" , vgs )
    // C2RS printf: printf ( "vds    = %12.5e\n" , vds )

    // After loading (and limiting of branch voltages: Start model evaluation

    // printf("HSMHV_load: vds=%e vgs=%e vbs=%e vsd=%e vgd=%e vbd=%e\n",
    // vds,vgs,vbs,-vds,vgs-vds,vbs-vds);

    if vds >= 0.0 {
        // normal mode
        here.mode = 1.0;
        ivds = vds;
        ivgs = vgs;
        ivbs = vbs;
        ivdse = vdse;
        ivgse = vgse;
        ivbse = vbse;
    } else {
        // reverse mode
        here.mode = -1.0;
        ivds = -vds;
        ivgs = vgd;
        ivbs = vbd;
        ivdse = -vdse;
        ivgse = vgse - vdse;
        ivbse = vbse - vdse;
    }

    if model.info >= 5.0 {
        // mode, bias conditions ...
        // C2RS printf: printf ( "--- variables given to HSMHVevaluate() ----\n" )
        // C2RS printf: printf ( "type   = %s\n" , ( model.r#type > 0.0 ) ? "NMOS" : "PMOS" )
        // C2RS printf: printf ( "mode   = %s\n" , ( here.mode > 0.0 ) ? "NORMAL" : "REVERSE" )
        // C2RS printf: printf ( "vbse vbs    = %12.5e %12.5e\n" , vbse , ivbs )
        // C2RS printf: printf ( "vdse vds    = %12.5e %12.5e\n" , vdse , ivds )
        // C2RS printf: printf ( "vgse vgs    = %12.5e %12.5e\n" , vgse , ivgs )
    }
    if model.info >= 6.0 {
        // input flags
        // C2RS printf: printf ( "corsrd = %s\n" , ( model.corsrd ) ? "true" : "false" )
        // C2RS printf: printf ( "coadov = %s\n" , ( model.coadov ) ? "true" : "false" )
        // C2RS printf: printf ( "coisub = %s\n" , ( model.coisub ) ? "true" : "false" )
        // C2RS printf: printf ( "coiigs = %s\n" , ( model.coiigs ) ? "true" : "false" )
        // C2RS printf: printf ( "cogidl = %s\n" , ( model.cogidl ) ? "true" : "false" )
        // C2RS printf: printf ( "coovlp = %s\n" , ( model.coovlp ) ? "true" : "false" )
        // C2RS printf: printf ( "coovlps = %s\n" , ( model.coovlps ) ? "true" : "false" )
        // C2RS printf: printf ( "coflick = %s\n" , ( model.coflick ) ? "true" : "false" )
        // C2RS printf: printf ( "coisti = %s\n" , ( model.coisti ) ? "true" : "false" )
        // C2RS printf: printf ( "conqs  = %s\n" , ( model.conqs ) ? "true" : "false" )
        // C2RS printf: printf ( "cothrml = %s\n" , ( model.cothrml ) ? "true" : "false" )
        // C2RS printf: printf ( "coign = %s\n" , ( model.coign ) ? "true" : "false" )
        // C2RS printf: printf ( "cosym   = %s\n" , ( model.cosym ) ? "true" : "false" )
        // C2RS printf: printf ( "coselfheat = %s\n" , ( model.coselfheat ) ? "true" : "false" )
    }
    // print inputs ------------AA

    // Print convergence flag
    // C2RS printf: printf ( "isConv %d " , isConv )
    // C2RS printf: printf ( "CKTtime %e " , ck.CKTtime )
    // C2RS printf: printf ( "Vb %1.3e " , ( model.r#type > 0.0 ) ? vbs : - vbs )
    // C2RS printf: printf ( "Vd %1.3e " , ( model.r#type > 0.0 ) ? vds : - vds )
    // C2RS printf: printf ( "Vg %1.3e " , ( model.r#type > 0.0 ) ? vgs : - vgs )

    // call model evaluation
    super::eval::evaluate(
        ivdse, ivgse, ivbse, ivds, ivgs, ivbs, vbs_jct, vbd_jct, vsubs, deltemp, here, model,
        pParam, modelMKS, hereMKS, ck,
    )?;

    // C2RS printf: printf ( "HSMHV_ids %e " , here.ids )
    // C2RS printf: printf ( "HSMHV_cggb %e " , here.cggb )
    // C2RS printf: printf ( "\n" )

    here.called += 1.0;

    // LABEL line755:
    // standard entry if HSMHVevaluate is bypassed
    // (could be shifted a bit forward ...)
    if here.mode > 0.0 {
        // forward mode
        Rd = here.Rd;
        dRd_dVdse = here.dRd_dVdse;
        dRd_dVgse = here.dRd_dVgse;
        dRd_dVbse = here.dRd_dVbse;
        dRd_dVsubs = if flg_subNode > 0.0 {
            here.dRd_dVsubs
        } else {
            0.0
        };
        // derivative w.r.t. Vsubs
        dRd_dT = if flg_tempNode > 0.0 {
            here.dRd_dTi
        } else {
            0.0
        };
        Rs = here.Rs;
        dRs_dVdse = here.dRs_dVdse;
        dRs_dVgse = here.dRs_dVgse;
        dRs_dVbse = here.dRs_dVbse;
        dRs_dVsubs = if flg_subNode > 0.0 {
            here.dRs_dVsubs
        } else {
            0.0
        };
        // derivative w.r.t. Vsubs
        dRs_dT = if flg_tempNode > 0.0 {
            here.dRs_dTi
        } else {
            0.0
        };
        Ids = here.ids;
        gds = here.dIds_dVdsi;
        gm = here.dIds_dVgsi;
        gmbs = here.dIds_dVbsi;
        gmT = if flg_tempNode > 0.0 {
            here.dIds_dTi
        } else {
            0.0
        };
        gmbs_ext = here.dIds_dVbse;
        gds_ext = here.dIds_dVdse;
        gm_ext = here.dIds_dVgse;

        Qd = here.qd;
        dQd_dVds = here.dQdi_dVdsi;
        dQd_dVgs = here.dQdi_dVgsi;
        dQd_dVbs = here.dQdi_dVbsi;
        dQd_dT = if flg_tempNode > 0.0 {
            here.dQdi_dTi
        } else {
            0.0
        };
        Qg = here.qg;
        dQg_dVds = here.dQg_dVdsi;
        dQg_dVgs = here.dQg_dVgsi;
        dQg_dVbs = here.dQg_dVbsi;
        dQg_dT = if flg_tempNode > 0.0 {
            here.dQg_dTi
        } else {
            0.0
        };
        Qs = here.qs;
        dQs_dVds = here.dQsi_dVdsi;
        dQs_dVgs = here.dQsi_dVgsi;
        dQs_dVbs = here.dQsi_dVbsi;
        dQs_dT = if flg_tempNode > 0.0 {
            here.dQsi_dTi
        } else {
            0.0
        };
        Qb = -(here.qg + here.qd + here.qs);
        dQb_dVds = here.dQb_dVdsi;
        dQb_dVgs = here.dQb_dVgsi;
        dQb_dVbs = here.dQb_dVbsi;
        dQb_dT = if flg_tempNode > 0.0 {
            here.dQb_dTi
        } else {
            0.0
        };
        Qfd = here.qdp;
        dQfd_dVdse = here.dqdp_dVdse;
        dQfd_dVgse = here.dqdp_dVgse;
        dQfd_dVbse = here.dqdp_dVbse;
        dQfd_dT = if flg_tempNode > 0.0 {
            here.dqdp_dTi
        } else {
            0.0
        };
        Qfs = here.qsp;
        dQfs_dVdse = here.dqsp_dVdse;
        dQfs_dVgse = here.dqsp_dVgse;
        dQfs_dVbse = here.dqsp_dVbse;
        dQfs_dT = if flg_tempNode > 0.0 {
            here.dqsp_dTi
        } else {
            0.0
        };
        Isub = here.isub;
        dIsub_dVds = here.dIsub_dVdsi;
        dIsub_dVgs = here.dIsub_dVgsi;
        dIsub_dVbs = here.dIsub_dVbsi;
        dIsub_dT = if flg_tempNode > 0.0 {
            here.dIsub_dTi
        } else {
            0.0
        };
        dIsub_dVdse = here.dIsub_dVdse;
        Isubs = 0.0;
        dIsubs_dVds = 0.0;
        dIsubs_dVgs = 0.0;
        dIsubs_dVbs = 0.0;
        dIsubs_dT = 0.0;
        dIsubs_dVdse = 0.0;
        Igidl = here.igidl;
        dIgidl_dVds = here.dIgidl_dVdsi;
        dIgidl_dVgs = here.dIgidl_dVgsi;
        dIgidl_dVbs = here.dIgidl_dVbsi;
        dIgidl_dT = if flg_tempNode > 0.0 {
            here.dIgidl_dTi
        } else {
            0.0
        };
        Igisl = here.igisl;
        dIgisl_dVds = here.dIgisl_dVdsi;
        dIgisl_dVgs = here.dIgisl_dVgsi;
        dIgisl_dVbs = here.dIgisl_dVbsi;
        dIgisl_dT = if flg_tempNode > 0.0 {
            here.dIgisl_dTi
        } else {
            0.0
        };
        Igd = here.igd;
        dIgd_dVd = here.dIgd_dVdsi;
        dIgd_dVg = here.dIgd_dVgsi;
        dIgd_dVb = here.dIgd_dVbsi;
        dIgd_dT = if flg_tempNode > 0.0 {
            here.dIgd_dTi
        } else {
            0.0
        };
        Igs = here.igs;
        dIgs_dVd = here.dIgs_dVdsi;
        dIgs_dVg = here.dIgs_dVgsi;
        dIgs_dVb = here.dIgs_dVbsi;
        dIgs_dT = if flg_tempNode > 0.0 {
            here.dIgs_dTi
        } else {
            0.0
        };
        Igb = here.igb;
        dIgb_dVd = here.dIgb_dVdsi;
        dIgb_dVg = here.dIgb_dVgsi;
        dIgb_dVb = here.dIgb_dVbsi;
        dIgb_dT = if flg_tempNode > 0.0 {
            here.dIgb_dTi
        } else {
            0.0
        };

        // ---------------------------------------------------*
        // * Junction diode.
        // *-----------------
        Ibd = here.ibd;
        Gbd = here.gbd;
        Gbdt = if flg_tempNode > 0.0 { here.gbdT } else { 0.0 };
        // Qbd = here->HSMHV_qbd ;
        Qbd = ck.st.s[0][here.s_qbd];
        Cbd = here.capbd;
        Cbdt = if flg_tempNode > 0.0 { here.gcbdT } else { 0.0 };

        Ibs = here.ibs;
        Gbs = here.gbs;
        Gbst = if flg_tempNode > 0.0 { here.gbsT } else { 0.0 };

        // Qbs = here->HSMHV_qbs ;
        Qbs = ck.st.s[0][here.s_qbs];
        Cbs = here.capbs;
        Cbst = if flg_tempNode > 0.0 { here.gcbsT } else { 0.0 };

        if truth(flg_nqs) {
            tau = here.tau;
            dtau_dVds = here.tau_dVdsi;
            dtau_dVgs = here.tau_dVgsi;
            dtau_dVbs = here.tau_dVbsi;
            dtau_dT = here.tau_dTi;
            taub = here.taub;
            dtaub_dVds = here.taub_dVdsi;
            dtaub_dVgs = here.taub_dVgsi;
            dtaub_dVbs = here.taub_dVbsi;
            dtaub_dT = here.taub_dTi;
            Qdrat = here.Xd;
            dQdrat_dVds = here.Xd_dVdsi;
            dQdrat_dVgs = here.Xd_dVgsi;
            dQdrat_dVbs = here.Xd_dVbsi;
            dQdrat_dT = here.Xd_dTi;
            Qi = here.Qi;
            dQi_dVds = here.Qi_dVdsi;
            dQi_dVgs = here.Qi_dVgsi;
            dQi_dVbs = here.Qi_dVbsi;
            dQi_dT = here.Qi_dTi;
            Qbulk = here.Qbulk;
            dQbulk_dVds = here.Qbulk_dVdsi;
            dQbulk_dVgs = here.Qbulk_dVgsi;
            dQbulk_dVbs = here.Qbulk_dVbsi;
            dQbulk_dT = here.Qbulk_dTi;
        }
    } else {
        // reverse mode
        // note: here->HSMHV_Rd and here->HSMHV_Rs are already subjected to mode handling,
        // while the following derivatives here->HSMHV_Rd_dVdse, ... are not!
        Rd = here.Rd;
        dRd_dVdse = here.dRd_dVdse;
        dRd_dVgse = here.dRd_dVgse;
        dRd_dVbse = here.dRd_dVbse;
        dRd_dVsubs = if flg_subNode > 0.0 {
            here.dRd_dVsubs
        } else {
            0.0
        };
        // derivative w.r.t. Vsubs
        dRd_dT = if flg_tempNode > 0.0 {
            here.dRd_dTi
        } else {
            0.0
        };
        Rs = here.Rs;
        dRs_dVdse = here.dRs_dVdse;
        dRs_dVgse = here.dRs_dVgse;
        dRs_dVbse = here.dRs_dVbse;
        dRs_dVsubs = if flg_subNode > 0.0 {
            here.dRs_dVsubs
        } else {
            0.0
        };
        // derivative w.r.t. Vsubs
        dRs_dT = if flg_tempNode > 0.0 {
            here.dRs_dTi
        } else {
            0.0
        };
        Ids = -here.ids;
        gds = (here.dIds_dVdsi + here.dIds_dVgsi + here.dIds_dVbsi);
        gm = -here.dIds_dVgsi;
        gmbs = -here.dIds_dVbsi;
        gmT = if flg_tempNode > 0.0 {
            -here.dIds_dTi
        } else {
            0.0
        };
        gds_ext = (here.dIds_dVdse + here.dIds_dVgse + here.dIds_dVbse);
        gm_ext = -here.dIds_dVgse;
        gmbs_ext = -here.dIds_dVbse;

        Qd = here.qs;
        dQd_dVds = -(here.dQsi_dVdsi + here.dQsi_dVgsi + here.dQsi_dVbsi);
        dQd_dVgs = here.dQsi_dVgsi;
        dQd_dVbs = here.dQsi_dVbsi;
        dQd_dT = if flg_tempNode > 0.0 {
            here.dQsi_dTi
        } else {
            0.0
        };
        Qg = here.qg;
        dQg_dVds = -(here.dQg_dVdsi + here.dQg_dVgsi + here.dQg_dVbsi);
        dQg_dVgs = here.dQg_dVgsi;
        dQg_dVbs = here.dQg_dVbsi;
        dQg_dT = if flg_tempNode > 0.0 {
            here.dQg_dTi
        } else {
            0.0
        };
        Qs = here.qd;
        dQs_dVds = -(here.dQdi_dVdsi + here.dQdi_dVgsi + here.dQdi_dVbsi);
        dQs_dVgs = here.dQdi_dVgsi;
        dQs_dVbs = here.dQdi_dVbsi;
        dQs_dT = if flg_tempNode > 0.0 {
            here.dQdi_dTi
        } else {
            0.0
        };
        Qb = -(here.qg + here.qd + here.qs);
        dQb_dVds = -(here.dQb_dVdsi + here.dQb_dVgsi + here.dQb_dVbsi);
        dQb_dVgs = here.dQb_dVgsi;
        dQb_dVbs = here.dQb_dVbsi;
        dQb_dT = if flg_tempNode > 0.0 {
            here.dQb_dTi
        } else {
            0.0
        };
        Qfd = here.qsp;
        dQfd_dVdse = -(here.dqsp_dVdse + here.dqsp_dVgse + here.dqsp_dVbse);
        dQfd_dVgse = here.dqsp_dVgse;
        dQfd_dVbse = here.dqsp_dVbse;
        dQfd_dT = if flg_tempNode > 0.0 {
            here.dqsp_dTi
        } else {
            0.0
        };
        Qfs = here.qdp;
        dQfs_dVdse = -(here.dqdp_dVdse + here.dqdp_dVgse + here.dqdp_dVbse);
        dQfs_dVgse = here.dqdp_dVgse;
        dQfs_dVbse = here.dqdp_dVbse;
        dQfs_dT = if flg_tempNode > 0.0 {
            here.dqdp_dTi
        } else {
            0.0
        };
        Isub = 0.0;
        dIsub_dVds = 0.0;
        dIsub_dVgs = 0.0;
        dIsub_dVbs = 0.0;
        dIsub_dT = 0.0;
        dIsub_dVdse = 0.0;
        Isubs = here.isub;
        dIsubs_dVds = -(here.dIsub_dVdsi + here.dIsub_dVgsi + here.dIsub_dVbsi);
        dIsubs_dVgs = here.dIsub_dVgsi;
        dIsubs_dVbs = here.dIsub_dVbsi;
        dIsubs_dT = if flg_tempNode > 0.0 {
            here.dIsub_dTi
        } else {
            0.0
        };
        dIsubs_dVdse = -here.dIsub_dVdse;
        // = - (dIsub_dVdse + dIsub_dVbse + dIsub_dVgse)
        Igidl = here.igisl;
        dIgidl_dVds = -(here.dIgisl_dVdsi + here.dIgisl_dVgsi + here.dIgisl_dVbsi);
        dIgidl_dVgs = here.dIgisl_dVgsi;
        dIgidl_dVbs = here.dIgisl_dVbsi;
        dIgidl_dT = if flg_tempNode > 0.0 {
            here.dIgisl_dTi
        } else {
            0.0
        };
        Igisl = here.igidl;
        dIgisl_dVds = -(here.dIgidl_dVdsi + here.dIgidl_dVgsi + here.dIgidl_dVbsi);
        dIgisl_dVgs = here.dIgidl_dVgsi;
        dIgisl_dVbs = here.dIgidl_dVbsi;
        dIgisl_dT = if flg_tempNode > 0.0 {
            here.dIgidl_dTi
        } else {
            0.0
        };
        // note: here->HSMHV_igd and here->HSMHV_igs are already subjected to mode handling,
        // while the following derivatives here->HSMHV_dIgd_dVdsi, ... are not!
        Igd = here.igd;
        dIgd_dVd = -(here.dIgs_dVdsi + here.dIgs_dVgsi + here.dIgs_dVbsi);
        dIgd_dVg = here.dIgs_dVgsi;
        dIgd_dVb = here.dIgs_dVbsi;
        dIgd_dT = if flg_tempNode > 0.0 {
            here.dIgs_dTi
        } else {
            0.0
        };
        Igs = here.igs;
        dIgs_dVd = -(here.dIgd_dVdsi + here.dIgd_dVgsi + here.dIgd_dVbsi);
        dIgs_dVg = here.dIgd_dVgsi;
        dIgs_dVb = here.dIgd_dVbsi;
        dIgs_dT = if flg_tempNode > 0.0 {
            here.dIgd_dTi
        } else {
            0.0
        };
        Igb = here.igb;
        dIgb_dVd = -(here.dIgb_dVdsi + here.dIgb_dVgsi + here.dIgb_dVbsi);
        dIgb_dVg = here.dIgb_dVgsi;
        dIgb_dVb = here.dIgb_dVbsi;
        dIgb_dT = if flg_tempNode > 0.0 {
            here.dIgb_dTi
        } else {
            0.0
        };

        // ---------------------------------------------------*
        // * Junction diode.
        // *-----------------
        Ibd = here.ibd;
        Gbd = here.gbd;
        Gbdt = if flg_tempNode > 0.0 { here.gbdT } else { 0.0 };
        // Qbd = here->HSMHV_qbd ;
        Qbd = ck.st.s[0][here.s_qbd];
        Cbd = here.capbd;
        Cbdt = if flg_tempNode > 0.0 { here.gcbdT } else { 0.0 };

        Ibs = here.ibs;
        Gbs = here.gbs;
        Gbst = if flg_tempNode > 0.0 { here.gbsT } else { 0.0 };

        // Qbs = here->HSMHV_qbs ;
        Qbs = ck.st.s[0][here.s_qbs];
        Cbs = here.capbs;
        Cbst = if flg_tempNode > 0.0 { here.gcbsT } else { 0.0 };

        if truth(flg_nqs) {
            tau = here.tau;
            dtau_dVds = -(here.tau_dVdsi + here.tau_dVgsi + here.tau_dVbsi);
            dtau_dVgs = here.tau_dVgsi;
            dtau_dVbs = here.tau_dVbsi;
            dtau_dT = here.tau_dTi;
            taub = here.taub;
            dtaub_dVds = -(here.taub_dVdsi + here.taub_dVgsi + here.taub_dVbsi);
            dtaub_dVgs = here.taub_dVgsi;
            dtaub_dVbs = here.taub_dVbsi;
            dtaub_dT = here.taub_dTi;
            Qdrat = 1.0 - here.Xd;
            dQdrat_dVds = (here.Xd_dVdsi + here.Xd_dVgsi + here.Xd_dVbsi);
            dQdrat_dVgs = -here.Xd_dVgsi;
            dQdrat_dVbs = -here.Xd_dVbsi;
            dQdrat_dT = -here.Xd_dTi;
            Qi = here.Qi;
            dQi_dVds = -(here.Qi_dVdsi + here.Qi_dVgsi + here.Qi_dVbsi);
            dQi_dVgs = here.Qi_dVgsi;
            dQi_dVbs = here.Qi_dVbsi;
            dQi_dT = here.Qi_dTi;
            Qbulk = here.Qbulk;
            dQbulk_dVds = -(here.Qbulk_dVdsi + here.Qbulk_dVgsi + here.Qbulk_dVbsi);
            dQbulk_dVgs = here.Qbulk_dVgsi;
            dQbulk_dVbs = here.Qbulk_dVbsi;
            dQbulk_dT = here.Qbulk_dTi;
        }
    }
    // end of reverse mode

    if flg_tempNode > 0.0 {
        if pParam.rth > C_RTH_MIN {
            Gth = 1.0 / pParam.rth;
        } else {
            Gth = 1.0 / C_RTH_MIN;
        }
        Ith = Gth * deltemp;
        dIth_dT = Gth;
        Cth = pParam.cth;
        Qth = Cth * deltemp;
        // P = Ids * (Vdsi + param * ( Vdse - Vdsi))
        // = Ids * Veffpower
        if vds * (vdse - vds) >= 0.0 {
            if pParam.powrat == 1.0 {
                Veffpower = vdse;
                dVeffpower_dVds = 0.0;
                dVeffpower_dVdse = 1.0;
            } else {
                Veffpower = vds + here.powratio * (vdse - vds);
                dVeffpower_dVds = (1.0 - here.powratio);
                dVeffpower_dVdse = here.powratio;
            }
        } else {
            Veffpower = vds;
            dVeffpower_dVds = 1.0;
            dVeffpower_dVdse = 0.0;
        }
        P = Ids * Veffpower;
        dP_dVds = gds * Veffpower + Ids * dVeffpower_dVds;
        dP_dVgs = gm * Veffpower;
        dP_dVbs = gmbs * Veffpower;
        dP_dT = gmT * Veffpower;
        dP_dVdse = gds_ext * Veffpower + Ids * dVeffpower_dVdse;
        dP_dVgse = gm_ext * Veffpower;
        dP_dVbse = gmbs_ext * Veffpower;

        // Clamping the maximum rise tempaerarure (SHEMAX)
        T1 = model.shemax * Gth;
        (T2, T0) = Fn_SU(P, T1, SHE_MAX_dlt * Gth);
        P = T2;
        dP_dVds = T0 * dP_dVds;
        dP_dVgs = T0 * dP_dVgs;
        dP_dVbs = T0 * dP_dVbs;
        dP_dT = T0 * dP_dT;
        dP_dVdse = T0 * dP_dVdse;
        dP_dVgse = T0 * dP_dVgse;
        dP_dVbse = T0 * dP_dVbse;
    } else {
        Gth = 0.0;
        Ith = 0.0;
        dIth_dT = 0.0;
        Cth = 0.0;
        Qth = 0.0;
        P = 0.0;
        dP_dVds = 0.0;
        dP_dVgs = 0.0;
        dP_dVbs = 0.0;
        dP_dT = 0.0;
        dP_dVdse = 0.0;
        dP_dVgse = 0.0;
        dP_dVbse = 0.0;
    }

    // in case of nqs: construct static contributions to the nqs equations (Iqi_nqs, Iqb_nqs)
    // and nqs charge contributions to inner drain, gate and source node (Qd_nqs, Qg_nqs, Qs_nqs)
    if truth(flg_nqs) {
        // .. tau, taub must be > 0
        if tau < 1.0e-18 {
            tau = 1.0e-18;
            dtau_dT = 0.0;
            dtau_dVbs = dtau_dT;
            dtau_dVgs = dtau_dVbs;
            dtau_dVds = dtau_dVgs;
        }
        if taub < 1.0e-18 {
            taub = 1.0e-18;
            dtaub_dT = 0.0;
            dtaub_dVbs = dtaub_dT;
            dtaub_dVgs = dtaub_dVbs;
            dtaub_dVds = dtaub_dVgs;
        }

        Iqi_nqs = (Qi_nqs - Qi) / tau;
        dIqi_nqs_dVds = -(dQi_dVds + Iqi_nqs * dtau_dVds) / tau;
        dIqi_nqs_dVgs = -(dQi_dVgs + Iqi_nqs * dtau_dVgs) / tau;
        dIqi_nqs_dVbs = -(dQi_dVbs + Iqi_nqs * dtau_dVbs) / tau;
        dIqi_nqs_dT = -(dQi_dT + Iqi_nqs * dtau_dT) / tau;
        dIqi_nqs_dQi_nqs = 1.0 / tau;

        Iqb_nqs = (Qb_nqs - Qbulk) / taub;
        dIqb_nqs_dVds = -(dQbulk_dVds + Iqb_nqs * dtaub_dVds) / taub;
        dIqb_nqs_dVgs = -(dQbulk_dVgs + Iqb_nqs * dtaub_dVgs) / taub;
        dIqb_nqs_dVbs = -(dQbulk_dVbs + Iqb_nqs * dtaub_dVbs) / taub;
        dIqb_nqs_dT = -(dQbulk_dT + Iqb_nqs * dtaub_dT) / taub;
        dIqb_nqs_dQb_nqs = 1.0 / taub;

        Qd_nqs = Qi_nqs * Qdrat;
        dQd_nqs_dVds = Qi_nqs * dQdrat_dVds;
        dQd_nqs_dVgs = Qi_nqs * dQdrat_dVgs;
        dQd_nqs_dVbs = Qi_nqs * dQdrat_dVbs;
        dQd_nqs_dT = Qi_nqs * dQdrat_dT;
        dQd_nqs_dQi_nqs = Qdrat;

        Qg_nqs = -Qi_nqs - Qb_nqs;
        dQg_nqs_dQi_nqs = -1.0;
        dQg_nqs_dQb_nqs = -1.0;

        Qs_nqs = Qi_nqs * (1.0 - Qdrat);
        dQs_nqs_dVds = -Qi_nqs * dQdrat_dVds;
        dQs_nqs_dVgs = -Qi_nqs * dQdrat_dVgs;
        dQs_nqs_dVbs = -Qi_nqs * dQdrat_dVbs;
        dQs_nqs_dT = -Qi_nqs * dQdrat_dT;
        dQs_nqs_dQi_nqs = 1.0 - Qdrat;
    } else {
        Qs_nqs = 0.0;
        Qg_nqs = Qs_nqs;
        Qd_nqs = Qg_nqs;
        Iqb_nqs = Qd_nqs;
        Iqi_nqs = Iqb_nqs;
    }

    dIgd_dVs = -(dIgd_dVd + dIgd_dVg + dIgd_dVb);
    dIgs_dVs = -(dIgs_dVd + dIgs_dVg + dIgs_dVb);
    dIgb_dVs = -(dIgb_dVd + dIgb_dVg + dIgb_dVb);

    // ---------------------------------------------------*
    // * External Resistances
    // *-----------------
    if model.corsrd == 1.0 || model.corsrd == 3.0 {
        if Rd > 0.0 {
            GD = 1.0 / Rd;
            GD_dVgs = -dRd_dVgse / Rd / Rd;
            GD_dVds = -dRd_dVdse / Rd / Rd;
            GD_dVbs = -dRd_dVbse / Rd / Rd;
            GD_dVsubs = -dRd_dVsubs / Rd / Rd;
            GD_dT = -dRd_dT / Rd / Rd;
        } else {
            GD = 0.0;
            GD_dVgs = 0.0;
            GD_dVds = 0.0;
            GD_dVbs = 0.0;
            GD_dVsubs = 0.0;
            GD_dT = 0.0;
        }
        if Rs > 0.0 {
            GS = 1.0 / Rs;
            GS_dVgs = -dRs_dVgse / Rs / Rs;
            GS_dVds = -dRs_dVdse / Rs / Rs;
            GS_dVbs = -dRs_dVbse / Rs / Rs;
            GS_dVsubs = -dRs_dVsubs / Rs / Rs;
            GS_dT = -dRs_dT / Rs / Rs;
        } else {
            GS = 0.0;
            GS_dVgs = 0.0;
            GS_dVds = 0.0;
            GS_dVbs = 0.0;
            GS_dVsubs = 0.0;
            GS_dT = 0.0;
        }
    }
    Iddp = GD * vddp;
    dIddp_dVddp = GD;
    dIddp_dVdse = GD_dVds * vddp;
    dIddp_dVgse = GD_dVgs * vddp;
    dIddp_dVbse = GD_dVbs * vddp;
    dIddp_dVsubs = GD_dVsubs * vddp;
    dIddp_dT = GD_dT * vddp;

    Issp = GS * vssp;
    dIssp_dVssp = GS;
    dIssp_dVdse = GS_dVds * vssp;
    dIssp_dVgse = GS_dVgs * vssp;
    dIssp_dVbse = GS_dVbs * vssp;
    dIssp_dVsubs = GS_dVsubs * vssp;
    dIssp_dT = GS_dT * vssp;

    if model.corg > 0.0 {
        GG = here.grg;
    } else {
        GG = 0.0;
    }
    Iggp = GG * vggp;
    dIggp_dVggp = GG;

    if model.corbnet == 1.0 && here.rbpb > 0.0 {
        GRBPB = here.grbpb;
    } else {
        GRBPB = 0.0;
    }
    Ibpb = GRBPB * vbpb;
    dIbpb_dVbpb = GRBPB;
    if model.corbnet == 1.0 && here.rbpd > 0.0 {
        GRBPD = here.grbpd;
    } else {
        GRBPD = 0.0;
    }
    Ibpdb = GRBPD * vbpdb;
    dIbpdb_dVbpdb = GRBPD;
    if model.corbnet == 1.0 && here.rbps > 0.0 {
        GRBPS = here.grbps;
    } else {
        GRBPS = 0.0;
    }
    Ibpsb = GRBPS * vbpsb;
    dIbpsb_dVbpsb = GRBPS;

    // printf("HSMHV_load: ByPass=%d\n",ByPass) ;

    if !(truth(ByPass)) {
        // no convergence check in case of Bypass
        //
        // *  check convergence
        //
        isConv = 1.0;
        if true {
            if Check == 1.0 {
                ck.noncon += 1;
                isConv = 0.0;
            } else {
                // convergence check for branch currents is done in function HSMHVconvTest
            }
        }

        ck.st.s[0][here.s_vbs] = vbs;
        ck.st.s[0][here.s_vbd] = vbd;
        ck.st.s[0][here.s_vgs] = vgs;
        ck.st.s[0][here.s_vds] = vds;
        ck.st.s[0][here.s_vsbs] = vsbs;
        ck.st.s[0][here.s_vdbs] = vdbs;
        ck.st.s[0][here.s_vdbd] = vdbd;
        ck.st.s[0][here.s_vges] = vges;
        ck.st.s[0][here.s_vsubs] = vsubs;
        ck.st.s[0][here.s_deltemp] = deltemp;
        ck.st.s[0][here.s_vdse] = vdse;
        ck.st.s[0][here.s_vgse] = vgse;
        ck.st.s[0][here.s_vbse] = vbse;
        if truth(flg_nqs) {
            ck.st.s[0][here.s_qi_nqs] = Qi_nqs;
            ck.st.s[0][here.s_qb_nqs] = Qb_nqs;
        }
        // printf("HSMHV_load: (into state0) vds.. = %e %e %e %e %e %e\n",
        // vds,vgs,vbs,vdse,vgse,vbse);

        if ck.integ.is_none() && ck.init != InitMode::Junction {
            showPhysVal = 1.0;
        }
        if truth((model.show_Given as i32 as f64)) && truth(showPhysVal) && truth(isConv) {
            isFirst = 1.0;
            if vds != vds_pre {
            } else {
            }
            if truth(isFirst) {
                isFirst = 0.0;
            }
        }
    }

    // For standard Newton method (SPICE_rhs == 0):
    // if currents (and charges) are limited -> extrapolate onto x-values
    // in SPICE mode (SPICE_rhs == 1):
    // extrapolate onto x = 0 (-> rhs_eq)
    //
    // note that
    // the charge extrapolation is replaced by extrapolation of displacement
    // currents, see below
    // ...... just for easier handling: collect node voltages in vector x:
    if !(truth(SPICE_rhs)) {
        x[dNode] = model.r#type * (xo[here.dNode]);
        x[dNodePrime] = model.r#type * (xo[here.dNodePrime]);
        x[gNode] = model.r#type * (xo[here.gNode]);
        x[gNodePrime] = model.r#type * (xo[here.gNodePrime]);
        x[sNode] = model.r#type * (xo[here.sNode]);
        x[sNodePrime] = model.r#type * (xo[here.sNodePrime]);
        x[bNodePrime] = model.r#type * (xo[here.bNodePrime]);
        x[bNode] = model.r#type * (xo[here.bNode]);
        x[dbNode] = model.r#type * (xo[here.dbNode]);
        x[sbNode] = model.r#type * (xo[here.sbNode]);
        if flg_subNode > 0.0 {
            x[subNode] = model.r#type * (xo[here.subNode]);
            // previous vsub
        } else {
            x[subNode] = 0.0;
        }
        if flg_tempNode > 0.0 {
            x[tempNode] = xo[here.tempNode];
        } else {
            x[tempNode] = 0.0;
        }
        if truth(flg_nqs) {
            x[qiNode] = xo[here.qiNode];
            x[qbNode] = xo[here.qbNode];
        } else {
            x[qiNode] = 0.0;
            x[qbNode] = 0.0;
        }
    }

    delvgs = (x[gNodePrime] - x[sNodePrime]) - vgs;
    delvds = (x[dNodePrime] - x[sNodePrime]) - vds;
    delvbs = (x[bNodePrime] - x[sNodePrime]) - vbs;
    deldeltemp = x[tempNode] - deltemp;

    if truth(delvgs) || truth(delvds) || truth(delvbs) || truth(deldeltemp) {
        Ids += gm * delvgs + gds * delvds + gmbs * delvbs + gmT * deldeltemp;
        Isub +=
            dIsub_dVgs * delvgs + dIsub_dVds * delvds + dIsub_dVbs * delvbs + dIsub_dT * deldeltemp;
        Isub += dIsub_dVdse * delvdse;
        Isubs += dIsubs_dVgs * delvgs
            + dIsubs_dVds * delvds
            + dIsubs_dVbs * delvbs
            + dIsubs_dT * deldeltemp;
        Isubs += dIsubs_dVdse * delvdse;
        Igd += dIgd_dVg * delvgs + dIgd_dVd * delvds + dIgd_dVb * delvbs + dIgd_dT * deldeltemp;
        Igs += dIgs_dVg * delvgs + dIgs_dVd * delvds + dIgs_dVb * delvbs + dIgs_dT * deldeltemp;
        Igb += dIgb_dVg * delvgs + dIgb_dVd * delvds + dIgb_dVb * delvbs + dIgb_dT * deldeltemp;
        Igidl += dIgidl_dVgs * delvgs
            + dIgidl_dVds * delvds
            + dIgidl_dVbs * delvbs
            + dIgidl_dT * deldeltemp;
        Igisl += dIgisl_dVgs * delvgs
            + dIgisl_dVds * delvds
            + dIgisl_dVbs * delvbs
            + dIgisl_dT * deldeltemp;
        P += dP_dVgs * delvgs + dP_dVds * delvds + dP_dVbs * delvbs + dP_dT * deldeltemp;
        if truth(flg_nqs) {
            Iqi_nqs += dIqi_nqs_dVgs * delvgs
                + dIqi_nqs_dVds * delvds
                + dIqi_nqs_dVbs * delvbs
                + dIqi_nqs_dT * deldeltemp;
            Iqb_nqs += dIqb_nqs_dVgs * delvgs
                + dIqb_nqs_dVds * delvds
                + dIqb_nqs_dVbs * delvbs
                + dIqb_nqs_dT * deldeltemp;
        }
    }

    delvgse = (x[gNodePrime] - x[sNode]) - vgse;
    delvdse = (x[dNode] - x[sNode]) - vdse;
    delvbse = (x[bNodePrime] - x[sNode]) - vbse;
    if flg_subNode > 0.0 {
        delvsubs = (x[subNode] - x[sNode]) - vsubs;
    }
    // substrate bias change

    if truth(delvgse) || truth(delvdse) || truth(delvbse) {
        Ids += gm_ext * delvgse + gds_ext * delvdse + gmbs_ext * delvbse;
        P += dP_dVgse * delvgse + dP_dVdse * delvdse + dP_dVbse * delvbse;
        Iddp += dIddp_dVgse * delvgse + dIddp_dVdse * delvdse + dIddp_dVbse * delvbse;
        Issp += dIssp_dVgse * delvgse + dIssp_dVdse * delvdse + dIssp_dVbse * delvbse;
    }

    if truth(delvsubs) {
        Iddp += dIddp_dVsubs * delvsubs;
        Issp += dIssp_dVsubs * delvsubs;
    }

    if truth(deldeltemp) {
        Iddp += dIddp_dT * deldeltemp;
        Issp += dIssp_dT * deldeltemp;
        Ith += dIth_dT * deldeltemp;
    }

    delvdbd = (x[dbNode] - x[dNode]) - vbd_jct;
    if truth(delvdbd) || truth(deldeltemp) {
        Ibd += Gbd * delvdbd + Gbdt * deldeltemp;
    }

    delvsbs = (x[sbNode] - x[sNode]) - vbs_jct;
    if truth(delvsbs) || truth(deldeltemp) {
        Ibs += Gbs * delvsbs + Gbst * deldeltemp;
    }

    delvddp = (x[dNode] - x[dNodePrime]) - vddp;
    if truth(delvddp) {
        Iddp += dIddp_dVddp * delvddp;
    }

    delvssp = (x[sNode] - x[sNodePrime]) - vssp;
    if truth(delvssp) {
        Issp += dIssp_dVssp * delvssp;
    }

    delvggp = (x[gNode] - x[gNodePrime]) - vggp;
    if truth(delvggp) {
        Iggp += dIggp_dVggp * delvggp;
    }

    delvbpb = (x[bNodePrime] - x[bNode]) - vbpb;
    if truth(delvbpb) {
        Ibpb += dIbpb_dVbpb * delvbpb;
    }

    delvbpdb = (x[bNodePrime] - x[dbNode]) - vbpdb;
    if truth(delvbpdb) {
        Ibpdb += dIbpdb_dVbpdb * delvbpdb;
    }

    delvbpsb = (x[bNodePrime] - x[sbNode]) - vbpsb;
    if truth(delvbpsb) {
        Ibpsb += dIbpsb_dVbpsb * delvbpsb;
    }

    if truth(flg_nqs) {
        delQi_nqs = x[qiNode] - Qi_nqs;
        if truth(delQi_nqs) {
            Iqi_nqs += dIqi_nqs_dQi_nqs * delQi_nqs;
        }
        delQb_nqs = x[qbNode] - Qb_nqs;
        if truth(delQb_nqs) {
            Iqb_nqs += dIqb_nqs_dQb_nqs * delQb_nqs;
        }
    }

    // Assemble currents into nodes
    // ... static part

    // drain node
    i_d = Iddp - Ibd;
    // intrinsic drain node
    i_dP = -Iddp + Ids + Isub + Igidl - Igd;
    // gate node
    i_g = Iggp;
    // intrinsic gate node
    i_gP = -Iggp + Igd + Igs + Igb;
    // source node
    i_s = Issp - Ibs;
    // intrinsic source node
    i_sP = -Issp - Ids + Isubs + Igisl - Igs;
    // intrinsic bulk node
    i_bP = -Isub - Isubs - Igidl - Igb - Igisl + Ibpdb + Ibpb + Ibpsb;
    // base node
    i_b = -Ibpb;
    // drain bulk node
    i_db = Ibd - Ibpdb;
    // source bulk node
    i_sb = Ibs - Ibpsb;
    // temp node
    if flg_tempNode > 0.0 {
        i_t = Ith - P;
    } else {
        i_t = 0.0;
    }
    // nqs equations
    i_qi = Iqi_nqs;
    i_qb = Iqb_nqs;

    i = 0;
    while i < XDIM {
        ydc_t[i] = 0.0;
        ydc_sb[i] = ydc_t[i];
        ydc_db[i] = ydc_sb[i];
        ydc_b[i] = ydc_db[i];
        ydc_bP[i] = ydc_b[i];
        ydc_sP[i] = ydc_bP[i];
        ydc_s[i] = ydc_sP[i];
        ydc_gP[i] = ydc_s[i];
        ydc_g[i] = ydc_gP[i];
        ydc_dP[i] = ydc_g[i];
        ydc_d[i] = ydc_dP[i];
        i += 1;
    }
    if truth(flg_nqs) {
        i = 0;
        while i < XDIM {
            ydc_qb[i] = 0.0;
            ydc_qi[i] = ydc_qb[i];
            i += 1;
        }
    }
    // drain node
    ydc_d[dNode] = dIddp_dVddp + dIddp_dVdse + Gbd;
    ydc_d[dNodePrime] = -dIddp_dVddp;
    // ydc_d[gNode] = 0.0 ;
    ydc_d[gNodePrime] = dIddp_dVgse;
    ydc_d[sNode] = -(dIddp_dVdse + dIddp_dVgse + dIddp_dVbse) - dIddp_dVsubs;
    // ydc_d[sNodePrime] = 0.0 ;
    ydc_d[bNodePrime] = dIddp_dVbse;
    // ydc_d[bNode] = 0.0 ;
    ydc_d[dbNode] = -Gbd;
    // ydc_d[sbNode] = 0.0 ;
    ydc_d[subNode] = dIddp_dVsubs;
    ydc_d[tempNode] = dIddp_dT - Gbdt;

    // intrinsic drain node
    ydc_dP[dNode] = -(dIddp_dVddp + dIddp_dVdse) + gds_ext + dIsub_dVdse;
    ydc_dP[dNodePrime] = dIddp_dVddp + gds + dIsub_dVds + dIgidl_dVds - dIgd_dVd;
    // ydc_dP[gNode] = 0.0;
    ydc_dP[gNodePrime] = -dIddp_dVgse + gm_ext + gm + dIsub_dVgs + dIgidl_dVgs - dIgd_dVg;
    ydc_dP[sNode] =
        dIddp_dVdse + dIddp_dVgse + dIddp_dVbse + dIddp_dVsubs + (-gds_ext - gm_ext - gmbs_ext);
    ydc_dP[sNodePrime] = -(gds + dIsub_dVds + dIgidl_dVds)
        - (gm + dIsub_dVgs + dIgidl_dVgs)
        - (gmbs + dIsub_dVbs + dIgidl_dVbs)
        - dIgd_dVs;
    ydc_dP[bNodePrime] = -dIddp_dVbse + gmbs_ext + gmbs + dIsub_dVbs + dIgidl_dVbs - dIgd_dVb;
    // ydc_dP[bNode] = 0.0;
    // ydc_dP[dbNode] = 0.0 ;
    // ydc_dP[sbNode] = 0.0 ;
    ydc_dP[subNode] = -dIddp_dVsubs;
    ydc_dP[tempNode] = -dIddp_dT + gmT + dIsub_dT + dIgidl_dT - dIgd_dT;

    // gate node
    // ydc_g[dNode] = 0.0 ;
    // ydc_g[dNodePrime] = 0.0 ;
    ydc_g[gNode] = dIggp_dVggp;
    ydc_g[gNodePrime] = -dIggp_dVggp;
    // ydc_g[sNode] = 0.0 ;
    // ydc_g[sNodePrime] = 0.0 ;
    // ydc_g[bNodePrime] = 0.0 ;
    // ydc_g[bNode] = 0.0 ;
    // ydc_g[dbNode] = 0.0 ;
    // ydc_g[sbNode] = 0.0 ;
    // ydc_g[tempNode] = 0.0 ;

    // intrinsic gate node
    // ydc_gP[dNode] = 0.0 ;
    ydc_gP[dNodePrime] = dIgd_dVd + dIgs_dVd + dIgb_dVd;
    ydc_gP[gNode] = -dIggp_dVggp;
    ydc_gP[gNodePrime] = dIggp_dVggp + dIgd_dVg + dIgs_dVg + dIgb_dVg;
    // ydc_gP[sNode] = 0.0 ;
    ydc_gP[sNodePrime] = dIgd_dVs + dIgs_dVs + dIgb_dVs;
    ydc_gP[bNodePrime] = dIgd_dVb + dIgs_dVb + dIgb_dVb;
    // ydc_gP[bNode] = 0.0 ;
    // ydc_gP[dbNode] = 0.0 ;
    // ydc_gP[sbNode] = 0.0 ;
    ydc_gP[tempNode] = dIgd_dT + dIgs_dT + dIgb_dT;

    // source node
    ydc_s[dNode] = dIssp_dVdse;
    // ydc_s[dNodePrime] = 0.0
    // ydc_s[gNode] = 0.0
    ydc_s[gNodePrime] = dIssp_dVgse;
    ydc_s[sNode] = dIssp_dVssp - (dIssp_dVgse + dIssp_dVdse + dIssp_dVbse) - dIssp_dVsubs + Gbs;
    ydc_s[sNodePrime] = -dIssp_dVssp;
    ydc_s[bNodePrime] = dIssp_dVbse;
    // ydc_s[bNode] = 0.0
    // ydc_s[dbNode] = 0.0
    ydc_s[sbNode] = -Gbs;
    ydc_s[subNode] = dIssp_dVsubs;
    ydc_s[tempNode] = dIssp_dT - Gbst;

    // intrinsic source node
    ydc_sP[dNode] = -dIssp_dVdse - gds_ext + dIsubs_dVdse;
    ydc_sP[dNodePrime] = -gds + dIsubs_dVds + dIgisl_dVds - dIgs_dVd;
    // ydc_sP[gNode] = 0.0 ;
    ydc_sP[gNodePrime] = -dIssp_dVgse - gm_ext - gm + dIsubs_dVgs + dIgisl_dVgs - dIgs_dVg;
    ydc_sP[sNode] = -dIssp_dVssp - (-dIssp_dVdse - dIssp_dVgse - dIssp_dVbse)
        + dIssp_dVsubs
        + (gds_ext + gm_ext + gmbs_ext);
    ydc_sP[sNodePrime] = dIssp_dVssp
        - (-gds + dIsubs_dVds + dIgisl_dVds)
        - (-gm + dIsubs_dVgs + dIgisl_dVgs)
        - (-gmbs + dIsubs_dVbs + dIgisl_dVbs)
        - dIgs_dVs;
    ydc_sP[bNodePrime] = -dIssp_dVbse - gmbs_ext - gmbs + dIsubs_dVbs + dIgisl_dVbs - dIgs_dVb;
    // ydc_sP[bNode] = 0.0 ;
    // ydc_sP[dbNode] = 0.0 ;
    // ydc_sP[sbNode] = 0.0 ;
    ydc_sP[subNode] = -dIssp_dVsubs;
    ydc_sP[tempNode] = -dIssp_dT - gmT + dIsubs_dT + dIgisl_dT - dIgs_dT;
    // intrinsic bulk node
    ydc_bP[dNode] = -dIsub_dVdse - dIsubs_dVdse;
    ydc_bP[dNodePrime] = -dIsub_dVds - dIsubs_dVds - dIgidl_dVds - dIgb_dVd - dIgisl_dVds;
    // ydc_bP[gNode] = 0.0 ;
    ydc_bP[gNodePrime] = -dIsub_dVgs - dIsubs_dVgs - dIgidl_dVgs - dIgb_dVg - dIgisl_dVgs;
    // ydc_bP[sNode] = 0.0 ;
    ydc_bP[sNodePrime] = -(-dIsub_dVds - dIsubs_dVds - dIgidl_dVds - dIgisl_dVds)
        - (-dIsub_dVgs - dIsubs_dVgs - dIgidl_dVgs - dIgisl_dVgs)
        - (-dIsub_dVbs - dIsubs_dVbs - dIgidl_dVbs - dIgisl_dVbs)
        - dIgb_dVs;
    ydc_bP[bNodePrime] = -dIsub_dVbs - dIsubs_dVbs - dIgidl_dVbs - dIgb_dVb - dIgisl_dVbs
        + dIbpdb_dVbpdb
        + dIbpb_dVbpb
        + dIbpsb_dVbpsb;
    ydc_bP[bNode] = -dIbpb_dVbpb;
    ydc_bP[dbNode] = -dIbpdb_dVbpdb;
    ydc_bP[sbNode] = -dIbpsb_dVbpsb;
    ydc_bP[tempNode] = -dIsub_dT - dIsubs_dT - dIgidl_dT - dIgb_dT - dIgisl_dT;
    // bulk node
    // ydc_b[dNode] = 0.0 ;
    // ydc_b[dNodePrime] = 0.0 ;
    // ydc_b[gNode] = 0.0 ;
    // ydc_b[gNodePrime] = 0.0 ;
    // ydc_b[sNode] = 0.0 ;
    // ydc_b[sNodePrime] = 0.0 ;
    ydc_b[bNodePrime] = -dIbpb_dVbpb;
    ydc_b[bNode] = dIbpb_dVbpb;
    // ydc_b[dbNode] = 0.0 ;
    // ydc_b[sbNode] = 0.0 ;
    // ydc_b[tempNode] = 0.0 ;

    // drain bulk node
    ydc_db[dNode] = -Gbd;
    // ydc_db[dNodePrime] = 0.0 ;
    // ydc_db[gNode] = 0.0 ;
    // ydc_db[gNodePrime] = 0.0 ;
    // ydc_db[sNode] = 0.0 ;
    // ydc_db[sNodePrime] = 0.0 ;
    ydc_db[bNodePrime] = -dIbpdb_dVbpdb;
    // ydc_db[bNode] = 0.0 ;
    ydc_db[dbNode] = Gbd + dIbpdb_dVbpdb;
    // ydc_db[sbNode] = 0.0 ;
    ydc_db[tempNode] = Gbdt;
    // source bulk node
    // ydc_sb[dNode] = 0.0 ;
    // ydc_sb[dNodePrime] = 0.0 ;
    // ydc_sb[gNode] = 0.0 ;
    // ydc_sb[gNodePrime] = 0.0 ;
    ydc_sb[sNode] = -Gbs;
    // ydc_sb[sNodePrime] = 0.0 ;
    ydc_sb[bNodePrime] = -dIbpsb_dVbpsb;
    // ydc_sb[bNode] = 0.0 ;
    // ydc_sb[dbNode] = 0.0 ;
    ydc_sb[sbNode] = Gbs + dIbpsb_dVbpsb;
    ydc_sb[tempNode] = Gbst;
    // temp node
    ydc_t[dNode] = -dP_dVdse;
    ydc_t[dNodePrime] = -dP_dVds;
    // ydc_t[gNode] = 0.0 ;
    ydc_t[gNodePrime] = -dP_dVgs - dP_dVgse;
    ydc_t[sNode] = -(-dP_dVdse - dP_dVgse - dP_dVbse);
    ydc_t[sNodePrime] = -(-dP_dVds - dP_dVgs - dP_dVbs);
    ydc_t[bNodePrime] = -dP_dVbs - dP_dVbse;
    // ydc_t[bNode] = 0.0 ;
    // ydc_t[dbNode] = 0.0 ;
    // ydc_t[sbNode] = 0.0 ;
    ydc_t[tempNode] = dIth_dT - dP_dT;

    // additional entries for flat nqs handling
    if truth(flg_nqs) {
        ydc_qi[dNodePrime] = dIqi_nqs_dVds;
        ydc_qi[gNodePrime] = dIqi_nqs_dVgs;
        ydc_qi[sNodePrime] = -(dIqi_nqs_dVds + dIqi_nqs_dVgs + dIqi_nqs_dVbs);
        ydc_qi[bNodePrime] = dIqi_nqs_dVbs;
        ydc_qi[tempNode] = dIqi_nqs_dT;
        ydc_qi[qiNode] = dIqi_nqs_dQi_nqs;
        // ydc_qi[qbNode]=   0.0 ;
        ydc_qb[dNodePrime] = dIqb_nqs_dVds;
        ydc_qb[gNodePrime] = dIqb_nqs_dVgs;
        ydc_qb[sNodePrime] = -(dIqb_nqs_dVds + dIqb_nqs_dVgs + dIqb_nqs_dVbs);
        ydc_qb[bNodePrime] = dIqb_nqs_dVbs;
        ydc_qb[tempNode] = dIqb_nqs_dT;
        // ydc_qb[qiNode]=   0.0 ;
        ydc_qb[qbNode] = dIqb_nqs_dQb_nqs;
    }

    // Preset vectors and matrix for dynamic part

    cq_qb = 0.0;
    cq_qi = cq_qb;
    cq_t = cq_qi;
    cq_sb = cq_t;
    cq_db = cq_sb;
    cq_b = cq_db;
    cq_bP = cq_b;
    cq_sP = cq_bP;
    cq_s = cq_sP;
    cq_gP = cq_s;
    cq_g = cq_gP;
    cq_dP = cq_g;
    cq_d = cq_dP;
    i = 0;
    while i < XDIM {
        ydyn_t[i] = 0.0;
        ydyn_sb[i] = ydyn_t[i];
        ydyn_db[i] = ydyn_sb[i];
        ydyn_b[i] = ydyn_db[i];
        ydyn_bP[i] = ydyn_b[i];
        ydyn_sP[i] = ydyn_bP[i];
        ydyn_s[i] = ydyn_sP[i];
        ydyn_gP[i] = ydyn_s[i];
        ydyn_g[i] = ydyn_gP[i];
        ydyn_dP[i] = ydyn_g[i];
        ydyn_d[i] = ydyn_dP[i];
        i += 1;
    }
    if truth(flg_nqs) {
        i = 0;
        while i < XDIM {
            ydyn_qb[i] = 0.0;
            ydyn_qi[i] = ydyn_qb[i];
            i += 1;
        }
    }

    ag0 = ck.integ.map(|i| i.ag[0]).unwrap_or(0.0);
    if truth(ChargeComputationNeeded) {
        // start handling of dynamic part

        if !(truth(ByPass)) {
            // loading of state vector not necessary in case of Bypass

            // intrinsic gate node (without fringing charges)
            ck.st.s[0][here.s_qg] = Qg + Qg_nqs;

            // intrinsic drain node
            ck.st.s[0][here.s_qd] = Qd + Qd_nqs;

            // intrinsic bulk node
            ck.st.s[0][here.s_qb] = Qb + Qb_nqs;

            // drain bulk node
            ck.st.s[0][here.s_qbd] = Qbd;

            // source bulk node
            ck.st.s[0][here.s_qbs] = Qbs;

            // temp node
            ck.st.s[0][here.s_qth] = Qth;

            // fringing charges
            ck.st.s[0][here.s_qfd] = Qfd;
            ck.st.s[0][here.s_qfs] = Qfs;

            // nqs charges Qi_nqs, Qb_nqs: already loaded above
            // if ( flg_nqs ) {
            // *(ckt->CKTstate0 + here->HSMHVqi_nqs) = Qi_nqs;
            // *(ckt->CKTstate0 + here->HSMHVqb_nqs) = Qb_nqs;
            // }
        }

        // ... assemble capacitance matrix

        // ...... drain node
        ydyn_d[dNode] = dQfd_dVdse + Cbd;
        // ydyn_d[dNodePrime] = 0.0 ;
        // ydyn_d[gNode] = 0.0 ;
        ydyn_d[gNodePrime] = dQfd_dVgse;
        ydyn_d[sNode] = -(dQfd_dVdse + dQfd_dVgse + dQfd_dVbse);
        // ydyn_d[sNodePrime ] = 0.0 ;
        ydyn_d[bNodePrime] = dQfd_dVbse;
        // ydyn_d[bNode ] = 0.0 ;
        ydyn_d[dbNode] = -Cbd;
        // ydyn_d[sbNode ] = 0.0 ;
        ydyn_d[tempNode] = dQfd_dT - Cbdt;

        // ...... intrinsic drain node
        // ydyn_dP[dNode] = 0.0 ;
        ydyn_dP[dNodePrime] = dQd_dVds;
        // ydyn_dP[gNode] = 0.0 ;
        ydyn_dP[gNodePrime] = dQd_dVgs;
        // ydyn_dP[sNode] = 0.0 ;
        ydyn_dP[sNodePrime] = -(dQd_dVds + dQd_dVgs + dQd_dVbs);
        ydyn_dP[bNodePrime] = dQd_dVbs;
        // ydyn_dP[bNode] = 0.0 ;
        // ydyn_dP[dbNode] = 0.0 ;
        // ydyn_dP[sbNode] = 0.0 ;
        ydyn_dP[tempNode] = dQd_dT;

        // ...... gate node
        // (no entry)

        // ...... intrinsic gate node
        ydyn_gP[dNode] = -dQfd_dVdse - dQfs_dVdse;
        ydyn_gP[dNodePrime] = dQg_dVds;
        // ydyn_gP[gNode] = 0.0 ;
        ydyn_gP[gNodePrime] = dQg_dVgs - dQfd_dVgse - dQfs_dVgse;
        ydyn_gP[sNode] =
            dQfd_dVdse + dQfs_dVdse + dQfd_dVgse + dQfs_dVgse + dQfd_dVbse + dQfs_dVbse;
        ydyn_gP[sNodePrime] = -(dQg_dVds + dQg_dVgs + dQg_dVbs);
        ydyn_gP[bNodePrime] = dQg_dVbs - dQfd_dVbse - dQfs_dVbse;
        // ydyn_gP[bNode] = 0.0 ;
        // ydyn_gP[dbNode] = 0.0 ;
        // ydyn_gP[sbNode] = 0.0 ;
        ydyn_gP[tempNode] = dQg_dT - dQfd_dT - dQfs_dT;

        // ...... source node
        ydyn_s[dNode] = dQfs_dVdse;
        // ydyn_d[dNodePrime ] = 0.0 ;
        // ydyn_d[gNode ] = 0.0 ;
        ydyn_s[gNodePrime] = dQfs_dVgse;
        ydyn_s[sNode] = Cbs - (dQfs_dVdse + dQfs_dVgse + dQfs_dVbse);
        // ydyn_d[sNodePrime ] = 0.0 ;
        ydyn_s[bNodePrime] = dQfs_dVbse;
        // ydyn_d[bNode ] = 0.0 ;
        // ydyn_d[dbNode ] = 0.0 ;
        ydyn_s[sbNode] = -Cbs;
        ydyn_s[tempNode] = dQfs_dT - Cbst;

        // ...... intrinsic source node
        // ydyn_sP[dNode] = 0.0 ;
        ydyn_sP[dNodePrime] = dQs_dVds;
        // ydyn_sP[gNode] = 0.0 ;
        ydyn_sP[gNodePrime] = dQs_dVgs;
        // ydyn_sP[sNode] = 0.0 ;
        ydyn_sP[sNodePrime] = -(dQs_dVds + dQs_dVgs + dQs_dVbs);
        ydyn_sP[bNodePrime] = dQs_dVbs;
        // ydyn_sP[bNode] = 0.0 ;
        // ydyn_sP[dbNode] = 0.0 ;
        // ydyn_sP[sbNode] = 0.0 ;
        ydyn_sP[tempNode] = dQs_dT;

        // ...... intrinsic bulk node
        // ydyn_bP[dNode] = 0.0 ;
        ydyn_bP[dNodePrime] = dQb_dVds;
        // ydyn_bP[gNode] = 0.0 ;
        ydyn_bP[gNodePrime] = dQb_dVgs;
        // ydyn_bP[sNode] = 0.0 ;
        ydyn_bP[sNodePrime] = -(dQb_dVds + dQb_dVgs + dQb_dVbs);
        ydyn_bP[bNodePrime] = dQb_dVbs;
        // ydyn_bP[bNode] = 0.0 ;
        // ydyn_bP[dbNode] = 0.0 ;
        // ydyn_bP[sbNode] = 0.0 ;
        ydyn_bP[tempNode] = dQb_dT;

        // ...... bulk node
        // (no entry)

        // ...... drain bulk node
        ydyn_db[dNode] = -Cbd;
        // ydyn_db[dNodePrime] = 0.0 ;
        // ydyn_db[gNode] = 0.0 ;
        // ydyn_db[gNodePrime] = 0.0 ;
        // ydyn_db[sNode] = 0.0 ;
        // ydyn_db[sNodePrime] = 0.0 ;
        // ydyn_db[bNodePrime] = 0.0 ;
        // ydyn_db[bNode] = 0.0 ;
        ydyn_db[dbNode] = Cbd;
        // ydyn_db[sbNode] = 0.0 ;
        ydyn_db[tempNode] = Cbdt;

        // ...... source bulk  node
        // ydyn_sb[dNode] = 0.0 ;
        // ydyn_sb[dNodePrime] = 0.0 ;
        // ydyn_sb[gNode] = 0.0 ;
        // ydyn_sb[gNodePrime] = 0.0 ;
        ydyn_sb[sNode] = -Cbs;
        // ydyn_sb[sNodePrime] = 0.0 ;
        // ydyn_sb[bNodePrime] = 0.0 ;
        // ydyn_sb[bNode] = 0.0 ;
        // ydyn_sb[dbNode] = 0.0 ;
        ydyn_sb[sbNode] = Cbs;
        ydyn_sb[tempNode] = Cbst;
        // ...... temp  node
        // ydyn_t[dNode] = 0.0 ;
        // ydyn_t[dNodePrime] = 0.0 ;
        // ydyn_t[gNode] = 0.0 ;
        // ydyn_t[gNodePrime] = 0.0 ;
        // ydyn_t[sNode] = 0.0 ;
        // ydyn_t[sNodePrime] = 0.0 ;
        // ydyn_t[bNodePrime] = 0.0 ;
        // ydyn_t[bNode] = 0.0 ;
        // ydyn_t[dbNode] = 0.0 ;
        // ydyn_t[sbNode] = 0.0 ;
        ydyn_t[tempNode] = Cth;

        // additional entries for flat nqs handling
        if truth(flg_nqs) {
            // ...... intrinsic drain node
            // ydyn_dP[dNode] += 0.0 ;
            ydyn_dP[dNodePrime] += dQd_nqs_dVds;
            // ydyn_dP[gNode] += 0.0 ;
            ydyn_dP[gNodePrime] += dQd_nqs_dVgs;
            // ydyn_dP[sNode] += 0.0 ;
            ydyn_dP[sNodePrime] += -(dQd_nqs_dVds + dQd_nqs_dVgs + dQd_nqs_dVbs);
            ydyn_dP[bNodePrime] += dQd_nqs_dVbs;
            // ydyn_dP[bNode] += 0.0 ;
            // ydyn_dP[dbNode] += 0.0 ;
            // ydyn_dP[sbNode] += 0.0 ;
            ydyn_dP[tempNode] += dQd_nqs_dT;
            ydyn_dP[qiNode] = dQd_nqs_dQi_nqs;

            // ...... intrinsic gate node
            // ydyn_gP[dNode] += 0.0 ;
            // ydyn_gP[dNodePrime] += 0.0 ;
            // ydyn_gP[gNode] += 0.0 ;
            // ydyn_gP[gNodePrime] += 0.0 ;
            // ydyn_gP[sNode] += 0.0 ;
            // ydyn_gP[sNodePrime] += 0.0 ;
            // ydyn_gP[bNodePrime] += 0.0 ;
            // ydyn_gP[bNode] += 0.0 ;
            // ydyn_gP[dbNode] += 0.0 ;
            // ydyn_gP[sbNode] += 0.0 ;
            // ydyn_gP[tempNode] += 0.0 ;
            ydyn_gP[qiNode] = dQg_nqs_dQi_nqs;
            ydyn_gP[qbNode] = dQg_nqs_dQb_nqs;

            // ...... intrinsic source node
            // ydyn_sP[dNode] += 0.0 ;
            ydyn_sP[dNodePrime] += dQs_nqs_dVds;
            // ydyn_sP[gNode] += 0.0 ;
            ydyn_sP[gNodePrime] += dQs_nqs_dVgs;
            // ydyn_sP[sNode] += 0.0 ;
            ydyn_sP[sNodePrime] += -(dQs_nqs_dVds + dQs_nqs_dVgs + dQs_nqs_dVbs);
            ydyn_sP[bNodePrime] += dQs_nqs_dVbs;
            // ydyn_sP[bNode] += 0.0 ;
            // ydyn_sP[dbNode] += 0.0 ;
            // ydyn_sP[sbNode] += 0.0 ;
            ydyn_sP[tempNode] += dQs_nqs_dT;
            ydyn_sP[qiNode] = dQs_nqs_dQi_nqs;

            // ...... intrinsic bulk node
            // ydyn_bP[dNode] += 0.0 ;
            // ydyn_bP[dNodePrime] += 0.0 ;
            // ydyn_bP[gNode] += 0.0 ;
            // ydyn_bP[gNodePrime] += 0.0 ;
            // ydyn_bP[sNode] += 0.0 ;
            // ydyn_bP[sNodePrime] += 0.0 ;
            // ydyn_bP[bNodePrime] += 0.0 ;
            // ydyn_bP[bNode] += 0.0 ;
            // ydyn_bP[dbNode] += 0.0 ;
            // ydyn_bP[sbNode] += 0.0 ;
            // ydyn_bP[tempNode] += 0.0 ;
            ydyn_bP[qbNode] = 1.0;

            // ...... qi node
            // ydyn_qi[dNodePrime]   = 0.0 ;
            // ydyn_qi[gNodePrime]   = 0.0 ;
            // ydyn_qi[sNodePrime]   = 0.0 ;
            // ydyn_qi[bNodePrime]   = 0.0 ;
            // ydyn_qi[tempNode] = 0.0 ;
            ydyn_qi[qiNode] = 1.0;
            // ydyn_qi[qbNode]   = 0.0 ;

            // ...... qb node
            // ydyn_qb[dNodePrime]   = 0.0 ;
            // ydyn_qb[gNodePrime]   = 0.0 ;
            // ydyn_qb[sNodePrime]   = 0.0 ;
            // ydyn_qb[bNodePrime]   = 0.0 ;
            // ydyn_qb[tempNode] = 0.0 ;
            // ydyn_qb[qiNode]   = 0.0 ;
            ydyn_qb[qbNode] = 1.0;
        }
        if !(truth(ByPass)) {
            // integrate etc. only necessary if not in Bypass mode!

            // store small signal parameters
            if true {
                // (always kept for .ac)
                // printf("HSMHV_load: (small signal) ByPass=%d\n",ByPass);
                // printf("HSMHV_load: ydc_dP=%e %e %e %e %e %e %e %e\n",
                // ydc_dP[0],ydc_dP[1],ydc_dP[2],ydc_dP[3],ydc_dP[4],ydc_dP[5],ydc_dP[6],ydc_dP[7]);
                // printf("HSMHV_load: ych_dP=%e %e %e %e %e %e %e %e\n",
                // ydyn_dP[0],ydyn_dP[1],ydyn_dP[2],ydyn_dP[3],ydyn_dP[4],ydyn_dP[5],ydyn_dP[6],ydyn_dP[7]);
                //
                // dc matrix into structure 0724
                i = 0;
                while i < XDIM {
                    here.ydc_d[i] = ydc_d[i];
                    here.ydc_dP[i] = ydc_dP[i];
                    here.ydc_g[i] = ydc_g[i];
                    here.ydc_gP[i] = ydc_gP[i];
                    here.ydc_s[i] = ydc_s[i];
                    here.ydc_sP[i] = ydc_sP[i];
                    here.ydc_bP[i] = ydc_bP[i];
                    here.ydc_b[i] = ydc_b[i];
                    here.ydc_db[i] = ydc_db[i];
                    here.ydc_sb[i] = ydc_sb[i];
                    here.ydc_t[i] = ydc_t[i];
                    i += 1;
                }
                // capacitance matrix into structure 0724
                i = 0;
                while i < XDIM {
                    here.ydyn_d[i] = ydyn_d[i];
                    here.ydyn_dP[i] = ydyn_dP[i];
                    here.ydyn_g[i] = ydyn_g[i];
                    here.ydyn_gP[i] = ydyn_gP[i];
                    here.ydyn_s[i] = ydyn_s[i];
                    here.ydyn_sP[i] = ydyn_sP[i];
                    here.ydyn_bP[i] = ydyn_bP[i];
                    here.ydyn_b[i] = ydyn_b[i];
                    here.ydyn_db[i] = ydyn_db[i];
                    here.ydyn_sb[i] = ydyn_sb[i];
                    here.ydyn_t[i] = ydyn_t[i];
                    i += 1;
                }
                if truth(flg_nqs) {
                    i = 0;
                    while i < XDIM {
                        here.ydc_qi[i] = ydc_qi[i];
                        here.ydc_qb[i] = ydc_qb[i];
                        here.ydyn_qi[i] = ydyn_qi[i];
                        here.ydyn_qb[i] = ydyn_qb[i];
                        i += 1;
                    }
                }
                // (small-signal state saved below)
                // that's all for small signal analyses
            }

            // Continue handling of dynamic part:
            // ... calculate time derivatives of node charges

            if false {
                // at the very first iteration of the first timepoint:
                // copy charges into previous state -> the integrator may use them ...
                ck.st.s[1][here.s_qb] = ck.st.s[0][here.s_qb];
                ck.st.s[1][here.s_qg] = ck.st.s[0][here.s_qg];
                ck.st.s[1][here.s_qd] = ck.st.s[0][here.s_qd];
                ck.st.s[1][here.s_qth] = ck.st.s[0][here.s_qth];
                ck.st.s[1][here.s_qbs] = ck.st.s[0][here.s_qbs];
                ck.st.s[1][here.s_qbd] = ck.st.s[0][here.s_qbd];

                ck.st.s[1][here.s_qfd] = ck.st.s[0][here.s_qfd];
                ck.st.s[1][here.s_qfs] = ck.st.s[0][here.s_qfs];

                if truth(flg_nqs) {
                    ck.st.s[1][here.s_qi_nqs] = ck.st.s[0][here.s_qi_nqs];
                    ck.st.s[1][here.s_qb_nqs] = ck.st.s[0][here.s_qb_nqs];
                }
            }
            ck.integrate(here.s_qb);
            ck.integrate(here.s_qg);
            ck.integrate(here.s_qd);
            ck.integrate(here.s_qbs);
            ck.integrate(here.s_qbd);

            ck.integrate(here.s_qth);

            ck.integrate(here.s_qfd);
            ck.integrate(here.s_qfs);

            if truth(flg_nqs) {
                ck.integrate(here.s_qi_nqs);
                ck.integrate(here.s_qb_nqs);
            }

            if false {
                // at the very first iteration of the first timepoint:
                // copy currents into previous state -> the integrator may use them ...
                ck.st.s[1][here.s_cqb] = ck.st.s[0][here.s_cqb];
                ck.st.s[1][here.s_cqg] = ck.st.s[0][here.s_cqg];
                ck.st.s[1][here.s_cqd] = ck.st.s[0][here.s_cqd];

                ck.st.s[1][here.s_cqth] = ck.st.s[0][here.s_cqth];

                ck.st.s[1][here.s_cqbs] = ck.st.s[0][here.s_cqbs];
                ck.st.s[1][here.s_cqbd] = ck.st.s[0][here.s_cqbd];
                ck.st.s[1][here.s_cqfd] = ck.st.s[0][here.s_cqfd];
                ck.st.s[1][here.s_cqfs] = ck.st.s[0][here.s_cqfs];
                if truth(flg_nqs) {
                    ck.st.s[1][here.s_dotqi_nqs] = ck.st.s[0][here.s_dotqi_nqs];
                    ck.st.s[1][here.s_dotqb_nqs] = ck.st.s[0][here.s_dotqb_nqs];
                }
            }
        }

        // ... finally gather displacement currents from data structures

        cq_dP = ck.st.s[0][here.s_cqd];
        cq_gP = ck.st.s[0][here.s_cqg];
        cq_bP = ck.st.s[0][here.s_cqb];
        cq_sP = -ck.st.s[0][here.s_cqg] - ck.st.s[0][here.s_cqb] - ck.st.s[0][here.s_cqd];
        cq_db = ck.st.s[0][here.s_cqbd];
        cq_sb = ck.st.s[0][here.s_cqbs];
        cq_g = 0.0;
        cq_b = 0.0;

        // displacement currents at outer drain/source node (fringing part only!)
        cq_d = ck.st.s[0][here.s_cqfd];
        cq_s = ck.st.s[0][here.s_cqfs];

        cq_t = ck.st.s[0][here.s_cqth];

        // displacement currents due to nqs
        if truth(flg_nqs) {
            cq_qi = ck.st.s[0][here.s_dotqi_nqs];
            cq_qb = ck.st.s[0][here.s_dotqb_nqs];
        } else {
            cq_qb = 0.0;
            cq_qi = cq_qb;
        }

        // ... and, if necessary: Extrapolate displacement currents onto x-values

        if truth(delvdbd) || truth(deldeltemp) {
            cq_db += ag0 * (Cbd * delvdbd + Cbdt * deldeltemp);
        }
        if truth(delvsbs) || truth(deldeltemp) {
            cq_sb += ag0 * (Cbs * delvsbs + Cbst * deldeltemp);
        }
        if truth(delvgs) || truth(delvds) || truth(delvbs) || truth(deldeltemp) {
            cq_gP += ag0
                * (dQg_dVgs * delvgs + dQg_dVds * delvds + dQg_dVbs * delvbs + dQg_dT * deldeltemp);
            cq_dP += ag0
                * (dQd_dVgs * delvgs + dQd_dVds * delvds + dQd_dVbs * delvbs + dQd_dT * deldeltemp);
            cq_sP += ag0
                * (dQs_dVgs * delvgs + dQs_dVds * delvds + dQs_dVbs * delvbs + dQs_dT * deldeltemp);
            cq_bP = -(cq_gP + cq_dP + cq_sP);
        }
        if truth(deldeltemp) {
            cq_t += ag0 * Cth * deldeltemp;
            cq_d += ag0 * dQfd_dT * deldeltemp;
            cq_s += ag0 * dQfs_dT * deldeltemp;
        }
        if truth(delvgse) || truth(delvdse) || truth(delvbse) {
            cq_d += ag0 * (dQfd_dVgse * delvgse + dQfd_dVdse * delvdse + dQfd_dVbse * delvbse);
            cq_s += ag0 * (dQfs_dVgse * delvgse + dQfs_dVdse * delvdse + dQfs_dVbse * delvbse);
        }

        if truth(flg_nqs) {
            if truth(delvgs) || truth(delvds) || truth(delvbs) || truth(deldeltemp) {
                cq_dP += ag0
                    * (dQd_nqs_dVgs * delvgs
                        + dQd_nqs_dVds * delvds
                        + dQd_nqs_dVbs * delvbs
                        + dQd_nqs_dT * deldeltemp);
                cq_sP += ag0
                    * (dQs_nqs_dVgs * delvgs
                        + dQs_nqs_dVds * delvds
                        + dQs_nqs_dVbs * delvbs
                        + dQs_nqs_dT * deldeltemp);
                cq_bP = -(cq_gP + cq_dP + cq_sP);
                // should be superfluous ?
            }
            if truth(delQi_nqs) {
                cq_dP += ag0 * dQd_nqs_dQi_nqs * delQi_nqs;
                cq_gP += ag0 * dQg_nqs_dQi_nqs * delQi_nqs;
                cq_sP += ag0 * dQs_nqs_dQi_nqs * delQi_nqs;
                cq_qi += ag0 * 1.0 * delQi_nqs;
            }
            if truth(delQb_nqs) {
                cq_gP += ag0 * dQg_nqs_dQb_nqs * delQb_nqs;
                cq_bP += ag0 * 1.0 * delQb_nqs;
                cq_qb += ag0 * 1.0 * delQb_nqs;
            }
        }
    }
    // End of handling dynamic part

    // Assemble total node currents (type-handling shifted to stamping)

    cur_d = i_d + cq_d - cq_db;
    cur_dP = i_dP + cq_dP;
    cur_g = i_g + cq_g;
    cur_gP = i_gP + cq_gP - cq_d - cq_s;
    cur_s = i_s + cq_s - cq_sb;
    cur_sP = i_sP + cq_sP;
    cur_bP = i_bP + cq_bP;
    cur_b = i_b + cq_b;
    cur_db = i_db + cq_db;
    cur_sb = i_sb + cq_sb;
    cur_t = i_t + cq_t;
    cur_qi = i_qi + cq_qi;
    cur_qb = i_qb + cq_qb;

    // Now we can start stamping ...
    // ... right hand side: subtract total node currents

    ck.rhs[here.dNode] -= model.r#type * cur_d;
    ck.rhs[here.dNodePrime] -= model.r#type * cur_dP;
    ck.rhs[here.gNode] -= model.r#type * cur_g;
    ck.rhs[here.gNodePrime] -= model.r#type * cur_gP;
    ck.rhs[here.sNode] -= model.r#type * cur_s;
    ck.rhs[here.sNodePrime] -= model.r#type * cur_sP;
    ck.rhs[here.bNodePrime] -= model.r#type * cur_bP;
    ck.rhs[here.bNode] -= model.r#type * cur_b;
    ck.rhs[here.dbNode] -= model.r#type * cur_db;
    ck.rhs[here.sbNode] -= model.r#type * cur_sb;
    if flg_tempNode > 0.0 {
        ck.rhs[here.tempNode] -= cur_t;
        // temp node independent of model type!
    }
    if truth(flg_nqs) {
        ck.rhs[here.qiNode] -= cur_qi;
        ck.rhs[here.qbNode] -= cur_qb;
    }
    let mat = &mut *ck.mat;

    // ... finally stamp matrix

    // drain
    mat[h.DdPtr] += ydc_d[dNode] + ag0 * ydyn_d[dNode];
    mat[h.DdpPtr] += ydc_d[dNodePrime] + ag0 * ydyn_d[dNodePrime];
    mat[h.DgpPtr] += ydc_d[gNodePrime] + ag0 * ydyn_d[gNodePrime];
    mat[h.DsPtr] += ydc_d[sNode] + ag0 * ydyn_d[sNode];
    mat[h.DbpPtr] += ydc_d[bNodePrime] + ag0 * ydyn_d[bNodePrime];
    mat[h.DdbPtr] += ydc_d[dbNode] + ag0 * ydyn_d[dbNode];
    if flg_subNode > 0.0 {
        mat[h.DsubPtr] += ydc_d[subNode];
    }
    if flg_tempNode > 0.0 {
        // temp entries in matrix dependent on model type
        mat[h.DtempPtr] += model.r#type * (ydc_d[tempNode] + ag0 * ydyn_d[tempNode]);
    }

    // drain prime
    mat[h.DPdPtr] += ydc_dP[dNode] + ag0 * ydyn_dP[dNode];
    mat[h.DPdpPtr] += ydc_dP[dNodePrime] + ag0 * ydyn_dP[dNodePrime];
    mat[h.DPgpPtr] += ydc_dP[gNodePrime] + ag0 * ydyn_dP[gNodePrime];
    mat[h.DPsPtr] += ydc_dP[sNode] + ag0 * ydyn_dP[sNode];
    mat[h.DPspPtr] += ydc_dP[sNodePrime] + ag0 * ydyn_dP[sNodePrime];
    mat[h.DPbpPtr] += ydc_dP[bNodePrime] + ag0 * ydyn_dP[bNodePrime];
    if flg_subNode > 0.0 {
        mat[h.DPsubPtr] += ydc_dP[subNode];
    }
    if flg_tempNode > 0.0 {
        // temp entries in matrix dependent on model type
        mat[h.DPtempPtr] += model.r#type * (ydc_dP[tempNode] + ag0 * ydyn_dP[tempNode]);
    }
    if truth(flg_nqs) {
        mat[h.DPqiPtr] += model.r#type * (ydc_dP[qiNode] + ag0 * ydyn_dP[qiNode]);
    }

    // gate
    mat[h.GgPtr] += ydc_g[gNode] + ag0 * ydyn_g[gNode];
    mat[h.GgpPtr] += ydc_g[gNodePrime] + ag0 * ydyn_g[gNodePrime];

    // gate prime
    mat[h.GPdPtr] += ydc_gP[dNode] + ag0 * ydyn_gP[dNode];
    mat[h.GPdpPtr] += ydc_gP[dNodePrime] + ag0 * ydyn_gP[dNodePrime];
    mat[h.GPgPtr] += ydc_gP[gNode] + ag0 * ydyn_gP[gNode];
    mat[h.GPgpPtr] += ydc_gP[gNodePrime] + ag0 * ydyn_gP[gNodePrime];
    mat[h.GPsPtr] += ydc_gP[sNode] + ag0 * ydyn_gP[sNode];
    mat[h.GPspPtr] += ydc_gP[sNodePrime] + ag0 * ydyn_gP[sNodePrime];
    mat[h.GPbpPtr] += ydc_gP[bNodePrime] + ag0 * ydyn_gP[bNodePrime];
    if flg_tempNode > 0.0 {
        // temp entries in matrix dependent on model type
        mat[h.GPtempPtr] += model.r#type * (ydc_gP[tempNode] + ag0 * ydyn_gP[tempNode]);
    }
    if truth(flg_nqs) {
        mat[h.GPqiPtr] += model.r#type * (ydc_gP[qiNode] + ag0 * ydyn_gP[qiNode]);
        mat[h.GPqbPtr] += model.r#type * (ydc_gP[qbNode] + ag0 * ydyn_gP[qbNode]);
    }

    // source
    mat[h.SdPtr] += ydc_s[dNode] + ag0 * ydyn_s[dNode];
    mat[h.SgpPtr] += ydc_s[gNodePrime] + ag0 * ydyn_s[gNodePrime];
    mat[h.SsPtr] += ydc_s[sNode] + ag0 * ydyn_s[sNode];
    mat[h.SspPtr] += ydc_s[sNodePrime] + ag0 * ydyn_s[sNodePrime];
    mat[h.SbpPtr] += ydc_s[bNodePrime] + ag0 * ydyn_s[bNodePrime];
    mat[h.SsbPtr] += ydc_s[sbNode] + ag0 * ydyn_s[sbNode];
    if flg_subNode > 0.0 {
        mat[h.SsubPtr] += ydc_s[subNode];
    }
    if flg_tempNode > 0.0 {
        // temp entries in matrix dependent on model type
        mat[h.StempPtr] += model.r#type * (ydc_s[tempNode] + ag0 * ydyn_s[tempNode]);
    }

    // source prime
    mat[h.SPdPtr] += ydc_sP[dNode] + ag0 * ydyn_sP[dNode];
    mat[h.SPdpPtr] += ydc_sP[dNodePrime] + ag0 * ydyn_sP[dNodePrime];
    mat[h.SPgpPtr] += ydc_sP[gNodePrime] + ag0 * ydyn_sP[gNodePrime];
    mat[h.SPsPtr] += ydc_sP[sNode] + ag0 * ydyn_sP[sNode];
    mat[h.SPspPtr] += ydc_sP[sNodePrime] + ag0 * ydyn_sP[sNodePrime];
    mat[h.SPbpPtr] += ydc_sP[bNodePrime] + ag0 * ydyn_sP[bNodePrime];
    if flg_subNode > 0.0 {
        mat[h.SPsubPtr] += ydc_sP[subNode];
    }
    if flg_tempNode > 0.0 {
        // temp entries in matrix dependent on model type
        mat[h.SPtempPtr] += model.r#type * (ydc_sP[tempNode] + ag0 * ydyn_sP[tempNode]);
    }
    if truth(flg_nqs) {
        mat[h.SPqiPtr] += model.r#type * (ydc_sP[qiNode] + ag0 * ydyn_sP[qiNode]);
    }

    // bulk prime
    mat[h.BPdPtr] += ydc_bP[dNode];
    // ydc_bP[dNode] + ag0*ydyn_bP[dNodePrime]
    mat[h.BPdpPtr] += ydc_bP[dNodePrime] + ag0 * ydyn_bP[dNodePrime];
    mat[h.BPgpPtr] += ydc_bP[gNodePrime] + ag0 * ydyn_bP[gNodePrime];
    mat[h.BPspPtr] += ydc_bP[sNodePrime] + ag0 * ydyn_bP[sNodePrime];
    mat[h.BPbpPtr] += ydc_bP[bNodePrime] + ag0 * ydyn_bP[bNodePrime];
    mat[h.BPbPtr] += ydc_bP[bNode] + ag0 * ydyn_bP[bNode];
    mat[h.BPdbPtr] += ydc_bP[dbNode] + ag0 * ydyn_bP[dbNode];
    mat[h.BPsbPtr] += ydc_bP[sbNode] + ag0 * ydyn_bP[sbNode];
    if flg_tempNode > 0.0 {
        // temp entries in matrix dependent on model type
        mat[h.BPtempPtr] += model.r#type * (ydc_bP[tempNode] + ag0 * ydyn_bP[tempNode]);
    }
    if truth(flg_nqs) {
        mat[h.BPqbPtr] += model.r#type * (ydc_bP[qbNode] + ag0 * ydyn_bP[qbNode]);
    }

    // bulk
    mat[h.BbpPtr] += ydc_b[bNodePrime] + ag0 * ydyn_b[bNodePrime];
    mat[h.BbPtr] += ydc_b[bNode] + ag0 * ydyn_b[bNode];

    // drain bulk
    mat[h.DBdPtr] += ydc_db[dNode] + ag0 * ydyn_db[dNode];
    mat[h.DBbpPtr] += ydc_db[bNodePrime] + ag0 * ydyn_db[bNodePrime];
    mat[h.DBdbPtr] += ydc_db[dbNode] + ag0 * ydyn_db[dbNode];
    if flg_tempNode > 0.0 {
        // temp entries in matrix dependent on model type
        mat[h.DBtempPtr] += model.r#type * (ydc_db[tempNode] + ag0 * ydyn_db[tempNode]);
    }

    // source bulk
    mat[h.SBsPtr] += ydc_sb[sNode] + ag0 * ydyn_sb[sNode];
    mat[h.SBbpPtr] += ydc_sb[bNodePrime] + ag0 * ydyn_sb[bNodePrime];
    mat[h.SBsbPtr] += ydc_sb[sbNode] + ag0 * ydyn_sb[sbNode];
    if flg_tempNode > 0.0 {
        // temp entries in matrix dependent on model type
        mat[h.SBtempPtr] += model.r#type * (ydc_sb[tempNode] + ag0 * ydyn_sb[tempNode]);
    }

    // temp
    if flg_tempNode > 0.0 {
        // temp entries in matrix dependent on model type
        mat[h.TempdPtr] += model.r#type * (ydc_t[dNode] + ag0 * ydyn_t[dNode]);
        mat[h.TempdpPtr] += model.r#type * (ydc_t[dNodePrime] + ag0 * ydyn_t[dNodePrime]);
        mat[h.TempgpPtr] += model.r#type * (ydc_t[gNodePrime] + ag0 * ydyn_t[gNodePrime]);
        mat[h.TempsPtr] += model.r#type * (ydc_t[sNode] + ag0 * ydyn_t[sNode]);
        mat[h.TempspPtr] += model.r#type * (ydc_t[sNodePrime] + ag0 * ydyn_t[sNodePrime]);
        mat[h.TempbpPtr] += model.r#type * (ydc_t[bNodePrime] + ag0 * ydyn_t[bNodePrime]);
        // no type factor at main diagonal temp entry!
        mat[h.TemptempPtr] += ydc_t[tempNode] + ag0 * ydyn_t[tempNode];
    }
    // additional entries for flat nqs handling
    if truth(flg_nqs) {
        // qi
        mat[h.QIdpPtr] += model.r#type * (ydc_qi[dNodePrime] + ag0 * ydyn_qi[dNodePrime]);
        mat[h.QIgpPtr] += model.r#type * (ydc_qi[gNodePrime] + ag0 * ydyn_qi[gNodePrime]);
        mat[h.QIspPtr] += model.r#type * (ydc_qi[sNodePrime] + ag0 * ydyn_qi[sNodePrime]);
        mat[h.QIbpPtr] += model.r#type * (ydc_qi[bNodePrime] + ag0 * ydyn_qi[bNodePrime]);
        mat[h.QIqiPtr] += (ydc_qi[qiNode] + ag0 * ydyn_qi[qiNode]);
        if flg_tempNode > 0.0 {
            // self heating
            mat[h.QItempPtr] += (ydc_qi[tempNode] + ag0 * ydyn_qi[tempNode]);
        }

        // qb
        mat[h.QBdpPtr] += model.r#type * (ydc_qb[dNodePrime] + ag0 * ydyn_qb[dNodePrime]);
        mat[h.QBgpPtr] += model.r#type * (ydc_qb[gNodePrime] + ag0 * ydyn_qb[gNodePrime]);
        mat[h.QBspPtr] += model.r#type * (ydc_qb[sNodePrime] + ag0 * ydyn_qb[sNodePrime]);
        mat[h.QBbpPtr] += model.r#type * (ydc_qb[bNodePrime] + ag0 * ydyn_qb[bNodePrime]);
        mat[h.QBqbPtr] += (ydc_qb[qbNode] + ag0 * ydyn_qb[qbNode]);
        if flg_tempNode > 0.0 {
            // self heating
            mat[h.QBtempPtr] += (ydc_qb[tempNode] + ag0 * ydyn_qb[tempNode]);
        }
    }

    // LABEL line1000:

    if ck.noncon as f64 != noncon_old {}
    Ok(())
}

fn pnj(vnew: f64, vold: f64, vt: f64, vcrit: f64) -> (f64, f64) {
    let (v, lim) = crate::devices::junction::pnjlim(vnew, vold, vt, vcrit);
    (v, if lim { 1.0 } else { 0.0 })
}
