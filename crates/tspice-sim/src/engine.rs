//! Circuit setup, Newton iteration and the DC operating-point strategy chain.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use num_complex::Complex64;
use tspice_netlist::circuit::{ElementKind, FlatCircuit, InitialCondition, IntegrationMethod};
use tspice_sparse::{LuError, LuSolver, Pattern, PatternBuilder};

use crate::SimError;
use crate::ctx::{
    AcCtx, InitMode, Integ, LoadCtx, MatrixAlloc, Method, OutVar, SimParams, States, TruncCtx,
    UnknownAlloc, UnknownKind,
};
use crate::devices::DeviceGroup;
use crate::devices::adev::ADevGroup;
use crate::devices::ammeter::AmmeterGroup;
use crate::devices::behavioral::BehavioralGroup;
use crate::devices::bjt::BjtGroup;
use crate::devices::bsim3::Bsim3Group;
use crate::devices::bsim4::Bsim4Group;
use crate::devices::bsim12::Bsim12Group;
use crate::devices::bsimsoi::BsimSoiGroup;
use crate::devices::chan::ChanGroup;
use crate::devices::controlled::ControlledGroup;
use crate::devices::diode::DiodeGroup;
use crate::devices::ekv::EkvGroup;
use crate::devices::fra::FraGroup;
use crate::devices::hisimhv::HisimHvGroup;
use crate::devices::ichold::IcHoldGroup;
use crate::devices::igbt::IgbtGroup;
use crate::devices::jfet::JfetGroup;
use crate::devices::laplace::LaplaceGroup;
use crate::devices::ltra::LtraGroup;
use crate::devices::mesfet::MesfetGroup;
use crate::devices::mextram::MextramGroup;
use crate::devices::mos::MosGroup;
use crate::devices::nonlinear_lc::{NlCapGroup, NlIndGroup};
use crate::devices::passive::{CapacitorGroup, InductorGroup, ResistorGroup};
use crate::devices::sources::{ISourceGroup, VSourceGroup};
use crate::devices::switch::SwitchGroup;
use crate::devices::tline::TLineGroup;
use crate::devices::urc::UrcGroup;
use crate::devices::vbic::VbicGroup;
use crate::devices::vdmos::VdmosGroup;
use tspice_netlist::circuit::Analysis;

/// Parameters of one Newton solve.
#[derive(Debug, Clone, Copy)]
pub struct NewtonCtl {
    pub max_iter: u32,
    pub integ: Option<Integ>,
    pub time: f64,
    pub src_factor: f64,
    /// Extra conductance from every node to ground (gmin stepping).
    pub diag_gmin: f64,
    pub use_ic: bool,
    pub init_junction: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewtonFail {
    NoConvergence,
    Singular(usize),
    NonFinite,
}

/// Which strategy found the operating point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpMethod {
    /// Every source is zero: the zero solution (LTspice: "found by
    /// inspection").
    Inspection,
    DirectNewton,
    GminStepping,
    SourceStepping,
    PseudoTransient,
}

pub struct Engine {
    pub groups: Vec<Box<dyn DeviceGroup>>,
    pub ichold: IcHoldGroup,
    pub names: Vec<String>,
    pub kinds: Vec<UnknownKind>,
    /// Number of circuit nodes including ground.
    pub n_circuit_nodes: usize,
    pub pattern: Arc<Pattern>,
    pub mat: Vec<f64>,
    pub rhs: Vec<f64>,
    pub x: Vec<f64>,
    pub xnew: Vec<f64>,
    pub lu: LuSolver<f64>,
    pub states: States,
    pub p: SimParams,
    pub opts: tspice_netlist::circuit::Options,
    pub node_diag: Vec<usize>,
    pub method: Method,
    pub total_iters: u64,
    /// Accepted and rejected transient steps (set when a transient ends).
    pub steps_accepted: u64,
    pub steps_rejected: u64,
    /// Time spent in device loads and in the linear solves (TSPICE_STATS).
    pub t_load: std::time::Duration,
    pub t_solve: std::time::Duration,
    timing: bool,
    /// Diagonal handles of floating nodes (get `gfloat` to ground).
    pub float_diag: Vec<usize>,
    /// `topologycheck=0`: groups of nodes held only by capacitor leakage
    /// (see [`Island`]).
    islands: Vec<Island>,
    /// The subset of `float_diag` that also gets `gfloat` in `.ac`.
    pub float_diag_ac: Vec<usize>,
    /// Conductance to ground of floating nodes: `gfloat`, limited to
    /// `gmin` (oracle: coverage/directives/opt_gfloat_value, gfloat=1e-9
    /// acts as 1e-12; gfloat=1e-14 is used as given).
    pub gfloat: f64,
    /// Setup warnings (topology check).
    pub warnings: Vec<String>,
    /// Analog nodes that analog elements use and that are also named as
    /// `.digital` nets (not bridge nodes): the elements don't see the logic.
    pub mixed_nets: Vec<String>,
    /// Unknown that failed to converge in the last failed Newton solve.
    pub last_trouble: Option<String>,
    /// Round-off floor of the currents in the last loaded matrix,
    /// 64·eps·max|G_ii|·max|V| (see [`LoadCtx::i_floor`]).
    i_floor: f64,
    debug_newton: bool,
    jac_check_on: bool,
    /// LTspice never reports an OP "found by inspection" when the circuit
    /// has A-devices, even with every source zero (oracle).
    no_inspection: bool,
    /// Global factor on all independent sources (`.tran startup`).
    pub src_scale: f64,
    pub uic_inductor_ics: Vec<(usize, f64)>,
    /// Output-variable indices read quasi-statically by behavioral sources.
    probe_idx: Vec<usize>,
    probe_vals: Vec<f64>,
    out_buf: Vec<f64>,
    /// Scratch for the iterative refinement.
    refine_buf: Vec<f64>,
    /// The Newton iterate before the current one (two-cycle check).
    cycle_buf: Vec<f64>,
    /// Linear extrapolation of the last two accepted transient points, set
    /// by the transient loop when `lin_pred` is true. MOSFET levels 1-3/6
    /// linearize their first Newton iteration of a time step there (the
    /// SPICE device-level predictor) whatever the node predictor is.
    pub x_lin: Vec<f64>,
    pub lin_pred: bool,
    /// The load in progress is the first Newton iteration.
    first_iter: bool,
}

fn opt_f64(opts: &tspice_netlist::circuit::Options, key: &str, default: f64) -> f64 {
    opts.other
        .get(key)
        .and_then(|v| tspice_units_parse(v))
        .unwrap_or(default)
}

fn tspice_units_parse(s: &str) -> Option<f64> {
    s.trim().parse::<f64>().ok()
}

/// Whether LTspice reports a pin current for this subcircuit pin: some
/// element line of the subcircuit body connects to it through a terminal
/// that carries current, or a nested instance does. A pin that only feeds
/// the controlling inputs of E/G sources or switches (the inputs of
/// LTspice's `opamp` model), or nothing at all, gets no `Ix` vector (oracle).
fn pin_conducts(ckt: &FlatCircuit, pin: &tspice_netlist::circuit::SubcktPin) -> bool {
    pin.terminals.iter().any(|&(ei, ti)| {
        let e = &ckt.elements[ei as usize];
        let parent = e.name.rsplit_once(':').map_or("", |(p, _)| p);
        if parent != pin.instance {
            return true; // through a nested instance's pin
        }
        let control_only = matches!(
            e.kind,
            ElementKind::Vcvs | ElementKind::Vccs | ElementKind::VSwitch
        ) && ti >= 2;
        // a URC line's terminals give no pin current either (oracle,
        // subckt/adv_lines_sub)
        !control_only && e.kind != ElementKind::Urc
    })
}

impl Engine {
    pub fn new(ckt: &FlatCircuit) -> Result<Self, SimError> {
        let o = &ckt.options;
        let temp = if ckt.temp.is_finite() && ckt.temp != 0.0 {
            ckt.temp
        } else {
            o.temp
        };
        let p = SimParams {
            abstol: o.abstol,
            reltol: o.reltol,
            vntol: o.vntol,
            chgtol: o.chgtol,
            trtol: o.trtol,
            gmin: o.gmin,
            // LTspice limits the capacitor leakage per farad to gmin
            // (oracle: coverage/directives/opt_gfarad, gfarad=1e-3 leaks
            // 1e-12 S per farad, 1e-9 with gmin=1e-9)
            gfarad: o.gfarad.min(o.gmin),
            temp,
            tnom: o.tnom,
            thev_induc: o.thev_induc,
            defl: opt_f64(o, "defl", 100e-6),
            defw: opt_f64(o, "defw", 100e-6),
            defad: opt_f64(o, "defad", 0.0),
            defas: opt_f64(o, "defas", 0.0),
            small_signal: matches!(
                ckt.analyses.first(),
                Some(Analysis::Ac { .. } | Analysis::Noise { .. })
            ),
            smallsig: false,
            noise_an: false,
            smooth_charge: false,
            cshunt_int: opt_f64(o, "cshuntintern", o.cshunt),
            no_transition: std::env::var_os("TSPICE_NO_TRANSITION").is_some(),
            no_extremum: std::env::var_os("TSPICE_NO_EXTREMUM").is_some(),
        };
        let mut res = ResistorGroup::default();
        let mut cap = CapacitorGroup::default();
        let mut ind = InductorGroup::default();
        let mut vsrc = VSourceGroup::default();
        let mut isrc = ISourceGroup::default();
        let mut ctl = ControlledGroup::default();
        let mut beh = BehavioralGroup::default();
        let mut dio = DiodeGroup::default();
        let mut sw = SwitchGroup::default();
        let mut bjt = BjtGroup::default();
        let mut jfet = JfetGroup::default();
        let mut mesfet = MesfetGroup::default();
        let mut igbt = IgbtGroup::default();
        let mut vbic = VbicGroup::default();
        let mut mextram = MextramGroup::default();
        let mut mos = MosGroup::default();
        let mut bsim3 = Bsim3Group::default();
        let mut bsim12 = Bsim12Group::default();
        let mut bsimsoi = BsimSoiGroup::default();
        let mut ekv = EkvGroup::default();
        let mut hisimhv = HisimHvGroup::default();
        let mut bsim4 = Bsim4Group::default();
        let mut vdmos = VdmosGroup::default();
        let mut nlc = NlCapGroup::default();
        let mut lap = LaplaceGroup::default();
        let mut tl = TLineGroup::default();
        let mut fra = FraGroup {
            active: matches!(
                ckt.analyses.first(),
                Some(tspice_netlist::circuit::Analysis::Fra { .. })
            ),
            ..Default::default()
        };
        let mut adev = ADevGroup::default();
        let mut nll = NlIndGroup::default();
        let mut chan = ChanGroup::default();
        let mut urc = UrcGroup::default();
        let mut ltra = LtraGroup::default();
        let mut machine = crate::devices::machine::MachineGroup::default();
        let mut cpl = crate::devices::cpl::CplGroup::default();
        let model_of = |e: &tspice_netlist::circuit::Element| {
            e.model
                .as_ref()
                .and_then(|m| ckt.models.get(&m.to_ascii_lowercase()))
        };
        let mut renamed: Vec<tspice_netlist::circuit::Element> = ckt
            .elements
            .iter()
            .map(|e| {
                let mut e = e.clone();
                if let Some(d) = ckt.display_names.get(&e.name) {
                    e.name = d.clone();
                }
                e
            })
            .collect();
        // `I(R)` of a linear resistor in behavioral expressions becomes
        // V(a,b)/R (resistors have no branch-current unknown).
        {
            use tspice_expr::{BinaryOp, Expr};
            let res: HashMap<String, (String, String, f64)> = ckt
                .elements
                .iter()
                .filter(|e| {
                    e.kind == ElementKind::Resistor && e.nodes.len() >= 2 && e.model.is_none()
                })
                .filter_map(|e| {
                    let r = ["r", "value", "resistance"]
                        .iter()
                        .find_map(|k| e.params.get(*k).copied())?;
                    let name = |n: u32| ckt.nodes.get(n as usize).cloned().unwrap_or_default();
                    Some((
                        e.name.to_ascii_lowercase(),
                        (name(e.nodes[0]), name(e.nodes[1]), r),
                    ))
                })
                .collect();
            if !res.is_empty() {
                for e in renamed.iter_mut() {
                    for x in e.exprs.values_mut() {
                        *x = x.rewrite(&mut |t| match t {
                            Expr::Current(f, d)
                                if f.eq_ignore_ascii_case("i")
                                    && res.contains_key(&d.to_ascii_lowercase()) =>
                            {
                                let (a, b, r) = &res[&d.to_ascii_lowercase()];
                                Expr::Binary(
                                    BinaryOp::Div,
                                    Box::new(Expr::Voltage(a.clone(), Some(b.clone()))),
                                    Box::new(Expr::Num(*r)),
                                )
                            }
                            other => other,
                        });
                    }
                }
            }
        }
        // `I(S)`/`I(W)` of a switch in an expression: the switch gets a
        // branch-current unknown `S#i` (current n1 -> n2); expressions see
        // the reported current (n2 -> n1 for S, n1 -> n2 for W).
        let mut sensed_sw: std::collections::HashSet<String> = Default::default();
        {
            use tspice_expr::{Expr, UnaryOp};
            let sw: HashMap<String, bool> = renamed
                .iter()
                .filter(|e| matches!(e.kind, ElementKind::VSwitch | ElementKind::ISwitch))
                .map(|e| (e.name.to_ascii_lowercase(), e.kind == ElementKind::ISwitch))
                .collect();
            if !sw.is_empty() {
                for e in renamed.iter_mut() {
                    for x in e.exprs.values_mut() {
                        *x = x.rewrite(&mut |t| match t {
                            Expr::Current(f, d)
                                if f.eq_ignore_ascii_case("i")
                                    && sw.contains_key(&d.to_ascii_lowercase()) =>
                            {
                                let key = d.to_ascii_lowercase();
                                let is_w = sw[&key];
                                let br =
                                    Expr::Current(f, crate::devices::switch::sense_branch_name(&d));
                                sensed_sw.insert(key);
                                if is_w {
                                    br
                                } else {
                                    Expr::Unary(UnaryOp::Neg, Box::new(br))
                                }
                            }
                            other => other,
                        });
                    }
                }
            }
        }
        // Subcircuit pin ammeters (`Ix(x1:pin)`): measured pins get their
        // own node, numbered right after the circuit nodes.
        let mut amm = AmmeterGroup::default();
        let mut n_nodes = ckt.nodes.len().max(1);
        let mut pin_nodes = Vec::new();
        let mut pin_wires: Vec<(usize, usize)> = Vec::new();
        for pin in &ckt.subckt_pins {
            let name = format!("Ix({}:{})", pin.instance, pin.pin);
            let wanted = crate::output::keep_pin_current(&ckt.saves, &pin.instance);
            if !wanted || !pin_conducts(ckt, pin) {
                continue;
            }
            let Some(&(e0, t0)) = pin.terminals.first() else {
                amm.add(name, None);
                continue;
            };
            let outer = renamed[e0 as usize].nodes[t0 as usize] as usize;
            let inner = n_nodes;
            n_nodes += 1;
            for &(ei, ti) in &pin.terminals {
                renamed[ei as usize].nodes[ti as usize] = inner as u32;
            }
            pin_nodes.push(format!("{}:{}", pin.instance, pin.pin));
            pin_wires.push((outer, inner));
            amm.add(name, Some((outer, inner)));
        }
        // `B n+ n- V=<f> Laplace=<H(s)>`: H applied to the expression result.
        // The expression drives a hidden internal node, read by a Laplace E/G
        // that keeps the B-source's name.
        {
            let mut helpers = Vec::new();
            for e in renamed.iter_mut() {
                if e.kind != ElementKind::Behavioral || !e.exprs.contains_key("laplace") {
                    continue;
                }
                let (key, kind) = if e.exprs.contains_key("v") {
                    ("v", ElementKind::Vcvs)
                } else if e.exprs.contains_key("i") {
                    ("i", ElementKind::Vccs)
                } else {
                    return Err(SimError::Unsupported(format!(
                        "{}: Laplace= needs V= or I=",
                        e.name
                    )));
                };
                let inner = n_nodes;
                n_nodes += 1;
                pin_nodes.push(format!("{}#lap", e.name));
                let mut h = e.clone();
                h.name = format!("{}#lapin", e.name);
                h.nodes = vec![inner as u32, 0];
                h.exprs.retain(|k, _| k == key);
                if let Some(x) = h.exprs.remove(key) {
                    h.exprs.insert("v".into(), x);
                }
                h.params.clear();
                h.flags = vec!["__hidden".into()];
                helpers.push(h);
                e.kind = kind;
                e.exprs.retain(|k, _| k == "laplace");
                e.nodes = vec![e.nodes[0], e.nodes[1], inner as u32, 0];
            }
            renamed.extend(helpers);
        }
        for e in renamed.iter() {
            let nn = e.nodes.len();
            let need = |k: usize| -> Result<(), SimError> {
                if nn < k {
                    Err(SimError::Setup(format!(
                        "{}: expected {k} nodes, got {nn}",
                        e.name
                    )))
                } else {
                    Ok(())
                }
            };
            for &n in &e.nodes {
                if n as usize >= n_nodes {
                    return Err(SimError::Setup(format!(
                        "{}: node index {n} out of range",
                        e.name
                    )));
                }
            }
            match e.kind {
                ElementKind::Resistor => {
                    need(2)?;
                    if let Some(x) = e.exprs.get("r").or(e.exprs.get("value")) {
                        let mut e2 = e.clone();
                        e2.exprs.insert("r".into(), x.clone());
                        beh.add(&e2)?;
                    } else {
                        res.add(e, model_of(e), &p)?
                    }
                }
                ElementKind::Capacitor => {
                    need(2)?;
                    if e.exprs.contains_key("q") {
                        nlc.add(e)?
                    } else {
                        cap.add(e, model_of(e), &p)?
                    }
                }
                ElementKind::Inductor => {
                    need(2)?;
                    if e.exprs.contains_key("flux") {
                        nll.add(e)?
                    } else if crate::devices::chan::is_chan(e) {
                        chan.add(e)?
                    } else {
                        ind.add(e, &p)?
                    }
                }
                ElementKind::MutualInductance => ind.add_coupling(e)?,
                ElementKind::VoltageSource => {
                    need(2)?;
                    vsrc.add(e)?
                }
                ElementKind::CurrentSource => {
                    need(2)?;
                    if let Some(t) = e.exprs.get("table").or_else(|| e.exprs.get("i")) {
                        // I = table(V(n+,n-)) or V(n+,n-)/R: a behavioral current
                        let mut b = e.clone();
                        b.kind = ElementKind::Behavioral;
                        b.exprs.insert("i".into(), t.clone());
                        beh.add(&b)?
                    } else {
                        isrc.add(e)?
                    }
                }
                ElementKind::Vcvs | ElementKind::Cccs | ElementKind::Vccs | ElementKind::Ccvs => {
                    need(2)?;
                    if e.exprs.contains_key("laplace") {
                        lap.add(e)?
                    } else if e.exprs.contains_key("value") {
                        beh.add(e)?
                    } else {
                        ctl.add(e)?
                    }
                }
                ElementKind::Behavioral => {
                    need(2)?;
                    beh.add(e)?
                }
                ElementKind::Diode => {
                    need(2)?;
                    dio.add(e, model_of(e), &p)?
                }
                ElementKind::VSwitch | ElementKind::ISwitch => {
                    need(2)?;
                    sw.add(
                        e,
                        model_of(e),
                        &p,
                        sensed_sw.contains(&e.name.to_ascii_lowercase()),
                    )?
                }
                ElementKind::Bjt => {
                    need(3)?;
                    let m = model_of(e);
                    if crate::devices::vbic::is_vbic(m) {
                        vbic.add(e, m, &p)?
                    } else if crate::devices::mextram::is_mextram(m) {
                        mextram.add(e, m, &p)?
                    } else {
                        bjt.add(e, m, &p)?
                    }
                }
                ElementKind::Jfet => {
                    need(3)?;
                    jfet.add(e, model_of(e), &p)?
                }
                ElementKind::Mesfet => {
                    need(3)?;
                    let m = model_of(e);
                    let kind = m.map(|m| m.kind.to_ascii_lowercase()).unwrap_or_default();
                    match kind.as_str() {
                        "nmf" | "pmf" => mesfet.add(e, m, &p)?,
                        "nigbt" | "pigbt" => igbt.add(e, m, &p)?,
                        _ => {
                            return Err(SimError::Unsupported(format!(
                                "{}: Z element with model type `{kind}`",
                                e.name
                            )));
                        }
                    }
                }
                ElementKind::Mosfet => {
                    need(3)?;
                    let m = model_of(e);
                    let level = m
                        .and_then(|m| m.params.get("level").copied())
                        .unwrap_or(1.0);
                    if m.is_some_and(|m| m.kind.eq_ignore_ascii_case("vdmos")) {
                        vdmos.add(e, m, &p)?
                    } else if [7.0, 8.0, 49.0].contains(&level) {
                        bsim3.add(e, m, &p)?
                    } else if level == 9.0 {
                        bsimsoi.add(e, m, &p)?
                    } else if crate::devices::ekv::supports_level(level) {
                        ekv.add(e, m, &p)?
                    } else if crate::devices::hisimhv::supports_level(level) {
                        hisimhv.add(e, m, &p)?
                    } else if [14.0, 54.0].contains(&level) {
                        bsim4.add(e, m, &p)?
                    } else if crate::devices::bsim12::supports_level(level) {
                        bsim12.add(e, m, &p)?
                    } else {
                        mos.add(e, m, &p)?
                    }
                }
                ElementKind::Special => {
                    need(8)?;
                    adev.add(e)?
                }
                ElementKind::TLine => {
                    need(4)?;
                    tl.add(e)?
                }
                ElementKind::Fra => {
                    need(2)?;
                    fra.add(e)?
                }
                // `&` probes only name voltages for the `.fra` results
                ElementKind::FraProbe => need(4)?,
                ElementKind::Ltra | ElementKind::Txl => {
                    need(4)?;
                    ltra.add(e, model_of(e), &p)?
                }
                ElementKind::Cpl => cpl.add(e, model_of(e))?,
                ElementKind::Urc => {
                    need(3)?;
                    urc.add(e, model_of(e), &p)?
                }
                ElementKind::Machine => machine.add(e)?,
            }
        }
        // `.digital` blocks: one mixed-signal group; its D->A outputs are DC
        // paths to ground for the topology check
        let digital = if ckt.digital.is_empty() {
            None
        } else {
            let g = crate::digital::DigitalGroup::new(&ckt.digital)?;
            pin_wires.extend(g.driven_nodes().into_iter().map(|n| (n, 0)));
            Some(g)
        };
        // analog elements on a node named like a digital net: the two are
        // separate namespaces (docs/spec/digital.md section 1), so the
        // element doesn't see the logic signal; say so
        let mixed = mixed_nets(ckt, &renamed);
        let mut mixed_warnings: Vec<String> = mixed
            .iter()
            .map(|(net, els)| {
                format!(
                    "{} on node {net}, which is also a .digital net: logic nets and analog nodes are separate, so {} not connected to the logic signal D({net}); connect through an a2d or d2a bridge.",
                    els.join(", "),
                    if els.len() == 1 { "it is" } else { "they are" },
                )
            })
            .collect();
        let mixed_nets: Vec<String> = mixed.into_iter().map(|(n, _)| n).collect();
        let nonlinear_l: Vec<String> = renamed
            .iter()
            .filter(|e| {
                e.kind == ElementKind::Inductor
                    && (e.exprs.contains_key("flux") || crate::devices::chan::is_chan(e))
            })
            .map(|e| e.name.to_ascii_lowercase())
            .collect();
        ind.finish(&p, &nonlinear_l)?;
        // topology check (LTspice `topologycheck`): voltage-source loops,
        // floating nodes
        let mut warnings = Vec::new();
        let mut float_nodes = Vec::new();
        let mut isolated_nodes = Vec::new();
        if o.topologycheck {
            let grounded: Vec<usize> = ckt
                .ics
                .iter()
                .filter_map(|ic| match ic {
                    InitialCondition::NodeVoltage(n, _) => Some(*n as usize),
                    _ => None,
                })
                .collect();
            let node_name = |n: usize| -> String {
                if n < ckt.nodes.len() {
                    ckt.nodes[n].clone()
                } else {
                    pin_nodes
                        .get(n - ckt.nodes.len().max(1))
                        .cloned()
                        .unwrap_or_else(|| format!("#{n}"))
                }
            };
            // analog nodes that only name `.digital` nets (subcircuit ports
            // of logic parts) and that no element touches: not worth a
            // warning
            let mut touched = vec![false; n_nodes];
            for e in &renamed {
                for &x in &e.nodes {
                    if let Some(t) = touched.get_mut(x as usize) {
                        *t = true;
                    }
                }
            }
            for &(a, b) in &pin_wires {
                for x in [a, b] {
                    if let Some(t) = touched.get_mut(x) {
                        *t = true;
                    }
                }
            }
            let dig_nets: std::collections::HashSet<&str> = ckt
                .digital
                .insts
                .iter()
                .flat_map(|i| i.pins.iter())
                .filter_map(|p| match p {
                    tspice_netlist::circuit::DigitalPin::Net(n) => Some(n.iter()),
                    _ => None,
                })
                .flatten()
                .map(String::as_str)
                .collect();
            let unnamed = |n: usize| {
                !touched.get(n).copied().unwrap_or(true)
                    && n < ckt.nodes.len()
                    && dig_nets.contains(ckt.nodes[n].as_str())
            };
            let topo = crate::topology::analyze_with(
                &renamed, &pin_wires, &grounded, n_nodes, &node_name, &unnamed,
            )
            .map_err(SimError::Setup)?;
            float_nodes = topo.float_nodes;
            isolated_nodes = topo.isolated_nodes;
            warnings = topo.warnings;
        }
        let island_specs = if o.topologycheck {
            Vec::new()
        } else {
            let grounded: Vec<usize> = ckt
                .ics
                .iter()
                .filter_map(|ic| match ic {
                    InitialCondition::NodeVoltage(n, _) => Some(*n as usize),
                    _ => None,
                })
                .collect();
            leak_islands(
                &renamed,
                &crate::topology::dc_islands(&renamed, &pin_wires, &grounded, n_nodes),
                &cap.dc_leaks(),
                n_nodes,
            )
        };
        let mut ichold = IcHoldGroup::default();
        let mut uic_inductor_ics = Vec::new();
        for ic in &ckt.ics {
            match ic {
                InitialCondition::NodeVoltage(n, v) => ichold.add(*n as usize, *v, false),
                InitialCondition::NodeVoltageDiff(a, b, v) => {
                    ichold.add_diff(*a as usize, *b as usize, *v)
                }
                InitialCondition::InductorCurrent(name, i) => {
                    uic_inductor_ics.push((0usize, *i));
                    let _ = name;
                }
            }
        }
        // inductor .ic: applied through the inductor's own `ic` handling
        for ic in &ckt.ics {
            if let InitialCondition::InductorCurrent(name, i) = ic
                && !ind.set_ic(name, *i)
            {
                return Err(SimError::Setup(format!(".ic: unknown inductor {name}")));
            }
        }
        uic_inductor_ics.clear();
        for (n, v) in &ckt.nodesets {
            ichold.add(*n as usize, *v, true);
        }
        let mut groups: Vec<Box<dyn DeviceGroup>> = Vec::new();
        macro_rules! push {
            ($g:expr) => {
                if !$g.is_empty() {
                    groups.push(Box::new($g));
                }
            };
        }
        push!(res);
        push!(cap);
        push!(ind);
        push!(vsrc);
        push!(isrc);
        push!(ctl);
        push!(beh);
        push!(dio);
        push!(sw);
        push!(bjt);
        push!(jfet);
        push!(mesfet);
        push!(igbt);
        push!(vbic);
        push!(mextram);
        push!(mos);
        push!(bsim3);
        push!(bsim12);
        push!(bsimsoi);
        push!(ekv);
        push!(hisimhv);
        push!(bsim4);
        push!(vdmos);
        push!(nlc);
        push!(lap);
        push!(tl);
        {
            // A-device outputs that only drive A-device inputs (a pure logic
            // net, see `ADevGroup::set_logic_nets`)
            let nn = n_nodes + 1;
            let (mut outs, mut other) = (vec![0u32; nn], vec![0u32; nn]);
            for e in &renamed {
                let adev = e.kind == ElementKind::Special && e.nodes.len() == 8;
                for (k, &n) in e.nodes.iter().enumerate() {
                    let n = n as usize;
                    if n >= nn {
                        continue;
                    }
                    if adev && k < 5 {
                        continue;
                    }
                    if adev && (k == 5 || k == 6) {
                        outs[n] += 1;
                    } else {
                        other[n] += 1;
                    }
                }
            }
            adev.set_logic_nets(&|n: usize| n != 0 && n < nn && outs[n] == 1 && other[n] == 0);
        }
        push!(adev);
        push!(nll);
        push!(chan);
        push!(urc);
        push!(ltra);
        push!(machine);
        push!(cpl);
        push!(amm);
        push!(fra);
        if let Some(g) = digital {
            groups.push(Box::new(g));
        }
        // last: it puts capacitance on every node allocated so far
        let shunt = crate::devices::shunt::ShuntGroup {
            c_ext: o.cshunt,
            c_int: opt_f64(o, "cshuntintern", o.cshunt),
            n_circuit: ckt.nodes.len().max(1),
            first_internal: ckt.nodes.len().max(1) + pin_nodes.len(),
            ..Default::default()
        };
        if shunt.active() {
            groups.push(Box::new(shunt));
        }

        // Phase A
        let mut ua = UnknownAlloc::new(&ckt.nodes);
        let n_circuit_nodes = ua.names.len();
        for name in pin_nodes {
            ua.internal_node(name);
        }
        for g in groups.iter_mut() {
            g.alloc_unknowns(&mut ua)?;
        }
        ichold.alloc_unknowns(&mut ua);
        let n = ua.names.len();
        let node_map: HashMap<String, usize> = ckt
            .nodes
            .iter()
            .enumerate()
            .map(|(i, s)| (s.to_ascii_lowercase(), i))
            .collect();
        // device output variables (quasi-static current probes)
        let out_names: Vec<String> = {
            let mut v = Vec::new();
            for g in &groups {
                g.outputs(&mut v);
            }
            v.into_iter().map(|o| o.name.to_ascii_lowercase()).collect()
        };
        // Phase B
        let mut ma = MatrixAlloc {
            pb: PatternBuilder::new(n - 1),
            branches: &ua.branches,
            nodes: &node_map,
            kinds: &ua.kinds,
            names: &ua.names,
            outputs: &out_names,
            probes: Vec::new(),
        };
        let mut node_diag = Vec::new();
        for i in 1..n {
            let h = ma.entry(i, i);
            if ua.kinds[i] == UnknownKind::Voltage {
                node_diag.push(h);
            }
        }
        let float_diag: Vec<usize> = float_nodes.iter().map(|&i| ma.entry(i, i)).collect();
        let islands: Vec<Island> = island_specs
            .into_iter()
            .map(|mut isl| {
                isl.pin = ma.entry(isl.nodes[0], isl.nodes[0]);
                isl
            })
            .collect();
        let float_diag_ac: Vec<usize> = isolated_nodes.iter().map(|&i| ma.entry(i, i)).collect();
        for g in groups.iter_mut() {
            g.alloc_matrix(&mut ma)?;
        }
        ichold.alloc_matrix(&mut ma)?;
        let probe_idx = std::mem::take(&mut ma.probes);
        let pattern = Arc::new(ma.pb.build());
        let nnz = pattern.nnz();
        let mut lu = LuSolver::new(pattern.clone());
        lu.pivrel = o.pivrel;
        // LTspice factors matrices with pivots far below `pivtol` (e.g. a
        // node held only by a 1e16 ohm resistor, Educational/S-param.asc);
        // only (numerically) zero pivots are singular.
        lu.pivtol = o.pivtol * 1e-17;
        let method = match o.method {
            IntegrationMethod::Gear => Method::Gear,
            _ => Method::Trap,
        };
        Ok(Self {
            groups,
            ichold,
            names: ua.names,
            kinds: ua.kinds,
            n_circuit_nodes,
            pattern,
            mat: vec![0.0; nnz + 1],
            rhs: vec![0.0; n],
            x: vec![0.0; n],
            xnew: vec![0.0; n],
            lu,
            states: States::new(ua.n_states),
            p,
            opts: {
                // LTspice limits gfloat to gmin (oracle: gfloat=1e-9 acts as 1e-12)
                let mut oo = o.clone();
                oo.gfloat = oo.gfloat.min(oo.gmin);
                oo
            },
            node_diag,
            method,
            total_iters: 0,
            steps_accepted: 0,
            steps_rejected: 0,
            t_load: std::time::Duration::ZERO,
            t_solve: std::time::Duration::ZERO,
            timing: std::env::var_os("TSPICE_STATS").is_some(),
            float_diag,
            islands,
            float_diag_ac,
            gfloat: o.gfloat.min(o.gmin),
            warnings: {
                warnings.append(&mut mixed_warnings);
                warnings
            },
            mixed_nets,
            last_trouble: None,
            i_floor: 0.0,
            debug_newton: std::env::var_os("TSPICE_DEBUG_NEWTON").is_some(),
            jac_check_on: std::env::var_os("TSPICE_JACCHECK").is_some(),
            no_inspection: ckt.elements.iter().any(|e| e.kind == ElementKind::Special),
            src_scale: 1.0,
            uic_inductor_ics,
            probe_vals: vec![0.0; probe_idx.len()],
            probe_idx,
            out_buf: Vec::new(),
            refine_buf: Vec::new(),
            cycle_buf: Vec::new(),
            x_lin: Vec::new(),
            lin_pred: false,
            first_iter: false,
        })
    }

    pub fn n_unknowns(&self) -> usize {
        self.names.len()
    }

    /// Branch unknown of a named device (V, L, E, H, B-V).
    pub fn branch_of(&self, name: &str) -> Option<usize> {
        let want = format!("I({})", crate::ctx::dev_display(name));
        self.names
            .iter()
            .enumerate()
            .skip(self.n_circuit_nodes)
            .find(|(i, n)| self.kinds[*i] == UnknownKind::Current && n.eq_ignore_ascii_case(&want))
            .map(|(i, _)| i)
    }

    pub fn set_dc_override(&mut self, name: &str, v: Option<f64>) -> bool {
        self.groups.iter_mut().any(|g| g.set_dc_override(name, v))
    }

    /// Settle event-driven groups (`.digital` logic) against the present
    /// solution. True if a group's stamps changed (solve again).
    pub fn settle_digital(&mut self) -> bool {
        let x = std::mem::take(&mut self.x);
        let mut changed = false;
        for g in self.groups.iter_mut() {
            changed |= g.op_settle(&x);
        }
        self.x = x;
        changed
    }

    /// Tell the devices that a `.dc` sweep point converged (`true`) or that
    /// a new sweep begins (`false`).
    pub fn dc_point(&mut self, converged: bool) {
        let x = converged.then_some(&self.x[..]);
        for g in self.groups.iter_mut() {
            g.dc_point(x);
        }
    }

    pub fn dc_value_of(&self, name: &str) -> Option<f64> {
        self.groups.iter().find_map(|g| g.dc_value_of(name))
    }

    pub fn set_temp(&mut self, temp: f64) {
        self.p.temp = temp;
        let p = self.p.clone();
        for g in self.groups.iter_mut() {
            g.set_temp(temp, &p);
        }
    }

    /// Assemble the Jacobian/RHS at `self.x`. Returns the non-convergence count.
    pub fn load(&mut self, ctl: &NewtonCtl, init: InitMode) -> u32 {
        self.mat.iter_mut().for_each(|v| *v = 0.0);
        self.rhs.iter_mut().for_each(|v| *v = 0.0);
        if !self.probe_idx.is_empty() {
            let mut buf = std::mem::take(&mut self.out_buf);
            buf.clear();
            self.eval_outputs(&mut buf);
            for (k, &oi) in self.probe_idx.iter().enumerate() {
                let v = buf.get(oi).copied().unwrap_or(0.0);
                self.probe_vals[k] = if v.is_finite() { v } else { 0.0 };
            }
            self.out_buf = buf;
        }
        let mut c = LoadCtx {
            mat: &mut self.mat,
            rhs: &mut self.rhs,
            x: &self.x,
            st: &mut self.states,
            p: &self.p,
            integ: ctl.integ,
            time: ctl.time,
            init,
            src_factor: ctl.src_factor * self.src_scale,
            noncon: 0,
            use_ic: ctl.use_ic,
            uic: false,
            probes: &self.probe_vals,
            x_lin: if self.first_iter && self.lin_pred && self.x_lin.len() == self.x.len() {
                Some(&self.x_lin)
            } else {
                None
            },
            i_floor: self.i_floor,
        };
        for g in self.groups.iter_mut() {
            let before = c.noncon;
            g.load(&mut c);
            if self.debug_newton && c.noncon > before {
                eprintln!("  noncon +{} from {}", c.noncon - before, g.kind());
            }
        }
        self.ichold.load(&mut c);
        let noncon = c.noncon;
        self.i_floor = self.roundoff_current();
        let gd = ctl.diag_gmin + self.opts.gshunt;
        if gd > 0.0 {
            for &h in &self.node_diag {
                self.mat[h] += gd;
            }
        }
        for &h in &self.float_diag {
            self.mat[h] += self.gfloat;
        }
        if ctl.integ.is_none() {
            for isl in &self.islands {
                self.mat[isl.pin] += ISLAND_PIN;
            }
        }
        self.mat[0] = 0.0;
        self.rhs[0] = 0.0;
        noncon
    }

    /// Factor the current matrix and solve into `xnew`.
    fn solve_linear(&mut self) -> Result<(), NewtonFail> {
        match self.lu.factor_auto(&self.mat[1..]) {
            Ok(()) => {}
            Err(LuError::Singular { col }) => return Err(NewtonFail::Singular(col + 1)),
            Err(_) => return Err(NewtonFail::NonFinite),
        }
        self.xnew.copy_from_slice(&self.rhs);
        self.lu.solve(&mut self.xnew[1..]);
        self.xnew[0] = 0.0;
        if self.xnew.iter().any(|v| !v.is_finite()) {
            return Err(NewtonFail::NonFinite);
        }
        Ok(())
    }

    /// One step of iterative refinement of the last solve (same
    /// precision, same factors): `xnew += J^-1 (b - J xnew)`. Pivoting on
    /// a branch row with huge terms (an inductor's L/h at a 1 ps step)
    /// computes the node voltages in it as differences of 1e7-sized
    /// numbers, so the solution dithers by a few ulps of those from one
    /// Newton iteration to the next and never meets vntol (bench issue 7:
    /// 3.7e-9 V on the switch node of a buck). One refinement step makes
    /// the solve componentwise accurate (Skeel 1980).
    fn refine(&mut self) {
        let n = self.x.len();
        let mut r = std::mem::take(&mut self.refine_buf);
        r.clear();
        r.resize(n - 1, 0.0);
        self.pattern.matvec(&self.mat[1..], &self.xnew[1..], &mut r);
        for (i, v) in r.iter_mut().enumerate() {
            *v = self.rhs[i + 1] - *v;
        }
        self.lu.solve(&mut r);
        if r.iter().all(|v| v.is_finite()) {
            for (x, d) in self.xnew[1..].iter_mut().zip(&r) {
                *x += d;
            }
        }
        self.refine_buf = r;
    }

    /// Newton caught in a two-cycle (the new iterate returns to the one
    /// before the current, the step reverses) is moved to the midpoint.
    /// A gain-1e6 tanh comparator at its flip alternates between the
    /// saturated branch (zero slope) and the linear one at reltol=2.5e-7
    /// (bench relax_hardcomp tight2), the step shrinking to hmin around it.
    /// Converging iterations never trigger this: with an error ratio r per
    /// iteration |xnew - xold| / |xnew - x| = |1 + r|, small only near r = -1.
    fn break_two_cycle(&mut self) {
        let n = self.x.len();
        if self.cycle_buf.len() != n {
            return;
        }
        let (mut step, mut back) = (0.0f64, 0.0f64);
        for i in 1..n {
            step = step.max((self.xnew[i] - self.x[i]).abs());
            back = back.max((self.xnew[i] - self.cycle_buf[i]).abs());
        }
        if step > 0.0 && back < 0.1 * step {
            for i in 1..n {
                self.xnew[i] = 0.5 * (self.x[i] + self.xnew[i]);
            }
        }
    }

    /// Round-off noise of the currents of the loaded matrix at the present
    /// voltages, about eps * G * V for the largest conductance and voltage.
    fn roundoff_current(&self) -> f64 {
        let gmax = self
            .node_diag
            .iter()
            .map(|&h| self.mat[h].abs())
            .fold(0.0, f64::max);
        let vmax = (1..self.n_circuit_nodes)
            .map(|i| self.x[i].abs())
            .fold(0.0, f64::max);
        64.0 * f64::EPSILON * gmax * vmax
    }

    fn converged(&self) -> bool {
        let (rt, vn, at) = (self.p.reltol, self.p.vntol, self.p.abstol);
        // Branch currents of stiff circuits (huge companion conductances at
        // tiny steps) carry round-off noise of about eps * G * V; do not
        // demand convergence below that floor.
        let gmax = self
            .node_diag
            .iter()
            .map(|&h| self.mat[h].abs())
            .fold(0.0, f64::max);
        let vmax = (1..self.n_circuit_nodes)
            .map(|i| self.xnew[i].abs())
            .fold(0.0, f64::max);
        let at = at.max(64.0 * f64::EPSILON * gmax * vmax);
        for i in 1..self.x.len() {
            let (a, b) = (self.xnew[i], self.x[i]);
            let tol = rt * a.abs().max(b.abs())
                + if self.kinds[i] == UnknownKind::Voltage {
                    vn
                } else {
                    at
                };
            if (a - b).abs() > tol {
                if self.debug_newton {
                    eprintln!(
                        "  not converged: {} {b:e} -> {a:e} (tol {tol:e})",
                        self.names[i]
                    );
                }
                return false;
            }
        }
        true
    }

    /// Newton–Raphson from the current `x`. On success `x` holds the solution.
    pub fn newton(&mut self, ctl: &NewtonCtl) -> Result<u32, NewtonFail> {
        let mut init = if ctl.init_junction {
            InitMode::Junction
        } else {
            InitMode::Float
        };
        if self.cycle_buf.len() != self.x.len() {
            self.cycle_buf = vec![0.0; self.x.len()];
        }
        self.i_floor = 0.0;
        for iter in 0..ctl.max_iter.max(2) {
            let t0 = self.timing.then(std::time::Instant::now);
            // TSPICE_JACCHECK: compare the transient Jacobian with finite
            // differences once Newton needs more than three iterations
            let jc = self.jac_check_on && iter >= 3 && ctl.integ.is_some();
            let s0_before = if jc {
                Some(self.states.s[0].clone())
            } else {
                None
            };
            self.first_iter = iter == 0 && ctl.integ.is_some();
            let noncon = self.load(ctl, init);
            self.first_iter = false;
            if let Some(sb) = s0_before {
                self.jac_check(ctl, init, &sb);
            }
            self.total_iters += 1;
            let t1 = self.timing.then(std::time::Instant::now);
            let solved = self.solve_linear();
            if let (Some(t0), Some(t1)) = (t0, t1) {
                self.t_load += t1 - t0;
                self.t_solve += t1.elapsed();
            }
            solved?;
            if iter >= 2 {
                // Newton is taking a while: make sure it is not dithering
                // in the round-off of the linear solve
                self.refine();
            }
            if iter >= 3 {
                self.break_two_cycle();
            }
            let conv = init == InitMode::Float && noncon == 0 && iter > 0 && self.converged();
            if self.debug_newton {
                let (mut wi, mut wd) = (0, 0.0f64);
                for i in 1..self.x.len() {
                    let d = (self.xnew[i] - self.x[i]).abs();
                    if d > wd {
                        wd = d;
                        wi = i;
                    }
                }
                eprintln!(
                    "newton it={iter} noncon={noncon} maxdelta={wd:e} at {} -> {:e}",
                    self.names[wi], self.xnew[wi]
                );
                if std::env::var_os("TSPICE_DEBUG_MAT").is_some() {
                    for h in 1..self.mat.len() {
                        let (r, c) = self.pattern.position(h - 1);
                        eprintln!(
                            "    M {} {} {:.17e}",
                            self.names[r + 1],
                            self.names[c + 1],
                            self.mat[h]
                        );
                    }
                    for i in 1..self.x.len() {
                        eprintln!("    B {} {:.17e}", self.names[i], self.rhs[i]);
                    }
                }
                if std::env::var_os("TSPICE_DEBUG_X").is_some() {
                    for i in 1..self.x.len() {
                        eprintln!(
                            "    {} {:.17e} -> {:.17e}",
                            self.names[i], self.x[i], self.xnew[i]
                        );
                    }
                }
            }
            if conv && ctl.integ.is_some() {
                // In transient LTspice keeps the point of the last
                // linearization (the device states belong to it), not the
                // final solve (oracle: the chord iteration of a current-
                // limited switch, re/docs/spec/answers.md "Switch current
                // limit")
                return Ok(iter + 1);
            }
            // x <- new iterate; the previous one is kept for the
            // two-cycle check
            std::mem::swap(&mut self.x, &mut self.xnew);
            std::mem::swap(&mut self.xnew, &mut self.cycle_buf);
            if conv {
                return Ok(iter + 1);
            }
            init = InitMode::Float;
        }
        // remember the unknown that moved most in the last iteration
        let (mut wi, mut wd) = (0, 0.0f64);
        for i in 1..self.x.len() {
            let d = (self.xnew[i] - self.x[i]).abs();
            if d > wd {
                wd = d;
                wi = i;
            }
        }
        self.last_trouble = if wi > 0 {
            Some(self.names[wi].clone())
        } else {
            None
        };
        Err(NewtonFail::NoConvergence)
    }

    fn residual(&self) -> Vec<f64> {
        let n = self.x.len();
        let mut y = vec![0.0; n - 1];
        self.pattern.matvec(&self.mat[1..], &self.x[1..], &mut y);
        (0..n - 1).map(|i| y[i] - self.rhs[i + 1]).collect()
    }

    /// Debug aid: print the Jacobian entries that differ from forward
    /// differences of the residual by more than 0.1 % (device states are
    /// reset to `s0_before` for every perturbed load).
    fn jac_check(&mut self, ctl: &NewtonCtl, init: InitMode, s0_before: &[f64]) {
        let mat0 = self.mat.clone();
        let rhs0 = self.rhs.clone();
        let s0_after = self.states.s[0].clone();
        let x0 = self.x.clone();
        let f0 = self.residual();
        let n = self.x.len();
        // analytic Jacobian, dense (debug only)
        let mut jm = vec![0.0; (n - 1) * (n - 1)];
        for (h, &v) in mat0.iter().enumerate().skip(1) {
            let (r, c) = self.pattern.position(h - 1);
            jm[r * (n - 1) + c] += v;
        }
        for j in 1..n {
            let d = 1e-7 * self.x[j].abs().max(1e-3);
            self.states.s[0].copy_from_slice(s0_before);
            self.x.copy_from_slice(&x0);
            self.x[j] += d;
            self.load(ctl, init);
            let f1 = self.residual();
            for i in 0..n - 1 {
                let fd = (f1[i] - f0[i]) / d;
                let jij = jm[i * (n - 1) + j - 1];
                let sc = fd.abs().max(jij.abs());
                if (fd - jij).abs() > 1e-3 * sc && sc > 1e-9 {
                    eprintln!(
                        "JAC row {} col {}: analytic {jij:e} fd {fd:e}",
                        self.names[i + 1],
                        self.names[j]
                    );
                }
            }
        }
        self.x.copy_from_slice(&x0);
        self.states.s[0].copy_from_slice(&s0_after);
        self.mat.copy_from_slice(&mat0);
        self.rhs.copy_from_slice(&rhs0);
    }

    pub fn singular_name(&self, idx: usize) -> String {
        self.names
            .get(idx)
            .cloned()
            .unwrap_or_else(|| format!("#{idx}"))
    }

    fn dc_ctl(&self, use_ic: bool) -> NewtonCtl {
        NewtonCtl {
            max_iter: self.opts.itl1,
            integ: None,
            time: 0.0,
            src_factor: 1.0,
            diag_gmin: 0.0,
            use_ic,
            init_junction: true,
        }
    }

    /// DC operating point through the strategy chain (direct Newton, gmin
    /// stepping, source stepping, pseudo-transient).
    pub fn op(&mut self, use_ic: bool) -> Result<OpMethod, SimError> {
        let mut m = self.op_solve(use_ic)?;
        self.shift_islands();
        // mixed signal: the logic settles against the analog solution;
        // solve again while that changes a digital-to-analog output
        // (`.digital`, docs/spec/digital.md)
        let mut rounds = 0;
        loop {
            if !self.settle_digital() {
                break;
            }
            rounds += 1;
            if rounds > crate::digital::OP_ROUNDS {
                self.warnings.push(
                    "digital: the analog/digital operating point does not settle; \
                     continuing with the last logic state"
                        .into(),
                );
                break;
            }
            m = self.op_solve(use_ic)?;
            self.shift_islands();
        }
        Ok(m)
    }

    /// `topologycheck=0`: the operating point was solved with each leakage
    /// island pinned at one node; move every island by the common offset
    /// that balances the leakage currents into it (with the pin current
    /// gone). Done analytically because the leaks (`C·gfarad`, 1e-21 S for
    /// 1 nF) vanish next to the island's own conductances in the matrix
    /// (oracle, coverage/directives/opt_topologycheck0: `R1 a b 1k`,
    /// `C1 b c 1n`, `R2 c d`, `C2 d 0 3n` with V(a)=1 gives V(c)=V(d)=0.25
    /// for R2 from 1u to 1meg; 1 pA into d gives 2.5e8 V).
    fn shift_islands(&mut self) {
        let k = self.islands.len();
        if k == 0 {
            return;
        }
        let mut a = vec![vec![0.0; k]; k];
        let mut s = vec![0.0; k];
        for (i, isl) in self.islands.iter().enumerate() {
            for &(n, m, g) in &isl.leaks {
                s[i] -= g * (self.x[n] - self.x[m]);
                a[i][i] += g;
                if let Some(j) = self.islands.iter().position(|o| o.nodes.contains(&m)) {
                    a[i][j] -= g;
                }
            }
            for (name, na, nb) in &isl.isrcs {
                let cur = self.dc_value_of(name).unwrap_or(0.0);
                if isl.nodes.contains(nb) {
                    s[i] += cur;
                }
                if isl.nodes.contains(na) {
                    s[i] -= cur;
                }
            }
        }
        // dense Gaussian elimination with partial pivoting (few islands)
        for c in 0..k {
            let p = (c..k)
                .max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))
                .unwrap_or(c);
            if a[p][c] == 0.0 {
                return;
            }
            a.swap(c, p);
            s.swap(c, p);
            for r in c + 1..k {
                let f = a[r][c] / a[c][c];
                if f != 0.0 {
                    for cc in c..k {
                        a[r][cc] -= f * a[c][cc];
                    }
                    s[r] -= f * s[c];
                }
            }
        }
        let mut alpha = vec![0.0; k];
        for r in (0..k).rev() {
            let mut v = s[r];
            for cc in r + 1..k {
                v -= a[r][cc] * alpha[cc];
            }
            alpha[r] = v / a[r][r];
        }
        if alpha.iter().any(|v| !v.is_finite()) {
            return;
        }
        for (isl, al) in self.islands.iter().zip(&alpha) {
            for &n in &isl.nodes {
                self.x[n] += al;
            }
        }
    }

    fn op_solve(&mut self, use_ic: bool) -> Result<OpMethod, SimError> {
        let err = match self.op_chain(use_ic) {
            Ok(m) => return Ok(m),
            Err(e) => e,
        };
        if !matches!(err, SimError::NoConvergence { .. }) {
            return Err(err);
        }
        // before the pseudo-transient, which takes its whole step budget
        // to give up on a loop that oscillates (2.3 s for the 16-unknown
        // bench buck_adev_loop)
        if let Some(m) = self.op_hold_logic(use_ic) {
            return Ok(m);
        }
        // 4. pseudo-transient
        if self.opts.ptrantau > 0.0 {
            self.ichold.ic_active = use_ic;
            let base = self.dc_ctl(use_ic);
            self.x.iter_mut().for_each(|v| *v = 0.0);
            if self.pseudo_transient(&base).is_ok() {
                return Ok(OpMethod::PseudoTransient);
            }
        }
        Err(err)
    }

    /// Last resort for a loop closed through A-device logic with no DC
    /// equilibrium (an error amplifier driving a PWM comparator whose ramp
    /// is at its start value: switch on pulls the amplifier to one clamp,
    /// which turns the switch off, and so on). Newton then cycles between
    /// the two logic states. The logic is decided at the zero solution,
    /// held while the analog part is solved, decided again at that
    /// solution, and so on until the logic agrees with its solution (a
    /// genuine operating point) or a logic state repeats; then the last
    /// solution is kept and the transient starts from it, with a warning.
    /// LTspice reports an operating point for such a loop as well
    /// (bench/circuits/power/buck_adev_loop: Direct Newton, the switch on
    /// and V(out) = 11.88 V; the comparator turns off at the first step).
    fn op_hold_logic(&mut self, use_ic: bool) -> Option<OpMethod> {
        const ROUNDS: usize = 8;
        let x0 = vec![0.0; self.x.len()];
        self.x.copy_from_slice(&x0);
        self.states.s[0].iter_mut().for_each(|v| *v = 0.0);
        let mut seen: Vec<Vec<f64>> = Vec::new();
        let mut last: Option<(Vec<f64>, Vec<f64>, OpMethod)> = None;
        let mut result = None;
        for _ in 0..ROUNDS {
            let mut held = Vec::new();
            {
                let x = std::mem::take(&mut self.x);
                for g in self.groups.iter_mut() {
                    held.extend(g.hold_logic(Some(&x), &self.states));
                }
                self.x = x;
            }
            if held.is_empty() {
                break;
            }
            if let Some((x, _, m)) = &last
                && seen.last() == Some(&held)
            {
                // the logic agrees with its solution
                self.x.copy_from_slice(x);
                result = Some(*m);
                break;
            }
            if seen.contains(&held) {
                // the logic cycles: keep the last solution
                if let Some((x, st, m)) = last.take() {
                    self.x.copy_from_slice(&x);
                    self.states.s[0].copy_from_slice(&st);
                    self.warnings.push(
                        "operating point: the logic of the A-devices has no consistent state \
                         (a loop with no DC equilibrium); starting from the last solution"
                            .into(),
                    );
                    result = Some(m);
                }
                break;
            }
            seen.push(held);
            match self.op_chain(use_ic) {
                Ok(m) => last = Some((self.x.clone(), self.states.s[0].clone(), m)),
                Err(_) => break,
            }
        }
        // release: the transient decides from the held levels on (they are
        // the levels of the last load)
        let x = std::mem::take(&mut self.x);
        for g in self.groups.iter_mut() {
            g.hold_logic(None, &self.states);
        }
        self.x = x;
        result
    }

    /// Direct Newton, gmin stepping and source stepping (after `.nodeset`
    /// and B-source `ic=` handling).
    fn op_chain(&mut self, use_ic: bool) -> Result<OpMethod, SimError> {
        self.ichold.ic_active = use_ic;
        let base = self.dc_ctl(use_ic);
        // .nodeset: one solve with the nodes held, then release.
        // The device states (junction voltages used for limiting) of that
        // solve are kept as well, or limiting would restart every junction
        // from 0 V and lose the hint (a symmetric latch would settle in its
        // metastable point).
        //
        // The hint is released gradually (the hold's series resistance
        // raised a decade at a time) so that the solution stays on the
        // branch the hint selected, as LTspice does for bistable circuits
        // (oracle, ic/nodeset_latch).
        let (x0, st0) = if self.ichold.has_nodesets() {
            self.x.iter_mut().for_each(|v| *v = 0.0);
            self.ichold.nodeset_active = true;
            self.ichold.nodeset_r = 0.0;
            let mut r = self.newton(&base);
            if r.is_ok() {
                let cont = NewtonCtl {
                    init_junction: false,
                    ..base
                };
                for k in 0..=12 {
                    let keep_x = self.x.clone();
                    let keep_st = self.states.s[0].clone();
                    self.ichold.nodeset_r = 10f64.powi(k);
                    if self.newton(&cont).is_err() {
                        self.x.copy_from_slice(&keep_x);
                        self.states.s[0].copy_from_slice(&keep_st);
                        break;
                    }
                }
                r = Ok(0);
            }
            self.ichold.nodeset_active = false;
            if r.is_ok() {
                (self.x.clone(), Some(self.states.s[0].clone()))
            } else {
                (vec![0.0; self.x.len()], None)
            }
        } else {
            (vec![0.0; self.x.len()], None)
        };
        let mut last_fail = NewtonFail::NoConvergence;
        // 0. B-source `ic=` forces the output at the operating point, except
        // when the circuit is zero without it: LTspice then reports the OP
        // "found by inspection" and everything is 0 (oracle,
        // coverage/elements/b_ic_ddt)
        let mut forced = false;
        for g in self.groups.iter_mut() {
            forced |= g.suspend_ics(true);
        }
        if forced && !self.opts.noopiter && !self.no_inspection && st0.is_none() {
            self.x.copy_from_slice(&x0);
            self.states.s[0].iter_mut().for_each(|v| *v = 0.0);
            let zero = self.newton(&base).is_ok() && self.x.iter().all(|v| v.abs() < 1e-24);
            for g in self.groups.iter_mut() {
                g.suspend_ics(false);
            }
            if zero {
                return Ok(OpMethod::Inspection);
            }
        } else {
            for g in self.groups.iter_mut() {
                g.suspend_ics(false);
            }
        }
        // 1. direct Newton
        if !self.opts.noopiter {
            self.x.copy_from_slice(&x0);
            let ctl = match &st0 {
                Some(st) => {
                    self.states.s[0].copy_from_slice(st);
                    NewtonCtl {
                        init_junction: false,
                        ..base
                    }
                }
                None => {
                    self.states.s[0].iter_mut().for_each(|v| *v = 0.0);
                    base
                }
            };
            match self.newton(&ctl) {
                Ok(_) => {
                    return Ok(
                        if !self.no_inspection && self.x.iter().all(|v| v.abs() < 1e-24) {
                            OpMethod::Inspection
                        } else {
                            OpMethod::DirectNewton
                        },
                    );
                }
                Err(e) => last_fail = e,
            }
        }
        // 2. gmin stepping
        if self.opts.gminsteps > 0 {
            self.x.copy_from_slice(&x0);
            if self.gmin_stepping(&base).is_ok() {
                return Ok(OpMethod::GminStepping);
            }
        }
        // 3. source stepping
        if self.opts.srcsteps > 0 {
            self.x.iter_mut().for_each(|v| *v = 0.0);
            if self.source_stepping(&base).is_ok() {
                return Ok(OpMethod::SourceStepping);
            }
        }
        // 4. pseudo-transient: see `op_solve`
        Err(match last_fail {
            NewtonFail::Singular(i) => SimError::Singular {
                node: self.singular_name(i),
            },
            _ => SimError::NoConvergence {
                analysis: "operating point".into(),
                detail:
                    "direct Newton, gmin stepping, source stepping and pseudo-transient all failed"
                        .into(),
            },
        })
    }

    fn gmin_stepping(&mut self, base: &NewtonCtl) -> Result<(), NewtonFail> {
        self.gmin_homotopy(base, true)
    }

    /// Gmin stepping at a transient time point (`base` carries the
    /// integration): a diagonal conductance from 10 mS down to zero pulls
    /// the iterate off a branch that has ended. Used when Newton cannot
    /// find the solution past a fold of a bistable circuit (a comparator
    /// with positive feedback whose state has ceased to exist): no step,
    /// however short, has a solution near the old state.
    pub fn gmin_stepping_tran(&mut self, base: &NewtonCtl) -> Result<(), NewtonFail> {
        self.gmin_homotopy(base, false)
    }

    fn gmin_homotopy(&mut self, base: &NewtonCtl, junction: bool) -> Result<(), NewtonFail> {
        let target = self.p.gmin.max(1e-15);
        let mut g = 1e-2f64;
        let mut factor = 10.0f64;
        let mut first = true;
        let mut good_x = self.x.clone();
        let mut good_st = self.states.s[0].clone();
        let mut steps = 0;
        loop {
            steps += 1;
            if steps > 500 {
                return Err(NewtonFail::NoConvergence);
            }
            let ctl = NewtonCtl {
                diag_gmin: g,
                init_junction: first && junction,
                ..*base
            };
            match self.newton(&ctl) {
                Ok(_) => {
                    first = false;
                    good_x.copy_from_slice(&self.x);
                    good_st.copy_from_slice(&self.states.s[0]);
                    if g <= target {
                        break;
                    }
                    factor = (factor * 2.0).min(10.0);
                    g = (g / factor).max(target * 0.999);
                    if g < target {
                        g = target;
                    }
                }
                Err(_) => {
                    if first {
                        g *= 10.0;
                        if g > 1.0 {
                            return Err(NewtonFail::NoConvergence);
                        }
                        continue;
                    }
                    self.x.copy_from_slice(&good_x);
                    self.states.s[0].copy_from_slice(&good_st);
                    let gprev = g * factor;
                    factor = factor.sqrt();
                    if factor < 1.0 + 1e-4 {
                        return Err(NewtonFail::NoConvergence);
                    }
                    g = gprev / factor;
                }
            }
        }
        let ctl = NewtonCtl {
            diag_gmin: 0.0,
            init_junction: false,
            ..*base
        };
        self.newton(&ctl).map(|_| ())
    }

    fn source_stepping(&mut self, base: &NewtonCtl) -> Result<(), NewtonFail> {
        let mut s = 0.0f64;
        let ctl0 = NewtonCtl {
            src_factor: 0.0,
            ..*base
        };
        self.newton(&ctl0)?;
        let mut good_x = self.x.clone();
        let mut good_st = self.states.s[0].clone();
        let mut ds = 1.0 / (self.opts.srcsteps.max(1) as f64);
        let mut steps = 0;
        let mut long_tries = 0;
        while s < 1.0 {
            steps += 1;
            if steps > 2000 {
                return Err(NewtonFail::NoConvergence);
            }
            let st = (s + ds).min(1.0);
            let ctl = NewtonCtl {
                src_factor: st,
                init_junction: false,
                ..*base
            };
            match self.newton(&ctl) {
                Ok(it) => {
                    s = st;
                    good_x.copy_from_slice(&self.x);
                    good_st.copy_from_slice(&self.states.s[0]);
                    if it < 10 {
                        ds *= 2.0;
                    }
                }
                Err(_) => {
                    self.x.copy_from_slice(&good_x);
                    self.states.s[0].copy_from_slice(&good_st);
                    ds /= 4.0;
                    if ds < 1e-7 {
                        // A step that cannot be made shorter is a
                        // discontinuity: logic thresholds that every gate
                        // of a chain crosses at the same source level (the
                        // inputs are fractions of the supply). Newton then
                        // settles the chain one gate per iteration or two,
                        // so give that step a much larger iteration budget
                        // before giving up (100-stage 74LVC1G04 chain;
                        // LTspice: "Source stepping succeeded").
                        let long = NewtonCtl {
                            src_factor: st,
                            init_junction: false,
                            max_iter: base.max_iter.max(100) * 20,
                            ..*base
                        };
                        long_tries += 1;
                        if long_tries <= 4 && self.newton(&long).is_ok() {
                            s = st;
                            good_x.copy_from_slice(&self.x);
                            good_st.copy_from_slice(&self.states.s[0]);
                            ds = 1.0 / (self.opts.srcsteps.max(1) as f64);
                            continue;
                        }
                        return Err(NewtonFail::NoConvergence);
                    }
                }
            }
        }
        Ok(())
    }

    /// Pseudo-transient: ramp the sources with time constant `ptrantau`
    /// while every node sees a small capacitance to ground, integrating with
    /// backward Euler until the solution settles.
    fn pseudo_transient(&mut self, base: &NewtonCtl) -> Result<(), NewtonFail> {
        let tau = self.opts.ptrantau;
        let cnode = 1e-9;
        let mut t = 0.0;
        let mut h = tau / 100.0;
        let tmax = if self.opts.ptranmax > 0.0 {
            self.opts.ptranmax
        } else {
            tau * 1e4
        };
        let mut xprev = self.x.clone();
        let mut steps = 0;
        while t < tmax {
            steps += 1;
            if steps > 100_000 {
                return Err(NewtonFail::NoConvergence);
            }
            let tn = t + h;
            let sf = 1.0 - (-tn / tau).exp();
            let ctl = NewtonCtl {
                src_factor: sf,
                diag_gmin: cnode / h,
                init_junction: false,
                ..*base
            };
            // node capacitors as gmin with history current: emulate by
            // starting from xprev and adding cnode/h * xprev on the RHS
            let ok = {
                let mut ok = Err(NewtonFail::NoConvergence);
                let mut init = InitMode::Float;
                for iter in 0..base.max_iter {
                    let noncon = self.load(&ctl, init);
                    for (k, &hd) in self.node_diag.iter().enumerate() {
                        let _ = hd;
                        let i = k + 1;
                        if self.kinds[i] == UnknownKind::Voltage {
                            self.rhs[i] += cnode / h * xprev[i];
                        }
                    }
                    self.solve_linear()?;
                    let conv = noncon == 0 && iter > 0 && self.converged();
                    std::mem::swap(&mut self.x, &mut self.xnew);
                    if conv {
                        ok = Ok(());
                        break;
                    }
                    init = InitMode::Float;
                }
                ok
            };
            match ok {
                Ok(()) => {
                    let dmax = self
                        .x
                        .iter()
                        .zip(&xprev)
                        .map(|(a, b)| (a - b).abs())
                        .fold(0.0, f64::max);
                    t = tn;
                    xprev.copy_from_slice(&self.x);
                    h = (h * 1.5).min(tau * 10.0);
                    if sf > 1.0 - 1e-9 && dmax < self.p.vntol {
                        break;
                    }
                }
                Err(_) => {
                    self.x.copy_from_slice(&xprev);
                    h /= 4.0;
                    if h < tau * 1e-9 {
                        return Err(NewtonFail::NoConvergence);
                    }
                }
            }
        }
        let ctl = NewtonCtl {
            init_junction: false,
            ..*base
        };
        self.newton(&ctl).map(|_| ())
    }

    /// One extra load at the converged solution so devices hold a
    /// linearization (and charges) consistent with `x`.
    pub fn final_load(&mut self, ctl: &NewtonCtl) {
        let _ = self.load(ctl, InitMode::Float);
    }

    pub fn load_ac(&mut self, omega: f64, mat: &mut [Complex64], rhs: &mut [Complex64]) {
        mat.iter_mut().for_each(|v| *v = Complex64::new(0.0, 0.0));
        rhs.iter_mut().for_each(|v| *v = Complex64::new(0.0, 0.0));
        let mut c = AcCtx {
            mat,
            rhs,
            x: &self.x,
            st: &self.states,
            omega,
            p: &self.p,
        };
        for g in self.groups.iter_mut() {
            g.load_ac(&mut c);
        }
        self.ichold.load_ac_diag(c.mat);
        if self.opts.gshunt > 0.0 {
            for &h in &self.node_diag {
                c.mat[h].re += self.opts.gshunt;
            }
        }
        // no gfloat in .ac (oracle: library/XTAL4 matches to 5e-11 without
        // it, 17% off with it), except on nodes with no path to ground at
        // all, which would make the matrix singular
        for &h in &self.float_diag_ac {
            c.mat[h].re += self.gfloat;
        }
        c.mat[0] = Complex64::new(0.0, 0.0);
        c.rhs[0] = Complex64::new(0.0, 0.0);
    }

    /// Largest step allowed by device LTE / events for the candidate
    /// point, and whether a device demands that the step be rejected.
    pub fn trunc(&self, integ: Integ, hmin: f64, time: f64, xprev: &[f64]) -> (f64, bool) {
        let c = TruncCtx {
            st: &self.states,
            integ,
            p: &self.p,
            hmin,
            time,
            reject: std::cell::Cell::new(false),
            event: std::cell::Cell::new(false),
        };
        let mut dt = f64::INFINITY;
        let mut dt_event = f64::INFINITY;
        for g in &self.groups {
            let had = c.event.get();
            c.event.set(false);
            let d = g.trunc(&c, &self.x, xprev);
            if c.event.get() {
                dt_event = dt_event.min(d);
            }
            c.event.set(had || c.event.get());
            dt = dt.min(d);
        }
        if c.event.get() {
            dt = dt_event;
        }
        (dt, c.reject.get())
    }

    pub fn next_breakpoint(&self, t: f64) -> f64 {
        self.groups
            .iter()
            .map(|g| g.next_breakpoint(t))
            .fold(f64::INFINITY, f64::min)
    }

    /// Noise generators of all devices at the operating point.
    pub fn noise_sources(&self, freq: f64, out: &mut Vec<crate::ctx::NoiseSrc>) {
        let c = crate::ctx::NoiseCtx {
            x: &self.x,
            st: &self.states,
            p: &self.p,
            freq,
        };
        for g in &self.groups {
            g.noise(&c, out);
        }
    }

    /// Time-dependent step cap of all devices.
    pub fn max_step_at(&self, t: f64) -> f64 {
        self.groups
            .iter()
            .map(|g| g.max_step_at(t))
            .fold(f64::INFINITY, f64::min)
    }

    /// Largest next step after the accepted point `t` (source waveforms).
    pub fn step_hint(&self, t: f64) -> f64 {
        self.groups
            .iter()
            .map(|g| g.step_hint(t))
            .fold(f64::INFINITY, f64::min)
    }

    /// See [`DeviceGroup::trip_trial`].
    pub fn trip_trial(&self, h: f64) -> bool {
        self.groups.iter().any(|g| g.trip_trial(&self.x, h))
    }

    /// See [`DeviceGroup::trip_plan`].
    pub fn trip_plan(&self, intent: f64, h_prev: f64) -> f64 {
        self.groups
            .iter()
            .map(|g| g.trip_plan(intent, h_prev))
            .find(|t| t.is_finite())
            .unwrap_or(f64::INFINITY)
    }

    pub fn next_corner(&self, t: f64) -> f64 {
        self.groups
            .iter()
            .map(|g| g.next_corner(t))
            .fold(f64::INFINITY, f64::min)
    }

    pub fn next_landing(&self, t: f64) -> f64 {
        self.groups
            .iter()
            .map(|g| g.next_landing(t))
            .fold(f64::INFINITY, f64::min)
    }

    pub fn outputs(&self) -> Vec<OutVar> {
        let mut v = Vec::new();
        for g in &self.groups {
            g.outputs(&mut v);
        }
        v
    }

    pub fn eval_outputs(&self, out: &mut Vec<f64>) {
        for g in &self.groups {
            g.eval_outputs(&self.x, &self.states, out);
        }
    }
}

impl InductorGroup {
    /// Set the initial current of an inductor (`.ic I(L)=...`).
    pub fn set_ic(&mut self, name: &str, i: f64) -> bool {
        self.set_ic_impl(name, i)
    }
}

/// Pin conductance (S) that holds a leakage island during DC solves.
const ISLAND_PIN: f64 = 1.0;

/// With `topologycheck=0`, a group of nodes with no DC path to ground that
/// is held only by capacitor leakage (`C·gfarad`), and whose elements do
/// not care about a common offset (R, C, V, I): DC solves pin it at its
/// first node, and [`Engine::op`] then shifts it to the leakage balance.
#[derive(Debug, Clone)]
struct Island {
    nodes: Vec<usize>,
    /// Matrix handle of the pinned node's diagonal.
    pin: usize,
    /// Leaks across the island boundary: (inside node, other node, S).
    leaks: Vec<(usize, usize, f64)>,
    /// Independent current sources across the boundary: (name, n+, n-).
    isrcs: Vec<(String, usize, usize)>,
}

/// The islands of `groups` the offset correction can handle: every element
/// touching one is a resistor, capacitor (no Lser), independent voltage
/// source or independent current source, at least one capacitor leak
/// crosses its boundary, and no behavioral expression anywhere could read
/// its absolute voltage.
fn leak_islands(
    elements: &[tspice_netlist::circuit::Element],
    groups: &[Vec<usize>],
    leaks: &[(String, usize, usize, f64)],
    n_nodes: usize,
) -> Vec<Island> {
    if groups.is_empty()
        || elements
            .iter()
            .any(|e| e.kind == ElementKind::Behavioral || !e.exprs.is_empty())
    {
        return Vec::new();
    }
    let mut of = vec![usize::MAX; n_nodes];
    for (i, g) in groups.iter().enumerate() {
        for &n in g {
            of[n] = i;
        }
    }
    let island_of = |n: usize| of.get(n).copied().filter(|&i| i != usize::MAX);
    let mut ok = vec![true; groups.len()];
    let mut isrcs: Vec<Vec<(String, usize, usize)>> = vec![Vec::new(); groups.len()];
    for e in elements {
        let touched: Vec<usize> = e
            .nodes
            .iter()
            .filter_map(|&n| island_of(n as usize))
            .collect();
        if touched.is_empty() {
            continue;
        }
        let fine = match e.kind {
            ElementKind::Resistor | ElementKind::VoltageSource => true,
            ElementKind::Capacitor => !e.params.get("lser").is_some_and(|l| *l > 0.0),
            ElementKind::CurrentSource => {
                !e.flags.iter().any(|f| f.eq_ignore_ascii_case("load")) && e.nodes.len() == 2
            }
            _ => false,
        };
        if !fine {
            for i in touched {
                ok[i] = false;
            }
            continue;
        }
        if e.kind == ElementKind::CurrentSource {
            let (a, b) = (e.nodes[0] as usize, e.nodes[1] as usize);
            for i in [island_of(a), island_of(b)].into_iter().flatten() {
                if island_of(a) != island_of(b) {
                    isrcs[i].push((e.name.clone(), a, b));
                }
            }
        }
    }
    let mut out = Vec::new();
    for (i, g) in groups.iter().enumerate() {
        if !ok[i] {
            continue;
        }
        let mut lk = Vec::new();
        for (_, a, b, gl) in leaks {
            let (ia, ib) = (island_of(*a), island_of(*b));
            if ia == ib || *gl <= 0.0 {
                continue;
            }
            if ia == Some(i) {
                lk.push((*a, *b, *gl));
            } else if ib == Some(i) {
                lk.push((*b, *a, *gl));
            }
        }
        if lk.is_empty() {
            continue;
        }
        out.push(Island {
            nodes: g.clone(),
            pin: 0,
            leaks: lk,
            isrcs: std::mem::take(&mut isrcs[i]),
        });
    }
    out
}

/// Analog nodes that an analog element connects to and that also name a
/// `.digital` net (and aren't the analog side of a bridge), with the
/// elements on each, in node order.
fn mixed_nets(
    ckt: &FlatCircuit,
    elements: &[tspice_netlist::circuit::Element],
) -> Vec<(String, Vec<String>)> {
    use tspice_netlist::circuit::DigitalPin;
    if ckt.digital.is_empty() {
        return Vec::new();
    }
    let mut nets: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let mut bridge = std::collections::HashSet::new();
    for i in &ckt.digital.insts {
        for p in &i.pins {
            match p {
                DigitalPin::Net(n) => nets.extend(n.iter().map(String::as_str)),
                DigitalPin::Node(n) => {
                    bridge.insert(*n as usize);
                }
            }
        }
    }
    let mut on: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for e in elements {
        for &x in &e.nodes {
            let x = x as usize;
            if x == 0 || x >= ckt.nodes.len() || bridge.contains(&x) {
                continue;
            }
            if nets.contains(ckt.nodes[x].as_str()) {
                let v = on.entry(x).or_default();
                if !v.contains(&e.name) {
                    v.push(e.name.clone());
                }
            }
        }
    }
    on.into_iter()
        .map(|(n, els)| (ckt.nodes[n].clone(), els))
        .collect()
}
