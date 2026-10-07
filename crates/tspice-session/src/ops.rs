//! Typed, serializable edit operations on documents.
//!
//! Every operation is applied through [`crate::Session::apply`], which records
//! it in the operation log, makes it undoable and emits a change event.
//! Schematic coordinates are LTspice's: integers, y grows downward, the grid
//! is 16 units.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tspice_schematic::asc::{AscItem, Attr, Flag, Wire};
use tspice_schematic::common::{Justification, Text};
use tspice_schematic::library::SymbolLibrary;
use tspice_schematic::{Orientation, Point, Schematic, SymbolInstance};

/// A point on the schematic sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Pt {
    pub x: i32,
    pub y: i32,
}

impl From<Pt> for Point {
    fn from(p: Pt) -> Point {
        Point::new(p.x, p.y)
    }
}

impl From<Point> for Pt {
    fn from(p: Point) -> Pt {
        Pt { x: p.x, y: p.y }
    }
}

/// What an operation acts on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Target {
    /// A placed symbol, by instance name (`R1`, `U3`).
    Instance { name: String },
    /// A wire, by its two endpoints (in either order).
    Wire { a: Pt, b: Pt },
    /// A net label or ground flag at a point (optionally with a given name).
    Flag {
        at: Pt,
        #[serde(default)]
        name: Option<String>,
    },
    /// The n-th `TEXT` item (0-based, file order; directives and comments).
    Text { index: usize },
    /// The `TEXT` directive or comment whose text contains this substring.
    TextMatching { contains: String },
    /// Raw item index in file order (as reported by the item listing).
    Item { index: usize },
}

/// An edit. Schematic operations apply to `.asc` documents; `replace_text`
/// and `set_text` work on any document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Operation {
    /// Place a symbol. `symbol` is a library name (`res`, `cap`, `voltage`,
    /// `OpAmps\\opamp2`). `InstName` is assigned automatically unless given in
    /// `attrs`.
    PlaceSymbol {
        symbol: String,
        at: Pt,
        #[serde(default)]
        orientation: Option<String>,
        /// Attributes such as `Value`, `Value2`, `SpiceLine`, `InstName`.
        #[serde(default)]
        attrs: BTreeMap<String, String>,
    },
    /// Draw a wire (split into horizontal/vertical segments if needed).
    AddWire { a: Pt, b: Pt },
    /// Place a net label (`name`) or ground (`name` = `0`).
    AddFlag { at: Pt, name: String },
    /// Add text: a SPICE directive (`directive: true`, e.g. `.tran 1m`) or a comment.
    AddText {
        at: Pt,
        text: String,
        #[serde(default = "yes")]
        directive: bool,
    },
    /// Replace the content of a text item (keeps its directive/comment kind
    /// unless `text` starts with `!` or `;`).
    EditText { target: Target, text: String },
    /// Move an item by an offset.
    Move {
        target: Target,
        dx: i32,
        dy: i32,
        /// Also move wire endpoints attached to a moved symbol's pins (drag).
        #[serde(default)]
        drag_wires: bool,
    },
    /// Rotate a symbol 90° clockwise about its origin (LTspice Ctrl+R).
    Rotate { target: Target },
    /// Mirror a symbol left-right about its origin (LTspice Ctrl+E).
    Mirror { target: Target },
    /// Set (or, with an empty value, remove) a symbol attribute.
    SetAttribute {
        target: Target,
        key: String,
        value: String,
    },
    /// Delete an item.
    Delete { target: Target },
    /// Replace text in any document (`count`: replace only the first n
    /// occurrences; default all). Fails if `find` does not occur.
    ReplaceText {
        find: String,
        replace: String,
        #[serde(default)]
        count: Option<usize>,
    },
    /// Replace the whole document content.
    SetText { text: String },
}

fn yes() -> bool {
    true
}

impl Operation {
    /// Short human-readable description for the operation log.
    pub fn describe(&self) -> String {
        match self {
            Operation::PlaceSymbol { symbol, at, .. } => {
                format!("place {symbol} at ({}, {})", at.x, at.y)
            }
            Operation::AddWire { a, b } => {
                format!("wire ({}, {})-({}, {})", a.x, a.y, b.x, b.y)
            }
            Operation::AddFlag { name, .. } => format!("label {name}"),
            Operation::AddText { text, .. } => format!("text {text}"),
            Operation::EditText { text, .. } => format!("edit text {text}"),
            Operation::Move { dx, dy, .. } => format!("move by ({dx}, {dy})"),
            Operation::Rotate { .. } => "rotate".into(),
            Operation::Mirror { .. } => "mirror".into(),
            Operation::SetAttribute { key, value, .. } => format!("set {key}={value}"),
            Operation::Delete { .. } => "delete".into(),
            Operation::ReplaceText { find, replace, .. } => {
                format!("replace {find:?} with {replace:?}")
            }
            Operation::SetText { .. } => "set content".into(),
        }
    }

    /// Whether this works on raw text rather than schematic structure.
    pub fn is_text_op(&self) -> bool {
        matches!(
            self,
            Operation::ReplaceText { .. } | Operation::SetText { .. }
        )
    }
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum OpError {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Invalid(String),
}

/// What an operation changed.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct OpEffect {
    pub description: String,
    /// Indices of items added (after the operation).
    pub added: Vec<usize>,
    /// Indices of items modified.
    pub modified: Vec<usize>,
    /// Number of items removed.
    pub removed: usize,
    /// Instance name assigned by `place_symbol`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inst_name: Option<String>,
}

/// Apply a text operation to document text.
pub fn apply_text(text: &str, op: &Operation) -> Result<(String, OpEffect), OpError> {
    let eff = OpEffect {
        description: op.describe(),
        ..Default::default()
    };
    match op {
        Operation::SetText { text } => Ok((text.clone(), eff)),
        Operation::ReplaceText {
            find,
            replace,
            count,
        } => {
            if find.is_empty() {
                return Err(OpError::Invalid("'find' must not be empty".into()));
            }
            if !text.contains(find.as_str()) {
                return Err(OpError::NotFound(format!("text not found: {find:?}")));
            }
            let out = match count {
                Some(n) => text.replacen(find.as_str(), replace, *n),
                None => text.replace(find.as_str(), replace),
            };
            Ok((out, eff))
        }
        _ => Err(OpError::Invalid(format!(
            "'{}' applies to schematics only",
            op.describe()
        ))),
    }
}

fn find_target(sch: &Schematic, t: &Target) -> Result<usize, OpError> {
    let found = match t {
        Target::Instance { name } => sch.items.iter().position(
            |i| matches!(i, AscItem::Symbol(s) if s.inst_name().eq_ignore_ascii_case(name)),
        ),
        Target::Wire { a, b } => {
            let (a, b) = (Point::from(*a), Point::from(*b));
            sch.items.iter().position(|i| {
                matches!(i, AscItem::Wire(w) if (w.a == a && w.b == b) || (w.a == b && w.b == a))
            })
        }
        Target::Flag { at, name } => {
            let p = Point::from(*at);
            sch.items.iter().position(|i| {
                matches!(i, AscItem::Flag(f) if f.pos == p && name.as_ref().is_none_or(|n| *n == f.name))
            })
        }
        Target::Text { index } => sch
            .items
            .iter()
            .enumerate()
            .filter(|(_, i)| matches!(i, AscItem::Text(_)))
            .nth(*index)
            .map(|(k, _)| k),
        Target::TextMatching { contains } => sch
            .items
            .iter()
            .position(|i| matches!(i, AscItem::Text(t) if t.text.contains(contains.as_str()))),
        Target::Item { index } => (*index < sch.items.len()).then_some(*index),
    };
    found.ok_or_else(|| OpError::NotFound(format!("no such item: {t:?}")))
}

/// Next free instance name for a prefix (`R` → `R3` if R1, R2 exist).
pub fn next_inst_name(sch: &Schematic, prefix: &str) -> String {
    let mut used = std::collections::HashSet::new();
    for s in sch.symbols() {
        let n = s.inst_name();
        if n.len() > prefix.len()
            && n[..prefix.len()].eq_ignore_ascii_case(prefix)
            && let Ok(k) = n[prefix.len()..].parse::<u32>()
        {
            used.insert(k);
        }
    }
    let mut k = 1;
    while used.contains(&k) {
        k += 1;
    }
    format!("{prefix}{k}")
}

fn shift(p: &mut Point, dx: i32, dy: i32) {
    p.x += dx;
    p.y += dy;
}

/// Apply a schematic operation. `library`/`dir` resolve symbols (for
/// instance-name prefixes and pin positions).
pub fn apply_schematic(
    sch: &mut Schematic,
    op: &Operation,
    library: &SymbolLibrary,
    dir: Option<&std::path::Path>,
) -> Result<OpEffect, OpError> {
    let mut eff = OpEffect {
        description: op.describe(),
        ..Default::default()
    };
    match op {
        Operation::SetText { .. } | Operation::ReplaceText { .. } => {
            let (text, e) = apply_text(&sch.to_text(), op)?;
            *sch = Schematic::parse_str(&text);
            return Ok(e);
        }
        Operation::PlaceSymbol {
            symbol,
            at,
            orientation,
            attrs,
        } => {
            let o = match orientation.as_deref() {
                None | Some("") => Orientation::R0,
                Some(s) => Orientation::parse(s).ok_or_else(|| {
                    OpError::Invalid(format!("bad orientation {s:?} (R0..R270, M0..M270)"))
                })?,
            };
            let resolved = library.resolve(symbol, dir);
            let Some(resolved) = resolved else {
                return Err(OpError::NotFound(format!(
                    "symbol {symbol:?} not found in the symbol library"
                )));
            };
            let mut inst = SymbolInstance::new(symbol.clone(), (*at).into(), o);
            let given = attrs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("InstName"))
                .map(|(_, v)| v.clone());
            let name = match given {
                Some(n) => {
                    if sch
                        .symbols()
                        .any(|s| s.inst_name().eq_ignore_ascii_case(&n))
                    {
                        return Err(OpError::Invalid(format!(
                            "instance name {n} is already used"
                        )));
                    }
                    n
                }
                None => {
                    let prefix = resolved.symbol.attr("Prefix").unwrap_or("X").to_string();
                    next_inst_name(sch, &prefix)
                }
            };
            inst.attrs.push(Attr::new("InstName", name.clone()));
            for (k, v) in attrs {
                if !k.eq_ignore_ascii_case("InstName") {
                    inst.attrs.push(Attr::new(k.clone(), v.clone()));
                }
            }
            sch.items.push(AscItem::Symbol(inst));
            eff.added.push(sch.items.len() - 1);
            eff.inst_name = Some(name);
        }
        Operation::AddWire { a, b } => {
            let (a, b) = (Point::from(*a), Point::from(*b));
            if a == b {
                return Err(OpError::Invalid("zero-length wire".into()));
            }
            if a.x != b.x && a.y != b.y {
                // L-shaped: horizontal first, then vertical (LTspice's default).
                let corner = Point::new(b.x, a.y);
                sch.items.push(AscItem::Wire(Wire::new(a, corner)));
                eff.added.push(sch.items.len() - 1);
                sch.items.push(AscItem::Wire(Wire::new(corner, b)));
            } else {
                sch.items.push(AscItem::Wire(Wire::new(a, b)));
            }
            eff.added.push(sch.items.len() - 1);
        }
        Operation::AddFlag { at, name } => {
            if name.trim().is_empty() || name.contains(char::is_whitespace) {
                return Err(OpError::Invalid(format!("bad net name {name:?}")));
            }
            sch.items
                .push(AscItem::Flag(Flag::new((*at).into(), name.clone())));
            eff.added.push(sch.items.len() - 1);
        }
        Operation::AddText {
            at,
            text,
            directive,
        } => {
            let body = text.replace("\r\n", "\n").replace('\n', "\\n");
            let t = if body.starts_with('!') || body.starts_with(';') {
                body
            } else if *directive {
                format!("!{body}")
            } else {
                format!(";{body}")
            };
            sch.items.push(AscItem::Text(Text {
                pos: (*at).into(),
                just: Justification::Left,
                size: 2,
                text: t,
                raw: tspice_schematic::text::Raw::none(),
            }));
            eff.added.push(sch.items.len() - 1);
        }
        Operation::EditText { target, text } => {
            let i = find_target(sch, target)?;
            let AscItem::Text(t) = &mut sch.items[i] else {
                return Err(OpError::Invalid("target is not a text item".into()));
            };
            let body = text.replace("\r\n", "\n").replace('\n', "\\n");
            t.text = if body.starts_with('!') || body.starts_with(';') {
                body
            } else {
                let prefix = match t.text.chars().next() {
                    Some(c @ ('!' | ';')) => c.to_string(),
                    _ => String::new(),
                };
                format!("{prefix}{body}")
            };
            eff.modified.push(i);
        }
        Operation::Move {
            target,
            dx,
            dy,
            drag_wires,
        } => {
            let i = find_target(sch, target)?;
            let mut pins: Vec<Point> = Vec::new();
            if *drag_wires
                && let AscItem::Symbol(s) = &sch.items[i]
                && let Some(r) = library.resolve(&s.name, dir)
            {
                pins = tspice_schematic::connectivity::pin_points(s, &r.symbol);
            }
            match &mut sch.items[i] {
                AscItem::Symbol(s) => shift(&mut s.pos, *dx, *dy),
                AscItem::Wire(w) => {
                    shift(&mut w.a, *dx, *dy);
                    shift(&mut w.b, *dx, *dy);
                }
                AscItem::Flag(f) => shift(&mut f.pos, *dx, *dy),
                AscItem::DataFlag(f) => shift(&mut f.pos, *dx, *dy),
                AscItem::BusTap(w) => {
                    shift(&mut w.a, *dx, *dy);
                    shift(&mut w.b, *dx, *dy);
                }
                AscItem::Text(t) => shift(&mut t.pos, *dx, *dy),
                AscItem::Shape(_) | AscItem::Unknown(_) => {
                    return Err(OpError::Invalid("this item cannot be moved".into()));
                }
            }
            eff.modified.push(i);
            if !pins.is_empty() {
                for (k, it) in sch.items.iter_mut().enumerate() {
                    if let AscItem::Wire(w) = it {
                        let mut hit = false;
                        if pins.contains(&w.a) {
                            shift(&mut w.a, *dx, *dy);
                            hit = true;
                        }
                        if pins.contains(&w.b) {
                            shift(&mut w.b, *dx, *dy);
                            hit = true;
                        }
                        if hit {
                            eff.modified.push(k);
                        }
                    }
                }
            }
        }
        Operation::Rotate { target } | Operation::Mirror { target } => {
            let i = find_target(sch, target)?;
            let AscItem::Symbol(s) = &mut sch.items[i] else {
                return Err(OpError::Invalid(
                    "only symbols can be rotated or mirrored".into(),
                ));
            };
            s.orientation = if matches!(op, Operation::Rotate { .. }) {
                s.orientation.rotated_cw()
            } else {
                s.orientation.mirrored()
            };
            eff.modified.push(i);
        }
        Operation::SetAttribute { target, key, value } => {
            let i = find_target(sch, target)?;
            let AscItem::Symbol(s) = &mut sch.items[i] else {
                return Err(OpError::Invalid("attributes belong to symbols".into()));
            };
            if key.eq_ignore_ascii_case("InstName") && value.is_empty() {
                return Err(OpError::Invalid("InstName cannot be empty".into()));
            }
            if value.is_empty() {
                s.attrs.retain(|a| !a.key.eq_ignore_ascii_case(key));
            } else {
                s.set_attr(key, value.clone());
            }
            eff.modified.push(i);
        }
        Operation::Delete { target } => {
            let i = find_target(sch, target)?;
            sch.items.remove(i);
            eff.removed = 1;
        }
    }
    Ok(eff)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SessionConfig;

    #[test]
    fn build_rc_schematic() {
        let lib = SessionConfig::builtin_only().symbol_library();
        let mut sch = Schematic::default();
        let ops = vec![
            Operation::PlaceSymbol {
                symbol: "voltage".into(),
                at: Pt { x: 0, y: 0 },
                orientation: None,
                attrs: [("Value".to_string(), "PULSE(0 1 0 1u 1u 1m 2m)".to_string())].into(),
            },
            Operation::PlaceSymbol {
                symbol: "res".into(),
                at: Pt { x: 96, y: -16 },
                orientation: Some("R90".into()),
                attrs: [("Value".to_string(), "1k".to_string())].into(),
            },
            Operation::AddWire {
                a: Pt { x: 0, y: 16 },
                b: Pt { x: 16, y: 0 },
            },
            Operation::AddFlag {
                at: Pt { x: 0, y: 96 },
                name: "0".into(),
            },
            Operation::AddText {
                at: Pt { x: 0, y: 200 },
                text: ".tran 1m".into(),
                directive: true,
            },
        ];
        let mut names = Vec::new();
        for op in &ops {
            let e = apply_schematic(&mut sch, op, &lib, None).unwrap();
            names.extend(e.inst_name);
        }
        assert_eq!(names, vec!["V1", "R1"]);
        // L-shaped wire became two segments
        assert_eq!(sch.wires().count(), 2);
        let r = Target::Instance { name: "r1".into() };
        apply_schematic(
            &mut sch,
            &Operation::Rotate { target: r.clone() },
            &lib,
            None,
        )
        .unwrap();
        assert_eq!(sch.symbols().nth(1).unwrap().orientation, Orientation::R180);
        apply_schematic(
            &mut sch,
            &Operation::SetAttribute {
                target: r.clone(),
                key: "Value".into(),
                value: "2k".into(),
            },
            &lib,
            None,
        )
        .unwrap();
        assert_eq!(sch.symbols().nth(1).unwrap().attr("Value"), Some("2k"));
        apply_schematic(
            &mut sch,
            &Operation::EditText {
                target: Target::Text { index: 0 },
                text: ".tran 2m".into(),
            },
            &lib,
            None,
        )
        .unwrap();
        assert_eq!(sch.directives().next().unwrap().text, "!.tran 2m");
        let text = sch.to_text();
        assert!(text.contains("SYMBOL res 96 -16 R180"), "{text}");
        assert!(text.contains("SYMATTR Value 2k"));
        apply_schematic(&mut sch, &Operation::Delete { target: r }, &lib, None).unwrap();
        assert_eq!(sch.symbols().count(), 1);
        assert!(
            apply_schematic(
                &mut sch,
                &Operation::PlaceSymbol {
                    symbol: "no_such_symbol".into(),
                    at: Pt { x: 0, y: 0 },
                    orientation: None,
                    attrs: Default::default()
                },
                &lib,
                None
            )
            .is_err()
        );
    }

    #[test]
    fn text_ops() {
        let (t, _) = apply_text(
            "a b a",
            &Operation::ReplaceText {
                find: "a".into(),
                replace: "c".into(),
                count: Some(1),
            },
        )
        .unwrap();
        assert_eq!(t, "c b a");
        assert!(
            apply_text(
                "x",
                &Operation::ReplaceText {
                    find: "zz".into(),
                    replace: "".into(),
                    count: None
                }
            )
            .is_err()
        );
    }

    #[test]
    fn schema_is_generated() {
        let s = schemars::schema_for!(Operation);
        let v = serde_json::to_value(&s).unwrap();
        let txt = v.to_string();
        assert!(txt.contains("place_symbol") && txt.contains("replace_text"));
        let op: Operation = serde_json::from_value(serde_json::json!({
            "op": "move", "target": {"kind": "instance", "name": "R1"}, "dx": 16, "dy": 0
        }))
        .unwrap();
        assert!(matches!(op, Operation::Move { dx: 16, .. }));
    }
}
