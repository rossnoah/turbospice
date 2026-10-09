//! Topology check before simulation (LTspice `topologycheck`, on by
//! default):
//!
//! * a loop of voltage sources is an error naming two of them
//!   ("Voltage source V2 and voltage source V1 are paralleled ...", oracle
//!   OQ-A11);
//! * nodes without a DC path to ground do not make the matrix singular:
//!   a node reached only through capacitors gets that capacitor's leakage
//!   raised to `gfloat`, so it follows the other plate (LTspice: V(c)=V(b)
//!   for `R1 a b; C1 b c`), and a group of nodes with no path to ground at
//!   all gets `gfloat` to ground (an isolated resistor sits at 0 V). Both
//!   produce warnings naming the nodes.

use tspice_netlist::circuit::{Element, ElementKind};

/// Result of the topology analysis.
#[derive(Debug, Default)]
pub struct Topology {
    /// Indices (into the element list) of capacitors whose DC leakage must
    /// be at least `gfloat`.
    pub cap_bump: Vec<usize>,
    /// Nodes that get `gfloat` to ground.
    pub float_nodes: Vec<usize>,
    pub warnings: Vec<String>,
}

struct Dsu(Vec<usize>);

impl Dsu {
    fn find(&mut self, mut x: usize) -> usize {
        while self.0[x] != x {
            self.0[x] = self.0[self.0[x]];
            x = self.0[x];
        }
        x
    }
    fn union(&mut self, a: usize, b: usize) -> bool {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        // keep ground (0) as the root of its set
        if ra < rb {
            self.0[rb] = ra;
        } else {
            self.0[ra] = rb;
        }
        true
    }
}

/// DC-conducting node pairs of an element (capacitors excluded).
fn dc_edges(e: &Element) -> Vec<(usize, usize)> {
    let n: Vec<usize> = e.nodes.iter().map(|&x| x as usize).collect();
    let pair = |i: usize, j: usize| -> Vec<(usize, usize)> {
        if n.len() > i.max(j) {
            vec![(n[i], n[j])]
        } else {
            vec![]
        }
    };
    match e.kind {
        ElementKind::Resistor
        | ElementKind::Inductor
        | ElementKind::VoltageSource
        | ElementKind::Diode
        | ElementKind::VSwitch
        | ElementKind::ISwitch
        | ElementKind::Behavioral => pair(0, 1),
        ElementKind::Vcvs | ElementKind::Ccvs => pair(0, 1),
        // an explicit Rpar is a DC path (oracle, coverage c_rpar_gfarad)
        ElementKind::Capacitor if e.params.contains_key("rpar") => pair(0, 1),
        ElementKind::Vccs | ElementKind::Cccs => {
            // value= forms may be resistive; the linear forms are not
            if e.exprs.contains_key("value") {
                pair(0, 1)
            } else {
                vec![]
            }
        }
        ElementKind::Bjt => {
            let mut v = pair(0, 1);
            v.extend(pair(1, 2));
            v.extend(pair(0, 3));
            v
        }
        ElementKind::Jfet | ElementKind::Mesfet => {
            let mut v = pair(0, 1);
            v.extend(pair(1, 2));
            v
        }
        ElementKind::Mosfet => {
            // drain, source, bulk; the gate is insulated
            let mut v = pair(0, 2);
            v.extend(pair(0, 3));
            // BSIMSOI `M d g s e p [b]`: the body contact p and the external
            // body node b are joined to the channel through the body
            // junctions and the body resistance (oracle: LTspice adds no
            // gfloat at b, conformance bsimsoi/dc_modes)
            if e.nodes.len() > 4 {
                v.extend(pair(0, 4));
            }
            if e.nodes.len() > 5 {
                v.extend(pair(4, 5));
            }
            v
        }
        ElementKind::Special => {
            // outputs (pins 6, 7) are driven against the common pin 8
            let mut v = pair(5, 7);
            v.extend(pair(6, 7));
            v
        }
        ElementKind::Urc => pair(0, 1),
        ElementKind::Machine => {
            // outputs are voltage sources
            (0..n.len() / 2).map(|j| (n[2 * j], n[2 * j + 1])).collect()
        }
        ElementKind::Cpl => {
            // inputs 0..n, reference n, outputs n+1..2n+1, reference 2n+1
            let k = n.len() / 2 - 1;
            let mut v = Vec::new();
            for m in 0..k {
                v.push((n[m], n[k + 1 + m]));
            }
            v
        }
        ElementKind::TLine | ElementKind::Ltra | ElementKind::Txl => {
            let mut v = pair(0, 2);
            v.extend(pair(1, 3));
            v
        }
        _ => vec![],
    }
}

/// Analyze the elements (nodes already final, including pin-ammeter nodes
/// given as extra `wires`). `n_nodes` counts node unknowns incl. ground.
pub fn analyze(
    elements: &[Element],
    wires: &[(usize, usize)],
    grounded: &[usize],
    n_nodes: usize,
    node_name: &dyn Fn(usize) -> String,
) -> Result<Topology, String> {
    let mut topo = Topology::default();
    // voltage-source loops
    {
        let mut dsu = Dsu((0..n_nodes).collect());
        let mut owner: Vec<(usize, usize, &str)> = Vec::new();
        for e in elements {
            if e.kind != ElementKind::VoltageSource || e.nodes.len() < 2 {
                continue;
            }
            let (a, b) = (e.nodes[0] as usize, e.nodes[1] as usize);
            if a == b {
                continue;
            }
            if !dsu.union(a, b) {
                // find another source in the loop: one on a path a..b
                let other = loop_partner(&owner, a, b).unwrap_or("?");
                return Err(format!(
                    "Voltage source {} and voltage source {} are paralleled making an \
                     over-defined circuit matrix. You will need to correct the circuit or add \
                     some series resistance.",
                    e.name, other
                ));
            }
            owner.push((a, b, e.name.as_str()));
        }
    }
    let mut dsu = dc_groups(elements, wires, grounded, n_nodes);
    // Floating groups (oracle runs, re/docs/spec/answers.md "gfloat"): a DC
    // group gets `gfloat` to ground at one of its nodes when it has a
    // capacitor straight to ground, touches a current source, or is not
    // reached from ground even through capacitors. A group reached only
    // through capacitors between non-ground nodes gets no gfloat; it
    // follows the other plate through the capacitor leakage.
    let caps: Vec<(usize, usize, usize)> = elements
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == ElementKind::Capacitor && e.nodes.len() >= 2)
        .map(|(i, e)| (i, e.nodes[0] as usize, e.nodes[1] as usize))
        .collect();
    let mut flagged: Vec<usize> = Vec::new(); // group roots (in `dsu`)
    let mut isrc_of: Vec<(usize, String)> = Vec::new();
    {
        let g = dsu.find(0);
        let mark = |root: usize, flagged: &mut Vec<usize>| {
            if root != g && !flagged.contains(&root) {
                flagged.push(root);
            }
        };
        for &(_, a, b) in &caps {
            if a == 0 && b != 0 {
                mark(dsu.find(b), &mut flagged);
            } else if b == 0 && a != 0 {
                mark(dsu.find(a), &mut flagged);
            }
        }
        for e in elements {
            if e.kind != ElementKind::CurrentSource {
                continue;
            }
            for &n in e.nodes.iter().take(2) {
                let r = dsu.find(n as usize);
                if r != g {
                    mark(r, &mut flagged);
                    if !isrc_of.iter().any(|(x, _)| *x == r) {
                        isrc_of.push((r, e.name.clone()));
                    }
                }
            }
        }
        // groups not reached from ground even through capacitors: one
        // group per such component
        let mut dsu2 = Dsu(dsu.0.clone());
        for &(_, a, b) in &caps {
            dsu2.union(a, b);
        }
        for &r in &flagged {
            dsu2.union(0, r);
        }
        let g2 = dsu2.find(0);
        let mut comps: Vec<usize> = Vec::new();
        for n in 1..n_nodes {
            let c = dsu2.find(n);
            if c != g2 && !comps.contains(&c) {
                comps.push(c);
            }
        }
        for c in comps {
            let mut in_c = |n: usize| n != 0 && dsu2.find(n) == c;
            let node = pick_float_node(elements, &mut in_c);
            let node = node.or_else(|| (1..n_nodes).rev().find(|&n| in_c(n)));
            if let Some(n) = node {
                mark(dsu.find(n), &mut flagged);
            }
        }
    }
    // one node per flagged group gets gfloat
    for &r in &flagged {
        let mut in_r = |n: usize| n != 0 && dsu.find(n) == r;
        let node = pick_float_node(elements, &mut in_r);
        let node = node.or_else(|| (1..n_nodes).rev().find(|&n| in_r(n)));
        let Some(node) = node else { continue };
        topo.float_nodes.push(node);
        match isrc_of.iter().find(|(x, _)| *x == r) {
            Some((_, src)) => topo.warnings.push(format!(
                "Node {} is floating and connected to current source {}",
                node_name(node),
                src
            )),
            None => topo
                .warnings
                .push(format!("Node {} is floating.", node_name(node))),
        }
    }
    for &r in &flagged {
        dsu.union(0, r);
    }
    // capacitors: join the remaining groups to the rest through the leakage
    let mut changed = true;
    while changed {
        changed = false;
        for &(i, a, b) in &caps {
            let (ra, rb) = (dsu.find(a), dsu.find(b));
            if ra == rb {
                continue;
            }
            let ga = ra == dsu.find(0);
            let gb = rb == dsu.find(0);
            if ga || gb {
                dsu.union(a, b);
                topo.cap_bump.push(i);
                changed = true;
            }
        }
    }
    Ok(topo)
}

/// DC connectivity: groups of nodes joined by DC-conducting elements.
fn dc_groups(
    elements: &[Element],
    wires: &[(usize, usize)],
    grounded: &[usize],
    n_nodes: usize,
) -> Dsu {
    let mut dsu = Dsu((0..n_nodes).collect());
    for &n in grounded {
        dsu.union(0, n);
    }
    for &(a, b) in wires {
        dsu.union(a, b);
    }
    for e in elements {
        for (a, b) in dc_edges(e) {
            dsu.union(a, b);
        }
    }
    dsu
}

/// Floating groups of more than one node (a group of nodes joined by DC
/// elements with no DC path to ground), each with the capacitors (indices
/// into `elements`) that touch it. For topologycheck=0, where no gfloat is
/// added and only the capacitor leakage holds those nodes: a single node
/// held by leakages alone solves fine, but in a larger group the internal
/// conductances swamp the leakages in double precision.
pub fn floating_caps(
    elements: &[Element],
    wires: &[(usize, usize)],
    grounded: &[usize],
    n_nodes: usize,
) -> Vec<Vec<usize>> {
    let mut dsu = dc_groups(elements, wires, grounded, n_nodes);
    let g = dsu.find(0);
    let mut size = vec![0usize; n_nodes];
    for n in 0..n_nodes {
        let r = dsu.find(n);
        size[r] += 1;
    }
    let mut groups: Vec<(usize, Vec<usize>)> = Vec::new();
    for (i, e) in elements.iter().enumerate() {
        if e.kind != ElementKind::Capacitor || e.nodes.len() < 2 {
            continue;
        }
        for &n in &e.nodes[..2] {
            let r = dsu.find(n as usize);
            if r == g || size[r] < 2 {
                continue;
            }
            match groups.iter_mut().find(|(gr, _)| *gr == r) {
                Some((_, v)) => {
                    if !v.contains(&i) {
                        v.push(i)
                    }
                }
                None => groups.push((r, vec![i])),
            }
        }
    }
    groups.into_iter().map(|(_, v)| v).collect()
}

/// The node of a floating group that gets `gfloat` (LTspice names it in
/// its warning): the last node in the group of the last element touching
/// the group, with capacitors taken first, then the other elements, then
/// current sources, then voltage sources (oracle runs).
fn pick_float_node(elements: &[Element], in_group: &mut dyn FnMut(usize) -> bool) -> Option<usize> {
    let rank = |k: ElementKind| match k {
        ElementKind::Capacitor => 0u8,
        ElementKind::CurrentSource => 2,
        ElementKind::VoltageSource => 3,
        _ => 1,
    };
    let mut best: Option<(u8, usize, usize)> = None;
    for (i, e) in elements.iter().enumerate() {
        let r = rank(e.kind);
        let Some(&n) = e.nodes.iter().rev().find(|&&n| in_group(n as usize)) else {
            continue;
        };
        if best.is_none_or(|(br, bi, _)| (r, i) > (br, bi)) {
            best = Some((r, i, n as usize));
        }
    }
    best.map(|(_, _, n)| n)
}

/// A voltage source on a path between `a` and `b` among `edges`.
fn loop_partner<'a>(edges: &[(usize, usize, &'a str)], a: usize, b: usize) -> Option<&'a str> {
    // depth-first search from a to b over the source graph
    let mut stack: Vec<(usize, Option<&'a str>)> = vec![(a, None)];
    let mut seen = vec![a];
    while let Some((n, first)) = stack.pop() {
        if n == b {
            return first;
        }
        for &(x, y, name) in edges {
            let next = if x == n {
                y
            } else if y == n {
                x
            } else {
                continue;
            };
            if !seen.contains(&next) {
                seen.push(next);
                stack.push((next, first.or(Some(name))));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn el(name: &str, kind: ElementKind, nodes: &[u32]) -> Element {
        Element {
            name: name.into(),
            kind,
            nodes: nodes.to_vec(),
            model: None,
            params: BTreeMap::new(),
            exprs: BTreeMap::new(),
            flags: vec![],
            source: None,
            ac: None,
            control: None,
            extra: vec![],
        }
    }

    #[test]
    fn floating_and_loops() {
        let els = vec![
            el("V1", ElementKind::VoltageSource, &[1, 0]),
            el("R1", ElementKind::Resistor, &[1, 2]),
            el("C1", ElementKind::Capacitor, &[2, 3]),
            el("R2", ElementKind::Resistor, &[4, 5]),
        ];
        let t = analyze(&els, &[], &[], 6, &|n| format!("n{n}")).unwrap();
        assert_eq!(t.cap_bump, vec![2]);
        assert_eq!(t.float_nodes, vec![5]);
        let els = vec![
            el("V1", ElementKind::VoltageSource, &[1, 0]),
            el("V2", ElementKind::VoltageSource, &[1, 0]),
        ];
        let e = analyze(&els, &[], &[], 2, &|n| format!("n{n}")).unwrap_err();
        assert!(
            e.starts_with("Voltage source V2 and voltage source V1"),
            "{e}"
        );
    }
}
