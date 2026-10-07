import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { WaveDataset } from "../model/wave";
import { parseRaw } from "../temp/raw";
import { integrateTrace, subdivisions } from "./integrate";

const data = join(__dirname, "../../../crates/tspice-wave/tests/data");

interface Golden {
  file: string;
  cases: { trace: string; runs: { from: number; to: number; avg: number; rms: number }[] }[];
}

const rel = (a: number, b: number) => Math.abs(a - b) / Math.max(Math.abs(a), Math.abs(b), 1e-30);

describe("integrate matches tspice-wave .meas AVG/RMS", () => {
  const golden = JSON.parse(readFileSync(join(data, "integrate_golden.json"), "utf8")) as Golden;
  const ds = parseRaw(new Uint8Array(readFileSync(join(data, golden.file))));
  for (const c of golden.cases) {
    it(c.trace, () => {
      c.runs.forEach((g, run) => {
        const r = integrateTrace(ds, c.trace, g.from, g.to, [run]);
        expect(r).not.toBeNull();
        const row = r!.rows[0];
        expect(rel(row.avg!, g.avg), `avg run ${run}: ${row.avg} vs ${g.avg}`).toBeLessThan(1e-9);
        if (row.rms !== undefined) expect(rel(row.rms, g.rms), `rms run ${run}`).toBeLessThan(1e-9);
      });
    });
  }
  it("reports RMS only for volts and amps, one row per run", () => {
    const p = integrateTrace(ds, "V(out)*I(R1)", 0, 1e-4, [0, 1])!;
    expect(p.unit).toBe("W");
    expect(p.rows.length).toBe(2);
    expect(p.rows[0].rms).toBeUndefined();
    expect(p.rows[0].avg).toBeDefined();
    const v = integrateTrace(ds, "V(out)", 0, 1e-4, [0, 1])!;
    expect(v.rows.every((r) => r.rms !== undefined)).toBe(true);
    expect(v.rows[1].label).toMatch(/R=3k|Run 2/i);
  });
  it("subdivisions follow .meas", () => {
    expect(subdivisions(999)).toBe(100);
    expect(subdivisions(1000)).toBe(10);
  });
});

describe("AC and noise", () => {
  // One-pole low-pass with fc = 1 kHz: H = 1/(1 + j f/fc).
  const f = Array.from({ length: 401 }, (_, i) => 10 ** (1 + (4 * i) / 400));
  const H = f.map((x) => {
    const d = 1 + (x / 1e3) ** 2;
    return [1 / d, -(x / 1e3) / d];
  });
  const ac: WaveDataset = {
    title: "",
    analysis: "ac",
    complex: true,
    logX: true,
    variables: [
      { name: "frequency", kind: "frequency" },
      { name: "V(out)", kind: "voltage" },
    ],
    runs: [{ params: [], points: f.length, re: [new Float64Array(f), new Float64Array(H.map((h) => h[0]))], im: [new Float64Array(f.length), new Float64Array(H.map((h) => h[1]))] }],
    meta: {},
  };
  it("−3 dB bandwidth and power bandwidth of a one-pole low-pass", () => {
    const r = integrateTrace(ac, "V(out)", 10, 1e5, [0])!;
    expect(r.kind).toBe("ac");
    const row = r.rows[0];
    expect(row.bwHi!).toBeGreaterThan(990);
    expect(row.bwHi!).toBeLessThan(1010);
    expect(row.bwLo).toBeNull();
    // Equivalent noise bandwidth of a one-pole filter: (π/2)·fc (minus the 10 Hz … 100 kHz truncation).
    expect(row.bwPower!).toBeGreaterThan(1500);
    expect(row.bwPower!).toBeLessThan(1580);
  });
  it("total RMS noise", () => {
    const n = 1001;
    const fr = Array.from({ length: n }, (_, i) => 1 + i * 99);
    const noise: WaveDataset = {
      title: "",
      analysis: "noise",
      complex: false,
      logX: false,
      variables: [
        { name: "frequency", kind: "frequency" },
        { name: "V(onoise)", kind: "voltage" },
      ],
      runs: [{ params: [], points: n, re: [new Float64Array(fr), new Float64Array(n).fill(1e-8)] }],
      meta: {},
    };
    const r = integrateTrace(noise, "V(onoise)", 1, 99001, [0])!;
    // white 10 nV/√Hz over 99 kHz
    expect(r.rows[0].total!).toBeCloseTo(1e-8 * Math.sqrt(99000), 12);
  });
});
