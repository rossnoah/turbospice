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
#[error(".meas syntax error: {msg}")]
pub struct MeasSyntaxError {
    pub msg: String,
    /// The statement (trimmed, continuations joined).
    pub text: String,
    /// Byte offset in `text` of the offending token, when known.
    pub offset: Option<usize>,
}

impl MeasSyntaxError {
    /// Message, statement and a caret under the offending token.
    pub fn render(&self) -> String {
        let mut s = format!("{self}\n{}", self.text);
        if let Some(o) = self.offset {
            let col = self.text[..o.min(self.text.len())].chars().count();
            s += &format!("\n{}^", " ".repeat(col));
        }
        s
    }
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

/// The logical lines of a netlist up to (not including) its `.end`: LTspice
/// ignores everything after it.
pub fn netlist_lines(netlist: &str) -> Vec<String> {
    let mut lines = join_continuations(netlist);
    if let Some(p) = lines.iter().position(|l| {
        let t = l.trim();
        t.len() >= 4
            && t[..4].eq_ignore_ascii_case(".end")
            && t[4..]
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || c == ';')
    }) {
        lines.truncate(p);
    }
    lines
}

/// Extract and parse every `.meas`/`.measure` line of a netlist (up to `.end`).
pub fn parse_netlist_meas(netlist: &str) -> Vec<Result<MeasStatement, MeasSyntaxError>> {
    netlist_lines(netlist)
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
///
/// Besides the statement structure, every expression is parsed, so that
/// `AVG V(b` is a syntax error (as in LTspice) rather than a failed measurement.
/// Errors carry the byte offset of the offending text in the trimmed statement.
pub fn parse_meas(line: &str) -> Result<MeasStatement, MeasSyntaxError> {
    let src = line.trim();
    let source = src.to_string();
    // byte offset of a subslice of `line` within `src`
    let off = |sub: &str| (sub.as_ptr() as usize).saturating_sub(src.as_ptr() as usize);
    let err_at = |m: &str, at: &str| MeasSyntaxError {
        msg: m.to_string(),
        text: source.clone(),
        offset: Some(off(at).min(source.len())),
    };
    // drop comment
    let body = match line.find(';') {
        Some(p) => &line[..p],
        None => line,
    };
    let mut rest = body.trim();
    let first = rest.split_whitespace().next().unwrap_or("");
    if !(first.eq_ignore_ascii_case(".meas") || first.eq_ignore_ascii_case(".measure")) {
        return Err(err_at("not a .meas statement", rest));
    }
    let after_cmd = &rest[first.len()..];
    rest = after_cmd.trim_start();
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
        .ok_or_else(|| err_at("missing measurement name", &after_cmd[after_cmd.len()..]))?;
    let name = name_tok.to_lowercase();
    let after_name = &rest[name_tok.len()..];
    rest = after_name.trim_start();

    let kws = keywords(rest);
    if kws.is_empty() || kws[0].1 != 0 {
        let word = rest.split_whitespace().next().unwrap_or("");
        let msg = if word.is_empty() {
            format!("missing measurement after the name; expected {MEAS_KINDS}")
        } else {
            let w = word.split(['=', '(']).next().unwrap_or(word);
            match suggest(w) {
                Some(s) => format!("unknown measurement `{w}` (did you mean {s}?)"),
                None => format!("unknown measurement `{w}`; expected {MEAS_KINDS}"),
            }
        };
        let at = if word.is_empty() {
            &after_name[after_name.len()..]
        } else {
            rest
        };
        return Err(err_at(&msg, at));
    }
    // segments: keyword -> argument text (to next keyword)
    struct Seg<'s> {
        kw: &'static str,
        kw_text: &'s str,
        arg: &'s str,
    }
    let segs: Vec<Seg> = kws
        .iter()
        .enumerate()
        .map(|(i, &(k, s, e))| {
            let end = kws.get(i + 1).map_or(rest.len(), |n| n.1);
            Seg {
                kw: k,
                kw_text: &rest[s..e],
                arg: rest[e..end].trim(),
            }
        })
        .collect();
    let unexpected = |s: &Seg| err_at(&format!("unexpected `{}` here", s.kw), s.kw_text);
    // every expression must parse
    let expr = |s: &str, what: &str, kw: &str| -> Result<String, MeasSyntaxError> {
        if s.is_empty() {
            // point just past the keyword
            return Err(err_at(&format!("missing {what} after {kw}"), s));
        }
        match crate::meas::expr::parse_expr(s) {
            Ok(_) => Ok(s.to_string()),
            Err(e) => Err(err_at(&format!("bad expression `{s}`: {e}"), s)),
        }
    };

    let parse_count = |v: &str, kw: &str| -> Result<Count, MeasSyntaxError> {
        let v = strip_eq(v);
        if v.eq_ignore_ascii_case("last") {
            return Ok(Count::Last);
        }
        let n = crate::meas::expr::parse_number(v)
            .map(|x| x.0)
            .ok_or_else(|| err_at(&format!("{kw} needs a count (a number or LAST)"), v))?;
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
                let s = &segs[i];
                match s.kw {
                    "TD" => td = Some(expr(strip_eq(s.arg), "a delay", "TD")?),
                    "RISE" => {
                        dir = Direction::Rise;
                        count = parse_count(s.arg, "RISE")?;
                    }
                    "FALL" => {
                        dir = Direction::Fall;
                        count = parse_count(s.arg, "FALL")?;
                    }
                    "CROSS" => {
                        dir = Direction::Cross;
                        count = parse_count(s.arg, "CROSS")?;
                    }
                    _ => break,
                }
                i += 1;
            }
            Ok((td, dir, count, i))
        };

    // Parse `lhs=rhs` / `lhs VAL=rhs` / `AT=x` for TRIG/TARG/WHEN starting at segs[i].
    let cond = |i: usize| -> Result<(Cond, usize), MeasSyntaxError> {
        let (kw, arg) = (segs[i].kw, segs[i].arg);
        let mut j = i + 1;
        let (lhs, rhs, at) =
            if kw == "AT" || (arg.is_empty() && segs.get(j).is_some_and(|s| s.kw == "AT")) {
                let a = if kw == "AT" {
                    arg
                } else {
                    j += 1;
                    segs[j - 1].arg
                };
                (
                    String::new(),
                    String::new(),
                    Some(expr(strip_eq(a), "a value", "AT")?),
                )
            } else if segs.get(j).is_some_and(|s| s.kw == "VAL") {
                let r = expr(strip_eq(segs[j].arg), "a value", "VAL")?;
                j += 1;
                (expr(arg, "an expression", kw)?, r, None)
            } else {
                let (l, r) = split_eq(arg).ok_or_else(|| {
                    err_at(
                        &format!("{kw} needs a condition: <expr>=<value> (or <expr> VAL=<value>)"),
                        if arg.is_empty() { segs[i].kw_text } else { arg },
                    )
                })?;
                // the sides are subslices of `arg`: locate them for errors
                let lpos = arg.find(l.as_str()).unwrap_or(0);
                let rpos = arg.rfind(r.as_str()).unwrap_or(0);
                expr(&arg[lpos..lpos + l.len()], "an expression", kw)?;
                expr(&arg[rpos..rpos + r.len()], "a value", "=")?;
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

    let s0 = &segs[0];
    let (k0, a0) = (s0.kw, s0.arg);
    let kind = match k0 {
        "PARAM" => {
            if segs.len() > 1 {
                return Err(unexpected(&segs[1]));
            }
            MeasKind::Param(expr(a0, "an expression", "PARAM")?)
        }
        "FIND" | "DERIV" => {
            let deriv = k0 == "DERIV";
            let e = expr(a0, "an expression", k0)?;
            let mut at = None;
            let mut when = None;
            let mut i = 1;
            if i < segs.len() {
                match segs[i].kw {
                    "AT" => {
                        at = Some(expr(strip_eq(segs[i].arg), "a value", "AT")?);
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
                return Err(unexpected(&segs[i]));
            }
            MeasKind::Find {
                expr: e,
                deriv,
                at,
                when,
            }
        }
        "WHEN" => {
            let (c, n) = cond(0)?;
            if n != segs.len() {
                return Err(unexpected(&segs[n]));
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
                Some((op, expr(a0, "an expression", k0)?))
            } else {
                None
            };
            let (mut from, mut to, mut trig, mut targ) = (None, None, None, None);
            while i < segs.len() {
                match segs[i].kw {
                    "FROM" => {
                        from = Some(expr(strip_eq(segs[i].arg), "a value", "FROM")?);
                        i += 1;
                    }
                    "TO" => {
                        to = Some(expr(strip_eq(segs[i].arg), "a value", "TO")?);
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
                    _ => return Err(unexpected(&segs[i])),
                }
            }
            // LTspice rejects FROM/TO mixed with TRIG/TARG, and TD without TRIG/TARG
            if (from.is_some() || to.is_some()) && (trig.is_some() || targ.is_some()) {
                let at = segs
                    .iter()
                    .find(|s| s.kw == "TRIG" || s.kw == "TARG")
                    .map_or(rest, |s| s.kw_text);
                return Err(err_at("FROM/TO cannot be combined with TRIG/TARG", at));
            }
            if op.is_none() && trig.is_none() && targ.is_none() {
                return Err(err_at(
                    "TRIG/TARG or an operation (AVG, MAX, ...) is required",
                    s0.kw_text,
                ));
            }
            MeasKind::Range {
                op,
                from,
                to,
                trig,
                targ,
            }
        }
        _ => return Err(unexpected(s0)),
    };
    Ok(MeasStatement {
        name,
        analysis,
        kind,
        source,
    })
}

const MEAS_KINDS: &str = "FIND, DERIV, PARAM, WHEN, AVG, MAX, MIN, PP, RMS, INTEG, TRIG or TARG";

/// The measurement keyword closest to a misspelling (`MAXX` -> `MAX`).
fn suggest(word: &str) -> Option<&'static str> {
    const STARTS: &[&str] = &[
        "FIND", "DERIV", "PARAM", "WHEN", "AVG", "MAX", "MIN", "PP", "RMS", "INTEG", "TRIG", "TARG",
    ];
    let w = word.to_ascii_uppercase();
    STARTS
        .iter()
        .map(|k| (edit_distance(&w, k), *k))
        .filter(|(d, k)| *d <= 1 || (*d == 2 && k.len() > 3))
        .min_by_key(|(d, _)| *d)
        .map(|(_, k)| k)
}

fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let sub = prev[j - 1] + usize::from(a[i - 1] != b[j - 1]);
            cur[j] = sub.min(prev[j] + 1).min(cur[j - 1] + 1);
        }
        prev = cur;
    }
    prev[b.len()]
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
    fn syntax_errors_are_located_and_readable() {
        let line = ".meas tran m1 MAXX V(b)";
        let e = parse_meas(line).unwrap_err();
        assert_eq!(e.offset, Some(line.find("MAXX").unwrap()));
        assert!(e.msg.contains("did you mean MAX"), "{}", e.msg);
        assert!(!e.to_string().contains("MeasSyntaxError"));

        let line = ".meas tran m4 AVG V(b";
        let e = parse_meas(line).unwrap_err();
        assert_eq!(e.offset, Some(line.find("V(b").unwrap()));
        assert!(e.msg.contains("unbalanced parentheses"), "{}", e.msg);
        assert!(e.render().ends_with(&format!("\n{}^", " ".repeat(18))));

        let line = "  .meas tran w WHEN V(a)=1+ RISE=2";
        let e = parse_meas(line).unwrap_err();
        assert_eq!(&line.trim()[e.offset.unwrap()..], "1+ RISE=2");

        let e = parse_meas(".meas tran f FIND V(a) AT 1m FROM 2").unwrap_err();
        assert!(e.msg.contains("unexpected `FROM`"), "{}", e.msg);
        let e = parse_meas(".meas tran f FIND V(a) WHEN V(a) RISE=x").unwrap_err();
        assert!(e.msg.contains("condition"), "{}", e.msg);
    }

    #[test]
    fn end_stops_extraction() {
        let n = "t\n.meas op a FIND V(a)\n.END ; done\n.meas op b FIND V(a)\n";
        assert_eq!(parse_netlist_meas(n).len(), 1);
        // `.ends` is not `.end`
        let n = "t\n.subckt x a\n.ends\n.meas op a FIND V(a)\n";
        assert_eq!(parse_netlist_meas(n).len(), 1);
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
