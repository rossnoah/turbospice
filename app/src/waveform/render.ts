/**
 * Canvas2D renderer for one plot pane: grid, axes with tick labels, traces
 * (min/max decimated), cursors and the zoom box. Drawing happens at device
 * pixel resolution for crisp lines.
 */
import { cssVar, traceColor } from "../styles/theme";
import { Scale, formatEngLabel, formatLinearTicks, linearTicks, logTicks, type Ticks } from "./axes";
import { interpAt, type SeriesCache } from "./data";
import { decimate } from "./decimate";
import type { PaneModel, PlotLine } from "./plotmodel";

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

export const LEFT_MARGIN = 64;
export const RIGHT_MARGIN_AXIS = 62;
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
      m.axes[0] ? new Scale(m.axes[0].range.min, m.axes[0].range.max, false, g.b, g.t) : null,
      m.axes[1] ? new Scale(m.axes[1].range.min, m.axes[1].range.max, false, g.b, g.t) : null,
    ],
  };
}

export interface CursorDraw {
  index: 0 | 1;
  x: number;
  /** y values (per line of the cursor's trace) with their axis. */
  points: { y: number; axis: 0 | 1 }[];
}

export interface DrawOptions {
  grid: boolean;
  markPoints: boolean;
  xLabels: boolean;
  cursors: CursorDraw[];
  box: { x0: number; y0: number; x1: number; y1: number } | null;
  /** Highlight this trace id (active trace). */
  activeTrace: string | null;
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

// ---------------------------------------------------------------- ticks

export function xTicks(m: PaneModel, g: Geom): Ticks {
  const w = g.r - g.l;
  return m.xLog ? logTicks(m.x.min, m.x.max, Math.max(2, Math.floor(w / 64))) : linearTicks(m.x.min, m.x.max, Math.max(2, Math.floor(w / 96)));
}

export function yTicks(min: number, max: number, g: Geom): Ticks {
  return linearTicks(min, max, Math.max(2, Math.min(10, Math.floor((g.b - g.t) / 38))));
}

function tickLabels(t: Ticks, unit: string, log: boolean): string[] {
  if (log) return t.major.map((v) => formatEngLabel(v, unit, 3));
  return formatLinearTicks(t.major, t.step, unit);
}

// ---------------------------------------------------------------- drawing

let scratch: Float64Array<ArrayBufferLike> = new Float64Array(0);

export function drawPane(ctx: CanvasRenderingContext2D, g: Geom, m: PaneModel, cache: SeriesCache, o: DrawOptions): void {
  const dpr = g.dpr;
  const bg = cssVar("--wave-bg");
  const gridC = cssVar("--wave-grid");
  const axisC = cssVar("--wave-axis");
  const textC = cssVar("--wave-text");
  const fg = cssVar("--fg-0");
  const font = cssVar("--font-ui");
  const sc = scalesFor(g, m);

  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, g.w, g.h);

  const xt = xTicks(m, g);
  const yt0 = m.axes[0] ? yTicks(m.axes[0].range.min, m.axes[0].range.max, g) : null;
  const yt1 = m.axes[1] ? yTicks(m.axes[1].range.min, m.axes[1].range.max, g) : null;

  // Grid (snapped to device pixels for crisp 1px lines).
  const crisp = (v: number) => (Math.round(v * dpr) + 0.5) / dpr;
  if (o.grid) {
    ctx.lineWidth = 1 / dpr;
    ctx.strokeStyle = gridC;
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
    if (xt.minor.length) {
      ctx.strokeStyle = withAlpha(gridC, 0.55);
      ctx.setLineDash([2, 3]);
      ctx.beginPath();
      for (const v of xt.minor) {
        const p = crisp(sc.x.toPx(v));
        ctx.moveTo(p, g.t);
        ctx.lineTo(p, g.b);
      }
      ctx.stroke();
      ctx.setLineDash([]);
    }
  }

  // Frame.
  ctx.lineWidth = 1 / dpr;
  ctx.strokeStyle = axisC;
  ctx.strokeRect(crisp(g.l), crisp(g.t), Math.round((g.r - g.l) * dpr) / dpr, Math.round((g.b - g.t) * dpr) / dpr);

  // Tick marks + labels.
  ctx.font = `11px ${font}`;
  ctx.fillStyle = textC;
  ctx.strokeStyle = axisC;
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
  if (yt0 && sc.y[0])
    for (const v of yt0.major) {
      const p = crisp(sc.y[0].toPx(v));
      ctx.moveTo(g.l - 4, p);
      ctx.lineTo(g.l, p);
    }
  if (yt1 && sc.y[1])
    for (const v of yt1.major) {
      const p = crisp(sc.y[1].toPx(v));
      ctx.moveTo(g.r, p);
      ctx.lineTo(g.r + 4, p);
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
      if (cx - w / 2 < 2) cx = 2 + w / 2;
      if (cx + w / 2 > g.w - 2) cx = g.w - 2 - w / 2;
      if (cx - w / 2 < lastRight + 8) return;
      ctx.fillText(labels[i], cx, g.b + 7);
      lastRight = cx + w / 2;
    });
  }
  ctx.textBaseline = "middle";
  if (yt0 && sc.y[0] && m.axes[0]) {
    ctx.textAlign = "right";
    drawYLabels(ctx, yt0, sc.y[0], m.axes[0].unit, g.l - 7, g);
  }
  if (yt1 && sc.y[1] && m.axes[1]) {
    ctx.textAlign = "left";
    drawYLabels(ctx, yt1, sc.y[1], m.axes[1].unit, g.r + 7, g);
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
  // Inactive traces first, then the active trace on top.
  const ordered = [...m.lines].sort((a, b) => Number(a.trace.id === o.activeTrace) - Number(b.trace.id === o.activeTrace));
  for (const line of ordered) {
    const ys = sc.y[line.axis];
    if (!ys) continue;
    const base = traceColor(line.trace.color);
    m.runs.forEach((run, k) => {
      const color = runColor(base, k, n, fg);
      drawSeries(ctx, cache, line, run, sc.x, ys, g, color, o.markPoints, line.trace.id === o.activeTrace);
    });
  }
  ctx.restore();

  // Cursors.
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  for (const c of o.cursors) drawCursor(ctx, g, sc, c, font);

  // Zoom box.
  if (o.box) {
    const accent = cssVar("--accent");
    const x0 = Math.min(o.box.x0, o.box.x1);
    const y0 = Math.min(o.box.y0, o.box.y1);
    const w = Math.abs(o.box.x1 - o.box.x0);
    const h = Math.abs(o.box.y1 - o.box.y0);
    ctx.fillStyle = withAlpha(accent, 0.1);
    ctx.fillRect(x0, y0, w, h);
    ctx.strokeStyle = accent;
    ctx.lineWidth = 1;
    ctx.setLineDash([4, 3]);
    ctx.strokeRect(Math.round(x0) + 0.5, Math.round(y0) + 0.5, Math.round(w), Math.round(h));
    ctx.setLineDash([]);
  }
}

function drawYLabels(ctx: CanvasRenderingContext2D, t: Ticks, s: Scale, unit: string, x: number, g: Geom): void {
  const labels = formatLinearTicks(t.major, t.step, unit);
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
  active: boolean,
): void {
  const dpr = g.dpr;
  const s = cache.get(run, line.varIdx, line.quantity);
  if (s.x.length === 0) return;
  const toPxX = (v: number) => xs.toPx(v) * dpr;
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
    // Non-monotonic x (e.g. nested sweeps): draw every point.
    count = s.x.length;
    if (scratch.length < count * 2) scratch = new Float64Array(count * 2);
    pts = scratch;
    for (let i = 0; i < count; i++) {
      pts[2 * i] = toPxX(s.x[i]);
      pts[2 * i + 1] = s.y[i];
    }
  }
  ctx.strokeStyle = color;
  // Round joins look best on smooth curves; dense decimated envelopes
  // rasterize much faster with bevel joins and butt caps.
  ctx.lineJoin = raw ? "round" : "bevel";
  ctx.lineCap = raw ? "round" : "butt";
  ctx.lineWidth = (active ? 1.6 : 1.25) * dpr;
  ctx.setLineDash(line.dashed ? DASH.map((d) => d * dpr) : []);
  ctx.beginPath();
  let pen = false;
  for (let i = 0; i < count; i++) {
    const yv = pts[2 * i + 1];
    if (!Number.isFinite(yv) || !Number.isFinite(pts[2 * i])) {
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
      if (!Number.isFinite(yv)) continue;
      const px = pts[2 * i];
      const py = toPxY(yv);
      ctx.moveTo(px + r, py);
      ctx.arc(px, py, r, 0, Math.PI * 2);
    }
    ctx.fill();
  }
}

function drawCursor(ctx: CanvasRenderingContext2D, g: Geom, sc: Scales, c: CursorDraw, font: string): void {
  const color = cssVar(c.index === 0 ? "--wave-cursor-1" : "--wave-cursor-2");
  const bg = cssVar("--wave-bg");
  const px = sc.x.toPx(c.x);
  if (px < g.l - 0.5 || px > g.r + 0.5) return;
  const cx = (Math.round(px * g.dpr) + 0.5) / g.dpr;
  ctx.strokeStyle = color;
  ctx.lineWidth = 1;
  ctx.setLineDash([5, 4]);
  ctx.beginPath();
  ctx.moveTo(cx, g.t);
  ctx.lineTo(cx, g.b);
  ctx.stroke();
  // Horizontal crosshair at each y.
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
  }
  ctx.stroke();
  ctx.globalAlpha = 1;
  ctx.setLineDash([]);
  // Markers.
  for (const p of c.points) {
    const ys = sc.y[p.axis];
    if (!ys || !Number.isFinite(p.y)) continue;
    const py = ys.toPx(p.y);
    if (py < g.t - 4 || py > g.b + 4) continue;
    ctx.beginPath();
    ctx.arc(px, py, 4, 0, Math.PI * 2);
    ctx.fillStyle = bg;
    ctx.fill();
    ctx.lineWidth = 1.75;
    ctx.strokeStyle = color;
    ctx.stroke();
  }
  // Numbered tag at the top.
  const label = String(c.index + 1);
  ctx.font = `600 10px ${font}`;
  const w = 14;
  const h = 14;
  const tx = Math.min(Math.max(px - w / 2, g.l), g.r - w);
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

// ---------------------------------------------------------------- hit testing

export interface TraceHit {
  traceId: string;
  run: number;
  dist: number;
}

/** Nearest trace to the mouse (CSS px) within `tol` px, by interpolating each run at the mouse x. */
export function hitTrace(m: PaneModel, cache: SeriesCache, sc: Scales, mx: number, my: number, tol = 6): TraceHit | null {
  const xv = sc.x.fromPx(mx);
  let best: TraceHit | null = null;
  for (const line of m.lines) {
    const ys = sc.y[line.axis];
    if (!ys) continue;
    for (const run of m.runs) {
      const s = cache.get(run, line.varIdx, line.quantity);
      if (!s.monotonic || s.x.length === 0) continue;
      // Check a few pixels around the mouse so steep edges are hittable.
      let d = Infinity;
      for (const dx of [-3, 0, 3]) {
        const v = interpAt(s.x, s.y, sc.x.fromPx(mx + dx), m.xLog);
        if (Number.isFinite(v)) d = Math.min(d, Math.hypot(dx, ys.toPx(v) - my));
      }
      if (xv < s.x[0] || xv > s.x[s.x.length - 1]) continue;
      if (d <= tol && (!best || d < best.dist)) best = { traceId: line.trace.id, run, dist: d };
    }
  }
  return best;
}
