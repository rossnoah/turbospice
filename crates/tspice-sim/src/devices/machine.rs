//! `.machine` state machines (dot-commands.md 6.2), as observed on the
//! oracle (re/docs/spec/answers.md, ".machine"):
//!
//! * the first `.state` is the initial state; at each accepted transient
//!   point at most one rule fires, the `*` rules first, then the others in
//!   order; a rule fires when its condition is > 0.5;
//! * an `.output` is an ideal voltage source from its first to its second
//!   node (ground by default); its value is evaluated at an accepted point
//!   (with `state` the state after that point's transition) and applied
//!   from the next point on; it is 0 at the operating point;
//! * a step whose end would fire a rule is cut back to the condition's
//!   crossing (secant, halving for a comparison) down to a 1 ps step.

use tspice_netlist::circuit::Element;

use super::DeviceGroup;
use crate::SimError;
use crate::ctx::{AcCtx, LoadCtx, MatrixAlloc, States, TruncCtx, UnknownAlloc};
use crate::expr::{CompiledExpr, DepRef, EvalEnv, Scratch};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Src {
    Node(usize),
    State,
}

#[derive(Debug, Clone)]
struct Fun {
    src: tspice_expr::Expr,
    expr: Option<CompiledExpr>,
    deps: Vec<Src>,
    vals: Vec<f64>,
    grad: Vec<f64>,
}

impl Fun {
    fn new(src: tspice_expr::Expr) -> Self {
        Fun {
            src,
            expr: None,
            deps: Vec::new(),
            vals: Vec::new(),
            grad: Vec::new(),
        }
    }

    fn compile(&mut self, m: &MatrixAlloc, name: &str) -> Result<(), SimError> {
        let mut deps: Vec<Src> = Vec::new();
        let mut resolve = |r: &DepRef| -> Option<u32> {
            let s = match r {
                DepRef::Node(n) => Src::Node(m.node_of(n)?),
                DepRef::Ident(n) if n.eq_ignore_ascii_case("state") => Src::State,
                _ => return None,
            };
            Some(match deps.iter().position(|&d| d == s) {
                Some(p) => p as u32,
                None => {
                    deps.push(s);
                    (deps.len() - 1) as u32
                }
            })
        };
        let e = CompiledExpr::compile(&self.src, &mut resolve)
            .map_err(|e| SimError::Setup(format!("{name}: {e}")))?;
        self.expr = Some(e);
        self.vals = vec![0.0; deps.len()];
        self.grad = vec![0.0; deps.len()];
        self.deps = deps;
        Ok(())
    }

    fn eval(&mut self, x: &[f64], state: f64, env: &EvalEnv, s: &mut Scratch) -> f64 {
        let Some(e) = &self.expr else { return 0.0 };
        for (k, d) in self.deps.iter().enumerate() {
            self.vals[k] = match d {
                Src::Node(u) => x[*u],
                Src::State => state,
            };
        }
        let v = e.eval_grad(&self.vals, env, s, &mut self.grad);
        for g in self.grad.iter_mut() {
            if !g.is_finite() {
                *g = 0.0;
            }
        }
        if v.is_finite() { v } else { 0.0 }
    }
}

#[derive(Debug, Clone)]
struct Machine {
    name: String,
    values: Vec<f64>,
    /// (from state index or None for `*`, to state index, condition)
    rules: Vec<(Option<usize>, usize, Fun)>,
    /// (pos, neg, branch, value, handles [pos-br, neg-br, br-pos, br-neg])
    outputs: Vec<(usize, usize, usize, Fun, [usize; 4])>,
    /// Present state index (of the last accepted point).
    cur: usize,
    /// Output values applied from the next point on.
    out_vals: Vec<f64>,
    /// Outputs evaluated at least once in this transient.
    started: bool,
    /// Handles of the output dependencies: per output, per dep, (br, node).
    hdep: Vec<Vec<usize>>,
    scratch: Scratch,
}

impl Machine {
    /// The rule that fires from state `cur` at `x`, if any.
    fn fire(&mut self, x: &[f64], cur: usize, env: &EvalEnv) -> Option<usize> {
        let sv = self.values.get(cur).copied().unwrap_or(0.0);
        let order: Vec<usize> = (0..self.rules.len())
            .filter(|&i| self.rules[i].0.is_none())
            .chain((0..self.rules.len()).filter(|&i| self.rules[i].0.is_some()))
            .collect();
        for i in order {
            let (from, _, _) = &self.rules[i];
            if from.is_some_and(|f| f != cur) {
                continue;
            }
            let v = self.rules[i].2.eval(x, sv, env, &mut self.scratch);
            if v > 0.5 {
                return Some(i);
            }
        }
        None
    }
}

#[derive(Debug, Default)]
pub struct MachineGroup {
    devs: Vec<Machine>,
    event: bool,
}

impl MachineGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        let n = e.params.get("nstates").copied().unwrap_or(0.0) as usize;
        let values = (0..n)
            .map(|i| e.params.get(&format!("s{i}")).copied().unwrap_or(0.0))
            .collect();
        let mut rules = Vec::new();
        for (i, r) in e
            .extra
            .iter()
            .filter_map(|x| x.strip_prefix("rule "))
            .enumerate()
        {
            let mut w = r.split_whitespace();
            let from: i64 = w.next().and_then(|v| v.parse().ok()).unwrap_or(-1);
            let to: usize = w.next().and_then(|v| v.parse().ok()).unwrap_or(0);
            let cond =
                e.exprs.get(&format!("c{i}")).cloned().ok_or_else(|| {
                    SimError::Setup(format!("{}: missing rule condition", e.name))
                })?;
            rules.push(((from >= 0).then_some(from as usize), to, Fun::new(cond)));
        }
        let mut outputs = Vec::new();
        for j in 0..e.nodes.len() / 2 {
            let o = e
                .exprs
                .get(&format!("o{j}"))
                .cloned()
                .ok_or_else(|| SimError::Setup(format!("{}: missing output", e.name)))?;
            outputs.push((
                e.nodes[2 * j] as usize,
                e.nodes[2 * j + 1] as usize,
                0,
                Fun::new(o),
                [0; 4],
            ));
        }
        self.devs.push(Machine {
            name: e.name.clone(),
            values,
            rules,
            out_vals: vec![0.0; outputs.len()],
            outputs,
            cur: 0,
            started: false,
            hdep: Vec::new(),
            scratch: Scratch::default(),
        });
        Ok(())
    }
}

impl DeviceGroup for MachineGroup {
    fn kind(&self) -> &'static str {
        "machine"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            for (j, o) in d.outputs.iter_mut().enumerate() {
                o.2 = a.branch(format!("{}#out{j}", d.name), None);
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            for r in d.rules.iter_mut() {
                r.2.compile(m, &d.name)?;
            }
            d.hdep.clear();
            for o in d.outputs.iter_mut() {
                o.3.compile(m, &d.name)?;
                let (p, n, br) = (o.0, o.1, o.2);
                o.4 = [
                    m.entry(p, br),
                    m.entry(n, br),
                    m.entry(br, p),
                    m.entry(br, n),
                ];
                let hs =
                    o.3.deps
                        .iter()
                        .map(|s| match s {
                            Src::Node(u) => m.entry(br, *u),
                            Src::State => 0,
                        })
                        .collect();
                d.hdep.push(hs);
            }
        }
        Ok(())
    }
    fn resolve_tran(&mut self, _tstep: f64, _tstop: f64) {
        for d in &mut self.devs {
            d.cur = 0;
            d.started = false;
            d.out_vals.iter_mut().for_each(|v| *v = 0.0);
        }
    }
    fn load(&mut self, c: &mut LoadCtx) {
        let tran = c.is_tran();
        let env = EvalEnv {
            time: c.time,
            temp: c.p.temp,
            ..Default::default()
        };
        for d in &mut self.devs {
            if tran && !d.started {
                // first step: the values of the starting point
                d.started = true;
                let sv = d.values.get(d.cur).copied().unwrap_or(0.0);
                for (j, o) in d.outputs.iter_mut().enumerate() {
                    d.out_vals[j] = o.3.eval(c.x, sv, &env, &mut d.scratch);
                }
            }
            for (j, o) in d.outputs.iter().enumerate() {
                let h = o.4;
                c.add(h[0], 1.0);
                c.add(h[1], -1.0);
                c.add(h[2], 1.0);
                c.add(h[3], -1.0);
                if tran {
                    c.rhs[o.2] += d.out_vals[j];
                }
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            for o in &d.outputs {
                let h = o.4;
                c.add_re(h[0], 1.0);
                c.add_re(h[1], -1.0);
                c.add_re(h[2], 1.0);
                c.add_re(h[3], -1.0);
            }
        }
    }
    fn accept(&mut self, x: &[f64], _st: &States, time: f64) {
        let env = EvalEnv {
            time,
            ..Default::default()
        };
        for d in &mut self.devs {
            if let Some(i) = d.fire(x, d.cur, &env) {
                if d.rules[i].1 != d.cur {
                    self.event = true;
                }
                d.cur = d.rules[i].1;
            }
            let sv = d.values.get(d.cur).copied().unwrap_or(0.0);
            for (j, o) in d.outputs.iter_mut().enumerate() {
                let v = o.3.eval(x, sv, &env, &mut d.scratch);
                if v != d.out_vals[j] {
                    self.event = true;
                }
                d.out_vals[j] = v;
            }
        }
    }
    // a transition restarts the integration (backward Euler) but keeps the
    // short crossing step growing from where it is, so the output switches
    // a few ns after the crossing (oracle: LTspice's points crowd there)
    fn take_event(&mut self) -> bool {
        std::mem::take(&mut self.event)
    }
    fn trunc(&self, c: &TruncCtx, x: &[f64], xp: &[f64]) -> f64 {
        // a step whose end fires a rule is cut back to the condition's
        // crossing (secant on the condition value, which halves the step
        // for a comparison), down to a 1 ns crossing step
        let mut dt = f64::INFINITY;
        let h = c.integ.h[0];
        // about 1 ps (oracle: LTspice lands 1 ps past a V(clk)>0.5 crossing
        // and switches the output 1.5 ps later)
        let hcross = 1e-12f64;
        if h <= hcross * (1.0 + 1e-9) {
            return dt;
        }
        let env1 = EvalEnv {
            time: c.time + h,
            temp: c.p.temp,
            ..Default::default()
        };
        let env0 = EvalEnv {
            time: c.time,
            ..env1
        };
        for d in &self.devs {
            let mut dd = d.clone();
            let Some(i) = dd.fire(x, d.cur, &env1) else {
                continue;
            };
            if dd.rules[i].1 == d.cur {
                continue;
            }
            let sv = dd.values.get(d.cur).copied().unwrap_or(0.0);
            let mut scratch = Scratch::default();
            let c1 = dd.rules[i].2.eval(x, sv, &env1, &mut scratch);
            let c0 = dd.rules[i].2.eval(xp, sv, &env0, &mut scratch);
            if c0 > 0.5 {
                continue; // already true at the start of the step
            }
            let frac = if (c1 - c0).abs() > 0.0 {
                ((0.5 - c0) / (c1 - c0)).clamp(0.0, 1.0)
            } else {
                0.5
            };
            dt = dt.min((frac * h).min(0.9 * h).max(hcross));
            c.reject.set(true);
        }
        dt
    }
}
