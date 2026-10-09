//! Interpolation helpers over monotonic sample axes.
//!
//! Axes are assumed sorted (ascending or descending, as in a `.dc` sweep that
//! runs backwards). Linear interpolation is used throughout, which is how
//! LTspice evaluates waveforms between stored points.

use num_complex::Complex64;

/// Index `i` of the segment `[x[i], x[i+1]]` that contains `xq`, for an
/// ascending or descending axis. Values outside the axis clamp to the first or
/// last segment. Returns `None` for fewer than 2 points.
pub fn segment(x: &[f64], xq: f64) -> Option<usize> {
    let n = x.len();
    if n < 2 {
        return None;
    }
    let asc = x[n - 1] >= x[0];
    // first index with x[i] > xq (ascending) / x[i] < xq (descending)
    let p = if asc {
        x.partition_point(|&v| v <= xq)
    } else {
        x.partition_point(|&v| v >= xq)
    };
    Some(p.clamp(1, n - 1) - 1)
}

/// Linear interpolation of `y(x)` at `xq`. Outside the axis the end values are held.
pub fn interp(x: &[f64], y: &[f64], xq: f64) -> f64 {
    match x.len() {
        0 => f64::NAN,
        1 => y[0],
        _ => {
            let lo_in = if x[0] <= x[x.len() - 1] {
                xq <= x[0]
            } else {
                xq >= x[0]
            };
            if lo_in {
                return y[0];
            }
            let hi_out = if x[0] <= x[x.len() - 1] {
                xq >= x[x.len() - 1]
            } else {
                xq <= x[x.len() - 1]
            };
            if hi_out {
                return y[y.len() - 1];
            }
            let i = segment(x, xq).expect("n >= 2");
            lerp(x[i], y[i], x[i + 1], y[i + 1], xq)
        }
    }
}

/// Complex linear interpolation.
pub fn interp_complex(x: &[f64], y: &[Complex64], xq: f64) -> Complex64 {
    Complex64::new(
        interp(x, &y.iter().map(|z| z.re).collect::<Vec<_>>(), xq),
        interp(x, &y.iter().map(|z| z.im).collect::<Vec<_>>(), xq),
    )
}

#[inline]
pub fn lerp(x0: f64, y0: f64, x1: f64, y1: f64, xq: f64) -> f64 {
    if x1 == x0 {
        return y0;
    }
    y0 + (y1 - y0) * (xq - x0) / (x1 - x0)
}

/// Resample `y(x)` onto the points of `grid`.
pub fn resample(x: &[f64], y: &[f64], grid: &[f64]) -> Vec<f64> {
    if x.len() < 2 {
        return grid.iter().map(|&g| interp(x, y, g)).collect();
    }
    // walk both sequences for O(n + m) on ascending data
    let asc = x[x.len() - 1] >= x[0];
    let grid_asc = grid.windows(2).all(|w| w[1] >= w[0]);
    if !(asc && grid_asc) {
        return grid.iter().map(|&g| interp(x, y, g)).collect();
    }
    let mut out = Vec::with_capacity(grid.len());
    let mut i = 0;
    for &g in grid {
        if g <= x[0] {
            out.push(y[0]);
            continue;
        }
        if g >= x[x.len() - 1] {
            out.push(y[y.len() - 1]);
            continue;
        }
        while x[i + 1] < g {
            i += 1;
        }
        out.push(lerp(x[i], y[i], x[i + 1], y[i + 1], g));
    }
    out
}

/// `n` evenly spaced points from `a` to `b` inclusive.
pub fn linspace(a: f64, b: f64, n: usize) -> Vec<f64> {
    match n {
        0 => vec![],
        1 => vec![a],
        _ => (0..n)
            .map(|i| a + (b - a) * i as f64 / (n - 1) as f64)
            .collect(),
    }
}

/// Direction of a level crossing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Rise,
    Fall,
}

/// Abscissas where `y` crosses `level`, with direction, linearly interpolated.
///
/// LTspice semantics: the condition has to pass *through* the level. A run of
/// samples exactly on the level counts once, at its first sample, when the
/// signal leaves it on the other side (or, at the very start of the data, when
/// it leaves in either direction).
pub fn crossings(x: &[f64], y: &[f64], level: f64) -> Vec<(f64, Edge)> {
    let d: Vec<f64> = y.iter().map(|v| v - level).collect();
    crossings_of(x, &d)
}

/// Zero crossings of `d` (see [`crossings`]).
pub fn crossings_of(x: &[f64], d: &[f64]) -> Vec<(f64, Edge)> {
    let mut out = Vec::new();
    // sign of the last nonzero sample; None until we have one
    let mut last_sign: Option<bool> = None; // true = positive
    // first index of the current run of exact zeros
    let mut zero_start: Option<usize> = None;
    for i in 0..d.len() {
        let v = d[i];
        if v == 0.0 || v.is_nan() {
            if zero_start.is_none() {
                zero_start = Some(i);
            }
            continue;
        }
        let pos = v > 0.0;
        match (last_sign, zero_start) {
            (None, Some(z)) => {
                // data started on the level: crossing at the first sample
                out.push((x[z], if pos { Edge::Rise } else { Edge::Fall }));
            }
            (Some(prev), Some(z)) if prev != pos => {
                out.push((x[z], if pos { Edge::Rise } else { Edge::Fall }));
            }
            (Some(prev), None) if prev != pos => {
                let (x0, x1, d0, d1) = (x[i - 1], x[i], d[i - 1], d[i]);
                let xc = x0 + (x1 - x0) * (0.0 - d0) / (d1 - d0);
                out.push((xc, if pos { Edge::Rise } else { Edge::Fall }));
            }
            _ => {}
        }
        last_sign = Some(pos);
        zero_start = None;
    }
    // ending on the level counts, at the first sample of the final run
    // (oracle, coverage/directives/meas_when_endpoint: `.dc V1 0 2 0.5`,
    // `WHEN V(a)=2` is met AT 2)
    if let (Some(prev), Some(z)) = (last_sign, zero_start) {
        out.push((x[z], if prev { Edge::Fall } else { Edge::Rise }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interp_basic() {
        let x = [0.0, 1.0, 2.0];
        let y = [0.0, 10.0, 0.0];
        assert_eq!(interp(&x, &y, 0.5), 5.0);
        assert_eq!(interp(&x, &y, 1.5), 5.0);
        assert_eq!(interp(&x, &y, -1.0), 0.0);
        assert_eq!(interp(&x, &y, 3.0), 0.0);
        assert_eq!(interp(&x, &y, 1.0), 10.0);
        // descending axis
        let xd = [2.0, 1.0, 0.0];
        assert_eq!(interp(&xd, &[0.0, 10.0, 20.0], 0.5), 15.0);
        assert_eq!(resample(&x, &y, &[0.25, 1.0, 1.75]), vec![2.5, 10.0, 2.5]);
    }

    #[test]
    fn crossing_rules() {
        let x = [0.0, 1.0, 2.0, 3.0, 4.0];
        let c = crossings(&x, &[0.0, 1.0, 0.0, -1.0, 1.0], 0.5);
        assert_eq!(
            c,
            vec![(0.5, Edge::Rise), (1.5, Edge::Fall), (3.75, Edge::Rise)]
        );
        // start on the level
        let c = crossings(&x, &[0.0, -1.0, -2.0, -1.0, -1.0], 0.0);
        assert_eq!(c, vec![(0.0, Edge::Fall)]);
        // touching the level and returning is not a crossing
        let c = crossings(&x, &[1.0, 0.0, 1.0, 0.0, -1.0], 0.0);
        assert_eq!(c, vec![(3.0, Edge::Fall)]);
    }
}
