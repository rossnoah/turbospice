//! Binary transfer of a `Dataset` to the webview ("TSWV" v1), shared by the
//! desktop app and the browser build.
//!
//! Layout (little-endian):
//! ```text
//! b"TSWV" | u32 version=1 | u32 json_len | json (utf-8) | zero pad to 8
//! for run in runs: for var in variables:
//!     f64[points]            (real data)
//!     f64[points] f64[points] (complex: all re, then all im)
//! ```
//! The JSON header carries everything except the samples. Decoder:
//! `app/src/bridge/wavebin.ts`.

use serde::Serialize;
use tspice_wave::dataset::{AnalysisKind, Columns, Dataset, VarKind};

#[derive(Serialize)]
struct Header<'a> {
    title: &'a str,
    analysis: &'static str,
    complex: bool,
    variables: Vec<VarOut<'a>>,
    runs: Vec<RunOut<'a>>,
    meta: &'a [(String, String)],
}

#[derive(Serialize)]
pub struct VarOut<'a> {
    pub name: &'a str,
    pub kind: &'static str,
}

#[derive(Serialize)]
pub struct RunOut<'a> {
    pub params: &'a [(String, f64)],
    pub points: usize,
}

pub fn analysis_name(a: AnalysisKind) -> &'static str {
    match a {
        AnalysisKind::Operating => "op",
        AnalysisKind::Transient => "tran",
        AnalysisKind::Ac => "ac",
        AnalysisKind::DcSweep => "dc",
        AnalysisKind::Noise => "noise",
        AnalysisKind::TransferFunction => "tf",
    }
}

pub fn kind_name(k: VarKind) -> &'static str {
    match k {
        VarKind::Time => "time",
        VarKind::Frequency => "frequency",
        VarKind::Voltage => "voltage",
        // The viewer treats subcircuit port currents like device currents.
        VarKind::DeviceCurrent | VarKind::SubcktCurrent => "device_current",
        VarKind::Current => "current",
        VarKind::Other
        | VarKind::Param
        | VarKind::Temperature
        | VarKind::Gain
        | VarKind::Impedance
        | VarKind::Admittance
        | VarKind::SParam
        | VarKind::HParam => "other",
    }
}

pub fn encode(ds: &Dataset) -> Vec<u8> {
    let complex = ds
        .runs
        .iter()
        .any(|r| matches!(r.columns, Columns::Complex(_)));
    let header = Header {
        title: &ds.title,
        analysis: analysis_name(ds.analysis),
        complex,
        variables: ds
            .variables
            .iter()
            .map(|v| VarOut {
                name: &v.name,
                kind: kind_name(v.kind),
            })
            .collect(),
        runs: ds
            .runs
            .iter()
            .map(|r| RunOut {
                params: &r.params,
                points: match &r.columns {
                    Columns::Real(c) => c.first().map_or(0, |c| c.len()),
                    Columns::Complex(c) => c.first().map_or(0, |c| c.len()),
                },
            })
            .collect(),
        meta: &ds.meta,
    };
    let json = serde_json::to_vec(&header).expect("header serializes");
    let mut out = Vec::with_capacity(16 + json.len());
    out.extend_from_slice(b"TSWV");
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(&json);
    while out.len() % 8 != 0 {
        out.push(0);
    }
    for run in &ds.runs {
        match &run.columns {
            Columns::Real(cols) => {
                for c in cols {
                    for v in c {
                        out.extend_from_slice(&v.to_le_bytes());
                    }
                }
            }
            Columns::Complex(cols) => {
                for c in cols {
                    for v in c {
                        out.extend_from_slice(&v.re.to_le_bytes());
                    }
                    for v in c {
                        out.extend_from_slice(&v.im.to_le_bytes());
                    }
                }
            }
        }
    }
    out
}

#[derive(Serialize)]
struct LiveRunOut<'a> {
    params: &'a [(String, f64)],
    /// Points in this buffer (new since `start`).
    points: usize,
    /// Index of the first point in this buffer within its run.
    start: usize,
}

#[derive(Serialize)]
struct LiveHeader<'a> {
    title: &'a str,
    analysis: &'static str,
    complex: bool,
    variables: Vec<VarOut<'a>>,
    runs: Vec<LiveRunOut<'a>>,
    meta: &'a [(String, String)],
    live: bool,
}

/// The part of a growing results store that the viewer doesn't have yet:
/// for each run, the points from `have[run]` on (TSWV with a `start` per run
/// and `live: true`). Reopened on every call, so a store replaced at the end
/// of the run is never read through a stale index.
pub fn encode_live(store: &std::path::Path, have: &[usize]) -> Result<Vec<u8>, String> {
    use tspice_wave::store::StoreReader;
    let r = StoreReader::open(store).map_err(|e| e.to_string())?;
    let nv = r.variables().len();
    let complex = r.is_complex();
    let header = LiveHeader {
        title: r.title(),
        analysis: analysis_name(r.analysis()),
        complex,
        variables: r
            .variables()
            .iter()
            .map(|v| VarOut {
                name: &v.name,
                kind: kind_name(v.kind),
            })
            .collect(),
        runs: r
            .runs()
            .iter()
            .enumerate()
            .map(|(i, run)| {
                let start = have.get(i).copied().unwrap_or(0).min(run.len);
                LiveRunOut {
                    params: &run.params,
                    points: run.len - start,
                    start,
                }
            })
            .collect(),
        meta: &[],
        live: true,
    };
    let json = serde_json::to_vec(&header).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    out.extend_from_slice(b"TSWV");
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(&json);
    while out.len() % 8 != 0 {
        out.push(0);
    }
    for (i, run) in header.runs.iter().enumerate() {
        if run.points == 0 {
            continue;
        }
        let end = run.start + run.points;
        for v in 0..nv {
            if complex {
                // Complex columns are read whole; live AC sweeps are short.
                let c = r.read_column_complex(i, v);
                for x in &c[run.start..end] {
                    out.extend_from_slice(&x.re.to_le_bytes());
                }
                for x in &c[run.start..end] {
                    out.extend_from_slice(&x.im.to_le_bytes());
                }
            } else {
                for x in r.read_range(i, v, run.start, end) {
                    out.extend_from_slice(&x.to_le_bytes());
                }
            }
        }
    }
    Ok(out)
}
