//! Special-function devices (LTspice-dialect `A` elements, 8 pins), implemented
//! from the help text (re/docs/spec/elements.md §1) and black-box oracle
//! runs (re/docs/spec/answers.md, "A-devices"):
//!
//! * Pin 8 is the common terminal; output currents return through it and
//!   input voltages are measured against it. An input pin tied to pin 8 is
//!   absent.
//! * Gates `BUF`, `AND`, `OR`, `XOR` (inputs pins 1..5), `SCHMITT` (input
//!   V(1)−V(2), i.e. the differential `DIFFSCHMITT` symbol; trips at Vt±Vh),
//!   `DFLOP` (D=1, CLK=3, PRE=4, CLR=5), `SRFLOP` (S=1, R=2, levels): pin 7
//!   is the true output (Q), pin 6 the complement. Outputs are Vhigh/Vlow
//!   behind Rhigh/Rlow (default Rout = 1 Ohm); Td delays, Tau/Cout load the
//!   output. With Trise/Tfall the output stage is a slew-limited driver
//!   into an internal 100 nF capacitance (see [`Slew`]); Tau is then an
//!   error and Cout is ignored.
//! * `COUNTER` (`cycles=` required): counts rising CLK (pin 1) edges modulo
//!   cycles; Phi1 (pin 7) is high for counts below ⌊cycles/2⌋, Phi2 (pin 6)
//!   for the next ⌊cycles/2⌋ counts (oracle: cycles=3 gives Phi1, Phi2,
//!   neither). Td has no effect.
//! * `PHASEDET` (phase/frequency detector, inputs a=1, b=2, threshold Ref,
//!   default 0.5): a rising a sets UP, a rising b sets DN, both reset at
//!   once; the output (pin 7) sources Iout·(UP−DN) (default 100 µA) behind
//!   an internal 1e10 Ohm, clamped at Vhigh/Vlow through Rclamp (default
//!   10 Ohm; no clamp unless given).
//! * `SAMPLEHOLD`: input V(1,2); a rising edge on pin 3 samples, pin 4 high
//!   tracks; output on pin 7.
//! * `VARISTOR`: the pin 7–8 voltage is clamped at ±V(1,2) through Rclamp.
//! * `MODULATOR`: frequency space + (mark−space)·V(1); pin 7 = sin, pin 6 =
//!   cos of the phase, amplitude V(2) (1 when unused).
//! * `OTA`: current into pin 7 = Isrc·tanh(w/Isrc) with w = G·m·(V(2,1)+ref)
//!   (or linear), m = V(3,4) when pin 3 or 4 is used. `Isource`/`Isrc` are
//!   aliases of `Iout`; with `Isink` the curve is mid + half·tanh(w/half)
//!   (mid/half of Isource and Isink), with `asym` each side saturates at
//!   its own limit. Clamps at Vhigh/Vlow (relative to pin 8) through Rclamp,
//!   switched in over `epsilon` with a quadratic; optional Rout/Cout.
//!   Noise: `en` (V/√Hz, input voltage), `in` (A/√Hz, between the inputs),
//!   `incm` (A/√Hz, one source into both inputs), each with a 1/f corner
//!   (`enk`, `ink`, `incmk`: density² · (1 + corner/f)); the densities may
//!   be expressions of `freq`.

use num_complex::Complex64;
use tspice_expr::Expr;
use tspice_netlist::circuit::Element;
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, has_flag, param};
use crate::SimError;
use crate::ctx::{
    AcCtx, LoadCtx, MatrixAlloc, NoiseCtx, NoisePort, NoiseSrc, OutVar, States, TruncCtx,
    UnknownAlloc, dev_display,
};
use crate::expr::{CompiledExpr, DepRef, EvalEnv};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Buf,
    And,
    Or,
    Xor,
    Schmitt,
    Dflop,
    Srflop,
    Counter,
    PhaseDet,
    SampleHold,
    Varistor,
    Modulator,
    Ota,
}

impl Kind {
    /// Logic devices with Vhigh/Vlow outputs.
    fn digital(self) -> bool {
        matches!(
            self,
            Kind::Buf
                | Kind::And
                | Kind::Or
                | Kind::Xor
                | Kind::Schmitt
                | Kind::Dflop
                | Kind::Srflop
                | Kind::Counter
        )
    }
    /// Devices with an event-driven internal state.
    fn stateful(self) -> bool {
        self.digital() || self == Kind::PhaseDet
    }
}

// state slots
const S_L: usize = 0; // logic decision (digital) / held value (S/H) / phase (mod) / UP
const S_A: usize = 1; // clock input value (DFLOP, S/H, COUNTER, PHASEDET a) / fm value (mod)
const S_C: usize = 2; // COUNTER count / PHASEDET DN
const S_Q6: usize = 3; // Cout charge pin 6 (+1 current)
const S_Q7: usize = 5; // Cout charge pin 7 (+1 current)
const S_B: usize = 7; // PHASEDET b input value / DFLOP D input value / COUNTER earlier clock
/// COUNTER's S_B at the operating point: the clock before it counts as low.
const CNT_PRE_OP: f64 = f64::NEG_INFINITY;
const NST: usize = 8;

/// Noise density of an OTA: constant or expression of `freq` (and nodes).
#[derive(Debug, Clone)]
enum Dens {
    None,
    Const(f64),
    Expr(Expr, Option<CompiledExpr>, Vec<usize>),
}

impl Dens {
    fn from(e: &Element, key: &str) -> Dens {
        if let Some(x) = e.exprs.get(key) {
            Dens::Expr(x.clone(), None, Vec::new())
        } else if let Some(v) = param(e, &[key]) {
            Dens::Const(v)
        } else {
            Dens::None
        }
    }
    fn given(&self) -> bool {
        !matches!(self, Dens::None)
    }
    fn compile(&mut self, m: &MatrixAlloc, name: &str) -> Result<(), SimError> {
        if let Dens::Expr(src, c, deps) = self {
            let mut err = None;
            let compiled = CompiledExpr::compile(src, &mut |r| match r {
                DepRef::Ident(n) if n.eq_ignore_ascii_case("freq") => Some(0),
                DepRef::Node(n) => match m.node_of(n) {
                    Some(u) => {
                        deps.push(u);
                        Some(deps.len() as u32)
                    }
                    None => {
                        err = Some(format!("unknown node {n}"));
                        None
                    }
                },
                _ => None,
            })
            .map_err(|e| SimError::Setup(format!("{name}: {e}")))?;
            if let Some(e) = err {
                return Err(SimError::Setup(format!("{name}: {e}")));
            }
            *c = Some(compiled);
        }
        Ok(())
    }
    /// Density at `freq` with the operating point `x`.
    fn at(&self, freq: f64, x: &[f64]) -> f64 {
        match self {
            Dens::None => 0.0,
            Dens::Const(v) => *v,
            Dens::Expr(_, Some(c), deps) => {
                let mut d = Vec::with_capacity(deps.len() + 1);
                d.push(freq);
                d.extend(deps.iter().map(|&u| x[u]));
                c.eval_value(&d, &EvalEnv::default())
            }
            Dens::Expr(_, None, _) => 0.0,
        }
    }
}

/// Longest `Td` whose output edge is a landing point rather than a hard
/// breakpoint (see [`ADev::soft_td`]).
const ADEV_SOFT_TD: f64 = 10e-9;

#[derive(Debug, Clone)]
struct ADev {
    name: String,
    kind: Kind,
    n: [usize; 8],
    /// Input pins (1-based) that are used (not tied to pin 8).
    used: [bool; 8],
    vhigh: f64,
    vlow: f64,
    vref: f64,
    rhigh: f64,
    rlow: f64,
    td: f64,
    trise: f64,
    tfall: f64,
    cout: f64,
    /// Trise/Tfall output stage (digital kinds): the slew-limited driver
    /// resistance, its rise/fall current limits and the parallel output
    /// resistances at the high/low level (given Rout/Rhigh/Rlow only).
    slew: Option<Slew>,
    vt: f64,
    vh: f64,
    cycles: u64,
    // OTA / varistor / phase detector
    g: f64,
    iout: f64,
    isink: f64,
    rclamp: f64,
    epsilon: f64,
    /// Clamp levels given (PHASEDET has no clamp by default).
    clamp: bool,
    oref: f64,
    rout: f64,
    linear: bool,
    asym: bool,
    en: Dens,
    enk: f64,
    inn: Dens,
    ink: f64,
    incm: Dens,
    incmk: f64,
    // modulator
    mark: f64,
    space: f64,
    st: usize,
    /// conductance handles pin6-com, pin7-com
    h6: [usize; 4],
    h7: [usize; 4],
    /// handles (row pin p, col node k) for p in {6,7} and k in 1..=4 plus com
    hdep: [[[usize; 2]; 5]; 2],
    /// timed output transitions of pins 7 and 6: (start, from, to, duration)
    tr: [Option<(f64, f64, f64, f64)>; 2],
    /// logic of pins 7 and 6 at the last transition (NaN before the first)
    last_l: [f64; 2],
    /// A transition without Td lags its accepted point by half of the next
    /// step, which is not known until that step is accepted
    lag_pending: [bool; 2],
    /// Breakpoint of a transition without Td (0.9 of its duration)
    tbp: [f64; 2],
    /// output currents of pins 6 and 7 at the last load (into the device)
    i6: f64,
    i7: f64,
    // AC linearization: output pin conductances and dependency gains
    g6: f64,
    g7: f64,
    /// d(I into pin7 from device)/dV(node k) for k = pin1..pin4, com
    dep7: [f64; 5],
    /// Untimed DFLOP in a transient: the time of the step being solved,
    /// the loads seen at it and the D value latched at the clock edge
    /// (see `Kind::Dflop` in `decide`)
    dl_time: f64,
    dl_k: u32,
    dl_d: Option<bool>,
    /// Operating point only: logic level and count held fixed while the
    /// analog part is solved (see [`DeviceGroup::hold_logic`]).
    held: Option<(f64, f64)>,
    /// Pins 7 and 6 drive nothing but A-device inputs.
    logic_net: [bool; 2],
}

/// Output stage of a digital device with Trise/Tfall (oracle, re/docs/spec/
/// answers.md "A-device outputs with Trise/Tfall"): a 100 nF capacitance to
/// pin 8 driven by `(Vtarget - V)/R`, limited to `Irise` towards a high
/// target and `-Ifall` towards a low one, with
/// `R = (Trise*Tfall/(Trise+Tfall))/1us` and `Irise = C*swing/Trise`,
/// `Ifall = C*swing/Tfall`; a given Rout/Rhigh/Rlow is a resistance from
/// the pin to pin 8 while the target is at that level. Cout is ignored.
#[derive(Debug, Clone, Copy)]
struct Slew {
    r: f64,
    irise: f64,
    ifall: f64,
    rpar_high: Option<f64>,
    rpar_low: Option<f64>,
}

/// Internal capacitance of a Trise/Tfall output (oracle: 100 nF).
const SLEW_C: f64 = 1e-7;

impl Slew {
    /// Current into the pin and its conductance (d/dV of the current out of
    /// the pin) at pin voltage `v` for the target level `vt`.
    ///
    /// With `secant` (operating-point iterations) a current-limited stage
    /// reports the secant slope `I/|Vtarget - V|` instead of 0: the 100 nF
    /// capacitance is open at DC, so with the true derivative the pin has
    /// no conductance at all while the iterate is more than `I*R` from the
    /// target, and the matrix is singular (or, under gmin stepping, the
    /// limit current drives the pin to kV). The secant lands an unloaded
    /// pin on its target in one iteration and equals `1/R` where the limit
    /// starts. The current itself stays exact, so the solution is
    /// unchanged; only the Newton path differs (chains of 74LVC1G04
    /// macromodels: oracle and conformance/circuits/library).
    fn drive(&self, vt: f64, v: f64, high: bool, secant: bool) -> (f64, f64) {
        // only the current towards the target level is limited (oracle: a
        // low pin held below its low level is pulled up through R alone)
        let lin = (vt - v) / self.r;
        let glim = |ilim: f64| {
            if secant {
                ilim / (vt - v).abs().max(1e-300)
            } else {
                0.0
            }
        };
        let (mut i, mut g) = if high && lin > self.irise {
            (self.irise, glim(self.irise))
        } else if !high && lin < -self.ifall {
            (-self.ifall, glim(self.ifall))
        } else {
            (lin, 1.0 / self.r)
        };
        if let Some(rp) = if high { self.rpar_high } else { self.rpar_low } {
            i -= v / rp;
            g += 1.0 / rp;
        }
        (i, g)
    }
}

#[derive(Debug, Default)]
pub struct ADevGroup {
    devs: Vec<ADev>,
    event: bool,
    /// Step after an accepted point that started a timed transition
    /// (Trise/Tfall without Td): duration/8 (oracle).
    restart_step: Option<f64>,
    /// Time of the last accepted point.
    prev_time: f64,
}

impl ADevGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        let model = e.model.clone().unwrap_or_default().to_ascii_lowercase();
        let kind = match model.as_str() {
            "buf" => Kind::Buf,
            "and" => Kind::And,
            "or" => Kind::Or,
            "xor" => Kind::Xor,
            "schmitt" | "schmtbuf" | "schmtinv" | "diffschmitt" | "diffschmtbuf"
            | "diffschmtinv" => Kind::Schmitt,
            "dflop" => Kind::Dflop,
            "srflop" => Kind::Srflop,
            "counter" => Kind::Counter,
            "phasedet" => Kind::PhaseDet,
            "samplehold" => Kind::SampleHold,
            "varistor" => Kind::Varistor,
            "modulator" | "modulate" => Kind::Modulator,
            "ota" => Kind::Ota,
            // LTspice has no INV (an inverter is a BUF's pin 6): it stops
            // with "Expected valid special function name here." (oracle)
            "inv" => {
                return Err(SimError::Setup(format!(
                    "{}: expected valid special function name here (INV)",
                    e.name
                )));
            }
            other => {
                return Err(SimError::Unsupported(format!(
                    "{}: special function {other}",
                    e.name
                )));
            }
        };
        if e.nodes.len() != 8 {
            return Err(SimError::Setup(format!("{}: expected 8 nodes", e.name)));
        }
        let mut n = [0usize; 8];
        for (i, v) in e.nodes.iter().enumerate() {
            n[i] = *v as usize;
        }
        let com = n[7];
        let mut used = [false; 8];
        for i in 0..7 {
            used[i] = n[i] != com;
        }
        let p = |k: &str| param(e, &[k]);
        let ota = kind == Kind::Ota;
        let pd = kind == Kind::PhaseDet;
        let cycles = if kind == Kind::Counter {
            match p("cycles") {
                Some(c) if c >= 1.0 => c.round() as u64,
                _ => {
                    return Err(SimError::Setup(format!(
                        "{}: Missing value of cycles.",
                        e.name
                    )));
                }
            }
        } else {
            0
        };
        let (vh_def, vl_def) = if ota {
            (2.0, 0.0)
        } else if pd {
            (f64::INFINITY, f64::NEG_INFINITY)
        } else {
            (1.0, 0.0)
        };
        let vhigh = p("vhigh").unwrap_or(vh_def);
        let vlow = p("vlow").unwrap_or(vl_def);
        let rout = p("rout");
        let rdig = rout.unwrap_or(1.0);
        // either time defaults to the other (oracle: XOR with Tfall=5u only
        // also rises in 5 us)
        let trise = p("trise").or(p("tfall")).unwrap_or(0.0);
        let tfall = p("tfall").unwrap_or(trise);
        let tau = p("tau").unwrap_or(0.0);
        let slewed = kind.digital() && (trise > 0.0 || tfall > 0.0);
        if slewed && tau > 0.0 {
            return Err(SimError::Setup(format!(
                "{}: Time constants and rise/fall times cannot be specified for the same part.",
                e.name
            )));
        }
        let slew = slewed.then(|| {
            let swing = (vhigh - vlow).abs();
            let (tr, tf) = (trise.max(1e-30), tfall.max(1e-30));
            let given = |k: &str| p(k).or(rout).map(|r| r.max(1e-9));
            Slew {
                r: (tr * tf / (tr + tf)) / 1e-6,
                irise: SLEW_C * swing / tr,
                ifall: SLEW_C * swing / tf,
                rpar_high: given("rhigh"),
                rpar_low: given("rlow"),
            }
        });
        let cout = if slewed {
            SLEW_C
        } else {
            p("cout").unwrap_or(0.0)
                + if tau > 0.0 && !ota && !pd {
                    tau / rdig.max(1e-9)
                } else {
                    0.0
                }
        };
        let iout = p("iout")
            .or_else(|| p("isource"))
            .or_else(|| p("isrc"))
            .unwrap_or(if pd { 100e-6 } else { 10e-6 });
        let vref_def = if pd { 0.5 } else { 0.5 * (vhigh + vlow) };
        self.devs.push(ADev {
            name: e.name.clone(),
            kind,
            n,
            used,
            vhigh,
            vlow,
            vref: p("ref").unwrap_or(vref_def),
            rhigh: p("rhigh").unwrap_or(rdig).max(1e-9),
            rlow: p("rlow").unwrap_or(rdig).max(1e-9),
            td: if kind == Kind::Counter {
                0.0
            } else {
                p("td").unwrap_or(0.0).max(0.0)
            },
            trise,
            tfall,
            cout,
            slew,
            vt: p("vt").unwrap_or(0.5 * (vhigh + vlow)),
            vh: p("vh").unwrap_or(0.0).abs(),
            cycles,
            g: p("g").unwrap_or(1.0),
            iout,
            isink: p("isink").unwrap_or(-iout),
            rclamp: p("rclamp").unwrap_or(if pd { 10.0 } else { 1.0 }).max(1e-9),
            epsilon: p("epsilon").unwrap_or(0.0).abs(),
            clamp: !pd || p("vhigh").is_some() || p("vlow").is_some(),
            oref: p("ref").unwrap_or(0.0),
            rout: rout.unwrap_or(if pd { 1e10 } else { f64::INFINITY }),
            linear: has_flag(e, "linear"),
            asym: has_flag(e, "asym"),
            en: Dens::from(e, "en"),
            enk: p("enk").unwrap_or(0.0),
            inn: Dens::from(e, "in"),
            ink: p("ink").unwrap_or(0.0),
            incm: Dens::from(e, "incm"),
            incmk: p("incmk").unwrap_or(0.0),
            mark: p("mark").unwrap_or(1e3),
            space: p("space").unwrap_or(0.0),
            st: 0,
            h6: [0; 4],
            h7: [0; 4],
            hdep: [[[0; 2]; 5]; 2],
            tr: [None, None],
            last_l: [f64::NAN; 2],
            lag_pending: [false; 2],
            tbp: [f64::NAN; 2],
            i6: 0.0,
            i7: 0.0,
            g6: 0.0,
            g7: 0.0,
            dep7: [0.0; 5],
            dl_time: f64::NAN,
            held: None,
            logic_net: [false; 2],
            dl_k: 0,
            dl_d: None,
        });
        Ok(())
    }
}

impl ADev {
    fn com(&self) -> usize {
        self.n[7]
    }
    /// Voltage of pin `k` (0-based) relative to the common pin.
    fn v(&self, x: &[f64], k: usize) -> f64 {
        x[self.n[k]] - x[self.com()]
    }
    /// Logic input `k` as seen by the device (the Schmitt input is V(1,2)).
    fn input(&self, x: &[f64], k: usize) -> f64 {
        if self.kind == Kind::Schmitt && k == 0 {
            let a = if self.used[0] { self.v(x, 0) } else { 0.0 };
            let b = if self.used[1] { self.v(x, 1) } else { 0.0 };
            a - b
        } else {
            self.v(x, k)
        }
    }
    fn timed(&self) -> bool {
        self.td > 0.0 || self.trise > 0.0 || self.tfall > 0.0
    }
    fn half(&self) -> u64 {
        self.cycles / 2
    }
    /// Logic of pins 7 and 6 for the state values (S_L, S_C).
    fn pins_logic(&self, l: f64, c: f64) -> [bool; 2] {
        match self.kind {
            Kind::Counter => {
                let n = c.round() as u64;
                let h = self.half();
                [n < h, n >= h && n < 2 * h]
            }
            _ => [l > 0.5, l <= 0.5],
        }
    }
    /// New internal state (S_L, S_C) at `x` given the previous accepted state.
    fn decide(&self, x: &[f64], s1: &[f64], tran: bool, dsamp: Option<bool>) -> (f64, f64) {
        // oracle: an input exactly at the threshold is high
        let hi = |k: usize| self.used[k] && self.v(x, k) >= self.vref;
        let prev = s1[self.st + S_L] > 0.5;
        let b2f = |b: bool| if b { 1.0 } else { 0.0 };
        let l = match self.kind {
            Kind::Buf => hi(0),
            Kind::And => {
                let ins: Vec<usize> = (0..5).filter(|&k| self.used[k]).collect();
                !ins.is_empty() && ins.iter().all(|&k| hi(k))
            }
            Kind::Or => (0..5).any(hi),
            Kind::Xor => (0..5).filter(|&k| hi(k)).count() == 1,
            Kind::Schmitt => {
                let v = self.input(x, 0);
                if v >= self.vt + self.vh {
                    true
                } else if v < self.vt - self.vh {
                    false
                } else {
                    prev
                }
            }
            Kind::Dflop => {
                let clk_prev = s1[self.st + S_A] >= self.vref;
                let clk = hi(2);
                // Without Trise/Tfall/Td, D is sampled at the solution of
                // the step's first Newton iteration that sees the clock
                // edge, solved with the outputs still at their previous
                // state, and latched for the rest of the step: D and the
                // clock rising at the same corner give Q = 1 at the crossing
                // point (oracle: coverage/elements/a_dflop_edge), and a
                // toggle with D fed back from /Q reads the old /Q. A timed
                // output only starts to move after the step, so D is read at
                // the new point (oracle: timestep/adev_toggle_neg)
                let mut q = if !(clk && !clk_prev) {
                    prev
                } else if tran && !self.timed() {
                    // not latched yet (first iteration): hold
                    dsamp.unwrap_or(prev)
                } else {
                    hi(0)
                };
                if hi(3) {
                    q = true;
                }
                if hi(4) {
                    q = false;
                }
                q
            }
            Kind::Srflop => {
                let mut q = prev;
                if hi(0) {
                    q = true;
                }
                if hi(1) {
                    q = false;
                }
                q
            }
            Kind::Counter => {
                // Without Trise/Tfall/Td a clock edge counts at the
                // accepted point after the one that first sees it: the
                // outputs change one point after the crossing (oracle:
                // coverage/elements/a_misc_digital, clk rises 1.50u ->
                // 1.51u, the outputs switch at 1.52u). A timed counter
                // starts its ramp from the crossing point
                // (timestep/adev_counter_trise). The clock before the
                // operating point counts as low, so a clock that is high at
                // the operating point counts once at the first time point
                // (oracle: coverage/elements/a_counter_op_high, an 8-stage
                // ripple counter drops c2..c8 at the first point). S_B holds
                // the clock at the point before S_A (CNT_PRE_OP before it).
                let mut c = s1[self.st + S_C].round() as u64;
                let pre_op = s1[self.st + S_B] == CNT_PRE_OP;
                let edge = if self.timed() {
                    hi(0) && (s1[self.st + S_A] < self.vref || pre_op)
                } else {
                    s1[self.st + S_A] >= self.vref && (s1[self.st + S_B] < self.vref || pre_op)
                };
                if tran && edge {
                    c = (c + 1) % self.cycles.max(1);
                }
                return (0.0, c as f64);
            }
            Kind::PhaseDet => {
                if !tran {
                    return (0.0, 0.0);
                }
                let mut up = prev;
                let mut dn = s1[self.st + S_C] > 0.5;
                if hi(0) && s1[self.st + S_A] < self.vref {
                    up = true;
                }
                if hi(1) && s1[self.st + S_B] < self.vref {
                    dn = true;
                }
                if up && dn {
                    up = false;
                    dn = false;
                }
                return (b2f(up), b2f(dn));
            }
            _ => false,
        };
        (b2f(l), 0.0)
    }
    /// Output level of pin 7 (`pin` 0) or pin 6 (`pin` 1) at time `t`.
    fn level(&self, pin: usize, logic: bool, t: f64, tran: bool) -> f64 {
        let lv = |l: bool| if l { self.vhigh } else { self.vlow };
        if !(tran && self.timed()) {
            return lv(logic);
        }
        match self.tr[pin] {
            None => {
                if self.last_l[pin].is_nan() {
                    lv(logic)
                } else {
                    lv(self.last_l[pin] > 0.5)
                }
            }
            Some((start, from, to, dur)) => {
                let start = if self.lag_pending[pin] && t > start {
                    start + 0.5 * (t - start)
                } else {
                    start
                };
                // a Td-only output has switched at its breakpoint itself
                // (oracle: coverage/elements/a_gate_timing, BUF Td=500n is
                // high at the 1.51 us breakpoint)
                if dur <= 0.0 && t >= start - 1e-12 * start.abs() {
                    to
                } else if t <= start {
                    from
                } else if dur <= 0.0 || t >= start + dur {
                    to
                } else {
                    from + (to - from) * (t - start) / dur
                }
            }
        }
    }
    /// A Td-only output switching after at most 10 ns is landed on without
    /// restarting the integration: the step after it continues the plan.
    /// Longer delays are hard breakpoints (the next step is cut to a tenth).
    /// Oracle: two chained BUFs from a PULSE, `.tran 0 600n` (max step
    /// 0.586 ns): with Td = 1n ... 10n the step after each output edge is
    /// the full 0.586 ns, with Td = 10.5n ... 25n a tenth of the landing
    /// step; the same 10 ns limit with a 0.2 ns or 9.8 ns max step and
    /// another PULSE (`timestep/adev_td_soft*`).
    ///
    /// tspice keeps the hard breakpoint when the output drives anything but
    /// A-device inputs: in a ring of Td=5n buffers with RC stages between
    /// them LTspice's landing makes the period 129.3 ns against a converged
    /// 119.6 ns (the gates decide up to a step late on the RC ramps); the
    /// breakpoint's short steps give 119.55 ns. On a pure logic net there is
    /// nothing to integrate after the edge, and the grids agree with
    /// LTspice's (`timestep/adev_td_soft`).
    fn soft_td(&self, pin: usize, dur: f64) -> bool {
        dur <= 0.0 && self.tbp[pin].is_nan() && self.td <= ADEV_SOFT_TD && self.logic_net[pin]
    }
    /// Target level of a slewed output: it steps at the decision (+Td) and
    /// the pin follows through the slew-limited driver. Other outputs:
    /// [`level`](Self::level).
    fn target(&self, pin: usize, logic: bool, t: f64, tran: bool) -> f64 {
        match self.tr[pin] {
            Some((start, from, to, _)) if tran && self.slew.is_some() => {
                if t > start {
                    to
                } else {
                    from
                }
            }
            _ => self.level(pin, logic, t, tran),
        }
    }
    fn r_of(&self, v: f64) -> f64 {
        if v > 0.5 * (self.vhigh + self.vlow) {
            self.rhigh
        } else {
            self.rlow
        }
    }
    /// Clamp current into the output pin (from the device) and its
    /// conductance at the output voltage `vo` (relative to pin 8).
    fn clamp(&self, vo: f64) -> (f64, f64) {
        if !self.clamp {
            return (0.0, 0.0);
        }
        let gc = 1.0 / self.rclamp;
        let e = self.epsilon;
        let side = |d: f64| -> (f64, f64) {
            // d = distance beyond the limit (>0): returns (current, conductance)
            if e > 0.0 && d < e {
                (gc * d * d / (2.0 * e), gc * d / e)
            } else if e > 0.0 {
                (gc * (d - 0.5 * e), gc)
            } else {
                (gc * d, gc)
            }
        };
        // at exactly the limit the clamp conductance is already in (oracle:
        // an OTA resting at Vlow=0 has the 1/Rclamp output conductance)
        if vo >= self.vhigh {
            let (i, g) = side(vo - self.vhigh);
            (-i, g)
        } else if vo <= self.vlow {
            let (i, g) = side(self.vlow - vo);
            (i, g)
        } else {
            (0.0, 0.0)
        }
    }
}

/// OTA current into pin 7 and its derivatives wrt (vin = V(1,2), mult).
fn ota_i(d: &ADev, vin: f64, m: f64) -> (f64, f64, f64) {
    // w: drive towards positive output current (V(2) above V(1))
    let w = -d.g * m * (vin - d.oref);
    let dw_dvin = -d.g * m;
    let dw_dm = -d.g * (vin - d.oref);
    if d.linear {
        return (w, dw_dvin, dw_dm);
    }
    let (isrc, isnk) = (d.iout.abs().max(1e-30), d.isink);
    let (i, di_dw) = if d.asym {
        let lim = if w >= 0.0 {
            isrc
        } else {
            isnk.abs().max(1e-30)
        };
        let t = (w / lim).tanh();
        (lim * t, 1.0 - t * t)
    } else {
        let mid = 0.5 * (isrc + isnk);
        let half = (0.5 * (isrc - isnk)).abs().max(1e-30);
        let t = (w / half).tanh();
        (mid + half * t, 1.0 - t * t)
    };
    (i, di_dw * dw_dvin, di_dw * dw_dm)
}

impl ADevGroup {
    /// Mark the output pins whose node is a pure logic net (`is_logic`:
    /// driven by one A-device output, read only by A-device inputs).
    pub fn set_logic_nets(&mut self, is_logic: &dyn Fn(usize) -> bool) {
        for d in &mut self.devs {
            // an unused pin (tied to the common pin) drives nothing
            let com = d.n[7];
            let net = |n: usize| n == com || is_logic(n);
            d.logic_net = [net(d.n[6]), net(d.n[5])];
        }
    }
}

impl DeviceGroup for ADevGroup {
    fn kind(&self) -> &'static str {
        "A"
    }
    fn hold_logic(&mut self, x: Option<&[f64]>, st: &States) -> Vec<f64> {
        let mut out = Vec::new();
        for d in &mut self.devs {
            // flip-flops are reset at the operating point whatever their
            // inputs, so there is nothing to hold
            if !d.kind.digital() || matches!(d.kind, Kind::Dflop | Kind::Srflop) {
                continue;
            }
            d.held = x.map(|x| d.decide(x, &st.s[0], false, None));
            if let Some((l, c)) = d.held {
                out.extend_from_slice(&[l, c]);
            }
        }
        out
    }
    fn save_extra(&self) -> Vec<f64> {
        // per device and output pin (7, 6): last level, transition (flag,
        // start, from, to, duration)
        let mut v = Vec::with_capacity(self.devs.len() * 12);
        for d in &self.devs {
            for pin in 0..2 {
                v.push(d.last_l[pin]);
                match d.tr[pin] {
                    Some((a, b, c, e)) => v.extend_from_slice(&[1.0, a, b, c, e]),
                    None => v.extend_from_slice(&[0.0; 5]),
                }
            }
        }
        v
    }
    fn load_extra(&mut self, data: &[f64]) {
        for (d, c) in self.devs.iter_mut().zip(data.as_chunks::<12>().0) {
            for pin in 0..2 {
                let c = &c[pin * 6..pin * 6 + 6];
                d.last_l[pin] = c[0];
                d.tr[pin] = (c[1] != 0.0).then_some((c[2], c[3], c[4], c[5]));
            }
        }
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.st = a.states(NST);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let com = d.com();
            d.h6 = m.conductance(d.n[5], com);
            d.h7 = m.conductance(d.n[6], com);
            for (pi, p) in [d.n[5], d.n[6]].into_iter().enumerate() {
                for k in 0..4 {
                    d.hdep[pi][k] = [m.entry(p, d.n[k]), m.entry(com, d.n[k])];
                }
                d.hdep[pi][4] = [m.entry(p, com), m.entry(com, com)];
            }
            let name = d.name.clone();
            d.en.compile(m, &name)?;
            d.inn.compile(m, &name)?;
            d.incm.compile(m, &name)?;
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        let tran = c.is_tran();
        for d in &mut self.devs {
            let st = d.st;
            let com = d.com();
            let (p6, p7) = (d.n[5], d.n[6]);
            let x = c.x;
            d.dep7 = [0.0; 5];
            let mut v7 = 0.0;
            let mut v6 = 0.0;
            let mut g7 = 0.0;
            let mut g6 = 0.0;
            // small-signal conductances of a slewed stage (the true slope,
            // not the operating-point secant)
            let mut gss: Option<(f64, f64)> = None;
            // dependent current into pin 7 (from the device) for analog kinds
            let mut iext7 = 0.0;
            // Norton source currents of a slewed output stage (pins 7, 6)
            let mut slew7: Option<f64> = None;
            let mut slew6: Option<f64> = None;
            match d.kind {
                k if k.digital() => {
                    let mut dsamp = None;
                    if d.kind == Kind::Dflop && tran && !d.timed() {
                        if c.time != d.dl_time {
                            d.dl_time = c.time;
                            d.dl_k = 0;
                            d.dl_d = None;
                        } else {
                            d.dl_k += 1;
                        }
                        let clk_prev = c.st.s[1][st + S_A] >= d.vref;
                        let clk = d.used[2] && d.v(x, 2) >= d.vref;
                        if clk && !clk_prev {
                            if d.dl_k == 0 {
                                // hold this iteration; decide on the next
                                c.noncon += 1;
                            } else if d.dl_d.is_none() {
                                d.dl_d = Some(d.used[0] && d.v(x, 0) >= d.vref);
                            }
                        }
                        dsamp = d.dl_d;
                    }
                    let (mut l, cnt) = match d.held {
                        Some(h) if !tran => h,
                        _ => d.decide(x, &c.st.s[1], tran, dsamp),
                    };
                    // At the operating point a flip-flop is reset whatever
                    // its inputs, and its /Q pin is the logic complement of
                    // 0 V rather than of Q (oracle: vhigh <= 0 gives /Q at
                    // vlow, as in Educational/Electrometer)
                    let flop = matches!(d.kind, Kind::Dflop | Kind::Srflop);
                    if flop && !tran {
                        l = 0.0;
                    }
                    c.st.s[0][st + S_L] = l;
                    c.st.s[0][st + S_C] = cnt;
                    c.st.s[0][st + S_A] = match d.kind {
                        Kind::Counter => d.v(x, 0),
                        _ => d.v(x, 2),
                    };
                    if d.kind == Kind::Dflop {
                        c.st.s[0][st + S_B] = d.v(x, 0);
                    }
                    if d.kind == Kind::Counter {
                        c.st.s[0][st + S_B] = if tran {
                            c.st.s[1][st + S_A]
                        } else {
                            CNT_PRE_OP
                        };
                    }
                    let lg = d.pins_logic(l, cnt);
                    if !tran {
                        d.last_l = [b2f(lg[0]), b2f(lg[1])];
                    }
                    v7 = d.target(0, lg[0], c.time, tran);
                    // a timed device's pin 6 ramps on its own, with Tfall
                    // when it falls (oracle: BUF Td=20u Trise=50u Tfall=10u),
                    // a flip-flop's /Q from its operating-point level
                    // (timestep/adev_toggle_neg)
                    v6 = if d.kind == Kind::Counter || (tran && d.timed()) {
                        d.target(1, lg[1], c.time, tran)
                    } else if flop && !tran {
                        let v = if 0.0 >= d.vref { d.vlow } else { d.vhigh };
                        d.last_l[1] = b2f(v == d.vhigh);
                        v
                    } else {
                        d.vhigh + d.vlow - v7
                    };
                    if let Some(sl) = d.slew {
                        let mid = 0.5 * (d.vhigh + d.vlow);
                        let vp7 = d.v(x, 6);
                        let (i, g) = sl.drive(v7, vp7, v7 > mid, !tran);
                        slew7 = Some(i + g * vp7);
                        g7 = g;
                        let vp6 = d.v(x, 5);
                        let (i, g) = sl.drive(v6, vp6, v6 > mid, !tran);
                        slew6 = Some(i + g * vp6);
                        g6 = g;
                        gss = Some((
                            sl.drive(v7, vp7, v7 > mid, false).1,
                            sl.drive(v6, vp6, v6 > mid, false).1,
                        ));
                    } else {
                        g7 = 1.0 / d.r_of(v7);
                        g6 = 1.0 / d.r_of(v6);
                    }
                }
                Kind::PhaseDet => {
                    let (up, dn) = d.decide(x, &c.st.s[1], tran, None);
                    c.st.s[0][st + S_L] = up;
                    c.st.s[0][st + S_C] = dn;
                    c.st.s[0][st + S_A] = d.v(x, 0);
                    c.st.s[0][st + S_B] = d.v(x, 1);
                    let vo = d.v(x, 6);
                    let (il, gl) = d.clamp(vo);
                    let gr = if d.rout.is_finite() && d.rout > 0.0 {
                        1.0 / d.rout
                    } else {
                        0.0
                    };
                    g7 = gl + gr;
                    let itot = d.iout * (up - dn) + il - gr * vo;
                    // Norton: current into pin 7 = g7*(v7 - vo) = itot at vo
                    v7 = if g7 > 0.0 { vo + itot / g7 } else { 0.0 };
                    if g7 == 0.0 {
                        iext7 = itot;
                    }
                    // oracle: at the operating point a used pin 6 sources Iout
                    if !tran && d.n[5] != com {
                        c.stamp_i(com, d.n[5], d.iout);
                    }
                }
                Kind::SampleHold => {
                    let vin = if d.used[1] {
                        d.v(x, 0) - d.v(x, 1)
                    } else {
                        d.v(x, 0)
                    };
                    let clk = d.used[2] && d.v(x, 2) > 0.5;
                    let clk_prev = c.st.s[1][st + S_A] > 0.5;
                    let track = d.used[3] && d.v(x, 3) > 0.5;
                    let held = c.st.s[1][st + S_L];
                    let (val, follows) = if !tran {
                        (if track { vin } else { 0.0 }, track)
                    } else if track || (clk && !clk_prev) {
                        (vin, true)
                    } else {
                        (held, false)
                    };
                    c.st.s[0][st + S_L] = val;
                    c.st.s[0][st + S_A] = if d.used[2] { d.v(x, 2) } else { 0.0 };
                    v7 = val;
                    g7 = 1.0;
                    if follows {
                        // V7int = V(1) - V(2): current g7*vint injected
                        d.dep7[0] = g7;
                        if d.used[1] {
                            d.dep7[1] = -g7;
                        }
                        d.dep7[4] = -d.dep7[0] - d.dep7[1];
                        iext7 =
                            (0..4).map(|k| d.dep7[k] * x[d.n[k]]).sum::<f64>() + d.dep7[4] * x[com];
                    }
                }
                Kind::Modulator => {
                    let fm = d.v(x, 0);
                    let am = if d.used[1] { d.v(x, 1) } else { 1.0 };
                    let f = |v: f64| d.space + (d.mark - d.space) * v;
                    let phase = match c.integ {
                        Some(ig) => {
                            let h = ig.h[0];
                            c.st.s[1][st + S_L]
                                + std::f64::consts::PI * h * (f(c.st.s[1][st + S_A]) + f(fm))
                        }
                        None => 0.0,
                    };
                    c.st.s[0][st + S_L] = phase;
                    c.st.s[0][st + S_A] = fm;
                    v7 = am * phase.sin();
                    v6 = am * phase.cos();
                    g7 = 1.0;
                    g6 = 1.0;
                }
                Kind::Varistor => {
                    let vc = (d.v(x, 0) - if d.used[1] { d.v(x, 1) } else { 0.0 }).abs();
                    let v = d.v(x, 6);
                    let gc = 1.0 / d.rclamp;
                    // current into pin 7 from the device = -I(7->8)
                    if v > vc {
                        iext7 = -(v - vc) * gc;
                        g7 = gc;
                    } else if v < -vc {
                        iext7 = -(v + vc) * gc;
                        g7 = gc;
                    }
                    // the clamp level follows V(1,2): linearize that too,
                    // otherwise Newton turns into a fixed-point iteration
                    // that can cycle when V(1,2) is itself set by the
                    // clamped current (LT1761 macromodel)
                    if g7 > 0.0 {
                        let vin = d.v(x, 0) - if d.used[1] { d.v(x, 1) } else { 0.0 };
                        let s = if vin >= 0.0 { 1.0 } else { -1.0 };
                        // current into pin 7 = g7*(±vc - vp7): d/dV(1) = ±g7*s
                        let dv = if v > vc { gc * s } else { -gc * s };
                        d.dep7[0] = dv;
                        if d.used[1] {
                            d.dep7[1] = -dv;
                        }
                        d.dep7[4] = -d.dep7[0] - d.dep7[1];
                        // Norton: I = -g7*(v - vlim) -> internal level vlim
                        v7 = v + iext7 / g7;
                        iext7 = 0.0;
                    }
                }
                Kind::Ota => {
                    let vin = d.v(x, 0) - d.v(x, 1);
                    // the multiplier input V(3,4) is used when pins 3 and 4
                    // are different nodes (oracle, sim2/adev_ota)
                    let mult_used = d.n[2] != d.n[3];
                    let mm = if mult_used {
                        d.v(x, 2) - d.v(x, 3)
                    } else {
                        1.0
                    };
                    let (i, di_dvin, di_dm) = ota_i(d, vin, mm);
                    iext7 = i;
                    d.dep7[0] = di_dvin;
                    d.dep7[1] = -di_dvin;
                    if mult_used {
                        d.dep7[2] = di_dm;
                        d.dep7[3] = -di_dm;
                    }
                    d.dep7[4] = -(d.dep7[0] + d.dep7[1] + d.dep7[2] + d.dep7[3]);
                    // clamps and Rout act on V(7,8)
                    let vo = d.v(x, 6);
                    let (mut il, mut gl) = d.clamp(vo);
                    if d.rout.is_finite() && d.rout > 0.0 {
                        gl += 1.0 / d.rout;
                        il -= vo / d.rout;
                    }
                    // linearized: I7 = iext7 + il; il = -gl*vo + (il + gl*vo)
                    g7 = gl;
                    v7 = if gl > 0.0 { (il + gl * vo) / gl } else { 0.0 };
                    // a used pin 6 draws a constant Iout into the device,
                    // returned through pin 8 (oracle)
                    if d.n[5] != com {
                        c.stamp_i(d.n[5], com, d.iout.abs());
                        d.i6 = d.iout.abs();
                    }
                }
                _ => {}
            }
            // stamp the dependent source part for pin 7 (OTA/S&H/PHASEDET)
            let dep_i0 =
                iext7 - (0..4).map(|k| d.dep7[k] * x[d.n[k]]).sum::<f64>() - d.dep7[4] * x[com];
            if matches!(
                d.kind,
                Kind::Ota | Kind::SampleHold | Kind::PhaseDet | Kind::Varistor
            ) && p7 != com
            {
                for k in 0..5 {
                    if d.dep7[k] != 0.0 {
                        // current into node p7 = dep7[k]*V(k): matrix gets -dep
                        c.add(d.hdep[1][k][0], -d.dep7[k]);
                        c.add(d.hdep[1][k][1], d.dep7[k]);
                    }
                }
                c.stamp_i(com, p7, dep_i0);
            }
            // slewed output stages: current into pin = isrc - g*vpin
            if let (Some(i7s), Some(i6s)) = (slew7, slew6) {
                if p7 != com {
                    if g7 > 0.0 {
                        c.stamp_g(&d.h7, g7);
                    }
                    c.stamp_i(com, p7, i7s);
                }
                if p6 != com {
                    if g6 > 0.0 {
                        c.stamp_g(&d.h6, g6);
                    }
                    c.stamp_i(com, p6, i6s);
                }
            } else if p7 != com && g7 > 0.0 {
                c.stamp_g(&d.h7, g7);
                if !(d.kind == Kind::SampleHold && d.dep7.iter().any(|v| *v != 0.0)) {
                    c.stamp_i(com, p7, g7 * v7);
                }
            }
            if slew6.is_none() && p6 != com && g6 > 0.0 && d.kind != Kind::SampleHold {
                c.stamp_g(&d.h6, g6);
                c.stamp_i(com, p6, g6 * v6);
            }
            (d.g7, d.g6) = gss.unwrap_or((g7, g6));
            // output capacitance
            if d.cout > 0.0 {
                for (pin, slot, h) in [(p6, S_Q6, d.h6), (p7, S_Q7, d.h7)] {
                    if pin == com {
                        continue;
                    }
                    let v = x[pin] - x[com];
                    c.st.s[0][st + slot] = d.cout * v;
                    let ag0 = c.integrate(st + slot);
                    if ag0 != 0.0 {
                        let geq = ag0 * d.cout;
                        let ieq = c.st.s[0][st + slot + 1] - geq * v;
                        c.stamp_g(&h, geq);
                        c.stamp_i(pin, com, ieq);
                    }
                }
            }
            // output currents (into the device) for the vectors
            let vp7 = x[p7] - x[com];
            let vp6 = x[p6] - x[com];
            d.i7 = if p7 != com {
                -(iext7 + g7 * (v7 - vp7))
            } else {
                0.0
            };
            if d.kind == Kind::SampleHold {
                d.i7 = if p7 != com { -(g7 * (v7 - vp7)) } else { 0.0 };
            }
            d.i6 = if p6 != com && g6 > 0.0 {
                -(g6 * (v6 - vp6))
            } else if d.kind == Kind::Ota && p6 != com {
                d.iout.abs()
            } else if d.kind == Kind::PhaseDet && p6 != com && !tran {
                -d.iout
            } else {
                0.0
            };
            if let (Some(i7s), Some(i6s)) = (slew7, slew6) {
                d.i7 = if p7 != com { -(i7s - g7 * vp7) } else { 0.0 };
                d.i6 = if p6 != com { -(i6s - g6 * vp6) } else { 0.0 };
            }
            if d.cout > 0.0 && c.is_tran() {
                if p7 != com {
                    d.i7 += c.st.s[0][st + S_Q7 + 1];
                }
                if p6 != com {
                    d.i6 += c.st.s[0][st + S_Q6 + 1];
                }
            }
        }
    }
    fn accept(&mut self, _x: &[f64], st: &States, time: f64) {
        self.restart_step = None;
        for d in &mut self.devs {
            for pin in 0..2 {
                if d.lag_pending[pin]
                    && let Some(tr) = &mut d.tr[pin]
                    && time > tr.0
                {
                    tr.0 += 0.5 * (time - tr.0);
                    d.lag_pending[pin] = false;
                }
            }
            if !d.kind.stateful() {
                continue;
            }
            let s = d.st;
            if d.kind == Kind::PhaseDet {
                let now = (st.s[1][s + S_L], st.s[1][s + S_C]);
                let before = (st.s[2][s + S_L], st.s[2][s + S_C]);
                if now != before {
                    self.event = true;
                }
                continue;
            }
            let now = d.pins_logic(st.s[1][s + S_L], st.s[1][s + S_C]);
            let before = d.pins_logic(st.s[2][s + S_L], st.s[2][s + S_C]);
            // pins with their own transition tracker: 7, and 6 for COUNTER
            // and timed devices (a flip-flop's /Q may start apart from Q)
            let flop6 = d.kind.digital() && d.kind != Kind::Counter && d.timed();
            let npins = if d.kind == Kind::Counter || flop6 {
                2
            } else {
                1
            };
            for pin in 0..npins {
                if d.last_l[pin].is_nan() {
                    d.last_l[pin] = b2f(before[pin]);
                }
                let was = if flop6 && pin == 1 {
                    d.last_l[1] > 0.5
                } else {
                    before[pin]
                };
                if now[pin] == was {
                    continue;
                }
                if !d.timed() {
                    self.event = true;
                } else {
                    let lv = |l: bool| if l { d.vhigh } else { d.vlow };
                    let to = lv(now[pin]);
                    // a slewed output's `from` is the target level it was
                    // heading for: a decision that reverts before the
                    // pending one took effect (after Td) keeps that target,
                    // so pulses shorter than Td are rejected (inertial
                    // delay, as without Trise; oracle:
                    // behavioral/adev_trise_inertial)
                    let ramp_from = d.level(pin, was, time, true);
                    let from = if d.slew.is_some() {
                        d.target(pin, was, time, true)
                    } else {
                        ramp_from
                    };
                    let dur = if to > from { d.trise } else { d.tfall };
                    // ramp over the full swing: scale by the remaining part
                    let swing = (d.vhigh - d.vlow).abs().max(1e-30);
                    let dur = dur * ((to - ramp_from).abs() / swing);
                    if now[pin] == before[pin] {
                        // no decision change: /Q leaves its operating-point
                        // level from the previous point on (oracle:
                        // Educational/Electrometer, /Q tracks a clock with
                        // the same rise time from t=0)
                        d.tr[pin] = Some((self.prev_time, from, to, dur));
                        d.lag_pending[pin] = false;
                        d.tbp[pin] = f64::NAN;
                    } else if d.td == 0.0 && dur > 0.0 {
                        // Without Td the ramp lags the accepted point by
                        // half of the step that follows it (dur/8 or the
                        // step limit: trapezoidal integration of the slew)
                        // and the integration restarts at 0.9 dur (oracle:
                        // timestep/adev_trise_edge, adev_glitch)
                        d.tr[pin] = Some((time, from, to, dur));
                        d.lag_pending[pin] = true;
                        if d.kind == Kind::Counter {
                            // no breakpoint and no step limit (oracle)
                            d.tbp[pin] = f64::INFINITY;
                        } else {
                            d.tbp[pin] = time + 0.9 * dur;
                            // the step after the decision: dur/8, at most
                            // the opposite transition time (oracle)
                            let other = if to > from { d.tfall } else { d.trise };
                            let first = (dur / 8.0).min(if other > 0.0 { other } else { dur });
                            let r = self.restart_step.map_or(first, |r| r.min(first));
                            self.restart_step = Some(r);
                        }
                    } else {
                        d.tr[pin] = Some((time + d.td, from, to, dur));
                        d.lag_pending[pin] = false;
                        d.tbp[pin] = f64::NAN;
                    }
                }
                d.last_l[pin] = b2f(now[pin]);
            }
        }
        self.prev_time = time;
    }
    // A decision change does not restart the integration with backward
    // Euler: LTspice keeps the trapezoidal rule, and its ringing, across it
    // (oracle: timestep/adev_clock_edge, 10 pF on a 1 ohm output)
    fn take_restart(&mut self) -> bool {
        std::mem::take(&mut self.event)
    }
    fn step_hint(&self, _t: f64) -> f64 {
        self.restart_step.unwrap_or(f64::INFINITY)
    }
    fn next_breakpoint(&self, t: f64) -> f64 {
        let mut b = f64::INFINITY;
        for d in &self.devs {
            for (pin, &(start, _, _, dur)) in
                d.tr.iter()
                    .enumerate()
                    .filter_map(|(k, t)| Some((k, t.as_ref()?)))
            {
                if d.soft_td(pin, dur) {
                    continue;
                }
                let pts = if !d.tbp[pin].is_nan() {
                    [d.tbp[pin], f64::INFINITY]
                } else {
                    [start, start + dur]
                };
                for x in pts {
                    if x > t * (1.0 + 1e-12) + 1e-21 {
                        b = b.min(x);
                    }
                }
            }
        }
        b
    }
    fn next_landing(&self, t: f64) -> f64 {
        let mut b = f64::INFINITY;
        for d in &self.devs {
            for (pin, &(start, _, _, dur)) in
                d.tr.iter()
                    .enumerate()
                    .filter_map(|(k, t)| Some((k, t.as_ref()?)))
            {
                if d.soft_td(pin, dur) && start > t * (1.0 + 1e-12) + 1e-21 {
                    b = b.min(start);
                }
            }
        }
        b
    }
    fn time_hints(&self) -> (f64, f64) {
        let mut m = f64::INFINITY;
        for d in &self.devs {
            if d.kind == Kind::Modulator {
                let fmax = d.mark.abs().max(d.space.abs()).max(1.0);
                m = m.min(1.0 / (fmax * 50.0));
            }
        }
        (f64::INFINITY, m)
    }
    fn trunc(&self, c: &TruncCtx, _x: &[f64], _xp: &[f64]) -> f64 {
        // Logic thresholds are not located: a decision changes at the
        // accepted point after the crossing and restarts the step at 16x
        // (see `take_restart`), like a current-controlled switch (oracle:
        // timestep/adev_clock_edge, behavioral/adev_srflop_schmitt grids).
        // Devices with Trise/Tfall do bound the crossing: a trial step in
        // which their output decision changes is rejected and retried with
        // about h/6 while it is longer than about half the transition time
        // (oracle: timestep/adev_trise_edge, adev_toggle_neg).
        let h = c.integ.h[0];
        let mut dt = f64::INFINITY;
        for d in &self.devs {
            // the internal capacitance of a slewed output does not bound the
            // step (oracle: the step after a decision runs to the next
            // source corner)
            if d.slew.is_some() {
                // but it is a reactive element: the integration goes on
                // with the trapezoidal rule (the ramp lags by half a step)
                dt = dt.min(1e300);
            } else if d.cout > 0.0 {
                // Cout (and Tau) bound the step, except the step in which
                // the output decision changes: LTspice steps 10 ns over a
                // gate's input edge and switches a Cout=1n Rout=200 and a
                // Tau=300n output inside that step (oracle:
                // coverage/elements/a_gate_timing, V(o_cout) = 1/41 at the
                // first point, the trapezoidal value), then steps 10 ns,
                // 11 ns, 11.4 ns
                let (s0, s1) = (&c.st.s[0][d.st..], &c.st.s[1][d.st..]);
                let changed = d.kind.digital()
                    && d.pins_logic(s0[S_L], s0[S_C]) != d.pins_logic(s1[S_L], s1[S_C]);
                if changed {
                    dt = dt.min(1e300);
                } else {
                    dt = dt.min(c.charge_step(d.st + S_Q6));
                    dt = dt.min(c.charge_step(d.st + S_Q7));
                }
            }
            // a COUNTER's transitions do not bound the step (oracle: a
            // Trise=2u counter is stepped over at hmax 1.95 us)
            if !d.kind.stateful() || matches!(d.kind, Kind::PhaseDet | Kind::Counter) || !d.timed()
            {
                continue;
            }
            let s0 = &c.st.s[0][d.st..];
            let s1 = &c.st.s[1][d.st..];
            let now = d.pins_logic(s0[S_L], s0[S_C]);
            let before = d.pins_logic(s1[S_L], s1[S_C]);
            let npins = if d.kind == Kind::Counter { 2 } else { 1 };
            for pin in 0..npins {
                if now[pin] == before[pin] {
                    continue;
                }
                let (dur, other) = if now[pin] {
                    (d.trise, d.tfall)
                } else {
                    (d.tfall, d.trise)
                };
                if dur <= 0.0 || h <= c.hmin {
                    continue;
                }
                // fitted on the oracle grids (Trise/Tfall 10n..1m, equal and
                // unequal): steps up to 0.458 dur were accepted, from 0.472
                // dur rejected; the retry factor 1/6 shifts by a tenth of
                // the relative difference of the two times
                let sum = dur + other.max(0.0);
                if h > 0.465 * dur {
                    c.reject.set(true);
                    let k = (1.0 + 0.1 * (2.0 * dur - sum) / sum) / 6.0;
                    dt = dt.min((h * k).max(c.hmin));
                }
            }
        }
        dt
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            let com = d.com();
            let (p6, p7) = (d.n[5], d.n[6]);
            if p7 != com && d.g7 > 0.0 {
                c.stamp_g(&d.h7, d.g7);
            }
            if p6 != com && d.g6 > 0.0 && d.kind != Kind::SampleHold {
                c.stamp_g(&d.h6, d.g6);
            }
            if p7 != com && (d.kind == Kind::Ota || d.kind == Kind::SampleHold) {
                for k in 0..5 {
                    if d.dep7[k] != 0.0 {
                        c.add_re(d.hdep[1][k][0], -d.dep7[k]);
                        c.add_re(d.hdep[1][k][1], d.dep7[k]);
                    }
                }
            }
            if d.cout > 0.0 {
                if p7 != com {
                    c.stamp_c(&d.h7, d.cout);
                }
                if p6 != com {
                    c.stamp_c(&d.h6, d.cout);
                }
            }
        }
    }
    fn noise(&self, c: &NoiseCtx, out: &mut Vec<NoiseSrc>) {
        for d in &self.devs {
            if d.kind != Kind::Ota || !(d.en.given() || d.inn.given() || d.incm.given()) {
                continue;
            }
            let f = c.freq;
            let corner = |k: f64| {
                if k > 0.0 && f > 0.0 { 1.0 + k / f } else { 1.0 }
            };
            let com = d.com();
            // input voltage noise: an output current gm*en
            let en = d.en.at(f, c.x);
            let gm = d.dep7[0];
            out.push(NoiseSrc {
                dev: d.name.clone(),
                part: "en",
                port: NoisePort::Current(com, d.n[6]),
                psd: gm * gm * en * en * corner(d.enk),
            });
            let inn = d.inn.at(f, c.x);
            out.push(NoiseSrc {
                dev: d.name.clone(),
                part: "in",
                port: NoisePort::Current(d.n[0], d.n[1]),
                psd: inn * inn * corner(d.ink),
            });
            let icm = d.incm.at(f, c.x);
            out.push(NoiseSrc {
                dev: d.name.clone(),
                part: "icm",
                port: NoisePort::CurrentPair(com, d.n[0], com, d.n[1]),
                psd: icm * icm * corner(d.incmk),
            });
        }
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            for p in [1, 2, 6, 7, 8] {
                out.push(OutVar {
                    name: format!("I{p}({})", dev_display(&d.name)),
                    kind: VarKind::DeviceCurrent,
                });
            }
        }
    }
    fn eval_outputs(&self, _x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            out.extend([0.0, 0.0, d.i6, d.i7, -(d.i6 + d.i7)]);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            let com = d.com();
            let jw = Complex64::new(0.0, omega * d.cout);
            let i7 = if d.n[6] != com {
                let mut i = (x[d.n[6]] - x[com]) * (d.g7 + jw);
                for k in 0..4 {
                    i -= x[d.n[k]] * d.dep7[k];
                }
                i - x[com] * d.dep7[4]
            } else {
                Complex64::new(0.0, 0.0)
            };
            let i6 = if d.n[5] != com {
                (x[d.n[5]] - x[com]) * (d.g6 + jw)
            } else {
                Complex64::new(0.0, 0.0)
            };
            let z = Complex64::new(0.0, 0.0);
            out.extend([z, z, i6, i7, -(i6 + i7)]);
        }
    }
}

fn b2f(b: bool) -> f64 {
    if b { 1.0 } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(params: &[(&str, f64)], flags: &[&str]) -> ADev {
        let mut e = Element {
            name: "A1".into(),
            kind: tspice_netlist::circuit::ElementKind::Special,
            nodes: vec![1, 2, 0, 0, 0, 0, 3, 0],
            model: Some("OTA".into()),
            params: Default::default(),
            exprs: Default::default(),
            flags: Vec::new(),
            source: None,
            ac: None,
            control: None,
            extra: Vec::new(),
        };
        for (k, v) in params {
            e.params.insert((*k).into(), *v);
        }
        e.flags = flags.iter().map(|s| s.to_string()).collect();
        let mut g = ADevGroup::default();
        g.add(&e).unwrap();
        g.devs.remove(0)
    }

    #[test]
    fn ota_current_shapes_match_oracle() {
        // isource=2m isink=-1m, g=10m: I(vin=-0.1) = 0.5m + 1.5m*tanh(1m/1.5m)
        let d = dev(&[("g", 10e-3), ("isource", 2e-3), ("isink", -1e-3)], &[]);
        let (i, _, _) = ota_i(&d, -0.1, 1.0);
        assert!((i - 1.3741744180204908e-3).abs() < 1e-12, "{i}");
        let (i0, _, _) = ota_i(&d, 0.0, 1.0);
        assert!((i0 - 0.5e-3).abs() < 1e-15);
        // asym: each side saturates at its own limit
        let d = dev(
            &[("g", 10e-3), ("isource", 2e-3), ("isink", -1e-3)],
            &["asym"],
        );
        assert!((ota_i(&d, -0.1, 1.0).0 - 9.24234314519095e-4).abs() < 1e-12);
        assert!((ota_i(&d, 0.1, 1.0).0 + 7.615941559550035e-4).abs() < 1e-12);
        // isrc is an alias of iout
        let d = dev(&[("g", 10e-3), ("isrc", 3e-3)], &[]);
        assert!((ota_i(&d, -0.1, 1.0).0 - 9.645382125939381e-4).abs() < 1e-12);
    }

    #[test]
    fn epsilon_clamp_is_quadratic() {
        let d = dev(
            &[
                ("vhigh", 1.0),
                ("vlow", -1.0),
                ("epsilon", 0.2),
                ("rclamp", 10.0),
            ],
            &[],
        );
        // oracle: 1m into 10k || clamp settles at 1.0598003331596715
        let v = 1.0598003331596715;
        let (i, _) = d.clamp(v);
        assert!((1e-3 - v / 1e4 + i).abs() < 1e-9, "{i}");
    }

    #[test]
    fn inv_is_not_a_special_function() {
        // oracle: `A3 in 0 0 0 0 0 o3 0 INV` stops LTspice with "Expected
        // valid special function name here."
        let e = Element {
            name: "A3".into(),
            kind: tspice_netlist::circuit::ElementKind::Special,
            nodes: vec![1, 0, 0, 0, 0, 0, 2, 0],
            model: Some("INV".into()),
            params: Default::default(),
            exprs: Default::default(),
            flags: Vec::new(),
            source: None,
            ac: None,
            control: None,
            extra: Vec::new(),
        };
        let err = ADevGroup::default().add(&e).unwrap_err();
        assert!(matches!(err, SimError::Setup(_)), "{err:?}");
    }
}
