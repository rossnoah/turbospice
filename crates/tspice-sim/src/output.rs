//! Output variable selection, vector naming/ordering, and dataset assembly.
//!
//! The order matches LTspice (verified against the oracle): the axis, then node voltages
//! `V(node)` sorted by name, then all other vectors (device currents,
//! `L1:flux`, ...) sorted by name (byte order). Subcircuit-internal nodes and
//! devices are not saved by default; `.save` patterns restrict the set.

use num_complex::Complex64;
use tspice_wave::dataset::{Columns, Run, VarKind, Variable};

use crate::ctx::OutVar;
use crate::engine::Engine;

pub struct OutPlan {
    /// Selected variables in output order (excluding the axis).
    pub vars: Vec<Variable>,
    /// For each output var, its index in the raw value vector.
    src: Vec<usize>,
    n_nodes: usize,
    /// Per device group: (any of its outputs selected, number of outputs).
    /// Groups with no selected output are not evaluated at each point.
    groups: Vec<(bool, usize)>,
    scratch: std::cell::RefCell<Vec<f64>>,
    scratch_c: std::cell::RefCell<Vec<Complex64>>,
}

pub(crate) fn glob_match(pat: &str, s: &str) -> bool {
    // case-insensitive '*' / '?' glob; wildcards do not cross the hierarchy
    // separator ':' (oracle: `.save V(*)` keeps only top-level nodes while
    // `V(x1:*)` reaches inside x1)
    let p: Vec<char> = pat.to_lowercase().chars().collect();
    let s: Vec<char> = s.to_lowercase().chars().collect();
    let (mut pi, mut si, mut star, mut mark) = (0usize, 0usize, None::<usize>, 0usize);
    while si < s.len() {
        if pi < p.len() && ((p[pi] == '?' && s[si] != ':') || p[pi] == s[si]) {
            pi += 1;
            si += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = si;
            pi += 1;
        } else if let Some(st) = star
            && s[mark] != ':'
        {
            pi = st + 1;
            mark += 1;
            si = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// The device of a terminal current `Ib(Q1)`/`Id(M1)`/... (not `Ix(...)`
/// subcircuit pin currents).
fn terminal_current_device(name: &str) -> Option<&str> {
    let b = name.as_bytes();
    if b.len() > 4
        && b[0].eq_ignore_ascii_case(&b'i')
        && b"bcesdgBCESDG".contains(&b[1])
        && b[2] == b'('
        && name.ends_with(')')
    {
        Some(&name[3..name.len() - 1])
    } else {
        None
    }
}

/// Whether the pin currents `Ix(<instance>:<pin>)` are saved. By default
/// those of top-level instances are. With `.save`, `Ix(<pattern>)` keeps
/// every pin of the instances whose name matches the pattern, wildcards not
/// crossing the hierarchy (oracle: `Ix(*)` and `Ix(u*)` keep the top-level
/// `u1`, `Ix(u1:*)` and `Ix(*:*)` the nested `u1:u2`; `Ix(u1:p)` names an
/// instance `u1:p` and saves nothing).
pub(crate) fn keep_pin_current(saves: &[String], instance: &str) -> bool {
    if saves.is_empty() {
        return !instance.contains(':');
    }
    let name = format!("Ix({instance})");
    saves
        .iter()
        .any(|p| p.get(..3).is_some_and(|h| h.eq_ignore_ascii_case("ix(")) && glob_match(p, &name))
}

fn is_hierarchical(name: &str) -> bool {
    // V(x1:n) / I(x1:R1) / X1:L1:flux
    let inner = match (name.find('('), name.rfind(')')) {
        (Some(a), Some(b)) if b > a => &name[a + 1..b],
        _ => name.strip_suffix(":flux").unwrap_or(name),
    };
    if name.starts_with("Ix(") {
        // pin current of a top-level instance: `Ix(x1:a)`
        return inner.matches(':').count() > 1;
    }
    // an IGBT's internal parts, `I(cdg:Z1)`, `Id(m1:Z1)`: the device is
    // after the colon (oracle, coverage/models/igbt)
    let inner = inner
        .strip_prefix("cdg:")
        .or_else(|| inner.strip_prefix("m1:"))
        .unwrap_or(inner);
    inner.contains(':')
}

impl OutPlan {
    pub fn new(eng: &Engine, saves: &[String]) -> Self {
        let mut raw: Vec<OutVar> = Vec::new();
        for i in 1..eng.n_circuit_nodes {
            raw.push(OutVar {
                name: format!("V({})", eng.names[i].to_lowercase()),
                kind: VarKind::Voltage,
            });
        }
        let n_nodes = raw.len();
        let mut group_ranges = Vec::with_capacity(eng.groups.len());
        for g in &eng.groups {
            let start = raw.len();
            g.outputs(&mut raw);
            group_ranges.push(start..raw.len());
        }
        let keep = |name: &str| -> bool {
            if saves.is_empty() {
                !is_hierarchical(name)
            } else if name.starts_with("Ix(") {
                true // selected when the ammeter was created
            } else if let Some(dev) = name.strip_suffix(":flux") {
                // the flux vector comes along with a saved inductor current
                let i = format!("I({dev})");
                saves.iter().any(|p| glob_match(p, &i))
            } else {
                // `I(Q1)` saves every terminal current of a multi-terminal
                // device (`Ib(Q1)`, `Ic(Q1)`, `Ie(Q1)`, `Is(Q1)`; oracle)
                let generic = terminal_current_device(name).map(|d| format!("I({d})"));
                saves.iter().any(|p| {
                    glob_match(p, name) || generic.as_deref().is_some_and(|g| glob_match(p, g))
                })
            }
        };
        let mut nodes: Vec<usize> = (0..n_nodes).filter(|&i| keep(&raw[i].name)).collect();
        let mut others: Vec<usize> = (n_nodes..raw.len())
            .filter(|&i| keep(&raw[i].name))
            .collect();
        nodes.sort_by(|&a, &b| raw[a].name.cmp(&raw[b].name));
        others.sort_by(|&a, &b| raw[a].name.cmp(&raw[b].name));
        let src: Vec<usize> = nodes.into_iter().chain(others).collect();
        let groups = group_ranges
            .iter()
            .map(|r| (src.iter().any(|i| r.contains(i)), r.len()))
            .collect();
        let vars = src
            .iter()
            .map(|&i| Variable {
                name: raw[i].name.clone(),
                kind: raw[i].kind,
            })
            .collect();
        Self {
            vars,
            src,
            n_nodes,
            groups,
            scratch: Default::default(),
            scratch_c: Default::default(),
        }
    }

    /// Without the inductor `L1:flux` vectors: LTspice writes them in the
    /// `.op`, `.dc` and `.tran` raws but not in `.ac` ones (oracle).
    pub fn without_flux(self) -> Self {
        self.without(|n| n.ends_with(":flux"))
    }

    /// Without the terminal currents (`Id(M5)`, ...) of these devices
    /// (display names).
    pub fn without_devices(self, devices: &[String]) -> Self {
        if devices.is_empty() {
            return self;
        }
        self.without(|n| terminal_current_device(n).is_some_and(|d| devices.iter().any(|x| x == d)))
    }

    /// Without these vectors (exact names).
    pub fn without_names(self, names: &[String]) -> Self {
        if names.is_empty() {
            return self;
        }
        self.without(|n| names.iter().any(|x| x == n))
    }

    fn without(mut self, drop: impl Fn(&str) -> bool) -> Self {
        let keep: Vec<bool> = self.vars.iter().map(|v| !drop(&v.name)).collect();
        let mut k = keep.iter();
        self.vars.retain(|_| *k.next().unwrap());
        let mut k = keep.iter();
        self.src.retain(|_| *k.next().unwrap());
        self
    }

    /// Current real values of the selected variables.
    pub fn values(&self, eng: &Engine, out: &mut Vec<f64>) {
        let mut raw = self.scratch.borrow_mut();
        raw.clear();
        raw.extend_from_slice(&eng.x[1..=self.n_nodes]);
        for (g, &(need, count)) in eng.groups.iter().zip(&self.groups) {
            if need {
                g.eval_outputs(&eng.x, &eng.states, &mut raw);
            } else {
                let len = raw.len();
                raw.resize(len + count, 0.0);
            }
        }
        out.clear();
        out.extend(self.src.iter().map(|&i| raw[i]));
    }

    /// Complex values from an AC solution vector `xc`.
    pub fn values_ac(&self, eng: &Engine, xc: &[Complex64], omega: f64, out: &mut Vec<Complex64>) {
        let mut raw = self.scratch_c.borrow_mut();
        raw.clear();
        raw.extend_from_slice(&xc[1..=self.n_nodes]);
        for g in &eng.groups {
            g.eval_outputs_ac(xc, omega, &mut raw);
        }
        out.clear();
        out.extend(self.src.iter().map(|&i| raw[i]));
    }
}

/// Column-wise collector for a real run.
///
/// Points are appended row by row to one staging block (one contiguous copy
/// per point); each time the block fills it is transposed onto the end of
/// the columns and reused. Pushing every value straight into its own column
/// touches one cache line per variable per point and regrows every column
/// on every point it crosses a capacity, which dominates the transient loop
/// of a circuit with thousands of saved variables (a 100x100 RC mesh: 40k
/// columns).
///
/// Memory: the columns plus one block. The rows are never all held next to
/// the columns: transposing every row only at the end needed about twice the
/// data at the peak, because the system allocator keeps freed row blocks
/// resident.
pub struct RealCollector {
    n: usize,
    /// The columns, up to the last flushed block.
    cols: Vec<Vec<f64>>,
    /// The block being filled, row-major (`n` values per point).
    cur: Vec<f64>,
    /// Points per block.
    block: usize,
}

impl RealCollector {
    /// Values per staging block (8 MB at most).
    const BLOCK_VALUES: usize = 1 << 20;

    pub fn new(n: usize) -> Self {
        let block = (Self::BLOCK_VALUES / n.max(1)).clamp(64, 4096);
        Self {
            n,
            cols: vec![Vec::new(); n],
            cur: Vec::new(),
            block,
        }
    }
    pub fn push(&mut self, axis: Option<f64>, vals: &[f64]) {
        let n = self.n;
        debug_assert_eq!(usize::from(axis.is_some()) + vals.len(), n);
        if n == 0 {
            return;
        }
        if self.cur.capacity() == 0 {
            self.cur.reserve_exact(self.block * n);
        }
        let start = self.cur.len();
        if let Some(a) = axis {
            self.cur.push(a);
        }
        self.cur.extend_from_slice(vals);
        // whole points of `n` values (pad a short point, drop extra values,
        // so the columns stay aligned)
        self.cur.resize(start + n, 0.0);
        if self.cur.len() >= self.block * n {
            self.flush();
        }
    }
    /// Transpose the staged points onto the columns; the block keeps its
    /// capacity for the next points.
    fn flush(&mut self) {
        let n = self.n;
        if n == 0 || self.cur.is_empty() {
            return;
        }
        for (v, c) in self.cols.iter_mut().enumerate() {
            c.extend(self.cur[v..].iter().step_by(n));
        }
        self.cur.clear();
    }
    /// The columns, with every point pushed so far.
    pub fn cols(&mut self) -> &mut Vec<Vec<f64>> {
        self.flush();
        &mut self.cols
    }
    pub fn into_run(mut self, params: Vec<(String, f64)>) -> Run {
        self.flush();
        Run {
            params,
            columns: Columns::Real(self.cols),
            digital: Vec::new(),
        }
    }
    pub fn len(&self) -> usize {
        match self.cols.first() {
            Some(c) => c.len() + self.cur.len() / self.n,
            None => 0,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collector_columns_across_blocks() {
        // 3 variables: the block holds 4096 points; push several blocks and a
        // partial one, read the columns mid-run, keep pushing
        let mut c = RealCollector::new(3);
        let total = 3 * 4096 + 123;
        for p in 0..total {
            let x = p as f64;
            c.push(Some(x), &[2.0 * x, -x]);
            if p == 5000 {
                assert_eq!(c.len(), 5001);
                let cols = c.cols();
                assert_eq!(cols[0].len(), 5001);
                assert_eq!(cols[2][4999], -4999.0);
            }
        }
        assert_eq!(c.len(), total);
        let Columns::Real(cols) = c.into_run(vec![]).columns else {
            panic!("real columns")
        };
        assert_eq!(cols.len(), 3);
        for (p, ((a, b), d)) in cols[0].iter().zip(&cols[1]).zip(&cols[2]).enumerate() {
            let x = p as f64;
            assert_eq!((*a, *b, *d), (x, 2.0 * x, -x));
        }
        assert_eq!(cols[0].len(), total);
    }

    #[test]
    fn collector_edits_then_more_points() {
        // the steady-state path truncates and drains the columns, then the
        // run may go on pushing
        let mut c = RealCollector::new(2);
        for p in 0..100 {
            c.push(None, &[p as f64, 0.5]);
        }
        for col in c.cols().iter_mut() {
            col.truncate(80);
            col.drain(..10);
        }
        assert_eq!(c.len(), 70);
        c.push(None, &[1e3, 2.0]);
        assert_eq!(c.len(), 71);
        let cols = c.cols();
        assert_eq!(cols[0][0], 10.0);
        assert_eq!(cols[0][69], 79.0);
        assert_eq!(cols[0][70], 1e3);
        assert_eq!(cols[1][70], 2.0);
        let mut e = RealCollector::new(0);
        e.push(None, &[]);
        assert!(e.is_empty());
    }

    #[test]
    fn collector_keeps_one_block() {
        // the staging block is reused, not accumulated: after many blocks it
        // still holds one block's capacity, and the columns hold the rest
        let n = 1000;
        let mut c = RealCollector::new(n);
        let row = vec![1.0; n];
        for _ in 0..10 * c.block {
            c.push(None, &row);
        }
        assert!(c.cur.capacity() <= c.block * n);
        assert!(c.cur.is_empty());
        assert_eq!(c.cols[n - 1].len(), 10 * c.block);
    }

    #[test]
    fn pin_current_saves() {
        assert!(keep_pin_current(&[], "x1"));
        assert!(!keep_pin_current(&[], "x1:x2"));
        let named = ["V(a)".to_string(), "Ix(x1:p)".into(), "Ix(x1:*)".into()];
        assert!(!keep_pin_current(&named, "x1"));
        assert!(keep_pin_current(&["ix(*)".to_string()], "x1"));
        assert!(!keep_pin_current(&["ix(*)".to_string()], "x1:x2"));
        let s = |p: &str| vec![p.to_string()];
        assert!(keep_pin_current(&s("Ix(u*)"), "u1"));
        assert!(keep_pin_current(&s("Ix(U1)"), "u1"));
        assert!(!keep_pin_current(&s("Ix(u1:*)"), "u1"));
        assert!(keep_pin_current(&s("Ix(u1:*)"), "u1:u2"));
        assert!(keep_pin_current(&s("Ix(*:*)"), "u1:u2"));
        assert!(keep_pin_current(&s("Ix(u1:u?)"), "u1:u2"));
        assert!(!keep_pin_current(&s("Ix(u1:p)"), "u1"));
        assert!(!keep_pin_current(&s("I(*)"), "u1"));
    }

    #[test]
    fn globbing() {
        assert!(glob_match("I(r*)", "I(R1)"));
        assert!(glob_match("V(out)", "v(OUT)"));
        assert!(!glob_match("V(o?)", "V(out)"));
        assert!(!glob_match("V(*)", "V(x1:n1)"));
        assert!(glob_match("V(x1:*)", "V(x1:n1)"));
        assert!(!glob_match("V(x1:*)", "V(x1:x2:n1)"));
        assert!(glob_match("I(R?)", "I(Rd)"));
        assert_eq!(terminal_current_device("Ic(Q1)"), Some("Q1"));
        assert_eq!(terminal_current_device("Ix(x1:a)"), None);
        assert_eq!(terminal_current_device("I(R1)"), None);
        assert!(is_hierarchical("V(x1:n)"));
        assert!(is_hierarchical("X1:L1:flux"));
        assert!(!is_hierarchical("L1:flux"));
        assert!(!is_hierarchical("I(R1)"));
        assert!(!is_hierarchical("Ix(x1:a)"));
        assert!(is_hierarchical("Ix(x1:x2:a)"));
    }
}
