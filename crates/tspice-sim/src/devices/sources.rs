//! Independent voltage and current sources.

use num_complex::Complex64;
use tspice_netlist::circuit::{Element, SourceSpec};
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, States, TruncCtx,
    UnknownAlloc, dev_display,
};
use crate::expr::{CompiledExpr, DepRef};
use crate::waveform::Waveform;

fn ac_phasor(e: &Element) -> Complex64 {
    match &e.ac {
        Some(ac) => Complex64::from_polar(ac.mag, ac.phase_deg.to_radians()),
        None => match param(e, &["acmag", "ac"]) {
            Some(m) => Complex64::from_polar(m, param(e, &["acphase"]).unwrap_or(0.0).to_radians()),
            None => Complex64::new(0.0, 0.0),
        },
    }
}

fn waveform_of(e: &Element) -> Result<Waveform, SimError> {
    if let Some(path) = e.extra.iter().find_map(|x| x.strip_prefix("wavefile=")) {
        let chan = param(e, &["chan"]).unwrap_or(0.0).max(0.0) as usize;
        let bytes = std::fs::read(path)
            .map_err(|_| SimError::Setup(format!("{}: Could not open wavefile.", e.name)))?;
        let (rate, samples) = crate::wav::read_channel(&bytes, chan)
            .map_err(|m| SimError::Setup(format!("{}: {path}: {m}", e.name)))?;
        return Ok(Waveform::Wave {
            dt: 1.0 / rate,
            samples: std::sync::Arc::new(samples),
        });
    }
    let spec = match &e.source {
        Some(s) => s.clone(),
        None => SourceSpec::Dc(param(e, &["dc", "value", "v", "i"]).unwrap_or(0.0)),
    };
    let mut w =
        Waveform::from_spec(&spec).map_err(|m| SimError::Setup(format!("{}: {m}", e.name)))?;
    if let Waveform::Pulse { halfsine, .. } = &mut w {
        *halfsine = e.flags.iter().any(|f| f == "halfsine");
    }
    Ok(w)
}

#[derive(Debug, Clone)]
struct VSource {
    name: String,
    a: usize,
    b: usize,
    br: usize,
    wave: Waveform,
    dc_override: Option<f64>,
    ac: Complex64,
    rser: f64,
    cpar: f64,
    qpar: usize,
    hkcl: [usize; 4],
    hbb: usize,
    hab: [usize; 4],
    trig: Option<Trigger>,
}

/// `Trigger=` (elements.md §20.9; oracle, answers.md "Source Trigger="):
/// evaluated at every accepted time point; a false->true transition at
/// the accepted time `t0` restarts the waveform as `w(t - t0)` from the
/// next point on; while false the source holds `w(0)`.
#[derive(Debug, Clone)]
struct Trigger {
    src: tspice_expr::Expr,
    expr: Option<crate::expr::CompiledExpr>,
    deps: Vec<usize>,
    vals: Vec<f64>,
    on: bool,
    t0: f64,
    /// `tripdv`/`tripdt` (when either is given; defaults 1 and 1 us like a B
    /// source). Oracle runs (answers.md "Trigger= step control"):
    /// * a trial step longer than tripdt over which the expression's value
    ///   moves by more than tripdv is rejected and retried with h/8
    ///   (`Trigger=V(t)>0.5`: the 0->1 change);
    /// * after an accepted point the B-source planning rule applies with the
    ///   distance to the 0.5 threshold in place of tripdv: the next step is
    ///   tripdt when `|dv|·I/h_prev >= |0.5 − v|/2` while the value moves
    ///   towards 0.5 (`Trigger=V(t)` on a ramp: tripdt steps ever more often
    ///   as V(t) nears 0.5; tripdv has no effect there; none once V(t) is
    ///   past 0.5).
    ///
    /// Without them the trigger does not affect the time step.
    trip: Option<(f64, f64)>,
    /// Expression value and time at the last two accepted points.
    acc: Option<((f64, f64), (f64, f64))>,
    /// Time of the last load (the trial point).
    trial_time: f64,
    /// The corner the source had scheduled when the trigger turned it off,
    /// for the next step only (see `accept`).
    pending_bp: f64,
}

impl Trigger {
    fn value(&self, vals: &mut [f64], x: &[f64], time: f64) -> f64 {
        let Some(c) = &self.expr else { return 0.0 };
        for (v, &d) in vals.iter_mut().zip(&self.deps) {
            *v = x[d];
        }
        let env = crate::expr::EvalEnv {
            time,
            ..Default::default()
        };
        c.eval_value(vals, &env)
    }
    fn eval(&mut self, x: &[f64], time: f64) -> bool {
        let mut vals = std::mem::take(&mut self.vals);
        let v = self.value(&mut vals, x, time);
        self.vals = vals;
        v > 0.5
    }
}

#[derive(Debug, Default)]
pub struct VSourceGroup {
    devs: Vec<VSource>,
}

impl VSourceGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        self.devs.push(VSource {
            name: e.name.clone(),
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            br: 0,
            wave: waveform_of(e)?,
            dc_override: None,
            ac: ac_phasor(e),
            rser: param(e, &["rser"]).unwrap_or(0.0),
            cpar: param(e, &["cpar"]).unwrap_or(0.0),
            qpar: 0,
            hkcl: [0; 4],
            hbb: 0,
            hab: [0; 4],
            trig: e.exprs.get("trigger").map(|x| Trigger {
                src: x.clone(),
                expr: None,
                deps: Vec::new(),
                vals: Vec::new(),
                on: false,
                t0: 0.0,
                trip: (param(e, &["tripdv"]).is_some() || param(e, &["tripdt"]).is_some()).then(
                    || {
                        (
                            param(e, &["tripdv"]).filter(|v| *v > 0.0).unwrap_or(1.0),
                            param(e, &["tripdt"]).filter(|v| *v > 0.0).unwrap_or(1e-6),
                        )
                    },
                ),
                acc: None,
                trial_time: 0.0,
                pending_bp: f64::INFINITY,
            }),
        });
        Ok(())
    }
}

impl VSource {
    /// Local waveform time (trigger offset), `None` while not triggered.
    fn local(&self, t: f64) -> Option<f64> {
        match &self.trig {
            Some(tr) if !tr.on => None,
            Some(tr) => Some(t - tr.t0),
            None => Some(t),
        }
    }
    /// Next corner of the waveform after `t` in circuit time.
    fn next_bp(&self, t: f64) -> f64 {
        match &self.trig {
            None => self.wave.next_breakpoint(t),
            Some(tr) if tr.on => self.wave.next_breakpoint_triggered(t - tr.t0) + tr.t0,
            Some(tr) if tr.pending_bp > t => tr.pending_bp,
            Some(_) => f64::INFINITY,
        }
    }
    fn value(&self, c: &LoadCtx) -> f64 {
        let v = if c.is_tran() {
            self.wave.value(self.local(c.time).unwrap_or(0.0))
        } else {
            self.dc_override.unwrap_or_else(|| self.wave.dc_value())
        };
        v * c.src_factor
    }
}

impl DeviceGroup for VSourceGroup {
    fn kind(&self) -> &'static str {
        "V"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.br = a.branch(format!("I({})", dev_display(&d.name)), Some(&d.name));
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
            if d.cpar != 0.0 {
                d.hab = m.conductance(d.a, d.b);
            }
            if let Some(tr) = &mut d.trig {
                let mut deps: Vec<usize> = Vec::new();
                let mut resolve = |r: &DepRef| -> Option<u32> {
                    let u = match r {
                        DepRef::Node(n) => m.node_of(n)?,
                        DepRef::Current(f, dev) if f.eq_ignore_ascii_case("i") => {
                            m.branch_of(dev)?
                        }
                        _ => return None,
                    };
                    let k = deps.iter().position(|&x| x == u).unwrap_or_else(|| {
                        deps.push(u);
                        deps.len() - 1
                    });
                    Some(k as u32)
                };
                let c = CompiledExpr::compile(&tr.src, &mut resolve)
                    .map_err(|e| SimError::Setup(format!("{}: trigger: {e}", d.name)))?;
                tr.expr = Some(c);
                tr.vals = vec![0.0; deps.len()];
                tr.deps = deps;
            }
        }
        Ok(())
    }
    fn trip_trial(&self, x: &[f64], h: f64) -> bool {
        self.devs.iter().any(|d| {
            let Some(tr) = &d.trig else { return false };
            let (Some((tdv, tdt)), Some(((v0, _), _))) = (tr.trip, tr.acc) else {
                return false;
            };
            let mut vals = tr.vals.clone();
            h > tdt * (1.0 + 1e-9) && (tr.value(&mut vals, x, tr.trial_time) - v0).abs() > tdv
        })
    }
    fn trip_plan(&self, intent: f64, h_prev: f64) -> f64 {
        // the B-source rule with the distance to the 0.5 threshold in place
        // of tripdv, while the value moves towards it
        for d in &self.devs {
            let Some(tr) = &d.trig else { continue };
            let (Some((_, tdt)), Some(((v0, _), (v1, _)))) = (tr.trip, tr.acc) else {
                continue;
            };
            let towards = (0.5 - v0) * (v0 - v1) > 0.0;
            if towards && (v0 - v1).abs() * intent / h_prev >= 0.5 * (0.5 - v0).abs() * (1.0 - 1e-9)
            {
                return tdt;
            }
        }
        f64::INFINITY
    }
    fn accept(&mut self, x: &[f64], _st: &States, time: f64) {
        for d in &mut self.devs {
            if let Some(tr) = &mut d.trig {
                if tr.trip.is_some() {
                    let mut vals = std::mem::take(&mut tr.vals);
                    let v = tr.value(&mut vals, x, time);
                    tr.vals = vals;
                    tr.acc = Some(((v, time), tr.acc.map_or((v, time), |(a0, _)| a0)));
                }
                let on = tr.eval(x, time);
                // The step right after the trigger turns the source off still
                // stops at the corner the source had scheduled (oracle,
                // coverage/elements/v_trigger: off at a PULSE's fall start, a
                // point at the fall end 10 ns later follows; a corner further
                // away than that step is not visited).
                tr.pending_bp = if !on && tr.on {
                    d.wave.next_breakpoint_triggered(time - tr.t0) + tr.t0
                } else {
                    f64::INFINITY
                };
                if on && !tr.on {
                    tr.t0 = time;
                }
                tr.on = on;
            }
        }
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &mut self.devs {
            if let Some(tr) = &mut d.trig {
                tr.trial_time = c.time;
            }
            if !c.is_tran()
                && let Some(tr) = &mut d.trig
            {
                // state at the operating point (time 0)
                tr.on = tr.eval(c.x, 0.0);
                tr.t0 = 0.0;
                tr.pending_bp = f64::INFINITY;
            }
            c.add(d.hkcl[0], 1.0);
            c.add(d.hkcl[1], -1.0);
            c.add(d.hkcl[2], 1.0);
            c.add(d.hkcl[3], -1.0);
            if d.rser != 0.0 {
                c.add(d.hbb, -d.rser);
            }
            let v = d.value(c);
            c.rhs[d.br] += v;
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
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            c.add_re(d.hkcl[0], 1.0);
            c.add_re(d.hkcl[1], -1.0);
            c.add_re(d.hkcl[2], 1.0);
            c.add_re(d.hkcl[3], -1.0);
            if d.rser != 0.0 {
                c.add_re(d.hbb, -d.rser);
            }
            if d.cpar != 0.0 {
                c.stamp_c(&d.hab, d.cpar);
            }
            c.rhs[d.br] += d.ac;
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        // Rser is a noisy resistor (oracle: `v(V1)` appears, also for the
        // .noise input source)
        for d in &self.devs {
            if d.rser > 0.0 {
                out.push(NoiseSrc {
                    dev: d.name.clone(),
                    part: "",
                    port: NoisePort::Branch(d.br),
                    psd: 4.0 * c.kt() * d.rser,
                });
            }
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            if d.cpar != 0.0 {
                dt = dt.min(c.charge_step(d.qpar));
            }
        }
        dt
    }
    fn next_breakpoint(&self, t: f64) -> f64 {
        self.devs
            .iter()
            .filter(|d| !d.wave.soft_corners())
            .map(|d| d.next_bp(t))
            .fold(f64::INFINITY, f64::min)
    }
    fn next_corner(&self, t: f64) -> f64 {
        self.devs
            .iter()
            .filter(|d| d.wave.soft_corners())
            .map(|d| d.next_bp(t))
            .fold(f64::INFINITY, f64::min)
    }
    fn step_hint(&self, t: f64) -> f64 {
        // in the source's local time; none while a trigger holds it off
        self.devs
            .iter()
            .map(|d| d.local(t).map_or(f64::INFINITY, |l| d.wave.step_hint(l)))
            .fold(f64::INFINITY, f64::min)
    }
    fn time_hints(&self) -> (f64, f64) {
        // no step limit from curved waveforms: LTspice samples a SINE/SFFM
        // only as its LTE requires (oracle: 19.5 us steps for 5 kHz at
        // Tstop/1024, 11.5 us for an SFFM with 6.5 kHz content)
        let f = self
            .devs
            .iter()
            .map(|d| d.wave.min_feature())
            .fold(f64::INFINITY, f64::min);
        (f, f64::INFINITY)
    }
    fn resolve_tran(&mut self, hmax: f64, tstop: f64) {
        for d in &mut self.devs {
            d.wave.resolve_tran(hmax, tstop);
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
    // I(V) is the terminal current: the Cpar current is included (oracle,
    // coverage/elements/v_rser_cpar_tran).
    fn eval_outputs(&self, x: &[f64], st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            let mut i = x[d.br];
            if d.cpar != 0.0 {
                i += st.s[0][d.qpar + 1];
            }
            out.push(i);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], omega: f64, out: &mut Vec<Complex64>) {
        let j = Complex64::new(0.0, omega);
        for d in &self.devs {
            out.push(x[d.br] + (x[d.a] - x[d.b]) * (j * d.cpar));
        }
    }
    fn set_dc_override(&mut self, name: &str, value: Option<f64>) -> bool {
        for d in &mut self.devs {
            if d.name.eq_ignore_ascii_case(name) {
                d.dc_override = value;
                return true;
            }
        }
        false
    }
    fn dc_value_of(&self, name: &str) -> Option<f64> {
        self.devs
            .iter()
            .find(|d| d.name.eq_ignore_ascii_case(name))
            .map(|d| d.dc_override.unwrap_or_else(|| d.wave.dc_value()))
    }
}

// ------------------------------------------------------------ current source

#[derive(Debug, Clone)]
struct ISource {
    name: String,
    a: usize,
    b: usize,
    wave: Waveform,
    dc_override: Option<f64>,
    ac: Complex64,
    /// Last value (for output).
    last: f64,
    /// `load` flag: dissipative source (see [`load_curve`]).
    load: bool,
    hab: [usize; 4],
    /// Small-signal conductance at the operating point (`load`).
    gload: f64,
}

/// `load` flag characteristic (oracle, answers.md "Current source load"):
/// `I = max(I0, 0)·f(V)`, V = V(n+,n-), with f = 1 above 0.5 V,
/// `1-(1-2V)²` between 0 and 0.5 V and `4V` below 0 (an Ohmic
/// `0.25/I0` Ω). Returns (f, df/dV).
fn load_curve(v: f64) -> (f64, f64) {
    if v >= 0.5 {
        (1.0, 0.0)
    } else if v >= 0.0 {
        let u = 1.0 - 2.0 * v;
        (1.0 - u * u, 4.0 * u)
    } else {
        (4.0 * v, 4.0)
    }
}

#[derive(Debug, Default)]
pub struct ISourceGroup {
    devs: Vec<ISource>,
}

impl ISourceGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        self.devs.push(ISource {
            name: e.name.clone(),
            a: e.nodes[0] as usize,
            b: e.nodes[1] as usize,
            wave: waveform_of(e)?,
            dc_override: None,
            ac: ac_phasor(e),
            last: 0.0,
            load: super::has_flag(e, "load"),
            hab: [0; 4],
            gload: 0.0,
        });
        Ok(())
    }
}

impl DeviceGroup for ISourceGroup {
    fn kind(&self) -> &'static str {
        "I"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if d.load {
                d.hab = m.conductance(d.a, d.b);
            }
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &mut self.devs {
            let v = if c.is_tran() {
                d.wave.value(c.time)
            } else {
                d.dc_override.unwrap_or_else(|| d.wave.dc_value())
            };
            if d.load {
                let i0 = (v * c.src_factor).max(0.0);
                let vab = c.x[d.a] - c.x[d.b];
                let (f, df) = load_curve(vab);
                let i = i0 * f;
                let g = i0 * df;
                d.last = i;
                if !c.is_tran() {
                    d.gload = g;
                }
                c.stamp_g(&d.hab, g);
                c.stamp_i(d.a, d.b, i - g * vab);
                continue;
            }
            d.last = if c.is_tran() { v * c.src_factor } else { v };
            c.stamp_i(d.a, d.b, v * c.src_factor);
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            if d.load && d.gload != 0.0 {
                c.stamp_g(&d.hab, d.gload);
            }
            c.rhs[d.a] -= d.ac;
            c.rhs[d.b] += d.ac;
        }
    }
    fn next_breakpoint(&self, t: f64) -> f64 {
        self.devs
            .iter()
            .filter(|d| !d.wave.soft_corners())
            .map(|d| d.wave.next_breakpoint(t))
            .fold(f64::INFINITY, f64::min)
    }
    fn next_corner(&self, t: f64) -> f64 {
        self.devs
            .iter()
            .filter(|d| d.wave.soft_corners())
            .map(|d| d.wave.next_breakpoint(t))
            .fold(f64::INFINITY, f64::min)
    }
    fn step_hint(&self, t: f64) -> f64 {
        self.devs
            .iter()
            .map(|d| d.wave.step_hint(t))
            .fold(f64::INFINITY, f64::min)
    }
    fn time_hints(&self) -> (f64, f64) {
        // no step limit from curved waveforms: LTspice samples a SINE/SFFM
        // only as its LTE requires (oracle: 19.5 us steps for 5 kHz at
        // Tstop/1024, 11.5 us for an SFFM with 6.5 kHz content)
        let f = self
            .devs
            .iter()
            .map(|d| d.wave.min_feature())
            .fold(f64::INFINITY, f64::min);
        (f, f64::INFINITY)
    }
    fn resolve_tran(&mut self, hmax: f64, tstop: f64) {
        for d in &mut self.devs {
            d.wave.resolve_tran(hmax, tstop);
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
    fn eval_outputs(&self, _x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            out.push(d.last);
        }
    }
    fn eval_outputs_ac(&self, _x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            out.push(d.ac);
        }
    }
    fn set_dc_override(&mut self, name: &str, value: Option<f64>) -> bool {
        for d in &mut self.devs {
            if d.name.eq_ignore_ascii_case(name) {
                d.dc_override = value;
                return true;
            }
        }
        false
    }
    fn dc_value_of(&self, name: &str) -> Option<f64> {
        self.devs
            .iter()
            .find(|d| d.name.eq_ignore_ascii_case(name))
            .map(|d| d.dc_override.unwrap_or_else(|| d.wave.dc_value()))
    }
}
