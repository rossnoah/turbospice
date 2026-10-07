//! Schematic geometry: points, the 8 symbol orientations, bounding boxes and
//! the 16-unit grid.
//!
//! Coordinates are integers; x grows to the right and y grows **downward**.
//! `R90` is a clockwise rotation on screen. `Mn` is `Rn` followed by a mirror
//! of x (format spec asc.md §5, verified on the corpus).

use serde::{Deserialize, Serialize};

/// The electrical grid spacing.
pub const GRID: i32 = 16;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }

    /// Snap to the nearest multiple of `grid` (ties away from zero).
    pub fn snap(self, grid: i32) -> Point {
        let s = |v: i32| -> i32 {
            let g = grid as f64;
            ((v as f64 / g).round() as i32) * grid
        };
        Point::new(s(self.x), s(self.y))
    }

    pub fn on_grid(self, grid: i32) -> bool {
        self.x % grid == 0 && self.y % grid == 0
    }
}

impl std::ops::Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point::new(self.x + o.x, self.y + o.y)
    }
}

impl std::ops::Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point::new(self.x - o.x, self.y - o.y)
    }
}

/// Symbol orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Orientation {
    #[default]
    R0,
    R90,
    R180,
    R270,
    M0,
    M90,
    M180,
    M270,
}

impl Orientation {
    pub const ALL: [Orientation; 8] = [
        Orientation::R0,
        Orientation::R90,
        Orientation::R180,
        Orientation::R270,
        Orientation::M0,
        Orientation::M90,
        Orientation::M180,
        Orientation::M270,
    ];

    pub fn parse(s: &str) -> Option<Orientation> {
        use Orientation::*;
        Some(match s {
            "R0" => R0,
            "R90" => R90,
            "R180" => R180,
            "R270" => R270,
            "M0" => M0,
            "M90" => M90,
            "M180" => M180,
            "M270" => M270,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        use Orientation::*;
        match self {
            R0 => "R0",
            R90 => "R90",
            R180 => "R180",
            R270 => "R270",
            M0 => "M0",
            M90 => "M90",
            M180 => "M180",
            M270 => "M270",
        }
    }

    pub fn is_mirrored(self) -> bool {
        matches!(
            self,
            Orientation::M0 | Orientation::M90 | Orientation::M180 | Orientation::M270
        )
    }

    /// Clockwise rotation in degrees (0, 90, 180, 270).
    pub fn rotation(self) -> i32 {
        use Orientation::*;
        match self {
            R0 | M0 => 0,
            R90 | M90 => 90,
            R180 | M180 => 180,
            R270 | M270 => 270,
        }
    }

    fn from_parts(mirror: bool, rot: i32) -> Orientation {
        use Orientation::*;
        match (mirror, rot.rem_euclid(360)) {
            (false, 0) => R0,
            (false, 90) => R90,
            (false, 180) => R180,
            (false, 270) => R270,
            (true, 0) => M0,
            (true, 90) => M90,
            (true, 180) => M180,
            _ => M270,
        }
    }

    /// The 2×2 matrix `[[a, b], [c, d]]` with `x' = a·x + b·y`, `y' = c·x + d·y`.
    pub fn matrix(self) -> [[i32; 2]; 2] {
        use Orientation::*;
        match self {
            R0 => [[1, 0], [0, 1]],
            R90 => [[0, -1], [1, 0]],
            R180 => [[-1, 0], [0, -1]],
            R270 => [[0, 1], [-1, 0]],
            M0 => [[-1, 0], [0, 1]],
            M90 => [[0, 1], [1, 0]],
            M180 => [[1, 0], [0, -1]],
            M270 => [[0, -1], [-1, 0]],
        }
    }

    /// Transform a symbol-local point (relative to the symbol origin).
    pub fn apply(self, p: Point) -> Point {
        let m = self.matrix();
        Point::new(m[0][0] * p.x + m[0][1] * p.y, m[1][0] * p.x + m[1][1] * p.y)
    }

    /// The inverse orientation (maps placed offsets back to symbol-local).
    pub fn inverse(self) -> Orientation {
        Orientation::ALL
            .into_iter()
            .find(|o| o.compose(self) == Orientation::R0)
            .unwrap_or(Orientation::R0)
    }

    /// `self ∘ first`: apply `first`, then `self`.
    pub fn compose(self, first: Orientation) -> Orientation {
        let m1 = first.matrix();
        let m2 = self.matrix();
        let m = [
            [
                m2[0][0] * m1[0][0] + m2[0][1] * m1[1][0],
                m2[0][0] * m1[0][1] + m2[0][1] * m1[1][1],
            ],
            [
                m2[1][0] * m1[0][0] + m2[1][1] * m1[1][0],
                m2[1][0] * m1[0][1] + m2[1][1] * m1[1][1],
            ],
        ];
        Orientation::ALL
            .into_iter()
            .find(|o| o.matrix() == m)
            .unwrap_or(Orientation::R0)
    }

    /// Rotate a placed symbol by a further 90° clockwise (LTspice Ctrl+R).
    pub fn rotated_cw(self) -> Orientation {
        Orientation::R90.compose(self)
    }

    /// Mirror a placed symbol left-right (LTspice Ctrl+E).
    pub fn mirrored(self) -> Orientation {
        Orientation::M0.compose(self)
    }

    /// Recompute an orientation from its mirror flag and rotation.
    pub fn with(mirror: bool, rotation: i32) -> Orientation {
        Orientation::from_parts(mirror, rotation)
    }
}

/// A placement transform: orientation then translation to `origin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transform {
    pub origin: Point,
    pub orientation: Orientation,
}

impl Transform {
    pub fn new(origin: Point, orientation: Orientation) -> Self {
        Transform {
            origin,
            orientation,
        }
    }

    pub fn apply(&self, p: Point) -> Point {
        self.origin + self.orientation.apply(p)
    }

    pub fn apply_box(&self, b: BBox) -> BBox {
        let mut out = BBox::empty();
        out.add(self.apply(b.min));
        out.add(self.apply(b.max));
        out
    }

    /// Map a schematic point back into symbol-local coordinates.
    pub fn invert(&self, p: Point) -> Point {
        self.orientation.inverse().apply(p - self.origin)
    }
}

/// An axis-aligned bounding box (inclusive). `min > max` means empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BBox {
    pub min: Point,
    pub max: Point,
}

impl BBox {
    pub fn empty() -> Self {
        BBox {
            min: Point::new(i32::MAX, i32::MAX),
            max: Point::new(i32::MIN, i32::MIN),
        }
    }

    pub fn from_points(a: Point, b: Point) -> Self {
        let mut bb = BBox::empty();
        bb.add(a);
        bb.add(b);
        bb
    }

    pub fn is_empty(&self) -> bool {
        self.min.x > self.max.x || self.min.y > self.max.y
    }

    pub fn add(&mut self, p: Point) {
        self.min.x = self.min.x.min(p.x);
        self.min.y = self.min.y.min(p.y);
        self.max.x = self.max.x.max(p.x);
        self.max.y = self.max.y.max(p.y);
    }

    pub fn union(&mut self, o: &BBox) {
        if !o.is_empty() {
            self.add(o.min);
            self.add(o.max);
        }
    }

    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }

    pub fn width(&self) -> i32 {
        if self.is_empty() {
            0
        } else {
            self.max.x - self.min.x
        }
    }

    pub fn height(&self) -> i32 {
        if self.is_empty() {
            0
        } else {
            self.max.y - self.min.y
        }
    }

    pub fn grow(&self, d: i32) -> BBox {
        if self.is_empty() {
            return *self;
        }
        BBox {
            min: Point::new(self.min.x - d, self.min.y - d),
            max: Point::new(self.max.x + d, self.max.y + d),
        }
    }
}

/// Whether `p` lies on the closed segment `a`–`b`.
pub fn on_segment(p: Point, a: Point, b: Point) -> bool {
    let cross = (b.x - a.x) as i64 * (p.y - a.y) as i64 - (b.y - a.y) as i64 * (p.x - a.x) as i64;
    cross == 0
        && p.x >= a.x.min(b.x)
        && p.x <= a.x.max(b.x)
        && p.y >= a.y.min(b.y)
        && p.y <= a.y.max(b.y)
}

/// Whether `p` lies strictly inside segment `a`–`b` (not at an endpoint).
pub fn in_segment_interior(p: Point, a: Point, b: Point) -> bool {
    p != a && p != b && on_segment(p, a, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Orientation::*;

    #[test]
    fn table_from_spec() {
        let p = Point::new(3, 5);
        let want = [
            (R0, 3, 5),
            (R90, -5, 3),
            (R180, -3, -5),
            (R270, 5, -3),
            (M0, -3, 5),
            (M90, 5, 3),
            (M180, 3, -5),
            (M270, -5, -3),
        ];
        for (o, x, y) in want {
            assert_eq!(o.apply(p), Point::new(x, y), "{o:?}");
        }
    }

    #[test]
    fn group_laws() {
        for o in Orientation::ALL {
            assert_eq!(o.inverse().compose(o), R0);
            let p = Point::new(7, -2);
            assert_eq!(o.inverse().apply(o.apply(p)), p);
            assert_eq!(Orientation::with(o.is_mirrored(), o.rotation()), o);
        }
        assert_eq!(R0.rotated_cw(), R90);
        assert_eq!(R270.rotated_cw(), R0);
        assert_eq!(R0.mirrored(), M0);
    }

    #[test]
    fn transform_and_bbox() {
        let t = Transform::new(Point::new(100, 200), R90);
        assert_eq!(t.apply(Point::new(16, 96)), Point::new(4, 216));
        assert_eq!(t.invert(Point::new(4, 216)), Point::new(16, 96));
        let b = t.apply_box(BBox::from_points(Point::new(0, 0), Point::new(32, 96)));
        assert_eq!(
            b,
            BBox::from_points(Point::new(4, 200), Point::new(100, 232))
        );
    }

    #[test]
    fn grid_and_segments() {
        assert_eq!(Point::new(7, 9).snap(GRID), Point::new(0, 16));
        assert!(Point::new(32, -48).on_grid(GRID));
        assert!(in_segment_interior(
            Point::new(5, 0),
            Point::new(0, 0),
            Point::new(10, 0)
        ));
        assert!(!in_segment_interior(
            Point::new(10, 0),
            Point::new(0, 0),
            Point::new(10, 0)
        ));
        assert!(on_segment(
            Point::new(2, 2),
            Point::new(0, 0),
            Point::new(4, 4)
        ));
    }
}
