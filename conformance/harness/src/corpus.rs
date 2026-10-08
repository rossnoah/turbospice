//! Corpus discovery: circuits, their goldens and per-test metadata.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tspice_wave::dataset::Dataset;
use tspice_wave::raw;

/// How strictly a test is judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tier {
    /// Results must agree to round-off (linear circuits, parameter evaluation).
    Exact,
    /// Results must agree within engineering tolerances.
    Tolerance,
    /// Known to differ; reported but never fails the run.
    KnownDiff,
}

/// Comparison limits. Defaults depend on the tier; `* tspice:` keys override them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Limits {
    /// Relative tolerance for point values (OP, .tf, .meas).
    pub reltol: f64,
    /// Absolute floor for point values.
    pub abstol: f64,
    /// Waveforms: RMS error / signal scale.
    pub nrms: f64,
    /// Waveforms: max error / signal scale (ignored for switching signals).
    pub maxerr: f64,
    /// Edge timing tolerance as a fraction of the axis span.
    pub edge_tol: f64,
    /// `.fra` results: relative complex error per frequency.
    #[serde(default)]
    pub fra_tol: f64,
    /// `.fra` results at the highest frequency (the first, ramped group).
    #[serde(default)]
    pub fra_first_tol: f64,
    /// Transient time points: largest relative difference of the point
    /// count from LTspice's (`points=0.1`: within 10%). Unchecked if
    /// infinite.
    #[serde(default = "inf")]
    pub points: f64,
}

fn inf() -> f64 {
    f64::INFINITY
}

impl Limits {
    pub fn for_tier(t: Tier) -> Limits {
        match t {
            Tier::Exact => Limits {
                reltol: 1e-9,
                abstol: 1e-15,
                nrms: 1e-9,
                maxerr: 1e-8,
                edge_tol: 1e-9,
                fra_tol: 1e-9,
                fra_first_tol: 1e-9,
                points: f64::INFINITY,
            },
            Tier::Tolerance | Tier::KnownDiff => Limits {
                reltol: 1e-3,
                abstol: 1e-12,
                nrms: 5e-3,
                maxerr: 5e-2,
                edge_tol: 1e-4,
                fra_tol: 2e-2,
                fra_first_tol: 1.5e-1,
                points: f64::INFINITY,
            },
        }
    }
}

/// Metadata from `* tspice: key=value ...` comment lines in the circuit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaseMeta {
    pub tier: Tier,
    pub reason: Option<String>,
    pub limits: Limits,
    /// Only compare these waveforms (default: all common variables).
    pub signals: Vec<String>,
    /// Treat waveforms as switching: judge edges at this level (or mid-swing when 0/NaN).
    pub edge_level: Option<f64>,
    /// Signals whose edges are compared (default: every compared signal when edge_level is set).
    pub edge_signals: Vec<String>,
    /// The `.raw`/`.op.raw` vector names (with type and alias columns) must
    /// equal LTspice's, in order and case. On by default; `vars=any` turns it
    /// off (extra vectors on our side are then ignored).
    #[serde(default)]
    pub exact_vars: bool,
}

impl CaseMeta {
    pub fn parse(netlist: &str) -> CaseMeta {
        let mut kv: Vec<(String, String)> = Vec::new();
        for l in netlist.lines() {
            let t = l.trim();
            let Some(rest) = t.strip_prefix('*').map(str::trim_start) else {
                continue;
            };
            let Some(rest) = rest.strip_prefix("tspice:") else {
                continue;
            };
            // `reason="..."` may contain spaces
            let mut s = rest.trim();
            while !s.is_empty() {
                let Some(eq) = s.find('=') else { break };
                let key = s[..eq].trim().to_ascii_lowercase();
                let after = &s[eq + 1..];
                let (val, next) = if let Some(q) = after.strip_prefix('"') {
                    let end = q.find('"').unwrap_or(q.len());
                    (q[..end].to_string(), q.get(end + 1..).unwrap_or(""))
                } else {
                    let end = after.find(char::is_whitespace).unwrap_or(after.len());
                    (after[..end].to_string(), &after[end..])
                };
                kv.push((key, val));
                s = next.trim_start();
            }
        }
        let tier = match kv
            .iter()
            .rev()
            .find(|(k, _)| k == "tier")
            .map(|(_, v)| v.as_str())
        {
            Some("exact") => Tier::Exact,
            Some("known-diff") | Some("known_diff") => Tier::KnownDiff,
            _ => Tier::Tolerance,
        };
        let mut m = CaseMeta {
            tier,
            reason: None,
            limits: Limits::for_tier(tier),
            signals: Vec::new(),
            edge_level: None,
            edge_signals: Vec::new(),
            exact_vars: true,
        };
        let num = |v: &str| v.parse::<f64>().ok();
        let list = |v: &str| {
            v.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        };
        for (k, v) in &kv {
            match k.as_str() {
                "reason" => m.reason = Some(v.clone()),
                "reltol" => m.limits.reltol = num(v).unwrap_or(m.limits.reltol),
                "abstol" => m.limits.abstol = num(v).unwrap_or(m.limits.abstol),
                "nrms" => m.limits.nrms = num(v).unwrap_or(m.limits.nrms),
                "maxerr" => m.limits.maxerr = num(v).unwrap_or(m.limits.maxerr),
                "edge_tol" => m.limits.edge_tol = num(v).unwrap_or(m.limits.edge_tol),
                "points" => m.limits.points = num(v).unwrap_or(m.limits.points),
                "fra_tol" => m.limits.fra_tol = num(v).unwrap_or(m.limits.fra_tol),
                "fra_first_tol" => {
                    m.limits.fra_first_tol = num(v).unwrap_or(m.limits.fra_first_tol)
                }
                "edge_level" => m.edge_level = Some(num(v).unwrap_or(f64::NAN)),
                "edge_signals" => m.edge_signals = list(v),
                "signals" => m.signals = list(v),
                "vars" => m.exact_vars = !v.eq_ignore_ascii_case("any"),
                _ => {}
            }
        }
        m
    }
}

/// One conformance test: a circuit and its LTspice golden directory.
#[derive(Debug, Clone)]
pub struct Case {
    /// Path relative to the circuits root, without `.cir` (e.g. `sources/pulse_rc`).
    pub rel: String,
    pub circuit: PathBuf,
    pub golden_dir: PathBuf,
    pub netlist: String,
    pub meta: CaseMeta,
}

impl Case {
    pub fn stem(&self) -> &str {
        self.rel.rsplit('/').next().unwrap_or(&self.rel)
    }

    /// Top-level feature group (`sources`, `meas`, ...).
    pub fn feature(&self) -> &str {
        self.rel.split('/').next().unwrap_or("")
    }

    fn golden_file(&self, ext: &str) -> PathBuf {
        self.golden_dir.join(format!("{}.{ext}", self.stem()))
    }

    pub fn has_golden(&self) -> bool {
        self.golden_file("raw").exists() || self.golden_file("op.raw").exists()
    }

    /// The golden results, read as a simulator output.
    pub fn golden(&self) -> Result<crate::sim::SimOutput, String> {
        let log = std::fs::read_to_string(self.golden_file("log")).ok();
        let read = |p: PathBuf| -> Result<Option<Dataset>, String> {
            if !p.exists() {
                return Ok(None);
            }
            let mut ds = raw::read_raw_file(&p)
                .map_err(|e| format!("{}: {e}", p.display()))?
                .dataset;
            if let Some(l) = &log {
                raw::apply_log_steps(&mut ds, l);
            }
            Ok(Some(ds))
        };
        Ok(crate::sim::SimOutput {
            main: read(self.golden_file("raw"))?,
            op: read(self.golden_file("op.raw"))?,
            log,
            files: self.golden_extra_files(),
            meas: None,
        })
    }

    /// Golden outputs besides `.raw`/`.op.raw`/`.log`/`.db`/`.cir`
    /// (`<stem>*.wav`, `<stem>.fra_*.raw`, ...).
    pub fn golden_extra_files(&self) -> Vec<PathBuf> {
        let stem = self.stem();
        let main = ["raw", "op.raw", "log", "db", "cir"].map(|e| format!("{stem}.{e}"));
        let mut v: Vec<PathBuf> = std::fs::read_dir(&self.golden_dir)
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.path())
                    .filter(|p| {
                        p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                            n.starts_with(&format!("{stem}.")) && !main.iter().any(|m| m == n)
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        v.sort();
        v
    }

    pub fn golden_db(&self) -> Option<PathBuf> {
        let p = self.golden_file("db");
        (p.metadata().map(|m| m.len()).unwrap_or(0) > 0).then_some(p)
    }
}

/// Directories containing a `.conformance-ignore` marker (e.g. spec probe
/// netlists without goldens) are skipped.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    if dir.join(".conformance-ignore").exists() {
        return;
    }
    if let Ok(rd) = std::fs::read_dir(dir) {
        let mut v: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        v.sort();
        for p in v {
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("cir")) {
                out.push(p);
            }
        }
    }
}

/// Find every `*.cir` under `circuits` and pair it with `golden/<rel>/`.
/// `filters` keep cases whose relative path contains any of the substrings.
pub fn discover(circuits: &Path, golden: &Path, filters: &[String]) -> Vec<Case> {
    let mut files = Vec::new();
    walk(circuits, &mut files);
    files
        .into_iter()
        .filter_map(|cir| {
            let rel = cir.strip_prefix(circuits).ok()?.with_extension("");
            let rel = rel.to_string_lossy().replace('\\', "/");
            if !filters.is_empty() && !filters.iter().any(|f| rel.contains(f.as_str())) {
                return None;
            }
            let netlist = std::fs::read_to_string(&cir).ok()?;
            let meta = CaseMeta::parse(&netlist);
            Some(Case {
                golden_dir: golden.join(&rel),
                rel,
                circuit: cir,
                netlist,
                meta,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meta_parsing() {
        let m = CaseMeta::parse(
            "* t\n* tspice: tier=known-diff reason=\"timestep control differs\" nrms=0.02\n* tspice: edge_level=6 signals=V(out),I(L1)\n",
        );
        assert_eq!(m.tier, Tier::KnownDiff);
        assert_eq!(m.reason.as_deref(), Some("timestep control differs"));
        assert_eq!(m.limits.nrms, 0.02);
        assert_eq!(m.edge_level, Some(6.0));
        assert_eq!(m.signals, vec!["V(out)", "I(L1)"]);
        assert_eq!(CaseMeta::parse("* nothing").tier, Tier::Tolerance);
        assert_eq!(CaseMeta::parse("* tspice: tier=exact").limits.reltol, 1e-9);
    }
}
