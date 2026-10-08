//! BSIM1 (LTspice MOSFET level 4) size-dependent parameters and the drain
//! current / charge evaluation.
//!
//! Translated from the Berkeley SPICE3 BSIM1 sources (`b1temp.c`,
//! `b1eval.c`; Copyright 1990 Regents of the University of California,
//! authors Hong J. Park and Thomas L. Quarles; BSD license, as distributed
//! with SPICE3f5 and ngspice `src/spicelib/devices/bsim1`).
#![allow(non_snake_case)]

use super::VT0;
use super::{Eval, ModelCard};

/// Instance (size-dependent) BSIM1 parameters (`B1temp`).
#[derive(Debug, Clone, Default)]
pub struct B1 {
    pub l: f64,
    pub delta_l: f64,
    pub delta_w: f64,
    pub w: f64,
    pub vdd: f64,
    pub cox: f64,
    pub xpart: f64,
    pub vfb: f64,
    pub phi: f64,
    pub k1: f64,
    pub k2: f64,
    pub eta: f64,
    pub eta_b: f64,
    pub eta_d: f64,
    pub beta_zero: f64,
    pub beta_zero_b: f64,
    pub ugs: f64,
    pub ugs_b: f64,
    pub uds: f64,
    pub uds_b: f64,
    pub uds_d: f64,
    pub beta_vdd: f64,
    pub beta_vdd_b: f64,
    pub beta_vdd_d: f64,
    pub n0: f64,
    pub nb: f64,
    pub nd: f64,
    pub vt0: f64,
}

impl B1 {
    /// `B1temp` for one instance of length `l` and width `w` (m).
    pub fn new(m: &ModelCard, l: f64, w: f64) -> Result<Self, String> {
        let g = |k: &str| m.get(k, 0.0);
        let delta_l = g("dl");
        let delta_w = g("dw");
        let tox = g("tox");
        let cox = 3.453e-13 / (tox * 1.0e-4); // F/cm^2
        let eff_l = l - delta_l * 1e-6;
        if eff_l <= 0.0 {
            return Err("BSIM1: effective channel length <= 0".into());
        }
        let eff_w = w - delta_w * 1e-6;
        if eff_w <= 0.0 {
            return Err("BSIM1: effective channel width <= 0".into());
        }
        let leff = eff_l * 1e6;
        let weff = eff_w * 1e6;
        let cox_wl = cox * weff / leff;
        let lw = |k0: &str, kl: &str, kw: &str| g(k0) + g(kl) / leff + g(kw) / weff;
        let mut p = B1 {
            l,
            w,
            delta_l,
            delta_w,
            vdd: g("vdd"),
            cox,
            xpart: g("xpart"),
            vfb: lw("vfb", "lvfb", "wvfb"),
            phi: lw("phi", "lphi", "wphi"),
            k1: lw("k1", "lk1", "wk1"),
            k2: lw("k2", "lk2", "wk2"),
            eta: lw("eta", "leta", "weta"),
            eta_b: lw("x2e", "lx2e", "wx2e"),
            eta_d: lw("x3e", "lx3e", "wx3e"),
            beta_zero: g("muz"),
            beta_zero_b: lw("x2mz", "lx2mz", "wx2mz"),
            ugs: lw("u0", "lu0", "wu0"),
            ugs_b: lw("x2u0", "lx2u0", "wx2u0"),
            uds: lw("u1", "lu1", "wu1"),
            uds_b: lw("x2u1", "lx2u1", "wx2u1"),
            uds_d: lw("x3u1", "lx3u1", "wx3u1"),
            beta_vdd: lw("mus", "lmus", "wmus"),
            beta_vdd_b: lw("x2ms", "lx2ms", "wx2ms"),
            beta_vdd_d: lw("x3ms", "lx3ms", "wx3ms"),
            n0: lw("n0", "ln0", "wn0"),
            nb: lw("nb", "lnb", "wnb"),
            nd: lw("nd", "lnd", "wnd"),
            vt0: 0.0,
        };
        if p.phi < 0.1 {
            p.phi = 0.1;
        }
        if p.k1 < 0.0 {
            p.k1 = 0.0;
        }
        if p.k2 < 0.0 {
            p.k2 = 0.0;
        }
        p.vt0 = p.vfb + p.phi + p.k1 * p.phi.sqrt() - p.k2 * p.phi;
        p.beta_zero *= cox_wl;
        p.beta_zero_b *= cox_wl;
        p.beta_vdd *= cox_wl;
        p.beta_vdd_b *= cox_wl;
        p.beta_vdd_d = (p.beta_vdd_d * cox_wl).max(0.0);
        Ok(p)
    }

    /// `B1evaluate`: drain current, conductances, charges and capacitances
    /// at (vds >= 0, vbs, vgs) in the n-type frame.
    pub fn eval(&self, vds: f64, vbs: f64, vgs: f64, charges: bool) -> Eval {
        let here = self;
        let mut gm;
        let mut gds;
        let mut gmbs;
        let (mut qg, mut qb, mut qd) = (0.0, 0.0, 0.0);
        let (mut cggb, mut cgdb, mut cgsb) = (0.0, 0.0, 0.0);
        let (mut cbgb, mut cbdb, mut cbsb) = (0.0, 0.0, 0.0);
        let (mut cdgb, mut cddb, mut cdsb) = (0.0, 0.0, 0.0);
        let vfb = here.vfb;
        let mut phi = here.phi;
        let k1 = here.k1;
        let k2 = here.k2;
        let vdd = here.vdd;
        let mut ugs = here.ugs + here.ugs_b * vbs;
        let dugs_dvbs;
        if ugs <= 0.0 {
            ugs = 0.0;
            dugs_dvbs = 0.0;
        } else {
            dugs_dvbs = here.ugs_b;
        }
        let mut uds = here.uds + here.uds_b * vbs + here.uds_d * (vds - vdd);
        let (duds_dvbs, duds_dvds);
        if uds <= 0.0 {
            uds = 0.0;
            duds_dvbs = 0.0;
            duds_dvds = 0.0;
        } else {
            let leff = here.l * 1.0e6 - here.delta_l; // um
            uds /= leff;
            duds_dvbs = here.uds_b / leff;
            duds_dvds = here.uds_d / leff;
        }
        let mut eta = here.eta + here.eta_b * vbs + here.eta_d * (vds - vdd);
        let (deta_dvds, deta_dvbs);
        if eta <= 0.0 {
            eta = 0.0;
            deta_dvds = 0.0;
            deta_dvbs = 0.0;
        } else if eta > 1.0 {
            eta = 1.0;
            deta_dvds = 0.0;
            deta_dvbs = 0.0;
        } else {
            deta_dvds = here.eta_d;
            deta_dvbs = here.eta_b;
        }
        let vpb = if vbs < 0.0 { phi - vbs } else { phi };
        let sqrt_vpb = vpb.sqrt();
        let von = vfb + phi + k1 * sqrt_vpb - k2 * vpb - eta * vds;
        let vth = von;
        let dvth_dvds = -eta - deta_dvds * vds;
        let mut dvth_dvbs = k2 - 0.5 * k1 / sqrt_vpb - deta_dvbs * vds;
        let mut vgs_vth = vgs - vth;

        let mut g = 1.0 - 1.0 / (1.744 + 0.8364 * vpb);
        let mut a = 1.0 + 0.5 * g * k1 / sqrt_vpb;
        a = a.max(1.0);
        let arg = (1.0 + ugs * vgs_vth).max(1.0);
        let mut dg_dvbs = -0.8364 * (1.0 - g) * (1.0 - g);
        let mut da_dvbs = 0.25 * k1 / sqrt_vpb * (2.0 * dg_dvbs + g / vpb);

        let mut drain_current;
        let mut vds_sat = 0.0;
        if vgs_vth < 0.0 {
            drain_current = 0.0;
            gm = 0.0;
            gds = 0.0;
            gmbs = 0.0;
        } else {
            // quadratic interpolation for Beta0 (beta at vgs = 0, vds)
            let beta_vds_0 = here.beta_zero + here.beta_zero_b * vbs;
            let beta_vdd = here.beta_vdd + here.beta_vdd_b * vbs;
            let dbeta_vdd_dvds = here.beta_vdd_d.max(0.0);
            let (beta0, dbeta0_dvds, dbeta0_dvbs);
            if vds > vdd {
                beta0 = beta_vdd + dbeta_vdd_dvds * (vds - vdd);
                dbeta0_dvds = dbeta_vdd_dvds;
                dbeta0_dvbs = here.beta_vdd_b;
            } else {
                let vdd_sq = vdd * vdd;
                let c1 = (-beta_vdd + beta_vds_0 + dbeta_vdd_dvds * vdd) / vdd_sq;
                let c2 = 2.0 * (beta_vdd - beta_vds_0) / vdd - dbeta_vdd_dvds;
                let dbeta_vds_0_dvbs = here.beta_zero_b;
                let dbeta_vdd_dvbs = here.beta_vdd_b;
                let dc1_dvbs = (dbeta_vds_0_dvbs - dbeta_vdd_dvbs) / vdd_sq;
                let dc2_dvbs = dc1_dvbs * (-2.0) * vdd;
                beta0 = (c1 * vds + c2) * vds + beta_vds_0;
                dbeta0_dvds = 2.0 * c1 * vds + c2;
                dbeta0_dvbs = dc1_dvbs * vds * vds + dc2_dvbs * vds + dbeta_vds_0_dvbs;
            }
            let beta = beta0 / arg;
            let dbeta_dvgs = -beta * ugs / arg;
            let dbeta_dvds = dbeta0_dvds / arg - dbeta_dvgs * dvth_dvds;
            let dbeta_dvbs =
                dbeta0_dvbs / arg + beta * ugs * dvth_dvbs / arg - beta * vgs_vth * dugs_dvbs / arg;

            let mut vc = uds * vgs_vth / a;
            if vc < 0.0 {
                vc = 0.0;
            }
            let term1 = (1.0 + 2.0 * vc).sqrt();
            let k = 0.5 * (1.0 + vc + term1);
            vds_sat = (vgs_vth / (a * k.sqrt())).max(0.0);

            if vds < vds_sat {
                // triode region
                let argl1 = (1.0 + uds * vds).max(1.0);
                let argl2 = vgs_vth - 0.5 * a * vds;
                drain_current = beta * argl2 * vds / argl1;
                gm = (dbeta_dvgs * argl2 * vds + beta * vds) / argl1;
                gds = (dbeta_dvds * argl2 * vds + beta * (vgs_vth - vds * dvth_dvds - a * vds)
                    - drain_current * (vds * duds_dvds + uds))
                    / argl1;
                gmbs = (dbeta_dvbs * argl2 * vds + beta * vds * (-dvth_dvbs - 0.5 * vds * da_dvbs)
                    - drain_current * vds * duds_dvbs)
                    / argl1;
            } else {
                // pinch-off (saturation) region
                let args1 = 1.0 + 1.0 / term1;
                let dvc_dvgs = uds / a;
                let dvc_dvds = vgs_vth * duds_dvds / a - dvc_dvgs * dvth_dvds;
                let dvc_dvbs =
                    (vgs_vth * duds_dvbs - uds * (dvth_dvbs + vgs_vth * da_dvbs / a)) / a;
                let dk_dvc = 0.5 * args1;
                let dk_dvgs = dk_dvc * dvc_dvgs;
                let dk_dvds = dk_dvc * dvc_dvds;
                let dk_dvbs = dk_dvc * dvc_dvbs;
                let args2 = vgs_vth / a / k;
                let args3 = args2 * vgs_vth;
                drain_current = 0.5 * beta * args3;
                gm = 0.5 * args3 * dbeta_dvgs + beta * args2 - drain_current * dk_dvgs / k;
                gds = 0.5 * args3 * dbeta_dvds
                    - beta * args2 * dvth_dvds
                    - drain_current * dk_dvds / k;
                gmbs = 0.5 * dbeta_dvbs * args3
                    - beta * args2 * dvth_dvbs
                    - drain_current * (da_dvbs / a + dk_dvbs / k);
            }
        }

        // subthreshold current (always unless N0 >= 200)
        let n0 = here.n0;
        if n0 < 200.0 {
            let nb = here.nb;
            let nd = here.nd;
            let mut n = n0 + nb * vbs + nd * vds;
            if n < 0.5 {
                n = 0.5;
            }
            let vt = VT0;
            let warg1 = (-vds / vt).exp();
            let wds = 1.0 - warg1;
            let wgs = (vgs_vth / (n * vt)).exp();
            let vtsq = vt * vt;
            let warg2 = 6.04965 * vtsq * here.beta_zero;
            let ilimit = 4.5 * vtsq * here.beta_zero;
            let iexp = warg2 * wgs * wds;
            drain_current += ilimit * iexp / (ilimit + iexp);
            let mut temp1 = ilimit / (ilimit + iexp);
            temp1 *= temp1;
            let mut temp3 = ilimit / (ilimit + wgs * warg2);
            temp3 = temp3 * temp3 * warg2 * wgs;
            gm += temp1 * iexp / (n * vt);
            gds += temp3 * (-wds / n / vt * (dvth_dvds + vgs_vth * nd / n) + warg1 / vt);
            gmbs -= temp1 * iexp * (dvth_dvbs + vgs_vth * nb / n) / (n * vt);
        }

        if drain_current < 0.0 {
            drain_current = 0.0;
        }
        gm = gm.max(0.0);
        gds = gds.max(0.0);
        gmbs = gmbs.max(0.0);

        let wl_cox =
            here.cox * (here.l - here.delta_l * 1.0e-6) * (here.w - here.delta_w * 1.0e-6) * 1.0e4;

        if charges {
            g = 1.0 - 1.0 / (1.744 + 0.8364 * vpb);
            a = 1.0 + 0.5 * g * k1 / sqrt_vpb;
            a = a.max(1.0);
            dg_dvbs = -0.8364 * (1.0 - g) * (1.0 - g);
            let _ = dg_dvbs;
            phi = phi.max(0.1);
            let vth0 = vfb + phi + k1 * sqrt_vpb;
            vgs_vth = vgs - vth0;
            let arg1 = a * vds;
            let arg2 = vgs_vth - 0.5 * arg1;
            let arg3 = vds - arg1;
            let arg5 = arg1 * arg1;
            dvth_dvbs = -0.5 * k1 / sqrt_vpb;
            da_dvbs = 0.5 * k1 * (0.5 * g / vpb - 0.8364 * (1.0 - g) * (1.0 - g)) / sqrt_vpb;
            let ent = arg2.max(1.0e-8);
            let dent_dvds = -0.5 * a;
            let dent_dvbs = -dvth_dvbs - 0.5 * vds * da_dvbs;
            let vcom = vgs_vth * vgs_vth / 6.0 - 1.25e-1 * arg1 * vgs_vth + 2.5e-2 * arg5;
            let vds_pinchoff = (vgs_vth / a).max(0.0);
            let vgb = vgs - vbs;
            let vgb_vfb = vgb - vfb;
            let partition_0_100 = here.xpart.trunc() != 0.0;

            if vgb_vfb < 0.0 {
                // accumulation
                qg = wl_cox * vgb_vfb;
                qb = -qg;
                qd = 0.0;
                cggb = wl_cox;
                cbgb = -wl_cox;
            } else if vgs < vth0 {
                // subthreshold
                let s = (1.0 + 4.0 * vgb_vfb / (k1 * k1)).sqrt();
                qg = 0.5 * wl_cox * k1 * k1 * (-1.0 + s);
                qb = -qg;
                qd = 0.0;
                cggb = wl_cox / s;
                cbgb = -cggb;
            } else if vds < vds_pinchoff {
                // triode
                let ent_sq = ent * ent;
                let argl1 = 1.2e1 * ent_sq;
                let argl2 = 1.0 - a;
                let argl3 = arg1 * vds;
                let argl4 = vcom / ent / ent_sq;
                let (argl5, argl6) = if ent > 1.0e-8 {
                    (arg1 / ent, vcom / ent_sq)
                } else {
                    (2.0, 4.0 / 1.5e1)
                };
                let argl7 = argl5 / 1.2e1;
                let argl8 = 6.0 * ent;
                qg = wl_cox * (vgs - vfb - phi - 0.5 * vds + vds * argl7);
                qb = wl_cox * (-vth0 + vfb + phi + 0.5 * arg3 - arg3 * argl7);
                cggb = wl_cox * (1.0 - argl3 / argl1);
                cgdb = wl_cox * (-0.5 + arg1 / argl8 - argl3 * dent_dvds / argl1);
                let cgbb = wl_cox * (vds * vds * da_dvbs * ent - argl3 * dent_dvbs) / argl1;
                cgsb = -(cggb + cgdb + cgbb);
                cbgb = wl_cox * argl3 * argl2 / argl1;
                cbdb = wl_cox * argl2 * (0.5 - arg1 / argl8 + argl3 * dent_dvds / argl1);
                let cbbb = -wl_cox
                    * (dvth_dvbs
                        + 0.5 * vds * da_dvbs
                        + vds * vds * ((1.0 - 2.0 * a) * da_dvbs * ent - argl2 * a * dent_dvbs)
                            / argl1);
                cbsb = -(cbgb + cbdb + cbbb);
                let cdbb;
                if partition_0_100 {
                    let argl9 = 0.125 * argl5 * argl5;
                    qd = -wl_cox * (0.5 * vgs_vth - 0.75 * arg1 + 0.125 * arg1 * argl5);
                    cdgb = -wl_cox * (0.5 - argl9);
                    cddb = wl_cox * (0.75 * a - 0.25 * a * arg1 / ent + argl9 * dent_dvds);
                    cdbb = wl_cox
                        * (0.5 * dvth_dvbs
                            + vds * da_dvbs * (0.75 - 0.25 * argl5)
                            + argl9 * dent_dvbs);
                } else {
                    let vgs_vth_sq = vgs_vth * vgs_vth;
                    qd = -wl_cox * (0.5 * (vgs_vth - arg1) + arg1 * argl6);
                    cdgb = -wl_cox
                        * (0.5 + arg1 * (4.0 * vgs_vth - 1.5 * arg1) / argl1 - 2.0 * arg1 * argl4);
                    cddb = wl_cox
                        * (0.5 * a + 2.0 * arg1 * dent_dvds * argl4
                            - a * (2.0 * vgs_vth_sq - 3.0 * arg1 * vgs_vth + 0.9 * arg5) / argl1);
                    cdbb = wl_cox
                        * (0.5 * dvth_dvbs + 0.5 * vds * da_dvbs + 2.0 * arg1 * dent_dvbs * argl4
                            - vds
                                * (2.0 * vgs_vth_sq * da_dvbs
                                    - 4.0 * a * vgs_vth * dvth_dvbs
                                    - 3.0 * arg1 * vgs_vth * da_dvbs
                                    + 1.5 * a * arg1 * dvth_dvbs
                                    + 0.9 * arg5 * da_dvbs)
                                / argl1);
                }
                cdsb = -(cdgb + cddb + cdbb);
            } else {
                // saturation
                let args1 = 1.0 / (3.0 * a);
                qg = wl_cox * (vgs - vfb - phi - vgs_vth * args1);
                qb = wl_cox * (vfb + phi - vth0 + (1.0 - a) * vgs_vth * args1);
                cggb = wl_cox * (1.0 - args1);
                cgdb = 0.0;
                let cgbb = wl_cox * args1 * (dvth_dvbs + vgs_vth * da_dvbs / a);
                cgsb = -(cggb + cgdb + cgbb);
                cbgb = wl_cox * (args1 - 1.0 / 3.0);
                cbdb = 0.0;
                let cbbb =
                    -wl_cox * ((2.0 / 3.0 + args1) * dvth_dvbs + vgs_vth * args1 * da_dvbs / a);
                cbsb = -(cbgb + cbdb + cbbb);
                if partition_0_100 {
                    qd = 0.0;
                    cdgb = 0.0;
                    cddb = 0.0;
                    cdsb = 0.0;
                } else {
                    let co4v15 = 4.0 / 15.0;
                    qd = -co4v15 * wl_cox * vgs_vth;
                    cdgb = -co4v15 * wl_cox;
                    cddb = 0.0;
                    let cdbb = co4v15 * wl_cox * dvth_dvbs;
                    cdsb = -(cdgb + cddb + cdbb);
                }
            }
        }

        Eval {
            gm: gm.max(0.0),
            gds: gds.max(0.0),
            gmbs: gmbs.max(0.0),
            qg,
            qb,
            qd,
            cggb,
            cgdb,
            cgsb,
            cbgb,
            cbdb,
            cbsb,
            cdgb,
            cddb,
            cdsb,
            cdrain: drain_current.max(0.0),
            von,
            vdsat: vds_sat,
        }
    }
}
