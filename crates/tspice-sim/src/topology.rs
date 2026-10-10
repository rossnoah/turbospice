//! Topology check before simulation (LTspice `topologycheck`, on by
//! default):
//!
//! * a loop of voltage sources is an error naming two of them
//!   ("Voltage source V2 and voltage source V1 are paralleled ...", oracle
//!   OQ-A11);
//! * nodes without a DC path to ground get `gfloat` (limited to `gmin`)
//!   to ground at one node per floating group; see [`analyze`].

use tspice_netlist::circuit::{Element, ElementKind};

/// Result of the topology analysis.
#[derive(Debug, Default)]
pub struct Topology {
    /// Nodes that get `gfloat` to ground.
    pub float_nodes: Vec<usize>,
    /// Those of `float_nodes` without any path to ground, not even through
    /// capacitors (they keep `gfloat` in `.ac`).
    pub isolated_nodes: Vec<usize>,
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

/// Elements that count as current sources for the floating-node check.
fn is_current_like(e: &Element) -> bool {
    match e.kind {
        ElementKind::CurrentSource => true,
        ElementKind::Behavioral => {
            (e.exprs.contains_key("i") || e.params.contains_key("i"))
                && !["v", "r", "p", "rpar"]
                    .iter()
                    .any(|k| e.exprs.contains_key(*k) || e.params.contains_key(*k))
        }
        ElementKind::Vccs | ElementKind::Cccs => !e.exprs.contains_key("value"),
        _ => false,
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
        | ElementKind::ISwitch => pair(0, 1),
        // a B current source is a current source to the topology check
        // (oracle: `B1 0 o I=1u; C1 o 0 1` is "floating and connected to
        // current source B1" and gets gfloat)
        ElementKind::Behavioral if is_current_like(e) => vec![],
        ElementKind::Behavioral => pair(0, 1),
        ElementKind::Vcvs | ElementKind::Ccvs => pair(0, 1),
        // a capacitor with an explicit Rpar conducts at DC (oracle:
        // coverage/elements/c_rpar_gfarad gets no gfloat)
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
    analyze_with(elements, wires, grounded, n_nodes, node_name, &|_| false)
}

/// [`analyze`], leaving the nodes for which `unnamed` holds out of the
/// "no path to ground" warning (they still get their gfloat): the analog
/// nodes of `.digital` nets that no element touches, which a subcircuit
/// port creates.
pub fn analyze_with(
    elements: &[Element],
    wires: &[(usize, usize)],
    grounded: &[usize],
    n_nodes: usize,
    node_name: &dyn Fn(usize) -> String,
    unnamed: &dyn Fn(usize) -> bool,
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
    // Floating groups (oracle, re/docs/spec/answers.md "Floating nodes"):
    // a group of nodes without a DC path to ground (capacitors open) gets
    // one gfloat to ground at its highest-numbered node, after dangling
    // nodes (a single element terminal) have been pruned repeatedly, so a
    // node reached only through one capacitor follows the other plate
    // through the capacitor leakage (`R1 a b; C1 b c`: V(c) = V(b)) while
    // an AC-coupled MOS gate or a capacitive divider tap sits near 0 V.
    // A group pruned away entirely gets nothing, unless a current source
    // drives one of its nodes (LTspice: "Node a is floating and connected
    // to current source I1"), which gets the gfloat; a group left without
    // any path to ground, even through capacitor leakage, gets it at its
    // highest node.
    let g = dsu.find(0);
    let mut comp = vec![usize::MAX; n_nodes];
    for (n, c) in comp.iter_mut().enumerate().skip(1) {
        let r = dsu.find(n);
        if r != g {
            *c = r;
        }
    }
    // element terminals per node (distinct nodes per element); wires count
    // as two-terminal elements, current sources do not count (LTspice
    // reports a pruned node they drive as "floating and connected to
    // current source")
    let mut members: Vec<Vec<usize>> = elements
        .iter()
        .filter(|e| e.kind != ElementKind::CurrentSource)
        .map(|e| {
            let mut v: Vec<usize> = e.nodes.iter().map(|&x| x as usize).collect();
            v.sort_unstable();
            v.dedup();
            v
        })
        .collect();
    members.extend(
        wires
            .iter()
            .map(|&(a, b)| if a == b { vec![a] } else { vec![a, b] }),
    );
    let mut at: Vec<Vec<usize>> = vec![Vec::new(); n_nodes];
    for (k, m) in members.iter().enumerate() {
        for &n in m {
            if n < n_nodes {
                at[n].push(k);
            }
        }
    }
    let mut degree: Vec<usize> = at.iter().map(|v| v.len()).collect();
    let mut alive_el = vec![true; members.len()];
    let mut pruned = vec![false; n_nodes];
    let mut queue: Vec<usize> = (1..n_nodes).filter(|&n| degree[n] == 1).collect();
    while let Some(n) = queue.pop() {
        if pruned[n] || degree[n] != 1 {
            continue;
        }
        pruned[n] = true;
        for &k in &at[n] {
            if !alive_el[k] {
                continue;
            }
            alive_el[k] = false;
            for &o in &members[k] {
                if o != n && o != 0 && o < n_nodes {
                    degree[o] -= 1;
                    if degree[o] == 1 {
                        queue.push(o);
                    }
                }
            }
        }
        degree[n] = 0;
    }
    let mut float_of: std::collections::BTreeMap<usize, usize> = Default::default();
    for n in 1..n_nodes {
        if comp[n] != usize::MAX && !pruned[n] && degree[n] > 0 {
            float_of.insert(comp[n], n); // highest node wins
        }
    }
    let mut floats: Vec<usize> = float_of.values().copied().collect();
    for &n in &floats {
        topo.warnings
            .push(format!("Node {} is floating.", node_name(n)));
    }
    for e in elements {
        if !is_current_like(e) {
            continue;
        }
        for &x in e.nodes.iter().take(2) {
            let n = x as usize;
            if n == 0 || n >= n_nodes || comp[n] == usize::MAX || float_of.contains_key(&comp[n]) {
                continue;
            }
            float_of.insert(comp[n], n);
            floats.push(n);
            topo.warnings.push(format!(
                "Node {} is floating and connected to current source {}",
                node_name(n),
                e.name
            ));
        }
    }
    // groups with no path to ground at all, not even through capacitors
    for e in elements {
        if e.kind == ElementKind::Capacitor && e.nodes.len() >= 2 {
            dsu.union(e.nodes[0] as usize, e.nodes[1] as usize);
        }
    }
    for &n in &floats {
        dsu.union(0, n);
    }
    let g = dsu.find(0);
    let mut isolated: std::collections::BTreeMap<usize, usize> = Default::default();
    for n in 1..n_nodes {
        let r = dsu.find(n);
        if r != g {
            isolated.insert(r, n);
        }
    }
    if !isolated.is_empty() {
        let names: Vec<String> = isolated
            .values()
            .filter(|&&n| !unnamed(n))
            .map(|&n| node_name(n))
            .collect();
        if !names.is_empty() {
            topo.warnings.push(format!(
                "Node(s) {} have no path to ground; gfloat is added to ground.",
                names.join(", ")
            ));
        }
        floats.extend(isolated.values().copied());
        topo.isolated_nodes = isolated.values().copied().collect();
    }
    floats.sort_unstable();
    floats.dedup();
    topo.float_nodes = floats;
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
        // node 3 dangles on C1 (follows node 2 through the leakage); the
        // isolated resistor gets gfloat at its highest node
        assert_eq!(t.float_nodes, vec![5]);
        // oracle shapes (re/docs/spec/answers.md "Floating nodes")
        let float = |els: &[Element], n: usize| {
            analyze(els, &[], &[], n, &|n| format!("n{n}"))
                .unwrap()
                .float_nodes
        };
        // V1 x 0; C0 x a; C1 a 0; R1 a b; C2 b 0: one gfloat, at b
        let els = vec![
            el("V1", ElementKind::VoltageSource, &[1, 0]),
            el("C0", ElementKind::Capacitor, &[1, 2]),
            el("C1", ElementKind::Capacitor, &[2, 0]),
            el("R1", ElementKind::Resistor, &[2, 3]),
            el("C2", ElementKind::Capacitor, &[3, 0]),
        ];
        assert_eq!(float(&els, 4), vec![3]);
        // V1 x 0; C0 x m; C1 m 0; R1 m z: z dangles, gfloat at m
        let els = vec![
            el("V1", ElementKind::VoltageSource, &[1, 0]),
            el("C0", ElementKind::Capacitor, &[1, 2]),
            el("C1", ElementKind::Capacitor, &[2, 0]),
            el("R1", ElementKind::Resistor, &[2, 3]),
        ];
        assert_eq!(float(&els, 4), vec![2]);
        // V1 a 0; C1 a c; R2 c d: pruned away, no gfloat
        let els = vec![
            el("V1", ElementKind::VoltageSource, &[1, 0]),
            el("C1", ElementKind::Capacitor, &[1, 2]),
            el("R2", ElementKind::Resistor, &[2, 3]),
        ];
        assert!(float(&els, 4).is_empty());
        // V1 x 0; C1 x a; R1 a b; I1 0 a: pruned, but the current source
        // node gets it
        let els = vec![
            el("V1", ElementKind::VoltageSource, &[1, 0]),
            el("C1", ElementKind::Capacitor, &[1, 2]),
            el("R1", ElementKind::Resistor, &[2, 3]),
            el("I1", ElementKind::CurrentSource, &[0, 2]),
        ];
        assert_eq!(float(&els, 4), vec![2]);
        // V1 x 0; C0 x a; C1 a b; C2 b 0: each single-node group floats
        let els = vec![
            el("V1", ElementKind::VoltageSource, &[1, 0]),
            el("C0", ElementKind::Capacitor, &[1, 2]),
            el("C1", ElementKind::Capacitor, &[2, 3]),
            el("C2", ElementKind::Capacitor, &[3, 0]),
        ];
        assert_eq!(float(&els, 4), vec![2, 3]);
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
