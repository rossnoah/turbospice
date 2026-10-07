//! `.ic V(n)=v` / `.ic V(a,b)=v` and `.nodeset` constraints: a voltage
//! source with 2 mOhm in series on the node (pair) while active (OP solve),
//! released (zero branch current) otherwise.
//!
//! The 2 mOhm were measured on the oracle (re/docs/spec/answers.md,
//! "`.ic` hold"): `.ic V(d)=2` between two 1 ohm resistors from 5 V gives
//! 2.001992 V with `.op` and `.ac`, and the differential form behaves the
//! same way in every analysis; the single-node form is exact (2 V) in the
//! OP that starts a `.tran`.

use crate::SimError;
use crate::ctx::{LoadCtx, MatrixAlloc, UnknownAlloc};

/// Series resistance of an active hold (oracle).
const HOLD_R: f64 = 2e-3;

#[derive(Debug, Clone)]
struct Hold {
    node: usize,
    /// Reference node (0 for a plain node voltage).
    neg: usize,
    value: f64,
    br: usize,
    h: [usize; 5],
    nodeset: bool,
}

#[derive(Debug, Default)]
pub struct IcHoldGroup {
    holds: Vec<Hold>,
    /// Hold `.ic` nodes (OP before tran/ac/op).
    pub ic_active: bool,
    /// Hold `.nodeset` nodes (first pass of an OP solve).
    pub nodeset_active: bool,
    /// Series resistance of active `.nodeset` holds (raised step by step
    /// while the hint is released).
    pub nodeset_r: f64,
    /// Single-node `.ic` holds are exact (the OP before a `.tran`); with
    /// `.op`/`.ac` they have 2 mOhm in series like the differential form.
    pub exact_single: bool,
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
            neg: 0,
            value,
            br: 0,
            h: [0; 5],
            nodeset,
        });
    }

    /// `.ic V(a,b)=v`.
    pub fn add_diff(&mut self, a: usize, b: usize, value: f64) {
        if a == b {
            return;
        }
        if b == 0 {
            return self.add(a, value, false);
        }
        if a == 0 {
            return self.add(b, -value, false);
        }
        self.holds.push(Hold {
            node: a,
            neg: b,
            value,
            br: 0,
            h: [0; 5],
            nodeset: false,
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
            .filter(|h| !h.nodeset && h.neg == 0)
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
                m.entry(h.neg, h.br),
                m.entry(h.br, h.neg),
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
                if h.neg != 0 {
                    c.add(h.h[3], -1.0);
                    c.add(h.h[4], -1.0);
                }
                let r = if h.nodeset {
                    self.nodeset_r.max(HOLD_R)
                } else if self.exact_single && h.neg == 0 {
                    0.0
                } else {
                    HOLD_R
                };
                if r != 0.0 {
                    c.add(h.h[2], -r);
                }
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
