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
        /// `halfsine` instance flag: half-cosine edges instead of linear
        /// ones (oracle: 0.1465 a quarter into the rise = (1-cos(pi/4))/2).
        halfsine: bool,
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
                let (tr, tf, ton) = (edge(tr), edge(tf), ton.max(0.0));
                // A period shorter than Trise+Ton+Tfall is stretched to it
                // (oracle, coverage/elements/v_pulse_overlap).
                let tper = if tper > 0.0 {
                    tper.max(tr + ton + tf)
                } else {
                    tper
                };
                Waveform::Pulse {
                    v1,
                    v2,
                    td: td.max(0.0),
                    tr,
                    tf,
                    ton,
                    tper,
                    ncycles,
                    halfsine: false,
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
    ///
    /// EXP is the exception: an omitted (zero) Td2/Tau2 takes a tiny default
    /// tied to the maximum time step `hmax` (oracle, re/docs/spec/answers.md
    /// "EXP defaults"): Td2 = Td1 + hmax/1000 and Tau2 = hmax/1000, except
    /// that a zero Tau2 with an explicit Td2 < Td1 takes Tau1, and the first
    /// exponential then gets the tiny one.
    pub fn resolve_tran(&mut self, hmax: f64, _tstop: f64) {
        if let Waveform::Exp {
            td1,
            tau1,
            td2,
            tau2,
            ..
        } = self
        {
            let x = hmax / 1000.0;
            if *td2 == 0.0 {
                *td2 = *td1 + x;
            }
            if *tau2 == 0.0 {
                if *td2 < *td1 {
                    *tau2 = *tau1;
                    *tau1 = x;
                } else {
                    *tau2 = x;
                }
            }
        }
    }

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
                halfsine,
            } => {
                if t < td {
                    return v1;
                }
                let shape = |u: f64| {
                    if halfsine {
                        0.5 - 0.5 * (std::f64::consts::PI * u).cos()
                    } else {
                        u
                    }
                };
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
                        v1 + (v2 - v1) * shape(tt / tr)
                    } else {
                        v2
                    }
                } else if tt < tr + ton {
                    v2
                } else if tt < tr + ton + tf {
                    if tf > 0.0 {
                        v2 + (v1 - v2) * shape((tt - tr - ton) / tf)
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
                // A zero (omitted) tau is an instant step once its delay has
                // passed (oracle: `EXP(2 -1 0 3u)` jumps to 5 V at once and
                // decays back to 2 V; `EXP(0 1)` and `EXP(0 1 1m)` stay 0).
                let rise = |td: f64, tau: f64| {
                    if t <= td {
                        0.0
                    } else if tau <= 0.0 {
                        1.0
                    } else {
                        1.0 - (-(t - td) / tau).exp()
                    }
                };
                v1 + (v2 - v1) * (rise(td1, tau1) - rise(td2, tau2))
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

    /// [`Self::next_breakpoint`] for a triggered source, whose sequence
    /// starts at the trigger time: before a PULSE's Td the only corner is
    /// Td (oracle, coverage/elements/v_trigger: a triggered
    /// `PULSE(0 1 0.5u 10n 10n 0.5u 1u)` has no time points at 10 ns and
    /// 20 ns after the trigger, which the untriggered source gets from the
    /// periodic extension to negative times).
    pub fn next_breakpoint_triggered(&self, t: f64) -> f64 {
        if let &Waveform::Pulse { td, .. } = self
            && t + 1e-15 * t.abs().max(1e-12) < td
        {
            return td;
        }
        self.next_breakpoint(t)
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
                    // Before Td the corners of the periodic extension to
                    // negative times are corners too (oracle: PULSE(0 2 1m
                    // 1u 1u 1m 2m) lands on 1 us and 2 us, the end of the
                    // "previous" pulse), though the value stays V1.
                    let mut bp = td;
                    if tper > 0.0 {
                        let c = ((t - td) / tper).floor();
                        for k in [c, c + 1.0] {
                            for &cn in &corners {
                                let b = td + k * tper + cn;
                                if b > t + eps && b < bp {
                                    bp = b;
                                }
                            }
                        }
                    }
                    return bp;
                }
                let tt = t - td;
                let (cycle, base) = if tper > 0.0 {
                    let c = (tt / tper).floor();
                    (c, c * tper)
                } else {
                    (0.0, 0.0)
                };
                // Corners of cycle k: all four while k < Ncycles; of the
                // first cycle not run only the rise corners (oracle:
                // sources/pulse_ncycles lands on 40 us and 40.001 us after
                // four 10 us cycles, but not on 45 us).
                let n_of = |k: f64| -> usize {
                    match ncycles {
                        Some(nc) if tper > 0.0 => {
                            if k < nc.max(1.0) {
                                4
                            } else if k < nc.max(1.0) + 1.0 {
                                2
                            } else {
                                0
                            }
                        }
                        _ => 4,
                    }
                };
                for &c in &corners[..n_of(cycle)] {
                    let bp = td + base + c;
                    if bp > t + eps {
                        return bp;
                    }
                }
                if tper > 0.0 {
                    for &c in &corners[..n_of(cycle + 1.0)] {
                        let bp = td + base + tper + c;
                        if bp > t + eps {
                            return bp;
                        }
                    }
                }
                f64::INFINITY
            }
            // The end of the last SINE cycle is not a breakpoint (oracle:
            // `SINE(0 1 1k 0 0 0 1.1)` has no time point at 1.1 ms).
            &Waveform::Sin { td, .. } => {
                if t + eps < td {
                    return td;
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

    /// Largest next step after an accepted time point `t`, as LTspice limits
    /// it for curved source waveforms (oracle, re/docs/spec/answers.md,
    /// "Source waveform step limits"):
    ///
    /// * SINE: `(0.015 + 0.1 |cos(phase(t))|) / freq` from `Td` to the end
    ///   of the last cycle (independent of amplitude, offset, damping and
    ///   tolerances);
    /// * SFFM: `(0.015 + 0.1 |cos(phase(t))|) / (2 fcar)`;
    /// * EXP: a multiple of the active time constant that depends on how
    ///   many time constants have elapsed since the active delay.
    pub fn step_hint(&self, t: f64) -> f64 {
        match *self {
            Waveform::Sin {
                freq,
                td,
                phi,
                ncycles,
                ..
            } => {
                if freq <= 0.0 || t < td {
                    return f64::INFINITY;
                }
                let tt = t - td;
                if let Some(nc) = ncycles
                    && tt > nc / freq
                {
                    return f64::INFINITY;
                }
                let ph = 2.0 * PI * freq * tt + PI * phi / 180.0;
                (0.015 + 0.1 * ph.cos().abs()) / freq
            }
            Waveform::Sffm {
                fcar, mdi, fsig, ..
            } => {
                if fcar <= 0.0 {
                    return f64::INFINITY;
                }
                let ph = 2.0 * PI * fcar * t + mdi * (2.0 * PI * fsig * t).sin();
                (0.015 + 0.1 * ph.cos().abs()) / (2.0 * fcar)
            }
            Waveform::Exp {
                td1,
                tau1,
                td2,
                tau2,
                ..
            } => {
                // the active exponential: the latest delay passed with a
                // nonzero time constant
                let second = t >= td2 && tau2 > 0.0 && (td2 >= td1 || t < td1 || tau1 <= 0.0);
                let first = t >= td1 && tau1 > 0.0;
                if !first && !second {
                    f64::INFINITY
                } else if !second {
                    let x = (t - td1) / tau1;
                    tau1 * if x < 5.0 {
                        0.1
                    } else if x < 30.0 {
                        0.2
                    } else {
                        10.0
                    }
                } else {
                    let x = (t - td2) / tau2;
                    tau2 * if x < 10.0 {
                        0.2
                    } else if x < 30.0 {
                        1.0
                    } else {
                        30.0
                    }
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
            halfsine: false,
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

    #[test]
    fn step_hints() {
        // SINE: (0.015 + 0.1 |cos phase|) / f, only between Td and the end
        // of the last cycle (oracle, answers.md "Source waveform step limits")
        let w = Waveform::Sin {
            voff: 5.0,
            vamp: 3.0,
            freq: 1e3,
            td: 1e-3,
            theta: 100.0,
            phi: 0.0,
            ncycles: Some(2.0),
        };
        assert_eq!(w.step_hint(0.5e-3), f64::INFINITY);
        assert!((w.step_hint(1e-3) - 115e-6).abs() < 1e-15);
        assert!((w.step_hint(1.25e-3) - 15e-6).abs() < 1e-12);
        assert_eq!(w.step_hint(3.5e-3), f64::INFINITY);
        // SFFM: half the SINE limit of the carrier
        let w = Waveform::Sffm {
            voff: 0.0,
            vamp: 1.0,
            fcar: 1e3,
            mdi: 5.0,
            fsig: 100.0,
        };
        assert!((w.step_hint(0.0) - 57.5e-6).abs() < 1e-15);
        // EXP: tau/10, then tau/5 after 5 tau; after Td2 tau2/5, then tau2
        let w = Waveform::Exp {
            v1: 0.0,
            v2: 1.0,
            td1: 0.0,
            tau1: 1e-4,
            td2: 1e-3,
            tau2: 2e-5,
        };
        assert!((w.step_hint(4e-4) - 1e-5).abs() < 1e-18);
        assert!((w.step_hint(6e-4) - 2e-5).abs() < 1e-18);
        assert!((w.step_hint(1.1e-3) - 4e-6).abs() < 1e-18);
        assert!((w.step_hint(1.3e-3) - 2e-5).abs() < 1e-18);
        assert_eq!(
            Waveform::Pwl {
                points: vec![(0.0, 0.0), (1.0, 1.0)]
            }
            .step_hint(0.5),
            f64::INFINITY
        );
    }

    fn exp(v: [f64; 6], hmax: f64) -> Waveform {
        let mut w = Waveform::from_spec(&SourceSpec::Exp {
            v1: v[0],
            v2: v[1],
            td1: v[2],
            tau1: v[3],
            td2: v[4],
            tau2: v[5],
        })
        .unwrap();
        w.resolve_tran(hmax, 1.0);
        w
    }

    #[test]
    fn exp_omitted_td2_tau2() {
        // oracle values (`.tran 0 5u 0 10n`, hmax 10 ns)
        // (the oracle values are .meas FIND AT readings, linearly
        // interpolated between time points)
        let close = |a: f64, b: f64| (a - b).abs() < 2e-5;
        let a = exp([0.0, 1.0, 0.0, 1e-6, 0.0, 0.0], 1e-8);
        assert!(close(a.value(0.5e-6), -0.606530659713));
        let b = exp([0.0, 1.0, 1e-6, 1e-6, 0.0, 0.0], 1e-8);
        assert_eq!(b.value(0.5e-6), 0.0);
        assert!(close(b.value(2e-6), -0.367879441171));
        // Td2 < Td1 with Tau2 omitted: the taus trade places
        let c = exp([0.0, 1.0, 1e-6, 1e-6, 0.5e-6, 0.0], 1e-8);
        assert!(close(c.value(0.7e-6), -0.181263714737));
        assert!(close(c.value(2e-6), 0.223130160148));
        // all given: plain formula
        let f = exp([0.0, 1.0, 1e-6, 1e-6, 0.5e-6, 2e-6], 1e-8);
        assert!(close(f.value(0.7e-6), -0.0951597543456));
        // EXP(0 1 1u): zero at all times
        let e = exp([0.0, 1.0, 1e-6, 0.0, 0.0, 0.0], 1e-8);
        assert_eq!(e.value(0.5e-6), 0.0);
        assert!(e.value(2e-6).abs() < 1e-12);
    }

    #[test]
    fn pulse_period_stretch_and_halfsine() {
        // Trise+Ton+Tfall = 7u > Tperiod = 5u: the period becomes 7u
        let w = Waveform::from_spec(&SourceSpec::Pulse {
            v1: 0.0,
            v2: 1.0,
            td: 0.0,
            tr: 2e-6,
            tf: 2e-6,
            ton: 3e-6,
            tper: 5e-6,
            ncycles: None,
        })
        .unwrap();
        assert!((w.value(6e-6) - 0.5).abs() < 1e-12);
        assert!((w.value(11.5e-6) - 1.0).abs() < 1e-12);
        let mut h = Waveform::from_spec(&SourceSpec::Pulse {
            v1: 0.0,
            v2: 1.0,
            td: 1e-6,
            tr: 1e-6,
            tf: 1e-6,
            ton: 2e-6,
            tper: 6e-6,
            ncycles: None,
        })
        .unwrap();
        if let Waveform::Pulse { halfsine, .. } = &mut h {
            *halfsine = true;
        }
        // a quarter into the rise: (1 - cos(pi/4))/2 (oracle 0.1465)
        assert!((h.value(1.25e-6) - 0.1464466094).abs() < 1e-9);
        assert!((h.value(4.5e-6) - 0.5).abs() < 1e-12);
    }
}
