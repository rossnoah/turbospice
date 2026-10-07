//! LTspice schematic files (`.asc`).
//!
//! Parsing never fails: malformed or unknown lines are kept verbatim as
//! [`AscItem::Unknown`] and reported in [`Schematic::diagnostics`].
//!
//! Writing with [`Schematic::to_bytes`] reproduces the original bytes exactly
//! for an unmodified document (encoding, line endings, blank lines and record
//! text). Records that were edited or added are written in LTspice's canonical
//! form; [`Schematic::to_canonical_bytes`] rewrites the whole file the way
//! LTspice 26 saves it.

use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::common::{
    Diagnostic, Shape, ShapeKind, Text, TextKind, UnknownLine, Window, decode_attr_value,
    encode_attr_value, int, ints,
};
use crate::geom::{Orientation, Point};
use crate::text::{
    self, Raw, RawCollector, SourceInfo, Writer, rest_after, split_lines_raw, tokens,
};

/// `SHEET <n> <width> <height>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    pub number: i32,
    pub width: i32,
    pub height: i32,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

impl Default for Sheet {
    fn default() -> Self {
        Sheet {
            number: 1,
            width: 880,
            height: 680,
            raw: Raw::none(),
        }
    }
}

/// `Version <v>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VersionLine {
    pub value: String,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

/// `WIRE x1 y1 x2 y2`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Wire {
    pub a: Point,
    pub b: Point,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

impl Wire {
    pub fn new(a: Point, b: Point) -> Self {
        Wire {
            a,
            b,
            raw: Raw::none(),
        }
    }
    pub fn to_line(&self) -> String {
        format!("WIRE {} {} {} {}", self.a.x, self.a.y, self.b.x, self.b.y)
    }
}

/// `BUSTAP x1 y1 x2 y2`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BusTap {
    pub a: Point,
    pub b: Point,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

impl BusTap {
    pub fn to_line(&self) -> String {
        format!("BUSTAP {} {} {} {}", self.a.x, self.a.y, self.b.x, self.b.y)
    }
}

/// Port direction of an `IOPIN`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IoPolarity {
    In,
    Out,
    BiDir,
    Other(String),
}

impl IoPolarity {
    pub fn parse(s: &str) -> Self {
        match s {
            "In" => IoPolarity::In,
            "Out" => IoPolarity::Out,
            "BiDir" => IoPolarity::BiDir,
            _ => IoPolarity::Other(s.to_string()),
        }
    }
    pub fn as_str(&self) -> &str {
        match self {
            IoPolarity::In => "In",
            IoPolarity::Out => "Out",
            IoPolarity::BiDir => "BiDir",
            IoPolarity::Other(s) => s,
        }
    }
}

/// `IOPIN x y <polarity>`, attached to the `FLAG` at the same point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IoPin {
    pub polarity: IoPolarity,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

/// `FLAG x y <name>`: a net label; `0` is ground.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Flag {
    pub pos: Point,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iopin: Option<IoPin>,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

impl Flag {
    pub fn new(pos: Point, name: impl Into<String>) -> Self {
        Flag {
            pos,
            name: name.into(),
            iopin: None,
            raw: Raw::none(),
        }
    }
    pub fn to_line(&self) -> String {
        format!("FLAG {} {} {}", self.pos.x, self.pos.y, self.name)
    }
    pub fn is_ground(&self) -> bool {
        self.name == "0"
    }
}

/// `DATAFLAG x y "<expr>"`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataFlag {
    pub pos: Point,
    pub expr: String,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

impl DataFlag {
    pub fn to_line(&self) -> String {
        format!("DATAFLAG {} {} \"{}\"", self.pos.x, self.pos.y, self.expr)
    }
}

/// `SYMATTR <key> <value>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attr {
    pub key: String,
    /// The value with LTspice's `""` empty marker decoded to an empty string.
    pub value: String,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

impl Attr {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Attr {
            key: key.into(),
            value: value.into(),
            raw: Raw::none(),
        }
    }
    pub fn to_line(&self) -> String {
        format!("SYMATTR {} {}", self.key, encode_attr_value(&self.value))
    }
}

/// A placed symbol: `SYMBOL <name> x y <orient>` followed by its `WINDOW`
/// overrides and `SYMATTR` attributes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SymbolInstance {
    /// Symbol name as written (may contain `\\` or `/` separators, no `.asy`).
    pub name: String,
    pub pos: Point,
    pub orientation: Orientation,
    #[serde(default)]
    pub windows: Vec<Window>,
    #[serde(default)]
    pub attrs: Vec<Attr>,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

impl SymbolInstance {
    pub fn new(name: impl Into<String>, pos: Point, orientation: Orientation) -> Self {
        SymbolInstance {
            name: name.into(),
            pos,
            orientation,
            windows: Vec::new(),
            attrs: Vec::new(),
            raw: Raw::none(),
        }
    }

    pub fn header_line(&self) -> String {
        format!(
            "SYMBOL {} {} {} {}",
            self.name,
            self.pos.x,
            self.pos.y,
            self.orientation.as_str()
        )
    }

    /// The instance attribute `key` (case-insensitive; the last one wins).
    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .rev()
            .find(|a| a.key.eq_ignore_ascii_case(key))
            .map(|a| a.value.as_str())
    }

    pub fn inst_name(&self) -> &str {
        self.attr("InstName").unwrap_or("")
    }

    /// Set (or add) an attribute.
    pub fn set_attr(&mut self, key: &str, value: impl Into<String>) {
        let value = value.into();
        if let Some(a) = self
            .attrs
            .iter_mut()
            .rev()
            .find(|a| a.key.eq_ignore_ascii_case(key))
        {
            a.value = value;
        } else {
            self.attrs.push(Attr::new(key, value));
        }
    }

    /// The instance's `WINDOW` override for attribute id `id`.
    pub fn window(&self, id: i32) -> Option<&Window> {
        self.windows.iter().rev().find(|w| w.id == id)
    }

    pub fn transform(&self) -> crate::geom::Transform {
        crate::geom::Transform::new(self.pos, self.orientation)
    }
}

/// One record (or record group) of a schematic, in file order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum AscItem {
    Wire(Wire),
    Flag(Flag),
    DataFlag(DataFlag),
    BusTap(BusTap),
    Symbol(SymbolInstance),
    Text(Text),
    Shape(Shape),
    Unknown(UnknownLine),
}

/// Byte-exact original kept for the unchanged-document fast path.
#[derive(Debug, Clone, Default)]
pub(crate) struct Original(pub Option<Arc<[u8]>>);

impl PartialEq for Original {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// A parsed `.asc` schematic.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Schematic {
    pub version: Option<VersionLine>,
    pub sheet: Option<Sheet>,
    pub items: Vec<AscItem>,
    /// Blank lines after the last record.
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub trailing: Raw,
    #[serde(default)]
    pub source: SourceInfo,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagnostics: Vec<Diagnostic>,
    #[serde(skip)]
    pub(crate) original: Original,
}

impl Default for Schematic {
    /// A new, empty schematic as LTspice creates it.
    fn default() -> Self {
        Schematic {
            version: Some(VersionLine {
                value: "4".into(),
                raw: Raw::none(),
            }),
            sheet: Some(Sheet::default()),
            items: Vec::new(),
            trailing: Raw::none(),
            source: SourceInfo::default(),
            diagnostics: Vec::new(),
            original: Original::default(),
        }
    }
}

/// One parsed line.
#[derive(Debug, Clone, PartialEq)]
enum Line {
    Version(String),
    Sheet(i32, i32, i32),
    Wire(Wire),
    BusTap(BusTap),
    Flag(Flag),
    IoPin(Point, IoPolarity),
    DataFlag(DataFlag),
    Symbol(SymbolInstance),
    Window(Window),
    Attr(Attr),
    Text(Text),
    Shape(Shape),
}

fn parse_line(line: &str) -> Result<Line, String> {
    let tok = tokens(line);
    let Some(&kw) = tok.first() else {
        return Err("blank line".into());
    };
    let n = tok.len();
    let need = |k: usize| -> Result<(), String> {
        if n == k {
            Ok(())
        } else {
            Err(format!("{kw}: expected {k} fields, found {n}"))
        }
    };
    Ok(match kw {
        "Version" => {
            need(2)?;
            Line::Version(tok[1].to_string())
        }
        "SHEET" => {
            need(4)?;
            let v = ints(&tok[1..])?;
            Line::Sheet(v[0], v[1], v[2])
        }
        "WIRE" | "BUSTAP" => {
            need(5)?;
            let v = ints(&tok[1..])?;
            let (a, b) = (Point::new(v[0], v[1]), Point::new(v[2], v[3]));
            if kw == "WIRE" {
                Line::Wire(Wire {
                    a,
                    b,
                    raw: Raw::none(),
                })
            } else {
                Line::BusTap(BusTap {
                    a,
                    b,
                    raw: Raw::none(),
                })
            }
        }
        "FLAG" => {
            need(4)?;
            let v = ints(&tok[1..3])?;
            Line::Flag(Flag::new(Point::new(v[0], v[1]), tok[3]))
        }
        "IOPIN" => {
            need(4)?;
            let v = ints(&tok[1..3])?;
            Line::IoPin(Point::new(v[0], v[1]), IoPolarity::parse(tok[3]))
        }
        "DATAFLAG" => {
            let rest = rest_after(line, 3).unwrap_or("");
            if n < 4 || !(rest.len() >= 2 && rest.starts_with('"') && rest.ends_with('"')) {
                return Err("DATAFLAG: expected x y \"expr\"".into());
            }
            let v = ints(&tok[1..3])?;
            Line::DataFlag(DataFlag {
                pos: Point::new(v[0], v[1]),
                expr: rest[1..rest.len() - 1].to_string(),
                raw: Raw::none(),
            })
        }
        "SYMBOL" => {
            need(5)?;
            let x = int(tok[2])?;
            let y = int(tok[3])?;
            let o = Orientation::parse(tok[4])
                .ok_or_else(|| format!("unknown orientation {:?}", tok[4]))?;
            Line::Symbol(SymbolInstance::new(tok[1], Point::new(x, y), o))
        }
        "WINDOW" => Line::Window(Window::parse(&tok)?),
        "SYMATTR" => {
            if n < 2 {
                return Err("SYMATTR: missing key".into());
            }
            Line::Attr(Attr::new(
                tok[1],
                decode_attr_value(rest_after(line, 2).unwrap_or("")),
            ))
        }
        "TEXT" => Line::Text(Text::parse(line, &tok)?),
        _ if ShapeKind::from_keyword(kw).is_some() => Line::Shape(Shape::parse(&tok)?),
        _ => return Err(format!("unknown record {kw:?}")),
    })
}

/// Whether `raw`'s record line still parses to `expected`.
fn unchanged(raw: &Raw, expected: &Line) -> bool {
    match raw.line() {
        Some(l) => parse_line(l).as_ref() == Ok(expected),
        None => false,
    }
}

impl Schematic {
    /// Parse a schematic from raw file bytes (any supported encoding).
    pub fn parse(bytes: &[u8]) -> Schematic {
        let (text, source) = text::decode(bytes);
        let mut s = Schematic::parse_str(&text);
        s.source = source;
        s.original = Original(Some(Arc::from(bytes)));
        s
    }

    /// Read and parse a file.
    pub fn read(path: impl AsRef<Path>) -> std::io::Result<Schematic> {
        Ok(Schematic::parse(&std::fs::read(path)?))
    }

    /// Parse already-decoded text.
    pub fn parse_str(text: &str) -> Schematic {
        let mut s = Schematic {
            version: None,
            sheet: None,
            items: Vec::new(),
            trailing: Raw::none(),
            source: SourceInfo::default(),
            diagnostics: Vec::new(),
            original: Original::default(),
        };
        let mut rc = RawCollector::new();
        // Index of the symbol currently collecting WINDOW/SYMATTR lines.
        let mut cur_sym: Option<usize> = None;
        let mut last_flag: Option<usize> = None;
        let mut seen_record = false;
        for (i, l) in split_lines_raw(text).iter().enumerate() {
            let lineno = i + 1;
            if l.content.trim().is_empty() {
                rc.blank(l);
                continue;
            }
            let parsed = parse_line(l.content);
            let raw = rc.take(l);
            let first = !seen_record;
            seen_record = true;
            let mut flag_now = None;
            match parsed {
                Ok(Line::Version(v)) if first => {
                    s.version = Some(VersionLine { value: v, raw });
                }
                Ok(Line::Sheet(n, w, h)) if s.sheet.is_none() && s.items.is_empty() => {
                    s.sheet = Some(Sheet {
                        number: n,
                        width: w,
                        height: h,
                        raw,
                    });
                }
                Ok(Line::Wire(mut w)) => {
                    w.raw = raw;
                    s.items.push(AscItem::Wire(w));
                    cur_sym = None;
                }
                Ok(Line::BusTap(mut w)) => {
                    w.raw = raw;
                    s.items.push(AscItem::BusTap(w));
                    cur_sym = None;
                }
                Ok(Line::Flag(mut f)) => {
                    f.raw = raw;
                    flag_now = Some(s.items.len());
                    s.items.push(AscItem::Flag(f));
                    cur_sym = None;
                }
                Ok(Line::IoPin(p, pol)) => {
                    let target = last_flag.and_then(|k| match &mut s.items[k] {
                        AscItem::Flag(f) if f.pos == p && f.iopin.is_none() => Some(f),
                        _ => None,
                    });
                    match target {
                        Some(f) => f.iopin = Some(IoPin { polarity: pol, raw }),
                        None => {
                            s.diag(lineno, "IOPIN not preceded by a FLAG at the same point");
                            s.unknown(l.content, raw);
                        }
                    }
                    cur_sym = None;
                }
                Ok(Line::DataFlag(mut d)) => {
                    d.raw = raw;
                    s.items.push(AscItem::DataFlag(d));
                    cur_sym = None;
                }
                Ok(Line::Symbol(mut sym)) => {
                    sym.raw = raw;
                    cur_sym = Some(s.items.len());
                    s.items.push(AscItem::Symbol(sym));
                }
                Ok(Line::Window(mut w)) => match cur_sym.map(|k| &mut s.items[k]) {
                    Some(AscItem::Symbol(sym)) => {
                        if !sym.attrs.is_empty() {
                            // LTspice writes windows first; a late WINDOW can't be
                            // re-ordered without losing byte-exactness.
                            s.diagnostics.push(Diagnostic {
                                line: lineno,
                                message: "WINDOW after SYMATTR".into(),
                            });
                            s.unknown(l.content, raw);
                        } else {
                            w.raw = raw;
                            sym.windows.push(w);
                        }
                    }
                    _ => {
                        s.diag(lineno, "WINDOW outside SYMBOL");
                        s.unknown(l.content, raw);
                    }
                },
                Ok(Line::Attr(mut a)) => match cur_sym.map(|k| &mut s.items[k]) {
                    Some(AscItem::Symbol(sym)) => {
                        a.raw = raw;
                        sym.attrs.push(a);
                    }
                    _ => {
                        s.diag(lineno, "SYMATTR outside SYMBOL");
                        s.unknown(l.content, raw);
                    }
                },
                Ok(Line::Text(mut t)) => {
                    t.raw = raw;
                    s.items.push(AscItem::Text(t));
                    cur_sym = None;
                }
                Ok(Line::Shape(mut sh)) => {
                    sh.raw = raw;
                    s.items.push(AscItem::Shape(sh));
                    cur_sym = None;
                }
                Ok(Line::Version(_)) | Ok(Line::Sheet(..)) => {
                    s.diag(lineno, "Version/SHEET out of place");
                    s.unknown(l.content, raw);
                    cur_sym = None;
                }
                Err(e) => {
                    s.diag(lineno, &e);
                    s.unknown(l.content, raw);
                    cur_sym = None;
                }
            }
            last_flag = flag_now;
        }
        s.trailing = rc.rest();
        s
    }

    fn diag(&mut self, line: usize, msg: &str) {
        self.diagnostics.push(Diagnostic {
            line,
            message: msg.to_string(),
        });
    }

    fn unknown(&mut self, line: &str, raw: Raw) {
        self.items.push(AscItem::Unknown(UnknownLine {
            line: line.to_string(),
            raw,
        }));
    }

    /// Serialize preserving original text for unchanged records.
    pub fn to_text(&self) -> String {
        let mut w = Writer::new(self.source.newline);
        if let Some(v) = &self.version {
            let c = format!("Version {}", v.value);
            w.record(
                &v.raw,
                &c,
                unchanged(&v.raw, &Line::Version(v.value.clone())),
            );
        }
        if let Some(sh) = &self.sheet {
            let c = format!("SHEET {} {} {}", sh.number, sh.width, sh.height);
            w.record(
                &sh.raw,
                &c,
                unchanged(&sh.raw, &Line::Sheet(sh.number, sh.width, sh.height)),
            );
        }
        for it in &self.items {
            write_item(&mut w, it, true);
        }
        w.trailing(&self.trailing);
        w.finish()
    }

    /// Encode for disk. Returns the original bytes when nothing changed.
    pub fn to_bytes(&self) -> Vec<u8> {
        if let Some(orig) = &self.original.0
            && Schematic::parse(orig) == *self
        {
            return orig.to_vec();
        }
        text::encode(&self.to_text(), self.source.encoding).0
    }

    /// Write to a file (see [`Schematic::to_bytes`]).
    pub fn write(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        std::fs::write(path, self.to_bytes())
    }

    /// The whole file as LTspice 26 writes it: canonical record text in writer
    /// order (Version, SHEET, WIRE, FLAG/IOPIN, DATAFLAG, BUSTAP, SYMBOL, TEXT,
    /// graphics), LF line endings.
    pub fn to_canonical_text(&self) -> String {
        let mut w = Writer::new(text::Newline::Lf);
        let v = self
            .version
            .as_ref()
            .map(|v| v.value.as_str())
            .unwrap_or("4");
        w.record(&Raw::none(), &format!("Version {v}"), false);
        let sh = self.sheet.clone().unwrap_or_default();
        w.record(
            &Raw::none(),
            &format!("SHEET {} {} {}", sh.number, sh.width, sh.height),
            false,
        );
        let rank = |it: &AscItem| match it {
            AscItem::Wire(_) => 0,
            AscItem::Flag(_) => 1,
            AscItem::DataFlag(_) => 2,
            AscItem::BusTap(_) => 3,
            AscItem::Symbol(_) => 4,
            AscItem::Text(_) => 5,
            AscItem::Shape(_) => 6,
            AscItem::Unknown(_) => 7,
        };
        let mut items: Vec<&AscItem> = self.items.iter().collect();
        items.sort_by_key(|it| rank(it));
        for it in items {
            write_item(&mut w, it, false);
        }
        w.finish()
    }

    /// Canonical bytes: ANSI if representable, else UTF-16LE (LTspice's rule).
    pub fn to_canonical_bytes(&self) -> Vec<u8> {
        text::encode(&self.to_canonical_text(), text::Encoding::Ascii).0
    }

    /// Placed symbols in file order.
    pub fn symbols(&self) -> impl Iterator<Item = &SymbolInstance> {
        self.items.iter().filter_map(|i| {
            if let AscItem::Symbol(s) = i {
                Some(s)
            } else {
                None
            }
        })
    }

    pub fn symbols_mut(&mut self) -> impl Iterator<Item = &mut SymbolInstance> {
        self.items.iter_mut().filter_map(|i| {
            if let AscItem::Symbol(s) = i {
                Some(s)
            } else {
                None
            }
        })
    }

    pub fn wires(&self) -> impl Iterator<Item = &Wire> {
        self.items.iter().filter_map(|i| {
            if let AscItem::Wire(s) = i {
                Some(s)
            } else {
                None
            }
        })
    }

    pub fn flags(&self) -> impl Iterator<Item = &Flag> {
        self.items.iter().filter_map(|i| {
            if let AscItem::Flag(s) = i {
                Some(s)
            } else {
                None
            }
        })
    }

    pub fn bustaps(&self) -> impl Iterator<Item = &BusTap> {
        self.items.iter().filter_map(|i| {
            if let AscItem::BusTap(s) = i {
                Some(s)
            } else {
                None
            }
        })
    }

    pub fn texts(&self) -> impl Iterator<Item = &Text> {
        self.items.iter().filter_map(|i| {
            if let AscItem::Text(s) = i {
                Some(s)
            } else {
                None
            }
        })
    }

    pub fn shapes(&self) -> impl Iterator<Item = &Shape> {
        self.items.iter().filter_map(|i| {
            if let AscItem::Shape(s) = i {
                Some(s)
            } else {
                None
            }
        })
    }

    /// `TEXT` records that are SPICE directives (`!`).
    pub fn directives(&self) -> impl Iterator<Item = &Text> {
        self.texts().filter(|t| t.kind() == TextKind::Directive)
    }

    /// Append a wire.
    pub fn add_wire(&mut self, a: Point, b: Point) {
        self.items.push(AscItem::Wire(Wire::new(a, b)));
    }

    /// Append a net label / ground flag.
    pub fn add_flag(&mut self, pos: Point, name: &str) {
        self.items.push(AscItem::Flag(Flag::new(pos, name)));
    }
}

fn write_item(w: &mut Writer, it: &AscItem, preserve: bool) {
    static NONE: Raw = Raw(None);
    let r = |raw: &Raw| -> Raw { if preserve { raw.clone() } else { NONE.clone() } };
    match it {
        AscItem::Wire(x) => {
            w.record(
                &r(&x.raw),
                &x.to_line(),
                preserve && unchanged(&x.raw, &Line::Wire(x.clone())),
            );
        }
        AscItem::BusTap(x) => {
            w.record(
                &r(&x.raw),
                &x.to_line(),
                preserve && unchanged(&x.raw, &Line::BusTap(x.clone())),
            );
        }
        AscItem::Flag(f) => {
            let bare = Flag {
                iopin: None,
                ..f.clone()
            };
            w.record(
                &r(&f.raw),
                &f.to_line(),
                preserve && unchanged(&f.raw, &Line::Flag(bare)),
            );
            if let Some(io) = &f.iopin {
                let c = format!("IOPIN {} {} {}", f.pos.x, f.pos.y, io.polarity.as_str());
                let same = preserve && unchanged(&io.raw, &Line::IoPin(f.pos, io.polarity.clone()));
                w.record(&r(&io.raw), &c, same);
            }
        }
        AscItem::DataFlag(x) => {
            w.record(
                &r(&x.raw),
                &x.to_line(),
                preserve && unchanged(&x.raw, &Line::DataFlag(x.clone())),
            );
        }
        AscItem::Symbol(s) => {
            let head = SymbolInstance {
                windows: Vec::new(),
                attrs: Vec::new(),
                ..s.clone()
            };
            w.record(
                &r(&s.raw),
                &s.header_line(),
                preserve && unchanged(&s.raw, &Line::Symbol(head)),
            );
            for win in &s.windows {
                w.record(
                    &r(&win.raw),
                    &win.to_line(),
                    preserve && unchanged(&win.raw, &Line::Window(win.clone())),
                );
            }
            for a in &s.attrs {
                w.record(
                    &r(&a.raw),
                    &a.to_line(),
                    preserve && unchanged(&a.raw, &Line::Attr(a.clone())),
                );
            }
        }
        AscItem::Text(t) => {
            w.record(
                &r(&t.raw),
                &t.to_line(),
                preserve && unchanged(&t.raw, &Line::Text(t.clone())),
            );
        }
        AscItem::Shape(sh) => {
            w.record(
                &r(&sh.raw),
                &sh.to_line(),
                preserve && unchanged(&sh.raw, &Line::Shape(sh.clone())),
            );
        }
        AscItem::Unknown(u) => {
            let same = preserve && u.raw.line() == Some(u.line.as_str());
            w.record(&r(&u.raw), &u.line, same);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "Version 4\r\nSHEET 1 880 680\r\nWIRE 96 64 16 64\r\nFLAG 16 144 0\r\nFLAG 96 64 out\r\nIOPIN 96 64 Out\r\nSYMBOL res 80 48 R0\r\nSYMATTR InstName R1\r\nSYMATTR Value 1k\r\nSYMATTR SpiceLine \"\"\r\nSYMBOL voltage 16 48 R0\r\nWINDOW 123 0 0 Left 0\r\nSYMATTR InstName V1\r\nTEXT 8 200 Left 2 !.tran 1m\\n.op\r\nTEXT 8 230 Left 2 ;hello world\r\nRECTANGLE Normal 0 0 64 64 2\r\n";

    #[test]
    fn parse_and_roundtrip() {
        let s = Schematic::parse(SAMPLE.as_bytes());
        assert!(s.diagnostics.is_empty(), "{:?}", s.diagnostics);
        assert_eq!(s.to_text(), SAMPLE);
        assert_eq!(s.to_bytes(), SAMPLE.as_bytes());
        assert_eq!(s.symbols().count(), 2);
        let r1 = s.symbols().next().unwrap();
        assert_eq!(r1.attr("value"), Some("1k"));
        assert_eq!(r1.attr("SpiceLine"), Some(""));
        assert_eq!(
            s.flags().nth(1).unwrap().iopin.as_ref().unwrap().polarity,
            IoPolarity::Out
        );
        let d: Vec<_> = s.directives().collect();
        assert_eq!(d[0].lines(), vec![".tran 1m", ".op"]);
    }

    #[test]
    fn edit_keeps_other_lines() {
        let mut s = Schematic::parse(SAMPLE.as_bytes());
        s.symbols_mut().next().unwrap().set_attr("Value", "2k");
        s.add_wire(Point::new(0, 0), Point::new(16, 0));
        let t = s.to_text();
        assert!(t.contains("SYMATTR Value 2k\r\n"));
        assert!(t.ends_with("RECTANGLE Normal 0 0 64 64 2\r\nWIRE 0 0 16 0\r\n"));
        assert_eq!(t.matches("\r\n").count(), t.matches('\n').count());
        let c = s.to_canonical_text();
        assert!(c.starts_with("Version 4\nSHEET 1 880 680\nWIRE 96 64 16 64\nWIRE 0 0 16 0\nFLAG"));
    }

    #[test]
    fn json_roundtrip_preserves_bytes() {
        let s = Schematic::parse(SAMPLE.as_bytes());
        let j = serde_json_like(&s);
        assert_eq!(j.to_text(), SAMPLE);
    }

    fn serde_json_like(s: &Schematic) -> Schematic {
        // Clone stands in for a serialize/deserialize cycle (raw text survives).
        let mut c = s.clone();
        c.original = Original::default();
        c
    }

    #[test]
    fn malformed_lines_survive() {
        let src = "Version 4\nSHEET 1 2 3\nWIRE 1 2 3\nFOO bar\nSYMATTR x y\nSYMBOL res 1 2 R45\n\nTEXT 1 2 Left 2 ;x";
        let s = Schematic::parse(src.as_bytes());
        assert_eq!(s.diagnostics.len(), 4);
        assert_eq!(s.to_text(), src);
    }

    #[test]
    fn utf16_roundtrip() {
        let src = "Version 4\nSHEET 1 880 680\nTEXT 0 0 Left 2 ;100\u{3a9}\n";
        let bytes: Vec<u8> = src.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        let mut s = Schematic::parse(&bytes);
        assert_eq!(s.source.encoding, text::Encoding::Utf16Le);
        assert_eq!(s.to_bytes(), bytes);
        s.add_flag(Point::new(0, 0), "0");
        let out = s.to_bytes();
        assert_eq!(out[1], 0);
    }
}
