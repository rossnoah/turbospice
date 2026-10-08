/**
 * The ribbon: tabs → labeled groups → buttons, each a command id (so ribbon
 * buttons, menus, keys and the palette all run the same commands). Content
 * follows the active editor: Home and Insert show schematic, symbol,
 * waveform or netlist tools; the Waveform tab is contextual.
 *
 * Pure data (no React).
 */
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
  ListPlus,
  Maximize,
  Moon,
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
  GitCompareArrows,
  Rows2,
  Minus,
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
  type LucideIcon,
} from "lucide-react";
import type { Context } from "../../commands/registry";
import { SIM_DESCRIPTIONS } from "../simDescriptions";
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
}

export interface RibbonGroup {
  id: string;
  label: string;
  items: RibbonButton[];
}

export type RibbonTabId = "home" | "insert" | "simulate" | "view" | "waveform" | "tools";

export interface RibbonTab {
  id: RibbonTabId;
  label: string;
  groups: RibbonGroup[];
  /** Shown only for a particular editor (Office's contextual tabs). */
  contextual?: string;
}

const L = (command: string, label?: string, icon?: LucideIcon | IconComponent): RibbonButton => ({ command, label, icon, size: "large" });
const S = (command: string, label?: string, icon?: LucideIcon | IconComponent): RibbonButton => ({ command, label, icon, size: "small" });
const group = (id: string, label: string, ...items: RibbonButton[]): RibbonGroup => ({ id, label, items });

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
  return [S("file.save", "Save", Save), S(undo, "Undo", Undo2), S(redo, "Redo", Redo2), S("sim.run", "Run", Play)];
}

function undoGroup(ctx: Context | null): RibbonGroup {
  const [undo, redo] = undoRedoFor(ctx);
  return group("undo", "Undo", L(undo, "Undo", Undo2), S(redo, "Redo", Redo2));
}

const simulateQuick = group("run", "Simulate", L("sim.run", "Run", Play), S("sim.pause", "Pause", Pause), S("sim.stop", "Stop", Square), S("sch.configureAnalysis", "Analysis", Settings2));

function homeTab(ctx: Context | null): RibbonTab {
  const groups: RibbonGroup[] = [];
  switch (ctx) {
    case "symbol":
      groups.push(
        undoGroup(ctx),
        group("clipboard", "Clipboard", L("sym.duplicate", "Duplicate", Copy), S("sym.delete", "Delete", Trash2)),
        group("edit", "Edit", S("sym.move", "Move", Move), S("sym.drag", "Stretch", StretchHorizontal), S("sym.rotate", "Rotate", RotateCw), S("sym.mirror", "Mirror", ArrowLeftRight)),
        group("symbol", "Symbol", L("sym.addPin", "Add Pin", Pin), L("sym.attributes", "Attributes", Tags), S("sym.pinTable", "Pin Order", ListOrdered)),
        group("hierarchy", "Hierarchy", S("sym.openSheet", "Open Schematic", FileText), S("sym.createSheet", "Create Schematic", FilePlus2)),
        group("zoom", "Zoom", L("sym.zoomFit", "Fit", Maximize), S("sym.zoomArea", "Zoom Area", ZoomIn), S("sym.zoomBack", "Zoom Back", ZoomOut)),
      );
      break;
    case "waveform":
      groups.push(
        undoGroup(ctx),
        group("traces", "Traces", L("wave.addTrace", "Add Trace", ListPlus), S("wave.deleteMode", "Delete Traces", Eraser), S("wave.selectSteps", "Select Steps", Layers)),
        group("zoom", "Zoom", L("wave.zoomFit", "Fit", Maximize), S("wave.zoomArea", "Zoom Area", ZoomIn), S("wave.zoomBack", "Zoom Back", ZoomOut), S("wave.autorangeY", "Autoscale Y", MoveVertical)),
        group("cursors", "Cursors", L("wave.placeCursor", "Cursor", Crosshair), S("wave.clearCursors", "Clear Cursors", Eraser)),
        group("run", "Simulate", L("sim.run", "Run", Play), S("sim.stop", "Stop", Square), S("view.log", "Log", ScrollText)),
      );
      break;
    case "netlist":
      groups.push(
        undoGroup(ctx),
        group("find", "Find", L("net.find", "Find", Search), S("net.gotoLine", "Go to Line", Hash), S("net.gotoDefinition", "Go to Definition", FileSearch2)),
        group("models", "Models", L("net.createSymbol", "Create Symbol", FileBox), S("net.openInclude", "Open Include", FileInput), S("net.expandedListing", "Expanded Listing", ListTree)),
        group(
          "helpme",
          "Help me Edit",
          S("net.helpAnalysis", "Analysis", Settings2),
          S("net.helpStep", ".step", Repeat),
          S("net.helpMeas", ".meas", Ruler),
          S("net.helpInclude", ".inc/.lib", FileInput),
          S("net.helpStatement", ".param/.ic", SquareFunction),
        ),
        group("run", "Simulate", L("sim.run", "Run", Play), S("sim.stop", "Stop", Square), S("view.log", "Log", ScrollText)),
        group("generated", "Netlist", L("net.editAsNetlist", "Edit as Netlist", FilePen), S("sim.expandedListing", "Expanded Listing", ListTree), S("net.refreshGenerated", "Refresh", RefreshCw), S("sim.nextProblem", "Next Problem", CircleAlert)),
        group("text", "Text", S("net.zoomIn", "Larger", ZoomIn), S("net.zoomOut", "Smaller", ZoomOut), S("net.wrap", "Wrap Lines", WrapText)),
      );
      break;
    case "schematic":
      groups.push(
        undoGroup(ctx),
        group("clipboard", "Clipboard", L("sch.duplicate", "Duplicate", Copy), S("sch.delete", "Delete", Trash2)),
        group("edit", "Edit", S("sch.move", "Move", Move), S("sch.drag", "Drag", StretchHorizontal), S("sch.rotate", "Rotate", RotateCw), S("sch.mirror", "Mirror", ArrowLeftRight)),
        group("draw", "Draw", L("sch.wire", "Wire", Spline), L("sch.component", "Component", Cpu), S("sch.ground", "Ground", GroundIcon), S("sch.netname", "Net Label", Tag), S("sch.directive", "Directive", DirectiveIcon)),
        simulateQuick,
        group("zoom", "Zoom", L("sch.zoomFit", "Fit", Maximize), S("sch.zoomArea", "Zoom Area", ZoomIn), S("sch.zoomBack", "Zoom Back", ZoomOut)),
      );
      break;
    default:
      groups.push(
        group("new", "New", L("file.new", "Schematic", FilePlus2), S("file.newNetlist", "Netlist", FileText), S("file.newSymbol", "Symbol", Shapes)),
        group("open", "Open", L("file.open", "Open", FolderOpen), L("file.example", "Example", BookOpen)),
      );
  }
  return { id: "home", label: "Home", groups };
}

function insertTab(ctx: Context | null): RibbonTab {
  if (ctx === "symbol") {
    return {
      id: "insert",
      label: "Insert",
      groups: [
        group("pins", "Pins", L("sym.addPin", "Pin / Port", Pin)),
        group("shapes", "Shapes", S("sym.drawLine", "Line", Minus), S("sym.drawRect", "Rectangle", Square), S("sym.drawCircle", "Ellipse", Circle), S("sym.drawArc", "Arc", Rainbow), S("sym.lineStyle", "Line Style", PenLine)),
        group("text", "Text", L("sym.text", "Text", Type), S("sym.attrWindow", "Attribute Window", Tags)),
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
      group("wiring", "Wiring", L("sch.wire", "Wire", Spline), S("sch.ground", "Ground", GroundIcon), S("sch.netname", "Net Label", Tag), S("sch.com", "COM", GroundIcon)),
      group("text", "Text", L("sch.directive", "SPICE Directive", DirectiveIcon), S("sch.comment", "Comment", Type), S("sch.opLabel", ".op Label", Gauge)),
      group("shapes", "Annotation", S("sch.drawLine", "Line", Minus), S("sch.drawRect", "Rectangle", Square), S("sch.drawCircle", "Circle", Circle), S("sch.drawArc", "Arc", Rainbow)),
    ],
  };
}

const simulateTab: RibbonTab = {
  id: "simulate",
  label: "Simulate",
  groups: [
    group("run", "Run", L("sim.run", "Run", Play), L("sim.pause", "Pause", Pause), L("sim.stop", "Stop", Square), S("sim.clearWaveforms", "Clear Waveforms", Eraser)),
    group(
      "setup",
      "Setup",
      L("sch.configureAnalysis", "Configure Analysis", Settings2),
      S("sch.step", ".step Sweep", Repeat),
      S("sim.makeActive", "Make Active", ListChecks),
      S("sch.directive", "Directive", DirectiveIcon),
    ),
    group("output", "Output", L("view.netlist", "Netlist", FileCode2), S("sim.expandedListing", "Expanded Listing", ListTree), S("view.log", "SPICE Log", ScrollText), S("view.panelMeas", "Measurements", Ruler), S("view.panelOp", "Operating Point", Gauge), S("sim.plotMeas", "Plot .meas", ChartLine)),
    group("engine", "Engine", L("sim.compare", "Compare with LTspice", GitCompareArrows), S("sim.settings", "Simulator Settings", Settings), S("view.panelCompare", "Comparison", Columns2)),
  ],
};

function viewTab(ctx: Context | null): RibbonTab {
  const p = ctx === "symbol" ? "sym" : ctx === "waveform" ? "wave" : "sch";
  const show: RibbonButton[] =
    ctx === "waveform"
      ? [S("wave.grid", "Grid", Grid3x3), S("wave.markPoints", "Data Points", Hash)]
      : ctx === "symbol"
        ? [S("sym.grid", "Grid", Grid3x3), S("sym.anchors", "Anchors", Anchor)]
        : [
            S("sch.grid", "Grid", Grid3x3),
            S("sch.unconnPins", "Unconnected Pins", SquareDashed),
            S("sch.anchors", "Text Anchors", Anchor),
            S("sch.showHiddenText", "Hidden Text", Eye),
            S("sch.pageView", "Page View", StickyNote),
            S("sch.infoBadges", "Info Badges", Info),
          ];
  return {
    id: "view",
    label: "View",
    groups: [
      group("zoom", "Zoom", L(`${p}.zoomFit`, "Zoom to Fit", Maximize), S(`${p}.zoomArea`, "Zoom Area", ZoomIn), S(`${p}.zoomBack`, "Zoom Back", ZoomOut)),
      group("show", "Show", ...show),
      ...(ctx === "schematic"
        ? [group("image", "Image", L("sch.copyImage", "Copy Image", ClipboardCopy), S("sch.exportPng", "Export PNG", ImageIcon), S("sch.exportSvg", "Export SVG", FileImage))]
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
      group("window", "Window", S("window.tileH", "Tile Horizontally", Rows2), S("window.tileV", "Tile Vertically", Columns2), S("window.cascade", "Merge Tabs", Layers)),
      group("theme", "Appearance", L("view.toggleTheme", "Dark / Light", Moon), S("view.ribbon", "Collapse Ribbon", PanelTopClose)),
    ],
  };
}

const waveformTab: RibbonTab = {
  id: "waveform",
  label: "Waveform",
  contextual: "waveform",
  groups: [
    group("traces", "Traces", L("wave.addTrace", "Add Trace", ListPlus), S("wave.deleteMode", "Delete Traces", Eraser), S("wave.selectSteps", "Select Steps", Layers)),
    group(
      "panes",
      "Panes",
      S("wave.addPaneAbove", "Add Above", BetweenHorizontalStart),
      S("wave.addPaneBelow", "Add Below", BetweenHorizontalEnd),
      S("wave.deletePane", "Delete Pane", PanelTopClose),
      S("wave.syncX", "Sync X Axes", Link2),
    ),
    group("cursors", "Cursors", L("wave.placeCursor", "Place Cursor", Crosshair), S("wave.clearCursors", "Clear", Eraser), S("wave.labelCursor", "Label", Tag)),
    group("analysis", "Analysis", L("wave.fft", "FFT", AudioWaveform)),
    group("axes", "Axes", L("wave.autorangeY", "Autoscale", MoveVertical), S("wave.manualLimits", "Manual Limits", SlidersHorizontal), S("wave.logAxes", "Log Axes", ChartSpline), S("wave.grid", "Grid", Grid3x3)),
    group("export", "Export", L("wave.exportCsv", "Export Data", FileSpreadsheet), S("wave.savePlt", "Save .plt", Save), S("wave.openPlt", "Open .plt", FolderOpen)),
  ],
};

const toolsTab: RibbonTab = {
  id: "tools",
  label: "Tools",
  groups: [
    group("settings", "Options", L("app.settings", "Settings", Settings), L("app.keymap", "Keyboard Shortcuts", Keyboard)),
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

/** The ribbon tabs for the active editor (File is the backstage, not listed here). */
export function ribbonTabs(ctx: Context | null): RibbonTab[] {
  const tabs = [homeTab(ctx), insertTab(ctx), simulateTab, viewTab(ctx)];
  if (ctx === "waveform") tabs.push(waveformTab);
  tabs.push(toolsTab);
  return tabs;
}

/** Every command id the ribbon can show, in any context (for tests). */
export function allRibbonCommands(): string[] {
  const ids = new Set<string>();
  for (const ctx of [null, "schematic", "symbol", "waveform", "netlist"] as const) {
    for (const t of ribbonTabs(ctx)) for (const g of t.groups) for (const b of g.items) ids.add(b.command);
    for (const b of quickAccess(ctx)) ids.add(b.command);
  }
  return [...ids];
}

/** One-line descriptions for rich tooltips. */
export const DESCRIPTIONS: Record<string, string> = {
  ...SIM_DESCRIPTIONS,
  "file.new": "Start a new, empty schematic.",
  "file.newNetlist": "Start a new SPICE netlist in the text editor.",
  "file.newSymbol": "Open the symbol editor on a new, blank symbol.",
  "file.open": "Open a schematic, symbol, netlist, waveform or plot settings file.",
  "file.example": "Open a small example circuit (RC low-pass) to explore and simulate.",
  "file.save": "Save the active document.",
  "sim.run": "Simulate the active schematic or netlist. Results open in a waveform pane above it.",
  "sim.stop": "Stop the running simulation, keeping what has been computed so far.",
  "sim.useExternal": "Run LTspice instead of the built-in engine (Settings › Simulator › Advanced).",
  "view.panelCompare": "Show the Comparison panel: the largest differences found by Compare with LTspice.",
  "sim.settings": "Choose the simulator and its command line.",
  "sch.configureAnalysis": "Set up the analysis (.tran, .ac, .dc, .op, .noise, .tf) with a guided dialog.",
  "sch.step": "Sweep a parameter, source or temperature with .step.",
  "sch.undo": "Undo the last change.",
  "sch.redo": "Redo the change you undid.",
  "sch.duplicate": "Copy items: click an item or drag a box, then click to drop the copy.",
  "sch.delete": "Delete mode: click items or drag a box around them.",
  "sch.move": "Move items without keeping wires attached.",
  "sch.drag": "Drag items with their wires rubber-banding along.",
  "sch.rotate": "Rotate the item that's following the cursor by 90°.",
  "sch.mirror": "Mirror the item that's following the cursor.",
  "sch.wire": "Draw wires: click to start, click to add corners, Esc or right-click to finish.",
  "sch.component": "Search the whole symbol library and place a part.",
  "sch.resistor": "Place a resistor. Ctrl+R rotates while placing.",
  "sch.capacitor": "Place a capacitor.",
  "sch.inductor": "Place an inductor.",
  "sch.diode": "Place a diode.",
  "sch.voltage": "Place a voltage source (DC, PULSE, SINE, PWL…).",
  "sch.current": "Place a current source.",
  "sch.ground": "Place a ground (node 0).",
  "sch.com": "Place a COM (common) flag.",
  "sch.netname": "Name a net, or place an input/output port.",
  "sch.directive": "Place a SPICE directive such as .tran, .param or .model.",
  "sch.comment": "Place a text comment on the sheet.",
  "sch.opLabel": "Place a label that shows the .op voltage of the net it sits on.",
  "sch.zoomFit": "Zoom to show the whole circuit.",
  "sch.zoomArea": "Drag a rectangle to zoom into.",
  "sch.zoomBack": "Return to the previous view.",
  "sch.grid": "Show or hide the drawing grid.",
  "sch.unconnPins": "Mark pins that aren't connected to anything.",
  "sch.anchors": "Mark the anchor point of each text.",
  "sch.showHiddenText": "Show attribute text that is set to invisible, dimmed (Ctrl+Alt+Shift+U).",
  "sch.pageView": "Draw the drawing sheet as a page on a desk instead of an endless canvas.",
  "sch.infoBadges": "Show informational hints from live diagnostics on the canvas, not just warnings and errors.",
  "sch.copyImage": "Copy a picture of the whole schematic to the clipboard.",
  "sch.exportPng": "Save a picture of the whole schematic as a PNG image.",
  "sch.exportSvg": "Save the whole schematic as a scalable SVG vector image.",
  "sch.problems": "Show the problems found while you edit (unconnected pins, missing models…).",
  "view.netlist": "Generate the SPICE netlist of this schematic and show it.",
  "view.log": "Show the simulator's output log.",
  "view.panelMeas": "Show the .meas results of the last simulation.",
  "view.panelOp": "Show node voltages and currents from the last .op analysis.",
  "view.componentsPanel": "Show or hide the Components and Project panel on the left.",
  "view.propertiesPanel": "Show or hide the Properties panel on the right.",
  "view.bottomPanel": "Show or hide the Problems / Log / Netlist panel at the bottom.",
  "view.resetLayout": "Put every panel back where it started.",
  "view.toggleTheme": "Switch between the light and dark theme.",
  "view.ribbon": "Show only the ribbon's tab names, for more drawing space.",
  "view.classicToolbar": "Use a compact LTspice-style menu bar and toolbar instead of the ribbon.",
  "wave.addTrace": "Choose node voltages and currents to plot, or type an expression.",
  "wave.deleteMode": "Click traces to remove them.",
  "wave.selectSteps": "Choose which .step runs are shown.",
  "wave.zoomFit": "Zoom to show all the data.",
  "wave.autorangeY": "Rescale the vertical axis to fit the visible traces.",
  "wave.placeCursor": "Attach a measurement cursor to the active trace.",
  "wave.clearCursors": "Remove all cursors.",
  "wave.addPaneAbove": "Add an empty plot pane above the active one.",
  "wave.addPaneBelow": "Add an empty plot pane below the active one.",
  "wave.deletePane": "Delete the active plot pane.",
  "wave.syncX": "Keep the horizontal axes of all panes in step.",
  "wave.fft": "Show the spectrum of the active trace.",
  "wave.logAxes": "Logarithmic axes (AC analyses use a log frequency axis automatically).",
  "wave.manualLimits": "Type exact axis limits.",
  "wave.exportCsv": "Save the plotted data as text or CSV.",
  "wave.savePlt": "Save the traces and axes as a .plt plot settings file.",
  "wave.openPlt": "Load traces and axes from a .plt file.",
  "app.settings": "Theme, simulator, symbol library and keyboard options.",
  "app.keymap": "See and change keyboard shortcuts (LTspice 26 or classic keys).",
  "app.commandPalette": "Search every command by name.",
  "sch.openSheetSymbol": "Open (or create) the symbol of this sheet, for hierarchical designs.",
  "sym.addPin": "Add a pin or port to the symbol.",
  "sym.attributes": "Edit the symbol's attributes (Prefix, Value, SpiceModel…).",
  "net.createSymbol": "Make a symbol for the .subckt at the cursor (one pin per port) so the model can be placed on a schematic.",
  "net.openInclude": "Open the file named by the .include or .lib line at the cursor (Ctrl+click a path does the same).",
  "net.gotoDefinition": "Jump to the .subckt, .model or .param the name at the cursor refers to (F12, or Ctrl+click).",
  "net.expandedListing": "Show this netlist with every included file written out in place.",
  "net.helpAnalysis": "Compose or edit the analysis command (.tran, .ac, .dc, .op, .noise, .tf) with a dialog.",
  "net.helpStep": "Compose or edit a .step sweep with a dialog.",
  "net.helpMeas": "Compose or edit a .meas measurement with a dialog.",
  "net.helpInclude": "Compose an .include or .lib line, browsing for the file.",
  "net.helpStatement": "Compose a .param, .ic, .nodeset, .options, .temp or .func statement.",
  "net.zoomIn": "Make the netlist text larger (Ctrl+=).",
  "net.zoomOut": "Make the netlist text smaller (Ctrl+-).",
  "net.wrap": "Wrap long lines to the window width.",
  "sch.exportSubckt": "Write this sheet as a .subckt model file, for use in other designs or simulators.",
  "sch.upToParent": "Go back to the sheet that contains this block.",
  "sch.syncBlockSymbol": "Add and remove pins of this sheet's block symbol so they match its ports, keeping your drawing.",
  "sym.createSheet": "Create the schematic sheet for this block symbol, with a port for each pin.",
  "sym.lineStyle": "Choose the line style (solid, dashed, dotted…) and width for new and selected shapes.",
};
