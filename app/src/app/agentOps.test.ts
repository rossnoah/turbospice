import { describe, expect, it } from "vitest";
import { emptySchematic, type Schematic, type SymbolInstance } from "../model/schematic";
import { agentKind, keepIds } from "./agentOps";

function sym(id: string, inst: string, x: number, value = "1k"): SymbolInstance {
  return { id, name: "res", x, y: 0, orient: "R0", windows: [], attrs: [["InstName", inst], ["Value", value]] };
}

function sch(patch: Partial<Schematic>): Schematic {
  return { ...emptySchematic(), ...patch };
}

describe("agent edits keep item ids", () => {
  it("keeps ids of unchanged and re-valued items, gives new ones to new items", () => {
    const prev = sch({
      wires: [{ id: "w1", x1: 0, y1: 0, x2: 16, y2: 0, ord: 0, raw: "WIRE 0 0 16 0" }],
      symbols: [sym("s1", "R1", 0)],
      flags: [{ id: "f1", x: 0, y: 0, name: "0" }],
    });
    // As parsed from the engine's text after "place R2" and "set R1 Value=2k".
    const next = sch({
      wires: [{ id: "n1", x1: 0, y1: 0, x2: 16, y2: 0, ord: 0, raw: "WIRE 0 0 16 0" }],
      symbols: [sym("n2", "R1", 0, "2k"), sym("n3", "R2", 64)],
      flags: [{ id: "n4", x: 0, y: 0, name: "0", ord: 1, raw: "FLAG 0 0 0" }],
    });
    const out = keepIds(prev, next);
    expect(out.wires.map((w) => w.id)).toEqual(["w1"]);
    expect(out.symbols.map((s) => s.id)).toEqual(["s1", "n3"]);
    expect(out.symbols[0].attrs).toEqual([["InstName", "R1"], ["Value", "2k"]]);
    // Provenance comes from the new text, not the old item.
    expect(out.flags[0]).toEqual({ id: "f1", x: 0, y: 0, name: "0", ord: 1, raw: "FLAG 0 0 0" });
  });

  it("matches duplicates one to one and drops ids of removed items", () => {
    const w = (id: string) => ({ id, x1: 0, y1: 0, x2: 0, y2: 32 });
    const prev = sch({ wires: [w("a"), w("b"), { id: "c", x1: 5, y1: 5, x2: 9, y2: 9 }] });
    const next = sch({ wires: [w("x"), w("y"), w("z")] });
    expect(keepIds(prev, next).wires.map((x) => x.id)).toEqual(["a", "b", "z"]);
  });

  it("maps app document kinds to session kinds", () => {
    expect(agentKind("schematic")).toBe("schematic");
    expect(agentKind("netlist")).toBe("netlist");
    expect(agentKind("waveform")).toBe("results");
    expect(agentKind("symbol")).toBe("other");
  });
});
