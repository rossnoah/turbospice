//! Flattening: instances, node naming, model resolution, behavioral
//! expressions.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};

use tspice_expr::{Expr, Profile, UserFunc, Value, fold, is_builtin};

use crate::ast::*;
use crate::circuit::{Element, ElementKind, FlatCircuit, Model, NodeId};
use crate::diag::{DiagCode, Diagnostic};
use crate::source::{SourceMap, Span};

use super::ElabOptions;
use super::frame::{Frame, describe};
use super::load::{Scope, SubcktEntry};

/// One level of the instance hierarchy being flattened.
pub(crate) struct Inst<'s, 'f> {
    /// Lower-case instance path (`x1:x2`), empty at top level.
    pub path: String,
    /// Port name -> flat node name.
    pub ports: HashMap<String, String>,
    /// Lexical chain of definition scopes, innermost last.
    pub chain: Vec<&'s Scope>,
    pub frame: &'f Frame<'f>,
    /// Parameter frame of each `chain` level (the last is `frame`). A
    /// subcircuit's frame is a child of the frame where it is defined:
    /// LTspice scopes `.param` lexically (oracle,
    /// coverage/directives/subckt_param_scope).
    pub frames: Vec<&'f Frame<'f>>,
    pub depth: usize,
}

impl Inst<'_, '_> {
    /// Hierarchical (lower-case) name for a local element/device name.
    pub fn flat(&self, local: &str) -> String {
        let f = fold(local);
        if self.path.is_empty() {
            f
        } else {
            format!("{}:{f}", self.path)
        }
    }
}

pub(crate) struct Builder<'s> {
    pub opts: &'s ElabOptions,
    pub sources: &'s SourceMap,
    pub globals: HashSet<String>,
    pub c: FlatCircuit,
    node_ids: HashMap<String, NodeId>,
    names: HashMap<String, Span>,
    models_done: HashSet<String>,
    pub tstop: Option<f64>,
    pub allow_ambiguous: bool,
    pub source_overrides: HashMap<String, f64>,
    pub model_overrides: Vec<(String, String, f64)>,
    pub sink: &'s RefCell<Vec<Diagnostic>>,
    /// Pins of every subcircuit instance: (instance path, pin, outer node,
    /// inner node). Inner nodes are temporary and removed by
    /// [`Builder::collapse_pins`].
    pins: Vec<(String, String, NodeId, NodeId)>,
    /// Symbol pin names (`;§pnba`) by (instance path, pin).
    pin_alias: HashMap<(String, String), String>,
}

/// Model types acceptable for each element letter.
pub(crate) fn model_types(letter: char) -> &'static [&'static str] {
    match letter {
        'd' => &["d"],
        'q' => &["npn", "pnp", "lpnp", "lnpn"],
        'j' => &["njf", "pjf"],
        'm' => &["nmos", "pmos", "vdmos", "nvdmos", "pvdmos"],
        'z' => &["nmf", "pmf", "nigbt", "pigbt"],
        's' => &["sw", "vswitch"],
        'w' => &["csw", "iswitch"],
        'o' => &["ltra"],
        'u' => &["urc"],
        'y' => &["txl"],
        'p' => &["cpl"],
        'r' => &["res", "r"],
        'c' => &["cap", "c"],
        'l' => &["ind", "l", "core"],
        _ => &[],
    }
}

impl<'s> Builder<'s> {
    pub fn new(
        opts: &'s ElabOptions,
        sources: &'s SourceMap,
        sink: &'s RefCell<Vec<Diagnostic>>,
    ) -> Self {
        let mut c = FlatCircuit {
            nodes: vec!["0".into()],
            ..Default::default()
        };
        c.temp = 27.0;
        let mut node_ids = HashMap::new();
        node_ids.insert("0".to_string(), 0);
        Builder {
            opts,
            sources,
            globals: HashSet::new(),
            c,
            node_ids,
            names: HashMap::new(),
            models_done: HashSet::new(),
            tstop: None,
            allow_ambiguous: false,
            source_overrides: HashMap::new(),
            model_overrides: Vec::new(),
            sink,
            pins: Vec::new(),
            pin_alias: HashMap::new(),
        }
    }

    pub fn error(&self, code: DiagCode, msg: impl Into<String>, span: Span) {
        self.sink
            .borrow_mut()
            .push(Diagnostic::error(code, msg, Some(span)));
    }

    pub fn warn(&self, code: DiagCode, msg: impl Into<String>, span: Span) {
        self.sink
            .borrow_mut()
            .push(Diagnostic::warning(code, msg, Some(span)));
    }

    /// Node id for a flat node name (created on first use).
    pub fn node_id(&mut self, flat: &str) -> NodeId {
        if let Some(&id) = self.node_ids.get(flat) {
            return id;
        }
        let id = self.c.nodes.len() as NodeId;
        self.c.nodes.push(flat.to_string());
        self.node_ids.insert(flat.to_string(), id);
        id
    }

    /// Map a local node name to its flat name.
    pub fn flat_node(&self, inst: &Inst, local: &str) -> String {
        let f = fold(local);
        if f == "0" {
            return "0".into();
        }
        if self.globals.contains(&f) || f.starts_with("$g_") {
            return f;
        }
        // A port named `gnd` is a real port (oracle: its pin current flows).
        if let Some(m) = inst.ports.get(&f) {
            return m.clone();
        }
        if f == "gnd" {
            return "0".into();
        }
        if inst.path.is_empty() {
            f
        } else {
            format!("{}:{f}", inst.path)
        }
    }

    /// Node argument -> node id. `{expr}` node names evaluate to text.
    pub fn node(&mut self, inst: &Inst, a: &Arg) -> Option<NodeId> {
        let local = match &a.kind {
            ArgKind::Word(w) => w.clone(),
            ArgKind::Expr(_) | ArgKind::Str(_) => inst.frame.text(a).ok()?,
            _ => {
                self.error(DiagCode::Syntax, "Expected node name here.", a.span);
                return None;
            }
        };
        let flat = self.flat_node(inst, &local);
        Some(self.node_id(&flat))
    }

    /// Register an element, checking for duplicate names.
    pub fn push(&mut self, el: Element, display: String, span: Span) {
        if let Some(prev) = self.names.get(&el.name) {
            self.sink.borrow_mut().push(
                Diagnostic::error(
                    DiagCode::Duplicate,
                    "Instance with that name already defined.",
                    Some(span),
                )
                .note("previous definition", Some(*prev)),
            );
            return;
        }
        self.names.insert(el.name.clone(), span);
        self.c.display_names.insert(el.name.clone(), display);
        self.c.elements.push(el);
    }

    /// Instantiate every element of the innermost scope of `inst`.
    pub fn instantiate(&mut self, inst: &Inst<'s, '_>) {
        let scope = *inst.chain.last().unwrap();
        for (el, span) in &scope.elements {
            if el.letter == 'x' {
                self.subckt_instance(inst, el, *span);
            } else {
                super::devices::element(self, inst, el, *span);
            }
        }
        let mut machines = 0;
        for s in &scope.inits {
            if matches!(s.kind, StmtKind::Machine(_)) {
                machines += 1;
                super::machine::subckt_machine(self, inst, s, machines);
            } else if matches!(s.kind, StmtKind::Digital(_)) {
                super::digital::subckt_block(self, inst, s);
            } else {
                self.subckt_init(inst, s);
            }
        }
    }

    /// A `.ic`/`.nodeset` line of a subcircuit body, for one instance.
    fn subckt_init(&mut self, inst: &Inst<'s, '_>, s: &Stmt) {
        use crate::circuit::InitialCondition;
        let (StmtKind::Ic(items) | StmtKind::Nodeset(items)) = &s.kind else {
            return;
        };
        let is_ic = matches!(s.kind, StmtKind::Ic(_));
        for it in items {
            let Ok(v) = inst.frame.num(&it.value) else {
                continue;
            };
            let node = |b: &mut Self, n: &str| {
                let f = b.flat_node(inst, n);
                b.node_id(&f)
            };
            match &it.target {
                IcTarget::Voltage(n, None) => {
                    let id = node(self, n);
                    if is_ic {
                        self.c.ics.push(InitialCondition::NodeVoltage(id, v));
                    } else {
                        self.c.nodesets.push((id, v));
                    }
                }
                IcTarget::Voltage(n, Some(r)) if is_ic => {
                    let (a, r) = (node(self, n), node(self, r));
                    self.c.ics.push(InitialCondition::NodeVoltageDiff(a, r, v));
                }
                IcTarget::Current(l) if is_ic => self
                    .c
                    .ics
                    .push(InitialCondition::InductorCurrent(inst.flat(l), v)),
                _ => self.warn(
                    DiagCode::Unsupported,
                    ".nodeset only accepts V(node)",
                    it.span,
                ),
            }
        }
    }

    pub fn find_subckt(&self, inst: &Inst<'s, '_>, name: &str) -> Option<(usize, &'s SubcktEntry)> {
        for (lvl, sc) in inst.chain.iter().enumerate().rev() {
            if let Some(e) = sc.subckts.get(name) {
                return Some((lvl, e.as_ref()));
            }
        }
        None
    }

    fn subckt_instance(&mut self, inst: &Inst<'s, '_>, el: &ElementStmt, span: Span) {
        // Positional args: nodes..., subckt name; then name=value overrides.
        let mut pos: Vec<&Arg> = Vec::new();
        let mut named: Vec<(&str, &Arg)> = Vec::new();
        let mut after_params = false;
        for a in &el.args {
            match &a.kind {
                ArgKind::Assign { key, value } => named.push((key.as_str(), value)),
                ArgKind::Word(w) if fold(w) == "params:" => after_params = true,
                _ if after_params => {
                    self.error(
                        DiagCode::Syntax,
                        "Expected name=value after params:",
                        a.span,
                    );
                }
                _ => pos.push(a),
            }
        }
        let Some(name_arg) = pos.pop() else {
            self.error(
                DiagCode::Syntax,
                format!("{}: missing subcircuit name", el.name),
                el.name_span,
            );
            return;
        };
        let Ok(sub_name) = inst.frame.text(name_arg) else {
            return;
        };
        let sub_name = fold(&sub_name);
        let Some((lvl, sub)) = self.find_subckt(inst, &sub_name) else {
            self.error(
                DiagCode::UndefinedSubckt,
                format!("Unknown subcircuit called in: {} (`{sub_name}`)", el.name),
                name_arg.span,
            );
            return;
        };
        if pos.len() != sub.ports.len() {
            self.sink.borrow_mut().push(
                Diagnostic::error(
                    DiagCode::NodeCount,
                    format!(
                        "Number of nodes ({}) does not match number of pins ({}) of sub-circuit \"{}\".",
                        pos.len(),
                        sub.ports.len(),
                        sub.name
                    ),
                    Some(span),
                )
                .note(format!(".subckt {} defined here", sub.name), Some(sub.span)),
            );
            return;
        }
        if inst.depth > 100 {
            self.error(
                DiagCode::Other,
                format!(
                    "Subcircuit nesting too deep (recursive subcircuit `{}`?)",
                    sub.name
                ),
                span,
            );
            return;
        }
        let child_path = inst.flat(crate::circuit::strip_section_sign(&el.name));
        let aliases = pin_names(self.sources, span);
        let mut ports = HashMap::new();
        for (k, ((pname, _), a)) in sub.ports.iter().zip(&pos).enumerate() {
            let local = match &a.kind {
                ArgKind::Word(w) => w.clone(),
                _ => match inst.frame.text(a) {
                    Ok(t) => t,
                    Err(()) => return,
                },
            };
            let flat = self.flat_node(inst, &local);
            let outer = self.node_id(&flat);
            // Every pin gets its own temporary inner node so that element
            // terminals can be attributed to it (see collapse_pins).
            let pin = fold(pname);
            if let Some(a) = aliases.get(k).filter(|a| !a.is_empty()) {
                self.pin_alias
                    .insert((child_path.clone(), pin.clone()), a.clone());
            }
            if let std::collections::hash_map::Entry::Occupied(mut e) = ports.entry(pin.clone()) {
                e.insert(flat);
                continue;
            }
            let inner_name = format!("{child_path}:{pin}");
            let inner = self.node_id(&inner_name);
            self.pins
                .push((child_path.clone(), pin.clone(), outer, inner));
            ports.insert(pin, inner_name);
        }
        // Child frame: instance values > params: defaults > local .param;
        // its parent is the frame of the scope that defines the subcircuit.
        let mut frame = inst.frames[lvl].child();
        for (k, v) in named {
            if let Ok(val) = inst.frame.eval_arg(v, v.span) {
                frame.values.insert(k.to_string(), val);
            }
        }
        for p in &sub.scope.params {
            frame.defs.insert(p.name.clone(), (p.value.clone(), p.span));
        }
        for p in &sub.params {
            frame.defs.insert(p.name.clone(), (p.value.clone(), p.span));
        }
        for (f, fspan) in &sub.scope.funcs {
            if let Some(uf) = user_func(f, *fspan, self) {
                frame.funcs.insert(uf.name.clone(), uf);
            }
        }
        let mut chain: Vec<&'s Scope> = inst.chain[..=lvl].to_vec();
        chain.push(&sub.scope);
        let mut frames: Vec<&Frame> = inst.frames[..=lvl].to_vec();
        frames.push(&frame);
        let child = Inst {
            path: child_path,
            ports,
            chain,
            frame: &frame,
            frames,
            depth: inst.depth + 1,
        };
        self.instantiate(&child);
    }

    /// Replace the temporary inner pin nodes by the nodes they connect to,
    /// recording which element terminals went through which pin
    /// (`FlatCircuit::subckt_pins`), and renumber the nodes.
    pub fn collapse_pins(&mut self) {
        use crate::circuit::{Analysis, InitialCondition, OutputVar, SubcktPin};
        if self.pins.is_empty() {
            return;
        }
        let n = self.c.nodes.len();
        // inner node -> pin index
        let mut pin_of: Vec<Option<usize>> = vec![None; n];
        for (k, p) in self.pins.iter().enumerate() {
            pin_of[p.3 as usize] = Some(k);
        }
        // final (real) node for every node
        let resolve = |mut id: NodeId| -> NodeId {
            while let Some(k) = pin_of[id as usize] {
                id = self.pins[k].2;
            }
            id
        };
        let real: Vec<NodeId> = (0..n as NodeId).map(resolve).collect();
        let mut pins: Vec<SubcktPin> = self
            .pins
            .iter()
            .map(|(inst, pin, _, _)| SubcktPin {
                instance: inst.clone(),
                pin: pin.clone(),
                node: 0,
                terminals: Vec::new(),
                alias: self.pin_alias.get(&(inst.clone(), pin.clone())).cloned(),
            })
            .collect();
        for (ei, e) in self.c.elements.iter().enumerate() {
            for (ti, &nd) in e.nodes.iter().enumerate() {
                let mut id = nd;
                while let Some(k) = pin_of[id as usize] {
                    pins[k].terminals.push((ei as u32, ti as u32));
                    id = self.pins[k].2;
                }
            }
        }
        // renumber: drop inner nodes
        let mut new_id: Vec<NodeId> = vec![0; n];
        let mut names = Vec::with_capacity(n);
        for i in 0..n {
            if pin_of[i].is_none() {
                new_id[i] = names.len() as NodeId;
                names.push(self.c.nodes[i].clone());
            }
        }
        let map = |id: NodeId| new_id[real[id as usize] as usize];
        let rename: HashMap<String, String> = self
            .pins
            .iter()
            .map(|p| {
                (
                    self.c.nodes[p.3 as usize].clone(),
                    self.c.nodes[real[p.3 as usize] as usize].clone(),
                )
            })
            .collect();
        let ren = |s: &str| rename.get(s).cloned().unwrap_or_else(|| s.to_string());
        for e in self.c.elements.iter_mut() {
            for nd in e.nodes.iter_mut() {
                *nd = map(*nd);
            }
            for x in e.exprs.values_mut() {
                *x = x.map_names(&ren, &|d| d.to_string());
            }
            if let Some(crate::circuit::SourceSpec::Expr(x)) = &mut e.source {
                *x = x.map_names(&ren, &|d| d.to_string());
            }
        }
        for ic in self.c.ics.iter_mut() {
            match ic {
                InitialCondition::NodeVoltage(id, _) => *id = map(*id),
                InitialCondition::NodeVoltageDiff(a, b, _) => {
                    *a = map(*a);
                    *b = map(*b);
                }
                InitialCondition::InductorCurrent(..) => {}
            }
        }
        if let Some(net) = self.c.net.as_mut()
            && let Some(OutputVar::Voltage(p, m)) = net.output.as_mut()
        {
            *p = map(*p);
            *m = map(*m);
        }
        for (id, _) in self.c.nodesets.iter_mut() {
            *id = map(*id);
        }
        for a in self.c.analyses.iter_mut() {
            match a {
                Analysis::Noise { output, .. } => *output = (map(output.0), map(output.1)),
                Analysis::Tf {
                    output: OutputVar::Voltage(p, m),
                    ..
                } => {
                    *p = map(*p);
                    *m = map(*m);
                }
                _ => {}
            }
        }
        for (p, raw) in pins.iter_mut().zip(&self.pins) {
            p.node = map(raw.2);
        }
        // `.digital` bridges' analog nodes, and digital nets named after a
        // subcircuit port (the outer net's name)
        for d in self.c.digital.insts.iter_mut() {
            for pin in d.pins.iter_mut() {
                match pin {
                    crate::circuit::DigitalPin::Node(id) => *id = map(*id),
                    crate::circuit::DigitalPin::Net(nets) => {
                        for n in nets.iter_mut() {
                            *n = ren(n);
                        }
                    }
                }
            }
        }
        self.node_ids = names
            .iter()
            .enumerate()
            .map(|(i, s)| (s.clone(), i as NodeId))
            .collect();
        self.c.nodes = names;
        self.c.subckt_pins = pins;
        self.pins.clear();
    }

    /// Find a model visible from `inst`. Returns (flat model name, model kind).
    pub fn model(
        &mut self,
        inst: &Inst<'s, '_>,
        name: &str,
        letter: char,
        span: Span,
    ) -> Option<(String, String)> {
        let name = fold(name);
        let types = model_types(letter);
        for lvl in (0..inst.chain.len()).rev() {
            let scope = inst.chain[lvl];
            let cands: Vec<&(ModelStmt, Span, String)> = scope
                .models
                .iter()
                .filter(|(m, _, _)| model_name(m, inst.frame).as_deref() == Some(name.as_str()))
                .collect();
            if cands.is_empty() {
                continue;
            }
            // Same name with different types is allowed: the letter picks.
            let typed: Vec<&&(ModelStmt, Span, String)> = cands
                .iter()
                .filter(|(m, _, _)| match self.model_kind(inst, m, 0) {
                    Some(k) => types.is_empty() || types.contains(&k.as_str()),
                    None => true,
                })
                .collect();
            let Some(first) = typed.first() else { continue };
            let distinct = typed.iter().any(|(_, _, t)| *t != first.2);
            if distinct && !self.allow_ambiguous {
                let mut d = Diagnostic::error(
                    DiagCode::Duplicate,
                    "This model has multiple definitions. (Note: If you wish to allow this, add \".OPTIONS ALLOW_AMBIGUOUS_MODELS\" to your netlist.)",
                    Some(span),
                );
                for (_, sp, _) in &typed {
                    d = d.note("defined here", Some(*sp));
                }
                self.sink.borrow_mut().push(d);
                return None;
            }
            let mut flat = if lvl == 0 || inst.path.is_empty() {
                name.clone()
            } else {
                format!("{}:{name}", inst.path)
            };
            // One name may stand for models of different types (`DX` as D
            // and as NPN; the instance letter picks one, oracle OQ-M1): each
            // type gets its own entry.
            if !types.is_empty()
                && self
                    .c
                    .models
                    .get(&flat)
                    .is_some_and(|m| !types.contains(&m.kind.as_str()))
            {
                flat = format!("{flat}#{letter}");
            }
            let frame = if lvl == 0 {
                None
            } else {
                Some(inst.frames[lvl])
            };
            let (stmt, sp, _) = **first;
            if !self.models_done.contains(&flat) {
                self.models_done.insert(flat.clone());
                let m = self.build_model(inst, stmt, *sp, &flat, frame, 0)?;
                self.c.models.insert(flat.clone(), m);
                self.c
                    .model_order
                    .insert(flat.clone(), (sp.file.0, sp.start));
            }
            let kind = self
                .c
                .models
                .get(&flat)
                .map(|m| m.kind.clone())
                .unwrap_or_default();
            return Some((flat, kind));
        }
        None
    }

    /// Whether a model name is defined (for node/model disambiguation).
    pub fn has_model(&self, inst: &Inst<'s, '_>, name: &str, letter: char) -> bool {
        let name = fold(name);
        let types = model_types(letter);
        inst.chain.iter().any(|s| {
            s.models.iter().any(|(m, _, _)| {
                model_name(m, inst.frame).as_deref() == Some(name.as_str())
                    && self
                        .model_kind(inst, m, 0)
                        .is_none_or(|k| types.is_empty() || types.contains(&k.as_str()))
            })
        }) || self.binned(inst, &name).next().is_some()
    }

    /// Models named `<name>.<bin>` (MOSFET binning).
    pub fn binned<'a>(
        &'a self,
        inst: &'a Inst<'s, '_>,
        name: &'a str,
    ) -> impl Iterator<Item = &'s (ModelStmt, Span, String)> + 'a {
        let prefix = format!("{name}.");
        inst.chain
            .iter()
            .flat_map(|s| s.models.iter())
            .filter(move |(m, _, _)| {
                model_name(m, inst.frame).is_some_and(|n| n.starts_with(&prefix))
            })
    }

    fn model_kind(&self, inst: &Inst<'s, '_>, m: &ModelStmt, depth: usize) -> Option<String> {
        if let Some(k) = &m.kind {
            // NVDMOS/PVDMOS are VDMOS (see build_model)
            if k == "nvdmos" || k == "pvdmos" {
                return Some("vdmos".into());
            }
            return Some(k.clone());
        }
        let base = m.ako.as_ref()?;
        if depth > 20 {
            return None;
        }
        let b = inst
            .chain
            .iter()
            .rev()
            .flat_map(|s| s.models.iter())
            .find(|(bm, _, _)| model_name(bm, inst.frame).as_deref() == Some(base.as_str()))?;
        self.model_kind(inst, &b.0, depth + 1)
    }

    pub fn build_model(
        &mut self,
        inst: &Inst<'s, '_>,
        stmt: &ModelStmt,
        span: Span,
        flat: &str,
        frame: Option<&Frame>,
        depth: usize,
    ) -> Option<Model> {
        let root_frame;
        let frame: &Frame = match frame {
            Some(f) => f,
            None => {
                root_frame = root_of(inst.frame);
                root_frame
            }
        };
        let mut model = Model {
            name: flat.to_string(),
            kind: stmt.kind.clone().unwrap_or_default(),
            params: BTreeMap::new(),
            text: BTreeMap::new(),
        };
        // NVDMOS/PVDMOS are VDMOS with the polarity in the type (oracle:
        // coverage/models/types/types_vdmos_np)
        let pvdmos = model.kind == "pvdmos";
        if pvdmos || model.kind == "nvdmos" {
            model.kind = "vdmos".into();
        }
        if let Some(base) = &stmt.ako {
            if depth > 20 {
                self.error(DiagCode::Other, "AKO model chain too deep", span);
                return None;
            }
            let found = inst
                .chain
                .iter()
                .rev()
                .flat_map(|s| s.models.iter())
                .find(|(bm, _, _)| model_name(bm, inst.frame).as_deref() == Some(base.as_str()));
            let Some((bstmt, bspan, _)) = found else {
                self.error(
                    DiagCode::UndefinedModel,
                    format!("Undefined model \"{base}\" in AKO"),
                    span,
                );
                return None;
            };
            let b = self.build_model(inst, bstmt, *bspan, base, Some(frame), depth + 1)?;
            if stmt.kind.is_some() && b.kind != model.kind {
                self.error(
                    DiagCode::BadValue,
                    format!(
                        "AKO model type `{}` does not match `{}` of `{base}`",
                        model.kind, b.kind
                    ),
                    span,
                );
            }
            model.kind = b.kind;
            model.params = b.params;
            model.text = b.text;
        }
        if pvdmos {
            model.params.insert("pchan".into(), 1.0);
        }
        // Collect (key, value, span) first: the level decides the table.
        let mut own: Vec<(String, Value, Span)> = Vec::new();
        // KSPICE CPL matrices: `R=0.2 0 0.2` lists the upper triangle; the
        // values after the first are stored as `r#1`, `r#2`, ...
        let vector_card = stmt
            .kind
            .as_deref()
            .is_some_and(|k| k.eq_ignore_ascii_case("cpl"));
        let mut vec_key: Option<(String, usize)> = None;
        for a in &stmt.params {
            if vector_card {
                match &a.kind {
                    ArgKind::Assign { key, value } => {
                        // `C=4e-12 -1e-12 4e-12` reaches here as one
                        // expression `4e-12 -1e-12` followed by a number:
                        // the matrix entries are the blank-separated words
                        if let ArgKind::Expr(ExprArg { src, .. }) = &value.kind {
                            let words: Vec<&str> = src.split_whitespace().collect();
                            let nums: Option<Vec<f64>> = words
                                .iter()
                                .map(|w| tspice_units::parse_number(w).ok())
                                .collect();
                            if words.len() > 1
                                && let Some(nums) = nums
                            {
                                for (i, x) in nums.iter().enumerate() {
                                    let k = if i == 0 {
                                        key.clone()
                                    } else {
                                        format!("{key}#{i}")
                                    };
                                    own.push((k, Value::Num(*x), a.span));
                                }
                                vec_key = Some((key.clone(), nums.len() - 1));
                                continue;
                            }
                        }
                        vec_key = Some((key.clone(), 0));
                    }
                    ArgKind::Word(w) if !tspice_units::is_number(w) => {}
                    ArgKind::Word(_) | ArgKind::Expr(_) => {
                        if let Some((k, n)) = &mut vec_key
                            && let Ok(Value::Num(x)) = frame.eval_arg(a, a.span)
                        {
                            *n += 1;
                            own.push((format!("{k}#{n}"), Value::Num(x), a.span));
                            continue;
                        }
                    }
                    _ => {}
                }
            }
            match &a.kind {
                ArgKind::Word(w) => own.push((fold(w), Value::Num(1.0), a.span)),
                ArgKind::Assign { key, value } => match &value.kind {
                    ArgKind::Str(s) => own.push((key.clone(), Value::Str(s.clone()), a.span)),
                    ArgKind::Word(w)
                        if !tspice_units::is_number(w) && frame.lookup(&fold(w)).is_none() =>
                    {
                        own.push((key.clone(), Value::Str(w.clone()), a.span))
                    }
                    // `mfg=NXP`, `type=silicon`: an undefined bare identifier
                    // is a text value (vendor model libraries rely on this).
                    ArgKind::Expr(ExprArg {
                        src,
                        expr: Some(tspice_expr::Expr::Ident(id)),
                    }) if frame.lookup(id).is_none() => {
                        own.push((key.clone(), Value::Str(src.trim().to_string()), a.span))
                    }
                    _ => {
                        if let Ok(v) = frame.eval_arg(value, value.span) {
                            own.push((key.clone(), v, a.span));
                        }
                    }
                },
                _ => self.warn(
                    DiagCode::Syntax,
                    "Unexpected token in .model card (ignored)",
                    a.span,
                ),
            }
        }
        let level = own
            .iter()
            .rev()
            .find_map(|(k, v, _)| match (k.as_str(), v) {
                ("level", Value::Num(x)) => Some(*x),
                _ => None,
            })
            .or_else(|| model.params.get("level").copied());
        let tables = match super::params::tables_for(&model.kind, level) {
            Ok(t) => t,
            Err(msg) => {
                self.error(DiagCode::BadValue, msg, span);
                return None;
            }
        };
        if tables.is_none() && !super::params::is_model_type(&model.kind) && depth == 0 {
            self.warn(
                DiagCode::Other,
                format!("Unknown model type `{}`", model.kind),
                span,
            );
        }
        for (key, v, sp) in own {
            let (base_key, suffix) = match key.split_once('#') {
                Some((b, s)) => (b.to_string(), format!("#{s}")),
                None => (key.clone(), String::new()),
            };
            let name = match &tables {
                Some(t) => match super::params::canonical(t, &base_key) {
                    Some(c) => format!("{c}{suffix}"),
                    None => {
                        self.warn(
                            DiagCode::Other,
                            format!("Ignoring unknown model parameter `{key}`. This may or may not be a problem."),
                            sp,
                        );
                        continue;
                    }
                },
                None => key,
            };
            match v {
                Value::Num(x) => {
                    // LTspice quirk (oracle): on a JFET card, `B` also sets
                    // `Betatce`; whichever of the two comes last wins.
                    if name == "b"
                        && (model.kind.eq_ignore_ascii_case("njf")
                            || model.kind.eq_ignore_ascii_case("pjf"))
                    {
                        model.params.insert("betatce".to_string(), x);
                    }
                    model.params.insert(name, x);
                }
                Value::Str(s) => {
                    model.text.insert(name, s);
                }
            }
        }
        for (m, p, v) in &self.model_overrides {
            if *m == model.name {
                let name = tables
                    .as_ref()
                    .and_then(|t| super::params::canonical(t, p))
                    .map(str::to_string)
                    .unwrap_or_else(|| p.clone());
                model.params.insert(name, *v);
            }
        }
        // `NVDMOS`/`PVDMOS` are VDMOS with the channel type in the name
        // (oracle: both accept exactly the VDMOS parameter set,
        // crates/tspice-netlist/params.json `variants`).
        match model.kind.as_str() {
            "nvdmos" => model.kind = "vdmos".into(),
            "pvdmos" => {
                model.kind = "vdmos".into();
                model.params.insert("pchan".into(), 1.0);
            }
            _ => {}
        }
        Some(model)
    }

    /// Process a behavioral expression: inline `.func`s, substitute parameter
    /// values, rename nodes/devices hierarchically, fold constants.
    /// `dynamic` names stay symbolic (`time`, `x`, `s`, ...).
    pub fn behavioral(
        &mut self,
        inst: &Inst<'s, '_>,
        e: &Expr,
        span: Span,
        dynamic: &[&str],
    ) -> Option<Expr> {
        let frame = inst.frame;
        let inlined = match e.inline_functions(&|n| frame.find_func(n).cloned()) {
            Ok(x) => x,
            Err(err) => {
                let (code, msg) = describe(&err);
                self.error(code, msg, span);
                return None;
            }
        };
        let mut failed = false;
        let substituted = inlined.substitute(&mut |n| {
            if dynamic.contains(&n) || n == "time" {
                return None;
            }
            match frame.lookup(n) {
                Some(Value::Num(v)) => Some(Expr::Num(v)),
                Some(Value::Str(s)) => Some(Expr::Str(s)),
                None => {
                    if !matches!(n, "pi" | "boltz" | "echarge" | "planck" | "kelvin" | "gmin") {
                        failed = true;
                        self.sink.borrow_mut().push(Diagnostic::error(
                            DiagCode::UndefinedParam,
                            format!("No such parameter defined: `{n}`"),
                            Some(span),
                        ));
                    }
                    None
                }
            }
        });
        if failed {
            return None;
        }
        for c in substituted.calls() {
            // oracle (answers.md "Random functions in behavioral expressions"):
            // gauss/flat/select are rejected in behavioral expressions, mc()
            // is drawn once like in .param
            let unsupported = match c.as_str() {
                "gauss" | "flat" => Some("Function not supported in this context."),
                "select" => Some("This function is not supported in this context."),
                _ => None,
            };
            if let Some(msg) = unsupported {
                self.error(DiagCode::BadValue, msg, span);
                return None;
            }
            if !is_builtin(&c) && !tspice_expr::is_host_function(&c) {
                self.error(
                    DiagCode::UndefinedParam,
                    format!("No such function defined: `{c}()`"),
                    span,
                );
                return None;
            }
        }
        // mc() with constant arguments is drawn once, like in .param
        let substituted =
            substituted
                .fold_constants(Profile::BEHAVIORAL)
                .rewrite(&mut |x| match &x {
                    Expr::Call(n, args)
                        if n == "mc" && args.iter().all(|a| a.as_num().is_some()) =>
                    {
                        match frame.eval_expr(&x, Profile::PARAM, span) {
                            Ok(Value::Num(v)) => Expr::Num(v),
                            _ => x,
                        }
                    }
                    _ => x,
                });
        let node_fail = RefCell::new(false);
        let renamed = substituted.map_names(
            &|n| {
                let local =
                    if let Some(inner) = n.strip_prefix('{').and_then(|x| x.strip_suffix('}')) {
                        match tspice_expr::parse(inner, Profile::PARAM)
                            .ok()
                            .and_then(|e| frame.eval_expr(&e, Profile::PARAM, span).ok())
                        {
                            Some(v) => v.to_text(),
                            None => {
                                *node_fail.borrow_mut() = true;
                                n.to_string()
                            }
                        }
                    } else {
                        n.to_string()
                    };
                self.flat_node(inst, &local)
            },
            &|d| inst.flat(d),
        );
        if *node_fail.borrow() {
            return None;
        }
        // Make sure referenced nodes exist.
        renamed.walk(&mut |x| {
            if let Expr::Voltage(a, b) = x {
                self.node_id(a);
                if let Some(b) = b {
                    self.node_id(b);
                }
            }
        });
        Some(renamed.fold_constants(Profile::BEHAVIORAL))
    }

    /// Resolve a data file (PWL `file=`, `table=` file, `.step file=`)
    /// relative to the file containing `span`, then the search paths.
    pub fn resolve_data_file(&self, name: &str, span: Span) -> Option<std::path::PathBuf> {
        let norm = name.trim().trim_matches(['"', '\'']).replace('\\', "/");
        let p = std::path::PathBuf::from(&norm);
        let mut cands = Vec::new();
        if p.is_absolute() {
            cands.push(p.clone());
        } else {
            if (span.file.0 as usize) < self.sources.files.len() {
                let d = self.sources.get(span.file).dir();
                match (&self.opts.base_dir, d.is_absolute()) {
                    (Some(base), false) => cands.push(base.join(&d).join(&p)),
                    _ => cands.push(d.join(&p)),
                }
            }
            if let Some(base) = &self.opts.base_dir {
                cands.push(base.join(&p));
            }
            for sp in &self.opts.search_paths {
                cands.push(sp.join(&p));
            }
        }
        match cands.into_iter().find(|c| c.is_file()) {
            Some(c) => Some(c),
            None => {
                self.error(
                    DiagCode::FileNotFound,
                    format!("File not found: `{name}`"),
                    span,
                );
                None
            }
        }
    }

    /// Element skeleton with name/kind filled in.
    pub fn new_element(
        &self,
        inst: &Inst,
        el: &ElementStmt,
        kind: ElementKind,
    ) -> (Element, String) {
        let leaf = crate::circuit::strip_section_sign(&el.name);
        let name = inst.flat(leaf);
        let display = if inst.path.is_empty() {
            leaf.to_string()
        } else {
            format!("{}:{}", inst.path, leaf)
        };
        (
            Element {
                name,
                kind,
                nodes: Vec::new(),
                model: None,
                params: BTreeMap::new(),
                exprs: BTreeMap::new(),
                flags: Vec::new(),
                source: None,
                ac: None,
                control: None,
                extra: Vec::new(),
            },
            display,
        )
    }
}

/// Symbol pin names of an instance line from its `;§pnba A)B)C` comment.
fn pin_names(sources: &SourceMap, span: Span) -> Vec<String> {
    let text = &sources.get(span.file).text;
    let start = (span.end as usize).min(text.len());
    let rest = &text[start..];
    let line = &rest[..rest.find('\n').unwrap_or(rest.len())];
    let Some(i) = line.find(";\u{a7}pnba") else {
        return Vec::new();
    };
    line[i + ";\u{a7}pnba".len()..]
        .trim()
        .split(')')
        .map(|s| s.trim().to_ascii_lowercase())
        .collect()
}

fn root_of<'a>(f: &'a Frame<'a>) -> &'a Frame<'a> {
    match f.parent {
        Some(p) => root_of(p),
        None => f,
    }
}

/// Case-folded model name (string expressions evaluated in `frame`).
pub(crate) fn model_name(m: &ModelStmt, frame: &Frame) -> Option<String> {
    match &m.name.kind {
        ArgKind::Word(w) => Some(fold(w)),
        _ => frame.text(&m.name).ok().map(|s| fold(&s)),
    }
}

/// Convert a `.func` definition, rejecting builtin names.
pub(crate) fn user_func(f: &FuncDef, span: Span, b: &Builder) -> Option<UserFunc> {
    if is_builtin(&f.name) || tspice_expr::is_host_function(&f.name) {
        b.error(
            DiagCode::Duplicate,
            "This is the name of a built-in function and may not be used here.",
            span,
        );
        return None;
    }
    Some(UserFunc {
        name: f.name.clone(),
        params: f.params.clone(),
        body: f.body.expr.clone()?,
    })
}
