/**
 * Canvas2D renderer for one plot pane: grid, axes with tick labels and
 * titles, traces (min/max decimated), `.step` hues and legend, annotations,
 * off-scale badges, cursors and the zoom box. Drawing happens at device pixel
 * resolution for crisp lines. The same code renders image exports (see
 * exportImage.ts), with an SVG-recording context for vector output.
 */
import { Scale, formatEngLabel, formatLinearTicks, linearTicks, logTicks, type Ticks } from "./axes";
import { interpAt, runLabel, type SeriesCache } from "./data";
import { decimate } from "./decimate";
import type { PaneModel, PlotLine } from "./plotmodel";
import { lineSeries } from "./plotmodel";
import { plotColors, wavePrefs, type PlotColors } from "./prefs";
import type { Annotation, LineStyle } from "./state";

export interface Geom {
  /** CSS size of the canvas. */
  w: number;
  h: number;
  dpr: number;
  /** Plot rectangle in CSS px. */
  l: number;
  t: number;
  r: number;
  b: number;
}

export const LEFT_MARGIN = 76;
export const RIGHT_MARGIN_AXIS = 74;
export const RIGHT_MARGIN = 16;
export const X_LABEL_HEIGHT = 22;

export function paneGeom(w: number, h: number, dpr: number, rightAxis: boolean, xLabels: boolean): Geom {
  const l = LEFT_MARGIN;
  const r = Math.max(l + 10, w - (rightAxis ? RIGHT_MARGIN_AXIS : RIGHT_MARGIN));
  const t = 10;
  const b = Math.max(t + 10, h - (xLabels ? X_LABEL_HEIGHT + 4 : 10));
  return { w, h, dpr, l, t, r, b };
}

export interface Scales {
  x: Scale;
  y: [Scale | null, Scale | null];
}

export function scalesFor(g: Geom, m: PaneModel): Scales {
  return {
    x: new Scale(m.x.min, m.x.max, m.xLog, g.l, g.r),
    y: [
      m.axes[0] ? new Scale(m.axes[0].range.min, m.axes[0].range.max, m.axes[0].log, g.b, g.t) : null,
      m.axes[1] ? new Scale(m.axes[1].range.min, m.axes[1].range.max, m.axes[1].log, g.b, g.t) : null,
    ],
  };
}

export interface CursorDraw {
  index: 0 | 1;
  /** Data x of the vertical line, or null for parametric plots (crosshair markers only). */
  x: number | null;
  /** Points on the cursor's trace: display x (parametric) and y with their axis. */
  points: { x?: number; y: number; axis: 0 | 1 }[];
}

export interface DrawOptions {
  grid: boolean;
  markPoints: boolean;
  xLabels: boolean;
  cursors: CursorDraw[];
  box: { x0: number; y0: number; x1: number; y1: number } | null;
  /** Highlight this trace id (active trace). */
  activeTrace: string | null;
  /** Run (and trace) the first cursor sits on: drawn thicker, the trace's other runs dimmed. */
  cursorRun?: { traceId: string; run: number } | null;
  /** Hovered run (tooltip): drawn thicker. */
  hoverRun?: { traceId: string; run: number } | null;
  /** Show the `.step` legend. */
  stepLegend?: { labels: string[] } | null;
  annotations?: Annotation[];
  /** Selected annotation id (drawn with handles). */
  selectedAnnotation?: string | null;
  /** Colours (default: preferences + theme). */
  colors?: PlotColors;
  /** Line width scale (image export at 2×). */
  traceWidth?: number;
  cursorWidth?: number;
  /** Draw off-scale badges for traces outside the visible y range. */
  badges?: boolean;
  /** Draw axis titles. */
  titles?: boolean;
}

// ---------------------------------------------------------------- colors

function parseColor(c: string): [number, number, number] | null {
  const m = /^#([0-9a-f]{6})$/i.exec(c.trim());
  if (m) {
    const n = parseInt(m[1], 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }
  const r = /^rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)/i.exec(c.trim());
  if (r) return [+r[1], +r[2], +r[3]];
  return null;
}

/** Mix color `a` toward `b` by `t` (0..1). Falls back to `a`. */
export function mixColor(a: string, b: string, t: number): string {
  const ca = parseColor(a);
  const cb = parseColor(b);
  if (!ca || !cb || t <= 0) return a;
  const m = ca.map((v, i) => Math.round(v + (cb[i] - v) * t));
  return `rgb(${m[0]}, ${m[1]}, ${m[2]})`;
}

export function withAlpha(c: string, alpha: number): string {
  const p = parseColor(c);
  return p ? `rgba(${p[0]}, ${p[1]}, ${p[2]}, ${alpha})` : c;
}

/** Color of run `k` of `n` for a trace: same hue, gently varied lightness. */
export function runColor(base: string, k: number, n: number, toward: string): string {
  if (n <= 1) return base;
  return mixColor(base, toward, (k / (n - 1)) * 0.45);
}

/** Most runs that get their own palette hue (more runs share the trace hue with varied lightness). */
export const DISTINCT_RUNS = 10;

/**
 * Colour of run `k` (of `n` shown) of a trace. A pane with one stepped trace
 * and few runs gives every run its own hue so steps are easy to tell apart.
 */
export function stepColor(colors: PlotColors, line: PlotLine, k: number, n: number, distinct: boolean): string {
  if (distinct && n > 1 && !line.trace.rgb) return colors.trace(line.trace.color + k);
  return runColor(colors.trace(line.trace.color, line.trace.rgb), k, n, colors.fg);
}

/** True when a pane's runs get distinct hues (one trace, few runs). */
export function distinctRuns(m: PaneModel): boolean {
  const traces = new Set(m.lines.map((l) => l.trace.id));
  return traces.size === 1 && m.runs.length > 1 && m.runs.length <= DISTINCT_RUNS;
}

// ---------------------------------------------------------------- ticks

/** Linear ticks every `step` inside [min, max]. */
export function stepTicks(min: number, max: number, step: number): Ticks {
  if (!(step > 0) || (max - min) / step > 200) return linearTicks(min, max, 6);
  const major: number[] = [];
  const first = Math.ceil(min / step - 1e-9);
  for (let k = first; k * step <= max + step * 1e-9; k++) major.push(Math.abs(k * step) < step * 1e-9 ? 0 : k * step);
  return { major, minor: [], step };
}

export function xTicks(m: PaneModel, g: Geom): Ticks {
  const w = g.r - g.l;
  if (m.xLog) return logTicks(m.x.min, m.x.max, Math.max(2, Math.floor(w / 64)));
  if (m.xTick) return stepTicks(m.x.min, m.x.max, m.xTick);
  return linearTicks(m.x.min, m.x.max, Math.max(2, Math.floor(w / 96)));
}

export function yTicks(min: number, max: number, g: Geom, log = false, tick: number | null = null): Ticks {
  const n = Math.max(2, Math.min(10, Math.floor((g.b - g.t) / 38)));
  if (log) return logTicks(min, max, n);
  if (tick) return stepTicks(min, max, tick);
  return linearTicks(min, max, n);
}

function tickLabels(t: Ticks, unit: string, log: boolean): string[] {
  if (log) return t.major.map((v) => formatEngLabel(v, unit, 3));
  return formatLinearTicks(t.major, t.step, unit);
}

// ---------------------------------------------------------------- drawing

let scratch: Float64Array<ArrayBufferLike> = new Float64Array(0);

const DASHES: Record<LineStyle, number[]> = { solid: [], dash: [7, 4], dot: [1.5, 3], dashdot: [7, 3, 1.5, 3] };

export function drawPane(ctx: CanvasRenderingContext2D, g: Geom, m: PaneModel, cache: SeriesCache, o: DrawOptions): void {
  const dpr = g.dpr;
  const C = o.colors ?? plotColors();
  const prefs = wavePrefs.get();
  const traceW = o.traceWidth ?? prefs.traceWidth;
  const font = "ui-sans-serif, system-ui, -apple-system, 'Segoe UI', sans-serif";
  const sc = scalesFor(g, m);

  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.fillStyle = C.bg;
  ctx.fillRect(0, 0, g.w, g.h);

  const xt = xTicks(m, g);
  const ax0 = m.axes[0];
  const ax1 = m.axes[1];
  const yt0 = ax0 ? yTicks(ax0.range.min, ax0.range.max, g, ax0.log, ax0.tick) : null;
  const yt1 = ax1 ? yTicks(ax1.range.min, ax1.range.max, g, ax1.log, ax1.tick) : null;

  // Grid (snapped to device pixels for crisp 1px lines).
  const crisp = (v: number) => (Math.round(v * dpr) + 0.5) / dpr;
  if (o.grid) {
    ctx.lineWidth = 1 / dpr;
    ctx.strokeStyle = C.grid;
    ctx.beginPath();
    for (const v of xt.major) {
      const p = crisp(sc.x.toPx(v));
      ctx.moveTo(p, g.t);
      ctx.lineTo(p, g.b);
    }
    if (yt0 && sc.y[0])
      for (const v of yt0.major) {
        const p = crisp(sc.y[0].toPx(v));
        ctx.moveTo(g.l, p);
        ctx.lineTo(g.r, p);
      }
    ctx.stroke();
    const minors: [number, number, number, number][] = [];
    for (const v of xt.minor) {
      const p = crisp(sc.x.toPx(v));
      minors.push([p, g.t, p, g.b]);
    }
    if (yt0 && sc.y[0])
      for (const v of yt0.minor) {
        const p = crisp(sc.y[0].toPx(v));
        minors.push([g.l, p, g.r, p]);
      }
    if (minors.length) {
      ctx.strokeStyle = withAlpha(C.grid, 0.6);
      ctx.setLineDash([2, 3]);
      ctx.beginPath();
      for (const [a, b, c, d] of minors) {
        ctx.moveTo(a, b);
        ctx.lineTo(c, d);
      }
      ctx.stroke();
      ctx.setLineDash([]);
    }
  }

  // Frame.
  ctx.lineWidth = 1 / dpr;
  ctx.strokeStyle = C.axis;
  ctx.strokeRect(crisp(g.l), crisp(g.t), Math.round((g.r - g.l) * dpr) / dpr, Math.round((g.b - g.t) * dpr) / dpr);

  // Tick marks + labels.
  ctx.font = `11px ${font}`;
  ctx.fillStyle = C.text;
  ctx.strokeStyle = C.axis;
  ctx.beginPath();
  for (const v of xt.major) {
    const p = crisp(sc.x.toPx(v));
    ctx.moveTo(p, g.b);
    ctx.lineTo(p, g.b + 4);
  }
  for (const v of xt.minor) {
    const p = crisp(sc.x.toPx(v));
    ctx.moveTo(p, g.b);
    ctx.lineTo(p, g.b + 2);
  }
  for (const [yt, ys, x0, x1] of [
    [yt0, sc.y[0], g.l - 4, g.l],
    [yt1, sc.y[1], g.r, g.r + 4],
  ] as const) {
    if (!yt || !ys) continue;
    for (const v of yt.major) {
      const p = crisp(ys.toPx(v));
      ctx.moveTo(x0, p);
      ctx.lineTo(x1, p);
    }
  }
  ctx.stroke();

  if (o.xLabels) {
    ctx.textAlign = "center";
    ctx.textBaseline = "top";
    const labels = tickLabels(xt, m.xUnit, m.xLog);
    let lastRight = -Infinity;
    xt.major.forEach((v, i) => {
      const p = sc.x.toPx(v);
      const w = ctx.measureText(labels[i]).width;
      let cx = p;
      if (cx - w / 2 < g.l - 30) cx = g.l - 30 + w / 2;
      if (cx + w / 2 > g.w - 2) cx = g.w - 2 - w / 2;
      if (cx - w / 2 < lastRight + 8) return;
      ctx.fillText(labels[i], cx, g.b + 7);
      lastRight = cx + w / 2;
    });
  }
  ctx.textBaseline = "middle";
  if (yt0 && sc.y[0] && ax0) {
    ctx.textAlign = "right";
    drawYLabels(ctx, yt0, sc.y[0], ax0.unit, ax0.log, g.l - 7, g);
  }
  if (yt1 && sc.y[1] && ax1) {
    ctx.textAlign = "left";
    drawYLabels(ctx, yt1, sc.y[1], ax1.unit, ax1.log, g.r + 7, g);
  }

  // Axis titles (P2-43).
  if (o.titles !== false) {
    ctx.font = `600 10px ${font}`;
    ctx.fillStyle = withAlpha(C.text, 0.85);
    const vtitle = (text: string, x: number) => {
      if (!text) return;
      ctx.save();
      ctx.translate(x, (g.t + g.b) / 2);
      ctx.rotate(-Math.PI / 2);
      ctx.textAlign = "center";
      ctx.textBaseline = "middle";
      ctx.fillText(fitText(ctx, text, g.b - g.t - 4), 0, 0);
      ctx.restore();
    };
    if (ax0) vtitle(axisTitle(ax0.label, ax0.unit), 8);
    if (ax1) vtitle(axisTitle(ax1.label, ax1.unit), g.w - 8);
    if (o.xLabels && m.xLabel) {
      ctx.textAlign = "left";
      ctx.textBaseline = "top";
      // The corner is narrow: "Frequency (Hz)" falls back to "f (Hz)" rather than "Frequ…".
      const full = axisTitle(m.xLabel, m.xUnit);
      const short = m.xUnit && /^[A-Za-z]/.test(m.xLabel) ? `${m.xLabel[0].toLowerCase()} (${m.xUnit})` : full;
      const w = g.l - 34;
      ctx.fillText(fitText(ctx, ctx.measureText(full).width <= w ? full : short, w), 4, g.b + 7);
    }
  }

  // Traces.
  ctx.save();
  ctx.beginPath();
  ctx.rect(g.l, g.t, g.r - g.l, g.b - g.t);
  ctx.clip();
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.lineJoin = "round";
  ctx.lineCap = "round";
  const n = m.runs.length;
  const distinct = distinctRuns(m);
  // Inactive traces first, then the active trace on top.
  const ordered = [...m.lines].sort((a, b) => Number(a.trace.id === o.activeTrace) - Number(b.trace.id === o.activeTrace));
  for (const line of ordered) {
    const ys = sc.y[line.axis];
    if (!ys) continue;
    const focus = (o.hoverRun && o.hoverRun.traceId === line.trace.id ? o.hoverRun : null) ?? (o.cursorRun && o.cursorRun.traceId === line.trace.id && n > 1 ? o.cursorRun : null);
    // The focused run last (on top).
    const order = focus ? [...m.runs.filter((r) => r !== focus.run), focus.run].filter((r) => m.runs.includes(r)) : m.runs;
    for (const run of order) {
      const k = m.runs.indexOf(run);
      let color = stepColor(C, line, k, n, distinct);
      let width = (line.trace.id === o.activeTrace ? traceW * 1.28 : traceW) * dpr;
      if (focus) {
        if (run === focus.run) width *= 1.9;
        else color = withAlpha(mixColor(color, C.bg, 0.25), 0.45);
      }
      drawSeries(ctx, cache, line, run, sc.x, ys, g, color, o.markPoints, width);
    }
  }
  ctx.restore();

  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

  // Annotations.
  if (o.annotations?.length) drawAnnotations(ctx, g, sc, o.annotations, o.selectedAnnotation ?? null, C, font);

  // Off-scale badges (P2-50).
  if (o.badges !== false) drawBadges(ctx, g, sc, m, cache, C, font);

  // .step legend (P1-40).
  if (o.stepLegend && m.runs.length > 1 && m.lines.length) drawStepLegend(ctx, g, m, C, distinct, o.stepLegend.labels, font);

  // Cursors.
  for (const c of o.cursors) drawCursor(ctx, g, sc, c, font, C, o.cursorWidth ?? prefs.cursorWidth);

  // Zoom box.
  if (o.box) {
    const x0 = Math.min(o.box.x0, o.box.x1);
    const y0 = Math.min(o.box.y0, o.box.y1);
    const w = Math.abs(o.box.x1 - o.box.x0);
    const h = Math.abs(o.box.y1 - o.box.y0);
    ctx.fillStyle = withAlpha(C.accent, 0.1);
    ctx.fillRect(x0, y0, w, h);
    ctx.strokeStyle = C.accent;
    ctx.lineWidth = 1;
    ctx.setLineDash([4, 3]);
    ctx.strokeRect(Math.round(x0) + 0.5, Math.round(y0) + 0.5, Math.round(w), Math.round(h));
    ctx.setLineDash([]);
  }
}

/** "Voltage (V)", "Magnitude (dB)", or just the label/unit. */
export function axisTitle(label: string, unit: string): string {
  if (label && unit && !label.includes(`(${unit})`)) return `${label} (${unit})`;
  return label || unit;
}

function fitText(ctx: CanvasRenderingContext2D, text: string, maxW: number): string {
  if (ctx.measureText(text).width <= maxW) return text;
  let s = text;
  while (s.length > 1 && ctx.measureText(`${s}…`).width > maxW) s = s.slice(0, -1);
  return `${s}…`;
}

function drawYLabels(ctx: CanvasRenderingContext2D, t: Ticks, s: Scale, unit: string, log: boolean, x: number, g: Geom): void {
  const labels = tickLabels(t, unit, log);
  let last = Infinity;
  t.major.forEach((v, i) => {
    let p = s.toPx(v);
    if (p < g.t - 0.5 || p > g.b + 0.5) return;
    p = Math.min(Math.max(p, 7), g.h - 7);
    if (Math.abs(last - p) < 13) return;
    ctx.fillText(labels[i], x, p);
    last = p;
  });
}

const DASH = [6, 4];

function drawSeries(
  ctx: CanvasRenderingContext2D,
  cache: SeriesCache,
  line: PlotLine,
  run: number,
  xs: Scale,
  ys: Scale,
  g: Geom,
  color: string,
  markPoints: boolean,
  width: number,
): void {
  const dpr = g.dpr;
  const s = lineSeries(cache, line, run);
  if (s.x.length === 0) return;
  const toPxX = (v: number) => {
    const p = xs.toPx(v) * dpr;
    return p > 1e6 ? 1e6 : p < -1e6 ? -1e6 : p;
  };
  const toPxY = (v: number) => {
    const p = ys.toPx(v) * dpr;
    return p > 1e6 ? 1e6 : p < -1e6 ? -1e6 : p;
  };
  let pts: Float64Array<ArrayBufferLike>;
  let count: number;
  let raw = true;
  if (s.monotonic) {
    const poly = decimate(
      {
        x: s.x,
        y: s.y,
        pyramid: s.pyramid(),
        xmin: xs.min,
        xmax: xs.max,
        px0: g.l * dpr,
        px1: g.r * dpr,
        xToPx: toPxX,
        pxToX: (p) => xs.fromPx(p / dpr),
      },
      scratch,
    );
    if (poly.pts.length > scratch.length) scratch = poly.pts;
    pts = poly.pts;
    count = poly.count;
    raw = poly.raw;
  } else {
    // Non-monotonic x (parametric, Nyquist, eye, nested sweeps): draw every point.
    count = s.x.length;
    if (scratch.length < count * 2) scratch = new Float64Array(count * 2);
    pts = scratch;
    for (let i = 0; i < count; i++) {
      const xv = s.x[i];
      pts[2 * i] = Number.isFinite(xv) && (!xs.log || xv > 0) ? toPxX(xv) : NaN;
      pts[2 * i + 1] = s.y[i];
    }
  }
  ctx.strokeStyle = color;
  // Round joins look best on smooth curves; dense decimated envelopes
  // rasterize much faster with bevel joins and butt caps.
  ctx.lineJoin = raw ? "round" : "bevel";
  ctx.lineCap = raw ? "round" : "butt";
  ctx.lineWidth = width;
  ctx.setLineDash(line.dashed ? DASH.map((d) => d * dpr) : []);
  ctx.beginPath();
  let pen = false;
  for (let i = 0; i < count; i++) {
    const yv = pts[2 * i + 1];
    if (!Number.isFinite(yv) || !Number.isFinite(pts[2 * i]) || (ys.log && !(yv > 0))) {
      pen = false;
      continue;
    }
    const px = pts[2 * i];
    const py = toPxY(yv);
    if (pen) ctx.lineTo(px, py);
    else ctx.moveTo(px, py);
    pen = true;
  }
  ctx.stroke();
  ctx.setLineDash([]);
  if (markPoints && raw && count < 20000) {
    ctx.fillStyle = color;
    const r = 2.1 * dpr;
    ctx.beginPath();
    for (let i = 0; i < count; i++) {
      const yv = pts[2 * i + 1];
      if (!Number.isFinite(yv) || !Number.isFinite(pts[2 * i])) continue;
      const px = pts[2 * i];
      const py = toPxY(yv);
      ctx.moveTo(px + r, py);
      ctx.arc(px, py, r, 0, Math.PI * 2);
    }
    ctx.fill();
  }
}

function drawCursor(ctx: CanvasRenderingContext2D, g: Geom, sc: Scales, c: CursorDraw, font: string, C: PlotColors, width: number): void {
  const color = C.cursor[c.index];
  const bg = C.bg;
  const xpx = (p: { x?: number }) => (p.x !== undefined ? sc.x.toPx(p.x) : c.x !== null ? sc.x.toPx(c.x) : NaN);
  ctx.lineWidth = width;
  let tagX = c.x !== null ? sc.x.toPx(c.x) : NaN;
  if (c.x !== null) {
    const px = sc.x.toPx(c.x);
    if (px < g.l - 0.5 || px > g.r + 0.5) return;
    const cx = (Math.round(px * g.dpr) + 0.5) / g.dpr;
    ctx.strokeStyle = color;
    ctx.setLineDash([5, 4]);
    ctx.beginPath();
    ctx.moveTo(cx, g.t);
    ctx.lineTo(cx, g.b);
    ctx.stroke();
  }
  // Horizontal crosshair at each y (and a vertical one per point for parametric plots).
  ctx.strokeStyle = color;
  ctx.setLineDash([2, 4]);
  ctx.globalAlpha = 0.7;
  ctx.beginPath();
  for (const p of c.points) {
    const ys = sc.y[p.axis];
    if (!ys || !Number.isFinite(p.y)) continue;
    const py = ys.toPx(p.y);
    if (py < g.t || py > g.b) continue;
    const yy = (Math.round(py * g.dpr) + 0.5) / g.dpr;
    ctx.moveTo(g.l, yy);
    ctx.lineTo(g.r, yy);
    if (c.x === null) {
      const px = xpx(p);
      if (px >= g.l && px <= g.r) {
        ctx.moveTo(px, g.t);
        ctx.lineTo(px, g.b);
        tagX = px;
      }
    }
  }
  ctx.stroke();
  ctx.globalAlpha = 1;
  ctx.setLineDash([]);
  // Markers.
  for (const p of c.points) {
    const ys = sc.y[p.axis];
    if (!ys || !Number.isFinite(p.y)) continue;
    const py = ys.toPx(p.y);
    const px = xpx(p);
    if (py < g.t - 4 || py > g.b + 4 || !Number.isFinite(px)) continue;
    ctx.beginPath();
    ctx.arc(px, py, 4, 0, Math.PI * 2);
    ctx.fillStyle = bg;
    ctx.fill();
    ctx.lineWidth = 1.75;
    ctx.strokeStyle = color;
    ctx.stroke();
  }
  if (!Number.isFinite(tagX)) return;
  // Numbered tag at the top.
  const label = String(c.index + 1);
  ctx.font = `600 10px ${font}`;
  const w = 14;
  const h = 14;
  const tx = Math.min(Math.max(tagX - w / 2, g.l), g.r - w);
  ctx.fillStyle = color;
  roundRect(ctx, tx, g.t, w, h, 3);
  ctx.fill();
  ctx.fillStyle = bg;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText(label, tx + w / 2, g.t + h / 2 + 0.5);
}

function roundRect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number): void {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
}

// ---------------------------------------------------------------- annotations

/** Pixel position of an annotation point (y on the left axis). */
export function annPx(sc: Scales, x: number, y: number): [number, number] {
  const ys = sc.y[0];
  return [sc.x.toPx(x), ys ? ys.toPx(y) : NaN];
}

function drawAnnotations(ctx: CanvasRenderingContext2D, g: Geom, sc: Scales, list: Annotation[], selected: string | null, C: PlotColors, font: string): void {
  ctx.save();
  ctx.beginPath();
  ctx.rect(g.l, g.t, g.r - g.l, g.b - g.t);
  ctx.clip();
  for (const a of list) {
    const color = a.color || C.fg;
    const [x1, y1] = annPx(sc, a.x1, a.y1);
    const [x2, y2] = annPx(sc, a.x2, a.y2);
    if (!Number.isFinite(x1) || !Number.isFinite(y1)) continue;
    ctx.strokeStyle = color;
    ctx.fillStyle = color;
    ctx.lineWidth = 1.4;
    ctx.setLineDash(DASHES[a.style ?? "solid"]);
    switch (a.kind) {
      case "text": {
        ctx.setLineDash([]);
        ctx.font = `${a.size ?? 12}px ${font}`;
        ctx.textAlign = "left";
        ctx.textBaseline = "alphabetic";
        const lines = (a.text ?? "").split("\n");
        lines.forEach((t, i) => ctx.fillText(t, x1, y1 + i * ((a.size ?? 12) + 3)));
        break;
      }
      case "line":
      case "arrow":
        ctx.beginPath();
        ctx.moveTo(x1, y1);
        ctx.lineTo(x2, y2);
        ctx.stroke();
        if (a.kind === "arrow") {
          ctx.setLineDash([]);
          const ang = Math.atan2(y2 - y1, x2 - x1);
          const L = 10;
          ctx.beginPath();
          ctx.moveTo(x2, y2);
          ctx.lineTo(x2 - L * Math.cos(ang - 0.4), y2 - L * Math.sin(ang - 0.4));
          ctx.lineTo(x2 - L * Math.cos(ang + 0.4), y2 - L * Math.sin(ang + 0.4));
          ctx.closePath();
          ctx.fill();
        }
        break;
      case "box":
        ctx.strokeRect(Math.min(x1, x2), Math.min(y1, y2), Math.abs(x2 - x1), Math.abs(y2 - y1));
        break;
      case "ellipse":
        ctx.beginPath();
        ctx.ellipse((x1 + x2) / 2, (y1 + y2) / 2, Math.abs(x2 - x1) / 2, Math.abs(y2 - y1) / 2, 0, 0, Math.PI * 2);
        ctx.stroke();
        break;
    }
    ctx.setLineDash([]);
    if (a.id === selected) {
      ctx.fillStyle = C.accent;
      const pts = a.kind === "text" ? [[x1, y1]] : [
          [x1, y1],
          [x2, y2],
        ];
      for (const [hx, hy] of pts) ctx.fillRect(hx - 3, hy - 3, 6, 6);
    }
  }
  ctx.restore();
}

/** Annotation under a pixel position (within `tol` px), topmost first. */
export function hitAnnotation(ctx: CanvasRenderingContext2D | null, sc: Scales, list: Annotation[], mx: number, my: number, tol = 5): { id: string; handle: 0 | 1 | null } | null {
  for (let i = list.length - 1; i >= 0; i--) {
    const a = list[i];
    const [x1, y1] = annPx(sc, a.x1, a.y1);
    const [x2, y2] = annPx(sc, a.x2, a.y2);
    if (Math.hypot(mx - x1, my - y1) <= tol + 1) return { id: a.id, handle: 0 };
    if (a.kind !== "text" && Math.hypot(mx - x2, my - y2) <= tol + 1) return { id: a.id, handle: 1 };
    switch (a.kind) {
      case "text": {
        const size = a.size ?? 12;
        const lines = (a.text ?? "").split("\n");
        const w = ctx ? Math.max(...lines.map((t) => ctx.measureText(t).width)) : Math.max(...lines.map((t) => t.length)) * size * 0.55;
        if (mx >= x1 - tol && mx <= x1 + w + tol && my >= y1 - size - tol && my <= y1 + (lines.length - 1) * (size + 3) + tol) return { id: a.id, handle: null };
        break;
      }
      case "line":
      case "arrow":
        if (segDist(mx, my, x1, y1, x2, y2) <= tol) return { id: a.id, handle: null };
        break;
      case "box": {
        const [l, r] = [Math.min(x1, x2), Math.max(x1, x2)];
        const [t, b] = [Math.min(y1, y2), Math.max(y1, y2)];
        const onEdge = (Math.abs(mx - l) <= tol || Math.abs(mx - r) <= tol) && my >= t - tol && my <= b + tol;
        const onTB = (Math.abs(my - t) <= tol || Math.abs(my - b) <= tol) && mx >= l - tol && mx <= r + tol;
        if (onEdge || onTB) return { id: a.id, handle: null };
        break;
      }
      case "ellipse": {
        const cx = (x1 + x2) / 2;
        const cy = (y1 + y2) / 2;
        const rx = Math.abs(x2 - x1) / 2 || 1;
        const ry = Math.abs(y2 - y1) / 2 || 1;
        const d = Math.hypot((mx - cx) / rx, (my - cy) / ry);
        if (Math.abs(d - 1) * Math.min(rx, ry) <= tol) return { id: a.id, handle: null };
        break;
      }
    }
  }
  return null;
}

function segDist(px: number, py: number, x1: number, y1: number, x2: number, y2: number): number {
  const dx = x2 - x1;
  const dy = y2 - y1;
  const L = dx * dx + dy * dy;
  const t = L === 0 ? 0 : Math.max(0, Math.min(1, ((px - x1) * dx + (py - y1) * dy) / L));
  return Math.hypot(px - (x1 + t * dx), py - (y1 + t * dy));
}

// ---------------------------------------------------------------- badges & legend

/** Traces entirely above or below the visible y range: which and where. */
export function offScale(m: PaneModel, cache: SeriesCache): { line: PlotLine; dir: "above" | "below" }[] {
  const out: { line: PlotLine; dir: "above" | "below" }[] = [];
  const seen = new Set<string>();
  for (const line of m.lines) {
    const ax = m.axes[line.axis];
    if (!ax || seen.has(line.trace.id + line.quantity)) continue;
    let mn = Infinity;
    let mx = -Infinity;
    for (const r of m.runs) {
      const s = lineSeries(cache, line, r);
      if (s.x.length === 0) continue;
      let a: number;
      let b: number;
      if (s.monotonic && line.xs.kind === "axis") {
        // Visible x only.
        let i0 = 0;
        while (i0 < s.x.length && s.x[i0] < m.x.min) i0++;
        let i1 = s.x.length - 1;
        while (i1 > 0 && s.x[i1] > m.x.max) i1--;
        if (i1 < i0) continue;
        const rr = s.pyramid().range(i0, i1 + 1);
        a = rr[0];
        b = rr[1];
      } else {
        a = s.ymin;
        b = s.ymax;
      }
      mn = Math.min(mn, a);
      mx = Math.max(mx, b);
    }
    if (!Number.isFinite(mn)) continue;
    seen.add(line.trace.id + line.quantity);
    if (mn > ax.range.max) out.push({ line, dir: "above" });
    else if (mx < ax.range.min) out.push({ line, dir: "below" });
  }
  return out;
}

function drawBadges(ctx: CanvasRenderingContext2D, g: Geom, _sc: Scales, m: PaneModel, cache: SeriesCache, C: PlotColors, font: string): void {
  const off = offScale(m, cache);
  if (!off.length) return;
  ctx.font = `600 10px ${font}`;
  ctx.textBaseline = "middle";
  ctx.textAlign = "left";
  let xa = g.l + 6;
  let xb = g.l + 6;
  for (const { line, dir } of off) {
    const text = `${dir === "above" ? "▲" : "▼"} ${line.trace.name}`;
    const w = ctx.measureText(text).width + 10;
    const y = dir === "above" ? g.t + 11 : g.b - 11;
    const x = dir === "above" ? xa : xb;
    ctx.fillStyle = withAlpha(C.bg, 0.85);
    roundRect(ctx, x, y - 8, w, 16, 8);
    ctx.fill();
    ctx.strokeStyle = C.trace(line.trace.color, line.trace.rgb);
    ctx.lineWidth = 1;
    ctx.stroke();
    ctx.fillStyle = C.trace(line.trace.color, line.trace.rgb);
    ctx.fillText(text, x + 5, y + 0.5);
    if (dir === "above") xa += w + 6;
    else xb += w + 6;
  }
}

function drawStepLegend(ctx: CanvasRenderingContext2D, g: Geom, m: PaneModel, C: PlotColors, distinct: boolean, labels: string[], font: string): void {
  const line = m.lines[0];
  const n = m.runs.length;
  const shown = m.runs.slice(0, 24);
  ctx.font = `11px ${font}`;
  const lw = Math.max(...shown.map((r) => ctx.measureText(labels[r] ?? runLabel([], r)).width));
  const w = lw + 34;
  const rowH = 15;
  const h = shown.length * rowH + 10 + (n > shown.length ? rowH : 0);
  const x = g.r - w - 8;
  const y = g.t + 8;
  ctx.fillStyle = withAlpha(C.bg, 0.9);
  roundRect(ctx, x, y, w, h, 4);
  ctx.fill();
  ctx.strokeStyle = C.axis;
  ctx.lineWidth = 1;
  ctx.stroke();
  ctx.textAlign = "left";
  ctx.textBaseline = "middle";
  shown.forEach((r, k) => {
    const cy = y + 5 + rowH * k + rowH / 2;
    ctx.strokeStyle = stepColor(C, line, k, n, distinct);
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(x + 7, cy);
    ctx.lineTo(x + 23, cy);
    ctx.stroke();
    ctx.fillStyle = C.fg;
    ctx.fillText(labels[r] ?? `Run ${r + 1}`, x + 28, cy + 0.5);
  });
  if (n > shown.length) {
    ctx.fillStyle = C.text;
    ctx.fillText(`… ${n - shown.length} more`, x + 28, y + 5 + rowH * shown.length + rowH / 2);
  }
}

// ---------------------------------------------------------------- hit testing

export interface TraceHit {
  traceId: string;
  run: number;
  dist: number;
}

/** Nearest trace to the mouse (CSS px) within `tol` px. */
export function hitTrace(m: PaneModel, cache: SeriesCache, sc: Scales, mx: number, my: number, tol = 6): TraceHit | null {
  const xv = sc.x.fromPx(mx);
  let best: TraceHit | null = null;
  for (const line of m.lines) {
    const ys = sc.y[line.axis];
    if (!ys) continue;
    for (const run of m.runs) {
      const s = lineSeries(cache, line, run);
      if (s.x.length === 0) continue;
      let d = Infinity;
      if (s.monotonic) {
        if (xv < s.x[0] || xv > s.x[s.x.length - 1]) continue;
        // Check a few pixels around the mouse so steep edges are hittable.
        for (const dx of [-3, 0, 3]) {
          const v = interpAt(s.x, s.y, sc.x.fromPx(mx + dx), m.xLog);
          if (Number.isFinite(v)) d = Math.min(d, Math.hypot(dx, ys.toPx(v) - my));
        }
      } else {
        // Parametric: nearest segment in pixels (strided on huge series).
        const step = Math.max(1, Math.floor(s.x.length / 20000));
        let px0 = NaN;
        let py0 = NaN;
        for (let i = 0; i < s.x.length; i += step) {
          const px = sc.x.toPx(s.x[i]);
          const py = ys.toPx(s.y[i]);
          if (Number.isFinite(px) && Number.isFinite(py)) {
            if (Number.isFinite(px0)) d = Math.min(d, segDist(mx, my, px0, py0, px, py));
            else d = Math.min(d, Math.hypot(mx - px, my - py));
          }
          px0 = px;
          py0 = py;
        }
      }
      if (d <= tol && (!best || d < best.dist)) best = { traceId: line.trace.id, run, dist: d };
    }
  }
  return best;
}
