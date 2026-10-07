//! Structured diagnostics shared by every front end.

use serde::{Deserialize, Serialize};
use tspice_netlist::SourceMap;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Note,
    Warning,
    Error,
}

/// One problem, located when possible (1-based line and column).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Diagnostic {
    pub severity: Severity,
    /// Machine-readable category (`syntax`, `undefined-model`, `simulation`, ...).
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub col: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_col: Option<usize>,
    /// The source line, for display.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// The circuit element the problem is about (`K1`, `x1:Q3`), when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<String>,
}

impl Diagnostic {
    pub fn new(severity: Severity, code: &str, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            severity,
            code: code.to_string(),
            message: message.into(),
            file: None,
            line: None,
            col: None,
            end_line: None,
            end_col: None,
            source: None,
            notes: Vec::new(),
            element: None,
        }
    }

    pub fn error(code: &str, message: impl Into<String>) -> Diagnostic {
        Diagnostic::new(Severity::Error, code, message)
    }

    pub fn warning(code: &str, message: impl Into<String>) -> Diagnostic {
        Diagnostic::new(Severity::Warning, code, message)
    }

    pub fn with_file(mut self, file: impl Into<String>) -> Diagnostic {
        self.file = Some(file.into());
        self
    }

    pub fn with_line(mut self, line: usize) -> Diagnostic {
        self.line = Some(line);
        self
    }

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    /// Convert a netlist front-end diagnostic, resolving its span.
    pub fn from_netlist(d: &tspice_netlist::Diagnostic, sources: &SourceMap) -> Diagnostic {
        let severity = match d.severity {
            tspice_netlist::Severity::Error => Severity::Error,
            tspice_netlist::Severity::Warning => Severity::Warning,
            tspice_netlist::Severity::Note => Severity::Note,
        };
        let mut out = Diagnostic::new(severity, &code_name(d.code), d.message.clone());
        if let Some(span) = d.span
            && (span.file.0 as usize) < sources.files.len()
        {
            let f = sources.get(span.file);
            let (l, c) = f.line_col(span.start);
            let (el, ec) = f.line_col(span.end);
            out.file = Some(f.path.display().to_string());
            out.line = Some(l);
            out.col = Some(c);
            out.end_line = Some(el);
            out.end_col = Some(ec);
            out.source = Some(f.line_text(l).to_string());
        }
        out.notes = d.notes.iter().map(|(n, _)| n.clone()).collect();
        out
    }

    /// `file(line:col): severity: message`, like a compiler.
    pub fn render(&self) -> String {
        let sev = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
        };
        let loc = match (&self.file, self.line, self.col) {
            (Some(f), Some(l), Some(c)) => format!("{f}({l}:{c}): "),
            (Some(f), Some(l), None) => format!("{f}({l}): "),
            (Some(f), None, _) => format!("{f}: "),
            _ => String::new(),
        };
        let mut s = format!("{loc}{sev}: {}", self.message);
        if let Some(src) = &self.source {
            s += "\n";
            s += src;
            if let Some(c) = self.col {
                let width = match (self.end_line, self.end_col) {
                    (Some(el), Some(ec)) if Some(el) == self.line && ec > c => ec - c,
                    _ => 1,
                };
                s += "\n";
                s += &" ".repeat(c.saturating_sub(1));
                s += &"^".repeat(width);
            }
        }
        for n in &self.notes {
            s += "\n  note: ";
            s += n;
        }
        s
    }
}

fn code_name(c: tspice_netlist::DiagCode) -> String {
    let dbg = format!("{c:?}");
    // CamelCase -> kebab-case
    let mut out = String::new();
    for (i, ch) in dbg.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if i > 0 {
                out.push('-');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

/// Convert many netlist diagnostics.
pub fn from_netlist_all(ds: &[tspice_netlist::Diagnostic], sources: &SourceMap) -> Vec<Diagnostic> {
    ds.iter()
        .map(|d| Diagnostic::from_netlist(d, sources))
        .collect()
}

pub fn has_errors(ds: &[Diagnostic]) -> bool {
    ds.iter().any(Diagnostic::is_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn netlist_diag_has_location() {
        let n = tspice_netlist::parse_str("t\nR1 a b 1k\nQ1 a\n.op\n", "x.cir");
        let r = tspice_netlist::elaborate(&n, &Default::default());
        let (diags, sources) = match r {
            Ok(r) => (r.diagnostics, r.sources),
            Err(e) => (e.diagnostics, e.sources),
        };
        let all = from_netlist_all(&diags, &sources);
        let d = all
            .iter()
            .find(|d| d.line.is_some())
            .expect("located diagnostic");
        assert_eq!(d.file.as_deref(), Some("x.cir"));
        assert!(d.line.unwrap() >= 2);
        assert!(!d.render().is_empty());
        assert_eq!(
            code_name(tspice_netlist::DiagCode::UndefinedModel),
            "undefined-model"
        );
    }
}
