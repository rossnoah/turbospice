/**
 * Every LTspice action (menu items, right-click menus, toolbar buttons,
 * keyboard shortcuts, mouse gestures and Settings tabs) and the TurboSpice
 * command that does the same thing. Source of docs/parity/ACTIONS.md, which
 * menuSpec.test.ts regenerates and checks (`UPDATE_ACTIONS=1 pnpm test`).
 *
 * LTspice facts (menu labels and default keys) are as observed in LTspice
 * 26's UI and its published shortcut list (interop facts only); our wording
 * is our own.
 *
 * Status is computed by the test: `done` when the command is registered and
 * reachable from a menu, the ribbon or a right-click menu (and, for keys,
 * bound to the same key); `planned` when the command id is reserved for a
 * workstream that hasn't landed it; `excluded` with a reason; `unmapped`
 * when we have no plan yet (that count may only go down).
 */
import type { Context } from "./registry";

export type Workstream = "platform" | "edit" | "render" | "components" | "simulate" | "waveform" | "netlist-hier";
export type ActionKind = "menu" | "context" | "toolbar" | "key" | "mouse" | "settings";

export interface LtAction {
  kind: ActionKind;
  /** Where it lives in LTspice ("Schematic › Edit", "Waveform keys"…). */
  where: string;
  /** LTspice's label (or the gesture). */
  ltspice: string;
  /** Keys: default (LTspice 26) and classic, canonical (`Ctrl+R`, `F3`). */
  key?: string;
  classic?: string;
  /** Editor context of a key or gesture. */
  context?: Context;
  /** Our command id; null for gestures handled in the editor or unmapped items. */
  command: string | null;
  /** Who implements it, when it isn't platform's. */
  owner?: Workstream;
  /** Deliberately not reproduced, and why. */
  exclude?: string;
  /** Manual status for gestures (no command to check). */
  status?: "done" | "partial" | "planned";
  /** Where it's tested (defaults by kind). */
  test?: string;
  note?: string;
}

const ADI_WEB = "Links to Analog Devices' web services; TurboSpice has its own project page (Help › TurboSpice on the Web).";

type Opt = Partial<Omit<LtAction, "kind" | "where" | "ltspice" | "command">>;
const mk =
  (kind: ActionKind) =>
  (where: string, ltspice: string, command: string | null, opt: Opt = {}): LtAction => ({ kind, where, ltspice, command, ...opt });
const menu = mk("menu");
const ctx = mk("context");
const tool = mk("toolbar");

// ---------------------------------------------------------------- menus

const FILE = "File (all editors)";
const fileMenu: LtAction[] = [
  menu(FILE, "New Schematic", "file.new"),
  menu(FILE, "New Symbol", "file.newSymbol"),
  menu(FILE, "Open...", "file.open"),
  menu(FILE, "Open Examples...", "file.openExamples", { test: "e2e platform.spec: examples gallery" }),
  menu(FILE, "New Library › Capacitor", null, { exclude: "LTspice component-database editors (.cap/.ind/.res lists) are not reproduced; parts come from model libraries and the part pickers." }),
  menu(FILE, "New Library › Inductor", null, { exclude: "See New Library › Capacitor." }),
  menu(FILE, "New Library › Resistor", null, { exclude: "See New Library › Capacitor." }),
  menu(FILE, "Save", "file.save"),
  menu(FILE, "Save As...", "file.saveAs"),
  menu(FILE, "Close", "file.close"),
  menu(FILE, "Print...", "file.print", { test: "e2e platform.spec: print dialog" }),
  menu(FILE, "Print Preview", "file.printPreview"),
  menu(FILE, "Print Setup...", "file.print", { note: "Paper and orientation are in the Print dialog." }),
  menu(FILE, "Print Monochrome", "file.printMonochrome"),
  menu(FILE, "Recent File (MRU list)", "file.clearRecent", { note: "File › Open Recent submenu; Clear Recent." }),
  menu(FILE, "Exit", "file.exit", { note: "Windows and Linux; macOS uses TurboSpice › Quit." }),
  menu("Waveform › File", "Export data as text", "wave.exportCsv", { owner: "waveform" }),
  menu("Waveform › File", "Execute .MEAS Script", "sim.runMeasFile", { owner: "simulate", note: "Runs a .meas file against the open waveform (also Measurements › Run .meas file…)." }),
  menu("Waveform › File", "Convert to Fast Access", "wave.convertFastAccess", { owner: "waveform", note: "P1-48 lazy loading may make this unnecessary." }),
];

const VIEW = "View (all editors)";
const viewMenu: LtAction[] = [
  menu(VIEW, "Toolbar", "view.toolbar"),
  menu(VIEW, "Status Bar", "view.statusbar"),
  menu(VIEW, "Window Tabs", "view.windowTabs"),
];

const TOOLS = "Tools (all editors)";
const toolsMenu: LtAction[] = [
  menu(TOOLS, "Settings", "app.settings"),
  menu(TOOLS, "Color Preferences", "app.colorPreferences", { owner: "render", note: "Opens the Colors settings pane (P1-04)." }),
  menu(TOOLS, "Configure Third-Party AI Assistants...", "app.connectAi"),
  menu(TOOLS, "Update components", null, { exclude: "Downloads ADI's component library; TurboSpice ships its own and reads an installed LTspice library in place." }),
  menu("Schematic › Tools", "Copy bitmap to Clipboard", "sch.copyImage", { owner: "render" }),
  menu("Schematic › Tools", "Write image to .emf file", "sch.exportPng", { owner: "render", note: "PNG and SVG (sch.exportSvg) instead of EMF." }),
  menu("Schematic › Tools", "Export Netlist", "sch.exportPcbNetlist", { owner: "netlist-hier" }),
  menu("Waveform › Tools", "Copy Graph Image to Clipboard", "wave.copyImage", { owner: "waveform" }),
  menu("Waveform › Tools", "Write image to .emf file", "wave.exportPng", { owner: "waveform", note: "PNG and SVG (wave.exportSvg) instead of EMF." }),
  menu("Symbol › Tools", "Copy bitmap to Clipboard", "sym.copyImage", { owner: "render" }),
];

const WINDOW = "Window (all editors)";
const windowMenu: LtAction[] = [
  menu(WINDOW, "Tile Horizontally", "window.tileH"),
  menu(WINDOW, "Tile Vertically", "window.tileV"),
  menu(WINDOW, "Cascade", "window.cascade", { note: "Tabs replace overlapping MDI windows: Cascade merges every pane back into one tab strip." }),
  menu(WINDOW, "Close Everything", "window.closeAll"),
  menu(WINDOW, "Arrange Icons", null, { exclude: "No minimised MDI windows to arrange: documents are tabs." }),
];

const HELP = "Help (all editors)";
const helpMenu: LtAction[] = [
  menu(HELP, "LTspice Help", "help.contents", { test: "e2e platform.spec: F1 help" }),
  menu(HELP, "Keyboard Shortcut Cheat Sheet", "help.cheatSheet", { test: "e2e platform.spec: cheat sheet" }),
  menu(HELP, "Get Support on EngineerZone", "help.website", { note: ADI_WEB }),
  menu(HELP, "Go to Analog.com", null, { exclude: ADI_WEB }),
  menu(HELP, "Go to myAnalog", null, { exclude: ADI_WEB }),
  menu(HELP, "Show Model Change Log", null, { exclude: "ADI's model library change log; we don't ship ADI models." }),
  menu(HELP, "Show LTspice Change Log", null, { exclude: "LTspice's own release notes." }),
  menu(HELP, "Check for LTspice updates...", null, { exclude: "Updates come with the TurboSpice release; no update server." }),
  menu(HELP, "About LTspice", "help.about"),
];

const SE = "Schematic › Edit";
const schEdit: LtAction[] = [
  menu(SE, "Undo", "sch.undo"),
  menu(SE, "Redo", "sch.redo"),
  menu(SE, "Text", "sch.comment"),
  menu(SE, "SPICE Directive", "sch.directive"),
  menu(SE, "Configure SPICE Analysis", "sch.configureAnalysis"),
  menu(SE, "Resistor", "sch.resistor"),
  menu(SE, "Capacitor", "sch.capacitor"),
  menu(SE, "Inductor", "sch.inductor"),
  menu(SE, "Diode", "sch.diode"),
  menu(SE, "Component", "sch.component"),
  menu(SE, "Rotate", "sch.rotate"),
  menu(SE, "Mirror", "sch.mirror"),
  menu(SE, "Draw Wire", "sch.wire"),
  menu(SE, "Label Net", "sch.netname"),
  menu(SE, "Place GND", "sch.ground"),
  menu(SE, "Place BUS tap", "sch.busTap"),
  menu(SE, "Delete", "sch.delete"),
  menu(SE, "Duplicate", "sch.duplicate"),
  menu(SE, "Move", "sch.move"),
  menu(SE, "Stretch", "sch.drag"),
  menu(SE, "Paste", "sch.paste", { owner: "edit" }),
  menu(SE, "Cut (delete mode)", "sch.cut", { owner: "edit" }),
  menu(SE, "Copy (duplicate mode)", "sch.duplicate"),
  menu(SE, "Draw › Line", "sch.drawLine"),
  menu(SE, "Draw › Rectangle", "sch.drawRect"),
  menu(SE, "Draw › Ellipse", "sch.drawCircle"),
  menu(SE, "Draw › Arc", "sch.drawArc"),
  menu(SE, "Draw › Line Style", "sch.lineStyle", { owner: "edit" }),
];

const SH = "Schematic › Hierarchy";
const schHier: LtAction[] = [
  menu(SH, "Open or Generate this Sheet's Symbol", "sch.openSheetSymbol"),
  menu(SH, "Create a New Blank Symbol", "file.newSymbol"),
  menu(SH, "Create a New Blank Sheet", "file.new"),
  menu(SH, "Generate Subckt Netlist", "sch.exportSubckt", { owner: "netlist-hier", note: "Hierarchy › Export as Subcircuit…" }),
];

const SV = "Schematic › View";
const schView: LtAction[] = [
  menu(SV, "Zoom Area", "sch.zoomArea"),
  menu(SV, "Zoom Back", "sch.zoomBack"),
  menu(SV, "Zoom to Fit", "sch.zoomFit"),
  menu(SV, "Recenter", "sch.recenter", { owner: "edit" }),
  menu(SV, "Show Grid", "sch.grid"),
  menu(SV, "Mark Unconn. Pins", "sch.unconnPins"),
  menu(SV, "Mark Anchors", "sch.anchors"),
  menu(SV, "Bill of Materials › Show on Schematic", "sch.bomShow", { owner: "components" }),
  menu(SV, "Bill of Materials › Paste to clipboard", "sch.bomCopy", { owner: "components" }),
  menu(SV, "Efficiency Report › Show on Schematic", "sch.effReportShow", { owner: "simulate" }),
  menu(SV, "Efficiency Report › Paste to clipboard", "sch.effReportCopy", { owner: "simulate" }),
  menu(SV, "Update and View SPICE Netlist", "view.netlist"),
  menu(SV, "SPICE Output Log", "view.log"),
  menu(SV, "Visible Traces", "sch.visibleTraces", { owner: "waveform" }),
  menu(SV, "Autorange Y-axis", "sch.autorangeY", { owner: "waveform" }),
  menu(SV, "Marching Waves › (Re-)Start", "sim.marchStart", { owner: "simulate" }),
  menu(SV, "Marching Waves › Pause", "sim.marchPause", { owner: "simulate" }),
  menu(SV, "Set Probe Reference", "sch.probeReference", { owner: "simulate", status: "partial", note: "Only from the net right-click menu (Set as Probe Reference); no View-menu command yet." }),
];

const SS = "Schematic › Simulate";
const schSim: LtAction[] = [
  menu(SS, "Run/Pause", "sim.run", { note: "Pause/Resume is P1-30 (simulate)." }),
  menu(SS, "Stop", "sim.stop"),
  menu(SS, "Clear Waveforms", "sch.resetT0"),
  menu(SS, "Efficiency Calculation › Mark Start", "sch.effMarkStart", { owner: "simulate" }),
  menu(SS, "Efficiency Calculation › Mark End", "sch.effMarkEnd", { owner: "simulate" }),
];

const NE = "Netlist editor";
const netMenus: LtAction[] = [
  menu(NE, "Edit › Undo", "net.undo"),
  menu(NE, "Edit › Redo", "net.redo"),
  menu(NE, "View › SPICE Output Log", "view.log"),
  menu(NE, "View › Find", "net.find"),
  menu(NE, "View › Go to line No.", "net.gotoLine"),
  menu(NE, "View › Set Font...", "net.setFont", { owner: "netlist-hier" }),
  menu(NE, "View › Tabstop Width", "net.tabWidth", { owner: "netlist-hier" }),
  menu(NE, "Simulate › Run/Pause", "sim.run"),
  menu(NE, "Simulate › Stop", "sim.stop"),
  menu(NE, "Simulate › Clear Waveforms", "sim.clearWaveforms", { owner: "simulate" }),
];

const WV = "Waveform › View";
const WP = "Waveform › Plot Settings";
const waveMenus: LtAction[] = [
  menu(WV, "Zoom Area", "wave.zoomArea"),
  menu(WV, "Zoom Back", "wave.zoomBack"),
  menu(WV, "Zoom to Fit", "wave.zoomFit"),
  menu(WV, "Recenter", "wave.recenter", { owner: "waveform" }),
  menu(WV, "SPICE Output Log", "view.log"),
  menu(WV, "FFT", "wave.fft", { owner: "waveform", note: "P0-13 adds the FFT dialog." }),
  menu(WP, "Visible Traces", "wave.visibleTraces", { owner: "waveform" }),
  menu(WP, "Add trace", "wave.addTrace"),
  menu(WP, "Delete Traces", "wave.deleteMode"),
  menu(WP, "Select Steps", "wave.selectSteps"),
  menu(WP, "Place Cursor on Active Trace", "wave.placeCursor"),
  menu(WP, "Clear All Cursors", "wave.clearCursors"),
  menu(WP, "Redraw", "wave.redraw"),
  menu(WP, "Add Plot Pane Above Active Pane", "wave.addPaneAbove"),
  menu(WP, "Add Plot Pane Below Active Pane", "wave.addPaneBelow"),
  menu(WP, "Move Active Pane Up", "wave.movePaneUp"),
  menu(WP, "Move Active Pane Down", "wave.movePaneDown"),
  menu(WP, "Delete Active Pane", "wave.deletePane"),
  menu(WP, "Sync. Horiz. Axes", "wave.syncX"),
  menu(WP, "Grid", "wave.grid"),
  menu(WP, "Reset Colors", "wave.resetColors", { owner: "waveform" }),
  menu(WP, "Mark Data Points", "wave.markPoints"),
  menu(WP, "Eye Diagram › Enable", "wave.eye", { owner: "waveform", note: "One Eye Diagram… dialog enables it and sets its properties." }),
  menu(WP, "Eye Diagram › Properties", "wave.eye", { owner: "waveform" }),
  menu(WP, "Undo", "wave.undo"),
  menu(WP, "Redo", "wave.redo"),
  menu(WP, "Autorange Y-axis", "wave.autorangeY"),
  menu(WP, "Manual Limits", "wave.manualLimits"),
  menu(WP, "Autoranging", "wave.autorange", { owner: "waveform" }),
  menu(WP, "Notes & Annotations › Label Curs. Pos.", "wave.labelCursor"),
  menu(WP, "Notes & Annotations › Annotate Phase Margin", "wave.margins", { owner: "waveform", note: "One command marks both margins." }),
  menu(WP, "Notes & Annotations › Annotate Gain Margin", "wave.margins", { owner: "waveform" }),
  menu(WP, "Notes & Annotations › Annotate Steps", "wave.annotateSteps", { owner: "waveform" }),
  menu(WP, "Notes & Annotations › Place Text", "wave.placeText"),
  menu(WP, "Notes & Annotations › Draw Arrow", "wave.drawArrow", { owner: "waveform" }),
  menu(WP, "Notes & Annotations › Draw Line", "wave.drawLine"),
  menu(WP, "Notes & Annotations › Draw Box", "wave.drawBox"),
  menu(WP, "Notes & Annotations › Draw Ellipse", "wave.drawEllipse", { owner: "waveform" }),
  menu(WP, "Notes & Annotations › Line Style/Color", "wave.lineStyle", { owner: "waveform" }),
  menu(WP, "Notes & Annotations › Move", "wave.move"),
  menu(WP, "Notes & Annotations › Stretch", "wave.stretch"),
  menu(WP, "Save Plot Settings As...", "wave.savePlt"),
  menu(WP, "Open Plot Settings File...", "wave.openPlt"),
  menu(WP, "Reload Plot Settings", "wave.reloadPlt"),
  menu(WP, "Edit Plot Defs File", "wave.plotDefs", { owner: "waveform" }),
  menu("Waveform › Simulation", "Run/Pause", "sim.run"),
  menu("Waveform › Simulation", "Stop", "sim.stop"),
];

const SY = "Symbol editor";
const symMenus: LtAction[] = [
  menu(SY, "Edit › Undo", "sym.undo"),
  menu(SY, "Edit › Redo", "sym.redo"),
  menu(SY, "Edit › Attributes › Edit Attributes", "sym.attributes"),
  menu(SY, "Edit › Attributes › Attribute Window", "sym.attrWindow"),
  menu(SY, "Edit › Add Pin/Port", "sym.addPin"),
  menu(SY, "Edit › Move", "sym.move"),
  menu(SY, "Edit › Stretch", "sym.drag"),
  menu(SY, "Edit › Rotate", "sym.rotate"),
  menu(SY, "Edit › Mirror", "sym.mirror"),
  menu(SY, "Edit › Delete", "sym.delete"),
  menu(SY, "Edit › Duplicate", "sym.duplicate"),
  menu(SY, "Hierarchy › Open Schematic", "sym.openSheet"),
  menu(SY, "Draw › Line", "sym.drawLine"),
  menu(SY, "Draw › Rect", "sym.drawRect"),
  menu(SY, "Draw › Ellipse", "sym.drawCircle"),
  menu(SY, "Draw › Arc", "sym.drawArc"),
  menu(SY, "Draw › Line Style", "sym.lineStyle", { owner: "netlist-hier" }),
  menu(SY, "Draw › Text", "sym.text"),
  menu(SY, "View › Zoom In", "sym.zoomIn", { owner: "netlist-hier" }),
  menu(SY, "View › Zoom to Fit", "sym.zoomFit"),
  menu(SY, "View › Zoom Out", "sym.zoomBack"),
  menu(SY, "View › Anchor Points", "sym.anchors"),
  menu(SY, "View › Pin Table", "sym.pinTable"),
];

const LIB = "Component library editors (.cap .ind .res .bead .dio .mos .bjt .jft)";
const libMenus: LtAction[] = [
  ...(
    [
      "Insert",
      "Delete",
      "Modify",
      "Add",
      "Sort+Unique",
    ] as const
  ).map((label) => menu(LIB, `Edit › ${label}`, null, { exclude: "LTspice's component-database list editors are not reproduced; text libraries open in the netlist editor." })),
  menu(LIB, "Undo (text libraries)", "net.undo", { note: "Text libraries (.dio, .mos…) open in the netlist editor." }),
  menu(LIB, "Redo (text libraries)", "net.redo"),
];

// ---------------------------------------------------------------- right-click menus

const RC = "Right-click";
const contextMenus: LtAction[] = [
  ctx(`${RC} › empty window`, "Tile/Cascade/Close Everything/New/Open/Print/Recent/Exit", "window.closeAll", { note: "contextMenuFor('workspace'): right-click the tab strip or the empty workspace." }),
  ctx(`${RC} › empty window`, "Exit", "file.exit"),
  ctx(`${RC} › schematic`, "View › Show .op Data Flags", "sch.showOpFlags", { owner: "simulate" }),
  ctx(`${RC} › schematic`, "Draft › .op Data Label", "sch.opLabel"),
  ctx(`${RC} › schematic`, "Float Window", "window.float", { test: "e2e platform.spec: float window" }),
  ctx(`${RC} › schematic`, "(whole menu)", null, { owner: "edit", status: "done", note: "Right-click empty space, a wire, a part, a text or a label (schematic/contextMenus.ts); Shift+right-click a part for its symbol menu." }),
  ctx(`${RC} › schematic`, "Edit the selected object (ours)", "sch.editSelection", { owner: "edit" }),
  ctx(`${RC} › wire/net`, "Highlight Net", "sch.highlightNet", { owner: "edit", status: "done", note: "In the net menu (not a separate command)." }),
  ctx(`${RC} › wire/net`, "Mark Reference", "sch.markReference", { owner: "simulate", status: "done", note: "Set as / Clear Probe Reference in the net menu." }),
  ctx(`${RC} › wire/net`, "Place .op Data Label", "sch.opLabel"),
  ctx(`${RC} › wire/net`, "Delete Net", "sch.deleteNet", { owner: "edit", status: "done", note: "In the net menu (not a separate command)." }),
  ctx(`${RC} › waveform`, "Zoom to Fit", "wave.zoomFit"),
  ctx(`${RC} › waveform`, "Autorange Y-axis", "wave.autorangeY"),
  ctx(`${RC} › waveform`, "View › Grid", "wave.grid"),
  ctx(`${RC} › waveform`, "View › Mark Data Points", "wave.markPoints"),
  ctx(`${RC} › waveform`, "View › Visible Traces", "wave.visibleTraces", { owner: "waveform" }),
  ctx(`${RC} › waveform`, "View › Select Steps", "wave.selectSteps"),
  ctx(`${RC} › waveform`, "View › FFT", "wave.fft", { owner: "waveform" }),
  ctx(`${RC} › waveform`, "Add Traces", "wave.addTrace"),
  ctx(`${RC} › waveform`, "Place Cursor on Active Trace", "wave.placeCursor"),
  ctx(`${RC} › waveform`, "Add Plot Pane Above", "wave.addPaneAbove"),
  ctx(`${RC} › waveform`, "Add Plot Pane Below", "wave.addPaneBelow"),
  ctx(`${RC} › waveform`, "Move Plot Pane Up", "wave.movePaneUp"),
  ctx(`${RC} › waveform`, "Move Plot Pane Down", "wave.movePaneDown"),
  ctx(`${RC} › waveform`, "Delete this Pane", "wave.deletePane"),
  ctx(`${RC} › waveform`, "Notes › Annotate Phase Margin", "wave.margins", { owner: "waveform", note: "One command marks both margins." }),
  ctx(`${RC} › waveform`, "Notes › Annotate Gain Margin", "wave.margins", { owner: "waveform" }),
  ctx(`${RC} › waveform`, "Notes › Draw Nyquist Unit Circle", "wave.nyquistCircle", { owner: "waveform" }),
  ctx(`${RC} › waveform`, "Edit › Duplicate", "wave.duplicate"),
  ctx(`${RC} › waveform`, "Waveform Settings", "wave.settings", { owner: "waveform" }),
  ctx(`${RC} › waveform`, "(whole menu)", null, { owner: "waveform", status: "done", note: "Right-click the plot (pane menu) or a trace name (trace menu)." }),
  ctx(`${RC} › netlist`, "Open .inc/.lib File", "net.openInclude", { owner: "netlist-hier" }),
  ctx(`${RC} › netlist`, "Create Symbol", "net.createSymbol", { owner: "netlist-hier" }),
  ctx(`${RC} › netlist`, "Help me Edit › Analysis Command", "net.helpAnalysis", { owner: "netlist-hier" }),
  ctx(`${RC} › netlist`, "Help me Edit › .inc/.lib Statement", "net.helpInclude", { owner: "netlist-hier" }),
  ctx(`${RC} › netlist`, "Help me Edit › .step Command", "net.helpStep", { owner: "netlist-hier" }),
  ctx(`${RC} › netlist`, "Help me Edit › .meas Statement", "net.helpMeas", { owner: "netlist-hier" }),
  ctx(`${RC} › netlist`, "Help me Edit › .ic/.param/etc. Statement", "net.helpStatement", { owner: "netlist-hier" }),
  ctx(`${RC} › netlist`, "Generate Expanded Listing", "net.expandedListing", { owner: "netlist-hier" }),
  ctx(`${RC} › netlist`, "Cut / Copy / Paste", null, { status: "done", note: "Native text clipboard items." }),
  ctx(`${RC} › log / text window`, "Find", "net.find"),
  ctx(`${RC} › log / text window`, "Close", "file.close"),
  ctx(`${RC} › SPICE log`, "Plot .step'ed .meas data", "sim.plotMeas", { owner: "simulate" }),
  ctx(`${RC} › generated netlist`, "Edit as Independent Netlist", "net.editAsNetlist", { owner: "simulate", note: "P1-38." }),
  ctx(`${RC} › directive dialog`, "Paste", null, { status: "done", note: "Text fields use the native clipboard." }),
  ctx(`${RC} › Settings › Search Paths`, "Browse", null, { status: "done", note: "Browse… buttons in Settings › Search Paths." }),
  ctx(`${RC} › Settings › Search Paths`, "Disable", null, { status: "done", note: "A checkbox per folder in Settings › Search Paths." }),
  ctx(`${RC} › recent file`, "Open this file", "recent.open"),
  ctx(`${RC} › recent file`, "Show in folder", "recent.reveal"),
  ctx(`${RC} › recent file`, "Remove from this list", "recent.remove"),
  ctx(`${RC} › document tab`, "Close / Close Others / Copy Path / Reveal / Split Right (ours)", "tab.closeOthers", { note: "Beyond LTspice (P2-67)." }),
];

// ---------------------------------------------------------------- toolbar

const TB = "Toolbar";
const toolbar: LtAction[] = [
  tool(TB, "Settings (gear)", "app.settings"),
  tool(TB, "New Schematic", "file.new"),
  tool(TB, "Open", "file.open"),
  tool(TB, "Save", "file.save"),
  tool(TB, "Print", "file.print"),
  tool(TB, "Configure Analysis", "sch.configureAnalysis"),
  tool(TB, "Run", "sim.run"),
  tool(TB, "Halt", "sim.stop"),
  tool(TB, "Tile Vertically", "window.tileV"),
  tool(TB, "Tile Horizontally", "window.tileH"),
  tool(TB, "Cascade", "window.cascade"),
  tool(TB, "Zoom to rectangle", "sch.zoomArea"),
  tool(TB, "Zoom back", "sch.zoomBack"),
  tool(TB, "Zoom to Fit", "sch.zoomFit"),
  tool(TB, "Autorange", "wave.autorangeY"),
  tool(TB, "Pick Visible Traces", "sch.visibleTraces", { owner: "waveform" }),
  tool(TB, "Wire", "sch.wire"),
  tool(TB, "Ground", "sch.ground"),
  tool(TB, "Voltage Source", "sch.voltage"),
  tool(TB, "Current Source", "sch.current"),
  tool(TB, "Resistor", "sch.resistor"),
  tool(TB, "Capacitor", "sch.capacitor"),
  tool(TB, "Inductor", "sch.inductor"),
  tool(TB, "Diode", "sch.diode"),
  tool(TB, "Component", "sch.component"),
  tool(TB, "Label Net", "sch.netname"),
  tool(TB, "Text", "sch.comment"),
  tool(TB, "SPICE Directive", "sch.directive"),
  tool(TB, "Delete Mode", "sch.delete"),
  tool(TB, "Duplicate Mode", "sch.duplicate"),
  tool(TB, "Move Mode", "sch.move"),
  tool(TB, "Stretch Mode", "sch.drag"),
  tool(TB, "Rotate", "sch.rotate"),
  tool(TB, "Mirror", "sch.mirror"),
  tool(TB, "Undo", "sch.undo"),
  tool(TB, "Redo", "sch.redo"),
  tool(TB, "Find", "edit.find", { note: "Schematic find is P1-15 (edit)." }),
  tool(TB, "AI Assistant", "app.connectAi", { note: "LTspice opens its own assistant; ours connects your assistant over MCP." }),
];

// ---------------------------------------------------------------- keyboard

type KeyRow = [label: string, def: string | null, classic: string | null, command: string, owner?: Workstream];
const keys = (context: Context, where: string, rows: KeyRow[]): LtAction[] =>
  rows.map(([label, def, classic, command, owner]) => ({
    kind: "key",
    where,
    ltspice: label,
    key: def ?? undefined,
    classic: classic ?? undefined,
    context,
    command,
    owner,
  }));

const schematicKeys = keys("schematic", "Schematic keys", [
  ["New Schematic", "Ctrl+N", "Ctrl+N", "file.new"],
  ["Open", "Ctrl+O", "Ctrl+O", "file.open"],
  ["Save", "Ctrl+S", "Ctrl+S", "file.save"],
  ["Save As", "Ctrl+Shift+S", "Ctrl+Shift+S", "file.saveAs"],
  ["Close File", "Ctrl+W", "Ctrl+W", "file.close"],
  ["Print", "Ctrl+P", "Ctrl+P", "file.print"],
  ["Search", "Ctrl+F", "Ctrl+F", "edit.find"],
  ["Configure Analysis", "A", null, "sch.configureAnalysis"],
  ["Run/Pause Simulation", "Alt+R", null, "sim.run"],
  ["Stop Simulation", "Alt+S", "Ctrl+H", "sim.stop"],
  ["View SPICE Log", "Ctrl+L", "Ctrl+L", "view.log"],
  ["Zoom Area", "Z", "Ctrl+Z", "sch.zoomArea"],
  ["Zoom Out", "Shift+Z", "Ctrl+B", "sch.zoomBack"],
  ["Zoom to Fit", "Space", "Space", "sch.zoomFit"],
  ["Draw Wire", "W", "F3", "sch.wire"],
  ["Place Ground", "G", "G", "sch.ground"],
  ["Place Voltage Source", "V", "V", "sch.voltage"],
  ["Place Current Source", "I", "I", "sch.current"],
  ["Place Resistor", "R", "R", "sch.resistor"],
  ["Place Capacitor", "C", "C", "sch.capacitor"],
  ["Place Inductor", "L", "L", "sch.inductor"],
  ["Place Diode", "D", "D", "sch.diode"],
  ["Place Component", "P", "F2", "sch.component"],
  ["Place Netname", "N", "F4", "sch.netname"],
  ["Place Comment Text", "T", "T", "sch.comment"],
  ["Place SPICE Directive", ".", "S", "sch.directive"],
  ["Move Mode", "M", "F7", "sch.move"],
  ["Stretch Mode", "S", "F8", "sch.drag"],
  ["Rotate", "Ctrl+R", "Ctrl+R", "sch.rotate"],
  ["Mirror", "Ctrl+E", "Ctrl+E", "sch.mirror"],
  ["Delete Mode", "Backspace", "F5", "sch.delete"],
  ["Duplicate Mode", "Ctrl+C", "F6", "sch.duplicate"],
  ["Undo", "Ctrl+Z", "F9", "sch.undo"],
  ["Redo", "Ctrl+Shift+Z", "Shift+F9", "sch.redo"],
  ["Draw Lines", null, null, "sch.drawLine"],
  ["Draw Rectangles", null, null, "sch.drawRect"],
  ["Draw Circles", null, null, "sch.drawCircle"],
  ["Draw Arcs", null, null, "sch.drawArc"],
  ["Schematic Grid", "Ctrl+G", "Ctrl+G", "sch.grid"],
  ["Show/Hide Unconn Pin Marks", "Ctrl+U", "U", "sch.unconnPins"],
  ["Show/Hide Text Anchor Marks", "Ctrl+A", "A", "sch.anchors"],
  ["Reset Sim Waveform T=0", "0", "0", "sch.resetT0"],
  ["Place BUS Tap", "B", null, "sch.busTap"],
  ["Place COM", "Alt+G", null, "sch.com"],
  ["Show hidden text", "Ctrl+Alt+Shift+U", null, "sch.showHiddenText", "render"],
]);

const symbolKeys = keys("symbol", "Symbol keys", [
  ["Object Anchors", "O", "O", "sym.anchors"],
  ["Place Pin", "P", "P", "sym.addPin"],
  ["Delete Mode", "Backspace", "F5", "sym.delete"],
  ["Duplicate Mode", "Ctrl+C", "F6", "sym.duplicate"],
  ["Move Mode", "M", "F7", "sym.move"],
  ["Stretch Mode", "S", "F8", "sym.drag"],
  ["Undo", "Ctrl+Z", "F9", "sym.undo"],
  ["Redo", "Ctrl+Shift+Z", "Shift+F9", "sym.redo"],
  ["Place Comment Text", "T", "T", "sym.text"],
  ["Draw Lines", "L", "L", "sym.drawLine"],
  ["Draw Rectangles", "R", "R", "sym.drawRect"],
  ["Draw Arcs", "A", "A", "sym.drawArc"],
  ["Draw Circles", "C", "C", "sym.drawCircle"],
  ["Rotate", "Ctrl+R", "Ctrl+R", "sym.rotate"],
  ["Mirror", "Ctrl+E", "Ctrl+E", "sym.mirror"],
  ["Attribute Editor", "Ctrl+A", "Ctrl+A", "sym.attributes"],
  ["Attribute Window", "Ctrl+W", "Ctrl+W", "sym.attrWindow"],
]);

const waveformKeys = keys("waveform", "Waveform keys", [
  ["Zoom Extents", "Space", "Ctrl+E", "wave.zoomFit"],
  ["Zoom Area", "Z", "Ctrl+Z", "wave.zoomArea"],
  ["Zoom Out", "Shift+Z", "Ctrl+B", "wave.zoomBack"],
  ["Vertically Autorange", "Ctrl+Y", "Ctrl+Y", "wave.autorangeY"],
  ["Redraw Window", "F5", null, "wave.redraw"],
  ["Toggle Grid", "Ctrl+G", "Ctrl+G", "wave.grid"],
  ["Delete Mode", "Backspace", "F5", "wave.deleteMode"],
  ["Add Trace", "A", "Ctrl+A", "wave.addTrace"],
  ["Add Pane Above", "P", null, "wave.addPaneAbove"],
  ["Add Pane Below", "B", null, "wave.addPaneBelow"],
  ["Move Pane Up", "U", null, "wave.movePaneUp"],
  ["Move Pane Down", "D", null, "wave.movePaneDown"],
  ["Undo", "Ctrl+Z", "F9", "wave.undo"],
  ["Redo", "Ctrl+Shift+Z", "Shift+F9", "wave.redo"],
  ["Run/Pause Simulation", "Alt+R", null, "sim.run"],
  ["Stop Simulation", "Alt+S", "Ctrl+H", "sim.stop"],
  ["Open Plot Settings File", "O", null, "wave.openPlt"],
  ["Reload Plot Settings File", "Ctrl+Space", "Space", "wave.reloadPlt"],
  ["Place trace cursor", "C", null, "wave.placeCursor"],
  ["Clear all cursors", "Shift+C", null, "wave.clearCursors"],
  ["Label cursor position", "L", "F4", "wave.labelCursor"],
  ["Place text on the plot", "T", "T", "wave.placeText"],
  ["Draw an arrow on the plot", null, null, "wave.drawArrow", "waveform"],
  ["Draw a line on the plot", "I", "F3", "wave.drawLine"],
  ["Draw a box on the plot", "R", null, "wave.drawBox"],
  ["Draw a circle on the plot", null, null, "wave.drawEllipse", "waveform"],
  ["Annotation Line Style/Color", null, null, "wave.lineStyle", "waveform"],
  ["Duplicate", "Ctrl+C", "F6", "wave.duplicate"],
  ["Move", "M", "F7", "wave.move"],
  ["Stretch", "S", "F8", "wave.stretch"],
  ["Select Steps", "Shift+S", null, "wave.selectSteps"],
  ["View SPICE Log", "Ctrl+L", "Ctrl+L", "view.log"],
]);

const netlistKeys = keys("netlist", "Netlist keys", [
  ["Goto Line Number", "Ctrl+G", "Ctrl+G", "net.gotoLine"],
  ["Run/Pause Simulation", "Alt+R", "Ctrl+R", "sim.run"],
  ["Stop Simulation", "Alt+S", "Ctrl+H", "sim.stop"],
  ["Undo", "Ctrl+Z", "F9", "net.undo"],
  ["Redo", "Ctrl+Shift+Z", "Shift+F9", "net.redo"],
  ["View SPICE Log", "Ctrl+L", "Ctrl+L", "view.log"],
]);

const globalKeys = keys("global", "Global accelerators", [
  ["LTspice Help", "F1", "F1", "help.contents"],
  ["LTspice Help", "Shift+F1", "Shift+F1", "help.contents"],
  ["Find", "Ctrl+F", "Ctrl+F", "edit.find"],
  ["New Schematic", "Ctrl+N", "Ctrl+N", "file.new"],
  ["Open", "Ctrl+O", "Ctrl+O", "file.open"],
  ["Save", "Ctrl+S", "Ctrl+S", "file.save"],
  ["Print", "Ctrl+P", "Ctrl+P", "file.print"],
]);

/** Windows secondary accelerators (Alt+Backspace, Shift+Delete, Ctrl/Shift+Insert), in the schematic. */
const secondaryKeys = keys("schematic", "Secondary accelerators", [
  ["Undo", "Alt+Backspace", "Alt+Backspace", "sch.undo"],
  ["Cut (delete mode)", "Shift+Delete", "Shift+Delete", "sch.cut", "edit"],
  ["Copy (duplicate mode)", "Ctrl+Insert", "Ctrl+Insert", "sch.duplicate"],
  ["Paste", "Shift+Insert", "Shift+Insert", "sch.paste", "edit"],
  ["Cut (delete mode)", "Ctrl+X", "Ctrl+X", "sch.cut", "edit"],
  ["Paste", "Ctrl+V", "Ctrl+V", "sch.paste", "edit"],
]);

// ---------------------------------------------------------------- mouse

const mouse = (where: string, gesture: string, owner: Workstream, status: "done" | "partial" | "planned", note?: string, command: string | null = null): LtAction => ({
  kind: "mouse",
  where,
  ltspice: gesture,
  command,
  owner,
  status,
  note,
});

const gestures: LtAction[] = [
  mouse("Schematic", "Right-click ends the current command (once: drop the wire in progress)", "edit", "done", undefined, "sch.escape"),
  mouse("Schematic", "Drag a box to select several objects in Move/Drag/Delete/Duplicate", "edit", "done"),
  mouse("Schematic", "Click an unconnected pin to start a wire (26.0)", "edit", "done", "P1-11"),
  mouse("Schematic", "Draw a wire through a part to insert it in series", "edit", "partial"),
  mouse("Schematic", "Right-click a part's body: assisted editor", "components", "done"),
  mouse("Schematic", "Right-click a part's text: edit that attribute", "components", "partial"),
  mouse("Schematic", "Ctrl+right-click a part: every attribute", "components", "done", "⌘+right-click on macOS"),
  mouse("Schematic", "Shift+click a text: toggle comment/directive", "edit", "done", "Shift+Alt+click (plain Shift+click extends the selection)"),
  mouse("Schematic", "Ctrl while placing graphics: no grid snap", "edit", "planned", "Gap: graphics always snap to the grid."),
  mouse("Schematic", "Mouse wheel zoom / middle-drag pan", "edit", "done"),
  mouse("Schematic", "Right-click empty space: schematic menu", "edit", "done", "schematic/contextMenus.ts"),
  mouse("Schematic", "Right-click a wire: net menu", "edit", "done", "Net menu, with Set Probe Reference"),
  mouse("Schematic (after a run)", "Click a wire: plot its voltage", "simulate", "done"),
  mouse("Schematic (after a run)", "Click a part: plot its current", "simulate", "done"),
  mouse("Schematic (after a run)", "Drag net to net: differential voltage", "simulate", "done"),
  mouse("Schematic (after a run)", "Alt+click a part: power", "simulate", "done"),
  mouse("Schematic (after a run)", "Alt+click a wire: wire current", "simulate", "done", "P1-17"),
  mouse("Schematic (after a run)", "Click the same probe twice: plot only that trace", "simulate", "done", "P1-17"),
  mouse("Schematic (after .op)", "Hover a net: its voltage in the status bar", "simulate", "done"),
  mouse("Hierarchy", "Right-click a block: open its sheet", "netlist-hier", "done"),
  mouse("Waveform", "Drag a box: zoom", "waveform", "done"),
  mouse("Waveform", "Click a trace name: attach cursor 1", "waveform", "done", "P0-14"),
  mouse("Waveform", "Ctrl+click a trace name: average/RMS", "waveform", "done", "P0-15; ⌘+click on macOS"),
  mouse("Waveform", "Alt+click a trace name: highlight in schematic", "waveform", "done", "wave.crossProbe"),
  mouse("Waveform", "Drag a trace name to another pane (Ctrl copies)", "waveform", "done", "P1-42"),
  mouse("Waveform", "Click an axis: axis dialog", "waveform", "done", "P0-16"),
  mouse("Waveform", "Right-click a trace name: trace menu", "waveform", "done", "P0-14"),
  mouse("Waveform", "Right-click the plot: pane menu", "waveform", "done"),
  mouse("Waveform", "Arrow keys move the cursor (Shift ×10, Ctrl ×100)", "waveform", "done", "P1-41"),
  mouse("Netlist", "Ctrl+click an include path: open it", "netlist-hier", "done", "⌘+click on macOS; also Go to Definition (F12)"),
  mouse("Recent files", "Right-click a recent file: Open / Show in folder / Remove", "platform", "done", "Welcome, File › Open Recent and the backstage", "recent.remove"),
  mouse("Document tabs", "Right-click a tab: Close Others / Copy Path / Reveal / Split / Float", "platform", "done", "Ours (P2-67)", "tab.closeOthers"),
  mouse("Main window", "Right-click the empty workspace: window menu", "platform", "done", "LTspice's ROOT popup", "window.tileH"),
];

// ---------------------------------------------------------------- settings tabs

const settingsTabs: LtAction[] = [
  { kind: "settings", where: "Tools › Settings", ltspice: "Compression", command: "sim.settings", owner: "simulate", status: "done", note: "Settings › Simulator: Compress transient data, ASCII .raw." },
  { kind: "settings", where: "Tools › Settings", ltspice: "Save Defaults", command: "sim.settings", owner: "simulate", status: "done", note: "Settings › Simulator: save device currents, subcircuit voltages and currents." },
  { kind: "settings", where: "Tools › Settings", ltspice: "SPICE", command: "sim.settings", owner: "simulate", status: "done", note: "Settings › Simulator: integration method, tolerances, Newton/gmin/source stepping, with an .options preview." },
  { kind: "settings", where: "Tools › Settings", ltspice: "Schematic (drafting options)", command: "sch.draftingOptions", owner: "edit", status: "done", note: "Settings › Drafting (font, pen, page view, hidden text) and Colors." },
  { kind: "settings", where: "Tools › Settings", ltspice: "Netlist Options", command: null, owner: "netlist-hier", status: "planned", note: "Gap: no pane yet for netlist options (alphabetical order, include path style); the generated netlist follows LTspice defaults." },
  { kind: "settings", where: "Tools › Settings", ltspice: "Search Paths", command: "app.settings", status: "done", note: "Search Paths pane: your files, symbol folders (enable/disable, Browse), library folders, LTspice library, $VAR expansion." },
  { kind: "settings", where: "Tools › Settings", ltspice: "Waveforms", command: "app.settings", owner: "waveform", status: "done", note: "Waveforms pane: plot style (TurboSpice, Classic, Publication), trace and cursor width, grid contrast, background, palette, radians, readout dock, plot labelled nets after a run, marching waveforms, plot.defs. Also Plot Settings › Waveform Settings…." },
  { kind: "settings", where: "Tools › Settings", ltspice: "Operation", command: "app.settings", status: "done", note: "Save before run and delete .raw on close are in Settings › Simulator › Running; settings file Export/Import and Reset all are in the Settings footer's … menu; ribbon icon size is in Settings › General, marching waveforms in Settings › Waveforms." },
  { kind: "settings", where: "Tools › Settings", ltspice: "Hacks!", command: null, exclude: "Deprecated in LTspice itself; its switches are either always on or engine options." },
  { kind: "settings", where: "Tools › Settings", ltspice: "Internet", command: null, exclude: "Update checks and analytics talk to ADI's servers. TurboSpice's own usage data is under Settings › Privacy." },
  { kind: "settings", where: "Tools › Color Preferences", ltspice: "Color Preferences dialog", command: "app.colorPreferences", owner: "render", note: "Colors pane (P1-04)." },
  { kind: "settings", where: "Keyboard Shortcut Editor", ltspice: "Edit / Load from file / Save to file / Restore classic", command: "app.keymap", status: "done", note: "Keyboard pane: profile dropdown (TurboSpice, LTspice 26, LTspice classic, KiCad), per-binding overrides on row hover or right-click, record-a-key search, conflict list with resolution, OS-reserved warnings, JSON Import/Export and printable cheat sheet in the … menu." },
];

export const LTSPICE_ACTIONS: LtAction[] = [
  ...fileMenu,
  ...viewMenu,
  ...toolsMenu,
  ...windowMenu,
  ...helpMenu,
  ...schEdit,
  ...schHier,
  ...schView,
  ...schSim,
  ...netMenus,
  ...waveMenus,
  ...symMenus,
  ...libMenus,
  ...contextMenus,
  ...toolbar,
  ...globalKeys,
  ...schematicKeys,
  ...secondaryKeys,
  ...symbolKeys,
  ...waveformKeys,
  ...netlistKeys,
  ...gestures,
  ...settingsTabs,
];

/** Command ids reserved for other workstreams (planned, not registered yet). */
export function plannedCommandIds(): Set<string> {
  return new Set(LTSPICE_ACTIONS.filter((a) => a.owner && a.owner !== "platform" && a.command).map((a) => a.command!));
}
