import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { decodeText } from "../util/textio";
import { parseAsyDetailed } from "./asy";

// A small symbol of our own, exercising every record.
const SYM = [
  "Version 4",
  "SymbolType block",
  "LINE Normal 0 0 32 0",
  "LINE Normal 0 8 32 8 2",
  "RECTANGLE Normal -32 -32 32 32",
  "CIRCLE Normal -8 -8 8 8",
  "ARC Normal 0 0 32 32 0 16 32 16 1",
  "TEXT 0 -40 Center 1 Hello\\nworld",
  "WINDOW 0 40 -16 Left 2",
  "WINDOW 3 40 16 Left ",
  "SYMATTR Prefix X",
  'SYMATTR SpiceLine ""',
  "SYMATTR Description two words",
  "SYMATTR Prefix Y",
  "PIN -32 0 LEFT 8",
  "PINATTR PinName IN +",
  "PINATTR SpiceOrder 2",
  "PIN 32 0 NONE 0",
  "PINATTR PinName OUT",
  "PINATTR SpiceOrder 1",
  "",
].join("\r\n");

describe("temp asy parser", () => {
  it("parses graphics, texts, windows, attributes and pins", () => {
    const { symbol: s, warnings } = parseAsyDetailed(SYM, "mysym", "builtin:test");
    expect(warnings).toEqual([]);
    expect(s.name).toBe("mysym");
    expect(s.type).toBe("BLOCK");
    expect(s.shapes.map((x) => x.type)).toEqual(["LINE", "LINE", "RECTANGLE", "CIRCLE", "ARC"]);
    expect(s.shapes[1].style).toBe(2);
    expect(s.shapes[4].style).toBe(1);
    expect(s.texts[0]).toEqual({ x: 0, y: -40, just: "Center", size: 1, text: "Hello\nworld" });
    expect(s.windows[1]).toEqual({ id: 3, x: 40, y: 16, just: "Left", size: 2 });
    expect(s.attrs).toEqual([
      ["Prefix", "Y"],
      ["SpiceLine", ""],
      ["Description", "two words"],
    ]);
    expect(s.pins).toEqual([
      { x: -32, y: 0, just: "LEFT", offset: 8, name: "IN +", order: 2 },
      { x: 32, y: 0, just: "NONE", offset: 0, name: "OUT", order: 1 },
    ]);
  });
});

const LIB = "/Users/noah/Code/turbo-spice/re/extract/lib/lib/sym";

describe.skipIf(!existsSync(LIB))("temp asy parser on the local LTspice library", () => {
  it("parses the core symbols without warnings", () => {
    for (const n of ["res", "cap", "ind", "diode", "voltage", "current", "npn", "nmos", "opamp2"]) {
      const p = join(LIB, `${n}.asy`);
      if (!existsSync(p)) continue;
      const { symbol, warnings } = parseAsyDetailed(decodeText(new Uint8Array(readFileSync(p))).text, n);
      expect(warnings, n).toEqual([]);
      expect(symbol.pins.length, n).toBeGreaterThan(1);
    }
  });

  it("parses a directory of symbols", () => {
    const dir = join(LIB, "OpAmps");
    if (!existsSync(dir)) return;
    const files = readdirSync(dir).filter((f) => f.endsWith(".asy")).slice(0, 200);
    for (const f of files) {
      const { symbol } = parseAsyDetailed(decodeText(new Uint8Array(readFileSync(join(dir, f)))).text, f);
      expect(symbol.pins.length, f).toBeGreaterThan(0);
    }
  });
});
