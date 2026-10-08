/**
 * Copy, Cut and Paste between schematics (P0-06). Duplicate/Copy keeps the
 * picked items as an `.asc` fragment in an app-wide clipboard (so a copy in
 * sheet A pastes into sheet B, as LTspice allows between its windows) and
 * writes the same text to the OS clipboard. Paste parses the fragment back,
 * gives every item a fresh id and the parts fresh names in the target.
 *
 * The text form uses the `.asc` record syntax (re/docs/formats/asc.md §3).
 * Pure apart from the OS clipboard calls.
 */
import {
  newId,
  type AttrWindow,
  type Flag,
  type IoPinKind,
  type Orient,
  ORIENTS,
  type Point,
  type Schematic,
  type ShapeType,
  type SymbolInstance,
  type TextItem,
} from "../model/schematic";
import { Store } from "../util/store";
import { cloneSchematic, freshCopy, renumberInstances, type Selection } from "./ops";

export type Fragment = Pick<Schematic, "wires" | "flags" | "dataflags" | "bustaps" | "symbols" | "texts" | "shapes">;

export const emptyFragment = (): Fragment => ({ wires: [], flags: [], dataflags: [], bustaps: [], symbols: [], texts: [], shapes: [] });

export function fragmentSize(f: Fragment): number {
  return f.wires.length + f.flags.length + f.dataflags.length + f.bustaps.length + f.symbols.length + f.texts.length + f.shapes.length;
}

/** The picked items as a fragment (provenance dropped; wires picked by one end are left out). */
export function copySelection(s: Schematic, sel: Selection): Fragment {
  const pick = <T extends { id: string }>(l: T[], prefix: string) => l.filter((x) => sel.ids.has(x.id)).map((x) => ({ ...freshCopy(x, prefix), id: x.id }));
  return {
    wires: pick(s.wires, "w"),
    flags: pick(s.flags, "f"),
    dataflags: pick(s.dataflags, "d"),
    bustaps: pick(s.bustaps, "b"),
    symbols: pick(s.symbols, "s"),
    texts: pick(s.texts, "t"),
    shapes: pick(s.shapes, "g"),
  };
}

// ---------------------------------------------------------------- text form

const quoteAttr = (v: string) => (v === "" ? '""' : v);

/** The fragment as `.asc` records. */
export function fragmentToAsc(f: Fragment): string {
  const out: string[] = [];
  for (const w of f.wires) out.push(`WIRE ${w.x1} ${w.y1} ${w.x2} ${w.y2}`);
  for (const fl of f.flags) {
    out.push(`FLAG ${fl.x} ${fl.y} ${fl.name}`);
    if (fl.iopin) out.push(`IOPIN ${fl.x} ${fl.y} ${fl.iopin}`);
  }
  for (const d of f.dataflags) out.push(`DATAFLAG ${d.x} ${d.y} "${d.expr}"`);
  for (const b of f.bustaps) out.push(`BUSTAP ${b.x1} ${b.y1} ${b.x2} ${b.y2}`);
  for (const s of f.symbols) {
    out.push(`SYMBOL ${s.name.replace(/[\\/]+/g, "\\\\")} ${s.x} ${s.y} ${s.orient}`);
    for (const w of s.windows) out.push(`WINDOW ${w.id} ${w.x} ${w.y} ${w.just}${w.sizeOmitted ? "" : ` ${w.size}`}`);
    for (const [k, v] of s.attrs) out.push(`SYMATTR ${k} ${quoteAttr(v)}`);
  }
  for (const t of f.texts) out.push(`TEXT ${t.x} ${t.y} ${t.just} ${t.size} ${t.kind === "directive" ? "!" : ";"}${t.text.replace(/\n/g, "\\n")}`);
  for (const sh of f.shapes) out.push(`${sh.type} ${sh.width} ${sh.pts.join(" ")}${sh.style !== undefined ? ` ${sh.style}` : ""}`);
  return out.join("\n") + "\n";
}

const SHAPES: ShapeType[] = ["LINE", "RECTANGLE", "CIRCLE", "ARC"];

/** Parse `.asc` records (a fragment or a whole file); null when nothing usable is found. */
export function ascToFragment(text: string): Fragment | null {
  const f = emptyFragment();
  let sym: SymbolInstance | null = null;
  const int = (s: string | undefined) => (s !== undefined && /^-?\d+$/.test(s) ? Number(s) : NaN);
  for (const rawLine of text.split(/\r?\n/)) {
    const line = rawLine.replace(/\s+$/, "");
    if (!line) continue;
    const parts = line.split(/\s+/);
    const rec = parts[0].toUpperCase();
    if (rec !== "WINDOW" && rec !== "SYMATTR") sym = null;
    switch (rec) {
      case "WIRE":
      case "BUSTAP": {
        const [x1, y1, x2, y2] = parts.slice(1, 5).map(int);
        if ([x1, y1, x2, y2].some(Number.isNaN)) continue;
        if (rec === "WIRE") f.wires.push({ id: newId("w"), x1, y1, x2, y2 });
        else f.bustaps.push({ id: newId("b"), x1, y1, x2, y2 });
        break;
      }
      case "FLAG": {
        const [x, y] = parts.slice(1, 3).map(int);
        const name = parts.slice(3).join(" ");
        if (Number.isNaN(x) || Number.isNaN(y) || !name) continue;
        f.flags.push({ id: newId("f"), x, y, name });
        break;
      }
      case "IOPIN": {
        const [x, y] = parts.slice(1, 3).map(int);
        const kind = parts[3] as IoPinKind;
        const fl = [...f.flags].reverse().find((q: Flag) => q.x === x && q.y === y);
        if (fl && (kind === "In" || kind === "Out" || kind === "BiDir")) fl.iopin = kind;
        break;
      }
      case "DATAFLAG": {
        const [x, y] = parts.slice(1, 3).map(int);
        if (Number.isNaN(x) || Number.isNaN(y)) continue;
        const m = /"(.*)"/.exec(line);
        f.dataflags.push({ id: newId("d"), x, y, expr: m ? m[1] : "" });
        break;
      }
      case "SYMBOL": {
        const [x, y] = parts.slice(2, 4).map(int);
        const orient = (parts[4] ?? "R0") as Orient;
        if (!parts[1] || Number.isNaN(x) || Number.isNaN(y) || !ORIENTS.includes(orient)) continue;
        sym = { id: newId("s"), name: parts[1].replace(/\\\\/g, "\\"), x, y, orient, windows: [], attrs: [] };
        f.symbols.push(sym);
        break;
      }
      case "WINDOW": {
        if (!sym) continue;
        const [id, x, y] = parts.slice(1, 4).map(int);
        if ([id, x, y].some(Number.isNaN) || !parts[4]) continue;
        const size = int(parts[5]);
        const w: AttrWindow = { id, x, y, just: parts[4], size: Number.isNaN(size) ? 2 : size };
        if (Number.isNaN(size)) w.sizeOmitted = true;
        sym.windows.push(w);
        break;
      }
      case "SYMATTR": {
        if (!sym) continue;
        const m = /^\S+\s+(\S+)\s?(.*)$/.exec(line);
        if (!m) continue;
        sym.attrs.push([m[1], m[2] === '""' ? "" : m[2]]);
        break;
      }
      case "TEXT": {
        const m = /^TEXT\s+(-?\d+)\s+(-?\d+)\s+(\S+)\s+(-?\d+)\s(.*)$/i.exec(line);
        if (!m) continue;
        const body = m[5];
        const kind: TextItem["kind"] = body.startsWith("!") ? "directive" : "comment";
        const t: TextItem = { id: newId("t"), x: Number(m[1]), y: Number(m[2]), just: m[3], size: Number(m[4]), kind, text: body.replace(/^[!;]/, "").replace(/\\n/g, "\n") };
        if (!/^[!;]/.test(body)) t.plain = true;
        f.texts.push(t);
        break;
      }
      default: {
        if (!SHAPES.includes(rec as ShapeType)) continue;
        const nums = parts.slice(2).map(int);
        const need = rec === "ARC" ? 8 : 4;
        if (nums.length < need || nums.slice(0, need).some(Number.isNaN)) continue;
        const style = nums.length > need && !Number.isNaN(nums[need]) ? nums[need] : undefined;
        f.shapes.push({ id: newId("g"), type: rec as ShapeType, width: parts[1], pts: nums.slice(0, need), ...(style !== undefined ? { style } : {}) });
      }
    }
  }
  return fragmentSize(f) ? f : null;
}

// ---------------------------------------------------------------- paste

/** Centre of a fragment's anchors (snapped by the caller). */
export function fragmentCenter(f: Fragment): Point {
  const xs: number[] = [];
  const ys: number[] = [];
  const add = (x: number, y: number) => {
    xs.push(x);
    ys.push(y);
  };
  for (const w of [...f.wires, ...f.bustaps]) add((w.x1 + w.x2) / 2, (w.y1 + w.y2) / 2);
  for (const p of [...f.flags, ...f.dataflags, ...f.symbols, ...f.texts]) add(p.x, p.y);
  for (const s of f.shapes) add((s.pts[0] + s.pts[2]) / 2, (s.pts[1] + s.pts[3]) / 2);
  if (!xs.length) return { x: 0, y: 0 };
  return { x: (Math.min(...xs) + Math.max(...xs)) / 2, y: (Math.min(...ys) + Math.max(...ys)) / 2 };
}

/**
 * `target` with the fragment's items added: fresh ids, and parts renamed to
 * the lowest free names in `target` (R1 → R3 when R1 and R2 are taken).
 * Returns the new items' ids.
 */
export function pasteFragment(target: Schematic, f: Fragment): { sch: Schematic; ids: Set<string> } {
  const out = cloneSchematic(target);
  const ids = new Set<string>();
  const add = <T extends { id: string }>(list: T[], items: T[], prefix: string): T[] => {
    const copies = items.map((x) => freshCopy(x, prefix));
    for (const c of copies) ids.add(c.id);
    list.push(...copies);
    return copies;
  };
  add(out.wires, f.wires, "w");
  add(out.flags, f.flags, "f");
  add(out.dataflags, f.dataflags, "d");
  add(out.bustaps, f.bustaps, "b");
  add(out.texts, f.texts, "t");
  add(out.shapes, f.shapes, "g");
  const syms = add(out.symbols, f.symbols, "s");
  renumberInstances(out, syms);
  return { sch: out, ids };
}

// ---------------------------------------------------------------- the clipboard

export interface ClipEntry {
  fragment: Fragment;
  text: string;
}

/** App-wide schematic clipboard (shared by every open schematic). */
export const schematicClipboard = new Store<ClipEntry | null>(null);

/**
 * App-wide symbol-editor clipboard. Kept apart from the schematic one: in a
 * symbol, flags are pins and texts are attribute windows, so the two kinds of
 * fragment don't mix. App-only (no `.asc` text on the OS clipboard).
 */
export const symbolClipboard = new Store<ClipEntry | null>(null);

/** Put a fragment on the symbol clipboard. */
export function setSymbolClipboard(fragment: Fragment): ClipEntry {
  const entry = { fragment, text: "" };
  symbolClipboard.set(entry);
  return entry;
}

/** Put a fragment on the app clipboard and the OS clipboard (as `.asc` text). */
export function setClipboard(fragment: Fragment): ClipEntry {
  const entry = { fragment, text: fragmentToAsc(fragment) };
  schematicClipboard.set(entry);
  try {
    void navigator.clipboard?.writeText(entry.text).catch(() => undefined);
  } catch {
    /* no OS clipboard (tests, insecure context) */
  }
  return entry;
}

/**
 * What Paste inserts: `osText` (text from a paste event) when it holds `.asc`
 * records we didn't write ourselves, else the app clipboard. The OS clipboard
 * is never read programmatically (WebKit would show a paste prompt).
 */
export function clipboardFragment(osText?: string | null): Fragment | null {
  const own = schematicClipboard.get();
  if (osText && osText !== own?.text) {
    const f = ascToFragment(osText);
    if (f) return f;
  }
  return own?.fragment ?? null;
}
