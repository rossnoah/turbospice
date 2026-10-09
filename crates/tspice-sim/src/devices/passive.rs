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
    /// Flicker noise `kf |I|^af / (f^ef W^wf L^lf)` (RES model): kf, af,
    /// ef, and the precomputed geometry factor W^wf L^lf.
    flicker: Option<(f64, f64, f64, f64)>,
    h: [usize; 4],
}

#[derive(Debug, Default)]
pub struct ResistorGroup {
    devs: Vec<Resistor>,
}

/// Instance tempco list: `tc1`, `tc2`, ... as stored by the front end.
/// A missing lower order is 0 (`tc2=` alone is a pure quadratic tempco;
/// oracle coverage/models/res/res_temp3).
fn instance_tcs(e: &Element) -> Vec<f64> {
    let get = |i: usize| {
        e.params
            .get(&format!("tc{i}"))
            .or_else(|| if i == 1 { e.params.get("tc") } else { None })
            .copied()
    };
    let n = (1..=16).rev().find(|&i| get(i).is_some()).unwrap_or(0);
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
            // `mfactor`/`mfact` are aliases of `m` (oracle: res_temp4)
            m: param(e, &["m", "mfactor", "mfact"]).unwrap_or(1.0),
            g: 0.0,
            // a model `noise=0` makes it noiseless; an instance `noise=0`
            // has no effect (oracle: res_noise_noise, res_noise_ipnoise)
            noiseless: super::has_flag(e, "noiseless")
                || (mgiven(model, "noise") && mp(model, "noise", 1.0) == 0.0),
            flicker: (mp(model, "kf", 0.0) != 0.0).then(|| {
                // oracle (coverage/models/res/res_noise_*): af defaults to
                // 2, ef/wf/lf to 1, W to the model defw (10u); without an
                // L the length factor is 1
                let w = param(e, &["w"])
                    .or_else(|| model.and_then(|m| super::lookup(m, "w")))
                    .unwrap_or_else(|| mp(model, "defw", 1e-5));
                let l = param(e, &["l"])
                    .or_else(|| model.and_then(|m| super::lookup(m, "l")))
                    .unwrap_or_else(|| mp(model, "defl", 0.0));
                let mut geo = w.powf(mp(model, "wf", 1.0));
                if l > 0.0 {
                    geo *= l.powf(mp(model, "lf", 1.0));
                }
                (
                    mp(model, "kf", 0.0),
                    mp(model, "af", 2.0),
                    mp(model, "ef", 1.0),
                    geo,
                )
            }),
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
            let thermal = 4.0 * kt * d.g.abs();
            let Some((kf, af, ef, geo)) = d.flicker else {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part: "",
                    port: NoisePort::Current(d.a, d.b),
                    psd: thermal,
                });
                continue;
            };
            // with flicker noise the mechanisms are `r` and `fid`
            out.push(NoiseSrc {
                dev: d.name.clone(),
                part: "r",
                port: NoisePort::Current(d.a, d.b),
                psd: thermal,
            });
            let i = ((c.x[d.a] - c.x[d.b]) * d.g).abs();
            out.push(NoiseSrc {
                dev: d.name.clone(),
                part: "fid",
                port: NoisePort::Current(d.a, d.b),
                psd: if c.freq > 0.0 {
                    kf * i.powf(af) / (c.freq.powf(ef) * geo)
                } else {
                    0.0
                },
            });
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
    /// Internal node after Rser (== a without Rser).
    al: usize,
    /// Node of the capacitance itself: after Lser (== al without Lser).
    ai: usize,
    c: f64,
    /// Series inductance `Lser` (between al and ai) and its shunt
    /// conductance 1/`RLshunt`.
    lser: f64,
    grlsh: f64,
    /// Lser branch current and flux state.
    lbr: usize,
    flux: usize,
    hl: [usize; 5],
    hlsh: [usize; 4],
    /// Capacitance at the reference temperature (model tempcos).
    c0: f64,
    /// Model tempcos `tc1`, `tc2` and their reference temperature.
    tc: [f64; 2],
    /// Instance polynomial tempcos (`tc=` / `tc1=`, `tc2=`; oracle
    /// coverage/models/cap/cap_ac7), multiplying the model factor.
    itc: Vec<f64>,
    /// Model voltage coefficients `vc1`, `vc2`: C(V) = C (1 + vc1 V + vc2 V^2).
    vc: [f64; 2],
    /// Small-signal capacitance at the operating point (for .ac).
    cop: f64,
    tnom: Option<f64>,
    temp: Option<f64>,
    gleak: f64,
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
    /// Extremum history of each capacitor, for [`extremum_step`].
    ext: Vec<ExtHist>,
}

/// The last extremum of a capacitor's charge and the swings between the
/// last three.
#[derive(Debug, Clone, Copy)]
struct ExtHist {
    q: f64,
    swings: [f64; 2],
}

/// Successive swings this close (relative) make a steady ripple.
const EXTREMUM_STEADY: f64 = 0.25;

/// A missed extremum counts when it is this fraction of the swing between
/// successive extrema.
const EXTREMUM_FRACTION: f64 = 0.02;

/// Extremum landing, beyond LTspice: the step after which a capacitor's
/// current changes sign is retried so that it ends on the voltage extremum.
///
/// The truncation-error control keeps the error of the charge within
/// `reltol` of its value, so a small ripple on a large voltage (a converter
/// output, 8 mV on 4.7 V) is taken in steps that cut across its peaks: the
/// peak-to-peak value of the points is short of the waveform's (bench
/// `buck_sync`: 7.61 mV against a converged 8.24 mV). With the current
/// linear across the step, the peak is at `tau = h i0 / (i0 - i1)` and the
/// points miss it by `min(|i0| tau, |i1| (h - tau)) / 2C`. When that is more
/// than `EXTREMUM_FRACTION` of the swing since the previous extremum (and
/// more than 10 vntol) the step is retried with `tau`. The swing must be at
/// least `reltol` of the voltage (smaller wiggles are numerical noise).
///
/// Only a steady ripple counts: the last two swings and this one agree to
/// `EXTREMUM_STEADY`, so the wiggles of a transient (whose points LTspice
/// places the same way as tspice) are left alone. So are peaks approached
/// other than smoothly (the current fell towards zero over the step before;
/// not trapezoidal ringing) and peaks near an end of the step (the points
/// nearly hold them).
fn extremum_step(c: &TruncCtx, q: usize, cap: f64, hist: &ExtHist) -> f64 {
    let [s1, s2] = hist.swings;
    if !(s1.is_finite() && s2.is_finite()) || (s1 - s2).abs() > EXTREMUM_STEADY * s2 {
        return f64::INFINITY;
    }
    let s = &c.st.s;
    let h = c.integ.h[0];
    let (im, i0, i1) = (s[2][q + 1], s[1][q + 1], s[0][q + 1]);
    // a smooth approach: the current fell towards zero over the last step
    let smooth = im * i0 > 0.0 && im.abs() > i0.abs();
    if i0 * i1 >= 0.0 || !smooth || cap == 0.0 {
        return f64::INFINITY;
    }
    let tau = h * i0 / (i0 - i1);
    if tau < 0.2 * h || tau > 0.8 * h {
        // near an end of the step the points nearly hold the peak
        return f64::INFINITY;
    }
    let peak = s[1][q] + 0.5 * i0 * tau;
    let miss = (i0 * tau).abs().min((i1 * (h - tau)).abs()) * 0.5 / cap.abs();
    let swing_q = (peak - hist.q).abs();
    if (swing_q - s1).abs() > EXTREMUM_STEADY * s1 {
        return f64::INFINITY;
    }
    let swing = swing_q / cap.abs();
    // a ripple at least as large as the truncation-error tolerance of the
    // voltage it rides on (smaller wiggles are numerical noise)
    let level = peak.abs().max(hist.q.abs()) / cap.abs();
    if miss > EXTREMUM_FRACTION * swing
        && swing > c.p.reltol * level
        && miss > 10.0 * c.p.vntol
        && tau > c.hmin
    {
        c.reject.set(true);
        tau
    } else {
        f64::INFINITY
    }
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
        let itc = instance_tcs(e);
        let c0 = c;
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
            // LTspice raises Cpar to C*1e-6 when Lser is given (log:
            // "Increased Cpar to ..."; oracle coverage/elements/c_lser_rlshunt)
            cpar = cpar.max(c.abs() * 1e-6);
        }
        self.devs.push(Capacitor {
            name: e.name.clone(),
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            al: e.nodes[0] as usize,
            ai: e.nodes[0] as usize,
            c,
            lser,
            grlsh: param(e, &["rlshunt"])
                .filter(|r| *r > 0.0 && lser > 0.0)
                .map_or(0.0, |r| m / r),
            lbr: 0,
            flux: 0,
            hl: [0; 5],
            hlsh: [0; 4],
            c0,
            tc,
            itc,
            vc: [mp(model, "vc1", 0.0), mp(model, "vc2", 0.0)],
            cop: c,
            tnom,
            temp,
            // Implicit leak C*gfarad (DC/tran only) with gfarad limited to
            // gmin (oracle, coverage/directives/opt_gfarad: gfarad=1e-3 on
            // 1 F leaks 1e-12 S; opt_gfarad_gmin: with gmin=1e-9, 1e-9 S;
            // gfarad=1e-3 gmin=1e-9 on 1 nF leaks 1e-18 S, gfarad=1e-15 on
            // 1 F 1e-15 S); an explicit Rpar replaces it.
            gleak: if rpar.is_some() {
                0.0
            } else {
                (c * p.gfarad.min(p.gmin)).abs()
            },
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
    /// DC leakage conductance (`C·gfarad`, at most gmin) of each capacitor
    /// without Lser: (name, node a, node b, conductance).
    pub fn dc_leaks(&self) -> Vec<(String, usize, usize, f64)> {
        self.devs
            .iter()
            .filter(|d| d.lser == 0.0)
            .map(|d| (d.name.clone(), d.a, d.b, d.gleak))
            .collect()
    }
}

impl Capacitor {
    /// Charge and incremental capacitance at voltage `v`.
    fn charge(&self, v: f64) -> (f64, f64) {
        let [a, b] = self.vc;
        if a == 0.0 && b == 0.0 {
            return (self.c * v, self.c);
        }
        // the capacitance does not go negative: C(V) = C max(0, 1 + vc1 V +
        // vc2 V^2) (oracle: vc1=0.2 driven to -5 V settles at the source
        // voltage instead of running away; coverage/models/cap/cap_tran_vc1)
        let qp = |v: f64| v * (1.0 + a * v / 2.0 + b * v * v / 3.0);
        let f = |v: f64| 1.0 + a * v + b * v * v;
        // roots of f between 0 and v (f(0) = 1 > 0), in order from 0
        let mut roots: Vec<f64> = if b == 0.0 {
            vec![-1.0 / a]
        } else {
            let disc = a * a - 4.0 * b;
            if disc < 0.0 {
                Vec::new()
            } else {
                let sq = disc.sqrt();
                vec![(-a - sq) / (2.0 * b), (-a + sq) / (2.0 * b)]
            }
        };
        roots.retain(|r| {
            r.is_finite() && *r != 0.0 && r.signum() == v.signum() && r.abs() < v.abs()
        });
        roots.sort_by(|x, y| x.abs().total_cmp(&y.abs()));
        let q = match roots.as_slice() {
            [] => qp(v),
            [r] => qp(*r),
            [r1, r2, ..] => qp(*r1) + qp(v) - qp(*r2),
        };
        (self.c * q, self.c * f(v).max(0.0))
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
            if d.rser > 0.0 {
                d.al = a.internal_node(format!("{}#ser", d.name));
            }
            d.ai = d.al;
            if d.lser > 0.0 {
                d.ai = a.internal_node(format!("{}#lser", d.name));
                d.lbr = a.branch(format!("{}#lser", d.name), None);
                d.flux = a.states(2);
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
            if d.al != d.a {
                d.hser = m.conductance(d.a, d.al);
            }
            if d.lser > 0.0 {
                let br = d.lbr;
                d.hl = [
                    m.entry(d.al, br),
                    m.entry(d.ai, br),
                    m.entry(br, d.al),
                    m.entry(br, d.ai),
                    m.entry(br, br),
                ];
                if d.grlsh > 0.0 {
                    d.hlsh = m.conductance(d.al, d.ai);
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
        for d in &mut self.devs {
            let v = c.x[d.ai] - c.x[d.b];
            let (q, cv) = d.charge(v);
            d.cop = cv;
            c.st.s[0][d.q] = q;
            let ag0 = c.integrate(d.q);
            if ag0 != 0.0 {
                let geq = ag0 * cv;
                let ceq = c.st.s[0][d.q + 1] - geq * v;
                c.stamp_g(&d.h, geq);
                c.stamp_i(d.ai, d.b, ceq);
            }
            c.stamp_g(&d.h, d.gleak);
            if d.al != d.a {
                c.stamp_g(&d.hser, 1.0 / d.rser);
            }
            if d.lser > 0.0 {
                // V(al) - V(ai) = dflux/dt, flux = Lser i
                let i = c.x[d.lbr];
                c.st.s[0][d.flux] = d.lser * i;
                let ag0 = c.integrate(d.flux);
                c.add(d.hl[0], 1.0);
                c.add(d.hl[1], -1.0);
                c.add(d.hl[2], 1.0);
                c.add(d.hl[3], -1.0);
                c.add(d.hl[4], -ag0 * d.lser);
                let veq = c.st.s[0][d.flux + 1];
                c.rhs[d.lbr] += veq - ag0 * d.lser * i;
                if d.grlsh > 0.0 {
                    c.stamp_g(&d.hlsh, d.grlsh);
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
            c.stamp_c(&d.h, d.cop);
            if d.al != d.a {
                c.stamp_g(&d.hser, 1.0 / d.rser);
            }
            if d.lser > 0.0 {
                c.add_re(d.hl[0], 1.0);
                c.add_re(d.hl[1], -1.0);
                c.add_re(d.hl[2], 1.0);
                c.add_re(d.hl[3], -1.0);
                c.add(d.hl[4], Complex64::new(0.0, -c.omega * d.lser));
                if d.grlsh > 0.0 {
                    c.stamp_g(&d.hlsh, d.grlsh);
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
            if d.al != d.a {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part: "",
                    port: NoisePort::Current(d.a, d.al),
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
            st.s[0][d.q] = d.charge(v).0;
            st.s[0][d.q + 1] = 0.0;
            if d.lser > 0.0 {
                st.s[0][d.flux] = d.lser * x[d.lbr];
                st.s[0][d.flux + 1] = 0.0;
            }
            if d.cpar != 0.0 {
                st.s[0][d.qpar] = d.cpar * (x[d.a] - x[d.b]);
                st.s[0][d.qpar + 1] = 0.0;
            }
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for (k, d) in self.devs.iter().enumerate() {
            dt = dt.min(c.charge_step(d.q));
            if d.lser > 0.0 {
                dt = dt.min(c.charge_step(d.flux));
            }
            if d.cpar != 0.0 {
                dt = dt.min(c.charge_step(d.qpar));
            }
            if !c.p.no_extremum
                && let Some(e) = self.ext.get(k)
            {
                dt = dt.min(extremum_step(c, d.q, d.c, e));
            }
        }
        dt
    }
    fn accept(&mut self, _x: &[f64], st: &States, _time: f64) {
        if self.ext.len() != self.devs.len() {
            // first point of a run: the first swing is measured from here
            self.ext = self
                .devs
                .iter()
                .map(|d| ExtHist {
                    q: st.s[2][d.q],
                    swings: [f64::NAN; 2],
                })
                .collect();
        }
        for (d, e) in self.devs.iter().zip(self.ext.iter_mut()) {
            let (i0, i1) = (st.s[2][d.q + 1], st.s[1][d.q + 1]);
            if i0 * i1 < 0.0 || (i1 == 0.0 && i0 != 0.0) {
                let (q0, q1) = (st.s[2][d.q], st.s[1][d.q]);
                // the extreme one of the two points around the extremum
                let q = if (i0 > 0.0) == (q1 > q0) { q1 } else { q0 };
                e.swings = [(q - e.q).abs(), e.swings[0]];
                e.q = q;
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
    fn eval_outputs(&self, x: &[f64], st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let mut i = st.s[0][d.q + 1] + d.gleak * (x[d.ai] - x[d.b]);
            if d.icbr != 0 {
                i += x[d.icbr];
            }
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
            let vin = x[d.ai] - x[d.b];
            let vab = x[d.a] - x[d.b];
            out.push(vin * (j * d.cop) + vab * (j * d.cpar + d.gpar));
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
    /// Inductance before the temperature factor (already divided by m).
    l0: f64,
    /// Instance polynomial tempcos (`tc1`, `tc2`, ...) and `temp=`
    /// (oracle, coverage/elements/l_tc_temp: L*(1 + tc1 dt + tc2 dt^2)).
    tc: Vec<f64>,
    temp: Option<f64>,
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
    k: f64,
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
    /// `.options thev_induc`: every inductor reports zero flux at the OP
    /// (oracle, coverage/directives/opt_thev_induc, also with Rser given).
    thev: bool,
}

impl InductorGroup {
    pub fn add(&mut self, e: &Element, p: &SimParams) -> Result<(), SimError> {
        let l = param(e, &["l", "value", "inductance"])
            .ok_or_else(|| SimError::Setup(format!("{}: missing inductance", e.name)))?;
        let m = param(e, &["m"]).unwrap_or(1.0);
        let rpar = param(e, &["rpar"]);
        let tc = instance_tcs(e);
        let temp = param(e, &["temp"]);
        let lt = l / m * poly_tc(&tc, temp.unwrap_or(p.temp) - p.tnom);
        self.devs.push(Inductor {
            name: e.name.clone(),
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            l: lt,
            l0: l / m,
            tc,
            temp,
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
                        k,
                        m,
                        hij: 0,
                        hji: 0,
                    });
                }
            }
        }
        for (i, d) in self.devs.iter_mut().enumerate() {
            if d.rser.is_nan() {
                d.rser = if p.thev_induc || in_k[i] { 0.0 } else { 1e-3 };
            }
        }
        self.fluxes = vec![0.0; self.devs.len()];
        self.thev = p.thev_induc;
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
    fn set_temp(&mut self, temp: f64, p: &SimParams) {
        if self.devs.iter().all(|d| d.tc.is_empty()) {
            return;
        }
        for d in &mut self.devs {
            d.l = d.l0 * poly_tc(&d.tc, d.temp.unwrap_or(temp) - p.tnom);
        }
        for c in &mut self.couplings {
            c.m = c.k * (self.devs[c.i].l * self.devs[c.j].l).sqrt();
        }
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
            // LTspice reports zero flux at the OP for Thevenin (Rser=0) inductors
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
