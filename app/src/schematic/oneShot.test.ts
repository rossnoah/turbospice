/**
 * One-shot tools (Settings › Drafting › Repeat tools after use = off): a
 * tool returns to select after one completed action, Shift keeps it, Escape
 * leaves at once, and a click on empty canvas ends delete/move modes.
 */
import { beforeEach, describe, expect, it } from "vitest";
import { emptySchematic, type Point, type Schematic, type SymbolDef, type SymbolInstance } from "../model/schematic";
import { builtinSymbol } from "./builtinSymbols";
import { Editor, type EditorHost, type PointerInput } from "./editor";
import { toWorld } from "./geometry";
import { modeHint } from "./modeHint";
import { DRAFTING_DEFAULTS, viewPrefs } from "./prefs";
import { buildScene } from "./scene";

const lookup = (n: string): SymbolDef | null => builtinSymbol(n);
const pinsOf = (s: SymbolInstance): Point[] => (lookup(s.name)?.pins ?? []).map((p) => toWorld(s, s.orient, p.x, p.y));
const SCALE = 1.5;

function host(sch: Schematic) {
  const h = {
    schematic: sch,
    commits: 0,
    commit(next: Schematic) {
      h.schematic = next;
      h.commits++;
    },
    scene: () => buildScene(h.schematic, lookup),
    sceneOf: (s: Schematic) => buildScene(s, lookup),
    pinsOf,
    symbolDef: lookup,
    loadSymbol: async (n: string) => lookup(n),
    zoomScale: () => SCALE,
    panBy: () => undefined,
    zoomToRect: () => undefined,
    zoomAt: () => undefined,
    repaint: () => undefined,
    statusChanged: () => undefined,
    editSymbol: () => undefined,
    editText: () => undefined,
    editFlag: () => undefined,
    toggleTextKind: () => undefined,
    probeNets: () => null,
    probe: () => undefined,
  };
  return h;
}

const ptr = (world: Point, extra: Partial<PointerInput> = {}): PointerInput => ({ world, screen: { x: world.x * SCALE, y: world.y * SCALE }, button: 0, primary: false, shift: false, alt: false, ...extra });
const click = (ed: Editor, p: Point, extra: Partial<PointerInput> = {}) => {
  ed.pointerMove(ptr(p, extra));
  ed.pointerDown(ptr(p, extra));
  ed.pointerUp(ptr(p, extra));
};

function circuit(): Schematic {
  const s = emptySchematic();
  s.symbols = [{ id: "r1", name: "res", x: 96, y: 0, orient: "R0", windows: [], attrs: [["InstName", "R1"]] }];
  s.wires = [{ id: "w1", x1: 0, y1: 192, x2: 96, y2: 192 }];
  return s;
}

let h: ReturnType<typeof host>;
let ed: Editor;
let repeat = false;
beforeEach(() => {
  viewPrefs.set({ ...DRAFTING_DEFAULTS });
  h = host(circuit());
  ed = new Editor(h as unknown as EditorHost);
  repeat = false;
  ed.repeatTools = () => repeat;
});

describe("one-shot tools (repeat off)", () => {
  it("placing a part once returns to select with the new part selected", async () => {
    await ed.startPlaceSymbol("res");
    click(ed, { x: 304, y: 304 });
    expect(h.schematic.symbols).toHaveLength(2);
    expect(ed.modeKind).toBe("none");
    expect(ed.selection()?.kind).toBe("symbol");
    expect(ed.selection()?.id).not.toBe("r1");
  });

  it("Shift+click places and keeps the tool", async () => {
    await ed.startPlaceSymbol("res");
    click(ed, { x: 304, y: 304 }, { shift: true });
    expect(ed.modeKind).toBe("place");
    click(ed, { x: 496, y: 304 });
    expect(h.schematic.symbols).toHaveLength(3);
    expect(ed.modeKind).toBe("none");
  });

  it("with repeat on the tool stays (LTspice)", async () => {
    repeat = true;
    await ed.startPlaceSymbol("res");
    click(ed, { x: 304, y: 304 });
    click(ed, { x: 496, y: 304 });
    expect(h.schematic.symbols).toHaveLength(3);
    expect(ed.modeKind).toBe("place");
  });

  it("a wire ending on another wire finishes and returns to select", () => {
    ed.startWire();
    click(ed, { x: 48, y: 96 });
    expect(ed.modeKind).toBe("wire");
    click(ed, { x: 96, y: 192 });
    expect(h.schematic.wires.length).toBeGreaterThan(1);
    expect(ed.modeKind).toBe("none");
  });

  it("a double-click finishes a wire and returns to select", () => {
    ed.startWire();
    click(ed, { x: 304, y: 96 });
    click(ed, { x: 400, y: 96 });
    expect(ed.modeKind).toBe("wire");
    ed.doubleClick(ptr({ x: 400, y: 96 }));
    expect(ed.modeKind).toBe("none");
  });

  it("Escape (or a right-click) leaves a started wire at once", () => {
    ed.startWire();
    click(ed, { x: 304, y: 96 });
    ed.escape();
    expect(ed.modeKind).toBe("none");
  });

  it("delete removes one item and returns to select; Shift keeps deleting", () => {
    ed.startDelete();
    click(ed, { x: 48, y: 192 }, { shift: true });
    expect(h.schematic.wires).toHaveLength(0);
    expect(ed.modeKind).toBe("delete");
    click(ed, { x: 112, y: 56 });
    expect(h.schematic.symbols).toHaveLength(0);
    expect(ed.modeKind).toBe("none");
  });

  it("move drops once and returns to select with the item selected", () => {
    ed.startMove();
    click(ed, { x: 112, y: 56 });
    click(ed, { x: 112 + 64, y: 56 });
    expect(h.schematic.symbols[0].x).toBe(96 + 64);
    expect(ed.modeKind).toBe("none");
    expect(ed.selection()?.id).toBe("r1");
  });
});

describe("mode endings", () => {
  it("a click on empty canvas ends delete, move, drag and duplicate (repeat on too)", () => {
    repeat = true;
    for (const start of [() => ed.startDelete(), () => ed.startMove(), () => ed.startDrag(), () => ed.startDuplicate()]) {
      start();
      click(ed, { x: 800, y: 800 });
      expect(ed.modeKind).toBe("none");
    }
    expect(h.commits).toBe(0);
  });

  it("starting a tool replaces the current one without Escape", () => {
    ed.startWire();
    click(ed, { x: 304, y: 96 });
    ed.startDelete();
    expect(ed.modeKind).toBe("delete");
  });

  it("the hint says Shift repeats when tools are one-shot", async () => {
    await ed.startPlaceSymbol("res");
    expect(modeHint(ed.modeInfo(), () => "").hint).toMatch(/Shift\+click repeats/);
    repeat = true;
    expect(modeHint(ed.modeInfo(), () => "").hint).not.toMatch(/Shift/);
  });
});
