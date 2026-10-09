//! Diode: Berkeley SPICE junction diode (with LTspice extensions Isr/Nr,
//! Ikf, Nbv) and LTspice's idealized piecewise-linear diode
//! (re/docs/spec/models.md §3).

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::junction::{self, depletion, pnjlim};
use super::{DeviceGroup, has_flag, mgiven, mp, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams,
    States, TruncCtx, UnknownAlloc, dev_display,
};

#[derive(Debug, Clone)]
struct Ideal {
    gon: f64,
    goff: f64,
    grev: f64,
    vfwd: f64,
    vrev: f64,
    ilimit: f64,
    revilimit: f64,
    eps: f64,
    reveps: f64,
}

/// Diode `level=2`: Fowler-Nordheim tunnelling through an oxide (the
/// HSPICE level-2 diode form, published in the HSPICE manual's diode
/// chapter), I = A Jf (V/Tox)^2 exp(-Ef Tox/V) forward and the same with
/// Jr, Er in reverse, plus the oxide capacitance eps_ox A/Tox. Units and
/// defaults were taken from oracle runs (re/docs/spec/answers.md "Diode
/// level 2"): Ef/Er are given in V/cm, Tox in Angstrom, L and W are
/// ignored, A = (1 + Xw)^2.
#[derive(Debug, Clone)]
struct Level2 {
    area: f64,
    jf: f64,
    jr: f64,
    /// Ef*Tox and Er*Tox (V).
    kf: f64,
    kr: f64,
    tox: f64,
    cox: f64,
}

impl Level2 {
    fn from_model(m: Option<&Model>) -> Self {
        let tox = if mgiven(m, "tox") {
            mp(m, "tox", 100.0) * 1e-10
        } else {
            1e-8
        };
        let ef = if mgiven(m, "ef") {
            mp(m, "ef", 1e8) * 100.0
        } else {
            1e10
        };
        let er = if mgiven(m, "er") {
            mp(m, "er", 1e8) * 100.0
        } else {
            ef
        };
        let jf = mp(m, "jf", 1e-10);
        let xw = mp(m, "xw", 0.0);
        let area = (1.0 + xw) * (1.0 + xw);
        Self {
            area,
            jf,
            jr: mp(m, "jr", jf),
            kf: ef * tox,
            kr: er * tox,
            tox,
            cox: junction::EPS_OX * area / tox,
        }
    }

    /// Current and conductance at `v` for a device multiplier `mult`.
    fn iv(&self, v: f64, mult: f64) -> (f64, f64) {
        if v == 0.0 {
            return (0.0, 0.0);
        }
        let (j, k) = if v > 0.0 {
            (self.jf, self.kf)
        } else {
            (self.jr, self.kr)
        };
        let u = v.abs();
        let f = mult * self.area * j * (u / self.tox).powi(2) * (-k / u).exp();
        let df = f * (2.0 / u + k / (u * u));
        (f * v.signum(), df)
    }
}

#[derive(Debug, Clone)]
struct DiodeModelParams {
    is: f64,
    n: f64,
    rs: f64,
    tt: f64,
    cjo: f64,
    vj: f64,
    m: f64,
    fc: f64,
    eg: f64,
    xti: f64,
    bv: f64,
    ibv: f64,
    nbv: f64,
    ibvl: f64,
    nbvl: f64,
    tikf: f64,
    isr: f64,
    nr: f64,
    ikf: f64,
    tnom: f64,
    trs1: f64,
    trs2: f64,
    tbv1: f64,
    tbv2: f64,
    kf: f64,
    af: f64,
    /// Soft-recovery parameter `Vp` (with `Tt`, see `Diode::vp_tau`).
    vp: f64,
    ideal: Option<Ideal>,
    level2: Option<Level2>,
}

impl DiodeModelParams {
    /// Parameters of the sidewall junction (scaled by the perimeter):
    /// `Isw`, `Ns` (default `N`), `Rsw`, `Cjsw`, `Vjsw` (default `Vj`),
    /// `Mjsw`, `Fcs` (default `Fc`); no breakdown, recombination, high
    /// injection or transit time.
    fn sidewall(&self, m: Option<&Model>) -> Self {
        Self {
            is: mp(m, "isw", 0.0),
            n: mp(m, "ns", self.n),
            rs: mp(m, "rsw", 0.0),
            tt: 0.0,
            cjo: mp(m, "cjsw", 0.0),
            vj: mp(m, "vjsw", self.vj),
            m: mp(m, "mjsw", 0.33),
            // `fcs=0` means the default, Fc (oracle: diode_ac2 Mfcs0 gives
            // the same capacitance as fcs=Fc=0.5)
            fc: Some(mp(m, "fcs", 0.0))
                .filter(|v| *v != 0.0)
                .unwrap_or(self.fc),
            bv: f64::INFINITY,
            ibvl: 0.0,
            isr: 0.0,
            ikf: f64::INFINITY,
            kf: 0.0,
            vp: 0.0,
            ideal: None,
            level2: None,
            ..self.clone()
        }
    }

    fn from_model(m: Option<&Model>, p: &SimParams) -> Self {
        let ideal_keys = ["ron", "roff", "vfwd", "vrev", "rrev"];
        // the idealized diode has no junction capacitance or stored charge:
        // Cjo, Vj, M and Tt have no effect in .ac or .tran (oracle:
        // coverage/models/diode_ideal/diode_ideal_ac, _tran_cjo, _tran_tt)
        let level2 = mp(m, "level", 1.0) == 2.0;
        let ideal = if !level2 && ideal_keys.iter().any(|k| mgiven(m, k)) {
            let ron = mp(m, "ron", 1e-3);
            let roff = mp(m, "roff", 1.0 / p.gmin);
            Some(Ideal {
                gon: 1.0 / ron,
                // plus an extra gmin/1000 shunt (oracle OQ-M5)
                goff: 1.0 / roff + p.gmin * 1e-3,
                grev: 1.0 / mp(m, "rrev", ron),
                vfwd: mp(m, "vfwd", 0.0),
                vrev: mp(m, "vrev", f64::INFINITY),
                ilimit: mp(m, "ilimit", f64::INFINITY),
                revilimit: mp(m, "revilimit", f64::INFINITY),
                eps: mp(m, "epsilon", 0.0),
                reveps: mp(m, "revepsilon", 0.0),
            })
        } else {
            None
        };
        let no_charge = ideal.is_some();
        Self {
            is: mp(m, "is", 1e-14),
            n: mp(m, "n", 1.0),
            // ... nor a series resistance (oracle: diode_ideal_dc2)
            // (level 2 has no Rs either: 4.5 kA flow through `Rs=10`)
            rs: if no_charge || level2 {
                0.0
            } else if mp(m, "vp", 0.0) > 0.0 && mp(m, "tt", 0.0) > 0.0 {
                // soft recovery needs the internal node: Rs defaults to
                // 1 mOhm and a given Rs <= 0 becomes 1 uOhm (oracle: with
                // Vp=1 Tt=10n, no Rs matches Rs=1m and Rs=0 matches Rs=1u
                // to all printed digits)
                match m.and_then(|m| super::lookup(m, "rs")) {
                    None => 1e-3,
                    Some(r) if r <= 0.0 => 1e-6,
                    Some(r) => r,
                }
            } else {
                mp(m, "rs", 0.0)
            },
            tt: if no_charge { 0.0 } else { mp(m, "tt", 0.0) },
            cjo: if no_charge {
                0.0
            } else {
                m.and_then(|m| {
                    m.params
                        .get("cjo")
                        .or(m.params.get("cj0"))
                        .or(m.params.get("cj"))
                        .copied()
                })
                .unwrap_or(0.0)
            },
            vj: mp(m, "vj", 1.0),
            m: mp(m, "m", 0.5),
            fc: mp(m, "fc", 0.5),
            eg: mp(m, "eg", 1.11),
            xti: mp(m, "xti", 3.0),
            bv: mp(m, "bv", f64::INFINITY),
            ibv: mp(m, "ibv", 1e-10),
            nbv: mp(m, "nbv", 1.0),
            ibvl: mp(m, "ibvl", 0.0),
            nbvl: mp(m, "nbvl", 1.0),
            tikf: mp(m, "tikf", 0.0),
            isr: mp(m, "isr", 0.0),
            nr: mp(m, "nr", 2.0),
            ikf: mp(m, "ikf", f64::INFINITY),
            tnom: mp(m, "tnom", p.tnom) + junction::CTOK,
            trs1: mp(m, "trs1", 0.0),
            trs2: mp(m, "trs2", 0.0),
            tbv1: mp(m, "tbv1", 0.0),
            tbv2: mp(m, "tbv2", 0.0),
            kf: mp(m, "kf", 0.0),
            af: mp(m, "af", 1.0),
            vp: if no_charge || level2 {
                0.0
            } else {
                mp(m, "vp", 0.0).max(0.0)
            },
            ideal,
            level2: level2.then(|| Level2::from_model(m)),
        }
    }
}

#[derive(Debug, Clone)]
struct Diode {
    name: String,
    /// For the sidewall junction of a diode: index of the main junction
    /// (whose reported current includes this one).
    parent: Option<usize>,
    a: usize,
    k: usize,
    ai: usize,
    area: f64,
    /// Instance `n`: number of identical diodes in series (the junction
    /// voltage is V/n, Rs is n*Rs; oracle: coverage/elements/d_series_n).
    nser: f64,
    /// Soft recovery (`Vp > 0`, `Tt > 0`): tau_v = Tt*Vp. The stored charge
    /// lags its quasi-static value, tau_v dq/dt + q = Q(Vj), and Rs carries
    /// a series inductance Rs*tau_v (oracle: the small-signal impedance of
    /// coverage/models/diode/diode_ac2 is Rs + jw Rs tau_v + [gd ||
    /// (C in series with tau_v/C)] for Rs = 1, 10, 100 and Tt = 10n, 50n;
    /// re/docs/spec/answers.md "Diode soft recovery").
    vp_tau: f64,
    /// Rs branch current (vp mode) and the charge unknown z = q/Tt.
    br: usize,
    zi: usize,
    /// [a,br], [ai,br], [br,a], [br,ai], [br,br], [z,z], [z,ai], [z,k],
    /// [ai,z], [k,z]
    hv: [usize; 10],
    /// Instance `rpar`: conductance across the junction(s), inside Rs
    /// (oracle: diode_dc5, Rs=10 rpar=10 draws V/20 in reverse).
    grpar: f64,
    temp: Option<f64>,
    /// Model `t_rel_gobal`: the device runs at the circuit temperature
    /// plus 273.15 plus this (in degC; LTspice adds the Kelvin offset,
    /// oracle: diode_temp3 at -40 degC with `t_rel_gobal=-10` behaves like
    /// `temp=223.15`).
    trel: Option<f64>,
    off: bool,
    mp: DiodeModelParams,
    // temperature-adjusted
    is: f64,
    isr: f64,
    vte: f64,
    vtr: f64,
    vtbv: f64,
    vcrit: f64,
    cj: f64,
    vj: f64,
    bv: f64,
    ibv: f64,
    ibvl: f64,
    vtbvl: f64,
    ikf: f64,
    grs: f64,
    /// State base: vd, id, gd, q, iq
    s: usize,
    h: [usize; 4],
    hrs: [usize; 4],
    cap: f64,
    gdc: f64,
}

const S_VD: usize = 0;
const S_ID: usize = 1;
const S_GD: usize = 2;
const S_Q: usize = 3;
/// Region of the ideal diode (0 off, 1 forward, -1 reverse breakdown).
const S_REG: usize = 5;
/// Soft recovery: flux of the Rs inductance (and its current).
const S_FL: usize = 6;
/// Total small-signal conductance of the last load (junction plus charge),
/// for the terminal current at the converged solution.
const S_GEQ: usize = 8;

impl Diode {
    fn update_temp(&mut self, global_temp: f64) {
        let t = self
            .temp
            .unwrap_or_else(|| global_temp + self.trel.map_or(0.0, |r| r + junction::CTOK))
            + junction::CTOK;
        let mp = &self.mp;
        let tnom = mp.tnom;
        let vt = junction::vt(t);
        let area = self.area;
        self.vte = mp.n * vt;
        self.vtr = mp.nr * vt;
        self.vtbv = mp.nbv * vt;
        self.is = junction::is_temp(mp.is, mp.eg, mp.xti, mp.n, tnom, t) * area;
        self.isr = junction::is_temp(mp.isr, mp.eg, mp.xti, mp.nr, tnom, t) * area;
        let (vj, cj) = junction::junction_temp(mp.vj, mp.cjo, mp.m, tnom, t);
        self.vj = vj;
        self.cj = cj * area;
        let dt = t - tnom;
        self.bv = mp.bv * (1.0 + mp.tbv1 * dt + mp.tbv2 * dt * dt);
        self.ibv = mp.ibv * area;
        self.ibvl = mp.ibvl * area;
        self.vtbvl = mp.nbvl * vt;
        self.ikf = mp.ikf * (1.0 + mp.tikf * dt) * area;
        let rs = mp.rs * (1.0 + mp.trs1 * dt + mp.trs2 * dt * dt) / area * self.nser;
        self.grs = if rs > 0.0 { 1.0 / rs } else { 0.0 };
        self.vcrit = junction::vcrit(self.vte, self.is);
    }

    /// DC current and conductance at junction voltage `vd`.
    fn dc(&self, vd: f64, gmin: f64) -> (f64, f64) {
        if let Some(l2) = &self.mp.level2 {
            // no gmin (oracle: I = -3.7e-38 A at -1 V)
            return l2.iv(vd, self.area);
        }
        if let Some(id) = &self.mp.ideal {
            return ideal_iv(id, vd, self.area);
        }
        type D1 = super::ad::Dual<1>;
        let v = D1::var(vd, 0);
        let mut i = self.is * ((v / self.vte).minf(700.0).exp() - 1.0);
        // high injection: Inrm * sqrt(Ikf / (Ikf + Inrm))
        if self.ikf.is_finite() && self.ikf > 0.0 && i.v > 0.0 {
            i = i * (self.ikf / (self.ikf + i)).sqrt();
        }
        // recombination current with the generation factor
        // Kgen = ((1 - V/Vj)^2 + 0.005)^(M/2) (PSpice form; oracle)
        if self.isr > 0.0 {
            let r = 1.0 - v / self.vj;
            let kgen = (r * r + 0.005).powf(self.mp.m / 2.0);
            i += self.isr * ((v / self.vtr).minf(700.0).exp() - 1.0) * kgen;
        }
        if self.bv.is_finite() {
            let x = -(self.bv + v);
            i -= self.ibv * (x / self.vtbv).minf(700.0).exp();
            if self.ibvl > 0.0 {
                i -= self.ibvl * (x / self.vtbvl).minf(700.0).exp();
            }
        }
        (i.v + gmin * vd, i.d[0] + gmin)
    }

    /// Soft-recovery load (see `vp_tau`): the Rs branch with its series
    /// inductance and the lagged charge q = Tt z.
    fn load_vp(&self, c: &mut LoadCtx, vd: f64, id: f64, gd: f64, q_qs: f64, cap: f64) {
        let s = self.s;
        let tt = self.mp.tt;
        let tv = self.vp_tau;
        let rs = 1.0 / self.grs;
        let h = self.hv;
        // Rs branch: V(a) - V(ai) = Rs i + d(Rs tv i)/dt
        let i = c.x[self.br];
        c.st.s[0][s + S_FL] = rs * tv * i;
        let agl = c.integrate(s + S_FL);
        let hl = c.st.s[0][s + S_FL + 1] - agl * rs * tv * i;
        c.add(h[0], 1.0);
        c.add(h[1], -1.0);
        c.add(h[2], 1.0);
        c.add(h[3], -1.0);
        c.add(h[4], -(rs + agl * rs * tv));
        c.rhs[self.br] += hl;
        // lagged charge: Tt z + tv dq/dt - Q(vj) = 0 (scaled by 1/Tt)
        let z = c.x[self.zi];
        c.st.s[0][s + S_Q] = tt * z;
        let ag0 = c.integrate(s + S_Q);
        let iq = c.st.s[0][s + S_Q + 1];
        let hq = iq - ag0 * tt * z;
        c.add(h[5], 1.0 + tv * ag0);
        c.add(h[6], -cap / tt);
        c.add(h[7], cap / tt);
        c.rhs[self.zi] += (-tv * hq + q_qs - cap * vd) / tt;
        // junction current Idc(vj) + dq/dt
        c.st.s[0][s + S_VD] = vd;
        c.st.s[0][s + S_ID] = id;
        c.st.s[0][s + S_GD] = gd;
        c.stamp_g(&self.h, gd);
        c.stamp_i(self.ai, self.k, id + hq - gd * vd);
        c.add(h[8], ag0 * tt);
        c.add(h[9], -ag0 * tt);
    }

    fn charge(&self, vd: f64, id: f64, gd: f64) -> (f64, f64) {
        if let Some(l2) = &self.mp.level2 {
            let c = l2.cox * self.area;
            return (c * vd, c);
        }
        let (mut q, mut c) = depletion(vd, self.cj, self.vj, self.mp.m, self.mp.fc);
        if self.mp.tt != 0.0 {
            q += self.mp.tt * id;
            c += self.mp.tt * gd;
        }
        (q, c)
    }
}

fn ideal_region(p: &Ideal, v: f64) -> f64 {
    if v > p.vfwd {
        1.0
    } else if v < -p.vrev {
        -1.0
    } else {
        0.0
    }
}

/// Newton limiting of an ideal diode moving up into its quadratic
/// (`epsilon`) onset: tangent Newton on `I ~ x^2` from just above the knee
/// overshoots by up to (root/start)^2 and then only halves the error per
/// iteration. The step is cut back to the voltage at which the true
/// characteristic carries the linearized current `ilin` (the current the
/// rest of the circuit asked for), which solves a pure quadratic onset in
/// one step. Only the forward onset without `Ilimit` is limited.
fn ideal_limit(p: &Ideal, area: f64, vnew: f64, vold: f64, ilin: f64) -> f64 {
    if vnew <= vold || p.eps <= 0.0 || p.ilimit.is_finite() {
        return vnew;
    }
    let (goff, c) = (p.goff * area, (p.gon - p.goff) * area);
    if c <= 0.0 {
        return vnew;
    }
    // invert the forward branch: I = goff*v + c*q(v - vfwd)
    let i_knee = goff * p.vfwd;
    let i_top = goff * (p.vfwd + p.eps) + c * p.eps / 2.0;
    let v = if ilin <= i_knee {
        return vnew;
    } else if ilin < i_top {
        // (c/2eps) x^2 + goff x - (I - goff vfwd) = 0
        let a = c / (2.0 * p.eps);
        let r = ilin - i_knee;
        let x = 2.0 * r / (goff + (goff * goff + 4.0 * a * r).sqrt());
        p.vfwd + x
    } else {
        (ilin + c * (p.vfwd + p.eps / 2.0)) / (goff + c)
    };
    // small cuts are left alone so that Newton can converge
    if v > vold && vnew - v > 1e-6 + 1e-3 * v.abs() {
        v
    } else {
        vnew
    }
}

fn ideal_iv(p: &Ideal, v: f64, area: f64) -> (f64, f64) {
    // off-region line through the origin with conductance goff
    let goff = p.goff * area;
    let gon = p.gon * area;
    let grev = p.grev * area;
    let mut i = goff * v;
    let mut g = goff;
    // forward branch (beyond vfwd), smooth over `eps` and current-limited
    let dv = v - p.vfwd;
    if dv > 0.0 {
        let (extra, gextra) = if p.eps > 0.0 && dv < p.eps {
            let ge = (gon - goff) * dv / p.eps;
            ((gon - goff) * dv * dv / (2.0 * p.eps), ge)
        } else if p.eps > 0.0 {
            ((gon - goff) * (dv - p.eps / 2.0), gon - goff)
        } else {
            ((gon - goff) * dv, gon - goff)
        };
        let lim = p.ilimit * area;
        if lim.is_finite() && lim > 0.0 {
            let t = (extra / lim).tanh();
            i += lim * t;
            g += gextra * (1.0 - t * t);
        } else {
            i += extra;
            g += gextra;
        }
    }
    if p.vrev.is_finite() {
        let dv = -p.vrev - v;
        if dv > 0.0 {
            let (extra, gextra) = if p.reveps > 0.0 && dv < p.reveps {
                (
                    (grev - goff) * dv * dv / (2.0 * p.reveps),
                    (grev - goff) * dv / p.reveps,
                )
            } else if p.reveps > 0.0 {
                ((grev - goff) * (dv - p.reveps / 2.0), grev - goff)
            } else {
                ((grev - goff) * dv, grev - goff)
            };
            let lim = p.revilimit * area;
            if lim.is_finite() && lim > 0.0 {
                let t = (extra / lim).tanh();
                i -= lim * t;
                g += gextra * (1.0 - t * t);
            } else {
                i -= extra;
                g += gextra;
            }
        }
    }
    (i, g)
}

#[derive(Debug, Default, Clone)]
pub struct DiodeGroup {
    devs: Vec<Diode>,
    event: bool,
    /// Report the current through Rs (it differs from the junction current
    /// by the `cshuntintern` capacitance current on the internal node;
    /// oracle, coverage/directives/opt_cshuntintern).
    rs_current: bool,
}

impl DiodeGroup {
    /// Rewrite the terminal nodes of every diode through `f` (used by
    /// devices that expand into diodes on their own internal nodes, before
    /// `alloc_unknowns`).
    pub(crate) fn remap_nodes(&mut self, f: impl Fn(usize) -> usize) {
        for d in &mut self.devs {
            d.a = f(d.a);
            d.k = f(d.k);
            d.ai = d.a;
        }
    }

    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        // `mfactor`/`mfact` are aliases of `m` (oracle: diode_dc5)
        self.rs_current |= p.cshunt_int > 0.0;
        let mult = param(e, &["m", "mfactor", "mfact"]).unwrap_or(1.0);
        let mp = DiodeModelParams::from_model(model, p);
        // the idealized diode ignores `area` (oracle: diode_ideal_dc2)
        let area = if mp.ideal.is_some() {
            mult
        } else {
            param(e, &["area"]).unwrap_or(1.0) * mult
        };
        let nser = param(e, &["n"]).filter(|n| *n > 0.0).unwrap_or(1.0);
        let perim = param(e, &["perim"]).unwrap_or(mp_or(model, "perim", 0.0)) * mult;
        let sidewall = if mp.ideal.is_none()
            && perim > 0.0
            && (mp_or(model, "isw", 0.0) > 0.0 || mp_or(model, "cjsw", 0.0) > 0.0)
        {
            Some(mp.sidewall(model))
        } else {
            None
        };
        let mut d = Diode {
            name: e.name.clone(),
            parent: None,
            a: e.nodes[0] as usize,
            k: e.nodes[1] as usize,
            ai: e.nodes[0] as usize,
            area,
            nser,
            vp_tau: mp.vp * mp.tt,
            br: 0,
            zi: 0,
            hv: [0; 10],
            grpar: param(e, &["rpar"])
                .filter(|r| *r > 0.0)
                .map_or(0.0, |r| 1.0 / r),
            // device temperature: instance `temp`, else the model's
            // `t_abs`, else from `t_rel_gobal` (see `trel`) (oracle:
            // coverage/models/diode/diode_temp3; `t_rel_local` has no
            // effect)
            temp: param(e, &["temp"]).or_else(|| model.and_then(|m| super::lookup(m, "t_abs"))),
            trel: model.and_then(|m| {
                super::lookup(m, "t_rel_gobal").or_else(|| super::lookup(m, "t_rel_global"))
            }),
            off: has_flag(e, "off"),
            mp,
            is: 0.0,
            isr: 0.0,
            vte: 0.0,
            vtr: 0.0,
            vtbv: 0.0,
            vcrit: 0.0,
            cj: 0.0,
            vj: 0.0,
            bv: 0.0,
            ibv: 0.0,
            ibvl: 0.0,
            vtbvl: 0.0,
            ikf: 0.0,
            grs: 0.0,
            s: 0,
            h: [0; 4],
            hrs: [0; 4],
            cap: 0.0,
            gdc: 0.0,
        };
        d.update_temp(p.temp);
        let sw = sidewall.map(|mp| {
            let mut w = d.clone();
            w.parent = Some(self.devs.len());
            w.name = format!("{}#sw", d.name);
            w.area = perim;
            w.mp = mp;
            w.vp_tau = 0.0;
            w.update_temp(p.temp);
            w
        });
        self.devs.push(d);
        if let Some(w) = sw {
            self.devs.push(w);
        }
        Ok(())
    }
}

fn mp_or(m: Option<&Model>, k: &str, d: f64) -> f64 {
    mp(m, k, d)
}

impl DeviceGroup for DiodeGroup {
    fn kind(&self) -> &'static str {
        "D"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for i in 0..self.devs.len() {
            // a sidewall junction without its own Rsw sits behind the main
            // junction's Rs (oracle)
            if let Some(p) = self.devs[i].parent
                && self.devs[i].grs == 0.0
            {
                let ai = self.devs[p].ai;
                self.devs[i].a = ai;
                self.devs[i].ai = ai;
            }
            let d = &mut self.devs[i];
            if d.grs > 0.0 {
                d.ai = a.internal_node(format!("{}#anode", d.name));
            }
            if d.vp_tau > 0.0 {
                d.br = a.branch(format!("{}#rs", d.name), None);
                d.zi = a.branch(format!("{}#q", d.name), None);
            }
            d.s = a.states(9);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.h = m.conductance(d.ai, d.k);
            if d.vp_tau > 0.0 {
                let (br, z) = (d.br, d.zi);
                d.hv = [
                    m.entry(d.a, br),
                    m.entry(d.ai, br),
                    m.entry(br, d.a),
                    m.entry(br, d.ai),
                    m.entry(br, br),
                    m.entry(z, z),
                    m.entry(z, d.ai),
                    m.entry(z, d.k),
                    m.entry(d.ai, z),
                    m.entry(d.k, z),
                ];
            } else if d.ai != d.a {
                d.hrs = m.conductance(d.a, d.ai);
            }
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &mut self.devs {
            // the sidewall junction shares the main junction's gmin (oracle)
            let gmin = if d.parent.is_some() { 0.0 } else { c.p.gmin };
            let s = d.s;
            // one of the `nser` identical junctions in series
            let vnew = (c.x[d.ai] - c.x[d.k]) / d.nser;
            // the DC current at the unlimited voltage, reused below when
            // the limiting leaves the voltage unchanged
            let mut dc_vnew = None;
            let vd = if c.init == InitMode::Junction {
                if d.off || d.mp.ideal.is_some() || d.mp.level2.is_some() {
                    0.0
                } else {
                    d.vcrit
                }
            } else if let Some(ip) = &d.mp.ideal {
                let vold = c.st.s[0][s + S_VD];
                let ilin = c.st.s[0][s + S_ID] + c.st.s[0][s + S_GD] * (vnew - vold)
                    - d.grpar * d.nser * vnew;
                let v = ideal_limit(ip, d.area, vnew, vold, ilin);
                if v != vnew {
                    c.noncon += 1;
                }
                v
            } else if d.mp.level2.is_some() {
                vnew
            } else {
                let vold = c.st.s[0][s + S_VD];
                // device-level convergence test on the unlimited voltage
                let id_old = c.st.s[0][s + S_ID];
                let gd_old = c.st.s[0][s + S_GD];
                let raw = d.dc(vnew, gmin);
                dc_vnew = Some(raw);
                let ilin = raw.0 + d.grpar * d.nser * vnew;
                let ihat = id_old + gd_old * (vnew - vold);
                if !c.current_converged(ihat, ilin) {
                    c.noncon += 1;
                }
                let (v, lim) = pnjlim(vnew, vold, d.vte, d.vcrit);
                let (v, lim2) = if d.bv.is_finite() && v < 0.0 {
                    // limit around breakdown too (mirror image)
                    let (vb, l) = pnjlim(-(v + d.bv), -(vold + d.bv), d.vtbv, d.vcrit);
                    (-(vb + d.bv), l)
                } else {
                    (v, false)
                };
                if lim || lim2 {
                    c.noncon += 1;
                }
                v
            };
            // charge conductance of the previous load, for the convergence
            // test below
            let gq_old = c.st.s[0][s + S_GEQ] - c.st.s[0][s + S_GD];
            let (vold, iold) = (
                c.st.s[0][s + S_VD],
                c.st.s[0][s + S_ID] + c.st.s[0][s + S_Q + 1],
            );
            let (mut id, mut gd) = match dc_vnew {
                Some(r) if vd.to_bits() == vnew.to_bits() => r,
                _ => d.dc(vd, gmin),
            };
            let (q, mut cap) = d.charge(vd, id - gmin * vd, gd - gmin);
            if d.mp.level2.is_none() {
                // the small-signal diffusion capacitance includes gmin:
                // Tt*(gd + gmin) (oracle: coverage/models/diode/diode_ac1,
                // 6.28e-18 A at 1 kHz with Tt=1n at -3 V)
                cap += d.mp.tt * gmin;
            }
            if d.grpar > 0.0 {
                // per junction: the string voltage is nser*vd
                id += d.grpar * d.nser * vd;
                gd += d.grpar * d.nser;
            }
            d.cap = cap;
            d.gdc = gd;
            if d.vp_tau > 0.0 {
                d.load_vp(c, vd, id, gd, q, cap);
                continue;
            }
            c.st.s[0][s + S_Q] = q;
            if let Some(ip) = &d.mp.ideal {
                c.st.s[0][s + S_REG] = ideal_region(ip, vd);
            }
            c.st.s[0][s + S_VD] = vd;
            c.st.s[0][s + S_ID] = id;
            c.st.s[0][s + S_GD] = gd;
            let ag0 = c.integrate(s + S_Q);
            if ag0 != 0.0 {
                let iq = c.st.s[0][s + S_Q + 1];
                id += iq;
                gd += ag0 * cap;
                // SPICE3's device convergence test (DIOconvTest) covers the
                // charge current too: with 2/h * tt * gd of several siemens
                // a step of a fraction of a millivolt, which the node-voltage
                // test accepts, moves the diode current by a large fraction
                // (oracle: 1N4148 0.1 ns after a reverse-recovery edge,
                // LTspice I(D) = -9.8594 mA as KCL gives; stopping there gave
                // -9.547 mA, `diode/trr_kcl`)
                // Steps at the round-off of the node voltages are not
                // counted: at a picosecond step a reverse-biased junction's
                // 2C/h would otherwise ask for femtovolts. Nor are charge
                // current changes below the round-off of the matrix
                // currents: a mains bridge into 2.2 mF at a 0.1 ns step
                // (2C/h = 2e7 S at 322 V) dithers its node voltages by
                // nanovolts, 2 nA through the reverse-biased junctions'
                // 2Cj/h (bench stiff/bridge_tiny_rs_1u stalled there)
                let dv = vnew - vold;
                if c.init != InitMode::Junction
                    && gq_old.is_finite()
                    && dv.abs() > 1e-9 + 1e-12 * vnew.abs()
                    && (gq_old * dv).abs() > c.i_floor
                    && !c.current_converged(iold + gq_old * dv, iold)
                {
                    c.noncon += 1;
                }
            }
            c.st.s[0][s + S_GEQ] = gd;
            // in terms of the total voltage n*vd: conductance gd/n
            c.stamp_g(&d.h, gd / d.nser);
            c.stamp_i(d.ai, d.k, id - gd * vd);
            if d.ai != d.a {
                c.stamp_g(&d.hrs, d.grs);
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            if d.vp_tau > 0.0 {
                let h = &d.hv;
                let w = c.omega;
                let rs = 1.0 / d.grs;
                c.add_re(h[0], 1.0);
                c.add_re(h[1], -1.0);
                c.add_re(h[2], 1.0);
                c.add_re(h[3], -1.0);
                c.add(h[4], Complex64::new(-rs, -w * rs * d.vp_tau));
                c.stamp_g(&d.h, d.gdc);
                // (1 + jw tau_v) z - (C/Tt) vj = 0; junction current jw Tt z
                c.add(h[5], Complex64::new(1.0, w * d.vp_tau));
                c.add_re(h[6], -d.cap / d.mp.tt);
                c.add_re(h[7], d.cap / d.mp.tt);
                c.add(h[8], Complex64::new(0.0, w * d.mp.tt));
                c.add(h[9], Complex64::new(0.0, -w * d.mp.tt));
                continue;
            }
            c.stamp_y(&d.h, Complex64::new(d.gdc, c.omega * d.cap) / d.nser);
            if d.ai != d.a {
                c.stamp_g(&d.hrs, d.grs);
            }
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // rs thermal, junction shot 2q|Id|, flicker kf*|Id|^af/f
        for d in self.devs.iter().filter(|d| d.parent.is_none()) {
            let id = c.st.s[0][d.s + S_ID];
            let mut push = |part: &'static str, a: usize, b: usize, psd: f64| {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part,
                    port: NoisePort::Current(a, b),
                    psd,
                })
            };
            if d.mp.level2.is_some() {
                // level 2: shot noise only (no rs or fid vectors; Kf has
                // no effect; oracle diode2_noise_kf)
                push("sid", d.ai, d.k, c.shot(id));
                continue;
            }
            if d.mp.ideal.is_some() {
                // idealized diode: `rs` is the thermal noise of the present
                // region's resistance (Ron/Roff/Rrev), `sid` plain shot noise
                let vd = (c.x[d.ai] - c.x[d.k]) / d.nser;
                let (_, g) = d.dc(vd, 0.0);
                push("rs", d.ai, d.k, c.thermal(g));
                push("sid", d.ai, d.k, c.shot(id));
                push("fid", d.ai, d.k, c.flicker(d.mp.kf, d.mp.af, id));
                continue;
            }
            push(
                "rs",
                d.a,
                d.ai,
                if d.ai != d.a { c.thermal(d.grs) } else { 0.0 },
            );
            // Shot noise of both junction current components plus the gmin
            // shunt (oracle, bias sweeps with N = 1, 1.5, 2):
            //   2q |Id + gmin*Vd + 2 Is/N| + 4kT gmin
            // which is 4kT (gd + gmin) at zero bias and 2q Id when forward.
            let i0 = 2.0 * d.is / d.mp.n;
            let gmin = c.p.gmin;
            push("sid", d.ai, d.k, c.shot(id + i0) + c.thermal(gmin));
            push("fid", d.ai, d.k, c.flicker(d.mp.kf, d.mp.af, id));
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        let h = c.integ.h[0];
        for d in &self.devs {
            // The knees of the idealized diode are not located: LTspice's
            // grid steps straight over them while the diode voltage moves
            // smoothly (oracle: timestep/ideal_kink, ideal_breakdown). A
            // region change that makes the voltage jump by more than a volt
            // (a node the diode leaves floating, or catches) is cut down,
            // h/8 per retry (oracle: timestep/ideal_bridge_dcm).
            if d.mp.ideal.is_some() {
                let s0 = &c.st.s[0][d.s..];
                let s1 = &c.st.s[1][d.s..];
                if s0[S_REG] != s1[S_REG] && (s0[S_VD] - s1[S_VD]).abs() > 1.0 && h > 8.0 * c.hmin {
                    c.reject.set(true);
                    dt = dt.min(h / 8.0);
                }
            }
            if d.cap != 0.0 || d.cj != 0.0 || d.mp.tt != 0.0 {
                dt = dt.min(c.charge_step(d.s + S_Q));
            }
        }
        dt
    }
    fn accept(&mut self, _x: &[f64], st: &States, _time: f64) {
        for d in &self.devs {
            if d.mp.ideal.is_some() {
                // a region change keeps the trapezoidal rule (see `trunc`):
                // LTspice rings on a node the diode leaves floating, too
                // (oracle: timestep/ideal_bridge_dcm, sim/buck)
                continue;
            }
            // A junction that turns off (or on) within one step is a
            // discontinuity for the integrator: restart with backward Euler
            // so the trapezoidal rule does not ring (e.g. DCM onset). Not
            // with transit time: the stored charge carries the current
            // through the turn-off (reverse recovery), which LTspice
            // integrates on with the trapezoidal rule and its usual steps
            // (oracle: 1N4148 trr, `diode/trr_snap`; the restart cut the
            // step to 3 ps at the snap and moved trr by 1%).
            // Once the stored charge is gone, though, a recovery that
            // snapped within a step leaves the trapezoidal charge current
            // alternating undamped (i_n = -i_(n-1) at constant charge) while
            // the step grows; LTspice's current settles (oracle: a boost
            // with Tt = 5u recovers at -199 A, then +/-9 mA; a buck with
            // Tt = 50n). Two sign flips of comparable size in a row are
            // that ringing: restart with backward Euler.
            if d.mp.tt != 0.0 {
                let iq = |k: usize| st.s[k][d.s + S_Q + 1];
                let (q1, q2, q3) = (iq(1), iq(2), iq(3));
                let near = |a: f64, b: f64| a.abs() <= 2.0 * b.abs() && b.abs() <= 2.0 * a.abs();
                if q1 * q2 < 0.0
                    && q2 * q3 < 0.0
                    && near(q1, q2)
                    && near(q2, q3)
                    && q1.abs().max(q2.abs()) > 1e-6
                {
                    self.event = true;
                }
                continue;
            }
            let (g1, g2) = (st.s[1][d.s + S_GD], st.s[2][d.s + S_GD]);
            let (i1, i2) = (st.s[1][d.s + S_ID].abs(), st.s[2][d.s + S_ID].abs());
            // A turn-off during reverse recovery is not a discontinuity: the
            // total current (junction plus charge) was already reverse at
            // the last conducting point, and the stored charge keeps the
            // branch current continuous. LTspice keeps its step there
            // (coverage/models/diode/diode_tran_*: no step cut at the
            // snap-off; library 1N4148/1N914/1N4007 trr), so no restart.
            let recovering = g1 < 1e-4 * g2 && st.s[2][d.s + S_ID] + st.s[2][d.s + S_Q + 1] < 0.0;
            if (g1 < 1e-4 * g2 || g2 < 1e-4 * g1) && i1.max(i2) > 1e-6 && !recovering {
                self.event = true;
            }
        }
    }
    fn take_event(&mut self) -> bool {
        std::mem::take(&mut self.event)
    }
    fn set_temp(&mut self, temp: f64, _p: &SimParams) {
        for d in &mut self.devs {
            d.update_temp(temp);
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in self.devs.iter().filter(|d| d.parent.is_none()) {
            out.push(OutVar {
                name: format!("I({})", dev_display(&d.name)),
                kind: VarKind::DeviceCurrent,
            });
        }
    }
    fn eval_outputs(&self, x: &[f64], st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let i = if d.vp_tau > 0.0 {
                x[d.br]
            } else if self.rs_current && d.ai != d.a {
                // the Rs current also carries the internal node's shunt
                // capacitance current; a sidewall behind the main junction's
                // Rs is already in it
                let shared = d.parent.is_some_and(|p| self.devs[p].ai == d.ai);
                if shared {
                    0.0
                } else {
                    d.grs * (x[d.a] - x[d.ai])
                }
            } else {
                st.s[0][d.s + S_ID] + st.s[0][d.s + S_Q + 1]
            };
            if d.parent.is_some() {
                // sidewall junction: add to its main junction (pushed last)
                *out.last_mut().expect("main junction precedes") += i;
            } else {
                out.push(i);
            }
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let i = if d.vp_tau > 0.0 {
                x[d.br]
            } else if self.rs_current && d.ai != d.a {
                let shared = d.parent.is_some_and(|p| self.devs[p].ai == d.ai);
                if shared {
                    Complex64::new(0.0, 0.0)
                } else {
                    (x[d.a] - x[d.ai]) * d.grs
                }
            } else {
                (x[d.ai] - x[d.k]) * Complex64::new(d.gdc, omega * d.cap) / d.nser
            };
            if d.parent.is_some() {
                *out.last_mut().expect("main junction precedes") += i;
            } else {
                out.push(i);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ideal_diode_regions() {
        let p = Ideal {
            gon: 1e3,
            goff: 1e-12,
            grev: 1e3,
            vfwd: 0.5,
            vrev: 5.0,
            ilimit: f64::INFINITY,
            revilimit: f64::INFINITY,
            eps: 0.0,
            reveps: 0.0,
        };
        let (i, _) = ideal_iv(&p, 0.501, 1.0);
        assert!((i - 1.0).abs() < 1e-6);
        let (i, _) = ideal_iv(&p, -5.001, 1.0);
        assert!((i + 1.0).abs() < 1e-6);
        let (i, g) = ideal_iv(&p, 0.2, 1.0);
        assert!(i.abs() < 1e-12 && g == 1e-12);
    }
}
