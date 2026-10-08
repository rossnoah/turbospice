//! HiSIM_HV 1.2.1 model/instance setup (`hsmhvset.c`).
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

/// Model defaults (`HSMHVsetup`, model part).
pub fn setup_model(model: &mut Model) {
    if !(truth(model.type_Given)) {
        model.r#type = NMOS;
    }

    if !(truth(model.info_Given)) {
        model.info = 0.0;
    }

    model.noise = 1.0;

    if !(truth(model.version_Given)) {

        // C2RS printf: printf ( "          1.21 is selected for VERSION. (default) \n" )
    } else {
        if false {

            // C2RS printf: printf ( "          1.21 is only available for VERSION. \n" )
            // C2RS printf: printf ( "          1.21 is selected for VERSION. (default) \n" )
        } else {
            // C2RS printf: printf ( "           %s is selected for VERSION \n" , model.version )
        }
    }

    if !(truth(model.corsrd_Given)) {
        model.corsrd = 3.0;
    }
    if !(truth(model.corg_Given)) {
        model.corg = 0.0;
    }
    if !(truth(model.coiprv_Given)) {
        model.coiprv = 1.0;
    }
    if !(truth(model.copprv_Given)) {
        model.copprv = 1.0;
    }
    if !(truth(model.coadov_Given)) {
        model.coadov = 1.0;
    }
    if !(truth(model.coisub_Given)) {
        model.coisub = 0.0;
    }
    if !(truth(model.coiigs_Given)) {
        model.coiigs = 0.0;
    }
    if !(truth(model.cogidl_Given)) {
        model.cogidl = 0.0;
    }
    if !(truth(model.coovlp_Given)) {
        model.coovlp = 1.0;
    }
    if !(truth(model.coovlps_Given)) {
        model.coovlps = 0.0;
    }
    if !(truth(model.coflick_Given)) {
        model.coflick = 0.0;
    }
    if !(truth(model.coisti_Given)) {
        model.coisti = 0.0;
    }
    if !(truth(model.conqs_Given)) {
        model.conqs = 0.0;
    }
    // QS (default)
    if !(truth(model.cothrml_Given)) {
        model.cothrml = 0.0;
    }
    if !(truth(model.coign_Given)) {
        model.coign = 0.0;
    }
    // induced gate noise
    if !(truth(model.codfm_Given)) {
        model.codfm = 0.0;
    }
    // DFM
    if !(truth(model.coqovsm_Given)) {
        model.coqovsm = 1.0;
    }
    if !(truth(model.corbnet_Given)) {
        model.corbnet = 0.0;
    } else if model.corbnet != 0.0 && model.corbnet != 1.0 {
        model.corbnet = 0.0;
        // C2RS printf: printf ( "warning(HiSIMHV): CORBNET has been set to its default value: %d.\n" , model.corbnet )
    }
    if !(truth(model.coselfheat_Given)) {
        model.coselfheat = 0.0;
    }
    // Self-heating model
    if !(truth(model.cosubnode_Given)) {
        model.cosubnode = 0.0;
    }
    if !(truth(model.cosym_Given)) {
        model.cosym = 0.0;
    }
    // Symmetry model for HV
    if !(truth(model.cotemp_Given)) {
        model.cotemp = 0.0;
    }
    if !(truth(model.coldrift_Given)) {
        model.coldrift = 0.0;
    }

    if !(truth(model.vmax_Given)) {
        model.vmax = 1.0e7;
    }
    if !(truth(model.vmaxt1_Given)) {
        model.vmaxt1 = 0.0;
    }
    if !(truth(model.vmaxt2_Given)) {
        model.vmaxt2 = 0.0;
    }
    if !(truth(model.bgtmp1_Given)) {
        model.bgtmp1 = 90.25e-6;
    }
    if !(truth(model.bgtmp2_Given)) {
        model.bgtmp2 = 1.0e-7;
    }
    if !(truth(model.eg0_Given)) {
        model.eg0 = 1.1785e0;
    }
    if !(truth(model.tox_Given)) {
        model.tox = 30e-9;
    }
    if !(truth(model.xld_Given)) {
        model.xld = 30e-9;
    }
    if !(truth(model.lovers_Given)) {
        model.lovers = 30e-9;
    }
    if truth(model.lover_Given) {
        model.lovers = model.lover;
    }
    if !(truth(model.rdov11_Given)) {
        model.rdov11 = 0.0;
    }
    if !(truth(model.rdov12_Given)) {
        model.rdov12 = 1.0;
    }
    if !(truth(model.rdov13_Given)) {
        model.rdov13 = 1.0;
    }
    if !(truth(model.rdslp1_Given)) {
        model.rdslp1 = 0.0;
    }
    if !(truth(model.rdict1_Given)) {
        model.rdict1 = 1.0;
    }
    if !(truth(model.rdslp2_Given)) {
        model.rdslp2 = 1.0;
    }
    if !(truth(model.rdict2_Given)) {
        model.rdict2 = 0.0;
    }
    if !(truth(model.loverld_Given)) {
        model.loverld = 1.0e-6;
    }
    if !(truth(model.ldrift1_Given)) {
        model.ldrift1 = 1.0e-6;
    }
    if !(truth(model.ldrift2_Given)) {
        model.ldrift2 = 1.0e-6;
    }
    if !(truth(model.ldrift1s_Given)) {
        model.ldrift1s = 0.0;
    }
    if !(truth(model.ldrift2s_Given)) {
        model.ldrift2s = 1.0e-6;
    }
    if !(truth(model.subld1_Given)) {
        model.subld1 = 0.0;
    }
    if !(truth(model.subld2_Given)) {
        model.subld2 = 0.0;
    }
    if !(truth(model.ddltmax_Given)) {
        model.ddltmax = 1.0;
    }
    // Vdseff
    if !(truth(model.ddltslp_Given)) {
        model.ddltslp = 0.0;
    }
    // Vdseff
    if !(truth(model.ddltict_Given)) {
        model.ddltict = 10.0;
    }
    // Vdseff
    if !(truth(model.vfbover_Given)) {
        model.vfbover = -0.5;
    }
    if !(truth(model.nover_Given)) {
        model.nover = 3.0e16;
    }
    if !(truth(model.novers_Given)) {
        model.novers = 0.0;
    }
    if !(truth(model.xwd_Given)) {
        model.xwd = 0.0;
    }
    if !(truth(model.xwdc_Given)) {
        model.xwdc = model.xwd;
    }

    if !(truth(model.xl_Given)) {
        model.xl = 0.0;
    }
    if !(truth(model.xw_Given)) {
        model.xw = 0.0;
    }
    if !(truth(model.saref_Given)) {
        model.saref = 1e-6;
    }
    if !(truth(model.sbref_Given)) {
        model.sbref = 1e-6;
    }
    if !(truth(model.ll_Given)) {
        model.ll = 0.0;
    }
    if !(truth(model.lld_Given)) {
        model.lld = 0.0;
    }
    if !(truth(model.lln_Given)) {
        model.lln = 0.0;
    }
    if !(truth(model.wl_Given)) {
        model.wl = 0.0;
    }
    if !(truth(model.wl1_Given)) {
        model.wl1 = 0.0;
    }
    if !(truth(model.wl1p_Given)) {
        model.wl1p = 1.0;
    }
    if !(truth(model.wl2_Given)) {
        model.wl2 = 0.0;
    }
    if !(truth(model.wl2p_Given)) {
        model.wl2p = 1.0;
    }
    if !(truth(model.wld_Given)) {
        model.wld = 0.0;
    }
    if !(truth(model.wln_Given)) {
        model.wln = 0.0;
    }

    if !(truth(model.rsh_Given)) {
        model.rsh = 0.0;
    }
    if !(truth(model.rshg_Given)) {
        model.rshg = 0.0;
    }

    if !(truth(model.xqy_Given)) {
        model.xqy = 0.0;
    }
    if !(truth(model.xqy1_Given)) {
        model.xqy1 = 0.0;
    }
    if !(truth(model.xqy2_Given)) {
        model.xqy2 = 0.0;
    }
    if !(truth(model.rs_Given)) {
        model.rs = 0.0;
    }
    if !(truth(model.rd_Given)) {
        model.rd = 5.0e-3;
    }
    if !(truth(model.vfbc_Given)) {
        model.vfbc = -1.0;
    }
    if !(truth(model.vbi_Given)) {
        model.vbi = 1.1;
    }
    if !(truth(model.nsubc_Given)) {
        model.nsubc = 1.0e17;
    }
    if !(truth(model.parl2_Given)) {
        model.parl2 = 10.0e-9;
    }
    if !(truth(model.lp_Given)) {
        model.lp = 0.0;
    }
    if !(truth(model.nsubp_Given)) {
        model.nsubp = 1.0e17;
    }

    if !(truth(model.nsubp0_Given)) {
        model.nsubp0 = 0.0;
    }
    if !(truth(model.nsubwp_Given)) {
        model.nsubwp = 1.0;
    }

    if !(truth(model.scp1_Given)) {
        model.scp1 = 1.0;
    }
    if !(truth(model.scp2_Given)) {
        model.scp2 = 0.1;
    }
    if !(truth(model.scp3_Given)) {
        model.scp3 = 0.0;
    }
    if !(truth(model.sc1_Given)) {
        model.sc1 = 1.0;
    }
    if !(truth(model.sc2_Given)) {
        model.sc2 = 1.0;
    }
    if !(truth(model.sc3_Given)) {
        model.sc3 = 0.0;
    }
    if !(truth(model.sc4_Given)) {
        model.sc4 = 0.0;
    }
    if !(truth(model.pgd1_Given)) {
        model.pgd1 = 0.0;
    }
    if !(truth(model.pgd2_Given)) {
        model.pgd2 = 1.0;
    }
    if !(truth(model.pgd3_Given)) {
        model.pgd3 = 0.8;
    }
    if !(truth(model.pgd4_Given)) {
        model.pgd4 = 0.0;
    }

    if !(truth(model.ndep_Given)) {
        model.ndep = 1.0;
    }
    if !(truth(model.ndepl_Given)) {
        model.ndepl = 0.0;
    }
    if !(truth(model.ndeplp_Given)) {
        model.ndeplp = 1.0;
    }
    if !(truth(model.ninv_Given)) {
        model.ninv = 0.5;
    }
    if !(truth(model.muecb0_Given)) {
        model.muecb0 = 1.0e3;
    }
    if !(truth(model.muecb1_Given)) {
        model.muecb1 = 100.0;
    }
    if !(truth(model.mueph0_Given)) {
        model.mueph0 = 300.0e-3;
    }
    if !(truth(model.mueph1_Given)) {
        if model.r#type == NMOS {
            model.mueph1 = 25.0e3;
        } else {
            model.mueph1 = 9.0e3;
        }
    }
    if !(truth(model.muephw_Given)) {
        model.muephw = 0.0;
    }
    if !(truth(model.muepwp_Given)) {
        model.muepwp = 1.0;
    }
    if !(truth(model.muephl_Given)) {
        model.muephl = 0.0;
    }
    if !(truth(model.mueplp_Given)) {
        model.mueplp = 1.0;
    }
    if !(truth(model.muephs_Given)) {
        model.muephs = 0.0;
    }
    if !(truth(model.muepsp_Given)) {
        model.muepsp = 1.0;
    }

    if !(truth(model.vtmp_Given)) {
        model.vtmp = 0.0;
    }

    if !(truth(model.wvth0_Given)) {
        model.wvth0 = 0.0;
    }

    if !(truth(model.muesr0_Given)) {
        model.muesr0 = 2.0;
    }
    if !(truth(model.muesr1_Given)) {
        model.muesr1 = 1.0e16;
    }
    if !(truth(model.muesrl_Given)) {
        model.muesrl = 0.0;
    }
    if !(truth(model.muesrw_Given)) {
        model.muesrw = 0.0;
    }
    if !(truth(model.mueswp_Given)) {
        model.mueswp = 1.0;
    }
    if !(truth(model.mueslp_Given)) {
        model.mueslp = 1.0;
    }

    if !(truth(model.muetmp_Given)) {
        model.muetmp = 1.7;
    }

    if !(truth(model.bb_Given)) {
        if model.r#type == NMOS {
            model.bb = 2.0;
        } else {
            model.bb = 1.0;
        }
    }

    if !(truth(model.sub1_Given)) {
        model.sub1 = 50e-3;
    }
    if !(truth(model.sub2_Given)) {
        model.sub2 = 100e0;
    }
    if !(truth(model.svgs_Given)) {
        model.svgs = 0.8e0;
    }
    if !(truth(model.svbs_Given)) {
        model.svbs = 0.5e0;
    }
    if !(truth(model.svbsl_Given)) {
        model.svbsl = 0e0;
    }
    if !(truth(model.svds_Given)) {
        model.svds = 0.8e0;
    }
    if !(truth(model.slg_Given)) {
        model.slg = 30e-9;
    }
    if !(truth(model.sub1l_Given)) {
        model.sub1l = 2.5e-3;
    }
    if !(truth(model.sub2l_Given)) {
        model.sub2l = 2e-6;
    }
    if !(truth(model.fn1_Given)) {
        model.fn1 = 50e0;
    }
    if !(truth(model.fn2_Given)) {
        model.fn2 = 170e-6;
    }
    if !(truth(model.fn3_Given)) {
        model.fn3 = 0e0;
    }
    if !(truth(model.fvbs_Given)) {
        model.fvbs = 12e-3;
    }

    if !(truth(model.svgsl_Given)) {
        model.svgsl = 0.0;
    }
    if !(truth(model.svgslp_Given)) {
        model.svgslp = 1.0;
    }
    if !(truth(model.svgswp_Given)) {
        model.svgswp = 1.0;
    }
    if !(truth(model.svgsw_Given)) {
        model.svgsw = 0.0;
    }
    if !(truth(model.svbslp_Given)) {
        model.svbslp = 1.0;
    }
    if !(truth(model.slgl_Given)) {
        model.slgl = 0.0;
    }
    if !(truth(model.slglp_Given)) {
        model.slglp = 1.0;
    }
    if !(truth(model.sub1lp_Given)) {
        model.sub1lp = 1.0;
    }

    if !(truth(model.nsti_Given)) {
        model.nsti = 1.0e17;
    }
    if !(truth(model.wsti_Given)) {
        model.wsti = 0.0;
    }
    if !(truth(model.wstil_Given)) {
        model.wstil = 0.0;
    }
    if !(truth(model.wstilp_Given)) {
        model.wstilp = 1.0;
    }
    if !(truth(model.wstiw_Given)) {
        model.wstiw = 0.0;
    }
    if !(truth(model.wstiwp_Given)) {
        model.wstiwp = 1.0;
    }
    if !(truth(model.scsti1_Given)) {
        model.scsti1 = 0.0;
    }
    if !(truth(model.scsti2_Given)) {
        model.scsti2 = 0.0;
    }
    if !(truth(model.vthsti_Given)) {
        model.vthsti = 0.0;
    }
    if !(truth(model.vdsti_Given)) {
        model.vdsti = 0.0;
    }
    if !(truth(model.muesti1_Given)) {
        model.muesti1 = 0.0;
    }
    if !(truth(model.muesti2_Given)) {
        model.muesti2 = 0.0;
    }
    if !(truth(model.muesti3_Given)) {
        model.muesti3 = 1.0;
    }
    if !(truth(model.nsubpsti1_Given)) {
        model.nsubpsti1 = 0.0;
    }
    if !(truth(model.nsubpsti2_Given)) {
        model.nsubpsti2 = 0.0;
    }
    if !(truth(model.nsubpsti3_Given)) {
        model.nsubpsti3 = 1.0;
    }

    if !(truth(model.lpext_Given)) {
        model.lpext = 1.0e-50;
    }
    if !(truth(model.npext_Given)) {
        model.npext = 1.0e17;
    }
    if !(truth(model.scp21_Given)) {
        model.scp21 = 0.0;
    }
    if !(truth(model.scp22_Given)) {
        model.scp22 = 0.0;
    }
    if !(truth(model.bs1_Given)) {
        model.bs1 = 0.0;
    }
    if !(truth(model.bs2_Given)) {
        model.bs2 = 0.9;
    }

    if !(truth(model.tpoly_Given)) {
        model.tpoly = 200e-9;
    }
    if !(truth(model.cgbo_Given)) {
        model.cgbo = 0.0;
    }
    if !(truth(model.js0_Given)) {
        model.js0 = 0.5e-6;
    }
    if !(truth(model.js0sw_Given)) {
        model.js0sw = 0.0;
    }
    if !(truth(model.nj_Given)) {
        model.nj = 1.0;
    }
    if !(truth(model.njsw_Given)) {
        model.njsw = 1.0;
    }
    if !(truth(model.xti_Given)) {
        model.xti = 2.0;
    }
    if !(truth(model.cj_Given)) {
        model.cj = 5.0e-04;
    }
    if !(truth(model.cjsw_Given)) {
        model.cjsw = 5.0e-10;
    }
    if !(truth(model.cjswg_Given)) {
        model.cjswg = 5.0e-10;
    }
    if !(truth(model.mj_Given)) {
        model.mj = 0.5e0;
    }
    if !(truth(model.mjsw_Given)) {
        model.mjsw = 0.33e0;
    }
    if !(truth(model.mjswg_Given)) {
        model.mjswg = 0.33e0;
    }
    if !(truth(model.pb_Given)) {
        model.pb = 1.0e0;
    }
    if !(truth(model.pbsw_Given)) {
        model.pbsw = 1.0e0;
    }
    if !(truth(model.pbswg_Given)) {
        model.pbswg = 1.0e0;
    }
    if !(truth(model.xti2_Given)) {
        model.xti2 = 0.0e0;
    }
    if !(truth(model.cisb_Given)) {
        model.cisb = 0.0e0;
    }
    if !(truth(model.cvb_Given)) {
        model.cvb = 0.0e0;
    }
    if !(truth(model.ctemp_Given)) {
        model.ctemp = 0.0e0;
    }
    if !(truth(model.cisbk_Given)) {
        model.cisbk = 0.0e0;
    }
    if !(truth(model.cvbk_Given)) {
        model.cvbk = 0.0e0;
    }
    if !(truth(model.divx_Given)) {
        model.divx = 0.0e0;
    }

    if !(truth(model.clm1_Given)) {
        model.clm1 = 50e-3;
    }
    if !(truth(model.clm2_Given)) {
        model.clm2 = 2.0;
    }
    if !(truth(model.clm3_Given)) {
        model.clm3 = 1.0;
    }
    if !(truth(model.clm5_Given)) {
        model.clm5 = 1.0;
    }
    if !(truth(model.clm6_Given)) {
        model.clm6 = 0.0;
    }
    if !(truth(model.vover_Given)) {
        model.vover = 0.3;
    }
    if !(truth(model.voverp_Given)) {
        model.voverp = 0.3;
    }
    if !(truth(model.wfc_Given)) {
        model.wfc = 0.0;
    }
    if !(truth(model.nsubcw_Given)) {
        model.nsubcw = 0.0;
    }
    if !(truth(model.nsubcwp_Given)) {
        model.nsubcwp = 1.0;
    }
    if !(truth(model.qme1_Given)) {
        model.qme1 = 0.0;
    }
    if !(truth(model.qme2_Given)) {
        model.qme2 = 1.0;
    }
    if !(truth(model.qme3_Given)) {
        model.qme3 = 0.0;
    }

    if !(truth(model.vovers_Given)) {
        model.vovers = 0.0;
    }
    if !(truth(model.voversp_Given)) {
        model.voversp = 0.0;
    }

    if !(truth(model.gidl1_Given)) {
        model.gidl1 = 2e0;
    }
    if !(truth(model.gidl2_Given)) {
        model.gidl2 = 3e7;
    }
    if !(truth(model.gidl3_Given)) {
        model.gidl3 = 0.9e0;
    }
    if !(truth(model.gidl4_Given)) {
        model.gidl4 = 0.9;
    }
    if !(truth(model.gidl5_Given)) {
        model.gidl5 = 0.2e0;
    }

    if !(truth(model.gleak1_Given)) {
        model.gleak1 = 50e0;
    }
    if !(truth(model.gleak2_Given)) {
        model.gleak2 = 10e6;
    }
    if !(truth(model.gleak3_Given)) {
        model.gleak3 = 60e-3;
    }
    if !(truth(model.gleak4_Given)) {
        model.gleak4 = 4e0;
    }
    if !(truth(model.gleak5_Given)) {
        model.gleak5 = 7.5e3;
    }
    if !(truth(model.gleak6_Given)) {
        model.gleak6 = 250e-3;
    }
    if !(truth(model.gleak7_Given)) {
        model.gleak7 = 1e-6;
    }

    if !(truth(model.glpart1_Given)) {
        model.glpart1 = 0.5;
    }
    if !(truth(model.glksd1_Given)) {
        model.glksd1 = 1.0e-15;
    }
    if !(truth(model.glksd2_Given)) {
        model.glksd2 = 5e6;
    }
    if !(truth(model.glksd3_Given)) {
        model.glksd3 = -5e6;
    }
    if !(truth(model.glkb1_Given)) {
        model.glkb1 = 5e-16;
    }
    if !(truth(model.glkb2_Given)) {
        model.glkb2 = 1e0;
    }
    if !(truth(model.glkb3_Given)) {
        model.glkb3 = 0e0;
    }
    if !(truth(model.egig_Given)) {
        model.egig = 0e0;
    }
    if !(truth(model.igtemp2_Given)) {
        model.igtemp2 = 0e0;
    }
    if !(truth(model.igtemp3_Given)) {
        model.igtemp3 = 0e0;
    }
    if !(truth(model.vzadd0_Given)) {
        model.vzadd0 = 10.0e-3;
    }
    if !(truth(model.pzadd0_Given)) {
        model.pzadd0 = 5.0e-3;
    }
    if !(truth(model.nftrp_Given)) {
        model.nftrp = 10e9;
    }
    if !(truth(model.nfalp_Given)) {
        model.nfalp = 1.0e-19;
    }
    if !(truth(model.cit_Given)) {
        model.cit = 0e0;
    }
    if !(truth(model.falph_Given)) {
        model.falph = 1.0;
    }

    if !(truth(model.kappa_Given)) {
        model.kappa = 3.90e0;
    }
    if !(truth(model.cgso_Given)) {
        model.cgso = 0.0;
    }
    if !(truth(model.cgdo_Given)) {
        model.cgdo = 0.0;
    }

    if !(truth(model.pthrou_Given)) {
        model.pthrou = 0.0;
    }

    if !(truth(model.vdiffj_Given)) {
        model.vdiffj = 0.6e-3;
    }
    if !(truth(model.dly1_Given)) {
        model.dly1 = 100.0e-12;
    }
    if !(truth(model.dly2_Given)) {
        model.dly2 = 0.7e0;
    }
    if !(truth(model.dly3_Given)) {
        model.dly3 = 0.8e-6;
    }
    if !(truth(model.tnom_Given)) {
        model.tnom = 27.0;
    }
    // [C]

    if !(truth(model.ovslp_Given)) {
        model.ovslp = 2.0e-8;
    }
    if !(truth(model.ovmag_Given)) {
        model.ovmag = 500.0;
    }

    if !(truth(model.gbmin_Given)) {
        model.gbmin = 1.0e-12;
    }
    // in mho
    if !(truth(model.rbpb_Given)) {
        model.rbpb = 50.0e0;
    }
    if !(truth(model.rbpd_Given)) {
        model.rbpd = 50.0e0;
    }
    if !(truth(model.rbps_Given)) {
        model.rbps = 50.0e0;
    }
    if !(truth(model.rbdb_Given)) {
        model.rbdb = 50.0e0;
    }
    if !(truth(model.rbsb_Given)) {
        model.rbsb = 50.0e0;
    }

    if !(truth(model.ibpc1_Given)) {
        model.ibpc1 = 0.0;
    }
    if !(truth(model.ibpc2_Given)) {
        model.ibpc2 = 0.0;
    }

    if !(truth(model.mphdfm_Given)) {
        model.mphdfm = -0.3;
    }

    if !(truth(model.rdvg11_Given)) {
        model.rdvg11 = 0.0;
    }
    if !(truth(model.rdvg12_Given)) {
        model.rdvg12 = 100.0;
    }
    if !(truth(model.rth0_Given)) {
        model.rth0 = 0.1;
    }
    // Self-heating model
    if !(truth(model.cth0_Given)) {
        model.cth0 = 1.0e-7;
    }
    // Self-heating model
    if !(truth(model.powrat_Given)) {
        model.powrat = 1.0;
    }
    // Self-heating model

    if !(truth(model.tcjbd_Given)) {
        model.tcjbd = 0.0;
    }
    // Self-heating model
    if !(truth(model.tcjbs_Given)) {
        model.tcjbs = 0.0;
    }
    // Self-heating model
    if !(truth(model.tcjbdsw_Given)) {
        model.tcjbdsw = 0.0;
    }
    // Self-heating model
    if !(truth(model.tcjbssw_Given)) {
        model.tcjbssw = 0.0;
    }
    // Self-heating model
    if !(truth(model.tcjbdswg_Given)) {
        model.tcjbdswg = 0.0;
    }
    // Self-heating model
    if !(truth(model.tcjbsswg_Given)) {
        model.tcjbsswg = 0.0;
    }
    // Self-heating model

    // value reset to switch off NQS for QbdLD:
    model.dlyov = 0.0;
    // 1.0e3 ;
    if !(truth(model.qdftvd_Given)) {
        model.qdftvd = 1.0;
    }
    if !(truth(model.xldld_Given)) {
        model.xldld = 1.0e-6;
    }
    if !(truth(model.xwdld_Given)) {
        model.xwdld = model.xwd;
    }
    if !(truth(model.rdvd_Given)) {
        model.rdvd = 7.0e-2;
    }
    if !(truth(model.qovsm_Given)) {
        model.qovsm = 0.2;
    }

    if !(truth(model.rd20_Given)) {
        model.rd20 = 0.0;
    }
    if !(truth(model.rd21_Given)) {
        model.rd21 = 1.0;
    }
    if !(truth(model.rd22_Given)) {
        model.rd22 = 0.0;
    }
    if !(truth(model.rd22d_Given)) {
        model.rd22d = 0.0;
    }
    if !(truth(model.rd23_Given)) {
        model.rd23 = 5e-3;
    }
    if !(truth(model.rd24_Given)) {
        model.rd24 = 0.0;
    }
    if !(truth(model.rd25_Given)) {
        model.rd25 = 0.0;
    }

    if !(truth(model.rdvdl_Given)) {
        model.rdvdl = 0.0;
    }
    if !(truth(model.rdvdlp_Given)) {
        model.rdvdlp = 1.0;
    }
    if !(truth(model.rdvds_Given)) {
        model.rdvds = 0.0;
    }
    if !(truth(model.rdvdsp_Given)) {
        model.rdvdsp = 1.0;
    }
    if !(truth(model.rd23l_Given)) {
        model.rd23l = 0.0;
    }
    if !(truth(model.rd23lp_Given)) {
        model.rd23lp = 1.0;
    }
    if !(truth(model.rd23s_Given)) {
        model.rd23s = 0.0;
    }
    if !(truth(model.rd23sp_Given)) {
        model.rd23sp = 1.0;
    }
    if !(truth(model.rds_Given)) {
        model.rds = 0.0;
    }
    if !(truth(model.rdsp_Given)) {
        model.rdsp = 1.0;
    }
    if !(truth(model.rdtemp1_Given)) {
        model.rdtemp1 = 0.0;
    }
    if !(truth(model.rdtemp2_Given)) {
        model.rdtemp2 = 0.0;
    }
    model.rth0r = 0.0;
    // not used in this version
    if !(truth(model.rdvdtemp1_Given)) {
        model.rdvdtemp1 = 0.0;
    }
    if !(truth(model.rdvdtemp2_Given)) {
        model.rdvdtemp2 = 0.0;
    }
    if !(truth(model.rth0w_Given)) {
        model.rth0w = 0.0;
    }
    if !(truth(model.rth0wp_Given)) {
        model.rth0wp = 1.0;
    }

    if !(truth(model.cvdsover_Given)) {
        model.cvdsover = 0.0;
    }

    if !(truth(model.ninvd_Given)) {
        model.ninvd = 0.0;
    }
    if !(truth(model.ninvdw_Given)) {
        model.ninvdw = 0.0;
    }
    if !(truth(model.ninvdwp_Given)) {
        model.ninvdwp = 1.0;
    }
    if !(truth(model.ninvdt1_Given)) {
        model.ninvdt1 = 0.0;
    }
    if !(truth(model.ninvdt2_Given)) {
        model.ninvdt2 = 0.0;
    }
    if !(truth(model.vbsmin_Given)) {
        model.vbsmin = -10.5;
    }
    if !(truth(model.rdvb_Given)) {
        model.rdvb = 0.0;
    }
    if !(truth(model.rth0nf_Given)) {
        model.rth0nf = 0.0;
    }

    if !(truth(model.rthtemp1_Given)) {
        model.rthtemp1 = 0.0;
    }
    if !(truth(model.rthtemp2_Given)) {
        model.rthtemp2 = 0.0;
    }
    if !(truth(model.prattemp1_Given)) {
        model.prattemp1 = 0.0;
    }
    if !(truth(model.prattemp2_Given)) {
        model.prattemp2 = 0.0;
    }

    if !(truth(model.rdvsub_Given)) {
        model.rdvsub = 1.0;
    }
    // [-] substrate effect
    if !(truth(model.rdvdsub_Given)) {
        model.rdvdsub = 0.3;
    }
    // [-] substrate effect
    if !(truth(model.ddrift_Given)) {
        model.ddrift = 1.0e-6;
    }
    // [m] substrate effect
    if !(truth(model.vbisub_Given)) {
        model.vbisub = 0.7;
    }
    // [V] substrate effect
    if !(truth(model.nsubsub_Given)) {
        model.nsubsub = 1.0e15;
    }
    // [cm^-3] substrate effect
    if !(truth(model.shemax_Given)) {
        model.shemax = 500.0;
    }

    // binning parameters
    if !(truth(model.lmin_Given)) {
        model.lmin = 0.0;
    }
    if !(truth(model.lmax_Given)) {
        model.lmax = 1.0;
    }
    if !(truth(model.wmin_Given)) {
        model.wmin = 0.0;
    }
    if !(truth(model.wmax_Given)) {
        model.wmax = 1.0;
    }
    if !(truth(model.lbinn_Given)) {
        model.lbinn = 1.0;
    }
    if !(truth(model.wbinn_Given)) {
        model.wbinn = 1.0;
    }

    // Length dependence
    if !(truth(model.lvmax_Given)) {
        model.lvmax = 0.0;
    }
    if !(truth(model.lbgtmp1_Given)) {
        model.lbgtmp1 = 0.0;
    }
    if !(truth(model.lbgtmp2_Given)) {
        model.lbgtmp2 = 0.0;
    }
    if !(truth(model.leg0_Given)) {
        model.leg0 = 0.0;
    }
    if !(truth(model.lvfbover_Given)) {
        model.lvfbover = 0.0;
    }
    if !(truth(model.lnover_Given)) {
        model.lnover = 0.0;
    }
    if !(truth(model.lnovers_Given)) {
        model.lnovers = 0.0;
    }
    if !(truth(model.lwl2_Given)) {
        model.lwl2 = 0.0;
    }
    if !(truth(model.lvfbc_Given)) {
        model.lvfbc = 0.0;
    }
    if !(truth(model.lnsubc_Given)) {
        model.lnsubc = 0.0;
    }
    if !(truth(model.lnsubp_Given)) {
        model.lnsubp = 0.0;
    }
    if !(truth(model.lscp1_Given)) {
        model.lscp1 = 0.0;
    }
    if !(truth(model.lscp2_Given)) {
        model.lscp2 = 0.0;
    }
    if !(truth(model.lscp3_Given)) {
        model.lscp3 = 0.0;
    }
    if !(truth(model.lsc1_Given)) {
        model.lsc1 = 0.0;
    }
    if !(truth(model.lsc2_Given)) {
        model.lsc2 = 0.0;
    }
    if !(truth(model.lsc3_Given)) {
        model.lsc3 = 0.0;
    }
    if !(truth(model.lpgd1_Given)) {
        model.lpgd1 = 0.0;
    }
    if !(truth(model.lpgd3_Given)) {
        model.lpgd3 = 0.0;
    }
    if !(truth(model.lndep_Given)) {
        model.lndep = 0.0;
    }
    if !(truth(model.lninv_Given)) {
        model.lninv = 0.0;
    }
    if !(truth(model.lmuecb0_Given)) {
        model.lmuecb0 = 0.0;
    }
    if !(truth(model.lmuecb1_Given)) {
        model.lmuecb1 = 0.0;
    }
    if !(truth(model.lmueph1_Given)) {
        model.lmueph1 = 0.0;
    }
    if !(truth(model.lvtmp_Given)) {
        model.lvtmp = 0.0;
    }
    if !(truth(model.lwvth0_Given)) {
        model.lwvth0 = 0.0;
    }
    if !(truth(model.lmuesr1_Given)) {
        model.lmuesr1 = 0.0;
    }
    if !(truth(model.lmuetmp_Given)) {
        model.lmuetmp = 0.0;
    }
    if !(truth(model.lsub1_Given)) {
        model.lsub1 = 0.0;
    }
    if !(truth(model.lsub2_Given)) {
        model.lsub2 = 0.0;
    }
    if !(truth(model.lsvds_Given)) {
        model.lsvds = 0.0;
    }
    if !(truth(model.lsvbs_Given)) {
        model.lsvbs = 0.0;
    }
    if !(truth(model.lsvgs_Given)) {
        model.lsvgs = 0.0;
    }
    if !(truth(model.lfn1_Given)) {
        model.lfn1 = 0.0;
    }
    if !(truth(model.lfn2_Given)) {
        model.lfn2 = 0.0;
    }
    if !(truth(model.lfn3_Given)) {
        model.lfn3 = 0.0;
    }
    if !(truth(model.lfvbs_Given)) {
        model.lfvbs = 0.0;
    }
    if !(truth(model.lnsti_Given)) {
        model.lnsti = 0.0;
    }
    if !(truth(model.lwsti_Given)) {
        model.lwsti = 0.0;
    }
    if !(truth(model.lscsti1_Given)) {
        model.lscsti1 = 0.0;
    }
    if !(truth(model.lscsti2_Given)) {
        model.lscsti2 = 0.0;
    }
    if !(truth(model.lvthsti_Given)) {
        model.lvthsti = 0.0;
    }
    if !(truth(model.lmuesti1_Given)) {
        model.lmuesti1 = 0.0;
    }
    if !(truth(model.lmuesti2_Given)) {
        model.lmuesti2 = 0.0;
    }
    if !(truth(model.lmuesti3_Given)) {
        model.lmuesti3 = 0.0;
    }
    if !(truth(model.lnsubpsti1_Given)) {
        model.lnsubpsti1 = 0.0;
    }
    if !(truth(model.lnsubpsti2_Given)) {
        model.lnsubpsti2 = 0.0;
    }
    if !(truth(model.lnsubpsti3_Given)) {
        model.lnsubpsti3 = 0.0;
    }
    if !(truth(model.lcgso_Given)) {
        model.lcgso = 0.0;
    }
    if !(truth(model.lcgdo_Given)) {
        model.lcgdo = 0.0;
    }
    if !(truth(model.ljs0_Given)) {
        model.ljs0 = 0.0;
    }
    if !(truth(model.ljs0sw_Given)) {
        model.ljs0sw = 0.0;
    }
    if !(truth(model.lnj_Given)) {
        model.lnj = 0.0;
    }
    if !(truth(model.lcisbk_Given)) {
        model.lcisbk = 0.0;
    }
    if !(truth(model.lclm1_Given)) {
        model.lclm1 = 0.0;
    }
    if !(truth(model.lclm2_Given)) {
        model.lclm2 = 0.0;
    }
    if !(truth(model.lclm3_Given)) {
        model.lclm3 = 0.0;
    }
    if !(truth(model.lwfc_Given)) {
        model.lwfc = 0.0;
    }
    if !(truth(model.lgidl1_Given)) {
        model.lgidl1 = 0.0;
    }
    if !(truth(model.lgidl2_Given)) {
        model.lgidl2 = 0.0;
    }
    if !(truth(model.lgleak1_Given)) {
        model.lgleak1 = 0.0;
    }
    if !(truth(model.lgleak2_Given)) {
        model.lgleak2 = 0.0;
    }
    if !(truth(model.lgleak3_Given)) {
        model.lgleak3 = 0.0;
    }
    if !(truth(model.lgleak6_Given)) {
        model.lgleak6 = 0.0;
    }
    if !(truth(model.lglksd1_Given)) {
        model.lglksd1 = 0.0;
    }
    if !(truth(model.lglksd2_Given)) {
        model.lglksd2 = 0.0;
    }
    if !(truth(model.lglkb1_Given)) {
        model.lglkb1 = 0.0;
    }
    if !(truth(model.lglkb2_Given)) {
        model.lglkb2 = 0.0;
    }
    if !(truth(model.lnftrp_Given)) {
        model.lnftrp = 0.0;
    }
    if !(truth(model.lnfalp_Given)) {
        model.lnfalp = 0.0;
    }
    if !(truth(model.lpthrou_Given)) {
        model.lpthrou = 0.0;
    }
    if !(truth(model.lvdiffj_Given)) {
        model.lvdiffj = 0.0;
    }
    if !(truth(model.libpc1_Given)) {
        model.libpc1 = 0.0;
    }
    if !(truth(model.libpc2_Given)) {
        model.libpc2 = 0.0;
    }
    if !(truth(model.lcgbo_Given)) {
        model.lcgbo = 0.0;
    }
    if !(truth(model.lcvdsover_Given)) {
        model.lcvdsover = 0.0;
    }
    if !(truth(model.lfalph_Given)) {
        model.lfalph = 0.0;
    }
    if !(truth(model.lnpext_Given)) {
        model.lnpext = 0.0;
    }
    if !(truth(model.lpowrat_Given)) {
        model.lpowrat = 0.0;
    }
    if !(truth(model.lrd_Given)) {
        model.lrd = 0.0;
    }
    if !(truth(model.lrd22_Given)) {
        model.lrd22 = 0.0;
    }
    if !(truth(model.lrd23_Given)) {
        model.lrd23 = 0.0;
    }
    if !(truth(model.lrd24_Given)) {
        model.lrd24 = 0.0;
    }
    if !(truth(model.lrdict1_Given)) {
        model.lrdict1 = 0.0;
    }
    if !(truth(model.lrdov13_Given)) {
        model.lrdov13 = 0.0;
    }
    if !(truth(model.lrdslp1_Given)) {
        model.lrdslp1 = 0.0;
    }
    if !(truth(model.lrdvb_Given)) {
        model.lrdvb = 0.0;
    }
    if !(truth(model.lrdvd_Given)) {
        model.lrdvd = 0.0;
    }
    if !(truth(model.lrdvg11_Given)) {
        model.lrdvg11 = 0.0;
    }
    if !(truth(model.lrs_Given)) {
        model.lrs = 0.0;
    }
    if !(truth(model.lrth0_Given)) {
        model.lrth0 = 0.0;
    }
    if !(truth(model.lvover_Given)) {
        model.lvover = 0.0;
    }

    // Width dependence
    if !(truth(model.wvmax_Given)) {
        model.wvmax = 0.0;
    }
    if !(truth(model.wbgtmp1_Given)) {
        model.wbgtmp1 = 0.0;
    }
    if !(truth(model.wbgtmp2_Given)) {
        model.wbgtmp2 = 0.0;
    }
    if !(truth(model.weg0_Given)) {
        model.weg0 = 0.0;
    }
    if !(truth(model.wvfbover_Given)) {
        model.wvfbover = 0.0;
    }
    if !(truth(model.wnover_Given)) {
        model.wnover = 0.0;
    }
    if !(truth(model.wnovers_Given)) {
        model.wnovers = 0.0;
    }
    if !(truth(model.wwl2_Given)) {
        model.wwl2 = 0.0;
    }
    if !(truth(model.wvfbc_Given)) {
        model.wvfbc = 0.0;
    }
    if !(truth(model.wnsubc_Given)) {
        model.wnsubc = 0.0;
    }
    if !(truth(model.wnsubp_Given)) {
        model.wnsubp = 0.0;
    }
    if !(truth(model.wscp1_Given)) {
        model.wscp1 = 0.0;
    }
    if !(truth(model.wscp2_Given)) {
        model.wscp2 = 0.0;
    }
    if !(truth(model.wscp3_Given)) {
        model.wscp3 = 0.0;
    }
    if !(truth(model.wsc1_Given)) {
        model.wsc1 = 0.0;
    }
    if !(truth(model.wsc2_Given)) {
        model.wsc2 = 0.0;
    }
    if !(truth(model.wsc3_Given)) {
        model.wsc3 = 0.0;
    }
    if !(truth(model.wpgd1_Given)) {
        model.wpgd1 = 0.0;
    }
    if !(truth(model.wpgd3_Given)) {
        model.wpgd3 = 0.0;
    }
    if !(truth(model.wndep_Given)) {
        model.wndep = 0.0;
    }
    if !(truth(model.wninv_Given)) {
        model.wninv = 0.0;
    }
    if !(truth(model.wmuecb0_Given)) {
        model.wmuecb0 = 0.0;
    }
    if !(truth(model.wmuecb1_Given)) {
        model.wmuecb1 = 0.0;
    }
    if !(truth(model.wmueph1_Given)) {
        model.wmueph1 = 0.0;
    }
    if !(truth(model.wvtmp_Given)) {
        model.wvtmp = 0.0;
    }
    if !(truth(model.wwvth0_Given)) {
        model.wwvth0 = 0.0;
    }
    if !(truth(model.wmuesr1_Given)) {
        model.wmuesr1 = 0.0;
    }
    if !(truth(model.wmuetmp_Given)) {
        model.wmuetmp = 0.0;
    }
    if !(truth(model.wsub1_Given)) {
        model.wsub1 = 0.0;
    }
    if !(truth(model.wsub2_Given)) {
        model.wsub2 = 0.0;
    }
    if !(truth(model.wsvds_Given)) {
        model.wsvds = 0.0;
    }
    if !(truth(model.wsvbs_Given)) {
        model.wsvbs = 0.0;
    }
    if !(truth(model.wsvgs_Given)) {
        model.wsvgs = 0.0;
    }
    if !(truth(model.wfn1_Given)) {
        model.wfn1 = 0.0;
    }
    if !(truth(model.wfn2_Given)) {
        model.wfn2 = 0.0;
    }
    if !(truth(model.wfn3_Given)) {
        model.wfn3 = 0.0;
    }
    if !(truth(model.wfvbs_Given)) {
        model.wfvbs = 0.0;
    }
    if !(truth(model.wnsti_Given)) {
        model.wnsti = 0.0;
    }
    if !(truth(model.wwsti_Given)) {
        model.wwsti = 0.0;
    }
    if !(truth(model.wscsti1_Given)) {
        model.wscsti1 = 0.0;
    }
    if !(truth(model.wscsti2_Given)) {
        model.wscsti2 = 0.0;
    }
    if !(truth(model.wvthsti_Given)) {
        model.wvthsti = 0.0;
    }
    if !(truth(model.wmuesti1_Given)) {
        model.wmuesti1 = 0.0;
    }
    if !(truth(model.wmuesti2_Given)) {
        model.wmuesti2 = 0.0;
    }
    if !(truth(model.wmuesti3_Given)) {
        model.wmuesti3 = 0.0;
    }
    if !(truth(model.wnsubpsti1_Given)) {
        model.wnsubpsti1 = 0.0;
    }
    if !(truth(model.wnsubpsti2_Given)) {
        model.wnsubpsti2 = 0.0;
    }
    if !(truth(model.wnsubpsti3_Given)) {
        model.wnsubpsti3 = 0.0;
    }
    if !(truth(model.wcgso_Given)) {
        model.wcgso = 0.0;
    }
    if !(truth(model.wcgdo_Given)) {
        model.wcgdo = 0.0;
    }
    if !(truth(model.wjs0_Given)) {
        model.wjs0 = 0.0;
    }
    if !(truth(model.wjs0sw_Given)) {
        model.wjs0sw = 0.0;
    }
    if !(truth(model.wnj_Given)) {
        model.wnj = 0.0;
    }
    if !(truth(model.wcisbk_Given)) {
        model.wcisbk = 0.0;
    }
    if !(truth(model.wclm1_Given)) {
        model.wclm1 = 0.0;
    }
    if !(truth(model.wclm2_Given)) {
        model.wclm2 = 0.0;
    }
    if !(truth(model.wclm3_Given)) {
        model.wclm3 = 0.0;
    }
    if !(truth(model.wwfc_Given)) {
        model.wwfc = 0.0;
    }
    if !(truth(model.wgidl1_Given)) {
        model.wgidl1 = 0.0;
    }
    if !(truth(model.wgidl2_Given)) {
        model.wgidl2 = 0.0;
    }
    if !(truth(model.wgleak1_Given)) {
        model.wgleak1 = 0.0;
    }
    if !(truth(model.wgleak2_Given)) {
        model.wgleak2 = 0.0;
    }
    if !(truth(model.wgleak3_Given)) {
        model.wgleak3 = 0.0;
    }
    if !(truth(model.wgleak6_Given)) {
        model.wgleak6 = 0.0;
    }
    if !(truth(model.wglksd1_Given)) {
        model.wglksd1 = 0.0;
    }
    if !(truth(model.wglksd2_Given)) {
        model.wglksd2 = 0.0;
    }
    if !(truth(model.wglkb1_Given)) {
        model.wglkb1 = 0.0;
    }
    if !(truth(model.wglkb2_Given)) {
        model.wglkb2 = 0.0;
    }
    if !(truth(model.wnftrp_Given)) {
        model.wnftrp = 0.0;
    }
    if !(truth(model.wnfalp_Given)) {
        model.wnfalp = 0.0;
    }
    if !(truth(model.wpthrou_Given)) {
        model.wpthrou = 0.0;
    }
    if !(truth(model.wvdiffj_Given)) {
        model.wvdiffj = 0.0;
    }
    if !(truth(model.wibpc1_Given)) {
        model.wibpc1 = 0.0;
    }
    if !(truth(model.wibpc2_Given)) {
        model.wibpc2 = 0.0;
    }
    if !(truth(model.wcgbo_Given)) {
        model.wcgbo = 0.0;
    }
    if !(truth(model.wcvdsover_Given)) {
        model.wcvdsover = 0.0;
    }
    if !(truth(model.wfalph_Given)) {
        model.wfalph = 0.0;
    }
    if !(truth(model.wnpext_Given)) {
        model.wnpext = 0.0;
    }
    if !(truth(model.wpowrat_Given)) {
        model.wpowrat = 0.0;
    }
    if !(truth(model.wrd_Given)) {
        model.wrd = 0.0;
    }
    if !(truth(model.wrd22_Given)) {
        model.wrd22 = 0.0;
    }
    if !(truth(model.wrd23_Given)) {
        model.wrd23 = 0.0;
    }
    if !(truth(model.wrd24_Given)) {
        model.wrd24 = 0.0;
    }
    if !(truth(model.wrdict1_Given)) {
        model.wrdict1 = 0.0;
    }
    if !(truth(model.wrdov13_Given)) {
        model.wrdov13 = 0.0;
    }
    if !(truth(model.wrdslp1_Given)) {
        model.wrdslp1 = 0.0;
    }
    if !(truth(model.wrdvb_Given)) {
        model.wrdvb = 0.0;
    }
    if !(truth(model.wrdvd_Given)) {
        model.wrdvd = 0.0;
    }
    if !(truth(model.wrdvg11_Given)) {
        model.wrdvg11 = 0.0;
    }
    if !(truth(model.wrs_Given)) {
        model.wrs = 0.0;
    }
    if !(truth(model.wrth0_Given)) {
        model.wrth0 = 0.0;
    }
    if !(truth(model.wvover_Given)) {
        model.wvover = 0.0;
    }

    // Cross-term dependence
    if !(truth(model.pvmax_Given)) {
        model.pvmax = 0.0;
    }
    if !(truth(model.pbgtmp1_Given)) {
        model.pbgtmp1 = 0.0;
    }
    if !(truth(model.pbgtmp2_Given)) {
        model.pbgtmp2 = 0.0;
    }
    if !(truth(model.peg0_Given)) {
        model.peg0 = 0.0;
    }
    if !(truth(model.pvfbover_Given)) {
        model.pvfbover = 0.0;
    }
    if !(truth(model.pnover_Given)) {
        model.pnover = 0.0;
    }
    if !(truth(model.pnovers_Given)) {
        model.pnovers = 0.0;
    }
    if !(truth(model.pwl2_Given)) {
        model.pwl2 = 0.0;
    }
    if !(truth(model.pvfbc_Given)) {
        model.pvfbc = 0.0;
    }
    if !(truth(model.pnsubc_Given)) {
        model.pnsubc = 0.0;
    }
    if !(truth(model.pnsubp_Given)) {
        model.pnsubp = 0.0;
    }
    if !(truth(model.pscp1_Given)) {
        model.pscp1 = 0.0;
    }
    if !(truth(model.pscp2_Given)) {
        model.pscp2 = 0.0;
    }
    if !(truth(model.pscp3_Given)) {
        model.pscp3 = 0.0;
    }
    if !(truth(model.psc1_Given)) {
        model.psc1 = 0.0;
    }
    if !(truth(model.psc2_Given)) {
        model.psc2 = 0.0;
    }
    if !(truth(model.psc3_Given)) {
        model.psc3 = 0.0;
    }
    if !(truth(model.ppgd1_Given)) {
        model.ppgd1 = 0.0;
    }
    if !(truth(model.ppgd3_Given)) {
        model.ppgd3 = 0.0;
    }
    if !(truth(model.pndep_Given)) {
        model.pndep = 0.0;
    }
    if !(truth(model.pninv_Given)) {
        model.pninv = 0.0;
    }
    if !(truth(model.pmuecb0_Given)) {
        model.pmuecb0 = 0.0;
    }
    if !(truth(model.pmuecb1_Given)) {
        model.pmuecb1 = 0.0;
    }
    if !(truth(model.pmueph1_Given)) {
        model.pmueph1 = 0.0;
    }
    if !(truth(model.pvtmp_Given)) {
        model.pvtmp = 0.0;
    }
    if !(truth(model.pwvth0_Given)) {
        model.pwvth0 = 0.0;
    }
    if !(truth(model.pmuesr1_Given)) {
        model.pmuesr1 = 0.0;
    }
    if !(truth(model.pmuetmp_Given)) {
        model.pmuetmp = 0.0;
    }
    if !(truth(model.psub1_Given)) {
        model.psub1 = 0.0;
    }
    if !(truth(model.psub2_Given)) {
        model.psub2 = 0.0;
    }
    if !(truth(model.psvds_Given)) {
        model.psvds = 0.0;
    }
    if !(truth(model.psvbs_Given)) {
        model.psvbs = 0.0;
    }
    if !(truth(model.psvgs_Given)) {
        model.psvgs = 0.0;
    }
    if !(truth(model.pfn1_Given)) {
        model.pfn1 = 0.0;
    }
    if !(truth(model.pfn2_Given)) {
        model.pfn2 = 0.0;
    }
    if !(truth(model.pfn3_Given)) {
        model.pfn3 = 0.0;
    }
    if !(truth(model.pfvbs_Given)) {
        model.pfvbs = 0.0;
    }
    if !(truth(model.pnsti_Given)) {
        model.pnsti = 0.0;
    }
    if !(truth(model.pwsti_Given)) {
        model.pwsti = 0.0;
    }
    if !(truth(model.pscsti1_Given)) {
        model.pscsti1 = 0.0;
    }
    if !(truth(model.pscsti2_Given)) {
        model.pscsti2 = 0.0;
    }
    if !(truth(model.pvthsti_Given)) {
        model.pvthsti = 0.0;
    }
    if !(truth(model.pmuesti1_Given)) {
        model.pmuesti1 = 0.0;
    }
    if !(truth(model.pmuesti2_Given)) {
        model.pmuesti2 = 0.0;
    }
    if !(truth(model.pmuesti3_Given)) {
        model.pmuesti3 = 0.0;
    }
    if !(truth(model.pnsubpsti1_Given)) {
        model.pnsubpsti1 = 0.0;
    }
    if !(truth(model.pnsubpsti2_Given)) {
        model.pnsubpsti2 = 0.0;
    }
    if !(truth(model.pnsubpsti3_Given)) {
        model.pnsubpsti3 = 0.0;
    }
    if !(truth(model.pcgso_Given)) {
        model.pcgso = 0.0;
    }
    if !(truth(model.pcgdo_Given)) {
        model.pcgdo = 0.0;
    }
    if !(truth(model.pjs0_Given)) {
        model.pjs0 = 0.0;
    }
    if !(truth(model.pjs0sw_Given)) {
        model.pjs0sw = 0.0;
    }
    if !(truth(model.pnj_Given)) {
        model.pnj = 0.0;
    }
    if !(truth(model.pcisbk_Given)) {
        model.pcisbk = 0.0;
    }
    if !(truth(model.pclm1_Given)) {
        model.pclm1 = 0.0;
    }
    if !(truth(model.pclm2_Given)) {
        model.pclm2 = 0.0;
    }
    if !(truth(model.pclm3_Given)) {
        model.pclm3 = 0.0;
    }
    if !(truth(model.pwfc_Given)) {
        model.pwfc = 0.0;
    }
    if !(truth(model.pgidl1_Given)) {
        model.pgidl1 = 0.0;
    }
    if !(truth(model.pgidl2_Given)) {
        model.pgidl2 = 0.0;
    }
    if !(truth(model.pgleak1_Given)) {
        model.pgleak1 = 0.0;
    }
    if !(truth(model.pgleak2_Given)) {
        model.pgleak2 = 0.0;
    }
    if !(truth(model.pgleak3_Given)) {
        model.pgleak3 = 0.0;
    }
    if !(truth(model.pgleak6_Given)) {
        model.pgleak6 = 0.0;
    }
    if !(truth(model.pglksd1_Given)) {
        model.pglksd1 = 0.0;
    }
    if !(truth(model.pglksd2_Given)) {
        model.pglksd2 = 0.0;
    }
    if !(truth(model.pglkb1_Given)) {
        model.pglkb1 = 0.0;
    }
    if !(truth(model.pglkb2_Given)) {
        model.pglkb2 = 0.0;
    }
    if !(truth(model.pnftrp_Given)) {
        model.pnftrp = 0.0;
    }
    if !(truth(model.pnfalp_Given)) {
        model.pnfalp = 0.0;
    }
    if !(truth(model.ppthrou_Given)) {
        model.ppthrou = 0.0;
    }
    if !(truth(model.pvdiffj_Given)) {
        model.pvdiffj = 0.0;
    }
    if !(truth(model.pibpc1_Given)) {
        model.pibpc1 = 0.0;
    }
    if !(truth(model.pibpc2_Given)) {
        model.pibpc2 = 0.0;
    }
    if !(truth(model.pcgbo_Given)) {
        model.pcgbo = 0.0;
    }
    if !(truth(model.pcvdsover_Given)) {
        model.pcvdsover = 0.0;
    }
    if !(truth(model.pfalph_Given)) {
        model.pfalph = 0.0;
    }
    if !(truth(model.pnpext_Given)) {
        model.pnpext = 0.0;
    }
    if !(truth(model.ppowrat_Given)) {
        model.ppowrat = 0.0;
    }
    if !(truth(model.prd_Given)) {
        model.prd = 0.0;
    }
    if !(truth(model.prd22_Given)) {
        model.prd22 = 0.0;
    }
    if !(truth(model.prd23_Given)) {
        model.prd23 = 0.0;
    }
    if !(truth(model.prd24_Given)) {
        model.prd24 = 0.0;
    }
    if !(truth(model.prdict1_Given)) {
        model.prdict1 = 0.0;
    }
    if !(truth(model.prdov13_Given)) {
        model.prdov13 = 0.0;
    }
    if !(truth(model.prdslp1_Given)) {
        model.prdslp1 = 0.0;
    }
    if !(truth(model.prdvb_Given)) {
        model.prdvb = 0.0;
    }
    if !(truth(model.prdvd_Given)) {
        model.prdvd = 0.0;
    }
    if !(truth(model.prdvg11_Given)) {
        model.prdvg11 = 0.0;
    }
    if !(truth(model.prs_Given)) {
        model.prs = 0.0;
    }
    if !(truth(model.prth0_Given)) {
        model.prth0 = 0.0;
    }
    if !(truth(model.pvover_Given)) {
        model.pvover = 0.0;
    }

    if truth(model.rd26_Given) {
        model.qovsm = model.rd26;
    }
    if truth(model.ldrift_Given) {
        model.ldrift2 = model.ldrift;
    }

    // For Symmetrical Device
    if truth(model.cosym) {
        if !(truth(model.rs_Given)) {
            model.rs = model.rd;
        }
        if !(truth(model.coovlps_Given)) {
            model.coovlps = model.coovlp;
        }
        if !(truth(model.novers_Given)) {
            model.novers = model.nover;
        }
        // if(!model->HSMHV_xld_Given   )
        // { model->HSMHV_xld  = model->HSMHV_xldld   ; }
        if !(truth(model.lover_Given)) {
            model.lover = model.loverld;
        }
        if !(truth(model.lovers_Given)) {
            model.lovers = model.loverld;
        }
        if !(truth(model.ldrift1s_Given)) {
            model.ldrift1s = model.ldrift1;
        }
        if !(truth(model.ldrift2s_Given)) {
            model.ldrift2s = model.ldrift2;
        }
        if !(truth(model.cgso_Given)) {
            model.cgso = model.cgdo;
            model.cgso_Given = model.cgdo_Given;
        }
    }

    if model.xqy > 0.0 && model.xqy < 1.0e-9 {
        // C2RS printf: fprintf ( stderr , "*** warning(HiSIMHV): XQY (%e[m]) is too small -> reset to 1nm.\n" , model.xqy )
        model.xqy = 1e-9;
    }
}

/// Binning and unit conversion of the instance parameters
/// (`HSMHVsetup`, instance part after the node allocation).
pub fn setup_binning(model: &Model, here: &mut Inst, pParam: &mut Binning, hereMKS: &mut HereMks) {
    let mut LG: f64 = 0.0;
    let mut WG: f64 = 0.0;
    let mut Lgate: f64 = 0.0;
    let mut Wgate: f64 = 0.0;
    let mut Lbin: f64 = 0.0;
    let mut Wbin: f64 = 0.0;
    let mut LWbin: f64 = 0.0;
    Lgate = here.l + model.xl;
    Wgate = here.w / here.nf + model.xw;
    LG = Lgate * C_m2um;
    WG = Wgate * C_m2um;
    Lbin = pow(LG, model.lbinn);
    Wbin = pow(WG, model.wbinn);
    LWbin = Lbin * Wbin;

    pParam.vmax = model.vmax + model.lvmax / Lbin + model.wvmax / Wbin + model.pvmax / LWbin;
    pParam.bgtmp1 =
        model.bgtmp1 + model.lbgtmp1 / Lbin + model.wbgtmp1 / Wbin + model.pbgtmp1 / LWbin;
    pParam.bgtmp2 =
        model.bgtmp2 + model.lbgtmp2 / Lbin + model.wbgtmp2 / Wbin + model.pbgtmp2 / LWbin;
    pParam.eg0 = model.eg0 + model.leg0 / Lbin + model.weg0 / Wbin + model.peg0 / LWbin;
    pParam.vfbover =
        model.vfbover + model.lvfbover / Lbin + model.wvfbover / Wbin + model.pvfbover / LWbin;
    pParam.nover = model.nover + model.lnover / Lbin + model.wnover / Wbin + model.pnover / LWbin;
    pParam.novers =
        model.novers + model.lnovers / Lbin + model.wnovers / Wbin + model.pnovers / LWbin;
    pParam.wl2 = model.wl2 + model.lwl2 / Lbin + model.wwl2 / Wbin + model.pwl2 / LWbin;
    pParam.vfbc = model.vfbc + model.lvfbc / Lbin + model.wvfbc / Wbin + model.pvfbc / LWbin;
    pParam.nsubc = model.nsubc + model.lnsubc / Lbin + model.wnsubc / Wbin + model.pnsubc / LWbin;
    pParam.nsubp = model.nsubp + model.lnsubp / Lbin + model.wnsubp / Wbin + model.pnsubp / LWbin;
    pParam.scp1 = model.scp1 + model.lscp1 / Lbin + model.wscp1 / Wbin + model.pscp1 / LWbin;
    pParam.scp2 = model.scp2 + model.lscp2 / Lbin + model.wscp2 / Wbin + model.pscp2 / LWbin;
    pParam.scp3 = model.scp3 + model.lscp3 / Lbin + model.wscp3 / Wbin + model.pscp3 / LWbin;
    pParam.sc1 = model.sc1 + model.lsc1 / Lbin + model.wsc1 / Wbin + model.psc1 / LWbin;
    pParam.sc2 = model.sc2 + model.lsc2 / Lbin + model.wsc2 / Wbin + model.psc2 / LWbin;
    pParam.sc3 = model.sc3 + model.lsc3 / Lbin + model.wsc3 / Wbin + model.psc3 / LWbin;
    pParam.pgd1 = model.pgd1 + model.lpgd1 / Lbin + model.wpgd1 / Wbin + model.ppgd1 / LWbin;
    pParam.pgd3 = model.pgd3 + model.lpgd3 / Lbin + model.wpgd3 / Wbin + model.ppgd3 / LWbin;
    pParam.ndep = model.ndep + model.lndep / Lbin + model.wndep / Wbin + model.pndep / LWbin;
    pParam.ninv = model.ninv + model.lninv / Lbin + model.wninv / Wbin + model.pninv / LWbin;
    pParam.muecb0 =
        model.muecb0 + model.lmuecb0 / Lbin + model.wmuecb0 / Wbin + model.pmuecb0 / LWbin;
    pParam.muecb1 =
        model.muecb1 + model.lmuecb1 / Lbin + model.wmuecb1 / Wbin + model.pmuecb1 / LWbin;
    pParam.mueph1 =
        model.mueph1 + model.lmueph1 / Lbin + model.wmueph1 / Wbin + model.pmueph1 / LWbin;
    pParam.vtmp = model.vtmp + model.lvtmp / Lbin + model.wvtmp / Wbin + model.pvtmp / LWbin;
    pParam.wvth0 = model.wvth0 + model.lwvth0 / Lbin + model.wwvth0 / Wbin + model.pwvth0 / LWbin;
    pParam.muesr1 =
        model.muesr1 + model.lmuesr1 / Lbin + model.wmuesr1 / Wbin + model.pmuesr1 / LWbin;
    pParam.muetmp =
        model.muetmp + model.lmuetmp / Lbin + model.wmuetmp / Wbin + model.pmuetmp / LWbin;
    pParam.sub1 = model.sub1 + model.lsub1 / Lbin + model.wsub1 / Wbin + model.psub1 / LWbin;
    pParam.sub2 = model.sub2 + model.lsub2 / Lbin + model.wsub2 / Wbin + model.psub2 / LWbin;
    pParam.svds = model.svds + model.lsvds / Lbin + model.wsvds / Wbin + model.psvds / LWbin;
    pParam.svbs = model.svbs + model.lsvbs / Lbin + model.wsvbs / Wbin + model.psvbs / LWbin;
    pParam.svgs = model.svgs + model.lsvgs / Lbin + model.wsvgs / Wbin + model.psvgs / LWbin;
    pParam.fn1 = model.fn1 + model.lfn1 / Lbin + model.wfn1 / Wbin + model.pfn1 / LWbin;
    pParam.fn2 = model.fn2 + model.lfn2 / Lbin + model.wfn2 / Wbin + model.pfn2 / LWbin;
    pParam.fn3 = model.fn3 + model.lfn3 / Lbin + model.wfn3 / Wbin + model.pfn3 / LWbin;
    pParam.fvbs = model.fvbs + model.lfvbs / Lbin + model.wfvbs / Wbin + model.pfvbs / LWbin;
    pParam.nsti = model.nsti + model.lnsti / Lbin + model.wnsti / Wbin + model.pnsti / LWbin;
    pParam.wsti = model.wsti + model.lwsti / Lbin + model.wwsti / Wbin + model.pwsti / LWbin;
    pParam.scsti1 =
        model.scsti1 + model.lscsti1 / Lbin + model.wscsti1 / Wbin + model.pscsti1 / LWbin;
    pParam.scsti2 =
        model.scsti2 + model.lscsti2 / Lbin + model.wscsti2 / Wbin + model.pscsti2 / LWbin;
    pParam.vthsti =
        model.vthsti + model.lvthsti / Lbin + model.wvthsti / Wbin + model.pvthsti / LWbin;
    pParam.muesti1 =
        model.muesti1 + model.lmuesti1 / Lbin + model.wmuesti1 / Wbin + model.pmuesti1 / LWbin;
    pParam.muesti2 =
        model.muesti2 + model.lmuesti2 / Lbin + model.wmuesti2 / Wbin + model.pmuesti2 / LWbin;
    pParam.muesti3 =
        model.muesti3 + model.lmuesti3 / Lbin + model.wmuesti3 / Wbin + model.pmuesti3 / LWbin;
    pParam.nsubpsti1 = model.nsubpsti1
        + model.lnsubpsti1 / Lbin
        + model.wnsubpsti1 / Wbin
        + model.pnsubpsti1 / LWbin;
    pParam.nsubpsti2 = model.nsubpsti2
        + model.lnsubpsti2 / Lbin
        + model.wnsubpsti2 / Wbin
        + model.pnsubpsti2 / LWbin;
    pParam.nsubpsti3 = model.nsubpsti3
        + model.lnsubpsti3 / Lbin
        + model.wnsubpsti3 / Wbin
        + model.pnsubpsti3 / LWbin;
    pParam.cgso = model.cgso + model.lcgso / Lbin + model.wcgso / Wbin + model.pcgso / LWbin;
    pParam.cgdo = model.cgdo + model.lcgdo / Lbin + model.wcgdo / Wbin + model.pcgdo / LWbin;
    pParam.js0 = model.js0 + model.ljs0 / Lbin + model.wjs0 / Wbin + model.pjs0 / LWbin;
    pParam.js0sw = model.js0sw + model.ljs0sw / Lbin + model.wjs0sw / Wbin + model.pjs0sw / LWbin;
    pParam.nj = model.nj + model.lnj / Lbin + model.wnj / Wbin + model.pnj / LWbin;
    pParam.cisbk = model.cisbk + model.lcisbk / Lbin + model.wcisbk / Wbin + model.pcisbk / LWbin;
    pParam.clm1 = model.clm1 + model.lclm1 / Lbin + model.wclm1 / Wbin + model.pclm1 / LWbin;
    pParam.clm2 = model.clm2 + model.lclm2 / Lbin + model.wclm2 / Wbin + model.pclm2 / LWbin;
    pParam.clm3 = model.clm3 + model.lclm3 / Lbin + model.wclm3 / Wbin + model.pclm3 / LWbin;
    pParam.wfc = model.wfc + model.lwfc / Lbin + model.wwfc / Wbin + model.pwfc / LWbin;
    pParam.gidl1 = model.gidl1 + model.lgidl1 / Lbin + model.wgidl1 / Wbin + model.pgidl1 / LWbin;
    pParam.gidl2 = model.gidl2 + model.lgidl2 / Lbin + model.wgidl2 / Wbin + model.pgidl2 / LWbin;
    pParam.gleak1 =
        model.gleak1 + model.lgleak1 / Lbin + model.wgleak1 / Wbin + model.pgleak1 / LWbin;
    pParam.gleak2 =
        model.gleak2 + model.lgleak2 / Lbin + model.wgleak2 / Wbin + model.pgleak2 / LWbin;
    pParam.gleak3 =
        model.gleak3 + model.lgleak3 / Lbin + model.wgleak3 / Wbin + model.pgleak3 / LWbin;
    pParam.gleak6 =
        model.gleak6 + model.lgleak6 / Lbin + model.wgleak6 / Wbin + model.pgleak6 / LWbin;
    pParam.glksd1 =
        model.glksd1 + model.lglksd1 / Lbin + model.wglksd1 / Wbin + model.pglksd1 / LWbin;
    pParam.glksd2 =
        model.glksd2 + model.lglksd2 / Lbin + model.wglksd2 / Wbin + model.pglksd2 / LWbin;
    pParam.glkb1 = model.glkb1 + model.lglkb1 / Lbin + model.wglkb1 / Wbin + model.pglkb1 / LWbin;
    pParam.glkb2 = model.glkb2 + model.lglkb2 / Lbin + model.wglkb2 / Wbin + model.pglkb2 / LWbin;
    pParam.nftrp = model.nftrp + model.lnftrp / Lbin + model.wnftrp / Wbin + model.pnftrp / LWbin;
    pParam.nfalp = model.nfalp + model.lnfalp / Lbin + model.wnfalp / Wbin + model.pnfalp / LWbin;
    pParam.pthrou =
        model.pthrou + model.lpthrou / Lbin + model.wpthrou / Wbin + model.ppthrou / LWbin;
    pParam.vdiffj =
        model.vdiffj + model.lvdiffj / Lbin + model.wvdiffj / Wbin + model.pvdiffj / LWbin;
    pParam.ibpc1 = model.ibpc1 + model.libpc1 / Lbin + model.wibpc1 / Wbin + model.pibpc1 / LWbin;
    pParam.ibpc2 = model.ibpc2 + model.libpc2 / Lbin + model.wibpc2 / Wbin + model.pibpc2 / LWbin;
    pParam.cgbo = model.cgbo + model.lcgbo / Lbin + model.wcgbo / Wbin + model.pcgbo / LWbin;
    pParam.cvdsover =
        model.cvdsover + model.lcvdsover / Lbin + model.wcvdsover / Wbin + model.pcvdsover / LWbin;
    pParam.falph = model.falph + model.lfalph / Lbin + model.wfalph / Wbin + model.pfalph / LWbin;
    pParam.npext = model.npext + model.lnpext / Lbin + model.wnpext / Wbin + model.pnpext / LWbin;
    pParam.powrat =
        model.powrat + model.lpowrat / Lbin + model.wpowrat / Wbin + model.ppowrat / LWbin;
    pParam.rd = model.rd + model.lrd / Lbin + model.wrd / Wbin + model.prd / LWbin;
    pParam.rd22 = model.rd22 + model.lrd22 / Lbin + model.wrd22 / Wbin + model.prd22 / LWbin;
    pParam.rd23 = model.rd23 + model.lrd23 / Lbin + model.wrd23 / Wbin + model.prd23 / LWbin;
    pParam.rd24 = model.rd24 + model.lrd24 / Lbin + model.wrd24 / Wbin + model.prd24 / LWbin;
    pParam.rdict1 =
        model.rdict1 + model.lrdict1 / Lbin + model.wrdict1 / Wbin + model.prdict1 / LWbin;
    pParam.rdov13 =
        model.rdov13 + model.lrdov13 / Lbin + model.wrdov13 / Wbin + model.prdov13 / LWbin;
    pParam.rdslp1 =
        model.rdslp1 + model.lrdslp1 / Lbin + model.wrdslp1 / Wbin + model.prdslp1 / LWbin;
    pParam.rdvb = model.rdvb + model.lrdvb / Lbin + model.wrdvb / Wbin + model.prdvb / LWbin;
    pParam.rdvd = model.rdvd + model.lrdvd / Lbin + model.wrdvd / Wbin + model.prdvd / LWbin;
    pParam.rdvg11 =
        model.rdvg11 + model.lrdvg11 / Lbin + model.wrdvg11 / Wbin + model.prdvg11 / LWbin;
    pParam.rs = model.rs + model.lrs / Lbin + model.wrs / Wbin + model.prs / LWbin;
    pParam.rth0 = model.rth0 + model.lrth0 / Lbin + model.wrth0 / Wbin + model.prth0 / LWbin;
    pParam.vover = model.vover + model.lvover / Lbin + model.wvover / Wbin + model.pvover / LWbin;
    // -----------------------------------------------------------*
    // * Range check of model parameters
    // *-----------------
    if pParam.cgbo < 0.0 {
        // C2RS printf: printf ( "warning(HiSIMHV): %s = %e\n" , "CGBO" , pParam.cgbo )
        // C2RS printf: printf ( "warning(HiSIMHV): The model parameter %s must not be less than %s.\n" , "CGBO" , "0.0" )
    }

    // -----------------------------------------------------------*
    // * Change unit into MKS for instance parameters.
    // *-----------------

    hereMKS.nsubcdfm = here.nsubcdfm / C_cm2m_p3;
    hereMKS.subld2 = here.subld2 * C_m2cm;

    pParam.nsubc = pParam.nsubc / C_cm2m_p3;
    pParam.nsubp = pParam.nsubp / C_cm2m_p3;
    pParam.nsti = pParam.nsti / C_cm2m_p3;
    pParam.nover = pParam.nover / C_cm2m_p3;
    pParam.novers = pParam.novers / C_cm2m_p3;
    pParam.nsubpsti1 = pParam.nsubpsti1 / C_m2cm;
    pParam.muesti1 = pParam.muesti1 / C_m2cm;
    pParam.ndep = pParam.ndep / C_m2cm;
    pParam.ninv = pParam.ninv / C_m2cm;

    pParam.vmax = pParam.vmax / C_m2cm;
    pParam.wfc = pParam.wfc * C_m2cm_p2;
    pParam.glksd1 = pParam.glksd1 / C_m2cm;
    pParam.glksd2 = pParam.glksd2 * C_m2cm;
    pParam.gleak2 = pParam.gleak2 * C_m2cm;
    pParam.glkb2 = pParam.glkb2 * C_m2cm;
    pParam.fn2 = pParam.fn2 * C_m2cm;
    pParam.gidl1 = pParam.gidl1 / C_m2cm_p1o2;
    pParam.gidl2 = pParam.gidl2 * C_m2cm;
    pParam.nfalp = pParam.nfalp / C_m2cm;
    pParam.nftrp = pParam.nftrp * C_m2cm_p2;

    pParam.npext = pParam.npext / C_cm2m_p3;
    pParam.rd22 = pParam.rd22 / C_m2cm;
    pParam.rd23 = pParam.rd23 / C_m2cm;
    pParam.rd24 = pParam.rd24 / C_m2cm;
    pParam.rdvd = pParam.rdvd / C_m2cm;
    pParam.rth0 = pParam.rth0 / C_m2cm;
    //    hereMKS->HSMHV_muecb0    = pParam->HSMHV_muecb0 * C_m2cm_p2 ;
    //    hereMKS->HSMHV_muecb1    = pParam->HSMHV_muecb1 * C_m2cm_p2 ;
    //    hereMKS->HSMHV_muesr1    = pParam->HSMHV_muesr1 * C_m2cm_p2 ;
    //    hereMKS->HSMHV_mueph1    = pParam->HSMHV_mueph1 * C_m2cm_p2 ;

    pParam.vfbover = -pParam.vfbover;
    // For Backward compatibility
}

/// Unit conversion of the model parameters (`HSMHVsetup`, end).
pub fn setup_mks(model: &mut Model, modelMKS: &mut ModelMks) {
    // -----------------------------------------------------------*
    // * Range check of model parameters
    // *-----------------
    if model.tox <= 0.0 {
        // C2RS printf: printf ( "warning(HiSIMHV): TOX = %e\n " , model.tox )
        // C2RS printf: printf ( "warning(HiSIMHV): The model parameter TOX must be positive.\n" )
    }
    if model.xqy != 0.0 {}

    // -----------------------------------------------------------*
    // * Change units into MKS.
    // *-----------------

    modelMKS.vmax = model.vmax / C_m2cm;
    modelMKS.ll = model.ll / pow(C_m2cm, model.lln);
    modelMKS.wl = model.wl / pow(C_m2cm, model.wln);
    modelMKS.svgsl = model.svgsl / pow(C_m2cm, model.svgslp);
    modelMKS.svgsw = model.svgsw / pow(C_m2cm, model.svgswp);
    modelMKS.svbsl = model.svbsl / pow(C_m2cm, model.svbslp);
    modelMKS.slgl = model.slgl / pow(C_m2cm, model.slglp);
    modelMKS.sub1l = model.sub1l / pow(C_m2cm, model.sub1lp);
    modelMKS.slg = model.slg / C_m2cm;
    modelMKS.sub2l = model.sub2l / C_m2cm;
    modelMKS.subld2 = model.subld2 * C_m2cm;
    modelMKS.rdtemp1 = model.rdtemp1 / C_m2cm;
    modelMKS.rdtemp2 = model.rdtemp2 / C_m2cm;
    modelMKS.rdvdtemp1 = model.rdvdtemp1 / C_m2cm;
    modelMKS.rdvdtemp2 = model.rdvdtemp2 / C_m2cm;
    modelMKS.nsubsub = model.nsubsub / C_cm2m_p3;
    modelMKS.nsubpsti1 = model.nsubpsti1 / C_m2cm;
    modelMKS.muesti1 = model.muesti1 / C_m2cm;
    modelMKS.wfc = model.wfc * C_m2cm_p2;
    modelMKS.glksd1 = model.glksd1 / C_m2cm;
    modelMKS.glksd2 = model.glksd2 * C_m2cm;
    modelMKS.glksd3 = model.glksd3 * C_m2cm;
    modelMKS.gleak2 = model.gleak2 * C_m2cm;
    modelMKS.gleak4 = model.gleak4 * C_m2cm;
    modelMKS.gleak5 = model.gleak5 * C_m2cm;
    modelMKS.gleak7 = model.gleak7 / C_m2cm_p2;
    modelMKS.glkb2 = model.glkb2 * C_m2cm;
    modelMKS.fn2 = model.fn2 * C_m2cm;
    modelMKS.gidl1 = model.gidl1 / C_m2cm_p1o2;
    modelMKS.gidl2 = model.gidl2 * C_m2cm;
    modelMKS.nfalp = model.nfalp / C_m2cm;
    modelMKS.nftrp = model.nftrp * C_m2cm_p2;
    modelMKS.cit = model.cit * C_m2cm_p2;
    modelMKS.ovslp = model.ovslp / C_m2cm;
    modelMKS.dly3 = model.dly3 / C_m2cm_p2;
    modelMKS.cth0 = model.cth0 * C_m2cm;
    //   modelMKS->HSMHV_muecb0    = model->HSMHV_muecb0    * C_cm2m_p2 ;
    //   modelMKS->HSMHV_muecb1    = model->HSMHV_muecb1    * C_cm2m_p2 ;
    //   modelMKS->HSMHV_muesr1    = model->HSMHV_muesr1    * C_cm2m_p2 ;
    //   modelMKS->HSMHV_mueph1    = model->HSMHV_mueph1    * C_cm2m_p2 ;

    // -----------------------------------------------------------*
    // * Change unit into Kelvin.
    // *-----------------
    model.ktnom = model.tnom + 273.15;
    // [C] -> [K]
}
