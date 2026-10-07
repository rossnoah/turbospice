/**
 * JSON shapes of the Rust engine's documents (`tspice-schematic` serde
 * output). Only `model/interop.ts` and the engine wrappers should need these;
 * the UI works with the editing model in `model/schematic.ts`.
 *
 * `raw` fields carry each record's original source text (with any blank
 * lines before it). They are opaque to the UI: Rust reuses them when a record
 * still means the same thing, which keeps unchanged files byte-identical.
 */

export interface RsPoint {
  x: number;
  y: number;
}

/** A Rust enum with a catch-all `Other(String)` variant. */
export type RsOpen<T extends string> = T | { Other: string };

export type RsJust = RsOpen<"Left" | "Right" | "Center" | "Top" | "Bottom" | "VLeft" | "VRight" | "VCenter" | "VTop" | "VBottom" | "Invisible">;

export type RsOrientation = "R0" | "R90" | "R180" | "R270" | "M0" | "M90" | "M180" | "M270";

export interface RsSourceInfo {
  encoding: string;
  newline: string;
  final_newline: boolean;
}

export interface RsDiagnostic {
  line: number;
  message: string;
}

export interface RsWindow {
  id: number;
  pos: RsPoint;
  just: RsJust;
  size: number | null;
  raw?: string | null;
}

export interface RsAttr {
  key: string;
  value: string;
  raw?: string | null;
}

export interface RsText {
  pos: RsPoint;
  just: RsJust;
  size: number;
  text: string;
  raw?: string | null;
}

export type RsShapeKind = "Line" | "Rectangle" | "Circle" | "Arc";

export interface RsShape {
  kind: RsShapeKind;
  width: string;
  p1: RsPoint;
  p2: RsPoint;
  arc?: [RsPoint, RsPoint] | null;
  style?: number | null;
  raw?: string | null;
}

export type RsAscItem =
  | { type: "wire"; a: RsPoint; b: RsPoint; raw?: string | null }
  | { type: "bustap"; a: RsPoint; b: RsPoint; raw?: string | null }
  | { type: "flag"; pos: RsPoint; name: string; iopin?: { polarity: RsOpen<"In" | "Out" | "BiDir">; raw?: string | null } | null; raw?: string | null }
  | { type: "dataflag"; pos: RsPoint; expr: string; raw?: string | null }
  | { type: "symbol"; name: string; pos: RsPoint; orientation: RsOrientation; windows: RsWindow[]; attrs: RsAttr[]; raw?: string | null }
  | ({ type: "text" } & RsText)
  | ({ type: "shape" } & RsShape)
  | { type: "unknown"; line: string; raw?: string | null };

export interface RsSchematic {
  version: { value: string; raw?: string | null } | null;
  sheet: { number: number; width: number; height: number; raw?: string | null } | null;
  items: RsAscItem[];
  trailing?: string | null;
  source?: RsSourceInfo;
  diagnostics?: RsDiagnostic[];
}

export type RsPinJust = RsOpen<"None" | "Left" | "Right" | "Top" | "Bottom" | "VLeft" | "VRight" | "VTop" | "VBottom">;

export interface RsPin {
  pos: RsPoint;
  just: RsPinJust;
  offset: number;
  attrs: RsAttr[];
  raw?: string | null;
}

export type RsAsyItem =
  | ({ type: "shape" } & RsShape)
  | ({ type: "text" } & RsText)
  | ({ type: "window" } & RsWindow)
  | ({ type: "attr" } & RsAttr)
  | ({ type: "pin" } & RsPin)
  | { type: "unknown"; line: string; raw?: string | null };

export interface RsSymbol {
  version: { value: string; raw?: string | null } | null;
  symbol_type: { value: RsOpen<"Cell" | "Block">; raw?: string | null } | null;
  items: RsAsyItem[];
  trailing?: string | null;
  source?: RsSourceInfo;
  diagnostics?: RsDiagnostic[];
}

export type RsNetKind = "ground" | "label" | "auto" | "pin-only" | "unconnected" | "floating";

export interface RsNet {
  name: string;
  kind: RsNetKind;
  wires: number[];
  flags: number[];
  pins: [number, number][];
}

export interface RsNets {
  nets: RsNet[];
  elements: [number, string][];
  pin_names: [number, string[]][];
}

export interface RsNetlistResult {
  text: string;
  diagnostics: string[];
}
