//! Behavioral sources: `B` (V=, I=, R=) and the `value={...}` forms of E/F/G/H.

use num_complex::Complex64;
use tspice_expr::Expr;
use tspice_netlist::circuit::{Element, ElementKind};
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, States, UnknownAlloc,
    dev_display,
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
}

#[derive(Debug, Clone)]
struct Behav {
    name: String,
    form: Form,
    a: usize,
    b: usize,
    src: Expr,
    expr: Option<CompiledExpr>,
    /// Unknown index of each dependency slot.
    deps: Vec<usize>,
    br: usize,
    gpar: f64,
    hkcl: [usize; 4],
    /// (row a or br, dep) and (row b, dep) handles for each dependency.
    hdep: Vec<[usize; 2]>,
    hab: [usize; 4],
    // linearization at the last load
    val: f64,
    grad: Vec<f64>,
    dvals: Vec<f64>,
    scratch: Scratch,
}

#[derive(Debug, Default)]
pub struct BehavioralGroup {
    devs: Vec<Behav>,
}

impl BehavioralGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        let (form, src) = if let Some(x) = e.exprs.get("v") {
            (Form::V, x.clone())
        } else if let Some(x) = e.exprs.get("i") {
            (Form::I, x.clone())
        } else if let Some(x) = e.exprs.get("r") {
            (Form::R, x.clone())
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
            hkcl: [0; 4],
            hdep: Vec::new(),
            hab: [0; 4],
            val: 0.0,
            grad: Vec::new(),
            dvals: Vec::new(),
            scratch: Scratch::default(),
        });
        Ok(())
    }
}

impl Behav {
    /// Evaluate the device law at `x`: returns (I or V, gradient wrt deps).
    fn eval(&mut self, x: &[f64], env: &EvalEnv) {
        let Some(expr) = &self.expr else { return };
        for (k, &u) in self.deps.iter().enumerate() {
            self.dvals[k] = x[u];
        }
        let f = expr.eval_grad(&self.dvals, env, &mut self.scratch, &mut self.grad);
        match self.form {
            Form::V | Form::I => self.val = f,
            Form::R => {
                // I = (Va - Vb) / f ; deps 0 and 1 are a and b (see alloc_matrix)
                let v = x[self.a] - x[self.b];
                let r = if f.abs() < 1e-30 {
                    1e-30f64.copysign(f)
                } else {
                    f
                };
                self.val = v / r;
                for g in self.grad.iter_mut() {
                    *g *= -v / (r * r);
                }
                self.grad[0] += 1.0 / r;
                self.grad[1] -= 1.0 / r;
            }
        }
        for g in self.grad.iter_mut() {
            if !g.is_finite() {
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
            let mut deps: Vec<usize> = Vec::new();
            if d.form == Form::R {
                deps.push(d.a);
                deps.push(d.b);
            }
            let mut err = None;
            let expr = {
                let mut resolve = |r: &DepRef| -> Option<u32> {
                    let u = match r {
                        DepRef::Node(n) => m.node_of(n),
                        DepRef::Current(f, dev) => {
                            if f.eq_ignore_ascii_case("i") {
                                m.branch_of(dev)
                            } else {
                                None
                            }
                        }
                        DepRef::Ident(_) => return None,
                    };
                    let Some(u) = u else {
                        err = Some(format!("{r:?}"));
                        return None;
                    };
                    if let Some(p) = deps.iter().position(|&x| x == u) {
                        Some(p as u32)
                    } else {
                        deps.push(u);
                        Some((deps.len() - 1) as u32)
                    }
                };
                CompiledExpr::compile(&d.src, &mut resolve)
            };
            let expr = expr.map_err(|e| SimError::Setup(format!("{}: {e}", d.name)))?;
            let _ = err;
            d.expr = Some(expr);
            d.grad = vec![0.0; deps.len()];
            d.dvals = vec![0.0; deps.len()];
            match d.form {
                Form::V => {
                    d.hkcl = [
                        m.entry(d.a, d.br),
                        m.entry(d.b, d.br),
                        m.entry(d.br, d.a),
                        m.entry(d.br, d.b),
                    ];
                    d.hdep = deps.iter().map(|&u| [m.entry(d.br, u), 0]).collect();
                }
                Form::I | Form::R => {
                    d.hdep = deps
                        .iter()
                        .map(|&u| [m.entry(d.a, u), m.entry(d.b, u)])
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
        };
        for d in &mut self.devs {
            d.eval(c.x, &env);
            let scale = if d.form == Form::R { 1.0 } else { c.src_factor };
            match d.form {
                Form::V => {
                    c.add(d.hkcl[0], 1.0);
                    c.add(d.hkcl[1], -1.0);
                    c.add(d.hkcl[2], 1.0);
                    c.add(d.hkcl[3], -1.0);
                    let mut rhs = d.val;
                    for (k, &u) in d.deps.iter().enumerate() {
                        c.add(d.hdep[k][0], -d.grad[k] * scale);
                        rhs -= d.grad[k] * c.x[u];
                    }
                    c.rhs[d.br] += rhs * scale;
                }
                Form::I | Form::R => {
                    let mut ieq = d.val;
                    for (k, &u) in d.deps.iter().enumerate() {
                        c.add(d.hdep[k][0], d.grad[k] * scale);
                        c.add(d.hdep[k][1], -d.grad[k] * scale);
                        ieq -= d.grad[k] * c.x[u];
                    }
                    c.stamp_i(d.a, d.b, ieq * scale);
                }
            }
            if d.gpar != 0.0 {
                c.stamp_g(&d.hab, d.gpar);
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            match d.form {
                Form::V => {
                    c.add_re(d.hkcl[0], 1.0);
                    c.add_re(d.hkcl[1], -1.0);
                    c.add_re(d.hkcl[2], 1.0);
                    c.add_re(d.hkcl[3], -1.0);
                    for k in 0..d.deps.len() {
                        c.add_re(d.hdep[k][0], -d.grad[k]);
                    }
                }
                Form::I | Form::R => {
                    for k in 0..d.deps.len() {
                        c.add_re(d.hdep[k][0], d.grad[k]);
                        c.add_re(d.hdep[k][1], -d.grad[k]);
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
        for d in &self.devs {
            out.push(OutVar {
                name: format!("I({})", dev_display(&d.name)),
                kind: VarKind::DeviceCurrent,
            });
        }
    }
    fn eval_outputs(&self, x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let ipar = d.gpar * (x[d.a] - x[d.b]);
            out.push(match d.form {
                Form::V => x[d.br],
                _ => d.val + ipar,
            });
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            out.push(match d.form {
                Form::V => x[d.br],
                _ => {
                    let mut i = (x[d.a] - x[d.b]) * d.gpar;
                    for (k, &u) in d.deps.iter().enumerate() {
                        i += x[u] * d.grad[k];
                    }
                    i
                }
            });
        }
    }
}
