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
import { IDENTITY, matApply, matDet, matEq, matMul, ORIENT_MAT, onSegmentInterior, orientFromMat, pointKey, type Mat } from "./geometry";
import { reorientWindows } from "./windowOverrides";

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
  /** Symbol definitions: rotating a part rewrites its WINDOW overrides the LTspice way (P0-08). */
  defOf?: (name: string) => SymbolDef | null | undefined;
  /** Stretch keeps horizontal and vertical wires orthogonal (P1-10). */
  ortho?: boolean;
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
    const from = sym.orient;
    sym.orient = orientFromMat(matMul(xf.mat, ORIENT_MAT[sym.orient]));
    if (opts.defOf && sym.orient !== from) sym.windows = reorientWindows(sym, opts.defOf(sym.name), from);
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

  const ortho = !!opts.ortho && opts.stretch && matEq(xf.mat, IDENTITY);
  for (const p of touchedPins) {
    if (!stayingPins.has(pointKey(p.x, p.y))) continue;
    const q = xformPoint(xf, p.x, p.y);
    if (q.x === p.x && q.y === p.y) continue;
    if (ortho && q.x !== p.x && q.y !== p.y) {
      const c = Math.abs(q.x - p.x) >= Math.abs(q.y - p.y) ? { x: q.x, y: p.y } : { x: p.x, y: q.y };
      out.wires.push({ id: newId("w"), x1: p.x, y1: p.y, x2: c.x, y2: c.y }, { id: newId("w"), x1: c.x, y1: c.y, x2: q.x, y2: q.y });
    } else out.wires.push({ id: newId("w"), x1: p.x, y1: p.y, x2: q.x, y2: q.y });
  }
  if (ortho) orthogonalize(s, out, sel, moved, opts.pinsOf);
  return out;
}

const isOrtho = (w: { x1: number; y1: number; x2: number; y2: number }) => w.x1 === w.x2 || w.y1 === w.y2;

/**
 * Ortho stretch (P1-10): a horizontal or vertical wire that had one end
 * dragged sideways stays orthogonal. Its fixed end slides along with the drag
 * when the only things there are perpendicular wires (they just change
 * length) or nothing at all; otherwise the wire gets an L: it keeps its line
 * to a new corner, and a perpendicular wire runs on to the moved end.
 */
function orthogonalize(src: Schematic, out: Schematic, sel: Selection, moved: Set<string>, pinsOf: PinsOf): void {
  const before = new Map(src.wires.map((w) => [w.id, w]));
  const fixedPts = new Set<string>();
  for (const sym of out.symbols) for (const p of pinsOf(sym)) fixedPts.add(pointKey(p.x, p.y));
  for (const f of out.flags) fixedPts.add(pointKey(f.x, f.y));
  const slid = new Map<string, Point>();
  const extra: Wire[] = [];
  for (const w of out.wires) {
    const o = before.get(w.id);
    if (!o || !isOrtho(o) || isOrtho(w) || sel.ids.has(w.id)) continue;
    const ends = sel.wireEnds.get(w.id) ?? 0;
    const m1 = moved.has(pointKey(o.x1, o.y1)) || (ends & 1) !== 0;
    const m2 = moved.has(pointKey(o.x2, o.y2)) || (ends & 2) !== 0;
    if (m1 === m2) continue;
    const horizontal = o.y1 === o.y2;
    // b = the fixed end (original position), a = the moved end (new position).
    const b = m1 ? { x: o.x2, y: o.y2 } : { x: o.x1, y: o.y1 };
    const a = m1 ? { x: w.x1, y: w.y1 } : { x: w.x2, y: w.y2 };
    const shift = horizontal ? { x: 0, y: a.y - b.y } : { x: a.x - b.x, y: 0 };
    const bk = pointKey(b.x, b.y);
    const atB = (x: Wire) => (x.x1 === b.x && x.y1 === b.y) || (x.x2 === b.x && x.y2 === b.y);
    const others = out.wires.filter((x) => x !== w && atB(x));
    const through = out.wires.some((x) => x !== w && onSegmentInterior(b.x, b.y, x.x1, x.y1, x.x2, x.y2));
    const perpendicular = others.every((x) => (horizontal ? x.x1 === x.x2 : x.y1 === x.y2) && !sel.ids.has(x.id));
    const prior = slid.get(bk);
    const canSlide = !fixedPts.has(bk) && !through && perpendicular && !moved.has(bk) && (!prior || (prior.x === shift.x && prior.y === shift.y));
    if (canSlide) {
      slid.set(bk, shift);
      const nb = { x: b.x + shift.x, y: b.y + shift.y };
      for (const x of [w, ...others]) {
        if (x.x1 === b.x && x.y1 === b.y) ({ x: x.x1, y: x.y1 } = nb);
        else if (x.x2 === b.x && x.y2 === b.y) ({ x: x.x2, y: x.y2 } = nb);
      }
      continue;
    }
    // Insert an L: keep the wire's line up to a corner, then turn to the moved end.
    const c = horizontal ? { x: a.x, y: b.y } : { x: b.x, y: a.y };
    if (m1) ({ x: w.x1, y: w.y1 } = c);
    else ({ x: w.x2, y: w.y2 } = c);
    extra.push({ id: newId("w"), x1: c.x, y1: c.y, x2: a.x, y2: a.y });
  }
  out.wires.push(...extra);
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

/** Line style of annotation shapes (0 solid … 4 dash-dot-dot; undefined = omitted, solid). */
export function setShapeStyle(s: Schematic, ids: Iterable<string>, style: number | undefined): Schematic {
  const set = new Set(ids);
  return { ...s, shapes: s.shapes.map((sh) => (set.has(sh.id) ? { ...sh, style } : sh)) };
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

/** A copy of an item as a new record: fresh id, no file provenance. */
export function freshCopy<T extends { id: string }>(x: T, prefix: string): T {
  const c = { ...structuredClone(x), id: newId(prefix) } as T & Provenance & Partial<Pick<SymbolInstance, "windows" | "attrs">> & { iopinRaw?: unknown };
  delete c.ord;
  delete c.raw;
  delete c.iopinRaw;
  if (c.windows) c.windows = c.windows.map(({ raw: _raw, ...w }) => w);
  if (c.attrs) c.attrs = c.attrs.map(([k, v]) => [k, v]);
  return c;
}

/** Give copied symbols the lowest free names in `target` (keeping their stems). */
export function renumberInstances(target: Schematic, syms: SymbolInstance[]): void {
  const taken: string[] = [];
  for (const sym of syms) {
    const name = getAttr(sym.attrs, "InstName");
    if (!name) continue;
    const stem = name.replace(/\d+$/, "") || "X";
    const others = { ...target, symbols: target.symbols.filter((x) => !syms.includes(x)) };
    const next = nextInstName(others, stem, taken);
    taken.push(next);
    sym.attrs = setAttr(sym.attrs, "InstName", next);
  }
}

/** Copy the selected items with fresh ids; copied symbols are renumbered. */
export function duplicateItems(s: Schematic, sel: Selection): { sch: Schematic; sel: Selection } {
  const out = cloneSchematic(s);
  const ids = new Set<string>();
  const copy = <T extends { id: string }>(list: T[], prefix: string) => {
    const add: T[] = [];
    for (const x of list) {
      if (!sel.ids.has(x.id)) continue;
      const c = freshCopy(x, prefix);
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
  renumberInstances(out, syms);
  return { sch: out, sel: { ids, wireEnds: new Map() } };
}

// ---------------------------------------------------------------- wires

export interface WireOptions {
  /** Keep wire pieces that short two pins of the same part (Drafting: allow pin shorts). */
  allowPinShorts?: boolean;
}

/**
 * Add wire segments the way LTspice edits them: existing wires are split
 * where a new endpoint lands on their interior; new wires are split at
 * existing wire endpoints and pins on their interior; and a segment running
 * straight between two pins of the same symbol is dropped (the wire is cut so
 * the part ends up in series).
 */
export function addWires(s: Schematic, segs: readonly [Point, Point][], pinsOf: PinsOf, opts: WireOptions = {}): Schematic {
  const out = cloneSchematic(s);
  const pinOwner = pinOwners(out, pinsOf);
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
      if (!opts.allowPinShorts && shortsPart(pinOwner, p, q)) continue; // through a part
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
  return normalizeWires(out);
}

function pinOwners(s: Schematic, pinsOf: PinsOf): Map<string, string[]> {
  const pinOwner = new Map<string, string[]>();
  for (const sym of s.symbols) {
    for (const p of pinsOf(sym)) {
      const k = pointKey(p.x, p.y);
      pinOwner.set(k, [...(pinOwner.get(k) ?? []), sym.id]);
    }
  }
  return pinOwner;
}

function shortsPart(pinOwner: Map<string, string[]>, p: Point, q: Point): boolean {
  const op = pinOwner.get(pointKey(p.x, p.y));
  const oq = pinOwner.get(pointKey(q.x, q.y));
  return !!op && !!oq && op.some((id) => oq.includes(id));
}

/**
 * After placing or moving parts (P2-16): wires running across one of their
 * pins are split there, and the pieces that would short two pins of the same
 * part are dropped (unless pin shorts are allowed), so a part dropped onto a
 * wire ends up in series with it.
 */
export function splitAtPins(s: Schematic, symIds: Iterable<string>, pinsOf: PinsOf, opts: WireOptions = {}): Schematic {
  const ids = new Set(symIds);
  const pins: Point[] = [];
  for (const sym of s.symbols) if (ids.has(sym.id)) pins.push(...pinsOf(sym));
  if (!pins.length) return s;
  const index = new WireIndex(s.wires);
  const cuts = new Map<string, Point[]>();
  for (const p of pins) for (const w of index.throughInterior(p.x, p.y)) cuts.set(w.id, [...(cuts.get(w.id) ?? []), p]);
  if (!cuts.size) return s;
  const pinOwner = pinOwners(s, pinsOf);
  const wires: Wire[] = [];
  for (const w of s.wires) {
    const c = cuts.get(w.id);
    if (!c) {
      wires.push(w);
      continue;
    }
    for (const piece of splitWire(w, c)) {
      if (!opts.allowPinShorts && shortsPart(pinOwner, { x: piece.x1, y: piece.y1 }, { x: piece.x2, y: piece.y2 })) continue;
      wires.push(piece);
    }
  }
  return { ...s, wires };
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

/** Split wire `id` at an interior point (Cut angled wires during stretch). Returns the two pieces' ids. */
export function splitWireAt(s: Schematic, id: string, p: Point): { sch: Schematic; ids: [string, string] } | null {
  const w = s.wires.find((x) => x.id === id);
  if (!w || !onSegmentInterior(p.x, p.y, w.x1, w.y1, w.x2, w.y2)) return null;
  const [a, b] = splitWire(w, [p]);
  return { sch: { ...s, wires: s.wires.flatMap((x) => (x.id === id ? [a, b] : [x])) }, ids: [a.id, b.id] };
}

/**
 * Tidy wires (P2-19): drop zero-length stubs and exact duplicates, and merge
 * collinear wires that overlap (share more than a point) into one.
 */
export function normalizeWires(s: Schematic): Schematic {
  let changed = false;
  let wires = s.wires.filter((w) => {
    const keep = w.x1 !== w.x2 || w.y1 !== w.y2;
    if (!keep) changed = true;
    return keep;
  });
  const seen = new Set<string>();
  wires = wires.filter((w) => {
    const k = wireKey(w);
    if (seen.has(k)) {
      changed = true;
      return false;
    }
    seen.add(k);
    return true;
  });
  // Merge overlapping collinear pairs until none are left.
  for (let again = true; again; ) {
    again = false;
    outer: for (let i = 0; i < wires.length; i++) {
      for (let j = i + 1; j < wires.length; j++) {
        const m = mergeOverlap(wires[i], wires[j]);
        if (!m) continue;
        wires = wires.filter((_, k) => k !== j).map((w, k) => (k === i ? m : w));
        changed = again = true;
        break outer;
      }
    }
  }
  return changed ? { ...s, wires } : s;
}

/** The union of two collinear wires that overlap along a positive length, else null. */
function mergeOverlap(a: Wire, b: Wire): Wire | null {
  const dx = a.x2 - a.x1;
  const dy = a.y2 - a.y1;
  // b's ends must lie on a's infinite line.
  const onLine = (x: number, y: number) => (x - a.x1) * dy - (y - a.y1) * dx === 0;
  if (!onLine(b.x1, b.y1) || !onLine(b.x2, b.y2)) return null;
  const len2 = dx * dx + dy * dy;
  const t = (x: number, y: number) => ((x - a.x1) * dx + (y - a.y1) * dy) / len2;
  const tb1 = t(b.x1, b.y1);
  const tb2 = t(b.x2, b.y2);
  const lo = Math.max(0, Math.min(tb1, tb2));
  const hi = Math.min(1, Math.max(tb1, tb2));
  if (hi - lo <= 1e-9) return null;
  const pts = [
    { t: 0, x: a.x1, y: a.y1 },
    { t: 1, x: a.x2, y: a.y2 },
    { t: tb1, x: b.x1, y: b.y1 },
    { t: tb2, x: b.x2, y: b.y2 },
  ].sort((p, q) => p.t - q.t);
  const p = pts[0];
  const q = pts[pts.length - 1];
  return { id: a.id, x1: p.x, y1: p.y, x2: q.x, y2: q.y };
}
