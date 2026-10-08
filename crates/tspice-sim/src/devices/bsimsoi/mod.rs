//! BSIMSOI 3.2 SOI MOSFET (LTspice level 9).
//!
//! The model equations are a translation of the Berkeley BSIMSOI 3.2
//! reference implementation (UC Berkeley BSIM Research Group, release
//! 02/24/04 by Hui Wan; authors Samuel Fung, Dennis Sinitsky, Stephen Tang,
//! Pin Su, Weidong Liu, Jan Feng, Wei Jin and Hui Wan; source archive
//! `bsimsoi3p2.zip` from https://www.bsim.berkeley.edu/models/bsimsoi/).
//!
//! Copyright 1990 Regents of the University of California. All rights
//! reserved.
//!
//! Terms of use (the BSIMSOI `BsimTerms_use` file, reproduced as the
//! terms require): the software is distributed as is, completely without
//! warranty or service support; the University of California and its
//! employees are not liable for the condition or performance of the
//! software. The University owns the copyright but shall not be liable for
//! any infringement of copyright or other proprietary rights brought by
//! third parties against the users of the software. The University of
//! California hereby disclaims all implied warranties. The University of
//! California grants the users the right to modify, copy, and redistribute
//! the software and documentation, both within the user's organization and
//! externally, subject to the following restrictions: (1) the users agree
//! not to charge for the University of California code itself but may
//! charge for additions, extensions, or support; (2) in any product based
//! on the software, the users agree to acknowledge the UC Berkeley BSIM
//! Research Group that developed the software, and this acknowledgment
//! shall appear in the product documentation; (3) the users agree to obey
//! all U.S. Government restrictions governing redistribution or export of
//! the software; (4) the users agree to reproduce any copyright notice
//! which appears on the software on any copy or modification of such made
//! available to others.
//!
//! * [`defs`]: model/instance/size-dependent parameter structures and the
//!   parameter-name tables (`b3soidef.h`, `b3soi.c`, `b3soimpar.c`,
//!   `b3soipar.c`), generated;
//! * [`setup`]: defaults (`b3soiset.c`);
//! * [`temp`]: temperature and size dependence (`b3soitemp.c`);
//! * [`load`]: DC/transient evaluation and stamping (`b3soild.c`);
//! * [`acld`]: small-signal stamping (`b3soiacld.c`).
//!
//! Terminals: `M d g s e` (floating body; `e` is the substrate below the
//! buried oxide), `M d g s e p` (body contact `p`), `M d g s e p b`
//! (external body node `b` behind the body resistance). Terminal currents
//! for the output vectors are computed from the device's own stamps
//! (`I = G x - rhs` at its external nodes).

#![allow(non_snake_case)]

pub mod acld;
pub mod check;
pub mod defs;
pub mod load;
pub mod setup;
pub mod temp;

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model as NetModel};
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, has_flag, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams, States,
    TruncCtx, UnknownAlloc, dev_display,
};
pub use defs::H;
use defs::{Inst, Model, SizeDep};

/// LTspice spellings (aliases in crates/tspice-netlist/params.json) that
/// differ from the Berkeley names.
const NAME_MAP: &[(&str, &str)] = &[("igbmod", "igmod"), ("t_measured", "tnom")];

#[derive(Debug, Clone)]
struct Dev {
    name: String,
    model: Box<Model>,
    here: Box<Inst>,
    pp: Box<SizeDep>,
    h: H,
    mult: f64,
    /// Number of external terminals (4, 5 or 6).
    nterm: usize,
    /// Matrix handles with their (row, column) unknowns, for the terminal
    /// currents.
    hrc: Vec<(usize, usize, usize)>,
    /// Device contributions to the matrix entries in `hrc` and to the
    /// right-hand side at the external terminals, from the last load.
    gval: Vec<f64>,
    rval: [f64; 4],
    /// Same for the last small-signal load.
    yval: Vec<Complex64>,
}

#[derive(Debug, Default)]
pub struct BsimSoiGroup {
    devs: Vec<Dev>,
}

impl BsimSoiGroup {
    pub fn add(
        &mut self,
        e: &Element,
        nm: Option<&NetModel>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        if e.nodes.len() < 4 {
            return Err(SimError::Setup(format!(
                "{}: SOI MOSFET needs 4 nodes",
                e.name
            )));
        }
        let mut model = Model::default();
        let pmos = nm.is_some_and(|m| m.kind.eq_ignore_ascii_case("pmos"));
        model.r#type = if pmos { -1.0 } else { 1.0 };
        model.r#typeGiven = true;
        if let Some(m) = nm {
            for (k, v) in &m.params {
                let k = super::bsim3::berkeley_name(NAME_MAP, k);
                if k == "level" || k == "nmos" || k == "pmos" {
                    continue;
                }
                model.set(k, *v);
            }
        }
        setup::setup_model(&mut model, p.tnom + super::junction::CTOK);
        let mut here = Inst::default();
        for (k, v) in &e.params {
            let k = k.to_ascii_lowercase();
            if k == "m" {
                continue;
            }
            here.set(&k, *v);
        }
        if has_flag(e, "off") {
            here.off = 1.0;
            here.offGiven = true;
        }
        setup::setup_inst(&model, &mut here);
        let nterm = e.nodes.len().min(6);
        here.dNode = e.nodes[0] as usize;
        here.gNodeExt = e.nodes[1] as usize;
        here.sNode = e.nodes[2] as usize;
        here.eNode = e.nodes[3] as usize;
        here.dNodePrime = here.dNode;
        here.sNodePrime = here.sNode;
        let pp = temp::temp(
            &mut model,
            &mut here,
            p.temp + super::junction::CTOK,
            &mut Vec::new(),
        )
        .map_err(|m| SimError::Setup(format!("{}: {m}", e.name)))?;
        here.phi = pp.phi;
        here.von = model.r#type * pp.vth0;
        let mut d = Dev {
            name: e.name.clone(),
            model: Box::new(model),
            here: Box::new(here),
            pp: Box::new(pp),
            h: H::default(),
            mult: param(e, &["m"]).unwrap_or(1.0),
            nterm,
            hrc: Vec::new(),
            gval: Vec::new(),
            rval: [0.0; 4],
            yval: Vec::new(),
        };
        // external body nodes (pNode, bNode), resolved in alloc_unknowns
        d.here.pNode = if nterm >= 5 { e.nodes[4] as usize } else { 0 };
        d.here.bNode = if nterm >= 6 { e.nodes[5] as usize } else { 0 };
        self.devs.push(d);
        Ok(())
    }
}

impl Dev {
    /// External terminals in output order: d, g, s, e.
    fn terminals(&self) -> [usize; 4] {
        let i = &self.here;
        [i.dNode, i.gNodeExt, i.sNode, i.eNode]
    }
}

impl DeviceGroup for BsimSoiGroup {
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
            if model.sheetResistance > 0.0 && here.drainSquares > 0.0 {
                here.dNodePrime = a.internal_node(format!("{name}#drain"));
            }
            if model.sheetResistance > 0.0 && here.sourceSquares > 0.0 {
                here.sNodePrime = a.internal_node(format!("{name}#source"));
            }
            here.float = 0.0;
            if here.soiMod == 2.0 {
                // ideal FD: no body node, body contact disabled
                here.bNode = 0;
                here.pNode = 0;
                here.bodyMod = 0.0;
            } else if d.nterm == 4 {
                // floating body
                here.bNode = a.internal_node(format!("{name}#body"));
                here.pNode = 0;
                here.float = 1.0;
                here.bodyMod = 0.0;
            } else if d.nterm == 5 {
                if model.rbody == 0.0 && model.rbsh == 0.0 {
                    // ideal body tie, pNode is not used
                    here.bNode = here.pNode;
                    here.bodyMod = 2.0;
                } else {
                    here.bNode = a.internal_node(format!("{name}#body"));
                    here.bodyMod = 1.0;
                }
            } else {
                if model.rbody == 0.0 && model.rbsh == 0.0 {
                    model.rbody = 1e0;
                }
                here.bodyMod = 1.0;
            }
            if model.shMod == 1.0 && here.rth0 != 0.0 {
                here.tempNode = a.internal_node(format!("{name}#temp"));
            } else {
                here.tempNode = 0;
            }
            if here.rgateMod > 0.0 {
                here.gNode = a.internal_node(format!("{name}#gate"));
            } else {
                here.gNode = here.gNodeExt;
            }
            if here.rgateMod == 3.0 {
                here.gNodeMid = a.internal_node(format!("{name}#midgate"));
            } else {
                here.gNodeMid = here.gNodeExt;
            }
            let base = a.states(defs::NUM_STATES);
            here.set_states(base);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let i = &*d.here;
            d.h = H {
                BbPtr: m.entry(i.bNode, i.bNode),
                BdpPtr: m.entry(i.bNode, i.dNodePrime),
                BePtr: m.entry(i.bNode, i.eNode),
                BgPtr: m.entry(i.bNode, i.gNode),
                BpPtr: m.entry(i.bNode, i.pNode),
                BspPtr: m.entry(i.bNode, i.sNodePrime),
                BtempPtr: m.entry(i.bNode, i.tempNode),
                DPbPtr: m.entry(i.dNodePrime, i.bNode),
                DPdPtr: m.entry(i.dNodePrime, i.dNode),
                DPdpPtr: m.entry(i.dNodePrime, i.dNodePrime),
                DPePtr: m.entry(i.dNodePrime, i.eNode),
                DPgPtr: m.entry(i.dNodePrime, i.gNode),
                DPgmPtr: m.entry(i.dNodePrime, i.gNodeMid),
                DPspPtr: m.entry(i.dNodePrime, i.sNodePrime),
                DPtempPtr: m.entry(i.dNodePrime, i.tempNode),
                DdPtr: m.entry(i.dNode, i.dNode),
                DdpPtr: m.entry(i.dNode, i.dNodePrime),
                EbPtr: m.entry(i.eNode, i.bNode),
                EdpPtr: m.entry(i.eNode, i.dNodePrime),
                EePtr: m.entry(i.eNode, i.eNode),
                EgPtr: m.entry(i.eNode, i.gNode),
                EgmPtr: m.entry(i.eNode, i.gNodeMid),
                EspPtr: m.entry(i.eNode, i.sNodePrime),
                EtempPtr: m.entry(i.eNode, i.tempNode),
                GEbPtr: m.entry(i.gNodeExt, i.bNode),
                GEdpPtr: m.entry(i.gNodeExt, i.dNodePrime),
                GEgPtr: m.entry(i.gNodeExt, i.gNode),
                GEgePtr: m.entry(i.gNodeExt, i.gNodeExt),
                GEgmPtr: m.entry(i.gNodeExt, i.gNodeMid),
                GEspPtr: m.entry(i.gNodeExt, i.sNodePrime),
                GMbPtr: m.entry(i.gNodeMid, i.bNode),
                GMdpPtr: m.entry(i.gNodeMid, i.dNodePrime),
                GMePtr: m.entry(i.gNodeMid, i.eNode),
                GMgPtr: m.entry(i.gNodeMid, i.gNode),
                GMgePtr: m.entry(i.gNodeMid, i.gNodeExt),
                GMgmPtr: m.entry(i.gNodeMid, i.gNodeMid),
                GMspPtr: m.entry(i.gNodeMid, i.sNodePrime),
                GbPtr: m.entry(i.gNode, i.bNode),
                GdpPtr: m.entry(i.gNode, i.dNodePrime),
                GePtr: m.entry(i.gNode, i.eNode),
                GgPtr: m.entry(i.gNode, i.gNode),
                GgePtr: m.entry(i.gNode, i.gNodeExt),
                GgmPtr: m.entry(i.gNode, i.gNodeMid),
                GspPtr: m.entry(i.gNode, i.sNodePrime),
                GtempPtr: m.entry(i.gNode, i.tempNode),
                PbPtr: m.entry(i.pNode, i.bNode),
                PpPtr: m.entry(i.pNode, i.pNode),
                PtempPtr: m.entry(i.pNode, i.tempNode),
                SPbPtr: m.entry(i.sNodePrime, i.bNode),
                SPdpPtr: m.entry(i.sNodePrime, i.dNodePrime),
                SPePtr: m.entry(i.sNodePrime, i.eNode),
                SPgPtr: m.entry(i.sNodePrime, i.gNode),
                SPgmPtr: m.entry(i.sNodePrime, i.gNodeMid),
                SPsPtr: m.entry(i.sNodePrime, i.sNode),
                SPspPtr: m.entry(i.sNodePrime, i.sNodePrime),
                SPtempPtr: m.entry(i.sNodePrime, i.tempNode),
                TempbPtr: m.entry(i.tempNode, i.bNode),
                TempdpPtr: m.entry(i.tempNode, i.dNodePrime),
                TempePtr: m.entry(i.tempNode, i.eNode),
                TempgPtr: m.entry(i.tempNode, i.gNode),
                TempspPtr: m.entry(i.tempNode, i.sNodePrime),
                TemptempPtr: m.entry(i.tempNode, i.tempNode),
                SsPtr: m.entry(i.sNode, i.sNode),
                SspPtr: m.entry(i.sNode, i.sNodePrime),
                ..H::default()
            };
            // handles touching the external terminals, for the currents
            let t = d.terminals();
            let mut hrc = Vec::new();
            let all = [
                i.dNode,
                i.gNodeExt,
                i.sNode,
                i.eNode,
                i.pNode,
                i.bNode,
                i.dNodePrime,
                i.sNodePrime,
                i.gNode,
                i.gNodeMid,
                i.tempNode,
            ];
            for &r in t.iter() {
                if r == 0 {
                    continue;
                }
                for &c in all.iter() {
                    if c == 0 || hrc.iter().any(|&(_, rr, cc)| rr == r && cc == c) {
                        continue;
                    }
                    hrc.push((m.entry(r, c), r, c));
                }
            }
            d.gval = vec![0.0; hrc.len()];
            d.yval = vec![Complex64::new(0.0, 0.0); hrc.len()];
            d.hrc = hrc;
        }
        Ok(())
    }
    fn load(&mut self, ck: &mut LoadCtx) {
        for d in &mut self.devs {
            let t = d.terminals();
            for (k, &(hh, _, _)) in d.hrc.iter().enumerate() {
                d.gval[k] = ck.mat[hh];
            }
            for (k, &n) in t.iter().enumerate() {
                d.rval[k] = ck.rhs[n];
            }
            load::load(&d.model, &d.pp, &mut d.here, &d.h, d.mult, ck);
            for (k, &(hh, _, _)) in d.hrc.iter().enumerate() {
                d.gval[k] = ck.mat[hh] - d.gval[k];
            }
            for (k, &n) in t.iter().enumerate() {
                d.rval[k] = if n == 0 { 0.0 } else { ck.rhs[n] - d.rval[k] };
            }
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        for d in &mut self.devs {
            for (k, &(hh, _, _)) in d.hrc.iter().enumerate() {
                d.yval[k] = ck.mat[hh];
            }
            acld::ac_load(
                &d.model,
                &d.pp,
                &d.here,
                &d.h,
                d.mult,
                &ck.st.s[0],
                ck.omega,
                ck.p.gmin,
                ck.mat,
            );
            for (k, &(hh, _, _)) in d.hrc.iter().enumerate() {
                d.yval[k] = ck.mat[hh] - d.yval[k];
            }
        }
    }
    /// Noise sources of `b3soinoi.c` (LTspice's names and order).
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        const N_MINLOG: f64 = 1.0e-38;
        const CHARGE: f64 = super::bsim_common::CHARGE;
        const BOLTZ: f64 = super::bsim_common::CONSTboltz;
        let temp = c.p.temp + super::junction::CTOK;
        for d in &self.devs {
            let (model, here, pp) = (&*d.model, &*d.here, &*d.pp);
            let m = d.mult;
            let mut push = |part: &'static str, a: usize, b: usize, psd: f64| {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part,
                    port: NoisePort::Current(a, b),
                    psd: m * psd,
                })
            };
            push(
                "rd",
                here.dNodePrime,
                here.dNode,
                c.thermal(here.drainConductance),
            );
            push(
                "rs",
                here.sNodePrime,
                here.sNode,
                c.thermal(here.sourceConductance),
            );
            let rg = here.rgateMod as i32;
            let (ga, gb, gg) = match rg {
                1 | 2 => (here.gNode, here.gNodeExt, here.grgeltd),
                3 => (here.gNodeMid, here.gNodeExt, here.grgeltd),
                _ => (here.gNode, here.gNodeExt, 0.0),
            };
            push("rg", ga, gb, c.thermal(gg));
            let gth = if model.tnoiMod as i32 == 1 {
                let t0 = here.gm + here.gmbs + here.gds;
                let t0 = t0 * t0;
                let esat = 2.0 * pp.vsattemp / here.ueff;
                let t5 = here.Vgsteff / esat / pp.leff;
                let t5 = t5 * t5;
                let npart_beta = model.rnoia * (1.0 + t5 * model.tnoia * pp.leff);
                let npart_theta = model.rnoib * (1.0 + t5 * model.tnoib * pp.leff);
                let igsquare = npart_theta * npart_theta * t0 * here.Vdseff / here.cd;
                let t1 = npart_beta * (here.gm + here.gmbs) + here.gds;
                let t2 = t1 * t1 * here.Vdseff / here.cd;
                t2 - igsquare
            } else {
                here.ueff
                    * (here.qinv / (pp.leff * pp.leff + here.ueff * here.qinv.abs() * here.rds))
                        .abs()
                    * model.ntnoi
            };
            push("id", here.dNodePrime, here.sNodePrime, c.thermal(gth));
            let freq = c.freq;
            let fl = if freq <= 0.0 {
                0.0
            } else if model.fnoiMod as i32 == 1 {
                let vds = c.st.s[0][here.vds].abs();
                let cd = here.cd.abs();
                let esat = 2.0 * pp.vsattemp / here.ueff;
                let del_clm = if model.em <= 0.0 {
                    0.0
                } else {
                    let t0 = ((vds - here.Vdseff) / pp.litl + model.em) / esat;
                    pp.litl * t0.max(N_MINLOG).ln()
                };
                let eff_freq = freq.powf(model.ef);
                let t1 = CHARGE * CHARGE * BOLTZ * cd * temp * here.ueff;
                let t2 = 1.0e10 * eff_freq * here.Abulk * model.cox * pp.leff * pp.leff;
                let n0 = model.cox * here.Vgsteff / CHARGE;
                let nl =
                    model.cox * here.Vgsteff * (1.0 - here.AbovVgst2Vtm * here.Vdseff) / CHARGE;
                let t3 = model.oxideTrapDensityA
                    * ((n0 + here.nstar) / (nl + here.nstar)).max(N_MINLOG).ln();
                let t4 = model.oxideTrapDensityB * (n0 - nl);
                let t5 = model.oxideTrapDensityC * 0.5 * (n0 * n0 - nl * nl);
                let t6 = BOLTZ * temp * cd * cd;
                let t7 = 1.0e10 * eff_freq * pp.leff * pp.leff * pp.weff;
                let t8 = model.oxideTrapDensityA
                    + model.oxideTrapDensityB * nl
                    + model.oxideTrapDensityC * nl * nl;
                let t9 = (nl + here.nstar) * (nl + here.nstar);
                let ssi = t1 / t2 * (t3 + t4 + t5) + t6 / t7 * del_clm * t8 / t9;
                let t10 = model.oxideTrapDensityA * BOLTZ * temp;
                let t11 = pp.weff * pp.leff * eff_freq * 1.0e10 * here.nstar * here.nstar;
                let swi = t10 / t11 * here.cd * here.cd;
                let t1 = swi + ssi;
                if t1 > 0.0 { ssi * swi / t1 } else { 0.0 }
            } else {
                model.kf * (model.af * here.cd.abs().max(N_MINLOG).ln()).exp()
                    / (freq.powf(model.ef) * pp.leff * pp.leff * model.cox)
            };
            push("1overf", here.dNodePrime, here.sNodePrime, fl);
            push(
                "fb",
                here.sNodePrime,
                here.bNode,
                c.shot(2.0 * model.noif * here.ibs),
            );
            push(
                "igs",
                here.gNode,
                here.sNodePrime,
                c.shot(here.Igs + here.Igcs),
            );
            push(
                "igd",
                here.gNode,
                here.dNodePrime,
                c.shot(here.Igd + here.Igcd),
            );
            push("igb", here.gNode, here.bNode, c.shot(here.ig));
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            let h = &d.here;
            for q in [h.qb, h.qg, h.qd, h.qe] {
                dt = dt.min(c.charge_step(q));
            }
        }
        dt
    }
    fn set_temp(&mut self, t: f64, _p: &SimParams) {
        for d in &mut self.devs {
            if let Ok(pp) = temp::temp(
                &mut d.model,
                &mut d.here,
                t + super::junction::CTOK,
                &mut Vec::new(),
            ) {
                d.here.phi = pp.phi;
                *d.pp = pp;
            }
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            let n = dev_display(&d.name);
            for t in ["Id", "Ig", "Ib", "Is"] {
                out.push(OutVar {
                    name: format!("{t}({n})"),
                    kind: VarKind::DeviceCurrent,
                });
            }
        }
    }
    fn eval_outputs(&self, _x: &[f64], st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let [id, ig, ib, is] = reported_currents(&d.model, &d.here, &st.s[0]);
            let m = d.mult;
            out.push(m * id);
            out.push(m * ig);
            out.push(m * ib);
            out.push(m * is);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let t = d.terminals();
            let mut i4 = [Complex64::new(0.0, 0.0); 4];
            for (k, &n) in t.iter().enumerate() {
                if n == 0 {
                    continue;
                }
                for (j, &(_, r, c)) in d.hrc.iter().enumerate() {
                    if r == n {
                        i4[k] += d.yval[j] * x[c];
                    }
                }
            }
            out.push(i4[0]);
            out.push(i4[1]);
            out.push(i4[3]);
            out.push(i4[2]);
        }
    }
}

/// LTspice's reported terminal currents `[Id, Ig, Ib, Is]` of an SOI
/// MOSFET (oracle, conformance `bsimsoi/`): `Id` is the DC drain current
/// (`cd` without the drain charge current, sign-flipped in reverse mode),
/// `Ig` the gate charge current (the DC gate tunneling current is left
/// out), `Ib` the charge current of the substrate node `e`, and
/// `Is = -(Id + Ig + Ib + body charge current)`; the DC body current is in
/// none of them.
fn reported_currents(model: &Model, here: &Inst, s0: &[f64]) -> [f64; 4] {
    let ty = model.r#type;
    // here.cd already holds the drain charge current (line860 of
    // b3soild.c); LTspice adds it once more, BSIM3-style
    let cqd = s0[here.cqd];
    let id = ty * (if here.mode >= 0.0 { here.cd } else { -here.cd } + cqd);
    let ig = ty * s0[here.cqg];
    let ib = ty * s0[here.cqe];
    let is = -(id + ig + ib - ty * s0[here.cqb]);
    [id, ig, ib, is]
}
