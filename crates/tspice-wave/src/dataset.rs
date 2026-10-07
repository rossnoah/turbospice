//! Results dataset: the contract between the simulator, waveform tools, CLI
//! and app. Mirrors the information content of an LTspice `.raw` file.

use num_complex::Complex64;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnalysisKind {
    Operating,  // "Operating Point"
    Transient,  // "Transient Analysis"
    Ac,         // "AC Analysis"
    DcSweep,    // "DC transfer characteristic"
    Noise,      // "Noise Spectral Density - (V/Hz½ or A/Hz½)"
    TransferFunction, // "Transfer Function"
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VarKind {
    Time,
    Frequency,
    Voltage,
    DeviceCurrent,
    Current,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Variable {
    /// LTspice naming: `time`, `frequency`, `V(out)`, `I(R1)`, `Ix(u1:out)`.
    pub name: String,
    pub kind: VarKind,
}

/// Column storage: real or complex. Column 0 is the independent variable
/// (time/frequency/sweep value; real part only for complex sets).
#[derive(Debug, Clone, PartialEq)]
pub enum Columns {
    Real(Vec<Vec<f64>>),
    Complex(Vec<Vec<Complex64>>),
}

/// One `.step` run (or the only run).
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    /// Step parameter assignments for this run, e.g. `[("r", 1000.0)]`.
    pub params: Vec<(String, f64)>,
    /// `columns[var][point]`
    pub columns: Columns,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dataset {
    pub title: String,
    pub analysis: AnalysisKind,
    pub variables: Vec<Variable>,
    pub runs: Vec<Run>,
    /// Free-form header info (Command, Offset, Date, ...).
    pub meta: Vec<(String, String)>,
}

impl Dataset {
    pub fn var_index(&self, name: &str) -> Option<usize> {
        self.variables.iter().position(|v| v.name.eq_ignore_ascii_case(name))
    }
}
