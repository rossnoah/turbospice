//! EPFL-EKV 2.6 MOSFET (LTspice levels 12, 44 and 55).
//!
//! Intrinsic model: M. Bucher, C. Lallement, C. Enz, F. Théodoloz and
//! F. Krummenacher, "The EPFL-EKV MOSFET Model Equations for Simulation",
//! Technical Report, Model Version 2.6, EPFL, June 1997, Revisions I
//! (September 1997) and II (July 1998), and its revision III formulation
//! (smooth effective gate voltage, symmetric charge-sharing substrate
//! factor, Phi limiting) as written in the FOSS EKV2.6 Verilog-A model
//! (https://github.com/ekv26/model, `ekv26_SDext_Verilog-A.va`, EKV 2.6
//! rev. 15, Wladek Grabinski with modifications by Tiburon Design
//! Automation; licensed under the Educational Community License 2.0),
//! which this module follows equation by equation. Derivatives come from
//! forward-mode dual numbers instead of the hand-written ones.
//!
//! LTspice differences (oracle, conformance `ekv/`, re/docs/spec/answers.md):
//! the saturation voltage for the reverse current uses `ln(Vc/2Vt) - 1.0`
//! instead of `- 0.6`; `THETA` is used only when `E0 = 0` is given (E0 has
//! a non-zero default); the series resistances (`RS`, `RD`, `RSH`, `RSC`,
//! `RDC`) and `N` have no effect; the junctions are the SPICE level-1 ones
//! (`IS` or `JS*A`, linear below zero bias, Gmin in parallel) at the
//! external drain and source; the default `UCRIT` is 1e8; the intrinsic
//! charges are twice the documented ones. LTspice's small-signal drain and
//! bulk rows (capacitances, and the transconductance when `LAMBDA > 0` with
//! velocity saturation) are not reproduced; see answers.md.

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model as NetModel};
use tspice_wave::dataset::VarKind;

use super::ad::Dual;
use super::junction::{BOLTZ, CHARGE, CTOK, EPS_SI, fetlim, limvds, pnjlim};
use super::{DeviceGroup, has_flag, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

type D = Dual<3>;

/// LTspice's EKV levels.
pub fn supports_level(level: f64) -> bool {
    level == 12.0 || level == 44.0 || level == 55.0
}

// state slots
const VBS: usize = 0;
const VBD: usize = 1;
const VGS: usize = 2;
const VDS: usize = 3;
/// Terminal charges (d, g, s, b), each followed by its current.
const QT: usize = 4;
/// Meyer-style intrinsic gate capacitances (g-d, g-s, g-b): value, charge.
const MC: usize = QT + 8;
const MQ: usize = MC + 3;
const NSTATES: usize = MQ + 3;

#[derive(Debug, Clone)]
struct Params {
    cox: f64,
    xj: f64,
    vto: f64,
    tcv: f64,
    gamma: f64,
    phi: f64,
    kp: f64,
    bex: f64,
    theta: f64,
    e0: f64,
    ucrit: f64,
    ucex: f64,
    lambda: f64,
    /// EKVINT != 0: the simple interpolation function ln^2(1 + e^(v/2))
    /// instead of the inverted F(v).
    ekvint: bool,
    dl: f64,
    dw: f64,
    weta: f64,
    leta: f64,
    q0: f64,
    lk: f64,
    iba: f64,
    ibb: f64,
    ibbt: f64,
    ibn: f64,
    tnom: Option<f64>,
    // extrinsic
    is: f64,
    js: f64,
    cj: f64,
    cjsw: f64,
    mj: f64,
    mjsw: f64,
    pb: f64,
    fc: f64,
    cbd: Option<f64>,
    cbs: Option<f64>,
    cgso: f64,
    cgdo: f64,
    cgbo: f64,
    kf: f64,
    af: f64,
    xti: f64,
}

impl Params {
    fn new(m: Option<&NetModel>) -> Self {
        let g = |k: &str, d: f64| super::mp(m, k, d);
        let o = |k: &str| m.and_then(|m| super::lookup(m, k));
        Params {
            cox: g("cox", 0.7e-3),
            xj: g("xj", 0.1e-6).max(1e-9),
            vto: g("vto", 0.5),
            tcv: g("tcv", 1e-3),
            gamma: g("gamma", 1.0).max(0.0),
            phi: g("phi", 0.7).max(0.1),
            kp: g("kp", 50e-6),
            bex: g("bex", -1.5),
            theta: g("theta", 0.0),
            e0: o("e0").or_else(|| o("eo")).unwrap_or(1e12),
            ucrit: g("ucrit", 1e8).max(1e5),
            ucex: g("ucex", 0.8),
            lambda: g("lambda", 0.5).max(0.0),
            ekvint: g("ekvint", 0.0) != 0.0,
            dl: g("dl", 0.0),
            dw: g("dw", 0.0),
            weta: g("weta", 0.25),
            leta: g("leta", 0.1),
            q0: o("q0").or_else(|| o("qo")).unwrap_or(0.0),
            lk: g("lk", 0.29e-6).max(1e-8),
            iba: g("iba", 0.0),
            ibb: g("ibb", 3e8).max(1e8),
            ibbt: g("ibbt", 9e-4),
            ibn: g("ibn", 1.0).max(0.1),
            tnom: o("tnom").map(|t| t + CTOK),
            is: g("is", 1e-14),
            js: g("js", 0.0),
            cj: g("cj", 0.0),
            cjsw: g("cjsw", 0.0),
            mj: g("mj", 0.5),
            mjsw: g("mjsw", 0.33),
            pb: g("pb", 0.8).max(0.01),
            fc: g("fc", 0.5),
            cbd: o("cbd").filter(|v| *v != 0.0),
            cbs: o("cbs").filter(|v| *v != 0.0),
            cgso: g("cgso", 0.0),
            cgdo: g("cgdo", 0.0),
            cgbo: g("cgbo", 0.0),
            kf: g("kf", 0.0),
            af: g("af", 1.0),
            xti: g("xti", 3.0),
        }
    }
}

/// Temperature-dependent intrinsic values.
#[derive(Debug, Clone, Default)]
struct Temp {
    vt: f64,
    vto: f64,
    kp: f64,
    ucrit: f64,
    ibb: f64,
    phi: f64,
    /// Junction saturation-current factor and temperature-adjusted
    /// junction potentials and zero-bias capacitance factors (area,
    /// sidewall), SPICE level 1.
    isfac: f64,
    pb: f64,
    pbsw: f64,
    cjfac: f64,
    cjswfac: f64,
}

/// Intrinsic results (normalized to the n-type, bulk-referenced frame).
struct Intr {
    /// Drain-to-source current (into the drain), sign of the mode included.
    id: D,
    /// Impact-ionization current from the (mode) drain to the bulk.
    isub: D,
    /// Charges of the actual drain, gate, source and bulk.
    q: [D; 4],
    mode: f64,
}

#[derive(Debug, Clone)]
struct Dev {
    name: String,
    p: Params,
    t: Temp,
    ty: f64,
    w: f64,
    l: f64,
    ad: f64,
    as_: f64,
    pd: f64,
    ps: f64,
    mult: f64,
    off: bool,
    ic: [f64; 3],
    n: [usize; 4],
    st: usize,
    h: [[usize; 4]; 4],
    /// Conductance and capacitance matrices (d, g, s, b) of the last load,
    /// for the small-signal analysis and the currents.
    g4: [[f64; 4]; 4],
    c4: [[f64; 4]; 4],
    /// Static terminal currents (into d, g, s, b) of the last load.
    i4: [f64; 4],
    /// |gm| and |Id| of the last load (noise).
    gm: f64,
    id: f64,
}

impl Dev {
    fn set_temp(&mut self, temp_k: f64, tnom_k: f64) {
        let p = &self.p;
        let tnom = p.tnom.unwrap_or(tnom_k);
        let t = temp_k;
        let vt = BOLTZ * t / CHARGE;
        let eg = 1.16 - 7.02e-4 * t * t / (t + 1108.0);
        let ref_eg = 1.16 - 7.02e-4 * tnom * tnom / (tnom + 1108.0);
        let dt = t - tnom;
        let rt = t / tnom;
        let mut phi = p.phi * rt - 3.0 * vt * rt.ln() - ref_eg * rt + eg;
        // keep Phi above 0.2 V (mb 99/07/30)
        let t2 = phi - 0.2;
        phi = 0.5 * (t2 + (t2 * t2 + vt * vt).sqrt()) + 0.2;
        let vtnom = BOLTZ * tnom / CHARGE;
        let isfac = if (t - tnom).abs() < 1e-12 {
            1.0
        } else {
            // (oracle: the MOS level-1 factor times (T/Tnom)^XTI)
            rt.powf(p.xti) * (-eg / vt + ref_eg / vtnom).exp()
        };
        let (pb, cjfac) = super::junction::junction_temp(p.pb, 1.0, p.mj, tnom, t);
        // the sidewall uses PB too (SPICE level 1; oracle, conformance ekv/ac_drain)
        let (pbsw, cjswfac) = super::junction::junction_temp(p.pb, 1.0, p.mjsw, tnom, t);
        self.t = Temp {
            vt,
            vto: p.vto - p.tcv * dt,
            kp: p.kp * rt.powf(p.bex),
            ucrit: p.ucrit * rt.powf(p.ucex),
            ibb: p.ibb * (1.0 + p.ibbt * dt),
            phi,
            isfac,
            pb,
            pbsw,
            cjfac,
            cjswfac,
        };
    }

    /// The intrinsic EKV model at bulk-referenced voltages (n-type frame),
    /// as duals over (Vg, Vd, Vs).
    fn intrinsic(&self, vg: f64, vd: f64, vs: f64) -> Intr {
        let p = &self.p;
        let t = &self.t;
        let vt = t.vt;
        let cox = p.cox;
        let eps_cox = EPS_SI / cox;
        let lc = (eps_cox * p.xj).sqrt();
        let weff = self.w + p.dw;
        let leff = self.l + p.dl;
        let ns = 1.0;
        let m = 1.0;
        let vt16 = 16.0 * vt * vt;
        let sqrt_phi = t.phi.sqrt();
        let g = p.gamma;
        let gsp = g * sqrt_phi;
        let vc = t.ucrit * leff;
        let log_vc_vt = vt * ((0.5 * vc / vt).ln() - 1.0);
        let v0 = 2.0 * p.q0 / cox;
        let dvfb = if v0 == 0.0 {
            0.0
        } else {
            let vl = 0.28 * (leff / (p.lk * ns) - 0.1);
            let sqv = 1.0 / (1.0 + 0.5 * (vl + (vl * vl + 1.936e-3).sqrt()));
            v0 * sqv * sqv
        };
        let vgd = D::var(vg, 0);
        let mut vdd = D::var(vd, 1);
        let mut vsd = D::var(vs, 2);
        let mut mode = 1.0;
        if vd - vs < 0.0 {
            std::mem::swap(&mut vdd, &mut vsd);
            mode = -1.0;
        }
        let (vg, vd, vs) = (vgd, vdd, vsd);
        let vgstar = vg - t.vto - dvfb + t.phi + gsp;
        let vgp = 0.5 * (vgstar + (vgstar * vgstar + 2.0 * vt16).sqrt());
        let half_sqrt = |x: D| {
            let a = x + t.phi;
            (0.5 * (a + (a * a + vt16).sqrt())).sqrt()
        };
        let s_vs = half_sqrt(vs);
        let s_vd = half_sqrt(vd);
        let weta_w = 3.0 * eps_cox * p.weta * m / weff;
        let leta_l = eps_cox * p.leta * ns / leff;
        let vp0 = vgp - t.phi - g * ((vgp + 0.25 * g * g).sqrt() - 0.5 * g);
        let s_vp0 = (vp0 + t.phi + 0.1 * vt).sqrt();
        let gstar = g - leta_l * (s_vs + s_vd) + weta_w * s_vp0;
        let gp = 0.5 * (gstar + (gstar * gstar + 0.1 * vt).sqrt());
        let vp = vgp - t.phi - gp * ((vgp + 0.25 * gp * gp).sqrt() - 0.5 * gp);
        let interp = |t: D| {
            if p.ekvint {
                interp_simple(t)
            } else {
                interp(t)
            }
        };
        let iff = interp((vp - vs) / vt);
        let sif = iff.sqrt();
        let vt_vc = vt / vc;
        let vdss = vc * ((0.25 + sif * vt_vc).sqrt() - 0.5);
        let vds = 0.5 * (vd - vs);
        let dv2 = vt16 * (p.lambda * (sif - vdss / vt) + 15.625e-3);
        // LTspice's small-signal derivative of dV^2 is the true one divided
        // by Vt (fitted to its .ac gm/gms/gmb with LAMBDA > 0: the d(Id)/d(if)
        // path through dV^2 is 1/Vt = 38.66 times larger, at every bias of
        // ekv/ac_clm); the value is unchanged, so only the Jacobian, .ac and
        // .noise see it
        let dv2 = D {
            v: dv2.v,
            d: dv2.d.map(|x| x / vt),
        };
        let vip = (vdss * vdss + dv2).sqrt() - ((vds - vdss) * (vds - vdss) + dv2).sqrt();
        let vdssp = vc * ((0.25 + (sif - 0.75 * iff.ln()) * vt_vc).sqrt() - 0.5) + log_vc_vt;
        let vdsp = vds - vdssp;
        let irp = interp(
            (vp - vds - vs - (vdssp * vdssp + dv2).sqrt() + (vdsp * vdsp + dv2).sqrt()) / vt,
        );
        let dl = lc * p.lambda * (1.0 + (vds - vip) / (lc * t.ucrit)).ln();
        let lprime = leff - dl + (vds + vip) / t.ucrit;
        let lmin = 0.1 * leff;
        let leq = 0.5 * (lprime + (lprime * lprime + lmin * lmin).sqrt());
        let ir = interp((vp - vd) / vt);
        let sif2 = iff + 0.25;
        let sir2 = ir + 0.25;
        let sf = sif2.sqrt();
        let sr = sir2.sqrt();
        let vpe = vp + t.phi + 1e-6;
        let s2 = 2.0 * vpe.sqrt();
        let n_1 = g / s2;
        let n_1_n = g / (s2 + g);
        let qi = -(1.0 + n_1) * vt * ((4.0 / 3.0) * (sir2 + sr * sf + sif2) / (sf + sr) - 1.0);
        let qb = -0.5 * g * s2 - n_1_n * qi;
        let kp_w = weff * t.kp;
        let eta = if self.ty > 0.0 { 0.5 } else { 1.0 / 3.0 };
        let beta = if p.e0 == 0.0 {
            let vpp = 0.5 * (vp + (vp * vp + 2.0 * vt * vt).sqrt());
            kp_w / (leq * (1.0 + p.theta * vpp))
        } else {
            let t0 = cox / (EPS_SI * p.e0);
            kp_w * (1.0 + t0 * gsp) / (leq * (1.0 + t0 * (qb + eta * qi).abs()))
        };
        let n = 1.0 + g / (2.0 * (vp + t.phi + 4.0 * vt).sqrt());
        let id = 2.0 * vt * vt * n * beta * (iff - irp);
        // impact ionization
        let vib = vd - vs - 2.0 * p.ibn * vdss;
        let isub = if vib.v > 0.0 && p.iba > 0.0 {
            let a = (-lc * t.ibb / vib).max(D::cst(-35.0));
            p.iba / t.ibb * vib * a.exp() * id
        } else {
            D::cst(0.0)
        };
        // charges
        // LTspice's intrinsic charges are twice the EKV 2.6 ones (oracle,
        // conformance ekv/tran: the gate current of a ramped gate)
        let wlc = 2.0 * weff * leff * cox;
        let sif3 = sf * sif2;
        let sir3 = sr * sir2;
        let ssum2 = (sf + sr) * (sf + sr);
        let s_vp2 = 2.0 * (t.phi + 0.5 * vp).sqrt();
        let nvc = (1.0 + gp / s_vp2) * vt * wlc;
        let qd = -nvc
            * (0.266666666 * (3.0 * sir3 + 6.0 * sir2 * sf + 4.0 * sr * sif2 + 2.0 * sif3) / ssum2
                - 0.5);
        let qs = -nvc
            * (0.266666666 * (3.0 * sif3 + 6.0 * sif2 * sr + 4.0 * sf * sir2 + 2.0 * sir3) / ssum2
                - 0.5);
        let qii = qs + qd;
        let qbb = wlc * (-0.5 * gp * s2 + vgp - vgstar) - qii * gp / (gp + s_vp2);
        let qg = -qii - qbb;
        let (qdr, qsr) = if mode > 0.0 { (qd, qs) } else { (qs, qd) };
        Intr {
            id: id * mode,
            isub,
            q: [qdr, qg, qsr, qbb],
            mode,
        }
    }

    /// SPICE level-1 junction: current and conductance at `v` (bulk minus
    /// drain/source), saturation current `isat`.
    fn junction(isat: f64, v: f64, vt: f64, gmin: f64) -> (f64, f64) {
        if v <= 0.0 {
            let g = isat / vt + gmin;
            (g * v, g)
        } else {
            let e = (v / vt).exp();
            (isat * (e - 1.0) + gmin * v, isat * e / vt + gmin)
        }
    }

    /// Depletion charge and capacitance of a junction (SPICE level 1, with
    /// the forward-bias extension above `fc*pb`).
    fn jcharge(&self, v: f64, cz: f64, czsw: f64) -> (f64, f64) {
        let p = &self.p;
        let t = &self.t;
        let mut q = 0.0;
        let mut c = 0.0;
        for (cz, pb, mj) in [
            (cz * t.cjfac, t.pb, p.mj),
            (czsw * t.cjswfac, t.pbsw, p.mjsw),
        ] {
            if cz == 0.0 {
                continue;
            }
            let fcpb = p.fc * pb;
            if v < fcpb {
                let arg = 1.0 - v / pb;
                let sarg = (-mj * arg.ln()).exp();
                q += pb * cz * (1.0 - arg * sarg) / (1.0 - mj);
                c += cz * sarg;
            } else {
                let f1 = pb * (1.0 - (1.0 - p.fc).powf(1.0 - mj)) / (1.0 - mj);
                let f2 = (1.0 - p.fc).powf(1.0 + mj);
                let f3 = 1.0 - p.fc * (1.0 + mj);
                q += cz * (f1 + (f3 * (v - fcpb) + mj / (2.0 * pb) * (v * v - fcpb * fcpb)) / f2);
                c += cz * (f3 + mj * v / pb) / f2;
            }
        }
        (q, c)
    }

    fn sat_currents(&self) -> (f64, f64) {
        let p = &self.p;
        // JS needs both areas (SPICE level 1)
        let k = self.t.isfac;
        if p.js > 0.0 && self.ad > 0.0 && self.as_ > 0.0 {
            (p.js * self.ad * k, p.js * self.as_ * k)
        } else {
            (p.is * k, p.is * k)
        }
    }

    fn load(&mut self, ck: &mut LoadCtx) {
        let ty = self.ty;
        let gmin = ck.p.gmin;
        let st = self.st;
        let x = ck.x;
        let [nd, ng, ns, nb] = self.n;
        let vt = self.t.vt;
        let (isd, iss) = self.sat_currents();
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
                if vds == 0.0 && vgs == 0.0 && vbs == 0.0 && !ck.uic {
                    vbs = -1.0;
                    vgs = ty * self.t.vto * ty;
                    vds = 0.0;
                }
            }
        } else {
            vbs = ty * (x[nb] - x[ns]);
            vgs = ty * (x[ng] - x[ns]);
            vds = ty * (x[nd] - x[ns]);
            let s0 = &ck.st.s[0];
            let mut vgd = vgs - vds;
            let vgdo = s0[st + VGS] - s0[st + VDS];
            let von = self.t.vto;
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
                let vcrit = vt * (vt / (std::f64::consts::SQRT_2 * iss)).ln();
                let (v, lim) = pnjlim(vbs, s0[st + VBS], vt, vcrit);
                vbs = v;
                check = lim;
            } else {
                let vcrit = vt * (vt / (std::f64::consts::SQRT_2 * isd)).ln();
                let (v, lim) = pnjlim(vbs - vds, s0[st + VBD], vt, vcrit);
                vbs = v + vds;
                check = lim;
            }
        }
        let vbd = vbs - vds;
        // terminal voltages consistent with the limited differences
        let vs_abs = x[ns];
        let va = [
            vs_abs + ty * vds,
            vs_abs + ty * vgs,
            vs_abs,
            vs_abs + ty * vbs,
        ];
        // intrinsic: bulk-referenced (n-frame)
        let r = self.intrinsic(vgs - vbs, vds - vbs, -vbs);
        self.gm = r.id.d[0].abs();
        self.id = r.id.v.abs();
        // n-frame currents into d, g, s, b as duals over (vg, vd, vs)
        // (bulk-referenced); the bulk derivative is minus their sum
        let isub_d = if r.mode > 0.0 { r.isub } else { D::cst(0.0) };
        let isub_s = if r.mode > 0.0 { D::cst(0.0) } else { r.isub };
        let cur: [D; 4] = [
            r.id + isub_d,
            D::cst(0.0),
            -r.id + isub_s,
            -(isub_d + isub_s),
        ];
        let mut g4 = [[0.0; 4]; 4];
        let mut i4 = [0.0; 4];
        for k in 0..4 {
            i4[k] = ty * cur[k].v;
            // d/d(vg, vd, vs) bulk-referenced -> terminals (d, g, s, b);
            // ty*ty = 1 for the derivatives
            let (dg, dd, ds) = (cur[k].d[0], cur[k].d[1], cur[k].d[2]);
            g4[k] = [dd, dg, ds, -(dd + dg + ds)];
        }
        // junctions: b->d and b->s diodes
        let (ibd, gbd) = Self::junction(isd, vbd, vt, gmin);
        let (ibs, gbs) = Self::junction(iss, vbs, vt, gmin);
        // currents into the device: b gets +ty*I, d/s get -ty*I
        i4[3] += ty * (ibd + ibs);
        i4[0] -= ty * ibd;
        i4[2] -= ty * ibs;
        // dIbd/dVb = gbd, dIbd/dVd = -gbd
        g4[3][3] += gbd + gbs;
        g4[3][0] -= gbd;
        g4[3][2] -= gbs;
        g4[0][3] -= gbd;
        g4[0][0] += gbd;
        g4[2][3] -= gbs;
        g4[2][2] += gbs;
        if check {
            ck.noncon += 1;
        }
        {
            let s0 = &mut ck.st.s[0];
            s0[st + VBS] = vbs;
            s0[st + VBD] = vbd;
            s0[st + VGS] = vgs;
            s0[st + VDS] = vds;
        }
        // charges: intrinsic gate capacitances + overlaps + junction
        // depletion (n-frame). LTspice uses only the gate row of the EKV
        // charge model: three capacitors g-d, g-s, g-b (-dQg/dVx, oracle:
        // the .ac capacitance matrix is symmetric with no d-s, d-b or s-b
        // terms), integrated Meyer-style like SPICE level 1.
        let p = &self.p;
        let weff = self.w + p.dw;
        let leff = self.l + p.dl;
        let mut qv = [0.0; 4];
        let mut c4 = [[0.0; 4]; 4];
        let qg = r.q[1];
        // dQg/d(vg, vd, vs) bulk-referenced -> capacitances to d, s, b
        let cgd_i = -qg.d[1];
        let cgs_i = -qg.d[2];
        let cgb_i = qg.d[0] - cgd_i - cgs_i;
        let vgd = vgs - vds;
        let vgb = vgs - vbs;
        let mut cap2 = |a: usize, b: usize, c: f64, v: f64| {
            // capacitance c between terminals a and b at v = Va - Vb (n-frame)
            qv[a] += ty * c * v;
            qv[b] -= ty * c * v;
            c4[a][a] += c;
            c4[a][b] -= c;
            c4[b][a] -= c;
            c4[b][b] += c;
        };
        cap2(1, 2, p.cgso * weff, vgs);
        cap2(1, 0, p.cgdo * weff, vgd);
        cap2(1, 3, p.cgbo * leff, vgb);
        let tran = ck.integ.is_some();
        for (k, (c, v, t)) in [
            (cgd_i, vgd, 0usize),
            (cgs_i, vgs, 2usize),
            (cgb_i, vgb, 3usize),
        ]
        .into_iter()
        .enumerate()
        {
            let (q, ceff) = if tran {
                let s1 = &ck.st.s[1];
                let vprev = match t {
                    0 => s1[st + VGS] - s1[st + VDS],
                    2 => s1[st + VGS],
                    _ => s1[st + VGS] - s1[st + VBS],
                };
                let ceff = 0.5 * (c + s1[st + MC + k]);
                (s1[st + MQ + k] + ceff * (v - vprev), ceff)
            } else {
                (c * v, c)
            };
            ck.st.s[0][st + MC + k] = c;
            ck.st.s[0][st + MQ + k] = q;
            qv[1] += ty * q;
            qv[t] -= ty * q;
            c4[1][1] += ceff;
            c4[1][t] -= ceff;
            c4[t][1] -= ceff;
            c4[t][t] += ceff;
        }
        let czbd = p.cbd.unwrap_or(p.cj * self.ad);
        let czbs = p.cbs.unwrap_or(p.cj * self.as_);
        let (qbd, cbd) = self.jcharge(vbd, czbd, p.cjsw * self.pd);
        let (qbs, cbs) = self.jcharge(vbs, czbs, p.cjsw * self.ps);
        for (q, c, t) in [(qbd, cbd, 0usize), (qbs, cbs, 2usize)] {
            qv[3] += ty * q;
            qv[t] -= ty * q;
            c4[3][3] += c;
            c4[3][t] -= c;
            c4[t][3] -= c;
            c4[t][t] += c;
        }
        let ag0 = ck.integ.map(|i| i.ag[0]).unwrap_or(0.0);
        let mut cq = [0.0; 4];
        for k in 0..4 {
            ck.st.s[0][st + QT + 2 * k] = qv[k];
            ck.integrate(st + QT + 2 * k);
            cq[k] = ck.st.s[0][st + QT + 2 * k + 1];
        }
        self.g4 = g4;
        self.c4 = c4;
        self.i4 = i4;
        // stamp: I_k(V) linearized at va
        let m = self.mult;
        let n = self.n;
        for k in 0..4 {
            let mut ieq = i4[k] + cq[k];
            for j in 0..4 {
                let gj = g4[k][j] + ag0 * c4[k][j];
                ieq -= gj * va[j];
                ck.mat[self.h[k][j]] += m * gj;
            }
            ck.rhs[n[k]] -= m * ieq;
        }
    }
}

/// EKV large-signal interpolation function F(v): the normalized current
/// `i` with `v = 2y + ln(y)`, `y = sqrt(1/4 + i) - 1/2`, by the EKV 2.6
/// non-iterative approximation.
/// The EKV 2.6 simple interpolation function i = ln^2(1 + e^(v/2)).
fn interp_simple(t: D) -> D {
    let h = 0.5 * t;
    // ln(1 + e^h), overflow-safe
    let l = if h.v > 30.0 {
        h + (1.0 + (-h).exp()).ln()
    } else if h.v < -30.0 {
        h.exp()
    } else {
        (1.0 + h.exp()).ln()
    };
    l * l
}

fn interp(t: D) -> D {
    let yk = if t.v > -0.35 {
        let z0 = 2.0 / (1.3 + t - (t + 1.6).ln());
        let zk = (2.0 + z0) / (1.0 + t + z0.ln());
        (1.0 + t + zk.ln()) / (2.0 + zk)
    } else if t.v > -15.0 {
        let z0 = 1.55 + (-t).exp();
        let zk = (2.0 + z0) / (1.0 + t + z0.ln());
        (1.0 + t + zk.ln()) / (2.0 + zk)
    } else if t.v > -23.0 {
        1.0 / (2.0 + (-t).exp())
    } else {
        t.exp() + 1e-64
    };
    yk * (1.0 + yk)
}

#[derive(Debug, Default)]
pub struct EkvGroup {
    devs: Vec<Dev>,
}

impl EkvGroup {
    pub fn add(
        &mut self,
        e: &Element,
        nm: Option<&NetModel>,
        sp: &SimParams,
    ) -> Result<(), SimError> {
        if e.nodes.len() < 4 {
            return Err(SimError::Setup(format!("{}: MOSFET needs 4 nodes", e.name)));
        }
        let pmos = nm.is_some_and(|m| m.kind.eq_ignore_ascii_case("pmos"));
        let ty = if pmos { -1.0 } else { 1.0 };
        let mut p = Params::new(nm);
        // P-channel: VTO and TCV are given with the n-type sign convention
        // inverted (the model works in the pseudo-N frame)
        if pmos {
            p.vto = -p.vto;
            p.tcv = -p.tcv;
        }
        let pi = |k: &str, d: f64| param(e, &[k]).unwrap_or(d);
        let mut d = Dev {
            name: e.name.clone(),
            p,
            t: Temp::default(),
            ty,
            w: pi("w", 1e-4),
            l: pi("l", 1e-4),
            ad: pi("ad", 0.0),
            as_: pi("as", 0.0),
            pd: pi("pd", 0.0),
            ps: pi("ps", 0.0),
            mult: pi("m", 1.0),
            off: has_flag(e, "off"),
            ic: [
                param(e, &["icvds", "ic1"]).unwrap_or(0.0),
                param(e, &["icvgs", "ic2"]).unwrap_or(0.0),
                param(e, &["icvbs", "ic3"]).unwrap_or(0.0),
            ],
            n: [
                e.nodes[0] as usize,
                e.nodes[1] as usize,
                e.nodes[2] as usize,
                e.nodes[3] as usize,
            ],
            st: 0,
            h: [[0; 4]; 4],
            g4: [[0.0; 4]; 4],
            c4: [[0.0; 4]; 4],
            i4: [0.0; 4],
            id: 0.0,
            gm: 0.0,
        };
        d.set_temp(
            param(e, &["temp"]).unwrap_or(sp.temp) + CTOK,
            sp.tnom + CTOK,
        );
        self.devs.push(d);
        Ok(())
    }
}

impl DeviceGroup for EkvGroup {
    fn kind(&self) -> &'static str {
        "M"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.st = a.states(NSTATES);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            for i in 0..4 {
                for j in 0..4 {
                    d.h[i][j] = m.entry(d.n[i], d.n[j]);
                }
            }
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
            for i in 0..4 {
                for j in 0..4 {
                    ck.mat[d.h[i][j]] +=
                        Complex64::new(d.mult * d.g4[i][j], d.mult * w * d.c4[i][j]);
                }
            }
        }
    }
    /// LTspice's EKV noise (oracle, conformance `ekv/noise`, answers.md):
    /// not the EKV 2.6 report's expressions but SPICE level-1 ones. `sid`
    /// is 4kT * 2/3 * gm (gmb and gds don't count, in saturation or linear);
    /// `fid` is KF * |Id|^AF / (COX * Leff^2 * f), with `EF` and the width
    /// ignored; `rd` and `rs` are written but always zero (RD and RS have
    /// no effect on the model).
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        for d in &self.devs {
            let m = d.mult;
            let p = &d.p;
            let leff = d.l + p.dl;
            let fl = if c.freq > 0.0 && p.kf != 0.0 && d.id > 0.0 {
                p.kf * d.id.powf(p.af) / (p.cox * leff * leff * c.freq)
            } else {
                0.0
            };
            let (dn, sn) = (d.n[0], d.n[2]);
            for (part, psd) in [
                ("rd", 0.0),
                ("rs", 0.0),
                ("sid", m * c.thermal(2.0 / 3.0 * d.gm)),
                ("fid", m * fl),
            ] {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part,
                    port: NoisePort::Current(dn, sn),
                    psd,
                });
            }
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            for k in 0..4 {
                dt = dt.min(c.charge_step(d.st + QT + 2 * k));
            }
        }
        dt
    }
    fn set_temp(&mut self, t: f64, p: &SimParams) {
        for d in &mut self.devs {
            d.set_temp(t + CTOK, p.tnom + CTOK);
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
            let s0 = &st.s[0];
            let i: [f64; 4] =
                std::array::from_fn(|k| d.mult * (d.i4[k] + s0[d.st + QT + 2 * k + 1]));
            out.push(i[0]);
            out.push(i[1]);
            out.push(i[3]);
            out.push(i[2]);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let v: [Complex64; 4] = std::array::from_fn(|i| x[d.n[i]]);
            let mut i4 = [Complex64::new(0.0, 0.0); 4];
            for (k, ii) in i4.iter_mut().enumerate() {
                for j in 0..4 {
                    *ii += Complex64::new(d.g4[k][j], w * d.c4[k][j]) * v[j];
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
