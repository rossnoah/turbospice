//! tspice-sparse: sparse LU factorization for circuit matrices.
//!
//! Design (KLU-style, after Davis & Palamadai Natarajan, "Algorithm 907: KLU"):
//!
//! * [`PatternBuilder`] collects the structurally nonzero `(row, col)` entries
//!   once, at circuit setup. Each entry gets a stable *handle* (`usize`) that
//!   indexes a plain value slice, so device stamping is `vals[h] += g`.
//! * [`LuSolver::new`] computes a fill-reducing column ordering (minimum
//!   degree on the pattern of `A + Aᵀ`). This is the symbolic analysis that is
//!   reused for the lifetime of the circuit.
//! * [`LuSolver::factor`] does a left-looking Gilbert–Peierls LU with
//!   threshold partial pivoting (diagonal preferred if it is within `pivrel`
//!   of the column maximum). It records the L/U patterns and pivot sequence.
//! * [`LuSolver::refactor`] recomputes the numeric values reusing the patterns
//!   and pivot order; it fails with [`LuError::PivotTooSmall`] when a pivot
//!   degrades, in which case the caller (or [`LuSolver::factor_auto`]) does a
//!   full pivoting factorization. It is *partial*: the values of the last
//!   factorization are kept, and the columns before the first column (in
//!   elimination order) whose entries changed are not recomputed, since a
//!   left-looking column only depends on its own entries and on the earlier
//!   columns. Linear circuits at a constant time step skip it entirely.
//!
//! Values may be `f64` or `Complex64` (see [`Scalar`]).

#![allow(clippy::needless_range_loop)]

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fmt::Debug;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};
use std::sync::Arc;

use num_complex::Complex64;

/// Numeric type usable in the factorization.
pub trait Scalar:
    Copy
    + Default
    + Debug
    + Send
    + Sync
    + PartialEq
    + 'static
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + AddAssign
    + SubAssign
{
    fn zero() -> Self;
    fn one() -> Self;
    /// Magnitude used for pivoting decisions.
    fn magnitude(self) -> f64;
    fn is_finite_val(self) -> bool;
}

impl Scalar for f64 {
    #[inline]
    fn zero() -> Self {
        0.0
    }
    #[inline]
    fn one() -> Self {
        1.0
    }
    #[inline]
    fn magnitude(self) -> f64 {
        self.abs()
    }
    #[inline]
    fn is_finite_val(self) -> bool {
        self.is_finite()
    }
}

impl Scalar for Complex64 {
    #[inline]
    fn zero() -> Self {
        Complex64::new(0.0, 0.0)
    }
    #[inline]
    fn one() -> Self {
        Complex64::new(1.0, 0.0)
    }
    #[inline]
    fn magnitude(self) -> f64 {
        self.norm()
    }
    #[inline]
    fn is_finite_val(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum LuError {
    /// No acceptable pivot in this (original) column: the matrix is
    /// structurally or numerically singular.
    #[error("singular matrix (column {col})")]
    Singular { col: usize },
    /// Refactorization hit a pivot that is too small; do a full factor.
    #[error("pivot too small during refactorization (column {col})")]
    PivotTooSmall { col: usize },
    /// `refactor` called before any successful `factor`.
    #[error("no factorization to reuse")]
    NotFactored,
    #[error("non-finite value in matrix (column {col})")]
    NonFinite { col: usize },
}

/// Collects the sparsity pattern. Entries are deduplicated; the handle of a
/// repeated `(row, col)` is the same.
#[derive(Debug, Clone)]
pub struct PatternBuilder {
    n: usize,
    map: HashMap<(u32, u32), usize>,
    entries: Vec<(u32, u32)>,
}

impl PatternBuilder {
    pub fn new(n: usize) -> Self {
        Self {
            n,
            map: HashMap::new(),
            entries: Vec::new(),
        }
    }

    pub fn dim(&self) -> usize {
        self.n
    }

    /// Handle of entry `(row, col)`, creating it if needed.
    pub fn entry(&mut self, row: usize, col: usize) -> usize {
        assert!(
            row < self.n && col < self.n,
            "entry ({row},{col}) out of range n={}",
            self.n
        );
        let key = (row as u32, col as u32);
        if let Some(&h) = self.map.get(&key) {
            return h;
        }
        let h = self.entries.len();
        self.entries.push(key);
        self.map.insert(key, h);
        h
    }

    pub fn nnz(&self) -> usize {
        self.entries.len()
    }

    pub fn build(self) -> Pattern {
        let n = self.n;
        let nnz = self.entries.len();
        let mut count = vec![0usize; n + 1];
        for &(_, c) in &self.entries {
            count[c as usize + 1] += 1;
        }
        for i in 0..n {
            count[i + 1] += count[i];
        }
        let col_ptr = count.clone();
        let mut next = count;
        let mut row_idx = vec![0usize; nnz];
        let mut handle = vec![0usize; nnz];
        // Sort each column by row for determinism.
        let mut order: Vec<usize> = (0..nnz).collect();
        order.sort_by_key(|&h| (self.entries[h].1, self.entries[h].0));
        for h in order {
            let (r, c) = self.entries[h];
            let p = next[c as usize];
            next[c as usize] += 1;
            row_idx[p] = r as usize;
            handle[p] = h;
        }
        Pattern {
            n,
            col_ptr,
            row_idx,
            handle,
            entries: self.entries,
        }
    }
}

/// Compressed-column sparsity pattern. `handle[p]` gives the index into the
/// user's value slice for CSC position `p`.
#[derive(Debug, Clone)]
pub struct Pattern {
    n: usize,
    col_ptr: Vec<usize>,
    row_idx: Vec<usize>,
    handle: Vec<usize>,
    entries: Vec<(u32, u32)>,
}

impl Pattern {
    pub fn dim(&self) -> usize {
        self.n
    }
    pub fn nnz(&self) -> usize {
        self.row_idx.len()
    }
    /// `(row, col)` of a handle.
    pub fn position(&self, handle: usize) -> (usize, usize) {
        let (r, c) = self.entries[handle];
        (r as usize, c as usize)
    }

    /// Multiply `y = A x` using values indexed by handle.
    pub fn matvec<T: Scalar>(&self, vals: &[T], x: &[T], y: &mut [T]) {
        for v in y.iter_mut() {
            *v = T::zero();
        }
        let n = self.n;
        // the handles are 0..nnz and the rows below n (see `build`)
        assert!(vals.len() >= self.nnz() && x.len() >= n && y.len() >= n);
        assert!(self.col_ptr.len() == n + 1 && self.handle.len() == self.row_idx.len());
        for c in 0..n {
            let xc = x[c];
            let (a, b) = (self.col_ptr[c], self.col_ptr[c + 1]);
            for (&r, &h) in self.row_idx[a..b].iter().zip(&self.handle[a..b]) {
                // SAFETY: `r < n <= y.len()` and `h < nnz <= vals.len()`
                // (asserted above; `build` makes every row index below n
                // and the handles a permutation of 0..nnz)
                unsafe { *y.get_unchecked_mut(r) += *vals.get_unchecked(h) * xc };
            }
        }
    }

    /// Dense copy (for debugging/tests).
    pub fn to_dense<T: Scalar>(&self, vals: &[T]) -> Vec<Vec<T>> {
        let mut a = vec![vec![T::zero(); self.n]; self.n];
        for c in 0..self.n {
            for p in self.col_ptr[c]..self.col_ptr[c + 1] {
                a[self.row_idx[p]][c] += vals[self.handle[p]];
            }
        }
        a
    }
}

/// Minimum-degree ordering on the symmetric pattern of `A + Aᵀ`.
/// Returns the elimination order (column permutation `q`, `q[k]` = original index).
pub fn min_degree_order(pattern: &Pattern) -> Vec<usize> {
    let n = pattern.n;
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for c in 0..n {
        for p in pattern.col_ptr[c]..pattern.col_ptr[c + 1] {
            let r = pattern.row_idx[p];
            if r != c {
                adj[r].push(c);
                adj[c].push(r);
            }
        }
    }
    for a in adj.iter_mut() {
        a.sort_unstable();
        a.dedup();
    }
    let mut eliminated = vec![false; n];
    let mut degree: Vec<usize> = adj.iter().map(|a| a.len()).collect();
    let mut heap: BinaryHeap<Reverse<(usize, usize)>> =
        (0..n).map(|i| Reverse((degree[i], i))).collect();
    let mut order = Vec::with_capacity(n);
    let mut mark = vec![usize::MAX; n];
    let mut scratch: Vec<usize> = Vec::new();
    while let Some(Reverse((d, p))) = heap.pop() {
        if eliminated[p] || d != degree[p] {
            continue;
        }
        eliminated[p] = true;
        order.push(p);
        let nbrs: Vec<usize> = adj[p].iter().copied().filter(|&u| !eliminated[u]).collect();
        // Each neighbour becomes adjacent to all the others (the new clique).
        for &u in &nbrs {
            scratch.clear();
            mark[u] = p;
            for &w in adj[u].iter() {
                if !eliminated[w] && mark[w] != p {
                    mark[w] = p;
                    scratch.push(w);
                }
            }
            for &w in &nbrs {
                if mark[w] != p {
                    mark[w] = p;
                    scratch.push(w);
                }
            }
            // reset marks used for u (we use p as the stamp, which is unique per elimination,
            // but marks of u's own entries must not leak into the next neighbour's pass)
            for &w in &scratch {
                mark[w] = usize::MAX;
            }
            mark[u] = usize::MAX;
            std::mem::swap(&mut adj[u], &mut scratch);
            if adj[u].len() != degree[u] {
                degree[u] = adj[u].len();
            }
            heap.push(Reverse((degree[u], u)));
        }
        adj[p] = Vec::new();
    }
    debug_assert_eq!(order.len(), n);
    order
}

/// Sparse LU factorization `P A Q = L U`.
#[derive(Debug, Clone)]
pub struct LuSolver<T: Scalar> {
    pattern: Arc<Pattern>,
    n: usize,
    /// Column order: `q[k]` = original column eliminated at step k.
    q: Vec<usize>,
    /// Row pivot: `prow[k]` = original row pivoted at step k.
    prow: Vec<usize>,
    /// Inverse of `prow`.
    pinv: Vec<usize>,
    // L: unit lower triangular, strictly-lower entries per column, row = pivot position.
    l_ptr: Vec<usize>,
    l_idx: Vec<usize>,
    l_val: Vec<T>,
    // U: strictly-upper entries per column (row = pivot position, in topological order).
    u_ptr: Vec<usize>,
    u_idx: Vec<usize>,
    u_val: Vec<T>,
    u_diag: Vec<T>,
    factored: bool,
    /// Relative pivot threshold (`.options pivrel`).
    pub pivrel: f64,
    /// Absolute pivot threshold (`.options pivtol`).
    pub pivtol: f64,
    // work
    work: Vec<T>,
    flag: Vec<usize>,
    stack: Vec<(usize, usize)>,
    topo: Vec<usize>,
    /// Matrix entries in elimination order (column `q[k]` for step `k`,
    /// entries `ek_ptr[k]..ek_ptr[k+1]`): value handle, pivot position of
    /// the row, and the value at the last (re)factorization.
    ek_ptr: Vec<usize>,
    ek_handle: Vec<usize>,
    ek_pos: Vec<usize>,
    last: Vec<T>,
    /// Statistics.
    pub n_factor: u64,
    pub n_refactor: u64,
    /// Refactorizations that found the matrix unchanged.
    pub n_skipped: u64,
    /// Columns recomputed by refactorizations.
    pub n_cols_refactored: u64,
}

const UNSET: usize = usize::MAX;

impl<T: Scalar> LuSolver<T> {
    /// Symbolic analysis: compute the fill-reducing ordering.
    pub fn new(pattern: Arc<Pattern>) -> Self {
        let q = min_degree_order(&pattern);
        Self::with_order(pattern, q)
    }

    /// Use a given column ordering (e.g. shared between real and complex solvers).
    pub fn with_order(pattern: Arc<Pattern>, q: Vec<usize>) -> Self {
        let n = pattern.n;
        assert_eq!(q.len(), n);
        Self {
            pattern,
            n,
            q,
            prow: vec![UNSET; n],
            pinv: vec![UNSET; n],
            l_ptr: vec![0; n + 1],
            l_idx: Vec::new(),
            l_val: Vec::new(),
            u_ptr: vec![0; n + 1],
            u_idx: Vec::new(),
            u_val: Vec::new(),
            u_diag: vec![T::zero(); n],
            factored: false,
            pivrel: 1e-3,
            pivtol: 1e-13,
            work: vec![T::zero(); n],
            flag: vec![UNSET; n],
            stack: Vec::new(),
            topo: Vec::new(),
            ek_ptr: Vec::new(),
            ek_handle: Vec::new(),
            ek_pos: Vec::new(),
            last: Vec::new(),
            n_factor: 0,
            n_refactor: 0,
            n_skipped: 0,
            n_cols_refactored: 0,
        }
    }

    pub fn order(&self) -> &[usize] {
        &self.q
    }
    pub fn dim(&self) -> usize {
        self.n
    }
    pub fn pattern(&self) -> &Arc<Pattern> {
        &self.pattern
    }
    pub fn is_factored(&self) -> bool {
        self.factored
    }
    /// Number of nonzeros in L + U (including diagonal).
    pub fn lu_nnz(&self) -> usize {
        self.l_idx.len() + self.u_idx.len() + self.n
    }

    /// Refactor if possible, otherwise do a full pivoting factorization.
    pub fn factor_auto(&mut self, vals: &[T]) -> Result<(), LuError> {
        if self.factored {
            match self.refactor(vals) {
                Ok(()) => return Ok(()),
                Err(LuError::PivotTooSmall { .. }) | Err(LuError::NotFactored) => {}
                Err(e) => return Err(e),
            }
        }
        self.factor(vals)
    }

    /// Full numeric factorization with threshold partial pivoting.
    pub fn factor(&mut self, vals: &[T]) -> Result<(), LuError> {
        self.factored = false;
        self.n_factor += 1;
        let n = self.n;
        let pat = Arc::clone(&self.pattern);
        self.prow.iter_mut().for_each(|v| *v = UNSET);
        self.pinv.iter_mut().for_each(|v| *v = UNSET);
        self.l_idx.clear();
        self.l_val.clear();
        self.u_idx.clear();
        self.u_val.clear();
        self.l_ptr[0] = 0;
        self.u_ptr[0] = 0;
        self.flag.iter_mut().for_each(|v| *v = UNSET);
        // While factoring, L row indices are *original* rows; converted at the end.
        for k in 0..n {
            let col = self.q[k];
            // --- symbolic: DFS reach of A(:,col) in the graph of L ---
            self.topo.clear();
            for p in pat.col_ptr[col]..pat.col_ptr[col + 1] {
                let r = pat.row_idx[p];
                if self.flag[r] != k {
                    self.dfs(r, k);
                }
            }
            // topo now holds rows in reverse topological order (postorder).
            // --- numeric ---
            for p in pat.col_ptr[col]..pat.col_ptr[col + 1] {
                let r = pat.row_idx[p];
                let v = vals[pat.handle[p]];
                if !v.is_finite_val() {
                    return Err(LuError::NonFinite { col });
                }
                self.work[r] += v;
            }
            for i in (0..self.topo.len()).rev() {
                let r = self.topo[i];
                let j = self.pinv[r];
                if j == UNSET {
                    continue;
                }
                let xj = self.work[r];
                for pp in self.l_ptr[j]..self.l_ptr[j + 1] {
                    let rr = self.l_idx[pp];
                    let l = self.l_val[pp];
                    self.work[rr] -= l * xj;
                }
            }
            // --- choose pivot among non-pivotal rows ---
            let mut maxv = -1.0f64;
            let mut maxr = UNSET;
            let mut diag_mag = -1.0f64;
            for &r in &self.topo {
                if self.pinv[r] == UNSET {
                    let m = self.work[r].magnitude();
                    if m > maxv || (m == maxv && r < maxr) {
                        maxv = m;
                        maxr = r;
                    }
                    if r == col {
                        diag_mag = m;
                    }
                }
            }
            if maxr == UNSET || maxv <= self.pivtol || !maxv.is_finite() {
                // clean work
                for &r in &self.topo {
                    self.work[r] = T::zero();
                }
                return Err(LuError::Singular { col });
            }
            let piv_row =
                if diag_mag >= 0.0 && diag_mag >= self.pivrel * maxv && diag_mag > self.pivtol {
                    col
                } else {
                    maxr
                };
            let pivot = self.work[piv_row];
            self.prow[k] = piv_row;
            self.pinv[piv_row] = k;
            self.u_diag[k] = pivot;
            // U entries: pivotal rows (excluding new pivot) in topological order
            for i in (0..self.topo.len()).rev() {
                let r = self.topo[i];
                let j = self.pinv[r];
                if j != UNSET && j != k {
                    self.u_idx.push(j);
                    self.u_val.push(self.work[r]);
                }
            }
            self.u_ptr[k + 1] = self.u_idx.len();
            for &r in &self.topo {
                if self.pinv[r] == UNSET {
                    self.l_idx.push(r);
                    self.l_val.push(self.work[r] / pivot);
                }
                self.work[r] = T::zero();
            }
            self.l_ptr[k + 1] = self.l_idx.len();
        }
        // Convert L row indices to pivot positions.
        for r in self.l_idx.iter_mut() {
            *r = self.pinv[*r];
        }
        self.ek_ptr.clear();
        self.ek_handle.clear();
        self.ek_pos.clear();
        self.last.clear();
        self.ek_ptr.push(0);
        for k in 0..n {
            let col = self.q[k];
            for p in pat.col_ptr[col]..pat.col_ptr[col + 1] {
                self.ek_handle.push(pat.handle[p]);
                self.ek_pos.push(self.pinv[pat.row_idx[p]]);
                self.last.push(vals[pat.handle[p]]);
            }
            self.ek_ptr.push(self.ek_handle.len());
        }
        self.factored = true;
        Ok(())
    }

    /// Iterative DFS from row `r` through the graph of L (rows that are already
    /// pivotal have out-edges to the rows of their L column).
    fn dfs(&mut self, r0: usize, k: usize) {
        self.stack.clear();
        self.flag[r0] = k;
        self.stack.push((r0, 0));
        while let Some(&mut (r, ref mut pos)) = self.stack.last_mut() {
            let j = self.pinv[r];
            let mut pushed = false;
            if j != UNSET {
                let start = self.l_ptr[j];
                let end = self.l_ptr[j + 1];
                while start + *pos < end {
                    let rr = self.l_idx[start + *pos];
                    *pos += 1;
                    if self.flag[rr] != k {
                        self.flag[rr] = k;
                        self.stack.push((rr, 0));
                        pushed = true;
                        break;
                    }
                }
            }
            if !pushed {
                self.stack.pop();
                self.topo.push(r);
            }
        }
    }

    /// Numeric refactorization reusing the L/U patterns and pivot order of the
    /// last [`factor`](Self::factor).
    ///
    /// This and [`solve`](Self::solve) run once per Newton iteration, so
    /// their inner loops index without bounds checks. Every index they use
    /// was produced by `factor` (see [`check_structure`](Self::check_structure)):
    /// L/U row indices and matrix-entry positions are pivot positions below
    /// `n`, the column pointers are nondecreasing and end at the lengths of
    /// the index arrays, and `work` has length `n`. The arithmetic and its
    /// order are those of the plain indexed loops.
    pub fn refactor(&mut self, vals: &[T]) -> Result<(), LuError> {
        if !self.factored {
            return Err(LuError::NotFactored);
        }
        self.n_refactor += 1;
        let n = self.n;
        // First entry (in elimination order) whose value changed; the factors
        // of the columns before its column are still valid.
        let mut first = usize::MAX;
        for (e, (&h, l)) in self.ek_handle.iter().zip(self.last.iter_mut()).enumerate() {
            let v = vals[h];
            // `!=` also catches NaN, which the numeric pass rejects
            #[allow(clippy::float_cmp)]
            if v != *l {
                *l = v;
                first = first.min(e);
            }
        }
        if first == usize::MAX {
            self.n_skipped += 1;
            return Ok(());
        }
        // the step whose entries contain `first`
        let k0 = self.ek_ptr.partition_point(|&p| p <= first) - 1;
        self.n_cols_refactored += (n - k0) as u64;
        let pivrel_inv = if self.pivrel > 0.0 {
            1.0 / self.pivrel
        } else {
            f64::INFINITY
        };
        debug_assert!(self.check_structure());
        let work = &mut self.work[..n];
        let (ek_ptr, ek_pos, last) = (&self.ek_ptr, &self.ek_pos, &self.last);
        let (u_ptr, u_idx, u_val) = (&self.u_ptr, &self.u_idx, &mut self.u_val);
        let (l_ptr, l_idx, l_val) = (&self.l_ptr, &self.l_idx, &mut self.l_val);
        assert!(ek_ptr.len() == n + 1 && u_ptr.len() == n + 1 && l_ptr.len() == n + 1);
        for k in k0..n {
            // SAFETY (all `get_unchecked` below): the structure invariants of
            // `factor` (doc comment above, checked by `check_structure` in
            // debug builds); `k < n` and the pointer arrays have length n + 1.
            let (e0, e1) = unsafe { (*ek_ptr.get_unchecked(k), *ek_ptr.get_unchecked(k + 1)) };
            for e in e0..e1 {
                let (v, pos) = unsafe { (*last.get_unchecked(e), *ek_pos.get_unchecked(e)) };
                if !v.is_finite_val() {
                    work.iter_mut().for_each(|w| *w = T::zero());
                    self.factored = false;
                    return Err(LuError::NonFinite { col: self.q[k] });
                }
                unsafe { *work.get_unchecked_mut(pos) += v };
            }
            let (pu0, pu1) = unsafe { (*u_ptr.get_unchecked(k), *u_ptr.get_unchecked(k + 1)) };
            for pu in pu0..pu1 {
                let j = unsafe { *u_idx.get_unchecked(pu) };
                let xj = unsafe { *work.get_unchecked(j) };
                unsafe {
                    *u_val.get_unchecked_mut(pu) = xj;
                    *work.get_unchecked_mut(j) = T::zero();
                }
                if xj == T::zero() {
                    continue;
                }
                let (a, b) = unsafe { (*l_ptr.get_unchecked(j), *l_ptr.get_unchecked(j + 1)) };
                for p in a..b {
                    unsafe {
                        let i = *l_idx.get_unchecked(p);
                        let l = *l_val.get_unchecked(p);
                        *work.get_unchecked_mut(i) -= l * xj;
                    }
                }
            }
            let pivot = unsafe { *work.get_unchecked(k) };
            unsafe { *work.get_unchecked_mut(k) = T::zero() };
            let pm = pivot.magnitude();
            let (a, b) = unsafe { (*l_ptr.get_unchecked(k), *l_ptr.get_unchecked(k + 1)) };
            if pm <= self.pivtol || !pm.is_finite() {
                for p in a..b {
                    unsafe { *work.get_unchecked_mut(*l_idx.get_unchecked(p)) = T::zero() };
                }
                self.factored = false;
                return Err(LuError::PivotTooSmall { col: self.q[k] });
            }
            // |l| > 1/pivrel  <=>  |pivot| < pivrel * |entry|
            let mut lmax = 0.0f64;
            for p in a..b {
                unsafe {
                    let i = *l_idx.get_unchecked(p);
                    let w = work.get_unchecked_mut(i);
                    let l = *w / pivot;
                    *l_val.get_unchecked_mut(p) = l;
                    *w = T::zero();
                    lmax = lmax.max(l.magnitude());
                }
            }
            if lmax > pivrel_inv {
                self.factored = false;
                return Err(LuError::PivotTooSmall { col: self.q[k] });
            }
            self.u_diag[k] = pivot;
        }
        Ok(())
    }

    /// The structure invariants the unchecked loops of
    /// [`refactor`](Self::refactor) and [`solve`](Self::solve) rely on.
    fn check_structure(&self) -> bool {
        let n = self.n;
        let ptr_ok = |p: &[usize], len: usize| {
            p.len() == n + 1 && p[0] == 0 && p.windows(2).all(|w| w[0] <= w[1]) && p[n] == len
        };
        self.work.len() >= n
            && self.u_diag.len() == n
            && self.prow.iter().all(|&r| r < n)
            && self.q.iter().all(|&c| c < n)
            && ptr_ok(&self.l_ptr, self.l_idx.len())
            && ptr_ok(&self.u_ptr, self.u_idx.len())
            && ptr_ok(&self.ek_ptr, self.ek_pos.len())
            && self.l_val.len() == self.l_idx.len()
            && self.u_val.len() == self.u_idx.len()
            && self.last.len() == self.ek_pos.len()
            && self
                .l_idx
                .iter()
                .chain(&self.u_idx)
                .chain(&self.ek_pos)
                .all(|&i| i < n)
    }

    /// Solve `A x = b` in place (`b` in original row order, result in original
    /// column order).
    pub fn solve(&mut self, b: &mut [T]) {
        assert!(self.factored, "solve called without a valid factorization");
        let n = self.n;
        assert!(b.len() >= n);
        debug_assert!(self.check_structure());
        let y = &mut self.work[..n];
        let (l_ptr, l_idx, l_val) = (&self.l_ptr, &self.l_idx, &self.l_val);
        let (u_ptr, u_idx, u_val) = (&self.u_ptr, &self.u_idx, &self.u_val);
        assert!(l_ptr.len() == n + 1 && u_ptr.len() == n + 1);
        for k in 0..n {
            y[k] = b[self.prow[k]];
        }
        // SAFETY (all `get_unchecked` below): the structure invariants of
        // `factor` (see `refactor`); `k < n`, the pointer arrays have length
        // n + 1 and `y` has length n.
        for k in 0..n {
            let yk = y[k];
            if yk != T::zero() {
                let (a, e) = unsafe { (*l_ptr.get_unchecked(k), *l_ptr.get_unchecked(k + 1)) };
                for p in a..e {
                    unsafe {
                        let i = *l_idx.get_unchecked(p);
                        *y.get_unchecked_mut(i) -= *l_val.get_unchecked(p) * yk;
                    }
                }
            }
        }
        for k in (0..n).rev() {
            let yk = y[k] / self.u_diag[k];
            y[k] = yk;
            if yk != T::zero() {
                let (a, e) = unsafe { (*u_ptr.get_unchecked(k), *u_ptr.get_unchecked(k + 1)) };
                for p in a..e {
                    unsafe {
                        let j = *u_idx.get_unchecked(p);
                        *y.get_unchecked_mut(j) -= *u_val.get_unchecked(p) * yk;
                    }
                }
            }
        }
        for k in 0..n {
            b[self.q[k]] = y[k];
            y[k] = T::zero();
        }
    }

    /// Solve `Aᵀ x = b` in place (used by `.noise`/adjoint analyses).
    pub fn solve_transpose(&mut self, b: &mut [T]) {
        assert!(self.factored, "solve called without a valid factorization");
        // A = Pᵀ L U Qᵀ  =>  Aᵀ = Q Uᵀ Lᵀ P
        let n = self.n;
        let y = &mut self.work;
        for k in 0..n {
            y[k] = b[self.q[k]];
        }
        // Uᵀ z = y  (Uᵀ lower triangular): z[k] = (y[k] - sum_{j<k} U[j,k] z[j]) / d[k]
        for k in 0..n {
            let mut s = y[k];
            for p in self.u_ptr[k]..self.u_ptr[k + 1] {
                s -= self.u_val[p] * y[self.u_idx[p]];
            }
            y[k] = s / self.u_diag[k];
        }
        // Lᵀ w = z (upper unit): w[k] = z[k] - sum_{i>k} L[i,k] w[i]
        for k in (0..n).rev() {
            let mut s = y[k];
            for p in self.l_ptr[k]..self.l_ptr[k + 1] {
                s -= self.l_val[p] * y[self.l_idx[p]];
            }
            y[k] = s;
        }
        for k in 0..n {
            b[self.prow[k]] = y[k];
            y[k] = T::zero();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
        }
        fn idx(&mut self, n: usize) -> usize {
            ((self.next() * n as f64) as usize).min(n - 1)
        }
    }

    fn dense_solve<T: Scalar>(mut a: Vec<Vec<T>>, mut b: Vec<T>) -> Option<Vec<T>> {
        let n = a.len();
        for k in 0..n {
            let mut p = k;
            for i in k + 1..n {
                if a[i][k].magnitude() > a[p][k].magnitude() {
                    p = i;
                }
            }
            if a[p][k].magnitude() < 1e-300 {
                return None;
            }
            a.swap(k, p);
            b.swap(k, p);
            for i in k + 1..n {
                let f = a[i][k] / a[k][k];
                if f != T::zero() {
                    for j in k..n {
                        let akj = a[k][j];
                        a[i][j] -= f * akj;
                    }
                    let bk = b[k];
                    b[i] -= f * bk;
                }
            }
        }
        let mut x = vec![T::zero(); n];
        for k in (0..n).rev() {
            let mut s = b[k];
            for j in k + 1..n {
                s -= a[k][j] * x[j];
            }
            x[k] = s / a[k][k];
        }
        Some(x)
    }

    fn random_system(
        n: usize,
        density: usize,
        seed: u64,
        zero_diag_frac: f64,
    ) -> (Arc<Pattern>, Vec<f64>) {
        let mut rng = Lcg(seed);
        let mut pb = PatternBuilder::new(n);
        let mut vals = Vec::new();
        let set = |pb: &mut PatternBuilder, vals: &mut Vec<f64>, r, c, v| {
            let h = pb.entry(r, c);
            if h >= vals.len() {
                vals.resize(h + 1, 0.0);
            }
            vals[h] += v;
        };
        for i in 0..n {
            if rng.next() >= zero_diag_frac {
                set(&mut pb, &mut vals, i, i, 1.0 + 4.0 * rng.next());
            }
            for _ in 0..density {
                let j = rng.idx(n);
                let v = rng.next() * 2.0 - 1.0;
                set(&mut pb, &mut vals, i, j, v);
                set(&mut pb, &mut vals, j, i, rng.next() - 0.5);
            }
        }
        (Arc::new(pb.build()), vals)
    }

    fn check_real(n: usize, density: usize, seed: u64, zdf: f64) {
        let (pat, vals) = random_system(n, density, seed, zdf);
        let mut rng = Lcg(seed ^ 0xdead);
        let b: Vec<f64> = (0..n).map(|_| rng.next() - 0.5).collect();
        let dense = pat.to_dense(&vals);
        let Some(xd) = dense_solve(dense, b.clone()) else {
            return;
        };
        let mut lu = LuSolver::<f64>::new(pat.clone());
        lu.factor(&vals).expect("factor");
        let mut x = b.clone();
        lu.solve(&mut x);
        let err: f64 = x
            .iter()
            .zip(&xd)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        let scale: f64 = xd.iter().map(|v| v.abs()).fold(1.0, f64::max);
        assert!(
            err / scale < 1e-8,
            "n={n} seed={seed} err={err} scale={scale}"
        );
        // residual check
        let mut ax = vec![0.0; n];
        pat.matvec(&vals, &x, &mut ax);
        let res: f64 = ax
            .iter()
            .zip(&b)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        assert!(res < 1e-9 * scale.max(1.0), "residual {res}");
        // refactor with perturbed values (same pattern)
        let vals2: Vec<f64> = vals.iter().map(|v| v * (1.0 + 0.01 * rng.next())).collect();
        let xd2 = dense_solve(pat.to_dense(&vals2), b.clone()).unwrap();
        lu.factor_auto(&vals2).expect("refactor");
        let mut x2 = b.clone();
        lu.solve(&mut x2);
        let err2: f64 = x2
            .iter()
            .zip(&xd2)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        let scale2: f64 = xd2.iter().map(|v| v.abs()).fold(1.0, f64::max);
        assert!(err2 / scale2 < 1e-7, "refactor err {err2}");
        // transpose solve
        let mut xt = b.clone();
        lu.solve_transpose(&mut xt);
        let mut at = pat.to_dense(&vals2);
        for i in 0..n {
            for j in 0..i {
                let t = at[i][j];
                at[i][j] = at[j][i];
                at[j][i] = t;
            }
        }
        let xtd = dense_solve(at, b.clone()).unwrap();
        let errt: f64 = xt
            .iter()
            .zip(&xtd)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        let scalet: f64 = xtd.iter().map(|v| v.abs()).fold(1.0, f64::max);
        assert!(errt / scalet < 1e-7, "transpose err {errt}");
    }

    #[test]
    fn random_real_systems() {
        for seed in 1..60u64 {
            let n = 5 + (seed as usize * 7) % 80;
            check_real(n, 2, seed, 0.0);
            check_real(n, 3, seed + 1000, 0.3);
        }
    }

    #[test]
    fn mna_like_zero_diagonal() {
        // V source: [G  1; 1 0] structure
        let mut pb = PatternBuilder::new(3);
        let h00 = pb.entry(0, 0);
        let h01 = pb.entry(0, 1);
        let h10 = pb.entry(1, 0);
        let h11 = pb.entry(1, 1);
        let h02 = pb.entry(0, 2);
        let h20 = pb.entry(2, 0);
        let mut vals = vec![0.0; pb.nnz()];
        // node0 -R1k- node1 -R1k- gnd; V source at node0 = 1 (branch 2)
        vals[h00] += 1e-3;
        vals[h01] -= 1e-3;
        vals[h10] -= 1e-3;
        vals[h11] += 2e-3;
        vals[h02] += 1.0;
        vals[h20] += 1.0;
        let pat = Arc::new(pb.build());
        let mut lu = LuSolver::<f64>::new(pat);
        lu.factor(&vals).unwrap();
        let mut b = vec![0.0, 0.0, 1.0];
        lu.solve(&mut b);
        assert!((b[0] - 1.0).abs() < 1e-12);
        assert!((b[1] - 0.5).abs() < 1e-12);
        assert!((b[2] + 0.5e-3).abs() < 1e-15);
    }

    #[test]
    fn singular_detected() {
        let mut pb = PatternBuilder::new(2);
        let h = pb.entry(0, 0);
        pb.entry(1, 1);
        let pat = Arc::new(pb.build());
        let mut vals = vec![0.0; 2];
        vals[h] = 1.0;
        let mut lu = LuSolver::<f64>::new(pat);
        assert!(matches!(lu.factor(&vals), Err(LuError::Singular { .. })));
    }

    #[test]
    fn refactor_falls_back_on_small_pivot() {
        let mut pb = PatternBuilder::new(2);
        let a = pb.entry(0, 0);
        let b = pb.entry(0, 1);
        let c = pb.entry(1, 0);
        let d = pb.entry(1, 1);
        let pat = Arc::new(pb.build());
        let mut vals = vec![0.0; 4];
        vals[a] = 1.0;
        vals[b] = 1.0;
        vals[c] = 1.0;
        vals[d] = 3.0;
        let mut lu = LuSolver::<f64>::new(pat);
        lu.factor(&vals).unwrap();
        vals[a] = 0.0; // pivot now zero for the same order
        assert!(lu.refactor(&vals).is_err() || lu.u_diag.iter().all(|v| v.abs() > 0.0));
        lu.factor_auto(&vals).unwrap();
        let mut x = vec![1.0, 2.0];
        lu.solve(&mut x);
        // [0 1;1 3] x = [1;2] => x1=1, x0 = 2-3 = -1
        assert!((x[0] + 1.0).abs() < 1e-12 && (x[1] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn complex_systems() {
        for seed in 1..20u64 {
            let n = 10 + seed as usize * 3;
            let (pat, vals) = random_system(n, 2, seed, 0.2);
            let mut rng = Lcg(seed * 77);
            let cv: Vec<Complex64> = vals
                .iter()
                .map(|&v| Complex64::new(v, rng.next() - 0.5))
                .collect();
            let b: Vec<Complex64> = (0..n)
                .map(|_| Complex64::new(rng.next(), rng.next()))
                .collect();
            let Some(xd) = dense_solve(pat.to_dense(&cv), b.clone()) else {
                continue;
            };
            let mut lu = LuSolver::<Complex64>::new(pat.clone());
            lu.factor(&cv).unwrap();
            let mut x = b.clone();
            lu.solve(&mut x);
            let err = x
                .iter()
                .zip(&xd)
                .map(|(a, b)| (a - b).norm())
                .fold(0.0, f64::max);
            let scale = xd.iter().map(|v| v.norm()).fold(1.0, f64::max);
            assert!(err / scale < 1e-8, "complex err {err}");
        }
    }

    /// Fill limit for `large_ladder_is_fast`: about twice the 1.15 M
    /// entries of the current ordering (the natural order of the band
    /// would give about 4 M).
    const FILL_LIMIT: usize = 2_500_000;

    #[test]
    fn large_ladder_is_fast() {
        // 20k-node RC ladder-like grid with a few dense-ish rows.
        let n = 20_000;
        let mut pb = PatternBuilder::new(n);
        let mut stamps = Vec::new();
        for i in 0..n {
            stamps.push((pb.entry(i, i), 3.0));
            if i + 1 < n {
                stamps.push((pb.entry(i, i + 1), -1.0));
                stamps.push((pb.entry(i + 1, i), -1.0));
            }
            if i + 100 < n {
                stamps.push((pb.entry(i, i + 100), -0.5));
                stamps.push((pb.entry(i + 100, i), -0.5));
            }
            if i % 50 == 0 && i > 0 {
                stamps.push((pb.entry(0, i), -0.01));
                stamps.push((pb.entry(i, 0), -0.01));
            }
        }
        let mut vals = vec![0.0; pb.nnz()];
        for (h, v) in stamps {
            vals[h] += v;
        }
        let pat = Arc::new(pb.build());
        let t0 = std::time::Instant::now();
        let mut lu = LuSolver::<f64>::new(pat.clone());
        lu.factor(&vals).unwrap();
        for _ in 0..10 {
            lu.refactor(&vals).unwrap();
        }
        let mut b = vec![1.0; n];
        lu.solve(&mut b);
        let mut ax = vec![0.0; n];
        pat.matvec(&vals, &b, &mut ax);
        let res = ax.iter().map(|v| (v - 1.0).abs()).fold(0.0, f64::max);
        assert!(res < 1e-9, "residual {res}");
        let el = t0.elapsed();
        // The cost of factor/refactor/solve is proportional to the fill, so
        // the check is on the fill (deterministic, independent of machine
        // load); a bad ordering of this banded grid fills in a
        // multiple of this.
        let fill = lu.lu_nnz();
        eprintln!("large ladder: nnz {} lu_nnz {fill} in {el:?}", pat.nnz());
        assert!(fill < FILL_LIMIT, "fill {fill}");
        // wall clock only as a backstop against a pathological slowdown,
        // and only in optimized builds (a loaded machine running the
        // debug test suite in parallel is far slower)
        if !cfg!(debug_assertions) {
            assert!(el.as_secs_f64() < 60.0, "too slow: {el:?}");
        }
    }
}
