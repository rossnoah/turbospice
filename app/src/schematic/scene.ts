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
import { computeConnectivity, type Connectivity } from "./connectivity";
import {
  emptyRect,
  fontHeight,
  matApply,
  ORIENT_MAT,
  parseJust,
  placeText,
  rectAdd,
  rectUnion,
  textBox,
  type HAlign,
  type Rect,
  type TextPlacement,
  type VAlign,
} from "./geometry";
import type { SymbolLookup } from "./symbols";
import { blockSize } from "./text";

export type TextRole = "inst" | "value" | "attr" | "symtext" | "pinname" | "directive" | "comment" | "flag" | "dataflag";

export interface PlacedText {
  text: string;
  /** Em height in schematic units. */
  em: number;
  place: TextPlacement;
  box: Rect;
  role: TextRole;
  attrId?: number;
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

function placed(text: string, em: number, place: TextPlacement, role: TextRole, attrId?: number): PlacedText {
  const { w, h } = blockSize(text, em);
  return { text, em, place, box: textBox(place, w, h), role, attrId };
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
  for (const win of windows) {
    if (!windowVisible(win)) continue;
    const value = attrValue(inst, def, win.id);
    if (value === undefined || value === "") continue;
    const role = win.id === 0 ? "inst" : win.id === 3 ? "value" : "attr";
    texts.push(placed(value, fontHeight(win.size), placeText(origin, inst.orient, win.x, win.y, parseJust(win.just)), role, win.id));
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
      texts.push(placed(p.name, fontHeight(2) * 0.8, placeText(origin, inst.orient, l.x, l.y, l), "pinname"));
    }
  }
  return { inst, def, pins, body, texts, windows };
}

/** Direction (axis unit vector) a flag's label extends: away from what's attached. */
function flagDirection(f: Flag, sch: Schematic, symbols: SymbolGeom[]): Point {
  let sx = 0;
  let sy = 0;
  const add = (dx: number, dy: number) => {
    const len = Math.hypot(dx, dy);
    if (len > 0) {
      sx += dx / len;
      sy += dy / len;
    }
  };
  for (const w of sch.wires) {
    if (w.x1 === f.x && w.y1 === f.y) add(w.x2 - f.x, w.y2 - f.y);
    else if (w.x2 === f.x && w.y2 === f.y) add(w.x1 - f.x, w.y1 - f.y);
  }
  for (const g of symbols) {
    if (g.pins.some((p) => p.x === f.x && p.y === f.y)) add((g.body.x0 + g.body.x1) / 2 - f.x, (g.body.y0 + g.body.y1) / 2 - f.y);
  }
  if (sx === 0 && sy === 0) return { x: 0, y: -1 };
  // Extend opposite to the dominant attachment.
  if (Math.abs(sx) >= Math.abs(sy)) return { x: sx > 0 ? -1 : 1, y: 0 };
  return { x: 0, y: sy > 0 ? -1 : 1 };
}

const FLAG_EM = fontHeight(2);
/** Gap between a label's anchor point and its text. */
export const LABEL_GAP = 6;
/** Extra room for the pointed ends of port shapes. */
export const PORT_TIP = 10;

function flagGeom(f: Flag, sch: Schematic, symbols: SymbolGeom[]): FlagGeom {
  if (f.name === "0") return { flag: f, style: "ground", dir: { x: 0, y: 1 }, box: { x0: f.x - 16, y0: f.y, x1: f.x + 16, y1: f.y + 22 } };
  if (f.name.toUpperCase() === "COM") return { flag: f, style: "com", dir: { x: 0, y: 1 }, box: { x0: f.x - 14, y0: f.y, x1: f.x + 14, y1: f.y + 22 } };
  const dir = flagDirection(f, sch, symbols);
  const style: FlagStyle = f.iopin ? "port" : "label";
  const gap = style === "port" ? LABEL_GAP + PORT_TIP : LABEL_GAP;
  let place: TextPlacement;
  if (dir.x > 0) place = { x: f.x + gap, y: f.y, vertical: false, h: "start", v: "middle" };
  else if (dir.x < 0) place = { x: f.x - gap, y: f.y, vertical: false, h: "end", v: "middle" };
  else if (dir.y > 0) place = { x: f.x, y: f.y + gap, vertical: false, h: "center", v: "top" };
  else place = { x: f.x, y: f.y - gap, vertical: false, h: "center", v: "bottom" };
  const text = placed(f.name, FLAG_EM, place, "flag");
  const box = rectAdd({ ...text.box }, f.x, f.y);
  return { flag: f, style, dir, text, box: style === "port" ? rectInflateDir(box, dir) : box };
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
  const text = l ? placed(f.name, fontHeight(2) * 0.8, placeText({ x: 0, y: 0 }, "R0", l.x, l.y, l), "pinname") : undefined;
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
  const flags = sch.flags.map((f) => (sch.symbol ? pinGeom(f) : flagGeom(f, sch, symbols)));
  const dataflags = sch.dataflags.map((d) => {
    const text = placed(dataText ? dataText(d, { sch, symbols }) : d.expr || "◇", FLAG_EM * 0.85, { x: d.x + LABEL_GAP, y: d.y - LABEL_GAP, vertical: false, h: "start", v: "bottom" }, "dataflag");
    return { flag: d, text, box: rectAdd({ ...text.box }, d.x, d.y) };
  });
  const texts = sch.texts.map((t) => ({ item: t, placed: sch.symbol && t.window !== undefined ? windowPlacement(t, sch) : textItemPlacement(t) }));
  const pins = symbols.flatMap((g) => g.pins);
  const conn = computeConnectivity(sch.wires, pins, sch.flags);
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
