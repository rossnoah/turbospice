/**
 * Pure geometry for the schematic editor: orientation matrices (asc.md §5),
 * text justification under orientation (asc.md §6), rectangles, snapping.
 * No DOM access, so everything here is unit tested in node.
 */
import { GRID, ORIENTS, type Orient, type Point } from "../model/schematic";

/** 2x2 integer matrix: x' = a*x + b*y, y' = c*x + d*y. */
export type Mat = readonly [number, number, number, number];

export const IDENTITY: Mat = [1, 0, 0, 1];
/** 90° clockwise on screen (y down). */
export const ROT_CW: Mat = [0, -1, 1, 0];
/** Mirror of x (left/right flip). */
export const MIRROR_X: Mat = [-1, 0, 0, 1];

/** asc.md §5. `Mn` is `Rn` followed by a mirror of x. */
export const ORIENT_MAT: Record<Orient, Mat> = {
  R0: [1, 0, 0, 1],
  R90: [0, -1, 1, 0],
  R180: [-1, 0, 0, -1],
  R270: [0, 1, -1, 0],
  M0: [-1, 0, 0, 1],
  M90: [0, 1, 1, 0],
  M180: [1, 0, 0, -1],
  M270: [0, -1, -1, 0],
};

export function matMul(p: Mat, q: Mat): Mat {
  return [p[0] * q[0] + p[1] * q[2], p[0] * q[1] + p[1] * q[3], p[2] * q[0] + p[3] * q[2], p[2] * q[1] + p[3] * q[3]];
}

export function matApply(m: Mat, x: number, y: number): Point {
  return { x: m[0] * x + m[1] * y, y: m[2] * x + m[3] * y };
}

export function matDet(m: Mat): number {
  return m[0] * m[3] - m[1] * m[2];
}

export function matEq(p: Mat, q: Mat): boolean {
  return p[0] === q[0] && p[1] === q[1] && p[2] === q[2] && p[3] === q[3];
}

export function orientFromMat(m: Mat): Orient {
  return ORIENTS.find((o) => matEq(ORIENT_MAT[o], m)) ?? "R0";
}

/** Orientation after rotating an already-oriented object 90° clockwise. */
export function rotateOrient(o: Orient): Orient {
  return orientFromMat(matMul(ROT_CW, ORIENT_MAT[o]));
}

/** Orientation after mirroring an already-oriented object left/right. */
export function mirrorOrient(o: Orient): Orient {
  return orientFromMat(matMul(MIRROR_X, ORIENT_MAT[o]));
}

/** Transform a symbol-local point to schematic coordinates. */
export function toWorld(origin: Point, orient: Orient, x: number, y: number): Point {
  const p = matApply(ORIENT_MAT[orient], x, y);
  return { x: origin.x + p.x, y: origin.y + p.y };
}

// ---------------------------------------------------------------- snapping

export function snap(v: number, grid = GRID): number {
  return Math.round(v / grid) * grid;
}

export function snapPoint(p: Point, grid = GRID): Point {
  return { x: snap(p.x, grid), y: snap(p.y, grid) };
}

export const samePoint = (a: Point, b: Point): boolean => a.x === b.x && a.y === b.y;
export const pointKey = (x: number, y: number): string => `${x},${y}`;

// ---------------------------------------------------------------- rectangles

export interface Rect {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
}

export function rectFromPoints(a: Point, b: Point): Rect {
  return { x0: Math.min(a.x, b.x), y0: Math.min(a.y, b.y), x1: Math.max(a.x, b.x), y1: Math.max(a.y, b.y) };
}

export function emptyRect(): Rect {
  return { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
}

export function rectIsEmpty(r: Rect): boolean {
  return !(r.x1 >= r.x0 && r.y1 >= r.y0);
}

export function rectAdd(r: Rect, x: number, y: number): Rect {
  r.x0 = Math.min(r.x0, x);
  r.y0 = Math.min(r.y0, y);
  r.x1 = Math.max(r.x1, x);
  r.y1 = Math.max(r.y1, y);
  return r;
}

export function rectUnion(r: Rect, s: Rect): Rect {
  if (rectIsEmpty(s)) return r;
  rectAdd(r, s.x0, s.y0);
  return rectAdd(r, s.x1, s.y1);
}

export function rectContainsPoint(r: Rect, p: Point, tol = 0): boolean {
  return p.x >= r.x0 - tol && p.x <= r.x1 + tol && p.y >= r.y0 - tol && p.y <= r.y1 + tol;
}

export function rectContainsRect(outer: Rect, inner: Rect): boolean {
  return inner.x0 >= outer.x0 && inner.x1 <= outer.x1 && inner.y0 >= outer.y0 && inner.y1 <= outer.y1;
}

export function rectIntersects(a: Rect, b: Rect): boolean {
  return a.x0 <= b.x1 && a.x1 >= b.x0 && a.y0 <= b.y1 && a.y1 >= b.y0;
}

export function rectInflate(r: Rect, d: number): Rect {
  return { x0: r.x0 - d, y0: r.y0 - d, x1: r.x1 + d, y1: r.y1 + d };
}

/** Distance from p to segment ab. */
export function distToSegment(p: Point, ax: number, ay: number, bx: number, by: number): number {
  const dx = bx - ax;
  const dy = by - ay;
  const len2 = dx * dx + dy * dy;
  let t = len2 === 0 ? 0 : ((p.x - ax) * dx + (p.y - ay) * dy) / len2;
  t = Math.max(0, Math.min(1, t));
  return Math.hypot(p.x - (ax + t * dx), p.y - (ay + t * dy));
}

/** True when p lies strictly inside segment ab (not on an endpoint). Integer-exact. */
export function onSegmentInterior(px: number, py: number, ax: number, ay: number, bx: number, by: number): boolean {
  if ((px === ax && py === ay) || (px === bx && py === by)) return false;
  const cross = (bx - ax) * (py - ay) - (by - ay) * (px - ax);
  if (cross !== 0) return false;
  return px >= Math.min(ax, bx) && px <= Math.max(ax, bx) && py >= Math.min(ay, by) && py <= Math.max(ay, by);
}

// ---------------------------------------------------------------- text justification

/** Alignment along the reading direction / across it, in the text's own frame. */
export type HAlign = "start" | "center" | "end";
export type VAlign = "top" | "middle" | "bottom";

export interface JustInfo {
  h: HAlign;
  v: VAlign;
  /** Rotated 90° (reads bottom to top) in its own frame. */
  vertical: boolean;
  hidden: boolean;
}

/**
 * Decode a justification keyword. LTspice matches a two-letter,
 * case-insensitive prefix (LE RI BO CE VL VR VT VB IN); anything else
 * (e.g. `Top`) takes the default, which renders as Top.
 */
export function parseJust(just: string): JustInfo {
  const k = just.slice(0, 2).toUpperCase();
  const base = { vertical: false, hidden: false };
  switch (k) {
    case "LE":
      return { ...base, h: "start", v: "middle" };
    case "RI":
      return { ...base, h: "end", v: "middle" };
    case "CE":
      return { ...base, h: "center", v: "middle" };
    case "BO":
      return { ...base, h: "center", v: "bottom" };
    case "VL":
      return { ...base, vertical: true, h: "start", v: "middle" };
    case "VR":
      return { ...base, vertical: true, h: "end", v: "middle" };
    case "VT":
      return { ...base, vertical: true, h: "center", v: "top" };
    case "VB":
      return { ...base, vertical: true, h: "center", v: "bottom" };
    case "VC":
      return { ...base, vertical: true, h: "center", v: "middle" };
    case "IN":
      return { ...base, hidden: true, h: "start", v: "middle" };
    default:
      return { ...base, h: "center", v: "top" };
  }
}

/** Keyword for a decoded justification (inverse of parseJust, canonical case). */
export function justKeyword(j: Pick<JustInfo, "h" | "v" | "vertical">): string {
  const pre = j.vertical ? "V" : "";
  if (j.v === "middle") return pre + (j.h === "start" ? "Left" : j.h === "end" ? "Right" : "Center");
  return pre + (j.v === "top" ? "Top" : "Bottom");
}

/** Where and how to draw one text item on screen-aligned axes. */
export interface TextPlacement {
  /** Anchor in schematic coordinates. */
  x: number;
  y: number;
  /** Final text reads bottom-to-top (rotated 90° CCW on screen). */
  vertical: boolean;
  h: HAlign;
  v: VAlign;
}

const flipH = (h: HAlign): HAlign => (h === "start" ? "end" : h === "end" ? "start" : "center");
const flipV = (v: VAlign): VAlign => (v === "top" ? "bottom" : v === "bottom" ? "top" : "middle");

/**
 * Place text whose anchor and justification are given in a symbol's local
 * frame. The text box keeps its geometric relationship to the anchor under the
 * orientation (justification is transformed), but the glyphs stay readable:
 * text reads left-to-right or bottom-to-top, never mirrored or upside down.
 */
export function placeText(origin: Point, orient: Orient, lx: number, ly: number, j: Pick<JustInfo, "h" | "v" | "vertical">): TextPlacement {
  const m = ORIENT_MAT[orient];
  const p = matApply(m, lx, ly);
  // Local reading direction and "up" direction of the text.
  const u = j.vertical ? { x: 0, y: -1 } : { x: 1, y: 0 };
  const up = j.vertical ? { x: -1, y: 0 } : { x: 0, y: -1 };
  const u2 = matApply(m, u.x, u.y);
  const up2 = matApply(m, up.x, up.y);
  const vertical = u2.x === 0;
  const U = vertical ? { x: 0, y: -1 } : { x: 1, y: 0 };
  const V = vertical ? { x: -1, y: 0 } : { x: 0, y: -1 };
  const h = u2.x * U.x + u2.y * U.y < 0 ? flipH(j.h) : j.h;
  const v = up2.x * V.x + up2.y * V.y < 0 ? flipV(j.v) : j.v;
  return { x: origin.x + p.x, y: origin.y + p.y, vertical, h, v };
}

/**
 * Axis-aligned box of a placed text block of size w×h (in its own reading
 * frame), in schematic coordinates.
 */
export function textBox(t: Pick<TextPlacement, "x" | "y" | "vertical" | "h" | "v">, w: number, h: number): Rect {
  // Offsets along reading (a) and down (b) axes, in the text's frame.
  const a0 = t.h === "start" ? 0 : t.h === "end" ? -w : -w / 2;
  const b0 = t.v === "top" ? 0 : t.v === "bottom" ? -h : -h / 2;
  if (!t.vertical) return { x0: t.x + a0, y0: t.y + b0, x1: t.x + a0 + w, y1: t.y + b0 + h };
  // Vertical: reading axis = screen up (-y), down axis = screen +x.
  return { x0: t.x + b0, y0: t.y - a0 - w, x1: t.x + b0 + h, y1: t.y - a0 };
}

// ---------------------------------------------------------------- fonts

/** Font size index → LTspice scale factor (asc.md §6). */
export const FONT_SCALES = [0.625, 1.0, 1.5, 2.0, 2.5, 3.5, 5.0, 7.0];

/**
 * Schematic units per font-scale step: the default size (index 2, scale 1.5)
 * is a 16.5-unit em, so capitals are ~12 units tall, about 3/4 of a grid
 * step. Evidence (asc.md §6): KiCad's LTspice importer maps size 2 to 42 mil
 * at 50 mil per 16 units (13.4 units of text height), and LTspice's own
 * symbols and the example corpus stack attribute windows 28-36 units apart
 * with visible gaps, which bounds the line height well below 28 units.
 */
export const FONT_UNIT = 11;

/** Font em height in schematic units for a size index. */
export function fontHeight(size: number): number {
  const s = FONT_SCALES[Math.max(0, Math.min(FONT_SCALES.length - 1, Math.round(size)))] ?? 1.5;
  return s * FONT_UNIT;
}

/** Line spacing for multi-line text, as a multiple of the em height. */
export const LINE_SPACING = 1.25;

// ---------------------------------------------------------------- view fitting

/**
 * Largest zoom (CSS px per unit) Zoom to Fit uses, both on open and when
 * invoked explicitly (so repeating it always gives the same view): at 1.25
 * the default attribute text (size 2, a 16.5-unit em) has a cap height of
 * about 15 px, close to LTspice's look on open. Zoom in further with the
 * wheel or Zoom In.
 */
export const FIT_AUTO_CAP = 1.25;

/**
 * Height (CSS px) kept clear at the bottom of the canvas when fitting, for
 * the floating zoom control (30 px tall, 12 px from the bottom edge), so the
 * fitted drawing never runs underneath it.
 */
export const FIT_OVERLAY_BOTTOM = 46;

/** Width (CSS px) of the floating zoom control plus its right margin. */
export const FIT_OVERLAY_RIGHT = 210;

/**
 * Smallest zoom an automatic fit (on open, after a run tiles the window)
 * goes down to: below this, part labels are unreadable, so a big drawing in
 * a short tile is shown centred and cropped instead. Explicit Zoom to Fit
 * still shows everything.
 */
export const FIT_AUTO_MIN = 0.4;

/** Zoom of a new, empty sheet: the whole SHEET only when that is at least this big. */
export const FIT_EMPTY_MIN = 0.8;

/**
 * View transform that fits `r` (world units) centred in a `w`×`h` viewport
 * with `margin` (fraction of the viewport) on each side, at no more than
 * `cap` px per unit and no less than `min`. `bottom` px at the bottom of the
 * viewport are reserved (overlay controls) and excluded from the fit area.
 */
export function fitScale(
  r: Rect,
  w: number,
  h: number,
  opts: { margin?: number; cap?: number; min?: number; bottom?: number; overlayW?: number } = {},
): { scale: number; ox: number; oy: number } | null {
  if (!(w > 0 && h > 0) || rectIsEmpty(r) || ![r.x0, r.y0, r.x1, r.y1].every(Number.isFinite)) return null;
  // With the overlay's width known, the band is only reserved when the
  // fitted drawing would actually run under it (bottom-right corner): short
  // tiles keep their full height for a drawing that sits clear of it.
  // (Only when that makes the drawing bigger: a drawing at the zoom cap stays put.)
  if (opts.overlayW && opts.bottom) {
    const free = fitScale(r, w, h, { ...opts, bottom: 0, overlayW: 0 })!;
    const reserved = fitScale(r, w, h, { ...opts, overlayW: 0 })!;
    const right = free.ox + r.x1 * free.scale;
    const lower = free.oy + r.y1 * free.scale;
    const clear = right <= w - opts.overlayW || lower <= h - opts.bottom;
    return clear && free.scale > reserved.scale * 1.001 ? free : reserved;
  }
  const margin = opts.margin ?? 0.06;
  const cap = opts.cap ?? FIT_AUTO_CAP;
  const min = opts.min ?? 0.02;
  // Only reserve the overlay band when the viewport is tall enough to spare it.
  const bottom = Math.max(0, Math.min(opts.bottom ?? 0, h * 0.25));
  const ah = h - bottom;
  const rw = Math.max(r.x1 - r.x0, 32);
  const rh = Math.max(r.y1 - r.y0, 32);
  const scale = Math.max(min, Math.min(cap, (w * (1 - 2 * margin)) / rw, (ah - 2 * margin * h) / rh));
  const cx = (r.x0 + r.x1) / 2;
  const cy = (r.y0 + r.y1) / 2;
  return { scale, ox: w / 2 - cx * scale, oy: ah / 2 - cy * scale };
}
