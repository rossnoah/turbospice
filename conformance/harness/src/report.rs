//! Per-test JSON and markdown summary.

use crate::{Status, TestReport};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize)]
pub struct FeatureSummary {
    pub tests: usize,
    pub pass: usize,
    pub fail: usize,
    pub known_diff: usize,
    pub skipped: usize,
    pub error: usize,
}

impl FeatureSummary {
    fn add(&mut self, s: Status) {
        self.tests += 1;
        match s {
            Status::Pass => self.pass += 1,
            Status::Fail => self.fail += 1,
            Status::KnownDiff => self.known_diff += 1,
            Status::Skipped => self.skipped += 1,
            Status::Error => self.error += 1,
        }
    }

    /// Passing share of the tests that ran.
    pub fn pass_pct(&self) -> f64 {
        let ran = self.tests - self.skipped;
        if ran == 0 {
            0.0
        } else {
            100.0 * self.pass as f64 / ran as f64
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub simulator: String,
    pub total: FeatureSummary,
    pub features: BTreeMap<String, FeatureSummary>,
}

pub fn summarize(reports: &[TestReport]) -> Summary {
    let mut total = FeatureSummary::default();
    let mut features: BTreeMap<String, FeatureSummary> = BTreeMap::new();
    for r in reports {
        total.add(r.status);
        features.entry(r.feature.clone()).or_default().add(r.status);
    }
    Summary {
        simulator: reports
            .first()
            .map(|r| r.simulator.clone())
            .unwrap_or_default(),
        total,
        features,
    }
}

fn status_word(s: Status) -> &'static str {
    match s {
        Status::Pass => "pass",
        Status::Fail => "**FAIL**",
        Status::KnownDiff => "known-diff",
        Status::Skipped => "skipped",
        Status::Error => "**error**",
    }
}

pub fn markdown(reports: &[TestReport]) -> String {
    let s = summarize(reports);
    let mut md = String::new();
    md += "# turbo-spice conformance report\n\n";
    md += &format!("Simulator: `{}`\n\n", s.simulator);
    md += "| Feature | Tests | Pass | Fail | Known-diff | Error | Skipped | Pass % |\n|---|---:|---:|---:|---:|---:|---:|---:|\n";
    for (name, f) in s
        .features
        .iter()
        .chain(std::iter::once((&"**total**".to_string(), &s.total)))
    {
        md += &format!(
            "| {} | {} | {} | {} | {} | {} | {} | {:.0}% |\n",
            name,
            f.tests,
            f.pass,
            f.fail,
            f.known_diff,
            f.error,
            f.skipped,
            f.pass_pct()
        );
    }
    let bad: Vec<&TestReport> = reports
        .iter()
        .filter(|r| matches!(r.status, Status::Fail | Status::Error | Status::KnownDiff))
        .collect();
    if !bad.is_empty() {
        md += "\n## Failures and known differences\n\n";
        for r in bad {
            md += &format!(
                "### `{}` ({:?}, {})\n\n",
                r.rel,
                r.tier,
                status_word(r.status)
            );
            if let Some(reason) = &r.reason {
                md += &format!("Known difference: {reason}\n\n");
            }
            if let Some(m) = &r.message {
                md += &format!("{m}\n\n");
            }
            for c in r.checks.iter().filter(|c| !c.pass).take(12) {
                md += &format!(
                    "- {} `{}`: error {:.3e} > limit {:.1e}. {}\n",
                    c.kind, c.name, c.error, c.limit, c.detail
                );
            }
            md += "\n";
        }
    }
    md += "\n## All tests\n\n| Test | Tier | Status | Checks | Worst check |\n|---|---|---|---:|---|\n";
    for r in reports {
        let worst = r
            .worst()
            .map(|c| {
                format!(
                    "{} `{}` {:.2e} (limit {:.0e})",
                    c.kind, c.name, c.error, c.limit
                )
            })
            .or_else(|| r.message.clone())
            .unwrap_or_default();
        md += &format!(
            "| `{}` | {:?} | {} | {} | {} |\n",
            r.rel,
            r.tier,
            status_word(r.status),
            r.checks.len(),
            worst.replace('|', "\\|")
        );
    }
    md
}

/// Write `<out>/<rel>.json` per test plus `summary.json` and `summary.md`.
pub fn write(out: &Path, reports: &[TestReport]) -> std::io::Result<()> {
    std::fs::create_dir_all(out)?;
    for r in reports {
        let p = out.join(format!("{}.json", r.rel));
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(
            &p,
            serde_json::to_string_pretty(r).map_err(std::io::Error::other)?,
        )?;
    }
    let summary = summarize(reports);
    std::fs::write(
        out.join("summary.json"),
        serde_json::to_string_pretty(&summary).map_err(std::io::Error::other)?,
    )?;
    std::fs::write(out.join("summary.md"), markdown(reports))?;
    Ok(())
}

/// Write a standalone report: markdown at `path` and the JSON (summary plus
/// every test) at `path` with a `.json` extension.
pub fn write_report(path: &Path, reports: &[TestReport]) -> std::io::Result<()> {
    if let Some(d) = path.parent()
        && !d.as_os_str().is_empty()
    {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(path, markdown(reports))?;
    let json = serde_json::json!({
        "summary": summarize(reports),
        "tests": reports,
    });
    std::fs::write(
        path.with_extension("json"),
        serde_json::to_string_pretty(&json).map_err(std::io::Error::other)? + "\n",
    )?;
    Ok(())
}
