import { describe, expect, it } from "vitest";
import type { SymbolDef, SymbolInstance } from "../model/schematic";
import { formatParams, formatSpiceNumber, nearestStandard, paramTokens, parseParams, setParam, withAttrs, withVisibility } from "./instAttrs";

const def: SymbolDef = {
  name: "res",
  type: "CELL",
  shapes: [],
  texts: [],
  windows: [
    { id: 0, x: 36, y: 40, just: "Left", size: 2 },
    { id: 3, x: 36, y: 76, just: "Left", size: 2 },
  ],
  attrs: [
    ["Value", "R"],
    ["Prefix", "R"],
  ],
  pins: [],
};
const inst = (attrs: SymbolInstance["attrs"]): SymbolInstance => ({ id: "s1", name: "res", x: 0, y: 0, orient: "R0", windows: [], attrs });

describe("parameter lists", () => {
  it("tokenizes quoted strings, braces and spaced equals", () => {
    expect(paramTokens('V=10 Rser = 0.01 mfg="Würth Elektronik" x={a*2 + 1}')).toEqual(["V=10", "Rser=0.01", 'mfg="Würth Elektronik"', "x={a*2 + 1}"]);
  });
  it("round-trips and edits in place", () => {
    const p = parseParams("tol=1 pwr=0.1", "noiseless");
    expect(p.extra).toEqual(["noiseless"]);
    expect(formatParams(setParam(p, "TOL", "5"))).toBe("noiseless tol=5 pwr=0.1");
    expect(formatParams(setParam(p, "pwr", ""))).toBe("noiseless tol=1");
    expect(formatParams(setParam(p, "tc1", "1m"))).toBe("noiseless tol=1 pwr=0.1 tc1=1m");
  });
});

describe("attribute edits", () => {
  it("keeps provenance of unchanged attrs and drops empty ones", () => {
    const i = inst([
      ["InstName", "R1", "SYMATTR InstName R1"],
      ["Value", "1k", "SYMATTR Value 1k"],
      ["SpiceLine", "tol=1", "SYMATTR SpiceLine tol=1"],
    ]);
    const out = withAttrs(i, def, { Value: "2k", SpiceLine: "", InstName: "R1" });
    expect(out).toEqual([
      ["InstName", "R1", "SYMATTR InstName R1"],
      ["Value", "2k"],
    ]);
  });
  it("doesn't store a value equal to the symbol default", () => {
    expect(withAttrs(inst([["InstName", "R1"]]), def, { Value: "R" })).toEqual([["InstName", "R1"]]);
  });
  it("shows and hides windows", () => {
    const i = inst([]);
    const hidden = withVisibility(i, def, [], 3, false);
    expect(hidden).toEqual([{ id: 3, x: 0, y: 0, just: "Left", size: 0 }]);
    expect(withVisibility(i, def, hidden, 3, true)).toEqual([]);
    const shown = withVisibility(i, def, [], 39, true);
    expect(shown).toEqual([{ id: 39, x: 36, y: 104, just: "Left", size: 2 }]);
  });
});

describe("numbers", () => {
  it("formats SPICE engineering values", () => {
    expect(formatSpiceNumber(4700)).toBe("4.7k");
    expect(formatSpiceNumber(1e7)).toBe("10Meg");
    expect(formatSpiceNumber(1e-7)).toBe("100n");
    expect(formatSpiceNumber(2.2e-6)).toBe("2.2µ");
    expect(formatSpiceNumber(0.5)).toBe("500m");
  });
  it("finds standard values", () => {
    expect(nearestStandard(4600, "E24")).toEqual({ below: 4300, above: 4700, nearest: 4700 });
    expect(nearestStandard(1000, "E12")?.nearest).toBe(1000);
    expect(nearestStandard(9.15, "E96")).toEqual({ below: 9.09, above: 9.31, nearest: 9.09 });
    expect(nearestStandard(0.95, "E12")).toEqual({ below: 0.82, above: 1, nearest: 1 });
  });
});
