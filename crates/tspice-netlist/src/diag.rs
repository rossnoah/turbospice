//! Diagnostics with source spans.

use std::fmt::Write as _;

use crate::source::{SourceMap, Span};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Note,
    Warning,
    Error,
}

/// Machine-readable category, so tools can filter or fix diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiagCode {
    Syntax,
    UnknownElement,
    UnknownDirective,
    BadValue,
    UndefinedParam,
    CircularParam,
    UndefinedModel,
    UndefinedSubckt,
    NodeCount,
    FileNotFound,
    ProtectedFile,
    Duplicate,
    Unsupported,
    Ignored,
    Step,
    Other,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: DiagCode,
    pub message: String,
    pub span: Option<Span>,
    /// Extra context lines ("while instantiating x1", "defined here").
    pub notes: Vec<(String, Option<Span>)>,
}

impl Diagnostic {
    pub fn error(code: DiagCode, message: impl Into<String>, span: Option<Span>) -> Self {
        Diagnostic {
            severity: Severity::Error,
            code,
            message: message.into(),
            span,
            notes: Vec::new(),
        }
    }
    pub fn warning(code: DiagCode, message: impl Into<String>, span: Option<Span>) -> Self {
        Diagnostic {
            severity: Severity::Warning,
            code,
            message: message.into(),
            span,
            notes: Vec::new(),
        }
    }
    pub fn note(mut self, msg: impl Into<String>, span: Option<Span>) -> Self {
        self.notes.push((msg.into(), span));
        self
    }
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    /// Render like LTspice: `path(line): message`, the source line, and a
    /// caret underline. Column information is appended for editors.
    pub fn render(&self, sources: &SourceMap) -> String {
        let mut out = String::new();
        let sev = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
        };
        match self.span {
            Some(span) if (span.file.0 as usize) < sources.files.len() => {
                let f = sources.get(span.file);
                let (line, col) = f.line_col(span.start);
                let _ = writeln!(
                    out,
                    "{}({}:{}): {sev}: {}",
                    f.path.display(),
                    line,
                    col,
                    self.message
                );
                let text = f.line_text(line);
                let _ = writeln!(out, "{text}");
                let (end_line, end_col) = f.line_col(span.end);
                let width = if end_line == line {
                    (end_col - col).max(1)
                } else {
                    text.chars().count() + 1 - col
                };
                let pad: String = text
                    .chars()
                    .take(col - 1)
                    .map(|c| if c == '\t' { '\t' } else { ' ' })
                    .collect();
                let _ = writeln!(out, "{pad}{}", "^".repeat(width.max(1)));
            }
            _ => {
                let _ = writeln!(out, "{sev}: {}", self.message);
            }
        }
        for (n, sp) in &self.notes {
            match sp {
                Some(s) if (s.file.0 as usize) < sources.files.len() => {
                    let f = sources.get(s.file);
                    let (l, c) = f.line_col(s.start);
                    let _ = writeln!(out, "  note: {n} ({}:{l}:{c})", f.path.display());
                }
                _ => {
                    let _ = writeln!(out, "  note: {n}");
                }
            }
        }
        out
    }
}

/// Render many diagnostics.
pub fn render_all(diags: &[Diagnostic], sources: &SourceMap) -> String {
    diags.iter().map(|d| d.render(sources)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{Encoding, FileId, SourceFile};

    #[test]
    fn render_caret() {
        let mut sm = SourceMap::default();
        let id = sm.add(SourceFile::new(
            "t.cir".into(),
            "title\nR1 a b 1x2y\n".into(),
            Encoding::Utf8,
        ));
        assert_eq!(id, FileId(0));
        let d = Diagnostic::error(DiagCode::BadValue, "bad value", Some(Span::new(id, 13, 17)));
        let r = d.render(&sm);
        assert_eq!(
            r,
            "t.cir(2:8): error: bad value\nR1 a b 1x2y\n       ^^^^\n"
        );
    }
}
