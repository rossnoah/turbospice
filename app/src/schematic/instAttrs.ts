/**
 * Helpers for editing a placed symbol's attributes: `key=value` parameter
 * lists (SpiceLine), attribute changes that keep unchanged records'
 * provenance, window visibility, SPICE number formatting and standard
 * (E-series) values.
 *
 * Pure module.
 */
import { ATTR_IDS, getAttr, type Attr, type AttrWindow, type Schematic, type SymbolDef, type SymbolInstance } from "../model/schematic";
import { effectiveWindows, windowVisible } from "./scene";

// ---------------------------------------------------------------- parameter lists

export interface ParamList {
  /** `key=value` pairs in order (keys as written). */
  params: [string, string][];
  /** Tokens that aren't `key=value`, kept verbatim (in order, before the params). */
  extra: string[];
}

/** Split on whitespace, keeping quoted strings, `{...}` and `(...)` together; `a = b` is one token `a=b`. */
export function paramTokens(s: string): string[] {
  const out: string[] = [];
  let cur = "";
  let depth = 0;
  let quote = false;
  const push = () => {
    if (cur) out.push(cur);
    cur = "";
  };
  for (let i = 0; i < s.length; i++) {
    const c = s.charAt(i);
    if (quote) {
      cur += c;
      if (c === '"') quote = false;
      continue;
    }
    if (c === '"') {
      quote = true;
      cur += c;
    } else if (c === "{" || c === "(") {
      depth++;
      cur += c;
    } else if (c === "}" || c === ")") {
      depth = Math.max(0, depth - 1);
      cur += c;
    } else if (/\s/.test(c) && depth === 0) {
      push();
    } else {
      cur += c;
    }
  }
  push();
  // Join `a = b`, `a= b`, `a =b`.
  const joined: string[] = [];
  for (let i = 0; i < out.length; i++) {
    const t = out[i];
    if (t === "=" && joined.length && i + 1 < out.length) joined[joined.length - 1] += `=${out[++i]}`;
    else if (t.endsWith("=") && i + 1 < out.length && !out[i + 1].includes("=")) joined.push(t + out[++i]);
    else if (t.startsWith("=") && joined.length) joined[joined.length - 1] += t;
    else joined.push(t);
  }
  return joined;
}

export function parseParams(...parts: (string | undefined)[]): ParamList {
  const params: [string, string][] = [];
  const extra: string[] = [];
  for (const p of parts) {
    if (!p) continue;
    for (const t of paramTokens(p)) {
      const eq = t.indexOf("=");
      if (eq > 0) params.push([t.slice(0, eq), t.slice(eq + 1)]);
      else extra.push(t);
    }
  }
  return { params, extra };
}

export function formatParams(p: ParamList): string {
  return [...p.extra, ...p.params.filter(([, v]) => v.trim() !== "").map(([k, v]) => `${k}=${v.trim()}`)].join(" ");
}

export function getParam(p: ParamList, key: string): string {
  const k = key.toLowerCase();
  const hit = p.params.find(([a]) => a.toLowerCase() === k);
  return hit ? hit[1] : "";
}

/** Set (or with `""`, remove) a parameter, keeping its position and spelling. */
export function setParam(p: ParamList, key: string, value: string): ParamList {
  const k = key.toLowerCase();
  const i = p.params.findIndex(([a]) => a.toLowerCase() === k);
  const params = p.params.map((x) => [...x] as [string, string]);
  if (i >= 0) {
    if (value.trim() === "") params.splice(i, 1);
    else params[i][1] = value;
  } else if (value.trim() !== "") params.push([key, value]);
  return { params, extra: p.extra };
}

export function unquote(v: string): string {
  return v.length >= 2 && v.startsWith('"') && v.endsWith('"') ? v.slice(1, -1) : v;
}

export function quote(v: string): string {
  return v === "" ? "" : `"${v.replace(/"/g, "'")}"`;
}

// ---------------------------------------------------------------- attribute edits

/**
 * Apply attribute changes to an instance: `value === null` (or `""` for
 * attributes the symbol doesn't default) removes the attribute. Unchanged
 * attributes keep their original record text.
 */
export function withAttrs(inst: SymbolInstance, def: SymbolDef | null | undefined, changes: Record<string, string | null>): Attr[] {
  let attrs: Attr[] = inst.attrs.map((a) => [...a] as Attr);
  for (const [key, value] of Object.entries(changes)) {
    const k = key.toLowerCase();
    const i = attrs.findIndex(([a]) => a.toLowerCase() === k);
    const symDefault = def ? getAttr(def.attrs, key) : undefined;
    if (value === null || (value === "" && symDefault === undefined)) {
      if (i >= 0) attrs = attrs.filter((_, j) => j !== i);
      continue;
    }
    if (i >= 0) {
      if (attrs[i][1] !== value) attrs[i] = [attrs[i][0], value];
    } else if (value !== symDefault) {
      attrs.push([key, value]);
    }
  }
  return attrs;
}

/** Instance value of an attribute, else the symbol default, else "". */
export function attrOf(inst: SymbolInstance, def: SymbolDef | null | undefined, key: string): string {
  return getAttr(inst.attrs, key) ?? (def ? getAttr(def.attrs, key) : undefined) ?? "";
}

/** Effective prefix: the instance override, else the symbol's. */
export function prefixOf(inst: SymbolInstance, def: SymbolDef | null | undefined): string {
  return attrOf(inst, def, "Prefix").trim();
}

// ---------------------------------------------------------------- kinds

export type ComponentKind =
  | "res"
  | "cap"
  | "ind"
  | "bead"
  | "vsrc"
  | "isrc"
  | "diode"
  | "bjt"
  | "mos"
  | "jfet"
  | "subckt"
  | "block"
  | "bsrc"
  | "dep"
  | "switch"
  | "tline"
  | "ltra"
  | "generic";

/**
 * A BLOCK symbol is a hierarchical sheet only with an X (or no) prefix;
 * BLOCK symbols with special prefixes (ferrite beads' `L_Ferrite_Bead`)
 * are devices. The Project panel uses this to list child sheets.
 */
export function isHierarchicalBlock(inst: SymbolInstance, def: SymbolDef | null | undefined): boolean {
  if (def?.type !== "BLOCK") return false;
  const p = prefixOf(inst, def).toUpperCase();
  return p === "" || p === "X";
}

/** Which editor a part gets, from its prefix (and symbol type). */
export function componentKind(inst: SymbolInstance, def: SymbolDef | null | undefined): ComponentKind {
  const p = prefixOf(inst, def).toUpperCase();
  if (p.startsWith("L_FERRITE") || p === "L_BEAD") return "bead";
  if (isHierarchicalBlock(inst, def)) return "block";
  if (p.startsWith("L_")) return "generic";
  switch (p.charAt(0)) {
    case "R":
      return "res";
    case "C":
      return "cap";
    case "L":
      return "ind";
    case "V":
      return "vsrc";
    case "I":
      return "isrc";
    case "D":
      return "diode";
    case "Q":
      return "bjt";
    case "M":
      return "mos";
    case "J":
      return "jfet";
    case "X":
      return "subckt";
    case "B":
      return "bsrc";
    case "E":
    case "F":
    case "G":
    case "H":
      return "dep";
    case "S":
    case "W":
      return "switch";
    case "T":
      return "tline";
    case "O":
      return "ltra";
    default:
      return "generic";
  }
}

// ---------------------------------------------------------------- subcircuit netlisting rules

/**
 * How an X part netlists (LTspice Help: superexpertmode):
 * - `modelfile`: a ModelFile is set; it is included with `.lib` and the
 *   line is `SpiceModel Value Value2 SpiceLine SpiceLine2`, all editable;
 * - `locked`: the symbol fixes the call (Value and Value2 on the symbol and
 *   no ModelFile; SpiceModel names the library). Nothing is editable;
 * - `value`: anything else; Value is the subcircuit name.
 *
 * Mirrors `Attrs::new` in crates/tspice-schematic/src/netlist.rs.
 */
export type SubcktRule = "modelfile" | "locked" | "value";

export function subcktRule(inst: SymbolInstance, def: SymbolDef | null | undefined): SubcktRule {
  const own = (k: string) => getAttr(inst.attrs, k);
  const sym = (k: string) => (def ? getAttr(def.attrs, k) : undefined);
  if ((own("ModelFile") ?? sym("ModelFile")) !== undefined) return "modelfile";
  const isX = prefixOf(inst, def).toUpperCase() === "X";
  const v2 = sym("Value2");
  if (isX && v2 !== undefined) {
    const first = v2.trim().split(/\s+/)[0] ?? "";
    const v = (sym("Value") ?? "").trim();
    const namesPart = v !== "" && v.toLowerCase() === first.toLowerCase();
    if (namesPart || sym("SpiceModel") !== undefined) return "locked";
  }
  return "value";
}

/** The attribute holding the subcircuit name under a rule (SpiceModel for ModelFile parts). */
export function subcktNameKey(inst: SymbolInstance, def: SymbolDef | null | undefined, rule = subcktRule(inst, def)): "SpiceModel" | "Value" {
  if (rule === "modelfile" && attrOf(inst, def, "SpiceModel").trim()) return "SpiceModel";
  if (rule === "locked" && def && getAttr(def.attrs, "Value2") && !getAttr(def.attrs, "Value")) return "SpiceModel";
  return "Value";
}

/** The parameter-list attributes a subcircuit editor shows as tables, by rule. */
export function subcktParamKeys(rule: SubcktRule): string[] {
  return rule === "modelfile" ? ["Value2", "SpiceLine", "SpiceLine2"] : rule === "value" ? ["SpiceLine", "SpiceLine2"] : [];
}

/** State of the subcircuit editor, turned into attribute changes by `subcktChanges`. */
export interface SubcktState {
  rule: SubcktRule;
  name: string;
  modelFile: string;
  value: string;
  value2: string;
  /** Parameter tables by attribute (Value2, SpiceLine, SpiceLine2). */
  tables: Record<string, ParamList>;
}

export function initialSubcktState(inst: SymbolInstance, def: SymbolDef | null | undefined): SubcktState {
  const rule = subcktRule(inst, def);
  const nameKey = subcktNameKey(inst, def, rule);
  const tables: Record<string, ParamList> = {};
  for (const k of subcktParamKeys(rule)) tables[k] = parseParams(attrOf(inst, def, k));
  return {
    rule,
    name: attrOf(inst, def, nameKey),
    modelFile: attrOf(inst, def, "ModelFile"),
    value: nameKey === "Value" ? "" : attrOf(inst, def, "Value"),
    value2: rule === "value" ? attrOf(inst, def, "Value2") : "",
    tables,
  };
}

/** Attribute changes for a subcircuit edit (nothing for a locked part). */
export function subcktChanges(inst: SymbolInstance, def: SymbolDef | null | undefined, s: SubcktState): Record<string, string | null> {
  if (s.rule === "locked") return {};
  const ch: Record<string, string | null> = {};
  const nameKey = subcktNameKey(inst, def, s.rule);
  ch[nameKey] = s.name.trim();
  if (s.rule === "modelfile") {
    ch.ModelFile = s.modelFile.trim();
    if (nameKey !== "Value") ch.Value = s.value.trim();
  } else {
    ch.Value2 = s.value2.trim();
  }
  for (const [k, list] of Object.entries(s.tables)) ch[k] = formatParams({ params: list.params.filter(([n]) => n.trim()), extra: list.extra });
  return ch;
}

// ---------------------------------------------------------------- Properties panel rows

/** One attribute row of the Properties panel. */
export interface AttrRow {
  key: string;
  /** Set on the instance (else ""). */
  own: string;
  /** The symbol's value (shown greyed), if it defines one. */
  dflt: string | undefined;
  /** What the netlister uses: own, else the default. */
  effective: string;
  /** Window id when the attribute can be shown on the schematic. */
  windowId: number | undefined;
  /** Not editable on the schematic (locked subcircuits). */
  readOnly: boolean;
}

const ROW_ORDER = ["Value", "Value2", "SpiceModel", "SpiceLine", "SpiceLine2", "ModelFile", "Prefix"];
const HIDDEN_ROWS = new Set(["instname", "description", "type"]);

/** The attribute rows for one instance: well-known ones first, then the rest, as the symbol and instance define them. */
export function attrRows(inst: SymbolInstance, def: SymbolDef | null | undefined): AttrRow[] {
  const keys: string[] = [];
  const add = (k: string) => {
    if (!HIDDEN_ROWS.has(k.toLowerCase()) && !keys.some((x) => x.toLowerCase() === k.toLowerCase())) keys.push(k);
  };
  add("Value");
  for (const [k] of def?.attrs ?? []) add(k);
  for (const [k] of inst.attrs) add(k);
  keys.sort((a, b) => {
    const ia = ROW_ORDER.indexOf(a);
    const ib = ROW_ORDER.indexOf(b);
    return (ia < 0 ? 99 : ia) - (ib < 0 ? 99 : ib);
  });
  const locked = prefixOf(inst, def).toUpperCase() === "X" && subcktRule(inst, def) === "locked";
  return keys.map((key) => {
    const own = getAttr(inst.attrs, key) ?? "";
    const dflt = def ? getAttr(def.attrs, key) : undefined;
    return {
      key,
      own,
      dflt,
      effective: getAttr(inst.attrs, key) ?? dflt ?? "",
      windowId: windowIdOf(key),
      readOnly: locked && ["value", "value2", "spicemodel"].includes(key.toLowerCase()),
    };
  });
}

/** The shared value of an attribute over several instances, or null when they differ ("—"). */
export function mergedAttr(items: { inst: SymbolInstance; def: SymbolDef | null | undefined }[], key: string): string | null {
  let v: string | undefined;
  for (const { inst, def } of items) {
    const x = attrOf(inst, def, key);
    if (v === undefined) v = x;
    else if (v !== x) return null;
  }
  return v ?? "";
}

/** Set (or with null, reset to the symbol default) one attribute on several instances at once: one new schematic, one undo step. */
export function setAttrOnMany(sch: Schematic, ids: string[], defOf: (name: string) => SymbolDef | null | undefined, key: string, value: string | null): Schematic {
  const set = new Set(ids);
  return {
    ...sch,
    symbols: sch.symbols.map((s) => (set.has(s.id) ? { ...s, attrs: withAttrs(s, defOf(s.name), { [key]: value === "" ? null : value }) } : s)),
  };
}

/** Whether a new instance name would clash with another part's (case-insensitive). */
export function nameClash(sch: Schematic, id: string, name: string): boolean {
  const n = name.trim().toLowerCase();
  return !!n && sch.symbols.some((s) => s.id !== id && (getAttr(s.attrs, "InstName") ?? "").toLowerCase() === n);
}

/** Whether an attribute's window is shown. */
export function isVisible(inst: SymbolInstance, def: SymbolDef | null | undefined, id: number): boolean {
  const w = effectiveWindows(inst, def).find((x) => x.id === id);
  return !!w && windowVisible(w);
}

/** Local position for a newly shown window: below the lowest visible one. */
export function newWindowPos(wins: AttrWindow[]): { x: number; y: number; just: string } {
  const vis = wins.filter(windowVisible);
  if (!vis.length) return { x: 36, y: 0, just: "Left" };
  const low = vis.reduce((a, b) => (b.y > a.y ? b : a));
  const vertical = low.just.toUpperCase().startsWith("V");
  return vertical ? { x: low.x + 28, y: low.y, just: low.just } : { x: low.x, y: low.y + 28, just: low.just };
}

/** Show or hide attribute window `id` (a hidden window is written with size 0). */
export function withVisibility(inst: SymbolInstance, def: SymbolDef | null | undefined, windows: AttrWindow[], id: number, visible: boolean): AttrWindow[] {
  const cur = effectiveWindows({ ...inst, windows }, def).find((w) => w.id === id);
  if (!!cur && windowVisible(cur) === visible) return windows;
  const symWin = def?.windows.find((w) => w.id === id);
  let out = windows.filter((w) => w.id !== id);
  if (visible) {
    if (!symWin || !windowVisible(symWin)) {
      const pos = newWindowPos(effectiveWindows({ ...inst, windows: out }, def));
      out = [...out, { id, x: pos.x, y: pos.y, just: pos.just, size: 2 }];
    }
  } else {
    out = [...out, { id, x: 0, y: 0, just: "Left", size: 0 }];
  }
  return out;
}

/** Window id of a named attribute, if it can be shown on the schematic. */
export function windowIdOf(key: string): number | undefined {
  const k = Object.keys(ATTR_IDS).find((n) => n.toLowerCase() === key.toLowerCase());
  if (k) return ATTR_IDS[k];
  const m = /^user([1-5])$/i.exec(key);
  return m ? 161 + Number(m[1]) : undefined;
}

// ---------------------------------------------------------------- numbers

const SPICE_SCALES: [number, string][] = [
  [1e12, "T"],
  [1e9, "G"],
  [1e6, "Meg"],
  [1e3, "k"],
  [1, ""],
  [1e-3, "m"],
  [1e-6, "µ"],
  [1e-9, "n"],
  [1e-12, "p"],
  [1e-15, "f"],
];

/**
 * A number in SPICE engineering notation (`4.7k`, `10Meg`, `100n`, `2.2µ`):
 * `M` would be milli in SPICE, so mega is written `Meg`.
 */
export function formatSpiceNumber(v: number, digits = 4): string {
  if (!Number.isFinite(v)) return String(v);
  if (v === 0) return "0";
  const a = Math.abs(v);
  let [scale, suffix] = SPICE_SCALES[SPICE_SCALES.length - 1];
  for (const [s, p] of SPICE_SCALES) {
    if (a >= s * 0.99999999) {
      scale = s;
      suffix = p;
      break;
    }
  }
  let s = (v / scale).toPrecision(digits);
  if (s.includes("e")) s = String(Number(s));
  if (s.includes(".")) s = s.replace(/0+$/, "").replace(/\.$/, "");
  return s + suffix;
}

const E24 = [1.0, 1.1, 1.2, 1.3, 1.5, 1.6, 1.8, 2.0, 2.2, 2.4, 2.7, 3.0, 3.3, 3.6, 3.9, 4.3, 4.7, 5.1, 5.6, 6.2, 6.8, 7.5, 8.2, 9.1];
const E12 = E24.filter((_, i) => i % 2 === 0);
const E96 = Array.from({ length: 96 }, (_, i) => {
  const v = Math.round(Math.pow(10, i / 96) * 100) / 100;
  return v;
});

export type ESeries = "E12" | "E24" | "E96";
const SERIES: Record<ESeries, number[]> = { E12, E24, E96 };

/** The standard values of a series nearest to `v` (below and above), and the closest one. */
export function nearestStandard(v: number, series: ESeries): { below: number; above: number; nearest: number } | null {
  if (!(v > 0) || !Number.isFinite(v)) return null;
  const dec = Math.floor(Math.log10(v));
  const base = Math.pow(10, dec);
  const m = v / base;
  const list = SERIES[series];
  let below = list[0] * base;
  let above = 10 * base;
  for (const x of list) {
    const s = x * base;
    if (s <= v * (1 + 1e-9)) below = s;
    if (s >= v * (1 - 1e-9)) {
      above = s;
      break;
    }
  }
  if (m < list[0]) below = list[list.length - 1] * base / 10;
  const round = (x: number) => Number(x.toPrecision(3));
  below = round(below);
  above = round(above);
  const nearest = Math.abs(Math.log(v / below)) <= Math.abs(Math.log(above / v)) ? below : above;
  return { below, above, nearest };
}
