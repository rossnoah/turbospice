//! LTspice plot-settings files (`.plt`).
//!
//! ```text
//! [Transient Analysis]
//! {
//!    Npanes: 1
//!    {
//!       traces: 1 {524290,0,"V(out)"}
//!       X: (' ',0,0,0.001,0.01)
//!       ...
//!    }
//! }
//! ```
//! Panes are separated by `},` and the last one closes with `}`. Unknown
//! keys and unparsable lines are kept verbatim.

use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::asc::Original;
use crate::common::Diagnostic;
use crate::text::{self, Raw, RawCollector, SourceInfo, Writer, split_lines_raw};

/// Axis tuple `(prefix, flag, lo, step, hi)`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Axis {
    /// SI prefix used for tick labels (`' '`, `K`, `m`, `µ`, ...; `_` = unused).
    pub prefix: char,
    pub flag: i64,
    pub lo: f64,
    pub step: f64,
    pub hi: f64,
}

/// Per-quantity axis `(prefix, a, b, c, lo, step, hi)` (`Volts:`, `Amps:`, `Units:`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UnitAxis {
    pub prefix: char,
    pub a: i64,
    pub b: i64,
    pub c: i64,
    pub lo: f64,
    pub step: f64,
    pub hi: f64,
}

/// `{id,axis,"expr"}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    /// Packed id; LTspice re-resolves `expr` against the raw file.
    pub id: i64,
    pub axis: i64,
    pub expr: String,
}

/// A parsed property value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "lowercase")]
pub enum PltValue {
    Int(i64),
    Ints(Vec<i64>),
    Num(f64),
    /// Number kept as written (eye-diagram timing fields).
    Axis(Axis),
    UnitAxis {
        unit: Option<String>,
        axis: UnitAxis,
    },
    Traces(Vec<Trace>),
    Str(String),
    /// `"style" a b (x1,y1) (x2,y2)` (Line/Arrow/Circle/Rectangle).
    Graphic {
        style: String,
        a: i64,
        b: i64,
        p1: (f64, f64),
        p2: (f64, f64),
    },
    /// `"style" a (x,y) ;text`.
    Label {
        style: String,
        a: i64,
        pos: (f64, f64),
        text: String,
    },
    Point((f64, f64)),
    /// Unknown key or unparsable value: kept verbatim.
    Raw(String),
}

/// `key: value`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PltProp {
    pub key: String,
    pub value: PltValue,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Pane {
    pub props: Vec<PltProp>,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub open_raw: Raw,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub close_raw: Raw,
}

impl Pane {
    pub fn get(&self, key: &str) -> Option<&PltValue> {
        self.props.iter().find(|p| p.key == key).map(|p| &p.value)
    }
    pub fn traces(&self) -> &[Trace] {
        match self.get("traces") {
            Some(PltValue::Traces(t)) => t,
            _ => &[],
        }
    }
}

/// One `[Plotname]` section.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PlotSection {
    pub name: String,
    /// Section-level properties (`Npanes`, `Active Pane`).
    pub props: Vec<PltProp>,
    pub panes: Vec<Pane>,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub header_raw: Raw,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub open_raw: Raw,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub close_raw: Raw,
}

impl PlotSection {
    pub fn get(&self, key: &str) -> Option<&PltValue> {
        self.props.iter().find(|p| p.key == key).map(|p| &p.value)
    }
}

/// A parsed `.plt` file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PlotSettings {
    pub sections: Vec<PlotSection>,
    /// Lines outside any section that could not be parsed, kept verbatim
    /// (with the index of the section they follow).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stray: Vec<(usize, String, Raw)>,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub trailing: Raw,
    #[serde(default)]
    pub source: SourceInfo,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagnostics: Vec<Diagnostic>,
    #[serde(skip)]
    pub(crate) original: Original,
}

/// Format like C's `%.15g`.
pub fn fmt_g(v: f64) -> String {
    fmt_g_prec(v, 15)
}

pub(crate) fn fmt_g_prec(v: f64, prec: usize) -> String {
    if v.is_nan() {
        return "nan".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "inf".into() } else { "-inf".into() };
    }
    if v == 0.0 {
        return if v.is_sign_negative() {
            "-0".into()
        } else {
            "0".into()
        };
    }
    let p = prec.max(1);
    let sci = format!("{:.*e}", p - 1, v);
    let (mant, exp) = sci.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let strip = |s: &str| -> String {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s.to_string()
        }
    };
    if exp < -4 || exp >= p as i32 {
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{}e{}{:02}", strip(mant), sign, exp.abs())
    } else {
        let decimals = (p as i32 - 1 - exp).max(0) as usize;
        strip(&format!("{:.*}", decimals, v))
    }
}

fn parse_num(s: &str) -> Option<f64> {
    let t = s.trim();
    match t.to_ascii_lowercase().as_str() {
        "inf" | "+inf" => return Some(f64::INFINITY),
        "-inf" => return Some(f64::NEG_INFINITY),
        _ => {}
    }
    t.parse::<f64>().ok()
}

fn split_tuple(s: &str) -> Option<Vec<&str>> {
    let inner = s.trim().strip_prefix('(')?.strip_suffix(')')?;
    Some(inner.split(',').collect())
}

fn parse_prefix(s: &str) -> Option<char> {
    let mut c = s.strip_prefix('\'')?.strip_suffix('\'')?.chars();
    let ch = c.next()?;
    if c.next().is_some() { None } else { Some(ch) }
}

fn parse_axis(s: &str) -> Option<Axis> {
    let f = split_tuple(s)?;
    if f.len() != 5 {
        return None;
    }
    Some(Axis {
        prefix: parse_prefix(f[0])?,
        flag: f[1].parse().ok()?,
        lo: parse_num(f[2])?,
        step: parse_num(f[3])?,
        hi: parse_num(f[4])?,
    })
}

fn parse_unit_axis(s: &str) -> Option<UnitAxis> {
    let f = split_tuple(s)?;
    if f.len() != 7 {
        return None;
    }
    Some(UnitAxis {
        prefix: parse_prefix(f[0])?,
        a: f[1].parse().ok()?,
        b: f[2].parse().ok()?,
        c: f[3].parse().ok()?,
        lo: parse_num(f[4])?,
        step: parse_num(f[5])?,
        hi: parse_num(f[6])?,
    })
}

fn parse_point(s: &str) -> Option<(f64, f64)> {
    let f = split_tuple(s)?;
    if f.len() != 2 {
        return None;
    }
    Some((parse_num(f[0])?, parse_num(f[1])?))
}

fn parse_quoted(s: &str) -> Option<(String, &str)> {
    let s = s.strip_prefix('"')?;
    let end = s.find('"')?;
    Some((s[..end].to_string(), s[end + 1..].trim_start()))
}

fn parse_traces(val: &str) -> Option<Vec<Trace>> {
    let (count, mut rest) = match val.split_once(' ') {
        Some((c, r)) => (c, r.trim_start()),
        None => (val, ""),
    };
    let n: usize = count.trim().parse().ok()?;
    let mut out = Vec::new();
    while let Some(r) = rest.strip_prefix('{') {
        let mut parts = r.splitn(3, ',');
        let id = parts.next()?.parse().ok()?;
        let axis = parts.next()?.parse().ok()?;
        let tail = parts.next()?;
        let t = tail.strip_prefix('"')?;
        // Expression ends at the first `"}` (embedded quotes are doubled).
        let end = t.find("\"}")?;
        out.push(Trace {
            id,
            axis,
            expr: t[..end].replace("\"\"", "\""),
        });
        rest = t[end + 2..].trim_start();
    }
    if !rest.is_empty() || out.len() != n {
        return None;
    }
    Some(out)
}

fn parse_value(key: &str, val: &str) -> PltValue {
    let parsed = match key {
        "Npanes" | "Active Pane" | "LargePixels" | "GridStyle" | "PltReal" | "PltImag"
        | "PltMag" | "PltDel" | "Representation" | "NeyeDiagPeriods" | "EyeDiagram" | "Nyquist" => {
            val.parse().ok().map(PltValue::Int)
        }
        "Log" | "PltPhi" => val
            .split_whitespace()
            .map(|t| t.parse().ok())
            .collect::<Option<Vec<i64>>>()
            .map(PltValue::Ints),
        "X" | "Y[0]" | "Y[1]" => parse_axis(val).map(PltValue::Axis),
        "Volts" | "Amps" => {
            parse_unit_axis(val).map(|axis| PltValue::UnitAxis { unit: None, axis })
        }
        "Units" => parse_quoted(val).and_then(|(u, rest)| {
            parse_unit_axis(rest).map(|axis| PltValue::UnitAxis {
                unit: Some(u),
                axis,
            })
        }),
        "traces" => parse_traces(val).map(PltValue::Traces),
        "Parametric" => parse_quoted(val)
            .filter(|(_, r)| r.is_empty())
            .map(|(s, _)| PltValue::Str(s)),
        "StepLegend" => parse_point(val).map(PltValue::Point),
        "Line" | "Arrow" | "Circle" | "Rectangle" => (|| {
            let (style, rest) = parse_quoted(val)?;
            let mut it = rest.splitn(4, ' ');
            let a = it.next()?.parse().ok()?;
            let b = it.next()?.parse().ok()?;
            let p1 = parse_point(it.next()?)?;
            let p2 = parse_point(it.next()?)?;
            Some(PltValue::Graphic {
                style,
                a,
                b,
                p1,
                p2,
            })
        })(),
        "Text" => (|| {
            let (style, rest) = parse_quoted(val)?;
            let (a, rest) = rest.split_once(' ')?;
            let (pt, text) = rest.split_once(" ;")?;
            Some(PltValue::Label {
                style,
                a: a.parse().ok()?,
                pos: parse_point(pt)?,
                text: text.to_string(),
            })
        })(),
        _ => None,
    };
    parsed.unwrap_or_else(|| PltValue::Raw(val.to_string()))
}

fn fmt_value(v: &PltValue) -> String {
    match v {
        PltValue::Int(i) => i.to_string(),
        PltValue::Ints(v) => v
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(" "),
        PltValue::Num(x) => fmt_g(*x),
        PltValue::Axis(a) => format!(
            "('{}',{},{},{},{})",
            a.prefix,
            a.flag,
            fmt_g(a.lo),
            fmt_g(a.step),
            fmt_g(a.hi)
        ),
        PltValue::UnitAxis { unit, axis: a } => {
            let t = format!(
                "('{}',{},{},{},{},{},{})",
                a.prefix,
                a.a,
                a.b,
                a.c,
                fmt_g(a.lo),
                fmt_g(a.step),
                fmt_g(a.hi)
            );
            match unit {
                Some(u) => format!("\"{u}\" {t}"),
                None => t,
            }
        }
        PltValue::Traces(t) => {
            let mut s = t.len().to_string();
            for tr in t {
                s += &format!(
                    " {{{},{},\"{}\"}}",
                    tr.id,
                    tr.axis,
                    tr.expr.replace('"', "\"\"")
                );
            }
            s
        }
        PltValue::Str(s) => format!("\"{s}\""),
        PltValue::Graphic {
            style,
            a,
            b,
            p1,
            p2,
        } => {
            format!(
                "\"{style}\" {a} {b} ({},{}) ({},{})",
                fmt_g(p1.0),
                fmt_g(p1.1),
                fmt_g(p2.0),
                fmt_g(p2.1)
            )
        }
        PltValue::Label {
            style,
            a,
            pos,
            text,
        } => {
            format!(
                "\"{style}\" {a} ({},{}) ;{text}",
                fmt_g(pos.0),
                fmt_g(pos.1)
            )
        }
        PltValue::Point(p) => format!("({},{})", fmt_g(p.0), fmt_g(p.1)),
        PltValue::Raw(s) => s.clone(),
    }
}

fn parse_prop(line: &str) -> Option<(String, PltValue)> {
    let s = line.trim();
    let (k, v) = s.split_once(':')?;
    Some((k.trim().to_string(), parse_value(k.trim(), v.trim())))
}

fn prop_unchanged(p: &PltProp) -> bool {
    match p.raw.line().and_then(parse_prop) {
        Some((k, v)) => k == p.key && v == p.value,
        None => false,
    }
}

fn structural_unchanged(raw: &Raw, expected: &str) -> bool {
    raw.line().is_some_and(|l| l.trim() == expected)
}

impl PlotSettings {
    pub fn parse(bytes: &[u8]) -> PlotSettings {
        let (text, source) = text::decode(bytes);
        let mut p = PlotSettings::parse_str(&text);
        p.source = source;
        p.original = Original(Some(Arc::from(bytes)));
        p
    }

    pub fn read(path: impl AsRef<Path>) -> std::io::Result<PlotSettings> {
        Ok(PlotSettings::parse(&std::fs::read(path)?))
    }

    pub fn parse_str(text: &str) -> PlotSettings {
        let mut ps = PlotSettings {
            source: SourceInfo::crlf(),
            ..Default::default()
        };
        let mut rc = RawCollector::new();
        // 0: between sections, 1: inside section braces, 2: inside a pane.
        let mut depth = 0;
        let mut have_header = false;
        for (i, l) in split_lines_raw(text).iter().enumerate() {
            let lineno = i + 1;
            let s = l.content.trim();
            if s.is_empty() {
                rc.blank(l);
                continue;
            }
            let raw = rc.take(l);
            let stray = |ps: &mut PlotSettings, msg: &str, raw: Raw| {
                ps.diagnostics.push(Diagnostic {
                    line: lineno,
                    message: msg.into(),
                });
                ps.stray
                    .push((ps.sections.len(), l.content.to_string(), raw));
            };
            match depth {
                0 => {
                    if s.starts_with('[') && s.ends_with(']') {
                        ps.sections.push(PlotSection {
                            name: s[1..s.len() - 1].to_string(),
                            header_raw: raw,
                            ..Default::default()
                        });
                        have_header = true;
                    } else if s == "{" && have_header {
                        ps.sections.last_mut().unwrap().open_raw = raw;
                        have_header = false;
                        depth = 1;
                    } else {
                        stray(&mut ps, "expected [Section] or {", raw);
                    }
                }
                _ => {
                    let sec = ps.sections.last_mut().unwrap();
                    if s == "{" && depth == 1 {
                        sec.panes.push(Pane {
                            open_raw: raw,
                            ..Default::default()
                        });
                        depth = 2;
                    } else if s == "}" || s == "}," {
                        if depth == 2 {
                            sec.panes.last_mut().unwrap().close_raw = raw;
                        } else {
                            sec.close_raw = raw;
                        }
                        depth -= 1;
                    } else if let Some((key, value)) = parse_prop(l.content) {
                        if matches!(value, PltValue::Raw(_)) {
                            ps.diagnostics.push(Diagnostic {
                                line: lineno,
                                message: format!("unknown key {key:?}"),
                            });
                        }
                        let prop = PltProp { key, value, raw };
                        let sec = ps.sections.last_mut().unwrap();
                        if depth == 2 {
                            sec.panes.last_mut().unwrap().props.push(prop);
                        } else {
                            sec.props.push(prop);
                        }
                    } else {
                        let prop = PltProp {
                            key: String::new(),
                            value: PltValue::Raw(l.content.to_string()),
                            raw,
                        };
                        ps.diagnostics.push(Diagnostic {
                            line: lineno,
                            message: "unparsable line".into(),
                        });
                        let sec = ps.sections.last_mut().unwrap();
                        if depth == 2 {
                            sec.panes.last_mut().unwrap().props.push(prop);
                        } else {
                            sec.props.push(prop);
                        }
                    }
                }
            }
        }
        if depth != 0 {
            ps.diagnostics.push(Diagnostic {
                line: 0,
                message: "unbalanced braces at end of file".into(),
            });
        }
        ps.trailing = rc.rest();
        ps
    }

    pub fn to_text(&self) -> String {
        let mut w = Writer::new(self.source.newline);
        let write_prop = |w: &mut Writer, p: &PltProp, indent: &str| {
            let c = if p.key.is_empty() {
                fmt_value(&p.value)
            } else {
                format!("{indent}{}: {}", p.key, fmt_value(&p.value))
            };
            let same = if p.key.is_empty() {
                p.raw.line().is_some()
            } else {
                prop_unchanged(p)
            };
            w.record(&p.raw, &c, same);
        };
        let strays = |w: &mut Writer, idx: usize| {
            for (_, line, raw) in self.stray.iter().filter(|(k, _, _)| *k == idx) {
                w.record(raw, line, raw.line() == Some(line.as_str()));
            }
        };
        strays(&mut w, 0);
        for (si, sec) in self.sections.iter().enumerate() {
            let h = format!("[{}]", sec.name);
            w.record(
                &sec.header_raw,
                &h,
                structural_unchanged(&sec.header_raw, &h),
            );
            w.record(&sec.open_raw, "{", structural_unchanged(&sec.open_raw, "{"));
            for p in &sec.props {
                write_prop(&mut w, p, "   ");
            }
            let n = sec.panes.len();
            for (i, pane) in sec.panes.iter().enumerate() {
                w.record(
                    &pane.open_raw,
                    "   {",
                    structural_unchanged(&pane.open_raw, "{"),
                );
                for p in &pane.props {
                    write_prop(&mut w, p, "      ");
                }
                let close = if i + 1 < n { "}," } else { "}" };
                w.record(
                    &pane.close_raw,
                    &format!("   {close}"),
                    structural_unchanged(&pane.close_raw, close),
                );
            }
            w.record(
                &sec.close_raw,
                "}",
                structural_unchanged(&sec.close_raw, "}"),
            );
            strays(&mut w, si + 1);
        }
        w.trailing(&self.trailing);
        w.finish()
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        if let Some(orig) = &self.original.0
            && PlotSettings::parse(orig) == *self
        {
            return orig.to_vec();
        }
        text::encode(&self.to_text(), self.source.encoding).0
    }

    pub fn write(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        std::fs::write(path, self.to_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AC: &str = "[AC Analysis]\r\n{\r\n   Npanes: 2\r\n   {\r\n      traces: 1 {524292,0,\"V(bp)\"}\r\n      X: ('K',0,1,0,100000)\r\n      Y[0]: (' ',0,0.00158489319246111,7,5.01187233627272)\r\n      Y[1]: ('_',0,1e+308,0,-1e+308)\r\n      Units: \"V/Hz\u{bd}\" ('n',0,0,1,6e-009,3e-010,9.3e-009)\r\n      Log: 1 2 0\r\n      PltPhi: 1 0\r\n   },\r\n   {\r\n      traces: 2 {524291,0,\"V(lp)\"} {0,1,\"-1/(1-V(a))\"}\r\n      Mystery: 42\r\n   }\r\n}\r\n";

    #[test]
    fn parse_plt() {
        let p = PlotSettings::parse_str(AC);
        assert_eq!(p.diagnostics.len(), 1, "{:?}", p.diagnostics);
        assert_eq!(p.to_text(), AC);
        let s = &p.sections[0];
        assert_eq!(s.name, "AC Analysis");
        assert_eq!(s.get("Npanes"), Some(&PltValue::Int(2)));
        assert_eq!(s.panes[1].traces()[1].expr, "-1/(1-V(a))");
        match s.panes[0].get("Y[1]") {
            Some(PltValue::Axis(a)) => assert_eq!(a.hi, -1e308),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn edit_and_canonical() {
        let mut p = PlotSettings::parse_str(AC);
        p.sections[0].panes.pop();
        let t = p.to_text();
        assert!(t.ends_with("      PltPhi: 1 0\r\n   }\r\n}\r\n"), "{t}");
    }

    #[test]
    fn g_format() {
        assert_eq!(fmt_g(0.00158489319246111), "0.00158489319246111");
        assert_eq!(fmt_g(1e308), "1e+308");
        assert_eq!(fmt_g(1e-6), "1e-06");
        assert_eq!(fmt_g(100000.0), "100000");
        assert_eq!(fmt_g(-0.3), "-0.3");
    }
}
