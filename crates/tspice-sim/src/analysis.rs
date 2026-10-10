//! Analyses: `.op`, `.dc`, `.tran`, `.ac`, `.tf`.

use num_complex::Complex64;
use tspice_netlist::circuit::{Analysis, DcSweep, FlatCircuit, OutputVar, Sweep};
use tspice_sparse::LuSolver;
use tspice_wave::dataset::{AnalysisKind, Columns, Dataset, Run, VarKind, Variable};

use crate::ctx::{Integ, Method};
use crate::engine::{Engine, NewtonCtl, NewtonFail, OpMethod};
use crate::output::{OutPlan, RealCollector};
use crate::{SimError, SimOptions};

pub fn run(ckt: &FlatCircuit, an: &Analysis, opts: &SimOptions) -> Result<Dataset, SimError> {
    let mut eng = Engine::new(ckt)?;
    set_analysis_flags(&mut eng, an);
    let r = run_analysis(ckt, &mut eng, an, opts);
    crate::stats::record(&eng);
    let mut ds = r?;
    for g in eng.groups.iter_mut() {
        let w = g.take_warnings();
        eng.warnings.extend(w);
    }
    for w in &eng.warnings {
        ds.meta.push(("Warning".into(), w.clone()));
    }
    if !eng.mixed_nets.is_empty() {
        // nodes that are both analog (an element is on them) and a digital
        // net: a probe of such a net plots its voltage, not the logic
        ds.meta.push(("MixedNets".into(), eng.mixed_nets.join(" ")));
    }
    Ok(ds)
}

/// B-source `smallsig()` / `noise()` follow the analysis being run (its
/// operating point included; oracle).
pub fn set_analysis_flags(eng: &mut Engine, an: &Analysis) {
    eng.p.smallsig = matches!(an, Analysis::Ac { .. } | Analysis::Noise { .. });
    eng.p.noise_an = matches!(an, Analysis::Noise { .. });
}

fn run_analysis(
    ckt: &FlatCircuit,
    eng: &mut Engine,
    an: &Analysis,
    opts: &SimOptions,
) -> Result<Dataset, SimError> {
    match an {
        Analysis::Op => op(ckt, eng, true),
        Analysis::Dc { sweeps } => dc(ckt, eng, sweeps, opts),
        &Analysis::Tran {
            tstep,
            tstop,
            tstart,
            tmaxstep,
            uic,
            startup,
            steady,
        } => {
            let detector = steady_state_check(ckt, steady)?;
            tran(
                ckt,
                eng,
                TranSpec {
                    tstep,
                    tstop,
                    tstart,
                    tmaxstep,
                    uic,
                    startup,
                    steady: detector,
                },
                opts,
            )
        }
        &Analysis::Fra {
            tstep,
            tstop,
            tstart,
            tmaxstep,
            uic,
            startup,
        } => {
            let an = crate::devices::fra::analyzers(ckt)?;
            if an.iter().all(|a| !a.params.enabled) {
                return Err(SimError::Setup(
                    ".FRA requires at least one enabled fra device.".into(),
                ));
            }
            let end = an
                .iter()
                .filter(|a| a.params.enabled)
                .filter_map(|a| a.schedule.last().map(|s| s.end))
                .fold(0.0, f64::max);
            let mut lines = Vec::new();
            for a in an.iter().filter(|a| a.params.enabled) {
                for s in &a.schedule {
                    lines.push((
                        "Fra".to_string(),
                        format!(
                            "FRA {} - Simultaneous frequencies [{}] Hz applied from time {} to {} sec",
                            a.name,
                            s.tones
                                .iter()
                                .map(|t| tspice_wave::cfmt::g(t.0, 6))
                                .collect::<Vec<_>>()
                                .join(", "),
                            tspice_wave::cfmt::g(s.start, 6),
                            tspice_wave::cfmt::g(s.end, 6)
                        ),
                    ));
                }
            }
            let mut ds = tran(
                ckt,
                eng,
                TranSpec {
                    tstep,
                    tstop: tstop.unwrap_or(end),
                    tstart,
                    tmaxstep,
                    uic,
                    startup,
                    steady: false,
                },
                opts,
            )?;
            lines.append(&mut ds.meta);
            ds.meta = lines;
            Ok(ds)
        }
        Analysis::Ac { sweep } => ac(ckt, eng, sweep, opts),
        Analysis::Tf {
            output,
            input_source,
        } => tf(ckt, eng, output, input_source),
        Analysis::Noise {
            output,
            input_source,
            sweep,
        } => noise(ckt, eng, *output, input_source, sweep, opts),
    }
}

/// `.tran ... steady` / `step`: LTspice needs a stepped load for `step`
/// and a steady-state detector (an OTA A-device with `EAclk`, as in ADI's
/// SMPS macromodels) for both; otherwise nothing is simulated (oracle,
/// re/docs/spec/answers.md). Returns whether the detector is in use.
///
/// The detection itself is in `crate::steady`.
fn steady_state_check(ckt: &FlatCircuit, steady: bool) -> Result<bool, SimError> {
    use tspice_netlist::circuit::ElementKind;
    let step = ckt.options.other.contains_key("tran_step");
    if !steady && !step {
        return Ok(false);
    }
    if step
        && !ckt
            .elements
            .iter()
            .any(|e| e.kind == ElementKind::CurrentSource && e.params.contains_key("step1"))
    {
        return Err(SimError::Setup(
            "Step load response simulation requested without defining a stepped load in circuit."
                .into(),
        ));
    }
    let detector = ckt.elements.iter().any(crate::steady::is_detector);
    if !detector {
        return Err(SimError::Setup(
            "Don't know how to detect this circuit's steady state.".into(),
        ));
    }
    Ok(true)
}

fn dataset(
    ckt: &FlatCircuit,
    kind: AnalysisKind,
    vars: Vec<Variable>,
    runs: Vec<Run>,
    mut meta: Vec<(String, String)>,
) -> Dataset {
    meta.extend(backannotation(ckt));
    // symbol pin names of schematic instances (`;§pnba`)
    for p in ckt.subckt_pins.iter().filter(|p| !p.instance.contains(':')) {
        let Some(a) = &p.alias else { continue };
        let name = format!("Ix({}:{})", p.instance, p.pin);
        if vars.iter().any(|v| v.name == name) {
            meta.push(("Alias".into(), format!("{name}\tIx({}:{a})", p.instance)));
        }
    }
    Dataset {
        title: ckt.title.clone(),
        analysis: kind,
        variables: vars,
        runs,
        meta,
    }
}

/// `.raw` header lines `Backannotation: <instance> <port> ...`, one per
/// top-level subcircuit instance, which let a viewer map symbol pins to the
/// `Ix(inst:port)` vectors. LTspice writes them for every analysis unless
/// `.save` is used (oracle); its line order looks like hash order, so we use
/// netlist order.
fn backannotation(ckt: &FlatCircuit) -> Vec<(String, String)> {
    if !ckt.saves.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<(String, String)> = Vec::new();
    let mut cur: Option<&str> = None;
    for p in ckt.subckt_pins.iter().filter(|p| !p.instance.contains(':')) {
        if cur != Some(p.instance.as_str()) {
            cur = Some(p.instance.as_str());
            out.push(("Backannotation".into(), p.instance.clone()));
        }
        if let Some(last) = out.last_mut() {
            last.1.push(' ');
            last.1.push_str(&p.pin);
        }
    }
    out
}

/// The OP report lines (LTspice prints "found by inspection" twice).
fn op_meta(m: OpMethod) -> Vec<(String, String)> {
    let s = match m {
        OpMethod::Inspection => {
            let l = (
                "OpMethod".to_string(),
                ".OP point found by inspection.".to_string(),
            );
            return vec![l.clone(), l];
        }
        OpMethod::DirectNewton => "Direct Newton iteration succeeded in finding operating point.",
        OpMethod::GminStepping => "Gmin stepping succeeded in finding the operating point.",
        OpMethod::SourceStepping => "Source stepping succeeded in finding the operating point.",
        OpMethod::PseudoTransient => {
            "Pseudo-transient analysis succeeded in finding the operating point."
        }
    };
    vec![("OpMethod".into(), s.into())]
}

/// Solve the operating point and leave the devices linearized at it.
pub fn solve_op(eng: &mut Engine, use_ic: bool) -> Result<OpMethod, SimError> {
    let m = eng.op(use_ic)?;
    let ctl = NewtonCtl {
        max_iter: 1,
        integ: None,
        time: 0.0,
        src_factor: 1.0,
        diag_gmin: 0.0,
        use_ic,
        init_junction: false,
    };
    eng.final_load(&ctl);
    Ok(m)
}

// ------------------------------------------------------------------ .op

fn op(ckt: &FlatCircuit, eng: &mut Engine, op_report: bool) -> Result<Dataset, SimError> {
    let m = solve_op(eng, true)?;
    let plan = OutPlan::new(eng, &ckt.saves);
    let mut vals = Vec::new();
    for g in eng.groups.iter_mut() {
        g.set_op_report(op_report);
    }
    plan.values(eng, &mut vals);
    for g in eng.groups.iter_mut() {
        g.set_op_report(false);
    }
    let cols = vals.iter().map(|v| vec![*v]).collect();
    Ok(dataset(
        ckt,
        AnalysisKind::Operating,
        plan.vars.clone(),
        vec![Run {
            params: vec![],
            columns: Columns::Real(cols),
            digital: Vec::new(),
        }],
        op_meta(m),
    ))
}

/// Operating point dataset for the OP preceding another analysis (`.op.raw`).
pub fn op_dataset(ckt: &FlatCircuit) -> Result<Dataset, SimError> {
    let mut eng = Engine::new(ckt)?;
    if let Some(an) = ckt.analyses.first() {
        set_analysis_flags(&mut eng, an);
    }
    if matches!(
        ckt.analyses.first(),
        Some(Analysis::Tran { startup: true, .. })
    ) {
        eng.src_scale = 0.0;
    }
    eng.ichold.exact_single = matches!(ckt.analyses.first(), Some(Analysis::Tran { .. }));
    // the OP before a transient (or a .dc) is reported like a sweep point
    let op_report = !matches!(
        ckt.analyses.first(),
        Some(Analysis::Tran { .. } | Analysis::Dc { .. })
    );
    let r = op(ckt, &mut eng, op_report);
    crate::stats::record(&eng);
    r
}

// ------------------------------------------------------------------ sweeps

// ------------------------------------------------------------------ .dc

/// An element's name as LTspice writes it in vector names (the case of its
/// netlist line, not of the `.dc`/`.tf` reference; oracle).
fn element_display(ckt: &FlatCircuit, name: &str) -> String {
    ckt.display_names
        .get(&name.to_ascii_lowercase())
        .cloned()
        .unwrap_or_else(|| name.to_string())
}

fn dc(
    ckt: &FlatCircuit,
    eng: &mut Engine,
    sweeps: &[DcSweep],
    opts: &SimOptions,
) -> Result<Dataset, SimError> {
    if sweeps.is_empty() {
        return Err(SimError::Setup(".dc without sweep".into()));
    }
    let pts: Vec<Vec<f64>> = sweeps.iter().map(|s| s.sweep.points()).collect();
    for s in sweeps {
        if !s.source.eq_ignore_ascii_case("temp") && eng.dc_value_of(&s.source).is_none() {
            return Err(SimError::Setup(format!(
                "DC sweep source {} must be an independent source",
                s.source
            )));
        }
    }
    let plan = OutPlan::new(eng, &ckt.saves);
    // typed `temperature` / `voltage` / `current` in the .raw (oracle)
    let axis_name = if sweeps[0].source.eq_ignore_ascii_case("temp") {
        ("temperature".to_string(), VarKind::Temperature)
    } else {
        let current = ckt.elements.iter().any(|e| {
            e.name.eq_ignore_ascii_case(&sweeps[0].source)
                && e.kind == tspice_netlist::circuit::ElementKind::CurrentSource
        });
        let kind = if current {
            VarKind::Current
        } else {
            VarKind::Voltage
        };
        (element_display(ckt, &sweeps[0].source), kind)
    };
    let mut vars = vec![Variable {
        name: axis_name.0,
        kind: axis_name.1,
    }];
    vars.extend(plan.vars.iter().cloned());
    let n_outer: usize = pts[1..].iter().map(|p| p.len()).product();
    let total = (n_outer * pts[0].len()).max(1);
    let mut runs = Vec::new();
    let mut vals = Vec::new();
    let mut done = 0usize;
    let mut have_solution = false;
    let mut first_method = None;
    for outer in 0..n_outer.max(1) {
        // decode outer indices (sweeps[1] fastest among outers)
        let mut rem = outer;
        let mut params = Vec::new();
        for (k, s) in sweeps.iter().enumerate().skip(1) {
            let idx = rem % pts[k].len();
            rem /= pts[k].len();
            let v = pts[k][idx];
            set_sweep_value(eng, &s.source, v);
            params.push((s.source.clone(), v));
        }
        let mut col = RealCollector::new(vars.len());
        let mut sbuf = Vec::new();
        opts.stream_begin(AnalysisKind::DcSweep, &vars, &params);
        eng.dc_point(false);
        for &v in &pts[0] {
            if opts.cancelled() {
                return Err(SimError::Cancelled);
            }
            set_sweep_value(eng, &sweeps[0].source, v);
            let ok = if have_solution {
                let ctl = NewtonCtl {
                    max_iter: eng.opts.itl2.max(10),
                    integ: None,
                    time: 0.0,
                    src_factor: 1.0,
                    diag_gmin: 0.0,
                    use_ic: false,
                    init_junction: false,
                };
                eng.newton(&ctl).is_ok()
            } else {
                false
            };
            // `.digital` logic settles at every sweep point; a change of a
            // digital-to-analog output needs the full operating point
            if !ok || eng.settle_digital() {
                let m = eng.op(false)?;
                first_method.get_or_insert(m);
            }
            have_solution = true;
            let ctl = NewtonCtl {
                max_iter: 1,
                integ: None,
                time: 0.0,
                src_factor: 1.0,
                diag_gmin: 0.0,
                use_ic: false,
                init_junction: false,
            };
            eng.final_load(&ctl);
            eng.dc_point(true);
            plan.values(eng, &mut vals);
            col.push(Some(v), &vals);
            opts.stream_point(v, &vals, &mut sbuf);
            done += 1;
            opts.report(done as f64 / total as f64, v);
        }
        runs.push(col.into_run(params));
    }
    // a .dc reports only a trivial first point (oracle)
    let meta = match first_method {
        Some(OpMethod::Inspection) => op_meta(OpMethod::Inspection)[..1].to_vec(),
        _ => vec![],
    };
    Ok(dataset(ckt, AnalysisKind::DcSweep, vars, runs, meta))
}

fn set_sweep_value(eng: &mut Engine, src: &str, v: f64) {
    if src.eq_ignore_ascii_case("temp") {
        eng.set_temp(v);
    } else {
        eng.set_dc_override(src, Some(v));
    }
}

// ------------------------------------------------------------------ .tran

#[derive(Debug, Clone, Copy)]
pub struct TranSpec {
    pub tstep: f64,
    pub tstop: f64,
    pub tstart: f64,
    pub tmaxstep: Option<f64>,
    pub uic: bool,
    /// `.tran ... startup`: independent sources ramp linearly from 0 over
    /// the first 20 us (oracle OQ-A5); the OP is solved with them at 0.
    pub startup: bool,
    /// `.tran ... steady` with a detector (an OTA with `EAclk=`): stop
    /// `ststclocks` cycles after steady state (see `crate::steady`).
    pub steady: bool,
}

/// Duration of the `.tran startup` source ramp (oracle OQ-A5).
const STARTUP_RAMP: f64 = 20e-6;

/// Stall guard of the transient loop: 50 windows in a row of accepted
/// steps in which Newton keeps failing while the time hardly moves end the
/// run like a too-small step (bench issue 6 wrote 38 M points: the step
/// cycled 10..80 ps, failing Newton every fourth step, without ever falling
/// below hmin). A single window is not enough: a mains bridge with 1 uOhm
/// diodes at reltol=1e-6 crawls like that for 10k steps at a diode
/// turn-off and then recovers (bench bridge_tiny_rs_1u, 1.2 M points in
/// total). A window is slow only if at least 20 % of its steps failed
/// Newton: a long run that is merely slow (small steps that converge) never
/// trips it, however little of the span a window covers.
struct StallGuard {
    span: f64,
    t0: f64,
    steps: u64,
    fails: u64,
    run: u32,
}

impl StallGuard {
    const WINDOW: u64 = 10_000;
    const WINDOWS: u32 = 50;

    fn new(t: f64, span: f64) -> Self {
        Self {
            span,
            t0: t,
            steps: 0,
            fails: 0,
            run: 0,
        }
    }
    /// A Newton failure (the step is retried).
    fn fail(&mut self) {
        self.fails += 1;
    }
    /// An accepted step ending at `t`.
    fn accepted(&mut self, t: f64) {
        self.steps += 1;
        if self.steps >= Self::WINDOW {
            let slow = self.fails * 5 >= Self::WINDOW && t - self.t0 < self.span * 1e-3;
            self.run = if slow { self.run + 1 } else { 0 };
            self.t0 = t;
            self.steps = 0;
            self.fails = 0;
        }
    }
    fn stalled(&self) -> bool {
        self.run >= Self::WINDOWS
    }
    fn reset(&mut self) {
        self.run = 0;
    }
}

fn tran(
    ckt: &FlatCircuit,
    eng: &mut Engine,
    spec: TranSpec,
    opts: &SimOptions,
) -> Result<Dataset, SimError> {
    let tstop = spec.tstop;
    if tstop <= 0.0 {
        return Err(SimError::Setup(".tran: Tstop must be positive".into()));
    }
    // the user's maximum step (EXP source defaults scale with it)
    let hmax_user = spec
        .tmaxstep
        .or(eng.opts.maxstep)
        .filter(|v| *v > 0.0)
        .unwrap_or(tstop / 1024.0);
    for g in eng.groups.iter_mut() {
        g.check_tran()?;
        g.resolve_tran(hmax_user, tstop);
    }
    let mut meta = Vec::new();
    // .loadstate: continue from a saved state instead of an operating point
    let mut t_begin = 0.0f64;
    let mut h_begin = None;
    let mut loaded = false;
    if let Some(ls) = &ckt.loadstate {
        let mut path = crate::state::resolve(opts.output_base.as_deref(), ls.file.as_deref());
        if !path.exists()
            && let (Some(dir), Some(base)) = (&opts.input_dir, &opts.output_base)
            && let Some(name) = base.file_name()
        {
            let alt = crate::state::resolve(Some(&dir.join(name)), ls.file.as_deref());
            if alt.exists() {
                path = alt;
            }
        }
        if ls.file.is_none() && !path.exists() {
            meta.push((
                "Warning".into(),
                "no default loadstate file found. Continuing without loadstate.".into(),
            ));
        } else {
            let sf = crate::state::StateFile::read(&path)?;
            sf.restore(eng)
                .map_err(|e| SimError::Setup(format!("{}: {e}", path.display())))?;
            t_begin = sf.time;
            h_begin = Some(0.1 * sf.step);
            loaded = true;
            meta.push(("StateLoaded".into(), path.display().to_string()));
        }
    }
    let reset = loaded && ckt.loadstate.as_ref().is_some_and(|l| l.reset);
    // output starts at Tstart (or at the loaded time with `reset`)
    let tstart = if reset {
        spec.tstart.max(t_begin)
    } else {
        spec.tstart
    };
    if tstart > 0.0 {
        // the .raw stores time relative to Tstart (oracle OQ-A6)
        meta.push(("Offset".into(), format!("{tstart:e}")));
    }
    if loaded {
        // state restored: no operating point, history as saved
    } else if spec.uic {
        eng.x.iter_mut().for_each(|v| *v = 0.0);
        let ics: Vec<(usize, f64)> = eng.ichold.ic_values().collect();
        for (n, v) in ics {
            eng.x[n] = v;
        }
        let x = eng.x.clone();
        for g in eng.groups.iter_mut() {
            g.init_uic(&x, &mut eng.states);
        }
        meta.push((
            "OpMethod".into(),
            "Per .tran options, skipping operating point for transient analysis.".into(),
        ));
    } else {
        if spec.startup {
            eng.src_scale = 0.0;
        }
        eng.ichold.exact_single = true;
        let m = solve_op(eng, true)?;
        meta.extend(op_meta(m));
    }
    eng.ichold.ic_active = false;
    if !loaded {
        eng.states.fill_history();
    }

    let plan_out = OutPlan::new(eng, &ckt.saves);
    let mut vars = vec![Variable {
        name: "time".into(),
        kind: VarKind::Time,
    }];
    vars.extend(plan_out.vars.iter().cloned());
    let mut col = RealCollector::new(vars.len());
    let mut vals = Vec::new();
    let mut sbuf = Vec::new();
    opts.stream_begin(AnalysisKind::Transient, &vars, &[]);
    if tstart <= t_begin {
        if spec.uic && !loaded {
            // LTspice writes an unsolved first row: every value 0 except a
            // voltage source's current, which holds the source voltage
            // (oracle, coverage/directives/tran_uic, tran_uic_vsrc)
            vals.clear();
            vals.resize(plan_out.vars.len(), 0.0);
            // (with `startup` the sources start from 0: the row stays 0,
            // coverage/directives/tran_modifiers_mixed)
            for (v, var) in vals.iter_mut().zip(&plan_out.vars) {
                if spec.startup || var.kind != VarKind::DeviceCurrent {
                    continue;
                }
                let Some(dev) = var
                    .name
                    .strip_prefix("I(")
                    .and_then(|s| s.strip_suffix(')'))
                else {
                    continue;
                };
                if let Some(x) = eng
                    .groups
                    .iter()
                    .filter(|g| g.kind() == "V")
                    .find_map(|g| g.dc_value_of(dev))
                {
                    *v = x;
                }
            }
        } else {
            plan_out.values(eng, &mut vals);
        }
        col.push(Some(t_begin), &vals);
        opts.stream_point(t_begin, &vals, &mut sbuf);
    }
    // `.tran ... steady`: the detector watches the OTA current and its clock
    let mut steady = if spec.steady {
        crate::steady::SteadySpec::find(ckt).and_then(|s| {
            let plan = OutPlan::new(eng, &[format!("I7({})", s.ota)]);
            (plan.vars.len() == 1).then(|| (crate::steady::SteadyState::new(s), plan))
        })
    } else {
        None
    };
    let mut steady_buf = Vec::new();
    let mut steady_point =
        |eng: &Engine, t: f64, st: &mut crate::steady::SteadyState, plan: &OutPlan| {
            plan.values(eng, &mut steady_buf);
            let v = eng.x[st.spec.clk_out] - eng.x[st.spec.clk_com];
            st.point(t, steady_buf[0], v)
        };
    // (index of the detection point in the output, detection time)
    let mut steady_found: Option<(usize, f64)> = None;
    let mut steady_end: Option<(usize, f64)> = None;
    if let Some((st, plan)) = &mut steady {
        steady_point(eng, t_begin, st, plan);
    }

    // Maximum step: dTmax / `.options maxstep`, else Tstop/1024 (oracle
    // OQ-A6, also when Tstep is given).
    let mut hmax = hmax_user;
    for g in &eng.groups {
        let (_, ms) = g.time_hints();
        hmax = hmax.min(ms);
    }
    let hmin = (tstop * 1e-14).max(1e-21);
    let hmin_event = (hmax * 1e-4).max(hmin);
    let method = eng.method;
    let maxord = 2usize;
    // Time-step control follows SPICE3 (Nagel 1975; Quarles 1989) as
    // observed on LTspice (oracle; re/docs/spec/answers.md, "Transient time
    // points"):
    // * the first step is min(hmax*1e-5, 1 ns, Tstep/100), repeated once (the first point is
    //   accepted without LTE check), both with backward Euler;
    // * after an accepted point the next step is min(2h, h_LTE), h_LTE being
    //   the divided-difference truncation-error estimate; a trial whose
    //   estimate is below 0.9h is rejected and retried with h_LTE;
    // * hard breakpoints (PWL corners, Tstart) restart with backward Euler
    //   and a step of 0.1*min(interrupted step, distance to the next one);
    // * PULSE corners are only landed on: the interrupted step resumes, i.e.
    //   the growth limit after the corner is max(2h, rest of that step).
    let mut t = t_begin;
    // First step: hmax*1e-5 (the user's, before device limits), but at most
    // 1 ns and Tstep/100 (oracle:
    // `.tran 0 5m 0 1m` starts with 1 ns, `.tran 10p 10m` with 0.1 fs); a
    // `.loadstate` restart uses LTspice's restart step instead.
    let mut h = h_begin.unwrap_or_else(|| {
        // (the hmax before device limits: a CPL line's 17 ps cap does not
        // shrink it, oracle coverage p_cpl)
        let h = (hmax_user * 1e-5).min(1e-9);
        let h = if spec.tstep > 0.0 {
            h.min(spec.tstep / 100.0)
        } else {
            h
        };
        // LTspice computes the first step in single precision: its grid
        // starts 9.9999994e-11, 1.9999999e-10, ... for hmax = 10u
        // (f32(10u) * f32(1e-5)), 9.99999996e-12 for hmax = 1u (oracle:
        // the transient goldens whose grid doubles from t = 0, e.g.
        // coverage/directives/machine_state_out, models/sw/sw_tran_vh), and
        // the offset stays in every later time point
        if std::env::var_os("TSPICE_NO_F32_STEP").is_some() {
            h
        } else {
            let h32 = ((hmax_user as f32) * 1e-5f32).min(1e-9f32);
            let h32 = if spec.tstep > 0.0 {
                h32.min((spec.tstep as f32) / 100.0f32)
            } else {
                h32
            };
            f64::from(h32)
        }
    });
    let mut hist = [h, h, h, h];
    // Behavioral-source step control (oracle, re/docs/spec/answers.md
    // "B-source step control"): `intent` is the planned step before the
    // hmax cap, which keeps doubling while the actual step is capped;
    // `trip_rest` is the step after a `tripdt` step.
    let mut intent = h;
    let mut trip_rest: Option<f64> = None;
    let mut order = 1usize;
    let mut first = true;
    let mut xprev = eng.x.clone();
    let mut xprev2 = eng.x.clone();
    let mut have_prev2 = false;
    let mut xprev3 = eng.x.clone();
    let mut have_prev3 = false;
    // accepted points since the last corner, breakpoint or event (the
    // point on it counts): the quadratic predictor needs three of them
    let mut since_corner = 0u32;
    let predict = std::env::var_os("TSPICE_NO_PREDICT").is_none();
    let mut nsteps = 0u64;
    let mut rejected = 0u64;
    let tstart_bp = if tstart > t && tstart < tstop {
        tstart
    } else {
        f64::INFINITY
    }
    .min(if spec.startup && STARTUP_RAMP < tstop {
        STARTUP_RAMP
    } else {
        f64::INFINITY
    });
    // the ramp breakpoint must be hit even when Tstart comes later
    let tstart_bp2 = if tstart > STARTUP_RAMP && spec.startup && tstart < tstop {
        tstart
    } else {
        f64::INFINITY
    };
    // Breakpoints closer than round-off to `t` (the same corner computed
    // two ways) are skipped.
    let skip = |f: &dyn Fn(f64) -> f64, t: f64| -> f64 {
        let tiny = hmin.max(t.abs() * 1e-12);
        let mut b = f(t);
        let mut guard = 0;
        while b <= t + tiny && guard < 8 {
            b = f(b.max(t + tiny));
            guard += 1;
        }
        b
    };
    // .savestate requests: (file, time); timed saves are hard breakpoints
    let mut saves: Vec<(std::path::PathBuf, Option<f64>, bool)> = ckt
        .savestates
        .iter()
        .map(|s| {
            (
                crate::state::resolve(opts.output_base.as_deref(), s.file.as_deref()),
                s.time,
                false,
            )
        })
        .collect();
    let save_bps: Vec<f64> = saves
        .iter()
        .filter_map(|s| s.1)
        .filter(|&ts| ts > t_begin && ts < tstop)
        .collect();
    let next_hard = |eng: &Engine, t: f64| -> f64 {
        let b = skip(&|x| eng.next_breakpoint(x), t);
        let b = save_bps
            .iter()
            .copied()
            .filter(|&s| s > t + hmin)
            .fold(b, f64::min);
        let b = if tstart_bp2 > t + hmin {
            b.min(tstart_bp2)
        } else {
            b
        };
        if tstart_bp > t + hmin {
            b.min(tstart_bp)
        } else {
            b
        }
    };
    let next_corner = |eng: &Engine, t: f64| -> f64 { skip(&|x| eng.next_corner(x), t) };
    let next_landing = |eng: &Engine, t: f64| -> f64 { skip(&|x| eng.next_landing(x), t) };
    let mut next_bp = next_hard(eng, t);
    let mut next_cn = next_corner(eng, t);
    let mut next_ld = next_landing(eng, t);
    let itl4 = eng.opts.itl4.max(10);
    let mut fails_in_row = 0u32;
    // the step tried when the current run of Newton failures began
    let mut h_fail0 = 0.0f64;
    let mut stall = StallGuard::new(t, tstop - t_begin);
    // a step retried with gmin stepping after Newton failures (see below)
    let mut rescue = false;
    let mut rescue_at: Option<f64> = None;
    let no_rescue = std::env::var_os("TSPICE_NO_RESCUE").is_some();
    let debug = std::env::var_os("TSPICE_DEBUG_TRAN").is_some();
    while t < tstop * (1.0 - 1e-12) {
        if opts.cancelled() {
            // an untimed .savestate also saves on cancel
            for s in saves.iter_mut().filter(|s| s.1.is_none()) {
                let _ = crate::state::StateFile::capture(eng, t, h).write(&s.0);
            }
            return Err(SimError::Cancelled);
        }
        // `h` is the planned step, not yet capped by hmax
        let plan = h;
        // From Tstart on the step is also capped at (Tstop - Tstart)/250
        // (oracle: `.tran 0 2m 0.5m 0.25m` steps 6 us after 0.5 ms,
        // `.tran 0 2m 1m 0.25m` 4 us; without Tstart the SINE limit rules)
        let hcap = if tstart > 0.0 && t >= tstart - hmin {
            hmax.min((tstop - tstart) / 250.0)
        } else {
            hmax
        };
        let mut hstep = plan.min(hcap).min(eng.max_step_at(t));
        let mut hit_bp = false;
        let mut hit_corner = false;
        let mut hit_land = false;
        let stop = next_bp.min(next_cn).min(next_ld).min(tstop);
        if t + hstep >= stop - hmin {
            hstep = stop - t;
            hit_bp = (stop - next_bp).abs() <= hmin;
            hit_corner = !hit_bp && (stop - next_cn).abs() <= hmin;
            hit_land = !hit_bp && !hit_corner && (stop - next_ld).abs() <= hmin;
        }
        // the step a landing point cut short, continued after it
        let hland = plan.min(hcap);
        let hs = [hstep, hist[0], hist[1], hist[2]];
        let integ = Integ::new(method, order, hs);
        if spec.startup {
            eng.src_scale = ((t + hstep) / STARTUP_RAMP).min(1.0);
        }
        // Newton starting point: the predictor polynomial has the order of
        // the integration (oracle, re/docs/spec/answers.md "Transient
        // predictor"): backward Euler steps extrapolate the last two points
        // linearly, trapezoidal steps quadratically through the last three,
        // unless those reach back across a corner or breakpoint.
        eng.lin_pred = false;
        if predict && have_prev2 {
            let r = hstep / hist[0];
            if eng.x_lin.len() != xprev.len() {
                eng.x_lin = vec![0.0; xprev.len()];
            }
            for ((x, &a), &b) in eng.x_lin.iter_mut().zip(&xprev).zip(&xprev2) {
                *x = a + (a - b) * r;
            }
            eng.lin_pred = true;
        }
        if predict && have_prev3 && order >= 2 && since_corner >= 3 {
            // Lagrange through the points at 0, -h1, -h1-h2 (relative to
            // the last one), evaluated at +h
            let (h1, h2, h) = (hist[0], hist[1], hstep);
            let l0 = (h + h1) * (h + h1 + h2) / (h1 * (h1 + h2));
            let l1 = -h * (h + h1 + h2) / (h1 * h2);
            let l2 = h * (h + h1) / ((h1 + h2) * h2);
            let r = h / h1;
            for (((x, &a), &b), &c) in eng.x.iter_mut().zip(&xprev).zip(&xprev2).zip(&xprev3) {
                let quad = l0 * a + l1 * b + l2 * c;
                let lin = a + (a - b) * r;
                // A quadratic through a jump overshoots backwards: after
                // -5, +5, +5 (a comparator that just flipped) it predicts
                // -5 and Newton lands in the other state of a bistable
                // circuit, which then flips at every step (bench
                // relax_hardcomp). Where the quadratic term is as large as
                // the swing of the three points, extrapolate linearly.
                let lo = a.min(b).min(c);
                let hi = a.max(b).max(c);
                *x = if (quad - lin).abs() > 0.75 * (hi - lo) {
                    lin
                } else {
                    quad
                };
            }
        } else if predict && have_prev2 {
            let r = hstep / hist[0];
            for ((x, &a), &b) in eng.x.iter_mut().zip(&xprev).zip(&xprev2) {
                *x = a + (a - b) * r;
            }
        }
        let ctl = NewtonCtl {
            max_iter: itl4,
            integ: Some(integ),
            time: t + hstep,
            src_factor: 1.0,
            diag_gmin: 0.0,
            use_ic: false,
            init_junction: false,
        };
        let solved = if rescue {
            eng.gmin_stepping_tran(&ctl)
        } else {
            eng.newton(&ctl).map(|_| ())
        };
        let rescued = std::mem::take(&mut rescue);
        if let Err(e) = solved {
            if debug {
                eprintln!("tran: newton fail {e:?} t={t:e} h={hstep:e}");
            }
            eng.states.restore();
            eng.x.copy_from_slice(&xprev);
            if let NewtonFail::Singular(i) = e
                && hstep <= hmin * 10.0
            {
                return Err(SimError::Singular {
                    node: eng.singular_name(i),
                });
            }
            if fails_in_row == 0 {
                h_fail0 = hstep;
            }
            fails_in_row += 1;
            stall.fail();
            h = hstep / 8.0;
            intent = h;
            trip_rest = None;
            order = 1;
            rejected += 1;
            let give_up = h < hmin || fails_in_row > 60 || stall.stalled();
            if give_up && !eng.p.smooth_charge && eng.groups.iter().any(|g| g.kind() == "M") {
                // Convergence fallback, beyond LTspice: under forward body
                // bias the level 1-3 gate charge steps at threshold, which
                // LTspice keeps and which can stop Newton at any step size
                // (LTspice aborts there too: bench issues 2 and 4). Retry
                // the rest of the run with the step smoothed out. Runs
                // that LTspice completes never get here, so they keep its
                // charge exactly (the ringing it causes included).
                eng.p.smooth_charge = true;
                eng.warnings.push(format!(
                    "Time step too small at t={t:e}: MOS gate charge smoothed at threshold \
                     under forward body bias for the rest of the run"
                ));
                fails_in_row = 0;
                stall.reset();
                h = h_fail0;
                intent = h;
                continue;
            }
            if give_up && rescue_at != Some(t) && !no_rescue {
                // Beyond LTspice: the steps are collapsing onto a point
                // where Newton finds no solution near the last one, as at
                // the fold of a comparator with positive feedback once the
                // state it holds has ceased to exist (bench ISSUES: a tanh
                // relaxation oscillator at reltol <= 2.5e-7). Retry the
                // step at which the failures began with gmin stepping,
                // which lands on the surviving branch; the jump is then
                // accepted as an event.
                rescue_at = Some(t);
                rescue = true;
                fails_in_row = 0;
                stall.reset();
                h = h_fail0;
                intent = h;
                continue;
            }
            if give_up {
                let error = SimError::TimestepTooSmall {
                    time: t,
                    culprit: eng
                        .last_trouble
                        .clone()
                        .map(|n| format!("node {n}"))
                        .unwrap_or_default(),
                };
                let data = dataset(
                    ckt,
                    AnalysisKind::Transient,
                    vars.clone(),
                    vec![col.into_run(vec![])],
                    meta,
                );
                return Err(SimError::Partial {
                    error: Box::new(error),
                    data: Box::new(data),
                });
            }
            continue;
        }
        fails_in_row = 0;
        if eng.trip_trial(hstep) {
            // a behavioral source moved by more than tripdv: retry with h/8
            eng.states.restore();
            eng.x.copy_from_slice(&xprev);
            h = hstep / 8.0;
            intent = h;
            trip_rest = None;
            rejected += 1;
            continue;
        }
        // truncation error / event control
        let mut lte = f64::INFINITY;
        if !first {
            let (dt, force) = eng.trunc(integ, hmin_event, t, &xprev);
            lte = dt;
            if debug {
                eprintln!("tran: t={t:e} h={hstep:e} order={order} lte_dt={lte:e}");
            }
            // The step after a switch or junction event keeps its
            // truncation-error check although the divided differences
            // span the jump, as LTspice does: a switch opening an
            // inductor into a clamp is followed by ps steps there (bench
            // flyback_k098_snub: 1.59 M points against LTspice's 1.58 M,
            // V(d) peak 64.876 V against 64.885 V; skipping the check
            // gave 0.94 M points and 65.77 V)
            if (lte < 0.9 * hstep || (force && lte < hstep)) && hstep > hmin * 2.0 && !rescued {
                eng.states.restore();
                eng.x.copy_from_slice(&xprev);
                h = lte.max(hmin);
                intent = h;
                trip_rest = None;
                rejected += 1;
                continue;
            }
            if order == 1 && maxord >= 2 {
                let integ2 = Integ::new(method, 2, hs);
                let (lte2, _) = eng.trunc(integ2, hmin_event, t, &xprev);
                // without any truncation-error estimate (no reactive
                // element) the order stays 1, so does the linear predictor
                // (oracle: sim2/sw_ilimit_ring)
                if lte2 > 1.05 * hstep && lte2.is_finite() {
                    order = 2;
                    lte = lte2;
                }
            }
        }
        let t0 = t;
        // accept
        t = if hit_bp || hit_corner {
            stop
        } else {
            t + hstep
        };
        nsteps += 1;
        stall.accepted(t);
        eng.states.rotate();
        let tnow = t;
        let mut event = false;
        let mut restart = false;
        {
            let (x, st) = (&eng.x, &eng.states);
            for g in eng.groups.iter_mut() {
                g.accept(x, st, tnow);
                event |= g.take_event();
                restart |= g.take_restart();
            }
        }
        // output uses the state just accepted (now in s[1] and copied to s[0])
        if t >= tstart - hmin {
            plan_out.values(eng, &mut vals);
            col.push(Some(t), &vals);
            opts.stream_point(t, &vals, &mut sbuf);
        }
        if let Some((st, plan)) = &mut steady {
            match steady_point(eng, t, st, plan) {
                crate::steady::SteadyEvent::Detected(td) => {
                    steady_found = Some((col.len().saturating_sub(1), td));
                }
                crate::steady::SteadyEvent::Done(te) => {
                    steady_end = Some((col.len().saturating_sub(1), te));
                    break;
                }
                crate::steady::SteadyEvent::None => {}
            }
        }
        std::mem::swap(&mut xprev2, &mut xprev3);
        std::mem::swap(&mut xprev, &mut xprev2);
        xprev.copy_from_slice(&eng.x);
        have_prev3 = have_prev2;
        have_prev2 = true;
        since_corner = if hit_bp || hit_corner || hit_land {
            1
        } else {
            since_corner.saturating_add(1)
        };
        hist = [hstep, hist[0], hist[1], hist[2]];
        let mut hnew = if first {
            hstep
        } else {
            let mut growth = 2.0 * hstep;
            if hit_corner {
                // resume the step interrupted by the corner, but grow by at
                // most 16x the cut step (oracle: sim/rc_tran, a 23.4 ns
                // landing step at a PULSE corner is followed by 375 ns)
                growth = growth.max(t0 + plan - t).min(16.0 * hstep);
            }
            if hit_land {
                growth = growth.max(hland);
            }
            growth.min(lte)
        };
        let hint = eng.step_hint(t);
        if debug {
            eprintln!(
                "tran: accepted t={t:e} hnew={hnew:e} hint={hint:e} event={event} restart={restart}"
            );
        }
        hnew = hnew.min(hint);
        // planned step before the hmax cap: doubles while capped
        let capped = !first && !hit_bp && !hit_corner && !hit_land && plan > hstep * (1.0 + 1e-12);
        let mut intent_next = if capped {
            (2.0 * intent.max(hstep)).min(lte).min(hint)
        } else {
            hnew
        };
        let intent_taken = intent.max(hstep);
        let was_first = first;
        first = false;
        if event || rescued {
            // discontinuity: restart with backward Euler (no trap ringing)
            order = 1;
            since_corner = 1;
        }
        if restart {
            // after a located switch event: 16x the crossing step (oracle),
            // then the usual doubling
            hnew = (16.0 * hstep).min(hint);
        }
        if hit_bp {
            order = 1;
            let nb = next_hard(eng, t).min(tstop);
            let gap = if nb > t { nb - t } else { hmax };
            // The interrupted step is the plan cut at the next PULSE corner
            // (corners shorten the plan, hard breakpoints interrupt it):
            // PULSE corners at 5.01u and 5.02u, hmax 100n, a PWL corner at
            // 5.013u or 5.02u is followed by 1 ns, one at 5.05u or 5.16u by
            // 10 ns (oracle: timestep/pwl_corner_after_pulse*)
            let to_cn = if next_cn > t0 {
                next_cn - t0
            } else {
                f64::INFINITY
            };
            let base = plan.min(to_cn);
            hnew = hnew.min(0.1 * base.min(hmax).min(gap));
        }
        if !was_first {
            let rest = trip_rest.take();
            let tdt = eng.trip_plan(intent_taken, hist[1]);
            if hnew.min(hmax) > tdt * (1.0 + 1e-9) {
                // a behavioral source changes fast: one step of tripdt, then
                // the rest of the planned step, at most 16 tripdt
                trip_rest = Some((intent_next - tdt).min(16.0 * tdt));
                hnew = tdt;
                intent_next = tdt;
            } else if let Some(r) = rest
                && !hit_bp
                && !restart
                && r > hnew
            {
                hnew = r.min(lte).min(hint);
                intent_next = hnew;
            }
        }
        if hnew < hmax {
            intent_next = hnew;
        }
        intent = intent_next.max(hnew);
        next_bp = next_hard(eng, t);
        next_cn = next_corner(eng, t);
        next_ld = next_landing(eng, t);
        h = hnew.max(hmin);
        for s in saves.iter_mut() {
            if let Some(ts) = s.1
                && !s.2
                && (t - ts).abs() <= hmin.max(ts.abs() * 1e-12)
            {
                crate::state::StateFile::capture(eng, t, h).write(&s.0)?;
                meta.push((
                    "StateSaved".into(),
                    format!("{} at time {}", s.0.display(), tspice_wave::cfmt::g(t, 6)),
                ));
                s.2 = true;
            }
        }
        if nsteps.is_multiple_of(256) {
            opts.report(t / tstop, t);
        }
    }
    let _ = Method::Trap;
    eng.steps_accepted += nsteps;
    eng.steps_rejected += rejected;
    for s in saves.iter_mut().filter(|s| s.1.is_none()) {
        crate::state::StateFile::capture(eng, t, h).write(&s.0)?;
        meta.push((
            "StateSaved".into(),
            format!("{} at time {}", s.0.display(), tspice_wave::cfmt::g(t, 6)),
        ));
    }
    if spec.steady {
        let mut info = String::new();
        if let (Some((id, td)), Some((ie, te)), Some((st, _))) = (steady_found, steady_end, &steady)
        {
            let n = st.spec.n;
            let first = id.saturating_sub(1);
            let t_first = col.cols()[0].get(first).copied().unwrap_or(td);
            let span = te - t_first;
            info = format!(
                "Continuous switching mode steady state detected at time {}s. {n}/{n} clock cycles processed.\nTime span: {}s\nSwitching frequency: {}Hz",
                crate::steady::repr(td),
                crate::steady::repr(span),
                crate::steady::repr(n as f64 / span),
            );
            if !ckt.options.other.contains_key("tran_nodiscard") {
                // keep the detected cycles only, from the point before the
                // detection edge to the one before the last edge
                for c in col.cols().iter_mut() {
                    c.truncate(ie);
                    c.drain(..first.min(c.len()));
                }
                meta.retain(|(k, _)| k != "Offset");
                meta.push(("Offset".into(), format!("{t_first:e}")));
            }
        }
        meta.push(("SteadyInfo".into(), info));
    }
    meta.push((
        "Steps".into(),
        format!("{nsteps} accepted, {rejected} rejected"),
    ));
    meta.push(("Iterations".into(), eng.total_iters.to_string()));
    if std::env::var_os("TSPICE_STATS").is_some() {
        eprintln!(
            "tran stats: {nsteps} steps accepted, {rejected} rejected, {} Newton iterations, {} LU factorizations, {} refactorizations ({} skipped, {} columns), n={} lu_nnz={}, load {:.3} s, solve {:.3} s",
            eng.total_iters,
            eng.lu.n_factor,
            eng.lu.n_refactor,
            eng.lu.n_skipped,
            eng.lu.n_cols_refactored,
            eng.lu.dim(),
            eng.lu.lu_nnz(),
            eng.t_load.as_secs_f64(),
            eng.t_solve.as_secs_f64()
        );
    }
    opts.report(1.0, tstop);
    let mut run = col.into_run(vec![]);
    for g in &eng.groups {
        run.digital.extend(g.digital_traces(tstart));
    }
    Ok(dataset(ckt, AnalysisKind::Transient, vars, vec![run], meta))
}

// ------------------------------------------------------------------ .ac

fn ac(
    ckt: &FlatCircuit,
    eng: &mut Engine,
    sweep: &Sweep,
    opts: &SimOptions,
) -> Result<Dataset, SimError> {
    let m = solve_op(eng, true)?;
    // Sweep::points() implements LTspice's point generation (oracle OQ-D2)
    let freqs = sweep.points();
    // level-6 MOSFETs have no small-signal model in LTspice: their
    // currents aren't in the .ac raw (oracle, mos/charge_ac); neither are
    // BSIM1's (level 4), and BSIM2 (level 5) only has Id and Is (oracle,
    // bsim1/ac_caps, bsim2/ac_caps)
    let mos_level = |e: &tspice_netlist::circuit::Element| {
        if e.kind != tspice_netlist::circuit::ElementKind::Mosfet {
            return None;
        }
        e.model
            .as_ref()
            .and_then(|m| ckt.models.get(m))
            .filter(|m| !m.kind.eq_ignore_ascii_case("vdmos"))
            .and_then(|m| m.params.get("level").copied())
    };
    let no_ac: Vec<String> = ckt
        .elements
        .iter()
        // no MOS6, BSIM1, BSIMSOI or EKV terminal currents in the .ac raw (oracle)
        .filter(|e| {
            matches!(mos_level(e), Some(l) if l == 6.0 || l == 4.0 || l == 9.0
                || crate::devices::ekv::supports_level(l))
        })
        .map(|e| element_display(ckt, &e.name))
        .collect();
    // A-devices have no input-pin currents (I1, I2) in the .ac raw (oracle,
    // behavioral/adev_trise_ac)
    let no_ac_names: Vec<String> = ckt
        .elements
        .iter()
        .flat_map(|e| {
            let n = element_display(ckt, &e.name);
            if mos_level(e) == Some(5.0) {
                vec![format!("Ib({n})"), format!("Ig({n})")]
            } else if e.kind == tspice_netlist::circuit::ElementKind::Special {
                vec![format!("I1({n})"), format!("I2({n})")]
            } else {
                Vec::new()
            }
        })
        .collect();
    let plan = OutPlan::new(eng, &ckt.saves)
        .without_flux()
        .without_devices(&no_ac)
        .without_names(&no_ac_names);
    let specs: Vec<&tspice_netlist::circuit::NetSpec> = if ckt.nets.is_empty() {
        ckt.net.iter().collect()
    } else {
        ckt.nets.iter().collect()
    };
    let nets = specs
        .into_iter()
        .map(|spec| crate::netparams::NetPlan::new(ckt, eng, spec))
        .collect::<Result<Vec<_>, _>>()?;
    let mut vars = vec![Variable {
        name: "frequency".into(),
        kind: VarKind::Frequency,
    }];
    for n in &nets {
        vars.extend(n.vars());
    }
    vars.extend(plan.vars.iter().cloned());
    let nnz = eng.pattern.nnz();
    let n = eng.n_unknowns();
    let mut mat = vec![Complex64::new(0.0, 0.0); nnz + 1];
    let mut rhs = vec![Complex64::new(0.0, 0.0); n];
    let mut lu = LuSolver::<Complex64>::with_order(eng.pattern.clone(), eng.lu.order().to_vec());
    lu.pivrel = eng.opts.pivrel;
    lu.pivtol = 0.0;
    let mut cols: Vec<Vec<Complex64>> = vec![Vec::with_capacity(freqs.len()); vars.len()];
    let mut vals = Vec::new();
    let mut sbuf: Vec<Complex64> = Vec::new();
    let mut scratch = vec![Complex64::new(0.0, 0.0); n];
    if let Some(s) = &opts.stream {
        s(crate::StreamEvent::Begin {
            analysis: AnalysisKind::Ac,
            variables: &vars,
            params: &[],
        });
    }
    for (k, &f) in freqs.iter().enumerate() {
        if opts.cancelled() {
            return Err(SimError::Cancelled);
        }
        let omega = 2.0 * std::f64::consts::PI * f;
        eng.load_ac(omega, &mut mat, &mut rhs);
        lu.factor_auto(&mat[1..]).map_err(|e| match e {
            tspice_sparse::LuError::Singular { col } => SimError::Singular {
                node: eng.singular_name(col + 1),
            },
            other => SimError::NoConvergence {
                analysis: "ac".into(),
                detail: other.to_string(),
            },
        })?;
        lu.solve(&mut rhs[1..]);
        rhs[0] = Complex64::new(0.0, 0.0);
        plan.values_ac(eng, &rhs, omega, &mut vals);
        if !nets.is_empty() {
            let mut np = Vec::new();
            for n in &nets {
                np.extend(n.compute(eng, &mut lu, &mut scratch, omega));
            }
            np.extend_from_slice(&vals);
            vals = np;
        }
        cols[0].push(Complex64::new(f, 0.0));
        for (i, v) in vals.iter().enumerate() {
            cols[i + 1].push(*v);
        }
        if let Some(s) = &opts.stream {
            sbuf.clear();
            sbuf.push(Complex64::new(f, 0.0));
            sbuf.extend_from_slice(&vals);
            s(crate::StreamEvent::PointComplex(&sbuf));
        }
        opts.report((k + 1) as f64 / freqs.len() as f64, f);
    }
    Ok(dataset(
        ckt,
        AnalysisKind::Ac,
        vars,
        vec![Run {
            params: vec![],
            columns: Columns::Complex(cols),
            digital: Vec::new(),
        }],
        with_spacing(op_meta(m), sweep),
    ))
}

/// The `.raw` `log`/`linear` flag of a frequency sweep: from the sweep type,
/// since two points alone cannot tell (`dec 1 1k 10k` is `log`; oracle).
fn with_spacing(mut meta: Vec<(String, String)>, sweep: &Sweep) -> Vec<(String, String)> {
    match sweep {
        Sweep::Dec { .. } | Sweep::Oct { .. } => meta.push(("Flags".into(), "log".into())),
        Sweep::Lin { .. } => meta.push(("Flags".into(), "linear".into())),
        Sweep::List(_) => {}
    }
    meta
}

// ------------------------------------------------------------------ .noise

/// `.noise` vector order by element type (B, Q, M, C, W, D, L, J, Z, R, S,
/// V); `None` for the others, which fall back to the name's letter.
/// Ranks are spaced by 10 so a model family can sit between two types:
/// HiSIM_HV MOSFETs (level 73) come after the resistors (oracle,
/// conformance `hisimhv/noise`).
fn noise_type_rank(
    kind: tspice_netlist::circuit::ElementKind,
    level: Option<f64>,
    has_model: bool,
    igbt: bool,
) -> Option<usize> {
    use tspice_netlist::circuit::ElementKind as K;
    Some(match kind {
        K::Behavioral => 0,
        K::Bjt => 10,
        K::Mosfet if level == Some(73.0) => 95,
        K::Mosfet => 20,
        K::Capacitor => 30,
        K::ISwitch => 40,
        K::Diode => 50,
        K::Inductor => 60,
        K::Jfet => 70,
        // IGBTs (Z with NIGBT/PIGBT) come after the resistors (oracle:
        // coverage/models/igbt/igbt_noise_*: v(Rc) before v(Z1.sid))
        K::Mesfet if igbt => 92,
        K::Mesfet => 80,
        // a resistor with a RES model comes after the plain ones (oracle:
        // coverage/models/res/res_noise_*: v(R2) before v(R1 MN))
        K::Resistor if has_model => 91,
        K::Resistor => 90,
        K::VSwitch => 100,
        K::VoltageSource => 110,
        _ => return None,
    })
}

/// Small-signal noise analysis (SPICE2/3 method: every device noise
/// generator is referred to the output through the adjoint network,
/// `A^T y = e_out`, and summed in power).
///
/// Vectors, as LTspice names them (oracle OQ-A13): `gain` (|V(out)/input|),
/// `v(<dev>)` per-device output noise density, `v(onoise)` and
/// `v(inoise)` (or `i(inoise)` for a current-source input), all in
/// V/sqrt(Hz) (A/sqrt(Hz)).
fn noise(
    ckt: &FlatCircuit,
    eng: &mut Engine,
    output: (u32, u32),
    input: &str,
    sweep: &Sweep,
    opts: &SimOptions,
) -> Result<Dataset, SimError> {
    let m = solve_op(eng, true)?;
    let freqs = sweep.points();
    let (op, on) = (output.0 as usize, output.1 as usize);
    let in_branch = eng.branch_of(input);
    let in_nodes = find_isource_nodes(ckt, input);
    if in_branch.is_none() && in_nodes.is_none() {
        return Err(SimError::Setup(format!(
            ".noise: unknown input source {input}"
        )));
    }
    let nnz = eng.pattern.nnz();
    let n = eng.n_unknowns();
    let mut mat = vec![Complex64::new(0.0, 0.0); nnz + 1];
    let mut rhs = vec![Complex64::new(0.0, 0.0); n];
    let mut adj = vec![Complex64::new(0.0, 0.0); n];
    let mut lu = LuSolver::<Complex64>::with_order(eng.pattern.clone(), eng.lu.order().to_vec());
    lu.pivrel = eng.opts.pivrel;
    lu.pivtol = 0.0;
    // device order: type, then model definition order, then netlist order
    type Key = (Option<usize>, (u32, u32), usize);
    let order: std::collections::HashMap<String, Key> = ckt
        .elements
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let model_pos = e
                .model
                .as_ref()
                .and_then(|m| ckt.model_order.get(m).copied())
                .unwrap_or((u32::MAX, u32::MAX));
            let level = e
                .model
                .as_ref()
                .and_then(|m| ckt.models.get(m))
                .and_then(|m| m.params.get("level").copied());
            (
                ckt.display_names
                    .get(&e.name)
                    .cloned()
                    .unwrap_or_else(|| e.name.clone()),
                (
                    noise_type_rank(
                        e.kind,
                        level,
                        e.model.is_some(),
                        e.model
                            .as_ref()
                            .and_then(|m| ckt.models.get(m))
                            .is_some_and(|m| m.kind.to_ascii_lowercase().ends_with("igbt")),
                    ),
                    model_pos,
                    i,
                ),
            )
        })
        .collect();
    // contributions: (device, part) keys; part "" is the device total
    let mut keys: Vec<(String, &'static str)> = Vec::new();
    let mut gain_col = Vec::with_capacity(freqs.len());
    let mut key_cols: Vec<Vec<f64>> = Vec::new();
    let mut onoise_col = Vec::with_capacity(freqs.len());
    let mut srcs = Vec::new();
    let mut acc: Vec<f64> = Vec::new();
    for (k, &f) in freqs.iter().enumerate() {
        if opts.cancelled() {
            return Err(SimError::Cancelled);
        }
        let omega = 2.0 * std::f64::consts::PI * f;
        eng.load_ac(omega, &mut mat, &mut rhs);
        lu.factor_auto(&mat[1..]).map_err(|e| match e {
            tspice_sparse::LuError::Singular { col } => SimError::Singular {
                node: eng.singular_name(col + 1),
            },
            other => SimError::NoConvergence {
                analysis: "noise".into(),
                detail: other.to_string(),
            },
        })?;
        // gain: unit excitation of the input source only
        rhs.iter_mut().for_each(|v| *v = Complex64::new(0.0, 0.0));
        if let Some(br) = in_branch {
            rhs[br] = Complex64::new(1.0, 0.0);
        } else if let Some((a, b)) = in_nodes {
            rhs[a] -= 1.0;
            rhs[b] += 1.0;
        }
        rhs[0] = Complex64::new(0.0, 0.0);
        lu.solve(&mut rhs[1..]);
        let gain = (rhs[op] - rhs[on]).norm();
        // adjoint: y = A^-T (e_out - e_ref)
        adj.iter_mut().for_each(|v| *v = Complex64::new(0.0, 0.0));
        adj[op] += 1.0;
        adj[on] -= 1.0;
        adj[0] = Complex64::new(0.0, 0.0);
        lu.solve_transpose(&mut adj[1..]);
        adj[0] = Complex64::new(0.0, 0.0);
        srcs.clear();
        eng.noise_sources(f, &mut srcs);
        acc.iter_mut().for_each(|v| *v = 0.0);
        let mut total = 0.0;
        for s in &srcs {
            let z = match s.port {
                crate::ctx::NoisePort::Current(a, b) => (adj[b] - adj[a]).norm_sqr(),
                crate::ctx::NoisePort::Branch(br) => adj[br].norm_sqr(),
                crate::ctx::NoisePort::CurrentPair(a, b, c, d) => {
                    (adj[b] - adj[a] + adj[d] - adj[c]).norm_sqr()
                }
            };
            let p = z * s.psd;
            total += p;
            let mut add = |part: &'static str| {
                let idx = match keys.iter().position(|(d, q)| *d == s.dev && *q == part) {
                    Some(i) => i,
                    None => {
                        keys.push((s.dev.clone(), part));
                        acc.push(0.0);
                        key_cols.push(vec![0.0; k]);
                        keys.len() - 1
                    }
                };
                acc[idx] += p;
            };
            if !s.part.is_empty() {
                add(s.part);
            }
            add("");
        }
        for (i, v) in acc.iter().enumerate() {
            key_cols[i].push(v.sqrt());
        }
        gain_col.push(gain);
        onoise_col.push(total.sqrt());
        opts.report((k + 1) as f64 / freqs.len() as f64, f);
    }
    // LTspice order (oracle, sim2/noise_mix and analysis/noise_order): by
    // device type B, Q, M, C, W, D, L, J, R, S, V, then model definition
    // order (Q5 2N3904, Q4 2N3904, Q6 2N3906, Q7 2N2219A in
    // Educational/noise), then netlist order; a semiconductor's mechanisms
    // precede its total.
    let rank = |dev: &str| -> usize {
        if let Some((Some(r), _, _)) = order.get(dev) {
            return *r;
        }
        let leaf = dev.rsplit(':').next().unwrap_or(dev);
        match leaf.chars().next().map(|c| c.to_ascii_lowercase()) {
            Some('b') => 0,
            Some('q') => 10,
            Some('m') => 20,
            Some('c') => 30,
            Some('w') => 40,
            Some('d') => 50,
            Some('l') => 60,
            Some('j') => 70,
            Some('z') => 80,
            Some('r') => 90,
            Some('s') => 100,
            Some('v') => 110,
            _ => 120,
        }
    };
    let mut idx: Vec<usize> = (0..keys.len()).collect();
    // stable sort keeps the mechanisms in emission order
    idx.sort_by_key(|&i| {
        let (d, part) = &keys[i];
        let (_, model_pos, i) =
            order
                .get(d)
                .copied()
                .unwrap_or((None, (u32::MAX, u32::MAX), usize::MAX));
        (rank(d), model_pos, i, part.is_empty())
    });
    let mut vars = vec![
        Variable {
            name: "frequency".into(),
            kind: VarKind::Frequency,
        },
        Variable {
            name: "gain".into(),
            // a current-source input makes the gain a transimpedance
            kind: if in_branch.is_some() {
                VarKind::Gain
            } else {
                VarKind::Impedance
            },
        },
    ];
    let mut cols = vec![freqs.clone(), gain_col.clone()];
    for &i in &idx {
        let (d, part) = &keys[i];
        vars.push(Variable {
            name: if part.is_empty() {
                format!("v({d})")
            } else {
                format!("v({d}.{part})")
            },
            kind: VarKind::Voltage,
        });
        cols.push(std::mem::take(&mut key_cols[i]));
    }
    vars.push(Variable {
        name: "v(onoise)".into(),
        kind: VarKind::Voltage,
    });
    let inoise: Vec<f64> = onoise_col
        .iter()
        .zip(&gain_col)
        .map(|(o, g)| if *g > 0.0 { o / g } else { f64::INFINITY })
        .collect();
    cols.push(onoise_col);
    if in_branch.is_some() {
        vars.push(Variable {
            name: "v(inoise)".into(),
            kind: VarKind::Voltage,
        });
    } else {
        vars.push(Variable {
            name: "i(inoise)".into(),
            kind: VarKind::Current,
        });
    }
    cols.push(inoise);
    Ok(dataset(
        ckt,
        AnalysisKind::Noise,
        vars,
        vec![Run {
            params: vec![],
            columns: Columns::Real(cols),
            digital: Vec::new(),
        }],
        {
            // the raw header names the output node (and the reference of a
            // differential output), as LTspice writes them
            let mut meta = with_spacing(op_meta(m), sweep);
            let name = |n: usize| ckt.nodes.get(n).cloned().unwrap_or_default();
            if op != 0 {
                meta.push(("Output".into(), name(op)));
            }
            if on != 0 {
                meta.push(("Output Reference".into(), name(on)));
            }
            meta
        },
    ))
}

// ------------------------------------------------------------------ .tf

fn tf(
    ckt: &FlatCircuit,
    eng: &mut Engine,
    output: &OutputVar,
    input: &str,
) -> Result<Dataset, SimError> {
    let method = solve_op(eng, true)?;
    // The last load linearized the circuit at the OP: factor that Jacobian.
    let jac = eng.mat.clone();
    let n = eng.n_unknowns();
    let mut lu = LuSolver::<f64>::with_order(eng.pattern.clone(), eng.lu.order().to_vec());
    lu.factor(&jac[1..])
        .map_err(|_| SimError::Singular { node: "?".into() })?;
    let in_branch = eng.branch_of(input);
    let in_nodes = find_isource_nodes(ckt, input);
    if in_branch.is_none() && in_nodes.is_none() {
        return Err(SimError::Setup(format!(
            ".tf: unknown input source {input}"
        )));
    }
    // excitation of the input source
    let mut b = vec![0.0; n];
    if let Some(br) = in_branch {
        b[br] = 1.0;
    } else if let Some((p, m)) = in_nodes {
        b[p] -= 1.0;
        b[m] += 1.0;
    }
    lu.solve(&mut b[1..]);
    b[0] = 0.0;
    let (gain, out_name) = match output {
        OutputVar::Voltage(p, m) => {
            let (p, m) = (*p as usize, *m as usize);
            let name = if m == 0 {
                format!("v({})", ckt.nodes[p].to_lowercase())
            } else {
                format!(
                    "v({},{})",
                    ckt.nodes[p].to_lowercase(),
                    ckt.nodes[m].to_lowercase()
                )
            };
            (b[p] - b[m], name)
        }
        OutputVar::Current(dev) => {
            // LTspice: only a voltage source's current can be the output
            let is_vsource = ckt.elements.iter().any(|e| {
                e.name.eq_ignore_ascii_case(dev)
                    && e.kind == tspice_netlist::circuit::ElementKind::VoltageSource
            });
            let br = eng.branch_of(dev).filter(|_| is_vsource).ok_or_else(|| {
                SimError::Setup(format!(
                    ".TF output instance \"{}\" must be a voltage source.",
                    element_display(ckt, dev)
                ))
            })?;
            (b[br], format!("i({})", dev.to_lowercase()))
        }
    };
    let zin = if let Some(br) = in_branch {
        -1.0 / b[br]
    } else {
        let (p, m) = in_nodes.unwrap_or((0, 0));
        b[m] - b[p]
    };
    // output impedance: unit current into the output port
    let mut c = vec![0.0; n];
    let zout = match output {
        OutputVar::Voltage(p, m) => {
            let (p, m) = (*p as usize, *m as usize);
            c[p] += 1.0;
            c[m] -= 1.0;
            c[0] = 0.0;
            lu.solve(&mut c[1..]);
            c[p] - c[m]
        }
        // LTspice reports an infinite (1e20) output impedance for current outputs
        OutputVar::Current(_) => 1e20,
    };
    let vars = vec![
        Variable {
            name: "transfer_function".into(),
            kind: VarKind::Other,
        },
        Variable {
            name: format!("{}#input_impedance", element_display(ckt, input)),
            kind: VarKind::Impedance,
        },
        Variable {
            name: match output {
                OutputVar::Voltage(..) => format!("output_impedance_at_{out_name}"),
                OutputVar::Current(dev) => {
                    format!("{}#Output_impedance", element_display(ckt, dev))
                }
            },
            kind: VarKind::Impedance,
        },
    ];
    // LTspice types the gain `transfer` (oracle)
    let mut meta = vec![(
        "VarTypes".to_string(),
        "transfer\timpedance\timpedance".to_string(),
    )];
    meta.extend(op_meta(method));
    Ok(dataset(
        ckt,
        AnalysisKind::TransferFunction,
        vars,
        vec![Run {
            params: vec![],
            columns: Columns::Real(vec![vec![gain], vec![zin], vec![zout]]),
            digital: Vec::new(),
        }],
        meta,
    ))
}

fn find_isource_nodes(ckt: &FlatCircuit, name: &str) -> Option<(usize, usize)> {
    ckt.elements
        .iter()
        .find(|e| {
            e.name.eq_ignore_ascii_case(name)
                && e.kind == tspice_netlist::circuit::ElementKind::CurrentSource
        })
        .map(|e| (e.nodes[0] as usize, e.nodes[1] as usize))
}

#[cfg(test)]
mod stall_tests {
    use super::StallGuard;

    /// Feed `windows` windows of accepted steps, each advancing the time by
    /// `dt` and with `fails` Newton failures per window.
    fn feed(g: &mut StallGuard, t: &mut f64, windows: u32, dt: f64, fails: u64) {
        for _ in 0..windows {
            for k in 0..StallGuard::WINDOW {
                if k < fails {
                    g.fail();
                }
                *t += dt;
                g.accepted(*t);
            }
        }
    }

    #[test]
    fn crawling_newton_failures_stall_after_50_windows() {
        // bench issue 6: 1e-4 of the span per window, every fourth step failing
        let span = 1e-3;
        let (mut g, mut t) = (StallGuard::new(0.0, span), 0.0);
        let dt = span * 1e-4 / StallGuard::WINDOW as f64;
        feed(&mut g, &mut t, 49, dt, 2_500);
        assert!(!g.stalled());
        feed(&mut g, &mut t, 1, dt, 2_500);
        assert!(g.stalled());
        g.reset();
        assert!(!g.stalled());
    }

    #[test]
    fn slow_but_converging_run_never_stalls() {
        // a 1 MHz converter over 100 ms: each 10k-step window covers less
        // than 1e-3 of the span, but Newton rarely fails
        let span = 0.1;
        let (mut g, mut t) = (StallGuard::new(0.0, span), 0.0);
        let dt = span * 0.9e-3 / StallGuard::WINDOW as f64;
        feed(&mut g, &mut t, 200, dt, 1_999);
        assert!(!g.stalled());
    }

    #[test]
    fn a_recovering_window_restarts_the_count() {
        // bench bridge_tiny_rs_1u: slow windows broken by a fast one
        let span = 1e-3;
        let (mut g, mut t) = (StallGuard::new(0.0, span), 0.0);
        let slow = span * 1e-4 / StallGuard::WINDOW as f64;
        let fast = span * 1e-2 / StallGuard::WINDOW as f64;
        for _ in 0..5 {
            feed(&mut g, &mut t, 40, slow, 3_000);
            feed(&mut g, &mut t, 1, fast, 3_000);
        }
        assert!(!g.stalled());
        // and failures that keep the time moving are not a stall either
        feed(&mut g, &mut t, 100, fast, 5_000);
        assert!(!g.stalled());
    }
}
