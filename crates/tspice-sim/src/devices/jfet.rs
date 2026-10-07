//! JFET: Shichman–Hodges with the Parker–Skellern doping-tail parameter `B`
//! (SPICE3 JFET level 1), gate junction diodes with gmin, depletion gate
//! capacitances with grading `M`.

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::junction::{self, depletion, fetlim, pnjlim};
use super::{DeviceGroup, has_flag, mp, mpa, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

#[derive(Debug, Clone)]
struct JModel {
    pol: f64,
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
    xti: f64,
    vtotc: f64,
    betatce: f64,
    tnom: f64,
    kf: f64,
    af: f64,
}

#[derive(Debug, Clone, Default)]
struct Op {
    gm: f64,
    gds: f64,
    ggs: f64,
    ggd: f64,
    capgs: f64,
    capgd: f64,
    rev: bool,
    id: f64,
    ig: f64,
    /// gate junction currents incl. their gmin shunt (shot noise, oracle)
    igs: f64,
    igd: f64,
}

#[derive(Debug, Clone, Default)]
struct H {
    dd: usize,
    gg: usize,
    ss: usize,
    dpdp: usize,
    spsp: usize,
    ddp: usize,
    gdp: usize,
    gsp: usize,
    ssp: usize,
    dpd: usize,
    dpg: usize,
    dpsp: usize,
    spg: usize,
    sps: usize,
    spdp: usize,
}

#[derive(Debug, Clone)]
struct Jfet {
    name: String,
    d: usize,
    g: usize,
    s: usize,
    di: usize,
    si: usize,
    area: f64,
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
    st: usize,
    h: H,
    op: Op,
}

const VGS: usize = 0;
const VGD: usize = 1;
const CG: usize = 2;
const CD: usize = 3;
const GM: usize = 4;
const GDS: usize = 5;
const GGS: usize = 6;
const GGD: usize = 7;
const QGS: usize = 8;
const QGD: usize = 10;
const NST: usize = 12;

impl Jfet {
    fn update_temp(&mut self, global: f64) {
        let t = self.temp.unwrap_or(global) + junction::CTOK;
        let m = &self.m;
        let dt = t - m.tnom;
        self.vt = junction::vt(t);
        self.t_vto = m.vto + m.vtotc * dt;
        self.t_beta = m.beta * 1.01f64.powf(m.betatce * dt) * self.area;
        self.t_is = junction::is_temp(m.is, 1.11, m.xti, m.n, m.tnom, t) * self.area;
        self.t_isr = junction::is_temp(m.isr, 1.11, m.xti, m.nr, m.tnom, t) * self.area;
        let (pb, cgs) = junction::junction_temp(m.pb, m.cgs, m.m, m.tnom, t);
        let (_, cgd) = junction::junction_temp(m.pb, m.cgd, m.m, m.tnom, t);
        self.t_pb = pb;
        self.t_cgs = cgs * self.area;
        self.t_cgd = cgd * self.area;
        self.vcrit = junction::vcrit(self.vt * m.n, self.t_is);
    }

    fn gate_diode(&self, v: f64, gmin: f64) -> (f64, f64) {
        let vte = self.m.n * self.vt;
        let e = (v / vte).min(700.0).exp();
        let mut i = self.t_is * (e - 1.0) + gmin * v;
        let mut g = self.t_is * e / vte + gmin;
        if self.t_isr > 0.0 {
            let vtr = self.m.nr * self.vt;
            let er = (v / vtr).min(700.0).exp();
            i += self.t_isr * (er - 1.0);
            g += self.t_isr * er / vtr;
        }
        (i, g)
    }

    /// Channel current for normal mode: (cdrain, gm, gds) at (vgs, vds >= 0).
    fn channel(&self, vgs: f64, vds: f64) -> (f64, f64, f64) {
        let m = &self.m;
        let vgst = vgs - self.t_vto;
        if vgst <= 0.0 {
            return (0.0, 0.0, 0.0);
        }
        let beta = self.t_beta;
        let betap = beta * (1.0 + m.lambda * vds);
        let bfac = (1.0 - m.b) / (self.t_pb - self.t_vto);
        if vgst >= vds {
            let apart = 2.0 * m.b + 3.0 * bfac * (vgst - vds);
            let cpart = vds * (vds * (bfac * vds - m.b) + vgst * apart);
            let cd = betap * cpart;
            let gm = betap * vds * (apart + 3.0 * bfac * vgst);
            let gds = betap * (vgst - vds) * apart + beta * m.lambda * cpart;
            (cd, gm, gds)
        } else {
            let bf = vgst * bfac;
            let gm = betap * vgst * (2.0 * m.b + 3.0 * bf);
            let cpart = vgst * vgst * (m.b + bf);
            let cd = betap * cpart;
            let gds = m.lambda * beta * cpart;
            (cd, gm, gds)
        }
    }
}

#[derive(Debug, Default)]
pub struct JfetGroup {
    devs: Vec<Jfet>,
}

impl JfetGroup {
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        let mm = model;
        let pol = if mm.is_some_and(|m| m.kind.eq_ignore_ascii_case("pjf")) {
            -1.0
        } else {
            1.0
        };
        let jm = JModel {
            pol,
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
            xti: mp(mm, "xti", 3.0),
            vtotc: mp(mm, "vtotc", 0.0),
            betatce: mp(mm, "betatce", 0.0),
            tnom: mp(mm, "tnom", p.tnom) + junction::CTOK,
            kf: mp(mm, "kf", 0.0),
            af: mp(mm, "af", 1.0),
        };
        let mut d = Jfet {
            name: e.name.clone(),
            d: e.nodes[0] as usize,
            g: e.nodes[1] as usize,
            s: e.nodes[2] as usize,
            di: e.nodes[0] as usize,
            si: e.nodes[2] as usize,
            area: param(e, &["area"]).unwrap_or(1.0) * param(e, &["m"]).unwrap_or(1.0),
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
            st: 0,
            h: H::default(),
            op: Op::default(),
        };
        d.update_temp(p.temp);
        self.devs.push(d);
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
fn stamp_matrix<T>(
    mat: &mut [T],
    h: &H,
    gdpr: f64,
    gspr: f64,
    gm: T,
    gds: T,
    ggs: T,
    ggd: T,
    rev: bool,
) where
    T: Copy
        + std::ops::AddAssign
        + std::ops::SubAssign
        + std::ops::Add<Output = T>
        + std::ops::Neg<Output = T>
        + std::ops::Sub<Output = T>
        + From<f64>,
{
    let z = T::from(0.0);
    let (xnrm, xrev) = if rev { (z, gm) } else { (gm, z) };
    mat[h.dd] += T::from(gdpr);
    mat[h.gg] += ggd + ggs;
    mat[h.ss] += T::from(gspr);
    mat[h.dpdp] += T::from(gdpr) + gds + ggd + xrev;
    mat[h.spsp] += T::from(gspr) + gds + ggs + xnrm;
    mat[h.ddp] -= T::from(gdpr);
    mat[h.gdp] -= ggd;
    mat[h.gsp] -= ggs;
    mat[h.ssp] -= T::from(gspr);
    mat[h.dpd] -= T::from(gdpr);
    mat[h.dpg] += (xnrm - xrev) - ggd;
    mat[h.dpsp] += -gds - xnrm;
    mat[h.spg] += -ggs - (xnrm - xrev);
    mat[h.sps] -= T::from(gspr);
    mat[h.spdp] += -gds - xrev;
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
                d.di = a.internal_node(format!("{}#drain", d.name));
            }
            if d.m.rs > 0.0 {
                d.si = a.internal_node(format!("{}#source", d.name));
            }
            d.st = a.states(NST);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let (dn, g, s, dp, sp) = (d.d, d.g, d.s, d.di, d.si);
            d.h = H {
                dd: m.entry(dn, dn),
                gg: m.entry(g, g),
                ss: m.entry(s, s),
                dpdp: m.entry(dp, dp),
                spsp: m.entry(sp, sp),
                ddp: m.entry(dn, dp),
                gdp: m.entry(g, dp),
                gsp: m.entry(g, sp),
                ssp: m.entry(s, sp),
                dpd: m.entry(dp, dn),
                dpg: m.entry(dp, g),
                dpsp: m.entry(dp, sp),
                spg: m.entry(sp, g),
                sps: m.entry(sp, s),
                spdp: m.entry(sp, dp),
            };
        }
        Ok(())
    }
    fn load(&mut self, ck: &mut LoadCtx) {
        let gmin = ck.p.gmin;
        for d in &mut self.devs {
            let pol = d.m.pol;
            let st = d.st;
            let x = ck.x;
            let mut vgs = pol * (x[d.g] - x[d.si]);
            let mut vgd = pol * (x[d.g] - x[d.di]);
            if ck.init == InitMode::Junction {
                if d.off {
                    vgs = 0.0;
                    vgd = 0.0;
                } else {
                    vgs = -1.0;
                    vgd = -1.0;
                }
            } else {
                let s0 = &ck.st.s[0];
                let (vgs_o, vgd_o) = (s0[st + VGS], s0[st + VGD]);
                // convergence prediction
                let delvgs = vgs - vgs_o;
                let delvgd = vgd - vgd_o;
                let delvds = delvgs - delvgd;
                let cghat = s0[st + CG] + s0[st + GGD] * delvgd + s0[st + GGS] * delvgs;
                let cdhat = s0[st + CD] + s0[st + GM] * delvgs + s0[st + GDS] * delvds
                    - s0[st + GGD] * delvgd;
                let vte = d.m.n * d.vt;
                let (a, l1) = pnjlim(vgs, vgs_o, vte, d.vcrit);
                let (b, l2) = pnjlim(vgd, vgd_o, vte, d.vcrit);
                vgs = fetlim(a, vgs_o, d.t_vto);
                vgd = fetlim(b, vgd_o, d.t_vto);
                if l1 || l2 || vgs != a || vgd != b {
                    ck.noncon += 1;
                }
                d.op.id = cdhat;
                d.op.ig = cghat;
            }
            let check = ck.init != InitMode::Junction;
            let (cdhat, cghat) = (d.op.id, d.op.ig);
            let vds = vgs - vgd;
            let (cgs_dc, ggs_dc) = d.gate_diode(vgs, gmin);
            let (cgd_dc, ggd_dc) = d.gate_diode(vgd, gmin);
            let rev = vds < 0.0;
            let (cdrain, gm, gds) = if !rev {
                d.channel(vgs, vds)
            } else {
                let (c, gm, gds) = d.channel(vgd, -vds);
                (-c, gm, gds)
            };
            let cd_dc = cdrain - cgd_dc;
            let cg_dc = cgs_dc + cgd_dc;
            if check {
                let tc = ck.p.reltol * cdhat.abs().max(cd_dc.abs()) + ck.p.abstol;
                let tg = ck.p.reltol * cghat.abs().max(cg_dc.abs()) + ck.p.abstol;
                if (cdhat - cd_dc).abs() > tc || (cghat - cg_dc).abs() > tg {
                    ck.noncon += 1;
                }
            }
            {
                let s0 = &mut ck.st.s[0];
                s0[st + VGS] = vgs;
                s0[st + VGD] = vgd;
                s0[st + CG] = cg_dc;
                s0[st + CD] = cd_dc;
                s0[st + GM] = gm;
                s0[st + GDS] = gds;
                s0[st + GGS] = ggs_dc;
                s0[st + GGD] = ggd_dc;
            }
            let (qgs, capgs) = depletion(vgs, d.t_cgs, d.t_pb, d.m.m, d.m.fc);
            let (qgd, capgd) = depletion(vgd, d.t_cgd, d.t_pb, d.m.m, d.m.fc);
            ck.st.s[0][st + QGS] = qgs;
            ck.st.s[0][st + QGD] = qgd;
            let ag0 = ck.integrate(st + QGS);
            ck.integrate(st + QGD);
            let (mut cgs, mut ggs, mut cgd, mut ggd) = (cgs_dc, ggs_dc, cgd_dc, ggd_dc);
            if ag0 != 0.0 {
                cgs += ck.st.s[0][st + QGS + 1];
                ggs += ag0 * capgs;
                cgd += ck.st.s[0][st + QGD + 1];
                ggd += ag0 * capgd;
            }
            let cg = cgs + cgd;
            let cd = cdrain - cgd;
            d.op = Op {
                gm,
                gds,
                ggs: ggs_dc,
                ggd: ggd_dc,
                capgs,
                capgd,
                rev,
                id: pol * cd,
                ig: pol * cg,
                igs: cgs_dc,
                igd: cgd_dc,
            };
            let ceqgd = pol * (cgd - ggd * vgd);
            let ceqgs = pol * (cgs - ggs * vgs);
            let cdreq = if !rev {
                pol * ((cd + cgd) - gds * vds - gm * vgs)
            } else {
                // reverse mode: i = -f(vgd, -vds) => di = -gm dvgd + gds dvds
                pol * ((cd + cgd) - gds * vds + gm * vgd)
            };
            ck.rhs[d.g] += -ceqgs - ceqgd;
            ck.rhs[d.di] += -cdreq + ceqgd;
            ck.rhs[d.si] += cdreq + ceqgs;
            let gdpr = if d.m.rd > 0.0 { d.area / d.m.rd } else { 0.0 };
            let gspr = if d.m.rs > 0.0 { d.area / d.m.rs } else { 0.0 };
            stamp_matrix(ck.mat, &d.h, gdpr, gspr, gm, gds, ggs, ggd, rev);
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // rd/rs thermal, channel 8kT*gm/3, flicker kf*|Id|^af/f, gate
        // shot noise 2q|Ig|
        for d in &self.devs {
            let o = &d.op;
            let mut push = |part: &'static str, a: usize, b: usize, psd: f64| {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part,
                    port: NoisePort::Current(a, b),
                    psd,
                })
            };
            let g = |r: f64| if r > 0.0 { d.area / r } else { 0.0 };
            push("rd", d.d, d.di, c.thermal(g(d.m.rd)));
            push("rs", d.s, d.si, c.thermal(g(d.m.rs)));
            push("sid", d.di, d.si, 8.0 / 3.0 * c.kt() * o.gm.abs());
            push("fid", d.di, d.si, c.flicker(d.m.kf, d.m.af, o.id));
            push("sig", d.g, d.si, c.shot(o.igs));
            push("sig", d.g, d.di, c.shot(o.igd));
        }
    }
    fn load_ac(&mut self, ck: &mut AcCtx) {
        let w = ck.omega;
        for d in &self.devs {
            let o = &d.op;
            let gdpr = if d.m.rd > 0.0 { d.area / d.m.rd } else { 0.0 };
            let gspr = if d.m.rs > 0.0 { d.area / d.m.rs } else { 0.0 };
            let c = |g: f64, cap: f64| Complex64::new(g, w * cap);
            stamp_matrix(
                ck.mat,
                &d.h,
                gdpr,
                gspr,
                c(o.gm, 0.0),
                c(o.gds, 0.0),
                c(o.ggs, o.capgs),
                c(o.ggd, o.capgd),
                o.rev,
            );
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            dt = dt
                .min(c.charge_step(d.st + QGS))
                .min(c.charge_step(d.st + QGD));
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
            out.push(d.op.id);
            out.push(d.op.ig);
            out.push(-(d.op.id + d.op.ig));
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], w: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let o = &d.op;
            let vgs = x[d.g] - x[d.si];
            let vgd = x[d.g] - x[d.di];
            let vds = vgs - vgd;
            let igs = vgs * Complex64::new(o.ggs, w * o.capgs);
            let igd = vgd * Complex64::new(o.ggd, w * o.capgd);
            let ich = if o.rev {
                -vgd * o.gm + vds * o.gds
            } else {
                vgs * o.gm + vds * o.gds
            };
            let id = ich - igd;
            let ig = igs + igd;
            out.push(id);
            out.push(ig);
            out.push(-(id + ig));
        }
    }
}
