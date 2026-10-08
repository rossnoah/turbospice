//! BSIM2 (LTspice MOSFET level 5) size-dependent parameters and the drain
//! current / charge evaluation.
//!
//! Translated from the Berkeley SPICE3 BSIM2 sources (`b2temp.c`,
//! `b2eval.c`; Copyright 1990 Regents of the University of California,
//! authors Min-Chie Jeng, Hong J. Park and Thomas L. Quarles; BSD license, as
//! distributed with SPICE3f5 and ngspice `src/spicelib/devices/bsim2`).
#![allow(non_snake_case)]

use super::{Eval, ModelCard};

/// Size-dependent BSIM2 parameters (`bsim2SizeDependParam`) plus the model
/// constants the evaluation needs.
#[derive(Debug, Clone, Default)]
pub struct B2 {
    pub vdd: f64,
    pub vdd2: f64,
    pub vgg2: f64,
    pub vbb2: f64,
    pub vtm: f64,
    pub xpart: f64,
    pub vfb: f64,
    pub phi: f64,
    pub k1: f64,
    pub k2: f64,
    pub eta0: f64,
    pub etaB: f64,
    pub beta0: f64,
    pub beta0B: f64,
    pub betas0: f64,
    pub betasB: f64,
    pub beta20: f64,
    pub beta2B: f64,
    pub beta2G: f64,
    pub beta30: f64,
    pub beta3B: f64,
    pub beta3G: f64,
    pub beta40: f64,
    pub beta4B: f64,
    pub beta4G: f64,
    pub ua0: f64,
    pub uaB: f64,
    pub ub0: f64,
    pub ubB: f64,
    pub u10: f64,
    pub u1B: f64,
    pub u1D: f64,
    pub n0: f64,
    pub nB: f64,
    pub nD: f64,
    pub vof0: f64,
    pub vofB: f64,
    pub vofD: f64,
    pub ai0: f64,
    pub aiB: f64,
    pub bi0: f64,
    pub biB: f64,
    pub vghigh: f64,
    pub vglow: f64,
    pub CoxWL: f64,
    pub One_Third_CoxWL: f64,
    pub Two_Third_CoxWL: f64,
    pub SqrtPhi: f64,
    pub Phis3: f64,
    pub Arg: f64,
    pub vt0: f64,
}

impl B2 {
    /// `B2temp` for one instance of length `l` and width `w` (m).
    pub fn new(m: &ModelCard, l: f64, w: f64) -> Result<Self, String> {
        let g = |k: &str, d: f64| m.get(k, d);
        let tox = g("tox", 0.03);
        let cox = 3.453e-13 / (tox * 1.0e-4);
        let vdd = g("vdd", 5.0);
        let vgg = g("vgg", 5.0);
        let vbb = g("vbb", 5.0);
        let eff_l = l - g("dl", 0.0) * 1.0e-6;
        let eff_w = w - g("dw", 0.0) * 1.0e-6;
        if eff_l <= 0.0 {
            return Err("BSIM2: effective channel length <= 0".into());
        }
        if eff_w <= 0.0 {
            return Err("BSIM2: effective channel width <= 0".into());
        }
        let inv_l = 1.0e-6 / eff_l;
        let inv_w = 1.0e-6 / eff_w;
        let lw = |k: &str, d: f64| {
            g(k, d) + g(&format!("w{k}"), 0.0) * inv_w + g(&format!("l{k}"), 0.0) * inv_l
        };
        let mut p = B2 {
            vdd,
            vdd2: 2.0 * vdd,
            vgg2: 2.0 * vgg,
            vbb2: 2.0 * vbb,
            vtm: 8.625e-5 * (g("temp", 27.0) + 273.0),
            xpart: g("xpart", 0.0),
            vfb: lw("vfb", -1.0),
            phi: lw("phi", 0.75),
            k1: lw("k1", 0.8),
            k2: lw("k2", 0.0),
            eta0: lw("eta0", 0.0),
            etaB: lw("etab", 0.0),
            beta0: g("mu0", 400.0),
            beta0B: lw("mu0b", 0.0),
            betas0: lw("mus0", 500.0),
            ..Default::default()
        };
        if p.betas0 < 1.01 * p.beta0 {
            p.betas0 = 1.01 * p.beta0;
        }
        p.betasB = lw("musb", 0.0);
        let tmp = p.betas0 - p.beta0 - p.beta0B * vbb;
        if (-p.betasB * vbb) > tmp {
            p.betasB = -tmp / vbb;
        }
        p.beta20 = lw("mu20", 1.5);
        p.beta2B = lw("mu2b", 0.0);
        p.beta2G = lw("mu2g", 0.0);
        p.beta30 = lw("mu30", 10.0);
        p.beta3B = lw("mu3b", 0.0);
        p.beta3G = lw("mu3g", 0.0);
        p.beta40 = lw("mu40", 0.0);
        p.beta4B = lw("mu4b", 0.0);
        p.beta4G = lw("mu4g", 0.0);
        let cox_wl = cox * eff_w / eff_l;
        p.beta0 *= cox_wl;
        p.beta0B *= cox_wl;
        p.betas0 *= cox_wl;
        p.betasB *= cox_wl;
        p.beta30 *= cox_wl;
        p.beta3B *= cox_wl;
        p.beta3G *= cox_wl;
        p.beta40 *= cox_wl;
        p.beta4B *= cox_wl;
        p.beta4G *= cox_wl;
        p.ua0 = lw("ua0", 0.2);
        p.uaB = lw("uab", 0.0);
        p.ub0 = lw("ub0", 0.0);
        p.ubB = lw("ubb", 0.0);
        p.u10 = lw("u10", 0.1);
        p.u1B = lw("u1b", 0.0);
        p.u1D = lw("u1d", 0.0);
        p.n0 = lw("n0", 1.4);
        p.nB = lw("nb", 0.5);
        p.nD = lw("nd", 0.0);
        if p.n0 < 0.0 {
            p.n0 = 0.0;
        }
        p.vof0 = lw("vof0", 1.8);
        p.vofB = lw("vofb", 0.0);
        p.vofD = lw("vofd", 0.0);
        p.ai0 = lw("ai0", 0.0);
        p.aiB = lw("aib", 0.0);
        p.bi0 = lw("bi0", 0.0);
        p.biB = lw("bib", 0.0);
        p.vghigh = lw("vghigh", 0.2);
        p.vglow = lw("vglow", -0.15);
        p.CoxWL = cox * eff_l * eff_w * 1.0e4;
        p.One_Third_CoxWL = p.CoxWL / 3.0;
        p.Two_Third_CoxWL = 2.0 * p.One_Third_CoxWL;
        p.SqrtPhi = p.phi.sqrt();
        p.Phis3 = p.SqrtPhi * p.phi;
        p.Arg = p.betasB - p.beta0B - vdd * (p.beta3B - vdd * p.beta4B);
        p.vt0 = p.vfb + p.phi + p.k1 * p.SqrtPhi - p.k2 * p.phi;
        Ok(p)
    }

    /// `B2evaluate`: drain current, conductances, charges and capacitances
    /// at (Vds >= 0, Vbs, Vgs) in the n-type frame.
    pub fn eval(&self, Vds: f64, Vbs: f64, Vgs: f64, charges: bool) -> Eval {
        let pp = self;
        let mut Vds = Vds;
        let mut Vbs = Vbs;
        let mut Vgs = Vgs;
        let mut Vdsat = 0.0;
        let (mut dVdsat_dVd, mut dVdsat_dVg, mut dVdsat_dVb) = (0.0, 0.0, 0.0);
        let (mut Exp0, mut Exp1, mut n) = (0.0, 0.0, 0.0);
        let mut Ids;
        let gm;
        let mut gds;
        let gmb;

        if Vbs < pp.vbb2 {
            Vbs = pp.vbb2;
        }
        if Vgs > pp.vgg2 {
            Vgs = pp.vgg2;
        }
        if Vds > pp.vdd2 {
            Vds = pp.vdd2;
        }

        // threshold voltage
        let (Phisb, dPhisb_dVb, T1s, dT1s_dVb);
        if Vbs <= 0.0 {
            Phisb = pp.phi - Vbs;
            dPhisb_dVb = -1.0;
            T1s = Phisb.sqrt();
            dT1s_dVb = -0.5 / T1s;
        } else {
            let tmp = pp.phi / (pp.phi + Vbs);
            Phisb = pp.phi * tmp;
            dPhisb_dVb = -tmp * tmp;
            T1s = pp.Phis3 / (pp.phi + 0.5 * Vbs);
            dT1s_dVb = -0.5 * T1s * T1s / pp.Phis3;
        }

        let Eta = pp.eta0 + pp.etaB * Vbs;
        let Ua = pp.ua0 + pp.uaB * Vbs;
        let Ub = pp.ub0 + pp.ubB * Vbs;
        let U1s = pp.u10 + pp.u1B * Vbs;

        let Vth = pp.vfb + pp.phi + pp.k1 * T1s - pp.k2 * Phisb - Eta * Vds;
        let dVth_dVd = -Eta;
        let dVth_dVb = pp.k1 * dT1s_dVb + pp.k2 - pp.etaB * Vds;

        let Vgst = Vgs - Vth;

        let tmp = 1.0 / (1.744 + 0.8364 * Phisb);
        let Gg = 1.0 - tmp;
        let dGg_dVb = 0.8364 * tmp * tmp * dPhisb_dVb;
        let T0 = Gg / T1s;
        let tmp1 = 0.5 * T0 * pp.k1;
        let Aa = 1.0 + tmp1;
        let dAa_dVb = (Aa - 1.0) * (dGg_dVb / Gg - dT1s_dVb / T1s);
        let Inv_Aa = 1.0 / Aa;

        let Vghigh = pp.vghigh;
        let Vglow = pp.vglow;
        let vtm = pp.vtm;

        let (Vgeff, dVgeff_dVg, dVgeff_dVd, dVgeff_dVb);
        if (Vgst >= Vghigh) || (pp.n0 == 0.0) {
            Vgeff = Vgst;
            dVgeff_dVg = 1.0;
            dVgeff_dVd = -dVth_dVd;
            dVgeff_dVb = -dVth_dVb;
        } else {
            let Vof = pp.vof0 + pp.vofB * Vbs + pp.vofD * Vds;
            n = pp.n0 + pp.nB / T1s + pp.nD * Vds;
            let tmp = 0.5 / (n * vtm);

            let ExpArg1 = (-Vds / vtm).max(-30.0);
            Exp1 = ExpArg1.exp();
            let tmp1 = (1.0 - Exp1).max(1.0e-18);
            let tmp2 = 2.0 * Aa * tmp1;

            if Vgst <= Vglow {
                let ExpArg = (Vgst * tmp).max(-30.0);
                Exp0 = (0.5 * Vof + ExpArg).exp();
                Vgeff = tmp2.sqrt() * vtm * Exp0;
                let T0 = n * vtm;
                dVgeff_dVg = Vgeff * tmp;
                dVgeff_dVd =
                    dVgeff_dVg * (n / tmp1 * Exp1 - dVth_dVd - Vgst * pp.nD / n + T0 * pp.vofD);
                dVgeff_dVb = dVgeff_dVg
                    * (pp.vofB * T0 - dVth_dVb
                        + pp.nB * Vgst / (n * T1s * T1s) * dT1s_dVb
                        + T0 * Inv_Aa * dAa_dVb);
            } else {
                let ExpArg = (Vglow * tmp).max(-30.0);
                Exp0 = (0.5 * Vof + ExpArg).exp();
                let Con3 = (2.0 * Aa * (1.0 - Exp1)).sqrt() * vtm * Exp0;
                let Con1 = Vghigh;
                let Con4 = Con3 * tmp;
                let SqrVghigh = Vghigh * Vghigh;
                let SqrVglow = Vglow * Vglow;
                let CubVghigh = Vghigh * SqrVghigh;
                let CubVglow = Vglow * SqrVglow;
                let T0 = 2.0 * Vghigh;
                let T1 = 2.0 * Vglow;
                let T2 = 3.0 * SqrVghigh;
                let T3 = 3.0 * SqrVglow;
                let T4 = Vghigh - Vglow;
                let T5 = SqrVghigh - SqrVglow;
                let T6 = CubVghigh - CubVglow;
                let T7 = Con1 - Con3;
                let mut delta = (T1 - T0) * T6 + (T2 - T3) * T5 + (T0 * T3 - T1 * T2) * T4;
                delta = 1.0 / delta;
                let Coeffb =
                    (T1 - Con4 * T0) * T6 + (Con4 * T2 - T3) * T5 + (T0 * T3 - T1 * T2) * T7;
                let Coeffc = (Con4 - 1.0) * T6 + (T2 - T3) * T7 + (T3 - Con4 * T2) * T4;
                let Coeffd = (T1 - T0) * T7 + (1.0 - Con4) * T5 + (Con4 * T0 - T1) * T4;
                let Coeffa = SqrVghigh * (Coeffc + Coeffd * T0);
                Vgeff = (Coeffa + Vgst * (Coeffb + Vgst * (Coeffc + Vgst * Coeffd))) * delta;
                let dg = (Coeffb + Vgst * (2.0 * Coeffc + 3.0 * Vgst * Coeffd)) * delta;
                dVgeff_dVg = dg;
                let T7 = Con3 * tmp;
                let T8 = dT1s_dVb * pp.nB / (T1s * T1s * n);
                let T9 = n * vtm;
                let dCon3_dVd = T7 * (n * Exp1 / tmp1 - Vglow * pp.nD / n + T9 * pp.vofD);
                let dCon3_dVb = T7 * (T9 * Inv_Aa * dAa_dVb + Vglow * T8 + T9 * pp.vofB);
                let dCon4_dVd = tmp * dCon3_dVd - T7 * pp.nD / n;
                let dCon4_dVb = tmp * dCon3_dVb + T7 * T8;

                let dCoeffb_dVd = dCon4_dVd * (T2 * T5 - T0 * T6) + dCon3_dVd * (T1 * T2 - T0 * T3);
                let dCoeffc_dVd = dCon4_dVd * (T6 - T2 * T4) + dCon3_dVd * (T3 - T2);
                let dCoeffd_dVd = dCon4_dVd * (T0 * T4 - T5) + dCon3_dVd * (T0 - T1);
                let dCoeffa_dVd = SqrVghigh * (dCoeffc_dVd + dCoeffd_dVd * T0);
                dVgeff_dVd = -dg * dVth_dVd
                    + (dCoeffa_dVd
                        + Vgst * (dCoeffb_dVd + Vgst * (dCoeffc_dVd + Vgst * dCoeffd_dVd)))
                        * delta;

                let dCoeffb_dVb = dCon4_dVb * (T2 * T5 - T0 * T6) + dCon3_dVb * (T1 * T2 - T0 * T3);
                let dCoeffc_dVb = dCon4_dVb * (T6 - T2 * T4) + dCon3_dVb * (T3 - T2);
                let dCoeffd_dVb = dCon4_dVb * (T0 * T4 - T5) + dCon3_dVb * (T0 - T1);
                let dCoeffa_dVb = SqrVghigh * (dCoeffc_dVb + dCoeffd_dVb * T0);
                dVgeff_dVb = -dg * dVth_dVb
                    + (dCoeffa_dVb
                        + Vgst * (dCoeffb_dVb + Vgst * (dCoeffc_dVb + Vgst * dCoeffd_dVb)))
                        * delta;
            }
        }

        if Vgeff > 0.0 {
            let mut Uvert = 1.0 + Vgeff * (Ua + Vgeff * Ub);
            Uvert = Uvert.max(0.2);
            let Inv_Uvert = 1.0 / Uvert;
            let T8 = Ua + 2.0 * Ub * Vgeff;
            let dUvert_dVg = T8 * dVgeff_dVg;
            let dUvert_dVd = T8 * dVgeff_dVd;
            let dUvert_dVb = T8 * dVgeff_dVb + Vgeff * (pp.uaB + Vgeff * pp.ubB);

            let T8 = U1s * Inv_Aa * Inv_Uvert;
            let Vc = T8 * Vgeff;
            let T9 = Vc * Inv_Uvert;
            let dVc_dVg = T8 * dVgeff_dVg - T9 * dUvert_dVg;
            let dVc_dVd = T8 * dVgeff_dVd - T9 * dUvert_dVd;
            let dVc_dVb = T8 * dVgeff_dVb + pp.u1B * Vgeff * Inv_Aa * Inv_Uvert
                - Vc * Inv_Aa * dAa_dVb
                - T9 * dUvert_dVb;

            let tmp2 = (1.0 + 2.0 * Vc).sqrt();
            let Kk = 0.5 * (1.0 + Vc + tmp2);
            let Inv_Kk = 1.0 / Kk;
            let dKk_dVc = 0.5 + 0.5 / tmp2;
            let SqrtKk = Kk.sqrt();

            let T8 = Inv_Aa / SqrtKk;
            Vdsat = Vgeff * T8;
            Vdsat = Vdsat.max(1.0e-18);
            let Inv_Vdsat = 1.0 / Vdsat;
            let T9 = 0.5 * Vdsat * Inv_Kk * dKk_dVc;
            dVdsat_dVd = T8 * dVgeff_dVd - T9 * dVc_dVd;
            dVdsat_dVg = T8 * dVgeff_dVg - T9 * dVc_dVg;
            dVdsat_dVb = T8 * dVgeff_dVb - T9 * dVc_dVb - Vdsat * Inv_Aa * dAa_dVb;

            let Beta0 = pp.beta0 + pp.beta0B * Vbs;
            let Betas = pp.betas0 + pp.betasB * Vbs;
            let Beta2 = pp.beta20 + pp.beta2B * Vbs + pp.beta2G * Vgs;
            let Beta3 = pp.beta30 + pp.beta3B * Vbs + pp.beta3G * Vgs;
            let Beta4 = pp.beta40 + pp.beta4B * Vbs + pp.beta4G * Vgs;
            let Beta1 = Betas - (Beta0 + pp.vdd * (Beta3 - pp.vdd * Beta4));

            let T0 = (Vds * Beta2 * Inv_Vdsat).min(30.0);
            let T1 = T0.exp();
            let T2 = T1 * T1;
            let T3 = T2 + 1.0;
            let tanh = (T2 - 1.0) / T3;
            let Sqrsech = 4.0 * T2 / (T3 * T3);

            let Beta = Beta0 + Beta1 * tanh + Vds * (Beta3 - Beta4 * Vds);
            let T4 = Beta1 * Sqrsech * Inv_Vdsat;
            let T5 = pp.vdd * tanh;
            let dBeta_dVd = Beta3 - 2.0 * Beta4 * Vds + T4 * (Beta2 - T0 * dVdsat_dVd);
            let dBeta_dVg = T4 * (pp.beta2G * Vds - T0 * dVdsat_dVg) + pp.beta3G * (Vds - T5)
                - pp.beta4G * (Vds * Vds - pp.vdd * T5);
            let dBeta1_dVb = pp.Arg;
            let dBeta_dVb = pp.beta0B
                + dBeta1_dVb * tanh
                + Vds * (pp.beta3B - Vds * pp.beta4B)
                + T4 * (pp.beta2B * Vds - T0 * dVdsat_dVb);

            if Vgst > Vglow {
                if Vds <= Vdsat {
                    // triode region
                    let T3 = Vds * Inv_Vdsat;
                    let T4 = T3 - 1.0;
                    let T2 = 1.0 - pp.u1D * T4 * T4;
                    let U1 = U1s * T2;
                    let mut Utot = Uvert + U1 * Vds;
                    Utot = Utot.max(0.5);
                    let Inv_Utot = 1.0 / Utot;
                    let T5 = 2.0 * U1s * pp.u1D * Inv_Vdsat * T4;
                    let dU1_dVd = T5 * (T3 * dVdsat_dVd - 1.0);
                    let dU1_dVg = T5 * T3 * dVdsat_dVg;
                    let dU1_dVb = T5 * T3 * dVdsat_dVb + pp.u1B * T2;
                    let dUtot_dVd = dUvert_dVd + U1 + Vds * dU1_dVd;
                    let dUtot_dVg = dUvert_dVg + Vds * dU1_dVg;
                    let dUtot_dVb = dUvert_dVb + Vds * dU1_dVb;

                    let tmp1 = Vgeff - 0.5 * Aa * Vds;
                    let tmp3 = tmp1 * Vds;
                    let Betaeff = Beta * Inv_Utot;
                    Ids = Betaeff * tmp3;
                    let T6 = Ids / Betaeff * Inv_Utot;
                    gds = T6 * (dBeta_dVd - Betaeff * dUtot_dVd)
                        + Betaeff * (tmp1 + (dVgeff_dVd - 0.5 * Aa) * Vds);
                    gm = T6 * (dBeta_dVg - Betaeff * dUtot_dVg) + Betaeff * Vds * dVgeff_dVg;
                    gmb = T6 * (dBeta_dVb - Betaeff * dUtot_dVb)
                        + Betaeff * Vds * (dVgeff_dVb - 0.5 * Vds * dAa_dVb);
                } else {
                    // saturation
                    let tmp1 = Vgeff * Inv_Aa * Inv_Kk;
                    let tmp3 = 0.5 * Vgeff * tmp1;
                    let Betaeff = Beta * Inv_Uvert;
                    Ids = Betaeff * tmp3;
                    let T0 = Ids / Betaeff * Inv_Uvert;
                    let T1 = Betaeff * Vgeff * Inv_Aa * Inv_Kk;
                    let T2 = Ids * Inv_Kk * dKk_dVc;

                    if pp.ai0 != 0.0 {
                        let Ai = pp.ai0 + pp.aiB * Vbs;
                        let Bi = pp.bi0 + pp.biB * Vbs;
                        let T5 = (Bi / (Vds - Vdsat)).min(30.0);
                        let T6 = (-T5).exp();
                        let FR = 1.0 + Ai * T6;
                        let T7 = T5 / (Vds - Vdsat);
                        let T8 = (1.0 - FR) * T7;
                        let dFR_dVd = T8 * (dVdsat_dVd - 1.0);
                        let dFR_dVg = T8 * dVdsat_dVg;
                        let dFR_dVb = T8 * dVdsat_dVb + T6 * (pp.aiB - Ai * pp.biB / (Vds - Vdsat));
                        gds = (T0 * (dBeta_dVd - Betaeff * dUvert_dVd) + T1 * dVgeff_dVd
                            - T2 * dVc_dVd)
                            * FR
                            + Ids * dFR_dVd;
                        gm = (T0 * (dBeta_dVg - Betaeff * dUvert_dVg) + T1 * dVgeff_dVg
                            - T2 * dVc_dVg)
                            * FR
                            + Ids * dFR_dVg;
                        gmb = (T0 * (dBeta_dVb - Betaeff * dUvert_dVb) + T1 * dVgeff_dVb
                            - T2 * dVc_dVb
                            - Ids * Inv_Aa * dAa_dVb)
                            * FR
                            + Ids * dFR_dVb;
                        Ids *= FR;
                    } else {
                        gds = T0 * (dBeta_dVd - Betaeff * dUvert_dVd) + T1 * dVgeff_dVd
                            - T2 * dVc_dVd;
                        gm = T0 * (dBeta_dVg - Betaeff * dUvert_dVg) + T1 * dVgeff_dVg
                            - T2 * dVc_dVg;
                        gmb = T0 * (dBeta_dVb - Betaeff * dUvert_dVb) + T1 * dVgeff_dVb
                            - T2 * dVc_dVb
                            - Ids * Inv_Aa * dAa_dVb;
                    }
                }
            } else {
                let T0 = Exp0 * Exp0;
                let T1 = Exp1;
                Ids = Beta * vtm * vtm * T0 * (1.0 - T1);
                let T2 = Ids / Beta;
                let T4 = n * vtm;
                let T3 = Ids / T4;
                let (FR, dFR_dVd, dFR_dVg, dFR_dVb);
                if (Vds > Vdsat) && pp.ai0 != 0.0 {
                    let Ai = pp.ai0 + pp.aiB * Vbs;
                    let Bi = pp.bi0 + pp.biB * Vbs;
                    let T5 = (Bi / (Vds - Vdsat)).min(30.0);
                    let T6 = (-T5).exp();
                    FR = 1.0 + Ai * T6;
                    let T7 = T5 / (Vds - Vdsat);
                    let T8 = (1.0 - FR) * T7;
                    dFR_dVd = T8 * (dVdsat_dVd - 1.0);
                    dFR_dVg = T8 * dVdsat_dVg;
                    dFR_dVb = T8 * dVdsat_dVb + T6 * (pp.aiB - Ai * pp.biB / (Vds - Vdsat));
                } else {
                    FR = 1.0;
                    dFR_dVd = 0.0;
                    dFR_dVg = 0.0;
                    dFR_dVb = 0.0;
                }
                gds = (T2 * dBeta_dVd
                    + T3 * (pp.vofD * T4 - dVth_dVd - pp.nD * Vgst / n)
                    + Beta * vtm * T0 * T1)
                    * FR
                    + Ids * dFR_dVd;
                gm = (T2 * dBeta_dVg + T3) * FR + Ids * dFR_dVg;
                gmb = (T2 * dBeta_dVb
                    + T3 * (pp.vofB * T4 - dVth_dVb + pp.nB * Vgst / (n * T1s * T1s) * dT1s_dVb))
                    * FR
                    + Ids * dFR_dVb;
                Ids *= FR;
            }
        } else {
            Ids = 0.0;
            gm = 0.0;
            gds = 0.0;
            gmb = 0.0;
        }

        gds = gds.max(1.0e-20);

        let mut e = Eval {
            gm,
            gds,
            gmbs: gmb,
            von: Vth,
            ..Default::default()
        };
        let flag = pp.xpart.trunc();
        if flag <= 1.0 && (charges || flag <= -5.0) {
            let (Vbseff, dVbseff_dVb) = if Vbs < 0.0 {
                (Vbs, 1.0)
            } else {
                (pp.phi - Phisb, -dPhisb_dVb)
            };
            let Arg1 = Vgs - Vbseff - pp.vfb;
            let Arg2 = Arg1 - Vgst;
            let Qbulk = pp.One_Third_CoxWL * Arg2;
            let dQbulk_dVb = pp.One_Third_CoxWL * (dVth_dVb - dVbseff_dVb);
            let dQbulk_dVd = pp.One_Third_CoxWL * dVth_dVd;
            if Arg1 <= 0.0 {
                e.qg = pp.CoxWL * Arg1;
                e.qb = -e.qg;
                e.qd = 0.0;
                e.cggb = pp.CoxWL;
                e.cgdb = 0.0;
                e.cgsb = -e.cggb * (1.0 - dVbseff_dVb);
                e.cbgb = -pp.CoxWL;
                e.cbdb = 0.0;
                e.cbsb = -e.cgsb;
            } else if Vgst <= 0.0 {
                let T2 = Arg1 / Arg2;
                let T3 = T2 * T2 * (pp.CoxWL - pp.Two_Third_CoxWL * T2);
                e.qg = pp.CoxWL * Arg1 * (1.0 - T2 * (1.0 - T2 / 3.0));
                e.qb = -e.qg;
                e.qd = 0.0;
                e.cggb = pp.CoxWL * (1.0 - T2 * (2.0 - T2));
                let tmp = T3 * dVth_dVb - (e.cggb + T3) * dVbseff_dVb;
                e.cgdb = T3 * dVth_dVd;
                e.cgsb = -(e.cggb + e.cgdb + tmp);
                e.cbgb = -e.cggb;
                e.cbdb = -e.cgdb;
                e.cbsb = -e.cgsb;
            } else {
                if Vgst < pp.vghigh {
                    let mut Uvert = 1.0 + Vgst * (Ua + Vgst * Ub);
                    Uvert = Uvert.max(0.2);
                    let Inv_Uvert = 1.0 / Uvert;
                    let dUvert_dVg = Ua + 2.0 * Ub * Vgst;
                    let dUvert_dVd = -dUvert_dVg * dVth_dVd;
                    let dUvert_dVb = -dUvert_dVg * dVth_dVb + Vgst * (pp.uaB + Vgst * pp.ubB);
                    let T8 = U1s * Inv_Aa * Inv_Uvert;
                    let Vc = T8 * Vgst;
                    let T9 = Vc * Inv_Uvert;
                    let dVc_dVg = T8 - T9 * dUvert_dVg;
                    let dVc_dVd = -T8 * dVth_dVd - T9 * dUvert_dVd;
                    let dVc_dVb = -T8 * dVth_dVb + pp.u1B * Vgst * Inv_Aa * Inv_Uvert
                        - Vc * Inv_Aa * dAa_dVb
                        - T9 * dUvert_dVb;
                    let tmp2 = (1.0 + 2.0 * Vc).sqrt();
                    let Kk = 0.5 * (1.0 + Vc + tmp2);
                    let Inv_Kk = 1.0 / Kk;
                    let dKk_dVc = 0.5 + 0.5 / tmp2;
                    let SqrtKk = Kk.sqrt();
                    let T8 = Inv_Aa / SqrtKk;
                    Vdsat = Vgst * T8;
                    let T9 = 0.5 * Vdsat * Inv_Kk * dKk_dVc;
                    dVdsat_dVd = -T8 * dVth_dVd - T9 * dVc_dVd;
                    dVdsat_dVg = T8 - T9 * dVc_dVg;
                    dVdsat_dVb = -T8 * dVth_dVb - T9 * dVc_dVb - Vdsat * Inv_Aa * dAa_dVb;
                }
                if Vds >= Vdsat {
                    // saturation
                    e.cggb = pp.Two_Third_CoxWL;
                    e.cgdb = -e.cggb * dVth_dVd + dQbulk_dVd;
                    let tmp = -e.cggb * dVth_dVb + dQbulk_dVb;
                    e.cgsb = -(e.cggb + e.cgdb + tmp);
                    e.cbgb = 0.0;
                    e.cbdb = -dQbulk_dVd;
                    e.cbsb = dQbulk_dVd + dQbulk_dVb;
                    e.cdgb = -0.4 * e.cggb;
                    let tmp = -e.cdgb * dVth_dVb;
                    e.cddb = -e.cdgb * dVth_dVd;
                    e.cdsb = -(e.cdgb + e.cddb + tmp);
                    e.qb = -Qbulk;
                    e.qg = pp.Two_Third_CoxWL * Vgst + Qbulk;
                    e.qd = e.cdgb * Vgst;
                } else {
                    // linear region
                    let T7 = Vds / Vdsat;
                    let T8 = Vgst / Vdsat;
                    let T6 = T7 * T8;
                    let T9 = 1.0 - T7;
                    let Vgdt = Vgst * T9;
                    let T0 = Vgst / (Vgst + Vgdt);
                    let T1 = Vgdt / (Vgst + Vgdt);
                    let T5 = T0 * T1;
                    let T2 = 1.0 - T1 + T5;
                    let T3 = 1.0 - T0 + T5;
                    let dVgdt_dVg = T9 + T6 * dVdsat_dVg;
                    let dVgdt_dVd = T6 * dVdsat_dVd - T8 - T9 * dVth_dVd;
                    let dVgdt_dVb = T6 * dVdsat_dVb - T9 * dVth_dVb;
                    e.qg = pp.Two_Third_CoxWL * (Vgst + Vgdt - Vgdt * T0) + Qbulk;
                    e.qb = -Qbulk;
                    e.qd = -pp.One_Third_CoxWL
                        * (0.2 * Vgdt + 0.8 * Vgst + Vgdt * T1 + 0.2 * T5 * (Vgdt - Vgst));
                    e.cggb = pp.Two_Third_CoxWL * (T2 + T3 * dVgdt_dVg);
                    let tmp = dQbulk_dVb + pp.Two_Third_CoxWL * (T3 * dVgdt_dVb - T2 * dVth_dVb);
                    e.cgdb = pp.Two_Third_CoxWL * (T3 * dVgdt_dVd - T2 * dVth_dVd) + dQbulk_dVd;
                    e.cgsb = -(e.cggb + e.cgdb + tmp);
                    let T2 = 0.8 - 0.4 * T1 * (2.0 * T1 + T0 + T0 * (T1 - T0));
                    let T3 = 0.2 + T1 + T0 * (1.0 - 0.4 * T0 * (T1 + 3.0 * T0));
                    e.cdgb = -pp.One_Third_CoxWL * (T2 + T3 * dVgdt_dVg);
                    let tmp = pp.One_Third_CoxWL * (T2 * dVth_dVb - T3 * dVgdt_dVb);
                    e.cddb = pp.One_Third_CoxWL * (T2 * dVth_dVd - T3 * dVgdt_dVd);
                    e.cdsb = -(e.cdgb + tmp + e.cddb);
                    e.cbgb = 0.0;
                    e.cbdb = -dQbulk_dVd;
                    e.cbsb = dQbulk_dVd + dQbulk_dVb;
                }
            }
        }
        e.cdrain = Ids.max(1.0e-50);
        e.vdsat = Vdsat;
        e
    }
}
