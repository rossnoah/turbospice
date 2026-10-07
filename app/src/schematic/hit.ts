/**
 * Hit testing against a Scene. A linear scan is plenty for schematics of a
 * few thousand items; `hitTest`/`itemsInRect` are the only entry points, so a
 * spatial index can replace the scan without touching callers.
 *
 * Priority (REQUIREMENTS 3, LTspice behaviour on overlap):
 *
 * 1. **Points** within the tolerance: symbol pins, flag anchors, wire ends
 *    and junctions. The nearest point wins; on a tie a symbol pin beats a flag,
 *    which beats a wire end, so a part wins over the wire attached at its pin.
 * 2. Otherwise the **nearest** item across all kinds. Strokes (wires, bus taps,
 *    annotation shapes) measure the distance to the line. Boxes (attribute
 *    text, data labels, text, part bodies) count as distance 0 inside, plus a
 *    small bias, so a click right on a wire that crosses a text box still
 *    takes the wire. Flags (ground, COM, labels, ports) are solid: inside
 *    their box they beat the wire they sit on. On a tie the more specific item
 *    wins: attribute text and flags, then wires, then text, then part bodies
 *    (topmost first).
 */
import type { Point, Shape } from "../model/schematic";
import { distToSegment, pointKey, rectContainsPoint, rectContainsRect, rectFromPoints, type Rect } from "./geometry";
import type { Selection } from "./ops";
import type { Scene } from "./scene";

export type ItemKind = "symbol" | "wire" | "flag" | "text" | "shape" | "dataflag" | "bustap";

/** Which part of an item a hit landed on. */
export type HitPart = "body" | "pin" | "attr" | "end" | "junction" | "anchor";

export interface Hit {
  kind: ItemKind;
  id: string;
  /** For symbols: the attribute window whose text was hit. */
  attrId?: number;
  /** The part of the item (undefined = the item as a whole). */
  part?: HitPart;
  /** Symbol pin index (part "pin"). */
  pin?: number;
  /** Wire end bit (part "end"/"junction"): 1 = (x1,y1), 2 = (x2,y2). */
  end?: 1 | 2;
  /** The exact point hit (pin, wire end, junction, flag anchor). */
  point?: Point;
}

/** Distance from p to a rectangle (0 inside). */
export function rectDistance(r: Rect, p: Point): number {
  const dx = Math.max(r.x0 - p.x, 0, p.x - r.x1);
  const dy = Math.max(r.y0 - p.y, 0, p.y - r.y1);
  return Math.hypot(dx, dy);
}

function shapeDistance(s: Shape, p: Point): number {
  const [x1, y1, x2, y2] = s.pts;
  switch (s.type) {
    case "LINE":
      return distToSegment(p, x1, y1, x2, y2);
    case "RECTANGLE":
      return Math.min(
        distToSegment(p, x1, y1, x2, y1),
        distToSegment(p, x2, y1, x2, y2),
        distToSegment(p, x2, y2, x1, y2),
        distToSegment(p, x1, y2, x1, y1),
      );
    default: {
      const cx = (x1 + x2) / 2;
      const cy = (y1 + y2) / 2;
      const rx = Math.abs(x2 - x1) / 2 || 1;
      const ry = Math.abs(y2 - y1) / 2 || 1;
      const r = Math.hypot((p.x - cx) / rx, (p.y - cy) / ry);
      return Math.abs(r - 1) * Math.min(rx, ry);
    }
  }
}

/** Tie-break ranks (lower wins). */
const RANK = {
  pin: 0,
  flagAnchor: 1,
  wireEnd: 2,
  attr: 3,
  flag: 3,
  dataflag: 3,
  wire: 4,
  bustap: 4,
  shape: 5,
  text: 6,
  body: 7,
} as const;

interface Candidate {
  d: number;
  rank: number;
  /** Later candidates of equal rank and distance win (drawn on top). */
  order: number;
  hit: Hit;
}

/** All hit candidates under `p` (unsorted). Exposed for tests and the hover overlay. */
export function hitCandidates(scene: Scene, p: Point, tol: number): { points: Candidate[]; others: Candidate[] } {
  const points: Candidate[] = [];
  const others: Candidate[] = [];
  const bias = tol * 0.5;
  let order = 0;
  const pt = (q: Point, rank: number, hit: Hit) => {
    const d = Math.hypot(q.x - p.x, q.y - p.y);
    if (d <= tol) points.push({ d, rank, order: order++, hit: { ...hit, point: { x: q.x, y: q.y } } });
  };
  const box = (r: Rect, rank: number, hit: Hit, solid = false) => {
    const d = rectDistance(r, p);
    if (d <= tol / 2) others.push({ d: solid ? d : d + bias, rank, order: order++, hit });
  };
  const stroke = (d: number, rank: number, hit: Hit) => {
    if (d <= tol) others.push({ d, rank, order: order++, hit });
  };

  // ---- points
  for (const g of scene.symbols) g.pins.forEach((q, i) => pt(q, RANK.pin, { kind: "symbol", id: g.inst.id, part: "pin", pin: i }));
  for (const f of scene.flags) pt(f.flag, RANK.flagAnchor, { kind: "flag", id: f.flag.id, part: "anchor" });
  const degree = scene.conn.degree;
  for (const w of scene.sch.wires) {
    const ends: [1 | 2, number, number][] = [
      [1, w.x1, w.y1],
      [2, w.x2, w.y2],
    ];
    for (const [bit, x, y] of ends) {
      const junction = (degree.get(pointKey(x, y)) ?? 0) >= 3;
      pt({ x, y }, RANK.wireEnd, { kind: "wire", id: w.id, part: junction ? "junction" : "end", end: bit });
    }
  }

  // ---- strokes and boxes
  for (const g of scene.symbols) {
    for (const t of g.texts) {
      if (t.role === "pinname" || t.role === "symtext") continue;
      box(t.box, RANK.attr, { kind: "symbol", id: g.inst.id, attrId: t.attrId, part: "attr" });
    }
  }
  // Flags are small symbols drawn over their wire (a ground hangs over a wire
  // coming up from below): they win over the wire inside their box.
  for (const f of scene.flags) box(f.box, RANK.flag, { kind: "flag", id: f.flag.id, part: "body" }, true);
  for (const d of scene.dataflags) box(d.box, RANK.dataflag, { kind: "dataflag", id: d.flag.id, part: "body" });
  for (const w of scene.sch.wires) stroke(distToSegment(p, w.x1, w.y1, w.x2, w.y2), RANK.wire, { kind: "wire", id: w.id, part: "body" });
  for (const b of scene.sch.bustaps) stroke(distToSegment(p, b.x1, b.y1, b.x2, b.y2), RANK.bustap, { kind: "bustap", id: b.id, part: "body" });
  for (const s of scene.sch.shapes) stroke(shapeDistance(s, p), RANK.shape, { kind: "shape", id: s.id, part: "body" });
  for (const t of scene.texts) box(t.placed.box, RANK.text, { kind: "text", id: t.item.id, part: "body" });
  for (const g of scene.symbols) box(g.body, RANK.body, { kind: "symbol", id: g.inst.id, part: "body" });
  return { points, others };
}

function best(cands: Candidate[]): Candidate | null {
  let b: Candidate | null = null;
  for (const c of cands) {
    if (!b) {
      b = c;
      continue;
    }
    const dd = c.d - b.d;
    if (dd < -1e-9 || (Math.abs(dd) <= 1e-9 && (c.rank < b.rank || (c.rank === b.rank && c.order > b.order)))) b = c;
  }
  return b;
}

/** The item a click at `p` acts on (`tol` in schematic units), or null. */
export function hitTest(scene: Scene, p: Point, tol: number): Hit | null {
  const { points, others } = hitCandidates(scene, p, tol);
  return (best(points) ?? best(others))?.hit ?? null;
}

/** Two hits name the same target (same item and part). */
export function sameHit(a: Hit | null, b: Hit | null): boolean {
  if (!a || !b) return a === b;
  return a.kind === b.kind && a.id === b.id && a.part === b.part && a.attrId === b.attrId && a.pin === b.pin && a.end === b.end;
}

/** A short description of what a click would act on ("R1 pin 2", "wire end"…), for the status bar. */
export function describeHit(scene: Scene, h: Hit): string {
  if (h.kind === "symbol") {
    const g = scene.symbolById.get(h.id);
    const name = g?.inst.attrs.find(([k]) => k.toLowerCase() === "instname")?.[1] ?? g?.inst.name ?? "part";
    if (h.part === "pin") {
      const pin = g?.def?.pins[h.pin ?? 0];
      return `${name} pin ${pin?.name || (h.pin ?? 0) + 1}`;
    }
    if (h.part === "attr") {
      const t = g?.texts.find((x) => x.attrId === h.attrId);
      return `${name} ${h.attrId === 0 ? "name" : h.attrId === 3 ? "value" : "attribute"} text${t ? ` "${t.text}"` : ""}`;
    }
    return name;
  }
  if (h.kind === "wire") return h.part === "junction" ? "junction" : h.part === "end" ? "wire end" : "wire";
  if (h.kind === "flag") {
    const f = scene.sch.flags.find((x) => x.id === h.id);
    if (!f) return "label";
    if (f.name === "0") return "ground";
    return f.iopin ? `port ${f.name}` : `label ${f.name}`;
  }
  if (h.kind === "text") return scene.sch.texts.find((x) => x.id === h.id)?.kind === "directive" ? "SPICE directive" : "comment";
  if (h.kind === "dataflag") return ".op data label";
  if (h.kind === "bustap") return "bus tap";
  return "shape";
}

/**
 * Items enclosed by a box. With `partialWires`, wire endpoints inside the box
 * are picked individually (for stretching) when the whole wire isn't inside.
 */
export function itemsInRect(scene: Scene, r: Rect, partialWires: boolean): Selection {
  const ids = new Set<string>();
  const wireEnds = new Map<string, number>();
  const inside = (x: number, y: number) => rectContainsPoint(r, { x, y });
  for (const g of scene.symbols) if (rectContainsRect(r, g.body)) ids.add(g.inst.id);
  for (const w of scene.sch.wires) {
    const a = inside(w.x1, w.y1);
    const b = inside(w.x2, w.y2);
    if (a && b) ids.add(w.id);
    else if (partialWires && (a || b)) wireEnds.set(w.id, (a ? 1 : 0) | (b ? 2 : 0));
  }
  for (const f of scene.sch.flags) if (inside(f.x, f.y)) ids.add(f.id);
  for (const d of scene.sch.dataflags) if (inside(d.x, d.y)) ids.add(d.id);
  for (const t of scene.sch.texts) if (inside(t.x, t.y)) ids.add(t.id);
  for (const b of scene.sch.bustaps) if (inside(b.x1, b.y1) && inside(b.x2, b.y2)) ids.add(b.id);
  for (const s of scene.sch.shapes) {
    const bb = rectFromPoints({ x: s.pts[0], y: s.pts[1] }, { x: s.pts[2], y: s.pts[3] });
    if (rectContainsRect(r, bb)) ids.add(s.id);
  }
  return { ids, wireEnds };
}

/** Bounding box of selected items (anchors, bodies, wire ends). */
export function selectionBounds(scene: Scene, sel: Selection): Rect | null {
  const pts: Point[] = [];
  for (const g of scene.symbols) {
    if (!sel.ids.has(g.inst.id)) continue;
    pts.push({ x: g.body.x0, y: g.body.y0 }, { x: g.body.x1, y: g.body.y1 });
  }
  for (const w of scene.sch.wires) {
    const bits = sel.ids.has(w.id) ? 3 : (sel.wireEnds.get(w.id) ?? 0);
    if (bits & 1) pts.push({ x: w.x1, y: w.y1 });
    if (bits & 2) pts.push({ x: w.x2, y: w.y2 });
  }
  for (const f of scene.sch.flags) if (sel.ids.has(f.id)) pts.push(f);
  for (const d of scene.sch.dataflags) if (sel.ids.has(d.id)) pts.push(d);
  for (const t of scene.sch.texts) if (sel.ids.has(t.id)) pts.push(t);
  for (const b of scene.sch.bustaps) if (sel.ids.has(b.id)) pts.push({ x: b.x1, y: b.y1 }, { x: b.x2, y: b.y2 });
  for (const s of scene.sch.shapes) if (sel.ids.has(s.id)) pts.push({ x: s.pts[0], y: s.pts[1] }, { x: s.pts[2], y: s.pts[3] });
  if (!pts.length) return null;
  let r = rectFromPoints(pts[0], pts[0]);
  for (const p of pts) r = { x0: Math.min(r.x0, p.x), y0: Math.min(r.y0, p.y), x1: Math.max(r.x1, p.x), y1: Math.max(r.y1, p.y) };
  return r;
}

/** Whether `p` is an existing electrical connection point (pin, wire, flag). */
export function isConnectionPoint(scene: Scene, p: Point): boolean {
  for (const f of scene.sch.flags) if (f.x === p.x && f.y === p.y) return true;
  for (const g of scene.symbols) for (const q of g.pins) if (q.x === p.x && q.y === p.y) return true;
  for (const w of scene.sch.wires) if (distToSegment(p, w.x1, w.y1, w.x2, w.y2) < 0.5) return true;
  return false;
}

/** Whether pin `pin` of symbol `id` has nothing connected (LTspice 26: clicking it starts a wire). */
export function isFreePin(scene: Scene, id: string, pin: number): boolean {
  const q = scene.symbolById.get(id)?.pins[pin];
  if (!q) return false;
  return scene.conn.unconnectedPins.some((u) => u.x === q.x && u.y === q.y);
}
