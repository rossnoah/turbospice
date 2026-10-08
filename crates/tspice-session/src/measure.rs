//! `.meas` plumbing between the elaborated circuit, `tspice-wave`'s evaluator
//! and the JSON results.
//!
//! Statements come from the elaborated circuit (so includes and `.end` are
//! honoured, and every statement has a source location for diagnostics).
//!
//! **Step indexing:** every `step` field produced by turbo-spice (here,
//! `get_raw_info`, `read_waveforms`, `get_signal_stats`, `query --step`, ...)
//! is a 0-based index. Only the LTspice-compatible `.log`/`.db` files keep
//! LTspice's 1-based step numbers.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tspice_netlist::SourceMap;
use tspice_netlist::circuit::FlatCircuit;
use tspice_wave::meas::parse::MeasSyntaxError;
use tspice_wave::meas::{MeasOptions, MeasReport, MeasStatement, parse_meas};

use crate::diag::Diagnostic;

/// One `.meas` result of one step.
///
/// Real results carry `value`. Complex (AC) results carry `re`/`im` and the
/// derived `mag`, `mag_db` and `phase_deg` instead: for `FIND V(out)` read
/// `mag_db`/`phase_deg`; for `FIND db(V(out))` the dB number is `re` (LTspice
/// keeps the complex logarithm, so the derived fields are not meaningful).
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct MeasValue {
    pub name: String,
    /// 0-based step index (as in `get_raw_info` `steps[].index`).
    pub step: usize,
    /// Step parameters of this step (stepped runs only).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, f64>,
    pub ok: bool,
    /// The result for real data (for WHEN: the abscissa where it happened).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub re: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub im: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mag: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mag_db: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase_deg: Option<f64>,
    /// The value as LTspice prints it in the `.log` (complex results only;
    /// for real results it would just repeat `value`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Flatten a measurement report into per-step values.
pub fn meas_values(report: &MeasReport) -> Vec<MeasValue> {
    let mut out = Vec::new();
    for (k, run) in report.results.iter().enumerate() {
        let params: BTreeMap<String, f64> = report
            .steps
            .get(k)
            .filter(|_| report.results.len() > 1)
            .map(|p| {
                p.iter()
                    .map(|(n, v)| (n.to_ascii_lowercase(), *v))
                    .collect()
            })
            .unwrap_or_default();
        for r in run {
            let mut m = MeasValue {
                name: r.name.clone(),
                step: k,
                params: params.clone(),
                ok: r.success,
                at: r.at,
                from: r.from,
                to: r.to,
                error: r.error.clone(),
                ..Default::default()
            };
            if r.success {
                let v = r
                    .value
                    .or(r.at.map(|x| num_complex::Complex64::new(x, 0.0)));
                match v {
                    Some(z) if r.complex => {
                        m.re = Some(z.re);
                        m.im = Some(z.im);
                        m.mag = Some(z.norm());
                        m.mag_db = Some(20.0 * z.norm().log10()).filter(|d| d.is_finite());
                        m.phase_deg = Some(z.arg().to_degrees());
                        m.text = Some(report.options.value(r));
                    }
                    Some(z) => m.value = Some(z.re),
                    None => {}
                }
            }
            out.push(m);
        }
    }
    out
}

/// The `.meas` statements of a circuit, parsed, with located diagnostics.
pub struct MeasPlan {
    pub statements: Vec<MeasStatement>,
    pub syntax_errors: Vec<MeasSyntaxError>,
    /// Where each statement is (`file`, `line`, `source`), parallel to `statements`.
    pub locations: Vec<Diagnostic>,
    /// Errors for statements that don't parse.
    pub diagnostics: Vec<Diagnostic>,
    pub options: MeasOptions,
}

/// Parse the circuit's `.meas` statements.
pub fn plan(c: &FlatCircuit, sources: &SourceMap) -> MeasPlan {
    let mut p = MeasPlan {
        statements: Vec::new(),
        syntax_errors: Vec::new(),
        locations: Vec::new(),
        diagnostics: Vec::new(),
        options: options(c),
    };
    for m in &c.measures {
        let span = m.span;
        let located = (span.file.0 as usize) < sources.files.len() && !span.is_empty();
        let (line, file_off) = if located {
            let f = sources.get(span.file);
            let slice = f
                .text
                .get(span.start as usize..span.end as usize)
                .unwrap_or("");
            let split = tspice_netlist::lines::split(span.file, slice, false);
            match split.lines.into_iter().next() {
                Some(l) => (l.text.clone(), Some(l)),
                None => (slice.to_string(), None),
            }
        } else {
            let a = m.analysis.as_deref().unwrap_or("");
            (format!(".meas {a} {} {}", m.name, m.body), None)
        };
        // location of a byte offset in `line` (trimmed)
        let loc = |off: Option<usize>| -> Diagnostic {
            let mut d = Diagnostic::error("meas-syntax", "");
            if !located {
                return d;
            }
            let f = sources.get(span.file);
            let lead = line.len() - line.trim_start().len();
            let file_pos = match (&file_off, off) {
                (Some(l), Some(o)) => span.start as usize + l.file_offset(lead + o),
                _ => span.start as usize,
            };
            let (ln, col) = f.line_col(file_pos as u32);
            d.file = Some(f.path.display().to_string());
            d.line = Some(ln);
            d.col = Some(col);
            d.source = Some(f.line_text(ln).to_string());
            d
        };
        match parse_meas(&line) {
            Ok(s) => {
                let mut d = loc(None);
                d.col = None;
                p.statements.push(s);
                p.locations.push(d);
            }
            Err(e) => {
                let mut d = loc(e.offset);
                d.message = format!(".meas {}: {}", m.name, e.msg);
                p.diagnostics.push(d);
                p.syntax_errors.push(e);
            }
        }
    }
    p
}

fn options(c: &FlatCircuit) -> MeasOptions {
    let digits = c.options.measdgt.to_string();
    let mut kv = vec![("measdgt", digits.as_str())];
    if let Some(f) = c.options.other.get("meascplxfmt") {
        kv.push(("meascplxfmt", f.as_str()));
    }
    MeasOptions::from_options(kv)
}

/// The first measurement (in netlist order) that names a vector missing from
/// the results, as LTspice reports it: `Voltage not found.` / `Current not
/// found.` with a caret under the vector (oracle: questions/q017d; all the
/// run's measurements are then suppressed).
pub fn missing_trace(report: &MeasReport, locations: &[Diagnostic]) -> Option<Diagnostic> {
    for (i, st) in report.statements.iter().enumerate() {
        let err = report.results.iter().find_map(|run| {
            run.iter()
                .find(|r| r.name == st.name && !r.success)
                .and_then(|r| r.error.as_deref())
                .and_then(|e| e.strip_prefix("unknown trace "))
                .map(str::to_string)
        });
        let Some(trace) = err else { continue };
        let mut d = locations
            .get(i)
            .cloned()
            .unwrap_or_else(|| Diagnostic::error("", ""));
        let voltage = trace.to_ascii_lowercase().starts_with("v(");
        d.severity = crate::diag::Severity::Error;
        d.code = "meas-missing-trace".into();
        d.message = if voltage {
            "Voltage not found.".into()
        } else {
            "Current not found.".into()
        };
        if let Some(src) = &d.source {
            let lower = src.to_ascii_lowercase();
            if let Some(pos) = lower.find(&trace.to_ascii_lowercase()) {
                let col = src[..pos].chars().count() + 1;
                d.col = Some(col);
                d.end_line = d.line;
                d.end_col = Some(col + trace.chars().count());
            }
        }
        return Some(d);
    }
    None
}

/// One warning per measurement that failed in at least one step, located at
/// its `.meas` line.
pub fn failure_warnings(report: &MeasReport, locations: &[Diagnostic]) -> Vec<Diagnostic> {
    let n_runs = report.results.len();
    let mut out = Vec::new();
    for (i, st) in report.statements.iter().enumerate() {
        let mut failed: Vec<(usize, String)> = Vec::new();
        for (k, run) in report.results.iter().enumerate() {
            if let Some(r) = run.iter().find(|r| r.name == st.name)
                && !r.success
            {
                failed.push((k, r.error.clone().unwrap_or_else(|| "failed".into())));
            }
        }
        if failed.is_empty() {
            continue;
        }
        let why = &failed[0].1;
        let msg = if n_runs > 1 {
            let idx: Vec<String> = failed.iter().map(|(k, _)| k.to_string()).collect();
            format!(
                "measurement \"{}\" failed in {} of {n_runs} steps ({}): {why}",
                st.name,
                failed.len(),
                idx.join(", ")
            )
        } else {
            format!("measurement \"{}\" failed: {why}", st.name)
        };
        let mut d = locations
            .get(i)
            .cloned()
            .unwrap_or_else(|| Diagnostic::error("", ""));
        d.severity = crate::diag::Severity::Warning;
        d.code = "meas-failed".into();
        d.message = msg;
        out.push(d);
    }
    out
}
