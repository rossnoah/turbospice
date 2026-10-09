//! `.meas` evaluation over a [`Dataset`], LTspice-compatible log output and
//! the `.meas` SQLite database.
//!
//! Behaviour follows `re/docs/spec/dot-commands.md` §3.1 and the oracle
//! findings in `re/docs/formats/netlist-and-log.md` §B.3.0.

pub mod db;
pub mod expr;
pub mod format;
pub mod parse;

pub use format::{ComplexFormat, MeasOptions};
pub use parse::{
    Cond, Count, Direction, MeasKind, MeasStatement, RangeOp, parse_meas, parse_netlist_meas,
};

use crate::dataset::{AnalysisKind, Dataset, Run};
use crate::interp::{Edge, crossings_of, segment};
use expr::{BuiltinParser, EvalEnv, ExprParser, Value};
use num_complex::Complex64;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

type C = Complex64;

/// Outcome of one measurement in one run.
#[derive(Debug, Clone, PartialEq)]
pub struct MeasResult {
    pub name: String,
    /// Measured ordinate (FIND/DERIV/range op/PARAM) or TARG-TRIG distance.
    pub value: Option<C>,
    /// Whether `value` is reported as complex (AC FIND/MAX/MIN/PP/PARAM).
    pub complex: bool,
    /// Abscissa of a point measurement (FIND ... AT/WHEN, WHEN).
    pub at: Option<f64>,
    pub from: Option<f64>,
    pub to: Option<f64>,
    pub success: bool,
    /// Why it failed, if it did.
    pub error: Option<String>,
}

impl MeasResult {
    fn fail(name: &str, why: impl Into<String>) -> MeasResult {
        MeasResult {
            name: name.to_string(),
            value: None,
            complex: false,
            at: None,
            from: None,
            to: None,
            success: false,
            error: Some(why.into()),
        }
    }

    /// The number a `.meas` result contributes when referenced by name
    /// (WHEN gives its abscissa).
    pub fn scalar(&self) -> Option<C> {
        self.value.or(self.at.map(|x| C::new(x, 0.0)))
    }
}

/// Evaluate measurements for one run of a dataset.
///
/// `params` are `.param`/`.step` values visible to expressions (the run's
/// own step parameters are added automatically). Statements whose analysis
/// filter doesn't match the dataset are skipped (they produce no result).
pub fn evaluate_run(
    stmts: &[MeasStatement],
    ds: &Dataset,
    run: usize,
    params: &[(String, f64)],
) -> Vec<MeasResult> {
    evaluate_run_with(stmts, ds, run, params, &BuiltinParser)
}

/// Like [`evaluate_run`] with a custom expression parser (e.g. `tspice-expr`).
pub fn evaluate_run_with(
    stmts: &[MeasStatement],
    ds: &Dataset,
    run: usize,
    params: &[(String, f64)],
    parser: &dyn ExprParser,
) -> Vec<MeasResult> {
    let active: Vec<&MeasStatement> = stmts
        .iter()
        .filter(|s| s.analysis.is_none_or(|a| a == ds.analysis))
        .collect();
    let r = &ds.runs[run];
    let mut scalars: HashMap<String, C> = HashMap::new();
    for (k, v) in params.iter().chain(&r.params) {
        scalars.insert(k.to_lowercase(), C::new(*v, 0.0));
    }
    let ev = Evaluator {
        ds,
        run: r,
        axis: r.axis(),
        parser,
        stmts: active.clone(),
        scalars: RefCell::new(scalars),
        results: RefCell::new(HashMap::new()),
        in_progress: RefCell::new(Vec::new()),
        cursor: RefCell::new(None),
        cache: RefCell::new(HashMap::new()),
    };
    active.iter().map(|s| ev.measure(s)).collect()
}

/// Evaluate measurements over every run. A stepped `.op` is measured as
/// LTspice's stepped "Operating Point" plot (see [`stepped_op_plot`]).
pub fn evaluate(
    stmts: &[MeasStatement],
    ds: &Dataset,
    params: &[(String, f64)],
) -> Vec<Vec<MeasResult>> {
    match stepped_op_plot(ds) {
        Some(g) => evaluate_runs(stmts, &g, params),
        None => evaluate_runs(stmts, ds, params),
    }
}

fn evaluate_runs(
    stmts: &[MeasStatement],
    ds: &Dataset,
    params: &[(String, f64)],
) -> Vec<Vec<MeasResult>> {
    (0..ds.runs.len())
        .map(|r| evaluate_run(stmts, ds, r, params))
        .collect()
}

/// A stepped `.op` (one single-point run per step, the innermost step value
/// as first vector) regrouped as LTspice's stepped
/// "Operating Point" plot, which `.meas` sees: one run per combination of the
/// outer steps, its points sorted by the innermost step value (oracle
/// OQ-D3). Without the outer step parameters (data read back from a `.raw`)
/// a new group starts wherever the axis restarts. `None` when `ds` is not a stepped `.op`.
pub fn stepped_op_plot(ds: &Dataset) -> Option<Dataset> {
    use crate::dataset::Columns;
    // only a stepped .op has more than one operating point
    if ds.analysis != AnalysisKind::Operating || ds.total_points() < 2 {
        return None;
    }
    let by_params =
        ds.runs.len() > 1 && ds.runs.iter().all(|r| r.len() == 1 && r.params.len() >= 2);
    type Group = (Vec<(String, f64)>, Vec<Vec<f64>>);
    let mut groups: Vec<Group> = Vec::new();
    let mut last = f64::INFINITY;
    for r in &ds.runs {
        let Columns::Real(cols) = &r.columns else {
            return None;
        };
        for k in 0..r.len() {
            let point: Vec<f64> = cols.iter().map(|c| c[k]).collect();
            if by_params {
                let outer = r.params[1..].to_vec();
                match groups.iter_mut().find(|(o, _)| *o == outer) {
                    Some((_, pts)) => pts.push(point),
                    None => groups.push((outer, vec![point])),
                }
            } else {
                if point[0] <= last {
                    groups.push((Vec::new(), Vec::new()));
                }
                last = point[0];
                groups.last_mut()?.1.push(point);
            }
        }
    }
    if !by_params && groups.len() == ds.runs.len() {
        return None; // already one run per outer step
    }
    let n = ds.variables.len();
    let mut out = ds.clone();
    out.runs = groups
        .into_iter()
        .map(|(outer, mut pts)| {
            pts.sort_by(|a, b| a[0].total_cmp(&b[0]));
            Run {
                params: outer,
                columns: Columns::Real(
                    (0..n).map(|i| pts.iter().map(|p| p[i]).collect()).collect(),
                ),
                digital: Vec::new(),
            }
        })
        .collect();
    Some(out)
}

/// Everything a simulator front end needs to emit LTspice-style `.meas` output.
#[derive(Debug, Clone)]
pub struct MeasReport {
    pub statements: Vec<MeasStatement>,
    /// Statements that failed to parse (LTspice reports these as syntax errors).
    pub syntax_errors: Vec<parse::MeasSyntaxError>,
    /// `results[run]`, in statement order (statements for other analyses omitted).
    pub results: Vec<Vec<MeasResult>>,
    pub options: MeasOptions,
    /// Step parameters per run (for the `.db`).
    pub steps: Vec<Vec<(String, f64)>>,
    pub analysis: AnalysisKind,
}

impl MeasReport {
    /// The `.meas` block of the `.log` (CRLF line ends, as LTspice writes it).
    pub fn log_text(&self) -> String {
        format::meas_log(&self.statements, &self.results, &self.options)
    }

    /// Write the `.meas` SQLite database.
    pub fn write_db(&self, path: impl AsRef<std::path::Path>) -> rusqlite::Result<()> {
        db::write_db(
            path,
            &self.statements,
            &self.steps,
            &self.results,
            &self.options,
            self.analysis == AnalysisKind::Ac,
        )
    }
}

/// Parse the `.meas` lines and `.options measdgt/meascplxfmt` of a netlist
/// and evaluate them on a dataset. `params` are global `.param` values.
pub fn measure_netlist(netlist: &str, ds: &Dataset, params: &[(String, f64)]) -> MeasReport {
    let mut statements = Vec::new();
    let mut syntax_errors = Vec::new();
    for r in parse_netlist_meas(netlist) {
        match r {
            Ok(s) => statements.push(s),
            Err(e) => syntax_errors.push(e),
        }
    }
    let mut kv = Vec::new();
    for l in parse::netlist_lines(netlist) {
        let t = l.trim();
        if t.to_ascii_lowercase().starts_with(".option") {
            for tok in t.split_whitespace().skip(1) {
                if let Some((k, v)) = tok.split_once('=') {
                    kv.push((k.to_string(), v.to_string()));
                }
            }
        }
    }
    let options = MeasOptions::from_options(kv.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    measure_statements(statements, syntax_errors, options, ds, params)
}

/// Evaluate already-parsed statements (e.g. from the elaborated circuit,
/// which knows about includes and `.end`) on a dataset.
pub fn measure_statements(
    statements: Vec<MeasStatement>,
    syntax_errors: Vec<parse::MeasSyntaxError>,
    options: MeasOptions,
    ds: &Dataset,
    params: &[(String, f64)],
) -> MeasReport {
    let grouped = stepped_op_plot(ds);
    let ds = grouped.as_ref().unwrap_or(ds);
    let results = evaluate_runs(&statements, ds, params);
    MeasReport {
        statements,
        syntax_errors,
        results,
        options,
        steps: ds.runs.iter().map(|r| r.params.clone()).collect(),
        analysis: ds.analysis,
    }
}

struct Evaluator<'a> {
    ds: &'a Dataset,
    run: &'a Run,
    axis: Vec<f64>,
    parser: &'a dyn ExprParser,
    stmts: Vec<&'a MeasStatement>,
    scalars: RefCell<HashMap<String, C>>,
    results: RefCell<HashMap<String, MeasResult>>,
    in_progress: RefCell<Vec<String>>,
    /// Abscissa of the most recent point measurement: where PARAM reads waveform data.
    cursor: RefCell<Option<f64>>,
    /// Columns by trace name (as written and lower-cased), resolved once per run.
    cache: RefCell<HashMap<String, Option<Rc<Vec<C>>>>>,
}

impl Evaluator<'_> {
    /// A saved trace's samples (shared, not copied).
    fn column(&self, name: &str) -> Option<Rc<Vec<C>>> {
        if let Some(v) = self.cache.borrow().get(name) {
            return v.clone();
        }
        let key = name.to_ascii_lowercase();
        let hit = self.cache.borrow().get(&key).cloned();
        let col = match hit {
            Some(v) => v,
            None => self
                .ds
                .var_index(name)
                .map(|idx| Rc::new(self.run.columns.complex(idx))),
        };
        let mut cache = self.cache.borrow_mut();
        cache.insert(key, col.clone());
        cache.insert(name.to_string(), col.clone());
        col
    }
}

impl EvalEnv for Evaluator<'_> {
    fn axis(&self) -> &[f64] {
        &self.axis
    }
    fn complex(&self) -> bool {
        self.run.columns.is_complex()
    }
    fn trig_degrees(&self) -> bool {
        true
    }
    fn trace(&self, name: &str) -> Option<Vec<C>> {
        self.column(name).map(|c| c.as_ref().clone())
    }
    fn scalar(&self, name: &str) -> Option<C> {
        if let Some(v) = self.scalars.borrow().get(name) {
            return Some(*v);
        }
        // a measurement defined later (or not yet evaluated): evaluate on demand
        let stmt = self.stmts.iter().find(|s| s.name == name)?;
        if self.in_progress.borrow().iter().any(|n| n == name) {
            return None;
        }
        let r = self.measure(stmt);
        r.scalar()
    }
}

/// Analog-equivalent value of a digital word, as the `D(...)` vectors
/// hold it: a bit is 0, 1 or 0.5 (X, Z); a bus is its unsigned code, -1
/// if any bit is X or Z.
fn digital_level(t: &crate::dataset::DigitalTrace, w: crate::dataset::LogicWord) -> f64 {
    if t.width <= 1 {
        w.bit(0).as_f64()
    } else {
        w.value(t.width).map_or(-1.0, |v| v as f64)
    }
}

/// A range operation over `[lo, hi]` on a change list, exactly: the signal
/// is a step function of [`digital_level`] (so `AVG D(pwm)` is the duty
/// cycle to the exact edge times).
fn digital_range(
    t: &crate::dataset::DigitalTrace,
    op: RangeOp,
    lo: f64,
    hi: f64,
) -> Result<C, String> {
    let at = |x: f64| t.value_at(x).or(t.changes.first().map(|c| c.1));
    let w0 = at(lo).ok_or("no digital data")?;
    // (start, value) of each constant piece in [lo, hi]
    let mut pieces = vec![(lo, digital_level(t, w0))];
    for &(x, w) in &t.changes {
        if x > lo && x <= hi {
            pieces.push((x, digital_level(t, w)));
        }
    }
    let (mut integ, mut integ_sq) = (0.0, 0.0);
    let (mut mx, mut mn) = (f64::NEG_INFINITY, f64::INFINITY);
    for (i, &(x, v)) in pieces.iter().enumerate() {
        let end = pieces.get(i + 1).map_or(hi, |p| p.0);
        integ += v * (end - x);
        integ_sq += v * v * (end - x);
        // zero-time glitches don't count as extremes
        if end > x || pieces.len() == 1 {
            mx = mx.max(v);
            mn = mn.min(v);
        }
    }
    if mx < mn {
        mx = pieces[0].1;
        mn = mx;
    }
    let span = hi - lo;
    let last = pieces.last().expect("one piece").1;
    let v = match op {
        RangeOp::Max => mx,
        RangeOp::Min => mn,
        RangeOp::Pp => mx - mn,
        RangeOp::Integ => integ,
        RangeOp::Avg if span > 0.0 => integ / span,
        RangeOp::Avg => last,
        RangeOp::Rms if span > 0.0 => (integ_sq / span).sqrt(),
        RangeOp::Rms => last.abs(),
    };
    Ok(C::new(v, 0.0))
}

fn is_op_like(a: AnalysisKind) -> bool {
    matches!(a, AnalysisKind::Operating | AnalysisKind::TransferFunction)
}

/// LTspice evaluates `.meas` expressions on the stored traces, linearly
/// interpolated, at the data points plus `m` midpoints per data interval:
/// integrals use the midpoint rule on those `m` sub-intervals, MAX/MIN look at
/// all of them, and crossings of nonlinear expressions are solved exactly.
/// `m` is 100 for runs with fewer than 1000 points and 10 otherwise.
/// (Oracle-confirmed; see netlist-and-log.md §B.3.0.)
pub fn subdivisions(n_points: usize) -> usize {
    if n_points < 1000 { 100 } else { 10 }
}

/// Is the expression linear in the traces (so values between samples are the
/// linear interpolation of values at samples)?
fn is_linear(e: &tspice_expr::Expr) -> bool {
    use tspice_expr::{BinaryOp, Expr, UnaryOp};
    fn has_series(e: &Expr) -> bool {
        match e {
            Expr::Num(_) | Expr::Str(_) => false,
            Expr::Ident(n) => matches!(n.as_str(), "time" | "frequency" | "freq" | "omega" | "w"),
            Expr::Voltage(..) | Expr::Current(..) => true,
            Expr::Unary(_, a) => has_series(a),
            Expr::Binary(_, a, b) => has_series(a) || has_series(b),
            Expr::Call(_, args) => args.iter().any(has_series),
            Expr::Ternary(c, a, b) => has_series(c) || has_series(a) || has_series(b),
        }
    }
    match e {
        Expr::Num(_) | Expr::Ident(_) | Expr::Voltage(..) | Expr::Current(..) => true,
        Expr::Unary(UnaryOp::Neg | UnaryOp::Plus, a) => is_linear(a),
        Expr::Unary(UnaryOp::Not, a) => !has_series(a),
        Expr::Binary(BinaryOp::Add | BinaryOp::Sub, a, b) => is_linear(a) && is_linear(b),
        Expr::Binary(BinaryOp::Mul, a, b) => {
            (is_linear(a) && !has_series(b)) || (!has_series(a) && is_linear(b))
        }
        Expr::Binary(BinaryOp::Div, a, b) => is_linear(a) && !has_series(b),
        other => !has_series(other),
    }
}

/// Where an abscissa falls on the data axis: the segment `[x[i], x[i+1]]`
/// (as chosen by [`segment`]) and the clamped fraction along it.
#[derive(Debug, Clone, Copy)]
struct Loc {
    i: usize,
    t: f64,
}

/// Points per block when expressions are evaluated off the samples. Keeps the
/// temporaries in cache and memory bounded on long runs.
const CHUNK: usize = 4096;

/// Locate each of `xs` on `ax` (the same lookup as [`expr::value_at`]).
/// `hint` carries the last segment between calls, so sorted queries cost O(1)
/// each instead of a binary search.
fn locate(ax: &[f64], xs: &[f64], hint: &mut usize, out: &mut Vec<Loc>) {
    out.clear();
    let n = ax.len();
    if n < 2 {
        out.extend(xs.iter().map(|_| Loc { i: 0, t: 0.0 }));
        return;
    }
    let asc = ax[n - 1] >= ax[0];
    // `i` is what `segment()` returns for `xq` iff this holds
    let fits = |i: usize, xq: f64| {
        if asc {
            (i == 0 || ax[i] <= xq) && (i + 2 == n || ax[i + 1] > xq)
        } else {
            (i == 0 || ax[i] >= xq) && (i + 2 == n || ax[i + 1] < xq)
        }
    };
    for &xq in xs {
        let h = (*hint).min(n - 2);
        let i = if fits(h, xq) {
            h
        } else if h + 2 < n && fits(h + 1, xq) {
            h + 1
        } else {
            segment(ax, xq).expect("2 points")
        };
        *hint = i;
        let (x0, x1) = (ax[i], ax[i + 1]);
        let t = if x1 == x0 {
            0.0
        } else {
            ((xq - x0) / (x1 - x0)).clamp(0.0, 1.0)
        };
        out.push(Loc { i, t });
    }
}

/// Expression environment at arbitrary abscissas: traces are interpolated
/// from the run's samples, one block of points at a time.
struct PointEnv<'e, 'a> {
    ev: &'e Evaluator<'a>,
    xs: &'e [f64],
    locs: &'e [Loc],
}

impl EvalEnv for PointEnv<'_, '_> {
    fn axis(&self) -> &[f64] {
        self.xs
    }
    fn complex(&self) -> bool {
        self.ev.complex()
    }
    fn trig_degrees(&self) -> bool {
        true
    }
    fn trace(&self, name: &str) -> Option<Vec<C>> {
        let col = self.ev.column(name)?;
        if col.len() < 2 || self.ev.axis.len() < 2 {
            return Some(vec![col[0]; self.xs.len()]);
        }
        Some(
            self.locs
                .iter()
                .map(|l| col[l.i] + (col[l.i + 1] - col[l.i]) * l.t)
                .collect(),
        )
    }
    fn scalar(&self, name: &str) -> Option<C> {
        self.ev.scalar(name)
    }
}

/// A parsed expression plus whether it is linear in the traces.
struct Compiled {
    e: tspice_expr::Expr,
    linear: bool,
}

impl Evaluator<'_> {
    fn measure(&self, s: &MeasStatement) -> MeasResult {
        if let Some(r) = self.results.borrow().get(&s.name) {
            return r.clone();
        }
        self.in_progress.borrow_mut().push(s.name.clone());
        let r = self
            .measure_inner(s)
            .unwrap_or_else(|e| MeasResult::fail(&s.name, e));
        self.in_progress.borrow_mut().retain(|n| n != &s.name);
        if let Some(v) = r.scalar().filter(|_| r.success) {
            self.scalars.borrow_mut().insert(s.name.clone(), v);
        }
        self.results.borrow_mut().insert(s.name.clone(), r.clone());
        r
    }

    fn compile(&self, text: &str) -> Result<Compiled, String> {
        let e = self.parser.parse(text)?;
        let linear = is_linear(&e);
        Ok(Compiled { e, linear })
    }

    /// Values at the data samples.
    fn series(&self, c: &Compiled) -> Result<Value, String> {
        expr::eval(&c.e, self)
    }

    /// Values at arbitrary abscissas (traces interpolated first).
    fn eval_at(&self, c: &Compiled, xs: &[f64]) -> Result<Vec<C>, String> {
        let mut out = Vec::with_capacity(xs.len());
        self.eval_blocks(c, xs, |v| out.extend_from_slice(v))?;
        Ok(out)
    }

    /// Evaluate at `xs` block by block, handing each block's values to `sink`
    /// in order. Each block is one vectorised evaluation of the expression.
    fn eval_blocks(
        &self,
        c: &Compiled,
        xs: &[f64],
        mut sink: impl FnMut(&[C]),
    ) -> Result<(), String> {
        let mut hint = 0;
        let mut locs = Vec::with_capacity(CHUNK.min(xs.len()));
        for block in xs.chunks(CHUNK) {
            locate(&self.axis, block, &mut hint, &mut locs);
            let env = PointEnv {
                ev: self,
                xs: block,
                locs: &locs,
            };
            match expr::eval(&c.e, &env)? {
                Value::Scalar(v) => sink(&vec![v; block.len()]),
                Value::Series(v) => sink(&v),
            }
        }
        Ok(())
    }

    fn value_at(&self, c: &Compiled, x: f64) -> Result<C, String> {
        if let Some(t) = self.digital_of(&c.e)
            && let Some(w) = t.value_at(x)
        {
            // the exact value from the change list (the analog-equivalent
            // vector is only sampled at the time points)
            return Ok(C::new(digital_level(t, w), 0.0));
        }
        if c.linear {
            let s = self.series(c)?;
            Ok(expr::value_at(&self.axis, &s, x))
        } else {
            Ok(self.eval_at(c, &[x])?[0])
        }
    }

    /// Evaluate a scalar expression (AT=, TD=, VAL=, FROM=, PARAM). Waveform
    /// references are read at the cursor (last point measurement) or the last point.
    fn scalar_expr(&self, text: &str) -> Result<C, String> {
        let c = self.compile(text)?;
        match self.series(&c)? {
            Value::Scalar(v) => Ok(v),
            Value::Series(_) => {
                let x = self
                    .cursor
                    .borrow()
                    .unwrap_or_else(|| *self.axis.last().unwrap_or(&0.0));
                self.value_at(&c, x)
            }
        }
    }

    fn real_scalar(&self, text: &str) -> Result<f64, String> {
        Ok(self.scalar_expr(text)?.re)
    }

    fn ac(&self) -> bool {
        self.ds.analysis == AnalysisKind::Ac
    }

    /// The change list an expression is, if it is just `D(net)` and the run
    /// has that digital signal (`.digital` logic, docs/spec/digital.md).
    fn digital_of(&self, e: &tspice_expr::Expr) -> Option<&crate::dataset::DigitalTrace> {
        let tspice_expr::Expr::Current(f, net) = e else {
            return None;
        };
        if !f.eq_ignore_ascii_case("d") || self.run.digital.is_empty() {
            return None;
        }
        let name = format!("D({net})");
        self.run
            .digital
            .iter()
            .find(|t| t.name.eq_ignore_ascii_case(&name))
    }

    /// Crossings of `D(net) - k` (or `k - D(net)`) from the change list, at
    /// the exact change times: the signal is a step function of its
    /// analog-equivalent values (0, 1, 0.5 for X/Z; a bus's code, -1 with
    /// X/Z bits), so each change is a vertical segment at its time. `None`
    /// when the condition is not of that form.
    fn digital_crossings(
        &self,
        l: &Compiled,
        r: &Compiled,
    ) -> Result<Option<Vec<(f64, Edge)>>, String> {
        let (trace, other, sign) = match (self.digital_of(&l.e), self.digital_of(&r.e)) {
            (Some(t), None) => (t, r, 1.0),
            (None, Some(t)) => (t, l, -1.0),
            _ => return Ok(None),
        };
        let Value::Scalar(k) = self.series(other)? else {
            return Ok(None);
        };
        let Some(&(t0, w0)) = trace.changes.first() else {
            return Ok(None);
        };
        let level = |w| sign * (digital_level(trace, w) - k.re);
        let mut xs = Vec::with_capacity(2 * trace.changes.len() + 1);
        let mut d = Vec::with_capacity(xs.capacity());
        xs.push(t0.max(self.axis[0]));
        d.push(level(w0));
        let mut prev = w0;
        for &(t, w) in &trace.changes[1..] {
            xs.push(t);
            d.push(level(prev));
            xs.push(t);
            d.push(level(w));
            prev = w;
        }
        let end = *self.axis.last().expect("data");
        if end > *xs.last().expect("one point") {
            xs.push(end);
            d.push(level(prev));
        }
        Ok(Some(crossings_of(&xs, &d)))
    }

    /// Crossings of `lhs - rhs` through zero (real part).
    fn crossings(&self, c: &Cond) -> Result<Vec<(f64, Edge)>, String> {
        let l = self.compile(&c.lhs)?;
        let r = self.compile(&c.rhs)?;
        if let Some(out) = self.digital_crossings(&l, &r)? {
            return Ok(out);
        }
        let n = self.axis.len();
        let ls = self.series(&l)?.series(n);
        let rs = self.series(&r)?.series(n);
        let d: Vec<f64> = ls.iter().zip(&rs).map(|(a, b)| (a - b).re).collect();
        if l.linear && r.linear {
            return Ok(crossings_of(&self.axis, &d));
        }
        // Nonlinear: scan samples + midpoints, then solve each bracket exactly.
        let f = |x: f64| -> Result<f64, String> {
            Ok((self.value_at(&l, x)? - self.value_at(&r, x)?).re)
        };
        let sub = subdivisions(n);
        let mut xs = Vec::with_capacity(n * (sub + 1));
        for i in 0..n {
            if i > 0 {
                let (x0, x1) = (self.axis[i - 1], self.axis[i]);
                for k in 0..sub {
                    xs.push(x0 + (x1 - x0) * (k as f64 + 0.5) / sub as f64);
                }
            }
            xs.push(self.axis[i]);
        }
        let lv = self.eval_at(&l, &xs)?;
        let rv = self.eval_at(&r, &xs)?;
        let dv: Vec<f64> = lv.iter().zip(&rv).map(|(a, b)| (a - b).re).collect();
        let mut out = crossings_of(&xs, &dv);
        for (x, _) in out.iter_mut() {
            // bracket = neighbouring scan points
            let i = xs.partition_point(|&v| v < *x);
            if i == 0 || i >= xs.len() || xs[i] == *x {
                continue;
            }
            let (mut a, mut b) = (xs[i - 1], xs[i]);
            let (mut fa, _) = (f(a)?, f(b)?);
            for _ in 0..200 {
                let m = 0.5 * (a + b);
                if m <= a || m >= b {
                    break;
                }
                let fm = f(m)?;
                if (fm > 0.0) == (fa > 0.0) && fm != 0.0 {
                    a = m;
                    fa = fm;
                } else {
                    b = m;
                }
            }
            *x = 0.5 * (a + b);
        }
        Ok(out)
    }

    /// Abscissa where a condition is met, honouring TD and RISE/FALL/CROSS counts.
    fn find_cond(&self, c: &Cond) -> Result<Option<f64>, String> {
        if let Some(at) = &c.at {
            return Ok(Some(self.real_scalar(at)?));
        }
        let td = match &c.td {
            Some(t) => Some(self.real_scalar(t)?),
            None => None,
        };
        let xs: Vec<f64> = self
            .crossings(c)?
            .into_iter()
            .filter(|(x, e)| {
                td.is_none_or(|t| *x >= t - self.td_slack(*x))
                    && match c.dir {
                        Direction::Rise => *e == Edge::Rise,
                        Direction::Fall => *e == Edge::Fall,
                        Direction::Cross => true,
                    }
            })
            .map(|(x, _)| x)
            .collect();
        Ok(match c.count {
            Count::Last => xs.last().copied(),
            Count::Nth(k) => xs.get(k as usize - 1).copied(),
        })
    }

    /// How far before TD a crossing may lie and still count. LTspice
    /// accepts a crossing slightly before TD: about 7% of the sample
    /// interval holding it (oracle, re/docs/spec/answers.md ".meas TD
    /// slack": with 1 s samples a crossing 0.07 s before TD counts, 0.074 s
    /// does not; with 0.5 s samples 0.02 s counts, 0.04 s does not).
    fn td_slack(&self, x: f64) -> f64 {
        let a = &self.axis;
        if a.len() < 2 {
            return 0.0;
        }
        let i = a.partition_point(|&v| v < x).clamp(1, a.len() - 1);
        0.072 * (a[i] - a[i - 1]).abs()
    }

    fn in_range(&self, x: f64) -> bool {
        let (a, b) = (self.axis[0], self.axis[self.axis.len() - 1]);
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        // LTspice accepts AT = tstop when the last sample lands an ulp or so short of it.
        let tol = (hi - lo).abs() * 1e-12;
        x >= lo - tol && x <= hi + tol
    }

    fn measure_inner(&self, s: &MeasStatement) -> Result<MeasResult, String> {
        if self.axis.is_empty() {
            return Err("no data".into());
        }
        let mut res = MeasResult::fail(&s.name, "");
        res.error = None;
        let op_like = is_op_like(self.ds.analysis);
        match &s.kind {
            MeasKind::Param(e) => {
                res.value = Some(self.scalar_expr(e)?);
                res.complex = self.ac();
            }
            MeasKind::When(c) => {
                let x = self.find_cond(c)?.ok_or("condition never met")?;
                *self.cursor.borrow_mut() = Some(x);
                res.at = Some(x);
            }
            MeasKind::Find {
                expr: e,
                deriv,
                at,
                when,
            } => {
                let x = if let Some(at) = at {
                    let x = self.real_scalar(at)?;
                    if !self.in_range(x) {
                        res.at = Some(x); // LTspice keeps the requested AT on failure
                        res.error = Some("AT outside the data".into());
                        return Ok(res);
                    }
                    x
                } else if let Some(c) = when {
                    self.find_cond(c)?.ok_or("condition never met")?
                } else if op_like {
                    self.axis[0]
                } else {
                    *self.axis.last().expect("data")
                };
                let c = self.compile(e)?;
                let v = if *deriv {
                    self.deriv_at(&self.series(&c)?, x)
                } else {
                    self.value_at(&c, x)?
                };
                *self.cursor.borrow_mut() = Some(x);
                res.value = Some(v);
                // an operating point prints the value of its first vector
                res.at = Some(x);
                res.complex = self.ac();
            }
            MeasKind::Range {
                op,
                from,
                to,
                trig,
                targ,
            } => {
                let x_first = self.axis[0];
                let x_last = *self.axis.last().expect("data");
                let a = match (from, trig) {
                    (Some(f), _) => self.real_scalar(f)?,
                    (None, Some(c)) => self.find_cond(c)?.ok_or("TRIG condition never met")?,
                    (None, None) => x_first,
                };
                let b = match (to, targ) {
                    (Some(t), _) => self.real_scalar(t)?,
                    (None, Some(c)) => self.find_cond(c)?.ok_or("TARG condition never met")?,
                    (None, None) => x_last,
                };
                res.from = Some(a);
                res.to = Some(b);
                match op {
                    None => res.value = Some(C::new(b - a, 0.0)),
                    Some((op, e)) => {
                        let c = self.compile(e)?;
                        let (v, cplx) = self.range_op(*op, &c, a, b)?;
                        res.value = Some(v);
                        res.complex = cplx;
                    }
                }
            }
        }
        res.success = true;
        Ok(res)
    }

    /// Slope of the data segment containing `x` (the segment ending at `x`
    /// when `x` is a sample).
    fn deriv_at(&self, y: &Value, x: f64) -> C {
        let ax = &self.axis;
        let Value::Series(v) = y else {
            return C::new(0.0, 0.0);
        };
        if ax.len() < 2 {
            return C::new(0.0, 0.0);
        }
        let mut i = segment(ax, x).expect("2 points");
        if i > 0 && ax[i] == x {
            i -= 1;
        }
        let dx = ax[i + 1] - ax[i];
        if dx == 0.0 {
            C::new(0.0, 0.0)
        } else {
            (v[i + 1] - v[i]) / dx
        }
    }

    /// Apply a range operation over `[a, b]` (swapped if reversed, clipped to the data).
    fn range_op(&self, op: RangeOp, c: &Compiled, a: f64, b: f64) -> Result<(C, bool), String> {
        let x = &self.axis;
        let n = x.len();
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        let (xmin, xmax) = if x[n - 1] >= x[0] {
            (x[0], x[n - 1])
        } else {
            (x[n - 1], x[0])
        };
        let lo = lo.max(xmin);
        let hi = hi.min(xmax);
        if let Some(t) = self.digital_of(&c.e) {
            return Ok((digital_range(t, op, lo, hi)?, false));
        }
        // abscissas of the range: endpoints plus the samples inside, ascending
        let mut px = vec![lo];
        let mut inner: Vec<f64> = x.iter().copied().filter(|&v| v > lo && v < hi).collect();
        if x[n - 1] < x[0] {
            inner.reverse();
        }
        px.extend(inner);
        if hi > lo {
            px.push(hi);
        }
        let sub = subdivisions(px.len());
        let m = sub as f64;
        let noise = self.ds.analysis == AnalysisKind::Noise;
        let ac = self.ac();
        let span = hi - lo;
        let key = |c: &C| if ac { c.norm() } else { c.re };
        // running extremes; ties keep the last maximum and the first minimum
        let mut ext: Option<(C, C)> = None;
        let mut see = |v: C| match &mut ext {
            None => ext = Some((v, v)),
            Some((mx, mn)) => {
                if key(&v).total_cmp(&key(mx)).is_ge() {
                    *mx = v;
                }
                if key(&v).total_cmp(&key(mn)).is_lt() {
                    *mn = v;
                }
            }
        };
        // ∫ y and ∫ |y|^2 with the midpoint rule on `sub` sub-intervals
        let mut integ = C::new(0.0, 0.0);
        let mut integ_sq = 0.0;
        let py: Vec<C> = if c.linear {
            // values at px; the midpoint sums run on the linear interpolant and
            // the extremes of a linear interpolant are at the points
            let s = self.series(c)?;
            let py: Vec<C> = px.iter().map(|&v| expr::value_at(x, &s, v)).collect();
            for i in 1..px.len() {
                let w = (px[i] - px[i - 1]) / m;
                let (p, d) = (py[i - 1], py[i] - py[i - 1]);
                for k in 0..sub {
                    let v = p + d * ((k as f64 + 0.5) / m);
                    integ += v * w;
                    integ_sq += v.norm_sqr() * w;
                }
            }
            py.iter().for_each(|&v| see(v));
            py
        } else {
            // nonlinear: evaluate at the points, then at the midpoints in
            // blocks of whole intervals (never materialising all of them)
            let py = self.eval_at(c, &px)?;
            py.iter().for_each(|&v| see(v));
            let per = (CHUNK / sub).max(1);
            let mut mx = Vec::with_capacity(per * sub);
            let mut i0 = 1;
            while i0 < px.len() {
                let i1 = (i0 + per).min(px.len());
                mx.clear();
                for i in i0..i1 {
                    for k in 0..sub {
                        mx.push(px[i - 1] + (px[i] - px[i - 1]) * (k as f64 + 0.5) / m);
                    }
                }
                let mut i = i0;
                let mut k = 0;
                self.eval_blocks(c, &mx, |vals| {
                    for &v in vals {
                        let w = (px[i] - px[i - 1]) / m;
                        integ += v * w;
                        integ_sq += v.norm_sqr() * w;
                        see(v);
                        k += 1;
                        if k == sub {
                            k = 0;
                            i += 1;
                        }
                    }
                })?;
                i0 = i1;
            }
            py
        };
        let max = || ext.map(|e| e.0).ok_or("empty range");
        let min = || ext.map(|e| e.1).ok_or("empty range");
        let v = match op {
            RangeOp::Max => max()?,
            RangeOp::Min => min()?,
            RangeOp::Pp => max()? - min()?,
            RangeOp::Integ if noise => C::new(integ_sq.sqrt(), 0.0),
            RangeOp::Avg | RangeOp::Rms if noise => C::new(
                if span > 0.0 {
                    (integ_sq / span).sqrt()
                } else {
                    0.0
                },
                0.0,
            ),
            RangeOp::Integ => integ,
            RangeOp::Avg => {
                if span > 0.0 {
                    integ / span
                } else {
                    py[0]
                }
            }
            RangeOp::Rms => C::new(
                if span > 0.0 {
                    (integ_sq / span).sqrt()
                } else {
                    py[0].norm()
                },
                0.0,
            ),
        };
        let complex = ac && matches!(op, RangeOp::Max | RangeOp::Min | RangeOp::Pp);
        Ok((if ac && !complex { C::new(v.re, 0.0) } else { v }, complex))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::{Columns, VarKind, Variable};

    fn ds() -> Dataset {
        // triangle: 0 -> 1 at t=1 -> 0 at t=2, sampled every 0.25
        let t: Vec<f64> = (0..=8).map(|i| i as f64 * 0.25).collect();
        let v: Vec<f64> = t
            .iter()
            .map(|&t| if t <= 1.0 { t } else { 2.0 - t })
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
                columns: Columns::Real(vec![t, v]),
                digital: Vec::new(),
            }],
            meta: vec![],
        }
    }

    fn run(lines: &[&str]) -> Vec<MeasResult> {
        let stmts: Vec<_> = lines.iter().map(|l| parse_meas(l).unwrap()).collect();
        evaluate_run(&stmts, &ds(), 0, &[])
    }

    /// Coarse analog samples (every 1 s) with a digital clock whose edges
    /// fall between them, and a 2-bit bus.
    fn digital_ds() -> Dataset {
        use crate::dataset::{DigitalTrace, Logic, LogicWord};
        let t: Vec<f64> = (0..=10).map(|i| i as f64).collect();
        let bit = |b: Logic| LogicWord::from_bits([b]);
        let clk = DigitalTrace {
            name: "D(clk)".into(),
            width: 1,
            bits: vec![],
            changes: vec![
                (0.0, bit(Logic::Zero)),
                (1.3, bit(Logic::One)),
                (2.05, bit(Logic::Zero)),
                (5.5, bit(Logic::One)),
                (5.5, bit(Logic::Zero)), // zero-time glitch
                (7.25, bit(Logic::X)),
                (8.0, bit(Logic::One)),
            ],
        };
        let word = |v: u64| LogicWord { aval: v, bval: 0 };
        let q = DigitalTrace {
            name: "D(q)".into(),
            width: 2,
            bits: vec!["D(q[1])".into(), "D(q[0])".into()],
            changes: vec![(0.0, word(0)), (2.5, word(1)), (4.75, word(3))],
        };
        // the analog-equivalent vectors as sampled at the time points
        let dclk: Vec<f64> = t
            .iter()
            .map(|&x| {
                if (1.3..2.05).contains(&x) || x >= 8.0 {
                    1.0
                } else {
                    0.0
                }
            })
            .collect();
        let dq: Vec<f64> = t
            .iter()
            .map(|&x| {
                if x >= 4.75 {
                    3.0
                } else if x >= 2.5 {
                    1.0
                } else {
                    0.0
                }
            })
            .collect();
        let var = |n: &str, kind| Variable {
            name: n.into(),
            kind,
        };
        Dataset {
            title: "d".into(),
            analysis: AnalysisKind::Transient,
            variables: vec![
                var("time", VarKind::Time),
                var("D(clk)", VarKind::Voltage),
                var("D(q)", VarKind::Voltage),
            ],
            runs: vec![Run {
                params: vec![],
                columns: Columns::Real(vec![t, dclk, dq]),
                digital: vec![clk, q],
            }],
            meta: vec![],
        }
    }

    #[test]
    fn digital_conditions_use_the_exact_change_times() {
        let lines = [
            ".meas tran r1 WHEN D(clk)=0.5 RISE=1",
            ".meas tran f1 WHEN D(clk)=0.5 FALL=1",
            ".meas tran w TRIG D(clk) VAL=0.5 RISE=1 TARG D(clk) VAL=0.5 FALL=1",
            ".meas tran c3 WHEN D(q)=3",
            ".meas tran g WHEN 0.5=D(clk) CROSS=3",
            ".meas tran last WHEN D(clk)=0.5 RISE=LAST",
            ".meas tran v FIND D(q) AT 4.8",
            ".meas tran duty AVG D(clk) FROM 0 TO 4",
            ".meas tran hi MAX D(clk) FROM 3 TO 7.5",
            ".meas tran t2 FIND D(q) WHEN D(clk)=0.5 FALL=1",
        ];
        let stmts: Vec<_> = lines.iter().map(|l| parse_meas(l).unwrap()).collect();
        let r = evaluate_run(&stmts, &digital_ds(), 0, &[]);
        assert_eq!(r[0].at, Some(1.3));
        assert_eq!(r[1].at, Some(2.05));
        assert!((r[2].value.unwrap().re - 0.75).abs() < 1e-12);
        assert_eq!(r[3].at, Some(4.75));
        // crossings: 1.3 up, 2.05 down, then the 5.5 glitch up
        assert_eq!(r[4].at, Some(5.5));
        // X reads 0.5: the level is reached at 7.25
        assert_eq!(r[5].at, Some(7.25));
        assert_eq!(r[6].value.unwrap().re, 3.0);
        assert!((r[7].value.unwrap().re - 0.75 / 4.0).abs() < 1e-12);
        // the zero-time glitch at 5.5 is not a maximum
        assert_eq!(r[8].value.unwrap().re, 0.5);
        assert_eq!(r[9].value.unwrap().re, 0.0);
    }

    #[test]
    fn basic_ops() {
        let r = run(&[
            ".meas tran a MAX V(out)",
            ".meas tran b AVG V(out)",
            ".meas tran c INTEG V(out)",
            ".meas tran d WHEN V(out)=0.5 FALL=1",
            ".meas tran e FIND V(out) AT 0.6",
            ".meas tran f TRIG V(out) VAL=0.5 RISE=1 TARG V(out) VAL=0.5 FALL=LAST",
            ".meas tran g PARAM a*2",
            ".meas tran h WHEN V(out)=5",
            ".meas tran i RMS V(out) FROM 0 TO 1",
            ".meas tran j DERIV V(out) AT 1.5",
            ".meas ac k MAX V(out)",
        ]);
        assert_eq!(r.len(), 10); // the AC one is filtered out
        assert_eq!(r[0].value.unwrap().re, 1.0);
        assert!((r[1].value.unwrap().re - 0.5).abs() < 1e-12);
        assert!((r[2].value.unwrap().re - 1.0).abs() < 1e-12);
        assert_eq!(r[3].at, Some(1.5));
        assert!((r[4].value.unwrap().re - 0.6).abs() < 1e-12);
        assert_eq!(r[5].value.unwrap().re, 1.0);
        assert_eq!((r[5].from, r[5].to), (Some(0.5), Some(1.5)));
        assert_eq!(r[6].value.unwrap().re, 2.0);
        assert!(!r[7].success);
        assert!((r[8].value.unwrap().re - (1.0f64 / 3.0).sqrt()).abs() < 1e-6);
        assert_eq!(r[9].value.unwrap().re, -1.0);
    }

    #[test]
    fn trig_in_degrees_table_and_crossing_rules() {
        let r = run(&[
            ".meas tran a PARAM sin(30)",
            ".meas tran b PARAM atan(1)",
            ".meas tran c PARAM table(1.5,1,10,2,20)",
            ".meas tran d FIND table(V(out),0,0,1,10) AT 0.5",
            // ending on the level counts (oracle: meas_when_endpoint)
            ".meas tran e WHEN V(out)=0 CROSS=LAST",
            // a crossing up to 7.2% of its sample interval before TD
            // counts (oracle: .meas TD slack)
            ".meas tran f WHEN V(out)=0.6 TD=0.61",
            ".meas tran g WHEN V(out)=0.6 TD=0.62",
        ]);
        assert!((r[0].value.unwrap().re - 0.5).abs() < 1e-12);
        assert!((r[1].value.unwrap().re - 45.0).abs() < 1e-12);
        assert!((r[2].value.unwrap().re - 15.0).abs() < 1e-12);
        assert!((r[3].value.unwrap().re - 5.0).abs() < 1e-12);
        assert_eq!(r[4].at, Some(2.0));
        assert!((r[5].at.unwrap() - 0.6).abs() < 1e-12);
        assert!((r[6].at.unwrap() - 1.4).abs() < 1e-12);
    }

    #[test]
    fn forward_reference_and_param_cursor() {
        let r = run(&[
            ".meas tran p PARAM later*10",
            ".meas tran later MAX V(out)",
            ".meas tran x FIND V(out) AT 0.5",
            ".meas tran q PARAM V(out)",
        ]);
        assert_eq!(r[0].value.unwrap().re, 10.0);
        // PARAM V(out) reads at the cursor left by the FIND
        assert_eq!(r[3].value.unwrap().re, 0.5);
    }

    fn two_sines(n: usize) -> Dataset {
        two_sines_dt(n, 1e-7)
    }

    /// [`two_sines`] with `n` points `dt` apart.
    fn two_sines_dt(n: usize, dt: f64) -> Dataset {
        let t: Vec<f64> = (0..n).map(|i| i as f64 * dt).collect();
        let a: Vec<f64> = t.iter().map(|&t| (2e4 * PI * t).sin()).collect();
        let b: Vec<f64> = t
            .iter()
            .map(|&t| 0.5 * (2e4 * PI * t - 0.3).sin())
            .collect();
        let var = |name: &str, kind| Variable {
            name: name.into(),
            kind,
        };
        Dataset {
            title: "t".into(),
            analysis: AnalysisKind::Transient,
            variables: vec![
                var("time", VarKind::Time),
                var("V(a)", VarKind::Voltage),
                var("V(b)", VarKind::Voltage),
            ],
            runs: vec![Run {
                params: vec![],
                columns: Columns::Real(vec![t, a, b]),
                digital: Vec::new(),
            }],
            meta: vec![],
        }
    }
    use std::f64::consts::PI;

    /// Two-signal (nonlinear) expressions used to cost O(n) per point.
    /// Checked by how the cost scales with the run length (8x the points
    /// must cost well under 64x the time), not by wall-clock time, so a
    /// loaded machine or a debug build does not fail it.
    #[test]
    fn nonlinear_meas_is_fast_on_long_runs() {
        let stmts: Vec<_> = [
            ".meas tran p AVG V(a)*V(b)",
            ".meas tran m MAX V(a)*V(b)",
            ".meas tran r RMS V(a)*V(b) FROM 1m TO 9m",
            ".meas tran w WHEN V(a)*V(b)=0.2 RISE=3",
        ]
        .iter()
        .map(|l| parse_meas(l).unwrap())
        .collect();
        // fastest of a few runs: load on the machine only adds time
        // the same 10 ms span either way, so every measurement does the
        // same work per point
        let cost = |n: usize| {
            let ds = two_sines_dt(n, 1e-2 / n as f64);
            let mut best = f64::INFINITY;
            let mut res = Vec::new();
            for _ in 0..5 {
                let t0 = std::time::Instant::now();
                res = evaluate_run(&stmts, &ds, 0, &[]);
                best = best.min(t0.elapsed().as_secs_f64());
            }
            (best, res)
        };
        let (t_small, _) = cost(12_500);
        let (t_big, r) = cost(100_000);
        // 0.5 cos(0.3) / 2 over whole periods
        let avg = 0.25 * 0.3f64.cos();
        assert!((r[0].value.unwrap().re - avg).abs() < 1e-3, "{r:?}");
        assert!(r[1].value.unwrap().re > 0.36 && r[1].value.unwrap().re <= 0.5);
        assert!(r[2].success && r[3].success);
        // linear: 8x (about 20x in release builds, where the nonlinear
        // WHEN's crossing scan grows faster than its arithmetic); the old
        // O(n) per point: 64x
        let ratio = t_big / t_small.max(1e-9);
        eprintln!("meas cost: {t_small:e} s -> {t_big:e} s ({ratio:.1}x)");
        assert!(
            ratio < 32.0,
            "8x the points took {ratio:.1}x the time ({t_small:e} s -> {t_big:e} s)"
        );
    }

    /// The blocked evaluation agrees with point-by-point interpolation,
    /// including on an axis with a repeated abscissa.
    #[test]
    fn blocked_eval_matches_pointwise() {
        let mut ds = two_sines(3000);
        if let Columns::Real(c) = &mut ds.runs[0].columns {
            c[0][1500] = c[0][1499]; // duplicate time point
        }
        let r = &ds.runs[0];
        let ev = Evaluator {
            ds: &ds,
            run: r,
            axis: r.axis(),
            parser: &BuiltinParser,
            stmts: vec![],
            scalars: RefCell::new(HashMap::new()),
            results: RefCell::new(HashMap::new()),
            in_progress: RefCell::new(Vec::new()),
            cursor: RefCell::new(None),
            cache: RefCell::new(HashMap::new()),
        };
        let c = ev.compile("V(a)*V(b)+1").unwrap();
        let xs: Vec<f64> = (0..20000).map(|i| -1e-6 + i as f64 * 1.6e-8).collect();
        let got = ev.eval_at(&c, &xs).unwrap();
        let (a, b) = (ev.trace("V(a)").unwrap(), ev.trace("V(b)").unwrap());
        for (k, &x) in xs.iter().enumerate() {
            let va = expr::value_at(&ev.axis, &Value::Series(a.clone()), x);
            let vb = expr::value_at(&ev.axis, &Value::Series(b.clone()), x);
            assert_eq!(got[k], va * vb + 1.0, "at {x}");
        }
    }
}
