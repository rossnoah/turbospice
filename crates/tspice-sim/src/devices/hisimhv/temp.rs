//! HiSIM_HV 1.2.1 temperature dependence (`hsmhvtemp.c` with `hsmhvtemp_eval.h`).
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
use crate::devices::bsim_common::*;

/// Model part of `HSMHVtemp`.
pub fn temp_model(model: &mut Model) {
    model.vcrit = CONSTvt0 * log(CONSTvt0 / (CONSTroot2 * 1.0e-14));

    // Quantum Mechanical Effect
    if model.qme1 == 0.0 && model.qme3 == 0.0 || model.qme2 == 0.0 {
        model.flg_qme = 0.0;
    } else {
        model.flg_qme = 1.0;
        model.qme12 = model.qme1 / (model.qme2 * model.qme2);
    }
}

/// Instance part of `HSMHVtemp` at the circuit temperature `ckt_temp` (K).
pub fn temp_inst(
    model: &Model,
    modelMKS: &ModelMks,
    here: &mut Inst,
    pParam: &mut Binning,
    hereMKS: &mut HereMks,
    ckt_temp: f64,
) -> Result<(), String> {
    let mut Eg: f64 = 0.0;
    let mut Eg_dT: f64 = 0.0;
    let mut LG: f64 = 0.0;
    let mut Leff: f64 = 0.0;
    let mut Lgate: f64 = 0.0;
    let mut Lod_half: f64 = 0.0;
    let mut Lod_half_ref: f64 = 0.0;
    let mut Nin: f64 = 0.0;
    let mut Nin_dT: f64 = 0.0;
    let mut Npext: f64 = 0.0;
    let mut Nsub: f64 = 0.0;
    let mut Nsubb: f64 = 0.0;
    let mut Nsubpp: f64 = 0.0;
    let mut Nsubps: f64 = 0.0;
    let mut Pb2_dT: f64 = 0.0;
    let mut Rd0_dT: f64 = 0.0;
    let mut Rdvd_dT: f64 = 0.0;
    let mut Rs0_dT: f64 = 0.0;
    let mut Rsvd_dT: f64 = 0.0;
    let mut T0: f64 = 0.0;
    let mut T0_dT: f64 = 0.0;
    let mut T1: f64 = 0.0;
    let mut T1_dT: f64 = 0.0;
    let mut T2: f64 = 0.0;
    let mut T2_dT: f64 = 0.0;
    let mut T3: f64 = 0.0;
    let mut T3_dT: f64 = 0.0;
    let mut T4: f64 = 0.0;
    let mut T5: f64 = 0.0;
    let mut T6: f64 = 0.0;
    let mut T7: f64 = 0.0;
    let mut TTEMP: f64 = 0.0;
    let mut TTEMP0: f64 = 0.0;
    let mut Tdiff: f64 = 0.0;
    let mut Tdiff0: f64 = 0.0;
    let mut Tdiff0_2: f64 = 0.0;
    let mut Tdiff_2: f64 = 0.0;
    let mut Vmax_dT: f64 = 0.0;
    let mut WG: f64 = 0.0;
    let mut WL: f64 = 0.0;
    let mut Weff: f64 = 0.0;
    let mut Wgate: f64 = 0.0;
    let mut beta: f64 = 0.0;
    let mut beta_dT: f64 = 0.0;
    let mut beta_inv_dT: f64 = 0.0;
    let mut cnst0_dT: f64 = 0.0;
    let mut cnst0over_dT: f64 = 0.0;
    let mut cnst0overs_dT: f64 = 0.0;
    let mut cnst1_dT: f64 = 0.0;
    let mut dL: f64 = 0.0;
    let mut dLLD: f64 = 0.0;
    let mut dW: f64 = 0.0;
    let mut dWCV: f64 = 0.0;
    let mut dWLD: f64 = 0.0;
    let mut deltemp: f64 = 0.0;
    let mut exptemp_dT: f64 = 0.0;
    let mut isbd2_dT: f64 = 0.0;
    let mut isbd_dT: f64 = 0.0;
    let mut isbs2_dT: f64 = 0.0;
    let mut isbs_dT: f64 = 0.0;
    let mut jd_expcd_dT: f64 = 0.0;
    let mut jd_expcs_dT: f64 = 0.0;
    let mut jd_nvtm_inv_dT: f64 = 0.0;
    let mut js: f64 = 0.0;
    let mut js2: f64 = 0.0;
    let mut js2_dT: f64 = 0.0;
    let mut js_dT: f64 = 0.0;
    let mut jssw: f64 = 0.0;
    let mut jssw2: f64 = 0.0;
    let mut jssw2_dT: f64 = 0.0;
    let mut jssw_dT: f64 = 0.0;
    let mut mphn0_dT: f64 = 0.0;
    let mut mueph: f64 = 0.0;
    let mut ninvd_dT: f64 = 0.0;
    let mut ps0ldinib_dT: f64 = 0.0;
    let mut ps0ldinibs_dT: f64 = 0.0;
    let mut ptovr_dT: f64 = 0.0;
    let mut q_Nsub: f64 = 0.0;
    let mut vbdt_dT: f64 = 0.0;
    let mut vbst_dT: f64 = 0.0;
    let mut i: f64 = 0.0;
    let small: f64 = 1.0e-50;
    let dlt_rd23: f64 = 1.0e-6 / C_m2cm;

    Lgate = here.l + model.xl;
    here.lgate = Lgate;
    Wgate = here.w / here.nf + model.xw;

    LG = Lgate * C_m2um;
    WG = Wgate * C_m2um;
    here.wg = WG;
    WL = WG * LG;

    // Band gap
    here.egtnom = pParam.eg0 - model.ktnom * (90.25e-6 + model.ktnom * 1.0e-7);
    // C_EOX
    here.cecox = C_VAC * model.kappa;
    // Vth reduction for small Vds
    here.msc = model.scp22;

    // Poly-Si Gate Depletion
    if pParam.pgd1 == 0.0 {
        here.flg_pgd = 0.0;
    } else {
        here.flg_pgd = 1.0;
    }

    // CLM5 & CLM6
    here.clmmod = 1e0 + pow(LG, model.clm5) * model.clm6;

    // Half length of diffusion
    T1 = 1.0 / (model.saref + 0.5 * here.l) + 1.0 / (model.sbref + 0.5 * here.l);
    Lod_half_ref = 2.0 / T1;

    if here.sa > 0.0 && here.sb > 0.0 && (here.nf == 1.0 || here.nf > 1.0 && here.sd > 0.0) {
        T1 = 0.0;
        i = 0.0;
        while i < here.nf {
            T1 += 1.0 / (here.sa + 0.5 * here.l + i * (here.sd + here.l))
                + 1.0 / (here.sb + 0.5 * here.l + i * (here.sd + here.l));
            i += 1.0;
        }
        Lod_half = 2.0 * here.nf / T1;
    } else {
        Lod_half = 0.0;
    }

    Npext = pParam.npext;
    // DFM
    if model.codfm == 1.0 && truth(here.nsubcdfm_Given) {
        pParam.mueph1 *= model.mphdfm * (log(hereMKS.nsubcdfm) - log(pParam.nsubc)) + 1.0;
        pParam.nsubp += hereMKS.nsubcdfm - pParam.nsubc;
        Npext += hereMKS.nsubcdfm - pParam.nsubc;
        pParam.nsubc = hereMKS.nsubcdfm;
    }

    // Phonon Scattering (temperature-independent part)
    mueph = pParam.mueph1
        * (1.0e0 + (model.muephw / pow(WG, model.muepwp)))
        * (1.0e0 + (model.muephl / pow(LG, model.mueplp)))
        * (1.0e0 + (model.muephs / pow(WL, model.muepsp)));
    if Lod_half > 0.0 {
        T1 = 1.0e0 / (1.0e0 + pParam.muesti2);
        T2 = pow(pParam.muesti1 / Lod_half, pParam.muesti3);
        T3 = pow(pParam.muesti1 / Lod_half_ref, pParam.muesti3);
        here.mueph = mueph * (1.0e0 + T1 * T2) / (1.0e0 + T1 * T3);
    } else {
        here.mueph = mueph;
    }
    // Surface Roughness Scattering
    here.muesr = model.muesr0
        * (1.0e0 + (model.muesrl / pow(LG, model.mueslp)))
        * (1.0e0 + (model.muesrw / pow(WG, model.mueswp)));

    // Coefficients of Qbm for Eeff
    T1 = pow(LG, model.ndeplp);
    here.ndep_o_esi = (pParam.ndep * T1) / (T1 + model.ndepl) / C_ESI;
    here.ninv_o_esi = pParam.ninv / C_ESI;
    here.ninvd0 = model.ninvd * (1.0 + (model.ninvdw / pow(WG, model.ninvdwp)));

    // Metallurgical channel geometry
    dL = model.xld + (modelMKS.ll / pow(Lgate + model.lld, model.lln));
    dLLD = model.xldld + (modelMKS.ll / pow(Lgate + model.lld, model.lln));
    dW = model.xwd + (modelMKS.wl / pow(Wgate + model.wld, model.wln));
    dWLD = model.xwdld + (modelMKS.wl / pow(Wgate + model.wld, model.wln));
    dWCV = model.xwdc + (modelMKS.wl / pow(Wgate + model.wld, model.wln));
    Leff = Lgate - (dL + dLLD);
    if Leff <= 0.0 {
        return Err("HiSIM_HV parameter error".to_string());
    }
    here.leff = Leff;

    // Wg dependence for short channel devices
    here.lgatesm = Lgate + model.wl1 / pow(WL, model.wl1p);
    here.dVthsm = pParam.wl2 / pow(WL, model.wl2p);

    // Lg dependence of wsti
    T1 = 1.0e0 + model.wstil / pow(here.lgatesm * C_m2um, model.wstilp);
    T2 = 1.0e0 + model.wstiw / pow(WG, model.wstiwp);
    here.wsti = pParam.wsti * T1 * T2;

    Weff = Wgate - 2.0e0 * dW;
    here.weff = Weff;
    here.weff_ld = Wgate - 2.0e0 * dWLD;
    here.weff_cv = Wgate - 2.0e0 * dWCV;
    if Weff <= 0.0 {
        return Err("HiSIM_HV parameter error".to_string());
    }
    here.weff_nf = Weff * here.nf;
    here.weffcv_nf = here.weff_cv * here.nf;

    // Surface impurity profile
    // Note: Sign Changed -->
    Nsubpp = pParam.nsubp * (1.0e0 + (model.nsubp0 / pow(WG, model.nsubwp)));
    // <-- Note: Sign Changed

    if Lod_half > 0.0 {
        T1 = 1.0e0 / (1.0e0 + pParam.nsubpsti2);
        T2 = pow(pParam.nsubpsti1 / Lod_half, pParam.nsubpsti3);
        T3 = pow(pParam.nsubpsti1 / Lod_half_ref, pParam.nsubpsti3);
        Nsubps = Nsubpp * (1.0e0 + T1 * T2) / (1.0e0 + T1 * T3);
    } else {
        Nsubps = Nsubpp;
    }
    pParam.nsubc *= 1.0e0 + (model.nsubcw / pow(WG, model.nsubcwp));

    if Lgate > model.lp {
        Nsub = (pParam.nsubc * (Lgate - model.lp) + Nsubps * model.lp) / Lgate;
    } else {
        Nsub = Nsubps + (Nsubps - pParam.nsubc) * (model.lp - Lgate) / model.lp;
    }
    T3 = 0.5e0 * Lgate - model.lp;
    T1 = 1.0e0 / (1.0e0 / T3 + 1.0e0 / model.lpext);
    T2 = Fn_Max(0.0e0, T1);
    Nsub = Nsub + T2 * (Npext - pParam.nsubc) / Lgate;
    here.nsub = Nsub;
    q_Nsub = C_QE * Nsub;
    here.qnsub = q_Nsub;
    here.qnsub_esi = q_Nsub * C_ESI;
    here.n2qnsub_esi = 2.0 * here.qnsub_esi;

    // Pocket Overlap (temperature-independent part)
    if Lgate <= 2.0e0 * model.lp {
        Nsubb = 2.0e0 * Nsubps - (Nsubps - pParam.nsubc) * Lgate / model.lp - pParam.nsubc;
        here.ptovr0 = log(Nsubb / pParam.nsubc);
        // here->HSMHV_ptovr0 will be divided by beta later.
    } else {
        here.ptovr0 = 0.0e0;
    }

    // costi0 and costi1 for STI transistor model (temperature-independent part)
    here.costi00 = sqrt(2.0 * C_QE * pParam.nsti * C_ESI);
    here.nsti_p2 = 1.0 / (pParam.nsti * pParam.nsti);

    // Velocity Temperature Dependence (Temperature-dependent part will be multiplied later.)
    here.vmax0 = (1.0e0 + (pParam.vover / pow(LG, model.voverp)))
        * (1.0e0 + (model.vovers / pow(WL, model.voversp)));

    // 2 phi_B (temperature-independent)
    // @300K, with pocket
    here.pb20 = 2.0e0 / C_b300 * log(Nsub / C_Nin0);
    // @300K, w/o pocket
    here.pb2c = 2.0e0 / C_b300 * log(pParam.nsubc / C_Nin0);

    // constant for Poly depletion
    here.cnstpgd = pow(1e0 + 1e0 / LG, model.pgd4) * pParam.pgd1;

    // Gate resistance
    if here.corg == 1.0 {
        T1 = here.xgw + Weff / (3.0e0 * here.ngcon);
        T2 = Lgate - here.xgl;
        here.grg = model.rshg * T1 / (here.ngcon * T2 * here.nf);
        if here.grg > 1.0e-3 {
            here.grg = here.m / here.grg;
        } else {
            here.grg = here.m * 1.0e3;
            // C2RS printf: printf ( "warning(HiSIM_HV): The gate conductance reset to 1.0e3 mho.\n" )
        }
    }

    // Process source/drain series resistamce

    if model.rsh > 0.0 {
        here.rd0 = model.rsh * here.nrd;
    } else {
        here.rd0 = 0.0;
    }
    if pParam.rd > 0.0 || pParam.rs > 0.0 {
        here.rdtemp0 = 1.0 + model.rds / pow(here.w * C_m2um * LG, model.rdsp);
        if pParam.rdvd != 0.0 {
            T7 = (1.0 + model.rdvds / pow(here.w * C_m2um * LG, model.rdvdsp));
            T6 = exp(-model.rdvdl * pow(LG, model.rdvdlp));
            here.rdvdtemp0 = T6 * T7;
        }
    }
    if pParam.rd23 != 0.0 {
        T2 = (1.0 + model.rd23s / pow(here.w * C_m2um * LG, model.rd23sp));
        T1 = exp(-model.rd23l * pow(LG, model.rd23lp));
        T3 = pParam.rd23 * T2 * T1;
        here.rd23 = 0.5 * (T3 + sqrt(T3 * T3 + 4.0 * dlt_rd23 * dlt_rd23));
    } else {
        here.rd23 = 0.0;
    }
    if model.rsh > 0.0 {
        here.rs0 = model.rsh * here.nrs;
    } else {
        here.rs0 = 0.0;
    }

    // Body resistance
    if here.corbnet == 1.0 {
        if here.rbpb < 1.0e-3 {
            here.grbpb = here.m * 1.0e3;
        } else {
            here.grbpb = here.m * (model.gbmin + 1.0 / here.rbpb);
        }

        if here.rbps < 1.0e-3 {
            here.grbps = here.m * 1.0e3;
        } else {
            here.grbps = here.m * (model.gbmin + 1.0 / here.rbps);
        }

        if here.rbpd < 1.0e-3 {
            here.grbpd = here.m * 1.0e3;
        } else {
            here.grbpd = here.m * (model.gbmin + 1.0 / here.rbpd);
        }
    }

    // Vdseff
    T1 = model.ddltslp * LG + model.ddltict;
    if T1 < 0.0 {
        T1 = 0.0;
    }
    here.ddlt = T1 * model.ddltmax / (T1 + model.ddltmax) + 1.0;

    // Isub
    T2 = pow(Weff, model.svgswp);
    here.vg2const = pParam.svgs
        * (1.0e0 + modelMKS.svgsl / pow(here.lgate, model.svgslp))
        * (T2 / (T2 + modelMKS.svgsw));

    here.xvbs = pParam.svbs * (1.0e0 + modelMKS.svbsl / pow(here.lgate, model.svbslp));
    here.xgate = modelMKS.slg * (1.0 + modelMKS.slgl / pow(here.lgate, model.slglp));

    here.xsub1 = pParam.sub1 * (1.0 + modelMKS.sub1l / pow(here.lgate, model.sub1lp));

    here.xsub2 = pParam.sub2 * (1.0 + modelMKS.sub2l / here.lgate);

    // Fringing capacitance
    here.cfrng = C_EOX / (C_Pi / 2.0e0) * here.weff_nf * log(1.0e0 + model.tpoly / model.tox);

    // Additional term of lateral-field-induced capacitance
    here.cqyb0 = C_m2um * here.weff_nf * model.xqy1 / pow(LG, model.xqy2);

    // Self heating
    pParam.rth = pParam.rth0 / (here.m * here.weff_nf)
        * (1.0 + model.rth0w / pow(here.w * C_m2um, model.rth0wp));
    pParam.cth = modelMKS.cth0 * (here.m * here.weff_nf);

    pParam.rth *= (1.0 / pow(here.nf, model.rth0nf));
    here.rthtemp0 = 1.0 / pow(here.nf, model.rth0nf) / (here.m * here.weff_nf)
        * (1.0 + model.rth0w / pow(here.w * C_m2um, model.rth0wp));

    // -----------------------------------------------------------*
    // * Temperature dependent constants.
    // *-----------------
    if here.tempNode == 0 || pParam.rth0 == 0.0 {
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

        TTEMP = ckt_temp;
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
    }
    // end of if ( here->HSMHVtempNode < 0 || pParam->HSMHV_rth0 == 0.0 )
    Ok(())
}
