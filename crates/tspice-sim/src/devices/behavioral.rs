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
//! * `tripdv`/`tripdt` (defaults 1 and 1 µs; oracle, answers.md "B-source
//!   step control"): a trial step longer than tripdt over which the output
//!   moves more than tripdv is retried, and the next step is planned from the
//!   last accepted change (see [`DeviceGroup::trip_trial`] and
//!   [`DeviceGroup::trip_plan`]).

use num_complex::Complex64;
use tspice_expr::Expr;
use tspice_netlist::circuit::{Element, ElementKind};
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, States, TruncCtx,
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
    /// Step control of `B` sources (`tripdv`/`tripdt`, see
    /// [`DeviceGroup::trip_trial`]); `None` for E/F/G/H `value=` forms.
    trip: Option<(f64, f64)>,
    /// Output value at the last two accepted time points.
    vacc: Option<(f64, f64)>,
    /// `ic=` of a `V=`/`I=` B source (see [`BehavioralGroup::ic_weight`]).
    ic: Option<f64>,
    /// `tripdv` or `tripdt` given on the instance: its step control is
    /// LTspice's only (no transition location, see [`transition_step`]).
    trip_explicit: bool,
    /// `val`, `grad` and `dvals` hold a linearization (for the device
    /// convergence test in `load`).
    lin_ok: bool,
}

#[derive(Debug, Default)]
pub struct BehavioralGroup {
    devs: Vec<Behav>,
    /// Scratch for the transition check in `trunc` (expression buffers and
    /// the interpolated dependency values).
    tscratch: std::cell::RefCell<(Scratch, Vec<f64>)>,
    /// A transient analysis is set up (`ic=` applies), with this maximum
    /// step.
    ic_hmax: Option<f64>,
    /// `ic=` suspended (the engine's "found by inspection" probe).
    ic_off: bool,
}

impl BehavioralGroup {
    /// Weight of `ic=` in a B source's output (oracle, coverage/elements/
    /// b_ic_ddt and re/docs/spec/answers.md "B-source ic="): the output is
    /// `ic` at the transient's operating point and up to t1 = 5e-4*hmax,
    /// then blends linearly into the expression until t2 = 1.5e-3*hmax
    /// (`.tran 0 3u 0 10n`: 0.25 up to 5 ps, 86% of the way back at
    /// 6.4 ps, gone at 15 ps).
    fn ic_weight(&self, tran: bool, time: f64) -> f64 {
        let Some(hmax) = self.ic_hmax else { return 0.0 };
        if self.ic_off {
            return 0.0;
        }
        if !tran {
            return 1.0;
        }
        let (t1, t2) = (5e-4 * hmax, 1.5e-3 * hmax);
        ((t2 - time) / (t2 - t1)).clamp(0.0, 1.0)
    }
}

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
        // LTspice defaults (oracle, re/docs/spec/answers.md "B-source step
        // control"): tripdv = 1 (V or A), tripdt = 1 us.
        let trip = (e.kind == ElementKind::Behavioral).then(|| {
            (
                param(e, &["tripdv"]).filter(|v| *v > 0.0).unwrap_or(1.0),
                param(e, &["tripdt"]).filter(|v| *v > 0.0).unwrap_or(1e-6),
            )
        });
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
            trip,
            vacc: None,
            ic: if matches!(form, Form::V | Form::I) && e.kind == ElementKind::Behavioral {
                param(e, &["ic"])
            } else {
                None
            },
            trip_explicit: param(e, &["tripdv"]).is_some() || param(e, &["tripdt"]).is_some(),
            lin_ok: false,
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

/// A step's change of the source must exceed this many times
/// 10·(reltol·|value| + abstol) to be checked for a transition.
const TRANSITION_MIN: f64 = 10.0;

/// Samples per trial step in the transition check.
const TRANSITION_SAMPLES: usize = 16;

/// A step holds a transition when more than this share of the source's
/// variation falls in one sample interval (a square or cubic law puts at
/// most 12 % or 18 % there, an exponential only once it grows 100x within
/// the step).
const TRANSITION_SHARE: f64 = 0.25;

/// A step also holds a transition when the source strays from the straight
/// line between the step's end values by more than this share of its
/// variation (a square law strays by 0.25 at most).
const TRANSITION_BEND: f64 = 0.3;

/// Transition location for comparator-like sources, beyond LTspice.
///
/// A `V=`/`I=` source such as `0.5+0.5*tanh(200*(V(a)-V(b)))` switches in a
/// fraction of a nanosecond. The truncation-error estimate of the charges it
/// drives does not see *when* inside a step that happened, so a long step
/// across the switching instant moves the edge by up to the step size, a
/// different amount at every edge. In a closed loop that timing noise
/// becomes low-frequency wander: the showcase synchronous buck's output
/// ripple at default settings was 7.36 mV against a converged 5.29 mV, with
/// every single cycle right (5.2-5.4 mV) and the level drifting; it is
/// 5.36 mV with this check.
///
/// The check treats such a source like a switch (see the `SW` event
/// location): the dependencies are interpolated linearly across the trial
/// step and the expression is sampled at `TRANSITION_SAMPLES` points. When
/// more than `TRANSITION_SHARE` of the source's total variation over the
/// step falls in one sample interval, the step is rejected and retried up
/// to the start of that interval, so the transition is crossed in short
/// steps; when it is spread over the step, monotone, but strays from the
/// straight line between the end values by more than `TRANSITION_BEND` of
/// its change, the step is halved. Steps down to `min(1 ns, dTmax/100)` (the switch crossing step)
/// are accepted. Smooth sources (a sine, a square law) never trigger it:
/// their variation is spread over the samples. Sources with time functions
/// (`ddt`, `idt`, `delay`...), device-current probes or the `R=`/`P=` laws
/// are skipped, and so are sources with an explicit `tripdv`/`tripdt` (their
/// step control is the one asked for). `TSPICE_NO_TRANSITION=1` turns it
/// off.
fn transition_step(
    devs: &[Behav],
    scratch: &std::cell::RefCell<(Scratch, Vec<f64>)>,
    c: &TruncCtx,
    x: &[f64],
    xp: &[f64],
) -> f64 {
    let h = c.integ.h[0];
    let hcross = (1e-9f64).min(c.hmin * 100.0);
    if h <= hcross * (1.0 + 1e-9) || c.p.no_transition {
        return f64::INFINITY;
    }
    let mut guard = scratch.borrow_mut();
    let (s, vals) = &mut *guard;
    let mut dt = f64::INFINITY;
    for d in devs {
        if !matches!(d.form, Form::V | Form::I) || d.trip_explicit {
            continue;
        }
        let Some(expr) = &d.expr else { continue };
        if expr.has_dynamic() || d.deps.iter().any(|s| matches!(s, Src::Probe(_))) {
            continue;
        }
        let dep = |s: &Src, v: &[f64]| match *s {
            Src::X(u) => v[u],
            Src::Probe(_) => 0.0,
        };
        let eval_at = |th: f64, vals: &mut Vec<f64>, s: &mut Scratch| -> f64 {
            vals.clear();
            vals.extend(d.deps.iter().map(|k| {
                let (a, b) = (dep(k, xp), dep(k, x));
                a + (b - a) * th
            }));
            let env = EvalEnv {
                time: c.time + h * th,
                temp: c.p.temp,
                h,
                smallsig: false,
                noise: false,
            };
            expr.eval_value_with(vals, &env, s)
        };
        let f0 = eval_at(0.0, vals, s);
        let f1 = eval_at(1.0, vals, s);
        if !f0.is_finite() || !f1.is_finite() {
            continue;
        }
        let abs = if d.form == Form::V {
            c.p.vntol
        } else {
            c.p.abstol
        };
        let tol = 10.0 * (c.p.reltol * f0.abs().max(f1.abs()) + abs);
        let df = f1 - f0;
        // a comparator moves its output by a good part of its level; a
        // kink that moves it by a few percent is not a transition (the
        // LT3007 regulator's G6 bends by 2.3% at 9 ms: shortening that
        // 1 ms step moved the start-up edge at 180 ms by 30 us)
        if df.abs() <= TRANSITION_MIN * tol {
            continue;
        }
        // Cheap pre-check for sources that do not depend on time: a source
        // that is close to linear over the step (its linearization at the
        // trial point reproduces the start value) has no transition in it.
        if !expr.uses_time() && d.grad.len() == d.deps.len() {
            let lin = d
                .deps
                .iter()
                .zip(&d.grad)
                .map(|(k, g)| g * (dep(k, xp) - dep(k, x)))
                .sum::<f64>();
            if lin.is_finite() && (f0 - (f1 + lin)).abs() <= 0.25 * df.abs() {
                continue;
            }
        }
        let n = TRANSITION_SAMPLES;
        let mut prev = f0;
        let mut tv = 0.0f64;
        let (mut kmax, mut mmax) = (0usize, 0.0f64);
        let mut bend = 0.0f64;
        for k in 1..=n {
            let th = k as f64 / n as f64;
            let f = if k == n { f1 } else { eval_at(th, vals, s) };
            let m = (f - prev).abs();
            if !m.is_finite() {
                tv = 0.0;
                break;
            }
            tv += m;
            if m > mmax {
                mmax = m;
                kmax = k - 1;
            }
            bend = bend.max((f - f0 - th * df).abs());
            prev = f;
        }
        if tv <= tol {
            continue;
        }
        let want = if mmax > TRANSITION_SHARE * tv {
            // land at the start of the interval holding the transition (or
            // cross it in a sixteenth of the step when it starts right away)
            if kmax > 0 {
                h * kmax as f64 / n as f64
            } else {
                h / n as f64
            }
        } else if tv <= 1.001 * df.abs() && bend > TRANSITION_BEND * tv {
            // a (monotone) transition spread over the step but far from the
            // straight line the output points draw (a step from its middle
            // into saturation): halve the step
            0.5 * h
        } else {
            continue;
        };
        dt = dt.min(want.max(hcross));
        c.reject.set(true);
    }
    dt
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
    fn trip_trial(&self, _x: &[f64], h: f64) -> bool {
        self.devs.iter().any(|d| {
            let (Some((tdv, tdt)), Some((v0, _))) = (d.trip, d.vacc) else {
                return false;
            };
            h > tdt * (1.0 + 1e-9) && (d.val - v0).abs() > tdv
        })
    }
    fn trip_plan(&self, intent: f64, h_prev: f64) -> f64 {
        // the first tripping source in netlist order sets the step (oracle:
        // a source with tripdt=0.5u listed after one with 1u only gets its
        // step when the first one does not trip)
        for d in &self.devs {
            let (Some((tdv, tdt)), Some((v0, v1))) = (d.trip, d.vacc) else {
                continue;
            };
            if (v0 - v1).abs() * intent / h_prev >= 0.5 * tdv * (1.0 - 1e-9) {
                return tdt;
            }
        }
        f64::INFINITY
    }
    fn trunc(&self, c: &TruncCtx, x: &[f64], xp: &[f64]) -> f64 {
        transition_step(&self.devs, &self.tscratch, c, x, xp)
    }
    fn load(&mut self, c: &mut LoadCtx) {
        let env = EvalEnv {
            time: c.time,
            temp: c.p.temp,
            h: c.integ.map(|i| i.h[0]).unwrap_or(0.0),
            smallsig: c.p.smallsig,
            noise: c.p.noise_an,
        };
        let w_ic = self.ic_weight(c.is_tran(), c.time);
        for d in &mut self.devs {
            // SPICE3-style device convergence test (like DIOconvTest's
            // `cdhat`): the current predicted by the previous linearization
            // must match the current at the new iterate. Without it Newton
            // stops on the node-voltage test while a steep source (a
            // softplus shunt with a 30 uV knee, 5 S beyond it) still misses
            // KCL by tens of uA: `Iz 0 k 1u` into library/sub/LM4040-2.5.sub
            // stopped at V(k) = 2.49999 V with 59 uA in the B sources
            // (LTspice 2.112 V, KCL).
            let check = d.lin_ok
                && w_ic == 0.0
                && c.init != InitMode::Junction
                && matches!(d.form, Form::I | Form::R | Form::P)
                && d.deps.iter().all(|s| matches!(s, Src::X(_)))
                && d.expr.as_ref().is_some_and(|e| !e.has_dynamic());
            let ihat = if check {
                let mut i = d.val;
                for (k, s) in d.deps.iter().enumerate() {
                    if let Src::X(u) = *s {
                        i += d.grad[k] * (c.x[u] - d.dvals[k]);
                    }
                }
                i
            } else {
                f64::NAN
            };
            d.eval(c.x, c.probes, &env);
            d.lin_ok = true;
            if ihat.is_finite() && !c.current_converged(ihat, d.val) {
                c.noncon += 1;
            }
            if let Some(ic) = d.ic
                && w_ic > 0.0
            {
                d.val = w_ic * ic + (1.0 - w_ic) * d.val;
                for g in d.grad.iter_mut() {
                    *g *= 1.0 - w_ic;
                }
            }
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
    fn accept(&mut self, _x: &[f64], _st: &States, time: f64) {
        for d in &mut self.devs {
            if let Some(e) = &d.expr
                && e.has_dynamic()
            {
                e.accept(&mut d.scratch, time);
            }
            d.prev_val = d.val;
            // output at the last two accepted points (trip control)
            if d.trip.is_some() {
                let v = d.val;
                d.vacc = Some((v, d.vacc.map_or(v, |(v0, _)| v0)));
            }
        }
    }
    fn time_hints(&self) -> (f64, f64) {
        (f64::INFINITY, f64::INFINITY)
    }
    fn resolve_tran(&mut self, hmax: f64, _tstop: f64) {
        self.ic_hmax = self.devs.iter().any(|d| d.ic.is_some()).then_some(hmax);
    }
    fn suspend_ics(&mut self, off: bool) -> bool {
        self.ic_off = off;
        self.ic_hmax.is_some()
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
