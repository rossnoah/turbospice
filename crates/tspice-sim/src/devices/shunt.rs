//! `.options cshunt` / `cshuntintern` (options.md): a capacitance from
//! every circuit node, respectively every device-internal node, to ground
//! (`cshuntintern` defaults to `cshunt`). Oracle:
//! coverage/directives/opt_cshunt (`cshunt=1n` on an R divider) and
//! opt_cshuntintern (a diode's node behind Rs).

use num_complex::Complex64;

use super::DeviceGroup;
use crate::SimError;
use crate::ctx::{AcCtx, LoadCtx, MatrixAlloc, States, TruncCtx, UnknownAlloc, UnknownKind};

#[derive(Debug, Default)]
pub struct ShuntGroup {
    /// Capacitance on circuit nodes and on device-internal nodes.
    pub c_ext: f64,
    pub c_int: f64,
    /// Circuit nodes are `1..n_circuit`; `n_circuit..first_internal` are
    /// subcircuit pin copies of circuit nodes (no capacitance of their own).
    pub n_circuit: usize,
    pub first_internal: usize,
    /// (node, capacitance, state slot, diagonal handle)
    pub(crate) caps: Vec<(usize, f64, usize, [usize; 4])>,
}

impl ShuntGroup {
    pub fn active(&self) -> bool {
        self.c_ext > 0.0 || self.c_int > 0.0
    }
}

impl DeviceGroup for ShuntGroup {
    fn kind(&self) -> &'static str {
        "cshunt"
    }
    fn len(&self) -> usize {
        usize::from(self.active())
    }
    /// Must run after every other group has allocated its internal nodes.
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        self.caps.clear();
        for i in 1..a.names.len() {
            if a.kinds[i] != UnknownKind::Voltage {
                continue;
            }
            let c = if i < self.n_circuit {
                self.c_ext
            } else if i >= self.first_internal {
                self.c_int
            } else {
                0.0
            };
            if c > 0.0 {
                let st = a.states(2);
                self.caps.push((i, c, st, [0; 4]));
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for (n, _, _, h) in &mut self.caps {
            *h = m.conductance(*n, 0);
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for &(n, cap, st, h) in &self.caps {
            let v = c.x[n];
            c.st.s[0][st] = cap * v;
            let ag0 = c.integrate(st);
            if ag0 != 0.0 {
                let geq = ag0 * cap;
                c.stamp_g(&h, geq);
                c.stamp_i(n, 0, c.st.s[0][st + 1] - geq * v);
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for &(_, cap, _, h) in &self.caps {
            c.stamp_y(&h, Complex64::new(0.0, c.omega * cap));
        }
    }
    fn init_uic(&mut self, x: &[f64], st: &mut States) {
        for &(n, cap, s, _) in &self.caps {
            st.s[0][s] = cap * x[n];
            st.s[0][s + 1] = 0.0;
        }
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        self.caps
            .iter()
            .map(|&(_, _, s, _)| c.charge_step(s))
            .fold(f64::INFINITY, f64::min)
    }
}
