import { describe, expect, it } from "vitest";
import type { SymbolDef, SymbolInstance, Wire } from "../model/schematic";
import { declutterLabels, segmentHitsRect } from "./declutter";
import type { PlacedText, SymbolGeom } from "./scene";

const text = (role: PlacedText["role"], attrId: number, x0: number, y0: number, w = 32, h = 20): PlacedText => ({
  text: "V1",
  em: 20,
  place: { x: x0, y: y0, vertical: false, h: "start", v: "top" },
  box: { x0, y0, x1: x0 + w, y1: y0 + h },
  role,
  attrId,
});

const geom = (id: string, body: { x0: number; y0: number; x1: number; y1: number }, texts: PlacedText[], windows: SymbolInstance["windows"] = []): SymbolGeom => ({
  inst: { id, name: "voltage", x: body.x0, y: body.y0, orient: "R0", windows, attrs: [] } as SymbolInstance,
  def: { windows: [] } as unknown as SymbolDef,
  pins: [],
  body,
  texts,
  windows: [],
});

const wire = (x1: number, y1: number, x2: number, y2: number): Wire => ({ id: `w${x1}${y1}`, x1, y1, x2, y2 }) as Wire;

describe("label decluttering (G-16)", () => {
  it("clips segments against rectangles", () => {
    const r = { x0: 0, y0: 0, x1: 10, y1: 10 };
    expect(segmentHitsRect({ x1: -5, y1: 5, x2: 15, y2: 5 }, r)).toBe(true);
    expect(segmentHitsRect({ x1: -5, y1: 15, x2: 15, y2: 15 }, r)).toBe(false);
    expect(segmentHitsRect({ x1: -5, y1: -5, x2: 15, y2: 15 }, r)).toBe(true);
  });

  it("moves an instance name off a wire and a data label, but not far", () => {
    const t = text("inst", 0, 100, 90);
    const g = geom("s1", { x0: 60, y0: 100, x1: 96, y1: 160 }, [t]);
    const moved = declutterLabels([g], [wire(80, 100, 80, 60), wire(80, 96, 200, 96)], [{ x0: 120, y0: 86, x1: 132, y1: 106 }]);
    expect(moved).toBe(1);
    expect(t.nudged).toBeDefined();
    expect(Math.abs(t.nudged!.dx) + Math.abs(t.nudged!.dy)).toBeLessThanOrEqual(64);
    // The new box is clear of the horizontal wire.
    expect(segmentHitsRect({ x1: 80, y1: 96, x2: 200, y2: 96 }, { x0: t.box.x0 + 3, y0: t.box.y0 + 3, x1: t.box.x1 - 3, y1: t.box.y1 - 3 })).toBe(false);
    expect(t.place.x - 100).toBe(t.nudged!.dx);
  });

  it("separates two parts' labels that overlap", () => {
    const a = text("value", 3, 100, 100, 48);
    const b = text("inst", 0, 110, 104, 48);
    const ga = geom("a", { x0: 40, y0: 90, x1: 90, y1: 140 }, [a]);
    const gb = geom("b", { x0: 170, y0: 90, x1: 220, y1: 140 }, [b]);
    declutterLabels([ga, gb], [], []);
    const ov = Math.max(0, Math.min(a.box.x1, b.box.x1) - Math.max(a.box.x0, b.box.x0)) * Math.max(0, Math.min(a.box.y1, b.box.y1) - Math.max(a.box.y0, b.box.y0));
    expect(ov).toBe(0);
  });

  it("leaves clear and hidden labels alone", () => {
    const clear = text("inst", 0, 300, 300);
    const hidden = { ...text("value", 3, 100, 90), hidden: true };
    const g1 = geom("c", { x0: 260, y0: 300, x1: 290, y1: 340 }, [clear]);
    const g2 = geom("u", { x0: 60, y0: 100, x1: 96, y1: 160 }, [hidden], [{ id: 3, x: 40, y: -10, just: "Left", size: 2 }]);
    expect(declutterLabels([g1, g2], [wire(80, 96, 200, 96)], [])).toBe(0);
    expect(clear.nudged).toBeUndefined();
    expect(hidden.box.x0).toBe(100);
  });
});
