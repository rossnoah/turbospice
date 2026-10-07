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
    match an {
        Analysis::Op => op(ckt, &mut eng),
        Analysis::Dc { sweeps } => dc(ckt, &mut eng, sweeps, opts),
        &Analysis::Tran {
            tstep,
            tstop,
            tstart,
            tmaxstep,
            uic,
            ..
        } => tran(
            ckt,
            &mut eng,
            TranSpec {
                tstep,
                tstop,
                tstart,
                tmaxstep,
                uic,
            },
            opts,
        ),
        Analysis::Ac { sweep } => ac(ckt, &mut eng, sweep, opts),
        Analysis::Tf {
            output,
            input_source,
        } => tf(ckt, &mut eng, output, input_source),
        Analysis::Noise { .. } => Err(SimError::Unsupported(".noise".into())),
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
    op(ckt, &mut eng)
}

// ------------------------------------------------------------------ sweeps

/// Points of a sweep, LTspice style: linear sweeps accumulate by addition
/// and append the stop value; log sweeps accumulate by multiplication.
pub fn sweep_points(s: &Sweep, ac: bool) -> Vec<f64> {
    match s {
        Sweep::List(v) => v.clone(),
        &Sweep::Lin { start, stop, step } => {
            if ac {
                // `.ac lin N f1 f2`: N points including both ends
                let n = step.round().max(1.0) as usize;
                if n == 1 {
                    return vec![start];
                }
                return (0..n)
                    .map(|i| start + (stop - start) * i as f64 / (n - 1) as f64)
                    .collect();
            }
            let mut out = Vec::new();
            if step == 0.0 || !step.is_finite() {
                return vec![start];
            }
            let dir = (stop - start).signum();
            let step = if dir != 0.0 && step.signum() != dir {
                -step
            } else {
                step
            };
            let tol = step.abs() * 1e-9;
            let mut v = start;
            let mut n = 0;
            while (dir >= 0.0 && v <= stop + tol) || (dir < 0.0 && v >= stop - tol) {
                out.push(v);
                v += step;
                n += 1;
                if n > 10_000_000 {
                    break;
                }
                if dir == 0.0 {
                    break;
                }
            }
            if let Some(&last) = out.last()
                && (last - stop).abs() > tol
            {
                out.push(stop);
            }
            out
        }
        &Sweep::Dec {
            start,
            stop,
            points,
        }
        | &Sweep::Oct {
            start,
            stop,
            points,
        } => {
            let base: f64 = if matches!(s, Sweep::Dec { .. }) {
                10.0
            } else {
                2.0
            };
            let ratio = base.powf(1.0 / points.max(1.0));
            let mut out = Vec::new();
            let mut f = start;
            let up = stop >= start;
            let ratio = if up { ratio } else { 1.0 / ratio };
            while (up && f <= stop * (1.0 + 1e-9)) || (!up && f >= stop * (1.0 - 1e-9)) {
                out.push(f);
                f *= ratio;
                if out.len() > 10_000_000 {
                    break;
                }
            }
            match out.last_mut() {
                Some(last) if ((*last - stop) / stop).abs() < 1e-6 => *last = stop,
                _ => out.push(stop),
            }
            out
        }
    }
}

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
    let pts: Vec<Vec<f64>> = sweeps
        .iter()
        .map(|s| sweep_points(&s.sweep, false))
        .collect();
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
        ("temp".to_string(), VarKind::Other)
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
    for g in eng.groups.iter_mut() {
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
        let m = solve_op(eng, true)?;
        meta.push(op_meta(m));
    }
    eng.ichold.ic_active = false;
    eng.states.fill_history();

    let plan = OutPlan::new(eng, &ckt.saves);
    let mut vars = vec![Variable {
        name: "time".into(),
        kind: VarKind::Time,
    }];
    vars.extend(plan.vars.iter().cloned());
    let mut col = RealCollector::new(vars.len());
    let mut vals = Vec::new();
    if spec.tstart <= 0.0 {
        if spec.uic {
            vals.clear();
            vals.resize(plan.vars.len(), 0.0);
        } else {
            plan.values(eng, &mut vals);
        }
        col.push(Some(0.0), &vals);
    }

    let mut hmax = spec
        .tmaxstep
        .or(eng.opts.maxstep)
        .filter(|v| *v > 0.0)
        .unwrap_or(tstop / 1024.0);
    hmax = hmax.min(tstop / 1024.0f64.max(1.0)).max(0.0);
    if let Some(m) = spec.tmaxstep.or(eng.opts.maxstep).filter(|v| *v > 0.0) {
        hmax = m;
    }
    for g in &eng.groups {
        let (_, ms) = g.time_hints();
        hmax = hmax.min(ms);
    }
    let hmin = (tstop * 1e-14).max(1e-21);
    let hmin_event = (hmax * 1e-4).max(hmin);
    let method = eng.method;
    let maxord = 2usize;
    let mut t = 0.0f64;
    let mut h = hmax * 1e-5;
    let mut hist = [h, h, h, h];
    let mut order = 1usize;
    let mut xprev = eng.x.clone();
    let mut nsteps = 0u64;
    let mut rejected = 0u64;
    let mut next_bp = eng.next_breakpoint(0.0);
    let itl4 = eng.opts.itl4.max(10);
    let mut fails_in_row = 0u32;
    let debug = std::env::var_os("TSPICE_DEBUG_TRAN").is_some();
    while t < tstop * (1.0 - 1e-12) {
        if opts.cancelled() {
            return Err(SimError::Cancelled);
        }
        // step selection
        let mut hstep = h.min(hmax).min(tstop - t);
        let mut hit_bp = false;
        if next_bp.is_finite() && t + hstep >= next_bp - hmin {
            hstep = next_bp - t;
            hit_bp = true;
        } else if next_bp.is_finite() && t + 2.0 * hstep > next_bp {
            // avoid leaving a sliver before the breakpoint
            hstep = 0.5 * (next_bp - t);
        }
        if t + hstep > tstop * (1.0 - 1e-12) {
            hstep = tstop - t;
        }
        let hs = [hstep, hist[0], hist[1], hist[2]];
        let integ = Integ::new(method, order, hs);
        let ctl = NewtonCtl {
            max_iter: itl4,
            integ: Some(integ),
            time: t + hstep,
            src_factor: 1.0,
            diag_gmin: 0.0,
            use_ic: false,
            init_junction: false,
        };
        match eng.newton(&ctl) {
            Ok(_) => {}
            Err(e) => {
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
                order = 1;
                rejected += 1;
                if h < hmin || fails_in_row > 60 {
                    return Err(SimError::TimestepTooSmall { time: t });
                }
                continue;
            }
        }
        fails_in_row = 0;
        // truncation error / event control
        let dt = eng.trunc(integ, hmin_event, &xprev);
        if debug {
            eprintln!("tran: t={t:e} h={hstep:e} order={order} lte_dt={dt:e}");
        }
        if dt < 0.9 * hstep && hstep > hmin * 2.0 {
            eng.states.restore();
            eng.x.copy_from_slice(&xprev);
            h = dt.max(hstep / 16.0).max(hmin);
            rejected += 1;
            continue;
        }
        // accept
        t += hstep;
        if hit_bp {
            t = next_bp;
        }
        nsteps += 1;
        eng.states.rotate();
        let tnow = t;
        let mut event = false;
        {
            let (x, st) = (&eng.x, &eng.states);
            for g in eng.groups.iter_mut() {
                g.accept(x, st, tnow);
                event |= g.take_event();
            }
        }
        // output uses the state just accepted (now in s[1] and copied to s[0])
        if t >= spec.tstart - hmin {
            plan.values(eng, &mut vals);
            col.push(Some(t), &vals);
        }
        xprev.copy_from_slice(&eng.x);
        hist = [hstep, hist[0], hist[1], hist[2]];
        let mut hnew = (2.0 * hstep).min(dt);
        if order < maxord && !hit_bp && !event {
            order += 1;
        }
        if event {
            order = 1;
        }
        if hit_bp {
            order = 1;
            let nb = eng.next_breakpoint(t);
            let gap = if nb.is_finite() { nb - t } else { hmax };
            hnew = hnew.min(0.1 * gap).min(hstep.max(hmax * 1e-5));
            next_bp = nb;
        }
        h = hnew.max(hmin);
        if nsteps % 256 == 0 {
            opts.report(t / tstop, t);
        }
    }
    let _ = (rejected, Method::Trap);
    meta.push((
        "Steps".into(),
        format!("{nsteps} accepted, {rejected} rejected"),
    ));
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
    let freqs = sweep_points(sweep, true);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweep_point_rules() {
        let p = sweep_points(
            &Sweep::Lin {
                start: 0.0,
                stop: 1.0,
                step: 0.3,
            },
            false,
        );
        assert_eq!(p.len(), 5);
        assert_eq!(*p.last().unwrap(), 1.0);
        let p = sweep_points(
            &Sweep::Dec {
                start: 1.0,
                stop: 1000.0,
                points: 10.0,
            },
            true,
        );
        assert_eq!(p.len(), 31);
        assert_eq!(*p.last().unwrap(), 1000.0);
        let p = sweep_points(
            &Sweep::Oct {
                start: 1.0,
                stop: 10.0,
                points: 3.0,
            },
            true,
        );
        assert_eq!(p.len(), 11);
        let p = sweep_points(
            &Sweep::Lin {
                start: 1.0,
                stop: 10.0,
                step: 10.0,
            },
            true,
        );
        assert_eq!(p.len(), 10);
        let p = sweep_points(
            &Sweep::Lin {
                start: 3.5,
                stop: 0.0,
                step: -0.05,
            },
            false,
        );
        assert_eq!(p.len(), 71);
    }
}
