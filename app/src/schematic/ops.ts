/**
 * Pure edit operations on the Schematic model. Each returns a new Schematic
 * (inputs are never mutated) so the history can keep snapshots.
 */
import {
  getAttr,
  newId,
  setAttr,
  type Point,
  type Provenance,
  type Schematic,
  type Shape,
  type SymbolDef,
  type SymbolInstance,
  type Wire,
} from "../model/schematic";
import { WireIndex } from "./connectivity";
import { IDENTITY, matApply, matDet, matMul, ORIENT_MAT, onSegmentInterior, orientFromMat, pointKey, type Mat } from "./geometry";

/** A set of picked items. Wires may be picked whole (ids) or by endpoint (stretch). */
export interface Selection {
  ids: Set<string>;
  /** Partially picked wires: bit 1 = (x1,y1), bit 2 = (x2,y2). */
  wireEnds: Map<string, number>;
}

export function emptySelection(): Selection {
  return { ids: new Set(), wireEnds: new Map() };
}

export function selectionOf(...ids: string[]): Selection {
  return { ids: new Set(ids), wireEnds: new Map() };
}

export function selectionSize(s: Selection): number {
  return s.ids.size + s.wireEnds.size;
}

export function cloneSchematic(s: Schematic): Schematic {
  return structuredClone(s);
}

/** Rigid transform about a pivot followed by a translation: p' = pivot + mat·(p − pivot) + d. */
export interface Xform {
  pivot: Point;
  mat: Mat;
  dx: number;
  dy: number;
}

export const identityXform = (): Xform => ({ pivot: { x: 0, y: 0 }, mat: IDENTITY, dx: 0, dy: 0 });

export function xformPoint(xf: Xform, x: number, y: number): Point {
  const r = matApply(xf.mat, x - xf.pivot.x, y - xf.pivot.y);
  return { x: xf.pivot.x + r.x + xf.dx, y: xf.pivot.y + r.y + xf.dy };
}

function xformShape(s: Shape, xf: Xform): Shape {
  const p = s.pts;
  const out: number[] = [];
  for (let i = 0; i + 1 < p.length; i += 2) {
    const q = xformPoint(xf, p[i], p[i + 1]);
    out.push(q.x, q.y);
  }
  // A mirror reverses the arc direction; swap start and end to keep it CCW.
  if (s.type === "ARC" && matDet(xf.mat) < 0 && out.length >= 8) out.splice(4, 4, out[6], out[7], out[4], out[5]);
  return { ...s, pts: out };
}

export type PinsOf = (inst: SymbolInstance) => Point[];

export interface XformOptions {
  /** Drag/stretch: wires attached to moved points follow. */
  stretch: boolean;
  /** World pin positions of a symbol instance. */
  pinsOf: PinsOf;
}

/** Move/rotate/mirror the selected items. */
export function applyXform(s: Schematic, sel: Selection, xf: Xform, opts: XformOptions): Schematic {
  const out = cloneSchematic(s);
  const moved = new Set<string>();
  const mark = (x: number, y: number) => moved.add(pointKey(x, y));
  const touchedPins: Point[] = [];

  for (const sym of out.symbols) {
    if (!sel.ids.has(sym.id)) continue;
    if (opts.stretch) {
      for (const p of opts.pinsOf(sym)) {
        mark(p.x, p.y);
        touchedPins.push(p);
      }
    }
    const p = xformPoint(xf, sym.x, sym.y);
    sym.x = p.x;
    sym.y = p.y;
    sym.orient = orientFromMat(matMul(xf.mat, ORIENT_MAT[sym.orient]));
  }
  for (const w of out.wires) {
    const bits = sel.ids.has(w.id) ? 3 : (sel.wireEnds.get(w.id) ?? 0);
    if (bits & 1) mark(w.x1, w.y1);
    if (bits & 2) mark(w.x2, w.y2);
  }
  for (const f of out.flags) if (sel.ids.has(f.id)) mark(f.x, f.y);

  // Pins of unselected symbols that touch a moved pin directly: keep them connected with a new wire.
  const stayingPins = new Set<string>();
  if (opts.stretch && touchedPins.length) {
    for (const sym of s.symbols) if (!sel.ids.has(sym.id)) for (const p of opts.pinsOf(sym)) stayingPins.add(pointKey(p.x, p.y));
  }

  for (const w of out.wires) {
    let bits = sel.ids.has(w.id) ? 3 : (sel.wireEnds.get(w.id) ?? 0);
    if (opts.stretch) {
      if (moved.has(pointKey(w.x1, w.y1))) bits |= 1;
      if (moved.has(pointKey(w.x2, w.y2))) bits |= 2;
    }
    if (bits & 1) ({ x: w.x1, y: w.y1 } = xformPoint(xf, w.x1, w.y1));
    if (bits & 2) ({ x: w.x2, y: w.y2 } = xformPoint(xf, w.x2, w.y2));
  }
  for (const f of out.flags) {
    if (sel.ids.has(f.id) || (opts.stretch && moved.has(pointKey(f.x, f.y)))) ({ x: f.x, y: f.y } = xformPoint(xf, f.x, f.y));
  }
  for (const d of out.dataflags) if (sel.ids.has(d.id)) ({ x: d.x, y: d.y } = xformPoint(xf, d.x, d.y));
  for (const t of out.texts) if (sel.ids.has(t.id)) ({ x: t.x, y: t.y } = xformPoint(xf, t.x, t.y));
  for (const b of out.bustaps) {
    if (!sel.ids.has(b.id)) continue;
    ({ x: b.x1, y: b.y1 } = xformPoint(xf, b.x1, b.y1));
    ({ x: b.x2, y: b.y2 } = xformPoint(xf, b.x2, b.y2));
  }
  out.shapes = out.shapes.map((sh) => (sel.ids.has(sh.id) ? xformShape(sh, xf) : sh));

  for (const p of touchedPins) {
    if (!stayingPins.has(pointKey(p.x, p.y))) continue;
    const q = xformPoint(xf, p.x, p.y);
    if (q.x !== p.x || q.y !== p.y) out.wires.push({ id: newId("w"), x1: p.x, y1: p.y, x2: q.x, y2: q.y });
  }
  return out;
}

/** Remove selected items (wires picked by endpoint only are kept). */
export function deleteItems(s: Schematic, sel: Selection): Schematic {
  const keep = <T extends { id: string }>(l: T[]) => l.filter((x) => !sel.ids.has(x.id));
  return {
    ...s,
    wires: keep(s.wires),
    flags: keep(s.flags),
    dataflags: keep(s.dataflags),
    bustaps: keep(s.bustaps),
    symbols: keep(s.symbols),
    texts: keep(s.texts),
    shapes: keep(s.shapes),
  };
}

// ---------------------------------------------------------------- instance names

/** Stem of a new instance name for a symbol: its InstName default, else its Prefix letter. */
export function instNameStem(def: SymbolDef | null | undefined): string {
  const inst = def ? getAttr(def.attrs, "InstName") : undefined;
  if (inst) return inst.replace(/\d+$/, "") || "X";
  const prefix = def ? getAttr(def.attrs, "Prefix") : undefined;
  return (prefix ?? "X").charAt(0).toUpperCase() || "X";
}

/** `stem` + the lowest unused positive number among the schematic's InstNames. */
export function nextInstName(s: Schematic, stem: string, reserved: Iterable<string> = []): string {
  const used = new Set<number>();
  const re = new RegExp(`^${stem.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}(\\d+)$`, "i");
  const check = (name: string | undefined) => {
    const m = name ? re.exec(name) : null;
    if (m) used.add(Number(m[1]));
  };
  for (const sym of s.symbols) check(getAttr(sym.attrs, "InstName"));
  for (const r of reserved) check(r);
  let n = 1;
  while (used.has(n)) n++;
  return `${stem}${n}`;
}

/** Attributes a freshly placed symbol gets: InstName, plus Value for primitives. */
export function newSymbolAttrs(s: Schematic, def: SymbolDef | null): [string, string][] {
  const attrs: [string, string][] = [["InstName", nextInstName(s, instNameStem(def))]];
  const prefix = def ? (getAttr(def.attrs, "Prefix") ?? "") : "";
  const value = def ? getAttr(def.attrs, "Value") : undefined;
  if (value !== undefined && prefix !== "" && !/^x/i.test(prefix)) attrs.push(["Value", value]);
  return attrs;
}

/** Copy the selected items with fresh ids; copied symbols are renumbered. */
export function duplicateItems(s: Schematic, sel: Selection): { sch: Schematic; sel: Selection } {
  const out = cloneSchematic(s);
  const ids = new Set<string>();
  const copy = <T extends { id: string }>(list: T[], prefix: string) => {
    const add: T[] = [];
    for (const x of list) {
      if (!sel.ids.has(x.id)) continue;
      // A copy is a new record: drop the original's file provenance.
      const c = { ...structuredClone(x), id: newId(prefix) } as T & Provenance & Partial<Pick<SymbolInstance, "windows" | "attrs">>;
      delete c.ord;
      delete c.raw;
      if (c.windows) c.windows = c.windows.map(({ raw: _raw, ...w }) => w);
      if (c.attrs) c.attrs = c.attrs.map(([k, v]) => [k, v]);
      ids.add(c.id);
      add.push(c);
    }
    list.push(...add);
    return add;
  };
  copy(out.wires, "w");
  copy(out.flags, "f");
  copy(out.dataflags, "d");
  copy(out.bustaps, "b");
  copy(out.texts, "t");
  copy(out.shapes, "g");
  const syms = copy(out.symbols, "s");
  for (const sym of syms) {
    const name = getAttr(sym.attrs, "InstName");
    if (!name) continue;
    const stem = name.replace(/\d+$/, "") || "X";
    sym.attrs = setAttr(sym.attrs, "InstName", "");
    sym.attrs = setAttr(sym.attrs, "InstName", nextInstName(out, stem));
  }
  return { sch: out, sel: { ids, wireEnds: new Map() } };
}

// ---------------------------------------------------------------- wires

/**
 * Add wire segments the way LTspice edits them: existing wires are split
 * where a new endpoint lands on their interior; new wires are split at
 * existing wire endpoints and pins on their interior; and a segment running
 * straight between two pins of the same symbol is dropped (the wire is cut so
 * the part ends up in series).
 */
export function addWires(s: Schematic, segs: readonly [Point, Point][], pinsOf: PinsOf): Schematic {
  const out = cloneSchematic(s);
  const pinOwner = new Map<string, string[]>();
  for (const sym of out.symbols) {
    for (const p of pinsOf(sym)) {
      const k = pointKey(p.x, p.y);
      pinOwner.set(k, [...(pinOwner.get(k) ?? []), sym.id]);
    }
  }
  const existingEnds = new Set<string>();
  for (const w of out.wires) {
    existingEnds.add(pointKey(w.x1, w.y1));
    existingEnds.add(pointKey(w.x2, w.y2));
  }

  const fresh: Wire[] = [];
  for (const [a, b] of segs) {
    if (a.x === b.x && a.y === b.y) continue;
    // Split points on the new segment's interior.
    const cuts: Point[] = [];
    const consider = (k: string) => {
      const [x, y] = k.split(",").map(Number);
      if (onSegmentInterior(x, y, a.x, a.y, b.x, b.y)) cuts.push({ x, y });
    };
    existingEnds.forEach(consider);
    pinOwner.forEach((_, k) => consider(k));
    const len = Math.hypot(b.x - a.x, b.y - a.y);
    const t = (p: Point) => Math.hypot(p.x - a.x, p.y - a.y) / len;
    const pts = [a, ...uniquePoints(cuts).sort((p, q) => t(p) - t(q)), b];
    for (let i = 0; i + 1 < pts.length; i++) {
      const p = pts[i];
      const q = pts[i + 1];
      const op = pinOwner.get(pointKey(p.x, p.y));
      const oq = pinOwner.get(pointKey(q.x, q.y));
      if (op && oq && op.some((id) => oq.includes(id))) continue; // through a part
      fresh.push({ id: newId("w"), x1: p.x, y1: p.y, x2: q.x, y2: q.y });
    }
  }
  // Split existing wires at new endpoints that land on their interior.
  const index = new WireIndex(out.wires);
  const splitAt = new Map<string, Point[]>();
  for (const w of fresh) {
    for (const p of [
      { x: w.x1, y: w.y1 },
      { x: w.x2, y: w.y2 },
    ]) {
      for (const old of index.throughInterior(p.x, p.y)) splitAt.set(old.id, [...(splitAt.get(old.id) ?? []), p]);
    }
  }
  if (splitAt.size) {
    const wires: Wire[] = [];
    for (const w of out.wires) {
      const cuts = splitAt.get(w.id);
      if (!cuts) {
        wires.push(w);
        continue;
      }
      wires.push(...splitWire(w, cuts));
    }
    out.wires = wires;
  }
  // Skip exact duplicates of existing wires.
  const have = new Set(out.wires.map(wireKey));
  for (const w of fresh) {
    const k = wireKey(w);
    if (have.has(k)) continue;
    have.add(k);
    out.wires.push(w);
  }
  return out;
}

function wireKey(w: Wire): string {
  const a = pointKey(w.x1, w.y1);
  const b = pointKey(w.x2, w.y2);
  return a < b ? `${a}|${b}` : `${b}|${a}`;
}

function uniquePoints(ps: Point[]): Point[] {
  const seen = new Set<string>();
  return ps.filter((p) => {
    const k = pointKey(p.x, p.y);
    if (seen.has(k)) return false;
    seen.add(k);
    return true;
  });
}

/** Split a wire at interior points; the first piece keeps the original id. */
export function splitWire(w: Wire, cuts: Point[]): Wire[] {
  const len = Math.hypot(w.x2 - w.x1, w.y2 - w.y1);
  const t = (p: Point) => Math.hypot(p.x - w.x1, p.y - w.y1) / len;
  const pts = [{ x: w.x1, y: w.y1 }, ...uniquePoints(cuts).sort((p, q) => t(p) - t(q)), { x: w.x2, y: w.y2 }];
  const out: Wire[] = [];
  for (let i = 0; i + 1 < pts.length; i++) out.push({ id: i === 0 ? w.id : newId("w"), x1: pts[i].x, y1: pts[i].y, x2: pts[i + 1].x, y2: pts[i + 1].y });
  return out;
}
