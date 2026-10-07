//! Min/max decimation for plotting, with a level-of-detail pyramid.
//!
//! A plot that is `W` pixels wide needs only one (min, max) pair per pixel
//! column to look identical to drawing every sample. [`decimate`] computes those
//! pairs directly in O(n) over the visible samples. [`LodPyramid`] precomputes
//! min/max over blocks of 8, 64, 512, ... samples so each bucket costs O(log n),
//! which keeps 100M-point traces interactive.

/// One output bucket: `(x, ymin, ymax)`.
pub type Bucket = (f64, f64, f64);

/// Index range `[lo, hi)` of samples needed to draw `[x0, x1]` on an ascending
/// axis, including one neighbour on each side so lines leave the viewport correctly.
fn visible_range(x: &[f64], x0: f64, x1: f64) -> (usize, usize) {
    let lo = x.partition_point(|&v| v < x0).saturating_sub(1);
    let hi = (x.partition_point(|&v| v <= x1) + 1).min(x.len());
    (lo, hi.max(lo))
}

/// Decimate `y(x)` over `[x0, x1]` into at most `buckets` min/max buckets.
///
/// - If the visible range holds no more than `2 * buckets` samples, they are
///   returned as-is (`ymin == ymax`), so sparse data is drawn exactly.
/// - Otherwise the range is split into `buckets` equal-width bins. Each
///   non-empty bin yields `(bin centre, min, max)`. The nearest sample outside
///   the viewport on each side is passed through unchanged.
///
/// `x` must be ascending (time, frequency).
pub fn decimate(x: &[f64], y: &[f64], x0: f64, x1: f64, buckets: usize) -> Vec<Bucket> {
    decimate_with(x, y, x0, x1, buckets, |a, e| {
        y[a..e]
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(mn, mx), &v| {
                (mn.min(v), mx.max(v))
            })
    })
}

fn decimate_with(
    x: &[f64],
    y: &[f64],
    x0: f64,
    x1: f64,
    buckets: usize,
    minmax: impl Fn(usize, usize) -> (f64, f64),
) -> Vec<Bucket> {
    let n = x.len().min(y.len());
    let (x, y) = (&x[..n], &y[..n]);
    if n == 0 || buckets == 0 || x1 < x0 {
        return Vec::new();
    }
    let (lo, hi) = visible_range(x, x0, x1);
    if hi - lo <= 2 * buckets {
        return (lo..hi).map(|i| (x[i], y[i], y[i])).collect();
    }
    let width = (x1 - x0) / buckets as f64;
    let mut out = Vec::with_capacity(buckets + 2);
    let mut start = lo;
    if x[start] < x0 {
        out.push((x[start], y[start], y[start]));
        start += 1;
    }
    let mut end = hi;
    let tail = if end > start && x[end - 1] > x1 {
        end -= 1;
        Some((x[end], y[end], y[end]))
    } else {
        None
    };
    let mut a = start;
    for b in 0..buckets {
        if a >= end {
            break;
        }
        let edge = x0 + (b + 1) as f64 * width;
        let e = if b == buckets - 1 {
            end
        } else {
            a + x[a..end].partition_point(|&v| v < edge)
        };
        if e > a {
            let (mn, mx) = minmax(a, e);
            out.push((x0 + (b as f64 + 0.5) * width, mn, mx));
        }
        a = e;
    }
    out.extend(tail);
    out
}

const FANOUT: usize = 8;

/// Precomputed min/max pyramid for one trace.
#[derive(Debug, Clone)]
pub struct LodPyramid {
    /// `levels[k][j]` = (min, max) of samples `j*8^(k+1) .. (j+1)*8^(k+1)`.
    levels: Vec<Vec<(f64, f64)>>,
    len: usize,
}

impl LodPyramid {
    pub fn new(y: &[f64]) -> LodPyramid {
        let mut levels = Vec::new();
        let mut prev: Vec<(f64, f64)> = y.iter().map(|&v| (v, v)).collect();
        while prev.len() > 1 {
            let next: Vec<(f64, f64)> = prev
                .chunks(FANOUT)
                .map(|c| {
                    c.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, b| {
                        (a.0.min(b.0), a.1.max(b.1))
                    })
                })
                .collect();
            levels.push(next.clone());
            prev = next;
        }
        LodPyramid {
            levels,
            len: y.len(),
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Min and max of `y[a..b]`.
    pub fn range_minmax(&self, y: &[f64], mut a: usize, b: usize) -> (f64, f64) {
        let mut mn = f64::INFINITY;
        let mut mx = f64::NEG_INFINITY;
        let b = b.min(self.len);
        while a < b {
            // largest aligned block starting at a that fits in [a, b)
            let mut size = 1usize;
            let mut level = None;
            for (k, _) in self.levels.iter().enumerate() {
                let s = size * FANOUT;
                if a % s == 0 && a + s <= b {
                    size = s;
                    level = Some(k);
                } else {
                    break;
                }
            }
            let (lo, hi) = match level {
                None => (y[a], y[a]),
                Some(k) => self.levels[k][a / size],
            };
            mn = mn.min(lo);
            mx = mx.max(hi);
            a += size;
        }
        (mn, mx)
    }

    /// Same contract as [`decimate`], using the pyramid for bucket min/max.
    pub fn decimate(&self, x: &[f64], y: &[f64], x0: f64, x1: f64, buckets: usize) -> Vec<Bucket> {
        let n = x.len().min(y.len()).min(self.len);
        decimate_with(&x[..n], &y[..n], x0, x1, buckets, |a, e| {
            self.range_minmax(y, a, e)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparse_data_is_returned_verbatim() {
        let x = [0.0, 1.0, 2.0, 3.0];
        let y = [1.0, 2.0, 3.0, 4.0];
        let d = decimate(&x, &y, 0.5, 2.5, 10);
        assert_eq!(
            d,
            vec![
                (0.0, 1.0, 1.0),
                (1.0, 2.0, 2.0),
                (2.0, 3.0, 3.0),
                (3.0, 4.0, 4.0)
            ]
        );
    }

    #[test]
    fn buckets_capture_extremes_and_pyramid_agrees() {
        let n = 100_000;
        let x: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let mut y: Vec<f64> = x.iter().map(|t| (t * 0.01).sin()).collect();
        y[54_321] = 7.0; // a single spike must survive decimation
        y[12_345] = -9.0;
        let d = decimate(&x, &y, 0.0, (n - 1) as f64, 500);
        assert!(d.len() <= 502);
        assert!(d.iter().any(|b| b.2 == 7.0));
        assert!(d.iter().any(|b| b.1 == -9.0));
        let p = LodPyramid::new(&y);
        let dp = p.decimate(&x, &y, 0.0, (n - 1) as f64, 500);
        assert_eq!(d, dp);
        // zoomed in
        let d = decimate(&x, &y, 50_000.5, 60_000.25, 300);
        let dp = p.decimate(&x, &y, 50_000.5, 60_000.25, 300);
        assert_eq!(d, dp);
        assert_eq!(p.range_minmax(&y, 0, n), (-9.0, 7.0));
        assert_eq!(p.range_minmax(&y, 54_322, 60_000).1 < 7.0, true);
    }
}
