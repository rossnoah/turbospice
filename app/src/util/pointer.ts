/**
 * The last known mouse position in the window (client px), whatever element
 * it was over. A canvas only hears the pointer while it is over the canvas;
 * after a dialog closes, the mouse may already sit over the sheet without
 * having moved, and a part or directive that starts floating then should
 * appear under it, not where the canvas last saw the pointer.
 */
let last: { x: number; y: number } | null = null;
let installed = false;

function track(e: PointerEvent): void {
  last = { x: e.clientX, y: e.clientY };
}

/** Start tracking (idempotent; no-op outside a browser). */
export function trackPointer(): void {
  if (installed || typeof window === "undefined") return;
  installed = true;
  for (const t of ["pointermove", "pointerdown", "pointerup"] as const) window.addEventListener(t, track, { capture: true, passive: true });
}

export function lastPointer(): { x: number; y: number } | null {
  return last;
}
