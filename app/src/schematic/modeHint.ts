/**
 * The hint bar text for the schematic editor's current mode: what the mode
 * is called and what the mouse and keys do in it. Pure module.
 */
import type { ModeInfo } from "./editor";

export interface ModeHint {
  /** Short mode name for the badge ("Wire", "Place R"). */
  mode: string;
  /** What to do next. */
  hint: string;
  /** Whether a tool is active (vs. the default select/probe mode). */
  active: boolean;
}

/** `key(cmd)` returns the formatted shortcut for a command id, or "". */
export function modeHint(m: ModeInfo, key: (command: string) => string, probing = false): ModeHint {
  const k = (cmd: string, label: string) => {
    const s = key(cmd);
    return s ? `${s} ${label}` : "";
  };
  const join = (...parts: string[]) => parts.filter(Boolean).join(" · ");
  const xform = join(k("sch.rotate", "rotate"), k("sch.mirror", "mirror"));
  switch (m.kind) {
    case "none":
      return probing
        ? { mode: "Probe", hint: "Click a wire to plot its voltage, a part to plot its current (Alt: power) · drag between nets for a differential voltage · Esc clears", active: false }
        : { mode: "Select", hint: "Click a part to inspect it · drag it to move · right-click to edit · drag empty space to pan · scroll to zoom", active: false };
    case "wire":
      return {
        mode: "Wire",
        hint: m.started
          ? "Click to add a corner · click a pin or wire to finish · Ctrl for a diagonal · right-click or Esc to finish"
          : "Click to start a wire · click to add a corner · right-click or Esc to leave wire mode",
        active: true,
      };
    case "place": {
      const what = m.label.replace(/^Place /, "");
      // Comments and directives are placed once; parts, labels and taps repeat.
      if (m.place === "text") {
        const hint = m.placeThen
          ? join(`Click to place it and ${m.placeThen}`, xform, `Esc or right-click to cancel (no ${m.placeThen.replace(/^start (the )?/, "")})`)
          : join("Click to place", xform, "Esc or right-click to cancel");
        return { mode: `Place ${what}`, hint, active: true };
      }
      return { mode: `Place ${what}`, hint: join("Click to place (repeats)", xform, "Esc or right-click to stop"), active: true };
    }
    case "move":
    case "drag":
    case "duplicate": {
      const name = m.kind === "drag" ? "Drag" : m.kind === "move" ? "Move" : "Duplicate";
      return {
        mode: name,
        hint: m.floating
          ? join("Click to drop", xform, "Esc to cancel")
          : `Click an item or drag a box around items to ${name.toLowerCase()} · Esc to leave`,
        active: true,
      };
    }
    case "delete":
      return { mode: "Delete", hint: "Click an item or drag a box to delete · Esc to leave", active: true };
    case "zoomArea":
      return { mode: "Zoom", hint: "Drag a rectangle to zoom into · click to zoom in 2× · Esc to cancel", active: true };
    case "draw": {
      const shape = (m.shape ?? "line").toLowerCase();
      const pts = m.shape === "ARC" ? "four points (bounding box corners, then start and end)" : "two points";
      return { mode: `Draw ${shape}`, hint: m.started ? "Click to set the next point · Esc to cancel this shape" : `Click ${pts} · Esc to leave`, active: true };
    }
  }
}
