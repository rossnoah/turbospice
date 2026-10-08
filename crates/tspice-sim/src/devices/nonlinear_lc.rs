//! Nonlinear capacitor (`C n1 n2 Q=<expr>`) and inductor
//! (`L n1 n2 Flux=<expr>`). In the expression `x` is the capacitor voltage
//! V(n1,n2), respectively the inductor current; other node voltages and
//! device currents may appear too (LTspice, re/docs/spec/elements.md).
//!
//! Charge/flux are integrated with the same companion model as linear
//! elements (SPICE charge formulation, Kundert ch. 5), which conserves
//! charge for any Q(V).

use num_complex::Complex64;
use tspice_expr::Expr;
use tspice_netlist::circuit::Element;
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, OutVar, States, TruncCtx, UnknownAlloc, dev_display,
};
use crate::expr::{CompiledExpr, DepRef, EvalEnv, Scratch};

/// Where a dependency value comes from.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Src {
    /// An unknown (node voltage or branch current).
    Unknown(usize),
    /// V(a) - V(b).
    Diff(usize, usize),
}

impl Src {
    fn value(self, x: &[f64]) -> f64 {
        match self {
            Src::Unknown(u) => x[u],
            Src::Diff(a, b) => x[a] - x[b],
        }
    }
    fn value_c(self, x: &[Complex64]) -> Complex64 {
        match self {
            Src::Unknown(u) => x[u],
            Src::Diff(a, b) => x[a] - x[b],
        }
    }
    /// (unknown, sign) pairs.
    fn parts(self) -> Vec<(usize, f64)> {
        match self {
            Src::Unknown(u) => vec![(u, 1.0)],
            Src::Diff(a, b) => vec![(a, 1.0), (b, -1.0)],
        }
    }
}

#[derive(Debug, Clone)]
struct NlDev {
    name: String,
    a: usize,
    b: usize,
    /// Inductor branch current unknown (inductors only).
    br: usize,
    src: Expr,
    expr: Option<CompiledExpr>,
    deps: Vec<Src>,
    /// Matrix handles per (dep, part): [row a or br, row b].
    h: Vec<Vec<[usize; 2]>>,
    hkcl: [usize; 4],
    hrser: usize,
    rser: f64,
    /// Charge multiplier: `m=` on a `Q=` capacitor (oracle,
    /// coverage/elements/c_q_m: LTspice scales the charge by m).
    scale: f64,
    /// Parallel conductance 1/Rpar (inductors) and its matrix handles.
    gpar: f64,
    hpar: [usize; 4],
    /// State slots: q (or flux), i (or v).
    st: usize,
    // linearization
    q: f64,
    grad: Vec<f64>,
    dvals: Vec<f64>,
    scratch: Scratch,
    /// Previous linearization (for the device convergence test).
    prev: Option<(f64, Vec<f64>, Vec<f64>)>,
}

fn new_dev(e: &Element, key: &str) -> Result<NlDev, SimError> {
    let src = e
        .exprs
        .get(key)
        .cloned()
        .ok_or_else(|| SimError::Setup(format!("{}: missing {key}=", e.name)))?;
    Ok(NlDev {
        name: e.name.clone(),
        a: e.nodes[0] as usize,
        b: e.nodes[1] as usize,
        br: 0,
        src,
        expr: None,
        deps: Vec::new(),
        h: Vec::new(),
        hkcl: [0; 4],
        hrser: 0,
        rser: 0.0,
        scale: 1.0,
        gpar: 0.0,
        hpar: [0; 4],
        st: 0,
        q: 0.0,
        grad: Vec::new(),
        dvals: Vec::new(),
        scratch: Scratch::default(),
        prev: None,
    })
}

/// Compile the expression; `x` resolves to `xsrc`.
fn compile(d: &mut NlDev, m: &MatrixAlloc, xsrc: Src) -> Result<(), SimError> {
    let mut deps: Vec<Src> = Vec::new();
    let slot = |s: Src, deps: &mut Vec<Src>| -> u32 {
        if let Some(p) = deps.iter().position(|&y| y == s) {
            p as u32
        } else {
            deps.push(s);
            (deps.len() - 1) as u32
        }
    };
    let expr = {
        let mut resolve = |r: &DepRef| -> Option<u32> {
            let s = match r {
                DepRef::Node(n) => Src::Unknown(m.node_of(n)?),
                DepRef::Current(f, dev) => {
                    if f.eq_ignore_ascii_case("i") {
                        Src::Unknown(m.branch_of(dev)?)
                    } else {
                        return None;
                    }
                }
                DepRef::Ident(n) if n.eq_ignore_ascii_case("x") => xsrc,
                DepRef::Ident(_) => return None,
            };
            Some(slot(s, &mut deps))
        };
        CompiledExpr::compile(&d.src, &mut resolve)
    };
    d.expr = Some(expr.map_err(|e| SimError::Setup(format!("{}: {e}", d.name)))?);
    d.grad = vec![0.0; deps.len()];
    d.dvals = vec![0.0; deps.len()];
    d.deps = deps;
    Ok(())
}

impl NlDev {
    /// Evaluate at `x`; returns |q - q_predicted| where q_predicted comes
    /// from the previous linearization (SPICE-style device convergence
    /// test: the stored charge must belong to the accepted solution).
    fn eval(&mut self, x: &[f64], env: &EvalEnv) -> f64 {
        let Some(expr) = &self.expr else { return 0.0 };
        for (k, s) in self.deps.iter().enumerate() {
            self.dvals[k] = s.value(x);
        }
        let q = expr.eval_grad(&self.dvals, env, &mut self.scratch, &mut self.grad);
        self.q = if q.is_finite() { q * self.scale } else { 0.0 };
        for g in self.grad.iter_mut() {
            *g = if g.is_finite() { *g * self.scale } else { 0.0 };
        }
        let miss = match &self.prev {
            Some((q0, g0, d0)) => {
                let mut qh = *q0;
                for k in 0..g0.len().min(self.dvals.len()) {
                    qh += g0[k] * (self.dvals[k] - d0[k]);
                }
                (qh - self.q).abs()
            }
            None => 0.0,
        };
        match &mut self.prev {
            Some((q0, g0, d0)) => {
                *q0 = self.q;
                g0.copy_from_slice(&self.grad);
                d0.copy_from_slice(&self.dvals);
            }
            None => self.prev = Some((self.q, self.grad.clone(), self.dvals.clone())),
        }
        miss
    }
}

// ---------------------------------------------------------------- capacitor

#[derive(Debug, Default)]
pub struct NlCapGroup {
    devs: Vec<NlDev>,
}

impl NlCapGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        let mut d = new_dev(e, "q")?;
        d.scale = param(e, &["m"]).unwrap_or(1.0);
        self.devs.push(d);
        Ok(())
    }
}

impl DeviceGroup for NlCapGroup {
    fn kind(&self) -> &'static str {
        "C(Q)"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.st = a.states(2);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            compile(d, m, Src::Diff(d.a, d.b))?;
            d.h = d
                .deps
                .iter()
                .map(|s| {
                    s.parts()
                        .into_iter()
                        .map(|(u, _)| [m.entry(d.a, u), m.entry(d.b, u)])
                        .collect()
                })
                .collect();
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        let env = EvalEnv {
            time: c.time,
            temp: c.p.temp,
            ..Default::default()
        };
        for d in &mut self.devs {
            let miss = d.eval(c.x, &env);
            c.st.s[0][d.st] = d.q;
            let ag0 = c.integrate(d.st);
            if ag0 == 0.0 {
                continue; // open at DC
            }
            let i = c.st.s[0][d.st + 1];
            if ag0 * miss > c.p.reltol * i.abs() + c.p.abstol {
                c.noncon += 1;
            }
            let mut ieq = i;
            for (k, s) in d.deps.iter().enumerate() {
                let g = ag0 * d.grad[k];
                for (j, (u, sign)) in s.parts().into_iter().enumerate() {
                    c.add(d.h[k][j][0], g * sign);
                    c.add(d.h[k][j][1], -g * sign);
                    ieq -= g * sign * c.x[u];
                }
            }
            c.stamp_i(d.a, d.b, ieq);
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            for (k, s) in d.deps.iter().enumerate() {
                let y = Complex64::new(0.0, c.omega * d.grad[k]);
                for (j, (_, sign)) in s.parts().into_iter().enumerate() {
                    c.add(d.h[k][j][0], y * sign);
                    c.add(d.h[k][j][1], -y * sign);
                }
            }
        }
    }
    fn init_uic(&mut self, x: &[f64], st: &mut States) {
        let env = EvalEnv::default();
        for d in &mut self.devs {
            d.eval(x, &env);
            st.s[0][d.st] = d.q;
            st.s[0][d.st + 1] = 0.0;
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        self.devs
            .iter()
            .map(|d| c.charge_step(d.st))
            .fold(f64::INFINITY, f64::min)
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            out.push(OutVar {
                name: format!("I({})", dev_display(&d.name)),
                kind: VarKind::DeviceCurrent,
            });
        }
    }
    fn eval_outputs(&self, _x: &[f64], st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            out.push(st.s[0][d.st + 1]);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let mut i = Complex64::new(0.0, 0.0);
            for (k, s) in d.deps.iter().enumerate() {
                i += s.value_c(x) * Complex64::new(0.0, omega * d.grad[k]);
            }
            out.push(i);
        }
    }
}

// ---------------------------------------------------------------- inductor

#[derive(Debug, Default)]
pub struct NlIndGroup {
    devs: Vec<NlDev>,
    dc_mode: bool,
}

impl NlIndGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        let mut d = new_dev(e, "flux")?;
        // no default series resistance, unlike a linear inductor (oracle:
        // 5 mA DC through `Flux=1m*tanh(x/10m)` gives exactly 0 V)
        d.rser = param(e, &["rser"]).unwrap_or(0.0);
        // Rpar: a parallel resistor, its current included in I(L) like a
        // linear inductor's (oracle, coverage/elements/l_flux_rpar)
        d.gpar = match param(e, &["rpar"]) {
            Some(r) if r > 0.0 && r.is_finite() => 1.0 / r,
            _ => 0.0,
        };
        self.devs.push(d);
        Ok(())
    }
}

impl DeviceGroup for NlIndGroup {
    fn kind(&self) -> &'static str {
        "L(Flux)"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.br = a.branch(format!("I({})", dev_display(&d.name)), Some(&d.name));
            d.st = a.states(2);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            compile(d, m, Src::Unknown(d.br))?;
            d.hkcl = [
                m.entry(d.a, d.br),
                m.entry(d.b, d.br),
                m.entry(d.br, d.a),
                m.entry(d.br, d.b),
            ];
            d.hrser = m.entry(d.br, d.br);
            if d.gpar != 0.0 {
                d.hpar = m.conductance(d.a, d.b);
            }
            d.h = d
                .deps
                .iter()
                .map(|s| {
                    s.parts()
                        .into_iter()
                        .map(|(u, _)| [m.entry(d.br, u), 0])
                        .collect()
                })
                .collect();
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        self.dc_mode = !c.is_tran();
        let env = EvalEnv {
            time: c.time,
            temp: c.p.temp,
            ..Default::default()
        };
        for d in &mut self.devs {
            c.add(d.hkcl[0], 1.0);
            c.add(d.hkcl[1], -1.0);
            c.add(d.hkcl[2], 1.0);
            c.add(d.hkcl[3], -1.0);
            c.add(d.hrser, -d.rser);
            if d.gpar != 0.0 {
                c.stamp_g(&d.hpar, d.gpar);
            }
            let miss = d.eval(c.x, &env);
            c.st.s[0][d.st] = d.q;
            let ag0 = c.integrate(d.st);
            if ag0 == 0.0 {
                continue; // short at DC (plus Rser)
            }
            // V(a,b) - Rser*i - dflux/dt = 0, dflux/dt linearized
            let v = c.st.s[0][d.st + 1];
            if ag0 * miss > c.p.reltol * v.abs() + c.p.vntol {
                c.noncon += 1;
            }
            let mut veq = v;
            for (k, s) in d.deps.iter().enumerate() {
                let r = ag0 * d.grad[k];
                for (j, (u, sign)) in s.parts().into_iter().enumerate() {
                    c.add(d.h[k][j][0], -r * sign);
                    veq -= r * sign * c.x[u];
                }
            }
            c.rhs[d.br] += veq;
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            c.add_re(d.hkcl[0], 1.0);
            c.add_re(d.hkcl[1], -1.0);
            c.add_re(d.hkcl[2], 1.0);
            c.add_re(d.hkcl[3], -1.0);
            c.add_re(d.hrser, -d.rser);
            if d.gpar != 0.0 {
                c.stamp_g(&d.hpar, d.gpar);
            }
            for (k, s) in d.deps.iter().enumerate() {
                let z = Complex64::new(0.0, c.omega * d.grad[k]);
                for (j, (_, sign)) in s.parts().into_iter().enumerate() {
                    c.add(d.h[k][j][0], -z * sign);
                }
            }
        }
    }
    fn init_uic(&mut self, x: &[f64], st: &mut States) {
        let env = EvalEnv::default();
        for d in &mut self.devs {
            d.eval(x, &env);
            st.s[0][d.st] = d.q;
            st.s[0][d.st + 1] = 0.0;
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        self.devs
            .iter()
            .map(|d| c.charge_step(d.st))
            .fold(f64::INFINITY, f64::min)
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            out.push(OutVar {
                name: format!("I({})", dev_display(&d.name)),
                kind: VarKind::DeviceCurrent,
            });
            out.push(OutVar {
                name: format!("{}:flux", dev_display(&d.name)),
                kind: VarKind::Voltage,
            });
        }
    }
    fn eval_outputs(&self, x: &[f64], st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            out.push(x[d.br] + d.gpar * (x[d.a] - x[d.b]));
            // reported as 0 at the operating point (oracle, as for the
            // hysteretic core)
            out.push(if self.dc_mode { 0.0 } else { st.s[0][d.st] });
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            out.push(x[d.br] + (x[d.a] - x[d.b]) * d.gpar);
            let mut f = Complex64::new(0.0, 0.0);
            for (k, s) in d.deps.iter().enumerate() {
                f += s.value_c(x) * d.grad[k];
            }
            out.push(f);
        }
    }
}
