//! `.options cshunt` / `cshuntintern`: a capacitance from every circuit node
//! (`cshunt`) and from every device-internal node (`cshuntintern`, default
//! `cshunt`) to ground (options.md). No output vectors, no leakage.

use super::DeviceGroup;
use crate::SimError;
use crate::ctx::{AcCtx, LoadCtx, MatrixAlloc, States, TruncCtx, UnknownAlloc};

#[derive(Debug, Default)]
pub struct ShuntCapGroup {
    /// (node, capacitance, first state slot, diagonal handle)
    caps: Vec<(usize, f64, usize, usize)>,
}

impl ShuntCapGroup {
    /// Shunt capacitors on the voltage unknowns `nodes` (node, C).
    pub fn new(nodes: Vec<(usize, f64)>, a: &mut UnknownAlloc) -> Self {
        let caps = nodes
            .into_iter()
            .filter(|&(n, c)| n != 0 && c != 0.0)
            .map(|(n, c)| (n, c, a.states(2), 0))
            .collect();
        Self { caps }
    }
}

impl DeviceGroup for ShuntCapGroup {
    fn kind(&self) -> &'static str {
        "C"
    }
    fn len(&self) -> usize {
        self.caps.len()
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for c in &mut self.caps {
            c.3 = m.entry(c.0, c.0);
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for &(n, cap, q, h) in &self.caps {
            let v = c.x[n];
            c.st.s[0][q] = cap * v;
            let ag0 = c.integrate(q);
            if ag0 != 0.0 {
                let geq = ag0 * cap;
                let ceq = c.st.s[0][q + 1] - geq * v;
                c.add(h, geq);
                c.rhs[n] -= ceq;
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for &(_, cap, _, h) in &self.caps {
            c.mat[h].im += c.omega * cap;
        }
    }
    fn init_uic(&mut self, x: &[f64], st: &mut States) {
        for &(n, cap, q, _) in &self.caps {
            st.s[0][q] = cap * x[n];
            st.s[0][q + 1] = 0.0;
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        self.caps
            .iter()
            .map(|&(_, _, q, _)| c.charge_step(q))
            .fold(f64::INFINITY, f64::min)
    }
}
