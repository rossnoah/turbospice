//! Waveforms extracted from engine output, interpolation and integration.

use anyhow::{Context, Result, bail};
use num_complex::Complex64;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// One run of one signal. `im` is empty for real data.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Wave {
    pub x: Vec<f64>,
    pub re: Vec<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub im: Vec<f64>,
}

impl Wave {
    pub fn is_complex(&self) -> bool {
        !self.im.is_empty()
    }
    pub fn len(&self) -> usize {
        self.x.len()
    }
    pub fn is_empty(&self) -> bool {
        self.x.is_empty()
    }
    pub fn c(&self, i: usize) -> Complex64 {
        Complex64::new(self.re[i], self.im.get(i).copied().unwrap_or(0.0))
    }
    /// Linear interpolation (log-x when `logx`) of the complex value at `x`; clamps outside.
    pub fn at(&self, x: f64, logx: bool) -> Complex64 {
        let n = self.x.len();
        if n == 0 {
            return Complex64::new(f64::NAN, 0.0);
        }
        if n == 1 || x <= self.x[0] {
            return self.c(0);
        }
        if x >= self.x[n - 1] {
            return self.c(n - 1);
        }
        // last index with x[i] <= x
        let i = self
            .x
            .partition_point(|&v| v <= x)
            .saturating_sub(1)
            .min(n - 2);
        let (x0, x1) = (self.x[i], self.x[i + 1]);
        if x1 == x0 {
            return self.c(i + 1);
        }
        let w = if logx && x0 > 0.0 && x1 > 0.0 && x > 0.0 {
            (x / x0).ln() / (x1 / x0).ln()
        } else {
            (x - x0) / (x1 - x0)
        };
        self.c(i) * (1.0 - w) + self.c(i + 1) * w
    }

    pub fn at_re(&self, x: f64) -> f64 {
        self.at(x, false).re
    }

    /// Indices with x in [a, b].
    pub fn range(&self, a: f64, b: f64) -> std::ops::Range<usize> {
        let lo = self.x.partition_point(|&v| v < a);
        let hi = self.x.partition_point(|&v| v <= b);
        lo..hi.max(lo)
    }

    /// Point-wise map over a second waveform resampled onto this one's axis.
    pub fn zip_with(&self, other: &Wave, f: impl Fn(f64, f64) -> f64) -> Wave {
        Wave {
            x: self.x.clone(),
            re: self
                .x
                .iter()
                .zip(&self.re)
                .map(|(&x, &a)| f(a, other.at_re(x)))
                .collect(),
            im: vec![],
        }
    }
}

/// Signals by lower-case base name (`v(out)`, `i(vl)`, `onoise`); each a list of runs.
pub type Signals = BTreeMap<String, Vec<Wave>>;

/// Trapezoidal integral of `w` over [a, b] (inclusive of interpolated end points).
pub fn integrate(w: &Wave, a: f64, b: f64) -> f64 {
    if w.x.len() < 2 || b <= a {
        return 0.0;
    }
    let mut xs = vec![a.max(w.x[0])];
    let r = w.range(a, b);
    for i in r {
        if w.x[i] > *xs.last().unwrap() {
            xs.push(w.x[i]);
        }
    }
    let end = b.min(*w.x.last().unwrap());
    if end > *xs.last().unwrap() {
        xs.push(end);
    }
    let mut s = 0.0;
    for k in 1..xs.len() {
        let (x0, x1) = (xs[k - 1], xs[k]);
        s += 0.5 * (w.at_re(x0) + w.at_re(x1)) * (x1 - x0);
    }
    s
}

/// Resolve a probe (`v(a,b)`, `v(out)`, `i(v1)`, `onoise`) against extracted base signals.
pub fn probe(sigs: &Signals, probe: &str) -> Option<Vec<Wave>> {
    let p = probe.trim().to_ascii_lowercase();
    if let Some(inner) = p.strip_prefix("v(").and_then(|s| s.strip_suffix(')'))
        && let Some((a, b)) = inner.split_once(',')
    {
        let (a, b) = (a.trim(), b.trim());
        let wa = if a == "0" {
            None
        } else {
            Some(sigs.get(&format!("v({a})"))?)
        };
        let wb = if b == "0" {
            None
        } else {
            Some(sigs.get(&format!("v({b})"))?)
        };
        return match (wa, wb) {
            (Some(wa), Some(wb)) => Some(
                wa.iter()
                    .zip(wb)
                    .map(|(x, y)| {
                        let mut w = x.clone();
                        for i in 0..w.re.len() {
                            w.re[i] -= y.re[i];
                            if w.is_complex() {
                                w.im[i] -= y.im[i];
                            }
                        }
                        w
                    })
                    .collect(),
            ),
            (Some(wa), None) => Some(wa.clone()),
            (None, Some(wb)) => Some(
                wb.iter()
                    .map(|w| {
                        let mut w = w.clone();
                        w.re.iter_mut().for_each(|v| *v = -*v);
                        w.im.iter_mut().for_each(|v| *v = -*v);
                        w
                    })
                    .collect(),
            ),
            (None, None) => None,
        };
    }
    sigs.get(&p).cloned()
}

/// Map an engine's variable name to our base name, if it is one we know.
pub fn normalize_name(name: &str) -> String {
    let n = name.trim().to_ascii_lowercase();
    match n.as_str() {
        "v(onoise)" | "onoise_spectrum" => return "onoise".into(),
        "v(inoise)" | "inoise_spectrum" => return "inoise".into(),
        _ => {}
    }
    if let Some(src) = n.strip_suffix("#branch") {
        return format!("i({src})");
    }
    if !n.contains('(') && !matches!(n.as_str(), "time" | "frequency") {
        // ngspice may write bare node names in some plots
        return format!("v({n})");
    }
    n
}

/// Extract the wanted signals from a `.raw` file written by LTspice or TurboSpice.
pub fn read_lt_raw(path: &Path, wanted: &[String]) -> Result<(Signals, usize)> {
    let rf = tspice_wave::raw::read_raw_file(path)
        .with_context(|| format!("reading {}", path.display()))?;
    let ds = rf.dataset;
    let mut out = Signals::new();
    let points = ds.total_points();
    let names: Vec<String> = ds
        .variables
        .iter()
        .map(|v| normalize_name(&v.name))
        .collect();
    let op = ds.analysis == tspice_wave::dataset::AnalysisKind::Operating;
    for w in wanted {
        let Some(idx) = names.iter().position(|n| n == w) else {
            continue;
        };
        let mut runs = Vec::new();
        for run in &ds.runs {
            let n = run.columns.len();
            let x: Vec<f64> = if op { vec![0.0; n] } else { run.axis() };
            let (re, im) = match &run.columns {
                tspice_wave::dataset::Columns::Real(c) => (c[idx].clone(), vec![]),
                tspice_wave::dataset::Columns::Complex(c) => (
                    c[idx].iter().map(|z| z.re).collect(),
                    c[idx].iter().map(|z| z.im).collect(),
                ),
            };
            if op && n > 1 {
                // stepped .op: one point per run, flattened -> one run per point
                for (k, v) in re.iter().enumerate() {
                    runs.push(Wave {
                        x: vec![0.0],
                        re: vec![*v],
                        im: im.get(k).map(|v| vec![*v]).unwrap_or_default(),
                    });
                }
                continue;
            }
            runs.push(Wave { x, re, im });
        }
        out.insert(w.clone(), runs);
    }
    Ok((out, points))
}

/// Minimal reader for ngspice raw files (latin-1 header; binary data is all float64,
/// complex data is pairs). Reads the first plot only.
pub fn read_ngspice_raw(path: &Path, wanted: &[String]) -> Result<(Signals, usize)> {
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let mut pos = 0usize;
    let mut nvars = 0usize;
    let mut npts = 0usize;
    let mut complex = false;
    let mut names: Vec<String> = Vec::new();
    let mut plotname = String::new();
    let mut binary = None;
    while pos < bytes.len() {
        let end = bytes[pos..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(bytes.len(), |e| pos + e);
        let line: String = bytes[pos..end].iter().map(|&b| b as char).collect();
        let line = line.trim_end_matches('\r');
        pos = end + 1;
        let lt = line.trim();
        if let Some(v) = lt.strip_prefix("Plotname:") {
            plotname = v.trim().to_string();
        } else if let Some(v) = lt.strip_prefix("Flags:") {
            complex = v.to_ascii_lowercase().contains("complex");
        } else if let Some(v) = lt.strip_prefix("No. Variables:") {
            nvars = v.trim().parse()?;
        } else if let Some(v) = lt.strip_prefix("No. Points:") {
            npts = v.trim().parse()?;
        } else if lt.starts_with("Variables:") {
            for _ in 0..nvars {
                let end = bytes[pos..]
                    .iter()
                    .position(|&b| b == b'\n')
                    .map_or(bytes.len(), |e| pos + e);
                let l: String = bytes[pos..end].iter().map(|&b| b as char).collect();
                pos = end + 1;
                let toks: Vec<&str> = l.split_whitespace().collect();
                names.push(toks.get(1).copied().unwrap_or("").to_string());
            }
        } else if lt.starts_with("Binary:") {
            binary = Some(true);
            break;
        } else if lt.starts_with("Values:") {
            binary = Some(false);
            break;
        }
    }
    let Some(binary) = binary else {
        bail!("no data in {}", path.display())
    };
    let op = plotname.to_ascii_lowercase().contains("operating point");
    let width = if complex { 2 } else { 1 };
    let mut data = vec![vec![0.0f64; npts * width]; nvars];
    if binary {
        let need = npts * nvars * width * 8;
        if bytes.len() < pos + need {
            // truncated (aborted run): keep the complete points
            npts = (bytes.len() - pos) / (nvars * width * 8);
            for d in data.iter_mut() {
                d.truncate(npts * width);
            }
        }
        let mut k = pos;
        for p in 0..npts {
            for d in data.iter_mut() {
                for c in 0..width {
                    let v = f64::from_le_bytes(bytes[k..k + 8].try_into().unwrap());
                    d[p * width + c] = v;
                    k += 8;
                }
            }
        }
    } else {
        let text: String = bytes[pos..].iter().map(|&b| b as char).collect();
        let mut toks = text.split_whitespace();
        'outer: for p in 0..npts {
            let _idx = toks.next();
            for d in data.iter_mut() {
                let Some(t) = toks.next() else {
                    npts = p;
                    break 'outer;
                };
                if complex {
                    let (a, b) = t.split_once(',').unwrap_or((t, "0"));
                    d[p * 2] = a.parse().unwrap_or(f64::NAN);
                    d[p * 2 + 1] = b.parse().unwrap_or(f64::NAN);
                } else {
                    d[p] = t.parse().unwrap_or(f64::NAN);
                }
            }
        }
    }
    let norm: Vec<String> = names.iter().map(|n| normalize_name(n)).collect();
    let axis: Vec<f64> = if op {
        vec![0.0; npts]
    } else {
        (0..npts).map(|p| data[0][p * width]).collect()
    };
    let mut out = Signals::new();
    for w in wanted {
        let Some(idx) = norm.iter().position(|n| n == w) else {
            continue;
        };
        let d = &data[idx];
        let re: Vec<f64> = (0..npts).map(|p| d[p * width]).collect();
        let im: Vec<f64> = if complex {
            (0..npts).map(|p| d[p * 2 + 1]).collect()
        } else {
            vec![]
        };
        out.insert(
            w.clone(),
            vec![Wave {
                x: axis.clone(),
                re,
                im,
            }],
        );
    }
    Ok((out, npts))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ramp() -> Wave {
        Wave {
            x: vec![0.0, 1.0, 2.0, 4.0],
            re: vec![0.0, 1.0, 2.0, 4.0],
            im: vec![],
        }
    }

    #[test]
    fn interp_and_integrate() {
        let w = ramp();
        assert_eq!(w.at_re(1.5), 1.5);
        assert_eq!(w.at_re(-1.0), 0.0);
        assert_eq!(w.at_re(10.0), 4.0);
        assert!((integrate(&w, 0.0, 4.0) - 8.0).abs() < 1e-12);
        assert!((integrate(&w, 1.5, 3.0) - (4.5 - 1.125)).abs() < 1e-12);
    }

    #[test]
    fn names() {
        assert_eq!(normalize_name("V(out)"), "v(out)");
        assert_eq!(normalize_name("v1#branch"), "i(v1)");
        assert_eq!(normalize_name("onoise_spectrum"), "onoise");
        assert_eq!(normalize_name("V(onoise)"), "onoise");
    }

    #[test]
    fn differential_probe() {
        let mut s = Signals::new();
        s.insert("v(a)".into(), vec![ramp()]);
        s.insert("v(b)".into(), vec![ramp()]);
        let d = probe(&s, "V(a,b)").unwrap();
        assert!(d[0].re.iter().all(|&v| v == 0.0));
        let g = probe(&s, "v(0,a)").unwrap();
        assert_eq!(g[0].re[3], -4.0);
    }
}
