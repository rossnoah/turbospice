/**
 * Hierarchy and symbol checks: block-port rules, Update Symbol from Sheet
 * Ports, symbol validation, the netlist-line preview, the line style of new
 * shapes, sheets generated for symbols and the run-overlay collection.
 */
import { describe, expect, it } from "vitest";
import { collectRunOverlays, registerOverlayProvider } from "../bridge/netlistTools";
import { emptySymbolDoc } from "../model/interop";
import { emptySchematic, type Flag, type Schematic } from "../model/schematic";
import { blockProblems, sheetFacts, sheetProblems } from "../schematic/hierDiagnostics";
import { DocController } from "../workspace/types";
import { applyLineStyle } from "./controller";
import { generateBlockSymbol, syncSymbolPins } from "./generate";
import { sheetForSymbol } from "./hierarchy";
import { netlistLinePreview } from "./netlistPreview";
import { symbolProblems } from "./symbolChecks";
import { symbolModeHint } from "./symbolHints";
import type { ModeInfo } from "../schematic/editor";

const flag = (name: string, x: number, y: number, iopin?: Flag["iopin"]): Flag => ({ id: `f${name}${x}${y}`, x, y, name, iopin });

function sheet(...flags: Flag[]): Schematic {
  return { ...emptySchematic(), flags };
}

function symbolWith(pins: { name: string; x: number; y: number; order: number; just?: string }[], attrs: [string, string][] = [], type: "CELL" | "BLOCK" = "BLOCK"): Schematic {
  const s = emptySymbolDoc(type);
  s.shapes.push({ id: "rect", type: "RECTANGLE", width: "Normal", pts: [0, 0, 96, 64] });
  s.flags = pins.map((p) => ({ id: `p${p.name}`, x: p.x, y: p.y, name: p.name, pin: { just: p.just ?? (p.x === 0 ? "LEFT" : "RIGHT"), offset: 8, order: p.order } }));
  s.symbol!.attrs = attrs.map(([key, value]) => ({ key, value }));
  return s;
}

const block = { id: "b1", instName: "X1", symbolName: "div", pins: ["in", "out"], at: { x: 0, y: 0 } };

describe("block port rules", () => {
  it("accepts matching pins and ports", () => {
    const f = sheetFacts(sheet(flag("in", 0, 0, "In"), flag("out", 64, 0, "Out"), flag("0", 0, 64)));
    expect(f.ports).toEqual(["in", "out"]);
    expect(blockProblems(block, f)).toEqual([]);
  });

  it("flags a pin without a net in the sheet", () => {
    const p = blockProblems(block, sheetFacts(sheet(flag("in", 0, 0, "In"))));
    expect(p.map((x) => [x.severity, x.message])).toEqual([["error", "Block X1: pin out has no net of that name in div.asc, so it is not connected."]]);
  });

  it("flags a port without a pin (a plain net label of the same name counts as connected)", () => {
    const p = blockProblems(block, sheetFacts(sheet(flag("in", 0, 0, "In"), flag("out", 64, 0), flag("en", 0, 32, "In"))));
    expect(p.map((x) => [x.severity, x.message])).toEqual([["warning", "Block X1: port en of div.asc has no pin on the symbol."]]);
  });

  it("flags a missing sheet and a name with spaces", () => {
    expect(blockProblems(block, "missing").map((x) => x.key)).toEqual(["hier:nosheet:b1"]);
    expect(blockProblems({ ...block, symbolName: "my div" }, undefined).map((x) => x.severity)).toEqual(["error"]);
    // Still loading: no sheet checks yet.
    expect(blockProblems(block, undefined)).toEqual([]);
  });

  it("checks a sheet against its own block symbol, offering the fix", () => {
    const fix = { label: "Update symbol", run: () => undefined };
    const p = sheetProblems("div", sheet(flag("in", 0, 0, "In"), flag("en", 0, 32, "In")), ["in", "out"], fix);
    expect(p.map((x) => x.message)).toEqual(["div.asy has pin out, but this sheet has no net named out.", "Port en has no pin on div.asy."]);
    expect(p.every((x) => x.fix === fix)).toBe(true);
  });
});

describe("Update Symbol from Sheet Ports", () => {
  it("keeps existing pins and the drawing, removes stale pins and adds new ones", () => {
    const sym = symbolWith([
      { name: "in", x: 0, y: 32, order: 1 },
      { name: "old", x: 0, y: 48, order: 2 },
      { name: "out", x: 96, y: 32, order: 3 },
    ]);
    const sh = sheet(flag("in", 0, 0, "In"), flag("out", 64, 0, "Out"), flag("en", 0, 64, "In"), flag("flt", 64, 64, "Out"));
    const next = syncSymbolPins(sym, sh);
    const pins = next.flags.map((f) => [f.name, f.x, f.y, f.pin?.order]);
    expect(pins).toEqual([
      ["in", 0, 32, 1],
      ["out", 96, 32, 2],
      ["en", 0, 64, 3],
      ["flt", 96, 64, 4],
    ]);
    // Same pin objects for the kept pins' geometry; the rectangle grew to fit the new pins.
    expect(next.shapes[0].pts).toEqual([0, 0, 96, 96]);
    expect(syncSymbolPins(next, sh)).toBe(next);
  });

  it("matches the generated symbol for a fresh sheet", () => {
    const sh = sheet(flag("a", 0, 0, "In"), flag("y", 64, 0, "Out"));
    expect(generateBlockSymbol(sh, "g").items.filter((i) => i.type === "pin")).toHaveLength(2);
  });
});

describe("symbol validation", () => {
  const kinds = (s: Schematic) => symbolProblems(s).map((p) => p.key.replace(/:p\w+$/, ""));

  it("passes a good resistor symbol", () => {
    expect(
      symbolProblems(
        symbolWith(
          [
            { name: "A", x: 16, y: 16, order: 1, just: "NONE" },
            { name: "B", x: 16, y: 96, order: 2, just: "NONE" },
          ],
          [["Prefix", "R"]],
          "CELL",
        ),
      ),
    ).toEqual([]);
  });

  it("checks the pin count for the prefix", () => {
    expect(kinds(symbolWith([{ name: "A", x: 16, y: 16, order: 1 }], [["Prefix", "R"]], "CELL"))).toEqual(["sym:pin-count"]);
  });

  it("flags off-grid pins, duplicate names and positions, and gaps", () => {
    const s = symbolWith(
      [
        { name: "A", x: 0, y: 8, order: 1 },
        { name: "a", x: 0, y: 32, order: 1 },
        { name: "C", x: 96, y: 32, order: 4 },
      ],
      [
        ["Prefix", "X"],
        ["Value", "sub"],
      ],
      "CELL",
    );
    expect(kinds(s).sort()).toEqual(["sym:duporder:1", "sym:dupname:a", "sym:gaps", "sym:grid"].sort());
  });

  it("flags a block with attributes, a part without a prefix, and X without a subcircuit", () => {
    expect(kinds(symbolWith([{ name: "in", x: 0, y: 32, order: 1 }], [["Value", "x"]], "BLOCK"))).toEqual(["sym:block-attrs"]);
    expect(kinds(symbolWith([{ name: "in", x: 0, y: 32, order: 1 }], [], "CELL"))).toEqual(["sym:no-prefix"]);
    expect(kinds(symbolWith([{ name: "in", x: 0, y: 32, order: 1 }], [["Prefix", "X"]], "CELL"))).toEqual(["sym:no-subckt"]);
    // A box-shaped library subcircuit (BLOCK with Prefix X and a name) is fine.
    expect(
      kinds(
        symbolWith(
          [{ name: "in", x: 0, y: 32, order: 1 }],
          [
            ["Prefix", "X"],
            ["Value", "amp"],
          ],
          "BLOCK",
        ),
      ),
    ).toEqual([]);
  });
});

describe("netlist line preview", () => {
  it("writes the fields like the netlister", () => {
    const attrs = (o: Record<string, string>) => Object.entries(o).map(([key, value]) => ({ key, value }));
    expect(netlistLinePreview({ type: "CELL", attrs: attrs({ Prefix: "X", Value: "OPA", SpiceLine: "gbw=1Meg", ModelFile: "v.lib" }), pins: ["a", "b"] })).toEqual({
      line: "X§X1 N(a) N(b) OPA gbw=1Meg",
      lib: ".lib v.lib",
    });
    expect(netlistLinePreview({ type: "CELL", attrs: attrs({ Prefix: "R", Value: "1k" }), pins: ["A", "B"] }).line).toBe("R1 N(A) N(B) 1k");
    // Value2 names the part: Value is display-only.
    expect(netlistLinePreview({ type: "CELL", attrs: attrs({ Prefix: "X", Value: "amp", Value2: "amp gain=2" }), pins: ["i"] }).line).toBe("X§X1 N(i) amp gain=2");
    expect(netlistLinePreview({ type: "BLOCK", attrs: [], pins: ["in"], name: "div" }).line).toBe("X§X1 N(in) div");
  });
});

describe("symbol editor helpers", () => {
  it("styles only newly drawn shapes", () => {
    const prev = emptySymbolDoc();
    prev.shapes.push({ id: "old", type: "LINE", width: "Normal", pts: [0, 0, 16, 0] });
    const next = { ...prev, shapes: [...prev.shapes, { id: "new", type: "LINE" as const, width: "Normal", pts: [0, 16, 16, 16] }] };
    const out = applyLineStyle(prev, next, { style: 1, width: "Wide" });
    expect(out.shapes.map((s) => [s.id, s.style, s.width])).toEqual([
      ["old", undefined, "Normal"],
      ["new", 1, "Wide"],
    ]);
    expect(applyLineStyle(prev, next, { style: 0, width: "Normal" })).toBe(next);
  });

  it("creates a sheet with a port per pin", () => {
    const s = sheetForSymbol(
      symbolWith([
        { name: "in", x: 0, y: 32, order: 1 },
        { name: "out", x: 96, y: 32, order: 2 },
      ]),
    );
    expect(s.flags.map((f) => [f.name, f.iopin])).toEqual([
      ["in", "In"],
      ["out", "Out"],
    ]);
  });
});

describe("run overlays", () => {
  class FakeDoc extends DocController {
    readonly kind = "schematic" as const;
    readonly context = "schematic" as const;
    constructor(
      path: string | null,
      private dirty: boolean,
      readonly body: string,
    ) {
      super(path);
    }
    title() {
      return this.path ?? "draft";
    }
    isDirty() {
      return this.dirty;
    }
  }

  it("collects modified, saved-before sheets except the one being run", async () => {
    registerOverlayProvider((d) => (d instanceof FakeDoc ? { doc: d, text: async () => d.body } : null));
    const top = new FakeDoc("/p/top.asc", true, "top");
    const child = new FakeDoc("/p/child.asc", true, "child edited");
    const clean = new FakeDoc("/p/clean.asc", false, "clean");
    const draft = new FakeDoc(null, true, "draft");
    expect(await collectRunOverlays([top, child, clean, draft], top)).toEqual({ "/p/child.asc": "child edited" });
  });
});

describe("symbol editor mode hints", () => {
  const info = (over: Partial<ModeInfo>): ModeInfo => ({ kind: "none", label: "", floating: false, started: false, ...over });
  const key = (c: string) => (c === "sym.addPin" ? "P" : "");

  it("talks about pins and shapes, not wires and probing", () => {
    const h = symbolModeHint(info({}), key, false);
    expect(h.mode).toBe("Select");
    expect(h.hint).toContain("P add a pin");
    expect(h.hint).not.toMatch(/wire|probe|plot/i);
  });

  it("names what is being placed", () => {
    expect(symbolModeHint(info({ kind: "place", place: "flag", placeName: "inp" }), key, false).mode).toBe("Place pin inp");
    expect(symbolModeHint(info({ kind: "place", place: "text" }), key, true).mode).toBe("Place attribute window");
    expect(symbolModeHint(info({ kind: "place", place: "text" }), key, false).mode).toBe("Place text");
    expect(symbolModeHint(info({ kind: "draw", shape: "LINE" }), key, false).hint).toContain("Ctrl for off-grid");
  });
});
