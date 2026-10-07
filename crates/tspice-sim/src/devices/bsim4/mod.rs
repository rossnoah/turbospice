//! BSIM4.6.1 MOSFET (LTspice levels 14 and 54).
//!
//! The model equations are a translation of the Berkeley BSIM4.6.1
//! reference implementation (UC Berkeley BSIM Research Group, released
//! 05/18/2007; Copyright 2006 Regents of the University of California).
//! The original C sources and their terms of use are vendored in
//! `third_party/bsim/bsim4.6.1/`; see `third_party/bsim/README.md`.
//!
//! * [`defs`]: parameter structures and name tables (`bsim4def.h`, `b4.c`,
//!   `b4mpar.c`, `b4par.c`); [`ptrs`]: matrix entries of `b4set.c`;
//! * [`setup`]: defaults (`b4set.c`); [`geo`]: finger geometry (`b4geo.c`);
//! * [`temp`]: temperature and size dependence (`b4temp.c`);
//! * [`load`]: DC/transient evaluation (`b4ld.c`);
//! * [`acld`]: small-signal stamps (`b4acld.c`).
//!
//! Noise (`b4noi.c`) is in this file. The translated load/AC code writes
//! into per-device arrays (one value per `b4set.c` matrix entry, one per
//! node slot) which are then scaled by LTspice's instance multiplier `m`
//! and added to the circuit matrix; the same arrays give the terminal
//! currents. The transient NQS model (`trnqsMod`) is included; `acnqsMod` and
//! device bypass are not. With `tnoiMod=1` the internal source/drain nodes are
//! always created (the reference code creates them only for `.noise`).

#![allow(non_snake_case, non_upper_case_globals)]

pub mod acld;
pub mod check;
pub mod defs;
pub mod geo;
pub mod load;
#[allow(non_upper_case_globals, dead_code)]
pub mod ptrs;
pub mod setup;
pub mod temp;

pub use ptrs::*;

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model as NetModel};
use tspice_wave::dataset::VarKind;

use super::bsim_common::CONSTboltz;
use super::{DeviceGroup, has_flag};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams, States,
    TruncCtx, UnknownAlloc, dev_display,
};
use defs::{Inst, Model, SizeDep};

/// Allocation group of a matrix entry (`b4set.c`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Base,
    RGate,
    RBody,
    Rds,
}

/// Instance keys handled outside `Inst::set`.
const SKIP_INST: &[&str] = &["m", "temp", "icvds", "icvgs", "icvbs", "ic1", "ic2", "ic3"];

/// Sentinel node index for "an internal node will be created" before
/// `alloc_unknowns` (the temperature code only compares node identities).
const PENDING: usize = usize::MAX;

#[derive(Debug, Clone)]
struct Dev {
    name: String,
    model: Box<Model>,
    here: Box<Inst>,
    pp: Box<SizeDep>,
    h: [usize; NPTR],
    mult: f64,
    /// Node index of each slot (`N_*`).
    nodes: [usize; NSLOT],
    /// Last load: matrix contributions and RHS per slot (unscaled).
    y: Box<[f64; NPTR]>,
    r: [f64; NSLOT],
    /// Node voltages (per slot) the last load linearized at.
    xk: [f64; NSLOT],
    /// Small-signal admittance at the last `load_ac` (per unit omega for
    /// the imaginary part is not separable, so both parts are kept).
    yr: Box<[f64; NPTR]>,
    yi: Box<[f64; NPTR]>,
    yi_omega: f64,
}

#[derive(Debug, Default)]
pub struct Bsim4Group {
    devs: Vec<Dev>,
}

impl Bsim4Group {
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
        model.typeGiven = true;
        if let Some(m) = nm {
            for (k, v) in &m.params {
                if k == "level" || k == "nmos" || k == "pmos" {
                    continue;
                }
                let k = if k == "t_measured" {
                    "tnom"
                } else {
                    k.as_str()
                };
                model.set(k, *v);
            }
        }
        setup::setup_model(&mut model, p.tnom + super::junction::CTOK);
        let mut here = Inst::default();
        for (k, v) in &e.params {
            if SKIP_INST.contains(&k.as_str()) {
                continue;
            }
            here.set(k, *v);
        }
        // unset L/W keep the Berkeley default 5u (LTspice ignores defl/defw here; oracle)
        let ic = |keys: &[&str]| keys.iter().find_map(|k| e.params.get(*k).copied());
        if let Some(v) = ic(&["icvds", "ic1"]) {
            here.icVDS = v;
            here.icVDSGiven = true;
        }
        if let Some(v) = ic(&["icvgs", "ic2"]) {
            here.icVGS = v;
            here.icVGSGiven = true;
        }
        if let Some(v) = ic(&["icvbs", "ic3"]) {
            here.icVBS = v;
            here.icVBSGiven = true;
        }
        if has_flag(e, "off") {
            here.off = 1.0;
        }
        setup::setup_inst(&model, &mut here);
        // LTspice's acnqsMod has no effect (oracle); the transient NQS model
        // (trnqsMod) is simulated
        here.acnqsMod = 0.0;
        here.dNode = e.nodes[0] as usize;
        here.gNodeExt = e.nodes[1] as usize;
        here.sNode = e.nodes[2] as usize;
        here.bNode = e.nodes[3] as usize;
        // internal nodes (b4set.c)
        let dmcg = model.dmcg - model.dmcgt;
        let dmci = model.dmci;
        let dmdg = model.dmdg - model.dmcgt;
        let rsh = model.sheetResistance;
        let need_rds = |squares_given: bool, squares: f64, ty: i64| -> bool {
            if model.rdsMod != 0.0 || model.tnoiMod != 0.0 {
                true
            } else if rsh > 0.0 {
                if squares_given && squares > 0.0 {
                    true
                } else if !squares_given && here.rgeoMod != 0.0 {
                    geo::rds_eff_geo(
                        here.nf,
                        here.geoMod as i64,
                        here.rgeoMod as i64,
                        here.min as i64,
                        here.w,
                        rsh,
                        dmcg,
                        dmci,
                        dmdg,
                        ty,
                    ) > 0.0
                } else {
                    false
                }
            } else {
                false
            }
        };
        let dp = need_rds(here.drainSquaresGiven, here.drainSquares, 0);
        let sp = need_rds(here.sourceSquaresGiven, here.sourceSquares, 1);
        here.dNodePrime = if dp { PENDING } else { here.dNode };
        here.sNodePrime = if sp { PENDING } else { here.sNode };
        here.gNodePrime = if here.rgateMod > 0.0 {
            PENDING
        } else {
            here.gNodeExt
        };
        here.gNodeMid = if here.rgateMod == 3.0 {
            PENDING
        } else {
            here.gNodeExt
        };
        let rbody = here.rbodyMod == 1.0 || here.rbodyMod == 2.0;
        if rbody {
            here.dbNode = PENDING;
            here.bNodePrime = PENDING;
            here.sbNode = PENDING;
        } else {
            here.dbNode = here.bNode;
            here.bNodePrime = here.bNode;
            here.sbNode = here.bNode;
        }
        here.qNode = if here.trnqsMod != 0.0 { PENDING } else { 0 };
        let pp = temp::temp(
            &mut model,
            &mut here,
            p.temp + super::junction::CTOK,
            &mut Vec::new(),
        )
        .map_err(|m| SimError::Setup(format!("{}: {m}", e.name)))?;
        here.von = model.r#type * here.vth0;
        self.devs.push(Dev {
            name: e.name.clone(),
            model: Box::new(model),
            here: Box::new(here),
            pp: Box::new(pp),
            h: [0; NPTR],
            mult: e.params.get("m").copied().unwrap_or(1.0),
            nodes: [0; NSLOT],
            y: Box::new([0.0; NPTR]),
            r: [0.0; NSLOT],
            xk: [0.0; NSLOT],
            yr: Box::new([0.0; NPTR]),
            yi: Box::new([0.0; NPTR]),
            yi_omega: 0.0,
        });
        Ok(())
    }
}

impl Dev {
    fn slot_nodes(&self) -> [usize; NSLOT] {
        let h = &self.here;
        [
            h.dNode,
            h.gNodeExt,
            h.sNode,
            h.bNode,
            h.dNodePrime,
            h.gNodePrime,
            h.gNodeMid,
            h.sNodePrime,
            h.bNodePrime,
            h.dbNode,
            h.sbNode,
            h.qNode,
        ]
    }

    /// Terminal (0 = d, 1 = g, 2 = s, 3 = b) a slot belongs to, if it is an
    /// external node or an alias of one.
    fn terminal_of(&self, slot: usize) -> Option<usize> {
        let n = &self.nodes;
        let t = match slot {
            N_dNode => 0,
            N_gNodeExt => 1,
            N_sNode => 2,
            N_bNode => 3,
            N_dNodePrime if n[slot] == n[N_dNode] => 0,
            N_gNodePrime | N_gNodeMid if n[slot] == n[N_gNodeExt] => 1,
            N_sNodePrime if n[slot] == n[N_sNode] => 2,
            N_bNodePrime | N_dbNode | N_sbNode if n[slot] == n[N_bNode] => 3,
            _ => return None,
        };
        Some(t)
    }

    /// Terminal currents (into d, g, s, b) of the last load, evaluated at
    /// the iterate that load linearized (the nonlinear device currents;
    /// LTspice reports those, not the linear extrapolation to the final
    /// solution).
    ///
    /// LTspice's reported currents of devices with internal gate/body
    /// networks follow the device's charge states (oracle,
    /// conformance/bsim4/rgate_rbody): with `rgateMod=3` Ig leaves out the
    /// overlap charge on the mid-gate node, with a body resistance network
    /// Ib leaves out the junction-capacitance currents, and Is closes KCL.
    fn terminal_currents(&self, st: &States) -> [f64; 4] {
        let x = &self.xk;
        let mut i = [0.0; 4];
        for (k, (row, col, _)) in PTRS.iter().enumerate() {
            if let Some(t) = self.terminal_of(*row) {
                i[t] += self.y[k] * x[*col];
            }
        }
        for s in 0..NSLOT {
            if let Some(t) = self.terminal_of(s) {
                i[t] -= self.r[s];
            }
        }
        let h = &self.here;
        let ty = self.model.r#type;
        let s0 = &st.s[0];
        if h.rgateMod == 3.0 {
            i[1] -= ty * s0[h.cqgmid];
        }
        if h.rbodyMod != 0.0 {
            i[3] -= ty * (s0[h.cqbs] + s0[h.cqbd]);
        }
        if h.trnqsMod != 0.0 {
            // the channel-charge path through the NQS node is not reported
            let t = ty * h.gtau * h.nqs_qdef;
            i[1] += t;
            i[0] -= h.nqs_dxpart * t;
        }
        i[2] = -(i[0] + i[1] + i[3]);
        i.map(|v| v * self.mult)
    }
}

fn gate_or(here: &Inst) -> bool {
    here.rgateMod != 0.0
}

impl DeviceGroup for Bsim4Group {
    fn kind(&self) -> &'static str {
        "M"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let n = d.name.clone();
            let h = &mut d.here;
            if h.dNodePrime == PENDING {
                h.dNodePrime = a.internal_node(format!("{n}#drain"));
            }
            if h.sNodePrime == PENDING {
                h.sNodePrime = a.internal_node(format!("{n}#source"));
            }
            if h.gNodePrime == PENDING {
                h.gNodePrime = a.internal_node(format!("{n}#gate"));
            }
            if h.gNodeMid == PENDING {
                h.gNodeMid = a.internal_node(format!("{n}#midgate"));
            }
            if h.dbNode == PENDING {
                h.dbNode = a.internal_node(format!("{n}#dbody"));
            }
            if h.bNodePrime == PENDING {
                h.bNodePrime = a.internal_node(format!("{n}#body"));
            }
            if h.sbNode == PENDING {
                h.sbNode = a.internal_node(format!("{n}#sbody"));
            }
            if h.qNode == PENDING {
                h.qNode = a.internal_node(format!("{n}#charge"));
            }
            let base = a.states(defs::NUM_STATES);
            h.set_states(base);
            d.nodes = d.slot_nodes();
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let rbody = d.here.rbodyMod == 1.0 || d.here.rbodyMod == 2.0;
            for (k, (row, col, g)) in PTRS.iter().enumerate() {
                let used = match g {
                    Group::Base => true,
                    Group::RGate => gate_or(&d.here),
                    Group::RBody => rbody,
                    Group::Rds => d.model.rdsMod != 0.0,
                };
                d.h[k] = if used {
                    m.entry(d.nodes[*row], d.nodes[*col])
                } else {
                    0
                };
            }
        }
        Ok(())
    }
    fn load(&mut self, ck: &mut LoadCtx) {
        for d in &mut self.devs {
            d.y.fill(0.0);
            d.r = [0.0; NSLOT];
            for s in 0..NSLOT {
                d.xk[s] = ck.x[d.nodes[s]];
            }
            load::load(&d.model, &d.pp, &mut d.here, ck, &mut d.y, &mut d.r);
            let m = d.mult;
            for k in 0..NPTR {
                ck.mat[d.h[k]] += m * d.y[k];
            }
            for s in 0..NSLOT {
                ck.rhs[d.nodes[s]] += m * d.r[s];
            }
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        let w = ck.omega;
        for d in &mut self.devs {
            d.yr.fill(0.0);
            d.yi.fill(0.0);
            acld::acload(
                &d.model,
                &d.pp,
                &d.here,
                &ck.st.s[0],
                w,
                &mut d.yr,
                &mut d.yi,
            );
            d.yi_omega = w;
            let m = d.mult;
            for k in 0..NPTR {
                ck.mat[d.h[k]] += Complex64::new(m * d.yr[k], m * d.yi[k]);
            }
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        const N_MINLOG: f64 = 1.0e-38;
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
            let vds_st = c.st.s[0][here.vds];
            let (mut gspr, mut gdpr);
            let (mut npart_beta, mut npart_theta) = (0.0, 0.0);
            let mut tmpv = 0.0;
            if model.tnoiMod == 0.0 {
                if model.rdsMod == 0.0 {
                    gspr = here.sourceConductance;
                    gdpr = here.drainConductance;
                    tmpv = if here.grdsw > 0.0 {
                        1.0 / here.grdsw
                    } else {
                        0.0
                    };
                } else {
                    gspr = here.gstot;
                    gdpr = here.gdtot;
                    tmpv = 0.0;
                }
            } else {
                let mut t5 = here.Vgsteff / here.EsatL;
                t5 *= t5;
                npart_beta = model.rnoia * (1.0 + t5 * model.tnoia * pp.leff);
                npart_theta = model.rnoib * (1.0 + t5 * model.tnoib * pp.leff);
                if model.rdsMod == 0.0 {
                    gspr = here.sourceConductance;
                    gdpr = here.drainConductance;
                } else {
                    gspr = here.gstot;
                    gdpr = here.gdtot;
                }
                if vds_st >= 0.0 {
                    gspr /= 1.0 + npart_theta * npart_theta * gspr / here.IdovVds;
                } else {
                    gdpr /= 1.0 + npart_theta * npart_theta * gdpr / here.IdovVds;
                }
            }
            push("rd", here.dNodePrime, here.dNode, c.thermal(gdpr));
            push("rs", here.sNodePrime, here.sNode, c.thermal(gspr));
            let rg = match here.rgateMod as i64 {
                1 => (here.gNodePrime, here.gNodeExt, here.grgeltd),
                2 => {
                    let t0 = 1.0 + here.grgeltd / here.gcrg;
                    (here.gNodePrime, here.gNodeExt, here.grgeltd / (t0 * t0))
                }
                3 => (here.gNodeMid, here.gNodeExt, here.grgeltd),
                _ => (here.gNodePrime, here.gNodeExt, 0.0),
            };
            push("rg", rg.0, rg.1, c.thermal(rg.2));
            let mut bodymode = 5;
            if here.rbodyMod == 2.0 {
                if !model.rbps0Given || !model.rbpd0Given {
                    bodymode = 1;
                } else if (!model.rbsbx0Given && !model.rbsby0Given)
                    || (!model.rbdbx0Given && !model.rbdby0Given)
                {
                    bodymode = 3;
                }
            }
            let rb = here.rbodyMod != 0.0;
            let g = |on: bool, v: f64| if on { c.thermal(v) } else { 0.0 };
            push(
                "rbps",
                here.bNodePrime,
                here.sbNode,
                g(rb && bodymode != 1, here.grbps),
            );
            push(
                "rbpd",
                here.bNodePrime,
                here.dbNode,
                g(rb && bodymode != 1, here.grbpd),
            );
            push("rbpb", here.bNodePrime, here.bNode, g(rb, here.grbpb));
            push(
                "rbsb",
                here.bNode,
                here.sbNode,
                g(rb && bodymode == 5, here.grbsb),
            );
            push(
                "rbdb",
                here.bNode,
                here.dbNode,
                g(rb && bodymode == 5, here.grbdb),
            );
            let gth = if model.tnoiMod == 0.0 {
                let t0 = here.ueff * here.qinv.abs();
                let t1 = t0 * tmpv + pp.leff * pp.leff;
                (t0 / t1) * model.ntnoi
            } else {
                let mut t0 = here.gm + here.gmbs + here.gds;
                t0 *= t0;
                let igsquare = npart_theta * npart_theta * t0 / here.IdovVds;
                let t1 = npart_beta * (here.gm + here.gmbs) + here.gds;
                let t2 = t1 * t1 / here.IdovVds;
                t2 - igsquare
            };
            push("id", here.dNodePrime, here.sNodePrime, c.thermal(gth));
            let freq = c.freq;
            let fl = if freq <= 0.0 {
                0.0
            } else if model.fnoiMod == 0.0 {
                model.kf * (model.af * here.cd.abs().max(N_MINLOG).ln()).exp()
                    / (freq.powf(model.ef) * pp.leff * pp.leff * model.coxe)
            } else {
                let vds = vds_st.abs();
                let ssi = eval_1ovf_noise(vds, model, here, pp, freq, temp);
                let t10 = model.oxideTrapDensityA * CONSTboltz * temp;
                let t11 = pp.weff
                    * here.nf
                    * pp.leff
                    * freq.powf(model.ef)
                    * 1.0e10
                    * here.nstar
                    * here.nstar;
                let swi = t10 / t11 * here.cd * here.cd;
                let t1 = swi + ssi;
                if t1 > 0.0 { (ssi * swi) / t1 } else { 0.0 }
            };
            push("1overf", here.dNodePrime, here.sNodePrime, fl);
            let (igs, igd) = if here.mode >= 0.0 {
                (here.Igs + here.Igcs, here.Igd + here.Igcd)
            } else {
                (here.Igs + here.Igcd, here.Igd + here.Igcs)
            };
            push("igs", here.gNodePrime, here.sNodePrime, c.shot(igs));
            push("igd", here.gNodePrime, here.dNodePrime, c.shot(igd));
            push("igb", here.gNodePrime, here.bNodePrime, c.shot(here.Igb));
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            let h = &d.here;
            for q in [h.qb, h.qg, h.qd] {
                dt = dt.min(c.charge_step(q));
            }
            if h.trnqsMod != 0.0 {
                // unlike BSIM3, LTspice's BSIM4 includes the NQS charge in
                // the step control (oracle)
                dt = dt.min(c.charge_step(h.qcdump));
            }
            if h.rbodyMod != 0.0 {
                dt = dt.min(c.charge_step(h.qbs));
                dt = dt.min(c.charge_step(h.qbd));
            }
            if h.rgateMod == 3.0 {
                dt = dt.min(c.charge_step(h.qgmid));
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
            let [id, ig, is, ib] = d.terminal_currents(st);
            out.push(id);
            out.push(ig);
            out.push(ib);
            out.push(is);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            // the stored admittance belongs to the last load_ac frequency;
            // the imaginary part scales with omega
            let k = if d.yi_omega != 0.0 {
                w / d.yi_omega
            } else {
                0.0
            };
            let mut i = [Complex64::new(0.0, 0.0); 4];
            for (p, (row, col, _)) in PTRS.iter().enumerate() {
                if let Some(t) = d.terminal_of(*row) {
                    i[t] += Complex64::new(d.yr[p], k * d.yi[p]) * x[d.nodes[*col]];
                }
            }
            let m = d.mult;
            // LTspice reports the AC gate current of a device with a gate
            // resistance with the opposite sign (oracle)
            let sg = if d.here.rgateMod != 0.0 { -m } else { m };
            out.push(i[0] * m);
            out.push(i[1] * sg);
            out.push(i[3] * m);
            out.push(i[2] * m);
        }
    }
}

/// `Eval1ovFNoise` of b4noi.c.
fn eval_1ovf_noise(
    vds: f64,
    model: &Model,
    here: &Inst,
    pp: &SizeDep,
    freq: f64,
    temp: f64,
) -> f64 {
    const N_MINLOG: f64 = 1.0e-38;
    const CHARGE: f64 = super::bsim_common::CHARGE;
    let cd = here.cd.abs();
    let leff = pp.leff - 2.0 * model.lintnoi;
    let leffsq = leff * leff;
    let esat = 2.0 * here.vsattemp / here.ueff;
    let del_clm = if model.em <= 0.0 {
        0.0
    } else {
        let t0 = ((vds - here.Vdseff) / pp.litl + model.em) / esat;
        (pp.litl * t0.max(N_MINLOG).ln()).max(0.0)
    };
    let eff_freq = freq.powf(model.ef);
    let t1 = CHARGE * CHARGE * CONSTboltz * cd * temp * here.ueff;
    let t2 = 1.0e10 * eff_freq * here.Abulk * model.coxe * leffsq;
    let n0 = model.coxe * here.Vgsteff / CHARGE;
    let nl = model.coxe * here.Vgsteff * (1.0 - here.AbovVgst2Vtm * here.Vdseff) / CHARGE;
    let t3 = model.oxideTrapDensityA * ((n0 + here.nstar) / (nl + here.nstar)).max(N_MINLOG).ln();
    let t4 = model.oxideTrapDensityB * (n0 - nl);
    let t5 = model.oxideTrapDensityC * 0.5 * (n0 * n0 - nl * nl);
    let t6 = CONSTboltz * temp * cd * cd;
    let t7 = 1.0e10 * eff_freq * leffsq * pp.weff * here.nf;
    let t8 =
        model.oxideTrapDensityA + model.oxideTrapDensityB * nl + model.oxideTrapDensityC * nl * nl;
    let t9 = (nl + here.nstar) * (nl + here.nstar);
    t1 / t2 * (t3 + t4 + t5) + t6 / t7 * del_clm * t8 / t9
}
