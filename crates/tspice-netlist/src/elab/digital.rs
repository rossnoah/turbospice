//! `.digital` ... `.enddigital` blocks (TurboSpice extension, the syntax is
//! in docs/spec/digital.md) -> `FlatCircuit::digital`.
//!
//! A block holds `.model <name> logic ...` cards and instance lines
//! `<name> <type> <pin>... [key=value]...`. Pins are digital nets, except the
//! analog side of the bridges (`a2d`/`adc`: second pin, `d2a`/`dac`: first
//! pin), which are analog nodes. Buses `q[3:0]` expand into bit nets, most
//! significant first. Digital net names follow the analog flattening rules
//! (`x1:n` inside an instance, ports map to the outer net) without creating
//! analog nodes; ports are resolved to the outer names in
//! [`Builder::collapse_pins`](super::build::Builder::collapse_pins).

use std::collections::BTreeMap;

use tspice_expr::{Profile, Value, fold};

use crate::ast::*;
use crate::circuit::{DigitalInst, DigitalModel, DigitalPin};
use crate::diag::DiagCode;
use crate::source::Span;

use super::build::{Builder, Inst};

/// Elaborate every top-level `.digital` block.
pub(crate) fn blocks<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, stmts: &[&Stmt]) {
    for s in stmts {
        if let StmtKind::Digital(lines) = &s.kind {
            block(b, inst, lines, s.span);
        }
    }
}

/// Elaborate a `.digital` block of a subcircuit body for one instance.
pub(crate) fn subckt_block<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, s: &Stmt) {
    if let StmtKind::Digital(lines) = &s.kind {
        block(b, inst, lines, s.span);
    }
}

/// Which positional pin of a primitive is an analog node.
fn analog_pin(kind: &str) -> Option<usize> {
    match kind {
        "a2d" | "adc" => Some(1),
        "d2a" | "dac" => Some(0),
        _ => None,
    }
}

/// Split a line into words; `{...}` and `"..."` stay whole and `a = b` is
/// joined into `a=b`.
pub(crate) fn tokens(line: &str) -> Vec<String> {
    let mut raw: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut quote = false;
    for c in line.chars() {
        match c {
            '"' => {
                quote = !quote;
                cur.push(c);
            }
            '{' if !quote => {
                depth += 1;
                cur.push(c);
            }
            '}' if !quote => {
                depth -= 1;
                cur.push(c);
            }
            c if c.is_whitespace() && depth <= 0 && !quote => {
                if !cur.is_empty() {
                    raw.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        raw.push(cur);
    }
    // join `a = b`, `a= b`, `a =b`
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let t = &raw[i];
        if t == "=" && !out.is_empty() && i + 1 < raw.len() {
            let last = out.pop().unwrap();
            out.push(format!("{last}={}", raw[i + 1]));
            i += 2;
        } else if t.starts_with('=') && !out.is_empty() {
            let last = out.pop().unwrap();
            out.push(format!("{last}{t}"));
            i += 1;
        } else if t.ends_with('=') && i + 1 < raw.len() {
            out.push(format!("{t}{}", raw[i + 1]));
            i += 2;
        } else {
            out.push(t.clone());
            i += 1;
        }
    }
    out
}

/// Expand a bus reference: `q[3:0]` -> `q[3] q[2] q[1] q[0]`, `q[0:2]` ->
/// `q[0] q[1] q[2]`, `q[5]` -> `q[5]`; anything else is one net.
pub(crate) fn expand_bus(name: &str) -> Option<Vec<String>> {
    let Some(open) = name.find('[') else {
        return Some(vec![name.to_string()]);
    };
    let base = &name[..open];
    let inner = name[open + 1..].strip_suffix(']')?;
    if base.is_empty() {
        return None;
    }
    let idx = |s: &str| s.trim().parse::<i64>().ok();
    match inner.split_once(':') {
        Some((a, b)) => {
            let (a, b) = (idx(a)?, idx(b)?);
            if (a - b).abs() > 4096 {
                return None;
            }
            let v: Vec<String> = if a >= b {
                (b..=a).rev().map(|i| format!("{base}[{i}]")).collect()
            } else {
                (a..=b).map(|i| format!("{base}[{i}]")).collect()
            };
            Some(v)
        }
        None => Some(vec![format!("{base}[{}]", idx(inner)?)]),
    }
}

/// A `key=value` value: a number (engineering suffixes), `{expr}`, or text.
enum Val {
    Num(f64),
    Text(String),
}

fn value(inst: &Inst, v: &str, span: Span) -> Option<Val> {
    if let Ok(x) = tspice_units::parse_number(v) {
        return Some(Val::Num(x));
    }
    if let Some(src) = v.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
        let e = tspice_expr::parse(src, Profile::PARAM).ok()?;
        return match inst.frame.eval_expr(&e, Profile::PARAM, span).ok()? {
            Value::Num(x) => Some(Val::Num(x)),
            other => Some(Val::Text(other.to_text())),
        };
    }
    let t = v.trim_matches('"');
    Some(Val::Text(t.to_string()))
}

fn block<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, lines: &[String], span: Span) {
    for l in lines {
        let t = l.trim();
        if t.is_empty() || t.starts_with('*') || t.starts_with(';') {
            continue;
        }
        // trailing `;` comments (the parser warns about `data=1;2`)
        let t = t.split_once(';').map_or(t, |(a, _)| a).trim();
        let toks = tokens(t);
        let Some(head) = toks.first() else { continue };
        if fold(head) == ".model" {
            model(b, inst, &toks, span);
            continue;
        }
        if head.starts_with('.') {
            b.error(
                DiagCode::Syntax,
                format!("Unexpected statement in .digital block: `{t}`"),
                span,
            );
            continue;
        }
        let Some(kind) = toks.get(1).map(|k| fold(k)) else {
            b.error(
                DiagCode::Syntax,
                format!(".digital: expected `<name> <type> <pins...>` in `{t}`"),
                span,
            );
            continue;
        };
        let mut pins = Vec::new();
        let mut params = BTreeMap::new();
        let mut text = BTreeMap::new();
        let mut ok = true;
        for tok in &toks[2..] {
            if let Some((k, v)) = tok.split_once('=') {
                match value(inst, v, span) {
                    Some(Val::Num(x)) => {
                        params.insert(fold(k), x);
                    }
                    Some(Val::Text(s)) => {
                        text.insert(fold(k), s);
                    }
                    None => {
                        b.error(DiagCode::BadValue, format!("Bad value `{tok}`"), span);
                        ok = false;
                    }
                }
                continue;
            }
            if analog_pin(&kind) == Some(pins.len()) {
                let flat = b.flat_node(inst, tok);
                pins.push(DigitalPin::Node(b.node_id(&flat)));
                continue;
            }
            let Some(bits) = expand_bus(&fold(tok)) else {
                b.error(DiagCode::Syntax, format!("Bad bus `{tok}`"), span);
                ok = false;
                continue;
            };
            pins.push(DigitalPin::Net(
                bits.iter().map(|n| digital_net(b, inst, n)).collect(),
            ));
        }
        if !ok {
            continue;
        }
        b.c.digital.insts.push(DigitalInst {
            name: inst.flat(head),
            kind,
            pins,
            params,
            text,
            span,
        });
    }
}

/// A `;` written as a list separator (`data=1;2;3`) starts a comment, so
/// the list silently ends at the first word. `before` is the line up to
/// the `;`, `comment` the text after it. Returns the warning if the `;`
/// directly follows the items of a `data=` list (the only list-valued
/// parameter) and the comment starts with a number, which is what a list
/// separator looks like.
pub(crate) fn semicolon_list(before: &str, comment: &str) -> Option<String> {
    if before.ends_with(char::is_whitespace) {
        return None;
    }
    let lower = before.to_ascii_lowercase();
    let at = lower
        .rmatch_indices("data=")
        .map(|(i, _)| i)
        .find(|&i| i == 0 || lower[..i].ends_with(char::is_whitespace))?;
    let items = &before[at + 5..];
    // still inside the list: only words, commas and blanks since `data=`
    if items.is_empty()
        || !items
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ',' | ' ' | '\t'))
    {
        return None;
    }
    let next = comment.trim_start();
    let first = next.split([';', ',', ' ', '\t']).next().unwrap_or("");
    if !first.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let last = items
        .rsplit([',', ' ', '\t'])
        .next()
        .unwrap_or(items)
        .to_string();
    let rest: String = next.chars().take(24).collect();
    Some(format!(
        "`{last};{rest}`: `;` starts a comment, so the `data=` list ends at `{last}` and the rest of the line is ignored; separate list items with commas or spaces"
    ))
}

/// Flat name of a digital net: as an analog node name would be flattened
/// (ports give the instance's inner pin name, renamed to the outer net in
/// `collapse_pins`), but without creating an analog node.
fn digital_net(b: &Builder, inst: &Inst, local: &str) -> String {
    b.flat_node(inst, local)
}

fn model<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, toks: &[String], span: Span) {
    // `.model <name> logic [(] k=v ... [)]`
    let (Some(name), Some(kind)) = (toks.get(1), toks.get(2)) else {
        b.error(DiagCode::Syntax, ".model: expected <name> logic", span);
        return;
    };
    let (kind, first) = match kind.split_once('(') {
        Some((k, rest)) => (k.to_string(), Some(rest.to_string())),
        None => (kind.clone(), None),
    };
    if fold(&kind) != "logic" {
        b.error(
            DiagCode::Syntax,
            format!("`.model {name} {kind}`: a .digital block only takes `logic` models"),
            span,
        );
        return;
    }
    let mut params = BTreeMap::new();
    let rest = first.into_iter().chain(toks[3..].iter().cloned());
    for tok in rest {
        let tok = tok.trim_matches(|c| c == '(' || c == ')');
        if tok.is_empty() {
            continue;
        }
        let Some((k, v)) = tok.split_once('=') else {
            b.error(
                DiagCode::Syntax,
                format!("Bad model parameter `{tok}`"),
                span,
            );
            continue;
        };
        match value(inst, v, span) {
            Some(Val::Num(x)) => {
                params.insert(fold(k), x);
            }
            _ => b.error(DiagCode::BadValue, format!("Bad value `{tok}`"), span),
        }
    }
    let name = fold(name);
    b.c.digital
        .models
        .insert(name.clone(), DigitalModel { name, params });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bus_expansion() {
        assert_eq!(
            expand_bus("q[3:0]").unwrap(),
            vec!["q[3]", "q[2]", "q[1]", "q[0]"]
        );
        assert_eq!(expand_bus("q[0:1]").unwrap(), vec!["q[0]", "q[1]"]);
        assert_eq!(expand_bus("q[5]").unwrap(), vec!["q[5]"]);
        assert_eq!(expand_bus("clk").unwrap(), vec!["clk"]);
        assert!(expand_bus("q[a]").is_none());
        assert!(expand_bus("[1]").is_none());
    }

    #[test]
    fn semicolon_separated_list_warns() {
        let w = semicolon_list("ur rom d[3:0] a[1:0] data=1", "2;3;4").unwrap();
        assert!(w.contains("list ends at `1`"), "{w}");
        assert!(semicolon_list("ur rom d a DATA=0x1f,2", "3").is_some());
        assert!(semicolon_list("ur rom d a data=1,2 ", "a comment").is_none());
        assert!(semicolon_list("ur rom d a data=1,2", " the table").is_none());
        assert!(semicolon_list("u1 buf y a", "2").is_none());
        // scalar parameters are no lists
        assert!(semicolon_list("u1 clock y period=1u", "0.5").is_none());
        assert!(semicolon_list("uc clock clk period=1u", "50% duty").is_none());
        // a later parameter ends the list
        assert!(semicolon_list("ur rom d a data=1,2 tpd=1n", "3").is_none());
    }

    #[test]
    fn semicolon_list_in_a_block() {
        let n = crate::parse_str(
            "* t\n.digital\nur rom d[3:0] a[1:0] data=1;2;3;4\n.enddigital\n.tran 1u\n",
            "t.cir",
        );
        let e = crate::elaborate(&n, &crate::ElabOptions::default()).unwrap();
        let w: Vec<_> = e
            .diagnostics
            .iter()
            .filter(|d| d.message.contains("starts a comment"))
            .collect();
        assert_eq!(w.len(), 1, "{:?}", e.diagnostics);
        assert_eq!(w[0].severity, crate::diag::Severity::Warning);
    }

    #[test]
    fn semicolon_list_on_a_continuation_line() {
        let warns = |src: &str| {
            let n = crate::parse_str(src, "t.cir");
            let e = crate::elaborate(&n, &crate::ElabOptions::default()).unwrap();
            e.diagnostics
                .iter()
                .filter(|d| d.message.contains("starts a comment"))
                .count()
        };
        assert_eq!(
            warns("* t\n.digital\nur2 rom e[3:0] f data=3,\n+ 4;5\n.enddigital\n.tran 1u\n"),
            1
        );
        assert_eq!(
            warns("* t\n.digital\nur2 rom e[3:0] f data=3;4\n+ tpd=1n\n.enddigital\n.tran 1u\n"),
            1
        );
        assert_eq!(
            warns("* t\n.digital\nuc clock clk period=1u;50% duty\n.enddigital\n.tran 1u\n"),
            0
        );
    }

    #[test]
    fn tokenizer() {
        assert_eq!(
            tokens("u1 and y a b tpd = {2*t} op= lt k =3"),
            vec!["u1", "and", "y", "a", "b", "tpd={2*t}", "op=lt", "k=3"]
        );
        assert_eq!(tokens(r#"r rom d a data="1 2""#)[4], r#"data="1 2""#);
    }
}
