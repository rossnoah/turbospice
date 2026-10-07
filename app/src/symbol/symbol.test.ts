/**
 * Symbol editor model: `.asy` ↔ editing model mapping (through the real Rust
 * parser/writer), the pin/window fix-ups, and block-symbol generation.
 */
import { beforeAll, describe, expect, it } from "vitest";
import { symbolDocFromRust, symbolToRust } from "../model/interop";
import type { RsSymbol } from "../model/rs";
import { emptySchematic, GRID, newId, type Flag, type Schematic } from "../model/schematic";
import { applyXform, duplicateItems, selectionOf } from "../schematic/ops";
import { buildScene } from "../schematic/scene";
import { engineAvailable, rpc } from "../testing/engineRpc";
import { generateBlockSymbol, sheetPorts } from "./generate";
import { normalizeSymbolDoc, reorderPins, setSymbolAttrs, updatePin } from "./symbolOps";

let available = false;
beforeAll(() => {
  available = engineAvailable();
}, 600_000);

// Our own test symbol: a two-input gate-like block with every record type.
const SAMPLE = [
  "Version 4",
  "SymbolType CELL",
  "LINE Normal -32 -16 -16 -16",
  "LINE Normal 48 0 64 0 2",
  "RECTANGLE Normal -16 -32 48 32",
  "CIRCLE Normal 40 -4 48 4",
  "ARC Normal -16 -32 48 32 48 0 -16 0",
  "TEXT 16 0 Center 1 mix\\nblock",
  "WINDOW 0 16 -40 Bottom 2",
  "WINDOW 3 16 40 top 2",
  "SYMATTR Prefix X",
  "SYMATTR Value mixer",
  'SYMATTR SpiceLine ""',
  "SYMATTR Description A test mixer of our own",
  "PIN -32 -16 LEFT 8",
  "PINATTR PinName a",
  "PINATTR SpiceOrder 1",
  "PIN -32 16 left 8",
  "PINATTR PinName b",
  "PINATTR SpiceOrder 2",
  "PIN 64 0 RIGHT 4",
  "PINATTR PinName out",
  "PINATTR SpiceOrder 3",
  "STRANGE line kept verbatim",
  "",
].join("\r\n");

const parse = (text: string) => rpc([["symbol_parse", { text }]])[0] as RsSymbol;
const text = (symbol: RsSymbol) => rpc([["symbol_text", { symbol }]])[0] as string;

describe("symbol documents <-> editing model", () => {
  it("maps every record", () => {
    if (!available) return;
    const s = symbolDocFromRust(parse(SAMPLE));
    expect(s.symbol).toMatchObject({ type: "CELL", hasType: true });
    expect(s.symbol!.attrs.map((a) => [a.key, a.value])).toEqual([
      ["Prefix", "X"],
      ["Value", "mixer"],
      ["SpiceLine", ""],
      ["Description", "A test mixer of our own"],
    ]);
    expect(s.shapes.map((x) => x.type)).toEqual(["LINE", "LINE", "RECTANGLE", "CIRCLE", "ARC"]);
    expect(s.shapes[1].style).toBe(2);
    expect(s.texts.filter((t) => t.window === undefined).map((t) => t.text)).toEqual(["mix\nblock"]);
    expect(s.texts.filter((t) => t.window !== undefined).map((t) => [t.window, t.x, t.y, t.just])).toEqual([
      [0, 16, -40, "Bottom"],
      [3, 16, 40, "Top"],
    ]);
    expect(s.flags.map((f) => [f.name, f.x, f.y, f.pin?.just, f.pin?.offset, f.pin?.order])).toEqual([
      ["a", -32, -16, "LEFT", 8, 1],
      ["b", -32, 16, "LEFT", 8, 2],
      ["out", 64, 0, "RIGHT", 4, 3],
    ]);
    expect(s.file?.unknown.map((u) => u.line)).toEqual(["STRANGE line kept verbatim"]);
  });

  it("round-trips an unchanged symbol byte for byte", () => {
    if (!available) return;
    const doc = parse(SAMPLE);
    expect(symbolToRust(symbolDocFromRust(doc))).toEqual({ ...doc, diagnostics: undefined });
    expect(text(symbolToRust(symbolDocFromRust(doc)))).toBe(SAMPLE);
  });

  it("writes only edited records in canonical form, new ones in writer order", () => {
    if (!available) return;
    let s = symbolDocFromRust(parse(SAMPLE));
    const b = s.flags[1];
    s = applyXform(s, selectionOf(b.id), { pivot: { x: 0, y: 0 }, mat: [1, 0, 0, 1], dx: 0, dy: 16 }, { stretch: false, pinsOf: () => [] });
    s = updatePin(s, s.flags[2].id, "y", { just: "RIGHT", offset: 4, order: 3 });
    s = setSymbolAttrs(s, "CELL", [
      { key: "Prefix", value: "X" },
      { key: "Value", value: "mixer2" },
      { key: "SpiceLine", value: "" },
      { key: "Description", value: "A test mixer of our own" },
      { key: "InstName", value: "U" },
    ]);
    s = { ...s, shapes: [...s.shapes, { id: newId("g"), type: "LINE", width: "Normal", pts: [0, 0, 16, 16] }] };
    const out = text(symbolToRust(s)).split("\r\n");
    expect(out).toContain("PIN -32 32 LEFT 8");
    expect(out).toContain("SYMATTR Value mixer2");
    // Untouched records keep their original text (including odd case).
    expect(out).toContain("WINDOW 3 16 40 top 2");
    expect(out.indexOf("PINATTR PinName y")).toBe(out.indexOf("PIN 64 0 RIGHT 4") + 1);
    expect(out.slice(-4)).toEqual(["STRANGE line kept verbatim", "LINE Normal 0 0 16 16", "SYMATTR InstName U", ""]);
  });

  it("turns placed flags into numbered pins and keeps orders unique", () => {
    if (!available) return;
    const s0 = symbolDocFromRust(parse(SAMPLE));
    const placed: Flag = { id: newId("f"), x: 0, y: 48, name: "a" };
    const { sch: s1 } = normalizeSymbolDoc(s0, { ...s0, flags: [...s0.flags, placed] }, { just: "BOTTOM", offset: 8, order: 2 }, null);
    expect(s1.flags[3]).toMatchObject({ name: "a1", pin: { just: "BOTTOM", order: 4 } });
    const dup = duplicateItems(s1, selectionOf(s1.flags[0].id)).sch;
    const { sch: s2 } = normalizeSymbolDoc(s1, dup, null, null);
    expect(s2.flags.map((f) => f.pin?.order)).toEqual([1, 2, 3, 4, 5]);
    const r = reorderPins(s2, [s2.flags[2].id, s2.flags[0].id, s2.flags[1].id, s2.flags[3].id, s2.flags[4].id]);
    expect(r.flags.map((f) => f.pin?.order)).toEqual([2, 3, 1, 4, 5]);
    // Changing a pin's position swaps with the pin that had it.
    const u = updatePin(s0, s0.flags[0].id, "a", { just: "LEFT", offset: 8, order: 3 });
    expect(u.flags.map((f) => f.pin?.order)).toEqual([3, 2, 1]);
  });

  it("renders pins and windows in symbol mode", () => {
    if (!available) return;
    const s = symbolDocFromRust(parse(SAMPLE));
    const scene = buildScene(s, () => null);
    expect(scene.flags.map((f) => f.style)).toEqual(["pin", "pin", "pin"]);
    expect(scene.flags[2].text?.place).toMatchObject({ x: 60, y: 0, h: "end" });
    const win = scene.texts.filter((t) => t.item.window !== undefined).map((t) => t.placed.text);
    expect(win).toEqual(["InstName", "mixer"]);
  });
});

function sheet(flags: [string, number, number, Flag["iopin"]][]): Schematic {
  return { ...emptySchematic(), flags: flags.map(([name, x, y, iopin]) => ({ id: newId("f"), name, x, y, ...(iopin ? { iopin } : {}) })) };
}

describe("block symbol generation", () => {
  const sch = sheet([
    ["out", 400, 96, "Out"],
    ["in2", 0, 160, "In"],
    ["in1", 0, 96, "In"],
    ["vcc", 200, 0, "BiDir"],
    ["n001", 50, 50, undefined],
    ["0", 100, 300, undefined],
    ["in1", 0, 300, "In"],
  ]);

  it("lists ports: inputs left, outputs right, bidirectional on the shorter side", () => {
    expect(sheetPorts(sch)).toEqual([
      { name: "in1", side: "left" },
      { name: "in2", side: "left" },
      { name: "vcc", side: "right" },
      { name: "out", side: "right" },
    ]);
  });

  it("builds a BLOCK symbol with grid pins and sequential netlist order", () => {
    const s = symbolDocFromRust(generateBlockSymbol(sch, "amp"));
    expect(s.symbol).toMatchObject({ type: "BLOCK", attrs: [] });
    const rect = s.shapes[0];
    expect(rect.type).toBe("RECTANGLE");
    const [x0, y0, x1, y1] = rect.pts;
    expect([x0, y0]).toEqual([0, 0]);
    expect(y1).toBe(3 * 2 * GRID);
    for (const f of s.flags) {
      expect(f.x % GRID).toBe(0);
      expect(f.y % GRID).toBe(0);
    }
    expect(s.flags.map((f) => [f.name, f.x === 0 ? "L" : f.x === x1 ? "R" : "?", f.pin?.just, f.pin?.order])).toEqual([
      ["in1", "L", "LEFT", 1],
      ["in2", "L", "LEFT", 2],
      ["vcc", "R", "RIGHT", 3],
      ["out", "R", "RIGHT", 4],
    ]);
    expect(s.texts.find((t) => t.window === undefined)?.text).toBe("amp");
    expect(s.texts.filter((t) => t.window !== undefined).map((t) => t.window)).toEqual([0, 3]);
    // Pin labels and the name fit inside the box.
    expect(x1).toBeGreaterThanOrEqual(4 * GRID);
  });

  it("writes LTspice's record order", () => {
    if (!available) return;
    const out = text(generateBlockSymbol(sch, "amp")).split("\r\n");
    expect(out.slice(0, 3)).toEqual(["Version 4", "SymbolType BLOCK", expect.stringMatching(/^RECTANGLE Normal 0 0 \d+ 96$/)]);
    expect(out).toContain("PIN 0 32 LEFT 8");
    expect(out).toContain("PINATTR PinName in1");
    expect(out.filter((l) => l.startsWith("PINATTR SpiceOrder"))).toEqual(["PINATTR SpiceOrder 1", "PINATTR SpiceOrder 2", "PINATTR SpiceOrder 3", "PINATTR SpiceOrder 4"]);
    const reparsed = symbolDocFromRust(parse(out.join("\r\n")));
    expect(reparsed.flags).toHaveLength(4);
  });

  it("makes a pinless box for a sheet without ports", () => {
    const s = symbolDocFromRust(generateBlockSymbol(sheet([]), "empty"));
    expect(s.flags).toEqual([]);
    expect(s.shapes[0].pts.slice(2)).toEqual([expect.any(Number), 2 * 2 * GRID]);
  });
});
