import { describe, expect, it } from "vitest";
import { emptySchematic, getAttr, type SymbolDef, type SymbolInstance } from "../model/schematic";
import {
  attrRows,
  componentKind,
  formatParams,
  formatSpiceNumber,
  initialSubcktState,
  isHierarchicalBlock,
  mergedAttr,
  nameClash,
  setAttrOnMany,
  nearestStandard,
  paramTokens,
  parseParams,
  setParam,
  subcktChanges,
  subcktNameKey,
  subcktParamKeys,
  subcktRule,
  withAttrs,
  withVisibility,
} from "./instAttrs";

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

// ---------------------------------------------------------------- kinds and subcircuit rules

const sym = (attrs: [string, string][], type: "CELL" | "BLOCK" = "CELL", pins = 2): SymbolDef => ({
  name: "x",
  type,
  shapes: [],
  texts: [],
  windows: [],
  attrs,
  pins: Array.from({ length: pins }, (_, i) => ({ x: 0, y: i * 16, just: "NONE", offset: 0, name: `p${i + 1}`, order: i + 1 })),
});

describe("component kinds", () => {
  it("treats a ferrite bead as a bead, not a hierarchical block", () => {
    const bead = sym([["Prefix", "L_Ferrite_Bead"], ["Description", "A ferrite bead"]], "BLOCK");
    expect(componentKind(inst([]), bead)).toBe("bead");
    expect(isHierarchicalBlock(inst([]), bead)).toBe(false);
  });
  it("treats a BLOCK as hierarchical only with an X or no prefix", () => {
    expect(isHierarchicalBlock(inst([]), sym([], "BLOCK"))).toBe(true);
    expect(isHierarchicalBlock(inst([]), sym([["Prefix", "X"]], "BLOCK"))).toBe(true);
    expect(componentKind(inst([]), sym([], "BLOCK"))).toBe("block");
    expect(isHierarchicalBlock(inst([]), sym([["Prefix", "X"]]))).toBe(false);
  });
  it("maps prefixes to editors", () => {
    const k = (p: string) => componentKind(inst([]), sym([["Prefix", p]]));
    expect([k("R"), k("C"), k("L"), k("QN"), k("MP"), k("X"), k("B"), k("E"), k("H"), k("S"), k("W"), k("T"), k("O"), k("A")]).toEqual([
      "res",
      "cap",
      "ind",
      "bjt",
      "mos",
      "subckt",
      "bsrc",
      "dep",
      "dep",
      "switch",
      "switch",
      "tline",
      "ltra",
      "generic",
    ]);
  });
});

/** The attributes of library/sym/OpAmps/UniversalOpAmp2.asy (our symbol). */
const UOA2: [string, string][] = [
  ["SpiceModel", "level2"],
  ["Prefix", "X"],
  ["Value2", "Avol=1Meg GBW=10Meg Slew=10Meg"],
  ["SpiceLine", "Ilimit=25m Rail=0 Vos=0"],
  ["SpiceLine2", "En=0 Enk=0 In=0 Ink=0 Rin=500Meg"],
  ["ModelFile", "UniversalOpAmp2.lib"],
];

describe("subcircuit netlisting rules", () => {
  it("rule 1: X with a ModelFile is editable, named by SpiceModel", () => {
    const d = sym(UOA2, "CELL", 5);
    const i = inst([["InstName", "U1"]]);
    expect(subcktRule(i, d)).toBe("modelfile");
    expect(subcktNameKey(i, d)).toBe("SpiceModel");
    expect(subcktParamKeys("modelfile")).toEqual(["Value2", "SpiceLine", "SpiceLine2"]);
    const s = initialSubcktState(i, d);
    expect(s.name).toBe("level2");
    expect(s.modelFile).toBe("UniversalOpAmp2.lib");
    expect(Object.keys(s.tables)).toEqual(["Value2", "SpiceLine", "SpiceLine2"]);
    // A ModelFile on the instance counts too.
    expect(subcktRule(inst([["ModelFile", "my.lib"]]), sym([["Prefix", "X"], ["Value", "foo"]]))).toBe("modelfile");
  });
  it("rule 2: X with Value and Value2 on the symbol and no ModelFile is read-only", () => {
    const d = sym([
      ["Prefix", "X"],
      ["SpiceModel", "LT1001.lib"],
      ["Value", "LT1001"],
      ["Value2", "LT1001"],
    ]);
    const i = inst([["InstName", "U1"]]);
    expect(subcktRule(i, d)).toBe("locked");
    expect(subcktParamKeys("locked")).toEqual([]);
    expect(subcktChanges(i, d, { ...initialSubcktState(i, d), name: "other" })).toEqual({});
  });
  it("rule 3: anything else uses Value as the subcircuit name", () => {
    const d = sym([
      ["Prefix", "X"],
      ["Value", "myamp"],
    ]);
    const i = inst([["InstName", "X1"]]);
    expect(subcktRule(i, d)).toBe("value");
    expect(subcktNameKey(i, d)).toBe("Value");
    const s = initialSubcktState(i, d);
    expect(s.name).toBe("myamp");
    const ch = subcktChanges(i, d, { ...s, name: "youramp", tables: { SpiceLine: parseParams("gain=2"), SpiceLine2: parseParams("") } });
    expect(ch.Value).toBe("youramp");
    expect(ch.SpiceLine).toBe("gain=2");
    // Value2 differing from Value's first word doesn't lock.
    expect(subcktRule(i, sym([["Prefix", "X"], ["Value", "a"], ["Value2", "b c"]]))).toBe("value");
  });
  it("edits a UniversalOpAmp2 GBW in Value2 and keeps the other tables", () => {
    const d = sym(UOA2, "CELL", 5);
    const i = inst([["InstName", "U1", "SYMATTR InstName U1"]]);
    const s = initialSubcktState(i, d);
    const next = { ...s, tables: { ...s.tables, Value2: setParam(s.tables.Value2, "GBW", "5Meg") } };
    const attrs = withAttrs(i, d, subcktChanges(i, d, next));
    expect(attrs).toContainEqual(["Value2", "Avol=1Meg GBW=5Meg Slew=10Meg"]);
    // Unchanged tables equal the symbol's defaults and aren't stored.
    expect(attrs.find(([k]) => k === "SpiceLine")).toBeUndefined();
    expect(attrs.find(([k]) => k === "SpiceModel")).toBeUndefined();
    expect(attrs[0]).toEqual(["InstName", "U1", "SYMATTR InstName U1"]);
  });
});

describe("Properties panel model", () => {
  it("lists UniversalOpAmp2's Value2, SpiceLine and SpiceLine2 with symbol defaults", () => {
    const d = sym(UOA2, "CELL", 5);
    const rows = attrRows(inst([["InstName", "U1"], ["SpiceLine", "Ilimit=50m Rail=0 Vos=0"]]), d);
    expect(rows.map((r) => r.key)).toEqual(["Value", "Value2", "SpiceModel", "SpiceLine", "SpiceLine2", "ModelFile", "Prefix"]);
    const sl = rows.find((r) => r.key === "SpiceLine")!;
    expect(sl.own).toBe("Ilimit=50m Rail=0 Vos=0");
    expect(sl.dflt).toBe("Ilimit=25m Rail=0 Vos=0");
    const v2 = rows.find((r) => r.key === "Value2")!;
    expect(v2.own).toBe("");
    expect(v2.effective).toBe("Avol=1Meg GBW=10Meg Slew=10Meg");
    expect(v2.windowId).toBe(123);
    expect(rows.every((r) => !r.readOnly)).toBe(true);
  });
  it("marks a locked subcircuit's call read-only", () => {
    const d = sym([["Prefix", "X"], ["SpiceModel", "a.lib"], ["Value", "A1"], ["Value2", "A1"]]);
    const rows = attrRows(inst([]), d);
    expect(rows.find((r) => r.key === "Value")!.readOnly).toBe(true);
  });
  it("merges values across a multi-selection and applies one change to all", () => {
    const a = { ...inst([["InstName", "R1"], ["Value", "1k"]]), id: "a" };
    const b = { ...inst([["InstName", "R2"], ["Value", "1k"]]), id: "b" };
    const c = { ...inst([["InstName", "R3"], ["Value", "2k"]]), id: "c" };
    expect(mergedAttr([{ inst: a, def }, { inst: b, def }], "Value")).toBe("1k");
    expect(mergedAttr([{ inst: a, def }, { inst: c, def }], "Value")).toBeNull();
    const sch = { ...emptySchematic(), symbols: [a, b, c] };
    const out = setAttrOnMany(sch, ["a", "c"], () => def, "Value", "4.7k");
    expect(out.symbols.map((s) => getAttr(s.attrs, "Value"))).toEqual(["4.7k", "1k", "4.7k"]);
    // Clearing reverts to the symbol default (the attribute is removed).
    const cleared = setAttrOnMany(sch, ["a"], () => def, "Value", "");
    expect(getAttr(cleared.symbols[0].attrs, "Value")).toBeUndefined();
    expect(nameClash(sch, "a", "r2")).toBe(true);
    expect(nameClash(sch, "a", "R1")).toBe(false);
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
