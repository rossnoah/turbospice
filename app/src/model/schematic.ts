/**
 * Schematic (.asc) and symbol (.asy) document model.
 *
 * This is the JSON shape the UI works with. It is intended to match what
 * `tspice-schematic` will serialize; until that crate exists the temporary
 * TypeScript parser in `src/temp/asc.ts` produces it. Field names follow the
 * record names in `re/docs/formats/asc.md` and `asy.md`.
 *
 * Coordinates are integer schematic units, x right, y down. The electrical
 * grid is 16 units.
 */

export const GRID = 16;

export type Orient = "R0" | "R90" | "R180" | "R270" | "M0" | "M90" | "M180" | "M270";
export const ORIENTS: Orient[] = ["R0", "R90", "R180", "R270", "M0", "M90", "M180", "M270"];

/** Justification keyword as written in the file (case preserved). */
export type Just = string;

export interface Point {
  x: number;
  y: number;
}

export interface Wire {
  id: string;
  x1: number;
  y1: number;
  x2: number;
  y2: number;
}

export type IoPinKind = "In" | "Out" | "BiDir";

export interface Flag {
  id: string;
  x: number;
  y: number;
  /** Net name; `0` is ground. */
  name: string;
  iopin?: IoPinKind;
}

export interface DataFlag {
  id: string;
  x: number;
  y: number;
  expr: string;
}

export interface BusTap {
  id: string;
  x1: number;
  y1: number;
  x2: number;
  y2: number;
}

/** A WINDOW record: where an attribute's text is drawn, in symbol-local coords. */
export interface AttrWindow {
  /** Attribute id: 0 InstName, 3 Value, 38 SpiceModel, 39 SpiceLine, 40 SpiceLine2, 123 Value2 ... */
  id: number;
  x: number;
  y: number;
  just: Just;
  size: number;
}

export interface SymbolInstance {
  id: string;
  /** Symbol name as written, e.g. `res`, `OpAmps\\LT1001`. */
  name: string;
  x: number;
  y: number;
  orient: Orient;
  /** Instance WINDOW overrides, in file order. */
  windows: AttrWindow[];
  /** SYMATTR key/value pairs, in file order. */
  attrs: [string, string][];
}

export type TextKind = "directive" | "comment";

export interface TextItem {
  id: string;
  x: number;
  y: number;
  just: Just;
  size: number;
  kind: TextKind;
  /** Text with real newlines (the file stores `\n` escapes). */
  text: string;
}

export type ShapeType = "LINE" | "RECTANGLE" | "CIRCLE" | "ARC";

export interface Shape {
  id: string;
  type: ShapeType;
  /** Line width keyword, normally `Normal`. */
  width: string;
  /** LINE/RECTANGLE/CIRCLE: x1 y1 x2 y2. ARC: x1 y1 x2 y2 sx sy ex ey. */
  pts: number[];
  /** 0 solid, 1 dash, 2 dot, 3 dash-dot, 4 dash-dot-dot. Undefined = omitted in file. */
  style?: number;
}

export interface Schematic {
  version: string;
  sheet: { n: number; w: number; h: number };
  wires: Wire[];
  flags: Flag[];
  dataflags: DataFlag[];
  bustaps: BusTap[];
  symbols: SymbolInstance[];
  texts: TextItem[];
  shapes: Shape[];
}

export interface SymbolText {
  x: number;
  y: number;
  just: Just;
  size: number;
  text: string;
}

export interface SymbolPin {
  x: number;
  y: number;
  just: string;
  offset: number;
  name: string;
  order: number;
}

export interface SymbolDef {
  /** Resolved name (bare, lower case not guaranteed). */
  name: string;
  type: "CELL" | "BLOCK";
  shapes: Shape[];
  texts: SymbolText[];
  windows: AttrWindow[];
  attrs: [string, string][];
  pins: SymbolPin[];
  /** Where it came from (file path, or `builtin:`). */
  source?: string;
}

export const ATTR_NAMES: Record<number, string> = {
  0: "InstName",
  1: "Type",
  2: "RefName",
  3: "Value",
  38: "SpiceModel",
  39: "SpiceLine",
  40: "SpiceLine2",
  47: "Def_Sub",
  123: "Value2",
  150: "SpiceLine3",
};

export const ATTR_IDS: Record<string, number> = Object.fromEntries(
  Object.entries(ATTR_NAMES).map(([k, v]) => [v, Number(k)]),
);

export function emptySchematic(): Schematic {
  return {
    version: "4",
    sheet: { n: 1, w: 880, h: 680 },
    wires: [],
    flags: [],
    dataflags: [],
    bustaps: [],
    symbols: [],
    texts: [],
    shapes: [],
  };
}

export function getAttr(attrs: [string, string][], key: string): string | undefined {
  const k = key.toLowerCase();
  let v: string | undefined;
  for (const [a, b] of attrs) if (a.toLowerCase() === k) v = b;
  return v;
}

export function setAttr(attrs: [string, string][], key: string, value: string): [string, string][] {
  const k = key.toLowerCase();
  const out = attrs.map((p) => [...p] as [string, string]);
  const i = out.findIndex(([a]) => a.toLowerCase() === k);
  if (i >= 0) out[i][1] = value;
  else out.push([key, value]);
  return out;
}

let idCounter = 0;
export function newId(prefix = "e"): string {
  idCounter += 1;
  return `${prefix}${idCounter.toString(36)}`;
}
