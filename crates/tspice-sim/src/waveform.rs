//! Independent-source waveforms (PULSE, SINE, EXP, SFFM, PWL, expression)
//! and their breakpoints. Semantics follow re/docs/spec/elements.md §20.

use std::f64::consts::PI;

use tspice_netlist::circuit::SourceSpec;

use crate::expr::{CompiledExpr, EvalEnv};

/// Runtime waveform with defaults resolved against the transient settings.
#[derive(Debug, Clone)]
pub enum Waveform {
    Dc(f64),
    Pulse {
        v1: f64,
        v2: f64,
        td: f64,
        tr: f64,
        tf: f64,
        ton: f64,
        tper: f64,
        ncycles: Option<f64>,
    },
    Sin {
        voff: f64,
        vamp: f64,
        freq: f64,
        td: f64,
        theta: f64,
        phi: f64,
        ncycles: Option<f64>,
    },
    Exp {
        v1: f64,
        v2: f64,
        td1: f64,
        tau1: f64,
        td2: f64,
        tau2: f64,
    },
    Sffm {
        voff: f64,
        vamp: f64,
        fcar: f64,
        mdi: f64,
        fsig: f64,
    },
    Pwl {
        points: Vec<(f64, f64)>,
    },
    Expr(Box<CompiledExpr>),
    /// `.wav` samples: sample k at `k*dt`, linear interpolation, first
    /// sample before and last sample after (oracle, answers.md "wavefile=").
    Wave {
        dt: f64,
        samples: std::sync::Arc<Vec<f64>>,
    },
}

/// Minimum edge time used when a PULSE rise/fall time is zero.
const MIN_EDGE: f64 = 0.0;

impl Waveform {
    pub fn from_spec(spec: &SourceSpec) -> Result<Self, String> {
        Ok(match spec {
            SourceSpec::Dc(v) => Waveform::Dc(*v),
            &SourceSpec::Pulse {
                v1,
                v2,
                td,
                tr,
                tf,
                ton,
                tper,
                ncycles,
            } => {
                // Zero edges are replaced by min(Ton, Tperiod)/10 over the
                // non-zero ones, or 10 ns (oracle OQ-X2).
                let mut dflt = f64::INFINITY;
                for v in [ton, tper] {
                    if v > 0.0 {
                        dflt = dflt.min(v / 10.0);
                    }
                }
                if !dflt.is_finite() {
                    dflt = 10e-9;
                }
                let edge = |e: f64| if e > MIN_EDGE { e } else { dflt };
                Waveform::Pulse {
                    v1,
                    v2,
                    td: td.max(0.0),
                    tr: edge(tr),
                    tf: edge(tf),
                    ton: ton.max(0.0),
                    tper,
                    ncycles,
                }
            }
            &SourceSpec::Sin {
                voff,
                vamp,
                freq,
                td,
                theta,
                phi,
                ncycles,
            } => Waveform::Sin {
                voff,
                vamp,
                freq,
                td,
                theta,
                phi,
                ncycles,
            },
            &SourceSpec::Exp {
                v1,
                v2,
                td1,
                tau1,
                td2,
                tau2,
            } => Waveform::Exp {
                v1,
                v2,
                td1,
                tau1,
                td2,
                tau2,
            },
            &SourceSpec::Sffm {
                voff,
                vamp,
                fcar,
                mdi,
                fsig,
            } => Waveform::Sffm {
                voff,
                vamp,
                fcar,
                mdi,
                fsig,
            },
            SourceSpec::Pwl { points } => {
                let mut pts = points.clone();
                // Keep the given order but make times non-decreasing.
                for i in 1..pts.len() {
                    if pts[i].0 < pts[i - 1].0 {
                        pts[i].0 = pts[i - 1].0;
                    }
                }
                Waveform::Pwl { points: pts }
            }
            SourceSpec::Expr(e) => {
                let c = CompiledExpr::compile(e, &mut |_| None)
                    .map_err(|e| format!("source expression: {e}"))?;
                Waveform::Expr(Box::new(c))
            }
        })
    }

    /// Resolve defaults that depend on the transient analysis (SPICE
    /// conventions: zero period = no repetition, zero SIN frequency = 1/tstop).
    /// Resolve transient-dependent defaults (LTspice uses none: a zero SINE
    /// frequency or EXP tau stays zero, see oracle OQ-X3).
    pub fn resolve_tran(&mut self, _tstep: f64, _tstop: f64) {}

    /// Value at time `t`.
    pub fn value(&self, t: f64) -> f64 {
        match self {
            Waveform::Dc(v) => *v,
            &Waveform::Pulse {
                v1,
                v2,
                td,
                tr,
                tf,
                ton,
                tper,
                ncycles,
            } => {
                if t < td {
                    return v1;
                }
                let mut tt = t - td;
                if tper > 0.0 {
                    let cycle = (tt / tper).floor();
                    if let Some(nc) = ncycles
                        && cycle >= nc
                    {
                        return v1;
                    }
                    tt -= cycle * tper;
                    // guard against rounding putting us just below a period start
                    if tt < 0.0 {
                        tt = 0.0;
                    }
                } else if let Some(nc) = ncycles
                    && nc <= 0.0
                {
                    return v1;
                }
                if tt < tr {
                    if tr > 0.0 {
                        v1 + (v2 - v1) * tt / tr
                    } else {
                        v2
                    }
                } else if tt < tr + ton {
                    v2
                } else if tt < tr + ton + tf {
                    if tf > 0.0 {
                        v2 + (v1 - v2) * (tt - tr - ton) / tf
                    } else {
                        v1
                    }
                } else {
                    v1
                }
            }
            &Waveform::Sin {
                voff,
                vamp,
                freq,
                td,
                theta,
                phi,
                ncycles,
            } => {
                let ph = PI * phi / 180.0;
                if t < td {
                    return voff + vamp * ph.sin();
                }
                let mut tt = t - td;
                if let Some(nc) = ncycles
                    && freq > 0.0
                    && tt > nc / freq
                {
                    // after the last cycle the output holds its final value
                    // (verified on conformance/sources/sine_rl; with Phi=0 and
                    // whole cycles that final value is Voffset)
                    tt = nc / freq;
                }
                voff + vamp * (-tt * theta).exp() * (2.0 * PI * freq * tt + ph).sin()
            }
            &Waveform::Exp {
                v1,
                v2,
                td1,
                tau1,
                td2,
                tau2,
            } => {
                if t < td1 || tau1 <= 0.0 {
                    v1
                } else if t < td2 || tau2 <= 0.0 {
                    v1 + (v2 - v1) * (1.0 - (-(t - td1) / tau1).exp())
                } else {
                    v1 + (v2 - v1) * (1.0 - (-(t - td1) / tau1).exp())
                        - (v2 - v1) * (1.0 - (-(t - td2) / tau2).exp())
                }
            }
            &Waveform::Sffm {
                voff,
                vamp,
                fcar,
                mdi,
                fsig,
            } => voff + vamp * (2.0 * PI * fcar * t + mdi * (2.0 * PI * fsig * t).sin()).sin(),
            Waveform::Pwl { points } => pwl_value(points, t),
            Waveform::Wave { dt, samples } => wave_value(*dt, samples, t),
            Waveform::Expr(e) => {
                let env = EvalEnv {
                    time: t,
                    ..Default::default()
                };
                e.eval_value(&[], &env)
            }
        }
    }

    /// Value used for DC operating points (the value at t = 0).
    pub fn dc_value(&self) -> f64 {
        self.value(0.0)
    }

    /// First breakpoint strictly after `t` (or `INFINITY`).
    /// PULSE corners are "soft": the time step lands on them, but the
    /// integration is not restarted (oracle: LTspice keeps trapezoidal
    /// integration and resumes the interrupted step after a PULSE corner,
    /// while PWL corners restart with backward Euler and a step cut).
    pub fn soft_corners(&self) -> bool {
        matches!(self, Waveform::Pulse { .. } | Waveform::Wave { .. })
    }

    pub fn next_breakpoint(&self, t: f64) -> f64 {
        let eps = 1e-15 * t.abs().max(1e-12);
        match self {
            &Waveform::Pulse {
                td,
                tr,
                tf,
                ton,
                tper,
                ncycles,
                ..
            } => {
                let corners = [0.0, tr, tr + ton, tr + ton + tf];
                if t + eps < td {
                    return td;
                }
                let tt = t - td;
                let (cycle, base) = if tper > 0.0 {
                    let c = (tt / tper).floor();
                    (c, c * tper)
                } else {
                    (0.0, 0.0)
                };
                if let Some(nc) = ncycles
                    && cycle >= nc.max(1.0)
                    && tper > 0.0
                {
                    return f64::INFINITY;
                }
                for &c in &corners {
                    let bp = td + base + c;
                    if bp > t + eps {
                        return bp;
                    }
                }
                if tper > 0.0 {
                    if let Some(nc) = ncycles
                        && cycle + 1.0 >= nc
                    {
                        return f64::INFINITY;
                    }
                    for &c in &corners {
                        let bp = td + base + tper + c;
                        if bp > t + eps {
                            return bp;
                        }
                    }
                }
                f64::INFINITY
            }
            &Waveform::Sin {
                td, freq, ncycles, ..
            } => {
                if t + eps < td {
                    return td;
                }
                if let Some(nc) = ncycles
                    && freq > 0.0
                {
                    let tend = td + nc / freq;
                    if tend > t + eps {
                        return tend;
                    }
                }
                f64::INFINITY
            }
            &Waveform::Exp { td1, td2, .. } => {
                if t + eps < td1 {
                    td1
                } else if t + eps < td2 {
                    td2
                } else {
                    f64::INFINITY
                }
            }
            Waveform::Pwl { points } => {
                for &(pt, _) in points {
                    if pt > t + eps {
                        return pt;
                    }
                }
                f64::INFINITY
            }
            Waveform::Wave { dt, samples } => {
                let k = ((t + eps) / dt).floor() + 1.0;
                if k.max(0.0) < samples.len() as f64 {
                    k.max(0.0) * dt
                } else {
                    f64::INFINITY
                }
            }
            _ => f64::INFINITY,
        }
    }

    /// Characteristic time scale for initial step selection (e.g. rise time).
    pub fn min_feature(&self) -> f64 {
        match self {
            &Waveform::Pulse { tr, tf, ton, .. } => {
                let mut m = f64::INFINITY;
                for v in [tr, tf, ton] {
                    if v > 0.0 && v < m {
                        m = v;
                    }
                }
                m
            }
            &Waveform::Sin { freq, .. } if freq > 0.0 => 1.0 / freq,
            &Waveform::Sffm { fcar, fsig, .. } => 1.0 / fcar.max(fsig).max(1e-300),
            Waveform::Pwl { points } => {
                let mut m = f64::INFINITY;
                for w in points.windows(2) {
                    let d = w[1].0 - w[0].0;
                    if d > 0.0 && d < m {
                        m = d;
                    }
                }
                m
            }
            Waveform::Wave { dt, .. } => *dt,
            _ => f64::INFINITY,
        }
    }

    /// Upper bound on the time step this waveform needs for accuracy
    /// (curved waveforms are sampled at least ~50 times per period).
    pub fn max_step_hint(&self) -> f64 {
        match *self {
            Waveform::Sin { freq, .. } if freq > 0.0 => 1.0 / (freq * 50.0),
            Waveform::Sffm {
                fcar, fsig, mdi, ..
            } => {
                let fmax = fcar + (mdi.abs() + 1.0) * fsig;
                if fmax > 0.0 {
                    1.0 / (fmax * 50.0)
                } else {
                    f64::INFINITY
                }
            }
            _ => f64::INFINITY,
        }
    }
}

fn wave_value(dt: f64, samples: &[f64], t: f64) -> f64 {
    let n = samples.len();
    if n == 0 {
        return 0.0;
    }
    let u = t / dt;
    if u <= 0.0 {
        return samples[0];
    }
    let k = u.floor();
    if k as usize >= n - 1 {
        return samples[n - 1];
    }
    let i = k as usize;
    let f = u - k;
    samples[i] + (samples[i + 1] - samples[i]) * f
}

fn pwl_value(points: &[(f64, f64)], t: f64) -> f64 {
    if points.is_empty() {
        return 0.0;
    }
    if t <= points[0].0 {
        return points[0].1;
    }
    let last = points[points.len() - 1];
    if t >= last.0 {
        return last.1;
    }
    // binary search for the segment
    let idx = points.partition_point(|p| p.0 <= t);
    let (t0, v0) = points[idx - 1];
    let (t1, v1) = points[idx];
    if t1 <= t0 {
        return v1;
    }
    v0 + (v1 - v0) * (t - t0) / (t1 - t0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulse_shape() {
        let w = Waveform::Pulse {
            v1: 0.0,
            v2: 1.0,
            td: 1.0,
            tr: 1.0,
            tf: 1.0,
            ton: 2.0,
            tper: 10.0,
            ncycles: Some(2.0),
        };
        assert_eq!(w.value(0.5), 0.0);
        assert_eq!(w.value(1.5), 0.5);
        assert_eq!(w.value(3.0), 1.0);
        assert_eq!(w.value(4.5), 0.5);
        assert_eq!(w.value(12.0), 1.0);
        assert_eq!(w.value(23.0), 0.0);
        assert_eq!(w.next_breakpoint(0.0), 1.0);
        assert_eq!(w.next_breakpoint(1.0), 2.0);
        assert_eq!(w.next_breakpoint(5.0), 11.0);
    }

    #[test]
    fn pwl_interp() {
        let w = Waveform::Pwl {
            points: vec![(0.0, 0.0), (1.0, 2.0), (2.0, 2.0), (3.0, -1.0)],
        };
        assert_eq!(w.value(0.5), 1.0);
        assert_eq!(w.value(2.5), 0.5);
        assert_eq!(w.value(10.0), -1.0);
        assert_eq!(w.next_breakpoint(1.0), 2.0);
    }

    #[test]
    fn sine_ncycles_hold() {
        let w = Waveform::Sin {
            voff: 0.0,
            vamp: 1.0,
            freq: 1.0,
            td: 0.0,
            theta: 0.0,
            phi: 0.0,
            ncycles: Some(1.25),
        };
        assert!((w.value(0.25) - 1.0).abs() < 1e-12);
        assert!((w.value(5.0) - 1.0).abs() < 1e-12);
    }
}
