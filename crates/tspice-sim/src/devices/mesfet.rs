//! GaAs MESFET (`Z` element with an `NMF`/`PMF` model): the Statz model
//! (Statz, Newman, Smith, Pucel & Haus, IEEE TED 34(2), 1987) as in SPICE3:
//! a doping-tail drain current `Beta*Vgst^2/(1+B*Vgst)` with the cubic
//! approximation of the tanh knee below `Vds = 3/Alpha`, gate junction
//! diodes, and the Statz gate charge model with its smooth transitions
//! between the gate-source and gate-drain capacitances.

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::ad::Dual;
use super::junction::{self, fetlim, pnjlim};
use super::kernel::Kernel;
use super::{DeviceGroup, has_flag, mp, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

const NC: usize = 4;
type D = Dual<NC>;

const TD: usize = 0;
const TG: usize = 1;
const TS: usize = 2;
const TDI: usize = 3;
const TSI: usize = 4;
const UGS: usize = 0; // g-si
const UGD: usize = 1; // g-di
const URD: usize = 2; // d-di
const URS: usize = 3; // s-si

#[derive(Debug, Clone)]
struct MModel {
    pol: f64,
    vto: f64,
    beta: f64,
    b: f64,
    alpha: f64,
    lambda: f64,
    rd: f64,
    rs: f64,
    cgs: f64,
    cgd: f64,
    pb: f64,
    is: f64,
    kf: f64,
    af: f64,
}

#[derive(Debug, Clone, Default)]
struct Op {
    gm: f64,
    ich: f64,
}

#[derive(Debug, Clone)]
struct Mesfet {
    name: String,
    area: f64,
    /// instance multiplier `m` (also folded into `area`); scales the
    /// gate-junction gmin shunts too (oracle, coverage jfet_dc3/mesfet_dc3)
    mult: f64,
    off: bool,
    m: MModel,
    vt: f64,
    vcrit: f64,
    k: Kernel<NC>,
    op: Op,
}

impl Mesfet {
    /// LTspice's MESFET has no temperature dependence at all: even the
    /// gate diodes use the thermal voltage at Tnom (oracle, `.temp 100`).
    fn update_temp(&mut self, tnom: f64) {
        self.vt = junction::vt(tnom + junction::CTOK);
        self.vcrit = junction::vcrit(self.vt, self.m.is * self.area);
    }

    fn channel(&self, vgs: D, vds: D) -> D {
        let m = &self.m;
        let vgst = vgs - m.vto;
        if vgst.v <= 0.0 {
            return D::cst(0.0);
        }
        let beta = m.beta * self.area;
        let betap = beta * (1.0 + m.lambda * vds);
        let denom = 1.0 + m.b * vgst;
        let isat = betap * vgst * vgst / denom;
        if vds.v >= 3.0 / m.alpha {
            isat
        } else {
            let afact = 1.0 - m.alpha * vds / 3.0;
            isat * (1.0 - afact * afact * afact)
        }
    }

    /// Statz gate charge `Qg(Vgs, Vgd)`.
    fn gate_charge(&self, vgs: D, vgd: D) -> D {
        let m = &self.m;
        let (cgs, cgd) = (m.cgs * self.area, m.cgd * self.area);
        if cgs == 0.0 && cgd == 0.0 {
            return D::cst(0.0);
        }
        let vcap = 1.0 / m.alpha;
        let phib = m.pb;
        let dv = vgs - vgd;
        let veroot = (dv * dv + vcap * vcap).sqrt();
        let veff1 = 0.5 * (vgs + vgd + veroot);
        let veff2 = veff1 - veroot;
        let del = 0.2;
        let x = veff1 - m.vto;
        let vnroot = (x * x + del * del).sqrt();
        let vnew = 0.5 * (veff1 + m.vto + vnroot);
        // the junction-like part is continued linearly above 0.5 V (SPICE3)
        let vmax = 0.5;
        let q = if vnew.v < vmax {
            2.0 * phib * (1.0 - (1.0 - vnew / phib).sqrt())
        } else {
            let s = (1.0 - vmax / phib).sqrt();
            2.0 * phib * (1.0 - s) + (vnew - vmax) / s
        };
        cgs * q + cgd * veff2
    }

    /// `prev` = (Vgs, Vgd, Qgs, Qgd) at the last accepted time point
    /// (polarity-normalized); in DC the present voltages and zero charges.
    fn eval(&self, u: &[f64; NC], gmin: f64, prev: [f64; 4]) -> ([D; 5], [D; 2], Op) {
        let x: [D; NC] = std::array::from_fn(|k| D::var(u[k], k));
        let (vgs, vgd) = (x[UGS], x[UGD]);
        let vds = vgs - vgd;
        let is = self.m.is * self.area;
        let diode = |v: D| is * ((v / self.vt).minf(700.0).exp() - 1.0) + gmin * v;
        let igs = diode(vgs);
        let igd = diode(vgd);
        let rev = vds.v < 0.0;
        let ich = if !rev {
            self.channel(vgs, vds)
        } else {
            -self.channel(vgd, -vds)
        };
        let g = |r: f64| if r > 0.0 { self.area / r } else { 0.0 };
        let ird = g(self.m.rd) * x[URD];
        let irs = g(self.m.rs) * x[URS];
        let mut i = [D::cst(0.0); 5];
        i[TD] = ird;
        i[TS] = irs;
        i[TG] = igs + igd;
        i[TDI] = -ird - igd + ich;
        i[TSI] = -irs - igs - ich;
        // gate charge split into gate-source and gate-drain branches by
        // averaging the charge increments along both voltages (SPICE3)
        let [vgs1, vgd1, qgs1, qgd1] = prev;
        let (vgs1, vgd1) = (D::cst(vgs1), D::cst(vgd1));
        let qa = self.gate_charge(vgs, vgd);
        let qb = self.gate_charge(vgs1, vgd);
        let qc = self.gate_charge(vgs, vgd1);
        let qd = self.gate_charge(vgs1, vgd1);
        let qgs = qgs1 + 0.5 * (qa - qb + qc - qd);
        let qgd = qgd1 + 0.5 * (qa - qc + qb - qd);
        let gm = if !rev {
            ich.d[UGS] + ich.d[UGD]
        } else {
            -(ich.d[UGS] + ich.d[UGD])
        };
        (i, [qgs, qgd], Op { gm, ich: ich.v })
    }

    fn ext<T: Copy + std::ops::AddAssign + Default>(&self, v: &[T], t: usize) -> T {
        let term = &self.k.term;
        let inner: &[usize] = match t {
            TD => &[TD, TDI],
            TS => &[TS, TSI],
            _ => &[TG],
        };
        let mut s = T::default();
        for &k in inner {
            if term[k] == term[t] {
                s += v[k];
            }
        }
        s
    }
}

#[derive(Debug, Default)]
pub struct MesfetGroup {
    devs: Vec<Mesfet>,
}

impl MesfetGroup {
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        let mm = model;
        let pol = if mm.is_some_and(|m| m.kind.eq_ignore_ascii_case("pmf")) {
            -1.0
        } else {
            1.0
        };
        let m = MModel {
            pol,
            vto: mp(mm, "vto", -2.0),
            beta: mp(mm, "beta", 2.5e-3),
            b: mp(mm, "b", 0.3),
            alpha: mp(mm, "alpha", 2.0),
            lambda: mp(mm, "lambda", 0.0),
            rd: mp(mm, "rd", 0.0),
            rs: mp(mm, "rs", 0.0),
            cgs: mp(mm, "cgs", 0.0),
            cgd: mp(mm, "cgd", 0.0),
            pb: mp(mm, "pb", 1.0),
            is: mp(mm, "is", 1e-14),
            kf: mp(mm, "kf", 0.0),
            af: mp(mm, "af", 1.0),
        };
        let (d, g, s) = (
            e.nodes[0] as usize,
            e.nodes[1] as usize,
            e.nodes[2] as usize,
        );
        let mut k = Kernel::new(
            vec![d, g, s, d, s],
            vec![(TG, TSI), (TG, TDI), (TD, TDI), (TS, TSI)],
            vec![(TG, TSI), (TG, TDI)],
        );
        k.n_check = 3;
        let mut dev = Mesfet {
            name: e.name.clone(),
            area: param(e, &["area"]).unwrap_or(1.0) * param(e, &["m"]).unwrap_or(1.0),
            mult: param(e, &["m"]).unwrap_or(1.0),
            off: has_flag(e, "off"),
            m,
            vt: 0.0,
            vcrit: 0.0,
            k,
            op: Op::default(),
        };
        dev.update_temp(p.tnom);
        self.devs.push(dev);
        Ok(())
    }
}

impl DeviceGroup for MesfetGroup {
    fn kind(&self) -> &'static str {
        "Z"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if d.m.rd > 0.0 {
                d.k.term[TDI] = a.internal_node(format!("{}#drain", d.name));
            }
            if d.m.rs > 0.0 {
                d.k.term[TSI] = a.internal_node(format!("{}#source", d.name));
            }
            d.k.alloc_states(a);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.k.alloc_matrix(m);
        }
        Ok(())
    }
    fn load(&mut self, ck: &mut LoadCtx) {
        for d in &mut self.devs {
            let gmin = ck.p.gmin * d.mult;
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
                    u[UGS] = -1.0;
                    u[UGD] = -1.0;
                }
            } else {
                let mut old = d.k.old(ck.st);
                for v in old.iter_mut() {
                    *v *= pol;
                }
                for j in [UGS, UGD] {
                    let (a, l) = pnjlim(u[j], old[j], d.vt, d.vcrit);
                    let v = fetlim(a, old[j], d.m.vto);
                    limited |= l || v != a;
                    u[j] = v;
                }
            }
            let prev = if ck.integ.is_some() {
                let s1 = &ck.st.s[1];
                let st = d.k.st;
                [
                    pol * s1[st + UGS],
                    pol * s1[st + UGD],
                    pol * s1[d.k.q_slot(0)],
                    pol * s1[d.k.q_slot(1)],
                ]
            } else {
                // Both charge states start from the total gate charge
                // Qg(Vgs, Vgd) (SPICE3 mesload at MODEINITTRAN). Only the
                // truncation-error tolerance sees it (reltol*|q|/h): with
                // zero initial charges tspice cut the step at every gate
                // edge where LTspice keeps it (oracle: Rg-Z RC steps
                // 1.01 -> 1.17 -> 1.2914 us identical, coverage
                // mesfet_tran_cgs on LTspice's grid)
                let q0 = d.gate_charge(D::cst(u[UGS]), D::cst(u[UGD])).v;
                [u[UGS], u[UGD], q0, q0]
            };
            let (i, q, op) = d.eval(&u, gmin, prev);
            let pz = |x: D| Dual {
                v: pol * x.v,
                d: x.d,
            };
            let i = i.map(pz);
            let q = q.map(pz);
            let up: [f64; NC] = std::array::from_fn(|k| pol * u[k]);
            let ur: [f64; NC] = std::array::from_fn(|k| pol * u_raw[k]);
            let conv = d.k.load(ck, &ur, &up, &i, &q, check);
            if limited || !conv {
                ck.noncon += 1;
            }
            d.op = op;
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        for d in &self.devs {
            let o = &d.op;
            let t = &d.k.term;
            let mut push = |part: &'static str, a: usize, b: usize, psd: f64| {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part,
                    port: NoisePort::Current(a, b),
                    psd,
                })
            };
            let g = |r: f64| if r > 0.0 { d.area / r } else { 0.0 };
            push("rd", t[TD], t[TDI], c.thermal(g(d.m.rd)));
            push("rs", t[TS], t[TSI], c.thermal(g(d.m.rs)));
            push("sid", t[TDI], t[TSI], 8.0 / 3.0 * c.kt() * o.gm.abs());
            push("fid", t[TDI], t[TSI], c.flicker(d.m.kf, d.m.af, o.ich));
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        for d in &self.devs {
            d.k.load_ac(ck);
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        self.devs
            .iter()
            .map(|d| d.k.trunc(c))
            .fold(f64::INFINITY, f64::min)
    }
    fn set_temp(&mut self, _temp: f64, p: &SimParams) {
        for d in &mut self.devs {
            d.update_temp(p.tnom);
            d.k.reset();
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            let n = dev_display(&d.name);
            for t in ["Id", "Ig", "Is"] {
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
            let (id, ig) = (d.ext(i, TD), d.ext(i, TG));
            out.push(id);
            out.push(ig);
            // Is = -(Id + Ig), not the source-terminal current: they differ
            // only by round-off, which matters when the gate diode carries
            // 1e15 A (oracle, coverage mesfet_dc1: rd=0, Vgd = 1.75 V,
            // LTspice reports Is = -0)
            out.push(-(id + ig));
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let i = d.k.ac_currents(x, w);
            out.push(d.ext(&i, TD));
            out.push(d.ext(&i, TG));
            out.push(d.ext(&i, TS));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::testutil;

    fn dev(params: &[(&str, f64)]) -> Mesfet {
        let m = testutil::model("nmf", params);
        let e = testutil::element(
            "Z1",
            tspice_netlist::circuit::ElementKind::Mesfet,
            &[1, 2, 3],
            &[],
        );
        let mut g = MesfetGroup::default();
        g.add(&e, Some(&m), &SimParams::test_default()).unwrap();
        g.devs.pop().unwrap()
    }

    #[test]
    fn statz_drain_current() {
        let d = dev(&[]);
        // Vgs = 0: saturation current Beta*Vto^2/(1+B*|Vto|) = 6.25 mA
        let (i, _, _) = d.eval(&[0.0, -3.0, 0.0, 0.0], 0.0, [0.0, -3.0, 0.0, 0.0]);
        assert!((i[TDI].v - 6.25e-3).abs() < 1e-9, "{}", i[TDI].v);
        // linear region, Vds = 0.8: times 1 - (1 - Alpha*Vds/3)^3
        let (i, _, _) = d.eval(&[0.0, -0.8, 0.0, 0.0], 0.0, [0.0, -0.8, 0.0, 0.0]);
        let af: f64 = 1.0 - 2.0 * 0.8 / 3.0;
        assert!((i[TDI].v - 6.25e-3 * (1.0 - af.powi(3))).abs() < 1e-9);
    }

    #[test]
    fn gate_charge_partials_split_between_gs_and_gd() {
        let d = dev(&[("cgs", 1e-12), ("cgd", 0.2e-12)]);
        let (_, q, _) = d.eval(&[-0.5, -3.5, 0.0, 0.0], 0.0, [-0.5, -3.5, 0.0, 0.0]);
        // in saturation the gate-source capacitance dominates
        assert!(q[0].d[UGS] > 2.0 * q[1].d[UGD]);
        assert!(q[1].d[UGD] > 0.0);
    }
}
