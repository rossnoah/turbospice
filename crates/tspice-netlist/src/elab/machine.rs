//! `.machine` blocks (dot-commands.md §6.2) -> one `ElementKind::Machine`
//! element per block.
//!
//! Element layout (the simulator's `devices::machine` reads it):
//! - `nodes`: `[pos0, neg0, pos1, neg1, ...]`, one pair per `.output`;
//! - `exprs`: `out<j>` (output value, may use the name `state`) and
//!   `rule<i>` (rule condition);
//! - `params`: `nstate`, `state<k>` (state values, the first is the initial
//!   state), `nrule`, `rule<i>from` (state index, -1 for `*`), `rule<i>to`,
//!   `nout`, and `tripdt` when given on the `.machine` line.

use std::collections::BTreeMap;

use tspice_expr::{Expr, Profile, Value, fold};

use crate::ast::*;
use crate::circuit::{Element, ElementKind};
use crate::diag::DiagCode;
use crate::source::Span;

use super::build::{Builder, Inst};

/// Elaborate every top-level `.machine` block.
pub(crate) fn machines<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, stmts: &[&Stmt]) {
    let mut k = 0;
    for s in stmts {
        if let StmtKind::Machine(lines) = &s.kind {
            k += 1;
            if let Some((e, disp)) = machine(b, inst, &s.text, lines, s.span, k) {
                b.push(e, disp, s.span);
            }
        }
    }
}

/// Elaborate the `k`-th `.machine` block of a subcircuit body for one
/// instance.
pub(crate) fn subckt_machine<'s>(b: &mut Builder<'s>, inst: &Inst<'s, '_>, s: &Stmt, k: usize) {
    if let StmtKind::Machine(lines) = &s.kind
        && let Some((e, disp)) = machine(b, inst, &s.text, lines, s.span, k)
    {
        b.push(e, disp, s.span);
    }
}

/// The first whitespace-separated word of `t` and the rest after it.
fn word(t: &str) -> (&str, &str) {
    let t = t.trim_start();
    let end = t.find(char::is_whitespace).unwrap_or(t.len());
    (&t[..end], &t[end..])
}

/// Split `(a, b) rest` into the node names and the rest of the line.
fn output_nodes(t: &str) -> Option<(Vec<String>, &str)> {
    let t = t.trim_start();
    let inner = t.strip_prefix('(')?;
    let close = inner.find(')')?;
    let nodes = inner[..close]
        .split([',', ' ', '\t'])
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    Some((nodes, &inner[close + 1..]))
}

fn machine<'s>(
    b: &mut Builder<'s>,
    inst: &Inst<'s, '_>,
    head: &str,
    lines: &[String],
    span: Span,
    k: usize,
) -> Option<(Element, String)> {
    let name = format!("machine#{k}");
    let mut params: BTreeMap<String, f64> = BTreeMap::new();
    let mut exprs: BTreeMap<String, Expr> = BTreeMap::new();
    let mut nodes = Vec::new();
    // `.mach[ine] [tripdt]`
    if let Some(t) = head.split_whitespace().nth(1) {
        match tspice_units::parse_number(t) {
            Ok(v) => {
                params.insert("tripdt".into(), v);
            }
            Err(_) => {
                b.error(DiagCode::BadValue, format!("Bad value `{t}`"), span);
                return None;
            }
        }
    }
    // states first: rules and outputs may name them
    let mut states: Vec<(String, f64)> = Vec::new();
    for l in lines {
        let t = l.trim();
        let mut it = t.split_whitespace();
        if it.next().map(fold).as_deref() != Some(".state") {
            continue;
        }
        let (Some(n), Some(v)) = (it.next(), it.next()) else {
            b.error(DiagCode::Syntax, ".state: expected <name> <value>", span);
            return None;
        };
        let val = match tspice_units::parse_number(v) {
            Ok(x) => x,
            Err(_) => {
                let src = v.trim_start_matches('{').trim_end_matches('}');
                let Ok(e) = tspice_expr::parse(src, Profile::PARAM) else {
                    b.error(DiagCode::BadValue, format!("Bad value `{v}`"), span);
                    return None;
                };
                match inst.frame.eval_expr(&e, Profile::PARAM, span) {
                    Ok(Value::Num(x)) => x,
                    _ => return None,
                }
            }
        };
        states.push((fold(n), val));
    }
    let state_of = |n: &str| states.iter().position(|(s, _)| *s == fold(n));
    let expr = |b: &mut Builder<'s>, src: &str| -> Option<Expr> {
        let e = match tspice_expr::parse(src.trim(), Profile::BEHAVIORAL) {
            Ok(e) => e,
            Err(err) => {
                b.error(
                    DiagCode::Syntax,
                    format!("syntax error in expression: {}", err.message),
                    span,
                );
                return None;
            }
        };
        let e = e.substitute(&mut |n| {
            states
                .iter()
                .find(|(s, _)| s == n)
                .map(|(_, v)| Expr::Num(*v))
        });
        b.behavioral(inst, &e, span, &["state"])
    };
    let (mut nrule, mut nout) = (0usize, 0usize);
    // rules: the wildcard ones are checked first, then the rest, each group
    // in netlist order
    let mut rules: Vec<(bool, &str)> = Vec::new();
    for l in lines {
        let t = l.trim();
        let Some(word) = t.split_whitespace().next() else {
            continue;
        };
        match fold(word).as_str() {
            ".state" => {}
            ".rule" => rules.push((t[word.len()..].trim_start().starts_with('*'), t)),
            ".output" => {
                let rest = &t[word.len()..];
                let Some((ns, src)) = output_nodes(rest) else {
                    b.error(
                        DiagCode::Syntax,
                        ".output: expected (<node>[, <node>]) <expression>",
                        span,
                    );
                    return None;
                };
                if ns.is_empty() || ns.len() > 2 {
                    b.error(
                        DiagCode::NodeCount,
                        ".output: expected one or two nodes",
                        span,
                    );
                    return None;
                }
                let x = expr(b, src)?;
                let p = b.flat_node(inst, &ns[0]);
                let n = ns.get(1).map_or("0".to_string(), |n| b.flat_node(inst, n));
                nodes.push(b.node_id(&p));
                nodes.push(b.node_id(&n));
                exprs.insert(format!("out{nout}"), x);
                nout += 1;
            }
            w if w.starts_with('*') || w.starts_with(';') => {}
            _ => {
                b.error(
                    DiagCode::Syntax,
                    format!("Unexpected statement in .machine block: `{t}`"),
                    span,
                );
                return None;
            }
        }
    }
    rules.sort_by_key(|(wild, _)| !*wild);
    for (_, t) in rules {
        let (_, rest) = word(t);
        let (from, rest) = word(rest);
        let (to, cond) = word(rest);
        if from.is_empty() || to.is_empty() || cond.trim().is_empty() {
            b.error(
                DiagCode::Syntax,
                ".rule: expected <old> <new> <condition>",
                span,
            );
            return None;
        }
        let from_i = if from == "*" {
            -1.0
        } else {
            match state_of(from) {
                Some(i) => i as f64,
                None => {
                    b.error(DiagCode::Other, format!("Unknown state `{from}`"), span);
                    return None;
                }
            }
        };
        let Some(to_i) = state_of(to) else {
            b.error(DiagCode::Other, format!("Unknown state `{to}`"), span);
            return None;
        };
        let x = expr(b, cond)?;
        params.insert(format!("rule{nrule}from"), from_i);
        params.insert(format!("rule{nrule}to"), to_i as f64);
        exprs.insert(format!("rule{nrule}"), x);
        nrule += 1;
    }
    params.insert("nstate".into(), states.len() as f64);
    for (i, (_, v)) in states.iter().enumerate() {
        params.insert(format!("state{i}"), *v);
    }
    params.insert("nrule".into(), nrule as f64);
    params.insert("nout".into(), nout as f64);
    let e = Element {
        name: inst.flat(&name),
        kind: ElementKind::Machine,
        nodes,
        model: None,
        params,
        exprs,
        flags: Vec::new(),
        source: None,
        ac: None,
        control: None,
        extra: Vec::new(),
    };
    Some((e, name))
}

#[cfg(test)]
mod tests {
    use super::output_nodes;

    #[test]
    fn output_node_lists() {
        let (n, rest) = output_nodes(" (p, q) V(in)*1m").unwrap();
        assert_eq!(n, vec!["p", "q"]);
        assert_eq!(rest.trim(), "V(in)*1m");
        let (n, _) = output_nodes("(o) 1m").unwrap();
        assert_eq!(n, vec!["o"]);
        assert!(output_nodes("o 1m").is_none());
    }
}
