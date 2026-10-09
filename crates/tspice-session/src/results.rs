//! Simulation results and the queries over them: signal lists, decimated
//! reads, statistics, operating points, ad-hoc `.meas`, CSV and SQLite export.

#![allow(clippy::needless_range_loop)]

use std::path::{Path, PathBuf};

use num_complex::Complex64;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use tspice_wave::dataset::{AnalysisKind, Dataset, VarKind};
use tspice_wave::interp;
use tspice_wave::meas::{self, MeasReport};
use tspice_wave::raw;

use crate::SessionError;
use crate::pipeline::{MeasValue, meas_values};

/// Loaded results: the main dataset plus the optional initial operating point.
#[derive(Debug, Clone)]
pub struct Results {
    /// The `.raw` (or `.tsw`) file, if the results live on disk.
    pub path: Option<PathBuf>,
    pub main: Dataset,
    pub op: Option<Dataset>,
    pub log: Option<String>,
    /// Data were recorded in double precision.
    pub double: bool,
}

fn sibling(path: &Path, ext: &str) -> PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let lower = name.to_ascii_lowercase();
    let stem = if lower.ends_with(".op.raw") {
        &name[..name.len() - 7]
    } else {
        match name.rfind('.') {
            Some(i) => &name[..i],
            None => &name,
        }
    };
    path.with_file_name(format!("{stem}.{ext}"))
}

fn read_log(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(tspice_netlist::decode(&bytes).0)
}

impl Results {
    /// Build from in-memory datasets (a finished run).
    pub fn from_run(
        path: Option<PathBuf>,
        main: Dataset,
        op: Option<Dataset>,
        log: Option<String>,
        double: bool,
    ) -> Results {
        Results {
            path,
            main,
            op,
            log,
            double,
        }
    }

    /// Open results from disk. `path` may be a `.raw`, `.op.raw`, `.tsw`, or
    /// a design (`.asc`/`.cir`/...) whose `<name>.raw` is used.
    pub fn open(path: &Path) -> Result<Results, SessionError> {
        let lower = path.to_string_lossy().to_ascii_lowercase();
        let raw_path = if lower.ends_with(".raw") || lower.ends_with(".tsw") {
            path.to_path_buf()
        } else {
            sibling(path, "raw")
        };
        if !raw_path.exists() {
            return Err(SessionError::NotFound(format!(
                "{} (run the simulation first)",
                raw_path.display()
            )));
        }
        let log = read_log(&sibling(&raw_path, "log"));
        if lower.ends_with(".tsw") {
            let r = tspice_wave::store::StoreReader::open(&raw_path)
                .map_err(|e| SessionError::Format(e.to_string()))?;
            let main = r.to_dataset();
            return Ok(Results {
                path: Some(raw_path),
                main,
                op: None,
                log,
                double: true,
            });
        }
        let rf = raw::read_raw_file(&raw_path)
            .map_err(|e| SessionError::Format(format!("{}: {e}", raw_path.display())))?;
        let double = rf.header.has_flag("double") || rf.dataset.is_complex();
        let mut main = rf.dataset;
        if let Some(l) = &log {
            raw::apply_log_steps(&mut main, l);
        }
        let op_path = sibling(&raw_path, "op.raw");
        let op = if op_path != raw_path && op_path.exists() {
            raw::read_raw_file(&op_path).ok().map(|f| f.dataset)
        } else {
            None
        };
        Ok(Results {
            path: Some(raw_path),
            main,
            op,
            log,
            double,
        })
    }

    pub fn x_name(&self) -> String {
        self.main
            .variables
            .first()
            .map(|v| v.name.clone())
            .unwrap_or_default()
    }

    /// Signal names (excluding the x axis).
    pub fn signals(&self) -> Vec<String> {
        self.main
            .variables
            .iter()
            .skip(1)
            .map(|v| v.name.clone())
            .collect()
    }

    pub fn info(&self) -> ResultsInfo {
        let ds = &self.main;
        let stepped = ds.is_stepped();
        ResultsInfo {
            path: self.path.clone(),
            title: ds.title.clone(),
            analysis: ds.analysis.plotname().to_string(),
            complex: ds.is_complex(),
            x_name: self.x_name(),
            n_points: ds.total_points(),
            precision: if self.double { "double" } else { "single" }.into(),
            signals: self
                .main
                .variables
                .iter()
                .skip(1)
                .map(|v| SignalInfo {
                    name: v.name.clone(),
                    kind: v.kind.raw_type_name().to_string(),
                })
                .collect(),
            stepped,
            n_steps: ds.runs.len(),
            steps: ds
                .runs
                .iter()
                .enumerate()
                .map(|(i, r)| StepInfo {
                    index: i,
                    params: r.params.to_vec(),
                    n_points: r.len(),
                })
                .collect(),
            has_op: self.op.is_some() || ds.analysis == AnalysisKind::Operating,
        }
    }

    fn var(&self, name: &str) -> Option<usize> {
        let ds = &self.main;
        ds.var_index(name).or_else(|| {
            // `out` → `V(out)`; `x` → axis
            let n = name.trim();
            if n.eq_ignore_ascii_case("x") {
                return Some(0);
            }
            ds.var_index(&format!("V({n})"))
        })
    }

    fn step_list(&self, steps: Option<&[usize]>) -> Result<Vec<usize>, String> {
        let n = self.main.runs.len();
        match steps {
            None | Some([]) => Ok((0..n).collect()),
            Some(v) => {
                for &s in v {
                    if s >= n {
                        return Err(format!(
                            "step index {s} is out of range; there are {n} step(s), valid indices are 0..{}",
                            n.saturating_sub(1)
                        ));
                    }
                }
                Ok(v.to_vec())
            }
        }
    }

    /// Read signals with an x window, step selection and point budget.
    pub fn read(&self, req: &ReadRequest) -> Result<Value, String> {
        if req.signals.is_empty() {
            return Err("'signals' must be a non-empty array of signal names".into());
        }
        if let (Some(a), Some(b)) = (req.x_min, req.x_max)
            && !(a.is_finite() && b.is_finite() && a <= b)
        {
            return Err("x_min and x_max must be finite with x_min <= x_max".into());
        }
        let ds = &self.main;
        let mut idx = Vec::new();
        let mut unknown = Vec::new();
        for s in &req.signals {
            match self.var(s) {
                Some(0) => {}
                Some(i) => {
                    if !idx.contains(&i) {
                        idx.push(i)
                    }
                }
                None => unknown.push(s.clone()),
            }
        }
        if idx.is_empty() && !req.signals.iter().any(|s| self.var(s) == Some(0)) {
            return Err(format!(
                "none of the requested signals exist; available: {}",
                self.signals().join(", ")
            ));
        }
        let steps = self.step_list(req.steps.as_deref())?;
        let complex = ds.is_complex();
        let polar = req.complex_format == ComplexFormat::Polar;
        let series_per_signal = if complex { 2 } else { 1 };
        let n_series = 1 + idx.len() * series_per_signal;
        // select points per step
        let mut selections = Vec::new();
        let mut total = 0usize;
        for &s in &steps {
            let run = &ds.runs[s];
            let x = run.axis();
            let mut pts: Vec<usize> = (0..x.len())
                .filter(|&i| {
                    req.x_min.is_none_or(|a| x[i] >= a) && req.x_max.is_none_or(|b| x[i] <= b)
                })
                .collect();
            if let Some(budget) = req.max_points
                && pts.len() > budget.max(2)
            {
                pts = decimate_indices(ds, s, &idx, &pts, budget.max(2));
            }
            total += pts.len();
            selections.push((s, pts));
        }
        if total == 0 && (req.x_min.is_some() || req.x_max.is_some()) {
            return Err(format!(
                "the x window selected no points (x axis is '{}')",
                self.x_name()
            ));
        }
        let values_required = total * n_series;
        let max_values = req.max_values.unwrap_or(10_000);
        if max_values >= 0 && values_required > max_values as usize {
            return Err(format!(
                "the read needs {values_required} values ({total} points x {n_series} series) but max_values is {max_values}; request fewer signals, fewer steps, a narrower x window, a 'max_points' budget, or raise 'max_values'"
            ));
        }
        let num = |v: f64| -> Value {
            if !v.is_finite() {
                Value::Null
            } else if self.double {
                json!(v)
            } else {
                json!(v as f32)
            }
        };
        let block = |s: usize, pts: &[usize]| -> Value {
            let run = &ds.runs[s];
            let mut data = Map::new();
            let x = run.axis();
            data.insert(
                "x".into(),
                Value::Array(pts.iter().map(|&i| json!(x[i])).collect()),
            );
            for &v in &idx {
                let name = ds.variables[v].name.clone();
                if complex {
                    let c = run.columns.complex(v);
                    let (a, b): (Vec<Value>, Vec<Value>) = pts
                        .iter()
                        .map(|&i| {
                            let z = c[i];
                            if polar {
                                (num(20.0 * z.norm().log10()), num(z.arg().to_degrees()))
                            } else {
                                (num(z.re), num(z.im))
                            }
                        })
                        .unzip();
                    let (ka, kb) = if polar {
                        ("mag_db20", "phase_deg")
                    } else {
                        ("real", "imag")
                    };
                    data.insert(name, json!({ka: a, kb: b}));
                } else {
                    let c = &run.columns;
                    data.insert(
                        name,
                        Value::Array(pts.iter().map(|&i| num(c.get(v, i).re)).collect()),
                    );
                }
            }
            Value::Object(data)
        };
        let stepped = ds.is_stepped();
        let mut out = json!({
            "path": self.path,
            "analysis": ds.analysis.plotname(),
            "complex": complex,
            "x_name": self.x_name(),
            "stepped": stepped,
            "n_steps": ds.runs.len(),
            "n_points": ds.total_points(),
            "n_points_returned": total,
            "n_series": n_series,
            "values_required": values_required,
            "max_values": max_values,
            "precision": if self.double { "double" } else { "single" },
            "unknown_signals": unknown,
        });
        if complex {
            out["complex_format"] = json!(if polar { "polar" } else { "cartesian" });
        }
        if let Some(a) = req.x_min {
            out["x_min"] = json!(a);
        }
        if let Some(b) = req.x_max {
            out["x_max"] = json!(b);
        }
        if stepped {
            out["steps"] = Value::Array(
                selections
                    .iter()
                    .map(|(s, pts)| {
                        let params: Map<String, Value> = ds.runs[*s]
                            .params
                            .iter()
                            .map(|(k, v)| (k.clone(), json!(v)))
                            .collect();
                        json!({"index": s, "params": params, "n_points": pts.len(), "data": block(*s, pts)})
                    })
                    .collect(),
            );
        } else if let Some((s, pts)) = selections.first() {
            out["data"] = block(*s, pts);
        }
        Ok(out)
    }

    /// Value of a signal at `x` (linear interpolation) in one step.
    pub fn value_at(&self, signal: &str, x: f64, step: usize) -> Result<Complex64, String> {
        let v = self
            .var(signal)
            .ok_or_else(|| format!("no signal {signal}"))?;
        let run = self
            .main
            .runs
            .get(step)
            .ok_or_else(|| format!("no step {step}"))?;
        let axis = run.axis();
        if axis.len() == 1 {
            return Ok(run.columns.get(v, 0));
        }
        Ok(interp::interp_complex(&axis, &run.columns.complex(v), x))
    }

    /// Summary statistics of one signal in one step over an optional x window.
    pub fn stats(
        &self,
        signal: &str,
        step: usize,
        x_min: Option<f64>,
        x_max: Option<f64>,
    ) -> Result<Stats, String> {
        let v = self.var(signal).ok_or_else(|| {
            format!(
                "no signal {signal}; available: {}",
                self.signals().join(", ")
            )
        })?;
        let run = self
            .main
            .runs
            .get(step)
            .ok_or_else(|| format!("step {step} out of range"))?;
        let ax = run.axis();
        let complex = self.main.is_complex();
        let ys: Vec<f64> = if complex {
            run.columns
                .complex(v)
                .iter()
                .map(|z| 20.0 * z.norm().log10())
                .collect()
        } else {
            run.columns.real(v)
        };
        let (x, y): (Vec<f64>, Vec<f64>) = ax
            .iter()
            .zip(&ys)
            .filter(|(x, _)| x_min.is_none_or(|a| **x >= a) && x_max.is_none_or(|b| **x <= b))
            .map(|(a, b)| (*a, *b))
            .unzip();
        let mut st = compute_stats(&x, &y);
        st.signal = self.main.variables[v].name.clone();
        st.step = step;
        st.unit = if complex {
            "dB"
        } else {
            unit_of(self.main.variables[v].kind)
        }
        .into();
        Ok(st)
    }

    /// Operating-point values: of `.op.raw`, or of an `.op` analysis (per step).
    pub fn op_point(&self) -> Option<Vec<OpPoint>> {
        let ds = match (&self.op, self.main.analysis) {
            (Some(op), _) => op,
            (None, AnalysisKind::Operating | AnalysisKind::TransferFunction) => &self.main,
            _ => return None,
        };
        Some(
            ds.runs
                .iter()
                .enumerate()
                .map(|(k, r)| OpPoint {
                    step: k,
                    params: r.params.clone(),
                    values: ds
                        .variables
                        .iter()
                        .enumerate()
                        .filter(|(_, v)| !matches!(v.kind, VarKind::Param | VarKind::Temperature))
                        .map(|(i, v)| OpValue {
                            name: v.name.clone(),
                            unit: unit_of(v.kind).into(),
                            value: r.columns.get(i, 0).re,
                        })
                        .collect(),
                })
                .collect(),
        )
    }

    /// Evaluate `.meas` statements against these results. Lines may omit the
    /// leading `.meas`.
    pub fn measure(&self, statements: &[String]) -> MeasOutcome {
        let mut text = String::from("* ad-hoc\n");
        for s in statements {
            for l in s.lines() {
                let t = l.trim();
                if t.is_empty() {
                    continue;
                }
                let lower = t.to_ascii_lowercase();
                if lower.starts_with(".meas") || lower.starts_with(".option") || t.starts_with('+')
                {
                    text += t;
                } else {
                    text += ".meas ";
                    text += t;
                }
                text += "\n";
            }
        }
        // Use the dataset matching each statement's analysis when possible.
        let report = meas::measure_netlist(&text, &self.main, &[]);
        let mut errors: Vec<String> = report
            .syntax_errors
            .iter()
            .map(|e| format!("{e} in `{}`", e.text))
            .collect();
        let mut values = meas_values(&report);
        let mut log = report.log_text();
        if let Some(op) = &self.op {
            let rop = meas::measure_netlist(&text, op, &[]);
            let have: Vec<String> = values.iter().map(|v| v.name.clone()).collect();
            let extra: Vec<MeasValue> = meas_values(&rop)
                .into_iter()
                .filter(|v| !have.contains(&v.name))
                .collect();
            if !extra.is_empty() {
                log += &rop.log_text();
                values.extend(extra);
            }
        }
        let names: Vec<String> = report.statements.iter().map(|s| s.name.clone()).collect();
        for n in names {
            if !values.iter().any(|v| v.name == n) {
                errors.push(format!(
                    "{n}: not evaluated (its analysis type does not match the {} results)",
                    self.main.analysis.meas_keyword()
                ));
            }
        }
        let _ = &report as &MeasReport;
        MeasOutcome {
            measurements: values,
            log: log.replace("\r\n", "\n"),
            errors,
        }
    }

    /// CSV of the selected signals in one step (`x,<sig>...`); complex
    /// signals get `re`/`im` columns.
    pub fn csv(&self, signals: &[String], step: usize) -> Result<String, String> {
        let run = self
            .main
            .runs
            .get(step)
            .ok_or_else(|| format!("step {step} out of range"))?;
        let mut idx = Vec::new();
        for s in signals {
            idx.push(self.var(s).ok_or_else(|| format!("no signal {s}"))?);
        }
        if idx.is_empty() {
            idx = (1..self.main.variables.len()).collect();
        }
        let complex = self.main.is_complex();
        let mut s = self.x_name();
        for &i in &idx {
            let n = &self.main.variables[i].name;
            if complex {
                s += &format!(",{n} re,{n} im");
            } else {
                s += &format!(",{n}");
            }
        }
        s += "\n";
        let x = run.axis();
        for p in 0..x.len() {
            s += &format!("{:e}", x[p]);
            for &i in &idx {
                let z = run.columns.get(i, p);
                if complex {
                    s += &format!(",{:e},{:e}", z.re, z.im);
                } else {
                    s += &format!(",{:e}", z.re);
                }
            }
            s += "\n";
        }
        Ok(s)
    }

    /// Export signals to a SQLite database (`run`, `steps`, `step_params`,
    /// `signals` and `samples` tables).
    pub fn export_sqlite(&self, req: &ExportRequest) -> Result<Value, String> {
        let db = &req.db_path;
        let existed = db.exists();
        if existed && req.no_overwrite {
            return Err(format!(
                "'{}' already exists and no_overwrite is true",
                db.display()
            ));
        }
        let ds = &self.main;
        let mut idx = Vec::new();
        let mut unknown = Vec::new();
        let sigs: Vec<String> = if req.signals.is_empty() {
            self.signals()
        } else {
            req.signals.clone()
        };
        for s in &sigs {
            match self.var(s) {
                Some(0) => {}
                Some(i) if !idx.contains(&i) => idx.push(i),
                Some(_) => {}
                None => unknown.push(s.clone()),
            }
        }
        if idx.is_empty() {
            return Err("none of the requested signals exist".into());
        }
        let steps = self.step_list(req.steps.as_deref())?;
        let complex = ds.is_complex();
        let polar = req.complex_format == ComplexFormat::Polar;
        if existed {
            std::fs::remove_file(db)
                .map_err(|e| format!("could not overwrite '{}': {e}", db.display()))?;
        }
        let x_name = self.x_name();
        let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
        let mut cols = vec![q(&x_name)];
        for &i in &idx {
            let n = &ds.variables[i].name;
            if complex {
                let (a, b) = if polar {
                    ("mag_db20", "phase_deg")
                } else {
                    ("real", "imag")
                };
                cols.push(q(&format!("{n}|{a}")));
                cols.push(q(&format!("{n}|{b}")));
            } else {
                cols.push(q(n));
            }
        }
        if cols.len() + 2 > 2000 {
            return Err("too many columns: the database format allows 2000 columns".into());
        }
        let write = || -> rusqlite::Result<usize> {
            let mut c = rusqlite::Connection::open(db)?;
            c.execute_batch("PRAGMA journal_mode = OFF; PRAGMA synchronous = OFF;")?;
            c.execute_batch(
                "CREATE TABLE run (source_path TEXT, analysis TEXT, x_name TEXT, complex INTEGER, complex_format TEXT, precision TEXT, stepped INTEGER, n_steps INTEGER, n_points INTEGER);
                 CREATE TABLE steps (step INTEGER PRIMARY KEY, n_points INTEGER);
                 CREATE TABLE step_params (step INTEGER, name TEXT, value REAL);
                 CREATE TABLE signals (signal INTEGER PRIMARY KEY, name TEXT, var_index INTEGER);",
            )?;
            let col_defs: Vec<String> = cols.iter().map(|c| format!("{c} REAL")).collect();
            c.execute_batch(&format!(
                "CREATE TABLE samples (step INTEGER, point INTEGER, {}, PRIMARY KEY (step, point));",
                col_defs.join(", ")
            ))?;
            let tx = c.transaction()?;
            let mut n_rows = 0usize;
            tx.execute(
                "INSERT INTO run VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                rusqlite::params![
                    self.path.as_ref().map(|p| p.display().to_string()),
                    ds.analysis.plotname(),
                    x_name,
                    complex as i64,
                    complex.then_some(if polar { "polar" } else { "cartesian" }),
                    if self.double { "double" } else { "single" },
                    ds.is_stepped() as i64,
                    ds.runs.len() as i64,
                    ds.total_points() as i64
                ],
            )?;
            for (k, &i) in idx.iter().enumerate() {
                tx.execute(
                    "INSERT INTO signals VALUES (?1, ?2, ?3)",
                    rusqlite::params![k as i64, ds.variables[i].name, i as i64],
                )?;
            }
            let placeholders: Vec<String> =
                (0..cols.len() + 2).map(|k| format!("?{}", k + 1)).collect();
            {
                let mut ins = tx.prepare(&format!(
                    "INSERT INTO samples VALUES ({})",
                    placeholders.join(", ")
                ))?;
                let fin = |v: f64| if v.is_finite() { Some(v) } else { None };
                for &s in &steps {
                    let run = &ds.runs[s];
                    tx.execute(
                        "INSERT INTO steps VALUES (?1, ?2)",
                        rusqlite::params![s as i64, run.len() as i64],
                    )?;
                    for (k, v) in &run.params {
                        tx.execute(
                            "INSERT INTO step_params VALUES (?1, ?2, ?3)",
                            rusqlite::params![s as i64, k, v],
                        )?;
                    }
                    let x = run.axis();
                    for p in 0..x.len() {
                        if req.x_min.is_some_and(|a| x[p] < a)
                            || req.x_max.is_some_and(|b| x[p] > b)
                        {
                            continue;
                        }
                        let mut row: Vec<rusqlite::types::Value> =
                            vec![(s as i64).into(), (p as i64).into(), x[p].into()];
                        for &i in &idx {
                            let z = run.columns.get(i, p);
                            let vals = if complex {
                                if polar {
                                    vec![fin(20.0 * z.norm().log10()), fin(z.arg().to_degrees())]
                                } else {
                                    vec![fin(z.re), fin(z.im)]
                                }
                            } else {
                                vec![fin(z.re)]
                            };
                            for v in vals {
                                row.push(match v {
                                    Some(v) => v.into(),
                                    None => rusqlite::types::Value::Null,
                                });
                            }
                        }
                        ins.execute(rusqlite::params_from_iter(row))?;
                        n_rows += 1;
                    }
                }
            }
            tx.commit()?;
            Ok(n_rows)
        };
        let n_rows = write().map_err(|e| {
            format!(
                "failed to write the SQLite database '{}': {e}",
                db.display()
            )
        })?;
        Ok(json!({
            "db_path": db,
            "overwritten": existed,
            "n_signals_exported": idx.len(),
            "n_rows": n_rows,
            "path": self.path,
            "analysis": ds.analysis.plotname(),
            "complex": complex,
            "x_name": x_name,
            "precision": if self.double { "double" } else { "single" },
            "stepped": ds.is_stepped(),
            "n_steps": ds.runs.len(),
            "n_points": ds.total_points(),
            "unknown_signals": unknown,
        }))
    }
}

/// Indices that keep each signal's min and max per x bucket (plus the ends),
/// so a decimated trace still shows every peak.
fn decimate_indices(
    ds: &Dataset,
    step: usize,
    vars: &[usize],
    pts: &[usize],
    budget: usize,
) -> Vec<usize> {
    let run = &ds.runs[step];
    let x = run.axis();
    let nv = vars.len().max(1);
    let buckets = (budget.saturating_sub(2) / (2 * nv)).max(1);
    let (x0, x1) = (x[pts[0]], x[pts[pts.len() - 1]]);
    let span = x1 - x0;
    let cols: Vec<Vec<f64>> = vars
        .iter()
        .map(|&v| {
            if ds.is_complex() {
                run.columns.complex(v).iter().map(|z| z.norm()).collect()
            } else {
                run.columns.real(v)
            }
        })
        .collect();
    let mut keep = vec![pts[0], pts[pts.len() - 1]];
    let mut start = 0;
    for b in 0..buckets {
        let hi = if b + 1 == buckets {
            f64::INFINITY
        } else if span > 0.0 {
            x0 + span * (b + 1) as f64 / buckets as f64
        } else {
            f64::INFINITY
        };
        let mut end = start;
        while end < pts.len()
            && (x[pts[end]] < hi || span <= 0.0 && end - start < pts.len() / buckets)
        {
            end += 1;
        }
        if end > start {
            if vars.is_empty() {
                keep.push(pts[start]);
            }
            for c in &cols {
                let (mut imin, mut imax) = (pts[start], pts[start]);
                for &i in &pts[start..end] {
                    if c[i] < c[imin] {
                        imin = i;
                    }
                    if c[i] > c[imax] {
                        imax = i;
                    }
                }
                keep.push(imin);
                keep.push(imax);
            }
        }
        start = end;
    }
    keep.sort_unstable();
    keep.dedup();
    keep
}

fn unit_of(k: VarKind) -> &'static str {
    match k {
        VarKind::Voltage => "V",
        VarKind::Current | VarKind::DeviceCurrent | VarKind::SubcktCurrent => "A",
        VarKind::Time => "s",
        VarKind::Frequency => "Hz",
        VarKind::Temperature => "°C",
        _ => "",
    }
}

/// Summary statistics of a waveform.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Stats {
    pub signal: String,
    pub step: usize,
    pub unit: String,
    pub n_points: usize,
    pub x_start: f64,
    pub x_end: f64,
    pub min: f64,
    pub x_at_min: f64,
    pub max: f64,
    pub x_at_max: f64,
    pub peak_to_peak: f64,
    /// Mean over x (trapezoidal integral / span).
    pub avg: f64,
    pub rms: f64,
    pub initial: f64,
    #[serde(rename = "final")]
    pub final_value: f64,
    /// 10 %–90 % time of the first transition from `initial` towards `final`.
    pub rise_time: Option<f64>,
    /// 90 %–10 % time when the signal settles lower than it started.
    pub fall_time: Option<f64>,
    /// Peak beyond the final value, in % of the step size.
    pub overshoot_pct: Option<f64>,
    /// Time after `x_start` after which the signal stays within 2 % of the step size of `final`.
    pub settling_time: Option<f64>,
}

fn crossing(x: &[f64], y: &[f64], level: f64, rising: bool, from: usize) -> Option<(f64, usize)> {
    for i in from.max(1)..y.len() {
        let (a, b) = (y[i - 1], y[i]);
        let hit = if rising {
            a < level && b >= level
        } else {
            a > level && b <= level
        };
        if hit {
            let t = if b != a {
                x[i - 1] + (level - a) * (x[i] - x[i - 1]) / (b - a)
            } else {
                x[i]
            };
            return Some((t, i));
        }
    }
    None
}

/// Statistics of `y(x)`.
pub fn compute_stats(x: &[f64], y: &[f64]) -> Stats {
    let n = y.len();
    let mut st = Stats {
        n_points: n,
        ..Default::default()
    };
    if n == 0 {
        return st;
    }
    st.x_start = x[0];
    st.x_end = x[n - 1];
    let (mut imin, mut imax) = (0, 0);
    for i in 0..n {
        if y[i] < y[imin] {
            imin = i;
        }
        if y[i] > y[imax] {
            imax = i;
        }
    }
    st.min = y[imin];
    st.max = y[imax];
    st.x_at_min = x[imin];
    st.x_at_max = x[imax];
    st.peak_to_peak = st.max - st.min;
    st.initial = y[0];
    st.final_value = y[n - 1];
    let span = x[n - 1] - x[0];
    if n == 1 || span == 0.0 {
        st.avg = y.iter().sum::<f64>() / n as f64;
        st.rms = (y.iter().map(|v| v * v).sum::<f64>() / n as f64).sqrt();
    } else {
        let (mut s1, mut s2) = (0.0, 0.0);
        for i in 1..n {
            let dx = x[i] - x[i - 1];
            s1 += 0.5 * (y[i] + y[i - 1]) * dx;
            // exact integral of a linear segment squared
            s2 += dx * (y[i - 1] * y[i - 1] + y[i - 1] * y[i] + y[i] * y[i]) / 3.0;
        }
        st.avg = s1 / span;
        st.rms = (s2 / span).max(0.0).sqrt();
    }
    let delta = st.final_value - st.initial;
    let scale = st.peak_to_peak.max(f64::MIN_POSITIVE);
    // Step-response metrics only make sense when the signal ends somewhere
    // else than it started (not for periodic signals).
    if delta.abs() > 0.1 * scale && n > 2 {
        let rising = delta > 0.0;
        let l10 = st.initial + 0.1 * delta;
        let l90 = st.initial + 0.9 * delta;
        if let Some((t10, i10)) = crossing(x, y, l10, rising, 1)
            && let Some((t90, _)) = crossing(x, y, l90, rising, i10)
        {
            if rising {
                st.rise_time = Some(t90 - t10);
            } else {
                st.fall_time = Some(t90 - t10);
            }
        }
        let peak = if rising { st.max } else { st.min };
        st.overshoot_pct = Some((100.0 * (peak - st.final_value) / delta).max(0.0));
        let band = 0.02 * delta.abs();
        let last_out = (0..n).rev().find(|&i| (y[i] - st.final_value).abs() > band);
        st.settling_time = Some(match last_out {
            None => 0.0,
            Some(i) if i + 1 < n => x[i + 1] - x[0],
            Some(_) => span,
        });
    }
    st
}

/// Signal list entry.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SignalInfo {
    pub name: String,
    /// `voltage`, `device_current`, ...
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StepInfo {
    pub index: usize,
    pub params: Vec<(String, f64)>,
    pub n_points: usize,
}

/// What a results file holds (no sample data).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ResultsInfo {
    pub path: Option<PathBuf>,
    pub title: String,
    pub analysis: String,
    pub complex: bool,
    pub x_name: String,
    /// Total points over all steps.
    pub n_points: usize,
    /// `single` or `double`.
    pub precision: String,
    pub signals: Vec<SignalInfo>,
    pub stepped: bool,
    pub n_steps: usize,
    pub steps: Vec<StepInfo>,
    pub has_op: bool,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum ComplexFormat {
    /// Real and imaginary parts.
    #[default]
    Cartesian,
    /// Magnitude in dB (20·log10) and phase in degrees.
    Polar,
}

/// A waveform read.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct ReadRequest {
    /// Signal names as listed by the results info (`V(out)`, `I(R1)`); a bare
    /// node name `out` means `V(out)`.
    pub signals: Vec<String>,
    /// 0-based step indices (default: all).
    pub steps: Option<Vec<usize>>,
    pub x_min: Option<f64>,
    pub x_max: Option<f64>,
    /// Decimate each step to at most this many points, keeping per-bucket
    /// minima and maxima so peaks survive.
    pub max_points: Option<usize>,
    /// Refuse reads larger than this many values (points × series; default
    /// 10000, -1 for unlimited).
    pub max_values: Option<i64>,
    pub complex_format: ComplexFormat,
}

/// A SQLite export.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ExportRequest {
    /// Signals to export (default: all).
    #[serde(default)]
    pub signals: Vec<String>,
    /// Output database file.
    pub db_path: PathBuf,
    #[serde(default)]
    pub no_overwrite: bool,
    #[serde(default)]
    pub steps: Option<Vec<usize>>,
    #[serde(default)]
    pub x_min: Option<f64>,
    #[serde(default)]
    pub x_max: Option<f64>,
    #[serde(default)]
    pub complex_format: ComplexFormat,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct OpValue {
    pub name: String,
    pub unit: String,
    pub value: f64,
}

/// Operating point of one step.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct OpPoint {
    pub step: usize,
    pub params: Vec<(String, f64)>,
    pub values: Vec<OpValue>,
}

/// Result of ad-hoc measurements.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct MeasOutcome {
    pub measurements: Vec<MeasValue>,
    /// The lines LTspice would print in the log.
    pub log: String,
    pub errors: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tspice_wave::dataset::{Columns, Run, Variable};

    fn step_ds() -> Dataset {
        let t: Vec<f64> = (0..=1000).map(|i| i as f64 * 1e-6).collect();
        // second-order step response with overshoot
        let y: Vec<f64> = t
            .iter()
            .map(|&t| {
                let w = 2.0 * std::f64::consts::PI * 10e3;
                let z = 0.3f64;
                let wd = w * (1.0 - z * z).sqrt();
                1.0 - (-z * w * t).exp()
                    * ((wd * t).cos() + z / (1.0 - z * z).sqrt() * (wd * t).sin())
            })
            .collect();
        Dataset {
            title: "t".into(),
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
        }
    }

    #[test]
    fn stats_of_step_response() {
        let r = Results::from_run(None, step_ds(), None, None, true);
        let s = r.stats("out", 0, None, None).unwrap();
        assert_eq!(s.signal, "V(out)");
        assert!((s.final_value - 1.0).abs() < 0.01);
        let os = s.overshoot_pct.unwrap();
        assert!((os - 37.2).abs() < 2.0, "overshoot {os}");
        assert!(s.rise_time.unwrap() > 5e-6 && s.rise_time.unwrap() < 30e-6);
        assert!(s.settling_time.unwrap() > 100e-6);
        assert!(s.max > 1.3);
    }

    #[test]
    fn read_with_budget_and_errors() {
        let r = Results::from_run(None, step_ds(), None, None, false);
        let v = r
            .read(&ReadRequest {
                signals: vec!["V(out)".into(), "nope".into()],
                max_points: Some(100),
                ..Default::default()
            })
            .unwrap();
        let n = v["n_points_returned"].as_u64().unwrap();
        assert!(n <= 100 && n > 20, "{n}");
        assert_eq!(v["unknown_signals"][0], "nope");
        assert_eq!(v["data"]["V(out)"].as_array().unwrap().len() as u64, n);
        // the peak survives decimation
        let peak = v["data"]["V(out)"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_f64().unwrap())
            .fold(f64::MIN, f64::max);
        let s = r.stats("V(out)", 0, None, None).unwrap();
        assert!((peak - s.max).abs() < 1e-6);
        assert!(
            r.read(&ReadRequest {
                signals: vec!["V(out)".into()],
                max_values: Some(10),
                ..Default::default()
            })
            .is_err()
        );
        let w = r
            .read(&ReadRequest {
                signals: vec!["V(out)".into()],
                x_min: Some(1e-4),
                x_max: Some(2e-4),
                ..Default::default()
            })
            .unwrap();
        let n = w["n_points_returned"].as_u64().unwrap();
        assert!((100..=101).contains(&n), "{n}");
    }

    #[test]
    fn adhoc_meas_and_csv() {
        let r = Results::from_run(None, step_ds(), None, None, true);
        let m = r.measure(&[
            "tran vmax MAX V(out)".into(),
            ".meas tran t50 WHEN V(out)=0.5".into(),
        ]);
        assert!(m.errors.is_empty(), "{:?}", m.errors);
        assert_eq!(m.measurements.len(), 2);
        assert!(m.measurements[0].value.unwrap() > 1.3);
        assert!(m.log.contains("vmax: MAX(V(out))="));
        let csv = r.csv(&["V(out)".into()], 0).unwrap();
        assert!(csv.starts_with("time,V(out)\n"));
        assert_eq!(csv.lines().count(), 1002);
    }
}
