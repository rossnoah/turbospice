import { describe, expect, it } from "vitest";
import type { WaveDataset } from "../model/wave";
import { fmtReadout, readoutGrid, readoutTable, readoutText } from "./CursorReadout";
import { SeriesCache, dB, defaultTraces, groupDelay, groupDelayAt, interpAt, nearestIndex, phaseDeg, resolveTrace, runLabel, seriesRangeIn, unwrapDeg } from "./data";

describe("complex conversions", () => {
  it("dB and phase", () => {
    expect(dB(1, 0)).toBeCloseTo(0);
    expect(dB(0.1, 0)).toBeCloseTo(-20);
    expect(dB(Math.SQRT1_2, Math.SQRT1_2)).toBeCloseTo(0);
    expect(phaseDeg(0, -1)).toBeCloseTo(-90);
    expect(phaseDeg(1, 1)).toBeCloseTo(45);
    expect(phaseDeg(-1, 0)).toBeCloseTo(180);
  });
});

describe("cursor interpolation", () => {
  const x = new Float64Array([0, 1, 2, 4]);
  const y = new Float64Array([0, 10, 20, 0]);
  it("interpolates linearly and clamps", () => {
    expect(interpAt(x, y, 0.5, false)).toBe(5);
    expect(interpAt(x, y, 3, false)).toBe(10);
    expect(interpAt(x, y, -1, false)).toBe(0);
    expect(interpAt(x, y, 9, false)).toBe(0);
    expect(interpAt(x, y, 2, false)).toBe(20);
  });
  it("interpolates in log x", () => {
    const fx = new Float64Array([10, 1000]);
    const fy = new Float64Array([0, -40]);
    expect(interpAt(fx, fy, 100, true)).toBeCloseTo(-20);
    expect(interpAt(fx, fy, 100, false)).toBeCloseTo((-40 * 90) / 990);
  });
  it("nearest index", () => {
    expect(nearestIndex(x, 2.9)).toBe(2);
    expect(nearestIndex(x, 3.1)).toBe(3);
  });
});

function ds(): WaveDataset {
  const t = new Float64Array([0, 1, 2, 3]);
  return {
    title: "",
    analysis: "dc",
    complex: false,
    logX: false,
    variables: [
      { name: "v1", kind: "voltage" },
      { name: "V(in)", kind: "voltage" },
      { name: "V(n001)", kind: "voltage" },
      { name: "I(R1)", kind: "device_current" },
    ],
    runs: [{ params: [], points: 4, re: [t.slice().reverse(), new Float64Array([3, 2, 1, 0]), new Float64Array([0, 5, 1, 2]), new Float64Array(4)] }],
    meta: {},
  };
}

describe("group delay at a point", () => {
  it("matches the whole-sweep computation, across phase wraps and at the ends", () => {
    // A 3rd-order low-pass: the phase wraps past ±180° along the sweep.
    const n = 400;
    const f = Float64Array.from({ length: n }, (_, k) => 10 * Math.pow(10, (k / (n - 1)) * 5));
    const re = new Float64Array(n);
    const im = new Float64Array(n);
    for (let k = 0; k < n; k++) {
      const w = f[k] / 1e3;
      // 1 / (1 + jw)^3
      const ar = 1 - 3 * w * w;
      const ai = 3 * w - w * w * w;
      const d = ar * ar + ai * ai;
      re[k] = ar / d;
      im[k] = -ai / d;
    }
    const ph = unwrapDeg(Float64Array.from(re, (v, k) => phaseDeg(v, im[k])));
    const gd = groupDelay(f, ph);
    for (const fv of [1, 10, 37.5, 999, 1000, 1234.5, 5e4, 1e6, 2e6]) {
      for (const logX of [true, false]) {
        const want = interpAt(f, gd, fv, logX);
        expect(groupDelayAt(f, re, im, fv, logX)).toBeCloseTo(want, 15);
      }
    }
  });
});

describe("marching updates", () => {
  it("extends a growing run's series to match a fresh computation", () => {
    const N = 300;
    const f = Float64Array.from({ length: N }, (_, k) => 10 * Math.pow(1.05, k));
    const re = Float64Array.from(f, (x) => Math.cos(x / 50));
    const im = Float64Array.from(f, (x) => -Math.sin(x / 70));
    const mk = (n: number): WaveDataset => ({
      title: "",
      analysis: "ac",
      complex: true,
      logX: true,
      variables: [
        { name: "frequency", kind: "frequency" },
        { name: "V(out)", kind: "voltage" },
      ],
      runs: [{ params: [], points: n, re: [f.subarray(0, n), re.subarray(0, n)], im: [new Float64Array(n), im.subarray(0, n)] }],
      meta: {},
    });
    const qs = ["re", "im", "db", "mag", "phase", "phaseU"] as const;
    const before = new SeriesCache(mk(120));
    for (const q of qs) before.get(0, 1, q);
    const grown = new SeriesCache(mk(N));
    grown.grow(before, new Set([0]));
    const fresh = new SeriesCache(mk(N));
    for (const q of qs) {
      const a = grown.get(0, 1, q);
      const b = fresh.get(0, 1, q);
      expect(Array.from(a.y)).toEqual(Array.from(b.y));
      expect([a.ymin, a.ymax]).toEqual([b.ymin, b.ymax]);
      expect(a.x.length).toBe(N);
      expect(a.pyramid().range(0, N)).toEqual(b.pyramid().range(0, N));
    }
  });

  it("starts over when the leading points changed (Clear Waveforms)", () => {
    const x = Float64Array.from({ length: 50 }, (_, k) => k);
    const y = Float64Array.from({ length: 50 }, (_, k) => k * k);
    const mk = (from: number, to: number): WaveDataset => ({
      title: "",
      analysis: "tran",
      complex: false,
      logX: false,
      variables: [
        { name: "time", kind: "time" },
        { name: "V(a)", kind: "voltage" },
      ],
      runs: [{ params: [], points: to - from, re: [x.subarray(from, to), y.subarray(from, to)] }],
      meta: {},
    });
    const before = new SeriesCache(mk(0, 20));
    before.get(0, 1, "re");
    const after = new SeriesCache(mk(10, 50));
    after.grow(before, new Set([0]));
    expect(Array.from(after.get(0, 1, "re").y)).toEqual(Array.from(y.subarray(10, 50)));
    expect(after.get(0, 1, "re").ymin).toBe(100);
  });
});

describe("dataset helpers", () => {
  it("resolves names case-insensitively and bare nodes", () => {
    const d = ds();
    expect(resolveTrace(d, "v(N001)")).toBe(2);
    expect(resolveTrace(d, "n001")).toBe(2);
    expect(resolveTrace(d, "V(x)")).toBeNull();
    expect(resolveTrace(d, "v1")).toBeNull(); // the axis is not a trace
  });
  it("default trace skips input nodes", () => {
    expect(defaultTraces(ds())).toEqual(["V(n001)"]);
  });
  it("reverses descending sweeps", () => {
    const c = new SeriesCache(ds());
    const s = c.get(0, 1, "re");
    expect(Array.from(s.x)).toEqual([0, 1, 2, 3]);
    expect(Array.from(s.y)).toEqual([0, 1, 2, 3]);
    expect(seriesRangeIn(c.get(0, 2, "re"), 0.5, 2.5)).toEqual([1, 5]);
  });
  it("run labels", () => {
    expect(runLabel([["r", 2000]], 0)).toBe("r=2k");
    expect(runLabel([], 2)).toBe("Run 3");
  });
});

describe("cursor readout grid", () => {
  it("transient: Time | Value, with Δ, Freq and Slope rows", () => {
    const a = { index: 0 as const, traceName: "V(out)", color: 0, x: 1e-3, xUnit: "s", values: [{ label: "y", value: 1, unit: "V" }], runLabel: null, run: 0, runIndex: 0, runCount: 1, lineIndex: 0 };
    const b = { ...a, index: 1 as const, x: 3e-3, values: [{ label: "y", value: 2, unit: "V" }] };
    const g = readoutGrid(a, b);
    expect(g.cols).toEqual(["Time", "Value"]);
    expect(g.rows.map((r) => r.kind)).toEqual(["cursor", "cursor", "delta", "freq", "slope"]);
    expect(g.rows.map((r) => r.label)).toEqual(["1", "2", "Δ", "Freq", "Slope"]);
    expect(g.rows[0].cells).toEqual(["1\u2009ms", "1\u2009V"]);
    expect(g.rows[2].cells).toEqual(["2\u2009ms", "1\u2009V"]);
    expect(g.rows[3].cells).toEqual(["500\u2009Hz", ""]);
    expect(g.rows[4].cells).toEqual(["", "500\u2009V/s"]);
  });
  it("readout values: 5 significant digits, thin space before the unit", () => {
    expect(fmtReadout(1 / 1.5e-3, "Hz")).toBe("666.67\u2009Hz");
    expect(fmtReadout(-0.5114, "dB")).toBe("−0.511\u2009dB");
    expect(fmtReadout(-19.46, "°")).toBe("−19.46°");
    expect(fmtReadout(0, "V")).toBe("0\u2009V");
    expect(fmtReadout(NaN, "V")).toBe("");
  });
  it("AC: Freq | Mag | Phase, group delay only on request", () => {
    const base = { traceName: "V(out)", color: 0, xUnit: "Hz", runLabel: null, run: 0, runIndex: 0, runCount: 1, lineIndex: 0 };
    const vals = (m: number, p: number) => [
      { label: "Mag", value: m, unit: "dB" },
      { label: "Phase", value: p, unit: "°" },
      { label: "Group delay", value: 1e-6, unit: "s" },
    ];
    const a = { ...base, index: 0 as const, x: 10, values: vals(0, -10), complex: { re: 1, im: 0 } };
    const b = { ...base, index: 1 as const, x: 100, values: vals(-20, -55), complex: { re: 0, im: 0.1 } };
    const g = readoutGrid(a, b);
    expect(g.cols).toEqual(["Freq", "Mag", "Phase"]);
    expect(g.rows.map((r) => r.kind)).toEqual(["cursor", "cursor", "delta"]);
    expect(g.rows[2].cells).toEqual(["90\u2009Hz", "−20\u2009dB", "−45°"]);
    expect(readoutGrid(a, b, { groupDelay: true }).cols).toEqual(["Freq", "Mag", "Phase", "Grp delay"]);
  });
  it("rows keep the raw values behind their cells", () => {
    const a = { index: 0 as const, traceName: "V(out)", color: 0, x: 1e-3, xUnit: "s", values: [{ label: "y", value: 1, unit: "V" }], runLabel: null, run: 0, runIndex: 0, runCount: 1, lineIndex: 0 };
    const b = { ...a, index: 1 as const, x: 3e-3, values: [{ label: "y", value: 2, unit: "V" }] };
    const g = readoutGrid(a, b);
    expect(g.rows[0].vals).toEqual([{ v: 1e-3, unit: "s" }, { v: 1, unit: "V" }]);
    expect(g.rows[3].vals).toEqual([{ v: 500, unit: "Hz" }, null]);
    expect(g.rows[4].vals).toEqual([null, { v: 500, unit: "V/s" }]);
  });
  it("comparison table: a row per quantity, columns 1 | 2 | Δ; 1/Δt and Slope only under Δ", () => {
    const a = { index: 0 as const, traceName: "V(out)", color: 0, x: 1e-3, xUnit: "s", values: [{ label: "y", value: 1, unit: "V" }], runLabel: null, run: 0, runIndex: 0, runCount: 1, lineIndex: 0 };
    const b = { ...a, index: 1 as const, x: 3e-3, values: [{ label: "y", value: 2, unit: "V" }] };
    const t = readoutTable(readoutGrid(a, b));
    expect(t.cursors).toEqual([0, 1]);
    expect(t.delta).toBe(true);
    expect(t.rows.map((r) => r.label)).toEqual(["Time", "Value", "1/Δt", "Slope"]);
    expect(t.rows[0].cells).toEqual(["1\u2009ms", "3\u2009ms", "2\u2009ms"]);
    expect(t.rows[2].cells).toEqual(["", "", "500\u2009Hz"]);
    expect(readoutText([a, b], readoutGrid(a, b)).split("\n")).toEqual([
      "\tCursor 1: V(out)\tCursor 2: V(out)\tΔ (2−1)",
      "Time\t1 ms\t3 ms\t2 ms",
      "Value\t1 V\t2 V\t1 V",
      "1/Δt\t\t\t500 Hz",
      "Slope\t\t\t500 V/s",
    ]);
    // One cursor: just its column.
    const one = readoutTable(readoutGrid(null, b));
    expect(one.cursors).toEqual([1]);
    expect(one.delta).toBe(false);
    expect(one.rows[1].cells).toEqual(["2\u2009V"]);
    // Fewer digits for the narrow dock.
    const ac = { ...a, xUnit: "Hz", x: 17782.8 };
    expect(readoutTable(readoutGrid(ac, null), 4).rows[0].cells).toEqual(["17.78\u2009kHz"]);
    // dB and degrees: fixed decimals so the column lines up.
    const bode = { ...ac, values: [{ label: "Mag", value: -20.9991, unit: "dB" }, { label: "Phase", value: -0.0001, unit: "°" }] };
    expect(readoutTable(readoutGrid(bode, null), 4).rows.slice(1).map((r) => r.cells[0])).toEqual(["−21.00\u2009dB", "0.00°"]);
    expect(readoutTable(readoutGrid(bode, null)).rows[1].cells[0]).toBe("−20.999\u2009dB");
  });
  it("one cursor: just its row", () => {
    const a = { index: 1 as const, traceName: "I(R1)", color: 0, x: 0.5, xUnit: "s", values: [{ label: "y", value: 2e-3, unit: "A" }], runLabel: null, run: 0, runIndex: 0, runCount: 1, lineIndex: 0 };
    const g = readoutGrid(null, a);
    expect(g.rows).toHaveLength(1);
    expect(g.rows[0].label).toBe("2");
  });
});
