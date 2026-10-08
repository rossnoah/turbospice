/**
 * Placement of the floating cursor readout and integrate card (REVIEW-1
 * R1-05): they must not cover the data. A dragged position is remembered in
 * the waveform preferences; until the user drags one, it goes to the corner
 * of the plot where the traces leave the most room.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import type { WaveformController } from "./controller";
import { lineSeries } from "./plotmodel";
import { updateWavePrefs, wavePrefs, type FloatPos } from "./prefs";
import { paneGeom, scalesFor, type Geom } from "./render";
import { plotColors } from "./prefs";
import type { PaneModel } from "./plotmodel";
import type { SeriesCache } from "./data";

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

/**
 * Fraction (0..1) of sampled trace points of `m` that fall inside `r`
 * (CSS px of a pane canvas with geometry `g`). Samples every trace and run
 * at ~2 px steps across the rectangle's width.
 */
export function traceCoverage(m: PaneModel, cache: SeriesCache, g: Geom, r: Rect): number {
  const sc = scalesFor(g, m);
  const x0 = Math.max(g.l, r.x);
  const x1 = Math.min(g.r, r.x + r.w);
  if (x1 <= x0) return 0;
  let hits = 0;
  let total = 0;
  const steps = Math.max(4, Math.min(200, Math.round((x1 - x0) / 2)));
  for (const line of m.lines) {
    const ys = sc.y[line.axis];
    if (!ys) continue;
    for (const run of m.runs) {
      const s = lineSeries(cache, line, run);
      if (s.x.length === 0) continue;
      if (!s.monotonic) {
        // Parametric curves: test a strided subset of points.
        const stride = Math.max(1, Math.floor(s.x.length / 2000));
        for (let i = 0; i < s.x.length; i += stride) {
          const px = sc.x.toPx(s.x[i]);
          const py = ys.toPx(s.y[i]);
          if (!Number.isFinite(px) || !Number.isFinite(py)) continue;
          total++;
          if (px >= r.x && px <= r.x + r.w && py >= r.y && py <= r.y + r.h) hits++;
        }
        continue;
      }
      let j = 0;
      for (let k = 0; k <= steps; k++) {
        const xv = sc.x.fromPx(x0 + ((x1 - x0) * k) / steps);
        while (j < s.x.length - 1 && s.x[j + 1] < xv) j++;
        if (xv < s.x[0] || xv > s.x[s.x.length - 1]) continue;
        const py = ys.toPx(s.y[j]);
        if (!Number.isFinite(py)) continue;
        total++;
        if (py >= r.y && py <= r.y + r.h) hits++;
      }
    }
  }
  return total ? hits / total : 0;
}

/**
 * The spot of the first pane (a corner, else along the top or bottom edge)
 * where a card of size `w × h` covers the least data, as a position from the view's top-right.
 */
export function quietCorner(doc: WaveformController, view: HTMLElement, w: number, h: number): FloatPos {
  const paneEl = view.querySelector<HTMLElement>(".wv-pane");
  const canvas = paneEl?.querySelector<HTMLCanvasElement>("canvas");
  const pane = doc.state.panes.find((p) => p.id === paneEl?.dataset.paneId) ?? doc.state.panes[0];
  if (!canvas || !pane) return { right: 14, top: 40 };
  const vr = view.getBoundingClientRect();
  const cr = canvas.getBoundingClientRect();
  const m = doc.paneModel(pane);
  const g = paneGeom(cr.width, cr.height, 1, m.axes[1] !== null, true, plotColors().style);
  const pad = 8;
  const corners: Rect[] = [
    { x: g.r - w - pad, y: g.t + pad, w, h },
    { x: g.l + pad, y: g.t + pad, w, h },
    { x: g.r - w - pad, y: g.b - h - pad, w, h },
    { x: g.l + pad, y: g.b - h - pad, w, h },
  ];
  // Then positions along the top and bottom edges (corners win ties).
  const free = Math.max(0, g.r - g.l - w - 2 * pad);
  for (let k = 1; k < 6; k++) {
    const x = g.l + pad + (free * k) / 6;
    corners.push({ x, y: g.t + pad, w, h }, { x, y: g.b - h - pad, w, h });
  }
  let best = corners[0];
  let bestCov = Infinity;
  for (const c of corners) {
    const cov = traceCoverage(m, doc.cache, g, c);
    if (cov < bestCov - 1e-9) {
      bestCov = cov;
      best = c;
    }
  }
  // Canvas px → view coordinates (from the right edge).
  const left = cr.left - vr.left + best.x;
  const top = cr.top - vr.top + best.y;
  return { right: Math.max(0, vr.width - left - w), top: Math.max(0, top) };
}

/** Keep a position inside the view (after a resize the card stays reachable). */
export function clampPos(p: FloatPos, viewW: number, viewH: number, w: number, h: number): FloatPos {
  return { right: Math.min(Math.max(0, p.right), Math.max(0, viewW - w)), top: Math.min(Math.max(0, p.top), Math.max(0, viewH - Math.min(h, 40))) };
}

/**
 * Drag handling for a floating card: returns the current position and the
 * pointer handlers for its header. The position persists in `key`.
 */
export function useFloating(doc: WaveformController, key: "readoutPos" | "integratePos", enabled: boolean) {
  const ref = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<FloatPos | null>(() => wavePrefs.get()[key]);
  const drag = useRef<{ sx: number; sy: number; p: FloatPos; last: FloatPos | null } | null>(null);

  // First show with no remembered position: the quietest corner.
  useEffect(() => {
    if (!enabled || pos || !ref.current) return;
    const el = ref.current;
    const view = el.closest<HTMLElement>(".wv-root");
    if (!view) return;
    setPos(quietCorner(doc, view, el.offsetWidth || 230, el.offsetHeight || 150));
  }, [doc, enabled, pos]);

  const onPointerDown = useCallback(
    (e: React.PointerEvent) => {
      if (!enabled || (e.target as HTMLElement).closest("button") || e.button !== 0) return;
      (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
      drag.current = { sx: e.clientX, sy: e.clientY, p: pos ?? { right: 14, top: 40 }, last: null };
    },
    [enabled, pos],
  );
  const onPointerMove = useCallback((e: React.PointerEvent) => {
    const d = drag.current;
    if (!d) return;
    const el = ref.current;
    const view = el?.closest<HTMLElement>(".wv-root");
    const next = { right: d.p.right - (e.clientX - d.sx), top: d.p.top + (e.clientY - d.sy) };
    const p = view && el ? clampPos(next, view.clientWidth, view.clientHeight, el.offsetWidth, el.offsetHeight) : next;
    d.last = p;
    setPos(p);
  }, []);
  const onPointerUp = useCallback(() => {
    const d = drag.current;
    drag.current = null;
    if (d?.last) updateWavePrefs({ [key]: d.last });
  }, [key]);

  return { ref, pos, handlers: { onPointerDown, onPointerMove, onPointerUp, onPointerCancel: onPointerUp } };
}
