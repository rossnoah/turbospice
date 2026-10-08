//! BSIMSOI 3.2 small-signal load (`b3soiacld.c`).
//!
//! Translated from the Berkeley BSIMSOI 3.2 reference source
//! (`b3soiacld.c`, release 02/24/04; Copyright 1990 Regents of the
//! University of California, all rights reserved). See the module
//! documentation of [`super`] for the terms of use. Debug nodes are not
//! included; LTspice's instance multiplier scales every stamp.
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

use num_complex::Complex64;

use super::H;
use super::defs::{Inst, Model, SizeDep};
use crate::devices::bsim_common::*;

/// Stamp the small-signal admittances of one instance at `omega`.
pub fn ac_load(
    model: &Model,
    pParam: &SizeDep,
    here: &Inst,
    h: &H,
    mult: f64,
    st0: &[f64],
    omega: f64,
    gmin: f64,
    mat: &mut [Complex64],
) {
    let mut selfheat: f64 = 0.0;
    let mut xcggb: f64 = 0.0;
    let mut xcgdb: f64 = 0.0;
    let mut xcgsb: f64 = 0.0;
    let mut xcgeb: f64 = 0.0;
    let mut xcgT: f64 = 0.0;
    let mut xcdgb: f64 = 0.0;
    let mut xcddb: f64 = 0.0;
    let mut xcdsb: f64 = 0.0;
    let mut xcdeb: f64 = 0.0;
    let mut xcdT: f64 = 0.0;
    let mut xcsgb: f64 = 0.0;
    let mut xcsdb: f64 = 0.0;
    let mut xcssb: f64 = 0.0;
    let mut xcseb: f64 = 0.0;
    let mut xcsT: f64 = 0.0;
    let mut xcbgb: f64 = 0.0;
    let mut xcbdb: f64 = 0.0;
    let mut xcbsb: f64 = 0.0;
    let mut xcbeb: f64 = 0.0;
    let mut xcbT: f64 = 0.0;
    let mut xcegb: f64 = 0.0;
    let mut xceeb: f64 = 0.0;
    let mut xceT: f64 = 0.0;
    let mut gdpr: f64 = 0.0;
    let mut gspr: f64 = 0.0;
    let mut gds: f64 = 0.0;
    let mut cggb: f64 = 0.0;
    let mut cgdb: f64 = 0.0;
    let mut cgsb: f64 = 0.0;
    let mut cgT: f64 = 0.0;
    let mut cdgb: f64 = 0.0;
    let mut cddb: f64 = 0.0;
    let mut cdsb: f64 = 0.0;
    let mut cdeb: f64 = 0.0;
    let mut cdT: f64 = 0.0;
    let mut cbgb: f64 = 0.0;
    let mut cbdb: f64 = 0.0;
    let mut cbsb: f64 = 0.0;
    let mut cbeb: f64 = 0.0;
    let mut cbT: f64 = 0.0;
    let mut ceeb: f64 = 0.0;
    let mut ceT: f64 = 0.0;
    let mut GSoverlapCap: f64 = 0.0;
    let mut GDoverlapCap: f64 = 0.0;
    let mut GEoverlapCap: f64 = 0.0;
    let mut FwdSum: f64 = 0.0;
    let mut RevSum: f64 = 0.0;
    let mut Gm: f64 = 0.0;
    let mut Gmbs: f64 = 0.0;
    let mut GmT: f64 = 0.0;
    let mut dxpart: f64 = 0.0;
    let mut sxpart: f64 = 0.0;
    let mut gbbg: f64 = 0.0;
    let mut gbbdp: f64 = 0.0;
    let mut gbbb: f64 = 0.0;
    let mut gbbp: f64 = 0.0;
    let mut gbbsp: f64 = 0.0;
    let mut gbbT: f64 = 0.0;
    let mut gddpg: f64 = 0.0;
    let mut gddpdp: f64 = 0.0;
    let mut gddpsp: f64 = 0.0;
    let mut gddpb: f64 = 0.0;
    let mut gddpT: f64 = 0.0;
    let mut gsspg: f64 = 0.0;
    let mut gsspdp: f64 = 0.0;
    let mut gsspsp: f64 = 0.0;
    let mut gsspb: f64 = 0.0;
    let mut gsspT: f64 = 0.0;
    let mut gppb: f64 = 0.0;
    let mut gppp: f64 = 0.0;
    let mut xcTt: f64 = 0.0;
    let mut cTt: f64 = 0.0;
    let mut gcTt: f64 = 0.0;
    let mut gTtt: f64 = 0.0;
    let mut gTtg: f64 = 0.0;
    let mut gTtb: f64 = 0.0;
    let mut gTtdp: f64 = 0.0;
    let mut gTtsp: f64 = 0.0;
    let mut EDextrinsicCap: f64 = 0.0;
    let mut ESextrinsicCap: f64 = 0.0;
    let mut xcedb: f64 = 0.0;
    let mut xcesb: f64 = 0.0;
    let mut Gme: f64 = 0.0;
    let mut gddpe: f64 = 0.0;
    let mut gsspe: f64 = 0.0;
    let mut gbbe: f64 = 0.0;
    let mut gTte: f64 = 0.0;
    let mut T0: f64 = 0.0;
    let mut gcrgd: f64 = 0.0;
    let mut gcrgg: f64 = 0.0;
    let mut gcrgs: f64 = 0.0;
    let mut gcrgb: f64 = 0.0;
    let mut gcrg: f64 = 0.0;
    let mut xcgmgmb: f64 = 0.0;
    let mut xcgmdb: f64 = 0.0;
    let mut xcgmsb: f64 = 0.0;
    let mut xcgmeb: f64 = 0.0;
    let mut xcdgmb: f64 = 0.0;
    let mut xcsgmb: f64 = 0.0;
    let mut xcegmb: f64 = 0.0;
    let mut geltd: f64 = 0.0;
    let mut gcrgT: f64 = 0.0;
    let mut gigg: f64 = 0.0;
    let mut gigd: f64 = 0.0;
    let mut gigs: f64 = 0.0;
    let mut gigb: f64 = 0.0;
    let mut gige: f64 = 0.0;
    let mut gigT: f64 = 0.0;
    let mut gIstotg: f64 = 0.0;
    let mut gIstotd: f64 = 0.0;
    let mut gIstotb: f64 = 0.0;
    let mut gIstots: f64 = 0.0;
    let mut gIdtotg: f64 = 0.0;
    let mut gIdtotd: f64 = 0.0;
    let mut gIdtotb: f64 = 0.0;
    let mut gIdtots: f64 = 0.0;
    let mut gIgtotg: f64 = 0.0;
    let mut gIgtotd: f64 = 0.0;
    let mut gIgtotb: f64 = 0.0;
    let mut gIgtots: f64 = 0.0;
    selfheat = if model.shMod == 1.0 && here.rth0 != 0.0 {
        1.0
    } else {
        0.0
    };
    if here.mode >= 0.0 {
        Gm = here.gm;
        Gmbs = here.gmbs;

        // v3.0
        Gme = here.gme;

        GmT = model.r#type * here.gmT;
        FwdSum = Gm + Gmbs + Gme;
        // v3.0
        RevSum = 0.0;

        cbgb = here.cbgb;
        cbsb = here.cbsb;
        cbdb = here.cbdb;
        cbeb = here.cbeb;
        cbT = model.r#type * here.cbT;

        ceeb = here.ceeb;
        ceT = model.r#type * here.ceT;

        cggb = here.cggb;
        cgsb = here.cgsb;
        cgdb = here.cgdb;
        cgT = model.r#type * here.cgT;

        cdgb = here.cdgb;
        cdsb = here.cdsb;
        cddb = here.cddb;
        cdeb = here.cdeb;
        cdT = model.r#type * here.cdT;

        cTt = pParam.cth;

        // v3.1 bug fix
        gigg = here.gigg;
        gigb = here.gigb;
        gige = here.gige;
        gigs = here.gigs;
        gigd = here.gigd;
        gigT = model.r#type * here.gigT;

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

        // v3.1.1 bug fix
        if truth(model.igcMod) {
            gIstotg = here.gIgsg + here.gIgcsg;
            gIstotd = here.gIgcsd;
            gIstots = here.gIgss + here.gIgcss;
            gIstotb = here.gIgcsb;

            gIdtotg = here.gIgdg + here.gIgcdg;
            gIdtotd = here.gIgdd + here.gIgcdd;
            gIdtots = here.gIgcds;
            gIdtotb = here.gIgcdb;

            gIgtotg = gIstotg + gIdtotg;
            gIgtotd = gIstotd + gIdtotd;
            gIgtots = gIstots + gIdtots;
            gIgtotb = gIstotb + gIdtotb;
        } else {
            gIstotb = 0.0;
            gIstots = gIstotb;
            gIstotd = gIstots;
            gIstotg = gIstotd;
            gIdtotb = 0.0;
            gIdtots = gIdtotb;
            gIdtotd = gIdtots;
            gIdtotg = gIdtotd;
            gIgtotb = 0.0;
            gIgtots = gIgtotb;
            gIgtotd = gIgtots;
            gIgtotg = gIgtotd;
        }

        sxpart = 0.6;
        dxpart = 0.4;

        // v3.1 wanh added for RF
        if here.rgateMod == 2.0 {
            T0 = st0[here.vges] - st0[here.vgs];
        } else if here.rgateMod == 3.0 {
            T0 = st0[here.vgms] - st0[here.vgs];
        }
        if here.rgateMod > 1.0 {
            gcrgd = here.gcrgd * T0;
            gcrgg = here.gcrgg * T0;
            gcrgs = here.gcrgs * T0;
            gcrgb = here.gcrgb * T0;
            gcrgg -= here.gcrg;
            gcrg = here.gcrg;
        } else {
            gcrgb = 0.0;
            gcrgs = gcrgb;
            gcrgg = gcrgs;
            gcrgd = gcrgg;
            gcrg = gcrgd;
        }
        // v3.1 wanh added for RF end
    } else {
        Gm = -here.gm;
        Gmbs = -here.gmbs;

        // v3.0
        Gme = -here.gme;

        GmT = -model.r#type * here.gmT;
        FwdSum = 0.0;
        RevSum = -Gm - Gmbs - Gme;
        // v3.0

        cdgb = -(here.cdgb + here.cggb + here.cbgb);
        cdsb = -(here.cddb + here.cgdb + here.cbdb);
        cddb = -(here.cdsb + here.cgsb + here.cbsb);
        cdeb = -(here.cdeb + here.cbeb + here.ceeb);
        cdT = -model.r#type * (here.cgT + here.cbT + here.cdT + here.ceT);

        ceeb = here.ceeb;
        ceT = model.r#type * here.ceT;

        cggb = here.cggb;
        cgsb = here.cgdb;
        cgdb = here.cgsb;
        cgT = model.r#type * here.cgT;

        cbgb = here.cbgb;
        cbsb = here.cbdb;
        cbdb = here.cbsb;
        cbeb = here.cbeb;
        cbT = model.r#type * here.cbT;

        cTt = pParam.cth;

        // v3.1 bug fix
        gigg = here.gigg;
        gigb = here.gigb;
        gige = here.gige;
        gigs = here.gigd;
        // v3.1.1 bug fix
        gigd = here.gigs;
        // v3.1.1 bug fix
        gigT = model.r#type * here.gigT;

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

        // v3.1.1 bug fix
        if truth(model.igcMod) {
            gIstotg = here.gIgsg + here.gIgcdg;
            gIstotd = here.gIgcds;
            gIstots = here.gIgss + here.gIgcdd;
            gIstotb = here.gIgcdb;

            gIdtotg = here.gIgdg + here.gIgcsg;
            gIdtotd = here.gIgdd + here.gIgcss;
            gIdtots = here.gIgcsd;
            gIdtotb = here.gIgcsb;

            gIgtotg = gIstotg + gIdtotg;
            gIgtotd = gIstotd + gIdtotd;
            gIgtots = gIstots + gIdtots;
            gIgtotb = gIstotb + gIdtotb;
        } else {
            gIstotb = 0.0;
            gIstots = gIstotb;
            gIstotd = gIstots;
            gIstotg = gIstotd;
            gIdtotb = 0.0;
            gIdtots = gIdtotb;
            gIdtotd = gIdtots;
            gIdtotg = gIdtotd;
            gIgtotb = 0.0;
            gIgtots = gIgtotb;
            gIgtotd = gIgtots;
            gIgtotg = gIgtotd;
        }

        sxpart = 0.4;
        dxpart = 0.6;

        // v3.1 wanh added for RF
        if here.rgateMod == 2.0 {
            T0 = st0[here.vges] - st0[here.vgs];
        } else if here.rgateMod == 3.0 {
            T0 = st0[here.vgms] - st0[here.vgs];
        }
        if here.rgateMod > 1.0 {
            gcrgd = here.gcrgs * T0;
            gcrgg = here.gcrgg * T0;
            gcrgs = here.gcrgd * T0;
            gcrgb = here.gcrgb * T0;
            gcrgg -= here.gcrg;
            gcrg = here.gcrg;
        } else {
            gcrgb = 0.0;
            gcrgs = gcrgb;
            gcrgg = gcrgs;
            gcrgd = gcrgg;
            gcrg = gcrgd;
        }

        // v3.1 wanh added for RF end
    }

    gdpr = here.drainConductance;
    gspr = here.sourceConductance;
    gds = here.gds;

    GSoverlapCap = here.cgso;
    GDoverlapCap = here.cgdo;
    GEoverlapCap = pParam.cgeo;

    EDextrinsicCap = here.gcde;
    ESextrinsicCap = here.gcse;

    // v3.1 wanh added for RF
    if here.rgateMod == 3.0 {
        xcgmgmb = (GDoverlapCap + GSoverlapCap + GEoverlapCap) * omega;
        xcgmdb = -GDoverlapCap * omega;
        xcgmsb = -GSoverlapCap * omega;
        xcgmeb = -GEoverlapCap * omega;

        xcdgmb = xcgmdb;
        xcsgmb = xcgmsb;
        xcegmb = xcgmeb;

        xcedb = -EDextrinsicCap * omega;
        xcdeb = (cdeb - EDextrinsicCap) * omega;
        xcddb = (cddb + GDoverlapCap + EDextrinsicCap) * omega;
        xceeb = (ceeb + GEoverlapCap + EDextrinsicCap + ESextrinsicCap) * omega;
        xcesb = -ESextrinsicCap * omega;
        xcssb = (GSoverlapCap + ESextrinsicCap - (cgsb + cbsb + cdsb)) * omega;

        xcseb = -(cbeb + cdeb + ceeb + ESextrinsicCap) * omega;

        xcegb = 0.0;
        // v3.1 wanh change for RF
        xceT = ceT * omega;
        xcggb = here.cggb * omega;
        xcgdb = cgdb * omega;
        xcgsb = cgsb * omega;
        xcgeb = 0.0;
        xcgT = cgT * omega;

        xcdgb = cdgb * omega;
        xcdsb = cdsb * omega;
        xcdT = cdT * omega;

        xcsgb = -(cggb + cbgb + cdgb) * omega;
        xcsdb = -(cgdb + cbdb + cddb) * omega;
        xcsT = -(cgT + cbT + cdT + ceT) * omega;

        xcbgb = cbgb * omega;
        xcbdb = cbdb * omega;
        xcbsb = cbsb * omega;
        xcbeb = cbeb * omega;
        xcbT = cbT * omega;

        xcTt = cTt * omega;
    } else {
        xcedb = -EDextrinsicCap * omega;
        xcdeb = (cdeb - EDextrinsicCap) * omega;
        xcddb = (cddb + GDoverlapCap + EDextrinsicCap) * omega;
        xceeb = (ceeb + GEoverlapCap + EDextrinsicCap + ESextrinsicCap) * omega;
        xcesb = -ESextrinsicCap * omega;
        xcssb = (GSoverlapCap + ESextrinsicCap - (cgsb + cbsb + cdsb)) * omega;

        xcseb = -(cbeb + cdeb + ceeb + ESextrinsicCap) * omega;

        xcegb = (-GEoverlapCap) * omega;
        xceT = ceT * omega;
        xcggb = (cggb + GDoverlapCap + GSoverlapCap + GEoverlapCap) * omega;
        xcgdb = (cgdb - GDoverlapCap) * omega;
        xcgsb = (cgsb - GSoverlapCap) * omega;
        xcgeb = (-GEoverlapCap) * omega;
        xcgT = cgT * omega;

        xcdgb = (cdgb - GDoverlapCap) * omega;
        xcdsb = cdsb * omega;
        xcdT = cdT * omega;

        xcsgb = -(cggb + cbgb + cdgb + GSoverlapCap) * omega;
        xcsdb = -(cgdb + cbdb + cddb) * omega;
        xcsT = -(cgT + cbT + cdT + ceT) * omega;

        xcbgb = cbgb * omega;
        xcbdb = cbdb * omega;
        xcbsb = cbsb * omega;
        xcbeb = cbeb * omega;
        xcbT = cbT * omega;

        xcTt = cTt * omega;
        // v3.1 wanh added
        xcegmb = 0.0;
        xcsgmb = xcegmb;
        xcdgmb = xcsgmb;
        xcgmeb = 0.0;
        xcgmsb = xcgmeb;
        xcgmdb = xcgmsb;
        xcgmgmb = xcgmdb;
        // v3.1 wanh added end
    }

    // v3.1 wanh added for RF
    geltd = here.grgeltd;
    if here.rgateMod == 1.0 {
        mat[h.GEgePtr] += mult * (geltd);
        mat[h.GgePtr] -= mult * (geltd);
        mat[h.GEgPtr] -= mult * (geltd);
        mat[h.GgPtr] += mult * (geltd + gigg + gIgtotg);
        // v3.1.1 bug fix
        mat[h.GdpPtr] += mult * (gigd + gIgtotd);
        // v3.1.1 bug fix
        mat[h.GspPtr] += mult * (gigs + gIgtots);
        // v3.1.1 bug fix
        if here.soiMod != 2.0 {
            mat[h.GbPtr] -= mult * (-gigb - gIgtotb);
        }
        // v3.1.1 bug fix
    } else if here.rgateMod == 2.0 {
        mat[h.GEgePtr] += mult * (gcrg);
        mat[h.GEgPtr] += mult * (gcrgg);
        mat[h.GEdpPtr] += mult * (gcrgd);
        mat[h.GEspPtr] += mult * (gcrgs);
        if here.soiMod != 2.0 {
            mat[h.GEbPtr] += mult * (gcrgb);
        }

        mat[h.GgePtr] -= mult * (gcrg);
        mat[h.GgPtr] -= mult * (gcrgg - gigg - gIgtotg);
        // v3.1.1 bug fix
        mat[h.GdpPtr] -= mult * (gcrgd - gigd - gIgtotd);
        // v3.1.1 bug fix
        mat[h.GspPtr] -= mult * (gcrgs - gigs - gIgtots);
        // v3.1.1 bug fix
        if here.soiMod != 2.0 {
            mat[h.GbPtr] -= mult * (gcrgb - gigb - gIgtotb);
        }
        // v3.1.1 bug fix
    } else if here.rgateMod == 3.0 {
        mat[h.GEgePtr] += mult * (geltd);
        mat[h.GEgmPtr] -= mult * (geltd);
        mat[h.GMgePtr] -= mult * (geltd);
        mat[h.GMgmPtr] += mult * (geltd + gcrg);
        mat[h.GMgmPtr] += Complex64::new(0.0, mult * (xcgmgmb));
        mat[h.GMdpPtr] += mult * (gcrgd);
        mat[h.GMdpPtr] += Complex64::new(0.0, mult * (xcgmdb));
        mat[h.GMgPtr] += mult * (gcrgg);
        mat[h.GMspPtr] += mult * (gcrgs);
        mat[h.GMspPtr] += Complex64::new(0.0, mult * (xcgmsb));
        if here.soiMod != 2.0 {
            mat[h.GMbPtr] += mult * (gcrgb);
        }
        mat[h.GMePtr] += Complex64::new(0.0, mult * (xcgmeb));
        mat[h.DPgmPtr] += Complex64::new(0.0, mult * (xcdgmb));
        mat[h.GgmPtr] -= mult * (gcrg);
        mat[h.SPgmPtr] += Complex64::new(0.0, mult * (xcsgmb));
        mat[h.EgmPtr] += Complex64::new(0.0, mult * (xcegmb));
        mat[h.GgPtr] -= mult * (gcrgg - gigg - gIgtotg);
        // v3.1.1 bug fix
        mat[h.GdpPtr] -= mult * (gcrgd - gigd - gIgtotd);
        // v3.1.1 bug fix
        mat[h.GspPtr] -= mult * (gcrgs - gigs - gIgtots);
        // v3.1.1 bug fix
        if here.soiMod != 2.0 {
            mat[h.GbPtr] -= mult * (gcrgb - gigb - gIgtotb);
        }
        // v3.1.1 bug fix
    } else {
        mat[h.GgPtr] += mult * (gigg + gIgtotg);
        // v3.1.1 bug fix
        mat[h.GdpPtr] += mult * (gigd + gIgtotd);
        // v3.1.1 bug fix
        mat[h.GspPtr] += mult * (gigs + gIgtots);
        // v3.1.1 bug fix
        if here.soiMod != 2.0 {
            mat[h.GbPtr] += mult * (gigb + gIgtotb);
        }
        // v3.1.1 bug fix
    }
    // v3.1 wanh added for RF end

    mat[h.EdpPtr] += Complex64::new(0.0, mult * (xcedb));
    mat[h.EspPtr] += Complex64::new(0.0, mult * (xcesb));
    mat[h.DPePtr] += Complex64::new(0.0, mult * (xcdeb));
    mat[h.SPePtr] += Complex64::new(0.0, mult * (xcseb));
    mat[h.EgPtr] += Complex64::new(0.0, mult * (xcegb));
    mat[h.GePtr] += Complex64::new(0.0, mult * (xcgeb));

    mat[h.EePtr] += Complex64::new(0.0, mult * (xceeb));

    mat[h.GgPtr] += Complex64::new(0.0, mult * (xcggb));
    mat[h.GdpPtr] += Complex64::new(0.0, mult * (xcgdb));
    mat[h.GspPtr] += Complex64::new(0.0, mult * (xcgsb));

    mat[h.DPgPtr] += Complex64::new(0.0, mult * (xcdgb));
    mat[h.DPdpPtr] += Complex64::new(0.0, mult * (xcddb));
    mat[h.DPspPtr] += Complex64::new(0.0, mult * (xcdsb));

    mat[h.SPgPtr] += Complex64::new(0.0, mult * (xcsgb));
    mat[h.SPdpPtr] += Complex64::new(0.0, mult * (xcsdb));
    mat[h.SPspPtr] += Complex64::new(0.0, mult * (xcssb));

    // v3.1
    if here.soiMod != 2.0 {
        mat[h.BePtr] += Complex64::new(0.0, mult * (xcbeb));
        mat[h.BgPtr] += Complex64::new(0.0, mult * (xcbgb));
        mat[h.BdpPtr] += Complex64::new(0.0, mult * (xcbdb));
        mat[h.BspPtr] += Complex64::new(0.0, mult * (xcbsb));

        mat[h.EbPtr] -= Complex64::new(0.0, mult * (xcegb + xceeb + xcedb + xcesb));
        mat[h.GbPtr] -= Complex64::new(0.0, mult * (xcggb + xcgdb + xcgsb + xcgeb));
        // *(here->B3SOIDPbPtr +1) -= xcdgb + xcddb + xcdsb + xcdeb;

        mat[h.DPbPtr] -= Complex64::new(0.0, mult * (xcdgb + xcddb + xcdsb + xcdeb + xcdgmb));
        // v3.2 bug fix
        // *(here->B3SOISPbPtr +1) -= xcsgb + xcsdb + xcssb + xcseb;

        mat[h.SPbPtr] -= Complex64::new(0.0, mult * (xcsgb + xcsdb + xcssb + xcseb + xcsgmb));
        // v3.2 bug fix
        mat[h.BbPtr] -= Complex64::new(0.0, mult * (xcbgb + xcbdb + xcbsb + xcbeb));
    }
    // v3.1

    if truth(selfheat) {
        mat[h.TemptempPtr] += Complex64::new(0.0, mult * (xcTt));
        mat[h.DPtempPtr] += Complex64::new(0.0, mult * (xcdT));
        mat[h.SPtempPtr] += Complex64::new(0.0, mult * (xcsT));
        mat[h.BtempPtr] += Complex64::new(0.0, mult * (xcbT));
        mat[h.EtempPtr] += Complex64::new(0.0, mult * (xceT));
        mat[h.GtempPtr] += Complex64::new(0.0, mult * (xcgT));
    }
    // v3.0
    if here.soiMod != 0.0 {
        mat[h.DPePtr] += mult * (Gme + gddpe);
        mat[h.SPePtr] += mult * (gsspe - Gme);

        if here.soiMod != 2.0 {
            mat[h.GePtr] += mult * (gige);
            mat[h.BePtr] -= mult * (gige);
        }
    }

    mat[h.EePtr] += mult * (0.0);

    mat[h.DPgPtr] += mult * (Gm + gddpg - gIdtotg);
    // v3.1.1 bug fix
    mat[h.DPdpPtr] += mult * (gdpr + gds + gddpdp + RevSum - gIdtotd);
    // v3.1.1 bug fix
    mat[h.DPspPtr] -= mult * (gds + FwdSum - gddpsp + gIdtots);
    // v3.1.1 bug fix
    mat[h.DPdPtr] -= mult * (gdpr);

    mat[h.SPgPtr] -= mult * (Gm - gsspg + gIstotg);
    // v3.1.1 bug fix
    mat[h.SPdpPtr] -= mult * (gds + RevSum - gsspdp + gIstotd);
    // v3.1.1 bug fix
    mat[h.SPspPtr] += mult * (gspr + gds + FwdSum + gsspsp - gIstots);
    // v3.1.1 bug fix
    mat[h.SPsPtr] -= mult * (gspr);

    // v3.1
    if here.soiMod != 2.0 {
        mat[h.BePtr] += mult * (gbbe);
        // v3.0
        mat[h.BgPtr] += mult * (gbbg - gigg);
        // v3.1 bug fix
        mat[h.BdpPtr] += mult * (gbbdp - gigd);
        // v3.1 bug fix
        mat[h.BspPtr] += mult * (gbbsp - gigs);
        // v3.1 bug fix
        mat[h.BbPtr] += mult * (gbbb - gigb);
        // v3.1 bug fix
        mat[h.SPbPtr] -= mult * (Gmbs - gsspb + gIstotb);
        // v3.1.1 bug fix
        mat[h.DPbPtr] -= mult * ((-gddpb - Gmbs) + gIdtotb);
        // v3.1.1 bug fix
    }
    // v3.1

    if truth(selfheat) {
        mat[h.DPtempPtr] += mult * (GmT + gddpT);
        mat[h.SPtempPtr] += mult * (-GmT + gsspT);
        mat[h.BtempPtr] += mult * (gbbT - gigT);
        // v3.1 bug fix
        mat[h.GtempPtr] += mult * (gigT);
        // v3.1 bug fix
        mat[h.TemptempPtr] += mult * (gTtt + 1.0 / pParam.rth);
        mat[h.TempgPtr] += mult * (gTtg);
        mat[h.TempbPtr] += mult * (gTtb);
        mat[h.TempdpPtr] += mult * (gTtdp);
        mat[h.TempspPtr] += mult * (gTtsp);

        // v3.0
        if here.soiMod != 0.0 {
            mat[h.TempePtr] += mult * (gTte);
        }
    }

    mat[h.DdPtr] += mult * (gdpr);
    mat[h.DdpPtr] -= mult * (gdpr);
    mat[h.SsPtr] += mult * (gspr);
    mat[h.SspPtr] -= mult * (gspr);

    if here.bodyMod == 1.0 {
        mat[h.BpPtr] -= mult * (gppp);
        mat[h.PbPtr] += mult * (gppb);
        mat[h.PpPtr] += mult * (gppp);
    }
}
