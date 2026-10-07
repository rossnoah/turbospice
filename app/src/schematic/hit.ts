/**
 * Hit testing against a Scene. A linear scan is plenty for schematics of a
 * few thousand items; `hitTest`/`itemsInRect` are the only entry points, so a
 * spatial index can replace the scan without touching callers.
 */
import type { Point, Shape } from "../model/schematic";
import { distToSegment, rectContainsPoint, rectContainsRect, rectFromPoints, type Rect } from "./geometry";
import type { Selection } from "./ops";
import type { Scene } from "./scene";

export type ItemKind = "symbol" | "wire" | "flag" | "text" | "shape" | "dataflag" | "bustap";

export interface Hit {
  kind: ItemKind;
  id: string;
  /** For symbols: the attribute window whose text was hit. */
  attrId?: number;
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

/** Topmost item under `p` within `tol` schematic units. */
export function hitTest(scene: Scene, p: Point, tol: number): Hit | null {
  for (const f of scene.flags) if (rectContainsPoint(f.box, p, tol / 2)) return { kind: "flag", id: f.flag.id };
  let best: { d: number; id: string } | null = null;
  for (const w of scene.sch.wires) {
    const d = distToSegment(p, w.x1, w.y1, w.x2, w.y2);
    if (d <= tol && (!best || d < best.d)) best = { d, id: w.id };
  }
  if (best) return { kind: "wire", id: best.id };
  for (const g of scene.symbols) {
    for (const t of g.texts) {
      if (t.role !== "pinname" && t.role !== "symtext" && rectContainsPoint(t.box, p, tol / 2)) return { kind: "symbol", id: g.inst.id, attrId: t.attrId };
    }
  }
  for (const t of scene.texts) if (rectContainsPoint(t.placed.box, p, tol / 2)) return { kind: "text", id: t.item.id };
  for (const d of scene.dataflags) if (rectContainsPoint(d.box, p, tol / 2)) return { kind: "dataflag", id: d.flag.id };
  for (let i = scene.symbols.length - 1; i >= 0; i--) {
    const g = scene.symbols[i];
    if (rectContainsPoint(g.body, p, tol / 2)) return { kind: "symbol", id: g.inst.id };
  }
  for (const s of scene.sch.shapes) if (shapeDistance(s, p) <= tol) return { kind: "shape", id: s.id };
  for (const b of scene.sch.bustaps) if (distToSegment(p, b.x1, b.y1, b.x2, b.y2) <= tol) return { kind: "bustap", id: b.id };
  return null;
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
