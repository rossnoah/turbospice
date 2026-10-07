/**
 * Electrical connection points: junction dots and unconnected pins.
 *
 * Connection rules (asc.md §3 WIRE): wires connect where an endpoint lands on
 * another wire's endpoint, a pin, a flag, or the interior of another wire
 * (T-junction). A junction dot is drawn where three or more conductors meet:
 * each wire end and each pin counts once, a wire passing through counts twice.
 */
import type { Flag, Point, Schematic, Wire } from "../model/schematic";
import { onSegmentInterior, pointKey } from "./geometry";

/**
 * The wires and flags of one net (Highlight Net, Delete Net), found by
 * walking wires through shared points and T-junctions, and across net labels
 * with the same name. Device pins don't conduct, so the walk stops at parts.
 * Starts from wire or flag ids.
 */
export function netItems(sch: Pick<Schematic, "wires" | "flags">, start: Iterable<string>): { wires: Set<string>; flags: Set<string> } {
  const wires = new Set<string>();
  const flags = new Set<string>();
  const byId = new Map(sch.wires.map((w) => [w.id, w]));
  const flagById = new Map(sch.flags.map((f) => [f.id, f]));
  const ends = new Map<string, Wire[]>();
  for (const w of sch.wires) {
    for (const k of [pointKey(w.x1, w.y1), pointKey(w.x2, w.y2)]) {
      const l = ends.get(k);
      if (l) l.push(w);
      else ends.set(k, [w]);
    }
  }
  const endPts = [...ends].map(([k, list]) => {
    const [x, y] = k.split(",").map(Number);
    return { x, y, list };
  });
  const flagsAt = new Map<string, Flag[]>();
  const flagsNamed = new Map<string, Flag[]>();
  for (const f of sch.flags) {
    const k = pointKey(f.x, f.y);
    flagsAt.set(k, [...(flagsAt.get(k) ?? []), f]);
    const n = f.name.toLowerCase();
    flagsNamed.set(n, [...(flagsNamed.get(n) ?? []), f]);
  }
  const index = new WireIndex(sch.wires);
  const seenPts = new Set<string>();
  const queue: Point[] = [];
  const visitPoint = (p: Point) => {
    const k = pointKey(p.x, p.y);
    if (seenPts.has(k)) return;
    seenPts.add(k);
    queue.push(p);
  };
  const addWire = (w: Wire) => {
    if (wires.has(w.id)) return;
    wires.add(w.id);
    visitPoint({ x: w.x1, y: w.y1 });
    visitPoint({ x: w.x2, y: w.y2 });
    // Points on this wire's interior (T-junction ends and flags) belong to it too.
    for (const { x, y, list } of endPts) if (onSegmentInterior(x, y, w.x1, w.y1, w.x2, w.y2)) for (const o of list) addWire(o);
    for (const f of sch.flags) if (onSegmentInterior(f.x, f.y, w.x1, w.y1, w.x2, w.y2)) addFlag(f);
  };
  const addFlag = (f: Flag) => {
    if (flags.has(f.id)) return;
    flags.add(f.id);
    visitPoint(f);
    for (const g of flagsNamed.get(f.name.toLowerCase()) ?? []) addFlag(g);
  };
  for (const id of start) {
    const w = byId.get(id);
    if (w) addWire(w);
    const f = flagById.get(id);
    if (f) addFlag(f);
  }
  while (queue.length) {
    const p = queue.pop()!;
    const k = pointKey(p.x, p.y);
    for (const w of ends.get(k) ?? []) addWire(w);
    for (const w of index.throughInterior(p.x, p.y)) addWire(w);
    for (const f of flagsAt.get(k) ?? []) addFlag(f);
  }
  return { wires, flags };
}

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
