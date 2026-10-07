//! TEMPORARY LTspice `.raw` reader.
//!
//! This exists only until `tspice-wave` ships its reader. It produces the
//! engine's `tspice_wave::dataset::Dataset` contract so that swapping it out is
//! a one-line change in `wave.rs`. Written from `re/docs/formats/raw.md`.

use num_complex::Complex64;
use std::path::Path;
use tspice_wave::dataset::{AnalysisKind, Columns, Dataset, Run, VarKind, Variable};

#[derive(Debug)]
pub struct RawError(pub String);

impl std::fmt::Display for RawError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn err<T>(msg: impl Into<String>) -> Result<T, RawError> {
    Err(RawError(msg.into()))
}

/// Decode the text header. Returns (header text, byte offset of data, is_binary).
fn split_header(bytes: &[u8]) -> Result<(String, usize, bool), RawError> {
    let utf16 = bytes.len() > 1 && bytes[1] == 0;
    if utf16 {
        let mut text = String::new();
        let mut i = 0;
        while i + 1 < bytes.len() {
            let u = u16::from_le_bytes([bytes[i], bytes[i + 1]]);
            i += 2;
            text.push(char::from_u32(u as u32).unwrap_or('\u{fffd}'));
            if u == b'\n' as u16 {
                let line = text.trim_end_matches(['\r', '\n']);
                let last = line.rsplit('\n').next().unwrap_or("");
                let lower = last.trim().to_ascii_lowercase();
                if lower == "binary:" {
                    return Ok((text, i, true));
                }
                if lower == "values:" {
                    return Ok((text, i, false));
                }
            }
        }
        err("no Binary:/Values: marker in header")
    } else {
        let mut start = 0;
        for (i, &b) in bytes.iter().enumerate() {
            if b == b'\n' {
                let line = String::from_utf8_lossy(&bytes[start..i]);
                let lower = line.trim().to_ascii_lowercase();
                start = i + 1;
                if lower == "binary:" {
                    return Ok((
                        String::from_utf8_lossy(&bytes[..i + 1]).into_owned(),
                        i + 1,
                        true,
                    ));
                }
                if lower == "values:" {
                    return Ok((
                        String::from_utf8_lossy(&bytes[..i + 1]).into_owned(),
                        i + 1,
                        false,
                    ));
                }
            }
        }
        err("no Binary:/Values: marker in header")
    }
}

fn analysis_kind(plotname: &str) -> AnalysisKind {
    let p = plotname.to_ascii_lowercase();
    if p.starts_with("transient") {
        AnalysisKind::Transient
    } else if p.starts_with("ac ") || p.starts_with("frequency response") {
        AnalysisKind::Ac
    } else if p.starts_with("dc ") {
        AnalysisKind::DcSweep
    } else if p.starts_with("noise") {
        AnalysisKind::Noise
    } else if p.starts_with("transfer") {
        AnalysisKind::TransferFunction
    } else {
        AnalysisKind::Operating
    }
}

fn var_kind(ty: &str) -> VarKind {
    match ty {
        "time" => VarKind::Time,
        "frequency" => VarKind::Frequency,
        "voltage" => VarKind::Voltage,
        "device_current" | "subckt_current" => VarKind::DeviceCurrent,
        "current" => VarKind::Current,
        _ => VarKind::Other,
    }
}

/// Parse `.step a=1 b=2` lines from a log file's text.
pub fn parse_step_params(log: &str) -> Vec<Vec<(String, f64)>> {
    let mut out = Vec::new();
    for line in log.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix(".step ") {
            let mut params = Vec::new();
            for tok in rest.split_whitespace() {
                if let Some((k, v)) = tok.split_once('=')
                    && let Some(val) = parse_spice_number(v)
                {
                    params.push((k.to_string(), val));
                }
            }
            out.push(params);
        }
    }
    out
}

/// Minimal engineering-number parser for log values (`1k`, `2.2u`, `1e3`).
fn parse_spice_number(s: &str) -> Option<f64> {
    let s = s.trim();
    let end = s
        .char_indices()
        .find(|&(i, c)| {
            !(c.is_ascii_digit()
                || c == '.'
                || c == '+'
                || c == '-'
                || ((c == 'e' || c == 'E')
                    && s[i + 1..]
                        .chars()
                        .next()
                        .is_some_and(|n| n.is_ascii_digit() || n == '-' || n == '+')))
        })
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    let base: f64 = s[..end].parse().ok()?;
    let suffix = s[end..].to_ascii_lowercase();
    let mult = if suffix.starts_with("meg") {
        1e6
    } else {
        match suffix.chars().next() {
            Some('t') => 1e12,
            Some('g') => 1e9,
            Some('k') => 1e3,
            Some('m') => 1e-3,
            Some('u') | Some('µ') => 1e-6,
            Some('n') => 1e-9,
            Some('p') => 1e-12,
            Some('f') => 1e-15,
            _ => 1.0,
        }
    };
    Some(base * mult)
}

pub fn decode_log(bytes: &[u8]) -> String {
    if bytes.len() > 1 && bytes[1] == 0 {
        let u: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        String::from_utf16_lossy(&u)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

pub fn read_raw_file(path: &Path) -> Result<Dataset, RawError> {
    let bytes = std::fs::read(path).map_err(|e| RawError(format!("{}: {e}", path.display())))?;
    let mut ds = parse_raw(&bytes)?;
    // Step parameters live in the sibling .log, not in the .raw.
    if ds.runs.len() > 1 {
        let log_path = path.with_extension("log");
        if let Ok(log) = std::fs::read(&log_path) {
            let steps = parse_step_params(&decode_log(&log));
            if steps.len() == ds.runs.len() {
                for (run, p) in ds.runs.iter_mut().zip(steps) {
                    run.params = p;
                }
            }
        }
    }
    Ok(ds)
}

pub fn parse_raw(bytes: &[u8]) -> Result<Dataset, RawError> {
    let (header, data_off, binary) = split_header(bytes)?;
    let mut title = String::new();
    let mut plotname = String::new();
    let mut flags = String::new();
    let mut nvars = 0usize;
    let mut npoints = 0usize;
    let mut meta = Vec::new();
    let mut variables = Vec::new();
    let mut in_vars = false;
    for raw_line in header.lines() {
        let line = raw_line.trim_end_matches('\r');
        if in_vars {
            if line.starts_with('\t') || line.starts_with(' ') {
                let toks: Vec<&str> = line.split('\t').filter(|t| !t.is_empty()).collect();
                if toks.len() >= 3 {
                    variables.push(Variable {
                        name: toks[1].trim().to_string(),
                        kind: var_kind(toks[2].trim()),
                    });
                    meta.push((
                        format!("vartype:{}", toks[1].trim()),
                        toks[2].trim().to_string(),
                    ));
                }
                continue;
            }
            in_vars = false;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "Title" => title = value.to_string(),
            "Plotname" => plotname = value.to_string(),
            "Flags" => flags = value.to_ascii_lowercase(),
            "No. Variables" => {
                nvars = value
                    .parse()
                    .map_err(|_| RawError("bad No. Variables".into()))?
            }
            "No. Points" => {
                npoints = value
                    .parse()
                    .map_err(|_| RawError("bad No. Points".into()))?
            }
            "Variables" => in_vars = true,
            "Binary" | "Values" => {}
            k => meta.push((k.to_string(), value.to_string())),
        }
    }
    meta.push(("Plotname".into(), plotname.clone()));
    meta.push(("Flags".into(), flags.clone()));
    if variables.len() != nvars {
        return err(format!(
            "expected {nvars} variables, found {}",
            variables.len()
        ));
    }
    let flag_words: Vec<&str> = flags.split_whitespace().collect();
    let complex = flag_words.contains(&"complex");
    let double = flag_words.contains(&"double");
    let fastaccess = flag_words.contains(&"fastaccess");
    let stepped = flag_words.contains(&"stepped");
    let data = &bytes[data_off..];

    let mut re: Vec<Vec<f64>> = vec![Vec::with_capacity(npoints); nvars];
    let mut im: Vec<Vec<f64>> = if complex {
        vec![Vec::with_capacity(npoints); nvars]
    } else {
        Vec::new()
    };

    if binary {
        let width = |v: usize| -> usize {
            if complex {
                16
            } else if double || v == 0 {
                8
            } else {
                4
            }
        };
        let rec: usize = (0..nvars).map(width).sum();
        let avail = data.len() / rec.max(1);
        let n = npoints.min(avail);
        let f64_at = |o: usize| f64::from_le_bytes(data[o..o + 8].try_into().unwrap());
        let f32_at = |o: usize| f32::from_le_bytes(data[o..o + 4].try_into().unwrap()) as f64;
        if fastaccess && !complex {
            let mut off = 0;
            for (v, col) in re.iter_mut().enumerate() {
                let w = width(v);
                for _ in 0..n {
                    col.push(if w == 8 { f64_at(off) } else { f32_at(off) });
                    off += w;
                }
            }
        } else {
            let mut off = 0;
            for _ in 0..n {
                for v in 0..nvars {
                    if complex {
                        re[v].push(f64_at(off));
                        im[v].push(f64_at(off + 8));
                        off += 16;
                    } else if width(v) == 8 {
                        re[v].push(f64_at(off));
                        off += 8;
                    } else {
                        re[v].push(f32_at(off));
                        off += 4;
                    }
                }
            }
        }
    } else {
        let text = if data.len() > 1 && data[1] == 0 {
            let u: Vec<u16> = data
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c))
                .collect();
            String::from_utf16_lossy(&u)
        } else {
            String::from_utf8_lossy(data).into_owned()
        };
        let mut toks = text.split_whitespace();
        'outer: for _ in 0..npoints {
            if toks.next().is_none() {
                break;
            }
            for v in 0..nvars {
                let Some(t) = toks.next() else { break 'outer };
                let (a, b) = t.split_once(',').unwrap_or((t, "0"));
                re[v].push(a.parse().unwrap_or(f64::NAN));
                if complex {
                    im[v].push(b.parse().unwrap_or(f64::NAN));
                }
            }
        }
    }

    let analysis = analysis_kind(&plotname);
    let has_axis = !matches!(
        analysis,
        AnalysisKind::Operating | AnalysisKind::TransferFunction
    );
    // Transient time may carry a sign flag; the magnitude is the value.
    if analysis == AnalysisKind::Transient && !re.is_empty() {
        for t in re[0].iter_mut() {
            *t = t.abs();
        }
    }

    // Split stepped data where the axis restarts.
    let total = re.first().map_or(0, |c| c.len());
    let mut bounds = vec![0usize];
    if stepped && has_axis && total > 1 {
        let first = re[0][0];
        for i in 1..total {
            if re[0][i] == first && re[0][i - 1] != first {
                bounds.push(i);
            }
        }
    } else if stepped && !has_axis {
        for i in 1..total {
            bounds.push(i);
        }
    }
    bounds.push(total);
    let mut runs = Vec::new();
    for w in bounds.windows(2) {
        let (a, b) = (w[0], w[1]);
        let columns = if complex {
            Columns::Complex(
                (0..nvars)
                    .map(|v| (a..b).map(|i| Complex64::new(re[v][i], im[v][i])).collect())
                    .collect(),
            )
        } else {
            Columns::Real((0..nvars).map(|v| re[v][a..b].to_vec()).collect())
        };
        runs.push(Run {
            params: Vec::new(),
            columns,
        });
    }
    Ok(Dataset {
        title,
        analysis,
        variables,
        runs,
        meta,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../fixtures")
            .join(name)
    }

    #[test]
    fn reads_transient() {
        let ds = read_raw_file(&fixture("rc_tran.raw")).unwrap();
        assert_eq!(ds.analysis, AnalysisKind::Transient);
        assert_eq!(ds.variables.len(), 7);
        assert_eq!(ds.runs.len(), 1);
        let Columns::Real(c) = &ds.runs[0].columns else {
            panic!()
        };
        assert_eq!(c[0].len(), 1087);
        assert!((c[0].last().unwrap() - 5e-3).abs() < 1e-9);
    }

    #[test]
    fn reads_ac_complex() {
        let ds = read_raw_file(&fixture("rc_ac.raw")).unwrap();
        assert_eq!(ds.analysis, AnalysisKind::Ac);
        let Columns::Complex(c) = &ds.runs[0].columns else {
            panic!()
        };
        assert_eq!(c[0].len(), 101);
        assert!((c[0][0].re - 10.0).abs() < 1e-9);
    }

    #[test]
    fn reads_stepped_with_params() {
        let ds = read_raw_file(&fixture("rc_step.raw")).unwrap();
        assert_eq!(ds.runs.len(), 3);
        assert_eq!(ds.runs[1].params, vec![("r".to_string(), 2000.0)]);
    }

    #[test]
    fn reads_double() {
        let ds = read_raw_file(&fixture("rc_double.raw")).unwrap();
        let Columns::Real(c) = &ds.runs[0].columns else {
            panic!()
        };
        assert_eq!(c.len(), 7);
    }

    #[test]
    fn numbers() {
        assert_eq!(parse_spice_number("1k"), Some(1000.0));
        assert_eq!(parse_spice_number("2.5meg"), Some(2.5e6));
        assert_eq!(parse_spice_number("1e-3"), Some(1e-3));
    }
}
