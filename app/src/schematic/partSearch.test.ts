import { describe, expect, it } from "vitest";
import type { IndexEntry } from "../bridge/engine";
import { fuzzyMatch, highlightRuns } from "./fuzzy";
import { folderTree, prepareParts, searchParts } from "./partSearch";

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
