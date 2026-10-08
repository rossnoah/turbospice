import { describe, expect, it } from "vitest";
import { LABELS, categoryOf, compareTiles, tileLabel } from "./partCategories";

describe("Components panel categories", () => {
  it("puts loads with the sources", () => {
    expect(categoryOf("", "load")).toBe("Sources");
    expect(categoryOf("", "load2")).toBe("Sources");
    expect(categoryOf("", "res")).toBe("Passives");
    expect(categoryOf("OpAmps", "opamp2")).toBe("Op amps");
  });
  it("gives well-known symbols friendly names", () => {
    expect(tileLabel("res")).toBe("Resistor");
    expect(tileLabel("ind2")).toBe("Inductor (dot)");
    // The second bead symbol: "(alt)" like res2, with no claim about how it looks.
    expect(tileLabel("ferritebead2")).toBe("Bead (alt)");
    expect(tileLabel("LT1001")).toBe("LT1001");
  });
  it("orders tiles in the curated order, then by name", () => {
    const tiles = ["ind", "zzz", "cap", "res2", "res", "aaa", "polcap"];
    expect([...tiles].sort(compareTiles)).toEqual(["res", "res2", "cap", "polcap", "ind", "aaa", "zzz"]);
  });
  it("never shows two tiles that read the same once truncated", () => {
    // Tile captions are cut to about 11 characters plus an ellipsis.
    const labels = Object.values(LABELS);
    for (const a of labels) {
      if (a.length <= 12) continue;
      const head = a.slice(0, 11);
      const clash = labels.filter((b) => b !== a && b.startsWith(head));
      expect(clash, `"${a}" truncates like ${clash.join(", ")}`).toEqual([]);
    }
    expect(new Set(labels).size).toBe(labels.length);
  });
});
