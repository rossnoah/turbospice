//! BSIM3v3.3.0 MOSFET (LTspice levels 7, 8 and 49).
//!
//! The model equations are a translation of the Berkeley BSIM3v3.3.0
//! reference implementation (UC Berkeley BSIM Research Group, released
//! 07/29/2005; Copyright 2004 Regents of the University of California).
//! The original C sources and their terms of use are vendored in
//! `third_party/bsim/bsim3v3.3.0/`; see `third_party/bsim/README.md`.
//!
//! * [`defs`]: model/instance/size-dependent parameter structures and the
//!   parameter-name tables (`bsim3def.h`, `b3.c`, `b3mpar.c`, `b3par.c`);
//! * [`setup`]: defaults (`b3set.c`);
//! * [`temp`]: temperature and size dependence (`b3temp.c`);
//! * [`load`]: DC/transient evaluation and stamping (`b3ld.c`).
//!
//! Small-signal (`b3acld.c`) and noise (`b3noi.c`) are in this file. The
//! transient NQS model (`nqsMod`) is included; the AC NQS models and device
//! bypass are not.
//! LTspice's instance multiplier `m` scales every stamp and current.

#![allow(non_snake_case)]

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
use defs::{Inst, Model, SizeDep};

/// Matrix handles (named as the `BSIM3*Ptr` fields of the reference code).
#[derive(Debug, Clone, Default)]
pub struct H {
    pub DdPtr: usize,
    pub GgPtr: usize,
    pub SsPtr: usize,
    pub BbPtr: usize,
    pub DPdpPtr: usize,
    pub SPspPtr: usize,
    pub DdpPtr: usize,
    pub GbPtr: usize,
    pub GdpPtr: usize,
    pub GspPtr: usize,
    pub SspPtr: usize,
    pub BdpPtr: usize,
    pub BspPtr: usize,
    pub DPspPtr: usize,
    pub DPdPtr: usize,
    pub BgPtr: usize,
    pub DPgPtr: usize,
    pub SPgPtr: usize,
    pub SPsPtr: usize,
    pub DPbPtr: usize,
    pub SPbPtr: usize,
    pub SPdpPtr: usize,
    pub QqPtr: usize,
    pub DPqPtr: usize,
    pub SPqPtr: usize,
    pub GqPtr: usize,
    pub QgPtr: usize,
    pub QdpPtr: usize,
    pub QspPtr: usize,
    pub QbPtr: usize,
}

/// LTspice spellings (aliases in crates/tspice-netlist/params.json) that
/// differ from the Berkeley names.
const NAME_MAP: &[(&str, &str)] = &[
    ("ld", "lint"),
    ("wd", "wint"),
    ("n", "nj"),
    ("jssw", "jsw"),
    ("t_measured", "tnom"),
    ("npeak", "nch"),
];

pub(crate) fn berkeley_name<'a>(map: &[(&'a str, &'a str)], k: &'a str) -> &'a str {
    map.iter().find(|(a, _)| *a == k).map_or(k, |(_, b)| b)
}

#[derive(Debug, Clone)]
struct Dev {
    name: String,
    model: Box<Model>,
    here: Box<Inst>,
    pp: Box<SizeDep>,
    h: H,
    mult: f64,
    /// LTspice's `Rd`/`Rs` model parameters (series resistances replacing
    /// Rsh*NRD / Rsh*NRS; oracle).
    rd: Option<f64>,
    rs: Option<f64>,
    /// LTspice's `nlev` noise selector on the model card (None: BSIM3's own
    /// noiMod noise).
    nlev: Option<i32>,
    /// `gdsnoi` (nlev = 3 channel noise factor, default 1).
    gdsnoi: f64,
    /// Small-signal conductance and capacitance matrices over (d', g, s', b),
    /// computed at the operating point.
    g4: [[f64; 4]; 4],
    c4: [[f64; 4]; 4],
    /// Terminal currents (d, g, s, b), n-type frame, unscaled.
    cur: [f64; 4],
}

#[derive(Debug, Default)]
pub struct Bsim3Group {
    devs: Vec<Dev>,
}

impl Bsim3Group {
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
                let k = berkeley_name(NAME_MAP, k);
                if k == "level" || k == "nmos" || k == "pmos" {
                    continue;
                }
                model.set(k, *v);
            }
        }
        setup::setup_model(&mut model, p.tnom + super::junction::CTOK);
        let mut here = Inst::default();
        for k in ["l", "w", "ad", "as", "pd", "ps", "nrd", "nrs"] {
            if let Some(v) = param(e, &[k]) {
                here.set(k, v);
            }
        }
        // unset L/W keep the Berkeley default 5u (LTspice ignores defl/defw here; oracle)
        if let Some(v) = param(e, &["icvds", "ic1"]) {
            here.icVDS = v;
            here.icVDSGiven = true;
        }
        if let Some(v) = param(e, &["icvgs", "ic2"]) {
            here.icVGS = v;
            here.icVGSGiven = true;
        }
        if let Some(v) = param(e, &["icvbs", "ic3"]) {
            here.icVBS = v;
            here.icVBSGiven = true;
        }
        if has_flag(e, "off") {
            here.off = 1.0;
        }
        if let Some(v) = param(e, &["nqsmod"]) {
            here.set("nqsmod", v);
        }
        setup::setup_inst(&model, &mut here);
        // LTspice also takes nqsMod from the model card (oracle)
        if !here.nqsModGiven
            && let Some(v) = nm.and_then(|m| m.params.get("nqsmod").copied())
        {
            here.nqsMod = v.trunc();
        }
        here.dNode = e.nodes[0] as usize;
        here.gNode = e.nodes[1] as usize;
        here.sNode = e.nodes[2] as usize;
        here.bNode = e.nodes[3] as usize;
        here.dNodePrime = here.dNode;
        here.sNodePrime = here.sNode;
        let res = |k: &str| {
            nm.and_then(|m| m.params.get(k).copied())
                .filter(|v| *v > 0.0)
        };
        let (rd, rs) = (res("rd"), res("rs"));
        let pp = temp::temp(
            &mut model,
            &mut here,
            p.temp + super::junction::CTOK,
            &mut Vec::new(),
        )
        .map_err(|m| SimError::Setup(format!("{}: {m}", e.name)))?;
        series_resistances(&mut here, rd, rs);
        here.von = model.r#type * pp.vth0;
        self.devs.push(Dev {
            name: e.name.clone(),
            model: Box::new(model),
            here: Box::new(here),
            pp: Box::new(pp),
            h: H::default(),
            mult: param(e, &["m"]).unwrap_or(1.0),
            rd,
            rs,
            nlev: nm
                .and_then(|m| m.params.get("nlev").copied())
                .map(|v| v as i32),
            gdsnoi: nm
                .and_then(|m| m.params.get("gdsnoi").copied())
                .unwrap_or(1.0),
            g4: [[0.0; 4]; 4],
            c4: [[0.0; 4]; 4],
            cur: [0.0; 4],
        });
        Ok(())
    }
}

impl Dev {
    /// Small-signal matrices (b3acld.c without NQS), rows/cols (d', g, s', b).
    fn ac_matrices(&mut self) {
        let here = &self.here;
        let pp = &self.pp;
        let (gmr, gmbsr, gds) = (here.gm, here.gmbs, here.gds);
        let csd = -(here.cddb + here.cgdb + here.cbdb);
        let csg = -(here.cdgb + here.cggb + here.cbgb);
        let css = -(here.cdsb + here.cgsb + here.cbsb);
        let (gm, gmbs, fwd, rev);
        let (gbbdp, gbbsp, gbdpg, gbdpb, gbdpdp, gbdpsp, gbspdp, gbspg, gbspb, gbspsp);
        let (cggb, cgsb, cgdb, cbgb, cbsb, cbdb, cdgb, cdsb, cddb);
        if here.mode >= 0.0 {
            gm = gmr;
            gmbs = gmbsr;
            fwd = gm + gmbs;
            rev = 0.0;
            gbbdp = -here.gbds;
            gbbsp = here.gbds + here.gbgs + here.gbbs;
            gbdpg = here.gbgs;
            gbdpb = here.gbbs;
            gbdpdp = here.gbds;
            gbdpsp = -(gbdpg + gbdpb + gbdpdp);
            gbspdp = 0.0;
            gbspg = 0.0;
            gbspb = 0.0;
            gbspsp = 0.0;
            cggb = here.cggb;
            cgsb = here.cgsb;
            cgdb = here.cgdb;
            cbgb = here.cbgb;
            cbsb = here.cbsb;
            cbdb = here.cbdb;
            cdgb = here.cdgb;
            cdsb = here.cdsb;
            cddb = here.cddb;
        } else {
            gm = -gmr;
            gmbs = -gmbsr;
            fwd = 0.0;
            rev = -(gm + gmbs);
            gbbsp = -here.gbds;
            gbbdp = here.gbds + here.gbgs + here.gbbs;
            gbdpg = 0.0;
            gbdpsp = 0.0;
            gbdpb = 0.0;
            gbdpdp = 0.0;
            gbspg = here.gbgs;
            gbspsp = here.gbds;
            gbspb = here.gbbs;
            gbspdp = -(gbspg + gbspsp + gbspb);
            cggb = here.cggb;
            cgsb = here.cgdb;
            cgdb = here.cgsb;
            cbgb = here.cbgb;
            cbsb = here.cbdb;
            cbdb = here.cbsb;
            cdgb = -(here.cdgb + cggb + cbgb);
            cdsb = -(here.cddb + cgsb + cbsb);
            cddb = -(here.cdsb + cgdb + cbdb);
        }
        let _ = (csd, csg, css);
        let (gbd, gbs) = (here.gbd, here.gbs);
        let (capbd, capbs) = (here.capbd, here.capbs);
        let gso = here.cgso;
        let gdo = here.cgdo;
        let gbo = pp.cgbo;
        let xcdgb = cdgb - gdo;
        let xcddb = cddb + capbd + gdo;
        let xcdsb = cdsb;
        let xcsgb = -(cggb + cbgb + cdgb + gso);
        let xcsdb = -(cgdb + cbdb + cddb);
        let xcssb = capbs + gso - (cgsb + cbsb + cdsb);
        let xcggb = cggb + gdo + gso + gbo;
        let xcgdb = cgdb - gdo;
        let xcgsb = cgsb - gso;
        let xcbgb = cbgb - gbo;
        let xcbdb = cbdb - capbd;
        let xcbsb = cbsb - capbs;
        // indices: 0 = d', 1 = g, 2 = s', 3 = b
        let mut c = [[0.0; 4]; 4];
        c[1][1] = xcggb;
        c[1][3] = -(xcggb + xcgdb + xcgsb);
        c[1][0] = xcgdb;
        c[1][2] = xcgsb;
        c[3][3] = -(xcbgb + xcbdb + xcbsb);
        c[3][1] = xcbgb;
        c[3][0] = xcbdb;
        c[3][2] = xcbsb;
        c[0][0] = xcddb;
        c[0][1] = xcdgb;
        c[0][3] = -(xcdgb + xcddb + xcdsb);
        c[0][2] = xcdsb;
        c[2][2] = xcssb;
        c[2][1] = xcsgb;
        c[2][3] = -(xcsgb + xcsdb + xcssb);
        c[2][0] = xcsdb;
        let mut g = [[0.0; 4]; 4];
        g[3][3] = gbd + gbs - here.gbbs;
        g[0][0] = gds + gbd + rev + gbdpdp;
        g[2][2] = gds + gbs + fwd + gbspsp;
        g[3][1] = -here.gbgs;
        g[3][0] = -(gbd - gbbdp);
        g[3][2] = -(gbs - gbbsp);
        g[0][1] = gm + gbdpg;
        g[0][3] = -(gbd - gmbs - gbdpb);
        g[0][2] = -(gds + fwd - gbdpsp);
        g[2][1] = -(gm - gbspg);
        g[2][3] = -(gbs + gmbs - gbspb);
        g[2][0] = -(gds + rev - gbspdp);
        self.g4 = g;
        self.c4 = c;
    }

    fn nodes4(&self) -> [usize; 4] {
        let h = &self.here;
        [h.dNodePrime, h.gNode, h.sNodePrime, h.bNode]
    }
}

impl DeviceGroup for Bsim3Group {
    fn kind(&self) -> &'static str {
        "M"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let rsh = d.model.sheetResistance;
            if (rsh > 0.0 && d.here.drainSquares > 0.0) || d.rd.is_some() {
                d.here.dNodePrime = a.internal_node(format!("{}#drain", d.name));
            }
            if (rsh > 0.0 && d.here.sourceSquares > 0.0) || d.rs.is_some() {
                d.here.sNodePrime = a.internal_node(format!("{}#source", d.name));
            }
            if d.here.nqsMod != 0.0 {
                d.here.qNode = a.internal_node(format!("{}#charge", d.name));
            }
            let base = a.states(defs::NUM_STATES);
            d.here.set_states(base);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let h = &d.here;
            let (dn, g, s, b, dp, sp, q) = (
                h.dNode,
                h.gNode,
                h.sNode,
                h.bNode,
                h.dNodePrime,
                h.sNodePrime,
                h.qNode,
            );
            d.h = H {
                DdPtr: m.entry(dn, dn),
                GgPtr: m.entry(g, g),
                SsPtr: m.entry(s, s),
                BbPtr: m.entry(b, b),
                DPdpPtr: m.entry(dp, dp),
                SPspPtr: m.entry(sp, sp),
                DdpPtr: m.entry(dn, dp),
                GbPtr: m.entry(g, b),
                GdpPtr: m.entry(g, dp),
                GspPtr: m.entry(g, sp),
                SspPtr: m.entry(s, sp),
                BdpPtr: m.entry(b, dp),
                BspPtr: m.entry(b, sp),
                DPspPtr: m.entry(dp, sp),
                DPdPtr: m.entry(dp, dn),
                BgPtr: m.entry(b, g),
                DPgPtr: m.entry(dp, g),
                SPgPtr: m.entry(sp, g),
                SPsPtr: m.entry(sp, s),
                DPbPtr: m.entry(dp, b),
                SPbPtr: m.entry(sp, b),
                SPdpPtr: m.entry(sp, dp),
                QqPtr: m.entry(q, q),
                DPqPtr: m.entry(dp, q),
                SPqPtr: m.entry(sp, q),
                GqPtr: m.entry(g, q),
                QgPtr: m.entry(q, g),
                QdpPtr: m.entry(q, dp),
                QspPtr: m.entry(q, sp),
                QbPtr: m.entry(q, b),
            };
        }
        Ok(())
    }
    fn load(&mut self, ck: &mut LoadCtx) {
        for d in &mut self.devs {
            load::load(&d.model, &d.pp, &mut d.here, &d.h, d.mult, ck);
            d.cur = terminal_currents(&d.here, ck.st);
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        let w = ck.omega;
        for d in &mut self.devs {
            d.ac_matrices();
            let n = d.nodes4();
            let m = d.mult;
            let h = &d.h;
            let hd = [
                [h.DPdpPtr, h.DPgPtr, h.DPspPtr, h.DPbPtr],
                [h.GdpPtr, h.GgPtr, h.GspPtr, h.GbPtr],
                [h.SPdpPtr, h.SPgPtr, h.SPspPtr, h.SPbPtr],
                [h.BdpPtr, h.BgPtr, h.BspPtr, h.BbPtr],
            ];
            let _ = n;
            for i in 0..4 {
                for j in 0..4 {
                    ck.mat[hd[i][j]] += Complex64::new(m * d.g4[i][j], m * w * d.c4[i][j]);
                }
            }
            if d.here.nqsMod != 0.0 {
                // no NQS small-signal model: hold the charge node at 0
                ck.mat[h.QqPtr] += Complex64::new(1.0, 0.0);
            }
            let gd = m * d.here.drainConductance;
            let gs = m * d.here.sourceConductance;
            ck.mat[h.DdPtr] += gd;
            ck.mat[h.DPdpPtr] += gd;
            ck.mat[h.DdpPtr] -= gd;
            ck.mat[h.DPdPtr] -= gd;
            ck.mat[h.SsPtr] += gs;
            ck.mat[h.SPspPtr] += gs;
            ck.mat[h.SspPtr] -= gs;
            ck.mat[h.SPsPtr] -= gs;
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
            let vds_st = c.st.s[0][here.vds];
            let vgs_st = c.st.s[0][here.vgs];
            let gth = match model.noiMod as i32 {
                // nlev = 3: the HSPICE channel noise 8kT/3*beta*Vgst*(1+a+a^2)/
                // (1+a)*gdsnoi, beta = ueff*Cox*Weff/Leff, Vgst = Vgs - Vth,
                // a = 1 - Vds/Vgst below saturation (oracle:
                // coverage/models/bsim3/bsim3_noise_nlev, to 4e-8)
                _ if d.nlev == Some(3) => {
                    let beta = here.ueff * model.cox * pp.weff / pp.leff;
                    let vgst = vgs_st - here.von;
                    if vgst <= 0.0 {
                        0.0
                    } else {
                        let a = if vds_st < vgst {
                            1.0 - vds_st / vgst
                        } else {
                            0.0
                        };
                        2.0 / 3.0 * beta * vgst * (1.0 + a + a * a) / (1.0 + a) * d.gdsnoi
                    }
                }
                5 | 6 => {
                    let vds = vds_st.min(here.vdsat);
                    (3.0 - vds / here.vdsat) * (here.gm + here.gds + here.gmbs).abs() / 3.0
                }
                2 | 4 => {
                    here.ueff * here.qinv.abs()
                        / (pp.leff * pp.leff + here.ueff * here.qinv.abs() * here.rds)
                }
                _ => 2.0 * (here.gm + here.gds + here.gmbs).abs() / 3.0,
            };
            push("id", here.dNodePrime, here.sNodePrime, c.thermal(gth));
            let freq = c.freq;
            let fl = if freq <= 0.0 {
                0.0
            } else {
                match model.noiMod as i32 {
                    // LTspice's `nlev` (HSPICE-style flicker forms; oracle:
                    // coverage/models/bsim3/bsim3_noise_nlev): 0 is the
                    // SPICE2 Kf*Id^Af/(f^Ef*Cox*Leff^2), 1 the area form
                    // Kf*Id^Af/(f^Ef*Cox*Weff*Leff) (W/L = 10: exactly a
                    // tenth), 2 and 3 Kf*gm^2/(f^Ef*Cox*Weff*Leff) (f^Ef, not f^Af:
                    // oracle coverage/models/bsim3/bsim3_noise_nlev_afef)
                    _ if d.nlev == Some(1) => {
                        model.kf * (model.af * here.cd.abs().max(N_MINLOG).ln()).exp()
                            / (freq.powf(model.ef) * pp.weff * pp.leff * model.cox)
                    }
                    _ if matches!(d.nlev, Some(2) | Some(3)) => {
                        model.kf * here.gm * here.gm
                            / (freq.powf(model.ef) * pp.weff * pp.leff * model.cox)
                    }
                    2 | 3 | 6 => {
                        let vds = vds_st.abs();
                        let ssi = strong_inversion_noise(vds, model, here, pp, freq, temp);
                        let t10 = model.oxideTrapDensityA * 8.62e-5 * temp;
                        let t11 = pp.weff * pp.leff * freq.powf(model.ef) * 4.0e36;
                        let swi = t10 / t11 * here.cd * here.cd;
                        let t1 = swi + ssi;
                        if t1 > 0.0 { (ssi * swi) / t1 } else { 0.0 }
                    }
                    _ => {
                        model.kf * (model.af * here.cd.abs().max(N_MINLOG).ln()).exp()
                            / (freq.powf(model.ef) * pp.leff * pp.leff * model.cox)
                    }
                }
            };
            push("1overf", here.dNodePrime, here.sNodePrime, fl);
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            for q in [d.here.qb, d.here.qg, d.here.qd] {
                dt = dt.min(c.charge_step(q));
            }
            // LTspice leaves the NQS charge out of the step control
            // (oracle: time points of conformance/bsim4/nqs_tran)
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
                series_resistances(&mut d.here, d.rd, d.rs);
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
    fn eval_outputs(&self, _x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let k = d.model.r#type * d.mult;
            let [id, ig, is, ib] = d.cur;
            out.push(k * id);
            out.push(k * ig);
            out.push(k * ib);
            out.push(k * is);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let n = d.nodes4();
            let v: [Complex64; 4] = std::array::from_fn(|i| x[n[i]]);
            let mut i4 = [Complex64::new(0.0, 0.0); 4];
            for (i, ii) in i4.iter_mut().enumerate() {
                for j in 0..4 {
                    *ii += Complex64::new(d.g4[i][j], w * d.c4[i][j]) * v[j];
                }
            }
            let m = d.mult;
            // (d', g, s', b) -> outputs Id, Ig, Ib, Is
            out.push(i4[0] * m);
            out.push(i4[1] * m);
            out.push(i4[3] * m);
            out.push(i4[2] * m);
        }
    }
}

/// LTspice's `Rd`/`Rs` override the sheet-resistance drain/source
/// resistances.
fn series_resistances(here: &mut Inst, rd: Option<f64>, rs: Option<f64>) {
    if let Some(r) = rd {
        here.drainConductance = 1.0 / r;
    }
    if let Some(r) = rs {
        here.sourceConductance = 1.0 / r;
    }
}

/// Terminal currents (into d, g, s, b) in the n-type frame, from the
/// values left by the last load.
fn terminal_currents(here: &Inst, st: &States) -> [f64; 4] {
    let s0 = &st.s[0];
    let (cqg, cqd, cqb) = (s0[here.cqg], s0[here.cqd], s0[here.cqb]);
    let id = if here.mode >= 0.0 {
        here.cd + here.csub - here.cbd + cqd
    } else {
        -here.cd - here.cbd + cqd
    };
    let ib = here.cbs + here.cbd - here.csub + cqb;
    // with nqsMod the reported currents leave out the channel-charge path
    // through the NQS node (oracle)
    let ig = cqg;
    let is = -(id + ig + ib);
    [id, ig, is, ib]
}

/// `StrongInversionNoiseEval` of b3noi.c.
fn strong_inversion_noise(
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
    let esat = 2.0 * pp.vsattemp / here.ueff;
    let del_clm = if model.em <= 0.0 {
        0.0
    } else {
        let t0 = ((vds - here.Vdseff) / pp.litl + model.em) / esat;
        (pp.litl * t0.max(N_MINLOG).ln()).max(0.0)
    };
    let eff_freq = freq.powf(model.ef);
    let t1 = CHARGE * CHARGE * 8.62e-5 * cd * temp * here.ueff;
    let t2 = 1.0e8 * eff_freq * here.Abulk * model.cox * leffsq;
    let n0 = model.cox * here.Vgsteff / CHARGE;
    let nl = model.cox * here.Vgsteff * (1.0 - here.AbovVgst2Vtm * here.Vdseff) / CHARGE;
    let t3 = model.oxideTrapDensityA * ((n0 + 2.0e14) / (nl + 2.0e14)).max(N_MINLOG).ln();
    let t4 = model.oxideTrapDensityB * (n0 - nl);
    let t5 = model.oxideTrapDensityC * 0.5 * (n0 * n0 - nl * nl);
    let t6 = 8.62e-5 * temp * cd * cd;
    let t7 = 1.0e8 * eff_freq * leffsq * pp.weff;
    let t8 =
        model.oxideTrapDensityA + model.oxideTrapDensityB * nl + model.oxideTrapDensityC * nl * nl;
    let t9 = (nl + 2.0e14) * (nl + 2.0e14);
    t1 / t2 * (t3 + t4 + t5) + t6 / t7 * del_clm * t8 / t9
}
