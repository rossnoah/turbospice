/**
 * P0-08: rotating or mirroring a part writes the WINDOW lines LTspice writes.
 * The expected lines are the table in re/docs/spec/answers.md ("Rotation
 * WINDOW overrides"), observed in LTspice-saved schematics. The symbol
 * definitions below carry only the interop facts that matter here (pin
 * positions and default windows of the standard symbols).
 */
import { describe, expect, it } from "vitest";
import { emptySchematic, ORIENTS, type AttrWindow, type Orient, type Schematic, type SymbolDef, type SymbolInstance } from "../model/schematic";
import { MIRROR_X, ORIENT_MAT, parseJust, placeText, ROT_CW, toWorld } from "./geometry";
import { applyXform, selectionOf } from "./ops";
import { movedWindow, reorientWindows, standardOverrides, toggleVertical } from "./windowOverrides";

function def(name: string, pins: [number, number][], w0: [number, number], w3: [number, number], body: [number, number, number, number]): SymbolDef {
  return {
    name,
    type: "CELL",
    shapes: [{ id: `${name}-b`, type: "RECTANGLE", width: "Normal", pts: body }],
    texts: [],
    windows: [
      { id: 0, x: w0[0], y: w0[1], just: "Left", size: 2 },
      { id: 3, x: w3[0], y: w3[1], just: "Left", size: 2 },
    ],
    attrs: [],
    pins: pins.map(([x, y], i) => ({ x, y, just: "NONE", offset: 0, name: "", order: i + 1 })),
  };
}

const DEFS: Record<string, SymbolDef> = {
  res: def("res", [[16, 16], [16, 96]], [36, 40], [36, 76], [0, 16, 32, 96]),
  cap: def("cap", [[16, 0], [16, 64]], [24, 8], [24, 56], [0, 0, 32, 64]),
  ind: def("ind", [[16, 16], [16, 96]], [36, 40], [36, 80], [0, 16, 32, 96]),
  diode: def("diode", [[16, 0], [16, 64]], [24, 0], [24, 64], [0, 0, 32, 64]),
  voltage: def("voltage", [[0, 16], [0, 96]], [24, 16], [24, 96], [-32, 16, 32, 96]),
  current: def("current", [[0, 0], [0, 80]], [24, 0], [24, 80], [-32, 0, 32, 80]),
  npn: def("npn", [[64, 0], [0, 48], [64, 96]], [56, 32], [56, 68], [0, 0, 74, 96]),
  nmos: def("nmos", [[48, 0], [0, 80], [48, 96]], [56, 32], [56, 72], [0, 0, 56, 96]),
};

/** LTspice's WINDOW lines (after `WINDOW `) per symbol and orientation; "" = none. */
const ORACLE: Record<string, Partial<Record<Orient, string>>> = {
  res: {
    R0: "",
    M0: "",
    R90: "0 0 56 VBottom 2; 3 32 56 VTop 2",
    M90: "0 0 56 VBottom 2; 3 32 56 VTop 2",
    R180: "0 36 76 Left 2; 3 36 40 Left 2",
    M180: "0 36 76 Left 2; 3 36 40 Left 2",
    R270: "0 32 56 VTop 2; 3 0 56 VBottom 2",
    M270: "0 32 56 VTop 2; 3 0 56 VBottom 2",
  },
  cap: {
    R0: "",
    M0: "",
    R90: "0 0 32 VBottom 2; 3 32 32 VTop 2",
    M90: "0 0 32 VBottom 2; 3 32 32 VTop 2",
    R180: "0 24 56 Left 2; 3 24 8 Left 2",
    M180: "0 24 56 Left 2; 3 24 8 Left 2",
    R270: "0 32 32 VTop 2; 3 0 32 VBottom 2",
    M270: "0 32 32 VTop 2; 3 0 32 VBottom 2",
  },
  ind: {
    R0: "",
    M0: "",
    R90: "0 5 56 VBottom 2; 3 32 56 VTop 2",
    R180: "0 36 80 Left 2; 3 36 40 Left 2",
    M180: "0 36 80 Left 2; 3 36 40 Left 2",
    R270: "0 32 56 VTop 2; 3 5 56 VBottom 2",
    M270: "0 32 56 VTop 2; 3 5 56 VBottom 2",
  },
  diode: {
    R0: "",
    R90: "0 0 32 VBottom 2; 3 32 32 VTop 2",
    M90: "0 0 32 VBottom 2; 3 32 32 VTop 2",
    R180: "0 24 64 Left 2; 3 24 0 Left 2",
    R270: "0 32 32 VTop 2; 3 0 32 VBottom 2",
    M270: "0 32 32 VTop 2; 3 0 32 VBottom 2",
  },
  voltage: {
    R0: "",
    R90: "0 -32 56 VBottom 2; 3 32 56 VTop 2",
    M90: "0 -32 56 VBottom 2; 3 32 56 VTop 2",
    R180: "0 24 96 Left 2; 3 24 16 Left 2",
    M180: "0 24 96 Left 2; 3 24 16 Left 2",
    R270: "0 32 56 VTop 2; 3 -32 56 VBottom 2",
    M270: "0 32 56 VTop 2; 3 -32 56 VBottom 2",
  },
  current: {
    R90: "0 -32 40 VBottom 2; 3 32 40 VTop 2",
    M90: "0 -32 40 VBottom 2; 3 32 40 VTop 2",
    R180: "0 24 80 Left 2; 3 24 0 Left 2",
    M180: "0 24 80 Left 2; 3 24 0 Left 2",
    R270: "0 32 40 VTop 2; 3 -32 40 VBottom 2",
    M270: "0 32 40 VTop 2; 3 -32 40 VBottom 2",
  },
};

const fmt = (ws: AttrWindow[]) => ws.map((w) => `${w.id} ${w.x} ${w.y} ${w.just} ${w.size}`).join("; ");

const inst = (name: string, orient: Orient = "R0", windows: AttrWindow[] = []): SymbolInstance => ({ id: "s1", name, x: 160, y: 160, orient, windows, attrs: [["InstName", "X1"]] });

function sheet(i: SymbolInstance): Schematic {
  return { ...emptySchematic(), symbols: [i] };
}
const opts = { stretch: false, pinsOf: (s: SymbolInstance) => DEFS[s.name].pins.map((p) => toWorld(s, s.orient, p.x, p.y)), defOf: (n: string) => DEFS[n] };

describe("rotation WINDOW overrides match LTspice (answers.md)", () => {
  for (const [name, row] of Object.entries(ORACLE)) {
    for (const [o, expected] of Object.entries(row)) {
      it(`${name} ${o}`, () => {
        expect(fmt(standardOverrides(name, DEFS[name], o as Orient))).toBe(expected);
      });
    }
  }

  it("rotating a resistor R0 → R90 writes LTspice's lines", () => {
    const out = applyXform(sheet(inst("res")), selectionOf("s1"), { pivot: { x: 160, y: 160 }, mat: ROT_CW, dx: 0, dy: 0 }, opts);
    expect(out.symbols[0].orient).toBe("R90");
    expect(fmt(out.symbols[0].windows)).toBe("0 0 56 VBottom 2; 3 32 56 VTop 2");
  });

  it("walks every symbol through all 8 orientations by Ctrl+R and Ctrl+E", () => {
    for (const name of ["res", "cap", "ind", "diode", "voltage", "current"]) {
      let s = sheet(inst(name));
      const seen = new Set<string>();
      for (let step = 0; step < 8; step++) {
        const mat = step === 4 ? MIRROR_X : ROT_CW;
        s = applyXform(s, selectionOf("s1"), { pivot: { x: 160, y: 160 }, mat, dx: 0, dy: 0 }, opts);
        const sym = s.symbols[0];
        seen.add(sym.orient);
        expect(fmt(sym.windows), `${name} ${sym.orient}`).toBe(fmt(standardOverrides(name, DEFS[name], sym.orient)));
        const want = ORACLE[name][sym.orient];
        if (want !== undefined) expect(fmt(sym.windows), `${name} ${sym.orient}`).toBe(want);
      }
      expect(seen.size).toBe(8);
    }
  });

  it("keeps hidden windows (39/123 from the source editor) after 0 and 3", () => {
    const hidden: AttrWindow[] = [
      { id: 123, x: 0, y: 0, just: "Left", size: 0 },
      { id: 39, x: 0, y: 0, just: "Left", size: 0 },
    ];
    const next = reorientWindows({ ...inst("voltage", "R90"), windows: hidden }, DEFS.voltage, "R0");
    expect(fmt(next)).toBe("0 -32 56 VBottom 2; 3 32 56 VTop 2; 123 0 0 Left 0; 39 0 0 Left 0");
  });

  it("rotated sources stack Value2 and SpiceLine under the value, horizontal, clear of the wiring", () => {
    // Our voltage symbol also shows Value2 (AC) and SpiceLine (Rser) below its value.
    const v: SymbolDef = {
      ...DEFS.voltage,
      windows: [...DEFS.voltage.windows, { id: 123, x: 28, y: 120, just: "Left", size: 2 }, { id: 39, x: 28, y: 148, just: "Left", size: 2 }],
    };
    expect(fmt(standardOverrides("voltage", v, "R90"))).toBe("0 -32 56 VBottom 2; 3 32 56 VTop 2; 123 60 56 VTop 2; 39 88 56 VTop 2");
    expect(fmt(standardOverrides("voltage", v, "R270"))).toBe("0 32 56 VTop 2; 3 -32 56 VBottom 2; 123 -60 56 VBottom 2; 39 -88 56 VBottom 2");
    expect(fmt(standardOverrides("voltage", v, "R180"))).toBe("0 24 96 Left 2; 3 24 16 Left 2");
    // Drawn below the body, horizontal, in order: value, Value2, SpiceLine.
    for (const o of ["R90", "M90", "R270", "M270"] as Orient[]) {
      const ws = standardOverrides("voltage", v, o);
      const placed = ws.map((w) => ({ id: w.id, p: placeText({ x: 0, y: 0 }, o, w.x, w.y, parseJust(w.just)), y: toWorld({ x: 0, y: 0 }, o, w.x, w.y).y }));
      for (const t of placed) expect(t.p.vertical, `${o} ${t.id}`).toBe(false);
      const ys = Object.fromEntries(placed.map((t) => [t.id, t.y]));
      expect(ys[3] < ys[123] && ys[123] < ys[39], `${o} ${JSON.stringify(ys)}`).toBe(true);
    }
    // Walking round all orientations by Ctrl+R lands back on the symbol defaults.
    const defs = { ...opts, defOf: (n: string) => (n === "voltage" ? v : DEFS[n]) };
    let sh = sheet(inst("voltage"));
    for (let i = 0; i < 4; i++) {
      sh = applyXform(sh, selectionOf("s1"), { pivot: { x: 160, y: 160 }, mat: ROT_CW, dx: 0, dy: 0 }, defs);
      expect(fmt(sh.symbols[0].windows)).toBe(fmt(standardOverrides("voltage", v, sh.symbols[0].orient)));
    }
    expect(sh.symbols[0].windows).toEqual([]);
    // A hidden Value2 (Show on schematic off) stays hidden; SpiceLine still moves.
    const hidden: AttrWindow[] = [{ id: 123, x: 0, y: 0, just: "Left", size: 0 }];
    expect(fmt(reorientWindows({ ...inst("voltage", "R90"), windows: hidden }, v, "R0"))).toBe("0 -32 56 VBottom 2; 3 32 56 VTop 2; 123 0 0 Left 0; 39 88 56 VTop 2");
  });

  it("never touches a window the user moved", () => {
    const moved: AttrWindow[] = [{ id: 3, x: 50, y: 10, just: "Left", size: 2 }];
    const next = reorientWindows({ ...inst("res", "R90"), windows: moved }, DEFS.res, "R0");
    expect(next).toEqual(moved);
  });

  it("transistors (no fixed LTspice table): horizontal text beside the body, clear of it", () => {
    for (const name of ["npn", "nmos"]) {
      for (const o of ORIENTS) {
        const d = DEFS[name];
        const ws = standardOverrides(name, d, o);
        // R0 and M0 keep the symbol's own windows.
        if (o === "R0" || o === "M0") {
          expect(ws).toEqual([]);
          continue;
        }
        const windows = ws;
        // Body in world coordinates.
        const pts = [toWorld({ x: 0, y: 0 }, o, d.shapes[0].pts[0], d.shapes[0].pts[1]), toWorld({ x: 0, y: 0 }, o, d.shapes[0].pts[2], d.shapes[0].pts[3])];
        const x1 = Math.max(pts[0].x, pts[1].x);
        const x0 = Math.min(pts[0].x, pts[1].x);
        for (const w of windows) {
          const p = placeText({ x: 0, y: 0 }, o, w.x, w.y, parseJust(w.just));
          expect(p.vertical, `${name} ${o} window ${w.id}`).toBe(false);
          // Left-aligned text starts right of the body, right-aligned text ends left of it.
          if (p.h === "start") expect(p.x, `${name} ${o}`).toBeGreaterThanOrEqual(x1);
          if (p.h === "end") expect(p.x, `${name} ${o}`).toBeLessThanOrEqual(x0);
        }
      }
    }
  });
});

describe("moving one attribute's text (P1-12)", () => {
  it("writes the window in the part's own frame", () => {
    // R1 at R90: dragging the value 32 units right on screen is 32 units "up" (-y) in its frame... inverse of R90.
    const i = inst("res", "R90", standardOverrides("res", DEFS.res, "R90"));
    const w = movedWindow(i, DEFS.res, 3, { x: 32, y: 0 }, false)!;
    const inv = ORIENT_MAT.R90;
    // Check by mapping back: the new world anchor is the old one moved by the delta.
    const before = toWorld(i, "R90", 32, 56);
    const after = toWorld(i, "R90", w.x, w.y);
    expect([after.x - before.x, after.y - before.y]).toEqual([32, 0]);
    expect(inv).toBeDefined();
    expect(w).toMatchObject({ id: 3, just: "VTop", size: 2 });
  });
  it("Rotate while moving flips the text between horizontal and vertical", () => {
    expect(toggleVertical("Left")).toBe("VLeft");
    expect(toggleVertical("VTop")).toBe("Top");
    expect(toggleVertical("Invisible")).toBe("Invisible");
  });
});
