/**
 * Command definitions for every `sch.*` id in commands/presets.ts (plus
 * sch.configureAnalysis). The shell maps keys, menus and toolbar buttons to
 * these ids; each acts on the active schematic.
 *
 * Edit verbs are selection-aware (P0-05): with items selected in the default
 * mode, Delete/Rotate/Mirror act on them at once and Move/Stretch/Duplicate
 * put them on the cursor; with nothing selected they enter the verb–noun
 * modes exactly as before.
 */
import {
  ArrowLeftRight,
  Anchor,
  Circle,
  ClipboardCopy,
  ClipboardPaste,
  Copy,
  Cpu,
  Focus,
  Grid3x3,
  ListChecks,
  Locate,
  Maximize,
  Minus,
  Move,
  PencilRuler,
  Plus,
  Redo2,
  Repeat,
  RotateCw,
  Rainbow,
  Scissors,
  Spline,
  Square,
  SquareDashed,
  SquarePen,
  StretchHorizontal,
  Tag,
  TextSelect,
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
  Cable,
  type LucideIcon,
} from "lucide-react";
import { executeCommand, type CommandDef } from "../commands/registry";
import { settings, updateSettings } from "../settings/settings";
import type { SchematicController } from "./controller";
import { openDraftingOptions } from "./draftingPane";
import { problemsPanelOpen, toggleProblemsPanel } from "./liveDiagnostics";
import { toggleViewPref, viewPrefs } from "./prefs";
import { schematicClipboard } from "./clipboard";

/** One-line descriptions shown in tooltips, menus and the status bar. */
export const SCH_DESCRIPTIONS: Record<string, string> = {
  "sch.paste": "Paste what was last copied or duplicated in any schematic; click to drop it.",
  "sch.cut": "Copy the selection to the clipboard, then delete it.",
  "sch.copy": "Copy the selection to the clipboard (as .asc text too).",
  "sch.duplicate": "Duplicate the selection (or pick items to duplicate) and place the copy.",
  "sch.delete": "Delete the selection, or pick items to delete.",
  "sch.move": "Move the selection, or pick items to move. Wires don't follow.",
  "sch.drag": "Stretch: move items and keep their wires attached.",
  "sch.rotate": "Rotate the selection or what you're placing by 90°.",
  "sch.mirror": "Mirror the selection or what you're placing left to right.",
  "sch.editSelection": "Edit the selected item's properties (also Enter, F2 or a double-click).",
  "sch.editAllAttributes": "Edit every attribute of the selected component in a table.",
  "sch.attrWindow": "Show one of the selected component's attributes on the sheet and place its text.",
  "sch.selectAll": "Select everything on the sheet.",
  "sch.recenter": "Put the cursor position (or the drawing) in the middle of the view.",
  "sch.draftingOptions": "Wires, stretch, pin shorts, auto-scroll, cursor and other drafting options.",
  "sch.busTap": "Place a bus tap: a short angled stub from a bus to a wire.",
};

/** Undo/Redo name the step they act on in their description (e.g. "Undo Agent: place R1."). */
function labelled(def: CommandDef, label: () => string | undefined): CommandDef {
  const plain = def.description;
  return Object.defineProperty(def, "description", {
    get: () => {
      const l = label();
      return l ? `${def.title} ${l}.` : plain;
    },
    enumerable: true,
  });
}

/**
 * `getSetup` is the schematic the simulation setup commands (Configure
 * Analysis, .step, Directive) act on: the active schematic, or the source
 * schematic of the active plot or generated netlist (REVIEW-2 G-10).
 * `activate` brings it to the front for commands that need its canvas.
 */
export function schematicCommands(
  getActive: () => SchematicController | null,
  getSetup: () => SchematicController | null = getActive,
  activate: (c: SchematicController) => void = () => undefined,
): CommandDef[] {
  const enabled = () => getActive() !== null;
  const setupEnabled = () => getSetup() !== null;
  const toFront = (c: SchematicController) => {
    if (c !== getActive()) activate(c);
  };
  const onSetup = (run: (c: SchematicController) => void | Promise<void>, front = false) => () => {
    const c = getSetup();
    if (!c) return;
    if (front) toFront(c);
    return run(c);
  };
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
    ...(SCH_DESCRIPTIONS[id] ? { description: SCH_DESCRIPTIONS[id] } : {}),
    ...extra,
    run: () => {
      const c = getActive();
      if (c) return run(c);
    },
  });
  const place = (id: string, title: string, sym: string, icon: LucideIcon, keywords?: string) =>
    cmd(id, title, "Place", (c) => c.placeSymbol(sym), { icon, keywords });
  const hasSelection = () => {
    const c = getActive();
    return !!c && c.editor.modeKind === "none" && c.editor.hasSelection();
  };
  const selectedPart = () => {
    const h = getActive()?.editor.selection();
    return h?.kind === "symbol";
  };

  return [
    // ---- Simulate
    {
      ...cmd("sch.configureAnalysis", "Configure Analysis…", "Simulate", () => undefined, {
        icon: Settings2,
        keywords: "tran ac dc op noise simulation command",
        enabled: setupEnabled,
      }),
      // A new analysis line floats on the schematic's canvas, so it comes to the front then.
      run: onSetup((c) => c.configureAnalysis(undefined, { beforePlace: () => toFront(c) })),
    },
    {
      ...cmd("sch.step", "Parameter Sweep (.step)…", "Simulate", () => undefined, {
        icon: Repeat,
        keywords: "step sweep param temperature list",
        enabled: setupEnabled,
      }),
      run: onSetup((c) => c.editStep(undefined, { beforePlace: () => toFront(c) })),
    },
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
    cmd("sch.zoomIn", "Zoom In", "View", (c) => c.zoomBy(1.25), { icon: Plus, keywords: "magnify larger" }),
    cmd("sch.zoomOut", "Zoom Out", "View", (c) => c.zoomBy(1 / 1.25), { icon: Minus, keywords: "smaller" }),
    cmd("sch.zoomSelection", "Zoom to Selection", "View", (c) => c.zoomToSelection(), { icon: Focus, keywords: "fit selected", enabled: hasSelection }),
    cmd("sch.recenter", "Recenter", "View", (c) => c.recenter(), { icon: Locate, keywords: "center pan" }),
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
    cmd("sch.draftingOptions", "Drafting Options…", "Tools", () => openDraftingOptions(), {
      icon: PencilRuler,
      keywords: "settings ortho stretch pin shorts autoscroll cursor undo wheel",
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
    {
      ...cmd("sch.directive", "Place SPICE Directive…", "Place", () => undefined, {
        icon: TextCursorInput,
        keywords: "dot command .param .model .tran",
        enabled: setupEnabled,
      }),
      // The directive floats on the schematic's canvas, so the schematic comes to the front.
      run: onSetup((c) => c.placeText("directive"), true),
    },
    cmd("sch.busTap", "Place Bus Tap", "Place", (c) => c.editor.startPlaceBusTap(), { icon: Cable, keywords: "bus tap" }),
    cmd("sch.drawLine", "Draw Line", "Draw", (c) => c.editor.startDraw("LINE"), { icon: Minus, keywords: "annotation" }),
    cmd("sch.drawRect", "Draw Rectangle", "Draw", (c) => c.editor.startDraw("RECTANGLE"), { icon: Square, keywords: "annotation box" }),
    cmd("sch.drawCircle", "Draw Circle", "Draw", (c) => c.editor.startDraw("CIRCLE"), { icon: Circle, keywords: "annotation ellipse" }),
    cmd("sch.drawArc", "Draw Arc", "Draw", (c) => c.editor.startDraw("ARC"), { icon: Rainbow, keywords: "annotation" }),

    // ---- Edit (selection-aware)
    cmd("sch.move", "Move", "Edit", (c) => void (c.editor.floatSelection("move") || c.editor.startMove()), { icon: Move }),
    cmd("sch.drag", "Drag (Stretch)", "Edit", (c) => void (c.editor.floatSelection("drag") || c.editor.startDrag()), { icon: StretchHorizontal, keywords: "stretch" }),
    cmd("sch.duplicate", "Duplicate", "Edit", (c) => c.duplicate(), { icon: Copy, keywords: "copy" }),
    cmd("sch.delete", "Delete", "Edit", (c) => void (c.editor.deleteSelection() || c.editor.startDelete()), { icon: Trash, keywords: "remove" }),
    cmd("sch.rotate", "Rotate", "Edit", (c) => void c.editor.rotate(), { icon: RotateCw, enabled: () => !!getActive()?.editor.canTransform() }),
    cmd("sch.mirror", "Mirror", "Edit", (c) => void c.editor.mirror(), { icon: ArrowLeftRight, enabled: () => !!getActive()?.editor.canTransform() }),
    cmd("sch.cut", "Cut", "Edit", (c) => void c.cut(), { icon: Scissors, enabled: hasSelection }),
    cmd("sch.copy", "Copy", "Edit", (c) => void c.copy(), { icon: ClipboardCopy, enabled: hasSelection }),
    cmd("sch.paste", "Paste", "Edit", (c) => void c.paste(), { icon: ClipboardPaste, enabled: () => enabled() && schematicClipboard.get() !== null }),
    cmd("sch.selectAll", "Select All", "Edit", (c) => c.editor.selectAll(), { icon: ListChecks }),
    cmd("sch.editSelection", "Edit Properties…", "Edit", (c) => void c.editor.editSelection(false), {
      icon: SquarePen,
      keywords: "properties attributes edit value",
      enabled: () => !!getActive()?.editor.selection(),
    }),
    cmd("sch.editAllAttributes", "All Attributes…", "Edit", (c) => void c.editor.editSelection(true), {
      icon: ListChecks,
      keywords: "attribute table",
      enabled: selectedPart,
    }),
    cmd("sch.attrWindow", "Attribute Window…", "Edit", (c) => c.placeAttributeWindow(), {
      icon: TextSelect,
      keywords: "show attribute text window",
      enabled: selectedPart,
    }),
    labelled(cmd("sch.undo", "Undo", "Edit", (c) => c.undo(), { icon: Undo2, enabled: () => !!getActive()?.canUndo() }), () => getActive()?.undoLabel()),
    labelled(cmd("sch.redo", "Redo", "Edit", (c) => c.redo(), { icon: Redo2, enabled: () => !!getActive()?.canRedo() }), () => getActive()?.redoLabel()),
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
