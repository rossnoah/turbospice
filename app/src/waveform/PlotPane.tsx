/**
 * One plot pane: legend strip (HTML) above a canvas. Handles pointer and
 * wheel interaction; keyboard commands come from the shell via commands.ts.
 *
 * Mouse: left-drag = box zoom (horizontal-only drag zooms x only), wheel =
 * zoom x about the mouse (Shift or over a y axis: zoom y), horizontal scroll
 * = pan x, right/middle-drag = pan, drag on an axis = pan that axis,
 * double-click = zoom to fit, click a trace = make it active, drag a cursor
 * line = move the cursor.
 */
import { useCallback, useEffect, useMemo, useRef } from "react";
import { X } from "lucide-react";
import { themeChanged, traceColor } from "../styles/theme";
import { formatEngLabel } from "./axes";
import { openAddTraceDialog } from "./AddTraceDialog";
import type { WaveformController } from "./controller";
import { interpAt, type ComplexMode } from "./data";
import type { PaneModel } from "./plotmodel";
import { drawPane, hitTrace, paneGeom, scalesFor, type CursorDraw, type Geom } from "./render";
import type { PaneState, ViewState } from "./state";

type Drag =
  | { kind: "box"; x0: number; y0: number; moved: boolean }
  | { kind: "pan"; sx: number; sy: number; base: ViewState }
  | { kind: "axis"; axis: "x" | 0 | 1; sx: number; sy: number; base: ViewState }
  | { kind: "cursor"; index: 0 | 1; base: ViewState };

export interface PlotPaneProps {
  doc: WaveformController;
  pane: PaneState;
  /** Draw x tick labels (bottom pane, or every pane when x is not synced). */
  xLabels: boolean;
  /** Reserve the right axis margin (keeps plots aligned across panes). */
  rightAxis: boolean;
  active: boolean;
  activeTrace: string | null;
}

export function PlotPane({ doc, pane, xLabels, rightAxis, active, activeTrace }: PlotPaneProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const size = useRef({ w: 0, h: 0, dpr: 1 });
  const drag = useRef<Drag | null>(null);
  const frame = useRef(0);
  const state = doc.state;
  const ds = doc.ds;
  // Recompute the pane model whenever the state or data changes.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const model = useMemo(() => doc.paneModel(pane), [doc, pane, state, ds]);
  const modelRef = useRef<PaneModel>(model);
  modelRef.current = model;

  const geom = useCallback((): Geom => {
    const s = size.current;
    return paneGeom(s.w, s.h, s.dpr, rightAxis, xLabels);
  }, [rightAxis, xLabels]);

  const cursorDraws = useCallback((): CursorDraw[] => {
    const out: CursorDraw[] = [];
    doc.state.cursors.forEach((c, i) => {
      if (!c || c.paneId !== pane.id) return;
      const cl = doc.cursorLine(c);
      if (!cl) return;
      const points = cl.lines.map((l) => {
        const s = doc.cache.get(c.run, l.varIdx, l.quantity);
        return { y: interpAt(s.x, s.y, c.x, doc.ds.logX), axis: l.axis };
      });
      out.push({ index: i as 0 | 1, x: c.x, points });
    });
    return out;
  }, [doc, pane.id]);

  const draw = useCallback(() => {
    frame.current = 0;
    const canvas = canvasRef.current;
    const s = size.current;
    if (!canvas || s.w <= 0 || s.h <= 0) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const t0 = performance.now();
    const ov = doc.overlay && doc.overlay.paneId === pane.id ? doc.overlay.box : null;
    drawPane(ctx, geom(), modelRef.current, doc.cache, {
      grid: doc.state.grid,
      markPoints: doc.state.markPoints,
      xLabels,
      cursors: cursorDraws(),
      box: ov,
      activeTrace: doc.state.activeTrace,
    });
    doc.lastFrameMs = performance.now() - t0;
  }, [doc, pane.id, geom, xLabels, cursorDraws]);

  const schedule = useCallback(() => {
    if (!frame.current) frame.current = requestAnimationFrame(draw);
  }, [draw]);

  // Redraw on any model/option change.
  useEffect(() => {
    schedule();
  }, [schedule, model, activeTrace, state]);

  useEffect(() => {
    const a = doc.repaint.subscribe(schedule);
    const b = themeChanged.subscribe(schedule);
    return () => {
      a();
      b();
      if (frame.current) cancelAnimationFrame(frame.current);
      frame.current = 0;
    };
  }, [doc, schedule]);

  // Track canvas size at device pixel resolution.
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ro = new ResizeObserver(() => {
      const rect = canvas.getBoundingClientRect();
      const dpr = window.devicePixelRatio || 1;
      size.current = { w: rect.width, h: rect.height, dpr };
      const w = Math.max(1, Math.round(rect.width * dpr));
      const h = Math.max(1, Math.round(rect.height * dpr));
      if (canvas.width !== w || canvas.height !== h) {
        canvas.width = w;
        canvas.height = h;
      }
      draw();
    });
    ro.observe(canvas);
    return () => ro.disconnect();
  }, [draw]);

  // Escape (wave.escape) aborts a drag in progress.
  useEffect(
    () =>
      doc.abort.subscribe(() => {
        const d = drag.current;
        drag.current = null;
        if (d && (d.kind === "pan" || d.kind === "axis" || d.kind === "cursor")) doc.setLive(d.base);
        doc.setOverlay(null);
      }),
    [doc],
  );

  // ---------------------------------------------------------------- helpers

  const local = (e: { clientX: number; clientY: number }) => {
    const rect = canvasRef.current!.getBoundingClientRect();
    return { x: e.clientX - rect.left, y: e.clientY - rect.top };
  };

  type Region = "plot" | "left" | "right" | "bottom" | "none";
  const region = (x: number, y: number, g: Geom): Region => {
    if (x >= g.l && x <= g.r && y >= g.t && y <= g.b) return "plot";
    if (x < g.l && y >= g.t && y <= g.b) return "left";
    if (x > g.r && y >= g.t && y <= g.b && modelRef.current.axes[1]) return "right";
    if (y > g.b && x >= g.l && x <= g.r) return "bottom";
    return "none";
  };

  const cursorAt = (x: number, g: Geom): 0 | 1 | null => {
    const sc = scalesFor(g, modelRef.current);
    let best: 0 | 1 | null = null;
    let bd = 6;
    doc.state.cursors.forEach((c, i) => {
      if (!c || c.paneId !== pane.id) return;
      const d = Math.abs(sc.x.toPx(c.x) - x);
      if (d <= bd) {
        bd = d;
        best = i as 0 | 1;
      }
    });
    return best;
  };

  const hoverStatus = (x: number, y: number, g: Geom) => {
    const m = modelRef.current;
    const sc = scalesFor(g, m);
    if (region(x, y, g) !== "plot" || !sc.y[0]) {
      doc.setHover("");
      return;
    }
    doc.setHover(doc.describePoint(m, sc.x.fromPx(x), sc.y[0].fromPx(y), sc.y[1] ? sc.y[1].fromPx(y) : null));
  };

  const boxStatus = (x0: number, y0: number, x1: number, y1: number, g: Geom) => {
    const m = modelRef.current;
    const sc = scalesFor(g, m);
    const xa = sc.x.fromPx(Math.min(x0, x1));
    const xb = sc.x.fromPx(Math.max(x0, x1));
    const dx = xb - xa;
    const parts = [`Δx = ${formatEngLabel(dx, m.xUnit, 4)}`];
    if (m.xUnit === "s" && dx > 0) parts.push(`1/Δx = ${formatEngLabel(1 / dx, "Hz", 4)}`);
    if (sc.y[0]) parts.push(`Δy = ${formatEngLabel(Math.abs(sc.y[0].fromPx(y0) - sc.y[0].fromPx(y1)), m.axes[0]?.unit ?? "", 4)}`);
    doc.setHover(parts.join("  ·  "));
  };

  // ---------------------------------------------------------------- pointer

  const onPointerDown = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    doc.focus();
    const { x, y } = local(e);
    const g = geom();
    const reg = region(x, y, g);
    doc.setActivePane(pane.id);
    if (e.button === 2 && drag.current?.kind === "box") {
      // Right click while box-dragging cancels the zoom (measurement only).
      drag.current = null;
      doc.setOverlay(null);
      return;
    }
    if (e.button === 1 || e.button === 2) {
      if (reg === "none") return;
      e.preventDefault();
      canvas.setPointerCapture(e.pointerId);
      drag.current = { kind: "pan", sx: x, sy: y, base: doc.state };
      canvas.style.cursor = "grabbing";
      return;
    }
    if (e.button !== 0) return;
    if (doc.mode === "delete") {
      const hit = reg === "plot" ? hitTrace(modelRef.current, doc.cache, scalesFor(g, modelRef.current), x, y) : null;
      if (hit) doc.removeTrace(hit.traceId);
      return;
    }
    if (reg === "plot" && doc.mode !== "zoomArea") {
      const ci = cursorAt(x, g);
      if (ci !== null) {
        canvas.setPointerCapture(e.pointerId);
        drag.current = { kind: "cursor", index: ci, base: doc.state };
        return;
      }
    }
    if (reg === "plot") {
      canvas.setPointerCapture(e.pointerId);
      drag.current = { kind: "box", x0: x, y0: y, moved: false };
      return;
    }
    if (reg === "left" || reg === "right" || reg === "bottom") {
      canvas.setPointerCapture(e.pointerId);
      drag.current = { kind: "axis", axis: reg === "bottom" ? "x" : reg === "left" ? 0 : 1, sx: x, sy: y, base: doc.state };
    }
  };

  const onPointerMove = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const { x, y } = local(e);
    const g = geom();
    const d = drag.current;
    const m = modelRef.current;
    if (!d) {
      const reg = region(x, y, g);
      let cur = "default";
      if (doc.mode === "delete") cur = reg === "plot" ? "not-allowed" : "default";
      else if (reg === "plot") cur = cursorAt(x, g) !== null ? "ew-resize" : "crosshair";
      else if (reg === "left" || reg === "right") cur = "ns-resize";
      else if (reg === "bottom") cur = "ew-resize";
      canvas.style.cursor = cur;
      hoverStatus(x, y, g);
      return;
    }
    const sc = scalesFor(g, m);
    if (d.kind === "box") {
      const cx = Math.min(Math.max(x, g.l), g.r);
      const cy = Math.min(Math.max(y, g.t), g.b);
      if (!d.moved && Math.hypot(x - d.x0, y - d.y0) < 4) return;
      d.moved = true;
      doc.setOverlay({ paneId: pane.id, box: { x0: d.x0, y0: d.y0, x1: cx, y1: cy } });
      boxStatus(d.x0, d.y0, cx, cy, g);
    } else if (d.kind === "pan") {
      const dxT = -((x - d.sx) / (g.r - g.l)) * (sc.x.t1 - sc.x.t0);
      let st = doc.panXFrom(d.base, pane.id, dxT);
      for (const a of [0, 1] as const) {
        const ys = sc.y[a];
        if (ys) st = doc.panYFrom(st, pane.id, a, ((y - d.sy) / (g.b - g.t)) * (ys.max - ys.min));
      }
      doc.setLive(st);
    } else if (d.kind === "axis") {
      if (d.axis === "x") doc.setLive(doc.panXFrom(d.base, pane.id, -((x - d.sx) / (g.r - g.l)) * (sc.x.t1 - sc.x.t0)));
      else {
        const ys = sc.y[d.axis];
        if (ys) doc.setLive(doc.panYFrom(d.base, pane.id, d.axis, ((y - d.sy) / (g.b - g.t)) * (ys.max - ys.min)));
      }
    } else if (d.kind === "cursor") {
      doc.setLive(doc.moveCursorState(doc.state, d.index, sc.x.fromPx(Math.min(Math.max(x, g.l), g.r))));
    }
  };

  const onPointerUp = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    const d = drag.current;
    drag.current = null;
    if (!canvas || !d) return;
    if (canvas.hasPointerCapture(e.pointerId)) canvas.releasePointerCapture(e.pointerId);
    const { x, y } = local(e);
    const g = geom();
    const m = modelRef.current;
    const sc = scalesFor(g, m);
    if (d.kind === "box") {
      doc.setOverlay(null);
      if (!d.moved) {
        // Plain click: select the trace under the mouse.
        const hit = hitTrace(m, doc.cache, sc, x, y);
        if (hit) doc.setActiveTrace(hit.traceId);
        hoverStatus(x, y, g);
        return;
      }
      const x1 = Math.min(Math.max(x, g.l), g.r);
      const y1 = Math.min(Math.max(y, g.t), g.b);
      const w = Math.abs(x1 - d.x0);
      const h = Math.abs(y1 - d.y0);
      if (w < 3 && h < 3) return;
      const xr = w >= 3 ? { min: sc.x.fromPx(Math.min(d.x0, x1)), max: sc.x.fromPx(Math.max(d.x0, x1)) } : m.x;
      // A nearly flat box zooms x only.
      const yOf = (a: 0 | 1) => {
        const ys = sc.y[a];
        if (!ys || h < 6) return null;
        return { min: ys.fromPx(Math.max(d.y0, y1)), max: ys.fromPx(Math.min(d.y0, y1)) };
      };
      doc.zoomBox(pane.id, xr, yOf(0), yOf(1));
      if (doc.mode === "zoomArea") doc.setMode("normal");
      hoverStatus(x, y, g);
    } else if (d.kind === "pan" || d.kind === "axis") {
      canvas.style.cursor = "crosshair";
      doc.endLive(d.base, true);
    } else if (d.kind === "cursor") {
      doc.endLive(d.base);
    }
  };

  // Wheel needs a non-passive listener to prevent page scroll.
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      const rect = canvas.getBoundingClientRect();
      const x = e.clientX - rect.left;
      const y = e.clientY - rect.top;
      const s = size.current;
      const g = paneGeom(s.w, s.h, s.dpr, rightAxis, xLabels);
      const m = modelRef.current;
      const sc = scalesFor(g, m);
      const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? 400 : 1;
      const dy = e.deltaY * unit;
      const dx = e.deltaX * unit;
      const reg = region(x, y, g);
      if (reg === "none") return;
      if (e.shiftKey || reg === "left" || reg === "right") {
        const a: 0 | 1 = reg === "right" ? 1 : 0;
        const ys = sc.y[a];
        const delta = dy || dx;
        if (ys) doc.zoomY(pane.id, a, Math.exp(delta * 0.002), ys.fromPx(Math.min(Math.max(y, g.t), g.b)));
        return;
      }
      if (Math.abs(dx) > Math.abs(dy)) {
        const dT = (dx / (g.r - g.l)) * (sc.x.t1 - sc.x.t0);
        doc.commit(doc.panXFrom(doc.state, pane.id, dT), { coalesce: `px${pane.id}`, zoom: true });
        return;
      }
      doc.zoomX(pane.id, Math.exp(dy * 0.002), sc.x.fromPx(Math.min(Math.max(x, g.l), g.r)));
    };
    canvas.addEventListener("wheel", onWheel, { passive: false });
    return () => canvas.removeEventListener("wheel", onWheel);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [doc, pane.id, rightAxis, xLabels]);

  // ---------------------------------------------------------------- legend

  const legendClick = (traceId: string) => {
    if (doc.mode === "delete") doc.removeTrace(traceId);
    else doc.setActiveTrace(traceId);
  };

  return (
    <div className={`wv-pane${active ? " active" : ""}`} onPointerDown={() => doc.setActivePane(pane.id)}>
      <div className="wv-legend">
        {pane.traces.map((t) => {
          const missing = model.missing.includes(t);
          return (
            <span
              key={t.id}
              className={`wv-legend-item${t.id === activeTrace ? " active" : ""}${missing ? " missing" : ""}${doc.mode === "delete" ? " deleting" : ""}`}
              style={{ "--c": traceColor(t.color) } as React.CSSProperties}
              title={missing ? `${t.name} is not in this dataset` : t.id === activeTrace ? `${t.name} (active trace)` : `${t.name}: click to make active`}
            >
              <button className="wv-legend-name" onClick={() => legendClick(t.id)}>
                <span className="wv-swatch" />
                {t.name}
              </button>
              <button className="wv-legend-x" aria-label={`Remove ${t.name}`} title="Remove trace" onClick={() => doc.removeTrace(t.id)}>
                <X size={11} />
              </button>
            </span>
          );
        })}
        <span className="wv-legend-spacer" />
        {doc.ds.complex && pane.traces.length > 0 && <ComplexModeSwitch value={pane.complexMode} onChange={(v) => doc.setComplexMode(pane.id, v)} />}
      </div>
      <div className="wv-canvas-wrap">
        <canvas
          ref={canvasRef}
          className="wv-canvas"
          onPointerDown={onPointerDown}
          onPointerMove={onPointerMove}
          onPointerUp={onPointerUp}
          onPointerCancel={onPointerUp}
          onPointerLeave={() => {
            if (!drag.current) doc.setHover("");
          }}
          onDoubleClick={() => doc.zoomFit()}
          onContextMenu={(e) => e.preventDefault()}
        />
        {pane.traces.length === 0 && (
          <div className="wv-empty">
            <span>No traces in this pane</span>
            <button className="wv-empty-btn" onClick={() => void openAddTraceDialog(doc)}>
              Add traces…
            </button>
          </div>
        )}
      </div>
    </div>
  );
}

const MODES: { id: ComplexMode; label: string; title: string }[] = [
  { id: "bode", label: "dB ∠", title: "Bode: magnitude in dB and phase" },
  { id: "linear", label: "|x| ∠", title: "Linear magnitude and phase" },
  { id: "reim", label: "Re Im", title: "Real and imaginary parts" },
];

function ComplexModeSwitch({ value, onChange }: { value: ComplexMode; onChange: (v: ComplexMode) => void }) {
  return (
    <span className="wv-seg" role="radiogroup" aria-label="Complex display">
      {MODES.map((m) => (
        <button key={m.id} role="radio" aria-checked={value === m.id} className={value === m.id ? "on" : ""} title={m.title} onClick={() => onChange(m.id)}>
          {m.label}
        </button>
      ))}
    </span>
  );
}
