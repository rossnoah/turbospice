//! Records and value types shared by `.asc` schematics and `.asy` symbols.

use serde::{Deserialize, Serialize};

use crate::geom::{Orientation, Point};
use crate::text::Raw;

/// A parse diagnostic. Malformed lines never abort parsing: they are kept
/// verbatim as unknown records and reported here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    /// 1-based physical line number.
    pub line: usize,
    pub message: String,
}

/// Text justification for `TEXT` and `WINDOW`.
///
/// Known values are matched case-insensitively; anything else is kept as
/// `Other`. `V*` values draw the text rotated 90°.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Justification {
    Left,
    Right,
    Center,
    Top,
    Bottom,
    VLeft,
    VRight,
    VCenter,
    VTop,
    VBottom,
    Invisible,
    Other(String),
}

impl Justification {
    pub fn parse(s: &str) -> Self {
        use Justification::*;
        match s.to_ascii_lowercase().as_str() {
            "left" => Left,
            "right" => Right,
            "center" => Center,
            "top" => Top,
            "bottom" => Bottom,
            "vleft" => VLeft,
            "vright" => VRight,
            "vcenter" => VCenter,
            "vtop" => VTop,
            "vbottom" => VBottom,
            "invisible" => Invisible,
            _ => Other(s.to_string()),
        }
    }

    pub fn as_str(&self) -> &str {
        use Justification::*;
        match self {
            Left => "Left",
            Right => "Right",
            Center => "Center",
            Top => "Top",
            Bottom => "Bottom",
            VLeft => "VLeft",
            VRight => "VRight",
            VCenter => "VCenter",
            VTop => "VTop",
            VBottom => "VBottom",
            Invisible => "Invisible",
            Other(s) => s,
        }
    }

    /// Whether the text is drawn rotated 90° (reading bottom-to-top).
    pub fn is_vertical(&self) -> bool {
        use Justification::*;
        matches!(self, VLeft | VRight | VCenter | VTop | VBottom)
    }

    /// Split into (vertical?, horizontal anchor). The anchor is expressed in
    /// the text's own reading direction.
    pub fn anchor(&self) -> (bool, Anchor) {
        use Justification::*;
        match self {
            Left | Other(_) => (false, Anchor::Left),
            Right => (false, Anchor::Right),
            Center => (false, Anchor::Center),
            Top => (false, Anchor::Top),
            Bottom => (false, Anchor::Bottom),
            VLeft => (true, Anchor::Left),
            VRight => (true, Anchor::Right),
            VCenter => (true, Anchor::Center),
            VTop => (true, Anchor::Top),
            VBottom => (true, Anchor::Bottom),
            Invisible => (false, Anchor::Left),
        }
    }

    fn from_anchor(vertical: bool, a: Anchor) -> Self {
        use Justification::*;
        match (vertical, a) {
            (false, Anchor::Left) => Left,
            (false, Anchor::Right) => Right,
            (false, Anchor::Center) => Center,
            (false, Anchor::Top) => Top,
            (false, Anchor::Bottom) => Bottom,
            (true, Anchor::Left) => VLeft,
            (true, Anchor::Right) => VRight,
            (true, Anchor::Center) => VCenter,
            (true, Anchor::Top) => VTop,
            (true, Anchor::Bottom) => VBottom,
        }
    }

    /// The justification after placing a symbol with orientation `o`.
    ///
    /// LTspice keeps text readable: a rotation by 90° swaps horizontal and
    /// vertical text, and a 180° turn (or a mirror) flips Left/Right so that
    /// the text grows away from the anchor on the same side of the body.
    pub fn transformed(&self, o: Orientation) -> Self {
        if matches!(self, Justification::Invisible | Justification::Other(_)) {
            return self.clone();
        }
        let (vertical, a) = self.anchor();
        let quarter_turns = o.rotation() / 90;
        let mut v = vertical;
        let mut a = a;
        // Horizontal Left/Right correspond to screen ±x; for vertical text
        // Left/Right correspond to screen +y/-y (text reads bottom to top).
        // Top/Bottom are perpendicular to the reading direction.
        // Work in screen-direction space.
        let dir = |v: bool, a: Anchor| -> Option<(i32, i32)> {
            // Direction from the anchor point towards where the text extends.
            match (v, a) {
                (false, Anchor::Left) => Some((1, 0)),
                (false, Anchor::Right) => Some((-1, 0)),
                (false, Anchor::Top) => Some((0, 1)),
                (false, Anchor::Bottom) => Some((0, -1)),
                (true, Anchor::Left) => Some((0, -1)),
                (true, Anchor::Right) => Some((0, 1)),
                (true, Anchor::Top) => Some((1, 0)),
                (true, Anchor::Bottom) => Some((-1, 0)),
                (_, Anchor::Center) => None,
            }
        };
        let Some(d) = dir(v, a) else {
            return Justification::from_anchor(vertical ^ (quarter_turns % 2 == 1), Anchor::Center);
        };
        let p = o.apply(Point::new(d.0, d.1));
        v = vertical ^ (quarter_turns % 2 == 1);
        for cand in [Anchor::Left, Anchor::Right, Anchor::Top, Anchor::Bottom] {
            if dir(v, cand) == Some((p.x, p.y)) {
                a = cand;
                break;
            }
        }
        Justification::from_anchor(v, a)
    }
}

/// Text anchor relative to the text box, in reading direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Anchor {
    Left,
    Right,
    Center,
    Top,
    Bottom,
}

/// Pin-label justification (`PIN x y <just> <offset>`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PinJustification {
    None,
    Left,
    Right,
    Top,
    Bottom,
    VLeft,
    VRight,
    VTop,
    VBottom,
    Other(String),
}

impl PinJustification {
    pub fn parse(s: &str) -> Self {
        use PinJustification::*;
        match s.to_ascii_uppercase().as_str() {
            "NONE" => None,
            "LEFT" => Left,
            "RIGHT" => Right,
            "TOP" => Top,
            "BOTTOM" => Bottom,
            "VLEFT" => VLeft,
            "VRIGHT" => VRight,
            "VTOP" => VTop,
            "VBOTTOM" => VBottom,
            _ => Other(s.to_string()),
        }
    }
    pub fn as_str(&self) -> &str {
        use PinJustification::*;
        match self {
            None => "NONE",
            Left => "LEFT",
            Right => "RIGHT",
            Top => "TOP",
            Bottom => "BOTTOM",
            VLeft => "VLEFT",
            VRight => "VRIGHT",
            VTop => "VTOP",
            VBottom => "VBOTTOM",
            Other(s) => s,
        }
    }
}

/// Font size index → scale shown in LTspice's font-size combo box.
pub fn font_scale(size: i32) -> f64 {
    match size {
        0 => 0.625,
        1 => 1.0,
        2 => 1.5,
        3 => 2.0,
        4 => 2.5,
        5 => 3.5,
        6 => 5.0,
        7 => 7.0,
        _ => 1.5,
    }
}

/// Attribute-window id → attribute name.
pub fn window_attr_name(id: i32) -> Option<&'static str> {
    Some(match id {
        0 => "InstName",
        1 => "Type",
        2 => "RefName",
        3 => "Value",
        38 => "SpiceModel",
        39 => "SpiceLine",
        40 => "SpiceLine2",
        47 => "Def_Sub",
        123 => "Value2",
        150 => "SpiceLine3",
        162 => "User1",
        163 => "User2",
        164 => "User3",
        165 => "User4",
        166 => "User5",
        _ => return None,
    })
}

/// Attribute name → window id (inverse of [`window_attr_name`]).
pub fn window_id(attr: &str) -> Option<i32> {
    [
        0, 1, 2, 3, 38, 39, 40, 47, 123, 150, 162, 163, 164, 165, 166,
    ]
    .into_iter()
    .find(|&id| window_attr_name(id).is_some_and(|n| n.eq_ignore_ascii_case(attr)))
}

/// Kind of annotation graphic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShapeKind {
    Line,
    Rectangle,
    Circle,
    Arc,
}

impl ShapeKind {
    pub fn keyword(self) -> &'static str {
        match self {
            ShapeKind::Line => "LINE",
            ShapeKind::Rectangle => "RECTANGLE",
            ShapeKind::Circle => "CIRCLE",
            ShapeKind::Arc => "ARC",
        }
    }
    pub fn from_keyword(k: &str) -> Option<Self> {
        Some(match k {
            "LINE" => ShapeKind::Line,
            "RECTANGLE" => ShapeKind::Rectangle,
            "CIRCLE" => ShapeKind::Circle,
            "ARC" => ShapeKind::Arc,
            _ => return None,
        })
    }
}

/// `LINE|RECTANGLE|CIRCLE|ARC <width> x1 y1 x2 y2 [sx sy ex ey] [style]`.
///
/// For RECTANGLE/CIRCLE/ARC, `p1`/`p2` are opposite corners of the bounding
/// box. ARC adds start and end points; the arc runs counter-clockwise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shape {
    pub kind: ShapeKind,
    /// `Normal` (the only value LTspice writes) or `Wide`.
    pub width: String,
    pub p1: Point,
    pub p2: Point,
    /// ARC only: (start, end).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arc: Option<(Point, Point)>,
    /// Line style 0 Solid, 1 Dash, 2 Dot, 3 DashDot, 4 DashDotDot; `None`
    /// when the field is omitted (solid).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<i32>,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

impl Shape {
    pub fn to_line(&self) -> String {
        let mut s = format!(
            "{} {} {} {} {} {}",
            self.kind.keyword(),
            self.width,
            self.p1.x,
            self.p1.y,
            self.p2.x,
            self.p2.y
        );
        if let Some((a, b)) = self.arc {
            s += &format!(" {} {} {} {}", a.x, a.y, b.x, b.y);
        }
        if let Some(st) = self.style {
            s += &format!(" {st}");
        }
        s
    }

    pub(crate) fn parse(tok: &[&str]) -> Result<Shape, String> {
        let kind = ShapeKind::from_keyword(tok[0]).ok_or("not a shape")?;
        let n = if kind == ShapeKind::Arc { 8 } else { 4 };
        if tok.len() != 2 + n && tok.len() != 3 + n {
            return Err(format!(
                "{}: expected {} or {} fields",
                tok[0],
                2 + n,
                3 + n
            ));
        }
        let v = ints(&tok[2..])?;
        Ok(Shape {
            kind,
            width: tok[1].to_string(),
            p1: Point::new(v[0], v[1]),
            p2: Point::new(v[2], v[3]),
            arc: (kind == ShapeKind::Arc).then(|| (Point::new(v[4], v[5]), Point::new(v[6], v[7]))),
            style: v.get(n).copied(),
            raw: Raw::none(),
        })
    }
}

/// `WINDOW <id> x y <just> [size]`: where an attribute is displayed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Window {
    pub id: i32,
    pub pos: Point,
    pub just: Justification,
    /// Font size index; `None` when the field is missing (one corpus file).
    pub size: Option<i32>,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

impl Window {
    pub fn to_line(&self) -> String {
        let mut s = format!(
            "WINDOW {} {} {} {}",
            self.id,
            self.pos.x,
            self.pos.y,
            self.just.as_str()
        );
        if let Some(sz) = self.size {
            s += &format!(" {sz}");
        }
        s
    }

    pub(crate) fn parse(tok: &[&str]) -> Result<Window, String> {
        if tok.len() != 5 && tok.len() != 6 {
            return Err("WINDOW: expected 5 or 6 fields".into());
        }
        let v = ints(&tok[1..4])?;
        let size = if tok.len() == 6 {
            Some(int(tok[5])?)
        } else {
            None
        };
        Ok(Window {
            id: v[0],
            pos: Point::new(v[1], v[2]),
            just: Justification::parse(tok[4]),
            size,
            raw: Raw::none(),
        })
    }

    /// The attribute name shown by this window, if the id is known.
    pub fn attr_name(&self) -> Option<&'static str> {
        window_attr_name(self.id)
    }

    /// Hidden windows: `Invisible` justification or (in instance overrides)
    /// font size 0.
    pub fn is_hidden(&self) -> bool {
        self.just == Justification::Invisible || self.size == Some(0)
    }
}

/// `TEXT x y <just> <size> <text>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Text {
    pub pos: Point,
    pub just: Justification,
    pub size: i32,
    /// The text as stored, including a leading `!` (directive) or `;`
    /// (comment) in schematics. Line breaks are the two characters `\n`.
    pub text: String,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

/// What a schematic `TEXT` is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextKind {
    /// `!`: a SPICE directive copied into the netlist.
    Directive,
    /// `;`: a comment.
    Comment,
    /// No prefix (symbol body text).
    Plain,
}

impl Text {
    pub fn to_line(&self) -> String {
        format!(
            "TEXT {} {} {} {} {}",
            self.pos.x,
            self.pos.y,
            self.just.as_str(),
            self.size,
            self.text
        )
    }

    pub(crate) fn parse(line: &str, tok: &[&str]) -> Result<Text, String> {
        if tok.len() < 5 {
            return Err("TEXT: expected at least 5 fields".into());
        }
        let v = ints(&tok[1..3])?;
        let size = int(tok[4])?;
        Ok(Text {
            pos: Point::new(v[0], v[1]),
            just: Justification::parse(tok[3]),
            size,
            text: crate::text::rest_after(line, 5).unwrap_or("").to_string(),
            raw: Raw::none(),
        })
    }

    pub fn kind(&self) -> TextKind {
        match self.text.chars().next() {
            Some('!') => TextKind::Directive,
            Some(';') => TextKind::Comment,
            _ => TextKind::Plain,
        }
    }

    /// The text body without the `!`/`;` prefix.
    pub fn body(&self) -> &str {
        match self.kind() {
            TextKind::Plain => &self.text,
            _ => &self.text[1..],
        }
    }

    /// Body split into display/netlist lines at the literal `\n`.
    pub fn lines(&self) -> Vec<&str> {
        self.body().split("\\n").collect()
    }
}

/// A line that is not a known record (or is malformed), kept verbatim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UnknownLine {
    pub line: String,
    #[serde(default, skip_serializing_if = "Raw::is_none")]
    pub raw: Raw,
}

pub(crate) fn int(s: &str) -> Result<i32, String> {
    s.parse::<i32>()
        .map_err(|_| format!("expected integer, got {s:?}"))
}

pub(crate) fn ints(tok: &[&str]) -> Result<Vec<i32>, String> {
    tok.iter().map(|t| int(t)).collect()
}

/// LTspice writes an empty attribute value as `""`.
pub(crate) fn decode_attr_value(v: &str) -> String {
    if v == "\"\"" || v.trim().is_empty() {
        String::new()
    } else {
        v.to_string()
    }
}

pub(crate) fn encode_attr_value(v: &str) -> &str {
    if v.is_empty() { "\"\"" } else { v }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_roundtrip() {
        for l in [
            "LINE Normal 1 2 3 4",
            "ARC Normal 0 0 32 32 0 16 32 16 1",
            "RECTANGLE Normal -1 -2 3 4 2",
        ] {
            let t: Vec<&str> = l.split(' ').collect();
            assert_eq!(Shape::parse(&t).unwrap().to_line(), l);
        }
    }

    #[test]
    fn justification_rotation() {
        // res placed R90: its R0 windows (Left) become VBottom/VTop in instance overrides;
        // a Left anchor rotated 90° clockwise extends downward -> vertical text.
        let j = Justification::Left.transformed(Orientation::R90);
        assert!(j.is_vertical());
        assert_eq!(
            Justification::Left.transformed(Orientation::M0),
            Justification::Right
        );
        assert_eq!(
            Justification::Left.transformed(Orientation::R180),
            Justification::Right
        );
        assert_eq!(
            Justification::Center.transformed(Orientation::R90),
            Justification::VCenter
        );
        assert_eq!(
            Justification::Top.transformed(Orientation::R0),
            Justification::Top
        );
    }

    #[test]
    fn window_ids() {
        assert_eq!(window_id("Value2"), Some(123));
        assert_eq!(window_attr_name(39), Some("SpiceLine"));
    }
}
