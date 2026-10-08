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
import { plotColors, type PlotColors, type PlotThemeId } from "./prefs";
import { drawPane, paneGeom, plotFont, stepKeyColor, traceDash, type CursorDraw } from "./render";
import { RecordingContext, toPdf, toSvg } from "./vector";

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
  /** Include cursors (default true). */
  cursors?: boolean;
}

const LEGEND_H = 22;
const STEPKEY_H = 18;

interface Layout {
  w: number;
  h: number;
  panes: { top: number; h: number }[];
}

export function defaultImageHeight(panes: number): number {
  return Math.min(1600, 120 + 340 * panes);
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
  return { w, h, panes };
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

/** The legend strip: swatch + name (TurboSpice, Publication) or names spread in trace colour (LTspice). */
function drawLegend(ctx: CanvasRenderingContext2D, names: { name: string; color: string; dash: number[] | null }[], w: number, C: PlotColors, stepped: boolean): void {
  const S = C.style;
  ctx.font = plotFont(S, S.legendSize, S.legendWeight);
  ctx.textBaseline = "middle";
  const y = LEGEND_H / 2 + 0.5;
  if (S.legend === "spread") {
    const left = 76;
    const span = (w - left - 16) / Math.max(1, names.length);
    ctx.textAlign = "center";
    names.forEach((n, i) => {
      ctx.fillStyle = n.color;
      ctx.fillText(n.name, left + span * (i + 0.5), y);
    });
    return;
  }
  ctx.textAlign = "left";
  let x = 76;
  for (const n of names) {
    const lineColor = stepped ? C.fg : n.color;
    ctx.strokeStyle = lineColor;
    ctx.lineWidth = 2;
    ctx.setLineDash(n.dash ?? []);
    ctx.beginPath();
    ctx.moveTo(x, LEGEND_H / 2);
    ctx.lineTo(x + 18, LEGEND_H / 2);
    ctx.stroke();
    ctx.setLineDash([]);
    ctx.fillStyle = S.theme === "publication" ? C.fg : n.color;
    ctx.fillText(n.name, x + 23, y);
    x += 23 + ctx.measureText(n.name).width + 18;
  }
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
  const rightAxis = s.panes.some((p) => doc.paneModel(p).axes[1] !== null);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.fillStyle = C.bg;
  ctx.fillRect(0, 0, L.w, L.h);
  s.panes.forEach((pane, i) => {
    const { top, h } = L.panes[i];
    const m = doc.paneModel(pane);
    const stepped = m.runs.length > 1;
    // Legend strip.
    ctx.setTransform(dpr, 0, 0, dpr, 0, dpr * top);
    drawLegend(
      ctx,
      pane.traces.map((t, k) => ({ name: t.name, color: C.trace(t.color, t.rgb), dash: stepped && pane.traces.length > 1 ? traceDash(k, true) : null })),
      L.w,
      C,
      stepped,
    );
    let head = LEGEND_H;
    if (stepped && pane.traces.length) {
      ctx.setTransform(dpr, 0, 0, dpr, 0, dpr * (top + LEGEND_H));
      drawStepKey(ctx, m.runs.map((r) => ({ run: r, label: runLabel(doc.ds.runs[r]?.params ?? [], r) })), L.w, C);
      head += STEPKEY_H;
    }
    // Pane.
    const ph = h - head;
    const xLabels = !s.syncX || i === s.panes.length - 1;
    const g = paneGeom(L.w, ph, dpr, rightAxis, xLabels, C.style);
    // drawPane resets the transform to (dpr, 0, 0, dpr, 0, 0); shift by translating the context state.
    const shifted = translated(ctx, dpr * (top + head));
    drawPane(shifted, g, m, doc.cache, {
      grid: s.grid,
      markPoints: s.markPoints,
      xLabels,
      cursors: o.cursors === false ? [] : cursorDraws(doc, pane.id),
      box: null,
      activeTrace: null,
      stepLegend: s.annotateSteps && doc.isStepped() ? { labels: doc.ds.runs.map((r, k) => runLabel(r.params, k)) } : null,
      annotations: pane.annotations,
      colors: C,
    });
  });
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
  const L = layout(doc, o);
  const scale = pngScale(o);
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(L.w * scale);
  canvas.height = Math.round(L.h * scale);
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("No 2D canvas");
  ctx.imageSmoothingEnabled = true;
  drawAll(ctx, doc, L, imageColors(o.palette), scale, o);
  const blob = await new Promise<Blob>((resolve, reject) => canvas.toBlob((b) => (b ? resolve(b) : reject(new Error("PNG encoding failed"))), "image/png"));
  const dpi = o.dpi ?? scale * 96;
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
