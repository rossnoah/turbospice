//! Drain-current equations of the SPICE MOSFET levels 2, 3 and 6.
//!
//! Ported from the Berkeley SPICE3 sources (`mos2load.c`, `mos3load.c`,
//! `mos6load.c`, Copyright 1985-1990 Regents of the University of
//! California, BSD license; see `third_party/notices/berkeley-spice3.txt`):
//!
//! * level 2: Grove-Frohman with Baum velocity saturation (Vladimirescu &
//!   Liu, ERL M80/7, 1980);
//! * level 3: the semi-empirical short-channel model of the same memo;
//! * level 6: Sakurai-Newton n-th power law (ERL M90/19, 1990).
//!
//! All functions work in "normal mode" coordinates (`vds >= 0`, n-channel
//! polarity); the caller swaps drain and source and applies the polarity.

use super::junction::{CHARGE, EPS_SI};

/// Channel current and derivatives at one bias point.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ChanOut {
    pub cdrain: f64,
    pub gm: f64,
    pub gds: f64,
    pub gmbs: f64,
    /// Turn-on voltage (threshold plus the weak-inversion offset).
    pub von: f64,
    pub vdsat: f64,
}

/// Instance constants of the level-2 equations (after temperature update).
#[derive(Debug, Clone, Default)]
pub struct Mos2Par {
    /// Surface potential at temperature.
    pub phi: f64,
    /// Built-in voltage, n-channel normalized (`type * tVbi`).
    pub vbi: f64,
    pub gamma: f64,
    /// Substrate doping (cm^-3); 0 when not given.
    pub nsub: f64,
    /// Depletion width coefficient sqrt(2 eps_si / (q Nsub)).
    pub xd: f64,
    pub xj: f64,
    pub nfs: f64,
    pub leff: f64,
    pub w: f64,
    /// Oxide capacitance per area (F/m^2); 0 = no oxide.
    pub cox_a: f64,
    pub ucrit: f64,
    pub uexp: f64,
    /// Surface mobility (cm^2/Vs).
    pub uo: f64,
    pub vmax: f64,
    pub neff: f64,
    pub lambda: f64,
    /// Beta = Kp' W/Leff (times the multiplier).
    pub beta: f64,
    /// Bulk junction potential at temperature.
    pub pb: f64,
    pub delta: f64,
}

/// SPICE level-2 drain current (`moseq2`).
pub fn moseq2(p: &Mos2Par, lvgs: f64, lvds: f64, lvbs: f64, vt: f64) -> ChanOut {
    const SIG1: [f64; 4] = [1.0, -1.0, 1.0, -1.0];
    const SIG2: [f64; 4] = [1.0, 1.0, -1.0, -1.0];
    let phi = p.phi;
    let leff = p.leff;
    let ox_unscaled = p.cox_a * leff * p.w;
    let has_ox = ox_unscaled != 0.0;
    let mut xlamda = p.lambda;
    let phi_min_vbs = phi - lvbs;
    let (sarg1, dsrgdb, d2sdb2);
    if lvbs <= 0.0 {
        sarg1 = phi_min_vbs.sqrt();
        dsrgdb = -0.5 / sarg1;
        d2sdb2 = 0.5 * dsrgdb / phi_min_vbs;
    } else {
        let sphi = phi.sqrt();
        let sphi3 = phi * sphi;
        sarg1 = sphi / (1.0 + 0.5 * lvbs / phi);
        let tmp = sarg1 / sphi3;
        dsrgdb = -0.5 * sarg1 * tmp;
        d2sdb2 = -dsrgdb * tmp;
    }
    let (mut barg, mut dbrgdb);
    if lvbs - lvds <= 0.0 {
        barg = (phi_min_vbs + lvds).sqrt();
        dbrgdb = -0.5 / barg;
    } else {
        let sphi = phi.sqrt();
        let sphi3 = phi * sphi;
        barg = sphi / (1.0 + 0.5 * (lvbs - lvds) / phi);
        let tmp = barg / sphi3;
        dbrgdb = -0.5 * barg * tmp;
    }
    let d2bdb2 = if lvbs - lvds <= 0.0 {
        0.5 * dbrgdb / (phi_min_vbs + lvds)
    } else {
        let sphi = phi.sqrt();
        -dbrgdb * barg / (phi * sphi)
    };
    // narrow-channel effect
    let factor = if has_ox {
        0.125 * p.delta * 2.0 * std::f64::consts::PI * EPS_SI / ox_unscaled * leff
    } else {
        0.0
    };
    let eta = 1.0 + factor;
    let vbin = p.vbi + factor * phi_min_vbs;
    let (gamasd, dgddvb, dgdvds, dgddb2);
    if p.gamma > 0.0 || p.nsub > 0.0 {
        let xwd = p.xd * barg;
        let xws = p.xd * sarg1;
        let mut argss = 0.0;
        let mut argsd = 0.0;
        let mut dbargs = 0.0;
        let mut dbargd = 0.0;
        let mut dgdvds_ = 0.0;
        let mut dgddb2_ = 0.0;
        let (mut args, mut argd, mut argxs, mut argxd) = (0.0, 0.0, 0.0, 0.0);
        if p.xj > 0.0 {
            let tmp = 2.0 / p.xj;
            argxs = 1.0 + xws * tmp;
            argxd = 1.0 + xwd * tmp;
            args = argxs.sqrt();
            argd = argxd.sqrt();
            let tmp = 0.5 * p.xj / leff;
            argss = tmp * (args - 1.0);
            argsd = tmp * (argd - 1.0);
        }
        gamasd = p.gamma * (1.0 - argss - argsd);
        let dbxwd = p.xd * dbrgdb;
        let dbxws = p.xd * dsrgdb;
        if p.xj > 0.0 {
            let tmp = 0.5 / leff;
            dbargs = tmp * dbxws / args;
            dbargd = tmp * dbxwd / argd;
            let dasdb2 = -p.xd * (d2sdb2 + dsrgdb * dsrgdb * p.xd / (p.xj * argxs)) / (leff * args);
            let daddb2 = -p.xd * (d2bdb2 + dbrgdb * dbrgdb * p.xd / (p.xj * argxd)) / (leff * argd);
            dgddb2_ = -0.5 * p.gamma * (dasdb2 + daddb2);
        }
        dgddvb = -p.gamma * (dbargs + dbargd);
        if p.xj > 0.0 {
            let ddxwd = -dbxwd;
            dgdvds_ = -p.gamma * 0.5 * ddxwd / (leff * argd);
        }
        dgdvds = dgdvds_;
        dgddb2 = dgddb2_;
    } else {
        gamasd = p.gamma;
        dgddvb = 0.0;
        dgdvds = 0.0;
        dgddb2 = 0.0;
    }
    let mut von = vbin + gamasd * sarg1;
    let mut vdsat;
    let mut out = ChanOut::default();
    let mut xn = 1.0;
    let mut argg = 0.0;
    let use_nfs = p.nfs != 0.0 && has_ox;
    if use_nfs {
        let cfs = CHARGE * p.nfs * 1e4;
        let cdonco = -(gamasd * dsrgdb + dgddvb * sarg1) + factor;
        xn = 1.0 + cfs / ox_unscaled * p.w * leff + cdonco;
        let tmp = vt * xn;
        von += tmp;
        argg = 1.0 / tmp;
    } else if lvgs <= vbin {
        out.von = von;
        return out;
    }
    let vgst = lvgs - von;
    let sarg3 = sarg1 * sarg1 * sarg1;
    let sbiarg = p.pb.sqrt();
    let mut gammad = gamasd;
    let mut dgdvbs = dgddvb;
    let mut body = barg * barg * barg - sarg3;
    let mut gdbdv = 2.0 * gammad * (barg * barg * dbrgdb - sarg1 * sarg1 * dsrgdb);
    let mut dodvbs = -factor + dgdvbs * sarg1 + gammad * dsrgdb;
    let mut dodvds = 0.0;
    let mut dxndvd = 0.0;
    let mut dxndvb = 0.0;
    if use_nfs {
        dxndvb = 2.0 * dgdvbs * dsrgdb + gammad * d2sdb2 + dgddb2 * sarg1;
        dodvbs += vt * dxndvb;
        dxndvd = dgdvds * dsrgdb;
        dodvds = dgdvds * sarg1 + vt * dxndvd;
    }
    // effective mobility
    let (ufact, ueff, dudvgs, dudvds, dudvbs);
    let ucrit_v = if has_ox {
        p.ucrit * 100.0 * EPS_SI / p.cox_a
    } else {
        f64::INFINITY
    };
    if has_ox && vgst > ucrit_v {
        let f = (p.uexp * (ucrit_v / vgst).ln()).exp();
        ufact = f;
        ueff = p.uo * 1e-4 * f;
        dudvgs = -f * p.uexp / vgst;
        dudvds = 0.0;
        dudvbs = p.uexp * f * dodvbs / vgst;
    } else {
        ufact = 1.0;
        ueff = p.uo * 1e-4;
        dudvgs = 0.0;
        dudvds = 0.0;
        dudvbs = 0.0;
    }
    // saturation voltage (Grove-Frohman)
    let mut vgsx = lvgs;
    gammad = gamasd / eta;
    dgdvbs = dgddvb;
    if use_nfs {
        vgsx = lvgs.max(von);
    }
    let (mut dsdvgs, mut dsdvbs);
    if gammad > 0.0 {
        let gammd2 = gammad * gammad;
        let argv = (vgsx - vbin) / eta + phi_min_vbs;
        if argv <= 0.0 {
            vdsat = 0.0;
            dsdvgs = 0.0;
            dsdvbs = 0.0;
        } else {
            let arg1 = (1.0 + 4.0 * argv / gammd2).sqrt();
            vdsat = (vgsx - vbin) / eta + gammd2 * (1.0 - arg1) / 2.0;
            if vdsat > 0.0 {
                dsdvgs = (1.0 - 1.0 / arg1) / eta;
                dsdvbs = (gammad * (1.0 - arg1) + 2.0 * argv / (gammad * arg1)) / eta * dgdvbs
                    + 1.0 / arg1
                    + factor * dsdvgs;
            } else {
                // clamped: LTspice drops the derivatives too (oracle; SPICE3
                // keeps them, giving gm != 0 at zero current)
                vdsat = 0.0;
                dsdvgs = 0.0;
                dsdvbs = 0.0;
            }
        }
    } else {
        vdsat = ((vgsx - vbin) / eta).max(0.0);
        dsdvgs = 1.0;
        dsdvbs = 0.0;
    }
    if p.vmax > 0.0 {
        // Baum's scattering-limited velocity saturation (quartic in sqrt)
        let gammd2 = gammad * gammad;
        let v1 = (vgsx - vbin) / eta + phi_min_vbs;
        let v2 = phi_min_vbs;
        let xv = p.vmax * leff / ueff;
        let a1 = gammad / 0.75;
        let b1 = -2.0 * (v1 + xv);
        let c1 = -2.0 * gammad * xv;
        let d1 = 2.0 * v1 * (v2 + xv) - v2 * v2 - 4.0 / 3.0 * gammad * sarg3;
        let a = -b1;
        let b = a1 * c1 - 4.0 * d1;
        let c = -d1 * (a1 * a1 - 4.0 * b1) - c1 * c1;
        let r = -a * a / 3.0 + b;
        let s = 2.0 * a * a * a / 27.0 - a * b / 3.0 + c;
        let r3 = r * r * r;
        let s2 = s * s;
        let pp = s2 / 4.0 + r3 / 27.0;
        let p0 = pp.abs();
        let p2 = p0.sqrt();
        let y3 = if pp < 0.0 {
            let ro = ((s2 / 4.0 + p0).sqrt().ln() / 3.0).exp();
            let fi = (-2.0 * p2 / s).atan();
            2.0 * ro * (fi / 3.0).cos() - a / 3.0
        } else {
            let p3 = ((-s / 2.0 + p2).abs().ln() / 3.0).exp();
            let p4 = ((-s / 2.0 - p2).abs().ln() / 3.0).exp();
            p3 + p4 - a / 3.0
        };
        let _ = gammd2;
        let a3 = (a1 * a1 / 4.0 - b1 + y3).sqrt();
        let b3 = (y3 * y3 / 4.0 - d1).sqrt();
        let mut x4 = [0.0f64; 8];
        let mut iknt = 0usize;
        for i in 0..4 {
            let a4 = a1 / 2.0 + SIG1[i] * a3;
            let b4 = y3 / 2.0 + SIG2[i] * b3;
            let delta4 = a4 * a4 / 4.0 - b4;
            if delta4 < 0.0 {
                continue;
            }
            let tmp = delta4.sqrt();
            x4[iknt] = -a4 / 2.0 + tmp;
            iknt += 1;
            x4[iknt] = -a4 / 2.0 - tmp;
            iknt += 1;
        }
        let mut jknt = 0;
        let mut xvalid = 0.0;
        for &x in x4.iter().take(iknt) {
            if x <= 0.0 {
                continue;
            }
            let poly = x * x * x * x + a1 * x * x * x + b1 * x * x + c1 * x + d1;
            if poly.abs() > 1e-6 {
                continue;
            }
            jknt += 1;
            if jknt <= 1 || x <= xvalid {
                xvalid = x;
            }
        }
        if jknt > 0 {
            vdsat = xvalid * xvalid - phi_min_vbs;
        }
    }
    // effective channel length
    let (mut bsarg, mut dbsrdb, mut bodys, mut gdbdvs) = (0.0, 0.0, 0.0, 0.0);
    let (mut dldvgs, mut dldvds, mut dldvbs) = (0.0, 0.0, 0.0);
    if lvds != 0.0 {
        gammad = gamasd;
        if lvbs - vdsat <= 0.0 {
            bsarg = (vdsat + phi_min_vbs).sqrt();
            dbsrdb = -0.5 / bsarg;
        } else {
            let sphi = phi.sqrt();
            let sphi3 = phi * sphi;
            bsarg = sphi / (1.0 + 0.5 * (lvbs - vdsat) / phi);
            dbsrdb = -0.5 * bsarg * bsarg / sphi3;
        }
        bodys = bsarg * bsarg * bsarg - sarg3;
        gdbdvs = 2.0 * gammad * (bsarg * bsarg * dbsrdb - sarg1 * sarg1 * dsrgdb);
        let mut dldsat = None;
        if p.vmax <= 0.0 {
            if p.nsub != 0.0 && xlamda <= 0.0 {
                let argv = (lvds - vdsat) / 4.0;
                let sargv = (1.0 + argv * argv).sqrt();
                let arg1 = (argv + sargv).sqrt();
                let xlfact = p.xd / (leff * lvds);
                xlamda = xlfact * arg1;
                dldsat = Some(lvds * xlamda / (8.0 * sargv));
            }
        } else {
            let argv = (vgsx - vbin) / eta - vdsat;
            let xdv = p.xd / p.neff.sqrt();
            let xlv = p.vmax * xdv / (2.0 * ueff);
            let vqchan = argv - gammad * bsarg;
            let dqdsat = -1.0 + gammad * dbsrdb;
            let vl = p.vmax * leff;
            let dfunds = vl * dqdsat - ueff * vqchan;
            let dfundg = (vl - ueff * vdsat) / eta;
            let dfundb =
                -vl * (1.0 + dqdsat - factor / eta) + ueff * (gdbdvs - dgdvbs * bodys / 1.5) / eta;
            dsdvgs = -dfundg / dfunds;
            dsdvbs = -dfundb / dfunds;
            if p.nsub != 0.0 && xlamda <= 0.0 {
                let argv = (lvds - vdsat).max(0.0);
                let xls = (xlv * xlv + argv).sqrt();
                let xlfact = xdv / (leff * lvds);
                xlamda = xlfact * (xls - xlv);
                dldsat = Some(xdv / (2.0 * xls) / leff);
            }
        }
        if let Some(dldsat) = dldsat {
            dldvgs = dldsat * dsdvgs;
            dldvds = -xlamda + dldsat;
            dldvbs = dldsat * dsdvbs;
        }
    }
    // limit channel shortening at punch-through
    let mut xwb = p.xd * sbiarg;
    let xld = leff - xwb;
    let mut clfact = 1.0 - xlamda * lvds;
    dldvds = -xlamda - dldvds;
    let mut xleff = leff * clfact;
    let deltal = xlamda * lvds * leff;
    if p.nsub == 0.0 {
        xwb = 0.25e-6;
    }
    let punch = xleff < xwb;
    if punch {
        xleff = xwb / (1.0 + (deltal - xld) / xwb);
        clfact = xleff / leff;
        let dfact = xleff * xleff / (xwb * xwb);
        dldvgs *= dfact;
        dldvds *= dfact;
        dldvbs *= dfact;
    }
    let beta1 = p.beta * ufact / clfact;
    gammad = gamasd;
    dgdvbs = dgddvb;
    out.von = von;
    out.vdsat = vdsat;
    if lvds <= 1.0e-10 {
        if lvgs <= von {
            if use_nfs {
                out.gds = beta1 * (von - vbin - gammad * sarg1) * (argg * (lvgs - von)).exp();
            }
        } else {
            out.gds = beta1 * (lvgs - vbin - gammad * sarg1);
        }
        return out;
    }
    // without Nfs every bias that gets here (lvgs > vbin) is "on"
    if use_nfs && lvgs <= von {
        // subthreshold
        if vdsat <= 0.0 {
            return out;
        }
        let vdson = vdsat.min(lvds);
        if lvds > vdsat {
            barg = bsarg;
            dbrgdb = dbsrdb;
            body = bodys;
            gdbdv = gdbdvs;
        }
        let _ = dbrgdb;
        let cdson = beta1 * ((von - vbin - eta * vdson * 0.5) * vdson - gammad * body / 1.5);
        let didvds = beta1 * (von - vbin - eta * vdson - gammad * barg);
        let mut gdson = -cdson * dldvds / clfact - beta1 * dgdvds * body / 1.5;
        if lvds < vdsat {
            gdson += didvds;
        }
        let mut gbson = -cdson * dldvbs / clfact
            + beta1 * (dodvbs * vdson + factor * vdson - dgdvbs * body / 1.5 - gdbdv);
        if lvds > vdsat {
            gbson += didvds * dsdvbs;
        }
        let expg = (argg * (lvgs - von)).exp();
        out.cdrain = cdson * expg;
        let gmw = out.cdrain * argg;
        out.gm = gmw;
        if lvds > vdsat {
            out.gm = gmw + didvds * dsdvgs * expg;
        }
        let tmp = gmw * (lvgs - von) / xn;
        out.gds = gdson * expg - out.gm * dodvds - tmp * dxndvd;
        out.gmbs = gbson * expg - out.gm * dodvbs - tmp * dxndvb;
        return out;
    }
    // At punch-through (the limited xleff above) LTspice adds the
    // saturation current of a channel of length xwb, in the linear and the
    // saturation region alike (oracle: coverage mos2_dc1 lambda=0.3 and
    // mos2_dc2 nsub=1e14; the extra is independent of L and Vds and equals
    // kp*W/xwb times the saturation body term at vdsat).
    if punch {
        let beta_x = p.beta * ufact * leff / xwb;
        let cdx = beta_x * ((lvgs - vbin - eta * vdsat / 2.0) * vdsat - gammad * bodys / 1.5);
        let t = beta_x * (lvgs - vbin - eta * vdsat - gammad * bsarg);
        out.cdrain += cdx;
        out.gm += cdx * dudvgs / ufact + beta_x * vdsat + t * dsdvgs;
        out.gds += cdx * dudvds / ufact - beta_x * dgdvds * bodys / 1.5;
        out.gmbs += cdx * dudvbs / ufact
            - beta_x * (gdbdvs + dgdvbs * bodys / 1.5 - factor * vdsat)
            + t * dsdvbs;
    }
    if lvds <= vdsat {
        // linear region
        let cd = beta1 * ((lvgs - vbin - eta * lvds / 2.0) * lvds - gammad * body / 1.5);
        out.cdrain += cd;
        out.gm += cd * (dudvgs / ufact - dldvgs / clfact) + beta1 * lvds;
        out.gds += cd * (dudvds / ufact - dldvds / clfact)
            + beta1 * (lvgs - vbin - eta * lvds - gammad * barg - dgdvds * body / 1.5);
        out.gmbs += cd * (dudvbs / ufact - dldvbs / clfact)
            - beta1 * (gdbdv + dgdvbs * body / 1.5 - factor * lvds);
    } else {
        // saturation region
        let cd = beta1 * ((lvgs - vbin - eta * vdsat / 2.0) * vdsat - gammad * bodys / 1.5);
        out.cdrain += cd;
        let t = beta1 * (lvgs - vbin - eta * vdsat - gammad * bsarg);
        out.gm += cd * (dudvgs / ufact - dldvgs / clfact) + beta1 * vdsat + t * dsdvgs;
        out.gds += -cd * dldvds / clfact - beta1 * dgdvds * bodys / 1.5;
        out.gmbs += cd * (dudvbs / ufact - dldvbs / clfact)
            - beta1 * (gdbdvs + dgdvbs * bodys / 1.5 - factor * vdsat)
            + t * dsdvbs;
    }
    out
}

/// Instance constants of the level-3 equations.
#[derive(Debug, Clone, Default)]
pub struct Mos3Par {
    pub phi: f64,
    /// `type * tVbi`.
    pub vbi: f64,
    pub gamma: f64,
    pub xj: f64,
    /// Depletion-width coefficient sqrt(2 eps_si/(q Nsub)) (0 without Nsub).
    pub xd: f64,
    /// alpha = 2 eps_si/(q Nsub).
    pub alpha: f64,
    pub ld: f64,
    /// Narrow-width factor delta*pi*eps_si/(2 Cox').
    pub narrow: f64,
    pub weff: f64,
    pub leff: f64,
    pub eta: f64,
    pub cox_a: f64,
    pub nfs: f64,
    pub theta: f64,
    /// Surface mobility at temperature (cm^2/Vs).
    pub us0: f64,
    pub vmax: f64,
    pub kappa: f64,
    pub beta: f64,
    /// SPICE2 / SPICE3f5 channel-length modulation (no `kappa` in Emax,
    /// no smoothing at Vdsat).
    pub classic_clm: bool,
}

/// SPICE level-3 drain current (`moseq3`).
pub fn moseq3(p: &Mos3Par, lvgs: f64, lvds: f64, lvbs: f64, vt: f64) -> ChanOut {
    const C0: f64 = 0.0631353;
    const C1: f64 = 0.8013292;
    const C2: f64 = -0.01110777;
    let leff = p.leff;
    let oneoverxl = 1.0 / leff;
    let eta = p.eta * 8.15e-22 / (p.cox_a * leff * leff * leff);
    let (mut phibs, mut sqphbs, mut dsqdvb);
    if lvbs <= 0.0 {
        phibs = p.phi - lvbs;
        sqphbs = phibs.sqrt();
        dsqdvb = -0.5 / sqphbs;
    } else {
        let sqphis = p.phi.sqrt();
        let sqphs3 = p.phi * sqphis;
        sqphbs = sqphis / (1.0 + lvbs / (p.phi + p.phi));
        phibs = sqphbs * sqphbs;
        dsqdvb = -phibs / (sqphs3 + sqphs3);
    }
    // phi(T) turns negative at a few hundred C; LTspice keeps going with
    // no body charge there (oracle: Level=3 Kp=50u Vto=.7 Tox=50n equals
    // level 1 to 5 digits at 250-500 C), where the square roots give NaN
    let flat = !(phibs > 0.0 && sqphbs.is_finite() && dsqdvb.is_finite());
    if flat {
        phibs = 0.0;
        sqphbs = 0.0;
        dsqdvb = 0.0;
    }
    let (fshort, dfsdvb);
    if p.xj != 0.0 && p.xd != 0.0 && !flat {
        let wps = p.xd * sqphbs;
        let oneoverxj = 1.0 / p.xj;
        let xjonxl = p.xj * oneoverxl;
        let djonxj = p.ld * oneoverxj;
        let wponxj = wps * oneoverxj;
        let wconxj = C0 + C1 * wponxj + C2 * wponxj * wponxj;
        let arga = wconxj + djonxj;
        let argc = wponxj / (1.0 + wponxj);
        let argb = (1.0 - argc * argc).sqrt();
        fshort = 1.0 - xjonxl * (arga * argb - djonxj);
        let dwpdvb = p.xd * dsqdvb;
        let dadvb = (C1 + C2 * (wponxj + wponxj)) * dwpdvb * oneoverxj;
        let dbdvb = -argc * argc * (1.0 - argc) * dwpdvb / (argb * wps);
        dfsdvb = -xjonxl * (dadvb * argb + arga * dbdvb);
    } else {
        fshort = 1.0;
        dfsdvb = 0.0;
    }
    let gammas = p.gamma * fshort;
    let fbodys = if flat {
        0.0
    } else {
        0.5 * gammas / (sqphbs + sqphbs)
    };
    let fbody = fbodys + p.narrow / p.weff;
    let onfbdy = 1.0 / (1.0 + fbody);
    let dfbdvb = if flat {
        0.0
    } else {
        -fbodys * dsqdvb / sqphbs + fbodys * dfsdvb / fshort
    };
    let qbonco = gammas * sqphbs + p.narrow * phibs / p.weff;
    let dqbdvb = gammas * dsqdvb + p.gamma * dfsdvb * sqphbs - p.narrow / p.weff;
    let vbix = p.vbi - eta * lvds;
    let vth = vbix + qbonco;
    let dvtdvd = -eta;
    let dvtdvb = dqbdvb;
    let mut von = vth;
    let mut xn = 1.0;
    let (mut dxndvb, mut dvodvd, mut dvodvb) = (0.0, 0.0, 0.0);
    let mut out = ChanOut::default();
    if p.nfs != 0.0 {
        let csonco = CHARGE * p.nfs * 1e4 / p.cox_a;
        let cdonco = if flat { 0.0 } else { qbonco / (phibs + phibs) };
        xn = 1.0 + csonco + cdonco;
        von = vth + vt * xn;
        dxndvb = if flat {
            0.0
        } else {
            dqbdvb / (phibs + phibs) - qbonco * dsqdvb / (phibs * sqphbs)
        };
        dvodvd = dvtdvd;
        dvodvb = dvtdvb + vt * dxndvb;
    } else if lvgs <= von {
        out.von = von;
        return out;
    }
    let vgsx = lvgs.max(von);
    let onfg = 1.0 + p.theta * (vgsx - vth);
    let fgate = 1.0 / onfg;
    let us = p.us0 * 1e-4 * fgate;
    let dfgdvg = -p.theta * fgate * fgate;
    let dfgdvd = -dfgdvg * dvtdvd;
    let dfgdvb = -dfgdvg * dvtdvb;
    let mut vdsat = (vgsx - vth) * onfbdy;
    let (dvsdvg, dvsdvd, dvsdvb);
    let mut onvdsc = 0.0;
    if p.vmax <= 0.0 {
        dvsdvg = onfbdy;
        dvsdvd = -dvsdvg * dvtdvd;
        dvsdvb = -dvsdvg * dvtdvb - vdsat * dfbdvb * onfbdy;
    } else {
        let vdsc = leff * p.vmax / us;
        onvdsc = 1.0 / vdsc;
        let arga = (vgsx - vth) * onfbdy;
        let argb = (arga * arga + vdsc * vdsc).sqrt();
        vdsat = arga + vdsc - argb;
        let dvsdga = (1.0 - arga / argb) * onfbdy;
        dvsdvg = dvsdga - (1.0 - vdsc / argb) * vdsc * dfgdvg * onfg;
        dvsdvd = -dvsdvg * dvtdvd;
        dvsdvb = -dvsdvg * dvtdvb - arga * dvsdga * dfbdvb;
    }
    out.von = von;
    out.vdsat = vdsat;
    let vdsx = lvds.min(vdsat);
    let mut beta = p.beta;
    if vdsx == 0.0 {
        beta *= fgate;
        // LTspice leaves out SPICE's weak-inversion factor here (oracle)
        out.gds = beta * (vgsx - vth);
        return out;
    }
    let cdo = vgsx - vth - 0.5 * (1.0 + fbody) * vdsx;
    let dcodvb = -dvtdvb - 0.5 * dfbdvb * vdsx;
    let cdnorm = cdo * vdsx;
    let mut gm = vdsx;
    // LTspice keeps SPICE2's derivative expressions here (linear-region
    // gds form in every region, no theta term in gmbs, full dfdrain/dvds);
    // the AC conductances match the oracle only this way
    let mut gds = vgsx - vth - (1.0 + fbody + dvtdvd) * vdsx;
    let mut gmbs = dcodvb * vdsx;
    let cd1 = beta * cdnorm;
    beta *= fgate;
    let mut cdrain = beta * cdnorm;
    gm = beta * gm + dfgdvg * cd1;
    gds = beta * gds + dfgdvd * cd1;
    gmbs *= beta;
    let (mut fdrain, mut dfddvg, mut dfddvd, mut dfddvb) = (0.0, 0.0, 0.0, 0.0);
    if p.vmax > 0.0 {
        fdrain = 1.0 / (1.0 + vdsx * onvdsc);
        let fd2 = fdrain * fdrain;
        let arga = fd2 * vdsx * onvdsc * onfg;
        dfddvg = -dfgdvg * arga;
        dfddvd = -dfgdvd * arga - fd2 * onvdsc;
        dfddvb = -dfgdvb * arga;
        gm = fdrain * gm + dfddvg * cdrain;
        gds = fdrain * gds + dfddvd * cdrain;
        gmbs = fdrain * gmbs + dfddvb * cdrain;
        cdrain *= fdrain;
    }
    // channel-length modulation
    let mut gds0 = 0.0;
    let clm: Option<(f64, f64, f64, f64, f64)> = if lvds <= vdsat {
        if p.vmax > 0.0 || p.alpha == 0.0 || p.classic_clm {
            None
        } else {
            let a = lvds / vdsat;
            let mut delxl = (p.kappa * p.alpha * vdsat / 8.0).sqrt();
            let dldvd = 4.0 * delxl * a * a * a / vdsat;
            let a4 = a * a * a * a;
            delxl *= a4;
            Some((delxl, dldvd, 0.0, -dldvd, 0.0))
        }
    } else if p.vmax <= 0.0 {
        let (delxl, dldvd) = if p.classic_clm {
            let d = (p.kappa * (lvds - vdsat) * p.alpha).sqrt();
            (d, 0.5 * d / (lvds - vdsat))
        } else {
            let x = lvds - vdsat + vdsat / 8.0;
            let d = (p.kappa * p.alpha * x).sqrt();
            (d, 0.5 * d / x)
        };
        Some((delxl, dldvd, 0.0, -dldvd, 0.0))
    } else if p.alpha == 0.0 {
        None
    } else {
        let cdsat = cdrain;
        let gdsat = (cdsat * (1.0 - fdrain) * onvdsc).max(1.0e-12);
        let gdoncd = gdsat / cdsat;
        let gdonfd = gdsat / (1.0 - fdrain);
        let gdonfg = gdsat * onfg;
        let dgdvg = gdoncd * gm - gdonfd * dfddvg + gdonfg * dfgdvg;
        let dgdvd = gdoncd * gds - gdonfd * dfddvd + gdonfg * dfgdvd;
        let dgdvb = gdoncd * gmbs - gdonfd * dfddvb + gdonfg * dfgdvb;
        let emax = if p.classic_clm {
            cdsat * oneoverxl / gdsat
        } else {
            p.kappa * cdsat * oneoverxl / gdsat
        };
        let emoncd = emax / cdsat;
        let emongd = emax / gdsat;
        let demdvg = emoncd * gm - emongd * dgdvg;
        let demdvd = emoncd * gds - emongd * dgdvd;
        let demdvb = emoncd * gmbs - emongd * dgdvb;
        let arga = 0.5 * emax * p.alpha;
        let argc = p.kappa * p.alpha;
        let argb = (arga * arga + argc * (lvds - vdsat)).sqrt();
        let delxl = argb - arga;
        let (dldvd, dldem) = if argb != 0.0 {
            (argc / (argb + argb), 0.5 * (arga / argb - 1.0) * p.alpha)
        } else {
            (0.0, 0.0)
        };
        Some((
            delxl,
            dldvd,
            dldem * demdvg,
            dldem * demdvd - dldvd,
            dldem * demdvb,
        ))
    };
    if let Some((mut delxl, mut dldvd, mut ddldvg, mut ddldvd, mut ddldvb)) = clm {
        // punch-through approximation
        if delxl > 0.5 * leff {
            delxl = leff - leff * leff / (4.0 * delxl);
            let arga = 4.0 * (leff - delxl) * (leff - delxl) / (leff * leff);
            ddldvg *= arga;
            ddldvd *= arga;
            ddldvb *= arga;
            dldvd *= arga;
        }
        let dlonxl = delxl * oneoverxl;
        let xlfact = 1.0 / (1.0 - dlonxl);
        cdrain *= xlfact;
        let diddl = cdrain / (leff - delxl);
        gm = gm * xlfact + diddl * ddldvg;
        gmbs = gmbs * xlfact + diddl * ddldvb;
        gds0 = diddl * ddldvd;
        gm += gds0 * dvsdvg;
        gmbs += gds0 * dvsdvb;
        gds = gds * xlfact + diddl * dldvd + gds0 * dvsdvd;
    }
    if lvgs < von {
        // weak inversion
        let onxn = 1.0 / xn;
        let ondvt = onxn / vt;
        let wfact = ((lvgs - von) * ondvt).exp();
        cdrain *= wfact;
        let gms = gm * wfact;
        let gmw = cdrain * ondvt;
        gm = gmw;
        if lvds > vdsat {
            gm += gds0 * dvsdvg * wfact;
        }
        gds = gds * wfact + (gms - gmw) * dvodvd;
        gmbs = gmbs * wfact + (gms - gmw) * dvodvb - gmw * (lvgs - von) * onxn * dxndvb;
    }
    out.cdrain = cdrain;
    out.gm = gm;
    out.gds = gds;
    out.gmbs = gmbs;
    out
}

/// Instance constants of the level-6 equations.
#[derive(Debug, Clone, Default)]
pub struct Mos6Par {
    pub phi: f64,
    pub vbi: f64,
    pub gamma: f64,
    pub gamma1: f64,
    pub sigma: f64,
    pub kv: f64,
    pub nv: f64,
    /// Kc' W/Leff (times the multiplier).
    pub betac: f64,
    pub nc: f64,
    pub lambda0: f64,
    pub lambda1: f64,
}

/// SPICE level-6 (Sakurai-Newton n-th power) drain current.
pub fn moseq6(p: &Mos6Par, lvgs: f64, lvds: f64, lvbs: f64) -> ChanOut {
    let sarg1 = if lvbs <= 0.0 {
        (p.phi - lvbs).sqrt()
    } else {
        let s = p.phi.sqrt();
        (s - lvbs / (s + s)).max(0.0)
    };
    let von = p.vbi + p.gamma * sarg1 - p.gamma1 * lvbs - p.sigma * lvds;
    let vgon = lvgs - von;
    let mut out = ChanOut {
        von,
        ..Default::default()
    };
    if vgon <= 0.0 {
        return out;
    }
    let vonbm = if sarg1 <= 0.0 {
        0.0
    } else if lvbs <= 0.0 {
        p.gamma1 + p.gamma / (sarg1 + sarg1)
    } else {
        p.gamma1 + p.gamma / 2.0 / p.phi.sqrt()
    };
    let lv = vgon.ln();
    let vdsat = p.kv * (lv * p.nv).exp();
    let idsat = p.betac * (lv * p.nc).exp();
    let lambda = p.lambda0 - p.lambda1 * lvbs;
    let mut cdrain = idsat * (1.0 + lambda * lvds);
    let mut gm = cdrain * p.nc / vgon;
    let mut gds = gm * p.sigma + idsat * lambda;
    let mut gmbs = gm * vonbm - idsat * p.lambda1 * lvds;
    if vdsat > lvds {
        let vdst = lvds / vdsat;
        let vdst2 = (2.0 - vdst) * vdst;
        let vdstg = -vdst * p.nv / vgon;
        let ivdst1 = cdrain * (2.0 - vdst - vdst);
        cdrain *= vdst2;
        gm = gm * vdst2 + ivdst1 * vdstg;
        gds = gds * vdst2 + ivdst1 * (1.0 / vdsat + vdstg * p.sigma);
        gmbs = gmbs * vdst2 + ivdst1 * vdstg * vonbm;
    }
    out.vdsat = vdsat;
    out.cdrain = cdrain;
    out.gm = gm;
    out.gds = gds;
    out.gmbs = gmbs;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Check gm/gds/gmbs against finite differences of cdrain.
    fn check_derivs(f: &dyn Fn(f64, f64, f64) -> ChanOut, pts: &[(f64, f64, f64)], tol: f64) {
        for &(vg, vd, vb) in pts {
            let h = 1e-6;
            let o = f(vg, vd, vb);
            let dg = (f(vg + h, vd, vb).cdrain - f(vg - h, vd, vb).cdrain) / (2.0 * h);
            let dd = (f(vg, vd + h, vb).cdrain - f(vg, vd - h, vb).cdrain) / (2.0 * h);
            let db = (f(vg, vd, vb + h).cdrain - f(vg, vd, vb - h).cdrain) / (2.0 * h);
            let sc = o.cdrain.abs() / vd.max(0.1) + 1e-12;
            assert!(
                (o.gm - dg).abs() <= tol * sc,
                "gm {} vs {dg} at {vg},{vd},{vb}",
                o.gm
            );
            assert!(
                (o.gds - dd).abs() <= tol * sc,
                "gds {} vs {dd} at {vg},{vd},{vb}",
                o.gds
            );
            assert!(
                (o.gmbs - db).abs() <= tol * sc,
                "gmbs {} vs {db} at {vg},{vd},{vb}",
                o.gmbs
            );
        }
    }

    const PTS: &[(f64, f64, f64)] = &[
        (2.0, 0.3, 0.0),
        (2.0, 4.0, 0.0),
        (3.0, 1.0, -1.0),
        (1.5, 2.5, -0.5),
        (4.0, 0.2, -2.0),
    ];

    #[test]
    fn mos3_derivatives() {
        // without Vmax/Theta/Kappa the (SPICE2-style) analytic derivatives
        // are exact (the channel-length modulation ignores dVdsat/dVgs)
        let p = Mos3Par {
            phi: 0.7,
            vbi: 0.7 - 0.4 * 0.7f64.sqrt(),
            gamma: 0.4,
            xj: 0.2e-6,
            xd: (2.0 * EPS_SI / (CHARGE * 1e22)).sqrt(),
            alpha: 0.0,
            ld: 0.05e-6,
            narrow: 0.0,
            weff: 10e-6,
            leff: 2e-6,
            eta: 0.05,
            cox_a: 3.45e-11 / 20e-9,
            nfs: 0.0,
            theta: 0.0,
            us0: 600.0,
            vmax: 0.0,
            kappa: 0.2,
            beta: 1e-4,
            classic_clm: false,
        };
        check_derivs(&|g, d, b| moseq3(&p, g, d, b, 0.0258), PTS, 1e-4);
    }

    #[test]
    fn mos3_oracle_conductances() {
        // LTspice 26.1.1 small-signal conductances of
        // NMOS(Level=3 Vto=0.7 Tox=20n Nsub=1e16 Uo=600 Theta=0.1 Vmax=1e5),
        // L=2u W=10u at Vgs=Vds=5, Vbs=0 (they are not the exact derivatives
        // of the current, which is reproduced here as well)
        let vt = super::super::junction::KOQ * 300.15;
        let cox_a = super::super::junction::EPS_OX / 20e-9;
        let nsub = 1e22;
        let phi = 2.0 * vt * (1e16 / 1.45e10f64).ln();
        let gamma = (2.0 * EPS_SI * CHARGE * nsub).sqrt() / cox_a;
        let alpha = 2.0 * EPS_SI / (CHARGE * nsub);
        let p = Mos3Par {
            phi,
            vbi: 0.7 - gamma * phi.sqrt(),
            gamma,
            xj: 0.0,
            xd: alpha.sqrt(),
            alpha,
            ld: 0.0,
            narrow: 0.0,
            weff: 10e-6,
            leff: 2e-6,
            eta: 0.0,
            cox_a,
            nfs: 0.0,
            theta: 0.1,
            us0: 600.0,
            vmax: 1e5,
            kappa: 0.2,
            beta: 600e-4 * cox_a * 5.0,
            classic_clm: false,
        };
        let o = moseq3(&p, 5.0, 5.0, 0.0, vt);
        let close = |a: f64, b: f64| (a - b).abs() / b.abs() < 1e-5;
        assert!(close(o.cdrain, 1.910_464_93e-3), "{o:?}");
        assert!(close(o.gm, 5.458_512e-4), "{o:?}");
        assert!(close(o.gds, 1.887_478e-4), "{o:?}");
        assert!(close(o.gmbs, 8.002_542e-5), "{o:?}");
    }

    #[test]
    fn mos2_derivatives() {
        let nsub = 1e16;
        let p = Mos2Par {
            phi: 0.7,
            vbi: 0.7 - 0.4 * 0.7f64.sqrt(),
            gamma: 0.4,
            nsub,
            xd: (2.0 * EPS_SI / (CHARGE * nsub * 1e6)).sqrt(),
            xj: 0.0,
            nfs: 0.0,
            leff: 2e-6,
            w: 10e-6,
            cox_a: 3.45e-11 / 20e-9,
            ucrit: 1e4,
            uexp: 0.1,
            uo: 600.0,
            vmax: 0.0,
            neff: 1.0,
            lambda: 0.02,
            beta: 1e-4,
            pb: 0.8,
            delta: 0.0,
        };
        check_derivs(&|g, d, b| moseq2(&p, g, d, b, 0.0258), PTS, 1e-3);
    }

    #[test]
    fn mos6_derivatives() {
        let p = Mos6Par {
            phi: 0.6,
            vbi: 0.7 - 0.3 * 0.6f64.sqrt(),
            gamma: 0.3,
            gamma1: 0.01,
            sigma: 0.02,
            kv: 2.0,
            nv: 0.6,
            betac: 1e-4,
            nc: 1.3,
            lambda0: 0.03,
            lambda1: 0.001,
        };
        check_derivs(&|g, d, b| moseq6(&p, g, d, b), PTS, 1e-4);
    }
}
