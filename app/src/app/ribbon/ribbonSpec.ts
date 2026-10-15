/**
 * The ribbon: tabs → labeled groups → buttons, each a command id (so ribbon
 * buttons, menus, keys and the palette all run the same commands). Content
 * follows the active editor: Home and Insert show schematic, symbol,
 * waveform or netlist tools; the Waveform tab is contextual.
 *
 * Pure data (no React).
 */
import { platformOmits } from "../platformOps";
import { Store } from "../../util/store";
import {
  ClipboardCopy,
  Eye,
  FileImage,
  Image as ImageIcon,
  Info,
  StickyNote,
  ArrowLeftRight,
  BookOpen,
  ChartSpline,
  ClipboardList,
  Copy,
  Cpu,
  ChevronsUpDown,
  Crosshair,
  Eraser,
  FileCode2,
  FilePlus2,
  FileSpreadsheet,
  FileText,
  FolderOpen,
  Gauge,
  Grid3x3,
  Keyboard,
  Layers,
  Moon,
  PanelTop,
  Palette,
  Contrast,
  ListPlus,
  Maximize,
  Move,
  MoveVertical,
  PanelBottom,
  PanelLeft,
  PanelRight,
  Pin,
  Play,
  Redo2,
  Repeat,
  RotateCw,
  Ruler,
  Save,
  ScrollText,
  Search,
  Settings,
  Settings2,
  Shapes,
  Spline,
  Square,
  SquareDashed,
  StretchHorizontal,
  Tag,
  Tags,
  Trash2,
  TriangleAlert,
  Type,
  Undo2,
  ZoomIn,
  ZoomOut,
  Link2,
  BetweenHorizontalEnd,
  BetweenHorizontalStart,
  PanelTopClose,
  SlidersHorizontal,
  AudioWaveform,
  Columns2,
  Rows2,
  Minus,
  Plus,
  Focus,
  Circle,
  Rainbow,
  ListOrdered,
  Anchor,
  Hash,
  Pause,
  ListChecks,
  ListTree,
  ChartLine,
  FilePen,
  RefreshCw,
  FileInput,
  CircleAlert,
  FileBox,
  FileSearch2,
  WrapText,
  SquareFunction,
  PenLine,
  ArrowUpToLine,
  FileOutput,
  RefreshCcw,
  HelpCircle,
  Bot,
  ClipboardPaste,
  AppWindow,
  Printer,
  FileDown,
  Unplug,
  type LucideIcon,
} from "lucide-react";
import type { Context } from "../../commands/registry";
import {
  CapacitorIcon,
  CurrentIcon,
  DiodeIcon,
  DirectiveIcon,
  GroundIcon,
  InductorIcon,
  ResistorIcon,
  VoltageIcon,
  type IconComponent,
} from "./eeIcons";

export type RibbonSize = "large" | "small";

export interface RibbonButton {
  command: string;
  /** Button text (defaults to the command title without "…"/"Place "). */
  label?: string;
  size?: RibbonSize;
  icon?: LucideIcon | IconComponent;
  /**
   * A dropdown button: clicking opens these commands as a menu (checked one
   * marked); the button shows the checked command's picture.
   */
  menu?: string[];
}

export interface RibbonGroup {
  id: string;
  label: string;
  items: RibbonButton[];
  /**
   * A companion group for another visible editor (Home shows a compact Plot
   * group while you work in the schematic beside a waveform); its buttons
   * act on that editor's document.
   */
  companion?: Context;
}

export type RibbonTabId =
  "home" | "insert" | "simulate" | "view" | "waveform" | "tools";

/** Asks the ribbon to switch tabs (a fresh object each time, so a repeat request still fires). */
export const ribbonTabRequest = new Store<{ tab: RibbonTabId } | null>(null);

export function showRibbonTab(tab: RibbonTabId): void {
  ribbonTabRequest.set({ tab });
}

export interface RibbonTab {
  id: RibbonTabId;
  label: string;
  groups: RibbonGroup[];
  /** Shown only for a particular editor (Office's contextual tabs). */
  contextual?: string;
}

const L = (
  command: string,
  label?: string,
  icon?: LucideIcon | IconComponent,
): RibbonButton => ({ command, label, icon, size: "large" });
const S = (
  command: string,
  label?: string,
  icon?: LucideIcon | IconComponent,
): RibbonButton => ({ command, label, icon, size: "small" });
const group = (
  id: string,
  label: string,
  ...items: RibbonButton[]
): RibbonGroup => ({ id, label, items: items.filter((b) => !platformOmits(b.command)) });

/** Undo/Redo for the active editor (the Quick Access Toolbar uses these too). */
export function undoRedoFor(ctx: Context | null): [string, string] {
  switch (ctx) {
    case "symbol":
      return ["sym.undo", "sym.redo"];
    case "waveform":
      return ["wave.undo", "wave.redo"];
    case "netlist":
      return ["net.undo", "net.redo"];
    default:
      return ["sch.undo", "sch.redo"];
  }
}

/** Quick Access Toolbar (title bar): Save, Undo, Redo, Run. */
export function quickAccess(ctx: Context | null): RibbonButton[] {
  const [undo, redo] = undoRedoFor(ctx);
  return [
    S("file.save", "Save", Save),
    S(undo, "Undo", Undo2),
    S(redo, "Redo", Redo2),
    S("sim.run", "Run", Play),
  ];
}

function undoGroup(ctx: Context | null): RibbonGroup {
  const [undo, redo] = undoRedoFor(ctx);
  return group("undo", "Undo", L(undo, "Undo", Undo2), S(redo, "Redo", Redo2));
}

const simulateQuick = group(
  "run",
  "Simulate",
  L("sim.run", "Run", Play),
  S("sim.pause", "Pause", Pause),
  S("sim.stop", "Stop", Square),
  S("sch.configureAnalysis", "Analysis", Settings2),
);

/**
 * Compact groups for an editor that is visible beside the focused one (its
 * buttons act on that editor's visible document).
 */
const COMPANIONS: Partial<Record<Context, RibbonGroup>> = {
  schematic: {
    ...group("schQuick", "Schematic", L("sch.wire", "Wire", Spline), L("sch.component", "Component", Cpu), S("sch.ground", "Ground", GroundIcon), S("sch.netname", "Net Label", Tag), S("sch.zoomFit", "Fit Sheet", Maximize)),
    companion: "schematic",
  },
  waveform: {
    ...group("plotQuick", "Plot", L("wave.addTrace", "Add Trace", ListPlus), S("wave.zoomFit", "Fit Plot", Maximize), S("wave.placeCursor", "Cursor", Crosshair), S("wave.deleteMode", "Delete Traces", Eraser)),
    companion: "waveform",
  },
};

/** Companion groups for the visible editors other than the focused one. */
export function companionGroups(ctx: Context | null, visible: readonly Context[]): RibbonGroup[] {
  return visible.filter((v) => v !== ctx && COMPANIONS[v]).map((v) => COMPANIONS[v]!);
}

function homeTab(ctx: Context | null, visible: readonly Context[] = []): RibbonTab {
  const groups: RibbonGroup[] = [];
  switch (ctx) {
    case "symbol":
      groups.push(
        undoGroup(ctx),
        group(
          "clipboard",
          "Clipboard",
          L("sym.duplicate", "Duplicate", Copy),
          S("sym.delete", "Delete", Trash2),
        ),
        group(
          "edit",
          "Edit",
          S("sym.move", "Move", Move),
          S("sym.drag", "Stretch", StretchHorizontal),
          S("sym.rotate", "Rotate", RotateCw),
          S("sym.mirror", "Mirror", ArrowLeftRight),
        ),
        group(
          "symbol",
          "Symbol",
          L("sym.addPin", "Add Pin", Pin),
          L("sym.attributes", "Attributes", Tags),
          S("sym.pinTable", "Pin Order", ListOrdered),
        ),
        group(
          "hierarchy",
          "Hierarchy",
          S("sym.openSheet", "Open Schematic", FileText),
          S("sym.createSheet", "Create Schematic", FilePlus2),
        ),
        group(
          "zoom",
          "Zoom",
          L("sym.zoomFit", "Fit", Maximize),
          S("sym.zoomArea", "Zoom Area", ZoomIn),
          S("sym.zoomBack", "Zoom Back", ZoomOut),
        ),
      );
      break;
    case "waveform":
      groups.push(
        undoGroup(ctx),
        group("traces", "Traces", L("wave.addTrace", "Add Trace", ListPlus), S("wave.deleteMode", "Delete Traces", Eraser), S("wave.selectSteps", "Select Steps", Layers)),
        group("zoom", "Zoom", L("wave.zoomFit", "Fit", Maximize), S("wave.zoomArea", "Zoom Area", ZoomIn), S("wave.zoomBack", "Zoom Back", ZoomOut)),
        group("cursors", "Cursors", L("wave.placeCursor", "Cursor", Crosshair), S("wave.minMaxCursors", "Min/Max", ChevronsUpDown), S("wave.clearCursors", "Clear Cursors", Eraser), S("wave.labelCursor", "Label Cursor", Tag)),
        group("run", "Simulate", L("sim.run", "Run", Play), S("sim.stop", "Stop", Square), S("view.log", "Log", ScrollText)),
      );
      break;
    case "netlist":
      groups.push(
        undoGroup(ctx),
        group(
          "find",
          "Find",
          L("net.find", "Find", Search),
          S("net.gotoLine", "Go to Line", Hash),
          S("net.gotoDefinition", "Go to Definition", FileSearch2),
        ),
        group(
          "models",
          "Models",
          L("net.createSymbol", "Create Symbol", FileBox),
          S("net.openInclude", "Open Include", FileInput),
          S("net.expandedListing", "Expanded Listing", ListTree),
        ),
        group(
          "helpme",
          "Help me Edit",
          S("net.helpAnalysis", "Analysis", Settings2),
          S("net.helpStep", ".step", Repeat),
          S("net.helpMeas", ".meas", Ruler),
          S("net.helpInclude", ".inc/.lib", FileInput),
          S("net.helpStatement", ".param/.ic", SquareFunction),
        ),
        group(
          "run",
          "Simulate",
          L("sim.run", "Run", Play),
          S("sim.stop", "Stop", Square),
          S("view.log", "Log", ScrollText),
        ),
        group(
          "generated",
          "Netlist",
          L("net.editAsNetlist", "Edit as Netlist", FilePen),
          S("sim.expandedListing", "Expanded Listing", ListTree),
          S("net.refreshGenerated", "Refresh", RefreshCw),
          S("sim.nextProblem", "Next Problem", CircleAlert),
        ),
        group(
          "text",
          "Text",
          S("net.zoomIn", "Larger", ZoomIn),
          S("net.zoomOut", "Smaller", ZoomOut),
          S("net.wrap", "Wrap Lines", WrapText),
        ),
      );
      break;
    case "schematic":
      groups.push(
        undoGroup(ctx),
        group("clipboard", "Clipboard", L("sch.paste", "Paste", ClipboardPaste), S("sch.duplicate", "Duplicate", Copy), S("sch.delete", "Delete", Trash2)),
        group("edit", "Edit", S("sch.move", "Move", Move), S("sch.drag", "Drag", StretchHorizontal), S("sch.rotate", "Rotate", RotateCw), S("sch.mirror", "Mirror", ArrowLeftRight), S("edit.find", "Find", Search)),
        group("draw", "Draw", L("sch.wire", "Wire", Spline), L("sch.component", "Component", Cpu), S("sch.ground", "Ground", GroundIcon), S("sch.netname", "Net Label", Tag), S("sch.directive", "Directive", DirectiveIcon)),
        simulateQuick,
        group(
          "zoom",
          "Zoom",
          L("sch.zoomFit", "Fit", Maximize),
          S("sch.zoomArea", "Zoom Area", ZoomIn),
          S("sch.zoomBack", "Zoom Back", ZoomOut),
        ),
      );
      break;
    default:
      groups.push(
        group(
          "new",
          "New",
          L("file.new", "Schematic", FilePlus2),
          S("file.newNetlist", "Netlist", FileText),
          S("file.newSymbol", "Symbol", Shapes),
        ),
        group(
          "open",
          "Open",
          L("file.open", "Open", FolderOpen),
          L("file.openExamples", "Examples", BookOpen),
        ),
        group(
          "help",
          "Help",
          L("help.contents", "Help", HelpCircle),
          S("help.cheatSheet", "Cheat Sheet", Keyboard),
          S("app.connectAi", "AI Assistant", Bot),
        ),
      );
  }
  groups.push(...companionGroups(ctx, visible));
  return { id: "home", label: "Home", groups };
}

function insertTab(ctx: Context | null): RibbonTab {
  if (ctx === "symbol") {
    return {
      id: "insert",
      label: "Insert",
      groups: [
        group("pins", "Pins", L("sym.addPin", "Pin / Port", Pin)),
        group(
          "shapes",
          "Shapes",
          S("sym.drawLine", "Line", Minus),
          S("sym.drawRect", "Rectangle", Square),
          S("sym.drawCircle", "Ellipse", Circle),
          S("sym.drawArc", "Arc", Rainbow),
          S("sym.lineStyle", "Line Style", PenLine),
        ),
        group(
          "text",
          "Text",
          L("sym.text", "Text", Type),
          S("sym.attrWindow", "Attribute Window", Tags),
        ),
      ],
    };
  }
  return {
    id: "insert",
    label: "Insert",
    groups: [
      group("component", "Library", L("sch.component", "Component…", Cpu)),
      group(
        "parts",
        "Basic Parts",
        S("sch.resistor", "Resistor", ResistorIcon),
        S("sch.capacitor", "Capacitor", CapacitorIcon),
        S("sch.inductor", "Inductor", InductorIcon),
        S("sch.diode", "Diode", DiodeIcon),
        S("sch.voltage", "Voltage Source", VoltageIcon),
        S("sch.current", "Current Source", CurrentIcon),
      ),
      group(
        "wiring",
        "Wiring",
        L("sch.wire", "Wire", Spline),
        S("sch.ground", "Ground", GroundIcon),
        S("sch.netname", "Net Label", Tag),
        S("sch.com", "COM", GroundIcon),
      ),
      group(
        "text",
        "Text",
        L("sch.directive", "SPICE Directive", DirectiveIcon),
        S("sch.comment", "Comment", Type),
        S("sch.opLabel", ".op Label", Gauge),
      ),
      group(
        "shapes",
        "Annotation",
        S("sch.drawLine", "Line", Minus),
        S("sch.drawRect", "Rectangle", Square),
        S("sch.drawCircle", "Circle", Circle),
        S("sch.drawArc", "Arc", Rainbow),
      ),
    ],
  };
}

function simulateTab(ctx: Context | null): RibbonTab {
  // From a plot, the setup commands act on its schematic (G-10).
  const s = ctx === "waveform" ? "wave" : "sch";
  return {
    id: "simulate",
    label: "Simulate",
    groups: [
      group(
        "run",
        "Run",
        L("sim.run", "Run", Play),
        L("sim.pause", "Pause", Pause),
        L("sim.stop", "Stop", Square),
        S("sim.clearWaveforms", "Clear Waveforms", Eraser),
      ),
      group(
        "setup",
        "Setup",
        L(`${s}.configureAnalysis`, "Configure Analysis", Settings2),
        S(`${s}.step`, ".step Sweep", Repeat),
        S("sim.makeActive", "Make Active", ListChecks),
        S(`${s}.directive`, "Directive", DirectiveIcon),
      ),
      group(
        "output",
        "Output",
        L("view.netlist", "Netlist", FileCode2),
        S("sim.expandedListing", "Expanded Listing", ListTree),
        S("view.log", "SPICE Log", ScrollText),
        S("view.panelMeas", "Measurements", Ruler),
        S("view.panelOp", "Operating Point", Gauge),
        S("sim.plotMeas", "Plot .meas", ChartLine),
      ),
      group(
        "engine",
        "Engine",
        L("sim.settings", "Simulator Settings", Settings),
      ),
    ],
  };
}

function viewTab(ctx: Context | null): RibbonTab {
  const p = ctx === "symbol" ? "sym" : ctx === "waveform" ? "wave" : "sch";
  const show: RibbonButton[] =
    ctx === "waveform"
      ? [
          S("wave.grid", "Grid", Grid3x3),
          S("wave.markPoints", "Data Points", Hash),
        ]
      : ctx === "symbol"
        ? [S("sym.grid", "Grid", Grid3x3), S("sym.anchors", "Anchors", Anchor)]
        : [
            S("sch.grid", "Grid", Grid3x3),
            S("sch.unconnPins", "Unconnected Pins", SquareDashed),
            S("sch.anchors", "Text Anchors", Anchor),
            S("sch.showHiddenText", "Hidden Text", Eye),
            S("sch.pageView", "Page View", StickyNote),
            S("sch.infoBadges", "Info Badges", Info),
            S("sch.danglingWires", "Dangling Wires", Unplug),
            S("sch.declutter", "Tidy Labels", Eye),
          ];
  return {
    id: "view",
    label: "View",
    groups: [
      group(
        "zoom",
        "Zoom",
        L(`${p}.zoomFit`, "Zoom to Fit", Maximize),
        ...(p === "wave" ? [] : [S(`${p}.zoomIn`, "Zoom In", Plus), S(`${p}.zoomOut`, "Zoom Out", Minus)]),
        ...(p === "sch" ? [S("sch.zoomSelection", "Selection", Focus)] : []),
        S(`${p}.zoomArea`, "Zoom Area", ZoomIn),
        S(`${p}.zoomBack`, "Zoom Back", ZoomOut),
      ),
      group("show", "Show", ...show),
      ...(ctx === "schematic"
        ? [
            group(
              "image",
              "Image",
              L("sch.copyImage", "Copy Image", ClipboardCopy),
              S("sch.exportPng", "Export PNG", ImageIcon),
              S("sch.exportSvg", "Export SVG", FileImage),
            ),
          ]
        : []),
      group(
        "panels",
        "Panels",
        S("view.componentsPanel", "Components", PanelLeft),
        S("view.propertiesPanel", "Properties", PanelRight),
        S("view.bottomPanel", "Output", PanelBottom),
        S("sch.problems", "Problems", TriangleAlert),
        S("view.resetLayout", "Reset Layout", ClipboardList),
      ),
      group(
        "window",
        "Window",
        S("window.tileH", "Tile Horizontally", Rows2),
        S("window.tileV", "Tile Vertically", Columns2),
        S("window.cascade", "Merge Tabs", Layers),
        S("window.float", "Float Window", AppWindow),
        S("view.windowTabs", "Document Tabs", PanelTop),
        S("view.statusbar", "Status Bar", PanelBottom),
      ),
      group(
        "theme",
        "Appearance",
        L("view.toggleTheme", "Dark / Light", Moon),
        S("view.ribbon", "Collapse Ribbon", PanelTopClose),
      ),
    ],
  };
}

/** Plot styles, as one dropdown (the button shows the current style). */
export const PLOT_STYLE_COMMANDS = ["wave.plotTheme.app", "wave.plotTheme.classic", "wave.plotTheme.publication"];

const waveformTab: RibbonTab = {
  id: "waveform",
  label: "Waveform",
  contextual: "waveform",
  groups: [
    group(
      "traces",
      "Traces",
      L("wave.addTrace", "Add Trace", ListPlus),
      S("wave.deleteMode", "Delete Traces", Eraser),
      S("wave.selectSteps", "Select Steps", Layers),
    ),
    group(
      "panes",
      "Panes",
      S("wave.addPaneAbove", "Add Above", BetweenHorizontalStart),
      S("wave.addPaneBelow", "Add Below", BetweenHorizontalEnd),
      S("wave.deletePane", "Delete Pane", PanelTopClose),
      S("wave.syncX", "Sync X Axes", Link2),
    ),
    // Fit (Home › Zoom) fits both axes; this rescales Y only.
    group("axes", "Axes", L("wave.autorangeY", "Autoscale Y", MoveVertical), S("wave.manualLimits", "Manual Limits", SlidersHorizontal), S("wave.logAxes", "Log Axes", ChartSpline), S("wave.grid", "Grid", Grid3x3)),
    group("cursors", "Cursors", L("wave.placeCursor", "Place Cursor", Crosshair), S("wave.minMaxCursors", "Min/Max", ChevronsUpDown), S("wave.clearCursors", "Clear", Eraser), S("wave.labelCursor", "Label", Tag)),
    group("analysis", "Analysis", L("wave.fft", "FFT", AudioWaveform)),
    group("plotStyle", "Plot Style", S("wave.plotTheme.app", "TurboSpice"), S("wave.plotTheme.classic", "Classic"), S("wave.plotTheme.publication", "Publication")),
    group("export", "Export", L("wave.exportImage", "Export Image"), L("wave.exportCsv", "Export Data", FileSpreadsheet), S("wave.copyImage", "Copy Image")),
    group("plotSettings", "Plot Settings", S("wave.savePlt", "Save .plt", Save), S("wave.openPlt", "Open .plt", FolderOpen)),
  ],
};

function toolsTab(_ctx: Context | null): RibbonTab {
  return {
    id: "tools",
    label: "Tools",
    groups: [
      group("settings", "Options", L("app.settings", "Settings", Settings), L("app.keymap", "Keyboard Shortcuts", Keyboard), S("app.colorPreferences", "Colors", Palette)),
      group("print", "Print", L("file.print", "Print", Printer), S("file.printPreview", "Print Preview", Eye), S("file.exportPdf", "Export PDF", FileDown), S("file.printMonochrome", "Black & White", Contrast)),
      group("help", "Help", L("help.contents", "Help", HelpCircle), S("help.cheatSheet", "Cheat Sheet", Keyboard), S("file.openExamples", "Examples", BookOpen), L("app.connectAi", "AI Assistant", Bot)),
      // This Sheet's Symbol and the hierarchy tools act on a schematic; elsewhere they would only show disabled.
      group("symbol", "Symbols", L("file.newSymbol", "Symbol Editor", Shapes), S("sch.openSheetSymbol", "This Sheet's Symbol", Shapes)),
      group(
        "hierarchy",
        "Hierarchy",
        S("sch.upToParent", "Up to Parent", ArrowUpToLine),
        S("sch.syncBlockSymbol", "Update Symbol", RefreshCcw),
        S("sch.exportSubckt", "Export Subcircuit", FileOutput),
      ),
      group("commands", "Commands", L("app.commandPalette", "All Commands", Search), S("view.classicToolbar", "Classic Toolbar", Rows2)),
    ],
  };
}

/**
 * The ribbon tabs for the focused editor (File is the backstage, not listed
 * here), plus what the other visible editors need: Home gets a compact group
 * for each, and the Waveform tab stays while any plot is visible.
 */
export function ribbonTabs(ctx: Context | null, visible: readonly Context[] = []): RibbonTab[] {
  const tabs = [homeTab(ctx, visible), insertTab(ctx), simulateTab(ctx), viewTab(ctx)];
  if (ctx === "waveform" || visible.includes("waveform")) tabs.push(waveformTab);
  tabs.push(toolsTab(ctx));
  return tabs;
}

/** Every command id the ribbon can show, in any context (for tests). */
export function allRibbonCommands(): string[] {
  const ids = new Set<string>();
  for (const ctx of [null, "schematic", "symbol", "waveform", "netlist"] as const) {
    for (const t of ribbonTabs(ctx)) for (const g of t.groups) for (const b of g.items) for (const id of [b.command, ...(b.menu ?? [])]) ids.add(id);
    for (const b of quickAccess(ctx)) ids.add(b.command);
  }
  return [...ids];
}

/** One-line descriptions for rich tooltips (moved to the command registry; kept as a re-export). */
export { DESCRIPTIONS } from "../../commands/descriptions";
