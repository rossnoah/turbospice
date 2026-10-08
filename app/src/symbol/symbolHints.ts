/**
 * Mode-bar hints for the symbol editor: the schematic hints talk about wires,
 * parts and probing, which a symbol doesn't have. Pure module.
 */
import type { ModeInfo } from "../schematic/editor";
import { modeHint, type ModeHint } from "../schematic/modeHint";

export function symbolModeHint(m: ModeInfo, key: (command: string) => string, pendingWindow: boolean): ModeHint {
  const k = (cmd: string, label: string) => {
    const s = key(cmd);
    return s ? `${s} ${label}` : "";
  };
  const join = (...parts: string[]) => parts.filter(Boolean).join(" · ");
  switch (m.kind) {
    case "none":
      return {
        mode: "Select",
        hint: join(
          "Click a pin, shape or text to select it · drag to move it · right-click a pin or text to edit it, empty space for the symbol menu",
          k("sym.addPin", "add a pin"),
          "pins snap to the 16-unit grid",
        ),
        active: false,
      };
    case "place":
      if (m.place === "flag") return { mode: `Place pin ${m.placeName ?? ""}`.trim(), hint: "Click on the grid to place the pin (repeats with the next netlist position) · Esc or right-click to stop", active: true };
      if (m.place === "text")
        return pendingWindow
          ? { mode: "Place attribute window", hint: "Click where the attribute's value shows on placed parts · Esc to cancel", active: true }
          : { mode: "Place text", hint: "Click to place the text (drawn on every instance, never netlisted) · Esc to cancel", active: true };
      return modeHint(m, key);
    case "draw": {
      const base = modeHint(m, key);
      return { ...base, hint: `${base.hint} · hold Ctrl for off-grid points` };
    }
    default:
      return modeHint(m, key);
  }
}
