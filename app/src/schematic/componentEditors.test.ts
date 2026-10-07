import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { beforeAll, describe, expect, it } from "vitest";
import type { CmpPart } from "../bridge/engine";
import type { ScannedFile } from "../bridge/library";
import { includedFiles } from "../bridge/library";
import { fromRust, symbolFromRust, toRust } from "../model/interop";
import type { RsSchematic, RsSymbol } from "../model/rs";
import { emptySchematic, getAttr, type SymbolDef, type SymbolInstance } from "../model/schematic";
import { engineAvailable, rpc } from "../testing/engineRpc";
import { beadImpedance, describeValue, includedModelParts, partFromFields, phaseDotSymbol, pinPairs, stockFields } from "./ComponentEditors";
import { initialSubcktState, parseParams, setParam, subcktChanges, withAttrs } from "./instAttrs";
import { evalParamValue, paramEnv } from "./paramEval";

const repo = join(dirname(fileURLToPath(import.meta.url)), "../../..");

let available = false;
beforeAll(() => {
  available = engineAvailable();
}, 600_000);

describe("value fields", () => {
  it("accepts behavioural values without a warning", () => {
    const d = describeValue("R=V(a)*2", "Ω", "res", undefined, true);
    expect(d.badge).toBe("Behavioural");
    expect(d.warning).toBeNull();
    // ...and they are written as typed.
    const inst: SymbolInstance = { id: "r", name: "res", x: 0, y: 0, orient: "R0", windows: [], attrs: [["InstName", "R1"]] };
    expect(getAttr(withAttrs(inst, null, { Value: "R=V(a)*2" }), "Value")).toBe("R=V(a)*2");
  });
  it("warns that 1M on a resistor is milli and offers 1Meg", () => {
    const d = describeValue("1M", "Ω", "res");
    expect(d.hint).toBe("= 1 mΩ");
    expect(d.warning).toMatch(/milli/);
    expect(d.fix).toBe("1Meg");
  });
  it("evaluates {param} values and notes stepping", () => {
    const sch = emptySchematic();
    sch.texts.push({ id: "t", kind: "directive", text: ".param rl=2k c0=10n\n.step param rl list 1k 2k", x: 0, y: 0, just: "Left", size: 2 } as never);
    const env = paramEnv(sch);
    expect(evalParamValue("{rl*2}", env)).toMatchObject({ value: 4000, stepped: true });
    expect(evalParamValue("{c0/2}", env).value).toBeCloseTo(5e-9);
    expect(evalParamValue("{nope}", env).error).toMatch(/unknown/);
    expect(describeValue("{c0}", "F", "cap", env).hint).toBe("= 10 nF");
  });
});

describe("stock parts", () => {
  const cap: CmpPart = { name: "GRM1", mfg: "Murata", modelType: "", polarity: "", category: "X7R", values: { c: 1e-6, v: 25, rser: 0.01 }, model: null, user: false };
  it("writes a capacitor's values", () => {
    const s = stockFields("cap", cap);
    expect(s.value).toBe("1µ");
    expect(s.params.V).toBe("25");
    expect(s.info).toEqual({ mfg: "Murata", pn: "GRM1", type: "X7R" });
  });
  it("writes a resistor's values", () => {
    const s = stockFields("res", { ...cap, name: "", mfg: "E96 series", values: { r: 4990, power: 0.25, tol: 1 } });
    expect(s.value).toBe("4.99k");
    expect(s.params).toEqual({ tol: "1", pwr: "250m" });
  });
  it("records my own parts", () => {
    const p = partFromFields("ind", "My choke", "10u", parseParams("Ipk=2 Rser=20m"));
    expect(p?.values).toEqual({ l: 1e-5, ipk: 2, rser: 0.02 });
    expect(partFromFields("res", "x", "R=V(a)", parseParams(""))).toBeNull();
  });
  it("computes a bead's impedance", () => {
    // Pure inductor: |Z| = ωL
    expect(beadImpedance({ l: 1e-6 }, 1e6)).toBeCloseTo(2 * Math.PI, 6);
    // Rpar limits the peak.
    expect(beadImpedance({ l: 1e-3, rpar: 100 }, 1e9)).toBeLessThanOrEqual(100);
  });
  it("swaps ind and ind2 for the phase dot", () => {
    expect(phaseDotSymbol("ind", true)).toBe("ind2");
    expect(phaseDotSymbol("Misc\\ind2", false)).toBe("Misc\\ind");
    expect(phaseDotSymbol("res", true)).toBeNull();
  });
});

describe("included libraries", () => {
  const scanned: ScannedFile[] = [
    {
      file: "vendor.lib",
      path: "/x/vendor.lib",
      error: null,
      models: [{ name: "QX", modelType: "NPN", polarity: "N", text: ".model QX NPN" }],
      subckts: [{ name: "IRFZ", pins: ["D", "G", "S"], params: [], description: "" }],
    },
  ];
  it("lists models and subcircuits by file", () => {
    const rows = includedModelParts(scanned, ["NPN", "PNP"]);
    expect(rows.map((r) => [r.name, r.mfg, r.modelType])).toEqual([
      ["QX", "vendor.lib", "NPN"],
      ["IRFZ", "vendor.lib", "SUBCKT"],
    ]);
  });
  it("pairs symbol pins with subcircuit pins in SpiceOrder", () => {
    const def: SymbolDef = { name: "nmos", type: "CELL", shapes: [], texts: [], windows: [], attrs: [], pins: [
      { x: 0, y: 0, just: "", offset: 0, name: "G", order: 2 },
      { x: 0, y: 0, just: "", offset: 0, name: "D", order: 1 },
      { x: 0, y: 0, just: "", offset: 0, name: "S", order: 3 },
    ] };
    expect(pinPairs(def, scanned[0].subckts[0])).toEqual([
      { sym: "D", sub: "D" },
      { sym: "G", sub: "G" },
      { sym: "S", sub: "S" },
    ]);
  });
  it("finds .lib and .inc directives", () => {
    const sch = emptySchematic();
    sch.texts.push({ id: "t", kind: "directive", text: '.lib "my parts.lib"\n.inc models.inc\n.LIB "MY parts.lib"', x: 0, y: 0, just: "Left", size: 2 } as never);
    expect(includedFiles(sch)).toEqual(["my parts.lib", "models.inc"]);
  });
});

describe("UniversalOpAmp2 round trip through the .asc", () => {
  it("writes an edited GBW to the instance's Value2", () => {
    if (!available) return;
    const asc = ["Version 4", "SHEET 1 880 680", "SYMBOL OpAmps\\UniversalOpAmp2 160 96 R0", "SYMATTR InstName U1", ""].join("\n");
    const symPath = join(repo, "library/sym/OpAmps/UniversalOpAmp2.asy");
    const [doc, symDoc] = rpc([
      ["schematic_parse", { text: asc }],
      ["symbol_read", { path: symPath }],
    ]) as [RsSchematic, RsSymbol];
    const sch = fromRust(doc);
    const def = symbolFromRust(symDoc, "OpAmps\\UniversalOpAmp2", symPath);
    const inst = sch.symbols[0];
    const s = initialSubcktState(inst, def);
    expect(s.rule).toBe("modelfile");
    expect(s.name).toBe("level2");
    const next = { ...s, tables: { ...s.tables, Value2: setParam(s.tables.Value2, "GBW", "5Meg") } };
    const edited = { ...sch, symbols: [{ ...inst, attrs: withAttrs(inst, def, subcktChanges(inst, def, next)) }] };
    const text = rpc([["schematic_text", { schematic: toRust(edited).doc }]])[0] as string;
    expect(text).toContain("SYMATTR Value2 Avol=1Meg GBW=5Meg Slew=10Meg");
    expect(text).not.toContain("SYMATTR SpiceLine ");
    // And it reads back.
    const again = fromRust(rpc([["schematic_parse", { text }]])[0] as RsSchematic);
    expect(initialSubcktState(again.symbols[0], def).tables.Value2.params).toContainEqual(["GBW", "5Meg"]);
  });
});
