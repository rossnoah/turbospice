//! Electrical connectivity of a schematic sheet.
//!
//! Rules (verified against LTspice 26.1.1 `-netlist`; recorded in
//! `re/docs/formats/asc.md` §13):
//! - Two items connect where they share a point: wire endpoints, symbol pins
//!   and flags.
//! - A wire endpoint, pin or flag that lies on the *interior* of a wire
//!   connects to that wire (T-junction). Wires that merely cross (interior to
//!   interior) do not connect.
//! - Flags with the same name connect (case-sensitive). `0` is ground.
//! - A net's name is `0` if it has a ground flag, else the name of the *last*
//!   flag on it in file order, else `N###` if it contains a wire, else
//!   `P###` if it joins two or more pins directly, else it is an unconnected
//!   pin (`NC_##`, allocated per use by the netlister).
//! - `N###` numbers follow the wires sorted by their larger endpoint in
//!   (y, x) order: each net takes the next number at its first wire. LTspice
//!   stores wires that way (larger endpoint first, sorted).
//! - `P###` numbers follow element order (symbols in file order, pins in
//!   `SpiceOrder`).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::asc::{AscItem, Schematic};
use crate::asy::Symbol;
use crate::geom::{Point, in_segment_interior};

struct Segment {
    item: usize,
    a: Point,
    b: Point,
    kept: bool,
}

/// What kind of name a net has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NetKind {
    Ground,
    Label,
    /// `N###` (has a wire).
    Auto,
    /// `P###` (pins joined directly, no wire).
    PinOnly,
    /// A single pin connected to nothing.
    Unconnected,
    /// Wires/flags without any pin and not otherwise named.
    Floating,
}

/// A reference to a symbol pin: (index into `Schematic::items`, pin index in
/// the symbol file's pin order).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PinRef {
    pub item: usize,
    pub pin: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Net {
    /// LTspice net name. Empty for [`NetKind::Unconnected`].
    pub name: String,
    pub kind: NetKind,
    pub points: Vec<Point>,
    pub pins: Vec<PinRef>,
    /// Indices into `Schematic::items`.
    pub wires: Vec<usize>,
    pub flags: Vec<usize>,
}

/// Result of connectivity analysis.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Connectivity {
    pub nets: Vec<Net>,
    /// Pin → net index.
    pub pin_net: HashMap<PinRef, usize>,
    /// Item index (wire or flag) → net index.
    pub item_net: HashMap<usize, usize>,
    /// Points where three or more connections meet (junction dots).
    pub junctions: Vec<Point>,
}

struct Dsu(Vec<usize>);

impl Dsu {
    fn find(&mut self, x: usize) -> usize {
        let mut r = x;
        while self.0[r] != r {
            r = self.0[r];
        }
        let mut c = x;
        while self.0[c] != r {
            let n = self.0[c];
            self.0[c] = r;
            c = n;
        }
        r
    }
    fn union(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if a != b {
            self.0[a.max(b)] = a.min(b);
        }
    }
}

/// The schematic position of every pin of a placed symbol, in file pin order.
pub fn pin_points(inst: &crate::asc::SymbolInstance, sym: &Symbol) -> Vec<Point> {
    let t = inst.transform();
    sym.pins().map(|p| t.apply(p.pos)).collect()
}

impl Connectivity {
    /// Analyse `sch`. `symbol_for(item_index)` returns the resolved symbol for
    /// a `SYMBOL` item (or `None` if unresolved; its pins are then ignored).
    pub fn build<'a>(
        sch: &Schematic,
        symbol_for: impl Fn(usize) -> Option<&'a Symbol>,
    ) -> Connectivity {
        Connectivity::build_with_shorts(sch, symbol_for, |_| false)
    }

    /// Like [`Connectivity::build`], but symbols for which `is_short(item)`
    /// holds join all their pins into one net (LTspice netlists a resistor
    /// whose value is exactly `0` as a short and omits it).
    pub fn build_with_shorts<'a>(
        sch: &Schematic,
        symbol_for: impl Fn(usize) -> Option<&'a Symbol>,
        is_short: impl Fn(usize) -> bool,
    ) -> Connectivity {
        let mut ids: HashMap<Point, usize> = HashMap::new();
        let mut pts: Vec<Point> = Vec::new();
        let mut id = |p: Point, ids: &mut HashMap<Point, usize>| -> usize {
            *ids.entry(p).or_insert_with(|| {
                pts.push(p);
                pts.len() - 1
            })
        };
        let mut wires = Vec::new(); // (item, a, b)
        let mut flags = Vec::new(); // (item, point, name)
        let mut pins = Vec::new(); // (PinRef, point, order)
        // Number of connections at each point (for junction dots).
        let mut degree: HashMap<Point, usize> = HashMap::new();
        for (i, it) in sch.items.iter().enumerate() {
            match it {
                AscItem::Wire(w) => {
                    id(w.a, &mut ids);
                    id(w.b, &mut ids);
                    *degree.entry(w.a).or_default() += 1;
                    *degree.entry(w.b).or_default() += 1;
                    wires.push((i, w.a, w.b));
                }
                AscItem::Flag(f) => {
                    id(f.pos, &mut ids);
                    flags.push((i, f.pos, f.name.clone()));
                }
                AscItem::Symbol(s) => {
                    if let Some(sym) = symbol_for(i) {
                        let t = s.transform();
                        for (k, p) in sym.pins().enumerate() {
                            let q = t.apply(p.pos);
                            id(q, &mut ids);
                            *degree.entry(q).or_default() += 1;
                            pins.push((
                                PinRef { item: i, pin: k },
                                q,
                                p.order().unwrap_or(i32::MAX),
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
        let mut dsu = Dsu((0..pts.len()).collect());
        // Index points by row and column for T-junction lookup.
        let mut by_y: HashMap<i32, Vec<Point>> = HashMap::new();
        let mut by_x: HashMap<i32, Vec<Point>> = HashMap::new();
        for p in &pts {
            by_y.entry(p.y).or_default().push(*p);
            by_x.entry(p.x).or_default().push(*p);
        }
        // Symbols with a pin at each point (to drop wire pieces drawn across
        // a component, between two of its own pins).
        let mut pin_owners: HashMap<Point, Vec<usize>> = HashMap::new();
        for (r, p, _) in &pins {
            pin_owners.entry(*p).or_default().push(r.item);
        }
        let same_symbol = |a: Point, b: Point| -> bool {
            match (pin_owners.get(&a), pin_owners.get(&b)) {
                (Some(x), Some(y)) => x.iter().any(|i| y.contains(i)),
                _ => false,
            }
        };
        // Split every wire at the points on its interior (T-junctions).
        let mut segments: Vec<Segment> = Vec::new();
        for &(item, a, b) in &wires {
            let cands: Box<dyn Iterator<Item = &Point>> = if a.y == b.y {
                Box::new(by_y.get(&a.y).into_iter().flatten())
            } else if a.x == b.x {
                Box::new(by_x.get(&a.x).into_iter().flatten())
            } else {
                Box::new(pts.iter())
            };
            let mut stops: Vec<Point> = vec![a, b];
            for p in cands {
                if in_segment_interior(*p, a, b) {
                    stops.push(*p);
                    *degree.entry(*p).or_default() += 2;
                }
            }
            let d = |p: &Point| ((p.x - a.x) as i64).abs() + ((p.y - a.y) as i64).abs();
            stops.sort_by_key(d);
            stops.dedup();
            if stops.len() == 1 {
                segments.push(Segment {
                    item,
                    a,
                    b,
                    kept: true,
                });
            }
            for w in stops.windows(2) {
                let kept = !same_symbol(w[0], w[1]);
                if kept {
                    dsu.union(ids[&w[0]], ids[&w[1]]);
                }
                segments.push(Segment {
                    item,
                    a: w[0],
                    b: w[1],
                    kept,
                });
            }
        }
        // LTspice's wire order: by the larger endpoint in (y, x), then the
        // smaller one.
        let key = |p: Point| (p.y, p.x);
        let seg_key = |s: &Segment| {
            let (ka, kb) = (key(s.a), key(s.b));
            (ka.max(kb), ka.min(kb))
        };
        segments.retain(|s| s.kept);
        segments.sort_by_key(seg_key);
        // Same-name flags.
        let mut first_by_name: HashMap<&str, usize> = HashMap::new();
        for (_, p, name) in &flags {
            let pid = ids[p];
            match first_by_name.get(name.as_str()) {
                Some(&q) => dsu.union(q, pid),
                None => {
                    first_by_name.insert(name.as_str(), pid);
                }
            }
        }
        // N### numbers are allocated before shorts (0-ohm resistors) merge
        // nets, so a merged net leaves a gap in the numbering.
        let mut pre_number: HashMap<usize, usize> = HashMap::new();
        {
            let flagged: std::collections::HashSet<usize> =
                flags.iter().map(|(_, p, _)| dsu.find(ids[p])).collect();
            let mut next = 0;
            for s in &segments {
                let r = dsu.find(ids[&s.a]);
                if !flagged.contains(&r) && !pre_number.contains_key(&r) {
                    next += 1;
                    pre_number.insert(r, next);
                }
            }
        }
        let pre_root: Vec<usize> = (0..pts.len()).map(|k| dsu.find(k)).collect();
        // Shorted symbols.
        let mut short_first: HashMap<usize, usize> = HashMap::new();
        for (r, p, _) in &pins {
            if is_short(r.item) {
                let pid = ids[p];
                match short_first.get(&r.item) {
                    Some(&q) => dsu.union(q, pid),
                    None => {
                        short_first.insert(r.item, pid);
                    }
                }
            }
        }
        // Group into nets.
        let mut root_net: HashMap<usize, usize> = HashMap::new();
        let mut nets: Vec<Net> = Vec::new();
        let mut net_of = |pid: usize, dsu: &mut Dsu, nets: &mut Vec<Net>| -> usize {
            let r = dsu.find(pid);
            *root_net.entry(r).or_insert_with(|| {
                nets.push(Net {
                    name: String::new(),
                    kind: NetKind::Floating,
                    points: Vec::new(),
                    pins: Vec::new(),
                    wires: Vec::new(),
                    flags: Vec::new(),
                });
                nets.len() - 1
            })
        };
        let mut c = Connectivity::default();
        for (k, p) in pts.iter().enumerate() {
            let n = net_of(k, &mut dsu, &mut nets);
            nets[n].points.push(*p);
        }
        for s in &segments {
            let n = net_of(ids[&s.a], &mut dsu, &mut nets);
            if !nets[n].wires.contains(&s.item) {
                nets[n].wires.push(s.item);
            }
            c.item_net.entry(s.item).or_insert(n);
        }
        for (i, p, _) in &flags {
            let n = net_of(ids[p], &mut dsu, &mut nets);
            nets[n].flags.push(*i);
            c.item_net.insert(*i, n);
        }
        for (r, p, _) in &pins {
            let n = net_of(ids[p], &mut dsu, &mut nets);
            nets[n].pins.push(*r);
            c.pin_net.insert(*r, n);
        }
        // Label names, per net before shorts: flags not on any wire first
        // (file order), then walk the segments in order; the last flag seen
        // at a segment end wins.
        let mut flags_at: HashMap<Point, Vec<usize>> = HashMap::new();
        for (k, (_, p, _)) in flags.iter().enumerate() {
            flags_at.entry(*p).or_default().push(k);
        }
        let mut lab: HashMap<usize, usize> = HashMap::new();
        let on_wire: std::collections::HashSet<Point> =
            segments.iter().flat_map(|s| [s.a, s.b]).collect();
        for (k, (_, p, _)) in flags.iter().enumerate() {
            if !on_wire.contains(p) {
                lab.insert(pre_root[ids[p]], k);
            }
        }
        for s in &segments {
            let mut here: Vec<usize> = Vec::new();
            for p in [s.a, s.b] {
                here.extend(flags_at.get(&p).into_iter().flatten().copied());
            }
            here.sort_unstable();
            if let Some(&k) = here.last() {
                lab.insert(pre_root[ids[&s.a]], k);
            }
        }
        // Shorts merge nets in file order. A label beats a number; between
        // two labels (or two numbers) the side of the later pin wins.
        let mut d2 = Dsu(pre_root.clone());
        let mut numb: HashMap<usize, usize> = pre_number.clone();
        let mut short_pins: Vec<&(PinRef, Point, i32)> =
            pins.iter().filter(|(r, _, _)| is_short(r.item)).collect();
        short_pins.sort_by_key(|(r, _, o)| (r.item, *o, r.pin));
        for w in short_pins.windows(2) {
            if w[0].0.item != w[1].0.item {
                continue;
            }
            let (ra, rb) = (d2.find(ids[&w[0].1]), d2.find(ids[&w[1].1]));
            if ra == rb {
                continue;
            }
            let l = lab.get(&rb).or(lab.get(&ra)).copied();
            let n = numb.get(&rb).or(numb.get(&ra)).copied();
            d2.union(ra, rb);
            let r = d2.find(ra);
            if let Some(l) = l {
                lab.insert(r, l);
            }
            if let Some(n) = n {
                numb.insert(r, n);
            }
        }
        let mut label: HashMap<usize, usize> = HashMap::new();
        for k in 0..pts.len() {
            let r = d2.find(k);
            if let Some(&l) = lab.get(&r) {
                label.insert(net_of(k, &mut dsu, &mut nets), l);
            }
        }
        for (k, net) in nets.iter_mut().enumerate() {
            let ground = net
                .flags
                .iter()
                .any(|&i| matches!(&sch.items[i], AscItem::Flag(f) if f.name == "0"));
            if ground {
                net.name = "0".into();
                net.kind = NetKind::Ground;
            } else if let Some(&f) = label.get(&k) {
                net.name = flags[f].2.clone();
                net.kind = NetKind::Label;
            } else if !net.wires.is_empty() {
                net.kind = NetKind::Auto;
            } else if net.pins.len() >= 2 {
                net.kind = NetKind::PinOnly;
            } else if net.pins.len() == 1 {
                net.kind = NetKind::Unconnected;
            }
        }
        // N###: numbers were allocated before shorts merged nets.
        let mut num: HashMap<usize, usize> = HashMap::new();
        for k in 0..pts.len() {
            if let Some(&n) = numb.get(&d2.find(k)) {
                num.insert(net_of(k, &mut dsu, &mut nets), n);
            }
        }
        for (k, net) in nets.iter_mut().enumerate() {
            if net.kind == NetKind::Auto
                && let Some(n) = num.get(&k)
            {
                net.name = format!("N{n:03}");
            }
        }
        // P### in element order.
        let mut ordered_pins = pins.clone();
        ordered_pins.sort_by_key(|(r, _, order)| (r.item, *order, r.pin));
        let mut pnum = 0;
        for (r, _, _) in &ordered_pins {
            let n = c.pin_net[r];
            if nets[n].kind == NetKind::PinOnly && nets[n].name.is_empty() {
                pnum += 1;
                nets[n].name = format!("P{pnum:03}");
            }
        }
        let mut j: Vec<Point> = degree
            .into_iter()
            .filter(|&(_, d)| d >= 3)
            .map(|(p, _)| p)
            .collect();
        j.sort_by_key(|p| (p.y, p.x));
        c.junctions = j;
        c.nets = nets;
        c
    }

    /// The net a pin is on.
    pub fn net_of_pin(&self, item: usize, pin: usize) -> Option<&Net> {
        self.pin_net
            .get(&PinRef { item, pin })
            .map(|&n| &self.nets[n])
    }

    /// Find the net with a given name (case-insensitive).
    pub fn net_by_name(&self, name: &str) -> Option<&Net> {
        self.nets.iter().find(|n| n.name.eq_ignore_ascii_case(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn res() -> Symbol {
        Symbol::parse_str(
            "Version 4\nSymbolType CELL\nSYMATTR Prefix R\nPIN 16 16 NONE 0\nPINATTR PinName A\nPINATTR SpiceOrder 1\nPIN 16 96 NONE 0\nPINATTR PinName B\nPINATTR SpiceOrder 2\n",
        )
    }

    fn build(src: &str) -> (Schematic, Connectivity) {
        let sch = Schematic::parse(src.as_bytes());
        let r = res();
        let c = Connectivity::build(&sch, |_| Some(&r));
        (sch, c)
    }

    fn pin_name(sch: &Schematic, c: &Connectivity, inst: &str, pin: usize) -> String {
        let item = sch
            .items
            .iter()
            .position(|it| matches!(it, AscItem::Symbol(s) if s.inst_name() == inst))
            .unwrap();
        c.net_of_pin(item, pin).map(|n| n.name.clone()).unwrap()
    }

    #[test]
    fn t_junction_and_crossing() {
        // R1.A at (0,0) on the left end of a wire; a second wire's endpoint
        // lands mid-way (T); R2.A hangs off that wire. A crossing wire does not
        // connect.
        let src = "Version 4\nSHEET 1 1 1\nWIRE 0 0 160 0\nWIRE 80 0 80 -96\nWIRE 32 -48 32 48\nFLAG 0 80 0\nSYMBOL res -16 -16 R0\nSYMATTR InstName R1\nSYMBOL res 64 -192 R0\nSYMATTR InstName R2\nSYMBOL res 16 32 R0\nSYMATTR InstName R3\n";
        let (sch, c) = build(src);
        assert_eq!(pin_name(&sch, &c, "R1", 0), pin_name(&sch, &c, "R2", 1));
        assert_ne!(pin_name(&sch, &c, "R1", 0), pin_name(&sch, &c, "R3", 0));
        assert_eq!(pin_name(&sch, &c, "R1", 1), "0");
        assert!(c.junctions.contains(&Point::new(80, 0)));
    }

    #[test]
    fn naming_rules() {
        // Net order follows each wire's larger endpoint (y, x).
        let src = "Version 4\nSHEET 1 1 1\nWIRE 0 0 0 160\nWIRE 96 128 96 32\nWIRE 480 -32 480 -16\nWIRE 600 0 700 0\nFLAG 600 0 ZZZ\nFLAG 700 0 AAA\nFLAG 700 0 0x\nSYMBOL res -16 144 R0\nSYMATTR InstName R1\nSYMBOL res 80 112 R0\nSYMATTR InstName R2\nSYMBOL res 464 -32 R0\nSYMATTR InstName R3\nSYMBOL res 584 -16 R0\nSYMATTR InstName R4\nSYMBOL res 800 0 R0\nSYMATTR InstName R5\nSYMBOL res 800 80 R0\nSYMATTR InstName R6\n";
        let (sch, c) = build(src);
        assert_eq!(pin_name(&sch, &c, "R3", 0), "N001");
        assert_eq!(pin_name(&sch, &c, "R2", 0), "N002");
        assert_eq!(pin_name(&sch, &c, "R1", 0), "N003");
        assert_eq!(pin_name(&sch, &c, "R4", 0), "0x"); // last flag wins
        assert_eq!(pin_name(&sch, &c, "R5", 1), "P001"); // pin-to-pin
        assert_eq!(
            c.net_of_pin(sch.items.len() - 1, 1).unwrap().kind,
            NetKind::Unconnected
        );
    }
}
