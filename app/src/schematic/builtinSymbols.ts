/**
 * Built-in fallback symbols, drawn from scratch for turbo-spice (not copied
 * from any library). They are used when no library symbol of the same name is
 * found, so the basic parts can be placed with no library configured.
 *
 * Pin coordinates, pin order and default attribute windows match LTspice's
 * interop conventions so schematics stay compatible:
 *   res/ind (16,16),(16,96)  cap/diode (16,0),(16,64)
 *   voltage (0,16)+,(0,96)-  current (0,0),(0,80)
 */
import { newId, type AttrWindow, type Shape, type SymbolDef, type SymbolPin } from "../model/schematic";

const line = (x1: number, y1: number, x2: number, y2: number): Shape => ({ id: newId("g"), type: "LINE", width: "Normal", pts: [x1, y1, x2, y2] });
const circle = (x1: number, y1: number, x2: number, y2: number): Shape => ({ id: newId("g"), type: "CIRCLE", width: "Normal", pts: [x1, y1, x2, y2] });
const arc = (pts: number[]): Shape => ({ id: newId("g"), type: "ARC", width: "Normal", pts });
const win = (id: number, x: number, y: number): AttrWindow => ({ id, x, y, just: "Left", size: 2 });
const pin = (x: number, y: number, name: string, order: number): SymbolPin => ({ x, y, just: "NONE", offset: 0, name, order });

function def(name: string, prefix: string, value: string, description: string, shapes: Shape[], pins: SymbolPin[], windows: AttrWindow[]): SymbolDef {
  return {
    name,
    type: "CELL",
    shapes,
    texts: [],
    windows,
    attrs: [
      ["Value", value],
      ["Prefix", prefix],
      ["Description", description],
    ],
    pins,
    source: `builtin:${name}`,
  };
}

function inductorHumps(): Shape[] {
  const out: Shape[] = [];
  for (let i = 0; i < 4; i++) {
    const y = 24 + i * 16;
    // Half circles bulging to +x, counter-clockwise from bottom to top.
    out.push(arc([8, y, 24, y + 16, 16, y + 16, 16, y]));
  }
  return out;
}

/** Resistor body: leads on the pins and a zigzag between y=24 and y=88. */
function zigzag(): Shape[] {
  const pts: [number, number][] = [[16, 16], [16, 24]];
  for (let i = 0; i < 8; i++) pts.push([i % 2 === 0 ? 28 : 4, 28 + i * 8]);
  pts.push([16, 88], [16, 96]);
  return pts.slice(1).map(([x, y], i) => line(pts[i][0], pts[i][1], x, y));
}

const BUILTINS: Record<string, () => SymbolDef> = {
  res: () =>
    def(
      "res",
      "R",
      "R",
      "Resistor",
      // American (zigzag) style, like the bundled library's default resistor.
      zigzag(),
      [pin(16, 16, "A", 1), pin(16, 96, "B", 2)],
      [win(0, 36, 40), win(3, 36, 76)],
    ),
  cap: () =>
    def(
      "cap",
      "C",
      "C",
      "Capacitor",
      [line(16, 0, 16, 26), line(0, 26, 32, 26), line(0, 38, 32, 38), line(16, 38, 16, 64)],
      [pin(16, 0, "A", 1), pin(16, 64, "B", 2)],
      [win(0, 24, 8), win(3, 24, 56)],
    ),
  ind: () =>
    def(
      "ind",
      "L",
      "L",
      "Inductor",
      [line(16, 16, 16, 24), ...inductorHumps(), line(16, 88, 16, 96)],
      [pin(16, 16, "A", 1), pin(16, 96, "B", 2)],
      [win(0, 36, 40), win(3, 36, 80)],
    ),
  diode: () =>
    def(
      "diode",
      "D",
      "D",
      "Diode",
      [line(16, 0, 16, 20), line(2, 20, 30, 20), line(30, 20, 16, 44), line(16, 44, 2, 20), line(2, 44, 30, 44), line(16, 44, 16, 64)],
      [pin(16, 0, "+", 1), pin(16, 64, "-", 2)],
      [win(0, 24, 0), win(3, 24, 64)],
    ),
  voltage: () =>
    def(
      "voltage",
      "V",
      "V",
      "Voltage source",
      [line(0, 16, 0, 28), circle(-28, 28, 28, 84), line(0, 84, 0, 96), line(-6, 42, 6, 42), line(0, 36, 0, 48), line(-6, 70, 6, 70)],
      [pin(0, 16, "+", 1), pin(0, 96, "-", 2)],
      [win(0, 24, 16), win(3, 24, 96)],
    ),
  current: () =>
    def(
      "current",
      "I",
      "I",
      "Current source",
      [line(0, 0, 0, 16), circle(-24, 16, 24, 64), line(0, 64, 0, 80), line(0, 26, 0, 54), line(-6, 46, 0, 54), line(6, 46, 0, 54)],
      [pin(0, 0, "+", 1), pin(0, 80, "-", 2)],
      [win(0, 24, 0), win(3, 24, 80)],
    ),
};

export const BUILTIN_NAMES = Object.keys(BUILTINS);

const cache = new Map<string, SymbolDef>();

/** The built-in symbol for a (case-insensitive, path-stripped) name, if any. */
export function builtinSymbol(name: string): SymbolDef | null {
  const stem = name.split(/[\\/]+/).pop()!.toLowerCase();
  const make = BUILTINS[stem];
  if (!make) return null;
  let d = cache.get(stem);
  if (!d) {
    d = make();
    cache.set(stem, d);
  }
  return d;
}
