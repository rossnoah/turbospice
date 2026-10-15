//! Small raster line plots of waveforms, encoded as PNG (for multimodal
//! agents and quick looks). Hand-rolled: an RGB framebuffer, Bresenham lines
//! and a built-in 3×5 pixel font, so there are no font or system dependencies.

use serde::{Deserialize, Serialize};

use crate::results::Results;

/// Which part of complex (AC) data to plot.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum ComplexPart {
    /// Magnitude in dB (20·log10).
    #[default]
    Db,
    /// Linear magnitude.
    Mag,
    /// Phase in degrees.
    Phase,
    Real,
    Imag,
}

/// A plot request.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct PlotRequest {
    pub signals: Vec<String>,
    /// 0-based step indices (default: all).
    pub steps: Option<Vec<usize>>,
    pub x_min: Option<f64>,
    pub x_max: Option<f64>,
    pub width: u32,
    pub height: u32,
    pub title: Option<String>,
    pub complex_part: ComplexPart,
    /// Logarithmic x axis (default: on for AC/noise sweeps that are log spaced).
    pub log_x: Option<bool>,
}

impl Default for PlotRequest {
    fn default() -> Self {
        PlotRequest {
            signals: Vec::new(),
            steps: None,
            x_min: None,
            x_max: None,
            width: 800,
            height: 480,
            title: None,
            complex_part: ComplexPart::Db,
            log_x: None,
        }
    }
}

const PALETTE: [[u8; 3]; 10] = [
    [31, 119, 180],
    [255, 127, 14],
    [44, 160, 44],
    [214, 39, 40],
    [148, 103, 189],
    [140, 86, 75],
    [227, 119, 194],
    [127, 127, 127],
    [188, 189, 34],
    [23, 190, 207],
];

struct Canvas {
    w: i32,
    h: i32,
    px: Vec<u8>,
}

impl Canvas {
    fn new(w: u32, h: u32) -> Canvas {
        Canvas {
            w: w as i32,
            h: h as i32,
            px: vec![255; (w * h * 3) as usize],
        }
    }
    fn set(&mut self, x: i32, y: i32, c: [u8; 3]) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let i = ((y * self.w + x) * 3) as usize;
            self.px[i..i + 3].copy_from_slice(&c);
        }
    }
    fn line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, c: [u8; 3]) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let mut guard = 0;
        loop {
            self.set(x0, y0, c);
            if (x0 == x1 && y0 == y1) || guard > 100_000 {
                break;
            }
            guard += 1;
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }
    fn thick_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: [u8; 3]) {
        self.line(x0, y0, x1, y1, c);
        if (x1 - x0).abs() >= (y1 - y0).abs() {
            self.line(x0, y0 + 1, x1, y1 + 1, c);
        } else {
            self.line(x0 + 1, y0, x1 + 1, y1, c);
        }
    }
    fn hline(&mut self, x0: i32, x1: i32, y: i32, c: [u8; 3]) {
        for x in x0..=x1 {
            self.set(x, y, c);
        }
    }
    fn vline(&mut self, x: i32, y0: i32, y1: i32, c: [u8; 3]) {
        for y in y0..=y1 {
            self.set(x, y, c);
        }
    }
    fn text(&mut self, x: i32, y: i32, s: &str, c: [u8; 3]) {
        self.draw_text(x, y, s, c, glyph);
    }
    /// Text that keeps the lowercase SI prefixes and units (`ms`, `kHz`).
    fn label(&mut self, x: i32, y: i32, s: &str, c: [u8; 3]) {
        self.draw_text(x, y, s, c, |ch| {
            lower_glyph(ch).unwrap_or_else(|| glyph(ch))
        });
    }
    fn draw_text(
        &mut self,
        x: i32,
        y: i32,
        s: &str,
        c: [u8; 3],
        glyph: impl Fn(char) -> [&'static str; 5],
    ) {
        let mut cx = x;
        for ch in s.chars() {
            let g = glyph(ch);
            for (row, bits) in g.iter().enumerate() {
                for col in 0..3 {
                    if bits.as_bytes()[col] == b'#' {
                        for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            self.set(cx + col as i32 * 2 + ox, y + row as i32 * 2 + oy, c);
                        }
                    }
                }
            }
            cx += CHAR_W;
        }
    }
    fn png(&self) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, self.w as u32, self.h as u32);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            let mut wr = enc.write_header().map_err(|e| e.to_string())?;
            wr.write_image_data(&self.px).map_err(|e| e.to_string())?;
        }
        Ok(out)
    }
}

const CHAR_W: i32 = 8;
const CHAR_H: i32 = 10;

fn text_width(s: &str) -> i32 {
    s.chars().count() as i32 * CHAR_W
}

/// The lowercase letters tick labels need: SI prefixes (`m` milli against
/// `M` mega) and the units `s`, `Hz` and `dB`.
fn lower_glyph(c: char) -> Option<[&'static str; 5]> {
    Some(match c {
        'f' => [".##", "#..", "###", "#..", "#.."],
        'p' => ["...", "##.", "#.#", "##.", "#.."],
        'n' => ["...", "##.", "#.#", "#.#", "#.#"],
        'µ' => ["...", "#.#", "#.#", "###", "#.."],
        'm' => ["...", "##.", "###", "#.#", "#.#"],
        'k' => ["#..", "#..", "#.#", "##.", "#.#"],
        's' => ["...", "...", ".##", ".#.", "##."],
        'z' => ["...", "###", "..#", ".#.", "###"],
        'd' => ["..#", "..#", ".##", "#.#", ".##"],
        _ => return None,
    })
}

fn glyph(c: char) -> [&'static str; 5] {
    match c.to_ascii_uppercase() {
        '0' => ["###", "#.#", "#.#", "#.#", "###"],
        '1' => [".#.", "##.", ".#.", ".#.", "###"],
        '2' => ["###", "..#", "###", "#..", "###"],
        '3' => ["###", "..#", "###", "..#", "###"],
        '4' => ["#.#", "#.#", "###", "..#", "..#"],
        '5' => ["###", "#..", "###", "..#", "###"],
        '6' => ["###", "#..", "###", "#.#", "###"],
        '7' => ["###", "..#", "..#", "..#", "..#"],
        '8' => ["###", "#.#", "###", "#.#", "###"],
        '9' => ["###", "#.#", "###", "..#", "###"],
        'A' => [".#.", "#.#", "###", "#.#", "#.#"],
        'B' => ["##.", "#.#", "##.", "#.#", "##."],
        'C' => [".##", "#..", "#..", "#..", ".##"],
        'D' => ["##.", "#.#", "#.#", "#.#", "##."],
        'E' => ["###", "#..", "##.", "#..", "###"],
        'F' => ["###", "#..", "##.", "#..", "#.."],
        'G' => [".##", "#..", "#.#", "#.#", ".##"],
        'H' => ["#.#", "#.#", "###", "#.#", "#.#"],
        'I' => ["###", ".#.", ".#.", ".#.", "###"],
        'J' => ["..#", "..#", "..#", "#.#", ".#."],
        'K' => ["#.#", "#.#", "##.", "#.#", "#.#"],
        'L' => ["#..", "#..", "#..", "#..", "###"],
        'M' => ["#.#", "###", "###", "#.#", "#.#"],
        'N' => ["##.", "#.#", "#.#", "#.#", "#.#"],
        'O' => [".#.", "#.#", "#.#", "#.#", ".#."],
        'P' => ["##.", "#.#", "##.", "#..", "#.."],
        'Q' => [".#.", "#.#", "#.#", "##.", ".##"],
        'R' => ["##.", "#.#", "##.", "#.#", "#.#"],
        'S' => [".##", "#..", ".#.", "..#", "##."],
        'T' => ["###", ".#.", ".#.", ".#.", ".#."],
        'U' => ["#.#", "#.#", "#.#", "#.#", "###"],
        'V' => ["#.#", "#.#", "#.#", "#.#", ".#."],
        'W' => ["#.#", "#.#", "###", "###", "#.#"],
        'X' => ["#.#", "#.#", ".#.", "#.#", "#.#"],
        'Y' => ["#.#", "#.#", ".#.", ".#.", ".#."],
        'Z' => ["###", "..#", ".#.", "#..", "###"],
        'µ' | 'Μ' => ["...", "#.#", "#.#", "##.", "#.."],
        '.' => ["...", "...", "...", "...", ".#."],
        ',' => ["...", "...", "...", ".#.", "#.."],
        ':' => ["...", ".#.", "...", ".#.", "..."],
        '-' => ["...", "...", "###", "...", "..."],
        '+' => ["...", ".#.", "###", ".#.", "..."],
        '=' => ["...", "###", "...", "###", "..."],
        '_' => ["...", "...", "...", "...", "###"],
        '(' => [".#.", "#..", "#..", "#..", ".#."],
        ')' => [".#.", "..#", "..#", "..#", ".#."],
        '[' => ["##.", "#..", "#..", "#..", "##."],
        ']' => [".##", "..#", "..#", "..#", ".##"],
        '/' => ["..#", "..#", ".#.", "#..", "#.."],
        '%' => ["#.#", "..#", ".#.", "#..", "#.#"],
        '*' => ["#.#", ".#.", "#.#", "...", "..."],
        '°' => [".#.", "#.#", ".#.", "...", "..."],
        '#' => ["#.#", "###", "#.#", "###", "#.#"],
        '\'' => [".#.", ".#.", "...", "...", "..."],
        '"' => ["#.#", "#.#", "...", "...", "..."],
        '<' => ["..#", ".#.", "#..", ".#.", "..#"],
        '>' => ["#..", ".#.", "..#", ".#.", "#.."],
        '|' => [".#.", ".#.", ".#.", ".#.", ".#."],
        ' ' => ["...", "...", "...", "...", "..."],
        _ => ["###", "..#", ".##", "...", ".#."],
    }
}

/// Engineering notation with SPICE suffixes (`2.5U`, `10K`, `1MEG`).
pub fn eng(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return if v == 0.0 { "0".into() } else { format!("{v}") };
    }
    let e = (v.abs().log10() / 3.0).floor() as i32 * 3;
    let e = e.clamp(-15, 12);
    let m = v / 10f64.powi(e);
    let suffix = match e {
        -15 => "F",
        -12 => "P",
        -9 => "N",
        -6 => "U",
        -3 => "M",
        0 => "",
        3 => "K",
        6 => "MEG",
        9 => "G",
        _ => "T",
    };
    let mut s = format!("{m:.3}");
    while s.contains('.') && (s.ends_with('0') || s.ends_with('.')) {
        s.pop();
    }
    format!("{s}{suffix}")
}

/// A tick label: SI prefix and unit (`2.5ms`, `10kHz`, `-500mV`). dB and
/// degrees take no prefix.
pub fn si(v: f64, unit: &str) -> String {
    let trim = |mut s: String| {
        while s.contains('.') && (s.ends_with('0') || s.ends_with('.')) {
            s.pop();
        }
        if s == "-0" { "0".to_string() } else { s }
    };
    if !v.is_finite() {
        return format!("{v}");
    }
    if v == 0.0 || matches!(unit, "dB" | "°" | "°C") {
        return format!("{}{unit}", trim(format!("{v:.3}")));
    }
    let e = ((v.abs().log10() / 3.0).floor() as i32 * 3).clamp(-15, 12);
    let prefix = match e {
        -15 => "f",
        -12 => "p",
        -9 => "n",
        -6 => "µ",
        -3 => "m",
        0 => "",
        3 => "k",
        6 => "M",
        9 => "G",
        _ => "T",
    };
    format!(
        "{}{prefix}{unit}",
        trim(format!("{:.3}", v / 10f64.powi(e)))
    )
}

/// The unit of values of this kind ("" when it has none, or it's unknown).
fn unit_of(kind: &tspice_wave::dataset::VarKind) -> &'static str {
    use tspice_wave::dataset::VarKind as K;
    match kind {
        K::Time => "s",
        K::Frequency => "Hz",
        K::Voltage => "V",
        K::Current | K::DeviceCurrent | K::SubcktCurrent => "A",
        K::Temperature => "°C",
        _ => "",
    }
}

fn nice_step(range: f64, target: usize) -> f64 {
    let raw = range / target.max(1) as f64;
    if raw <= 0.0 || !raw.is_finite() {
        return 1.0;
    }
    let p = 10f64.powf(raw.log10().floor());
    let f = raw / p;
    let n = if f < 1.5 {
        1.0
    } else if f < 3.5 {
        2.0
    } else if f < 7.5 {
        5.0
    } else {
        10.0
    };
    n * p
}

fn ticks(lo: f64, hi: f64, target: usize) -> Vec<f64> {
    let step = nice_step(hi - lo, target);
    let mut v = (lo / step).ceil() * step;
    let mut out = Vec::new();
    while v <= hi + step * 1e-9 && out.len() < 50 {
        out.push(if v.abs() < step * 1e-9 { 0.0 } else { v });
        v += step;
    }
    out
}

struct Trace {
    label: String,
    unit: &'static str,
    x: Vec<f64>,
    y: Vec<f64>,
}

/// Render the requested signals as a PNG line plot.
pub fn render_png(res: &Results, req: &PlotRequest) -> Result<Vec<u8>, String> {
    let ds = &res.main;
    if req.signals.is_empty() {
        return Err("'signals' must name at least one signal".into());
    }
    let w = req.width.clamp(160, 4096);
    let h = req.height.clamp(120, 4096);
    let steps: Vec<usize> = match &req.steps {
        Some(v) if !v.is_empty() => v.clone(),
        _ => (0..ds.runs.len()).collect(),
    };
    let complex = ds.is_complex();
    let mut traces = Vec::new();
    let mut missing = Vec::new();
    for s in &req.signals {
        let Some(vi) = ds.var_index(s).or_else(|| ds.var_index(&format!("V({s})"))) else {
            missing.push(s.clone());
            continue;
        };
        for &k in &steps {
            let Some(run) = ds.runs.get(k) else {
                return Err(format!("step {k} out of range ({} steps)", ds.runs.len()));
            };
            let x = run.axis();
            let y: Vec<f64> = if complex {
                run.columns
                    .complex(vi)
                    .iter()
                    .map(|z| match req.complex_part {
                        ComplexPart::Db => 20.0 * z.norm().log10(),
                        ComplexPart::Mag => z.norm(),
                        ComplexPart::Phase => z.arg().to_degrees(),
                        ComplexPart::Real => z.re,
                        ComplexPart::Imag => z.im,
                    })
                    .collect()
            } else {
                run.columns.real(vi)
            };
            let (x, y): (Vec<f64>, Vec<f64>) = x
                .into_iter()
                .zip(y)
                .filter(|(x, _)| {
                    req.x_min.is_none_or(|a| *x >= a) && req.x_max.is_none_or(|b| *x <= b)
                })
                .unzip();
            let mut label = ds.variables[vi].name.clone();
            if steps.len() > 1 {
                let p: Vec<String> = run
                    .params
                    .iter()
                    .map(|(n, v)| format!("{n}={}", eng(*v)))
                    .collect();
                label += &if p.is_empty() {
                    format!(" #{k}")
                } else {
                    format!(" {}", p.join(" "))
                };
            }
            traces.push(Trace {
                label,
                unit: unit_of(&ds.variables[vi].kind),
                x,
                y,
            });
        }
    }
    if traces.is_empty() {
        return Err(format!("no such signals: {}", missing.join(", ")));
    }
    let fin = |v: &f64| v.is_finite();
    let xs = traces.iter().flat_map(|t| t.x.iter().copied()).filter(fin);
    let (mut x0, mut x1) = xs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
        (a.min(v), b.max(v))
    });
    let ys = traces.iter().flat_map(|t| t.y.iter().copied()).filter(fin);
    let (mut y0, mut y1) = ys.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
        (a.min(v), b.max(v))
    });
    if !x0.is_finite() || !y0.is_finite() {
        return Err("no finite data points in range".into());
    }
    let log_x = req.log_x.unwrap_or(
        matches!(
            ds.analysis,
            tspice_wave::dataset::AnalysisKind::Ac | tspice_wave::dataset::AnalysisKind::Noise
        ) && x0 > 0.0
            && x1 / x0 > 50.0,
    ) && x0 > 0.0;
    if x1 <= x0 {
        x1 = x0 + 1.0;
        x0 -= 1.0;
    }
    if y1 - y0 <= 1e-12 * y1.abs().max(1e-300) {
        let d = if y0 == 0.0 { 1.0 } else { y0.abs() * 0.1 };
        y0 -= d;
        y1 += d;
    } else {
        let pad = (y1 - y0) * 0.05;
        y0 -= pad;
        y1 += pad;
    }
    let mut c = Canvas::new(w, h);
    let black = [0, 0, 0];
    let grid = [225, 225, 225];
    let left = 10 + text_width("-000.000mV");
    let right = w as i32 - 16;
    let legend_rows = {
        let mut rows = 1;
        let mut cx = left;
        for t in &traces {
            let tw = 24 + text_width(&t.label) + 16;
            if cx + tw > right && cx > left {
                rows += 1;
                cx = left;
            }
            cx += tw;
        }
        rows
    };
    let top = 8 + if req.title.is_some() { CHAR_H + 8 } else { 0 } + legend_rows * (CHAR_H + 6) + 4;
    let bottom = h as i32 - (CHAR_H + 20) - (CHAR_H + 6);
    if bottom - top < 40 || right - left < 60 {
        return Err("plot area too small; increase width/height".into());
    }
    let (lx0, lx1) = if log_x {
        (x0.log10(), x1.log10())
    } else {
        (x0, x1)
    };
    let px = |x: f64| -> f64 {
        let v = if log_x { x.max(1e-300).log10() } else { x };
        left as f64 + (v - lx0) / (lx1 - lx0) * (right - left) as f64
    };
    let py = |y: f64| -> f64 { bottom as f64 - (y - y0) / (y1 - y0) * (bottom - top) as f64 };
    // Units: the x axis's, and the traces' when they share one.
    let xunit = ds.variables.first().map_or("", |v| unit_of(&v.kind));
    let base = traces[0].unit;
    let base = if traces.iter().all(|t| t.unit == base) {
        base
    } else {
        ""
    };
    let yunit = match (complex, req.complex_part) {
        (true, ComplexPart::Db) => "dB",
        (true, ComplexPart::Phase) => "°",
        _ => base,
    };
    // grid + tick labels
    for t in ticks(y0, y1, ((bottom - top) / 60).max(2) as usize) {
        let y = py(t).round() as i32;
        c.hline(left, right, y, grid);
        let s = si(t, yunit);
        c.label(left - 6 - text_width(&s), y - CHAR_H / 2, &s, black);
    }
    let xticks: Vec<f64> = if log_x {
        let mut v = Vec::new();
        let mut d = 10f64.powf(lx0.floor());
        while d <= x1 * 1.0001 {
            if d >= x0 * 0.9999 {
                v.push(d);
            }
            d *= 10.0;
        }
        if v.len() < 2 { ticks(x0, x1, 5) } else { v }
    } else {
        ticks(x0, x1, ((right - left) / 110).max(2) as usize)
    };
    for t in xticks {
        let x = px(t).round() as i32;
        c.vline(x, top, bottom, grid);
        let s = si(t, xunit);
        let tx = (x - text_width(&s) / 2).clamp(0, (w as i32 - text_width(&s)).max(0));
        c.label(tx, bottom + 6, &s, black);
    }
    // frame
    c.hline(left, right, top, black);
    c.hline(left, right, bottom, black);
    c.vline(left, top, bottom, black);
    c.vline(right, top, bottom, black);
    // axis name
    let xname = res.x_name();
    c.text(
        (left + right) / 2 - text_width(&xname) / 2,
        h as i32 - CHAR_H - 6,
        &xname,
        black,
    );
    // title
    let mut ty = 8;
    if let Some(t) = &req.title {
        c.text(left, ty, t, black);
        ty += CHAR_H + 8;
    }
    // legend
    let mut cx = left;
    for (k, t) in traces.iter().enumerate() {
        let col = PALETTE[k % PALETTE.len()];
        let tw = 24 + text_width(&t.label) + 16;
        if cx + tw > right && cx > left {
            cx = left;
            ty += CHAR_H + 6;
        }
        c.thick_line(cx, ty + CHAR_H / 2, cx + 18, ty + CHAR_H / 2, col);
        c.text(cx + 24, ty, &t.label, black);
        cx += tw;
    }
    // traces, clipped to the plot area
    let clip_y = |y: f64| y.clamp(top as f64 - 2.0, bottom as f64 + 2.0).round() as i32;
    for (k, t) in traces.iter().enumerate() {
        let col = PALETTE[k % PALETTE.len()];
        let mut prev: Option<(i32, i32)> = None;
        for (x, y) in t.x.iter().zip(&t.y) {
            if !x.is_finite() || !y.is_finite() {
                prev = None;
                continue;
            }
            let p = (px(*x).round() as i32, clip_y(py(*y)));
            if let Some(q) = prev {
                if q != p {
                    c.thick_line(q.0, q.1, p.0, p.1, col);
                }
            } else {
                c.set(p.0, p.1, col);
            }
            prev = Some(p);
        }
    }
    c.png()
}

/// Standard base64 (RFC 4648, with padding).
pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for ch in data.chunks(3) {
        let b = [ch[0], *ch.get(1).unwrap_or(&0), *ch.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if ch.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        s.push(if ch.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use tspice_wave::dataset::{AnalysisKind, Columns, Dataset, Run, VarKind, Variable};

    #[test]
    fn eng_format() {
        assert_eq!(eng(0.0025), "2.5M");
        assert_eq!(eng(1e6), "1MEG");
        assert_eq!(eng(-1.5e-6), "-1.5U");
        assert_eq!(eng(100.0), "100");
        assert_eq!(si(0.0025, "s"), "2.5ms");
        assert_eq!(si(1e4, "Hz"), "10kHz");
        assert_eq!(si(1e6, "Hz"), "1MHz");
        assert_eq!(si(-0.5, "V"), "-500mV");
        assert_eq!(si(1.5e-6, "A"), "1.5µA");
        assert_eq!(si(0.0, "V"), "0V");
        assert_eq!(si(2.0, ""), "2");
        assert_eq!(si(-3.0, "dB"), "-3dB");
        assert_eq!(si(-45.0, "°"), "-45°");
        assert_eq!(si(1500.0, "dB"), "1500dB");
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
    }

    #[test]
    fn renders_png() {
        let t: Vec<f64> = (0..2000).map(|i| i as f64 * 1e-6).collect();
        let y: Vec<f64> = t.iter().map(|t| (t * 5e3).sin()).collect();
        let ds = Dataset {
            title: "x".into(),
            analysis: AnalysisKind::Transient,
            variables: vec![
                Variable {
                    name: "time".into(),
                    kind: VarKind::Time,
                },
                Variable {
                    name: "V(out)".into(),
                    kind: VarKind::Voltage,
                },
            ],
            runs: vec![Run {
                params: vec![],
                columns: Columns::Real(vec![t, y]),
                digital: Vec::new(),
            }],
            meta: vec![],
        };
        let r = Results::from_run(None, ds, None, None, true);
        let png = render_png(
            &r,
            &PlotRequest {
                signals: vec!["V(out)".into()],
                title: Some("Sine test".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(&png[1..4], b"PNG");
        assert!(png.len() > 1000 && png.len() < 200_000, "{}", png.len());
        assert!(render_png(&r, &PlotRequest::default()).is_err());
    }
}
