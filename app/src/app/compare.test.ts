import { describe, expect, it } from "vitest";
import type { WaveDataset } from "../model/wave";
import { compareDatasets, isReference } from "./compare";

const f = (a: number[]) => Float64Array.from(a);

function ds(x: number[], ys: Record<string, number[]>, runs = 1): WaveDataset {
  return {
    title: "t",
    analysis: "tran",
    complex: false,
    logX: false,
    meta: {},
    variables: [{ name: "time", kind: "time" }, ...Object.keys(ys).map((name) => ({ name, kind: "voltage" as const }))],
    runs: Array.from({ length: runs }, () => ({ params: [], points: x.length, re: [f(x), ...Object.values(ys).map(f)] })),
  };
}

describe("compareDatasets", () => {
  it("resamples LTspice onto our axis and finds the largest difference", () => {
    const ours = ds([0, 1, 2, 3], { "V(out)": [0, 1, 2, 3], "V(a)": [1, 1, 1, 1] });
    const theirs = ds([0, 2, 3], { "v(out)": [0, 2, 3.5], "V(b)": [0, 0, 0] });
    const c = compareDatasets(ours, theirs);
    expect(c.ds.variables.map((v) => v.name)).toEqual(["time", "V(out)", "V(a)", "V(out) [LTspice]"]);
    expect([...c.ds.runs[0].re[3]]).toEqual([0, 1, 2, 3.5]);
    expect(c.rows).toHaveLength(1);
    expect(c.rows[0]).toMatchObject({ name: "V(out)", maxAbs: 0.5, at: 3, run: 0 });
    expect(c.rows[0].rel).toBeCloseTo(0.5 / 3.5);
    expect(c.onlyOurs).toEqual(["V(a)"]);
    expect(c.onlyTheirs).toEqual(["V(b)"]);
    expect(isReference(c.ds.variables[3].name)).toBe(true);
  });

  it("replaces an earlier comparison and handles negative LTspice times and steps", () => {
    const ours = ds([0, 1, 2], { "V(out)": [0, 1, 2] }, 2);
    const theirs = ds([0, -1, 2], { "V(out)": [0, 1, 2] }, 3);
    const first = compareDatasets(ours, theirs);
    const again = compareDatasets(first.ds, theirs);
    expect(again.ds.variables).toHaveLength(3);
    expect(again.runs).toBe(2);
    expect(again.rows[0].maxAbs).toBe(0);
  });

  it("compares complex data by the magnitude of the difference", () => {
    const mk = (re: number[], im: number[]): WaveDataset => ({
      ...ds([1, 10], { "V(o)": re }),
      analysis: "ac",
      complex: true,
      runs: [{ params: [], points: 2, re: [f([1, 10]), f(re)], im: [f([0, 0]), f(im)] }],
    });
    const c = compareDatasets(mk([1, 0], [0, 1]), mk([1, 0], [0, 0.5]));
    expect(c.rows[0].maxAbs).toBeCloseTo(0.5);
    expect([...c.ds.runs[0].im![2]]).toEqual([0, 0.5]);
  });

  it("refuses a different analysis", () => {
    expect(() => compareDatasets(ds([0], { a: [0] }), { ...ds([0], { a: [0] }), analysis: "ac" })).toThrow(/different analysis/);
  });
});
