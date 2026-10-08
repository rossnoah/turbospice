//! Runs the waveform-expression vectors shared with the app
//! (`tests/data/wave_expr_vectors.json`; the app runs the same file in
//! `app/src/waveform/exprVectors.test.ts`).

use num_complex::Complex64 as C;
use serde_json::Value as J;
use std::collections::HashMap;
use tspice_wave::meas::expr::{EvalEnv, Value, eval, parse_expr};

struct Run {
    axis: Vec<f64>,
    traces: HashMap<String, Vec<C>>,
}

struct Env<'a> {
    runs: &'a [Run],
    run: usize,
    complex: bool,
}

impl EvalEnv for Env<'_> {
    fn axis(&self) -> &[f64] {
        &self.runs[self.run].axis
    }
    fn complex(&self) -> bool {
        self.complex
    }
    fn trace(&self, name: &str) -> Option<Vec<C>> {
        let l = name.to_ascii_lowercase();
        self.runs[self.run]
            .traces
            .iter()
            .find(|(k, _)| k.to_ascii_lowercase() == l)
            .map(|(_, v)| v.clone())
    }
    fn scalar(&self, _name: &str) -> Option<C> {
        None
    }
    fn run_env(&self, run: usize) -> Option<Box<dyn EvalEnv + '_>> {
        (run < self.runs.len()).then(|| {
            Box::new(Env {
                runs: self.runs,
                run,
                complex: self.complex,
            }) as Box<dyn EvalEnv>
        })
    }
}

fn num(v: &J, complex: bool) -> C {
    if complex {
        let a = v.as_array().expect("[re, im]");
        C::new(a[0].as_f64().unwrap(), a[1].as_f64().unwrap())
    } else {
        C::new(v.as_f64().unwrap(), 0.0)
    }
}

fn load_runs(ds: &J) -> (Vec<Run>, bool) {
    let complex = ds["complex"].as_bool().unwrap();
    let runs = ds["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let obj = r.as_object().unwrap();
            let mut axis = Vec::new();
            let mut traces = HashMap::new();
            for (i, (k, v)) in obj.iter().enumerate() {
                let arr = v.as_array().unwrap();
                if k == "time" || k == "frequency" {
                    axis = arr.iter().map(|x| x.as_f64().unwrap()).collect();
                    let _ = i;
                } else {
                    traces.insert(k.clone(), arr.iter().map(|x| num(x, complex)).collect());
                }
            }
            Run { axis, traces }
        })
        .collect();
    (runs, complex)
}

#[test]
fn shared_waveform_expression_vectors() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/wave_expr_vectors.json"
    );
    let doc: J = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut sets = HashMap::new();
    for (name, ds) in doc["datasets"].as_object().unwrap() {
        sets.insert(name.clone(), load_runs(ds));
    }
    let mut failures = Vec::new();
    let cases = doc["cases"].as_array().unwrap();
    for case in cases {
        let expr = case["expr"].as_str().unwrap();
        let (runs, complex) = &sets[case["ds"].as_str().unwrap()];
        let run = case["run"].as_u64().unwrap_or(0) as usize;
        let env = Env {
            runs,
            run,
            complex: *complex,
        };
        let got = parse_expr(expr).and_then(|e| eval(&e, &env));
        if case["error"].as_bool() == Some(true) {
            if got.is_ok() {
                failures.push(format!("{expr}: expected an error, got {got:?}"));
            }
            continue;
        }
        let want: Vec<C> = case["expect"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| num(v, *complex))
            .collect();
        let got = match got {
            Ok(Value::Scalar(c)) => vec![c; want.len()],
            Ok(Value::Series(s)) => s,
            Err(e) => {
                failures.push(format!("{expr}: error {e}"));
                continue;
            }
        };
        let ok = got.len() == want.len()
            && got
                .iter()
                .zip(&want)
                .all(|(g, w)| (g - w).norm() <= 1e-12 * w.norm().max(1.0));
        if !ok {
            failures.push(format!("{expr}: got {got:?}, want {want:?}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} failed:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}
