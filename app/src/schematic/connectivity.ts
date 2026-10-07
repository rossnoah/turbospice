/**
 * Electrical connection points: junction dots and unconnected pins.
 *
 * Connection rules (asc.md §3 WIRE): wires connect where an endpoint lands on
 * another wire's endpoint, a pin, a flag, or the interior of another wire
 * (T-junction). A junction dot is drawn where three or more conductors meet:
 * each wire end and each pin counts once, a wire passing through counts twice.
 */
import type { Point, Wire } from "../model/schematic";
import { onSegmentInterior, pointKey } from "./geometry";

/** Bucketed wire index for "which wires pass through this point" queries. */
export class WireIndex {
  private horiz = new Map<number, Wire[]>();
  private vert = new Map<number, Wire[]>();
  private diag: Wire[] = [];

  constructor(wires: readonly Wire[]) {
    for (const w of wires) {
      if (w.y1 === w.y2) push(this.horiz, w.y1, w);
      else if (w.x1 === w.x2) push(this.vert, w.x1, w);
      else this.diag.push(w);
    }
  }

  /** Wires whose interior (not an endpoint) contains (x, y). */
  throughInterior(x: number, y: number): Wire[] {
    const out: Wire[] = [];
    const test = (w: Wire) => {
      if (onSegmentInterior(x, y, w.x1, w.y1, w.x2, w.y2)) out.push(w);
    };
    this.horiz.get(y)?.forEach(test);
    this.vert.get(x)?.forEach(test);
    this.diag.forEach(test);
    return out;
  }
}

function push<K, V>(m: Map<K, V[]>, k: K, v: V): void {
  const l = m.get(k);
  if (l) l.push(v);
  else m.set(k, [v]);
}

export interface Connectivity {
  junctions: Point[];
  /** Pins with nothing attached. */
  unconnectedPins: Point[];
  /** Number of conductors (wire ends + pins + 2×pass-through) at a point key. */
  degree: Map<string, number>;
}

export function computeConnectivity(wires: readonly Wire[], pins: readonly Point[], flags: readonly Point[]): Connectivity {
  const index = new WireIndex(wires);
  const ends = new Map<string, number>();
  const pinCount = new Map<string, number>();
  const pts = new Map<string, Point>();
  for (const w of wires) {
    for (const [x, y] of [
      [w.x1, w.y1],
      [w.x2, w.y2],
    ]) {
      const k = pointKey(x, y);
      ends.set(k, (ends.get(k) ?? 0) + 1);
      pts.set(k, { x, y });
    }
  }
  for (const p of pins) {
    const k = pointKey(p.x, p.y);
    pinCount.set(k, (pinCount.get(k) ?? 0) + 1);
    pts.set(k, p);
  }
  const flagSet = new Set(flags.map((f) => pointKey(f.x, f.y)));
  const degree = new Map<string, number>();
  const junctions: Point[] = [];
  for (const [k, p] of pts) {
    const through = index.throughInterior(p.x, p.y).length;
    const d = (ends.get(k) ?? 0) + (pinCount.get(k) ?? 0) + 2 * through;
    degree.set(k, d);
    if (d >= 3) junctions.push(p);
  }
  const unconnectedPins: Point[] = [];
  for (const p of pins) {
    const k = pointKey(p.x, p.y);
    if ((pinCount.get(k) ?? 0) > 1 || ends.has(k) || flagSet.has(k)) continue;
    if (index.throughInterior(p.x, p.y).length > 0) continue;
    unconnectedPins.push(p);
  }
  return { junctions, unconnectedPins, degree };
}
