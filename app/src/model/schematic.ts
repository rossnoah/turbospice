/**
 * Schematic (.asc) and symbol (.asy) document model.
 *
 * This is the editing model the UI works with. Files are read and written by
 * the Rust crate `tspice-schematic`; `model/interop.ts` maps its documents to
 * and from this shape. Field names follow the record names in
 * `re/docs/formats/asc.md` and `asy.md`.
 *
 * `ord` and `raw` (on records read from a file) are opaque provenance: the
 * record's position in the file and its original text. They let an unchanged
 * file be written back byte for byte. Edits may leave them stale; Rust only
 * reuses `raw` while it still parses to the record's current value.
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

/** Where a record came from (see the module comment). */
export interface Provenance {
  /** Index of the record in the original file's item list. */
  ord?: number;
  /** Original record text. */
  raw?: string | null;
}

export interface Wire extends Provenance {
  id: string;
  x1: number;
  y1: number;
  x2: number;
  y2: number;
}

export type IoPinKind = "In" | "Out" | "BiDir";

export interface Flag extends Provenance {
  id: string;
  x: number;
  y: number;
  /** Net name; `0` is ground. */
  name: string;
  iopin?: IoPinKind;
  /** Original text of the IOPIN record. */
  iopinRaw?: string | null;
  /** Symbol editor: this point item is a PIN of the `.asy` being edited (`name` = PinName). */
  pin?: PinInfo;
}

/** PIN record details for the symbol editor (see `model/symbolDoc.ts`). */
export interface PinInfo {
  /** Label justification: NONE, LEFT, RIGHT, TOP, BOTTOM, VLEFT, VRIGHT, VTOP, VBOTTOM. */
  just: string;
  /** Label distance from the pin. */
  offset: number;
  /** SpiceOrder (1-based netlist position). */
  order: number;
  /** The PINATTR records as read (key, value, original text), in file order. */
  attrs?: Attr[];
}

export interface DataFlag extends Provenance {
  id: string;
  x: number;
  y: number;
  expr: string;
}

export interface BusTap extends Provenance {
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
  /** The file omitted the size field (default 2). */
  sizeOmitted?: boolean;
  raw?: string | null;
}

/** A SYMATTR key/value pair, plus its original record text when read from a file. */
export type Attr = [key: string, value: string, raw?: string | null];

export interface SymbolInstance extends Provenance {
  id: string;
  /** Symbol name as written, e.g. `res`, `OpAmps\\LT1001`. */
  name: string;
  x: number;
  y: number;
  orient: Orient;
  /** Instance WINDOW overrides, in file order. */
  windows: AttrWindow[];
  /** SYMATTR key/value pairs, in file order. */
  attrs: Attr[];
}

export type TextKind = "directive" | "comment";

export interface TextItem extends Provenance {
  id: string;
  x: number;
  y: number;
  just: Just;
  size: number;
  kind: TextKind;
  /** Text with real newlines (the file stores `\n` escapes). */
  text: string;
  /** Written without a `!`/`;` prefix (shown as a comment). */
  plain?: boolean;
  /** Symbol editor: this text is the WINDOW of attribute `window` (text = what is shown). */
  window?: number;
  /** WINDOW record without a size field. */
  sizeOmitted?: boolean;
}

export type ShapeType = "LINE" | "RECTANGLE" | "CIRCLE" | "ARC";

export interface Shape extends Provenance {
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
  /** File-level provenance from the Rust document (absent for new drafts). */
  file?: SchematicFileInfo;
  /** Set when this document is an `.asy` symbol open in the symbol editor. */
  symbol?: SymbolDocInfo;
}

/** A SYMATTR record of a symbol being edited. */
export interface SymAttrItem extends Provenance {
  key: string;
  value: string;
}

/** Symbol-level parts of an `.asy` open in the symbol editor. */
export interface SymbolDocInfo {
  /** `SymbolType` value as written (CELL, BLOCK...). */
  type: string;
  typeRaw?: string | null;
  hasType: boolean;
  /** SYMATTR records, in file order. */
  attrs: SymAttrItem[];
}

/** Parts of the original file that the editing model doesn't represent. */
export interface SchematicFileInfo {
  versionRaw?: string | null;
  sheetRaw?: string | null;
  hasVersion: boolean;
  hasSheet: boolean;
  trailing?: string | null;
  source?: unknown;
  /** Unrecognized lines, kept verbatim at their original position. */
  unknown: { ord: number; line: string; raw?: string | null }[];
  diagnostics: string[];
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

export function getAttr(attrs: readonly Attr[], key: string): string | undefined {
  const k = key.toLowerCase();
  let v: string | undefined;
  for (const [a, b] of attrs) if (a.toLowerCase() === k) v = b;
  return v;
}

export function setAttr(attrs: readonly Attr[], key: string, value: string): Attr[] {
  const k = key.toLowerCase();
  const out = attrs.map((p) => [...p] as Attr);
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

/** Finds a symbol by name: `undefined` = still loading, `null` = unresolved. */
export type SymbolLookup = (name: string) => SymbolDef | null | undefined;
