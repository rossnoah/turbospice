//! HiSIM_HV 1.2.1 model evaluation (`hsmhveval.c` with `hsmhvtemp_eval.h`
//! and `hsmhveval_qover.h` inlined).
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

use super::defs::*;
use super::util::*;
use crate::ctx::LoadCtx;
use crate::devices::bsim_common::*;

/// `HSMHVevaluate`: currents, charges and their derivatives of one
/// instance at the given (inner and external) branch voltages.
pub fn evaluate(
    mut Vdse: f64,
    mut Vgse: f64,
    mut Vbse: f64,
    mut Vds: f64,
    mut Vgs: f64,
    mut Vbs: f64,
    mut vbs_jct: f64,
    mut vbd_jct: f64,
    mut Vsubs: f64,
    mut deltemp: f64,
    here: &mut Inst,
    model: &Model,
    pParam: &mut Binning,
    modelMKS: &ModelMks,
    hereMKS: &HereMks,
    ck: &mut LoadCtx,
) -> Result<(), String> {
    let mut vth_dlt: f64 = 0.0;
    let mut cclmmdf: f64 = 0.0;
    let mut qme_dlt: f64 = 0.0;
    let mut rdsl2_dlt: f64 = 0.0;
    let mut rdsu2_dlt: f64 = 0.0;
    let mut rdsz_dlt: f64 = 0.0;
    let mut qme2_dlt: f64 = 0.0;
    let mut eef_dlt: f64 = 0.0;
    let mut sti2_dlt: f64 = 0.0;
    let mut pol_dlt: f64 = 0.0;
    let mut psia_dlt: f64 = 0.0;
    let mut psia2_dlt: f64 = 0.0;
    let mut psisti_dlt: f64 = 0.0;
    let mut lp_s0_max: f64 = 0.0;
    let mut lp_sl_max: f64 = 0.0;
    let mut dP_max: f64 = 0.0;
    let mut ps_conv: f64 = 0.0;
    let mut gs_conv: f64 = 0.0;
    let mut znbd3: f64 = 0.0;
    let mut znbd5: f64 = 0.0;
    let mut cn_nc3: f64 = 0.0;
    let mut cn_nc51: f64 = 0.0;
    let mut cn_nc52: f64 = 0.0;
    let mut cn_nc53: f64 = 0.0;
    let mut cn_nc54: f64 = 0.0;
    let mut cn_nc55: f64 = 0.0;
    let mut cn_im53: f64 = 0.0;
    let mut cn_im54: f64 = 0.0;
    let mut cn_im55: f64 = 0.0;
    let mut c_ps0ini_2: f64 = 0.0;
    let mut c_pslini_1: f64 = 0.0;
    let mut c_pslini_2: f64 = 0.0;
    let mut VgVt_small: f64 = 0.0;
    let mut epsm10: f64 = 0.0;
    let mut small: f64 = 0.0;
    let mut small2: f64 = 0.0;
    let mut c_exp_2: f64 = 0.0;
    let mut large_arg: f64 = 0.0;
    let mut Vbs_max: f64 = 0.0;
    let mut Vbs_max_dT: f64 = 0.0;
    let mut Vbs_bnd: f64 = 0.0;
    let mut Vbs_bnd_dT: f64 = 0.0;
    let mut Gdsmin: f64 = 0.0;
    let mut Gjmin: f64 = 0.0;
    let mut flg_err: f64 = 0.0;
    let mut flg_rsrd: f64 = 0.0;
    let mut flg_pprv: f64 = 0.0;
    let mut flg_noqi: f64 = 0.0;
    let mut flg_info: f64 = 0.0;
    let mut flg_conv: f64 = 0.0;
    let mut flg_qme: f64 = 0.0;
    let mut flg_nqs: f64 = 0.0;
    let mut Vbscl: f64 = 0.0;
    let mut Vbscl_dVbs: f64 = 0.0;
    let mut Vbscl_dT: f64 = 0.0;
    let mut Vbscl_dVbs_dVbs: f64 = 0.0;
    let mut Vgp: f64 = 0.0;
    let mut Vgp_dVbs: f64 = 0.0;
    let mut Vgp_dVds: f64 = 0.0;
    let mut Vgp_dVgs: f64 = 0.0;
    let mut Vgp_dT: f64 = 0.0;
    let mut Vgs_fb: f64 = 0.0;
    let mut Ps0: f64 = 0.0;
    let mut Ps0_dVbs: f64 = 0.0;
    let mut Ps0_dVds: f64 = 0.0;
    let mut Ps0_dVgs: f64 = 0.0;
    let mut Ps0_dT: f64 = 0.0;
    let mut Ps0_ini: f64 = 0.0;
    let mut Ps0_iniA: f64 = 0.0;
    let mut Ps0_iniA_dVxb: f64 = 0.0;
    let mut Ps0_iniA_dVgb: f64 = 0.0;
    let mut Ps0_iniA_dT: f64 = 0.0;
    let mut Ps0_iniB: f64 = 0.0;
    let mut Ps0_iniB_dVxb: f64 = 0.0;
    let mut Ps0_iniB_dVgb: f64 = 0.0;
    let mut Ps0_iniB_dT: f64 = 0.0;
    let mut Psl: f64 = 0.0;
    let mut Psl_dVbs: f64 = 0.0;
    let mut Psl_dVds: f64 = 0.0;
    let mut Psl_dVgs: f64 = 0.0;
    let mut Psl_dT: f64 = 0.0;
    let mut Psl_lim: f64 = 0.0;
    let mut dPlim: f64 = 0.0;
    let mut Pds: f64 = 0.0;
    let mut Pds_dVbs: f64 = 0.0;
    let mut Pds_dVds: f64 = 0.0;
    let mut Pds_dVgs: f64 = 0.0;
    let mut Pds_dT: f64 = 0.0;
    let mut Pds_ini: f64 = 0.0;
    let mut Pds_max: f64 = 0.0;
    let mut lp_s0: f64 = 0.0;
    let mut lp_sl: f64 = 0.0;
    let mut Xi0: f64 = 0.0;
    let mut Xi0_dVbs: f64 = 0.0;
    let mut Xi0_dVds: f64 = 0.0;
    let mut Xi0_dVgs: f64 = 0.0;
    let mut Xi0_dT: f64 = 0.0;
    let mut Xi0p12: f64 = 0.0;
    let mut Xi0p12_dVbs: f64 = 0.0;
    let mut Xi0p12_dVds: f64 = 0.0;
    let mut Xi0p12_dVgs: f64 = 0.0;
    let mut Xi0p12_dT: f64 = 0.0;
    let mut Xi0p32: f64 = 0.0;
    let mut Xi0p32_dVbs: f64 = 0.0;
    let mut Xi0p32_dVds: f64 = 0.0;
    let mut Xi0p32_dVgs: f64 = 0.0;
    let mut Xi0p32_dT: f64 = 0.0;
    let mut Xil: f64 = 0.0;
    let mut Xil_dVbs: f64 = 0.0;
    let mut Xil_dVds: f64 = 0.0;
    let mut Xil_dVgs: f64 = 0.0;
    let mut Xil_dT: f64 = 0.0;
    let mut Xilp12: f64 = 0.0;
    let mut Xilp12_dVbs: f64 = 0.0;
    let mut Xilp12_dVds: f64 = 0.0;
    let mut Xilp12_dVgs: f64 = 0.0;
    let mut Xilp12_dT: f64 = 0.0;
    let mut Xilp32: f64 = 0.0;
    let mut Xilp32_dVbs: f64 = 0.0;
    let mut Xilp32_dVds: f64 = 0.0;
    let mut Xilp32_dVgs: f64 = 0.0;
    let mut Xilp32_dT: f64 = 0.0;
    let mut Vbsz: f64 = 0.0;
    let mut Vbsz_dVbs: f64 = 0.0;
    let mut Vbsz_dVds: f64 = 0.0;
    let mut Vbsz_dT: f64 = 0.0;
    let mut Vdsz: f64 = 0.0;
    let mut Vdsz_dVbs: f64 = 0.0;
    let mut Vdsz_dVds: f64 = 0.0;
    let mut Vgsz: f64 = 0.0;
    let mut Vgsz_dVbs: f64 = 0.0;
    let mut Vgsz_dVds: f64 = 0.0;
    let mut Vgsz_dVgs: f64 = 0.0;
    let mut Vzadd: f64 = 0.0;
    let mut Vzadd_dVbs: f64 = 0.0;
    let mut Vzadd_dVds: f64 = 0.0;
    let mut Ps0z: f64 = 0.0;
    let mut Ps0z_dVbs: f64 = 0.0;
    let mut Ps0z_dVds: f64 = 0.0;
    let mut Ps0z_dVgs: f64 = 0.0;
    let mut Ps0z_dT: f64 = 0.0;
    let mut Pzadd: f64 = 0.0;
    let mut Pzadd_dVbs: f64 = 0.0;
    let mut Pzadd_dVds: f64 = 0.0;
    let mut Pzadd_dVgs: f64 = 0.0;
    let mut Pzadd_dT: f64 = 0.0;
    let mut dVbsIBPC: f64 = 0.0;
    let mut dVbsIBPC_dVbs: f64 = 0.0;
    let mut dVbsIBPC_dVds: f64 = 0.0;
    let mut dVbsIBPC_dVgs: f64 = 0.0;
    let mut dVbsIBPC_dT: f64 = 0.0;
    let mut dG3: f64 = 0.0;
    let mut dG3_dVbs: f64 = 0.0;
    let mut dG3_dVds: f64 = 0.0;
    let mut dG3_dVgs: f64 = 0.0;
    let mut dG3_dT: f64 = 0.0;
    let mut dG4: f64 = 0.0;
    let mut dG4_dVbs: f64 = 0.0;
    let mut dG4_dVds: f64 = 0.0;
    let mut dG4_dVgs: f64 = 0.0;
    let mut dG4_dT: f64 = 0.0;
    let mut dIdd: f64 = 0.0;
    let mut dIdd_dVbs: f64 = 0.0;
    let mut dIdd_dVds: f64 = 0.0;
    let mut dIdd_dVgs: f64 = 0.0;
    let mut dIdd_dT: f64 = 0.0;
    let mut betaWL: f64 = 0.0;
    let mut betaWL_dVbs: f64 = 0.0;
    let mut betaWL_dVds: f64 = 0.0;
    let mut betaWL_dVgs: f64 = 0.0;
    let mut betaWL_dT: f64 = 0.0;
    let mut Chi: f64 = 0.0;
    let mut Chi_dVbs: f64 = 0.0;
    let mut Chi_dVds: f64 = 0.0;
    let mut Chi_dVgs: f64 = 0.0;
    let mut Chi_dT: f64 = 0.0;
    let mut Rho: f64 = 0.0;
    let mut Rho_dT: f64 = 0.0;
    let mut Vth: f64 = 0.0;
    let mut Vth0: f64 = 0.0;
    let mut Vth0_dVb: f64 = 0.0;
    let mut Vth0_dVd: f64 = 0.0;
    let mut Vth0_dVg: f64 = 0.0;
    let mut dVth: f64 = 0.0;
    let mut dVth_dVb: f64 = 0.0;
    let mut dVth_dVd: f64 = 0.0;
    let mut dVth_dVg: f64 = 0.0;
    let mut dVth_dT: f64 = 0.0;
    let mut dVth0: f64 = 0.0;
    let mut dVth0_dVb: f64 = 0.0;
    let mut dVth0_dVd: f64 = 0.0;
    let mut dVth0_dVg: f64 = 0.0;
    let mut dVth0_dT: f64 = 0.0;
    let mut dVthSC: f64 = 0.0;
    let mut dVthSC_dVb: f64 = 0.0;
    let mut dVthSC_dVd: f64 = 0.0;
    let mut dVthSC_dVg: f64 = 0.0;
    let mut dVthSC_dT: f64 = 0.0;
    let mut delta0: f64 = 0.0;
    let mut Psi_a: f64 = 0.0;
    let mut Psi_a_dVg: f64 = 0.0;
    let mut Psi_a_dVb: f64 = 0.0;
    let mut Psi_a_dVd: f64 = 0.0;
    let mut Psi_a_dT: f64 = 0.0;
    let mut Pb20a: f64 = 0.0;
    let mut Pb20a_dVg: f64 = 0.0;
    let mut Pb20a_dVb: f64 = 0.0;
    let mut Pb20a_dVd: f64 = 0.0;
    let mut Pb20a_dT: f64 = 0.0;
    let mut Pb20b: f64 = 0.0;
    let mut Pb20b_dVg: f64 = 0.0;
    let mut Pb20b_dVb: f64 = 0.0;
    let mut Pb20b_dVd: f64 = 0.0;
    let mut Pb20b_dT: f64 = 0.0;
    let mut dVthW: f64 = 0.0;
    let mut dVthW_dVb: f64 = 0.0;
    let mut dVthW_dVd: f64 = 0.0;
    let mut dVthW_dVg: f64 = 0.0;
    let mut Alpha: f64 = 0.0;
    let mut Alpha_dVbs: f64 = 0.0;
    let mut Alpha_dVds: f64 = 0.0;
    let mut Alpha_dVgs: f64 = 0.0;
    let mut Alpha_dT: f64 = 0.0;
    let mut Achi: f64 = 0.0;
    let mut Achi_dVbs: f64 = 0.0;
    let mut Achi_dVds: f64 = 0.0;
    let mut Achi_dVgs: f64 = 0.0;
    let mut Achi_dT: f64 = 0.0;
    let mut VgVt: f64 = 0.0;
    let mut VgVt_dVbs: f64 = 0.0;
    let mut VgVt_dVds: f64 = 0.0;
    let mut VgVt_dVgs: f64 = 0.0;
    let mut VgVt_dT: f64 = 0.0;
    let mut Pslsat: f64 = 0.0;
    let mut Vdsat: f64 = 0.0;
    let mut VdsatS: f64 = 0.0;
    let mut VdsatS_dVbs: f64 = 0.0;
    let mut VdsatS_dVds: f64 = 0.0;
    let mut VdsatS_dVgs: f64 = 0.0;
    let mut Delta: f64 = 0.0;
    let mut Qb: f64 = 0.0;
    let mut Qb_dVbs: f64 = 0.0;
    let mut Qb_dVds: f64 = 0.0;
    let mut Qb_dVgs: f64 = 0.0;
    let mut Qb_dT: f64 = 0.0;
    let mut Qbu: f64 = 0.0;
    let mut Qbu_dVbs: f64 = 0.0;
    let mut Qbu_dVds: f64 = 0.0;
    let mut Qbu_dVgs: f64 = 0.0;
    let mut Qbu_dT: f64 = 0.0;
    let mut Qi: f64 = 0.0;
    let mut Qi_dVbs: f64 = 0.0;
    let mut Qi_dVds: f64 = 0.0;
    let mut Qi_dVgs: f64 = 0.0;
    let mut Qi_dT: f64 = 0.0;
    let mut Qiu: f64 = 0.0;
    let mut Qiu_dVbs: f64 = 0.0;
    let mut Qiu_dVds: f64 = 0.0;
    let mut Qiu_dVgs: f64 = 0.0;
    let mut Qiu_dT: f64 = 0.0;
    let mut Qd: f64 = 0.0;
    let mut Qd_dVbs: f64 = 0.0;
    let mut Qd_dVds: f64 = 0.0;
    let mut Qd_dVgs: f64 = 0.0;
    let mut Qd_dT: f64 = 0.0;
    let mut Ids: f64 = 0.0;
    let mut Ids_dVbs: f64 = 0.0;
    let mut Ids_dVds: f64 = 0.0;
    let mut Ids_dVgs: f64 = 0.0;
    let mut Ids_dT: f64 = 0.0;
    let mut Ids_dRa: f64 = 0.0;
    let mut Ids0: f64 = 0.0;
    let mut Ids0_dVbs: f64 = 0.0;
    let mut Ids0_dVds: f64 = 0.0;
    let mut Ids0_dVgs: f64 = 0.0;
    let mut Ids0_dT: f64 = 0.0;
    let mut dVthSCSTI: f64 = 0.0;
    let mut dVthSCSTI_dVg: f64 = 0.0;
    let mut dVthSCSTI_dVd: f64 = 0.0;
    let mut dVthSCSTI_dVb: f64 = 0.0;
    let mut dVthSCSTI_dT: f64 = 0.0;
    let mut Vgssti: f64 = 0.0;
    let mut Vgssti_dVbs: f64 = 0.0;
    let mut Vgssti_dVds: f64 = 0.0;
    let mut Vgssti_dVgs: f64 = 0.0;
    let mut Vgssti_dT: f64 = 0.0;
    let mut costi0: f64 = 0.0;
    let mut costi1: f64 = 0.0;
    let mut costi1_dT: f64 = 0.0;
    let mut costi3: f64 = 0.0;
    let mut costi3_dVb: f64 = 0.0;
    let mut costi3_dVd: f64 = 0.0;
    let mut costi3_dVg: f64 = 0.0;
    let mut costi3_dT: f64 = 0.0;
    let mut costi3_dVb_c3: f64 = 0.0;
    let mut costi3_dVd_c3: f64 = 0.0;
    let mut costi3_dVg_c3: f64 = 0.0;
    let mut costi3_dT_c3: f64 = 0.0;
    let mut costi4: f64 = 0.0;
    let mut costi4_dT: f64 = 0.0;
    let mut costi5: f64 = 0.0;
    let mut costi5_dT: f64 = 0.0;
    let mut costi6: f64 = 0.0;
    let mut costi6_dT: f64 = 0.0;
    let mut costi7: f64 = 0.0;
    let mut costi7_dT: f64 = 0.0;
    let mut Psasti: f64 = 0.0;
    let mut Psasti_dVbs: f64 = 0.0;
    let mut Psasti_dVds: f64 = 0.0;
    let mut Psasti_dVgs: f64 = 0.0;
    let mut Psasti_dT: f64 = 0.0;
    let mut Psbsti: f64 = 0.0;
    let mut Psbsti_dVbs: f64 = 0.0;
    let mut Psbsti_dVds: f64 = 0.0;
    let mut Psbsti_dVgs: f64 = 0.0;
    let mut Psbsti_dT: f64 = 0.0;
    let mut Psab: f64 = 0.0;
    let mut Psab_dVbs: f64 = 0.0;
    let mut Psab_dVds: f64 = 0.0;
    let mut Psab_dVgs: f64 = 0.0;
    let mut Psab_dT: f64 = 0.0;
    let mut Psti: f64 = 0.0;
    let mut Psti_dVbs: f64 = 0.0;
    let mut Psti_dVds: f64 = 0.0;
    let mut Psti_dVgs: f64 = 0.0;
    let mut Psti_dT: f64 = 0.0;
    let mut sq1sti: f64 = 0.0;
    let mut sq1sti_dVbs: f64 = 0.0;
    let mut sq1sti_dVds: f64 = 0.0;
    let mut sq1sti_dVgs: f64 = 0.0;
    let mut sq1sti_dT: f64 = 0.0;
    let mut sq2sti: f64 = 0.0;
    let mut sq2sti_dVbs: f64 = 0.0;
    let mut sq2sti_dVds: f64 = 0.0;
    let mut sq2sti_dVgs: f64 = 0.0;
    let mut sq2sti_dT: f64 = 0.0;
    let mut Qn0sti: f64 = 0.0;
    let mut Qn0sti_dVbs: f64 = 0.0;
    let mut Qn0sti_dVds: f64 = 0.0;
    let mut Qn0sti_dVgs: f64 = 0.0;
    let mut Qn0sti_dT: f64 = 0.0;
    let mut Idssti: f64 = 0.0;
    let mut Idssti_dVbs: f64 = 0.0;
    let mut Idssti_dVds: f64 = 0.0;
    let mut Idssti_dVgs: f64 = 0.0;
    let mut Idssti_dT: f64 = 0.0;
    let mut beta: f64 = 0.0;
    let mut beta_dT: f64 = 0.0;
    let mut beta_inv: f64 = 0.0;
    let mut beta_inv_dT: f64 = 0.0;
    let mut beta2: f64 = 0.0;
    let mut Pb2: f64 = 0.0;
    let mut Pb2_dT: f64 = 0.0;
    let mut Pb20: f64 = 0.0;
    let mut Pb2c: f64 = 0.0;
    let mut Vfb: f64 = 0.0;
    let mut c_eox: f64 = 0.0;
    let mut Leff: f64 = 0.0;
    let mut Weff: f64 = 0.0;
    let mut WeffLD_nf: f64 = 0.0;
    let mut Ldrift: f64 = 0.0;
    let mut Ldrift0: f64 = 0.0;
    let mut q_Nsub: f64 = 0.0;
    let mut Psa: f64 = 0.0;
    let mut Psa_dVbs: f64 = 0.0;
    let mut Psa_dVds: f64 = 0.0;
    let mut Psa_dVgs: f64 = 0.0;
    let mut Psa_dT: f64 = 0.0;
    let mut Psdl: f64 = 0.0;
    let mut Psdl_dVbs: f64 = 0.0;
    let mut Psdl_dVds: f64 = 0.0;
    let mut Psdl_dVgs: f64 = 0.0;
    let mut Psdl_dT: f64 = 0.0;
    let mut Lred: f64 = 0.0;
    let mut Lred_dVbs: f64 = 0.0;
    let mut Lred_dVds: f64 = 0.0;
    let mut Lred_dVgs: f64 = 0.0;
    let mut Lred_dT: f64 = 0.0;
    let mut Lch: f64 = 0.0;
    let mut Lch_dVbs: f64 = 0.0;
    let mut Lch_dVds: f64 = 0.0;
    let mut Lch_dVgs: f64 = 0.0;
    let mut Lch_dT: f64 = 0.0;
    let mut Wd: f64 = 0.0;
    let mut Wd_dVbs: f64 = 0.0;
    let mut Wd_dVds: f64 = 0.0;
    let mut Wd_dVgs: f64 = 0.0;
    let mut Wd_dT: f64 = 0.0;
    let mut Aclm: f64 = 0.0;
    let mut Vthp: f64 = 0.0;
    let mut Vthp_dVb: f64 = 0.0;
    let mut Vthp_dVd: f64 = 0.0;
    let mut Vthp_dVg: f64 = 0.0;
    let mut Vthp_dT: f64 = 0.0;
    let mut dVthLP: f64 = 0.0;
    let mut dVthLP_dVb: f64 = 0.0;
    let mut dVthLP_dVd: f64 = 0.0;
    let mut dVthLP_dVg: f64 = 0.0;
    let mut dVthLP_dT: f64 = 0.0;
    let mut bs12: f64 = 0.0;
    let mut bs12_dVb: f64 = 0.0;
    let mut bs12_dVd: f64 = 0.0;
    let mut bs12_dVg: f64 = 0.0;
    let mut Qbmm: f64 = 0.0;
    let mut Qbmm_dVb: f64 = 0.0;
    let mut Qbmm_dVd: f64 = 0.0;
    let mut Qbmm_dVg: f64 = 0.0;
    let mut dqb: f64 = 0.0;
    let mut dqb_dVb: f64 = 0.0;
    let mut dqb_dVg: f64 = 0.0;
    let mut dqb_dVd: f64 = 0.0;
    let mut Vdx: f64 = 0.0;
    let mut Vdx_dVbs: f64 = 0.0;
    let mut Vdx2: f64 = 0.0;
    let mut Vdx2_dVbs: f64 = 0.0;
    let mut Pbsum: f64 = 0.0;
    let mut Pbsum_dVb: f64 = 0.0;
    let mut Pbsum_dVd: f64 = 0.0;
    let mut Pbsum_dVg: f64 = 0.0;
    let mut Pbsum_dT: f64 = 0.0;
    let mut sqrt_Pbsum: f64 = 0.0;
    let mut pol_b: f64 = 0.0;
    let mut dPpg: f64 = 0.0;
    let mut dPpg_dVb: f64 = 0.0;
    let mut dPpg_dVd: f64 = 0.0;
    let mut dPpg_dVg: f64 = 0.0;
    let mut dPpg_dT: f64 = 0.0;
    let mut Tox: f64 = 0.0;
    let mut Tox_dVb: f64 = 0.0;
    let mut Tox_dVd: f64 = 0.0;
    let mut Tox_dVg: f64 = 0.0;
    let mut dTox: f64 = 0.0;
    let mut dTox_dVb: f64 = 0.0;
    let mut dTox_dVd: f64 = 0.0;
    let mut dTox_dVg: f64 = 0.0;
    let mut Cox: f64 = 0.0;
    let mut Cox_dVb: f64 = 0.0;
    let mut Cox_dVd: f64 = 0.0;
    let mut Cox_dVg: f64 = 0.0;
    let mut Cox_inv: f64 = 0.0;
    let mut Cox_inv_dVb: f64 = 0.0;
    let mut Cox_inv_dVd: f64 = 0.0;
    let mut Cox_inv_dVg: f64 = 0.0;
    let mut Tox0: f64 = 0.0;
    let mut Cox0: f64 = 0.0;
    let mut Cox0_inv: f64 = 0.0;
    let mut Vthq: f64 = 0.0;
    let mut Vthq_dVb: f64 = 0.0;
    let mut Vthq_dVd: f64 = 0.0;
    let mut igate_dlt: f64 = 0.0;
    let mut gidlvds_dlt: f64 = 0.0;
    let mut gidla: f64 = 0.0;
    let mut Psdlz: f64 = 0.0;
    let mut Psdlz_dVbs: f64 = 0.0;
    let mut Psdlz_dVds: f64 = 0.0;
    let mut Psdlz_dVgs: f64 = 0.0;
    let mut Psdlz_dT: f64 = 0.0;
    let mut Egp12: f64 = 0.0;
    let mut Egp12_dT: f64 = 0.0;
    let mut Egp32: f64 = 0.0;
    let mut Egp32_dT: f64 = 0.0;
    let mut E1: f64 = 0.0;
    let mut E1_dVb: f64 = 0.0;
    let mut E1_dVd: f64 = 0.0;
    let mut E1_dVg: f64 = 0.0;
    let mut E1_dT: f64 = 0.0;
    let mut Etun: f64 = 0.0;
    let mut Etun_dVbs: f64 = 0.0;
    let mut Etun_dVds: f64 = 0.0;
    let mut Etun_dVgs: f64 = 0.0;
    let mut Etun_dT: f64 = 0.0;
    let mut Vdsp: f64 = 0.0;
    let mut Vdsp_dVd: f64 = 0.0;
    let mut Egidl: f64 = 0.0;
    let mut Egidl_dVb: f64 = 0.0;
    let mut Egidl_dVd: f64 = 0.0;
    let mut Egidl_dVg: f64 = 0.0;
    let mut Egidl_dT: f64 = 0.0;
    let mut Egisl: f64 = 0.0;
    let mut Egisl_dVb: f64 = 0.0;
    let mut Egisl_dVd: f64 = 0.0;
    let mut Egisl_dVg: f64 = 0.0;
    let mut Egisl_dT: f64 = 0.0;
    let mut Igate: f64 = 0.0;
    let mut Igate_dVbs: f64 = 0.0;
    let mut Igate_dVds: f64 = 0.0;
    let mut Igate_dVgs: f64 = 0.0;
    let mut Igate_dT: f64 = 0.0;
    let mut Igs: f64 = 0.0;
    let mut Igs_dVbs: f64 = 0.0;
    let mut Igs_dVds: f64 = 0.0;
    let mut Igs_dVgs: f64 = 0.0;
    let mut Igs_dT: f64 = 0.0;
    let mut Igd: f64 = 0.0;
    let mut Igd_dVbs: f64 = 0.0;
    let mut Igd_dVds: f64 = 0.0;
    let mut Igd_dVgs: f64 = 0.0;
    let mut Igd_dT: f64 = 0.0;
    let mut Igb: f64 = 0.0;
    let mut Igb_dVbs: f64 = 0.0;
    let mut Igb_dVds: f64 = 0.0;
    let mut Igb_dVgs: f64 = 0.0;
    let mut Igb_dT: f64 = 0.0;
    let mut Igidl: f64 = 0.0;
    let mut Igidl_dVbs: f64 = 0.0;
    let mut Igidl_dVds: f64 = 0.0;
    let mut Igidl_dVgs: f64 = 0.0;
    let mut Igidl_dT: f64 = 0.0;
    let mut Igisl: f64 = 0.0;
    let mut Igisl_dVbs: f64 = 0.0;
    let mut Igisl_dVds: f64 = 0.0;
    let mut Igisl_dVgs: f64 = 0.0;
    let mut Igisl_dT: f64 = 0.0;
    let mut Vdb: f64 = 0.0;
    let mut Vsb: f64 = 0.0;
    let mut FD2: f64 = 0.0;
    let mut FD2_dVbs: f64 = 0.0;
    let mut FD2_dVds: f64 = 0.0;
    let mut FD2_dVgs: f64 = 0.0;
    let mut FD2_dT: f64 = 0.0;
    let mut FMDVDS: f64 = 0.0;
    let mut FMDVDS_dVbs: f64 = 0.0;
    let mut FMDVDS_dVds: f64 = 0.0;
    let mut FMDVDS_dVgs: f64 = 0.0;
    let mut FMDVGS: f64 = 0.0;
    let mut FMDVGS_dVgs: f64 = 0.0;
    let mut FMDPG: f64 = 0.0;
    let mut FMDPG_dVbs: f64 = 0.0;
    let mut FMDPG_dVds: f64 = 0.0;
    let mut FMDPG_dVgs: f64 = 0.0;
    let mut cnst0: f64 = 0.0;
    let mut cnst0_dT: f64 = 0.0;
    let mut cnst1: f64 = 0.0;
    let mut cnst1_dT: f64 = 0.0;
    let mut cnstCoxi: f64 = 0.0;
    let mut cnstCoxi_dVb: f64 = 0.0;
    let mut cnstCoxi_dVd: f64 = 0.0;
    let mut cnstCoxi_dVg: f64 = 0.0;
    let mut cnstCoxi_dT: f64 = 0.0;
    let mut fac1: f64 = 0.0;
    let mut fac1_dVbs: f64 = 0.0;
    let mut fac1_dVds: f64 = 0.0;
    let mut fac1_dVgs: f64 = 0.0;
    let mut fac1_dT: f64 = 0.0;
    let mut fac1p2: f64 = 0.0;
    let mut fac1p2_dT: f64 = 0.0;
    let mut fs01: f64 = 0.0;
    let mut fs01_dVbs: f64 = 0.0;
    let mut fs01_dVds: f64 = 0.0;
    let mut fs01_dVgs: f64 = 0.0;
    let mut fs01_dT: f64 = 0.0;
    let mut fs01_dPs0: f64 = 0.0;
    let mut fs02: f64 = 0.0;
    let mut fs02_dVbs: f64 = 0.0;
    let mut fs02_dVds: f64 = 0.0;
    let mut fs02_dVgs: f64 = 0.0;
    let mut fs02_dT: f64 = 0.0;
    let mut fs02_dPs0: f64 = 0.0;
    let mut fsl1: f64 = 0.0;
    let mut fsl1_dVbs: f64 = 0.0;
    let mut fsl1_dVds: f64 = 0.0;
    let mut fsl1_dVgs: f64 = 0.0;
    let mut fsl1_dT: f64 = 0.0;
    let mut fsl1_dPsl: f64 = 0.0;
    let mut fsl2: f64 = 0.0;
    let mut fsl2_dVbs: f64 = 0.0;
    let mut fsl2_dVds: f64 = 0.0;
    let mut fsl2_dVgs: f64 = 0.0;
    let mut fsl2_dT: f64 = 0.0;
    let mut fsl2_dPsl: f64 = 0.0;
    let mut cfs1: f64 = 0.0;
    let mut cfs1_dT: f64 = 0.0;
    let mut fb: f64 = 0.0;
    let mut fb_dChi: f64 = 0.0;
    let mut fi: f64 = 0.0;
    let mut fi_dChi: f64 = 0.0;
    let mut exp_Chi: f64 = 0.0;
    let mut exp_Chi_dT: f64 = 0.0;
    let mut exp_Rho: f64 = 0.0;
    let mut exp_Rho_dT: f64 = 0.0;
    let mut exp_bVbs: f64 = 0.0;
    let mut exp_bVbs_dT: f64 = 0.0;
    let mut exp_bVbsVds: f64 = 0.0;
    let mut exp_bVbsVds_dT: f64 = 0.0;
    let mut exp_bPs0: f64 = 0.0;
    let mut exp_bPs0_dT: f64 = 0.0;
    let mut Fs0: f64 = 0.0;
    let mut Fs0_dPs0: f64 = 0.0;
    let mut Fsl: f64 = 0.0;
    let mut Fsl_dPsl: f64 = 0.0;
    let mut dPs0: f64 = 0.0;
    let mut dPsl: f64 = 0.0;
    let mut Qn0: f64 = 0.0;
    let mut Qn0_dVbs: f64 = 0.0;
    let mut Qn0_dVds: f64 = 0.0;
    let mut Qn0_dVgs: f64 = 0.0;
    let mut Qn0_dT: f64 = 0.0;
    let mut Qb0: f64 = 0.0;
    let mut Qb0_dVb: f64 = 0.0;
    let mut Qb0_dVd: f64 = 0.0;
    let mut Qb0_dVg: f64 = 0.0;
    let mut Qb0_dT: f64 = 0.0;
    let mut Qbnm: f64 = 0.0;
    let mut Qbnm_dVbs: f64 = 0.0;
    let mut Qbnm_dVds: f64 = 0.0;
    let mut Qbnm_dVgs: f64 = 0.0;
    let mut Qbnm_dT: f64 = 0.0;
    let mut DtPds: f64 = 0.0;
    let mut DtPds_dVbs: f64 = 0.0;
    let mut DtPds_dVds: f64 = 0.0;
    let mut DtPds_dVgs: f64 = 0.0;
    let mut DtPds_dT: f64 = 0.0;
    let mut Qinm: f64 = 0.0;
    let mut Qinm_dVbs: f64 = 0.0;
    let mut Qinm_dVds: f64 = 0.0;
    let mut Qinm_dVgs: f64 = 0.0;
    let mut Qinm_dT: f64 = 0.0;
    let mut Qidn: f64 = 0.0;
    let mut Qidn_dVbs: f64 = 0.0;
    let mut Qidn_dVds: f64 = 0.0;
    let mut Qidn_dVgs: f64 = 0.0;
    let mut Qidn_dT: f64 = 0.0;
    let mut Qdnm: f64 = 0.0;
    let mut Qdnm_dVbs: f64 = 0.0;
    let mut Qdnm_dVds: f64 = 0.0;
    let mut Qdnm_dVgs: f64 = 0.0;
    let mut Qdnm_dT: f64 = 0.0;
    let mut Qddn: f64 = 0.0;
    let mut Qddn_dVbs: f64 = 0.0;
    let mut Qddn_dVds: f64 = 0.0;
    let mut Qddn_dVgs: f64 = 0.0;
    let mut Qddn_dT: f64 = 0.0;
    let mut Quot: f64 = 0.0;
    let mut Qdrat: f64 = 0.0;
    let mut Qdrat_dVbs: f64 = 0.0;
    let mut Qdrat_dVds: f64 = 0.0;
    let mut Qdrat_dVgs: f64 = 0.0;
    let mut Qdrat_dT: f64 = 0.0;
    let mut Idd: f64 = 0.0;
    let mut Idd_dVbs: f64 = 0.0;
    let mut Idd_dVds: f64 = 0.0;
    let mut Idd_dVgs: f64 = 0.0;
    let mut Idd_dT: f64 = 0.0;
    let mut Fdd: f64 = 0.0;
    let mut Fdd_dVbs: f64 = 0.0;
    let mut Fdd_dVds: f64 = 0.0;
    let mut Fdd_dVgs: f64 = 0.0;
    let mut Fdd_dT: f64 = 0.0;
    let mut Eeff: f64 = 0.0;
    let mut Eeff_dVbs: f64 = 0.0;
    let mut Eeff_dVds: f64 = 0.0;
    let mut Eeff_dVgs: f64 = 0.0;
    let mut Eeff_dT: f64 = 0.0;
    let mut Rns: f64 = 0.0;
    let mut Rns_dT: f64 = 0.0;
    let mut Mu: f64 = 0.0;
    let mut Mu_dVbs: f64 = 0.0;
    let mut Mu_dVds: f64 = 0.0;
    let mut Mu_dVgs: f64 = 0.0;
    let mut Mu_dT: f64 = 0.0;
    let mut Muun: f64 = 0.0;
    let mut Muun_dVbs: f64 = 0.0;
    let mut Muun_dVds: f64 = 0.0;
    let mut Muun_dVgs: f64 = 0.0;
    let mut Muun_dT: f64 = 0.0;
    let mut Ey: f64 = 0.0;
    let mut Ey_dVbs: f64 = 0.0;
    let mut Ey_dVds: f64 = 0.0;
    let mut Ey_dVgs: f64 = 0.0;
    let mut Ey_dT: f64 = 0.0;
    let mut Em: f64 = 0.0;
    let mut Em_dVbs: f64 = 0.0;
    let mut Em_dVds: f64 = 0.0;
    let mut Em_dVgs: f64 = 0.0;
    let mut Em_dT: f64 = 0.0;
    let mut Vmax: f64 = 0.0;
    let mut Vmax_dT: f64 = 0.0;
    let mut Eta: f64 = 0.0;
    let mut Eta_dVbs: f64 = 0.0;
    let mut Eta_dVds: f64 = 0.0;
    let mut Eta_dVgs: f64 = 0.0;
    let mut Eta_dT: f64 = 0.0;
    let mut Eta1: f64 = 0.0;
    let mut Eta1_dT: f64 = 0.0;
    let mut Eta1p12: f64 = 0.0;
    let mut Eta1p12_dT: f64 = 0.0;
    let mut Eta1p32: f64 = 0.0;
    let mut Eta1p32_dT: f64 = 0.0;
    let mut Eta1p52: f64 = 0.0;
    let mut Eta1p52_dT: f64 = 0.0;
    let mut Zeta12: f64 = 0.0;
    let mut Zeta12_dT: f64 = 0.0;
    let mut Zeta32: f64 = 0.0;
    let mut Zeta32_dT: f64 = 0.0;
    let mut Zeta52: f64 = 0.0;
    let mut Zeta52_dT: f64 = 0.0;
    let mut F00: f64 = 0.0;
    let mut F00_dVbs: f64 = 0.0;
    let mut F00_dVds: f64 = 0.0;
    let mut F00_dVgs: f64 = 0.0;
    let mut F00_dT: f64 = 0.0;
    let mut F10: f64 = 0.0;
    let mut F10_dVbs: f64 = 0.0;
    let mut F10_dVds: f64 = 0.0;
    let mut F10_dVgs: f64 = 0.0;
    let mut F10_dT: f64 = 0.0;
    let mut F30: f64 = 0.0;
    let mut F30_dVbs: f64 = 0.0;
    let mut F30_dVds: f64 = 0.0;
    let mut F30_dVgs: f64 = 0.0;
    let mut F30_dT: f64 = 0.0;
    let mut F11: f64 = 0.0;
    let mut F11_dVbs: f64 = 0.0;
    let mut F11_dVds: f64 = 0.0;
    let mut F11_dVgs: f64 = 0.0;
    let mut F11_dT: f64 = 0.0;
    let mut Ps0_min: f64 = 0.0;
    let mut Ps0_min_dT: f64 = 0.0;
    let mut Acn: f64 = 0.0;
    let mut Acn_dVbs: f64 = 0.0;
    let mut Acn_dVds: f64 = 0.0;
    let mut Acn_dVgs: f64 = 0.0;
    let mut Acn_dT: f64 = 0.0;
    let mut Acd: f64 = 0.0;
    let mut Acd_dVbs: f64 = 0.0;
    let mut Acd_dVds: f64 = 0.0;
    let mut Acd_dVgs: f64 = 0.0;
    let mut Acd_dT: f64 = 0.0;
    let mut Ac1: f64 = 0.0;
    let mut Ac1_dVbs: f64 = 0.0;
    let mut Ac1_dVds: f64 = 0.0;
    let mut Ac1_dVgs: f64 = 0.0;
    let mut Ac1_dT: f64 = 0.0;
    let mut Ac2: f64 = 0.0;
    let mut Ac2_dVbs: f64 = 0.0;
    let mut Ac2_dVds: f64 = 0.0;
    let mut Ac2_dVgs: f64 = 0.0;
    let mut Ac2_dT: f64 = 0.0;
    let mut Ac3: f64 = 0.0;
    let mut Ac3_dVbs: f64 = 0.0;
    let mut Ac3_dVds: f64 = 0.0;
    let mut Ac3_dVgs: f64 = 0.0;
    let mut Ac3_dT: f64 = 0.0;
    let mut Ac4: f64 = 0.0;
    let mut Ac4_dVbs: f64 = 0.0;
    let mut Ac4_dVds: f64 = 0.0;
    let mut Ac4_dVgs: f64 = 0.0;
    let mut Ac4_dT: f64 = 0.0;
    let mut Ac31: f64 = 0.0;
    let mut Ac31_dVbs: f64 = 0.0;
    let mut Ac31_dVds: f64 = 0.0;
    let mut Ac31_dVgs: f64 = 0.0;
    let mut Ac31_dT: f64 = 0.0;
    let mut Ac41: f64 = 0.0;
    let mut Ac41_dT: f64 = 0.0;
    let mut ninvd_dT: f64 = 0.0;
    let mut Isub: f64 = 0.0;
    let mut Isub_dVbs: f64 = 0.0;
    let mut Isub_dVds: f64 = 0.0;
    let mut Isub_dVgs: f64 = 0.0;
    let mut Isub_dT: f64 = 0.0;
    let mut Isub_dVdse: f64 = 0.0;
    let mut Psislsat: f64 = 0.0;
    let mut Psislsat_dVb: f64 = 0.0;
    let mut Psislsat_dVd: f64 = 0.0;
    let mut Psislsat_dVg: f64 = 0.0;
    let mut Psislsat_dT: f64 = 0.0;
    let mut Psisubsat: f64 = 0.0;
    let mut Psisubsat_dVb: f64 = 0.0;
    let mut Psisubsat_dVd: f64 = 0.0;
    let mut Psisubsat_dVg: f64 = 0.0;
    let mut Psisubsat_dT: f64 = 0.0;
    let mut Ifn: f64 = 0.0;
    let mut Ifn_dVb: f64 = 0.0;
    let mut Ifn_dVd: f64 = 0.0;
    let mut Ifn_dVg: f64 = 0.0;
    let mut Ifn_dT: f64 = 0.0;
    let mut Eg12: f64 = 0.0;
    let mut Eg32: f64 = 0.0;
    let mut cov_slp: f64 = 0.0;
    let mut cov_mag: f64 = 0.0;
    let mut Qgos: f64 = 0.0;
    let mut Qgos_dVbs: f64 = 0.0;
    let mut Qgos_dVds: f64 = 0.0;
    let mut Qgos_dVgs: f64 = 0.0;
    let mut Qgos_dT: f64 = 0.0;
    let mut Qgod: f64 = 0.0;
    let mut Qgod_dVbs: f64 = 0.0;
    let mut Qgod_dVds: f64 = 0.0;
    let mut Qgod_dVgs: f64 = 0.0;
    let mut Qgod_dT: f64 = 0.0;
    let mut Qgbo: f64 = 0.0;
    let mut Qgbo_dVbs: f64 = 0.0;
    let mut Qgbo_dVds: f64 = 0.0;
    let mut Qgbo_dVgs: f64 = 0.0;
    let mut Qgbo_dT: f64 = 0.0;
    let mut Cgdo: f64 = 0.0;
    let mut Cgso: f64 = 0.0;
    let mut Cgbo_loc: f64 = 0.0;
    let mut Qgso: f64 = 0.0;
    let mut Qgso_dVbse: f64 = 0.0;
    let mut Qgso_dVdse: f64 = 0.0;
    let mut Qgso_dVgse: f64 = 0.0;
    let mut Qgdo: f64 = 0.0;
    let mut Qgdo_dVbse: f64 = 0.0;
    let mut Qgdo_dVdse: f64 = 0.0;
    let mut Qgdo_dVgse: f64 = 0.0;
    let mut Qfd: f64 = 0.0;
    let mut Cfd: f64 = 0.0;
    let mut Qfs: f64 = 0.0;
    let mut Cfs: f64 = 0.0;
    let mut Ec: f64 = 0.0;
    let mut Ec_dVbs: f64 = 0.0;
    let mut Ec_dVds: f64 = 0.0;
    let mut Ec_dVgs: f64 = 0.0;
    let mut Ec_dT: f64 = 0.0;
    let mut Pslk: f64 = 0.0;
    let mut Pslk_dVbs: f64 = 0.0;
    let mut Pslk_dVds: f64 = 0.0;
    let mut Pslk_dVgs: f64 = 0.0;
    let mut Pslk_dT: f64 = 0.0;
    let mut Qy: f64 = 0.0;
    let mut Qy_dVbs: f64 = 0.0;
    let mut Qy_dVds: f64 = 0.0;
    let mut Qy_dVgs: f64 = 0.0;
    let mut Qy_dT: f64 = 0.0;
    let mut Ibs: f64 = 0.0;
    let mut Gbs: f64 = 0.0;
    let mut Gbse: f64 = 0.0;
    let mut Ibs_dT: f64 = 0.0;
    let mut Ibd: f64 = 0.0;
    let mut Gbd: f64 = 0.0;
    let mut Gbde: f64 = 0.0;
    let mut Ibd_dT: f64 = 0.0;
    let mut Qbs: f64 = 0.0;
    let mut Capbs: f64 = 0.0;
    let mut Capbse: f64 = 0.0;
    let mut Qbs_dT: f64 = 0.0;
    let mut Qbd: f64 = 0.0;
    let mut Capbd: f64 = 0.0;
    let mut Capbde: f64 = 0.0;
    let mut Qbd_dT: f64 = 0.0;
    let mut czbd: f64 = 0.0;
    let mut czbd_dT: f64 = 0.0;
    let mut czbdsw: f64 = 0.0;
    let mut czbdsw_dT: f64 = 0.0;
    let mut czbdswg: f64 = 0.0;
    let mut czbdswg_dT: f64 = 0.0;
    let mut czbs: f64 = 0.0;
    let mut czbs_dT: f64 = 0.0;
    let mut czbssw: f64 = 0.0;
    let mut czbssw_dT: f64 = 0.0;
    let mut czbsswg: f64 = 0.0;
    let mut czbsswg_dT: f64 = 0.0;
    let mut arg: f64 = 0.0;
    let mut sarg: f64 = 0.0;
    let mut tau: f64 = 0.0;
    let mut tau_dVbs: f64 = 0.0;
    let mut tau_dVds: f64 = 0.0;
    let mut tau_dVgs: f64 = 0.0;
    let mut tau_dT: f64 = 0.0;
    let mut taub: f64 = 0.0;
    let mut taub_dVbs: f64 = 0.0;
    let mut taub_dVds: f64 = 0.0;
    let mut taub_dVgs: f64 = 0.0;
    let mut taub_dT: f64 = 0.0;
    let mut NFalp: f64 = 0.0;
    let mut NFtrp: f64 = 0.0;
    let mut Cit: f64 = 0.0;
    let mut Nflic: f64 = 0.0;
    let mut Eyd: f64 = 0.0;
    let mut Mu_Ave: f64 = 0.0;
    let mut Nthrml: f64 = 0.0;
    let mut Mud_hoso: f64 = 0.0;
    let mut kusai00: f64 = 0.0;
    let mut kusaidd: f64 = 0.0;
    let mut kusaiL: f64 = 0.0;
    let mut kusai00L: f64 = 0.0;
    let mut flg_ign: f64 = 0.0;
    let mut sqrtkusaiL: f64 = 0.0;
    let mut kusai_ig: f64 = 0.0;
    let mut gds0_ign: f64 = 0.0;
    let mut gds0_h2: f64 = 0.0;
    let mut GAMMA: f64 = 0.0;
    let mut crl_f: f64 = 0.0;
    let mut c_sqrt_15: f64 = 0.0;
    let mut Cox_small: f64 = 0.0;
    let mut c_16o135: f64 = 0.0;
    let mut Nign0: f64 = 0.0;
    let mut MuModA: f64 = 0.0;
    let mut MuModB: f64 = 0.0;
    let mut correct_w1: f64 = 0.0;
    let mut vtol_pprv: f64 = 0.0;
    let mut Vbsc_dif: f64 = 0.0;
    let mut Vdsc_dif: f64 = 0.0;
    let mut Vgsc_dif: f64 = 0.0;
    let mut sum_vdif: f64 = 0.0;
    let mut Vbsc_dif2: f64 = 0.0;
    let mut Vdsc_dif2: f64 = 0.0;
    let mut Vgsc_dif2: f64 = 0.0;
    let mut sum_vdif2: f64 = 0.0;
    let mut dVbs: f64 = 0.0;
    let mut dVds: f64 = 0.0;
    let mut dVgs: f64 = 0.0;
    let mut TX: f64 = 0.0;
    let mut TX_dVbs: f64 = 0.0;
    let mut TX_dVds: f64 = 0.0;
    let mut TX_dVgs: f64 = 0.0;
    let mut TX_dT: f64 = 0.0;
    let mut TY: f64 = 0.0;
    let mut TY_dVbs: f64 = 0.0;
    let mut TY_dVds: f64 = 0.0;
    let mut TY_dVgs: f64 = 0.0;
    let mut TY_dT: f64 = 0.0;
    let mut T0: f64 = 0.0;
    let mut T0_dVb: f64 = 0.0;
    let mut T0_dVd: f64 = 0.0;
    let mut T0_dVg: f64 = 0.0;
    let mut T0_dT: f64 = 0.0;
    let mut T1: f64 = 0.0;
    let mut T1_dVb: f64 = 0.0;
    let mut T1_dVd: f64 = 0.0;
    let mut T1_dVg: f64 = 0.0;
    let mut T1_dT: f64 = 0.0;
    let mut T1_dVdse_eff: f64 = 0.0;
    let mut T2: f64 = 0.0;
    let mut T2_dVb: f64 = 0.0;
    let mut T2_dVd: f64 = 0.0;
    let mut T2_dVg: f64 = 0.0;
    let mut T2_dT: f64 = 0.0;
    let mut T3: f64 = 0.0;
    let mut T3_dVb: f64 = 0.0;
    let mut T3_dVd: f64 = 0.0;
    let mut T3_dVg: f64 = 0.0;
    let mut T3_dT: f64 = 0.0;
    let mut T4: f64 = 0.0;
    let mut T4_dVb: f64 = 0.0;
    let mut T4_dVd: f64 = 0.0;
    let mut T4_dVg: f64 = 0.0;
    let mut T4_dT: f64 = 0.0;
    let mut T5: f64 = 0.0;
    let mut T5_dVb: f64 = 0.0;
    let mut T5_dVd: f64 = 0.0;
    let mut T5_dVg: f64 = 0.0;
    let mut T5_dT: f64 = 0.0;
    let mut T6: f64 = 0.0;
    let mut T6_dVb: f64 = 0.0;
    let mut T6_dVd: f64 = 0.0;
    let mut T6_dVg: f64 = 0.0;
    let mut T6_dT: f64 = 0.0;
    let mut T7: f64 = 0.0;
    let mut T7_dVb: f64 = 0.0;
    let mut T7_dVd: f64 = 0.0;
    let mut T7_dVg: f64 = 0.0;
    let mut T7_dT: f64 = 0.0;
    let mut T8: f64 = 0.0;
    let mut T8_dVb: f64 = 0.0;
    let mut T8_dVd: f64 = 0.0;
    let mut T8_dVg: f64 = 0.0;
    let mut T8_dT: f64 = 0.0;
    let mut T9: f64 = 0.0;
    let mut T9_dVb: f64 = 0.0;
    let mut T9_dVd: f64 = 0.0;
    let mut T9_dVg: f64 = 0.0;
    let mut T9_dT: f64 = 0.0;
    let mut T9_dVdse_eff: f64 = 0.0;
    let mut T10: f64 = 0.0;
    let mut T10_dVb: f64 = 0.0;
    let mut T10_dVd: f64 = 0.0;
    let mut T10_dVg: f64 = 0.0;
    let mut T10_dT: f64 = 0.0;
    let mut T11: f64 = 0.0;
    let mut T11_dT: f64 = 0.0;
    let mut T12: f64 = 0.0;
    let mut T12_dT: f64 = 0.0;
    let mut T15: f64 = 0.0;
    let mut T16: f64 = 0.0;
    let mut T17: f64 = 0.0;
    let mut T2_dVdse: f64 = 0.0;
    let mut T5_dVdse: f64 = 0.0;
    let mut flg_zone: f64 = 0.0;
    let mut Vfbsft: f64 = 0.0;
    let mut Vfbsft_dVbs: f64 = 0.0;
    let mut Vfbsft_dVds: f64 = 0.0;
    let mut Vfbsft_dVgs: f64 = 0.0;
    let mut Vfbsft_dT: f64 = 0.0;
    let mut Vdseff: f64 = 0.0;
    let mut Vdseff_dVbs: f64 = 0.0;
    let mut Vdseff_dVds: f64 = 0.0;
    let mut Vdseff_dVgs: f64 = 0.0;
    let mut Vdseff_dT: f64 = 0.0;
    let mut Vdsorg: f64 = 0.0;
    let mut CVDSOVER: f64 = 0.0;
    let mut Qovdext: f64 = 0.0;
    let mut Qovdext_dVbse: f64 = 0.0;
    let mut Qovdext_dVdse: f64 = 0.0;
    let mut Qovdext_dVgse: f64 = 0.0;
    let mut Qovdext_dT: f64 = 0.0;
    let mut Qovsext: f64 = 0.0;
    let mut Qovsext_dVbse: f64 = 0.0;
    let mut Qovsext_dVdse: f64 = 0.0;
    let mut Qovsext_dVgse: f64 = 0.0;
    let mut Qovsext_dT: f64 = 0.0;
    let mut Qovd: f64 = 0.0;
    let mut Qovd_dVbs: f64 = 0.0;
    let mut Qovd_dVds: f64 = 0.0;
    let mut Qovd_dVgs: f64 = 0.0;
    let mut Qovd_dT: f64 = 0.0;
    let mut Qovs: f64 = 0.0;
    let mut Qovs_dVbs: f64 = 0.0;
    let mut Qovs_dVds: f64 = 0.0;
    let mut Qovs_dVgs: f64 = 0.0;
    let mut Qovs_dT: f64 = 0.0;
    let mut QbuLD: f64 = 0.0;
    let mut QbuLD_dVbs: f64 = 0.0;
    let mut QbuLD_dVds: f64 = 0.0;
    let mut QbuLD_dVgs: f64 = 0.0;
    let mut QbuLD_dT: f64 = 0.0;
    let mut QbdLD: f64 = 0.0;
    let mut QbdLD_dVbs: f64 = 0.0;
    let mut QbdLD_dVds: f64 = 0.0;
    let mut QbdLD_dVgs: f64 = 0.0;
    let mut QbdLD_dT: f64 = 0.0;
    let mut QbsLD: f64 = 0.0;
    let mut QbsLD_dVbs: f64 = 0.0;
    let mut QbsLD_dVds: f64 = 0.0;
    let mut QbsLD_dVgs: f64 = 0.0;
    let mut QbsLD_dT: f64 = 0.0;
    let mut Vbsz2: f64 = 0.0;
    let mut Vbsz2_dVbs: f64 = 0.0;
    let mut Vbsz2_dVds: f64 = 0.0;
    let mut Vbsz2_dVgs: f64 = 0.0;
    let mut dmpacc: f64 = 0.0;
    let mut dmpacc_dVbs: f64 = 0.0;
    let mut dmpacc_dVds: f64 = 0.0;
    let mut dmpacc_dVgs: f64 = 0.0;
    let mut Mfactor: f64 = 0.0;
    let mut Rdrift: f64 = 0.0;
    let mut Rdrift_dVbse: f64 = 0.0;
    let mut Rdrift_dVdse: f64 = 0.0;
    let mut Rdrift_dVgse: f64 = 0.0;
    let mut Rdrift_dT: f64 = 0.0;
    let mut Rsdrift: f64 = 0.0;
    let mut Rsdrift_dVbse: f64 = 0.0;
    let mut Rsdrift_dVdse: f64 = 0.0;
    let mut Rsdrift_dVgse: f64 = 0.0;
    let mut Rsdrift_dT: f64 = 0.0;
    let mut Rd: f64 = 0.0;
    let mut Rd_dVbse: f64 = 0.0;
    let mut Rd_dVdse: f64 = 0.0;
    let mut Rd_dVgse: f64 = 0.0;
    let mut Rd_dT: f64 = 0.0;
    let mut Rs: f64 = 0.0;
    let mut Rs_dVbse: f64 = 0.0;
    let mut Rs_dVdse: f64 = 0.0;
    let mut Rs_dVgse: f64 = 0.0;
    let mut Rs_dT: f64 = 0.0;
    let mut Ra: f64 = 0.0;
    let mut Ra_dVbse: f64 = 0.0;
    let mut Ra_dVdse: f64 = 0.0;
    let mut Ra_dVgse: f64 = 0.0;
    let mut Ra_dVbs: f64 = 0.0;
    let mut Ra_dVds: f64 = 0.0;
    let mut Ra_dVgs: f64 = 0.0;
    let mut Ra_dVdse_eff: f64 = 0.0;
    let mut delta_rd: f64 = 0.0;
    let mut Ra_N: f64 = 0.0;
    let mut Res_min: f64 = 0.0;
    let mut Rd0_dT: f64 = 0.0;
    let mut Rs0_dT: f64 = 0.0;
    let mut Rdvd_dT: f64 = 0.0;
    let mut Rsvd_dT: f64 = 0.0;
    let mut Vdse_eff: f64 = 0.0;
    let mut Vdse_eff_dVbse: f64 = 0.0;
    let mut Vdse_eff_dVdse: f64 = 0.0;
    let mut Vdse_eff_dVgse: f64 = 0.0;
    let mut Vdse_eff_dVbs: f64 = 0.0;
    let mut Vdse_eff_dVds: f64 = 0.0;
    let mut Vdse_eff_dVgs: f64 = 0.0;
    let mut VdseModeNML: f64 = 0.0;
    let mut VdseModeRVS: f64 = 0.0;
    let mut Vbsegmt: f64 = 0.0;
    let mut Vdsegmt: f64 = 0.0;
    let mut Vgsegmt: f64 = 0.0;
    let mut Vbserev: f64 = 0.0;
    let mut Vdserev: f64 = 0.0;
    let mut Vgserev: f64 = 0.0;
    let mut Ra_alpha: f64 = 0.0;
    let mut Ra_beta: f64 = 0.0;
    let mut Vzadd_ext_dVd: f64 = 0.0;
    let mut Vdserevz: f64 = 0.0;
    let mut Vdserevz_dVd: f64 = 0.0;
    let mut Vgserevz: f64 = 0.0;
    let mut Vgserevz_dVd: f64 = 0.0;
    let mut Vbserevz: f64 = 0.0;
    let mut Vbserevz_dVd: f64 = 0.0;
    let mut RDVSUB: f64 = 0.0;
    let mut RDVDSUB: f64 = 0.0;
    let mut DDRIFT: f64 = 0.0;
    let mut VBISUB: f64 = 0.0;
    let mut NSUBSUB: f64 = 0.0;
    let mut Vsubsrev: f64 = 0.0;
    let mut Wdep: f64 = 0.0;
    let mut Wdep_dVdserev: f64 = 0.0;
    let mut Wdep_dVsubsrev: f64 = 0.0;
    let mut T1_dVdserev: f64 = 0.0;
    let mut T1_dVsubsrev: f64 = 0.0;
    let mut T6_dVdserev: f64 = 0.0;
    let mut T6_dVsubsrev: f64 = 0.0;
    let mut Rs_dVsubs: f64 = 0.0;
    let mut Rd_dVsubs: f64 = 0.0;
    let mut Rdrift_dVsubs: f64 = 0.0;
    let mut Rsdrift_dVsubs: f64 = 0.0;
    let mut TTEMP: f64 = 0.0;
    let mut TTEMP0: f64 = 0.0;
    let mut Tdiff0: f64 = 0.0;
    let mut Tdiff0_2: f64 = 0.0;
    let mut Tdiff: f64 = 0.0;
    let mut Tdiff_2: f64 = 0.0;
    let mut Eg: f64 = 0.0;
    let mut Eg_dT: f64 = 0.0;
    let mut Nin: f64 = 0.0;
    let mut Nin_dT: f64 = 0.0;
    let mut js: f64 = 0.0;
    let mut js_dT: f64 = 0.0;
    let mut jssw: f64 = 0.0;
    let mut jssw_dT: f64 = 0.0;
    let mut js2: f64 = 0.0;
    let mut js2_dT: f64 = 0.0;
    let mut jssw2: f64 = 0.0;
    let mut jssw2_dT: f64 = 0.0;
    let mut Vgbgmt: f64 = 0.0;
    let mut Vgbgmt_dVbs: f64 = 0.0;
    let mut Vgbgmt_dVds: f64 = 0.0;
    let mut Vgbgmt_dVgs: f64 = 0.0;
    let mut Vxbgmt: f64 = 0.0;
    let mut Vxbgmt_dVbs: f64 = 0.0;
    let mut Vxbgmt_dVds: f64 = 0.0;
    let mut Vxbgmt_dVgs: f64 = 0.0;
    let mut Vxbgmtcl: f64 = 0.0;
    let mut Vxbgmtcl_dVxbgmt: f64 = 0.0;
    let mut Vxbgmtcl_dT: f64 = 0.0;
    let mut ModeNML: f64 = 0.0;
    let mut ModeRVS: f64 = 0.0;
    let mut QsuLD: f64 = 0.0;
    let mut QsuLD_dVbs: f64 = 0.0;
    let mut QsuLD_dVds: f64 = 0.0;
    let mut QsuLD_dVgs: f64 = 0.0;
    let mut QsuLD_dT: f64 = 0.0;
    let mut QiuLD: f64 = 0.0;
    let mut QiuLD_dVbs: f64 = 0.0;
    let mut QiuLD_dVds: f64 = 0.0;
    let mut QiuLD_dVgs: f64 = 0.0;
    let mut QiuLD_dT: f64 = 0.0;
    let mut QidLD: f64 = 0.0;
    let mut QidLD_dVbs: f64 = 0.0;
    let mut QidLD_dVds: f64 = 0.0;
    let mut QidLD_dVgs: f64 = 0.0;
    let mut QidLD_dT: f64 = 0.0;
    let mut QisLD: f64 = 0.0;
    let mut QisLD_dVbs: f64 = 0.0;
    let mut QisLD_dVds: f64 = 0.0;
    let mut QisLD_dVgs: f64 = 0.0;
    let mut QisLD_dT: f64 = 0.0;
    let mut mphn0_dT: f64 = 0.0;
    let mut ps0ldinib_dT: f64 = 0.0;
    let mut cnst0over_dT: f64 = 0.0;
    let mut ps0ldinibs_dT: f64 = 0.0;
    let mut cnst0overs_dT: f64 = 0.0;
    let mut Temp_dif: f64 = 0.0;
    let mut ptovr_dT: f64 = 0.0;
    let mut IdsIBPC: f64 = 0.0;
    let mut IdsIBPC_dVbs: f64 = 0.0;
    let mut IdsIBPC_dVds: f64 = 0.0;
    let mut IdsIBPC_dVgs: f64 = 0.0;
    let mut IdsIBPC_dT: f64 = 0.0;
    let mut flg_ovzone: f64 = 0.0;
    let mut VgpLD: f64 = 0.0;
    let mut VgpLD_dVgb: f64 = 0.0;
    let mut VthLD: f64 = 0.0;
    let mut Vgb_fb_LD: f64 = 0.0;
    let mut Ac31_dVgb: f64 = 0.0;
    let mut Ac31_dVxb: f64 = 0.0;
    let mut Ac1_dVgb: f64 = 0.0;
    let mut Ac1_dVxb: f64 = 0.0;
    let mut Ac2_dVgb: f64 = 0.0;
    let mut Ac2_dVxb: f64 = 0.0;
    let mut Ac3_dVgb: f64 = 0.0;
    let mut Ac3_dVxb: f64 = 0.0;
    let mut Acn_dVgb: f64 = 0.0;
    let mut Acn_dVxb: f64 = 0.0;
    let mut Acd_dVgb: f64 = 0.0;
    let mut Acd_dVxb: f64 = 0.0;
    let mut Chi_dVgb: f64 = 0.0;
    let mut Chi_dVxb: f64 = 0.0;
    let mut Psa_dVgb: f64 = 0.0;
    let mut Psa_dVxb: f64 = 0.0;
    let mut QsuLD_dVgb: f64 = 0.0;
    let mut QsuLD_dVxb: f64 = 0.0;
    let mut QbuLD_dVgb: f64 = 0.0;
    let mut QbuLD_dVxb: f64 = 0.0;
    let mut fs02_dVgb: f64 = 0.0;
    let mut fs02_dVxb: f64 = 0.0;
    let mut TX_dVgb: f64 = 0.0;
    let mut TX_dVxb: f64 = 0.0;
    let mut TY_dVgb: f64 = 0.0;
    let mut TY_dVxb: f64 = 0.0;
    let mut Ps0LD: f64 = 0.0;
    let mut Ps0LD_dVgb: f64 = 0.0;
    let mut Ps0LD_dVxb: f64 = 0.0;
    let mut Ps0LD_dT: f64 = 0.0;
    let mut Ps0LD_dVds: f64 = 0.0;
    let mut Pb2over: f64 = 0.0;
    let mut Pb2over_dT: f64 = 0.0;
    let mut flg_overgiven: f64 = 0.0;
    let mut Coovlps: f64 = 0.0;
    let mut Coovlpd: f64 = 0.0;
    let mut Lovers: f64 = 0.0;
    let mut Loverd: f64 = 0.0;
    let mut Novers: f64 = 0.0;
    let mut Noverd: f64 = 0.0;
    let mut Nover_func: f64 = 0.0;
    let mut ps0ldinib_func: f64 = 0.0;
    let mut ps0ldinib_func_dT: f64 = 0.0;
    let mut cnst0over_func: f64 = 0.0;
    let mut cnst0over_func_dT: f64 = 0.0;
    let mut cnst1over: f64 = 0.0;
    let mut cnst1over_dT: f64 = 0.0;
    let mut lp_ld: f64 = 0.0;
    let mut Ta: f64 = 0.0;
    let mut Tb: f64 = 0.0;
    let mut Tc: f64 = 0.0;
    let mut Tc_dT: f64 = 0.0;
    let mut Td: f64 = 0.0;
    let mut Td_dVxb: f64 = 0.0;
    let mut Td_dVgb: f64 = 0.0;
    let mut Td_dT: f64 = 0.0;
    let mut Tv: f64 = 0.0;
    let mut Tv_dVxb: f64 = 0.0;
    let mut Tv_dVgb: f64 = 0.0;
    let mut Tv_dT: f64 = 0.0;
    let mut Tu: f64 = 0.0;
    let mut Tu_dVxb: f64 = 0.0;
    let mut Tu_dVgb: f64 = 0.0;
    let mut Tu_dT: f64 = 0.0;
    let mut Tp: f64 = 0.0;
    let mut Tp_dT: f64 = 0.0;
    let mut Tq: f64 = 0.0;
    let mut Tq_dVxb: f64 = 0.0;
    let mut Tq_dVgb: f64 = 0.0;
    let mut Tq_dT: f64 = 0.0;
    let mut T1_dVxb: f64 = 0.0;
    let mut T1_dVgb: f64 = 0.0;
    let mut T5_dVxb: f64 = 0.0;
    let mut T5_dVgb: f64 = 0.0;
    let mut VgpLD_shift: f64 = 0.0;
    let mut VgpLD_shift_dT: f64 = 0.0;
    let mut VgpLD_shift_dVgb: f64 = 0.0;
    let mut VgpLD_shift_dVxb: f64 = 0.0;
    let mut exp_bVbs_dVxb: f64 = 0.0;
    let mut gamma: f64 = 0.0;
    let mut gamma_dVxb: f64 = 0.0;
    let mut gamma_dT: f64 = 0.0;
    let mut psi: f64 = 0.0;
    let mut psi_dVgb: f64 = 0.0;
    let mut psi_dVxb: f64 = 0.0;
    let mut psi_dT: f64 = 0.0;
    let mut Chi_A: f64 = 0.0;
    let mut Chi_A_dVgb: f64 = 0.0;
    let mut Chi_A_dVxb: f64 = 0.0;
    let mut Chi_A_dT: f64 = 0.0;
    let mut Chi_B: f64 = 0.0;
    let mut Chi_B_dVgb: f64 = 0.0;
    let mut Chi_B_dVxb: f64 = 0.0;
    let mut Chi_B_dT: f64 = 0.0;
    let mut Chi_B_dpsi: f64 = 0.0;
    let mut Chi_B_dgamma: f64 = 0.0;
    let mut isbd_dT: f64 = 0.0;
    let mut isbs_dT: f64 = 0.0;
    let mut isbd2_dT: f64 = 0.0;
    let mut isbs2_dT: f64 = 0.0;
    let mut vbdt_dT: f64 = 0.0;
    let mut vbst_dT: f64 = 0.0;
    let mut jd_expcd_dT: f64 = 0.0;
    let mut jd_expcs_dT: f64 = 0.0;
    let mut jd_nvtm_inv_dT: f64 = 0.0;
    let mut exptemp_dT: f64 = 0.0;
    let mut tcjbd: f64 = 0.0;
    let mut tcjbs: f64 = 0.0;
    let mut tcjbdsw: f64 = 0.0;
    let mut tcjbssw: f64 = 0.0;
    let mut tcjbdswg: f64 = 0.0;
    let mut tcjbsswg: f64 = 0.0;
    let mut skip_0 = false;
    let mut skip_1 = false;
    let mut skip_2 = false;
    let mut skip_3 = false;

    // -----------------------------------*
    // * Constants for Smoothing functions
    // *---------------
    vth_dlt = 1.0e-3;
    // const double cclmmdf = 1.0e-2 ;
    cclmmdf = 1.0e-1;
    qme_dlt = 1.0e-9 * C_cm2m;
    rdsl2_dlt = 10.0e-3 * C_cm2m;
    rdsu2_dlt = 50.0e-6 * C_cm2m;
    rdsz_dlt = 0.1e-3 * C_cm2m;
    qme2_dlt = 5.0e-2;
    eef_dlt = 1.0e-2 / C_cm2m;
    sti2_dlt = 2.0e-3;
    pol_dlt = 5.0e-2;
    psia_dlt = 1.0e-3;
    psia2_dlt = 5.0e-3;
    psisti_dlt = 5.0e-3;

    // ---------------------------------------------------*
    // * Local variables.
    // *-----------------
    // Constants -----------------------
    lp_s0_max = 20.0;
    lp_sl_max = 40.0;
    dP_max = 0.1e0;
    ps_conv = 1.0e-12;
    // double  ps_conv = 1.0e-13 ;
    gs_conv = 1.0e-8;
    // * depletion *
    znbd3 = 3.0e0;
    znbd5 = 5.0e0;
    cn_nc3 = C_SQRT_2 / 108e0;
    // 5-degree, contact:Chi=5
    cn_nc51 = 0.707106781186548;
    // sqrt(2)/2
    cn_nc52 = -0.117851130197758;
    // -sqrt(2)/12
    cn_nc53 = 0.0178800506338833;
    // (187 - 112*sqrt(2))/1600
    cn_nc54 = -0.00163730162779191;
    // (-131 + 88*sqrt(2))/4000
    cn_nc55 = 6.36964918866352e-5;
    // (1509-1040*sqrt(2))/600000
    // * inversion *
    // 3-degree polynomial approx for ( exp[Chi]-1 )^{1/2}
    cn_im53 = 2.9693154855770998e-1;
    cn_im54 = -7.0536542840097616e-2;
    cn_im55 = 6.1152888951331797e-3;
    // * initial guess *
    c_ps0ini_2 = 8.0e-4;
    c_pslini_1 = 0.3e0;
    c_pslini_2 = 3.0e-2;

    VgVt_small = 1.0e-12;
    // const double Vbs_min = model->HSMHV_vbsmin ;
    // const double Vds_max = 10.5e0 ;
    // const double Vgs_max = 10.5e0 ;
    epsm10 = 10.0e0 * C_EPS_M;
    small = 1.0e-50;
    small2 = 1e-12;
    // for Ra(Vdse) dependence
    c_exp_2 = 7.38905609893065;
    large_arg = log(1.0e100);

    Vbs_max = 0.8e0;
    Vbs_max_dT = 0.0;
    Vbs_bnd = 0.4e0;
    Vbs_bnd_dT = 0.0;
    // start point of positive Vbs bending
    Gdsmin = 0.0;
    Gjmin = ck.p.gmin;

    // Internal flags  --------------------
    flg_err = 0.0;
    // error level
    flg_rsrd = 0.0;
    // Flag for handling Rs and Rd
    // int flg_iprv = 0 ;
    // Flag for initial guess of Ids  -> not necessary any more
    flg_pprv = 0.0;
    // Flag for initial guesses of Ps0 and Pds
    flg_noqi = 0.0;
    // Flag for the cases regarding Qi=Qd=0
    // int flg_vbsc = 0 ;
    // Flag for Vbs confining  -> not necessary any more
    flg_info = 0.0;
    flg_conv = 0.0;
    // Flag for Poisson loop convergence
    flg_qme = 0.0;
    // Flag for QME
    flg_nqs = 0.0;
    // Flag for NQS calculation
    // Important Variables in HiSIM -------
    // confined bias
    Vbscl = 0.0;
    Vbscl_dVbs = 0.0;
    Vbscl_dT = 0.0;
    Vbscl_dVbs_dVbs = 0.0;
    Vgp = 0.0;
    Vgp_dVbs = 0.0;
    Vgp_dVds = 0.0;
    Vgp_dVgs = 0.0;
    Vgp_dT = 0.0;
    Vgs_fb = 0.0;
    // Ps0 : surface potential at the source side
    Ps0 = 0.0;
    Ps0_dVbs = 0.0;
    Ps0_dVds = 0.0;
    Ps0_dVgs = 0.0;
    Ps0_dT = 0.0;
    Ps0_ini = 0.0;
    Ps0_iniA = 0.0;
    Ps0_iniA_dVxb = 0.0;
    Ps0_iniA_dVgb = 0.0;
    Ps0_iniA_dT = 0.0;
    Ps0_iniB = 0.0;
    Ps0_iniB_dVxb = 0.0;
    Ps0_iniB_dVgb = 0.0;
    Ps0_iniB_dT = 0.0;
    // Psl : surface potential at the drain side
    Psl = 0.0;
    Psl_dVbs = 0.0;
    Psl_dVds = 0.0;
    Psl_dVgs = 0.0;
    Psl_dT = 0.0;
    Psl_lim = 0.0;
    dPlim = 0.0;
    // Pds := Psl - Ps0
    Pds = 0.0;
    Pds_dVbs = 0.0;
    Pds_dVds = 0.0;
    Pds_dVgs = 0.0;
    Pds_dT = 0.0;
    Pds_ini = 0.0;
    Pds_max = 0.0;
    // iteration numbers of Ps0 and Psl equations.
    lp_s0 = 0.0;
    lp_sl = 0.0;
    // Xi0 := beta * ( Ps0 - Vbs ) - 1.
    Xi0 = 0.0;
    Xi0_dVbs = 0.0;
    Xi0_dVds = 0.0;
    Xi0_dVgs = 0.0;
    Xi0_dT = 0.0;
    Xi0p12 = 0.0;
    Xi0p12_dVbs = 0.0;
    Xi0p12_dVds = 0.0;
    Xi0p12_dVgs = 0.0;
    Xi0p12_dT = 0.0;
    Xi0p32 = 0.0;
    Xi0p32_dVbs = 0.0;
    Xi0p32_dVds = 0.0;
    Xi0p32_dVgs = 0.0;
    Xi0p32_dT = 0.0;
    // Xil := beta * ( Psl - Vbs ) - 1.
    Xil = 0.0;
    Xil_dVbs = 0.0;
    Xil_dVds = 0.0;
    Xil_dVgs = 0.0;
    Xil_dT = 0.0;
    Xilp12 = 0.0;
    Xilp12_dVbs = 0.0;
    Xilp12_dVds = 0.0;
    Xilp12_dVgs = 0.0;
    Xilp12_dT = 0.0;
    Xilp32 = 0.0;
    Xilp32_dVbs = 0.0;
    Xilp32_dVds = 0.0;
    Xilp32_dVgs = 0.0;
    Xilp32_dT = 0.0;
    // modified bias and potential for sym.
    Vbsz = 0.0;
    Vbsz_dVbs = 0.0;
    Vbsz_dVds = 0.0;
    Vbsz_dT = 0.0;
    Vdsz = 0.0;
    Vdsz_dVbs = 0.0;
    Vdsz_dVds = 0.0;
    Vgsz = 0.0;
    Vgsz_dVbs = 0.0;
    Vgsz_dVds = 0.0;
    Vgsz_dVgs = 0.0;
    Vzadd = 0.0;
    Vzadd_dVbs = 0.0;
    Vzadd_dVds = 0.0;
    Ps0z = 0.0;
    Ps0z_dVbs = 0.0;
    Ps0z_dVds = 0.0;
    Ps0z_dVgs = 0.0;
    Ps0z_dT = 0.0;
    Pzadd = 0.0;
    Pzadd_dVbs = 0.0;
    Pzadd_dVds = 0.0;
    Pzadd_dVgs = 0.0;
    Pzadd_dT = 0.0;

    // IBPC
    dVbsIBPC = 0.0;
    dVbsIBPC_dVbs = 0.0;
    dVbsIBPC_dVds = 0.0;
    dVbsIBPC_dVgs = 0.0;
    dVbsIBPC_dT = 0.0;
    dG3 = 0.0;
    dG3_dVbs = 0.0;
    dG3_dVds = 0.0;
    dG3_dVgs = 0.0;
    dG3_dT = 0.0;
    dG4 = 0.0;
    dG4_dVbs = 0.0;
    dG4_dVds = 0.0;
    dG4_dVgs = 0.0;
    dG4_dT = 0.0;
    dIdd = 0.0;
    dIdd_dVbs = 0.0;
    dIdd_dVds = 0.0;
    dIdd_dVgs = 0.0;
    dIdd_dT = 0.0;

    betaWL = 0.0;
    betaWL_dVbs = 0.0;
    betaWL_dVds = 0.0;
    betaWL_dVgs = 0.0;
    betaWL_dT = 0.0;

    // Chi := beta * ( Ps{0/l} - Vbs )
    Chi = 0.0;
    Chi_dVbs = 0.0;
    Chi_dVds = 0.0;
    Chi_dVgs = 0.0;
    Chi_dT = 0.0;
    // Rho := beta * ( Psl - Vds )
    Rho = 0.0;
    Rho_dT = 0.0;
    // threshold voltage
    Vth = 0.0;
    Vth0 = 0.0;
    Vth0_dVb = 0.0;
    Vth0_dVd = 0.0;
    Vth0_dVg = 0.0;
    // variation of threshold voltage
    dVth = 0.0;
    dVth_dVb = 0.0;
    dVth_dVd = 0.0;
    dVth_dVg = 0.0;
    dVth_dT = 0.0;
    dVth0 = 0.0;
    dVth0_dVb = 0.0;
    dVth0_dVd = 0.0;
    dVth0_dVg = 0.0;
    dVth0_dT = 0.0;
    dVthSC = 0.0;
    dVthSC_dVb = 0.0;
    dVthSC_dVd = 0.0;
    dVthSC_dVg = 0.0;
    dVthSC_dT = 0.0;
    delta0 = 5.0e-3;
    Psi_a = 0.0;
    Psi_a_dVg = 0.0;
    Psi_a_dVb = 0.0;
    Psi_a_dVd = 0.0;
    Psi_a_dT = 0.0;
    Pb20a = 0.0;
    Pb20a_dVg = 0.0;
    Pb20a_dVb = 0.0;
    Pb20a_dVd = 0.0;
    Pb20a_dT = 0.0;
    Pb20b = 0.0;
    Pb20b_dVg = 0.0;
    Pb20b_dVb = 0.0;
    Pb20b_dVd = 0.0;
    Pb20b_dT = 0.0;
    dVthW = 0.0;
    dVthW_dVb = 0.0;
    dVthW_dVd = 0.0;
    dVthW_dVg = 0.0;
    // Alpha and related parameters
    Alpha = 0.0;
    Alpha_dVbs = 0.0;
    Alpha_dVds = 0.0;
    Alpha_dVgs = 0.0;
    Alpha_dT = 0.0;
    Achi = 0.0;
    Achi_dVbs = 0.0;
    Achi_dVds = 0.0;
    Achi_dVgs = 0.0;
    Achi_dT = 0.0;
    VgVt = 0.0;
    VgVt_dVbs = 0.0;
    VgVt_dVds = 0.0;
    VgVt_dVgs = 0.0;
    VgVt_dT = 0.0;
    Pslsat = 0.0;
    Vdsat = 0.0;
    VdsatS = 0.0;
    VdsatS_dVbs = 0.0;
    VdsatS_dVds = 0.0;
    VdsatS_dVgs = 0.0;
    Delta = 0.0;
    // Q_B and capacitances
    Qb = 0.0;
    Qb_dVbs = 0.0;
    Qb_dVds = 0.0;
    Qb_dVgs = 0.0;
    Qb_dT = 0.0;
    Qbu = 0.0;
    Qbu_dVbs = 0.0;
    Qbu_dVds = 0.0;
    Qbu_dVgs = 0.0;
    Qbu_dT = 0.0;
    // Q_I and capacitances
    Qi = 0.0;
    Qi_dVbs = 0.0;
    Qi_dVds = 0.0;
    Qi_dVgs = 0.0;
    Qi_dT = 0.0;
    Qiu = 0.0;
    Qiu_dVbs = 0.0;
    Qiu_dVds = 0.0;
    Qiu_dVgs = 0.0;
    Qiu_dT = 0.0;
    // Q_D and capacitances
    Qd = 0.0;
    Qd_dVbs = 0.0;
    Qd_dVds = 0.0;
    Qd_dVgs = 0.0;
    Qd_dT = 0.0;
    // channel current
    Ids = 0.0;
    Ids_dVbs = 0.0;
    Ids_dVds = 0.0;
    Ids_dVgs = 0.0;
    Ids_dT = 0.0;
    Ids_dRa = 0.0;
    Ids0 = 0.0;
    Ids0_dVbs = 0.0;
    Ids0_dVds = 0.0;
    Ids0_dVgs = 0.0;
    Ids0_dT = 0.0;
    // STI
    dVthSCSTI = 0.0;
    dVthSCSTI_dVg = 0.0;
    dVthSCSTI_dVd = 0.0;
    dVthSCSTI_dVb = 0.0;
    dVthSCSTI_dT = 0.0;
    Vgssti = 0.0;
    Vgssti_dVbs = 0.0;
    Vgssti_dVds = 0.0;
    Vgssti_dVgs = 0.0;
    Vgssti_dT = 0.0;
    costi0 = 0.0;
    costi1 = 0.0;
    costi1_dT = 0.0;
    costi3 = 0.0;
    costi3_dVb = 0.0;
    costi3_dVd = 0.0;
    costi3_dVg = 0.0;
    costi3_dT = 0.0;
    costi3_dVb_c3 = 0.0;
    costi3_dVd_c3 = 0.0;
    costi3_dVg_c3 = 0.0;
    costi3_dT_c3 = 0.0;
    costi4 = 0.0;
    costi4_dT = 0.0;
    costi5 = 0.0;
    costi5_dT = 0.0;
    costi6 = 0.0;
    costi6_dT = 0.0;
    costi7 = 0.0;
    costi7_dT = 0.0;
    Psasti = 0.0;
    Psasti_dVbs = 0.0;
    Psasti_dVds = 0.0;
    Psasti_dVgs = 0.0;
    Psasti_dT = 0.0;
    Psbsti = 0.0;
    Psbsti_dVbs = 0.0;
    Psbsti_dVds = 0.0;
    Psbsti_dVgs = 0.0;
    Psbsti_dT = 0.0;
    Psab = 0.0;
    Psab_dVbs = 0.0;
    Psab_dVds = 0.0;
    Psab_dVgs = 0.0;
    Psab_dT = 0.0;
    Psti = 0.0;
    Psti_dVbs = 0.0;
    Psti_dVds = 0.0;
    Psti_dVgs = 0.0;
    Psti_dT = 0.0;
    sq1sti = 0.0;
    sq1sti_dVbs = 0.0;
    sq1sti_dVds = 0.0;
    sq1sti_dVgs = 0.0;
    sq1sti_dT = 0.0;
    sq2sti = 0.0;
    sq2sti_dVbs = 0.0;
    sq2sti_dVds = 0.0;
    sq2sti_dVgs = 0.0;
    sq2sti_dT = 0.0;
    Qn0sti = 0.0;
    Qn0sti_dVbs = 0.0;
    Qn0sti_dVds = 0.0;
    Qn0sti_dVgs = 0.0;
    Qn0sti_dT = 0.0;
    Idssti = 0.0;
    Idssti_dVbs = 0.0;
    Idssti_dVds = 0.0;
    Idssti_dVgs = 0.0;
    Idssti_dT = 0.0;
    // constants
    beta = 0.0;
    beta_dT = 0.0;
    beta_inv = 0.0;
    beta_inv_dT = 0.0;
    beta2 = 0.0;
    Pb2 = 0.0;
    Pb2_dT = 0.0;
    Pb20 = 0.0;
    Pb2c = 0.0;
    Vfb = 0.0;
    c_eox = 0.0;
    Leff = 0.0;
    Weff = 0.0;
    WeffLD_nf = 0.0;
    Ldrift = 0.0;
    Ldrift0 = 0.0;
    q_Nsub = 0.0;
    // PART-1
    // Accumulation zone
    Psa = 0.0;
    Psa_dVbs = 0.0;
    Psa_dVds = 0.0;
    Psa_dVgs = 0.0;
    Psa_dT = 0.0;
    // CLM
    Psdl = 0.0;
    Psdl_dVbs = 0.0;
    Psdl_dVds = 0.0;
    Psdl_dVgs = 0.0;
    Psdl_dT = 0.0;
    Lred = 0.0;
    Lred_dVbs = 0.0;
    Lred_dVds = 0.0;
    Lred_dVgs = 0.0;
    Lred_dT = 0.0;
    Lch = 0.0;
    Lch_dVbs = 0.0;
    Lch_dVds = 0.0;
    Lch_dVgs = 0.0;
    Lch_dT = 0.0;
    Wd = 0.0;
    Wd_dVbs = 0.0;
    Wd_dVds = 0.0;
    Wd_dVgs = 0.0;
    Wd_dT = 0.0;
    Aclm = 0.0;
    // Pocket Implant
    Vthp = 0.0;
    Vthp_dVb = 0.0;
    Vthp_dVd = 0.0;
    Vthp_dVg = 0.0;
    Vthp_dT = 0.0;
    dVthLP = 0.0;
    dVthLP_dVb = 0.0;
    dVthLP_dVd = 0.0;
    dVthLP_dVg = 0.0;
    dVthLP_dT = 0.0;
    bs12 = 0.0;
    bs12_dVb = 0.0;
    bs12_dVd = 0.0;
    bs12_dVg = 0.0;
    Qbmm = 0.0;
    Qbmm_dVb = 0.0;
    Qbmm_dVd = 0.0;
    Qbmm_dVg = 0.0;
    dqb = 0.0;
    dqb_dVb = 0.0;
    dqb_dVg = 0.0;
    dqb_dVd = 0.0;
    Vdx = 0.0;
    Vdx_dVbs = 0.0;
    Vdx2 = 0.0;
    Vdx2_dVbs = 0.0;
    Pbsum = 0.0;
    Pbsum_dVb = 0.0;
    Pbsum_dVd = 0.0;
    Pbsum_dVg = 0.0;
    Pbsum_dT = 0.0;
    sqrt_Pbsum = 0.0;
    // Poly-Depletion Effect
    pol_b = 1.0;
    dPpg = 0.0;
    dPpg_dVb = 0.0;
    dPpg_dVd = 0.0;
    dPpg_dVg = 0.0;
    dPpg_dT = 0.0;
    // Quantum Effect
    Tox = 0.0;
    Tox_dVb = 0.0;
    Tox_dVd = 0.0;
    Tox_dVg = 0.0;
    dTox = 0.0;
    dTox_dVb = 0.0;
    dTox_dVd = 0.0;
    dTox_dVg = 0.0;
    Cox = 0.0;
    Cox_dVb = 0.0;
    Cox_dVd = 0.0;
    Cox_dVg = 0.0;
    Cox_inv = 0.0;
    Cox_inv_dVb = 0.0;
    Cox_inv_dVd = 0.0;
    Cox_inv_dVg = 0.0;
    Tox0 = 0.0;
    Cox0 = 0.0;
    Cox0_inv = 0.0;
    Vthq = 0.0;
    Vthq_dVb = 0.0;
    Vthq_dVd = 0.0;
    // Igate , Igidl , Igisl
    igate_dlt = 1.0e-2 / C_cm2m;
    gidlvds_dlt = 1.0e-5;
    gidla = 100.0;
    Psdlz = 0.0;
    Psdlz_dVbs = 0.0;
    Psdlz_dVds = 0.0;
    Psdlz_dVgs = 0.0;
    Psdlz_dT = 0.0;
    Egp12 = 0.0;
    Egp12_dT = 0.0;
    Egp32 = 0.0;
    Egp32_dT = 0.0;
    E1 = 0.0;
    E1_dVb = 0.0;
    E1_dVd = 0.0;
    E1_dVg = 0.0;
    E1_dT = 0.0;
    Etun = 0.0;
    Etun_dVbs = 0.0;
    Etun_dVds = 0.0;
    Etun_dVgs = 0.0;
    Etun_dT = 0.0;
    Vdsp = 0.0;
    Vdsp_dVd = 0.0;
    Egidl = 0.0;
    Egidl_dVb = 0.0;
    Egidl_dVd = 0.0;
    Egidl_dVg = 0.0;
    Egidl_dT = 0.0;
    Egisl = 0.0;
    Egisl_dVb = 0.0;
    Egisl_dVd = 0.0;
    Egisl_dVg = 0.0;
    Egisl_dT = 0.0;
    Igate = 0.0;
    Igate_dVbs = 0.0;
    Igate_dVds = 0.0;
    Igate_dVgs = 0.0;
    Igate_dT = 0.0;
    Igs = 0.0;
    Igs_dVbs = 0.0;
    Igs_dVds = 0.0;
    Igs_dVgs = 0.0;
    Igs_dT = 0.0;
    Igd = 0.0;
    Igd_dVbs = 0.0;
    Igd_dVds = 0.0;
    Igd_dVgs = 0.0;
    Igd_dT = 0.0;
    Igb = 0.0;
    Igb_dVbs = 0.0;
    Igb_dVds = 0.0;
    Igb_dVgs = 0.0;
    Igb_dT = 0.0;
    Igidl = 0.0;
    Igidl_dVbs = 0.0;
    Igidl_dVds = 0.0;
    Igidl_dVgs = 0.0;
    Igidl_dT = 0.0;
    Igisl = 0.0;
    Igisl_dVbs = 0.0;
    Igisl_dVds = 0.0;
    Igisl_dVgs = 0.0;
    Igisl_dT = 0.0;
    Vdb = 0.0;
    Vsb = 0.0;
    // connecting function
    FD2 = 0.0;
    FD2_dVbs = 0.0;
    FD2_dVds = 0.0;
    FD2_dVgs = 0.0;
    FD2_dT = 0.0;
    FMDVDS = 0.0;
    FMDVDS_dVbs = 0.0;
    FMDVDS_dVds = 0.0;
    FMDVDS_dVgs = 0.0;
    FMDVGS = 0.0;
    FMDVGS_dVgs = 0.0;
    FMDPG = 0.0;
    FMDPG_dVbs = 0.0;
    FMDPG_dVds = 0.0;
    FMDPG_dVgs = 0.0;

    cnst0 = 0.0;
    cnst0_dT = 0.0;
    cnst1 = 0.0;
    cnst1_dT = 0.0;
    cnstCoxi = 0.0;
    cnstCoxi_dVb = 0.0;
    cnstCoxi_dVd = 0.0;
    cnstCoxi_dVg = 0.0;
    cnstCoxi_dT = 0.0;
    fac1 = 0.0;
    fac1_dVbs = 0.0;
    fac1_dVds = 0.0;
    fac1_dVgs = 0.0;
    fac1_dT = 0.0;
    fac1p2 = 0.0;
    fac1p2_dT = 0.0;
    fs01 = 0.0;
    fs01_dVbs = 0.0;
    fs01_dVds = 0.0;
    fs01_dVgs = 0.0;
    fs01_dT = 0.0;
    fs01_dPs0 = 0.0;
    fs02 = 0.0;
    fs02_dVbs = 0.0;
    fs02_dVds = 0.0;
    fs02_dVgs = 0.0;
    fs02_dT = 0.0;
    fs02_dPs0 = 0.0;
    fsl1 = 0.0;
    fsl1_dVbs = 0.0;
    fsl1_dVds = 0.0;
    fsl1_dVgs = 0.0;
    fsl1_dT = 0.0;
    fsl1_dPsl = 0.0;
    fsl2 = 0.0;
    fsl2_dVbs = 0.0;
    fsl2_dVds = 0.0;
    fsl2_dVgs = 0.0;
    fsl2_dT = 0.0;
    fsl2_dPsl = 0.0;
    cfs1 = 0.0;
    cfs1_dT = 0.0;
    fb = 0.0;
    fb_dChi = 0.0;
    fi = 0.0;
    fi_dChi = 0.0;
    exp_Chi = 0.0;
    exp_Chi_dT = 0.0;
    exp_Rho = 0.0;
    exp_Rho_dT = 0.0;
    exp_bVbs = 0.0;
    exp_bVbs_dT = 0.0;
    exp_bVbsVds = 0.0;
    exp_bVbsVds_dT = 0.0;
    exp_bPs0 = 0.0;
    exp_bPs0_dT = 0.0;
    Fs0 = 0.0;
    Fs0_dPs0 = 0.0;
    Fsl = 0.0;
    Fsl_dPsl = 0.0;
    dPs0 = 0.0;
    dPsl = 0.0;
    Qn0 = 0.0;
    Qn0_dVbs = 0.0;
    Qn0_dVds = 0.0;
    Qn0_dVgs = 0.0;
    Qn0_dT = 0.0;
    Qb0 = 0.0;
    Qb0_dVb = 0.0;
    Qb0_dVd = 0.0;
    Qb0_dVg = 0.0;
    Qb0_dT = 0.0;
    Qbnm = 0.0;
    Qbnm_dVbs = 0.0;
    Qbnm_dVds = 0.0;
    Qbnm_dVgs = 0.0;
    Qbnm_dT = 0.0;
    DtPds = 0.0;
    DtPds_dVbs = 0.0;
    DtPds_dVds = 0.0;
    DtPds_dVgs = 0.0;
    DtPds_dT = 0.0;
    Qinm = 0.0;
    Qinm_dVbs = 0.0;
    Qinm_dVds = 0.0;
    Qinm_dVgs = 0.0;
    Qinm_dT = 0.0;
    Qidn = 0.0;
    Qidn_dVbs = 0.0;
    Qidn_dVds = 0.0;
    Qidn_dVgs = 0.0;
    Qidn_dT = 0.0;
    Qdnm = 0.0;
    Qdnm_dVbs = 0.0;
    Qdnm_dVds = 0.0;
    Qdnm_dVgs = 0.0;
    Qdnm_dT = 0.0;
    Qddn = 0.0;
    Qddn_dVbs = 0.0;
    Qddn_dVds = 0.0;
    Qddn_dVgs = 0.0;
    Qddn_dT = 0.0;
    Quot = 0.0;
    Qdrat = 0.5;
    Qdrat_dVbs = 0.0;
    Qdrat_dVds = 0.0;
    Qdrat_dVgs = 0.0;
    Qdrat_dT = 0.0;
    Idd = 0.0;
    Idd_dVbs = 0.0;
    Idd_dVds = 0.0;
    Idd_dVgs = 0.0;
    Idd_dT = 0.0;
    Fdd = 0.0;
    Fdd_dVbs = 0.0;
    Fdd_dVds = 0.0;
    Fdd_dVgs = 0.0;
    Fdd_dT = 0.0;
    Eeff = 0.0;
    Eeff_dVbs = 0.0;
    Eeff_dVds = 0.0;
    Eeff_dVgs = 0.0;
    Eeff_dT = 0.0;
    Rns = 0.0;
    Rns_dT = 0.0;
    Mu = 0.0;
    Mu_dVbs = 0.0;
    Mu_dVds = 0.0;
    Mu_dVgs = 0.0;
    Mu_dT = 0.0;
    Muun = 0.0;
    Muun_dVbs = 0.0;
    Muun_dVds = 0.0;
    Muun_dVgs = 0.0;
    Muun_dT = 0.0;
    Ey = 0.0;
    Ey_dVbs = 0.0;
    Ey_dVds = 0.0;
    Ey_dVgs = 0.0;
    Ey_dT = 0.0;
    Em = 0.0;
    Em_dVbs = 0.0;
    Em_dVds = 0.0;
    Em_dVgs = 0.0;
    Em_dT = 0.0;
    Vmax = 0.0;
    Vmax_dT = 0.0;
    Eta = 0.0;
    Eta_dVbs = 0.0;
    Eta_dVds = 0.0;
    Eta_dVgs = 0.0;
    Eta_dT = 0.0;
    Eta1 = 0.0;
    Eta1_dT = 0.0;
    Eta1p12 = 0.0;
    Eta1p12_dT = 0.0;
    Eta1p32 = 0.0;
    Eta1p32_dT = 0.0;
    Eta1p52 = 0.0;
    Eta1p52_dT = 0.0;
    Zeta12 = 0.0;
    Zeta12_dT = 0.0;
    Zeta32 = 0.0;
    Zeta32_dT = 0.0;
    Zeta52 = 0.0;
    Zeta52_dT = 0.0;
    F00 = 0.0;
    F00_dVbs = 0.0;
    F00_dVds = 0.0;
    F00_dVgs = 0.0;
    F00_dT = 0.0;
    F10 = 0.0;
    F10_dVbs = 0.0;
    F10_dVds = 0.0;
    F10_dVgs = 0.0;
    F10_dT = 0.0;
    F30 = 0.0;
    F30_dVbs = 0.0;
    F30_dVds = 0.0;
    F30_dVgs = 0.0;
    F30_dT = 0.0;
    F11 = 0.0;
    F11_dVbs = 0.0;
    F11_dVds = 0.0;
    F11_dVgs = 0.0;
    F11_dT = 0.0;
    Ps0_min = 0.0;
    Ps0_min_dT = 0.0;
    Acn = 0.0;
    Acn_dVbs = 0.0;
    Acn_dVds = 0.0;
    Acn_dVgs = 0.0;
    Acn_dT = 0.0;
    Acd = 0.0;
    Acd_dVbs = 0.0;
    Acd_dVds = 0.0;
    Acd_dVgs = 0.0;
    Acd_dT = 0.0;
    Ac1 = 0.0;
    Ac1_dVbs = 0.0;
    Ac1_dVds = 0.0;
    Ac1_dVgs = 0.0;
    Ac1_dT = 0.0;
    Ac2 = 0.0;
    Ac2_dVbs = 0.0;
    Ac2_dVds = 0.0;
    Ac2_dVgs = 0.0;
    Ac2_dT = 0.0;
    Ac3 = 0.0;
    Ac3_dVbs = 0.0;
    Ac3_dVds = 0.0;
    Ac3_dVgs = 0.0;
    Ac3_dT = 0.0;
    Ac4 = 0.0;
    Ac4_dVbs = 0.0;
    Ac4_dVds = 0.0;
    Ac4_dVgs = 0.0;
    Ac4_dT = 0.0;
    Ac31 = 0.0;
    Ac31_dVbs = 0.0;
    Ac31_dVds = 0.0;
    Ac31_dVgs = 0.0;
    Ac31_dT = 0.0;
    Ac41 = 0.0;
    Ac41_dT = 0.0;
    ninvd_dT = 0.0;
    // PART-2 (Isub)
    Isub = 0.0;
    Isub_dVbs = 0.0;
    Isub_dVds = 0.0;
    Isub_dVgs = 0.0;
    Isub_dT = 0.0;
    Isub_dVdse = 0.0;
    Psislsat = 0.0;
    Psislsat_dVb = 0.0;
    Psislsat_dVd = 0.0;
    Psislsat_dVg = 0.0;
    Psislsat_dT = 0.0;
    Psisubsat = 0.0;
    Psisubsat_dVb = 0.0;
    Psisubsat_dVd = 0.0;
    Psisubsat_dVg = 0.0;
    Psisubsat_dT = 0.0;
    Ifn = 0.0;
    Ifn_dVb = 0.0;
    Ifn_dVd = 0.0;
    Ifn_dVg = 0.0;
    Ifn_dT = 0.0;
    Eg12 = 0.0;
    Eg32 = 0.0;
    // PART-3 (overlap)
    // const double cov_dlt = 1.0e-1 ;
    // const double covvgmax = 5.0 ;
    cov_slp = 0.0;
    cov_mag = 0.0;
    Qgos = 0.0;
    Qgos_dVbs = 0.0;
    Qgos_dVds = 0.0;
    Qgos_dVgs = 0.0;
    Qgos_dT = 0.0;
    Qgod = 0.0;
    Qgod_dVbs = 0.0;
    Qgod_dVds = 0.0;
    Qgod_dVgs = 0.0;
    Qgod_dT = 0.0;
    Qgbo = 0.0;
    Qgbo_dVbs = 0.0;
    Qgbo_dVds = 0.0;
    Qgbo_dVgs = 0.0;
    Qgbo_dT = 0.0;
    Cgdo = 0.0;
    Cgso = 0.0;
    Cgbo_loc = 0.0;
    Qgso = 0.0;
    Qgso_dVbse = 0.0;
    Qgso_dVdse = 0.0;
    Qgso_dVgse = 0.0;
    Qgdo = 0.0;
    Qgdo_dVbse = 0.0;
    Qgdo_dVdse = 0.0;
    Qgdo_dVgse = 0.0;
    // fringe capacitance
    Qfd = 0.0;
    Cfd = 0.0;
    Qfs = 0.0;
    Cfs = 0.0;
    // Cqy
    Ec = 0.0;
    Ec_dVbs = 0.0;
    Ec_dVds = 0.0;
    Ec_dVgs = 0.0;
    Ec_dT = 0.0;
    Pslk = 0.0;
    Pslk_dVbs = 0.0;
    Pslk_dVds = 0.0;
    Pslk_dVgs = 0.0;
    Pslk_dT = 0.0;
    Qy = 0.0;
    Qy_dVbs = 0.0;
    Qy_dVds = 0.0;
    Qy_dVgs = 0.0;
    Qy_dT = 0.0;
    // PART-4 (junction diode)
    Ibs = 0.0;
    Gbs = 0.0;
    Gbse = 0.0;
    Ibs_dT = 0.0;
    Ibd = 0.0;
    Gbd = 0.0;
    Gbde = 0.0;
    Ibd_dT = 0.0;
    // double Nvtm =0.0 ;
    // junction capacitance
    Qbs = 0.0;
    Capbs = 0.0;
    Capbse = 0.0;
    Qbs_dT = 0.0;
    Qbd = 0.0;
    Capbd = 0.0;
    Capbde = 0.0;
    Qbd_dT = 0.0;
    czbd = 0.0;
    czbd_dT = 0.0;
    czbdsw = 0.0;
    czbdsw_dT = 0.0;
    czbdswg = 0.0;
    czbdswg_dT = 0.0;
    czbs = 0.0;
    czbs_dT = 0.0;
    czbssw = 0.0;
    czbssw_dT = 0.0;
    czbsswg = 0.0;
    czbsswg_dT = 0.0;
    arg = 0.0;
    sarg = 0.0;
    // PART-5 (NQS)
    tau = 0.0;
    tau_dVbs = 0.0;
    tau_dVds = 0.0;
    tau_dVgs = 0.0;
    tau_dT = 0.0;
    taub = 0.0;
    taub_dVbs = 0.0;
    taub_dVds = 0.0;
    taub_dVgs = 0.0;
    taub_dT = 0.0;
    // PART-6 (noise)
    // 1/f
    NFalp = 0.0;
    NFtrp = 0.0;
    Cit = 0.0;
    Nflic = 0.0;
    // thermal
    Eyd = 0.0;
    Mu_Ave = 0.0;
    Nthrml = 0.0;
    Mud_hoso = 0.0;
    // induced gate noise ( Part 0/3 )
    kusai00 = 0.0;
    kusaidd = 0.0;
    kusaiL = 0.0;
    kusai00L = 0.0;
    flg_ign = 0.0;
    sqrtkusaiL = 0.0;
    kusai_ig = 0.0;
    gds0_ign = 0.0;
    gds0_h2 = 0.0;
    GAMMA = 0.0;
    crl_f = 0.0;
    c_sqrt_15 = 3.872983346207417e0;
    // sqrt(15)
    Cox_small = 1.0e-6;
    c_16o135 = 1.185185185185185e-1;
    // 16/135
    Nign0 = 0.0;
    MuModA = 0.0;
    MuModB = 0.0;
    correct_w1 = 0.0;

    // usage of previously calculated values
    vtol_pprv = 1.01e-1;
    Vbsc_dif = 0.0;
    Vdsc_dif = 0.0;
    Vgsc_dif = 0.0;
    sum_vdif = 0.0;
    Vbsc_dif2 = 0.0;
    Vdsc_dif2 = 0.0;
    Vgsc_dif2 = 0.0;
    sum_vdif2 = 0.0;
    dVbs = 0.0;
    dVds = 0.0;
    dVgs = 0.0;

    // temporary vars. & derivatives
    TX = 0.0;
    TX_dVbs = 0.0;
    TX_dVds = 0.0;
    TX_dVgs = 0.0;
    TX_dT = 0.0;
    TY = 0.0;
    TY_dVbs = 0.0;
    TY_dVds = 0.0;
    TY_dVgs = 0.0;
    TY_dT = 0.0;
    T0 = 0.0;
    T0_dVb = 0.0;
    T0_dVd = 0.0;
    T0_dVg = 0.0;
    T0_dT = 0.0;
    T1 = 0.0;
    T1_dVb = 0.0;
    T1_dVd = 0.0;
    T1_dVg = 0.0;
    T1_dT = 0.0;
    T1_dVdse_eff = 0.0;
    T2 = 0.0;
    T2_dVb = 0.0;
    T2_dVd = 0.0;
    T2_dVg = 0.0;
    T2_dT = 0.0;
    T3 = 0.0;
    T3_dVb = 0.0;
    T3_dVd = 0.0;
    T3_dVg = 0.0;
    T3_dT = 0.0;
    T4 = 0.0;
    T4_dVb = 0.0;
    T4_dVd = 0.0;
    T4_dVg = 0.0;
    T4_dT = 0.0;
    T5 = 0.0;
    T5_dVb = 0.0;
    T5_dVd = 0.0;
    T5_dVg = 0.0;
    T5_dT = 0.0;
    T6 = 0.0;
    T6_dVb = 0.0;
    T6_dVd = 0.0;
    T6_dVg = 0.0;
    T6_dT = 0.0;
    T7 = 0.0;
    T7_dVb = 0.0;
    T7_dVd = 0.0;
    T7_dVg = 0.0;
    T7_dT = 0.0;
    T8 = 0.0;
    T8_dVb = 0.0;
    T8_dVd = 0.0;
    T8_dVg = 0.0;
    T8_dT = 0.0;
    T9 = 0.0;
    T9_dVb = 0.0;
    T9_dVd = 0.0;
    T9_dVg = 0.0;
    T9_dT = 0.0;
    T9_dVdse_eff = 0.0;
    T10 = 0.0;
    T10_dVb = 0.0;
    T10_dVd = 0.0;
    T10_dVg = 0.0;
    T10_dT = 0.0;
    T11 = 0.0;
    T11_dT = 0.0;
    T12 = 0.0;
    T12_dT = 0.0;
    T15 = 0.0;
    T16 = 0.0;
    T17 = 0.0;
    T2_dVdse = 0.0;
    T5_dVdse = 0.0;

    flg_zone = 0.0;
    Vfbsft = 0.0;
    Vfbsft_dVbs = 0.0;
    Vfbsft_dVds = 0.0;
    Vfbsft_dVgs = 0.0;
    Vfbsft_dT = 0.0;

    // Vdseff
    Vdseff = 0.0;
    Vdseff_dVbs = 0.0;
    Vdseff_dVds = 0.0;
    Vdseff_dVgs = 0.0;
    Vdseff_dT = 0.0;
    Vdsorg = 0.0;

    // D/S Overlap Charges: Qovd/Qovs
    CVDSOVER = 0.0;
    Qovdext = 0.0;
    Qovdext_dVbse = 0.0;
    Qovdext_dVdse = 0.0;
    Qovdext_dVgse = 0.0;
    Qovdext_dT = 0.0;
    Qovsext = 0.0;
    Qovsext_dVbse = 0.0;
    Qovsext_dVdse = 0.0;
    Qovsext_dVgse = 0.0;
    Qovsext_dT = 0.0;
    Qovd = 0.0;
    Qovd_dVbs = 0.0;
    Qovd_dVds = 0.0;
    Qovd_dVgs = 0.0;
    Qovd_dT = 0.0;
    Qovs = 0.0;
    Qovs_dVbs = 0.0;
    Qovs_dVds = 0.0;
    Qovs_dVgs = 0.0;
    Qovs_dT = 0.0;
    QbuLD = 0.0;
    QbuLD_dVbs = 0.0;
    QbuLD_dVds = 0.0;
    QbuLD_dVgs = 0.0;
    QbuLD_dT = 0.0;
    QbdLD = 0.0;
    QbdLD_dVbs = 0.0;
    QbdLD_dVds = 0.0;
    QbdLD_dVgs = 0.0;
    QbdLD_dT = 0.0;
    QbsLD = 0.0;
    QbsLD_dVbs = 0.0;
    QbsLD_dVds = 0.0;
    QbsLD_dVgs = 0.0;
    QbsLD_dT = 0.0;

    // Vgsz for SCE and PGD
    Vbsz2 = 0.0;
    Vbsz2_dVbs = 0.0;
    Vbsz2_dVds = 0.0;
    Vbsz2_dVgs = 0.0;
    dmpacc = 0.0;
    dmpacc_dVbs = 0.0;
    dmpacc_dVds = 0.0;
    dmpacc_dVgs = 0.0;

    // Multiplication factor * number of gate fingers
    Mfactor = here.m;

    // -----------------------------------------------------------*
    // * HiSIM-HV
    // *-----------------
    // bias-dependent Rd, Rs
    Rdrift = 0.0;
    Rdrift_dVbse = 0.0;
    Rdrift_dVdse = 0.0;
    Rdrift_dVgse = 0.0;
    Rdrift_dT = 0.0;
    Rsdrift = 0.0;
    Rsdrift_dVbse = 0.0;
    Rsdrift_dVdse = 0.0;
    Rsdrift_dVgse = 0.0;
    Rsdrift_dT = 0.0;
    Rd = 0.0;
    Rd_dVbse = 0.0;
    Rd_dVdse = 0.0;
    Rd_dVgse = 0.0;
    Rd_dT = 0.0;
    Rs = 0.0;
    Rs_dVbse = 0.0;
    Rs_dVdse = 0.0;
    Rs_dVgse = 0.0;
    Rs_dT = 0.0;
    Ra = 0.0;
    Ra_dVbse = 0.0;
    Ra_dVdse = 0.0;
    Ra_dVgse = 0.0;
    Ra_dVbs = 0.0;
    Ra_dVds = 0.0;
    Ra_dVgs = 0.0;
    Ra_dVdse_eff = 0.0;
    delta_rd = 10e-3 * C_cm2m;
    Ra_N = 20.0;
    // smoothing parameter for Ra
    Res_min = 1.0e-4;
    Rd0_dT = 0.0;
    Rs0_dT = 0.0;
    Rdvd_dT = 0.0;
    Rsvd_dT = 0.0;
    Vdse_eff = 0.0;
    Vdse_eff_dVbse = 0.0;
    Vdse_eff_dVdse = 0.0;
    Vdse_eff_dVgse = 0.0;
    Vdse_eff_dVbs = 0.0;
    Vdse_eff_dVds = 0.0;
    Vdse_eff_dVgs = 0.0;
    VdseModeNML = 0.0;
    VdseModeRVS = 0.0;
    Vbsegmt = 0.0;
    Vdsegmt = 0.0;
    Vgsegmt = 0.0;
    Vbserev = 0.0;
    Vdserev = 0.0;
    Vgserev = 0.0;

    // modified external biases for symmetry
    Vzadd_ext_dVd = 0.0;
    Vdserevz = 0.0;
    Vdserevz_dVd = 0.0;
    Vgserevz = 0.0;
    Vgserevz_dVd = 0.0;
    Vbserevz = 0.0;
    Vbserevz_dVd = 0.0;

    // Substrate Effect
    RDVSUB = model.rdvsub;
    RDVDSUB = model.rdvdsub;
    DDRIFT = model.ddrift;
    VBISUB = model.vbisub;
    NSUBSUB = modelMKS.nsubsub;
    Vsubsrev = 0.0;
    Wdep = 0.0;
    Wdep_dVdserev = 0.0;
    Wdep_dVsubsrev = 0.0;
    T1_dVdserev = 0.0;
    T1_dVsubsrev = 0.0;
    T6_dVdserev = 0.0;
    T6_dVsubsrev = 0.0;
    Rs_dVsubs = 0.0;
    Rd_dVsubs = 0.0;
    Rdrift_dVsubs = 0.0;
    Rsdrift_dVsubs = 0.0;

    // temperature-dependent variables for SHE model
    TTEMP = 0.0;
    TTEMP0 = 0.0;
    Tdiff0 = 0.0;
    Tdiff0_2 = 0.0;
    Tdiff = 0.0;
    Tdiff_2 = 0.0;
    Eg = 0.0;
    Eg_dT = 0.0;
    Nin = 0.0;
    Nin_dT = 0.0;
    js = 0.0;
    js_dT = 0.0;
    jssw = 0.0;
    jssw_dT = 0.0;
    js2 = 0.0;
    js2_dT = 0.0;
    jssw2 = 0.0;
    jssw2_dT = 0.0;
    // Qover 5/1 ckt-bias use
    Vgbgmt = 0.0;
    Vgbgmt_dVbs = 0.0;
    Vgbgmt_dVds = 0.0;
    Vgbgmt_dVgs = 0.0;
    Vxbgmt = 0.0;
    Vxbgmt_dVbs = 0.0;
    Vxbgmt_dVds = 0.0;
    Vxbgmt_dVgs = 0.0;
    Vxbgmtcl = 0.0;
    Vxbgmtcl_dVxbgmt = 0.0;
    Vxbgmtcl_dT = 0.0;

    ModeNML = 0.0;
    ModeRVS = 0.0;

    QsuLD = 0.0;
    QsuLD_dVbs = 0.0;
    QsuLD_dVds = 0.0;
    QsuLD_dVgs = 0.0;
    QsuLD_dT = 0.0;
    QiuLD = 0.0;
    QiuLD_dVbs = 0.0;
    QiuLD_dVds = 0.0;
    QiuLD_dVgs = 0.0;
    QiuLD_dT = 0.0;
    QidLD = 0.0;
    QidLD_dVbs = 0.0;
    QidLD_dVds = 0.0;
    QidLD_dVgs = 0.0;
    QidLD_dT = 0.0;
    QisLD = 0.0;
    QisLD_dVbs = 0.0;
    QisLD_dVds = 0.0;
    QisLD_dVgs = 0.0;
    QisLD_dT = 0.0;

    // Self heating
    mphn0_dT = 0.0;
    ps0ldinib_dT = 0.0;
    cnst0over_dT = 0.0;
    ps0ldinibs_dT = 0.0;
    cnst0overs_dT = 0.0;
    Temp_dif = 0.0;
    // for SCE
    ptovr_dT = 0.0;
    // IBPC
    IdsIBPC = 0.0;
    IdsIBPC_dVbs = 0.0;
    IdsIBPC_dVds = 0.0;
    IdsIBPC_dVgs = 0.0;
    IdsIBPC_dT = 0.0;

    // Qover
    flg_ovzone = 0.0;
    VgpLD = 0.0;
    VgpLD_dVgb = 0.0;
    VthLD = 0.0;
    Vgb_fb_LD = 0.0;
    Ac31_dVgb = 0.0;
    Ac31_dVxb = 0.0;
    Ac1_dVgb = 0.0;
    Ac1_dVxb = 0.0;
    Ac2_dVgb = 0.0;
    Ac2_dVxb = 0.0;
    Ac3_dVgb = 0.0;
    Ac3_dVxb = 0.0;
    Acn_dVgb = 0.0;
    Acn_dVxb = 0.0;
    Acd_dVgb = 0.0;
    Acd_dVxb = 0.0;
    Chi_dVgb = 0.0;
    Chi_dVxb = 0.0;
    Psa_dVgb = 0.0;
    Psa_dVxb = 0.0;
    QsuLD_dVgb = 0.0;
    QsuLD_dVxb = 0.0;
    QbuLD_dVgb = 0.0;
    QbuLD_dVxb = 0.0;
    fs02_dVgb = 0.0;
    fs02_dVxb = 0.0;
    TX_dVgb = 0.0;
    TX_dVxb = 0.0;
    TY_dVgb = 0.0;
    TY_dVxb = 0.0;
    Ps0LD = 0.0;
    Ps0LD_dVgb = 0.0;
    Ps0LD_dVxb = 0.0;
    Ps0LD_dT = 0.0;
    Ps0LD_dVds = 0.0;
    Pb2over = 0.0;
    Pb2over_dT = 0.0;

    flg_overgiven = 0.0;
    Coovlps = 0.0;
    Coovlpd = 0.0;
    Lovers = 0.0;
    Loverd = 0.0;
    Novers = 0.0;
    Noverd = 0.0;
    Nover_func = 0.0;
    ps0ldinib_func = 0.0;
    ps0ldinib_func_dT = 0.0;
    cnst0over_func = 0.0;
    cnst0over_func_dT = 0.0;
    cnst1over = 0.0;
    cnst1over_dT = 0.0;
    // Qover Analytical Model
    Ta = 9.3868e-3;
    Tb = -0.1047839;
    // double     T2_dVxb, T2_dVgb ;
    // double     T3_dVxb, T3_dVgb ;

    // X_dT for leakage currents & junction diodes
    isbd_dT = 0.0;
    isbs_dT = 0.0;
    isbd2_dT = 0.0;
    isbs2_dT = 0.0;
    vbdt_dT = 0.0;
    vbst_dT = 0.0;
    jd_expcd_dT = 0.0;
    jd_expcs_dT = 0.0;
    jd_nvtm_inv_dT = 0.0;
    exptemp_dT = 0.0;
    tcjbd = 0.0;
    tcjbs = 0.0;
    tcjbdsw = 0.0;
    tcjbssw = 0.0;
    tcjbdswg = 0.0;
    tcjbsswg = 0.0;

    // ================ Start of executable code.=================

    if here.mode == HiSIM_NORMAL_MODE {
        ModeNML = 1.0;
        ModeRVS = 0.0;
    } else {
        ModeNML = 0.0;
        ModeRVS = 1.0;
    }

    T1 = Vdse + Vgse + Vbse + Vds + Vgs + Vbs + vbd_jct + vbs_jct;
    if !(T1.is_finite()) {
        // C2RS printf: fprintf ( stderr , "*** warning(HiSIM): Unacceptable Bias(es).\n" )
        // C2RS printf: fprintf ( stderr , "----- bias information (HiSIM)\n" )
        // C2RS printf: fprintf ( stderr , "name: %s\n" , here.name )
        // C2RS printf: fprintf ( stderr , "states: %d\n" , here.states )
        // C2RS printf: fprintf ( stderr , "Vdse= %.3e Vgse=%.3e Vbse=%.3e\n" , Vdse , Vgse , Vbse )
        // C2RS printf: fprintf ( stderr , "Vdsi= %.3e Vgsi=%.3e Vbsi=%.3e\n" , Vds , Vgs , Vbs )
        // C2RS printf: fprintf ( stderr , "vbs_jct= %12.5e vbd_jct= %12.5e\n" , vbs_jct , vbd_jct )
        // C2RS printf: fprintf ( stderr , "vd= %.3e vs= %.3e vdp= %.3e vgp= %.3e vbp= %.3e vsp= %.3e\n" , xo[here.dNode] , xo[here.sNode] , xo[here.dNodePrime] , xo[here.gNodePrime] , xo[here.bNodePrime] , xo[here.sNodePrim
        // C2RS printf: fprintf ( stderr , "----- bias information (end)\n" )
        return Err(format!("{}: HiSIM_HV evaluation error", here.name_str()));
    }

    flg_info = model.info;
    flg_nqs = model.conqs;
    // -----------------------------------------------------------*
    // * Start of the routine. (label)
    // *-----------------
    // start_of_routine:
    //
    // -----------------------------------------------------------*
    // * Temperature dependent constants.
    // *-----------------
    if (here.tempNode as f64) > 0.0 && pParam.rth0 != 0.0 {
        // **********************************************************************
        //
        // HiSIM (Hiroshima University STARC IGFET Model)
        // Copyright (C) 2010 Hiroshima University & STARC
        //
        // MODEL NAME : HiSIM_HV
        // ( VERSION : 1  SUBVERSION : 2  REVISION : 1 )
        // Model Parameter VERSION : 1.21
        // FILE : hsmhvtemp_eval.h
        //
        // DATE : 2010.11.02
        //
        // released by
        // Hiroshima University &
        // Semiconductor Technology Academic Research Center (STARC)
        // **********************************************************************

        TTEMP = (ck.p.temp + CONSTCtoK);
        if truth(here.dtemp_Given) {
            TTEMP = TTEMP + here.dtemp;
        }
        TTEMP0 = TTEMP;
        // Self heating
        TTEMP = TTEMP + deltemp;
        Tdiff0 = TTEMP0 - model.ktnom;
        Tdiff0_2 = TTEMP0 * TTEMP0 - model.ktnom * model.ktnom;
        Tdiff = TTEMP - model.ktnom;
        Tdiff_2 = TTEMP * TTEMP - model.ktnom * model.ktnom;

        // Band gap
        T1 = TTEMP - model.ktnom;
        T2 = TTEMP * TTEMP - model.ktnom * model.ktnom;
        Eg = here.egtnom - pParam.bgtmp1 * T1 - pParam.bgtmp2 * T2;
        here.eg = Eg;
        here.sqrt_eg = sqrt(Eg);
        Eg_dT = -pParam.bgtmp1 - 2.0e0 * TTEMP * pParam.bgtmp2;

        T1 = 1.0 / TTEMP;
        T2 = 1.0 / model.ktnom;
        T3 = here.egtnom
            + model.egig
            + model.igtemp2 * (T1 - T2)
            + model.igtemp3 * (T1 * T1 - T2 * T2);
        here.egp12 = sqrt(T3);
        here.egp32 = T3 * here.egp12;

        // Inverse of the thermal voltage
        beta = C_QE / (C_KB * TTEMP);
        here.beta = beta;
        here.beta_inv = 1.0 / beta;
        here.beta2 = beta * beta;
        here.betatnom = C_QE / (C_KB * model.ktnom);
        beta_dT = -C_QE / (C_KB * TTEMP * TTEMP);
        beta_inv_dT = C_KB / C_QE;

        // Intrinsic carrier concentration
        Nin = C_Nin0
            * Fn_Pow(TTEMP / model.ktnom, 1.5e0)
            * exp(-Eg / 2.0e0 * beta + here.egtnom / 2.0e0 * here.betatnom);
        here.nin = Nin;
        Nin_dT = C_Nin0
            * exp(-Eg / 2.0e0 * beta + here.egtnom / 2.0e0 * here.betatnom)
            * 1.5e0
            * Fn_Pow(TTEMP / model.ktnom, 0.5e0)
            / model.ktnom
            + C_Nin0
                * Fn_Pow(TTEMP / model.ktnom, 1.5e0)
                * exp(-Eg / 2.0e0 * beta + here.egtnom / 2.0e0 * here.betatnom)
                * (-Eg / 2.0e0 * beta_dT - beta / 2.0e0 * Eg_dT);

        // Phonon Scattering (temperature-dependent part)
        T1 = Fn_Pow(TTEMP / model.ktnom, pParam.muetmp);
        here.mphn0 = T1 / here.mueph;
        here.mphn1 = here.mphn0 * model.mueph0;
        T1_dT = pParam.muetmp * Fn_Pow(TTEMP / model.ktnom, pParam.muetmp - 1.0) / model.ktnom;
        mphn0_dT = T1_dT / here.mueph;

        // Pocket Overlap (temperature-dependent part)
        here.ptovr = here.ptovr0 / beta;
        ptovr_dT = here.ptovr0 * beta_inv_dT;

        // Velocity Temperature Dependence
        T1 = TTEMP / model.ktnom;
        T3 = TTEMP0 - model.ktnom;
        T4 = TTEMP0 * TTEMP0 - model.ktnom * model.ktnom;
        T0 = 1.8 + 0.4 * T1 + 0.1 * T1 * T1 - pParam.vtmp * (1.0 - T1);
        if model.cotemp != 2.0 {
            // without deltemp (COTEMP=0,1,3)
            here.vmax =
                here.vmax0 * pParam.vmax / T0 * (1.0 + model.vmaxt1 * T3 + model.vmaxt2 * T4);
            Vmax_dT = -here.vmax0 * pParam.vmax / (T0 * T0)
                * (1.0 + model.vmaxt1 * T3 + model.vmaxt2 * T4)
                * 1.0
                / model.ktnom
                * (0.4 + 0.2 * T1 + pParam.vtmp);
        } else {
            // with deltemp (COTEMP=2)
            here.vmax = here.vmax0 * pParam.vmax / T0
                * (1.0 + model.vmaxt1 * Tdiff + model.vmaxt2 * Tdiff_2);
            // under development
            Vmax_dT = here.vmax0 * pParam.vmax / (T0 * T0)
                * ((model.vmaxt1 + 2.0 * TTEMP * model.vmaxt2) * T0
                    - (1.0 + model.vmaxt1 * Tdiff + model.vmaxt2 * Tdiff_2) * 1.0 / model.ktnom
                        * (0.4 + 0.2 * T1 + pParam.vtmp));
        }
        if model.cotemp != 2.0 {
            // without deltemp (COTEMP=0,1,3)
            here.ninvd = here.ninvd0 * (1.0 + model.ninvdt1 * T3 + model.ninvdt2 * T4);
            ninvd_dT = 0.0;
        } else {
            // with deltemp (COTEMP=2)
            // under development
            here.ninvd = here.ninvd0 * (1.0 + model.ninvdt1 * Tdiff + model.ninvdt2 * Tdiff_2);
            ninvd_dT = here.ninvd0 * (model.ninvdt1 + 2.0 * TTEMP * model.ninvdt2);
        }
        // Temperature Dependence of RTH0
        pParam.rth = (pParam.rth0 + model.rthtemp1 * T3 + model.rthtemp2 * T4) * here.rthtemp0;

        // Temperature Dependence of POWRAT
        T2 = pParam.powrat + model.prattemp1 * T3 + model.prattemp2 * T4;
        (T2, T0) = Fn_SL(T2, 0.0, 0.05);
        (here.powratio, T0) = Fn_SU(T2, 1.0, 0.05);

        // 2 phi_B (temperature-dependent)
        // @temp, with pocket
        here.pb2 = 2.0e0 / beta * log(here.nsub / Nin);
        Pb2_dT = -(here.pb2 * beta_dT + 2.0e0 / Nin * Nin_dT) / beta;

        // Depletion Width
        T1 = 2.0e0 * C_ESI / C_QE;
        here.wdpl = sqrt(T1 / here.nsub);
        here.wdplp = sqrt(T1 / (pParam.nsubp));

        // Coefficient of the F function for bulk charge
        here.cnst0 = sqrt(2.0 * C_ESI * C_QE * here.nsub / beta);

        // cnst1: n_{p0} / p_{p0}
        T1 = Nin / here.nsub;
        here.cnst1 = T1 * T1;
        cnst0_dT = 0.5e0 / here.cnst0 * 2.0 * C_ESI * C_QE * here.nsub * beta_inv_dT;
        cnst1_dT = 2.0e0 * Nin * Nin_dT / here.nsub / here.nsub;

        if pParam.nover != 0.0 {
            here.cnst0over = here.cnst0 * sqrt(pParam.nover / here.nsub);
            cnst0over_dT = cnst0_dT * sqrt(pParam.nover / here.nsub);
            // ps0ldinib : Ps0_iniB for Ps0LD
            T1 = here.cnst0over * model.tox / here.cecox;
            T2 = pParam.nover / Nin;
            here.ps0ldinib = T2 * T2 / (T1 * T1);
            T1_dT = cnst0over_dT * model.tox / here.cecox;
            T2_dT = -Nin_dT * T2 / Nin;
            ps0ldinib_dT = 2.0 * here.ps0ldinib * (T2_dT * T1 - T2 * T1_dT) / (T1 * T2);
        }
        if pParam.novers != 0.0 {
            here.cnst0overs = here.cnst0 * sqrt(pParam.novers / here.nsub);
            cnst0overs_dT = cnst0_dT * sqrt(pParam.novers / here.nsub);
            // ps0ldinib : Ps0_iniB for Ps0LD
            T1 = here.cnst0overs * model.tox / here.cecox;
            T2 = pParam.novers / Nin;
            here.ps0ldinibs = T2 * T2 / (T1 * T1);
            T1_dT = cnst0overs_dT * model.tox / here.cecox;
            T2_dT = -Nin_dT * T2 / Nin;
            ps0ldinibs_dT = 2.0 * here.ps0ldinibs * (T2_dT * T1 - T2 * T1_dT) / (T1 * T2);
        }

        // temperature-dependent resistance model
        T3 = model.ktnom;
        T1 = TTEMP0 - T3;
        T4 = TTEMP0 * TTEMP0 - T3 * T3;
        // drain side
        if pParam.rd > 0.0 {
            T2 = here.rdtemp0
                * (here.ldrift1 * pParam.rdslp1 * C_m2um + pParam.rdict1)
                * (here.ldrift2 * model.rdslp2 * C_m2um + model.rdict2);

            if model.cotemp == 1.0 {
                // without deltemp (COTEMP=1)
                here.rd = (pParam.rd + T1 * modelMKS.rdtemp1 + modelMKS.rdtemp2 * T4) * T2;
                (here.rd, T0) = Fn_SL(here.rd, C_rdtemp_min * pParam.rd, C_rdtemp_dlt * pParam.rd);
                Rd0_dT = 0.0;
            } else {
                // with deltemp (COTEMP=0,2,3)
                here.rd = (pParam.rd + modelMKS.rdtemp1 * Tdiff + modelMKS.rdtemp2 * Tdiff_2) * T2;
                (here.rd, T0) = Fn_SL(here.rd, C_rdtemp_min * pParam.rd, C_rdtemp_dlt * pParam.rd);
                Rd0_dT = (modelMKS.rdtemp1 + 2.0 * TTEMP * modelMKS.rdtemp2) * T2 * T0;
            }
        } else {
            here.rd = 0.0;
        }
        // source side (asymmetric case)
        if pParam.rs > 0.0 {
            T2 = here.rdtemp0
                * (here.ldrift1s * pParam.rdslp1 * C_m2um + pParam.rdict1)
                * (here.ldrift2s * model.rdslp2 * C_m2um + model.rdict2);
            if model.cotemp == 1.0 {
                // without deltemp (COTEMP=1)
                here.rs = (pParam.rs + T1 * modelMKS.rdtemp1 + modelMKS.rdtemp2 * T4) * T2;
                (here.rs, T0) = Fn_SL(here.rs, C_rdtemp_min * pParam.rs, C_rdtemp_dlt * pParam.rs);
                Rs0_dT = 0.0;
            } else {
                // with deltemp (COTEMP=0,2,3)
                here.rs = (pParam.rs + modelMKS.rdtemp1 * Tdiff + modelMKS.rdtemp2 * Tdiff_2) * T2;
                (here.rs, T0) = Fn_SL(here.rs, C_rdtemp_min * pParam.rs, C_rdtemp_dlt * pParam.rs);
                Rs0_dT = (modelMKS.rdtemp1 + 2.0 * TTEMP * modelMKS.rdtemp2) * T2 * T0;
            }
        } else {
            here.rs = 0.0;
        }
        if pParam.rdvd > 0.0 {
            T4 = here.rdvdtemp0
                * (here.ldrift1 * pParam.rdslp1 * C_m2um + pParam.rdict1)
                * (here.ldrift2 * model.rdslp2 * C_m2um + model.rdict2);

            T1 = (1.0 - pParam.rdov13) * here.loverld * C_m2um;
            T0 = -model.rdov11 / (model.rdov12 + small);
            T3 = (T0 * here.loverld * C_m2um + 1.0 + model.rdov11);
            (T5, T6) = Fn_SL(T3 * T4, T4, 10.0e-3);
            (T7, T6) = Fn_SU(T5, T4 * (model.rdov11 + 1.0), 50.0e-6);
            (T2, T6) = Fn_SL(T7 + T1 * T4, 0.0, 50.0e-6);

            T3 = model.ktnom;
            T1 = TTEMP0 - T3;
            if model.cotemp == 0.0 || model.cotemp == 1.0 {
                // without deltemp (COTEMP=0,1)
                here.rdvd = (pParam.rdvd
                    + T1 * modelMKS.rdvdtemp1
                    + modelMKS.rdvdtemp2 * (TTEMP0 * TTEMP0 - T3 * T3))
                    * T2;
                (here.rdvd, T0) = Fn_SL(
                    here.rdvd,
                    C_rdtemp_min * pParam.rdvd,
                    C_rdtemp_dlt * pParam.rdvd,
                );
                Rdvd_dT = 0.0;
            } else {
                // with deltemp (COTEMP=2,3)
                here.rdvd =
                    (pParam.rdvd + modelMKS.rdvdtemp1 * Tdiff + modelMKS.rdvdtemp2 * Tdiff_2) * T2;
                (here.rdvd, T0) = Fn_SL(
                    here.rdvd,
                    C_rdtemp_min * pParam.rdvd,
                    C_rdtemp_dlt * pParam.rdvd,
                );
                Rdvd_dT = (modelMKS.rdvdtemp1 + 2.0 * TTEMP * modelMKS.rdvdtemp2) * T2 * T0;
            }

            T4 = here.rdvdtemp0
                * (here.ldrift1s * pParam.rdslp1 * C_m2um + pParam.rdict1)
                * (here.ldrift2s * model.rdslp2 * C_m2um + model.rdict2);

            T1 = (1.0 - pParam.rdov13) * here.lovers * C_m2um;
            T0 = -model.rdov11 / (model.rdov12 + small);
            T3 = (T0 * here.lovers * C_m2um + 1.0 + model.rdov11);
            (T5, T6) = Fn_SL(T3 * T4, T4, 10.0e-3);
            (T7, T6) = Fn_SU(T5, T4 * (model.rdov11 + 1.0), 50.0e-6);
            (T2, T6) = Fn_SL(T7 + T1 * T4, 0.0, 50.0e-6);

            T3 = model.ktnom;
            T1 = TTEMP0 - T3;
            if model.cotemp == 0.0 || model.cotemp == 1.0 {
                // without deltemp (COTEMP=0,1)
                here.rsvd = (pParam.rdvd
                    + T1 * modelMKS.rdvdtemp1
                    + modelMKS.rdvdtemp2 * (TTEMP0 * TTEMP0 - T3 * T3))
                    * T2;
                (here.rsvd, T0) = Fn_SL(
                    here.rsvd,
                    C_rdtemp_min * pParam.rdvd,
                    C_rdtemp_dlt * pParam.rdvd,
                );
                Rsvd_dT = 0.0;
            } else {
                // with deltemp (COTEMP=2,3)
                here.rsvd =
                    (pParam.rdvd + modelMKS.rdvdtemp1 * Tdiff + modelMKS.rdvdtemp2 * Tdiff_2) * T2;
                (here.rsvd, T0) = Fn_SL(
                    here.rsvd,
                    C_rdtemp_min * pParam.rdvd,
                    C_rdtemp_dlt * pParam.rdvd,
                );
                Rsvd_dT = (modelMKS.rdvdtemp1 + 2.0 * TTEMP * modelMKS.rdvdtemp2) * T2 * T0;
            }
        } else {
            here.rdvd = 0.0;
            here.rsvd = 0.0;
        }

        // for substrate-source/drain junction diode.
        js = pParam.js0
            * exp(
                (here.egtnom * here.betatnom - Eg * beta + model.xti * log(TTEMP / model.ktnom))
                    / pParam.nj,
            );
        jssw = pParam.js0sw
            * exp(
                (here.egtnom * here.betatnom - Eg * beta + model.xti * log(TTEMP / model.ktnom))
                    / model.njsw,
            );

        js2 = pParam.js0
            * exp((here.egtnom * here.betatnom - Eg * beta
                + model.xti2 * log(TTEMP / model.ktnom))
                / pParam.nj);
        jssw2 = pParam.js0sw
            * exp((here.egtnom * here.betatnom - Eg * beta
                + model.xti2 * log(TTEMP / model.ktnom))
                / model.njsw);
        T0 = -Eg * beta_dT - Eg_dT * beta;
        // Self heating
        T1 = T0 + model.xti / TTEMP;
        // Self heating
        T2 = T0 + model.xti2 / TTEMP;
        // Self heating

        js_dT = js * T1 / pParam.nj;
        // Self heating
        jssw_dT = jssw * T1 / model.njsw;
        // Self heating
        js2_dT = js2 * T2 / pParam.nj;
        // Self heating
        jssw2_dT = jssw2 * T2 / model.njsw;
        // Self heating
        here.isbd = here.ad * js + here.pd * jssw;
        here.isbd2 = here.ad * js2 + here.pd * jssw2;
        here.isbs = here.r#as * js + here.ps * jssw;
        here.isbs2 = here.r#as * js2 + here.ps * jssw2;

        isbd_dT = here.ad * js_dT + here.pd * jssw_dT;
        // Self heating
        isbd2_dT = here.ad * js2_dT + here.pd * jssw2_dT;
        // Self heating
        isbs_dT = here.r#as * js_dT + here.ps * jssw_dT;
        // Self heating
        isbs2_dT = here.r#as * js2_dT + here.ps * jssw2_dT;
        // Self heating

        T1 = TTEMP / model.ktnom;
        T0 = T1 * T1;
        T2 = here.isbd + small;
        T3 = here.isbs + small;
        T1_dT = 1.0 / model.ktnom;
        // Self heating
        T0_dT = 2.0 * T1 * T1_dT;
        // Self heating
        T2_dT = isbd_dT;
        // Self heating
        T3_dT = isbs_dT;
        // Self heating

        here.vbdt = pParam.nj / beta * log(pParam.vdiffj * T0 / T2 + 1.0);
        here.vbst = pParam.nj / beta * log(pParam.vdiffj * T0 / T3 + 1.0);

        here.exptemp = exp((T1 - 1.0) * model.ctemp);

        vbdt_dT = -beta_dT / beta * here.vbdt
            + pParam.nj / beta * pParam.vdiffj / (pParam.vdiffj * T0 / T2 + 1.0)
                * (T0_dT / T2 - T0 / T2 / T2 * T2_dT);
        // Self heating
        vbst_dT = -beta_dT / beta * here.vbst
            + pParam.nj / beta * pParam.vdiffj / (pParam.vdiffj * T0 / T3 + 1.0)
                * (T0_dT / T3 - T0 / T3 / T3 * T3_dT);
        // Self heating

        here.jd_nvtm_inv = 1.0 / (pParam.nj / beta);
        here.jd_expcd = exp(here.vbdt * here.jd_nvtm_inv);
        here.jd_expcs = exp(here.vbst * here.jd_nvtm_inv);

        exptemp_dT = model.ctemp / model.ktnom * here.exptemp;
        // Self heating
        jd_nvtm_inv_dT = beta_dT / pParam.nj;
        // Self heating
        jd_expcd_dT = here.jd_expcd * (vbdt_dT * here.jd_nvtm_inv + here.vbdt * jd_nvtm_inv_dT);
        // Self heating
        jd_expcs_dT = here.jd_expcs * (vbst_dT * here.jd_nvtm_inv + here.vbst * jd_nvtm_inv_dT);
        // Self heating

        // costi0 and costi1 for STI transistor model (temperature-dependent part)
        here.costi0 = here.costi00 * sqrt(here.beta_inv);
        here.costi0_p2 = here.costi0 * here.costi0;
        here.costi1 = here.nin * here.nin * here.nsti_p2;

        // end of HSMHVtemp_eval.h
    } else {
        beta = here.beta;
        TTEMP = (ck.p.temp + CONSTCtoK);
        if truth(here.dtemp_Given) {
            TTEMP = TTEMP + here.dtemp;
        }
        Eg_dT = 0.0;
        beta_dT = 0.0;
        beta_inv_dT = 0.0;
        mphn0_dT = 0.0;
        ptovr_dT = 0.0;
        Vmax_dT = 0.0;
        Pb2_dT = 0.0;
        cnst0_dT = 0.0;
        cnst1_dT = 0.0;
    }

    // Inverse of the thermal voltage
    beta_inv = here.beta_inv;
    beta2 = here.beta2;

    // Bandgap
    Egp12 = here.egp12;
    Egp32 = here.egp32;

    // Metallurgical channel geometry
    Leff = here.leff;
    Weff = here.weff;
    WeffLD_nf = here.weff_ld * here.nf;

    Ldrift0 = here.ldrift1 + here.ldrift2;
    Ldrift = if truth(model.coldrift) {
        Ldrift0
    } else {
        Ldrift0 + here.loverld
    };

    // Flat band voltage
    Vfb = pParam.vfbc;

    // Surface impurity profile
    q_Nsub = here.qnsub;
    // Velocity Temperature Dependence
    Vmax = here.vmax;
    // 2 phi_B
    Pb2 = here.pb2;
    Pb20 = here.pb20;
    Pb2c = here.pb2c;

    // Coefficient of the F function for bulk charge
    cnst0 = here.cnst0;

    // cnst1: n_{p0} / p_{p0}
    cnst1 = here.cnst1;

    // c_eox: Permitivity in ox
    c_eox = here.cecox;

    // Tox and Cox without QME
    Tox0 = model.tox;
    Cox0 = c_eox / Tox0;
    Cox0_inv = 1.0 / Cox0;

    // ---------------------------------------------------*
    // * Determine clamping limits for too large Vbs (internal).
    // *-----------------

    if Pb2 - model.vzadd0 < Vbs_max {
        Vbs_max = Pb2 - model.vzadd0;
    }
    if Pb20 - model.vzadd0 < Vbs_max {
        Vbs_max = Pb20 - model.vzadd0;
        Vbs_max_dT = 0.0;
    }
    if Pb2c - model.vzadd0 < Vbs_max {
        Vbs_max = Pb2c - model.vzadd0;
        Vbs_max_dT = 0.0;
    }

    if Vbs_bnd > Vbs_max * 0.5 {
        Vbs_bnd = 0.5 * Vbs_max;
        Vbs_bnd_dT = 0.5 * Vbs_max_dT;
    }

    if here.rs > 0.0 || here.rd > 0.0 {
        if model.corsrd == 1.0 {
            flg_rsrd = 1.0;
        }
        if model.corsrd == 2.0 {
            flg_rsrd = 2.0;
        }
        if model.corsrd == 3.0 {
            flg_rsrd = 3.0;
        }
    }

    // ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
    // * PART-1: Basic device characteristics.
    // *+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
    // +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++*
    // * Prepare for potential initial guesses using previous values
    // *++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++

    flg_pprv = 0.0;

    if here.called >= 1.0 {
        Vbsc_dif = Vbs - here.vbsc_prv;
        Vdsc_dif = Vds - here.vdsc_prv;
        Vgsc_dif = Vgs - here.vgsc_prv;

        sum_vdif = fabs(Vbsc_dif) + fabs(Vdsc_dif) + fabs(Vgsc_dif);

        if model.copprv >= 1.0 && sum_vdif <= vtol_pprv && here.mode * here.mode_prv > 0.0 {
            flg_pprv = 1.0;
        }

        if here.called >= 2.0 && flg_pprv == 1.0 {
            Vbsc_dif2 = here.vbsc_prv - here.vbsc_prv2;
            Vdsc_dif2 = here.vdsc_prv - here.vdsc_prv2;
            Vgsc_dif2 = here.vgsc_prv - here.vgsc_prv2;
            sum_vdif2 = fabs(Vbsc_dif2) + fabs(Vdsc_dif2) + fabs(Vgsc_dif2);
            if epsm10 < sum_vdif2 && sum_vdif2 <= vtol_pprv && here.mode_prv * here.mode_prv2 > 0.0
            {
                flg_pprv = 2.0;
            }
        }
        Temp_dif = TTEMP - here.temp_prv;
    } else {
        Vbsc_dif = 0.0;
        Vdsc_dif = 0.0;
        Vgsc_dif = 0.0;
        sum_vdif = 0.0;
        Vbsc_dif2 = 0.0;
        Vdsc_dif2 = 0.0;
        Vgsc_dif2 = 0.0;
        sum_vdif2 = 0.0;
        flg_pprv = 0.0;
        Temp_dif = 0.0;
    }

    dVbs = Vbsc_dif;
    dVds = Vdsc_dif;
    dVgs = Vgsc_dif;

    if flg_pprv >= 1.0 {
        Ps0 = here.ps0_prv;
        Ps0_dVbs = here.ps0_dvbs_prv;
        Ps0_dVds = here.ps0_dvds_prv;
        Ps0_dVgs = here.ps0_dvgs_prv;
        Pds = here.pds_prv;
        Pds_dVbs = here.pds_dvbs_prv;
        Pds_dVds = here.pds_dvds_prv;
        Pds_dVgs = here.pds_dvgs_prv;
    }

    if flg_rsrd == 1.0 || flg_rsrd == 3.0 {
        // ----------------------------------------------------------*
        // * Considering these special cases:
        // * ( here->HSMHV_mode == HiSIM_NORMAL_MODE  && Vdse < 0.0 )
        // * ( here->HSMHV_mode == HiSIM_REVERSE_MODE && Vdse < 0.0 )
        // *----------------------------------------------------------
        Vdsegmt = here.mode * Vdse;
        // geometrical outer bias
        Vgsegmt = Vgse - ModeRVS * Vdse;
        // geometrical outer bias
        Vbsegmt = Vbse - ModeRVS * Vdse;
        // geometrical outer bias
        if Vdsegmt >= 0.0 {
            // vdse normal mode
            VdseModeNML = 1.0;
            VdseModeRVS = 0.0;
            Vdserev = Vdsegmt;
            Vgserev = Vgsegmt;
            Vbserev = Vbsegmt;
            Vsubsrev = Vsubs;
        } else {
            // vdse reverse mode
            VdseModeNML = 0.0;
            VdseModeRVS = 1.0;
            Vdserev = -Vdsegmt;
            Vgserev = Vgsegmt - Vdsegmt;
            Vbserev = Vbsegmt - Vdsegmt;
            Vsubsrev = Vsubs - Vdsegmt;
        }

        if here.rdvd > 0.0
            || here.rsvd > 0.0
            || pParam.rdvg11 > 0.0
            || pParam.rdvb > 0.0
            || here.sub_given
        {
            // -----------------------------------------------------------*
            // * Vxserevz: Modified bias introduced to realize symmetry at Vds=0.
            // *-----------------
            (Vzadd, T2) = Fn_SymAdd(Vdserev / 2.0, model.vzadd0);
            Vzadd_ext_dVd = T2 / 2.0;
            if Vzadd < ps_conv {
                Vzadd = 0.0;
                Vzadd_ext_dVd = 0.0;
            }
            Vdserevz = Vdserev + 2.0 * Vzadd;
            Vdserevz_dVd = 1.0 + 2.0 * Vzadd_ext_dVd;
            Vgserevz = Vgserev + Vzadd;
            Vgserevz_dVd = Vzadd_ext_dVd;
            Vbserevz = Vbserev + Vzadd;
            Vbserevz_dVd = Vzadd_ext_dVd;

            // bias-dependent Rdrift for HVMOS/LDMOS

            if model.cosym == 1.0 || VdseModeNML == 1.0 {
                // HVMOS or normal mode LDMOS:
                // ... Vdse dependence
                T1 = VdseModeNML * here.rd + VdseModeRVS * here.rs;
                T1_dT = VdseModeNML * Rd0_dT + VdseModeRVS * Rs0_dT;
                T0 = VdseModeNML * here.rdvd + VdseModeRVS * here.rsvd;
                T0_dT = VdseModeNML * Rdvd_dT + VdseModeRVS * Rsvd_dT;
                T4 = T1 + T0 * Vdserevz;
                T4_dVd = T0 * Vdserevz_dVd;
                T4_dT = T1_dT + T0_dT * Vdserevz;

                // ... Vgse dependence
                T10 = model.rdvg12 + small;
                T1 = T4 * (1.0 + pParam.rdvg11 * (1.0 - Vgserevz / T10));
                T1_dVd = T4_dVd * (1.0 + pParam.rdvg11 * (1.0 - Vgserevz / T10))
                    + T4 * pParam.rdvg11 * (-Vgserevz_dVd / T10);
                T1_dVg = T4 * pParam.rdvg11 * (-1.0) / T10;
                T1_dT = T4_dT * (1.0 + pParam.rdvg11 * (1.0 - Vgserevz / T10));
                (T2, T0, T5) = Fn_SL2(T1, T4, rdsl2_dlt);
                T2_dVd = T0 * T1_dVd + T5 * T4_dVd;
                T2_dVg = T0 * T1_dVg;
                T2_dT = T0 * T1_dT + T5 * T4_dT;

                T3 = T4 * (1.0 + pParam.rdvg11);
                T3_dVd = T4_dVd * (1.0 + pParam.rdvg11);
                T3_dT = T4_dT * (1.0 + pParam.rdvg11);
                (Rdrift, T0, T5) = Fn_SU2(T2, T3, rdsu2_dlt);
                Rdrift_dVdse = T0 * T2_dVd + T5 * T3_dVd;
                Rdrift_dVgse = T0 * T2_dVg;
                Rdrift_dT = T0 * T2_dT + T5 * T3_dT;

                // ... Vbse dependence
                T1 = 1.0 - pParam.rdvb * Vbserevz;
                T1_dVb = -pParam.rdvb;
                T1_dVd = -pParam.rdvb * Vbserevz_dVd;
                (T3, T4) = Fn_SZ(T1, rdsz_dlt);
                T3_dVb = T4 * T1_dVb;
                T3_dVd = T4 * T1_dVd;
                T0 = Rdrift;
                Rdrift = Rdrift * T3;
                Rdrift_dVdse = Rdrift_dVdse * T3 + T0 * T3_dVd;
                Rdrift_dVgse = Rdrift_dVgse * T3;
                Rdrift_dVbse = T0 * T3_dVb;
                Rdrift_dT = Rdrift_dT * T3;
            } else {
                // reverse mode LDMOS:
                Rdrift = here.rs;
                Rdrift_dVdse = 0.0;
                Rdrift_dVgse = 0.0;
                Rdrift_dVbse = 0.0;
                Rdrift_dT = Rs0_dT;
            }
            // Rsdrift
            T4 = (VdseModeNML * here.rs + VdseModeRVS * here.rd);
            T4_dT = VdseModeNML * Rs0_dT + VdseModeRVS * Rd0_dT;
            T4_dVd = 0.0;

            if model.cosym == 1.0 || VdseModeRVS == 1.0 {
                // HVMOS or reverse mode LDMOS:
                // ... Vdse dependence
                T0 = VdseModeNML * here.rsvd + VdseModeRVS * here.rdvd;
                T0_dT = VdseModeNML * Rsvd_dT + VdseModeRVS * Rdvd_dT;
                // if ( model->HSMHV_cosym == 2 ) { /\* latest case with bugfix: *\/
                // T4     = T4 + T0 * Vdserevz ;
                // T4_dVd =      T0 * Vdserevz_dVd ;
                // T4_dT  = T4_dT + T0_dT * Vdserevz ;
                // } else { /\* HiSIM_HV 1.1.1 compatible case *\/
                T4 = T4 + T0 * (2.0 * model.vzadd0);
                // 2.0 * Fn_SymAdd( x=0, add0=model->HSMHV_vzadd0 )
                T4_dT = T4_dT + T0_dT * (2.0 * model.vzadd0);
                // }

                // ... Vgse dependence
                T10 = model.rdvg12 + small;
                T1 = T4 * (1.0 + pParam.rdvg11 * (1.0 - Vgserevz / T10));
                T1_dVd = T4_dVd * (1.0 + pParam.rdvg11 * (1.0 - Vgserevz / T10))
                    + T4 * pParam.rdvg11 * (-Vgserevz_dVd / T10);
                T1_dVg = T4 * pParam.rdvg11 * (-1.0) / T10;
                T1_dT = T4_dT * (1.0 + pParam.rdvg11 * (1.0 - Vgserevz / T10));
                (T2, T0, T5) = Fn_SL2(T1, T4, rdsl2_dlt);
                T2_dVd = T0 * T1_dVd + T5 * T4_dVd;
                T2_dVg = T0 * T1_dVg;
                T2_dT = T0 * T1_dT + T5 * T4_dT;

                T3 = T4 * (1.0 + pParam.rdvg11);
                T3_dVd = T4_dVd * (1.0 + pParam.rdvg11);
                T3_dT = T4_dT * (1.0 + pParam.rdvg11);
                (Rsdrift, T0, T5) = Fn_SU2(T2, T3, rdsu2_dlt);
                Rsdrift_dVdse = T0 * T2_dVd + T5 * T3_dVd;
                Rsdrift_dVgse = T0 * T2_dVg;
                Rsdrift_dT = T0 * T2_dT + T5 * T3_dT;

                // ... Vbse dependence
                T1 = 1.0 - pParam.rdvb * Vbserevz;
                T1_dVb = -pParam.rdvb;
                T1_dVd = -pParam.rdvb * Vbserevz_dVd;
                (T3, T4) = Fn_SZ(T1, rdsz_dlt);
                T3_dVb = T4 * T1_dVb;
                T3_dVd = T4 * T1_dVd;
                T0 = Rsdrift;
                Rsdrift = Rsdrift * T3;
                Rsdrift_dVdse = Rsdrift_dVdse * T3 + T0 * T3_dVd;
                Rsdrift_dVgse = Rsdrift_dVgse * T3;
                Rsdrift_dVbse = T0 * T3_dVb;
                Rsdrift_dT = Rsdrift_dT * T3;
            } else {
                // LDMOS normal mode:
                Rsdrift = here.rs;
                Rsdrift_dVdse = 0.0;
                Rsdrift_dVgse = 0.0;
                Rsdrift_dVbse = 0.0;
                Rsdrift_dT = Rs0_dT;
            }
            if here.sub_given && model.cosym == 0.0 {
                // external substrate node exists && LDMOS case:
                // Substrate Effect
                T0 = VBISUB - RDVDSUB * Vdserevz - RDVSUB * Vsubsrev;
                (T1, T2) = Fn_SZ(T0, 10.0);
                T1_dVdserev = -RDVDSUB * Vdserevz_dVd * T2;
                T1_dVsubsrev = -RDVSUB * T2;

                T0 = NSUBSUB / (pParam.nover * (NSUBSUB + pParam.nover));
                T4 = 2.0 * C_ESI / C_QE * T0;
                Wdep = sqrt(T4 * T1) + small;
                Wdep_dVdserev = 0.5 * T4 * T1_dVdserev / Wdep;
                Wdep_dVsubsrev = 0.5 * T4 * T1_dVsubsrev / Wdep;

                (Wdep, T0) = Fn_SU(Wdep, DDRIFT, C_sub_delta * DDRIFT);
                Wdep_dVdserev *= T0;
                Wdep_dVsubsrev *= T0;

                T0 = DDRIFT - Wdep;
                (T0, T2) = Fn_SZ(T0, C_sub_delta2);
                T6 = Ldrift0 / T0;
                T6_dVdserev = T2 * Wdep_dVdserev * T6 / T0;
                T6_dVsubsrev = T2 * Wdep_dVsubsrev * T6 / T0;

                if VdseModeNML == 1.0 {
                    // Vdse normal mode:
                    T0 = Rdrift;
                    Rdrift = T0 * T6;
                    Rdrift_dVdse = Rdrift_dVdse * T6 + T0 * T6_dVdserev;
                    Rdrift_dVgse = Rdrift_dVgse * T6;
                    Rdrift_dVbse = Rdrift_dVbse * T6;
                    Rdrift_dVsubs = T0 * T6_dVsubsrev;
                    Rdrift_dT = Rdrift_dT * T6;
                } else {
                    // Vdse reverse mode:
                    T0 = Rsdrift;
                    Rsdrift = T0 * T6;
                    Rsdrift_dVdse = Rsdrift_dVdse * T6 + T0 * T6_dVdserev;
                    Rsdrift_dVgse = Rsdrift_dVgse * T6;
                    Rsdrift_dVbse = Rsdrift_dVbse * T6;
                    Rsdrift_dVsubs = T0 * T6_dVsubsrev;
                    Rsdrift_dT = Rsdrift_dT * T6;
                }
            }

            Rd = Rdrift;
            Rd_dVgse = Rdrift_dVgse;
            Rd_dVdse = Rdrift_dVdse;
            Rd_dVbse = Rdrift_dVbse;
            Rd_dVsubs = Rdrift_dVsubs;
            Rd_dT = Rdrift_dT;
            Rs = Rsdrift;
            Rs_dVgse = Rsdrift_dVgse;
            Rs_dVdse = Rsdrift_dVdse;
            Rs_dVbse = Rsdrift_dVbse;
            Rs_dVsubs = Rsdrift_dVsubs;
            Rs_dT = Rsdrift_dT;
        } else {
            // bias-independent Rs/Rd
            Rd = VdseModeNML * here.rd + VdseModeRVS * here.rs;
            Rd_dT = VdseModeNML * Rd0_dT + VdseModeRVS * Rs0_dT;
            Rs = VdseModeNML * here.rs + VdseModeRVS * here.rd;
            Rs_dT = VdseModeNML * Rs0_dT + VdseModeRVS * Rd0_dT;
        }

        // Weff dependence of the resistances
        Rd = Rd / WeffLD_nf;
        Rd_dVgse /= WeffLD_nf;
        Rd_dVdse /= WeffLD_nf;
        Rd_dVbse /= WeffLD_nf;
        Rd_dVsubs /= WeffLD_nf;
        Rd_dT /= WeffLD_nf;
        Rs = Rs / WeffLD_nf;
        Rs_dVgse /= WeffLD_nf;
        Rs_dVdse /= WeffLD_nf;
        Rs_dVbse /= WeffLD_nf;
        Rs_dT /= WeffLD_nf;

        // Sheet resistances are added.
        Rd += VdseModeNML * here.rd0 + VdseModeRVS * here.rs0;
        Rs += VdseModeNML * here.rs0 + VdseModeRVS * here.rd0;

        // Re-stamps for hsmhvnoi.c
        // Please see hsmhvnoi.c
        T0 = VdseModeNML * Rd + VdseModeRVS * Rs;
        // mode-dependent --> geometrical
        if T0 > 0.0 && model.cothrml != 0.0 {
            here.drainConductance = Mfactor / T0;
        } else {
            here.drainConductance = 0.0;
        }
        T0 = VdseModeNML * Rs + VdseModeRVS * Rd;
        // mode-dependent --> geometrical
        if T0 > 0.0 && model.cothrml != 0.0 {
            here.sourceConductance = Mfactor / T0;
        } else {
            here.sourceConductance = 0.0;
        }
    }
    // end of case flg_rsrd=1 or flg_rsrd=3

    // Clamping for Vbs > Vbs_bnd
    if Vbs > Vbs_bnd {
        T1 = Vbs - Vbs_bnd;
        T2 = Vbs_max - Vbs_bnd;
        T1_dT = -Vbs_bnd_dT;
        T2_dT = Vbs_max_dT - Vbs_bnd_dT;

        (TY, Vbscl_dVbs, T0) = Fn_SUPoly4m(T1, T2);
        TY_dT = T1_dT * Vbscl_dVbs + T2_dT * T0;

        Vbscl = Vbs_bnd + TY;
        Vbscl_dT = Vbs_bnd_dT + TY_dT;

        T3 = 1.0 / T2;

        // x/xmax
        T4 = T1 * T3;
        T4_dVb = T3;

        T5 = T4 * T4;
        T5_dVb = 2.0 * T4_dVb * T4;
        T15 = 2.0 * T4_dVb * T4_dVb;
        // T15 = T5_dVb_dVb

        T6 = T4 * T5;
        T6_dVb = T4_dVb * T5 + T4 * T5_dVb;
        T16 = T4_dVb * T5_dVb + T4_dVb * T5_dVb + T4 * T15;
        // T16 = T6_dVb_dVb
        // T7 = Z  T7_dVb = dZ_dVb  T17 = dZ_dVb_dVb
        T7 = 1.0 + T4 + T5 + T6 + T5 * T5;
        T7_dVb = T4_dVb + T5_dVb + T6_dVb + 2.0 * T5_dVb * T5;
        T17 = T15 + T16 + 2.0 * T15 * T5 + 2.0 * T5_dVb * T5_dVb;

        T8 = T7 * T7;
        T8_dVb = 2.0 * T7_dVb * T7;

        T9 = 1.0 / T8;
        T9_dVb = -T8_dVb * T9 * T9;

        Vbscl_dVbs = T2 * T7_dVb * T9;
        Vbscl_dVbs_dVbs = T2 * (T17 * T9 + T7_dVb * T9_dVb);
    } else {
        Vbscl = Vbs;
        Vbscl_dVbs = 1.0;
        Vbscl_dT = 0.0;
        Vbscl_dVbs_dVbs = 0.0;
    }

    // -----------------------------------------------------------*
    // * Vxsz: Modified bias introduced to realize symmetry at Vds=0.
    // *-----------------

    T1 = Vbscl_dVbs * Vds / 2.0;
    (Vzadd, T2) = Fn_SymAdd(T1, model.vzadd0);
    Vzadd_dVbs = T2 * Vbscl_dVbs_dVbs * Vds / 2.0;
    T2 *= Vbscl_dVbs / 2.0;
    Vzadd_dVds = T2;

    if Vzadd < ps_conv {
        Vzadd = 0.0;
        Vzadd_dVds = 0.0;
        Vzadd_dVbs = 0.0;
    }

    Vbsz = Vbscl + Vzadd;
    Vbsz_dVbs = Vbscl_dVbs + Vzadd_dVbs;
    Vbsz_dVds = Vzadd_dVds;
    Vbsz_dT = Vbscl_dT;
    Vdsz = Vds + 2.0 * Vzadd;
    Vdsz_dVbs = 2.0 * Vzadd_dVbs;
    Vdsz_dVds = 1.0 + 2.0 * Vzadd_dVds;

    Vgsz = Vgs + Vzadd;
    Vgsz_dVbs = Vzadd_dVbs;
    Vgsz_dVgs = 1.0;
    Vgsz_dVds = Vzadd_dVds;

    // ---------------------------------------------------*
    // * Factor of modification for symmetry.
    // *-----------------

    T1 = here.qnsub_esi * Cox0_inv * Cox0_inv;
    T2 = Vgs - Vfb;
    T3 = 1.0 + 2.0 / T1 * (T2 - 1.0 / here.betatnom - Vbscl);

    (T4, T5) = Fn_SZ(T3, 1e-3);
    TX = sqrt(T4);
    Pslsat = T2 + T1 * (1.0 - TX);
    VdsatS = Pslsat - Pb2c;
    (VdsatS, T6) = Fn_SL(VdsatS, 0.1, 5e-2);

    VdsatS_dVbs = T6 * T5 / TX * Vbscl_dVbs;
    VdsatS_dVds = 0.0;
    VdsatS_dVgs = T6 * (1.0 - T5 / TX);

    T1 = Vds / VdsatS;
    (TX, T0) = Fn_SUPoly4(T1, 1.0);
    FMDVDS = TX * TX;
    T2 = 2.0 * TX * T0;
    T3 = T2 / (VdsatS * VdsatS);
    FMDVDS_dVbs = T3 * (-Vds * VdsatS_dVbs);
    FMDVDS_dVds = T3 * (1.0 * VdsatS - Vds * VdsatS_dVds);
    FMDVDS_dVgs = T3 * (-Vds * VdsatS_dVgs);

    // -----------------------------------------------------------*
    // * Quantum effect
    // *-----------------
    if model.flg_qme == 0.0 {
        flg_qme = 0.0;
    } else {
        flg_qme = 1.0;
    }

    T1 = here.n2qnsub_esi;
    T2 = sqrt(T1 * Pb20);
    Vthq = Pb20 + Vfb + T2 * Cox0_inv;
    Vthq_dVb = 0.0;
    Vthq_dVd = 0.0;

    if flg_qme == 0.0 {
        Tox = Tox0;
        Tox_dVb = 0.0;
        Tox_dVd = 0.0;
        Tox_dVg = 0.0;
        Cox = Cox0;
        Cox_dVb = 0.0;
        Cox_dVd = 0.0;
        Cox_dVg = 0.0;
        Cox_inv = Cox0_inv;
        Cox_inv_dVb = 0.0;
        Cox_inv_dVd = 0.0;
        Cox_inv_dVg = 0.0;
        T0 = cnst0 * cnst0 * Cox_inv;
        cnstCoxi = T0 * Cox_inv;
        cnstCoxi_dVb = 0.0;
        cnstCoxi_dVd = 0.0;
        cnstCoxi_dVg = 0.0;
        cnstCoxi_dT = 2.0 * cnst0 * cnst0_dT * Cox_inv * Cox_inv;
    } else {
        T1 = -model.qme2;
        T5 = Vgsz - Vthq - model.qme2;
        T5_dVb = Vgsz_dVbs - Vthq_dVb;
        T5_dVd = Vgsz_dVds - Vthq_dVd;
        T5_dVg = Vgsz_dVgs;
        (T2, T3) = Fn_SZ(-T5, qme2_dlt);
        T2_dVb = -T3 * T5_dVb;
        T2_dVd = -T3 * T5_dVd;
        T2_dVg = -T3 * T5_dVg;
        T3 = model.qme12 * T1 * T1;
        T4 = model.qme12 * T2 * T2 + model.qme3;
        (dTox, T6) = Fn_SU(T4, T3, qme_dlt);
        T7 = 2.0 * model.qme12 * T2 * T6;
        dTox_dVb = T7 * T2_dVb;
        dTox_dVd = T7 * T2_dVd;
        dTox_dVg = T7 * T2_dVg;

        if dTox * 1.0e12 < Tox0 {
            dTox = 0.0;
            dTox_dVb = 0.0;
            dTox_dVd = 0.0;
            dTox_dVg = 0.0;
            flg_qme = 0.0;
        }

        Tox = Tox0 + dTox;
        Tox_dVb = dTox_dVb;
        Tox_dVd = dTox_dVd;
        Tox_dVg = dTox_dVg;
        Cox = c_eox / Tox;
        T1 = -c_eox / (Tox * Tox);
        Cox_dVb = T1 * Tox_dVb;
        Cox_dVd = T1 * Tox_dVd;
        Cox_dVg = T1 * Tox_dVg;
        Cox_inv = Tox / c_eox;
        T1 = 1.0 / c_eox;
        Cox_inv_dVb = T1 * Tox_dVb;
        Cox_inv_dVd = T1 * Tox_dVd;
        Cox_inv_dVg = T1 * Tox_dVg;
        T0 = cnst0 * cnst0 * Cox_inv;
        cnstCoxi = T0 * Cox_inv;
        T1 = 2.0 * T0;
        cnstCoxi_dVb = T1 * Cox_inv_dVb;
        cnstCoxi_dVd = T1 * Cox_inv_dVd;
        cnstCoxi_dVg = T1 * Cox_inv_dVg;
        cnstCoxi_dT = 2.0 * cnst0 * cnst0_dT * Cox_inv * Cox_inv;
    }

    // ---------------------------------------------------*
    // * Vbsz2 : Vbs for dVth
    // *-----------------
    Vbsz2 = Vbsz;
    Vbsz2_dVbs = Vbsz_dVbs;
    Vbsz2_dVds = Vbsz_dVds;
    Vbsz2_dVgs = 0.0;

    // ---------------------------------------------------*
    // * Vthp : Vth with pocket.
    // *-----------------
    T1 = here.n2qnsub_esi;
    Qb0 = sqrt(T1 * (Pb20 - Vbsz2));
    T2 = 0.5 * T1 / Qb0;
    Qb0_dVb = T2 * (-Vbsz2_dVbs);
    Qb0_dVd = T2 * (-Vbsz2_dVds);
    Qb0_dVg = T2 * (-Vbsz2_dVgs);

    Vthp = Pb20 + Vfb + Qb0 * Cox_inv + here.ptovr;
    Vthp_dVb = Qb0_dVb * Cox_inv + Qb0 * Cox_inv_dVb;
    Vthp_dVd = Qb0_dVd * Cox_inv + Qb0 * Cox_inv_dVd;
    Vthp_dVg = Qb0_dVg * Cox_inv + Qb0 * Cox_inv_dVg;
    Vthp_dT = ptovr_dT;
    if pParam.pthrou != 0.0 {
        // Modify Pb20 to Pb20b
        T11 = beta * 0.25;
        T10 = beta_inv - cnstCoxi * T11 + small;
        T10_dVg = -T11 * cnstCoxi_dVg;
        T10_dVd = -T11 * cnstCoxi_dVd;
        T10_dVb = -T11 * cnstCoxi_dVb;
        T10_dT = beta_inv_dT - (T11 * cnstCoxi_dT + beta_dT * 0.25 * cnstCoxi);

        T1 = Vgsz - T10 - psia2_dlt;
        T1_dVg = Vgsz_dVgs - T10_dVg;
        T1_dVd = Vgsz_dVds - T10_dVd;
        T1_dVb = Vgsz_dVbs - T10_dVb;
        T1_dT = -T10_dT;
        T0 = Fn_Sgn(T10);
        T2 = sqrt(T1 * T1 + T0 * 4.0 * T10 * psia2_dlt);
        T3 = T10 + 0.5 * (T1 + T2) - Vfb;
        // Vgpa for sqrt calc.
        T4 = T1 / T2;
        T5 = T0 * 2.0 * psia2_dlt / T2;
        T3_dVg = T10_dVg + 0.5 * (T1_dVg + (T4 * T1_dVg + T5 * T10_dVg));
        T3_dVd = T10_dVd + 0.5 * (T1_dVd + (T4 * T1_dVd + T5 * T10_dVd));
        T3_dVb = T10_dVb + 0.5 * (T1_dVb + (T4 * T1_dVb + T5 * T10_dVb));
        T3_dT = T10_dT + 0.5 * (T1_dT + (T4 * T1_dT + T5 * T10_dT));
        T4 = 4.0 / cnstCoxi * beta_inv * beta_inv;
        T8 = 4.0 / cnstCoxi;
        T9 = beta_inv * beta_inv;
        T4_dT = -4.0 * cnstCoxi_dT / (cnstCoxi * cnstCoxi) * T9 + T8 * 2.0 * beta_inv * beta_inv_dT;
        T5 = beta * T3 - 1.0;
        T5_dT = beta_dT * T3 + beta * T3_dT;
        T6 = T5 / cnstCoxi;
        T1 = 1.0 + T5 * T4;
        T2 = beta * T4;
        T6 = T6 * T4;
        T1_dVg = (T2 * T3_dVg - T6 * cnstCoxi_dVg);
        T1_dVd = (T2 * T3_dVd - T6 * cnstCoxi_dVd);
        T1_dVb = (T2 * T3_dVb - T6 * cnstCoxi_dVb);
        T1_dT = T5_dT * T4 + T5 * T4_dT;
        (T1, T7) = Fn_SZ(T1, psia_dlt);
        T1 += epsm10;

        T1_dVg *= T7;
        T1_dVd *= T7;
        T1_dVb *= T7;
        T1_dT *= T7;

        T2 = sqrt(T1);
        T5 = 0.5 / T2;
        T2_dVg = T1_dVg * T5;
        T2_dVd = T1_dVd * T5;
        T2_dVb = T1_dVb * T5;
        T2_dT = T1_dT * T5;

        T4 = 0.5 * beta;
        Psi_a = T3 + cnstCoxi * T4 * (1.0 - T2);
        T5 = T4 * (1.0 - T2);
        T6 = T4 * cnstCoxi;
        Psi_a_dVg = T3_dVg + (cnstCoxi_dVg * T5 - T6 * T2_dVg);
        Psi_a_dVd = T3_dVd + (cnstCoxi_dVd * T5 - T6 * T2_dVd);
        Psi_a_dVb = T3_dVb + (cnstCoxi_dVb * T5 - T6 * T2_dVb);
        Psi_a_dT = T3_dT + (cnstCoxi_dT * T5 - T6 * T2_dT) + cnstCoxi * 0.5 * beta_dT * (1.0 - T2);

        (Pb20a, T2) = Fn_SU(Psi_a, Pb20, delta0);
        Pb20a_dVb = T2 * Psi_a_dVb;
        Pb20a_dVd = T2 * Psi_a_dVd;
        Pb20a_dVg = T2 * Psi_a_dVg;
        Pb20a_dT = T2 * Psi_a_dT;
    }

    T1 = pParam.pthrou;
    Pb20b = Pb20 + T1 * (Pb20a - Pb20);
    Pb20b_dVb = T1 * Pb20a_dVb;
    Pb20b_dVd = T1 * Pb20a_dVd;
    Pb20b_dVg = T1 * Pb20a_dVg;
    Pb20b_dT = T1 * Pb20a_dT;
    T0 = 0.95;
    T1 = T0 * Pb20b - Vbsz2 - 1.0e-3;
    T1_dVb = T0 * Pb20b_dVb - Vbsz2_dVbs;
    T1_dVd = T0 * Pb20b_dVd - Vbsz2_dVds;
    T1_dVg = T0 * Pb20b_dVg - Vbsz2_dVgs;
    T1_dT = T0 * Pb20b_dT;
    T2 = sqrt(T1 * T1 + 4.0 * T0 * Pb20b * 1.0e-3);
    T3 = T0 * Pb20b - 0.5 * (T1 + T2);
    T4 = 2.0 * T0 * 1.0e-3;
    T5 = T1 / T2;
    T6 = T4 / T2;
    T3_dVb = T0 * Pb20b_dVb - 0.5 * (T1_dVb + (T1_dVb * T5 + T6 * Pb20b_dVb));
    T3_dVd = T0 * Pb20b_dVd - 0.5 * (T1_dVd + (T1_dVd * T5 + T6 * Pb20b_dVd));
    T3_dVg = T0 * Pb20b_dVg - 0.5 * (T1_dVg + (T1_dVg * T5 + T6 * Pb20b_dVg));
    T3_dT = T0 * Pb20b_dT - 0.5 * (T1_dT + (T1_dT * T5 + T6 * Pb20b_dT));
    Pbsum = Pb20b - T3;
    Pbsum_dVb = Pb20b_dVb - T3_dVb;
    Pbsum_dVd = Pb20b_dVd - T3_dVd;
    Pbsum_dVg = Pb20b_dVg - T3_dVg;
    Pbsum_dT = Pb20b_dT - T3_dT;

    sqrt_Pbsum = sqrt(Pbsum);

    // -------------------------------------------*
    // * dVthLP : Short-channel effect induced by pocket.
    // * - Vth0 : Vth without pocket.
    // *-----------------
    if model.lp != 0.0 {
        T1 = here.n2qnsub_esi;
        T2 = model.bs2 - Vbsz2;
        T3 = T2 + small;
        T4 = sqrt(T3 * T3 + 4.0 * vth_dlt);
        T5 = 0.5 * (T3 + T4);
        T6 = 0.5 * (1.0 + T3 / T4);
        T5_dVb = -Vbsz2_dVbs * T6;
        T5_dVd = -Vbsz2_dVds * T6;
        T5_dVg = -Vbsz2_dVgs * T6;
        T7 = 1.0 / T5;
        bs12 = model.bs1 * T7;
        T8 = -bs12 * T7;
        bs12_dVb = T8 * T5_dVb;
        bs12_dVd = T8 * T5_dVd;
        bs12_dVg = T8 * T5_dVg;
        (T10, T0) = Fn_SU(Vbsz2 + bs12, 0.93 * Pb20, vth_dlt);
        Qbmm = sqrt(T1 * (Pb20 - T10));
        T9 = T0 / Qbmm;
        Qbmm_dVb = 0.5 * T1 * -(Vbsz2_dVbs + bs12_dVb) * T9;
        Qbmm_dVd = 0.5 * T1 * -(Vbsz2_dVds + bs12_dVd) * T9;
        Qbmm_dVg = 0.5 * T1 * -(Vbsz2_dVgs + bs12_dVg) * T9;

        dqb = (Qb0 - Qbmm) * Cox_inv;
        dqb_dVb = Vthp_dVb - Qbmm_dVb * Cox_inv - Qbmm * Cox_inv_dVb;
        dqb_dVd = Vthp_dVd - Qbmm_dVd * Cox_inv - Qbmm * Cox_inv_dVd;
        dqb_dVg = Vthp_dVg - Qbmm_dVg * Cox_inv - Qbmm * Cox_inv_dVg;

        T1 = 2.0 * C_QE * pParam.nsubc * C_ESI;
        T2 = sqrt(T1 * (Pb2c - Vbsz2));
        Vth0 = Pb2c + Vfb + T2 * Cox_inv;
        T3 = 0.5 * T1 / T2 * Cox_inv;
        Vth0_dVb = T3 * (-Vbsz2_dVbs) + T2 * Cox_inv_dVb;
        Vth0_dVd = T3 * (-Vbsz2_dVds) + T2 * Cox_inv_dVd;
        Vth0_dVg = T3 * (-Vbsz2_dVgs) + T2 * Cox_inv_dVg;

        T1 = C_ESI * Cox_inv;
        T2 = here.wdplp;
        T4 = 1.0e0 / (model.lp * model.lp);
        T5 = 2.0e0 * (model.vbi - Pb20b) * T1 * T2 * T4;
        dVth0 = T5 * sqrt_Pbsum;
        T6 = 0.5 * T5 / sqrt_Pbsum;
        T7 = 2.0e0 * (model.vbi - Pb20b) * C_ESI * T2 * T4 * sqrt_Pbsum;
        T8 = -2.0e0 * T1 * T2 * T4 * sqrt_Pbsum;
        dVth0_dVb = T6 * Pbsum_dVb + T7 * Cox_inv_dVb + T8 * Pb20b_dVb;
        dVth0_dVd = T6 * Pbsum_dVd + T7 * Cox_inv_dVd + T8 * Pb20b_dVd;
        dVth0_dVg = T6 * Pbsum_dVg + T7 * Cox_inv_dVg + T8 * Pb20b_dVg;
        dVth0_dT = T6 * Pbsum_dT + T8 * Pb20b_dT;
        T1 = Vthp - Vth0;
        T1_dVb = Vthp_dVb - Vth0_dVb;
        T2 = pParam.scp1 + pParam.scp3 * Pbsum / model.lp;
        T2_dVb = pParam.scp3 * Pbsum_dVb / model.lp;
        T3 = T2 + pParam.scp2 * Vdsz;
        T3_dVb = T2_dVb + pParam.scp2 * Vdsz_dVbs;

        Vdx = model.scp21 + Vdsz;
        Vdx_dVbs = Vdsz_dVbs;
        Vdx2 = Vdx * Vdx;
        Vdx2_dVbs = 2.0 * Vdx_dVbs * Vdx;
        dVthLP = T1 * dVth0 * T3 + dqb - here.msc / Vdx2;
        dVthLP_dVb = T1_dVb * dVth0 * T3
            + T1 * dVth0_dVb * T3
            + T1 * dVth0 * T3_dVb
            + dqb_dVb
            + here.msc / Vdx2 / Vdx2 * Vdx2_dVbs;
        T4 = T1 * dVth0 * pParam.scp3 / model.lp;
        dVthLP_dVd = (Vthp_dVd - Vth0_dVd) * dVth0 * T3
            + T1 * dVth0_dVd * T3
            + T4 * Pbsum_dVd
            + T1 * dVth0 * pParam.scp2 * Vdsz_dVds
            + dqb_dVd
            + 2.0e0 * here.msc * Vdx * Vdsz_dVds / (Vdx2 * Vdx2);
        dVthLP_dVg =
            (Vthp_dVg - Vth0_dVg) * dVth0 * T3 + T1 * dVth0_dVg * T3 + T4 * Pbsum_dVg + dqb_dVg;
        dVthLP_dT = (Vthp_dT) * dVth0 * T3 + T1 * dVth0_dT * T3 + T4 * Pbsum_dT;
    } else {
        dVthLP = 0.0e0;
        dVthLP_dVb = 0.0e0;
        dVthLP_dVd = 0.0e0;
        dVthLP_dVg = 0.0e0;
        dVthLP_dT = 0.0e0;
    }

    // ---------------------------------------------------*
    // * dVthSC : Short-channel effect induced by Vds.
    // *-----------------
    T1 = C_ESI * Cox_inv;
    T2 = here.wdpl;
    T3 = here.lgate - model.parl2;
    T4 = 1.0e0 / (T3 * T3);
    T5 = 2.0e0 * (model.vbi - Pb20b) * T1 * T2 * T4;

    dVth0 = T5 * sqrt_Pbsum;
    T6 = T5 / 2.0 / sqrt_Pbsum;
    T7 = 2.0e0 * (model.vbi - Pb20b) * C_ESI * T2 * T4 * sqrt_Pbsum;
    T8 = -2.0e0 * T1 * T2 * T4 * sqrt_Pbsum;
    dVth0_dVb = T6 * Pbsum_dVb + T7 * Cox_inv_dVb + T8 * Pb20b_dVb;
    dVth0_dVd = T6 * Pbsum_dVd + T7 * Cox_inv_dVd + T8 * Pb20b_dVd;
    dVth0_dVg = T6 * Pbsum_dVg + T7 * Cox_inv_dVg + T8 * Pb20b_dVg;
    dVth0_dT = T6 * Pbsum_dT + T8 * Pb20b_dT;

    T1 = pParam.sc3 / here.lgate;
    T4 = pParam.sc1 + T1 * Pbsum;
    T4_dVb = T1 * Pbsum_dVb;
    T4_dVd = T1 * Pbsum_dVd;
    T4_dVg = T1 * Pbsum_dVg;
    T4_dT = T1 * Pbsum_dT;

    T5 = T4 + pParam.sc2 * Vdsz * (1.0 + model.sc4 * Pbsum);
    T5_dVb = T4_dVb
        + pParam.sc2 * Vdsz * model.sc4 * Pbsum_dVb
        + pParam.sc2 * Vdsz_dVbs * model.sc4 * Pbsum;
    T5_dVd = T4_dVd
        + pParam.sc2 * Vdsz_dVds * (1.0 + model.sc4 * Pbsum)
        + pParam.sc2 * Vdsz * model.sc4 * Pbsum_dVd;
    T5_dVg = T4_dVg + pParam.sc2 * Vdsz * model.sc4 * Pbsum_dVg;
    T5_dT = T4_dT + pParam.sc2 * Vdsz * model.sc4 * Pbsum_dT;

    dVthSC = dVth0 * T5;
    dVthSC_dVb = dVth0_dVb * T5 + dVth0 * T5_dVb;
    dVthSC_dVd = dVth0_dVd * T5 + dVth0 * T5_dVd;
    dVthSC_dVg = dVth0_dVg * T5 + dVth0 * T5_dVg;
    dVthSC_dT = dVth0_dT * T5 + dVth0 * T5_dT;

    // ---------------------------------------------------*
    // * dVthW : narrow-channel effect.
    // *-----------------
    T1 = 1.0 / Cox;
    T2 = T1 * T1;
    T3 = 1.0 / (Cox + pParam.wfc / Weff);
    T4 = T3 * T3;
    T5 = T1 - T3;
    T6 = Qb0 * (T2 - T4);

    dVthW = Qb0 * T5 + pParam.wvth0 / here.wg;
    dVthW_dVb = Qb0_dVb * T5 - Cox_dVb * T6;
    dVthW_dVd = Qb0_dVd * T5 - Cox_dVd * T6;
    dVthW_dVg = -Cox_dVg * T6;

    // ---------------------------------------------------*
    // * dVth : Total variation.
    // * - Positive dVth means the decrease in Vth.
    // *-----------------
    dVth = dVthSC + dVthLP + dVthW + here.dVthsm;
    dVth_dVb = dVthSC_dVb + dVthLP_dVb + dVthW_dVb;
    dVth_dVd = dVthSC_dVd + dVthLP_dVd + dVthW_dVd;
    dVth_dVg = dVthSC_dVg + dVthLP_dVg + dVthW_dVg;
    dVth_dT = dVthSC_dT + dVthLP_dT;

    // ---------------------------------------------------*
    // * Vth : Threshold voltage.
    // *-----------------
    Vth = Vthq - dVth;

    // -----------------------------------------------------------*
    // * Constants in the equation of Ps0 .
    // *-----------------

    fac1 = cnst0 * Cox_inv;
    fac1_dVbs = cnst0 * Cox_inv_dVb;
    fac1_dVds = cnst0 * Cox_inv_dVd;
    fac1_dVgs = cnst0 * Cox_inv_dVg;

    fac1p2 = fac1 * fac1;
    fac1_dT = Cox_inv * cnst0_dT;
    fac1p2_dT = 2.0 * fac1 * fac1_dT;

    // ---------------------------------------------------*
    // * Poly-Depletion Effect
    // *-----------------

    if here.flg_pgd == 0.0 {
        dPpg = 0.0;
        dPpg_dVb = 0.0;
        dPpg_dVd = 0.0;
        dPpg_dVg = 0.0;
        dPpg_dT = 0.0;
    } else {
        T7 = Vgs;
        T7_dVd = 0.0;
        T7_dVg = 1.0;

        T8 = Vds;
        T8_dVd = 1.0;

        T0 = here.cnstpgd;

        TX = pParam.pgd3;
        TY = FMDVDS * TX + (1.0 - FMDVDS) * 0.5;
        T1 = TX - 0.5;
        TY_dVbs = T1 * FMDVDS_dVbs;
        TY_dVds = T1 * FMDVDS_dVds;
        TY_dVgs = T1 * FMDVDS_dVgs;

        FMDVGS = 1.0;
        FMDVGS_dVgs = 0.0;
        if model.pgd2 > Vfb {
            T1 = model.pgd2 - Vfb;
            T2 = (Vgs - Vfb) / T1;
            (T3, T4) = Fn_SZ(T2, 1e-3);
            (T5, T6) = Fn_SU(T3, 1.0, 1e-3);
            T5_dVg = T4 * T6 / T1;
            FMDVGS = T5 * T5;
            FMDVGS_dVgs = 2.0 * T5 * T5_dVg;
        }
        FMDPG = FMDVDS * FMDVGS;
        FMDPG_dVbs = FMDVDS_dVbs * FMDVGS;
        FMDPG_dVds = FMDVDS_dVds * FMDVGS;
        FMDPG_dVgs = FMDVDS_dVgs * FMDVGS + FMDVDS * FMDVGS_dVgs;

        TX = pParam.pgd3;
        TY = FMDPG * TX + (1.0 - FMDPG) * 0.5;
        T1 = TX - 0.5;
        TY_dVbs = T1 * FMDPG_dVbs;
        TY_dVds = T1 * FMDPG_dVds;
        TY_dVgs = T1 * FMDPG_dVgs;
        if TX == 0.0 {
            TY_dVgs = 0.0;
            TY_dVds = TY_dVgs;
            TY_dVbs = TY_dVds;
            TY = TY_dVbs;
        }

        T3 = T7 - model.pgd2 - TY * T8;
        T3_dVb = -TY_dVbs * T8;
        T3_dVd = T7_dVd - (TY_dVds * T8 + TY * T8_dVd);
        T3_dVg = T7_dVg - (TY_dVgs * T8);

        (dPpg, T6) = Fn_ExpLim(T3);
        dPpg *= T0;
        dPpg_dVb = T0 * T6 * T3_dVb;
        dPpg_dVd = T0 * T6 * T3_dVd;
        dPpg_dVg = T0 * T6 * T3_dVg;
        dPpg_dT = 0.0;

        (dPpg, T9) = Fn_SU(dPpg, pol_b, pol_dlt);
        dPpg_dVb *= T9;
        dPpg_dVd *= T9;
        dPpg_dVg *= T9;
        dPpg_dT = 0.0;

        // damping in accumulation zone

        T0 = Vfb + Vbsz;
        T0_dVb = Vbsz_dVbs;
        T1 = 0.6 * (Vthq - T0);
        T1_dVb = 0.6 * (Vthq_dVb - Vbsz_dVbs);
        T1_dVd = 0.6 * (Vthq_dVd - Vbsz_dVds);
        (T1, T2) = Fn_SZ(T1, 1e-2);
        T1_dVb *= T2;
        T1_dVd *= T2;
        T1 += T0;
        T1_dVb += Vbsz_dVbs;
        T4 = 1.0 / (T1 - T0);
        T5 = T4 * T4;
        T4_dVb = -(T1_dVb - Vbsz_dVbs) * T5;
        T4_dVd = -(T1_dVd) * T5;

        T6 = Vgsz - T0;
        T6_dVb = Vgsz_dVbs - T0_dVb;
        dmpacc = T6 * T4;
        dmpacc_dVbs = T6 * T4_dVb + T6_dVb * T4;
        dmpacc_dVds = T6 * T4_dVd + (Vgsz_dVds - Vbsz_dVds) * T4;
        dmpacc_dVgs = Vgsz_dVgs * T4;
        (dmpacc, T1) = Fn_SZ(dmpacc, 0.3);
        dmpacc_dVbs *= T1;
        dmpacc_dVds *= T1;
        dmpacc_dVgs *= T1;
        (dmpacc, T1) = Fn_SU(dmpacc, 1.0, 0.1);
        dmpacc_dVbs *= T1;
        dmpacc_dVds *= T1;
        dmpacc_dVgs *= T1;
    }

    // ---------------------------------------------------*
    // * Vgp : Effective gate bias with SCE & RSCE & flatband.
    // *-----------------
    Vgp = Vgs - Vfb + dVth - dPpg;
    Vgp_dVbs = dVth_dVb - dPpg_dVb;
    Vgp_dVds = dVth_dVd - dPpg_dVd;
    Vgp_dVgs = 1.0e0 + dVth_dVg - dPpg_dVg;
    Vgp_dT = dVth_dT - dPpg_dT;
    // ---------------------------------------------------*
    // * Vgs_fb : Actual flatband voltage taking account Vbscl.
    // * - note: if Vgs == Vgs_fb then Vgp == Ps0 == Vbscl .
    // *------------------
    Vgs_fb = Vfb - dVth + dPpg + Vbscl;

    // ---------------------------------------------------*
    // * Vfbsft : Vfb shift (trial for Vbscl >> 0)
    // *-----------------
    Vfbsft = 0.0;
    Vfbsft_dVbs = 0.0;
    Vfbsft_dVds = 0.0;
    Vfbsft_dVgs = 0.0;

    if Vbscl > 0.0 {
        // values at D2/D3 boundary + beta
        // Ps0
        T1 = Vbscl + (znbd5 + 1.0) * beta_inv;
        T1_dT = Vbscl_dT + (znbd5 + 1.0) * beta_inv_dT;
        // Qb0
        // T2 = cnst0 * sqrt( znbd5 )
        T2 = cnst0 * 2.23606797749979;
        T2_dT = cnst0_dT * 2.23606797749979;

        // Vgp assuming Qn0=0
        T3 = T2 * Cox_inv + T1;
        T3_dT = T2_dT * Cox_inv + T1_dT;

        // Vgp difference
        TX = T3 - Vgp;
        TX_dVbs = T2 * Cox_inv_dVb + Vbscl_dVbs - Vgp_dVbs;
        TX_dVds = T2 * Cox_inv_dVd - Vgp_dVds;
        TX_dVgs = T2 * Cox_inv_dVg - Vgp_dVgs;
        TX_dT = T3_dT - Vgp_dT;

        // set lower limit to 0
        (TX, T4) = Fn_SZ(TX, 0.1);
        TX_dVbs *= T4;
        TX_dVds *= T4;
        TX_dVgs *= T4;
        TX_dT *= T4;

        // TY: damping factor
        T1 = 0.5;
        T5 = Vbscl / T1;
        T5_dVb = Vbscl_dVbs / T1;
        T5_dT = Vbscl_dT / T1;
        T0 = T5 * T5;
        T6 = T0 * T0;
        T6_dVb = 4.0 * T0 * T5 * T5_dVb;
        T6_dT = 4.0 * T0 * T5 * T5_dT;
        T7 = 1.0 / (1.0 + T6);
        T8 = T7 * T7;
        TY = 1.0 - T7;
        TY_dVbs = T8 * T6_dVb;
        TY_dT = T8 * T6_dT;

        TY = 0.0;
        TX = TY;
        Vfbsft = TX * TY;
        Vfbsft_dVbs = TX_dVbs * TY + TX * TY_dVbs;
        Vfbsft_dVds = TX_dVds * TY;
        Vfbsft_dVgs = TX_dVgs * TY;
        Vfbsft_dT = TX_dT * TY + TX * TY_dT;

        Vgs_fb -= Vfbsft;

        Vgp += Vfbsft;
        Vgp_dVbs += Vfbsft_dVbs;
        Vgp_dVds += Vfbsft_dVds;
        Vgp_dVgs += Vfbsft_dVgs;
        Vgp_dT += Vfbsft_dT;
    }

    // -----------------------------------------------------------*
    // * Accumulation zone. (zone-A)
    // * - evaluate basic characteristics and exit from this part.
    // *-----------------
    if Vgs < Vgs_fb {
        flg_zone = -1.0;
        // ---------------------------------------------------*
        // * Evaluation of Ps0.
        // * - Psa : Analytical solution of
        // *             Cox( Vgp - Psa ) = cnst0 * Qacc
        // *         where Qacc is the 3-degree series of (fdep)^{1/2}.
        // *         The unkown is transformed to Chi=beta(Ps0-Vbs).
        // * - Ps0_min : |Ps0_min| when Vbs=0.
        // *-----------------
        Ps0_min = here.eg - Pb2;
        Ps0_min_dT = Eg_dT - Pb2_dT;

        TX = beta * (Vgp - Vbscl);
        TX_dVbs = beta * (Vgp_dVbs - Vbscl_dVbs);
        TX_dVds = beta * Vgp_dVds;
        TX_dVgs = beta * Vgp_dVgs;
        TX_dT = beta_dT * (Vgp - Vbscl) + beta * (Vgp_dT - Vbscl_dT);

        T1 = 1.0 / (beta * cnst0);
        TY = T1 * Cox;
        TY_dVbs = T1 * Cox_dVb;
        TY_dVds = T1 * Cox_dVd;
        TY_dVgs = T1 * Cox_dVg;
        T1_dT = -T1 / (beta * cnst0) * (beta_dT * cnst0 + beta * cnst0_dT);
        TY_dT = T1_dT * Cox;

        Ac41 = 2.0 + 3.0 * C_SQRT_2 * TY;
        Ac4 = 8.0 * Ac41 * Ac41 * Ac41;
        T1 = 72.0 * Ac41 * Ac41 * C_SQRT_2;
        Ac4_dVbs = T1 * TY_dVbs;
        Ac4_dVds = T1 * TY_dVds;
        Ac4_dVgs = T1 * TY_dVgs;
        Ac4_dT = T1 * TY_dT;

        T4 = (TX - 2.0);
        T5 = 9.0 * TY * T4;
        T5_dVb = 9.0 * (TY_dVbs * T4 + TY * TX_dVbs);
        T5_dVd = 9.0 * (TY_dVds * T4 + TY * TX_dVds);
        T5_dVg = 9.0 * (TY_dVgs * T4 + TY * TX_dVgs);
        T5_dT = 9.0 * (TY_dT * T4 + TY * TX_dT);

        Ac31 = 7.0 * C_SQRT_2 - T5;
        Ac31_dVbs = -T5_dVb;
        Ac31_dVds = -T5_dVd;
        Ac31_dVgs = -T5_dVg;
        Ac31_dT = -T5_dT;

        Ac3 = Ac31 * Ac31;
        T1 = 2.0 * Ac31;
        Ac3_dVbs = T1 * Ac31_dVbs;
        Ac3_dVds = T1 * Ac31_dVds;
        Ac3_dVgs = T1 * Ac31_dVgs;
        Ac3_dT = T1 * Ac31_dT;

        Ac2 = sqrt(Ac4 + Ac3);
        T1 = 0.5 / Ac2;
        Ac2_dVbs = T1 * (Ac4_dVbs + Ac3_dVbs);
        Ac2_dVds = T1 * (Ac4_dVds + Ac3_dVds);
        Ac2_dVgs = T1 * (Ac4_dVgs + Ac3_dVgs);
        Ac2_dT = T1 * (Ac4_dT + Ac3_dT);

        Ac1 = -7.0 * C_SQRT_2 + Ac2 + T5;
        Ac1_dVbs = Ac2_dVbs + T5_dVb;
        Ac1_dVds = Ac2_dVds + T5_dVd;
        Ac1_dVgs = Ac2_dVgs + T5_dVg;
        Ac1_dT = Ac2_dT + T5_dT;

        Acd = Fn_Pow(Ac1, C_1o3);
        T1 = C_1o3 / (Acd * Acd);
        Acd_dVbs = Ac1_dVbs * T1;
        Acd_dVds = Ac1_dVds * T1;
        Acd_dVgs = Ac1_dVgs * T1;
        Acd_dT = Ac1_dT * T1;

        Acn = -4.0 * C_SQRT_2 - 12.0 * TY + 2.0 * Acd + C_SQRT_2 * Acd * Acd;
        T1 = 2.0 + 2.0 * C_SQRT_2 * Acd;
        Acn_dVbs = -12.0 * TY_dVbs + T1 * Acd_dVbs;
        Acn_dVds = -12.0 * TY_dVds + T1 * Acd_dVds;
        Acn_dVgs = -12.0 * TY_dVgs + T1 * Acd_dVgs;
        Acn_dT = -12.0 * TY_dT + T1 * Acd_dT;

        T1 = 1.0 / Acd;
        Chi = Acn * T1;
        Chi_dVbs = (Acn_dVbs - Chi * Acd_dVbs) * T1;
        Chi_dVds = (Acn_dVds - Chi * Acd_dVds) * T1;
        Chi_dVgs = (Acn_dVgs - Chi * Acd_dVgs) * T1;
        Chi_dT = (Acn_dT - Chi * Acd_dT) * T1;

        Psa = Chi * beta_inv + Vbscl;
        Psa_dVbs = Chi_dVbs * beta_inv + Vbscl_dVbs;
        Psa_dVds = Chi_dVds * beta_inv;
        Psa_dVgs = Chi_dVgs * beta_inv;
        Psa_dT = Chi_dT * beta_inv + Chi * beta_inv_dT + Vbscl_dT;
        T1 = Psa - Vbscl;
        T1_dT = Psa_dT - Vbscl_dT;
        T2 = T1 / Ps0_min;
        T2_dT = (T1_dT * Ps0_min - T1 * Ps0_min_dT) / (Ps0_min * Ps0_min);
        T3 = sqrt(1.0 + (T2 * T2));
        T3_dT = 1.0 / T3 * T2 * T2_dT;

        T9 = T2 / T3 / Ps0_min;
        T3_dVb = T9 * (Psa_dVbs - Vbscl_dVbs);
        T3_dVd = T9 * (Psa_dVds);
        T3_dVg = T9 * (Psa_dVgs);
        Ps0 = T1 / T3 + Vbscl;
        T9 = 1.0 / (T3 * T3);
        Ps0_dVbs = T9 * ((Psa_dVbs - Vbscl_dVbs) * T3 - T1 * T3_dVb) + Vbscl_dVbs;
        Ps0_dVds = T9 * (Psa_dVds * T3 - T1 * T3_dVd);
        Ps0_dVgs = T9 * (Psa_dVgs * T3 - T1 * T3_dVg);
        Ps0_dT = T9 * ((Psa_dT - Vbscl_dT) * T3 - T1 * T3_dT) + Vbscl_dT;

        // ---------------------------------------------------*
        // * Characteristics.
        // *-----------------
        Psl = Ps0;
        Psl_dVbs = Ps0_dVbs;
        Psl_dVds = Ps0_dVds;
        Psl_dVgs = Ps0_dVgs;
        Psl_dT = Ps0_dT;
        // * (reminder)
        // Psdl = Psl ;
        // Psdl_dVbs = Psl_dVbs ;
        // Psdl_dVds = Psl_dVds ;
        // Psdl_dVgs = Psl_dVgs ;
        // *
        T2 = (Vgp - Ps0);
        T2_dT = Vgp_dT - Ps0_dT;
        Qbu = Cox * T2;
        Qbu_dVbs = Cox * (Vgp_dVbs - Ps0_dVbs) + Cox_dVb * T2;
        Qbu_dVds = Cox * (Vgp_dVds - Ps0_dVds) + Cox_dVd * T2;
        Qbu_dVgs = Cox * (Vgp_dVgs - Ps0_dVgs) + Cox_dVg * T2;
        Qbu_dT = Cox * T2_dT;

        Qiu = 0.0e0;
        Qiu_dVbs = 0.0e0;
        Qiu_dVds = 0.0e0;
        Qiu_dVgs = 0.0e0;
        Qiu_dT = 0.0e0;

        Qdrat = 0.0e0;
        Qdrat_dVbs = 0.0e0;
        Qdrat_dVds = 0.0e0;
        Qdrat_dVgs = 0.0e0;
        Qdrat_dT = 0.0;

        Lred = 0.0e0;
        Lred_dVbs = 0.0e0;
        Lred_dVds = 0.0e0;
        Lred_dVgs = 0.0e0;
        Lred_dT = 0.0e0;

        Ids = 0.0e0;
        Ids_dVbs = 0.0e0;
        Ids_dVds = 0.0e0;
        Ids_dVgs = 0.0e0;
        Ids_dT = 0.0e0;

        VgVt = 0.0;
        flg_noqi = 1.0;

        skip_0 = true; // goto end_of_part_1
    }
    if !skip_0 {
        // -----------------------------------------------------------*
        // * Initial guess for Ps0.
        // *-----------------

        // ---------------------------------------------------*
        // * Ps0_iniA: solution of subthreshold equation assuming zone-D1/D2.
        // *-----------------
        TX = 1.0e0 + 4.0e0 * (beta * (Vgp - Vbscl) - 1.0e0) / (fac1p2 * beta2);
        TX = Fn_Max(TX, epsm10);
        Ps0_iniA = Vgp + fac1p2 * beta * 0.5 * (1.0e0 - sqrt(TX));

        // use analytical value in subthreshold region.
        if Vgs < (Vfb + Vth) * 0.5 {
            flg_pprv = 0.0;
        }

        if flg_pprv >= 1.0 {
            // ---------------------------------------------------*
            // * Use previous value.
            // *-----------------

            T1 = Ps0_dVbs * dVbs + Ps0_dVds * dVds + Ps0_dVgs * dVgs;
            Ps0_ini = Ps0 + T1;

            T2 = here.ps0_dtemp_prv * Temp_dif;
            if fabs(T1 + T2) < dP_max {
                Ps0_ini += T2;
            }

            if flg_pprv == 2.0 {
                // TX_dVxs = d^2 Ps0 / d Vxs^2 here
                if Vbsc_dif2 > epsm10 {
                    TX_dVbs = (here.ps0_dvbs_prv - here.ps0_dvbs_prv2) / Vbsc_dif2;
                } else {
                    TX_dVbs = 0.0;
                }
                if Vdsc_dif2 > epsm10 {
                    TX_dVds = (here.ps0_dvds_prv - here.ps0_dvds_prv2) / Vdsc_dif2;
                } else {
                    TX_dVds = 0.0;
                }
                if Vgsc_dif2 > epsm10 {
                    TX_dVgs = (here.ps0_dvgs_prv - here.ps0_dvgs_prv2) / Vgsc_dif2;
                } else {
                    TX_dVgs = 0.0;
                }
                T2 = (dVbs * dVbs) / 2.0 * TX_dVbs
                    + (dVds * dVds) / 2.0 * TX_dVds
                    + (dVgs * dVgs) / 2.0 * TX_dVgs;

                if fabs(T2) < fabs(0.5 * T1) {
                    Ps0_ini += T2;
                } else {
                    flg_pprv = 1.0;
                }
            }

            T1 = Ps0_ini - Ps0;
            if T1 < -dP_max || T1 > dP_max {
                flg_pprv = 0.0;
                // flag changes to analytical
            } else {
                Ps0_iniA = Fn_Max(Ps0_ini, Ps0_iniA);
            }
        }
        // end of (flg_pprv >=1) if-block

        if flg_pprv == 0.0 {
            // ---------------------------------------------------*
            // * Analytical initial guess.
            // *-----------------
            // -------------------------------------------*
            // * Common part.
            // *-----------------
            Chi = beta * (Ps0_iniA - Vbscl);
            if Chi < znbd3 {
                // -----------------------------------*
                // * zone-D1/D2
                // * - Ps0_ini is the analytical solution of Qs=Qb0 with
                // *   Qb0 being approximated to 3-degree polynomial.
                // *-----------------
                TY = beta * (Vgp - Vbscl);
                T1 = 1.0e0 / (cn_nc3 * beta * fac1);
                T2 = 81.0 + 3.0 * T1;
                T3 = -2916.0 - 81.0 * T1 + 27.0 * T1 * TY;
                T4 = 1458.0 - 81.0 * (54.0 + T1) + 27.0 * T1 * TY;
                T4 = T4 * T4;
                T5 = Fn_Pow(T3 + sqrt(4.0 * T2 * T2 * T2 + T4), C_1o3);
                TX = 3.0 - (C_2p_1o3 * T2) / (3.0 * T5) + 1.0 / (3.0 * C_2p_1o3) * T5;
                Ps0_iniA = TX * beta_inv + Vbscl;
                Ps0_ini = Ps0_iniA;
            } else if Vgs <= Vth {
                // -----------------------------------*
                // * Weak inversion zone.
                // *-----------------
                Ps0_ini = Ps0_iniA;
            } else {
                // -----------------------------------*
                // * Strong inversion zone.
                // * - Ps0_iniB : upper bound.
                // *-----------------
                T1 = 1.0 / cnst1 / cnstCoxi;
                T2 = T1 * Vgp * Vgp;
                T3 = beta + 2.0 / Vgp;
                Ps0_iniB = log(T2) / T3;
                (Ps0_ini, T1) = Fn_SU(Ps0_iniA, Ps0_iniB, c_ps0ini_2);
            }
        }
        TX = Vbscl + ps_conv / 2.0;
        if Ps0_ini < TX {
            Ps0_ini = TX;
        }

        // ---------------------------------------------------*
        // * Assign initial guess.
        // *-----------------
        Ps0 = Ps0_ini;
        Psl_lim = Ps0_iniA;

        // ---------------------------------------------------*
        // * Calculation of Ps0. (beginning of Newton loop)
        // * - Fs0 : Fs0 = 0 is the equation to be solved.
        // * - dPs0 : correction value.
        // *-----------------
        exp_bVbs = exp(beta * Vbscl);
        cfs1 = cnst1 * exp_bVbs;
        flg_conv = 0.0;
        lp_s0 = 1.0;
        while lp_s0 <= lp_s0_max + 1.0 {
            Chi = beta * (Ps0 - Vbscl);
            if Chi < znbd5 {
                // -------------------------------------------*
                // * zone-D1/D2.  (Ps0)
                // * - Qb0 is approximated to 5-degree polynomial.
                // *-----------------
                fi = Chi * Chi * Chi * (cn_im53 + Chi * (cn_im54 + Chi * cn_im55));
                fi_dChi = Chi * Chi * (3.0 * cn_im53 + Chi * (4.0 * cn_im54 + Chi * 5.0 * cn_im55));
                fs01 = cfs1 * fi * fi;
                fs01_dPs0 = cfs1 * beta * 2.0 * fi * fi_dChi;

                fb = Chi
                    * (cn_nc51
                        + Chi * (cn_nc52 + Chi * (cn_nc53 + Chi * (cn_nc54 + Chi * cn_nc55))));
                fb_dChi = cn_nc51
                    + Chi
                        * (2.0 * cn_nc52
                            + Chi * (3.0 * cn_nc53 + Chi * (4.0 * cn_nc54 + Chi * 5.0 * cn_nc55)));
                fs02 = sqrt(fb * fb + fs01);
                fs02_dPs0 = (beta * fb_dChi * 2.0 * fb + fs01_dPs0) / (fs02 + fs02);
            } else {
                // -------------------------------------------*
                // * zone-D3.  (Ps0)
                // *-----------------
                if Chi < large_arg {
                    // avoid exp_Chi to become extremely large
                    exp_Chi = exp(Chi);
                    fs01 = cfs1 * (exp_Chi - 1.0e0);
                    fs01_dPs0 = cfs1 * beta * (exp_Chi);
                } else {
                    exp_bPs0 = exp(beta * Ps0);
                    fs01 = cnst1 * (exp_bPs0 - exp_bVbs);
                    fs01_dPs0 = cnst1 * beta * exp_bPs0;
                }
                fs02 = sqrt(Chi - 1.0 + fs01);
                fs02_dPs0 = (beta + fs01_dPs0) / (fs02 + fs02);
            }
            // end of if ( Chi ... ) else block

            Fs0 = Vgp - Ps0 - fac1 * fs02;
            Fs0_dPs0 = -1.0e0 - fac1 * fs02_dPs0;

            if flg_conv == 1.0 {
                break;
            }

            dPs0 = -Fs0 / Fs0_dPs0;

            // -------------------------------------------*
            // * Update Ps0 .
            // * - clamped to Vbscl if Ps0 < Vbscl .
            // *-----------------
            dPlim = 0.5 * dP_max * (1.0 + Fn_Max(1.0e0, fabs(Ps0)));
            if fabs(dPs0) > dPlim {
                dPs0 = dPlim * Fn_Sgn(dPs0);
            }
            Ps0 = Ps0 + dPs0;

            TX = Vbscl + ps_conv / 2.0;
            if Ps0 < TX {
                Ps0 = TX;
            }
            // -------------------------------------------*
            // * Check convergence.
            // * NOTE: This condition may be too rigid.
            // *-----------------
            if fabs(dPs0) <= ps_conv && fabs(Fs0) <= gs_conv {
                flg_conv = 1.0;
            }
            lp_s0 += 1.0;
        }
        // end of Ps0 Newton loop

        // Reduce loop count to exclude the sweep for derivative calculation
        lp_s0 -= 1.0;

        // -------------------------------------------*
        // * Procedure for diverged case.
        // *-----------------
        if flg_conv == 0.0 {
            // C2RS printf: fprintf ( stderr , "*** warning(HiSIM): Went Over Iteration Maximum (Ps0)\n" )
            // C2RS printf: fprintf ( stderr , " Vbse   = %7.3f Vdse = %7.3f Vgse = %7.3f\n" , Vbse , Vdse , Vgse )
            if flg_info >= 2.0 {
                // C2RS printf: printf ( "*** warning(HiSIM): Went Over Iteration Maximum (Ps0)\n" )
            }
        }

        // ---------------------------------------------------*
        // * Evaluate derivatives of  Ps0.
        // * - note: Here, fs01_dVbs and fs02_dVbs are derivatives
        // *   w.r.t. explicit Vbs. So, Ps0 in the fs01 and fs02
        // *   expressions is regarded as a constant.
        // *-----------------
        // self heating
        Chi_dT = beta_dT * (Ps0 - Vbscl) - beta * Vbscl_dT;
        exp_bVbs_dT = (beta_dT * Vbscl + beta * Vbscl_dT) * exp_bVbs;
        cfs1_dT = exp_bVbs * cnst1_dT + exp_bVbs_dT * cnst1;
        // derivatives of fs0* w.r.t. explicit Vbs
        if Chi < znbd5 {
            fs01_dVbs = cfs1 * beta * fi * (fi - 2.0 * fi_dChi) * Vbscl_dVbs;
            fs01_dT = cfs1 * 2.0 * fi * fi_dChi * Chi_dT + fi * fi * cfs1_dT;
            T2 = 1.0e0 / (fs02 + fs02);
            fs02_dVbs = (-beta * Vbscl_dVbs * fb_dChi * 2.0 * fb + fs01_dVbs) * T2;
            fs02_dT = (2.0 * fb * fb_dChi * Chi_dT + fs01_dT) * T2;
        } else {
            if Chi < large_arg {
                fs01_dVbs = -cfs1 * beta * Vbscl_dVbs;
                exp_Chi_dT = exp_Chi * Chi_dT;
                fs01_dT = (exp_Chi - 1.0e0) * cfs1_dT + cfs1 * exp_Chi_dT;
            } else {
                fs01_dVbs = -cfs1 * beta * Vbscl_dVbs;
                exp_bPs0_dT = exp_bPs0 * Ps0 * beta_dT;
                fs01_dT = cnst1_dT * (exp_bPs0 - exp_bVbs) + cnst1 * (exp_bPs0_dT - exp_bVbs_dT);
            }
            T2 = 0.5e0 / fs02;
            fs02_dVbs = (-beta * Vbscl_dVbs + fs01_dVbs) * T2;
            fs02_dT = T2 * (Chi_dT + fs01_dT);
        }

        T1 = 1.0 / Fs0_dPs0;
        Ps0_dVbs = -(Vgp_dVbs - (fac1 * fs02_dVbs + fac1_dVbs * fs02)) * T1;
        Ps0_dVds = -(Vgp_dVds - fac1_dVds * fs02) * T1;
        Ps0_dVgs = -(Vgp_dVgs - fac1_dVgs * fs02) * T1;
        Ps0_dT = -(Vgp_dT - (fac1 * fs02_dT + fac1_dT * fs02)) * T1;

        Chi_dT = beta_dT * (Ps0 - Vbscl) + beta * (Ps0_dT - Vbscl_dT);

        if Chi < znbd5 {
            // -------------------------------------------*
            // * zone-D1/D2. (Ps0)
            // * Xi0 := fdep0^2 = fb * fb  [D1,D2]
            // *-----------------
            Xi0 = fb * fb + epsm10;
            T1 = 2.0 * fb * fb_dChi * beta;
            Xi0_dVbs = T1 * (Ps0_dVbs - Vbscl_dVbs);
            Xi0_dVds = T1 * Ps0_dVds;
            Xi0_dVgs = T1 * Ps0_dVgs;
            Xi0_dT = 2.0 * fb * fb_dChi * Chi_dT;

            Xi0p12 = fb + epsm10;
            T1 = fb_dChi * beta;
            Xi0p12_dVbs = T1 * (Ps0_dVbs - Vbscl_dVbs);
            Xi0p12_dVds = T1 * Ps0_dVds;
            Xi0p12_dVgs = T1 * Ps0_dVgs;
            Xi0p12_dT = fb_dChi * Chi_dT;

            Xi0p32 = fb * fb * fb + epsm10;
            T1 = 3.0 * fb * fb * fb_dChi * beta;
            Xi0p32_dVbs = T1 * (Ps0_dVbs - Vbscl_dVbs);
            Xi0p32_dVds = T1 * Ps0_dVds;
            Xi0p32_dVgs = T1 * Ps0_dVgs;
            Xi0p32_dT = 3.0 * fb * fb * fb_dChi * Chi_dT;

            fs01_dT = cfs1 * 2.0 * fi * fi_dChi * Chi_dT + fi * fi * cfs1_dT;
            fs02_dT = (2.0 * fb * fb_dChi * Chi_dT + fs01_dT) * T2;
        } else {
            // -------------------------------------------*
            // * zone-D3. (Ps0)
            // *-----------------
            flg_zone = 3.0;
            flg_noqi = 0.0;

            // -----------------------------------*
            // * Xi0 := fdep0^2 = Chi - 1 = beta * ( Ps0 - Vbscl ) - 1 [D3]
            // *-----------------
            Xi0 = Chi - 1.0e0;
            Xi0_dVbs = beta * (Ps0_dVbs - Vbscl_dVbs);
            Xi0_dVds = beta * Ps0_dVds;
            Xi0_dVgs = beta * Ps0_dVgs;
            Xi0_dT = Chi_dT;
            Xi0p12 = sqrt(Xi0);
            T1 = 0.5e0 / Xi0p12;
            Xi0p12_dVbs = T1 * Xi0_dVbs;
            Xi0p12_dVds = T1 * Xi0_dVds;
            Xi0p12_dVgs = T1 * Xi0_dVgs;
            Xi0p12_dT = T1 * Xi0_dT;
            Xi0p32 = Xi0 * Xi0p12;
            T1 = 1.5e0 * Xi0p12;
            Xi0p32_dVbs = T1 * Xi0_dVbs;
            Xi0p32_dVds = T1 * Xi0_dVds;
            Xi0p32_dVgs = T1 * Xi0_dVgs;
            Xi0p32_dT = T1 * Xi0_dT;

            if Chi < large_arg {
                exp_Chi_dT = exp_Chi * Chi_dT;
                fs01_dT = (exp_Chi - 1.0e0) * cfs1_dT + cfs1 * exp_Chi_dT;
            } else {
                exp_bPs0_dT = exp_bPs0 * (beta_dT * Ps0 + beta * Ps0_dT);
                fs01_dT = cnst1_dT * (exp_bPs0 - exp_bVbs) + cnst1 * (exp_bPs0_dT - exp_bVbs_dT);
            }
            fs02_dT = T2 * (Chi_dT + fs01_dT);
        }
        // end of if ( Chi  ... ) block
        // -----------------------------------------------------------*
        // * - Recalculate the derivatives of fs01 and fs02.
        // * note: fs01  = cnst1 * exp( Vbs ) * ( exp( Chi ) - Chi - 1.0e0 ) ;
        // *       fs02  = sqrt( Xi0 + fs01 ) ;
        // *-----------------
        fs01_dVbs = Ps0_dVbs * fs01_dPs0 + fs01_dVbs;
        fs01_dVds = Ps0_dVds * fs01_dPs0;
        fs01_dVgs = Ps0_dVgs * fs01_dPs0;
        fs02_dVbs = Ps0_dVbs * fs02_dPs0 + fs02_dVbs;
        fs02_dVds = Ps0_dVds * fs02_dPs0;
        fs02_dVgs = Ps0_dVgs * fs02_dPs0;

        // -----------------------------------------------------------*
        // * Qb0 : Qb at source side.
        // * Qn0 : Qi at source side.
        // *-----------------

        Qb0 = cnst0 * Xi0p12;
        Qb0_dVb = cnst0 * Xi0p12_dVbs;
        Qb0_dVd = cnst0 * Xi0p12_dVds;
        Qb0_dVg = cnst0 * Xi0p12_dVgs;
        Qb0_dT = cnst0 * Xi0p12_dT + cnst0_dT * Xi0p12;

        T1 = 1.0 / (fs02 + Xi0p12);
        Qn0 = cnst0 * fs01 * T1;
        T1_dT = -T1 * T1 * (fs02_dT + Xi0p12_dT);
        Qn0_dT = cnst0 * (fs01 * T1_dT + T1 * fs01_dT) + fs01 * T1 * cnst0_dT;

        T2 = 1.0 / (fs01 + epsm10);
        Qn0_dVbs = Qn0 * (fs01_dVbs * T2 - (fs02_dVbs + Xi0p12_dVbs) * T1);
        Qn0_dVds = Qn0 * (fs01_dVds * T2 - (fs02_dVds + Xi0p12_dVds) * T1);
        Qn0_dVgs = Qn0 * (fs01_dVgs * T2 - (fs02_dVgs + Xi0p12_dVgs) * T1);

        // -----------------------------------------------------------*
        // * zone-D1 and D2
        // *-----------------
        if Chi < znbd5 {
            if Chi < znbd3 {
                // -------------------------------------------*
                // * zone-D1. (Ps0)
                // *-----------------
                flg_zone = 1.0;
                flg_noqi = 1.0;
                // * !! to be revisited !! *

                Qiu = Qn0;
                Qiu_dVbs = Qn0_dVbs;
                Qiu_dVds = Qn0_dVds;
                Qiu_dVgs = Qn0_dVgs;
                Qiu_dT = Qn0_dT;

                Qbu = Qb0;
                Qbu_dVbs = Qb0_dVb;
                Qbu_dVds = Qb0_dVd;
                Qbu_dVgs = Qb0_dVg;
                Qbu_dT = Qb0_dT;

                Qdrat = 0.5;
                Qdrat_dVbs = 0.0;
                Qdrat_dVds = 0.0;
                Qdrat_dVgs = 0.0;
                Qdrat_dT = 0.0;
                Lred = 0.0e0;
                Lred_dVbs = 0.0e0;
                Lred_dVds = 0.0e0;
                Lred_dVgs = 0.0e0;
                Lred_dT = 0.0e0;

                // * (reminder)
                // *Psdl = Psl ;
                // *Psdl_dVbs = Psl_dVbs ;
                // *Psdl_dVds = Psl_dVds ;
                // *Psdl_dVgs = Psl_dVgs ;
                // *
            } else {
                // -------------------------------------------*
                // * zone-D2 (Ps0)
                // *-----------------
                flg_zone = 2.0;
                flg_noqi = 0.0;
                // -----------------------------------------------------------*
                // * FD2 : connecting function for zone-D2.
                // * - Qiu, Qbu, Qdrat and Lred should be interpolated later.
                // *-----------------
                T1 = 1.0 / (znbd5 - znbd3);
                TX = T1 * (Chi - znbd3);
                TX_dVbs = beta * T1 * (Ps0_dVbs - Vbscl_dVbs);
                TX_dVds = beta * T1 * Ps0_dVds;
                TX_dVgs = beta * T1 * Ps0_dVgs;
                TX_dT = T1 * Chi_dT;

                FD2 = TX * TX * TX * (10.0 + TX * (-15.0 + TX * 6.0));
                T4 = TX * TX * (30.0 + TX * (-60.0 + TX * 30.0));

                FD2_dVbs = T4 * TX_dVbs;
                FD2_dVds = T4 * TX_dVds;
                FD2_dVgs = T4 * TX_dVgs;
                FD2_dT = T4 * TX_dT;
            }
            // end of zone-D2
        }

        // ---------------------------------------------------*
        // * VgVt : Vgp - Vth_qi. ( Vth_qi is Vth for Qi evaluation. )
        // *-----------------
        VgVt = Qn0 * Cox_inv;
        VgVt_dVbs = Qn0_dVbs * Cox_inv + Qn0 * Cox_inv_dVb;
        VgVt_dVds = Qn0_dVds * Cox_inv + Qn0 * Cox_inv_dVd;
        VgVt_dVgs = Qn0_dVgs * Cox_inv + Qn0 * Cox_inv_dVg;
        VgVt_dT = Qn0_dT * Cox_inv;

        // -----------------------------------------------------------*
        // * make Qi=Qd=Ids=0 if VgVt <= VgVt_small
        // *-----------------
        if VgVt <= VgVt_small {
            flg_zone = 4.0;
            flg_noqi = 1.0;
            Psl = Ps0;
            Psl_dVbs = Ps0_dVbs;
            Psl_dVds = Ps0_dVds;
            Psl_dVgs = Ps0_dVgs;
            Psl_dT = Ps0_dT;

            // * (reminder)
            // *Psdl = Psl ;
            // *Psdl_dVbs = Psl_dVbs ;
            // *Psdl_dVds = Psl_dVds ;
            // *Psdl_dVgs = Psl_dVgs ;
            // *
            Pds = 0.0;
            Pds_dVbs = 0.0;
            Pds_dVds = 0.0;
            Pds_dVgs = 0.0;
            Pds_dT = 0.0;

            Qbu = Qb0;
            Qbu_dVbs = Qb0_dVb;
            Qbu_dVds = Qb0_dVd;
            Qbu_dVgs = Qb0_dVg;
            Qbu_dT = Qb0_dT;

            Qiu = 0.0;
            Qiu_dVbs = 0.0;
            Qiu_dVds = 0.0;
            Qiu_dVgs = 0.0;
            Qiu_dT = 0.0;
            Qdrat = 0.5;
            Qdrat_dVbs = 0.0;
            Qdrat_dVds = 0.0;
            Qdrat_dVgs = 0.0;
            Qdrat_dT = 0.0;

            Lred = 0.0;
            Lred_dVbs = 0.0;
            Lred_dVds = 0.0;
            Lred_dVgs = 0.0;
            Lred_dT = 0.0;
            Ids = 0.0e0;
            Ids_dVbs = 0.0e0;
            Ids_dVds = 0.0e0;
            Ids_dVgs = 0.0e0;
            Ids_dT = 0.0e0;
            skip_1 = true; // goto end_of_part_1
        }
        if !skip_1 {
            // -----------------------------------------------------------*
            // * Start point of Psl (= Ps0 + Pds) calculation. (label)
            // *-----------------
            // start_of_Psl:
            //

            // Vdseff (begin)
            Vdsorg = Vds;

            T2 = here.qnsub_esi / (Cox * Cox);
            T4 = -2.0e0 * T2 / Cox;
            T2_dVb = T4 * Cox_dVb;
            T2_dVd = T4 * Cox_dVd;
            T2_dVg = T4 * Cox_dVg;

            T0 = Vgp - beta_inv - Vbsz;
            T0_dT = Vgp_dT - beta_inv_dT - Vbsz_dT;
            (T9, TX) = Fn_SZ(1.0e0 + 2.0e0 / T2 * T0, 1e-3);
            T3 = sqrt(T9);
            T4 = 0.5e0 / T3;
            T5 = 1.0e0 / (T2 * T2);
            T6 = T4 * 2.0e0 * T5 * TX;
            T7 = T6 * T0;
            T8 = T6 * T2;
            T3_dVb = -T2_dVb * T7 + T8 * (Vgp_dVbs - Vbsz_dVbs);
            T3_dVd = -T2_dVd * T7 + T8 * (Vgp_dVds - Vbsz_dVds);
            T3_dVg = -T2_dVg * T7 + T8 * Vgp_dVgs;
            T3_dT = T0_dT / (T2 * T3);

            T10 = Vgp + T2 * (1.0e0 - T3);
            T10_dVb = Vgp_dVbs + T2_dVb * (1.0e0 - T3) - T2 * T3_dVb;
            T10_dVd = Vgp_dVds + T2_dVd * (1.0e0 - T3) - T2 * T3_dVd;
            T10_dVg = Vgp_dVgs + T2_dVg * (1.0e0 - T3) - T2 * T3_dVg;
            T10_dT = Vgp_dT - T2 * T3_dT;
            (T10, T0) = Fn_SZ(T10, 0.01);
            T10_dVb *= T0;
            T10_dVd *= T0;
            T10_dVg *= T0;
            T10_dT *= T0;

            T1 = Vds / T10 + small;
            T2 = Fn_Pow(T1, here.ddlt - 1.0e0);
            T7 = T2 * T1;
            T0 = here.ddlt * T2 / (T10 * T10);
            T7_dVb = T0 * (-Vds * T10_dVb);
            T7_dVd = T0 * (T10 - Vds * T10_dVd);
            T7_dVg = T0 * (-Vds * T10_dVg);
            T7_dT = T0 * (-Vds * T10_dT);

            T3 = 1.0 + T7;
            T4 = Fn_Pow(T3, 1.0 / here.ddlt - 1.0);
            T6 = T4 * T3;
            T0 = T4 / here.ddlt;
            T6_dVb = T0 * T7_dVb;
            T6_dVd = T0 * T7_dVd;
            T6_dVg = T0 * T7_dVg;
            T6_dT = T0 * T7_dT;

            Vdseff = Vds / T6;
            T0 = 1.0 / (T6 * T6);
            Vdseff_dVbs = -Vds * T6_dVb * T0;
            Vdseff_dVds = (T6 - Vds * T6_dVd) * T0;
            Vdseff_dVgs = -Vds * T6_dVg * T0;
            Vdseff_dT = -Vds * T6_dT * T0;

            Vds = Vdseff;
            // Vdseff (end)

            exp_bVbsVds = exp(beta * (Vbscl - Vds));
            exp_bVbsVds_dT =
                (beta_dT * (Vbscl - Vds) + beta * (Vbscl_dT - Vdseff_dT)) * exp_bVbsVds;

            // ---------------------------------------------------*
            // * Skip Psl calculation when Vds is very small.
            // *-----------------
            if Vds <= epsm10 {
                Pds = 0.0;
                Psl = Ps0;
                flg_conv = 1.0;
                skip_2 = true; // goto start_of_loopl
            }
            if !skip_2 {
                // -----------------------------------------------------------*
                // * Initial guess for Pds ( = Psl - Ps0 ).
                // *-----------------
                if flg_pprv >= 1.0 {
                    // ---------------------------------------------------*
                    // * Use previous value.
                    // *-----------------

                    T1 = Pds_dVbs * dVbs + Pds_dVds * dVds + Pds_dVgs * dVgs;
                    Pds_ini = Pds + T1;

                    // self heating
                    T2 = here.pds_dtemp_prv * Temp_dif;
                    if fabs(T1 + T2) < dP_max {
                        Pds_ini += T2;
                    }

                    if flg_pprv == 2.0 {
                        // TX_dVxs = d^2 Pds / d Vxs^2 here
                        if Vbsc_dif2 > epsm10 {
                            TX_dVbs = (here.pds_dvbs_prv - here.pds_dvbs_prv2) / Vbsc_dif2;
                        } else {
                            TX_dVbs = 0.0;
                        }
                        if Vdsc_dif2 > epsm10 {
                            TX_dVds = (here.pds_dvds_prv - here.pds_dvds_prv2) / Vdsc_dif2;
                        } else {
                            TX_dVds = 0.0;
                        }
                        if Vgsc_dif2 > epsm10 {
                            TX_dVgs = (here.pds_dvgs_prv - here.pds_dvgs_prv2) / Vgsc_dif2;
                        } else {
                            TX_dVgs = 0.0;
                        }
                        T2 = (dVbs * dVbs) / 2.0 * TX_dVbs
                            + (dVds * dVds) / 2.0 * TX_dVds
                            + (dVgs * dVgs) / 2.0 * TX_dVgs;

                        if fabs(T2) < fabs(0.5 * T1) {
                            Pds_ini += T2;
                        } else {
                            flg_pprv = 1.0;
                        }
                    }
                    T1 = Pds_ini - Pds;
                    if T1 < -dP_max || T1 > dP_max {
                        flg_pprv = 0.0;
                    }
                    // flag changes
                }
                // end of (flg_pprv>=1) if-block
                if flg_pprv == 0.0 {
                    // ---------------------------------------------------*
                    // * Analytical initial guess.
                    // *-----------------
                    Pds_max = Fn_Max(Psl_lim - Ps0, 0.0e0);
                    (Pds_ini, T1) = Fn_SU(Vds, (1.0e0 + c_pslini_1) * Pds_max, c_pslini_2);
                    Pds_ini = Fn_Min(Pds_ini, Pds_max);
                }

                if Pds_ini < 0.0 {
                    Pds_ini = 0.0;
                } else if Pds_ini > Vds {
                    Pds_ini = Vds;
                }

                // ---------------------------------------------------*
                // * Assign initial guess.
                // *-----------------
                Pds = Pds_ini;
                Psl = Ps0 + Pds;
                TX = Vbscl + ps_conv / 2.0;
                if Psl < TX {
                    Psl = TX;
                }
                // ---------------------------------------------------*
                // * Calculation of Psl by solving Poisson eqn.
                // * (beginning of Newton loop)
                // * - Fsl : Fsl = 0 is the equation to be solved.
                // * - dPsl : correction value.
                // *-----------------
                flg_conv = 0.0;
                // ---------------------------------------------------*
                // * start of Psl calculation. (label)
                // *-----------------
            } // skip_2
            // LABEL start_of_loopl:

            lp_sl = 1.0;
            while lp_sl <= lp_sl_max + 1.0 {
                Chi = beta * (Psl - Vbscl);

                if Chi < znbd5 {
                    // -------------------------------------------*
                    // * zone-D2.  (Psl)
                    // * - Qb0 is approximated to 5-degree polynomial.
                    // *-----------------
                    fi = Chi * Chi * Chi * (cn_im53 + Chi * (cn_im54 + Chi * cn_im55));
                    fi_dChi =
                        Chi * Chi * (3.0 * cn_im53 + Chi * (4.0 * cn_im54 + Chi * 5.0 * cn_im55));

                    cfs1 = cnst1 * exp_bVbsVds;

                    fsl1 = cfs1 * fi * fi;
                    fsl1_dPsl = cfs1 * beta * 2.0 * fi * fi_dChi;

                    fb = Chi
                        * (cn_nc51
                            + Chi * (cn_nc52 + Chi * (cn_nc53 + Chi * (cn_nc54 + Chi * cn_nc55))));
                    fb_dChi = cn_nc51
                        + Chi
                            * (2.0 * cn_nc52
                                + Chi
                                    * (3.0 * cn_nc53
                                        + Chi * (4.0 * cn_nc54 + Chi * 5.0 * cn_nc55)));

                    fsl2 = sqrt(fb * fb + fsl1);
                    fsl2_dPsl = (beta * fb_dChi * 2.0 * fb + fsl1_dPsl) / (fsl2 + fsl2);
                } else {
                    // -------------------------------------------*
                    // * zone-D3.  (Psl)
                    // *-----------------
                    Rho = beta * (Psl - Vds);
                    exp_Rho = exp(Rho);

                    fsl1 = cnst1 * (exp_Rho - exp_bVbsVds);
                    fsl1_dPsl = cnst1 * beta * (exp_Rho);
                    Xil = Chi - 1.0e0;
                    fsl2 = sqrt(Xil + fsl1);
                    fsl2_dPsl = (beta + fsl1_dPsl) / (fsl2 + fsl2);
                }
                Fsl = Vgp - Psl - fac1 * fsl2;
                Fsl_dPsl = -1.0e0 - fac1 * fsl2_dPsl;

                if flg_conv == 1.0 {
                    break;
                }

                dPsl = -Fsl / Fsl_dPsl;

                // -------------------------------------------*
                // * Update Psl .
                // * - clamped to Vbscl if Psl < Vbscl .
                // *-----------------
                dPlim = 0.5 * dP_max * (1.0 + Fn_Max(1.0e0, fabs(Psl)));
                if fabs(dPsl) > dPlim {
                    dPsl = dPlim * Fn_Sgn(dPsl);
                }
                if Psl + dPsl < Ps0 {
                    dPsl = Ps0 - Psl;
                    Psl = Ps0;
                } else {
                    Psl = Psl + dPsl;
                }

                TX = Vbscl + ps_conv / 2.0;
                if Psl < TX {
                    Psl = TX;
                }

                // -------------------------------------------*
                // * Check convergence.
                // * NOTE: This condition may be too rigid.
                // *-----------------
                if fabs(dPsl) <= ps_conv && fabs(Fsl) <= gs_conv {
                    flg_conv = 1.0;
                }
                lp_sl += 1.0;
            }
            // end of Psl Newton loop

            // Reduce loop count to exclude derivative calculation sweep
            lp_sl -= 1.0;

            // -------------------------------------------*
            // * Procedure for diverged case.
            // *-----------------
            if flg_conv == 0.0 {
                // C2RS printf: fprintf ( stderr , "*** warning(HiSIM): Went Over Iteration Maximum (Psl)\n" )
                // C2RS printf: fprintf ( stderr , " Vbse   = %7.3f Vdse = %7.3f Vgse = %7.3f\n" , Vbse , Vdse , Vgse )
                if flg_info >= 2.0 {
                    // C2RS printf: printf ( "*** warning(HiSIM): Went Over Iteration Maximum (Psl)\n" )
                }
            }

            // ---------------------------------------------------*
            // * Evaluate derivatives of  Psl.
            // * - note: Here, fsl1_dVbs and fsl2_dVbs are derivatives
            // *   w.r.t. explicit Vbscl. So, Psl in the fsl1 and fsl2
            // *   expressions is regarded as a constant.
            // *-----------------
            Chi_dT = (Psl - Vbscl) * beta_dT - Vbscl_dT * beta;

            if Chi < znbd5 {
                T1 = cfs1 * beta * fi;
                fsl1_dVbs = T1 * ((Vbscl_dVbs - Vdseff_dVbs) * fi - 2.0 * fi_dChi * Vbscl_dVbs);
                fsl1_dVds = -T1 * fi * Vdseff_dVds;
                fsl1_dVgs = -T1 * fi * Vdseff_dVgs;
                cfs1_dT = exp_bVbsVds * cnst1_dT + cnst1 * exp_bVbsVds_dT;
                fsl1_dT = fi * fi * cfs1_dT + 2.0 * cfs1 * fi * fi_dChi * Chi_dT;
                T2 = 0.5 / fsl2;
                fsl2_dVbs = (-beta * fb_dChi * 2.0 * fb * Vbscl_dVbs + fsl1_dVbs) * T2;
                fsl2_dVds = fsl1_dVds * T2;
                fsl2_dVgs = fsl1_dVgs * T2;
                fsl2_dT = (2.0 * fb * fb_dChi * Chi_dT + fsl1_dT) * T2;
            } else {
                Rho_dT = beta_dT * (Psl - Vds) - beta * Vdseff_dT;
                exp_Rho_dT = Rho_dT * exp_Rho;

                T1 = cnst1 * beta;
                fsl1_dVbs =
                    -T1 * (exp_Rho * Vdseff_dVbs + (Vbscl_dVbs - Vdseff_dVbs) * exp_bVbsVds);
                fsl1_dVds = -T1 * Vdseff_dVds * (exp_Rho - exp_bVbsVds);
                fsl1_dVgs = T1 * Vdseff_dVgs * (-exp_Rho + exp_bVbsVds);
                fsl1_dT =
                    cnst1 * (exp_Rho_dT - exp_bVbsVds_dT) + cnst1_dT * (exp_Rho - exp_bVbsVds);
                T2 = 0.5e0 / fsl2;
                fsl2_dVbs = (-beta * Vbscl_dVbs + fsl1_dVbs) * T2;
                fsl2_dVds = (fsl1_dVds) * T2;
                fsl2_dVgs = (fsl1_dVgs) * T2;
                fsl2_dT = (Chi_dT + fsl1_dT) * T2;
            }

            T1 = 1.0 / Fsl_dPsl;
            Psl_dVbs = -(Vgp_dVbs - (fac1 * fsl2_dVbs + fac1_dVbs * fsl2)) * T1;
            Psl_dVds = -(Vgp_dVds - (fac1 * fsl2_dVds + fac1_dVds * fsl2)) * T1;
            Psl_dVgs = -(Vgp_dVgs - (fac1 * fsl2_dVgs + fac1_dVgs * fsl2)) * T1;
            Psl_dT = -(Vgp_dT - (fac1 * fsl2_dT + fac1_dT * fsl2)) * T1;

            Chi_dT = (Psl - Vbscl) * beta_dT + beta * (Psl_dT - Vbscl_dT);
            exp_Chi_dT = exp_Chi * Chi_dT;

            if Chi < znbd5 {
                // -------------------------------------------*
                // * zone-D1/D2. (Psl)
                // *-----------------
                Xil = fb * fb + epsm10;
                T1 = 2.0 * fb * fb_dChi * beta;
                Xil_dVbs = T1 * (Psl_dVbs - Vbscl_dVbs);
                Xil_dVds = T1 * Psl_dVds;
                Xil_dVgs = T1 * Psl_dVgs;
                Xil_dT = 2.0 * fb * fb_dChi * Chi_dT;

                Xilp12 = fb + epsm10;
                T1 = fb_dChi * beta;
                Xilp12_dVbs = T1 * (Psl_dVbs - Vbscl_dVbs);
                Xilp12_dVds = T1 * Psl_dVds;
                Xilp12_dVgs = T1 * Psl_dVgs;
                Xilp12_dT = fb_dChi * Chi_dT;
                Xilp32 = fb * fb * fb + epsm10;
                T1 = 3.0 * fb * fb * fb_dChi * beta;
                Xilp32_dVbs = T1 * (Psl_dVbs - Vbscl_dVbs);
                Xilp32_dVds = T1 * Psl_dVds;
                Xilp32_dVgs = T1 * Psl_dVgs;
                Xilp32_dT = 3.0 * fb * fb * fb_dChi * Chi_dT;
            } else {
                // -------------------------------------------*
                // * zone-D3. (Psl)
                // *-----------------

                Xil = Chi - 1.0e0;
                Xil_dVbs = beta * (Psl_dVbs - Vbscl_dVbs);
                Xil_dVds = beta * Psl_dVds;
                Xil_dVgs = beta * Psl_dVgs;
                Xil_dT = Chi_dT;
                Xilp12 = sqrt(Xil);
                T1 = 0.5e0 / Xilp12;
                Xilp12_dVbs = T1 * Xil_dVbs;
                Xilp12_dVds = T1 * Xil_dVds;
                Xilp12_dVgs = T1 * Xil_dVgs;
                Xilp12_dT = T1 * Xil_dT;

                Xilp32 = Xil * Xilp12;
                T1 = 1.5e0 * Xilp12;
                Xilp32_dVbs = T1 * Xil_dVbs;
                Xilp32_dVds = T1 * Xil_dVds;
                Xilp32_dVgs = T1 * Xil_dVgs;
                Xilp32_dT = T1 * Xil_dT;
            }

            // ---------------------------------------------------*
            // * Assign Pds.
            // *-----------------
            Pds = Psl - Ps0;

            // if ( Pds < ps_conv ) {
            if Pds < 0.0 {
                // take care of numerical noise
                Pds = 0.0;
                Psl = Ps0;
            }

            Pds_dVbs = Psl_dVbs - Ps0_dVbs;
            Pds_dVds = Psl_dVds - Ps0_dVds;
            Pds_dVgs = Psl_dVgs - Ps0_dVgs;
            Pds_dT = Psl_dT - Ps0_dT;
            // if ( Pds < ps_conv ) {
            if Pds < 0.0 {
                Pds_dVbs = 0.0;
                Pds_dVgs = 0.0;
                Psl_dVbs = Ps0_dVbs;
                Psl_dVgs = Ps0_dVgs;
                Pds_dT = 0.0;
                Psl_dT = Ps0_dT;
            }

            // Vdseff
            Vds = Vdsorg;

            // -----------------------------------------------------------*
            // * Evaluate Idd.
            // * - Eta : substantial variable of QB'/Pds and Idd/Pds.
            // * - note: Eta   = 4 * GAMMA_{hisim_0}
            // *-----------------
            T1 = beta / Xi0;
            Eta = T1 * Pds;
            T2 = Eta * beta_inv;
            Eta_dVbs = T1 * (Pds_dVbs - Xi0_dVbs * T2);
            Eta_dVds = T1 * (Pds_dVds - Xi0_dVds * T2);
            Eta_dVgs = T1 * (Pds_dVgs - Xi0_dVgs * T2);
            T1_dT = (beta_dT * Xi0 - beta * Xi0_dT) / Xi0 / Xi0;
            Eta_dT = T1_dT * Pds + T1 * Pds_dT;

            // ( Eta + 1 )^n
            Eta1 = Eta + 1.0e0;
            Eta1p12 = sqrt(Eta1);
            Eta1p32 = Eta1p12 * Eta1;
            Eta1p52 = Eta1p32 * Eta1;
            Eta1_dT = Eta_dT;
            Eta1p12_dT = 0.5e0 / Eta1p12 * Eta1_dT;
            Eta1p32_dT = Eta1p12_dT * Eta1 + Eta1p12 * Eta1_dT;
            Eta1p52_dT = Eta1p32_dT * Eta1 + Eta1p32 * Eta1_dT;
            // 1 / ( ( Eta + 1 )^n + 1 )
            Zeta12 = 1.0e0 / (Eta1p12 + 1.0e0);
            Zeta32 = 1.0e0 / (Eta1p32 + 1.0e0);
            Zeta52 = 1.0e0 / (Eta1p52 + 1.0e0);
            Zeta12_dT = -1.0e0 / (Eta1p12 + 1.0e0) / (Eta1p12 + 1.0e0) * Eta1p12_dT;
            Zeta32_dT = -1.0e0 / (Eta1p32 + 1.0e0) / (Eta1p32 + 1.0e0) * Eta1p32_dT;
            Zeta52_dT = -1.0e0 / (Eta1p52 + 1.0e0) / (Eta1p52 + 1.0e0) * Eta1p52_dT;

            // ---------------------------------------------------*
            // * F00 := PS00/Pds (n=1/2)
            // *-----------------
            F00 = Zeta12 / Xi0p12;
            T3 = -1.0 / Xi0;
            T4 = -0.5e0 / Eta1p12 * F00;
            T5 = Zeta12 * T3;
            T6 = Zeta12 * T4;
            F00_dVbs = (Xi0p12_dVbs * T5 + Eta_dVbs * T6);
            F00_dVds = (Xi0p12_dVds * T5 + Eta_dVds * T6);
            F00_dVgs = (Xi0p12_dVgs * T5 + Eta_dVgs * T6);
            F00_dT = (Zeta12_dT * Xi0p12 - Zeta12 * Xi0p12_dT) / Xi0p12 / Xi0p12;

            // ---------------------------------------------------*
            // * F10 := PS10/Pds (n=3/2)
            // *-----------------
            T1 = 3.0e0 + Eta * (3.0e0 + Eta);
            F10 = C_2o3 * Xi0p12 * Zeta32 * T1;
            T2 = 3.0e0 + Eta * 2.0e0;
            T3 = C_2o3 * T1;
            T4 = -1.5e0 * Eta1p12 * F10 + C_2o3 * Xi0p12 * T2;
            T5 = Zeta32 * T3;
            T6 = Zeta32 * T4;
            F10_dVbs = (Xi0p12_dVbs * T5 + Eta_dVbs * T6);
            F10_dVds = (Xi0p12_dVds * T5 + Eta_dVds * T6);
            F10_dVgs = (Xi0p12_dVgs * T5 + Eta_dVgs * T6);
            T1_dT = Eta_dT * (3.0e0 + Eta) + Eta * Eta_dT;
            F10_dT = C_2o3 * Xi0p12 * Zeta32 * T1_dT
                + C_2o3 * T1 * (Xi0p12 * Zeta32_dT + Zeta32 * Xi0p12_dT);

            // ---------------------------------------------------*
            // * F30 := PS30/Pds (n=5/2)
            // *-----------------
            T1 = 5e0 + Eta * (10e0 + Eta * (10e0 + Eta * (5e0 + Eta)));
            F30 = 4e0 / (15e0 * beta) * Xi0p32 * Zeta52 * T1;
            T2 = 10e0 + Eta * (20e0 + Eta * (15e0 + Eta * 4e0));
            T3 = 4e0 / (15e0 * beta) * T1;
            T4 = -(5e0 / 2e0) * Eta1p32 * F30 + 4e0 / (15e0 * beta) * Xi0p32 * T2;
            T5 = Zeta52 * T3;
            T6 = Zeta52 * T4;
            F30_dVbs = (Xi0p32_dVbs * T5 + Eta_dVbs * T6);
            F30_dVds = (Xi0p32_dVds * T5 + Eta_dVds * T6);
            F30_dVgs = (Xi0p32_dVgs * T5 + Eta_dVgs * T6);
            T1_dT = (10e0 + 20e0 * Eta + 15e0 * Eta * Eta + 4e0 * Eta * Eta * Eta) * Eta_dT;
            F30_dT = 4e0 / 15e0 * beta_inv_dT * (Xi0p32 * Zeta52 * T1)
                + 4e0 / 15e0
                    * beta_inv
                    * (Xi0p32_dT * Zeta52 * T1 + Xi0p32 * Zeta52_dT * T1 + Xi0p32 * Zeta52 * T1_dT);

            // ---------------------------------------------------*
            // * F11 := PS11/Pds.
            // *-----------------
            F11 = Ps0 * F10 + C_2o3 * beta_inv * Xilp32 - F30;
            T1 = C_2o3 * beta_inv;
            F11_dVbs = Ps0_dVbs * F10 + Ps0 * F10_dVbs + T1 * Xilp32_dVbs - F30_dVbs;
            F11_dVds = Ps0_dVds * F10 + Ps0 * F10_dVds + T1 * Xilp32_dVds - F30_dVds;
            F11_dVgs = Ps0_dVgs * F10 + Ps0 * F10_dVgs + T1 * Xilp32_dVgs - F30_dVgs;
            F11_dT =
                Ps0_dT * F10 + Ps0 * F10_dT + C_2o3 * (beta_inv_dT * Xilp32 + beta_inv * Xilp32_dT)
                    - F30_dT;

            // ---------------------------------------------------*
            // * Fdd := Idd/Pds.
            // *-----------------
            T1 = Vgp + beta_inv - 0.5e0 * (2.0e0 * Ps0 + Pds);
            T2 = -F10 + F00;
            T3 = beta * Cox;
            T4 = beta * cnst0;
            Fdd = T3 * T1 + T4 * T2;
            Fdd_dVbs = T3 * (Vgp_dVbs - Ps0_dVbs - 0.5e0 * Pds_dVbs)
                + beta * Cox_dVb * T1
                + T4 * (-F10_dVbs + F00_dVbs);
            Fdd_dVds = T3 * (Vgp_dVds - Ps0_dVds - 0.5e0 * Pds_dVds)
                + beta * Cox_dVd * T1
                + T4 * (-F10_dVds + F00_dVds);
            Fdd_dVgs = T3 * (Vgp_dVgs - Ps0_dVgs - 0.5e0 * Pds_dVgs)
                + beta * Cox_dVg * T1
                + T4 * (-F10_dVgs + F00_dVgs);
            T1_dT = Vgp_dT + beta_inv_dT - 0.5e0 * (2.0e0 * Ps0_dT + Pds_dT);
            T2_dT = -F10_dT + F00_dT;
            T3_dT = Cox * beta_dT;
            T4_dT = beta * cnst0_dT + cnst0 * beta_dT;
            Fdd_dT = T1 * T3_dT + T3 * T1_dT + T2 * T4_dT + T4 * T2_dT;
            // ---------------------------------------------------*
            // *  Idd:
            // *-----------------
            Idd = Pds * Fdd;
            Idd_dVbs = Pds_dVbs * Fdd + Pds * Fdd_dVbs;
            Idd_dVds = Pds_dVds * Fdd + Pds * Fdd_dVds;
            Idd_dVgs = Pds_dVgs * Fdd + Pds * Fdd_dVgs;
            Idd_dT = Fdd * Pds_dT + Pds * Fdd_dT;

            // -----------------------------------------------------------*
            // * Skip CLM and integrated charges if zone==D1
            // *-----------------
            if flg_zone == 1.0 {
                skip_3 = true; // goto start_of_mobility
            }
            if !skip_3 {
                // -----------------------------------------------------------*
                // * Channel Length Modulation. Lred: \Delta L
                // *-----------------
                if pParam.clm2 < epsm10 && pParam.clm3 < epsm10 {
                    Lred = 0.0e0;
                    Lred_dVbs = 0.0e0;
                    Lred_dVds = 0.0e0;
                    Lred_dVgs = 0.0e0;
                    Lred_dT = 0.0e0;

                    Psdl = Psl;
                    Psdl_dVbs = Psl_dVbs;
                    Psdl_dVds = Psl_dVds;
                    Psdl_dVgs = Psl_dVgs;
                    Psdl_dT = Psl_dT;

                    if Psdl > Ps0 + Vds - epsm10 {
                        Psdl = Ps0 + Vds - epsm10;
                        Psdl_dVbs = Ps0_dVbs;
                        Psdl_dVds = Ps0_dVds + 1.0;
                        Psdl_dVgs = Ps0_dVgs;
                        Psdl_dT = Ps0_dT;
                    }
                } else {
                    T1 = here.wdpl;
                    T8 = sqrt(Psl - Vbscl);
                    Wd = T1 * T8;
                    T9 = 0.5 * T1 / T8;
                    Wd_dVbs = T9 * (Psl_dVbs - Vbscl_dVbs);
                    Wd_dVds = T9 * Psl_dVds;
                    Wd_dVgs = T9 * Psl_dVgs;
                    Wd_dT = T9 * Psl_dT;

                    T0 = 1.0 / Wd;
                    T1 = Qn0 * T0;
                    T2 = pParam.clm3 * T1;
                    T3 = pParam.clm3 * T0;
                    T2_dVb = T3 * (Qn0_dVbs - T1 * Wd_dVbs);
                    T2_dVd = T3 * (Qn0_dVds - T1 * Wd_dVds);
                    T2_dVg = T3 * (Qn0_dVgs - T1 * Wd_dVgs);
                    T2_dT = T3 * (Qn0_dT - T1 * Wd_dT);

                    T5 = pParam.clm2 * q_Nsub + T2;
                    T1 = 1.0 / T5;
                    T4 = C_ESI * T1;
                    T4_dVb = -T4 * T2_dVb * T1;
                    T4_dVd = -T4 * T2_dVd * T1;
                    T4_dVg = -T4 * T2_dVg * T1;
                    T4_dT = -T4 * T2_dT * T1;

                    T1 = (1.0e0 - pParam.clm1);
                    Psdl = pParam.clm1 * (Vds + Ps0) + T1 * Psl;
                    Psdl_dVbs = pParam.clm1 * Ps0_dVbs + T1 * Psl_dVbs;
                    Psdl_dVds = pParam.clm1 * (1.0 + Ps0_dVds) + T1 * Psl_dVds;
                    Psdl_dVgs = pParam.clm1 * Ps0_dVgs + T1 * Psl_dVgs;
                    Psdl_dT = pParam.clm1 * Ps0_dT + T1 * Psl_dT;

                    if Psdl > Ps0 + Vds - epsm10 {
                        Psdl = Ps0 + Vds - epsm10;
                        Psdl_dVbs = Ps0_dVbs;
                        Psdl_dVds = Ps0_dVds + 1.0;
                        Psdl_dVgs = Ps0_dVgs;
                        Psdl_dT = Ps0_dT;
                    }
                    T6 = Psdl - Psl;
                    T6_dVb = Psdl_dVbs - Psl_dVbs;
                    T6_dVd = Psdl_dVds - Psl_dVds;
                    T6_dVg = Psdl_dVgs - Psl_dVgs;
                    T6_dT = Psdl_dT - Psl_dT;

                    T3 = beta * Qn0;
                    T1 = 1.0 / T3;
                    T5 = Idd * T1;
                    T3_dT = beta * Qn0_dT + beta_dT * Qn0;
                    T1_dT = -T1 * T1 * T3_dT;
                    T5_dT = Idd_dT * T1 + Idd * T1_dT;
                    T2 = T5 * beta;
                    T5_dVb = (Idd_dVbs - T2 * Qn0_dVbs) * T1;
                    T5_dVd = (Idd_dVds - T2 * Qn0_dVds) * T1;
                    T5_dVg = (Idd_dVgs - T2 * Qn0_dVgs) * T1;
                    T10 = q_Nsub / C_ESI;
                    T1 = 1.0e5;
                    T2 = 1.0 / Leff;
                    T11 = (2.0 * T5 + 2.0 * T10 * T6 * T4 + T1 * T4) * T2;
                    T3 = T2 * T4;
                    T7 = T11 * T4;
                    T7_dVb = (2.0 * T5_dVb + 2.0 * T10 * (T6_dVb * T4 + T6 * T4_dVb) + T1 * T4_dVb)
                        * T3
                        + T11 * T4_dVb;
                    T7_dVd = (2.0 * T5_dVd + 2.0 * T10 * (T6_dVd * T4 + T6 * T4_dVd) + T1 * T4_dVd)
                        * T3
                        + T11 * T4_dVd;
                    T7_dVg = (2.0 * T5_dVg + 2.0 * T10 * (T6_dVg * T4 + T6 * T4_dVg) + T1 * T4_dVg)
                        * T3
                        + T11 * T4_dVg;
                    T7_dT = (2.0 * T5_dT + 2.0 * T10 * (T6_dT * T4 + T6 * T4_dT) + T1 * T4_dT) * T3
                        + T11 * T4_dT;

                    T11 = 4.0 * (2.0 * T10 * T6 + T1);
                    T1 = 8.0 * T10 * T4 * T4;
                    T2 = 2.0 * T11 * T4;
                    T8 = T11 * T4 * T4;
                    T8_dVb = (T1 * T6_dVb + T2 * T4_dVb);
                    T8_dVd = (T1 * T6_dVd + T2 * T4_dVd);
                    T8_dVg = (T1 * T6_dVg + T2 * T4_dVg);
                    T8_dT = (T1 * T6_dT + T2 * T4_dT);

                    T9 = sqrt(T7 * T7 + T8);
                    T1 = 1.0 / T9;
                    T2 = T7 * T1;
                    T3 = 0.5 * T1;
                    T9_dVb = (T2 * T7_dVb + T3 * T8_dVb);
                    T9_dVd = (T2 * T7_dVd + T3 * T8_dVd);
                    T9_dVg = (T2 * T7_dVg + T3 * T8_dVg);
                    T9_dT = (T2 * T7_dT + T3 * T8_dT);

                    Lred = 0.5 * (-T7 + T9);
                    Lred_dVbs = 0.5 * (-T7_dVb + T9_dVb);
                    Lred_dVds = 0.5 * (-T7_dVd + T9_dVd);
                    Lred_dVgs = 0.5 * (-T7_dVg + T9_dVg);
                    Lred_dT = 0.5 * (-T7_dT + T9_dT);
                    // ---------------------------------------------------*
                    // * Modify Lred for symmetry.
                    // *-----------------
                    T1 = Lred;
                    Lred = FMDVDS * T1;
                    Lred_dVbs = FMDVDS_dVbs * T1 + FMDVDS * Lred_dVbs;
                    Lred_dVds = FMDVDS_dVds * T1 + FMDVDS * Lred_dVds;
                    Lred_dVgs = FMDVDS_dVgs * T1 + FMDVDS * Lred_dVgs;
                    Lred_dT = FMDVDS * Lred_dT;
                }

                // CLM5 & CLM6
                Lred *= here.clmmod;
                Lred_dVbs *= here.clmmod;
                Lred_dVds *= here.clmmod;
                Lred_dVgs *= here.clmmod;
                Lred_dT *= here.clmmod;

                // ---------------------------------------------------*
                // * Qbu : -Qb in unit area.
                // *-----------------
                T1 = Vgp + beta_inv;
                T2 = T1 * F10 - F11;
                T1_dT = Vgp_dT + beta_inv_dT;
                T2_dT = T1_dT * F10 + T1 * F10_dT - F11_dT;

                Qbnm = cnst0 * (cnst0 * (1.5e0 - (Xi0 + 1.0e0) - 0.5e0 * beta * Pds) + Cox * T2);
                Qbnm_dVbs = cnst0
                    * (cnst0 * (-Xi0_dVbs - 0.5e0 * beta * Pds_dVbs)
                        + Cox * (Vgp_dVbs * F10 + T1 * F10_dVbs - F11_dVbs)
                        + Cox_dVb * T2);
                Qbnm_dVds = cnst0
                    * (cnst0 * (-Xi0_dVds - 0.5e0 * beta * Pds_dVds)
                        + Cox * (Vgp_dVds * F10 + T1 * F10_dVds - F11_dVds)
                        + Cox_dVd * T2);
                Qbnm_dVgs = cnst0
                    * (cnst0 * (-Xi0_dVgs - 0.5e0 * beta * Pds_dVgs)
                        + Cox * (Vgp_dVgs * F10 + T1 * F10_dVgs - F11_dVgs)
                        + Cox_dVg * T2);
                Qbnm_dT = cnst0_dT
                    * (cnst0 * (1.5e0 - (Xi0 + 1.0e0) - 0.5e0 * beta * Pds) + Cox * T2)
                    + cnst0
                        * (cnst0_dT * (1.5e0 - (Xi0 + 1.0e0) - 0.5e0 * beta * Pds)
                            + cnst0 * (-Xi0_dT - 0.5 * beta_dT * Pds - 0.5 * beta * Pds_dT)
                            + Cox * T2_dT);

                T1 = beta;
                Qbu = T1 * Qbnm / Fdd;
                T2 = T1 / (Fdd * Fdd);
                Qbu_dVbs = T2 * (Fdd * Qbnm_dVbs - Qbnm * Fdd_dVbs);
                Qbu_dVds = T2 * (Fdd * Qbnm_dVds - Qbnm * Fdd_dVds);
                Qbu_dVgs = T2 * (Fdd * Qbnm_dVgs - Qbnm * Fdd_dVgs);
                T1_dT = beta_dT;
                Qbu_dT = (Fdd * (T1_dT * Qbnm + T1 * Qbnm_dT) - T1 * Qbnm * Fdd_dT) / (Fdd * Fdd);

                // ---------------------------------------------------*
                // * preparation for Qi and Qd.
                // * - DtPds: Delta * Pds ;
                // * - Achi: (1+Delta) * Pds ;
                // *-----------------
                T1 = 2.0e0 * fac1;
                DtPds = T1 * (F10 - Xi0p12);
                T2 = 2.0 * (F10 - Xi0p12);
                DtPds_dVbs = T1 * (F10_dVbs - Xi0p12_dVbs) + T2 * fac1_dVbs;
                DtPds_dVds = T1 * (F10_dVds - Xi0p12_dVds) + T2 * fac1_dVds;
                DtPds_dVgs = T1 * (F10_dVgs - Xi0p12_dVgs) + T2 * fac1_dVgs;
                T1_dT = 2.0e0 * fac1_dT;
                DtPds_dT = T1_dT * (F10 - Xi0p12) + T1 * (F10_dT - Xi0p12_dT);

                Achi = Pds + DtPds;
                Achi_dVbs = Pds_dVbs + DtPds_dVbs;
                Achi_dVds = Pds_dVds + DtPds_dVds;
                Achi_dVgs = Pds_dVgs + DtPds_dVgs;
                Achi_dT = Pds_dT + DtPds_dT;
                // -----------------------------------------------------------*
                // * Alpha : parameter to evaluate charges.
                // * - Achi: (1+Delta) * Pds ;
                // * - clamped to 0 if Alpha < 0.
                // *-----------------
                T1 = 1.0 / VgVt;
                T2 = Achi * T1;
                T3 = 1.0e0 - T2;
                TX = 1.0 - T3;
                (TY, T4) = Fn_CP(TX, 1.0, 4.0);
                Alpha = 1.0 - TY;
                T5 = T1 * T4;
                Alpha_dVbs = -(Achi_dVbs - T2 * VgVt_dVbs) * T5;
                Alpha_dVds = -(Achi_dVds - T2 * VgVt_dVds) * T5;
                Alpha_dVgs = -(Achi_dVgs - T2 * VgVt_dVgs) * T5;
                Alpha_dT = -(Achi_dT - T2 * VgVt_dT) * T5;

                // -----------------------------------------------------------*
                // * Qiu : -Qi in unit area.
                // *-----------------

                Qinm = 1.0e0 + Alpha * (1.0e0 + Alpha);
                T1 = 1.0e0 + Alpha + Alpha;
                Qinm_dVbs = Alpha_dVbs * T1;
                Qinm_dVds = Alpha_dVds * T1;
                Qinm_dVgs = Alpha_dVgs * T1;
                Qinm_dT = Alpha_dT * T1;
                Qidn = Fn_Max(1.0e0 + Alpha, epsm10);
                Qidn_dVbs = Alpha_dVbs;
                Qidn_dVds = Alpha_dVds;
                Qidn_dVgs = Alpha_dVgs;
                Qidn_dT = Alpha_dT;
                T1 = C_2o3 * VgVt * Qinm / Qidn;
                Qiu = T1 * Cox;
                T2 = 1.0 / VgVt;
                T3 = 1.0 / Qinm;
                T4 = 1.0 / Qidn;
                Qiu_dVbs = Qiu * (VgVt_dVbs * T2 + Qinm_dVbs * T3 - Qidn_dVbs * T4) + T1 * Cox_dVb;
                Qiu_dVds = Qiu * (VgVt_dVds * T2 + Qinm_dVds * T3 - Qidn_dVds * T4) + T1 * Cox_dVd;
                Qiu_dVgs = Qiu * (VgVt_dVgs * T2 + Qinm_dVgs * T3 - Qidn_dVgs * T4) + T1 * Cox_dVg;
                T1_dT = C_2o3 * (Qidn * (VgVt_dT * Qinm + VgVt * Qinm_dT) - Qidn_dT * VgVt * Qinm)
                    / (Qidn * Qidn);
                Qiu_dT = Cox * T1_dT;
                // -----------------------------------------------------------*
                // * Qdrat : Qd/Qi
                // *-----------------
                Qdnm = 0.5e0 + Alpha;
                Qdnm_dVbs = Alpha_dVbs;
                Qdnm_dVds = Alpha_dVds;
                Qdnm_dVgs = Alpha_dVgs;
                Qdnm_dT = Alpha_dT;
                Qddn = Qidn * Qinm;
                Qddn_dVbs = Qidn_dVbs * Qinm + Qidn * Qinm_dVbs;
                Qddn_dVds = Qidn_dVds * Qinm + Qidn * Qinm_dVds;
                Qddn_dVgs = Qidn_dVgs * Qinm + Qidn * Qinm_dVgs;
                Qddn_dT = Qidn_dT * Qinm + Qidn * Qinm_dT;
                Quot = 0.4e0 * Qdnm / Qddn;
                Qdrat = 0.6e0 - Quot;
                if Qdrat <= 0.5e0 {
                    T1 = 1.0 / Qddn;
                    T2 = 1.0 / Qdnm;
                    Qdrat_dVbs = Quot * (Qddn_dVbs * T1 - Qdnm_dVbs * T2);
                    Qdrat_dVds = Quot * (Qddn_dVds * T1 - Qdnm_dVds * T2);
                    Qdrat_dVgs = Quot * (Qddn_dVgs * T1 - Qdnm_dVgs * T2);
                    Qdrat_dT = Quot * (Qddn_dT * T1 - Qdnm_dT * T2);
                } else {
                    Qdrat = 0.5e0;
                    Qdrat_dVbs = 0.0e0;
                    Qdrat_dVds = 0.0e0;
                    Qdrat_dVgs = 0.0e0;
                    Qdrat_dT = 0.0e0;
                }

                // -----------------------------------------------------------*
                // * Interpolate charges and CLM for zone-D2.
                // *-----------------

                if flg_zone == 2.0 {
                    T1 = Qbu;
                    Qbu = FD2 * Qbu + (1.0 - FD2) * Qb0;
                    Qbu_dVbs =
                        FD2 * Qbu_dVbs + FD2_dVbs * T1 + (1.0 - FD2) * Qb0_dVb - FD2_dVbs * Qb0;
                    Qbu_dVds =
                        FD2 * Qbu_dVds + FD2_dVds * T1 + (1.0 - FD2) * Qb0_dVd - FD2_dVds * Qb0;
                    Qbu_dVgs =
                        FD2 * Qbu_dVgs + FD2_dVgs * T1 + (1.0 - FD2) * Qb0_dVg - FD2_dVgs * Qb0;
                    Qbu_dT = FD2 * Qbu_dT + FD2_dT * T1 + (1.0 - FD2) * Qb0_dT - FD2_dT * Qb0;

                    if Qbu < 0.0 {
                        Qbu = 0.0;
                        Qbu_dVbs = 0.0;
                        Qbu_dVds = 0.0;
                        Qbu_dVgs = 0.0;
                        Qbu_dT = 0.0;
                    }
                    T1 = Qiu;
                    Qiu = FD2 * Qiu + (1.0 - FD2) * Qn0;
                    Qiu_dVbs =
                        FD2 * Qiu_dVbs + FD2_dVbs * T1 + (1.0 - FD2) * Qn0_dVbs - FD2_dVbs * Qn0;
                    Qiu_dVds =
                        FD2 * Qiu_dVds + FD2_dVds * T1 + (1.0 - FD2) * Qn0_dVds - FD2_dVds * Qn0;
                    Qiu_dVgs =
                        FD2 * Qiu_dVgs + FD2_dVgs * T1 + (1.0 - FD2) * Qn0_dVgs - FD2_dVgs * Qn0;
                    Qiu_dT = FD2 * Qiu_dT + FD2_dT * T1 + (1.0 - FD2) * Qn0_dT - FD2_dT * Qn0;

                    if Qiu < 0.0 {
                        Qiu = 0.0;
                        Qiu_dVbs = 0.0;
                        Qiu_dVds = 0.0;
                        Qiu_dVgs = 0.0;
                        Qiu_dT = 0.0;
                    }

                    T1 = Qdrat;
                    Qdrat = FD2 * Qdrat + (1.0 - FD2) * 0.5e0;
                    Qdrat_dVbs = FD2 * Qdrat_dVbs + FD2_dVbs * T1 - FD2_dVbs * 0.5e0;
                    Qdrat_dVds = FD2 * Qdrat_dVds + FD2_dVds * T1 - FD2_dVds * 0.5e0;
                    Qdrat_dVgs = FD2 * Qdrat_dVgs + FD2_dVgs * T1 - FD2_dVgs * 0.5e0;
                    Qdrat_dT = FD2 * Qdrat_dT + FD2_dT * T1 - FD2_dT * 0.5e0;

                    // note: Lred=0 in zone-D1
                    T1 = Lred;
                    Lred = FD2 * Lred;
                    Lred_dVbs = FD2 * Lred_dVbs + FD2_dVbs * T1;
                    Lred_dVds = FD2 * Lred_dVds + FD2_dVds * T1;
                    Lred_dVgs = FD2 * Lred_dVgs + FD2_dVgs * T1;
                    Lred_dT = FD2 * Lred_dT + FD2_dT * T1;
                }
                // end of flg_zone==2 if-block
            } // skip_3
            // LABEL start_of_mobility:

            Lch = Leff - Lred;
            if Lch < 1.0e-9 {
                // C2RS printf: fprintf ( stderr , "*** warning(HiSIM): actual channel length is too small. (Lch=%e[m])\n" , Lch )
                // C2RS printf: fprintf ( stderr , "                    CLM5 and/or CLM6 might be too large.\n" )
                Lch = 1.0e-9;
                Lch_dVgs = 0.0;
                Lch_dVds = Lch_dVgs;
                Lch_dVbs = Lch_dVds;
                Lch_dT = 0.0;
            } else {
                Lch_dVbs = -Lred_dVbs;
                Lch_dVds = -Lred_dVds;
                Lch_dVgs = -Lred_dVgs;
                Lch_dT = -Lred_dT;
            }

            // -----------------------------------------------------------*
            // * Muun : universal mobility.  (CGS unit)
            // *-----------------

            T1 = here.ndep_o_esi;
            T2 = here.ninv_o_esi;

            T0 = here.ninvd;
            T4 = 1.0 + (Psl - Ps0) * T0;
            T4_dVb = (Psl_dVbs - Ps0_dVbs) * T0;
            T4_dVd = (Psl_dVds - Ps0_dVds) * T0;
            T4_dVg = (Psl_dVgs - Ps0_dVgs) * T0;
            T4_dT = (Psl_dT - Ps0_dT) * T0 + (Psl - Ps0) * ninvd_dT;
            T5 = T1 * Qbu + T2 * Qiu;
            T5_dVb = T1 * Qbu_dVbs + T2 * Qiu_dVbs;
            T5_dVd = T1 * Qbu_dVds + T2 * Qiu_dVds;
            T5_dVg = T1 * Qbu_dVgs + T2 * Qiu_dVgs;
            T5_dT = T1 * Qbu_dT + T2 * Qiu_dT;

            T3 = T5 / T4;
            T3_dVb = (-T4_dVb * T5 + T4 * T5_dVb) / T4 / T4;
            T3_dVd = (-T4_dVd * T5 + T4 * T5_dVd) / T4 / T4;
            T3_dVg = (-T4_dVg * T5 + T4 * T5_dVg) / T4 / T4;
            T3_dT = (-T4_dT * T5 + T4 * T5_dT) / T4 / T4;

            Eeff = T3;
            Eeff_dVbs = T3_dVb;
            Eeff_dVds = T3_dVd;
            Eeff_dVgs = T3_dVg;
            Eeff_dT = T3_dT;

            T5 = Fn_Pow(Eeff, model.mueph0 - 1.0e0);
            T8 = T5 * Eeff;
            T7 = Fn_Pow(Eeff, here.muesr - 1.0e0);
            T6 = T7 * Eeff;
            T8_dT = model.mueph0 * T5 * Eeff_dT;
            T6_dT = here.muesr * T7 * Eeff_dT;

            T9 = C_QE * C_m2cm_p2;
            Rns = Qiu / T9;
            Rns_dT = Qiu_dT / T9;

            T1 = 1.0e0 / (pParam.muecb0 + pParam.muecb1 * Rns / 1.0e11)
                + here.mphn0 * T8
                + T6 / pParam.muesr1;

            T1_dT = -1.0e0
                / (pParam.muecb0 + pParam.muecb1 * Rns / 1.0e11)
                / (pParam.muecb0 + pParam.muecb1 * Rns / 1.0e11)
                * pParam.muecb1
                * Rns_dT
                / 1.0e11
                + here.mphn0 * T8_dT
                + mphn0_dT * T8
                + T6_dT / pParam.muesr1;

            Muun = 1.0e0 / T1;
            Muun_dT = -Muun / T1 * T1_dT;

            T1 = 1.0e0 / (T1 * T1);
            T2 = pParam.muecb0 + pParam.muecb1 * Rns / 1.0e11;
            T2 = 1.0e0 / (T2 * T2);
            T3 = here.mphn1 * T5;
            T4 = here.muesr * T7 / pParam.muesr1;
            T5 = -1.0e-11 * pParam.muecb1 / C_QE * T2 / C_m2cm_p2;
            Muun_dVbs = -(T5 * Qiu_dVbs + Eeff_dVbs * T3 + Eeff_dVbs * T4) * T1;
            Muun_dVds = -(T5 * Qiu_dVds + Eeff_dVds * T3 + Eeff_dVds * T4) * T1;
            Muun_dVgs = -(T5 * Qiu_dVgs + Eeff_dVgs * T3 + Eeff_dVgs * T4) * T1;

            // Change to MKS unit
            Muun /= C_m2cm_p2;
            Muun_dT /= C_m2cm_p2;
            Muun_dVbs /= C_m2cm_p2;
            Muun_dVds /= C_m2cm_p2;
            Muun_dVgs /= C_m2cm_p2;

            // -----------------------------------------------------------*
            // * Mu : mobility
            // *-----------------
            T2 = beta * (Qn0 + small) * Lch;

            T1 = 1.0e0 / T2;
            T3 = T1 * T1;
            T4 = -beta * T3;
            T5 = T4 * Lch;
            T6 = T4 * (Qn0 + small);
            T1_dVb = (T5 * Qn0_dVbs + T6 * Lch_dVbs);
            T1_dVd = (T5 * Qn0_dVds + T6 * Lch_dVds);
            T1_dVg = (T5 * Qn0_dVgs + T6 * Lch_dVgs);
            T2_dT =
                beta_dT * (Qn0 + small) * Lch + beta * Qn0_dT * Lch + beta * (Qn0 + small) * Lch_dT;
            T1_dT = -T1 / T2 * T2_dT;

            TY = Idd * T1;
            TY_dVbs = Idd_dVbs * T1 + Idd * T1_dVb;
            TY_dVds = Idd_dVds * T1 + Idd * T1_dVd;
            TY_dVgs = Idd_dVgs * T1 + Idd * T1_dVg;
            TY_dT = Idd_dT * T1 + Idd * T1_dT;

            T2 = 0.2 * Vmax / Muun;
            T3 = -T2 / Muun;
            T2_dVb = T3 * Muun_dVbs;
            T2_dVd = T3 * Muun_dVds;
            T2_dVg = T3 * Muun_dVgs;
            T2_dT = 0.2 * (Vmax_dT * Muun - Muun_dT * Vmax) / (Muun * Muun);

            Ey = sqrt(TY * TY + T2 * T2);
            T4 = 1.0 / Ey;
            Ey_dVbs = T4 * (TY * TY_dVbs + T2 * T2_dVb);
            Ey_dVds = T4 * (TY * TY_dVds + T2 * T2_dVd);
            Ey_dVgs = T4 * (TY * TY_dVgs + T2 * T2_dVg);
            Ey_dT = T4 * (TY * TY_dT + T2 * T2_dT);

            Em = Muun * Ey;
            Em_dVbs = Muun_dVbs * Ey + Muun * Ey_dVbs;
            Em_dVds = Muun_dVds * Ey + Muun * Ey_dVds;
            Em_dVgs = Muun_dVgs * Ey + Muun * Ey_dVgs;
            Em_dT = Ey * Muun_dT + Ey_dT * Muun;
            T1 = Em / Vmax;
            T1_dT = (Em_dT * Vmax - Vmax_dT * Em) / (Vmax * Vmax);

            // note: model->HSMHV_bb = 2 (electron) ;1 (hole)
            if 1.0e0 - epsm10 <= model.bb && model.bb <= 1.0e0 + epsm10 {
                T3 = 1.0e0;
                T3_dT = 0.0e0;
            } else if 2.0e0 - epsm10 <= model.bb && model.bb <= 2.0e0 + epsm10 {
                T3 = T1;
                T3_dT = T1_dT;
            } else {
                T3 = Fn_Pow(T1, model.bb - 1.0e0);
                T3_dT = (model.bb - 1.0e0) * Fn_Pow(T1, model.bb - 2.0e0) * T1_dT;
            }
            T2 = T1 * T3;
            T4 = 1.0e0 + T2;
            T2_dT = T1 * T3_dT + T3 * T1_dT;
            T4_dT = T2_dT;

            if 1.0e0 - epsm10 <= model.bb && model.bb <= 1.0e0 + epsm10 {
                T5 = 1.0 / T4;
                T6 = T5 / T4;
                T5_dT = -T5 * T5 * T4_dT;
                T6_dT = T5 * T5 * (T5_dT * T4 - T5 * T4_dT);
            } else if 2.0e0 - epsm10 <= model.bb && model.bb <= 2.0e0 + epsm10 {
                T5 = 1.0 / sqrt(T4);
                T6 = T5 / T4;
                T5_dT = -0.5e0 / (T4 * sqrt(T4)) * T4_dT;
                T6_dT = (T5_dT * T4 - T5 * T4_dT) / T4 / T4;
            } else {
                T6 = Fn_Pow(T4, (-1.0e0 / model.bb - 1.0e0));
                T5 = T4 * T6;
                T6_dT =
                    (-1.0e0 / model.bb - 1.0e0) * Fn_Pow(T4, (-1.0e0 / model.bb - 2.0e0)) * T4_dT;
                T5_dT = T4_dT * T6 + T4 * T6_dT;
            }

            T7 = Muun / Vmax * T6 * T3;

            Mu = Muun * T5;
            Mu_dVbs = Muun_dVbs * T5 - T7 * Em_dVbs;
            Mu_dVds = Muun_dVds * T5 - T7 * Em_dVds;
            Mu_dVgs = Muun_dVgs * T5 - T7 * Em_dVgs;
            Mu_dT = Muun_dT * T5 + Muun * T5_dT;

            // end_of_mobility :
            //
            // -----------------------------------------------------------*
            // * Ids: channel current.
            // *-----------------
            betaWL = here.weff_nf * beta_inv / Lch;
            T1 = -betaWL / Lch;
            betaWL_dVbs = T1 * Lch_dVbs;
            betaWL_dVds = T1 * Lch_dVds;
            betaWL_dVgs = T1 * Lch_dVgs;
            betaWL_dT = here.weff_nf * (beta_inv_dT * Lch - beta_inv * Lch_dT) / (Lch * Lch);

            Ids0 = betaWL * Idd * Mu;
            T1 = betaWL * Idd;
            T2 = Idd * Mu;
            T3 = Mu * betaWL;
            Ids0_dVbs = T3 * Idd_dVbs + T1 * Mu_dVbs + T2 * betaWL_dVbs;
            Ids0_dVds = T3 * Idd_dVds + T1 * Mu_dVds + T2 * betaWL_dVds;
            Ids0_dVgs = T3 * Idd_dVgs + T1 * Mu_dVgs + T2 * betaWL_dVgs;
            Ids0_dT = T3 * Idd_dT + T1 * Mu_dT + T2 * betaWL_dT;

            // note: rpock procedure was removed.
            if flg_rsrd == 2.0 || flg_rsrd == 3.0 {
                if model.rd20 > 0.0 {
                    T4 = here.rd23;
                    T1 = pParam.rd24 * (Vgse - model.rd25);
                    T1_dVg = pParam.rd24;
                    (T2, T0) = Fn_SL(T1, T4, delta_rd);
                    T2_dVg = T1_dVg * T0;
                    T3 = T4 * (model.rd20 + 1.0);
                    (T7, T0) = Fn_SU(T2, T3, delta_rd);
                    T7_dVg = T2_dVg * T0;
                } else {
                    T7 = here.rd23;
                    T7_dVg = 0.0e0;
                }

                // after testing we can remove Vdse_eff_dVbs, Vdse_eff_dVds, Vdse_eff_dVgs
                // and Vdse_eff_dVbse, Vdse_eff_dVgse
                if Vdse >= 0.0 {
                    Vdse_eff = Vdse;
                    // Vdse_eff_dVbs  = 0.0 ;
                    // Vdse_eff_dVds  = 0.0 ;
                    // Vdse_eff_dVgs  = 0.0 ;
                    // Vdse_eff_dVbse = 0.0 ;
                    Vdse_eff_dVdse = 1.0;
                    // Vdse_eff_dVgse = 0.0 ;
                } else {
                    Vdse_eff = 0.0;
                    // Vdse_eff_dVbs  = 0.0 ;
                    // Vdse_eff_dVds  = 0.0 ;
                    // Vdse_eff_dVgs  = 0.0 ;
                    // Vdse_eff_dVbse = 0.0 ;
                    Vdse_eff_dVdse = 0.0;
                    // Vdse_eff_dVgse = 0.0 ;
                }
                // smoothing of Ra for Vdse_eff close to zero
                // ... smoothing parameter is Ra_N
                if Vdse_eff < Ra_N * small2 {
                    Ra_alpha = pow(Ra_N + 1.0, model.rd21 - 1.0)
                        * (Ra_N + 1.0 - 0.5 * model.rd21 * Ra_N)
                        * pow(small2, model.rd21);
                    Ra_beta = 0.5 * model.rd21 * pow(Ra_N + 1.0, model.rd21 - 1.0) / Ra_N
                        * pow(small2, model.rd21 - 2.0);
                    T1 = Ra_alpha + Ra_beta * Vdse_eff * Vdse_eff;
                    T1_dVdse_eff = 2.0 * Ra_beta * Vdse_eff;
                } else {
                    T1 = pow(Vdse_eff + small2, model.rd21);
                    T1_dVdse_eff = model.rd21 * pow(Vdse_eff + small2, model.rd21 - 1.0);
                }

                T9 = pow(Vdse_eff + small2, model.rd22d);
                T9_dVdse_eff = model.rd22d * pow(Vdse_eff + small2, model.rd22d - 1.0);

                Ra = (T7 * T1 + Vbse * pParam.rd22 * T9) / here.weff_nf;
                Ra_dVdse_eff =
                    (T7 * T1_dVdse_eff + Vbse * pParam.rd22 * T9_dVdse_eff) / here.weff_nf;
                Ra_dVbs = Ra_dVdse_eff * Vdse_eff_dVbs;
                Ra_dVds = Ra_dVdse_eff * Vdse_eff_dVds;
                Ra_dVgs = Ra_dVdse_eff * Vdse_eff_dVgs + T7_dVg * T1 / here.weff_nf;
                Ra_dVbse = Ra_dVdse_eff * Vdse_eff_dVbse + pParam.rd22 * T9 / here.weff_nf;
                Ra_dVdse = Ra_dVdse_eff * Vdse_eff_dVdse;
                Ra_dVgse = Ra_dVdse_eff * Vdse_eff_dVgse;

                T0 = Ra * Ids0;
                T0_dVb = Ra_dVbs * Ids0 + Ra * Ids0_dVbs;
                T0_dVd = Ra_dVds * Ids0 + Ra * Ids0_dVds;
                T0_dVg = Ra_dVgs * Ids0 + Ra * Ids0_dVgs;
                T0_dT = Ra * Ids0_dT;

                T1 = Vds + small;
                T2 = 1.0 / T1;
                T3 = 1.0 + T0 * T2;
                T3_dVb = T0_dVb * T2;
                T3_dVd = (T0_dVd * T1 - T0) * T2 * T2;
                T3_dVg = T0_dVg * T2;
                T3_dT = T0_dT * T2;

                T4 = 1.0 / T3;
                Ids = Ids0 * T4;
                T5 = T4 * T4;
                Ids_dVbs = (Ids0_dVbs * T3 - Ids0 * T3_dVb) * T5;
                Ids_dVds = (Ids0_dVds * T3 - Ids0 * T3_dVd) * T5;
                Ids_dVgs = (Ids0_dVgs * T3 - Ids0 * T3_dVg) * T5;
                Ids_dT = (Ids0_dT * T3 - Ids0 * T3_dT) * T5;
                Ids_dRa = -Ids * Ids / (Vds + small);
            } else {
                Ids = Ids0;
                Ids_dVbs = Ids0_dVbs;
                Ids_dVds = Ids0_dVds;
                Ids_dVgs = Ids0_dVgs;
                Ids_dT = Ids0_dT;
                Ra = 0.0;
                Ra_dVgs = 0.0;
                Ra_dVds = Ra_dVgs;
                Ra_dVbs = Ra_dVds;
                Ra_dVgse = 0.0;
                Ra_dVdse = Ra_dVgse;
                Ra_dVbse = Ra_dVdse;
                Ids_dRa = 0.0;
            }
            // just for testing  -- can be removed
            // if (!(ckt->CKTmode & MODEINITPRED))
            // printf("rrb %e %e %e %e %e %e\n",ckt->CKTtime,here->HSMHV_mode*Vdse,Ra,Ra_dVdse,
            // Vdse_eff,Vdse_eff_dVdse) ;
            // if ( Pds < ps_conv ) {
            if Pds < 0.0 {
                Ids_dVbs = 0.0;
                Ids_dVgs = 0.0;
                Ids_dT = 0.0;
            }
            Ids += Gdsmin * Vds;
            Ids_dVds += Gdsmin;

            // -----------------------------------------------------------*
            // * STI
            // *-----------------
            if model.coisti != 0.0 {
                // ---------------------------------------------------*
                // * dVthSCSTI : Short-channel effect induced by Vds (STI).
                // *-----------------
                T1 = C_ESI * Cox_inv;
                T2 = here.wdpl;
                T3 = here.lgatesm - model.parl2;
                T4 = 1.0 / (T3 * T3);
                T5 = 2.0 * (model.vbi - Pb20b) * T1 * T2 * T4;
                dVth0 = T5 * sqrt_Pbsum;
                T6 = T5 * 0.5 / sqrt_Pbsum;
                T7 = 2.0 * (model.vbi - Pb20b) * C_ESI * T2 * T4 * sqrt_Pbsum;
                T8 = -2.0 * T1 * T2 * T4 * sqrt_Pbsum;
                dVth0_dVb = T6 * Pbsum_dVb + T7 * Cox_inv_dVb + T8 * Pb20b_dVb;
                dVth0_dVd = T6 * Pbsum_dVd + T7 * Cox_inv_dVd + T8 * Pb20b_dVd;
                dVth0_dVg = T6 * Pbsum_dVg + T7 * Cox_inv_dVg + T8 * Pb20b_dVg;
                dVth0_dT = T6 * Pbsum_dT + T8 * Pb20b_dT;

                T4 = pParam.scsti1;
                T6 = pParam.scsti2;
                T1 = T4 + T6 * Vdsz;
                dVthSCSTI = dVth0 * T1;
                dVthSCSTI_dVb = dVth0_dVb * T1 + dVth0 * T6 * Vdsz_dVbs;
                dVthSCSTI_dVd = dVth0_dVd * T1 + dVth0 * T6 * Vdsz_dVds;
                dVthSCSTI_dVg = dVth0_dVg * T1;
                dVthSCSTI_dT = dVth0_dT * T1;

                T1 = pParam.vthsti - model.vdsti * Vds;
                T1_dVd = -model.vdsti;

                Vgssti = Vgsz - Vfb + T1 + dVthSCSTI;
                Vgssti_dVbs = Vgsz_dVbs + dVthSCSTI_dVb;
                Vgssti_dVds = Vgsz_dVds + T1_dVd + dVthSCSTI_dVd;
                Vgssti_dVgs = Vgsz_dVgs + dVthSCSTI_dVg;
                Vgssti_dT = dVthSCSTI_dT;
                costi0 = here.costi0;
                costi1 = here.costi1;

                costi3 = here.costi0_p2 * Cox_inv * Cox_inv;
                T1 = 2.0 * here.costi0_p2 * Cox_inv;
                costi3_dVb = T1 * Cox_inv_dVb;
                costi3_dVd = T1 * Cox_inv_dVd;
                costi3_dVg = T1 * Cox_inv_dVg;
                costi3_dT = 2.0 * here.costi0 * here.costi00 * 0.5 / sqrt(here.beta_inv)
                    * beta_inv_dT
                    * Cox_inv
                    * Cox_inv;
                T2 = 1.0 / costi3;
                costi3_dVb_c3 = costi3_dVb * T2;
                costi3_dVd_c3 = costi3_dVd * T2;
                costi3_dVg_c3 = costi3_dVg * T2;
                costi3_dT_c3 = costi3_dT * T2;

                costi4 = costi3 * beta * 0.5;
                costi4_dT = (costi3_dT * beta + costi3 * beta_dT) * 0.5;
                costi5 = costi4 * beta * 2.0;
                costi5_dT = (costi4_dT * beta + costi4 * beta_dT) * 2.0;

                T11 = beta * 0.25;
                T11_dT = beta_dT * 0.25;
                T10 = beta_inv - costi3 * T11 + Vfb - pParam.vthsti - dVthSCSTI + small;
                T10_dVb = -T11 * costi3_dVb - dVthSCSTI_dVb;
                T10_dVd = -T11 * costi3_dVd - dVthSCSTI_dVd;
                T10_dVg = -T11 * costi3_dVg - dVthSCSTI_dVg;
                T10_dT = beta_inv_dT - (costi3_dT * T11 + costi3 * T11_dT) - dVthSCSTI_dT;

                T1 = Vgsz - T10 - psisti_dlt;
                T1_dVb = Vgsz_dVbs - T10_dVb;
                T1_dVd = Vgsz_dVds - T10_dVd;
                T1_dVg = Vgsz_dVgs - T10_dVg;
                T1_dT = -T10_dT;
                T0 = Fn_Sgn(T10);
                T2 = sqrt(T1 * T1 + T0 * 4.0 * T10 * psisti_dlt);
                T3 = T10 + 0.5 * (T1 + T2) - Vfb + pParam.vthsti + dVthSCSTI - Vbsz;
                T3_dVb = T10_dVb
                    + 0.5 * (T1_dVb + (T1 * T1_dVb + T0 * 2.0 * T10_dVb * psisti_dlt) / T2)
                    + dVthSCSTI_dVb
                    - Vbsz_dVbs;
                T3_dVd = T10_dVd
                    + 0.5 * (T1_dVd + (T1 * T1_dVd + T0 * 2.0 * T10_dVd * psisti_dlt) / T2)
                    + dVthSCSTI_dVd
                    - Vbsz_dVds;
                T3_dVg = T10_dVg
                    + 0.5 * (T1_dVg + (T1 * T1_dVg + T0 * 2.0 * T10_dVg * psisti_dlt) / T2)
                    + dVthSCSTI_dVg;
                T3_dT = T10_dT
                    + 0.5 * (T1_dT + (T1 * T1_dT + T0 * 2.0 * T10_dT * psisti_dlt) / T2)
                    + dVthSCSTI_dT;

                T4 = beta * T3 - 1.0;
                T4_dT = beta_dT * T3 + beta * T3_dT;
                T5 = 4.0 / costi5;
                T5_dT = -4.0 / (costi5 * costi5) * costi5_dT;
                T1 = 1.0 + T4 * T5;
                T6 = beta * T5;
                T7 = T4 * T5;
                T1_dVb = (T6 * T3_dVb - T7 * costi3_dVb_c3);
                T1_dVd = (T6 * T3_dVd - T7 * costi3_dVd_c3);
                T1_dVg = (T6 * T3_dVg - T7 * costi3_dVg_c3);
                T1_dT = T4_dT * T5 + T4 * T5_dT;
                (T1, T2) = Fn_SZ(T1, 1.0e-2);
                T1_dVb *= T2;
                T1_dVd *= T2;
                T1_dVg *= T2;
                T1_dT *= T2;
                costi6 = sqrt(T1);
                costi6_dT = 0.5 / sqrt(T1) * T1_dT;
                T0 = costi4 * (1.0 - costi6);
                T0_dT = costi4_dT * (1.0 - costi6) + costi4 * (-costi6_dT);
                Psasti = Vgssti + T0;
                T2 = 0.5 * costi4 / costi6;
                Psasti_dVbs = Vgssti_dVbs + costi3_dVb_c3 * T0 - T2 * T1_dVb;
                Psasti_dVds = Vgssti_dVds + costi3_dVd_c3 * T0 - T2 * T1_dVd;
                Psasti_dVgs = Vgssti_dVgs + costi3_dVg_c3 * T0 - T2 * T1_dVg;
                Psasti_dT = Vgssti_dT + T0_dT;

                T0 = 1.0 / (beta + 2.0 / (Vgssti + small));
                T0_dT = -1.0 / ((beta + 2.0 / (Vgssti + small)) * (beta + 2.0 / (Vgssti + small)))
                    * (beta_dT - 2.0 / ((Vgssti + small) * (Vgssti + small)) * Vgssti_dT);
                Psbsti = log(1.0 / costi1 / costi3 * (Vgssti * Vgssti)) * T0;
                T1 = 1.0 / costi1 / costi3 * (Vgssti * Vgssti);

                costi1_dT = 2.0 * here.nin * Nin_dT * here.nsti_p2;

                T1_dT = (-1.0 / costi1 / costi1 * costi1_dT / costi3
                    - 1.0 / costi3 / costi3 * costi3_dT / costi1)
                    * Vgssti
                    * Vgssti
                    + 1.0 / costi1 / costi3 * 2.0 * Vgssti * Vgssti_dT;
                T2 = 2.0 * T0 / (Vgssti + small);
                T3 = Psbsti / (Vgssti + small);
                Psbsti_dVbs = T2 * (Vgssti_dVbs - 0.5 * costi3_dVb_c3 * Vgssti + T3 * Vgssti_dVbs);
                Psbsti_dVds = T2 * (Vgssti_dVds - 0.5 * costi3_dVd_c3 * Vgssti + T3 * Vgssti_dVds);
                Psbsti_dVgs = T2 * (Vgssti_dVgs - 0.5 * costi3_dVg_c3 * Vgssti + T3 * Vgssti_dVgs);
                Psbsti_dT = 1.0 / T1 * T1_dT * T0 + log(T1) * T0_dT;
                Psab = Psbsti - Psasti - sti2_dlt;
                Psab_dVbs = Psbsti_dVbs - Psasti_dVbs;
                Psab_dVds = Psbsti_dVds - Psasti_dVds;
                Psab_dVgs = Psbsti_dVgs - Psasti_dVgs;
                Psab_dT = Psbsti_dT - Psasti_dT;
                T0 = sqrt(Psab * Psab + 4.0 * sti2_dlt * Psbsti);
                Psti = Psbsti - 0.5 * (Psab + T0);
                T1 = 1.0 / T0;
                Psti_dVbs = Psbsti_dVbs
                    - 0.5 * (Psab_dVbs + (Psab * Psab_dVbs + 2.0 * sti2_dlt * Psbsti_dVbs) * T1);
                Psti_dVds = Psbsti_dVds
                    - 0.5 * (Psab_dVds + (Psab * Psab_dVds + 2.0 * sti2_dlt * Psbsti_dVds) * T1);
                Psti_dVgs = Psbsti_dVgs
                    - 0.5 * (Psab_dVgs + (Psab * Psab_dVgs + 2.0 * sti2_dlt * Psbsti_dVgs) * T1);
                Psti_dT = Psbsti_dT
                    - 0.5 * (Psab_dT + (Psab * Psab_dT + 2.0 * sti2_dlt * Psbsti_dT) * T1);

                T0 = costi1 * exp(beta * Psti);
                T0_dT = costi1_dT * exp(beta * Psti)
                    + costi1 * exp(beta * Psti) * (beta_dT * Psti + beta * Psti_dT);
                T1 = beta * (Psti - Vbsz) - 1.0 + T0;
                T1_dVb = beta * ((Psti_dVbs - Vbsz_dVbs) + T0 * Psti_dVbs);
                T1_dVd = beta * ((Psti_dVds - Vbsz_dVds) + T0 * Psti_dVds);
                T1_dVg = beta * (Psti_dVgs + T0 * Psti_dVgs);
                T1_dT = beta_dT * (Psti - Vbsz) + beta * Psti_dT + T0_dT;
                (T1, T0) = Fn_SZ(T1, 1.0e-2);
                T1 += epsm10;
                T1_dVb *= T0;
                T1_dVd *= T0;
                T1_dVg *= T0;
                T1_dT *= T0;
                sq1sti = sqrt(T1);
                T2 = 0.5 / sq1sti;
                sq1sti_dVbs = T2 * T1_dVb;
                sq1sti_dVds = T2 * T1_dVd;
                sq1sti_dVgs = T2 * T1_dVg;
                sq1sti_dT = T2 * T1_dT;

                T1 = beta * (Psti - Vbsz) - 1.0;
                T1_dVb = beta * (Psti_dVbs - Vbsz_dVbs);
                T1_dVd = beta * (Psti_dVds - Vbsz_dVds);
                T1_dVg = beta * Psti_dVgs;
                T1_dT = beta_dT * (Psti - Vbsz) + beta * Psti_dT;
                (T1, T0) = Fn_SZ(T1, 1.0e-2);
                T1 += epsm10;
                T1_dVb *= T0;
                T1_dVd *= T0;
                T1_dVg *= T0;
                T1_dT *= T0;
                sq2sti = sqrt(T1);
                T2 = 0.5 / sq2sti;
                sq2sti_dVbs = T2 * T1_dVb;
                sq2sti_dVds = T2 * T1_dVd;
                sq2sti_dVgs = T2 * T1_dVg;
                sq2sti_dT = T2 * T1_dT;

                Qn0sti = costi0 * (sq1sti - sq2sti);
                Qn0sti_dVbs = costi0 * (sq1sti_dVbs - sq2sti_dVbs);
                Qn0sti_dVds = costi0 * (sq1sti_dVds - sq2sti_dVds);
                Qn0sti_dVgs = costi0 * (sq1sti_dVgs - sq2sti_dVgs);
                Qn0sti_dT = costi0 * (sq1sti_dT - sq2sti_dT)
                    + here.costi00 * 0.5 / sqrt(here.beta_inv) * beta_inv_dT * (sq1sti - sq2sti);

                // T1: Vdsatsti
                T1 = Psasti - Psti;
                T1_dVb = Psasti_dVbs - Psti_dVbs;
                T1_dVd = Psasti_dVds - Psti_dVds;
                T1_dVg = Psasti_dVgs - Psti_dVgs;
                T1_dT = Psasti_dT - Psti_dT;

                (T1, T2) = Fn_SZ(T1, 1.0e-1);
                T1_dVb *= T2;
                T1_dVd *= T2;
                T1_dVg *= T2;
                T1_dT *= T2;

                TX = Vds / T1;
                T2 = 1.0 / (T1 * T1);
                TX_dVbs = T2 * (-Vds * T1_dVb);
                TX_dVds = T2 * (T1 - Vds * T1_dVd);
                TX_dVgs = T2 * (-Vds * T1_dVg);
                TX_dT = T2 * (-Vds * T1_dT);

                (TY, T2) = Fn_CP(TX, 1.0, 4.0);
                TY_dVbs = T2 * TX_dVbs;
                TY_dVds = T2 * TX_dVds;
                TY_dVgs = T2 * TX_dVgs;
                TY_dT = T2 * TX_dT;

                costi7 = 2.0 * here.wsti * here.nf * beta_inv;
                costi7_dT = 2.0 * here.wsti * here.nf * beta_inv_dT;
                T1 = Lch;
                Idssti = costi7 * Mu * Qn0sti * TY / T1;
                T3 = 1.0 / T1;
                T4 = Mu * Qn0sti * TY / T1 / T1;
                T5 = Mu * Qn0sti;
                Idssti_dVbs = costi7
                    * (((Mu_dVbs * Qn0sti + Mu * Qn0sti_dVbs) * TY + T5 * TY_dVbs) * T3
                        - Lch_dVbs * T4);
                Idssti_dVds = costi7
                    * (((Mu_dVds * Qn0sti + Mu * Qn0sti_dVds) * TY + T5 * TY_dVds) * T3
                        - Lch_dVds * T4);
                Idssti_dVgs = costi7
                    * (((Mu_dVgs * Qn0sti + Mu * Qn0sti_dVgs) * TY + T5 * TY_dVgs) * T3
                        - Lch_dVgs * T4);
                Idssti_dT = costi7
                    * (((Mu_dT * Qn0sti + Mu * Qn0sti_dT) * TY + T5 * TY_dT) * T3 - Lch_dT * T4)
                    + costi7_dT * Mu * Qn0sti * TY / T1;

                Ids = Ids + Idssti;
                Ids_dVbs = Ids_dVbs + Idssti_dVbs;
                Ids_dVds = Ids_dVds + Idssti_dVds;
                Ids_dVgs = Ids_dVgs + Idssti_dVgs;
                Ids_dT = Ids_dT + Idssti_dT;
            }

            // ----------------------------------------------------------*
            // * induced gate noise. ( Part 1/3 )
            // *----------------------
            if model.coign != 0.0 && model.cothrml != 0.0 {
                kusai00 = VgVt * VgVt;
                kusaidd = 2.0e0 * beta_inv * Cox_inv * Idd;
                kusaiL = kusai00 - kusaidd;
                (kusai00, T0) = Fn_SZ(kusai00, 1.0e-3);
                (kusaiL, T0) = Fn_SZ(kusaiL, 1.0e-3);
                kusai00L = kusai00 - kusaiL;
                if Qn0 < epsm10 || kusai00L < epsm10 {
                    flg_ign = 0.0;
                } else {
                    flg_ign = 1.0;
                }
            }

            // -----------------------------------------------------------*
            // * End of PART-1. (label)
            // *-----------------
        } // skip_1
    } // skip_0
    // LABEL end_of_part_1:

    // ----------------------------------------------------------*
    // * Evaluate integrated charges in unit [C].
    // *----------------------
    T1 = -here.weffcv_nf * Leff;

    Qb = T1 * Qbu;
    Qb_dVbs = T1 * Qbu_dVbs;
    Qb_dVds = T1 * Qbu_dVds;
    Qb_dVgs = T1 * Qbu_dVgs;
    Qb_dT = T1 * Qbu_dT;
    Qi = T1 * Qiu;
    Qi_dVbs = T1 * Qiu_dVbs;
    Qi_dVds = T1 * Qiu_dVds;
    Qi_dVgs = T1 * Qiu_dVgs;
    Qi_dT = T1 * Qiu_dT;
    Qd = Qi * Qdrat;
    Qd_dVbs = Qi_dVbs * Qdrat + Qi * Qdrat_dVbs;
    Qd_dVds = Qi_dVds * Qdrat + Qi * Qdrat_dVds;
    Qd_dVgs = Qi_dVgs * Qdrat + Qi * Qdrat_dVgs;
    Qd_dT = Qi_dT * Qdrat + Qi * Qdrat_dT;

    // -----------------------------------------------------------*
    // * Modified potential for symmetry.
    // *-----------------
    T1 = (Vds - Pds) / 2.0;
    (Pzadd, T2) = Fn_SymAdd(T1, model.pzadd0);
    T2 /= 2.0;
    Pzadd_dVbs = T2 * (-Pds_dVbs);
    Pzadd_dVds = T2 * (1.0 - Pds_dVds);
    Pzadd_dVgs = T2 * (-Pds_dVgs);
    Pzadd_dT = T2 * (-Pds_dT);

    if fabs(Pzadd) < epsm10 {
        Pzadd = 0.0;
        Pzadd_dVbs = 0.0;
        Pzadd_dVds = 0.0;
        Pzadd_dVgs = 0.0;
        Pzadd_dT = 0.0;
    }

    Ps0z = Ps0 + Pzadd;
    Ps0z_dVbs = Ps0_dVbs + Pzadd_dVbs;
    Ps0z_dVds = Ps0_dVds + Pzadd_dVds;
    Ps0z_dVgs = Ps0_dVgs + Pzadd_dVgs;
    Ps0z_dT = Ps0_dT + Pzadd_dT;

    // ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
    // * PART-2: Substrate / gate / leak currents
    // *++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
    // -----------------------------------------------------------*
    // * Isub : substrate current induced by impact ionization.
    // *-----------------

    if flg_noqi == 1.0 || model.coisub == 0.0 {
        // Accumulation zone or nonconductive case, in which Ids==0.
        Isub = 0.0e0;
        Isub_dVgs = 0.0e0;
        Isub_dVds = Isub_dVgs;
        Isub_dVbs = Isub_dVds;
        Isub_dT = 0.0;
    } else {
        // -------------------------------------------*
        // * Conductive case.
        // *-----------------
        if pParam.sub1 > 0.0e0 && pParam.vmax > 0.0e0 {
            T0 = here.vg2const;
            T1 = T0 * Vgp;
            T1_dVd = T0 * Vgp_dVds;
            T1_dVg = T0 * Vgp_dVgs;
            T1_dVb = T0 * Vgp_dVbs;

            T7 = Cox0 * Cox0;
            T8 = here.qnsub_esi;
            T3 = T8 / T7;

            T9 = 2.0 / T8;
            T4 = 1.0e0 + T9 * T7;

            T2 = here.xvbs;
            T5 = T1 - beta_inv - T2 * Vbsz;
            T5_dVd = T1_dVd - T2 * Vbsz_dVds;
            T5_dVg = T1_dVg;
            T5_dVb = T1_dVb - T2 * Vbsz_dVbs;
            T5_dT = -beta_inv_dT;

            T6 = T4 * T5;
            T6_dVd = T4 * T5_dVd;
            T6_dVg = T4 * T5_dVg;
            T6_dVb = T4 * T5_dVb;
            T6_dT = T4 * T5_dT;
            (T6, T9) = Fn_SZ(T6, 1.0e-3);
            T6 += small;
            T6_dVd *= T9;
            T6_dVg *= T9;
            T6_dVb *= T9;
            T6_dT *= T9;
            T6 = sqrt(T6);
            T9 = 0.5 / T6;
            T6_dVd = T9 * T6_dVd;
            T6_dVg = T9 * T6_dVg;
            T6_dVb = T9 * T6_dVb;
            T6_dT = T9 * T6_dT;

            Psislsat = T1 + T3 * (1.0 - T6);
            Psislsat_dVd = T1_dVd - T3 * T6_dVd;
            Psislsat_dVg = T1_dVg - T3 * T6_dVg;
            Psislsat_dVb = T1_dVb - T3 * T6_dVb;
            Psislsat_dT = -T3 * T6_dT;

            T2 = here.lgate / (here.xgate + here.lgate);

            Psisubsat = pParam.svds * Vdsz + Ps0z - T2 * Psislsat;
            Psisubsat_dVd = pParam.svds * Vdsz_dVds + Ps0z_dVds - T2 * Psislsat_dVd;
            Psisubsat_dVg = Ps0z_dVgs - T2 * Psislsat_dVg;
            Psisubsat_dVb = pParam.svds * Vdsz_dVbs + Ps0z_dVbs - T2 * Psislsat_dVb;
            Psisubsat_dT = Ps0z_dT - T2 * Psislsat_dT;
            (Psisubsat, T9) = Fn_SZ(Psisubsat, 1.0e-3);
            Psisubsat += small;
            Psisubsat_dVd *= T9;
            Psisubsat_dVg *= T9;
            Psisubsat_dVb *= T9;
            Psisubsat_dT *= T9;

            T5 = here.xsub1;
            T6 = here.xsub2;
            T2 = exp(-T6 / Psisubsat);
            T3 = T2 * T6 / (Psisubsat * Psisubsat);
            T2_dVd = T3 * Psisubsat_dVd;
            T2_dVg = T3 * Psisubsat_dVg;
            T2_dVb = T3 * Psisubsat_dVb;
            T2_dT = T3 * Psisubsat_dT;

            Isub = T5 * Psisubsat * Ids * T2;
            Isub_dVds = T5
                * (Psisubsat_dVd * Ids * T2 + Psisubsat * Ids_dVds * T2 + Psisubsat * Ids * T2_dVd);
            Isub_dVgs = T5
                * (Psisubsat_dVg * Ids * T2 + Psisubsat * Ids_dVgs * T2 + Psisubsat * Ids * T2_dVg);
            Isub_dVbs = T5
                * (Psisubsat_dVb * Ids * T2 + Psisubsat * Ids_dVbs * T2 + Psisubsat * Ids * T2_dVb);
            Isub_dT =
                T5 * (Psisubsat_dT * Ids * T2 + Psisubsat * Ids_dT * T2 + Psisubsat * Ids * T2_dT);
        } else {
            Isub = 0.0e0;
            Isub_dVgs = 0.0e0;
            Isub_dVds = Isub_dVgs;
            Isub_dVbs = Isub_dVds;
            Isub_dT = 0.0e0;
        }
        // end of if ( pParam->HSMHV_sub1 ... ) else block.

        // ---------------------------------------------------*
        // * Impact-Ionization Current in the Drift Region
        // *-----------------
        T8 = here.subld1;
        if T8 != 0.0 {
            T0 = (Vdse + Ps0 - Psdl);
            T0_dVb = Ps0_dVbs - Psdl_dVbs;
            T0_dVd = Ps0_dVds - Psdl_dVds;
            T0_dVg = Ps0_dVgs - Psdl_dVgs;
            T0_dT = Ps0_dT - Psdl_dT;
            (T0, T1) = Fn_SZ(T0, 1e-6);
            T0_dVb *= T1;
            T0_dVd *= T1;
            T0_dVg *= T1;
            T0_dT *= T1;
            T1 = sqrt(VgVt + small);
            T3 = 1.0 / (2.0 * T1);
            T1_dVb = VgVt_dVbs * T3;
            T1_dVd = VgVt_dVds * T3;
            T1_dVg = VgVt_dVgs * T3;
            T1_dT = VgVt_dT * T3;

            T4 = 1.0 / (T0 * T1);
            T7 = Ldrift * hereMKS.subld2;
            T2 = exp(-T7 * T4);
            T6 = T7 * T2 * T4 * T4;
            T2_dVb = (T0_dVb * T1 + T0 * T1_dVb) * T6;
            T2_dVd = (T0_dVd * T1 + T0 * T1_dVd) * T6;
            T2_dVg = (T0_dVg * T1 + T0 * T1_dVg) * T6;
            T2_dT = (T0_dT * T1 + T0 * T1_dT) * T6;
            T2_dVdse = T1 * T6;

            T5 = T8 * Ids * T0 * T2;
            T5_dVb = T8 * (Ids_dVbs * T0 * T2 + Ids * T0_dVb * T2 + Ids * T0 * T2_dVb);
            T5_dVd = T8 * (Ids_dVds * T0 * T2 + Ids * T0_dVd * T2 + Ids * T0 * T2_dVd);
            T5_dVg = T8 * (Ids_dVgs * T0 * T2 + Ids * T0_dVg * T2 + Ids * T0 * T2_dVg);
            T5_dT = T8 * (Ids_dT * T0 * T2 + Ids * T0_dT * T2 + Ids * T0 * T2_dT);
            T5_dVdse = T8 * (Ids_dRa * Ra_dVdse * T0 * T2 + Ids * T2 + Ids * T0 * T2_dVdse);

            Isub += T5;
            Isub_dVgs += T5_dVg;
            Isub_dVds += T5_dVd;
            Isub_dVbs += T5_dVb;
            Isub_dT += T5_dT;
            Isub_dVdse += T5_dVdse;
        }
    }

    // ---------------------------------------------------*
    // * Impact-Ionization Induced Bulk Potential Change (IBPC)
    // *-----------------
    if flg_noqi == 0.0 && Isub > 0e0 && pParam.ibpc1 != 0e0 {
        // delta Vbs
        T0 = 1e0 + pParam.ibpc2 * dVth;
        dVbsIBPC = pParam.ibpc1 * T0 * Isub;
        dVbsIBPC_dVbs = pParam.ibpc1 * (pParam.ibpc2 * dVth_dVb * Isub + T0 * Isub_dVbs);
        dVbsIBPC_dVds = pParam.ibpc1 * (pParam.ibpc2 * dVth_dVd * Isub + T0 * Isub_dVds);
        dVbsIBPC_dVgs = pParam.ibpc1 * (pParam.ibpc2 * dVth_dVg * Isub + T0 * Isub_dVgs);
        dVbsIBPC_dT = pParam.ibpc1 * T0 * Isub_dT;

        // dG3 & dG4
        T10 = 1e0 / Xi0;
        T10_dT = -T10 / Xi0 * Xi0_dT;
        T1 = beta * dVbsIBPC * T10;
        T11 = T10 * T10;
        T1_dVb = beta * (dVbsIBPC_dVbs * Xi0 - dVbsIBPC * Xi0_dVbs) * T11;
        T1_dVd = beta * (dVbsIBPC_dVds * Xi0 - dVbsIBPC * Xi0_dVds) * T11;
        T1_dVg = beta * (dVbsIBPC_dVgs * Xi0 - dVbsIBPC * Xi0_dVgs) * T11;
        T1_dT = beta_dT * dVbsIBPC * T10 + beta * dVbsIBPC_dT * T10 + beta * dVbsIBPC * T10_dT;

        T10 = 1e0 / Xil;
        T10_dT = -T10 / Xil * Xil_dT;
        T2 = beta * dVbsIBPC * T10;
        T11 = T10 * T10;
        T2_dVb = beta * (dVbsIBPC_dVbs * Xil - dVbsIBPC * Xil_dVbs) * T11;
        T2_dVd = beta * (dVbsIBPC_dVds * Xil - dVbsIBPC * Xil_dVds) * T11;
        T2_dVg = beta * (dVbsIBPC_dVgs * Xil - dVbsIBPC * Xil_dVgs) * T11;
        T2_dT = beta_dT * dVbsIBPC * T10 + beta * dVbsIBPC_dT * T10 + beta * dVbsIBPC * T10_dT;

        dG3 = cnst0 * (Xilp32 * T2 - Xi0p32 * T1);
        dG3_dVbs =
            cnst0 * (Xilp32_dVbs * T2 + Xilp32 * T2_dVb - Xi0p32_dVbs * T1 - Xi0p32 * T1_dVb);
        dG3_dVds =
            cnst0 * (Xilp32_dVds * T2 + Xilp32 * T2_dVd - Xi0p32_dVds * T1 - Xi0p32 * T1_dVd);
        dG3_dVgs =
            cnst0 * (Xilp32_dVgs * T2 + Xilp32 * T2_dVg - Xi0p32_dVgs * T1 - Xi0p32 * T1_dVg);
        dG3_dT = cnst0 * (Xilp32_dT * T2 + Xilp32 * T2_dT - Xi0p32_dT * T1 - Xi0p32 * T1_dT)
            + cnst0_dT * (Xilp32 * T2 - Xi0p32 * T1);

        dG4 = cnst0 * 0.5 * (-Xilp12 * T2 + Xi0p12 * T1);
        dG4_dVbs = cnst0
            * 0.5
            * (-Xilp12_dVbs * T2 - Xilp12 * T2_dVb + Xi0p12_dVbs * T1 + Xi0p12 * T1_dVb);
        dG4_dVds = cnst0
            * 0.5
            * (-Xilp12_dVds * T2 - Xilp12 * T2_dVd + Xi0p12_dVds * T1 + Xi0p12 * T1_dVd);
        dG4_dVgs = cnst0
            * 0.5
            * (-Xilp12_dVgs * T2 - Xilp12 * T2_dVg + Xi0p12_dVgs * T1 + Xi0p12 * T1_dVg);
        dG4_dT = cnst0 * 0.5 * (-Xilp12_dT * T2 - Xilp12 * T2_dT + Xi0p12_dT * T1 + Xi0p12 * T1_dT)
            + cnst0_dT * 0.5 * (-Xilp12 * T2 + Xi0p12 * T1);

        // Add IBPC current into Ids
        dIdd = dG3 + dG4;
        dIdd_dVbs = dG3_dVbs + dG4_dVbs;
        dIdd_dVds = dG3_dVds + dG4_dVds;
        dIdd_dVgs = dG3_dVgs + dG4_dVgs;
        dIdd_dT = dG3_dT + dG4_dT;

        IdsIBPC = betaWL * dIdd * Mu;
        IdsIBPC_dVbs = betaWL * (Mu * dIdd_dVbs + dIdd * Mu_dVbs) + betaWL_dVbs * Mu * dIdd;
        IdsIBPC_dVds = betaWL * (Mu * dIdd_dVds + dIdd * Mu_dVds) + betaWL_dVds * Mu * dIdd;
        IdsIBPC_dVgs = betaWL * (Mu * dIdd_dVgs + dIdd * Mu_dVgs) + betaWL_dVgs * Mu * dIdd;
        IdsIBPC_dT = betaWL * (Mu * dIdd_dT + dIdd * Mu_dT) + betaWL_dT * Mu * dIdd;
    }
    // End if (IBPC)

    T3 = 1.0 / TTEMP;
    T0 = -model.igtemp2 * T3 * T3 - 2.0 * model.igtemp3 * T3 * T3 * T3;
    Egp12_dT = 0.5 * T0 / Egp12;
    Egp32_dT = 1.5 * T0 * Egp12;

    // -----------------------------------------------------------*
    // * Igate : Gate current induced by tunneling.
    // *-----------------
    if model.coiigs != 0.0 {
        // Igate
        if flg_noqi == 0.0 {
            Psdlz = Ps0z + Vdsz - epsm10;
            Psdlz_dVbs = Ps0z_dVbs + Vdsz_dVbs;
            Psdlz_dVds = Ps0z_dVds + Vdsz_dVds;
            Psdlz_dVgs = Ps0z_dVgs;
            Psdlz_dT = Ps0z_dT;

            T1 = Vgsz - Vfb + modelMKS.gleak4 * (dVth - dPpg) * Leff - Psdlz * pParam.gleak3;
            T3 = modelMKS.gleak4 * Leff;
            T1_dVg = Vgsz_dVgs + T3 * (dVth_dVg - dPpg_dVg) - Psdlz_dVgs * pParam.gleak3;
            T1_dVd = Vgsz_dVds + T3 * (dVth_dVd - dPpg_dVd) - Psdlz_dVds * pParam.gleak3;
            T1_dVb = Vgsz_dVbs + T3 * (dVth_dVb - dPpg_dVb) - Psdlz_dVbs * pParam.gleak3;
            T1_dT = T3 * (dVth_dT - dPpg_dT) - Psdlz_dT * pParam.gleak3;

            T3 = 2.0 * T1;
            T1_dVg = T3 * T1_dVg;
            T1_dVd = T3 * T1_dVd;
            T1_dVb = T3 * T1_dVb;
            T1_dT = T3 * T1_dT;
            T1 *= T1;
            T3 = 1.0 / Tox0;
            T2 = T1 * T3;
            T2_dVg = (T1_dVg) * T3;
            T2_dVd = (T1_dVd) * T3;
            T2_dVb = (T1_dVb) * T3;
            T2_dT = T1_dT * T3;
            T3 = 1.0 / modelMKS.gleak5;
            T7 = 1.0 + Ey * T3;
            T7_dVg = Ey_dVgs * T3;
            T7_dVd = Ey_dVds * T3;
            T7_dVb = Ey_dVbs * T3;
            T7_dT = Ey_dT * T3;

            Etun = T2 * T7;
            Etun_dVgs = T2_dVg * T7 + T7_dVg * T2;
            Etun_dVds = T2_dVd * T7 + T7_dVd * T2;
            Etun_dVbs = T2_dVb * T7 + T7_dVb * T2;
            Etun_dT = T2_dT * T7 + T7_dT * T2;

            (Etun, T5) = Fn_SZ(Etun, igate_dlt);
            Etun_dVgs *= T5;
            Etun_dVds *= T5;
            Etun_dVbs *= T5;
            Etun_dT *= T5;

            (T3, T4) = Fn_SZ(Vgsz, 1.0e-3);
            T3 -= model.vzadd0;
            T3_dVb = 0.5 * (Vgsz_dVbs + Vgsz * Vgsz_dVbs / (Vgsz * Vgsz + 4.0e-6).sqrt());
            TX = T3 / cclmmdf;
            TX_dVbs = T3_dVb / cclmmdf;
            T2 = 1.0 + TX * TX;
            T2_dVb = 2.0 * TX_dVbs * TX;
            T1 = 1.0 - 1.0 / T2;
            T1_dVb = T2_dVb / T2 / T2;
            T1_dVg = 2.0 * TX * T4 / (T2 * T2 * cclmmdf);
            T1_dVd = T1_dVg * Vgsz_dVds;
            Etun_dVgs = T1 * Etun_dVgs + Etun * T1_dVg;
            Etun_dVds = T1 * Etun_dVds + Etun * T1_dVd;
            Etun_dVbs = Etun_dVbs * T1 + Etun * T1_dVb;
            Etun_dT *= T1;
            Etun *= T1;

            T0 = Leff * here.weff_nf;
            T7 = modelMKS.gleak7 / (modelMKS.gleak7 + T0);
            T6 = pParam.gleak6;
            T9 = T6 / (T6 + Vdsz);
            T9_dVb = -T9 / (T6 + Vdsz) * Vdsz_dVbs;
            T9_dVd = -T9 / (T6 + Vdsz) * Vdsz_dVds;
            T4 = 1.0 / (Etun + small);
            T1 = -pParam.gleak2 * Egp32 * T4;
            T3 = pParam.gleak2 * T4 * T4;
            T1_dT = T3 * (Egp32 * Etun_dT - Egp32_dT * (Etun + small));

            if T1 < -EXP_THR {
                Igate = 0.0;
                Igate_dT = 0.0;
                Igate_dVgs = Igate_dT;
                Igate_dVds = Igate_dVgs;
                Igate_dVbs = Igate_dVds;
            } else {
                T2 = exp(T1);
                T2_dT = T1_dT * T2;

                T3 = pParam.gleak1 / Egp12 * C_QE * T0;
                T3_dT = -Egp12_dT * pParam.gleak1 / Egp12 / Egp12 * C_QE * T0;
                T5 = 1.0 / cnst0;
                T6 = sqrt((Qiu + Cox0 * VgVt_small) * T5);
                T6_dT =
                    ((cnst0 * Qiu_dT - cnst0_dT * (Qiu + Cox0 * VgVt_small)) * T5 * T5) / T6 * 0.5;
                T4 = T2 * T3 * T6;
                T4_dT = T2_dT * T3 * T6 + T2 * T3_dT * T6 + T2 * T3 * T6_dT;
                T5 = T4 * Etun;
                T6 = 0.5 * Etun / (Qiu + Cox0 * VgVt_small);
                T10 = T5 * Etun;
                T10_dVb = T5 * (2.0 * Etun_dVbs - T1 * Etun_dVbs + T6 * Qiu_dVbs);
                T10_dVd = T5 * (2.0 * Etun_dVds - T1 * Etun_dVds + T6 * Qiu_dVds);
                T10_dVg = T5 * (2.0 * Etun_dVgs - T1 * Etun_dVgs + T6 * Qiu_dVgs);
                T10_dT = 2.0 * T5 * Etun_dT + T4_dT * Etun * Etun;
                Igate = T7 * T9 * T10;
                Igate_dVbs = T7 * (T9 * T10_dVb + T9_dVb * T10);
                Igate_dVds = T7 * (T9_dVd * T10 + T9 * T10_dVd);
                Igate_dVgs = T7 * T9 * T10_dVg;
                Igate_dT = T7 * T9 * T10_dT;
            }
        }

        // Igs
        T0 = -pParam.glksd2 * Vgs + modelMKS.glksd3;
        T2 = exp(Tox0 * T0);
        T2_dVg = (-Tox0 * pParam.glksd2) * T2;
        T0 = Vgs / Tox0 / Tox0;
        T3 = Vgs * T0;
        T3_dVg = 2.0 * T0 * (1.0);
        T4 = pParam.glksd1 / 1.0e6 * here.weff_nf;
        Igs = T4 * T2 * T3;
        Igs_dVgs = T4 * (T2_dVg * T3 + T2 * T3_dVg);
        Igs_dVds = 0.0;
        Igs_dVbs = 0.0;
        Igs_dT = 0.0;
        if Vgs >= 0.0e0 {
            Igs *= -1.0;
            Igs_dVgs *= -1.0;
            Igs_dVds *= -1.0;
            Igs_dVbs *= -1.0;
        }

        // Igd
        T1 = Vgs - Vds;
        T0 = -pParam.glksd2 * T1 + modelMKS.glksd3;
        T2 = exp(Tox0 * T0);
        T2_dVg = (-Tox0 * pParam.glksd2) * T2;
        T2_dVd = (Tox0 * pParam.glksd2) * T2;
        T2_dVb = 0.0;
        T0 = T1 / Tox0 / Tox0;
        T3 = T1 * T0;
        T3_dVg = 2.0 * T0;
        T3_dVd = -2.0 * T0;
        T3_dVb = 0.0;
        T4 = pParam.glksd1 / 1.0e6 * here.weff_nf;
        Igd = T4 * T2 * T3;
        Igd_dVgs = T4 * (T2_dVg * T3 + T2 * T3_dVg);
        Igd_dVds = T4 * (T2_dVd * T3 + T2 * T3_dVd);
        Igd_dVbs = 0.0;
        Igd_dT = 0.0;

        if T1 >= 0.0e0 {
            Igd *= -1.0;
            Igd_dVgs *= -1.0;
            Igd_dVds *= -1.0;
            Igd_dVbs *= -1.0;
        }

        // Igb
        Etun = (-(Vgs - Vbs) + Vfb + model.glkb3) / Tox0;
        Etun_dVgs = -1.0 / Tox0;
        Etun_dVds = 0.0;
        Etun_dVbs = 1.0 / Tox0;

        (Etun, T5) = Fn_SZ(Etun, igate_dlt);
        Etun += small;
        Etun_dVgs *= T5;
        Etun_dVbs *= T5;

        T1 = -pParam.glkb2 / Etun;
        if T1 < -EXP_THR {
            Igb = 0.0;
            Igb_dT = 0.0;
            Igb_dVbs = Igb_dT;
            Igb_dVds = Igb_dVbs;
            Igb_dVgs = Igb_dVds;
        } else {
            T2 = exp(T1);
            T3 = pParam.glkb2 / (Etun * Etun) * T2;
            T2_dVg = T3 * Etun_dVgs;
            T2_dVb = T3 * Etun_dVbs;
            T3 = pParam.glkb1 * here.weff_nf * Leff;
            Igb = T3 * Etun * Etun * T2;
            Igb_dVgs = T3 * (2.0 * Etun * Etun_dVgs * T2 + Etun * Etun * T2_dVg);
            Igb_dVds = 0.0;
            Igb_dVbs = T3 * (2.0 * Etun * Etun_dVbs * T2 + Etun * Etun * T2_dVb);
            Igb_dT = 0.0;
        }

        // Ifn: Fowler-Nordheim tunneling current
        Eg12 = here.sqrt_eg;
        Eg32 = here.eg * Eg12;
        T2 = -(pParam.fvbs * Vbsz - Vgsz + dVthSC + dVthLP - pParam.fn3) / Tox0;
        T2_dVd = -(pParam.fvbs * Vbsz_dVds - Vgsz_dVds + dVthSC_dVd + dVthLP_dVd) / Tox0;
        T2_dVg = -(-Vgsz_dVgs + dVthSC_dVg + dVthLP_dVg) / Tox0;
        T2_dVb = -(pParam.fvbs * Vbsz_dVbs - Vgsz_dVbs + dVthSC_dVb + dVthLP_dVb) / Tox0;
        T2_dT = -(dVthSC_dT + dVthLP_dT) / Tox0;

        T0 = T2 * T2;
        T1 = pParam.fn2 * Eg32;
        T1_dT = 1.5 * Eg_dT * pParam.fn2 * Eg12;
        T3 = -T1 / T2;
        if T3 < -EXP_THR {
            T5 = 0.0;
            T5_dT = 0.0;
            T5_dVb = T5_dT;
            T5_dVg = T5_dVb;
            T5_dVd = T5_dVg;
        } else {
            T5 = exp(T3);
            T5_dVd = T5 * T1 * T2_dVd / T0;
            T5_dVg = T5 * T1 * T2_dVg / T0;
            T5_dVb = T5 * T1 * T2_dVb / T0;
            T5_dT = T5 * T1 * T2_dT / T0;
        }

        T4 = C_QE * pParam.fn1 * here.weff_nf * here.lgate / Eg12;
        T4_dT = (-0.5) * Eg_dT * T4 / here.eg;
        if 2e0 * T2 + T1 < 0e0 {
            Ifn = 0.25e0 * T4 * T1 * T1 * c_exp_2;
            // minimum value
            Ifn_dVd = 0e0;
            Ifn_dVg = 0e0;
            Ifn_dVb = 0e0;
            Ifn_dT = 0.25e0 * T4_dT * T1 * T1 * c_exp_2;
        } else {
            Ifn = T4 * T0 * T5;
            Ifn_dVd = T4 * (2.0 * T2 * T2_dVd * T5 + T0 * T5_dVd);
            Ifn_dVg = T4 * (2.0 * T2 * T2_dVg * T5 + T0 * T5_dVg);
            Ifn_dVb = T4 * (2.0 * T2 * T2_dVb * T5 + T0 * T5_dVb);
            Ifn_dT = T4 * (2.0 * T2 * T2_dT * T5 + T0 * T5_dT) + T4_dT * T0 * T5;
        }
        Igb -= Ifn;
        Igb_dVbs -= Ifn_dVb;
        Igb_dVds -= Ifn_dVd;
        Igb_dVgs -= Ifn_dVg;
        Igb_dT -= Ifn_dT;
    }
    // if ( model->HSMHV_coiigs == 0 )

    // -----------------------------------------------------------*
    // * Vdsp : Vds modification for GIDL/GISL
    // *-----------------
    if model.cogidl != 0.0 {
        T1 = Vds * (1.0 - gidla * Vds) - gidlvds_dlt;
        T2 = sqrt(T1 * T1 + 4.0 * gidlvds_dlt * Vds);
        Vdsp = Vds - 0.5 * (T1 + T2);
        T3 = 1.0 - 2.0 * gidla * Vds;
        Vdsp_dVd = 1.0 - 0.5 * (T3 + (T1 * T3 + 2.0 * gidlvds_dlt) / T2);
    }

    // -----------------------------------------------------------*
    // * Igidl : GIDL
    // *-----------------
    if model.cogidl == 0.0 {
        Igidl = 0.0e0;
        Igidl_dVbs = 0.0e0;
        Igidl_dVds = 0.0e0;
        Igidl_dVgs = 0.0e0;
        Igidl_dT = 0.0e0;
    } else {
        T1 = model.gidl3 * (Vdsp + model.gidl4) - Vgs + (dVthSC + dVthLP) * model.gidl5;
        T1_dT = (dVthSC_dT + dVthLP_dT) * model.gidl5;
        T2 = 1.0 / Tox0;
        E1 = T1 * T2;
        E1_dVb = (model.gidl5 * (dVthSC_dVb + dVthLP_dVb)) * T2;
        E1_dVd = ((model.gidl3 * Vdsp_dVd) + model.gidl5 * (dVthSC_dVd + dVthLP_dVd)) * T2;
        E1_dVg = (-1.0 + model.gidl5 * (dVthSC_dVg + dVthLP_dVg)) * T2;
        E1_dT = T1_dT * T2;

        (Egidl, T5) = Fn_SZ(E1, eef_dlt);
        Egidl_dVb = T5 * E1_dVb;
        Egidl_dVd = T5 * E1_dVd;
        Egidl_dVg = T5 * E1_dVg;
        Egidl_dT = T5 * E1_dT;

        T3 = 1.0 / (Egidl + small);
        T0 = -pParam.gidl2 * Egp32 * T3;
        T0_dT = -pParam.gidl2 * T3 * (Egp32_dT - Egidl_dT * T3);
        if T0 < -EXP_THR {
            Igidl = 0.0;
            Igidl_dT = 0.0;
            Igidl_dVgs = Igidl_dT;
            Igidl_dVds = Igidl_dVgs;
            Igidl_dVbs = Igidl_dVds;
        } else {
            T1 = exp(T0);
            T1_dT = T0_dT * T1;
            T2 = pParam.gidl1 / Egp12 * C_QE * here.weff_nf;
            T2_dT = -Egp12_dT * pParam.gidl1 / Egp12 / Egp12 * C_QE * here.weff_nf;
            Igidl = T2 * Egidl * Egidl * T1;
            T3 = T2
                * T1
                * Egidl
                * (2.0 + pParam.gidl2 * Egp32 * Egidl / (Egidl + small) / (Egidl + small));
            Igidl_dVbs = T3 * Egidl_dVb;
            Igidl_dVds = T3 * Egidl_dVd;
            Igidl_dVgs = T3 * Egidl_dVg;
            Igidl_dT = T3 * Egidl_dT + T2 * Egidl * Egidl * T1_dT + T2_dT * Egidl * Egidl * T1;
        }
        // bug-fix
        Vdb = Vds - Vbs;
        if Vdb > 0.0 {
            T2 = Vdb * Vdb;
            T4 = T2 * Vdb;
            T0 = T4 + C_gidl_delta;
            T5 = T4 / T0;
            T7 = (3.0 * T2 * T0 - T4 * 3.0 * T2) / (T0 * T0);
            // == T5_dVdb
            Igidl_dVbs = Igidl_dVbs * T5 + Igidl * T7 * (-1.0);
            // Vdb_dVbs = -1
            Igidl_dVds = Igidl_dVds * T5 + Igidl * T7 * (1.0);
            // Vdb_dVds = +1
            Igidl_dVgs = Igidl_dVgs * T5;
            // Vdb_dVgs = 0
            Igidl_dT = Igidl_dT * T5;
            // Vdb_dT   = 0
            Igidl *= T5;
        } else {
            Igidl = 0.0;
            Igidl_dT = 0.0;
            Igidl_dVgs = Igidl_dT;
            Igidl_dVds = Igidl_dVgs;
            Igidl_dVbs = Igidl_dVds;
        }
    }

    // -----------------------------------------------------------*
    // * Igisl : GISL
    // *-----------------
    if model.cogidl == 0.0 {
        Igisl = 0.0e0;
        Igisl_dVbs = 0.0e0;
        Igisl_dVds = 0.0e0;
        Igisl_dVgs = 0.0e0;
        Igisl_dT = 0.0e0;
    } else {
        T1 = model.gidl3 * (-Vdsp + model.gidl4) - (Vgs - Vdsp) + (dVthSC + dVthLP) * model.gidl5;

        T1_dT = (dVthSC_dT + dVthLP_dT) * model.gidl5;
        T2 = 1.0 / Tox0;
        E1 = T1 * T2;
        E1_dVb = (model.gidl5 * (dVthSC_dVb + dVthLP_dVb)) * T2;
        E1_dVd = (((1.0 - model.gidl3) * Vdsp_dVd) + model.gidl5 * (dVthSC_dVd + dVthLP_dVd)) * T2;
        E1_dVg = (-1.0 + model.gidl5 * (dVthSC_dVg + dVthLP_dVg)) * T2;
        E1_dT = T1_dT * T2;

        (Egisl, T5) = Fn_SZ(E1, eef_dlt);
        Egisl_dVb = T5 * E1_dVb;
        Egisl_dVd = T5 * E1_dVd;
        Egisl_dVg = T5 * E1_dVg;
        Egisl_dT = T5 * E1_dT;

        T3 = 1.0 / (Egisl + small);
        T0 = -pParam.gidl2 * Egp32 * T3;
        T0_dT = -pParam.gidl2 * T3 * (Egp32_dT - Egisl_dT * T3);
        if T0 < -EXP_THR {
            Igisl = 0.0;
            Igisl_dT = 0.0;
            Igisl_dVgs = Igisl_dT;
            Igisl_dVds = Igisl_dVgs;
            Igisl_dVbs = Igisl_dVds;
        } else {
            T1 = exp(T0);
            T1_dT = T0_dT * T1;
            T3 = 1.0 / Egp12;
            T2 = pParam.gidl1 * T3 * C_QE * here.weff_nf;
            T2_dT = -pParam.gidl1 * Egp12_dT * T3 * T3 * C_QE * here.weff_nf;
            Igisl = T2 * Egisl * Egisl * T1;
            T3 = T2
                * T1
                * Egisl
                * (2.0 + pParam.gidl2 * Egp32 * Egisl / (Egisl + small) / (Egisl + small));
            Igisl_dVbs = T3 * Egisl_dVb;
            Igisl_dVds = T3 * Egisl_dVd;
            Igisl_dVgs = T3 * Egisl_dVg;
            Igisl_dT = T3 * Egisl_dT + T2_dT * Egisl * Egisl * T1 + T2 * Egisl * Egisl * T1_dT;
        }

        // bug-fix
        Vsb = -Vbs;
        if Vsb > 0.0 {
            T2 = Vsb * Vsb;
            T4 = T2 * Vsb;
            T0 = T4 + C_gidl_delta;
            T5 = T4 / T0;
            T7 = (3.0 * T2 * T0 - T4 * 3.0 * T2) / (T0 * T0);
            // == T5_dVsb
            Igisl_dVbs = Igisl_dVbs * T5 + Igisl * T7 * (-1.0);
            // Vsb_dVbs = -1
            Igisl_dVds = Igisl_dVds * T5;
            // Vsb_dVds = 0
            Igisl_dVgs = Igisl_dVgs * T5;
            // Vsb_dVgs = 0
            Igisl_dT = Igisl_dT * T5;
            // Vsb_dT   = 0
            Igisl *= T5;
        } else {
            Igisl = 0.0;
            Igisl_dT = 0.0;
            Igisl_dVgs = Igisl_dT;
            Igisl_dVds = Igisl_dVgs;
            Igisl_dVbs = Igisl_dVds;
        }
    }

    // -----------------------------------------------------------*
    // * End of PART-2. (label)
    // *-----------------
    // end_of_part_2:
    //

    // ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
    // * PART-3: Overlap charge
    // *++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
    Aclm = pParam.clm1;
    if flg_noqi != 0.0 {
        // -------------------------------------------*
        // * Calculation of Psdl for cases of flg_noqi==1.
        // *-----------------
        Psdl = Aclm * (Vds + Ps0) + (1.0e0 - Aclm) * Psl;
        Psdl_dVbs = Aclm * Ps0_dVbs + (1.0e0 - Aclm) * Psl_dVbs;
        Psdl_dVds = Aclm * (1.0e0 + Ps0_dVds) + (1.0e0 - Aclm) * Psl_dVds;
        Psdl_dVgs = Aclm * Ps0_dVgs + (1.0e0 - Aclm) * Psl_dVgs;
        if Psdl > Ps0 + Vds - epsm10 {
            Psdl = Ps0 + Vds - epsm10;
            Psdl_dVbs = Ps0_dVbs;
            Psdl_dVds = Ps0_dVds + 1.0;
            Psdl_dVgs = Ps0_dVgs;
        }
        if model.xqy != 0.0 {
            Ec = 0.0e0;
            Ec_dVbs = 0.0e0;
            Ec_dVds = 0.0e0;
            Ec_dVgs = 0.0e0;
            Ec_dT = 0.0e0;
        }
    } else {
        // Ec is removed from Lred calc. part
        if model.xqy != 0.0 {
            if Idd < C_IDD_MIN {
                Ec = 0.0e0;
                Ec_dVbs = 0.0e0;
                Ec_dVds = 0.0e0;
                Ec_dVgs = 0.0e0;
            } else {
                T1 = beta_inv / Leff;
                T1_dT = beta_inv_dT / Leff;
                T2 = 1.0 / Qn0;
                T3 = T2 * T2;
                Ec = Idd * T1 * T2;
                Ec_dVbs = T1 * (Idd_dVbs * T2 - Idd * Qn0_dVbs * T3);
                Ec_dVds = T1 * (Idd_dVds * T2 - Idd * Qn0_dVds * T3);
                Ec_dVgs = T1 * (Idd_dVgs * T2 - Idd * Qn0_dVgs * T3);
                Ec_dT = T1 * (Idd_dT * T2 - Idd * Qn0_dT * T3) + T1_dT * Idd * T2;
            }
        }
    }

    // -----------------------------------------------------------*
    // * Overlap charges
    // *-----------------
    Coovlps = ModeNML * model.coovlps + ModeRVS * model.coovlp;
    Coovlpd = ModeRVS * model.coovlps + ModeNML * model.coovlp;
    Lovers = ModeNML * here.lovers + ModeRVS * here.loverld;
    Loverd = ModeRVS * here.lovers + ModeNML * here.loverld;
    Novers = ModeNML * pParam.novers + ModeRVS * pParam.nover;
    Noverd = ModeRVS * pParam.novers + ModeNML * pParam.nover;
    CVDSOVER = pParam.cvdsover;

    // ---------------------------------------------------*
    // * Source side (mode-dependent)
    // *-----------------
    // -----------------------------------*
    // * Constant capacitance model
    // *-----------------
    if Coovlps == 0.0 {
        flg_overgiven = (ModeNML * (model.cgso_Given as i32 as f64)
            + ModeRVS * (model.cgdo_Given as i32 as f64));
        if truth(flg_overgiven) {
            Cgso = ModeNML * pParam.cgso + ModeRVS * pParam.cgdo;
            Cgso *= -here.weffcv_nf;
        } else {
            Cgso = -Cox0 * Lovers * here.weffcv_nf;
        }

        Qgso = -Cgso * Vgse;
        Qgso_dVbse = 0.0;
        Qgso_dVdse = 0.0;
        Qgso_dVgse = -Cgso;

        // -----------------------------------*
        // * Simplified model
        // *-----------------
    } else {
        // Coovlps != 0 begin
        if Lovers > 0.0 && Novers == 0.0 {
            cov_slp = modelMKS.ovslp;
            cov_mag = model.ovmag;
            T1 = Cox0 * here.weffcv_nf;
            T4 = cov_slp * T1 * (cov_mag + Vgs);
            T4_dVg = cov_slp * T1;
            T4_dVd = 0.0;
            T5 = Lovers * T1;
            T9 = 1.2e0 - Ps0;
            Qgos = Vgs * T5 - T4 * T9;
            Qgos_dVbs = T4 * Ps0_dVbs;
            Qgos_dVds = T4 * Ps0_dVds - T9 * T4_dVd;
            Qgos_dVgs = T5 + T4 * Ps0_dVgs - T9 * T4_dVg;
            Qgos_dT = T4 * Ps0_dT;

            // -----------------------------------*
            // * Surface potential model
            // *------------------------
        } else if Lovers > 0.0 && Novers >= 0.0 {
            Vgbgmt = Vgs - Vbs;
            Vgbgmt_dVbs = -1.0;
            Vgbgmt_dVds = 0.0;
            Vgbgmt_dVgs = 1.0;
            Vxbgmt = -Vbs;
            Vxbgmt_dVbs = -1.0;
            Vxbgmt_dVds = 0.0;
            Vxbgmt_dVgs = 0.0;

            Nover_func = Novers;
            cnst0over_func = ModeNML * here.cnst0overs + ModeRVS * here.cnst0over;
            cnst0over_func_dT = ModeNML * cnst0overs_dT + ModeRVS * cnst0over_dT;
            ps0ldinib_func = ModeNML * here.ps0ldinibs + ModeRVS * here.ps0ldinib;
            ps0ldinib_func_dT = ModeNML * ps0ldinibs_dT + ModeRVS * ps0ldinib_dT;

            // **********************************************************************
            //
            // HiSIM (Hiroshima University STARC IGFET Model)
            // Copyright (C) 2010 Hiroshima University & STARC
            //
            // MODEL NAME : HiSIM_HV
            // ( VERSION : 1  SUBVERSION : 2  REVISION : 1 )
            // Model Parameter VERSION : 1.21
            // FILE : hsmhveval_qover.h
            //
            // DATE : 2010.11.02
            //
            // released by
            // Hiroshima University &
            // Semiconductor Technology Academic Research Center (STARC)
            // **********************************************************************

            // Begin HSMHVevalQover

            // ---------------------------------------------------*
            // * Clamp -Vxbgmt.
            // *-----------------
            T0 = -Vxbgmt;
            if T0 > Vbs_bnd {
                T1 = T0 - Vbs_bnd;
                T1_dT = -Vbs_bnd_dT;
                T2 = Vbs_max - Vbs_bnd;
                T2_dT = Vbs_max_dT - Vbs_bnd_dT;

                (TY, T11, T0) = Fn_SUPoly4m(T1, T2);
                TY_dT = T1_dT * T11 + T2_dT * T0;

                T10 = Vbs_bnd + TY;
                T10_dT = Vbs_bnd_dT + TY_dT;
            } else {
                T10 = T0;
                T11 = 1.0;
                T10_dT = 0.0;
            }
            Vxbgmtcl = -T10;
            Vxbgmtcl_dVxbgmt = T11;
            Vxbgmtcl_dT = -T10_dT;

            fac1 = cnst0over_func * Cox0_inv;
            fac1_dVbs = 0.0;
            fac1_dVds = 0.0;
            fac1_dVgs = 0.0;
            fac1_dT = cnst0over_func_dT * Cox0_inv;

            fac1p2 = fac1 * fac1;
            fac1p2_dT = 2.0 * fac1 * fac1_dT;
            VgpLD = -Vgbgmt + pParam.vfbover;
            VgpLD_dVgb = -1.0e0;

            T0 = Nover_func / here.nin;
            Pb2over = 2.0 / beta * log(T0);
            T0_dT = -T0 / here.nin * Nin_dT;
            Pb2over_dT = -Pb2over / beta * beta_dT + 2.0 / beta / T0 * T0_dT;

            Vgb_fb_LD = -Vxbgmtcl;

            // -----------------------------------*
            // * QsuLD: total charge = Accumulation | Depletion+inversion
            // *-----------------
            if VgpLD < Vgb_fb_LD {
                // ---------------------------*
                // * Accumulation
                // *-----------------
                flg_ovzone = -1.0;
                T1 = 1.0 / (beta * cnst0over_func);
                T1_dT = -T1 * T1 * (beta_dT * cnst0over_func + beta * cnst0over_func_dT);
                TY = T1 * Cox0;
                Ac41 = 2.0 + 3.0 * C_SQRT_2 * TY;
                Ac4 = 8.0 * Ac41 * Ac41 * Ac41;
                TY_dT = T1_dT * Cox0;
                Ac41_dT = 3.0 * C_SQRT_2 * TY_dT;
                Ac4_dT = 8.0 * 3.0 * Ac41 * Ac41 * Ac41_dT;
                Ps0_min = here.eg - Pb2over;
                Ps0_min_dT = Eg_dT - Pb2over_dT;
                TX = beta * (VgpLD + Vxbgmtcl);
                TX_dVxb = beta * Vxbgmtcl_dVxbgmt;
                TX_dVgb = beta * VgpLD_dVgb;
                TX_dT = beta_dT * (VgpLD + Vxbgmtcl) + beta * Vxbgmtcl_dT;
                Ac31 = 7.0 * C_SQRT_2 - 9.0 * TY * (TX - 2.0);
                Ac31_dVxb = -9.0 * TY * TX_dVxb;
                Ac31_dVgb = -9.0 * TY * TX_dVgb;
                Ac31_dT = -9.0 * (TY_dT * (TX - 2.0) + TY * TX_dT);
                Ac3 = Ac31 * Ac31;
                T1 = 2.0 * Ac31;
                Ac3_dVxb = T1 * Ac31_dVxb;
                Ac3_dVgb = T1 * Ac31_dVgb;
                Ac3_dT = T1 * Ac31_dT;
                Ac2 = sqrt(Ac4 + Ac3);
                T1 = 0.5 / Ac2;
                Ac2_dVxb = T1 * Ac3_dVxb;
                Ac2_dVgb = T1 * Ac3_dVgb;
                Ac2_dT = T1 * (Ac4_dT + Ac3_dT);
                Ac1 = -7.0 * C_SQRT_2 + Ac2 + 9.0 * TY * (TX - 2.0);
                Ac1_dVxb = Ac2_dVxb + 9.0 * TY * TX_dVxb;
                Ac1_dVgb = Ac2_dVgb + 9.0 * TY * TX_dVgb;
                Ac1_dT = Ac2_dT + 9.0 * (TY_dT * (TX - 2.0) + TY * TX_dT);
                Acd = pow(Ac1, C_1o3);
                T1 = C_1o3 / (Acd * Acd);
                Acd_dVxb = Ac1_dVxb * T1;
                Acd_dVgb = Ac1_dVgb * T1;
                Acd_dT = Ac1_dT * T1;
                Acn = -4.0 * C_SQRT_2 - 12.0 * TY + 2.0 * Acd + C_SQRT_2 * Acd * Acd;
                T1 = 2.0 + 2.0 * C_SQRT_2 * Acd;
                Acn_dVxb = T1 * Acd_dVxb;
                Acn_dVgb = T1 * Acd_dVgb;
                Acn_dT = -12.0 * TY_dT + T1 * Acd_dT;
                Chi = Acn / Acd;
                T1 = 1.0 / (Acd * Acd);
                Chi_dVxb = (Acn_dVxb * Acd - Acn * Acd_dVxb) * T1;
                Chi_dVgb = (Acn_dVgb * Acd - Acn * Acd_dVgb) * T1;
                Chi_dT = (Acn_dT * Acd - Acn * Acd_dT) * T1;
                Psa = Chi * beta_inv - Vxbgmtcl;
                Psa_dVxb = Chi_dVxb * beta_inv - Vxbgmtcl_dVxbgmt;
                Psa_dVgb = Chi_dVgb * beta_inv;
                Psa_dT = Chi_dT * beta_inv + Chi * beta_inv_dT - Vxbgmtcl_dT;
                T1 = Psa + Vxbgmtcl;
                T1_dT = Psa_dT + Vxbgmtcl_dT;
                T2 = T1 / Ps0_min;
                T2_dT = (T1_dT * Ps0_min - T1 * Ps0_min_dT) / (Ps0_min * Ps0_min);
                T3 = sqrt(1.0 + (T2 * T2));
                T9 = T2 / T3 / Ps0_min;
                T3_dVd = T9 * (Psa_dVxb + Vxbgmtcl_dVxbgmt);
                T3_dVg = T9 * Psa_dVgb;
                T3_dT = T2_dT * T2 / T3;

                Ps0LD = T1 / T3 - Vxbgmtcl;
                T9 = 1.0 / (T3 * T3);
                Ps0LD_dVxb =
                    T9 * ((Psa_dVxb + Vxbgmtcl_dVxbgmt) * T3 - T1 * T3_dVd) - Vxbgmtcl_dVxbgmt;
                Ps0LD_dVgb = T9 * (Psa_dVgb * T3 - T1 * T3_dVg);
                Ps0LD_dT = T9 * (T1_dT * T3 - T1 * T3_dT) - Vxbgmtcl_dT;
                T2 = (VgpLD - Ps0LD);
                QsuLD = Cox0 * T2;
                QsuLD_dVxb = -Cox0 * Ps0LD_dVxb;
                QsuLD_dVgb = Cox0 * (VgpLD_dVgb - Ps0LD_dVgb);
                QsuLD_dT = Cox0 * (-Ps0LD_dT);
                QbuLD = QsuLD;
                QbuLD_dVxb = QsuLD_dVxb;
                QbuLD_dVgb = QsuLD_dVgb;
                QbuLD_dT = QsuLD_dT;
            } else {
                if model.coqovsm != 1.0 {
                    // -- COQOVSM != 1: Analytical solution --(Original)--

                    // ---------------------------*
                    // * Depletion and inversion
                    // *-----------------

                    // initial value for a few fixpoint iterations
                    // to get Ps0_iniA from simplified Poisson equation:
                    flg_ovzone = 2.0;
                    Chi = znbd3;
                    Chi_dVxb = beta * Vxbgmtcl_dVxbgmt;
                    Chi_dT = 0.0;
                    Chi_dVgb = Chi_dT;
                    Ps0_iniA = Chi / beta - Vxbgmtcl;
                    Ps0_iniA_dVxb = Chi_dVxb / beta - Vxbgmtcl_dVxbgmt;
                    Ps0_iniA_dVgb = Chi_dVgb / beta;
                    Ps0_iniA_dT = Chi_dT / beta - Chi * beta_dT / (beta * beta) - Vxbgmtcl_dT;
                    // 3 .. 5 iterations should be sufficient
                    lp_ld = 1.0;
                    while lp_ld <= 3.0 {
                        TY = exp(-Chi);
                        TY_dVxb = -Chi_dVxb * TY;
                        TY_dVgb = -Chi_dVgb * TY;
                        TY_dT = -Chi_dT * TY;
                        TX = 1.0e0
                            + 4.0e0 * (beta * (VgpLD + Vxbgmtcl) - 1.0e0 + TY) / (fac1p2 * beta2);
                        TX_dVxb = 4.0e0 * (beta * (Vxbgmtcl_dVxbgmt) + TY_dVxb) / (fac1p2 * beta2);
                        TX_dVgb = 4.0e0 * (beta * (VgpLD_dVgb) + TY_dVgb) / (fac1p2 * beta2);
                        T1 = (beta * (VgpLD + Vxbgmtcl) - 1.0e0 + TY);
                        T1_dT = beta_dT * (VgpLD + Vxbgmtcl) + beta * Vxbgmtcl_dT + TY_dT;
                        T3 = fac1p2 * beta2;
                        T3_dT = fac1p2_dT * beta2 + fac1p2 * (2.0 * beta * beta_dT);
                        TX_dT = 4.0 * (T1_dT * T3 - T1 * T3_dT) / (T3 * T3);
                        if TX < epsm10 {
                            TX = epsm10;
                            TX_dT = 0.0;
                            TX_dVgb = TX_dT;
                            TX_dVxb = TX_dVgb;
                        }

                        Ps0_iniA = VgpLD + fac1p2 * beta / 2.0e0 * (1.0e0 - sqrt(TX));
                        Ps0_iniA_dVxb = -fac1p2 * beta / 2.0e0 * TX_dVxb * 0.5 / sqrt(TX);
                        Ps0_iniA_dVgb =
                            VgpLD_dVgb - fac1p2 * beta / 2.0e0 * TX_dVgb * 0.5 / sqrt(TX);
                        T1 = fac1p2 * beta;
                        T1_dT = fac1p2_dT * beta + fac1p2 * beta_dT;
                        T2 = 1.0 - sqrt(TX);
                        T2_dT = -1.0e0 / (2.0e0 * sqrt(TX)) * TX_dT;
                        Ps0_iniA_dT = (T1_dT * T2 + T1 * T2_dT) / 2.0e0;
                        Chi = beta * (Ps0_iniA + Vxbgmtcl);
                        Chi_dVxb = beta * (Ps0_iniA_dVxb + Vxbgmtcl_dVxbgmt);
                        Chi_dVgb = beta * (Ps0_iniA_dVgb);
                        Chi_dT =
                            beta_dT * (Ps0_iniA + Vxbgmtcl) + beta * (Ps0_iniA_dT + Vxbgmtcl_dT);
                        lp_ld += 1.0;
                    }

                    if Chi < znbd3 {
                        flg_ovzone = 1.0;

                        // -----------------------------------*
                        // * zone-D1
                        // * - Ps0_iniA is the analytical solution of QovLD=Qb0 with
                        // *   Qb0 being approximated by 3-degree polynomial.
                        // *
                        // *   new: Inclusion of exp(-Chi) term at right border
                        // *-----------------
                        Tc = 0.7071067 + 1.0 / (beta * fac1);
                        Tc_dT = -(beta_dT * fac1 + beta * fac1_dT) / (beta2 * fac1p2);
                        Td = -(VgpLD + Vxbgmtcl) / fac1;
                        Td_dVxb = -Vxbgmtcl_dVxbgmt / fac1;
                        Td_dVgb = -VgpLD_dVgb / fac1;
                        Td_dT = -(Vxbgmtcl_dT * fac1 - (VgpLD + Vxbgmtcl) * fac1_dT) / fac1p2;
                        Tq = Tb * Tb * Tb / (27.0 * Ta * Ta * Ta) - Tb * Tc / (6.0 * Ta * Ta)
                            + Td / (2.0 * Ta);
                        Tq_dVxb = Td_dVxb / (2.0 * Ta);
                        Tq_dVgb = Td_dVgb / (2.0 * Ta);
                        Tq_dT = -Tb / (6.0 * Ta * Ta) * Tc_dT + Td_dT / (2.0 * Ta);
                        Tp = (3.0 * Ta * Tc - Tb * Tb) / (9.0 * Ta * Ta);
                        Tp_dT = Tc_dT / (3.0 * Ta);
                        T5 = sqrt(Tq * Tq + Tp * Tp * Tp);
                        T5_dVxb = 2.0 * Tq * Tq_dVxb / (2.0 * T5);
                        T5_dVgb = 2.0 * Tq * Tq_dVgb / (2.0 * T5);
                        T5_dT = (2.0 * Tq * Tq_dT + 3.0 * Tp * Tp * Tp_dT) / (2.0 * T5);
                        Tu = pow(-Tq + T5, C_1o3);
                        Tu_dVxb = Tu / (3.0 * (-Tq + T5)) * (-Tq_dVxb + T5_dVxb);
                        Tu_dVgb = Tu / (3.0 * (-Tq + T5)) * (-Tq_dVgb + T5_dVgb);
                        Tu_dT = Tu / (3.0 * (-Tq + T5)) * (-Tq_dT + T5_dT);
                        Tv = -pow(Tq + T5, C_1o3);
                        Tv_dVxb = Tv / (3.0 * (-Tq - T5)) * (-Tq_dVxb - T5_dVxb);
                        Tv_dVgb = Tv / (3.0 * (-Tq - T5)) * (-Tq_dVgb - T5_dVgb);
                        Tv_dT = Tv / (3.0 * (-Tq - T5)) * (-Tq_dT - T5_dT);
                        TX = Tu + Tv - Tb / (3.0 * Ta);
                        TX_dVxb = Tu_dVxb + Tv_dVxb;
                        TX_dVgb = Tu_dVgb + Tv_dVgb;
                        TX_dT = Tu_dT + Tv_dT;
                        Ps0_iniA = TX * beta_inv - Vxbgmtcl;
                        Ps0_iniA_dVxb = TX_dVxb * beta_inv - Vxbgmtcl_dVxbgmt;
                        Ps0_iniA_dVgb = TX_dVgb * beta_inv;
                        Ps0_iniA_dT = TX_dT * beta_inv + TX * beta_inv_dT - Vxbgmtcl_dT;

                        Chi = beta * (Ps0_iniA + Vxbgmtcl);
                        Chi_dVxb = beta * (Ps0_iniA_dVxb + Vxbgmtcl_dVxbgmt);
                        Chi_dVgb = beta * (Ps0_iniA_dVgb);
                        Chi_dT =
                            beta_dT * (Ps0_iniA + Vxbgmtcl) + beta * (Ps0_iniA_dT + Vxbgmtcl_dT);
                    }

                    if model.coqovsm > 0.0 {
                        // -----------------------------------*
                        // * - Ps0_iniB : upper bound.
                        // *-----------------
                        flg_ovzone += 2.0;

                        VgpLD_shift = VgpLD + Vxbgmtcl + 0.5;
                        VgpLD_shift_dVgb = VgpLD_dVgb;
                        VgpLD_shift_dVxb = Vxbgmtcl_dVxbgmt;
                        VgpLD_shift_dT = Vxbgmtcl_dT;
                        exp_bVbs = exp(beta * -Vxbgmtcl);
                        exp_bVbs_dVxb = -exp_bVbs * beta * Vxbgmtcl_dVxbgmt;
                        exp_bVbs_dT = -exp_bVbs * (beta_dT * Vxbgmtcl + beta * Vxbgmtcl_dT);
                        T0 = here.nin / Nover_func;
                        T0_dT = Nin_dT / Nover_func;
                        cnst1over = T0 * T0;
                        cnst1over_dT = 2.0 * T0 * T0_dT;
                        gamma = cnst1over * exp_bVbs;
                        gamma_dVxb = cnst1over * exp_bVbs_dVxb;
                        gamma_dT = cnst1over_dT * exp_bVbs + cnst1over * exp_bVbs_dT;
                        psi = beta * VgpLD_shift;
                        psi_dVgb = beta * VgpLD_shift_dVgb;
                        psi_dVxb = beta * VgpLD_shift_dVxb;
                        psi_dT = beta_dT * VgpLD_shift + beta * VgpLD_shift_dT;
                        T0 = beta2 * fac1p2;
                        T0_dT = 2.0 * beta * fac1 * (beta_dT * fac1 + beta * fac1_dT);

                        Chi_B = log(1.0 + psi * psi / (gamma * T0));
                        Chi_B_dpsi = 2.0 * psi / (gamma * T0) / (1.0 + psi * psi / (gamma * T0));
                        Chi_B_dgamma =
                            -psi * psi / (gamma * gamma * T0) / (1.0 + psi * psi / (gamma * T0));
                        Chi_B_dT =
                            -psi * psi / (gamma * T0 * T0) / (1.0 + psi * psi / (gamma * T0));
                        Chi_B_dVgb = Chi_B_dpsi * psi_dVgb;
                        Chi_B_dVxb = Chi_B_dpsi * psi_dVxb + Chi_B_dgamma * gamma_dVxb;
                        Chi_B_dT = Chi_B_dpsi * psi_dT + Chi_B_dgamma * gamma_dT + Chi_B_dT * T0_dT;
                        Ps0_iniB = Chi_B / beta - Vxbgmtcl;
                        Ps0_iniB_dVgb = Chi_B_dVgb / beta;
                        Ps0_iniB_dVxb = Chi_B_dVxb / beta - Vxbgmtcl_dVxbgmt;
                        Ps0_iniB_dT =
                            Chi_B_dT / beta - Chi_B / (beta * beta) * beta_dT - Vxbgmtcl_dT;

                        // construction of Ps0LD by taking Ps0_iniB as an upper limit of Ps0_iniA
                        // *
                        // * Limiting is done for Chi rather than for Ps0LD, to avoid shifting
                        // * for Fn_SU2

                        Chi_A = Chi;
                        Chi_A_dVxb = Chi_dVxb;
                        Chi_A_dVgb = Chi_dVgb;
                        Chi_A_dT = Chi_dT;

                        (Chi, T1, T2) = Fn_SU2(Chi_A, Chi_B, c_ps0ini_2 * 100.00);
                        Chi_dVgb = Chi_A_dVgb * T1 + Chi_B_dVgb * T2;
                        Chi_dVxb = Chi_A_dVxb * T1 + Chi_B_dVxb * T2;
                        Chi_dT = Chi_A_dT * T1 + Chi_B_dT * T2;

                        // updating Ps0LD
                        Ps0LD = Chi / beta - Vxbgmtcl;
                        Ps0LD_dVgb = Chi_dVgb / beta;
                        Ps0LD_dVxb = Chi_dVxb / beta - Vxbgmtcl_dVxbgmt;
                        Ps0LD_dT = Chi_dT / beta - Chi / (beta * beta) * beta_dT - Vxbgmtcl_dT;
                    }
                    T1 = Chi - 1.0 + exp(-Chi);
                    T1_dVxb = (1.0 - exp(-Chi)) * Chi_dVxb;
                    T1_dVgb = (1.0 - exp(-Chi)) * Chi_dVgb;
                    T1_dT = (1.0 - exp(-Chi)) * Chi_dT;
                    if T1 < epsm10 {
                        T1 = epsm10;
                        T1_dVxb = 0.0;
                        T1_dVgb = 0.0;
                        T1_dT = 0.0;
                    }
                    T2 = sqrt(T1);
                    QbuLD = cnst0over_func * T2;
                    T3 = cnst0over_func * 0.5 / T2;
                    QbuLD_dVxb = T3 * T1_dVxb;
                    QbuLD_dVgb = T3 * T1_dVgb;
                    QbuLD_dT = T3 * T1_dT + cnst0over_func_dT * T2;
                    // -----------------------------------------------------------*
                    // * QsuLD : Qovs or Qovd in unit area.
                    // * note: QsuLD = Qdep+Qinv.
                    // *-----------------
                    QsuLD = Cox0 * (VgpLD - Ps0LD);
                    QsuLD_dVxb = Cox0 * (-Ps0LD_dVxb);
                    QsuLD_dVgb = Cox0 * (VgpLD_dVgb - Ps0LD_dVgb);
                    QsuLD_dT = Cox0 * (-Ps0LD_dT);
                } else {
                    // -- COQOVSM == 1: Iterative solution ---------------

                    (T1, T0) = Fn_SZ(Pb2over + Vxbgmtcl, 1e-3);

                    VthLD = Pb2over
                        + 2.0 * pParam.vfbover
                        + sqrt(2.0 * C_QE * Nover_func * C_ESI * (T1)) * Cox0_inv;
                    // -----------------------------------*
                    // * Depletion
                    // *-----------------
                    TX = 1.0e0 + 4.0e0 * (beta * (VgpLD + Vxbgmtcl) - 1.0e0) / (fac1p2 * beta2);
                    TX = Fn_Max(TX, epsm10);
                    Ps0_iniA = VgpLD + fac1p2 * beta / 2.0e0 * (1.0e0 - sqrt(TX));
                    Chi = beta * (Ps0_iniA + Vxbgmtcl);
                    if Chi < znbd3 {
                        // -----------------------------------*
                        // * zone-D1/D2
                        // * - Ps0LD is the analytical solution of Qs=Qb0 with
                        // *   Qb0 being approximated to 3-degree polynomial.
                        // *-----------------
                        TY = beta * (VgpLD + Vxbgmtcl);
                        T1 = 1.0e0 / (cn_nc3 * beta * fac1);
                        T2 = 81.0 + 3.0 * T1;
                        T3 = -2916.0 - 81.0 * T1 + 27.0 * T1 * TY;
                        T4 = 1458.0 - 81.0 * (54.0 + T1) + 27.0 * T1 * TY;
                        T4 = T4 * T4;
                        T5 = pow(T3 + sqrt(4.0 * T2 * T2 * T2 + T4), C_1o3);
                        TX = 3.0 - (C_2p_1o3 * T2) / (3.0 * T5) + 1.0 / (3.0 * C_2p_1o3) * T5;
                        Ps0_iniA = TX * beta_inv - Vxbgmtcl;
                        Ps0_ini = Ps0_iniA;
                    } else if -Vgbgmt <= VthLD {
                        Ps0_ini = Ps0_iniA;
                    } else {
                        // -----------------------------------*
                        // * Strong inversion zone.
                        // * - Ps0_iniB : upper bound.
                        // *-----------------
                        T1 = ps0ldinib_func;
                        // (1 / cnst1 / cnstCoxi)
                        T2 = T1 * VgpLD * VgpLD;
                        T3 = beta + 2.0 / VgpLD;

                        Ps0_iniB = log(T2 + small) / T3;

                        (Ps0_ini, T1) = Fn_SU(Ps0_iniA, Ps0_iniB, c_ps0ini_2);
                    }
                    TX = -Vxbgmtcl + 0.5 * ps_conv;
                    if Ps0_ini < TX {
                        Ps0_ini = TX;
                    }

                    // ---------------------------------------------------*
                    // * Assign initial guess.
                    // *-----------------
                    Ps0LD = Ps0_ini;
                    // ---------------------------------------------------*
                    // * Calculation of Ps0LD. (beginning of Newton loop)
                    // * - Fs0 : Fs0 = 0 is the equation to be solved.
                    // * - dPs0 : correction value.
                    // *-----------------
                    exp_bVbs = exp(beta * -Vxbgmtcl);
                    T0 = here.nin / Nover_func;
                    cnst1over = T0 * T0;
                    cnst1over_dT = 2.0 * T0 * (Nin_dT / Nover_func);
                    cfs1 = cnst1over * exp_bVbs;
                    flg_conv = 0.0;
                    lp_s0 = 1.0;
                    while lp_s0 <= 2.0 * lp_s0_max + 1.0 {
                        Chi = beta * (Ps0LD + Vxbgmtcl);
                        if Chi < znbd5 {
                            // -------------------------------------------*
                            // * zone-D1/D2. (Ps0LD)
                            // *-----------------
                            fi = Chi * Chi * Chi * (cn_im53 + Chi * (cn_im54 + Chi * cn_im55));
                            fi_dChi = Chi
                                * Chi
                                * (3.0 * cn_im53 + Chi * (4.0 * cn_im54 + Chi * 5.0 * cn_im55));
                            fs01 = cfs1 * fi * fi;
                            fs01_dPs0 = cfs1 * beta * 2.0 * fi * fi_dChi;

                            fb = Chi
                                * (cn_nc51
                                    + Chi
                                        * (cn_nc52
                                            + Chi * (cn_nc53 + Chi * (cn_nc54 + Chi * cn_nc55))));
                            fb_dChi = cn_nc51
                                + Chi
                                    * (2.0 * cn_nc52
                                        + Chi
                                            * (3.0 * cn_nc53
                                                + Chi * (4.0 * cn_nc54 + Chi * 5.0 * cn_nc55)));
                            fs02 = sqrt(fb * fb + fs01 + small);
                            fs02_dPs0 = (beta * fb_dChi * 2.0 * fb + fs01_dPs0) / (fs02 + fs02);
                        } else {
                            // -------------------------------------------*
                            // * zone-D3. (Ps0LD)
                            // *-----------------
                            if Chi < large_arg {
                                // avoid exp_Chi to become extremely large
                                exp_Chi = exp(Chi);
                                fs01 = cfs1 * (exp_Chi - 1.0e0);
                                fs01_dPs0 = cfs1 * beta * (exp_Chi);
                            } else {
                                exp_bPs0 = exp(beta * Ps0LD);
                                fs01 = cnst1over * (exp_bPs0 - exp_bVbs);
                                fs01_dPs0 = cnst1over * beta * exp_bPs0;
                            }
                            fs02 = sqrt(Chi - 1.0 + fs01);
                            fs02_dPs0 = (beta + fs01_dPs0) / fs02 * 0.5;
                        }
                        // end of if ( Chi  ... ) block
                        // -----------------------------------------------------------*
                        // * Fs0
                        // *-----------------
                        Fs0 = VgpLD - Ps0LD - fac1 * fs02;
                        Fs0_dPs0 = -1.0e0 - fac1 * fs02_dPs0;

                        if flg_conv == 1.0 {
                            break;
                        }

                        dPs0 = -Fs0 / Fs0_dPs0;

                        // -------------------------------------------*
                        // * Update Ps0LD .
                        // *-----------------
                        dPlim = 0.5 * dP_max * (1.0 + Fn_Max(1.0e0, fabs(Ps0LD)));
                        if fabs(dPs0) > dPlim {
                            dPs0 = dPlim * Fn_Sgn(dPs0);
                        }

                        Ps0LD = Ps0LD + dPs0;

                        TX = -Vxbgmtcl + ps_conv / 2.0;
                        if Ps0LD < TX {
                            Ps0LD = TX;
                        }
                        // -------------------------------------------*
                        // * Check convergence.
                        // *-----------------
                        if fabs(dPs0) <= ps_conv && fabs(Fs0) <= gs_conv {
                            flg_conv = 1.0;
                        }
                        lp_s0 += 1.0;
                    }
                    // end of Ps0LD Newton loop

                    // -------------------------------------------*
                    // * Procedure for diverged case.
                    // *-----------------
                    if flg_conv == 0.0 {
                        // C2RS printf: fprintf ( stderr , "*** warning(HiSIM): Went Over Iteration Maximum (Ps0LD)\n" )
                        // C2RS printf: fprintf ( stderr , " -Vxbgmtcl = %e   Vgbgmt = %e\n" , - Vxbgmtcl , Vgbgmt )
                    }

                    // ---------------------------------------------------*
                    // * Evaluate derivatives of Ps0LD.
                    // *-----------------
                    Chi_dT = beta_dT * (Ps0LD + Vxbgmtcl) + beta * Vxbgmtcl_dT;
                    exp_bVbs_dT = -(beta_dT * Vxbgmtcl + beta * Vxbgmtcl_dT) * exp_bVbs;
                    cfs1_dT = exp_bVbs * cnst1over_dT + exp_bVbs_dT * cnst1over;

                    if Chi < znbd5 {
                        fs01_dVbs = cfs1 * beta * fi * (-fi + 2.0 * fi_dChi);
                        // fs01_dVxbgmtcl
                        fs01_dT = cfs1 * 2.0 * fi * fi_dChi * Chi_dT + fi * fi * cfs1_dT;
                        T2 = 1.0e0 / (fs02 + fs02);
                        fs02_dVbs = (beta * fb_dChi * 2.0 * fb + fs01_dVbs) * T2;
                        // fs02_dVxbgmtcl
                        fs02_dT = (2.0 * fb * fb_dChi * Chi_dT + fs01_dT) * T2;
                    } else {
                        if Chi < large_arg {
                            fs01_dVbs = cfs1 * beta;
                            // fs01_dVxbgmtcl
                            exp_Chi_dT = exp_Chi * Chi_dT;
                            fs01_dT = (exp_Chi - 1.0e0) * cfs1_dT + cfs1 * exp_Chi_dT;
                        } else {
                            fs01_dVbs = cfs1 * beta;
                            exp_bPs0_dT = exp_bPs0 * Ps0LD * beta_dT;
                            fs01_dT = cnst1over_dT * (exp_bPs0 - exp_bVbs)
                                + cnst1over * (exp_bPs0_dT - exp_bVbs_dT);
                        }
                        T2 = 0.5e0 / fs02;
                        fs02_dVbs = (beta + fs01_dVbs) * T2;
                        // fs02_dVxbgmtcl
                        fs02_dT = T2 * (Chi_dT + fs01_dT);
                    }

                    T1 = 1.0 / Fs0_dPs0;
                    Ps0LD_dVxb = -(-fac1 * fs02_dVbs) * T1;
                    Ps0LD_dVds = 0.0;
                    Ps0LD_dVgb = -(VgpLD_dVgb - fac1_dVgs * fs02) * T1;
                    Ps0LD_dT = -(-(fac1 * fs02_dT + fac1_dT * fs02)) * T1;

                    Chi_dT = beta_dT * (Ps0LD + Vxbgmtcl) + beta * (Ps0LD_dT + Vxbgmtcl_dT);

                    if Chi < znbd5 {
                        // -------------------------------------------*
                        // * zone-D1/D2. (Ps0LD)
                        // *-----------------
                        if Chi < znbd3 {
                            flg_ovzone = 1.0;
                        } else {
                            flg_ovzone = 2.0;
                        }

                        Xi0 = fb * fb + epsm10;
                        T1 = 2.0 * fb * fb_dChi * beta;
                        Xi0_dVbs = T1 * (Ps0LD_dVxb + 1.0);
                        // Xi0_dVxbgmtcl
                        Xi0_dVds = T1 * Ps0LD_dVds;
                        Xi0_dVgs = T1 * Ps0LD_dVgb;
                        Xi0_dT = 2.0 * fb * fb_dChi * Chi_dT;

                        Xi0p12 = fb + epsm10;
                        T1 = fb_dChi * beta;
                        Xi0p12_dVbs = T1 * (Ps0LD_dVxb + 1.0);
                        // Xi0p12_dVxbgmtcl
                        Xi0p12_dVds = T1 * Ps0LD_dVds;
                        Xi0p12_dVgs = T1 * Ps0LD_dVgb;
                        Xi0p12_dT = fb_dChi * Chi_dT;

                        Xi0p32 = fb * fb * fb + epsm10;
                        T1 = 3.0 * fb * fb * fb_dChi * beta;
                        Xi0p32_dVbs = T1 * (Ps0LD_dVxb + 1.0);
                        // Xi0p32_dVxbgmtcl
                        Xi0p32_dVds = T1 * Ps0LD_dVds;
                        Xi0p32_dVgs = T1 * Ps0LD_dVgb;
                        Xi0p32_dT = 3.0 * fb * fb * fb_dChi * Chi_dT;
                        fs01_dT = cfs1 * 2.0 * fi * fi_dChi * Chi_dT + fi * fi * cfs1_dT;
                        fs02_dT = (2.0 * fb * fb_dChi * Chi_dT + fs01_dT) * T2;
                    } else {
                        // -------------------------------------------*
                        // * zone-D3. (Ps0LD)
                        // *-----------------
                        flg_ovzone = 3.0;

                        Xi0 = Chi - 1.0e0;
                        Xi0_dVbs = beta * (Ps0LD_dVxb + 1.0e0);
                        // Xi0_dVxbgmtcl
                        Xi0_dVds = beta * Ps0LD_dVds;
                        Xi0_dVgs = beta * Ps0LD_dVgb;
                        Xi0_dT = Chi_dT;
                        Xi0p12 = sqrt(Xi0);
                        T1 = 0.5e0 / Xi0p12;
                        Xi0p12_dVbs = T1 * Xi0_dVbs;
                        Xi0p12_dVds = T1 * Xi0_dVds;
                        Xi0p12_dVgs = T1 * Xi0_dVgs;
                        Xi0p12_dT = T1 * Xi0_dT;
                        Xi0p32 = Xi0 * Xi0p12;
                        T1 = 1.5e0 * Xi0p12;
                        Xi0p32_dVbs = T1 * Xi0_dVbs;
                        Xi0p32_dVds = T1 * Xi0_dVds;
                        Xi0p32_dVgs = T1 * Xi0_dVgs;
                        Xi0p32_dT = T1 * Xi0_dT;

                        if Chi < large_arg {
                            exp_Chi_dT = exp_Chi * Chi_dT;
                            fs01_dT = (exp_Chi - 1.0e0) * cfs1_dT + cfs1 * exp_Chi_dT;
                        } else {
                            exp_bPs0_dT = exp_bPs0 * (beta_dT * Ps0LD + beta * Ps0LD_dT);
                            fs01_dT = cnst1over_dT * (exp_bPs0 - exp_bVbs)
                                + cnst1over * (exp_bPs0_dT - exp_bVbs_dT);
                        }
                        fs02_dT = T2 * (Chi_dT + fs01_dT);
                    }
                    // end of if ( Chi  ... ) block
                    // -----------------------------------------------------------*
                    // * - Recalculate the derivatives of fs01 and fs02.
                    // *-----------------
                    fs01_dVbs = Ps0LD_dVxb * fs01_dPs0 + fs01_dVbs;
                    fs01_dVds = Ps0LD_dVds * fs01_dPs0;
                    fs01_dVgs = Ps0LD_dVgb * fs01_dPs0;
                    fs02_dVbs = Ps0LD_dVxb * fs02_dPs0 + fs02_dVbs;
                    fs02_dVxb = Ps0LD_dVds * fs02_dPs0;
                    fs02_dVgb = Ps0LD_dVgb * fs02_dPs0;

                    // -----------------------------------------------------------*
                    // * QbuLD and QiuLD
                    // *-----------------
                    QbuLD = cnst0over_func * Xi0p12;
                    QbuLD_dVxb = cnst0over_func * Xi0p12_dVbs;
                    QbuLD_dVgb = cnst0over_func * Xi0p12_dVgs;
                    QbuLD_dT = cnst0over_func * Xi0p12_dT + cnst0over_func_dT * Xi0p12;

                    T1 = 1.0 / (fs02 + Xi0p12);
                    QiuLD = cnst0over_func * fs01 * T1;
                    T2 = 1.0 / (fs01 + epsm10);
                    QiuLD_dVbs = QiuLD * (fs01_dVbs * T2 - (fs02_dVbs + Xi0p12_dVbs) * T1);
                    QiuLD_dVgs = QiuLD * (fs01_dVgs * T2 - (fs02_dVgb + Xi0p12_dVgs) * T1);
                    T1_dT = -T1 * T1 * (fs02_dT + Xi0p12_dT);
                    QiuLD_dT = cnst0over_func * (fs01 * T1_dT + T1 * fs01_dT)
                        + fs01 * T1 * cnst0over_func_dT;

                    // -----------------------------------------------------------*
                    // * make QiuLD=0 if VgVt <= VgVt_small
                    // *-----------------
                    if QiuLD * Cox_inv <= VgVt_small {
                        flg_ovzone = 4.0;
                        QiuLD = 0.0;
                        QiuLD_dVbs = 0.0;
                        QiuLD_dVgs = 0.0;
                        QiuLD_dT = 0.0;
                    }

                    // -----------------------------------------------------------*
                    // * Extrapolation: X_dVxbgmt = X_dVxbgmtcl * Vxbgmtcl_dVxbgmt
                    // *-----------------
                    QbuLD_dVxb *= Vxbgmtcl_dVxbgmt;
                    QiuLD_dVbs *= Vxbgmtcl_dVxbgmt;

                    // -----------------------------------------------------------*
                    // * Total overlap charge
                    // *-----------------
                    QsuLD = QbuLD + QiuLD;
                    QsuLD_dVxb = QbuLD_dVxb + QiuLD_dVbs;
                    QsuLD_dVgb = QbuLD_dVgb + QiuLD_dVgs;
                    QsuLD_dT = QbuLD_dT + QiuLD_dT;
                }
                // end of COQOVSM branches
            }
            // end of Vgbgmt region blocks
            // convert to source ref.
            QsuLD_dVbs = QsuLD_dVxb * Vxbgmt_dVbs + QsuLD_dVgb * Vgbgmt_dVbs;
            QsuLD_dVds = QsuLD_dVxb * Vxbgmt_dVds + QsuLD_dVgb * Vgbgmt_dVds;
            QsuLD_dVgs = QsuLD_dVxb * Vxbgmt_dVgs + QsuLD_dVgb * Vgbgmt_dVgs;

            QbuLD_dVbs = QbuLD_dVxb * Vxbgmt_dVbs + QbuLD_dVgb * Vgbgmt_dVbs;
            QbuLD_dVds = QbuLD_dVxb * Vxbgmt_dVds + QbuLD_dVgb * Vgbgmt_dVds;
            QbuLD_dVgs = QbuLD_dVxb * Vxbgmt_dVgs + QbuLD_dVgb * Vgbgmt_dVgs;
            // additional Vds dependency
            // QsuLD += model->HSMHV_cvdsover * Cox0 * Vdsgmt ;
            // QsuLD_dVds += model->HSMHV_cvdsover * Cox0 ;
            // inversion charge = total - depletion
            QiuLD = QsuLD - QbuLD;
            QiuLD_dVbs = QsuLD_dVbs - QbuLD_dVbs;
            QiuLD_dVds = QsuLD_dVds - QbuLD_dVds;
            QiuLD_dVgs = QsuLD_dVgs - QbuLD_dVgs;
            QiuLD_dT = QsuLD_dT - QbuLD_dT;

            // End HSMHVevalQover

            T4 = here.weffcv_nf * Lovers * (1.0 - CVDSOVER);

            Qovs = T4 * QsuLD;
            Qovs_dVds = T4 * QsuLD_dVds;
            Qovs_dVgs = T4 * QsuLD_dVgs;
            Qovs_dVbs = T4 * QsuLD_dVbs;
            Qovs_dT = T4 * QsuLD_dT;
            QisLD = T4 * QiuLD;
            QisLD_dVbs = T4 * QiuLD_dVbs;
            QisLD_dVds = T4 * QiuLD_dVds;
            QisLD_dVgs = T4 * QiuLD_dVgs;
            QisLD_dT = T4 * QiuLD_dT;
            QbsLD = T4 * QbuLD;
            QbsLD_dVbs = T4 * QbuLD_dVbs;
            QbsLD_dVds = T4 * QbuLD_dVds;
            QbsLD_dVgs = T4 * QbuLD_dVgs;
            QbsLD_dT = T4 * QbuLD_dT;

            if CVDSOVER != 0.0 {
                // Qovsext begin
                Vgbgmt = Vgse - Vbs;
                Vgbgmt_dVbs = -1.0;
                Vgbgmt_dVds = 0.0;
                Vgbgmt_dVgs = 1.0;
                Vxbgmt = -Vbs;
                Vxbgmt_dVbs = -1.0;
                Vxbgmt_dVds = 0.0;
                Vxbgmt_dVgs = 0.0;
                // **********************************************************************
                //
                // HiSIM (Hiroshima University STARC IGFET Model)
                // Copyright (C) 2010 Hiroshima University & STARC
                //
                // MODEL NAME : HiSIM_HV
                // ( VERSION : 1  SUBVERSION : 2  REVISION : 1 )
                // Model Parameter VERSION : 1.21
                // FILE : hsmhveval_qover.h
                //
                // DATE : 2010.11.02
                //
                // released by
                // Hiroshima University &
                // Semiconductor Technology Academic Research Center (STARC)
                // **********************************************************************

                // Begin HSMHVevalQover

                // ---------------------------------------------------*
                // * Clamp -Vxbgmt.
                // *-----------------
                T0 = -Vxbgmt;
                if T0 > Vbs_bnd {
                    T1 = T0 - Vbs_bnd;
                    T1_dT = -Vbs_bnd_dT;
                    T2 = Vbs_max - Vbs_bnd;
                    T2_dT = Vbs_max_dT - Vbs_bnd_dT;

                    (TY, T11, T0) = Fn_SUPoly4m(T1, T2);
                    TY_dT = T1_dT * T11 + T2_dT * T0;

                    T10 = Vbs_bnd + TY;
                    T10_dT = Vbs_bnd_dT + TY_dT;
                } else {
                    T10 = T0;
                    T11 = 1.0;
                    T10_dT = 0.0;
                }
                Vxbgmtcl = -T10;
                Vxbgmtcl_dVxbgmt = T11;
                Vxbgmtcl_dT = -T10_dT;

                fac1 = cnst0over_func * Cox0_inv;
                fac1_dVbs = 0.0;
                fac1_dVds = 0.0;
                fac1_dVgs = 0.0;
                fac1_dT = cnst0over_func_dT * Cox0_inv;

                fac1p2 = fac1 * fac1;
                fac1p2_dT = 2.0 * fac1 * fac1_dT;
                VgpLD = -Vgbgmt + pParam.vfbover;
                VgpLD_dVgb = -1.0e0;

                T0 = Nover_func / here.nin;
                Pb2over = 2.0 / beta * log(T0);
                T0_dT = -T0 / here.nin * Nin_dT;
                Pb2over_dT = -Pb2over / beta * beta_dT + 2.0 / beta / T0 * T0_dT;

                Vgb_fb_LD = -Vxbgmtcl;

                // -----------------------------------*
                // * QsuLD: total charge = Accumulation | Depletion+inversion
                // *-----------------
                if VgpLD < Vgb_fb_LD {
                    // ---------------------------*
                    // * Accumulation
                    // *-----------------
                    flg_ovzone = -1.0;
                    T1 = 1.0 / (beta * cnst0over_func);
                    T1_dT = -T1 * T1 * (beta_dT * cnst0over_func + beta * cnst0over_func_dT);
                    TY = T1 * Cox0;
                    Ac41 = 2.0 + 3.0 * C_SQRT_2 * TY;
                    Ac4 = 8.0 * Ac41 * Ac41 * Ac41;
                    TY_dT = T1_dT * Cox0;
                    Ac41_dT = 3.0 * C_SQRT_2 * TY_dT;
                    Ac4_dT = 8.0 * 3.0 * Ac41 * Ac41 * Ac41_dT;
                    Ps0_min = here.eg - Pb2over;
                    Ps0_min_dT = Eg_dT - Pb2over_dT;
                    TX = beta * (VgpLD + Vxbgmtcl);
                    TX_dVxb = beta * Vxbgmtcl_dVxbgmt;
                    TX_dVgb = beta * VgpLD_dVgb;
                    TX_dT = beta_dT * (VgpLD + Vxbgmtcl) + beta * Vxbgmtcl_dT;
                    Ac31 = 7.0 * C_SQRT_2 - 9.0 * TY * (TX - 2.0);
                    Ac31_dVxb = -9.0 * TY * TX_dVxb;
                    Ac31_dVgb = -9.0 * TY * TX_dVgb;
                    Ac31_dT = -9.0 * (TY_dT * (TX - 2.0) + TY * TX_dT);
                    Ac3 = Ac31 * Ac31;
                    T1 = 2.0 * Ac31;
                    Ac3_dVxb = T1 * Ac31_dVxb;
                    Ac3_dVgb = T1 * Ac31_dVgb;
                    Ac3_dT = T1 * Ac31_dT;
                    Ac2 = sqrt(Ac4 + Ac3);
                    T1 = 0.5 / Ac2;
                    Ac2_dVxb = T1 * Ac3_dVxb;
                    Ac2_dVgb = T1 * Ac3_dVgb;
                    Ac2_dT = T1 * (Ac4_dT + Ac3_dT);
                    Ac1 = -7.0 * C_SQRT_2 + Ac2 + 9.0 * TY * (TX - 2.0);
                    Ac1_dVxb = Ac2_dVxb + 9.0 * TY * TX_dVxb;
                    Ac1_dVgb = Ac2_dVgb + 9.0 * TY * TX_dVgb;
                    Ac1_dT = Ac2_dT + 9.0 * (TY_dT * (TX - 2.0) + TY * TX_dT);
                    Acd = pow(Ac1, C_1o3);
                    T1 = C_1o3 / (Acd * Acd);
                    Acd_dVxb = Ac1_dVxb * T1;
                    Acd_dVgb = Ac1_dVgb * T1;
                    Acd_dT = Ac1_dT * T1;
                    Acn = -4.0 * C_SQRT_2 - 12.0 * TY + 2.0 * Acd + C_SQRT_2 * Acd * Acd;
                    T1 = 2.0 + 2.0 * C_SQRT_2 * Acd;
                    Acn_dVxb = T1 * Acd_dVxb;
                    Acn_dVgb = T1 * Acd_dVgb;
                    Acn_dT = -12.0 * TY_dT + T1 * Acd_dT;
                    Chi = Acn / Acd;
                    T1 = 1.0 / (Acd * Acd);
                    Chi_dVxb = (Acn_dVxb * Acd - Acn * Acd_dVxb) * T1;
                    Chi_dVgb = (Acn_dVgb * Acd - Acn * Acd_dVgb) * T1;
                    Chi_dT = (Acn_dT * Acd - Acn * Acd_dT) * T1;
                    Psa = Chi * beta_inv - Vxbgmtcl;
                    Psa_dVxb = Chi_dVxb * beta_inv - Vxbgmtcl_dVxbgmt;
                    Psa_dVgb = Chi_dVgb * beta_inv;
                    Psa_dT = Chi_dT * beta_inv + Chi * beta_inv_dT - Vxbgmtcl_dT;
                    T1 = Psa + Vxbgmtcl;
                    T1_dT = Psa_dT + Vxbgmtcl_dT;
                    T2 = T1 / Ps0_min;
                    T2_dT = (T1_dT * Ps0_min - T1 * Ps0_min_dT) / (Ps0_min * Ps0_min);
                    T3 = sqrt(1.0 + (T2 * T2));
                    T9 = T2 / T3 / Ps0_min;
                    T3_dVd = T9 * (Psa_dVxb + Vxbgmtcl_dVxbgmt);
                    T3_dVg = T9 * Psa_dVgb;
                    T3_dT = T2_dT * T2 / T3;

                    Ps0LD = T1 / T3 - Vxbgmtcl;
                    T9 = 1.0 / (T3 * T3);
                    Ps0LD_dVxb =
                        T9 * ((Psa_dVxb + Vxbgmtcl_dVxbgmt) * T3 - T1 * T3_dVd) - Vxbgmtcl_dVxbgmt;
                    Ps0LD_dVgb = T9 * (Psa_dVgb * T3 - T1 * T3_dVg);
                    Ps0LD_dT = T9 * (T1_dT * T3 - T1 * T3_dT) - Vxbgmtcl_dT;
                    T2 = (VgpLD - Ps0LD);
                    QsuLD = Cox0 * T2;
                    QsuLD_dVxb = -Cox0 * Ps0LD_dVxb;
                    QsuLD_dVgb = Cox0 * (VgpLD_dVgb - Ps0LD_dVgb);
                    QsuLD_dT = Cox0 * (-Ps0LD_dT);
                    QbuLD = QsuLD;
                    QbuLD_dVxb = QsuLD_dVxb;
                    QbuLD_dVgb = QsuLD_dVgb;
                    QbuLD_dT = QsuLD_dT;
                } else {
                    if model.coqovsm != 1.0 {
                        // -- COQOVSM != 1: Analytical solution --(Original)--

                        // ---------------------------*
                        // * Depletion and inversion
                        // *-----------------

                        // initial value for a few fixpoint iterations
                        // to get Ps0_iniA from simplified Poisson equation:
                        flg_ovzone = 2.0;
                        Chi = znbd3;
                        Chi_dVxb = beta * Vxbgmtcl_dVxbgmt;
                        Chi_dT = 0.0;
                        Chi_dVgb = Chi_dT;
                        Ps0_iniA = Chi / beta - Vxbgmtcl;
                        Ps0_iniA_dVxb = Chi_dVxb / beta - Vxbgmtcl_dVxbgmt;
                        Ps0_iniA_dVgb = Chi_dVgb / beta;
                        Ps0_iniA_dT = Chi_dT / beta - Chi * beta_dT / (beta * beta) - Vxbgmtcl_dT;
                        // 3 .. 5 iterations should be sufficient
                        lp_ld = 1.0;
                        while lp_ld <= 3.0 {
                            TY = exp(-Chi);
                            TY_dVxb = -Chi_dVxb * TY;
                            TY_dVgb = -Chi_dVgb * TY;
                            TY_dT = -Chi_dT * TY;
                            TX = 1.0e0
                                + 4.0e0 * (beta * (VgpLD + Vxbgmtcl) - 1.0e0 + TY)
                                    / (fac1p2 * beta2);
                            TX_dVxb =
                                4.0e0 * (beta * (Vxbgmtcl_dVxbgmt) + TY_dVxb) / (fac1p2 * beta2);
                            TX_dVgb = 4.0e0 * (beta * (VgpLD_dVgb) + TY_dVgb) / (fac1p2 * beta2);
                            T1 = (beta * (VgpLD + Vxbgmtcl) - 1.0e0 + TY);
                            T1_dT = beta_dT * (VgpLD + Vxbgmtcl) + beta * Vxbgmtcl_dT + TY_dT;
                            T3 = fac1p2 * beta2;
                            T3_dT = fac1p2_dT * beta2 + fac1p2 * (2.0 * beta * beta_dT);
                            TX_dT = 4.0 * (T1_dT * T3 - T1 * T3_dT) / (T3 * T3);
                            if TX < epsm10 {
                                TX = epsm10;
                                TX_dT = 0.0;
                                TX_dVgb = TX_dT;
                                TX_dVxb = TX_dVgb;
                            }

                            Ps0_iniA = VgpLD + fac1p2 * beta / 2.0e0 * (1.0e0 - sqrt(TX));
                            Ps0_iniA_dVxb = -fac1p2 * beta / 2.0e0 * TX_dVxb * 0.5 / sqrt(TX);
                            Ps0_iniA_dVgb =
                                VgpLD_dVgb - fac1p2 * beta / 2.0e0 * TX_dVgb * 0.5 / sqrt(TX);
                            T1 = fac1p2 * beta;
                            T1_dT = fac1p2_dT * beta + fac1p2 * beta_dT;
                            T2 = 1.0 - sqrt(TX);
                            T2_dT = -1.0e0 / (2.0e0 * sqrt(TX)) * TX_dT;
                            Ps0_iniA_dT = (T1_dT * T2 + T1 * T2_dT) / 2.0e0;
                            Chi = beta * (Ps0_iniA + Vxbgmtcl);
                            Chi_dVxb = beta * (Ps0_iniA_dVxb + Vxbgmtcl_dVxbgmt);
                            Chi_dVgb = beta * (Ps0_iniA_dVgb);
                            Chi_dT = beta_dT * (Ps0_iniA + Vxbgmtcl)
                                + beta * (Ps0_iniA_dT + Vxbgmtcl_dT);
                            lp_ld += 1.0;
                        }

                        if Chi < znbd3 {
                            flg_ovzone = 1.0;

                            // -----------------------------------*
                            // * zone-D1
                            // * - Ps0_iniA is the analytical solution of QovLD=Qb0 with
                            // *   Qb0 being approximated by 3-degree polynomial.
                            // *
                            // *   new: Inclusion of exp(-Chi) term at right border
                            // *-----------------
                            Tc = 0.7071067 + 1.0 / (beta * fac1);
                            Tc_dT = -(beta_dT * fac1 + beta * fac1_dT) / (beta2 * fac1p2);
                            Td = -(VgpLD + Vxbgmtcl) / fac1;
                            Td_dVxb = -Vxbgmtcl_dVxbgmt / fac1;
                            Td_dVgb = -VgpLD_dVgb / fac1;
                            Td_dT = -(Vxbgmtcl_dT * fac1 - (VgpLD + Vxbgmtcl) * fac1_dT) / fac1p2;
                            Tq = Tb * Tb * Tb / (27.0 * Ta * Ta * Ta) - Tb * Tc / (6.0 * Ta * Ta)
                                + Td / (2.0 * Ta);
                            Tq_dVxb = Td_dVxb / (2.0 * Ta);
                            Tq_dVgb = Td_dVgb / (2.0 * Ta);
                            Tq_dT = -Tb / (6.0 * Ta * Ta) * Tc_dT + Td_dT / (2.0 * Ta);
                            Tp = (3.0 * Ta * Tc - Tb * Tb) / (9.0 * Ta * Ta);
                            Tp_dT = Tc_dT / (3.0 * Ta);
                            T5 = sqrt(Tq * Tq + Tp * Tp * Tp);
                            T5_dVxb = 2.0 * Tq * Tq_dVxb / (2.0 * T5);
                            T5_dVgb = 2.0 * Tq * Tq_dVgb / (2.0 * T5);
                            T5_dT = (2.0 * Tq * Tq_dT + 3.0 * Tp * Tp * Tp_dT) / (2.0 * T5);
                            Tu = pow(-Tq + T5, C_1o3);
                            Tu_dVxb = Tu / (3.0 * (-Tq + T5)) * (-Tq_dVxb + T5_dVxb);
                            Tu_dVgb = Tu / (3.0 * (-Tq + T5)) * (-Tq_dVgb + T5_dVgb);
                            Tu_dT = Tu / (3.0 * (-Tq + T5)) * (-Tq_dT + T5_dT);
                            Tv = -pow(Tq + T5, C_1o3);
                            Tv_dVxb = Tv / (3.0 * (-Tq - T5)) * (-Tq_dVxb - T5_dVxb);
                            Tv_dVgb = Tv / (3.0 * (-Tq - T5)) * (-Tq_dVgb - T5_dVgb);
                            Tv_dT = Tv / (3.0 * (-Tq - T5)) * (-Tq_dT - T5_dT);
                            TX = Tu + Tv - Tb / (3.0 * Ta);
                            TX_dVxb = Tu_dVxb + Tv_dVxb;
                            TX_dVgb = Tu_dVgb + Tv_dVgb;
                            TX_dT = Tu_dT + Tv_dT;
                            Ps0_iniA = TX * beta_inv - Vxbgmtcl;
                            Ps0_iniA_dVxb = TX_dVxb * beta_inv - Vxbgmtcl_dVxbgmt;
                            Ps0_iniA_dVgb = TX_dVgb * beta_inv;
                            Ps0_iniA_dT = TX_dT * beta_inv + TX * beta_inv_dT - Vxbgmtcl_dT;

                            Chi = beta * (Ps0_iniA + Vxbgmtcl);
                            Chi_dVxb = beta * (Ps0_iniA_dVxb + Vxbgmtcl_dVxbgmt);
                            Chi_dVgb = beta * (Ps0_iniA_dVgb);
                            Chi_dT = beta_dT * (Ps0_iniA + Vxbgmtcl)
                                + beta * (Ps0_iniA_dT + Vxbgmtcl_dT);
                        }

                        if model.coqovsm > 0.0 {
                            // -----------------------------------*
                            // * - Ps0_iniB : upper bound.
                            // *-----------------
                            flg_ovzone += 2.0;

                            VgpLD_shift = VgpLD + Vxbgmtcl + 0.5;
                            VgpLD_shift_dVgb = VgpLD_dVgb;
                            VgpLD_shift_dVxb = Vxbgmtcl_dVxbgmt;
                            VgpLD_shift_dT = Vxbgmtcl_dT;
                            exp_bVbs = exp(beta * -Vxbgmtcl);
                            exp_bVbs_dVxb = -exp_bVbs * beta * Vxbgmtcl_dVxbgmt;
                            exp_bVbs_dT = -exp_bVbs * (beta_dT * Vxbgmtcl + beta * Vxbgmtcl_dT);
                            T0 = here.nin / Nover_func;
                            T0_dT = Nin_dT / Nover_func;
                            cnst1over = T0 * T0;
                            cnst1over_dT = 2.0 * T0 * T0_dT;
                            gamma = cnst1over * exp_bVbs;
                            gamma_dVxb = cnst1over * exp_bVbs_dVxb;
                            gamma_dT = cnst1over_dT * exp_bVbs + cnst1over * exp_bVbs_dT;
                            psi = beta * VgpLD_shift;
                            psi_dVgb = beta * VgpLD_shift_dVgb;
                            psi_dVxb = beta * VgpLD_shift_dVxb;
                            psi_dT = beta_dT * VgpLD_shift + beta * VgpLD_shift_dT;
                            T0 = beta2 * fac1p2;
                            T0_dT = 2.0 * beta * fac1 * (beta_dT * fac1 + beta * fac1_dT);

                            Chi_B = log(1.0 + psi * psi / (gamma * T0));
                            Chi_B_dpsi =
                                2.0 * psi / (gamma * T0) / (1.0 + psi * psi / (gamma * T0));
                            Chi_B_dgamma = -psi * psi
                                / (gamma * gamma * T0)
                                / (1.0 + psi * psi / (gamma * T0));
                            Chi_B_dT =
                                -psi * psi / (gamma * T0 * T0) / (1.0 + psi * psi / (gamma * T0));
                            Chi_B_dVgb = Chi_B_dpsi * psi_dVgb;
                            Chi_B_dVxb = Chi_B_dpsi * psi_dVxb + Chi_B_dgamma * gamma_dVxb;
                            Chi_B_dT =
                                Chi_B_dpsi * psi_dT + Chi_B_dgamma * gamma_dT + Chi_B_dT * T0_dT;
                            Ps0_iniB = Chi_B / beta - Vxbgmtcl;
                            Ps0_iniB_dVgb = Chi_B_dVgb / beta;
                            Ps0_iniB_dVxb = Chi_B_dVxb / beta - Vxbgmtcl_dVxbgmt;
                            Ps0_iniB_dT =
                                Chi_B_dT / beta - Chi_B / (beta * beta) * beta_dT - Vxbgmtcl_dT;

                            // construction of Ps0LD by taking Ps0_iniB as an upper limit of Ps0_iniA
                            // *
                            // * Limiting is done for Chi rather than for Ps0LD, to avoid shifting
                            // * for Fn_SU2

                            Chi_A = Chi;
                            Chi_A_dVxb = Chi_dVxb;
                            Chi_A_dVgb = Chi_dVgb;
                            Chi_A_dT = Chi_dT;

                            (Chi, T1, T2) = Fn_SU2(Chi_A, Chi_B, c_ps0ini_2 * 100.00);
                            Chi_dVgb = Chi_A_dVgb * T1 + Chi_B_dVgb * T2;
                            Chi_dVxb = Chi_A_dVxb * T1 + Chi_B_dVxb * T2;
                            Chi_dT = Chi_A_dT * T1 + Chi_B_dT * T2;

                            // updating Ps0LD
                            Ps0LD = Chi / beta - Vxbgmtcl;
                            Ps0LD_dVgb = Chi_dVgb / beta;
                            Ps0LD_dVxb = Chi_dVxb / beta - Vxbgmtcl_dVxbgmt;
                            Ps0LD_dT = Chi_dT / beta - Chi / (beta * beta) * beta_dT - Vxbgmtcl_dT;
                        }
                        T1 = Chi - 1.0 + exp(-Chi);
                        T1_dVxb = (1.0 - exp(-Chi)) * Chi_dVxb;
                        T1_dVgb = (1.0 - exp(-Chi)) * Chi_dVgb;
                        T1_dT = (1.0 - exp(-Chi)) * Chi_dT;
                        if T1 < epsm10 {
                            T1 = epsm10;
                            T1_dVxb = 0.0;
                            T1_dVgb = 0.0;
                            T1_dT = 0.0;
                        }
                        T2 = sqrt(T1);
                        QbuLD = cnst0over_func * T2;
                        T3 = cnst0over_func * 0.5 / T2;
                        QbuLD_dVxb = T3 * T1_dVxb;
                        QbuLD_dVgb = T3 * T1_dVgb;
                        QbuLD_dT = T3 * T1_dT + cnst0over_func_dT * T2;
                        // -----------------------------------------------------------*
                        // * QsuLD : Qovs or Qovd in unit area.
                        // * note: QsuLD = Qdep+Qinv.
                        // *-----------------
                        QsuLD = Cox0 * (VgpLD - Ps0LD);
                        QsuLD_dVxb = Cox0 * (-Ps0LD_dVxb);
                        QsuLD_dVgb = Cox0 * (VgpLD_dVgb - Ps0LD_dVgb);
                        QsuLD_dT = Cox0 * (-Ps0LD_dT);
                    } else {
                        // -- COQOVSM == 1: Iterative solution ---------------

                        (T1, T0) = Fn_SZ(Pb2over + Vxbgmtcl, 1e-3);

                        VthLD = Pb2over
                            + 2.0 * pParam.vfbover
                            + sqrt(2.0 * C_QE * Nover_func * C_ESI * (T1)) * Cox0_inv;
                        // -----------------------------------*
                        // * Depletion
                        // *-----------------
                        TX = 1.0e0 + 4.0e0 * (beta * (VgpLD + Vxbgmtcl) - 1.0e0) / (fac1p2 * beta2);
                        TX = Fn_Max(TX, epsm10);
                        Ps0_iniA = VgpLD + fac1p2 * beta / 2.0e0 * (1.0e0 - sqrt(TX));
                        Chi = beta * (Ps0_iniA + Vxbgmtcl);
                        if Chi < znbd3 {
                            // -----------------------------------*
                            // * zone-D1/D2
                            // * - Ps0LD is the analytical solution of Qs=Qb0 with
                            // *   Qb0 being approximated to 3-degree polynomial.
                            // *-----------------
                            TY = beta * (VgpLD + Vxbgmtcl);
                            T1 = 1.0e0 / (cn_nc3 * beta * fac1);
                            T2 = 81.0 + 3.0 * T1;
                            T3 = -2916.0 - 81.0 * T1 + 27.0 * T1 * TY;
                            T4 = 1458.0 - 81.0 * (54.0 + T1) + 27.0 * T1 * TY;
                            T4 = T4 * T4;
                            T5 = pow(T3 + sqrt(4.0 * T2 * T2 * T2 + T4), C_1o3);
                            TX = 3.0 - (C_2p_1o3 * T2) / (3.0 * T5) + 1.0 / (3.0 * C_2p_1o3) * T5;
                            Ps0_iniA = TX * beta_inv - Vxbgmtcl;
                            Ps0_ini = Ps0_iniA;
                        } else if -Vgbgmt <= VthLD {
                            Ps0_ini = Ps0_iniA;
                        } else {
                            // -----------------------------------*
                            // * Strong inversion zone.
                            // * - Ps0_iniB : upper bound.
                            // *-----------------
                            T1 = ps0ldinib_func;
                            // (1 / cnst1 / cnstCoxi)
                            T2 = T1 * VgpLD * VgpLD;
                            T3 = beta + 2.0 / VgpLD;

                            Ps0_iniB = log(T2 + small) / T3;

                            (Ps0_ini, T1) = Fn_SU(Ps0_iniA, Ps0_iniB, c_ps0ini_2);
                        }
                        TX = -Vxbgmtcl + 0.5 * ps_conv;
                        if Ps0_ini < TX {
                            Ps0_ini = TX;
                        }

                        // ---------------------------------------------------*
                        // * Assign initial guess.
                        // *-----------------
                        Ps0LD = Ps0_ini;
                        // ---------------------------------------------------*
                        // * Calculation of Ps0LD. (beginning of Newton loop)
                        // * - Fs0 : Fs0 = 0 is the equation to be solved.
                        // * - dPs0 : correction value.
                        // *-----------------
                        exp_bVbs = exp(beta * -Vxbgmtcl);
                        T0 = here.nin / Nover_func;
                        cnst1over = T0 * T0;
                        cnst1over_dT = 2.0 * T0 * (Nin_dT / Nover_func);
                        cfs1 = cnst1over * exp_bVbs;
                        flg_conv = 0.0;
                        lp_s0 = 1.0;
                        while lp_s0 <= 2.0 * lp_s0_max + 1.0 {
                            Chi = beta * (Ps0LD + Vxbgmtcl);
                            if Chi < znbd5 {
                                // -------------------------------------------*
                                // * zone-D1/D2. (Ps0LD)
                                // *-----------------
                                fi = Chi * Chi * Chi * (cn_im53 + Chi * (cn_im54 + Chi * cn_im55));
                                fi_dChi = Chi
                                    * Chi
                                    * (3.0 * cn_im53 + Chi * (4.0 * cn_im54 + Chi * 5.0 * cn_im55));
                                fs01 = cfs1 * fi * fi;
                                fs01_dPs0 = cfs1 * beta * 2.0 * fi * fi_dChi;

                                fb = Chi
                                    * (cn_nc51
                                        + Chi
                                            * (cn_nc52
                                                + Chi
                                                    * (cn_nc53 + Chi * (cn_nc54 + Chi * cn_nc55))));
                                fb_dChi = cn_nc51
                                    + Chi
                                        * (2.0 * cn_nc52
                                            + Chi
                                                * (3.0 * cn_nc53
                                                    + Chi * (4.0 * cn_nc54 + Chi * 5.0 * cn_nc55)));
                                fs02 = sqrt(fb * fb + fs01 + small);
                                fs02_dPs0 = (beta * fb_dChi * 2.0 * fb + fs01_dPs0) / (fs02 + fs02);
                            } else {
                                // -------------------------------------------*
                                // * zone-D3. (Ps0LD)
                                // *-----------------
                                if Chi < large_arg {
                                    // avoid exp_Chi to become extremely large
                                    exp_Chi = exp(Chi);
                                    fs01 = cfs1 * (exp_Chi - 1.0e0);
                                    fs01_dPs0 = cfs1 * beta * (exp_Chi);
                                } else {
                                    exp_bPs0 = exp(beta * Ps0LD);
                                    fs01 = cnst1over * (exp_bPs0 - exp_bVbs);
                                    fs01_dPs0 = cnst1over * beta * exp_bPs0;
                                }
                                fs02 = sqrt(Chi - 1.0 + fs01);
                                fs02_dPs0 = (beta + fs01_dPs0) / fs02 * 0.5;
                            }
                            // end of if ( Chi  ... ) block
                            // -----------------------------------------------------------*
                            // * Fs0
                            // *-----------------
                            Fs0 = VgpLD - Ps0LD - fac1 * fs02;
                            Fs0_dPs0 = -1.0e0 - fac1 * fs02_dPs0;

                            if flg_conv == 1.0 {
                                break;
                            }

                            dPs0 = -Fs0 / Fs0_dPs0;

                            // -------------------------------------------*
                            // * Update Ps0LD .
                            // *-----------------
                            dPlim = 0.5 * dP_max * (1.0 + Fn_Max(1.0e0, fabs(Ps0LD)));
                            if fabs(dPs0) > dPlim {
                                dPs0 = dPlim * Fn_Sgn(dPs0);
                            }

                            Ps0LD = Ps0LD + dPs0;

                            TX = -Vxbgmtcl + ps_conv / 2.0;
                            if Ps0LD < TX {
                                Ps0LD = TX;
                            }
                            // -------------------------------------------*
                            // * Check convergence.
                            // *-----------------
                            if fabs(dPs0) <= ps_conv && fabs(Fs0) <= gs_conv {
                                flg_conv = 1.0;
                            }
                            lp_s0 += 1.0;
                        }
                        // end of Ps0LD Newton loop

                        // -------------------------------------------*
                        // * Procedure for diverged case.
                        // *-----------------
                        if flg_conv == 0.0 {
                            // C2RS printf: fprintf ( stderr , "*** warning(HiSIM): Went Over Iteration Maximum (Ps0LD)\n" )
                            // C2RS printf: fprintf ( stderr , " -Vxbgmtcl = %e   Vgbgmt = %e\n" , - Vxbgmtcl , Vgbgmt )
                        }

                        // ---------------------------------------------------*
                        // * Evaluate derivatives of Ps0LD.
                        // *-----------------
                        Chi_dT = beta_dT * (Ps0LD + Vxbgmtcl) + beta * Vxbgmtcl_dT;
                        exp_bVbs_dT = -(beta_dT * Vxbgmtcl + beta * Vxbgmtcl_dT) * exp_bVbs;
                        cfs1_dT = exp_bVbs * cnst1over_dT + exp_bVbs_dT * cnst1over;

                        if Chi < znbd5 {
                            fs01_dVbs = cfs1 * beta * fi * (-fi + 2.0 * fi_dChi);
                            // fs01_dVxbgmtcl
                            fs01_dT = cfs1 * 2.0 * fi * fi_dChi * Chi_dT + fi * fi * cfs1_dT;
                            T2 = 1.0e0 / (fs02 + fs02);
                            fs02_dVbs = (beta * fb_dChi * 2.0 * fb + fs01_dVbs) * T2;
                            // fs02_dVxbgmtcl
                            fs02_dT = (2.0 * fb * fb_dChi * Chi_dT + fs01_dT) * T2;
                        } else {
                            if Chi < large_arg {
                                fs01_dVbs = cfs1 * beta;
                                // fs01_dVxbgmtcl
                                exp_Chi_dT = exp_Chi * Chi_dT;
                                fs01_dT = (exp_Chi - 1.0e0) * cfs1_dT + cfs1 * exp_Chi_dT;
                            } else {
                                fs01_dVbs = cfs1 * beta;
                                exp_bPs0_dT = exp_bPs0 * Ps0LD * beta_dT;
                                fs01_dT = cnst1over_dT * (exp_bPs0 - exp_bVbs)
                                    + cnst1over * (exp_bPs0_dT - exp_bVbs_dT);
                            }
                            T2 = 0.5e0 / fs02;
                            fs02_dVbs = (beta + fs01_dVbs) * T2;
                            // fs02_dVxbgmtcl
                            fs02_dT = T2 * (Chi_dT + fs01_dT);
                        }

                        T1 = 1.0 / Fs0_dPs0;
                        Ps0LD_dVxb = -(-fac1 * fs02_dVbs) * T1;
                        Ps0LD_dVds = 0.0;
                        Ps0LD_dVgb = -(VgpLD_dVgb - fac1_dVgs * fs02) * T1;
                        Ps0LD_dT = -(-(fac1 * fs02_dT + fac1_dT * fs02)) * T1;

                        Chi_dT = beta_dT * (Ps0LD + Vxbgmtcl) + beta * (Ps0LD_dT + Vxbgmtcl_dT);

                        if Chi < znbd5 {
                            // -------------------------------------------*
                            // * zone-D1/D2. (Ps0LD)
                            // *-----------------
                            if Chi < znbd3 {
                                flg_ovzone = 1.0;
                            } else {
                                flg_ovzone = 2.0;
                            }

                            Xi0 = fb * fb + epsm10;
                            T1 = 2.0 * fb * fb_dChi * beta;
                            Xi0_dVbs = T1 * (Ps0LD_dVxb + 1.0);
                            // Xi0_dVxbgmtcl
                            Xi0_dVds = T1 * Ps0LD_dVds;
                            Xi0_dVgs = T1 * Ps0LD_dVgb;
                            Xi0_dT = 2.0 * fb * fb_dChi * Chi_dT;

                            Xi0p12 = fb + epsm10;
                            T1 = fb_dChi * beta;
                            Xi0p12_dVbs = T1 * (Ps0LD_dVxb + 1.0);
                            // Xi0p12_dVxbgmtcl
                            Xi0p12_dVds = T1 * Ps0LD_dVds;
                            Xi0p12_dVgs = T1 * Ps0LD_dVgb;
                            Xi0p12_dT = fb_dChi * Chi_dT;

                            Xi0p32 = fb * fb * fb + epsm10;
                            T1 = 3.0 * fb * fb * fb_dChi * beta;
                            Xi0p32_dVbs = T1 * (Ps0LD_dVxb + 1.0);
                            // Xi0p32_dVxbgmtcl
                            Xi0p32_dVds = T1 * Ps0LD_dVds;
                            Xi0p32_dVgs = T1 * Ps0LD_dVgb;
                            Xi0p32_dT = 3.0 * fb * fb * fb_dChi * Chi_dT;
                            fs01_dT = cfs1 * 2.0 * fi * fi_dChi * Chi_dT + fi * fi * cfs1_dT;
                            fs02_dT = (2.0 * fb * fb_dChi * Chi_dT + fs01_dT) * T2;
                        } else {
                            // -------------------------------------------*
                            // * zone-D3. (Ps0LD)
                            // *-----------------
                            flg_ovzone = 3.0;

                            Xi0 = Chi - 1.0e0;
                            Xi0_dVbs = beta * (Ps0LD_dVxb + 1.0e0);
                            // Xi0_dVxbgmtcl
                            Xi0_dVds = beta * Ps0LD_dVds;
                            Xi0_dVgs = beta * Ps0LD_dVgb;
                            Xi0_dT = Chi_dT;
                            Xi0p12 = sqrt(Xi0);
                            T1 = 0.5e0 / Xi0p12;
                            Xi0p12_dVbs = T1 * Xi0_dVbs;
                            Xi0p12_dVds = T1 * Xi0_dVds;
                            Xi0p12_dVgs = T1 * Xi0_dVgs;
                            Xi0p12_dT = T1 * Xi0_dT;
                            Xi0p32 = Xi0 * Xi0p12;
                            T1 = 1.5e0 * Xi0p12;
                            Xi0p32_dVbs = T1 * Xi0_dVbs;
                            Xi0p32_dVds = T1 * Xi0_dVds;
                            Xi0p32_dVgs = T1 * Xi0_dVgs;
                            Xi0p32_dT = T1 * Xi0_dT;

                            if Chi < large_arg {
                                exp_Chi_dT = exp_Chi * Chi_dT;
                                fs01_dT = (exp_Chi - 1.0e0) * cfs1_dT + cfs1 * exp_Chi_dT;
                            } else {
                                exp_bPs0_dT = exp_bPs0 * (beta_dT * Ps0LD + beta * Ps0LD_dT);
                                fs01_dT = cnst1over_dT * (exp_bPs0 - exp_bVbs)
                                    + cnst1over * (exp_bPs0_dT - exp_bVbs_dT);
                            }
                            fs02_dT = T2 * (Chi_dT + fs01_dT);
                        }
                        // end of if ( Chi  ... ) block
                        // -----------------------------------------------------------*
                        // * - Recalculate the derivatives of fs01 and fs02.
                        // *-----------------
                        fs01_dVbs = Ps0LD_dVxb * fs01_dPs0 + fs01_dVbs;
                        fs01_dVds = Ps0LD_dVds * fs01_dPs0;
                        fs01_dVgs = Ps0LD_dVgb * fs01_dPs0;
                        fs02_dVbs = Ps0LD_dVxb * fs02_dPs0 + fs02_dVbs;
                        fs02_dVxb = Ps0LD_dVds * fs02_dPs0;
                        fs02_dVgb = Ps0LD_dVgb * fs02_dPs0;

                        // -----------------------------------------------------------*
                        // * QbuLD and QiuLD
                        // *-----------------
                        QbuLD = cnst0over_func * Xi0p12;
                        QbuLD_dVxb = cnst0over_func * Xi0p12_dVbs;
                        QbuLD_dVgb = cnst0over_func * Xi0p12_dVgs;
                        QbuLD_dT = cnst0over_func * Xi0p12_dT + cnst0over_func_dT * Xi0p12;

                        T1 = 1.0 / (fs02 + Xi0p12);
                        QiuLD = cnst0over_func * fs01 * T1;
                        T2 = 1.0 / (fs01 + epsm10);
                        QiuLD_dVbs = QiuLD * (fs01_dVbs * T2 - (fs02_dVbs + Xi0p12_dVbs) * T1);
                        QiuLD_dVgs = QiuLD * (fs01_dVgs * T2 - (fs02_dVgb + Xi0p12_dVgs) * T1);
                        T1_dT = -T1 * T1 * (fs02_dT + Xi0p12_dT);
                        QiuLD_dT = cnst0over_func * (fs01 * T1_dT + T1 * fs01_dT)
                            + fs01 * T1 * cnst0over_func_dT;

                        // -----------------------------------------------------------*
                        // * make QiuLD=0 if VgVt <= VgVt_small
                        // *-----------------
                        if QiuLD * Cox_inv <= VgVt_small {
                            flg_ovzone = 4.0;
                            QiuLD = 0.0;
                            QiuLD_dVbs = 0.0;
                            QiuLD_dVgs = 0.0;
                            QiuLD_dT = 0.0;
                        }

                        // -----------------------------------------------------------*
                        // * Extrapolation: X_dVxbgmt = X_dVxbgmtcl * Vxbgmtcl_dVxbgmt
                        // *-----------------
                        QbuLD_dVxb *= Vxbgmtcl_dVxbgmt;
                        QiuLD_dVbs *= Vxbgmtcl_dVxbgmt;

                        // -----------------------------------------------------------*
                        // * Total overlap charge
                        // *-----------------
                        QsuLD = QbuLD + QiuLD;
                        QsuLD_dVxb = QbuLD_dVxb + QiuLD_dVbs;
                        QsuLD_dVgb = QbuLD_dVgb + QiuLD_dVgs;
                        QsuLD_dT = QbuLD_dT + QiuLD_dT;
                    }
                    // end of COQOVSM branches
                }
                // end of Vgbgmt region blocks
                // convert to source ref.
                QsuLD_dVbs = QsuLD_dVxb * Vxbgmt_dVbs + QsuLD_dVgb * Vgbgmt_dVbs;
                QsuLD_dVds = QsuLD_dVxb * Vxbgmt_dVds + QsuLD_dVgb * Vgbgmt_dVds;
                QsuLD_dVgs = QsuLD_dVxb * Vxbgmt_dVgs + QsuLD_dVgb * Vgbgmt_dVgs;

                QbuLD_dVbs = QbuLD_dVxb * Vxbgmt_dVbs + QbuLD_dVgb * Vgbgmt_dVbs;
                QbuLD_dVds = QbuLD_dVxb * Vxbgmt_dVds + QbuLD_dVgb * Vgbgmt_dVds;
                QbuLD_dVgs = QbuLD_dVxb * Vxbgmt_dVgs + QbuLD_dVgb * Vgbgmt_dVgs;
                // additional Vds dependency
                // QsuLD += model->HSMHV_cvdsover * Cox0 * Vdsgmt ;
                // QsuLD_dVds += model->HSMHV_cvdsover * Cox0 ;
                // inversion charge = total - depletion
                QiuLD = QsuLD - QbuLD;
                QiuLD_dVbs = QsuLD_dVbs - QbuLD_dVbs;
                QiuLD_dVds = QsuLD_dVds - QbuLD_dVds;
                QiuLD_dVgs = QsuLD_dVgs - QbuLD_dVgs;
                QiuLD_dT = QsuLD_dT - QbuLD_dT;

                // End HSMHVevalQover

                T4 = here.weffcv_nf * Lovers * CVDSOVER;
                Qovsext = T4 * QsuLD;
                Qovsext_dVdse = T4 * QsuLD_dVds;
                Qovsext_dVgse = T4 * QsuLD_dVgs;
                Qovsext_dVbse = T4 * QsuLD_dVbs;
                Qovsext_dT = T4 * QsuLD_dT;
            }
            // Qovsext end
        }

        // -----------------------------------*
        // * Additional constant capacitance model
        // *-----------------
        flg_overgiven = (ModeNML * (model.cgso_Given as i32 as f64)
            + ModeRVS * (model.cgdo_Given as i32 as f64));
        if truth(flg_overgiven) {
            Cgso = ModeNML * pParam.cgso + ModeRVS * pParam.cgdo;
            Cgso *= -here.weffcv_nf;
        }
        Qgso = -Cgso * Vgse;
        Qgso_dVbse = 0.0;
        Qgso_dVdse = 0.0;
        Qgso_dVgse = -Cgso;
    }
    // Coovlps != 0 end

    // ---------------------------------------------------*
    // * Drain side (mode-dependent)
    // *-----------------
    // -----------------------------------*
    // * Constant capacitance model
    // *-----------------
    if Coovlpd == 0.0 {
        flg_overgiven = (ModeRVS * (model.cgso_Given as i32 as f64)
            + ModeNML * (model.cgdo_Given as i32 as f64));
        if truth(flg_overgiven) {
            Cgdo = ModeRVS * pParam.cgso + ModeNML * pParam.cgdo;
            Cgdo *= -here.weffcv_nf;
        } else {
            Cgdo = -Cox0 * Loverd * here.weffcv_nf;
        }

        Qgdo = -Cgdo * (Vgse - Vdse);
        Qgdo_dVbse = 0.0;
        Qgdo_dVdse = Cgdo;
        Qgdo_dVgse = -Cgdo;

        // -----------------------------------*
        // * Simplified model
        // *-----------------
    } else {
        // Coovlpd != 0 begin
        if Loverd > 0.0 && Noverd == 0.0 {
            cov_slp = modelMKS.ovslp;
            cov_mag = model.ovmag;
            T1 = Cox0 * here.weffcv_nf;
            T4 = cov_slp * T1 * (cov_mag + Vgs - Vds);
            T4_dVg = cov_slp * T1;
            T4_dVd = -cov_slp * T1;
            T5 = Loverd * T1;
            T9 = 1.2e0 + Vds - Psl;
            Qgod = (Vgs - Vds) * T5 - T4 * T9;
            Qgod_dVbs = T4 * Psl_dVbs;
            Qgod_dVds = -T5 + T4 * (-1.0 + Psl_dVds) - T9 * T4_dVd;
            Qgod_dVgs = T5 + T4 * Psl_dVgs - T9 * T4_dVg;
            Qgod_dT = T4 * Psl_dT;

            // -----------------------------------*
            // * Surface potential model
            // *------------------------
        } else if Loverd > 0.0 && Noverd >= 0.0 {
            Vgbgmt = Vgs - Vbs;
            Vgbgmt_dVbs = -1.0;
            Vgbgmt_dVds = 0.0;
            Vgbgmt_dVgs = 1.0;
            Vxbgmt = Vds - Vbs;
            Vxbgmt_dVbs = -1.0;
            Vxbgmt_dVds = 1.0;
            Vxbgmt_dVgs = 0.0;

            Nover_func = Noverd;
            cnst0over_func = ModeNML * here.cnst0over + ModeRVS * here.cnst0overs;
            cnst0over_func_dT = ModeNML * cnst0over_dT + ModeRVS * cnst0overs_dT;
            ps0ldinib_func = ModeNML * here.ps0ldinib + ModeRVS * here.ps0ldinibs;
            ps0ldinib_func_dT = ModeNML * ps0ldinib_dT + ModeRVS * ps0ldinibs_dT;

            // **********************************************************************
            //
            // HiSIM (Hiroshima University STARC IGFET Model)
            // Copyright (C) 2010 Hiroshima University & STARC
            //
            // MODEL NAME : HiSIM_HV
            // ( VERSION : 1  SUBVERSION : 2  REVISION : 1 )
            // Model Parameter VERSION : 1.21
            // FILE : hsmhveval_qover.h
            //
            // DATE : 2010.11.02
            //
            // released by
            // Hiroshima University &
            // Semiconductor Technology Academic Research Center (STARC)
            // **********************************************************************

            // Begin HSMHVevalQover

            // ---------------------------------------------------*
            // * Clamp -Vxbgmt.
            // *-----------------
            T0 = -Vxbgmt;
            if T0 > Vbs_bnd {
                T1 = T0 - Vbs_bnd;
                T1_dT = -Vbs_bnd_dT;
                T2 = Vbs_max - Vbs_bnd;
                T2_dT = Vbs_max_dT - Vbs_bnd_dT;

                (TY, T11, T0) = Fn_SUPoly4m(T1, T2);
                TY_dT = T1_dT * T11 + T2_dT * T0;

                T10 = Vbs_bnd + TY;
                T10_dT = Vbs_bnd_dT + TY_dT;
            } else {
                T10 = T0;
                T11 = 1.0;
                T10_dT = 0.0;
            }
            Vxbgmtcl = -T10;
            Vxbgmtcl_dVxbgmt = T11;
            Vxbgmtcl_dT = -T10_dT;

            fac1 = cnst0over_func * Cox0_inv;
            fac1_dVbs = 0.0;
            fac1_dVds = 0.0;
            fac1_dVgs = 0.0;
            fac1_dT = cnst0over_func_dT * Cox0_inv;

            fac1p2 = fac1 * fac1;
            fac1p2_dT = 2.0 * fac1 * fac1_dT;
            VgpLD = -Vgbgmt + pParam.vfbover;
            VgpLD_dVgb = -1.0e0;

            T0 = Nover_func / here.nin;
            Pb2over = 2.0 / beta * log(T0);
            T0_dT = -T0 / here.nin * Nin_dT;
            Pb2over_dT = -Pb2over / beta * beta_dT + 2.0 / beta / T0 * T0_dT;

            Vgb_fb_LD = -Vxbgmtcl;

            // -----------------------------------*
            // * QsuLD: total charge = Accumulation | Depletion+inversion
            // *-----------------
            if VgpLD < Vgb_fb_LD {
                // ---------------------------*
                // * Accumulation
                // *-----------------
                flg_ovzone = -1.0;
                T1 = 1.0 / (beta * cnst0over_func);
                T1_dT = -T1 * T1 * (beta_dT * cnst0over_func + beta * cnst0over_func_dT);
                TY = T1 * Cox0;
                Ac41 = 2.0 + 3.0 * C_SQRT_2 * TY;
                Ac4 = 8.0 * Ac41 * Ac41 * Ac41;
                TY_dT = T1_dT * Cox0;
                Ac41_dT = 3.0 * C_SQRT_2 * TY_dT;
                Ac4_dT = 8.0 * 3.0 * Ac41 * Ac41 * Ac41_dT;
                Ps0_min = here.eg - Pb2over;
                Ps0_min_dT = Eg_dT - Pb2over_dT;
                TX = beta * (VgpLD + Vxbgmtcl);
                TX_dVxb = beta * Vxbgmtcl_dVxbgmt;
                TX_dVgb = beta * VgpLD_dVgb;
                TX_dT = beta_dT * (VgpLD + Vxbgmtcl) + beta * Vxbgmtcl_dT;
                Ac31 = 7.0 * C_SQRT_2 - 9.0 * TY * (TX - 2.0);
                Ac31_dVxb = -9.0 * TY * TX_dVxb;
                Ac31_dVgb = -9.0 * TY * TX_dVgb;
                Ac31_dT = -9.0 * (TY_dT * (TX - 2.0) + TY * TX_dT);
                Ac3 = Ac31 * Ac31;
                T1 = 2.0 * Ac31;
                Ac3_dVxb = T1 * Ac31_dVxb;
                Ac3_dVgb = T1 * Ac31_dVgb;
                Ac3_dT = T1 * Ac31_dT;
                Ac2 = sqrt(Ac4 + Ac3);
                T1 = 0.5 / Ac2;
                Ac2_dVxb = T1 * Ac3_dVxb;
                Ac2_dVgb = T1 * Ac3_dVgb;
                Ac2_dT = T1 * (Ac4_dT + Ac3_dT);
                Ac1 = -7.0 * C_SQRT_2 + Ac2 + 9.0 * TY * (TX - 2.0);
                Ac1_dVxb = Ac2_dVxb + 9.0 * TY * TX_dVxb;
                Ac1_dVgb = Ac2_dVgb + 9.0 * TY * TX_dVgb;
                Ac1_dT = Ac2_dT + 9.0 * (TY_dT * (TX - 2.0) + TY * TX_dT);
                Acd = pow(Ac1, C_1o3);
                T1 = C_1o3 / (Acd * Acd);
                Acd_dVxb = Ac1_dVxb * T1;
                Acd_dVgb = Ac1_dVgb * T1;
                Acd_dT = Ac1_dT * T1;
                Acn = -4.0 * C_SQRT_2 - 12.0 * TY + 2.0 * Acd + C_SQRT_2 * Acd * Acd;
                T1 = 2.0 + 2.0 * C_SQRT_2 * Acd;
                Acn_dVxb = T1 * Acd_dVxb;
                Acn_dVgb = T1 * Acd_dVgb;
                Acn_dT = -12.0 * TY_dT + T1 * Acd_dT;
                Chi = Acn / Acd;
                T1 = 1.0 / (Acd * Acd);
                Chi_dVxb = (Acn_dVxb * Acd - Acn * Acd_dVxb) * T1;
                Chi_dVgb = (Acn_dVgb * Acd - Acn * Acd_dVgb) * T1;
                Chi_dT = (Acn_dT * Acd - Acn * Acd_dT) * T1;
                Psa = Chi * beta_inv - Vxbgmtcl;
                Psa_dVxb = Chi_dVxb * beta_inv - Vxbgmtcl_dVxbgmt;
                Psa_dVgb = Chi_dVgb * beta_inv;
                Psa_dT = Chi_dT * beta_inv + Chi * beta_inv_dT - Vxbgmtcl_dT;
                T1 = Psa + Vxbgmtcl;
                T1_dT = Psa_dT + Vxbgmtcl_dT;
                T2 = T1 / Ps0_min;
                T2_dT = (T1_dT * Ps0_min - T1 * Ps0_min_dT) / (Ps0_min * Ps0_min);
                T3 = sqrt(1.0 + (T2 * T2));
                T9 = T2 / T3 / Ps0_min;
                T3_dVd = T9 * (Psa_dVxb + Vxbgmtcl_dVxbgmt);
                T3_dVg = T9 * Psa_dVgb;
                T3_dT = T2_dT * T2 / T3;

                Ps0LD = T1 / T3 - Vxbgmtcl;
                T9 = 1.0 / (T3 * T3);
                Ps0LD_dVxb =
                    T9 * ((Psa_dVxb + Vxbgmtcl_dVxbgmt) * T3 - T1 * T3_dVd) - Vxbgmtcl_dVxbgmt;
                Ps0LD_dVgb = T9 * (Psa_dVgb * T3 - T1 * T3_dVg);
                Ps0LD_dT = T9 * (T1_dT * T3 - T1 * T3_dT) - Vxbgmtcl_dT;
                T2 = (VgpLD - Ps0LD);
                QsuLD = Cox0 * T2;
                QsuLD_dVxb = -Cox0 * Ps0LD_dVxb;
                QsuLD_dVgb = Cox0 * (VgpLD_dVgb - Ps0LD_dVgb);
                QsuLD_dT = Cox0 * (-Ps0LD_dT);
                QbuLD = QsuLD;
                QbuLD_dVxb = QsuLD_dVxb;
                QbuLD_dVgb = QsuLD_dVgb;
                QbuLD_dT = QsuLD_dT;
            } else {
                if model.coqovsm != 1.0 {
                    // -- COQOVSM != 1: Analytical solution --(Original)--

                    // ---------------------------*
                    // * Depletion and inversion
                    // *-----------------

                    // initial value for a few fixpoint iterations
                    // to get Ps0_iniA from simplified Poisson equation:
                    flg_ovzone = 2.0;
                    Chi = znbd3;
                    Chi_dVxb = beta * Vxbgmtcl_dVxbgmt;
                    Chi_dT = 0.0;
                    Chi_dVgb = Chi_dT;
                    Ps0_iniA = Chi / beta - Vxbgmtcl;
                    Ps0_iniA_dVxb = Chi_dVxb / beta - Vxbgmtcl_dVxbgmt;
                    Ps0_iniA_dVgb = Chi_dVgb / beta;
                    Ps0_iniA_dT = Chi_dT / beta - Chi * beta_dT / (beta * beta) - Vxbgmtcl_dT;
                    // 3 .. 5 iterations should be sufficient
                    lp_ld = 1.0;
                    while lp_ld <= 3.0 {
                        TY = exp(-Chi);
                        TY_dVxb = -Chi_dVxb * TY;
                        TY_dVgb = -Chi_dVgb * TY;
                        TY_dT = -Chi_dT * TY;
                        TX = 1.0e0
                            + 4.0e0 * (beta * (VgpLD + Vxbgmtcl) - 1.0e0 + TY) / (fac1p2 * beta2);
                        TX_dVxb = 4.0e0 * (beta * (Vxbgmtcl_dVxbgmt) + TY_dVxb) / (fac1p2 * beta2);
                        TX_dVgb = 4.0e0 * (beta * (VgpLD_dVgb) + TY_dVgb) / (fac1p2 * beta2);
                        T1 = (beta * (VgpLD + Vxbgmtcl) - 1.0e0 + TY);
                        T1_dT = beta_dT * (VgpLD + Vxbgmtcl) + beta * Vxbgmtcl_dT + TY_dT;
                        T3 = fac1p2 * beta2;
                        T3_dT = fac1p2_dT * beta2 + fac1p2 * (2.0 * beta * beta_dT);
                        TX_dT = 4.0 * (T1_dT * T3 - T1 * T3_dT) / (T3 * T3);
                        if TX < epsm10 {
                            TX = epsm10;
                            TX_dT = 0.0;
                            TX_dVgb = TX_dT;
                            TX_dVxb = TX_dVgb;
                        }

                        Ps0_iniA = VgpLD + fac1p2 * beta / 2.0e0 * (1.0e0 - sqrt(TX));
                        Ps0_iniA_dVxb = -fac1p2 * beta / 2.0e0 * TX_dVxb * 0.5 / sqrt(TX);
                        Ps0_iniA_dVgb =
                            VgpLD_dVgb - fac1p2 * beta / 2.0e0 * TX_dVgb * 0.5 / sqrt(TX);
                        T1 = fac1p2 * beta;
                        T1_dT = fac1p2_dT * beta + fac1p2 * beta_dT;
                        T2 = 1.0 - sqrt(TX);
                        T2_dT = -1.0e0 / (2.0e0 * sqrt(TX)) * TX_dT;
                        Ps0_iniA_dT = (T1_dT * T2 + T1 * T2_dT) / 2.0e0;
                        Chi = beta * (Ps0_iniA + Vxbgmtcl);
                        Chi_dVxb = beta * (Ps0_iniA_dVxb + Vxbgmtcl_dVxbgmt);
                        Chi_dVgb = beta * (Ps0_iniA_dVgb);
                        Chi_dT =
                            beta_dT * (Ps0_iniA + Vxbgmtcl) + beta * (Ps0_iniA_dT + Vxbgmtcl_dT);
                        lp_ld += 1.0;
                    }

                    if Chi < znbd3 {
                        flg_ovzone = 1.0;

                        // -----------------------------------*
                        // * zone-D1
                        // * - Ps0_iniA is the analytical solution of QovLD=Qb0 with
                        // *   Qb0 being approximated by 3-degree polynomial.
                        // *
                        // *   new: Inclusion of exp(-Chi) term at right border
                        // *-----------------
                        Tc = 0.7071067 + 1.0 / (beta * fac1);
                        Tc_dT = -(beta_dT * fac1 + beta * fac1_dT) / (beta2 * fac1p2);
                        Td = -(VgpLD + Vxbgmtcl) / fac1;
                        Td_dVxb = -Vxbgmtcl_dVxbgmt / fac1;
                        Td_dVgb = -VgpLD_dVgb / fac1;
                        Td_dT = -(Vxbgmtcl_dT * fac1 - (VgpLD + Vxbgmtcl) * fac1_dT) / fac1p2;
                        Tq = Tb * Tb * Tb / (27.0 * Ta * Ta * Ta) - Tb * Tc / (6.0 * Ta * Ta)
                            + Td / (2.0 * Ta);
                        Tq_dVxb = Td_dVxb / (2.0 * Ta);
                        Tq_dVgb = Td_dVgb / (2.0 * Ta);
                        Tq_dT = -Tb / (6.0 * Ta * Ta) * Tc_dT + Td_dT / (2.0 * Ta);
                        Tp = (3.0 * Ta * Tc - Tb * Tb) / (9.0 * Ta * Ta);
                        Tp_dT = Tc_dT / (3.0 * Ta);
                        T5 = sqrt(Tq * Tq + Tp * Tp * Tp);
                        T5_dVxb = 2.0 * Tq * Tq_dVxb / (2.0 * T5);
                        T5_dVgb = 2.0 * Tq * Tq_dVgb / (2.0 * T5);
                        T5_dT = (2.0 * Tq * Tq_dT + 3.0 * Tp * Tp * Tp_dT) / (2.0 * T5);
                        Tu = pow(-Tq + T5, C_1o3);
                        Tu_dVxb = Tu / (3.0 * (-Tq + T5)) * (-Tq_dVxb + T5_dVxb);
                        Tu_dVgb = Tu / (3.0 * (-Tq + T5)) * (-Tq_dVgb + T5_dVgb);
                        Tu_dT = Tu / (3.0 * (-Tq + T5)) * (-Tq_dT + T5_dT);
                        Tv = -pow(Tq + T5, C_1o3);
                        Tv_dVxb = Tv / (3.0 * (-Tq - T5)) * (-Tq_dVxb - T5_dVxb);
                        Tv_dVgb = Tv / (3.0 * (-Tq - T5)) * (-Tq_dVgb - T5_dVgb);
                        Tv_dT = Tv / (3.0 * (-Tq - T5)) * (-Tq_dT - T5_dT);
                        TX = Tu + Tv - Tb / (3.0 * Ta);
                        TX_dVxb = Tu_dVxb + Tv_dVxb;
                        TX_dVgb = Tu_dVgb + Tv_dVgb;
                        TX_dT = Tu_dT + Tv_dT;
                        Ps0_iniA = TX * beta_inv - Vxbgmtcl;
                        Ps0_iniA_dVxb = TX_dVxb * beta_inv - Vxbgmtcl_dVxbgmt;
                        Ps0_iniA_dVgb = TX_dVgb * beta_inv;
                        Ps0_iniA_dT = TX_dT * beta_inv + TX * beta_inv_dT - Vxbgmtcl_dT;

                        Chi = beta * (Ps0_iniA + Vxbgmtcl);
                        Chi_dVxb = beta * (Ps0_iniA_dVxb + Vxbgmtcl_dVxbgmt);
                        Chi_dVgb = beta * (Ps0_iniA_dVgb);
                        Chi_dT =
                            beta_dT * (Ps0_iniA + Vxbgmtcl) + beta * (Ps0_iniA_dT + Vxbgmtcl_dT);
                    }

                    if model.coqovsm > 0.0 {
                        // -----------------------------------*
                        // * - Ps0_iniB : upper bound.
                        // *-----------------
                        flg_ovzone += 2.0;

                        VgpLD_shift = VgpLD + Vxbgmtcl + 0.5;
                        VgpLD_shift_dVgb = VgpLD_dVgb;
                        VgpLD_shift_dVxb = Vxbgmtcl_dVxbgmt;
                        VgpLD_shift_dT = Vxbgmtcl_dT;
                        exp_bVbs = exp(beta * -Vxbgmtcl);
                        exp_bVbs_dVxb = -exp_bVbs * beta * Vxbgmtcl_dVxbgmt;
                        exp_bVbs_dT = -exp_bVbs * (beta_dT * Vxbgmtcl + beta * Vxbgmtcl_dT);
                        T0 = here.nin / Nover_func;
                        T0_dT = Nin_dT / Nover_func;
                        cnst1over = T0 * T0;
                        cnst1over_dT = 2.0 * T0 * T0_dT;
                        gamma = cnst1over * exp_bVbs;
                        gamma_dVxb = cnst1over * exp_bVbs_dVxb;
                        gamma_dT = cnst1over_dT * exp_bVbs + cnst1over * exp_bVbs_dT;
                        psi = beta * VgpLD_shift;
                        psi_dVgb = beta * VgpLD_shift_dVgb;
                        psi_dVxb = beta * VgpLD_shift_dVxb;
                        psi_dT = beta_dT * VgpLD_shift + beta * VgpLD_shift_dT;
                        T0 = beta2 * fac1p2;
                        T0_dT = 2.0 * beta * fac1 * (beta_dT * fac1 + beta * fac1_dT);

                        Chi_B = log(1.0 + psi * psi / (gamma * T0));
                        Chi_B_dpsi = 2.0 * psi / (gamma * T0) / (1.0 + psi * psi / (gamma * T0));
                        Chi_B_dgamma =
                            -psi * psi / (gamma * gamma * T0) / (1.0 + psi * psi / (gamma * T0));
                        Chi_B_dT =
                            -psi * psi / (gamma * T0 * T0) / (1.0 + psi * psi / (gamma * T0));
                        Chi_B_dVgb = Chi_B_dpsi * psi_dVgb;
                        Chi_B_dVxb = Chi_B_dpsi * psi_dVxb + Chi_B_dgamma * gamma_dVxb;
                        Chi_B_dT = Chi_B_dpsi * psi_dT + Chi_B_dgamma * gamma_dT + Chi_B_dT * T0_dT;
                        Ps0_iniB = Chi_B / beta - Vxbgmtcl;
                        Ps0_iniB_dVgb = Chi_B_dVgb / beta;
                        Ps0_iniB_dVxb = Chi_B_dVxb / beta - Vxbgmtcl_dVxbgmt;
                        Ps0_iniB_dT =
                            Chi_B_dT / beta - Chi_B / (beta * beta) * beta_dT - Vxbgmtcl_dT;

                        // construction of Ps0LD by taking Ps0_iniB as an upper limit of Ps0_iniA
                        // *
                        // * Limiting is done for Chi rather than for Ps0LD, to avoid shifting
                        // * for Fn_SU2

                        Chi_A = Chi;
                        Chi_A_dVxb = Chi_dVxb;
                        Chi_A_dVgb = Chi_dVgb;
                        Chi_A_dT = Chi_dT;

                        (Chi, T1, T2) = Fn_SU2(Chi_A, Chi_B, c_ps0ini_2 * 100.00);
                        Chi_dVgb = Chi_A_dVgb * T1 + Chi_B_dVgb * T2;
                        Chi_dVxb = Chi_A_dVxb * T1 + Chi_B_dVxb * T2;
                        Chi_dT = Chi_A_dT * T1 + Chi_B_dT * T2;

                        // updating Ps0LD
                        Ps0LD = Chi / beta - Vxbgmtcl;
                        Ps0LD_dVgb = Chi_dVgb / beta;
                        Ps0LD_dVxb = Chi_dVxb / beta - Vxbgmtcl_dVxbgmt;
                        Ps0LD_dT = Chi_dT / beta - Chi / (beta * beta) * beta_dT - Vxbgmtcl_dT;
                    }
                    T1 = Chi - 1.0 + exp(-Chi);
                    T1_dVxb = (1.0 - exp(-Chi)) * Chi_dVxb;
                    T1_dVgb = (1.0 - exp(-Chi)) * Chi_dVgb;
                    T1_dT = (1.0 - exp(-Chi)) * Chi_dT;
                    if T1 < epsm10 {
                        T1 = epsm10;
                        T1_dVxb = 0.0;
                        T1_dVgb = 0.0;
                        T1_dT = 0.0;
                    }
                    T2 = sqrt(T1);
                    QbuLD = cnst0over_func * T2;
                    T3 = cnst0over_func * 0.5 / T2;
                    QbuLD_dVxb = T3 * T1_dVxb;
                    QbuLD_dVgb = T3 * T1_dVgb;
                    QbuLD_dT = T3 * T1_dT + cnst0over_func_dT * T2;
                    // -----------------------------------------------------------*
                    // * QsuLD : Qovs or Qovd in unit area.
                    // * note: QsuLD = Qdep+Qinv.
                    // *-----------------
                    QsuLD = Cox0 * (VgpLD - Ps0LD);
                    QsuLD_dVxb = Cox0 * (-Ps0LD_dVxb);
                    QsuLD_dVgb = Cox0 * (VgpLD_dVgb - Ps0LD_dVgb);
                    QsuLD_dT = Cox0 * (-Ps0LD_dT);
                } else {
                    // -- COQOVSM == 1: Iterative solution ---------------

                    (T1, T0) = Fn_SZ(Pb2over + Vxbgmtcl, 1e-3);

                    VthLD = Pb2over
                        + 2.0 * pParam.vfbover
                        + sqrt(2.0 * C_QE * Nover_func * C_ESI * (T1)) * Cox0_inv;
                    // -----------------------------------*
                    // * Depletion
                    // *-----------------
                    TX = 1.0e0 + 4.0e0 * (beta * (VgpLD + Vxbgmtcl) - 1.0e0) / (fac1p2 * beta2);
                    TX = Fn_Max(TX, epsm10);
                    Ps0_iniA = VgpLD + fac1p2 * beta / 2.0e0 * (1.0e0 - sqrt(TX));
                    Chi = beta * (Ps0_iniA + Vxbgmtcl);
                    if Chi < znbd3 {
                        // -----------------------------------*
                        // * zone-D1/D2
                        // * - Ps0LD is the analytical solution of Qs=Qb0 with
                        // *   Qb0 being approximated to 3-degree polynomial.
                        // *-----------------
                        TY = beta * (VgpLD + Vxbgmtcl);
                        T1 = 1.0e0 / (cn_nc3 * beta * fac1);
                        T2 = 81.0 + 3.0 * T1;
                        T3 = -2916.0 - 81.0 * T1 + 27.0 * T1 * TY;
                        T4 = 1458.0 - 81.0 * (54.0 + T1) + 27.0 * T1 * TY;
                        T4 = T4 * T4;
                        T5 = pow(T3 + sqrt(4.0 * T2 * T2 * T2 + T4), C_1o3);
                        TX = 3.0 - (C_2p_1o3 * T2) / (3.0 * T5) + 1.0 / (3.0 * C_2p_1o3) * T5;
                        Ps0_iniA = TX * beta_inv - Vxbgmtcl;
                        Ps0_ini = Ps0_iniA;
                    } else if -Vgbgmt <= VthLD {
                        Ps0_ini = Ps0_iniA;
                    } else {
                        // -----------------------------------*
                        // * Strong inversion zone.
                        // * - Ps0_iniB : upper bound.
                        // *-----------------
                        T1 = ps0ldinib_func;
                        // (1 / cnst1 / cnstCoxi)
                        T2 = T1 * VgpLD * VgpLD;
                        T3 = beta + 2.0 / VgpLD;

                        Ps0_iniB = log(T2 + small) / T3;

                        (Ps0_ini, T1) = Fn_SU(Ps0_iniA, Ps0_iniB, c_ps0ini_2);
                    }
                    TX = -Vxbgmtcl + 0.5 * ps_conv;
                    if Ps0_ini < TX {
                        Ps0_ini = TX;
                    }

                    // ---------------------------------------------------*
                    // * Assign initial guess.
                    // *-----------------
                    Ps0LD = Ps0_ini;
                    // ---------------------------------------------------*
                    // * Calculation of Ps0LD. (beginning of Newton loop)
                    // * - Fs0 : Fs0 = 0 is the equation to be solved.
                    // * - dPs0 : correction value.
                    // *-----------------
                    exp_bVbs = exp(beta * -Vxbgmtcl);
                    T0 = here.nin / Nover_func;
                    cnst1over = T0 * T0;
                    cnst1over_dT = 2.0 * T0 * (Nin_dT / Nover_func);
                    cfs1 = cnst1over * exp_bVbs;
                    flg_conv = 0.0;
                    lp_s0 = 1.0;
                    while lp_s0 <= 2.0 * lp_s0_max + 1.0 {
                        Chi = beta * (Ps0LD + Vxbgmtcl);
                        if Chi < znbd5 {
                            // -------------------------------------------*
                            // * zone-D1/D2. (Ps0LD)
                            // *-----------------
                            fi = Chi * Chi * Chi * (cn_im53 + Chi * (cn_im54 + Chi * cn_im55));
                            fi_dChi = Chi
                                * Chi
                                * (3.0 * cn_im53 + Chi * (4.0 * cn_im54 + Chi * 5.0 * cn_im55));
                            fs01 = cfs1 * fi * fi;
                            fs01_dPs0 = cfs1 * beta * 2.0 * fi * fi_dChi;

                            fb = Chi
                                * (cn_nc51
                                    + Chi
                                        * (cn_nc52
                                            + Chi * (cn_nc53 + Chi * (cn_nc54 + Chi * cn_nc55))));
                            fb_dChi = cn_nc51
                                + Chi
                                    * (2.0 * cn_nc52
                                        + Chi
                                            * (3.0 * cn_nc53
                                                + Chi * (4.0 * cn_nc54 + Chi * 5.0 * cn_nc55)));
                            fs02 = sqrt(fb * fb + fs01 + small);
                            fs02_dPs0 = (beta * fb_dChi * 2.0 * fb + fs01_dPs0) / (fs02 + fs02);
                        } else {
                            // -------------------------------------------*
                            // * zone-D3. (Ps0LD)
                            // *-----------------
                            if Chi < large_arg {
                                // avoid exp_Chi to become extremely large
                                exp_Chi = exp(Chi);
                                fs01 = cfs1 * (exp_Chi - 1.0e0);
                                fs01_dPs0 = cfs1 * beta * (exp_Chi);
                            } else {
                                exp_bPs0 = exp(beta * Ps0LD);
                                fs01 = cnst1over * (exp_bPs0 - exp_bVbs);
                                fs01_dPs0 = cnst1over * beta * exp_bPs0;
                            }
                            fs02 = sqrt(Chi - 1.0 + fs01);
                            fs02_dPs0 = (beta + fs01_dPs0) / fs02 * 0.5;
                        }
                        // end of if ( Chi  ... ) block
                        // -----------------------------------------------------------*
                        // * Fs0
                        // *-----------------
                        Fs0 = VgpLD - Ps0LD - fac1 * fs02;
                        Fs0_dPs0 = -1.0e0 - fac1 * fs02_dPs0;

                        if flg_conv == 1.0 {
                            break;
                        }

                        dPs0 = -Fs0 / Fs0_dPs0;

                        // -------------------------------------------*
                        // * Update Ps0LD .
                        // *-----------------
                        dPlim = 0.5 * dP_max * (1.0 + Fn_Max(1.0e0, fabs(Ps0LD)));
                        if fabs(dPs0) > dPlim {
                            dPs0 = dPlim * Fn_Sgn(dPs0);
                        }

                        Ps0LD = Ps0LD + dPs0;

                        TX = -Vxbgmtcl + ps_conv / 2.0;
                        if Ps0LD < TX {
                            Ps0LD = TX;
                        }
                        // -------------------------------------------*
                        // * Check convergence.
                        // *-----------------
                        if fabs(dPs0) <= ps_conv && fabs(Fs0) <= gs_conv {
                            flg_conv = 1.0;
                        }
                        lp_s0 += 1.0;
                    }
                    // end of Ps0LD Newton loop

                    // -------------------------------------------*
                    // * Procedure for diverged case.
                    // *-----------------
                    if flg_conv == 0.0 {
                        // C2RS printf: fprintf ( stderr , "*** warning(HiSIM): Went Over Iteration Maximum (Ps0LD)\n" )
                        // C2RS printf: fprintf ( stderr , " -Vxbgmtcl = %e   Vgbgmt = %e\n" , - Vxbgmtcl , Vgbgmt )
                    }

                    // ---------------------------------------------------*
                    // * Evaluate derivatives of Ps0LD.
                    // *-----------------
                    Chi_dT = beta_dT * (Ps0LD + Vxbgmtcl) + beta * Vxbgmtcl_dT;
                    exp_bVbs_dT = -(beta_dT * Vxbgmtcl + beta * Vxbgmtcl_dT) * exp_bVbs;
                    cfs1_dT = exp_bVbs * cnst1over_dT + exp_bVbs_dT * cnst1over;

                    if Chi < znbd5 {
                        fs01_dVbs = cfs1 * beta * fi * (-fi + 2.0 * fi_dChi);
                        // fs01_dVxbgmtcl
                        fs01_dT = cfs1 * 2.0 * fi * fi_dChi * Chi_dT + fi * fi * cfs1_dT;
                        T2 = 1.0e0 / (fs02 + fs02);
                        fs02_dVbs = (beta * fb_dChi * 2.0 * fb + fs01_dVbs) * T2;
                        // fs02_dVxbgmtcl
                        fs02_dT = (2.0 * fb * fb_dChi * Chi_dT + fs01_dT) * T2;
                    } else {
                        if Chi < large_arg {
                            fs01_dVbs = cfs1 * beta;
                            // fs01_dVxbgmtcl
                            exp_Chi_dT = exp_Chi * Chi_dT;
                            fs01_dT = (exp_Chi - 1.0e0) * cfs1_dT + cfs1 * exp_Chi_dT;
                        } else {
                            fs01_dVbs = cfs1 * beta;
                            exp_bPs0_dT = exp_bPs0 * Ps0LD * beta_dT;
                            fs01_dT = cnst1over_dT * (exp_bPs0 - exp_bVbs)
                                + cnst1over * (exp_bPs0_dT - exp_bVbs_dT);
                        }
                        T2 = 0.5e0 / fs02;
                        fs02_dVbs = (beta + fs01_dVbs) * T2;
                        // fs02_dVxbgmtcl
                        fs02_dT = T2 * (Chi_dT + fs01_dT);
                    }

                    T1 = 1.0 / Fs0_dPs0;
                    Ps0LD_dVxb = -(-fac1 * fs02_dVbs) * T1;
                    Ps0LD_dVds = 0.0;
                    Ps0LD_dVgb = -(VgpLD_dVgb - fac1_dVgs * fs02) * T1;
                    Ps0LD_dT = -(-(fac1 * fs02_dT + fac1_dT * fs02)) * T1;

                    Chi_dT = beta_dT * (Ps0LD + Vxbgmtcl) + beta * (Ps0LD_dT + Vxbgmtcl_dT);

                    if Chi < znbd5 {
                        // -------------------------------------------*
                        // * zone-D1/D2. (Ps0LD)
                        // *-----------------
                        if Chi < znbd3 {
                            flg_ovzone = 1.0;
                        } else {
                            flg_ovzone = 2.0;
                        }

                        Xi0 = fb * fb + epsm10;
                        T1 = 2.0 * fb * fb_dChi * beta;
                        Xi0_dVbs = T1 * (Ps0LD_dVxb + 1.0);
                        // Xi0_dVxbgmtcl
                        Xi0_dVds = T1 * Ps0LD_dVds;
                        Xi0_dVgs = T1 * Ps0LD_dVgb;
                        Xi0_dT = 2.0 * fb * fb_dChi * Chi_dT;

                        Xi0p12 = fb + epsm10;
                        T1 = fb_dChi * beta;
                        Xi0p12_dVbs = T1 * (Ps0LD_dVxb + 1.0);
                        // Xi0p12_dVxbgmtcl
                        Xi0p12_dVds = T1 * Ps0LD_dVds;
                        Xi0p12_dVgs = T1 * Ps0LD_dVgb;
                        Xi0p12_dT = fb_dChi * Chi_dT;

                        Xi0p32 = fb * fb * fb + epsm10;
                        T1 = 3.0 * fb * fb * fb_dChi * beta;
                        Xi0p32_dVbs = T1 * (Ps0LD_dVxb + 1.0);
                        // Xi0p32_dVxbgmtcl
                        Xi0p32_dVds = T1 * Ps0LD_dVds;
                        Xi0p32_dVgs = T1 * Ps0LD_dVgb;
                        Xi0p32_dT = 3.0 * fb * fb * fb_dChi * Chi_dT;
                        fs01_dT = cfs1 * 2.0 * fi * fi_dChi * Chi_dT + fi * fi * cfs1_dT;
                        fs02_dT = (2.0 * fb * fb_dChi * Chi_dT + fs01_dT) * T2;
                    } else {
                        // -------------------------------------------*
                        // * zone-D3. (Ps0LD)
                        // *-----------------
                        flg_ovzone = 3.0;

                        Xi0 = Chi - 1.0e0;
                        Xi0_dVbs = beta * (Ps0LD_dVxb + 1.0e0);
                        // Xi0_dVxbgmtcl
                        Xi0_dVds = beta * Ps0LD_dVds;
                        Xi0_dVgs = beta * Ps0LD_dVgb;
                        Xi0_dT = Chi_dT;
                        Xi0p12 = sqrt(Xi0);
                        T1 = 0.5e0 / Xi0p12;
                        Xi0p12_dVbs = T1 * Xi0_dVbs;
                        Xi0p12_dVds = T1 * Xi0_dVds;
                        Xi0p12_dVgs = T1 * Xi0_dVgs;
                        Xi0p12_dT = T1 * Xi0_dT;
                        Xi0p32 = Xi0 * Xi0p12;
                        T1 = 1.5e0 * Xi0p12;
                        Xi0p32_dVbs = T1 * Xi0_dVbs;
                        Xi0p32_dVds = T1 * Xi0_dVds;
                        Xi0p32_dVgs = T1 * Xi0_dVgs;
                        Xi0p32_dT = T1 * Xi0_dT;

                        if Chi < large_arg {
                            exp_Chi_dT = exp_Chi * Chi_dT;
                            fs01_dT = (exp_Chi - 1.0e0) * cfs1_dT + cfs1 * exp_Chi_dT;
                        } else {
                            exp_bPs0_dT = exp_bPs0 * (beta_dT * Ps0LD + beta * Ps0LD_dT);
                            fs01_dT = cnst1over_dT * (exp_bPs0 - exp_bVbs)
                                + cnst1over * (exp_bPs0_dT - exp_bVbs_dT);
                        }
                        fs02_dT = T2 * (Chi_dT + fs01_dT);
                    }
                    // end of if ( Chi  ... ) block
                    // -----------------------------------------------------------*
                    // * - Recalculate the derivatives of fs01 and fs02.
                    // *-----------------
                    fs01_dVbs = Ps0LD_dVxb * fs01_dPs0 + fs01_dVbs;
                    fs01_dVds = Ps0LD_dVds * fs01_dPs0;
                    fs01_dVgs = Ps0LD_dVgb * fs01_dPs0;
                    fs02_dVbs = Ps0LD_dVxb * fs02_dPs0 + fs02_dVbs;
                    fs02_dVxb = Ps0LD_dVds * fs02_dPs0;
                    fs02_dVgb = Ps0LD_dVgb * fs02_dPs0;

                    // -----------------------------------------------------------*
                    // * QbuLD and QiuLD
                    // *-----------------
                    QbuLD = cnst0over_func * Xi0p12;
                    QbuLD_dVxb = cnst0over_func * Xi0p12_dVbs;
                    QbuLD_dVgb = cnst0over_func * Xi0p12_dVgs;
                    QbuLD_dT = cnst0over_func * Xi0p12_dT + cnst0over_func_dT * Xi0p12;

                    T1 = 1.0 / (fs02 + Xi0p12);
                    QiuLD = cnst0over_func * fs01 * T1;
                    T2 = 1.0 / (fs01 + epsm10);
                    QiuLD_dVbs = QiuLD * (fs01_dVbs * T2 - (fs02_dVbs + Xi0p12_dVbs) * T1);
                    QiuLD_dVgs = QiuLD * (fs01_dVgs * T2 - (fs02_dVgb + Xi0p12_dVgs) * T1);
                    T1_dT = -T1 * T1 * (fs02_dT + Xi0p12_dT);
                    QiuLD_dT = cnst0over_func * (fs01 * T1_dT + T1 * fs01_dT)
                        + fs01 * T1 * cnst0over_func_dT;

                    // -----------------------------------------------------------*
                    // * make QiuLD=0 if VgVt <= VgVt_small
                    // *-----------------
                    if QiuLD * Cox_inv <= VgVt_small {
                        flg_ovzone = 4.0;
                        QiuLD = 0.0;
                        QiuLD_dVbs = 0.0;
                        QiuLD_dVgs = 0.0;
                        QiuLD_dT = 0.0;
                    }

                    // -----------------------------------------------------------*
                    // * Extrapolation: X_dVxbgmt = X_dVxbgmtcl * Vxbgmtcl_dVxbgmt
                    // *-----------------
                    QbuLD_dVxb *= Vxbgmtcl_dVxbgmt;
                    QiuLD_dVbs *= Vxbgmtcl_dVxbgmt;

                    // -----------------------------------------------------------*
                    // * Total overlap charge
                    // *-----------------
                    QsuLD = QbuLD + QiuLD;
                    QsuLD_dVxb = QbuLD_dVxb + QiuLD_dVbs;
                    QsuLD_dVgb = QbuLD_dVgb + QiuLD_dVgs;
                    QsuLD_dT = QbuLD_dT + QiuLD_dT;
                }
                // end of COQOVSM branches
            }
            // end of Vgbgmt region blocks
            // convert to source ref.
            QsuLD_dVbs = QsuLD_dVxb * Vxbgmt_dVbs + QsuLD_dVgb * Vgbgmt_dVbs;
            QsuLD_dVds = QsuLD_dVxb * Vxbgmt_dVds + QsuLD_dVgb * Vgbgmt_dVds;
            QsuLD_dVgs = QsuLD_dVxb * Vxbgmt_dVgs + QsuLD_dVgb * Vgbgmt_dVgs;

            QbuLD_dVbs = QbuLD_dVxb * Vxbgmt_dVbs + QbuLD_dVgb * Vgbgmt_dVbs;
            QbuLD_dVds = QbuLD_dVxb * Vxbgmt_dVds + QbuLD_dVgb * Vgbgmt_dVds;
            QbuLD_dVgs = QbuLD_dVxb * Vxbgmt_dVgs + QbuLD_dVgb * Vgbgmt_dVgs;
            // additional Vds dependency
            // QsuLD += model->HSMHV_cvdsover * Cox0 * Vdsgmt ;
            // QsuLD_dVds += model->HSMHV_cvdsover * Cox0 ;
            // inversion charge = total - depletion
            QiuLD = QsuLD - QbuLD;
            QiuLD_dVbs = QsuLD_dVbs - QbuLD_dVbs;
            QiuLD_dVds = QsuLD_dVds - QbuLD_dVds;
            QiuLD_dVgs = QsuLD_dVgs - QbuLD_dVgs;
            QiuLD_dT = QsuLD_dT - QbuLD_dT;

            // End HSMHVevalQover

            T4 = here.weffcv_nf * Loverd * (1.0 - CVDSOVER);
            Qovd = T4 * QsuLD;
            Qovd_dVds = T4 * QsuLD_dVds;
            Qovd_dVgs = T4 * QsuLD_dVgs;
            Qovd_dVbs = T4 * QsuLD_dVbs;
            Qovd_dT = T4 * QsuLD_dT;
            QidLD = T4 * QiuLD;
            QidLD_dVbs = T4 * QiuLD_dVbs;
            QidLD_dVds = T4 * QiuLD_dVds;
            QidLD_dVgs = T4 * QiuLD_dVgs;
            QidLD_dT = T4 * QiuLD_dT;
            QbdLD = T4 * QbuLD;
            QbdLD_dVbs = T4 * QbuLD_dVbs;
            QbdLD_dVds = T4 * QbuLD_dVds;
            QbdLD_dVgs = T4 * QbuLD_dVgs;
            QbdLD_dT = T4 * QbuLD_dT;

            if CVDSOVER != 0.0 {
                // Qovdext begin
                Vgbgmt = Vgse - Vbs;
                Vgbgmt_dVbs = -1.0;
                Vgbgmt_dVds = 0.0;
                Vgbgmt_dVgs = 1.0;
                Vxbgmt = Vdse - Vbs;
                Vxbgmt_dVbs = -1.0;
                Vxbgmt_dVds = 1.0;
                Vxbgmt_dVgs = 0.0;

                // **********************************************************************
                //
                // HiSIM (Hiroshima University STARC IGFET Model)
                // Copyright (C) 2010 Hiroshima University & STARC
                //
                // MODEL NAME : HiSIM_HV
                // ( VERSION : 1  SUBVERSION : 2  REVISION : 1 )
                // Model Parameter VERSION : 1.21
                // FILE : hsmhveval_qover.h
                //
                // DATE : 2010.11.02
                //
                // released by
                // Hiroshima University &
                // Semiconductor Technology Academic Research Center (STARC)
                // **********************************************************************

                // Begin HSMHVevalQover

                // ---------------------------------------------------*
                // * Clamp -Vxbgmt.
                // *-----------------
                T0 = -Vxbgmt;
                if T0 > Vbs_bnd {
                    T1 = T0 - Vbs_bnd;
                    T1_dT = -Vbs_bnd_dT;
                    T2 = Vbs_max - Vbs_bnd;
                    T2_dT = Vbs_max_dT - Vbs_bnd_dT;

                    (TY, T11, T0) = Fn_SUPoly4m(T1, T2);
                    TY_dT = T1_dT * T11 + T2_dT * T0;

                    T10 = Vbs_bnd + TY;
                    T10_dT = Vbs_bnd_dT + TY_dT;
                } else {
                    T10 = T0;
                    T11 = 1.0;
                    T10_dT = 0.0;
                }
                Vxbgmtcl = -T10;
                Vxbgmtcl_dVxbgmt = T11;
                Vxbgmtcl_dT = -T10_dT;

                fac1 = cnst0over_func * Cox0_inv;
                fac1_dVbs = 0.0;
                fac1_dVds = 0.0;
                fac1_dVgs = 0.0;
                fac1_dT = cnst0over_func_dT * Cox0_inv;

                fac1p2 = fac1 * fac1;
                fac1p2_dT = 2.0 * fac1 * fac1_dT;
                VgpLD = -Vgbgmt + pParam.vfbover;
                VgpLD_dVgb = -1.0e0;

                T0 = Nover_func / here.nin;
                Pb2over = 2.0 / beta * log(T0);
                T0_dT = -T0 / here.nin * Nin_dT;
                Pb2over_dT = -Pb2over / beta * beta_dT + 2.0 / beta / T0 * T0_dT;

                Vgb_fb_LD = -Vxbgmtcl;

                // -----------------------------------*
                // * QsuLD: total charge = Accumulation | Depletion+inversion
                // *-----------------
                if VgpLD < Vgb_fb_LD {
                    // ---------------------------*
                    // * Accumulation
                    // *-----------------
                    flg_ovzone = -1.0;
                    T1 = 1.0 / (beta * cnst0over_func);
                    T1_dT = -T1 * T1 * (beta_dT * cnst0over_func + beta * cnst0over_func_dT);
                    TY = T1 * Cox0;
                    Ac41 = 2.0 + 3.0 * C_SQRT_2 * TY;
                    Ac4 = 8.0 * Ac41 * Ac41 * Ac41;
                    TY_dT = T1_dT * Cox0;
                    Ac41_dT = 3.0 * C_SQRT_2 * TY_dT;
                    Ac4_dT = 8.0 * 3.0 * Ac41 * Ac41 * Ac41_dT;
                    Ps0_min = here.eg - Pb2over;
                    Ps0_min_dT = Eg_dT - Pb2over_dT;
                    TX = beta * (VgpLD + Vxbgmtcl);
                    TX_dVxb = beta * Vxbgmtcl_dVxbgmt;
                    TX_dVgb = beta * VgpLD_dVgb;
                    TX_dT = beta_dT * (VgpLD + Vxbgmtcl) + beta * Vxbgmtcl_dT;
                    Ac31 = 7.0 * C_SQRT_2 - 9.0 * TY * (TX - 2.0);
                    Ac31_dVxb = -9.0 * TY * TX_dVxb;
                    Ac31_dVgb = -9.0 * TY * TX_dVgb;
                    Ac31_dT = -9.0 * (TY_dT * (TX - 2.0) + TY * TX_dT);
                    Ac3 = Ac31 * Ac31;
                    T1 = 2.0 * Ac31;
                    Ac3_dVxb = T1 * Ac31_dVxb;
                    Ac3_dVgb = T1 * Ac31_dVgb;
                    Ac3_dT = T1 * Ac31_dT;
                    Ac2 = sqrt(Ac4 + Ac3);
                    T1 = 0.5 / Ac2;
                    Ac2_dVxb = T1 * Ac3_dVxb;
                    Ac2_dVgb = T1 * Ac3_dVgb;
                    Ac2_dT = T1 * (Ac4_dT + Ac3_dT);
                    Ac1 = -7.0 * C_SQRT_2 + Ac2 + 9.0 * TY * (TX - 2.0);
                    Ac1_dVxb = Ac2_dVxb + 9.0 * TY * TX_dVxb;
                    Ac1_dVgb = Ac2_dVgb + 9.0 * TY * TX_dVgb;
                    Ac1_dT = Ac2_dT + 9.0 * (TY_dT * (TX - 2.0) + TY * TX_dT);
                    Acd = pow(Ac1, C_1o3);
                    T1 = C_1o3 / (Acd * Acd);
                    Acd_dVxb = Ac1_dVxb * T1;
                    Acd_dVgb = Ac1_dVgb * T1;
                    Acd_dT = Ac1_dT * T1;
                    Acn = -4.0 * C_SQRT_2 - 12.0 * TY + 2.0 * Acd + C_SQRT_2 * Acd * Acd;
                    T1 = 2.0 + 2.0 * C_SQRT_2 * Acd;
                    Acn_dVxb = T1 * Acd_dVxb;
                    Acn_dVgb = T1 * Acd_dVgb;
                    Acn_dT = -12.0 * TY_dT + T1 * Acd_dT;
                    Chi = Acn / Acd;
                    T1 = 1.0 / (Acd * Acd);
                    Chi_dVxb = (Acn_dVxb * Acd - Acn * Acd_dVxb) * T1;
                    Chi_dVgb = (Acn_dVgb * Acd - Acn * Acd_dVgb) * T1;
                    Chi_dT = (Acn_dT * Acd - Acn * Acd_dT) * T1;
                    Psa = Chi * beta_inv - Vxbgmtcl;
                    Psa_dVxb = Chi_dVxb * beta_inv - Vxbgmtcl_dVxbgmt;
                    Psa_dVgb = Chi_dVgb * beta_inv;
                    Psa_dT = Chi_dT * beta_inv + Chi * beta_inv_dT - Vxbgmtcl_dT;
                    T1 = Psa + Vxbgmtcl;
                    T1_dT = Psa_dT + Vxbgmtcl_dT;
                    T2 = T1 / Ps0_min;
                    T2_dT = (T1_dT * Ps0_min - T1 * Ps0_min_dT) / (Ps0_min * Ps0_min);
                    T3 = sqrt(1.0 + (T2 * T2));
                    T9 = T2 / T3 / Ps0_min;
                    T3_dVd = T9 * (Psa_dVxb + Vxbgmtcl_dVxbgmt);
                    T3_dVg = T9 * Psa_dVgb;
                    T3_dT = T2_dT * T2 / T3;

                    Ps0LD = T1 / T3 - Vxbgmtcl;
                    T9 = 1.0 / (T3 * T3);
                    Ps0LD_dVxb =
                        T9 * ((Psa_dVxb + Vxbgmtcl_dVxbgmt) * T3 - T1 * T3_dVd) - Vxbgmtcl_dVxbgmt;
                    Ps0LD_dVgb = T9 * (Psa_dVgb * T3 - T1 * T3_dVg);
                    Ps0LD_dT = T9 * (T1_dT * T3 - T1 * T3_dT) - Vxbgmtcl_dT;
                    T2 = (VgpLD - Ps0LD);
                    QsuLD = Cox0 * T2;
                    QsuLD_dVxb = -Cox0 * Ps0LD_dVxb;
                    QsuLD_dVgb = Cox0 * (VgpLD_dVgb - Ps0LD_dVgb);
                    QsuLD_dT = Cox0 * (-Ps0LD_dT);
                    QbuLD = QsuLD;
                    QbuLD_dVxb = QsuLD_dVxb;
                    QbuLD_dVgb = QsuLD_dVgb;
                    QbuLD_dT = QsuLD_dT;
                } else {
                    if model.coqovsm != 1.0 {
                        // -- COQOVSM != 1: Analytical solution --(Original)--

                        // ---------------------------*
                        // * Depletion and inversion
                        // *-----------------

                        // initial value for a few fixpoint iterations
                        // to get Ps0_iniA from simplified Poisson equation:
                        flg_ovzone = 2.0;
                        Chi = znbd3;
                        Chi_dVxb = beta * Vxbgmtcl_dVxbgmt;
                        Chi_dT = 0.0;
                        Chi_dVgb = Chi_dT;
                        Ps0_iniA = Chi / beta - Vxbgmtcl;
                        Ps0_iniA_dVxb = Chi_dVxb / beta - Vxbgmtcl_dVxbgmt;
                        Ps0_iniA_dVgb = Chi_dVgb / beta;
                        Ps0_iniA_dT = Chi_dT / beta - Chi * beta_dT / (beta * beta) - Vxbgmtcl_dT;
                        // 3 .. 5 iterations should be sufficient
                        lp_ld = 1.0;
                        while lp_ld <= 3.0 {
                            TY = exp(-Chi);
                            TY_dVxb = -Chi_dVxb * TY;
                            TY_dVgb = -Chi_dVgb * TY;
                            TY_dT = -Chi_dT * TY;
                            TX = 1.0e0
                                + 4.0e0 * (beta * (VgpLD + Vxbgmtcl) - 1.0e0 + TY)
                                    / (fac1p2 * beta2);
                            TX_dVxb =
                                4.0e0 * (beta * (Vxbgmtcl_dVxbgmt) + TY_dVxb) / (fac1p2 * beta2);
                            TX_dVgb = 4.0e0 * (beta * (VgpLD_dVgb) + TY_dVgb) / (fac1p2 * beta2);
                            T1 = (beta * (VgpLD + Vxbgmtcl) - 1.0e0 + TY);
                            T1_dT = beta_dT * (VgpLD + Vxbgmtcl) + beta * Vxbgmtcl_dT + TY_dT;
                            T3 = fac1p2 * beta2;
                            T3_dT = fac1p2_dT * beta2 + fac1p2 * (2.0 * beta * beta_dT);
                            TX_dT = 4.0 * (T1_dT * T3 - T1 * T3_dT) / (T3 * T3);
                            if TX < epsm10 {
                                TX = epsm10;
                                TX_dT = 0.0;
                                TX_dVgb = TX_dT;
                                TX_dVxb = TX_dVgb;
                            }

                            Ps0_iniA = VgpLD + fac1p2 * beta / 2.0e0 * (1.0e0 - sqrt(TX));
                            Ps0_iniA_dVxb = -fac1p2 * beta / 2.0e0 * TX_dVxb * 0.5 / sqrt(TX);
                            Ps0_iniA_dVgb =
                                VgpLD_dVgb - fac1p2 * beta / 2.0e0 * TX_dVgb * 0.5 / sqrt(TX);
                            T1 = fac1p2 * beta;
                            T1_dT = fac1p2_dT * beta + fac1p2 * beta_dT;
                            T2 = 1.0 - sqrt(TX);
                            T2_dT = -1.0e0 / (2.0e0 * sqrt(TX)) * TX_dT;
                            Ps0_iniA_dT = (T1_dT * T2 + T1 * T2_dT) / 2.0e0;
                            Chi = beta * (Ps0_iniA + Vxbgmtcl);
                            Chi_dVxb = beta * (Ps0_iniA_dVxb + Vxbgmtcl_dVxbgmt);
                            Chi_dVgb = beta * (Ps0_iniA_dVgb);
                            Chi_dT = beta_dT * (Ps0_iniA + Vxbgmtcl)
                                + beta * (Ps0_iniA_dT + Vxbgmtcl_dT);
                            lp_ld += 1.0;
                        }

                        if Chi < znbd3 {
                            flg_ovzone = 1.0;

                            // -----------------------------------*
                            // * zone-D1
                            // * - Ps0_iniA is the analytical solution of QovLD=Qb0 with
                            // *   Qb0 being approximated by 3-degree polynomial.
                            // *
                            // *   new: Inclusion of exp(-Chi) term at right border
                            // *-----------------
                            Tc = 0.7071067 + 1.0 / (beta * fac1);
                            Tc_dT = -(beta_dT * fac1 + beta * fac1_dT) / (beta2 * fac1p2);
                            Td = -(VgpLD + Vxbgmtcl) / fac1;
                            Td_dVxb = -Vxbgmtcl_dVxbgmt / fac1;
                            Td_dVgb = -VgpLD_dVgb / fac1;
                            Td_dT = -(Vxbgmtcl_dT * fac1 - (VgpLD + Vxbgmtcl) * fac1_dT) / fac1p2;
                            Tq = Tb * Tb * Tb / (27.0 * Ta * Ta * Ta) - Tb * Tc / (6.0 * Ta * Ta)
                                + Td / (2.0 * Ta);
                            Tq_dVxb = Td_dVxb / (2.0 * Ta);
                            Tq_dVgb = Td_dVgb / (2.0 * Ta);
                            Tq_dT = -Tb / (6.0 * Ta * Ta) * Tc_dT + Td_dT / (2.0 * Ta);
                            Tp = (3.0 * Ta * Tc - Tb * Tb) / (9.0 * Ta * Ta);
                            Tp_dT = Tc_dT / (3.0 * Ta);
                            T5 = sqrt(Tq * Tq + Tp * Tp * Tp);
                            T5_dVxb = 2.0 * Tq * Tq_dVxb / (2.0 * T5);
                            T5_dVgb = 2.0 * Tq * Tq_dVgb / (2.0 * T5);
                            T5_dT = (2.0 * Tq * Tq_dT + 3.0 * Tp * Tp * Tp_dT) / (2.0 * T5);
                            Tu = pow(-Tq + T5, C_1o3);
                            Tu_dVxb = Tu / (3.0 * (-Tq + T5)) * (-Tq_dVxb + T5_dVxb);
                            Tu_dVgb = Tu / (3.0 * (-Tq + T5)) * (-Tq_dVgb + T5_dVgb);
                            Tu_dT = Tu / (3.0 * (-Tq + T5)) * (-Tq_dT + T5_dT);
                            Tv = -pow(Tq + T5, C_1o3);
                            Tv_dVxb = Tv / (3.0 * (-Tq - T5)) * (-Tq_dVxb - T5_dVxb);
                            Tv_dVgb = Tv / (3.0 * (-Tq - T5)) * (-Tq_dVgb - T5_dVgb);
                            Tv_dT = Tv / (3.0 * (-Tq - T5)) * (-Tq_dT - T5_dT);
                            TX = Tu + Tv - Tb / (3.0 * Ta);
                            TX_dVxb = Tu_dVxb + Tv_dVxb;
                            TX_dVgb = Tu_dVgb + Tv_dVgb;
                            TX_dT = Tu_dT + Tv_dT;
                            Ps0_iniA = TX * beta_inv - Vxbgmtcl;
                            Ps0_iniA_dVxb = TX_dVxb * beta_inv - Vxbgmtcl_dVxbgmt;
                            Ps0_iniA_dVgb = TX_dVgb * beta_inv;
                            Ps0_iniA_dT = TX_dT * beta_inv + TX * beta_inv_dT - Vxbgmtcl_dT;

                            Chi = beta * (Ps0_iniA + Vxbgmtcl);
                            Chi_dVxb = beta * (Ps0_iniA_dVxb + Vxbgmtcl_dVxbgmt);
                            Chi_dVgb = beta * (Ps0_iniA_dVgb);
                            Chi_dT = beta_dT * (Ps0_iniA + Vxbgmtcl)
                                + beta * (Ps0_iniA_dT + Vxbgmtcl_dT);
                        }

                        if model.coqovsm > 0.0 {
                            // -----------------------------------*
                            // * - Ps0_iniB : upper bound.
                            // *-----------------
                            flg_ovzone += 2.0;

                            VgpLD_shift = VgpLD + Vxbgmtcl + 0.5;
                            VgpLD_shift_dVgb = VgpLD_dVgb;
                            VgpLD_shift_dVxb = Vxbgmtcl_dVxbgmt;
                            VgpLD_shift_dT = Vxbgmtcl_dT;
                            exp_bVbs = exp(beta * -Vxbgmtcl);
                            exp_bVbs_dVxb = -exp_bVbs * beta * Vxbgmtcl_dVxbgmt;
                            exp_bVbs_dT = -exp_bVbs * (beta_dT * Vxbgmtcl + beta * Vxbgmtcl_dT);
                            T0 = here.nin / Nover_func;
                            T0_dT = Nin_dT / Nover_func;
                            cnst1over = T0 * T0;
                            cnst1over_dT = 2.0 * T0 * T0_dT;
                            gamma = cnst1over * exp_bVbs;
                            gamma_dVxb = cnst1over * exp_bVbs_dVxb;
                            gamma_dT = cnst1over_dT * exp_bVbs + cnst1over * exp_bVbs_dT;
                            psi = beta * VgpLD_shift;
                            psi_dVgb = beta * VgpLD_shift_dVgb;
                            psi_dVxb = beta * VgpLD_shift_dVxb;
                            psi_dT = beta_dT * VgpLD_shift + beta * VgpLD_shift_dT;
                            T0 = beta2 * fac1p2;
                            T0_dT = 2.0 * beta * fac1 * (beta_dT * fac1 + beta * fac1_dT);

                            Chi_B = log(1.0 + psi * psi / (gamma * T0));
                            Chi_B_dpsi =
                                2.0 * psi / (gamma * T0) / (1.0 + psi * psi / (gamma * T0));
                            Chi_B_dgamma = -psi * psi
                                / (gamma * gamma * T0)
                                / (1.0 + psi * psi / (gamma * T0));
                            Chi_B_dT =
                                -psi * psi / (gamma * T0 * T0) / (1.0 + psi * psi / (gamma * T0));
                            Chi_B_dVgb = Chi_B_dpsi * psi_dVgb;
                            Chi_B_dVxb = Chi_B_dpsi * psi_dVxb + Chi_B_dgamma * gamma_dVxb;
                            Chi_B_dT =
                                Chi_B_dpsi * psi_dT + Chi_B_dgamma * gamma_dT + Chi_B_dT * T0_dT;
                            Ps0_iniB = Chi_B / beta - Vxbgmtcl;
                            Ps0_iniB_dVgb = Chi_B_dVgb / beta;
                            Ps0_iniB_dVxb = Chi_B_dVxb / beta - Vxbgmtcl_dVxbgmt;
                            Ps0_iniB_dT =
                                Chi_B_dT / beta - Chi_B / (beta * beta) * beta_dT - Vxbgmtcl_dT;

                            // construction of Ps0LD by taking Ps0_iniB as an upper limit of Ps0_iniA
                            // *
                            // * Limiting is done for Chi rather than for Ps0LD, to avoid shifting
                            // * for Fn_SU2

                            Chi_A = Chi;
                            Chi_A_dVxb = Chi_dVxb;
                            Chi_A_dVgb = Chi_dVgb;
                            Chi_A_dT = Chi_dT;

                            (Chi, T1, T2) = Fn_SU2(Chi_A, Chi_B, c_ps0ini_2 * 100.00);
                            Chi_dVgb = Chi_A_dVgb * T1 + Chi_B_dVgb * T2;
                            Chi_dVxb = Chi_A_dVxb * T1 + Chi_B_dVxb * T2;
                            Chi_dT = Chi_A_dT * T1 + Chi_B_dT * T2;

                            // updating Ps0LD
                            Ps0LD = Chi / beta - Vxbgmtcl;
                            Ps0LD_dVgb = Chi_dVgb / beta;
                            Ps0LD_dVxb = Chi_dVxb / beta - Vxbgmtcl_dVxbgmt;
                            Ps0LD_dT = Chi_dT / beta - Chi / (beta * beta) * beta_dT - Vxbgmtcl_dT;
                        }
                        T1 = Chi - 1.0 + exp(-Chi);
                        T1_dVxb = (1.0 - exp(-Chi)) * Chi_dVxb;
                        T1_dVgb = (1.0 - exp(-Chi)) * Chi_dVgb;
                        T1_dT = (1.0 - exp(-Chi)) * Chi_dT;
                        if T1 < epsm10 {
                            T1 = epsm10;
                            T1_dVxb = 0.0;
                            T1_dVgb = 0.0;
                            T1_dT = 0.0;
                        }
                        T2 = sqrt(T1);
                        QbuLD = cnst0over_func * T2;
                        T3 = cnst0over_func * 0.5 / T2;
                        QbuLD_dVxb = T3 * T1_dVxb;
                        QbuLD_dVgb = T3 * T1_dVgb;
                        QbuLD_dT = T3 * T1_dT + cnst0over_func_dT * T2;
                        // -----------------------------------------------------------*
                        // * QsuLD : Qovs or Qovd in unit area.
                        // * note: QsuLD = Qdep+Qinv.
                        // *-----------------
                        QsuLD = Cox0 * (VgpLD - Ps0LD);
                        QsuLD_dVxb = Cox0 * (-Ps0LD_dVxb);
                        QsuLD_dVgb = Cox0 * (VgpLD_dVgb - Ps0LD_dVgb);
                        QsuLD_dT = Cox0 * (-Ps0LD_dT);
                    } else {
                        // -- COQOVSM == 1: Iterative solution ---------------

                        (T1, T0) = Fn_SZ(Pb2over + Vxbgmtcl, 1e-3);

                        VthLD = Pb2over
                            + 2.0 * pParam.vfbover
                            + sqrt(2.0 * C_QE * Nover_func * C_ESI * (T1)) * Cox0_inv;
                        // -----------------------------------*
                        // * Depletion
                        // *-----------------
                        TX = 1.0e0 + 4.0e0 * (beta * (VgpLD + Vxbgmtcl) - 1.0e0) / (fac1p2 * beta2);
                        TX = Fn_Max(TX, epsm10);
                        Ps0_iniA = VgpLD + fac1p2 * beta / 2.0e0 * (1.0e0 - sqrt(TX));
                        Chi = beta * (Ps0_iniA + Vxbgmtcl);
                        if Chi < znbd3 {
                            // -----------------------------------*
                            // * zone-D1/D2
                            // * - Ps0LD is the analytical solution of Qs=Qb0 with
                            // *   Qb0 being approximated to 3-degree polynomial.
                            // *-----------------
                            TY = beta * (VgpLD + Vxbgmtcl);
                            T1 = 1.0e0 / (cn_nc3 * beta * fac1);
                            T2 = 81.0 + 3.0 * T1;
                            T3 = -2916.0 - 81.0 * T1 + 27.0 * T1 * TY;
                            T4 = 1458.0 - 81.0 * (54.0 + T1) + 27.0 * T1 * TY;
                            T4 = T4 * T4;
                            T5 = pow(T3 + sqrt(4.0 * T2 * T2 * T2 + T4), C_1o3);
                            TX = 3.0 - (C_2p_1o3 * T2) / (3.0 * T5) + 1.0 / (3.0 * C_2p_1o3) * T5;
                            Ps0_iniA = TX * beta_inv - Vxbgmtcl;
                            Ps0_ini = Ps0_iniA;
                        } else if -Vgbgmt <= VthLD {
                            Ps0_ini = Ps0_iniA;
                        } else {
                            // -----------------------------------*
                            // * Strong inversion zone.
                            // * - Ps0_iniB : upper bound.
                            // *-----------------
                            T1 = ps0ldinib_func;
                            // (1 / cnst1 / cnstCoxi)
                            T2 = T1 * VgpLD * VgpLD;
                            T3 = beta + 2.0 / VgpLD;

                            Ps0_iniB = log(T2 + small) / T3;

                            (Ps0_ini, T1) = Fn_SU(Ps0_iniA, Ps0_iniB, c_ps0ini_2);
                        }
                        TX = -Vxbgmtcl + 0.5 * ps_conv;
                        if Ps0_ini < TX {
                            Ps0_ini = TX;
                        }

                        // ---------------------------------------------------*
                        // * Assign initial guess.
                        // *-----------------
                        Ps0LD = Ps0_ini;
                        // ---------------------------------------------------*
                        // * Calculation of Ps0LD. (beginning of Newton loop)
                        // * - Fs0 : Fs0 = 0 is the equation to be solved.
                        // * - dPs0 : correction value.
                        // *-----------------
                        exp_bVbs = exp(beta * -Vxbgmtcl);
                        T0 = here.nin / Nover_func;
                        cnst1over = T0 * T0;
                        cnst1over_dT = 2.0 * T0 * (Nin_dT / Nover_func);
                        cfs1 = cnst1over * exp_bVbs;
                        flg_conv = 0.0;
                        lp_s0 = 1.0;
                        while lp_s0 <= 2.0 * lp_s0_max + 1.0 {
                            Chi = beta * (Ps0LD + Vxbgmtcl);
                            if Chi < znbd5 {
                                // -------------------------------------------*
                                // * zone-D1/D2. (Ps0LD)
                                // *-----------------
                                fi = Chi * Chi * Chi * (cn_im53 + Chi * (cn_im54 + Chi * cn_im55));
                                fi_dChi = Chi
                                    * Chi
                                    * (3.0 * cn_im53 + Chi * (4.0 * cn_im54 + Chi * 5.0 * cn_im55));
                                fs01 = cfs1 * fi * fi;
                                fs01_dPs0 = cfs1 * beta * 2.0 * fi * fi_dChi;

                                fb = Chi
                                    * (cn_nc51
                                        + Chi
                                            * (cn_nc52
                                                + Chi
                                                    * (cn_nc53 + Chi * (cn_nc54 + Chi * cn_nc55))));
                                fb_dChi = cn_nc51
                                    + Chi
                                        * (2.0 * cn_nc52
                                            + Chi
                                                * (3.0 * cn_nc53
                                                    + Chi * (4.0 * cn_nc54 + Chi * 5.0 * cn_nc55)));
                                fs02 = sqrt(fb * fb + fs01 + small);
                                fs02_dPs0 = (beta * fb_dChi * 2.0 * fb + fs01_dPs0) / (fs02 + fs02);
                            } else {
                                // -------------------------------------------*
                                // * zone-D3. (Ps0LD)
                                // *-----------------
                                if Chi < large_arg {
                                    // avoid exp_Chi to become extremely large
                                    exp_Chi = exp(Chi);
                                    fs01 = cfs1 * (exp_Chi - 1.0e0);
                                    fs01_dPs0 = cfs1 * beta * (exp_Chi);
                                } else {
                                    exp_bPs0 = exp(beta * Ps0LD);
                                    fs01 = cnst1over * (exp_bPs0 - exp_bVbs);
                                    fs01_dPs0 = cnst1over * beta * exp_bPs0;
                                }
                                fs02 = sqrt(Chi - 1.0 + fs01);
                                fs02_dPs0 = (beta + fs01_dPs0) / fs02 * 0.5;
                            }
                            // end of if ( Chi  ... ) block
                            // -----------------------------------------------------------*
                            // * Fs0
                            // *-----------------
                            Fs0 = VgpLD - Ps0LD - fac1 * fs02;
                            Fs0_dPs0 = -1.0e0 - fac1 * fs02_dPs0;

                            if flg_conv == 1.0 {
                                break;
                            }

                            dPs0 = -Fs0 / Fs0_dPs0;

                            // -------------------------------------------*
                            // * Update Ps0LD .
                            // *-----------------
                            dPlim = 0.5 * dP_max * (1.0 + Fn_Max(1.0e0, fabs(Ps0LD)));
                            if fabs(dPs0) > dPlim {
                                dPs0 = dPlim * Fn_Sgn(dPs0);
                            }

                            Ps0LD = Ps0LD + dPs0;

                            TX = -Vxbgmtcl + ps_conv / 2.0;
                            if Ps0LD < TX {
                                Ps0LD = TX;
                            }
                            // -------------------------------------------*
                            // * Check convergence.
                            // *-----------------
                            if fabs(dPs0) <= ps_conv && fabs(Fs0) <= gs_conv {
                                flg_conv = 1.0;
                            }
                            lp_s0 += 1.0;
                        }
                        // end of Ps0LD Newton loop

                        // -------------------------------------------*
                        // * Procedure for diverged case.
                        // *-----------------
                        if flg_conv == 0.0 {
                            // C2RS printf: fprintf ( stderr , "*** warning(HiSIM): Went Over Iteration Maximum (Ps0LD)\n" )
                            // C2RS printf: fprintf ( stderr , " -Vxbgmtcl = %e   Vgbgmt = %e\n" , - Vxbgmtcl , Vgbgmt )
                        }

                        // ---------------------------------------------------*
                        // * Evaluate derivatives of Ps0LD.
                        // *-----------------
                        Chi_dT = beta_dT * (Ps0LD + Vxbgmtcl) + beta * Vxbgmtcl_dT;
                        exp_bVbs_dT = -(beta_dT * Vxbgmtcl + beta * Vxbgmtcl_dT) * exp_bVbs;
                        cfs1_dT = exp_bVbs * cnst1over_dT + exp_bVbs_dT * cnst1over;

                        if Chi < znbd5 {
                            fs01_dVbs = cfs1 * beta * fi * (-fi + 2.0 * fi_dChi);
                            // fs01_dVxbgmtcl
                            fs01_dT = cfs1 * 2.0 * fi * fi_dChi * Chi_dT + fi * fi * cfs1_dT;
                            T2 = 1.0e0 / (fs02 + fs02);
                            fs02_dVbs = (beta * fb_dChi * 2.0 * fb + fs01_dVbs) * T2;
                            // fs02_dVxbgmtcl
                            fs02_dT = (2.0 * fb * fb_dChi * Chi_dT + fs01_dT) * T2;
                        } else {
                            if Chi < large_arg {
                                fs01_dVbs = cfs1 * beta;
                                // fs01_dVxbgmtcl
                                exp_Chi_dT = exp_Chi * Chi_dT;
                                fs01_dT = (exp_Chi - 1.0e0) * cfs1_dT + cfs1 * exp_Chi_dT;
                            } else {
                                fs01_dVbs = cfs1 * beta;
                                exp_bPs0_dT = exp_bPs0 * Ps0LD * beta_dT;
                                fs01_dT = cnst1over_dT * (exp_bPs0 - exp_bVbs)
                                    + cnst1over * (exp_bPs0_dT - exp_bVbs_dT);
                            }
                            T2 = 0.5e0 / fs02;
                            fs02_dVbs = (beta + fs01_dVbs) * T2;
                            // fs02_dVxbgmtcl
                            fs02_dT = T2 * (Chi_dT + fs01_dT);
                        }

                        T1 = 1.0 / Fs0_dPs0;
                        Ps0LD_dVxb = -(-fac1 * fs02_dVbs) * T1;
                        Ps0LD_dVds = 0.0;
                        Ps0LD_dVgb = -(VgpLD_dVgb - fac1_dVgs * fs02) * T1;
                        Ps0LD_dT = -(-(fac1 * fs02_dT + fac1_dT * fs02)) * T1;

                        Chi_dT = beta_dT * (Ps0LD + Vxbgmtcl) + beta * (Ps0LD_dT + Vxbgmtcl_dT);

                        if Chi < znbd5 {
                            // -------------------------------------------*
                            // * zone-D1/D2. (Ps0LD)
                            // *-----------------
                            if Chi < znbd3 {
                                flg_ovzone = 1.0;
                            } else {
                                flg_ovzone = 2.0;
                            }

                            Xi0 = fb * fb + epsm10;
                            T1 = 2.0 * fb * fb_dChi * beta;
                            Xi0_dVbs = T1 * (Ps0LD_dVxb + 1.0);
                            // Xi0_dVxbgmtcl
                            Xi0_dVds = T1 * Ps0LD_dVds;
                            Xi0_dVgs = T1 * Ps0LD_dVgb;
                            Xi0_dT = 2.0 * fb * fb_dChi * Chi_dT;

                            Xi0p12 = fb + epsm10;
                            T1 = fb_dChi * beta;
                            Xi0p12_dVbs = T1 * (Ps0LD_dVxb + 1.0);
                            // Xi0p12_dVxbgmtcl
                            Xi0p12_dVds = T1 * Ps0LD_dVds;
                            Xi0p12_dVgs = T1 * Ps0LD_dVgb;
                            Xi0p12_dT = fb_dChi * Chi_dT;

                            Xi0p32 = fb * fb * fb + epsm10;
                            T1 = 3.0 * fb * fb * fb_dChi * beta;
                            Xi0p32_dVbs = T1 * (Ps0LD_dVxb + 1.0);
                            // Xi0p32_dVxbgmtcl
                            Xi0p32_dVds = T1 * Ps0LD_dVds;
                            Xi0p32_dVgs = T1 * Ps0LD_dVgb;
                            Xi0p32_dT = 3.0 * fb * fb * fb_dChi * Chi_dT;
                            fs01_dT = cfs1 * 2.0 * fi * fi_dChi * Chi_dT + fi * fi * cfs1_dT;
                            fs02_dT = (2.0 * fb * fb_dChi * Chi_dT + fs01_dT) * T2;
                        } else {
                            // -------------------------------------------*
                            // * zone-D3. (Ps0LD)
                            // *-----------------
                            flg_ovzone = 3.0;

                            Xi0 = Chi - 1.0e0;
                            Xi0_dVbs = beta * (Ps0LD_dVxb + 1.0e0);
                            // Xi0_dVxbgmtcl
                            Xi0_dVds = beta * Ps0LD_dVds;
                            Xi0_dVgs = beta * Ps0LD_dVgb;
                            Xi0_dT = Chi_dT;
                            Xi0p12 = sqrt(Xi0);
                            T1 = 0.5e0 / Xi0p12;
                            Xi0p12_dVbs = T1 * Xi0_dVbs;
                            Xi0p12_dVds = T1 * Xi0_dVds;
                            Xi0p12_dVgs = T1 * Xi0_dVgs;
                            Xi0p12_dT = T1 * Xi0_dT;
                            Xi0p32 = Xi0 * Xi0p12;
                            T1 = 1.5e0 * Xi0p12;
                            Xi0p32_dVbs = T1 * Xi0_dVbs;
                            Xi0p32_dVds = T1 * Xi0_dVds;
                            Xi0p32_dVgs = T1 * Xi0_dVgs;
                            Xi0p32_dT = T1 * Xi0_dT;

                            if Chi < large_arg {
                                exp_Chi_dT = exp_Chi * Chi_dT;
                                fs01_dT = (exp_Chi - 1.0e0) * cfs1_dT + cfs1 * exp_Chi_dT;
                            } else {
                                exp_bPs0_dT = exp_bPs0 * (beta_dT * Ps0LD + beta * Ps0LD_dT);
                                fs01_dT = cnst1over_dT * (exp_bPs0 - exp_bVbs)
                                    + cnst1over * (exp_bPs0_dT - exp_bVbs_dT);
                            }
                            fs02_dT = T2 * (Chi_dT + fs01_dT);
                        }
                        // end of if ( Chi  ... ) block
                        // -----------------------------------------------------------*
                        // * - Recalculate the derivatives of fs01 and fs02.
                        // *-----------------
                        fs01_dVbs = Ps0LD_dVxb * fs01_dPs0 + fs01_dVbs;
                        fs01_dVds = Ps0LD_dVds * fs01_dPs0;
                        fs01_dVgs = Ps0LD_dVgb * fs01_dPs0;
                        fs02_dVbs = Ps0LD_dVxb * fs02_dPs0 + fs02_dVbs;
                        fs02_dVxb = Ps0LD_dVds * fs02_dPs0;
                        fs02_dVgb = Ps0LD_dVgb * fs02_dPs0;

                        // -----------------------------------------------------------*
                        // * QbuLD and QiuLD
                        // *-----------------
                        QbuLD = cnst0over_func * Xi0p12;
                        QbuLD_dVxb = cnst0over_func * Xi0p12_dVbs;
                        QbuLD_dVgb = cnst0over_func * Xi0p12_dVgs;
                        QbuLD_dT = cnst0over_func * Xi0p12_dT + cnst0over_func_dT * Xi0p12;

                        T1 = 1.0 / (fs02 + Xi0p12);
                        QiuLD = cnst0over_func * fs01 * T1;
                        T2 = 1.0 / (fs01 + epsm10);
                        QiuLD_dVbs = QiuLD * (fs01_dVbs * T2 - (fs02_dVbs + Xi0p12_dVbs) * T1);
                        QiuLD_dVgs = QiuLD * (fs01_dVgs * T2 - (fs02_dVgb + Xi0p12_dVgs) * T1);
                        T1_dT = -T1 * T1 * (fs02_dT + Xi0p12_dT);
                        QiuLD_dT = cnst0over_func * (fs01 * T1_dT + T1 * fs01_dT)
                            + fs01 * T1 * cnst0over_func_dT;

                        // -----------------------------------------------------------*
                        // * make QiuLD=0 if VgVt <= VgVt_small
                        // *-----------------
                        if QiuLD * Cox_inv <= VgVt_small {
                            flg_ovzone = 4.0;
                            QiuLD = 0.0;
                            QiuLD_dVbs = 0.0;
                            QiuLD_dVgs = 0.0;
                            QiuLD_dT = 0.0;
                        }

                        // -----------------------------------------------------------*
                        // * Extrapolation: X_dVxbgmt = X_dVxbgmtcl * Vxbgmtcl_dVxbgmt
                        // *-----------------
                        QbuLD_dVxb *= Vxbgmtcl_dVxbgmt;
                        QiuLD_dVbs *= Vxbgmtcl_dVxbgmt;

                        // -----------------------------------------------------------*
                        // * Total overlap charge
                        // *-----------------
                        QsuLD = QbuLD + QiuLD;
                        QsuLD_dVxb = QbuLD_dVxb + QiuLD_dVbs;
                        QsuLD_dVgb = QbuLD_dVgb + QiuLD_dVgs;
                        QsuLD_dT = QbuLD_dT + QiuLD_dT;
                    }
                    // end of COQOVSM branches
                }
                // end of Vgbgmt region blocks
                // convert to source ref.
                QsuLD_dVbs = QsuLD_dVxb * Vxbgmt_dVbs + QsuLD_dVgb * Vgbgmt_dVbs;
                QsuLD_dVds = QsuLD_dVxb * Vxbgmt_dVds + QsuLD_dVgb * Vgbgmt_dVds;
                QsuLD_dVgs = QsuLD_dVxb * Vxbgmt_dVgs + QsuLD_dVgb * Vgbgmt_dVgs;

                QbuLD_dVbs = QbuLD_dVxb * Vxbgmt_dVbs + QbuLD_dVgb * Vgbgmt_dVbs;
                QbuLD_dVds = QbuLD_dVxb * Vxbgmt_dVds + QbuLD_dVgb * Vgbgmt_dVds;
                QbuLD_dVgs = QbuLD_dVxb * Vxbgmt_dVgs + QbuLD_dVgb * Vgbgmt_dVgs;
                // additional Vds dependency
                // QsuLD += model->HSMHV_cvdsover * Cox0 * Vdsgmt ;
                // QsuLD_dVds += model->HSMHV_cvdsover * Cox0 ;
                // inversion charge = total - depletion
                QiuLD = QsuLD - QbuLD;
                QiuLD_dVbs = QsuLD_dVbs - QbuLD_dVbs;
                QiuLD_dVds = QsuLD_dVds - QbuLD_dVds;
                QiuLD_dVgs = QsuLD_dVgs - QbuLD_dVgs;
                QiuLD_dT = QsuLD_dT - QbuLD_dT;

                // End HSMHVevalQover

                T4 = here.weffcv_nf * Loverd * CVDSOVER;
                Qovdext = T4 * QsuLD;
                Qovdext_dVdse = T4 * QsuLD_dVds;
                Qovdext_dVgse = T4 * QsuLD_dVgs;
                Qovdext_dVbse = T4 * QsuLD_dVbs;
                Qovdext_dT = T4 * QsuLD_dT;
            }
            // Qovdext end
        }
        // -----------------------------------*
        // * Additional constant capacitance model
        // *-----------------
        flg_overgiven = (ModeRVS * (model.cgso_Given as i32 as f64)
            + ModeNML * (model.cgdo_Given as i32 as f64));
        if truth(flg_overgiven) {
            Cgdo = ModeRVS * pParam.cgso + ModeNML * pParam.cgdo;
            Cgdo *= -here.weffcv_nf;
        }
        Qgdo = -Cgdo * (Vgse - Vdse);
        Qgdo_dVbse = 0.0;
        Qgdo_dVdse = Cgdo;
        Qgdo_dVgse = -Cgdo;
    }
    // Coovlpd != 0 end

    // -------------------------------------------*
    // * Gate/Bulk overlap charge: Qgbo
    // *-----------------
    Cgbo_loc = -pParam.cgbo * here.lgate;
    Qgbo = -Cgbo_loc * (Vgs - Vbs);
    Qgbo_dVgs = -Cgbo_loc;
    Qgbo_dVbs = Cgbo_loc;
    Qgbo_dVds = 0.0;

    // ---------------------------------------------------*
    // * Lateral-field-induced capacitance.
    // *-----------------
    if model.xqy == 0.0 {
        Qy = 0.0e0;
        Qy_dVds = 0.0e0;
        Qy_dVgs = 0.0e0;
        Qy_dVbs = 0.0e0;
        Qy_dT = 0.0e0;
    } else {
        Pslk = Ec * Leff + Ps0;
        Pslk_dVbs = Ec_dVbs * Leff + Ps0_dVbs;
        Pslk_dVds = Ec_dVds * Leff + Ps0_dVds;
        Pslk_dVgs = Ec_dVgs * Leff + Ps0_dVgs;
        Pslk_dT = Ec_dT * Leff + Ps0_dT;
        T1 = Aclm * (Vds + Ps0) + (1.0e0 - Aclm) * Pslk;
        T1_dVb = Aclm * (Ps0_dVbs) + (1.0e0 - Aclm) * Pslk_dVbs;
        T1_dVd = Aclm * (1.0 + Ps0_dVds) + (1.0e0 - Aclm) * Pslk_dVds;
        T1_dVg = Aclm * (Ps0_dVgs) + (1.0e0 - Aclm) * Pslk_dVgs;
        T1_dT = Aclm * (Ps0_dT) + (1.0e0 - Aclm) * Pslk_dT;
        T10 = here.wdpl;
        T3 = T10 * 1.3;
        T2 = C_ESI * here.weffcv_nf * T3;
        Qy = -((Ps0 + Vds - T1) / model.xqy) * T2;
        Qy_dVds = -((Ps0_dVds + 1.0e0 - T1_dVd) / model.xqy) * T2;
        Qy_dVgs = -((Ps0_dVgs - T1_dVg) / model.xqy) * T2;
        Qy_dVbs = -((Ps0_dVbs - T1_dVb) / model.xqy) * T2;
        Qy_dT = -((Ps0_dT - T1_dT) / model.xqy) * T2;
    }

    if model.xqy1 != 0.0 {
        Qy += here.cqyb0 * Vbs;
        Qy_dVbs += here.cqyb0;
    }

    // ---------------------------------------------------*
    // * Fringing capacitance.
    // *-----------------
    Cfd = here.cfrng;
    Cfs = here.cfrng;
    Qfd = Cfd * (Vgse - Vdse);
    Qfs = Cfs * Vgse;

    // -----------------------------------------------------------*
    // * End of PART-3. (label)
    // *-----------------

    // end_of_part_3:
    //
    // ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
    // * PART-4: Substrate-source/drain junction diode.
    // *++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
    // -----------------------------------------------------------*
    // * Cbsj, Cbdj: node-base S/D biases.
    // *-----------------

    T10 = model.cvb * here.jd_nvtm_inv;
    T11 = model.cvbk * here.jd_nvtm_inv;

    T9 = model.cisb * here.exptemp;
    T0 = here.isbd2 * T9;

    T2 = exp(-vbd_jct * T10);
    T2_dVb = -T2 * T10;

    T3 = exp(-vbd_jct * T11);
    T3_dVb = -T3 * T11;

    // self heating
    T10_dT = model.cvb * beta_dT / pParam.nj;
    T11_dT = model.cvbk * beta_dT / pParam.nj;
    T9_dT = model.cisb * exptemp_dT;
    T0_dT = here.isbd2 * T9_dT + isbd2_dT * T9;
    T2_dT = -vbd_jct * T10 * T2 * beta_dT * beta_inv;
    T3_dT = -vbd_jct * T11 * T3 * beta_dT * beta_inv;

    // ibd
    if vbd_jct < here.vbdt {
        TX = vbd_jct * here.jd_nvtm_inv;

        if TX < -EXP_THR {
            T1 = 0.0;
            T1_dVb = 0.0;
            T1_dT = 0.0;
        } else {
            T1 = exp(TX);
            T1_dVb = T1 * here.jd_nvtm_inv;
            T1_dT = T1 * TX * beta_dT * beta_inv;
        }

        Ibd = here.isbd * (T1 - 1.0) + T0 * (T2 - 1.0) + pParam.cisbk * (T3 - 1.0);
        Gbd = here.isbd * T1_dVb + T0 * T2_dVb + pParam.cisbk * T3_dVb;
        Ibd_dT = here.isbd * T1_dT
            + isbd_dT * (T1 - 1.0)
            + T0 * T2_dT
            + T0_dT * (T2 - 1.0)
            + pParam.cisbk * T3_dT;
    } else {
        T1 = here.jd_expcd;

        T4 = here.isbd * here.jd_nvtm_inv * T1;

        Ibd = here.isbd * (T1 - 1.0)
            + T4 * (vbd_jct - here.vbdt)
            + T0 * (T2 - 1.0)
            + pParam.cisbk * (T3 - 1.0);
        Gbd = T4 + T0 * T2_dVb + pParam.cisbk * T3_dVb;

        T1_dT = jd_expcd_dT;
        T4_dT = isbd_dT * here.jd_nvtm_inv * T1
            + here.isbd * jd_nvtm_inv_dT * T1
            + here.isbd * here.jd_nvtm_inv * T1_dT;
        Ibd_dT = isbd_dT * (T1 - 1.0) + here.isbd * T1_dT + T4_dT * (vbd_jct - here.vbdt)
            - T4 * vbdt_dT
            + T0_dT * (T2 - 1.0)
            + T0 * T2_dT
            + pParam.cisbk * T3_dT;
    }
    T12 = model.divx * here.isbd2;
    Ibd += T12 * vbd_jct;
    Gbd += T12;

    T12_dT = model.divx * isbd2_dT;
    Ibd_dT += T12_dT * vbd_jct;

    // ibs
    T0 = here.isbs2 * T9;
    T0_dT = here.isbs2 * T9_dT + isbs2_dT * T9;

    TX = -vbs_jct * T10;
    if TX < -EXP_THR {
        T2 = 0.0;
        T2_dVb = 0.0;
        T2_dT = 0.0;
    } else {
        T2 = exp(TX);
        T2_dVb = -T2 * T10;
        T2_dT = T2 * TX * beta_dT * beta_inv;
    }

    TX = -vbs_jct * T11;
    if TX < -EXP_THR {
        T3 = 0.0;
        T3_dVb = 0.0;
        T3_dT = 0.0;
    } else {
        T3 = exp(TX);
        T3_dVb = -T3 * T11;
        T3_dT = T3 * TX * beta_dT * beta_inv;
    }

    if vbs_jct < here.vbst {
        TX = vbs_jct * here.jd_nvtm_inv;
        if TX < -EXP_THR {
            T1 = 0.0;
            T1_dVb = 0.0;
            T1_dT = 0.0;
        } else {
            T1 = exp(TX);
            T1_dVb = T1 * here.jd_nvtm_inv;
            T1_dT = T1 * TX * beta_dT * beta_inv;
        }
        Ibs = here.isbs * (T1 - 1.0) + T0 * (T2 - 1.0) + pParam.cisbk * (T3 - 1.0);
        Gbs = here.isbs * T1_dVb + T0 * T2_dVb + pParam.cisbk * T3_dVb;
        Ibs_dT = here.isbs * T1_dT
            + isbs_dT * (T1 - 1.0)
            + T0 * T2_dT
            + T0_dT * (T2 - 1.0)
            + pParam.cisbk * T3_dT;
    } else {
        T1 = here.jd_expcs;

        T4 = here.isbs * here.jd_nvtm_inv * T1;

        Ibs = here.isbs * (T1 - 1.0)
            + T4 * (vbs_jct - here.vbst)
            + T0 * (T2 - 1.0)
            + pParam.cisbk * (T3 - 1.0);
        Gbs = T4 + T0 * T2_dVb + pParam.cisbk * T3_dVb;

        T1_dT = jd_expcs_dT;
        T4_dT = isbs_dT * here.jd_nvtm_inv * T1
            + here.isbs * jd_nvtm_inv_dT * T1
            + here.isbs * here.jd_nvtm_inv * T1_dT;
        Ibs_dT = isbs_dT * (T1 - 1.0) + here.isbs * T1_dT + T4_dT * (vbs_jct - here.vbst)
            - T4 * vbst_dT
            + T0_dT * (T2 - 1.0)
            + T0 * T2_dT
            + pParam.cisbk * T3_dT;
    }
    T12 = model.divx * here.isbs2;
    Ibs += T12 * vbs_jct;
    Gbs += T12;

    T12_dT = model.divx * isbs2_dT;
    Ibs_dT += T12_dT * vbs_jct;

    // -----------------------------------------------------------*
    // * Charges and Capacitances.
    // *-----------------
    // charge storage elements
    // *  bulk-drain and bulk-source depletion capacitances
    // *  czbd : zero bias drain junction capacitance
    // *  czbs : zero bias source junction capacitance
    // *  czbdsw:zero bias drain junction sidewall capacitance
    // *  czbssw:zero bias source junction sidewall capacitance
    //
    tcjbd = model.tcjbd;
    tcjbs = model.tcjbs;
    tcjbdsw = model.tcjbdsw;
    tcjbssw = model.tcjbssw;
    tcjbdswg = model.tcjbdswg;
    tcjbsswg = model.tcjbsswg;

    czbs = model.cj * here.r#as;
    czbs = czbs * (1.0 + tcjbs * (TTEMP - model.ktnom));
    czbs_dT = (model.cj * here.r#as) * tcjbs;

    czbd = model.cj * here.ad;
    czbd = czbd * (1.0 + tcjbd * (TTEMP - model.ktnom));
    czbd_dT = (model.cj * here.ad) * tcjbd;

    // Source Bulk Junction
    if here.ps > here.weff_nf {
        czbssw = model.cjsw * (here.ps - here.weff_nf);
        czbssw = czbssw * (1.0 + tcjbssw * (TTEMP - model.ktnom));
        czbssw_dT = (model.cjsw * (here.ps - here.weff_nf)) * tcjbssw;

        czbsswg = model.cjswg * here.weff_nf;
        czbsswg = czbsswg * (1.0 + tcjbsswg * (TTEMP - model.ktnom));
        czbsswg_dT = (model.cjswg * here.weff_nf) * tcjbsswg;

        if vbs_jct == 0.0 {
            Qbs = 0.0;
            Qbs_dT = 0.0;
            Capbs = czbs + czbssw + czbsswg;
        } else if vbs_jct < 0.0 {
            if czbs > 0.0 {
                arg = 1.0 - vbs_jct / model.pb;
                if model.mj == 0.5 {
                    sarg = 1.0 / sqrt(arg);
                } else {
                    sarg = Fn_Pow(arg, -model.mj);
                }
                Qbs = model.pb * czbs * (1.0 - arg * sarg) / (1.0 - model.mj);
                Qbs_dT = model.pb * czbs_dT * (1.0 - arg * sarg) / (1.0 - model.mj);
                Capbs = czbs * sarg;
            } else {
                Qbs = 0.0;
                Qbs_dT = 0.0;
                Capbs = 0.0;
            }
            if czbssw > 0.0 {
                arg = 1.0 - vbs_jct / model.pbsw;
                if model.mjsw == 0.5 {
                    sarg = 1.0 / sqrt(arg);
                } else {
                    sarg = Fn_Pow(arg, -model.mjsw);
                }
                Qbs += model.pbsw * czbssw * (1.0 - arg * sarg) / (1.0 - model.mjsw);
                Qbs_dT += model.pbsw * czbssw_dT * (1.0 - arg * sarg) / (1.0 - model.mjsw);
                Capbs += czbssw * sarg;
            }
            if czbsswg > 0.0 {
                arg = 1.0 - vbs_jct / model.pbswg;
                if model.mjswg == 0.5 {
                    sarg = 1.0 / sqrt(arg);
                } else {
                    sarg = Fn_Pow(arg, -model.mjswg);
                }
                Qbs += model.pbswg * czbsswg * (1.0 - arg * sarg) / (1.0 - model.mjswg);
                Qbs_dT += model.pbswg * czbsswg_dT * (1.0 - arg * sarg) / (1.0 - model.mjswg);
                Capbs += czbsswg * sarg;
            }
        } else {
            T1 = czbs + czbssw + czbsswg;
            T1_dT = czbs_dT + czbssw_dT + czbsswg_dT;
            T2 = czbs * model.mj / model.pb
                + czbssw * model.mjsw / model.pbsw
                + czbsswg * model.mjswg / model.pbswg;
            T2_dT = czbs_dT * model.mj / model.pb
                + czbssw_dT * model.mjsw / model.pbsw
                + czbsswg_dT * model.mjswg / model.pbswg;
            Qbs = vbs_jct * (T1 + vbs_jct * 0.5 * T2);
            Qbs_dT = vbs_jct * (T1_dT + vbs_jct * 0.5 * T2_dT);
            Capbs = T1 + vbs_jct * T2;
        }
    } else {
        czbsswg = model.cjswg * here.ps;
        czbsswg = czbsswg * (1.0 + tcjbsswg * (TTEMP - model.ktnom));
        czbsswg_dT = (model.cjswg * here.ps) * tcjbsswg;
        if vbs_jct == 0.0 {
            Qbs = 0.0;
            Qbs_dT = 0.0;
            Capbs = czbs + czbsswg;
        } else if vbs_jct < 0.0 {
            if czbs > 0.0 {
                arg = 1.0 - vbs_jct / model.pb;
                if model.mj == 0.5 {
                    sarg = 1.0 / sqrt(arg);
                } else {
                    sarg = Fn_Pow(arg, -model.mj);
                }
                Qbs = model.pb * czbs * (1.0 - arg * sarg) / (1.0 - model.mj);
                Qbs_dT = model.pb * czbs_dT * (1.0 - arg * sarg) / (1.0 - model.mj);
                Capbs = czbs * sarg;
            } else {
                Qbs = 0.0;
                Qbs_dT = 0.0;
                Capbs = 0.0;
            }
            if czbsswg > 0.0 {
                arg = 1.0 - vbs_jct / model.pbswg;
                if model.mjswg == 0.5 {
                    sarg = 1.0 / sqrt(arg);
                } else {
                    sarg = Fn_Pow(arg, -model.mjswg);
                }
                Qbs += model.pbswg * czbsswg * (1.0 - arg * sarg) / (1.0 - model.mjswg);
                Qbs_dT += model.pbswg * czbsswg_dT * (1.0 - arg * sarg) / (1.0 - model.mjswg);
                Capbs += czbsswg * sarg;
            }
        } else {
            T1 = czbs + czbsswg;
            T1_dT = czbs_dT + czbsswg_dT;
            T2 = czbs * model.mj / model.pb + czbsswg * model.mjswg / model.pbswg;
            T2_dT = czbs_dT * model.mj / model.pb + czbsswg_dT * model.mjswg / model.pbswg;
            Qbs = vbs_jct * (T1 + vbs_jct * 0.5 * T2);
            Qbs_dT = vbs_jct * (T1_dT + vbs_jct * 0.5 * T2_dT);
            Capbs = T1 + vbs_jct * T2;
        }
    }
    // Drain Bulk Junction
    if here.pd > here.weff_nf {
        czbdsw = model.cjsw * (here.pd - here.weff_nf);
        czbdsw = czbdsw * (1.0 + tcjbdsw * (TTEMP - model.ktnom));
        czbdsw_dT = (model.cjsw * (here.pd - here.weff_nf)) * tcjbdsw;

        czbdswg = model.cjswg * here.weff_nf;
        czbdswg = czbdswg * (1.0 + tcjbdswg * (TTEMP - model.ktnom));
        czbdswg_dT = (model.cjswg * here.weff_nf) * tcjbdswg;
        if vbd_jct == 0.0 {
            Qbd = 0.0;
            Qbd_dT = 0.0;
            Capbd = czbd + czbdsw + czbdswg;
        } else if vbd_jct < 0.0 {
            if czbd > 0.0 {
                arg = 1.0 - vbd_jct / model.pb;
                if model.mj == 0.5 {
                    sarg = 1.0 / sqrt(arg);
                } else {
                    sarg = Fn_Pow(arg, -model.mj);
                }
                Qbd = model.pb * czbd * (1.0 - arg * sarg) / (1.0 - model.mj);
                Qbd_dT = model.pb * czbd_dT * (1.0 - arg * sarg) / (1.0 - model.mj);
                Capbd = czbd * sarg;
            } else {
                Qbd = 0.0;
                Qbd_dT = 0.0;
                Capbd = 0.0;
            }
            if czbdsw > 0.0 {
                arg = 1.0 - vbd_jct / model.pbsw;
                if model.mjsw == 0.5 {
                    sarg = 1.0 / sqrt(arg);
                } else {
                    sarg = Fn_Pow(arg, -model.mjsw);
                }
                Qbd += model.pbsw * czbdsw * (1.0 - arg * sarg) / (1.0 - model.mjsw);
                Qbd_dT += model.pbsw * czbdsw_dT * (1.0 - arg * sarg) / (1.0 - model.mjsw);
                Capbd += czbdsw * sarg;
            }
            if czbdswg > 0.0 {
                arg = 1.0 - vbd_jct / model.pbswg;
                if model.mjswg == 0.5 {
                    sarg = 1.0 / sqrt(arg);
                } else {
                    sarg = Fn_Pow(arg, -model.mjswg);
                }
                Qbd += model.pbswg * czbdswg * (1.0 - arg * sarg) / (1.0 - model.mjswg);
                Qbd_dT += model.pbswg * czbdswg_dT * (1.0 - arg * sarg) / (1.0 - model.mjswg);
                Capbd += czbdswg * sarg;
            }
        } else {
            T1 = czbd + czbdsw + czbdswg;
            T1_dT = czbd_dT + czbdsw_dT + czbdswg_dT;
            T2 = czbd * model.mj / model.pb
                + czbdsw * model.mjsw / model.pbsw
                + czbdswg * model.mjswg / model.pbswg;
            T2_dT = czbd_dT * model.mj / model.pb
                + czbdsw_dT * model.mjsw / model.pbsw
                + czbdswg_dT * model.mjswg / model.pbswg;
            Qbd = vbd_jct * (T1 + vbd_jct * 0.5 * T2);
            Qbd_dT = vbd_jct * (T1_dT + vbd_jct * 0.5 * T2_dT);
            Capbd = T1 + vbd_jct * T2;
        }
    } else {
        czbdswg = model.cjswg * here.pd;
        czbdswg = czbdswg * (1.0 + tcjbdswg * (TTEMP - model.ktnom));
        czbdswg_dT = (model.cjswg * here.pd) * tcjbdswg;

        if vbd_jct == 0.0 {
            Qbd = 0.0;
            Qbd_dT = 0.0;
            Capbd = czbd + czbdswg;
        } else if vbd_jct < 0.0 {
            if czbd > 0.0 {
                arg = 1.0 - vbd_jct / model.pb;
                if model.mj == 0.5 {
                    sarg = 1.0 / sqrt(arg);
                } else {
                    sarg = Fn_Pow(arg, -model.mj);
                }
                Qbd = model.pb * czbd * (1.0 - arg * sarg) / (1.0 - model.mj);
                Qbd_dT = model.pb * czbd_dT * (1.0 - arg * sarg) / (1.0 - model.mj);
                Capbd = czbd * sarg;
            } else {
                Qbd = 0.0;
                Qbd_dT = 0.0;
                Capbd = 0.0;
            }
            if czbdswg > 0.0 {
                arg = 1.0 - vbd_jct / model.pbswg;
                if model.mjswg == 0.5 {
                    sarg = 1.0 / sqrt(arg);
                } else {
                    sarg = Fn_Pow(arg, -model.mjswg);
                }
                Qbd += model.pbswg * czbdswg * (1.0 - arg * sarg) / (1.0 - model.mjswg);
                Qbd_dT += model.pbswg * czbdswg_dT * (1.0 - arg * sarg) / (1.0 - model.mjswg);
                Capbd += czbdswg * sarg;
            }
        } else {
            T1 = czbd + czbdswg;
            T1_dT = czbd_dT + czbdswg_dT;
            T2 = czbd * model.mj / model.pb + czbdswg * model.mjswg / model.pbswg;
            T2_dT = czbd_dT * model.mj / model.pb + czbdswg_dT * model.mjswg / model.pbswg;
            Qbd = vbd_jct * (T1 + vbd_jct * 0.5 * T2);
            Qbd_dT = vbd_jct * (T1_dT + vbd_jct * 0.5 * T2_dT);
            Capbd = T1 + vbd_jct * T2;
        }
    }

    // -----------------------------------------------------------*
    // * End of PART-4. (label)
    // *-----------------

    // end_of_part_4:
    //

    // -----------------------------------------------------------*
    // * PART-5: NQS. (label)
    // *-----------------
    if truth(flg_nqs) {
        if ck.integ.is_some() {
            if false {
                tau_dT = 0.0;
                tau_dVbs = tau_dT;
                tau_dVgs = tau_dVbs;
                tau_dVds = tau_dVgs;
                tau = tau_dVds;
                taub_dT = 0.0;
                taub_dVbs = taub_dT;
                taub_dVgs = taub_dVbs;
                taub_dVds = taub_dVgs;
                taub = taub_dVds;
            } else {
                // tau for inversion charge
                if flg_noqi == 0.0 {
                    T12 = model.dly1;
                    T10 = model.dly2;
                    T3 = Lch;
                    T1 = T10 * T12 * T3 * T3;
                    T2 = Mu * VgVt * T12 + T10 * T3 * T3 + small;
                    tau = T1 / T2;
                    T1_dVg = T10 * T12 * 2.0 * T3 * Lch_dVgs;
                    T1_dVd = T10 * T12 * 2.0 * T3 * Lch_dVds;
                    T1_dVb = T10 * T12 * 2.0 * T3 * Lch_dVbs;
                    T1_dT = T10 * T12 * 2.0 * T3 * Lch_dT;

                    T2_dVg =
                        T12 * Mu_dVgs * VgVt + T12 * Mu * VgVt_dVgs + T10 * 2.0 * T3 * Lch_dVgs;
                    T2_dVd =
                        T12 * Mu_dVds * VgVt + T12 * Mu * VgVt_dVds + T10 * 2.0 * T3 * Lch_dVds;
                    T2_dVb =
                        T12 * Mu_dVbs * VgVt + T12 * Mu * VgVt_dVbs + T10 * 2.0 * T3 * Lch_dVbs;
                    T2_dT = T12 * Mu_dT * VgVt + T12 * Mu * VgVt_dT + T10 * 2.0 * T3 * Lch_dT;
                    T4 = 1.0 / T2;
                    tau_dVgs = (T1_dVg - tau * T2_dVg) * T4;
                    tau_dVds = (T1_dVd - tau * T2_dVd) * T4;
                    tau_dVbs = (T1_dVb - tau * T2_dVb) * T4;
                    tau_dT = (T1_dT - tau * T2_dT) * T4;
                } else {
                    tau = model.dly1;
                    tau_dT = 0.0;
                    tau_dVbs = tau_dT;
                    tau_dVds = tau_dVbs;
                    tau_dVgs = tau_dVds;
                }
                T1 = ck.integ.map(|i| i.h[0]).unwrap_or(0.0);

                // tau for bulk charge
                T2 = modelMKS.dly3;
                taub = T2 * Cox;
                taub_dVgs = T2 * Cox_dVg;
                taub_dVds = T2 * Cox_dVd;
                taub_dVbs = T2 * Cox_dVb;
                taub_dT = 0.0;
            }
        } else {
            // !(CKT_mode & MODETRAN)
            tau_dT = 0.0;
            tau_dVbs = tau_dT;
            tau_dVgs = tau_dVbs;
            tau_dVds = tau_dVgs;
            tau = tau_dVds;
            taub_dT = 0.0;
            taub_dVbs = taub_dT;
            taub_dVgs = taub_dVbs;
            taub_dVds = taub_dVgs;
            taub = taub_dVds;
        }
    }
    if truth(flg_nqs) && ck.integ.is_none() {
        // ACNQS

        if flg_noqi == 0.0 {
            T12 = model.dly1;
            T10 = model.dly2;

            T3 = Lch;
            T1 = T12 * T10 * T3 * T3;
            T2 = Mu * VgVt * T12 + T10 * T3 * T3 + small;
            tau = T1 / T2;

            T1_dVg = T10 * T12 * 2.0 * T3 * Lch_dVgs;
            T1_dVd = T10 * T12 * 2.0 * T3 * Lch_dVds;
            T1_dVb = T10 * T12 * 2.0 * T3 * Lch_dVbs;
            T1_dT = T10 * T12 * 2.0 * T3 * Lch_dT;
            T2_dVg = T12 * Mu_dVgs * VgVt + T12 * Mu * VgVt_dVgs + T10 * 2.0 * T3 * Lch_dVgs;
            T2_dVd = T12 * Mu_dVds * VgVt + T12 * Mu * VgVt_dVds + T10 * 2.0 * T3 * Lch_dVds;
            T2_dVb = T12 * Mu_dVbs * VgVt + T12 * Mu * VgVt_dVbs + T10 * 2.0 * T3 * Lch_dVbs;
            T2_dT = T12 * Mu_dT * VgVt + T12 * Mu * VgVt_dT + T10 * 2.0 * T3 * Lch_dT;
            T4 = 1.0 / T2;
            tau_dVgs = (T1_dVg - tau * T2_dVg) * T4;
            tau_dVds = (T1_dVd - tau * T2_dVd) * T4;
            tau_dVbs = (T1_dVb - tau * T2_dVb) * T4;
            tau_dT = (T1_dT - tau * T2_dT) * T4;
        } else {
            tau = model.dly1;
            tau_dT = 0.0;
            tau_dVbs = tau_dT;
            tau_dVds = tau_dVbs;
            tau_dVgs = tau_dVds;
        }
        T2 = modelMKS.dly3;
        taub = T2 * Cox;
        taub_dVgs = T2 * Cox_dVg;
        taub_dVds = T2 * Cox_dVd;
        taub_dVbs = T2 * Cox_dVb;
        taub_dT = 0.0;
    }

    // -----------------------------------------------------------*
    // * End of PART-5. (label)
    // *-----------------
    // end_of_part_5:
    //
    // ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
    // * PART-6: Noise Calculation.
    // *++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++

    // -----------------------------------------------------------*
    // * 1/f noise.
    // *-----------------
    if model.coflick != 0.0 && !(truth(flg_noqi)) {
        NFalp = pParam.nfalp;
        NFtrp = pParam.nftrp;
        Cit = modelMKS.cit;

        T1 = Qn0 / C_QE;
        T2 = (Cox + Qn0 / (Ps0 - Vbscl) + Cit) * beta_inv / C_QE;
        T3 = -2.0E0 * Qi / C_QE / Lch / here.weff_nf - T1;
        if T3 != T1 {
            T4 = 1.0E0 / (T1 + T2) / (T3 + T2)
                + 2.0E0 * NFalp * Ey * Mu / (T3 - T1) * log((T3 + T2) / (T1 + T2))
                + NFalp * Ey * Mu * NFalp * Ey * Mu;
        } else {
            T4 = 1.0 / (T1 + T2) / (T3 + T2)
                + 2.0 * NFalp * Ey * Mu / (T1 + T2)
                + NFalp * Ey * Mu * NFalp * Ey * Mu;
        }
        Nflic = Ids * Ids * NFtrp / (Lch * beta * here.weff_nf) * T4;
    } else {
        Nflic = 0.0;
    }

    // -----------------------------------------------------------*
    // * thermal noise.
    // *-----------------
    if model.cothrml != 0.0 && !(truth(flg_noqi)) {
        Eyd = (Psdl - Ps0) / Lch + small;
        T12 = Muun * Eyd / 1.0e7;
        // note: model->HSMHV_bb = 2 (electron) ;1 (hole)
        if 1.0e0 - epsm10 <= model.bb && model.bb <= 1.0e0 + epsm10 {
            T7 = 1.0e0;
        } else if 2.0e0 - epsm10 <= model.bb && model.bb <= 2.0e0 + epsm10 {
            T7 = T12;
        } else {
            T7 = Fn_Pow(Eyd, model.bb - 1.0e0);
        }
        T8 = T12 * T7;
        T9 = 1.0e0 + T8;
        T10 = Fn_Pow(T9, (-1.0e0 / model.bb - 1.0e0));
        T11 = T9 * T10;
        Mud_hoso = Muun * T11;
        Mu_Ave = (Mu + Mud_hoso) / 2.0;
        // Sid_h = GAMMA * 4.0 * C_KB * model->HSMHV_temp * gds0_h2;
        T0 = Alpha * Alpha;
        Nthrml = here.weff_nf
            * Cox
            * VgVt
            * Mu
            * ((1e0 + 3e0 * Alpha + 6e0 * T0) * Mud_hoso * Mud_hoso
                + (3e0 + 4e0 * Alpha + 3e0 * T0) * Mud_hoso * Mu
                + (6e0 + 3e0 * Alpha + T0) * Mu * Mu)
            / (15e0 * Lch * (1e0 + Alpha) * Mu_Ave * Mu_Ave);
    } else {
        Nthrml = 0e0;
    }

    // ----------------------------------------------------------*
    // * induced gate noise. ( Part 2/3 )
    // *----------------------
    if model.coign != 0.0 && model.cothrml != 0.0 && flg_ign == 1.0 && !(truth(flg_noqi)) {
        sqrtkusaiL = sqrt(kusaiL);
        T2 = VgVt + sqrtkusaiL;
        T3 = kusai00 * kusai00;
        T4 = kusaiL * kusaiL;
        T5 = 42.0e0 * kusai00 * kusaiL;
        T5 += 4.0e0 * (T3 + T4);
        T5 += 20.0e0 * sqrtkusaiL * VgVt * (kusai00 + kusaiL);
        T10 = T2 * T2;
        T10 *= T10;
        kusai_ig = T5 / (T10 * T2);
        // Induced Gate Noise parameter
        gds0_ign = here.weff_nf / Lch * Mu * Cox;
        gds0_h2 = gds0_ign * VgVt;
        GAMMA = Nthrml / gds0_h2;
        T7 = kusai00 + 4.0e0 * VgVt * sqrtkusaiL + kusaiL;
        // cross-correlation coefficient (= Sigid/sqrt(Sig*Sid) )
        crl_f = c_sqrt_15 * kusai00L * T7 / (6.0e0 * T2 * sqrt(GAMMA * T2 * VgVt * T5));
    }

    // -----------------------------------------------------------*
    // * End of PART-6. (label)
    // *-----------------
    // end_of_part_6:
    //

    // ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
    // * PART-7: Evaluation of outputs.
    // *++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
    // -----------------------------------------------------------*
    // * Implicit quantities related to Alpha.
    // *-----------------
    if flg_noqi == 0.0 && VgVt > VgVt_small {
        Delta = fac1 * beta / (2.0 * Xi0p12);
        Pslsat = VgVt / (1.0 + Delta) + Ps0;
    } else {
        Pslsat = 0.0;
    }
    Vdsat = Pslsat - Pb2;
    if Vdsat < 0.0 {
        Vdsat = 0.0;
    }

    // -----------------------------------------------------------*
    // * Evaluate the derivatives w.r.t. external biases.
    // * -> not to be done for the flat and Schur version!
    // *-----------------

    Ids += IdsIBPC;
    Ids_dVbs += IdsIBPC_dVbs;
    Ids_dVds += IdsIBPC_dVds;
    Ids_dVgs += IdsIBPC_dVgs;
    Ids_dT += IdsIBPC_dT;

    // ---------------------------------------------------*
    // * Derivatives of junction diode currents and charges.
    // * - NOTE: These quantities are regarded as functions of
    // *         external biases.
    // * - NOTE: node-base S/D
    // *-----------------
    Gbse = Gbs;
    Gbde = Gbd;
    Capbse = Capbs;
    Capbde = Capbd;

    // ---------------------------------------------------*
    // * Extrapolate quantities if external biases are out of bounds.
    // * -> not necessary here
    // *-----------------

    // -----------------------------------------------------------*
    // * Warn negative conductance.
    // * - T1 ( = d Ids / d Vds ) is the derivative w.r.t. circuit bias.
    // *-----------------
    T1 = ModeNML * Ids_dVds + ModeRVS * (Ids_dVbs + Ids_dVds + Ids_dVgs);

    if flg_info >= 1.0 && (Ids_dVbs < 0.0 || T1 < 0.0 || Ids_dVgs < 0.0) {
        // C2RS printf: printf ( "*** warning(HiSIM): Negative Conductance\n" )
        // C2RS printf: printf ( " type = %d  mode = %d\n" , model.r#type , here.mode )
        // C2RS printf: printf ( " Vbs = %12.5e Vds = %12.5e Vgse= %12.5e\n" , Vbs , Vds , Vgs )
        // C2RS printf: printf ( " Ids_dVbs   = %12.5e\n" , Ids_dVbs )
        // C2RS printf: printf ( " Ids_dVds   = %12.5e\n" , T1 )
        // C2RS printf: printf ( " Ids_dVgs   = %12.5e\n" , Ids_dVgs )
    }

    // -----------------------------------------------------------*
    // * Assign outputs.
    // *-----------------

    // ---------------------------------------------------*
    // * Channel current and conductances.
    // *-----------------
    here.ids = Mfactor * Ids;
    here.dIds_dVdsi = Mfactor * Ids_dVds;
    here.dIds_dVgsi = Mfactor * Ids_dVgs;
    here.dIds_dVbsi = Mfactor * Ids_dVbs;
    here.dIds_dTi = Mfactor * Ids_dT;

    // -------------------------------------*
    // * Intrinsic charges / capacitances.
    // *-----------------
    if truth(flg_nqs) {
        // for flat handling of NQS: the NQS charges are added in hsmhvld
        here.qg = 0.0;
        here.qd = 0.0;
        here.qs = 0.0;

        here.qdp = 0.0;
        here.qsp = 0.0;
        here.dqdp_dVdse = 0.0;
        here.dqdp_dVgse = 0.0;
        here.dqdp_dVbse = 0.0;
        here.dqdp_dTi = 0.0;
        here.dqsp_dVdse = 0.0;
        here.dqsp_dVgse = 0.0;
        here.dqsp_dVbse = 0.0;
        here.dqsp_dTi = 0.0;

        here.dQdi_dVdsi = 0.0;
        here.dQdi_dVgsi = 0.0;
        here.dQdi_dVbsi = 0.0;
        here.dQdi_dTi = 0.0;
        here.dQg_dVdsi = 0.0;
        here.dQg_dVgsi = 0.0;
        here.dQg_dVbsi = 0.0;
        here.dQg_dTi = 0.0;
        here.dQb_dVdsi = 0.0;
        here.dQb_dVgsi = 0.0;
        here.dQb_dVbsi = 0.0;
        here.dQb_dTi = 0.0;

        here.tau = tau;
        here.tau_dVgsi = tau_dVgs;
        here.tau_dVdsi = tau_dVds;
        here.tau_dVbsi = tau_dVbs;
        here.tau_dTi = tau_dT;
        here.taub = taub;
        here.taub_dVgsi = taub_dVgs;
        here.taub_dVdsi = taub_dVds;
        here.taub_dVbsi = taub_dVbs;
        here.taub_dTi = taub_dT;
        here.Xd = Qdrat;
        here.Xd_dVgsi = Qdrat_dVgs;
        here.Xd_dVdsi = Qdrat_dVds;
        here.Xd_dVbsi = Qdrat_dVbs;
        here.Xd_dTi = Qdrat_dT;

        here.Qbulk = Mfactor * Qb;
        here.Qbulk_dVgsi = Mfactor * Qb_dVgs;
        here.Qbulk_dVdsi = Mfactor * Qb_dVds;
        here.Qbulk_dVbsi = Mfactor * Qb_dVbs;
        here.Qbulk_dTi = Mfactor * Qb_dT;
        here.Qi = Mfactor * Qi;
        here.Qi_dVgsi = Mfactor * Qi_dVgs;
        here.Qi_dVdsi = Mfactor * Qi_dVds;
        here.Qi_dVbsi = Mfactor * Qi_dVbs;
        here.Qi_dTi = Mfactor * Qi_dT;
    } else {
        // QS

        here.qg = Mfactor * -(Qb + Qi);
        here.qd = Mfactor * Qd;
        here.qs = Mfactor * (Qi - Qd);
        here.qdp = 0.0;
        here.qsp = 0.0;
        here.dqdp_dVdse = 0.0;
        here.dqdp_dVgse = 0.0;
        here.dqdp_dVbse = 0.0;
        here.dqdp_dTi = 0.0;
        here.dqsp_dVdse = 0.0;
        here.dqsp_dVgse = 0.0;
        here.dqsp_dVbse = 0.0;
        here.dqsp_dTi = 0.0;

        here.dQdi_dVdsi = Mfactor * Qd_dVds;
        here.dQdi_dVgsi = Mfactor * Qd_dVgs;
        here.dQdi_dVbsi = Mfactor * Qd_dVbs;
        here.dQdi_dTi = Mfactor * Qd_dT;
        here.dQg_dVdsi = Mfactor * (-Qb_dVds - Qi_dVds);
        here.dQg_dVgsi = Mfactor * (-Qb_dVgs - Qi_dVgs);
        here.dQg_dVbsi = Mfactor * (-Qb_dVbs - Qi_dVbs);
        here.dQg_dTi = Mfactor * (-Qb_dT - Qi_dT);
        here.dQb_dVdsi = Mfactor * Qb_dVds;
        here.dQb_dVgsi = Mfactor * Qb_dVgs;
        here.dQb_dVbsi = Mfactor * Qb_dVbs;
        here.dQb_dTi = Mfactor * Qb_dT;
    }

    // ---------------------------------------------------*
    // * Add S/D overlap charges/capacitances to intrinsic ones.
    // * - NOTE: This function depends on coadov, a control option.
    // *-----------------
    if model.coadov == 1.0 {
        here.qg += Mfactor * (Qgod + Qgos + Qgbo + Qy - Qovd - Qovs);
        here.qd += Mfactor * (-Qgod - Qy + QbdLD);
        here.qs += Mfactor * (-Qgos + QbsLD);
        here.qdp += Mfactor * (-Qfd - Qgdo + Qovdext);
        here.qsp += Mfactor * (-Qfs - Qgso + Qovsext);

        here.cddo = Mfactor * (-Qgod_dVds - Qy_dVds + QbdLD_dVds);
        here.dQdi_dVdsi += here.cddo;
        here.cdgo = Mfactor * (-Qgod_dVgs - Qy_dVgs + QbdLD_dVgs);
        here.dQdi_dVgsi += here.cdgo;
        here.cdbo = Mfactor * (-Qgod_dVbs - Qy_dVbs + QbdLD_dVbs);
        here.dQdi_dVbsi += here.cdbo;
        here.dQdi_dTi += Mfactor * (-Qgod_dT - Qy_dT + QbdLD_dT);
        here.cgdo = Mfactor * (Qgod_dVds + Qgos_dVds + Qgbo_dVds + Qy_dVds - Qovd_dVds - Qovs_dVds);
        here.dQg_dVdsi += here.cgdo;
        here.cggo = Mfactor * (Qgod_dVgs + Qgos_dVgs + Qgbo_dVgs + Qy_dVgs - Qovd_dVgs - Qovs_dVgs);
        here.dQg_dVgsi += here.cggo;
        here.cgbo = Mfactor * (Qgod_dVbs + Qgos_dVbs + Qgbo_dVbs + Qy_dVbs - Qovd_dVbs - Qovs_dVbs);
        here.dQg_dVbsi += here.cgbo;
        here.dQg_dTi += Mfactor * (Qgod_dT + Qgos_dT + Qgbo_dT + Qy_dT - Qovd_dT - Qovs_dT);
        here.cbdo = Mfactor * (-Qgbo_dVds + QidLD_dVds + QisLD_dVds);
        here.dQb_dVdsi += here.cbdo;
        here.cbgo = Mfactor * (-Qgbo_dVgs + QidLD_dVgs + QisLD_dVgs);
        here.dQb_dVgsi += here.cbgo;
        here.cbbo = Mfactor * (-Qgbo_dVbs + QidLD_dVbs + QisLD_dVbs);
        here.dQb_dVbsi += here.cbbo;
        here.dQb_dTi += Mfactor * (-Qgbo_dT + QidLD_dT + QisLD_dT);
        // for fringing capacitances
        here.dqdp_dVdse += Mfactor * (Cfd - Qgdo_dVdse + Qovdext_dVdse);
        here.dqdp_dVgse += Mfactor * (-Cfd - Qgdo_dVgse + Qovdext_dVgse);
        here.dqdp_dVbse += Mfactor * (-Qgdo_dVbse + Qovdext_dVbse);
        here.dqdp_dTi += Mfactor * (Qovdext_dT);
        here.dqsp_dVdse += Mfactor * (-Qgso_dVdse + Qovsext_dVdse);
        here.dqsp_dVgse += Mfactor * (-Cfs - Qgso_dVgse + Qovsext_dVgse);
        here.dqsp_dVbse += Mfactor * (-Qgso_dVbse + Qovsext_dVbse);
        here.dqsp_dTi += Mfactor * (Qovsext_dT);
    }
    here.dQsi_dVdsi = -(here.dQdi_dVdsi + here.dQg_dVdsi + here.dQb_dVdsi);
    here.dQsi_dVgsi = -(here.dQdi_dVgsi + here.dQg_dVgsi + here.dQb_dVgsi);
    here.dQsi_dVbsi = -(here.dQdi_dVbsi + here.dQg_dVbsi + here.dQb_dVbsi);
    here.dQsi_dTi = -(here.dQdi_dTi + here.dQg_dTi + here.dQb_dTi);

    // ---------------------------------------------------*
    // * Substrate/gate/leak currents.
    // *-----------------

    here.isub = Mfactor * Isub;
    here.dIsub_dVdsi = Mfactor * Isub_dVds;
    here.dIsub_dVgsi = Mfactor * Isub_dVgs;
    here.dIsub_dVbsi = Mfactor * Isub_dVbs;
    here.dIsub_dTi = Mfactor * Isub_dT;
    here.dIsub_dVdse = Mfactor * Isub_dVdse;
    here.igb = Mfactor * -Igb;
    here.dIgb_dVdsi = -Mfactor * Igb_dVds;
    here.dIgb_dVgsi = -Mfactor * Igb_dVgs;
    here.dIgb_dVbsi = -Mfactor * Igb_dVbs;
    here.dIgb_dTi = -Mfactor * Igb_dT;

    if here.mode == HiSIM_NORMAL_MODE {
        here.igd = Mfactor * (model.glpart1 * Igate - Igd);
    } else {
        here.igd = Mfactor * ((1.0e0 - model.glpart1) * Igate - Igs);
    }
    if here.mode == HiSIM_NORMAL_MODE {
        here.igs = Mfactor * ((1.0e0 - model.glpart1) * Igate - Igs);
    } else {
        here.igs = Mfactor * (model.glpart1 * Igate - Igd);
    }

    // note: here->HSMHV_igd and here->HSMHV_igs are already subjected to mode handling,
    // while the following derivatives here->HSMHV_dIgd_dVdsi, ... are not!
    here.dIgd_dVdsi = Mfactor * (model.glpart1 * Igate_dVds - Igd_dVds);
    here.dIgd_dVgsi = Mfactor * (model.glpart1 * Igate_dVgs - Igd_dVgs);
    here.dIgd_dVbsi = Mfactor * (model.glpart1 * Igate_dVbs - Igd_dVbs);
    here.dIgd_dTi = Mfactor * (model.glpart1 * Igate_dT - Igd_dT);
    here.dIgs_dVdsi = Mfactor * ((1.0 - model.glpart1) * Igate_dVds - Igs_dVds);
    here.dIgs_dVgsi = Mfactor * ((1.0 - model.glpart1) * Igate_dVgs - Igs_dVgs);
    here.dIgs_dVbsi = Mfactor * ((1.0 - model.glpart1) * Igate_dVbs - Igs_dVbs);
    here.dIgs_dTi = Mfactor * ((1.0 - model.glpart1) * Igate_dT - Igs_dT);
    here.igidl = Mfactor * Igidl;
    here.dIgidl_dVdsi = Mfactor * Igidl_dVds;
    here.dIgidl_dVgsi = Mfactor * Igidl_dVgs;
    here.dIgidl_dVbsi = Mfactor * Igidl_dVbs;
    here.dIgidl_dTi = Mfactor * Igidl_dT;
    here.igisl = Mfactor * Igisl;
    here.dIgisl_dVdsi = Mfactor * Igisl_dVds;
    here.dIgisl_dVgsi = Mfactor * Igisl_dVgs;
    here.dIgisl_dVbsi = Mfactor * Igisl_dVbs;
    here.dIgisl_dTi = Mfactor * Igisl_dT;
    // ---------------------------------------------------*
    // * Von, Vdsat.
    // *-----------------
    here.von = Vth;
    here.vdsat = Vdsat;

    // ---------------------------------------------------*
    // * Junction diode.
    // *-----------------
    here.ibs = Mfactor * Ibs;
    here.ibd = Mfactor * Ibd;
    here.gbs = Mfactor * Gbse;
    here.gbd = Mfactor * Gbde;
    ck.st.s[0][here.s_qbs] = Mfactor * Qbs;
    ck.st.s[0][here.s_qbd] = Mfactor * Qbd;
    here.capbs = Mfactor * Capbse;
    here.capbd = Mfactor * Capbde;

    here.gbdT = Mfactor * Ibd_dT;
    here.gbsT = Mfactor * Ibs_dT;
    here.gcbdT = Mfactor * Qbd_dT;
    here.gcbsT = Mfactor * Qbs_dT;

    // ---------------------------------------------------*
    // * Add Gjmin (gmin).
    // *-----------------
    here.ibs += Mfactor * Gjmin * vbs_jct;
    here.ibd += Mfactor * Gjmin * vbd_jct;
    here.gbs += Mfactor * Gjmin;
    here.gbd += Mfactor * Gjmin;
    // -----------------------------------------------------------*
    // * Warn floating-point exceptions.
    // * - Function finite() in libm is called.
    // * - Go to start with info==5.
    // *-----------------
    T1 = here.ids + here.dIds_dVdsi + here.dIds_dVgsi + here.dIds_dVbsi;
    T1 = T1 + here.qd - (here.dQdi_dVdsi + here.dQdi_dVgsi + here.dQdi_dVbsi);
    if !(T1.is_finite()) {
        flg_err = 1.0;
        // C2RS printf: fprintf ( stderr , "*** warning(HiSIM): FP-exception (PART-1)\n" )
        if flg_info >= 1.0 {
            // C2RS printf: printf ( "*** warning(HiSIM): FP-exception\n" )
            // C2RS printf: printf ( "Ids   = %e\n" , here.ids )
            // C2RS printf: printf ( "Gmbs  = %e\n" , here.dIds_dVbsi )
            // C2RS printf: printf ( "Gds   = %e\n" , here.dIds_dVdsi )
            // C2RS printf: printf ( "Gm    = %e\n" , here.dIds_dVgsi )
            // C2RS printf: printf ( "Qd    = %e\n" , here.qd )
            // C2RS printf: printf ( "Cds   = %e\n" , - ( here.dQdi_dVdsi + here.dQdi_dVgsi + here.dQdi_dVbsi ) )
        }
    }
    T1 = here.isub + here.dIsub_dVbsi + here.dIsub_dVdsi + here.dIsub_dVgsi;
    if !(T1.is_finite()) {
        flg_err = 1.0;
        // C2RS printf: fprintf ( stderr , "*** warning(HiSIM): FP-exception (PART-2)\n" )
        if flg_info >= 1.0 {
            // C2RS printf: printf ( "*** warning(HiSIM): FP-exception\n" )
        }
    }
    T1 = here.dQg_dVdsi + here.dQg_dVgsi + here.dQg_dVbsi;
    if !(T1.is_finite()) {
        flg_err = 1.0;
        // C2RS printf: fprintf ( stderr , "*** warning(HiSIM): FP-exception (PART-3)\n" )
        if flg_info >= 1.0 {
            // C2RS printf: printf ( "*** warning(HiSIM): FP-exception\n" )
        }
    }
    T1 = here.ibs + here.ibd + here.gbs + here.gbd;
    T1 = T1 + ck.st.s[0][here.s_qbs] + ck.st.s[0][here.s_qbd] + here.capbs + here.capbd;
    if !(T1.is_finite()) {
        flg_err = 1.0;
        // C2RS printf: fprintf ( stderr , "*** warning(HiSIM): FP-exception (PART-4)\n" )
        if flg_info >= 1.0 {
            // C2RS printf: printf ( "*** warning(HiSIM): FP-exception\n" )
        }
    }

    // -----------------------------------------------------------*
    // * Exit for error case.
    // *-----------------
    if flg_err != 0.0 {
        // C2RS printf: fprintf ( stderr , "----- bias information (HiSIM)\n" )
        // C2RS printf: fprintf ( stderr , "name: %s\n" , here.name )
        // C2RS printf: fprintf ( stderr , "states: %d\n" , here.states )
        // C2RS printf: fprintf ( stderr , "Vdse= %.3e Vgse=%.3e Vbse=%.3e\n" , Vdse , Vgse , Vbse )
        // C2RS printf: fprintf ( stderr , "Vdsi= %.3e Vgsi=%.3e Vbsi=%.3e\n" , Vds , Vgs , Vbs )
        // C2RS printf: fprintf ( stderr , "vbs_jct= %12.5e vbd_jct= %12.5e\n" , vbs_jct , vbd_jct )
        // C2RS printf: fprintf ( stderr , "vd= %.3e vs= %.3e vdp= %.3e vgp= %.3e vbp= %.3e vsp= %.3e\n" , xo[here.dNode] , xo[here.sNode] , xo[here.dNodePrime] , xo[here.gNodePrime] , xo[here.bNodePrime] , xo[here.sNodePrim
        // C2RS printf: fprintf ( stderr , "----- bias information (end)\n" )
        return Err(format!("{}: HiSIM_HV evaluation error", here.name_str()));
    }

    // -----------------------------------------------------------*
    // * Noise.
    // *-----------------
    here.noiflick = Mfactor * Nflic;
    here.noithrml = Mfactor * Nthrml;

    // ----------------------------------------------------------*
    // * induced gate noise. ( Part 3/3 )
    // *----------------------
    if model.coign != 0.0 && model.cothrml != 0.0 && flg_ign == 1.0 && !(truth(flg_noqi)) {
        T0 = Cox_small * Cox * here.weff_nf * Leff;
        T1 = -(here.dQg_dVdsi + here.dQg_dVgsi + here.dQg_dVbsi) / Mfactor;
        // NQS case is not supported.
        if -T1 > T0 {
            Nign0 = c_16o135 * C_QE * beta_inv * T1 * T1 / gds0_ign;
            if kusai00L > epsm10 && Vds > epsm10 {
                MuModA = Muun / Mu;
                MuModB = (Muun / Mud_hoso - MuModA) / Vds;
                correct_w1 = MuModA
                    + C_2o3 * MuModB * (kusai00 + VgVt * sqrtkusaiL + kusaiL) / (VgVt + sqrtkusaiL);
            } else {
                correct_w1 = Muun / Mud_hoso;
            }
            here.noiigate = Mfactor * Nign0 * kusai_ig * correct_w1;
            here.noicross = crl_f;
            if here.noiigate < 0.0 {
                here.noiigate = 0.0e0;
            }
        } else {
            here.noiigate = 0.0e0;
            here.noicross = 0.0e0;
        }
    } else {
        here.noiigate = 0.0e0;
        here.noicross = 0.0e0;
    }
    // -----------------------------------------------------------*
    // * Store values for next calculation.
    // *-----------------

    // Internal biases
    if here.called >= 1.0 {
        here.vbsc_prv2 = here.vbsc_prv;
        here.vdsc_prv2 = here.vdsc_prv;
        here.vgsc_prv2 = here.vgsc_prv;
        here.mode_prv2 = here.mode_prv;
    }
    here.vbsc_prv = Vbs;
    here.vdsc_prv = Vds;
    here.vgsc_prv = Vgs;
    here.mode_prv = here.mode;
    here.temp_prv = TTEMP;
    // Surface potentials and derivatives w.r.t. internal biases
    if here.called >= 1.0 {
        here.ps0_prv2 = here.ps0_prv;
        here.ps0_dvbs_prv2 = here.ps0_dvbs_prv;
        here.ps0_dvds_prv2 = here.ps0_dvds_prv;
        here.ps0_dvgs_prv2 = here.ps0_dvgs_prv;
        here.pds_prv2 = here.pds_prv;
        here.pds_dvbs_prv2 = here.pds_dvbs_prv;
        here.pds_dvds_prv2 = here.pds_dvds_prv;
        here.pds_dvgs_prv2 = here.pds_dvgs_prv;
    }

    here.ps0_prv = Ps0;
    here.ps0_dvbs_prv = Ps0_dVbs;
    here.ps0_dvds_prv = Ps0_dVds;
    here.ps0_dvgs_prv = Ps0_dVgs;
    here.ps0_dtemp_prv = Ps0_dT;
    here.pds_prv = Pds;
    here.pds_dvbs_prv = Pds_dVbs;
    here.pds_dvds_prv = Pds_dVds;
    here.pds_dvgs_prv = Pds_dVgs;
    here.pds_dtemp_prv = Pds_dT;

    // derivatives of channel current w.r.t. external bias (only due to Ra-dependencies!)
    here.dIds_dVdse = Ids_dRa * Ra_dVdse * Mfactor;
    here.dIds_dVgse = Ids_dRa * Ra_dVgse * Mfactor;
    here.dIds_dVbse = Ids_dRa * Ra_dVbse * Mfactor;

    if VdseModeNML > 0.0 {
        here.Rd = Rd / Mfactor;
        here.dRd_dVdse = Rd_dVdse / Mfactor;
        here.dRd_dVgse = Rd_dVgse / Mfactor;
        here.dRd_dVbse = Rd_dVbse / Mfactor;
        here.dRd_dVsubs = Rd_dVsubs / Mfactor;
        here.dRd_dTi = Rd_dT / Mfactor;
        here.Rs = Rs / Mfactor;
        here.dRs_dVdse = Rs_dVdse / Mfactor;
        here.dRs_dVgse = Rs_dVgse / Mfactor;
        here.dRs_dVbse = Rs_dVbse / Mfactor;
        here.dRs_dVsubs = Rs_dVsubs / Mfactor;
        here.dRs_dTi = Rs_dT / Mfactor;
    } else {
        here.Rd = Rs / Mfactor;
        here.dRd_dVdse = -(Rs_dVdse + Rs_dVgse + Rs_dVbse) / Mfactor;
        here.dRd_dVgse = Rs_dVgse / Mfactor;
        here.dRd_dVbse = Rs_dVbse / Mfactor;
        here.dRd_dVsubs = Rs_dVsubs / Mfactor;
        here.dRd_dTi = Rs_dT / Mfactor;
        here.Rs = Rd / Mfactor;
        here.dRs_dVdse = -(Rd_dVdse + Rd_dVgse + Rd_dVbse) / Mfactor;
        here.dRs_dVgse = Rd_dVgse / Mfactor;
        here.dRs_dVbse = Rd_dVbse / Mfactor;
        here.dRs_dVsubs = Rd_dVsubs / Mfactor;
        here.dRs_dTi = Rd_dT / Mfactor;
    }
    // Clamping to Res_min
    if here.Rd < Res_min {
        here.Rd = Res_min;
        here.dRd_dVdse = 0.0;
        here.dRd_dVgse = 0.0;
        here.dRd_dVbse = 0.0;
        here.dRd_dVsubs = 0.0;
        here.dRd_dTi = 0.0;
    }
    if here.Rs < Res_min {
        here.Rs = Res_min;
        here.dRs_dVdse = 0.0;
        here.dRs_dVgse = 0.0;
        here.dRs_dVbse = 0.0;
        here.dRs_dVsubs = 0.0;
        here.dRs_dTi = 0.0;
    }

    // -----------------------------------------------------------*
    // * End of PART-7. (label)
    // *-----------------
    // end_of_part_7:
    //
    // -----------------------------------------------------------*
    // * Bottom of hsmhveval.
    // *-----------------

    Ok(())
}
