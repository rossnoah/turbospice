/**
 * Mapping between the Rust engine's documents (`model/rs.ts`, serialized by
 * `tspice-schematic`) and the UI's editing model (`model/schematic.ts`).
 *
 * Round trip: `toRust(fromRust(doc))` reproduces `doc` record for record
 * (same order, same original text), so saving an unchanged schematic writes
 * the original bytes. Records added in the editor have no provenance; they
 * are appended in LTspice's writer order (wires, flags, dataflags, bus taps,
 * symbols, text, graphics).
 */
import type { RsAscItem, RsAsyItem, RsJust, RsOpen, RsPinJust, RsSchematic, RsShape, RsSymbol, RsWindow } from "./rs";
import {
  newId,
  ORIENTS,
  type Attr,
  type AttrWindow,
  type Flag,
  type IoPinKind,
  type Orient,
  type Schematic,
  type Shape,
  type ShapeType,
  type SymbolDef,
  type SymbolPin,
  type SymbolText,
  type TextItem,
} from "./schematic";

const JUSTS = ["Left", "Right", "Center", "Top", "Bottom", "VLeft", "VRight", "VCenter", "VTop", "VBottom", "Invisible"];

export function openName<T extends string>(v: RsOpen<T>): string {
  return typeof v === "string" ? v : v.Other;
}

/** Justification keyword as kept in the editing model (case as written is lost; Rust parses case-insensitively). */
export function justFromRust(j: RsJust): string {
  return openName(j);
}

export function justToRust(j: string): RsJust {
  const k = JUSTS.find((n) => n.toLowerCase() === j.toLowerCase());
  return (k as RsJust | undefined) ?? { Other: j };
}

const SHAPE_KIND: Record<RsShape["kind"], ShapeType> = { Line: "LINE", Rectangle: "RECTANGLE", Circle: "CIRCLE", Arc: "ARC" };
const SHAPE_KIND_RS: Record<ShapeType, RsShape["kind"]> = { LINE: "Line", RECTANGLE: "Rectangle", CIRCLE: "Circle", ARC: "Arc" };

export function shapeFromRust(s: RsShape, ord?: number): Shape {
  const pts = [s.p1.x, s.p1.y, s.p2.x, s.p2.y];
  if (s.arc) pts.push(s.arc[0].x, s.arc[0].y, s.arc[1].x, s.arc[1].y);
  const out: Shape = { id: newId("g"), type: SHAPE_KIND[s.kind], width: s.width, pts };
  if (s.style !== undefined && s.style !== null) out.style = s.style;
  if (ord !== undefined) {
    out.ord = ord;
    out.raw = s.raw ?? null;
  }
  return out;
}

function shapeToRust(s: Shape): RsShape {
  const p = s.pts;
  const out: RsShape = { kind: SHAPE_KIND_RS[s.type], width: s.width, p1: { x: p[0], y: p[1] }, p2: { x: p[2], y: p[3] } };
  if (s.type === "ARC" && p.length >= 8) out.arc = [{ x: p[4], y: p[5] }, { x: p[6], y: p[7] }];
  if (s.style !== undefined) out.style = s.style;
  if (s.raw) out.raw = s.raw;
  return out;
}

function windowFromRust(w: RsWindow): AttrWindow {
  const out: AttrWindow = { id: w.id, x: w.pos.x, y: w.pos.y, just: justFromRust(w.just), size: w.size ?? 2 };
  if (w.size === null) out.sizeOmitted = true;
  if (w.raw) out.raw = w.raw;
  return out;
}

function windowToRust(w: AttrWindow): RsWindow {
  const out: RsWindow = { id: w.id, pos: { x: w.x, y: w.y }, just: justToRust(w.just), size: w.sizeOmitted && w.size === 2 ? null : w.size };
  if (w.raw) out.raw = w.raw;
  return out;
}

function textBody(kind: TextItem["kind"], plain: boolean | undefined, text: string): string {
  const prefix = plain ? "" : kind === "directive" ? "!" : ";";
  return prefix + text.replace(/\r?\n/g, "\\n");
}

/** Rust schematic document → editing model. */
export function fromRust(doc: RsSchematic): Schematic {
  const sch: Schematic = {
    version: doc.version?.value ?? "4",
    sheet: doc.sheet ? { n: doc.sheet.number, w: doc.sheet.width, h: doc.sheet.height } : { n: 1, w: 880, h: 680 },
    wires: [],
    flags: [],
    dataflags: [],
    bustaps: [],
    symbols: [],
    texts: [],
    shapes: [],
    file: {
      versionRaw: doc.version?.raw ?? null,
      sheetRaw: doc.sheet?.raw ?? null,
      hasVersion: doc.version !== null,
      hasSheet: doc.sheet !== null,
      trailing: doc.trailing ?? null,
      source: doc.source,
      unknown: [],
      diagnostics: (doc.diagnostics ?? []).map((d) => `line ${d.line}: ${d.message}`),
    },
  };
  doc.items.forEach((it, ord) => {
    const raw = it.raw ?? null;
    switch (it.type) {
      case "wire":
        sch.wires.push({ id: newId("w"), x1: it.a.x, y1: it.a.y, x2: it.b.x, y2: it.b.y, ord, raw });
        break;
      case "bustap":
        sch.bustaps.push({ id: newId("b"), x1: it.a.x, y1: it.a.y, x2: it.b.x, y2: it.b.y, ord, raw });
        break;
      case "flag": {
        const f: Schematic["flags"][number] = { id: newId("f"), x: it.pos.x, y: it.pos.y, name: it.name, ord, raw };
        if (it.iopin) {
          f.iopin = openName(it.iopin.polarity) as IoPinKind;
          f.iopinRaw = it.iopin.raw ?? null;
        }
        sch.flags.push(f);
        break;
      }
      case "dataflag":
        sch.dataflags.push({ id: newId("d"), x: it.pos.x, y: it.pos.y, expr: it.expr, ord, raw });
        break;
      case "symbol": {
        const orient: Orient = ORIENTS.includes(it.orientation) ? it.orientation : "R0";
        sch.symbols.push({
          id: newId("s"),
          name: it.name,
          x: it.pos.x,
          y: it.pos.y,
          orient,
          windows: it.windows.map(windowFromRust),
          attrs: it.attrs.map((a) => (a.raw ? [a.key, a.value, a.raw] : [a.key, a.value])),
          ord,
          raw,
        });
        break;
      }
      case "text": {
        const c = it.text.charAt(0);
        const plain = c !== "!" && c !== ";";
        const t: TextItem = {
          id: newId("t"),
          x: it.pos.x,
          y: it.pos.y,
          just: justFromRust(it.just),
          size: it.size,
          kind: c === "!" ? "directive" : "comment",
          text: (plain ? it.text : it.text.slice(1)).replace(/\\n/g, "\n"),
          ord,
          raw,
        };
        if (plain) t.plain = true;
        sch.texts.push(t);
        break;
      }
      case "shape":
        sch.shapes.push(shapeFromRust(it, ord));
        break;
      case "unknown":
        sch.file!.unknown.push({ ord, line: it.line, raw });
        break;
    }
  });
  return sch;
}

const RANK: Record<RsAscItem["type"], number> = { wire: 0, flag: 1, dataflag: 2, bustap: 3, symbol: 4, text: 5, shape: 6, unknown: 7 };

export interface ToRustResult {
  doc: RsSchematic;
  /** Editing-model id of each item in `doc.items` (`null` for unknown lines). */
  ids: (string | null)[];
}

/** Editing model → Rust schematic document (see the module comment for ordering). */
export function toRust(s: Schematic): ToRustResult {
  const entries: { ord: number; rank: number; seq: number; item: RsAscItem; id: string | null }[] = [];
  let seq = 0;
  const add = (ord: number | undefined, item: RsAscItem, id: string | null) => {
    entries.push({ ord: ord ?? Infinity, rank: RANK[item.type], seq: seq++, item, id });
  };
  const raw = (r: string | null | undefined) => (r ? { raw: r } : {});
  for (const w of s.wires) add(w.ord, { type: "wire", a: { x: w.x1, y: w.y1 }, b: { x: w.x2, y: w.y2 }, ...raw(w.raw) }, w.id);
  for (const f of s.flags) {
    const iopin = f.iopin ? { polarity: (["In", "Out", "BiDir"].includes(f.iopin) ? f.iopin : { Other: f.iopin }) as RsOpen<"In" | "Out" | "BiDir">, ...raw(f.iopinRaw) } : null;
    add(f.ord, { type: "flag", pos: { x: f.x, y: f.y }, name: f.name, ...(iopin ? { iopin } : {}), ...raw(f.raw) }, f.id);
  }
  for (const d of s.dataflags) add(d.ord, { type: "dataflag", pos: { x: d.x, y: d.y }, expr: d.expr, ...raw(d.raw) }, d.id);
  for (const b of s.bustaps) add(b.ord, { type: "bustap", a: { x: b.x1, y: b.y1 }, b: { x: b.x2, y: b.y2 }, ...raw(b.raw) }, b.id);
  for (const sym of s.symbols) {
    add(
      sym.ord,
      {
        type: "symbol",
        name: sym.name,
        pos: { x: sym.x, y: sym.y },
        orientation: sym.orient,
        windows: sym.windows.map(windowToRust),
        attrs: sym.attrs.map(([key, value, r]) => ({ key, value, ...raw(r) })),
        ...raw(sym.raw),
      },
      sym.id,
    );
  }
  for (const t of s.texts) {
    add(t.ord, { type: "text", pos: { x: t.x, y: t.y }, just: justToRust(t.just), size: t.size, text: textBody(t.kind, t.plain, t.text), ...raw(t.raw) }, t.id);
  }
  for (const sh of s.shapes) add(sh.ord, { type: "shape", ...shapeToRust(sh) }, sh.id);
  for (const u of s.file?.unknown ?? []) add(u.ord, { type: "unknown", line: u.line, ...raw(u.raw) }, null);
  entries.sort((a, b) => a.ord - b.ord || (a.ord === Infinity ? a.rank - b.rank : 0) || a.seq - b.seq);
  const f = s.file;
  const doc: RsSchematic = {
    version: !f || f.hasVersion ? { value: s.version, ...raw(f?.versionRaw) } : null,
    sheet: !f || f.hasSheet ? { number: s.sheet.n, width: s.sheet.w, height: s.sheet.h, ...raw(f?.sheetRaw) } : null,
    items: entries.map((e) => e.item),
  };
  if (f?.trailing) doc.trailing = f.trailing;
  if (f?.source) doc.source = f.source as RsSchematic["source"];
  return { doc, ids: entries.map((e) => e.id) };
}

// ---------------------------------------------------------------- symbols

const PIN_JUST: Record<string, string> = {
  None: "NONE",
  Left: "LEFT",
  Right: "RIGHT",
  Top: "TOP",
  Bottom: "BOTTOM",
  VLeft: "VLEFT",
  VRight: "VRIGHT",
  VTop: "VTOP",
  VBottom: "VBOTTOM",
};

function pinJust(j: RsPinJust): string {
  return typeof j === "string" ? (PIN_JUST[j] ?? j.toUpperCase()) : j.Other;
}

/** Rust `.asy` document → the symbol definition the renderer uses. */
export function symbolFromRust(sym: RsSymbol, name: string, source?: string): SymbolDef {
  const shapes: Shape[] = [];
  const texts: SymbolText[] = [];
  const windows: AttrWindow[] = [];
  const attrs: [string, string][] = [];
  const pins: SymbolPin[] = [];
  const it: RsAsyItem[] = sym.items;
  for (const i of it) {
    switch (i.type) {
      case "shape":
        shapes.push(shapeFromRust(i));
        break;
      case "text":
        texts.push({ x: i.pos.x, y: i.pos.y, just: justFromRust(i.just), size: i.size, text: i.text.replace(/\\n/g, "\n") });
        break;
      case "window":
        windows.push(windowFromRust({ ...i, raw: null }));
        break;
      case "attr": {
        // Symbol attributes: the last definition of a key wins.
        const k = attrs.findIndex(([a]) => a.toLowerCase() === i.key.toLowerCase());
        if (k >= 0) attrs[k] = [i.key, i.value];
        else attrs.push([i.key, i.value]);
        break;
      }
      case "pin": {
        const get = (key: string) => [...i.attrs].reverse().find((a) => a.key.toLowerCase() === key.toLowerCase())?.value;
        const order = Number.parseInt(get("SpiceOrder") ?? "", 10);
        pins.push({ x: i.pos.x, y: i.pos.y, just: pinJust(i.just), offset: i.offset, name: get("PinName") ?? "", order: Number.isFinite(order) ? order : pins.length + 1 });
        break;
      }
      case "unknown":
        break;
    }
  }
  const t = sym.symbol_type ? openName(sym.symbol_type.value).toUpperCase() : "CELL";
  return { name, type: t === "BLOCK" ? "BLOCK" : "CELL", shapes, texts, windows, attrs, pins, source };
}

// ---------------------------------------------------------------- symbol documents (symbol editor)
//
// An `.asy` open in the symbol editor uses the schematic editing model so the
// schematic canvas machinery can edit it: graphics are `shapes`, TEXT records
// are plain `texts`, WINDOW records are `texts` with `window` set, PINs are
// `flags` with `pin` set (name = PinName), and SymbolType/SYMATTR live in
// `Schematic.symbol`. `symbolToRust(symbolDocFromRust(doc))` reproduces `doc`
// record for record; new records follow LTspice's writer order (graphics,
// TEXT, WINDOW, SYMATTR, PIN).

const PIN_JUST_RS: Record<string, RsPinJust> = {
  NONE: "None",
  LEFT: "Left",
  RIGHT: "Right",
  TOP: "Top",
  BOTTOM: "Bottom",
  VLEFT: "VLeft",
  VRIGHT: "VRight",
  VTOP: "VTop",
  VBOTTOM: "VBottom",
};

function pinJustToRust(j: string): RsPinJust {
  return PIN_JUST_RS[j.toUpperCase()] ?? { Other: j };
}

/** Symbol type keyword (`CELL`/`BLOCK`/as written) → Rust. */
function symbolTypeToRust(t: string): RsOpen<"Cell" | "Block"> {
  const u = t.toUpperCase();
  return u === "CELL" ? "Cell" : u === "BLOCK" ? "Block" : { Other: t };
}

/** Rust `.asy` document → symbol-editor document (see above). */
export function symbolDocFromRust(sym: RsSymbol): Schematic {
  const st = sym.symbol_type ? openName(sym.symbol_type.value) : "Cell";
  const sch: Schematic = {
    version: sym.version?.value ?? "4",
    sheet: { n: 1, w: 880, h: 680 },
    wires: [],
    flags: [],
    dataflags: [],
    bustaps: [],
    symbols: [],
    texts: [],
    shapes: [],
    file: {
      versionRaw: sym.version?.raw ?? null,
      hasVersion: sym.version !== null,
      hasSheet: false,
      trailing: sym.trailing ?? null,
      source: sym.source,
      unknown: [],
      diagnostics: (sym.diagnostics ?? []).map((d) => `line ${d.line}: ${d.message}`),
    },
    symbol: {
      type: st === "Cell" || st === "Block" ? st.toUpperCase() : st,
      typeRaw: sym.symbol_type?.raw ?? null,
      hasType: sym.symbol_type !== null,
      attrs: [],
    },
  };
  sym.items.forEach((it, ord) => {
    const raw = it.raw ?? null;
    switch (it.type) {
      case "shape":
        sch.shapes.push(shapeFromRust(it, ord));
        break;
      case "text":
        sch.texts.push({
          id: newId("t"),
          x: it.pos.x,
          y: it.pos.y,
          just: justFromRust(it.just),
          size: it.size,
          kind: "comment",
          plain: true,
          text: it.text.replace(/\\n/g, "\n"),
          ord,
          raw,
        });
        break;
      case "window": {
        const t: TextItem = { id: newId("t"), x: it.pos.x, y: it.pos.y, just: justFromRust(it.just), size: it.size ?? 2, kind: "comment", text: "", window: it.id, ord, raw };
        if (it.size === null) t.sizeOmitted = true;
        sch.texts.push(t);
        break;
      }
      case "attr":
        sch.symbol!.attrs.push({ key: it.key, value: it.value, ord, raw });
        break;
      case "pin": {
        const attrs: Attr[] = it.attrs.map((a) => (a.raw ? [a.key, a.value, a.raw] : [a.key, a.value]));
        const get = (key: string) => it.attrs.findLast((a) => a.key.toLowerCase() === key.toLowerCase())?.value;
        const order = Number.parseInt(get("SpiceOrder") ?? "", 10);
        sch.flags.push({
          id: newId("p"),
          x: it.pos.x,
          y: it.pos.y,
          name: get("PinName") ?? "",
          pin: { just: pinJust(it.just), offset: it.offset, order: Number.isFinite(order) ? order : sch.flags.length + 1, attrs },
          ord,
          raw,
        });
        break;
      }
      case "unknown":
        sch.file!.unknown.push({ ord, line: it.line, raw });
        break;
    }
  });
  return sch;
}

const ASY_RANK: Record<RsAsyItem["type"], number> = { shape: 0, text: 1, window: 2, attr: 3, pin: 4, unknown: 5 };

/** PINATTR records of a pin, with PinName/SpiceOrder updated from the editing model. */
function pinAttrsToRust(f: Flag): { key: string; value: string; raw?: string | null }[] {
  const out: { key: string; value: string; raw?: string | null }[] = (f.pin?.attrs ?? []).map(([key, value, r]) => (r ? { key, value, raw: r } : { key, value }));
  const set = (key: string, value: string) => {
    const k = key.toLowerCase();
    const i = out.findLastIndex((a) => a.key.toLowerCase() === k);
    if (i >= 0) out[i] = { ...out[i], value };
    else out.push({ key, value });
  };
  set("PinName", f.name);
  set("SpiceOrder", String(f.pin?.order ?? 0));
  return out;
}

/** Symbol-editor document → Rust `.asy` document (new files are CRLF, like LTspice writes them). */
export function symbolToRust(s: Schematic): RsSymbol {
  const entries: { ord: number; rank: number; seq: number; item: RsAsyItem }[] = [];
  let seq = 0;
  const add = (ord: number | undefined, item: RsAsyItem) => entries.push({ ord: ord ?? Infinity, rank: ASY_RANK[item.type], seq: seq++, item });
  const raw = (r: string | null | undefined) => (r ? { raw: r } : {});
  for (const sh of s.shapes) add(sh.ord, { type: "shape", ...shapeToRust(sh) });
  for (const t of s.texts) {
    if (t.window !== undefined) {
      add(t.ord, { type: "window", id: t.window, pos: { x: t.x, y: t.y }, just: justToRust(t.just), size: t.sizeOmitted && t.size === 2 ? null : t.size, ...raw(t.raw) });
    } else {
      add(t.ord, { type: "text", pos: { x: t.x, y: t.y }, just: justToRust(t.just), size: t.size, text: t.text.replace(/\r?\n/g, "\\n"), ...raw(t.raw) });
    }
  }
  for (const a of s.symbol?.attrs ?? []) add(a.ord, { type: "attr", key: a.key, value: a.value, ...raw(a.raw) });
  for (const f of s.flags) {
    add(f.ord, { type: "pin", pos: { x: f.x, y: f.y }, just: pinJustToRust(f.pin?.just ?? "LEFT"), offset: f.pin?.offset ?? 8, attrs: pinAttrsToRust(f), ...raw(f.raw) });
  }
  for (const u of s.file?.unknown ?? []) add(u.ord, { type: "unknown", line: u.line, ...raw(u.raw) });
  entries.sort((a, b) => a.ord - b.ord || (a.ord === Infinity ? a.rank - b.rank : 0) || a.seq - b.seq);
  const f = s.file;
  const info = s.symbol;
  const doc: RsSymbol = {
    version: !f || f.hasVersion ? { value: s.version, ...raw(f?.versionRaw) } : null,
    symbol_type: !info || info.hasType ? { value: symbolTypeToRust(info?.type ?? "CELL"), ...raw(info?.typeRaw) } : null,
    items: entries.map((e) => e.item),
    source: (f?.source as RsSymbol["source"]) ?? { encoding: "ascii", newline: "crlf", final_newline: true },
  };
  if (f?.trailing) doc.trailing = f.trailing;
  return doc;
}

/** A new, empty symbol-editor document. */
export function emptySymbolDoc(type: "CELL" | "BLOCK" = "CELL"): Schematic {
  const s = symbolDocFromRust({ version: { value: "4" }, symbol_type: { value: type === "BLOCK" ? "Block" : "Cell" }, items: [] });
  delete s.file;
  return s;
}
