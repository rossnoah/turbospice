/**
 * Command definitions for every `sch.*` id in commands/presets.ts (plus
 * sch.configureAnalysis). The shell maps keys, menus and toolbar buttons to
 * these ids; each acts on the active schematic.
 */
import {
  ArrowLeftRight,
  Anchor,
  Circle,
  Copy,
  Cpu,
  Grid3x3,
  Maximize,
  Minus,
  Move,
  Redo2,
  Repeat,
  RotateCw,
  Rainbow,
  Spline,
  Square,
  SquareDashed,
  StretchHorizontal,
  Tag,
  Trash,
  Type,
  Undo2,
  ZoomIn,
  ZoomOut,
  Zap,
  Activity,
  ArrowDownToLine,
  Settings2,
  TextCursorInput,
  BatteryMedium,
  CircleDot,
  Waypoints,
  TriangleAlert,
  type LucideIcon,
} from "lucide-react";
import { executeCommand, type CommandDef } from "../commands/registry";
import { settings, updateSettings } from "../settings/settings";
import { notify } from "../ui/toast";
import type { SchematicController } from "./controller";
import { problemsPanelOpen, toggleProblemsPanel } from "./liveDiagnostics";
import { toggleViewPref, viewPrefs } from "./prefs";

export function schematicCommands(getActive: () => SchematicController | null): CommandDef[] {
  const enabled = () => getActive() !== null;
  const cmd = (
    id: string,
    title: string,
    category: string,
    run: (c: SchematicController) => void | Promise<void>,
    extra: Partial<Omit<CommandDef, "id" | "title" | "category" | "run" | "context">> & { icon?: LucideIcon } = {},
  ): CommandDef => ({
    id,
    title,
    category,
    context: "schematic",
    enabled,
    ...extra,
    run: () => {
      const c = getActive();
      if (c) return run(c);
    },
  });
  const place = (id: string, title: string, sym: string, icon: LucideIcon, keywords?: string) =>
    cmd(id, title, "Place", (c) => c.placeSymbol(sym), { icon, keywords });

  return [
    // ---- Simulate
    cmd("sch.configureAnalysis", "Configure Analysis…", "Simulate", (c) => c.configureAnalysis(), {
      icon: Settings2,
      keywords: "tran ac dc op noise simulation command",
    }),
    cmd("sch.step", "Parameter Sweep (.step)…", "Simulate", (c) => c.editStep(), {
      icon: Repeat,
      keywords: "step sweep param temperature list",
    }),
    cmd("sch.opLabel", "Place .op Data Label", "Place", (c) => c.placeOpLabel(), {
      icon: Tag,
      keywords: "operating point value dataflag annotate",
    }),
    // Clear Waveforms / Reset T=0 lives with the simulation commands (sim.clearWaveforms).
    cmd("sch.resetT0", "Reset T=0", "Simulate", () => void executeCommand("sim.clearWaveforms")),

    // ---- View
    cmd("sch.zoomArea", "Zoom to Rectangle", "View", (c) => c.editor.startZoomArea(), { icon: ZoomIn }),
    cmd("sch.zoomBack", "Zoom Back", "View", (c) => c.zoomBack(), { icon: ZoomOut, enabled: () => !!getActive()?.canZoomBack() }),
    cmd("sch.zoomFit", "Zoom to Fit", "View", (c) => c.userZoomFit(), { icon: Maximize, keywords: "fit all extents" }),
    cmd("sch.grid", "Show Grid", "View", () => updateSettings({ showGrid: !settings.get().showGrid }), {
      icon: Grid3x3,
      checked: () => settings.get().showGrid,
    }),
    cmd("sch.unconnPins", "Mark Unconnected Pins", "View", () => toggleViewPref("unconnPins"), {
      icon: SquareDashed,
      checked: () => viewPrefs.get().unconnPins,
    }),
    cmd("sch.problems", "Show Problems", "View", () => toggleProblemsPanel(), {
      icon: TriangleAlert,
      keywords: "diagnostics errors warnings check lint",
      checked: () => problemsPanelOpen.get(),
    }),
    cmd("sch.anchors", "Mark Text Anchors", "View", () => toggleViewPref("anchors"), {
      icon: Anchor,
      checked: () => viewPrefs.get().anchors,
    }),

    // ---- Draw / place
    cmd("sch.wire", "Draw Wire", "Draw", (c) => c.editor.startWire(), { icon: Spline, keywords: "connect net" }),
    cmd("sch.ground", "Place Ground", "Place", (c) => c.editor.startPlaceFlag("0"), { icon: ArrowDownToLine, keywords: "gnd 0" }),
    cmd("sch.com", "Place COM", "Place", (c) => c.editor.startPlaceFlag("COM"), { icon: ArrowDownToLine, keywords: "common" }),
    cmd("sch.netname", "Label Net…", "Place", (c) => c.placeNetLabel(), { icon: Tag, keywords: "net name flag port label" }),
    place("sch.resistor", "Place Resistor", "res", Zap, "res r"),
    place("sch.capacitor", "Place Capacitor", "cap", BatteryMedium, "cap c"),
    place("sch.inductor", "Place Inductor", "ind", Activity, "ind l coil"),
    place("sch.diode", "Place Diode", "diode", Waypoints, "d"),
    place("sch.voltage", "Place Voltage Source", "voltage", CircleDot, "v source"),
    place("sch.current", "Place Current Source", "current", Circle, "i source"),
    cmd("sch.component", "Place Component…", "Place", (c) => c.placeComponent(), { icon: Cpu, keywords: "symbol part library" }),
    cmd("sch.comment", "Place Comment…", "Place", (c) => c.placeText("comment"), { icon: Type, keywords: "text note" }),
    cmd("sch.directive", "Place SPICE Directive…", "Place", (c) => c.placeText("directive"), {
      icon: TextCursorInput,
      keywords: "dot command .param .model .tran",
    }),
    cmd("sch.busTap", "Place Bus Tap", "Place", () => notify("Bus taps are not supported yet.", "info")),
    cmd("sch.drawLine", "Draw Line", "Draw", (c) => c.editor.startDraw("LINE"), { icon: Minus, keywords: "annotation" }),
    cmd("sch.drawRect", "Draw Rectangle", "Draw", (c) => c.editor.startDraw("RECTANGLE"), { icon: Square, keywords: "annotation box" }),
    cmd("sch.drawCircle", "Draw Circle", "Draw", (c) => c.editor.startDraw("CIRCLE"), { icon: Circle, keywords: "annotation ellipse" }),
    cmd("sch.drawArc", "Draw Arc", "Draw", (c) => c.editor.startDraw("ARC"), { icon: Rainbow, keywords: "annotation" }),

    // ---- Edit
    cmd("sch.move", "Move", "Edit", (c) => c.editor.startMove(), { icon: Move }),
    cmd("sch.drag", "Drag (Stretch)", "Edit", (c) => c.editor.startDrag(), { icon: StretchHorizontal, keywords: "stretch" }),
    cmd("sch.duplicate", "Duplicate", "Edit", (c) => c.editor.startDuplicate(), { icon: Copy, keywords: "copy" }),
    cmd("sch.delete", "Delete", "Edit", (c) => c.editor.startDelete(), { icon: Trash, keywords: "remove cut" }),
    cmd("sch.rotate", "Rotate", "Edit", (c) => void c.editor.rotate(), { icon: RotateCw, enabled: () => !!getActive()?.editor.hasFloat() }),
    cmd("sch.mirror", "Mirror", "Edit", (c) => void c.editor.mirror(), { icon: ArrowLeftRight, enabled: () => !!getActive()?.editor.hasFloat() }),
    cmd("sch.undo", "Undo", "Edit", (c) => c.undo(), { icon: Undo2, enabled: () => !!getActive()?.canUndo() }),
    cmd("sch.redo", "Redo", "Edit", (c) => c.redo(), { icon: Redo2, enabled: () => !!getActive()?.canRedo() }),
    cmd("sch.escape", "Leave Mode", "Edit", (c) => c.editor.escape(), { hidden: true }),
  ];
}

/** Toolbar command ids in display order ("|" = separator). */
export function schematicToolbar(): string[] {
  return [
    "sch.undo",
    "sch.redo",
    "|",
    "sch.zoomArea",
    "sch.zoomBack",
    "sch.zoomFit",
    "|",
    "sch.wire",
    "sch.ground",
    "sch.netname",
    "sch.resistor",
    "sch.capacitor",
    "sch.inductor",
    "sch.diode",
    "sch.voltage",
    "sch.component",
    "|",
    "sch.move",
    "sch.drag",
    "sch.duplicate",
    "sch.delete",
    "sch.rotate",
    "sch.mirror",
    "|",
    "sch.comment",
    "sch.directive",
    "sch.configureAnalysis",
  ];
}
