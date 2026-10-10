//! Bipolar transistor, level 1: modified Gummel–Poon model (LTspice dialect).
//!
//! - Gummel–Poon core (Gummel & Poon 1970; SPICE2/3 formulation, Nagel
//!   1975) with LTspice's `Nk` roll-off exponent and separate `Ibe`/`Ibc`
//!   base saturation currents;
//! - charge storage: depletion (with `Xcjc`/`Xcjc2` split) and transit-time
//!   diffusion charge (`Xtf`/`Vtf`/`Itf`); current-dependent base resistance;
//! - excess phase `Ptf` (SPICE3's second-order Bessel approximation in
//!   transient, a pure delay of the transport current in AC);
//! - quasi-saturation (Kull, Nagel, Lee, Lloyd, Prendergast & Dirks, IEEE
//!   TED 32(6), 1985: `Rco`, `Gamma`, `Qco`, `Vo`);
//! - substrate junction (`Cjs`/`Iss`, vertical or lateral geometry);
//! - B-E breakdown (`BVbe`) and C-B avalanche multiplication (`BVcbo`);
//! - the standard SPICE temperature scaling plus the linear/quadratic
//!   resistor, Early voltage and knee current temperature coefficients.
//!
//! VBIC (level 4/9) lives in [`super::vbic`].
//!
//! The equations are evaluated once with dual numbers and stamped through
//! the generic [`Kernel`].

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::ad::Dual;
use super::junction::{self, depletion_d, pnjlim};
use super::kernel::Kernel;
use super::{DeviceGroup, has_flag, mgiven, mp, mpa, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

const NC: usize = 13;
type D = Dual<NC>;

// local terminals
const TC: usize = 0;
const TB: usize = 1;
const TE: usize = 2;
const TS: usize = 3;
const TCX: usize = 4;
const TBI: usize = 5;
const TEI: usize = 6;
const TCI: usize = 7;
const TPE: usize = 8; // parasitic PNP emitter behind its own Rb (p_renode != 0)
const NT: usize = 9;

// controls
const UBE: usize = 0; // bi-ei
const UBC: usize = 1; // bi-ci
const UBX: usize = 2; // b-cx
const UCS: usize = 3; // s-cx (or s-bi for lateral devices)
const UBN: usize = 4; // bi-cx
const URB: usize = 5; // b-bi
const URC: usize = 6; // c-cx
const URE: usize = 7; // e-ei
const UCS2: usize = 8; // s-c (or s-b for lateral devices)
const UBCE: usize = 9; // b-c (with Xcjc2: the external part of Cjc)
const UPEB: usize = 10; // parasitic PNP emitter-base
const UPSB: usize = 11; // parasitic PNP collector(substrate)-base
const URP: usize = 12; // b-pe (parasitic emitter resistor)

// charge branches: QBE bi-ei, QBC bi-ci, QBX b-cx, QBN bi-cx, QCS s-cx
// (s-bi lateral), QCS2 s-c (s-b lateral), QX2 b-c

#[derive(Debug, Clone)]
struct BjtModel {
    pol: f64,
    lateral: bool,
    /// `subs<0` on an NPN/PNP card (oracle, coverage bjt_ac3): only the
    /// `Xcjs` part of Cjs is in the circuit (substrate to internal base);
    /// LTspice still reports the `1-Xcjs` part in `.ac` Ic/Is, as a
    /// capacitance from the collector terminal to the substrate that
    /// loads nothing (its zero-bias value, whatever `Mjs`).
    cs_ghost: bool,
    is: f64,
    ibe: f64,
    ibc: f64,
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
    ptf: f64,
    cjc: f64,
    vjc: f64,
    mjc: f64,
    xcjc: f64,
    xcjc2: f64,
    tr: f64,
    cjs: f64,
    vjs: f64,
    mjs: f64,
    xcjs: f64,
    xtb: f64,
    eg: f64,
    xti: f64,
    fc: f64,
    iss: f64,
    ns: f64,
    bvbe: f64,
    ibvbe: f64,
    nbvbe: f64,
    bvcbo: f64,
    nbvcbo: f64,
    // quasi-saturation
    rco: f64,
    gamma: f64,
    qco: f64,
    vo: f64,
    cn: f64,
    dd: f64,
    vg: f64,
    quasimod: bool,
    // temperature coefficients
    tre: (f64, f64),
    trb: (f64, f64),
    trc: (f64, f64),
    trbm: (f64, f64),
    tvaf: (f64, f64),
    tvar: (f64, f64),
    tikf: (f64, f64),
    tbvcbo: (f64, f64),
    tnom: f64,
    kf: f64,
    af: f64,
    /// LTspice's parasitic substrate PNP (`p_*` parameters): emitter at
    /// the internal base, base at the intrinsic collector, collector at
    /// the substrate. Present when any `p_` parameter is given.
    par: Option<Parasitic>,
}

#[derive(Debug, Clone)]
struct Parasitic {
    /// `p_renode`: 0 puts the emitter on the base terminal with the
    /// current continued linearly past the point where its conductance
    /// reaches 1/Rb; otherwise the emitter sits behind its own copy of Rb
    /// (oracle).
    renode: bool,
    is: f64,
    bf: f64,
    nf: f64,
    vaf: f64,
    ikf: f64,
    isc: f64,
    nc: f64,
    eg: f64,
    xti: f64,
    xtb: f64,
    tikf: (f64, f64),
}

impl BjtModel {
    fn new(m: Option<&Model>, p: &SimParams) -> Self {
        let kind = m.map(|m| m.kind.to_ascii_lowercase()).unwrap_or_default();
        let pol = if kind == "pnp" || kind == "lpnp" {
            -1.0
        } else {
            1.0
        };
        // Substrate geometry: vertical (substrate junction to the
        // collector) unless `subs` is negative or the type is `LPNP`/`LNPN`
        // (lateral: substrate junction to the base). Oracle: `subs=2` and
        // the PNP default are vertical.
        let lateral_type = kind == "lpnp" || kind == "lnpn";
        let lateral = lateral_type || mp(m, "subs", 1.0) < 0.0;
        let rb = mp(m, "rb", 0.0);
        let is = mp(m, "is", 1e-16);
        let tc = |a: &str, b: &str| (mp(m, a, 0.0), mp(m, b, 0.0));
        Self {
            pol,
            lateral,
            cs_ghost: lateral && !lateral_type,
            is,
            ibe: mp(m, "ibe", is),
            ibc: mp(m, "ibc", is),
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
            ptf: mp(m, "ptf", 0.0),
            cjc: mp(m, "cjc", 0.0),
            vjc: mpa(m, &["vjc", "pc"], 0.75),
            mjc: mpa(m, &["mjc", "mc"], 0.33),
            xcjc: mp(m, "xcjc", 1.0),
            // a given Xcjc2 (even 0) selects the Xcjc2 split (oracle)
            xcjc2: if mgiven(m, "xcjc2") {
                mp(m, "xcjc2", 0.0)
            } else {
                -1.0
            },
            tr: mp(m, "tr", 0.0),
            cjs: mpa(m, &["cjs", "ccs"], 0.0),
            vjs: mpa(m, &["vjs", "ps"], 0.75),
            mjs: mpa(m, &["mjs", "ms"], 0.0),
            // LPNP/LNPN ignore Xcjs (oracle)
            xcjs: if lateral_type {
                1.0
            } else {
                mp(m, "xcjs", 1.0)
            },
            xtb: mp(m, "xtb", 0.0),
            eg: mp(m, "eg", 1.11),
            xti: mp(m, "xti", 3.0),
            fc: mp(m, "fc", 0.5),
            iss: mp(m, "iss", 0.0),
            ns: mp(m, "ns", 1.0),
            bvbe: mp(m, "bvbe", f64::INFINITY),
            ibvbe: mp(m, "ibvbe", 1e-10),
            nbvbe: mp(m, "nbvbe", 1.0),
            bvcbo: mp(m, "bvcbo", f64::INFINITY),
            nbvcbo: mp(m, "nbvcbo", 5.0),
            rco: mp(m, "rco", 0.0),
            gamma: mp(m, "gamma", 1e-11),
            qco: mp(m, "qco", 0.0),
            vo: mp(m, "vo", 10.0),
            cn: mp(m, "cn", if pol < 0.0 { 2.2 } else { 2.42 }),
            dd: mp(m, "d", if pol < 0.0 { 0.52 } else { 0.87 }),
            vg: mp(m, "vg", 1.206),
            quasimod: mp(m, "quasimod", 0.0) != 0.0,
            tre: tc("tre1", "tre2"),
            trb: tc("trb1", "trb2"),
            trc: tc("trc1", "trc2"),
            trbm: if mgiven(m, "trbm1") || mgiven(m, "trbm2") {
                tc("trbm1", "trbm2")
            } else {
                tc("trm1", "trm2")
            },
            tvaf: tc("tvaf1", "tvaf2"),
            tvar: tc("tvar1", "tvar2"),
            tikf: tc("tikf1", "tikf2"),
            tbvcbo: tc("tbvcbo1", "tbvcbo2"),
            tnom: mp(m, "tnom", p.tnom) + junction::CTOK,
            kf: mp(m, "kf", 0.0),
            af: mp(m, "af", 1.0),
            par: if m.is_some_and(|m| m.params.keys().any(|k| k.starts_with("p_"))) {
                Some(Parasitic {
                    renode: mp(m, "p_renode", 0.0) != 0.0,
                    is: mp(m, "p_is", 1e-16),
                    bf: mp(m, "p_bf", 100.0),
                    nf: mp(m, "p_nf", 1.0),
                    vaf: mp(m, "p_vaf", f64::INFINITY),
                    ikf: mp(m, "p_ikf", f64::INFINITY),
                    isc: mp(m, "p_isc", 0.0),
                    nc: mp(m, "p_nc", 2.0),
                    eg: mp(m, "p_eg", mp(m, "eg", 1.11)),
                    xti: mp(m, "p_xti", mpa(m, &["xti", "pt"], 3.0)),
                    xtb: mp(m, "p_xtb", mp(m, "xtb", 0.0)),
                    tikf: (mp(m, "p_tikf1", 0.0), mp(m, "p_tikf2", 0.0)),
                })
            } else {
                None
            },
        }
    }
}

/// Temperature-scaled, area-scaled parameters.
#[derive(Debug, Clone, Default)]
struct TempParams {
    vt: f64,
    is: f64,
    ibe: f64,
    ibc: f64,
    bf: f64,
    br: f64,
    ise: f64,
    isc: f64,
    iss: f64,
    vje: f64,
    cje: f64,
    vjc: f64,
    cjc: f64,
    vjs: f64,
    cjs: f64,
    vaf: f64,
    var: f64,
    ikf: f64,
    ikr: f64,
    itf: f64,
    rb: f64,
    rbm: f64,
    re: f64,
    rc: f64,
    irb: f64,
    bvcbo: f64,
    ibvbe: f64,
    rco: f64,
    vo: f64,
    gamma: f64,
    qco: f64,
    vcrit: f64,
    // parasitic PNP
    p_is: f64,
    p_bf: f64,
    p_isc: f64,
    p_ikf: f64,
}

#[derive(Debug, Clone, Default)]
struct Op {
    gx: f64,
    /// Reported-only collector-substrate capacitance (`cs_ghost`).
    c_ghost: f64,
    /// d(Ic core)/d(Vbe) (gm + go in SPICE terms), for the AC excess phase.
    gmo: f64,
}

#[derive(Debug, Clone)]
struct Bjt {
    name: String,
    area: f64,
    temp: Option<f64>,
    /// Model `t_rel_gobal`: offset from the circuit temperature.
    dtemp: f64,
    off: bool,
    m: BjtModel,
    t: TempParams,
    k: Kernel<NC>,
    /// Excess-phase state slots (collector transport current history).
    st_ex: usize,
    h_ex: [usize; 4],
    op: Op,
}

fn r_temp(r: f64, tc: (f64, f64), dt: f64) -> f64 {
    r * (1.0 + tc.0 * dt + tc.1 * dt * dt)
}

impl Bjt {
    fn update_temp(&mut self, global: f64) {
        let t = self.temp.unwrap_or(global + self.dtemp) + junction::CTOK;
        let m = &self.m;
        let tnom = m.tnom;
        let dt = t - tnom;
        let vt = junction::vt(t);
        let ratlog = (t / tnom).ln();
        let ratio1 = t / tnom - 1.0;
        let factlog = ratio1 * m.eg.max(0.1) / vt + m.xti * ratlog;
        let factor = factlog.exp();
        let bfactor = (ratlog * m.xtb).exp();
        let a = self.area;
        let mut tp = TempParams {
            vt,
            is: m.is * factor * a,
            ibe: m.ibe * factor * a,
            ibc: m.ibc * factor * a,
            bf: m.bf * bfactor,
            br: m.br * bfactor,
            ise: m.ise * (factlog / m.ne).exp() / bfactor * a,
            isc: m.isc * (factlog / m.nc).exp() / bfactor * a,
            // like Ise/Isc, Iss also scales with 1/bfactor (oracle)
            iss: m.iss * (factlog / m.ns).exp() / bfactor * a,
            ..Default::default()
        };
        let (vje, cje) = junction::junction_temp(m.vje, m.cje, m.mje, tnom, t);
        let (vjc, cjc) = junction::junction_temp(m.vjc, m.cjc, m.mjc, tnom, t);
        let (vjs, cjs) = junction::junction_temp(m.vjs, m.cjs, m.mjs, tnom, t);
        tp.vje = vje;
        tp.cje = cje * a;
        tp.vjc = vjc;
        tp.cjc = cjc * a;
        tp.vjs = vjs;
        tp.cjs = cjs * a;
        tp.vaf = r_temp(m.vaf, m.tvaf, dt);
        tp.var = r_temp(m.var, m.tvar, dt);
        tp.ikf = r_temp(m.ikf, m.tikf, dt) * a;
        tp.ikr = m.ikr * a;
        tp.itf = m.itf * a;
        tp.irb = m.irb * a;
        tp.rb = r_temp(m.rb, m.trb, dt) / a;
        tp.rbm = r_temp(m.rbm, m.trbm, dt) / a;
        tp.re = r_temp(m.re, m.tre, dt) / a;
        tp.rc = r_temp(m.rc, m.trc, dt) / a;
        tp.bvcbo = r_temp(m.bvcbo, m.tbvcbo, dt);
        tp.ibvbe = m.ibvbe * a;
        // quasi-saturation
        let ratio = t / tnom;
        if m.quasimod {
            tp.rco = m.rco * ratio.powf(m.cn) / a;
            tp.vo = m.vo * ratio.powf(m.cn - m.dd);
            tp.gamma = m.gamma * ratio.powi(3) * (m.vg / junction::vt(tnom) - m.vg / vt).exp();
        } else {
            tp.rco = m.rco / a;
            tp.vo = m.vo;
            tp.gamma = m.gamma;
        }
        tp.qco = m.qco * a;
        tp.vcrit = junction::vcrit(vt, tp.is);
        if let Some(pp) = &m.par {
            let fl = ratio1 * pp.eg.max(0.1) / vt + pp.xti * ratlog;
            let bfp = (ratlog * pp.xtb).exp();
            tp.p_is = pp.is * fl.exp() * a;
            tp.p_bf = pp.bf * bfp;
            tp.p_isc = pp.isc * (fl / pp.nc).exp() / bfp * a;
            tp.p_ikf = r_temp(pp.ikf, pp.tikf, dt) * a;
        }
        self.t = tp;
    }

    /// Evaluate the model at the (polarity-normalized) controls `u`.
    /// Returns terminal currents (into the device) and charges.
    fn eval(&self, u: &[f64; NC], gmin: f64, ex: Option<ExcessPhase>) -> Eval {
        let m = &self.m;
        let t = &self.t;
        let x: [D; NC] = std::array::from_fn(|k| D::var(u[k], k));
        let vt = t.vt;
        let (vbe, vbc, vbx, vcs, vbn) = (x[UBE], x[UBC], x[UBX], x[UCS], x[UBN]);
        let jexp = |v: D, is: f64, n: f64| -> (D, D) {
            // (is*(exp-1), exp) with a numerical cap
            let e = (v / (n * vt)).minf(700.0).exp();
            (is * (e - 1.0), e)
        };
        // junction currents (with gmin across both junctions, SPICE); `Ibe`
        // and `Ibc` (default `Is`) set the B-E and B-C saturation currents
        // of both the transport and the ideal base currents (oracle)
        // gmin shunts the junctions themselves; it is not part of the
        // transport current (oracle: an off device with Vcb=10 V has
        // Ie = -Is, not -Is - gmin*Vcb)
        let cbe = jexp(vbe, t.ibe, m.nf).0;
        let cbc = jexp(vbc, t.ibc, m.nr).0;
        let (ibe_id, ibc_id) = (cbe, cbc);
        let cben = if t.ise > 0.0 {
            jexp(vbe, t.ise, m.ne).0
        } else {
            D::cst(0.0)
        };
        let cbcn = if t.isc > 0.0 {
            jexp(vbc, t.isc, m.nc).0
        } else {
            D::cst(0.0)
        };
        let inv = |v: f64| {
            if v.is_finite() && v != 0.0 {
                1.0 / v
            } else {
                0.0
            }
        };
        let (ova, ovb) = (inv(t.vaf), inv(t.var));
        let (oik, oikr) = (
            if t.ikf > 0.0 { inv(t.ikf) } else { 0.0 },
            if t.ikr > 0.0 { inv(t.ikr) } else { 0.0 },
        );
        let q1 = (1.0 - ova * vbc - ovb * vbe).recip();
        let qb = if oik == 0.0 && oikr == 0.0 {
            q1
        } else {
            let q2 = oik * cbe + oikr * cbc;
            let arg = (1.0 + 4.0 * q2).maxf(1e-30);
            q1 * (1.0 + arg.powf(m.nk)) / 2.0
        };
        // excess phase: delayed transport current
        let (cex, cc_hist) = match ex {
            Some(e) => (cbe * e.arg3, Some(e.cc)),
            None => (cbe, None),
        };
        let itr = (cex - cbc) / qb;
        let mut cc = itr - ibc_id / t.br - cbcn - gmin * vbc;
        if let Some(h) = cc_hist {
            cc += h;
        }
        let ex_state = cc_hist.map(|h| h + cex.v / qb.v);
        let mut cb = ibe_id / t.bf + cben + ibc_id / t.br + cbcn + gmin * (vbe + vbc);
        // B-E breakdown
        if m.bvbe.is_finite() {
            let vtb = m.nbvbe * vt;
            let e = ((-(m.bvbe + vbe)) / vtb).minf(700.0).exp();
            cb -= t.ibvbe * e;
        }
        let cb_rb = cb.v;
        // C-B avalanche multiplication (Miller): Ic * (M - 1) flows c -> b
        if t.bvcbo.is_finite() && t.bvcbo > 0.0 {
            let vcb = -vbc;
            if vcb.v > 0.0 {
                // LTspice limits Vcb/BVcbo (not the power) just below 1:
                // at and above BVcbo M-1 is 2e6 with nBVcbo=5 and 1e7
                // with nBVcbo=1 (oracle, re/docs/spec/answers.md)
                let r = (vcb / t.bvcbo).minf(1.0 - 1e-7).powf(m.nbvcbo);
                let mm1 = r / (1.0 - r);
                let iav = itr * mm1;
                cc += iav;
                cb -= iav;
            }
        }
        // base resistance (stamped as a linear conductance, SPICE)
        let mut gx = 0.0;
        if t.rb > 0.0 {
            let rbpr = t.rbm;
            let rbpi = t.rb - t.rbm;
            let rbt = if t.irb.is_finite() && t.irb > 0.0 {
                let arg1 = (cb_rb / t.irb).max(1e-9);
                let arg2 = (-1.0 + (1.0 + 14.59025 * arg1).sqrt()) / 2.4317 / arg1.sqrt();
                let tn = arg2.tan();
                rbpr + 3.0 * rbpi * (tn - arg2) / arg2 / tn / tn
            } else {
                rbpr + rbpi / qb.v
            };
            gx = if rbt > 0.0 { 1.0 / rbt } else { 1e12 };
        }
        // quasi-saturation: epi-layer current from cx to ci
        let mut iepi = D::cst(0.0);
        let mut qo = D::cst(0.0);
        let mut qw = D::cst(0.0);
        if t.rco > 0.0 {
            let kf = |v: D| (1.0 + t.gamma * (v / vt).minf(700.0).exp()).sqrt();
            let kc = kf(vbc);
            let kn = kf(vbn);
            let vrc = vbc - vbn;
            let num = vt * (kc - kn - ((1.0 + kc) / (1.0 + kn)).ln()) + vrc;
            let den = t.rco * (1.0 + vrc.abs() / t.vo);
            iepi = num / den;
            if t.qco > 0.0 {
                qo = t.qco * (kc - 1.0 - t.gamma / 2.0);
                qw = t.qco * (kn - 1.0 - t.gamma / 2.0);
            }
        }
        // substrate junction; a lateral device's substrate junction faces
        // the base, with the opposite orientation
        let ss = if m.lateral { -1.0 } else { 1.0 };
        let vcs = ss * vcs;
        let ics = if t.cjs > 0.0 || t.iss > 0.0 {
            ss * (jexp(vcs, t.iss, m.ns).0 + gmin * vcs)
        } else {
            D::cst(0.0)
        };
        // parasitic substrate PNP (vertical devices)
        let (mut ip_e, mut ip_b, mut ip_c) = (D::cst(0.0), D::cst(0.0), D::cst(0.0));
        if let Some(pp) = &m.par {
            let veb = x[UPEB];
            let vsc = x[UPSB];
            let nvt = pp.nf * vt;
            // p_renode=0: past vk the current rises linearly with slope 1/Rb
            let vk = if !pp.renode && t.rb > 0.0 {
                nvt * (nvt / (t.rb * t.p_is)).ln()
            } else {
                f64::INFINITY
            };
            let fwd = if veb.v > vk {
                t.p_is * ((vk / nvt).exp() - 1.0) + (veb - vk) / t.rb
            } else {
                t.p_is * ((veb / nvt).minf(700.0).exp() - 1.0)
            };
            let rev = t.p_is * ((vsc / vt).minf(700.0).exp() - 1.0);
            let q1 = (1.0 - inv(pp.vaf) * vsc).recip();
            let qbp = if t.p_ikf.is_finite() && t.p_ikf > 0.0 {
                q1 * (1.0 + (1.0 + 4.0 * fwd / t.p_ikf).maxf(1e-30).sqrt()) / 2.0
            } else {
                q1
            };
            let it = (fwd - rev) / qbp;
            let leak = if t.p_isc > 0.0 {
                t.p_isc * ((vsc / (pp.nc * vt)).minf(700.0).exp() - 1.0)
            } else {
                D::cst(0.0)
            };
            // gmin across both parasitic junctions, in the base currents
            // only (oracle)
            let ibe = fwd / t.p_bf + gmin * veb;
            let ibc = rev + leak + gmin * vsc;
            ip_e = it + ibe;
            ip_b = -(ibe + ibc);
            ip_c = -it + ibc;
        }
        // linear terminal resistors
        let grc = if t.rc > 0.0 { 1.0 / t.rc } else { 0.0 };
        let gre = if t.re > 0.0 { 1.0 / t.re } else { 0.0 };
        let irc = grc * x[URC];
        let ire = gre * x[URE];
        let irb = gx * x[URB];

        // terminal currents (into the device)
        let mut i = [D::cst(0.0); NT];
        i[TC] = irc;
        i[TCX] = -irc + iepi;
        i[TCI] = cc - iepi;
        i[TB] = irb;
        i[TBI] = -irb + cb;
        i[TE] = ire;
        i[TEI] = -ire - cc - cb;
        let sub_t = sub_ref(&self.m);
        i[TS] = ics + ip_c;
        let (pe, pb) = par_terms(m);
        if pe == TPE && t.rb > 0.0 {
            let irp = x[URP] / t.rb;
            i[TB] += irp;
            i[TPE] -= irp;
        }
        i[pe] += ip_e;
        i[pb] += ip_b;
        i[sub_t] -= ics;

        // charges
        let mut qbe_d = D::cst(0.0);
        if m.tf != 0.0 && vbe.v > 0.0 {
            let mut argtf = D::cst(0.0);
            if m.xtf != 0.0 {
                argtf = D::cst(m.xtf);
                if t_vtf_finite(m.vtf) {
                    argtf *= (vbc / (1.44 * m.vtf)).exp();
                }
                if t.itf != 0.0 {
                    let tmp = cbe / (cbe + t.itf);
                    argtf = argtf * tmp * tmp;
                }
            }
            qbe_d = m.tf * cbe * (1.0 + argtf) / qb;
        }
        let qbe = qbe_d + depletion_d(vbe, t.cje, t.vje, m.mje, m.fc);
        // Cjc split. With a given 0 <= Xcjc2 < 1 (oracle): Xcjc2 between the internal
        // base and the extrinsic collector, the rest between the external
        // base and collector terminals; Xcjc is then unused. Otherwise
        // SPICE's Xcjc split (internal base / external base to collector).
        let dep_c = |v: D, f: f64| depletion_d(v, t.cjc * f, t.vjc, m.mjc, m.fc);
        let (fbc, fbx, fbn, fx2) = if m.xcjc2 >= 0.0 && m.xcjc2 < 1.0 {
            (m.xcjc2, 0.0, 0.0, 1.0 - m.xcjc2)
        } else {
            (m.xcjc, 1.0 - m.xcjc, 0.0, 0.0)
        };
        let qbc = m.tr * cbc + dep_c(vbc, fbc) + qo;
        let qbx = dep_c(vbx, fbx);
        let qbn = dep_c(vbn, fbn) + qw;
        let qx2 = dep_c(x[UBCE], fx2);
        // substrate junction charge as in SPICE3's bjtload.c (Berkeley,
        // BSD): no Fc, the capacitance rises linearly as c*(1+Mjs*v/Vjs)
        // under forward bias (oracle: lateral and vertical Cjs with Mjs)
        let qcs_f = |v: D, c: f64| {
            if m.mjs == 0.0 || c == 0.0 {
                c * v
            } else if v.v < 0.0 {
                let mj = m.mjs;
                if (mj - 1.0).abs() < 1e-12 {
                    -c * t.vjs * (1.0 - v / t.vjs).ln()
                } else {
                    c * t.vjs * (1.0 - (1.0 - v / t.vjs).powf(1.0 - mj)) / (1.0 - mj)
                }
            } else {
                c * v * (1.0 + m.mjs * v / (2.0 * t.vjs))
            }
        };
        let qcs = ss * qcs_f(vcs, t.cjs * m.xcjs);
        let qcs2 = if m.cs_ghost {
            D::cst(0.0)
        } else {
            ss * qcs_f(ss * x[UCS2], t.cjs * (1.0 - m.xcjs))
        };

        Eval {
            i,
            q: [qbe, qbc, qbx, qbn, qcs, qcs2, qx2],
            gx,
            gmo: cc.d[UBE],
            ex_state,
        }
    }
}

/// Parasitic PNP emitter and base (extrinsic collector, outside the epi
/// region). The emitter is the base terminal, or with `p_renode != 0` a
/// node behind its own copy of Rb (oracle, coverage bjt_dc8).
/// Inner node of the substrate junction: the internal base of a lateral
/// device; else the epi node, or the extrinsic collector when the parasitic
/// PNP is present (it shares its base node with the substrate junction).
fn sub_ref(m: &BjtModel) -> usize {
    if m.lateral {
        TBI
    } else if m.par.is_some() {
        TCX
    } else {
        TCI
    }
}

fn par_terms(m: &BjtModel) -> (usize, usize) {
    let e = if m.par.as_ref().is_some_and(|p| p.renode) {
        TPE
    } else {
        TB
    };
    (e, TCX)
}

fn t_vtf_finite(v: f64) -> bool {
    v.is_finite() && v != 0.0
}

#[derive(Debug, Clone, Copy)]
struct ExcessPhase {
    arg3: f64,
    cc: f64,
}

struct Eval {
    i: [D; NT],
    q: [D; 7],
    gx: f64,
    gmo: f64,
    ex_state: Option<f64>,
}

#[derive(Debug, Default)]
pub struct BjtGroup {
    devs: Vec<Bjt>,
    /// `.options cshuntintern` is set: the terminal currents follow
    /// LTspice's attribution of the internal-node shunt capacitance current
    /// (oracle, re/docs/spec/answers.md "cshuntintern terminal currents").
    shunt_int: bool,
}

impl BjtGroup {
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        self.shunt_int |= p.cshunt_int > 0.0;
        let area = param(e, &["area"]).unwrap_or(1.0) * param(e, &["m"]).unwrap_or(1.0);
        let s = if e.nodes.len() >= 4 {
            e.nodes[3] as usize
        } else {
            0
        };
        let (c, b, em) = (
            e.nodes[0] as usize,
            e.nodes[1] as usize,
            e.nodes[2] as usize,
        );
        let m = BjtModel::new(model, p);
        let (sub_ref, sub_ext) = (sub_ref(&m), if m.lateral { TB } else { TC });
        let mut k = Kernel::new(
            vec![c, b, em, s, c, b, em, c, b],
            vec![
                (TBI, TEI),
                (TBI, TCI),
                (TB, TCI),
                (TS, sub_ref),
                (TBI, TCX),
                (TB, TBI),
                (TC, TCX),
                (TE, TEI),
                (TS, sub_ext),
                (TB, TC),
                (par_terms(&m).0, par_terms(&m).1),
                (TS, par_terms(&m).1),
                (TB, TPE),
            ],
            vec![
                (TBI, TEI),
                (TBI, TCI),
                (TB, TCI),
                (TBI, TCX),
                (TS, sub_ref),
                (TS, sub_ext),
                (TB, TC),
            ],
        );
        k.n_check = 4;
        let mut d = Bjt {
            name: e.name.clone(),
            area,
            temp: super::dev_temp(e, model),
            dtemp: super::dev_dtemp(model),
            off: has_flag(e, "off"),
            m,
            t: TempParams::default(),
            k,
            st_ex: 0,
            h_ex: [0; 4],
            op: Op::default(),
        };
        d.update_temp(p.temp);
        self.devs.push(d);
        Ok(())
    }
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
            let term = &mut d.k.term;
            if d.t.rc > 0.0 {
                term[TCX] = a.internal_node(format!("{}#collector", d.name));
            }
            term[TCI] = term[TCX];
            if d.t.rco > 0.0 {
                term[TCI] = a.internal_node(format!("{}#epi", d.name));
            }
            if d.t.rb > 0.0 {
                term[TBI] = a.internal_node(format!("{}#base", d.name));
            }
            if d.t.re > 0.0 {
                term[TEI] = a.internal_node(format!("{}#emitter", d.name));
            }
            if d.t.rb > 0.0 && par_terms(&d.m).0 == TPE {
                term[TPE] = a.internal_node(format!("{}#pemitter", d.name));
            }
            d.k.alloc_states(a);
            d.st_ex = a.states(1);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.k.alloc_matrix(m);
            let t = &d.k.term;
            d.h_ex = m.vccs(t[TCI], t[TEI], t[TBI], t[TEI]);
        }
        Ok(())
    }
    fn load(&mut self, ck: &mut LoadCtx) {
        let gmin = ck.p.gmin;
        for d in &mut self.devs {
            let pol = d.m.pol;
            let mut u = d.k.controls(ck.x);
            for v in u.iter_mut() {
                *v *= pol;
            }
            let u_raw = u;
            let check = ck.init != InitMode::Junction;
            let mut limited = false;
            if ck.init == InitMode::Junction {
                u = [0.0; NC];
                if !d.off {
                    u[UBE] = d.t.vcrit;
                }
            } else {
                let mut old = d.k.old(ck.st);
                for v in old.iter_mut() {
                    *v *= pol;
                }
                for j in [UBE, UBC, UBN] {
                    let (v, l) = pnjlim(u[j], old[j], d.t.vt, d.t.vcrit);
                    u[j] = v;
                    limited |= l;
                }
                if d.t.rco <= 0.0 {
                    u[UBN] = u[UBC];
                }
            }
            // excess phase (transient only)
            let td = if d.m.ptf != 0.0 {
                d.m.ptf.to_radians() * d.m.tf
            } else {
                0.0
            };
            let ex = match ck.integ {
                Some(ig) if td != 0.0 => {
                    let delta = ig.h[0];
                    let a1 = delta / td;
                    let arg2 = 3.0 * a1;
                    let arg1 = arg2 * a1;
                    let denom = 1.0 + arg1 + arg2;
                    let s1 = ck.st.s[1][d.st_ex];
                    let s2 = ck.st.s[2][d.st_ex];
                    let ratio = if ig.h[1] > 0.0 { delta / ig.h[1] } else { 0.0 };
                    let cc = (s1 * (1.0 + ratio + arg2) - s2 * ratio) / denom;
                    Some(ExcessPhase {
                        arg3: arg1 / denom,
                        cc,
                    })
                }
                _ => None,
            };
            let mut ev = d.eval(&u, gmin, ex);
            match ev.ex_state {
                Some(s) => ck.st.s[0][d.st_ex] = s,
                None => {
                    // DC: the delayed current equals the instantaneous one
                    let q = d.eval_qb_cbe(&u, gmin);
                    ck.st.s[0][d.st_ex] = q;
                }
            }
            // polarity on the values (in place: these are 16 duals)
            for x in ev.i.iter_mut().chain(ev.q.iter_mut()) {
                x.v *= pol;
            }
            let up: [f64; NC] = std::array::from_fn(|k| pol * u[k]);
            let ur: [f64; NC] = std::array::from_fn(|k| pol * u_raw[k]);
            let conv = d.k.load(ck, &ur, &up, &ev.i, &ev.q, check);
            if limited || !conv {
                ck.noncon += 1;
            }
            // the zero-bias value whatever Mjs and the bias (oracle)
            let c_ghost = if d.m.cs_ghost {
                d.t.cjs * (1.0 - d.m.xcjs)
            } else {
                0.0
            };
            d.op = Op {
                gx: ev.gx,
                gmo: ev.gmo,
                c_ghost,
            };
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // SPICE3 BJT noise: thermal noise of rc, rb (current-dependent rbb)
        // and re; collector and base shot noise; base flicker noise.
        for d in &self.devs {
            let o = &d.op;
            let m = &d.m;
            let t = &d.k.term;
            let mut push = |part: &'static str, a: usize, b: usize, psd: f64| {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part,
                    port: NoisePort::Current(a, b),
                    psd,
                })
            };
            let g = |r: f64| if r > 0.0 { 1.0 / r } else { 0.0 };
            let ib = d.ext(&d.k.idc, TB);
            let ic = d.ext(&d.k.idc, TC);
            push("rc", t[TC], t[TCX], c.thermal(g(d.t.rc)));
            push(
                "rb",
                t[TB],
                t[TBI],
                if t[TBI] != t[TB] {
                    c.thermal(o.gx)
                } else {
                    0.0
                },
            );
            push("re", t[TE], t[TEI], c.thermal(g(d.t.re)));
            push("sic", t[TCI], t[TEI], c.shot(ic));
            push("sib", t[TBI], t[TEI], c.shot(ib));
            push("fib", t[TBI], t[TEI], c.flicker(m.kf, m.af, ib));
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        for d in &self.devs {
            d.k.load_ac(ck);
            if d.m.ptf != 0.0 {
                // excess phase: the transport current is delayed by td
                let td = d.m.ptf.to_radians() * d.m.tf;
                let ph = Complex64::from_polar(1.0, -td * ck.omega) - 1.0;
                ck.stamp_vccs(&d.h_ex, ph * d.op.gmo);
            }
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        self.devs
            .iter()
            .map(|d| d.k.trunc(c))
            .fold(f64::INFINITY, f64::min)
    }
    fn set_temp(&mut self, temp: f64, _p: &SimParams) {
        for d in &mut self.devs {
            d.update_temp(temp);
            d.k.reset();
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
            let i = &d.k.itot;
            let (ib, ie, is) = (d.ext(i, TB), d.ext(i, TE), d.ext(i, TS));
            // with `cshuntintern` and no Rc, Ic closes KCL (so it carries the
            // shunt current of the internal base/emitter nodes); with Rc it
            // is the Rc current (oracle: NPN with Rb, Re, Rb+Re, Rc, Rb+Rc,
            // Rc+Re only, cshuntintern=1n, transient)
            let ic = if self.shunt_int && d.k.term[TCI] == d.k.term[TC] {
                -(ib + ie + is)
            } else {
                d.ext(i, TC)
            };
            out.push(ic);
            out.push(ib);
            out.push(ie);
            out.push(is);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let mut i = d.k.ac_currents(x, w);
            if d.m.ptf != 0.0 {
                let td = d.m.ptf.to_radians() * d.m.tf;
                let ph = Complex64::from_polar(1.0, -td * w) - 1.0;
                let t = &d.k.term;
                let di = ph * d.op.gmo * (x[t[TBI]] - x[t[TEI]]);
                // the correction flows ci -> ei
                i[TCI] += di;
                i[TEI] -= di;
            }
            let mut ic = d.ext(&i, TC);
            let mut is = d.ext(&i, TS);
            if d.op.c_ghost != 0.0 {
                let t = &d.k.term;
                let ig = Complex64::new(0.0, w * d.op.c_ghost) * (x[t[TC]] - x[t[TS]]);
                ic += ig;
                is -= ig;
            }
            let ie = d.ext(&i, TE);
            // with `cshuntintern` the small-signal Ib closes KCL (Ic and Ie
            // are the currents through Rc and Re), so it is not the current
            // through Rb (oracle: NPN Rb=100 Rc=10 Re=5, cshuntintern=1n,
            // 1 and 100 MHz; in a transient Ib is the Rb current)
            let ib = if self.shunt_int {
                -(ic + ie + is)
            } else {
                d.ext(&i, TB)
            };
            out.push(ic);
            out.push(ib);
            out.push(ie);
            out.push(is);
        }
    }
}

impl Bjt {
    /// Current into external terminal `t` (C, B, E or S): the sum over the
    /// local terminals that are merged into the same node (no series
    /// resistance).
    fn ext<T: Copy + std::ops::AddAssign + Default>(&self, v: &[T], t: usize) -> T {
        let term = &self.k.term;
        let inner: &[usize] = match t {
            TC => &[TC, TCX, TCI],
            TB => &[TB, TBI, TPE],
            TE => &[TE, TEI],
            _ => &[TS],
        };
        let mut s = T::default();
        for &k in inner {
            if term[k] == term[t] {
                s += v[k];
            }
        }
        s
    }

    /// Undelayed transport current `cbe/qb` (excess-phase history at DC).
    fn eval_qb_cbe(&self, u: &[f64; NC], gmin: f64) -> f64 {
        if self.m.ptf == 0.0 {
            return 0.0;
        }
        let e = self.eval(u, gmin, Some(ExcessPhase { arg3: 1.0, cc: 0.0 }));
        e.ex_state.unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(params: &[(&str, f64)], kind: &str) -> Model {
        let mut m = Model {
            name: "q".into(),
            kind: kind.into(),
            params: Default::default(),
            text: Default::default(),
        };
        for (k, v) in params {
            m.params.insert((*k).into(), *v);
        }
        m
    }

    fn dev(params: &[(&str, f64)]) -> Bjt {
        let p = SimParams::test_default();
        let m = BjtModel::new(Some(&model(params, "npn")), &p);
        let mut d = Bjt {
            name: "Q1".into(),
            area: 1.0,
            temp: None,
            dtemp: 0.0,
            off: false,
            m,
            t: TempParams::default(),
            k: Kernel::new(vec![0; NT], vec![], vec![]),
            st_ex: 0,
            h_ex: [0; 4],
            op: Op::default(),
        };
        d.update_temp(27.0);
        d
    }

    #[test]
    fn forward_active_currents() {
        let d = dev(&[("is", 1e-16), ("bf", 100.0)]);
        let mut u = [0.0; NC];
        u[UBE] = 0.65;
        u[UBC] = -4.35;
        u[UBX] = -4.35;
        u[UBN] = -4.35;
        let e = d.eval(&u, 0.0, None);
        let ic = e.i[TCI].v;
        let vt = junction::vt(300.15);
        let want = 1e-16 * ((0.65f64 / vt).exp() - 1.0) + 1e-16;
        assert!((ic - want).abs() / want < 1e-9, "{ic} {want}");
        assert!((e.i[TBI].v - want / 100.0).abs() / want < 1e-6);
        // KCL
        let s: f64 = e.i.iter().map(|x| x.v).sum();
        assert!(s.abs() < 1e-18);
    }

    #[test]
    fn quasi_saturation_epi_current_is_ohmic_when_off() {
        let d = dev(&[("rco", 100.0), ("gamma", 1e-11), ("vo", 1e9)]);
        let mut u = [0.0; NC];
        u[UBC] = -5.0;
        u[UBN] = -6.0;
        let e = d.eval(&u, 0.0, None);
        // Vrc = vbc - vbn = 1 V across Rco
        assert!((e.i[TCX].v - 0.01).abs() < 1e-6, "{}", e.i[TCX].v);
    }

    #[test]
    fn parasitic_emitter_current_is_linear_past_the_rb_knee() {
        // p_renode=0: past vk = vt*ln(vt/(Rb*p_is)) the parasitic forward
        // current is (veb - vk + vt)/Rb (oracle)
        let d = dev(&[("rb", 1000.0), ("p_renode", 0.0)]);
        let vt = junction::vt(300.15);
        let vk = vt * (vt / (1000.0 * 1e-16)).ln();
        for veb in [0.7, 1.0] {
            let mut u = [0.0; NC];
            u[UPEB] = veb;
            let e = d.eval(&u, 0.0, None);
            let want = (veb - vk + vt) / 1000.0;
            let sub = -e.i[TS].v;
            assert!((sub - want).abs() / want < 1e-6, "{sub} {want}");
        }
    }
}
