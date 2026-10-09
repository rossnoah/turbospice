//! JFET: Shichman–Hodges with the Parker–Skellern doping-tail parameter `B`
//! (SPICE3 JFET level 1), gate junction diodes with recombination current
//! (`Isr`/`Nr`) and gmin, impact ionization (`Alpha`/`Vk`), depletion gate
//! capacitances with grading `M`, temperature scaling (`Vtotc`, `Betatce`,
//! `Xti`) and the `Nlev`/`Gdsnoi` channel-noise selector.
//!
//! Evaluated with dual numbers and stamped through the generic [`Kernel`].

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::ad::Dual;
use super::junction::{self, depletion_d, fetlim, pnjlim};
use super::kernel::Kernel;
use super::{DeviceGroup, has_flag, mp, mpa, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

const NC: usize = 4;
type D = Dual<NC>;

// local terminals
const TD: usize = 0;
const TG: usize = 1;
const TS: usize = 2;
const TDI: usize = 3;
const TSI: usize = 4;
// controls
const UGS: usize = 0; // g-si
const UGD: usize = 1; // g-di
const URD: usize = 2; // d-di
const URS: usize = 3; // s-si

#[derive(Debug, Clone)]
struct JModel {
    pol: f64,
    /// `t_abs` / `t_rel_gobal` device-temperature overrides.
    mtemp: (Option<f64>, f64),
    vto: f64,
    beta: f64,
    lambda: f64,
    rd: f64,
    rs: f64,
    cgs: f64,
    cgd: f64,
    pb: f64,
    m: f64,
    is: f64,
    n: f64,
    b: f64,
    fc: f64,
    isr: f64,
    nr: f64,
    alpha: f64,
    vk: f64,
    xti: f64,
    vtotc: f64,
    betatce: f64,
    tnom: f64,
    kf: f64,
    af: f64,
    nlev: i32,
    gdsnoi: f64,
}

#[derive(Debug, Clone, Default)]
struct Op {
    gm: f64,
    /// channel current (drain to source, polarity-normalized) and Vgs-Vto,
    /// Vds for the noise model
    ich: f64,
    vgst: f64,
    vds: f64,
    /// reported-only ionization current (drain or, when reversed, source
    /// to gate), see `Jfet::eval`
    ion_shown: (f64, bool),
    /// gate junction currents incl. their gmin shunt (shot noise, oracle)
    igs: f64,
    igd: f64,
}

#[derive(Debug, Clone)]
struct Jfet {
    name: String,
    area: f64,
    /// instance multiplier `m` (also folded into `area`); scales the
    /// gate-junction gmin shunts too (oracle, coverage jfet_dc3/mesfet_dc3)
    mult: f64,
    /// Impact-ionization current of the last saturated evaluation.
    ion_hold: (f64, bool),
    temp: Option<f64>,
    off: bool,
    m: JModel,
    vt: f64,
    t_vto: f64,
    t_beta: f64,
    t_is: f64,
    t_isr: f64,
    t_pb: f64,
    t_cgs: f64,
    t_cgd: f64,
    vcrit: f64,
    k: Kernel<NC>,
    op: Op,
}

impl Jfet {
    fn update_temp(&mut self, global: f64) {
        let t = super::device_temp(self.temp, self.m.mtemp, global) + junction::CTOK;
        let m = &self.m;
        let dt = t - m.tnom;
        self.vt = junction::vt(t);
        self.t_vto = m.vto + m.vtotc * dt;
        self.t_beta = m.beta * 1.01f64.powf(m.betatce * dt) * self.area;
        self.t_is = junction::is_temp(m.is, 1.11, m.xti, m.n, m.tnom, t) * self.area;
        self.t_isr = junction::is_temp(m.isr, 1.11, m.xti, m.nr, m.tnom, t) * self.area;
        // oracle: the gate potential scales with N*Vt; the capacitance is
        // normalized at Tnom with the model's M but scaled to the device
        // temperature with a fixed grading of 1/2
        let (pb, cgs) = junction::junction_temp_n(m.pb, m.cgs, (m.m, 0.5), m.tnom, t, m.n);
        let (_, cgd) = junction::junction_temp_n(m.pb, m.cgd, (m.m, 0.5), m.tnom, t, m.n);
        self.t_pb = pb;
        self.t_cgs = cgs * self.area;
        self.t_cgd = cgd * self.area;
        self.vcrit = junction::vcrit(self.vt * m.n, self.t_is);
    }

    /// Gate junction current with recombination and gmin.
    fn gate_diode(&self, v: D, gmin: f64) -> D {
        let vte = self.m.n * self.vt;
        let mut i = self.t_is * ((v / vte).minf(700.0).exp() - 1.0) + gmin * v;
        if self.t_isr > 0.0 {
            let vtr = self.m.nr * self.vt;
            // recombination current with the depletion-width factor
            // Kg = ((1 - V/Pb)^2 + 0.005)^(M/2) (PSpice form; oracle)
            let r = 1.0 - v / self.t_pb;
            let kg = (r * r + 0.005).powf(self.m.m / 2.0);
            i += self.t_isr * ((v / vtr).minf(700.0).exp() - 1.0) * kg;
        }
        i
    }

    /// Channel current for normal mode (vds >= 0).
    fn channel(&self, vgs: D, vds: D) -> D {
        let m = &self.m;
        let vgst = vgs - self.t_vto;
        if vgst.v <= 0.0 {
            return D::cst(0.0);
        }
        let betap = self.t_beta * (1.0 + m.lambda * vds);
        let bfac = (1.0 - m.b) / (m.pb - m.vto);
        if vgst.v >= vds.v {
            let apart = 2.0 * m.b + 3.0 * bfac * (vgst - vds);
            let cpart = vds * (vds * (bfac * vds - m.b) + vgst * apart);
            betap * cpart
        } else {
            betap * vgst * vgst * (m.b + vgst * bfac)
        }
    }

    /// Impact-ionization factor `alpha * Vdif * exp(-Vk/Vdif)` with
    /// `Vdif = Vds - (Vgs - Vto)` (oracle).
    fn ionization(&self, vgs: D, vds: D) -> D {
        let m = &self.m;
        if m.alpha == 0.0 {
            return D::cst(0.0);
        }
        let vdif = vds - (vgs - self.t_vto);
        if vdif.v <= 0.0 {
            return D::cst(0.0);
        }
        m.alpha * vdif * (-m.vk / vdif).exp()
    }

    /// `hold` is the impact-ionization current of the last saturated
    /// evaluation (`(current, reverse mode)`); returned updated.
    fn eval(
        &self,
        u: &[f64; NC],
        gmin: f64,
        hold: (f64, bool),
    ) -> ([D; 5], [D; 2], Op, (f64, bool)) {
        let x: [D; NC] = std::array::from_fn(|k| D::var(u[k], k));
        let (vgs, vgd) = (x[UGS], x[UGD]);
        let vds = vgs - vgd;
        let igs = self.gate_diode(vgs, gmin);
        let igd = self.gate_diode(vgd, gmin);
        let rev = vds.v < 0.0;
        // channel current drain -> source and ionization current from the
        // drain-side (source-side in reverse mode) to the gate
        let (ich, iion, vgst, vdsn) = if !rev {
            let c = self.channel(vgs, vds);
            (c, c * self.ionization(vgs, vds), vgs.v - self.t_vto, vds.v)
        } else {
            let c = self.channel(vgd, -vds);
            (
                -c,
                c * self.ionization(vgd, -vds),
                vgd.v - self.t_vto,
                -vds.v,
            )
        };
        // LTspice reports the ionization current of the last saturated
        // evaluation in Id/Ig/Is while the device is out of saturation
        // (linear or cut off), although the circuit no longer carries it
        // (oracle, coverage jfet_dc1: at Vgs-Vto = 1, Vds = +-1 the reported
        // gate current is alpha*Id*Vdif*exp(-Vk/Vdif) of the previous sweep
        // point, Vds = 9 at Vgs-Vto = 0.5, for every alpha and Vk, while
        // I(Vg) holds only the junction leakage)
        let mut hold = hold;
        let sat = vgst > 0.0 && vdsn > vgst;
        let shown = if self.m.alpha == 0.0 {
            (0.0, rev)
        } else if sat {
            hold = (iion.v, rev);
            (0.0, rev)
        } else {
            hold
        };
        let gdpr = if self.m.rd > 0.0 {
            self.area / self.m.rd
        } else {
            0.0
        };
        let gspr = if self.m.rs > 0.0 {
            self.area / self.m.rs
        } else {
            0.0
        };
        let ird = gdpr * x[URD];
        let irs = gspr * x[URS];
        let mut i = [D::cst(0.0); 5];
        i[TD] = ird;
        i[TS] = irs;
        i[TG] = igs + igd - iion;
        if !rev {
            i[TDI] = -ird - igd + ich + iion;
            i[TSI] = -irs - igs - ich;
        } else {
            i[TDI] = -ird - igd + ich;
            i[TSI] = -irs - igs - ich + iion;
        }
        let q = [
            depletion_d(vgs, self.t_cgs, self.t_pb, self.m.m, self.m.fc),
            depletion_d(vgd, self.t_cgd, self.t_pb, self.m.m, self.m.fc),
        ];
        let gm = if !rev {
            ich.d[UGS] + ich.d[UGD]
        } else {
            -(ich.d[UGS] + ich.d[UGD])
        };
        let op = Op {
            ion_shown: shown,
            gm,
            ich: ich.v,
            vgst,
            vds: vdsn,
            igs: igs.v,
            igd: igd.v,
        };
        (i, q, op, hold)
    }

    /// Current into external terminal `t` (D, G or S), merging the internal
    /// node when there is no series resistance.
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
pub struct JfetGroup {
    devs: Vec<Jfet>,
    /// `.options cshuntintern` is set: the terminal currents follow
    /// LTspice's attribution of the internal-node shunt capacitance current
    /// (oracle, re/docs/spec/answers.md "cshuntintern terminal currents").
    shunt_int: bool,
}

impl JfetGroup {
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        self.shunt_int |= p.cshunt_int > 0.0;
        let mm = model;
        let pol = if mm.is_some_and(|m| m.kind.eq_ignore_ascii_case("pjf")) {
            -1.0
        } else {
            1.0
        };
        let jm = JModel {
            pol,
            mtemp: super::model_temp(mm),
            vto: mp(mm, "vto", -2.0),
            beta: mp(mm, "beta", 1e-4),
            lambda: mp(mm, "lambda", 0.0),
            rd: mp(mm, "rd", 0.0),
            rs: mp(mm, "rs", 0.0),
            cgs: mp(mm, "cgs", 0.0),
            cgd: mp(mm, "cgd", 0.0),
            pb: mp(mm, "pb", 1.0),
            m: mpa(mm, &["m", "mj"], 0.5),
            is: mp(mm, "is", 1e-14),
            n: mp(mm, "n", 1.0),
            b: mp(mm, "b", 1.0),
            fc: mp(mm, "fc", 0.5),
            isr: mp(mm, "isr", 0.0),
            nr: mp(mm, "nr", 2.0),
            alpha: mp(mm, "alpha", 0.0),
            vk: mp(mm, "vk", 0.0),
            xti: mp(mm, "xti", 3.0),
            vtotc: mp(mm, "vtotc", 0.0),
            betatce: mp(mm, "betatce", 0.0),
            tnom: mp(mm, "tnom", p.tnom) + junction::CTOK,
            kf: mp(mm, "kf", 0.0),
            af: mp(mm, "af", 1.0),
            nlev: mp(mm, "nlev", 0.0) as i32,
            gdsnoi: mp(mm, "gdsnoi", 1.0),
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
        let mut dev = Jfet {
            name: e.name.clone(),
            area: param(e, &["area"]).unwrap_or(1.0) * param(e, &["m"]).unwrap_or(1.0),
            mult: param(e, &["m"]).unwrap_or(1.0),
            ion_hold: (0.0, false),
            temp: param(e, &["temp"]),
            off: has_flag(e, "off"),
            m: jm,
            vt: 0.0,
            t_vto: 0.0,
            t_beta: 0.0,
            t_is: 0.0,
            t_isr: 0.0,
            t_pb: 0.0,
            t_cgs: 0.0,
            t_cgd: 0.0,
            vcrit: 0.0,
            k,
            op: Op::default(),
        };
        dev.update_temp(p.temp);
        self.devs.push(dev);
        Ok(())
    }
}

impl DeviceGroup for JfetGroup {
    fn kind(&self) -> &'static str {
        "J"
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
                let vte = d.m.n * d.vt;
                for j in [UGS, UGD] {
                    let (a, l) = pnjlim(u[j], old[j], vte, d.vcrit);
                    let v = fetlim(a, old[j], d.t_vto);
                    limited |= l || v != a;
                    u[j] = v;
                }
            }
            let (i, q, op, hold) = d.eval(&u, gmin, d.ion_hold);
            d.ion_hold = hold;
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
        // rd/rs thermal, channel thermal, flicker kf*|Id|^af/f, gate shot
        // noise 2q|Ig|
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
            let sid = if d.m.nlev == 3 {
                // HSPICE-style NLEV=3: 8kT/3 * beta*(Vgs-Vto) * (1+a+a^2)/(1+a)
                // * Gdsnoi, a = 1 - Vds/Vdsat in the linear region
                let vgst = o.vgst.max(0.0);
                let a = if vgst > 0.0 && o.vds < vgst {
                    1.0 - o.vds / vgst
                } else {
                    0.0
                };
                8.0 / 3.0 * c.kt() * d.t_beta * vgst * (1.0 + a + a * a) / (1.0 + a) * d.m.gdsnoi
            } else {
                8.0 / 3.0 * c.kt() * o.gm.abs()
            };
            push("sid", t[TDI], t[TSI], sid);
            push("fid", t[TDI], t[TSI], c.flicker(d.m.kf, d.m.af, o.ich));
            push("sig", t[TG], t[TSI], c.shot(o.igs));
            push("sig", t[TG], t[TDI], c.shot(o.igd));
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
    fn set_temp(&mut self, temp: f64, _p: &SimParams) {
        for d in &mut self.devs {
            d.update_temp(temp);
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
            let (ion, rev) = d.op.ion_shown;
            let ion = d.m.pol * ion;
            let (xd, xs) = if rev { (0.0, ion) } else { (ion, 0.0) };
            // with `cshuntintern` a transient reports the intrinsic Id and
            // Is (the device side of Rd and Rs), without the shunt current
            // of the internal nodes (oracle: NJF Rd=10 Rs=5,
            // cshuntintern=1n: Id = -Is = 2.2466e-4 A while I(Rd) charges
            // from 4.4e-5 A)
            let (id, is) = if self.shunt_int {
                (i[TD] + i[TDI], i[TS] + i[TSI])
            } else {
                (d.ext(i, TD), d.ext(i, TS))
            };
            out.push(id + xd);
            out.push(d.ext(i, TG) - ion);
            out.push(is + xs);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let i = d.k.ac_currents(x, w);
            let (id, is) = (d.ext(&i, TD), d.ext(&i, TS));
            // with `cshuntintern` the small-signal Id and Is are the
            // currents through Rd and Rs and Ig closes KCL (oracle: NJF
            // Rd=10 Rs=5, cshuntintern=1n, 1 and 100 MHz)
            let ig = if self.shunt_int {
                -(id + is)
            } else {
                d.ext(&i, TG)
            };
            out.push(id);
            out.push(ig);
            out.push(is);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(params: &[(&str, f64)]) -> Jfet {
        use crate::devices::testutil;
        let m = testutil::model("njf", params);
        let e = testutil::element(
            "J1",
            tspice_netlist::circuit::ElementKind::Jfet,
            &[1, 2, 3],
            &[],
        );
        let mut g = JfetGroup::default();
        g.add(&e, Some(&m), &SimParams::test_default()).unwrap();
        g.devs.pop().unwrap()
    }

    #[test]
    fn saturation_current_and_ionization() {
        let d = dev(&[("vto", -2.0), ("beta", 1e-3), ("alpha", 1e-3), ("vk", 10.0)]);
        // vgs = -0.5, vds = 10
        let u = [-0.5, -10.5, 0.0, 0.0];
        let (i, _, _, _) = d.eval(&u, 0.0, (0.0, false));
        let ich = 1e-3 * 1.5f64.powi(2);
        let vdif: f64 = 10.0 - 1.5;
        let iion = ich * 1e-3 * vdif * (-10.0 / vdif).exp();
        assert!((i[TDI].v - (ich + iion)).abs() < 1e-12 + 1e-9 * ich);
        assert!((i[TG].v + iion).abs() < 1e-13 + 1e-9 * iion);
    }
}
