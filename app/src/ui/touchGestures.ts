/**
 * Touch gestures for a canvas: turns the raw touch pointer stream into what
 * the mouse code already understands, plus the gestures a mouse doesn't have.
 *
 * - One finger: held back until it either lifts (a tap: down + up) or moves
 *   past a few pixels (a drag: down + moves + up), so a second finger can
 *   still turn it into a pinch without the first having done anything.
 * - Two fingers: pinch to zoom about their midpoint, and pan as they move.
 *   A drag already under way is cancelled first.
 * - Long press (no movement): `longPress`, the right-click menu.
 * - Two taps close together: `doubleTap`, after the first tap went through.
 *
 * Mouse and pen events are left alone (`isTouch` tells the mouse handlers
 * to skip touch events). Pure DOM, no React.
 */

export interface TouchGestureHandlers {
  /** A finger went down and became a drag or a tap: the original down event. */
  down(e: PointerEvent): void;
  move(e: PointerEvent): void;
  up(e: PointerEvent): void;
  /** A forwarded drag turned into a pinch: abandon it without committing. */
  cancel(): void;
  /** Incremental pinch: zoom by `scale` about `center` (element coordinates), then pan by `dx, dy`. */
  pinch(center: { x: number; y: number }, scale: number, dx: number, dy: number): void;
  /** Two fingers lifted after a pinch. */
  pinchEnd?(): void;
  longPress(at: { clientX: number; clientY: number }): void;
  doubleTap(e: PointerEvent): void;
}

/** Movement (CSS px) before a touch counts as a drag. */
export const TOUCH_SLOP = 8;
const LONG_PRESS_MS = 480;
const DOUBLE_TAP_MS = 320;
const DOUBLE_TAP_PX = 28;

/** Drop the click the browser sends right after a touch ends. */
function swallowNextClick(): void {
  const stop = (ev: Event) => {
    ev.preventDefault();
    ev.stopPropagation();
    off();
  };
  const off = () => {
    window.removeEventListener("click", stop, true);
    clearTimeout(t);
  };
  window.addEventListener("click", stop, true);
  const t = setTimeout(off, 400);
}

export function isTouch(e: PointerEvent | MouseEvent): boolean {
  return "pointerType" in e && (e as PointerEvent).pointerType === "touch";
}

/** Attach gesture handling to `el`; returns the detach function. */
export function attachTouchGestures(el: HTMLElement, h: TouchGestureHandlers): () => void {
  const pts = new Map<number, { x: number; y: number }>();
  let phase: "idle" | "pending" | "drag" | "pinch" | "spent" = "idle";
  let start: PointerEvent | null = null;
  let timer = 0;
  let lastTap: { t: number; x: number; y: number } | null = null;
  let prev: { cx: number; cy: number; d: number } | null = null;

  const clearTimer = () => {
    if (timer) clearTimeout(timer);
    timer = 0;
  };
  const twoFinger = () => {
    const [a, b] = [...pts.values()];
    const r = el.getBoundingClientRect();
    return { cx: (a.x + b.x) / 2 - r.left, cy: (a.y + b.y) / 2 - r.top, d: Math.max(1, Math.hypot(a.x - b.x, a.y - b.y)) };
  };

  const onDown = (e: PointerEvent) => {
    if (!isTouch(e)) return;
    e.preventDefault();
    pts.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (pts.size === 1) {
      phase = "pending";
      start = e;
      clearTimer();
      timer = window.setTimeout(() => {
        timer = 0;
        if (phase !== "pending" || !start) return;
        phase = "spent";
        lastTap = null;
        navigator.vibrate?.(8);
        h.longPress({ clientX: start.clientX, clientY: start.clientY });
      }, LONG_PRESS_MS);
    } else if (pts.size === 2) {
      clearTimer();
      if (phase === "drag") h.cancel();
      phase = "pinch";
      lastTap = null;
      prev = twoFinger();
    }
  };

  const onMove = (e: PointerEvent) => {
    if (!isTouch(e) || !pts.has(e.pointerId)) return;
    pts.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (phase === "pending" && start) {
      if (Math.hypot(e.clientX - start.clientX, e.clientY - start.clientY) <= TOUCH_SLOP) return;
      clearTimer();
      phase = "drag";
      h.down(start);
      h.move(e);
    } else if (phase === "drag") h.move(e);
    else if (phase === "pinch" && pts.size >= 2 && prev) {
      const cur = twoFinger();
      h.pinch({ x: cur.cx, y: cur.cy }, cur.d / prev.d, cur.cx - prev.cx, cur.cy - prev.cy);
      prev = cur;
    }
  };

  const finish = (e: PointerEvent, cancelled: boolean) => {
    if (!isTouch(e) || !pts.has(e.pointerId)) return;
    pts.delete(e.pointerId);
    clearTimer();
    // The menu a long press opened is now under the finger: the click its lift makes must not choose from it.
    if (phase === "spent") swallowNextClick();
    if (phase === "pending" && start && !cancelled) {
      const now = performance.now();
      if (lastTap && now - lastTap.t < DOUBLE_TAP_MS && Math.hypot(e.clientX - lastTap.x, e.clientY - lastTap.y) < DOUBLE_TAP_PX) {
        lastTap = null;
        h.doubleTap(e);
      } else {
        h.down(start);
        h.up(e);
        lastTap = { t: now, x: e.clientX, y: e.clientY };
      }
    } else if (phase === "drag") {
      if (cancelled) h.cancel();
      else h.up(e);
    }
    if (phase === "pinch") {
      if (pts.size === 0) h.pinchEnd?.();
      else return; // the other finger is still down: stay in the pinch until it lifts
    }
    if (pts.size === 0) {
      phase = "idle";
      start = null;
      prev = null;
    }
  };
  const onUp = (e: PointerEvent) => finish(e, false);
  const onCancel = (e: PointerEvent) => finish(e, true);
  // iOS Safari's own pinch (page zoom) would fight ours.
  const stopGesture = (e: Event) => e.preventDefault();

  el.addEventListener("pointerdown", onDown);
  el.addEventListener("pointermove", onMove);
  el.addEventListener("pointerup", onUp);
  el.addEventListener("pointercancel", onCancel);
  el.addEventListener("gesturestart", stopGesture);
  return () => {
    clearTimer();
    el.removeEventListener("pointerdown", onDown);
    el.removeEventListener("pointermove", onMove);
    el.removeEventListener("pointerup", onUp);
    el.removeEventListener("pointercancel", onCancel);
    el.removeEventListener("gesturestart", stopGesture);
  };
}
