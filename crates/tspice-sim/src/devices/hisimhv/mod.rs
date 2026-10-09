//! HiSIM_HV high-voltage MOSFET (LTspice level 73).
//!
//! A translation of HiSIM_HV 1.2.1 (model parameter version 1.21), as
//! distributed with ngspice (src/spicelib/devices/hisimhv, 2011), whose
//! model files carry this notice:
//!
//! > HiSIM (Hiroshima University STARC IGFET Model)
//! > Copyright (C) 2010 Hiroshima University & STARC
//! > MODEL NAME : HiSIM_HV ( VERSION : 1  SUBVERSION : 2  REVISION : 1 )
//! > Model Parameter VERSION : 1.21
//! > released by Hiroshima University & Semiconductor Technology Academic
//! > Research Center (STARC)
//!
//! > The HiSIM_HV source code, and all copyrights, trade secrets or other
//! > intellectual property rights in and to the source code, is owned by
//! > Hiroshima University and/or STARC.
//!
//! The HiSIM_HV Distribution Statement and Copyright Notice grants a
//! worldwide, royalty-free, sub-licensable, perpetual, irrevocable license
//! to make, use, copy, modify, redistribute and incorporate HiSIM_HV
//! intellectual property, subject to these conditions: HiSIM_HV is offered
//! "as is" without warranty; a licensee may not charge an end user a fee for
//! the HiSIM_HV source code by itself (fees for alterations, additions or
//! maintenance are allowed); products containing HiSIM_HV acknowledge
//! Hiroshima University and STARC as its developers, using the copyright
//! notice above; licensees comply with export obligations; and licensees
//! do not assert patents required to implement HiSIM_HV against others
//! implementing the standard. The SPICE interface code (setup, load,
//! small-signal) comes from the same ngspice directory (BSD-licensed
//! Berkeley SPICE3 framework).
//!
//! * [`defs`]: structures and parameter tables (`hsmhvdef.h`, `hsmhv.c`,
//!   `hsmhvmpar.c`, `hsmhvpar.c`), generated;
//! * [`setup`]: defaults, binning, unit conversion (`hsmhvset.c`);
//! * [`temp`]: temperature dependence (`hsmhvtemp.c`, `hsmhvtemp_eval.h`);
//! * [`eval`]: the model equations (`hsmhveval.c`, `hsmhveval_qover.h`);
//! * [`load`]: limiting, integration and stamping (`hsmhvld.c`);
//! * [`acld`]: small signal (`hsmhvacld.c`);
//! * [`util`]: the macro functions.
//!
//! Not included: device bypass and the predictor. LTspice writes no terminal currents for level 73.

pub mod acld;
pub mod defs;
pub mod eval;
pub mod load;
pub mod setup;
pub mod temp;
pub mod util;

use tspice_netlist::circuit::{Element, Model as NetModel};

use super::{DeviceGroup, has_flag, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, SimParams, TruncCtx, UnknownAlloc,
};
pub use defs::H;
use defs::{Binning, HereMks, Inst, Model, ModelMks};

#[derive(Debug, Clone)]
struct Dev {
    name: String,
    model: Box<Model>,
    mks: Box<ModelMks>,
    here: Box<Inst>,
    pp: Box<Binning>,
    hmks: Box<HereMks>,
    h: H,
    nodes: Vec<usize>,
}

#[derive(Debug, Default)]
pub struct HisimHvGroup {
    devs: Vec<Dev>,
}

/// LTspice's canonical parameter names that differ from HiSIM_HV's.
const NAME_MAP: &[(&str, &str)] = &[("t_measured", "tnom")];

impl HisimHvGroup {
    pub fn add(
        &mut self,
        e: &Element,
        nm: Option<&NetModel>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        if e.nodes.len() < 4 {
            return Err(SimError::Setup(format!("{}: MOSFET needs 4 nodes", e.name)));
        }
        let mut model = Model::default();
        let pmos = nm.is_some_and(|m| m.kind.eq_ignore_ascii_case("pmos"));
        model.r#type = if pmos { -1.0 } else { 1.0 };
        model.type_Given = true;
        if let Some(m) = nm {
            for (k, v) in &m.params {
                let k = super::bsim3::berkeley_name(NAME_MAP, k);
                if k == "level" || k == "nmos" || k == "pmos" {
                    continue;
                }
                model.set(k, *v);
            }
        }
        if !model.tnom_Given {
            model.tnom = p.tnom;
        }
        setup::setup_model(&mut model);
        let mut here = Inst::default();
        for (k, v) in &e.params {
            let k = k.to_ascii_lowercase();
            if k == "m" {
                here.m = *v;
                here.m_Given = true;
                continue;
            }
            here.set(&k, *v);
        }
        if has_flag(e, "off") {
            here.off = 1.0;
        }
        inst_defaults(&model, &mut here);
        // RD = 0 with a drain resistance from RDVD/RSH becomes 1e-50 before
        // the binned parameters are computed, so the drift resistance terms
        // that scale with pParam.rd > 0 stay on (oracle, coverage hisimhv_dc
        // Mrd0: rd=0 gives the rd=1e-50 currents)
        {
            let c_m2um = 1.0e6;
            let t2 = (here.ldrift1 * model.rdslp1 * c_m2um + model.rdict1)
                * (here.ldrift2 * model.rdslp2 * c_m2um + model.rdict2);
            let rd = model.rsh * here.nrd * here.nf + (model.rd + model.rdvd) * t2;
            if (model.corsrd == 1.0 || model.corsrd == 3.0) && rd > 0.0 && model.rd == 0.0 {
                model.rd = 1e-50;
            }
        }
        here.name_s = e.name.clone();
        let mut mks = ModelMks::default();
        let mut pp = Binning::default();
        let mut hmks = HereMks::default();
        setup::setup_binning(&model, &mut here, &mut pp, &mut hmks);
        setup::setup_mks(&mut model, &mut mks);
        temp::temp_model(&mut model);
        temp::temp_inst(
            &model,
            &mks,
            &mut here,
            &mut pp,
            &mut hmks,
            p.temp + super::junction::CTOK,
        )
        .map_err(|m| SimError::Setup(format!("{}: {m}", e.name)))?;
        self.devs.push(Dev {
            name: e.name.clone(),
            model: Box::new(model),
            mks: Box::new(mks),
            here: Box::new(here),
            pp: Box::new(pp),
            hmks: Box::new(hmks),
            h: H::default(),
            nodes: e.nodes.iter().map(|n| *n as usize).collect(),
        });
        Ok(())
    }
}

/// Instance defaults (`HSMHVsetup`, instance part before the nodes).
fn inst_defaults(model: &Model, here: &mut Inst) {
    macro_rules! dflt {
        ($f:ident, $g:ident, $v:expr) => {
            if !here.$g {
                here.$f = $v;
            }
        };
    }
    dflt!(coselfheat, coselfheat_Given, model.coselfheat);
    dflt!(cosubnode, cosubnode_Given, model.cosubnode);
    dflt!(l, l_Given, 2.0e-6);
    dflt!(w, w_Given, 5.0e-6);
    dflt!(ad, ad_Given, 0.0);
    dflt!(r#as, as_Given, 0.0);
    dflt!(pd, pd_Given, 0.0);
    dflt!(ps, ps_Given, 0.0);
    dflt!(nrd, nrd_Given, 1.0);
    dflt!(nrs, nrs_Given, 1.0);
    dflt!(ngcon, ngcon_Given, 1.0);
    dflt!(xgw, xgw_Given, 0.0);
    dflt!(xgl, xgl_Given, 0.0);
    dflt!(nf, nf_Given, 1.0);
    dflt!(sa, sa_Given, 0.0);
    dflt!(sb, sb_Given, 0.0);
    dflt!(sd, sd_Given, 0.0);
    dflt!(dtemp, dtemp_Given, 0.0);
    dflt!(icVBS, icVBS_Given, 0.0);
    dflt!(icVDS, icVDS_Given, 0.0);
    dflt!(icVGS, icVGS_Given, 0.0);
    if !here.corbnet_Given || (here.corbnet != 0.0 && here.corbnet != 1.0) {
        here.corbnet = model.corbnet;
    }
    dflt!(rbdb, rbdb_Given, model.rbdb);
    dflt!(rbsb, rbsb_Given, model.rbsb);
    dflt!(rbpb, rbpb_Given, model.rbpb);
    dflt!(rbps, rbps_Given, model.rbps);
    dflt!(rbpd, rbpd_Given, model.rbpd);
    if !here.corg_Given || (here.corg != 0.0 && here.corg != 1.0) {
        here.corg = model.corg;
    }
    dflt!(m, m_Given, 1.0);
    dflt!(subld1, subld1_Given, model.subld1);
    dflt!(subld2, subld2_Given, model.subld2);
    dflt!(lovers, lovers_Given, model.lovers);
    if here.lover_Given {
        here.lovers = here.lover;
    }
    dflt!(loverld, loverld_Given, model.loverld);
    dflt!(ldrift1, ldrift1_Given, model.ldrift1);
    dflt!(ldrift2, ldrift2_Given, model.ldrift2);
    dflt!(ldrift1s, ldrift1s_Given, model.ldrift1s);
    dflt!(ldrift2s, ldrift2s_Given, model.ldrift2s);
    if model.cosym != 0.0 {
        if !here.lovers_Given && !model.lovers_Given {
            here.lovers = here.loverld;
        }
        here.lover = here.lovers;
        if !here.ldrift1s_Given && !model.ldrift1s_Given {
            here.ldrift1s = here.ldrift1;
        }
        if !here.ldrift2s_Given && !model.ldrift2s_Given {
            here.ldrift2s = here.ldrift2;
        }
    }
}

impl DeviceGroup for HisimHvGroup {
    fn kind(&self) -> &'static str {
        "M"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let model = &mut d.model;
            let here = &mut d.here;
            let name = d.name.clone();
            let n = &d.nodes;
            here.dNode = n[0];
            here.gNode = n[1];
            here.sNode = n[2];
            here.bNode = n[3];
            // 5th/6th terminals: substrate and temperature
            here.subNode = n.get(4).copied().unwrap_or(0);
            here.tempNode = n.get(5).copied().unwrap_or(0);
            let c_m2um = 1.0e6;
            let t2 = (here.ldrift1 * model.rdslp1 * c_m2um + model.rdict1)
                * (here.ldrift2 * model.rdslp2 * c_m2um + model.rdict2);
            let rd = model.rsh * here.nrd * here.nf + (model.rd + model.rdvd) * t2;
            if (model.corsrd == 1.0 || model.corsrd == 3.0) && rd > 0.0 {
                if model.rd == 0.0 {
                    model.rd = 1e-50;
                }
                here.dNodePrime = a.internal_node(format!("{name}#drain"));
            } else {
                here.dNodePrime = here.dNode;
            }
            let t2 = (here.ldrift1s * model.rdslp1 * c_m2um + model.rdict1)
                * (here.ldrift2s * model.rdslp2 * c_m2um + model.rdict2);
            let rs = model.rsh * here.nrs * here.nf + model.rs * t2;
            if (model.corsrd == 1.0 || model.corsrd == 3.0) && rs > 0.0 {
                here.sNodePrime = a.internal_node(format!("{name}#source"));
            } else {
                here.sNodePrime = here.sNode;
            }
            if here.corg == 1.0 && model.rshg > 0.0 {
                here.gNodePrime = a.internal_node(format!("{name}#gate"));
            } else {
                here.gNodePrime = here.gNode;
            }
            if here.corbnet == 1.0 {
                here.dbNode = a.internal_node(format!("{name}#dbody"));
                here.bNodePrime = a.internal_node(format!("{name}#body"));
                here.sbNode = a.internal_node(format!("{name}#sbody"));
            } else {
                here.dbNode = here.bNode;
                here.bNodePrime = here.bNode;
                here.sbNode = here.bNode;
            }
            // 5th node is the temperature node if COSUBNODE=0
            if here.cosubnode == 0.0 && here.subNode > 0 && here.tempNode == 0 {
                here.tempNode = here.subNode;
                here.subNode = 0;
            }
            if here.coselfheat > 0.0 && here.tempNode == 0 {
                here.tempNode = a.internal_node(format!("{name}#temp"));
            }
            if here.coselfheat <= 0.0 {
                here.tempNode = 0;
            }
            // NQS (CONQS=1): the carrier charges are two extra unknowns
            // (hsmhvset.c `qi_nqs`, `qb_nqs`)
            if model.conqs != 0.0 {
                here.qiNode = a.internal_node(format!("{name}#qi_nqs"));
                here.qbNode = a.internal_node(format!("{name}#qb_nqs"));
            }
            // the NQS states follow the 29 QS ones (hsmhvdef.h `HSMHVqi_nqs` = +30 .. +33)
            let base = a.states(if model.conqs != 0.0 {
                34
            } else {
                defs::NUM_STATES
            });
            here.set_states(base);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let i = &*d.here;
            d.h = H {
                BPbPtr: m.entry(i.bNodePrime, i.bNode),
                BPbpPtr: m.entry(i.bNodePrime, i.bNodePrime),
                BPdPtr: m.entry(i.bNodePrime, i.dNode),
                BPdbPtr: m.entry(i.bNodePrime, i.dbNode),
                BPdpPtr: m.entry(i.bNodePrime, i.dNodePrime),
                BPgpPtr: m.entry(i.bNodePrime, i.gNodePrime),
                BPqbPtr: m.entry(i.bNodePrime, i.qbNode),
                BPsbPtr: m.entry(i.bNodePrime, i.sbNode),
                BPspPtr: m.entry(i.bNodePrime, i.sNodePrime),
                BPtempPtr: m.entry(i.bNodePrime, i.tempNode),
                BbPtr: m.entry(i.bNode, i.bNode),
                BbpPtr: m.entry(i.bNode, i.bNodePrime),
                DBbpPtr: m.entry(i.dbNode, i.bNodePrime),
                DBdPtr: m.entry(i.dbNode, i.dNode),
                DBdbPtr: m.entry(i.dbNode, i.dbNode),
                DBtempPtr: m.entry(i.dbNode, i.tempNode),
                DPbpPtr: m.entry(i.dNodePrime, i.bNodePrime),
                DPdPtr: m.entry(i.dNodePrime, i.dNode),
                DPdpPtr: m.entry(i.dNodePrime, i.dNodePrime),
                DPgpPtr: m.entry(i.dNodePrime, i.gNodePrime),
                DPqiPtr: m.entry(i.dNodePrime, i.qiNode),
                DPsPtr: m.entry(i.dNodePrime, i.sNode),
                DPspPtr: m.entry(i.dNodePrime, i.sNodePrime),
                DPsubPtr: m.entry(i.dNodePrime, i.subNode),
                DPtempPtr: m.entry(i.dNodePrime, i.tempNode),
                DbpPtr: m.entry(i.dNode, i.bNodePrime),
                DdPtr: m.entry(i.dNode, i.dNode),
                DdbPtr: m.entry(i.dNode, i.dbNode),
                DdpPtr: m.entry(i.dNode, i.dNodePrime),
                DgpPtr: m.entry(i.dNode, i.gNodePrime),
                DsPtr: m.entry(i.dNode, i.sNode),
                DsubPtr: m.entry(i.dNode, i.subNode),
                DtempPtr: m.entry(i.dNode, i.tempNode),
                GPbpPtr: m.entry(i.gNodePrime, i.bNodePrime),
                GPdPtr: m.entry(i.gNodePrime, i.dNode),
                GPdpPtr: m.entry(i.gNodePrime, i.dNodePrime),
                GPgPtr: m.entry(i.gNodePrime, i.gNode),
                GPgpPtr: m.entry(i.gNodePrime, i.gNodePrime),
                GPqbPtr: m.entry(i.gNodePrime, i.qbNode),
                GPqiPtr: m.entry(i.gNodePrime, i.qiNode),
                GPsPtr: m.entry(i.gNodePrime, i.sNode),
                GPspPtr: m.entry(i.gNodePrime, i.sNodePrime),
                GPtempPtr: m.entry(i.gNodePrime, i.tempNode),
                GgPtr: m.entry(i.gNode, i.gNode),
                GgpPtr: m.entry(i.gNode, i.gNodePrime),
                QBbpPtr: m.entry(i.qbNode, i.bNodePrime),
                QBdpPtr: m.entry(i.qbNode, i.dNodePrime),
                QBgpPtr: m.entry(i.qbNode, i.gNodePrime),
                QBqbPtr: m.entry(i.qbNode, i.qbNode),
                QBspPtr: m.entry(i.qbNode, i.sNodePrime),
                QBtempPtr: m.entry(i.qbNode, i.tempNode),
                QIbpPtr: m.entry(i.qiNode, i.bNodePrime),
                QIdpPtr: m.entry(i.qiNode, i.dNodePrime),
                QIgpPtr: m.entry(i.qiNode, i.gNodePrime),
                QIqiPtr: m.entry(i.qiNode, i.qiNode),
                QIspPtr: m.entry(i.qiNode, i.sNodePrime),
                QItempPtr: m.entry(i.qiNode, i.tempNode),
                SBbpPtr: m.entry(i.sbNode, i.bNodePrime),
                SBsPtr: m.entry(i.sbNode, i.sNode),
                SBsbPtr: m.entry(i.sbNode, i.sbNode),
                SBtempPtr: m.entry(i.sbNode, i.tempNode),
                SPbpPtr: m.entry(i.sNodePrime, i.bNodePrime),
                SPdPtr: m.entry(i.sNodePrime, i.dNode),
                SPdpPtr: m.entry(i.sNodePrime, i.dNodePrime),
                SPgpPtr: m.entry(i.sNodePrime, i.gNodePrime),
                SPqiPtr: m.entry(i.sNodePrime, i.qiNode),
                SPsPtr: m.entry(i.sNodePrime, i.sNode),
                SPspPtr: m.entry(i.sNodePrime, i.sNodePrime),
                SPsubPtr: m.entry(i.sNodePrime, i.subNode),
                SPtempPtr: m.entry(i.sNodePrime, i.tempNode),
                SbpPtr: m.entry(i.sNode, i.bNodePrime),
                SdPtr: m.entry(i.sNode, i.dNode),
                SgpPtr: m.entry(i.sNode, i.gNodePrime),
                SsPtr: m.entry(i.sNode, i.sNode),
                SsbPtr: m.entry(i.sNode, i.sbNode),
                SspPtr: m.entry(i.sNode, i.sNodePrime),
                SsubPtr: m.entry(i.sNode, i.subNode),
                StempPtr: m.entry(i.sNode, i.tempNode),
                TempbpPtr: m.entry(i.tempNode, i.bNodePrime),
                TempdPtr: m.entry(i.tempNode, i.dNode),
                TempdpPtr: m.entry(i.tempNode, i.dNodePrime),
                TempgpPtr: m.entry(i.tempNode, i.gNodePrime),
                TempsPtr: m.entry(i.tempNode, i.sNode),
                TempspPtr: m.entry(i.tempNode, i.sNodePrime),
                TemptempPtr: m.entry(i.tempNode, i.tempNode),
                ..H::default()
            };
        }
        Ok(())
    }
    fn load(&mut self, ck: &mut LoadCtx) {
        for d in &mut self.devs {
            if let Err(e) = load::load(&d.model, &d.mks, &mut d.here, &mut d.pp, &d.hmks, &d.h, ck)
            {
                // an unacceptable bias: count the iteration as unconverged
                let _ = e;
                ck.noncon += 1;
            }
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        for d in &self.devs {
            acld::ac_load(&d.model, &d.here, &d.h, ck.omega, ck.mat);
        }
    }
    /// Noise sources of `hsmhvnoi.c` (the densities already include the
    /// instance multiplier).
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        for d in &self.devs {
            let (model, here) = (&*d.model, &*d.here);
            let mut ttemp = c.p.temp + super::junction::CTOK;
            if here.dtemp_Given {
                ttemp += here.dtemp;
            }
            if here.s_deltemp != 0 {
                ttemp += c.st.s[0][here.s_deltemp];
            }
            let kt4 = 4.0 * util::C_KB * ttemp;
            let mut push = |part: &'static str, a: usize, b: usize, psd: f64| {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part,
                    port: NoisePort::Current(a, b),
                    psd,
                })
            };
            let rsrd = model.corsrd == 1.0 || model.corsrd == 3.0;
            let (dp, sp) = (here.dNodePrime, here.sNodePrime);
            push(
                "rd",
                dp,
                here.dNode,
                if rsrd {
                    kt4 * here.drainConductance
                } else {
                    0.0
                },
            );
            push(
                "rs",
                sp,
                here.sNode,
                if rsrd {
                    kt4 * here.sourceConductance
                } else {
                    0.0
                },
            );
            let on = model.noise == 1.0;
            push("id", dp, sp, if on { kt4 * here.noithrml } else { 0.0 });
            let f = c.freq;
            push(
                "1ovf",
                dp,
                sp,
                if on && f > 0.0 {
                    here.noiflick / f.powf(model.falph)
                } else {
                    0.0
                },
            );
            push(
                "ign",
                dp,
                sp,
                if on {
                    here.noiigate * here.noicross * here.noicross * f * f
                } else {
                    0.0
                },
            );
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            let h = &d.here;
            for q in [h.s_qb, h.s_qg, h.s_qd] {
                dt = dt.min(c.charge_step(q));
            }
        }
        dt
    }
    fn set_temp(&mut self, t: f64, _p: &SimParams) {
        for d in &mut self.devs {
            let _ = temp::temp_inst(
                &d.model,
                &d.mks,
                &mut d.here,
                &mut d.pp,
                &mut d.hmks,
                t + super::junction::CTOK,
            );
        }
    }
}

/// Per-instance multiplier (LTspice's `m`) is HiSIM_HV's own `M`.
pub fn supports_level(level: f64) -> bool {
    level == 73.0
}

#[allow(dead_code)]
fn _unused(_: Option<f64>) {
    let _ = param;
}
