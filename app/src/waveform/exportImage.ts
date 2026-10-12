/**
 * Plot images: every pane with its legend (and the `.step` colour key),
 * rendered off-screen in any plot theme as PNG (at a chosen DPI), SVG or
 * PDF, or copied to the clipboard. `renderPlotImage` is also what printing
 * uses (the app's print pipeline draws the returned image).
 *
 * SVG and PDF run the same `drawPane` code against `RecordingContext`
 * (vector.ts), so vector output matches the screen.
 */
import { interpAt, runLabel } from "./data";
import type { WaveformController } from "./controller";
import { plotColors, wavePrefs, type PlotColors, type PlotThemeId } from "./prefs";
import { drawPane, legendParts, paneGeom, plotFont, lineDash, stepKeyColor, traceLabelColor, type CursorDraw } from "./render";
import { drawReadout, readoutWidth } from "./exportReadout";
import { RecordingContext, toPdf, toSvg } from "./vector";
import { svgToPng } from "../raster/raster";

/** Colours of an exported image: as on screen, a plot theme, or the app look on white ("print"). */
export type ImageTheme = "screen" | "print" | PlotThemeId;

export interface PlotImageOptions {
  /** Size of the image in CSS px (1 px = 1/96 in; default 1200 × 400 per pane, max 1600 high). */
  width?: number;
  height?: number;
  /** PNG pixels per CSS px (default 2). Overridden by `dpi`. */
  scale?: number;
  /** PNG resolution: dots per inch (96 = one pixel per CSS px). */
  dpi?: number;
  /** Look of the image (default: as on screen). */
  palette?: ImageTheme;
  format: "png" | "svg" | "pdf";
  /** Include cursors (default false: an exported figure carries none). */
  cursors?: boolean;
  /** With cursors, also draw the cursor readout as a panel right of the plot (exportReadout.ts). */
  readout?: boolean;
}

const LEGEND_H = 22;
const STEPKEY_H = 18;
/** Top margin of a pane whose legend is boxed inside the plot. */
const BOXED_TOP = 8;

interface Layout {
  w: number;
  h: number;
  /** Width of the plot; the rest (right of it) is the cursor readout panel. */
  pw: number;
  panes: { top: number; h: number }[];
}

export function defaultImageHeight(panes: number): number {
  return Math.min(1600, 120 + 340 * panes);
}

/** An export size preset (CSS px at 96 per inch). */
export interface ImageSizePreset {
  id: "column" | "twoColumn" | "screen";
  label: string;
  title: string;
  width: number;
  height: number;
}

/**
 * Size presets (REVIEW-2 G-11): journal one-column (3.5 in) and two-column
 * (7 in) figures, where the plot's text comes out at about 8 pt, and the
 * on-screen 1200 px size. Heights grow with the pane count.
 */
export function imageSizePresets(panes: number): ImageSizePreset[] {
  const n = Math.max(1, Math.min(4, panes));
  return [
    { id: "column", label: "1 column", title: "One journal column: 3.5 in wide", width: 336, height: Math.min(1600, 40 + 200 * n) },
    { id: "twoColumn", label: "2 columns", title: "Two journal columns: 7 in wide", width: 672, height: Math.min(1600, 60 + 260 * n) },
    { id: "screen", label: "Screen", title: "1200 px wide, as large as a screen", width: 1200, height: defaultImageHeight(panes) },
  ];
}

function layout(doc: WaveformController, o: PlotImageOptions): Layout {
  const s = doc.state;
  const w = o.width ?? 1200;
  const h = o.height ?? defaultImageHeight(s.panes.length);
  const total = s.panes.reduce((a, p) => a + p.weight, 0);
  let top = 0;
  const panes = s.panes.map((p) => {
    const ph = (h * p.weight) / total;
    const r = { top, h: ph };
    top += ph;
    return r;
  });
  const rw = o.cursors === true && o.readout === true ? readoutWidth(doc, imageColors(o.palette), wavePrefs.get().readoutGroupDelay) : 0;
  return { w, h, pw: rw ? Math.max(120, w - rw) : w, panes };
}

export function imageColors(theme: ImageTheme = "screen"): PlotColors {
  if (theme === "screen") return plotColors();
  if (theme === "print") return plotColors("white");
  return plotColors(theme);
}

function cursorDraws(doc: WaveformController, paneId: string): CursorDraw[] {
  const out: CursorDraw[] = [];
  doc.state.cursors.forEach((c, i) => {
    if (!c || c.paneId !== paneId) return;
    const cl = doc.cursorLine(c);
    if (!cl) return;
    const axisX = cl.lines[0].xs.kind === "axis";
    const points = cl.lines.map((l) => {
      const s = doc.cache.get(c.run, l.varIdx, l.quantity);
      const y = interpAt(s.x, s.y, c.x, doc.ds.logX);
      if (!axisX && l.xs.kind === "var") {
        const xs = doc.cache.get(c.run, l.xs.varIdx, l.xs.q);
        return { x: interpAt(xs.x, xs.y, c.x, doc.ds.logX), y, axis: l.axis };
      }
      return { y, axis: l.axis };
    });
    out.push({ index: i as 0 | 1, x: axisX ? c.x : null, points });
  });
  return out;
}

interface LegendEntry {
  name: string;
  color: string;
  /** Line style of a trace in a stepped pane with several traces (null: plain swatch). */
  dash: number[] | null;
  /** Its phase curve's line style, when one is drawn. */
  phaseDash: number[] | null;
  /** Swatch colour (stepped: neutral unless the trace has a custom colour). */
  line: string;
}

/** A short line sample (and the phase sample under it) for a stepped pane's legend. */
function drawSample(ctx: CanvasRenderingContext2D, n: LegendEntry, x: number): void {
  const y = LEGEND_H / 2;
  ctx.strokeStyle = n.line;
  ctx.lineCap = "round";
  ctx.lineWidth = 2;
  ctx.setLineDash(n.dash ?? []);
  ctx.beginPath();
  ctx.moveTo(x, n.phaseDash ? y - 2.5 : y);
  ctx.lineTo(x + 18, n.phaseDash ? y - 2.5 : y);
  ctx.stroke();
  if (n.phaseDash) {
    ctx.lineWidth = 1.6;
    ctx.setLineDash(n.phaseDash);
    ctx.beginPath();
    ctx.moveTo(x, y + 2.5);
    ctx.lineTo(x + 18, y + 2.5);
    ctx.stroke();
  }
  ctx.setLineDash([]);
  ctx.lineCap = "butt";
}

/**
 * The legend strip: names spread in trace colour (TurboSpice, LTspice).
 * `band`: the strip over the plot frame from `l` to `r` with height `h`
 * (LTspice's equal columns over the frame).
 */
function drawLegend(ctx: CanvasRenderingContext2D, names: LegendEntry[], w: number, C: PlotColors, band?: { l: number; r: number; h: number }): void {
  const S = C.style;
  ctx.font = plotFont(S, S.legendSize, S.legendWeight);
  ctx.textBaseline = "middle";
  const y = band ? band.h / 2 : LEGEND_H / 2 + 0.5;
  {
    const left = band ? band.l : 76;
    const span = ((band ? band.r : w - 16) - left) / Math.max(1, names.length);
    names.forEach((n, i) => {
      const cx = left + span * (i + 0.5);
      ctx.fillStyle = n.color;
      if (n.dash) {
        // Stepped pane: the line style tells the traces apart.
        const tw = ctx.measureText(n.name).width;
        const x0 = cx - (tw + 23) / 2;
        drawSample(ctx, n, x0);
        ctx.textAlign = "left";
        ctx.fillText(n.name, x0 + 23, y);
      } else {
        ctx.textAlign = "center";
        ctx.fillText(n.name, cx, y);
      }
    });
  }
}

/** Figure legend (publication): a white box with a black border in the plot's top-right corner, a line sample per trace. */
function drawBoxedLegend(ctx: CanvasRenderingContext2D, names: LegendEntry[], right: number, top: number, C: PlotColors): void {
  if (!names.length) return;
  const S = C.style;
  ctx.font = plotFont(S, S.legendSize, S.legendWeight);
  const rowH = S.legendSize + 6;
  const textW = Math.max(...names.map((n) => ctx.measureText(n.name).width));
  const w = Math.ceil(10 + 26 + 6 + textW + 10);
  const h = names.length * rowH + 8;
  const x = Math.round(right - w - 8) + 0.5;
  const y = Math.round(top + 8) + 0.5;
  ctx.fillStyle = C.bg;
  ctx.fillRect(x, y, w, h);
  ctx.strokeStyle = C.axis;
  ctx.lineWidth = 0.75;
  ctx.setLineDash([]);
  ctx.strokeRect(x, y, w, h);
  ctx.textAlign = "left";
  ctx.textBaseline = "middle";
  names.forEach((n, i) => {
    const cy = y + 4 + rowH * i + rowH / 2;
    ctx.strokeStyle = n.line;
    ctx.lineWidth = 1.5;
    ctx.lineCap = "butt";
    ctx.setLineDash(n.dash ?? []);
    ctx.beginPath();
    ctx.moveTo(x + 10, n.phaseDash ? cy - 2 : cy);
    ctx.lineTo(x + 36, n.phaseDash ? cy - 2 : cy);
    ctx.stroke();
    if (n.phaseDash) {
      ctx.setLineDash(n.phaseDash);
      ctx.beginPath();
      ctx.moveTo(x + 10, cy + 2.5);
      ctx.lineTo(x + 36, cy + 2.5);
      ctx.stroke();
    }
    ctx.setLineDash([]);
    ctx.fillStyle = C.fg;
    ctx.fillText(n.name, x + 42, cy + 0.5);
  });
}

/** The `.step` colour key row: a short line in each step's hue and its label. */
function drawStepKey(ctx: CanvasRenderingContext2D, labels: { label: string; run: number }[], w: number, C: PlotColors): void {
  const S = C.style;
  ctx.font = plotFont(S, Math.max(9, S.legendSize - 1));
  ctx.textBaseline = "middle";
  ctx.textAlign = "left";
  const y = STEPKEY_H / 2;
  let x = 76;
  for (const { label, run } of labels) {
    const tw = ctx.measureText(label).width;
    if (x + 20 + tw > w - 8) {
      ctx.fillStyle = C.text;
      ctx.fillText("…", x, y);
      break;
    }
    ctx.strokeStyle = stepKeyColor(C, run);
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    ctx.moveTo(x, y);
    ctx.lineTo(x + 14, y);
    ctx.stroke();
    ctx.fillStyle = C.text;
    ctx.fillText(label, x + 18, y + 0.5);
    x += 18 + tw + 14;
  }
}

/** Draw the whole plot (legends + panes) into a 2D context of CSS size `L.w × L.h`. */
function drawAll(ctx: CanvasRenderingContext2D, doc: WaveformController, L: Layout, C: PlotColors, dpr: number, o: PlotImageOptions): void {
  const s = doc.state;
  const models = s.panes.map((p) => doc.paneModel(p));
  const rightAxis = models.some((m) => m.axes[1] !== null);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.fillStyle = C.bg;
  ctx.fillRect(0, 0, L.w, L.h);
  s.panes.forEach((pane, i) => {
    const { top, h } = L.panes[i];
    const m = models[i];
    // Stepped data: hues belong to the steps (also when only one is shown).
    const stepped = m.stepCount > 1;
    const lineTraces = [...new Set(m.lines.map((l) => l.trace.id))];
    const multi = stepped && lineTraces.length > 1;
    const phased = new Set(m.lines.filter((l) => l.dashed).map((l) => l.trace.id));
    const boxed = C.style.legend === "boxed";
    const entries = pane.traces.flatMap((t): LegendEntry[] => {
      const k = Math.max(0, lineTraces.indexOf(t.id));
      const styled = multi || (boxed && !!C.style.traceDashes);
      const color = traceLabelColor(C, t, stepped);
      const line = stepped && !t.rgb ? C.fg : C.trace(t.color, t.rgb);
      // A figure legend gives each curve of a complex trace its own entry.
      const parts = boxed && styled ? legendParts(m, t.id, t.name) : null;
      if (parts) return parts.map((p) => ({ name: p.label, color, dash: lineDash(k, p.phase, multi, C.style), phaseDash: null, line }));
      return [
        {
          name: t.name,
          color,
          dash: styled ? lineDash(k, false, multi, C.style) : null,
          phaseDash: styled && phased.has(t.id) ? lineDash(k, true, multi, C.style) : null,
          line,
        },
      ];
    });
    // Legend strip above the pane (a figure's boxed legend goes inside the plot
    // instead; LTspice's band over the pane's top edge is drawn after it).
    const band = boxed ? null : C.style.legendBand;
    let head = boxed ? BOXED_TOP : 0;
    if (band === null) {
      if (!boxed) {
        ctx.setTransform(dpr, 0, 0, dpr, 0, dpr * top);
        drawLegend(ctx, entries, L.pw, C);
        head = LEGEND_H;
      }
      if (C.style.stepKey && stepped && pane.traces.length) {
        ctx.setTransform(dpr, 0, 0, dpr, 0, dpr * (top + LEGEND_H));
        drawStepKey(ctx, m.runs.map((r) => ({ run: r, label: runLabel(doc.ds.runs[r]?.params ?? [], r) })), L.pw, C);
        head += STEPKEY_H;
      }
    }
    // Pane.
    const ph = h - head;
    const xLabels = !s.syncX || i === s.panes.length - 1;
    const g = paneGeom(L.pw, ph, dpr, rightAxis, xLabels, C.style, models);
    // drawPane resets the transform to (dpr, 0, 0, dpr, 0, 0); shift by translating the context state.
    const shifted = translated(ctx, dpr * (top + head));
    drawPane(shifted, g, m, doc.cache, {
      grid: s.grid,
      markPoints: s.markPoints,
      xLabels,
      cursors: o.cursors === true ? cursorDraws(doc, pane.id) : [],
      // Off-scale badges are screen aids, not part of a figure.
      badges: !boxed,
      box: null,
      activeTrace: null,
      stepLegend: s.annotateSteps && doc.isStepped() ? { labels: doc.ds.runs.map((r, k) => runLabel(r.params, k)) } : null,
      annotations: pane.annotations,
      colors: C,
    });
    if (boxed) {
      shifted.setTransform(dpr, 0, 0, dpr, 0, 0);
      drawBoxedLegend(shifted, entries, g.r, g.t, C);
    }
    if (band !== null) {
      ctx.setTransform(dpr, 0, 0, dpr, 0, dpr * top);
      drawLegend(ctx, entries, L.pw, C, { l: g.l, r: g.r, h: band });
    }
  });
  if (L.pw < L.w) drawReadout(ctx, doc, C, L.pw, L.w - L.pw, L.h, dpr, wavePrefs.get().readoutGroupDelay);
}

/**
 * A view of `ctx` whose `setTransform` adds a vertical device-pixel offset,
 * so `drawPane` (which sets absolute transforms) can draw a pane lower down.
 */
function translated(ctx: CanvasRenderingContext2D, dy: number): CanvasRenderingContext2D {
  return new Proxy(ctx, {
    get(target, prop) {
      if (prop === "setTransform")
        return (a: number, b: number, c: number, d: number, e: number, f: number) => target.setTransform(a, b, c, d, e, f + dy);
      const v = Reflect.get(target, prop, target) as unknown;
      return typeof v === "function" ? (v as (...args: unknown[]) => unknown).bind(target) : v;
    },
    set(target, prop, value) {
      return Reflect.set(target, prop, value, target);
    },
  });
}

/** Record the plot as a vector display list. */
export function recordPlot(doc: WaveformController, o: PlotImageOptions): RecordingContext {
  const L = layout(doc, o);
  const rec = new RecordingContext(L.w, L.h);
  drawAll(rec as unknown as CanvasRenderingContext2D, doc, L, imageColors(o.palette), 1, o);
  return rec;
}

/** PNG pixels per CSS px for the options (DPI wins over `scale`). */
export function pngScale(o: Pick<PlotImageOptions, "dpi" | "scale">): number {
  if (o.dpi && o.dpi > 0) return o.dpi / 96;
  return o.scale ?? 2;
}

/** Render the plot as an image (PNG, SVG or PDF blob). */
export async function renderPlotImage(doc: WaveformController, o: PlotImageOptions): Promise<Blob> {
  if (o.format === "svg") return new Blob([toSvg(recordPlot(doc, o))], { type: "image/svg+xml" });
  if (o.format === "pdf") return new Blob([toPdf(recordPlot(doc, o), doc.title()) as BlobPart], { type: "application/pdf" });
  const scale = pngScale(o);
  const dpi = o.dpi ?? scale * 96;
  // Rasterise the vector recording (raster.wasm); a canvas only without it.
  const png = await svgToPng(toSvg(recordPlot(doc, o)), scale);
  if (png) return new Blob([setPngDpi(png, dpi) as BlobPart], { type: "image/png" });
  const L = layout(doc, o);
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(L.w * scale);
  canvas.height = Math.round(L.h * scale);
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("No 2D canvas");
  ctx.imageSmoothingEnabled = true;
  drawAll(ctx, doc, L, imageColors(o.palette), scale, o);
  const blob = await new Promise<Blob>((resolve, reject) => canvas.toBlob((b) => (b ? resolve(b) : reject(new Error("PNG encoding failed"))), "image/png"));
  return withPngDpi(blob, dpi);
}

/** Copy the plot to the clipboard: a 2× PNG, plus SVG where the clipboard takes it. */
export async function copyPlotImage(doc: WaveformController, palette: ImageTheme = "screen"): Promise<void> {
  if (!navigator.clipboard || typeof ClipboardItem === "undefined") throw new Error("The clipboard isn't available here");
  // WebKit only allows clipboard writes inside the user gesture: build the item now with promised blobs.
  const items: Record<string, Promise<Blob>> = { "image/png": renderPlotImage(doc, { format: "png", palette, dpi: 192 }) };
  const supports = (ClipboardItem as unknown as { supports?: (t: string) => boolean }).supports;
  if (supports?.("image/svg+xml")) items["image/svg+xml"] = renderPlotImage(doc, { format: "svg", palette });
  await navigator.clipboard.write([new ClipboardItem(items)]);
}

// ---------------------------------------------------------------- PNG resolution (pHYs)

const CRC_TABLE = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();

function crc32(bytes: Uint8Array): number {
  let c = 0xffffffff;
  for (let i = 0; i < bytes.length; i++) c = CRC_TABLE[(c ^ bytes[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

/**
 * Write the resolution into a PNG (a `pHYs` chunk after IHDR), so word
 * processors place a 300 DPI export at its physical size.
 */
export function setPngDpi(png: Uint8Array, dpi: number): Uint8Array {
  const sig = [137, 80, 78, 71, 13, 10, 26, 10];
  if (png.length < 33 || sig.some((b, i) => png[i] !== b)) return png;
  const ppm = Math.round(dpi / 0.0254);
  const chunk = new Uint8Array(21);
  const dv = new DataView(chunk.buffer);
  dv.setUint32(0, 9);
  chunk.set([0x70, 0x48, 0x59, 0x73], 4); // "pHYs"
  dv.setUint32(8, ppm);
  dv.setUint32(12, ppm);
  chunk[16] = 1; // metre
  dv.setUint32(17, crc32(chunk.subarray(4, 17)));
  // Drop an existing pHYs, insert ours after IHDR (8 + 25 bytes).
  const parts: Uint8Array[] = [png.subarray(0, 33), chunk];
  let p = 33;
  while (p + 8 <= png.length) {
    const len = new DataView(png.buffer, png.byteOffset + p).getUint32(0);
    const type = String.fromCharCode(...png.subarray(p + 4, p + 8));
    const end = p + 12 + len;
    if (type !== "pHYs") parts.push(png.subarray(p, end));
    p = end;
  }
  const out = new Uint8Array(parts.reduce((a, b) => a + b.length, 0));
  let o = 0;
  for (const b of parts) {
    out.set(b, o);
    o += b.length;
  }
  return out;
}

async function withPngDpi(blob: Blob, dpi: number): Promise<Blob> {
  const bytes = new Uint8Array(await blob.arrayBuffer());
  return new Blob([setPngDpi(bytes, dpi) as BlobPart], { type: "image/png" });
}
