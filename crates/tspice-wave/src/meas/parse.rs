//! `.meas` statement parser.
//!
//! ```text
//! .MEAS[URE] [AC|DC|OP|TRAN|TF|NOISE] <name>
//!     [FIND|DERIV|PARAM <expr>] [WHEN <lhs>=<rhs> | AT[=]<x>] [TD=<t>] [RISE|FALL|CROSS=<n>|LAST]
//! .MEAS ... <name> [AVG|MAX|MIN|PP|RMS|INTEG <expr>]
//!     [FROM[=]<x1>] [TO[=]<x2>]
//!     [TRIG <lhs> [VAL]=<rhs> | TRIG AT=<x>] [TD=] [RISE|FALL|CROSS=]
//!     [TARG <lhs> [VAL]=<rhs> | TARG AT=<x>] [TD=] [RISE|FALL|CROSS=]
//! ```
//!
//! Expression text is kept verbatim (trimmed) because LTspice echoes it in the log.

use crate::dataset::AnalysisKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeOp {
    Avg,
    Max,
    Min,
    Pp,
    Rms,
    Integ,
}

impl RangeOp {
    pub fn keyword(self) -> &'static str {
        match self {
            RangeOp::Avg => "AVG",
            RangeOp::Max => "MAX",
            RangeOp::Min => "MIN",
            RangeOp::Pp => "PP",
            RangeOp::Rms => "RMS",
            RangeOp::Integ => "INTEG",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Rise,
    Fall,
    Cross,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Count {
    Nth(u32),
    Last,
}

/// A crossing condition `lhs = rhs` (or a fixed point `AT=x` for TRIG/TARG).
#[derive(Debug, Clone, PartialEq)]
pub struct Cond {
    pub lhs: String,
    pub rhs: String,
    /// `TRIG AT=x`: a fixed abscissa instead of a crossing.
    pub at: Option<String>,
    pub td: Option<String>,
    pub dir: Direction,
    pub count: Count,
}

impl Cond {
    /// Text echoed in the log: `lhs=rhs`.
    pub fn text(&self) -> String {
        format!("{}={}", self.lhs, self.rhs)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MeasKind {
    /// `FIND expr AT x` / `FIND expr WHEN cond` (and `FIND expr` alone: at the last point / OP).
    Find {
        expr: String,
        deriv: bool,
        at: Option<String>,
        when: Option<Cond>,
    },
    /// `WHEN cond`: the abscissa.
    When(Cond),
    /// `PARAM expr`.
    Param(String),
    /// Range measurement: `op expr` over FROM/TO or TRIG/TARG; no op = TARG - TRIG.
    Range {
        op: Option<(RangeOp, String)>,
        from: Option<String>,
        to: Option<String>,
        trig: Option<Cond>,
        targ: Option<Cond>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeasStatement {
    /// Lower-cased name.
    pub name: String,
    /// Analysis filter; `None` applies to any analysis.
    pub analysis: Option<AnalysisKind>,
    pub kind: MeasKind,
    /// The original statement text.
    pub source: String,
}

impl MeasStatement {
    /// LTspice `.db` `Measurements.Type`: 0 PARAM, 1 FIND/DERIV, 2 range, 3 WHEN.
    pub fn db_type(&self) -> i64 {
        match self.kind {
            MeasKind::Param(_) => 0,
            MeasKind::Find { .. } => 1,
            MeasKind::Range { .. } => 2,
            MeasKind::When(_) => 3,
        }
    }

    /// Expression text as LTspice echoes it (`MAX(V(out))`, `V(out)=0.2`, ...).
    /// `None` for TRIG/TARG measurements without an operator.
    pub fn display_expr(&self) -> Option<String> {
        match &self.kind {
            MeasKind::Find { expr, .. } => Some(expr.clone()),
            MeasKind::When(c) => Some(c.text()),
            MeasKind::Param(e) => Some(e.clone()),
            MeasKind::Range {
                op: Some((op, e)), ..
            } => Some(format!("{}({})", op.keyword(), e)),
            MeasKind::Range { op: None, .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("syntax error in .meas: {msg}: {text}")]
pub struct MeasSyntaxError {
    pub msg: String,
    pub text: String,
}

const KEYWORDS: &[&str] = &[
    "FIND", "DERIV", "PARAM", "WHEN", "AT", "TD", "RISE", "FALL", "CROSS", "AVG", "MAX", "MIN",
    "PP", "RMS", "INTEG", "FROM", "TO", "TRIG", "TARG", "VAL",
];

/// A keyword occurrence at bracket depth 0: (keyword, start byte, end byte of the keyword).
fn keywords(s: &str) -> Vec<(&'static str, usize, usize)> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        match c {
            b'(' | b'{' => depth += 1,
            b')' | b'}' => depth -= 1,
            _ => {}
        }
        let word_start = c.is_ascii_alphabetic() && (i == 0 || b[i - 1].is_ascii_whitespace());
        if depth == 0 && word_start {
            let mut j = i;
            while j < b.len() && b[j].is_ascii_alphabetic() {
                j += 1;
            }
            let w = &s[i..j];
            // a keyword is followed by whitespace, '=' or end of text
            let ends_ok = j == b.len() || b[j].is_ascii_whitespace() || b[j] == b'=';
            if ends_ok && let Some(k) = KEYWORDS.iter().find(|k| k.eq_ignore_ascii_case(w)) {
                out.push((*k, i, j));
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Split `lhs=rhs` at the top-level `=` that is not part of `<=`, `>=`, `==`, `!=`.
fn split_eq(s: &str) -> Option<(String, String)> {
    let b = s.as_bytes();
    let mut depth = 0;
    for i in 0..b.len() {
        match b[i] {
            b'(' | b'{' => depth += 1,
            b')' | b'}' => depth -= 1,
            b'=' if depth == 0 => {
                let prev = if i > 0 { b[i - 1] } else { b' ' };
                let next = b.get(i + 1).copied().unwrap_or(b' ');
                if b"<>=!".contains(&prev) || next == b'=' {
                    continue;
                }
                return Some((s[..i].trim().to_string(), s[i + 1..].trim().to_string()));
            }
            _ => {}
        }
    }
    None
}

fn strip_eq(s: &str) -> &str {
    let t = s.trim_start();
    t.strip_prefix('=').unwrap_or(t).trim()
}

/// Join `+` continuation lines and drop `;` comments.
pub fn join_continuations(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let l = line.trim_end_matches('\r');
        if let Some(rest) = l.trim_start().strip_prefix('+')
            && let Some(last) = out.last_mut()
        {
            last.push(' ');
            last.push_str(rest.trim());
            continue;
        }
        out.push(l.to_string());
    }
    out
}

/// Extract and parse every `.meas`/`.measure` line of a netlist.
pub fn parse_netlist_meas(netlist: &str) -> Vec<Result<MeasStatement, MeasSyntaxError>> {
    join_continuations(netlist)
        .into_iter()
        .filter(|l| {
            let t = l.trim_start().to_ascii_lowercase();
            t.starts_with(".meas ")
                || t.starts_with(".measure ")
                || t.starts_with(".meas\t")
                || t.starts_with(".measure\t")
        })
        .map(|l| parse_meas(&l))
        .collect()
}

/// Parse one `.meas` statement (continuations already joined).
pub fn parse_meas(line: &str) -> Result<MeasStatement, MeasSyntaxError> {
    let source = line.trim().to_string();
    let err = |m: &str| MeasSyntaxError {
        msg: m.to_string(),
        text: source.clone(),
    };
    // drop comment
    let body = match line.find(';') {
        Some(p) => &line[..p],
        None => line,
    };
    let mut rest = body.trim();
    let first = rest.split_whitespace().next().unwrap_or("");
    if !(first.eq_ignore_ascii_case(".meas") || first.eq_ignore_ascii_case(".measure")) {
        return Err(err("not a .meas statement"));
    }
    rest = rest[first.len()..].trim_start();
    // optional analysis
    let tok = rest.split_whitespace().next().unwrap_or("");
    let analysis = match tok.to_ascii_uppercase().as_str() {
        "TRAN" => Some(AnalysisKind::Transient),
        "AC" => Some(AnalysisKind::Ac),
        "DC" => Some(AnalysisKind::DcSweep),
        "OP" => Some(AnalysisKind::Operating),
        "TF" => Some(AnalysisKind::TransferFunction),
        "NOISE" => Some(AnalysisKind::Noise),
        _ => None,
    };
    if analysis.is_some() {
        rest = rest[tok.len()..].trim_start();
    }
    let name_tok = rest
        .split_whitespace()
        .next()
        .ok_or_else(|| err("missing name"))?;
    let name = name_tok.to_lowercase();
    rest = rest[name_tok.len()..].trim_start();

    let kws = keywords(rest);
    if kws.is_empty() || kws[0].1 != 0 {
        return Err(err("expected a measurement keyword"));
    }
    // segments: keyword -> argument text (to next keyword)
    let segs: Vec<(&str, &str)> = kws
        .iter()
        .enumerate()
        .map(|(i, &(k, _, e))| {
            let end = kws.get(i + 1).map_or(rest.len(), |n| n.1);
            (k, rest[e..end].trim())
        })
        .collect();

    let parse_count = |v: &str| -> Result<Count, MeasSyntaxError> {
        let v = strip_eq(v);
        if v.eq_ignore_ascii_case("last") {
            return Ok(Count::Last);
        }
        let n = crate::meas::expr::parse_number(v)
            .map(|x| x.0)
            .ok_or_else(|| err("bad count"))?;
        Ok(Count::Nth(n.max(1.0) as u32))
    };

    // Consume a condition's trailing qualifiers starting at segs[i].
    // Returns (td, dir, count, next index).
    let quals =
        |mut i: usize| -> Result<(Option<String>, Direction, Count, usize), MeasSyntaxError> {
            let mut td = None;
            let mut dir = Direction::Cross;
            let mut count = Count::Nth(1);
            while i < segs.len() {
                match segs[i].0 {
                    "TD" => td = Some(strip_eq(segs[i].1).to_string()),
                    "RISE" => {
                        dir = Direction::Rise;
                        count = parse_count(segs[i].1)?;
                    }
                    "FALL" => {
                        dir = Direction::Fall;
                        count = parse_count(segs[i].1)?;
                    }
                    "CROSS" => {
                        dir = Direction::Cross;
                        count = parse_count(segs[i].1)?;
                    }
                    _ => break,
                }
                i += 1;
            }
            Ok((td, dir, count, i))
        };

    // Parse `lhs=rhs` / `lhs VAL=rhs` / `AT=x` for TRIG/TARG/WHEN starting at segs[i].
    let cond = |i: usize| -> Result<(Cond, usize), MeasSyntaxError> {
        let (kw, arg) = segs[i];
        let mut j = i + 1;
        let (lhs, rhs, at) =
            if kw == "AT" || (arg.is_empty() && segs.get(j).is_some_and(|s| s.0 == "AT")) {
                let a = if kw == "AT" {
                    arg
                } else {
                    j += 1;
                    segs[j - 1].1
                };
                (String::new(), String::new(), Some(strip_eq(a).to_string()))
            } else if segs.get(j).is_some_and(|s| s.0 == "VAL") {
                let r = strip_eq(segs[j].1).to_string();
                j += 1;
                (arg.to_string(), r, None)
            } else {
                let (l, r) = split_eq(arg).ok_or_else(|| err("expected <lhs>=<rhs>"))?;
                (l, r, None)
            };
        let (td, dir, count, next) = quals(j)?;
        Ok((
            Cond {
                lhs,
                rhs,
                at,
                td,
                dir,
                count,
            },
            next,
        ))
    };

    let (k0, a0) = segs[0];
    let kind = match k0 {
        "PARAM" => {
            if segs.len() > 1 {
                return Err(err("unexpected text after PARAM"));
            }
            MeasKind::Param(a0.to_string())
        }
        "FIND" | "DERIV" => {
            let deriv = k0 == "DERIV";
            let mut at = None;
            let mut when = None;
            let mut i = 1;
            if i < segs.len() {
                match segs[i].0 {
                    "AT" => {
                        at = Some(strip_eq(segs[i].1).to_string());
                        i += 1;
                        // TD etc. are accepted and ignored with AT
                        let (_, _, _, n) = quals(i)?;
                        i = n;
                    }
                    "WHEN" => {
                        let (c, n) = cond(i)?;
                        when = Some(c);
                        i = n;
                    }
                    _ => {}
                }
            }
            if i != segs.len() {
                return Err(err("unexpected keyword"));
            }
            MeasKind::Find {
                expr: a0.to_string(),
                deriv,
                at,
                when,
            }
        }
        "WHEN" => {
            let (c, n) = cond(0)?;
            if n != segs.len() {
                return Err(err("unexpected keyword"));
            }
            MeasKind::When(c)
        }
        "AVG" | "MAX" | "MIN" | "PP" | "RMS" | "INTEG" | "TRIG" | "TARG" | "FROM" | "TO" => {
            let mut i = 0;
            let op = match k0 {
                "AVG" => Some(RangeOp::Avg),
                "MAX" => Some(RangeOp::Max),
                "MIN" => Some(RangeOp::Min),
                "PP" => Some(RangeOp::Pp),
                "RMS" => Some(RangeOp::Rms),
                "INTEG" => Some(RangeOp::Integ),
                _ => None,
            };
            let op = if let Some(op) = op {
                i = 1;
                Some((op, a0.to_string()))
            } else {
                None
            };
            let (mut from, mut to, mut trig, mut targ) = (None, None, None, None);
            while i < segs.len() {
                match segs[i].0 {
                    "FROM" => {
                        from = Some(strip_eq(segs[i].1).to_string());
                        i += 1;
                    }
                    "TO" => {
                        to = Some(strip_eq(segs[i].1).to_string());
                        i += 1;
                    }
                    "TRIG" => {
                        let (c, n) = cond(i)?;
                        trig = Some(c);
                        i = n;
                    }
                    "TARG" => {
                        let (c, n) = cond(i)?;
                        targ = Some(c);
                        i = n;
                    }
                    _ => return Err(err("unexpected keyword")),
                }
            }
            // LTspice rejects FROM/TO mixed with TRIG/TARG, and TD without TRIG/TARG
            if (from.is_some() || to.is_some()) && (trig.is_some() || targ.is_some()) {
                return Err(err("FROM/TO cannot be combined with TRIG/TARG"));
            }
            if op.is_none() && trig.is_none() && targ.is_none() {
                return Err(err("TRIG/TARG or an operation is required"));
            }
            MeasKind::Range {
                op,
                from,
                to,
                trig,
                targ,
            }
        }
        _ => return Err(err("unexpected keyword")),
    };
    Ok(MeasStatement {
        name,
        analysis,
        kind,
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forms() {
        let m = parse_meas(".meas TRAN Vmax MAX  v( out )").unwrap();
        assert_eq!(m.name, "vmax");
        assert_eq!(m.analysis, Some(AnalysisKind::Transient));
        assert_eq!(m.display_expr().unwrap(), "MAX(v( out ))");

        let m = parse_meas(".meas TRAN echo1 WHEN v(out) = 0.2").unwrap();
        assert_eq!(m.display_expr().unwrap(), "v(out)=0.2");

        let m =
            parse_meas(".meas TRAN trise TRIG V(out) VAL=0.1 RISE=1 TARG V(out) VAL=0.5 RISE=1")
                .unwrap();
        let MeasKind::Range {
            op: None,
            trig: Some(t),
            targ: Some(g),
            ..
        } = &m.kind
        else {
            panic!("{m:?}")
        };
        assert_eq!(
            (t.lhs.as_str(), t.rhs.as_str(), t.dir, t.count),
            ("V(out)", "0.1", Direction::Rise, Count::Nth(1))
        );
        assert_eq!(g.rhs, "0.5");

        let m = parse_meas(
            ".meas tavg2 AVG V(out) TRIG V(in) VAL=0.5 TD=1m RISE=1 TARG V(in) VAL=0.5 FALL=last",
        )
        .unwrap();
        assert_eq!(m.analysis, None);
        let MeasKind::Range {
            trig: Some(t),
            targ: Some(g),
            ..
        } = &m.kind
        else {
            panic!()
        };
        assert_eq!(t.td.as_deref(), Some("1m"));
        assert_eq!(g.count, Count::Last);
        assert_eq!(g.dir, Direction::Fall);

        let m = parse_meas(".meas t3 TRIG AT=1m TARG V(out) VAL=0.5 RISE=2").unwrap();
        let MeasKind::Range { trig: Some(t), .. } = &m.kind else {
            panic!()
        };
        assert_eq!(t.at.as_deref(), Some("1m"));

        let m = parse_meas(".meas TRAN vat FIND V(out) AT 2m").unwrap();
        assert!(matches!(&m.kind, MeasKind::Find { at: Some(a), deriv: false, .. } if a == "2m"));
        let m = parse_meas(".meas TRAN vat2 FIND V(out) AT=2.5m TD=0.5m").unwrap();
        assert!(matches!(&m.kind, MeasKind::Find { at: Some(a), .. } if a == "2.5m"));
        let m = parse_meas(".meas TRAN x FIND V(in) WHEN V(out)=V(in)*0.5 FALL=2 TD=1m").unwrap();
        let MeasKind::Find { when: Some(c), .. } = &m.kind else {
            panic!()
        };
        assert_eq!(
            (c.lhs.as_str(), c.rhs.as_str(), c.count),
            ("V(out)", "V(in)*0.5", Count::Nth(2))
        );

        let m = parse_meas(".meas AC tmp max mag(V(out)); peak").unwrap();
        assert_eq!(m.display_expr().unwrap(), "MAX(mag(V(out)))");
        let m = parse_meas(".meas tran r PARAM {vmax*2}").unwrap();
        assert_eq!(m.display_expr().unwrap(), "{vmax*2}");
        let m = parse_meas(".meas tran a AVG V(out) from=1m to=2m").unwrap();
        assert!(
            matches!(&m.kind, MeasKind::Range { from: Some(f), to: Some(t), .. } if f == "1m" && t == "2m")
        );
        let m = parse_meas(".meas tran c WHEN V(a)>=V(b)=1").unwrap();
        assert_eq!(m.display_expr().unwrap(), "V(a)>=V(b)=1");
        // max() as a function is not the MAX keyword
        let m = parse_meas(".meas tran f FIND max(V(a),V(b)) AT 1m").unwrap();
        assert!(matches!(&m.kind, MeasKind::Find { expr, .. } if expr == "max(V(a),V(b))"));
    }

    #[test]
    fn syntax_errors_match_ltspice() {
        assert!(
            parse_meas(".meas TRAN ft MAX V(out) FROM 1m TO 3m TRIG V(in) VAL=0.5 RISE=3").is_err()
        );
        assert!(parse_meas(".meas TRAN f2 MAX V(out) TD=2m").is_err());
        assert!(parse_meas(".meas TRAN x").is_err());
    }

    #[test]
    fn netlist_extraction() {
        let n = "* t\nR1 a b 1\n.meas tran a MAX V(a)\n+ FROM 1m\n.MEASURE AC b FIND V(a) AT 1k\n.end\n";
        let v = parse_netlist_meas(n);
        assert_eq!(v.len(), 2);
        assert!(
            matches!(&v[0].as_ref().unwrap().kind, MeasKind::Range { from: Some(f), .. } if f == "1m")
        );
    }
}
