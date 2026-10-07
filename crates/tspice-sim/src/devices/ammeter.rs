//! Subcircuit pin ammeters: `Ix(x1:pin)`.
//!
//! The engine gives every measured subcircuit pin its own internal node:
//! the element terminals that reach the pin's node through the pin are
//! rewired to it, and a 0 V source (this group) joins it back to the pin's
//! node. The branch current is the current flowing into the subcircuit
//! through the pin (positive into the subcircuit, as in LTspice).

use num_complex::Complex64;
use tspice_wave::dataset::VarKind;

use super::DeviceGroup;
use crate::SimError;
use crate::ctx::{AcCtx, LoadCtx, MatrixAlloc, OutVar, States, UnknownAlloc};

#[derive(Debug, Clone)]
struct Ammeter {
    /// Output name, `Ix(x1:a)`.
    name: String,
    /// Outer node, inner node; `None` for a pin nothing inside connects to
    /// (its current is 0).
    nodes: Option<(usize, usize)>,
    br: usize,
    h: [usize; 4],
}

#[derive(Debug, Default)]
pub struct AmmeterGroup {
    devs: Vec<Ammeter>,
}

impl AmmeterGroup {
    pub fn add(&mut self, name: String, nodes: Option<(usize, usize)>) {
        self.devs.push(Ammeter {
            name,
            nodes,
            br: 0,
            h: [0; 4],
        });
    }
}

impl DeviceGroup for AmmeterGroup {
    fn kind(&self) -> &'static str {
        "Ix"
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if d.nodes.is_some() {
                d.br = a.branch(d.name.clone(), None);
            }
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            if let Some((a, b)) = d.nodes {
                d.h = [
                    m.entry(a, d.br),
                    m.entry(b, d.br),
                    m.entry(d.br, a),
                    m.entry(d.br, b),
                ];
            }
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &self.devs {
            if d.nodes.is_some() {
                c.add(d.h[0], 1.0);
                c.add(d.h[1], -1.0);
                c.add(d.h[2], 1.0);
                c.add(d.h[3], -1.0);
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            if d.nodes.is_some() {
                c.add_re(d.h[0], 1.0);
                c.add_re(d.h[1], -1.0);
                c.add_re(d.h[2], 1.0);
                c.add_re(d.h[3], -1.0);
            }
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            out.push(OutVar {
                name: d.name.clone(),
                kind: VarKind::SubcktCurrent,
            });
        }
    }
    fn eval_outputs(&self, x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            out.push(if d.nodes.is_some() { x[d.br] } else { 0.0 });
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            out.push(if d.nodes.is_some() {
                x[d.br]
            } else {
                Complex64::new(0.0, 0.0)
            });
        }
    }
}
