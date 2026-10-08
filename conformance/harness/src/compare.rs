//! Comparison metrics: point values, waveforms, edges, `.meas`, `.four`.

use crate::corpus::{CaseMeta, Limits};
use num_complex::Complex64;
use serde::{Deserialize, Serialize};
use tspice_wave::dataset::Dataset;
use tspice_wave::interp::{self, Edge};

/// One compared quantity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Check {
    /// `op`, `wave`, `edge`, `meas`, `four`, `struct`.
    pub kind: String,
    /// What was compared (`V(out)`, `vmax`, `run 2 V(out)`, ...).
    pub name: String,
    pub pass: bool,
    /// Headline error (relative/normalised, see `detail`).
    pub error: f64,
    /// Limit it was judged against.
    pub limit: f64,
    pub detail: String,
}

fn check(kind: &str, name: String, error: f64, limit: f64, detail: String) -> Check {
    Check {
        kind: kind.into(),
        name,
        pass: error <= limit && error.is_finite(),
        error,
        limit,
        detail,
    }
}

fn fail(kind: &str, name: String, detail: String) -> Check {
    Check {
        kind: kind.into(),
        name,
        pass: false,
        error: f64::INFINITY,
        limit: 0.0,
        detail,
    }
}

fn find_var(ds: &Dataset, name: &str) -> Option<usize> {
    ds.var_index(name)
}

/// Relative error with an absolute floor: |a-b| / (|b| + abstol/reltol).
fn rel_err(ours: Complex64, golden: Complex64, l: &Limits) -> f64 {
    let floor = if l.reltol > 0.0 {
        l.abstol / l.reltol
    } else {
        l.abstol
    };
    if ours == golden {
        // also infinite values (`.fra` margins that were not found)
        return 0.0;
    }
    (ours - golden).norm() / (golden.norm() + floor)
}

/// Compare datasets that hold one point per run (`.op`, `.tf`, stepped `.op`).
pub fn compare_points(kind: &str, ours: &Dataset, golden: &Dataset, l: &Limits) -> Vec<Check> {
    compare_points_only(kind, ours, golden, l, &[])
}

/// [`compare_points`] restricted to `signals` (all variables if empty).
pub fn compare_points_only(
    kind: &str,
    ours: &Dataset,
    golden: &Dataset,
    l: &Limits,
    signals: &[String],
) -> Vec<Check> {
    let mut out = Vec::new();
    if ours.runs.len() != golden.runs.len() {
        out.push(fail(
            "struct",
            format!("{kind} runs"),
            format!("{} runs vs LTspice {}", ours.runs.len(), golden.runs.len()),
        ));
        return out;
    }
    for (gi, gv) in golden.variables.iter().enumerate() {
        if !signals.is_empty() && !signals.iter().any(|s| s.eq_ignore_ascii_case(&gv.name)) {
            continue;
        }
        let Some(oi) = find_var(ours, &gv.name) else {
            out.push(fail(
                "struct",
                gv.name.clone(),
                format!("{kind}: variable missing"),
            ));
            continue;
        };
        for (r, (gr, or)) in golden.runs.iter().zip(&ours.runs).enumerate() {
            if gr.is_empty() || or.is_empty() {
                continue;
            }
            let g = gr.columns.get(gi, 0);
            let o = or.columns.get(oi, 0);
            let name = if golden.runs.len() > 1 {
                format!("run {} {}", r + 1, gv.name)
            } else {
                gv.name.clone()
            };
            out.push(check(
                kind,
                name,
                rel_err(o, g, l),
                l.reltol,
                format!("ours {o} vs LTspice {g}"),
            ));
        }
    }
    out
}

/// Waveform comparison metrics for one signal in one run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaveMetrics {
    pub points: usize,
    /// max |ours - golden| / scale
    pub max_err: f64,
    /// rms(ours - golden) / scale
    pub nrms: f64,
    /// max |golden| over the run
    pub scale: f64,
}

/// Interpolate `ours` onto the golden axis (inside the common span) and measure.
pub fn wave_metrics(
    gx: &[f64],
    gy: &[Complex64],
    ox: &[f64],
    oy: &[Complex64],
) -> Option<WaveMetrics> {
    wave_metrics_weighted(gx, gy, ox, oy, false)
}

/// Like [`wave_metrics`]; with `time_weighted` the RMS error is the RMS over
/// the axis (each golden sample weighted by the axis span it represents),
/// so that a pile-up of golden samples at a switching edge (event location
/// refines the step down to round-off) does not dominate the error.
pub fn wave_metrics_weighted(
    gx: &[f64],
    gy: &[Complex64],
    ox: &[f64],
    oy: &[Complex64],
    time_weighted: bool,
) -> Option<WaveMetrics> {
    if gx.len() < 2 || ox.len() < 2 {
        return None;
    }
    let (olo, ohi) = (ox[0].min(ox[ox.len() - 1]), ox[0].max(ox[ox.len() - 1]));
    let ore: Vec<f64> = oy.iter().map(|z| z.re).collect();
    let oim: Vec<f64> = oy.iter().map(|z| z.im).collect();
    let mut se = 0.0;
    let mut sw = 0.0;
    let mut me: f64 = 0.0;
    let mut n = 0;
    for (x, g) in gx.iter().zip(gy) {
        if *x < olo || *x > ohi {
            continue;
        }
        let o = Complex64::new(interp::interp(ox, &ore, *x), interp::interp(ox, &oim, *x));
        let e = (o - g).norm();
        if !time_weighted {
            se += e * e;
            sw += 1.0;
        }
        me = me.max(e);
        n += 1;
    }
    if n == 0 {
        return None;
    }
    if time_weighted {
        // L2 norm of the difference of the two piecewise-linear waveforms
        // over the common span (union of both time grids, trapezoidal rule)
        let gre: Vec<f64> = gy.iter().map(|z| z.re).collect();
        let gim: Vec<f64> = gy.iter().map(|z| z.im).collect();
        let lo = olo.max(gx[0].min(gx[gx.len() - 1]));
        let hi = ohi.min(gx[0].max(gx[gx.len() - 1]));
        let mut xs: Vec<f64> = gx
            .iter()
            .chain(ox.iter())
            .copied()
            .filter(|x| *x >= lo && *x <= hi)
            .collect();
        xs.sort_by(f64::total_cmp);
        xs.dedup();
        let err = |x: f64| {
            let o = Complex64::new(interp::interp(ox, &ore, x), interp::interp(ox, &oim, x));
            let g = Complex64::new(interp::interp(gx, &gre, x), interp::interp(gx, &gim, x));
            (o - g).norm_sqr()
        };
        let mut prev: Option<(f64, f64)> = None;
        for x in xs {
            let e2 = err(x);
            if let Some((px, pe)) = prev {
                se += 0.5 * (e2 + pe) * (x - px);
                sw += x - px;
            }
            prev = Some((x, e2));
        }
    }
    let scale = gy.iter().map(|z| z.norm()).fold(0.0, f64::max).max(1e-30);
    Some(WaveMetrics {
        points: n,
        max_err: me / scale,
        nrms: if sw > 0.0 { (se / sw).sqrt() } else { 0.0 } / scale,
        scale,
    })
}

/// Edge timing between golden and ours at `level`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeMetrics {
    pub level: f64,
    pub golden_edges: usize,
    pub our_edges: usize,
    /// max |t_ours - t_golden| over matched edges / axis span
    pub max_dt: f64,
    pub mean_dt: f64,
}

/// Drops pairs of opposite crossings between which the signal never leaves
/// `level +- band` (a glitch on the level, not an edge).
fn debounce(x: &[f64], y: &[f64], level: f64, band: f64, cs: Vec<(f64, Edge)>) -> Vec<(f64, Edge)> {
    let mut out: Vec<(f64, Edge)> = Vec::with_capacity(cs.len());
    for c in cs {
        if let Some(&(t0, d0)) = out.last()
            && d0 != c.1
        {
            let i0 = x.partition_point(|&v| v <= t0);
            let i1 = x.partition_point(|&v| v < c.0);
            let excursion = y[i0..i1.max(i0)]
                .iter()
                .map(|v| (v - level).abs())
                .fold(0.0, f64::max);
            if excursion < band {
                out.pop();
                continue;
            }
        }
        out.push(c);
    }
    out
}

pub fn edge_metrics(
    gx: &[f64],
    gy: &[f64],
    ox: &[f64],
    oy: &[f64],
    level: Option<f64>,
) -> Option<EdgeMetrics> {
    if gx.len() < 2 || ox.len() < 2 {
        return None;
    }
    let (mn, mx) = gy.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, &v| {
        (a.0.min(v), a.1.max(v))
    });
    let level = match level {
        Some(l) if l.is_finite() => l,
        _ => 0.5 * (mn + mx),
    };
    // ringing of less than 1% of the golden swing around the level is not
    // an edge (numerical trap ringing on a slow ramp through the level)
    let band = 0.01 * (mx - mn).abs();
    let ge = debounce(gx, gy, level, band, interp::crossings(gx, gy, level));
    let oe = debounce(ox, oy, level, band, interp::crossings(ox, oy, level));
    let span = (gx[gx.len() - 1] - gx[0]).abs().max(1e-300);
    // match edges in order, by direction
    let mut dts = Vec::new();
    for dir in [Edge::Rise, Edge::Fall] {
        let g: Vec<f64> = ge.iter().filter(|e| e.1 == dir).map(|e| e.0).collect();
        let o: Vec<f64> = oe.iter().filter(|e| e.1 == dir).map(|e| e.0).collect();
        for (a, b) in g.iter().zip(&o) {
            dts.push((a - b).abs() / span);
        }
    }
    let max_dt = dts.iter().copied().fold(0.0, f64::max);
    let mean_dt = if dts.is_empty() {
        0.0
    } else {
        dts.iter().sum::<f64>() / dts.len() as f64
    };
    Some(EdgeMetrics {
        level,
        golden_edges: ge.len(),
        our_edges: oe.len(),
        max_dt,
        mean_dt,
    })
}

/// Compare multi-point datasets (transient, AC, DC, noise) signal by signal.
/// `vars=exact`: the vector names of one file must match LTspice's exactly
/// (names, case and order), and the file must exist on both sides or neither.
pub fn compare_var_names(
    file: &str,
    ours: Option<&Dataset>,
    golden: Option<&Dataset>,
) -> Option<Check> {
    // with the type column as the .raw has it (`transfer_function:transfer`)
    // and the alias column (`Ix(u1:p)=Ix(u1:in+)`)
    let names = |d: &Dataset| {
        let types: Vec<String> = match d.meta_get("VarTypes") {
            Some(t) => t.split('\t').map(str::to_ascii_lowercase).collect(),
            None => d
                .variables
                .iter()
                .map(|v| v.kind.raw_type_name().to_ascii_lowercase())
                .collect(),
        };
        d.variables
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let ty = types.get(i).map_or("", String::as_str);
                match d.alias_of(&v.name) {
                    Some(a) => format!("{}:{ty}={a}", v.name),
                    None => format!("{}:{ty}", v.name),
                }
            })
            .collect::<Vec<_>>()
    };
    let detail = match (ours, golden) {
        (None, None) => return None,
        (Some(_), None) => format!("we write a {file}; LTspice does not"),
        (None, Some(_)) => format!("LTspice writes a {file}; we do not"),
        (Some(o), Some(g)) => {
            let (a, b) = (names(o), names(g));
            if a == b {
                return Some(Check {
                    kind: "struct".into(),
                    name: format!("{file} vectors"),
                    pass: true,
                    error: 0.0,
                    limit: 0.0,
                    detail: format!("{} vectors", a.len()),
                });
            }
            format!("ours [{}] vs LTspice [{}]", a.join(" "), b.join(" "))
        }
    };
    Some(fail("struct", format!("{file} vectors"), detail))
}

pub fn compare_waves(ours: &Dataset, golden: &Dataset, meta: &CaseMeta) -> Vec<Check> {
    let l = &meta.limits;
    let mut out = Vec::new();
    if ours.runs.len() != golden.runs.len() {
        out.push(fail(
            "struct",
            "runs".into(),
            format!("{} runs vs LTspice {}", ours.runs.len(), golden.runs.len()),
        ));
        return out;
    }
    // A transient must cover the same time span (a `.tran steady` run stops
    // early and may keep only its last cycles).
    if golden.analysis == tspice_wave::dataset::AnalysisKind::Transient {
        for (r, (gr, or)) in golden.runs.iter().zip(&ours.runs).enumerate() {
            let (gx, ox) = (gr.axis(), or.axis());
            if let (Some(&g0), Some(&g1), Some(&o0), Some(&o1)) =
                (gx.first(), gx.last(), ox.first(), ox.last())
            {
                let span = (g1 - g0).abs().max(1e-300);
                let err = ((o0 - g0).abs()).max((o1 - g1).abs()) / span;
                out.push(check(
                    "struct",
                    format!("run {} time span", r + 1),
                    err,
                    1e-3,
                    format!("ours {o0:e}..{o1:e} vs LTspice {g0:e}..{g1:e}"),
                ));
            }
        }
    }
    if l.points.is_finite() && golden.analysis == tspice_wave::dataset::AnalysisKind::Transient {
        for (r, (gr, or)) in golden.runs.iter().zip(&ours.runs).enumerate() {
            let (g, o) = (gr.axis().len(), or.axis().len());
            let ratio = o.max(g) as f64 / o.min(g).max(1) as f64 - 1.0;
            let name = if golden.runs.len() > 1 {
                format!("run {} time points", r + 1)
            } else {
                "time points".into()
            };
            out.push(check(
                "points",
                name,
                ratio,
                l.points,
                format!("{o} points vs LTspice {g}"),
            ));
        }
    }
    let switching = meta.edge_level.is_some();
    for (gi, gv) in golden.variables.iter().enumerate().skip(1) {
        if !meta.signals.is_empty()
            && !meta
                .signals
                .iter()
                .any(|s| s.eq_ignore_ascii_case(&gv.name))
        {
            continue;
        }
        let Some(oi) = find_var(ours, &gv.name) else {
            out.push(fail("struct", gv.name.clone(), "variable missing".into()));
            continue;
        };
        let edges_here = switching
            && (meta.edge_signals.is_empty()
                || meta
                    .edge_signals
                    .iter()
                    .any(|s| s.eq_ignore_ascii_case(&gv.name)));
        for (r, (gr, or)) in golden.runs.iter().zip(&ours.runs).enumerate() {
            let name = if golden.runs.len() > 1 {
                format!("run {} {}", r + 1, gv.name)
            } else {
                gv.name.clone()
            };
            let (gx, ox) = (gr.axis(), or.axis());
            let (gy, oy) = (gr.columns.complex(gi), or.columns.complex(oi));
            let time_weighted = golden.analysis == tspice_wave::dataset::AnalysisKind::Transient;
            let Some(mut m) = wave_metrics_weighted(&gx, &gy, &ox, &oy, time_weighted) else {
                out.push(fail("wave", name, "no overlapping data".into()));
                continue;
            };
            // A signal that is zero up to round-off (e.g. the pin current of
            // an unloaded output) is judged against the absolute tolerance.
            if m.scale < l.abstol {
                let k = m.scale / l.abstol;
                m.max_err *= k;
                m.nrms *= k;
                m.scale = l.abstol;
            }
            let detail = format!(
                "nrms {:.3e}, max {:.3e} (scale {:.4e}, {} pts)",
                m.nrms, m.max_err, m.scale, m.points
            );
            out.push(check(
                "wave",
                format!("{name} nrms"),
                m.nrms,
                l.nrms,
                detail.clone(),
            ));
            if !edges_here {
                out.push(check(
                    "wave",
                    format!("{name} max"),
                    m.max_err,
                    l.maxerr,
                    detail,
                ));
            } else if let Some(e) = edge_metrics(
                &gx,
                &gr.columns.real(gi),
                &ox,
                &or.columns.real(oi),
                meta.edge_level,
            ) {
                let d = format!(
                    "{} edges vs LTspice {} at level {}; max dt {:.3e}, mean {:.3e} of span",
                    e.our_edges, e.golden_edges, e.level, e.max_dt, e.mean_dt
                );
                if e.our_edges != e.golden_edges {
                    out.push(fail("edge", name, d));
                } else {
                    out.push(check("edge", name, e.max_dt, l.edge_tol, d));
                }
            }
        }
    }
    out
}

/// Compare our `.meas` results with LTspice's `.db` rows.
pub fn compare_meas(
    ours: &[Vec<tspice_wave::meas::MeasResult>],
    golden_rows: &[tspice_wave::meas::db::DbResult],
    l: &Limits,
) -> Vec<Check> {
    let mut out = Vec::new();
    for row in golden_rows {
        let label = if row.step > 1 || ours.len() > 1 {
            format!("{} step {}", row.name, row.step)
        } else {
            row.name.clone()
        };
        let Some(r) = ours
            .get(row.step as usize - 1)
            .and_then(|v| v.iter().find(|r| r.name.eq_ignore_ascii_case(&row.name)))
        else {
            out.push(fail("meas", label, "measurement missing".into()));
            continue;
        };
        if r.success != row.success {
            out.push(fail(
                "meas",
                label,
                format!(
                    "success {} vs LTspice {} ({})",
                    r.success,
                    row.success,
                    r.error.clone().unwrap_or_default()
                ),
            ));
            continue;
        }
        if !row.success {
            out.push(check("meas", label, 0.0, l.reltol, "both failed".into()));
            continue;
        }
        let (g, o) = if row.mtype == 3 {
            (
                Complex64::new(row.at.unwrap_or(0.0), 0.0),
                Complex64::new(r.at.unwrap_or(f64::NAN), 0.0),
            )
        } else {
            (
                Complex64::new(
                    row.re.unwrap_or(0.0),
                    if row.complex {
                        row.im.unwrap_or(0.0)
                    } else {
                        0.0
                    },
                ),
                r.value
                    .map(|v| {
                        if row.complex {
                            v
                        } else {
                            Complex64::new(v.re, 0.0)
                        }
                    })
                    .unwrap_or(Complex64::new(f64::NAN, 0.0)),
            )
        };
        out.push(check(
            "meas",
            label,
            rel_err(o, g, l),
            l.reltol,
            format!("ours {o} vs LTspice {g}"),
        ));
    }
    out
}

/// Compare `.four` blocks.
pub fn compare_four(
    ours: &[tspice_wave::fft::Fourier],
    golden: &[tspice_wave::fft::Fourier],
    l: &Limits,
) -> Vec<Check> {
    let mut out = Vec::new();
    let mut used = vec![false; ours.len()];
    for g in golden {
        let pick = ours.iter().enumerate().find(|(i, o)| {
            !used[*i]
                && o.trace.eq_ignore_ascii_case(&g.trace)
                && o.harmonics.len() == g.harmonics.len()
        });
        let Some((i, o)) = pick else {
            out.push(fail(
                "four",
                g.trace.clone(),
                "no matching .four result".into(),
            ));
            continue;
        };
        used[i] = true;
        let a1 = g.harmonics.first().map_or(1.0, |h| h.0).max(1e-30);
        // printed with 4 digits: never ask for better than 1e-3
        let tol = l.reltol.max(2e-3);
        let mut worst: f64 = 0.0;
        for (k, (ga, _)) in g.harmonics.iter().enumerate() {
            let oa = o.harmonics[k].0;
            worst = worst.max((oa - ga).abs() / (ga.abs() + 0.05 * a1));
        }
        out.push(check(
            "four",
            format!("{} harmonics", g.trace),
            worst,
            tol,
            format!("THD {:.4}% vs LTspice {:.4}%", o.total_thd, g.total_thd),
        ));
        // percent values; 1 percentage point floor
        let thd = (o.total_thd - g.total_thd).abs() / (g.total_thd + 1.0);
        out.push(check(
            "four",
            format!("{} THD", g.trace),
            thd,
            tol,
            format!("{:.6}% vs {:.6}%", o.total_thd, g.total_thd),
        ));
    }
    out
}

/// Compare a `.wav` file with LTspice's: header, frame count, and samples
/// (full-scale units; one LSB of slack for rounding).
pub fn compare_wav(
    name: &str,
    ours: &tspice_wave::wav::Wav,
    golden: &tspice_wave::wav::Wav,
    l: &Limits,
) -> Vec<Check> {
    let mut out = Vec::new();
    let frames = |w: &tspice_wave::wav::Wav| w.channels.first().map_or(0, |c| c.len());
    if ours.rate != golden.rate
        || ours.bits != golden.bits
        || ours.channels.len() != golden.channels.len()
        || frames(ours) != frames(golden)
    {
        out.push(fail(
            "wav",
            name.to_string(),
            format!(
                "format/size differ: {} Hz {} bit {} ch {} frames vs LTspice {} Hz {} bit {} ch {} frames",
                ours.rate,
                ours.bits,
                ours.channels.len(),
                frames(ours),
                golden.rate,
                golden.bits,
                golden.channels.len(),
                frames(golden)
            ),
        ));
        return out;
    }
    let lsb = 2f64.powi(1 - golden.bits.min(31) as i32);
    for (c, (o, g)) in ours.channels.iter().zip(&golden.channels).enumerate() {
        let mut worst: f64 = 0.0;
        let mut at = 0;
        for (k, (a, b)) in o.iter().zip(g).enumerate() {
            let e = (a - b).abs();
            if e > worst {
                worst = e;
                at = k;
            }
        }
        out.push(check(
            "wav",
            format!("{name} ch{}", c + 1),
            worst,
            (1.01 * lsb).max(l.nrms),
            format!("max |error| {worst:.3e} full scale at frame {at}"),
        ));
    }
    out
}

/// `.fra` result files: the same frequencies, and every common variable
/// within `fra_tol` relative (complex) error at each frequency.
pub fn compare_fra(file: &str, ours: &Dataset, golden: &Dataset, l: &Limits) -> Vec<Check> {
    let mut out = Vec::new();
    let (Some(o), Some(g)) = (ours.runs.last(), golden.runs.last()) else {
        return out;
    };
    let (fo, fg) = (o.axis(), g.axis());
    let same_axis = fo.len() == fg.len()
        && fo
            .iter()
            .zip(&fg)
            .all(|(a, b)| (a - b).abs() <= 1e-9 * b.abs().max(1.0));
    out.push(Check {
        kind: "fra".into(),
        name: format!("{file} frequencies"),
        pass: same_axis,
        error: if same_axis { 0.0 } else { 1.0 },
        limit: 0.0,
        detail: format!("ours {fo:?}, LTspice {fg:?}"),
    });
    if !same_axis {
        return out;
    }
    for (gi, v) in golden.variables.iter().enumerate().skip(1) {
        let Some(oi) = ours.var_index(&v.name) else {
            out.push(Check {
                kind: "fra".into(),
                name: format!("{file} {}", v.name),
                pass: false,
                error: f64::INFINITY,
                limit: l.fra_tol,
                detail: "missing variable".into(),
            });
            continue;
        };
        let (zo, zg) = (o.columns.complex(oi), g.columns.complex(gi));
        // The highest frequency is measured in the first (ramped) group,
        // where LTspice's result is not reproduced exactly: own limit.
        let top = fg.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        for first in [false, true] {
            let mut worst = (0.0f64, usize::MAX);
            for (k, (a, b)) in zo.iter().zip(&zg).enumerate() {
                if (fg[k] == top) != first {
                    continue;
                }
                let e = (a - b).norm() / b.norm().max(1e-30);
                if e >= worst.0 {
                    worst = (e, k);
                }
            }
            if worst.1 == usize::MAX {
                continue;
            }
            let limit = if first { l.fra_first_tol } else { l.fra_tol };
            out.push(Check {
                kind: "fra".into(),
                name: format!(
                    "{file} {}{}",
                    v.name,
                    if first { " (first group)" } else { "" }
                ),
                pass: worst.0 <= limit,
                error: worst.0,
                limit,
                detail: format!(
                    "worst at {} Hz: ours {}, LTspice {}",
                    fg[worst.1], zo[worst.1], zg[worst.1]
                ),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ringing_on_a_ramp_is_one_edge() {
        // a 0..1 ramp; ours zigzags by 3e-3 around it, so it crosses the
        // mid level five times
        let gx: Vec<f64> = (0..=1000).map(|i| i as f64 * 1e-3 + 3e-4).collect();
        let gy = gx.clone();
        let oy: Vec<f64> = gx
            .iter()
            .enumerate()
            .map(|(i, &x)| x + if i % 2 == 0 { 3e-3 } else { -3e-3 })
            .collect();
        assert_eq!(interp::crossings(&gx, &oy, 0.5).len(), 5);
        let e = edge_metrics(&gx, &gy, &gx, &oy, None).unwrap();
        assert_eq!((e.golden_edges, e.our_edges), (1, 1));
        assert!(e.max_dt < 5e-3, "{e:?}");
    }

    #[test]
    fn wave_and_edges() {
        let gx: Vec<f64> = (0..1000).map(|i| i as f64 * 1e-3).collect();
        let sq = |x: f64, shift: f64| {
            if ((x - shift) * 10.0 + 0.25).rem_euclid(1.0) < 0.5 {
                1.0
            } else {
                0.0
            }
        };
        let gy: Vec<f64> = gx.iter().map(|&x| sq(x, 0.0)).collect();
        let ox: Vec<f64> = (0..777).map(|i| i as f64 * (0.999 / 776.0)).collect();
        let oy: Vec<f64> = ox.iter().map(|&x| sq(x, 0.002)).collect();
        let e = edge_metrics(&gx, &gy, &ox, &oy, None).unwrap();
        assert_eq!(e.golden_edges, e.our_edges);
        assert!(e.max_dt > 1e-3 && e.max_dt < 4e-3, "{e:?}");
        let c = |v: &[f64]| {
            v.iter()
                .map(|&x| Complex64::new(x, 0.0))
                .collect::<Vec<_>>()
        };
        let m = wave_metrics(&gx, &c(&gy), &gx, &c(&gy)).unwrap();
        assert_eq!(m.max_err, 0.0);
        let m = wave_metrics(&gx, &c(&gy), &ox, &c(&oy)).unwrap();
        assert!(m.max_err > 0.5); // a square wave shifted in time has full-swing errors
    }
}
