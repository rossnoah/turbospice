//! `.machine` state machines (dot-commands.md §6.2), as LTspice runs them
//! (oracle, conformance/circuits/coverage/directives/machine_*):
//!
//! - each `.output (p[, n]) <expr>` is an ideal voltage source from p to n
//!   (ground when n is omitted); no current vector is written for it;
//! - outputs are 0 at the operating point. After every accepted time point
//!   (and at t=0 from the operating point) the rules are checked, wildcard
//!   rules first, and the first true one moves the machine to its new state
//!   (one rule per time point); the outputs are then computed with the new
//!   state and the accepted node voltages and hold until the next accepted
//!   point;
//! - a trial step over which a rule condition that applies in the current
//!   state changes its truth value is rejected and retried with h/8 while
//!   longer than `tripdt` (default 1 ps + 1e-9·t: 1.6 ps at 0.6 ms, 3.6 ps
//!   at 2.6 ms), which pins the rule to the crossing
//!   like LTspice's time grid shows; the step after a rule fired is at most
//!   `tripdt`.

use tspice_netlist::circuit::Element;

use super::{DeviceGroup, param};
use crate::SimError;
use crate::ctx::{LoadCtx, MatrixAlloc, States, UnknownAlloc};
use crate::expr::{CompiledExpr, DepRef, EvalEnv};

/// A dependency of a machine expression.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Dep {
    Unknown(usize),
    State,
}

#[derive(Debug, Clone)]
struct Fun {
    src: tspice_expr::Expr,
    expr: Option<CompiledExpr>,
    deps: Vec<Dep>,
}

impl Fun {
    fn new(src: tspice_expr::Expr) -> Self {
        Fun {
            src,
            expr: None,
            deps: Vec::new(),
        }
    }

    fn compile(&mut self, m: &MatrixAlloc, owner: &str) -> Result<(), SimError> {
        let mut deps: Vec<Dep> = Vec::new();
        let mut resolve = |r: &DepRef| -> Option<u32> {
            let d = match r {
                DepRef::Node(n) => Dep::Unknown(m.node_of(n)?),
                DepRef::Current(f, dev) if f.eq_ignore_ascii_case("i") => {
                    Dep::Unknown(m.branch_of(dev)?)
                }
                DepRef::Ident(n) if n.eq_ignore_ascii_case("state") => Dep::State,
                _ => return None,
            };
            let k = deps.iter().position(|&x| x == d).unwrap_or_else(|| {
                deps.push(d);
                deps.len() - 1
            });
            Some(k as u32)
        };
        let c = CompiledExpr::compile(&self.src, &mut resolve)
            .map_err(|e| SimError::Setup(format!("{owner}: {e}")))?;
        self.expr = Some(c);
        self.deps = deps;
        Ok(())
    }

    fn eval(&self, x: &[f64], state: f64, time: f64) -> f64 {
        let Some(c) = &self.expr else { return 0.0 };
        let vals: Vec<f64> = self
            .deps
            .iter()
            .map(|d| match d {
                Dep::Unknown(u) => x[*u],
                Dep::State => state,
            })
            .collect();
        let env = EvalEnv {
            time,
            ..Default::default()
        };
        c.eval_value(&vals, &env)
    }
}

#[derive(Debug, Clone)]
struct Rule {
    /// State index the rule applies in, `None` for `*`.
    from: Option<usize>,
    to: usize,
    cond: Fun,
    /// Truth value at the last accepted point.
    last: bool,
}

#[derive(Debug, Clone)]
struct Output {
    p: usize,
    n: usize,
    br: usize,
    f: Fun,
    value: f64,
    h: [usize; 4],
}

#[derive(Debug, Clone)]
struct Machine {
    name: String,
    states: Vec<f64>,
    cur: usize,
    rules: Vec<Rule>,
    outs: Vec<Output>,
    /// Given `tripdt` (0: LTspice's default, see [`Machine::trip`]).
    tripdt: f64,
    /// The machine has run at least once in this transient analysis.
    started: bool,
    /// Last operating-point solution (the t=0 point of a transient).
    x0: Vec<f64>,
    trial_time: f64,
    /// Accepted time at which a rule last fired.
    fired_at: Option<f64>,
}

impl Machine {
    /// Crossing step at time `t`: the given `tripdt`, else 1 ps + 1e-9·t
    /// (oracle: coverage/directives/machine_counter, the step after a rule
    /// fires is 1.6005 ps at 0.6005 ms, 2.1005 ps at 1.1005 ms, 3.6005 ps
    /// at 2.6005 ms; crossing steps up to that length are accepted).
    fn trip(&self, t: f64) -> f64 {
        if self.tripdt > 0.0 {
            self.tripdt
        } else {
            1e-12 + 1e-9 * t
        }
    }
    fn state_value(&self) -> f64 {
        self.states.get(self.cur).copied().unwrap_or(0.0)
    }

    /// Check the rules at an accepted point, then recompute the outputs.
    fn step(&mut self, x: &[f64], time: f64) {
        let sv = self.state_value();
        let mut next = None;
        for r in &mut self.rules {
            let applies = r.from.is_none_or(|f| f == self.cur);
            let t = r.cond.eval(x, sv, time) > 0.5;
            r.last = t;
            if applies && t && next.is_none() {
                next = Some(r.to);
            }
        }
        if let Some(n) = next
            && n != self.cur
        {
            self.cur = n;
            self.fired_at = Some(time);
        }
        let sv = self.state_value();
        for o in &mut self.outs {
            o.value = o.f.eval(x, sv, time);
        }
        self.started = true;
    }

    fn reset(&mut self) {
        self.cur = 0;
        self.started = false;
        self.fired_at = None;
        for o in &mut self.outs {
            o.value = 0.0;
        }
    }
}

#[derive(Debug, Default)]
pub struct MachineGroup {
    devs: Vec<Machine>,
}

impl MachineGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        let n = |k: &str| param(e, &[k]).unwrap_or(0.0).max(0.0) as usize;
        let states: Vec<f64> = (0..n("nstate"))
            .map(|i| param(e, &[&format!("state{i}")]).unwrap_or(0.0))
            .collect();
        let mut rules = Vec::new();
        for i in 0..n("nrule") {
            let Some(src) = e.exprs.get(&format!("rule{i}")) else {
                continue;
            };
            let from = param(e, &[&format!("rule{i}from")]).unwrap_or(-1.0);
            rules.push(Rule {
                from: (from >= 0.0).then_some(from as usize),
                to: param(e, &[&format!("rule{i}to")]).unwrap_or(0.0) as usize,
                cond: Fun::new(src.clone()),
                last: false,
            });
        }
        let mut outs = Vec::new();
        for j in 0..n("nout") {
            let (Some(src), Some(&p), Some(&q)) = (
                e.exprs.get(&format!("out{j}")),
                e.nodes.get(2 * j),
                e.nodes.get(2 * j + 1),
            ) else {
                return Err(SimError::Setup(format!("{}: bad .output {j}", e.name)));
            };
            outs.push(Output {
                p: p as usize,
                n: q as usize,
                br: 0,
                f: Fun::new(src.clone()),
                value: 0.0,
                h: [0; 4],
            });
        }
        self.devs.push(Machine {
            name: e.name.clone(),
            states,
            cur: 0,
            rules,
            outs,
            tripdt: param(e, &["tripdt"]).filter(|t| *t > 0.0).unwrap_or(0.0),
            started: false,
            x0: Vec::new(),
            trial_time: 0.0,
            fired_at: None,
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
            for (j, o) in d.outs.iter_mut().enumerate() {
                o.br = a.branch(format!("{}#out{j}", d.name), None);
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            for o in &mut d.outs {
                o.h = [
                    m.entry(o.p, o.br),
                    m.entry(o.n, o.br),
                    m.entry(o.br, o.p),
                    m.entry(o.br, o.n),
                ];
                o.f.compile(m, &d.name)?;
            }
            for r in &mut d.rules {
                r.cond.compile(m, &d.name)?;
            }
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &mut self.devs {
            if !c.is_tran() {
                // operating point: outputs 0, initial state; remember the
                // solution for the first transient point
                d.reset();
                d.x0.clear();
                d.x0.extend_from_slice(c.x);
            } else if !d.started {
                let x0 = std::mem::take(&mut d.x0);
                if x0.len() == c.x.len() {
                    d.step(&x0, 0.0);
                } else {
                    d.step(c.x, 0.0);
                }
                d.x0 = x0;
            }
            d.trial_time = c.time;
            for o in &d.outs {
                c.add(o.h[0], 1.0);
                c.add(o.h[1], -1.0);
                c.add(o.h[2], 1.0);
                c.add(o.h[3], -1.0);
                c.rhs[o.br] += o.value * c.src_factor;
            }
        }
    }
    fn load_ac(&mut self, c: &mut crate::ctx::AcCtx) {
        // outputs are fixed sources: shorts for the small signal
        for d in &self.devs {
            for o in &d.outs {
                c.add_re(o.h[0], 1.0);
                c.add_re(o.h[1], -1.0);
                c.add_re(o.h[2], 1.0);
                c.add_re(o.h[3], -1.0);
            }
        }
    }
    fn accept(&mut self, x: &[f64], _st: &States, time: f64) {
        for d in &mut self.devs {
            d.step(x, time);
        }
    }
    fn step_hint(&self, t: f64) -> f64 {
        self.devs
            .iter()
            .filter(|d| d.fired_at == Some(t))
            .map(|d| d.trip(t))
            .fold(f64::INFINITY, f64::min)
    }
    fn trip_trial(&self, x: &[f64], h: f64) -> bool {
        self.devs.iter().any(|d| {
            // (a 3.8147 ps crossing step is accepted at 2.8015 ms where the
            // step after a firing is 3.8015 ps: the comparison has about 1%
            // slack; fitted, machine_counter)
            if !d.started || h <= d.trip(d.trial_time - h) * 1.01 {
                return false;
            }
            let sv = d.state_value();
            // A rule whose truth changes is located only when that changes
            // the state the machine would go to: a rule turning false may
            // unmask a later rule (oracle: machine_counter, `* S0 V(rst)>0.5`
            // turning false lets `S0 S1 V(clk)>0.5` fire 1.9 ps after the
            // crossing), while a self-loop toggling on a 1 MHz sine, or a
            // rule masked by one, is not located (oracle:
            // coverage/directives/machine_selfloop, LTspice's point count is
            // that of the circuit without those rules)
            let applies = |r: &&Rule| r.from.is_none_or(|f| f == d.cur);
            let old = d.rules.iter().filter(applies).find(|r| r.last);
            let new = d
                .rules
                .iter()
                .filter(applies)
                .find(|r| r.cond.eval(x, sv, d.trial_time) > 0.5);
            old.map_or(d.cur, |r| r.to) != new.map_or(d.cur, |r| r.to)
        })
    }
}
