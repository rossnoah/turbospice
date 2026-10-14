/**
 * Editing behaviour of the edit workstream: selection-aware verbs, the
 * clipboard, ortho stretch, wire clean-up, nets, find and attribute windows.
 */
import { beforeEach, describe, expect, it } from "vitest";
import { emptySchematic, getAttr, type Orient, type Point, type Schematic, type SymbolDef, type SymbolInstance } from "../model/schematic";
import { builtinSymbol } from "./builtinSymbols";
import { ascToFragment, copySelection, fragmentToAsc, pasteFragment, schematicClipboard, setClipboard } from "./clipboard";
import { netItems } from "./connectivity";
import { Editor, HIT_PX, type EditorHost, type PointerInput } from "./editor";
import { findMatches } from "./findBar";
import { toWorld } from "./geometry";
import { addWires, applyXform, normalizeWires, selectionOf, splitAtPins } from "./ops";
import { DRAFTING_DEFAULTS, setViewPrefs, viewPrefs } from "./prefs";
import { buildScene } from "./scene";

const lookup = (n: string): SymbolDef | null => builtinSymbol(n);
const pinsOf = (s: SymbolInstance): Point[] => (lookup(s.name)?.pins ?? []).map((p) => toWorld(s, s.orient, p.x, p.y));
const sym = (id: string, name: string, x: number, y: number, inst: string, orient: Orient = "R0"): SymbolInstance => ({
  id,
  name,
  x,
  y,
  orient,
  windows: [],
  attrs: [
    ["InstName", inst],
    ["Value", "1k"],
  ],
});

const SCALE = 1.5;
function host(sch: Schematic) {
  const h = {
    schematic: sch,
    commits: 0,
    edits: [] as string[],
    probes: [] as [string, boolean][],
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
    editSymbol: (id: string, all: boolean, attrId?: number) => void h.edits.push(`symbol:${id}:${all}:${attrId ?? ""}`),
    editText: (id: string) => void h.edits.push(`text:${id}`),
    editFlag: (id: string) => void h.edits.push(`flag:${id}`),
    inlineEditAttr: (id: string, attrId: number) => void h.edits.push(`inline:${id}:${attrId}`),
    toggleTextKind: () => undefined,
    probeNets: () => null,
    probe: (e: string, r?: boolean) => void h.probes.push([e, !!r]),
  };
  return h;
}
type Host = ReturnType<typeof host>;
const ptr = (world: Point, extra: Partial<PointerInput> = {}): PointerInput => ({ world, screen: { x: world.x * SCALE, y: world.y * SCALE }, button: 0, primary: false, shift: false, alt: false, ...extra });
const click = (ed: Editor, p: Point, extra: Partial<PointerInput> = {}) => {
  ed.pointerMove(ptr(p, extra));
  ed.pointerDown(ptr(p, extra));
  ed.pointerUp(ptr(p, extra));
};
const drag = (ed: Editor, a: Point, b: Point) => {
  ed.pointerMove(ptr(a));
  ed.pointerDown(ptr(a));
  ed.pointerMove(ptr({ x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }));
  ed.pointerMove(ptr(b));
  ed.pointerUp(ptr(b));
};

/** V1 and R1 joined by wires: in → R1 top, R1 bottom → ground. */
function circuit(): Schematic {
  const s = emptySchematic();
  s.symbols = [sym("v1", "voltage", 0, 0, "V1"), sym("r1", "res", 96, 0, "R1")];
  s.wires = [
    { id: "wt", x1: 0, y1: 16, x2: 112, y2: 16 },
    { id: "wb", x1: 0, y1: 96, x2: 112, y2: 96 },
  ];
  s.flags = [{ id: "g", x: 0, y: 96, name: "0" }];
  return s;
}

beforeEach(() => {
  viewPrefs.set({ ...DRAFTING_DEFAULTS });
  schematicClipboard.set(null);
});

const diagonal = (s: Schematic) => s.wires.filter((w) => w.x1 !== w.x2 && w.y1 !== w.y2);

describe("selection-aware verbs (P0-05)", () => {
  let h: Host;
  let ed: Editor;
  beforeEach(() => {
    h = host(circuit());
    ed = new Editor(h as unknown as EditorHost);
  });

  it("click R1 then Rotate rotates it in place as one undo step", () => {
    click(ed, { x: 112, y: 56 });
    expect(ed.selection()?.id).toBe("r1");
    expect(ed.canTransform()).toBe(true);
    expect(ed.rotate()).toBe(true);
    expect(h.commits).toBe(1);
    expect(h.schematic.symbols.find((s) => s.id === "r1")!.orient).toBe("R90");
    // LTspice's override for a rotated resistor.
    expect(h.schematic.symbols.find((s) => s.id === "r1")!.windows.map((w) => w.id)).toEqual([0, 3]);
  });

  it("click R1 then Delete removes it as one undo step", () => {
    click(ed, { x: 112, y: 56 });
    expect(ed.deleteSelection()).toBe(true);
    expect(h.commits).toBe(1);
    expect(h.schematic.symbols.map((s) => s.id)).toEqual(["v1"]);
  });

  it("with nothing selected the verbs fall back to the verb–noun modes", () => {
    expect(ed.deleteSelection()).toBe(false);
    expect(ed.floatSelection("move")).toBe(false);
    expect(ed.rotate()).toBe(false);
  });

  it("Shift+click adds to the selection and a box drag selects (Shift+drag on empty space)", () => {
    click(ed, { x: 112, y: 56 });
    click(ed, { x: 0, y: 56 }, { shift: true });
    expect([...ed.selectedIds()].sort()).toEqual(["r1", "v1"]);
    click(ed, { x: 112, y: 56 }, { shift: true });
    expect([...ed.selectedIds()]).toEqual(["v1"]);
    ed.select(null);
    ed.pointerMove(ptr({ x: -64, y: -32 }, { shift: true }));
    ed.pointerDown(ptr({ x: -64, y: -32 }, { shift: true }));
    ed.pointerMove(ptr({ x: 200, y: 200 }, { shift: true }));
    ed.pointerUp(ptr({ x: 200, y: 200 }, { shift: true }));
    expect(ed.selectedIds().size).toBe(5);
  });

  it("Move with a selection floats it; a click drops it", () => {
    click(ed, { x: 112, y: 56 });
    expect(ed.floatSelection("move")).toBe(true);
    ed.pointerMove(ptr({ x: 112 + 64, y: 56 }));
    ed.pointerDown(ptr({ x: 112 + 64, y: 56 }));
    ed.pointerUp(ptr({ x: 112 + 64, y: 56 }));
    expect(h.schematic.symbols.find((s) => s.id === "r1")!.x).toBe(96 + 64);
  });

  it("Edit Properties: double-click a part edits it, double-click its text edits that text in place", () => {
    ed.doubleClick(ptr({ x: 112, y: 56 }));
    expect(h.edits).toEqual(["symbol:r1:false:"]);
    const t = h.scene().symbolById.get("r1")!.texts.find((x) => x.role === "value")!;
    ed.doubleClick(ptr({ x: (t.box.x0 + t.box.x1) / 2, y: (t.box.y0 + t.box.y1) / 2 }));
    expect(h.edits[1]).toBe("inline:r1:3");
    click(ed, { x: 112, y: 56 });
    expect(ed.editSelection(true)).toBe(true);
    expect(h.edits[2]).toBe("symbol:r1:true:");
  });

  it("clicking an unconnected pin starts a wire there (P1-11)", () => {
    const s = circuit();
    s.symbols.push(sym("r2", "res", 400, 0, "R2"));
    h = host(s);
    ed = new Editor(h as unknown as EditorHost);
    click(ed, { x: 416, y: 16 });
    expect(ed.modeKind).toBe("wire");
    click(ed, { x: 416, y: -64 });
    expect(h.schematic.wires.some((w) => (w.x1 === 416 && w.y1 === 16) || (w.x2 === 416 && w.y2 === 16))).toBe(true);
  });

  it("dragging R1's value text writes a WINDOW 3 override, one undo step (P1-12)", () => {
    const t = h.scene().symbolById.get("r1")!.texts.find((x) => x.role === "value")!;
    const c = { x: (t.box.x0 + t.box.x1) / 2, y: (t.box.y0 + t.box.y1) / 2 };
    drag(ed, c, { x: c.x + 48, y: c.y + 16 });
    expect(h.commits).toBe(1);
    const r1 = h.schematic.symbols.find((s) => s.id === "r1")!;
    const def = lookup("res")!;
    const base = def.windows.find((w) => w.id === 3)!;
    expect(r1.windows).toEqual([{ id: 3, x: base.x + 48, y: base.y + 16, just: base.just, size: base.size }]);
    expect(r1.x).toBe(96);
  });

  it("undo during placement keeps placing (P2-18)", () => {
    // Simulated by the controller; here: placing twice then resumePlace keeps the mode.
    ed.startPlaceFlag("0");
    click(ed, { x: 320, y: 320 });
    expect(ed.modeKind).toBe("place");
    expect(ed.resumePlace()).toBe(true);
    expect(ed.modeKind).toBe("place");
  });
});

describe("probe gestures (P1-17)", () => {
  it("clicking the same target again asks to replace the plot", () => {
    const h = host(circuit());
    const nets = { itemNet: new Map([["wt", "in"]]), pinNets: new Map(), pinNames: new Map(), elements: new Map(), netItems: new Map([["in", ["wt"]]]) };
    (h as unknown as { probeNets: () => unknown }).probeNets = () => nets;
    const ed = new Editor(h as unknown as EditorHost);
    click(ed, { x: 60, y: 16 });
    click(ed, { x: 60, y: 16 });
    expect(h.probes).toEqual([
      ["V(in)", false],
      ["V(in)", true],
    ]);
  });
});

describe("clipboard (P0-06)", () => {
  it("round-trips an .asc fragment", () => {
    const s = circuit();
    s.flags.push({ id: "p", x: 0, y: 16, name: "IN", iopin: "In" });
    s.texts.push({ id: "t", x: 10, y: 200, just: "Left", size: 2, kind: "directive", text: ".tran 1m\n.op" });
    s.shapes.push({ id: "g1", type: "RECTANGLE", width: "Normal", pts: [0, 0, 64, 64], style: 2 });
    s.symbols[1].windows = [{ id: 3, x: 1, y: 2, just: "VTop", size: 2 }];
    const all = selectionOf(...[...s.wires, ...s.flags, ...s.symbols, ...s.texts, ...s.shapes].map((x) => x.id));
    const text = fragmentToAsc(copySelection(s, all));
    expect(text).toContain("SYMBOL res 96 0 R0\nWINDOW 3 1 2 VTop 2\nSYMATTR InstName R1\nSYMATTR Value 1k");
    expect(text).toContain("IOPIN 0 16 In");
    expect(text).toContain("TEXT 10 200 Left 2 !.tran 1m\\n.op");
    const back = ascToFragment(text)!;
    expect(back.symbols.map((x) => [x.name, x.x, x.y, x.orient, x.windows, x.attrs])).toEqual(s.symbols.map((x) => [x.name, x.x, x.y, x.orient, x.windows, x.attrs]));
    expect(back.texts[0].text).toBe(".tran 1m\n.op");
    expect(back.flags.find((f) => f.name === "IN")!.iopin).toBe("In");
    expect(back.shapes[0]).toMatchObject({ type: "RECTANGLE", pts: [0, 0, 64, 64], style: 2 });
  });

  it("copy two parts from sheet A, paste into sheet B: fresh names, one undo", () => {
    const a = circuit();
    const frag = copySelection(a, selectionOf("v1", "r1"));
    setClipboard(frag);
    const b = emptySchematic();
    b.symbols = [sym("x", "res", 500, 500, "R1"), sym("y", "voltage", 600, 500, "V1")];
    const hb = host(b);
    const ed = new Editor(hb as unknown as EditorHost);
    ed.startPaste(schematicClipboard.get()!.fragment);
    expect(ed.hasFloat()).toBe(true);
    click(ed, { x: 160, y: 160 });
    expect(hb.commits).toBe(1);
    expect(ed.modeKind).toBe("none");
    const names = hb.schematic.symbols.map((s) => getAttr(s.attrs, "InstName")).sort();
    expect(names).toEqual(["R1", "R2", "V1", "V2"]);
    // The pasted items are selected.
    expect(ed.selectedIds().size).toBe(2);
  });

  it("pasteFragment renumbers against the target", () => {
    const frag = copySelection(circuit(), selectionOf("r1"));
    const target = { ...emptySchematic(), symbols: [sym("a", "res", 0, 0, "R1"), sym("b", "res", 0, 0, "R2")] };
    const { sch, ids } = pasteFragment(target, frag);
    expect(ids.size).toBe(1);
    expect(getAttr(sch.symbols[2].attrs, "InstName")).toBe("R3");
  });
});

describe("ortho stretch (P1-10)", () => {
  /** R1 between two parts that stay put: horizontal wires to V1 and C1. */
  function stretchSheet(): Schematic {
    const s = emptySchematic();
    s.symbols = [sym("v1", "voltage", 0, 0, "V1"), sym("r1", "res", 96, 0, "R1"), sym("c1", "cap", 240, 32, "C1")];
    s.wires = [
      { id: "a", x1: 0, y1: 16, x2: 112, y2: 16 },
      { id: "b", x1: 112, y1: 96, x2: 256, y2: 96 },
      { id: "c", x1: 256, y1: 32, x2: 256, y2: 32 + 0 },
    ];
    s.wires = s.wires.filter((w) => w.x1 !== w.x2 || w.y1 !== w.y2);
    return s;
  }
  it("stretching R1 80 units down leaves only orthogonal wires", () => {
    const s = stretchSheet();
    const out = applyXform(s, selectionOf("r1"), { pivot: { x: 0, y: 0 }, mat: [1, 0, 0, 1], dx: 0, dy: 80 }, { stretch: true, pinsOf, ortho: true });
    expect(diagonal(out)).toEqual([]);
    // Still connected: some wire ends at each moved pin.
    for (const p of pinsOf(out.symbols.find((x) => x.id === "r1")!)) expect(out.wires.some((w) => (w.x1 === p.x && w.y1 === p.y) || (w.x2 === p.x && w.y2 === p.y))).toBe(true);
    // Free-angle stretch (Ctrl) leaves the diagonals.
    const free = applyXform(s, selectionOf("r1"), { pivot: { x: 0, y: 0 }, mat: [1, 0, 0, 1], dx: 0, dy: 80 }, { stretch: true, pinsOf, ortho: false });
    expect(diagonal(free).length).toBeGreaterThan(0);
  });
  it("slides a free bend instead of adding an L", () => {
    const s = emptySchematic();
    s.symbols = [sym("r1", "res", 96, 0, "R1")];
    // Pin (112,16) → right to a bend at (208,16) → down to (208,160), a dangling end.
    s.wires = [
      { id: "h", x1: 112, y1: 16, x2: 208, y2: 16 },
      { id: "v", x1: 208, y1: 16, x2: 208, y2: 160 },
    ];
    const out = applyXform(s, selectionOf("r1"), { pivot: { x: 0, y: 0 }, mat: [1, 0, 0, 1], dx: 0, dy: 32 }, { stretch: true, pinsOf, ortho: true });
    expect(out.wires.length).toBe(2);
    expect(out.wires.find((w) => w.id === "h")).toMatchObject({ x1: 112, y1: 48, x2: 208, y2: 48 });
    expect(out.wires.find((w) => w.id === "v")).toMatchObject({ x1: 208, y1: 48, x2: 208, y2: 160 });
  });
  it("Stretch mode cuts an angled wire where it's clicked", () => {
    const s = emptySchematic();
    s.wires = [{ id: "d", x1: 0, y1: 0, x2: 128, y2: 128 }];
    const h = host(s);
    const ed = new Editor(h as unknown as EditorHost);
    ed.startDrag();
    ed.pointerMove(ptr({ x: 64, y: 64 }));
    ed.pointerDown(ptr({ x: 64, y: 64 }));
    ed.pointerUp(ptr({ x: 64, y: 64 }));
    ed.pointerMove(ptr({ x: 96, y: 48 }));
    ed.pointerDown(ptr({ x: 96, y: 48 }));
    expect(h.schematic.wires.length).toBe(2);
    expect(h.schematic.wires.map((w) => [w.x1, w.y1, w.x2, w.y2])).toEqual([
      [0, 0, 96, 48],
      [96, 48, 128, 128],
    ]);
  });
});

describe("wire clean-up", () => {
  it("merges overlapping collinear wires and drops zero-length stubs (P2-19)", () => {
    const s = emptySchematic();
    s.wires = [
      { id: "a", x1: 0, y1: 0, x2: 64, y2: 0 },
      { id: "b", x1: 32, y1: 0, x2: 128, y2: 0 },
      { id: "z", x1: 16, y1: 16, x2: 16, y2: 16 },
      { id: "c", x1: 128, y1: 0, x2: 192, y2: 0 },
    ];
    const out = normalizeWires(s);
    expect(out.wires.map((w) => [w.x1, w.y1, w.x2, w.y2])).toEqual([
      [0, 0, 128, 0],
      [128, 0, 192, 0],
    ]);
  });
  it("splits wires at a part dropped onto them and drops the shorting piece (P2-16)", () => {
    const s = emptySchematic();
    s.symbols = [sym("r1", "res", 96, 0, "R1")];
    s.wires = [{ id: "w", x1: 112, y1: -64, x2: 112, y2: 160 }];
    const out = splitAtPins(s, ["r1"], pinsOf);
    expect(out.wires.map((w) => [w.x1, w.y1, w.x2, w.y2])).toEqual([
      [112, -64, 112, 16],
      [112, 96, 112, 160],
    ]);
    // With pin shorts allowed the middle piece stays.
    expect(splitAtPins(s, ["r1"], pinsOf, { allowPinShorts: true }).wires.length).toBe(3);
  });
  it("a wire drawn through a part is cut unless pin shorts are allowed", () => {
    const s = emptySchematic();
    s.symbols = [sym("r1", "res", 96, 0, "R1")];
    const segs: [Point, Point][] = [[{ x: 112, y: -32 }, { x: 112, y: 128 }]];
    expect(addWires(s, segs, pinsOf).wires.length).toBe(2);
    expect(addWires(s, segs, pinsOf, { allowPinShorts: true }).wires.length).toBe(3);
  });
});

describe("nets (Highlight Net, Delete Net)", () => {
  it("walks wires, T-junctions and same-named labels, not through parts", () => {
    const s = circuit();
    s.wires.push({ id: "t", x1: 48, y1: 16, x2: 48, y2: -64 });
    s.flags.push({ id: "l1", x: 48, y: -64, name: "A" }, { id: "l2", x: 400, y: 400, name: "a" });
    s.wires.push({ id: "far", x1: 400, y1: 400, x2: 464, y2: 400 });
    const n = netItems(s, ["wt"]);
    expect([...n.wires].sort()).toEqual(["far", "t", "wt"]);
    expect([...n.flags].sort()).toEqual(["l1", "l2"]);
    const h = host(s);
    const ed = new Editor(h as unknown as EditorHost);
    expect(ed.deleteNet("wt")).toBe(true);
    expect(h.commits).toBe(1);
    expect(h.schematic.wires.map((w) => w.id)).toEqual(["wb"]);
  });
});

describe("find (P1-15)", () => {
  it("finds C1 by name first, then values and text", () => {
    const s = emptySchematic();
    s.symbols = [sym("a", "cap", 0, 0, "C10"), sym("b", "cap", 0, 0, "C1"), sym("c", "res", 0, 0, "R1")];
    s.symbols[2].attrs = [
      ["InstName", "R1"],
      ["Value", "c1x"],
    ];
    s.texts = [{ id: "t", x: 0, y: 0, just: "Left", size: 2, kind: "comment", text: "see C1" }];
    const m = findMatches(s, "c1");
    expect(m.map((x) => x.id)).toEqual(["b", "a", "c", "t"]);
    expect(findMatches(s, "")).toEqual([]);
  });
});

describe("drafting options (P1-14)", () => {
  it("ortho wires off draws diagonals without Ctrl", () => {
    const h = host(emptySchematic());
    const ed = new Editor(h as unknown as EditorHost);
    setViewPrefs({ orthoWires: false });
    ed.startWire();
    click(ed, { x: 0, y: 0 });
    click(ed, { x: 64, y: 32 });
    expect(diagonal(h.schematic).length).toBe(1);
    setViewPrefs({ orthoWires: true });
    ed.startWire();
    click(ed, { x: 0, y: 160 });
    click(ed, { x: 64, y: 192 });
    expect(h.schematic.wires.length).toBe(3);
  });
  it("dragging empty space selects with a box when set", () => {
    setViewPrefs({ dragEmpty: "select" });
    const h = host(circuit());
    const ed = new Editor(h as unknown as EditorHost);
    ed.pointerMove(ptr({ x: 80, y: -32 }));
    ed.pointerDown(ptr({ x: 80, y: -32 }));
    ed.pointerMove(ptr({ x: 160, y: 140 }));
    ed.pointerUp(ptr({ x: 160, y: 140 }));
    expect([...ed.selectedIds()]).toEqual(["r1"]);
  });
  it("hit tolerance is 6 px", () => {
    expect(HIT_PX).toBe(6);
  });
});

describe("touch input", () => {
  let h: Host & { pans: [number, number][] };
  let ed: Editor;
  beforeEach(() => {
    const base = host(circuit());
    h = Object.assign(base, { pans: [] as [number, number][] });
    h.panBy = ((dx: number, dy: number) => void h.pans.push([dx, dy])) as typeof base.panBy;
    ed = new Editor(h as unknown as EditorHost);
  });
  const finger = { touch: true };
  const fingerDrag = (a: Point, b: Point) => {
    ed.pointerDown(ptr(a, finger));
    ed.pointerMove(ptr({ x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }, finger));
    ed.pointerMove(ptr(b, finger));
    ed.pointerUp(ptr(b, finger));
  };

  it("a finger dragged across an unselected part pans instead of moving it", () => {
    fingerDrag({ x: 112, y: 56 }, { x: 160, y: 90 });
    expect(h.commits).toBe(0);
    expect(h.pans.length).toBeGreaterThan(0);
    expect(ed.selection()).toBeNull();
  });

  it("a tap selects the part; then a drag moves it", () => {
    ed.pointerDown(ptr({ x: 112, y: 56 }, finger));
    ed.pointerUp(ptr({ x: 112, y: 56 }, finger));
    expect(ed.selection()?.id).toBe("r1");
    fingerDrag({ x: 112, y: 56 }, { x: 176, y: 56 });
    expect(h.commits).toBe(1);
    expect(h.schematic.symbols.find((s) => s.id === "r1")!.x).not.toBe(96);
  });

  it("a finger picks with a bigger tolerance than the mouse", () => {
    // 7 units (10.5 px) below the top wire: past the mouse's 6 px, inside a finger's 14.
    const off = { x: 50, y: 16 + 7 };
    expect(ed.hitAt(off)).toBeNull();
    ed.pointerDown(ptr(off, finger));
    ed.pointerUp(ptr(off, finger));
    expect(ed.selection()?.id).toBe("wt");
  });

  it("cancelPress drops a drag without committing (a pinch took over)", () => {
    ed.pointerDown(ptr({ x: 112, y: 56 }));
    ed.pointerMove(ptr({ x: 140, y: 56 }));
    ed.cancelPress();
    ed.pointerUp(ptr({ x: 160, y: 56 }));
    expect(h.commits).toBe(0);
  });
});
