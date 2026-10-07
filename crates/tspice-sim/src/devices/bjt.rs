//! Bipolar transistor: Gummel–Poon (SPICE2/3 formulation, Nagel 1975;
//! Gummel & Poon 1970) with charge storage (depletion + transit-time
//! diffusion charge with Xtf/Vtf/Itf), current-dependent base resistance,
//! high-current roll-off with LTspice's `Nk` exponent, and the standard
//! SPICE temperature scaling.

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::junction::{self, depletion, pnjlim};
use super::{DeviceGroup, has_flag, mp, mpa, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

#[derive(Debug, Clone)]
struct BjtModel {
    pol: f64,
    is: f64,
    bf: f64,
    nf: f64,
    vaf: f64,
    ikf: f64,
    nk: f64,
    ise: f64,
    ne: f64,
    br: f64,
    nr: f64,
    var: f64,
    ikr: f64,
    isc: f64,
    nc: f64,
    rb: f64,
    irb: f64,
    rbm: f64,
    re: f64,
    rc: f64,
    cje: f64,
    vje: f64,
    mje: f64,
    tf: f64,
    xtf: f64,
    vtf: f64,
    itf: f64,
    cjc: f64,
    vjc: f64,
    mjc: f64,
    xcjc: f64,
    tr: f64,
    cjs: f64,
    vjs: f64,
    mjs: f64,
    xtb: f64,
    eg: f64,
    xti: f64,
    fc: f64,
    iss: f64,
    ns: f64,
    tnom: f64,
    kf: f64,
    af: f64,
}

impl BjtModel {
    fn new(m: Option<&Model>, p: &SimParams) -> Self {
        let pol = if m.is_some_and(|m| {
            m.kind.eq_ignore_ascii_case("pnp") || m.kind.eq_ignore_ascii_case("lpnp")
        }) {
            -1.0
        } else {
            1.0
        };
        let rb = mp(m, "rb", 0.0);
        let is = mp(m, "is", 1e-16);
        Self {
            pol,
            is,
            bf: mp(m, "bf", 100.0),
            nf: mp(m, "nf", 1.0),
            vaf: mpa(m, &["vaf", "va"], f64::INFINITY),
            ikf: mpa(m, &["ikf", "ik"], f64::INFINITY),
            nk: mp(m, "nk", 0.5),
            ise: mp(m, "ise", 0.0),
            ne: mp(m, "ne", 1.5),
            br: mp(m, "br", 1.0),
            nr: mp(m, "nr", 1.0),
            var: mpa(m, &["var", "vb"], f64::INFINITY),
            ikr: mp(m, "ikr", f64::INFINITY),
            isc: mp(m, "isc", 0.0),
            nc: mp(m, "nc", 2.0),
            rb,
            irb: mp(m, "irb", f64::INFINITY),
            rbm: mp(m, "rbm", rb),
            re: mp(m, "re", 0.0),
            rc: mp(m, "rc", 0.0),
            cje: mp(m, "cje", 0.0),
            vje: mpa(m, &["vje", "pe"], 0.75),
            mje: mpa(m, &["mje", "me"], 0.33),
            tf: mp(m, "tf", 0.0),
            xtf: mp(m, "xtf", 0.0),
            vtf: mp(m, "vtf", f64::INFINITY),
            itf: mp(m, "itf", 0.0),
            cjc: mp(m, "cjc", 0.0),
            vjc: mpa(m, &["vjc", "pc"], 0.75),
            mjc: mpa(m, &["mjc", "mc"], 0.33),
            xcjc: mp(m, "xcjc", 1.0),
            tr: mp(m, "tr", 0.0),
            cjs: mpa(m, &["cjs", "ccs"], 0.0),
            vjs: mpa(m, &["vjs", "ps"], 0.75),
            mjs: mpa(m, &["mjs", "ms"], 0.0),
            xtb: mp(m, "xtb", 0.0),
            eg: mp(m, "eg", 1.11),
            xti: mp(m, "xti", 3.0),
            fc: mp(m, "fc", 0.5),
            iss: mp(m, "iss", 0.0),
            ns: mp(m, "ns", 1.0),
            tnom: mp(m, "tnom", p.tnom) + junction::CTOK,
            kf: mp(m, "kf", 0.0),
            af: mp(m, "af", 1.0),
        }
    }
}

#[derive(Debug, Clone, Default)]
struct Op {
    gpi: f64,
    gmu: f64,
    gm: f64,
    go: f64,
    gx: f64,
    capbe: f64,
    capbc: f64,
    capbx: f64,
    capcs: f64,
    /// substrate junction DC conductance
    gcs: f64,
    /// d(Qbe)/d(Vbc) (transit-time cross term), raw capacitance.
    cbcx: f64,
    ic: f64,
    ib: f64,
    is: f64,
}

#[derive(Debug, Clone)]
struct Bjt {
    name: String,
    c: usize,
    b: usize,
    e: usize,
    s: usize,
    ci: usize,
    bi: usize,
    ei: usize,
    area: f64,
    temp: Option<f64>,
    off: bool,
    m: BjtModel,
    // temperature-scaled, area-scaled
    vt: f64,
    t_is: f64,
    t_bf: f64,
    t_br: f64,
    t_ise: f64,
    t_isc: f64,
    t_vje: f64,
    t_cje: f64,
    t_vjc: f64,
    t_cjc: f64,
    t_vjs: f64,
    t_cjs: f64,
    vcrit: f64,
    st: usize,
    h: Handles,
    op: Op,
}

#[derive(Debug, Clone, Default)]
struct Handles {
    cc: usize,
    bb: usize,
    ee: usize,
    cpcp: usize,
    bpbp: usize,
    epep: usize,
    ccp: usize,
    bbp: usize,
    eep: usize,
    cpc: usize,
    cpbp: usize,
    cpep: usize,
    bpb: usize,
    bpcp: usize,
    bpep: usize,
    epe: usize,
    epcp: usize,
    epbp: usize,
    ss: usize,
    scp: usize,
    cps: usize,
    bcp: usize,
    cpb: usize,
}

// state slots
const VBE: usize = 0;
const VBC: usize = 1;
const CC: usize = 2;
const CB: usize = 3;
const GPI: usize = 4;
const GMU: usize = 5;
const GM: usize = 6;
const GO: usize = 7;
const QBE: usize = 8;
const QBC: usize = 10;
const QBX: usize = 12;
const QCS: usize = 14;
const NSTATE: usize = 16;

impl Bjt {
    fn update_temp(&mut self, global: f64) {
        let t = self.temp.unwrap_or(global) + junction::CTOK;
        let m = &self.m;
        let tnom = m.tnom;
        self.vt = junction::vt(t);
        let ratlog = (t / tnom).ln();
        let ratio1 = t / tnom - 1.0;
        let factlog = ratio1 * m.eg.max(0.1) / self.vt + m.xti * ratlog;
        let factor = factlog.exp();
        let bfactor = (ratlog * m.xtb).exp();
        let a = self.area;
        self.t_is = m.is * factor * a;
        self.t_bf = m.bf * bfactor;
        self.t_br = m.br * bfactor;
        self.t_ise = m.ise * (factlog / m.ne).exp() / bfactor * a;
        self.t_isc = m.isc * (factlog / m.nc).exp() / bfactor * a;
        let (vje, cje) = junction::junction_temp(m.vje, m.cje, m.mje, tnom, t);
        let (vjc, cjc) = junction::junction_temp(m.vjc, m.cjc, m.mjc, tnom, t);
        let (vjs, cjs) = junction::junction_temp(m.vjs, m.cjs, m.mjs, tnom, t);
        self.t_vje = vje;
        self.t_cje = cje * a;
        self.t_vjc = vjc;
        self.t_cjc = cjc * a;
        self.t_vjs = vjs;
        self.t_cjs = cjs * a;
        self.vcrit = junction::vcrit(self.vt, self.t_is);
    }
}

#[derive(Debug, Default)]
pub struct BjtGroup {
    devs: Vec<Bjt>,
}

impl BjtGroup {
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        let area = param(e, &["area"]).unwrap_or(1.0) * param(e, &["m"]).unwrap_or(1.0);
        let s = if e.nodes.len() >= 4 {
            e.nodes[3] as usize
        } else {
            0
        };
        let mut d = Bjt {
            name: e.name.clone(),
            c: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            e: e.nodes[2] as usize,
            s,
            ci: e.nodes[0] as usize,
            bi: e.nodes[1] as usize,
            ei: e.nodes[2] as usize,
            area,
            temp: param(e, &["temp"]),
            off: has_flag(e, "off"),
            m: BjtModel::new(model, p),
            vt: 0.0,
            t_is: 0.0,
            t_bf: 0.0,
            t_br: 0.0,
            t_ise: 0.0,
            t_isc: 0.0,
            t_vje: 0.0,
            t_cje: 0.0,
            t_vjc: 0.0,
            t_cjc: 0.0,
            t_vjs: 0.0,
            t_cjs: 0.0,
            vcrit: 0.0,
            st: 0,
            h: Handles::default(),
            op: Op::default(),
        };
        d.update_temp(p.temp);
        self.devs.push(d);
        Ok(())
    }
}

#[inline]
fn junction_currents(v: f64, is: f64, n: f64, vt: f64, gmin: f64) -> (f64, f64) {
    let vtn = n * vt;
    let e = (v / vtn).min(700.0).exp();
    (is * (e - 1.0) + gmin * v, is * e / vtn + gmin)
}

impl DeviceGroup for BjtGroup {
    fn kind(&self) -> &'static str {
        "Q"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if d.m.rc > 0.0 {
                d.ci = a.internal_node(format!("{}#collector", d.name));
            }
            if d.m.rb > 0.0 {
                d.bi = a.internal_node(format!("{}#base", d.name));
            }
            if d.m.re > 0.0 {
                d.ei = a.internal_node(format!("{}#emitter", d.name));
            }
            d.st = a.states(NSTATE);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let (c, b, e, s, cp, bp, ep) = (d.c, d.b, d.e, d.s, d.ci, d.bi, d.ei);
            d.h = Handles {
                cc: m.entry(c, c),
                bb: m.entry(b, b),
                ee: m.entry(e, e),
                cpcp: m.entry(cp, cp),
                bpbp: m.entry(bp, bp),
                epep: m.entry(ep, ep),
                ccp: m.entry(c, cp),
                bbp: m.entry(b, bp),
                eep: m.entry(e, ep),
                cpc: m.entry(cp, c),
                cpbp: m.entry(cp, bp),
                cpep: m.entry(cp, ep),
                bpb: m.entry(bp, b),
                bpcp: m.entry(bp, cp),
                bpep: m.entry(bp, ep),
                epe: m.entry(ep, e),
                epcp: m.entry(ep, cp),
                epbp: m.entry(ep, bp),
                ss: m.entry(s, s),
                scp: m.entry(s, cp),
                cps: m.entry(cp, s),
                bcp: m.entry(b, cp),
                cpb: m.entry(cp, b),
            };
        }
        Ok(())
    }
    fn load(&mut self, ck: &mut LoadCtx) {
        let gmin = ck.p.gmin;
        for d in &mut self.devs {
            let m = &d.m;
            let pol = m.pol;
            let st = d.st;
            let x = ck.x;
            let vt = d.vt;
            let (mut vbe, mut vbc) = (pol * (x[d.bi] - x[d.ei]), pol * (x[d.bi] - x[d.ci]));
            let vbx = pol * (x[d.b] - x[d.ci]);
            let vcs = pol * (x[d.s] - x[d.ci]);
            if ck.init == InitMode::Junction {
                if d.off {
                    vbe = 0.0;
                    vbc = 0.0;
                } else {
                    vbe = d.vcrit;
                    vbc = 0.0;
                }
            } else {
                let s0 = &ck.st.s[0];
                let (vbe_o, vbc_o) = (s0[st + VBE], s0[st + VBC]);
                // device convergence test (SPICE style)
                let delvbe = vbe - vbe_o;
                let delvbc = vbc - vbc_o;
                let cchat = s0[st + CC] + (s0[st + GM] + s0[st + GO]) * delvbe
                    - (s0[st + GO] + s0[st + GMU]) * delvbc;
                let cbhat = s0[st + CB] + s0[st + GPI] * delvbe + s0[st + GMU] * delvbc;
                let (l1, l2);
                (vbe, l1) = pnjlim(vbe, vbe_o, vt, d.vcrit);
                (vbc, l2) = pnjlim(vbc, vbc_o, vt, d.vcrit);
                if l1 || l2 {
                    ck.noncon += 1;
                }
                // evaluated below; compare after computing cc/cb
                d.op.ic = cchat;
                d.op.ib = cbhat;
            }
            let check = ck.init != InitMode::Junction;
            let (cchat, cbhat) = (d.op.ic, d.op.ib);

            // --- DC currents
            let (cbe, gbe) = junction_currents(vbe, d.t_is, m.nf, vt, gmin);
            let (cben, gben) = if d.t_ise > 0.0 {
                junction_currents(vbe, d.t_ise, m.ne, vt, 0.0)
            } else {
                (0.0, 0.0)
            };
            let (cbc, gbc) = junction_currents(vbc, d.t_is, m.nr, vt, gmin);
            let (cbcn, gbcn) = if d.t_isc > 0.0 {
                junction_currents(vbc, d.t_isc, m.nc, vt, 0.0)
            } else {
                (0.0, 0.0)
            };
            let ova = if m.vaf.is_finite() && m.vaf != 0.0 {
                1.0 / m.vaf
            } else {
                0.0
            };
            let ovb = if m.var.is_finite() && m.var != 0.0 {
                1.0 / m.var
            } else {
                0.0
            };
            let oik = if m.ikf.is_finite() && m.ikf > 0.0 {
                1.0 / (m.ikf * d.area)
            } else {
                0.0
            };
            let oikr = if m.ikr.is_finite() && m.ikr > 0.0 {
                1.0 / (m.ikr * d.area)
            } else {
                0.0
            };
            let q1 = 1.0 / (1.0 - ova * vbc - ovb * vbe);
            let (qb, dqbdve, dqbdvc) = if oik == 0.0 && oikr == 0.0 {
                (q1, q1 * q1 * ovb, q1 * q1 * ova)
            } else {
                let q2 = oik * cbe + oikr * cbc;
                let arg = (1.0 + 4.0 * q2).max(1e-30);
                let nk = m.nk;
                let argn = arg.powf(nk);
                let qb = q1 * (1.0 + argn) / 2.0;
                let dargn = 2.0 * nk * argn / arg; // d(argn)/d(q2) / 2
                (
                    qb,
                    q1 * qb * ovb + q1 * dargn * oik * gbe,
                    q1 * qb * ova + q1 * dargn * oikr * gbc,
                )
            };
            let cc_dc = (cbe - cbc) / qb - cbc / d.t_br - cbcn;
            let cb_dc = cbe / d.t_bf + cben + cbc / d.t_br + cbcn;
            // base resistance
            let rbpr = m.rbm / d.area;
            let rbpi = (m.rb - m.rbm) / d.area;
            let mut gx = 0.0;
            if m.rb > 0.0 {
                let rbt = if m.irb.is_finite() && m.irb > 0.0 {
                    let arg1 = (cb_dc / (m.irb * d.area)).max(1e-9);
                    let arg2 = (-1.0 + (1.0 + 14.59025 * arg1).sqrt()) / 2.4317 / arg1.sqrt();
                    let t = arg2.tan();
                    rbpr + 3.0 * rbpi * (t - arg2) / arg2 / t / t
                } else {
                    rbpr + rbpi / qb
                };
                gx = if rbt > 0.0 { 1.0 / rbt } else { 1e12 };
            }
            let mut gpi = gbe / d.t_bf + gben;
            let mut gmu = gbc / d.t_br + gbcn;
            let go = (gbc + (cbe - cbc) * dqbdvc / qb) / qb;
            let gm = (gbe - (cbe - cbc) * dqbdve / qb) / qb - go;
            if check {
                let tol_c = ck.p.reltol * cchat.abs().max(cc_dc.abs()) + ck.p.abstol;
                let tol_b = ck.p.reltol * cbhat.abs().max(cb_dc.abs()) + ck.p.abstol;
                if (cchat - cc_dc).abs() > tol_c || (cbhat - cb_dc).abs() > tol_b {
                    ck.noncon += 1;
                }
            }
            {
                let s0 = &mut ck.st.s[0];
                s0[st + VBE] = vbe;
                s0[st + VBC] = vbc;
                s0[st + CC] = cc_dc;
                s0[st + CB] = cb_dc;
                s0[st + GPI] = gpi;
                s0[st + GMU] = gmu;
                s0[st + GM] = gm;
                s0[st + GO] = go;
            }
            // --- charges
            let (mut cbe_t, mut gbe_t) = (cbe, gbe);
            let mut cbcx = 0.0;
            if m.tf != 0.0 && vbe > 0.0 {
                let ovtf = if m.vtf.is_finite() && m.vtf != 0.0 {
                    1.0 / (1.44 * m.vtf)
                } else {
                    0.0
                };
                let mut argtf = 0.0;
                let mut arg2 = 0.0;
                let mut arg3 = 0.0;
                if m.xtf != 0.0 {
                    argtf = m.xtf;
                    if ovtf != 0.0 {
                        argtf *= (vbc * ovtf).exp();
                    }
                    arg2 = argtf;
                    if m.itf != 0.0 {
                        let temp = cbe / (cbe + m.itf * d.area);
                        argtf *= temp * temp;
                        arg2 = argtf * (3.0 - temp - temp);
                    }
                    arg3 = cbe * argtf * ovtf;
                }
                cbe_t = cbe * (1.0 + argtf) / qb;
                gbe_t = (gbe * (1.0 + arg2) - cbe_t * dqbdve) / qb;
                cbcx = m.tf * (arg3 - cbe_t * dqbdvc) / qb;
            }
            let (qde, cde) = depletion(vbe, d.t_cje, d.t_vje, m.mje, m.fc);
            let qbe = m.tf * cbe_t + qde;
            let capbe = m.tf * gbe_t + cde;
            let (qdc, cdc) = depletion(vbc, d.t_cjc * m.xcjc, d.t_vjc, m.mjc, m.fc);
            let qbc = m.tr * cbc + qdc;
            let capbc = m.tr * gbc + cdc;
            let (qbx, capbx) = depletion(vbx, d.t_cjc * (1.0 - m.xcjc), d.t_vjc, m.mjc, m.fc);
            let (qcs, capcs) = if m.mjs == 0.0 {
                (d.t_cjs * vcs, d.t_cjs)
            } else {
                depletion(vcs, d.t_cjs, d.t_vjs, m.mjs, m.fc)
            };
            {
                let s0 = &mut ck.st.s[0];
                s0[st + QBE] = qbe;
                s0[st + QBC] = qbc;
                s0[st + QBX] = qbx;
                s0[st + QCS] = qcs;
            }
            let ag0 = ck.integrate(st + QBE);
            ck.integrate(st + QBC);
            ck.integrate(st + QBX);
            ck.integrate(st + QCS);
            let (cqbe, cqbc, cqbx, cqcs) = {
                let s0 = &ck.st.s[0];
                (
                    s0[st + QBE + 1],
                    s0[st + QBC + 1],
                    s0[st + QBX + 1],
                    s0[st + QCS + 1],
                )
            };
            let mut cc = cc_dc;
            let mut cb = cb_dc;
            let mut geqcb = 0.0;
            let mut geqbx = 0.0;
            // substrate junction (present when Cjs or Iss is given), with gmin
            let (ics_dc, gcs_dc) = if d.t_cjs > 0.0 || m.iss > 0.0 {
                junction_currents(vcs, m.iss * d.area, m.ns, vt, gmin)
            } else {
                (0.0, 0.0)
            };
            let cqcs = cqcs + ics_dc;
            let mut gccs = gcs_dc;
            if ag0 != 0.0 {
                gpi += capbe * ag0;
                cb += cqbe;
                gmu += capbc * ag0;
                cb += cqbc;
                cc -= cqbc;
                geqcb = cbcx * ag0;
                geqbx = capbx * ag0;
                gccs += capcs * ag0;
            }
            d.op = Op {
                gpi: gbe / d.t_bf + gben,
                gmu: gbc / d.t_br + gbcn,
                gm,
                go,
                gx,
                capbe,
                capbc,
                capbx,
                capcs,
                gcs: gcs_dc,
                cbcx,
                ic: pol * (cc - cqbx - cqcs),
                ib: pol * (cb + cqbx),
                is: pol * cqcs,
            };
            // --- stamps
            let gcpr = if m.rc > 0.0 { d.area / m.rc } else { 0.0 };
            let gepr = if m.re > 0.0 { d.area / m.re } else { 0.0 };
            let ceqbe = pol * (cc + cb - vbe * (gm + go + gpi) + vbc * (go - geqcb));
            let ceqbc = pol * (-cc + vbe * (gm + go) - vbc * (gmu + go));
            let ceqbx = pol * (cqbx - vbx * geqbx);
            let ceqcs = pol * (cqcs - vcs * gccs);
            ck.rhs[d.b] += -ceqbx;
            ck.rhs[d.ci] += ceqcs + ceqbx + ceqbc;
            ck.rhs[d.bi] += -ceqbe - ceqbc;
            ck.rhs[d.ei] += ceqbe;
            ck.rhs[d.s] += -ceqcs;
            let h = &d.h;
            let mat = &mut *ck.mat;
            mat[h.cc] += gcpr;
            mat[h.bb] += gx + geqbx;
            mat[h.ee] += gepr;
            mat[h.cpcp] += gmu + go + gcpr + gccs + geqbx;
            mat[h.bpbp] += gx + gpi + gmu + geqcb;
            mat[h.epep] += gpi + gepr + gm + go;
            mat[h.ccp] -= gcpr;
            mat[h.bbp] -= gx;
            mat[h.eep] -= gepr;
            mat[h.cpc] -= gcpr;
            mat[h.cpbp] += -gmu + gm;
            mat[h.cpep] += -gm - go;
            mat[h.bpb] -= gx;
            mat[h.bpcp] += -gmu - geqcb;
            mat[h.bpep] -= gpi;
            mat[h.epe] -= gepr;
            mat[h.epcp] += -go + geqcb;
            mat[h.epbp] += -gpi - gm - geqcb;
            mat[h.ss] += gccs;
            mat[h.scp] -= gccs;
            mat[h.cps] -= gccs;
            mat[h.bcp] -= geqbx;
            mat[h.cpb] -= geqbx;
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // SPICE3 BJT noise: thermal noise of rc, rb (current-dependent rbb)
        // and re; collector and base shot noise; base flicker noise.
        for d in &self.devs {
            let o = &d.op;
            let m = &d.m;
            let mut push = |part: &'static str, a: usize, b: usize, psd: f64| {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part,
                    port: NoisePort::Current(a, b),
                    psd,
                })
            };
            let g = |r: f64| if r > 0.0 { d.area / r } else { 0.0 };
            push("rc", d.c, d.ci, c.thermal(g(m.rc)));
            push(
                "rb",
                d.b,
                d.bi,
                if d.bi != d.b { c.thermal(o.gx) } else { 0.0 },
            );
            push("re", d.e, d.ei, c.thermal(g(m.re)));
            push("sic", d.ci, d.ei, c.shot(o.ic));
            push("sib", d.bi, d.ei, c.shot(o.ib));
            push("fib", d.bi, d.ei, c.flicker(m.kf, m.af, o.ib));
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        let w = ck.omega;
        for d in &self.devs {
            let o = &d.op;
            let m = &d.m;
            let gcpr = if m.rc > 0.0 { d.area / m.rc } else { 0.0 };
            let gepr = if m.re > 0.0 { d.area / m.re } else { 0.0 };
            let j = |c: f64| Complex64::new(0.0, w * c);
            let gpi = Complex64::new(o.gpi, 0.0) + j(o.capbe);
            let gmu = Complex64::new(o.gmu, 0.0) + j(o.capbc);
            let geqcb = j(o.cbcx);
            let geqbx = j(o.capbx);
            let gccs = Complex64::new(o.gcs, w * o.capcs);
            let (gm, go, gx) = (o.gm, o.go, o.gx);
            let h = &d.h;
            let mat = &mut *ck.mat;
            mat[h.cc] += gcpr;
            mat[h.bb] += gx + geqbx;
            mat[h.ee] += gepr;
            mat[h.cpcp] += gmu + go + gcpr + gccs + geqbx;
            mat[h.bpbp] += gx + gpi + gmu + geqcb;
            mat[h.epep] += gpi + gepr + gm + go;
            mat[h.ccp] -= gcpr;
            mat[h.bbp] -= gx;
            mat[h.eep] -= gepr;
            mat[h.cpc] -= gcpr;
            mat[h.cpbp] += -gmu + gm;
            mat[h.cpep] += -gm - go;
            mat[h.bpb] -= gx;
            mat[h.bpcp] += -gmu - geqcb;
            mat[h.bpep] -= gpi;
            mat[h.epe] -= gepr;
            mat[h.epcp] += -go + geqcb;
            mat[h.epbp] += -gpi - gm - geqcb;
            mat[h.ss] += gccs;
            mat[h.scp] -= gccs;
            mat[h.cps] -= gccs;
            mat[h.bcp] -= geqbx;
            mat[h.cpb] -= geqbx;
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            for q in [QBE, QBC, QBX, QCS] {
                dt = dt.min(c.charge_step(d.st + q));
            }
        }
        dt
    }
    fn set_temp(&mut self, temp: f64, _p: &SimParams) {
        for d in &mut self.devs {
            d.update_temp(temp);
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            let n = dev_display(&d.name);
            for t in ["Ic", "Ib", "Ie", "Is"] {
                out.push(OutVar {
                    name: format!("{t}({n})"),
                    kind: VarKind::DeviceCurrent,
                });
            }
        }
    }
    fn eval_outputs(&self, _x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let o = &d.op;
            out.push(o.ic);
            out.push(o.ib);
            out.push(-(o.ic + o.ib + o.is));
            out.push(o.is);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let o = &d.op;
            let j = |c: f64| Complex64::new(0.0, w * c);
            let vbe = x[d.bi] - x[d.ei];
            let vbc = x[d.bi] - x[d.ci];
            let vbx = x[d.b] - x[d.ci];
            let vcs = x[d.s] - x[d.ci];
            // linearized core currents (small-signal; polarity cancels)
            let icore =
                vbe * o.gm + (vbe - vbc) * o.go - vbc * (Complex64::new(o.gmu, 0.0) + j(o.capbc));
            let ibcore = vbe * (Complex64::new(o.gpi, 0.0) + j(o.capbe))
                + vbc * (Complex64::new(o.gmu, 0.0) + j(o.capbc))
                + vbc * j(o.cbcx);
            let ibx = vbx * j(o.capbx);
            let ics = vcs * Complex64::new(o.gcs, w * o.capcs);
            let ic = icore - ibx - ics;
            let ib = ibcore + ibx;
            out.push(ic);
            out.push(ib);
            out.push(-(ic + ib + ics));
            out.push(ics);
        }
    }
}
