//! BSIM4.6.1 small-signal stamps (`b4acld.c`).
//!
//! Translated from the Berkeley BSIM4.6.1 reference source
//! (third_party/bsim/bsim4.6.1/b4acld.c, Copyright 2006 Regents of the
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

use super::defs::{Inst, Model, SizeDep};
use super::*;
use crate::devices::bsim_common::*;

/// Small-signal admittance of one instance at `omega`: real and imaginary
/// parts per matrix entry (indexed by the `*Ptr` constants).
pub fn acload(
    model: &Model,
    pParam: &SizeDep,
    here: &Inst,
    st0: &[f64],
    omega: f64,
    yr: &mut [f64; NPTR],
    yi: &mut [f64; NPTR],
) {
    let mut gjbd: f64 = 0.0;
    let mut gjbs: f64 = 0.0;
    let mut geltd: f64 = 0.0;
    let mut gcrg: f64 = 0.0;
    let mut gcrgg: f64 = 0.0;
    let mut gcrgd: f64 = 0.0;
    let mut gcrgs: f64 = 0.0;
    let mut gcrgb: f64 = 0.0;
    let mut xcbgb: f64 = 0.0;
    let mut xcbdb: f64 = 0.0;
    let mut xcbsb: f64 = 0.0;
    let mut xcbbb: f64 = 0.0;
    let mut xcggbr: f64 = 0.0;
    let mut xcgdbr: f64 = 0.0;
    let mut xcgsbr: f64 = 0.0;
    let mut xcgbbr: f64 = 0.0;
    let mut xcggbi: f64 = 0.0;
    let mut xcgdbi: f64 = 0.0;
    let mut xcgsbi: f64 = 0.0;
    let mut xcgbbi: f64 = 0.0;
    let mut Cggr: f64 = 0.0;
    let mut Cgdr: f64 = 0.0;
    let mut Cgsr: f64 = 0.0;
    let mut Cgbr: f64 = 0.0;
    let mut Cggi: f64 = 0.0;
    let mut Cgdi: f64 = 0.0;
    let mut Cgsi: f64 = 0.0;
    let mut Cgbi: f64 = 0.0;
    let mut xcddbr: f64 = 0.0;
    let mut xcdgbr: f64 = 0.0;
    let mut xcdsbr: f64 = 0.0;
    let mut xcdbbr: f64 = 0.0;
    let mut xcsdbr: f64 = 0.0;
    let mut xcsgbr: f64 = 0.0;
    let mut xcssbr: f64 = 0.0;
    let mut xcsbbr: f64 = 0.0;
    let mut xcddbi: f64 = 0.0;
    let mut xcdgbi: f64 = 0.0;
    let mut xcdsbi: f64 = 0.0;
    let mut xcdbbi: f64 = 0.0;
    let mut xcsdbi: f64 = 0.0;
    let mut xcsgbi: f64 = 0.0;
    let mut xcssbi: f64 = 0.0;
    let mut xcsbbi: f64 = 0.0;
    let mut xcdbdb: f64 = 0.0;
    let mut xcsbsb: f64 = 0.0;
    let mut xcgmgmb: f64 = 0.0;
    let mut xcgmdb: f64 = 0.0;
    let mut xcgmsb: f64 = 0.0;
    let mut xcdgmb: f64 = 0.0;
    let mut xcsgmb: f64 = 0.0;
    let mut xcgmbb: f64 = 0.0;
    let mut xcbgmb: f64 = 0.0;
    let mut capbd: f64 = 0.0;
    let mut capbs: f64 = 0.0;
    let mut gstot: f64 = 0.0;
    let mut gstotd: f64 = 0.0;
    let mut gstotg: f64 = 0.0;
    let mut gstots: f64 = 0.0;
    let mut gstotb: f64 = 0.0;
    let mut gspr: f64 = 0.0;
    let mut gdtot: f64 = 0.0;
    let mut gdtotd: f64 = 0.0;
    let mut gdtotg: f64 = 0.0;
    let mut gdtots: f64 = 0.0;
    let mut gdtotb: f64 = 0.0;
    let mut gdpr: f64 = 0.0;
    let mut gIstotg: f64 = 0.0;
    let mut gIstotd: f64 = 0.0;
    let mut gIstots: f64 = 0.0;
    let mut gIstotb: f64 = 0.0;
    let mut gIdtotg: f64 = 0.0;
    let mut gIdtotd: f64 = 0.0;
    let mut gIdtots: f64 = 0.0;
    let mut gIdtotb: f64 = 0.0;
    let mut gIbtotg: f64 = 0.0;
    let mut gIbtotd: f64 = 0.0;
    let mut gIbtots: f64 = 0.0;
    let mut gIbtotb: f64 = 0.0;
    let mut gIgtotg: f64 = 0.0;
    let mut gIgtotd: f64 = 0.0;
    let mut gIgtots: f64 = 0.0;
    let mut gIgtotb: f64 = 0.0;
    let mut cgso: f64 = 0.0;
    let mut cgdo: f64 = 0.0;
    let mut cgbo: f64 = 0.0;
    let mut gbspsp: f64 = 0.0;
    let mut gbbdp: f64 = 0.0;
    let mut gbbsp: f64 = 0.0;
    let mut gbspg: f64 = 0.0;
    let mut gbspb: f64 = 0.0;
    let mut gbspdp: f64 = 0.0;
    let mut gbdpdp: f64 = 0.0;
    let mut gbdpg: f64 = 0.0;
    let mut gbdpb: f64 = 0.0;
    let mut gbdpsp: f64 = 0.0;
    let mut T0: f64 = 0.0;
    let mut T1: f64 = 0.0;
    let mut T2: f64 = 0.0;
    let mut T3: f64 = 0.0;
    let mut T4: f64 = 0.0;
    let mut T5: f64 = 0.0;
    let mut T6: f64 = 0.0;
    let mut T7: f64 = 0.0;
    let mut T8: f64 = 0.0;
    let mut T9: f64 = 0.0;
    let mut T10: f64 = 0.0;
    let mut T11: f64 = 0.0;
    let mut Csg: f64 = 0.0;
    let mut Csd: f64 = 0.0;
    let mut Css: f64 = 0.0;
    let mut Csb: f64 = 0.0;
    let mut Cdgr: f64 = 0.0;
    let mut Cddr: f64 = 0.0;
    let mut Cdsr: f64 = 0.0;
    let mut Cdbr: f64 = 0.0;
    let mut Csgr: f64 = 0.0;
    let mut Csdr: f64 = 0.0;
    let mut Cssr: f64 = 0.0;
    let mut Csbr: f64 = 0.0;
    let mut Cdgi: f64 = 0.0;
    let mut Cddi: f64 = 0.0;
    let mut Cdsi: f64 = 0.0;
    let mut Cdbi: f64 = 0.0;
    let mut Csgi: f64 = 0.0;
    let mut Csdi: f64 = 0.0;
    let mut Cssi: f64 = 0.0;
    let mut Csbi: f64 = 0.0;
    let mut gmr: f64 = 0.0;
    let mut gmi: f64 = 0.0;
    let mut gmbsr: f64 = 0.0;
    let mut gmbsi: f64 = 0.0;
    let mut gdsr: f64 = 0.0;
    let mut gdsi: f64 = 0.0;
    let mut FwdSumr: f64 = 0.0;
    let mut RevSumr: f64 = 0.0;
    let mut Gmr: f64 = 0.0;
    let mut Gmbsr: f64 = 0.0;
    let mut Gdsr: f64 = 0.0;
    let mut FwdSumi: f64 = 0.0;
    let mut RevSumi: f64 = 0.0;
    let mut Gmi: f64 = 0.0;
    let mut Gmbsi: f64 = 0.0;
    let mut Gdsi: f64 = 0.0;
    let mut ggidld: f64 = 0.0;
    let mut ggidlg: f64 = 0.0;
    let mut ggidlb: f64 = 0.0;
    let mut ggisld: f64 = 0.0;
    let mut ggislg: f64 = 0.0;
    let mut ggislb: f64 = 0.0;
    let mut ggisls: f64 = 0.0;

    let ScalingFactor = 1.0e-9;
    capbd = here.capbd;
    capbs = here.capbs;
    cgso = here.cgso;
    cgdo = here.cgdo;
    cgbo = pParam.cgbo;

    Csd = -(here.cddb + here.cgdb + here.cbdb);
    Csg = -(here.cdgb + here.cggb + here.cbgb);
    Css = -(here.cdsb + here.cgsb + here.cbsb);

    if truth(here.acnqsMod) {
        T0 = omega * here.taunet;
        T1 = T0 * T0;
        T2 = 1.0 / (1.0 + T1);
        T3 = T0 * T2;

        gmr = here.gm * T2;
        gmbsr = here.gmbs * T2;
        gdsr = here.gds * T2;

        gmi = -here.gm * T3;
        gmbsi = -here.gmbs * T3;
        gdsi = -here.gds * T3;

        Cddr = here.cddb * T2;
        Cdgr = here.cdgb * T2;
        Cdsr = here.cdsb * T2;
        Cdbr = -(Cddr + Cdgr + Cdsr);

        Cddi = here.cddb * T3 * omega;
        Cdgi = here.cdgb * T3 * omega;
        Cdsi = here.cdsb * T3 * omega;
        Cdbi = -(Cddi + Cdgi + Cdsi);

        Csdr = Csd * T2;
        Csgr = Csg * T2;
        Cssr = Css * T2;
        Csbr = -(Csdr + Csgr + Cssr);

        Csdi = Csd * T3 * omega;
        Csgi = Csg * T3 * omega;
        Cssi = Css * T3 * omega;
        Csbi = -(Csdi + Csgi + Cssi);

        Cgdr = -(Cddr + Csdr + here.cbdb);
        Cggr = -(Cdgr + Csgr + here.cbgb);
        Cgsr = -(Cdsr + Cssr + here.cbsb);
        Cgbr = -(Cgdr + Cggr + Cgsr);

        Cgdi = -(Cddi + Csdi);
        Cggi = -(Cdgi + Csgi);
        Cgsi = -(Cdsi + Cssi);
        Cgbi = -(Cgdi + Cggi + Cgsi);
    } else {
        gmr = here.gm;
        gmbsr = here.gmbs;
        gdsr = here.gds;
        gdsi = 0.0;
        gmbsi = gdsi;
        gmi = gdsi;

        Cddr = here.cddb;
        Cdgr = here.cdgb;
        Cdsr = here.cdsb;
        Cdbr = -(Cddr + Cdgr + Cdsr);
        Cdbi = 0.0;
        Cdsi = Cdbi;
        Cdgi = Cdbi;
        Cddi = Cdbi;

        Csdr = Csd;
        Csgr = Csg;
        Cssr = Css;
        Csbr = -(Csdr + Csgr + Cssr);
        Csbi = 0.0;
        Cssi = Csbi;
        Csgi = Csbi;
        Csdi = Csbi;

        Cgdr = here.cgdb;
        Cggr = here.cggb;
        Cgsr = here.cgsb;
        Cgbr = -(Cgdr + Cggr + Cgsr);
        Cgbi = 0.0;
        Cgsi = Cgbi;
        Cggi = Cgbi;
        Cgdi = Cgbi;
    }

    if (here.mode >= 0.0) {
        Gmr = gmr;
        Gmbsr = gmbsr;
        FwdSumr = Gmr + Gmbsr;
        RevSumr = 0.0;
        Gmi = gmi;
        Gmbsi = gmbsi;
        FwdSumi = Gmi + Gmbsi;
        RevSumi = 0.0;

        gbbdp = -(here.gbds);
        gbbsp = here.gbds + here.gbgs + here.gbbs;
        gbdpg = here.gbgs;
        gbdpdp = here.gbds;
        gbdpb = here.gbbs;
        gbdpsp = -(gbdpg + gbdpdp + gbdpb);

        gbspdp = 0.0;
        gbspg = 0.0;
        gbspb = 0.0;
        gbspsp = 0.0;

        if truth(model.igcMod) {
            gIstotg = here.gIgsg + here.gIgcsg;
            gIstotd = here.gIgcsd;
            gIstots = here.gIgss + here.gIgcss;
            gIstotb = here.gIgcsb;

            gIdtotg = here.gIgdg + here.gIgcdg;
            gIdtotd = here.gIgdd + here.gIgcdd;
            gIdtots = here.gIgcds;
            gIdtotb = here.gIgcdb;
        } else {
            gIstotb = 0.0;
            gIstots = gIstotb;
            gIstotd = gIstotb;
            gIstotg = gIstotb;
            gIdtotb = 0.0;
            gIdtots = gIdtotb;
            gIdtotd = gIdtotb;
            gIdtotg = gIdtotb;
        }

        if truth(model.igbMod) {
            gIbtotg = here.gIgbg;
            gIbtotd = here.gIgbd;
            gIbtots = here.gIgbs;
            gIbtotb = here.gIgbb;
        } else {
            gIbtotb = 0.0;
            gIbtots = gIbtotb;
            gIbtotd = gIbtotb;
            gIbtotg = gIbtotb;
        }

        if ((model.igcMod != 0.0) || (model.igbMod != 0.0)) {
            gIgtotg = gIstotg + gIdtotg + gIbtotg;
            gIgtotd = gIstotd + gIdtotd + gIbtotd;
            gIgtots = gIstots + gIdtots + gIbtots;
            gIgtotb = gIstotb + gIdtotb + gIbtotb;
        } else {
            gIgtotb = 0.0;
            gIgtots = gIgtotb;
            gIgtotd = gIgtotb;
            gIgtotg = gIgtotb;
        }

        if (here.rgateMod == 2.0) {
            T0 = st0[here.vges] - st0[here.vgs];
        } else if (here.rgateMod == 3.0) {
            T0 = st0[here.vgms] - st0[here.vgs];
        }
        if (here.rgateMod > 1.0) {
            gcrgd = here.gcrgd * T0;
            gcrgg = here.gcrgg * T0;
            gcrgs = here.gcrgs * T0;
            gcrgb = here.gcrgb * T0;
            gcrgg -= here.gcrg;
            gcrg = here.gcrg;
        } else {
            gcrgb = 0.0;
            gcrgs = gcrgb;
            gcrgg = gcrgb;
            gcrgd = gcrgb;
            gcrg = gcrgb;
        }

        if (here.rgateMod == 3.0) {
            xcgmgmb = (cgdo + cgso + pParam.cgbo) * omega;
            xcgmdb = -cgdo * omega;
            xcgmsb = -cgso * omega;
            xcgmbb = -pParam.cgbo * omega;

            xcdgmb = xcgmdb;
            xcsgmb = xcgmsb;
            xcbgmb = xcgmbb;

            xcggbr = Cggr * omega;
            xcgdbr = Cgdr * omega;
            xcgsbr = Cgsr * omega;
            xcgbbr = -(xcggbr + xcgdbr + xcgsbr);

            xcdgbr = Cdgr * omega;
            xcsgbr = Csgr * omega;
            xcbgb = here.cbgb * omega;
        } else {
            xcggbr = (Cggr + cgdo + cgso + pParam.cgbo) * omega;
            xcgdbr = (Cgdr - cgdo) * omega;
            xcgsbr = (Cgsr - cgso) * omega;
            xcgbbr = -(xcggbr + xcgdbr + xcgsbr);

            xcdgbr = (Cdgr - cgdo) * omega;
            xcsgbr = (Csgr - cgso) * omega;
            xcbgb = (here.cbgb - pParam.cgbo) * omega;

            xcbgmb = 0.0;
            xcsgmb = xcbgmb;
            xcdgmb = xcbgmb;
        }
        xcddbr = (Cddr + here.capbd + cgdo) * omega;
        xcdsbr = Cdsr * omega;
        xcsdbr = Csdr * omega;
        xcssbr = (here.capbs + cgso + Cssr) * omega;

        if (!truth(here.rbodyMod)) {
            xcdbbr = -(xcdgbr + xcddbr + xcdsbr + xcdgmb);
            xcsbbr = -(xcsgbr + xcsdbr + xcssbr + xcsgmb);

            xcbdb = (here.cbdb - here.capbd) * omega;
            xcbsb = (here.cbsb - here.capbs) * omega;
            xcdbdb = 0.0;
        } else {
            xcdbbr = Cdbr * omega;
            xcsbbr = -(xcsgbr + xcsdbr + xcssbr + xcsgmb) + here.capbs * omega;

            xcbdb = here.cbdb * omega;
            xcbsb = here.cbsb * omega;

            xcdbdb = -here.capbd * omega;
            xcsbsb = -here.capbs * omega;
        }
        xcbbb = -(xcbdb + xcbgb + xcbsb + xcbgmb);

        xcdgbi = Cdgi;
        xcsgbi = Csgi;
        xcddbi = Cddi;
        xcdsbi = Cdsi;
        xcsdbi = Csdi;
        xcssbi = Cssi;
        xcdbbi = Cdbi;
        xcsbbi = Csbi;
        xcggbi = Cggi;
        xcgdbi = Cgdi;
        xcgsbi = Cgsi;
        xcgbbi = Cgbi;
    } else {
        Gmr = -gmr;
        Gmbsr = -gmbsr;
        FwdSumr = 0.0;
        RevSumr = -(Gmr + Gmbsr);
        Gmi = -gmi;
        Gmbsi = -gmbsi;
        FwdSumi = 0.0;
        RevSumi = -(Gmi + Gmbsi);

        gbbsp = -(here.gbds);
        gbbdp = here.gbds + here.gbgs + here.gbbs;

        gbdpg = 0.0;
        gbdpsp = 0.0;
        gbdpb = 0.0;
        gbdpdp = 0.0;

        gbspg = here.gbgs;
        gbspsp = here.gbds;
        gbspb = here.gbbs;
        gbspdp = -(gbspg + gbspsp + gbspb);

        if truth(model.igcMod) {
            gIstotg = here.gIgsg + here.gIgcdg;
            gIstotd = here.gIgcds;
            gIstots = here.gIgss + here.gIgcdd;
            gIstotb = here.gIgcdb;

            gIdtotg = here.gIgdg + here.gIgcsg;
            gIdtotd = here.gIgdd + here.gIgcss;
            gIdtots = here.gIgcsd;
            gIdtotb = here.gIgcsb;
        } else {
            gIstotb = 0.0;
            gIstots = gIstotb;
            gIstotd = gIstotb;
            gIstotg = gIstotb;
            gIdtotb = 0.0;
            gIdtots = gIdtotb;
            gIdtotd = gIdtotb;
            gIdtotg = gIdtotb;
        }

        if truth(model.igbMod) {
            gIbtotg = here.gIgbg;
            gIbtotd = here.gIgbs;
            gIbtots = here.gIgbd;
            gIbtotb = here.gIgbb;
        } else {
            gIbtotb = 0.0;
            gIbtots = gIbtotb;
            gIbtotd = gIbtotb;
            gIbtotg = gIbtotb;
        }

        if ((model.igcMod != 0.0) || (model.igbMod != 0.0)) {
            gIgtotg = gIstotg + gIdtotg + gIbtotg;
            gIgtotd = gIstotd + gIdtotd + gIbtotd;
            gIgtots = gIstots + gIdtots + gIbtots;
            gIgtotb = gIstotb + gIdtotb + gIbtotb;
        } else {
            gIgtotb = 0.0;
            gIgtots = gIgtotb;
            gIgtotd = gIgtotb;
            gIgtotg = gIgtotb;
        }

        if (here.rgateMod == 2.0) {
            T0 = st0[here.vges] - st0[here.vgs];
        } else if (here.rgateMod == 3.0) {
            T0 = st0[here.vgms] - st0[here.vgs];
        }
        if (here.rgateMod > 1.0) {
            gcrgd = here.gcrgs * T0;
            gcrgg = here.gcrgg * T0;
            gcrgs = here.gcrgd * T0;
            gcrgb = here.gcrgb * T0;
            gcrgg -= here.gcrg;
            gcrg = here.gcrg;
        } else {
            gcrgb = 0.0;
            gcrgs = gcrgb;
            gcrgg = gcrgb;
            gcrgd = gcrgb;
            gcrg = gcrgb;
        }

        if (here.rgateMod == 3.0) {
            xcgmgmb = (cgdo + cgso + pParam.cgbo) * omega;
            xcgmdb = -cgdo * omega;
            xcgmsb = -cgso * omega;
            xcgmbb = -pParam.cgbo * omega;

            xcdgmb = xcgmdb;
            xcsgmb = xcgmsb;
            xcbgmb = xcgmbb;

            xcggbr = Cggr * omega;
            xcgdbr = Cgsr * omega;
            xcgsbr = Cgdr * omega;
            xcgbbr = -(xcggbr + xcgdbr + xcgsbr);

            xcdgbr = Csgr * omega;
            xcsgbr = Cdgr * omega;
            xcbgb = here.cbgb * omega;
        } else {
            xcggbr = (Cggr + cgdo + cgso + pParam.cgbo) * omega;
            xcgdbr = (Cgsr - cgdo) * omega;
            xcgsbr = (Cgdr - cgso) * omega;
            xcgbbr = -(xcggbr + xcgdbr + xcgsbr);

            xcdgbr = (Csgr - cgdo) * omega;
            xcsgbr = (Cdgr - cgso) * omega;
            xcbgb = (here.cbgb - pParam.cgbo) * omega;

            xcbgmb = 0.0;
            xcsgmb = xcbgmb;
            xcdgmb = xcbgmb;
        }
        xcddbr = (here.capbd + cgdo + Cssr) * omega;
        xcdsbr = Csdr * omega;
        xcsdbr = Cdsr * omega;
        xcssbr = (Cddr + here.capbs + cgso) * omega;

        if (!truth(here.rbodyMod)) {
            xcdbbr = -(xcdgbr + xcddbr + xcdsbr + xcdgmb);
            xcsbbr = -(xcsgbr + xcsdbr + xcssbr + xcsgmb);

            xcbdb = (here.cbsb - here.capbd) * omega;
            xcbsb = (here.cbdb - here.capbs) * omega;
            xcdbdb = 0.0;
        } else {
            xcdbbr = -(xcdgbr + xcddbr + xcdsbr + xcdgmb) + here.capbd * omega;
            xcsbbr = Cdbr * omega;

            xcbdb = here.cbsb * omega;
            xcbsb = here.cbdb * omega;
            xcdbdb = -here.capbd * omega;
            xcsbsb = -here.capbs * omega;
        }
        xcbbb = -(xcbgb + xcbdb + xcbsb + xcbgmb);

        xcdgbi = Csgi;
        xcsgbi = Cdgi;
        xcddbi = Cssi;
        xcdsbi = Csdi;
        xcsdbi = Cdsi;
        xcssbi = Cddi;
        xcdbbi = Csbi;
        xcsbbi = Cdbi;
        xcggbi = Cggi;
        xcgdbi = Cgsi;
        xcgsbi = Cgdi;
        xcgbbi = Cgbi;
    }

    if (model.rdsMod == 1.0) {
        gstot = here.gstot;
        gstotd = here.gstotd;
        gstotg = here.gstotg;
        gstots = here.gstots - gstot;
        gstotb = here.gstotb;

        gdtot = here.gdtot;
        gdtotd = here.gdtotd - gdtot;
        gdtotg = here.gdtotg;
        gdtots = here.gdtots;
        gdtotb = here.gdtotb;
    } else {
        gstotb = 0.0;
        gstots = gstotb;
        gstotg = gstotb;
        gstotd = gstotb;
        gstot = gstotb;
        gdtotb = 0.0;
        gdtots = gdtotb;
        gdtotg = gdtotb;
        gdtotd = gdtotb;
        gdtot = gdtotb;
    }

    if (!truth(model.rdsMod)) {
        gdpr = here.drainConductance;
        gspr = here.sourceConductance;
    } else {
        gspr = 0.0;
        gdpr = gspr;
    }

    if (!truth(here.rbodyMod)) {
        gjbd = here.gbd;
        gjbs = here.gbs;
    } else {
        gjbs = 0.0;
        gjbd = gjbs;
    }

    geltd = here.grgeltd;

    if (here.rgateMod == 1.0) {
        yr[GEgePtr] += geltd;
        yr[GPgePtr] -= geltd;
        yr[GEgpPtr] -= geltd;

        yi[GPgpPtr] += xcggbr;
        yr[GPgpPtr] += geltd + xcggbi + gIgtotg;
        yi[GPdpPtr] += xcgdbr;
        yr[GPdpPtr] += xcgdbi + gIgtotd;
        yi[GPspPtr] += xcgsbr;
        yr[GPspPtr] += xcgsbi + gIgtots;
        yi[GPbpPtr] += xcgbbr;
        yr[GPbpPtr] += xcgbbi + gIgtotb;
    } else if (here.rgateMod == 2.0) {
        yr[GEgePtr] += gcrg;
        yr[GEgpPtr] += gcrgg;
        yr[GEdpPtr] += gcrgd;
        yr[GEspPtr] += gcrgs;
        yr[GEbpPtr] += gcrgb;

        yr[GPgePtr] -= gcrg;
        yi[GPgpPtr] += xcggbr;
        yr[GPgpPtr] -= gcrgg - xcggbi - gIgtotg;
        yi[GPdpPtr] += xcgdbr;
        yr[GPdpPtr] -= gcrgd - xcgdbi - gIgtotd;
        yi[GPspPtr] += xcgsbr;
        yr[GPspPtr] -= gcrgs - xcgsbi - gIgtots;
        yi[GPbpPtr] += xcgbbr;
        yr[GPbpPtr] -= gcrgb - xcgbbi - gIgtotb;
    } else if (here.rgateMod == 3.0) {
        yr[GEgePtr] += geltd;
        yr[GEgmPtr] -= geltd;
        yr[GMgePtr] -= geltd;
        yr[GMgmPtr] += geltd + gcrg;
        yi[GMgmPtr] += xcgmgmb;

        yr[GMdpPtr] += gcrgd;
        yi[GMdpPtr] += xcgmdb;
        yr[GMgpPtr] += gcrgg;
        yr[GMspPtr] += gcrgs;
        yi[GMspPtr] += xcgmsb;
        yr[GMbpPtr] += gcrgb;
        yi[GMbpPtr] += xcgmbb;

        yi[DPgmPtr] += xcdgmb;
        yr[GPgmPtr] -= gcrg;
        yi[SPgmPtr] += xcsgmb;
        yi[BPgmPtr] += xcbgmb;

        yr[GPgpPtr] -= gcrgg - xcggbi - gIgtotg;
        yi[GPgpPtr] += xcggbr;
        yr[GPdpPtr] -= gcrgd - xcgdbi - gIgtotd;
        yi[GPdpPtr] += xcgdbr;
        yr[GPspPtr] -= gcrgs - xcgsbi - gIgtots;
        yi[GPspPtr] += xcgsbr;
        yr[GPbpPtr] -= gcrgb - xcgbbi - gIgtotb;
        yi[GPbpPtr] += xcgbbr;
    } else {
        yi[GPgpPtr] += xcggbr;
        yr[GPgpPtr] += xcggbi + gIgtotg;
        yi[GPdpPtr] += xcgdbr;
        yr[GPdpPtr] += xcgdbi + gIgtotd;
        yi[GPspPtr] += xcgsbr;
        yr[GPspPtr] += xcgsbi + gIgtots;
        yi[GPbpPtr] += xcgbbr;
        yr[GPbpPtr] += xcgbbi + gIgtotb;
    }

    if truth(model.rdsMod) {
        (yr[DgpPtr] += gdtotg);
        (yr[DspPtr] += gdtots);
        (yr[DbpPtr] += gdtotb);
        (yr[SdpPtr] += gstotd);
        (yr[SgpPtr] += gstotg);
        (yr[SbpPtr] += gstotb);
    }

    yi[DPdpPtr] += xcddbr + gdsi + RevSumi;
    yr[DPdpPtr] += gdpr + xcddbi + gdsr + here.gbd - gdtotd + RevSumr + gbdpdp - gIdtotd;
    yr[DPdPtr] -= gdpr + gdtot;
    yi[DPgpPtr] += xcdgbr + Gmi;
    yr[DPgpPtr] += Gmr + xcdgbi - gdtotg + gbdpg - gIdtotg;
    yi[DPspPtr] += xcdsbr - gdsi - FwdSumi;
    yr[DPspPtr] -= gdsr - xcdsbi + FwdSumr + gdtots - gbdpsp + gIdtots;
    yi[DPbpPtr] += xcdbbr + Gmbsi;
    yr[DPbpPtr] -= gjbd + gdtotb - xcdbbi - Gmbsr - gbdpb + gIdtotb;

    yr[DdpPtr] -= gdpr - gdtotd;
    yr[DdPtr] += gdpr + gdtot;

    yi[SPdpPtr] += xcsdbr - gdsi - RevSumi;
    yr[SPdpPtr] -= gdsr - xcsdbi + gstotd + RevSumr - gbspdp + gIstotd;
    yi[SPgpPtr] += xcsgbr - Gmi;
    yr[SPgpPtr] -= Gmr - xcsgbi + gstotg - gbspg + gIstotg;
    yi[SPspPtr] += xcssbr + gdsi + FwdSumi;
    yr[SPspPtr] += gspr + xcssbi + gdsr + here.gbs - gstots + FwdSumr + gbspsp - gIstots;
    yr[SPsPtr] -= gspr + gstot;
    yi[SPbpPtr] += xcsbbr - Gmbsi;
    yr[SPbpPtr] -= gjbs + gstotb - xcsbbi + Gmbsr - gbspb + gIstotb;

    yr[SspPtr] -= gspr - gstots;
    yr[SsPtr] += gspr + gstot;

    yi[BPdpPtr] += xcbdb;
    yr[BPdpPtr] -= gjbd - gbbdp + gIbtotd;
    yi[BPgpPtr] += xcbgb;
    yr[BPgpPtr] -= here.gbgs + gIbtotg;
    yi[BPspPtr] += xcbsb;
    yr[BPspPtr] -= gjbs - gbbsp + gIbtots;
    yi[BPbpPtr] += xcbbb;
    yr[BPbpPtr] += gjbd + gjbs - here.gbbs - gIbtotb;
    ggidld = here.ggidld;
    ggidlg = here.ggidlg;
    ggidlb = here.ggidlb;
    ggislg = here.ggislg;
    ggisls = here.ggisls;
    ggislb = here.ggislb;

    (yr[DPdpPtr] += ggidld);
    (yr[DPgpPtr] += ggidlg);
    (yr[DPspPtr] -= (ggidlg + ggidld) + ggidlb);
    (yr[DPbpPtr] += ggidlb);
    (yr[BPdpPtr] -= ggidld);
    (yr[BPgpPtr] -= ggidlg);
    (yr[BPspPtr] += (ggidlg + ggidld) + ggidlb);
    (yr[BPbpPtr] -= ggidlb);

    (yr[SPdpPtr] -= (ggisls + ggislg) + ggislb);
    (yr[SPgpPtr] += ggislg);
    (yr[SPspPtr] += ggisls);
    (yr[SPbpPtr] += ggislb);
    (yr[BPdpPtr] += (ggislg + ggisls) + ggislb);
    (yr[BPgpPtr] -= ggislg);
    (yr[BPspPtr] -= ggisls);
    (yr[BPbpPtr] -= ggislb);

    if truth(here.rbodyMod) {
        (yi[DPdbPtr] += xcdbdb);
        (yr[DPdbPtr] -= here.gbd);
        (yi[SPsbPtr] += xcsbsb);
        (yr[SPsbPtr] -= here.gbs);

        (yi[DBdpPtr] += xcdbdb);
        (yr[DBdpPtr] -= here.gbd);
        (yi[DBdbPtr] -= xcdbdb);
        (yr[DBdbPtr] += here.gbd + here.grbpd + here.grbdb);
        (yr[DBbpPtr] -= here.grbpd);
        (yr[DBbPtr] -= here.grbdb);

        (yr[BPdbPtr] -= here.grbpd);
        (yr[BPbPtr] -= here.grbpb);
        (yr[BPsbPtr] -= here.grbps);
        (yr[BPbpPtr] += here.grbpd + here.grbps + here.grbpb);

        (yi[SBspPtr] += xcsbsb);
        (yr[SBspPtr] -= here.gbs);
        (yr[SBbpPtr] -= here.grbps);
        (yr[SBbPtr] -= here.grbsb);
        (yi[SBsbPtr] -= xcsbsb);
        (yr[SBsbPtr] += here.gbs + here.grbps + here.grbsb);

        (yr[BdbPtr] -= here.grbdb);
        (yr[BbpPtr] -= here.grbpb);
        (yr[BsbPtr] -= here.grbsb);
        (yr[BbPtr] += here.grbsb + here.grbdb + here.grbpb);
    }

    if truth(here.trnqsMod) {
        (yr[QqPtr] += 1.0);
        (yr[QgpPtr] += 0.0);
        (yr[QdpPtr] += 0.0);
        (yr[QspPtr] += 0.0);
        (yr[QbpPtr] += 0.0);

        (yr[DPqPtr] += 0.0);
        (yr[SPqPtr] += 0.0);
        (yr[GPqPtr] += 0.0);
    }
}
