//! Uniform distributed RC line `U n1 n2 ncom model L=<len> [N=<lumps>]`
//! (Gertzberg 1974 lumped expansion as in Berkeley SPICE3's URC model,
//! re/docs/spec/models.md §10; geometry confirmed on LTspice, which lists
//! the expanded parts as `U1#rlo1`, `U1#chi2`, ...).
//!
//! The line is a ladder of `N` lumps built from both ends towards the
//! middle; lump `i` (from 1) has resistance `r1 K^(i-1)` and capacitance
//! `c1 K^(i-1)` on each side, the last lump sharing its middle node:
//!
//! ```text
//! r1 = R (K-1) / (2 (K^N - 1))      c1 = C (K-1) / (K^(N-1) (K+1) - 2)
//! N  = max(3, int(ln(wn ((K-1)/K)^2) / ln K)),  wn = 2 pi Fmax R C (N = 3 if wn < 35)
//! ```
//!
//! with `R = Rperl L`, `C = Cperl L`. Model defaults: K = 1.5, Fmax = 1G,
//! Rperl = 1k, Cperl = 1p.
//!
//! With `Isperl != 0` each capacitor is replaced by a junction diode
//! `U1#dlo<i>`/`U1#dhi<i>` from the line node (anode) to Ncom (cathode),
//! area `K^(i-1)`, with model `IS = i1`, `CJO = c1`, `RS = N Rsperl L`, where
//! `i1` scales `Isperl L` like `c1` scales `C` (oracle, re/docs/spec/answers.md).

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, Model};
use tspice_wave::dataset::VarKind;

use super::diode::DiodeGroup;
use super::{DeviceGroup, mp, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoiseSrc, OutVar, SimParams, States, TruncCtx,
    UnknownAlloc, dev_display,
};

/// Part of an expanded line; node indices refer to `Urc::nodes`
/// (0 = n1, 1 = n2, 2 = ncom, 3.. internal).
#[derive(Debug, Clone)]
struct Part {
    name: String,
    a: usize,
    b: usize,
    /// Resistance (`cap == false`) or capacitance.
    value: f64,
    cap: bool,
    h: [usize; 4],
    st: usize,
}

#[derive(Debug, Clone)]
struct Urc {
    name: String,
    /// External nodes, then internal nodes (filled in `alloc_unknowns`).
    nodes: Vec<usize>,
    n_internal: usize,
    parts: Vec<Part>,
    /// Junction capacitances (`Isperl != 0`), on local node indices until
    /// `alloc_unknowns`.
    diodes: Option<DiodeGroup>,
}

#[derive(Debug, Default)]
pub struct UrcGroup {
    devs: Vec<Urc>,
}

/// Number of lumps and the first lump's R and C.
pub fn lumps(r0: f64, c0: f64, k: f64, fmax: f64, n: Option<usize>) -> (usize, f64, f64) {
    let n = n.unwrap_or_else(|| {
        let wnorm = fmax * r0 * c0 * 2.0 * std::f64::consts::PI;
        if wnorm < 35.0 {
            3
        } else {
            let x = (wnorm * ((k - 1.0) / k).powi(2)).ln() / k.ln();
            x.max(3.0) as usize
        }
    });
    let nf = n as i32;
    let r1 = r0 * (k - 1.0) / (2.0 * k.powi(nf) - 2.0);
    let c1 = c0 * (k - 1.0) / (k.powi(nf - 1) * (k + 1.0) - 2.0);
    (n, r1, c1)
}

impl UrcGroup {
    pub fn add(&mut self, e: &Element, m: Option<&Model>, p: &SimParams) -> Result<(), SimError> {
        if e.nodes.len() < 3 {
            return Err(SimError::Setup(format!("{}: expected 3 nodes", e.name)));
        }
        let len = param(e, &["l", "len", "length"])
            .filter(|l| *l > 0.0)
            .ok_or_else(|| {
                // LTspice's message
                SimError::Setup(format!(
                    "URC instance {}: Length must be positive definite.",
                    dev_display(&e.name)
                ))
            })?;
        let isperl = mp(m, "isperl", 0.0);
        let k = mp(m, "k", 1.5);
        if k <= 1.0 {
            return Err(SimError::Setup(format!("{}: URC K must be > 1", e.name)));
        }
        let r0 = len * mp(m, "rperl", 1e3);
        let c0 = len * mp(m, "cperl", 1e-12);
        let given = param(e, &["n", "lumps"]).map(|v| (v as usize).max(1));
        let (n, r1, c1) = lumps(r0, c0, k, mp(m, "fmax", 1e9), given);
        // c1 = cscale * C (lumps)
        let cscale = (k - 1.0) / (k.powi(n as i32 - 1) * (k + 1.0) - 2.0);
        let mut diodes = (isperl != 0.0).then(DiodeGroup::default);
        let dmodel = Model {
            name: format!("{}#dmodel", e.name),
            kind: "d".into(),
            params: [
                ("is".to_string(), cscale * isperl * len),
                ("cjo".to_string(), c1),
                ("rs".to_string(), n as f64 * mp(m, "rsperl", 0.0) * len),
            ]
            .into_iter()
            .collect(),
            text: Default::default(),
        };
        // node numbering: 0 = n1, 1 = n2, 2 = ncom, internal from 3
        let mut parts = Vec::new();
        let mut next = 3usize;
        let mut lowl = 0usize;
        let mut hir = 1usize;
        let mut prop = 1.0;
        let dn = |s: &str, i: usize| format!("{}#{s}{i}", e.name);
        for i in 1..=n {
            let hil = next;
            next += 1;
            let lowr = if i == n {
                hil
            } else {
                next += 1;
                next - 1
            };
            let (r, c) = (prop * r1, prop * c1);
            let mut push = |name: String, a: usize, b: usize, value: f64, cap: bool| {
                parts.push(Part {
                    name,
                    a,
                    b,
                    value,
                    cap,
                    h: [0; 4],
                    st: 0,
                })
            };
            push(dn("rlo", i), lowl, lowr, r, false);
            push(dn("rhi", i), hil, hir, r, false);
            if let Some(dg) = diodes.as_mut() {
                let mut add = |name: String, a: usize| {
                    let de = Element {
                        name,
                        kind: tspice_netlist::circuit::ElementKind::Diode,
                        nodes: vec![a as u32, 2],
                        model: None,
                        params: [("area".to_string(), prop)].into_iter().collect(),
                        exprs: Default::default(),
                        flags: Vec::new(),
                        source: None,
                        ac: None,
                        control: None,
                        extra: Vec::new(),
                    };
                    dg.add(&de, Some(&dmodel), p)
                };
                add(dn("dlo", i), lowr)?;
                if i != n {
                    add(dn("dhi", i), hil)?;
                }
            } else {
                push(dn("clo", i), lowr, 2, c, true);
                if i != n {
                    push(dn("chi", i), hil, 2, c, true);
                }
            }
            prop *= k;
            lowl = lowr;
            hir = hil;
        }
        self.devs.push(Urc {
            name: e.name.clone(),
            nodes: vec![
                e.nodes[0] as usize,
                e.nodes[1] as usize,
                e.nodes[2] as usize,
            ],
            n_internal: next - 3,
            parts,
            diodes,
        });
        Ok(())
    }
}

impl DeviceGroup for UrcGroup {
    fn kind(&self) -> &'static str {
        "U"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            for i in 0..d.n_internal {
                let n = a.internal_node(format!("{}#n{}", d.name, i + 1));
                d.nodes.push(n);
            }
            for p in &mut d.parts {
                if p.cap {
                    p.st = a.states(2);
                }
            }
            if let Some(dg) = d.diodes.as_mut() {
                let nodes = &d.nodes;
                dg.remap_nodes(|i| nodes[i]);
                dg.alloc_unknowns(a)?;
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            for p in &mut d.parts {
                p.h = m.conductance(d.nodes[p.a], d.nodes[p.b]);
            }
            if let Some(dg) = d.diodes.as_mut() {
                dg.alloc_matrix(m)?;
            }
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &mut self.devs {
            if let Some(dg) = d.diodes.as_mut() {
                dg.load(c);
            }
            for p in &d.parts {
                let (a, b) = (d.nodes[p.a], d.nodes[p.b]);
                if !p.cap {
                    c.stamp_g(&p.h, 1.0 / p.value);
                    continue;
                }
                let v = c.x[a] - c.x[b];
                c.st.s[0][p.st] = p.value * v;
                let ag0 = c.integrate(p.st);
                if ag0 != 0.0 {
                    let geq = ag0 * p.value;
                    let ieq = c.st.s[0][p.st + 1] - geq * v;
                    c.stamp_g(&p.h, geq);
                    c.stamp_i(a, b, ieq);
                }
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &mut self.devs {
            if let Some(dg) = d.diodes.as_mut() {
                dg.load_ac(c);
            }
            for p in &d.parts {
                if p.cap {
                    c.stamp_c(&p.h, p.value);
                } else {
                    c.stamp_g(&p.h, 1.0 / p.value);
                }
            }
        }
    }
    fn init_uic(&mut self, x: &[f64], st: &mut States) {
        for d in &mut self.devs {
            if let Some(dg) = d.diodes.as_mut() {
                dg.init_uic(x, st);
            }
            for p in d.parts.iter().filter(|p| p.cap) {
                st.s[0][p.st] = p.value * (x[d.nodes[p.a]] - x[d.nodes[p.b]]);
                st.s[0][p.st + 1] = 0.0;
            }
        }
    }
    fn trunc(&self, c: &TruncCtx, x: &[f64], xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            if let Some(dg) = &d.diodes {
                dt = dt.min(dg.trunc(c, x, xp));
            }
            for p in d.parts.iter().filter(|p| p.cap) {
                dt = dt.min(c.charge_step(p.st));
            }
        }
        dt
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            for p in &d.parts {
                out.push(OutVar {
                    name: format!("I({})", dev_display(&p.name)),
                    kind: VarKind::DeviceCurrent,
                });
            }
            if let Some(dg) = &d.diodes {
                dg.outputs(out);
            }
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        for d in &self.devs {
            if let Some(dg) = &d.diodes {
                dg.noise(c, out);
            }
        }
    }
    fn accept(&mut self, x: &[f64], st: &States, time: f64) {
        for d in &mut self.devs {
            if let Some(dg) = d.diodes.as_mut() {
                dg.accept(x, st, time);
            }
        }
    }
    fn take_event(&mut self) -> bool {
        let mut ev = false;
        for d in &mut self.devs {
            if let Some(dg) = d.diodes.as_mut() {
                ev |= dg.take_event();
            }
        }
        ev
    }
    fn set_temp(&mut self, temp: f64, p: &SimParams) {
        for d in &mut self.devs {
            if let Some(dg) = d.diodes.as_mut() {
                dg.set_temp(temp, p);
            }
        }
    }
    fn eval_outputs(&self, x: &[f64], st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            for p in &d.parts {
                out.push(if p.cap {
                    st.s[0][p.st + 1]
                } else {
                    (x[d.nodes[p.a]] - x[d.nodes[p.b]]) / p.value
                });
            }
            if let Some(dg) = &d.diodes {
                dg.eval_outputs(x, st, out);
            }
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            for p in &d.parts {
                let v = x[d.nodes[p.a]] - x[d.nodes[p.b]];
                out.push(if p.cap {
                    v * Complex64::new(0.0, omega * p.value)
                } else {
                    v / p.value
                });
            }
            if let Some(dg) = &d.diodes {
                dg.eval_outputs_ac(x, omega, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lump_count_and_totals() {
        // LTspice expands U1 (R=10k, C=1p, K=1.5, Fmax=1G) into 4 lumps
        let (n, r1, c1) = lumps(1e4, 1e-12, 1.5, 1e9, None);
        assert_eq!(n, 4);
        let rsum: f64 = (0..n).map(|i| 2.0 * r1 * 1.5f64.powi(i as i32)).sum();
        assert!((rsum - 1e4).abs() < 1e-9);
        let csum: f64 = (0..n - 1)
            .map(|i| 2.0 * c1 * 1.5f64.powi(i as i32))
            .sum::<f64>()
            + c1 * 1.5f64.powi(n as i32 - 1);
        assert!((csum - 1e-12).abs() < 1e-24);
        // small lines get 3 lumps
        assert_eq!(lumps(2.0, 2e-15, 1.5, 1e9, None).0, 3);
    }
}
