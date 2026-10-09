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
    /// Nodes that get `gfloat` to ground: for a part of the circuit reached
    /// only through capacitors, the far-side node of the capacitor that
    /// reaches it first; every node of a part not reached at all (oracle:
    /// `I1 0 y 1u`, `R1 x y 1k`, `C1 x 0 1p`, `C2 y 0 1p` gives "Node x is
    /// floating" and V(x) = 1u/gfloat).
    pub float_nodes: Vec<usize>,
    /// Nodes reached only through a capacitor: gfloat to ground in DC and
    /// transient analyses, not in `.ac` (oracle: library/XTAL4, whose
    /// series resonance moves with any shunt at the motional node).
    pub cap_float_nodes: Vec<usize>,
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
        // a capacitor's Rpar conducts DC (coverage/elements/c_rpar_gfarad)
        ElementKind::Capacitor if e.params.get("rpar").is_some_and(|r| *r != 0.0) => pair(0, 1),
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
        // `.machine` outputs are voltage sources between node pairs
        ElementKind::Machine => (0..n.len() / 2)
            .flat_map(|k| pair(2 * k, 2 * k + 1))
            .collect(),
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
    // DC connectivity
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
    // capacitors: a floating side reached through a capacitor gets gfloat
    // at that node
    let caps: Vec<(usize, usize)> = elements
        .iter()
        .filter(|e| e.kind == ElementKind::Capacitor && e.nodes.len() >= 2)
        .map(|e| (e.nodes[0] as usize, e.nodes[1] as usize))
        .collect();
    let mut changed = true;
    let mut bumped_nodes = Vec::new();
    while changed {
        changed = false;
        for &(a, b) in &caps {
            let (ra, rb) = (dsu.find(a), dsu.find(b));
            if ra == rb {
                continue;
            }
            let ga = ra == dsu.find(0);
            let gb = rb == dsu.find(0);
            if ga || gb {
                let n = if ga { b } else { a };
                dsu.union(0, n);
                bumped_nodes.push(n);
                changed = true;
            }
        }
    }
    if !bumped_nodes.is_empty() {
        let names: Vec<String> = bumped_nodes.iter().map(|&n| node_name(n)).collect();
        topo.warnings.push(format!(
            "Node(s) {} have no DC path to ground except through capacitors; gfloat is added to ground.",
            names.join(", ")
        ));
        topo.cap_float_nodes = bumped_nodes;
    }
    // still floating groups
    let g = dsu.find(0);
    let mut floating = Vec::new();
    for n in 1..n_nodes {
        if dsu.find(n) != g {
            floating.push(n);
        }
    }
    if !floating.is_empty() {
        let names: Vec<String> = floating.iter().map(|&n| node_name(n)).collect();
        topo.warnings.push(format!(
            "Node(s) {} are floating (no DC path to ground); gfloat is added to ground.",
            names.join(", ")
        ));
        topo.float_nodes.extend(floating);
    }
    Ok(topo)
}

/// Groups of nodes with no DC path to ground (capacitors do not conduct),
/// each sorted, in order of their lowest node.
pub fn dc_islands(
    elements: &[Element],
    wires: &[(usize, usize)],
    grounded: &[usize],
    n_nodes: usize,
) -> Vec<Vec<usize>> {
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
    let g = dsu.find(0);
    let mut groups: Vec<(usize, Vec<usize>)> = Vec::new();
    for n in 1..n_nodes {
        let r = dsu.find(n);
        if r == g {
            continue;
        }
        match groups.iter_mut().find(|(k, _)| *k == r) {
            Some((_, v)) => v.push(n),
            None => groups.push((r, vec![n])),
        }
    }
    groups.into_iter().map(|(_, v)| v).collect()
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
        assert_eq!(t.cap_float_nodes, vec![3]);
        assert_eq!(t.float_nodes, vec![4, 5]);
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
