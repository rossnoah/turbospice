//! JSON calls for the app's waveform viewer (`wave_*` engine commands).
//!
//! The app's engine dispatcher (`tspice_app_core::call`, shared by the Tauri
//! app and the browser dev server) forwards every `wave_*` command here, so
//! the viewer's FFT runs on [`crate::fft`] in both runtimes.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `wave_fft` | `{x, y, t0, t1, n, window, param?, smooth?, removeDc?}` | `{freq, re, im}` |
//! | `wave_windows` | `{}` | `[{id, param}]` |
//! | `wave_window` | `{window, param?, n}` | `[f64]` (coefficients, for previews) |
//! | `wave_digital` | `{path}` (a `.raw` or `.tsw`) | `{runs: [{traces: [{name, width, bits, t, a, b}]}]}` |
//!
//! `wave_digital` returns the digital change lists of a transient run
//! (`.digital` logic, [`crate::dataset::DigitalTrace`]) from the native
//! store next to a `.raw` (`x.raw` -> `x.tsw`; the `.raw` holds only the
//! analog-equivalent `D(...)` vectors). `t` are the change times; `a`/`b`
//! the words' `aval`/`bval` (numbers up to 52 bits wide, decimal strings
//! for wider buses, which JSON numbers can't hold exactly). A missing or
//! stale store (older than the `.raw`, e.g. written by another simulator)
//! gives no runs.

use crate::fft::{FftOptions, Window, fft_view};
use serde_json::{Value, json};

/// Dispatch one `wave_*` command.
pub fn call(cmd: &str, args: Value) -> Result<Value, String> {
    match cmd {
        "wave_fft" => wave_fft(&args),
        "wave_windows" => Ok(Value::Array(
            Window::all()
                .into_iter()
                .map(|w| json!({ "id": w.id(), "param": w.param() }))
                .collect(),
        )),
        "wave_window" => {
            let w = window(&args)?;
            let n = args["n"].as_u64().unwrap_or(256).clamp(2, 1 << 16) as usize;
            Ok(json!(w.coefficients(n)))
        }
        "wave_digital" => {
            let path = args["path"].as_str().ok_or("`path` is required")?;
            Ok(digital_json(std::path::Path::new(path)))
        }
        _ => Err(format!("unknown waveform command {cmd:?}")),
    }
}

/// The store holding the change lists of results file `path`, if it is
/// there and not older than `path`.
fn digital_store(path: &std::path::Path) -> Option<std::path::PathBuf> {
    let name = path.file_name()?.to_str()?;
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".tsw") {
        return Some(path.to_path_buf());
    }
    if !lower.ends_with(".raw") || lower.ends_with(".op.raw") {
        return None;
    }
    let store = path.with_extension("tsw");
    let modified = |p: &std::path::Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let (raw_t, store_t) = (modified(path)?, modified(&store)?);
    // the store is written right after the .raw; a store from an earlier
    // run is older than a .raw another simulator wrote since
    let slack = std::time::Duration::from_secs(2);
    (store_t + slack >= raw_t).then_some(store)
}

/// Change lists of a results file as JSON (see the module table).
pub fn digital_json(path: &std::path::Path) -> Value {
    let Some(store) = digital_store(path) else {
        return json!({ "runs": [] });
    };
    let Ok(r) = crate::store::StoreReader::open(&store) else {
        return json!({ "runs": [] });
    };
    if r.runs().iter().all(|run| run.digital.is_empty()) {
        return json!({ "runs": [] });
    }
    let word = |v: u64, width: u32| -> Value {
        if width <= 52 {
            json!(v)
        } else {
            json!(v.to_string())
        }
    };
    let runs: Vec<Value> = r
        .runs()
        .iter()
        .map(|run| {
            let traces: Vec<Value> = run
                .digital
                .iter()
                .map(|t| {
                    json!({
                        "name": t.name,
                        "width": t.width,
                        "bits": t.bits,
                        "t": t.changes.iter().map(|c| c.0).collect::<Vec<_>>(),
                        "a": t.changes.iter().map(|c| word(c.1.aval, t.width)).collect::<Vec<_>>(),
                        "b": t.changes.iter().map(|c| word(c.1.bval, t.width)).collect::<Vec<_>>(),
                    })
                })
                .collect();
            json!({ "traces": traces })
        })
        .collect();
    json!({ "runs": runs })
}

fn window(args: &Value) -> Result<Window, String> {
    let id = args["window"].as_str().unwrap_or("none");
    Window::from_id(id, args["param"].as_f64()).ok_or_else(|| format!("unknown window {id:?}"))
}

fn floats(v: &Value, key: &str) -> Result<Vec<f64>, String> {
    v[key]
        .as_array()
        .ok_or_else(|| format!("`{key}` must be an array of numbers"))?
        .iter()
        // JSON has no NaN: missing samples arrive as null
        .map(|x| Ok(x.as_f64().unwrap_or(f64::NAN)))
        .collect()
}

fn wave_fft(args: &Value) -> Result<Value, String> {
    let x = floats(args, "x")?;
    let y = floats(args, "y")?;
    if x.len() != y.len() {
        return Err("x and y differ in length".into());
    }
    let num = |k: &str| args[k].as_f64().ok_or_else(|| format!("`{k}` is required"));
    let o = FftOptions {
        t0: num("t0")?,
        t1: num("t1")?,
        n: args["n"].as_u64().ok_or("`n` is required")? as usize,
        window: window(args)?,
        smooth: args["smooth"].as_u64().unwrap_or(0) as usize,
        remove_dc: args["removeDc"].as_bool().unwrap_or(true),
    };
    if o.n < 2 || o.n > 1 << 26 {
        return Err(format!("number of points {} is out of range", o.n));
    }
    if o.t1 <= o.t0 {
        return Err("the time range is empty".into());
    }
    let v = fft_view(&x, &y, &o);
    Ok(json!({ "freq": v.freq, "re": v.re, "im": v.im }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn change_lists_from_the_store_next_to_a_raw() {
        use crate::dataset::*;
        let dir = std::env::temp_dir().join(format!("tswd-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let raw = dir.join("c.raw");
        std::fs::write(&raw, b"not read").unwrap();
        // no store: no runs
        assert_eq!(
            call("wave_digital", json!({ "path": raw })).unwrap()["runs"],
            json!([])
        );
        let ds = Dataset {
            title: "t".into(),
            analysis: AnalysisKind::Transient,
            variables: vec![Variable {
                name: "time".into(),
                kind: VarKind::Time,
            }],
            runs: vec![Run {
                params: vec![],
                columns: Columns::Real(vec![vec![0.0, 1.0]]),
                digital: vec![
                    DigitalTrace {
                        name: "D(clk)".into(),
                        width: 1,
                        bits: vec![],
                        changes: vec![
                            (0.0, LogicWord::from_bits([Logic::Zero])),
                            (0.5, LogicWord::from_bits([Logic::X])),
                        ],
                    },
                    DigitalTrace {
                        name: "D(w)".into(),
                        width: 64,
                        bits: vec![],
                        changes: vec![(
                            0.0,
                            LogicWord {
                                aval: u64::MAX,
                                bval: 0,
                            },
                        )],
                    },
                ],
            }],
            meta: vec![],
        };
        crate::store::write_dataset(dir.join("c.tsw"), &ds).unwrap();
        let v = call("wave_digital", json!({ "path": raw })).unwrap();
        let t = &v["runs"][0]["traces"];
        assert_eq!(t[0]["name"], "D(clk)");
        assert_eq!(t[0]["t"], json!([0.0, 0.5]));
        assert_eq!(t[0]["a"], json!([0, 1]));
        assert_eq!(t[0]["b"], json!([0, 1]));
        assert_eq!(t[1]["a"][0], json!(u64::MAX.to_string()));
        // an operating point file never has change lists
        assert_eq!(digital_json(&dir.join("c.op.raw"))["runs"], json!([]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fft_call_round_trip() {
        let n = 1000;
        let x: Vec<f64> = (0..=n).map(|i| i as f64 * 1e-5).collect();
        let y: Vec<f64> = x
            .iter()
            .map(|t| (2.0 * std::f64::consts::PI * 1e3 * t).sin())
            .collect();
        let r = call(
            "wave_fft",
            json!({ "x": x, "y": y, "t0": 0.0, "t1": 0.01, "n": 1000, "window": "hann" }),
        )
        .unwrap();
        let re = r["re"].as_array().unwrap();
        assert_eq!(re.len(), 501);
        assert_eq!(r["freq"][10].as_f64().unwrap(), 1000.0);
        assert!(call("wave_fft", json!({ "x": [0.0], "y": [] })).is_err());
        assert!(call("wave_nope", json!({})).is_err());
        assert!(
            call("wave_windows", json!({}))
                .unwrap()
                .as_array()
                .unwrap()
                .len()
                >= 12
        );
        assert_eq!(
            call(
                "wave_window",
                json!({ "window": "kaiser", "param": 5.0, "n": 16 })
            )
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
            16
        );
    }
}
