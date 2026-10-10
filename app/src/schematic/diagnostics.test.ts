import { describe, expect, it } from "vitest";
import type { NetMap } from "../bridge/engine";
import { emptySchematic, type Attr, type Flag, type Schematic, type SymbolDef, type SymbolInstance, type TextItem, type Wire } from "../model/schematic";
import { builtinSymbol } from "./builtinSymbols";
import { analyzeSchematic, cleanRunMessage, countBySeverity, modelLetter, netsReadByFormulas, optionNames, runHint, runProblems, type ModelDb, type Problem } from "./diagnostics";
import { buildScene } from "./scene";

let seq = 0;
const sym = (name: string, x: number, y: number, attrs: Attr[]): SymbolInstance => ({ id: `s${++seq}`, name, x, y, orient: "R0", windows: [], attrs });
const wire = (x1: number, y1: number, x2: number, y2: number): Wire => ({ id: `w${++seq}`, x1, y1, x2, y2 });
const flag = (x: number, y: number, name: string, iopin?: Flag["iopin"]): Flag => ({ id: `f${++seq}`, x, y, name, iopin });
const directive = (text: string, x = 0, y = 400): TextItem => ({ id: `t${++seq}`, x, y, just: "Left", size: 2, kind: "directive", text });

/** A transistor symbol of our own for the model checks (prefix QN). */
const NPN: SymbolDef = {
  name: "npn",
  type: "Cell",
  shapes: [],
  texts: [],
  windows: [],
  attrs: [
    ["Prefix", "QN"],
    ["Value", "NPN"],
  ],
  pins: [
    { x: 64, y: 0, name: "C", just: "NONE", offset: 0, order: 1 },
    { x: 0, y: 48, name: "B", just: "NONE", offset: 0, order: 2 },
    { x: 64, y: 96, name: "E", just: "NONE", offset: 0, order: 3 },
  ],
} as unknown as SymbolDef;

const lookup = (n: string) => (n === "npn" ? NPN : builtinSymbol(n));

function make(parts: Partial<Schematic>): Schematic {
  return { ...emptySchematic(), ...parts };
}

function run(sch: Schematic, extra: { nets?: NetMap; models?: ModelDb } = {}): Problem[] {
  return analyzeSchematic({ sch, scene: buildScene(sch, lookup), ...extra });
}

const kinds = (ps: Problem[]) => ps.map((p) => p.kind).sort();

/** V1 (0,16)-(0,96) and R1 (16,16)-(16,96), tied top and bottom, grounded, with .tran. */
function goodCircuit(): Schematic {
  return make({
    symbols: [sym("voltage", 0, 0, [["InstName", "V1"], ["Value", "1"]]), sym("res", 0, 0, [["InstName", "R1"], ["Value", "1k"]])],
    wires: [wire(0, 16, 16, 16), wire(0, 96, 16, 96)],
    flags: [flag(0, 96, "0")],
    texts: [directive(".tran 1m")],
  });
}

describe("schematic diagnostics", () => {
  it("is quiet for a complete circuit", () => {
    expect(run(goodCircuit())).toEqual([]);
  });

  it("is quiet for an empty sheet", () => {
    expect(run(emptySchematic())).toEqual([]);
  });

  it("reports unconnected pins with the pin name and location", () => {
    const sch = goodCircuit();
    sch.wires = [wire(0, 16, 16, 16)];
    sch.flags = [flag(0, 96, "0")];
    const ps = run(sch).filter((p) => p.kind === "unconnected-pin");
    expect(ps).toHaveLength(1);
    expect(ps[0].message).toContain("R1");
    expect(ps[0].at).toEqual({ x: 16, y: 96 });
    expect(ps[0].severity).toBe("warning");
  });

  it("reports wire ends that touch nothing", () => {
    const sch = goodCircuit();
    sch.wires.push(wire(16, 16, 80, 16));
    const ps = run(sch);
    expect(kinds(ps)).toEqual(["dangling-wire"]);
    expect(ps[0].at).toEqual({ x: 80, y: 16 });
  });

  it("warns when there is no ground, unless the sheet has ports", () => {
    const sch = goodCircuit();
    sch.flags = [];
    expect(kinds(run(sch))).toEqual(["no-ground"]);
    sch.flags = [flag(0, 96, "a", "BiDir")];
    expect(kinds(run(sch))).toEqual([]);
  });

  it("reports missing symbols as errors", () => {
    const sch = goodCircuit();
    sch.symbols.push(sym("nosuchthing", 200, 200, [["InstName", "U1"]]));
    const ps = run(sch);
    expect(kinds(ps)).toEqual(["missing-symbol"]);
    expect(ps[0].severity).toBe("error");
  });

  it("reports duplicate instance names (case-insensitively)", () => {
    const sch = goodCircuit();
    sch.symbols[1].attrs = [["InstName", "v1"], ["Value", "1k"]];
    const ps = run(sch);
    expect(kinds(ps)).toEqual(["duplicate-name"]);
    expect(ps[0].ids).toHaveLength(2);
    expect(ps[0].severity).toBe("error");
  });

  describe("directives", () => {
    it("flags unknown dot commands with a suggestion", () => {
      const sch = goodCircuit();
      sch.texts = [directive(".tarn 1m")];
      const ps = run(sch);
      expect(kinds(ps)).toEqual(["no-analysis", "unknown-command"]);
      expect(ps.find((p) => p.kind === "unknown-command")!.message).toContain(".tran");
    });

    it("accepts aliases, abbreviations, comments and element lines", () => {
      const sch = goodCircuit();
      sch.texts = [directive(".tran 1m\n.inc foo.lib\n.opt numdgt=16\n.MEAS TRAN x MAX V(a)\n* note\n; note\nK1 L1 L2 1\n+ more")];
      expect(kinds(run(sch))).toEqual([]);
    });

    it("flags unknown .options names", () => {
      const sch = goodCircuit();
      sch.texts.push(directive(".options plotwinsiz=0 numdgt = 16 gmin=1e-12 ; trailing"));
      const ps = run(sch);
      expect(kinds(ps)).toEqual(["unknown-option"]);
      expect(ps[0].message).toContain("plotwinsize");
    });

    it("notes a missing or repeated analysis", () => {
      const sch = goodCircuit();
      sch.texts = [];
      expect(run(sch).map((p) => [p.kind, p.severity])).toEqual([["no-analysis", "info"]]);
      sch.texts = [directive(".tran 1m"), directive(".ac dec 10 1 1meg")];
      const ps = run(sch);
      expect(kinds(ps)).toEqual(["multiple-analyses"]);
      expect(ps[0].ids).toHaveLength(2);
    });

    it("parses option names", () => {
      expect(optionNames(" a=1 b = 2 c\t d=3 ; e=4")).toEqual(["a", "b", "c", "d"]);
    });
  });

  describe("models", () => {
    const withDiode = (value: string, texts: TextItem[] = [directive(".tran 1m")]) =>
      make({
        symbols: [sym("diode", 0, 0, [["InstName", "D1"], ["Value", value]])],
        wires: [],
        flags: [flag(16, 0, "0"), flag(16, 64, "0")],
        texts,
      });
    const db: ModelDb = { D: new Set(["1n4148"]), Q: new Set(), M: new Set(), J: new Set() };

    it("accepts default, library and .model names", () => {
      expect(run(withDiode("D"), { models: db })).toEqual([]);
      expect(run(withDiode("1N4148"), { models: db })).toEqual([]);
      expect(run(withDiode("DX", [directive(".tran 1m\n.model DX D(Is=1n)")]), { models: db })).toEqual([]);
    });

    it("warns about unknown models, softened by includes", () => {
      const ps = run(withDiode("1N9999"), { models: db });
      expect(ps.map((p) => [p.kind, p.severity])).toEqual([["missing-model", "warning"]]);
      const inc = run(withDiode("1N9999", [directive(".tran 1m\n.lib mymodels.lib")]), { models: db });
      expect(inc.map((p) => [p.kind, p.severity])).toEqual([["missing-model", "info"]]);
    });

    it("skips the check while the databases are unknown", () => {
      expect(run(withDiode("1N9999"))).toEqual([]);
    });

    it("maps two-letter prefixes", () => {
      expect(modelLetter(sym("npn", 0, 0, []), NPN)).toBe("Q");
      expect(modelLetter(sym("x", 0, 0, [["Prefix", "MP"]]), null)).toBe("M");
      expect(modelLetter(sym("res", 0, 0, [["InstName", "R1"]]), builtinSymbol("res"))).toBeNull();
      const sch = make({
        symbols: [sym("npn", 0, 0, [["InstName", "Q1"], ["Value", "2N0000"]])],
        flags: [flag(64, 0, "0"), flag(0, 48, "0"), flag(64, 96, "0")],
        texts: [directive(".op")],
      });
      expect(kinds(run(sch, { models: db }))).toEqual(["missing-model"]);
    });
  });

  describe("nets (engine connectivity)", () => {
    const netMap = (pinNets: [string, string[]][], netItems: [string, string[]][]): NetMap => ({
      itemNet: new Map(),
      pinNets: new Map(pinNets),
      pinNames: new Map(),
      elements: new Map(),
      netItems: new Map(netItems),
    });

    it("reports labels with no component and labels reaching one pin", () => {
      const sch = goodCircuit();
      const lone = flag(400, 400, "lonely");
      const one = flag(0, 16, "top");
      sch.flags.push(lone, one);
      const [v, r] = sch.symbols;
      const nets = netMap(
        [
          [v.id, ["top", "0"]],
          [r.id, ["", "0"]],
        ],
        [
          ["lonely", [lone.id]],
          ["top", [one.id, sch.wires[0].id]],
          ["0", [sch.flags[0].id]],
        ],
      );
      const ps = run(sch, { nets });
      expect(ps.map((p) => [p.kind, p.severity])).toEqual([
        ["floating-net", "warning"],
        ["single-pin-net", "info"],
      ]);
      expect(countBySeverity(ps)).toEqual({ error: 0, warning: 1, info: 1 });
    });

    it("doesn't flag a one-pin net that a formula reads", () => {
      // Vramp drives "top"; a B source or .meas reads it as V(top), which is a real use.
      const sch = goodCircuit();
      const one = flag(0, 16, "top");
      sch.flags.push(one);
      const [v, r] = sch.symbols;
      const nets = netMap(
        [
          [v.id, ["top", "0"]],
          [r.id, ["", "0"]],
        ],
        [
          ["top", [one.id, sch.wires[0].id]],
          ["0", [sch.flags[0].id]],
        ],
      );
      expect(kinds(run(sch, { nets }))).toEqual(["single-pin-net"]);
      sch.symbols.push(sym("bv", 200, 0, [["InstName", "B1"], ["Value", "V=0.5+0.5*tanh(200*(V(comp)-V(TOP)))"]]));
      expect(kinds(run(sch, { nets })).filter((k) => k === "single-pin-net")).toEqual([]);
    });

    it("ignores stale ids", () => {
      const sch = goodCircuit();
      expect(run(sch, { nets: netMap([], [["gone", ["f999"]]]) })).toEqual([]);
    });
  });
});

describe("run diagnostics", () => {
  it("link to the element's symbol and the directive's text, with hints", () => {
    const k = sym("res", 100, 100, [["InstName", "K3"]]);
    const d = directive(".meas tran x MAXX V(a)");
    const sch = make({ symbols: [k], texts: [d] });
    const ps = runProblems(
      [
        { severity: "error", code: "simulation", message: "setup error: K3: unknown inductor l9", element: "K3", line: 7, source: "K3 L1 L9 1" },
        { severity: "error", code: "meas-syntax", message: "unknown measurement MAXX", line: 9, source: ".meas tran x MAXX V(a)" },
        { severity: "warning", code: "simulation", message: "singular matrix: check node a", line: 3 },
      ],
      sch,
      buildScene(sch, lookup),
    );
    expect(ps[0].ids).toEqual([k.id]);
    expect(ps[0].at).not.toBeNull();
    expect(ps[0].message.startsWith("K3: unknown inductor l9")).toBe(true);
    expect(ps[0].message).toContain("doesn't match any element");
    expect(ps[1].ids).toEqual([d.id]);
    expect(ps[2].ids).toEqual([]);
    expect(ps[2].message).toContain("(netlist line 3)");
    expect(ps[2].message).toContain("no DC path to ground");
    expect(cleanRunMessage("setup error: X")).toBe("X");
    expect(runHint("no-analysis", "")).toContain("Configure Analysis");
  });
  it("match subcircuit instances by their X-prefixed name", () => {
    const u = sym("res", 0, 0, [["InstName", "U1"]]);
    const sch = make({ symbols: [u] });
    const ps = runProblems([{ severity: "error", code: "simulation", message: "x", element: "xu1:q3" }], sch, null);
    expect(ps[0].ids).toEqual([u.id]);
  });
});

describe("netsReadByFormulas", () => {
  it("collects V(a) and V(a,b) from values and directives, not comments", () => {
    const sch = make({
      symbols: [sym("bv", 0, 0, [["Value", "V=V(In)*v( a , b )+I(R1)+PV(x)"]])],
      texts: [directive(".meas tran pk MAX V(out)"), { ...directive("V(ignored)"), kind: "comment" }],
    });
    expect([...netsReadByFormulas(sch)].sort()).toEqual(["a", "b", "in", "out"]);
  });
});
