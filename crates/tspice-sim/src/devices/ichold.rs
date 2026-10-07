//! `.ic V(n)=v` and `.nodeset` constraints: an ideal voltage constraint on
//! the node while active (OP solve), released (zero branch current) otherwise.

use crate::SimError;
use crate::ctx::{LoadCtx, MatrixAlloc, UnknownAlloc};

#[derive(Debug, Clone)]
struct Hold {
    node: usize,
    value: f64,
    br: usize,
    h: [usize; 3],
    nodeset: bool,
}

#[derive(Debug, Default)]
pub struct IcHoldGroup {
    holds: Vec<Hold>,
    /// Hold `.ic` nodes (OP before tran/ac/op).
    pub ic_active: bool,
    /// Hold `.nodeset` nodes (first pass of an OP solve).
    pub nodeset_active: bool,
}

impl IcHoldGroup {
    pub fn add(&mut self, node: usize, value: f64, nodeset: bool) {
        if node == 0 {
            return;
        }
        // `.ic` wins over `.nodeset` on the same node
        if let Some(h) = self.holds.iter_mut().find(|h| h.node == node) {
            if !nodeset {
                h.value = value;
                h.nodeset = false;
            }
            return;
        }
        self.holds.push(Hold {
            node,
            value,
            br: 0,
            h: [0; 3],
            nodeset,
        });
    }

    pub fn is_empty(&self) -> bool {
        self.holds.is_empty()
    }

    pub fn has_nodesets(&self) -> bool {
        self.holds.iter().any(|h| h.nodeset)
    }

    /// Initial values for a `uic` start.
    pub fn ic_values(&self) -> impl Iterator<Item = (usize, f64)> + '_ {
        self.holds
            .iter()
            .filter(|h| !h.nodeset)
            .map(|h| (h.node, h.value))
    }

    pub fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) {
        for h in &mut self.holds {
            h.br = a.branch(format!("ic#{}", h.node), None);
        }
    }

    pub fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for h in &mut self.holds {
            h.h = [
                m.entry(h.node, h.br),
                m.entry(h.br, h.node),
                m.entry(h.br, h.br),
            ];
        }
        Ok(())
    }

    pub fn load(&self, c: &mut LoadCtx) {
        for h in &self.holds {
            let active = !c.is_tran()
                && if h.nodeset {
                    self.nodeset_active
                } else {
                    self.ic_active
                };
            if active {
                c.add(h.h[0], 1.0);
                c.add(h.h[1], 1.0);
                c.rhs[h.br] += h.value;
            } else {
                c.add(h.h[2], 1.0);
            }
        }
    }

    pub fn load_ac_diag(&self, mat: &mut [num_complex::Complex64]) {
        for h in &self.holds {
            mat[h.h[2]].re += 1.0;
        }
    }
}
