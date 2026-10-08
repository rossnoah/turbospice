/**
 * Label decluttering (REVIEW-2 G-16): a symbol's attribute text (instance
 * name, value, other attributes) placed at its symbol's default window can
 * land on a wire, a data label, a net label or another part's text. Such a
 * label is nudged, for display only, to the nearest nearby spot that is
 * clear (or much clearer). The file never changes. Instance WINDOW lines
 * count too: LTspice writes them whenever a part is rotated or mirrored, so
 * they rarely mean "exactly here"; Tidy Attribute Labels turns this off.
 */
import type { Wire } from "../model/schematic";
import { rectIntersects, type Rect } from "./geometry";
import type { SymbolGeom } from "./scene";

/** A rectangle that labels avoid, with a weight (own body: lighter). */
interface Obstacle {
  r: Rect;
  w: number;
  /** Owner symbol id (its own texts don't avoid each other's rectangles twice). */
  owner?: string;
  /** The text itself when this obstacle is a movable label. */
  self?: object;
}

const CELL = 128;

/** A uniform grid of obstacles and wire segments for local queries. */
class Grid {
  private rects = new Map<string, Obstacle[]>();
  private segs = new Map<string, Wire[]>();
  private keys(r: Rect): string[] {
    const out: string[] = [];
    const x0 = Math.floor(r.x0 / CELL);
    const x1 = Math.floor(r.x1 / CELL);
    const y0 = Math.floor(r.y0 / CELL);
    const y1 = Math.floor(r.y1 / CELL);
    // Very large items (sheet-wide comments) go in one bucket checked by everything.
    if ((x1 - x0 + 1) * (y1 - y0 + 1) > 400) return ["*"];
    for (let x = x0; x <= x1; x++) for (let y = y0; y <= y1; y++) out.push(`${x},${y}`);
    return out;
  }
  addRect(o: Obstacle): void {
    for (const k of this.keys(o.r)) {
      const l = this.rects.get(k);
      if (l) l.push(o);
      else this.rects.set(k, [o]);
    }
  }
  removeRect(o: Obstacle): void {
    for (const k of this.keys(o.r)) {
      const l = this.rects.get(k);
      const i = l ? l.indexOf(o) : -1;
      if (l && i >= 0) l.splice(i, 1);
    }
  }
  addWire(w: Wire): void {
    const r = { x0: Math.min(w.x1, w.x2), y0: Math.min(w.y1, w.y2), x1: Math.max(w.x1, w.x2), y1: Math.max(w.y1, w.y2) };
    for (const k of this.keys(r)) {
      const l = this.segs.get(k);
      if (l) l.push(w);
      else this.segs.set(k, [w]);
    }
  }
  near(r: Rect): { rects: Obstacle[]; wires: Wire[] } {
    const rects = new Set<Obstacle>();
    const wires = new Set<Wire>();
    for (const k of [...this.keys(r), "*"]) {
      for (const o of this.rects.get(k) ?? []) rects.add(o);
      for (const w of this.segs.get(k) ?? []) wires.add(w);
    }
    return { rects: [...rects], wires: [...wires] };
  }
}

function overlap(a: Rect, b: Rect): number {
  const w = Math.min(a.x1, b.x1) - Math.max(a.x0, b.x0);
  const h = Math.min(a.y1, b.y1) - Math.max(a.y0, b.y0);
  return w > 0 && h > 0 ? w * h : 0;
}

/** Whether an axis-aligned or diagonal wire passes through the rectangle. */
export function segmentHitsRect(w: Pick<Wire, "x1" | "y1" | "x2" | "y2">, r: Rect): boolean {
  // Liang–Barsky clip of the segment against the rectangle.
  let t0 = 0;
  let t1 = 1;
  const dx = w.x2 - w.x1;
  const dy = w.y2 - w.y1;
  const clip = (p: number, q: number): boolean => {
    if (p === 0) return q >= 0;
    const t = q / p;
    if (p < 0) {
      if (t > t1) return false;
      if (t > t0) t0 = t;
    } else {
      if (t < t0) return false;
      if (t < t1) t1 = t;
    }
    return true;
  };
  return clip(-dx, w.x1 - r.x0) && clip(dx, r.x1 - w.x1) && clip(-dy, w.y1 - r.y0) && clip(dy, r.y1 - w.y1) && t1 > t0;
}

function shift(r: Rect, dx: number, dy: number): Rect {
  return { x0: r.x0 + dx, y0: r.y0 + dy, x1: r.x1 + dx, y1: r.y1 + dy };
}

/** Roles whose text follows a symbol window and may be nudged. */
const MOVABLE = new Set(["inst", "value", "attr"]);

/**
 * Nudge crowded attribute labels of `symbols` in place (their `place` and
 * `box`). `fixed`: other things labels must not cover (net labels, data
 * labels, free text). Returns how many labels moved.
 */
export function declutterLabels(symbols: SymbolGeom[], wires: readonly Wire[], fixed: Rect[]): number {
  const grid = new Grid();
  for (const w of wires) grid.addWire(w);
  for (const r of fixed) grid.addRect({ r, w: 1 });
  for (const g of symbols) grid.addRect({ r: g.body, w: 1, owner: g.inst.id });
  const labels: { g: SymbolGeom; t: SymbolGeom["texts"][number]; o: Obstacle }[] = [];
  for (const g of symbols)
    for (const t of g.texts) {
      const o: Obstacle = { r: t.box, w: 1, owner: g.inst.id, self: t };
      grid.addRect(o);
      if (MOVABLE.has(t.role) && !t.hidden && t.attrId !== undefined && g.def) labels.push({ g, t, o });
    }
  let moved = 0;
  for (const { g, t, o } of labels) {
    const em = t.em;
    // Wires keep clearance from the text, other labels a little less.
    const gap = em * 0.35;
    const tgap = em * 0.15;
    const ownBody = g.body;
    // Some symbols put text inside their body on purpose: only moving
    // further onto the own body costs (an outline through the text).
    const own0 = overlap(t.box, ownBody);
    const cost = (b: Rect): number => {
      const wb = { x0: b.x0 - gap, y0: b.y0 - gap, x1: b.x1 + gap, y1: b.y1 + gap };
      const tb = { x0: b.x0 - tgap, y0: b.y0 - tgap, x1: b.x1 + tgap, y1: b.y1 + tgap };
      const near = grid.near(wb);
      let c = Math.max(0, overlap(b, ownBody) - own0) * 0.5;
      for (const ob of near.rects) {
        if (ob === o || ob.self === t) continue;
        if (ob.owner === g.inst.id && !ob.self) continue;
        c += overlap(ob.self ? tb : b, ob.r);
      }
      for (const w of near.wires) if (segmentHitsRect(w, wb)) c += em * em * 0.35;
      return c;
    };
    const c0 = cost(t.box);
    if (c0 < em * em * 0.02) continue;
    let best = { c: c0, dx: 0, dy: 0 };
    const step = Math.max(4, Math.round(em * 0.25));
    const n = Math.ceil((em * 2.5) / step);
    const reach = n * step;
    for (let j = -n; j <= n; j++)
      for (let i = -n; i <= n; i++) {
        const dx = i * step;
        const dy = j * step;
        if (dx === 0 && dy === 0) continue;
        const box = shift(t.box, dx, dy);
        if (!rectIntersects(box, { x0: t.box.x0 - reach, y0: t.box.y0 - reach, x1: t.box.x1 + reach, y1: t.box.y1 + reach })) continue;
        // Prefer short moves: a little cost per unit of distance.
        const c = cost(box) + (Math.abs(dx) + Math.abs(dy)) * em * 0.004;
        if (c < best.c) best = { c, dx, dy };
      }
    if ((best.dx || best.dy) && best.c < c0 * 0.5) {
      grid.removeRect(o);
      t.place = { ...t.place, x: t.place.x + best.dx, y: t.place.y + best.dy };
      t.box = shift(t.box, best.dx, best.dy);
      t.nudged = { dx: best.dx, dy: best.dy };
      o.r = t.box;
      grid.addRect(o);
      moved++;
    }
  }
  return moved;
}
