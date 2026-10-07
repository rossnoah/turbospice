/**
 * The automated click-test matrix (REQUIREMENTS 3, P1-16): for every object
 * kind — wire body, wire end, junction, pin (free and wired), part body, each
 * attribute's text, ground, net label, IOPIN port, comment, directive — in all
 * eight orientations of six part types, a click at the object hits exactly
 * that object, with LTspice's priority where things overlap. It also checks
 * that the hover target is what a click then acts on.
 */
import { describe, expect, it } from "vitest";
import { emptySchematic, ORIENTS, type Orient, type Point, type Schematic, type SymbolDef } from "../model/schematic";
import { builtinSymbol } from "./builtinSymbols";
import { Editor, HIT_PX, type EditorHost, type PointerInput } from "./editor";
import { hitTest, rectDistance, type Hit } from "./hit";
import { buildScene, type Scene } from "./scene";
import { standardOverrides } from "./windowOverrides";

const SCALE = 1.5;
const TOL = HIT_PX / SCALE;

/** Our own transistor drawings (library/sym), reduced to what hit testing needs. */
function threePin(name: string, pins: [number, number][], body: number[][], windows: [number, number][]): SymbolDef {
  return {
    name,
    type: "CELL",
    shapes: body.map((pts, i) => ({ id: `${name}${i}`, type: pts.length === 4 ? "LINE" : "CIRCLE", width: "Normal", pts: pts.slice(0, 4) })),
    texts: [],
    windows: windows.map(([x, y], i) => ({ id: i === 0 ? 0 : 3, x, y, just: "Left", size: 2 })),
    attrs: [
      ["Value", name.toUpperCase()],
      ["Prefix", name === "npn" ? "QN" : "MN"],
    ],
    pins: pins.map(([x, y], i) => ({ x, y, just: "NONE", offset: 0, name: "CBE"[i] ?? "", order: i + 1 })),
  };
}
const EXTRA: Record<string, SymbolDef> = {
  npn: threePin(
    "npn",
    [
      [64, 0],
      [0, 48],
      [64, 96],
    ],
    [
      [0, 48, 20, 48],
      [20, 24, 20, 72],
      [20, 36, 64, 12],
      [64, 12, 64, 0],
      [20, 60, 64, 84],
      [64, 84, 64, 96],
      [6, 8, 74, 88, 0],
    ],
    [
      [76, 28],
      [76, 64],
    ],
  ),
  nmos: threePin(
    "nmos",
    [
      [48, 0],
      [0, 80],
      [48, 96],
    ],
    [
      [0, 80, 14, 80],
      [14, 80, 14, 24],
      [22, 20, 22, 76],
      [22, 28, 48, 28],
      [48, 28, 48, 0],
      [22, 68, 48, 68],
      [48, 68, 48, 96],
    ],
    [
      [56, 28],
      [56, 68],
    ],
  ),
};
const lookup = (n: string): SymbolDef | null => builtinSymbol(n) ?? EXTRA[n] ?? null;

const PARTS = ["res", "cap", "ind", "diode", "voltage", "current", "npn", "nmos"];

interface Layout {
  sch: Schematic;
  scene: Scene;
  /** Pin points of the wired part and the wires leaving them. */
  wired: { pin: Point; wire: string; end: Point }[];
}

/**
 * One sheet per part type and orientation: P1 with a wire leaving each pin
 * (a net label on the first, ground on the second), a free-standing P2, a
 * T-junction, a corner, an IOPIN port, a comment and a directive.
 */
function layout(part: string, o: Orient): Layout {
  const def = lookup(part)!;
  const s = emptySchematic();
  const inst = (id: string, name: string, x: number, y: number) => ({
    id,
    name: part,
    x,
    y,
    orient: o,
    windows: standardOverrides(part, def, o),
    attrs: [
      ["InstName", name],
      ["Value", "10k"],
    ] as [string, string][],
  });
  s.symbols = [inst("p1", "P1", 0, 0), inst("p2", "P2", 640, 0)];
  const scene0 = buildScene(s, lookup);
  const g = scene0.symbolById.get("p1")!;
  const cx = (g.body.x0 + g.body.x1) / 2;
  const cy = (g.body.y0 + g.body.y1) / 2;
  const wired: Layout["wired"] = [];
  g.pins.forEach((p, i) => {
    const dx = p.x - cx;
    const dy = p.y - cy;
    const dir = Math.abs(dx) >= Math.abs(dy) ? { x: Math.sign(dx) || 1, y: 0 } : { x: 0, y: Math.sign(dy) || 1 };
    const end = { x: p.x + dir.x * 96, y: p.y + dir.y * 96 };
    const id = `w${i}`;
    s.wires.push({ id, x1: p.x, y1: p.y, x2: end.x, y2: end.y });
    wired.push({ pin: p, wire: id, end });
  });
  s.flags.push({ id: "lab", x: wired[0].end.x, y: wired[0].end.y, name: "OUT" });
  if (wired[1]) s.flags.push({ id: "gnd", x: wired[1].end.x, y: wired[1].end.y, name: "0" });
  // T-junction at (64,400) and a corner at (464,400).
  s.wires.push({ id: "tA", x1: 0, y1: 400, x2: 128, y2: 400 }, { id: "tB", x1: 64, y1: 400, x2: 64, y2: 464 });
  s.wires.push({ id: "cA", x1: 400, y1: 400, x2: 464, y2: 400 }, { id: "cB", x1: 464, y1: 400, x2: 464, y2: 464 });
  // An input port on the end of a wire.
  s.wires.push({ id: "pw", x1: 0, y1: 600, x2: 96, y2: 600 });
  s.flags.push({ id: "port", x: 0, y: 600, name: "IN", iopin: "In" });
  s.texts.push({ id: "cmt", x: 400, y: 600, just: "Left", size: 2, kind: "comment", text: "a comment" });
  s.texts.push({ id: "dir", x: 400, y: 680, just: "Left", size: 2, kind: "directive", text: ".tran 1m" });
  // Drawing shapes, a bus tap and an .op data label on their own wire.
  s.shapes.push(
    { id: "sLine", type: "LINE", width: "Normal", pts: [0, 800, 128, 800] },
    { id: "sRect", type: "RECTANGLE", width: "Normal", pts: [200, 760, 328, 840] },
    { id: "sCirc", type: "CIRCLE", width: "Normal", pts: [400, 760, 480, 840] },
  );
  s.bustaps.push({ id: "tap", x1: 600, y1: 800, x2: 616, y2: 816 });
  s.wires.push({ id: "dw", x1: 0, y1: 1000, x2: 192, y2: 1000 });
  s.dataflags.push({ id: "df", x: 96, y: 1000, expr: "$" });
  return { sch: s, scene: buildScene(s, lookup), wired };
}

const center = (r: { x0: number; y0: number; x1: number; y1: number }): Point => ({ x: (r.x0 + r.x1) / 2, y: (r.y0 + r.y1) / 2 });

/** Every probe point of a layout with the hit it must produce. */
function probes(l: Layout): { what: string; at: Point; expect: Partial<Hit>; anyOf?: string[] }[] {
  const out: { what: string; at: Point; expect: Partial<Hit>; anyOf?: string[] }[] = [];
  const { scene } = l;
  const p1 = scene.symbolById.get("p1")!;
  const p2 = scene.symbolById.get("p2")!;
  // Free pins of P2, exactly and slightly off towards the body.
  p2.pins.forEach((q, i) => {
    out.push({ what: `free pin ${i}`, at: q, expect: { kind: "symbol", id: "p2", part: "pin", pin: i } });
    const c = center(p2.body);
    const len = Math.hypot(c.x - q.x, c.y - q.y) || 1;
    out.push({ what: `near free pin ${i}`, at: { x: q.x + ((c.x - q.x) / len) * TOL * 0.6, y: q.y + ((c.y - q.y) / len) * TOL * 0.6 }, expect: { kind: "symbol", id: "p2", part: "pin", pin: i } });
  });
  // A wired pin: the part wins over the wire ending there.
  l.wired.forEach((w, i) => out.push({ what: `wired pin ${i}`, at: w.pin, expect: { kind: "symbol", id: "p1", part: "pin", pin: i } }));
  // Part bodies.
  out.push({ what: "P2 body", at: center(p2.body), expect: { kind: "symbol", id: "p2", part: "body" } });
  // Each attribute's text, on both parts.
  for (const g of [p1, p2]) {
    for (const t of g.texts) {
      if (t.role !== "inst" && t.role !== "value") continue;
      out.push({ what: `${g.inst.id} attr ${t.attrId}`, at: center(t.box), expect: { kind: "symbol", id: g.inst.id, part: "attr", attrId: t.attrId } });
    }
  }
  // Wire bodies (middle), wire ends.
  l.wired.forEach((w) => out.push({ what: `wire ${w.wire} body`, at: { x: (w.pin.x + w.end.x) / 2 + 0.5, y: (w.pin.y + w.end.y) / 2 + 0.5 }, expect: { kind: "wire", id: w.wire, part: "body" } }));
  out.push({ what: "corner", at: { x: 464, y: 400 }, expect: { kind: "wire", part: "end" }, anyOf: ["cA", "cB"] });
  out.push({ what: "corner (near)", at: { x: 462, y: 401 }, expect: { kind: "wire", part: "end" }, anyOf: ["cA", "cB"] });
  out.push({ what: "junction", at: { x: 64, y: 400 }, expect: { kind: "wire", id: "tB", part: "junction" } });
  out.push({ what: "through-wire beside the junction", at: { x: 100, y: 400.5 }, expect: { kind: "wire", id: "tA", part: "body" } });
  // Labels: the net label's text, the ground glyph, their anchors, the port.
  const lab = scene.flags.find((f) => f.flag.id === "lab")!;
  out.push({ what: "label text", at: center(lab.text!.box), expect: { kind: "flag", id: "lab", part: "body" } });
  out.push({ what: "label anchor (over the wire end)", at: l.wired[0].end, expect: { kind: "flag", id: "lab", part: "anchor" } });
  if (l.wired[1]) {
    const gnd = l.wired[1].end;
    // The glyph points away from its wire (it flips when the wire comes from below).
    const gb = scene.flags.find((f) => f.flag.id === "gnd")!.box;
    out.push({ what: "ground glyph", at: center(gb), expect: { kind: "flag", id: "gnd", part: "body" } });
    out.push({ what: "ground anchor", at: gnd, expect: { kind: "flag", id: "gnd", part: "anchor" } });
  }
  const port = scene.flags.find((f) => f.flag.id === "port")!;
  out.push({ what: "IOPIN port", at: center(port.text!.box), expect: { kind: "flag", id: "port", part: "body" } });
  // Text and directives.
  for (const id of ["cmt", "dir"]) out.push({ what: id, at: center(scene.texts.find((t) => t.item.id === id)!.placed.box), expect: { kind: "text", id, part: "body" } });
  // Shapes are hit on their outline, not their inside.
  out.push({ what: "line shape", at: { x: 64, y: 800.5 }, expect: { kind: "shape", id: "sLine" } });
  out.push({ what: "rectangle edge", at: { x: 264, y: 760.5 }, expect: { kind: "shape", id: "sRect" } });
  out.push({ what: "circle outline", at: { x: 480.5, y: 800 }, expect: { kind: "shape", id: "sCirc" } });
  out.push({ what: "bus tap", at: { x: 608, y: 808 }, expect: { kind: "bustap", id: "tap" } });
  const df = scene.dataflags.find((d) => d.flag.id === "df")!;
  out.push({ what: ".op data label", at: center(df.box), expect: { kind: "dataflag", id: "df" } });
  out.push({ what: "wire under a data label, away from it", at: { x: 180, y: 1000.5 }, expect: { kind: "wire", id: "dw", part: "body" } });
  return out;
}

/** Points just outside the tolerance of an isolated item: a click there must hit nothing. */
function misses(l: Layout): { what: string; at: Point }[] {
  const out = [
    { what: "beside the T's through-wire", at: { x: 100, y: 400 + TOL * 1.5 } },
    { what: "past the corner", at: { x: 464 + TOL * 1.5, y: 400 - TOL * 1.5 } },
    { what: "inside the rectangle", at: { x: 264, y: 800 } },
    { what: "inside the circle", at: { x: 440, y: 800 } },
    { what: "beyond the line's end", at: { x: 128 + TOL * 1.5, y: 800 } },
  ];
  const p2 = l.scene.symbolById.get("p2")!;
  // Beyond each free pin, away from the body.
  const c = center(p2.body);
  for (const [i, q] of p2.pins.entries()) {
    const len = Math.hypot(q.x - c.x, q.y - c.y) || 1;
    const at = { x: q.x + ((q.x - c.x) / len) * TOL * 1.5, y: q.y + ((q.y - c.y) / len) * TOL * 1.5 };
    const near = p2.texts.some((t) => rectDistance(t.box, at) <= TOL);
    if (!near) out.push({ what: `beyond free pin ${i}`, at });
  }
  return out;
}

function check(scene: Scene, at: Point, expected: Partial<Hit>, anyOf?: string[]): string | null {
  const h = hitTest(scene, at, TOL);
  if (!h) return `nothing hit`;
  for (const [k, v] of Object.entries(expected)) if ((h as unknown as Record<string, unknown>)[k] !== v) return `got ${JSON.stringify(h)}`;
  if (anyOf && !anyOf.includes(h.id)) return `got ${JSON.stringify(h)}`;
  return null;
}

describe("click-test matrix: every object kind × 8 orientations", () => {
  for (const part of PARTS) {
    describe(part, () => {
      it.each(ORIENTS)(`${part} %s`, (o) => {
        const l = layout(part, o);
        const failures: string[] = [];
        for (const p of probes(l)) {
          const err = check(l.scene, p.at, p.expect, p.anyOf);
          if (err) failures.push(`${p.what} at (${p.at.x.toFixed(1)}, ${p.at.y.toFixed(1)}): expected ${JSON.stringify(p.expect)}, ${err}`);
        }
        for (const m of misses(l)) {
          const h = hitTest(l.scene, m.at, TOL);
          if (h) failures.push(`${m.what} at (${m.at.x.toFixed(1)}, ${m.at.y.toFixed(1)}): expected nothing, got ${JSON.stringify(h)}`);
        }
        expect(failures).toEqual([]);
        // Empty sheet far from everything hits nothing.
        expect(hitTest(l.scene, { x: -2000, y: -2000 }, TOL)).toBeNull();
      });
    });
  }
});

describe("LTspice priority on overlap", () => {
  const base = () => {
    const l = layout("res", "R0");
    return l;
  };
  it("a wire crossing a directive: on the line takes the wire, inside the text takes the text", () => {
    const l = base();
    const t = l.scene.texts.find((x) => x.item.id === "dir")!;
    const c = center(t.placed.box);
    const s = { ...l.sch, wires: [...l.sch.wires, { id: "across", x1: c.x - 200, y1: c.y, x2: c.x + 200, y2: c.y }] };
    const scene = buildScene(s, lookup);
    expect(hitTest(scene, c, TOL)).toMatchObject({ kind: "wire", id: "across" });
    const box = t.placed.box;
    expect(hitTest(scene, { x: c.x, y: box.y0 + 1 }, TOL)).toMatchObject({ kind: "text", id: "dir" });
  });
  it("attribute text beats the body it overlaps", () => {
    const l = base();
    const g = l.scene.symbolById.get("p2")!;
    const t = g.texts.find((x) => x.role === "value")!;
    const s = { ...l.sch, symbols: l.sch.symbols.map((x) => (x.id === "p2" ? { ...x, windows: [{ id: 3, x: 0, y: 56, just: "Left", size: 2 }] } : x)) };
    const scene = buildScene(s, lookup);
    const t2 = scene.symbolById.get("p2")!.texts.find((x) => x.role === "value")!;
    expect(t2.box).not.toEqual(t.box);
    expect(hitTest(scene, center(t2.box), TOL)).toMatchObject({ kind: "symbol", id: "p2", part: "attr", attrId: 3 });
  });
  it("the part wins at its pin even with two wires ending there", () => {
    const l = base();
    const pin = l.wired[0].pin;
    const s = { ...l.sch, wires: [...l.sch.wires, { id: "extra", x1: pin.x, y1: pin.y, x2: pin.x + 64, y2: pin.y }] };
    expect(hitTest(buildScene(s, lookup), pin, TOL)).toMatchObject({ kind: "symbol", id: "p1", part: "pin" });
  });
});

// ---------------------------------------------------------------- hover == click

function host(sch: Schematic): EditorHost & { committed: Schematic[]; edits: string[] } {
  const h = {
    schematic: sch,
    committed: [] as Schematic[],
    edits: [] as string[],
    commit(next: Schematic) {
      h.schematic = next;
      h.committed.push(next);
    },
    scene: () => buildScene(h.schematic, lookup),
    sceneOf: (s: Schematic) => buildScene(s, lookup),
    pinsOf: (inst: { name: string; x: number; y: number; orient: Orient }) => buildScene({ ...emptySchematic(), symbols: [{ ...inst, id: "x", windows: [], attrs: [] }] }, lookup).symbols[0].pins,
    symbolDef: lookup,
    loadSymbol: async (n: string) => lookup(n),
    zoomScale: () => SCALE,
    panBy: () => undefined,
    zoomToRect: () => undefined,
    zoomAt: () => undefined,
    repaint: () => undefined,
    statusChanged: () => undefined,
    editSymbol: (id: string) => void h.edits.push(`symbol:${id}`),
    editText: (id: string) => void h.edits.push(`text:${id}`),
    editFlag: (id: string) => void h.edits.push(`flag:${id}`),
    toggleTextKind: () => undefined,
    probeNets: () => null,
    probe: () => undefined,
  };
  return h as unknown as EditorHost & { committed: Schematic[]; edits: string[] };
}

const ptr = (world: Point, extra: Partial<PointerInput> = {}): PointerInput => ({ world, screen: { x: world.x * SCALE, y: world.y * SCALE }, button: 0, primary: false, shift: false, alt: false, ...extra });

describe("the hover highlight shows exactly what a click acts on", () => {
  it.each(ORIENTS)("res and npn %s", (o) => {
    for (const part of ["res", "npn"]) {
      const l = layout(part, o);
      for (const p of probes(l)) {
        const h = host(l.sch);
        const ed = new Editor(h);
        ed.pointerMove(ptr(p.at));
        const hover = ed.hoverHit();
        expect(hover, p.what).toEqual(hitTest(l.scene, p.at, TOL));
        ed.pointerDown(ptr(p.at));
        ed.pointerUp(ptr(p.at));
        if (hover?.part === "pin" && hover.id === "p2") {
          // A free pin starts a wire there (LTspice 26).
          expect(ed.modeKind, p.what).toBe("wire");
          expect(ed.modeInfo().started).toBe(true);
        } else {
          expect(ed.selection()?.id, p.what).toBe(hover?.id);
        }
      }
    }
  });
});
