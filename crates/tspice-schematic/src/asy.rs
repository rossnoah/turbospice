//! LTspice symbol files (`.asy`).
//!
//! Same preservation model as [`crate::asc`]: unknown or malformed lines are
//! kept verbatim, and unchanged documents are written back byte-for-byte.

use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::asc::{Attr, Original};
use crate::common::{
    Diagnostic, PinJustification, Shape, ShapeKind, Text, UnknownLine, Window, decode_attr_value,
    int, ints,
};
use crate::geom::{BBox, Point};
use crate::text::{
    self, Raw, RawCollector, SourceInfo, Writer, rest_after, split_lines_raw, tokens,
};

/// `SymbolType CELL|BLOCK` (case-insensitive in practice).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SymbolType {
    Cell,
    Block,
    Other(String),
}

impl SymbolType {
    pub fn parse(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "CELL" => SymbolType::Cell,
            "BLOCK" => SymbolType::Block,
            _ => SymbolType::Other(s.to_string()),
        }
    }
    pub fn as_str(&self) -> &str {
        match self {
            SymbolType::Cell => "CELL",
            SymbolType::Block => "BLOCK",
            SymbolType::Other(s) => s,
        }
    }
}

/// `PINATTR <key> <value>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinAttr {
    pub key: String,
    pub value: String,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

impl PinAttr {
    pub fn to_line(&self) -> String {
        format!("PINATTR {} {}", self.key, self.value)
    }
}

/// `PIN x y <just> <offset>` plus its `PINATTR` lines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    pub pos: Point,
    pub just: PinJustification,
    /// Distance of the pin-name label from the pin.
    pub offset: i32,
    #[serde(default)]
    pub attrs: Vec<PinAttr>,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

impl Pin {
    pub fn new(pos: Point, just: PinJustification, offset: i32, name: &str, order: i32) -> Pin {
        Pin {
            pos,
            just,
            offset,
            attrs: vec![
                PinAttr {
                    key: "PinName".into(),
                    value: name.into(),
                    raw: Raw::none(),
                },
                PinAttr {
                    key: "SpiceOrder".into(),
                    value: order.to_string(),
                    raw: Raw::none(),
                },
            ],
            raw: Raw::none(),
        }
    }

    pub fn to_line(&self) -> String {
        format!(
            "PIN {} {} {} {}",
            self.pos.x,
            self.pos.y,
            self.just.as_str(),
            self.offset
        )
    }

    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .rev()
            .find(|a| a.key.eq_ignore_ascii_case(key))
            .map(|a| a.value.as_str())
    }

    /// `PinName`.
    pub fn name(&self) -> &str {
        self.attr("PinName").unwrap_or("")
    }

    /// `SpiceOrder` (1-based netlist position).
    pub fn order(&self) -> Option<i32> {
        self.attr("SpiceOrder").and_then(|v| v.trim().parse().ok())
    }
}

/// One record of a symbol file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum AsyItem {
    Shape(Shape),
    Text(Text),
    Window(Window),
    Attr(Attr),
    Pin(Pin),
    Unknown(UnknownLine),
}

/// A parsed `.asy` symbol.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Symbol {
    pub version: Option<crate::asc::VersionLine>,
    pub symbol_type: Option<SymbolTypeLine>,
    pub items: Vec<AsyItem>,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub trailing: Raw,
    #[serde(default)]
    pub source: SourceInfo,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagnostics: Vec<Diagnostic>,
    #[serde(skip)]
    pub(crate) original: Original,
}

/// `SymbolType <t>` with its original text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SymbolTypeLine {
    pub value: SymbolType,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

impl Default for Symbol {
    fn default() -> Self {
        Symbol {
            version: Some(crate::asc::VersionLine {
                value: "4".into(),
                raw: Raw::none(),
            }),
            symbol_type: Some(SymbolTypeLine {
                value: SymbolType::Cell,
                raw: Raw::none(),
            }),
            items: Vec::new(),
            trailing: Raw::none(),
            source: SourceInfo::crlf(),
            diagnostics: Vec::new(),
            original: Original::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Line {
    Version(String),
    SymbolType(SymbolType),
    Shape(Shape),
    Text(Text),
    Window(Window),
    Attr(Attr),
    Pin(Pin),
    PinAttr(PinAttr),
}

fn parse_line(line: &str) -> Result<Line, String> {
    let tok = tokens(line);
    let Some(&kw) = tok.first() else {
        return Err("blank line".into());
    };
    let n = tok.len();
    Ok(match kw {
        "Version" if n == 2 => Line::Version(tok[1].to_string()),
        "SymbolType" if n == 2 => Line::SymbolType(SymbolType::parse(tok[1])),
        "WINDOW" => Line::Window(Window::parse(&tok)?),
        "TEXT" => Line::Text(Text::parse(line, &tok)?),
        "SYMATTR" => {
            if n < 2 {
                return Err("SYMATTR: missing key".into());
            }
            Line::Attr(Attr::new(
                tok[1],
                decode_attr_value(rest_after(line, 2).unwrap_or("")),
            ))
        }
        "PIN" => {
            if n != 5 {
                return Err("PIN: expected 5 fields".into());
            }
            let v = ints(&tok[1..3])?;
            Line::Pin(Pin {
                pos: Point::new(v[0], v[1]),
                just: PinJustification::parse(tok[3]),
                offset: int(tok[4])?,
                attrs: Vec::new(),
                raw: Raw::none(),
            })
        }
        "PINATTR" => {
            if n < 3 {
                return Err("PINATTR: expected key and value".into());
            }
            Line::PinAttr(PinAttr {
                key: tok[1].to_string(),
                value: rest_after(line, 2).unwrap_or("").to_string(),
                raw: Raw::none(),
            })
        }
        _ if ShapeKind::from_keyword(kw).is_some() => Line::Shape(Shape::parse(&tok)?),
        _ => return Err(format!("unknown or malformed record {kw:?}")),
    })
}

fn unchanged(raw: &Raw, expected: &Line) -> bool {
    match raw.line() {
        Some(l) => parse_line(l).as_ref() == Ok(expected),
        None => false,
    }
}

impl Symbol {
    pub fn parse(bytes: &[u8]) -> Symbol {
        let (text, source) = text::decode(bytes);
        let mut s = Symbol::parse_str(&text);
        s.source = source;
        s.original = Original(Some(Arc::from(bytes)));
        s
    }

    pub fn read(path: impl AsRef<Path>) -> std::io::Result<Symbol> {
        Ok(Symbol::parse(&std::fs::read(path)?))
    }

    pub fn parse_str(text: &str) -> Symbol {
        let mut s = Symbol {
            version: None,
            symbol_type: None,
            items: Vec::new(),
            trailing: Raw::none(),
            source: SourceInfo::crlf(),
            diagnostics: Vec::new(),
            original: Original::default(),
        };
        let mut rc = RawCollector::new();
        let mut cur_pin: Option<usize> = None;
        for (i, l) in split_lines_raw(text).iter().enumerate() {
            let lineno = i + 1;
            if l.content.trim().is_empty() {
                rc.blank(l);
                continue;
            }
            let parsed = parse_line(l.content);
            let raw = rc.take(l);
            match parsed {
                Ok(Line::Version(v))
                    if s.version.is_none() && s.items.is_empty() && s.symbol_type.is_none() =>
                {
                    s.version = Some(crate::asc::VersionLine { value: v, raw });
                }
                Ok(Line::SymbolType(t)) if s.symbol_type.is_none() && s.items.is_empty() => {
                    s.symbol_type = Some(SymbolTypeLine { value: t, raw });
                }
                Ok(Line::Shape(mut x)) => {
                    x.raw = raw;
                    s.items.push(AsyItem::Shape(x));
                }
                Ok(Line::Text(mut x)) => {
                    x.raw = raw;
                    s.items.push(AsyItem::Text(x));
                }
                Ok(Line::Window(mut x)) => {
                    x.raw = raw;
                    if x.size.is_none() {
                        s.diag(lineno, "WINDOW without font size");
                    }
                    s.items.push(AsyItem::Window(x));
                }
                Ok(Line::Attr(mut x)) => {
                    x.raw = raw;
                    s.items.push(AsyItem::Attr(x));
                }
                Ok(Line::Pin(mut p)) => {
                    p.raw = raw;
                    cur_pin = Some(s.items.len());
                    s.items.push(AsyItem::Pin(p));
                    continue;
                }
                Ok(Line::PinAttr(mut a)) => {
                    // PINATTR attaches to the most recent PIN.
                    let last = s.items.len();
                    match cur_pin.filter(|&k| k + 1 == last).map(|k| &mut s.items[k]) {
                        Some(AsyItem::Pin(p)) => {
                            a.raw = raw;
                            p.attrs.push(a);
                        }
                        _ => {
                            s.diag(lineno, "PINATTR not directly after its PIN");
                            s.unknown(l.content, raw);
                        }
                    }
                    continue;
                }
                Ok(Line::Version(_)) | Ok(Line::SymbolType(_)) => {
                    s.diag(lineno, "duplicate Version/SymbolType");
                    s.unknown(l.content, raw);
                }
                Err(e) => {
                    s.diag(lineno, &e);
                    s.unknown(l.content, raw);
                }
            }
            cur_pin = None;
        }
        s.trailing = rc.rest();
        if s.pins().any(|p| p.order().is_none()) {
            s.diag(0, "pin without SpiceOrder");
        }
        s
    }

    fn diag(&mut self, line: usize, msg: &str) {
        self.diagnostics.push(Diagnostic {
            line,
            message: msg.to_string(),
        });
    }

    fn unknown(&mut self, line: &str, raw: Raw) {
        self.items.push(AsyItem::Unknown(UnknownLine {
            line: line.to_string(),
            raw,
        }));
    }

    /// Serialize preserving original text for unchanged records.
    pub fn to_text(&self) -> String {
        self.write_text(true)
    }

    /// LTspice-style output (CRLF, canonical records).
    pub fn to_canonical_text(&self) -> String {
        self.write_text(false)
    }

    fn write_text(&self, preserve: bool) -> String {
        let nl = if preserve {
            self.source.newline
        } else {
            text::Newline::CrLf
        };
        let mut w = Writer::new(nl);
        let none = Raw::none();
        let pick = |r: &Raw| if preserve { r.clone() } else { none.clone() };
        let v = self.version.clone().unwrap_or(crate::asc::VersionLine {
            value: "4".into(),
            raw: Raw::none(),
        });
        if self.version.is_some() || !preserve {
            w.record(
                &pick(&v.raw),
                &format!("Version {}", v.value),
                preserve && unchanged(&v.raw, &Line::Version(v.value.clone())),
            );
        }
        if let Some(t) = &self.symbol_type {
            w.record(
                &pick(&t.raw),
                &format!("SymbolType {}", t.value.as_str()),
                preserve && unchanged(&t.raw, &Line::SymbolType(t.value.clone())),
            );
        } else if !preserve {
            w.record(&none, "SymbolType CELL", false);
        }
        for it in &self.items {
            match it {
                AsyItem::Shape(x) => w.record(
                    &pick(&x.raw),
                    &x.to_line(),
                    preserve && unchanged(&x.raw, &Line::Shape(x.clone())),
                ),
                AsyItem::Text(x) => w.record(
                    &pick(&x.raw),
                    &x.to_line(),
                    preserve && unchanged(&x.raw, &Line::Text(x.clone())),
                ),
                AsyItem::Window(x) => w.record(
                    &pick(&x.raw),
                    &x.to_line(),
                    preserve && unchanged(&x.raw, &Line::Window(x.clone())),
                ),
                AsyItem::Attr(x) => w.record(
                    &pick(&x.raw),
                    &x.to_line(),
                    preserve && unchanged(&x.raw, &Line::Attr(x.clone())),
                ),
                AsyItem::Pin(p) => {
                    let head = Pin {
                        attrs: Vec::new(),
                        ..p.clone()
                    };
                    w.record(
                        &pick(&p.raw),
                        &p.to_line(),
                        preserve && unchanged(&p.raw, &Line::Pin(head)),
                    );
                    for a in &p.attrs {
                        w.record(
                            &pick(&a.raw),
                            &a.to_line(),
                            preserve && unchanged(&a.raw, &Line::PinAttr(a.clone())),
                        );
                    }
                }
                AsyItem::Unknown(u) => w.record(
                    &pick(&u.raw),
                    &u.line,
                    preserve && u.raw.line() == Some(u.line.as_str()),
                ),
            }
        }
        if preserve {
            w.trailing(&self.trailing);
        }
        w.finish()
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        if let Some(orig) = &self.original.0
            && Symbol::parse(orig) == *self
        {
            return orig.to_vec();
        }
        text::encode(&self.to_text(), self.source.encoding).0
    }

    pub fn write(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        std::fs::write(path, self.to_bytes())
    }

    /// Default attribute `key` (case-insensitive; the last definition wins).
    pub fn attr(&self, key: &str) -> Option<&str> {
        self.items.iter().rev().find_map(|i| match i {
            AsyItem::Attr(a) if a.key.eq_ignore_ascii_case(key) => Some(a.value.as_str()),
            _ => None,
        })
    }

    pub fn kind(&self) -> SymbolType {
        self.symbol_type
            .as_ref()
            .map(|t| t.value.clone())
            .unwrap_or(SymbolType::Cell)
    }

    pub fn is_block(&self) -> bool {
        self.kind() == SymbolType::Block
    }

    /// Pins in file order.
    pub fn pins(&self) -> impl Iterator<Item = &Pin> {
        self.items.iter().filter_map(|i| {
            if let AsyItem::Pin(p) = i {
                Some(p)
            } else {
                None
            }
        })
    }

    /// Pins in netlist order (`SpiceOrder`; pins without one go last, in
    /// file order).
    pub fn pins_in_order(&self) -> Vec<&Pin> {
        let mut v: Vec<&Pin> = self.pins().collect();
        v.sort_by_key(|p| p.order().unwrap_or(i32::MAX));
        v
    }

    pub fn windows(&self) -> impl Iterator<Item = &Window> {
        self.items.iter().filter_map(|i| {
            if let AsyItem::Window(w) = i {
                Some(w)
            } else {
                None
            }
        })
    }

    pub fn window(&self, id: i32) -> Option<&Window> {
        self.windows().filter(|w| w.id == id).last()
    }

    pub fn shapes(&self) -> impl Iterator<Item = &Shape> {
        self.items.iter().filter_map(|i| {
            if let AsyItem::Shape(s) = i {
                Some(s)
            } else {
                None
            }
        })
    }

    pub fn texts(&self) -> impl Iterator<Item = &Text> {
        self.items.iter().filter_map(|i| {
            if let AsyItem::Text(s) = i {
                Some(s)
            } else {
                None
            }
        })
    }

    /// Bounding box of graphics and pins (text extents excluded), in
    /// symbol-local coordinates.
    pub fn bbox(&self) -> BBox {
        let mut b = BBox::empty();
        for s in self.shapes() {
            b.add(s.p1);
            b.add(s.p2);
        }
        for p in self.pins() {
            b.add(p.pos);
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RES: &str = "Version 4\r\nSymbolType CELL\r\nLINE Normal 16 88 16 96\r\nWINDOW 0 36 40 Left 2\r\nSYMATTR Value R\r\nSYMATTR Prefix R\r\nPIN 16 16 NONE 0\r\nPINATTR PinName A\r\nPINATTR SpiceOrder 1\r\nPIN 16 96 NONE 0\r\nPINATTR PinName B\r\nPINATTR SpiceOrder 2\r\n";

    #[test]
    fn parse_symbol() {
        let s = Symbol::parse(RES.as_bytes());
        assert!(s.diagnostics.is_empty(), "{:?}", s.diagnostics);
        assert_eq!(s.to_text(), RES);
        assert_eq!(s.attr("prefix"), Some("R"));
        let pins = s.pins_in_order();
        assert_eq!(pins[1].name(), "B");
        assert_eq!(pins[1].pos, Point::new(16, 96));
        assert_eq!(
            s.bbox(),
            BBox::from_points(Point::new(16, 16), Point::new(16, 96))
        );
        assert_eq!(s.to_canonical_text(), RES);
    }

    #[test]
    fn odd_files_survive() {
        let src = "Version 4\nSymbolType Block\n\nVersion 4\nWINDOW 0 17 -44 Left \nSYMATTR SpiceLine2 \nPIN 0 0 Left 8\nPINATTR PinName PWR Vin\nPINATTR SpiceOrder 1";
        let s = Symbol::parse(src.as_bytes());
        assert!(s.is_block());
        assert_eq!(s.to_text(), src);
        assert_eq!(s.pins().next().unwrap().name(), "PWR Vin");
        assert_eq!(s.attr("SpiceLine2"), Some(""));
    }
}
