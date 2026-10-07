/**
 * Plot images: every pane with its legend, rendered off-screen at 2× (or any
 * scale) in the screen or print colours, as PNG, SVG or for the clipboard.
 * `renderPlotImage` is also what printing uses (the app's print pipeline
 * draws the returned image).
 *
 * SVG output runs the same `drawPane` code against `SvgContext`, a recording
 * stand-in for the subset of CanvasRenderingContext2D the renderer uses.
 */
import { runLabel } from "./data";
import type { WaveformController } from "./controller";
import { interpAt } from "./data";
import { plotColors, type PlotColors } from "./prefs";
import { drawPane, paneGeom, type CursorDraw } from "./render";

export interface PlotImageOptions {
  /** CSS size of the image (default 1200 × 400 per pane, max 1600 high). */
  width?: number;
  height?: number;
  /** Pixel scale for PNG (default 2). */
  scale?: number;
  /** Screen colours, or print colours (white background). */
  palette?: "screen" | "print";
  format: "png" | "svg";
  /** Include cursors (default true). */
  cursors?: boolean;
}

const LEGEND_H = 22;
const FONT = "ui-sans-serif, system-ui, -apple-system, 'Segoe UI', sans-serif";

interface Layout {
  w: number;
  h: number;
  panes: { top: number; h: number }[];
}

function layout(doc: WaveformController, o: PlotImageOptions): Layout {
  const s = doc.state;
  const w = o.width ?? 1200;
  const h = o.height ?? Math.min(1600, 120 + 340 * s.panes.length);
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

/** Draw the whole plot (legends + panes) into a 2D context of CSS size `L.w × L.h`. */
function drawAll(ctx: CanvasRenderingContext2D, doc: WaveformController, L: Layout, C: PlotColors, dpr: number, o: PlotImageOptions): void {
  const s = doc.state;
  const rightAxis = s.panes.some((p) => doc.paneModel(p).axes[1] !== null);
  s.panes.forEach((pane, i) => {
    const { top, h } = L.panes[i];
    const m = doc.paneModel(pane);
    // Legend strip.
    ctx.setTransform(dpr, 0, 0, dpr, 0, dpr * top);
    ctx.fillStyle = C.bg;
    ctx.fillRect(0, 0, L.w, LEGEND_H);
    ctx.font = `600 12px ${FONT}`;
    ctx.textBaseline = "middle";
    ctx.textAlign = "left";
    let x = 76;
    for (const t of pane.traces) {
      const col = C.trace(t.color, t.rgb);
      ctx.fillStyle = col;
      ctx.fillRect(x, LEGEND_H / 2 - 1.5, 12, 3);
      ctx.fillText(t.name, x + 16, LEGEND_H / 2 + 0.5);
      x += 16 + ctx.measureText(t.name).width + 18;
    }
    // Pane.
    const ph = h - LEGEND_H;
    const g = paneGeom(L.w, ph, dpr, rightAxis, !s.syncX || i === s.panes.length - 1);
    // drawPane resets the transform to (dpr, 0, 0, dpr, 0, 0); shift by translating the context state.
    const shifted = translated(ctx, dpr * (top + LEGEND_H));
    drawPane(shifted, g, m, doc.cache, {
      grid: s.grid,
      markPoints: s.markPoints,
      xLabels: !s.syncX || i === s.panes.length - 1,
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

/** Render the plot as an image (PNG or SVG blob). */
export async function renderPlotImage(doc: WaveformController, o: PlotImageOptions): Promise<Blob> {
  const L = layout(doc, o);
  const C = plotColors(o.palette === "print" ? "white" : undefined);
  if (o.format === "svg") {
    const svg = new SvgContext(L.w, L.h);
    drawAll(svg as unknown as CanvasRenderingContext2D, doc, L, C, 1, o);
    return new Blob([svg.toString()], { type: "image/svg+xml" });
  }
  const scale = o.scale ?? 2;
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(L.w * scale);
  canvas.height = Math.round(L.h * scale);
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("No 2D canvas");
  drawAll(ctx, doc, L, C, scale, o);
  return new Promise((resolve, reject) => canvas.toBlob((b) => (b ? resolve(b) : reject(new Error("PNG encoding failed"))), "image/png"));
}

/** Copy the plot to the clipboard as a PNG image. */
export async function copyPlotImage(doc: WaveformController, palette: "screen" | "print" = "screen"): Promise<void> {
  const blob = await renderPlotImage(doc, { format: "png", palette });
  if (!navigator.clipboard || typeof ClipboardItem === "undefined") throw new Error("The clipboard isn't available here");
  await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
}

// ---------------------------------------------------------------- SVG recording context

type M = [number, number, number, number, number, number];

const mul = (m: M, n: M): M => [
  m[0] * n[0] + m[2] * n[1],
  m[1] * n[0] + m[3] * n[1],
  m[0] * n[2] + m[2] * n[3],
  m[1] * n[2] + m[3] * n[3],
  m[0] * n[4] + m[2] * n[5] + m[4],
  m[1] * n[4] + m[3] * n[5] + m[5],
];

const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const n2 = (v: number) => (Number.isFinite(v) ? Math.round(v * 100) / 100 : 0);

let measurer: CanvasRenderingContext2D | null = null;

interface SvgState {
  m: M;
  fillStyle: string;
  strokeStyle: string;
  lineWidth: number;
  dash: number[];
  font: string;
  textAlign: CanvasTextAlign;
  textBaseline: CanvasTextBaseline;
  globalAlpha: number;
  clip: string | null;
}

/**
 * Records the Canvas 2D calls the plot renderer makes and writes SVG.
 * Supports paths (moveTo, lineTo, arc, arcTo, ellipse, rect, closePath),
 * fill/stroke, rectangles, text, dashes, transforms, alpha and rect clips.
 */
export class SvgContext {
  private out: string[] = [];
  private defs: string[] = [];
  private path: string[] = [];
  private st: SvgState = { m: [1, 0, 0, 1, 0, 0], fillStyle: "#000", strokeStyle: "#000", lineWidth: 1, dash: [], font: "10px sans-serif", textAlign: "start", textBaseline: "alphabetic", globalAlpha: 1, clip: null };
  private stack: SvgState[] = [];
  private clipSeq = 0;
  lineJoin: CanvasLineJoin = "round";
  lineCap: CanvasLineCap = "round";

  constructor(
    readonly width: number,
    readonly height: number,
  ) {}

  // -- state properties
  get fillStyle() {
    return this.st.fillStyle;
  }
  set fillStyle(v: string) {
    this.st.fillStyle = String(v);
  }
  get strokeStyle() {
    return this.st.strokeStyle;
  }
  set strokeStyle(v: string) {
    this.st.strokeStyle = String(v);
  }
  get lineWidth() {
    return this.st.lineWidth;
  }
  set lineWidth(v: number) {
    this.st.lineWidth = v;
  }
  get font() {
    return this.st.font;
  }
  set font(v: string) {
    this.st.font = v;
  }
  get textAlign() {
    return this.st.textAlign;
  }
  set textAlign(v: CanvasTextAlign) {
    this.st.textAlign = v;
  }
  get textBaseline() {
    return this.st.textBaseline;
  }
  set textBaseline(v: CanvasTextBaseline) {
    this.st.textBaseline = v;
  }
  get globalAlpha() {
    return this.st.globalAlpha;
  }
  set globalAlpha(v: number) {
    this.st.globalAlpha = v;
  }
  setLineDash(d: number[]) {
    this.st.dash = [...d];
  }

  // -- transforms
  setTransform(a: number, b: number, c: number, d: number, e: number, f: number) {
    this.st.m = [a, b, c, d, e, f];
  }
  translate(x: number, y: number) {
    this.st.m = mul(this.st.m, [1, 0, 0, 1, x, y]);
  }
  rotate(t: number) {
    this.st.m = mul(this.st.m, [Math.cos(t), Math.sin(t), -Math.sin(t), Math.cos(t), 0, 0]);
  }
  scale(x: number, y: number) {
    this.st.m = mul(this.st.m, [x, 0, 0, y, 0, 0]);
  }
  save() {
    this.stack.push({ ...this.st, dash: [...this.st.dash] });
  }
  restore() {
    const s = this.stack.pop();
    if (s) this.st = s;
  }

  private pt(x: number, y: number): [number, number] {
    const m = this.st.m;
    return [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]];
  }
  private scaleFactor(): number {
    const m = this.st.m;
    return Math.sqrt(Math.abs(m[0] * m[3] - m[1] * m[2])) || 1;
  }

  // -- paths
  beginPath() {
    this.path = [];
  }
  moveTo(x: number, y: number) {
    const [a, b] = this.pt(x, y);
    this.path.push(`M${n2(a)} ${n2(b)}`);
  }
  lineTo(x: number, y: number) {
    const [a, b] = this.pt(x, y);
    this.path.push(`L${n2(a)} ${n2(b)}`);
  }
  closePath() {
    this.path.push("Z");
  }
  rect(x: number, y: number, w: number, h: number) {
    this.moveTo(x, y);
    this.lineTo(x + w, y);
    this.lineTo(x + w, y + h);
    this.lineTo(x, y + h);
    this.closePath();
  }
  arc(x: number, y: number, r: number, a0: number, a1: number) {
    this.ellipse(x, y, r, r, 0, a0, a1);
  }
  ellipse(x: number, y: number, rx: number, ry: number, _rot: number, a0: number, a1: number) {
    const full = Math.abs(a1 - a0) >= Math.PI * 2 - 1e-9;
    const steps = full ? 48 : Math.max(4, Math.ceil((Math.abs(a1 - a0) / (Math.PI * 2)) * 48));
    for (let i = 0; i <= steps; i++) {
      const t = a0 + ((a1 - a0) * i) / steps;
      const px = x + rx * Math.cos(t);
      const py = y + ry * Math.sin(t);
      if (i === 0 && (this.path.length === 0 || full)) this.moveTo(px, py);
      else this.lineTo(px, py);
    }
    if (full) this.closePath();
  }
  arcTo(x1: number, y1: number) {
    this.lineTo(x1, y1);
  }
  clip() {
    const id = `c${++this.clipSeq}`;
    this.defs.push(`<clipPath id="${id}"><path d="${this.path.join("")}"/></clipPath>`);
    this.st.clip = id;
  }

  private attrs(kind: "fill" | "stroke"): string {
    const s = this.st;
    const alpha = s.globalAlpha < 1 ? ` opacity="${s.globalAlpha}"` : "";
    const clip = s.clip ? ` clip-path="url(#${s.clip})"` : "";
    if (kind === "fill") return `fill="${esc(s.fillStyle)}" stroke="none"${alpha}${clip}`;
    const k = this.scaleFactor();
    const dash = s.dash.length ? ` stroke-dasharray="${s.dash.map((d) => n2(d * k)).join(" ")}"` : "";
    return `fill="none" stroke="${esc(s.strokeStyle)}" stroke-width="${n2(s.lineWidth * k)}" stroke-linejoin="${this.lineJoin}" stroke-linecap="${this.lineCap}"${dash}${alpha}${clip}`;
  }
  fill() {
    if (this.path.length) this.out.push(`<path d="${this.path.join("")}" ${this.attrs("fill")}/>`);
  }
  stroke() {
    if (this.path.length) this.out.push(`<path d="${this.path.join("")}" ${this.attrs("stroke")}/>`);
  }
  fillRect(x: number, y: number, w: number, h: number) {
    const saved = this.path;
    this.beginPath();
    this.rect(x, y, w, h);
    this.fill();
    this.path = saved;
  }
  strokeRect(x: number, y: number, w: number, h: number) {
    const saved = this.path;
    this.beginPath();
    this.rect(x, y, w, h);
    this.stroke();
    this.path = saved;
  }
  clearRect() {}

  // -- text
  measureText(text: string): TextMetrics {
    if (!measurer && typeof document !== "undefined") measurer = document.createElement("canvas").getContext("2d");
    if (measurer) {
      measurer.font = this.st.font;
      return measurer.measureText(text);
    }
    const px = Number(/(\d+(?:\.\d+)?)px/.exec(this.st.font)?.[1] ?? 10);
    return { width: text.length * px * 0.55 } as TextMetrics;
  }
  fillText(text: string, x: number, y: number) {
    const s = this.st;
    const m = s.m;
    const anchor = s.textAlign === "center" ? "middle" : s.textAlign === "right" || s.textAlign === "end" ? "end" : "start";
    const base = s.textBaseline === "middle" ? "central" : s.textBaseline === "top" ? "hanging" : s.textBaseline === "bottom" ? "text-after-edge" : "alphabetic";
    const size = Number(/(\d+(?:\.\d+)?)px/.exec(s.font)?.[1] ?? 10);
    const weight = /\b(600|700|bold)\b/.exec(s.font)?.[1] ?? "normal";
    const tf = `matrix(${m.map(n2).join(" ")})`;
    const alpha = s.globalAlpha < 1 ? ` opacity="${s.globalAlpha}"` : "";
    const clip = s.clip ? ` clip-path="url(#${s.clip})"` : "";
    this.out.push(
      `<text transform="${tf}" x="${n2(x)}" y="${n2(y)}" fill="${esc(s.fillStyle)}" font-family="${esc(FONT)}" font-size="${size}" font-weight="${weight}" text-anchor="${anchor}" dominant-baseline="${base}"${alpha}${clip}>${esc(text)}</text>`,
    );
  }

  toString(): string {
    return `<?xml version="1.0" encoding="UTF-8"?>\n<svg xmlns="http://www.w3.org/2000/svg" width="${this.width}" height="${this.height}" viewBox="0 0 ${this.width} ${this.height}"><defs>${this.defs.join("")}</defs>${this.out.join("\n")}</svg>\n`;
  }
}
