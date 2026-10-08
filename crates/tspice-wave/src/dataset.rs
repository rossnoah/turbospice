//! Results dataset: the contract between the simulator, waveform tools, CLI
//! and app. Mirrors the information content of an LTspice `.raw` file.

use num_complex::Complex64;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnalysisKind {
    Operating,        // "Operating Point"
    Transient,        // "Transient Analysis"
    Ac,               // "AC Analysis"
    DcSweep,          // "DC transfer characteristic"
    Noise,            // "Noise Spectral Density - (V/Hz½ or A/Hz½)"
    TransferFunction, // "Transfer Function"
}

impl AnalysisKind {
    /// The LTspice `Plotname:` for this analysis.
    pub fn plotname(self) -> &'static str {
        match self {
            AnalysisKind::Operating => "Operating Point",
            AnalysisKind::Transient => "Transient Analysis",
            AnalysisKind::Ac => "AC Analysis",
            AnalysisKind::DcSweep => "DC transfer characteristic",
            AnalysisKind::Noise => "Noise Spectral Density - (V/Hz\u{bd} or A/Hz\u{bd})",
            AnalysisKind::TransferFunction => "Transfer Function",
        }
    }

    /// Map an LTspice `Plotname:` back to an analysis kind.
    pub fn from_plotname(name: &str) -> Option<AnalysisKind> {
        let n = name.trim();
        let l = n.to_ascii_lowercase();
        Some(if l.starts_with("transient") {
            AnalysisKind::Transient
        } else if l.starts_with("ac analysis") || l.starts_with("frequency response") {
            AnalysisKind::Ac
        } else if l.starts_with("dc transfer") {
            AnalysisKind::DcSweep
        } else if l.starts_with("operating point") {
            AnalysisKind::Operating
        } else if l.starts_with("noise") {
            AnalysisKind::Noise
        } else if l.starts_with("transfer function") {
            AnalysisKind::TransferFunction
        } else {
            return None;
        })
    }

    /// `.meas` analysis keyword (`TRAN`, `AC`, ...).
    pub fn meas_keyword(self) -> &'static str {
        match self {
            AnalysisKind::Operating => "OP",
            AnalysisKind::Transient => "TRAN",
            AnalysisKind::Ac => "AC",
            AnalysisKind::DcSweep => "DC",
            AnalysisKind::Noise => "NOISE",
            AnalysisKind::TransferFunction => "TF",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VarKind {
    Time,
    Frequency,
    Voltage,
    DeviceCurrent,
    Current,
    Other,
    /// `Ix(x1:a)`: subcircuit port current (`subckt_current`).
    SubcktCurrent,
    /// `.step` parameter used as the axis of stepped `.op` plots (`param`).
    Param,
    /// `.dc temp` axis (`temperature`).
    Temperature,
    /// `.noise` gain trace (`gain`).
    Gain,
    /// `.net` impedances (`Z11(V1)`, `Zin(V1)`, `H11(V1)`): `impedance`.
    Impedance,
    /// `.net` admittances (`Y11(V1)`, `Yin(V1)`, `H22(V1)`): `conductance`.
    Admittance,
    /// `.net` S-parameters: `S-parameter`.
    SParam,
    /// `.net` dimensionless H-parameters (`H21`, `H12`): `H-parameter`.
    HParam,
}

impl VarKind {
    /// Third column of the `Variables:` block in a `.raw` file.
    pub fn raw_type_name(self) -> &'static str {
        match self {
            VarKind::Time => "time",
            VarKind::Frequency => "frequency",
            VarKind::Voltage => "voltage",
            VarKind::DeviceCurrent => "device_current",
            VarKind::Current => "current",
            VarKind::Other => "unknown",
            VarKind::SubcktCurrent => "subckt_current",
            VarKind::Param => "param",
            VarKind::Temperature => "temperature",
            VarKind::Gain => "gain",
            VarKind::Impedance => "impedance",
            VarKind::Admittance => "conductance",
            VarKind::SParam => "S-parameter",
            VarKind::HParam => "H-parameter",
        }
    }

    pub fn from_raw_type_name(s: &str) -> VarKind {
        match s.to_ascii_lowercase().as_str() {
            "time" => VarKind::Time,
            "frequency" => VarKind::Frequency,
            "voltage" => VarKind::Voltage,
            "device_current" => VarKind::DeviceCurrent,
            "current" => VarKind::Current,
            "subckt_current" => VarKind::SubcktCurrent,
            "param" => VarKind::Param,
            "temperature" => VarKind::Temperature,
            "gain" => VarKind::Gain,
            "impedance" => VarKind::Impedance,
            "conductance" => VarKind::Admittance,
            "s-parameter" => VarKind::SParam,
            "h-parameter" => VarKind::HParam,
            _ => VarKind::Other,
        }
    }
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

impl Columns {
    pub fn is_complex(&self) -> bool {
        matches!(self, Columns::Complex(_))
    }

    pub fn n_vars(&self) -> usize {
        match self {
            Columns::Real(c) => c.len(),
            Columns::Complex(c) => c.len(),
        }
    }

    /// Number of points (length of column 0).
    pub fn len(&self) -> usize {
        match self {
            Columns::Real(c) => c.first().map_or(0, |v| v.len()),
            Columns::Complex(c) => c.first().map_or(0, |v| v.len()),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Real view of a column (real part for complex data).
    pub fn real(&self, var: usize) -> Vec<f64> {
        match self {
            Columns::Real(c) => c[var].clone(),
            Columns::Complex(c) => c[var].iter().map(|z| z.re).collect(),
        }
    }

    /// Complex view of a column (imaginary part 0 for real data).
    pub fn complex(&self, var: usize) -> Vec<Complex64> {
        match self {
            Columns::Real(c) => c[var].iter().map(|&x| Complex64::new(x, 0.0)).collect(),
            Columns::Complex(c) => c[var].clone(),
        }
    }

    /// One value as complex.
    pub fn get(&self, var: usize, point: usize) -> Complex64 {
        match self {
            Columns::Real(c) => Complex64::new(c[var][point], 0.0),
            Columns::Complex(c) => c[var][point],
        }
    }
}

/// One `.step` run (or the only run).
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    /// Step parameter assignments for this run, e.g. `[("r", 1000.0)]`.
    pub params: Vec<(String, f64)>,
    /// `columns[var][point]`
    pub columns: Columns,
}

impl Run {
    pub fn len(&self) -> usize {
        self.columns.len()
    }

    pub fn is_empty(&self) -> bool {
        self.columns.is_empty()
    }

    /// The independent variable (real part).
    pub fn axis(&self) -> Vec<f64> {
        self.columns.real(0)
    }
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
    /// The alias of a vector (meta `Alias` = `<vector>\t<alias>`): LTspice
    /// names a schematic instance's pin current also by its symbol pin,
    /// `Ix(u1:p)` = `Ix(u1:in+)`.
    pub fn alias_of(&self, name: &str) -> Option<&str> {
        self.meta.iter().find_map(|(k, v)| {
            let (n, a) = v.split_once('\t')?;
            (k == "Alias" && n == name).then_some(a)
        })
    }

    pub fn var_index(&self, name: &str) -> Option<usize> {
        let found = self
            .variables
            .iter()
            .position(|v| v.name.eq_ignore_ascii_case(name))
            .or_else(|| {
                let target = self.meta.iter().find_map(|(k, v)| {
                    let (n, a) = v.split_once('\t')?;
                    (k == "Alias" && a.eq_ignore_ascii_case(name)).then_some(n)
                })?;
                self.variables.iter().position(|v| v.name == target)
            });
        if found.is_none() && name.contains('§') {
            // `I(R§LOAD)` / `Ix(X§U1:p)`: the netlist name of a schematic
            // instance; LTspice names its vectors `I(LOAD)` / `Ix(u1:p)`.
            let bare = strip_section_signs(name);
            return self
                .variables
                .iter()
                .position(|v| v.name.eq_ignore_ascii_case(&bare));
        }
        found
    }

    /// First meta value for `key` (case-insensitive).
    pub fn meta_get(&self, key: &str) -> Option<&str> {
        self.meta
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }

    /// Replace (or add) a meta value.
    pub fn meta_set(&mut self, key: &str, value: impl Into<String>) {
        let value = value.into();
        if let Some(e) = self
            .meta
            .iter_mut()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
        {
            e.1 = value;
        } else {
            self.meta.push((key.to_string(), value));
        }
    }

    pub fn is_complex(&self) -> bool {
        self.runs.first().is_some_and(|r| r.columns.is_complex())
    }

    /// Total number of points over all runs.
    pub fn total_points(&self) -> usize {
        self.runs.iter().map(|r| r.len()).sum()
    }

    /// Is this a `.step`ped dataset (more than one run, or explicit step params)?
    pub fn is_stepped(&self) -> bool {
        self.runs.len() > 1 || self.runs.iter().any(|r| !r.params.is_empty())
    }
}

/// Drop the `<letter>§` prefix of every name segment in a vector name
/// (`Ix(X§U1:p)` -> `Ix(U1:p)`).
fn strip_section_signs(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let chars: Vec<char> = name.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let at_start = i == 0 || matches!(chars[i - 1], '(' | ':' | ',');
        if at_start && chars[i].is_ascii_alphabetic() && chars.get(i + 1) == Some(&'§') {
            i += 2;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod section_sign_tests {
    use super::*;

    #[test]
    fn netlist_names_find_ltspice_vectors() {
        let v = |n: &str| Variable {
            name: n.into(),
            kind: VarKind::DeviceCurrent,
        };
        let ds = Dataset {
            title: String::new(),
            analysis: AnalysisKind::Transient,
            variables: vec![v("time"), v("I(LOAD)"), v("Ix(u1:p)")],
            runs: Vec::new(),
            meta: Vec::new(),
        };
        assert_eq!(ds.var_index("I(R§LOAD)"), Some(1));
        assert_eq!(ds.var_index("Ix(X§U1:p)"), Some(2));
        assert_eq!(ds.var_index("I(load)"), Some(1));
        assert_eq!(strip_section_signs("V(x§u1:n1)"), "V(u1:n1)");
    }
}
