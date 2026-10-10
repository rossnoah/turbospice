import { describe, expect, it } from "vitest";
import type { WaveDataset } from "../model/wave";
import { describeAnalysis, labelledTraces, SeriesCache } from "./data";
import { exportSizeNote } from "./ExportDialog";
import { imageSizePresets, setPngDpi } from "./exportImage";
import { cardSpots, traceCoverage } from "./floating";
import { buildPaneModel } from "./plotmodel";
import { LTSPICE_TRACES, plotColors, stepPalette } from "./prefs";
import { axisPrefix, axisTitleFor, curveLabel, drawPane, lineDash, paneGeom, stepColor, tickLabels, traceDash, traceLabelColor } from "./render";
import * as S from "./state";
import { RecordingContext, parseCss, parseFont, pdfText, toPdf, toSvg } from "./vector";
import { linearTicks, logTicks } from "./axes";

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
    expect(C.trace(1)).toBe("#5078ff");
    expect(C.trace(2)).toBe("#ff0000");
    expect(C.style.titleSize).toBeNull();
    expect(C.style.tickWeight).toBe(700);
    expect(C.style.legend).toBe("spread");
  });
  it("Publication style: white, blue first, inward mirrored ticks, axis titles", () => {
    const C = plotColors("publication");
    expect(C.bg).toBe("#ffffff");
    expect(C.trace(0)).toBe("#0072b2");
    expect(C.trace(1)).toBe("#d55e00");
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
    // Publication: plain numbers on the ticks, the (prefixed) unit in the axis title.
    expect(tickLabels(linearTicks(-20, 0, 2), "dB", false, P)[0]).toBe("−20");
    expect(tickLabels(linearTicks(0, 5e-3, 5), "s", false, P)).toEqual(["0", "1", "2", "3", "4", "5"]);
    // Every tick has the step's decimals (journal style).
    expect(tickLabels(linearTicks(0, 1, 5), "V", false, P)).toEqual(["0.0", "0.2", "0.4", "0.6", "0.8", "1.0"]);
    expect(axisPrefix(linearTicks(0, 5e-3, 5), "s", false).prefix).toBe("m");
    expect(tickLabels(logTicks(10, 1e6, 6), "Hz", true, P)).toContain("1k");
  });
  it("TurboSpice style: spread legend, no axis titles, tagged crosshair cursors, its own colours", () => {
    const C = plotColors("app");
    expect(C.style.legend).toBe("spread");
    expect(C.style.titleSize).toBeNull();
    expect(C.style.gridDash.length).toBeGreaterThan(0);
    expect(C.style.ltspiceTicks).toBe(true);
    expect(C.style.cursorMarker).toBe("tag");
    expect(C.style.cursorHorizontal).toBe(true);
    expect(C.trace(0)).not.toBe(LTSPICE_TRACES[0]);
  });
  it("Publication cursors are a dashed grey crosshair with boxed numbers", () => {
    const C = plotColors("publication");
    expect(C.style.cursorDash.length).toBeGreaterThan(0);
    expect(C.style.cursorHorizontal).toBe(true);
    expect(C.style.cursorMarker).toBe("box");
    expect(C.cursor[0]).toBe(C.cursor[1]);
  });
  it("complex traces get one figure-legend entry per curve", () => {
    expect(curveLabel("V(out)", "db", "dB")).toBe("|V(out)| (dB)");
    expect(curveLabel("V(out)", "phase", "°")).toBe("∠V(out) (°)");
    expect(curveLabel("V(out)", "im", "V")).toBe("Im V(out)");
  });
  it("Publication: boxed legend and a distinct line style per trace", () => {
    const P = plotColors("publication").style;
    expect(P.legend).toBe("boxed");
    const d = [0, 1, 2, 3].map((i) => lineDash(i, false, false, P).join(","));
    expect(new Set(d).size).toBe(4);
    expect(d[0]).toBe("");
  });
  it("publication ticks factor the SI prefix into the axis title (G-11)", () => {
    const P = plotColors("publication").style;
    const t = linearTicks(0, 5e-3, 5);
    expect(tickLabels(t, "s", false, P)).toEqual(["0", "1", "2", "3", "4", "5"]);
    expect(axisTitleFor("Time", "s", t, false, P)).toBe("Time (ms)");
    const v = linearTicks(0, 0.6, 3);
    expect(axisTitleFor("Voltage", "V", v, false, P)).toBe("Voltage (mV)");
    expect(tickLabels(v, "V", false, P).at(-1)).toBe("600");
    // Volts stay volts; dB and log axes keep their own labels.
    expect(axisTitleFor("Voltage", "V", linearTicks(0, 5, 5), false, P)).toBe("Voltage (V)");
    expect(axisTitleFor("Magnitude", "dB", linearTicks(-20, 0, 2), false, P)).toBe("Magnitude (dB)");
    // Other styles keep engineering ticks under a plain unit.
    const S2 = plotColors("ltspice").style;
    expect(axisTitleFor("Time", "s", t, false, S2)).toBe("Time (s)");
    expect(tickLabels(t, "s", false, S2)[1]).toBe("1ms");
  });
  it("export size presets include journal one- and two-column widths (G-11)", () => {
    const [col, two, screen] = imageSizePresets(1);
    expect(col.width / 96).toBeCloseTo(3.5, 2);
    expect(two.width / 96).toBeCloseTo(7, 2);
    expect(screen.width).toBe(1200);
    expect(imageSizePresets(2)[0].height).toBeGreaterThan(col.height);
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
    const hues = m.runs.map((r) => stepColor(C, a, r, m.stepCount));
    expect(new Set(hues).size).toBe(3);
    expect(m.runs.map((r) => stepColor(C, b, r, m.stepCount))).toEqual(hues);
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
    expect(stepColor(C, some.lines[0], 2, some.stepCount)).toBe(stepColor(C, all.lines[0], 2, all.stepCount));
    // Also when only one step is left showing (it must not fall back to the trace colour).
    const one = buildPaneModel(ds, new SeriesCache(ds), { ...st, steps: [1] }, st.panes[0]);
    expect(one.runs).toEqual([1]);
    expect(stepColor(C, one.lines[0], 1, one.stepCount)).toBe(stepColor(C, all.lines[0], 1, all.stepCount));
    expect(stepColor(C, one.lines[0], 1, one.stepCount)).not.toBe(C.trace(one.lines[0].trace.color));
  });
  it("trace names are neutral in stepped plots, coloured otherwise", () => {
    const C = plotColors("publication");
    expect(traceLabelColor(C, { color: 1 }, true)).toBe(C.fg);
    expect(traceLabelColor(C, { color: 1 }, false)).toBe(C.trace(1));
    expect(traceLabelColor(C, { color: 1, rgb: "#123456" }, true)).toBe("#123456");
  });
  it("no two magnitude/phase line styles of a stepped pane coincide", () => {
    const all = [0, 1, 2, 3, 4].flatMap((i) => [lineDash(i, false, true), lineDash(i, true, true)]).map((d) => d.join(","));
    expect(new Set(all).size).toBe(all.length);
    // Phase curves are dotted (short dashes first), magnitudes solid or dashed.
    for (let i = 0; i < 5; i++) expect(lineDash(i, true, true)[0]).toBeLessThanOrEqual(1);
    for (let i = 0; i < 5; i++) expect(lineDash(i, false, true)[0] ?? 99).toBeGreaterThanOrEqual(10);
    // Unstepped panes keep solid magnitudes and the theme's phase dash.
    expect(lineDash(1, false, false)).toEqual([]);
    expect(lineDash(1, true, false, "ltspice")).toEqual([2, 2]);
  });
});

/** sRGB hex to OKLab. */
function oklab(hex: string): [number, number, number] {
  const n = parseInt(hex.slice(1), 16);
  const lin = (v: number) => {
    const x = v / 255;
    return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
  };
  const [r, g, b] = [lin((n >> 16) & 255), lin((n >> 8) & 255), lin(n & 255)];
  const l = Math.cbrt(0.4122214708 * r + 0.5363329343 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s];
}
function minDistance(cols: string[]): number {
  let min = Infinity;
  const p = cols.map(oklab);
  for (let i = 0; i < p.length; i++) for (let j = i + 1; j < p.length; j++) min = Math.min(min, Math.hypot(p[i][0] - p[j][0], p[i][1] - p[j][1], p[i][2] - p[j][2]));
  return min;
}

describe("step palette", () => {
  for (const dark of [true, false]) {
    const bg = dark ? "dark" : "light";
    it(`never repeats and keeps the first 12 steps clearly apart (${bg})`, () => {
      const cols = Array.from({ length: 60 }, (_, i) => stepPalette(i, dark));
      expect(cols.every((c) => /^#[0-9a-f]{6}$/.test(c))).toBe(true);
      expect(new Set(cols).size).toBe(60);
      expect(minDistance(cols.slice(0, 12))).toBeGreaterThan(0.07);
      expect(minDistance(cols.slice(0, 36))).toBeGreaterThan(0.035);
    });
    it(`contrasts with the background (${bg})`, () => {
      const bgL = oklab(dark ? "#000000" : "#ffffff")[0];
      for (let i = 0; i < 36; i++) expect(Math.abs(oklab(stepPalette(i, dark))[0] - bgL)).toBeGreaterThan(0.12);
    });
  }
  it("every plot theme uses it, so step 1 and step 11 differ", () => {
    for (const t of ["ltspice", "publication"] as const) {
      const C = plotColors(t);
      expect(C.step(0)).not.toBe(C.step(10));
      expect(C.step(1)).not.toBe(C.step(11));
    }
  });
  it("LTspice style (G-12): steps start in LTspice's trace order, names keep their colour, no step key", () => {
    const C = plotColors("ltspice");
    expect([0, 1, 2].map((i) => C.step(i))).toEqual(LTSPICE_TRACES.slice(0, 3));
    const later = Array.from({ length: 30 }, (_, i) => C.step(i));
    expect(new Set(later).size).toBe(later.length);
    expect(traceLabelColor(C, { color: 0 }, true)).toBe(C.trace(0));
    expect(C.style.stepKey).toBe(false);
    expect(plotColors("publication").style.stepKey).toBe(true);
  });
});

describe("auto-plot and labels", () => {
  it("labelled nets skip N### nets", () => {
    expect(labelledTraces(stepped())).toEqual(["V(out)"]);
  });
  /** V(out) signal, V(vcc) constant rail, V(n1) user label, V(1) netlist node, V(n002) generated. */
  const rails = (): WaveDataset => {
    const t = Float64Array.from({ length: 11 }, (_, i) => i);
    const names = ["V(out)", "V(vcc)", "V(n1)", "V(1)", "V(n002)"];
    return {
      title: "",
      analysis: "tran",
      complex: false,
      logX: false,
      variables: [{ name: "time", kind: "time" }, ...names.map((name) => ({ name, kind: "voltage" as const }))],
      runs: [{ params: [], points: t.length, re: [t, Float64Array.from(t, Math.sin), Float64Array.from(t, () => 5), Float64Array.from(t, Math.cos), Float64Array.from(t, (x) => x), Float64Array.from(t, (x) => -x)] }],
      meta: {},
    };
  };
  it("without a schematic: skips generated and numeric nodes and constant rails", () => {
    expect(labelledTraces(rails())).toEqual(["V(out)"]);
  });
  it("with a schematic: plots exactly its labelled nets, even one named N1", () => {
    expect(labelledTraces(rails(), 6, ["n1", "OUT", "vcc", "missing", "0"])).toEqual(["V(n1)", "V(out)"]);
    expect(labelledTraces(rails(), 6, [])).toEqual([]);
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

describe("floating card spots", () => {
  const g = paneGeom(800, 300, 1, true, true, plotColors("app").style);
  it("stay inside the plot area (off axes, tick labels and other panes)", () => {
    const spots = cardSpots(g, 220, 120);
    expect(spots.length).toBeGreaterThan(4);
    for (const r of spots) {
      expect(r.x).toBeGreaterThanOrEqual(g.l);
      expect(r.y).toBeGreaterThanOrEqual(g.t);
      expect(r.x + r.w).toBeLessThanOrEqual(g.r);
      expect(r.y + r.h).toBeLessThanOrEqual(g.b);
    }
  });
  it("are none when the card is taller than the plot area", () => {
    expect(cardSpots(g, 220, g.b - g.t)).toEqual([]);
  });
});

describe("publication export defaults (G-11)", () => {
  it("keeps tick and title units consistent: plain ticks under Time (ms)", () => {
    const t = linearTicks(0, 0.005, 6);
    const labels = tickLabels(t, "s", false, plotColors("publication").style);
    expect(labels.every((l) => /^[−\d.]+$/.test(l))).toBe(true);
    expect(labels).toContain("5");
    // Other styles keep the unit on every tick.
    expect(tickLabels(t, "s", false, plotColors("app").style)).toContain("5ms");
    const ds = stepped();
    const cache = new SeriesCache(ds);
    let st = S.initialState();
    st = S.addTraces(st, ["V(out)"]);
    const m = buildPaneModel(ds, cache, st, st.panes[0]);
    const rec = new RecordingContext(600, 300);
    const C = plotColors("publication");
    drawPane(rec as unknown as CanvasRenderingContext2D, paneGeom(600, 300, 1, false, true, C.style), m, cache, { grid: true, markPoints: false, xLabels: true, cursors: [], box: null, activeTrace: null, colors: C });
    const svg = toSvg(rec);
    expect(svg).toContain("(ms)<");
    expect(svg).not.toContain("(s)<");
    expect(svg).not.toMatch(/>[\d.]+ms</);
  });
});
