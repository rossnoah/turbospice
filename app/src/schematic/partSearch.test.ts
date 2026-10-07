import { beforeAll, describe, expect, it } from "vitest";
import type { CmpPart, IndexEntry } from "../bridge/engine";
import { emptySchematic } from "../model/schematic";
import { engineAvailable, rpc } from "../testing/engineRpc";
import { stampNewInstances } from "./placePart";
import { fuzzyMatch, highlightRuns } from "./fuzzy";
import { folderTree, modelPartsFrom, modelPartsFromFiles, prepareParts, searchPartNumbers, searchParts, type ModelPart } from "./partSearch";

const e = (name: string, description = "", root = 0): IndexEntry => {
  const parts = name.split("\\\\");
  return {
    name,
    folder: parts.slice(0, -1).join("\\"),
    root,
    path: `/lib/${name}.asy`,
    description,
    prefix: "X",
    value: "",
    spiceModel: "",
    kind: "CELL",
    pins: 2,
  };
};

const lib = prepareParts([
  e("res", "Resistor"),
  e("res2", "Resistor, alternate"),
  e("cap", "Capacitor"),
  e("OpAmps\\\\opamp2", "Generic op amp with supply pins"),
  e("OpAmps\\\\UniversalOpAmp2", "Universal op amp model"),
  e("Comparators\\\\comp1", "Fast comparator"),
  e("nmos4", "N-channel MOSFET with bulk"),
  e("nmos", "N-channel MOSFET", 1),
]);

const names = (q: string, recent: string[] = []) => searchParts(lib, q, {}, recent).map((h) => h.rec.entry.name);

describe("fuzzyMatch", () => {
  it("matches subsequences and prefers word starts", () => {
    expect(fuzzyMatch("uoa", "UniversalOpAmp2")?.positions).toEqual([0, 9, 11]);
    expect(fuzzyMatch("xyz", "res")).toBeNull();
    const a = fuzzyMatch("op", "opamp2")!.score;
    const b = fuzzyMatch("op", "loop")!.score;
    expect(a).toBeGreaterThan(b);
  });
  it("prefers contiguous runs at a boundary", () => {
    expect(fuzzyMatch("amp", "UniversalOpAmp2")?.positions).toEqual([11, 12, 13]);
  });
  it("splits highlight runs", () => {
    expect(highlightRuns("opamp", [0, 1])).toEqual([
      { text: "op", hit: true },
      { text: "amp", hit: false },
    ]);
  });
});

describe("part-number search", () => {
  let starter: ModelPart[] = [];
  beforeAll(() => {
    if (!engineAvailable()) return;
    const kinds = ["dio", "bjt", "mos", "jft"] as const;
    const res = rpc(kinds.map((kind) => ["component_parts", { libRoot: null, kind }])) as { source: string; parts: CmpPart[] }[];
    starter = kinds.flatMap((k, i) => modelPartsFrom(k, res[i].parts, res[i].source));
  }, 600_000);

  it("finds 1N4148 and 2N3904 in the starter library and places them on generic symbols", () => {
    if (!starter.length) return;
    const d = searchPartNumbers(starter, "1N4148");
    expect(d[0].part.name).toBe("1N4148");
    expect(d[0].symbol).toBe("diode");
    expect(d[0].attrs).toEqual({ Value: "1N4148" });
    const q = searchPartNumbers(starter, "2n3904");
    expect(q[0].part.name).toBe("2N3904");
    expect(q[0].symbol).toBe("npn");
    expect(searchPartNumbers(starter, "2N390").map((h) => h.part.name)).toEqual(expect.arrayContaining(["2N3904", "2N3906"]));
    expect(searchPartNumbers(starter, "2N3906")[0].symbol).toBe("pnp");
    expect(searchPartNumbers(starter, "BAT54")[0].symbol).toBe("schottky");
    expect(searchPartNumbers(starter, "IRF9540N")[0].symbol).toBe("pmos");
  });
  it("lists at least 10 starter diodes and 10 NPN transistors", () => {
    if (!starter.length) return;
    expect(starter.filter((p) => p.kind === "dio").length).toBeGreaterThanOrEqual(10);
    expect(starter.filter((p) => p.modelType === "NPN").length).toBeGreaterThanOrEqual(10);
  });
  it("places library subcircuits as X on a generic symbol", () => {
    const parts = modelPartsFromFiles([
      { file: "/v/vendor.lib", path: null, error: null, models: [], subckts: [{ name: "AD8001", pins: ["1", "2", "3", "4", "5"], params: [], description: "" }, { name: "SI7884", pins: ["D", "G", "S"], params: [], description: "" }] },
    ]);
    expect(searchPartNumbers(parts, "ad8001")[0]).toMatchObject({ symbol: "OpAmps\\opamp2", attrs: { Value: "AD8001" } });
    expect(searchPartNumbers(parts, "SI7884")[0]).toMatchObject({ symbol: "nmos", attrs: { Value: "SI7884", Prefix: "X" } });
  });
  it("ignores queries that aren't part numbers", () => {
    expect(searchPartNumbers([{ name: "RES1", kind: "dio", modelType: "D", polarity: "", category: "", mfg: "", source: "x" }], "re s")).toEqual([]);
  });
  it("stamps the attributes on newly placed copies only", () => {
    const sch = { ...emptySchematic(), symbols: [{ id: "a", name: "npn", x: 0, y: 0, orient: "R0" as const, windows: [], attrs: [["InstName", "Q1"]] as [string, string][] }] };
    const known = new Set(["a"]);
    const next = { ...sch, symbols: [...sch.symbols, { ...sch.symbols[0], id: "b", attrs: [["InstName", "Q2"]] as [string, string][] }] };
    const out = stampNewInstances(next, known, "npn", { Value: "2N3904" }, () => null);
    expect(out.symbols[0].attrs).toEqual([["InstName", "Q1"]]);
    expect(out.symbols[1].attrs).toEqual([
      ["InstName", "Q2"],
      ["Value", "2N3904"],
    ]);
    expect(known.has("b")).toBe(true);
  });
});

describe("searchParts", () => {
  it("ranks exact and prefix name matches first", () => {
    expect(names("res").slice(0, 2)).toEqual(["res", "res2"]);
    expect(names("nmos")[0]).toBe("nmos");
  });
  it("finds by description words", () => {
    expect(names("comparator")).toEqual(["Comparators\\\\comp1"]);
    expect(names("op amp")).toContain("OpAmps\\\\opamp2");
  });
  it("matches folder\\name terms", () => {
    expect(names("opamps/uni")).toEqual(["OpAmps\\\\UniversalOpAmp2"]);
    expect(names("comp\\c1")).toEqual(["Comparators\\\\comp1"]);
  });
  it("requires every term", () => {
    expect(names("nmos bulk")).toEqual(["nmos4"]);
  });
  it("lists recent parts first on an empty query", () => {
    expect(names("", ["cap"])[0]).toBe("cap");
    expect(names("").length).toBe(lib.length);
  });
  it("filters by root and folder", () => {
    expect(searchParts(lib, "", { root: 1 }).map((h) => h.rec.entry.name)).toEqual(["nmos"]);
    expect(searchParts(lib, "", { root: 0, folder: "OpAmps" }).length).toBe(2);
  });
  it("builds the folder tree", () => {
    const t = folderTree(lib, [{ label: "ours" }, { label: "LTspice" }]);
    expect(t.map((n) => `${n.depth}:${n.label}:${n.count}`)).toEqual([
      "0:ours:7",
      "1:(top level):4",
      "1:Comparators:1",
      "1:OpAmps:2",
      "0:LTspice:1",
    ]);
  });
});
