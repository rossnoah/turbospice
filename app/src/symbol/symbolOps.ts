/**
 * Pure edit helpers for symbol documents (the schematic editing model with
 * `Schematic.symbol` set; see model/interop.ts). The symbol editor reuses the
 * schematic editor's tools, so new pins arrive as plain flags and new
 * attribute windows as plain texts; `normalizeSymbolDoc` turns them into
 * proper pins/windows and keeps the netlist order (SpiceOrder) unique.
 */
import type { Flag, PinInfo, Schematic, SymAttrItem } from "../model/schematic";

/** Properties for the next placed pin(s) (from the pin dialog). */
export interface PendingPin {
  just: string;
  offset: number;
  order: number;
}

/** An attribute window being placed: the text placed with `label` becomes WINDOW `id`. */
export interface PendingWindow {
  id: number;
  label: string;
}

export const DEFAULT_PIN: PendingPin = { just: "LEFT", offset: 8, order: 1 };

/** `want` if that netlist position is free, else the one after the last used. */
function freeOrder(used: Set<number>, want: number): number {
  if (want > 0 && !used.has(want)) return want;
  return Math.max(0, ...used) + 1;
}

/** `name`, or the next variant (`A` → `A1`, `D3` → `D4`) not in `taken` (case-insensitive). */
export function uniquePinName(name: string, taken: Set<string>): string {
  if (!name || !taken.has(name.toLowerCase())) return name;
  const m = /^(.*?)(\d+)$/.exec(name);
  const stem = m ? m[1] : name;
  let n = m ? Number(m[2]) + 1 : 1;
  while (taken.has(`${stem}${n}`.toLowerCase())) n++;
  return `${stem}${n}`;
}

export function maxPinOrder(s: Schematic): number {
  return Math.max(0, ...s.flags.map((f) => f.pin?.order ?? 0));
}

/**
 * Fix up a symbol document after an editor operation:
 * - flags without pin data (just placed) become pins with `pending`'s label
 *   settings, a free netlist position and a name not used by another pin;
 * - pins copied by Duplicate get a free netlist position (and a fresh name);
 * - a newly placed text matching `pendingWindow` becomes that attribute window.
 * Returns `next` itself when nothing needed changing.
 */
export function normalizeSymbolDoc(prev: Schematic, next: Schematic, pending: PendingPin | null, pendingWindow: PendingWindow | null): { sch: Schematic; usedWindow: boolean } {
  if (!next.symbol) return { sch: next, usedWindow: false };
  const prevIds = new Set(prev.flags.map((f) => f.id));
  let changed = false;

  // Old pins keep their positions/names; new ones are fitted around them.
  const used = new Set<number>();
  const names = new Set<string>();
  for (const f of next.flags) {
    if (f.pin && prevIds.has(f.id)) {
      used.add(f.pin.order);
      names.add(f.name.toLowerCase());
    }
  }
  const flags = next.flags.map((f): Flag => {
    if (f.pin && prevIds.has(f.id)) return f;
    const p = pending ?? DEFAULT_PIN;
    const base: PinInfo = f.pin ?? { just: p.just, offset: p.offset, order: p.order };
    const order = freeOrder(used, base.order);
    used.add(order);
    const name = uniquePinName(f.name, names);
    names.add(name.toLowerCase());
    if (f.pin && order === f.pin.order && name === f.name) return f;
    changed = true;
    return { ...f, name, pin: { ...base, order } };
  });

  let usedWindow = false;
  let texts = next.texts;
  if (pendingWindow) {
    const prevTexts = new Set(prev.texts.map((t) => t.id));
    texts = next.texts.map((t) => {
      if (usedWindow || prevTexts.has(t.id) || t.window !== undefined || t.text !== pendingWindow.label) return t;
      usedWindow = true;
      changed = true;
      return { ...t, text: "", window: pendingWindow.id };
    });
  }
  return { sch: changed ? { ...next, flags, texts } : next, usedWindow };
}

/** Change one pin; a netlist position taken by another pin is swapped with it. */
export function updatePin(s: Schematic, id: string, name: string, info: PendingPin): Schematic {
  const cur = s.flags.find((f) => f.id === id);
  if (!cur) return s;
  const oldOrder = cur.pin?.order ?? info.order;
  return {
    ...s,
    flags: s.flags.map((f) => {
      if (f.id === id) return { ...f, name, pin: { ...f.pin, just: info.just, offset: info.offset, order: info.order } };
      if (f.pin && f.pin.order === info.order && info.order !== oldOrder) return { ...f, pin: { ...f.pin, order: oldOrder } };
      return f;
    }),
  };
}

/** Renumber pins in the given order (1, 2, 3...). Pins not listed keep their place after them. */
export function reorderPins(s: Schematic, ids: string[]): Schematic {
  const rank = new Map(ids.map((id, i) => [id, i + 1]));
  let extra = ids.length;
  return {
    ...s,
    flags: s.flags.map((f) => {
      const order = rank.get(f.id) ?? ++extra;
      return f.pin?.order === order ? f : { ...f, pin: { just: "LEFT", offset: 8, ...f.pin, order } };
    }),
  };
}

/**
 * Replace the symbol's attributes. Unchanged records keep their file text and
 * position; empty values remove the attribute; new ones are appended.
 */
export function setSymbolAttrs(s: Schematic, type: string, attrs: { key: string; value: string }[]): Schematic {
  if (!s.symbol) return s;
  const old = s.symbol.attrs;
  const out: SymAttrItem[] = [];
  for (const a of old) {
    const n = attrs.find((x) => x.key.toLowerCase() === a.key.toLowerCase());
    // Unchanged records stay (even empty ones); clearing a value removes the attribute.
    // (A key repeated in the file keeps all its records; the last one wins when read.)
    if (!n || (n.value === "" && a.value !== "")) continue;
    out.push(n.value === a.value ? a : { ...a, value: n.value });
  }
  for (const n of attrs) {
    if (n.value !== "" && !out.some((o) => o.key.toLowerCase() === n.key.toLowerCase())) out.push({ key: n.key, value: n.value });
  }
  const typeChanged = type !== s.symbol.type;
  return { ...s, symbol: { ...s.symbol, type, ...(typeChanged ? { typeRaw: null, hasType: true } : {}), attrs: out } };
}

/** Set (or with an empty value, remove) one attribute. */
export function setSymbolAttr(s: Schematic, key: string, value: string): Schematic {
  if (!s.symbol) return s;
  const k = key.toLowerCase();
  const has = s.symbol.attrs.some((a) => a.key.toLowerCase() === k);
  let attrs: SymAttrItem[];
  if (value === "") attrs = s.symbol.attrs.filter((a) => a.key.toLowerCase() !== k);
  else if (has) attrs = s.symbol.attrs.map((a) => (a.key.toLowerCase() === k && a.value !== value ? { ...a, value } : a));
  else attrs = [...s.symbol.attrs, { key, value }];
  return { ...s, symbol: { ...s.symbol, attrs } };
}
