/**
 * `.plt` files we write load back to the same view and save byte-identical
 * (P2-48): log axes, ticks, colours, annotations, pane heights, complex
 * representations, parametric X and eye diagrams. Uses the real Rust
 * reader/writer through tspice-app-rpc.
 */
import { beforeAll, describe, expect, it } from "vitest";
import type { WaveDataset } from "../model/wave";
import { engineAvailable, rpc } from "../testing/engineRpc";
import { SeriesCache } from "./data";
import { applyPlotSettings, plotSettingsFor, type PlotSettingsDoc } from "./plt";
import { addPane, addTraces, initialState, type ViewState } from "./state";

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
    runs: [{ params: [], points: 4, re: [t, new Float64Array([0, 1, 2, 1]), new Float64Array([1, 1.5, 1, 0.5]), new Float64Array([1e-4, 1e-3, 2e-3, 1e-3])] }],
    meta: { Plotname: "Transient Analysis" },
  };
}

function ac(): WaveDataset {
  const f = new Float64Array([10, 100, 1000, 10000]);
  return {
    title: "a",
    analysis: "ac",
    complex: true,
    logX: true,
    variables: [
      { name: "frequency", kind: "frequency" },
      { name: "V(bp)", kind: "voltage" },
    ],
    runs: [{ params: [], points: 4, re: [f, new Float64Array([1, 0.5, 0.1, -0.01])], im: [new Float64Array(4), new Float64Array([0, -0.5, -0.3, -0.02])] }],
    meta: { Plotname: "AC Analysis" },
  };
}

let available = false;
beforeAll(() => {
  available = engineAvailable();
}, 600_000);

const parse = (text: string) => rpc([["plt_parse", { text }]])[0] as PlotSettingsDoc;
const textOf = (doc: PlotSettingsDoc) => rpc([["plt_text", { plt: doc }]])[0] as string;

function roundTrip(st: ViewState, d: WaveDataset) {
  const text1 = textOf(plotSettingsFor(st, d, new SeriesCache(d)));
  const parsed = parse(text1);
  const back = applyPlotSettings(initialState(), parsed, d)!.state;
  const text2 = textOf(plotSettingsFor(back, d, new SeriesCache(d), parsed));
  return { text1, text2, back };
}

describe(".plt round trip", () => {
  it("transient: log axis, ticks, custom colour, annotations and pane heights are byte-identical after load and save", () => {
    if (!available) return;
    const d = tran();
    let st = addTraces(initialState(), ["V(out)", "V(in)"]);
    st = addTraces(addPane(st, "below"), ["I(R1)"]);
    st = {
      ...st,
      x: { min: 0.0005, max: 0.0025 },
      panes: st.panes.map((p, i) =>
        i === 0
          ? {
              ...p,
              weight: 2,
              y: { min: -1, max: 3 },
              ticks: { x: 0.0005, y: 0.5, y2: null },
              traces: p.traces.map((t, k) => (k === 1 ? { ...t, rgb: "#ff8800" } : { ...t, radix: "sdec" as const })),
              annotations: [
                { id: "a1", kind: "text" as const, x1: 0.001, y1: 1.5, x2: 0.001, y2: 1.5, text: "peak", size: 14, color: "#d13438" },
                { id: "a2", kind: "arrow" as const, x1: 0.001, y1: 1, x2: 0.002, y2: 2, style: "dash" as const },
                { id: "a3", kind: "box" as const, x1: 0.0006, y1: 0, x2: 0.0012, y2: 1 },
                { id: "a4", kind: "ellipse" as const, x1: 0.0015, y1: 0.5, x2: 0.002, y2: 1.5, color: "#2b7cd3", style: "dot" as const },
                { id: "a5", kind: "line" as const, x1: 0.0005, y1: 2, x2: 0.0025, y2: 2, style: "dashdot" as const },
              ],
            }
          : { ...p, yScale: "log" as const, ticks: { x: 0.0005, y: null, y2: null } },
      ),
    };
    const { text1, text2, back } = roundTrip(st, d);
    expect(text2).toBe(text1);
    expect(text1).toContain("Log: 0 1 0");
    expect(text1).toContain("TraceColors: 0 #ff8800");
    expect(text1).toContain("PaneWeight: 2");
    expect(text1).toContain('Text: "#d13438" 14 (0.001,1.5) ;peak');
    expect(text1).toContain('Arrow: "" 1 0 (0.001,1) (0.002,2)');
    expect(text1).toContain('Circle: "#2b7cd3" 2 0 (0.0015,0.5) (0.002,1.5)');
    expect(back.panes[0].weight).toBe(2);
    expect(back.panes[0].traces[1].rgb).toBe("#ff8800");
    expect(text1).toContain("TraceRadix: sdec -");
    expect(back.panes[0].traces[0].radix).toBe("sdec");
    expect(back.panes[0].traces[1].radix).toBeUndefined();
    expect(back.panes[0].ticks.y).toBe(0.5);
    expect(back.panes[0].annotations.map((a) => a.kind)).toEqual(["text", "arrow", "box", "ellipse", "line"]);
    expect(back.panes[0].annotations[0].text).toBe("peak");
    expect(back.panes[0].annotations[3].style).toBe("dot");
    expect(back.panes[1].yScale).toBe("log");
  });

  it("an annotated file saved again after edits changes only the edited lines", () => {
    if (!available) return;
    const d = tran();
    const st = {
      ...addTraces(initialState(), ["V(out)"]),
      panes: addTraces(initialState(), ["V(out)"]).panes.map((p) => ({ ...p, annotations: [{ id: "a", kind: "text" as const, x1: 1e-3, y1: 1, x2: 1e-3, y2: 1, text: "A" }] })),
    };
    const text1 = textOf(plotSettingsFor(st, d, new SeriesCache(d)));
    const parsed = parse(text1);
    const back = applyPlotSettings(initialState(), parsed, d)!.state;
    const edited = { ...back, panes: back.panes.map((p) => ({ ...p, annotations: p.annotations.map((a) => ({ ...a, text: "B" })) })) };
    const text2 = textOf(plotSettingsFor(edited, d, new SeriesCache(d), parsed));
    const l1 = text1.split("\n");
    const l2 = text2.split("\n");
    expect(l2.length).toBe(l1.length);
    expect(l1.filter((l, i) => l !== l2[i])).toEqual(["      Text: \"\" 12 (0.001,1) ;A"]);
  });

  it("AC: dB/linear magnitude, group delay, unwrap, Nyquist and Cartesian", () => {
    if (!available) return;
    const d = ac();
    let st = addTraces(initialState(), ["V(bp)"]);
    st = addTraces(addPane(st, "below"), ["V(bp)"]);
    st = addTraces(addPane(st, "below"), ["V(bp)"]);
    st = addTraces(addPane(st, "below"), ["V(bp)"]);
    st = {
      ...st,
      panes: st.panes.map((p, i) =>
        i === 0
          ? { ...p, phase: "groupDelay" as const }
          : i === 1
            ? { ...p, yScale: "lin" as const, unwrap: true, y: { min: 0, max: 2 } }
            : i === 2
              ? { ...p, complexMode: "nyquist" as const }
              : { ...p, complexMode: "reim" as const },
      ),
    };
    const { text1, text2, back } = roundTrip(st, d);
    expect(text2).toBe(text1);
    expect(text1).toContain("PltDel: 1");
    expect(text1).toContain("PltPhi: 1 1");
    expect(text1).toContain("Representation: 1");
    expect(text1).toContain("Representation: 3");
    expect(back.panes.map((p) => p.complexMode)).toEqual(["bode", "bode", "nyquist", "reim"]);
    expect(back.panes[0].phase).toBe("groupDelay");
    expect(back.panes[1].yScale).toBe("lin");
    expect(back.panes[1].unwrap).toBe(true);
    expect(back.panes[1].y).toEqual({ min: 0, max: 2 });
  });

  it("parametric X and eye diagram", () => {
    if (!available) return;
    const d = tran();
    const st = { ...addTraces(initialState(), ["V(out)"]), xExpr: "V(in)" };
    const { text1, text2, back } = roundTrip(st, d);
    expect(text2).toBe(text1);
    expect(text1).toContain('Parametric: "V(in)"');
    expect(back.xExpr).toBe("V(in)");
    const eye = { ...addTraces(initialState(), ["V(out)"]), eye: { period: 1e-3, delay: 1e-4, periods: 2, start: 0 } };
    const r = roundTrip(eye, d);
    expect(r.text2).toBe(r.text1);
    expect(r.text1).toContain("EyeDiagram: 1");
    expect(r.back.eye).toEqual({ period: 1e-3, delay: 1e-4, periods: 2, start: 0 });
  });
});
