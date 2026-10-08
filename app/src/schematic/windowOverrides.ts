/**
 * Instance WINDOW overrides written when a part is rotated or mirrored, so
 * its name and value stay horizontal and beside the body the way LTspice
 * leaves them (P0-08).
 *
 * The table for the standard two-pin parts is an interop fact observed in
 * LTspice-saved schematics (re/docs/spec/answers.md, "Rotation WINDOW
 * overrides"): at R90/M90 the name sits above the body and the value below it,
 * both horizontal; at R270/M270 the same with the window positions swapped;
 * at R180/M180 the two default windows trade their y; R0 and M0 use the
 * symbol defaults. Other parts with two in-line pins follow the same rule from
 * their own body extent. Anything else gets a generic fallback: horizontal
 * text stacked to the right of the rotated body.
 *
 * Overrides are only rewritten while the windows are still "at the defaults"
 * for the old orientation (exactly what this module would have written), so a
 * window the user moved by hand is never touched.
 *
 * Pure module.
 */
import { GRID, type AttrWindow, type Orient, type Point, type SymbolDef, type SymbolInstance } from "../model/schematic";
import { emptyRect, matApply, ORIENT_MAT, parseJust, placeText, rectAdd, snap, type Mat, type Rect } from "./geometry";

/** Body extent across the pin axis (x0, x1) and the pin midpoint (ym), in symbol-local units. */
interface TwoPinFrame {
  x0: number;
  x1: number;
  ym: number;
}

/**
 * Observed LTspice output for the standard symbols (answers.md). `ind` is the
 * one part whose upper window does not sit on the body's bounding box.
 */
const KNOWN: Record<string, TwoPinFrame> = {
  res: { x0: 0, x1: 32, ym: 56 },
  res2: { x0: 0, x1: 32, ym: 56 },
  ind: { x0: 5, x1: 32, ym: 56 },
  ind2: { x0: 5, x1: 32, ym: 56 },
  cap: { x0: 0, x1: 32, ym: 32 },
  polcap: { x0: 0, x1: 32, ym: 32 },
  diode: { x0: 0, x1: 32, ym: 32 },
  zener: { x0: 0, x1: 32, ym: 32 },
  schottky: { x0: 0, x1: 32, ym: 32 },
  led: { x0: 0, x1: 32, ym: 32 },
  voltage: { x0: -32, x1: 32, ym: 56 },
  current: { x0: -32, x1: 32, ym: 40 },
};

const bareName = (name: string) => (name.split(/[\\/]+/).pop() ?? name).toLowerCase();

/** The two-pin frame of a symbol: known table, else derived from two in-line pins. */
function twoPinFrame(name: string, def: SymbolDef): TwoPinFrame | null {
  const known = KNOWN[bareName(name)];
  if (known && def.pins.length === 2) return known;
  if (def.pins.length !== 2) return null;
  const [a, b] = def.pins;
  if (a.x !== b.x || a.y === b.y) return null;
  const r = emptyRect();
  for (const s of def.shapes) {
    rectAdd(r, s.pts[0], s.pts[1]);
    rectAdd(r, s.pts[2], s.pts[3]);
  }
  if (!Number.isFinite(r.x0)) return null;
  return { x0: r.x0, x1: r.x1, ym: (a.y + b.y) / 2 };
}

const win = (id: number, x: number, y: number, just: string, size: number): AttrWindow => ({ id, x, y, just, size });

function defaultWindow(def: SymbolDef, id: number): AttrWindow | undefined {
  return def.windows.find((w) => w.id === id);
}

/** Inverse of an orientation matrix (orthogonal, so the transpose). */
function inverse(m: Mat): Mat {
  return [m[0], m[2], m[1], m[3]];
}

const JUSTS = ["Left", "Right", "Center", "Top", "Bottom", "VLeft", "VRight", "VTop", "VBottom"];

/** A local justification that draws as horizontal, left-aligned, vertically centred text under `orient`. */
function horizontalLeftJust(orient: Orient): string {
  for (const j of JUSTS) {
    const p = placeText({ x: 0, y: 0 }, orient, 0, 0, parseJust(j));
    if (!p.vertical && p.h === "start" && p.v === "middle") return j;
  }
  return "Left";
}

function bodyRect(def: SymbolDef): Rect {
  const r = emptyRect();
  for (const s of def.shapes) {
    rectAdd(r, s.pts[0], s.pts[1]);
    rectAdd(r, s.pts[2], s.pts[3]);
  }
  for (const p of def.pins) rectAdd(r, p.x, p.y);
  if (!Number.isFinite(r.x0)) rectAdd(rectAdd(r, -8, -8), 8, 8);
  return r;
}

/** Windows stacked under the value of a rotated two-pin part: Value2, SpiceLine. */
const EXTRA_IDS = [123, 39] as const;
/** Line pitch of those stacked windows (the symbols' own window spacing). */
const EXTRA_STEP = 28;

/** Spacing between stacked attribute lines in the generic fallback. */
const LINE_STEP = 32;

/**
 * The instance overrides for windows 0 (InstName) and 3 (Value) that LTspice
 * would write for `def` placed at `orient`. Empty means "use the symbol
 * defaults". Only windows the symbol defines are considered.
 */
export function standardOverrides(name: string, def: SymbolDef, orient: Orient): AttrWindow[] {
  const w0 = defaultWindow(def, 0);
  const w3 = defaultWindow(def, 3);
  if (!w0 && !w3) return [];
  if (orient === "R0" || orient === "M0") return [];
  const size0 = w0?.size ?? 2;
  const size3 = w3?.size ?? 2;
  const frame = twoPinFrame(name, def);
  if (frame && (orient === "R180" || orient === "M180")) {
    // The two default windows trade their y, so the name stays on top.
    if (!w0 || !w3) return [];
    return [win(0, w0.x, w3.y, w0.just, size0), win(3, w3.x, w0.y, w3.just, size3)];
  }
  const quarter = orient === "R90" || orient === "M90";
  if (frame) {
    const out: AttrWindow[] = [];
    if (w0) out.push(quarter ? win(0, frame.x0, frame.ym, "VBottom", size0) : win(0, frame.x1, frame.ym, "VTop", size0));
    if (w3) out.push(quarter ? win(3, frame.x1, frame.ym, "VTop", size3) : win(3, frame.x0, frame.ym, "VBottom", size3));
    // Value2 and SpiceLine (sources show AC and Rser): stacked under the
    // value, horizontal like it, instead of rotating into the wiring beside
    // the body. Our own layout (not in the LTspice table above).
    let k = 1;
    for (const id of EXTRA_IDS) {
      const w = defaultWindow(def, id);
      if (!w || parseJust(w.just).hidden || w.size === 0) continue;
      out.push(quarter ? win(id, frame.x1 + k * EXTRA_STEP, frame.ym, "VTop", w.size) : win(id, frame.x0 - k * EXTRA_STEP, frame.ym, "VBottom", w.size));
      k++;
    }
    return out;
  }
  // Generic fallback: horizontal, left-aligned lines stacked beside the rotated body.
  const m = ORIENT_MAT[orient];
  const r = bodyRect(def);
  const corners = [matApply(m, r.x0, r.y0), matApply(m, r.x1, r.y1)];
  const wx1 = Math.max(corners[0].x, corners[1].x);
  const wy0 = Math.min(corners[0].y, corners[1].y);
  const wy1 = Math.max(corners[0].y, corners[1].y);
  const ids = [w0 ? 0 : -1, w3 ? 3 : -1].filter((i) => i >= 0);
  const just = horizontalLeftJust(orient);
  const inv = inverse(m);
  const cy = (wy0 + wy1) / 2;
  return ids.map((id, i) => {
    const world: Point = { x: snap(wx1, GRID / 2) + 8, y: Math.round(cy + (i - (ids.length - 1) / 2) * LINE_STEP) };
    const local = matApply(inv, world.x, world.y);
    return win(id, local.x, local.y, just, id === 0 ? size0 : size3);
  });
}

const sameWin = (a: AttrWindow, b: AttrWindow) => a.id === b.id && a.x === b.x && a.y === b.y && a.just.toLowerCase() === b.just.toLowerCase() && a.size === b.size;

/** Whether the instance's windows 0 and 3 are exactly `expected` (absent = default). */
function atStandard(inst: SymbolInstance, expected: AttrWindow[]): boolean {
  for (const id of [0, 3]) {
    const have = inst.windows.find((w) => w.id === id);
    const want = expected.find((w) => w.id === id);
    if (!have && !want) continue;
    if (!have || !want || !sameWin(have, want)) return false;
  }
  return true;
}

/**
 * The instance windows after re-orienting `inst` from `from` to `inst.orient`:
 * the standard overrides for the new orientation when the windows were still
 * standard for the old one, else the windows unchanged. Windows other than
 * 0 and 3 (e.g. hidden 39/123 from the source editor) are kept in order.
 */
export function reorientWindows(inst: SymbolInstance, def: SymbolDef | null | undefined, from: Orient): AttrWindow[] {
  if (!def || from === inst.orient) return inst.windows;
  const old = standardOverrides(inst.name, def, from);
  const next = standardOverrides(inst.name, def, inst.orient);
  const main = atStandard(inst, old) ? next.filter((w) => w.id === 0 || w.id === 3) : inst.windows.filter((w) => w.id === 0 || w.id === 3);
  // Value2/SpiceLine follow one by one: only while at their standard place
  // (a hidden or hand-moved window stays as it is).
  const extra = (id: number) => {
    const have = inst.windows.find((w) => w.id === id);
    const want = old.find((w) => w.id === id);
    const standard = have && want ? sameWin(have, want) : !have && !want;
    return standard ? next.find((w) => w.id === id) : have;
  };
  const isExtra = (id: number) => (EXTRA_IDS as readonly number[]).includes(id);
  const rest: AttrWindow[] = [];
  for (const w of inst.windows) {
    if (w.id === 0 || w.id === 3) continue;
    if (!isExtra(w.id)) rest.push(w);
    else {
      const e = extra(w.id);
      if (e) rest.push(e);
    }
  }
  for (const id of EXTRA_IDS) {
    if (inst.windows.some((w) => w.id === id)) continue;
    const e = extra(id);
    if (e) rest.push(e);
  }
  return [...main, ...rest];
}

// ---------------------------------------------------------------- moving one window (P1-12)

/** Toggle a justification keyword between horizontal and vertical (Left ↔ VLeft…). */
export function toggleVertical(just: string): string {
  const j = parseJust(just);
  if (j.hidden) return just;
  const base = just.replace(/^v/i, "");
  if (j.vertical) return base.charAt(0).toUpperCase() + base.slice(1);
  return `V${base.charAt(0).toUpperCase()}${base.slice(1)}`;
}

/**
 * The instance window for `attrId` moved by `delta` (world units) and, when
 * `flip` is set, turned between horizontal and vertical. The position is
 * written in the symbol's local frame (the inverse of the instance
 * orientation), as instance WINDOW records are.
 */
export function movedWindow(inst: SymbolInstance, def: SymbolDef | null | undefined, attrId: number, delta: Point, flip: boolean): AttrWindow | null {
  const cur = inst.windows.find((w) => w.id === attrId) ?? def?.windows.find((w) => w.id === attrId);
  if (!cur) return null;
  const inv = inverse(ORIENT_MAT[inst.orient]);
  const d = matApply(inv, delta.x, delta.y);
  const { raw: _raw, ...rest } = cur;
  return { ...rest, x: cur.x + d.x, y: cur.y + d.y, just: flip ? toggleVertical(cur.just) : cur.just };
}

/** Replace or add instance window `w` (keeps file order). */
export function withWindow(inst: SymbolInstance, w: AttrWindow): SymbolInstance {
  const i = inst.windows.findIndex((x) => x.id === w.id);
  const windows = i >= 0 ? inst.windows.map((x, k) => (k === i ? w : x)) : [...inst.windows, w];
  return { ...inst, windows };
}
