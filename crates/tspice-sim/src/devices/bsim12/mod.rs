//! BSIM1 and BSIM2 MOSFETs (LTspice levels 4 and 5).
//!
//! Translated from the Berkeley SPICE3 sources (`bsim1/`, `bsim2/`:
//! `b?ld.c`, `b?eval.c`, `b?temp.c`, `b?set.c`, `b?moscap.c`, `b?acld.c`,
//! `b?noi.c`; Copyright 1990 Regents of the University of California, all
//! rights reserved; authors Hong J. Park, Min-Chie Jeng and Thomas L.
//! Quarles). The SPICE3 sources are distributed under the BSD license (see
//! the SPICE3f5 and ngspice distributions); this translation keeps their
//! copyright notice. The two models share the same SPICE shell (limiting,
//! junction diodes, overlap capacitances, integration and stamping); only
//! the evaluation of the drain current and the channel charges differs
//! ([`b1`], [`b2`]).
//!
//! LTspice's instance multiplier `m` scales every stamp and current. Device
//! bypass, `MODEINITPRED` and the BSIM2 debug outputs (`xpart` < -1) are not
//! included.

pub mod b1;
pub mod b2;

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model as NetModel};
use tspice_wave::dataset::VarKind;

use super::bsim_common::CONSTroot2;
use super::junction::{fetlim, limvds, pnjlim};
use super::{DeviceGroup, has_flag, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

/// Thermal voltage at 27 degC that the BSIM1/BSIM2 shell and BSIM1's
/// subthreshold current use (SPICE3's `CONSTvt0`); LTspice evaluates it
/// with the CODATA constants (oracle: the BSIM1 subthreshold limit current
/// 4.5*Vt^2*beta0).
pub const VT0: f64 = super::junction::KOQ * 300.15;

/// Model card values (lower-case names) with per-name defaults.
#[derive(Debug, Clone, Default)]
pub struct ModelCard {
    params: Vec<(String, f64)>,
}

impl ModelCard {
    fn new(m: Option<&NetModel>) -> Self {
        let mut params: Vec<(String, f64)> = m
            .map(|m| {
                m.params
                    .iter()
                    .map(|(k, v)| (k.to_ascii_lowercase(), *v))
                    .collect()
            })
            .unwrap_or_default();
        params.sort_by(|a, b| a.0.cmp(&b.0));
        Self { params }
    }
    /// Value of `k`, or `d` when the card does not give it.
    pub fn get(&self, k: &str, d: f64) -> f64 {
        self.params
            .binary_search_by(|p| p.0.as_str().cmp(k))
            .map_or(d, |i| self.params[i].1)
    }
}

/// Result of `B?evaluate` (n-type frame, vds >= 0).
#[derive(Debug, Clone, Copy, Default)]
pub struct Eval {
    pub gm: f64,
    pub gds: f64,
    pub gmbs: f64,
    pub qg: f64,
    pub qb: f64,
    pub qd: f64,
    pub cggb: f64,
    pub cgdb: f64,
    pub cgsb: f64,
    pub cbgb: f64,
    pub cbdb: f64,
    pub cbsb: f64,
    pub cdgb: f64,
    pub cddb: f64,
    pub cdsb: f64,
    pub cdrain: f64,
    pub von: f64,
    pub vdsat: f64,
}

#[derive(Debug, Clone)]
enum Eq {
    B1(Box<b1::B1>),
    B2(Box<b2::B2>),
}

impl Eq {
    fn eval(&self, vds: f64, vbs: f64, vgs: f64, charges: bool) -> Eval {
        match self {
            Eq::B1(p) => p.eval(vds, vbs, vgs, charges),
            Eq::B2(p) => p.eval(vds, vbs, vgs, charges),
        }
    }
    fn vt0(&self) -> f64 {
        match self {
            Eq::B1(p) => p.vt0,
            Eq::B2(p) => p.vt0,
        }
    }
}

// state slots (charges are followed by their currents)
const VBD: usize = 0;
const VBS: usize = 1;
const VGS: usize = 2;
const VDS: usize = 3;
const QB: usize = 4;
const QG: usize = 6;
const QD: usize = 8;
const QBS: usize = 10;
const QBD: usize = 12;
const NSTATES: usize = 14;

/// Operating-point values kept for the small-signal model and the outputs.
#[derive(Debug, Clone, Copy, Default)]
struct Op {
    cd: f64,
    cbs: f64,
    cbd: f64,
    gm: f64,
    gds: f64,
    gmbs: f64,
    gbd: f64,
    gbs: f64,
    capbd: f64,
    capbs: f64,
    cggb: f64,
    cgdb: f64,
    cgsb: f64,
    cbgb: f64,
    cbdb: f64,
    cbsb: f64,
    cdgb: f64,
    cddb: f64,
    cdsb: f64,
}

#[derive(Debug, Clone)]
struct Dev {
    name: String,
    level: u8,
    ty: f64,
    eq: Eq,
    // nodes
    d: usize,
    g: usize,
    s: usize,
    b: usize,
    dp: usize,
    sp: usize,
    // geometry and junctions
    l: f64,
    w: f64,
    delta_l: f64,
    delta_w: f64,
    cox: f64,
    drain_area: f64,
    source_area: f64,
    drain_perimeter: f64,
    source_perimeter: f64,
    js: f64,
    cj: f64,
    cjsw: f64,
    pb: f64,
    pbsw: f64,
    mj: f64,
    mjsw: f64,
    cgso: f64,
    cgdo: f64,
    cgbo: f64,
    gdpr: f64,
    gspr: f64,
    kf: f64,
    af: f64,
    ic: [f64; 3],
    off: bool,
    mult: f64,
    st: usize,
    mode: f64,
    von: f64,
    vdsat: f64,
    op: Op,
    h: [usize; 22],
}

// matrix handle indices (the `B1*Ptr` fields)
const DD: usize = 0;
const GG: usize = 1;
const SS: usize = 2;
const BB: usize = 3;
const DPDP: usize = 4;
const SPSP: usize = 5;
const DDP: usize = 6;
const GB: usize = 7;
const GDP: usize = 8;
const GSP: usize = 9;
const SSP: usize = 10;
const BDP: usize = 11;
const BSP: usize = 12;
const DPSP: usize = 13;
const DPD: usize = 14;
const BG: usize = 15;
const DPG: usize = 16;
const SPG: usize = 17;
const SPS: usize = 18;
const DPB: usize = 19;
const SPB: usize = 20;
const SPDP: usize = 21;

/// Charges and charge conductances of `B1mosCap` (identical in BSIM2).
#[derive(Debug, Default, Clone, Copy)]
struct Cap {
    gcggb: f64,
    gcgdb: f64,
    gcgsb: f64,
    gcbgb: f64,
    gcbdb: f64,
    gcbsb: f64,
    gcdgb: f64,
    gcddb: f64,
    gcdsb: f64,
    gcsgb: f64,
    gcsdb: f64,
    gcssb: f64,
    qgate: f64,
    qbulk: f64,
    qdrain: f64,
    qsource: f64,
}

/// `B1mosCap`: `args` = [gd overlap, gs overlap, gb overlap, capbd, capbs,
/// cggb, cgdb, cgsb] in the orientation of the call.
#[allow(clippy::too_many_arguments)]
fn moscap(
    ag0: f64,
    vgd: f64,
    vgs: f64,
    vgb: f64,
    args: [f64; 8],
    cbgb: f64,
    cbdb: f64,
    cbsb: f64,
    cdgb: f64,
    cddb: f64,
    cdsb: f64,
    qg: f64,
    qb: f64,
    qd: f64,
) -> Cap {
    let mut c = Cap {
        gcdgb: (cdgb - args[0]) * ag0,
        gcddb: (cddb + args[3] + args[0]) * ag0,
        gcdsb: cdsb * ag0,
        gcsgb: -(args[5] + cbgb + cdgb + args[1]) * ag0,
        gcsdb: -(args[6] + cbdb + cddb) * ag0,
        gcssb: (args[4] + args[1] - (args[7] + cbsb + cdsb)) * ag0,
        gcggb: (args[5] + args[0] + args[1] + args[2]) * ag0,
        gcgdb: (args[6] - args[0]) * ag0,
        gcgsb: (args[7] - args[1]) * ag0,
        gcbgb: (cbgb - args[2]) * ag0,
        gcbdb: (cbdb - args[3]) * ag0,
        gcbsb: (cbsb - args[4]) * ag0,
        ..Default::default()
    };
    let qgd = args[0] * vgd;
    let qgs = args[1] * vgs;
    let qgb = args[2] * vgb;
    c.qgate = qg + qgd + qgs + qgb;
    c.qbulk = qb - qgb;
    c.qdrain = qd - qgd;
    c.qsource = -(c.qgate + c.qbulk + c.qdrain);
    c
}

/// MOSFET levels simulated by [`Bsim12Group`].
pub fn supports_level(level: f64) -> bool {
    level == 4.0 || level == 5.0
}

#[derive(Debug, Default)]
pub struct Bsim12Group {
    devs: Vec<Dev>,
}

impl Bsim12Group {
    pub fn add(
        &mut self,
        e: &Element,
        nm: Option<&NetModel>,
        _p: &SimParams,
    ) -> Result<(), SimError> {
        if e.nodes.len() < 4 {
            return Err(SimError::Setup(format!("{}: MOSFET needs 4 nodes", e.name)));
        }
        let card = ModelCard::new(nm);
        let level = card.get("level", 4.0).round() as u8;
        let pmos = nm.is_some_and(|m| m.kind.eq_ignore_ascii_case("pmos"));
        // instance defaults (b?set.c): L = W = 5u, NRD = NRS = 1
        let l = param(e, &["l"]).unwrap_or(5e-6);
        let w = param(e, &["w"]).unwrap_or(5e-6);
        let pi = |k: &str, d: f64| param(e, &[k]).unwrap_or(d);
        let eq = if level == 5 {
            Eq::B2(Box::new(
                b2::B2::new(&card, l, w)
                    .map_err(|m| SimError::Setup(format!("{}: {m}", e.name)))?,
            ))
        } else {
            Eq::B1(Box::new(
                b1::B1::new(&card, l, w)
                    .map_err(|m| SimError::Setup(format!("{}: {m}", e.name)))?,
            ))
        };
        let (tox_d, wdf_d) = if level == 5 { (0.03, 10.0) } else { (0.0, 0.0) };
        let _ = wdf_d;
        let tox = card.get("tox", tox_d);
        let rsh = card.get("rsh", 0.0);
        let nrd = pi("nrd", 1.0);
        let nrs = pi("nrs", 1.0);
        let conductance = |sq: f64| {
            let r = rsh * sq;
            if r != 0.0 { 1.0 / r } else { 0.0 }
        };
        let pb = card.get("pb", 0.0).max(0.1);
        let pbsw = card.get("pbsw", 0.0).max(0.1);
        let dev = Dev {
            name: e.name.clone(),
            level,
            ty: if pmos { -1.0 } else { 1.0 },
            von: eq.vt0(),
            eq,
            d: e.nodes[0] as usize,
            g: e.nodes[1] as usize,
            s: e.nodes[2] as usize,
            b: e.nodes[3] as usize,
            dp: e.nodes[0] as usize,
            sp: e.nodes[2] as usize,
            l,
            w,
            delta_l: card.get("dl", 0.0),
            delta_w: card.get("dw", 0.0),
            cox: 3.453e-13 / (tox * 1.0e-4),
            drain_area: pi("ad", 0.0),
            source_area: pi("as", 0.0),
            drain_perimeter: pi("pd", 0.0),
            source_perimeter: pi("ps", 0.0),
            js: card.get("js", 0.0),
            cj: card.get("cj", 0.0),
            cjsw: card.get("cjsw", 0.0),
            pb,
            pbsw,
            mj: card.get("mj", 0.0),
            mjsw: card.get("mjsw", 0.0),
            cgso: card.get("cgso", 0.0),
            cgdo: card.get("cgdo", 0.0),
            cgbo: card.get("cgbo", 0.0),
            gdpr: conductance(nrd),
            gspr: conductance(nrs),
            kf: card.get("kf", 0.0),
            af: card.get("af", 1.0),
            ic: [
                param(e, &["icvds", "ic1", "vds"]).unwrap_or(0.0),
                param(e, &["icvgs", "ic2", "vgs"]).unwrap_or(0.0),
                param(e, &["icvbs", "ic3", "vbs"]).unwrap_or(0.0),
            ],
            off: has_flag(e, "off"),
            mult: param(e, &["m"]).unwrap_or(1.0),
            st: 0,
            mode: 1.0,
            vdsat: 0.0,
            op: Op::default(),
            h: [0; 22],
        };
        self.devs.push(dev);
        Ok(())
    }
}

impl Dev {
    fn eff_l(&self) -> f64 {
        self.l - self.delta_l * 1e-6
    }
    fn eff_w(&self) -> f64 {
        self.w - self.delta_w * 1e-6
    }
    /// Overlap capacitances (gs, gd, gb) of the load: drawn width,
    /// effective length (both models).
    fn overlaps(&self) -> (f64, f64, f64) {
        (
            self.cgso * self.w,
            self.cgdo * self.w,
            self.cgbo * self.eff_l(),
        )
    }
    /// Overlaps of the small-signal model: effective width; drawn length
    /// for BSIM1's gate-bulk overlap (`B1temp`), effective for BSIM2.
    fn overlaps_ac(&self) -> (f64, f64, f64) {
        let lb = if self.level == 5 {
            self.eff_l()
        } else {
            self.l
        };
        (
            self.cgso * self.eff_w(),
            self.cgdo * self.eff_w(),
            self.cgbo * lb,
        )
    }

    fn load(&mut self, ck: &mut LoadCtx) {
        let ty = self.ty;
        let gmin = ck.p.gmin;
        let ag0 = ck.integ.map(|i| i.ag[0]).unwrap_or(0.0);
        let charges = true;
        let mut drain_sat = self.drain_area * self.js;
        if drain_sat < 1e-15 {
            drain_sat = 1e-15;
        }
        let mut source_sat = self.source_area * self.js;
        if source_sat < 1e-15 {
            source_sat = 1e-15;
        }
        let (gso, gdo, gbo) = self.overlaps();
        let st = self.st;
        let x = ck.x;
        let (mut vbs, mut vgs, mut vds);
        let mut check = false;
        if ck.init == InitMode::Junction {
            if self.off {
                vbs = 0.0;
                vgs = 0.0;
                vds = 0.0;
            } else {
                vds = ty * self.ic[0];
                vgs = ty * self.ic[1];
                vbs = ty * self.ic[2];
                if vds == 0.0 && vgs == 0.0 && vbs == 0.0 {
                    vbs = -1.0;
                    vgs = self.eq.vt0();
                    vds = 0.0;
                }
            }
        } else {
            vbs = ty * (x[self.b] - x[self.sp]);
            vgs = ty * (x[self.g] - x[self.sp]);
            vds = ty * (x[self.dp] - x[self.sp]);
            let s0 = &ck.st.s[0];
            let mut vgd = vgs - vds;
            let vgdo = s0[st + VGS] - s0[st + VDS];
            let von = ty * self.von;
            if s0[st + VDS] >= 0.0 {
                vgs = fetlim(vgs, s0[st + VGS], von);
                vds = vgs - vgd;
                vds = limvds(vds, s0[st + VDS]);
            } else {
                vgd = fetlim(vgd, vgdo, von);
                vds = vgs - vgd;
                vds = -limvds(-vds, -s0[st + VDS]);
                vgs = vgd + vds;
            }
            if vds >= 0.0 {
                let vcrit = VT0 * (VT0 / (CONSTroot2 * source_sat)).ln();
                let (v, lim) = pnjlim(vbs, s0[st + VBS], VT0, vcrit);
                vbs = v;
                check = lim;
            } else {
                let vcrit = VT0 * (VT0 / (CONSTroot2 * drain_sat)).ln();
                let (v, lim) = pnjlim(vbs - vds, s0[st + VBD], VT0, vcrit);
                vbs = v + vds;
                check = lim;
            }
        }
        let vbd = vbs - vds;
        let vgd = vgs - vds;
        let vgb = vgs - vbs;

        let (gbs, cbs) = if vbs <= 0.0 {
            let g = source_sat / VT0 + gmin;
            (g, g * vbs)
        } else {
            let ev = (vbs / VT0).exp();
            (
                source_sat * ev / VT0 + gmin,
                source_sat * (ev - 1.0) + gmin * vbs,
            )
        };
        let (gbd, cbd) = if vbd <= 0.0 {
            let g = drain_sat / VT0 + gmin;
            (g, g * vbd)
        } else {
            let ev = (vbd / VT0).exp();
            (
                drain_sat * ev / VT0 + gmin,
                drain_sat * (ev - 1.0) + gmin * vbd,
            )
        };
        self.mode = if vds >= 0.0 { 1.0 } else { -1.0 };
        let (ev, rev) = if vds >= 0.0 {
            (self.eq.eval(vds, vbs, vgs, charges), false)
        } else {
            (self.eq.eval(-vds, vbd, vgd, charges), true)
        };
        let (gm, gds, gmbs) = (ev.gm, ev.gds, ev.gmbs);
        // B?evaluate fills (cg?, cb?, cd?) with the source and drain
        // swapped in reverse mode; the "drain" row is then the source's.
        let (cggb, cgdb, cgsb, cbgb, cbdb, cbsb, cdgb, cddb, cdsb, csgb, csdb, cssb);
        if !rev {
            (cggb, cgdb, cgsb) = (ev.cggb, ev.cgdb, ev.cgsb);
            (cbgb, cbdb, cbsb) = (ev.cbgb, ev.cbdb, ev.cbsb);
            (cdgb, cddb, cdsb) = (ev.cdgb, ev.cddb, ev.cdsb);
            (csgb, csdb, cssb) = (0.0, 0.0, 0.0);
        } else {
            (cggb, cgsb, cgdb) = (ev.cggb, ev.cgdb, ev.cgsb);
            (cbgb, cbsb, cbdb) = (ev.cbgb, ev.cbdb, ev.cbsb);
            (csgb, cssb, csdb) = (ev.cdgb, ev.cddb, ev.cdsb);
            (cdgb, cddb, cdsb) = (0.0, 0.0, 0.0);
        }
        self.von = ty * ev.von;
        self.vdsat = ty * ev.vdsat;
        let cdrain = ev.cdrain;
        let cd = self.mode * cdrain - cbd;

        // bulk-drain and bulk-source depletion charges
        let mut capbs = 0.0;
        let mut capbd = 0.0;
        {
            let (pb, pbsw, mj, mjsw) = (self.pb, self.pbsw, self.mj, self.mjsw);
            let junction = |v: f64, area: f64, perim: f64| -> (f64, f64) {
                let cz = self.cj * area;
                let czsw = self.cjsw * perim;
                if v < 0.0 {
                    let arg = 1.0 - v / pb;
                    let argsw = 1.0 - v / pbsw;
                    let sarg = (-mj * arg.ln()).exp();
                    let sargsw = (-mjsw * argsw.ln()).exp();
                    (
                        pb * cz * (1.0 - arg * sarg) / (1.0 - mj)
                            + pbsw * czsw * (1.0 - argsw * sargsw) / (1.0 - mjsw),
                        cz * sarg + czsw * sargsw,
                    )
                } else {
                    (
                        v * (cz + czsw) + v * v * (cz * mj * 0.5 / pb + czsw * mjsw * 0.5 / pbsw),
                        cz + czsw + v * (cz * mj / pb + czsw * mjsw / pbsw),
                    )
                }
            };
            if charges {
                let (q, c) = junction(vbs, self.source_area, self.source_perimeter);
                ck.st.s[0][st + QBS] = q;
                capbs = c;
                let (q, c) = junction(vbd, self.drain_area, self.drain_perimeter);
                ck.st.s[0][st + QBD] = q;
                capbd = c;
            }
        }
        if check && !(self.off && ck.use_ic) {
            ck.noncon += 1;
        }
        {
            let s0 = &mut ck.st.s[0];
            s0[st + VBS] = vbs;
            s0[st + VBD] = vbd;
            s0[st + VGS] = vgs;
            s0[st + VDS] = vds;
        }
        self.op = Op {
            cd,
            cbs,
            cbd,
            gm,
            gds,
            gmbs,
            gbd,
            gbs,
            capbd,
            capbs,
            cggb,
            cgdb,
            cgsb,
            cbgb,
            cbdb,
            cbsb,
            cdgb,
            cddb,
            cdsb,
        };

        let (mut ceqqg, mut ceqqb, mut ceqqd) = (0.0, 0.0, 0.0);
        let mut c = Cap::default();
        if charges {
            if self.mode > 0.0 {
                c = moscap(
                    ag0,
                    vgd,
                    vgs,
                    vgb,
                    [gdo, gso, gbo, capbd, capbs, cggb, cgdb, cgsb],
                    cbgb,
                    cbdb,
                    cbsb,
                    cdgb,
                    cddb,
                    cdsb,
                    ev.qg,
                    ev.qb,
                    ev.qd,
                );
            } else {
                let r = moscap(
                    ag0,
                    vgs,
                    vgd,
                    vgb,
                    [gso, gdo, gbo, capbs, capbd, cggb, cgsb, cgdb],
                    cbgb,
                    cbsb,
                    cbdb,
                    csgb,
                    cssb,
                    csdb,
                    ev.qg,
                    ev.qb,
                    ev.qd,
                );
                // outputs are bound with source and drain swapped
                c = Cap {
                    gcggb: r.gcggb,
                    gcgsb: r.gcgdb,
                    gcgdb: r.gcgsb,
                    gcbgb: r.gcbgb,
                    gcbsb: r.gcbdb,
                    gcbdb: r.gcbsb,
                    gcsgb: r.gcdgb,
                    gcssb: r.gcddb,
                    gcsdb: r.gcdsb,
                    gcdgb: r.gcsgb,
                    gcdsb: r.gcsdb,
                    gcddb: r.gcssb,
                    qgate: r.qgate,
                    qbulk: r.qbulk,
                    qsource: r.qdrain,
                    qdrain: r.qsource,
                };
            }
            let s0 = &mut ck.st.s[0];
            s0[st + QG] = c.qgate;
            s0[st + QD] = c.qdrain - s0[st + QBD];
            s0[st + QB] = c.qbulk + s0[st + QBD] + s0[st + QBS];
            ck.integrate(st + QB);
            ck.integrate(st + QG);
            ck.integrate(st + QD);
            ck.integrate(st + QBS);
            ck.integrate(st + QBD);
            if ck.integ.is_some() {
                let s0 = &ck.st.s[0];
                let (cqgate, cqbulk, cqdrn) = (s0[st + QG + 1], s0[st + QB + 1], s0[st + QD + 1]);
                ceqqg = cqgate - c.gcggb * vgb + c.gcgdb * vbd + c.gcgsb * vbs;
                ceqqb = cqbulk - c.gcbgb * vgb + c.gcbdb * vbd + c.gcbsb * vbs;
                ceqqd = cqdrn - c.gcdgb * vgb + c.gcddb * vbd + c.gcdsb * vbs;
            }
        }

        // load current vector
        let m = self.mult;
        let ceqbs = ty * (cbs - (gbs - gmin) * vbs);
        let ceqbd = ty * (cbd - (gbd - gmin) * vbd);
        ceqqg *= ty;
        ceqqb *= ty;
        ceqqd *= ty;
        let (xnrm, xrev, cdreq) = if self.mode >= 0.0 {
            (1.0, 0.0, ty * (cdrain - gds * vds - gm * vgs - gmbs * vbs))
        } else {
            (0.0, 1.0, -ty * (cdrain + gds * vds - gm * vgd - gmbs * vbd))
        };
        ck.rhs[self.g] -= m * ceqqg;
        ck.rhs[self.b] -= m * (ceqbs + ceqbd + ceqqb);
        ck.rhs[self.dp] += m * (ceqbd - cdreq - ceqqd);
        ck.rhs[self.sp] += m * (cdreq + ceqbs + ceqqg + ceqqb + ceqqd);

        let h = &self.h;
        let mat = &mut *ck.mat;
        let (gdpr, gspr) = (self.gdpr, self.gspr);
        mat[h[DD]] += m * gdpr;
        mat[h[GG]] += m * c.gcggb;
        mat[h[SS]] += m * gspr;
        mat[h[BB]] += m * (gbd + gbs - c.gcbgb - c.gcbdb - c.gcbsb);
        mat[h[DPDP]] += m * (gdpr + gds + gbd + xrev * (gm + gmbs) + c.gcddb);
        mat[h[SPSP]] += m * (gspr + gds + gbs + xnrm * (gm + gmbs) + c.gcssb);
        mat[h[DDP]] += m * (-gdpr);
        mat[h[GB]] += m * (-c.gcggb - c.gcgdb - c.gcgsb);
        mat[h[GDP]] += m * c.gcgdb;
        mat[h[GSP]] += m * c.gcgsb;
        mat[h[SSP]] += m * (-gspr);
        mat[h[BG]] += m * c.gcbgb;
        mat[h[BDP]] += m * (-gbd + c.gcbdb);
        mat[h[BSP]] += m * (-gbs + c.gcbsb);
        mat[h[DPD]] += m * (-gdpr);
        mat[h[DPG]] += m * ((xnrm - xrev) * gm + c.gcdgb);
        mat[h[DPB]] += m * (-gbd + (xnrm - xrev) * gmbs - c.gcdgb - c.gcddb - c.gcdsb);
        mat[h[DPSP]] += m * (-gds - xnrm * (gm + gmbs) + c.gcdsb);
        mat[h[SPG]] += m * (-(xnrm - xrev) * gm + c.gcsgb);
        mat[h[SPS]] += m * (-gspr);
        mat[h[SPB]] += m * (-gbs - (xnrm - xrev) * gmbs - c.gcsgb - c.gcsdb - c.gcssb);
        mat[h[SPDP]] += m * (-gds - xrev * (gm + gmbs) + c.gcsdb);
    }

    /// Small-signal conductance and capacitance matrices over
    /// (d', g, s', b) (`B1acLoad`).
    fn ac_matrices(&self) -> ([[f64; 4]; 4], [[f64; 4]; 4]) {
        let o = &self.op;
        let (gso, gdo, gbo) = self.overlaps_ac();
        let (xnrm, xrev) = if self.mode >= 0.0 {
            (1.0, 0.0)
        } else {
            (0.0, 1.0)
        };
        let xcdgb = o.cdgb - gdo;
        let xcddb = o.cddb + o.capbd + gdo;
        let xcdsb = o.cdsb;
        let xcsgb = -(o.cggb + o.cbgb + o.cdgb + gso);
        let xcsdb = -(o.cgdb + o.cbdb + o.cddb);
        let xcssb = o.capbs + gso - (o.cgsb + o.cbsb + o.cdsb);
        let xcggb = o.cggb + gdo + gso + gbo;
        let xcgdb = o.cgdb - gdo;
        let xcgsb = o.cgsb - gso;
        let xcbgb = o.cbgb - gbo;
        let xcbdb = o.cbdb - o.capbd;
        let xcbsb = o.cbsb - o.capbs;
        // 0 = d', 1 = g, 2 = s', 3 = b
        let mut c = [[0.0; 4]; 4];
        c[1][1] = xcggb;
        c[3][3] = -xcbgb - xcbdb - xcbsb;
        c[0][0] = xcddb;
        c[2][2] = xcssb;
        c[1][3] = -xcggb - xcgdb - xcgsb;
        c[1][0] = xcgdb;
        c[1][2] = xcgsb;
        c[3][1] = xcbgb;
        c[3][0] = xcbdb;
        c[3][2] = xcbsb;
        c[0][1] = xcdgb;
        c[0][3] = -xcdgb - xcddb - xcdsb;
        c[0][2] = xcdsb;
        c[2][1] = xcsgb;
        c[2][3] = -xcsgb - xcsdb - xcssb;
        c[2][0] = xcsdb;
        let (gm, gds, gmbs, gbd, gbs) = (o.gm, o.gds, o.gmbs, o.gbd, o.gbs);
        let mut g = [[0.0; 4]; 4];
        g[3][3] = gbd + gbs;
        g[0][0] = gds + gbd + xrev * (gm + gmbs);
        g[2][2] = gds + gbs + xnrm * (gm + gmbs);
        g[3][0] = -gbd;
        g[3][2] = -gbs;
        g[0][1] = (xnrm - xrev) * gm;
        g[0][3] = -gbd + (xnrm - xrev) * gmbs;
        g[0][2] = -gds - xnrm * (gm + gmbs);
        g[2][1] = -(xnrm - xrev) * gm;
        g[2][3] = -gbs - (xnrm - xrev) * gmbs;
        g[2][0] = -gds - xrev * (gm + gmbs);
        (g, c)
    }

    /// Reported terminal currents (d, g, s, b) without the multiplier, as
    /// LTspice writes them (oracle: conformance/bsim1, bsim2): `Id`
    /// subtracts the drain junction current a second time (`cd - cbd`, `cd`
    /// already holds `-cbd`) and has no charge current; `Is` closes the
    /// sum, so it carries the drain charge current. BSIM1's `Ig` and `Ib`
    /// are the gate and bulk charge currents in the n-type frame (not
    /// sign-flipped for PMOS) and `Ib` leaves the junction currents out;
    /// BSIM2's are the physical currents.
    fn currents(&self, st: &States) -> [f64; 4] {
        let s0 = &st.s[0];
        let ty = self.ty;
        let id = ty * (self.op.cd - self.op.cbd);
        let (ig, ib) = if self.level == 5 {
            (
                ty * s0[self.st + QG + 1],
                ty * (s0[self.st + QB + 1] + self.op.cbs + self.op.cbd),
            )
        } else {
            (s0[self.st + QG + 1], s0[self.st + QB + 1])
        };
        [id, ig, -(id + ig + ib), ib]
    }
}

impl DeviceGroup for Bsim12Group {
    fn kind(&self) -> &'static str {
        "M"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if d.gdpr != 0.0 {
                d.dp = a.internal_node(format!("{}#drain", d.name));
            }
            if d.gspr != 0.0 {
                d.sp = a.internal_node(format!("{}#source", d.name));
            }
            d.st = a.states(NSTATES);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let (dn, g, s, b, dp, sp) = (d.d, d.g, d.s, d.b, d.dp, d.sp);
            d.h = [
                m.entry(dn, dn),
                m.entry(g, g),
                m.entry(s, s),
                m.entry(b, b),
                m.entry(dp, dp),
                m.entry(sp, sp),
                m.entry(dn, dp),
                m.entry(g, b),
                m.entry(g, dp),
                m.entry(g, sp),
                m.entry(s, sp),
                m.entry(b, dp),
                m.entry(b, sp),
                m.entry(dp, sp),
                m.entry(dp, dn),
                m.entry(b, g),
                m.entry(dp, g),
                m.entry(sp, g),
                m.entry(sp, s),
                m.entry(dp, b),
                m.entry(sp, b),
                m.entry(sp, dp),
            ];
        }
        Ok(())
    }
    fn load(&mut self, ck: &mut LoadCtx) {
        for d in &mut self.devs {
            d.load(ck);
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        let w = ck.omega;
        for d in &self.devs {
            let (g, c) = d.ac_matrices();
            let m = d.mult;
            let h = &d.h;
            let hd = [
                [h[DPDP], h[DPG], h[DPSP], h[DPB]],
                [h[GDP], h[GG], h[GSP], h[GB]],
                [h[SPDP], h[SPG], h[SPSP], h[SPB]],
                [h[BDP], h[BG], h[BSP], h[BB]],
            ];
            for i in 0..4 {
                for j in 0..4 {
                    ck.mat[hd[i][j]] += Complex64::new(m * g[i][j], m * w * c[i][j]);
                }
            }
            let (gd, gs) = (m * d.gdpr, m * d.gspr);
            ck.mat[h[DD]] += gd;
            ck.mat[h[DPDP]] += gd;
            ck.mat[h[DDP]] -= gd;
            ck.mat[h[DPD]] -= gd;
            ck.mat[h[SS]] += gs;
            ck.mat[h[SPSP]] += gs;
            ck.mat[h[SSP]] -= gs;
            ck.mat[h[SPS]] -= gs;
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        for d in &self.devs {
            let m = d.mult;
            let mut push = |part: &'static str, a: usize, b: usize, psd: f64| {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part,
                    port: NoisePort::Current(a, b),
                    psd,
                })
            };
            push("rd", d.dp, d.d, c.thermal(d.gdpr * m));
            push("rs", d.sp, d.s, c.thermal(d.gspr * m));
            push("id", d.dp, d.sp, c.thermal(2.0 / 3.0 * (d.op.gm * m).abs()));
            let fl = if c.freq > 0.0 && d.kf != 0.0 {
                d.kf * m * (d.af * d.op.cd.abs().max(1e-38).ln()).exp()
                    / (c.freq * d.eff_w() * d.eff_l() * d.cox * d.cox)
            } else {
                0.0
            };
            push("1overf", d.dp, d.sp, fl);
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            for q in [QB, QG, QD] {
                dt = dt.min(c.charge_step(d.st + q));
            }
        }
        dt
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
            let k = d.mult;
            let [id, ig, is, ib] = d.currents(st);
            out.push(k * id);
            out.push(k * ig);
            out.push(k * ib);
            out.push(k * is);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let (g, c) = d.ac_matrices();
            let n = [d.dp, d.g, d.sp, d.b];
            let v: [Complex64; 4] = std::array::from_fn(|i| x[n[i]]);
            let mut i4 = [Complex64::new(0.0, 0.0); 4];
            for (i, ii) in i4.iter_mut().enumerate() {
                for j in 0..4 {
                    *ii += Complex64::new(g[i][j], w * c[i][j]) * v[j];
                }
            }
            let m = d.mult;
            out.push(i4[0] * m);
            out.push(i4[1] * m);
            out.push(i4[3] * m);
            out.push(i4[2] * m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::testutil::model;

    fn card(kind: &str, p: &[(&str, f64)]) -> ModelCard {
        ModelCard::new(Some(&model(kind, p)))
    }

    #[test]
    fn bsim1_regions_and_symmetry() {
        let c = card(
            "nmos",
            &[
                ("level", 4.0),
                ("vfb", -0.9),
                ("phi", 0.75),
                ("k1", 1.0),
                ("muz", 600.0),
                ("tox", 0.025),
                ("vdd", 5.0),
                ("mus", 650.0),
                ("u1", 0.03),
                ("n0", 1.3),
            ],
        );
        let p = b1::B1::new(&c, 2e-6, 10e-6).unwrap();
        // off: only subthreshold current; on: monotonic in vgs
        let off = p.eval(1.0, 0.0, -1.0, false);
        let on1 = p.eval(1.0, 0.0, 2.0, false);
        let on2 = p.eval(1.0, 0.0, 3.0, false);
        assert!(off.cdrain < 1e-9);
        assert!(on2.cdrain > on1.cdrain && on1.cdrain > 1e-5);
        // gm is the derivative of the current
        let h = 1e-6;
        let e0 = p.eval(1.0, -0.5, 2.0, true);
        let ep = p.eval(1.0, -0.5, 2.0 + h, true);
        let gm = (ep.cdrain - e0.cdrain) / h;
        assert!((gm - e0.gm).abs() < 1e-3 * e0.gm.abs());
        let ep = p.eval(1.0 + h, -0.5, 2.0, true);
        let gds = (ep.cdrain - e0.cdrain) / h;
        assert!((gds - e0.gds).abs() < 1e-2 * e0.gds.abs() + 1e-9);
        // charge conservation: qg + qb + qd + qs = 0 by construction, and
        // gate capacitance is positive
        assert!(e0.cggb > 0.0);
    }

    #[test]
    fn bsim2_derivatives() {
        let c = card(
            "nmos",
            &[
                ("level", 5.0),
                ("vbb", -5.0),
                ("vfb", -0.8),
                ("k1", 0.9),
                ("mu0", 500.0),
                ("mus0", 600.0),
                ("tox", 0.02),
            ],
        );
        let p = b2::B2::new(&c, 1e-6, 10e-6).unwrap();
        let h = 1e-6;
        for (vds, vgs) in [(0.2, 1.5), (3.0, 1.5), (1.0, 0.3)] {
            let e0 = p.eval(vds, -0.5, vgs, true);
            let ep = p.eval(vds, -0.5, vgs + h, true);
            let gm = (ep.cdrain - e0.cdrain) / h;
            assert!(
                (gm - e0.gm).abs() < 2e-3 * e0.gm.abs() + 1e-12,
                "vds={vds} vgs={vgs}: {gm} vs {}",
                e0.gm
            );
            let ep = p.eval(vds, -0.5, vgs + h, true);
            let cgg = (ep.qg - e0.qg) / h;
            assert!((cgg - e0.cggb).abs() < 2e-3 * e0.cggb.abs() + 1e-18);
        }
    }
}
