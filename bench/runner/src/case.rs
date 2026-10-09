//! Benchmark cases: a portable netlist plus JSON metadata, produced by `bench/gen/gen.py`.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Analysis {
    Tran,
    Ac,
    Dc,
    Noise,
    Op,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Compare {
    #[default]
    Waveform,
    Features,
    Both,
    Stats,
}

/// A scalar extracted from a waveform (period, average, crossing time, ...).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    pub name: String,
    pub kind: String,
    pub probe: String,
    #[serde(default)]
    pub level: Option<f64>,
    #[serde(default)]
    pub edge: Option<String>,
    #[serde(default)]
    pub from: Option<f64>,
    #[serde(default)]
    pub to: Option<f64>,
    #[serde(default)]
    pub x: Option<f64>,
    #[serde(default)]
    pub n: Option<usize>,
    /// Absolute scale for the relative error (avoids dividing by ~0).
    #[serde(default)]
    pub scale: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stats {
    pub probe: String,
    #[serde(default)]
    pub at: Option<f64>,
    pub mean: f64,
    pub std: f64,
    pub n: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meta {
    pub name: String,
    pub category: String,
    pub family: String,
    pub description: String,
    pub analysis: Analysis,
    #[serde(default)]
    pub tstop: Option<f64>,
    #[serde(default)]
    pub probes: Vec<String>,
    #[serde(default)]
    pub compare: Compare,
    #[serde(default)]
    pub window: Option<[f64; 2]>,
    #[serde(default)]
    pub tol: Option<f64>,
    #[serde(default)]
    pub features: Vec<Feature>,
    #[serde(default)]
    pub truth: Vec<Value>,
    #[serde(default)]
    pub truth_runs: Vec<Vec<Value>>,
    #[serde(default)]
    pub physics: Vec<Value>,
    #[serde(default)]
    pub stats: Option<Stats>,
    #[serde(default)]
    pub engines: Option<Vec<String>>,
    #[serde(default)]
    pub tight: Option<bool>,
    #[serde(default)]
    pub tight_n: Option<f64>,
    #[serde(default)]
    pub timeout: Option<f64>,
    #[serde(default)]
    pub save: Option<bool>,
}

impl Meta {
    pub fn tol(&self) -> f64 {
        self.tol.unwrap_or(1e-3)
    }
    pub fn timeout(&self) -> f64 {
        self.timeout.unwrap_or(300.0)
    }
    pub fn wants_tight(&self) -> bool {
        self.tight.unwrap_or(true)
    }
    pub fn has_truth(&self) -> bool {
        !self.truth.is_empty() || !self.truth_runs.is_empty()
    }
    pub fn supports(&self, engine: &str) -> bool {
        self.engines
            .as_ref()
            .is_none_or(|v| v.iter().any(|e| e == engine))
    }
}

#[derive(Debug, Clone)]
pub struct Case {
    pub meta: Meta,
    pub netlist: String,
}

impl Case {
    /// The case lists the engine (or lists none) and the engine has every model it uses
    /// (see `dialect::engine_lacks`).
    pub fn supports(&self, engine: &str) -> bool {
        self.meta.supports(engine) && crate::dialect::engine_lacks(engine, self).is_none()
    }
}

impl Case {
    pub fn name(&self) -> &str {
        &self.meta.name
    }

    /// Every base signal (`v(n)`, `i(vx)`, `onoise`) the metrics need.
    pub fn needed_signals(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut push = |s: &str| {
            for b in base_signals(s) {
                if !out.contains(&b) {
                    out.push(b);
                }
            }
        };
        for p in &self.meta.probes {
            push(p);
        }
        for f in &self.meta.features {
            push(&f.probe);
        }
        if let Some(s) = &self.meta.stats {
            push(&s.probe);
        }
        for t in &self.meta.truth {
            if let Some(sig) = t.get("signal").and_then(Value::as_str) {
                push(sig);
            }
            if let Some(vals) = t.get("values").and_then(Value::as_object) {
                for k in vals.keys() {
                    push(k);
                }
            }
        }
        for ph in &self.meta.physics {
            collect_physics_signals(ph, &mut push);
        }
        out
    }
}

fn collect_physics_signals(v: &Value, push: &mut impl FnMut(&str)) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                match (k.as_str(), x) {
                    ("i" | "v" | "probe", Value::String(s)) => push(s),
                    ("a" | "b", Value::String(s)) => push(&format!("v({s})")),
                    _ => collect_physics_signals(x, push),
                }
            }
        }
        Value::Array(a) => {
            for x in a {
                collect_physics_signals(x, push);
            }
        }
        _ => {}
    }
}

/// `v(a,b)` -> [`v(a)`, `v(b)`]; ground is dropped.
pub fn base_signals(probe: &str) -> Vec<String> {
    let p = probe.trim().to_ascii_lowercase();
    if let Some(inner) = p.strip_prefix("v(").and_then(|s| s.strip_suffix(')'))
        && inner.contains(',')
    {
        return inner
            .split(',')
            .map(str::trim)
            .filter(|n| *n != "0")
            .map(|n| format!("v({n})"))
            .collect();
    }
    if p == "v(0)" {
        return vec![];
    }
    vec![p]
}

pub fn load_cases(root: &Path, filter: &[String]) -> Result<Vec<Case>> {
    let mut out = Vec::new();
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root)
        .with_context(|| format!("reading {}", root.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for d in dirs {
        let mut files: Vec<PathBuf> = std::fs::read_dir(&d)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        files.sort();
        for jf in files {
            let meta: Meta = serde_json::from_str(&std::fs::read_to_string(&jf)?)
                .with_context(|| format!("parsing {}", jf.display()))?;
            let cir = jf.with_extension("cir");
            let netlist = std::fs::read_to_string(&cir)
                .with_context(|| format!("reading {}", cir.display()))?;
            let key = format!("{}/{}", meta.category, meta.name);
            if !filter.is_empty() && !filter.iter().any(|f| key.contains(f.as_str())) {
                continue;
            }
            out.push(Case { meta, netlist });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_signal_split() {
        assert_eq!(base_signals("V(p2,n)"), vec!["v(p2)", "v(n)"]);
        assert_eq!(base_signals("v(a,0)"), vec!["v(a)"]);
        assert_eq!(base_signals("I(Vl)"), vec!["i(vl)"]);
        assert_eq!(base_signals("onoise"), vec!["onoise"]);
    }

    #[test]
    fn physics_signals_collected() {
        let meta: Meta = serde_json::from_value(serde_json::json!({
            "name": "x", "category": "c", "family": "f", "description": "d", "analysis": "tran",
            "probes": ["v(out)"],
            "physics": [{"kind": "energy", "terms": [{"a": "vin", "b": "0", "i": "i(vin)"}]}]
        }))
        .unwrap();
        let c = Case {
            meta,
            netlist: String::new(),
        };
        let s = c.needed_signals();
        assert!(s.contains(&"v(vin)".to_string()));
        assert!(s.contains(&"i(vin)".to_string()));
        assert!(!s.contains(&"v(0)".to_string()));
    }
}
