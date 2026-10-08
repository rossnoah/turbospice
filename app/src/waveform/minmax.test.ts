import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { parseRaw } from "../temp/raw";
import { WaveformController } from "./controller";
import { decimate, MinMaxPyramid } from "./decimate";
import { minMaxInRange } from "./minmax";

describe("minMaxInRange", () => {
  const x = Float64Array.from({ length: 11 }, (_, i) => i);
  const y = Float64Array.from([0, 3, -1, 5, 2, 2, 2, -4, 1, 0, 6]);

  it("finds the extremes of the samples inside the range (either order)", () => {
    expect(minMaxInRange(x, y, 1, 6)).toEqual({ min: { i: 2, x: 2, y: -1 }, max: { i: 3, x: 3, y: 5 } });
    expect(minMaxInRange(x, y, 6, 1)).toEqual(minMaxInRange(x, y, 1, 6));
    expect(minMaxInRange(x, y, 0, 10)!.max.x).toBe(10);
  });

  it("spreads a flat range over its ends instead of stacking the cursors", () => {
    const r = minMaxInRange(x, y, 4, 6)!;
    expect(r.min.x).toBe(4);
    expect(r.max.x).toBe(6);
    expect(r.max.y - r.min.y).toBe(0);
  });

  it("uses the samples around a range that holds none, and skips NaN", () => {
    expect(minMaxInRange(x, y, 3.2, 3.6)).toEqual({ min: { i: 4, x: 4, y: 2 }, max: { i: 3, x: 3, y: 5 } });
    expect(minMaxInRange(x, Float64Array.from(y, (v, i) => (i === 3 ? NaN : v)), 1, 6)!.max.x).toBe(1);
    expect(minMaxInRange([], [], 0, 1)).toBeNull();
    expect(minMaxInRange(x, new Float64Array(11).fill(NaN), 0, 10)).toBeNull();
  });

  it("uses the true samples, not the decimated min/max buckets", () => {
    // 200k samples with one narrow spike: a drawing decimated to 100 px merges
    // it into a bucket spanning ~2000 samples, whose x is not the spike's.
    const n = 200_000;
    const xs = Float64Array.from({ length: n }, (_, i) => i * 1e-6);
    const ys = Float64Array.from({ length: n }, (_, i) => Math.sin(i / 5000) * 0.5);
    ys[123_457] = 9;
    ys[54_321] = -7;
    const span = xs[n - 1];
    const poly = decimate({ x: xs, y: ys, pyramid: new MinMaxPyramid(ys), xmin: 0, xmax: span, px0: 0, px1: 100, xToPx: (v) => (v / span) * 100, pxToX: (p) => (p / 100) * span });
    expect(poly.raw).toBe(false);
    // The drawing has the spike's height, but only at a pixel column, not at the sample's x.
    let best = 0;
    for (let k = 1; k < poly.count; k++) if (poly.pts[2 * k + 1] > poly.pts[2 * best + 1]) best = k;
    expect(poly.pts[2 * best + 1]).toBe(9);
    expect((poly.pts[2 * best] / 100) * span).not.toBe(xs[123_457]);
    const r = minMaxInRange(xs, ys, 0, span)!;
    expect(r.max.i).toBe(123_457);
    expect(r.max.x).toBe(xs[123_457]);
    expect(r.min.i).toBe(54_321);
    // A sub-range excluding the spike finds the sine's own peak.
    expect(minMaxInRange(xs, ys, 0, 0.05)!.max.y).toBeCloseTo(0.5, 3);
  });
});

describe("Min/Max Cursors on a waveform", () => {
  const load = (name: string) => parseRaw(new Uint8Array(readFileSync(join(__dirname, "../../fixtures", name))));

  it("puts cursor 1 on the minimum and cursor 2 on the maximum; Δ is peak-to-peak", () => {
    const d = WaveformController.fromDataset(load("rc_tran.raw"), null);
    d.addTraces(["V(out)"]);
    const id = d.state.panes[0].traces[0].id;
    const mm = d.minMaxCursors(id, 0.4e-3, 1.4e-3)!;
    expect(mm).toBeTruthy();
    const a = d.cursorReading(0)!;
    const b = d.cursorReading(1)!;
    expect(a.x).toBe(mm.min.x);
    expect(b.x).toBe(mm.max.x);
    expect(b.values[0].value - a.values[0].value).toBeCloseTo(mm.max.y - mm.min.y, 9);
    expect(mm.max.y).toBeGreaterThan(mm.min.y);
    // Moving them: a new range moves both cursors.
    d.minMaxCursors(id, 2e-3, 2.2e-3);
    expect(d.cursorReading(0)!.x).toBeGreaterThanOrEqual(2e-3 - 1e-9);
    expect(d.state.cursors.every((c) => c?.traceId === id)).toBe(true);
  });

  it("uses the plotted magnitude (dB) for AC data", () => {
    const d = WaveformController.fromDataset(load("rc_ac.raw"), null);
    d.addTraces(["V(out)"]);
    const id = d.state.panes[0].traces[0].id;
    const mm = d.minMaxCursors(id, 10, 1e6)!;
    // A low-pass: max at the low end, min at the high end, in dB.
    expect(mm.max.x).toBeLessThan(mm.min.x);
    expect(mm.max.y).toBeLessThanOrEqual(0.1);
    expect(mm.min.y).toBeLessThan(-20);
    expect(d.cursorReading(0)!.values[0].label).toBe("Mag");
  });
});
