//! Mixed-signal simulation: an event-driven 4-state digital kernel coupled
//! to the analog engine through one [`DeviceGroup`] (TurboSpice extension;
//! design in docs/ideas/MIXED-SIGNAL.md, netlist syntax and semantics in
//! docs/spec/digital.md).
//!
//! The coupling, per analog time step from `t0` to `t1`:
//!
//! * **D->A bridges** (`d2a`, `dac`) are Thevenin sources: a level behind
//!   `rout` (or `rz` when the input is Z), stamped as a Norton pair in
//!   [`load`](DeviceGroup::load). The level is a known piecewise-linear
//!   function of time (ramps of `trise`/`tfall`), so no digital evaluation
//!   happens inside Newton.
//! * **A->D bridges** (`a2d`, unclocked `adc`) watch node voltages. In
//!   [`trunc`](DeviceGroup::trunc) a candidate step over which a threshold
//!   is crossed is rejected unless the (linearly interpolated) crossing lies
//!   within `ttol` of the step's end; the retry aims just past the
//!   crossing. On [`accept`](DeviceGroup::accept) the event is posted at the
//!   interpolated crossing time, not at the accepted point.
//! * The kernel runs only at accepted points, through every event up to
//!   `t1`, so it never sees a rejected trial point and never rolls back.
//! * **Lookahead**: after each accepted point, a copy of the kernel runs
//!   ahead until the first instant at which a net read by a D->A bridge
//!   changes or a clocked ADC samples (assuming no new A->D event). That
//!   instant is the next analog breakpoint, so digital edges reach the
//!   analog side at their exact times however the delays are chained. A new
//!   A->D event invalidates the lookahead.
//! * **Operating point**: the logic settles with delays collapsed and the
//!   bridges reading the converged analog solution; while that changes a
//!   D->A level, the analog operating point is solved again
//!   ([`op_settle`](DeviceGroup::op_settle)). Each round restarts from the
//!   pristine initial state, so edges seen between rounds cannot leave
//!   state behind.

#[cfg(feature = "blocks")]
pub mod block;
pub mod kernel;
pub mod prims;

use std::collections::{BTreeMap, HashMap};

use tspice_netlist::circuit::{DigitalInst, DigitalNetlist, DigitalPin};
use tspice_wave::dataset::{DigitalTrace, Logic, LogicWord, VarKind};

use crate::SimError;
use crate::ctx::{LoadCtx, MatrixAlloc, OutVar, States, TruncCtx};
use crate::devices::DeviceGroup;
use kernel::{DrvId, Kernel, NetId, ProcDef, RunEnd, RunIo, Topo};
use prims::{CmpOp, FfKind, GateOp, Opt, Prim, Quant, bit};

/// Rounds of analog operating point / logic settling before giving up.
pub const OP_ROUNDS: usize = 20;

/// Events a lookahead may process before it stops (and asks for a
/// breakpoint at the time it reached).
const LOOKAHEAD_EVENTS: u64 = 50_000;

#[derive(Debug, Clone, Copy)]
enum RxKind {
    /// Bit receiver with hysteresis (`vil` < `vih`); `xband`: the band in
    /// between reads as X instead of holding the last value.
    Bit {
        vil: f64,
        vih: f64,
        xband: bool,
    },
    Adc(Quant),
}

/// Code of a bit receiver for X.
const CX: i64 = 2;

/// A->D bridge.
#[derive(Debug, Clone)]
struct Receiver {
    node: usize,
    /// Drivers, least significant bit first.
    drvs: Vec<DrvId>,
    kind: RxKind,
    /// Crossing location tolerance (NaN: the transient default).
    ttol: f64,
    code: i64,
    v_last: f64,
}

impl Receiver {
    /// Code for a voltage with no history (operating point).
    fn init_code(&self, v: f64) -> i64 {
        match self.kind {
            RxKind::Bit { vil, vih, xband } => {
                if v >= vih {
                    1
                } else if v <= vil {
                    0
                } else if xband {
                    CX
                } else {
                    i64::from(v > 0.5 * (vil + vih))
                }
            }
            RxKind::Adc(q) => q.code(v),
        }
    }

    /// The first threshold crossed going from `v0` to `v1` with the input
    /// at `code`: (threshold, new code).
    fn next_cross(&self, code: i64, v0: f64, v1: f64) -> Option<(f64, i64)> {
        let up = v1 > v0;
        match self.kind {
            RxKind::Bit { vil, vih, xband } => match (code, xband) {
                (0, false) if v1 >= vih => Some((vih, 1)),
                // with no hysteresis (vil == vih) the way down is strict,
                // else a node sitting on the threshold would toggle forever
                (1, false) if v1 < vil || (v1 == vil && vil < vih) => Some((vil, 0)),
                (0, true) if v1 > vil => Some((vil, CX)),
                (1, true) if v1 < vih => Some((vih, CX)),
                (CX, _) if v1 >= vih && (up || !xband) => Some((vih, 1)),
                (CX, _) if v1 <= vil && (!up || !xband) => Some((vil, 0)),
                _ => None,
            },
            RxKind::Adc(q) => {
                if code < q.max() && v1 >= q.up_edge(code) {
                    Some((q.up_edge(code), code + 1))
                } else if code > q.min() && v1 < q.up_edge(code - 1) {
                    Some((q.up_edge(code - 1), code - 1))
                } else {
                    None
                }
            }
        }
    }

    fn bits(&self, code: i64) -> Vec<Logic> {
        match self.kind {
            RxKind::Bit { .. } => vec![match code {
                0 => Logic::Zero,
                1 => Logic::One,
                _ => Logic::X,
            }],
            RxKind::Adc(q) => q.bits_of(code).collect(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum TxKind {
    Bit { vol: f64, voh: f64 },
    Dac(Quant),
}

/// D->A bridge output: level ramp and conductance step.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Seg {
    ta: f64,
    va: f64,
    tb: f64,
    vb: f64,
    tg: f64,
    g0: f64,
    g1: f64,
}

impl Seg {
    fn level(&self, t: f64) -> f64 {
        if t <= self.ta {
            self.va
        } else if t >= self.tb {
            self.vb
        } else {
            self.va + (self.vb - self.va) * (t - self.ta) / (self.tb - self.ta)
        }
    }
    fn g(&self, t: f64) -> f64 {
        if t <= self.tg { self.g0 } else { self.g1 }
    }
}

#[derive(Debug, Clone)]
struct Transmitter {
    node: usize,
    /// Input nets, least significant bit first.
    nets: Vec<NetId>,
    kind: TxKind,
    g_on: f64,
    g_z: f64,
    trise: f64,
    tfall: f64,
    seg: Seg,
    h: usize,
}

impl Transmitter {
    /// Target (level, conductance) for the input values.
    fn target(&self, vals: &[Logic], hold: f64) -> (f64, f64) {
        match self.kind {
            TxKind::Bit { vol, voh } => match vals[0] {
                Logic::Zero => (vol, self.g_on),
                Logic::One => (voh, self.g_on),
                Logic::X => (0.5 * (vol + voh), self.g_on),
                Logic::Z => (hold, self.g_z),
            },
            TxKind::Dac(q) => match prims::word(vals) {
                Some(u) => {
                    let c = if q.signed && q.bits < 64 && (u >> (q.bits - 1)) & 1 == 1 {
                        u as i64 - (1i64 << q.bits)
                    } else {
                        u as i64
                    };
                    (q.voffset + c as f64 * q.vlsb, self.g_on)
                }
                None => (
                    q.voffset + 0.5 * (q.min() + q.max()) as f64 * q.vlsb,
                    self.g_on,
                ),
            },
        }
    }

    /// Start moving to `(v, g)` at `t`.
    fn start(&mut self, t: f64, v: f64, g: f64) {
        let from = self.seg.level(t);
        let tr = if v > from { self.trise } else { self.tfall };
        let g_now = self.seg.g(t);
        self.seg = Seg {
            ta: t,
            va: from,
            tb: t + tr.max(0.0),
            vb: v,
            tg: t,
            g0: g_now,
            g1: g,
        };
    }

    fn set_dc(&mut self, v: f64, g: f64) {
        self.seg = Seg {
            ta: 0.0,
            va: v,
            tb: 0.0,
            vb: v,
            tg: 0.0,
            g0: g,
            g1: g,
        };
    }
}

/// A `D(...)` output vector.
#[derive(Debug, Clone)]
enum OutSig {
    Bit(NetId),
    /// Bus: bit nets least significant first.
    Bus(Vec<NetId>),
}

/// Every `.digital` instance of the circuit, as one device group.
pub struct DigitalGroup {
    topo: Topo,
    k: Kernel,
    pristine: Kernel,
    rx: Vec<Receiver>,
    tx: Vec<Transmitter>,
    /// Per net: read by a D->A bridge.
    feeds_analog: Vec<bool>,
    /// Per process: its outputs can reach a D->A bridge, or it samples
    /// an analog node (the processes the lookahead evaluates).
    reaches_analog: Vec<bool>,
    /// Per net: the transmitters reading it.
    net_tx: Vec<Vec<usize>>,
    /// Analog nodes read by clocked ADCs and their last accepted voltages.
    sampled: Vec<(usize, f64)>,
    t_last: f64,
    /// Next instant the analog side must stop at (lookahead).
    spec: f64,
    spec_valid: bool,
    hist: Vec<Vec<(f64, Logic)>>,
    hist_started: bool,
    /// Receiver codes and voltages at the last converged `.dc` sweep point:
    /// the next point starts from them (hysteresis along the sweep).
    dc_prev: Option<Vec<(i64, f64)>>,
    /// Net values just before the last accepted time (its left limit): what
    /// the `D(...)` vectors report, so that an edge landed on a time point
    /// shows between that point and the next, as the D->A drive does.
    left: Vec<Logic>,
    event: bool,
    restart: bool,
    warnings: Vec<String>,
    outs: Vec<(String, OutSig)>,
    ttol_default: f64,
    n_insts: usize,
}

/// The processes whose outputs reach a net in `feeds` through any chain of
/// processes, plus the processes that sample an analog node.
fn analog_cone(topo: &Topo, feeds: &[bool]) -> Vec<bool> {
    let mut net_on = feeds.to_vec();
    let mut on = vec![false; topo.procs.len()];
    // processes driving each net
    let mut drives: Vec<Vec<usize>> = vec![Vec::new(); net_on.len()];
    for (p, def) in topo.procs.iter().enumerate() {
        for &d in &def.outs {
            drives[topo.drv_net[d as usize] as usize].push(p);
        }
    }
    let mut work: Vec<usize> = Vec::new();
    for (p, def) in topo.procs.iter().enumerate() {
        if def.node.is_some()
            || def
                .outs
                .iter()
                .any(|&d| net_on[topo.drv_net[d as usize] as usize])
        {
            on[p] = true;
            work.push(p);
        }
    }
    while let Some(p) = work.pop() {
        for &n in &topo.procs[p].ins {
            let n = n as usize;
            if net_on[n] {
                continue;
            }
            net_on[n] = true;
            for &q in &drives[n] {
                if !on[q] {
                    on[q] = true;
                    work.push(q);
                }
            }
        }
    }
    on
}

fn setup(name: &str, msg: impl std::fmt::Display) -> SimError {
    SimError::Setup(format!("{name}: {msg}"))
}

/// Parameter lookup: instance, then its `.model`, then `default`.
struct Params<'a> {
    inst: &'a DigitalInst,
    model: Option<&'a tspice_netlist::circuit::DigitalModel>,
}

impl Params<'_> {
    fn get(&self, k: &str) -> Option<f64> {
        self.inst
            .params
            .get(k)
            .or_else(|| self.model.and_then(|m| m.params.get(k)))
            .copied()
    }
    fn f(&self, k: &str, d: f64) -> f64 {
        self.get(k).unwrap_or(d)
    }
    fn delays(&self) -> (f64, f64) {
        let tpd = self.f("tpd", 0.0);
        (self.f("tplh", tpd).max(0.0), self.f("tphl", tpd).max(0.0))
    }
}

fn ic_logic(p: &Params, name: &str) -> Result<Logic, SimError> {
    if let Some(t) = p.inst.text.get("ic") {
        return match t.as_str() {
            "x" => Ok(Logic::X),
            "z" => Ok(Logic::Z),
            _ => Err(setup(name, format!("bad ic `{t}`"))),
        };
    }
    Ok(bit(p.f("ic", 0.0) != 0.0))
}

/// `data=1,2,0x1f,0b101` (also space separated; `;` starts a comment in
/// the netlist, so it is no separator).
fn parse_data(name: &str, s: &str) -> Result<Vec<u64>, SimError> {
    s.split([',', ' '])
        .filter(|t| !t.is_empty())
        .map(|t| {
            let t = t.trim();
            let r = if let Some(h) = t.strip_prefix("0x") {
                u64::from_str_radix(h, 16)
            } else if let Some(b) = t.strip_prefix("0b") {
                u64::from_str_radix(b, 2)
            } else {
                t.parse::<u64>()
            };
            r.map_err(|_| setup(name, format!("bad data word `{t}`")))
        })
        .collect()
}

/// Digital nets that some primitive reads but nothing drives: they float
/// (Z), so the inputs on them read X. Nothing ties an unconnected logic
/// input, so this is the only sign of one.
fn undriven_warning(topo: &Topo) -> Option<String> {
    let mut read = vec![false; topo.net_names.len()];
    for p in &topo.procs {
        for &n in &p.ins {
            read[n as usize] = true;
        }
    }
    let names: Vec<&str> = (0..topo.net_names.len())
        .filter(|&n| read[n] && topo.net_drivers[n].is_empty())
        .map(|n| topo.net_names[n].as_str())
        .collect();
    if names.is_empty() {
        return None;
    }
    const SHOWN: usize = 12;
    let mut list = names[..names.len().min(SHOWN)].join(", ");
    if names.len() > SHOWN {
        list.push_str(&format!(" and {} more", names.len() - SHOWN));
    }
    Some(format!(
        "Digital net(s) {list} have no driver: they float (Z), so the logic inputs on them read X."
    ))
}

impl DigitalGroup {
    pub fn new(d: &DigitalNetlist) -> Result<Self, SimError> {
        let mut topo = Topo::default();
        let mut ids: HashMap<String, NetId> = HashMap::new();
        let mut procs: Vec<Prim> = Vec::new();
        let mut rx: Vec<Receiver> = Vec::new();
        let mut tx: Vec<Transmitter> = Vec::new();
        let mut sampled: Vec<(usize, f64)> = Vec::new();
        let default_model = d.models.get("default");
        for inst in &d.insts {
            let name = inst.name.as_str();
            let model = match inst.text.get("model") {
                Some(m) => Some(
                    d.models
                        .get(&m.to_ascii_lowercase())
                        .ok_or_else(|| setup(name, format!("unknown logic model `{m}`")))?,
                ),
                None => default_model,
            };
            let p = Params { inst, model };
            // pins
            let mut bus = |i: usize| -> Result<Vec<NetId>, SimError> {
                match inst.pins.get(i) {
                    Some(DigitalPin::Net(n)) => {
                        Ok(n.iter().rev().map(|s| topo.net(s, &mut ids)).collect())
                    }
                    Some(DigitalPin::Node(_)) => Err(setup(name, "expected a digital net")),
                    None => Err(setup(name, format!("missing pin {}", i + 1))),
                }
            };
            let node = |i: usize| -> Result<usize, SimError> {
                match inst.pins.get(i) {
                    Some(DigitalPin::Node(n)) => Ok(*n as usize),
                    _ => Err(setup(name, "expected an analog node")),
                }
            };
            let np = inst.pins.len();
            let need = |lo: usize, hi: usize| -> Result<(), SimError> {
                if np < lo || np > hi {
                    Err(setup(
                        name,
                        format!(
                            "`{}` takes {} pins, got {np}",
                            inst.kind,
                            if lo == hi {
                                lo.to_string()
                            } else {
                                format!("{lo} to {hi}")
                            }
                        ),
                    ))
                } else {
                    Ok(())
                }
            };
            let (tplh, tphl) = p.delays();
            let vol = p.f("vol", 0.0);
            let voh = p.f("voh", 1.0);
            let quant = |bits: usize| -> Result<Quant, SimError> {
                if bits == 0 || bits > 63 {
                    return Err(setup(name, "an ADC/DAC needs 1 to 63 bits"));
                }
                let q = Quant {
                    bits: bits as u32,
                    vlsb: p.f("vlsb", (voh - vol) / (1u64 << bits) as f64),
                    voffset: p.f("voffset", vol),
                    signed: p.f("signed", 0.0) != 0.0,
                };
                if q.vlsb <= 0.0 || !q.vlsb.is_finite() {
                    return Err(setup(name, "vlsb must be positive"));
                }
                Ok(q)
            };
            // a process: inputs, outputs, primitive
            let mut add_proc = |topo: &mut Topo,
                                ins: Vec<NetId>,
                                outs: Vec<NetId>,
                                prim: Prim,
                                node: Option<usize>| {
                let id = topo.procs.len() as u32;
                for &n in &ins {
                    if !topo.net_fanout[n as usize].contains(&id) {
                        topo.net_fanout[n as usize].push(id);
                    }
                }
                let outs = outs.into_iter().map(|n| topo.driver(n)).collect();
                topo.procs.push(ProcDef {
                    name: name.to_string(),
                    ins,
                    outs,
                    tplh,
                    tphl,
                    node,
                });
                procs.push(prim);
            };
            let one = |v: Vec<NetId>, what: &str| -> Result<NetId, SimError> {
                if v.len() == 1 {
                    Ok(v[0])
                } else {
                    Err(setup(name, format!("{what} must be a single bit")))
                }
            };
            let kind = inst.kind.as_str();
            let gate_op = match kind {
                "buf" => Some(GateOp::Buf),
                "inv" | "not" => Some(GateOp::Inv),
                "and" => Some(GateOp::And),
                "nand" => Some(GateOp::Nand),
                "or" => Some(GateOp::Or),
                "nor" => Some(GateOp::Nor),
                "xor" => Some(GateOp::Xor),
                "xnor" => Some(GateOp::Xnor),
                _ => None,
            };
            if let Some(op) = gate_op {
                if matches!(op, GateOp::Buf | GateOp::Inv) {
                    need(2, 2)?;
                } else {
                    need(2, usize::MAX)?;
                }
                let y = one(bus(0)?, "the output")?;
                let mut ins = Vec::new();
                for i in 1..np {
                    ins.extend(bus(i)?);
                }
                if matches!(op, GateOp::Buf | GateOp::Inv) && ins.len() != 1 {
                    return Err(setup(name, "a buffer has one input bit"));
                }
                add_proc(&mut topo, ins, vec![y], Prim::Gate(op), None);
                continue;
            }
            match kind {
                "tbuf" => {
                    need(3, 3)?;
                    let y = one(bus(0)?, "y")?;
                    let a = one(bus(1)?, "a")?;
                    let en = one(bus(2)?, "en")?;
                    add_proc(&mut topo, vec![a, en], vec![y], Prim::Tbuf, None);
                }
                "mux" => {
                    need(3, usize::MAX)?;
                    let y = bus(0)?;
                    let sel = bus(1)?;
                    let nsel = sel.len();
                    if nsel > 12 || np - 2 != 1 << nsel {
                        return Err(setup(
                            name,
                            format!("a {nsel}-bit select needs {} data inputs", 1 << nsel),
                        ));
                    }
                    let mut ins = sel;
                    for i in 2..np {
                        let dw = bus(i)?;
                        if dw.len() != y.len() {
                            return Err(setup(name, "data inputs must be as wide as y"));
                        }
                        ins.extend(dw);
                    }
                    let w = y.len();
                    add_proc(&mut topo, ins, y, Prim::Mux { w, nsel }, None);
                }
                "dff" | "tff" | "jkff" | "dlatch" | "latch" => {
                    let ndata = if kind == "jkff" { 2 } else { 1 };
                    let base = 2 + ndata + 1;
                    need(base, base + 2)?;
                    let q = one(bus(0)?, "q")?;
                    let qb = one(bus(1)?, "qb")?;
                    let mut ins = Vec::new();
                    for i in 2..np {
                        ins.push(one(bus(i)?, "an input")?);
                    }
                    let opt = Opt {
                        rst: np > base,
                        set: np > base + 1,
                    };
                    let ic = ic_logic(&p, name)?;
                    let prim = if kind == "dlatch" || kind == "latch" {
                        Prim::Latch { opt, q: ic, ic }
                    } else {
                        Prim::Ff {
                            kind: match kind {
                                "dff" => FfKind::D,
                                "tff" => FfKind::T,
                                _ => FfKind::Jk,
                            },
                            opt,
                            q: ic,
                            ic,
                            prev_clk: Logic::X,
                        }
                    };
                    add_proc(&mut topo, ins, vec![q, qb], prim, None);
                }
                "counter" => {
                    need(2, 5)?;
                    let q = bus(0)?;
                    let w = q.len();
                    if w > 63 {
                        return Err(setup(name, "at most 63 bits"));
                    }
                    let mut ins = Vec::new();
                    for i in 1..np {
                        ins.push(one(bus(i)?, "an input")?);
                    }
                    let full = 1u64 << w;
                    let modulus = p.f("modulus", full as f64);
                    if modulus < 1.0 || modulus > full as f64 || modulus.fract() != 0.0 {
                        return Err(setup(
                            name,
                            format!("modulus must be an integer in 1..{full}"),
                        ));
                    }
                    let ic = match p.inst.text.get("ic").map(String::as_str) {
                        Some("x") => None,
                        _ => {
                            let ic = p.f("ic", 0.0);
                            if ic < 0.0 || ic >= modulus || ic.fract() != 0.0 {
                                return Err(setup(
                                    name,
                                    format!("ic must be an integer in 0..{}", modulus - 1.0),
                                ));
                            }
                            Some(ic as u64)
                        }
                    };
                    let prim = Prim::Counter {
                        w,
                        modulus: modulus as u64,
                        count: ic,
                        ic,
                        prev_clk: Logic::X,
                        has_rst: np > 2,
                        has_en: np > 3,
                        has_up: np > 4,
                    };
                    add_proc(&mut topo, ins, q, prim, None);
                }
                "shift" => {
                    need(3, 4)?;
                    let q = bus(0)?;
                    let w = q.len();
                    let clk = one(bus(1)?, "clk")?;
                    let dd = one(bus(2)?, "d")?;
                    let mut ins = vec![clk, dd];
                    if np > 3 {
                        ins.push(one(bus(3)?, "rst")?);
                    }
                    let icv = p.f("ic", 0.0).max(0.0) as u64;
                    let ic: Vec<Logic> =
                        (0..w).map(|i| bit(i < 64 && (icv >> i) & 1 == 1)).collect();
                    let prim = Prim::Shift {
                        bits: ic.clone(),
                        ic,
                        prev_clk: Logic::X,
                        has_rst: np > 3,
                    };
                    add_proc(&mut topo, ins, q, prim, None);
                }
                "cmp" => {
                    need(3, 3)?;
                    let y = one(bus(0)?, "y")?;
                    let a = bus(1)?;
                    let b = bus(2)?;
                    let op = match p.inst.text.get("op").map(String::as_str).unwrap_or("lt") {
                        "lt" | "<" => CmpOp::Lt,
                        "le" | "<=" => CmpOp::Le,
                        "eq" | "==" => CmpOp::Eq,
                        "ne" | "!=" => CmpOp::Ne,
                        "gt" | ">" => CmpOp::Gt,
                        "ge" | ">=" => CmpOp::Ge,
                        o => return Err(setup(name, format!("unknown op `{o}`"))),
                    };
                    let wa = a.len();
                    let mut ins = a;
                    ins.extend(b);
                    add_proc(&mut topo, ins, vec![y], Prim::Cmp { op, wa }, None);
                }
                "const" => {
                    need(1, 1)?;
                    let y = bus(0)?;
                    let vals: Vec<Logic> = match p.inst.text.get("value").map(String::as_str) {
                        Some("x") => vec![Logic::X; y.len()],
                        Some("z") => vec![Logic::Z; y.len()],
                        Some(o) => return Err(setup(name, format!("bad value `{o}`"))),
                        None => {
                            let v = p.f("value", 0.0) as i64 as u64;
                            (0..y.len())
                                .map(|i| bit(i < 64 && (v >> i) & 1 == 1))
                                .collect()
                        }
                    };
                    add_proc(&mut topo, Vec::new(), y, Prim::Const(vals), None);
                }
                "ram" | "rom" => {
                    let is_ram = kind == "ram";
                    need(if is_ram { 5 } else { 2 }, if is_ram { 5 } else { 2 })?;
                    let dout = bus(0)?;
                    let addr = bus(1)?;
                    let (aw, w) = (addr.len(), dout.len());
                    if aw > 16 || w > 63 {
                        return Err(setup(name, "at most 16 address bits and 63 data bits"));
                    }
                    let data = match p.inst.text.get("data") {
                        Some(s) => parse_data(name, s)?,
                        None => p.get("data").map(|v| vec![v as u64]).unwrap_or_default(),
                    };
                    let mask = if w >= 64 { u64::MAX } else { (1u64 << w) - 1 };
                    let n = 1usize << aw;
                    let fill = p.f("ic", 0.0) as u64 & mask;
                    let words: Vec<u64> = (0..n)
                        .map(|i| data.get(i).map_or(fill, |v| v & mask))
                        .collect();
                    if is_ram {
                        let din = bus(2)?;
                        if din.len() != w {
                            return Err(setup(name, "din must be as wide as dout"));
                        }
                        let we = one(bus(3)?, "we")?;
                        let clk = one(bus(4)?, "clk")?;
                        let mut ins = addr;
                        ins.extend(din);
                        ins.push(we);
                        ins.push(clk);
                        let prim = Prim::Ram {
                            aw,
                            w,
                            mem: words.into_iter().map(Some).collect(),
                            prev_clk: Logic::X,
                        };
                        add_proc(&mut topo, ins, dout, prim, None);
                    } else {
                        add_proc(&mut topo, addr, dout, Prim::Rom { mem: words }, None);
                    }
                }
                "clock" => {
                    need(1, 1)?;
                    let y = one(bus(0)?, "y")?;
                    let period = p.get("period").unwrap_or(0.0);
                    if period <= 0.0 || !period.is_finite() {
                        return Err(setup(name, "clock needs period > 0"));
                    }
                    let duty = p.f("duty", 0.5);
                    if duty <= 0.0 || duty >= 1.0 {
                        return Err(setup(name, "duty must be between 0 and 1"));
                    }
                    let prim = Prim::Clock {
                        period,
                        duty,
                        delay: p.f("delay", 0.0).max(0.0),
                        n: 0,
                    };
                    add_proc(&mut topo, Vec::new(), vec![y], prim, None);
                }
                "a2d" | "adc" => {
                    let is_adc = kind == "adc";
                    need(2, if is_adc { 3 } else { 2 })?;
                    let q = bus(0)?;
                    let an = node(1)?;
                    if !is_adc && q.len() != 1 {
                        return Err(setup(name, "a2d drives one bit (use adc for a bus)"));
                    }
                    let rkind = if is_adc {
                        RxKind::Adc(quant(q.len())?)
                    } else {
                        let vth = p.f("vth", 0.5 * (vol + voh));
                        let (vil, vih) = (p.f("vil", vth), p.f("vih", vth));
                        if vil > vih {
                            return Err(setup(name, "vil must not exceed vih"));
                        }
                        RxKind::Bit {
                            vil,
                            vih,
                            xband: p.f("xband", 0.0) != 0.0,
                        }
                    };
                    if is_adc && np == 3 {
                        // clocked: samples on the rising clock edge
                        let clk = one(bus(2)?, "clk")?;
                        let RxKind::Adc(qq) = rkind else {
                            unreachable!()
                        };
                        if !sampled.iter().any(|s| s.0 == an) {
                            sampled.push((an, 0.0));
                        }
                        let prim = Prim::Adc {
                            q: qq,
                            prev_clk: Logic::X,
                        };
                        add_proc(&mut topo, vec![clk], q, prim, Some(an));
                    } else {
                        let drvs = q.iter().map(|&n| topo.driver(n)).collect();
                        rx.push(Receiver {
                            node: an,
                            drvs,
                            kind: rkind,
                            ttol: p.get("ttol").filter(|t| *t > 0.0).unwrap_or(f64::NAN),
                            code: 0,
                            v_last: 0.0,
                        });
                    }
                }
                "d2a" | "dac" => {
                    need(2, 2)?;
                    let an = node(0)?;
                    let nets = bus(1)?;
                    let tkind = if kind == "dac" {
                        TxKind::Dac(quant(nets.len())?)
                    } else {
                        if nets.len() != 1 {
                            return Err(setup(name, "d2a reads one bit (use dac for a bus)"));
                        }
                        TxKind::Bit { vol, voh }
                    };
                    let rout = p.f("rout", 1.0);
                    let rz = p.f("rz", 1e9);
                    if rout <= 0.0 || rz <= 0.0 {
                        return Err(setup(name, "rout and rz must be positive"));
                    }
                    let mut t = Transmitter {
                        node: an,
                        nets,
                        kind: tkind,
                        g_on: 1.0 / rout,
                        g_z: 1.0 / rz,
                        trise: p.f("trise", 1e-9).max(0.0),
                        tfall: p.f("tfall", p.f("trise", 1e-9)).max(0.0),
                        seg: Seg {
                            ta: 0.0,
                            va: 0.0,
                            tb: 0.0,
                            vb: 0.0,
                            tg: 0.0,
                            g0: 0.0,
                            g1: 0.0,
                        },
                        h: 0,
                    };
                    let (v, g) = t.target(&vec![Logic::X; t.nets.len()], 0.0);
                    t.set_dc(v, g);
                    tx.push(t);
                }
                #[cfg(feature = "blocks")]
                "block" => {
                    let ty = p
                        .inst
                        .text
                        .get("type")
                        .ok_or_else(|| setup(name, "a block needs type=<block type>"))?;
                    let b = block::create(ty, &p.inst.params).map_err(|e| setup(name, e))?;
                    let ports = b.ports();
                    need(ports.len(), ports.len())?;
                    let (mut ins, mut outs) = (Vec::new(), Vec::new());
                    let (mut in_widths, mut out_widths) = (Vec::new(), Vec::new());
                    for (i, port) in ports.iter().enumerate() {
                        let nets = bus(i)?;
                        if nets.len() != port.width as usize {
                            return Err(setup(
                                name,
                                format!(
                                    "port `{}` is {} bit(s) wide, pin {} has {}",
                                    port.name,
                                    port.width,
                                    i + 1,
                                    nets.len()
                                ),
                            ));
                        }
                        match port.dir {
                            block::PortDir::In => {
                                ins.extend(nets);
                                in_widths.push(port.width);
                            }
                            block::PortDir::Out => {
                                outs.extend(nets);
                                out_widths.push(port.width);
                            }
                        }
                    }
                    let prim = Prim::Block {
                        b: block::BlockBox(b),
                        in_widths,
                        out_widths,
                    };
                    add_proc(&mut topo, ins, outs, prim, None);
                }
                #[cfg(not(feature = "blocks"))]
                "block" => {
                    return Err(setup(
                        name,
                        "user blocks need TurboSpice built with the `blocks` feature \
                         (milestone 2, docs/ideas/MIXED-SIGNAL.md)",
                    ));
                }
                other => {
                    return Err(setup(name, format!("unknown digital primitive `{other}`")));
                }
            }
        }
        let nn = topo.net_names.len();
        let mut feeds_analog = vec![false; nn];
        let mut net_tx = vec![Vec::new(); nn];
        for (i, t) in tx.iter().enumerate() {
            for &n in &t.nets {
                feeds_analog[n as usize] = true;
                net_tx[n as usize].push(i);
            }
        }
        let reaches_analog = analog_cone(&topo, &feeds_analog);
        // output vectors: bit nets, and buses `base[i]` grouped
        let mut outs: Vec<(String, OutSig)> = Vec::new();
        let mut buses: BTreeMap<String, Vec<(i64, NetId)>> = BTreeMap::new();
        for (i, n) in topo.net_names.iter().enumerate() {
            outs.push((format!("D({n})"), OutSig::Bit(i as NetId)));
            if let Some(open) = n.rfind('[')
                && let Some(idx) = n[open + 1..].strip_suffix(']')
                && let Ok(idx) = idx.parse::<i64>()
            {
                buses
                    .entry(n[..open].to_string())
                    .or_default()
                    .push((idx, i as NetId));
            }
        }
        for (base, mut bits) in buses {
            if topo.net_names.contains(&base) {
                continue; // a bit net has the bus's name
            }
            bits.sort_by_key(|b| b.0);
            outs.push((
                format!("D({base})"),
                OutSig::Bus(bits.into_iter().map(|b| b.1).take(64).collect()),
            ));
        }
        let k = Kernel::new(&topo, procs);
        let mut g = DigitalGroup {
            hist: vec![Vec::new(); nn],
            pristine: k.clone(),
            k,
            topo,
            rx,
            tx,
            feeds_analog,
            reaches_analog,
            net_tx,
            sampled,
            t_last: 0.0,
            spec: f64::INFINITY,
            spec_valid: false,
            hist_started: false,
            dc_prev: None,
            left: Vec::new(),
            event: false,
            restart: false,
            warnings: Vec::new(),
            outs,
            ttol_default: 1e-9,
            n_insts: d.insts.len(),
        };
        if let Some(w) = undriven_warning(&g.topo) {
            g.warnings.push(w);
        }
        // the logic before any analog solution: bridges read X
        g.settle(None);
        Ok(g)
    }

    /// Analog-node -> level pairs that the topology check should see as
    /// connected to ground (the D->A outputs).
    pub fn driven_nodes(&self) -> Vec<usize> {
        self.tx.iter().map(|t| t.node).collect()
    }

    /// Settle the logic from its pristine state against the analog
    /// solution `x` (`None`: bridges read X). Returns true if a D->A level
    /// changed.
    fn settle(&mut self, x: Option<&[f64]>) -> bool {
        let mut k = self.pristine.clone();
        for (i, r) in self.rx.iter_mut().enumerate() {
            match x {
                Some(x) => {
                    let v = x[r.node];
                    r.code = match self.dc_prev.as_ref().and_then(|p| p.get(i)) {
                        // along a .dc sweep: from the previous point's state
                        Some(&(mut code, v0)) => {
                            let mut n = 0u32;
                            while let Some((_, nc)) = r.next_cross(code, v0, v) {
                                code = nc;
                                n += 1;
                                if n > 1 << 20 {
                                    break;
                                }
                            }
                            code
                        }
                        None => r.init_code(v),
                    };
                    r.v_last = v;
                    for (&d, b) in r.drvs.iter().zip(r.bits(r.code)) {
                        k.force(d, b);
                    }
                }
                None => {
                    for &d in &r.drvs {
                        k.force(d, Logic::X);
                    }
                }
            }
        }
        for s in &mut self.sampled {
            s.1 = x.map_or(0.0, |x| x[s.0]);
        }
        let sampled = self.sampled.clone();
        let sample = move |n: usize, _t: f64| -> f64 {
            sampled.iter().find(|s| s.0 == n).map_or(0.0, |s| s.1)
        };
        let end = k.init(
            &self.topo,
            &mut RunIo {
                changes: None,
                stop_nets: None,
                sample: &sample,
                max_events: 0,
                active: None,
            },
        );
        if let RunEnd::DeltaOverflow(_) = end {
            self.warn(
                "digital: the logic does not settle at the operating point (zero-delay loop)"
                    .into(),
            );
        }
        self.k = k;
        let mut changed = false;
        for i in 0..self.tx.len() {
            let vals: Vec<Logic> = self.tx[i]
                .nets
                .iter()
                .map(|&n| self.k.net[n as usize])
                .collect();
            let t = &mut self.tx[i];
            let hold = t.seg.vb;
            let (v, g) = t.target(&vals, hold);
            if (v - t.seg.vb).abs() > 1e-12 * (1.0 + v.abs()) || g != t.seg.g1 {
                changed = true;
            }
            t.set_dc(v, g);
        }
        self.t_last = 0.0;
        self.hist_started = false;
        self.left.clone_from(&self.k.net);
        for h in &mut self.hist {
            h.clear();
        }
        self.lookahead();
        changed
    }

    fn warn(&mut self, w: String) {
        if !self.warnings.contains(&w) {
            self.warnings.push(w);
        }
    }

    /// Run a copy of the kernel ahead to the next instant the analog side
    /// must stop at.
    fn lookahead(&mut self) {
        let active = self.live_cone();
        let mut kc = self.k.clone();
        let end = kc.run_until(
            &self.topo,
            f64::INFINITY,
            &mut RunIo {
                changes: None,
                stop_nets: Some(&self.feeds_analog),
                sample: &|_, _| 0.0,
                max_events: LOOKAHEAD_EVENTS,
                active: Some(&active),
            },
        );
        self.spec = match end {
            RunEnd::Done => f64::INFINITY,
            RunEnd::Stopped(t) | RunEnd::Budget(t) | RunEnd::DeltaOverflow(t) => t,
        };
        self.spec_valid = true;
    }

    /// The processes the lookahead must evaluate: those whose outputs can
    /// still reach a D->A bridge from the present state (plus the sampling
    /// processes). Logic that is blocked, say a clock behind an AND whose
    /// other input is a steady 0, is left out: it cannot move a bridge
    /// until an analog-to-digital event changes something, and such an
    /// event redoes the lookahead. Without this, a blocked clock would make
    /// every lookahead run to its event budget.
    fn live_cone(&self) -> Vec<bool> {
        let (quiet_net, quiet_proc) = self.k.quiet(&self.topo);
        let topo = &self.topo;
        let mut drives: Vec<Vec<usize>> = vec![Vec::new(); topo.net_names.len()];
        for (p, def) in topo.procs.iter().enumerate() {
            for &d in &def.outs {
                drives[topo.drv_net[d as usize] as usize].push(p);
            }
        }
        let mut on = vec![false; topo.procs.len()];
        let mut seen = vec![false; topo.net_names.len()];
        let mut work: Vec<usize> = Vec::new();
        let mut net_work: Vec<usize> = (0..topo.net_names.len())
            .filter(|&n| self.feeds_analog[n] && !quiet_net[n])
            .collect();
        for (p, def) in topo.procs.iter().enumerate() {
            if def.node.is_some() && self.reaches_analog[p] {
                on[p] = true;
                work.push(p);
            }
        }
        loop {
            while let Some(n) = net_work.pop() {
                if std::mem::replace(&mut seen[n], true) {
                    continue;
                }
                for &p in &drives[n] {
                    if !on[p] && !quiet_proc[p] {
                        on[p] = true;
                        work.push(p);
                    }
                }
            }
            let Some(p) = work.pop() else { break };
            for &n in &topo.procs[p].ins {
                let n = n as usize;
                if !seen[n] && !quiet_net[n] {
                    net_work.push(n);
                }
            }
        }
        on
    }

    fn ttol(&self, r: &Receiver) -> f64 {
        if r.ttol.is_nan() {
            self.ttol_default
        } else {
            r.ttol
        }
    }

    /// Change lists of the digital nets (and buses) from `tstart` on.
    pub fn traces(&self, tstart: f64) -> Vec<DigitalTrace> {
        let bit_changes = |n: NetId| -> Vec<(f64, Logic)> {
            let h = &self.hist[n as usize];
            if h.is_empty() {
                return vec![(tstart, self.k.net[n as usize])];
            }
            let k = h.partition_point(|c| c.0 < tstart);
            let mut v: Vec<(f64, Logic)> = Vec::new();
            if k > 0 {
                v.push((tstart, h[k - 1].1));
            }
            v.extend_from_slice(&h[k..]);
            v
        };
        let mut out = Vec::new();
        for (name, sig) in &self.outs {
            match sig {
                OutSig::Bit(n) => out.push(DigitalTrace {
                    name: name.clone(),
                    width: 1,
                    bits: Vec::new(),
                    changes: bit_changes(*n)
                        .into_iter()
                        .map(|(t, v)| (t, LogicWord::from_bits([v])))
                        .collect(),
                }),
                OutSig::Bus(nets) => {
                    let mut evs: Vec<(f64, usize, Logic)> = Vec::new();
                    for (i, &n) in nets.iter().enumerate() {
                        evs.extend(bit_changes(n).into_iter().map(|(t, v)| (t, i, v)));
                    }
                    evs.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let mut cur = vec![Logic::X; nets.len()];
                    let mut changes: Vec<(f64, LogicWord)> = Vec::new();
                    for (t, i, v) in evs {
                        cur[i] = v;
                        let w = LogicWord::from_bits(cur.iter().copied());
                        match changes.last_mut() {
                            Some(last) if last.0 == t => last.1 = w,
                            _ => changes.push((t, w)),
                        }
                    }
                    changes.dedup_by(|b, a| a.1 == b.1);
                    out.push(DigitalTrace {
                        name: name.clone(),
                        width: nets.len() as u32,
                        bits: nets
                            .iter()
                            .rev()
                            .map(|&n| format!("D({})", self.topo.net_names[n as usize]))
                            .collect(),
                        changes,
                    });
                }
            }
        }
        out
    }
}

impl DeviceGroup for DigitalGroup {
    fn kind(&self) -> &'static str {
        "digital"
    }

    fn len(&self) -> usize {
        self.n_insts
    }

    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for t in &mut self.tx {
            t.h = m.entry(t.node, t.node);
        }
        Ok(())
    }

    fn load(&mut self, c: &mut LoadCtx) {
        let tran = c.is_tran();
        for t in &self.tx {
            let (g, v) = if tran {
                (t.seg.g(c.time), t.seg.level(c.time))
            } else {
                (t.seg.g1, t.seg.vb)
            };
            c.add(t.h, g);
            c.rhs[t.node] += g * v * c.src_factor;
        }
    }

    fn load_ac(&mut self, c: &mut crate::ctx::AcCtx) {
        // D->A outputs hold their operating-point levels: only `rout`
        for t in &self.tx {
            c.add_re(t.h, t.seg.g1);
        }
    }

    fn op_settle(&mut self, x: &[f64]) -> bool {
        self.settle(Some(x))
    }

    fn dc_point(&mut self, x: Option<&[f64]>) {
        self.dc_prev = x.map(|_| self.rx.iter().map(|r| (r.code, r.v_last)).collect());
    }

    fn init_uic(&mut self, x: &[f64], _st: &mut States) {
        self.settle(Some(x));
    }

    fn resolve_tran(&mut self, _hmax: f64, tstop: f64) {
        self.ttol_default = (tstop * 1e-6).max(1e-9);
    }

    fn trunc(&self, c: &TruncCtx, x: &[f64], _xprev: &[f64]) -> f64 {
        let h = c.integ.h[0];
        let mut dt = f64::INFINITY;
        for r in &self.rx {
            let (v0, v1) = (r.v_last, x[r.node]);
            if let Some((b, _)) = r.next_cross(r.code, v0, v1) {
                let frac = if v1 != v0 {
                    ((b - v0) / (v1 - v0)).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let tc = frac * h;
                let ttol = self.ttol(r);
                if h - tc > ttol {
                    // aim just past the crossing
                    c.reject.set(true);
                    dt = dt.min(tc + 0.1 * ttol);
                }
            }
        }
        dt
    }

    fn accept(&mut self, x: &[f64], _st: &States, time: f64) {
        if time <= self.t_last {
            return;
        }
        if !self.hist_started {
            for (n, h) in self.hist.iter_mut().enumerate() {
                h.clear();
                h.push((self.t_last, self.k.net[n]));
            }
            self.hist_started = true;
        }
        let (t0, t1) = (self.t_last, time);
        // A->D crossings, posted at their interpolated times
        let mut posted = false;
        for i in 0..self.rx.len() {
            let r = &self.rx[i];
            let (v0, v1) = (r.v_last, x[r.node]);
            let mut code = r.code;
            let mut evs: Vec<(f64, i64)> = Vec::new();
            while let Some((b, nc)) = r.next_cross(code, v0, v1) {
                let frac = if v1 != v0 {
                    ((b - v0) / (v1 - v0)).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                evs.push((t0 + frac * (t1 - t0), nc));
                code = nc;
                if evs.len() > 1 << 20 {
                    break;
                }
            }
            let mut prev = r.bits(r.code);
            for (tc, nc) in evs {
                let bits = self.rx[i].bits(nc);
                for (k, (&b, &p)) in bits.iter().zip(&prev).enumerate() {
                    if b != p {
                        self.k.post(self.rx[i].drvs[k], b, tc.min(t1));
                    }
                }
                prev = bits;
                posted = true;
            }
            self.rx[i].code = code;
            self.rx[i].v_last = v1;
        }
        // clocked ADCs read the analog solution interpolated in the step
        let sampled: Vec<(usize, f64, f64)> =
            self.sampled.iter().map(|&(n, v0)| (n, v0, x[n])).collect();
        let sample = move |n: usize, t: f64| -> f64 {
            match sampled.iter().find(|s| s.0 == n) {
                Some(&(_, v0, v1)) if t1 > t0 => v0 + (v1 - v0) * ((t - t0) / (t1 - t0)),
                Some(&(_, _, v1)) => v1,
                None => 0.0,
            }
        };
        self.left.clone_from(&self.k.net);
        let mut changes = Vec::new();
        let end = self.k.run_until(
            &self.topo,
            t1,
            &mut RunIo {
                changes: Some(&mut changes),
                stop_nets: None,
                sample: &sample,
                max_events: 0,
                active: None,
            },
        );
        if let RunEnd::DeltaOverflow(t) = end {
            self.warn(format!(
                "digital: zero-delay loop did not settle at t={t:e} (events at that instant dropped)"
            ));
        }
        for s in &mut self.sampled {
            s.1 = x[s.0];
        }
        // D->A bridges whose inputs changed start moving at t1
        let mut dirty: Vec<usize> = Vec::new();
        for &(n, t, v) in &changes {
            if t < t1 {
                self.left[n as usize] = v;
            }
            self.hist[n as usize].push((t, v));
            if self.feeds_analog[n as usize] {
                dirty.extend_from_slice(&self.net_tx[n as usize]);
            }
        }
        dirty.sort_unstable();
        dirty.dedup();
        for i in dirty {
            let vals: Vec<Logic> = self.tx[i]
                .nets
                .iter()
                .map(|&n| self.k.net[n as usize])
                .collect();
            let t = &mut self.tx[i];
            let hold = t.seg.level(t1);
            let (v, g) = t.target(&vals, hold);
            if v != t.seg.vb || g != t.seg.g1 {
                t.start(t1, v, g);
                self.event = true;
            }
        }
        if posted {
            self.restart = true;
        }
        self.t_last = t1;
        if posted || !self.spec_valid || t1 >= self.spec {
            self.lookahead();
        }
    }

    fn take_event(&mut self) -> bool {
        std::mem::take(&mut self.event)
    }

    fn take_restart(&mut self) -> bool {
        std::mem::take(&mut self.restart)
    }

    fn next_breakpoint(&self, t: f64) -> f64 {
        if self.spec_valid && self.spec > t {
            self.spec
        } else {
            f64::INFINITY
        }
    }

    fn next_corner(&self, t: f64) -> f64 {
        self.tx
            .iter()
            .map(|x| x.seg.tb)
            .filter(|&tb| tb > t)
            .fold(f64::INFINITY, f64::min)
    }

    fn outputs(&self, out: &mut Vec<OutVar>) {
        for (name, _) in &self.outs {
            out.push(OutVar {
                name: name.clone(),
                kind: VarKind::Voltage,
            });
        }
    }

    fn eval_outputs(&self, _x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for (_, sig) in &self.outs {
            out.push(match sig {
                OutSig::Bit(n) => self.left[*n as usize].as_f64(),
                OutSig::Bus(nets) => {
                    let bits: Vec<Logic> = nets.iter().map(|&n| self.left[n as usize]).collect();
                    prims::word(&bits).map_or(-1.0, |v| v as f64)
                }
            });
        }
    }

    fn eval_outputs_ac(
        &self,
        _x: &[num_complex::Complex64],
        _omega: f64,
        out: &mut Vec<num_complex::Complex64>,
    ) {
        out.extend(
            self.outs
                .iter()
                .map(|_| num_complex::Complex64::new(0.0, 0.0)),
        );
    }

    fn digital_traces(&self, tstart: f64) -> Vec<DigitalTrace> {
        self.traces(tstart)
    }

    fn take_warnings(&mut self) -> Vec<String> {
        std::mem::take(&mut self.warnings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rx(kind: RxKind) -> Receiver {
        Receiver {
            node: 1,
            drvs: vec![0],
            kind,
            ttol: 1e-9,
            code: 0,
            v_last: 0.0,
        }
    }

    #[test]
    fn hysteresis_crossings() {
        let r = rx(RxKind::Bit {
            vil: 0.4,
            vih: 0.6,
            xband: false,
        });
        assert_eq!(r.next_cross(0, 0.0, 0.5), None);
        assert_eq!(r.next_cross(0, 0.0, 0.7), Some((0.6, 1)));
        assert_eq!(r.next_cross(1, 0.7, 0.5), None);
        assert_eq!(r.next_cross(1, 0.7, 0.3), Some((0.4, 0)));
        assert_eq!(r.init_code(0.55), 1);
        let r = rx(RxKind::Bit {
            vil: 0.4,
            vih: 0.6,
            xband: true,
        });
        assert_eq!(r.next_cross(0, 0.0, 0.7), Some((0.4, CX)));
        assert_eq!(r.next_cross(CX, 0.0, 0.7), Some((0.6, 1)));
        assert_eq!(r.next_cross(1, 0.7, 0.5), Some((0.6, CX)));
    }

    #[test]
    fn no_hysteresis_node_on_threshold_is_stable() {
        let r = rx(RxKind::Bit {
            vil: 0.5,
            vih: 0.5,
            xband: false,
        });
        assert_eq!(r.init_code(0.5), 1);
        assert_eq!(r.next_cross(1, 0.5, 0.5), None);
        assert_eq!(r.next_cross(0, 0.5, 0.5), Some((0.5, 1)));
        assert_eq!(r.next_cross(1, 0.6, 0.4), Some((0.5, 0)));
        let r = rx(RxKind::Bit {
            vil: 0.5,
            vih: 0.5,
            xband: true,
        });
        let mut code = 1;
        let mut n = 0;
        while let Some((_, c)) = r.next_cross(code, 0.5, 0.5) {
            code = c;
            n += 1;
            assert!(n < 4, "toggles without end");
        }
    }

    #[test]
    fn adc_crossings_walk_codes() {
        let q = Quant {
            bits: 3,
            vlsb: 1.0,
            voffset: 0.0,
            signed: false,
        };
        let r = rx(RxKind::Adc(q));
        let mut code = 0;
        let mut seen = Vec::new();
        while let Some((b, c)) = r.next_cross(code, 0.0, 3.2) {
            seen.push(b);
            code = c;
        }
        assert_eq!(seen, vec![0.5, 1.5, 2.5]);
        assert_eq!(code, 3);
        let mut down = Vec::new();
        while let Some((b, c)) = r.next_cross(code, 3.2, -9.0) {
            down.push(b);
            code = c;
        }
        assert_eq!(down, vec![2.5, 1.5, 0.5]);
        assert_eq!(code, 0);
    }

    #[test]
    fn ramp_segments() {
        let mut t = Transmitter {
            node: 1,
            nets: vec![0],
            kind: TxKind::Bit { vol: 0.0, voh: 2.0 },
            g_on: 1.0,
            g_z: 1e-9,
            trise: 1.0,
            tfall: 2.0,
            seg: Seg {
                ta: 0.0,
                va: 0.0,
                tb: 0.0,
                vb: 0.0,
                tg: 0.0,
                g0: 1.0,
                g1: 1.0,
            },
            h: 0,
        };
        t.start(10.0, 2.0, 1.0);
        assert_eq!(t.seg.level(10.0), 0.0);
        assert_eq!(t.seg.level(10.5), 1.0);
        assert_eq!(t.seg.level(11.0), 2.0);
        // interrupted mid-ramp: falls from where it is
        t.start(10.5, 0.0, 1.0);
        assert_eq!(t.seg.level(10.5), 1.0);
        assert_eq!(t.seg.level(11.5), 0.5);
        assert_eq!(t.seg.tb, 12.5);
        let (v, g) = t.target(&[Logic::Z], 0.7);
        assert_eq!((v, g), (0.7, 1e-9));
    }
}
