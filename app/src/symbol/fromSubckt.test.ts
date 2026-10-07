/**
 * Create Symbol from a `.subckt` (P0-02) and unsaved sheets in runs (P0-03),
 * through the real engine: list the library's subcircuits, generate the
 * symbol, place it on a schematic and simulate `.op`; then run a hierarchical
 * schematic with an unsaved edit of its child sheet passed as an overlay.
 */
import { copyFileSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { beforeAll, describe, expect, it } from "vitest";
import type { SubcktInfo } from "../bridge/netlistTools";
import { parseRaw } from "../temp/raw";
import { engineAvailable, rpc } from "../testing/engineRpc";
import { paramsLine, subcktSymbol, subcktSymbolDoc, symbolFileName } from "./fromSubckt";

const fixtures = join(dirname(fileURLToPath(import.meta.url)), "../../fixtures");
let available = false;
beforeAll(() => {
  available = engineAvailable();
}, 600_000);

interface RunResult {
  ok: boolean;
  status: string;
  error: string | null;
  rawPath: string | null;
  opRawPath: string | null;
  diagnostics: { message: string }[];
}

function opValue(raw: string, name: string): number {
  const ds = parseRaw(new Uint8Array(readFileSync(raw)));
  const i = ds.variables.findIndex((v) => v.name.toLowerCase() === name.toLowerCase());
  if (i < 0) throw new Error(`${name} not in ${ds.variables.map((v) => v.name).join(", ")}`);
  return ds.runs[0].re[i][0];
}

const OPA: SubcktInfo = {
  name: "OPA_TEST",
  ports: ["inp", "inn", "out", "vcc", "vee"],
  params: [
    { name: "gbw", default: "1Meg" },
    { name: "avol", default: "1e5" },
  ],
  line: 6,
  description: "OPA_TEST: generic op amp",
};

describe("Create Symbol for a subcircuit", () => {
  it("generates X-prefix attributes and one pin per port in order", () => {
    const doc = subcktSymbolDoc(OPA, "vendor_opamp.lib");
    expect(doc.symbol?.type).toBe("CELL");
    expect(doc.symbol?.attrs.map((a) => [a.key, a.value])).toEqual([
      ["Prefix", "X"],
      ["Value", "OPA_TEST"],
      ["SpiceLine", "gbw=1Meg avol=1e5"],
      ["ModelFile", "vendor_opamp.lib"],
      ["Description", "OPA_TEST: generic op amp"],
    ]);
    const pins = doc.flags.map((f) => [f.name, f.pin?.order, f.pin?.just]);
    expect(pins).toEqual([
      ["inp", 1, "LEFT"],
      ["inn", 2, "LEFT"],
      ["out", 3, "LEFT"],
      ["vcc", 4, "RIGHT"],
      ["vee", 5, "RIGHT"],
    ]);
    // Pins on the 16-unit grid, on the box edges.
    for (const f of doc.flags) expect([f.x % 16, f.y % 16]).toEqual([0, 0]);
    expect(paramsLine({ params: [] })).toBe("");
    expect(symbolFileName("my part<1>")).toBe("my_part_1_.asy");
  });

  it("lists a library's subcircuits, and the symbol simulates against it", () => {
    if (!available) return;
    const dir = mkdtempSync(join(tmpdir(), "tspice-createsym-"));
    copyFileSync(join(fixtures, "vendor_opamp.lib"), join(dir, "vendor_opamp.lib"));
    const [list] = rpc([["netlist_subckts", { path: join(dir, "vendor_opamp.lib") }]]) as [SubcktInfo[]];
    expect(list.map((s) => [s.name, s.ports])).toEqual([
      ["OPA_TEST", ["inp", "inn", "out", "vcc", "vee"]],
      ["DIODE_PAIR", ["a", "k"]],
    ]);
    const opa = list[0];
    expect(opa.params.map((p) => `${p.name}=${p.default}`)).toEqual(["gbw=1Meg", "avol=1e5"]);
    const [asyText] = rpc([["symbol_text", { symbol: subcktSymbol(opa, "vendor_opamp.lib") }]]) as [string];
    expect(asyText).toContain("SYMATTR Prefix X");
    expect(asyText).toContain("SYMATTR ModelFile vendor_opamp.lib");
    expect(asyText.match(/PINATTR SpiceOrder \d/g)).toEqual(["PINATTR SpiceOrder 1", "PINATTR SpiceOrder 2", "PINATTR SpiceOrder 3", "PINATTR SpiceOrder 4", "PINATTR SpiceOrder 5"]);
    writeFileSync(join(dir, "OPA_TEST.asy"), asyText);

    // A follower: V1 drives inp; out is tied back to inn; supplies from labels.
    // Generated pins (instance at 160,0): inp (160,32) inn (160,64) out (160,96), vcc (w,32) vee (w,64).
    const doc = subcktSymbolDoc(opa, "vendor_opamp.lib");
    const vcc = doc.flags.find((f) => f.name === "vcc")!;
    const vee = doc.flags.find((f) => f.name === "vee")!;
    const sch = [
      "Version 4",
      "SHEET 1 880 680",
      "FLAG 0 16 in",
      "FLAG 0 96 0",
      "FLAG 160 32 in",
      "FLAG 160 64 out",
      "FLAG 160 96 out",
      `FLAG ${160 + vcc.x} ${vcc.y} in`,
      `FLAG ${160 + vee.x} ${vee.y} 0`,
      "SYMBOL voltage 0 0 R0",
      "SYMATTR InstName V1",
      "SYMATTR Value 1",
      "SYMBOL OPA_TEST 160 0 R0",
      "SYMATTR InstName U1",
      "TEXT 0 200 Left 2 !.op",
      "",
    ].join("\n");
    const path = join(dir, "follower.asc");
    writeFileSync(path, sch);
    const [nl] = rpc([["schematic_netlist", { path, schematic: rpc([["schematic_parse", { text: sch }]])[0], searchPaths: [] }]]) as [{ text: string }];
    expect(nl.text).toMatch(/X§U1 in out out in 0 OPA_TEST gbw=1Meg avol=1e5/);
    expect(nl.text).toContain(".lib vendor_opamp.lib");
    const [res] = rpc([["sim_run", { path, text: sch, searchPaths: [] }]]) as [RunResult];
    expect(res.status, res.error ?? JSON.stringify(res.diagnostics)).toBe("ok");
    const v = opValue(res.opRawPath ?? res.rawPath!, "V(out)");
    expect(v).toBeGreaterThan(0.99);
    expect(v).toBeLessThan(1.0);
  });
});

describe("unsaved sheets in a run", () => {
  it("netlists a child sheet from its overlay instead of the file", () => {
    if (!available) return;
    const dir = mkdtempSync(join(tmpdir(), "tspice-overlay-"));
    for (const f of ["hier_top.asc", "hier_div.asc", "hier_div.asy"]) copyFileSync(join(fixtures, f), join(dir, f));
    const top = join(dir, "hier_top.asc");
    const text = readFileSync(top, "utf8");
    const [saved] = rpc([["sim_run", { path: top, text, searchPaths: [] }]]) as [RunResult];
    expect(saved.status).toBe("ok");
    // 5 V across Rtop=1k over R2=2k.
    expect(opValue(saved.opRawPath ?? saved.rawPath!, "V(vout)")).toBeCloseTo(10 / 3, 6);
    // Edit the child (R2 2k -> 1k) without saving it.
    const child = readFileSync(join(dir, "hier_div.asc"), "utf8").replace("SYMATTR Value 2k", "SYMATTR Value 1k");
    const [edited] = rpc([["sim_run", { path: top, text, overlays: { [join(dir, "hier_div.asc")]: child }, searchPaths: [] }]]) as [RunResult];
    expect(edited.status).toBe("ok");
    expect(opValue(edited.opRawPath ?? edited.rawPath!, "V(vout)")).toBeCloseTo(2.5, 6);
    expect(readFileSync(join(dir, "hier_div.asc"), "utf8")).toContain("SYMATTR Value 2k");
  });
});
