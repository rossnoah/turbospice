//! `@` frequency response analyzer devices (`.fra`).
//!
//! An analyzer is a stimulus source between its `in` and `out` terminals: a
//! voltage source `V(in,out) = s(t)` in gain mode (with `rpar` in parallel,
//! default 1 mOhm), or a current source pushing `s(t)` into `in` in
//! impedance mode (`zm`, `rpar` default 1 TOhm). Outside `.fra` the stimulus
//! is 0 (and `acmag`/`acphase` in `.ac`).
//!
//! The stimulus schedule follows LTspice (oracle runs, re/docs/spec/answers.md
//! "`.fra`"):
//! * frequencies `fstart * 2^(k/oct)` below `fend`, plus `fend`; below
//!   `fcoarse` only whole octaves; `flist` values are added individually;
//! * frequencies are grouped from the lowest: a group holds a base frequency
//!   and the next listed integer multiples of it, `nmax(f)` tones at most;
//!   groups run from the highest base frequency down;
//! * a group lasts `tsettle + N*T_base + 0.08*T_top` (`N` whole base periods,
//!   at least `tavgmin`); the first group also has an amplitude ramp
//!   `sin(pi/2 * t/Tr)` over `Tr = min(T_top/4, tsettle)` at its start;
//! * tones are `a_i sin(w_i (t - o))`; the amplitudes are the peak-to-peak
//!   values `pp(f)` halved, and for several tones scaled so the peak of the
//!   sum (100 samples per period of the highest tone) is the base tone's;
//! * at a group change the new waveform starts at the old one's value, going
//!   the same way (for single tones: continuous phase).

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, ElementKind, FlatCircuit};
use tspice_wave::dataset::{AnalysisKind, Columns, Dataset, Run, VarKind, Variable};

use super::DeviceGroup;
use crate::SimError;
use crate::ctx::{AcCtx, LoadCtx, MatrixAlloc, OutVar, States, UnknownAlloc, dev_display};

use std::f64::consts::PI;

/// One group of simultaneous tones.
#[derive(Debug, Clone, PartialEq)]
pub struct FraSegment {
    pub start: f64,
    pub end: f64,
    /// (frequency, peak amplitude) of each tone, ascending frequency.
    pub tones: Vec<(f64, f64)>,
    /// Peak-to-peak amplitude reported for each tone (`V(stimulus_n)`).
    pub pp: Vec<f64>,
    /// Phase origin: tones are `a sin(w (t - origin))`.
    pub origin: f64,
    /// Amplitude ramp length at the start (first segment only), else 0.
    pub ramp: f64,
    /// Whole base periods analysed at the end of the segment.
    pub periods: f64,
}

impl FraSegment {
    pub fn base(&self) -> f64 {
        self.tones[0].0
    }
    pub fn top(&self) -> f64 {
        self.tones[self.tones.len() - 1].0
    }
    /// Analysis window `[end - N*T_base, end]`.
    pub fn window(&self) -> (f64, f64) {
        (self.end - self.periods / self.base(), self.end)
    }
    fn raw(&self, t: f64) -> f64 {
        let x = t - self.origin;
        self.tones
            .iter()
            .map(|(f, a)| a * (2.0 * PI * f * x).sin())
            .sum()
    }
    fn raw_slope(&self, t: f64) -> f64 {
        let x = t - self.origin;
        self.tones
            .iter()
            .map(|(f, a)| a * 2.0 * PI * f * (2.0 * PI * f * x).cos())
            .sum()
    }
    /// Stimulus value at `t` (inside the segment).
    pub fn value(&self, t: f64) -> f64 {
        let v = self.raw(t);
        if self.ramp > 0.0 && t - self.start < self.ramp {
            let x = ((t - self.start) / self.ramp).max(0.0);
            v * (0.5 * PI * x).sin()
        } else {
            v
        }
    }
}

/// Analyzer parameters (instance line of an `@` device).
#[derive(Debug, Clone, PartialEq)]
pub struct FraParams {
    pub zm: bool,
    pub fstart: f64,
    pub fend: f64,
    pub delay: f64,
    pub oct: f64,
    pub fcoarse: Option<f64>,
    pub flist: Vec<f64>,
    /// `nmax` as (frequency, value) pairs; one pair with f=0 for a constant.
    pub nmax: Vec<(f64, f64)>,
    pub pp0: f64,
    pub pp1: Option<f64>,
    pub f0: Option<f64>,
    pub f1: Option<f64>,
    pub pp: Vec<(f64, f64)>,
    pub tavgmin: f64,
    pub tsettle: f64,
    pub rpar: f64,
    pub enabled: bool,
    pub ac: Complex64,
}

fn list(e: &Element, key: &str) -> Vec<f64> {
    let mut v = Vec::new();
    while let Some(x) = e.params.get(&format!("{key}.{}", v.len())) {
        v.push(*x);
    }
    v
}

fn pairs(v: &[f64]) -> Vec<(f64, f64)> {
    v.as_chunks::<2>().0.iter().map(|c| (c[0], c[1])).collect()
}

impl FraParams {
    pub fn from_element(e: &Element) -> Result<FraParams, SimError> {
        let p = |k: &str| e.params.get(k).copied();
        let zm = e.flags.iter().any(|f| f == "zm");
        let fstart = p("fstart")
            .ok_or_else(|| SimError::Setup(format!("{}: fstart must be specified", e.name)))?;
        let fend = p("fend")
            .ok_or_else(|| SimError::Setup(format!("{}: fend must be specified", e.name)))?;
        if !(fstart > 0.0 && fend >= fstart) {
            return Err(SimError::Setup(format!(
                "{}: need 0 < fstart <= fend",
                e.name
            )));
        }
        let nmax_list = list(e, "nmax");
        let nmax = if nmax_list.len() >= 2 {
            pairs(&nmax_list)
        } else {
            vec![(0.0, p("nmax").or(nmax_list.first().copied()).unwrap_or(1.0))]
        };
        let mut flist = list(e, "flist");
        if flist.is_empty()
            && let Some(f) = p("flist")
        {
            flist.push(f);
        }
        let ac = match (
            p("acmag").or(p("ac1")).or(p("ac")),
            p("acphase").or(p("ac2")),
        ) {
            (Some(m), ph) => Complex64::from_polar(m, ph.unwrap_or(0.0).to_radians()),
            (None, _) => Complex64::new(0.0, 0.0),
        };
        Ok(FraParams {
            zm,
            fstart,
            fend,
            delay: p("delay").unwrap_or(0.0),
            oct: p("oct").filter(|o| *o > 0.0).unwrap_or(4.0),
            fcoarse: p("fcoarse"),
            flist,
            nmax,
            // oracle: the reported stimulus is 1e-3 in both modes
            pp0: p("pp0").or(p("vpp0")).unwrap_or(1e-3),
            pp1: p("pp1").or(p("vpp1")),
            f0: p("f0"),
            f1: p("f1"),
            pp: pairs(&list(e, "pp")),
            tavgmin: p("tavgmin").unwrap_or(0.0),
            tsettle: p("tsettle").unwrap_or(10.0 / fend),
            rpar: p("rpar").unwrap_or(if zm { 1e12 } else { 1e-3 }),
            enabled: p("enabled").is_none_or(|v| v != 0.0),
            ac,
        })
    }

    /// The analysed frequencies, descending (duplicates from `flist` kept).
    pub fn frequencies(&self) -> Vec<f64> {
        let mut v = Vec::new();
        let tol = 1e-9;
        let mut k = 0i32;
        loop {
            let f = self.fstart * 2f64.powf(k as f64 / self.oct);
            if f >= self.fend * (1.0 - tol) {
                break;
            }
            let coarse = self.fcoarse.is_some_and(|fc| f < fc * (1.0 - tol));
            let whole_octave = (k as f64 / self.oct - (k as f64 / self.oct).round()).abs() < 1e-9;
            if !coarse || whole_octave || self.oct <= 1.0 {
                v.push(f);
            }
            k += 1;
            if k > 100_000 {
                break;
            }
        }
        v.push(self.fend);
        v.extend(self.flist.iter().copied().filter(|f| *f > 0.0));
        v.sort_by(|a, b| b.total_cmp(a));
        v
    }

    fn pp_at(&self, f: f64) -> f64 {
        let loglerp = |(fa, va): (f64, f64), (fb, vb): (f64, f64), f: f64| -> f64 {
            if fa <= 0.0 || fb <= 0.0 || va <= 0.0 || vb <= 0.0 || fa == fb {
                return va;
            }
            let x = (f.ln() - fa.ln()) / (fb.ln() - fa.ln());
            (va.ln() + x * (vb.ln() - va.ln())).exp()
        };
        if !self.pp.is_empty() {
            return piecewise(&self.pp, f, &loglerp);
        }
        match (self.pp1, self.f0, self.f1) {
            (Some(pp1), Some(f0), Some(f1)) if f1 > f0 => {
                if f <= f0 {
                    self.pp0
                } else if f >= f1 {
                    pp1
                } else {
                    loglerp((f0, self.pp0), (f1, pp1), f)
                }
            }
            _ => self.pp0,
        }
    }

    fn nmax_at(&self, f: f64) -> usize {
        let v = if self.nmax.len() == 1 {
            self.nmax[0].1
        } else {
            let lin = |(fa, va): (f64, f64), (fb, vb): (f64, f64), f: f64| -> f64 {
                if fa <= 0.0 || fb <= 0.0 || fa == fb {
                    return va;
                }
                va + (f.ln() - fa.ln()) / (fb.ln() - fa.ln()) * (vb - va)
            };
            piecewise(&self.nmax, f, &lin)
        };
        (v + 1e-9).floor().max(1.0) as usize
    }

    /// The stimulus schedule.
    pub fn schedule(&self) -> Vec<FraSegment> {
        // group from the lowest frequency
        let mut asc = self.frequencies();
        asc.reverse();
        let mut used = vec![false; asc.len()];
        let mut groups: Vec<Vec<f64>> = Vec::new();
        for i in 0..asc.len() {
            if used[i] {
                continue;
            }
            used[i] = true;
            let base = asc[i];
            let mut g = vec![base];
            let n = self.nmax_at(base);
            for j in i + 1..asc.len() {
                if g.len() >= n {
                    break;
                }
                let m = asc[j] / base;
                if !used[j] && m > 1.5 && (m - m.round()).abs() < 1e-6 {
                    used[j] = true;
                    g.push(asc[j]);
                }
            }
            groups.push(g);
        }
        groups.sort_by(|a, b| b[0].total_cmp(&a[0]));
        let mut out: Vec<FraSegment> = Vec::new();
        let mut t = self.delay;
        for (k, g) in groups.iter().enumerate() {
            let base = g[0];
            let top = g[g.len() - 1];
            let (tb, tt) = (1.0 / base, 1.0 / top);
            let pp: Vec<f64> = g.iter().map(|f| self.pp_at(*f)).collect();
            let mut amps: Vec<f64> = pp.iter().map(|p| p / 2.0).collect();
            if g.len() > 1 {
                // scale the sum's peak to the base tone's amplitude
                let ns = ((100.0 * top / base).round() as usize).max(16);
                let mut peak = 0.0f64;
                for s in 0..=ns {
                    let x = s as f64 / ns as f64;
                    let v: f64 = g
                        .iter()
                        .zip(&amps)
                        .map(|(f, a)| a * (2.0 * PI * (f / base) * x).sin())
                        .sum();
                    peak = peak.max(v.abs());
                }
                if peak > 0.0 {
                    let sc = amps[0] / peak;
                    amps.iter_mut().for_each(|a| *a *= sc);
                }
            }
            let ramp = if k == 0 {
                (tt / 4.0).min(self.tsettle)
            } else {
                0.0
            };
            let periods = if self.tavgmin > tb {
                (self.tavgmin / tb - 1e-9).ceil()
            } else {
                1.0
            };
            let dur = ramp + self.tsettle + periods * tb + 0.08 * tt;
            let mut seg = FraSegment {
                start: t,
                end: t + dur,
                tones: g.iter().copied().zip(amps.iter().copied()).collect(),
                pp: amps.iter().map(|a| 2.0 * a).collect(),
                origin: t,
                ramp,
                periods,
            };
            if let Some(prev) = out.last() {
                seg.origin = t - continuation(prev, &seg, t);
            }
            out.push(seg);
            t += dur;
        }
        out
    }
}

/// Piecewise interpolation over (frequency, value) pairs, constant outside.
fn piecewise(p: &[(f64, f64)], f: f64, interp: &dyn Fn((f64, f64), (f64, f64), f64) -> f64) -> f64 {
    if p.is_empty() {
        return 0.0;
    }
    if f <= p[0].0 {
        return p[0].1;
    }
    for w in p.windows(2) {
        if f <= w[1].0 {
            return interp(w[0], w[1], f);
        }
    }
    p[p.len() - 1].1
}

/// Time `tau` into the new segment's waveform at which it continues the old
/// one at `t`: the first `tau >= 0` where it has the old value with a slope
/// of the same sign.
fn continuation(prev: &FraSegment, next: &FraSegment, t: f64) -> f64 {
    let v = prev.value(t);
    let up = prev.raw_slope(t) >= 0.0;
    let tb = 1.0 / next.base();
    let probe = |tau: f64| -> f64 { next.raw(next.origin + tau) - v };
    let n = 20_000;
    let mut best = (f64::INFINITY, 0.0);
    let mut prev_d = probe(0.0);
    for i in 1..=n {
        let tau = tb * i as f64 / n as f64;
        let d = probe(tau);
        let slope_up = next.raw_slope(next.origin + tau) >= 0.0;
        if (prev_d <= 0.0) != (d <= 0.0) && slope_up == up {
            // refine by bisection
            let (mut a, mut b) = (tb * (i - 1) as f64 / n as f64, tau);
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                if (probe(a) <= 0.0) != (probe(m) <= 0.0) {
                    b = m;
                } else {
                    a = m;
                }
            }
            return 0.5 * (a + b);
        }
        if d.abs() < best.0 {
            best = (d.abs(), tau);
        }
        prev_d = d;
    }
    if probe(0.0).abs() <= best.0 {
        0.0
    } else {
        best.1
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Fra {
    name: String,
    a: usize,
    b: usize,
    p: FraParams,
    sched: Vec<FraSegment>,
    br: usize,
    hkcl: [usize; 4],
    hpar: [usize; 4],
    last: f64,
}

impl Fra {
    fn stimulus(&self, t: f64) -> f64 {
        if !self.p.enabled {
            return 0.0;
        }
        let Some(first) = self.sched.first() else {
            return 0.0;
        };
        if t < first.start {
            return 0.0;
        }
        // a group's end point still belongs to it
        let i = self.sched.partition_point(|s| s.end < t);
        match self.sched.get(i) {
            Some(s) => s.value(t),
            // a finished analyzer drops its stimulus (oracle)
            None => 0.0,
        }
    }
}

/// All `@` analyzers of a circuit.
#[derive(Debug, Default)]
pub struct FraGroup {
    pub(crate) devs: Vec<Fra>,
    /// Stimulus is applied (a `.fra` analysis runs).
    pub active: bool,
}

impl FraGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        let p = FraParams::from_element(e)?;
        let sched = p.schedule();
        self.devs.push(Fra {
            name: e.name.clone(),
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            p,
            sched,
            br: 0,
            hkcl: [0; 4],
            hpar: [0; 4],
            last: 0.0,
        });
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.devs.is_empty()
    }
}

impl DeviceGroup for FraGroup {
    fn kind(&self) -> &'static str {
        "@"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if !d.p.zm {
                d.br = a.branch(format!("I({})", dev_display(&d.name)), Some(&d.name));
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if !d.p.zm {
                d.hkcl = [
                    m.entry(d.a, d.br),
                    m.entry(d.b, d.br),
                    m.entry(d.br, d.a),
                    m.entry(d.br, d.b),
                ];
            }
            d.hpar = m.conductance(d.a, d.b);
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        let active = self.active;
        for d in &mut self.devs {
            let s = if active && c.is_tran() {
                d.stimulus(c.time)
            } else {
                0.0
            };
            if d.p.rpar > 0.0 {
                c.stamp_g(&d.hpar, 1.0 / d.p.rpar);
            }
            if d.p.zm {
                // current s(t) pushed into `in`
                c.stamp_i(d.b, d.a, s);
                d.last = s;
            } else {
                c.add(d.hkcl[0], 1.0);
                c.add(d.hkcl[1], -1.0);
                c.add(d.hkcl[2], 1.0);
                c.add(d.hkcl[3], -1.0);
                c.rhs[d.br] += s;
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            if d.p.rpar > 0.0 {
                c.stamp_g(&d.hpar, 1.0 / d.p.rpar);
            }
            if d.p.zm {
                c.rhs[d.b] -= d.p.ac;
                c.rhs[d.a] += d.p.ac;
            } else {
                c.add_re(d.hkcl[0], 1.0);
                c.add_re(d.hkcl[1], -1.0);
                c.add_re(d.hkcl[2], 1.0);
                c.add_re(d.hkcl[3], -1.0);
                c.rhs[d.br] += d.p.ac;
            }
        }
    }
    fn next_breakpoint(&self, t: f64) -> f64 {
        // every group change restarts the integration
        if !self.active {
            return f64::INFINITY;
        }
        let tiny = 1e-15f64.max(t.abs() * 1e-12);
        self.devs
            .iter()
            .filter(|d| d.p.enabled)
            .flat_map(|d| d.sched.iter().flat_map(|s| [s.start, s.end]))
            .filter(|&b| b > t + tiny)
            .fold(f64::INFINITY, f64::min)
    }
    fn max_step_at(&self, t: f64) -> f64 {
        // LTspice resolves each tone with 100 steps per period (oracle)
        if !self.active {
            return f64::INFINITY;
        }
        let mut h = f64::INFINITY;
        for d in self.devs.iter().filter(|d| d.p.enabled) {
            if let Some(first) = d.sched.first()
                && t + 1e-15 >= first.start
            {
                let i = d.sched.partition_point(|s| s.end <= t);
                if let Some(s) = d.sched.get(i) {
                    h = h.min(0.01 / s.top());
                }
            }
        }
        h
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
            let ipar = if d.p.rpar > 0.0 {
                (x[d.a] - x[d.b]) / d.p.rpar
            } else {
                0.0
            };
            out.push(if d.p.zm { -d.last } else { x[d.br] } + ipar);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let ipar = if d.p.rpar > 0.0 {
                (x[d.a] - x[d.b]) / d.p.rpar
            } else {
                Complex64::new(0.0, 0.0)
            };
            out.push(if d.p.zm { -d.p.ac } else { x[d.br] } + ipar);
        }
    }
}

/// One `@` analyzer of a circuit, with its node names.
#[derive(Debug, Clone)]
pub struct Analyzer {
    /// Display name (`@1`).
    pub name: String,
    pub params: FraParams,
    pub schedule: Vec<FraSegment>,
    /// `in`, `out`, reference (`refnode`, else ground) node names.
    pub nodes: [String; 3],
    /// `intnode`: name and node name.
    pub intnode: Option<String>,
}

impl Analyzer {
    /// Result-name suffix: the instance name without `@`.
    pub fn suffix(&self) -> &str {
        self.name.strip_prefix('@').unwrap_or(&self.name)
    }
}

fn display(ckt: &FlatCircuit, e: &Element) -> String {
    ckt.display_names
        .get(&e.name)
        .cloned()
        .unwrap_or_else(|| e.name.clone())
}

/// The `@` analyzers of a circuit, in netlist order.
pub fn analyzers(ckt: &FlatCircuit) -> Result<Vec<Analyzer>, SimError> {
    let node = |n: u32| ckt.nodes.get(n as usize).cloned().unwrap_or_default();
    let mut out = Vec::new();
    for e in ckt.elements.iter().filter(|e| e.kind == ElementKind::Fra) {
        let params = FraParams::from_element(e)?;
        let schedule = params.schedule();
        let reference = e.nodes.get(2).map_or("0".to_string(), |&n| node(n));
        let intnode = e
            .flags
            .iter()
            .any(|f| f == "intnode")
            .then(|| e.nodes.get(3).map(|&n| node(n)))
            .flatten();
        out.push(Analyzer {
            name: display(ckt, e),
            params,
            schedule,
            nodes: [node(e.nodes[0]), node(e.nodes[1]), reference],
            intnode,
        });
    }
    Ok(out)
}

/// The `.fra_<name>.raw` results of one analyzer.
#[derive(Debug, Clone)]
pub struct FraOutput {
    /// File-name suffix (`1` for `@1`, written as `<base>.fra_1.raw`).
    pub suffix: String,
    pub dataset: Dataset,
}

/// Fourier coefficient `2/L * integral y(t) e^{-jwt} dt` over `[a, b]` of the
/// piecewise-linear waveform through the samples (exact for each segment).
fn phasor(t: &[f64], y: &[f64], f: f64, a: f64, b: f64) -> Complex64 {
    let w = 2.0 * PI * f;
    let jw = Complex64::new(0.0, -w);
    let mut s = Complex64::new(0.0, 0.0);
    let k0 = t.partition_point(|&x| x <= a).saturating_sub(1);
    let at = |k: usize, x: f64| y[k] + (y[k + 1] - y[k]) * (x - t[k]) / (t[k + 1] - t[k]);
    let mut k = k0;
    while k + 1 < t.len() && t[k] < b {
        let (t0, t1) = (t[k].max(a), t[k + 1].min(b));
        if t1 > t0 && t[k + 1] > t[k] {
            let (y0, y1, h) = (at(k, t0), at(k, t1), t1 - t0);
            let e0 = (jw * t0).exp();
            let e1 = (jw * t1).exp();
            let i0 = (e1 - e0) / jw;
            let i1 = h * e1 / jw - (e1 - e0) / (jw * jw);
            s += y0 * i0 + (y1 - y0) / h * i1;
        }
        k += 1;
    }
    s * 2.0 / (b - a)
}

/// Mean of the piecewise-linear waveform over `[a, b]`.
fn mean(t: &[f64], y: &[f64], a: f64, b: f64) -> f64 {
    let mut s = 0.0;
    let at = |k: usize, x: f64| y[k] + (y[k + 1] - y[k]) * (x - t[k]) / (t[k + 1] - t[k]);
    for k in t.partition_point(|&x| x <= a).saturating_sub(1)..t.len().saturating_sub(1) {
        if t[k] >= b {
            break;
        }
        let (t0, t1) = (t[k].max(a), t[k + 1].min(b));
        if t1 > t0 {
            s += 0.5 * (at(k, t0) + at(k, t1)) * (t1 - t0);
        }
    }
    s / (b - a)
}

/// Engineering format for the margin report (`3.519 kHz`).
fn freq_text(f: f64) -> String {
    if !f.is_finite() {
        return "inf Megahertz".into();
    }
    if f >= 1e6 {
        format!("{:.3} MHz", f / 1e6)
    } else if f >= 1e3 {
        format!("{:.3} kHz", f / 1e3)
    } else {
        format!("{f:.3} Hz")
    }
}

/// Loop-gain margins: `(phase margin in degrees, crossover frequency)` and
/// `(gain margin in dB, frequency where the phase crosses 0)`, each
/// interpolated linearly in log frequency (ascending frequencies); infinite
/// when not found. LTspice also stores them in the `.db` as
/// `PhaseMargin_<n>` / `GainMargin_<n>` (value, `AT`).
pub fn margin_values(f: &[f64], g: &[Complex64]) -> ((f64, f64), Option<(f64, f64)>) {
    let db: Vec<f64> = g.iter().map(|z| 20.0 * z.norm().log10()).collect();
    let ph: Vec<f64> = g.iter().map(|z| z.arg().to_degrees()).collect();
    let lerp = |i: usize, x: f64| (f[i].ln() + x * (f[i + 1].ln() - f[i].ln())).exp();
    let mut cross = None;
    for i in 0..f.len().saturating_sub(1) {
        if (db[i] > 0.0) != (db[i + 1] > 0.0) && f[i] > 0.0 && f[i + 1] > 0.0 {
            let x = db[i] / (db[i] - db[i + 1]);
            let mut dp = ph[i + 1] - ph[i];
            if dp > 180.0 {
                dp -= 360.0;
            } else if dp < -180.0 {
                dp += 360.0;
            }
            cross = Some((ph[i] + x * dp, lerp(i, x)));
            break;
        }
    }
    let mut gm = None;
    for i in 0..f.len().saturating_sub(1) {
        let (p0, p1) = (ph[i], ph[i + 1]);
        if (p0 > 0.0) != (p1 > 0.0) && (p0 - p1).abs() < 180.0 && f[i] > 0.0 && f[i + 1] > 0.0 {
            let x = p0 / (p0 - p1);
            gm = Some((-(db[i] + x * (db[i + 1] - db[i])), lerp(i, x)));
            break;
        }
    }
    (cross.unwrap_or((f64::INFINITY, f64::INFINITY)), gm)
}

/// The margin report line of the `.log`.
fn margins(name: &str, f: &[f64], g: &[Complex64]) -> String {
    let ((pm, fc), gm) = margin_values(f, g);
    let pm = if pm.is_finite() {
        format!("{pm:.1}")
    } else {
        "inf".into()
    };
    let gm = match gm {
        Some((m, fg)) => format!("Gain Margin = {m:.1} dB at {}", freq_text(fg)),
        None => "Gain Margin not found (phase does not cross 0 degrees).".into(),
    };
    format!(
        "FRA Instance {name}: F(0dB) = {}, Phase Margin = {pm} degrees, {gm}",
        freq_text(fc)
    )
}

/// Evaluate the `.fra` results from the transient dataset: one complex
/// dataset per analyzer (`gain_<n>`/`impedance_<n>`, the stimulus, the
/// `intnode` gain and the `&` probes) plus the log lines LTspice prints
/// after the run (skipped frequencies, crossover and margins).
///
/// Each tone is measured over the analysis window of its group (the last
/// whole base periods; the first group's window starts right after
/// `tsettle`, as LTspice's results show) by a Fourier integral of the
/// piecewise-linear waveforms.
pub fn results(ckt: &FlatCircuit, ds: &Dataset) -> Result<(Vec<FraOutput>, Vec<String>), SimError> {
    let an = analyzers(ckt)?;
    let node = |n: u32| ckt.nodes.get(n as usize).cloned().unwrap_or_default();
    let probes: Vec<(String, [String; 4])> = ckt
        .elements
        .iter()
        .filter(|e| e.kind == ElementKind::FraProbe && e.nodes.len() >= 4)
        .map(|e| {
            let n = display(ckt, e);
            (
                n.strip_prefix('&').unwrap_or(&n).to_string(),
                [
                    node(e.nodes[0]),
                    node(e.nodes[1]),
                    node(e.nodes[2]),
                    node(e.nodes[3]),
                ],
            )
        })
        .collect();
    let suffixes: Vec<String> = an.iter().map(|a| a.suffix().to_ascii_lowercase()).collect();
    let mut outs = Vec::new();
    let mut log = Vec::new();
    for a in an.iter().filter(|a| a.params.enabled) {
        let sfx = a.suffix().to_string();
        // probes named like this analyzer, else unmatched probes
        let mine: Vec<&(String, [String; 4])> = probes
            .iter()
            .filter(|(p, _)| {
                p.eq_ignore_ascii_case(&sfx) || !suffixes.contains(&p.to_ascii_lowercase())
            })
            .collect();
        let mut vars = vec![Variable {
            name: "frequency".into(),
            kind: VarKind::Frequency,
        }];
        if a.params.zm {
            vars.push(Variable {
                name: format!("impedance_{sfx}"),
                kind: VarKind::Impedance,
            });
            vars.push(Variable {
                name: format!("I(stimulus_{sfx})"),
                kind: VarKind::Current,
            });
        } else {
            vars.push(Variable {
                name: format!("gain_{sfx}"),
                kind: VarKind::Gain,
            });
            vars.push(Variable {
                name: format!("V(stimulus_{sfx})"),
                kind: VarKind::Voltage,
            });
        }
        if let Some(n) = &a.intnode {
            vars.push(Variable {
                name: format!("gain_{sfx}_{n}"),
                kind: VarKind::Gain,
            });
        }
        for (p, _) in &mine {
            vars.push(Variable {
                name: format!("probe_{p}"),
                kind: VarKind::Gain,
            });
        }
        let mut runs = Vec::new();
        let mut last_gain = (Vec::new(), Vec::new());
        for run in &ds.runs {
            let t = run.axis();
            let tend = t.last().copied().unwrap_or(0.0);
            let volt = |n: &str| -> Option<Vec<f64>> {
                if n == "0" {
                    return Some(vec![0.0; t.len()]);
                }
                ds.var_index(&format!("V({n})"))
                    .map(|i| run.columns.real(i))
            };
            let diff = |p: &str, n: &str| -> Result<Vec<f64>, SimError> {
                let (Some(x), Some(y)) = (volt(p), volt(n)) else {
                    return Err(SimError::Setup(format!(
                        "{}: node voltages V({p}), V({n}) are not saved",
                        a.name
                    )));
                };
                Ok(x.iter().zip(&y).map(|(a, b)| a - b).collect())
            };
            let vin = diff(&a.nodes[0], &a.nodes[2])?;
            let vout = diff(&a.nodes[1], &a.nodes[2])?;
            let vint = match &a.intnode {
                Some(n) => Some(diff(n, &a.nodes[2])?),
                None => None,
            };
            let pv: Vec<(Vec<f64>, Vec<f64>)> = mine
                .iter()
                .map(|(_, n)| Ok((diff(&n[0], &n[1])?, diff(&n[2], &n[3])?)))
                .collect::<Result<_, SimError>>()?;
            // (frequency, columns) per analysed tone
            let mut rows: Vec<(f64, Vec<Complex64>)> = Vec::new();
            for (k, seg) in a.schedule.iter().enumerate() {
                let (mut w0, w1) = seg.window();
                if k == 0 {
                    w0 = seg.start + a.params.tsettle;
                }
                // The first group's window (after tsettle, not a whole number
                // of periods) is measured without its mean, so a DC level
                // does not leak into the tone.
                let first = k == 0;
                for (i, &(f, _)) in seg.tones.iter().enumerate() {
                    if w1 > tend * (1.0 + 1e-12) {
                        log.push(format!(
                            "FRA Instance {}: Insufficient number of time points for {} Hz; skipping analysis of this frequency.",
                            a.name,
                            tspice_wave::cfmt::g(f, 6)
                        ));
                        continue;
                    }
                    let one = phasor(&t, &vec![1.0; t.len()], f, w0, w1);
                    let ph = |y: &[f64]| -> Complex64 {
                        let p = phasor(&t, y, f, w0, w1);
                        if first {
                            p - mean(&t, y, w0, w1) * one
                        } else {
                            p
                        }
                    };
                    let pin = ph(&vin);
                    let pout = ph(&vout);
                    let pp = Complex64::new(seg.pp[i], 0.0);
                    let mut row = Vec::new();
                    if a.params.zm {
                        // the stimulus current is known: s(t) into `in`
                        let amp = seg.tones[i].1;
                        let s = phasor_ideal(seg, i, w0, w1, amp);
                        row.push(pin / s);
                    } else {
                        row.push(pin / pout);
                    }
                    row.push(pp);
                    if let Some(v) = &vint {
                        row.push(ph(v) / pout);
                    }
                    for (num, den) in &pv {
                        row.push(ph(num) / ph(den));
                    }
                    rows.push((f, row));
                }
            }
            rows.sort_by(|x, y| x.0.total_cmp(&y.0));
            let mut cols = vec![Vec::with_capacity(rows.len()); vars.len()];
            for (f, row) in &rows {
                cols[0].push(Complex64::new(*f, 0.0));
                for (j, z) in row.iter().enumerate() {
                    cols[j + 1].push(*z);
                }
            }
            last_gain = (
                rows.iter().map(|r| r.0).collect(),
                rows.iter().map(|r| r.1[0]).collect(),
            );
            runs.push(Run {
                params: run.params.clone(),
                columns: Columns::Complex(cols),
                digital: Vec::new(),
            });
        }
        // LTspice reports margins only for analyzers without probes
        if !a.params.zm && mine.is_empty() {
            log.push(margins(&a.name, &last_gain.0, &last_gain.1));
        }
        outs.push(FraOutput {
            suffix: sfx,
            dataset: Dataset {
                title: ds.title.clone(),
                analysis: AnalysisKind::Ac,
                variables: vars,
                runs,
                meta: vec![
                    ("Plotname".into(), "Frequency Response Analysis".into()),
                    ("Flags".into(), "log".into()),
                ],
            },
        });
    }
    Ok((outs, log))
}

/// Phasor of tone `i` of a group's nominal stimulus over `[a, b]`.
fn phasor_ideal(seg: &FraSegment, i: usize, a: f64, b: f64, amp: f64) -> Complex64 {
    let (f, _) = seg.tones[i];
    let n = 4000;
    let ts: Vec<f64> = (0..=n).map(|k| a + (b - a) * k as f64 / n as f64).collect();
    let ys: Vec<f64> = ts
        .iter()
        .map(|&t| amp * (2.0 * PI * f * (t - seg.origin)).sin())
        .collect();
    phasor(&ts, &ys, f, a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(fstart: f64, fend: f64, oct: f64, tsettle: f64) -> FraParams {
        FraParams {
            zm: false,
            fstart,
            fend,
            delay: 0.0,
            oct,
            fcoarse: None,
            flist: vec![],
            nmax: vec![(0.0, 1.0)],
            pp0: 1e-3,
            pp1: None,
            f0: None,
            f1: None,
            pp: vec![],
            tavgmin: 0.0,
            tsettle,
            rpar: 1e-3,
            enabled: true,
            ac: Complex64::new(0.0, 0.0),
        }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * b.abs().max(1e-12)
    }

    #[test]
    fn schedule_times_match_oracle() {
        // f2: fstart=1k fend=8k oct=1 tsettle=100u
        let s = params(1e3, 8e3, 1.0, 100e-6).schedule();
        let ends: Vec<f64> = s.iter().map(|x| x.end).collect();
        for (a, b) in ends
            .iter()
            .zip([266.25e-6, 636.25e-6, 1276.25e-6, 2456.25e-6])
        {
            assert!(close(*a, b), "{ends:?}");
        }
        // f5: oct=4, 2k first: ramp limited by tsettle
        let s = params(1e3, 2e3, 4.0, 100e-6).schedule();
        assert!(close(s[0].end, 740e-6));
        assert!(close(s[1].tones[0].0, 1681.792830507429));
        // f3: tavgmin=3m
        let mut p = params(1e3, 8e3, 1.0, 100e-6);
        p.tavgmin = 3e-3;
        let s = p.schedule();
        assert!(close(s[0].end, 3141.25e-6) && close(s[1].end, 6261.25e-6));
        // f6: nmax=3 groups [8000] then [1000, 2000, 4000]
        let mut p = params(1e3, 8e3, 1.0, 100e-6);
        p.nmax = vec![(0.0, 3.0)];
        let s = p.schedule();
        assert_eq!(s.len(), 2);
        assert_eq!(
            s[1].tones.iter().map(|t| t.0).collect::<Vec<_>>(),
            [1e3, 2e3, 4e3]
        );
        assert!(close(s[1].end, 1386.25e-6));
        assert!((s[1].pp[0] - 4.479268516570517e-04).abs() < 1e-9);
        // delay
        let mut p = params(1e3, 8e3, 1.0, 100e-6);
        p.delay = 1e-3;
        assert!(close(p.schedule()[0].end, 1266.25e-6));
    }

    #[test]
    fn frequency_lists() {
        let p = params(1500.0, 8e3, 1.0, 1e-4);
        assert_eq!(p.frequencies(), vec![8000.0, 6000.0, 3000.0, 1500.0]);
        let mut p = params(1e3, 16e3, 2.0, 1e-4);
        p.fcoarse = Some(4e3);
        let f = p.frequencies();
        assert_eq!(f.len(), 7);
        assert!(close(f[1], 11_313.708_498_984_76) && f[5] == 2000.0 && f[6] == 1000.0);
        let mut p = params(1e3, 8e3, 4.0, 1e-4);
        p.flist = vec![1e3, 3e3, 5e3];
        let f = p.frequencies();
        assert_eq!(f.len(), 16);
        assert_eq!(f[f.len() - 2], 1000.0);
    }

    #[test]
    fn stimulus_is_continuous_across_groups() {
        let s = params(1e3, 8e3, 1.0, 100e-6).schedule();
        for w in s.windows(2) {
            let t = w[1].start;
            assert!((w[0].value(t) - w[1].value(t)).abs() < 1e-12);
        }
        // the first group ramps in as sin^2 over a quarter period
        let s0 = &s[0];
        let t = 5e-6;
        let want = 5e-4 * (2.0 * PI * 8e3 * t).sin().powi(2);
        assert!((s0.value(t) - want).abs() < 1e-12);
    }
}
