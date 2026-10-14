/**
 * Canvas view of a SchematicController. Handles sizing (high-DPI), painting
 * on demand, and mouse/wheel/pointer input. Command keys are dispatched by the
 * shell; only modifier state is tracked here (Ctrl = diagonal wire preview).
 * Also hosts the per-mode cursors, the hover highlight, auto-scroll at the
 * edges, the find bar and the in-place attribute editor.
 */
import { useEffect, useRef, useState, type JSX } from "react";
import { isMac } from "../commands/keymap";
import { settings } from "../settings/settings";
import { hideTip, showTipAt } from "../ui/tooltip";
import { attachTouchGestures, isTouch } from "../ui/touchGestures";
import { useStore } from "../util/store";
import type { SchematicController } from "./controller";
import type { PointerInput } from "./editor";
import { FindBar } from "./findBar";
import { isFreePin } from "./hit";
import { drawHitOverlay } from "./hitOverlay";
import { viewPrefs } from "./prefs";
import { wireCurrent } from "./probe";
import { renderScene } from "./render";
import { drawDiagnostics } from "./diagnosticsOverlay";
import { ZoomControls } from "./ViewChrome";
import { PART_DND } from "./dnd";
import "./schematic.css";
import "./edit.css";

/** Our own cursors (SVG), hotspot given. */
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

/** Mode cursors (P2-12), our own drawings. */
const MODE_CURSORS = {
  // A pencil: wire drawing, and over a free pin (a click starts a wire there).
  pencil: svgCursor(
    "<path d='M3 21 L4.5 15.5 L16 4 L20 8 L8.5 19.5 Z' fill='#fbbf24' stroke='#1f2937' stroke-width='1.3' stroke-linejoin='round'/><path d='M16 4 L20 8' stroke='#1f2937' stroke-width='1.3'/><path d='M3 21 L4.5 15.5 L8.5 19.5 Z' fill='#f5deb3' stroke='#1f2937' stroke-width='1.1'/><path d='M14 6 L18 10' stroke='#ef4444' stroke-width='2'/>",
    3,
    21,
    "crosshair",
  ),
  // Scissors: delete mode.
  scissors: svgCursor(
    "<circle cx='6' cy='18' r='3' fill='#fff' stroke='#d13438' stroke-width='1.8'/><circle cx='18' cy='18' r='3' fill='#fff' stroke='#d13438' stroke-width='1.8'/><path d='M8 16 L17 3 M16 16 L7 3' stroke='#1f2937' stroke-width='1.8' stroke-linecap='round'/>",
    12,
    9,
    "crosshair",
  ),
  // Two sheets: duplicate mode.
  copy: svgCursor(
    "<path d='M2 2 L2 16 L6 12 L9 18 L11 17 L8 11 L13 11 Z' fill='#fff' stroke='#1f2937' stroke-width='1.2' stroke-linejoin='round'/><rect x='13' y='13' width='9' height='9' rx='1' fill='#2b7cd3' stroke='#1f2937'/><path d='M17.5 15 V20 M15 17.5 H20' stroke='#fff' stroke-width='1.6'/>",
    2,
    2,
    "copy",
  ),
  // A hand: picking items to move or stretch.
  grab: svgCursor(
    "<path d='M7 11 V5.5 a1.5 1.5 0 0 1 3 0 V10 V4 a1.5 1.5 0 0 1 3 0 V10 V5 a1.5 1.5 0 0 1 3 0 V11 V8 a1.5 1.5 0 0 1 3 0 V14 c0 4 -2.5 7 -6.5 7 h-1 c-3 0 -4.5 -1.5 -6 -4 L3.5 12.5 a1.6 1.6 0 0 1 2.6 -1.8 Z' fill='#fff' stroke='#1f2937' stroke-width='1.2' stroke-linejoin='round'/>",
    11,
    6,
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
    let lastScreen: { x: number; y: number } | null = null;
    let lastInput: PointerInput | null = null;
    let scrollTimer = 0;
    const cursorFor = () => {
      if (panning) return "grabbing";
      const ed = doc.editor;
      const k = ed.modeKind;
      const probe = ed.probeCursor();
      if (probe) return PROBE_CURSORS[probe];
      const style = viewPrefs.get().cursorStyle;
      const cross = style === "arrow" ? "default" : "crosshair";
      if (k === "none") {
        if (ed.hasFloat()) return "move";
        const h = ed.hoverHit();
        if (h?.part === "attr") return "text";
        if (h?.part === "pin" && h.pin !== undefined && isFreePin(doc.scene(), h.id, h.pin)) return MODE_CURSORS.pencil;
        if (h?.part === "end" || h?.part === "junction") return "move";
        return "default";
      }
      if (k === "wire") return style === "arrow" ? "default" : MODE_CURSORS.pencil;
      if (k === "delete") return MODE_CURSORS.scissors;
      if (k === "duplicate") return ed.hasFloat() ? "move" : MODE_CURSORS.copy;
      if (k === "move" || k === "drag") return ed.hasFloat() ? "move" : MODE_CURSORS.grab;
      if (k === "zoomArea") return "zoom-in";
      return cross;
    };

    const paint = () => {
      frame = 0;
      if (size.w <= 1 || size.h <= 1) return;
      const t0 = performance.now();
      const scene = doc.displayScene();
      const prefs = viewPrefs.get();
      renderScene(ctx, size, scene, doc.view, doc.editor.overlay(), {
        grid: settings.get().showGrid,
        unconnPins: prefs.unconnPins,
        anchors: prefs.anchors,
        sheet: doc.kind === "schematic" ? doc.sheetRect() : null,
      });
      const ed = doc.editor;
      const pt = ed.probeHoverTarget();
      const nets = pt?.kind === "net" && pt.wireId && ed.altIsHeld() ? doc.probeNets() : null;
      const arrow = nets && pt?.kind === "net" && pt.wireId ? wireCurrent(doc.schematic, doc.scene(), nets, pt.wireId, pt.at) : null;
      drawHitOverlay(ctx, size, {
        scene: doc.scene(),
        view: doc.view,
        hover: ed.hasFloat() || pt ? null : ed.hoverHit(),
        crosshair: prefs.cursorStyle === "fullCrosshair" && ed.modeKind !== "none" ? ed.cursorPoint() : null,
        currentArrow: arrow,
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
      const w = Math.max(1, Math.floor(r.width));
      const h = Math.max(1, Math.floor(r.height));
      if (w === size.w && h === size.h && dpr === size.dpr && canvas.width === Math.round(w * dpr)) {
        request();
        return;
      }
      size = { w, h, dpr };
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
      canvas.style.width = `${w}px`;
      canvas.style.height = `${h}px`;
      doc.setViewport(w, h);
      // Paint now (no blank frame), and again next frame once layout has settled (P2-61).
      paint();
      request();
    };
    const ro = new ResizeObserver(resize);
    ro.observe(wrap);
    resize();
    // A tab that becomes visible again (display:none → shown) may report its
    // new size late: re-measure and paint when it scrolls into view.
    const io = typeof IntersectionObserver !== "undefined" ? new IntersectionObserver((es) => es.some((e) => e.isIntersecting) && resize()) : null;
    io?.observe(wrap);
    const raf = requestAnimationFrame(resize);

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

    // ---- auto-scroll at the edges while carrying or drawing (P2-11)
    const EDGE = 28;
    const autoScrollTick = () => {
      scrollTimer = 0;
      if (!lastScreen || !lastInput || !viewPrefs.get().autoScroll || !doc.editor.wantsAutoScroll()) return;
      const { x, y } = lastScreen;
      const vx = x < EDGE ? EDGE - x : x > size.w - EDGE ? -(x - (size.w - EDGE)) : 0;
      const vy = y < EDGE ? EDGE - y : y > size.h - EDGE ? -(y - (size.h - EDGE)) : 0;
      if (!vx && !vy) return;
      const k = 0.35;
      doc.panBy(Math.round(vx * k), Math.round(vy * k));
      const i = { ...lastInput, world: doc.toWorld(x, y) };
      lastInput = i;
      doc.editor.pointerMove(i);
      scrollTimer = window.setTimeout(autoScrollTick, 30);
    };
    const maybeAutoScroll = () => {
      if (!scrollTimer) scrollTimer = window.setTimeout(autoScrollTick, 120);
    };

    // A problem marker's message or a net's .op value shows as a tooltip by the cursor.
    let tipText = "";
    const hoverTip = (text: string, at?: { clientX: number; clientY: number }) => {
      if (text === tipText) return;
      tipText = text;
      if (text && at) showTipAt(at.clientX, at.clientY, { title: text });
      else hideTip();
    };

    // ---- touch: the gesture layer feeds the same handlers, and pinches, long-presses and double-taps.
    let touchAt = 0;
    const touched = (e: Event) => {
      if (isTouch(e as PointerEvent)) touchAt = performance.now();
      return performance.now() - touchAt < 800;
    };
    const touchInput = (e: PointerEvent): PointerInput => ({ ...input(e), touch: true });
    const detachTouch = attachTouchGestures(canvas, {
      down: (e) => {
        hoverTip("");
        canvas.focus({ preventScroll: true });
        doc.editor.pointerDown(touchInput(e));
      },
      move: (e) => {
        const i = touchInput(e);
        lastScreen = i.screen;
        lastInput = i;
        doc.editor.pointerMove(i);
        maybeAutoScroll();
      },
      up: (e) => doc.editor.pointerUp(touchInput(e)),
      cancel: () => doc.editor.cancelPress(),
      pinch: (c, k, dx, dy) => {
        doc.zoomAt(c, k, true);
        doc.panBy(dx, dy);
      },
      longPress: (at) => {
        const r = canvas.getBoundingClientRect();
        const sx = at.clientX - r.left;
        const sy = at.clientY - r.top;
        const i: PointerInput = { world: doc.toWorld(sx, sy), screen: { x: sx, y: sy }, button: 2, primary: false, shift: false, alt: false, touch: true };
        doc.contextMenuAt(i, { x: at.clientX, y: at.clientY }, true);
      },
      doubleTap: (e) => doc.editor.doubleClick(touchInput(e)),
    });

    const onDown = (e: PointerEvent) => {
      if (touched(e)) return;
      hoverTip("");
      // macOS Ctrl+click is a right click; it arrives as a contextmenu event.
      if (e.button === 2 || (isMac && e.button === 0 && e.ctrlKey)) return;
      canvas.focus({ preventScroll: true });
      canvas.setPointerCapture(e.pointerId);
      if (e.button === 1) e.preventDefault();
      panning = e.button === 1;
      doc.editor.pointerDown(input(e));
    };
    const onMove = (e: PointerEvent) => {
      if (isTouch(e)) return;
      const i = input(e);
      lastScreen = i.screen;
      lastInput = i;
      doc.editor.pointerMove(i);
      doc.diagnostics.hoverAt(e.buttons ? null : i.screen);
      if (!e.buttons) doc.hoverOp(i.world);
      hoverTip(e.buttons ? "" : doc.hoverInfo(), e);
      maybeAutoScroll();
    };
    const onUp = (e: PointerEvent) => {
      if (isTouch(e)) return;
      if (canvas.hasPointerCapture(e.pointerId)) canvas.releasePointerCapture(e.pointerId);
      panning = false;
      if (e.button === 2) return;
      doc.editor.pointerUp(input(e));
    };
    const onDbl = (e: MouseEvent) => {
      if (!touched(e)) doc.editor.doubleClick(input(e));
    };
    const onContext = (e: MouseEvent) => {
      e.preventDefault();
      // A long press is handled by the gesture layer (Android also sends this event for it).
      if (touched(e)) return;
      const i = input(e);
      // Ctrl+right-click (Cmd on macOS) opens the full attribute table; Shift always shows the menu.
      i.primary = e.metaKey || (e.ctrlKey && e.button === 2);
      doc.contextMenuAt(i, { x: e.clientX, y: e.clientY }, e.shiftKey);
    };
    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      const i = input(e);
      const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? 400 : 1;
      const dx = e.deltaX * unit;
      const rev = viewPrefs.get().reverseWheel ? -1 : 1;
      const dy = e.deltaY * unit;
      if (e.ctrlKey || e.metaKey) {
        doc.zoomAt(i.screen, Math.exp(-dy * 0.01 * rev), true);
      } else if (e.shiftKey) {
        doc.panBy(-(dx || dy), 0);
      } else if (Math.abs(dx) > Math.abs(dy)) {
        doc.panBy(-dx, -dy);
      } else {
        doc.zoomAt(i.screen, Math.exp(-dy * 0.0015 * rev), true);
      }
      doc.editor.pointerMove(i);
    };
    const onLeave = (e: PointerEvent) => {
      if (isTouch(e)) return;
      doc.editor.pointerLeave();
      doc.diagnostics.hoverAt(null);
      hoverTip("");
    };
    const onKey = (e: KeyboardEvent) => {
      doc.editor.setPrimaryHeld(isMac ? e.metaKey : e.ctrlKey);
      doc.editor.setAltHeld(e.altKey);
      // macOS: the physical Ctrl+R / Ctrl+E (LTspice's keys) still rotate and mirror what floats (P2-17).
      if (e.type === "keydown" && isMac && e.ctrlKey && !e.metaKey && !e.altKey && document.activeElement === canvas && doc.editor.hasFloat()) {
        const k = e.key.toLowerCase();
        if (k === "r" || k === "e") {
          e.preventDefault();
          e.stopPropagation();
          if (k === "r") doc.editor.rotate();
          else doc.editor.mirror();
        }
      }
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
    window.addEventListener("keydown", onKey, true);
    window.addEventListener("keyup", onKey, true);
    const unsub = doc.repaintRequested.subscribe(request);
    const unsub2 = doc.changed.subscribe(request);
    const mq = matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
    mq.addEventListener?.("change", resize);

    return () => {
      detachTouch();
      ro.disconnect();
      io?.disconnect();
      cancelAnimationFrame(raf);
      if (scrollTimer) clearTimeout(scrollTimer);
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
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("keyup", onKey, true);
      if (frame) cancelAnimationFrame(frame);
      if (tipText) hideTip();
      if (doc.canvas === canvas) doc.canvas = null;
    };
  }, [doc]);

  return (
    <div className="sch-host">
      <div ref={wrapRef} className="sch-view">
        <canvas ref={canvasRef} className="sch-canvas" tabIndex={0} aria-label={`Schematic ${doc.title()}`} />
        <FindBar doc={doc} />
        <InlineAttrEditor doc={doc} />
        <ZoomControls doc={doc} />
      </div>
    </div>
  );
}

/** Double-click on attribute text: edit it right there (P2-20). Enter commits, Esc cancels. */
function InlineAttrEditor({ doc }: { doc: SchematicController }): JSX.Element | null {
  const ed = useStore(doc.inlineEdit);
  const [value, setValue] = useState("");
  const [forId, setForId] = useState<string | null>(null);
  const ref = useRef<HTMLInputElement>(null);
  const key = ed ? `${ed.symId}:${ed.attrId}` : null;
  if (key !== forId) {
    setForId(key);
    setValue(ed?.value ?? "");
  }
  useEffect(() => {
    if (key) {
      ref.current?.focus();
      ref.current?.select();
    }
  }, [key]);
  if (!ed) return null;
  const v = doc.view;
  const left = ed.box.x0 * v.scale + v.ox - 4;
  const top = ed.box.y0 * v.scale + v.oy - 3;
  const h = Math.max(20, (ed.box.y1 - ed.box.y0) * v.scale + 6);
  const w = Math.max(90, (ed.box.x1 - ed.box.x0) * v.scale + 40);
  return (
    <input
      ref={ref}
      className="sch-inline-edit"
      style={{ left, top, width: w, height: h, fontSize: Math.max(11, h * 0.62) }}
      value={value}
      aria-label={`Edit ${ed.key}`}
      spellCheck={false}
      onChange={(e) => setValue(e.target.value)}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Enter") {
          e.preventDefault();
          doc.commitInlineEdit(value);
        } else if (e.key === "Escape") {
          e.preventDefault();
          doc.cancelInlineEdit();
        }
      }}
      onBlur={() => doc.inlineEdit.get() && doc.commitInlineEdit(value)}
    />
  );
}
