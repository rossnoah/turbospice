import { Text } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { toCmDiagnostic } from "./editorExtensions";
import { formatInclude, formatMeas, formatStatement, measRoundTrips, parseMeas, parseStatement } from "./helpMeEdit";
import { classifyWord, deckNames, definitionLine, enclosingSubckt, flattenOutline, includeOf, includeRange, logicalLines, netlisterMarkers, outline, statementAt, subcktHeader, subcktRanges, wordAt } from "./netlistText";

// Our own vendor-style library and deck.
const LIB = [
  "* Test models (ours)",
  ".subckt OPA_TEST inp inn out vcc vee params: gbw=1Meg",
  "+ avol={1e5}",
  "E1 out 0 inp inn {avol}",
  ".model dint D(Is=1f)",
  ".ends OPA_TEST",
  ".model QX NPN(Bf=100)",
  ".param scale=2",
].join("\n");

const DECK = ["* demo deck", "V1 in 0 1", "R1 in out 1k", "XU1 in out out vp vn OPA_TEST gbw=2Meg", ".include models/vendor.lib", '.lib "my lib.lib" tt', ".tran 1m", ".end"].join("\n");

describe("netlist text helpers", () => {
  it("joins continuation lines and skips the title", () => {
    const l = logicalLines(LIB);
    expect(l[0]).toMatchObject({ line: 2, endLine: 3 });
    expect(l[0].text).toContain("avol={1e5}");
    expect(logicalLines(DECK, true)[0].text).toBe("V1 in 0 1");
    expect(statementAt(LIB, 3)?.line).toBe(2);
  });

  it("parses .subckt headers with parameters", () => {
    const h = subcktHeader(".subckt OPA_TEST inp inn out vcc vee params: gbw=1Meg avol={1e5}");
    expect(h).toEqual({ name: "OPA_TEST", ports: ["inp", "inn", "out", "vcc", "vee"], params: [{ name: "gbw", default: "1Meg" }, { name: "avol", default: "{1e5}" }] });
    expect(subcktHeader(".subckt d a b r=1")).toEqual({ name: "d", ports: ["a", "b"], params: [{ name: "r", default: "1" }] });
  });

  it("builds an outline with nested definitions", () => {
    const o = outline(LIB);
    expect(o.map((x) => [x.kind, x.name, x.line])).toEqual([
      ["subckt", "OPA_TEST", 2],
      ["model", "QX", 7],
      ["param", "scale", 8],
    ]);
    expect(o[0].children?.map((x) => x.name)).toEqual(["dint"]);
    const d = outline(DECK, true);
    expect(d.filter((x) => x.kind === "include").map((x) => x.name)).toEqual(["models/vendor.lib", "my lib.lib"]);
    expect(d.find((x) => x.kind === "analysis")?.name).toBe(".tran 1m");
    expect(flattenOutline(o)).toHaveLength(4);
  });

  it("finds include paths and their ranges", () => {
    expect(includeOf(".inc foo.lib")).toEqual({ kind: "include", file: "foo.lib", section: undefined });
    expect(includeOf('.lib "a b.lib" tt')).toEqual({ kind: "lib", file: "a b.lib", section: "tt" });
    // A section header inside a library is not an include.
    expect(includeOf(".lib tt")).toBeNull();
    const r = includeRange('  .lib "my lib.lib" tt');
    expect(r).toMatchObject({ from: 8, to: 18, file: "my lib.lib" });
    expect(includeRange("R1 a b 1")).toBeNull();
  });

  it("classifies words on element lines", () => {
    expect(classifyWord("R1 in out 1k", "out")).toBe("node");
    expect(classifyWord("R1 in out 1k", "R1")).toBe("element");
    expect(classifyWord("R1 in out 1k", "1k")).toBeNull();
    expect(classifyWord("D1 a k dmod", "dmod")).toBe("model");
    expect(classifyWord("XU1 in out out vp vn OPA_TEST gbw=2Meg", "vn")).toBe("node");
    expect(classifyWord("XU1 in out out vp vn OPA_TEST gbw=2Meg", "OPA_TEST")).toBe("model");
    expect(classifyWord(".tran 1m", "1m")).toBeNull();
  });

  it("finds words, definitions and deck names", () => {
    expect(wordAt("XU1 in out OPA_TEST", 13)).toEqual({ word: "OPA_TEST", from: 11, to: 19 });
    expect(wordAt("a  b", 2)).toBeNull();
    expect(definitionLine(LIB, "opa_test")).toBe(2);
    expect(definitionLine(LIB, "qx")).toBe(7);
    expect(definitionLine(LIB, "nothing")).toBeNull();
    expect(deckNames(DECK)).toEqual({ sources: ["V1"], nets: ["in", "out", "vn", "vp"], params: [] });
  });
});

describe("help me edit composers", () => {
  it("round-trips .meas statements", () => {
    const m = parseMeas(".meas TRAN vmax MAX V(out) FROM=1m TO=2m");
    expect(m).toMatchObject({ analysis: "TRAN", name: "vmax", kind: "MAX", expr: "V(out)", from: "1m", to: "2m" });
    expect(formatMeas(m)).toBe(".meas TRAN vmax MAX V(out) FROM=1m TO=2m");
    const f = parseMeas(".meas tran v1 FIND V(out) AT=1m");
    expect(formatMeas(f)).toBe(".meas TRAN v1 FIND V(out) AT=1m");
    const t = parseMeas(".meas TRAN tr TRIG V(in)=0.5 RISE=1 TARG V(out)=0.5 RISE=1");
    expect(t.kind).toBe("TRIG/TARG");
    expect(formatMeas(t)).toBe(".meas TRAN tr TRIG V(in)=0.5 RISE=1 TARG V(out)=0.5 RISE=1");
  });

  it("formats include statements", () => {
    expect(formatInclude("include", "a.lib", "")).toBe(".include a.lib");
    expect(formatInclude("lib", "my lib.lib", "tt")).toBe('.lib "my lib.lib" tt');
  });
});

describe("lint mapping", () => {
  it("maps engine diagnostics onto the token at the column", () => {
    const doc = Text.of(["* t", "R1 a 0 1k", ".tarn 1m"]);
    const d = toCmDiagnostic(doc, { severity: "error", code: "syntax", message: "unknown directive .tarn", line: 3, col: 1 });
    expect(d).toMatchObject({ from: doc.line(3).from, to: doc.line(3).from + 5, severity: "error" });
    expect(toCmDiagnostic(doc, { severity: "warning", code: "x", message: "m", line: 9 })).toBeNull();
    const whole = toCmDiagnostic(doc, { severity: "note", code: "x", message: "m", line: 2 });
    expect(whole).toMatchObject({ from: doc.line(2).from, to: doc.line(2).to, severity: "info" });
  });
});

describe("review fixes: subcircuit extents and composers", () => {
  const lib = [".subckt outer a b", "R1 a m 1k", ".subckt inner x y", "R2 x y 1", ".ends inner", "R3 m b 1k", ".ends outer", "V1 n1 0 1", ""].join("\n");

  it("nested .subckt ranges close the innermost definition", () => {
    expect(subcktRanges(lib).map((r) => [r.name, r.line, r.endLine])).toEqual([
      ["outer", 1, 7],
      ["inner", 3, 5],
    ]);
    // After the nested .ends, the cursor is still inside the outer definition.
    expect(enclosingSubckt(lib, 6)?.name).toBe("outer");
    expect(enclosingSubckt(lib, 4)?.name).toBe("inner");
    expect(enclosingSubckt(lib, 8)).toBeNull();
    // Unterminated: runs to the end of the text.
    expect(subcktRanges(".subckt s a\nR1 a 0 1\n")[0].endLine).toBe(3);
  });

  it("only .meas lines the composer can represent are replaced", () => {
    expect(measRoundTrips(".meas TRAN vmax MAX V(out)")).toBe(true);
    expect(measRoundTrips(".measure tran vmax max v(out) from = 1m to=2m")).toBe(true);
    expect(measRoundTrips(".meas TRAN t1 FIND V(out) AT=1m")).toBe(true);
    // Options the composer has no field for.
    expect(measRoundTrips(".meas TRAN x WHEN V(out)=1 CROSS=3")).toBe(false);
    expect(measRoundTrips(".meas TRAN avg1 AVG I(R1) FROM=1m TO=2m TD=5u")).toBe(false);
  });

  it(".param/.ic composer reads aliases and never writes the placeholder", () => {
    expect(parseStatement(".params a=1 b=2")).toEqual({ dir: ".param", body: "a=1 b=2" });
    expect(parseStatement(".OPTION reltol=1e-4")).toEqual({ dir: ".options", body: "reltol=1e-4" });
    expect(parseStatement(".tran 1m")).toBeNull();
    expect(formatStatement(".param", "  ")).toBeNull();
    expect(formatStatement(".ic", "V(out)=0")).toBe(".ic V(out)=0");
  });
});

describe("netlister markers", () => {
  it("finds X§ and the ;§pnba pin list", () => {
    const line = "X§X1 N001 0 out opamp Aol=100K GBW=10Meg ;§pnba invin)noninvin)out";
    const m = netlisterMarkers(line);
    expect(m.section).toEqual({ at: 1, element: "X§X1", inst: "X1", elide: true });
    expect(m.annotation?.kind).toBe("pnba");
    expect(m.annotation?.items).toEqual(["invin", "noninvin", "out"]);
    expect(line.slice(0, m.annotation!.from)).toBe("X§X1 N001 0 out opamp Aol=100K GBW=10Meg");
  });

  it("ignores ordinary lines", () => {
    expect(netlisterMarkers("R1 a b 1k ; a comment")).toEqual({ section: null, annotation: null });
    expect(netlisterMarkers("R§load a 0 1k").section?.inst).toBe("load");
  });

  it("only lets the view drop the prefix when the name already starts with the element letter", () => {
    // `R§Load` shown as `Load` would read as an inductor named `oad`.
    expect(netlisterMarkers("R§Load out N001 1k").section).toMatchObject({ inst: "Load", elide: false });
    expect(netlisterMarkers("R§R1 out N001 1k").section?.elide).toBe(true);
    expect(netlisterMarkers("x§X7 a b sub").section?.elide).toBe(true);
    expect(netlisterMarkers("X§U1 a b sub").section?.elide).toBe(false);
  });
});
