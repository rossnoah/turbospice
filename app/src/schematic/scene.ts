/**
 * Scene: geometry derived from a Schematic plus resolved symbols, in world
 * (schematic) coordinates. Shared by the renderer and hit testing, rebuilt
 * whenever the schematic or the symbol cache changes.
 */
import {
  ATTR_NAMES,
  getAttr,
  type AttrWindow,
  type DataFlag,
  type Flag,
  type Point,
  type Schematic,
  type Shape,
  type SymbolDef,
  type SymbolInstance,
  type TextItem,
} from "../model/schematic";
import { computeConnectivity, WireIndex, type Connectivity } from "./connectivity";
import {
  emptyRect,
  fontHeight,
  matApply,
  ORIENT_MAT,
  parseJust,
  placeText,
  pointKey,
  rectAdd,
  rectIntersects,
  rectUnion,
  textBox,
  type HAlign,
  type Rect,
  type TextPlacement,
  type VAlign,
} from "./geometry";
import type { SymbolLookup } from "../model/schematic";
import { renderSettings } from "./renderSettings";
import { blockSize, fontSizeScale, overbarText } from "./text";
import { declutterLabels } from "./declutter";

export type TextRole = "inst" | "value" | "attr" | "symtext" | "pinname" | "directive" | "comment" | "flag" | "dataflag";

export interface PlacedText {
  text: string;
  /** Em height in schematic units. */
  em: number;
  place: TextPlacement;
  box: Rect;
  role: TextRole;
  attrId?: number;
  /** Draw a line over the text (LTspice `_NAME` convention; `text` has the `_` removed). */
  overbar?: boolean;
  /** An invisible attribute window shown by "Show hidden attribute text". */
  hidden?: boolean;
  /** Moved off a wire or another label for display (G-16); the window itself is unchanged. */
  nudged?: { dx: number; dy: number };
}

export interface SymbolGeom {
  inst: SymbolInstance;
  /** `undefined` while loading, `null` when unresolved (placeholder drawn). */
  def: SymbolDef | null | undefined;
  pins: Point[];
  /** World bbox of the body graphics and pins (no attribute text). */
  body: Rect;
  texts: PlacedText[];
  windows: AttrWindow[];
}

export type FlagStyle = "ground" | "com" | "label" | "port" | "pin";

export interface FlagGeom {
  flag: Flag;
  style: FlagStyle;
  /** Unit vector the label extends along (away from what it's attached to). */
  dir: Point;
  text?: PlacedText;
  box: Rect;
  /** Something (wire, pin) is attached at the flag point. Labels draw their anchor square only when not. */
  connected?: boolean;
}

export interface DataFlagGeom {
  flag: DataFlag;
  text: PlacedText;
  box: Rect;
}

export interface TextGeom {
  item: TextItem;
  placed: PlacedText;
}

export interface Scene {
  sch: Schematic;
  symbols: SymbolGeom[];
  symbolById: Map<string, SymbolGeom>;
  flags: FlagGeom[];
  dataflags: DataFlagGeom[];
  texts: TextGeom[];
  conn: Connectivity;
  bounds: Rect;
}

/** Placeholder body for unresolved symbols, in local coordinates. */
export const PLACEHOLDER: Rect = { x0: 0, y0: 0, x1: 64, y1: 64 };
const PLACEHOLDER_WINDOWS: AttrWindow[] = [
  { id: 0, x: 72, y: 16, just: "Left", size: 2 },
  { id: 3, x: 72, y: 48, just: "Left", size: 2 },
];

export function attrName(id: number): string | undefined {
  if (id >= 162 && id <= 166) return `User${id - 161}`;
  return ATTR_NAMES[id];
}

/** Displayed value of attribute window `id` (instance value, else the symbol default). */
export function attrValue(inst: SymbolInstance, def: SymbolDef | null | undefined, id: number): string | undefined {
  const name = attrName(id);
  if (!name) return undefined;
  return getAttr(inst.attrs, name) ?? (def ? getAttr(def.attrs, name) : undefined);
}

/** Symbol default windows replaced/extended by the instance's own. */
export function effectiveWindows(inst: SymbolInstance, def: SymbolDef | null | undefined): AttrWindow[] {
  const base = def ? def.windows : def === null ? PLACEHOLDER_WINDOWS : [];
  const out = base.map((w) => inst.windows.find((iw) => iw.id === w.id) ?? w);
  for (const iw of inst.windows) if (!base.some((w) => w.id === iw.id)) out.push(iw);
  return out;
}

export function windowVisible(w: AttrWindow): boolean {
  return w.size > 0 && !parseJust(w.just).hidden;
}

/** Roles where a leading `_` means an overbar. */
const OVERBAR_ROLES = new Set<TextRole>(["pinname", "symtext", "flag"]);

function placed(raw: string, em0: number, place: TextPlacement, role: TextRole, attrId?: number): PlacedText {
  const em = em0 * fontSizeScale();
  const { text, overbar } = OVERBAR_ROLES.has(role) ? overbarText(raw) : { text: raw, overbar: false };
  const { w, h } = blockSize(text, em);
  const t: PlacedText = { text, em, place, box: textBox(place, w, h), role, attrId };
  if (overbar) t.overbar = true;
  return t;
}

function shapeLocalBox(s: Shape, r: Rect): void {
  rectAdd(r, s.pts[0], s.pts[1]);
  rectAdd(r, s.pts[2], s.pts[3]);
}

/** Pin label anchor/justification in symbol-local coordinates (asy.md PIN). */
function pinLabel(px: number, py: number, just: string, off: number): { x: number; y: number; h: HAlign; v: VAlign; vertical: boolean } | null {
  switch (just.toUpperCase()) {
    case "LEFT":
      return { x: px + off, y: py, h: "start", v: "middle", vertical: false };
    case "RIGHT":
      return { x: px - off, y: py, h: "end", v: "middle", vertical: false };
    case "TOP":
      return { x: px, y: py + off, h: "center", v: "top", vertical: false };
    case "BOTTOM":
      return { x: px, y: py - off, h: "center", v: "bottom", vertical: false };
    case "VLEFT":
      return { x: px, y: py - off, h: "start", v: "middle", vertical: true };
    case "VRIGHT":
      return { x: px, y: py + off, h: "end", v: "middle", vertical: true };
    case "VTOP":
      return { x: px + off, y: py, h: "center", v: "top", vertical: true };
    case "VBOTTOM":
      return { x: px - off, y: py, h: "center", v: "bottom", vertical: true };
    default:
      return null;
  }
}

export function symbolGeom(inst: SymbolInstance, def: SymbolDef | null | undefined): SymbolGeom {
  const m = ORIENT_MAT[inst.orient];
  const origin = { x: inst.x, y: inst.y };
  const w = (lx: number, ly: number): Point => {
    const p = matApply(m, lx, ly);
    return { x: inst.x + p.x, y: inst.y + p.y };
  };
  const local = emptyRect();
  if (def) {
    for (const s of def.shapes) shapeLocalBox(s, local);
    for (const p of def.pins) rectAdd(local, p.x, p.y);
  } else {
    rectAdd(local, PLACEHOLDER.x0, PLACEHOLDER.y0);
    rectAdd(local, PLACEHOLDER.x1, PLACEHOLDER.y1);
  }
  if (local.x0 === Infinity) rectAdd(rectAdd(local, -8, -8), 8, 8);
  const a = w(local.x0, local.y0);
  const b = w(local.x1, local.y1);
  const body = rectAdd(rectAdd(emptyRect(), a.x, a.y), b.x, b.y);
  const pins = def ? def.pins.map((p) => w(p.x, p.y)) : [];

  const texts: PlacedText[] = [];
  const windows = effectiveWindows(inst, def);
  const showHidden = renderSettings.get().showHiddenText;
  for (const win of windows) {
    const visible = windowVisible(win);
    if (!visible && !showHidden) continue;
    const value = attrValue(inst, def, win.id);
    if (value === undefined || value === "") continue;
    const role = win.id === 0 ? "inst" : win.id === 3 ? "value" : "attr";
    // An invisible window keeps its position; `Invisible` justification reads as Left.
    const t = placed(value, fontHeight(win.size > 0 ? win.size : 2), placeText(origin, inst.orient, win.x, win.y, parseJust(win.just)), role, win.id);
    if (!visible) t.hidden = true;
    texts.push(t);
  }
  if (def) {
    for (const t of def.texts) {
      const j = parseJust(t.just);
      if (j.hidden || t.text === "") continue;
      texts.push(placed(t.text, fontHeight(t.size), placeText(origin, inst.orient, t.x, t.y, j), "symtext"));
    }
    for (const p of def.pins) {
      if (!p.name) continue;
      const l = pinLabel(p.x, p.y, p.just, p.offset);
      if (!l) continue;
      // Pin names are full size like the other text (and bold with it).
      texts.push(placed(p.name, fontHeight(2), placeText(origin, inst.orient, l.x, l.y, l), "pinname"));
    }
  }
  return { inst, def, pins, body, texts, windows };
}

/** What attaches at a flag point: summed unit directions and the occupied sides. */
interface Attach {
  sx: number;
  sy: number;
  horiz: boolean;
  vert: boolean;
  /** Sides (axis directions from the point) that something attaches on. */
  sides: Set<"up" | "down" | "left" | "right">;
}

function flagAttach(f: Flag, sch: Schematic, symbols: SymbolGeom[]): Attach {
  let sx = 0;
  let sy = 0;
  let horiz = false;
  let vert = false;
  const sides = new Set<"up" | "down" | "left" | "right">();
  const add = (dx: number, dy: number) => {
    const len = Math.hypot(dx, dy);
    if (len > 0) {
      sx += dx / len;
      sy += dy / len;
      if (Math.abs(dx) >= Math.abs(dy)) {
        horiz = true;
        sides.add(dx > 0 ? "right" : "left");
      } else {
        vert = true;
        sides.add(dy > 0 ? "down" : "up");
      }
    }
  };
  for (const w of sch.wires) {
    if (w.x1 === f.x && w.y1 === f.y) add(w.x2 - f.x, w.y2 - f.y);
    else if (w.x2 === f.x && w.y2 === f.y) add(w.x1 - f.x, w.y1 - f.y);
  }
  for (const g of symbols) {
    if (g.pins.some((p) => p.x === f.x && p.y === f.y)) add((g.body.x0 + g.body.x1) / 2 - f.x, (g.body.y0 + g.body.y1) / 2 - f.y);
  }
  return { sx, sy, horiz, vert, sides };
}

const SIDE_DIRS: { side: "up" | "down" | "left" | "right"; d: Point }[] = [
  { side: "up", d: { x: 0, y: -1 } },
  { side: "right", d: { x: 1, y: 0 } },
  { side: "left", d: { x: -1, y: 0 } },
  { side: "down", d: { x: 0, y: 1 } },
];

/**
 * Direction (axis unit vector) a flag's label extends: away from what's
 * attached. `corner` is set when things attach from both a horizontal and a
 * vertical direction (a wire corner or a T): those labels go on the first
 * side with nothing attached, preferring above, then right, left, below, so
 * no wire runs through the text. `free` lists the unattached sides in that order.
 */
function flagDirection(f: Flag, sch: Schematic, symbols: SymbolGeom[]): { dir: Point; corner: boolean; free: Point[] } {
  const { sx, sy, horiz, vert, sides } = flagAttach(f, sch, symbols);
  const free = SIDE_DIRS.filter((s) => !sides.has(s.side)).map((s) => s.d);
  const r = flagDirectionOf(sx, sy, horiz, vert, free);
  return { ...r, free };
}

function flagDirectionOf(sx: number, sy: number, horiz: boolean, vert: boolean, free: Point[]): { dir: Point; corner: boolean } {
  if (horiz && vert) return { dir: free[0] ?? { x: 0, y: -1 }, corner: true };
  // Attached from opposite sides along one axis (a pin on a wire end): beside the line, not on it.
  if (sx === 0 && sy === 0) return { dir: vert ? { x: 1, y: 0 } : { x: 0, y: -1 }, corner: false };
  // Extend opposite to the dominant attachment.
  if (Math.abs(sx) >= Math.abs(sy)) return { dir: { x: sx > 0 ? -1 : 1, y: 0 }, corner: false };
  return { dir: { x: 0, y: sy > 0 ? -1 : 1 }, corner: false };
}

/**
 * Which way a ground or COM symbol points: away from what it's attached to
 * when everything attached comes from a single side (a horizontal wire end
 * gives a sideways triangle, a wire from below one pointing up). Otherwise,
 * or with nothing attached, it points down. See re/docs/spec/answers.md.
 */
export function groundDirection(f: Flag, sch: Schematic, symbols: SymbolGeom[]): Point {
  const { sx, sy, horiz, vert } = flagAttach(f, sch, symbols);
  if (horiz && !vert && Math.abs(sx) > 1e-9) return { x: sx > 0 ? -1 : 1, y: 0 };
  if (vert && !horiz && sy > 1e-9) return { x: 0, y: -1 };
  return { x: 0, y: 1 };
}

/** Bounding box of a ground/COM symbol pointing along `dir` from (x, y). */
export function groundBox(x: number, y: number, dir: Point, style: "ground" | "com"): Rect {
  const half = style === "ground" ? GND_HALF_W : COM_HEAD + 1;
  const depth = style === "ground" ? GND_DEPTH : COM_LEAD;
  if (dir.x !== 0) {
    return dir.x > 0 ? { x0: x, y0: y - half, x1: x + depth, y1: y + half } : { x0: x - depth, y0: y - half, x1: x, y1: y + half };
  }
  return dir.y < 0 ? { x0: x - half, y0: y - depth, x1: x + half, y1: y } : { x0: x - half, y0: y, x1: x + half, y1: y + depth };
}

const FLAG_EM = fontHeight(2);
/** Gap between a label's anchor point and its text. */
export const LABEL_GAP = 6;
/** Extra room for the pointed ends of port shapes. */
export const PORT_TIP = 10;

/**
 * Ground is a hollow down-pointing triangle whose top edge sits on the flag
 * point, with no lead. COM is a short lead ending in an open V arrowhead.
 * Sizes in schematic units from the flag point, shared by render and hit testing.
 */
export const GND_HALF_W = 16;
export const GND_DEPTH = 16;
export const COM_LEAD = 22;
export const COM_HEAD = 9;

function labelPlace(f: Flag, dir: Point, gap: number): TextPlacement {
  if (dir.x > 0) return { x: f.x + gap, y: f.y, vertical: false, h: "start", v: "middle" };
  if (dir.x < 0) return { x: f.x - gap, y: f.y, vertical: false, h: "end", v: "middle" };
  if (dir.y > 0) return { x: f.x, y: f.y + gap, vertical: false, h: "center", v: "top" };
  return { x: f.x, y: f.y - gap, vertical: false, h: "center", v: "bottom" };
}

function flagGeom(f: Flag, sch: Schematic, symbols: SymbolGeom[], connected: boolean, avoid: Rect[]): FlagGeom {
  if (f.name === "0") {
    const dir = groundDirection(f, sch, symbols);
    return { flag: f, style: "ground", dir, box: groundBox(f.x, f.y, dir, "ground"), connected };
  }
  if (f.name.toUpperCase() === "COM") {
    const dir = groundDirection(f, sch, symbols);
    return { flag: f, style: "com", dir, box: groundBox(f.x, f.y, dir, "com"), connected };
  }
  const { dir: dir0, corner, free } = flagDirection(f, sch, symbols);
  const style: FlagStyle = f.iopin ? "port" : "label";
  const gap = style === "port" ? LABEL_GAP + PORT_TIP : LABEL_GAP;
  let dir = dir0;
  let text = placed(f.name, FLAG_EM, labelPlace(f, dir, gap), "flag");
  // Nudge plain labels off instance names and earlier labels: try the other free sides.
  if (style === "label" && avoid.some((r) => rectIntersects(r, text.box))) {
    const alts: Point[] = corner ? free : [{ x: 0, y: -1 }, { x: 0, y: 1 }, { x: -dir.x, y: -dir.y }];
    for (const d of alts) {
      if (d.x === dir.x && d.y === dir.y) continue;
      const t = placed(f.name, FLAG_EM, labelPlace(f, d, gap), "flag");
      if (!avoid.some((r) => rectIntersects(r, t.box))) {
        dir = d;
        text = t;
        break;
      }
    }
  }
  const box = rectAdd({ ...text.box }, f.x, f.y);
  return { flag: f, style, dir, text, box: style === "port" ? rectInflateDir(box, dir) : box, connected };
}

function rectInflateDir(r: Rect, dir: Point): Rect {
  const pad = PORT_TIP;
  return { x0: r.x0 - (dir.x < 0 ? pad : 3), y0: r.y0 - (dir.y < 0 ? pad : 3), x1: r.x1 + (dir.x > 0 ? pad : 3), y1: r.y1 + (dir.y > 0 ? pad : 3) };
}

// ---------------------------------------------------------------- symbol editor (Schematic.symbol set)

/** Half size of the pin marker square. */
export const PIN_MARK = 4;

/** A PIN of the symbol being edited: a small square plus its label (asy.md PIN). */
function pinGeom(f: Flag): FlagGeom {
  const info = f.pin ?? { just: "LEFT", offset: 8, order: 0 };
  const l = f.name ? pinLabel(f.x, f.y, info.just, info.offset) : null;
  const text = l ? placed(f.name, fontHeight(2), placeText({ x: 0, y: 0 }, "R0", l.x, l.y, l), "pinname") : undefined;
  const box: Rect = { x0: f.x - PIN_MARK, y0: f.y - PIN_MARK, x1: f.x + PIN_MARK, y1: f.y + PIN_MARK };
  if (text) rectUnion(box, text.box);
  return { flag: f, style: "pin", dir: { x: 0, y: 0 }, text, box };
}

/** What an attribute window shows in the symbol editor: the default value, else the attribute's name. */
export function windowLabel(id: number, sch: Schematic): string {
  const name = attrName(id) ?? `Attribute ${id}`;
  const v = sch.symbol?.attrs.findLast((a) => a.key.toLowerCase() === name.toLowerCase())?.value;
  return v ? v : name;
}

function windowPlacement(t: TextItem, sch: Schematic): PlacedText {
  const id = t.window!;
  const role: TextRole = id === 0 ? "inst" : id === 3 ? "value" : "attr";
  return { ...textItemPlacement({ ...t, text: windowLabel(id, sch) }), role, attrId: id };
}

export function textItemPlacement(t: TextItem): PlacedText {
  return placed(t.text, fontHeight(t.size), placeText({ x: t.x, y: t.y }, "R0", 0, 0, parseJust(t.just)), t.kind);
}

export function buildScene(sch: Schematic, lookup: SymbolLookup, dataText?: (d: DataFlag, partial: { sch: Schematic; symbols: SymbolGeom[] }) => string): Scene {
  const symbols = sch.symbols.map((s) => symbolGeom(s, lookup(s.name)));
  const symbolById = new Map(symbols.map((g) => [g.inst.id, g]));
  const pins = symbols.flatMap((g) => g.pins);
  const conn = computeConnectivity(sch.wires, pins, sch.flags);
  const index = new WireIndex(sch.wires);
  const isConnected = (f: Flag) => (conn.degree.get(pointKey(f.x, f.y)) ?? 0) > 0 || index.throughInterior(f.x, f.y).length > 0;
  // Labels steer clear of instance names (and of labels placed before them).
  const avoid: Rect[] = [];
  for (const g of symbols) for (const t of g.texts) if (t.role === "inst") avoid.push(t.box);
  const flags = sch.flags.map((f) => {
    if (sch.symbol) return pinGeom(f);
    const g = flagGeom(f, sch, symbols, isConnected(f), avoid);
    if (g.text) avoid.push(g.text.box);
    return g;
  });
  const dataflags = sch.dataflags.map((d) => {
    const text = placed(dataText ? dataText(d, { sch, symbols }) : d.expr || "◇", FLAG_EM * 0.85, { x: d.x + LABEL_GAP, y: d.y - LABEL_GAP, vertical: false, h: "start", v: "bottom" }, "dataflag");
    return { flag: d, text, box: rectAdd({ ...text.box }, d.x, d.y) };
  });
  const texts = sch.texts.map((t) => ({ item: t, placed: sch.symbol && t.window !== undefined ? windowPlacement(t, sch) : textItemPlacement(t) }));
  // Attribute labels step off wires, net/data labels and other parts' text (G-16).
  if (!sch.symbol && renderSettings.get().declutter) declutterLabels(symbols, sch.wires, [...flags.map((f) => f.box), ...dataflags.map((d) => d.box), ...texts.map((t) => t.placed.box)]);
  const bounds = emptyRect();
  for (const g of symbols) {
    rectUnion(bounds, g.body);
    for (const t of g.texts) rectUnion(bounds, t.box);
  }
  for (const w of sch.wires) rectAdd(rectAdd(bounds, w.x1, w.y1), w.x2, w.y2);
  for (const f of flags) rectUnion(bounds, f.box);
  for (const d of dataflags) rectUnion(bounds, d.box);
  for (const t of texts) rectUnion(bounds, t.placed.box);
  for (const s of sch.shapes) shapeLocalBox(s, bounds);
  for (const b of sch.bustaps) rectAdd(rectAdd(bounds, b.x1, b.y1), b.x2, b.y2);
  return { sch, symbols, symbolById, flags, dataflags, texts, conn, bounds };
}
