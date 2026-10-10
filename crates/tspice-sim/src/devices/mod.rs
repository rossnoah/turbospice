//! Device models. Devices are batched by type: each [`DeviceGroup`] owns all
//! instances of one kind and loops over them in tight, monomorphic loops; the
//! engine only does dynamic dispatch once per group.
//!
//! Instance parameter keys read from `Element::params` (lower-case):
//!
//! | Element | keys |
//! |---|---|
//! | R | `r` (or `value`/`resistance`), `tc1`, `tc2`, `temp`, `m` |
//! | C | `c` (or `value`/`capacitance`), `ic`, `rser`, `rpar`, `cpar`, `m` |
//! | L | `l` (or `value`/`inductance`), `ic`, `rser`, `rpar`, `cpar`, `m` |
//! | K | `k` (or `value`/`coupling`); inductor names in `extra` |
//! | V/I | `source`, `ac`; V: `rser`, `cpar` |
//! | E/G | `gain` (or `value`, `e`, `g`); 4 nodes. `exprs["value"]` → behavioral |
//! | F/H | `control` = sensing V source, `gain` (or `value`, `f`, `h`) |
//! | B | `exprs["v"]` or `exprs["i"]` (also `exprs["r"]`) ; `rpar` |
//! | D/Q/J/M | `model`, `area`, `m`, `temp`, `l`, `w`, `ad`, `as`, `pd`, `ps`, `nrd`, `nrs`; flag `off` |
//! | S/W | `model`; W: `control`; flags `on`/`off` |

use num_complex::Complex64;

use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoiseSrc, OutVar, States, TruncCtx, UnknownAlloc,
};

pub mod ad;
pub mod adev;
pub mod ammeter;
pub mod behavioral;
pub mod bjt;
pub mod bsim12;
pub mod bsim3;
pub mod bsim4;
pub mod bsim_common;
pub mod bsimsoi;
pub mod chan;
pub mod controlled;
pub mod cpl;
pub mod diode;
pub mod ekv;
pub mod fra;
pub mod hisimhv;
pub mod ichold;
pub mod igbt;
pub mod jfet;
pub mod junction;
pub mod kernel;
pub mod laplace;
pub mod ltra;
pub mod machine;
pub mod mesfet;
pub mod mextram;
pub mod mos;
pub mod mos_charge;
pub mod mos_eq;
pub mod nonlinear_lc;
pub mod passive;
pub mod shunt;
pub mod sources;
pub mod switch;
pub mod tline;
pub mod txl;
pub mod urc;
pub mod vbic;
pub mod vdmos;
mod vdmos_subthres_table;

/// One batch of devices of the same kind.
pub trait DeviceGroup: Send {
    fn kind(&self) -> &'static str;

    /// Phase A: internal nodes, branch currents, state slots.
    fn alloc_unknowns(&mut self, _a: &mut UnknownAlloc) -> Result<(), SimError> {
        Ok(())
    }

    /// Phase B: matrix entries (and resolution of controlling branches).
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError>;

    /// Newton load: stamp the linearized companion model at `c.x`.
    fn load(&mut self, c: &mut LoadCtx);

    /// Small-signal stamps at the operating point (call after a final `load`).
    fn load_ac(&mut self, _c: &mut AcCtx) {}

    /// Noise generators at the operating point (call after a final load).
    fn noise(&self, _c: &NoiseCtx, _out: &mut Vec<NoiseSrc>) {}

    /// Set initial transient state for a `uic` start (charges from `ic=`).
    fn init_uic(&mut self, _x: &[f64], _st: &mut States) {}

    /// Called after a time point is accepted.
    fn accept(&mut self, _x: &[f64], _st: &States, _time: f64) {}

    /// True (once) if the last accepted point contained a discontinuous
    /// event (e.g. a switch changed state); the integrator restarts with
    /// backward Euler like at a breakpoint.
    fn take_event(&mut self) -> bool {
        false
    }

    /// True (once) if the last accepted point ended a located switching
    /// event: the next step restarts from 16x the crossing step.
    fn take_restart(&mut self) -> bool {
        false
    }

    /// Behavioral-source step rejection: true if a source's value moved by
    /// more than its `tripdv` over the trial step `h` (longer than its
    /// `tripdt`) from the last accepted point. The trial is retried with h/8.
    fn trip_trial(&self, _x: &[f64], _h: f64) -> bool {
        false
    }

    /// Behavioral-source step planning after an accepted point: the
    /// `tripdt` of the first source whose last change `dv` satisfies
    /// `|dv| * intent / h_prev >= tripdv / 2` (`intent`: the step that was
    /// planned before the hmax cap, `h_prev`: the step before the last one),
    /// or infinity.
    fn trip_plan(&self, _intent: f64, _h_prev: f64) -> f64 {
        f64::INFINITY
    }

    /// Largest acceptable step (LTE / event control) for the candidate point.
    fn trunc(&self, _c: &TruncCtx, _x: &[f64], _xprev: &[f64]) -> f64 {
        f64::INFINITY
    }

    /// First source breakpoint strictly after `t`. Breakpoints are hit
    /// exactly and restart the integration (backward Euler, small step).
    fn next_breakpoint(&self, _t: f64) -> f64 {
        f64::INFINITY
    }

    /// First waveform corner strictly after `t` (PULSE). Corners are hit
    /// exactly but do not restart the integration: the step that was cut
    /// short is resumed after the corner (LTspice behaviour, oracle).
    fn next_corner(&self, _t: f64) -> f64 {
        f64::INFINITY
    }

    /// First landing point strictly after `t`: hit exactly, after which the
    /// step that was cut short continues as planned (no restart, no
    /// growth limit). A-device outputs switching after a short `Td`.
    fn next_landing(&self, _t: f64) -> f64 {
        f64::INFINITY
    }

    /// Time-dependent cap on the step taken from `t` (`.fra` stimulus).
    fn max_step_at(&self, _t: f64) -> f64 {
        f64::INFINITY
    }

    /// Largest next step after the accepted time point `t` (curved source
    /// waveforms limit the step, see `Waveform::step_hint`).
    fn step_hint(&self, _t: f64) -> f64 {
        f64::INFINITY
    }

    /// Smallest waveform feature / max step hints: (min_feature, max_step).
    fn time_hints(&self) -> (f64, f64) {
        (f64::INFINITY, f64::INFINITY)
    }

    /// Reject a transient analysis this group cannot simulate.
    fn check_tran(&self) -> Result<(), SimError> {
        Ok(())
    }

    /// Resolve transient-dependent defaults of waveforms.
    fn resolve_tran(&mut self, _hmax: f64, _tstop: f64) {}

    /// Suspend (`true`) or restore (`false`) forced initial values that an
    /// operating point "found by inspection" ignores (B-source `ic=`).
    /// Returns true if the group forces any.
    fn suspend_ics(&mut self, _off: bool) -> bool {
        false
    }

    /// Output variables (names) of this group, in a fixed order.
    fn outputs(&self, _out: &mut Vec<OutVar>) {}

    /// Real output values in the order of [`outputs`](Self::outputs).
    fn eval_outputs(&self, _x: &[f64], _st: &States, _out: &mut Vec<f64>) {}

    /// Complex (AC) output values in the order of [`outputs`](Self::outputs).
    fn eval_outputs_ac(&self, _x: &[Complex64], _omega: f64, _out: &mut Vec<Complex64>) {}

    /// The next [`eval_outputs`](Self::eval_outputs) reports a stand-alone
    /// operating point (`.op`, or the `.op.raw` before `.ac`/`.noise`/`.tf`)
    /// rather than a point of a `.dc` sweep or a transient. Some devices
    /// report differently there (VDMOS gate current; matches LTspice).
    fn set_op_report(&mut self, _on: bool) {}

    /// A `.dc` sweep point converged at `x` (`None`: a new sweep begins,
    /// forget the history).
    fn dc_point(&mut self, _x: Option<&[f64]>) {}

    /// Override the DC value of an independent source (for `.dc` sweeps and
    /// `.tf`). Returns true if the source belongs to this group.
    fn set_dc_override(&mut self, _name: &str, _value: Option<f64>) -> bool {
        false
    }

    /// Current DC value of a named independent source.
    fn dc_value_of(&self, _name: &str) -> Option<f64> {
        None
    }

    /// Re-evaluate temperature-dependent parameters.
    fn set_temp(&mut self, _temp: f64, _p: &crate::ctx::SimParams) {}

    /// Transient state kept outside [`States`] (delay histories, digital
    /// levels), flattened for `.savestate`. Most devices keep everything in
    /// `States` and have nothing to add.
    fn save_extra(&self) -> Vec<f64> {
        Vec::new()
    }

    /// Restore what [`save_extra`](Self::save_extra) produced (`.loadstate`).
    fn load_extra(&mut self, _data: &[f64]) {}

    /// The operating point converged at `x`: settle any event-driven
    /// state against it (`.digital` logic). True if that changed what the
    /// group stamps, so the operating point must be solved again.
    fn op_settle(&mut self, _x: &[f64]) -> bool {
        false
    }

    /// Operating point fallback for a loop whose logic has no consistent
    /// state (a comparator closing a loop with no DC equilibrium): with
    /// `Some(x)`, decide the logic outputs at the solution `x` (the
    /// hysteresis memory being the decision of the last load, in `st`) and
    /// hold them while the analog part is solved; with `None`, release
    /// them. Returns the held levels (empty for groups without logic).
    fn hold_logic(&mut self, _x: Option<&[f64]>, _st: &States) -> Vec<f64> {
        Vec::new()
    }

    /// Digital change lists from `tstart` on (`.digital` logic), for
    /// [`Run::digital`](tspice_wave::dataset::Run::digital).
    fn digital_traces(&self, _tstart: f64) -> Vec<tspice_wave::dataset::DigitalTrace> {
        Vec::new()
    }

    /// Warnings found while simulating (reported once, in the log).
    fn take_warnings(&mut self) -> Vec<String> {
        Vec::new()
    }

    /// Number of instances.
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Look up a numeric instance parameter by any of several keys.
pub fn param(e: &tspice_netlist::circuit::Element, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|k| e.params.get(*k).copied())
}

/// Device temperature (degC) fixed by the instance (`temp=`) or by the model
/// (`t_abs`, the PSpice absolute device temperature; the instance wins).
pub fn dev_temp(
    e: &tspice_netlist::circuit::Element,
    m: Option<&tspice_netlist::circuit::Model>,
) -> Option<f64> {
    param(e, &["temp"]).or_else(|| m.and_then(|m| lookup(m, "t_abs")))
}

/// Model `t_rel_gobal` (sic, LTspice's spelling): an offset from the circuit
/// temperature. LTspice adds it as an absolute temperature: a diode with
/// `t_rel_gobal=-10` at temp=-40 behaves as at 223 degC, i.e. the device runs
/// at temp + t_rel_gobal + 273.15 degC (oracle, coverage `diode_temp3`,
/// `bjt_temp5`, `jfet_temp1`, `mos1_temp1`).
pub fn dev_dtemp(m: Option<&tspice_netlist::circuit::Model>) -> f64 {
    m.and_then(|m| lookup(m, "t_rel_gobal"))
        .map_or(0.0, |d| d + junction::CTOK)
}

pub fn has_flag(e: &tspice_netlist::circuit::Element, flag: &str) -> bool {
    e.flags.iter().any(|f| f.eq_ignore_ascii_case(flag))
}

/// Equivalent model-parameter names (the netlist front end canonicalizes to
/// the first name of each group in crates/tspice-netlist/params.json, e.g.
/// `va` -> `vaf`, `t_measured` -> `tnom`); device code may ask for either
/// spelling.
const ALIASES: &[&[&str]] = &[
    &["tnom", "t_measured", "tref"],
    &["ise", "c2"],
    &["isc", "c4"],
    &["cjs", "ccs"],
    &["ikf", "ik"],
    &["mjc", "mc"],
    &["mje", "me"],
    &["vjc", "pc"],
    &["vje", "pe"],
    &["vjs", "ps"],
    &["xti", "pt"],
    &["vaf", "va"],
    &["vto", "vt0"],
    &["uo", "u0"],
    &["cjo", "cj0"],
    &["ksubthres", "subthres"],
];

pub(crate) fn lookup(m: &tspice_netlist::circuit::Model, key: &str) -> Option<f64> {
    if let Some(v) = m.params.get(key) {
        return Some(*v);
    }
    let group = ALIASES.iter().find(|g| g.contains(&key))?;
    group.iter().find_map(|k| m.params.get(*k).copied())
}

/// PSpice device-temperature overrides on a model card: `t_abs` (absolute
/// device temperature, Celsius) and `t_rel_gobal` (LTspice's spelling;
/// `t_rel_global` accepted too), returned as the offset to add to the
/// global temperature in Celsius.
pub fn model_temp(m: Option<&tspice_netlist::circuit::Model>) -> (Option<f64>, f64) {
    let t_abs = m.and_then(|m| m.params.get("t_abs").copied());
    let rel = m
        .and_then(|m| {
            m.params
                .get("t_rel_gobal")
                .or_else(|| m.params.get("t_rel_global"))
                .copied()
        })
        // LTspice adds the offset as if it were an absolute Celsius value
        // converted to Kelvin: T = Tglobal + t_rel_gobal + 273.15 (oracle,
        // coverage mos1_temp1: t_rel_gobal = -10 at .temp -40/27/125 gives
        // the bulk leakage of 223/290/388 C, t_rel_gobal = 50 that of
        // 283/350/448 C)
        .map(|r| r + junction::CTOK)
        .unwrap_or(0.0);
    (t_abs, rel)
}

/// Device temperature (Celsius): the instance `temp`, else the model's
/// `t_abs`, else the global temperature plus the `t_rel_gobal` offset
/// (oracle, coverage mos1_temp1/jfet_temp1).
pub fn device_temp(inst: Option<f64>, model: (Option<f64>, f64), global: f64) -> f64 {
    inst.or(model.0).unwrap_or(global + model.1)
}

/// Model parameter with default.
pub fn mp(m: Option<&tspice_netlist::circuit::Model>, key: &str, default: f64) -> f64 {
    m.and_then(|m| lookup(m, key)).unwrap_or(default)
}

/// Model parameter, trying several aliases.
pub fn mpa(m: Option<&tspice_netlist::circuit::Model>, keys: &[&str], default: f64) -> f64 {
    m.and_then(|m| keys.iter().find_map(|k| lookup(m, k)))
        .unwrap_or(default)
}

pub fn mgiven(m: Option<&tspice_netlist::circuit::Model>, key: &str) -> bool {
    m.is_some_and(|m| lookup(m, key).is_some())
}

/// Model flag (bare keyword, stored either as a numeric param >= 0.5 or as text).
pub fn mflag(m: Option<&tspice_netlist::circuit::Model>, key: &str) -> bool {
    m.is_some_and(|m| m.params.get(key).is_some_and(|v| *v >= 0.5) || m.text.contains_key(key))
}

/// Test helpers: build elements and models without a netlist.
#[cfg(test)]
pub mod testutil {
    use tspice_netlist::circuit::{Element, ElementKind, Model};

    pub fn element(
        name: &str,
        kind: ElementKind,
        nodes: &[u32],
        params: &[(&str, f64)],
    ) -> Element {
        Element {
            name: name.into(),
            kind,
            nodes: nodes.to_vec(),
            model: Some("m".into()),
            params: params.iter().map(|(k, v)| ((*k).into(), *v)).collect(),
            exprs: Default::default(),
            flags: Vec::new(),
            source: None,
            ac: None,
            control: None,
            extra: Vec::new(),
        }
    }

    pub fn model(kind: &str, params: &[(&str, f64)]) -> Model {
        Model {
            name: "m".into(),
            kind: kind.into(),
            params: params.iter().map(|(k, v)| ((*k).into(), *v)).collect(),
            text: Default::default(),
        }
    }
}
