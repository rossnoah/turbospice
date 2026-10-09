//! The elaborated ("flat") circuit: the contract between the netlist front end
//! (`tspice-netlist`) and the simulator (`tspice-sim`).
//!
//! Elaboration resolves `.include`/`.lib`, flattens subcircuits (hierarchical
//! names joined with `:` like LTspice, e.g. `x1:r3`, node `x1:n001`), binds
//! `.param`s for one point of the run plan, and evaluates every numeric
//! parameter that does not depend on circuit state. Only behavioral
//! expressions (B-sources, `value={...}` on E/G, etc.) remain symbolic.
//!
//! # Conventions used by the front end
//!
//! Only what the netlist states is recorded; LTspice's implicit defaults
//! (inductor Rser = 1 mOhm unless coupled or `thev_induc`, capacitor/inductor
//! leakage, PULSE rise-time limiting, ...) are left to the simulator.
//! Keys are lower-case. Behavioral expressions have parameters substituted,
//! `.func`s inlined, and node/device names made hierarchical; what remains is
//! `V()`, `I()`, `time`, plus `x` (C `Q=` / L `Flux=`) and `s` (Laplace).
//!
//! | Kind | nodes | params / exprs |
//! |---|---|---|
//! | R / C / L | 2 | `r` / `c` / `l` (or `exprs["r"]` etc. if state-dependent), `rser`, `lser`, `rpar`, `cpar`, `rlshunt`, `ic`, `m`, `temp`, `tc1..tcN`; C `exprs["q"]`, L `exprs["flux"]`; L hysteresis `hc bs br a lm lg n`; optional `model` (PSpice `RES`) |
//! | K | none | `extra` = coupled inductor names, `params["k"]` |
//! | V / I | 2 | `source`, `ac`; `params["dc"]` if both DC and a waveform are given; `rser`, `cpar`, `exprs["trigger"]`, I `exprs["table"]` (of `V(n+,n-)`), `step1..`, flag `load`, `extra` `wavefile=<path>` |
//! | E / G | 4 (`gain`, or `exprs["laplace"]`) or 2 (`exprs["value"]` from `value=`, `table=`, `POLY`) | `value` is the output voltage (E) / current (G) |
//! | F / H | 2 | `control` + `gain`, or `exprs["value"]` (from `value=`/`POLY`, using `I(vname)`) |
//! | B | 2 | exactly one of `exprs["v"|"i"|"r"|"p"]`, optional `exprs["laplace"]`; `ic`, `tripdv`, `tripdt`, `rpar`, `vprx`, ... |
//! | D / Q / J / M / Z | 2 / 3-4 / 3 / 3-4 / 3 | `model`, `params["area"]` (positional), instance params, flags (`off`) |
//! | S / W | 4 / 2 | `model`; W `control`; flags `on`/`off` |
//! | T / O / U | 4 / 4 / 3 | T `zo`, `td` (or `f`, `nl`); O/U `model` |
//! | A | 8 | `model` = device type word (`and`, `buf`, `schmitt`, ...), not a `.model` |
//!
//! Multi-valued instance params (`IC=1,2,3`) become `ic1`, `ic2`, `ic3`.

use std::collections::BTreeMap;

use tspice_expr::Expr;

/// Node index. `0` is always ground (`0`/`GND`).
pub type NodeId = u32;
pub const GROUND: NodeId = 0;

#[derive(Debug, Clone, Default)]
pub struct FlatCircuit {
    pub title: String,
    /// Node names indexed by `NodeId` (`nodes[0] == "0"`).
    pub nodes: Vec<String>,
    pub elements: Vec<Element>,
    /// Model cards by lower-case name.
    pub models: BTreeMap<String, Model>,
    pub analyses: Vec<Analysis>,
    pub options: Options,
    /// `.ic V(n)=v` / `I(L)=i` (already evaluated).
    pub ics: Vec<InitialCondition>,
    pub nodesets: Vec<(NodeId, f64)>,
    /// `.save` patterns; empty = save everything (subject to options).
    pub saves: Vec<String>,
    /// `.meas` statements, kept as source text + parsed form for `tspice-wave`.
    pub measures: Vec<MeasureSpec>,
    /// `.four` requests.
    pub fourier: Vec<FourierSpec>,
    /// Temperature for this run (deg C), from `.temp`/`.step temp`/`.options temp`.
    pub temp: f64,
    /// `.step` values for this run point, outermost dimension last, e.g.
    /// `[("rload", 10.0), ("temp", 27.0)]`. Empty when nothing is stepped.
    /// Names: param name, `temp`, source name, or `model(param)`.
    pub step_params: Vec<(String, f64)>,
    /// The `step_params` names that step an independent source's value
    /// (`.step V1 1 5 1`), as opposed to a parameter, `temp` or a model
    /// parameter.
    pub stepped_sources: Vec<String>,
    /// LTspice display names for elements, keyed by `Element::name`:
    /// instance path lower-case, leaf as written (`xtop:x2:Rq`), which is how
    /// LTspice names device currents in the `.raw` file.
    pub display_names: BTreeMap<String, String>,
    /// Subcircuit instance pins, outermost instances first. Lets the
    /// simulator report LTspice's pin currents `Ix(x1:pin)` (positive into
    /// the subcircuit).
    pub subckt_pins: Vec<SubcktPin>,
    /// Where each model of `models` is defined: (file id, byte offset).
    /// LTspice lists `.noise` contributions model by model in definition
    /// order (oracle).
    pub model_order: BTreeMap<String, (u32, u32)>,
    /// `.net` request (network parameters computed during `.ac`).
    pub net: Option<NetSpec>,
    /// Every `.net` request in netlist order (`net` is the last one). LTspice
    /// computes each and writes their vectors one block after another
    /// (oracle, Educational/S-param.asc).
    pub nets: Vec<NetSpec>,
    /// `.wave` requests (write `.wav` files from `.tran` results).
    pub waves: Vec<WaveSpec>,
    /// `.savestate` / `.tran ... savestate` requests.
    pub savestates: Vec<StateSave>,
    /// `.loadstate` / `.tran ... loadstate` request.
    pub loadstate: Option<StateLoad>,
    /// Event-driven digital logic from `.digital` blocks (TurboSpice
    /// extension, docs/spec/digital.md). Empty for LTspice netlists.
    pub digital: DigitalNetlist,
}

/// The flattened contents of every `.digital` block (TurboSpice extension;
/// the syntax and semantics are in docs/spec/digital.md).
///
/// Digital nets live in their own namespace: hierarchical lower-case names
/// (`x1:q`), with buses already expanded into bit nets named `q[3]`, ...
/// Only the bridges (`a2d`, `d2a`, `adc`, `dac`) touch analog nodes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DigitalNetlist {
    /// `.model <name> logic ...` cards by lower-case name.
    pub models: BTreeMap<String, DigitalModel>,
    /// Primitive and bridge instances in netlist order.
    pub insts: Vec<DigitalInst>,
}

impl DigitalNetlist {
    pub fn is_empty(&self) -> bool {
        self.insts.is_empty()
    }
}

/// A `.model <name> logic` card: bridge thresholds, levels, edges.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DigitalModel {
    pub name: String,
    /// Evaluated parameters, lower-case keys (`vil`, `vih`, `voh`, ...).
    pub params: BTreeMap<String, f64>,
}

/// One digital primitive or bridge instance.
#[derive(Debug, Clone, PartialEq)]
pub struct DigitalInst {
    /// Hierarchical lower-case instance name (`u1`, `x1:u3`).
    pub name: String,
    /// Primitive type, lower-case (`and`, `dff`, `counter`, `a2d`, ...).
    pub kind: String,
    /// Positional pins in netlist order.
    pub pins: Vec<DigitalPin>,
    /// Numeric parameters (lower-case keys).
    pub params: BTreeMap<String, f64>,
    /// Non-numeric parameters (`ic=x`, `op=lt`, `data=1,2,3`, `model=`).
    pub text: BTreeMap<String, String>,
    /// Where the instance is written (diagnostics).
    pub span: crate::source::Span,
}

/// A positional pin of a digital instance.
#[derive(Debug, Clone, PartialEq)]
pub enum DigitalPin {
    /// Digital net(s): one name for a bit, the bit nets of a bus
    /// (`q[3:0]` -> `q[3]`, `q[2]`, `q[1]`, `q[0]`, most significant first).
    Net(Vec<String>),
    /// An analog node (the analog side of a bridge).
    Node(NodeId),
}

/// `.net [V(out[,ref])|I(Rout)] <Vin|Iin> [Rin=..] [Rout=..]`.
#[derive(Debug, Clone, PartialEq)]
pub struct NetSpec {
    /// Output port: a node pair or a resistor (`I(Rout)`); `None` for a 1-port.
    pub output: Option<OutputVar>,
    /// Input source (lower-case element name).
    pub input_source: String,
    /// Termination overrides.
    pub rin: Option<f64>,
    pub rout: Option<f64>,
}

/// `.wave <file> <Nbits> <SampleRate> <trace> ...`.
#[derive(Debug, Clone, PartialEq)]
pub struct WaveSpec {
    /// File name as written (relative to the netlist's directory unless absolute).
    pub file: String,
    pub bits: u32,
    pub sample_rate: f64,
    /// Traces, as written (`V(out)`, `I(R1)`, `V(a,b)`).
    pub traces: Vec<String>,
}

/// Request to save the simulator state.
#[derive(Debug, Clone, PartialEq)]
pub struct StateSave {
    /// File name as written; `None` = `<netlist base>.state`.
    pub file: Option<String>,
    /// Save at this time; `None` = at the end of the run.
    pub time: Option<f64>,
}

/// Request to restore a saved simulator state before a `.tran`.
#[derive(Debug, Clone, PartialEq)]
pub struct StateLoad {
    /// File name as written; `None` = `<netlist base>.state`.
    pub file: Option<String>,
    /// `reset`: report time relative to the saved time.
    pub reset: bool,
}

/// One pin of a subcircuit instance.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SubcktPin {
    /// Lower-case instance path, e.g. `x1` or `x1:x2`.
    pub instance: String,
    /// Lower-case pin (port) name from the `.subckt` line.
    pub pin: String,
    /// Node the pin is connected to.
    pub node: NodeId,
    /// Element terminals that reach `node` through this pin, as
    /// `(index into FlatCircuit::elements, index into Element::nodes)`,
    /// including terminals of nested instances.
    pub terminals: Vec<(u32, u32)>,
    /// Symbol pin name from the schematic netlister's `;§pnba IN+)IN-)OUT`
    /// comment on the instance line (lower-case). LTspice lists it as an alias
    /// of the pin current (`Ix(u1:p)` is also `Ix(u1:in+)`, in the `.raw`
    /// variable list and in `.meas`; oracle).
    pub alias: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Element {
    /// Full hierarchical lower-case instance name, e.g. `r1`, `x1:q3`.
    pub name: String,
    pub kind: ElementKind,
    /// Terminal nodes in SPICE order for the element type.
    pub nodes: Vec<NodeId>,
    /// Model name (lower-case) for D/Q/J/M/S/W/Z/O/U etc.
    pub model: Option<String>,
    /// Evaluated numeric instance params (lower-case keys), e.g. `r`, `c`,
    /// `l`, `rser`, `cpar`, `ic`, `m`, `w`, `l`, `area`, `temp`...
    pub params: BTreeMap<String, f64>,
    /// Instance params that must stay symbolic (behavioral expressions).
    pub exprs: BTreeMap<String, Expr>,
    /// Flags such as `off`, `uic`, `noiseless`, `load`.
    pub flags: Vec<String>,
    /// Independent-source waveform, if any.
    pub source: Option<SourceSpec>,
    /// Small-signal AC stimulus for V/I sources (`AC <mag> [phase]`).
    pub ac: Option<AcSpec>,
    /// Controlling element for F/H (CCCS/CCVS) and W: element name.
    pub control: Option<String>,
    /// Extra free-form tokens we did not interpret (diagnostics/A-devices).
    pub extra: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementKind {
    Resistor,         // R
    Capacitor,        // C
    Inductor,         // L
    MutualInductance, // K (nodes empty; `coupled` in extra)
    VoltageSource,    // V
    CurrentSource,    // I
    Vcvs,             // E
    Cccs,             // F
    Vccs,             // G
    Ccvs,             // H
    Behavioral,       // B (BV/BI in params/exprs: "v" or "i")
    Diode,            // D
    Bjt,              // Q
    Jfet,             // J
    Mosfet,           // M
    Mesfet,           // Z
    VSwitch,          // S
    ISwitch,          // W
    TLine,            // T
    Ltra,             // O
    Urc,              // U
    Special,          // A (LTspice special functions)
    Fra,              // @
    FraProbe,         // &
    /// Y: KSPICE lossy line (`.model txl`); LTspice accepts it.
    Txl,
    /// P: KSPICE coupled lossy lines (`.model cpl`). Nodes: N inputs, the
    /// input reference, N outputs, the output reference. Matrix model
    /// parameters list the upper triangle: `r`, `r#1`, `r#2`, ...
    Cpl,
    /// A `.machine` block (states, rules, outputs; see
    /// `elab::machine` for the element layout).
    Machine,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SourceSpec {
    /// DC value (also used as the DC/OP value of time-varying sources unless overridden).
    Dc(f64),
    /// Omitted fields are filled by the front end as LTspice behaves
    /// (oracle OQ-X2): with only 4 parameters (no Tfall) the pulse stays
    /// high forever (`ton = INFINITY`, `tf = 0`); an omitted Ton is 0; an
    /// omitted Tperiod is 0, meaning a single pulse. `tr`/`tf` of 0 are kept
    /// as 0: LTspice replaces them by min(Ton,Tperiod)/10 (of those given and
    /// non-zero) or 10 ns -- that is up to the simulator.
    Pulse {
        v1: f64,
        v2: f64,
        td: f64,
        tr: f64,
        tf: f64,
        ton: f64,
        tper: f64,
        ncycles: Option<f64>,
    },
    Sin {
        voff: f64,
        vamp: f64,
        freq: f64,
        td: f64,
        theta: f64,
        phi: f64,
        ncycles: Option<f64>,
    },
    Exp {
        v1: f64,
        v2: f64,
        td1: f64,
        tau1: f64,
        td2: f64,
        tau2: f64,
    },
    Sffm {
        voff: f64,
        vamp: f64,
        fcar: f64,
        mdi: f64,
        fsig: f64,
    },
    /// Time/value pairs (already expanded from files/repeats).
    Pwl { points: Vec<(f64, f64)> },
    /// Arbitrary expression of time (LTspice `V=` / value={...}).
    Expr(Expr),
}

/// The DC value and AC stimulus are separate from the waveform.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AcSpec {
    pub mag: f64,
    pub phase_deg: f64,
}

#[derive(Debug, Clone)]
pub struct Model {
    pub name: String,
    /// Lower-case model type: `d`, `npn`, `pnp`, `njf`, `pjf`, `nmos`, `pmos`,
    /// `vdmos`, `sw`, `csw`, `res`, `cap`, `ind`, `ltra`, ...
    pub kind: String,
    /// Evaluated params, lower-case keys.
    pub params: BTreeMap<String, f64>,
    /// Non-numeric params (e.g. `mfg=`, `type=`).
    pub text: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Sweep {
    Lin { start: f64, stop: f64, step: f64 },
    Dec { start: f64, stop: f64, points: f64 },
    Oct { start: f64, stop: f64, points: f64 },
    List(Vec<f64>),
}

impl Sweep {
    /// The sweep points, generated the way LTspice does (oracle,
    /// re/docs/spec/oracle-answers.md OQ-D2): linear sweep point i is
    /// `start + i*step` (not accumulated) and log sweeps accumulate by
    /// multiplication; a stop value that is not
    /// hit exactly is appended (`0 1 0.3` -> 0, .3, .6, .9, 1). `.ac lin N`
    /// is represented as `Lin` with `step = (stop-start)/(N-1)`.
    pub fn points(&self) -> Vec<f64> {
        const MAX: usize = 10_000_000;
        let mut out = Vec::new();
        match *self {
            Sweep::List(ref v) => return v.clone(),
            Sweep::Lin { start, stop, step } => {
                if step == 0.0 || !step.is_finite() || (stop - start) * step < 0.0 {
                    return vec![start];
                }
                let eps = step.abs() * 1e-9;
                let mut v = start;
                while out.len() < MAX
                    && if step > 0.0 {
                        v < stop - eps
                    } else {
                        v > stop + eps
                    }
                {
                    out.push(v);
                    v = start + out.len() as f64 * step;
                }
                out.push(stop);
            }
            Sweep::Dec {
                start,
                stop,
                points,
            }
            | Sweep::Oct {
                start,
                stop,
                points,
            } => {
                let base: f64 = if matches!(self, Sweep::Dec { .. }) {
                    10.0
                } else {
                    2.0
                };
                if points <= 0.0 || start == 0.0 || stop / start <= 0.0 {
                    return vec![start];
                }
                let r = base.powf(1.0 / points);
                let up = stop >= start;
                let r = if up { r } else { 1.0 / r };
                let mut v = start;
                while out.len() < MAX
                    && if up {
                        v.abs() < stop.abs() * (1.0 - 1e-9)
                    } else {
                        v.abs() > stop.abs() * (1.0 + 1e-9)
                    }
                {
                    out.push(v);
                    v *= r;
                }
                out.push(stop);
            }
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DcSweep {
    /// Source name (lower-case) or `temp`.
    pub source: String,
    pub sweep: Sweep,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Analysis {
    Op,
    Dc {
        sweeps: Vec<DcSweep>,
    },
    Tran {
        tstep: f64,
        tstop: f64,
        tstart: f64,
        tmaxstep: Option<f64>,
        uic: bool,
        startup: bool,
        steady: bool,
    },
    Ac {
        sweep: Sweep,
    },
    Noise {
        output: (NodeId, NodeId),
        input_source: String,
        sweep: Sweep,
    },
    Tf {
        output: OutputVar,
        input_source: String,
    },
    /// `.fra`: a transient driven by the `@` analyzers' stimulus schedule.
    /// `tstop` = None runs until every analyzer has finished.
    Fra {
        tstep: f64,
        tstop: Option<f64>,
        tstart: f64,
        tmaxstep: Option<f64>,
        uic: bool,
        startup: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum OutputVar {
    Voltage(NodeId, NodeId),
    Current(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum InitialCondition {
    NodeVoltage(NodeId, f64),
    InductorCurrent(String, f64),
    /// `.ic V(a,b)=v`: differential node voltage.
    NodeVoltageDiff(NodeId, NodeId, f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeasureSpec {
    /// Analysis the measure applies to (`tran`, `ac`, `dc`, `noise`, `op`), if given.
    pub analysis: Option<String>,
    pub name: String,
    /// Remainder of the statement after the name, verbatim.
    pub body: String,
    /// The whole statement (continuation lines included), for diagnostics.
    pub span: crate::source::Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FourierSpec {
    pub freq: f64,
    pub nharmonics: u32,
    pub nperiods: Option<f64>,
    pub outputs: Vec<String>,
}

/// Simulator options. Defaults are LTspice 26 defaults (see re/docs/spec/options.md).
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub abstol: f64,
    pub reltol: f64,
    pub vntol: f64,
    pub chgtol: f64,
    pub trtol: f64,
    pub gmin: f64,
    pub gshunt: f64,
    pub cshunt: f64,
    pub gfarad: f64,
    pub gfloat: f64,
    pub itl1: u32,
    pub itl2: u32,
    pub itl4: u32,
    pub gminsteps: u32,
    pub srcsteps: u32,
    pub ptrantau: f64,
    pub ptranmax: f64,
    pub method: IntegrationMethod,
    pub maxstep: Option<f64>,
    pub temp: f64,
    pub tnom: f64,
    pub numdgt: u32,
    pub measdgt: u32,
    pub noopiter: bool,
    pub thev_induc: bool,
    pub topologycheck: bool,
    pub pivrel: f64,
    pub pivtol: f64,
    /// Anything else (lower-case key -> raw value text).
    pub other: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegrationMethod {
    Trap,
    ModTrap,
    Gear,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            abstol: 1e-12,
            reltol: 1e-3,
            vntol: 1e-6,
            chgtol: 10e-15,
            trtol: 2.0,
            gmin: 1e-12,
            gshunt: 0.0,
            cshunt: 0.0,
            gfarad: 1e-12,
            gfloat: 1e-12,
            itl1: 100,
            itl2: 50,
            itl4: 10,
            gminsteps: 25,
            srcsteps: 25,
            ptrantau: 0.1,
            ptranmax: 0.0,
            method: IntegrationMethod::Trap,
            maxstep: None,
            temp: 27.0,
            tnom: 27.0,
            numdgt: 6,
            measdgt: 12, // oracle: .meas prints 12 significant digits by default
            noopiter: false,
            thev_induc: false,
            topologycheck: true,
            pivrel: 1e-3,
            pivtol: 1e-13,
            other: BTreeMap::new(),
        }
    }
}

/// The name of an element written with a section-sign prefix.
///
/// LTspice's schematic netlister writes `R§LOAD` for a resistor whose
/// InstName (`LOAD`) does not start with the element letter, and `X§U1`
/// for a subcircuit instance `U1`. The letter before `§` only selects the
/// element type: the element *is* called `LOAD` / `U1`. Output vectors are
/// `I(LOAD)` and `Ix(u1:pin)`, internal names are `u1:n1`, and references
/// (`K1 LOAD ...`, `F1 0 a VIN 1`, `I(LOAD)` in expressions) must use the bare
/// name; `I(R§LOAD)` is "No such instance." (oracle, LTspice 26.1.1).
pub fn strip_section_sign(name: &str) -> &str {
    let mut it = name.char_indices();
    match (it.next(), it.next()) {
        (Some((_, c)), Some((i, '§'))) if c.is_ascii_alphabetic() && name.len() > i + 2 => {
            &name[i + '§'.len_utf8()..]
        }
        _ => name,
    }
}
