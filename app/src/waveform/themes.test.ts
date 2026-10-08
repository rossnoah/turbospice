import { describe, expect, it } from "vitest";
import type { WaveDataset } from "../model/wave";
import { describeAnalysis, labelledTraces, SeriesCache } from "./data";
import { exportSizeNote } from "./ExportDialog";
import { setPngDpi } from "./exportImage";
import { traceCoverage } from "./floating";
import { buildPaneModel } from "./plotmodel";
import { LTSPICE_TRACES, PUBLICATION_TRACES, plotColors } from "./prefs";
import { drawPane, paneGeom, stepColor, tickLabels, traceDash } from "./render";
import * as S from "./state";
import { RecordingContext, parseCss, parseFont, pdfText, toPdf, toSvg } from "./vector";
import { linearTicks } from "./axes";

function stepped(): WaveDataset {
  const t = Float64Array.from({ length: 101 }, (_, i) => i * 1e-5);
  const run = (k: number) => ({
    params: [["r", 1000 * (k + 1)]] as [string, number][],
    points: t.length,
    re: [t, Float64Array.from(t, (x) => 1 - Math.exp(-x / (2e-4 * (k + 1)))), Float64Array.from(t, () => 1)],
  });
  return {
    title: "",
    analysis: "tran",
    complex: false,
    logX: false,
    variables: [
      { name: "time", kind: "time" },
      { name: "V(out)", kind: "voltage" },
      { name: "V(n001)", kind: "voltage" },
    ],
    runs: [run(0), run(1), run(2)],
    meta: {},
  };
}

describe("plot themes", () => {
  it("LTspice style: black, LTspice trace order, bold labels, no axis titles", () => {
    const C = plotColors("ltspice");
    expect(C.bg).toBe("#000000");
    expect(C.trace(0)).toBe(LTSPICE_TRACES[0]);
    expect(C.trace(1)).toBe("#0000ff");
    expect(C.trace(2)).toBe("#ff0000");
    expect(C.style.titleSize).toBeNull();
    expect(C.style.tickWeight).toBe(700);
    expect(C.style.legend).toBe("spread");
  });
  it("Publication style: white, colour-blind palette, inward mirrored ticks, axis titles", () => {
    const C = plotColors("publication");
    expect(C.bg).toBe("#ffffff");
    expect(C.trace(0)).toBe(PUBLICATION_TRACES[0]);
    expect(C.style.tickDir).toBe("in");
    expect(C.style.mirrorTicks).toBe(true);
    expect(C.style.titleSize).toBeGreaterThan(0);
  });
  it("LTspice tick labels keep the prefix on zero, fixed decimals and a hyphen", () => {
    const S2 = plotColors("ltspice").style;
    expect(tickLabels(linearTicks(0, 10e-3, 5), "s", false, S2)).toEqual(["0ms", "2ms", "4ms", "6ms", "8ms", "10ms"]);
    expect(tickLabels(linearTicks(0, 3, 10), "V", false, S2).slice(0, 3)).toEqual(["0.0V", "0.2V", "0.4V"]);
    expect(tickLabels(linearTicks(-20, 0, 2), "dB", false, S2)[0]).toBe("-20dB");
    const P = plotColors("publication").style;
    expect(tickLabels(linearTicks(-20, 0, 2), "dB", false, P)[0]).toBe("−20dB");
  });
  it("publication geometry leaves room for a centred x title", () => {
    expect(paneGeom(800, 400, 1, false, true, plotColors("publication").style).b).toBeLessThan(paneGeom(800, 400, 1, false, true, plotColors("ltspice").style).b);
  });
});

describe("step colours (R1-04)", () => {
  it("every step has its own hue, the same in every trace", () => {
    const C = plotColors("ltspice");
    const ds = stepped();
    const cache = new SeriesCache(ds);
    let st = S.initialState();
    st = S.addTraces(st, ["V(out)", "V(n001)"]);
    const m = buildPaneModel(ds, cache, st, st.panes[0]);
    const [a, b] = [m.lines[0], m.lines[1]];
    const hues = m.runs.map((r, k) => stepColor(C, a, r, k, m.runs.length));
    expect(new Set(hues).size).toBe(3);
    expect(m.runs.map((r, k) => stepColor(C, b, r, k, m.runs.length))).toEqual(hues);
    // Traces are told apart by line style instead.
    expect(traceDash(0, true)).toEqual([]);
    expect(traceDash(1, true).length).toBeGreaterThan(0);
    expect(traceDash(1, false)).toEqual([]);
  });
  it("a step keeps its hue when other steps are hidden", () => {
    const C = plotColors("ltspice");
    const ds = stepped();
    let st = S.initialState();
    st = S.addTraces(st, ["V(out)"]);
    const all = buildPaneModel(ds, new SeriesCache(ds), st, st.panes[0]);
    const some = buildPaneModel(ds, new SeriesCache(ds), { ...st, steps: [0, 2] }, st.panes[0]);
    expect(stepColor(C, some.lines[0], 2, 1, 2)).toBe(stepColor(C, all.lines[0], 2, 2, 3));
  });
});

describe("auto-plot and labels", () => {
  it("labelled nets skip N### nets", () => {
    expect(labelledTraces(stepped())).toEqual(["V(out)"]);
  });
  it("FFT results describe themselves as FFT, not ac", () => {
    const ds = stepped();
    expect(describeAnalysis(ds)).toBe("Transient");
    expect(describeAnalysis({ ...ds, analysis: "ac", meta: { Plotname: "FFT" } })).toMatch(/^FFT/);
  });
});

describe("readout placement (R1-05)", () => {
  it("coverage is high over the trace and zero away from it", () => {
    const ds = stepped();
    const cache = new SeriesCache(ds);
    let st = S.initialState();
    st = S.addTraces(st, ["V(n001)"]); // flat at 1 V
    const m = buildPaneModel(ds, cache, st, st.panes[0]);
    const g = paneGeom(600, 300, 1, false, true);
    const yTop = (m.axes[0]!.range.max - 1) / (m.axes[0]!.range.max - m.axes[0]!.range.min);
    const y1 = g.t + yTop * (g.b - g.t);
    expect(traceCoverage(m, cache, g, { x: g.l, y: y1 - 10, w: 200, h: 20 })).toBeGreaterThan(0.2);
    expect(traceCoverage(m, cache, g, { x: g.l, y: y1 + 30, w: 200, h: 20 })).toBe(0);
  });
});

describe("vector export", () => {
  const record = (theme: "ltspice" | "publication") => {
    const ds = stepped();
    const cache = new SeriesCache(ds);
    let st = S.initialState();
    st = S.addTraces(st, ["V(out)"]);
    const m = buildPaneModel(ds, cache, st, st.panes[0]);
    const rec = new RecordingContext(600, 300);
    drawPane(rec as unknown as CanvasRenderingContext2D, paneGeom(600, 300, 1, false, true), m, cache, { grid: true, markPoints: false, xLabels: true, cursors: [], box: null, activeTrace: null, colors: plotColors(theme) });
    return rec;
  };
  it("SVG has the background, trace paths and tick labels", () => {
    const svg = toSvg(record("ltspice"));
    expect(svg).toMatch(/^<\?xml/);
    expect(svg).toContain('fill="rgb(0,0,0)"');
    expect(svg).toContain("stroke-dasharray");
    expect(svg).toContain(">0.0ms<");
    expect(svg).toContain(">1.0V<");
  });
  it("PDF is a valid one-page document with a correct xref", () => {
    const pdf = toPdf(record("publication"), "Test (plot)");
    const text = new TextDecoder("latin1").decode(pdf);
    expect(text.startsWith("%PDF-1.4")).toBe(true);
    expect(text.trimEnd().endsWith("%%EOF")).toBe(true);
    expect(text).toContain("/BaseFont /Helvetica");
    expect(text).toContain("(Test \\(plot\\))");
    const start = Number(/startxref\n(\d+)/.exec(text)![1]);
    expect(text.slice(start, start + 4)).toBe("xref");
    // Every xref offset points at its object.
    const offs = [...text.slice(start).matchAll(/^(\d{10}) 00000 n $/gm)].map((m) => Number(m[1]));
    offs.forEach((o, i) => expect(text.slice(o, o + `${i + 1} 0 obj`.length)).toBe(`${i + 1} 0 obj`));
  });
  it("maps text to WinAnsi with stand-ins", () => {
    expect(pdfText("1µs")).toBe("1\\265s");
    expect(pdfText("−3dB")).toBe("-3dB");
    expect(pdfText("Δx (a)")).toBe("Dx \\(a\\)");
  });
  it("parses colours and fonts", () => {
    expect(parseCss("rgba(10, 20, 30, 0.5)")).toEqual({ r: 10, g: 20, b: 30, a: 0.5 });
    expect(parseCss("#ff0000")).toMatchObject({ r: 255, g: 0, b: 0 });
    expect(parseFont("700 12px Arial, sans-serif")).toEqual({ size: 12, weight: "700", family: "Arial, sans-serif" });
  });
});

describe("PNG resolution", () => {
  it("writes a pHYs chunk with pixels per metre", () => {
    // Minimal PNG: signature + IHDR + IEND (CRCs not checked by the writer).
    const sig = [137, 80, 78, 71, 13, 10, 26, 10];
    const ihdr = [0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 2, 0, 0, 0, 0, 0, 0, 0];
    const iend = [0, 0, 0, 0, 73, 69, 78, 68, 0xae, 0x42, 0x60, 0x82];
    const out = setPngDpi(new Uint8Array([...sig, ...ihdr, ...iend]), 300);
    const s = String.fromCharCode(...out);
    const i = s.indexOf("pHYs");
    expect(i).toBe(37);
    const dv = new DataView(out.buffer);
    expect(dv.getUint32(i + 4)).toBe(Math.round(300 / 0.0254));
    expect(s.endsWith("IEND\xae\x42\x60\x82")).toBe(true);
    // Idempotent: a second call replaces, not duplicates.
    const again = String.fromCharCode(...setPngDpi(out, 150));
    expect(again.split("pHYs").length).toBe(2);
  });
  it("describes the output size", () => {
    expect(exportSizeNote("png", 960, 480, 300)).toMatch(/^3000 × 1500 px · 10.00 × 5.00 in/);
    expect(exportSizeNote("pdf", 960, 480, 300)).toMatch(/^720 × 360 pt/);
  });
});
