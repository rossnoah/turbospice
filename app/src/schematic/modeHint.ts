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

/** `key(cmd)` returns the formatted shortcut for a command id, or "". Hints are a few words; details live in tooltips and help. */
export function modeHint(m: ModeInfo, key: (command: string) => string, probing = false): ModeHint {
  const k = (cmd: string, label: string) => {
    const s = key(cmd);
    return s ? `${s} ${label}` : "";
  };
  const join = (...parts: string[]) => parts.filter(Boolean).join(" · ");
  const rotate = k("sch.rotate", "rotate");
  switch (m.kind) {
    case "none":
      return probing
        ? { mode: "Probe", hint: "Click a wire or part · Esc to exit", active: false }
        : { mode: "Select", hint: "Click: select · Drag: move · Right-click: menu", active: false };
    case "wire":
      return { mode: "Wire", hint: m.started ? "Click to add a corner · Esc to finish" : "Click to start · Esc to exit", active: true };
    case "place": {
      const what = m.label.replace(/^Place /, "");
      // Comments and directives are placed once; parts, labels and taps repeat.
      if (m.place === "text") {
        const hint = m.placeThen ? join(`Click to place it and ${m.placeThen}`, "Esc to cancel") : join("Click to place", rotate, "Esc to cancel");
        return { mode: `Place ${what}`, hint, active: true };
      }
      return { mode: `Place ${what}`, hint: join("Click to place", rotate, "Esc to stop"), active: true };
    }
    case "move":
    case "drag":
    case "duplicate": {
      const name = m.kind === "drag" ? "Drag" : m.kind === "move" ? "Move" : "Duplicate";
      return { mode: name, hint: m.floating ? join("Click to drop", rotate, "Esc to cancel") : "Click or box items · Esc to exit", active: true };
    }
    case "delete":
      return { mode: "Delete", hint: "Click or box items · Esc to exit", active: true };
    case "zoomArea":
      return { mode: "Zoom", hint: "Drag a rectangle · Esc to cancel", active: true };
    case "draw": {
      const shape = (m.shape ?? "line").toLowerCase();
      return { mode: `Draw ${shape}`, hint: m.started ? "Click the next point · Esc to cancel" : `Click ${m.shape === "ARC" ? "four" : "two"} points · Esc to exit`, active: true };
    }
  }
}
