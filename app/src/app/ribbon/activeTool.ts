/**
 * Which ribbon command corresponds to the editor's current mode, so the
 * active tool is highlighted (Wire lit while drawing wires, Resistor while
 * placing one…). Pure module.
 */
import type { ModeInfo } from "../../schematic/editor";

const SYMBOL_CMDS: Record<string, string> = {
  res: "resistor",
  cap: "capacitor",
  ind: "inductor",
  diode: "diode",
  voltage: "voltage",
  current: "current",
};

const SHAPE_CMDS: Record<string, string> = { LINE: "drawLine", RECTANGLE: "drawRect", CIRCLE: "drawCircle", ARC: "drawArc" };

/** `prefix` is "sch" or "sym". Returns the command id of the active tool, or null in the default mode. */
export function activeToolCommand(m: ModeInfo, prefix: "sch" | "sym" = "sch"): string | null {
  switch (m.kind) {
    case "none":
      return null;
    case "wire":
      return "sch.wire";
    case "move":
    case "drag":
    case "duplicate":
    case "delete":
    case "zoomArea":
      return `${prefix}.${m.kind}`;
    case "draw":
      return m.shape ? `${prefix}.${SHAPE_CMDS[m.shape]}` : null;
    case "place": {
      if (m.place === "flag") return m.placeName === "0" ? "sch.ground" : m.placeName === "COM" ? "sch.com" : "sch.netname";
      if (m.place === "dataflag") return "sch.opLabel";
      if (m.place === "text") return m.placeName === "directive" ? "sch.directive" : "sch.comment";
      const bare = (m.placeName ?? "").split(/[\\/]+/).pop()?.toLowerCase() ?? "";
      return SYMBOL_CMDS[bare] ? `sch.${SYMBOL_CMDS[bare]}` : "sch.component";
    }
  }
}
