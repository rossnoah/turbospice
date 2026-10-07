/**
 * Canvas view of a SchematicController. Handles sizing (high-DPI), painting
 * on demand, and mouse/wheel/pointer input. Command keys are dispatched by the
 * shell; only modifier state is tracked here (Ctrl = diagonal wire preview).
 */
import { useEffect, useRef, type JSX } from "react";
import { isMac } from "../commands/keymap";
import { settings } from "../settings/settings";
import type { SchematicController } from "./controller";
import type { PointerInput } from "./editor";
import { viewPrefs } from "./prefs";
import { renderScene } from "./render";
import { drawDiagnostics } from "./diagnosticsOverlay";
import { EmptyState, ModeBar, ZoomControls } from "./ViewChrome";
import { PART_DND } from "./dnd";
import "./schematic.css";

/** Our own probe cursors (SVG), hotspot at the tip. */
const svgCursor = (body: string, x: number, y: number, fallback: string) =>
  `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns='http://www.w3.org/2000/svg' width='24' height='24' viewBox='0 0 24 24'>${body}</svg>`)}") ${x} ${y}, ${fallback}`;

const PROBE_CURSORS = {
  // A test probe: red handle, steel tip at the lower left.
  voltage: svgCursor(
    "<path d='M2 22 L7 13' stroke='#1f2937' stroke-width='3.2' stroke-linecap='round'/><path d='M2 22 L7 13' stroke='#e5e7eb' stroke-width='1.6' stroke-linecap='round'/><path d='M7 13 L18 2 L22 6 L11 17 Z' fill='#ef4444' stroke='#1f2937' stroke-width='1.2'/>",
    2,
    22,
    "crosshair",
  ),
  // A clamp-on current probe: open jaw with an arrow through it.
  current: svgCursor(
    "<path d='M15 5 A8 8 0 1 0 19 14' fill='none' stroke='#1f2937' stroke-width='4'/><path d='M15 5 A8 8 0 1 0 19 14' fill='none' stroke='#f59e0b' stroke-width='2.2'/><path d='M3 12 H19 M15 8 L19 12 L15 16' fill='none' stroke='#1f2937' stroke-width='3'/><path d='M3 12 H19 M15 8 L19 12 L15 16' fill='none' stroke='#fef3c7' stroke-width='1.3'/>",
    11,
    12,
    "pointer",
  ),
  // Power: a thermometer.
  power: svgCursor(
    "<rect x='9' y='2' width='6' height='14' rx='3' fill='#f3f4f6' stroke='#1f2937' stroke-width='1.2'/><circle cx='12' cy='18' r='4.5' fill='#ef4444' stroke='#1f2937' stroke-width='1.2'/><rect x='11' y='7' width='2' height='10' fill='#ef4444'/>",
    12,
    18,
    "pointer",
  ),
} as const;

export function SchematicView(props: { doc: SchematicController }): JSX.Element {
  const { doc } = props;
  const wrapRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current!;
    const wrap = wrapRef.current!;
    const ctx = canvas.getContext("2d")!;
    doc.canvas = canvas;
    let size = { w: 0, h: 0, dpr: 1 };
    let frame = 0;
    let panning = false;
    const cursorFor = () => {
      if (panning) return "grabbing";
      const k = doc.editor.modeKind;
      const probe = doc.editor.probeCursor();
      if (probe) return PROBE_CURSORS[probe];
      if (k === "none") return "default";
      if (k === "move" || k === "drag" || k === "duplicate") return doc.editor.hasFloat() ? "move" : "crosshair";
      return "crosshair";
    };

    const paint = () => {
      frame = 0;
      if (size.w === 0 || size.h === 0) return;
      const t0 = performance.now();
      const scene = doc.displayScene();
      const prefs = viewPrefs.get();
      renderScene(ctx, size, scene, doc.view, doc.editor.overlay(), {
        grid: settings.get().showGrid,
        unconnPins: prefs.unconnPins,
        anchors: prefs.anchors,
        sheet: doc.kind === "schematic" ? doc.sheetRect() : null,
      });
      drawDiagnostics(ctx, size, doc);
      const dt = performance.now() - t0;
      if (dt > 50) console.debug(`schematic paint ${dt.toFixed(1)} ms`);
      canvas.style.cursor = cursorFor();
    };
    const request = () => {
      if (!frame) frame = requestAnimationFrame(paint);
    };

    const resize = () => {
      const r = wrap.getBoundingClientRect();
      const dpr = window.devicePixelRatio || 1;
      size = { w: Math.max(1, Math.floor(r.width)), h: Math.max(1, Math.floor(r.height)), dpr };
      canvas.width = Math.round(size.w * dpr);
      canvas.height = Math.round(size.h * dpr);
      canvas.style.width = `${size.w}px`;
      canvas.style.height = `${size.h}px`;
      doc.setViewport(size.w, size.h);
      paint();
    };
    const ro = new ResizeObserver(resize);
    ro.observe(wrap);
    resize();

    const input = (e: PointerEvent | MouseEvent | WheelEvent): PointerInput => {
      const r = canvas.getBoundingClientRect();
      const sx = e.clientX - r.left;
      const sy = e.clientY - r.top;
      return {
        world: doc.toWorld(sx, sy),
        screen: { x: sx, y: sy },
        button: e.button,
        primary: isMac ? e.metaKey : e.ctrlKey,
        shift: e.shiftKey,
        alt: e.altKey,
      };
    };

    const onDown = (e: PointerEvent) => {
      // macOS Ctrl+click is a right click; it arrives as a contextmenu event.
      if (e.button === 2 || (isMac && e.button === 0 && e.ctrlKey)) return;
      canvas.focus({ preventScroll: true });
      canvas.setPointerCapture(e.pointerId);
      if (e.button === 1) e.preventDefault();
      panning = e.button === 1;
      doc.editor.pointerDown(input(e));
    };
    const onMove = (e: PointerEvent) => {
      const i = input(e);
      doc.editor.pointerMove(i);
      doc.diagnostics.hoverAt(e.buttons ? null : i.screen);
      if (!e.buttons) doc.hoverOp(i.world);
    };
    const onUp = (e: PointerEvent) => {
      if (canvas.hasPointerCapture(e.pointerId)) canvas.releasePointerCapture(e.pointerId);
      panning = false;
      if (e.button === 2) return;
      doc.editor.pointerUp(input(e));
    };
    const onDbl = (e: MouseEvent) => doc.editor.doubleClick(input(e));
    const onContext = (e: MouseEvent) => {
      e.preventDefault();
      const i = input(e);
      // Ctrl+right-click (Cmd on macOS) opens the full attribute table.
      i.primary = e.metaKey || (e.ctrlKey && e.button === 2);
      doc.editor.contextMenu(i);
    };
    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      const i = input(e);
      const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? 400 : 1;
      const dx = e.deltaX * unit;
      const dy = e.deltaY * unit;
      if (e.ctrlKey || e.metaKey) {
        doc.zoomAt(i.screen, Math.exp(-dy * 0.01), true);
      } else if (e.shiftKey) {
        doc.panBy(-(dx || dy), 0);
      } else if (Math.abs(dx) > Math.abs(dy)) {
        doc.panBy(-dx, -dy);
      } else {
        doc.zoomAt(i.screen, Math.exp(-dy * 0.0015), true);
      }
      doc.editor.pointerMove(i);
    };
    const onLeave = () => {
      doc.editor.pointerLeave();
      doc.diagnostics.hoverAt(null);
    };
    const onKey = (e: KeyboardEvent) => {
      doc.editor.setPrimaryHeld(isMac ? e.metaKey : e.ctrlKey);
      doc.editor.setAltHeld(e.altKey);
    };

    const onDragOver = (e: DragEvent) => {
      if (e.dataTransfer?.types.includes(PART_DND)) {
        e.preventDefault();
        e.dataTransfer.dropEffect = "copy";
      }
    };
    const onDrop = (e: DragEvent) => {
      const name = e.dataTransfer?.getData(PART_DND);
      if (!name) return;
      e.preventDefault();
      const i = input(e);
      void (async () => {
        canvas.focus({ preventScroll: true });
        await doc.editor.startPlaceSymbol(name);
        doc.editor.pointerMove(i);
        doc.editor.pointerDown({ ...i, button: 0 });
        doc.editor.pointerUp({ ...i, button: 0 });
        doc.editor.reset();
      })();
    };
    canvas.addEventListener("dragover", onDragOver);
    canvas.addEventListener("drop", onDrop);
    canvas.addEventListener("pointerdown", onDown);
    canvas.addEventListener("pointermove", onMove);
    canvas.addEventListener("pointerup", onUp);
    canvas.addEventListener("pointercancel", onUp);
    canvas.addEventListener("dblclick", onDbl);
    canvas.addEventListener("contextmenu", onContext);
    canvas.addEventListener("wheel", onWheel, { passive: false });
    canvas.addEventListener("pointerleave", onLeave);
    window.addEventListener("keydown", onKey);
    window.addEventListener("keyup", onKey);
    const unsub = doc.repaintRequested.subscribe(request);
    const unsub2 = doc.changed.subscribe(request);
    const mq = matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
    mq.addEventListener?.("change", resize);

    return () => {
      ro.disconnect();
      unsub();
      unsub2();
      mq.removeEventListener?.("change", resize);
      canvas.removeEventListener("dragover", onDragOver);
      canvas.removeEventListener("drop", onDrop);
      canvas.removeEventListener("pointerdown", onDown);
      canvas.removeEventListener("pointermove", onMove);
      canvas.removeEventListener("pointerup", onUp);
      canvas.removeEventListener("pointercancel", onUp);
      canvas.removeEventListener("dblclick", onDbl);
      canvas.removeEventListener("contextmenu", onContext);
      canvas.removeEventListener("wheel", onWheel);
      canvas.removeEventListener("pointerleave", onLeave);
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("keyup", onKey);
      if (frame) cancelAnimationFrame(frame);
      if (doc.canvas === canvas) doc.canvas = null;
    };
  }, [doc]);

  return (
    <div className="sch-host">
      <ModeBar doc={doc} />
      <div ref={wrapRef} className="sch-view">
        <canvas ref={canvasRef} className="sch-canvas" tabIndex={0} aria-label={`Schematic ${doc.title()}`} />
        {doc.kind === "schematic" && <EmptyState doc={doc} />}
        <ZoomControls doc={doc} />
      </div>
    </div>
  );
}
