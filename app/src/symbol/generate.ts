/**
 * Automatic block-symbol generation for hierarchical sheets ("Open This
 * Sheet's Symbol" when the sheet has no symbol yet).
 *
 * The symbol is a rectangle with one pin per port of the sheet (FLAGs that
 * carry an IOPIN): inputs on the left, outputs on the right, bidirectional
 * ports filling whichever side is shorter. Pins sit on the 16-unit grid at
 * the box edge, named after the port (a block's PinName must equal the net
 * name in the sheet), numbered top to bottom, left side first. The sheet name
 * is drawn in the middle; InstName shows above the box. Following the
 * hierarchy rules the symbol is `SymbolType BLOCK` with no attributes.
 */
import { emptySymbolDoc, symbolToRust } from "../model/interop";
import type { RsSymbol } from "../model/rs";
import { GRID, newId, type Flag, type Schematic } from "../model/schematic";

/** Vertical distance between neighbouring pins. */
export const PIN_PITCH = 2 * GRID;

/** Approximate advance of one character, as a fraction of the em height (no DOM needed). */
const ADVANCE = 0.62;
/** Pin label em height (matches the scene's pin labels) and size-2 text em height. */
const PIN_EM = 16.5 * 0.8;
const NAME_EM = 16.5;

export interface SheetPort {
  name: string;
  side: "left" | "right";
}

/** The sheet's ports in pin order (unique by name; top-to-bottom as drawn on the sheet). */
export function sheetPorts(sch: Schematic): SheetPort[] {
  const seen = new Set<string>();
  const ports: Flag[] = [];
  for (const f of [...sch.flags].sort((a, b) => a.y - b.y || a.x - b.x)) {
    if (!f.iopin || !f.name || f.name === "0") continue;
    const k = f.name.toLowerCase();
    if (seen.has(k)) continue;
    seen.add(k);
    ports.push(f);
  }
  const left = ports.filter((p) => p.iopin === "In");
  const right = ports.filter((p) => p.iopin === "Out");
  for (const p of ports) {
    if (p.iopin === "In" || p.iopin === "Out") continue;
    (left.length <= right.length ? left : right).push(p);
  }
  // Each side top to bottom as on the sheet.
  const byPos = (a: Flag, b: Flag) => a.y - b.y || a.x - b.x;
  left.sort(byPos);
  right.sort(byPos);
  return [...left.map((p) => ({ name: p.name, side: "left" as const })), ...right.map((p) => ({ name: p.name, side: "right" as const }))];
}

const snapUp = (v: number, step: number) => Math.ceil(v / step) * step;

/**
 * Update Symbol from Sheet Ports: make a block symbol's pins match the
 * sheet's ports while keeping the user's drawing. Pins whose name is still a
 * port stay exactly where they are (and keep their netlist position); pins
 * without a port are removed; new ports get a pin below the last pin on
 * their side (inputs left, outputs right), the body rectangle growing
 * downwards if they don't fit. Returns `sym` itself when nothing changes.
 */
export function syncSymbolPins(sym: Schematic, sheet: Schematic): Schematic {
  const ports = sheetPorts(sheet);
  const want = new Set(ports.map((p) => p.name.toLowerCase()));
  const kept = sym.flags.filter((f) => !f.pin || want.has(f.name.toLowerCase()));
  const have = new Set(kept.filter((f) => f.pin).map((f) => f.name.toLowerCase()));
  const missing = ports.filter((p) => !have.has(p.name.toLowerCase()));
  if (!missing.length && kept.length === sym.flags.length) return sym;

  const pins = sym.flags.filter((f) => f.pin);
  const rect = sym.shapes.find((s) => s.type === "RECTANGLE");
  const xs = [...pins.map((p) => p.x), ...(rect ? [rect.pts[0], rect.pts[2]] : [])];
  const ys = [...pins.map((p) => p.y), ...(rect ? [rect.pts[1], rect.pts[3]] : [])];
  const minX = xs.length ? Math.min(...xs) : 0;
  const maxX = xs.length ? Math.max(...xs) : 4 * GRID;
  const top = ys.length ? Math.min(...ys) : 0;
  const isLeft = (f: Flag) => f.pin?.just.toUpperCase() === "LEFT" || (f.pin?.just.toUpperCase() !== "RIGHT" && f.x <= (minX + maxX) / 2);
  const lastY = { left: top, right: top };
  for (const f of kept) {
    if (!f.pin) continue;
    const side = isLeft(f) ? "left" : "right";
    lastY[side] = Math.max(lastY[side], f.y);
  }
  let order = Math.max(0, ...kept.map((f) => f.pin?.order ?? 0));
  const added: Flag[] = [];
  for (const p of missing) {
    const y = snapUp(lastY[p.side] + PIN_PITCH, GRID);
    lastY[p.side] = y;
    order += 1;
    added.push({ id: newId("p"), x: p.side === "left" ? minX : maxX, y, name: p.name, pin: { just: p.side === "left" ? "LEFT" : "RIGHT", offset: 8, order } });
  }
  // Renumber the kept pins' netlist positions without gaps, keeping their relative order.
  const all = [...kept, ...added];
  const ordered = all.filter((f) => f.pin).sort((a, b) => a.pin!.order - b.pin!.order);
  const renum = new Map(ordered.map((f, i) => [f.id, i + 1]));
  const flags = all.map((f) => (f.pin && renum.get(f.id) !== f.pin.order ? { ...f, pin: { ...f.pin, order: renum.get(f.id)! } } : f));
  let shapes = sym.shapes;
  const bottom = Math.max(lastY.left, lastY.right) + PIN_PITCH;
  if (rect && added.length && bottom > Math.max(rect.pts[1], rect.pts[3])) {
    shapes = sym.shapes.map((s) => {
      if (s !== rect) return s;
      const pts = [...s.pts];
      if (pts[3] >= pts[1]) pts[3] = bottom;
      else pts[1] = bottom;
      return { ...s, pts };
    });
  }
  return { ...sym, flags, shapes };
}

/** Build the block symbol for sheet `name` from its ports, as an `.asy` document. */
export function generateBlockSymbol(sch: Schematic, name: string): RsSymbol {
  const ports = sheetPorts(sch);
  const left = ports.filter((p) => p.side === "left");
  const right = ports.filter((p) => p.side === "right");
  const rows = Math.max(left.length, right.length, 1);
  const labelW = (list: SheetPort[]) => Math.max(0, ...list.map((p) => p.name.length * ADVANCE * PIN_EM));
  const nameW = name.length * ADVANCE * NAME_EM;
  // Room for both label columns and the name, with a gap on each side; even grid steps keep the centre on grid.
  const w = Math.max(4 * GRID, snapUp(labelW(left) + labelW(right) + nameW + 6 * GRID, 2 * GRID));
  const h = (rows + 1) * PIN_PITCH;

  const doc = emptySymbolDoc("BLOCK");
  doc.shapes.push({ id: newId("g"), type: "RECTANGLE", width: "Normal", pts: [0, 0, w, h] });
  doc.texts.push(
    { id: newId("t"), x: w / 2, y: h / 2, just: "Center", size: 2, kind: "comment", plain: true, text: name },
    { id: newId("t"), x: w / 2, y: -8, just: "Bottom", size: 2, kind: "comment", text: "", window: 0 },
    { id: newId("t"), x: w / 2, y: h + 8, just: "Top", size: 2, kind: "comment", text: "", window: 3 },
  );
  let order = 0;
  const place = (list: SheetPort[], x: number, just: string) => {
    list.forEach((p, i) => {
      order += 1;
      doc.flags.push({ id: newId("p"), x, y: (i + 1) * PIN_PITCH, name: p.name, pin: { just, offset: 8, order } });
    });
  };
  place(left, 0, "LEFT");
  place(right, w, "RIGHT");
  return symbolToRust(doc);
}
