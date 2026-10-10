//! Lazy opening of big `.raw` files for the webview (TSWV with columns on
//! demand). The TSWV encoder itself lives in `tspice_app_core::wavebin`.

use serde::Serialize;
use tspice_app_core::wavebin::{RunOut, VarOut, analysis_name, kind_name};
pub use tspice_app_core::wavebin::{encode, encode_live};

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tauri::ipc::Response;
use tspice_wave::lazy::LazyRaw;

/// Files at least this big open lazily (header + axis first, traces on demand).
pub const LAZY_MIN_BYTES: u64 = 64 << 20;

static LAZY: Mutex<Option<HashMap<String, Arc<LazyRaw>>>> = Mutex::new(None);

fn lazy_get(path: &str) -> Result<Arc<LazyRaw>, String> {
    let mut g = LAZY.lock().map_err(|e| e.to_string())?;
    let map = g.get_or_insert_with(HashMap::new);
    if let Some(l) = map.get(path) {
        return Ok(l.clone());
    }
    let p = std::path::Path::new(path);
    let log = p
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .and_then(|n| n.strip_suffix(".raw").map(|s| format!("{s}.log")))
        .and_then(|l| std::fs::read(p.with_file_name(l)).ok())
        .map(|b| tspice_app_core::decode_log(&b));
    let l = Arc::new(LazyRaw::open(p, log.as_deref()).map_err(|e| e.to_string())?);
    // keep a handful of maps open
    if map.len() > 8 {
        map.clear();
    }
    map.insert(path.to_string(), l.clone());
    Ok(l)
}

#[derive(Serialize)]
struct LazyHeader<'a> {
    title: &'a str,
    analysis: &'static str,
    complex: bool,
    variables: Vec<VarOut<'a>>,
    runs: Vec<RunOut<'a>>,
    meta: &'a [(String, String)],
    lazy: bool,
}

/// TSWV header (with `lazy: true`) followed by the axis column only.
pub fn encode_lazy_header(l: &LazyRaw) -> Vec<u8> {
    let header = LazyHeader {
        title: &l.header.title,
        analysis: analysis_name(l.analysis),
        complex: l.complex,
        variables: l
            .variables
            .iter()
            .map(|v| VarOut {
                name: &v.name,
                kind: kind_name(v.kind),
            })
            .collect(),
        runs: l
            .runs
            .iter()
            .zip(&l.params)
            .map(|((s, e), p)| RunOut {
                params: p,
                points: e - s,
            })
            .collect(),
        meta: &l.meta,
        lazy: true,
    };
    let json = serde_json::to_vec(&header).expect("header serializes");
    let mut out = Vec::with_capacity(16 + json.len() + 8 * l.n_points());
    out.extend_from_slice(b"TSWV");
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(&json);
    while out.len() % 8 != 0 {
        out.push(0);
    }
    for v in l.axis() {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// One variable over all points: f64 real parts, then (complex) imaginary parts.
pub fn encode_column(l: &LazyRaw, var: usize) -> Result<Vec<u8>, String> {
    if var >= l.variables.len() {
        return Err(format!("no variable {var}"));
    }
    let mut out = Vec::with_capacity(8 * l.n_points() * if l.complex { 2 } else { 1 });
    if l.complex && var > 0 {
        let (re, im) = l.column_complex(var);
        for v in re.iter().chain(&im) {
            out.extend_from_slice(&v.to_le_bytes());
        }
    } else {
        for v in l.column(var) {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
    Ok(out)
}

/// Open a `.raw` for viewing: big binary files lazily (TSWV with
/// `lazy: true` and only the axis), everything else whole (like `wave_open`).
#[tauri::command]
pub async fn wave_open_lazy(path: String) -> Result<Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let big = std::fs::metadata(&path)
            .map(|m| m.len() >= LAZY_MIN_BYTES)
            .unwrap_or(false);
        if big && let Ok(l) = lazy_get(&path) {
            return Ok(Response::new(encode_lazy_header(&l)));
        }
        let ds = tspice_app_core::read_waveform(std::path::Path::new(&path))?;
        Ok(Response::new(encode(&ds)))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// One variable of a lazily opened file (see `encode_column`).
#[tauri::command]
pub async fn wave_column(path: String, var: usize) -> Result<Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let l = lazy_get(&path)?;
        encode_column(&l, var).map(Response::new)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use tspice_wave::dataset::{AnalysisKind, Columns, Dataset, Run, VarKind, Variable};

    #[test]
    fn lazy_header_and_columns() {
        use tspice_wave::raw::{RawWriteOptions, write_raw};
        let ds = Dataset {
            title: "t".into(),
            analysis: AnalysisKind::Transient,
            variables: vec![
                Variable {
                    name: "time".into(),
                    kind: VarKind::Time,
                },
                Variable {
                    name: "V(a)".into(),
                    kind: VarKind::Voltage,
                },
            ],
            runs: vec![Run {
                params: vec![],
                columns: Columns::Real(vec![vec![0.0, 1.0, 2.0], vec![2.0, 3.0, 4.0]]),
                digital: vec![],
            }],
            meta: vec![],
        };
        let p = std::env::temp_dir().join(format!("tswv-lazy-{}.raw", std::process::id()));
        std::fs::write(&p, write_raw(&ds, &RawWriteOptions::default())).unwrap();
        let l = LazyRaw::open(&p, None).unwrap();
        let b = encode_lazy_header(&l);
        let jl = u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
        let h: serde_json::Value = serde_json::from_slice(&b[12..12 + jl]).unwrap();
        assert_eq!(h["lazy"], true);
        assert_eq!(h["runs"][0]["points"], 3);
        let start = (12 + jl).div_ceil(8) * 8;
        assert_eq!(b.len(), start + 3 * 8);
        let c = encode_column(&l, 1).unwrap();
        assert_eq!(f64::from_le_bytes(c[16..24].try_into().unwrap()), 4.0);
        assert!(encode_column(&l, 5).is_err());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn encodes_header_and_alignment() {
        let ds = Dataset {
            title: "t".into(),
            analysis: AnalysisKind::Transient,
            variables: vec![
                Variable {
                    name: "time".into(),
                    kind: VarKind::Time,
                },
                Variable {
                    name: "V(a)".into(),
                    kind: VarKind::Voltage,
                },
            ],
            runs: vec![Run {
                params: vec![],
                columns: Columns::Real(vec![vec![0.0, 1.0], vec![2.0, 3.0]]),
                digital: vec![],
            }],
            meta: vec![],
        };
        let b = encode(&ds);
        assert_eq!(&b[..4], b"TSWV");
        let jl = u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
        let start = (12 + jl).div_ceil(8) * 8;
        assert_eq!(b.len(), start + 4 * 8);
        assert_eq!(
            f64::from_le_bytes(b[start + 24..start + 32].try_into().unwrap()),
            3.0
        );
    }

    #[test]
    fn live_sends_only_new_points() {
        use tspice_wave::store::StoreWriter;
        let p = std::env::temp_dir().join(format!("tswv-live-{}.tsw", std::process::id()));
        let vars = [
            Variable {
                name: "time".into(),
                kind: VarKind::Time,
            },
            Variable {
                name: "V(a)".into(),
                kind: VarKind::Voltage,
            },
        ];
        let mut w =
            StoreWriter::create(&p, "", AnalysisKind::Transient, &vars, false, &[]).unwrap();
        w.begin_run(&[]).unwrap();
        for k in 0..5 {
            w.push(&[k as f64, 10.0 * k as f64]).unwrap();
        }
        w.flush().unwrap();
        let b = encode_live(&p, &[3]).unwrap();
        let jl = u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
        let h: serde_json::Value = serde_json::from_slice(&b[12..12 + jl]).unwrap();
        assert_eq!(h["runs"][0]["start"], 3);
        assert_eq!(h["runs"][0]["points"], 2);
        let start = (12 + jl).div_ceil(8) * 8;
        assert_eq!(b.len(), start + 4 * 8);
        // time[3], time[4], V[3], V[4]
        let at =
            |i: usize| f64::from_le_bytes(b[start + 8 * i..start + 8 * i + 8].try_into().unwrap());
        assert_eq!((at(0), at(1), at(2), at(3)), (3.0, 4.0, 30.0, 40.0));
        let _ = std::fs::remove_file(&p);
    }
}
