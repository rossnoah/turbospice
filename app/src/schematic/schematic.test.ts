import { describe, expect, it } from "vitest";
import { emptySchematic, getAttr, ORIENTS, type Schematic, type SymbolInstance } from "../model/schematic";
import { builtinSymbol } from "./builtinSymbols";
import { computeConnectivity } from "./connectivity";
import { justKeyword, matApply, mirrorOrient, ORIENT_MAT, parseJust, placeText, rotateOrient, toWorld } from "./geometry";
import { History } from "./history";
import { addWires, applyXform, nextInstName, selectionOf } from "./ops";

describe("orientation transforms (asc.md §5)", () => {
  const table: Record<string, [number, number]> = {
    R0: [1, 2],
    R90: [-2, 1],
    R180: [-1, -2],
    R270: [2, -1],
    M0: [-1, 2],
    M90: [2, 1],
    M180: [1, -2],
    M270: [-2, -1],
  };
  it.each(ORIENTS)("%s matches the table", (o) => {
    const p = matApply(ORIENT_MAT[o], 1, 2);
    expect([p.x, p.y]).toEqual(table[o]);
  });
  it("rotate is clockwise and four rotations are identity", () => {
    expect(rotateOrient("R0")).toBe("R90");
    let o = rotateOrient("M0");
    for (let i = 0; i < 3; i++) o = rotateOrient(o);
    expect(o).toBe("M0");
    expect(mirrorOrient("R0")).toBe("M0");
    expect(mirrorOrient(mirrorOrient("R90"))).toBe("R90");
  });
  it("places res pins at R90", () => {
    expect(toWorld({ x: 448, y: 240 }, "R90", 16, 16)).toEqual({ x: 432, y: 256 });
  });
});

describe("window justification under orientation", () => {
  it("res R90 VBottom/VTop windows read horizontally above/below", () => {
    const a = placeText({ x: 0, y: 0 }, "R90", 0, 56, parseJust("VBottom"));
    expect(a).toEqual({ x: -56, y: 0, vertical: false, h: "center", v: "bottom" });
    const b = placeText({ x: 0, y: 0 }, "R90", 32, 56, parseJust("VTop"));
    expect(b).toMatchObject({ x: -56, y: 32, vertical: false, h: "center", v: "top" });
  });
  it("Left becomes Right when rotated 180 or mirrored", () => {
    expect(placeText({ x: 0, y: 0 }, "R180", 24, 16, parseJust("Left"))).toMatchObject({ x: -24, y: -16, vertical: false, h: "end" });
    expect(placeText({ x: 0, y: 0 }, "M0", 24, 16, parseJust("Left"))).toMatchObject({ x: -24, h: "end" });
  });
  it("Left at R90 becomes vertical text", () => {
    expect(placeText({ x: 0, y: 0 }, "R90", 36, 40, parseJust("Left"))).toMatchObject({ vertical: true, h: "end" });
  });
  // Same rule as tspice-schematic's `Justification::transformed`: the text
  // keeps extending away from its anchor in the rotated direction, but always
  // reads left-to-right or bottom-to-top.
  const table: Record<string, Record<string, string>> = {
    Left: { R0: "Left", R90: "VRight", R180: "Right", R270: "VLeft", M0: "Right", M90: "VRight", M180: "Left", M270: "VLeft" },
    Top: { R0: "Top", R90: "VBottom", R180: "Bottom", R270: "VTop", M0: "Top", M90: "VTop", M180: "Bottom", M270: "VBottom" },
    VBottom: { R0: "VBottom", R90: "Bottom", R180: "VTop", R270: "Top", M0: "VTop", M90: "Bottom", M180: "VBottom", M270: "Top" },
    Center: { R0: "Center", R90: "VCenter", R180: "Center", R270: "VCenter", M0: "Center", M90: "VCenter", M180: "Center", M270: "VCenter" },
  };
  for (const [just, row] of Object.entries(table)) {
    it.each(ORIENTS)(`${just} under %s`, (o) => {
      expect(justKeyword(placeText({ x: 0, y: 0 }, o, 0, 0, parseJust(just)))).toBe(row[o]);
    });
  }
  it("decodes two-letter prefixes and hidden", () => {
    expect(parseJust("left").h).toBe("start");
    expect(parseJust("Invisible").hidden).toBe(true);
    expect(parseJust("Top").v).toBe("top");
  });
});

const res = builtinSymbol("res")!;
const pinsOf = (inst: SymbolInstance) => res.pins.map((p) => toWorld(inst, inst.orient, p.x, p.y));
const R = (id: string, x: number, y: number, name = "R1"): SymbolInstance => ({ id, name: "res", x, y, orient: "R0", windows: [], attrs: [["InstName", name]] });

describe("connectivity", () => {
  it("finds T-junctions and unconnected pins", () => {
    const wires = [
      { id: "a", x1: 0, y1: 0, x2: 64, y2: 0 },
      { id: "b", x1: 32, y1: 0, x2: 32, y2: 32 },
      { id: "c", x1: 64, y1: 0, x2: 64, y2: 32 },
    ];
    const c = computeConnectivity(wires, [{ x: 64, y: 32 }, { x: 200, y: 200 }], []);
    expect(c.junctions).toEqual([{ x: 32, y: 0 }]);
    expect(c.unconnectedPins).toEqual([{ x: 200, y: 200 }]);
  });
  it("three wire ends meeting make a junction", () => {
    const w = (id: string, x: number, y: number) => ({ id, x1: 0, y1: 0, x2: x, y2: y });
    expect(computeConnectivity([w("a", 16, 0), w("b", -16, 0), w("c", 0, 16)], [], []).junctions).toHaveLength(1);
  });
});

describe("instance numbering", () => {
  it("uses the lowest free number for a prefix", () => {
    const s: Schematic = { ...emptySchematic(), symbols: [R("1", 0, 0, "R1"), R("2", 0, 0, "R3"), R("3", 0, 0, "C2")] };
    expect(nextInstName(s, "R")).toBe("R2");
    expect(nextInstName(s, "C")).toBe("C1");
    expect(nextInstName(s, "L")).toBe("L1");
  });
});

describe("history", () => {
  it("undo/redo and dirty tracking", () => {
    const h = new History(1);
    expect(h.isDirty()).toBe(false);
    h.push(2);
    h.push(3);
    expect(h.isDirty()).toBe(true);
    h.undo();
    expect(h.present).toBe(2);
    h.redo();
    expect(h.present).toBe(3);
    h.markSaved();
    h.undo();
    expect(h.isDirty()).toBe(true);
    h.redo();
    expect(h.isDirty()).toBe(false);
    h.undo();
    h.push(9);
    expect(h.canRedo()).toBe(false);
  });

  it("labels follow their step through undo and redo", () => {
    const h = new History(0);
    h.push(1);
    h.push(2, "Agent: place R1");
    expect(h.undoLabel()).toBe("Agent: place R1");
    h.undo();
    expect(h.undoLabel()).toBe("");
    expect(h.redoLabel()).toBe("Agent: place R1");
    h.redo();
    expect(h.undoLabel()).toBe("Agent: place R1");
    h.setLimit(1);
    h.undo();
    expect(h.canUndo()).toBe(false);
    expect(h.redoLabel()).toBe("Agent: place R1");
  });
});

describe("move and drag", () => {
  const base: Schematic = {
    ...emptySchematic(),
    symbols: [R("s1", 0, 0)],
    wires: [{ id: "w1", x1: 16, y1: 96, x2: 16, y2: 160 }],
    flags: [{ id: "f1", x: 16, y: 16, name: "0" }],
  };
  const xf = { pivot: { x: 0, y: 0 }, mat: [1, 0, 0, 1] as const, dx: 32, dy: 0 };
  it("drag stretches attached wires and carries flags on pins", () => {
    const out = applyXform(base, selectionOf("s1"), xf, { stretch: true, pinsOf });
    expect(out.symbols[0]).toMatchObject({ x: 32, y: 0 });
    expect(out.wires[0]).toMatchObject({ x1: 48, y1: 96, x2: 16, y2: 160 });
    expect(out.flags[0]).toMatchObject({ x: 48, y: 16 });
    expect(base.symbols[0].x).toBe(0);
  });
  it("move leaves wires alone", () => {
    const out = applyXform(base, selectionOf("s1"), xf, { stretch: false, pinsOf });
    expect(out.wires[0]).toMatchObject({ x1: 16, y1: 96 });
  });
  it("rotating composes the orientation", () => {
    const out = applyXform(base, selectionOf("s1"), { ...xf, mat: ORIENT_MAT.R90, dx: 0 }, { stretch: false, pinsOf });
    expect(out.symbols[0].orient).toBe("R90");
  });
});

describe("addWires", () => {
  it("splits an existing wire at a T and cuts wires through a part", () => {
    const s: Schematic = { ...emptySchematic(), wires: [{ id: "w", x1: 0, y1: 0, x2: 64, y2: 0 }], symbols: [R("s", 100, 0)] };
    const t = addWires(s, [[{ x: 32, y: 0 }, { x: 32, y: 64 }]], pinsOf);
    expect(t.wires).toHaveLength(3);
    const through = addWires(s, [[{ x: 116, y: -16 }, { x: 116, y: 128 }]], pinsOf);
    const added = through.wires.slice(1).map((w) => [w.y1, w.y2]);
    expect(added).toEqual([
      [-16, 16],
      [96, 128],
    ]);
    expect(getAttr(s.symbols[0].attrs, "InstName")).toBe("R1");
  });
});
