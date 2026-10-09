//! LTspice `.raw` waveform files: reader and LTspice-compatible writer.
//!
//! Layout facts are oracle-confirmed; see `re/docs/formats/raw.md` §0.
//!
//! - Binary files: UTF-16LE header with LF line ends, then little-endian data.
//!   Real data: variable 0 is float64 and the others float32, unless `Flags`
//!   contains `double` (all float64). Complex data: complex128 for every variable.
//! - ASCII files (`Values:`): 8-bit header and body with CRLF line ends.
//! - `fastaccess`: column-major storage of the same values.
//! - `stepped`: runs are concatenated; a run starts where the axis returns to
//!   its first value. Stepped `.op` plots have one point per run.
//! - `Offset:` is the transient start-of-saving time; stored times are relative to it.

use crate::cfmt;
use crate::dataset::{AnalysisKind, Columns, Dataset, Run, VarKind, Variable};
use num_complex::Complex64;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum RawError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("no `Binary:` or `Values:` line found in the header")]
    NoDataMarker,
    #[error("missing header field `{0}`")]
    MissingField(&'static str),
    #[error("bad header field `{field}`: {value:?}")]
    BadField { field: &'static str, value: String },
    #[error("bad ASCII value {0:?}")]
    BadValue(String),
    #[error("unknown plot {0:?}")]
    UnknownPlot(String),
}

/// Text encoding of a raw-file header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawEncoding {
    Utf16Le,
    Latin1,
}

/// Everything in a `.raw` header, plus decoding diagnostics.
#[derive(Debug, Clone, PartialEq)]
pub struct RawHeader {
    pub title: String,
    pub date: String,
    pub plotname: String,
    pub flags: Vec<String>,
    pub n_vars: usize,
    pub n_points: usize,
    pub offset: f64,
    pub command: String,
    pub output: Option<String>,
    pub backannotation: Vec<String>,
    /// Fourth `Variables:` column: (vector, alias), e.g. (`Ix(u1:p)`,
    /// `Ix(u1:in+)`) for a schematic instance with symbol pin names.
    pub aliases: Vec<(String, String)>,
    /// Raw `Variables:` triples (index order): name and type string.
    pub var_types: Vec<String>,
    /// Header keys we don't interpret.
    pub extra: Vec<(String, String)>,
    pub encoding: RawEncoding,
    pub binary: bool,
    /// Byte offset where the data section starts.
    pub data_offset: usize,
}

impl RawHeader {
    pub fn has_flag(&self, f: &str) -> bool {
        self.flags.iter().any(|x| x.eq_ignore_ascii_case(f))
    }
}

/// A decoded `.raw` file.
#[derive(Debug, Clone, PartialEq)]
pub struct RawFile {
    pub header: RawHeader,
    pub dataset: Dataset,
    /// Indices (over the whole file) of transient points whose stored time had the sign bit set.
    pub negative_time_points: Vec<usize>,
    pub warnings: Vec<String>,
}

pub fn read_raw_file(path: impl AsRef<Path>) -> Result<RawFile, RawError> {
    let bytes = std::fs::read(path)?;
    read_raw(&bytes)
}

/// Decode a `.raw` file from memory.
pub fn read_raw(bytes: &[u8]) -> Result<RawFile, RawError> {
    let (h, variables, mut warnings) = read_header(bytes)?;
    let (encoding, binary, data_offset) = (h.encoding, h.binary, h.data_offset);
    let nv = h.n_vars;
    let complex = h.has_flag("complex");
    let body = &bytes[data_offset.min(bytes.len())..];

    // ---- decode data into one long column set
    let mut cols = if binary {
        decode_binary(body, &h, &mut warnings)
    } else {
        decode_ascii(body, encoding, nv, complex, &mut warnings)?
    };

    let analysis = analysis_of(&h, &variables)?;

    // ---- transient time quirks: sign bit, Offset
    let mut negative_time_points = Vec::new();
    if let Columns::Real(c) = &mut cols
        && variables.first().is_some_and(|v| v.kind == VarKind::Time)
    {
        for (i, t) in c[0].iter_mut().enumerate() {
            if *t < 0.0 {
                negative_time_points.push(i);
            }
            *t = t.abs() + h.offset;
        }
    }

    // ---- split into runs
    let stepped = h.has_flag("stepped");
    let runs = split_runs(cols, stepped, analysis, &variables);
    let meta = header_meta(&h, &variables);
    let dataset = Dataset {
        title: h.title.clone(),
        analysis,
        variables,
        runs,
        meta,
    };
    Ok(RawFile {
        header: h,
        dataset,
        negative_time_points,
        warnings,
    })
}

/// The analysis a header describes (from the plot name, else guessed from the variables).
pub fn analysis_of(h: &RawHeader, variables: &[Variable]) -> Result<AnalysisKind, RawError> {
    AnalysisKind::from_plotname(&h.plotname)
        .or_else(|| guess_analysis(variables, h.has_flag("complex")))
        .ok_or_else(|| RawError::UnknownPlot(h.plotname.clone()))
}

/// `Dataset::meta` entries for a header.
pub fn header_meta(h: &RawHeader, variables: &[Variable]) -> Vec<(String, String)> {
    let mut meta = vec![
        ("Plotname".to_string(), h.plotname.clone()),
        ("Flags".to_string(), h.flags.join(" ")),
        ("Date".to_string(), h.date.clone()),
        ("Command".to_string(), h.command.clone()),
        ("Offset".to_string(), cfmt::exp(h.offset, 16)),
    ];
    if let Some(o) = &h.output {
        meta.push(("Output".to_string(), o.clone()));
    }
    for b in &h.backannotation {
        meta.push(("Backannotation".to_string(), b.clone()));
    }
    for (v, a) in &h.aliases {
        meta.push(("Alias".to_string(), format!("{v}\t{a}")));
    }
    if h.var_types
        .iter()
        .zip(variables)
        .any(|(t, v)| v.kind.raw_type_name() != t.to_ascii_lowercase())
    {
        meta.push(("VarTypes".to_string(), h.var_types.join("\t")));
    }
    meta.extend(h.extra.iter().cloned());
    meta
}

/// Parse only the header of a `.raw` file: fields, variables and the data
/// offset (plus warnings). The data section is not touched.
pub fn read_header(bytes: &[u8]) -> Result<(RawHeader, Vec<Variable>, Vec<String>), RawError> {
    let (lines, encoding, binary, data_offset) = split_header(bytes)?;
    let mut warnings = Vec::new();
    let mut h = RawHeader {
        title: String::new(),
        date: String::new(),
        plotname: String::new(),
        flags: Vec::new(),
        n_vars: 0,
        n_points: 0,
        offset: 0.0,
        command: String::new(),
        output: None,
        backannotation: Vec::new(),
        var_types: Vec::new(),
        aliases: Vec::new(),
        extra: Vec::new(),
        encoding,
        binary,
        data_offset,
    };
    let mut variables = Vec::new();
    let mut in_vars = false;
    let mut have_vars = false;
    let mut have_points = false;
    for line in &lines {
        if in_vars && (line.starts_with('\t') || line.starts_with(' ')) && !line.trim().is_empty() {
            let toks: Vec<&str> = if line.contains('\t') {
                line.split('\t')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect()
            } else {
                line.split_whitespace().collect()
            };
            if toks.len() >= 2 {
                let ty = toks.get(2).copied().unwrap_or("").to_string();
                if let Some(a) = toks.get(3) {
                    h.aliases.push((toks[1].to_string(), a.to_string()));
                }
                variables.push(Variable {
                    name: toks[1].to_string(),
                    kind: VarKind::from_raw_type_name(&ty),
                });
                h.var_types.push(ty);
            }
            continue;
        }
        in_vars = false;
        let Some((key, val)) = line.split_once(':') else {
            continue;
        };
        let val = val.trim();
        match key.trim().to_ascii_lowercase().as_str() {
            "title" => h.title = val.to_string(),
            "date" => h.date = val.to_string(),
            "plotname" => h.plotname = val.to_string(),
            "output" => h.output = Some(val.to_string()),
            "flags" => {
                h.flags = val
                    .split_whitespace()
                    .map(|s| s.to_ascii_lowercase())
                    .collect()
            }
            "no. variables" => {
                h.n_vars = val.parse().map_err(|_| RawError::BadField {
                    field: "No. Variables",
                    value: val.into(),
                })?;
                have_vars = true;
            }
            "no. points" => {
                h.n_points = val.parse().map_err(|_| RawError::BadField {
                    field: "No. Points",
                    value: val.into(),
                })?;
                have_points = true;
            }
            "offset" => {
                h.offset = val.parse().map_err(|_| RawError::BadField {
                    field: "Offset",
                    value: val.into(),
                })?;
            }
            "command" => h.command = val.to_string(),
            "backannotation" => h.backannotation.push(val.to_string()),
            "variables" => in_vars = true,
            _ => h.extra.push((key.trim().to_string(), val.to_string())),
        }
    }
    if !have_vars {
        return Err(RawError::MissingField("No. Variables"));
    }
    if !have_points {
        return Err(RawError::MissingField("No. Points"));
    }
    if variables.len() != h.n_vars {
        warnings.push(format!(
            "header says {} variables, found {}",
            h.n_vars,
            variables.len()
        ));
        h.n_vars = variables.len();
    }
    Ok((h, variables, warnings))
}

fn guess_analysis(vars: &[Variable], complex: bool) -> Option<AnalysisKind> {
    match vars.first()?.kind {
        VarKind::Time => Some(AnalysisKind::Transient),
        VarKind::Frequency if complex => Some(AnalysisKind::Ac),
        VarKind::Frequency => Some(AnalysisKind::Noise),
        _ => Some(AnalysisKind::DcSweep),
    }
}

/// Returns (header lines without line ends, encoding, is_binary, data offset).
fn split_header(bytes: &[u8]) -> Result<(Vec<String>, RawEncoding, bool, usize), RawError> {
    let utf16 = (bytes.len() > 1 && bytes[1] == 0) || bytes.starts_with(&[0xFF, 0xFE]);
    let mut lines = Vec::new();
    if utf16 {
        let mut pos = if bytes.starts_with(&[0xFF, 0xFE]) {
            2
        } else {
            0
        };
        let mut units: Vec<u16> = Vec::new();
        while pos + 1 < bytes.len() {
            let u = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]);
            pos += 2;
            if u == u16::from(b'\n') {
                let mut line = String::from_utf16_lossy(&units);
                if line.ends_with('\r') {
                    line.pop();
                }
                units.clear();
                if let Some(bin) = marker(&line) {
                    return Ok((lines, RawEncoding::Utf16Le, bin, pos));
                }
                lines.push(line);
            } else {
                units.push(u);
            }
        }
    } else {
        let mut start = 0;
        while let Some(nl) = bytes[start..].iter().position(|&b| b == b'\n') {
            let raw = &bytes[start..start + nl];
            let raw = raw.strip_suffix(b"\r").unwrap_or(raw);
            let line: String = raw.iter().map(|&b| b as char).collect();
            start += nl + 1;
            if let Some(bin) = marker(&line) {
                return Ok((lines, RawEncoding::Latin1, bin, start));
            }
            lines.push(line);
        }
    }
    Err(RawError::NoDataMarker)
}

fn marker(line: &str) -> Option<bool> {
    let t = line.trim().to_ascii_lowercase();
    match t.as_str() {
        "binary:" => Some(true),
        "values:" => Some(false),
        _ => None,
    }
}

fn decode_binary(body: &[u8], h: &RawHeader, warnings: &mut Vec<String>) -> Columns {
    let nv = h.n_vars;
    let complex = h.has_flag("complex");
    let double = h.has_flag("double");
    let fast = h.has_flag("fastaccess");
    // per-variable byte widths
    let widths: Vec<usize> = (0..nv)
        .map(|v| {
            if complex {
                16
            } else if double || v == 0 {
                8
            } else {
                4
            }
        })
        .collect();
    let mut rec: usize = widths.iter().sum();
    let mut widths = widths;
    let mut npts = h.n_points;
    if rec > 0
        && rec * npts != body.len()
        && !complex
        && !double
        && nv > 0
        && 8 * nv * npts == body.len()
    {
        // all-double file without the flag (ngspice style)
        warnings.push("data size matches all-float64 records; assuming double".into());
        widths = vec![8; nv];
        rec = 8 * nv;
    }
    if rec > 0 && rec * npts > body.len() {
        let avail = body.len() / rec;
        warnings.push(format!(
            "data has {} complete points, header says {}",
            avail, npts
        ));
        npts = avail;
    }
    let rd = |off: usize, w: usize| -> f64 {
        if w == 8 {
            f64::from_le_bytes(body[off..off + 8].try_into().expect("8 bytes"))
        } else {
            f64::from(f32::from_le_bytes(
                body[off..off + 4].try_into().expect("4 bytes"),
            ))
        }
    };
    if complex {
        let mut cols = vec![Vec::with_capacity(npts); nv];
        for (v, col) in cols.iter_mut().enumerate() {
            for p in 0..npts {
                let off = if fast {
                    16 * (v * npts + p)
                } else {
                    p * rec + 16 * v
                };
                col.push(Complex64::new(rd(off, 8), rd(off + 8, 8)));
            }
        }
        return Columns::Complex(cols);
    }
    let mut cols = vec![Vec::with_capacity(npts); nv];
    if fast {
        let mut off = 0;
        for (v, col) in cols.iter_mut().enumerate() {
            let w = widths[v];
            for p in 0..npts {
                col.push(rd(off + p * w, w));
            }
            off += w * npts;
        }
    } else {
        let mut offs = Vec::with_capacity(nv);
        let mut o = 0;
        for &w in &widths {
            offs.push(o);
            o += w;
        }
        for p in 0..npts {
            let base = p * rec;
            for v in 0..nv {
                cols[v].push(rd(base + offs[v], widths[v]));
            }
        }
    }
    Columns::Real(cols)
}

fn decode_ascii(
    body: &[u8],
    enc: RawEncoding,
    nv: usize,
    complex: bool,
    warnings: &mut Vec<String>,
) -> Result<Columns, RawError> {
    let text: String = match enc {
        RawEncoding::Utf16Le => {
            let units: Vec<u16> = body
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c))
                .collect();
            String::from_utf16_lossy(&units)
        }
        RawEncoding::Latin1 => body.iter().map(|&b| b as char).collect(),
    };
    let mut toks = text.split_ascii_whitespace();
    let parse = |t: &str| -> Result<f64, RawError> {
        t.parse::<f64>().map_err(|_| RawError::BadValue(t.into()))
    };
    if complex {
        let mut cols: Vec<Vec<Complex64>> = vec![Vec::new(); nv];
        'outer: while toks.next().is_some() {
            let mut row = Vec::with_capacity(nv);
            for _ in 0..nv {
                let Some(t) = toks.next() else {
                    warnings.push("truncated ASCII point".into());
                    break 'outer;
                };
                let (re, im) = t.split_once(',').unwrap_or((t, "0"));
                row.push(Complex64::new(parse(re)?, parse(im)?));
            }
            for (c, z) in cols.iter_mut().zip(row) {
                c.push(z);
            }
        }
        Ok(Columns::Complex(cols))
    } else {
        let mut cols: Vec<Vec<f64>> = vec![Vec::new(); nv];
        'outer: while toks.next().is_some() {
            let mut row = Vec::with_capacity(nv);
            for _ in 0..nv {
                let Some(t) = toks.next() else {
                    warnings.push("truncated ASCII point".into());
                    break 'outer;
                };
                // tolerate "re,im" in a real file
                let t = t.split(',').next().unwrap_or(t);
                row.push(parse(t)?);
            }
            for (c, x) in cols.iter_mut().zip(row) {
                c.push(x);
            }
        }
        Ok(Columns::Real(cols))
    }
}

/// Split one long column set into `.step` runs.
fn split_runs(cols: Columns, stepped: bool, analysis: AnalysisKind, vars: &[Variable]) -> Vec<Run> {
    let n = cols.len();
    if !stepped || n == 0 {
        return vec![Run {
            params: Vec::new(),
            columns: cols,
            digital: Vec::new(),
        }];
    }
    let axis = cols.real(0);
    // Stepped .op: one point per run, the axis is the step parameter.
    let per_point =
        analysis == AnalysisKind::Operating || analysis == AnalysisKind::TransferFunction;
    let mut starts = vec![0usize];
    if per_point {
        starts = (0..n).collect();
    } else {
        let first = axis[0];
        for i in 1..n {
            if axis[i] == first && axis[i - 1] != first {
                starts.push(i);
            }
        }
    }
    let param_axis = vars.first().is_some_and(|v| v.kind == VarKind::Param);
    let mut ends: Vec<usize> = starts[1..].to_vec();
    ends.push(n);
    starts
        .iter()
        .zip(ends)
        .map(|(&s, e)| {
            let params = if per_point && param_axis {
                vec![(vars[0].name.clone(), axis[s])]
            } else {
                Vec::new()
            };
            let columns = match &cols {
                Columns::Real(c) => Columns::Real(c.iter().map(|col| col[s..e].to_vec()).collect()),
                Columns::Complex(c) => {
                    Columns::Complex(c.iter().map(|col| col[s..e].to_vec()).collect())
                }
            };
            Run {
                params,
                columns,
                digital: Vec::new(),
            }
        })
        .collect()
}

/// Fill run parameters from the `.step` lines of an LTspice `.log`
/// (e.g. `.step r=1000 temp=0°`). Only applied when the counts match.
/// Returns true if the parameters were applied.
pub fn apply_log_steps(ds: &mut Dataset, log_text: &str) -> bool {
    let steps = parse_log_steps(log_text);
    if steps.len() != ds.runs.len() || steps.is_empty() {
        return false;
    }
    for (run, p) in ds.runs.iter_mut().zip(steps) {
        run.params = p;
    }
    true
}

/// Parse the `.step name=value ...` lines of an LTspice log, in order.
pub fn parse_log_steps(log_text: &str) -> Vec<Vec<(String, f64)>> {
    let mut out = Vec::new();
    for line in log_text.lines() {
        let Some(rest) = line.trim_start().strip_prefix(".step ") else {
            continue;
        };
        // skip echoed `.step` directives (a diagnostic's source line)
        if rest.split_whitespace().any(|t| !t.contains('=')) {
            continue;
        }
        let mut params = Vec::new();
        for tok in rest.split_whitespace() {
            if let Some((k, v)) = tok.split_once('=') {
                let num: String = v
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || "+-.eE".contains(*c))
                    .collect();
                if let Ok(x) = num.parse::<f64>() {
                    params.push((k.to_string(), x));
                }
            }
        }
        out.push(params);
    }
    out
}

// ------------------------------------------------------------------ writer

/// Raw data encoding to write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawFormat {
    Binary,
    Ascii,
}

#[derive(Debug, Clone)]
pub struct RawWriteOptions {
    pub format: RawFormat,
    /// Store dependent real variables as float64 (`double` flag). `None`:
    /// keep the dataset's own `Flags` (default float32, like LTspice without numdgt).
    pub double: Option<bool>,
    /// Column-major FastAccess layout (binary real data only).
    pub fastaccess: bool,
    /// Emit the `nocompression` flag (transient), like `.options plotwinsize=0`.
    pub nocompression: bool,
    /// Header overrides; defaults come from the dataset.
    pub date: Option<String>,
    pub command: Option<String>,
}

impl Default for RawWriteOptions {
    fn default() -> Self {
        RawWriteOptions {
            format: RawFormat::Binary,
            double: None,
            fastaccess: false,
            nocompression: true,
            date: None,
            command: None,
        }
    }
}

/// Current local time as a ctime-style string (`Wed Oct  7 03:53:01 2026`),
/// in the system time zone as LTspice prints it (`Start Time:`, `Date:`).
/// Falls back to UTC when the time zone can't be determined.
pub fn ctime_now() -> String {
    let now = jiff::Timestamp::now();
    let offset = jiff::tz::TimeZone::try_system()
        .map(|tz| tz.to_offset(now).seconds())
        .unwrap_or(0);
    ctime(now.as_second() + i64::from(offset))
}

/// Format seconds since the Unix epoch (UTC) the way C `ctime` does, without the newline.
pub fn ctime(secs: i64) -> String {
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // civil-from-days (Howard Hinnant's algorithm, public domain)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    if mo <= 2 {
        y += 1;
    }
    let wd = (days + 4).rem_euclid(7); // 1970-01-01 was a Thursday
    const WD: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MO: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{} {} {:>2} {:02}:{:02}:{:02} {}",
        WD[wd as usize],
        MO[(mo - 1) as usize],
        d,
        h,
        m,
        s,
        y
    )
}

/// Compute the `Flags:` words LTspice would write for this dataset.
pub fn raw_flags(ds: &Dataset, opts: &RawWriteOptions) -> Vec<&'static str> {
    let complex = ds.is_complex();
    let ds_flags = ds.meta_get("Flags").unwrap_or("").to_ascii_lowercase();
    let has = |w: &str| ds_flags.split_whitespace().any(|f| f == w);
    // complex data are always float64; LTspice still writes the flag (numdgt>6)
    let double = opts.double.unwrap_or_else(|| has("double"));
    let fast = opts.fastaccess && !complex && opts.format == RawFormat::Binary;
    let mut direction = None;
    let mut spacing = None;
    let axis_kind = matches!(
        ds.analysis,
        AnalysisKind::Transient | AnalysisKind::Ac | AnalysisKind::DcSweep | AnalysisKind::Noise
    );
    if axis_kind {
        let axis = ds.runs.first().map(|r| r.axis()).unwrap_or_default();
        // A read file keeps its direction (`.ac list` is "forward" whatever the order).
        let reverse = if has("forward") || has("reverse") {
            has("reverse")
        } else {
            axis.len() > 1 && axis[axis.len() - 1] < axis[0]
        };
        direction = Some(if reverse { "reverse" } else { "forward" });
        spacing = match ds.analysis {
            AnalysisKind::Ac | AnalysisKind::Noise => Some(if has("linear") {
                "linear"
            } else if has("log") || is_log_spaced(&axis) {
                "log"
            } else {
                "linear"
            }),
            // `.dc dec`/`.dc oct` sweeps are written as "log".
            AnalysisKind::DcSweep => Some(if has("log") { "log" } else { "linear" }),
            _ => None,
        };
    }
    let stepped = ds.runs.len() > 1 || has("stepped");
    let mut f = vec![if complex { "complex" } else { "real" }];
    if fast {
        // The FastAccess converter (legacy writer) uses a different word order:
        // `real forward [log|linear] double stepped nocompression fastaccess`.
        f.extend(direction);
        f.extend(spacing);
        if double {
            f.push("double");
        }
        if stepped {
            f.push("stepped");
        }
        if opts.nocompression {
            f.push("nocompression");
        }
        f.push("fastaccess");
    } else {
        // Simulator order: `real double forward [log|linear] nocompression stepped`.
        if double {
            f.push("double");
        }
        f.extend(direction);
        f.extend(spacing);
        if opts.nocompression {
            f.push("nocompression");
        }
        if stepped {
            f.push("stepped");
        }
    }
    f
}

fn is_log_spaced(axis: &[f64]) -> bool {
    if axis.len() < 3 || axis[0] <= 0.0 {
        return false;
    }
    let r1 = axis[1] / axis[0];
    let d1 = axis[1] - axis[0];
    let n = axis.len();
    let r2 = axis[n - 1] / axis[n - 2];
    let d2 = axis[n - 1] - axis[n - 2];
    (r1 - r2).abs() < 1e-6 * r1.abs() && (d1 - d2).abs() > 1e-6 * d1.abs()
}

/// Serialize a dataset as an LTspice `.raw` file.
pub fn write_raw(ds: &Dataset, opts: &RawWriteOptions) -> Vec<u8> {
    let complex = ds.is_complex();
    let flags = raw_flags(ds, opts);
    let double = flags.contains(&"double");
    let fast = flags.contains(&"fastaccess");
    let nv = ds.variables.len();
    let npts = ds.total_points();
    let offset: f64 = ds
        .meta_get("Offset")
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0.0);
    let plotname = ds
        .meta_get("Plotname")
        .map(str::to_string)
        .unwrap_or_else(|| ds.analysis.plotname().to_string());
    let date = opts
        .date
        .clone()
        .or_else(|| ds.meta_get("Date").map(str::to_string))
        .unwrap_or_else(ctime_now);
    let command = opts
        .command
        .clone()
        .or_else(|| {
            ds.meta_get("Command")
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "Linear Technology Corporation LTspice".to_string());
    let var_types: Vec<String> = match ds.meta_get("VarTypes") {
        Some(t) if t.split('\t').count() == nv => t.split('\t').map(str::to_string).collect(),
        _ => ds
            .variables
            .iter()
            .map(|v| v.kind.raw_type_name().to_string())
            .collect(),
    };

    let mut h = String::new();
    h += &format!("Title: {}\n", ds.title);
    h += &format!("Date: {}\n", date);
    h += &format!("Plotname: {}\n", plotname);
    if let Some(o) = ds.meta_get("Output") {
        h += &format!("Output: {}\n", o);
    }
    // a differential `.noise V(a,b)` output (LTspice writes it after Output)
    if let Some(o) = ds.meta_get("Output Reference") {
        h += &format!("Output Reference: {}\n", o);
    }
    h += &format!("Flags: {}\n", flags.join(" "));
    h += &format!("No. Variables: {}\n", nv);
    h += &format!("No. Points: {:>12}\n", npts);
    h += &format!("Offset: {}\n", cfmt::exp_width(offset, 25, 16));
    h += &format!("Command: {}\n", command);
    // `.options baudrate=` and `delay=` (eye diagram) add header lines after
    // Command (LTspice).
    for key in ["Baudrate", "Eye Diagram delay"] {
        if let Some(v) = ds.meta_get(key) {
            h += &format!("{key}: {v}\n");
        }
    }
    for (k, v) in &ds.meta {
        if k.eq_ignore_ascii_case("Backannotation") {
            h += &format!("Backannotation: {}\n", v);
        }
    }
    h += "Variables:\n";
    for (i, (v, t)) in ds.variables.iter().zip(&var_types).enumerate() {
        match ds.alias_of(&v.name) {
            Some(a) => h += &format!("\t{}\t{}\t{}\t{}\n", i, v.name, t, a),
            None => h += &format!("\t{}\t{}\t{}\n", i, v.name, t),
        }
    }

    let is_time = ds
        .variables
        .first()
        .is_some_and(|v| v.kind == VarKind::Time);
    let axis_val = |x: f64| if is_time { x - offset } else { x };

    match opts.format {
        RawFormat::Binary => {
            h += "Binary:\n";
            let mut out: Vec<u8> = h.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
            let rec = if complex {
                16 * nv
            } else if double {
                8 * nv
            } else {
                8 + 4 * nv.saturating_sub(1)
            };
            out.reserve(rec * npts);
            let put = |out: &mut Vec<u8>, v: usize, x: f64| {
                if v == 0 || double {
                    out.extend_from_slice(&x.to_le_bytes());
                } else {
                    out.extend_from_slice(&(x as f32).to_le_bytes());
                }
            };
            if fast {
                for v in 0..nv {
                    for run in &ds.runs {
                        if let Columns::Real(c) = &run.columns {
                            for &x in &c[v] {
                                put(&mut out, v, if v == 0 { axis_val(x) } else { x });
                            }
                        }
                    }
                }
            } else {
                for run in &ds.runs {
                    match &run.columns {
                        Columns::Real(c)
                            if c.len() == nv && c.iter().all(|c| c.len() == run.len()) =>
                        {
                            write_real_rows(&mut out, c, double, &axis_val);
                        }
                        Columns::Real(c) => {
                            for p in 0..run.len() {
                                for (v, col) in c.iter().enumerate() {
                                    put(
                                        &mut out,
                                        v,
                                        if v == 0 { axis_val(col[p]) } else { col[p] },
                                    );
                                }
                            }
                        }
                        Columns::Complex(c) => {
                            for p in 0..run.len() {
                                for col in c {
                                    out.extend_from_slice(&col[p].re.to_le_bytes());
                                    out.extend_from_slice(&col[p].im.to_le_bytes());
                                }
                            }
                        }
                    }
                }
            }
            out
        }
        RawFormat::Ascii => {
            h += "Values:\n";
            let mut s = h.replace('\n', "\r\n");
            let mut idx = 0usize;
            for run in &ds.runs {
                for p in 0..run.len() {
                    for v in 0..nv {
                        let val = match &run.columns {
                            Columns::Real(c) => {
                                let x = if v == 0 { axis_val(c[v][p]) } else { c[v][p] };
                                cfmt::exp(x, 15)
                            }
                            Columns::Complex(c) => {
                                format!(
                                    "{},{}",
                                    cfmt::exp(c[v][p].re, 15),
                                    cfmt::exp(c[v][p].im, 15)
                                )
                            }
                        };
                        if v == 0 {
                            s += &format!("{}\t\t{}\r\n", idx, val);
                        } else {
                            s += &format!("\t{}\r\n", val);
                        }
                    }
                    idx += 1;
                }
            }
            s.chars()
                .map(|c| {
                    if (c as u32) < 256 {
                        c as u32 as u8
                    } else {
                        b'?'
                    }
                })
                .collect()
        }
    }
}

/// Append the points of real columns as binary rows (the axis as f64, the
/// other values as f64 or f32), transposing a tile of points x variables at
/// a time: a row gathers one value from every column, which for thousands
/// of columns misses the cache on every value when done point by point.
#[allow(clippy::needless_range_loop)]
fn write_real_rows(out: &mut Vec<u8>, c: &[Vec<f64>], double: bool, axis_val: &dyn Fn(f64) -> f64) {
    let nv = c.len();
    let npts = c.first().map_or(0, Vec::len);
    if nv == 0 || npts == 0 {
        return;
    }
    let w = if double { 8 } else { 4 };
    // byte offset of each variable within a row
    let rec = 8 + w * (nv - 1);
    let base = out.len();
    out.resize(base + rec * npts, 0);
    let rows = &mut out[base..];
    const TP: usize = 64;
    const TV: usize = 256;
    for p0 in (0..npts).step_by(TP) {
        let p1 = (p0 + TP).min(npts);
        for p in p0..p1 {
            let o = p * rec;
            rows[o..o + 8].copy_from_slice(&axis_val(c[0][p]).to_le_bytes());
        }
        for v0 in (1..nv).step_by(TV) {
            let v1 = (v0 + TV).min(nv);
            for (v, col) in c.iter().enumerate().take(v1).skip(v0) {
                let off = 8 + w * (v - 1);
                for (p, &x) in col.iter().enumerate().take(p1).skip(p0) {
                    let o = p * rec + off;
                    if double {
                        rows[o..o + 8].copy_from_slice(&x.to_le_bytes());
                    } else {
                        rows[o..o + 4].copy_from_slice(&(x as f32).to_le_bytes());
                    }
                }
            }
        }
    }
}

pub fn write_raw_file(
    path: impl AsRef<Path>,
    ds: &Dataset,
    opts: &RawWriteOptions,
) -> Result<(), RawError> {
    std::fs::write(path, write_raw(ds, opts))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tran_ds(runs: usize) -> Dataset {
        let mk = |k: f64| {
            let t: Vec<f64> = (0..50).map(|i| i as f64 * 1e-5).collect();
            let v: Vec<f64> = t.iter().map(|t| k * (1.0 - (-t / 1e-4).exp())).collect();
            let i: Vec<f64> = v.iter().map(|v| v / 1e3).collect();
            Run {
                params: vec![("r".into(), k)],
                columns: Columns::Real(vec![t, v, i]),
                digital: Vec::new(),
            }
        };
        Dataset {
            title: "* test".into(),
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
                Variable {
                    name: "I(R1)".into(),
                    kind: VarKind::DeviceCurrent,
                },
            ],
            runs: (1..=runs).map(|k| mk(k as f64)).collect(),
            meta: vec![],
        }
    }

    fn assert_close(a: &Dataset, b: &Dataset, tol: f64) {
        assert_eq!(a.runs.len(), b.runs.len());
        for (ra, rb) in a.runs.iter().zip(&b.runs) {
            assert_eq!(ra.len(), rb.len());
            for v in 0..a.variables.len() {
                for (x, y) in ra.columns.complex(v).iter().zip(rb.columns.complex(v)) {
                    assert!((x - y).norm() <= tol * (1.0 + x.norm()), "{x} vs {y}");
                }
            }
        }
    }

    #[test]
    fn tiled_rows_match_point_by_point() {
        // 300 variables x 150 points: several tiles in both directions
        let nv = 300;
        let np = 150;
        let c: Vec<Vec<f64>> = (0..nv)
            .map(|v| (0..np).map(|p| (v * 1000 + p) as f64 * 1.000001).collect())
            .collect();
        for double in [false, true] {
            let mut want = Vec::new();
            for p in 0..np {
                for (v, col) in c.iter().enumerate() {
                    let x = if v == 0 { col[p] - 1.0 } else { col[p] };
                    if v == 0 || double {
                        want.extend_from_slice(&x.to_le_bytes());
                    } else {
                        want.extend_from_slice(&(x as f32).to_le_bytes());
                    }
                }
            }
            let mut got = vec![7u8; 3];
            write_real_rows(&mut got, &c, double, &|x| x - 1.0);
            assert_eq!(&got[..3], &[7, 7, 7]);
            assert_eq!(got[3..], want[..]);
        }
    }

    #[test]
    fn roundtrip_all_formats() {
        for runs in [1, 3] {
            let ds = tran_ds(runs);
            for (format, double, fast, tol) in [
                (RawFormat::Binary, Some(false), false, 1e-7),
                (RawFormat::Binary, Some(true), false, 0.0),
                (RawFormat::Binary, Some(false), true, 1e-7),
                (RawFormat::Binary, Some(true), true, 0.0),
                (RawFormat::Ascii, None, false, 1e-15),
            ] {
                let opts = RawWriteOptions {
                    format,
                    double,
                    fastaccess: fast,
                    ..Default::default()
                };
                let bytes = write_raw(&ds, &opts);
                let r = read_raw(&bytes).unwrap();
                assert!(r.warnings.is_empty(), "{:?}", r.warnings);
                assert_eq!(r.dataset.variables, ds.variables);
                assert_eq!(r.header.has_flag("stepped"), runs > 1);
                assert_eq!(r.header.has_flag("fastaccess"), fast);
                assert_close(&ds, &r.dataset, tol);
            }
        }
    }

    #[test]
    fn complex_roundtrip_and_flags() {
        let f: Vec<f64> = (0..21).map(|i| 10f64.powf(1.0 + i as f64 / 5.0)).collect();
        let col0: Vec<Complex64> = f.iter().map(|&x| Complex64::new(x, 0.0)).collect();
        let col1: Vec<Complex64> = f
            .iter()
            .map(|&x| Complex64::new(1.0, 0.0) / Complex64::new(1.0, x / 1e3))
            .collect();
        let ds = Dataset {
            title: "t".into(),
            analysis: AnalysisKind::Ac,
            variables: vec![
                Variable {
                    name: "frequency".into(),
                    kind: VarKind::Frequency,
                },
                Variable {
                    name: "V(out)".into(),
                    kind: VarKind::Voltage,
                },
            ],
            runs: vec![Run {
                params: vec![],
                columns: Columns::Complex(vec![col0, col1]),
                digital: Vec::new(),
            }],
            meta: vec![],
        };
        let opts = RawWriteOptions::default();
        assert_eq!(
            raw_flags(&ds, &opts),
            vec!["complex", "forward", "log", "nocompression"]
        );
        let r = read_raw(&write_raw(&ds, &opts)).unwrap();
        assert_close(&ds, &r.dataset, 0.0);
        let r = read_raw(&write_raw(
            &ds,
            &RawWriteOptions {
                format: RawFormat::Ascii,
                ..opts
            },
        ))
        .unwrap();
        assert_close(&ds, &r.dataset, 1e-15);
    }

    #[test]
    fn header_text_matches_ltspice() {
        let mut ds = tran_ds(1);
        ds.meta_set("Offset", "2e-3");
        if let Columns::Real(c) = &mut ds.runs[0].columns {
            c[0].iter_mut().for_each(|t| *t += 2e-3);
        }
        let opts = RawWriteOptions {
            date: Some("Wed Oct  7 03:53:01 2026".into()),
            ..Default::default()
        };
        let bytes = write_raw(&ds, &opts);
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        let text = String::from_utf16_lossy(&units);
        let head = &text[..text.find("Binary:\n").unwrap()];
        assert!(head.contains("Flags: real forward nocompression\n"));
        assert!(head.contains("No. Points:           50\n"));
        assert!(head.contains("Offset:    2.0000000000000000e-03\n"));
        // stored times are relative to Offset, read back absolute
        let r = read_raw(&bytes).unwrap();
        assert!((r.dataset.runs[0].axis()[0] - 2e-3).abs() < 1e-18);
    }

    #[test]
    fn ctime_format() {
        assert_eq!(ctime(0), "Thu Jan  1 00:00:00 1970");
        assert_eq!(ctime(1_791_345_181), "Wed Oct  7 03:53:01 2026");
    }

    #[test]
    fn ctime_now_is_local_time() {
        // The hour field follows the system time zone, like LTspice's log.
        let local = jiff::Zoned::now();
        let s = ctime_now();
        let hour: i8 = s[11..13].parse().unwrap();
        let ok = hour == local.hour() || (hour + 1) % 24 == local.hour();
        assert!(ok, "{s} vs local hour {}", local.hour());
    }

    #[test]
    fn log_steps() {
        let log = "x\n.step r=1000 temp=0°\n.step r=3162.27766016838\n.step temp=50 \n";
        let s = parse_log_steps(log);
        assert_eq!(
            s[0],
            vec![("r".to_string(), 1000.0), ("temp".to_string(), 0.0)]
        );
        assert_eq!(s[1][0].1, 3162.27766016838);
        assert_eq!(s[2], vec![("temp".to_string(), 50.0)]);
    }
}
