import { describe, expect, it } from "vitest";
import type { SymbolDef, SymbolInstance } from "../model/schematic";
import { applySourceEdit, sourcePreviewLine, writtenSourceAttrs } from "./SourceDialog";
import { parseSourceSpec } from "./sources";

const def = (value: string): SymbolDef => ({ name: "voltage", type: "CELL", shapes: [], texts: [], windows: [], attrs: [["Value", value]], pins: [] });
const fresh = (name: string): SymbolInstance => ({ id: "v", name: "voltage", x: 0, y: 0, orient: "R0", windows: [], attrs: [["InstName", name]] });
const vis = { Value: true, Value2: false, SpiceLine: false };

describe("source dialog preview", () => {
  it("shows the placeholder token a fresh source keeps when OK changes nothing", () => {
    for (const [name, token] of [
      ["V1", "V"],
      ["I1", "I"],
    ]) {
      const inst = fresh(name);
      const d = def(token);
      const initial = parseSourceSpec(token);
      const w = writtenSourceAttrs(inst, d, initial, initial);
      expect(sourcePreviewLine(name, w)).toBe(`${name} n+ n- ${token}`);
      // ...which is what OK leaves on the part (no attribute is touched).
      expect(applySourceEdit(inst, d, initial, initial, vis).attrs).toEqual(inst.attrs);
    }
  });

  it("shows the formatted spec once the user edits it", () => {
    const inst = fresh("V1");
    const initial = parseSourceSpec("V");
    const spec = { ...initial, dc: "5" };
    expect(sourcePreviewLine("V1", writtenSourceAttrs(inst, def("V"), initial, spec))).toBe("V1 n+ n- 5");
    expect(applySourceEdit(inst, def("V"), initial, spec, vis).attrs).toContainEqual(["Value", "5"]);
  });
});
