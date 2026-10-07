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
    let mut ds = run_analysis(ckt, &mut eng, an, opts)?;
    for w in &eng.warnings {
        ds.meta.push(("Warning".into(), w.clone()));
    }
    Ok(ds)
}

fn run_analysis(
    ckt: &FlatCircuit,
    eng: &mut Engine,
    an: &Analysis,
    opts: &SimOptions,
) -> Result<Dataset, SimError> {
    match an {
        Analysis::Op => op(ckt, eng),
        Analysis::Dc { sweeps } => dc(ckt, eng, sweeps, opts),
        &Analysis::Tran {
            tstep,
            tstop,
            tstart,
            tmaxstep,
            uic,
            startup,
            ..
        } => tran(
            ckt,
            eng,
            TranSpec {
                tstep,
                tstop,
                tstart,
                tmaxstep,
                uic,
                startup,
            },
            opts,
        ),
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

fn dataset(
    ckt: &FlatCircuit,
    kind: AnalysisKind,
    vars: Vec<Variable>,
    runs: Vec<Run>,
    meta: Vec<(String, String)>,
) -> Dataset {
    Dataset {
        title: ckt.title.clone(),
        analysis: kind,
        variables: vars,
        runs,
        meta,
    }
}

fn op_meta(m: OpMethod) -> (String, String) {
    let s = match m {
        OpMethod::DirectNewton => "Direct Newton iteration succeeded in finding operating point.",
        OpMethod::GminStepping => "Gmin stepping succeeded in finding the operating point.",
        OpMethod::SourceStepping => "Source stepping succeeded in finding the operating point.",
        OpMethod::PseudoTransient => {
            "Pseudo-transient analysis succeeded in finding the operating point."
        }
    };
    ("OpMethod".into(), s.into())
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

fn op(ckt: &FlatCircuit, eng: &mut Engine) -> Result<Dataset, SimError> {
    let m = solve_op(eng, true)?;
    let plan = OutPlan::new(eng, &ckt.saves);
    let mut vals = Vec::new();
    plan.values(eng, &mut vals);
    let cols = vals.iter().map(|v| vec![*v]).collect();
    Ok(dataset(
        ckt,
        AnalysisKind::Operating,
        plan.vars.clone(),
        vec![Run {
            params: vec![],
            columns: Columns::Real(cols),
        }],
        vec![op_meta(m)],
    ))
}

/// Operating point dataset for the OP preceding another analysis (`.op.raw`).
pub fn op_dataset(ckt: &FlatCircuit) -> Result<Dataset, SimError> {
    let mut eng = Engine::new(ckt)?;
    if matches!(
        ckt.analyses.first(),
        Some(Analysis::Tran { startup: true, .. })
    ) {
        eng.src_scale = 0.0;
    }
    op(ckt, &mut eng)
}

// ------------------------------------------------------------------ sweeps

// ------------------------------------------------------------------ .dc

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
    let axis_name = if sweeps[0].source.eq_ignore_ascii_case("temp") {
        ("temperature".to_string(), VarKind::Other)
    } else {
        (crate::ctx::dev_display(&sweeps[0].source), VarKind::Voltage)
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
            if !ok {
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
            plan.values(eng, &mut vals);
            col.push(Some(v), &vals);
            opts.stream_point(v, &vals, &mut sbuf);
            done += 1;
            opts.report(done as f64 / total as f64, v);
        }
        runs.push(col.into_run(params));
    }
    Ok(dataset(ckt, AnalysisKind::DcSweep, vars, runs, vec![]))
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
}

/// Duration of the `.tran startup` source ramp (oracle OQ-A5).
const STARTUP_RAMP: f64 = 20e-6;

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
    for g in eng.groups.iter_mut() {
        g.check_tran()?;
        g.resolve_tran(spec.tstep, tstop);
    }
    let mut meta = Vec::new();
    if spec.uic {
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
        let m = solve_op(eng, true)?;
        meta.push(op_meta(m));
    }
    eng.ichold.ic_active = false;
    eng.states.fill_history();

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
    if spec.tstart <= 0.0 {
        if spec.uic {
            vals.clear();
            vals.resize(plan_out.vars.len(), 0.0);
        } else {
            plan_out.values(eng, &mut vals);
        }
        col.push(Some(0.0), &vals);
        opts.stream_point(0.0, &vals, &mut sbuf);
    }

    // Maximum step: dTmax / `.options maxstep`, else Tstop/1024 (oracle
    // OQ-A6, also when Tstep is given).
    let mut hmax = spec
        .tmaxstep
        .or(eng.opts.maxstep)
        .filter(|v| *v > 0.0)
        .unwrap_or(tstop / 1024.0);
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
    let mut t = 0.0f64;
    // First step: hmax*1e-5, but at most 1 ns and Tstep/100 (oracle:
    // `.tran 0 5m 0 1m` starts with 1 ns, `.tran 10p 10m` with 0.1 fs).
    let mut h = (hmax * 1e-5).min(1e-9);
    if spec.tstep > 0.0 {
        h = h.min(spec.tstep / 100.0);
    }
    let mut hist = [h, h, h, h];
    // Behavioral-source step control (oracle, re/docs/spec/answers.md
    // "B-source step control"): `intent` is the planned step before the
    // hmax cap, which keeps doubling while the actual step is capped;
    // `trip_rest` is the step after a `tripdt` step.
    let mut intent = h;
    let mut trip_rest: Option<f64> = None;
    let mut order = 1usize;
    let mut first = true;
    // steps after a discontinuity whose LTE history spans the jump
    let mut lte_skip = 0u32;
    let mut xprev = eng.x.clone();
    let mut xprev2 = eng.x.clone();
    let mut have_prev2 = false;
    let predict = std::env::var_os("TSPICE_NO_PREDICT").is_none();
    let mut nsteps = 0u64;
    let mut rejected = 0u64;
    let tstart_bp = if spec.tstart > 0.0 && spec.tstart < tstop {
        spec.tstart
    } else {
        f64::INFINITY
    }
    .min(if spec.startup && STARTUP_RAMP < tstop {
        STARTUP_RAMP
    } else {
        f64::INFINITY
    });
    // the ramp breakpoint must be hit even when Tstart comes later
    let tstart_bp2 = if spec.tstart > STARTUP_RAMP && spec.startup && spec.tstart < tstop {
        spec.tstart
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
    let next_hard = |eng: &Engine, t: f64| -> f64 {
        let b = skip(&|x| eng.next_breakpoint(x), t);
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
    let mut next_bp = next_hard(eng, 0.0);
    let mut next_cn = next_corner(eng, 0.0);
    let itl4 = eng.opts.itl4.max(10);
    let mut fails_in_row = 0u32;
    let debug = std::env::var_os("TSPICE_DEBUG_TRAN").is_some();
    while t < tstop * (1.0 - 1e-12) {
        if opts.cancelled() {
            return Err(SimError::Cancelled);
        }
        // `h` is the planned step, not yet capped by hmax
        let plan = h;
        let mut hstep = plan.min(hmax);
        let mut hit_bp = false;
        let mut hit_corner = false;
        let stop = next_bp.min(next_cn).min(tstop);
        if t + hstep >= stop - hmin {
            hstep = stop - t;
            hit_bp = (stop - next_bp).abs() <= hmin;
            hit_corner = !hit_bp && (stop - next_cn).abs() <= hmin;
        }
        let hs = [hstep, hist[0], hist[1], hist[2]];
        let integ = Integ::new(method, order, hs);
        if spec.startup {
            eng.src_scale = ((t + hstep) / STARTUP_RAMP).min(1.0);
        }
        if predict && have_prev2 && order >= 2 {
            // linear extrapolation of the last two accepted points as the
            // Newton starting point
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
        if let Err(e) = eng.newton(&ctl) {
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
            fails_in_row += 1;
            h = hstep / 8.0;
            intent = h;
            trip_rest = None;
            order = 1;
            rejected += 1;
            if h < hmin || fails_in_row > 60 {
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
            if lte_skip > 0 && !force {
                // the divided differences still include the discontinuity
                lte = f64::INFINITY;
            }
            if (lte < 0.9 * hstep || (force && lte < hstep)) && hstep > hmin * 2.0 {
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
                if lte2 > 1.05 * hstep {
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
        if t >= spec.tstart - hmin {
            plan_out.values(eng, &mut vals);
            col.push(Some(t), &vals);
            opts.stream_point(t, &vals, &mut sbuf);
        }
        std::mem::swap(&mut xprev, &mut xprev2);
        xprev.copy_from_slice(&eng.x);
        have_prev2 = true;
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
            growth.min(lte)
        };
        let hint = eng.step_hint(t);
        hnew = hnew.min(hint);
        // planned step before the hmax cap: doubles while capped
        let capped = !first && !hit_bp && !hit_corner && plan > hstep * (1.0 + 1e-12);
        let mut intent_next = if capped {
            (2.0 * intent.max(hstep)).min(lte).min(hint)
        } else {
            hnew
        };
        let intent_taken = intent.max(hstep);
        let was_first = first;
        first = false;
        lte_skip = lte_skip.saturating_sub(1);
        if event {
            // discontinuity: restart with backward Euler (no trap ringing)
            order = 1;
            lte_skip = 1;
        }
        if restart {
            // after a located switch event: 16x the crossing step (oracle),
            // then the usual doubling
            hnew = 16.0 * hstep;
        }
        if hit_bp {
            order = 1;
            let nb = next_hard(eng, t).min(tstop);
            let gap = if nb > t { nb - t } else { hmax };
            hnew = hnew.min(0.1 * plan.min(hmax).min(gap));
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
        h = hnew.max(hmin);
        if nsteps.is_multiple_of(256) {
            opts.report(t / tstop, t);
        }
    }
    let _ = (rejected, Method::Trap);
    meta.push((
        "Steps".into(),
        format!("{nsteps} accepted, {rejected} rejected"),
    ));
    meta.push(("Iterations".into(), eng.total_iters.to_string()));
    if std::env::var_os("TSPICE_STATS").is_some() {
        eprintln!(
            "tran stats: {nsteps} steps accepted, {rejected} rejected, {} Newton iterations, {} LU factorizations, {} refactorizations ({} skipped, {} columns), n={} lu_nnz={}",
            eng.total_iters,
            eng.lu.n_factor,
            eng.lu.n_refactor,
            eng.lu.n_skipped,
            eng.lu.n_cols_refactored,
            eng.lu.dim(),
            eng.lu.lu_nnz()
        );
    }
    opts.report(1.0, tstop);
    Ok(dataset(
        ckt,
        AnalysisKind::Transient,
        vars,
        vec![col.into_run(vec![])],
        meta,
    ))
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
    let plan = OutPlan::new(eng, &ckt.saves);
    let mut vars = vec![Variable {
        name: "frequency".into(),
        kind: VarKind::Frequency,
    }];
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
        }],
        vec![op_meta(m)],
    ))
}

// ------------------------------------------------------------------ .noise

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
    // device order = netlist order
    let order: std::collections::HashMap<String, usize> = ckt
        .elements
        .iter()
        .enumerate()
        .map(|(i, e)| {
            (
                ckt.display_names
                    .get(&e.name)
                    .cloned()
                    .unwrap_or_else(|| e.name.clone()),
                i,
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
    // LTspice order (oracle, sim2/noise_mix): by device type Q, M, C, D, J,
    // R, S, then netlist order; a semiconductor's mechanisms precede its
    // total.
    let rank = |dev: &str| -> usize {
        let leaf = dev.rsplit(':').next().unwrap_or(dev);
        match leaf.chars().next().map(|c| c.to_ascii_lowercase()) {
            Some('q') => 0,
            Some('m') => 1,
            Some('c') => 2,
            Some('d') => 3,
            Some('j') => 4,
            Some('r') => 5,
            Some('s') => 6,
            Some('w') => 7,
            _ => 8,
        }
    };
    let mut idx: Vec<usize> = (0..keys.len()).collect();
    // stable sort keeps the mechanisms in emission order
    idx.sort_by_key(|&i| {
        let (d, part) = &keys[i];
        (
            rank(d),
            order.get(d).copied().unwrap_or(usize::MAX),
            part.is_empty(),
        )
    });
    let mut vars = vec![
        Variable {
            name: "frequency".into(),
            kind: VarKind::Frequency,
        },
        Variable {
            name: "gain".into(),
            kind: VarKind::Gain,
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
        }],
        vec![op_meta(m)],
    ))
}

// ------------------------------------------------------------------ .tf

fn tf(
    ckt: &FlatCircuit,
    eng: &mut Engine,
    output: &OutputVar,
    input: &str,
) -> Result<Dataset, SimError> {
    solve_op(eng, true)?;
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
            let br = eng
                .branch_of(dev)
                .ok_or_else(|| SimError::Setup(format!(".tf: unknown current I({dev})")))?;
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
            name: format!("{}#input_impedance", crate::ctx::dev_display(input)),
            kind: VarKind::Other,
        },
        Variable {
            name: match output {
                OutputVar::Voltage(..) => format!("output_impedance_at_{out_name}"),
                OutputVar::Current(dev) => {
                    format!("{}#Output_impedance", crate::ctx::dev_display(dev))
                }
            },
            kind: VarKind::Other,
        },
    ];
    Ok(dataset(
        ckt,
        AnalysisKind::TransferFunction,
        vars,
        vec![Run {
            params: vec![],
            columns: Columns::Real(vec![vec![gain], vec![zin], vec![zout]]),
        }],
        vec![],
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
