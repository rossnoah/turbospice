//! HiSIM_HV 1.2.1 small-signal load (`hsmhvacld.c`).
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

use num_complex::Complex64;

use super::H;
use super::defs::*;
use crate::devices::bsim_common::*;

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

/// Stamp the small-signal admittances of one instance (from the stamps
/// saved by the last load).
pub fn ac_load(model: &Model, here: &Inst, h: &H, omega: f64, mat: &mut [Complex64]) {
    let mut flg_nqs: f64 = 0.0;
    let mut flg_subNode: f64 = 0.0;
    flg_nqs = model.conqs;
    flg_subNode = here.subNode as f64;
    // if flg_subNode > 0, external(/internal) substrate node exists

    // stamp matrix
    // drain
    mat[h.DdPtr] += here.ydc_d[dNode];
    mat[h.DdPtr] += Complex64::new(0.0, omega * here.ydyn_d[dNode]);
    mat[h.DdpPtr] += here.ydc_d[dNodePrime];
    mat[h.DdpPtr] += Complex64::new(0.0, omega * here.ydyn_d[dNodePrime]);
    mat[h.DgpPtr] += here.ydc_d[gNodePrime];
    mat[h.DgpPtr] += Complex64::new(0.0, omega * here.ydyn_d[gNodePrime]);
    mat[h.DsPtr] += here.ydc_d[sNode];
    mat[h.DsPtr] += Complex64::new(0.0, omega * here.ydyn_d[sNode]);
    mat[h.DbpPtr] += here.ydc_d[bNodePrime];
    mat[h.DbpPtr] += Complex64::new(0.0, omega * here.ydyn_d[bNodePrime]);
    mat[h.DdbPtr] += here.ydc_d[dbNode];
    mat[h.DdbPtr] += Complex64::new(0.0, omega * here.ydyn_d[dbNode]);
    if flg_subNode > 0.0 {
        mat[h.DsubPtr] += here.ydc_d[subNode];
    }
    if (here.tempNode as f64) > 0.0 {
        mat[h.DtempPtr] += model.r#type * here.ydc_d[tempNode];
        mat[h.DtempPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_d[tempNode]);
    }

    // drain prime
    mat[h.DPdPtr] += here.ydc_dP[dNode];
    mat[h.DPdPtr] += Complex64::new(0.0, omega * here.ydyn_dP[dNode]);
    mat[h.DPdpPtr] += here.ydc_dP[dNodePrime];
    mat[h.DPdpPtr] += Complex64::new(0.0, omega * here.ydyn_dP[dNodePrime]);
    mat[h.DPgpPtr] += here.ydc_dP[gNodePrime];
    mat[h.DPgpPtr] += Complex64::new(0.0, omega * here.ydyn_dP[gNodePrime]);
    mat[h.DPsPtr] += here.ydc_dP[sNode];
    mat[h.DPsPtr] += Complex64::new(0.0, omega * here.ydyn_dP[sNode]);
    mat[h.DPspPtr] += here.ydc_dP[sNodePrime];
    mat[h.DPspPtr] += Complex64::new(0.0, omega * here.ydyn_dP[sNodePrime]);
    mat[h.DPbpPtr] += here.ydc_dP[bNodePrime];
    mat[h.DPbpPtr] += Complex64::new(0.0, omega * here.ydyn_dP[bNodePrime]);
    if flg_subNode > 0.0 {
        mat[h.DPsubPtr] += here.ydc_dP[subNode];
    }
    if (here.tempNode as f64) > 0.0 {
        mat[h.DPtempPtr] += model.r#type * here.ydc_dP[tempNode];
        mat[h.DPtempPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_dP[tempNode]);
    }
    if truth(flg_nqs) {
        mat[h.DPqiPtr] += model.r#type * here.ydc_dP[qiNode];
        mat[h.DPqiPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_dP[qiNode]);
    }

    // gate
    mat[h.GgPtr] += here.ydc_g[gNode];
    mat[h.GgPtr] += Complex64::new(0.0, omega * here.ydyn_g[gNode]);
    mat[h.GgpPtr] += here.ydc_g[gNodePrime];
    mat[h.GgpPtr] += Complex64::new(0.0, omega * here.ydyn_g[gNodePrime]);
    // gate prime
    mat[h.GPdPtr] += here.ydc_gP[dNode];
    mat[h.GPdPtr] += Complex64::new(0.0, omega * here.ydyn_gP[dNode]);
    mat[h.GPdpPtr] += here.ydc_gP[dNodePrime];
    mat[h.GPdpPtr] += Complex64::new(0.0, omega * here.ydyn_gP[dNodePrime]);
    mat[h.GPgPtr] += here.ydc_gP[gNode];
    mat[h.GPgPtr] += Complex64::new(0.0, omega * here.ydyn_gP[gNode]);
    mat[h.GPgpPtr] += here.ydc_gP[gNodePrime];
    mat[h.GPgpPtr] += Complex64::new(0.0, omega * here.ydyn_gP[gNodePrime]);
    mat[h.GPsPtr] += here.ydc_gP[sNode];
    mat[h.GPsPtr] += Complex64::new(0.0, omega * here.ydyn_gP[sNode]);
    mat[h.GPspPtr] += here.ydc_gP[sNodePrime];
    mat[h.GPspPtr] += Complex64::new(0.0, omega * here.ydyn_gP[sNodePrime]);
    mat[h.GPbpPtr] += here.ydc_gP[bNodePrime];
    mat[h.GPbpPtr] += Complex64::new(0.0, omega * here.ydyn_gP[bNodePrime]);
    if (here.tempNode as f64) > 0.0 {
        mat[h.GPtempPtr] += model.r#type * here.ydc_gP[tempNode];
        mat[h.GPtempPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_gP[tempNode]);
    }
    if truth(flg_nqs) {
        mat[h.GPqiPtr] += model.r#type * here.ydc_gP[qiNode];
        mat[h.GPqiPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_gP[qiNode]);
        mat[h.GPqbPtr] += model.r#type * here.ydc_gP[qbNode];
        mat[h.GPqbPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_gP[qbNode]);
    }

    // source
    mat[h.SdPtr] += here.ydc_s[dNode];
    mat[h.SdPtr] += Complex64::new(0.0, omega * here.ydyn_s[dNode]);
    mat[h.SgpPtr] += here.ydc_s[gNodePrime];
    mat[h.SgpPtr] += Complex64::new(0.0, omega * here.ydyn_s[gNodePrime]);
    mat[h.SsPtr] += here.ydc_s[sNode];
    mat[h.SsPtr] += Complex64::new(0.0, omega * here.ydyn_s[sNode]);
    mat[h.SspPtr] += here.ydc_s[sNodePrime];
    mat[h.SspPtr] += Complex64::new(0.0, omega * here.ydyn_s[sNodePrime]);
    mat[h.SbpPtr] += here.ydc_s[bNodePrime];
    mat[h.SbpPtr] += Complex64::new(0.0, omega * here.ydyn_s[bNodePrime]);
    mat[h.SsbPtr] += here.ydc_s[sbNode];
    mat[h.SsbPtr] += Complex64::new(0.0, omega * here.ydyn_s[sbNode]);
    if flg_subNode > 0.0 {
        mat[h.SsubPtr] += here.ydc_s[subNode];
    }
    if (here.tempNode as f64) > 0.0 {
        mat[h.StempPtr] += model.r#type * here.ydc_s[tempNode];
        mat[h.StempPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_s[tempNode]);
    }
    // source prime
    mat[h.SPdPtr] += here.ydc_sP[dNode];
    mat[h.SPdPtr] += Complex64::new(0.0, omega * here.ydyn_sP[dNode]);
    mat[h.SPdpPtr] += here.ydc_sP[dNodePrime];
    mat[h.SPdpPtr] += Complex64::new(0.0, omega * here.ydyn_sP[dNodePrime]);
    mat[h.SPgpPtr] += here.ydc_sP[gNodePrime];
    mat[h.SPgpPtr] += Complex64::new(0.0, omega * here.ydyn_sP[gNodePrime]);
    mat[h.SPsPtr] += here.ydc_sP[sNode];
    mat[h.SPsPtr] += Complex64::new(0.0, omega * here.ydyn_sP[sNode]);
    mat[h.SPspPtr] += here.ydc_sP[sNodePrime];
    mat[h.SPspPtr] += Complex64::new(0.0, omega * here.ydyn_sP[sNodePrime]);
    mat[h.SPbpPtr] += here.ydc_sP[bNodePrime];
    mat[h.SPbpPtr] += Complex64::new(0.0, omega * here.ydyn_sP[bNodePrime]);
    if flg_subNode > 0.0 {
        mat[h.SPsubPtr] += here.ydc_sP[subNode];
    }
    if (here.tempNode as f64) > 0.0 {
        mat[h.SPtempPtr] += model.r#type * here.ydc_sP[tempNode];
        mat[h.SPtempPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_sP[tempNode]);
    }
    if truth(flg_nqs) {
        mat[h.SPqiPtr] += model.r#type * here.ydc_sP[qiNode];
        mat[h.SPqiPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_sP[qiNode]);
    }
    // bulk prime
    mat[h.BPdpPtr] += here.ydc_bP[dNodePrime];
    mat[h.BPdpPtr] += Complex64::new(0.0, omega * here.ydyn_bP[dNodePrime]);
    mat[h.BPgpPtr] += here.ydc_bP[gNodePrime];
    mat[h.BPgpPtr] += Complex64::new(0.0, omega * here.ydyn_bP[gNodePrime]);
    mat[h.BPspPtr] += here.ydc_bP[sNodePrime];
    mat[h.BPspPtr] += Complex64::new(0.0, omega * here.ydyn_bP[sNodePrime]);
    mat[h.BPbpPtr] += here.ydc_bP[bNodePrime];
    mat[h.BPbpPtr] += Complex64::new(0.0, omega * here.ydyn_bP[bNodePrime]);
    mat[h.BPbPtr] += here.ydc_bP[bNode];
    mat[h.BPbPtr] += Complex64::new(0.0, omega * here.ydyn_bP[bNode]);
    mat[h.BPdbPtr] += here.ydc_bP[dbNode];
    mat[h.BPdbPtr] += Complex64::new(0.0, omega * here.ydyn_bP[dbNode]);
    mat[h.BPsbPtr] += here.ydc_bP[sbNode];
    mat[h.BPsbPtr] += Complex64::new(0.0, omega * here.ydyn_bP[sbNode]);
    if (here.tempNode as f64) > 0.0 {
        mat[h.BPtempPtr] += model.r#type * here.ydc_bP[tempNode];
        mat[h.BPtempPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_bP[tempNode]);
    }
    if truth(flg_nqs) {
        mat[h.BPqbPtr] += model.r#type * here.ydc_bP[qbNode];
        mat[h.BPqbPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_bP[qbNode]);
    }
    // bulk
    mat[h.BbpPtr] += here.ydc_b[bNodePrime];
    mat[h.BbpPtr] += Complex64::new(0.0, omega * here.ydyn_b[bNodePrime]);
    mat[h.BbPtr] += here.ydc_b[bNode];
    mat[h.BbPtr] += Complex64::new(0.0, omega * here.ydyn_b[bNode]);

    // drain bulk
    mat[h.DBdPtr] += here.ydc_db[dNode];
    mat[h.DBdPtr] += Complex64::new(0.0, omega * here.ydyn_db[dNode]);
    mat[h.DBbpPtr] += here.ydc_db[bNodePrime];
    mat[h.DBbpPtr] += Complex64::new(0.0, omega * here.ydyn_db[bNodePrime]);
    mat[h.DBdbPtr] += here.ydc_db[dbNode];
    mat[h.DBdbPtr] += Complex64::new(0.0, omega * here.ydyn_db[dbNode]);
    if (here.tempNode as f64) > 0.0 {
        mat[h.DBtempPtr] += model.r#type * here.ydc_db[tempNode];
        mat[h.DBtempPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_db[tempNode]);
    }
    // source bulk
    mat[h.SBsPtr] += here.ydc_sb[sNode];
    mat[h.SBsPtr] += Complex64::new(0.0, omega * here.ydyn_sb[sNode]);
    mat[h.SBbpPtr] += here.ydc_sb[bNodePrime];
    mat[h.SBbpPtr] += Complex64::new(0.0, omega * here.ydyn_sb[bNodePrime]);
    mat[h.SBsbPtr] += here.ydc_sb[sbNode];
    mat[h.SBsbPtr] += Complex64::new(0.0, omega * here.ydyn_sb[sbNode]);
    if (here.tempNode as f64) > 0.0 {
        mat[h.SBtempPtr] += model.r#type * here.ydc_sb[tempNode];
        mat[h.SBtempPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_sb[tempNode]);
    }
    // temp
    if (here.tempNode as f64) > 0.0 {
        mat[h.TempdPtr] += model.r#type * here.ydc_t[dNode];
        mat[h.TempdPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_t[dNode]);
        mat[h.TempdpPtr] += model.r#type * here.ydc_t[dNodePrime];
        mat[h.TempdpPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_t[dNodePrime]);
        mat[h.TempgpPtr] += model.r#type * here.ydc_t[gNodePrime];
        mat[h.TempgpPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_t[gNodePrime]);
        mat[h.TempsPtr] += model.r#type * here.ydc_t[sNode];
        mat[h.TempsPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_t[sNode]);
        mat[h.TempspPtr] += model.r#type * here.ydc_t[sNodePrime];
        mat[h.TempspPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_t[sNodePrime]);
        mat[h.TempbpPtr] += model.r#type * here.ydc_t[bNodePrime];
        mat[h.TempbpPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_t[bNodePrime]);
        mat[h.TemptempPtr] += here.ydc_t[tempNode];
        mat[h.TemptempPtr] += Complex64::new(0.0, omega * here.ydyn_t[tempNode]);
    }
    // additional entries for flat nqs handling
    if truth(flg_nqs) {
        // qi
        mat[h.QIdpPtr] += model.r#type * here.ydc_qi[dNodePrime];
        mat[h.QIdpPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_qi[dNodePrime]);
        mat[h.QIgpPtr] += model.r#type * here.ydc_qi[gNodePrime];
        mat[h.QIgpPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_qi[gNodePrime]);
        mat[h.QIspPtr] += model.r#type * here.ydc_qi[sNodePrime];
        mat[h.QIspPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_qi[sNodePrime]);
        mat[h.QIbpPtr] += model.r#type * here.ydc_qi[bNodePrime];
        mat[h.QIbpPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_qi[bNodePrime]);
        mat[h.QIqiPtr] += here.ydc_qi[qiNode];
        mat[h.QIqiPtr] += Complex64::new(0.0, omega * here.ydyn_qi[qiNode]);
        if (here.tempNode as f64) > 0.0 {
            mat[h.QItempPtr] += here.ydc_qi[tempNode];
            mat[h.QItempPtr] += Complex64::new(0.0, omega * here.ydyn_qi[tempNode]);
        }

        // qb
        mat[h.QBdpPtr] += model.r#type * here.ydc_qb[dNodePrime];
        mat[h.QBdpPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_qb[dNodePrime]);
        mat[h.QBgpPtr] += model.r#type * here.ydc_qb[gNodePrime];
        mat[h.QBgpPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_qb[gNodePrime]);
        mat[h.QBspPtr] += model.r#type * here.ydc_qb[sNodePrime];
        mat[h.QBspPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_qb[sNodePrime]);
        mat[h.QBbpPtr] += model.r#type * here.ydc_qb[bNodePrime];
        mat[h.QBbpPtr] += Complex64::new(0.0, model.r#type * omega * here.ydyn_qb[bNodePrime]);
        mat[h.QBqbPtr] += here.ydc_qb[qbNode];
        mat[h.QBqbPtr] += Complex64::new(0.0, omega * here.ydyn_qb[qbNode]);
        if (here.tempNode as f64) > 0.0 {
            mat[h.QBtempPtr] += here.ydc_qb[tempNode];
            mat[h.QBtempPtr] += Complex64::new(0.0, omega * here.ydyn_qb[tempNode]);
        }
    }
}
