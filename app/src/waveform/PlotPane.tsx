/**
 * One plot pane: legend strip (HTML) above a canvas. Handles pointer and
 * wheel interaction; keyboard commands come from the shell via commands.ts.
 *
 * Mouse (LTspice-compatible where LTspice has an equivalent):
 * - plot: left-drag = box zoom (horizontal-only drag zooms x only; Esc or a
 *   right click during the drag keeps the Δ measurement without zooming),
 *   wheel = zoom x about the mouse (Shift or over a y axis: zoom y),
 *   horizontal scroll = pan x, right/middle-drag or Ctrl+drag = pan
 *   (Ctrl+Shift: horizontal only, Ctrl+Alt: vertical only), double-click =
 *   zoom to fit, right-click = plot menu, drag a cursor = move it (snaps along
 *   the curve in X–Y plots), hover a stepped trace = which run it is.
 * - axes: click = axis dialog (ruler cursor), drag = pan that axis.
 * - legend label: click = attach cursor 1, Ctrl+click = integrate, Alt+click =
 *   highlight in schematic, right-click = trace menu, drag = move to another
 *   pane (Ctrl: copy).
 * - annotation tools (text, line, arrow, box, ellipse, move, stretch,
 *   duplicate): click/drag in the plot; in normal mode annotations can be
 *   selected and dragged directly, double-click edits text.
 */
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { X } from "lucide-react";
import { themeChanged } from "../styles/theme";
import { notify } from "../ui/toast";
import { useStore } from "../util/store";
import { formatEngLabel } from "./axes";
import { openAddTraceDialog } from "./AddTraceDialog";
import { openAnnotationDialog } from "./AnnotationDialog";
import { openXAxisDialog, openYAxisDialog } from "./AxisDialogs";
import { openWaveMenu } from "./ContextMenu";
import type { WaveformController } from "./controller";
import { interpAt, runLabel, type ComplexMode } from "./data";
import { paneMenu, traceMenu } from "./menus";
import type { PaneModel } from "./plotmodel";
import { plotColors, wavePrefs } from "./prefs";
import { digitalFor, formatWord, snapEdge, valueAt } from "./logic";
import { laneAt, logicLanesMinHeight } from "./logicRender";
import { drawPane, hitAnnotation, hitTrace, paneGeom, scalesFor, legendParts, lineDash, stepKeyColor, traceLabelColor, RIGHT_MARGIN, RIGHT_MARGIN_AXIS, type CursorDraw, type Geom } from "./render";
import { openSelectStepsDialog } from "./dialogs";
import { fitChips } from "./stepkey";
import type { Annotation, PaneState, ViewState, YScale } from "./state";
import { platformText } from "../commands/platformText";
import { attachTouchGestures } from "../ui/touchGestures";
import { coarsePointer } from "../app/phone/phone";

type Drag =
  | { kind: "box"; x0: number; y0: number; moved: boolean }
  | { kind: "minmax"; x0: number; traceId: string; moved: boolean }
  | { kind: "pan"; sx: number; sy: number; base: ViewState; lock: "x" | "y" | null; moved: boolean; button: number; touch?: boolean }
  | { kind: "axis"; axis: "x" | 0 | 1; sx: number; sy: number; base: ViewState; moved: boolean }
  | { kind: "cursor"; index: 0 | 1; base: ViewState }
  | { kind: "draw"; tool: Annotation["kind"]; ax: number; ay: number; bx: number; by: number }
  | { kind: "ann"; id: string; handle: 0 | 1 | null; sx: number; sy: number; base: ViewState; orig: Annotation; dup: boolean; moved: boolean };

/** A ruler-shaped mouse cursor for the axis areas (where a click opens the axis dialog). */
const RULER =
  "url(\"data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' width='20' height='20'><rect x='1.5' y='6.5' width='17' height='7' rx='1' fill='%23fff8dc' stroke='%23333'/><path d='M4 7v3M7 7v2M10 7v3M13 7v2M16 7v3' stroke='%23333'/></svg>\") 10 10, pointer";

export interface PlotPaneProps {
  doc: WaveformController;
  pane: PaneState;
  /** Draw x tick labels (bottom pane, or every pane when x is not synced). */
  xLabels: boolean;
  /** Reserve the right axis margin (keeps plots aligned across panes). */
  rightAxis: boolean;
  active: boolean;
  activeTrace: string | null;
  /** Models of every pane (styles that fit the margins to the labels keep the panes aligned). */
  peers?: PaneModel[];
}

const isMac = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform);
const ANN_TOOLS = new Set(["text", "line", "arrow", "box", "ellipse"]);

export function PlotPane({ doc, pane, xLabels, rightAxis, active, activeTrace, peers }: PlotPaneProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const paneRef = useRef<HTMLDivElement>(null);
  const size = useRef({ w: 0, h: 0, dpr: 1 });
  const drag = useRef<Drag | null>(null);
  /** The pointer event being handled came from a finger (via the gesture layer). */
  const touchRef = useRef(false);
  const frame = useRef(0);
  const preview = useRef<Annotation | null>(null);
  const [tip, setTip] = useState<{ x: number; y: number; text: string } | null>(null);
  const prefs = useStore(wavePrefs);
  const state = doc.state;
  const ds = doc.ds;
  // Recompute the pane model whenever the state, data or preferences change.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const model = useMemo(() => doc.paneModel(pane), [doc, pane, state, ds, prefs]);
  const modelRef = useRef<PaneModel>(model);
  modelRef.current = model;
  const peersRef = useRef<PaneModel[] | undefined>(peers);
  peersRef.current = peers;

  const geom = useCallback((): Geom => {
    const s = size.current;
    return paneGeom(s.w, s.h, s.dpr, rightAxis, xLabels, plotColors().style, peersRef.current ?? modelRef.current);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [rightAxis, xLabels, prefs.plotTheme]);

  const cursorDraws = useCallback((): CursorDraw[] => {
    const out: CursorDraw[] = [];
    doc.state.cursors.forEach((c, i) => {
      if (!c || c.paneId !== pane.id) return;
      const cl = doc.cursorLine(c);
      if (!cl) return;
      if (cl.model.logic) {
        // Logic lanes: the vertical line only (the readout has the values).
        out.push({ index: i as 0 | 1, x: c.x, points: [] });
        return;
      }
      const axisX = cl.lines[0].xs.kind === "axis";
      const points = cl.lines.map((l) => {
        const s = doc.cache.get(c.run, l.varIdx, l.quantity);
        const y = interpAt(s.x, s.y, c.x, doc.ds.logX);
        if (axisX) return { y, axis: l.axis };
        if (l.xs.kind === "var") {
          const xs = doc.cache.get(c.run, l.xs.varIdx, l.xs.q);
          return { x: interpAt(xs.x, xs.y, c.x, doc.ds.logX), y, axis: l.axis };
        }
        // Eye diagram: fold the cursor time like the data.
        const e = l.xs;
        if (e.kind !== "eye") return { y, axis: l.axis };
        const span = e.period * Math.max(1, e.periods);
        let u = (c.x - e.start - e.delay) % span;
        if (u < 0) u += span;
        return { x: u, y, axis: l.axis };
      });
      out.push({ index: i as 0 | 1, x: axisX ? c.x : null, points });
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
    const m = modelRef.current;
    const st = doc.state;
    const c0 = st.cursors[0];
    const hover = doc.hoverRun && doc.hoverRun.paneId === pane.id ? doc.hoverRun : null;
    const anns = preview.current ? [...pane.annotations.filter((a) => a.id !== preview.current!.id), preview.current] : pane.annotations;
    const g = geom();
    // A legend band over the canvas spreads the names over the plot frame.
    paneRef.current?.style.setProperty("--plot-l", `${g.l}px`);
    paneRef.current?.style.setProperty("--plot-r", `${g.w - g.r}px`);
    drawPane(ctx, g, m, doc.cache, {
      grid: st.grid,
      markPoints: st.markPoints,
      xLabels,
      cursors: cursorDraws(),
      box: ov,
      marks: doc.overlay && doc.overlay.paneId === pane.id ? doc.overlay.marks : undefined,
      activeTrace: st.activeTrace,
      cursorRun: c0 && c0.paneId === pane.id ? { traceId: c0.traceId, run: c0.run } : null,
      hoverRun: hover,
      stepLegend: st.annotateSteps && doc.isStepped() ? { labels: doc.ds.runs.map((r, i) => runLabel(r.params, i)) } : null,
      annotations: anns,
      selectedAnnotation: doc.selected?.paneId === pane.id ? doc.selected.id : null,
    });
    doc.lastFrameMs = performance.now() - t0;
  }, [doc, pane, geom, xLabels, cursorDraws]);

  const schedule = useCallback(() => {
    if (!frame.current) frame.current = requestAnimationFrame(draw);
  }, [draw]);

  // Redraw on any model/option change.
  useEffect(() => {
    schedule();
  }, [schedule, model, activeTrace, state, prefs]);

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
    // Moving the window to a screen with another pixel density changes devicePixelRatio
    // without a resize: re-measure so lines stay one device pixel crisp.
    let mq: MediaQueryList | null = null;
    const onDpr = () => {
      mq?.removeEventListener("change", onDpr);
      mq = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
      mq.addEventListener("change", onDpr);
      const rect = canvas.getBoundingClientRect();
      const dpr = window.devicePixelRatio || 1;
      size.current = { w: rect.width, h: rect.height, dpr };
      canvas.width = Math.max(1, Math.round(rect.width * dpr));
      canvas.height = Math.max(1, Math.round(rect.height * dpr));
      draw();
    };
    if (typeof window.matchMedia === "function") {
      mq = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
      mq.addEventListener("change", onDpr);
    }
    return () => {
      ro.disconnect();
      mq?.removeEventListener("change", onDpr);
    };
  }, [draw]);

  // Escape (wave.escape) aborts a drag in progress. A zoom box keeps its Δ on the status bar.
  useEffect(
    () =>
      doc.abort.subscribe(() => {
        const d = drag.current;
        drag.current = null;
        if (d && (d.kind === "pan" || d.kind === "axis" || d.kind === "cursor" || d.kind === "ann")) doc.setLive(d.base);
        if (d?.kind === "box" && d.moved) doc.keepStatus(doc.statusText());
        preview.current = null;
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
    if (y > g.b && x >= g.l - 20 && x <= g.r + 10) return "bottom";
    return "none";
  };

  const cursorAt = (x: number, y: number, g: Geom): 0 | 1 | null => {
    const sc = scalesFor(g, modelRef.current);
    let best: 0 | 1 | null = null;
    let bd = 7;
    for (const cd of cursorDraws()) {
      let d = Infinity;
      if (cd.x !== null) d = Math.abs(sc.x.toPx(cd.x) - x);
      else
        for (const p of cd.points) {
          const ys = sc.y[p.axis];
          if (!ys || p.x === undefined) continue;
          d = Math.min(d, Math.hypot(sc.x.toPx(p.x) - x, ys.toPx(p.y) - y));
        }
      if (d <= bd) {
        bd = d;
        best = cd.index;
      }
    }
    return best;
  };

  const toData = (x: number, y: number, g: Geom) => {
    const sc = scalesFor(g, modelRef.current);
    return { x: sc.x.fromPx(x), y: sc.y[0] ? sc.y[0].fromPx(y) : 0 };
  };

  const hoverStatus = (x: number, y: number, g: Geom) => {
    const m = modelRef.current;
    const sc = scalesFor(g, m);
    if (region(x, y, g) !== "plot" || !sc.y[0]) {
      doc.setHover("");
      return;
    }
    if (m.logic) {
      // A logic pane: the time and the value of the lane under the pointer.
      const lane = m.logic[laneAt(g.t, g.b, m.logic.length, y)];
      const t = sc.x.fromPx(x);
      const run = m.runs[0] ?? 0;
      const sig = lane ? digitalFor(doc.ds, run, lane.trace.name) : null;
      const w = sig ? valueAt(sig, t) : null;
      const parts = [`x = ${formatEngLabel(t, m.xUnit, 4)}`];
      if (lane && sig && w) parts.push(`${lane.trace.name} = ${formatWord(sig, w, lane.trace.radix ?? "hex", true)}`);
      doc.setHover(parts.join("  ·  "));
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

  /** Run tooltip for stepped data. */
  const hoverRun = (x: number, y: number, g: Geom) => {
    const m = modelRef.current;
    if (m.runs.length < 2 || region(x, y, g) !== "plot") {
      if (doc.hoverRun?.paneId === pane.id) {
        doc.hoverRun = null;
        schedule();
      }
      setTip(null);
      return;
    }
    const hit = hitTrace(m, doc.cache, scalesFor(g, m), x, y, 5);
    const prev = doc.hoverRun;
    if (!hit) {
      if (prev?.paneId === pane.id) {
        doc.hoverRun = null;
        schedule();
      }
      setTip(null);
      return;
    }
    if (!prev || prev.traceId !== hit.traceId || prev.run !== hit.run || prev.paneId !== pane.id) {
      doc.hoverRun = { paneId: pane.id, traceId: hit.traceId, run: hit.run };
      schedule();
    }
    const t = pane.traces.find((tr) => tr.id === hit.traceId);
    const k = m.runs.indexOf(hit.run);
    setTip({ x, y, text: `${t?.name ?? ""} · ${runLabel(doc.ds.runs[hit.run]?.params ?? [], hit.run)} (${k + 1}/${m.runs.length})` });
  };

  // ---------------------------------------------------------------- pointer

  const onPointerDown = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    doc.focus();
    const { x, y } = local(e);
    const g = geom();
    const reg = region(x, y, g);
    const m = modelRef.current;
    const sc = scalesFor(g, m);
    doc.setActivePane(pane.id);
    setTip(null);
    if (e.button === 2 && drag.current?.kind === "box") {
      // Right click while box-dragging cancels the zoom (measurement only).
      const d = drag.current;
      drag.current = null;
      doc.setOverlay(null);
      if (d.moved) doc.keepStatus(doc.statusText());
      return;
    }
    const ctrl = e.ctrlKey || e.metaKey;
    if (e.button === 1 || e.button === 2 || (e.button === 0 && ctrl && reg === "plot" && doc.mode === "normal") || (e.button === 0 && doc.mode === "pan" && reg === "plot")) {
      if (reg === "none") return;
      e.preventDefault();
      canvas.setPointerCapture(e.pointerId);
      const lock = e.button === 0 && ctrl ? (e.shiftKey ? "x" : e.altKey ? "y" : null) : null;
      drag.current = { kind: "pan", sx: x, sy: y, base: doc.state, lock, moved: false, button: e.button };
      return;
    }
    if (e.button !== 0) return;
    const annHit = reg === "plot" ? hitAnnotation(canvas.getContext("2d"), sc, pane.annotations, x, y) : null;
    if (doc.mode === "delete") {
      if (annHit) {
        doc.deleteAnnotation(pane.id, annHit.id);
        doc.finishTool(e.shiftKey);
        return;
      }
      const hit = reg === "plot" ? hitTrace(m, doc.cache, sc, x, y) : null;
      if (hit) {
        doc.removeTrace(hit.traceId);
        doc.finishTool(e.shiftKey);
      } else doc.setMode("normal"); // a click on empty plot ends the tool
      return;
    }
    if (doc.mode === "minmax") {
      if (reg !== "plot") return;
      // The trace under the pointer, else the selected or first one.
      const traceId = hitTrace(m, doc.cache, sc, x, y)?.traceId ?? doc.minMaxTrace(pane.id);
      if (!traceId || m.xKind !== "axis") {
        notify(traceId ? "Min/Max Cursors works on plots against time or frequency" : "Plot a trace first", "info");
        doc.setMode("normal");
        return;
      }
      canvas.setPointerCapture(e.pointerId);
      drag.current = { kind: "minmax", x0: x, traceId, moved: false };
      return;
    }
    if (ANN_TOOLS.has(doc.mode) && reg === "plot") {
      const p = toData(x, y, g);
      if (doc.mode === "text") {
        void openAnnotationDialog(doc, pane.id, null, { x: p.x, y: p.y });
        doc.setMode("normal");
        return;
      }
      canvas.setPointerCapture(e.pointerId);
      drag.current = { kind: "draw", tool: doc.mode as Annotation["kind"], ax: p.x, ay: p.y, bx: p.x, by: p.y };
      return;
    }
    if ((doc.mode === "move" || doc.mode === "stretch" || doc.mode === "duplicate" || doc.mode === "normal") && annHit) {
      const orig = pane.annotations.find((a) => a.id === annHit.id)!;
      doc.selectAnnotation({ paneId: pane.id, id: annHit.id });
      canvas.setPointerCapture(e.pointerId);
      const handle = doc.mode === "move" || doc.mode === "duplicate" ? null : annHit.handle;
      drag.current = { kind: "ann", id: annHit.id, handle: doc.mode === "stretch" ? (annHit.handle ?? 1) : handle, sx: x, sy: y, base: doc.state, orig, dup: doc.mode === "duplicate" || (e.altKey && doc.mode === "normal"), moved: false };
      return;
    }
    if (doc.selected) doc.selectAnnotation(null);
    if (reg === "plot" && (doc.mode === "move" || doc.mode === "stretch" || doc.mode === "duplicate")) {
      // A click on empty plot with nothing picked up ends the tool.
      doc.setMode("normal");
      return;
    }
    if (reg === "plot" && doc.mode !== "zoomArea") {
      const ci = cursorAt(x, y, g);
      if (ci !== null) {
        canvas.setPointerCapture(e.pointerId);
        drag.current = { kind: "cursor", index: ci, base: doc.state };
        return;
      }
    }
    if (reg === "plot" && touchRef.current && doc.mode !== "zoomArea") {
      // A finger pans the plot (pinch zooms); a tap still picks the trace under it.
      drag.current = { kind: "pan", sx: x, sy: y, base: doc.state, lock: null, moved: false, button: 0, touch: true };
      return;
    }
    if (reg === "plot") {
      canvas.setPointerCapture(e.pointerId);
      drag.current = { kind: "box", x0: x, y0: y, moved: false };
      return;
    }
    if (reg === "left" && m.logic) {
      // A lane name: make that trace the active one.
      const lane = m.logic[laneAt(g.t, g.b, m.logic.length, y)];
      if (lane) doc.setActiveTrace(lane.trace.id);
      return;
    }
    if (reg === "left" || reg === "right" || reg === "bottom") {
      canvas.setPointerCapture(e.pointerId);
      drag.current = { kind: "axis", axis: reg === "bottom" ? "x" : reg === "left" ? 0 : 1, sx: x, sy: y, base: doc.state, moved: false };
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
      const sc = scalesFor(g, m);
      if (doc.mode === "delete") cur = reg === "plot" ? "not-allowed" : "default";
      else if (ANN_TOOLS.has(doc.mode)) cur = reg === "plot" ? (doc.mode === "text" ? "text" : "crosshair") : "default";
      else if (doc.mode === "pan") cur = "grab";
      else if (reg === "plot") {
        const ah = hitAnnotation(canvas.getContext("2d"), sc, pane.annotations, x, y);
        if (ah) cur = ah.handle !== null && doc.mode !== "move" ? "nwse-resize" : "move";
        else if (doc.mode === "move" || doc.mode === "stretch" || doc.mode === "duplicate") cur = "default";
        else cur = cursorAt(x, y, g) !== null ? (m.xKind === "axis" ? "ew-resize" : "move") : e.ctrlKey || e.metaKey ? "grab" : "crosshair";
      } else if (reg === "left" && m.logic) cur = "pointer";
      else if (reg === "left" || reg === "right" || reg === "bottom") cur = RULER;
      canvas.style.cursor = cur;
      hoverStatus(x, y, g);
      hoverRun(x, y, g);
      return;
    }
    const sc = scalesFor(g, m);
    if (d.kind === "minmax") {
      const cx = Math.min(Math.max(x, g.l), g.r);
      if (!d.moved && Math.abs(x - d.x0) < 3) return;
      d.moved = true;
      const r = doc.minMaxIn(d.traceId, sc.x.fromPx(Math.min(d.x0, cx)), sc.x.fromPx(Math.max(d.x0, cx)));
      const ys = r ? sc.y[r.axis] : null;
      const marks =
        r && ys
          ? [
              { x: sc.x.toPx(r.mm.min.x), y: ys.toPx(r.mm.min.y), label: "min" as const },
              { x: sc.x.toPx(r.mm.max.x), y: ys.toPx(r.mm.max.y), label: "max" as const },
            ]
          : undefined;
      doc.setOverlay({ paneId: pane.id, box: { x0: d.x0, y0: g.t, x1: cx, y1: g.b }, marks });
      return;
    }
    if (d.kind === "box") {
      const cx = Math.min(Math.max(x, g.l), g.r);
      const cy = Math.min(Math.max(y, g.t), g.b);
      if (!d.moved && Math.hypot(x - d.x0, y - d.y0) < 4) return;
      d.moved = true;
      doc.setOverlay({ paneId: pane.id, box: { x0: d.x0, y0: d.y0, x1: cx, y1: cy } });
      boxStatus(d.x0, d.y0, cx, cy, g);
    } else if (d.kind === "pan") {
      if (!d.moved && Math.hypot(x - d.sx, y - d.sy) < 3) return;
      d.moved = true;
      canvas.style.cursor = "grabbing";
      let st = d.base;
      if (d.lock !== "y") st = doc.panXFrom(st, pane.id, -((x - d.sx) / (g.r - g.l)) * (sc.x.t1 - sc.x.t0));
      if (d.lock !== "x")
        for (const a of [0, 1] as const) {
          const ys = sc.y[a];
          if (ys) st = doc.panYFrom(st, pane.id, a, ((y - d.sy) / (g.b - g.t)) * (ys.t1 - ys.t0));
        }
      doc.setLive(st);
    } else if (d.kind === "axis") {
      if (!d.moved && Math.hypot(x - d.sx, y - d.sy) < 3) return;
      d.moved = true;
      if (d.axis === "x") doc.setLive(doc.panXFrom(d.base, pane.id, -((x - d.sx) / (g.r - g.l)) * (sc.x.t1 - sc.x.t0)));
      else {
        const ys = sc.y[d.axis];
        if (ys) doc.setLive(doc.panYFrom(d.base, pane.id, d.axis, ((y - d.sy) / (g.b - g.t)) * (ys.t1 - ys.t0)));
      }
    } else if (d.kind === "cursor") {
      const c = doc.state.cursors[d.index];
      if (!c) return;
      if (m.xKind === "axis") {
        let t = sc.x.fromPx(Math.min(Math.max(x, g.l), g.r));
        // On a logic trace the cursor snaps to an edge within a few pixels.
        const sig = doc.cursorLogic(c);
        if (sig) t = snapEdge(sig, t, Math.abs(sc.x.fromPx(x + 5) - sc.x.fromPx(x))) ?? t;
        doc.setLive(doc.moveCursorState(doc.state, d.index, t));
      }
      else {
        const t = doc.snapCursor(c, x, y, (dx, dy, ax) => [sc.x.toPx(dx), sc.y[ax]?.toPx(dy) ?? NaN]);
        if (t !== null) doc.setLive(doc.moveCursorState(doc.state, d.index, t));
      }
    } else if (d.kind === "draw") {
      const p = toData(Math.min(Math.max(x, g.l), g.r), Math.min(Math.max(y, g.t), g.b), g);
      d.bx = p.x;
      d.by = p.y;
      preview.current = { id: "__preview", kind: d.tool, x1: d.ax, y1: d.ay, x2: p.x, y2: p.y };
      schedule();
    } else if (d.kind === "ann") {
      if (!d.moved && Math.hypot(x - d.sx, y - d.sy) < 3) return;
      d.moved = true;
      const a1 = toData(x, y, g);
      // Move in transformed (pixel-linear) space so log axes behave.
      const shift = (vx: number, vy: number): [number, number] => {
        const px = sc.x.toPx(vx) + (x - d.sx);
        const py = (sc.y[0]?.toPx(vy) ?? 0) + (y - d.sy);
        return [sc.x.fromPx(px), sc.y[0] ? sc.y[0].fromPx(py) : vy];
      };
      const o = d.orig;
      let patch: Partial<Annotation>;
      if (d.handle === 0) patch = { x1: a1.x, y1: a1.y };
      else if (d.handle === 1) patch = { x2: a1.x, y2: a1.y };
      else {
        const [x1, y1] = shift(o.x1, o.y1);
        const [x2, y2] = shift(o.x2, o.y2);
        patch = { x1, y1, x2, y2 };
      }
      if (d.dup) {
        preview.current = { ...o, ...patch, id: "__preview" };
        schedule();
      } else doc.updateAnnotation(pane.id, d.id, patch, true);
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
    if (d.kind === "minmax") {
      doc.setOverlay(null);
      // A click without a drag measures the visible range.
      const cx = Math.min(Math.max(x, g.l), g.r);
      const [a, b] = d.moved ? [sc.x.fromPx(Math.min(d.x0, cx)), sc.x.fromPx(Math.max(d.x0, cx))] : [m.x.min, m.x.max];
      if (!doc.minMaxCursors(d.traceId, a, b)) notify("No samples in that range", "info");
      doc.finishTool(e.shiftKey);
      return;
    }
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
    } else if (d.kind === "pan") {
      canvas.style.cursor = "crosshair";
      if (!d.moved && d.touch) {
        const hit = hitTrace(m, doc.cache, sc, x, y);
        if (hit) doc.setActiveTrace(hit.traceId);
        hoverStatus(x, y, g);
        return;
      }
      if (!d.moved && d.button === 2) {
        // Right click (no drag): the plot menu.
        const at = region(x, y, g) === "plot" && m.xKind === "axis" ? sc.x.fromPx(x) : undefined;
        openWaveMenu(e.clientX, e.clientY, paneMenu(doc, pane.id, at));
        return;
      }
      doc.endLive(d.base, true);
    } else if (d.kind === "axis") {
      if (!d.moved) {
        // Click on an axis: its dialog.
        if (d.axis === "x") void openXAxisDialog(doc, pane.id);
        else void openYAxisDialog(doc, pane.id, d.axis);
        return;
      }
      doc.endLive(d.base, true);
    } else if (d.kind === "cursor") {
      doc.endLive(d.base);
    } else if (d.kind === "draw") {
      preview.current = null;
      const tooSmall = Math.hypot(sc.x.toPx(d.bx) - sc.x.toPx(d.ax), (sc.y[0]?.toPx(d.by) ?? 0) - (sc.y[0]?.toPx(d.ay) ?? 0)) < 4;
      if (tooSmall) {
        schedule();
        return;
      }
      doc.addAnnotation(pane.id, { kind: d.tool, x1: d.ax, y1: d.ay, x2: d.bx, y2: d.by, style: "solid" });
      doc.finishTool(e.shiftKey);
    } else if (d.kind === "ann") {
      if (d.dup) {
        const p = preview.current;
        preview.current = null;
        if (p && d.moved) {
          const { id: _id, ...rest } = p;
          void _id;
          doc.addAnnotation(pane.id, { ...rest, pltStyle: undefined });
          doc.finishTool(e.shiftKey);
        } else schedule();
        return;
      }
      if (d.moved) {
        doc.endLive(d.base);
        doc.finishTool(e.shiftKey);
      }
    }
  };

  // Touch: forwarded to the pointer handlers above (one finger), plus pinch, long-press and double-tap.
  const handlers = useRef({ onPointerDown, onPointerMove, onPointerUp, onDoubleClick: (_e: PointerEvent) => {} });
  useEffect(() => {
    handlers.current = { onPointerDown, onPointerMove, onPointerUp, onDoubleClick: (e) => onDoubleClick(e as unknown as React.MouseEvent<HTMLCanvasElement>) };
  });
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    type PE = React.PointerEvent<HTMLCanvasElement>;
    const fwd = (fn: (e: PE) => void) => (e: PointerEvent) => {
      touchRef.current = true;
      try {
        fn(e as unknown as PE);
      } finally {
        touchRef.current = false;
      }
    };
    const geomNow = () => {
      const s = size.current;
      const g = paneGeom(s.w, s.h, s.dpr, rightAxis, xLabels, plotColors().style, peersRef.current ?? modelRef.current);
      return { g, sc: scalesFor(g, modelRef.current) };
    };
    return attachTouchGestures(canvas, {
      down: fwd((e) => handlers.current.onPointerDown(e)),
      move: fwd((e) => handlers.current.onPointerMove(e)),
      up: fwd((e) => handlers.current.onPointerUp(e)),
      cancel: () => {
        const d = drag.current;
        drag.current = null;
        doc.setOverlay(null);
        preview.current = null;
        if (d && "base" in d) doc.endLive(d.base, true);
      },
      pinch: (c, k, dx) => {
        const { g, sc } = geomNow();
        const anchor = sc.x.fromPx(Math.min(Math.max(c.x, g.l), g.r));
        doc.zoomX(pane.id, 1 / k, anchor);
        if (dx) {
          const { sc: sc2 } = geomNow();
          const dT = -(dx / (g.r - g.l)) * (sc2.x.t1 - sc2.x.t0);
          doc.commit(doc.panXFrom(doc.state, pane.id, dT), { coalesce: `px${pane.id}`, zoom: true });
        }
      },
      longPress: (at) => {
        const r = canvas.getBoundingClientRect();
        const { g, sc } = geomNow();
        const x = at.clientX - r.left;
        const xAt = region(x, at.clientY - r.top, g) === "plot" && modelRef.current.xKind === "axis" ? sc.x.fromPx(x) : undefined;
        drag.current = null;
        openWaveMenu(at.clientX, at.clientY, paneMenu(doc, pane.id, xAt));
      },
      doubleTap: (e) => handlers.current.onDoubleClick(e),
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [doc, pane.id, rightAxis, xLabels]);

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
      const g = paneGeom(s.w, s.h, s.dpr, rightAxis, xLabels, plotColors().style, peersRef.current ?? modelRef.current);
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

  const onDoubleClick = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const { x, y } = local(e);
    const g = geom();
    const sc = scalesFor(g, modelRef.current);
    const ah = region(x, y, g) === "plot" ? hitAnnotation(canvas.getContext("2d"), sc, pane.annotations, x, y) : null;
    if (ah) {
      void openAnnotationDialog(doc, pane.id, ah.id);
      return;
    }
    if (region(x, y, g) === "plot") doc.zoomFit();
  };

  // ---------------------------------------------------------------- legend

  const rightTraces = new Set(model.lines.filter((l) => l.axis === 1 && !doc.ds.complex).map((l) => l.trace.id));
  const C = plotColors();
  // Stepped data: hues belong to the steps (also when only one is shown).
  const stepped = doc.isStepped();
  const lineTraces = [...new Set(model.lines.map((l) => l.trace.id))];
  const multi = stepped && lineTraces.length > 1;
  const phased = new Set(model.lines.filter((l) => l.dashed).map((l) => l.trace.id));
  const boxed = C.style.legend === "boxed";
  // Figure styles give every trace its own line style; stepped panes tell traces apart by line style.
  const styled = multi || (boxed && !!C.style.traceDashes);
  const items = pane.traces.flatMap((t, k) => {
    const li = Math.max(0, lineTraces.indexOf(t.id));
    const common = {
      doc,
      paneId: pane.id,
      index: k,
      trace: t,
      color: boxed ? C.fg : traceLabelColor(C, t, stepped),
      lineColor: boxed && !(stepped && !t.rgb) ? C.trace(t.color, t.rgb) : undefined,
      stepped,
      active: t.id === activeTrace,
      missing: model.missing.includes(t),
      right: rightTraces.has(t.id),
    };
    // A figure legend gives a complex trace's two curves an entry each (|V(out)| (dB), ∠V(out) (°)).
    const parts = boxed && styled ? legendParts(model, t.id, t.name) : null;
    if (parts)
      return parts.map((p) => <LegendItem key={`${t.id}:${p.phase ? "p" : "m"}`} {...common} label={p.label} dash={lineDash(li, p.phase, multi, C.style)} phaseDash={null} />);
    return [<LegendItem key={t.id} {...common} dash={styled ? lineDash(li, false, multi, C.style) : null} phaseDash={styled && phased.has(t.id) ? lineDash(li, true, multi, C.style) : null} />];
  });
  const complexSwitch = doc.ds.complex && pane.traces.length > 0 && <ComplexModeSwitch mode={pane.complexMode} scale={pane.yScale} onChange={(v, s) => doc.setComplexMode(pane.id, v, s)} />;
  const band = C.style.legendBand;
  // A logic pane's plot is tall enough for every lane at its minimum height;
  // the pane (and the pane column, which scrolls) grows to hold it.
  const logicMin = (() => {
    const n = model.logic?.length ?? 0;
    if (!n) return undefined;
    const g = paneGeom(1000, 1000, 1, rightAxis, xLabels, C.style);
    return Math.ceil(logicLanesMinHeight(n) + (1000 - (g.b - g.t)));
  })();

  return (
    <div
      ref={paneRef}
      className={`wv-pane${active ? " active" : ""}`}
      data-pane-id={pane.id}
      style={logicMin ? { minHeight: "auto" } : undefined}
      onPointerDown={() => doc.setActivePane(pane.id)}
    >
      {boxed ? (
        complexSwitch && <div className="wv-legend-bar">{complexSwitch}</div>
      ) : (
        <div
          className={`wv-legend spread${band !== null ? " band" : ""}`}
          role="toolbar"
          aria-label="Traces"
          style={{
            fontFamily: C.style.font,
            fontWeight: C.style.legendWeight,
            ...(band !== null ? { height: band, fontSize: C.style.legendSize, gridTemplateColumns: `repeat(${Math.max(1, pane.traces.length)}, minmax(0, 1fr))` } : null),
          }}
        >
          {items}
          {complexSwitch}
        </div>
      )}
      {C.style.stepKey && doc.isStepped() && pane.traces.length > 0 && <StepKey doc={doc} paneId={pane.id} shown={model.runs} colors={C} />}
      <div className="wv-canvas-wrap" style={logicMin ? { minHeight: logicMin } : undefined}>
        <canvas
          ref={canvasRef}
          className="wv-canvas"
          data-testid="wave-canvas"
          onPointerDown={(e) => e.pointerType !== "touch" && onPointerDown(e)}
          onPointerMove={(e) => e.pointerType !== "touch" && onPointerMove(e)}
          onPointerUp={(e) => e.pointerType !== "touch" && onPointerUp(e)}
          onPointerCancel={(e) => e.pointerType !== "touch" && onPointerUp(e)}
          onPointerLeave={() => {
            if (!drag.current) {
              doc.setHover("");
              setTip(null);
              if (doc.hoverRun?.paneId === pane.id) {
                doc.hoverRun = null;
                schedule();
              }
            }
          }}
          onDoubleClick={(e) => (e.nativeEvent as PointerEvent).pointerType !== "touch" && onDoubleClick(e)}
          onContextMenu={(e) => e.preventDefault()}
        />
        {boxed && pane.traces.length > 0 && (
          <div
            className="wv-legend boxed"
            role="toolbar"
            aria-label="Traces"
            style={{ fontFamily: C.style.font, fontSize: C.style.legendSize, right: (rightAxis ? RIGHT_MARGIN_AXIS : RIGHT_MARGIN) + 8, top: 18 }}
          >
            {items}
          </div>
        )}
        {tip && (
          <div className="wv-tip" style={{ left: tip.x + 14, top: tip.y + 12 }} role="tooltip">
            {tip.text}
          </div>
        )}
        {pane.traces.length === 0 && (
          <div className="wv-empty">
            <span>{doc.state.panes.length === 1 ? `${coarsePointer() ? "Tap" : "Click"} a wire or part in the schematic to plot it` : "No traces in this pane"}</span>
            <button className="wv-empty-btn" onClick={() => void openAddTraceDialog(doc)}>
              Add traces…
            </button>
          </div>
        )}
      </div>
    </div>
  );
}

/** One legend label: click/Ctrl/Alt/right-click actions and drag to another pane. */
function LegendItem({
  doc,
  paneId,
  index,
  trace,
  label,
  color,
  lineColor,
  dash,
  phaseDash,
  stepped,
  active,
  missing,
  right,
}: {
  doc: WaveformController;
  paneId: string;
  index: number;
  trace: { id: string; name: string; color: number; rgb?: string };
  /** Text shown instead of the trace name (one curve of a complex trace). */
  label?: string;
  color: string;
  /** Colour of the line sample (boxed legend), when it differs from the label colour. */
  lineColor?: string;
  /** Line style that identifies the trace in a stepped pane (null: solid swatch). */
  dash: number[] | null;
  /** Line style of the trace's phase curve in a stepped pane (null: none drawn). */
  phaseDash: number[] | null;
  /** Steps take the hues, so the swatch is neutral. */
  stepped: boolean;
  active: boolean;
  missing: boolean;
  right: boolean;
}) {
  const press = useRef<{ x: number; y: number; id: number; dragging: boolean; ghost: HTMLElement | null } | null>(null);
  const c0 = doc.state.cursors[0]?.traceId === trace.id;
  const c1 = doc.state.cursors[1]?.traceId === trace.id;

  const click = (e: { ctrlKey: boolean; metaKey: boolean; altKey: boolean; shiftKey: boolean }) => {
    if (doc.mode === "delete") {
      doc.removeTrace(trace.id);
      doc.finishTool(e.shiftKey);
      return;
    }
    // Ctrl+click integrates (Cmd on macOS, where Ctrl+click is a right click).
    if ((isMac ? e.metaKey : e.ctrlKey) || (!isMac && e.metaKey)) {
      doc.integrate(trace.id);
      return;
    }
    if (e.altKey) {
      doc.requestCrossProbe(trace.id);
      return;
    }
    // Clicking a label attaches the 1st cursor (again: detaches it).
    if (c0 && !c1) doc.attachCursor(trace.id, "none");
    else doc.attachCursor(trace.id, 0);
  };

  const dropTarget = (cx: number, cy: number): { paneId: string; index?: number } | null => {
    const el = document.elementFromPoint(cx, cy) as HTMLElement | null;
    const paneEl = el?.closest<HTMLElement>(".wv-pane");
    const id = paneEl?.dataset.paneId;
    if (!paneEl || !id) return null;
    const item = el?.closest<HTMLElement>(".wv-legend-item");
    const idx = item?.dataset.index !== undefined ? Number(item.dataset.index) : undefined;
    return { paneId: id, index: idx };
  };

  return (
    <span
      className={`wv-legend-item${active ? " active" : ""}${missing ? " missing" : ""}${doc.mode === "delete" ? " deleting" : ""}`}
      style={{ "--c": color } as React.CSSProperties}
      data-index={index}
      data-trace={trace.name}
      title={
        missing
          ? `${trace.name} is not in this dataset`
          : `${trace.name}\n${platformText("Click: attach cursor 1 · Ctrl+click: average/RMS · Alt+click: show in schematic")}\nRight-click: menu · Drag: move to another pane (${isMac ? "⌥/⌘" : "Ctrl"}: copy)`
      }
    >
      <button
        className="wv-legend-name"
        onPointerDown={(e) => {
          if (e.button !== 0) return;
          e.stopPropagation();
          (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
          press.current = { x: e.clientX, y: e.clientY, id: e.pointerId, dragging: false, ghost: null };
        }}
        onPointerMove={(e) => {
          const p = press.current;
          if (!p) return;
          if (!p.dragging && Math.hypot(e.clientX - p.x, e.clientY - p.y) < 5) return;
          if (!p.dragging) {
            p.dragging = true;
            const g = document.createElement("div");
            g.className = "wv-drag-ghost";
            g.textContent = trace.name;
            g.style.setProperty("--c", color);
            document.body.appendChild(g);
            p.ghost = g;
          }
          const copy = e.ctrlKey || e.metaKey || e.altKey;
          if (p.ghost) {
            p.ghost.style.left = `${e.clientX + 10}px`;
            p.ghost.style.top = `${e.clientY + 8}px`;
            p.ghost.classList.toggle("copy", copy);
          }
          document.querySelectorAll(".wv-pane.drop").forEach((el) => el.classList.remove("drop"));
          const t = dropTarget(e.clientX, e.clientY);
          if (t) document.querySelector(`.wv-pane[data-pane-id="${t.paneId}"]`)?.classList.add("drop");
        }}
        onPointerUp={(e) => {
          const p = press.current;
          press.current = null;
          if (!p) return;
          p.ghost?.remove();
          document.querySelectorAll(".wv-pane.drop").forEach((el) => el.classList.remove("drop"));
          if (!p.dragging) {
            click(e);
            return;
          }
          const t = dropTarget(e.clientX, e.clientY);
          if (!t) return;
          const copy = e.ctrlKey || e.metaKey || e.altKey;
          if (t.paneId === paneId && !copy) {
            if (t.index !== undefined && t.index !== index) doc.moveTrace(trace.id, paneId, false, t.index);
            return;
          }
          doc.moveTrace(trace.id, t.paneId, copy, t.index);
        }}
        onPointerCancel={() => {
          press.current?.ghost?.remove();
          press.current = null;
          document.querySelectorAll(".wv-pane.drop").forEach((el) => el.classList.remove("drop"));
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            e.stopPropagation();
            click(e);
          } else if (e.key === "ContextMenu" || (e.key === "F10" && e.shiftKey)) {
            e.preventDefault();
            e.stopPropagation();
            const r = e.currentTarget.getBoundingClientRect();
            openWaveMenu(r.left, r.bottom + 2, traceMenu(doc, trace.id), trace.name);
          }
        }}
        onContextMenu={(e) => {
          e.preventDefault();
          e.stopPropagation();
          doc.setActiveTrace(trace.id);
          openWaveMenu(e.clientX, e.clientY, traceMenu(doc, trace.id), trace.name);
        }}
      >
        {stepped || dash ? (
          <svg
            className={`wv-swatch-dash${trace.rgb || lineColor ? " custom" : ""}`}
            style={lineColor ? ({ "--c": lineColor } as React.CSSProperties) : undefined}
            width="24"
            height={phaseDash ? 10 : 6}
            aria-hidden
            data-dash={dash?.join(" ") ?? ""}
            data-phase-dash={phaseDash?.join(" ") ?? undefined}
          >
            <line x1="2" y1={phaseDash ? 2.5 : 3} x2="22" y2={phaseDash ? 2.5 : 3} strokeDasharray={dash?.length ? dash.join(" ") : undefined} />
            {phaseDash && <line className="phase" x1="2" y1="7.5" x2="22" y2="7.5" strokeDasharray={phaseDash.join(" ")} />}
          </svg>
        ) : (
          <span className="wv-swatch" />
        )}
        {label ?? trace.name}
        {right && (
          <span className="wv-legend-axis" title="Plotted on the right axis">
            ▸R
          </span>
        )}
      </button>
      <button className="wv-legend-x" aria-label={`Remove ${trace.name}`} title="Remove trace" onClick={() => doc.removeTrace(trace.id)}>
        <X size={11} />
      </button>
    </span>
  );
}

let measureCtx: CanvasRenderingContext2D | null = null;
function textWidth(text: string, font: string): number {
  measureCtx ??= document.createElement("canvas").getContext("2d");
  if (!measureCtx) return text.length * 6.5;
  measureCtx.font = font;
  return measureCtx.measureText(text).width;
}

/** Chip box: padding 5+5, line 14, gap 5, plus the 2 px gap between chips. */
const CHIP_EXTRA = 31;
const STEPKEY_LEFT = 72 + 12 + 46;

/**
 * Colour key for `.step` runs (REVIEW-1 R1-04), outside the plot area:
 * one chip per step in its hue. Click a chip to show or hide that step,
 * Alt+click to show only it. The key keeps to one row so it never eats
 * into the plot: chips that don't fit fold into "+N more", which expands
 * the key (and "Select…" opens the full step selection).
 */
function StepKey({ doc, paneId, shown, colors }: { doc: WaveformController; paneId: string; shown: number[]; colors: ReturnType<typeof plotColors> }) {
  const runs = doc.ds.runs;
  const ref = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  const [open, setOpen] = useState(false);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const ro = new ResizeObserver(() => setWidth(el.clientWidth));
    ro.observe(el);
    setWidth(el.clientWidth);
    return () => ro.disconnect();
  }, []);
  const labels = useMemo(() => runs.map((r, i) => runLabel(r.params, i)), [runs]);
  const font = `11px ${colors.style.font}`;
  const fit = useMemo(() => {
    if (open || width <= 0) return runs.length;
    const widths = labels.map((l) => Math.ceil(textWidth(l, font)) + CHIP_EXTRA);
    const moreW = Math.ceil(textWidth(`+${runs.length} more…`, font)) + 14;
    return fitChips(widths, Math.max(0, width - STEPKEY_LEFT), moreW);
  }, [open, width, labels, font, runs.length]);
  const toggle = (i: number, solo: boolean) => {
    let next: number[];
    if (solo) next = shown.length === 1 && shown[0] === i ? runs.map((_, k) => k) : [i];
    else next = shown.includes(i) ? shown.filter((r) => r !== i) : [...shown, i].sort((a, b) => a - b);
    if (next.length === 0) return;
    doc.setSteps(next, { paneId: doc.state.panes.length > 1 && doc.state.panes.find((p) => p.id === paneId)?.steps ? paneId : undefined });
  };
  const hidden = runs.length - fit;
  return (
    <div ref={ref} className={`wv-stepkey${open ? " open" : ""}`} role="group" aria-label="Step colours" data-testid="step-key" data-fit={fit} style={{ fontFamily: colors.style.font }}>
      <span className="wv-stepkey-title">Steps</span>
      {labels.slice(0, fit).map((label, i) => {
        const on = shown.includes(i);
        return (
          <button
            key={i}
            className={`wv-stepkey-item${on ? "" : " off"}`}
            style={{ "--c": stepKeyColor(colors, i) } as React.CSSProperties}
            data-run={i}
            title={`${label} (step ${i + 1} of ${runs.length})\n${platformText("Click: show/hide · Alt+click: show only this step")}`}
            onClick={(e) => toggle(i, e.altKey)}
          >
            <span className="wv-stepkey-line" />
            {label}
          </button>
        );
      })}
      {hidden > 0 && (
        <button className="wv-stepkey-item more" data-testid="step-key-more" title="Show every step in the key" onClick={() => setOpen(true)}>
          +{hidden} more…
        </button>
      )}
      {open && (
        <>
          <button className="wv-stepkey-item more" onClick={() => setOpen(false)} title="Fold the key back into one row">
            Fewer
          </button>
          <button className="wv-stepkey-item more" onClick={() => void openSelectStepsDialog(doc)}>
            Select…
          </button>
        </>
      )}
    </div>
  );
}

const MODES: { id: string; mode: ComplexMode; scale?: YScale; label: string; title: string }[] = [
  { id: "db", mode: "bode", scale: "db", label: "Bode (dB)", title: "Magnitude in dB and phase" },
  { id: "lin", mode: "bode", scale: "lin", label: "Bode (linear)", title: "Linear magnitude and phase" },
  { id: "reim", mode: "reim", label: "Re / Im", title: "Real and imaginary parts" },
  { id: "nyq", mode: "nyquist", label: "Nyquist", title: "Imaginary against real part" },
];

function ComplexModeSwitch({ mode, scale, onChange }: { mode: ComplexMode; scale: YScale; onChange: (v: ComplexMode, s?: YScale) => void }) {
  const cur = MODES.find((m) => m.mode === mode && (m.mode !== "bode" || m.scale === (scale === "log" ? "lin" : scale)))?.id ?? "db";
  return (
    <select
      className="wv-complex-select"
      aria-label="Complex display"
      title={MODES.find((m) => m.id === cur)?.title}
      value={cur}
      onPointerDown={(e) => e.stopPropagation()}
      onChange={(e) => {
        const m = MODES.find((x) => x.id === e.target.value);
        if (m) onChange(m.mode, m.scale);
      }}
    >
      {MODES.map((m) => (
        <option key={m.id} value={m.id}>
          {m.label}
        </option>
      ))}
    </select>
  );
}
