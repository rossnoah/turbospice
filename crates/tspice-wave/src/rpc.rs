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
        _ => Err(format!("unknown waveform command {cmd:?}")),
    }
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
