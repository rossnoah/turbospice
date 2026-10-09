//! A small log-log chart writer (SVG, converted to PNG with `rsvg-convert` when available)
//! for the error-vs-runtime plots. No plotting dependency: the charts are a handful of
//! markers, polylines and labels.

use std::fmt::Write as _;
use std::path::Path;

/// Fixed engine identity: color (categorical slots of a validated palette) and marker shape,
/// so identity never rests on color alone.
pub fn engine_style(engine: &str) -> (&'static str, Marker) {
    match engine {
        "tspice" => ("#2a78d6", Marker::Circle),
        "ltspice" => ("#eb6834", Marker::Square),
        "ngspice" => ("#1baf7a", Marker::Triangle),
        "qspice" => ("#4a3aa7", Marker::Diamond),
        _ => ("#52514e", Marker::Circle),
    }
}

pub fn engine_label(engine: &str) -> &'static str {
    match engine {
        "tspice" => "TurboSpice",
        "ltspice" => "LTspice",
        "ngspice" => "ngspice",
        "qspice" => "QSPICE",
        _ => "other",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marker {
    Circle,
    Square,
    Triangle,
    Diamond,
}

const TEXT: &str = "#0b0b0b";
const TEXT2: &str = "#52514e";
const GRID: &str = "#e4e3df";
const AXIS: &str = "#8a8984";
const SURFACE: &str = "#fcfcfb";

/// One series: points (x, y) in data units; `line` draws them joined in the given order.
pub struct Series {
    pub label: String,
    pub color: String,
    pub marker: Option<Marker>,
    pub points: Vec<(f64, f64)>,
    pub line: bool,
    pub dashed: bool,
    /// Hollow, lighter markers (points off the Pareto front).
    pub faint: bool,
    pub marker_size: f64,
    /// Shown in the legend.
    pub legend: bool,
}

/// A horizontal or vertical reference line with a label.
pub struct Rule {
    pub horizontal: bool,
    pub at: f64,
    pub label: String,
}

pub struct Chart {
    pub title: String,
    pub subtitle: String,
    pub xlabel: String,
    pub ylabel: String,
    pub x_fmt: AxisFmt,
    pub y_fmt: AxisFmt,
    pub series: Vec<Series>,
    pub rules: Vec<Rule>,
    /// Shade y below this value (e.g. "below the reference's own accuracy").
    pub shade_below: Option<(f64, String)>,
    /// Reverse the x axis (largest on the left).
    pub x_reversed: bool,
    pub width: f64,
    pub height: f64,
    /// Fixed axis ranges (data units); computed from the data when None.
    pub x_range: Option<(f64, f64)>,
    pub y_range: Option<(f64, f64)>,
}

#[derive(Clone, Copy)]
pub enum AxisFmt {
    Seconds,
    Percent,
    Ratio,
}

fn fmt_tick(v: f64, f: AxisFmt) -> String {
    let e = v.log10().round() as i32;
    match f {
        AxisFmt::Seconds => match e {
            ..=-7 => format!("1e{e} s"),
            -6 => "1 µs".into(),
            -5 => "10 µs".into(),
            -4 => "100 µs".into(),
            -3 => "1 ms".into(),
            -2 => "10 ms".into(),
            -1 => "100 ms".into(),
            0 => "1 s".into(),
            1 => "10 s".into(),
            2 => "100 s".into(),
            _ => format!("1e{e} s"),
        },
        AxisFmt::Percent => match e {
            1.. => format!("{}%", 10f64.powi(e + 2)),
            -7..=0 => {
                let p = 10f64.powi(e + 2);
                format!("{}%", trim_float(p))
            }
            _ => format!("1e{}%", e + 2),
        },
        AxisFmt::Ratio => {
            if e >= 0 {
                format!("{}", 10f64.powi(e))
            } else {
                trim_float(10f64.powi(e))
            }
        }
    }
}

fn trim_float(v: f64) -> String {
    let s = format!("{v:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn marker_svg(m: Marker, x: f64, y: f64, r: f64, fill: &str, stroke: &str, sw: f64) -> String {
    match m {
        Marker::Circle => format!(
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{fill}" stroke="{stroke}" stroke-width="{sw}"/>"#
        ),
        Marker::Square => {
            let a = r * 0.9;
            format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="1" fill="{fill}" stroke="{stroke}" stroke-width="{sw}"/>"#,
                x - a,
                y - a,
                2.0 * a,
                2.0 * a
            )
        }
        Marker::Triangle => {
            let a = r * 1.2;
            format!(
                r#"<path d="M{:.1},{:.1} L{:.1},{:.1} L{:.1},{:.1} Z" fill="{fill}" stroke="{stroke}" stroke-width="{sw}" stroke-linejoin="round"/>"#,
                x,
                y - a,
                x + a * 0.95,
                y + a * 0.7,
                x - a * 0.95,
                y + a * 0.7
            )
        }
        Marker::Diamond => {
            let a = r * 1.2;
            format!(
                r#"<path d="M{:.1},{:.1} L{:.1},{:.1} L{:.1},{:.1} L{:.1},{:.1} Z" fill="{fill}" stroke="{stroke}" stroke-width="{sw}" stroke-linejoin="round"/>"#,
                x,
                y - a,
                x + a,
                y,
                x,
                y + a,
                x - a,
                y
            )
        }
    }
}

fn decade_range(vals: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for v in vals.filter(|v| v.is_finite() && *v > 0.0) {
        lo = lo.min(v);
        hi = hi.max(v);
    }
    if !lo.is_finite() {
        return None;
    }
    let a = lo.log10().floor();
    let mut b = hi.log10().ceil();
    if b <= a {
        b = a + 1.0;
    }
    Some((10f64.powf(a), 10f64.powf(b)))
}

impl Chart {
    pub fn svg(&self) -> String {
        let (w, h) = (self.width, self.height);
        let (ml, mr, mt, mb) = (78.0, 24.0, 62.0, 52.0);
        let legend_items: Vec<&Series> = self.series.iter().filter(|s| s.legend).collect();
        // about 6.4 px per character at 11.5 px Helvetica, plus the swatch
        let legend_w = legend_items
            .iter()
            .map(|s| 48.0 + 6.4 * s.label.chars().count() as f64)
            .fold(0.0, f64::max)
            .max(if legend_items.is_empty() { 0.0 } else { 150.0 });
        let pw = w - ml - mr - legend_w;
        let ph = h - mt - mb;
        let xs = self
            .series
            .iter()
            .flat_map(|s| s.points.iter().map(|p| p.0))
            .chain(self.rules.iter().filter(|r| !r.horizontal).map(|r| r.at));
        let ys = self
            .series
            .iter()
            .flat_map(|s| s.points.iter().map(|p| p.1))
            .chain(self.rules.iter().filter(|r| r.horizontal).map(|r| r.at))
            .chain(self.shade_below.iter().map(|s| s.0));
        let (x0, x1) = self
            .x_range
            .or_else(|| decade_range(xs))
            .unwrap_or((1e-3, 1.0));
        let (y0, y1) = self
            .y_range
            .or_else(|| decade_range(ys))
            .unwrap_or((1e-6, 1.0));
        let (lx0, lx1, ly0, ly1) = (x0.log10(), x1.log10(), y0.log10(), y1.log10());
        let px = |x: f64| {
            let u = (x.log10() - lx0) / (lx1 - lx0);
            let u = if self.x_reversed { 1.0 - u } else { u };
            ml + pw * u
        };
        let py = |y: f64| mt + ph * (1.0 - (y.log10() - ly0) / (ly1 - ly0));
        let inside = |x: f64, y: f64| {
            x.is_finite() && y.is_finite() && x > 0.0 && y > 0.0 && {
                let (a, b) = (x.log10(), y.log10());
                a >= lx0 - 1e-9 && a <= lx1 + 1e-9 && b >= ly0 - 1e-9 && b <= ly1 + 1e-9
            }
        };
        let mut s = String::new();
        let _ = writeln!(
            s,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="Helvetica, Arial, sans-serif">"#
        );
        let _ = writeln!(
            s,
            r#"<rect x="0" y="0" width="{w}" height="{h}" fill="{SURFACE}"/>"#
        );
        let _ = writeln!(
            s,
            r#"<text x="{ml}" y="24" font-size="15" font-weight="600" fill="{TEXT}">{}</text>"#,
            esc(&self.title)
        );
        if !self.subtitle.is_empty() {
            let _ = writeln!(
                s,
                r#"<text x="{ml}" y="42" font-size="11.5" fill="{TEXT2}">{}</text>"#,
                esc(&self.subtitle)
            );
        }
        // shade
        if let Some((yb, label)) = &self.shade_below
            && *yb > y0
        {
            let top = py(yb.min(y1));
            let _ = writeln!(
                s,
                r##"<rect x="{ml}" y="{top:.1}" width="{pw:.1}" height="{:.1}" fill="#efeeea"/>"##,
                mt + ph - top
            );
            let _ = writeln!(
                s,
                r#"<text x="{:.1}" y="{:.1}" font-size="10.5" fill="{TEXT2}" text-anchor="end">{}</text>"#,
                ml + pw - 6.0,
                mt + ph - 6.0,
                esc(label)
            );
        }
        // grid + ticks
        let mut e = lx0.round() as i32;
        while e as f64 <= lx1 + 1e-9 {
            let v = 10f64.powi(e);
            let x = px(v);
            let _ = writeln!(
                s,
                r#"<line x1="{x:.1}" y1="{mt}" x2="{x:.1}" y2="{:.1}" stroke="{GRID}" stroke-width="1"/>"#,
                mt + ph
            );
            let _ = writeln!(
                s,
                r#"<text x="{x:.1}" y="{:.1}" font-size="11" fill="{TEXT2}" text-anchor="middle">{}</text>"#,
                mt + ph + 16.0,
                fmt_tick(v, self.x_fmt)
            );
            e += 1;
        }
        let mut e = ly0.round() as i32;
        while e as f64 <= ly1 + 1e-9 {
            let v = 10f64.powi(e);
            let y = py(v);
            let _ = writeln!(
                s,
                r#"<line x1="{ml}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="{GRID}" stroke-width="1"/>"#,
                ml + pw
            );
            let _ = writeln!(
                s,
                r#"<text x="{:.1}" y="{:.1}" font-size="11" fill="{TEXT2}" text-anchor="end">{}</text>"#,
                ml - 6.0,
                y + 4.0,
                fmt_tick(v, self.y_fmt)
            );
            e += 1;
        }
        let _ = writeln!(
            s,
            r#"<rect x="{ml}" y="{mt}" width="{pw:.1}" height="{ph:.1}" fill="none" stroke="{AXIS}" stroke-width="1"/>"#
        );
        let _ = writeln!(
            s,
            r#"<text x="{:.1}" y="{:.1}" font-size="12" fill="{TEXT}" text-anchor="middle">{}</text>"#,
            ml + pw / 2.0,
            h - 12.0,
            esc(&self.xlabel)
        );
        let _ = writeln!(
            s,
            r#"<text transform="translate(18,{:.1}) rotate(-90)" font-size="12" fill="{TEXT}" text-anchor="middle">{}</text>"#,
            mt + ph / 2.0,
            esc(&self.ylabel)
        );
        // rules
        for r in &self.rules {
            if r.horizontal {
                if r.at < y0 || r.at > y1 {
                    continue;
                }
                let y = py(r.at);
                let _ = writeln!(
                    s,
                    r#"<line x1="{ml}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="{AXIS}" stroke-width="1" stroke-dasharray="4 3"/>"#,
                    ml + pw
                );
                let _ = writeln!(
                    s,
                    r#"<text x="{:.1}" y="{:.1}" font-size="10.5" fill="{TEXT2}">{}</text>"#,
                    ml + 4.0,
                    y - 3.0,
                    esc(&r.label)
                );
            } else {
                if r.at < x0 || r.at > x1 {
                    continue;
                }
                let x = px(r.at);
                let _ = writeln!(
                    s,
                    r#"<line x1="{x:.1}" y1="{mt}" x2="{x:.1}" y2="{:.1}" stroke="{AXIS}" stroke-width="1" stroke-dasharray="4 3"/>"#,
                    mt + ph
                );
            }
        }
        // series: faint first, then lines, then solid markers
        let mut order: Vec<&Series> = self.series.iter().collect();
        order.sort_by_key(|s| (!s.faint, s.line));
        for ser in &order {
            let pts: Vec<(f64, f64)> = ser
                .points
                .iter()
                .copied()
                .filter(|&(x, y)| inside(x, y))
                .collect();
            if ser.line && pts.len() > 1 {
                let d: Vec<String> = pts
                    .iter()
                    .enumerate()
                    .map(|(i, &(x, y))| {
                        format!(
                            "{}{:.1},{:.1}",
                            if i == 0 { "M" } else { "L" },
                            px(x),
                            py(y)
                        )
                    })
                    .collect();
                let _ = writeln!(
                    s,
                    r#"<path d="{}" fill="none" stroke="{}" stroke-width="2" stroke-linejoin="round"{}/>"#,
                    d.join(" "),
                    ser.color,
                    if ser.dashed {
                        r#" stroke-dasharray="6 4""#
                    } else {
                        ""
                    }
                );
            }
            if let Some(m) = ser.marker
                && ser.marker_size > 0.0
            {
                for &(x, y) in &pts {
                    let svg = if ser.faint {
                        marker_svg(m, px(x), py(y), ser.marker_size, SURFACE, &ser.color, 1.3)
                    } else {
                        marker_svg(m, px(x), py(y), ser.marker_size, &ser.color, SURFACE, 2.0)
                    };
                    let _ = writeln!(
                        s,
                        "{}",
                        if ser.faint {
                            svg.replace("/>", r#" opacity="0.75"/>"#)
                        } else {
                            svg
                        }
                    );
                }
            }
        }
        // legend
        let lx = ml + pw + 18.0;
        let mut ly = mt + 8.0;
        for ser in legend_items {
            if ser.line {
                let _ = writeln!(
                    s,
                    r#"<line x1="{lx:.1}" y1="{ly:.1}" x2="{:.1}" y2="{ly:.1}" stroke="{}" stroke-width="2"{}/>"#,
                    lx + 22.0,
                    ser.color,
                    if ser.dashed {
                        r#" stroke-dasharray="6 4""#
                    } else {
                        ""
                    }
                );
            }
            if let Some(m) = ser.marker {
                let _ = writeln!(
                    s,
                    "{}",
                    marker_svg(m, lx + 11.0, ly, 4.5, &ser.color, SURFACE, 1.5)
                );
            }
            let _ = writeln!(
                s,
                r#"<text x="{:.1}" y="{:.1}" font-size="11.5" fill="{TEXT}">{}</text>"#,
                lx + 30.0,
                ly + 4.0,
                esc(&ser.label)
            );
            ly += 20.0;
        }
        s.push_str("</svg>\n");
        s
    }

    /// Write `<path>.png` (via rsvg-convert) or, without it, `<path>.svg`. Returns the
    /// file name written.
    pub fn write(&self, dir: &Path, stem: &str) -> anyhow::Result<String> {
        let svg = self.svg();
        let svg_path = dir.join(format!("{stem}.svg"));
        std::fs::write(&svg_path, &svg)?;
        let png = format!("{stem}.png");
        let ok = std::process::Command::new("rsvg-convert")
            .args(["-z", "2", "-o"])
            .arg(dir.join(&png))
            .arg(&svg_path)
            .status()
            .is_ok_and(|s| s.success());
        if ok {
            let _ = std::fs::remove_file(&svg_path);
            Ok(png)
        } else {
            Ok(format!("{stem}.svg"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_and_ranges() {
        assert_eq!(fmt_tick(1e-3, AxisFmt::Seconds), "1 ms");
        assert_eq!(fmt_tick(1e-2, AxisFmt::Percent), "1%");
        assert_eq!(fmt_tick(1e-4, AxisFmt::Percent), "0.01%");
        assert_eq!(fmt_tick(1e-7, AxisFmt::Percent), "0.00001%");
        assert_eq!(fmt_tick(1e-9, AxisFmt::Percent), "1e-7%");
        assert_eq!(fmt_tick(0.1, AxisFmt::Ratio), "0.1");
        let (a, b) = decade_range([0.003, 0.2].into_iter()).unwrap();
        assert!((a - 1e-3).abs() < 1e-12 && (b - 1.0).abs() < 1e-12);
    }

    #[test]
    fn svg_has_series() {
        let c = Chart {
            title: "t".into(),
            subtitle: String::new(),
            xlabel: "x".into(),
            ylabel: "y".into(),
            x_fmt: AxisFmt::Seconds,
            y_fmt: AxisFmt::Percent,
            series: vec![Series {
                label: "TurboSpice".into(),
                color: "#2a78d6".into(),
                marker: Some(Marker::Circle),
                points: vec![(1e-3, 1e-2), (1e-2, 1e-4)],
                line: true,
                dashed: false,
                faint: false,
                marker_size: 4.0,
                legend: true,
            }],
            rules: vec![],
            shade_below: None,
            x_reversed: false,
            width: 600.0,
            height: 400.0,
            x_range: None,
            y_range: None,
        };
        let s = c.svg();
        assert!(s.contains("<path d=\"M") && s.contains("TurboSpice") && s.contains("<circle"));
    }
}
