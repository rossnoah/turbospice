//! Placeholder (implemented later).

use tspice_netlist::circuit::{Element, Model};

use super::DeviceGroup;
use crate::SimError;
use crate::ctx::{LoadCtx, MatrixAlloc, SimParams};

#[derive(Debug, Default)]
pub struct Mos1Group {
    n: usize,
}

impl Mos1Group {
    pub fn add(&mut self, e: &Element, _m: Option<&Model>, _p: &SimParams) -> Result<(), SimError> {
        self.n += 1;
        Err(SimError::Unsupported(format!(
            "{}: not implemented yet",
            e.name
        )))
    }
}

impl DeviceGroup for Mos1Group {
    fn kind(&self) -> &'static str {
        "M"
    }
    fn len(&self) -> usize {
        self.n
    }
    fn alloc_matrix(&mut self, _m: &mut MatrixAlloc) -> Result<(), SimError> {
        Ok(())
    }
    fn load(&mut self, _c: &mut LoadCtx) {}
}
