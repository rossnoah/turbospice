//! BSIMSOI 3.2 model/instance default processing (`b3soiset.c`).
//!
//! Translated from the Berkeley BSIMSOI 3.2 reference source (`b3soiset.c`,
//! release 02/24/04, Hui Wan; Copyright 1990 Regents of the University of
//! California, all rights reserved; authors Samuel Fung, Dennis Sinitsky,
//! Stephen Tang, Pin Su, Weidong Liu, Jan Feng, Wei Jin, Hui Wan). See the
//! module documentation of [`super`] for the terms of use.
#![allow(non_snake_case, non_upper_case_globals, unused_parens, clippy::all)]

use super::defs::{Inst, Model};
use crate::devices::bsim_common::*;

/// Fill in model defaults. `nomTemp` is the circuit nominal temperature (K).
pub fn setup_model(model: &mut Model, nomTemp: f64) {
    if !(truth(model.typeGiven)) {
        model.r#type = NMOS;
    }
    if !(truth(model.mobModGiven)) {
        model.mobMod = 1.0;
    }
    if !(truth(model.binUnitGiven)) {
        model.binUnit = 1.0;
    }
    if !(truth(model.paramChkGiven)) {
        model.paramChk = 0.0;
    }
    if !(truth(model.capModGiven)) {
        model.capMod = 2.0;
    }
    // if (!model->B3SOInoiModGiven)
    // model->B3SOInoiMod = 1; 	v3.2
    if !(truth(model.shModGiven)) {
        model.shMod = 0.0;
    }
    if !(truth(model.versionGiven)) {
        model.version = 2.0;
    }
    if !(truth(model.toxGiven)) {
        model.tox = 100.0e-10;
    }
    model.cox = 3.453133e-11 / model.tox;

    if !(truth(model.toxmGiven)) {
        model.toxm = model.tox;
    }
    // v3.2

    // v3.2
    if !(truth(model.soiModGiven)) {
        model.soiMod = 0.0;
    } else if model.soiMod != 0.0
        && model.soiMod != 1.0
        && model.soiMod != 2.0
        && model.soiMod != 3.0
    {
        model.soiMod = 0.0;
        // C2RS printf: printf ( "Warning: soiMod has been set to its default value: 0.\n" )
    }

    // v3.1 wanh added for RF
    if !(truth(model.rgateModGiven)) {
        model.rgateMod = 0.0;
    } else if model.rgateMod != 0.0
        && model.rgateMod != 1.0
        && model.rgateMod != 2.0
        && model.rgateMod != 3.0
    {
        model.rgateMod = 0.0;
        // C2RS printf: printf ( "Warning: rgateMod has been set to its default value: 0.\n" )
    }
    // v3.1 wanh added for RF end

    // v3.2 for noise
    if !(truth(model.fnoiModGiven)) {
        model.fnoiMod = 1.0;
    } else if model.fnoiMod != 0.0 && model.fnoiMod != 1.0 {
        model.fnoiMod = 1.0;
        // C2RS printf: printf ( "Waring: fnoiMod has been set to default value:1.\n" )
    }
    if !(truth(model.tnoiModGiven)) {
        model.tnoiMod = 0.0;
    } else if model.tnoiMod != 0.0 && model.tnoiMod != 1.0 {
        model.tnoiMod = 0.0;
        // C2RS printf: printf ( "Waring: tnoiMod has been set to default value:0.\n" )
    }
    if !(truth(model.tnoiaGiven)) {
        model.tnoia = 1.5;
    }
    if !(truth(model.tnoibGiven)) {
        model.tnoib = 3.5;
    }
    if !(truth(model.rnoiaGiven)) {
        model.rnoia = 0.577;
    }
    if !(truth(model.rnoibGiven)) {
        model.rnoib = 0.37;
    }
    if !(truth(model.ntnoiGiven)) {
        model.ntnoi = 1.0;
    }

    // v3.2 for noise end

    // v2.2.3
    if !(truth(model.dtoxcvGiven)) {
        model.dtoxcv = 0.0;
    }

    if !(truth(model.cdscGiven)) {
        model.cdsc = 2.4e-4;
    }
    // unit Q/V/m^2
    if !(truth(model.cdscbGiven)) {
        model.cdscb = 0.0;
    }
    // unit Q/V/m^2
    if !(truth(model.cdscdGiven)) {
        model.cdscd = 0.0;
    }
    // unit Q/V/m^2
    if !(truth(model.citGiven)) {
        model.cit = 0.0;
    }
    // unit Q/V/m^2
    if !(truth(model.nfactorGiven)) {
        model.nfactor = 1.0;
    }
    if !(truth(model.vsatGiven)) {
        model.vsat = 8.0e4;
    }
    // unit m/s
    if !(truth(model.atGiven)) {
        model.at = 3.3e4;
    }
    // unit m/s
    if !(truth(model.a0Given)) {
        model.a0 = 1.0;
    }
    if !(truth(model.agsGiven)) {
        model.ags = 0.0;
    }
    if !(truth(model.a1Given)) {
        model.a1 = 0.0;
    }
    if !(truth(model.a2Given)) {
        model.a2 = 1.0;
    }
    if !(truth(model.ketaGiven)) {
        model.keta = -0.6;
    }
    // unit  / V
    if !(truth(model.nsubGiven)) {
        model.nsub = 6.0e16;
    }
    // unit 1/cm3
    if !(truth(model.npeakGiven)) {
        model.npeak = 1.7e17;
    }
    // unit 1/cm3
    if !(truth(model.ngateGiven)) {
        model.ngate = 0.0;
    }
    // unit 1/cm3
    if !(truth(model.vbmGiven)) {
        model.vbm = -3.0;
    }
    if !(truth(model.xtGiven)) {
        model.xt = 1.55e-7;
    }
    if !(truth(model.kt1Given)) {
        model.kt1 = -0.11;
    }
    // unit V
    if !(truth(model.kt1lGiven)) {
        model.kt1l = 0.0;
    }
    // unit V*m
    if !(truth(model.kt2Given)) {
        model.kt2 = 0.022;
    }
    // No unit
    if !(truth(model.k3Given)) {
        model.k3 = 0.0;
    }
    if !(truth(model.k3bGiven)) {
        model.k3b = 0.0;
    }
    if !(truth(model.w0Given)) {
        model.w0 = 2.5e-6;
    }
    if !(truth(model.nlxGiven)) {
        model.nlx = 1.74e-7;
    }
    if !(truth(model.dvt0Given)) {
        model.dvt0 = 2.2;
    }
    if !(truth(model.dvt1Given)) {
        model.dvt1 = 0.53;
    }
    if !(truth(model.dvt2Given)) {
        model.dvt2 = -0.032;
    }
    // unit 1 / V

    if !(truth(model.dvt0wGiven)) {
        model.dvt0w = 0.0;
    }
    if !(truth(model.dvt1wGiven)) {
        model.dvt1w = 5.3e6;
    }
    if !(truth(model.dvt2wGiven)) {
        model.dvt2w = -0.032;
    }

    if !(truth(model.droutGiven)) {
        model.drout = 0.56;
    }
    if !(truth(model.dsubGiven)) {
        model.dsub = model.drout;
    }
    if !(truth(model.vth0Given)) {
        model.vth0 = if model.r#type == NMOS { 0.7 } else { -0.7 };
    }
    if !(truth(model.uaGiven)) {
        model.ua = 2.25e-9;
    }
    // unit m/V
    if !(truth(model.ua1Given)) {
        model.ua1 = 4.31e-9;
    }
    // unit m/V
    if !(truth(model.ubGiven)) {
        model.ub = 5.87e-19;
    }
    // unit (m/V)**2
    if !(truth(model.ub1Given)) {
        model.ub1 = -7.61e-18;
    }
    // unit (m/V)**2
    if !(truth(model.ucGiven)) {
        model.uc = if model.mobMod == 3.0 {
            -0.0465
        } else {
            -0.0465e-9
        };
    }
    if !(truth(model.uc1Given)) {
        model.uc1 = if model.mobMod == 3.0 {
            -0.056
        } else {
            -0.056e-9
        };
    }
    if !(truth(model.u0Given)) {
        model.u0 = if model.r#type == NMOS { 0.067 } else { 0.025 };
    }
    if !(truth(model.uteGiven)) {
        model.ute = -1.5;
    }
    if !(truth(model.voffGiven)) {
        model.voff = -0.08;
    }
    if !(truth(model.deltaGiven)) {
        model.delta = 0.01;
    }
    if !(truth(model.rdswGiven)) {
        model.rdsw = 100.0;
    }
    if !(truth(model.prwgGiven)) {
        model.prwg = 0.0;
    }
    // unit 1/V
    if !(truth(model.prwbGiven)) {
        model.prwb = 0.0;
    }
    if !(truth(model.prtGiven)) {
        model.prt = 0.0;
    }
    if !(truth(model.eta0Given)) {
        model.eta0 = 0.08;
    }
    // no unit
    if !(truth(model.etabGiven)) {
        model.etab = -0.07;
    }
    // unit  1/V
    if !(truth(model.pclmGiven)) {
        model.pclm = 1.3;
    }
    // no unit
    if !(truth(model.pdibl1Given)) {
        model.pdibl1 = 0.39;
    }
    // no unit
    if !(truth(model.pdibl2Given)) {
        model.pdibl2 = 0.0086;
    }
    // no unit
    if !(truth(model.pdiblbGiven)) {
        model.pdiblb = 0.0;
    }
    // 1/V
    if !(truth(model.pvagGiven)) {
        model.pvag = 0.0;
    }
    if !(truth(model.wrGiven)) {
        model.wr = 1.0;
    }
    if !(truth(model.dwgGiven)) {
        model.dwg = 0.0;
    }
    if !(truth(model.dwbGiven)) {
        model.dwb = 0.0;
    }
    if !(truth(model.b0Given)) {
        model.b0 = 0.0;
    }
    if !(truth(model.b1Given)) {
        model.b1 = 0.0;
    }
    if !(truth(model.alpha0Given)) {
        model.alpha0 = 0.0;
    }

    if !(truth(model.cgslGiven)) {
        model.cgsl = 0.0;
    }
    if !(truth(model.cgdlGiven)) {
        model.cgdl = 0.0;
    }
    if !(truth(model.ckappaGiven)) {
        model.ckappa = 0.6;
    }
    if !(truth(model.clcGiven)) {
        model.clc = 0.1e-7;
    }
    if !(truth(model.cleGiven)) {
        model.cle = 0.0;
    }
    if !(truth(model.tboxGiven)) {
        model.tbox = 3e-7;
    }
    if !(truth(model.tsiGiven)) {
        model.tsi = 1e-7;
    }
    if !(truth(model.xjGiven)) {
        model.xj = model.tsi;
    }
    if !(truth(model.rbodyGiven)) {
        model.rbody = 0.0;
    }
    if !(truth(model.rbshGiven)) {
        model.rbsh = 0.0;
    }
    if !(truth(model.rth0Given)) {
        model.rth0 = 0.0;
    }

    // v3.0 bug fix
    if !(truth(model.cth0Given)) {
        model.cth0 = 1e-5;
    }

    if !(truth(model.agidlGiven)) {
        model.agidl = 0.0;
    }
    if !(truth(model.bgidlGiven)) {
        model.bgidl = 0.0;
    }
    if !(truth(model.ngidlGiven)) {
        model.ngidl = 1.2;
    }
    if !(truth(model.ndiodeGiven)) {
        model.ndiode = 1.0;
    }
    if !(truth(model.ntunGiven)) {
        model.ntun = 10.0;
    }

    if !(truth(model.nrecf0Given)) {
        model.nrecf0 = 2.0;
    }
    if !(truth(model.nrecr0Given)) {
        model.nrecr0 = 10.0;
    }
    if !(truth(model.isbjtGiven)) {
        model.isbjt = 1e-6;
    }
    if !(truth(model.isdifGiven)) {
        model.isdif = 0.0;
    }
    if !(truth(model.isrecGiven)) {
        model.isrec = 1e-5;
    }
    if !(truth(model.istunGiven)) {
        model.istun = 0.0;
    }
    if !(truth(model.xbjtGiven)) {
        model.xbjt = 1.0;
    }
    //
    // if (!model->B3SOIxdifGiven)
    // model->B3SOIxdif = 1;
    //
    if !(truth(model.xdifGiven)) {
        model.xdif = model.xbjt;
    }

    if !(truth(model.xrecGiven)) {
        model.xrec = 1.0;
    }
    if !(truth(model.xtunGiven)) {
        model.xtun = 0.0;
    }
    if !(truth(model.ttGiven)) {
        model.tt = 1e-12;
    }
    if !(truth(model.asdGiven)) {
        model.asd = 0.3;
    }

    // unit degree celcius
    if !(truth(model.tnomGiven)) {
        model.tnom = nomTemp;
    }
    if !(truth(model.LintGiven)) {
        model.Lint = 0.0;
    }
    if !(truth(model.LlGiven)) {
        model.Ll = 0.0;
    }
    if !(truth(model.LlcGiven)) {
        model.Llc = 0.0;
    }
    // v2.2.3
    if !(truth(model.LlnGiven)) {
        model.Lln = 1.0;
    }
    if !(truth(model.LwGiven)) {
        model.Lw = 0.0;
    }
    if !(truth(model.LwcGiven)) {
        model.Lwc = 0.0;
    }
    // v2.2.3
    if !(truth(model.LwnGiven)) {
        model.Lwn = 1.0;
    }
    if !(truth(model.LwlGiven)) {
        model.Lwl = 0.0;
    }
    if !(truth(model.LwlcGiven)) {
        model.Lwlc = 0.0;
    }
    // v2.2.3
    if !(truth(model.LminGiven)) {
        model.Lmin = 0.0;
    }
    if !(truth(model.LmaxGiven)) {
        model.Lmax = 1.0;
    }
    if !(truth(model.WintGiven)) {
        model.Wint = 0.0;
    }
    if !(truth(model.WlGiven)) {
        model.Wl = 0.0;
    }
    if !(truth(model.WlcGiven)) {
        model.Wlc = 0.0;
    }
    // v2.2.3
    if !(truth(model.WlnGiven)) {
        model.Wln = 1.0;
    }
    if !(truth(model.WwGiven)) {
        model.Ww = 0.0;
    }
    if !(truth(model.WwcGiven)) {
        model.Wwc = 0.0;
    }
    // v2.2.3
    if !(truth(model.WwnGiven)) {
        model.Wwn = 1.0;
    }
    if !(truth(model.WwlGiven)) {
        model.Wwl = 0.0;
    }
    if !(truth(model.WwlcGiven)) {
        model.Wwlc = 0.0;
    }
    // v2.2.3
    if !(truth(model.WminGiven)) {
        model.Wmin = 0.0;
    }
    if !(truth(model.WmaxGiven)) {
        model.Wmax = 1.0;
    }
    if !(truth(model.dwcGiven)) {
        model.dwc = model.Wint;
    }
    if !(truth(model.dlcGiven)) {
        model.dlc = model.Lint;
    }
    if !(truth(model.dlcigGiven)) {
        model.dlcig = model.Lint;
    }
    // v3.0

    // v3.0
    if !(truth(model.vbs0pdGiven)) {
        model.vbs0pd = 0.0;
    }
    // v3.2
    if !(truth(model.vbs0fdGiven)) {
        model.vbs0fd = 0.5;
    }
    // v3.2
    if !(truth(model.vbsaGiven)) {
        model.vbsa = 0.0;
    }
    if !(truth(model.nofffdGiven)) {
        model.nofffd = 1.0;
    }
    if !(truth(model.vofffdGiven)) {
        model.vofffd = 0.0;
    }
    if !(truth(model.k1bGiven)) {
        model.k1b = 1.0;
    }
    if !(truth(model.k2bGiven)) {
        model.k2b = 0.0;
    }
    if !(truth(model.dk2bGiven)) {
        model.dk2b = 0.0;
    }
    if !(truth(model.dvbd0Given)) {
        model.dvbd0 = 0.0;
    }
    if !(truth(model.dvbd1Given)) {
        model.dvbd1 = 0.0;
    }
    if !(truth(model.moinFDGiven)) {
        model.moinFD = 1e3;
    }

    // v3.1 wanh added for RF
    if !(truth(model.xrcrg1Given)) {
        model.xrcrg1 = 12.0;
    }
    if !(truth(model.xrcrg2Given)) {
        model.xrcrg2 = 1.0;
    }
    if !(truth(model.rshgGiven)) {
        model.rshg = 0.1;
    }
    if !(truth(model.ngconGiven)) {
        model.ngcon = 1.0;
    }
    if !(truth(model.xgwGiven)) {
        model.xgw = 0.0;
    }
    if !(truth(model.xglGiven)) {
        model.xgl = 0.0;
    }
    // v3.1 wanh added for RF end

    // v2.2 release
    if !(truth(model.wth0Given)) {
        model.wth0 = 0.0;
    }
    if !(truth(model.rhaloGiven)) {
        model.rhalo = 1e15;
    }
    if !(truth(model.ntoxGiven)) {
        model.ntox = 1.0;
    }
    if !(truth(model.toxrefGiven)) {
        model.toxref = 2.5e-9;
    }
    if !(truth(model.ebgGiven)) {
        model.ebg = 1.2;
    }
    if !(truth(model.vevbGiven)) {
        model.vevb = 0.075;
    }
    if !(truth(model.alphaGB1Given)) {
        model.alphaGB1 = 0.35;
    }
    if !(truth(model.betaGB1Given)) {
        model.betaGB1 = 0.03;
    }
    if !(truth(model.vgb1Given)) {
        model.vgb1 = 300.0;
    }
    if !(truth(model.alphaGB2Given)) {
        model.alphaGB2 = 0.43;
    }
    if !(truth(model.betaGB2Given)) {
        model.betaGB2 = 0.05;
    }
    if !(truth(model.vecbGiven)) {
        model.vecb = 0.026;
    }
    if !(truth(model.vgb2Given)) {
        model.vgb2 = 17.0;
    }
    if !(truth(model.toxqmGiven)) {
        model.toxqm = model.tox;
    }
    if !(truth(model.voxhGiven)) {
        model.voxh = 5.0;
    }
    if !(truth(model.deltavoxGiven)) {
        model.deltavox = 0.005;
    }

    // v3.0
    if !(truth(model.igbModGiven)) {
        model.igbMod = 0.0;
    }
    if !(truth(model.igcModGiven)) {
        model.igcMod = 0.0;
    }
    if !(truth(model.nigcGiven)) {
        model.nigc = 1.0;
    }
    if !(truth(model.aigcGiven)) {
        model.aigc = if model.r#type == NMOS { 0.43 } else { 0.31 };
    }
    if !(truth(model.bigcGiven)) {
        model.bigc = if model.r#type == NMOS { 0.054 } else { 0.024 };
    }
    if !(truth(model.cigcGiven)) {
        model.cigc = if model.r#type == NMOS { 0.075 } else { 0.03 };
    }
    if !(truth(model.aigsdGiven)) {
        model.aigsd = if model.r#type == NMOS { 0.43 } else { 0.31 };
    }
    if !(truth(model.bigsdGiven)) {
        model.bigsd = if model.r#type == NMOS { 0.054 } else { 0.024 };
    }
    if !(truth(model.cigsdGiven)) {
        model.cigsd = if model.r#type == NMOS { 0.075 } else { 0.03 };
    }
    if !(truth(model.pigcdGiven)) {
        model.pigcd = 1.0;
    }
    if !(truth(model.poxedgeGiven)) {
        model.poxedge = 1.0;
    }

    // v2.0 release
    if !(truth(model.k1w1Given)) {
        model.k1w1 = 0.0;
    }
    if !(truth(model.k1w2Given)) {
        model.k1w2 = 0.0;
    }
    if !(truth(model.ketasGiven)) {
        model.ketas = 0.0;
    }
    if !(truth(model.dwbcGiven)) {
        model.dwbc = 0.0;
    }
    if !(truth(model.beta0Given)) {
        model.beta0 = 0.0;
    }
    if !(truth(model.beta1Given)) {
        model.beta1 = 0.0;
    }
    if !(truth(model.beta2Given)) {
        model.beta2 = 0.1;
    }
    if !(truth(model.vdsatii0Given)) {
        model.vdsatii0 = 0.9;
    }
    if !(truth(model.tiiGiven)) {
        model.tii = 0.0;
    }
    if !(truth(model.liiGiven)) {
        model.lii = 0.0;
    }
    if !(truth(model.sii0Given)) {
        model.sii0 = 0.5;
    }
    if !(truth(model.sii1Given)) {
        model.sii1 = 0.1;
    }
    if !(truth(model.sii2Given)) {
        model.sii2 = 0.0;
    }
    if !(truth(model.siidGiven)) {
        model.siid = 0.0;
    }
    if !(truth(model.fbjtiiGiven)) {
        model.fbjtii = 0.0;
    }
    if !(truth(model.esatiiGiven)) {
        model.esatii = 1e7;
    }
    if !(truth(model.lnGiven)) {
        model.ln = 2e-6;
    }
    if !(truth(model.vrec0Given)) {
        model.vrec0 = 0.0;
    }
    if !(truth(model.vtun0Given)) {
        model.vtun0 = 0.0;
    }
    if !(truth(model.nbjtGiven)) {
        model.nbjt = 1.0;
    }
    if !(truth(model.lbjt0Given)) {
        model.lbjt0 = 0.20e-6;
    }
    if !(truth(model.ldif0Given)) {
        model.ldif0 = 1.0;
    }
    if !(truth(model.vabjtGiven)) {
        model.vabjt = 10.0;
    }
    if !(truth(model.aelyGiven)) {
        model.aely = 0.0;
    }
    if !(truth(model.ahliGiven)) {
        model.ahli = 0.0;
    }
    if !(truth(model.rbodyGiven)) {
        model.rbody = 0.0;
    }
    if !(truth(model.rbshGiven)) {
        model.rbsh = 0.0;
    }
    if !(truth(model.ntrecfGiven)) {
        model.ntrecf = 0.0;
    }
    if !(truth(model.ntrecrGiven)) {
        model.ntrecr = 0.0;
    }
    if !(truth(model.ndifGiven)) {
        model.ndif = -1.0;
    }
    if !(truth(model.dlcbGiven)) {
        model.dlcb = 0.0;
    }
    if !(truth(model.fbodyGiven)) {
        model.fbody = 1.0;
    }
    if !(truth(model.tcjswgGiven)) {
        model.tcjswg = 0.0;
    }
    if !(truth(model.tpbswgGiven)) {
        model.tpbswg = 0.0;
    }
    if !(truth(model.acdeGiven)) {
        model.acde = 1.0;
    }
    if !(truth(model.moinGiven)) {
        model.moin = 15.0;
    }
    if !(truth(model.noffGiven)) {
        model.noff = 1.0;
    }
    // v3.2
    if !(truth(model.delvtGiven)) {
        model.delvt = 0.0;
    }
    if !(truth(model.kb1Given)) {
        model.kb1 = 1.0;
    }
    if !(truth(model.dlbgGiven)) {
        model.dlbg = 0.0;
    }

    // Added for binning - START
    // Length dependence
    // v3.1
    if !(truth(model.lxjGiven)) {
        model.lxj = 0.0;
    }
    if !(truth(model.lalphaGB1Given)) {
        model.lalphaGB1 = 0.0;
    }
    if !(truth(model.lalphaGB2Given)) {
        model.lalphaGB2 = 0.0;
    }
    if !(truth(model.lbetaGB1Given)) {
        model.lbetaGB1 = 0.0;
    }
    if !(truth(model.lbetaGB2Given)) {
        model.lbetaGB2 = 0.0;
    }
    if !(truth(model.lndifGiven)) {
        model.lndif = 0.0;
    }
    if !(truth(model.lntrecfGiven)) {
        model.lntrecf = 0.0;
    }
    if !(truth(model.lntrecrGiven)) {
        model.lntrecr = 0.0;
    }
    if !(truth(model.lxbjtGiven)) {
        model.lxbjt = 0.0;
    }
    if !(truth(model.lxdifGiven)) {
        model.lxdif = 0.0;
    }
    if !(truth(model.lxrecGiven)) {
        model.lxrec = 0.0;
    }
    if !(truth(model.lxtunGiven)) {
        model.lxtun = 0.0;
    }
    if !(truth(model.lcgdlGiven)) {
        model.lcgdl = 0.0;
    }
    if !(truth(model.lcgslGiven)) {
        model.lcgsl = 0.0;
    }
    if !(truth(model.lckappaGiven)) {
        model.lckappa = 0.0;
    }
    if !(truth(model.luteGiven)) {
        model.lute = 0.0;
    }
    if !(truth(model.lkt1Given)) {
        model.lkt1 = 0.0;
    }
    if !(truth(model.lkt2Given)) {
        model.lkt2 = 0.0;
    }
    if !(truth(model.lkt1lGiven)) {
        model.lkt1l = 0.0;
    }
    if !(truth(model.lua1Given)) {
        model.lua1 = 0.0;
    }
    if !(truth(model.lub1Given)) {
        model.lub1 = 0.0;
    }
    if !(truth(model.luc1Given)) {
        model.luc1 = 0.0;
    }
    if !(truth(model.latGiven)) {
        model.lat = 0.0;
    }
    if !(truth(model.lprtGiven)) {
        model.lprt = 0.0;
    }

    // v3.0
    if !(truth(model.lnigcGiven)) {
        model.lnigc = 0.0;
    }
    if !(truth(model.lpigcdGiven)) {
        model.lpigcd = 0.0;
    }
    if !(truth(model.lpoxedgeGiven)) {
        model.lpoxedge = 0.0;
    }
    if !(truth(model.laigcGiven)) {
        model.laigc = 0.0;
    }
    if !(truth(model.lbigcGiven)) {
        model.lbigc = 0.0;
    }
    if !(truth(model.lcigcGiven)) {
        model.lcigc = 0.0;
    }
    if !(truth(model.laigsdGiven)) {
        model.laigsd = 0.0;
    }
    if !(truth(model.lbigsdGiven)) {
        model.lbigsd = 0.0;
    }
    if !(truth(model.lcigsdGiven)) {
        model.lcigsd = 0.0;
    }

    if !(truth(model.lnpeakGiven)) {
        model.lnpeak = 0.0;
    }
    if !(truth(model.lnsubGiven)) {
        model.lnsub = 0.0;
    }
    if !(truth(model.lngateGiven)) {
        model.lngate = 0.0;
    }
    if !(truth(model.lvth0Given)) {
        model.lvth0 = 0.0;
    }
    if !(truth(model.lk1Given)) {
        model.lk1 = 0.0;
    }
    if !(truth(model.lk1w1Given)) {
        model.lk1w1 = 0.0;
    }
    if !(truth(model.lk1w2Given)) {
        model.lk1w2 = 0.0;
    }
    if !(truth(model.lk2Given)) {
        model.lk2 = 0.0;
    }
    if !(truth(model.lk3Given)) {
        model.lk3 = 0.0;
    }
    if !(truth(model.lk3bGiven)) {
        model.lk3b = 0.0;
    }
    if !(truth(model.lkb1Given)) {
        model.lkb1 = 0.0;
    }
    if !(truth(model.lw0Given)) {
        model.lw0 = 0.0;
    }
    if !(truth(model.lnlxGiven)) {
        model.lnlx = 0.0;
    }
    if !(truth(model.ldvt0Given)) {
        model.ldvt0 = 0.0;
    }
    if !(truth(model.ldvt1Given)) {
        model.ldvt1 = 0.0;
    }
    if !(truth(model.ldvt2Given)) {
        model.ldvt2 = 0.0;
    }
    if !(truth(model.ldvt0wGiven)) {
        model.ldvt0w = 0.0;
    }
    if !(truth(model.ldvt1wGiven)) {
        model.ldvt1w = 0.0;
    }
    if !(truth(model.ldvt2wGiven)) {
        model.ldvt2w = 0.0;
    }
    if !(truth(model.lu0Given)) {
        model.lu0 = 0.0;
    }
    if !(truth(model.luaGiven)) {
        model.lua = 0.0;
    }
    if !(truth(model.lubGiven)) {
        model.lub = 0.0;
    }
    if !(truth(model.lucGiven)) {
        model.luc = 0.0;
    }
    if !(truth(model.lvsatGiven)) {
        model.lvsat = 0.0;
    }
    if !(truth(model.la0Given)) {
        model.la0 = 0.0;
    }
    if !(truth(model.lagsGiven)) {
        model.lags = 0.0;
    }
    if !(truth(model.lb0Given)) {
        model.lb0 = 0.0;
    }
    if !(truth(model.lb1Given)) {
        model.lb1 = 0.0;
    }
    if !(truth(model.lketaGiven)) {
        model.lketa = 0.0;
    }
    if !(truth(model.lketasGiven)) {
        model.lketas = 0.0;
    }
    if !(truth(model.la1Given)) {
        model.la1 = 0.0;
    }
    if !(truth(model.la2Given)) {
        model.la2 = 0.0;
    }
    if !(truth(model.lrdswGiven)) {
        model.lrdsw = 0.0;
    }
    if !(truth(model.lprwbGiven)) {
        model.lprwb = 0.0;
    }
    if !(truth(model.lprwgGiven)) {
        model.lprwg = 0.0;
    }
    if !(truth(model.lwrGiven)) {
        model.lwr = 0.0;
    }
    if !(truth(model.lnfactorGiven)) {
        model.lnfactor = 0.0;
    }
    if !(truth(model.ldwgGiven)) {
        model.ldwg = 0.0;
    }
    if !(truth(model.ldwbGiven)) {
        model.ldwb = 0.0;
    }
    if !(truth(model.lvoffGiven)) {
        model.lvoff = 0.0;
    }
    if !(truth(model.leta0Given)) {
        model.leta0 = 0.0;
    }
    if !(truth(model.letabGiven)) {
        model.letab = 0.0;
    }
    if !(truth(model.ldsubGiven)) {
        model.ldsub = 0.0;
    }
    if !(truth(model.lcitGiven)) {
        model.lcit = 0.0;
    }
    if !(truth(model.lcdscGiven)) {
        model.lcdsc = 0.0;
    }
    if !(truth(model.lcdscbGiven)) {
        model.lcdscb = 0.0;
    }
    if !(truth(model.lcdscdGiven)) {
        model.lcdscd = 0.0;
    }
    if !(truth(model.lpclmGiven)) {
        model.lpclm = 0.0;
    }
    if !(truth(model.lpdibl1Given)) {
        model.lpdibl1 = 0.0;
    }
    if !(truth(model.lpdibl2Given)) {
        model.lpdibl2 = 0.0;
    }
    if !(truth(model.lpdiblbGiven)) {
        model.lpdiblb = 0.0;
    }
    if !(truth(model.ldroutGiven)) {
        model.ldrout = 0.0;
    }
    if !(truth(model.lpvagGiven)) {
        model.lpvag = 0.0;
    }
    if !(truth(model.ldeltaGiven)) {
        model.ldelta = 0.0;
    }
    if !(truth(model.lalpha0Given)) {
        model.lalpha0 = 0.0;
    }
    if !(truth(model.lfbjtiiGiven)) {
        model.lfbjtii = 0.0;
    }
    if !(truth(model.lbeta0Given)) {
        model.lbeta0 = 0.0;
    }
    if !(truth(model.lbeta1Given)) {
        model.lbeta1 = 0.0;
    }
    if !(truth(model.lbeta2Given)) {
        model.lbeta2 = 0.0;
    }
    if !(truth(model.lvdsatii0Given)) {
        model.lvdsatii0 = 0.0;
    }
    if !(truth(model.lliiGiven)) {
        model.llii = 0.0;
    }
    if !(truth(model.lesatiiGiven)) {
        model.lesatii = 0.0;
    }
    if !(truth(model.lsii0Given)) {
        model.lsii0 = 0.0;
    }
    if !(truth(model.lsii1Given)) {
        model.lsii1 = 0.0;
    }
    if !(truth(model.lsii2Given)) {
        model.lsii2 = 0.0;
    }
    if !(truth(model.lsiidGiven)) {
        model.lsiid = 0.0;
    }
    if !(truth(model.lagidlGiven)) {
        model.lagidl = 0.0;
    }
    if !(truth(model.lbgidlGiven)) {
        model.lbgidl = 0.0;
    }
    if !(truth(model.lngidlGiven)) {
        model.lngidl = 0.0;
    }
    if !(truth(model.lntunGiven)) {
        model.lntun = 0.0;
    }
    if !(truth(model.lndiodeGiven)) {
        model.lndiode = 0.0;
    }
    if !(truth(model.lnrecf0Given)) {
        model.lnrecf0 = 0.0;
    }
    if !(truth(model.lnrecr0Given)) {
        model.lnrecr0 = 0.0;
    }
    if !(truth(model.lisbjtGiven)) {
        model.lisbjt = 0.0;
    }
    if !(truth(model.lisdifGiven)) {
        model.lisdif = 0.0;
    }
    if !(truth(model.lisrecGiven)) {
        model.lisrec = 0.0;
    }
    if !(truth(model.listunGiven)) {
        model.listun = 0.0;
    }
    if !(truth(model.lvrec0Given)) {
        model.lvrec0 = 0.0;
    }
    if !(truth(model.lvtun0Given)) {
        model.lvtun0 = 0.0;
    }
    if !(truth(model.lnbjtGiven)) {
        model.lnbjt = 0.0;
    }
    if !(truth(model.llbjt0Given)) {
        model.llbjt0 = 0.0;
    }
    if !(truth(model.lvabjtGiven)) {
        model.lvabjt = 0.0;
    }
    if !(truth(model.laelyGiven)) {
        model.laely = 0.0;
    }
    if !(truth(model.lahliGiven)) {
        model.lahli = 0.0;
    }
    // CV Model
    if !(truth(model.lvsdfbGiven)) {
        model.lvsdfb = 0.0;
    }
    if !(truth(model.lvsdthGiven)) {
        model.lvsdth = 0.0;
    }
    if !(truth(model.ldelvtGiven)) {
        model.ldelvt = 0.0;
    }
    if !(truth(model.lacdeGiven)) {
        model.lacde = 0.0;
    }
    if !(truth(model.lmoinGiven)) {
        model.lmoin = 0.0;
    }
    if !(truth(model.lnoffGiven)) {
        model.lnoff = 0.0;
    }
    // v3.2

    // v3.1 wanh added for RF
    if !(truth(model.lxrcrg1Given)) {
        model.lxrcrg1 = 0.0;
    }
    if !(truth(model.lxrcrg2Given)) {
        model.lxrcrg2 = 0.0;
    }
    // v3.1 wanh added for RF end

    // Width dependence
    // v3.1
    if !(truth(model.wxjGiven)) {
        model.wxj = 0.0;
    }
    if !(truth(model.walphaGB1Given)) {
        model.walphaGB1 = 0.0;
    }
    if !(truth(model.walphaGB2Given)) {
        model.walphaGB2 = 0.0;
    }
    if !(truth(model.wbetaGB1Given)) {
        model.wbetaGB1 = 0.0;
    }
    if !(truth(model.wbetaGB2Given)) {
        model.wbetaGB2 = 0.0;
    }
    if !(truth(model.wndifGiven)) {
        model.wndif = 0.0;
    }
    if !(truth(model.wntrecfGiven)) {
        model.wntrecf = 0.0;
    }
    if !(truth(model.wntrecrGiven)) {
        model.wntrecr = 0.0;
    }
    if !(truth(model.wxbjtGiven)) {
        model.wxbjt = 0.0;
    }
    if !(truth(model.wxdifGiven)) {
        model.wxdif = 0.0;
    }
    if !(truth(model.wxrecGiven)) {
        model.wxrec = 0.0;
    }
    if !(truth(model.wxtunGiven)) {
        model.wxtun = 0.0;
    }
    if !(truth(model.wcgdlGiven)) {
        model.wcgdl = 0.0;
    }
    if !(truth(model.wcgslGiven)) {
        model.wcgsl = 0.0;
    }
    if !(truth(model.wckappaGiven)) {
        model.wckappa = 0.0;
    }
    if !(truth(model.wuteGiven)) {
        model.wute = 0.0;
    }
    if !(truth(model.wkt1Given)) {
        model.wkt1 = 0.0;
    }
    if !(truth(model.wkt2Given)) {
        model.wkt2 = 0.0;
    }
    if !(truth(model.wkt1lGiven)) {
        model.wkt1l = 0.0;
    }
    if !(truth(model.wua1Given)) {
        model.wua1 = 0.0;
    }
    if !(truth(model.wub1Given)) {
        model.wub1 = 0.0;
    }
    if !(truth(model.wuc1Given)) {
        model.wuc1 = 0.0;
    }
    if !(truth(model.watGiven)) {
        model.wat = 0.0;
    }
    if !(truth(model.wprtGiven)) {
        model.wprt = 0.0;
    }

    // v3.0
    if !(truth(model.wnigcGiven)) {
        model.wnigc = 0.0;
    }
    if !(truth(model.wpigcdGiven)) {
        model.wpigcd = 0.0;
    }
    if !(truth(model.wpoxedgeGiven)) {
        model.wpoxedge = 0.0;
    }
    if !(truth(model.waigcGiven)) {
        model.waigc = 0.0;
    }
    if !(truth(model.wbigcGiven)) {
        model.wbigc = 0.0;
    }
    if !(truth(model.wcigcGiven)) {
        model.wcigc = 0.0;
    }
    if !(truth(model.waigsdGiven)) {
        model.waigsd = 0.0;
    }
    if !(truth(model.wbigsdGiven)) {
        model.wbigsd = 0.0;
    }
    if !(truth(model.wcigsdGiven)) {
        model.wcigsd = 0.0;
    }

    if !(truth(model.wnpeakGiven)) {
        model.wnpeak = 0.0;
    }
    if !(truth(model.wnsubGiven)) {
        model.wnsub = 0.0;
    }
    if !(truth(model.wngateGiven)) {
        model.wngate = 0.0;
    }
    if !(truth(model.wvth0Given)) {
        model.wvth0 = 0.0;
    }
    if !(truth(model.wk1Given)) {
        model.wk1 = 0.0;
    }
    if !(truth(model.wk1w1Given)) {
        model.wk1w1 = 0.0;
    }
    if !(truth(model.wk1w2Given)) {
        model.wk1w2 = 0.0;
    }
    if !(truth(model.wk2Given)) {
        model.wk2 = 0.0;
    }
    if !(truth(model.wk3Given)) {
        model.wk3 = 0.0;
    }
    if !(truth(model.wk3bGiven)) {
        model.wk3b = 0.0;
    }
    if !(truth(model.wkb1Given)) {
        model.wkb1 = 0.0;
    }
    if !(truth(model.ww0Given)) {
        model.ww0 = 0.0;
    }
    if !(truth(model.wnlxGiven)) {
        model.wnlx = 0.0;
    }
    if !(truth(model.wdvt0Given)) {
        model.wdvt0 = 0.0;
    }
    if !(truth(model.wdvt1Given)) {
        model.wdvt1 = 0.0;
    }
    if !(truth(model.wdvt2Given)) {
        model.wdvt2 = 0.0;
    }
    if !(truth(model.wdvt0wGiven)) {
        model.wdvt0w = 0.0;
    }
    if !(truth(model.wdvt1wGiven)) {
        model.wdvt1w = 0.0;
    }
    if !(truth(model.wdvt2wGiven)) {
        model.wdvt2w = 0.0;
    }
    if !(truth(model.wu0Given)) {
        model.wu0 = 0.0;
    }
    if !(truth(model.wuaGiven)) {
        model.wua = 0.0;
    }
    if !(truth(model.wubGiven)) {
        model.wub = 0.0;
    }
    if !(truth(model.wucGiven)) {
        model.wuc = 0.0;
    }
    if !(truth(model.wvsatGiven)) {
        model.wvsat = 0.0;
    }
    if !(truth(model.wa0Given)) {
        model.wa0 = 0.0;
    }
    if !(truth(model.wagsGiven)) {
        model.wags = 0.0;
    }
    if !(truth(model.wb0Given)) {
        model.wb0 = 0.0;
    }
    if !(truth(model.wb1Given)) {
        model.wb1 = 0.0;
    }
    if !(truth(model.wketaGiven)) {
        model.wketa = 0.0;
    }
    if !(truth(model.wketasGiven)) {
        model.wketas = 0.0;
    }
    if !(truth(model.wa1Given)) {
        model.wa1 = 0.0;
    }
    if !(truth(model.wa2Given)) {
        model.wa2 = 0.0;
    }
    if !(truth(model.wrdswGiven)) {
        model.wrdsw = 0.0;
    }
    if !(truth(model.wprwbGiven)) {
        model.wprwb = 0.0;
    }
    if !(truth(model.wprwgGiven)) {
        model.wprwg = 0.0;
    }
    if !(truth(model.wwrGiven)) {
        model.wwr = 0.0;
    }
    if !(truth(model.wnfactorGiven)) {
        model.wnfactor = 0.0;
    }
    if !(truth(model.wdwgGiven)) {
        model.wdwg = 0.0;
    }
    if !(truth(model.wdwbGiven)) {
        model.wdwb = 0.0;
    }
    if !(truth(model.wvoffGiven)) {
        model.wvoff = 0.0;
    }
    if !(truth(model.weta0Given)) {
        model.weta0 = 0.0;
    }
    if !(truth(model.wetabGiven)) {
        model.wetab = 0.0;
    }
    if !(truth(model.wdsubGiven)) {
        model.wdsub = 0.0;
    }
    if !(truth(model.wcitGiven)) {
        model.wcit = 0.0;
    }
    if !(truth(model.wcdscGiven)) {
        model.wcdsc = 0.0;
    }
    if !(truth(model.wcdscbGiven)) {
        model.wcdscb = 0.0;
    }
    if !(truth(model.wcdscdGiven)) {
        model.wcdscd = 0.0;
    }
    if !(truth(model.wpclmGiven)) {
        model.wpclm = 0.0;
    }
    if !(truth(model.wpdibl1Given)) {
        model.wpdibl1 = 0.0;
    }
    if !(truth(model.wpdibl2Given)) {
        model.wpdibl2 = 0.0;
    }
    if !(truth(model.wpdiblbGiven)) {
        model.wpdiblb = 0.0;
    }
    if !(truth(model.wdroutGiven)) {
        model.wdrout = 0.0;
    }
    if !(truth(model.wpvagGiven)) {
        model.wpvag = 0.0;
    }
    if !(truth(model.wdeltaGiven)) {
        model.wdelta = 0.0;
    }
    if !(truth(model.walpha0Given)) {
        model.walpha0 = 0.0;
    }
    if !(truth(model.wfbjtiiGiven)) {
        model.wfbjtii = 0.0;
    }
    if !(truth(model.wbeta0Given)) {
        model.wbeta0 = 0.0;
    }
    if !(truth(model.wbeta1Given)) {
        model.wbeta1 = 0.0;
    }
    if !(truth(model.wbeta2Given)) {
        model.wbeta2 = 0.0;
    }
    if !(truth(model.wvdsatii0Given)) {
        model.wvdsatii0 = 0.0;
    }
    if !(truth(model.wliiGiven)) {
        model.wlii = 0.0;
    }
    if !(truth(model.wesatiiGiven)) {
        model.wesatii = 0.0;
    }
    if !(truth(model.wsii0Given)) {
        model.wsii0 = 0.0;
    }
    if !(truth(model.wsii1Given)) {
        model.wsii1 = 0.0;
    }
    if !(truth(model.wsii2Given)) {
        model.wsii2 = 0.0;
    }
    if !(truth(model.wsiidGiven)) {
        model.wsiid = 0.0;
    }
    if !(truth(model.wagidlGiven)) {
        model.wagidl = 0.0;
    }
    if !(truth(model.wbgidlGiven)) {
        model.wbgidl = 0.0;
    }
    if !(truth(model.wngidlGiven)) {
        model.wngidl = 0.0;
    }
    if !(truth(model.wntunGiven)) {
        model.wntun = 0.0;
    }
    if !(truth(model.wndiodeGiven)) {
        model.wndiode = 0.0;
    }
    if !(truth(model.wnrecf0Given)) {
        model.wnrecf0 = 0.0;
    }
    if !(truth(model.wnrecr0Given)) {
        model.wnrecr0 = 0.0;
    }
    if !(truth(model.wisbjtGiven)) {
        model.wisbjt = 0.0;
    }
    if !(truth(model.wisdifGiven)) {
        model.wisdif = 0.0;
    }
    if !(truth(model.wisrecGiven)) {
        model.wisrec = 0.0;
    }
    if !(truth(model.wistunGiven)) {
        model.wistun = 0.0;
    }
    if !(truth(model.wvrec0Given)) {
        model.wvrec0 = 0.0;
    }
    if !(truth(model.wvtun0Given)) {
        model.wvtun0 = 0.0;
    }
    if !(truth(model.wnbjtGiven)) {
        model.wnbjt = 0.0;
    }
    if !(truth(model.wlbjt0Given)) {
        model.wlbjt0 = 0.0;
    }
    if !(truth(model.wvabjtGiven)) {
        model.wvabjt = 0.0;
    }
    if !(truth(model.waelyGiven)) {
        model.waely = 0.0;
    }
    if !(truth(model.wahliGiven)) {
        model.wahli = 0.0;
    }

    // v3.1 wanh added for RF
    if !(truth(model.wxrcrg1Given)) {
        model.wxrcrg1 = 0.0;
    }
    if !(truth(model.wxrcrg2Given)) {
        model.wxrcrg2 = 0.0;
    }
    // v3.1 wanh added for RF end

    // CV Model
    if !(truth(model.wvsdfbGiven)) {
        model.wvsdfb = 0.0;
    }
    if !(truth(model.wvsdthGiven)) {
        model.wvsdth = 0.0;
    }
    if !(truth(model.wdelvtGiven)) {
        model.wdelvt = 0.0;
    }
    if !(truth(model.wacdeGiven)) {
        model.wacde = 0.0;
    }
    if !(truth(model.wmoinGiven)) {
        model.wmoin = 0.0;
    }
    if !(truth(model.wnoffGiven)) {
        model.wnoff = 0.0;
    }
    // v3.2

    // Cross-term dependence
    // v3.1
    if !(truth(model.pxjGiven)) {
        model.pxj = 0.0;
    }
    if !(truth(model.palphaGB1Given)) {
        model.palphaGB1 = 0.0;
    }
    if !(truth(model.palphaGB2Given)) {
        model.palphaGB2 = 0.0;
    }
    if !(truth(model.pbetaGB1Given)) {
        model.pbetaGB1 = 0.0;
    }
    if !(truth(model.pbetaGB2Given)) {
        model.pbetaGB2 = 0.0;
    }
    if !(truth(model.pndifGiven)) {
        model.pndif = 0.0;
    }
    if !(truth(model.pntrecfGiven)) {
        model.pntrecf = 0.0;
    }
    if !(truth(model.pntrecrGiven)) {
        model.pntrecr = 0.0;
    }
    if !(truth(model.pxbjtGiven)) {
        model.pxbjt = 0.0;
    }
    if !(truth(model.pxdifGiven)) {
        model.pxdif = 0.0;
    }
    if !(truth(model.pxrecGiven)) {
        model.pxrec = 0.0;
    }
    if !(truth(model.pxtunGiven)) {
        model.pxtun = 0.0;
    }
    if !(truth(model.pcgdlGiven)) {
        model.pcgdl = 0.0;
    }
    if !(truth(model.pcgslGiven)) {
        model.pcgsl = 0.0;
    }
    if !(truth(model.pckappaGiven)) {
        model.pckappa = 0.0;
    }
    if !(truth(model.puteGiven)) {
        model.pute = 0.0;
    }
    if !(truth(model.pkt1Given)) {
        model.pkt1 = 0.0;
    }
    if !(truth(model.pkt2Given)) {
        model.pkt2 = 0.0;
    }
    if !(truth(model.pkt1lGiven)) {
        model.pkt1l = 0.0;
    }
    if !(truth(model.pua1Given)) {
        model.pua1 = 0.0;
    }
    if !(truth(model.pub1Given)) {
        model.pub1 = 0.0;
    }
    if !(truth(model.puc1Given)) {
        model.puc1 = 0.0;
    }
    if !(truth(model.patGiven)) {
        model.pat = 0.0;
    }
    if !(truth(model.pprtGiven)) {
        model.pprt = 0.0;
    }

    // v3.0
    if !(truth(model.pnigcGiven)) {
        model.pnigc = 0.0;
    }
    if !(truth(model.ppigcdGiven)) {
        model.ppigcd = 0.0;
    }
    if !(truth(model.ppoxedgeGiven)) {
        model.ppoxedge = 0.0;
    }
    if !(truth(model.paigcGiven)) {
        model.paigc = 0.0;
    }
    if !(truth(model.pbigcGiven)) {
        model.pbigc = 0.0;
    }
    if !(truth(model.pcigcGiven)) {
        model.pcigc = 0.0;
    }
    if !(truth(model.paigsdGiven)) {
        model.paigsd = 0.0;
    }
    if !(truth(model.pbigsdGiven)) {
        model.pbigsd = 0.0;
    }
    if !(truth(model.pcigsdGiven)) {
        model.pcigsd = 0.0;
    }

    if !(truth(model.pnpeakGiven)) {
        model.pnpeak = 0.0;
    }
    if !(truth(model.pnsubGiven)) {
        model.pnsub = 0.0;
    }
    if !(truth(model.pngateGiven)) {
        model.pngate = 0.0;
    }
    if !(truth(model.pvth0Given)) {
        model.pvth0 = 0.0;
    }
    if !(truth(model.pk1Given)) {
        model.pk1 = 0.0;
    }
    if !(truth(model.pk1w1Given)) {
        model.pk1w1 = 0.0;
    }
    if !(truth(model.pk1w2Given)) {
        model.pk1w2 = 0.0;
    }
    if !(truth(model.pk2Given)) {
        model.pk2 = 0.0;
    }
    if !(truth(model.pk3Given)) {
        model.pk3 = 0.0;
    }
    if !(truth(model.pk3bGiven)) {
        model.pk3b = 0.0;
    }
    if !(truth(model.pkb1Given)) {
        model.pkb1 = 0.0;
    }
    if !(truth(model.pw0Given)) {
        model.pw0 = 0.0;
    }
    if !(truth(model.pnlxGiven)) {
        model.pnlx = 0.0;
    }
    if !(truth(model.pdvt0Given)) {
        model.pdvt0 = 0.0;
    }
    if !(truth(model.pdvt1Given)) {
        model.pdvt1 = 0.0;
    }
    if !(truth(model.pdvt2Given)) {
        model.pdvt2 = 0.0;
    }
    if !(truth(model.pdvt0wGiven)) {
        model.pdvt0w = 0.0;
    }
    if !(truth(model.pdvt1wGiven)) {
        model.pdvt1w = 0.0;
    }
    if !(truth(model.pdvt2wGiven)) {
        model.pdvt2w = 0.0;
    }
    if !(truth(model.pu0Given)) {
        model.pu0 = 0.0;
    }
    if !(truth(model.puaGiven)) {
        model.pua = 0.0;
    }
    if !(truth(model.pubGiven)) {
        model.r#pub = 0.0;
    }
    if !(truth(model.pucGiven)) {
        model.puc = 0.0;
    }
    if !(truth(model.pvsatGiven)) {
        model.pvsat = 0.0;
    }
    if !(truth(model.pa0Given)) {
        model.pa0 = 0.0;
    }
    if !(truth(model.pagsGiven)) {
        model.pags = 0.0;
    }
    if !(truth(model.pb0Given)) {
        model.pb0 = 0.0;
    }
    if !(truth(model.pb1Given)) {
        model.pb1 = 0.0;
    }
    if !(truth(model.pketaGiven)) {
        model.pketa = 0.0;
    }
    if !(truth(model.pketasGiven)) {
        model.pketas = 0.0;
    }
    if !(truth(model.pa1Given)) {
        model.pa1 = 0.0;
    }
    if !(truth(model.pa2Given)) {
        model.pa2 = 0.0;
    }
    if !(truth(model.prdswGiven)) {
        model.prdsw = 0.0;
    }
    if !(truth(model.pprwbGiven)) {
        model.pprwb = 0.0;
    }
    if !(truth(model.pprwgGiven)) {
        model.pprwg = 0.0;
    }
    if !(truth(model.pwrGiven)) {
        model.pwr = 0.0;
    }
    if !(truth(model.pnfactorGiven)) {
        model.pnfactor = 0.0;
    }
    if !(truth(model.pdwgGiven)) {
        model.pdwg = 0.0;
    }
    if !(truth(model.pdwbGiven)) {
        model.pdwb = 0.0;
    }
    if !(truth(model.pvoffGiven)) {
        model.pvoff = 0.0;
    }
    if !(truth(model.peta0Given)) {
        model.peta0 = 0.0;
    }
    if !(truth(model.petabGiven)) {
        model.petab = 0.0;
    }
    if !(truth(model.pdsubGiven)) {
        model.pdsub = 0.0;
    }
    if !(truth(model.pcitGiven)) {
        model.pcit = 0.0;
    }
    if !(truth(model.pcdscGiven)) {
        model.pcdsc = 0.0;
    }
    if !(truth(model.pcdscbGiven)) {
        model.pcdscb = 0.0;
    }
    if !(truth(model.pcdscdGiven)) {
        model.pcdscd = 0.0;
    }
    if !(truth(model.ppclmGiven)) {
        model.ppclm = 0.0;
    }
    if !(truth(model.ppdibl1Given)) {
        model.ppdibl1 = 0.0;
    }
    if !(truth(model.ppdibl2Given)) {
        model.ppdibl2 = 0.0;
    }
    if !(truth(model.ppdiblbGiven)) {
        model.ppdiblb = 0.0;
    }
    if !(truth(model.pdroutGiven)) {
        model.pdrout = 0.0;
    }
    if !(truth(model.ppvagGiven)) {
        model.ppvag = 0.0;
    }
    if !(truth(model.pdeltaGiven)) {
        model.pdelta = 0.0;
    }
    if !(truth(model.palpha0Given)) {
        model.palpha0 = 0.0;
    }
    if !(truth(model.pfbjtiiGiven)) {
        model.pfbjtii = 0.0;
    }
    if !(truth(model.pbeta0Given)) {
        model.pbeta0 = 0.0;
    }
    if !(truth(model.pbeta1Given)) {
        model.pbeta1 = 0.0;
    }
    if !(truth(model.pbeta2Given)) {
        model.pbeta2 = 0.0;
    }
    if !(truth(model.pvdsatii0Given)) {
        model.pvdsatii0 = 0.0;
    }
    if !(truth(model.pliiGiven)) {
        model.plii = 0.0;
    }
    if !(truth(model.pesatiiGiven)) {
        model.pesatii = 0.0;
    }
    if !(truth(model.psii0Given)) {
        model.psii0 = 0.0;
    }
    if !(truth(model.psii1Given)) {
        model.psii1 = 0.0;
    }
    if !(truth(model.psii2Given)) {
        model.psii2 = 0.0;
    }
    if !(truth(model.psiidGiven)) {
        model.psiid = 0.0;
    }
    if !(truth(model.pagidlGiven)) {
        model.pagidl = 0.0;
    }
    if !(truth(model.pbgidlGiven)) {
        model.pbgidl = 0.0;
    }
    if !(truth(model.pngidlGiven)) {
        model.pngidl = 0.0;
    }
    if !(truth(model.pntunGiven)) {
        model.pntun = 0.0;
    }
    if !(truth(model.pndiodeGiven)) {
        model.pndiode = 0.0;
    }
    if !(truth(model.pnrecf0Given)) {
        model.pnrecf0 = 0.0;
    }
    if !(truth(model.pnrecr0Given)) {
        model.pnrecr0 = 0.0;
    }
    if !(truth(model.pisbjtGiven)) {
        model.pisbjt = 0.0;
    }
    if !(truth(model.pisdifGiven)) {
        model.pisdif = 0.0;
    }
    if !(truth(model.pisrecGiven)) {
        model.pisrec = 0.0;
    }
    if !(truth(model.pistunGiven)) {
        model.pistun = 0.0;
    }
    if !(truth(model.pvrec0Given)) {
        model.pvrec0 = 0.0;
    }
    if !(truth(model.pvtun0Given)) {
        model.pvtun0 = 0.0;
    }
    if !(truth(model.pnbjtGiven)) {
        model.pnbjt = 0.0;
    }
    if !(truth(model.plbjt0Given)) {
        model.plbjt0 = 0.0;
    }
    if !(truth(model.pvabjtGiven)) {
        model.pvabjt = 0.0;
    }
    if !(truth(model.paelyGiven)) {
        model.paely = 0.0;
    }
    if !(truth(model.pahliGiven)) {
        model.pahli = 0.0;
    }

    // v3.1 wanh for RF
    if !(truth(model.pxrcrg1Given)) {
        model.pxrcrg1 = 0.0;
    }
    if !(truth(model.pxrcrg2Given)) {
        model.pxrcrg2 = 0.0;
    }
    // v3.1 wanh for RF end

    // CV Model
    if !(truth(model.pvsdfbGiven)) {
        model.pvsdfb = 0.0;
    }
    if !(truth(model.pvsdthGiven)) {
        model.pvsdth = 0.0;
    }
    if !(truth(model.pdelvtGiven)) {
        model.pdelvt = 0.0;
    }
    if !(truth(model.pacdeGiven)) {
        model.pacde = 0.0;
    }
    if !(truth(model.pmoinGiven)) {
        model.pmoin = 0.0;
    }
    if !(truth(model.pnoffGiven)) {
        model.pnoff = 0.0;
    }
    // v3.2
    // Added for binning - END

    if !(truth(model.cfGiven)) {
        model.cf = 2.0 * EPSOX / PI * log(1.0 + 0.4e-6 / model.tox);
    }
    if !(truth(model.cgdoGiven)) {
        if truth(model.dlcGiven) && model.dlc > 0.0 {
            model.cgdo = model.dlc * model.cox - model.cgdl;
        } else {
            model.cgdo = 0.6 * model.xj * model.cox;
        }
    }
    if !(truth(model.cgsoGiven)) {
        if truth(model.dlcGiven) && model.dlc > 0.0 {
            model.cgso = model.dlc * model.cox - model.cgsl;
        } else {
            model.cgso = 0.6 * model.xj * model.cox;
        }
    }

    if !(truth(model.cgeoGiven)) {
        model.cgeo = 0.0;
    }
    if !(truth(model.xpartGiven)) {
        model.xpart = 0.0;
    }
    if !(truth(model.sheetResistanceGiven)) {
        model.sheetResistance = 0.0;
    }
    if !(truth(model.csdeswGiven)) {
        model.csdesw = 0.0;
    }
    if !(truth(model.unitLengthGateSidewallJctCapGiven)) {
        model.unitLengthGateSidewallJctCap = 1e-10;
    }
    if !(truth(model.GatesidewallJctPotentialGiven)) {
        model.GatesidewallJctPotential = 0.7;
    }
    if !(truth(model.bodyJctGateSideGradingCoeffGiven)) {
        model.bodyJctGateSideGradingCoeff = 0.5;
    }
    if !(truth(model.oxideTrapDensityAGiven)) {
        if model.r#type == NMOS {
            model.oxideTrapDensityA = 6.25e41;
        } else {
            model.oxideTrapDensityA = 6.188e40;
        }
    }
    if !(truth(model.oxideTrapDensityBGiven)) {
        if model.r#type == NMOS {
            model.oxideTrapDensityB = 3.125e26;
        } else {
            model.oxideTrapDensityB = 1.5e25;
        }
    }
    if !(truth(model.oxideTrapDensityCGiven)) {
        model.oxideTrapDensityC = 8.75e9;
    }
    if !(truth(model.emGiven)) {
        model.em = 4.1e7;
    }
    // V/m
    if !(truth(model.efGiven)) {
        model.ef = 1.0;
    }
    if !(truth(model.afGiven)) {
        model.af = 1.0;
    }
    if !(truth(model.kfGiven)) {
        model.kf = 0.0;
    }
    if !(truth(model.noifGiven)) {
        model.noif = 1.0;
    }
    // process effective silicon film thickness (instance loop of b3soiset.c)
    model.cbox = 3.453133e-11 / model.tbox;
    model.csi = 1.03594e-10 / model.tsi;
}

/// Instance defaults (the parameter part of the instance loop of
/// `b3soiset.c`; node allocation is done by the device group).
pub fn setup_inst(model: &Model, here: &mut Inst) {
    if !here.drainAreaGiven {
        here.drainArea = 0.0;
    }
    if !here.drainPerimeterGiven {
        here.drainPerimeter = 0.0;
    }
    if !here.drainSquaresGiven {
        here.drainSquares = 1.0;
    }
    if !here.icVBSGiven {
        here.icVBS = 0.0;
    }
    if !here.icVDSGiven {
        here.icVDS = 0.0;
    }
    if !here.icVGSGiven {
        here.icVGS = 0.0;
    }
    if !here.icVESGiven {
        here.icVES = 0.0;
    }
    if !here.icVPSGiven {
        here.icVPS = 0.0;
    }
    if !here.bjtoffGiven {
        here.bjtoff = 0.0;
    }
    if !here.debugModGiven {
        here.debugMod = 0.0;
    }
    if !here.rth0Given {
        here.rth0 = model.rth0;
    }
    if !here.cth0Given {
        here.cth0 = model.cth0;
    }
    if !here.bodySquaresGiven {
        here.bodySquares = 1.0;
    }
    if !here.frbodyGiven {
        here.frbody = 1.0;
    }
    if !here.lGiven {
        here.l = 5e-6;
    }
    if !here.sourceAreaGiven {
        here.sourceArea = 0.0;
    }
    if !here.sourcePerimeterGiven {
        here.sourcePerimeter = 0.0;
    }
    if !here.sourceSquaresGiven {
        here.sourceSquares = 1.0;
    }
    if !here.wGiven {
        here.w = 5e-6;
    }
    if !here.nbcGiven {
        here.nbc = 0.0;
    }
    if !here.nsegGiven {
        here.nseg = 1.0;
    }
    if !here.pdbcpGiven {
        here.pdbcp = 0.0;
    }
    if !here.psbcpGiven {
        here.psbcp = 0.0;
    }
    if !here.agbcpGiven {
        here.agbcp = 0.0;
    }
    if !here.aebcpGiven {
        here.aebcp = 0.0;
    }
    if !here.offGiven {
        here.off = 0.0;
    }
    // v3.2: soiMod selection
    let Qsi = Charge_q * model.npeak * (1.0 + model.nlx / here.l) * 1e6 * model.tsi;
    let Vbs0t = 0.8 - 0.5 * Qsi / model.csi + model.vbsa;
    if !here.soiModGiven {
        here.soiMod = model.soiMod;
    } else if here.soiMod != 0.0 && here.soiMod != 1.0 && here.soiMod != 2.0 && here.soiMod != 3.0 {
        here.soiMod = model.soiMod;
    }
    if here.soiMod == 3.0 {
        // auto selection
        if Vbs0t > model.vbs0fd {
            here.soiMod = 2.0; // ideal FD
        } else if Vbs0t < model.vbs0pd {
            here.soiMod = 0.0; // BSIMPD
        } else {
            here.soiMod = 1.0;
        }
    }
    if !here.rgateModGiven {
        here.rgateMod = model.rgateMod;
    } else if here.rgateMod != 0.0
        && here.rgateMod != 1.0
        && here.rgateMod != 2.0
        && here.rgateMod != 3.0
    {
        here.rgateMod = model.rgateMod;
    }
}

const Charge_q: f64 = 1.60219e-19;
const EPSOX: f64 = 3.453133e-11;
const PI: f64 = 3.141592654;
