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
    /// Digital signals (`.digital` blocks, docs/spec/digital.md) as change
    /// lists. Empty for purely analog circuits. The same signals are also
    /// in `columns` as analog-equivalent `D(net)` vectors sampled at the
    /// analog time points, which is what a `.raw` file can hold.
    pub digital: Vec<DigitalTrace>,
}

/// One 4-state logic value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Logic {
    Zero,
    One,
    /// Unknown.
    X,
    /// High impedance (not driven).
    Z,
}

impl Logic {
    pub fn as_char(self) -> char {
        match self {
            Logic::Zero => '0',
            Logic::One => '1',
            Logic::X => 'x',
            Logic::Z => 'z',
        }
    }

    /// Analog-equivalent value: 0, 1, and 0.5 for X and Z.
    pub fn as_f64(self) -> f64 {
        match self {
            Logic::Zero => 0.0,
            Logic::One => 1.0,
            Logic::X | Logic::Z => 0.5,
        }
    }
}

/// A word of up to 64 four-state bits in the Verilog VPI `aval`/`bval`
/// encoding: per bit (a, b) = (0, 0) is 0, (1, 0) is 1, (0, 1) is Z and
/// (1, 1) is X. Bit 0 is the least significant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct LogicWord {
    pub aval: u64,
    pub bval: u64,
}

impl LogicWord {
    /// Build from bits, least significant first.
    pub fn from_bits(bits: impl IntoIterator<Item = Logic>) -> Self {
        let mut w = LogicWord::default();
        for (i, b) in bits.into_iter().enumerate().take(64) {
            let (a, bb) = match b {
                Logic::Zero => (0, 0),
                Logic::One => (1, 0),
                Logic::Z => (0, 1),
                Logic::X => (1, 1),
            };
            w.aval |= a << i;
            w.bval |= bb << i;
        }
        w
    }

    pub fn bit(self, i: u32) -> Logic {
        match ((self.aval >> i) & 1, (self.bval >> i) & 1) {
            (0, 0) => Logic::Zero,
            (1, 0) => Logic::One,
            (0, _) => Logic::Z,
            _ => Logic::X,
        }
    }

    /// The integer value, `None` if any bit is X or Z.
    pub fn value(self, width: u32) -> Option<u64> {
        let mask = if width >= 64 {
            u64::MAX
        } else {
            (1u64 << width) - 1
        };
        (self.bval & mask == 0).then_some(self.aval & mask)
    }

    /// `0101`, `x`, `zz10`: most significant bit first.
    pub fn to_string_width(self, width: u32) -> String {
        (0..width).rev().map(|i| self.bit(i).as_char()).collect()
    }
}

/// Change list of one digital signal: a bit net (`width` 1) or a bus.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DigitalTrace {
    /// `D(clk)`, `D(q)` for a bus `q[3:0]`, `D(q[2])` for its bits.
    pub name: String,
    /// Number of bits (1 for a bit net).
    pub width: u32,
    /// For a bus: the bit nets, most significant first. Empty for a bit.
    pub bits: Vec<String>,
    /// `(time, value)` in time order; the first entry is the value at the
    /// start of the output. Several changes may share a time (zero-delay
    /// glitches are kept, in the order they happened).
    pub changes: Vec<(f64, LogicWord)>,
}

impl DigitalTrace {
    /// The value at time `t` (the last change at or before `t`).
    pub fn value_at(&self, t: f64) -> Option<LogicWord> {
        let k = self.changes.partition_point(|c| c.0 <= t);
        (k > 0).then(|| self.changes[k - 1].1)
    }

    /// Times at which the signal changed to `to` (bit 0 for a bus: use
    /// `changes` directly for words).
    pub fn edges(&self, to: Logic) -> Vec<f64> {
        self.changes
            .windows(2)
            .filter(|w| w[1].1.bit(0) == to && w[0].1.bit(0) != to)
            .map(|w| w[1].0)
            .collect()
    }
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
        // A run can have no vectors at all (an `.op` of a circuit whose only
        // top-level node is ground saves nothing); its axis is empty.
        let has_axis = match &self.columns {
            Columns::Real(c) => !c.is_empty(),
            Columns::Complex(c) => !c.is_empty(),
        };
        if has_axis {
            self.columns.real(0)
        } else {
            Vec::new()
        }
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
mod digital_tests {
    use super::*;

    #[test]
    fn logic_words() {
        let w = LogicWord::from_bits([Logic::One, Logic::Zero, Logic::X, Logic::Z]);
        assert_eq!(w.to_string_width(4), "zx01");
        assert_eq!(w.value(4), None);
        assert_eq!(w.value(2), Some(1));
        let t = DigitalTrace {
            name: "D(a)".into(),
            width: 1,
            bits: Vec::new(),
            changes: vec![
                (0.0, LogicWord::from_bits([Logic::Zero])),
                (1.0, LogicWord::from_bits([Logic::One])),
                (2.0, LogicWord::from_bits([Logic::Zero])),
                (3.0, LogicWord::from_bits([Logic::One])),
            ],
        };
        assert_eq!(t.edges(Logic::One), vec![1.0, 3.0]);
        assert_eq!(t.value_at(2.5).unwrap().bit(0), Logic::Zero);
        assert_eq!(t.value_at(2.0).unwrap().bit(0), Logic::Zero);
        assert!(t.value_at(-1.0).is_none());
    }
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

#[cfg(test)]
mod empty_run_tests {
    use super::*;

    #[test]
    fn axis_of_a_run_without_vectors_is_empty() {
        // `.op` of a circuit whose only top-level node is ground: no vectors.
        for columns in [Columns::Real(Vec::new()), Columns::Complex(Vec::new())] {
            let run = Run {
                params: Vec::new(),
                columns,
                digital: Vec::new(),
            };
            assert!(run.axis().is_empty());
        }
    }
}
