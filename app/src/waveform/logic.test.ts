import { describe, expect, it } from "vitest";
import type { WaveDataset, WaveDigital } from "../model/wave";
import { WaveformController } from "./controller";
import { readoutGrid } from "./CursorReadout";
import {
  attachDigitalJson,
  bitChar,
  changeIndex,
  clipDigital,
  decodeDigital,
  digitalFor,
  formatValue,
  formatWord,
  levelOf,
  nextEdge,
  numericValue,
  probeExpr,
  snapEdge,
  valueAt,
} from "./logic";
import { LANE_MIN, laneAt, logicLanes, logicLanesMinHeight, logicSegments } from "./logicRender";
import { buildPaneModel } from "./plotmodel";
import { SeriesCache } from "./data";

/** A bit signal: 0 at 0, 1 at 1, X at 3, 0 at 4, Z at 6. */
function clk(): WaveDigital {
  return decodeDigital({ name: "D(clk)", width: 1, bits: [], t: [0, 1, 3, 4, 6], a: [0, 1, 1, 0, 0], b: [0, 0, 1, 0, 1] });
}

/** A 4-bit bus: 0, 5, 0xF, X in bit 1 (aval 2, bval 2), all Z. */
function bus(): WaveDigital {
  return decodeDigital({ name: "D(q)", width: 4, bits: ["D(q[3])", "D(q[2])", "D(q[1])", "D(q[0])"], t: [0, 2, 5, 7, 8], a: [0, 5, 15, 2, 0], b: [0, 0, 0, 2, 15] });
}

function dataset(): WaveDataset {
  const t = Float64Array.from({ length: 11 }, (_, i) => i);
  const dclk = Float64Array.from(t, (x) => (x >= 1 && x < 3 ? 1 : x >= 3 && x < 4 ? 0.5 : x >= 6 ? 0.5 : 0));
  const dq = Float64Array.from(t, (x) => (x >= 7 ? -1 : x >= 5 ? 15 : x >= 2 ? 5 : 0));
  const vout = Float64Array.from(t, (x) => x / 10);
  return {
    title: "t",
    analysis: "tran",
    complex: false,
    logX: false,
    variables: [
      { name: "time", kind: "time" },
      { name: "V(out)", kind: "voltage" },
      { name: "D(clk)", kind: "voltage" },
      { name: "D(q)", kind: "voltage" },
      { name: "D(q[1])", kind: "voltage" },
    ],
    runs: [{ params: [], points: 11, re: [t, vout, dclk, dq, dq], digital: [clk(), bus(), decodeDigital({ name: "D(q[1])", width: 1, bits: [], t: [0], a: [0], b: [0] })] }],
    meta: {},
  };
}

describe("digital change lists", () => {
  it("looks values up by time", () => {
    const s = clk();
    expect(changeIndex(s, -1)).toBe(-1);
    expect(changeIndex(s, 1)).toBe(1);
    expect(changeIndex(s, 2.9)).toBe(1);
    expect(bitChar(valueAt(s, 3.5)!)).toBe("X");
    expect(bitChar(valueAt(s, 9)!)).toBe("Z");
    expect(bitChar(valueAt(s, -5)!)).toBe("0");
  });
  it("writes words in every radix, X and Z included", () => {
    const q = bus();
    const w = (t: number) => valueAt(q, t)!;
    expect(formatWord(q, w(3))).toBe("5");
    expect(formatWord(q, w(6))).toBe("F");
    expect(formatWord(q, w(6), "hex", true)).toBe("Fh");
    expect(formatWord(q, w(6), "dec")).toBe("15");
    expect(formatWord(q, w(6), "sdec")).toBe("-1");
    expect(formatWord(q, w(3), "bin")).toBe("0101");
    expect(formatWord(q, w(7.5))).toBe("X");
    expect(formatWord(q, w(7.5), "bin")).toBe("00X0");
    expect(formatWord(q, w(9))).toBe("Z");
    expect(levelOf(q, w(9)).kind).toBe("Z");
    expect(numericValue(q, w(6))).toBe(15);
    expect(Number.isNaN(numericValue(q, w(7.5)))).toBe(true);
    expect(numericValue(clk(), valueAt(clk(), 3.5)!)).toBe(0.5);
    expect(formatValue(0xabn, 8, "hex")).toBe("AB");
    // 64-bit words stay exact (sent as decimal strings)
    const wide = decodeDigital({ name: "D(w)", width: 64, bits: [], t: [0], a: ["18446744073709551615"], b: [0] });
    expect(formatWord(wide, valueAt(wide, 0)!)).toBe("FFFFFFFFFFFFFFFF");
  });
  it("steps and snaps to edges", () => {
    const s = clk();
    expect(nextEdge(s, 0, 1)).toBe(1);
    expect(nextEdge(s, 1, 1)).toBe(3);
    expect(nextEdge(s, 6, 1)).toBeNull();
    expect(nextEdge(s, 3.5, -1)).toBe(3);
    expect(nextEdge(s, 3, -1)).toBe(1);
    expect(nextEdge(s, 1, -1)).toBeNull();
    expect(snapEdge(s, 3.1, 0.2)).toBe(3);
    expect(snapEdge(s, 3.5, 0.2)).toBeNull();
  });
  it("clips and attaches", () => {
    const c = clipDigital(clk(), 3.5);
    expect(Array.from(c.t)).toEqual([3.5, 4, 6]);
    expect(bitChar(valueAt(c, 3.5)!)).toBe("X");
    const ds = dataset();
    delete ds.runs[0].digital;
    attachDigitalJson(ds, [{ traces: [{ name: "D(a)", width: 1, bits: [], t: [0, 1], a: [0, 1], b: [0, 0] }] }]);
    expect(digitalFor(ds, 0, "d( a )")?.name).toBe("D(a)");
    expect(digitalFor(ds, 0, "V(a)")).toBeNull();
  });
  it("probes a logic net as its logic trace", () => {
    const ds = dataset();
    expect(probeExpr(ds, "V(clk)")).toBe("D(clk)");
    expect(probeExpr(ds, "V(out)")).toBe("V(out)");
    expect(probeExpr(ds, "I(R1)")).toBe("I(R1)");
  });
  it("probes a net with analog parts on it as its voltage (MixedNets)", () => {
    const ds = { ...dataset(), meta: { MixedNets: "q CLK" } };
    expect(probeExpr(ds, "V(clk)")).toBe("V(clk)");
  });
});

describe("logic lanes", () => {
  it("stack from the top and find the lane under a point", () => {
    expect(logicLanes(0, 100, 2)).toEqual([
      { top: 0, bot: 40 },
      { top: 40, bot: 80 },
    ]);
    expect(logicLanes(0, 60, 3).map((l) => l.bot)).toEqual([20, 40, 60]);
    expect(laneAt(0, 100, 2, 50)).toBe(1);
    expect(laneAt(0, 100, 2, 90)).toBe(-1);
  });
  it("never shrink below LANE_MIN: lanes that don't fit are left out, never overlapped", () => {
    // 9 lanes (a bus expanded into bits) in a 100 px pane
    const boxes = logicLanes(0, 100, 9);
    expect(boxes.length).toBe(Math.floor(100 / LANE_MIN));
    for (const b of boxes) expect(b.bot - b.top).toBeGreaterThanOrEqual(LANE_MIN);
    for (let i = 1; i < boxes.length; i++) expect(boxes[i].top).toBeGreaterThanOrEqual(boxes[i - 1].bot);
    expect(boxes[boxes.length - 1].bot).toBeLessThanOrEqual(100);
    expect(laneAt(0, 100, 9, 99)).toBe(-1);
    // the minimum plot height shows them all
    expect(logicLanes(0, logicLanesMinHeight(9), 9).length).toBe(9);
  });
  it("split a signal into drawable pieces and busy bands", () => {
    const s = clk();
    // 10 px per second over [0, 10]
    const segs = logicSegments(s, (t) => t * 10, (p) => p / 10, 0, 100, 10);
    expect(segs.map((g) => [g.p0, g.p1, g.k])).toEqual([
      [0, 10, 0],
      [10, 30, 1],
      [30, 40, 2],
      [40, 60, 3],
      [60, 100, 4],
    ]);
    // a dense clock: 1000 edges in 100 px -> busy
    const n = 1000;
    const dense = decodeDigital({ name: "D(f)", width: 1, bits: [], t: Array.from({ length: n }, (_, i) => i * 0.005), a: Array.from({ length: n }, (_, i) => i % 2), b: Array(n).fill(0) });
    const ds = logicSegments(dense, (t) => t * 10, (p) => p / 10, 0, 100, 10);
    expect(ds.some((g) => g.k === -1)).toBe(true);
    expect(ds.length).toBeLessThan(10);
    // after the edges stop, the last value holds to the end
    expect(ds[ds.length - 1].k).toBe(n - 1);
  });
});

describe("logic panes in the viewer", () => {
  it("plots digital signals as lanes and keeps analog traces apart", () => {
    const ds = dataset();
    const doc = new WaveformController(ds, null);
    expect(doc.addTraces(["V(out)"])).toEqual([]);
    expect(doc.addTraces(["D(clk)", "D(q)"])).toEqual([]);
    const st = doc.state;
    expect(st.panes.length).toBe(2);
    expect(st.panes[0].traces.map((t) => t.name)).toEqual(["V(out)"]);
    expect(st.panes[1].traces.map((t) => t.name)).toEqual(["D(clk)", "D(q)"]);
    const cache = new SeriesCache(ds);
    expect(buildPaneModel(ds, cache, st, st.panes[0]).logic).toBeNull();
    const m = buildPaneModel(ds, cache, st, st.panes[1]);
    expect(m.logic?.map((l) => l.trace.name)).toEqual(["D(clk)", "D(q)"]);
    // an analog trace probed while the logic pane is active goes to an analog pane
    doc.setActivePane(st.panes[1].id);
    doc.addTraces(["V(out)*2"]);
    expect(doc.state.panes[0].traces.map((t) => t.name)).toEqual(["V(out)", "V(out)*2"]);
  });
  it("reads logic values under the cursors and steps them from edge to edge", () => {
    const doc = new WaveformController(dataset(), null);
    doc.addTraces(["D(q)"]);
    const id = doc.state.panes[0].traces[0].id;
    doc.attachCursor(id, "both");
    doc.commit({ ...doc.state, cursors: [{ ...doc.state.cursors[0]!, x: 3 }, { ...doc.state.cursors[1]!, x: 7.5 }] });
    const a = doc.cursorReading(0)!;
    const b = doc.cursorReading(1)!;
    expect(a.values).toEqual([{ label: "Logic", value: 5, unit: "", text: "5h" }]);
    expect(b.values[0].text).toBe("X");
    const grid = readoutGrid(a, b);
    expect(grid.cols).toEqual(["Time", "Logic"]);
    expect(grid.rows[0].cells[1]).toBe("5h");
    // no difference or slope of logic values
    expect(grid.rows.find((r) => r.kind === "delta")!.cells[1]).toBe("");
    doc.activeCursor = 0;
    doc.stepCursor(1);
    expect(doc.state.cursors[0]!.x).toBe(5);
    doc.stepCursor(-1, 2);
    // two edges back from 5: only the one at 2 is left
    expect(doc.state.cursors[0]!.x).toBe(2);
    doc.setRadix(id, "dec");
    doc.commit({ ...doc.state, cursors: [{ ...doc.state.cursors[0]!, x: 6 }, doc.state.cursors[1]] });
    expect(doc.cursorReading(0)!.values[0].text).toBe("15");
    doc.expandBus(id);
    // the bits that are in the results (only q[1] in this dataset)
    expect(doc.state.panes[0].traces.map((t) => t.name)).toEqual(["D(q)", "D(q[1])"]);
  });
});
