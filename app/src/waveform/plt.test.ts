import { beforeAll, describe, expect, it } from "vitest";
import type { WaveDataset } from "../model/wave";
import { engineAvailable, rpc } from "../testing/engineRpc";
import { SeriesCache } from "./data";
import { applyPlotSettings, plotSettingsFor, sectionFor, siPrefix, type PlotSettingsDoc } from "./plt";
import { addPane, addTraces, initialState } from "./state";

function tran(): WaveDataset {
  const t = new Float64Array([0, 1e-3, 2e-3, 3e-3]);
  return {
    title: "t",
    analysis: "tran",
    complex: false,
    logX: false,
    variables: [
      { name: "time", kind: "time" },
      { name: "V(out)", kind: "voltage" },
      { name: "V(in)", kind: "voltage" },
      { name: "I(R1)", kind: "device_current" },
    ],
    runs: [{ params: [], points: 4, re: [t, new Float64Array([0, 1, 2, 1]), new Float64Array([1, 1, 1, 1]), new Float64Array([0, 1e-3, 2e-3, 1e-3])] }],
    meta: { Plotname: "Transient Analysis" },
  };
}

function ac(): WaveDataset {
  const f = new Float64Array([10, 100, 1000]);
  return {
    title: "a",
    analysis: "ac",
    complex: true,
    logX: true,
    variables: [
      { name: "frequency", kind: "frequency" },
      { name: "V(bp)", kind: "voltage" },
    ],
    runs: [{ params: [], points: 3, re: [f, new Float64Array([1, 0.5, 0.1])], im: [new Float64Array(3), new Float64Array(3)] }],
    meta: { Plotname: "AC Analysis" },
  };
}

// LTspice-format files (re/docs/formats/plt.md §6), parsed by the Rust engine.
const TRAN = [
  "[Transient Analysis]",
  "{",
  "   Npanes: 2",
  "   Active Pane: 1",
  "   {",
  '      traces: 2 {524290,0,"V(out)"} {0,0,"V(out)-V(in)"}',
  "      X: ('m',0,0.0005,0.0005,0.0025)",
  "      Y[0]: (' ',1,-1,0.5,3)",
  "      Y[1]: ('_',0,1e+308,0,-1e+308)",
  "      Log: 0 0 0",
  "      GridStyle: 1",
  "   },",
  "   {",
  '      traces: 2 {34603011,0,"I(R1)"} {524291,0,"V(missing)"}',
  "      X: ('m',0,0.0005,0.0005,0.0025)",
  "      Y[0]: ('_',0,1e+308,0,-1e+308)",
  "      Y[1]: ('_',0,1e+308,0,-1e+308)",
  "      Log: 0 0 0",
  "      GridStyle: 1",
  "   }",
  "}",
  "[AC Analysis]",
  "{",
  "   Npanes: 1",
  "   {",
  '      traces: 1 {524290,0,"V(bp)"}',
  "      X: ('K',0,1,0,100000)",
  "      Y[0]: (' ',0,0.01,7,10)",
  "      Y[1]: (' ',0,-100,20,100)",
  "      Log: 1 2 0",
  "      GridStyle: 1",
  "      PltMag: 1",
  "      PltPhi: 1 0",
  "   }",
  "}",
  "",
].join("\r\n");

let available = false;
beforeAll(() => {
  available = engineAvailable();
}, 600_000);

const parse = (text: string) => rpc([["plt_parse", { text }]])[0] as PlotSettingsDoc;

describe("plot settings (.plt)", () => {
  it("applies the transient section: panes, traces, ranges, active pane", () => {
    if (!available) return;
    const r = applyPlotSettings(initialState(), parse(TRAN), tran())!;
    expect(r.missing).toEqual(["V(missing)"]);
    const s = r.state;
    expect(s.panes.map((p) => p.traces.map((t) => t.name))).toEqual([["V(out)", "V(out)-V(in)"], ["I(R1)"]]);
    expect(s.x).toEqual({ min: 0.0005, max: 0.0025 });
    expect(s.panes[0].y).toEqual({ min: -1, max: 3 });
    expect(s.panes[0].y2).toBeNull();
    expect(s.panes[1].y).toBeNull();
    expect(s.activePane).toBe(s.panes[1].id);
    expect(new Set(s.panes.flatMap((p) => p.traces.map((t) => t.color))).size).toBe(3);
  });

  it("converts a Bode magnitude axis to dB", () => {
    if (!available) return;
    const s = applyPlotSettings(initialState(), parse(TRAN), ac())!.state;
    expect(s.panes[0].complexMode).toBe("bode");
    expect(s.panes[0].y!.min).toBeCloseTo(-40);
    expect(s.panes[0].y!.max).toBeCloseTo(20);
    expect(s.panes[0].y2).toEqual({ min: -100, max: 100 });
  });

  it("has no section for an analysis the file doesn't cover", () => {
    if (!available) return;
    const dc = { ...tran(), analysis: "dc" as const, meta: { Plotname: "DC transfer characteristic" } };
    expect(applyPlotSettings(initialState(), parse(TRAN), dc)).toBeNull();
  });

  it("writes a section LTspice-style and reads it back", () => {
    if (!available) return;
    const d = tran();
    let st = addTraces(initialState(), ["V(out)", "V(out)*I(R1)"]);
    st = addTraces(addPane(st, "below"), ["I(R1)"]);
    st = { ...st, x: { min: 0, max: 0.002 }, panes: st.panes.map((p, i) => (i === 0 ? { ...p, y: { min: 0, max: 2.5 } } : p)) };
    const doc = plotSettingsFor(st, d, new SeriesCache(d));
    const text = rpc([["plt_text", { plt: doc }]])[0] as string;
    expect(text).toContain("[Transient Analysis]\n{\n   Npanes: 2\n   Active Pane: 1\n   {\n");
    expect(text).toContain('      traces: 2 {524289,0,"V(out)"} {0,0,"V(out)*I(R1)"}\n');
    expect(text).toContain("      X: ('m',1,0,0.0002,0.002)\n");
    expect(text).toContain("      Y[0]: (' ',1,0,0.5,2.5)\n");
    expect(text).toContain("   },\n   {\n");
    const back = applyPlotSettings(initialState(), parse(text), d)!.state;
    expect(back.panes.map((p) => p.traces.map((t) => t.name))).toEqual([["V(out)", "V(out)*I(R1)"], ["I(R1)"]]);
    expect(back.x).toEqual({ min: 0, max: 0.002 });
    expect(back.panes[0].y).toEqual({ min: 0, max: 2.5 });
  });

  it("replaces only its own section of an existing file", () => {
    if (!available) return;
    const d = tran();
    const existing = parse(TRAN);
    const doc = plotSettingsFor(addTraces(initialState(), ["V(in)"]), d, new SeriesCache(d), existing);
    const text = rpc([["plt_text", { plt: doc }]])[0] as string;
    const ac = TRAN.slice(TRAN.indexOf("[AC Analysis]"));
    expect(text.endsWith(ac)).toBe(true);
    expect(text).toContain('"V(in)"');
    expect(text).not.toContain('"V(missing)"');
  });

  it("section shape and SI prefixes", () => {
    const d = ac();
    const sec = sectionFor(addTraces(initialState(), ["V(bp)"]), d, new SeriesCache(d));
    expect(sec.name).toBe("AC Analysis");
    expect(sec.panes[0].props.map((p) => p.key)).toEqual(["traces", "X", "Y[0]", "Y[1]", "Log", "GridStyle", "PltMag", "PltPhi"]);
    expect([siPrefix(0, 1e5), siPrefix(-1e-3, 2e-3), siPrefix(0, 5), siPrefix(0, 2e-6), siPrefix(0, 0)]).toEqual(["K", "m", " ", "µ", " "]);
  });
});
