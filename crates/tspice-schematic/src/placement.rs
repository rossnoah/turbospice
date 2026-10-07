//! Where things land on the sheet: placed symbol graphics, pins, attribute
//! windows and bounding boxes.
//!
//! Window coordinates (symbol defaults and instance `WINDOW` overrides) are in
//! the symbol's local frame. They move with the instance transform, and the
//! justification turns with the symbol, so a `VBottom` window on a resistor
//! placed `R90` reads horizontally above the body (see
//! [`Justification::transformed`]).

use serde::{Deserialize, Serialize};

use crate::asc::{AscItem, Schematic, SymbolInstance};
use crate::asy::Symbol;
use crate::common::{Justification, Shape, window_attr_name};
use crate::geom::{BBox, Point, Transform};

/// An attribute shown next to a placed symbol.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlacedText {
    /// Window id (`0` InstName, `3` Value, …).
    pub id: i32,
    /// Attribute name, if the id is known.
    pub attr: Option<String>,
    /// The text to draw (the attribute's effective value).
    pub text: String,
    /// Anchor point on the sheet.
    pub pos: Point,
    /// Justification on the sheet (after the instance orientation).
    pub just: Justification,
    pub size: i32,
    /// Whether the window came from an instance `WINDOW` override.
    pub overridden: bool,
}

/// A symbol's graphics and pins mapped onto the sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlacedSymbol {
    pub shapes: Vec<Shape>,
    pub pins: Vec<(String, Point)>,
    pub texts: Vec<PlacedText>,
    pub bbox: BBox,
}

fn transform_shape(t: &Transform, s: &Shape) -> Shape {
    let mut out = s.clone();
    out.p1 = t.apply(s.p1);
    out.p2 = t.apply(s.p2);
    if let Some((a, b)) = s.arc {
        // Mirroring reverses the sweep direction; swap the ends so the arc
        // still runs counter-clockwise from start to end.
        let (a, b) = (t.apply(a), t.apply(b));
        out.arc = Some(if t.orientation.is_mirrored() {
            (b, a)
        } else {
            (a, b)
        });
    }
    out.raw = Default::default();
    out
}

/// The effective value of an attribute (instance overrides symbol).
pub fn effective_attr<'a>(inst: &'a SymbolInstance, sym: &'a Symbol, key: &str) -> Option<&'a str> {
    inst.attr(key).or_else(|| sym.attr(key))
}

/// Attribute windows of a placed symbol: the symbol's defaults with the
/// instance's `WINDOW` overrides applied. Hidden windows (`Invisible`, or size
/// 0 in an instance override) and empty values are left out.
pub fn placed_texts(inst: &SymbolInstance, sym: &Symbol) -> Vec<PlacedText> {
    let t = inst.transform();
    let mut ids: Vec<i32> = sym.windows().map(|w| w.id).collect();
    for w in &inst.windows {
        if !ids.contains(&w.id) {
            ids.push(w.id);
        }
    }
    let mut out = Vec::new();
    for id in ids {
        let (w, overridden) = match inst.window(id) {
            Some(w) => (w, true),
            None => match sym.window(id) {
                Some(w) => (w, false),
                None => continue,
            },
        };
        if w.just == Justification::Invisible || (overridden && w.size == Some(0)) {
            continue;
        }
        let attr = window_attr_name(id);
        let text = attr
            .and_then(|a| effective_attr(inst, sym, a))
            .unwrap_or("")
            .to_string();
        if text.is_empty() {
            continue;
        }
        out.push(PlacedText {
            id,
            attr: attr.map(str::to_string),
            text,
            pos: t.apply(w.pos),
            just: w.just.transformed(inst.orientation),
            size: w.size.unwrap_or(2),
            overridden,
        });
    }
    out
}

/// Map a symbol onto the sheet for an instance.
pub fn place(inst: &SymbolInstance, sym: &Symbol) -> PlacedSymbol {
    let t = inst.transform();
    let shapes: Vec<Shape> = sym.shapes().map(|s| transform_shape(&t, s)).collect();
    let pins: Vec<(String, Point)> = sym
        .pins()
        .map(|p| (p.name().to_string(), t.apply(p.pos)))
        .collect();
    let bbox = t.apply_box(sym.bbox());
    PlacedSymbol {
        shapes,
        pins,
        texts: placed_texts(inst, sym),
        bbox,
    }
}

/// Extent of everything electrical and graphical on a sheet (text extents
/// excluded). `symbol_for(item)` resolves `SYMBOL` items.
pub fn sheet_bbox<'a>(sch: &Schematic, symbol_for: impl Fn(usize) -> Option<&'a Symbol>) -> BBox {
    let mut b = BBox::empty();
    for (i, it) in sch.items.iter().enumerate() {
        match it {
            AscItem::Wire(w) => {
                b.add(w.a);
                b.add(w.b);
            }
            AscItem::BusTap(w) => {
                b.add(w.a);
                b.add(w.b);
            }
            AscItem::Flag(f) => b.add(f.pos),
            AscItem::DataFlag(f) => b.add(f.pos),
            AscItem::Text(t) => b.add(t.pos),
            AscItem::Shape(s) => {
                b.add(s.p1);
                b.add(s.p2);
            }
            AscItem::Symbol(s) => match symbol_for(i) {
                Some(sym) => b.union(&s.transform().apply_box(sym.bbox())),
                None => b.add(s.pos),
            },
            AscItem::Unknown(_) => {}
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Orientation;

    const RES: &str = "Version 4\nSymbolType CELL\nLINE Normal 16 24 16 88\nWINDOW 0 36 40 Left 2\nWINDOW 3 36 76 Left 2\nSYMATTR Value R\nSYMATTR Prefix R\nPIN 16 16 NONE 0\nPINATTR PinName A\nPINATTR SpiceOrder 1\nPIN 16 96 NONE 0\nPINATTR PinName B\nPINATTR SpiceOrder 2\n";

    #[test]
    fn rotated_resistor_windows() {
        let sym = Symbol::parse_str(RES);
        let sch = Schematic::parse(
            b"Version 4\nSHEET 1 880 680\nSYMBOL res 448 240 R90\nWINDOW 0 0 56 VBottom 2\nWINDOW 3 32 56 VTop 2\nWINDOW 39 0 0 Left 0\nSYMATTR InstName R1\nSYMATTR Value 11k\nSYMATTR SpiceLine x\n",
        );
        let inst = sch.symbols().next().unwrap();
        let p = place(inst, &sym);
        assert_eq!(
            p.pins,
            vec![
                ("A".into(), Point::new(432, 256)),
                ("B".into(), Point::new(352, 256))
            ]
        );
        let name = p.texts.iter().find(|t| t.id == 0).unwrap();
        assert_eq!(
            (name.text.as_str(), name.pos, name.just.clone()),
            ("R1", Point::new(392, 240), Justification::Bottom)
        );
        let val = p.texts.iter().find(|t| t.id == 3).unwrap();
        assert_eq!(
            (val.text.as_str(), val.pos, val.just.clone()),
            ("11k", Point::new(392, 272), Justification::Top)
        );
        // WINDOW 39 with size 0 hides SpiceLine.
        assert!(p.texts.iter().all(|t| t.id != 39));
        assert_eq!(
            p.bbox,
            BBox::from_points(Point::new(352, 256), Point::new(432, 256))
        );
        assert_eq!(inst.orientation, Orientation::R90);
    }

    #[test]
    fn sheet_extent() {
        let sym = Symbol::parse_str(RES);
        let sch = Schematic::parse(b"Version 4\nSHEET 1 1 1\nWIRE -10 0 10 0\nSYMBOL res 0 0 M0\n");
        let b = sheet_bbox(&sch, |_| Some(&sym));
        assert_eq!(b, BBox::from_points(Point::new(-16, 0), Point::new(10, 96)));
    }
}
