/**
 * Logic panes (`PaneModel.logic`): digital signals drawn as logic traces in
 * lanes, as in a logic analyser. A bit is a line at its low or high level
 * with vertical edges; X is a hatched band, Z a line at mid level. A bus is a
 * row of value boxes with crossed transitions, its value written in the
 * trace's radix. Changes packed closer than a pixel are drawn as a filled
 * "busy" band, so millions of edges cost one pass over the visible pixels.
 */
import type { WaveDigital } from "../model/wave";
import { changeIndex, digitalFor, formatWord, levelOf, type Level, type Radix } from "./logic";
import type { PaneModel } from "./plotmodel";
import type { PlotColors } from "./prefs";
import type { Geom, Scales } from "./render";
import type { SeriesCache } from "./data";

/** Tallest lane (CSS px); lanes stack from the top and shrink to fit. */
export const LANE_MAX = 40;
/**
 * Shortest lane (CSS px): room for a lane name and a bus value. Lanes never
 * shrink below it; the waveform view gives a logic pane enough height
 * (`logicPaneMinHeight`) and lanes past the bottom of a pane squeezed smaller
 * than that are left out rather than drawn over each other.
 */
export const LANE_MIN = 18;

export interface LaneBox {
  top: number;
  bot: number;
}

/**
 * Vertical extent of each of `n` lanes in the plot rectangle [t, b], lane
 * heights between LANE_MIN and LANE_MAX. Lanes that would end below `b` are
 * dropped (the result is shorter than `n`).
 */
export function logicLanes(t: number, b: number, n: number): LaneBox[] {
  if (n <= 0) return [];
  const h = Math.max(LANE_MIN, Math.min(LANE_MAX, (b - t) / n));
  const out: LaneBox[] = [];
  for (let i = 0; i < n; i++) {
    const bot = t + (i + 1) * h;
    if (bot > b + 0.5) break;
    out.push({ top: t + i * h, bot });
  }
  return out;
}

/** Plot-area height (CSS px) that shows `n` lanes at LANE_MIN or more. */
export function logicLanesMinHeight(n: number): number {
  return n * LANE_MIN;
}

/** Lane index under a y position, or -1. */
export function laneAt(t: number, b: number, n: number, y: number): number {
  return logicLanes(t, b, n).findIndex((l) => y >= l.top && y < l.bot);
}

/** A piece of a lane: change `k` held from `p0` to `p1` (px), or a busy band (`k` = -1). */
export interface LogicSeg {
  p0: number;
  p1: number;
  k: number;
}

/**
 * The pieces of `sig` between pixels `pxL` and `pxR` (data up to `tEnd`):
 * one per change wide enough to draw, and busy bands where changes are
 * packed closer than a pixel. Pure (tested).
 */
export function logicSegments(sig: WaveDigital, toPx: (t: number) => number, fromPx: (p: number) => number, pxL: number, pxR: number, tEnd: number): LogicSeg[] {
  const out: LogicSeg[] = [];
  const n = sig.t.length;
  if (n === 0) return out;
  const clampPx = (t: number) => (t === Infinity ? Infinity : toPx(t));
  const pEnd = Math.min(pxR, clampPx(tEnd));
  let p = pxL;
  let k = changeIndex(sig, fromPx(pxL));
  if (k < 0) {
    const pf = toPx(sig.t[0]);
    if (pf >= pEnd) return out;
    p = Math.max(pxL, pf);
    k = 0;
  }
  let guard = 0;
  while (p < pEnd && guard++ < 1e6) {
    const pn = Math.min(pEnd, k + 1 < n ? toPx(sig.t[k + 1]) : Infinity);
    if (pn - p >= 1 || pn >= pEnd) {
      out.push({ p0: p, p1: pn, k });
      p = pn;
      k++;
      if (k >= n) break;
      continue;
    }
    // Changes closer than a pixel: walk pixel columns until a change holds
    // for at least a pixel again.
    const b0 = p;
    let q = Math.floor(p) + 1;
    for (;;) {
      if (q >= pEnd) {
        out.push({ p0: b0, p1: pEnd, k: -1 });
        p = pEnd;
        break;
      }
      k = Math.max(0, changeIndex(sig, fromPx(q)));
      const qn = Math.min(pEnd, k + 1 < n ? toPx(sig.t[k + 1]) : Infinity);
      if (qn - q >= 1) {
        out.push({ p0: b0, p1: q, k: -1 });
        p = q;
        break;
      }
      q += 1;
    }
  }
  return out;
}

const X_COLOR = "#e5484d";

function hatch(ctx: CanvasRenderingContext2D, x0: number, y0: number, x1: number, y1: number, color: string, dpr: number): void {
  if (x1 - x0 < 0.5) return;
  ctx.save();
  ctx.beginPath();
  ctx.rect(x0, y0, x1 - x0, y1 - y0);
  ctx.clip();
  ctx.globalAlpha = 0.18;
  ctx.fillStyle = color;
  ctx.fillRect(x0, y0, x1 - x0, y1 - y0);
  ctx.globalAlpha = 0.75;
  ctx.strokeStyle = color;
  ctx.lineWidth = 1 / dpr;
  ctx.beginPath();
  const h = y1 - y0;
  for (let x = x0 - h; x < x1; x += 5) {
    ctx.moveTo(x, y1);
    ctx.lineTo(x + h, y0);
  }
  ctx.stroke();
  ctx.restore();
}

export interface LogicDrawOptions {
  colors: PlotColors;
  /** Line width (CSS px). */
  width: number;
  activeTrace: string | null;
  /** Run to draw (stepped data: the cursor's run, else the first shown). */
  run: number;
}

/** Draw every lane of a logic pane (CSS px coordinates, transform set by the caller). */
export function drawLogicLanes(ctx: CanvasRenderingContext2D, g: Geom, m: PaneModel, cache: SeriesCache, sc: Scales, o: LogicDrawOptions): void {
  const lanes = m.logic ?? [];
  const boxes = logicLanes(g.t, g.b, lanes.length);
  const C = o.colors;
  const S = C.style;
  const ds = cache.ds;
  const ax = cache.runAxis(o.run).x;
  const tEnd = ax.length ? ax[ax.length - 1] : Infinity;
  const toPx = (t: number) => {
    const p = sc.x.toPx(t);
    return p > 1e7 ? 1e7 : p < -1e7 ? -1e7 : p;
  };
  const fromPx = (p: number) => sc.x.fromPx(p);
  ctx.save();
  // lane separators
  ctx.strokeStyle = C.grid;
  ctx.lineWidth = 1 / g.dpr;
  ctx.setLineDash(S.gridDash);
  ctx.beginPath();
  for (const b of boxes.slice(0, -1)) {
    const y = (Math.round(b.bot * g.dpr) + 0.5) / g.dpr;
    ctx.moveTo(g.l, y);
    ctx.lineTo(g.r, y);
  }
  ctx.stroke();
  ctx.setLineDash([]);
  const font = `${S.tickSize}px ${S.font}`;
  lanes.forEach((lane, i) => {
    const box = boxes[i];
    if (!box) return;
    const color = C.trace(lane.trace.color, lane.trace.rgb);
    const active = lane.trace.id === o.activeTrace;
    const h = box.bot - box.top;
    const pad = Math.max(2, Math.min(7, h * 0.2));
    const yHi = box.top + pad;
    const yLo = box.bot - pad;
    const yMid = (yHi + yLo) / 2;
    if (active && lanes.length > 1) {
      ctx.fillStyle = color;
      ctx.globalAlpha = 0.06;
      ctx.fillRect(g.l, box.top, g.r - g.l, h);
      ctx.globalAlpha = 1;
    }
    const sig = digitalFor(ds, o.run, lane.trace.name);
    if (!sig) return;
    ctx.save();
    ctx.beginPath();
    ctx.rect(g.l, box.top, g.r - g.l, h);
    ctx.clip();
    const segs = logicSegments(sig, toPx, fromPx, g.l, g.r, tEnd);
    const lw = active ? o.width * 1.4 : o.width;
    if (sig.width <= 1) drawBit(ctx, sig, segs, yHi, yLo, yMid, color, lw, g.dpr);
    else drawBus(ctx, sig, segs, yHi, yLo, yMid, color, lw, g.dpr, (lane.trace.radix ?? "hex") as Radix, font, S.tickSize, C.text);
    ctx.restore();
  });
  ctx.restore();
}

function yOf(l: Level, yHi: number, yLo: number, yMid: number): number {
  return l.kind === "1" ? yHi : l.kind === "0" ? yLo : yMid;
}

function drawBit(ctx: CanvasRenderingContext2D, sig: WaveDigital, segs: LogicSeg[], yHi: number, yLo: number, yMid: number, color: string, lw: number, dpr: number): void {
  ctx.lineWidth = lw;
  ctx.lineJoin = "miter";
  ctx.lineCap = "butt";
  let prev: number | null = null;
  ctx.strokeStyle = color;
  ctx.beginPath();
  const xs: { p0: number; p1: number }[] = [];
  const zs: { p0: number; p1: number }[] = [];
  const busy: { p0: number; p1: number }[] = [];
  for (const s of segs) {
    if (s.k < 0) {
      busy.push(s);
      prev = null;
      continue;
    }
    const lv = levelOf(sig, { a: sig.a[s.k], b: sig.b[s.k] });
    if (lv.kind === "X") {
      xs.push(s);
      if (prev !== null) {
        ctx.moveTo(s.p0, yHi);
        ctx.lineTo(s.p0, yLo);
      }
      prev = null;
      continue;
    }
    if (lv.kind === "Z") {
      zs.push(s);
      prev = null;
      continue;
    }
    const y = yOf(lv, yHi, yLo, yMid);
    if (prev !== null && prev !== y) {
      ctx.moveTo(s.p0, prev);
      ctx.lineTo(s.p0, y);
    } else if (prev === null && s.p0 > segs[0].p0) {
      // after X, Z or busy: a full-height edge
      ctx.moveTo(s.p0, yHi);
      ctx.lineTo(s.p0, yLo);
    }
    ctx.moveTo(s.p0, y);
    ctx.lineTo(s.p1, y);
    prev = y;
  }
  ctx.stroke();
  // Z: mid-level, dashed
  if (zs.length) {
    ctx.save();
    ctx.globalAlpha = 0.85;
    ctx.setLineDash([4, 3]);
    ctx.beginPath();
    for (const s of zs) {
      ctx.moveTo(s.p0, yMid);
      ctx.lineTo(s.p1, yMid);
    }
    ctx.stroke();
    ctx.restore();
  }
  for (const s of xs) {
    hatch(ctx, s.p0, yHi, s.p1, yLo, X_COLOR, dpr);
    ctx.strokeStyle = X_COLOR;
    ctx.lineWidth = lw;
    ctx.beginPath();
    ctx.moveTo(s.p0, yHi);
    ctx.lineTo(s.p1, yHi);
    ctx.moveTo(s.p0, yLo);
    ctx.lineTo(s.p1, yLo);
    ctx.stroke();
  }
  drawBusy(ctx, busy, yHi, yLo, color);
}

function drawBusy(ctx: CanvasRenderingContext2D, busy: { p0: number; p1: number }[], yHi: number, yLo: number, color: string): void {
  if (!busy.length) return;
  ctx.save();
  ctx.fillStyle = color;
  ctx.globalAlpha = 0.45;
  for (const s of busy) ctx.fillRect(s.p0, yHi, Math.max(1, s.p1 - s.p0), yLo - yHi);
  ctx.restore();
}

function drawBus(
  ctx: CanvasRenderingContext2D,
  sig: WaveDigital,
  segs: LogicSeg[],
  yHi: number,
  yLo: number,
  yMid: number,
  color: string,
  lw: number,
  dpr: number,
  radix: Radix,
  font: string,
  fontSize: number,
  textColor: string,
): void {
  ctx.lineWidth = lw;
  ctx.lineJoin = "miter";
  ctx.lineCap = "butt";
  const busy: { p0: number; p1: number }[] = [];
  const labels: { x: number; w: number; text: string; x0: boolean }[] = [];
  for (const s of segs) {
    if (s.k < 0) {
      busy.push(s);
      continue;
    }
    const w = { a: sig.a[s.k], b: sig.b[s.k] };
    const lv = levelOf(sig, w);
    const span = s.p1 - s.p0;
    const sl = Math.min(3, span / 2);
    if (lv.kind === "Z") {
      ctx.strokeStyle = color;
      ctx.save();
      ctx.setLineDash([4, 3]);
      ctx.beginPath();
      ctx.moveTo(s.p0, yMid);
      ctx.lineTo(s.p1, yMid);
      ctx.stroke();
      ctx.restore();
      continue;
    }
    const isX = lv.kind === "X";
    ctx.beginPath();
    ctx.moveTo(s.p0, yMid);
    ctx.lineTo(s.p0 + sl, yHi);
    ctx.lineTo(s.p1 - sl, yHi);
    ctx.lineTo(s.p1, yMid);
    ctx.lineTo(s.p1 - sl, yLo);
    ctx.lineTo(s.p0 + sl, yLo);
    ctx.closePath();
    if (isX) {
      ctx.save();
      ctx.clip();
      hatch(ctx, s.p0, yHi, s.p1, yLo, X_COLOR, dpr);
      ctx.restore();
    }
    ctx.strokeStyle = isX ? X_COLOR : color;
    ctx.stroke();
    labels.push({ x: (s.p0 + s.p1) / 2, w: span - 2 * sl - 4, text: formatWord(sig, w, radix), x0: isX });
  }
  drawBusy(ctx, busy, yHi, yLo, color);
  ctx.font = font;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  // Value text only where the box is tall enough to hold it.
  if (yLo - yHi + 4 < fontSize) return;
  for (const l of labels) {
    if (l.w < 6) continue;
    const tw = ctx.measureText(l.text).width;
    if (tw > l.w) continue;
    ctx.fillStyle = l.x0 ? X_COLOR : textColor;
    ctx.fillText(l.text, l.x, yMid + 0.5);
  }
}
