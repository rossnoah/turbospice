//! BSIM4.6.1 model/instance defaults (`b4set.c`).
//!
//! Translated from the Berkeley BSIM4.6.1 reference source
//! (third_party/bsim/bsim4.6.1/b4set.c, Copyright 2006 Regents of the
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

use super::defs::{Inst, Model};
use crate::devices::bsim_common::*;

const EPS0: f64 = 8.85418e-12;
const EPSSI: f64 = 1.03594e-10;
const PI: f64 = 3.141592654;

/// Fill in model defaults (`nomTemp` in K).
pub fn setup_model(model: &mut Model, nomTemp: f64) {
    let mut error: i32 = 0;
    let mut tmp1: f64 = 0.0;
    let mut tmp2: f64 = 0.0;
    let mut noiseAnalGiven: i32 = 0;
    let mut createNode: i32 = 0;
    let mut Rtot: f64 = 0.0;
    let mut DMCGeff: f64 = 0.0;
    let mut DMCIeff: f64 = 0.0;
    let mut DMDGeff: f64 = 0.0;

    if (!model.r#typeGiven) {
        model.r#type = NMOS;
    }

    if (!truth(model.mobModGiven)) {
        model.mobMod = 0.0;
    } else if ((model.mobMod != 0.0) && (model.mobMod != 1.0) && (model.mobMod != 2.0)) {
        model.mobMod = 0.0;
        /* msg */
    }

    if (!truth(model.binUnitGiven)) {
        model.binUnit = 1.0;
    }
    if (!truth(model.paramChkGiven)) {
        model.paramChk = 1.0;
    }

    if (!truth(model.dioModGiven)) {
        model.dioMod = 1.0;
    } else if ((model.dioMod != 0.0) && (model.dioMod != 1.0) && (model.dioMod != 2.0)) {
        model.dioMod = 1.0;
        /* msg */
    }

    if (!truth(model.cvchargeModGiven)) {
        model.cvchargeMod = 0.0;
    }
    if (!truth(model.capModGiven)) {
        model.capMod = 2.0;
    } else if ((model.capMod != 0.0) && (model.capMod != 1.0) && (model.capMod != 2.0)) {
        model.capMod = 2.0;
        /* msg */
    }

    if (!truth(model.rdsModGiven)) {
        model.rdsMod = 0.0;
    } else if ((model.rdsMod != 0.0) && (model.rdsMod != 1.0)) {
        model.rdsMod = 0.0;
        /* msg */
    }
    if (!truth(model.rbodyModGiven)) {
        model.rbodyMod = 0.0;
    } else if ((model.rbodyMod != 0.0) && (model.rbodyMod != 1.0) && (model.rbodyMod != 2.0)) {
        model.rbodyMod = 0.0;
        /* msg */
    }

    if (!truth(model.rgateModGiven)) {
        model.rgateMod = 0.0;
    } else if ((model.rgateMod != 0.0)
        && (model.rgateMod != 1.0)
        && (model.rgateMod != 2.0)
        && (model.rgateMod != 3.0))
    {
        model.rgateMod = 0.0;
        /* msg */
    }

    if (!truth(model.perModGiven)) {
        model.perMod = 1.0;
    } else if ((model.perMod != 0.0) && (model.perMod != 1.0)) {
        model.perMod = 1.0;
        /* msg */
    }

    if (!truth(model.geoModGiven)) {
        model.geoMod = 0.0;
    }

    if (!truth(model.fnoiModGiven)) {
        model.fnoiMod = 1.0;
    } else if ((model.fnoiMod != 0.0) && (model.fnoiMod != 1.0)) {
        model.fnoiMod = 1.0;
        /* msg */
    }
    if (!truth(model.tnoiModGiven)) {
        model.tnoiMod = 0.0;
    } else if ((model.tnoiMod != 0.0) && (model.tnoiMod != 1.0)) {
        model.tnoiMod = 0.0;
        /* msg */
    }

    if (!truth(model.trnqsModGiven)) {
        model.trnqsMod = 0.0;
    } else if ((model.trnqsMod != 0.0) && (model.trnqsMod != 1.0)) {
        model.trnqsMod = 0.0;
        /* msg */
    }
    if (!truth(model.acnqsModGiven)) {
        model.acnqsMod = 0.0;
    } else if ((model.acnqsMod != 0.0) && (model.acnqsMod != 1.0)) {
        model.acnqsMod = 0.0;
        /* msg */
    }

    if (!truth(model.mtrlModGiven)) {
        model.mtrlMod = 0.0;
    }

    if (!truth(model.igcModGiven)) {
        model.igcMod = 0.0;
    } else if ((model.igcMod != 0.0) && (model.igcMod != 1.0) && (model.igcMod != 2.0)) {
        model.igcMod = 0.0;
        /* msg */
    }
    if (!truth(model.igbModGiven)) {
        model.igbMod = 0.0;
    } else if ((model.igbMod != 0.0) && (model.igbMod != 1.0)) {
        model.igbMod = 0.0;
        /* msg */
    }
    if (!truth(model.tempModGiven)) {
        model.tempMod = 0.0;
    } else if ((model.tempMod != 0.0) && (model.tempMod != 1.0) && (model.tempMod != 2.0)) {
        model.tempMod = 0.0;
        /* msg */
    }

    if (!truth(model.versionGiven)) {}
    if (!truth(model.toxrefGiven)) {
        model.toxref = 30.0e-10;
    }
    if (!truth(model.eotGiven)) {
        model.eot = 15.0e-10;
    }
    if (!truth(model.vddeotGiven)) {
        model.vddeot = if model.r#type == NMOS { 1.5 } else { -1.5 };
    }
    if (!truth(model.adosGiven)) {
        model.ados = 1.0;
    }
    if (!truth(model.bdosGiven)) {
        model.bdos = 1.0;
    }
    if (!truth(model.toxeGiven)) {
        model.toxe = 30.0e-10;
    }
    if (!truth(model.toxpGiven)) {
        model.toxp = model.toxe;
    }
    if (!truth(model.toxmGiven)) {
        model.toxm = model.toxe;
    }
    if (!truth(model.dtoxGiven)) {
        model.dtox = 0.0;
    }
    if (!truth(model.epsroxGiven)) {
        model.epsrox = 3.9;
    }

    if (!truth(model.cdscGiven)) {
        model.cdsc = 2.4e-4;
    }
    if (!truth(model.cdscbGiven)) {
        model.cdscb = 0.0;
    }
    if (!truth(model.cdscdGiven)) {
        model.cdscd = 0.0;
    }
    if (!truth(model.citGiven)) {
        model.cit = 0.0;
    }
    if (!truth(model.nfactorGiven)) {
        model.nfactor = 1.0;
    }
    if (!truth(model.xjGiven)) {
        model.xj = 0.15e-6;
    }
    if (!truth(model.vsatGiven)) {
        model.vsat = 8.0e4;
    }
    if (!truth(model.atGiven)) {
        model.at = 3.3e4;
    }
    if (!truth(model.a0Given)) {
        model.a0 = 1.0;
    }
    if (!truth(model.agsGiven)) {
        model.ags = 0.0;
    }
    if (!truth(model.a1Given)) {
        model.a1 = 0.0;
    }
    if (!truth(model.a2Given)) {
        model.a2 = 1.0;
    }
    if (!truth(model.ketaGiven)) {
        model.keta = -0.047;
    }
    if (!truth(model.nsubGiven)) {
        model.nsub = 6.0e16;
    }
    if (!truth(model.phigGiven)) {
        model.phig = 4.05;
    }
    if (!truth(model.epsrgateGiven)) {
        model.epsrgate = 11.7;
    }
    if (!truth(model.easubGiven)) {
        model.easub = 4.05;
    }
    if (!truth(model.epsrsubGiven)) {
        model.epsrsub = 11.7;
    }
    if (!truth(model.ni0subGiven)) {
        model.ni0sub = 1.45e10;
    }
    if (!truth(model.bg0subGiven)) {
        model.bg0sub = 1.16;
    }
    if (!truth(model.tbgasubGiven)) {
        model.tbgasub = 7.02e-4;
    }
    if (!truth(model.tbgbsubGiven)) {
        model.tbgbsub = 1108.0;
    }
    if (!truth(model.ndepGiven)) {
        model.ndep = 1.7e17;
    }
    if (!truth(model.nsdGiven)) {
        model.nsd = 1.0e20;
    }
    if (!truth(model.phinGiven)) {
        model.phin = 0.0;
    }
    if (!truth(model.ngateGiven)) {
        model.ngate = 0.0;
    }
    if (!truth(model.vbmGiven)) {
        model.vbm = -3.0;
    }
    if (!truth(model.xtGiven)) {
        model.xt = 1.55e-7;
    }
    if (!truth(model.kt1Given)) {
        model.kt1 = -0.11;
    }
    if (!truth(model.kt1lGiven)) {
        model.kt1l = 0.0;
    }
    if (!truth(model.kt2Given)) {
        model.kt2 = 0.022;
    }
    if (!truth(model.k3Given)) {
        model.k3 = 80.0;
    }
    if (!truth(model.k3bGiven)) {
        model.k3b = 0.0;
    }
    if (!truth(model.w0Given)) {
        model.w0 = 2.5e-6;
    }
    if (!truth(model.lpe0Given)) {
        model.lpe0 = 1.74e-7;
    }
    if (!truth(model.lpebGiven)) {
        model.lpeb = 0.0;
    }
    if (!truth(model.dvtp0Given)) {
        model.dvtp0 = 0.0;
    }
    if (!truth(model.dvtp1Given)) {
        model.dvtp1 = 0.0;
    }
    if (!truth(model.dvt0Given)) {
        model.dvt0 = 2.2;
    }
    if (!truth(model.dvt1Given)) {
        model.dvt1 = 0.53;
    }
    if (!truth(model.dvt2Given)) {
        model.dvt2 = -0.032;
    }

    if (!truth(model.dvt0wGiven)) {
        model.dvt0w = 0.0;
    }
    if (!truth(model.dvt1wGiven)) {
        model.dvt1w = 5.3e6;
    }
    if (!truth(model.dvt2wGiven)) {
        model.dvt2w = -0.032;
    }

    if (!truth(model.droutGiven)) {
        model.drout = 0.56;
    }
    if (!truth(model.dsubGiven)) {
        model.dsub = model.drout;
    }
    if (!truth(model.vth0Given)) {
        model.vth0 = if model.r#type == NMOS { 0.7 } else { -0.7 };
    }
    if (!truth(model.vfbGiven)) {
        model.vfb = -1.0;
    }
    if (!truth(model.euGiven)) {
        model.eu = if model.r#type == NMOS { 1.67 } else { 1.0 };
    };
    if (!truth(model.uaGiven)) {
        model.ua = if model.mobMod == 2.0 { 1.0e-15 } else { 1.0e-9 };
    }
    if (!truth(model.ua1Given)) {
        model.ua1 = 1.0e-9;
    }
    if (!truth(model.ubGiven)) {
        model.ub = 1.0e-19;
    }
    if (!truth(model.ub1Given)) {
        model.ub1 = -1.0e-18;
    }
    if (!truth(model.ucGiven)) {
        model.uc = if model.mobMod == 1.0 {
            -0.0465
        } else {
            -0.0465e-9
        };
    }
    if (!truth(model.uc1Given)) {
        model.uc1 = if model.mobMod == 1.0 {
            -0.056
        } else {
            -0.056e-9
        };
    }
    if (!truth(model.udGiven)) {
        model.ud = 0.0;
    }
    if (!truth(model.ud1Given)) {
        model.ud1 = 0.0;
    }
    if (!truth(model.upGiven)) {
        model.up = 0.0;
    }
    if (!truth(model.lpGiven)) {
        model.lp = 1.0e-8;
    }
    if (!truth(model.u0Given)) {
        model.u0 = if model.r#type == NMOS { 0.067 } else { 0.025 };
    }
    if (!truth(model.uteGiven)) {
        model.ute = -1.5;
    }
    if (!truth(model.voffGiven)) {
        model.voff = -0.08;
    }
    if (!truth(model.vofflGiven)) {
        model.voffl = 0.0;
    }
    if (!truth(model.voffcvlGiven)) {
        model.voffcvl = 0.0;
    }
    if (!truth(model.minvGiven)) {
        model.minv = 0.0;
    }
    if (!truth(model.minvcvGiven)) {
        model.minvcv = 0.0;
    }
    if (!truth(model.fproutGiven)) {
        model.fprout = 0.0;
    }
    if (!truth(model.pditsGiven)) {
        model.pdits = 0.0;
    }
    if (!truth(model.pditsdGiven)) {
        model.pditsd = 0.0;
    }
    if (!truth(model.pditslGiven)) {
        model.pditsl = 0.0;
    }
    if (!truth(model.deltaGiven)) {
        model.delta = 0.01;
    }
    if (!truth(model.rdswminGiven)) {
        model.rdswmin = 0.0;
    }
    if (!truth(model.rdwminGiven)) {
        model.rdwmin = 0.0;
    }
    if (!truth(model.rswminGiven)) {
        model.rswmin = 0.0;
    }
    if (!truth(model.rdswGiven)) {
        model.rdsw = 200.0;
    }
    if (!truth(model.rdwGiven)) {
        model.rdw = 100.0;
    }
    if (!truth(model.rswGiven)) {
        model.rsw = 100.0;
    }
    if (!truth(model.prwgGiven)) {
        model.prwg = 1.0;
    }
    if (!truth(model.prwbGiven)) {
        model.prwb = 0.0;
    }
    if (!truth(model.prtGiven)) {
        if (!truth(model.prtGiven)) {
            model.prt = 0.0;
        }
    }
    if (!truth(model.eta0Given)) {
        model.eta0 = 0.08;
    }
    if (!truth(model.etabGiven)) {
        model.etab = -0.07;
    }
    if (!truth(model.pclmGiven)) {
        model.pclm = 1.3;
    }
    if (!truth(model.pdibl1Given)) {
        model.pdibl1 = 0.39;
    }
    if (!truth(model.pdibl2Given)) {
        model.pdibl2 = 0.0086;
    }
    if (!truth(model.pdiblbGiven)) {
        model.pdiblb = 0.0;
    }
    if (!truth(model.pscbe1Given)) {
        model.pscbe1 = 4.24e8;
    }
    if (!truth(model.pscbe2Given)) {
        model.pscbe2 = 1.0e-5;
    }
    if (!truth(model.pvagGiven)) {
        model.pvag = 0.0;
    }
    if (!truth(model.wrGiven)) {
        model.wr = 1.0;
    }
    if (!truth(model.dwgGiven)) {
        model.dwg = 0.0;
    }
    if (!truth(model.dwbGiven)) {
        model.dwb = 0.0;
    }
    if (!truth(model.b0Given)) {
        model.b0 = 0.0;
    }
    if (!truth(model.b1Given)) {
        model.b1 = 0.0;
    }
    if (!truth(model.alpha0Given)) {
        model.alpha0 = 0.0;
    }
    if (!truth(model.alpha1Given)) {
        model.alpha1 = 0.0;
    }
    if (!truth(model.beta0Given)) {
        model.beta0 = 0.0;
    }
    if (!truth(model.agidlGiven)) {
        model.agidl = 0.0;
    }
    if (!truth(model.bgidlGiven)) {
        model.bgidl = 2.3e9;
    }
    if (!truth(model.cgidlGiven)) {
        model.cgidl = 0.5;
    }
    if (!truth(model.egidlGiven)) {
        model.egidl = 0.8;
    }
    if (!truth(model.agislGiven)) {
        if truth(model.agidlGiven) {
            model.agisl = model.agidl;
        } else {
            model.agisl = 0.0;
        }
    }
    if (!truth(model.bgislGiven)) {
        if truth(model.bgidlGiven) {
            model.bgisl = model.bgidl;
        } else {
            model.bgisl = 2.3e9;
        }
    }
    if (!truth(model.cgislGiven)) {
        if truth(model.cgidlGiven) {
            model.cgisl = model.cgidl;
        } else {
            model.cgisl = 0.5;
        }
    }
    if (!truth(model.egislGiven)) {
        if truth(model.egidlGiven) {
            model.egisl = model.egidl;
        } else {
            model.egisl = 0.8;
        }
    }
    if (!truth(model.aigcGiven)) {
        model.aigc = if model.r#type == NMOS {
            1.36e-2
        } else {
            9.80e-3
        };
    }
    if (!truth(model.bigcGiven)) {
        model.bigc = if model.r#type == NMOS {
            1.71e-3
        } else {
            7.59e-4
        };
    }
    if (!truth(model.cigcGiven)) {
        model.cigc = if model.r#type == NMOS { 0.075 } else { 0.03 };
    }
    if truth(model.aigsdGiven) {
        model.aigd = model.aigsd;
        model.aigs = model.aigd;
    } else {
        model.aigsd = if model.r#type == NMOS {
            1.36e-2
        } else {
            9.80e-3
        };
        if (!truth(model.aigsGiven)) {
            model.aigs = if model.r#type == NMOS {
                1.36e-2
            } else {
                9.80e-3
            };
        }
        if (!truth(model.aigdGiven)) {
            model.aigd = if model.r#type == NMOS {
                1.36e-2
            } else {
                9.80e-3
            };
        }
    }
    if truth(model.bigsdGiven) {
        model.bigd = model.bigsd;
        model.bigs = model.bigd;
    } else {
        model.bigsd = if model.r#type == NMOS {
            1.71e-3
        } else {
            7.59e-4
        };
        if (!truth(model.bigsGiven)) {
            model.bigs = if model.r#type == NMOS {
                1.71e-3
            } else {
                7.59e-4
            };
        }
        if (!truth(model.bigdGiven)) {
            model.bigd = if model.r#type == NMOS {
                1.71e-3
            } else {
                7.59e-4
            };
        }
    }
    if truth(model.cigsdGiven) {
        model.cigd = model.cigsd;
        model.cigs = model.cigd;
    } else {
        model.cigsd = if model.r#type == NMOS { 0.075 } else { 0.03 };
        if (!truth(model.cigsGiven)) {
            model.cigs = if model.r#type == NMOS { 0.075 } else { 0.03 };
        }
        if (!truth(model.cigdGiven)) {
            model.cigd = if model.r#type == NMOS { 0.075 } else { 0.03 };
        }
    }
    if (!truth(model.aigbaccGiven)) {
        model.aigbacc = 1.36e-2;
    }
    if (!truth(model.bigbaccGiven)) {
        model.bigbacc = 1.71e-3;
    }
    if (!truth(model.cigbaccGiven)) {
        model.cigbacc = 0.075;
    }
    if (!truth(model.aigbinvGiven)) {
        model.aigbinv = 1.11e-2;
    }
    if (!truth(model.bigbinvGiven)) {
        model.bigbinv = 9.49e-4;
    }
    if (!truth(model.cigbinvGiven)) {
        model.cigbinv = 0.006;
    }
    if (!truth(model.nigcGiven)) {
        model.nigc = 1.0;
    }
    if (!truth(model.nigbinvGiven)) {
        model.nigbinv = 3.0;
    }
    if (!truth(model.nigbaccGiven)) {
        model.nigbacc = 1.0;
    }
    if (!truth(model.ntoxGiven)) {
        model.ntox = 1.0;
    }
    if (!truth(model.eigbinvGiven)) {
        model.eigbinv = 1.1;
    }
    if (!truth(model.pigcdGiven)) {
        model.pigcd = 1.0;
    }
    if (!truth(model.poxedgeGiven)) {
        model.poxedge = 1.0;
    }
    if (!truth(model.xrcrg1Given)) {
        model.xrcrg1 = 12.0;
    }
    if (!truth(model.xrcrg2Given)) {
        model.xrcrg2 = 1.0;
    }
    if (!truth(model.ijthsfwdGiven)) {
        model.ijthsfwd = 0.1;
    }
    if (!truth(model.ijthdfwdGiven)) {
        model.ijthdfwd = model.ijthsfwd;
    }
    if (!truth(model.ijthsrevGiven)) {
        model.ijthsrev = 0.1;
    }
    if (!truth(model.ijthdrevGiven)) {
        model.ijthdrev = model.ijthsrev;
    }
    if (!truth(model.tnoiaGiven)) {
        model.tnoia = 1.5;
    }
    if (!truth(model.tnoibGiven)) {
        model.tnoib = 3.5;
    }
    if (!truth(model.rnoiaGiven)) {
        model.rnoia = 0.577;
    }
    if (!truth(model.rnoibGiven)) {
        model.rnoib = 0.5164;
    }
    if (!truth(model.ntnoiGiven)) {
        model.ntnoi = 1.0;
    }
    if (!truth(model.lambdaGiven)) {
        model.lambda = 0.0;
    }
    if (!truth(model.vtlGiven)) {
        model.vtl = 2.0e5;
    }
    if (!truth(model.xnGiven)) {
        model.xn = 3.0;
    }
    if (!truth(model.lcGiven)) {
        model.lc = 5.0e-9;
    }
    if (!truth(model.vfbsdoffGiven)) {
        model.vfbsdoff = 0.0;
    }
    if (!truth(model.tvfbsdoffGiven)) {
        model.tvfbsdoff = 0.0;
    }
    if (!truth(model.tvoffGiven)) {
        model.tvoff = 0.0;
    }

    if (!truth(model.lintnoiGiven)) {
        model.lintnoi = 0.0;
    }

    if (!truth(model.xjbvsGiven)) {
        model.xjbvs = 1.0;
    }
    if (!truth(model.xjbvdGiven)) {
        model.xjbvd = model.xjbvs;
    }
    if (!truth(model.bvsGiven)) {
        model.bvs = 10.0;
    }
    if (!truth(model.bvdGiven)) {
        model.bvd = model.bvs;
    }

    if (!truth(model.gbminGiven)) {
        model.gbmin = 1.0e-12;
    }
    if (!truth(model.rbdbGiven)) {
        model.rbdb = 50.0;
    }
    if (!truth(model.rbpbGiven)) {
        model.rbpb = 50.0;
    }
    if (!truth(model.rbsbGiven)) {
        model.rbsb = 50.0;
    }
    if (!truth(model.rbpsGiven)) {
        model.rbps = 50.0;
    }
    if (!truth(model.rbpdGiven)) {
        model.rbpd = 50.0;
    }

    if (!truth(model.rbps0Given)) {
        model.rbps0 = 50.0;
    }
    if (!truth(model.rbpslGiven)) {
        model.rbpsl = 0.0;
    }
    if (!truth(model.rbpswGiven)) {
        model.rbpsw = 0.0;
    }
    if (!truth(model.rbpsnfGiven)) {
        model.rbpsnf = 0.0;
    }

    if (!truth(model.rbpd0Given)) {
        model.rbpd0 = 50.0;
    }
    if (!truth(model.rbpdlGiven)) {
        model.rbpdl = 0.0;
    }
    if (!truth(model.rbpdwGiven)) {
        model.rbpdw = 0.0;
    }
    if (!truth(model.rbpdnfGiven)) {
        model.rbpdnf = 0.0;
    }

    if (!truth(model.rbpbx0Given)) {
        model.rbpbx0 = 100.0;
    }
    if (!truth(model.rbpbxlGiven)) {
        model.rbpbxl = 0.0;
    }
    if (!truth(model.rbpbxwGiven)) {
        model.rbpbxw = 0.0;
    }
    if (!truth(model.rbpbxnfGiven)) {
        model.rbpbxnf = 0.0;
    }
    if (!truth(model.rbpby0Given)) {
        model.rbpby0 = 100.0;
    }
    if (!truth(model.rbpbylGiven)) {
        model.rbpbyl = 0.0;
    }
    if (!truth(model.rbpbywGiven)) {
        model.rbpbyw = 0.0;
    }
    if (!truth(model.rbpbynfGiven)) {
        model.rbpbynf = 0.0;
    }

    if (!truth(model.rbsbx0Given)) {
        model.rbsbx0 = 100.0;
    }
    if (!truth(model.rbsby0Given)) {
        model.rbsby0 = 100.0;
    }
    if (!truth(model.rbdbx0Given)) {
        model.rbdbx0 = 100.0;
    }
    if (!truth(model.rbdby0Given)) {
        model.rbdby0 = 100.0;
    }

    if (!truth(model.rbsdbxlGiven)) {
        model.rbsdbxl = 0.0;
    }
    if (!truth(model.rbsdbxwGiven)) {
        model.rbsdbxw = 0.0;
    }
    if (!truth(model.rbsdbxnfGiven)) {
        model.rbsdbxnf = 0.0;
    }
    if (!truth(model.rbsdbylGiven)) {
        model.rbsdbyl = 0.0;
    }
    if (!truth(model.rbsdbywGiven)) {
        model.rbsdbyw = 0.0;
    }
    if (!truth(model.rbsdbynfGiven)) {
        model.rbsdbynf = 0.0;
    }

    if (!truth(model.cgslGiven)) {
        model.cgsl = 0.0;
    }
    if (!truth(model.cgdlGiven)) {
        model.cgdl = 0.0;
    }
    if (!truth(model.ckappasGiven)) {
        model.ckappas = 0.6;
    }
    if (!truth(model.ckappadGiven)) {
        model.ckappad = model.ckappas;
    }
    if (!truth(model.clcGiven)) {
        model.clc = 0.1e-6;
    }
    if (!truth(model.cleGiven)) {
        model.cle = 0.6;
    }
    if (!truth(model.vfbcvGiven)) {
        model.vfbcv = -1.0;
    }
    if (!truth(model.acdeGiven)) {
        model.acde = 1.0;
    }
    if (!truth(model.moinGiven)) {
        model.moin = 15.0;
    }
    if (!truth(model.noffGiven)) {
        model.noff = 1.0;
    }
    if (!truth(model.voffcvGiven)) {
        model.voffcv = 0.0;
    }
    if (!truth(model.dmcgGiven)) {
        model.dmcg = 0.0;
    }
    if (!truth(model.dmciGiven)) {
        model.dmci = model.dmcg;
    }
    if (!truth(model.dmdgGiven)) {
        model.dmdg = 0.0;
    }
    if (!truth(model.dmcgtGiven)) {
        model.dmcgt = 0.0;
    }
    if (!truth(model.xgwGiven)) {
        model.xgw = 0.0;
    }
    if (!truth(model.xglGiven)) {
        model.xgl = 0.0;
    }
    if (!truth(model.rshgGiven)) {
        model.rshg = 0.1;
    }
    if (!truth(model.ngconGiven)) {
        model.ngcon = 1.0;
    }
    if (!truth(model.tcjGiven)) {
        model.tcj = 0.0;
    }
    if (!truth(model.tpbGiven)) {
        model.tpb = 0.0;
    }
    if (!truth(model.tcjswGiven)) {
        model.tcjsw = 0.0;
    }
    if (!truth(model.tpbswGiven)) {
        model.tpbsw = 0.0;
    }
    if (!truth(model.tcjswgGiven)) {
        model.tcjswg = 0.0;
    }
    if (!truth(model.tpbswgGiven)) {
        model.tpbswg = 0.0;
    }

    if (!truth(model.lcdscGiven)) {
        model.lcdsc = 0.0;
    }
    if (!truth(model.lcdscbGiven)) {
        model.lcdscb = 0.0;
    }
    if (!truth(model.lcdscdGiven)) {
        model.lcdscd = 0.0;
    }
    if (!truth(model.lcitGiven)) {
        model.lcit = 0.0;
    }
    if (!truth(model.lnfactorGiven)) {
        model.lnfactor = 0.0;
    }
    if (!truth(model.lxjGiven)) {
        model.lxj = 0.0;
    }
    if (!truth(model.lvsatGiven)) {
        model.lvsat = 0.0;
    }
    if (!truth(model.latGiven)) {
        model.lat = 0.0;
    }
    if (!truth(model.la0Given)) {
        model.la0 = 0.0;
    }
    if (!truth(model.lagsGiven)) {
        model.lags = 0.0;
    }
    if (!truth(model.la1Given)) {
        model.la1 = 0.0;
    }
    if (!truth(model.la2Given)) {
        model.la2 = 0.0;
    }
    if (!truth(model.lketaGiven)) {
        model.lketa = 0.0;
    }
    if (!truth(model.lnsubGiven)) {
        model.lnsub = 0.0;
    }
    if (!truth(model.lndepGiven)) {
        model.lndep = 0.0;
    }
    if (!truth(model.lnsdGiven)) {
        model.lnsd = 0.0;
    }
    if (!truth(model.lphinGiven)) {
        model.lphin = 0.0;
    }
    if (!truth(model.lngateGiven)) {
        model.lngate = 0.0;
    }
    if (!truth(model.lvbmGiven)) {
        model.lvbm = 0.0;
    }
    if (!truth(model.lxtGiven)) {
        model.lxt = 0.0;
    }
    if (!truth(model.lkt1Given)) {
        model.lkt1 = 0.0;
    }
    if (!truth(model.lkt1lGiven)) {
        model.lkt1l = 0.0;
    }
    if (!truth(model.lkt2Given)) {
        model.lkt2 = 0.0;
    }
    if (!truth(model.lk3Given)) {
        model.lk3 = 0.0;
    }
    if (!truth(model.lk3bGiven)) {
        model.lk3b = 0.0;
    }
    if (!truth(model.lw0Given)) {
        model.lw0 = 0.0;
    }
    if (!truth(model.llpe0Given)) {
        model.llpe0 = 0.0;
    }
    if (!truth(model.llpebGiven)) {
        model.llpeb = 0.0;
    }
    if (!truth(model.ldvtp0Given)) {
        model.ldvtp0 = 0.0;
    }
    if (!truth(model.ldvtp1Given)) {
        model.ldvtp1 = 0.0;
    }
    if (!truth(model.ldvt0Given)) {
        model.ldvt0 = 0.0;
    }
    if (!truth(model.ldvt1Given)) {
        model.ldvt1 = 0.0;
    }
    if (!truth(model.ldvt2Given)) {
        model.ldvt2 = 0.0;
    }
    if (!truth(model.ldvt0wGiven)) {
        model.ldvt0w = 0.0;
    }
    if (!truth(model.ldvt1wGiven)) {
        model.ldvt1w = 0.0;
    }
    if (!truth(model.ldvt2wGiven)) {
        model.ldvt2w = 0.0;
    }
    if (!truth(model.ldroutGiven)) {
        model.ldrout = 0.0;
    }
    if (!truth(model.ldsubGiven)) {
        model.ldsub = 0.0;
    }
    if (!truth(model.lvth0Given)) {
        model.lvth0 = 0.0;
    }
    if (!truth(model.luaGiven)) {
        model.lua = 0.0;
    }
    if (!truth(model.lua1Given)) {
        model.lua1 = 0.0;
    }
    if (!truth(model.lubGiven)) {
        model.lub = 0.0;
    }
    if (!truth(model.lub1Given)) {
        model.lub1 = 0.0;
    }
    if (!truth(model.lucGiven)) {
        model.luc = 0.0;
    }
    if (!truth(model.luc1Given)) {
        model.luc1 = 0.0;
    }
    if (!truth(model.ludGiven)) {
        model.lud = 0.0;
    }
    if (!truth(model.lud1Given)) {
        model.lud1 = 0.0;
    }
    if (!truth(model.lupGiven)) {
        model.lup = 0.0;
    }
    if (!truth(model.llpGiven)) {
        model.llp = 0.0;
    }
    if (!truth(model.lu0Given)) {
        model.lu0 = 0.0;
    }
    if (!truth(model.luteGiven)) {
        model.lute = 0.0;
    }
    if (!truth(model.lvoffGiven)) {
        model.lvoff = 0.0;
    }
    if (!truth(model.lminvGiven)) {
        model.lminv = 0.0;
    }
    if (!truth(model.lminvcvGiven)) {
        model.lminvcv = 0.0;
    }
    if (!truth(model.lfproutGiven)) {
        model.lfprout = 0.0;
    }
    if (!truth(model.lpditsGiven)) {
        model.lpdits = 0.0;
    }
    if (!truth(model.lpditsdGiven)) {
        model.lpditsd = 0.0;
    }
    if (!truth(model.ldeltaGiven)) {
        model.ldelta = 0.0;
    }
    if (!truth(model.lrdswGiven)) {
        model.lrdsw = 0.0;
    }
    if (!truth(model.lrdwGiven)) {
        model.lrdw = 0.0;
    }
    if (!truth(model.lrswGiven)) {
        model.lrsw = 0.0;
    }
    if (!truth(model.lprwbGiven)) {
        model.lprwb = 0.0;
    }
    if (!truth(model.lprwgGiven)) {
        model.lprwg = 0.0;
    }
    if (!truth(model.lprtGiven)) {
        model.lprt = 0.0;
    }
    if (!truth(model.leta0Given)) {
        model.leta0 = 0.0;
    }
    if (!truth(model.letabGiven)) {
        model.letab = -0.0;
    }
    if (!truth(model.lpclmGiven)) {
        model.lpclm = 0.0;
    }
    if (!truth(model.lpdibl1Given)) {
        model.lpdibl1 = 0.0;
    }
    if (!truth(model.lpdibl2Given)) {
        model.lpdibl2 = 0.0;
    }
    if (!truth(model.lpdiblbGiven)) {
        model.lpdiblb = 0.0;
    }
    if (!truth(model.lpscbe1Given)) {
        model.lpscbe1 = 0.0;
    }
    if (!truth(model.lpscbe2Given)) {
        model.lpscbe2 = 0.0;
    }
    if (!truth(model.lpvagGiven)) {
        model.lpvag = 0.0;
    }
    if (!truth(model.lwrGiven)) {
        model.lwr = 0.0;
    }
    if (!truth(model.ldwgGiven)) {
        model.ldwg = 0.0;
    }
    if (!truth(model.ldwbGiven)) {
        model.ldwb = 0.0;
    }
    if (!truth(model.lb0Given)) {
        model.lb0 = 0.0;
    }
    if (!truth(model.lb1Given)) {
        model.lb1 = 0.0;
    }
    if (!truth(model.lalpha0Given)) {
        model.lalpha0 = 0.0;
    }
    if (!truth(model.lalpha1Given)) {
        model.lalpha1 = 0.0;
    }
    if (!truth(model.lbeta0Given)) {
        model.lbeta0 = 0.0;
    }
    if (!truth(model.lagidlGiven)) {
        model.lagidl = 0.0;
    }
    if (!truth(model.lbgidlGiven)) {
        model.lbgidl = 0.0;
    }
    if (!truth(model.lcgidlGiven)) {
        model.lcgidl = 0.0;
    }
    if (!truth(model.legidlGiven)) {
        model.legidl = 0.0;
    }
    if (!truth(model.lagislGiven)) {
        if truth(model.lagidlGiven) {
            model.lagisl = model.lagidl;
        } else {
            model.lagisl = 0.0;
        }
    }
    if (!truth(model.lbgislGiven)) {
        if truth(model.lbgidlGiven) {
            model.lbgisl = model.lbgidl;
        } else {
            model.lbgisl = 0.0;
        }
    }
    if (!truth(model.lcgislGiven)) {
        if truth(model.lcgidlGiven) {
            model.lcgisl = model.lcgidl;
        } else {
            model.lcgisl = 0.0;
        }
    }
    if (!truth(model.legislGiven)) {
        if truth(model.legidlGiven) {
            model.legisl = model.legidl;
        } else {
            model.legisl = 0.0;
        }
    }
    if (!truth(model.laigcGiven)) {
        model.laigc = 0.0;
    }
    if (!truth(model.lbigcGiven)) {
        model.lbigc = 0.0;
    }
    if (!truth(model.lcigcGiven)) {
        model.lcigc = 0.0;
    }
    if (!model.aigsdGiven && (model.aigsGiven || model.aigdGiven)) {
        if (!truth(model.laigsGiven)) {
            model.laigs = 0.0;
        }
        if (!truth(model.laigdGiven)) {
            model.laigd = 0.0;
        }
    } else {
        if (!truth(model.laigsdGiven)) {
            model.laigsd = 0.0;
        }
        model.laigd = model.laigsd;
        model.laigs = model.laigd;
    }
    if (!model.bigsdGiven && (model.bigsGiven || model.bigdGiven)) {
        if (!truth(model.lbigsGiven)) {
            model.lbigs = 0.0;
        }
        if (!truth(model.lbigdGiven)) {
            model.lbigd = 0.0;
        }
    } else {
        if (!truth(model.lbigsdGiven)) {
            model.lbigsd = 0.0;
        }
        model.lbigd = model.lbigsd;
        model.lbigs = model.lbigd;
    }
    if (!model.cigsdGiven && (model.cigsGiven || model.cigdGiven)) {
        if (!truth(model.lcigsGiven)) {
            model.lcigs = 0.0;
        }
        if (!truth(model.lcigdGiven)) {
            model.lcigd = 0.0;
        }
    } else {
        if (!truth(model.lcigsdGiven)) {
            model.lcigsd = 0.0;
        }
        model.lcigd = model.lcigsd;
        model.lcigs = model.lcigd;
    }
    if (!truth(model.laigbaccGiven)) {
        model.laigbacc = 0.0;
    }
    if (!truth(model.lbigbaccGiven)) {
        model.lbigbacc = 0.0;
    }
    if (!truth(model.lcigbaccGiven)) {
        model.lcigbacc = 0.0;
    }
    if (!truth(model.laigbinvGiven)) {
        model.laigbinv = 0.0;
    }
    if (!truth(model.lbigbinvGiven)) {
        model.lbigbinv = 0.0;
    }
    if (!truth(model.lcigbinvGiven)) {
        model.lcigbinv = 0.0;
    }
    if (!truth(model.lnigcGiven)) {
        model.lnigc = 0.0;
    }
    if (!truth(model.lnigbinvGiven)) {
        model.lnigbinv = 0.0;
    }
    if (!truth(model.lnigbaccGiven)) {
        model.lnigbacc = 0.0;
    }
    if (!truth(model.lntoxGiven)) {
        model.lntox = 0.0;
    }
    if (!truth(model.leigbinvGiven)) {
        model.leigbinv = 0.0;
    }
    if (!truth(model.lpigcdGiven)) {
        model.lpigcd = 0.0;
    }
    if (!truth(model.lpoxedgeGiven)) {
        model.lpoxedge = 0.0;
    }
    if (!truth(model.lxrcrg1Given)) {
        model.lxrcrg1 = 0.0;
    }
    if (!truth(model.lxrcrg2Given)) {
        model.lxrcrg2 = 0.0;
    }
    if (!truth(model.leuGiven)) {
        model.leu = 0.0;
    }
    if (!truth(model.lvfbGiven)) {
        model.lvfb = 0.0;
    }
    if (!truth(model.llambdaGiven)) {
        model.llambda = 0.0;
    }
    if (!truth(model.lvtlGiven)) {
        model.lvtl = 0.0;
    }
    if (!truth(model.lxnGiven)) {
        model.lxn = 0.0;
    }
    if (!truth(model.lvfbsdoffGiven)) {
        model.lvfbsdoff = 0.0;
    }
    if (!truth(model.ltvfbsdoffGiven)) {
        model.ltvfbsdoff = 0.0;
    }
    if (!truth(model.ltvoffGiven)) {
        model.ltvoff = 0.0;
    }

    if (!truth(model.lcgslGiven)) {
        model.lcgsl = 0.0;
    }
    if (!truth(model.lcgdlGiven)) {
        model.lcgdl = 0.0;
    }
    if (!truth(model.lckappasGiven)) {
        model.lckappas = 0.0;
    }
    if (!truth(model.lckappadGiven)) {
        model.lckappad = 0.0;
    }
    if (!truth(model.lclcGiven)) {
        model.lclc = 0.0;
    }
    if (!truth(model.lcleGiven)) {
        model.lcle = 0.0;
    }
    if (!truth(model.lcfGiven)) {
        model.lcf = 0.0;
    }
    if (!truth(model.lvfbcvGiven)) {
        model.lvfbcv = 0.0;
    }
    if (!truth(model.lacdeGiven)) {
        model.lacde = 0.0;
    }
    if (!truth(model.lmoinGiven)) {
        model.lmoin = 0.0;
    }
    if (!truth(model.lnoffGiven)) {
        model.lnoff = 0.0;
    }
    if (!truth(model.lvoffcvGiven)) {
        model.lvoffcv = 0.0;
    }

    if (!truth(model.wcdscGiven)) {
        model.wcdsc = 0.0;
    }
    if (!truth(model.wcdscbGiven)) {
        model.wcdscb = 0.0;
    }
    if (!truth(model.wcdscdGiven)) {
        model.wcdscd = 0.0;
    }
    if (!truth(model.wcitGiven)) {
        model.wcit = 0.0;
    }
    if (!truth(model.wnfactorGiven)) {
        model.wnfactor = 0.0;
    }
    if (!truth(model.wxjGiven)) {
        model.wxj = 0.0;
    }
    if (!truth(model.wvsatGiven)) {
        model.wvsat = 0.0;
    }
    if (!truth(model.watGiven)) {
        model.wat = 0.0;
    }
    if (!truth(model.wa0Given)) {
        model.wa0 = 0.0;
    }
    if (!truth(model.wagsGiven)) {
        model.wags = 0.0;
    }
    if (!truth(model.wa1Given)) {
        model.wa1 = 0.0;
    }
    if (!truth(model.wa2Given)) {
        model.wa2 = 0.0;
    }
    if (!truth(model.wketaGiven)) {
        model.wketa = 0.0;
    }
    if (!truth(model.wnsubGiven)) {
        model.wnsub = 0.0;
    }
    if (!truth(model.wndepGiven)) {
        model.wndep = 0.0;
    }
    if (!truth(model.wnsdGiven)) {
        model.wnsd = 0.0;
    }
    if (!truth(model.wphinGiven)) {
        model.wphin = 0.0;
    }
    if (!truth(model.wngateGiven)) {
        model.wngate = 0.0;
    }
    if (!truth(model.wvbmGiven)) {
        model.wvbm = 0.0;
    }
    if (!truth(model.wxtGiven)) {
        model.wxt = 0.0;
    }
    if (!truth(model.wkt1Given)) {
        model.wkt1 = 0.0;
    }
    if (!truth(model.wkt1lGiven)) {
        model.wkt1l = 0.0;
    }
    if (!truth(model.wkt2Given)) {
        model.wkt2 = 0.0;
    }
    if (!truth(model.wk3Given)) {
        model.wk3 = 0.0;
    }
    if (!truth(model.wk3bGiven)) {
        model.wk3b = 0.0;
    }
    if (!truth(model.ww0Given)) {
        model.ww0 = 0.0;
    }
    if (!truth(model.wlpe0Given)) {
        model.wlpe0 = 0.0;
    }
    if (!truth(model.wlpebGiven)) {
        model.wlpeb = 0.0;
    }
    if (!truth(model.wdvtp0Given)) {
        model.wdvtp0 = 0.0;
    }
    if (!truth(model.wdvtp1Given)) {
        model.wdvtp1 = 0.0;
    }
    if (!truth(model.wdvt0Given)) {
        model.wdvt0 = 0.0;
    }
    if (!truth(model.wdvt1Given)) {
        model.wdvt1 = 0.0;
    }
    if (!truth(model.wdvt2Given)) {
        model.wdvt2 = 0.0;
    }
    if (!truth(model.wdvt0wGiven)) {
        model.wdvt0w = 0.0;
    }
    if (!truth(model.wdvt1wGiven)) {
        model.wdvt1w = 0.0;
    }
    if (!truth(model.wdvt2wGiven)) {
        model.wdvt2w = 0.0;
    }
    if (!truth(model.wdroutGiven)) {
        model.wdrout = 0.0;
    }
    if (!truth(model.wdsubGiven)) {
        model.wdsub = 0.0;
    }
    if (!truth(model.wvth0Given)) {
        model.wvth0 = 0.0;
    }
    if (!truth(model.wuaGiven)) {
        model.wua = 0.0;
    }
    if (!truth(model.wua1Given)) {
        model.wua1 = 0.0;
    }
    if (!truth(model.wubGiven)) {
        model.wub = 0.0;
    }
    if (!truth(model.wub1Given)) {
        model.wub1 = 0.0;
    }
    if (!truth(model.wucGiven)) {
        model.wuc = 0.0;
    }
    if (!truth(model.wuc1Given)) {
        model.wuc1 = 0.0;
    }
    if (!truth(model.wudGiven)) {
        model.wud = 0.0;
    }
    if (!truth(model.wud1Given)) {
        model.wud1 = 0.0;
    }
    if (!truth(model.wupGiven)) {
        model.wup = 0.0;
    }
    if (!truth(model.wlpGiven)) {
        model.wlp = 0.0;
    }
    if (!truth(model.wu0Given)) {
        model.wu0 = 0.0;
    }
    if (!truth(model.wuteGiven)) {
        model.wute = 0.0;
    }
    if (!truth(model.wvoffGiven)) {
        model.wvoff = 0.0;
    }
    if (!truth(model.wminvGiven)) {
        model.wminv = 0.0;
    }
    if (!truth(model.wminvcvGiven)) {
        model.wminvcv = 0.0;
    }
    if (!truth(model.wfproutGiven)) {
        model.wfprout = 0.0;
    }
    if (!truth(model.wpditsGiven)) {
        model.wpdits = 0.0;
    }
    if (!truth(model.wpditsdGiven)) {
        model.wpditsd = 0.0;
    }
    if (!truth(model.wdeltaGiven)) {
        model.wdelta = 0.0;
    }
    if (!truth(model.wrdswGiven)) {
        model.wrdsw = 0.0;
    }
    if (!truth(model.wrdwGiven)) {
        model.wrdw = 0.0;
    }
    if (!truth(model.wrswGiven)) {
        model.wrsw = 0.0;
    }
    if (!truth(model.wprwbGiven)) {
        model.wprwb = 0.0;
    }
    if (!truth(model.wprwgGiven)) {
        model.wprwg = 0.0;
    }
    if (!truth(model.wprtGiven)) {
        model.wprt = 0.0;
    }
    if (!truth(model.weta0Given)) {
        model.weta0 = 0.0;
    }
    if (!truth(model.wetabGiven)) {
        model.wetab = 0.0;
    }
    if (!truth(model.wpclmGiven)) {
        model.wpclm = 0.0;
    }
    if (!truth(model.wpdibl1Given)) {
        model.wpdibl1 = 0.0;
    }
    if (!truth(model.wpdibl2Given)) {
        model.wpdibl2 = 0.0;
    }
    if (!truth(model.wpdiblbGiven)) {
        model.wpdiblb = 0.0;
    }
    if (!truth(model.wpscbe1Given)) {
        model.wpscbe1 = 0.0;
    }
    if (!truth(model.wpscbe2Given)) {
        model.wpscbe2 = 0.0;
    }
    if (!truth(model.wpvagGiven)) {
        model.wpvag = 0.0;
    }
    if (!truth(model.wwrGiven)) {
        model.wwr = 0.0;
    }
    if (!truth(model.wdwgGiven)) {
        model.wdwg = 0.0;
    }
    if (!truth(model.wdwbGiven)) {
        model.wdwb = 0.0;
    }
    if (!truth(model.wb0Given)) {
        model.wb0 = 0.0;
    }
    if (!truth(model.wb1Given)) {
        model.wb1 = 0.0;
    }
    if (!truth(model.walpha0Given)) {
        model.walpha0 = 0.0;
    }
    if (!truth(model.walpha1Given)) {
        model.walpha1 = 0.0;
    }
    if (!truth(model.wbeta0Given)) {
        model.wbeta0 = 0.0;
    }
    if (!truth(model.wagidlGiven)) {
        model.wagidl = 0.0;
    }
    if (!truth(model.wbgidlGiven)) {
        model.wbgidl = 0.0;
    }
    if (!truth(model.wcgidlGiven)) {
        model.wcgidl = 0.0;
    }
    if (!truth(model.wegidlGiven)) {
        model.wegidl = 0.0;
    }
    if (!truth(model.wagislGiven)) {
        if truth(model.wagidlGiven) {
            model.wagisl = model.wagidl;
        } else {
            model.wagisl = 0.0;
        }
    }
    if (!truth(model.wbgislGiven)) {
        if truth(model.wbgidlGiven) {
            model.wbgisl = model.wbgidl;
        } else {
            model.wbgisl = 0.0;
        }
    }
    if (!truth(model.wcgislGiven)) {
        if truth(model.wcgidlGiven) {
            model.wcgisl = model.wcgidl;
        } else {
            model.wcgisl = 0.0;
        }
    }
    if (!truth(model.wegislGiven)) {
        if truth(model.wegidlGiven) {
            model.wegisl = model.wegidl;
        } else {
            model.wegisl = 0.0;
        }
    }
    if (!truth(model.waigcGiven)) {
        model.waigc = 0.0;
    }
    if (!truth(model.wbigcGiven)) {
        model.wbigc = 0.0;
    }
    if (!truth(model.wcigcGiven)) {
        model.wcigc = 0.0;
    }
    if (!model.aigsdGiven && (model.aigsGiven || model.aigdGiven)) {
        if (!truth(model.waigsGiven)) {
            model.waigs = 0.0;
        }
        if (!truth(model.waigdGiven)) {
            model.waigd = 0.0;
        }
    } else {
        if (!truth(model.waigsdGiven)) {
            model.waigsd = 0.0;
        }
        model.waigd = model.waigsd;
        model.waigs = model.waigd;
    }
    if (!model.bigsdGiven && (model.bigsGiven || model.bigdGiven)) {
        if (!truth(model.wbigsGiven)) {
            model.wbigs = 0.0;
        }
        if (!truth(model.wbigdGiven)) {
            model.wbigd = 0.0;
        }
    } else {
        if (!truth(model.wbigsdGiven)) {
            model.wbigsd = 0.0;
        }
        model.wbigd = model.wbigsd;
        model.wbigs = model.wbigd;
    }
    if (!model.cigsdGiven && (model.cigsGiven || model.cigdGiven)) {
        if (!truth(model.wcigsGiven)) {
            model.wcigs = 0.0;
        }
        if (!truth(model.wcigdGiven)) {
            model.wcigd = 0.0;
        }
    } else {
        if (!truth(model.wcigsdGiven)) {
            model.wcigsd = 0.0;
        }
        model.wcigd = model.wcigsd;
        model.wcigs = model.wcigd;
    }
    if (!truth(model.waigbaccGiven)) {
        model.waigbacc = 0.0;
    }
    if (!truth(model.wbigbaccGiven)) {
        model.wbigbacc = 0.0;
    }
    if (!truth(model.wcigbaccGiven)) {
        model.wcigbacc = 0.0;
    }
    if (!truth(model.waigbinvGiven)) {
        model.waigbinv = 0.0;
    }
    if (!truth(model.wbigbinvGiven)) {
        model.wbigbinv = 0.0;
    }
    if (!truth(model.wcigbinvGiven)) {
        model.wcigbinv = 0.0;
    }
    if (!truth(model.wnigcGiven)) {
        model.wnigc = 0.0;
    }
    if (!truth(model.wnigbinvGiven)) {
        model.wnigbinv = 0.0;
    }
    if (!truth(model.wnigbaccGiven)) {
        model.wnigbacc = 0.0;
    }
    if (!truth(model.wntoxGiven)) {
        model.wntox = 0.0;
    }
    if (!truth(model.weigbinvGiven)) {
        model.weigbinv = 0.0;
    }
    if (!truth(model.wpigcdGiven)) {
        model.wpigcd = 0.0;
    }
    if (!truth(model.wpoxedgeGiven)) {
        model.wpoxedge = 0.0;
    }
    if (!truth(model.wxrcrg1Given)) {
        model.wxrcrg1 = 0.0;
    }
    if (!truth(model.wxrcrg2Given)) {
        model.wxrcrg2 = 0.0;
    }
    if (!truth(model.weuGiven)) {
        model.weu = 0.0;
    }
    if (!truth(model.wvfbGiven)) {
        model.wvfb = 0.0;
    }
    if (!truth(model.wlambdaGiven)) {
        model.wlambda = 0.0;
    }
    if (!truth(model.wvtlGiven)) {
        model.wvtl = 0.0;
    }
    if (!truth(model.wxnGiven)) {
        model.wxn = 0.0;
    }
    if (!truth(model.wvfbsdoffGiven)) {
        model.wvfbsdoff = 0.0;
    }
    if (!truth(model.wtvfbsdoffGiven)) {
        model.wtvfbsdoff = 0.0;
    }
    if (!truth(model.wtvoffGiven)) {
        model.wtvoff = 0.0;
    }

    if (!truth(model.wcgslGiven)) {
        model.wcgsl = 0.0;
    }
    if (!truth(model.wcgdlGiven)) {
        model.wcgdl = 0.0;
    }
    if (!truth(model.wckappasGiven)) {
        model.wckappas = 0.0;
    }
    if (!truth(model.wckappadGiven)) {
        model.wckappad = 0.0;
    }
    if (!truth(model.wcfGiven)) {
        model.wcf = 0.0;
    }
    if (!truth(model.wclcGiven)) {
        model.wclc = 0.0;
    }
    if (!truth(model.wcleGiven)) {
        model.wcle = 0.0;
    }
    if (!truth(model.wvfbcvGiven)) {
        model.wvfbcv = 0.0;
    }
    if (!truth(model.wacdeGiven)) {
        model.wacde = 0.0;
    }
    if (!truth(model.wmoinGiven)) {
        model.wmoin = 0.0;
    }
    if (!truth(model.wnoffGiven)) {
        model.wnoff = 0.0;
    }
    if (!truth(model.wvoffcvGiven)) {
        model.wvoffcv = 0.0;
    }

    if (!truth(model.pcdscGiven)) {
        model.pcdsc = 0.0;
    }
    if (!truth(model.pcdscbGiven)) {
        model.pcdscb = 0.0;
    }
    if (!truth(model.pcdscdGiven)) {
        model.pcdscd = 0.0;
    }
    if (!truth(model.pcitGiven)) {
        model.pcit = 0.0;
    }
    if (!truth(model.pnfactorGiven)) {
        model.pnfactor = 0.0;
    }
    if (!truth(model.pxjGiven)) {
        model.pxj = 0.0;
    }
    if (!truth(model.pvsatGiven)) {
        model.pvsat = 0.0;
    }
    if (!truth(model.patGiven)) {
        model.pat = 0.0;
    }
    if (!truth(model.pa0Given)) {
        model.pa0 = 0.0;
    }

    if (!truth(model.pagsGiven)) {
        model.pags = 0.0;
    }
    if (!truth(model.pa1Given)) {
        model.pa1 = 0.0;
    }
    if (!truth(model.pa2Given)) {
        model.pa2 = 0.0;
    }
    if (!truth(model.pketaGiven)) {
        model.pketa = 0.0;
    }
    if (!truth(model.pnsubGiven)) {
        model.pnsub = 0.0;
    }
    if (!truth(model.pndepGiven)) {
        model.pndep = 0.0;
    }
    if (!truth(model.pnsdGiven)) {
        model.pnsd = 0.0;
    }
    if (!truth(model.pphinGiven)) {
        model.pphin = 0.0;
    }
    if (!truth(model.pngateGiven)) {
        model.pngate = 0.0;
    }
    if (!truth(model.pvbmGiven)) {
        model.pvbm = 0.0;
    }
    if (!truth(model.pxtGiven)) {
        model.pxt = 0.0;
    }
    if (!truth(model.pkt1Given)) {
        model.pkt1 = 0.0;
    }
    if (!truth(model.pkt1lGiven)) {
        model.pkt1l = 0.0;
    }
    if (!truth(model.pkt2Given)) {
        model.pkt2 = 0.0;
    }
    if (!truth(model.pk3Given)) {
        model.pk3 = 0.0;
    }
    if (!truth(model.pk3bGiven)) {
        model.pk3b = 0.0;
    }
    if (!truth(model.pw0Given)) {
        model.pw0 = 0.0;
    }
    if (!truth(model.plpe0Given)) {
        model.plpe0 = 0.0;
    }
    if (!truth(model.plpebGiven)) {
        model.plpeb = 0.0;
    }
    if (!truth(model.pdvtp0Given)) {
        model.pdvtp0 = 0.0;
    }
    if (!truth(model.pdvtp1Given)) {
        model.pdvtp1 = 0.0;
    }
    if (!truth(model.pdvt0Given)) {
        model.pdvt0 = 0.0;
    }
    if (!truth(model.pdvt1Given)) {
        model.pdvt1 = 0.0;
    }
    if (!truth(model.pdvt2Given)) {
        model.pdvt2 = 0.0;
    }
    if (!truth(model.pdvt0wGiven)) {
        model.pdvt0w = 0.0;
    }
    if (!truth(model.pdvt1wGiven)) {
        model.pdvt1w = 0.0;
    }
    if (!truth(model.pdvt2wGiven)) {
        model.pdvt2w = 0.0;
    }
    if (!truth(model.pdroutGiven)) {
        model.pdrout = 0.0;
    }
    if (!truth(model.pdsubGiven)) {
        model.pdsub = 0.0;
    }
    if (!truth(model.pvth0Given)) {
        model.pvth0 = 0.0;
    }
    if (!truth(model.puaGiven)) {
        model.pua = 0.0;
    }
    if (!truth(model.pua1Given)) {
        model.pua1 = 0.0;
    }
    if (!truth(model.pubGiven)) {
        model.r#pub = 0.0;
    }
    if (!truth(model.pub1Given)) {
        model.pub1 = 0.0;
    }
    if (!truth(model.pucGiven)) {
        model.puc = 0.0;
    }
    if (!truth(model.puc1Given)) {
        model.puc1 = 0.0;
    }
    if (!truth(model.pudGiven)) {
        model.pud = 0.0;
    }
    if (!truth(model.pud1Given)) {
        model.pud1 = 0.0;
    }
    if (!truth(model.pupGiven)) {
        model.pup = 0.0;
    }
    if (!truth(model.plpGiven)) {
        model.plp = 0.0;
    }
    if (!truth(model.pu0Given)) {
        model.pu0 = 0.0;
    }
    if (!truth(model.puteGiven)) {
        model.pute = 0.0;
    }
    if (!truth(model.pvoffGiven)) {
        model.pvoff = 0.0;
    }
    if (!truth(model.pminvGiven)) {
        model.pminv = 0.0;
    }
    if (!truth(model.pminvcvGiven)) {
        model.pminvcv = 0.0;
    }
    if (!truth(model.pfproutGiven)) {
        model.pfprout = 0.0;
    }
    if (!truth(model.ppditsGiven)) {
        model.ppdits = 0.0;
    }
    if (!truth(model.ppditsdGiven)) {
        model.ppditsd = 0.0;
    }
    if (!truth(model.pdeltaGiven)) {
        model.pdelta = 0.0;
    }
    if (!truth(model.prdswGiven)) {
        model.prdsw = 0.0;
    }
    if (!truth(model.prdwGiven)) {
        model.prdw = 0.0;
    }
    if (!truth(model.prswGiven)) {
        model.prsw = 0.0;
    }
    if (!truth(model.pprwbGiven)) {
        model.pprwb = 0.0;
    }
    if (!truth(model.pprwgGiven)) {
        model.pprwg = 0.0;
    }
    if (!truth(model.pprtGiven)) {
        model.pprt = 0.0;
    }
    if (!truth(model.peta0Given)) {
        model.peta0 = 0.0;
    }
    if (!truth(model.petabGiven)) {
        model.petab = 0.0;
    }
    if (!truth(model.ppclmGiven)) {
        model.ppclm = 0.0;
    }
    if (!truth(model.ppdibl1Given)) {
        model.ppdibl1 = 0.0;
    }
    if (!truth(model.ppdibl2Given)) {
        model.ppdibl2 = 0.0;
    }
    if (!truth(model.ppdiblbGiven)) {
        model.ppdiblb = 0.0;
    }
    if (!truth(model.ppscbe1Given)) {
        model.ppscbe1 = 0.0;
    }
    if (!truth(model.ppscbe2Given)) {
        model.ppscbe2 = 0.0;
    }
    if (!truth(model.ppvagGiven)) {
        model.ppvag = 0.0;
    }
    if (!truth(model.pwrGiven)) {
        model.pwr = 0.0;
    }
    if (!truth(model.pdwgGiven)) {
        model.pdwg = 0.0;
    }
    if (!truth(model.pdwbGiven)) {
        model.pdwb = 0.0;
    }
    if (!truth(model.pb0Given)) {
        model.pb0 = 0.0;
    }
    if (!truth(model.pb1Given)) {
        model.pb1 = 0.0;
    }
    if (!truth(model.palpha0Given)) {
        model.palpha0 = 0.0;
    }
    if (!truth(model.palpha1Given)) {
        model.palpha1 = 0.0;
    }
    if (!truth(model.pbeta0Given)) {
        model.pbeta0 = 0.0;
    }
    if (!truth(model.pagidlGiven)) {
        model.pagidl = 0.0;
    }
    if (!truth(model.pbgidlGiven)) {
        model.pbgidl = 0.0;
    }
    if (!truth(model.pcgidlGiven)) {
        model.pcgidl = 0.0;
    }
    if (!truth(model.pegidlGiven)) {
        model.pegidl = 0.0;
    }
    if (!truth(model.pagislGiven)) {
        if truth(model.pagidlGiven) {
            model.pagisl = model.pagidl;
        } else {
            model.pagisl = 0.0;
        }
    }
    if (!truth(model.pbgislGiven)) {
        if truth(model.pbgidlGiven) {
            model.pbgisl = model.pbgidl;
        } else {
            model.pbgisl = 0.0;
        }
    }
    if (!truth(model.pcgislGiven)) {
        if truth(model.pcgidlGiven) {
            model.pcgisl = model.pcgidl;
        } else {
            model.pcgisl = 0.0;
        }
    }
    if (!truth(model.pegislGiven)) {
        if truth(model.pegidlGiven) {
            model.pegisl = model.pegidl;
        } else {
            model.pegisl = 0.0;
        }
    }
    if (!truth(model.paigcGiven)) {
        model.paigc = 0.0;
    }
    if (!truth(model.pbigcGiven)) {
        model.pbigc = 0.0;
    }
    if (!truth(model.pcigcGiven)) {
        model.pcigc = 0.0;
    }
    if (!model.aigsdGiven && (model.aigsGiven || model.aigdGiven)) {
        if (!truth(model.paigsGiven)) {
            model.paigs = 0.0;
        }
        if (!truth(model.paigdGiven)) {
            model.paigd = 0.0;
        }
    } else {
        if (!truth(model.paigsdGiven)) {
            model.paigsd = 0.0;
        }
        model.paigd = model.paigsd;
        model.paigs = model.paigd;
    }
    if (!model.bigsdGiven && (model.bigsGiven || model.bigdGiven)) {
        if (!truth(model.pbigsGiven)) {
            model.pbigs = 0.0;
        }
        if (!truth(model.pbigdGiven)) {
            model.pbigd = 0.0;
        }
    } else {
        if (!truth(model.pbigsdGiven)) {
            model.pbigsd = 0.0;
        }
        model.pbigd = model.pbigsd;
        model.pbigs = model.pbigd;
    }
    if (!model.cigsdGiven && (model.cigsGiven || model.cigdGiven)) {
        if (!truth(model.pcigsGiven)) {
            model.pcigs = 0.0;
        }
        if (!truth(model.pcigdGiven)) {
            model.pcigd = 0.0;
        }
    } else {
        if (!truth(model.pcigsdGiven)) {
            model.pcigsd = 0.0;
        }
        model.pcigd = model.pcigsd;
        model.pcigs = model.pcigd;
    }
    if (!truth(model.paigbaccGiven)) {
        model.paigbacc = 0.0;
    }
    if (!truth(model.pbigbaccGiven)) {
        model.pbigbacc = 0.0;
    }
    if (!truth(model.pcigbaccGiven)) {
        model.pcigbacc = 0.0;
    }
    if (!truth(model.paigbinvGiven)) {
        model.paigbinv = 0.0;
    }
    if (!truth(model.pbigbinvGiven)) {
        model.pbigbinv = 0.0;
    }
    if (!truth(model.pcigbinvGiven)) {
        model.pcigbinv = 0.0;
    }
    if (!truth(model.pnigcGiven)) {
        model.pnigc = 0.0;
    }
    if (!truth(model.pnigbinvGiven)) {
        model.pnigbinv = 0.0;
    }
    if (!truth(model.pnigbaccGiven)) {
        model.pnigbacc = 0.0;
    }
    if (!truth(model.pntoxGiven)) {
        model.pntox = 0.0;
    }
    if (!truth(model.peigbinvGiven)) {
        model.peigbinv = 0.0;
    }
    if (!truth(model.ppigcdGiven)) {
        model.ppigcd = 0.0;
    }
    if (!truth(model.ppoxedgeGiven)) {
        model.ppoxedge = 0.0;
    }
    if (!truth(model.pxrcrg1Given)) {
        model.pxrcrg1 = 0.0;
    }
    if (!truth(model.pxrcrg2Given)) {
        model.pxrcrg2 = 0.0;
    }
    if (!truth(model.peuGiven)) {
        model.peu = 0.0;
    }
    if (!truth(model.pvfbGiven)) {
        model.pvfb = 0.0;
    }
    if (!truth(model.plambdaGiven)) {
        model.plambda = 0.0;
    }
    if (!truth(model.pvtlGiven)) {
        model.pvtl = 0.0;
    }
    if (!truth(model.pxnGiven)) {
        model.pxn = 0.0;
    }
    if (!truth(model.pvfbsdoffGiven)) {
        model.pvfbsdoff = 0.0;
    }
    if (!truth(model.ptvfbsdoffGiven)) {
        model.ptvfbsdoff = 0.0;
    }
    if (!truth(model.ptvoffGiven)) {
        model.ptvoff = 0.0;
    }

    if (!truth(model.pcgslGiven)) {
        model.pcgsl = 0.0;
    }
    if (!truth(model.pcgdlGiven)) {
        model.pcgdl = 0.0;
    }
    if (!truth(model.pckappasGiven)) {
        model.pckappas = 0.0;
    }
    if (!truth(model.pckappadGiven)) {
        model.pckappad = 0.0;
    }
    if (!truth(model.pcfGiven)) {
        model.pcf = 0.0;
    }
    if (!truth(model.pclcGiven)) {
        model.pclc = 0.0;
    }
    if (!truth(model.pcleGiven)) {
        model.pcle = 0.0;
    }
    if (!truth(model.pvfbcvGiven)) {
        model.pvfbcv = 0.0;
    }
    if (!truth(model.pacdeGiven)) {
        model.pacde = 0.0;
    }
    if (!truth(model.pmoinGiven)) {
        model.pmoin = 0.0;
    }
    if (!truth(model.pnoffGiven)) {
        model.pnoff = 0.0;
    }
    if (!truth(model.pvoffcvGiven)) {
        model.pvoffcv = 0.0;
    }

    if (!truth(model.gamma1Given)) {
        model.gamma1 = 0.0;
    }
    if (!truth(model.lgamma1Given)) {
        model.lgamma1 = 0.0;
    }
    if (!truth(model.wgamma1Given)) {
        model.wgamma1 = 0.0;
    }
    if (!truth(model.pgamma1Given)) {
        model.pgamma1 = 0.0;
    }
    if (!truth(model.gamma2Given)) {
        model.gamma2 = 0.0;
    }
    if (!truth(model.lgamma2Given)) {
        model.lgamma2 = 0.0;
    }
    if (!truth(model.wgamma2Given)) {
        model.wgamma2 = 0.0;
    }
    if (!truth(model.pgamma2Given)) {
        model.pgamma2 = 0.0;
    }
    if (!truth(model.vbxGiven)) {
        model.vbx = 0.0;
    }
    if (!truth(model.lvbxGiven)) {
        model.lvbx = 0.0;
    }
    if (!truth(model.wvbxGiven)) {
        model.wvbx = 0.0;
    }
    if (!truth(model.pvbxGiven)) {
        model.pvbx = 0.0;
    }

    if (!truth(model.tnomGiven)) {
        model.tnom = nomTemp;
    }
    if (!truth(model.LintGiven)) {
        model.Lint = 0.0;
    }
    if (!truth(model.LlGiven)) {
        model.Ll = 0.0;
    }
    if (!truth(model.LlcGiven)) {
        model.Llc = model.Ll;
    }
    if (!truth(model.LlnGiven)) {
        model.Lln = 1.0;
    }
    if (!truth(model.LwGiven)) {
        model.Lw = 0.0;
    }
    if (!truth(model.LwcGiven)) {
        model.Lwc = model.Lw;
    }
    if (!truth(model.LwnGiven)) {
        model.Lwn = 1.0;
    }
    if (!truth(model.LwlGiven)) {
        model.Lwl = 0.0;
    }
    if (!truth(model.LwlcGiven)) {
        model.Lwlc = model.Lwl;
    }
    if (!truth(model.LminGiven)) {
        model.Lmin = 0.0;
    }
    if (!truth(model.LmaxGiven)) {
        model.Lmax = 1.0;
    }
    if (!truth(model.WintGiven)) {
        model.Wint = 0.0;
    }
    if (!truth(model.WlGiven)) {
        model.Wl = 0.0;
    }
    if (!truth(model.WlcGiven)) {
        model.Wlc = model.Wl;
    }
    if (!truth(model.WlnGiven)) {
        model.Wln = 1.0;
    }
    if (!truth(model.WwGiven)) {
        model.Ww = 0.0;
    }
    if (!truth(model.WwcGiven)) {
        model.Wwc = model.Ww;
    }
    if (!truth(model.WwnGiven)) {
        model.Wwn = 1.0;
    }
    if (!truth(model.WwlGiven)) {
        model.Wwl = 0.0;
    }
    if (!truth(model.WwlcGiven)) {
        model.Wwlc = model.Wwl;
    }
    if (!truth(model.WminGiven)) {
        model.Wmin = 0.0;
    }
    if (!truth(model.WmaxGiven)) {
        model.Wmax = 1.0;
    }
    if (!truth(model.dwcGiven)) {
        model.dwc = model.Wint;
    }
    if (!truth(model.dlcGiven)) {
        model.dlc = model.Lint;
    }
    if (!truth(model.xlGiven)) {
        model.xl = 0.0;
    }
    if (!truth(model.xwGiven)) {
        model.xw = 0.0;
    }
    if (!truth(model.dlcigGiven)) {
        model.dlcig = model.Lint;
    }
    if (!truth(model.dlcigdGiven)) {
        if truth(model.dlcigGiven) {
            model.dlcigd = model.dlcig;
        } else {
            model.dlcigd = model.Lint;
        }
    }
    if (!truth(model.dwjGiven)) {
        model.dwj = model.dwc;
    }
    if (!truth(model.cfGiven)) {
        model.cf = 2.0 * model.epsrox * EPS0 / PI * log(1.0 + 0.4e-6 / model.toxe);
    }

    if (!truth(model.xpartGiven)) {
        model.xpart = 0.0;
    }
    if (!truth(model.sheetResistanceGiven)) {
        model.sheetResistance = 0.0;
    }

    if (!truth(model.SunitAreaJctCapGiven)) {
        model.SunitAreaJctCap = 5.0E-4;
    }
    if (!truth(model.DunitAreaJctCapGiven)) {
        model.DunitAreaJctCap = model.SunitAreaJctCap;
    }
    if (!truth(model.SunitLengthSidewallJctCapGiven)) {
        model.SunitLengthSidewallJctCap = 5.0E-10;
    }
    if (!truth(model.DunitLengthSidewallJctCapGiven)) {
        model.DunitLengthSidewallJctCap = model.SunitLengthSidewallJctCap;
    }
    if (!truth(model.SunitLengthGateSidewallJctCapGiven)) {
        model.SunitLengthGateSidewallJctCap = model.SunitLengthSidewallJctCap;
    }
    if (!truth(model.DunitLengthGateSidewallJctCapGiven)) {
        model.DunitLengthGateSidewallJctCap = model.SunitLengthGateSidewallJctCap;
    }
    if (!truth(model.SjctSatCurDensityGiven)) {
        model.SjctSatCurDensity = 1.0E-4;
    }
    if (!truth(model.DjctSatCurDensityGiven)) {
        model.DjctSatCurDensity = model.SjctSatCurDensity;
    }
    if (!truth(model.SjctSidewallSatCurDensityGiven)) {
        model.SjctSidewallSatCurDensity = 0.0;
    }
    if (!truth(model.DjctSidewallSatCurDensityGiven)) {
        model.DjctSidewallSatCurDensity = model.SjctSidewallSatCurDensity;
    }
    if (!truth(model.SjctGateSidewallSatCurDensityGiven)) {
        model.SjctGateSidewallSatCurDensity = 0.0;
    }
    if (!truth(model.DjctGateSidewallSatCurDensityGiven)) {
        model.DjctGateSidewallSatCurDensity = model.SjctGateSidewallSatCurDensity;
    }
    if (!truth(model.SbulkJctPotentialGiven)) {
        model.SbulkJctPotential = 1.0;
    }
    if (!truth(model.DbulkJctPotentialGiven)) {
        model.DbulkJctPotential = model.SbulkJctPotential;
    }
    if (!truth(model.SsidewallJctPotentialGiven)) {
        model.SsidewallJctPotential = 1.0;
    }
    if (!truth(model.DsidewallJctPotentialGiven)) {
        model.DsidewallJctPotential = model.SsidewallJctPotential;
    }
    if (!truth(model.SGatesidewallJctPotentialGiven)) {
        model.SGatesidewallJctPotential = model.SsidewallJctPotential;
    }
    if (!truth(model.DGatesidewallJctPotentialGiven)) {
        model.DGatesidewallJctPotential = model.SGatesidewallJctPotential;
    }
    if (!truth(model.SbulkJctBotGradingCoeffGiven)) {
        model.SbulkJctBotGradingCoeff = 0.5;
    }
    if (!truth(model.DbulkJctBotGradingCoeffGiven)) {
        model.DbulkJctBotGradingCoeff = model.SbulkJctBotGradingCoeff;
    }
    if (!truth(model.SbulkJctSideGradingCoeffGiven)) {
        model.SbulkJctSideGradingCoeff = 0.33;
    }
    if (!truth(model.DbulkJctSideGradingCoeffGiven)) {
        model.DbulkJctSideGradingCoeff = model.SbulkJctSideGradingCoeff;
    }
    if (!truth(model.SbulkJctGateSideGradingCoeffGiven)) {
        model.SbulkJctGateSideGradingCoeff = model.SbulkJctSideGradingCoeff;
    }
    if (!truth(model.DbulkJctGateSideGradingCoeffGiven)) {
        model.DbulkJctGateSideGradingCoeff = model.SbulkJctGateSideGradingCoeff;
    }
    if (!truth(model.SjctEmissionCoeffGiven)) {
        model.SjctEmissionCoeff = 1.0;
    }
    if (!truth(model.DjctEmissionCoeffGiven)) {
        model.DjctEmissionCoeff = model.SjctEmissionCoeff;
    }
    if (!truth(model.SjctTempExponentGiven)) {
        model.SjctTempExponent = 3.0;
    }
    if (!truth(model.DjctTempExponentGiven)) {
        model.DjctTempExponent = model.SjctTempExponent;
    }

    if (!truth(model.jtssGiven)) {
        model.jtss = 0.0;
    }
    if (!truth(model.jtsdGiven)) {
        model.jtsd = model.jtss;
    }
    if (!truth(model.jtsswsGiven)) {
        model.jtssws = 0.0;
    }
    if (!truth(model.jtsswdGiven)) {
        model.jtsswd = model.jtssws;
    }
    if (!truth(model.jtsswgsGiven)) {
        model.jtsswgs = 0.0;
    }
    if (!truth(model.jtsswgdGiven)) {
        model.jtsswgd = model.jtsswgs;
    }
    if (!truth(model.njtsGiven)) {
        model.njts = 20.0;
    }
    if (!truth(model.njtsswGiven)) {
        model.njtssw = 20.0;
    }
    if (!truth(model.njtsswgGiven)) {
        model.njtsswg = 20.0;
    }
    if (!truth(model.njtsdGiven)) {
        if truth(model.njtsGiven) {
            model.njtsd = model.njts;
        } else {
            model.njtsd = 20.0;
        }
    }
    if (!truth(model.njtsswdGiven)) {
        if truth(model.njtsswGiven) {
            model.njtsswd = model.njtssw;
        } else {
            model.njtsswd = 20.0;
        }
    }
    if (!truth(model.njtsswgdGiven)) {
        if truth(model.njtsswgGiven) {
            model.njtsswgd = model.njtsswg;
        } else {
            model.njtsswgd = 20.0;
        }
    }
    if (!truth(model.xtssGiven)) {
        model.xtss = 0.02;
    }
    if (!truth(model.xtsdGiven)) {
        model.xtsd = model.xtss;
    }
    if (!truth(model.xtsswsGiven)) {
        model.xtssws = 0.02;
    }
    if (!truth(model.xtsswdGiven)) {
        model.xtsswd = model.xtssws;
    }
    if (!truth(model.xtsswgsGiven)) {
        model.xtsswgs = 0.02;
    }
    if (!truth(model.xtsswgdGiven)) {
        model.xtsswgd = model.xtsswgs;
    }
    if (!truth(model.tnjtsGiven)) {
        model.tnjts = 0.0;
    }
    if (!truth(model.tnjtsswGiven)) {
        model.tnjtssw = 0.0;
    }
    if (!truth(model.tnjtsswgGiven)) {
        model.tnjtsswg = 0.0;
    }
    if (!truth(model.tnjtsdGiven)) {
        if truth(model.tnjtsGiven) {
            model.tnjtsd = model.tnjts;
        } else {
            model.tnjtsd = 0.0;
        }
    }
    if (!truth(model.tnjtsswdGiven)) {
        if truth(model.tnjtsswGiven) {
            model.tnjtsswd = model.tnjtssw;
        } else {
            model.tnjtsswd = 0.0;
        }
    }
    if (!truth(model.tnjtsswgdGiven)) {
        if truth(model.tnjtsswgGiven) {
            model.tnjtsswgd = model.tnjtsswg;
        } else {
            model.tnjtsswgd = 0.0;
        }
    }
    if (!truth(model.vtssGiven)) {
        model.vtss = 10.0;
    }
    if (!truth(model.vtsdGiven)) {
        model.vtsd = model.vtss;
    }
    if (!truth(model.vtsswsGiven)) {
        model.vtssws = 10.0;
    }
    if (!truth(model.vtsswdGiven)) {
        model.vtsswd = model.vtssws;
    }
    if (!truth(model.vtsswgsGiven)) {
        model.vtsswgs = 10.0;
    }
    if (!truth(model.vtsswgdGiven)) {
        model.vtsswgd = model.vtsswgs;
    }

    if (!truth(model.oxideTrapDensityAGiven)) {
        if (model.r#type == NMOS) {
            model.oxideTrapDensityA = 6.25e41;
        } else {
            model.oxideTrapDensityA = 6.188e40;
        }
    }
    if (!truth(model.oxideTrapDensityBGiven)) {
        if (model.r#type == NMOS) {
            model.oxideTrapDensityB = 3.125e26;
        } else {
            model.oxideTrapDensityB = 1.5e25;
        }
    }
    if (!truth(model.oxideTrapDensityCGiven)) {
        model.oxideTrapDensityC = 8.75e9;
    }
    if (!truth(model.emGiven)) {
        model.em = 4.1e7;
    }
    if (!truth(model.efGiven)) {
        model.ef = 1.0;
    }
    if (!truth(model.afGiven)) {
        model.af = 1.0;
    }
    if (!truth(model.kfGiven)) {
        model.kf = 0.0;
    }

    if (!truth(model.sarefGiven)) {
        model.saref = 1.0e-6;
    }
    if (!truth(model.sbrefGiven)) {
        model.sbref = 1.0e-6;
    }
    if (!truth(model.wlodGiven)) {
        model.wlod = 0.0;
    }
    if (!truth(model.ku0Given)) {
        model.ku0 = 0.0;
    }
    if (!truth(model.kvsatGiven)) {
        model.kvsat = 0.0;
    }
    if (!truth(model.kvth0Given)) {
        model.kvth0 = 0.0;
    }
    if (!truth(model.tku0Given)) {
        model.tku0 = 0.0;
    }
    if (!truth(model.llodku0Given)) {
        model.llodku0 = 0.0;
    }
    if (!truth(model.wlodku0Given)) {
        model.wlodku0 = 0.0;
    }
    if (!truth(model.llodvthGiven)) {
        model.llodvth = 0.0;
    }
    if (!truth(model.wlodvthGiven)) {
        model.wlodvth = 0.0;
    }
    if (!truth(model.lku0Given)) {
        model.lku0 = 0.0;
    }
    if (!truth(model.wku0Given)) {
        model.wku0 = 0.0;
    }
    if (!truth(model.pku0Given)) {
        model.pku0 = 0.0;
    }
    if (!truth(model.lkvth0Given)) {
        model.lkvth0 = 0.0;
    }
    if (!truth(model.wkvth0Given)) {
        model.wkvth0 = 0.0;
    }
    if (!truth(model.pkvth0Given)) {
        model.pkvth0 = 0.0;
    }
    if (!truth(model.stk2Given)) {
        model.stk2 = 0.0;
    }
    if (!truth(model.lodk2Given)) {
        model.lodk2 = 1.0;
    }
    if (!truth(model.steta0Given)) {
        model.steta0 = 0.0;
    }
    if (!truth(model.lodeta0Given)) {
        model.lodeta0 = 1.0;
    }

    if (!truth(model.webGiven)) {
        model.web = 0.0;
    }
    if (!truth(model.wecGiven)) {
        model.wec = 0.0;
    }
    if (!truth(model.kvth0weGiven)) {
        model.kvth0we = 0.0;
    }
    if (!truth(model.k2weGiven)) {
        model.k2we = 0.0;
    }
    if (!truth(model.ku0weGiven)) {
        model.ku0we = 0.0;
    }
    if (!truth(model.screfGiven)) {
        model.scref = 1.0E-6;
    }
    if (!truth(model.wpemodGiven)) {
        model.wpemod = 0.0;
    } else if ((model.wpemod != 0.0) && (model.wpemod != 1.0)) {
        model.wpemod = 0.0;
        /* msg */
    }
    if (!truth(model.lkvth0weGiven)) {
        model.lkvth0we = 0.0;
    }
    if (!truth(model.lk2weGiven)) {
        model.lk2we = 0.0;
    }
    if (!truth(model.lku0weGiven)) {
        model.lku0we = 0.0;
    }
    if (!truth(model.wkvth0weGiven)) {
        model.wkvth0we = 0.0;
    }
    if (!truth(model.wk2weGiven)) {
        model.wk2we = 0.0;
    }
    if (!truth(model.wku0weGiven)) {
        model.wku0we = 0.0;
    }
    if (!truth(model.pkvth0weGiven)) {
        model.pkvth0we = 0.0;
    }
    if (!truth(model.pk2weGiven)) {
        model.pk2we = 0.0;
    }
    if (!truth(model.pku0weGiven)) {
        model.pku0we = 0.0;
    }

    DMCGeff = model.dmcg - model.dmcgt;
    DMCIeff = model.dmci;
    DMDGeff = model.dmdg - model.dmcgt;
}

/// Instance defaults.
pub fn setup_inst(model: &Model, here: &mut Inst) {
    if (!truth(here.lGiven)) {
        here.l = 5.0e-6;
    }
    if (!truth(here.wGiven)) {
        here.w = 5.0e-6;
    }
    if (!truth(here.nfGiven)) {
        here.nf = 1.0;
    }
    if (!truth(here.minGiven)) {
        here.min = 0.0;
    }
    if (!truth(here.icVDSGiven)) {
        here.icVDS = 0.0;
    }
    if (!truth(here.icVGSGiven)) {
        here.icVGS = 0.0;
    }
    if (!truth(here.icVBSGiven)) {
        here.icVBS = 0.0;
    }
    if (!truth(here.drainAreaGiven)) {
        here.drainArea = 0.0;
    }
    if (!truth(here.drainPerimeterGiven)) {
        here.drainPerimeter = 0.0;
    }
    if (!truth(here.drainSquaresGiven)) {
        here.drainSquares = 1.0;
    }
    if (!truth(here.sourceAreaGiven)) {
        here.sourceArea = 0.0;
    }
    if (!truth(here.sourcePerimeterGiven)) {
        here.sourcePerimeter = 0.0;
    }
    if (!truth(here.sourceSquaresGiven)) {
        here.sourceSquares = 1.0;
    }

    if (!truth(here.rbdbGiven)) {
        here.rbdb = model.rbdb;
    }
    if (!truth(here.rbsbGiven)) {
        here.rbsb = model.rbsb;
    }
    if (!truth(here.rbpbGiven)) {
        here.rbpb = model.rbpb;
    }
    if (!truth(here.rbpsGiven)) {
        here.rbps = model.rbps;
    }
    if (!truth(here.rbpdGiven)) {
        here.rbpd = model.rbpd;
    }
    if (!truth(here.delvtoGiven)) {
        here.delvto = 0.0;
    }
    if (!truth(here.xgwGiven)) {
        here.xgw = model.xgw;
    }
    if (!truth(here.ngconGiven)) {
        here.ngcon = model.ngcon;
    }

    if (!truth(here.rbodyModGiven)) {
        here.rbodyMod = model.rbodyMod;
    } else if ((here.rbodyMod != 0.0) && (here.rbodyMod != 1.0) && (here.rbodyMod != 2.0)) {
        here.rbodyMod = model.rbodyMod;
        /* msg */
    }

    if (!truth(here.rgateModGiven)) {
        here.rgateMod = model.rgateMod;
    } else if ((here.rgateMod != 0.0)
        && (here.rgateMod != 1.0)
        && (here.rgateMod != 2.0)
        && (here.rgateMod != 3.0))
    {
        here.rgateMod = model.rgateMod;
        /* msg */
    }

    if (!truth(here.geoModGiven)) {
        here.geoMod = model.geoMod;
    }
    if (!truth(here.rgeoModGiven)) {
        here.rgeoMod = 0.0;
    }
    if (!truth(here.trnqsModGiven)) {
        here.trnqsMod = model.trnqsMod;
    } else if ((here.trnqsMod != 0.0) && (here.trnqsMod != 1.0)) {
        here.trnqsMod = model.trnqsMod;
        /* msg */
    }

    if (!truth(here.acnqsModGiven)) {
        here.acnqsMod = model.acnqsMod;
    } else if ((here.acnqsMod != 0.0) && (here.acnqsMod != 1.0)) {
        here.acnqsMod = model.acnqsMod;
        /* msg */
    }

    if (!truth(here.saGiven)) {
        here.sa = 0.0;
    }
    if (!truth(here.sbGiven)) {
        here.sb = 0.0;
    }
    if (!truth(here.sdGiven)) {
        here.sd = 2.0 * model.dmcg;
    }

    if (!truth(here.scaGiven)) {
        here.sca = 0.0;
    }
    if (!truth(here.scbGiven)) {
        here.scb = 0.0;
    }
    if (!truth(here.sccGiven)) {
        here.scc = 0.0;
    }
    if (!truth(here.scGiven)) {
        here.sc = 0.0;
    }
}
