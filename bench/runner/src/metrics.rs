//! Error metrics, waveform features, physics checks and Monte Carlo statistics.

use crate::case::{Analysis, Feature, Stats};
use crate::wave::{self, Signals, Wave, integrate};
use num_complex::Complex64;
use serde_json::Value;

/// A reference signal: something we can evaluate at any x.
pub trait RefSignal {
    fn at(&self, x: f64) -> Complex64;
}

pub struct WaveRef<'a> {
    pub w: &'a Wave,
    pub logx: bool,
}

impl RefSignal for WaveRef<'_> {
    fn at(&self, x: f64) -> Complex64 {
        self.w.at(x, self.logx)
    }
}

impl RefSignal for crate::truth::Truth {
    fn at(&self, x: f64) -> Complex64 {
        self.eval(x)
    }
}

#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct WaveErr {
    /// RMS error at the engine's own output points, normalized (see `scale`).
    pub nrmse: f64,
    /// Max error at the engine's own output points, normalized.
    pub max: f64,
    /// RMS error of the engine's linearly interpolated waveform on a uniform 2000-point grid.
    pub nrmse_interp: f64,
}

impl WaveErr {
    pub fn worst(self, o: WaveErr) -> WaveErr {
        WaveErr {
            nrmse: self.nrmse.max(o.nrmse),
            max: self.max.max(o.max),
            nrmse_interp: self.nrmse_interp.max(o.nrmse_interp),
        }
    }
}

fn grid(a: f64, b: f64, n: usize, logx: bool) -> Vec<f64> {
    (0..n)
        .map(|i| {
            let u = i as f64 / (n - 1) as f64;
            if logx && a > 0.0 && b > 0.0 {
                a * (b / a).powf(u)
            } else {
                a + (b - a) * u
            }
        })
        .collect()
}

/// Error of `w` against `r` over the window [a, b].
///
/// - Real data (tran, dc): errors are divided by the reference's range over the window
///   (floored at 1e-3 of its max magnitude), i.e. "percent of full scale".
/// - Complex / spectral data (ac, noise): point-wise relative error |w - r| / |r|, with |r|
///   floored at 1e-3 of its max over the window so deep notches don't dominate.
pub fn wave_error(
    w: &Wave,
    r: &dyn RefSignal,
    a: f64,
    b: f64,
    analysis: Analysis,
) -> Option<WaveErr> {
    let logx = matches!(analysis, Analysis::Ac | Analysis::Noise);
    let spectral = logx;
    let g = grid(a, b, 2000, logx);
    let rg: Vec<Complex64> = g.iter().map(|&x| r.at(x)).collect();
    let maxabs = rg.iter().map(|c| c.norm()).fold(0.0, f64::max);
    let (lo, hi) = rg
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), c| {
            (l.min(c.re), h.max(c.re))
        });
    let scale = ((hi - lo).max(1e-3 * maxabs)).max(1e-15);
    let rel_floor = (1e-3 * maxabs).max(1e-300);
    let err_at = |x: f64, v: Complex64| -> f64 {
        let rv = r.at(x);
        if spectral {
            (v - rv).norm() / rv.norm().max(rel_floor)
        } else {
            (v.re - rv.re).abs() / scale
        }
    };
    let idx = w.range(a * (1.0 - 1e-12), b * (1.0 + 1e-12) + 1e-300);
    if idx.is_empty() {
        return None;
    }
    let (mut s2, mut mx, mut n) = (0.0, 0.0f64, 0usize);
    for i in idx {
        let e = err_at(w.x[i], w.c(i));
        if !e.is_finite() {
            return Some(WaveErr {
                nrmse: f64::INFINITY,
                max: f64::INFINITY,
                nrmse_interp: f64::INFINITY,
            });
        }
        s2 += e * e;
        mx = mx.max(e);
        n += 1;
    }
    let mut s2i = 0.0;
    for &x in &g {
        let e = err_at(x, w.at(x, logx));
        s2i += e * e;
    }
    Some(WaveErr {
        nrmse: (s2 / n as f64).sqrt(),
        max: mx,
        nrmse_interp: (s2i / g.len() as f64).sqrt(),
    })
}

// ------------------------------------------------------------------ features

fn crossings(w: &Wave, level: f64, edge: &str, a: f64, b: f64) -> Vec<f64> {
    let mut out = Vec::new();
    for i in 1..w.len() {
        let (x0, x1) = (w.x[i - 1], w.x[i]);
        if x1 < a || x0 > b {
            continue;
        }
        let (y0, y1) = (w.re[i - 1] - level, w.re[i] - level);
        let rise = y0 < 0.0 && y1 >= 0.0;
        let fall = y0 > 0.0 && y1 <= 0.0;
        let hit = match edge {
            "rise" => rise,
            "fall" => fall,
            _ => rise || fall,
        };
        if hit {
            let t = if y1 == y0 {
                x1
            } else {
                x0 + (x1 - x0) * (-y0) / (y1 - y0)
            };
            if t >= a && t <= b {
                out.push(t);
            }
        }
    }
    out
}

fn window_values(w: &Wave, a: f64, b: f64) -> Vec<f64> {
    let mut v: Vec<f64> = w.range(a, b).map(|i| w.re[i]).collect();
    v.push(w.at_re(a));
    v.push(w.at_re(b));
    v
}

/// Evaluate a feature on one run. `None` when it can't be measured (e.g. no crossings).
pub fn feature(w: &Wave, f: &Feature) -> Option<f64> {
    if w.is_empty() {
        return None;
    }
    let a = f.from.unwrap_or(w.x[0]);
    let b = f.to.unwrap_or(*w.x.last().unwrap());
    let level = f.level.unwrap_or(0.0);
    let edge = f.edge.as_deref().unwrap_or("rise");
    match f.kind.as_str() {
        "value_at" => Some(w.at_re(f.x?)),
        "final" => w.re.last().copied(),
        "max" => window_values(w, a, b).into_iter().reduce(f64::max),
        "min" => window_values(w, a, b).into_iter().reduce(f64::min),
        "pp" => {
            let v = window_values(w, a, b);
            let mx = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let mn = v.iter().copied().fold(f64::INFINITY, f64::min);
            Some(mx - mn)
        }
        "avg" => Some(integrate(w, a, b) / (b - a)),
        "rms" => {
            let sq = Wave {
                x: w.x.clone(),
                re: w.re.iter().map(|v| v * v).collect(),
                im: vec![],
            };
            Some((integrate(&sq, a, b) / (b - a)).sqrt())
        }
        "cross" => crossings(w, level, edge, a, b)
            .get(f.n.unwrap_or(1).saturating_sub(1))
            .copied(),
        "period" => {
            let c = crossings(w, level, edge, a, b);
            (c.len() >= 3).then(|| (c[c.len() - 1] - c[0]) / (c.len() - 1) as f64)
        }
        _ => None,
    }
}

pub fn feature_err(a: f64, r: f64, f: &Feature) -> f64 {
    (a - r).abs() / r.abs().max(f.scale.unwrap_or(1e-15))
}

// ------------------------------------------------------------------ physics

fn sig<'a>(s: &'a Signals, name: &str, run: usize) -> Option<&'a Wave> {
    s.get(&name.to_ascii_lowercase())?.get(run)
}

fn node_v(s: &Signals, n: &str, run: usize, like: &Wave) -> Option<Wave> {
    if n == "0" {
        return Some(Wave {
            x: like.x.clone(),
            re: vec![0.0; like.len()],
            im: vec![],
        });
    }
    sig(s, &format!("v({n})"), run).cloned()
}

fn vab(s: &Signals, t: &Value, run: usize, like: &Wave) -> Option<Wave> {
    let a = node_v(s, t["a"].as_str()?, run, like)?;
    let b = node_v(s, t["b"].as_str()?, run, like)?;
    Some(a.zip_with(&b, |x, y| x - y))
}

/// Any signal on the time axis, to anchor `0`-node waveforms.
fn anchor(s: &Signals, run: usize) -> Option<&Wave> {
    s.values().find_map(|r| r.get(run))
}

/// Evaluate one physics check on run 0 of a result. Returns a dimensionless residual
/// (0 = perfect). `features` supplies measured feature values for `periodicity`.
pub fn physics(s: &Signals, ph: &Value, feature_vals: &[(String, f64)]) -> Option<f64> {
    let kind = ph.get("kind")?.as_str()?;
    let run = 0;
    let like = anchor(s, run)?.clone();
    let tend = *like.x.last()?;
    match kind {
        "charge" => {
            let i = sig(s, ph["i"].as_str()?, run)?;
            let sign = ph["sign"].as_f64().unwrap_or(1.0);
            let c = ph["c"].as_f64()?;
            let v = vab(s, ph, run, &like)?;
            let t0 = v.x[0];
            let q = sign * integrate(i, t0, tend);
            let dq = c * (v.at_re(tend) - v.at_re(t0));
            Some((q - dq).abs() / dq.abs().max(1e-30))
        }
        "energy" => {
            let from = ph["from"].as_f64().unwrap_or(like.x[0]);
            let mut total = 0.0;
            let mut src = 0.0;
            for t in ph["terms"].as_array()? {
                let coef = t["coef"].as_f64().unwrap_or(1.0);
                let v = vab(s, t, run, &like)?;
                let p = if let Some(iname) = t.get("i").and_then(Value::as_str) {
                    let i = sig(s, iname, run)?;
                    v.zip_with(i, |a, b| a * b)
                } else {
                    let r = t["r"].as_f64()?;
                    Wave {
                        x: v.x.clone(),
                        re: v.re.iter().map(|x| x * x / r).collect(),
                        im: vec![],
                    }
                };
                let e = coef * integrate(&p, from, tend);
                total += e;
                if t.get("source").and_then(Value::as_bool).unwrap_or(false) {
                    src += e.abs();
                }
            }
            let mut de = 0.0;
            for st in ph["stored"].as_array().into_iter().flatten() {
                if let Some(l) = st.get("l").and_then(Value::as_f64) {
                    let i = sig(s, st["i"].as_str()?, run)?;
                    de += 0.5 * l * (i.at_re(tend).powi(2) - i.at_re(from).powi(2));
                } else if let Some(c) = st.get("c").and_then(Value::as_f64) {
                    let v = vab(s, st, run, &like)?;
                    de += 0.5 * c * (v.at_re(tend).powi(2) - v.at_re(from).powi(2));
                }
            }
            Some((total - de).abs() / src.max(1e-30))
        }
        "kcl" => {
            let terms = ph["terms"].as_array()?;
            let mut waves = Vec::new();
            for t in terms {
                let coef = t["coef"].as_f64().unwrap_or(1.0);
                let i = sig(s, t["i"].as_str()?, run)?;
                waves.push((coef, i));
            }
            let base = waves.first()?.1;
            let mut worst = 0.0f64;
            let mut mag = 0.0f64;
            for k in 0..base.len() {
                let x = base.x[k];
                let mut sum = 0.0;
                for (c, w) in &waves {
                    let v = w.at_re(x);
                    sum += c * v;
                    mag = mag.max(v.abs());
                }
                worst = worst.max(sum.abs());
            }
            Some(worst / mag.max(1e-30))
        }
        "lc_energy" => {
            let v = sig(s, ph["v"].as_str()?, run)?;
            let i = sig(s, ph["i"].as_str()?, run)?;
            let (c, l) = (ph["c"].as_f64()?, ph["l"].as_f64()?);
            let from = ph["from"].as_f64().unwrap_or(0.0);
            // DC drive current through L (the tank oscillates around it)
            let i0 = ph["i0"].as_f64().unwrap_or(0.0);
            let e: Vec<f64> = v
                .range(from, tend)
                .map(|k| 0.5 * c * v.re[k].powi(2) + 0.5 * l * (i.at_re(v.x[k]) - i0).powi(2))
                .collect();
            if e.is_empty() {
                return None;
            }
            let e0 = e[0];
            let mx = e.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let mn = e.iter().copied().fold(f64::INFINITY, f64::min);
            Some((mx - mn) / e0.abs().max(1e-30))
        }
        "periodicity" => {
            let w = wave::probe(s, ph["probe"].as_str()?)?.into_iter().next()?;
            let per = match ph.get("period").and_then(Value::as_f64) {
                Some(p) => p,
                None => {
                    let fname = ph["feature"].as_str()?;
                    feature_vals.iter().find(|(n, _)| n == fname)?.1
                }
            };
            if per.is_nan() || per <= 0.0 || tend - 2.0 * per < w.x[0] {
                return None;
            }
            let n = 400;
            let (mut s2, mut lo, mut hi) = (0.0, f64::INFINITY, f64::NEG_INFINITY);
            for k in 0..n {
                let t = tend - per * k as f64 / n as f64;
                let a = w.at_re(t);
                let b = w.at_re(t - per);
                s2 += (a - b).powi(2);
                lo = lo.min(a).min(b);
                hi = hi.max(a).max(b);
            }
            Some((s2 / n as f64).sqrt() / (hi - lo).max(1e-30))
        }
        _ => None,
    }
}

// ------------------------------------------------------------------ Monte Carlo statistics

/// Distance of a run set's sample mean/std from the analytic distribution, scaled so that
/// 1.0 is the acceptance limit (|z| = 4 on the mean, or 30 % off on the std).
pub fn stats_error(s: &Signals, st: &Stats) -> Option<(f64, f64, f64)> {
    let runs = wave::probe(s, &st.probe)?;
    let vals: Vec<f64> = runs
        .iter()
        .filter_map(|w| match st.at {
            Some(t) => Some(w.at_re(t)),
            None => w.re.first().copied(),
        })
        .collect();
    if vals.len() < 2 {
        return None;
    }
    let n = vals.len() as f64;
    let mean = vals.iter().sum::<f64>() / n;
    let sd = (vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
    let z = (mean - st.mean).abs() / (st.std / n.sqrt());
    let ratio = sd / st.std;
    let e = (z / 4.0).max((ratio - 1.0).abs() / 0.3);
    if vals.len() != st.n {
        return Some((f64::INFINITY, mean, sd));
    }
    Some((e, mean, sd))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(n: usize, per: f64, tend: f64) -> Wave {
        let x: Vec<f64> = (0..n).map(|i| tend * i as f64 / (n - 1) as f64).collect();
        let re = x
            .iter()
            .map(|t| (2.0 * std::f64::consts::PI * t / per).sin())
            .collect();
        Wave { x, re, im: vec![] }
    }

    #[test]
    fn period_feature() {
        let w = sine(20001, 1e-3, 10e-3);
        let f: Feature = serde_json::from_value(
            serde_json::json!({"name": "p", "kind": "period", "probe": "v(x)", "level": 0.0}),
        )
        .unwrap();
        let p = feature(&w, &f).unwrap();
        assert!((p - 1e-3).abs() < 1e-9, "{p}");
        let f: Feature =
            serde_json::from_value(serde_json::json!({"name": "a", "kind": "pp", "probe": "v(x)"}))
                .unwrap();
        assert!((feature(&w, &f).unwrap() - 2.0).abs() < 1e-6);
    }

    #[test]
    fn self_error_is_zero() {
        let w = sine(1001, 1e-3, 5e-3);
        let e = wave_error(
            &w,
            &WaveRef { w: &w, logx: false },
            0.0,
            5e-3,
            Analysis::Tran,
        )
        .unwrap();
        assert!(e.nrmse < 1e-15 && e.max < 1e-15);
        assert!(e.nrmse_interp < 1e-15);
    }

    #[test]
    fn scaled_error() {
        let w = sine(1001, 1e-3, 5e-3);
        let mut w2 = w.clone();
        w2.re.iter_mut().for_each(|v| *v += 0.02); // 1 % of the 2 V range
        let e = wave_error(
            &w2,
            &WaveRef { w: &w, logx: false },
            0.0,
            5e-3,
            Analysis::Tran,
        )
        .unwrap();
        assert!((e.nrmse - 0.01).abs() < 1e-6, "{}", e.nrmse);
    }

    #[test]
    fn periodicity_of_a_sine_is_small() {
        let mut s = Signals::new();
        s.insert("v(x)".into(), vec![sine(20001, 1e-3, 10e-3)]);
        let r = physics(
            &s,
            &serde_json::json!({"kind": "periodicity", "probe": "v(x)", "period": 1e-3}),
            &[],
        )
        .unwrap();
        assert!(r < 1e-6, "{r}");
    }
}
