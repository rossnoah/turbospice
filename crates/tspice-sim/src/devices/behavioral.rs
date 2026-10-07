//! Behavioral sources: `B` (V=, I=, R=, P=) and the `value={...}` forms of
//! E/F/G/H.
//!
//! * `R=`: I = V(n+,n-)/f.
//! * `P=`: I = f/V(n+,n-) for |V| ≥ vprx; below, I = (f/vprx)·(3u−2u²)·sgn V
//!   with u = |V|/vprx, i.e. the power follows the smoothstep 3u²−2u³
//!   (oracle: `B1 a 0 P=1 vprx=0.5` swept with `.dc`). Default vprx = 1 V.
//! * Device currents without a branch unknown (`I(S1)`, `Ib(Q1)`, `I(D1)`,
//!   ...) are read quasi-statically: the value at the previous Newton
//!   iterate, with no Jacobian entry and no small-signal contribution
//!   (help text; oracle: the converged B output equals the expression of
//!   the device currents at the same time point).
//! * `tripdv`/`tripdt` (defaults 1 and 1 µs; oracle, scratch ramp probes
//!   recorded in answers.md "B-source step control"): the source keeps a
//!   look-ahead interval `T` that doubles with every accepted step (it starts
//!   at the first step) and restarts at 16·tripdt after a trip. A step `h`
//!   longer than tripdt whose value slope `s` satisfies |s|·(T+h) > tripdv
//!   is redone with h = tripdt; the step after it is 16·tripdt.

use num_complex::Complex64;
use tspice_expr::Expr;
use tspice_netlist::circuit::{Element, ElementKind};
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, States, TruncCtx,
    UnknownAlloc, dev_display,
};
use crate::expr::{CompiledExpr, DepRef, EvalEnv, Scratch};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    /// V(a,b) = f
    V,
    /// I(a->b) = f
    I,
    /// I(a->b) = V(a,b) / f
    R,
    /// I(a->b) = f / V(a,b) (smoothed below vprx)
    P,
}

/// Where a dependency value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Src {
    /// An MNA unknown (node voltage, branch current): fully coupled.
    X(usize),
    /// A quasi-static device-current probe.
    Probe(usize),
}

#[derive(Debug, Clone)]
struct Behav {
    name: String,
    form: Form,
    a: usize,
    b: usize,
    src: Expr,
    expr: Option<CompiledExpr>,
    deps: Vec<Src>,
    br: usize,
    gpar: f64,
    vprx: f64,
    tripdv: f64,
    tripdt: f64,
    hkcl: [usize; 4],
    /// (row a or br, dep) and (row b, dep) handles for each dependency.
    hdep: Vec<[usize; 2]>,
    hab: [usize; 4],
    // linearization at the last load
    val: f64,
    /// Value of the expression itself (before the R=/P= law).
    fval: f64,
    grad: Vec<f64>,
    dvals: Vec<f64>,
    /// Device law: d(out)/d(f) and d(out)/dV(a,b) at the last load.
    form_k: f64,
    form_d: f64,
    grad_ac: Vec<Complex64>,
    prev_val: f64,
    scratch: Scratch,
    /// Internal helper (B-source Laplace input): no output variable.
    hidden: bool,
}

#[derive(Debug, Default)]
pub struct BehavioralGroup {
    devs: Vec<Behav>,
    /// Look-ahead interval of the trip test (0 before the first step).
    look: f64,
    /// A trip was detected on the step being computed.
    tripped: std::cell::Cell<bool>,
    restart: bool,
    t_prev: f64,
}

/// Default `tripdv` (V or A) and `tripdt` (s) (oracle).
const TRIPDV_DEFAULT: f64 = 1.0;
const TRIPDT_DEFAULT: f64 = 1e-6;

impl BehavioralGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        let (form, src) = if let Some(x) = e.exprs.get("v") {
            (Form::V, x.clone())
        } else if let Some(x) = e.exprs.get("i") {
            (Form::I, x.clone())
        } else if let Some(x) = e.exprs.get("r") {
            (Form::R, x.clone())
        } else if let Some(x) = e.exprs.get("p") {
            (Form::P, x.clone())
        } else if let Some(x) = e.exprs.get("value") {
            let f = match e.kind {
                ElementKind::Vcvs | ElementKind::Ccvs => Form::V,
                ElementKind::Vccs | ElementKind::Cccs => Form::I,
                _ => {
                    return Err(SimError::Setup(format!(
                        "{}: value= without V/I form",
                        e.name
                    )));
                }
            };
            (f, x.clone())
        } else if let Some(v) = param(e, &["v"]) {
            (Form::V, Expr::Num(v))
        } else if let Some(i) = param(e, &["i"]) {
            (Form::I, Expr::Num(i))
        } else if let Some(r) = param(e, &["r"]) {
            (Form::R, Expr::Num(r))
        } else if let Some(p) = param(e, &["p"]) {
            (Form::P, Expr::Num(p))
        } else {
            return Err(SimError::Setup(format!(
                "{}: missing behavioral expression",
                e.name
            )));
        };
        let gpar = param(e, &["rpar"])
            .filter(|r| *r != 0.0)
            .map(|r| 1.0 / r)
            .unwrap_or(0.0);
        self.devs.push(Behav {
            name: e.name.clone(),
            form,
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            src,
            expr: None,
            deps: Vec::new(),
            br: 0,
            gpar,
            vprx: param(e, &["vprx"]).map(f64::abs).unwrap_or(1.0),
            tripdv: param(e, &["tripdv"])
                .map(f64::abs)
                .unwrap_or(TRIPDV_DEFAULT),
            tripdt: param(e, &["tripdt"])
                .map(f64::abs)
                .unwrap_or(TRIPDT_DEFAULT),
            hkcl: [0; 4],
            hdep: Vec::new(),
            hab: [0; 4],
            val: 0.0,
            fval: 0.0,
            grad: Vec::new(),
            dvals: Vec::new(),
            form_k: 1.0,
            form_d: 0.0,
            grad_ac: Vec::new(),
            prev_val: 0.0,
            scratch: Scratch::default(),
            hidden: e.flags.iter().any(|f| f == "__hidden"),
        });
        Ok(())
    }
}

/// `P=` law: I = p·g(v); returns (g, dg/dv).
fn p_law(v: f64, vprx: f64) -> (f64, f64) {
    if vprx > 0.0 && v.abs() < vprx {
        let u = v.abs() / vprx;
        let g = (3.0 - 2.0 * u) * u / vprx;
        (g * v.signum(), (3.0 - 4.0 * u) / (vprx * vprx))
    } else if v == 0.0 {
        (0.0, 0.0)
    } else {
        (1.0 / v, -1.0 / (v * v))
    }
}

impl Behav {
    /// Evaluate the device law at `x`: output value and gradient wrt deps.
    fn eval(&mut self, x: &[f64], probes: &[f64], env: &EvalEnv) {
        let Some(expr) = &self.expr else { return };
        for (k, s) in self.deps.iter().enumerate() {
            self.dvals[k] = match *s {
                Src::X(u) => x[u],
                Src::Probe(p) => probes.get(p).copied().unwrap_or(0.0),
            };
        }
        let f = expr.eval_grad(&self.dvals, env, &mut self.scratch, &mut self.grad);
        self.fval = f;
        let v = x[self.a] - x[self.b];
        let (k, dv, val) = match self.form {
            Form::V | Form::I => (1.0, 0.0, f),
            Form::R => {
                let r = if f.abs() < 1e-30 {
                    1e-30f64.copysign(f)
                } else {
                    f
                };
                (-v / (r * r), 1.0 / r, v / r)
            }
            Form::P => {
                let (g, dg) = p_law(v, self.vprx);
                (g, f * dg, f * g)
            }
        };
        self.val = val;
        self.form_k = k;
        self.form_d = dv;
        for g in self.grad.iter_mut() {
            *g *= k;
        }
        if matches!(self.form, Form::R | Form::P) {
            self.grad[0] += dv;
            self.grad[1] -= dv;
        }
        for (g, s) in self.grad.iter_mut().zip(&self.deps) {
            if !g.is_finite() || matches!(s, Src::Probe(_)) {
                *g = 0.0;
            }
        }
        if !self.val.is_finite() {
            self.val = 0.0;
        }
    }
}

impl DeviceGroup for BehavioralGroup {
    fn kind(&self) -> &'static str {
        "B"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if d.form == Form::V {
                d.br = a.branch(format!("I({})", dev_display(&d.name)), Some(&d.name));
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let mut deps: Vec<Src> = Vec::new();
            if matches!(d.form, Form::R | Form::P) {
                deps.push(Src::X(d.a));
                deps.push(Src::X(d.b));
            }
            let expr = {
                let mut resolve = |r: &DepRef| -> Option<u32> {
                    let s = match r {
                        DepRef::Node(n) => Src::X(m.node_of(n)?),
                        DepRef::Current(f, dev) => {
                            match f
                                .eq_ignore_ascii_case("i")
                                .then(|| m.branch_of(dev))
                                .flatten()
                            {
                                Some(u) => Src::X(u),
                                None => Src::Probe(m.probe_of(f, dev)?),
                            }
                        }
                        DepRef::Ident(_) => return None,
                    };
                    if let Some(p) = deps.iter().position(|&x| x == s) {
                        Some(p as u32)
                    } else {
                        deps.push(s);
                        Some((deps.len() - 1) as u32)
                    }
                };
                CompiledExpr::compile(&d.src, &mut resolve)
            };
            let expr = expr.map_err(|e| SimError::Setup(format!("{}: {e}", d.name)))?;
            d.expr = Some(expr);
            d.grad = vec![0.0; deps.len()];
            d.grad_ac = vec![Complex64::new(0.0, 0.0); deps.len()];
            d.dvals = vec![0.0; deps.len()];
            let col = |s: &Src| match *s {
                Src::X(u) => u,
                Src::Probe(_) => 0,
            };
            match d.form {
                Form::V => {
                    d.hkcl = [
                        m.entry(d.a, d.br),
                        m.entry(d.b, d.br),
                        m.entry(d.br, d.a),
                        m.entry(d.br, d.b),
                    ];
                    d.hdep = deps.iter().map(|s| [m.entry(d.br, col(s)), 0]).collect();
                }
                Form::I | Form::R | Form::P => {
                    d.hdep = deps
                        .iter()
                        .map(|s| [m.entry(d.a, col(s)), m.entry(d.b, col(s))])
                        .collect();
                }
            }
            if d.gpar != 0.0 {
                d.hab = m.conductance(d.a, d.b);
            }
            d.deps = deps;
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        let env = EvalEnv {
            time: c.time,
            temp: c.p.temp,
            h: c.integ.map(|i| i.h[0]).unwrap_or(0.0),
            smallsig: c.p.smallsig,
            noise: c.p.noise_an,
        };
        for d in &mut self.devs {
            d.eval(c.x, c.probes, &env);
            let scale = if matches!(d.form, Form::R | Form::P) {
                1.0
            } else {
                c.src_factor
            };
            let xv = |s: &Src| match *s {
                Src::X(u) => c.x[u],
                Src::Probe(_) => 0.0,
            };
            match d.form {
                Form::V => {
                    c.add(d.hkcl[0], 1.0);
                    c.add(d.hkcl[1], -1.0);
                    c.add(d.hkcl[2], 1.0);
                    c.add(d.hkcl[3], -1.0);
                    let mut rhs = d.val;
                    for (k, s) in d.deps.iter().enumerate() {
                        rhs -= d.grad[k] * xv(s);
                    }
                    for k in 0..d.deps.len() {
                        c.add(d.hdep[k][0], -d.grad[k] * scale);
                    }
                    c.rhs[d.br] += rhs * scale;
                }
                Form::I | Form::R | Form::P => {
                    let mut ieq = d.val;
                    for (k, s) in d.deps.iter().enumerate() {
                        ieq -= d.grad[k] * xv(s);
                    }
                    for k in 0..d.deps.len() {
                        c.add(d.hdep[k][0], d.grad[k] * scale);
                        c.add(d.hdep[k][1], -d.grad[k] * scale);
                    }
                    c.stamp_i(d.a, d.b, ieq * scale);
                }
            }
            if d.gpar != 0.0 {
                c.stamp_g(&d.hab, d.gpar);
            }
        }
    }
    fn accept(&mut self, _x: &[f64], st: &States, time: f64) {
        let _ = st;
        let h = time - self.t_prev;
        self.t_prev = time;
        if self.tripped.replace(false) {
            self.restart = true;
            self.look = 16.0 * h;
        } else if self.look == 0.0 {
            self.look = h;
        } else {
            self.look *= 2.0;
        }
        for d in &mut self.devs {
            if let Some(e) = &d.expr
                && e.has_dynamic()
            {
                e.accept(&mut d.scratch, time);
            }
            d.prev_val = d.val;
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let h = c.integ.h[0];
        // the look-ahead starts at the first step (which is taken twice)
        let look = if self.look == 0.0 { h } else { self.look };
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            if d.tripdv <= 0.0 || h <= d.tripdt * (1.0 + 1e-9) {
                continue;
            }
            let slope = (d.val - d.prev_val) / h;
            if slope.abs() * (look + h) > d.tripdv {
                dt = dt.min(d.tripdt.max(c.hmin));
                c.reject.set(true);
                self.tripped.set(true);
            }
        }
        dt
    }
    fn take_restart(&mut self) -> bool {
        std::mem::take(&mut self.restart)
    }
    fn time_hints(&self) -> (f64, f64) {
        (f64::INFINITY, f64::INFINITY)
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &mut self.devs {
            let dynamic = d.expr.as_ref().is_some_and(|e| e.has_dynamic());
            if dynamic && let Some(e) = &d.expr {
                e.grad_ac(&mut d.scratch, c.omega, &mut d.grad_ac);
                for g in d.grad_ac.iter_mut() {
                    *g *= d.form_k;
                }
                if matches!(d.form, Form::R | Form::P) {
                    d.grad_ac[0] += d.form_d;
                    d.grad_ac[1] -= d.form_d;
                }
                for (g, s) in d.grad_ac.iter_mut().zip(&d.deps) {
                    if !g.re.is_finite() || !g.im.is_finite() || matches!(s, Src::Probe(_)) {
                        *g = Complex64::new(0.0, 0.0);
                    }
                }
            } else {
                for (g, r) in d.grad_ac.iter_mut().zip(&d.grad) {
                    *g = Complex64::new(*r, 0.0);
                }
            }
            match d.form {
                Form::V => {
                    c.add_re(d.hkcl[0], 1.0);
                    c.add_re(d.hkcl[1], -1.0);
                    c.add_re(d.hkcl[2], 1.0);
                    c.add_re(d.hkcl[3], -1.0);
                    for k in 0..d.deps.len() {
                        c.add(d.hdep[k][0], -d.grad_ac[k]);
                    }
                }
                Form::I | Form::R | Form::P => {
                    for k in 0..d.deps.len() {
                        c.add(d.hdep[k][0], d.grad_ac[k]);
                        c.add(d.hdep[k][1], -d.grad_ac[k]);
                    }
                }
            }
            if d.gpar != 0.0 {
                c.stamp_g(&d.hab, d.gpar);
            }
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // Oracle (analysis/noise_behavioral): Rpar is a noisy resistor; an
        // `R=` source contributes only the thermal noise of gmin, not of R.
        for d in &self.devs {
            let mut g = d.gpar;
            if d.form == Form::R {
                g += c.p.gmin;
            }
            if g != 0.0 {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part: "",
                    port: NoisePort::Current(d.a, d.b),
                    psd: c.thermal(g),
                });
            }
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in self.devs.iter().filter(|d| !d.hidden) {
            out.push(OutVar {
                name: format!("I({})", dev_display(&d.name)),
                kind: VarKind::DeviceCurrent,
            });
        }
    }
    fn eval_outputs(&self, x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in self.devs.iter().filter(|d| !d.hidden) {
            let ipar = d.gpar * (x[d.a] - x[d.b]);
            out.push(match d.form {
                Form::V => x[d.br],
                _ => d.val + ipar,
            });
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in self.devs.iter().filter(|d| !d.hidden) {
            out.push(match d.form {
                Form::V => x[d.br],
                _ => {
                    let mut i = (x[d.a] - x[d.b]) * d.gpar;
                    for (k, s) in d.deps.iter().enumerate() {
                        if let Src::X(u) = *s {
                            i += x[u] * d.grad_ac[k];
                        }
                    }
                    i
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::p_law;

    #[test]
    fn p_law_matches_oracle() {
        // oracle (P=1, vprx=0.5): I(0.05)=0.56, I(0.35)=2.24, I(0.5)=2
        for (v, i) in [
            (0.05, 0.56),
            (0.35, 2.24),
            (0.5, 2.0),
            (-0.25, -2.0),
            (1.0, 1.0),
        ] {
            assert!((p_law(v, 0.5).0 - i).abs() < 1e-12, "{v}");
        }
        // derivative by finite difference
        let h = 1e-7;
        for v in [0.1, 0.3, 0.7, -0.2] {
            let fd = (p_law(v + h, 0.5).0 - p_law(v - h, 0.5).0) / (2.0 * h);
            assert!((fd - p_law(v, 0.5).1).abs() < 1e-5, "{v}");
        }
    }
}
