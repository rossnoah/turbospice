//! R, C, L and K.

use std::collections::HashMap;

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, ElementKind, Model};
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, mgiven, mp, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, SimParams, States,
    TruncCtx, UnknownAlloc, dev_display,
};

// ---------------------------------------------------------------- resistor

#[derive(Debug, Clone)]
struct Resistor {
    name: String,
    a: usize,
    b: usize,
    r0: f64,
    /// Instance polynomial tempcos (`tc=tc1,tc2,...` or `tc1=`/`tc2=`).
    tc: Vec<f64>,
    /// Instance exponential tempco (%/°C).
    tce: f64,
    /// Model tempcos `tc1`, `tc2`, `tce` (multiply the instance factor).
    mtc: [f64; 3],
    /// Reference temperature of the tempcos (model `tnom`, else global).
    tnom: Option<f64>,
    temp: Option<f64>,
    m: f64,
    g: f64,
    noiseless: bool,
    /// Model flicker noise `kf*|I|^af / (f^ef * L^lf * W^wf)` (oracle,
    /// coverage res_noise_*): (kf, af, ef, L^lf * W^wf).
    flicker: Option<(f64, f64, f64, f64)>,
    /// Model `noise=0`: the resistor is noiseless but keeps its vector.
    model_quiet: bool,
    h: [usize; 4],
}

#[derive(Debug, Default)]
pub struct ResistorGroup {
    devs: Vec<Resistor>,
}

/// Instance tempco list: `tc1`, `tc2`, ... as stored by the front end.
fn instance_tcs(e: &Element) -> Vec<f64> {
    // `tc2=` alone is the quadratic coefficient with tc1 = 0 (oracle,
    // coverage res_temp3); `tc=` is tc1
    let get = |i: usize| {
        e.params
            .get(&format!("tc{i}"))
            .copied()
            .or_else(|| (i == 1).then(|| e.params.get("tc").copied()).flatten())
    };
    let n = (1..=16).filter(|&i| get(i).is_some()).max().unwrap_or(0);
    (1..=n).map(|i| get(i).unwrap_or(0.0)).collect()
}

/// Polynomial tempco factor `1 + tc1 dt + tc2 dt^2 + ...`.
fn poly_tc(tc: &[f64], dt: f64) -> f64 {
    let mut f = 1.0;
    let mut p = 1.0;
    for c in tc {
        p *= dt;
        f += c * p;
    }
    f
}

/// Effective drawn length and width of a geometric R/C model: `dlr`/`dw`
/// shrink each side (2x), otherwise `narrow` is taken off once (oracle).
fn effective_lw(m: &Model, l: f64, w: f64) -> (f64, f64) {
    let narrow = mp(Some(m), "narrow", 0.0);
    let le = if mgiven(Some(m), "dlr") {
        l - 2.0 * mp(Some(m), "dlr", 0.0)
    } else {
        l - narrow
    };
    let we = if mgiven(Some(m), "dw") {
        w - 2.0 * mp(Some(m), "dw", 0.0)
    } else {
        w - narrow
    };
    (le, we)
}

impl ResistorGroup {
    /// Add a resistor. With a `.model R`/`RES` card (oracle):
    /// - an instance value is multiplied by the model `R` (alias `scale`);
    /// - without a value, `R = Rsh * Leff / Weff` from the instance `l`/`w`
    ///   (or the model `defl`/`defw`, default width 10 µm);
    /// - the model tempco factor `(1 + tc1 dt + tc2 dt^2) * 1.01^(tce dt)`
    ///   multiplies the instance one, both relative to the model `tnom`.
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        let inst = param(e, &["r", "value", "resistance"]);
        let r0 = match (inst, model) {
            (Some(r), Some(m)) => r * mp(Some(m), "r", 1.0),
            (Some(r), None) => r,
            (None, Some(m)) if mp(Some(m), "rsh", 0.0) != 0.0 => {
                let l = param(e, &["l"]).unwrap_or(mp(Some(m), "defl", 0.0));
                let w = param(e, &["w"]).unwrap_or(mp(Some(m), "defw", 1e-5));
                let (le, we) = effective_lw(m, l, w);
                mp(Some(m), "rsh", 0.0) * le / we
            }
            _ => return Err(SimError::Setup(format!("{}: missing resistance", e.name))),
        };
        let mut d = Resistor {
            name: e.name.clone(),
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            r0,
            tc: instance_tcs(e),
            tce: param(e, &["tce"]).unwrap_or(0.0),
            mtc: [
                mp(model, "tc1", 0.0),
                mp(model, "tc2", 0.0),
                mp(model, "tce", 0.0),
            ],
            tnom: model.and_then(|m| mgiven(Some(m), "tnom").then(|| mp(Some(m), "tnom", 27.0))),
            temp: param(e, &["temp"]),
            m: param(e, &["m"]).unwrap_or(1.0),
            g: 0.0,
            noiseless: super::has_flag(e, "noiseless"),
            flicker: {
                let kf = mp(model, "kf", 0.0);
                (kf > 0.0).then(|| {
                    // L only when given (defl, alias l), W defaults to 10 um
                    let l = param(e, &["l"]).unwrap_or(mp(model, "defl", 0.0));
                    let w = param(e, &["w"]).unwrap_or(mp(model, "defw", 1e-5));
                    let lpart = if l > 0.0 {
                        l.powf(mp(model, "lf", 1.0))
                    } else {
                        1.0
                    };
                    let wpart = if w > 0.0 {
                        w.powf(mp(model, "wf", 1.0))
                    } else {
                        1.0
                    };
                    (
                        kf,
                        mp(model, "af", 2.0),
                        mp(model, "ef", 1.0),
                        lpart * wpart,
                    )
                })
            },
            model_quiet: model.is_some()
                && mgiven(model, "noise")
                && mp(model, "noise", 1.0) == 0.0,
            h: [0; 4],
        };
        d.update(p.temp, p.tnom);
        self.devs.push(d);
        Ok(())
    }
}

impl Resistor {
    fn update(&mut self, temp: f64, tnom: f64) {
        let t = self.temp.unwrap_or(temp);
        let dt = t - self.tnom.unwrap_or(tnom);
        let mut f = poly_tc(&self.tc, dt);
        if self.tce != 0.0 {
            f *= 1.01f64.powf(self.tce * dt);
        }
        if self.mtc != [0.0; 3] {
            f *= poly_tc(&self.mtc[..2], dt) * 1.01f64.powf(self.mtc[2] * dt);
        }
        let r = self.r0 * f;
        let r = if r.abs() < 1e-12 {
            1e-12f64.copysign(r)
        } else {
            r
        };
        self.g = self.m / r;
    }
}

impl DeviceGroup for ResistorGroup {
    fn kind(&self) -> &'static str {
        "R"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.h = m.conductance(d.a, d.b);
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &self.devs {
            c.stamp_g(&d.h, d.g);
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            c.stamp_g(&d.h, d.g);
        }
    }
    fn set_temp(&mut self, temp: f64, p: &SimParams) {
        for d in &mut self.devs {
            d.update(temp, p.tnom);
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        for d in &self.devs {
            if d.noiseless {
                continue;
            }
            let kt = match d.temp {
                Some(t) => super::junction::BOLTZ * (t + super::junction::CTOK),
                None => c.kt(),
            };
            let quiet = if d.model_quiet { 0.0 } else { 1.0 };
            let thermal = 4.0 * kt * d.g.abs() * quiet;
            match d.flicker {
                Some((kf, af, ef, geom)) => {
                    // named `r` and `fid` next to the total (oracle)
                    out.push(NoiseSrc {
                        dev: d.name.clone(),
                        part: "r",
                        port: NoisePort::Current(d.a, d.b),
                        psd: thermal,
                    });
                    let i = (c.x[d.a] - c.x[d.b]) * d.g;
                    let fl = if c.freq > 0.0 {
                        kf * i.abs().max(1e-38).powf(af) / (c.freq.powf(ef) * geom)
                    } else {
                        0.0
                    };
                    out.push(NoiseSrc {
                        dev: d.name.clone(),
                        part: "fid",
                        port: NoisePort::Current(d.a, d.b),
                        psd: fl * quiet,
                    });
                }
                None => out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part: "",
                    port: NoisePort::Current(d.a, d.b),
                    psd: thermal,
                }),
            }
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            out.push(OutVar {
                name: format!("I({})", dev_display(&d.name)),
                kind: VarKind::DeviceCurrent,
            });
        }
    }
    fn eval_outputs(&self, x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            out.push((x[d.a] - x[d.b]) * d.g);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], omega: f64, out: &mut Vec<Complex64>) {
        let _ = omega;
        for d in &self.devs {
            out.push((x[d.a] - x[d.b]) * d.g);
        }
    }
}

// --------------------------------------------------------------- capacitor

#[derive(Debug, Clone)]
struct Capacitor {
    name: String,
    a: usize,
    b: usize,
    /// Internal node after Rser (== al without Rser).
    ai: usize,
    /// Internal node after Lser (== a without Lser).
    al: usize,
    /// Series inductance `Lser`, its shunt conductance `1/RLshunt`, its
    /// branch current and flux state, and the matrix handles
    /// `[a-br, al-br, br-a, br-al, br-br]`.
    lser: f64,
    glsh: f64,
    lbr: usize,
    lq: usize,
    hl: [usize; 5],
    hsh: [usize; 4],
    c: f64,
    /// Capacitance at the reference temperature (model tempcos).
    c0: f64,
    /// Model tempcos `tc1`, `tc2` and their reference temperature.
    tc: [f64; 2],
    /// Instance tempcos (`tc=`, `tc1=`, `tc2=`), multiplying the model ones.
    itc: Vec<f64>,
    tnom: Option<f64>,
    temp: Option<f64>,
    gleak: f64,
    /// Factor on the leakage in the matrix only (topologycheck=0, see
    /// `CapacitorGroup::scale_leak`); the reported current uses `gleak`.
    gleak_k: f64,
    rser: f64,
    gpar: f64,
    cpar: f64,
    ic: Option<f64>,
    q: usize,
    qpar: usize,
    icbr: usize,
    h: [usize; 4],
    hser: [usize; 4],
    hab: [usize; 4],
    hic: [usize; 5],
}

#[derive(Debug, Default)]
pub struct CapacitorGroup {
    devs: Vec<Capacitor>,
}

impl CapacitorGroup {
    /// Add a capacitor. With a `.model C`/`CAP` card (oracle): an instance
    /// value is multiplied by the model `C` and `scale`; without one,
    /// `C = Cj Leff Weff + Cjsw 2 (Leff + Weff)` from the instance `l`/`w`;
    /// the model `tc1`/`tc2` apply relative to the model `tnom`.
    pub fn add(
        &mut self,
        e: &Element,
        model: Option<&Model>,
        p: &SimParams,
    ) -> Result<(), SimError> {
        let inst = param(e, &["c", "value", "capacitance"]);
        let c = match (inst, model) {
            (Some(c), Some(m)) => c * mp(Some(m), "c", 1.0) * mp(Some(m), "scale", 1.0),
            (Some(c), None) => c,
            (None, Some(m)) if mgiven(Some(m), "cj") || mgiven(Some(m), "cjsw") => {
                let l = param(e, &["l"]).unwrap_or(0.0);
                let w = param(e, &["w"]).unwrap_or(mp(Some(m), "defw", 1e-5));
                let (le, we) = effective_lw(m, l, w);
                mp(Some(m), "cj", 0.0) * le * we + mp(Some(m), "cjsw", 0.0) * 2.0 * (le + we)
            }
            _ => return Err(SimError::Setup(format!("{}: missing capacitance", e.name))),
        };
        let m = param(e, &["m"]).unwrap_or(1.0);
        let c = c * m;
        let tc = [mp(model, "tc1", 0.0), mp(model, "tc2", 0.0)];
        let tnom = model.and_then(|m| mgiven(Some(m), "tnom").then(|| mp(Some(m), "tnom", 27.0)));
        let temp = param(e, &["temp"]);
        let c0 = c;
        let itc = instance_tcs(e);
        let c = if tc == [0.0; 2] && itc.is_empty() {
            c
        } else {
            let dt = temp.unwrap_or(p.temp) - tnom.unwrap_or(p.tnom);
            c0 * poly_tc(&tc, dt) * poly_tc(&itc, dt)
        };
        let rpar = param(e, &["rpar"]);
        let lser = param(e, &["lser"]).unwrap_or(0.0).max(0.0) / m;
        let mut cpar = param(e, &["cpar"]).unwrap_or(0.0) * m;
        if lser > 0.0 {
            // LTspice: "Increased Cpar to C*1e-6" with Lser (oracle)
            cpar = cpar.max(c * 1e-6);
        }
        self.devs.push(Capacitor {
            name: e.name.clone(),
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            ai: e.nodes[0] as usize,
            al: e.nodes[0] as usize,
            lser,
            glsh: param(e, &["rlshunt"])
                .filter(|r| *r > 0.0 && lser > 0.0)
                .map_or(0.0, |r| m / r),
            lbr: 0,
            lq: 0,
            hl: [0; 5],
            hsh: [0; 4],
            c,
            c0,
            tc,
            itc,
            tnom,
            temp,
            // Implicit leak C*gfarad (DC/tran only); an explicit Rpar replaces it.
            gleak: if rpar.is_some() {
                0.0
            } else {
                (c * p.gfarad).abs()
            },
            gleak_k: 1.0,
            rser: param(e, &["rser"]).unwrap_or(0.0) / m,
            gpar: rpar.filter(|r| *r != 0.0).map(|r| m / r).unwrap_or(0.0),
            cpar,
            ic: param(e, &["ic"]),
            q: 0,
            qpar: 0,
            icbr: 0,
            h: [0; 4],
            hser: [0; 4],
            hab: [0; 4],
            hic: [0; 5],
        });
        Ok(())
    }
}

impl CapacitorGroup {
    /// Raise the DC leakage of capacitor `i` to at least `g` (topology
    /// check: a node reached only through this capacitor).
    pub fn set_min_leak(&mut self, i: usize, g: f64) {
        if let Some(d) = self.devs.get_mut(i)
            && d.gleak < g
            && d.gpar == 0.0
        {
            d.gleak = g;
        }
    }

    /// DC leakage of capacitor `i`.
    pub fn leak(&self, i: usize) -> f64 {
        self.devs.get(i).map_or(0.0, |d| d.gleak)
    }

    /// Multiply the leakage of capacitor `i` by `k` in the matrix only. With
    /// topologycheck=0 a node held only by 1e-21 S leakages next to a 1 mS
    /// resistor is exactly singular in double precision; scaling every
    /// leakage around such nodes by one factor keeps their voltages (ratios
    /// of leakages) and makes them solvable, as LTspice does
    /// (coverage opt_topologycheck0).
    pub fn scale_leak(&mut self, i: usize, k: f64) {
        if let Some(d) = self.devs.get_mut(i) {
            d.gleak_k = d.gleak_k.max(k);
        }
    }
}

impl DeviceGroup for CapacitorGroup {
    fn kind(&self) -> &'static str {
        "C"
    }
    fn set_temp(&mut self, temp: f64, p: &SimParams) {
        for d in &mut self.devs {
            if d.tc != [0.0; 2] || !d.itc.is_empty() {
                let dt = d.temp.unwrap_or(temp) - d.tnom.unwrap_or(p.tnom);
                d.c = d.c0 * poly_tc(&d.tc, dt) * poly_tc(&d.itc, dt);
            }
        }
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if d.lser > 0.0 {
                d.al = a.internal_node(format!("{}#lser", d.name));
                d.lbr = a.branch(format!("{}#lser", d.name), None);
                d.lq = a.states(2);
            }
            d.ai = d.al;
            if d.rser > 0.0 {
                d.ai = a.internal_node(format!("{}#ser", d.name));
            }
            d.q = a.states(2);
            if d.cpar != 0.0 {
                d.qpar = a.states(2);
            }
            if d.ic.is_some() {
                d.icbr = a.branch(format!("{}#ic", d.name), None);
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.h = m.conductance(d.ai, d.b);
            if d.ai != d.al {
                d.hser = m.conductance(d.al, d.ai);
            }
            if d.lbr != 0 {
                d.hl = [
                    m.entry(d.a, d.lbr),
                    m.entry(d.al, d.lbr),
                    m.entry(d.lbr, d.a),
                    m.entry(d.lbr, d.al),
                    m.entry(d.lbr, d.lbr),
                ];
                if d.glsh != 0.0 {
                    d.hsh = m.conductance(d.a, d.al);
                }
            }
            d.hab = m.conductance(d.a, d.b);
            if d.icbr != 0 {
                let br = d.icbr;
                d.hic = [
                    m.entry(d.ai, br),
                    m.entry(d.b, br),
                    m.entry(br, d.ai),
                    m.entry(br, d.b),
                    m.entry(br, br),
                ];
            }
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &self.devs {
            let v = c.x[d.ai] - c.x[d.b];
            c.st.s[0][d.q] = d.c * v;
            let ag0 = c.integrate(d.q);
            if ag0 != 0.0 {
                let geq = ag0 * d.c;
                let ceq = c.st.s[0][d.q + 1] - geq * v;
                c.stamp_g(&d.h, geq);
                c.stamp_i(d.ai, d.b, ceq);
            }
            c.stamp_g(&d.h, d.gleak * d.gleak_k);
            if d.ai != d.al {
                c.stamp_g(&d.hser, 1.0 / d.rser);
            }
            if d.lbr != 0 {
                let flux = d.lser * c.x[d.lbr];
                c.st.s[0][d.lq] = flux;
                let ag0 = c.integrate(d.lq);
                c.add(d.hl[0], 1.0);
                c.add(d.hl[1], -1.0);
                c.add(d.hl[2], 1.0);
                c.add(d.hl[3], -1.0);
                c.add(d.hl[4], -ag0 * d.lser);
                c.rhs[d.lbr] += c.st.s[0][d.lq + 1] - ag0 * flux;
                if d.glsh != 0.0 {
                    c.stamp_g(&d.hsh, d.glsh);
                }
            }
            if d.gpar != 0.0 {
                c.stamp_g(&d.hab, d.gpar);
            }
            if d.cpar != 0.0 {
                let vab = c.x[d.a] - c.x[d.b];
                c.st.s[0][d.qpar] = d.cpar * vab;
                let ag0 = c.integrate(d.qpar);
                if ag0 != 0.0 {
                    let geq = ag0 * d.cpar;
                    let ceq = c.st.s[0][d.qpar + 1] - geq * vab;
                    c.stamp_g(&d.hab, geq);
                    c.stamp_i(d.a, d.b, ceq);
                }
            }
            if d.icbr != 0 {
                if !c.is_tran() && c.use_ic {
                    let ic = d.ic.unwrap_or(0.0);
                    c.add(d.hic[0], 1.0);
                    c.add(d.hic[1], -1.0);
                    c.add(d.hic[2], 1.0);
                    c.add(d.hic[3], -1.0);
                    c.add(d.hic[4], -1e-3);
                    c.rhs[d.icbr] += ic;
                } else {
                    c.add(d.hic[4], 1.0);
                }
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            c.stamp_c(&d.h, d.c);
            if d.ai != d.al {
                c.stamp_g(&d.hser, 1.0 / d.rser);
            }
            if d.lbr != 0 {
                c.add_re(d.hl[0], 1.0);
                c.add_re(d.hl[1], -1.0);
                c.add_re(d.hl[2], 1.0);
                c.add_re(d.hl[3], -1.0);
                c.add(d.hl[4], Complex64::new(0.0, -c.omega * d.lser));
                if d.glsh != 0.0 {
                    c.stamp_g(&d.hsh, d.glsh);
                }
            }
            if d.gpar != 0.0 {
                c.stamp_g(&d.hab, d.gpar);
            }
            if d.cpar != 0.0 {
                c.stamp_c(&d.hab, d.cpar);
            }
            if d.icbr != 0 {
                c.add_re(d.hic[4], 1.0);
            }
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        for d in &self.devs {
            if d.ai != d.al {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part: "",
                    port: NoisePort::Current(d.al, d.ai),
                    psd: c.thermal(1.0 / d.rser),
                });
            }
            if d.gpar != 0.0 {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part: "",
                    port: NoisePort::Current(d.a, d.b),
                    psd: c.thermal(d.gpar),
                });
            }
        }
    }
    fn init_uic(&mut self, x: &[f64], st: &mut States) {
        for d in &self.devs {
            let v = d.ic.unwrap_or(x[d.ai] - x[d.b]);
            st.s[0][d.q] = d.c * v;
            st.s[0][d.q + 1] = 0.0;
            if d.cpar != 0.0 {
                st.s[0][d.qpar] = d.cpar * (x[d.a] - x[d.b]);
                st.s[0][d.qpar + 1] = 0.0;
            }
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            dt = dt.min(c.charge_step(d.q));
            if d.cpar != 0.0 {
                dt = dt.min(c.charge_step(d.qpar));
            }
        }
        dt
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            out.push(OutVar {
                name: format!("I({})", dev_display(&d.name)),
                kind: VarKind::DeviceCurrent,
            });
        }
    }
    fn eval_outputs(&self, x: &[f64], st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let mut i = if d.lbr != 0 {
                // the series branch carries the Lser current and its shunt
                x[d.lbr] + d.glsh * (x[d.a] - x[d.al])
            } else {
                let mut i = st.s[0][d.q + 1] + d.gleak * (x[d.ai] - x[d.b]);
                if d.icbr != 0 {
                    i += x[d.icbr];
                }
                i
            };
            i += d.gpar * (x[d.a] - x[d.b]);
            if d.cpar != 0.0 {
                i += st.s[0][d.qpar + 1];
            }
            out.push(i);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], omega: f64, out: &mut Vec<Complex64>) {
        let j = Complex64::new(0.0, omega);
        for d in &self.devs {
            let vab = x[d.a] - x[d.b];
            let series = if d.lbr != 0 {
                x[d.lbr] + (x[d.a] - x[d.al]) * d.glsh
            } else {
                (x[d.ai] - x[d.b]) * (j * d.c)
            };
            out.push(series + vab * (j * d.cpar + d.gpar));
        }
    }
}

// ---------------------------------------------------------------- inductor

#[derive(Debug, Clone)]
struct Inductor {
    name: String,
    a: usize,
    b: usize,
    l: f64,
    rser: f64,
    /// Rser was given explicitly (the implicit 1 mOhm is noiseless).
    rser_given: bool,
    gpar: f64,
    cpar: f64,
    ic: Option<f64>,
    br: usize,
    flux: usize,
    qpar: usize,
    hkcl: [usize; 4],
    hbb: usize,
    hab: [usize; 4],
}

#[derive(Debug, Clone)]
struct Coupling {
    i: usize,
    j: usize,
    m: f64,
    hij: usize,
    hji: usize,
}

#[derive(Debug, Default)]
pub struct InductorGroup {
    devs: Vec<Inductor>,
    couplings: Vec<Coupling>,
    /// Raw K statements: (name, inductor names, k).
    pending_k: Vec<(String, Vec<String>, f64)>,
    fluxes: Vec<f64>,
    /// Last load was a DC (OP) load.
    dc_mode: bool,
    /// `.options thev_induc`: every inductor reports zero OP flux.
    thev: bool,
}

impl InductorGroup {
    pub fn add(&mut self, e: &Element, p: &SimParams) -> Result<(), SimError> {
        let l = param(e, &["l", "value", "inductance"])
            .ok_or_else(|| SimError::Setup(format!("{}: missing inductance", e.name)))?;
        // instance tempcos relative to tnom, at the instance `temp` if given
        // (oracle, coverage l_tc_temp)
        let itc = instance_tcs(e);
        let l = if itc.is_empty() {
            l
        } else {
            l * poly_tc(&itc, param(e, &["temp"]).unwrap_or(p.temp) - p.tnom)
        };
        let m = param(e, &["m"]).unwrap_or(1.0);
        let rpar = param(e, &["rpar"]);
        self.devs.push(Inductor {
            name: e.name.clone(),
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            l: l / m,
            // NaN marks "not given": resolved in `finish` (default 1 mΩ).
            rser: param(e, &["rser"]).map(|r| r / m).unwrap_or(f64::NAN),
            rser_given: param(e, &["rser"]).is_some(),
            gpar: rpar.filter(|r| *r != 0.0).map(|r| m / r).unwrap_or(0.0),
            cpar: param(e, &["cpar"]).unwrap_or(0.0) * m,
            ic: param(e, &["ic"]),
            br: 0,
            flux: 0,
            qpar: 0,
            hkcl: [0; 4],
            hbb: 0,
            hab: [0; 4],
        });
        Ok(())
    }

    pub fn add_coupling(&mut self, e: &Element) -> Result<(), SimError> {
        debug_assert_eq!(e.kind, ElementKind::MutualInductance);
        let k = param(e, &["k", "value", "coupling"])
            .ok_or_else(|| SimError::Setup(format!("{}: missing coupling coefficient", e.name)))?;
        let names: Vec<String> = e
            .extra
            .iter()
            .chain(e.control.iter())
            .map(|s| s.to_ascii_lowercase())
            .collect();
        if names.len() < 2 {
            return Err(SimError::Setup(format!(
                "{}: needs at least two inductors",
                e.name
            )));
        }
        self.pending_k.push((e.name.clone(), names, k));
        Ok(())
    }

    /// Resolve K statements and default series resistances.
    /// `nonlinear`: names (lower-case) of Flux=/hysteretic-core inductors,
    /// which K statements may not couple (LTspice error).
    pub fn finish(&mut self, p: &SimParams, nonlinear: &[String]) -> Result<(), SimError> {
        let idx: HashMap<String, usize> = self
            .devs
            .iter()
            .enumerate()
            .map(|(i, d)| (d.name.to_ascii_lowercase(), i))
            .collect();
        let mut in_k = vec![false; self.devs.len()];
        for (kname, names, k) in std::mem::take(&mut self.pending_k) {
            let mut ids = Vec::new();
            for n in &names {
                // A schematic inductor `L§<name>` is called `<name>`
                // (the netlist strips the prefix), so K statements use the
                // bare InstName (LTspice, examples/Educational/Electrometer).
                if let Some(nl) = nonlinear.iter().find(|x| **x == *n) {
                    return Err(SimError::Setup(format!(
                        "{kname}: Mutual inductance statements aren't supported between non-linear inductors: {nl}."
                    )));
                }
                let i = *idx
                    .get(n)
                    .ok_or_else(|| SimError::Setup(format!("{kname}: unknown inductor {n}")))?;
                ids.push(i);
                in_k[i] = true;
            }
            for x in 0..ids.len() {
                for y in x + 1..ids.len() {
                    let (i, j) = (ids[x], ids[y]);
                    let m = k * (self.devs[i].l * self.devs[j].l).sqrt();
                    self.couplings.push(Coupling {
                        i,
                        j,
                        m,
                        hij: 0,
                        hji: 0,
                    });
                }
            }
        }
        self.thev = p.thev_induc;
        for (i, d) in self.devs.iter_mut().enumerate() {
            if d.rser.is_nan() {
                d.rser = if p.thev_induc || in_k[i] { 0.0 } else { 1e-3 };
            }
        }
        self.fluxes = vec![0.0; self.devs.len()];
        Ok(())
    }

    pub(crate) fn set_ic_impl(&mut self, name: &str, i: f64) -> bool {
        match self
            .devs
            .iter_mut()
            .find(|d| d.name.eq_ignore_ascii_case(name))
        {
            Some(d) => {
                d.ic = Some(i);
                true
            }
            None => false,
        }
    }

    /// Branch-current unknown of each inductor, by name (for `.ic I(L)`).
    pub fn branch_of(&self, name: &str) -> Option<usize> {
        self.devs
            .iter()
            .find(|d| d.name.eq_ignore_ascii_case(name))
            .map(|d| d.br)
    }
}

impl DeviceGroup for InductorGroup {
    fn kind(&self) -> &'static str {
        "L"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.br = a.branch(format!("I({})", dev_display(&d.name)), Some(&d.name));
            d.flux = a.states(2);
            if d.cpar != 0.0 {
                d.qpar = a.states(2);
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.hkcl = [
                m.entry(d.a, d.br),
                m.entry(d.b, d.br),
                m.entry(d.br, d.a),
                m.entry(d.br, d.b),
            ];
            d.hbb = m.entry(d.br, d.br);
            d.hab = m.conductance(d.a, d.b);
        }
        for k in &mut self.couplings {
            let (bi, bj) = (self.devs[k.i].br, self.devs[k.j].br);
            k.hij = m.entry(bi, bj);
            k.hji = m.entry(bj, bi);
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        let hold_ic = !c.is_tran() && c.use_ic;
        self.dc_mode = !c.is_tran();
        for (i, d) in self.devs.iter().enumerate() {
            self.fluxes[i] = d.l * c.x[d.br];
        }
        for k in &self.couplings {
            self.fluxes[k.i] += k.m * c.x[self.devs[k.j].br];
            self.fluxes[k.j] += k.m * c.x[self.devs[k.i].br];
        }
        let mut ag0 = 0.0;
        for (i, d) in self.devs.iter().enumerate() {
            c.st.s[0][d.flux] = self.fluxes[i];
            ag0 = c.integrate(d.flux);
            c.add(d.hkcl[0], 1.0);
            c.add(d.hkcl[1], -1.0);
            if hold_ic && d.ic.is_some() {
                c.add(d.hbb, 1.0);
                c.rhs[d.br] += d.ic.unwrap_or(0.0);
            } else {
                c.add(d.hkcl[2], 1.0);
                c.add(d.hkcl[3], -1.0);
                c.add(d.hbb, -(d.rser + ag0 * d.l));
                let veq = c.st.s[0][d.flux + 1];
                c.rhs[d.br] += veq - ag0 * self.fluxes[i];
            }
            if d.gpar != 0.0 {
                c.stamp_g(&d.hab, d.gpar);
            } else if d.l != 0.0 {
                // implicit shunt 1e-12/L (DC and transient only, oracle OQ-A9)
                c.stamp_g(&d.hab, 1e-12 / d.l.abs());
            }
            if d.cpar != 0.0 {
                let vab = c.x[d.a] - c.x[d.b];
                c.st.s[0][d.qpar] = d.cpar * vab;
                let a0 = c.integrate(d.qpar);
                if a0 != 0.0 {
                    let geq = a0 * d.cpar;
                    let ceq = c.st.s[0][d.qpar + 1] - geq * vab;
                    c.stamp_g(&d.hab, geq);
                    c.stamp_i(d.a, d.b, ceq);
                }
            }
        }
        if ag0 != 0.0 {
            for k in &self.couplings {
                let held_i = hold_ic && self.devs[k.i].ic.is_some();
                let held_j = hold_ic && self.devs[k.j].ic.is_some();
                if !held_i {
                    c.add(k.hij, -ag0 * k.m);
                }
                if !held_j {
                    c.add(k.hji, -ag0 * k.m);
                }
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        let jw = Complex64::new(0.0, c.omega);
        for d in &self.devs {
            c.add_re(d.hkcl[0], 1.0);
            c.add_re(d.hkcl[1], -1.0);
            c.add_re(d.hkcl[2], 1.0);
            c.add_re(d.hkcl[3], -1.0);
            c.add(d.hbb, -(jw * d.l + d.rser));
            if d.gpar != 0.0 {
                c.stamp_g(&d.hab, d.gpar);
            }
            if d.cpar != 0.0 {
                c.stamp_c(&d.hab, d.cpar);
            }
        }
        for k in &self.couplings {
            c.add(k.hij, -jw * k.m);
            c.add(k.hji, -jw * k.m);
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // explicit Rser and Rpar are noisy; the implicit 1 mOhm Rser is not
        // (oracle: no `v(L1)` vector for a plain inductor)
        for d in &self.devs {
            if d.rser_given && d.rser > 0.0 {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part: "",
                    port: NoisePort::Branch(d.br),
                    psd: 4.0 * c.kt() * d.rser,
                });
            }
            if d.gpar != 0.0 {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part: "",
                    port: NoisePort::Current(d.a, d.b),
                    psd: c.thermal(d.gpar),
                });
            }
        }
    }
    fn init_uic(&mut self, _x: &[f64], st: &mut States) {
        let cur: Vec<f64> = self.devs.iter().map(|d| d.ic.unwrap_or(0.0)).collect();
        for (i, d) in self.devs.iter().enumerate() {
            self.fluxes[i] = d.l * cur[i];
        }
        for k in &self.couplings {
            self.fluxes[k.i] += k.m * cur[k.j];
            self.fluxes[k.j] += k.m * cur[k.i];
        }
        for (i, d) in self.devs.iter().enumerate() {
            st.s[0][d.flux] = self.fluxes[i];
            st.s[0][d.flux + 1] = 0.0;
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            // LTspice halves the voltage part of the flux tolerance of
            // inductors with series resistance (oracle: sim/rl_tran and an
            // `L1 a 0 1m` driven by a SINE current agree only with this;
            // with Rser=0 the SPICE3 tolerance matches)
            let kv = if d.rser > 0.0 { 0.5 } else { 1.0 };
            dt = dt.min(c.charge_step_k(d.flux, kv));
            if d.cpar != 0.0 {
                dt = dt.min(c.charge_step(d.qpar));
            }
        }
        dt
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            out.push(OutVar {
                name: format!("I({})", dev_display(&d.name)),
                kind: VarKind::DeviceCurrent,
            });
        }
        for d in &self.devs {
            out.push(OutVar {
                name: format!("{}:flux", dev_display(&d.name)),
                kind: VarKind::Voltage,
            });
        }
    }
    fn eval_outputs(&self, x: &[f64], st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let gsh = if d.gpar != 0.0 {
                d.gpar
            } else if d.l != 0.0 {
                1e-12 / d.l.abs()
            } else {
                0.0
            };
            let mut i = x[d.br] + gsh * (x[d.a] - x[d.b]);
            if d.cpar != 0.0 {
                i += st.s[0][d.qpar + 1];
            }
            out.push(i);
        }
        for d in &self.devs {
            // LTspice reports zero flux at the OP for Thevenin (Rser=0)
            // inductors, and for every inductor with thev_induc (oracle,
            // coverage opt_thev_induc)
            if self.dc_mode && (d.rser == 0.0 || self.thev) {
                out.push(0.0);
            } else {
                out.push(st.s[0][d.flux]);
            }
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], omega: f64, out: &mut Vec<Complex64>) {
        let j = Complex64::new(0.0, omega);
        for d in &self.devs {
            out.push(x[d.br] + (x[d.a] - x[d.b]) * (j * d.cpar + d.gpar));
        }
        for d in &self.devs {
            out.push(x[d.br] * d.l);
        }
    }
}
