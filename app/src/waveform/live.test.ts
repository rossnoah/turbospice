import { describe, expect, it } from "vitest";
import { LiveDataset, type LiveChunk } from "./live";

const vars = [
  { name: "time", kind: "time" as const },
  { name: "V(out)", kind: "voltage" as const },
];

function chunk(runs: { start: number; t: number[]; params?: [string, number][] }[]): LiveChunk {
  return {
    analysis: "tran",
    complex: false,
    variables: vars,
    runs: runs.map((r) => ({
      params: r.params ?? [],
      start: r.start,
      points: r.t.length,
      re: [Float64Array.from(r.t), Float64Array.from(r.t.map((x) => 2 * x))],
    })),
  };
}

describe("LiveDataset", () => {
  it("appends chunks and grows past its initial capacity", () => {
    const l = new LiveDataset("/x.asc");
    expect(l.dataset(null)).toBeNull();
    const a = Array.from({ length: 1500 }, (_, i) => i);
    expect(l.add(chunk([{ start: 0, t: a }]))).toBe(true);
    expect(l.add(chunk([{ start: 1500, t: [1500, 1501] }]))).toBe(true);
    // A stale chunk (wrong start) is ignored.
    expect(l.add(chunk([{ start: 10, t: [99] }]))).toBe(false);
    expect(l.have()).toEqual([1502]);
    const ds = l.dataset(null)!;
    expect(ds.runs[0].points).toBe(1502);
    expect(ds.runs[0].re[1][1501]).toBe(3002);
    expect(ds.xSpan).toBeUndefined();
  });

  it("estimates the end of the X axis", () => {
    const l = new LiveDataset("/x.asc");
    l.add(chunk([{ start: 0, t: [0, 1, 2] }]));
    expect(l.estimateXEnd(0.2, 2)).toBeCloseTo(10);
    expect(l.dataset(10)!.xSpan).toEqual({ min: 0, max: 10 });
    // Stepped: the first finished run gives the span.
    l.add(chunk([{ start: 3, t: [] }, { start: 0, t: [0], params: [["r", 2]] }]));
    expect(l.estimateXEnd(0.6, 0)).toBe(2);
    expect(l.dataset(null)!.runs[1].params).toEqual([["r", 2]]);
  });
});
