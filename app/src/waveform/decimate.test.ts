import { describe, expect, it } from "vitest";
import { MinMaxPyramid, decimate, lowerBound, upperBound, visibleRange } from "./decimate";

function rng(seed: number) {
  let s = seed >>> 0;
  return () => {
    s = (s * 1664525 + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

function bruteMinMax(y: ArrayLike<number>, a: number, b: number): [number, number] {
  let mn = Infinity;
  let mx = -Infinity;
  for (let i = a; i < b; i++) {
    if (y[i] < mn) mn = y[i];
    if (y[i] > mx) mx = y[i];
  }
  return [mn, mx];
}

describe("MinMaxPyramid", () => {
  it("matches brute force on random ranges", () => {
    const r = rng(1);
    const n = 300_000;
    const y = new Float64Array(n);
    for (let i = 0; i < n; i++) y[i] = Math.sin(i * 0.001) + (r() - 0.5) * 0.1;
    const p = new MinMaxPyramid(y);
    expect(p.levels.length).toBeGreaterThanOrEqual(2);
    for (let k = 0; k < 400; k++) {
      const a = Math.floor(r() * n);
      const b = a + Math.floor(r() * (n - a)) + 1;
      expect(p.range(a, b)).toEqual(bruteMinMax(y, a, b));
    }
    expect(p.range(0, n)).toEqual(bruteMinMax(y, 0, n));
  });

  it("handles tiny arrays, empty ranges and NaN", () => {
    const y = new Float64Array([3, NaN, -2, 5]);
    const p = new MinMaxPyramid(y);
    expect(p.range(0, 4)).toEqual([-2, 5]);
    expect(p.range(2, 2)).toEqual([Infinity, -Infinity]);
    expect(p.range(1, 2)).toEqual([Infinity, -Infinity]);
  });
});

describe("binary search", () => {
  const x = new Float64Array([0, 1, 1, 2, 3]);
  it("lower/upper bound with duplicates", () => {
    expect(lowerBound(x, 1)).toBe(1);
    expect(upperBound(x, 1)).toBe(3);
    expect(lowerBound(x, -1)).toBe(0);
    expect(lowerBound(x, 9)).toBe(5);
  });
  it("visible range includes one neighbour each side", () => {
    expect(visibleRange(x, 1.5, 2.5)).toEqual([2, 5]);
    expect(visibleRange(x, -5, 10)).toEqual([0, 5]);
  });
});

describe("decimate", () => {
  const n = 200_000;
  const x = new Float64Array(n);
  const y = new Float64Array(n);
  const r = rng(7);
  for (let i = 0; i < n; i++) {
    x[i] = i * 1e-6 + (i > 0 ? r() * 1e-7 : 0);
    y[i] = Math.sin(i * 0.0005) * 2 + (r() < 0.001 ? 10 * (r() - 0.5) : 0); // sparse spikes
  }
  const pyramid = new MinMaxPyramid(y);
  const px0 = 50;
  const px1 = 850;
  const mk = (xmin: number, xmax: number) => {
    const toPx = (v: number) => px0 + ((v - xmin) / (xmax - xmin)) * (px1 - px0);
    const fromPx = (p: number) => xmin + ((p - px0) / (px1 - px0)) * (xmax - xmin);
    return { toPx, fromPx };
  };

  it("preserves the per-column envelope (spikes are never lost)", () => {
    const xmin = x[1000];
    const xmax = x[n - 1000];
    const { toPx, fromPx } = mk(xmin, xmax);
    const poly = decimate({ x, y, pyramid, xmin, xmax, px0, px1, xToPx: toPx, pxToX: fromPx });
    expect(poly.raw).toBe(false);
    expect(poly.count).toBeLessThanOrEqual((px1 - px0) * 4 + 2);
    // Brute force per column.
    const cols = px1 - px0;
    const want: [number, number][] = Array.from({ length: cols }, () => [Infinity, -Infinity]);
    for (let i = 0; i < n; i++) {
      if (x[i] < xmin || x[i] > xmax) continue;
      const c = Math.min(cols - 1, Math.floor(toPx(x[i]) - px0));
      if (y[i] < want[c][0]) want[c][0] = y[i];
      if (y[i] > want[c][1]) want[c][1] = y[i];
    }
    const got: [number, number][] = Array.from({ length: cols }, () => [Infinity, -Infinity]);
    for (let k = 0; k < poly.count; k++) {
      const p = poly.pts[2 * k];
      if (p < px0 || p >= px1) continue;
      const c = Math.floor(p - px0);
      const v = poly.pts[2 * k + 1];
      if (v < got[c][0]) got[c][0] = v;
      if (v > got[c][1]) got[c][1] = v;
    }
    for (let c = 0; c < cols; c++) {
      if (want[c][0] === Infinity) continue;
      // The column's envelope must cover all data in the column; it may include
      // at most the samples straddling the column edges.
      expect(got[c][0]).toBeLessThanOrEqual(want[c][0]);
      expect(got[c][1]).toBeGreaterThanOrEqual(want[c][1]);
    }
    // Global extremes are exact.
    const all = bruteMinMax(y, lowerBound(x, xmin), upperBound(x, xmax));
    let gmn = Infinity;
    let gmx = -Infinity;
    for (let k = 1; k < poly.count - 1; k++) {
      gmn = Math.min(gmn, poly.pts[2 * k + 1]);
      gmx = Math.max(gmx, poly.pts[2 * k + 1]);
    }
    expect(gmn).toBe(all[0]);
    expect(gmx).toBe(all[1]);
  });

  it("emits raw points when zoomed in", () => {
    const xmin = x[5000];
    const xmax = x[5300];
    const { toPx, fromPx } = mk(xmin, xmax);
    const poly = decimate({ x, y, pyramid, xmin, xmax, px0, px1, xToPx: toPx, pxToX: fromPx });
    expect(poly.raw).toBe(true);
    expect(poly.count).toBe(303);
    expect(poly.pts[1]).toBe(y[4999]);
    expect(poly.pts[2 * 302 + 1]).toBe(y[5301]);
  });

  it("works with a log x mapping", () => {
    const m = 100_000;
    const fx = new Float64Array(m);
    const fy = new Float64Array(m);
    for (let i = 0; i < m; i++) {
      fx[i] = 10 * Math.pow(10, (i / (m - 1)) * 5);
      fy[i] = -20 * Math.log10(fx[i] / 1000 + 1);
    }
    const pyr = new MinMaxPyramid(fy);
    const l0 = 1;
    const l1 = 6;
    const toPx = (v: number) => px0 + ((Math.log10(v) - l0) / (l1 - l0)) * (px1 - px0);
    const fromPx = (p: number) => Math.pow(10, l0 + ((p - px0) / (px1 - px0)) * (l1 - l0));
    const poly = decimate({ x: fx, y: fy, pyramid: pyr, xmin: 10, xmax: 1e6, px0, px1, xToPx: toPx, pxToX: fromPx });
    expect(poly.raw).toBe(false);
    // Monotone decreasing data: polyline x must be non-decreasing and y non-increasing.
    for (let k = 1; k < poly.count; k++) {
      expect(poly.pts[2 * k]).toBeGreaterThanOrEqual(poly.pts[2 * k - 2] - 1e-9);
      expect(poly.pts[2 * k + 1]).toBeLessThanOrEqual(poly.pts[2 * k - 1] + 1e-12);
    }
  });

  it("is fast for 10M points at full zoom-out", () => {
    const big = 10_000_000;
    const bx = new Float64Array(big);
    const by = new Float64Array(big);
    for (let i = 0; i < big; i++) {
      bx[i] = i;
      by[i] = (i * 2654435761) % 1000;
    }
    const pyr = new MinMaxPyramid(by);
    const { toPx, fromPx } = { toPx: (v: number) => (v / big) * 2000, fromPx: (p: number) => (p / 2000) * big };
    const t0 = performance.now();
    for (let k = 0; k < 10; k++) decimate({ x: bx, y: by, pyramid: pyr, xmin: 0, xmax: big, px0: 0, px1: 2000, xToPx: toPx, pxToX: fromPx });
    const per = (performance.now() - t0) / 10;
    expect(per).toBeLessThan(50);
  });
});
