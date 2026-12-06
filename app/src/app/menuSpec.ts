/**
 * Menu structure per editor context: File/Edit/Hierarchy/View/Simulate/
 * Tools/Window/Help for schematics, Plot Settings for waveforms, and so on, plus the right-click
 * menus. Items reference command ids; labels default to the command title.
 *
 * The spec covers every LTspice action we map (docs/parity/ACTIONS.md), including
 * commands other workstreams have not registered yet: renderers skip items
 * whose command isn't registered (see `visibleItems`), so a menu entry lights
 * up as soon as its command lands.
 */
import { isMac } from "../commands/keymap";
import { revealLabel } from "./platformOps";
import type { Context } from "../commands/registry";

export type MenuItemSpec =
  | { command: string; label?: string }
  | { separator: true }
  | { submenu: string; items: MenuItemSpec[] }
  | { recent: true }
  /** The open documents (Window menu), one item per tab. */
  | { windowList: true }
  | { native: "cut" | "copy" | "paste" | "selectAll" };

export interface MenuSpec {
  label: string;
  items: MenuItemSpec[];
}

const sep: MenuItemSpec = { separator: true };
const c = (command: string, label?: string): MenuItemSpec => ({ command, label });
const sub = (submenu: string, ...items: MenuItemSpec[]): MenuItemSpec => ({ submenu, items });

/** Print/export block shared by File menus and right-click File submenus. */
const printItems: MenuItemSpec[] = [c("file.print", "Print…"), c("file.printPreview", "Print Preview…"), c("file.exportPdf", "Export PDF…"), c("file.printMonochrome", "Print Monochrome")];

function fileMenu(ctx: Context | null): MenuSpec {
  const wave = ctx === "waveform";
  return {
    label: "File",
    items: [
      c("file.new"),
      c("file.newSymbol"),
      c("file.newNetlist"),
      c("file.open"),
      c("file.openExamples"),
      { recent: true },
      sep,
      c("file.save", wave ? "Save Plot Settings" : undefined),
      c("file.saveAs", wave ? "Save Plot Settings As…" : undefined),
      c("file.close"),
      sep,
      ...printItems,
      ...(wave ? [sep, c("wave.exportCsv", "Export Data as Text…"), c("sim.runMeasFile", "Execute .meas Script…"), c("wave.convertFastAccess", "Convert to Fast Access")] : []),
      ...(ctx === "schematic" ? [sep, c("sch.exportPng", "Export as PNG…"), c("sch.exportSvg", "Export as SVG…")] : []),
      sep,
      c("file.exit"),
    ],
  };
}

const viewCommon: MenuItemSpec[] = [
  c("view.toolbar"),
  c("view.statusbar"),
  c("view.windowTabs"),
  sub("Panels", c("view.componentsPanel"), c("view.propertiesPanel"), c("view.bottomPanel"), sep, c("view.resetLayout")),
  c("view.toggleTheme"),
  c("app.commandPalette"),
];

const simulateMenu = (extra: MenuItemSpec[] = []): MenuSpec => ({
  label: "Simulate",
  items: [c("sim.run", "Run/Pause"), c("sim.stop", "Stop"), ...extra, sep, c("sim.settings")],
});

function toolsMenu(ctx: Context | null): MenuSpec {
  const image: MenuItemSpec[] =
    ctx === "schematic"
      ? [c("sch.copyImage", "Copy Image to Clipboard"), c("sch.exportPng", "Export Image (PNG)…"), c("sch.exportSvg", "Export Image (SVG)…")]
      : ctx === "waveform"
        ? [c("wave.copyImage", "Copy Plot Image to Clipboard"), c("wave.exportPng", "Export Plot Image (PNG)…"), c("wave.exportSvg", "Export Plot Image (SVG)…")]
        : ctx === "symbol"
          ? [c("sym.copyImage", "Copy Image to Clipboard")]
          : [];
  return {
    label: "Tools",
    items: [
      ...image,
      ...(image.length ? [sep] : []),
      c("app.settings"),
      c("app.colorPreferences"),
      ...(ctx === "schematic" ? [c("sch.draftingOptions", "Drafting Options…")] : []),
      c("app.keymap"),
      ...(ctx === "schematic" ? [c("sch.exportPcbNetlist", "Export Netlist for PCB…")] : []),
      sep,
      c("app.connectAi"),
      c("view.toggleTheme", "Toggle Color Theme"),
    ],
  };
}

const windowMenu: MenuSpec = {
  label: "Window",
  items: [
    c("window.tileH"),
    c("window.tileV"),
    c("window.cascade"),
    sep,
    c("window.splitRight"),
    c("window.splitDown"),
    c("window.float"),
    c("window.dock"),
    sep,
    c("window.nextTab"),
    c("window.prevTab"),
    c("window.closeOthers"),
    c("window.closeAll"),
    sep,
    { windowList: true },
  ],
};

const helpMenu: MenuSpec = {
  label: "Help",
  items: [
    c("help.contents"),
    c("help.cheatSheet"),
    c("file.openExamples", "Open Examples…"),
    sep,
    c("app.keymap", "Keyboard Shortcuts…"),
    c("help.website"),
    c("help.discord"),
    c("help.github"),
    sep,
    c("help.downloadApp"),
    ...(isMac ? [] : [c("help.checkUpdates")]),
    c("help.about"),
  ],
};

function schematicMenus(): MenuSpec[] {
  return [
    fileMenu("schematic"),
    {
      label: "Edit",
      items: [
        c("sch.undo", "Undo"),
        c("sch.redo", "Redo"),
        sep,
        c("sch.comment", "Text"),
        c("sch.directive", "SPICE Directive"),
        c("sch.configureAnalysis", "Configure Analysis…"),
        c("sch.step", "Parameter Sweep (.step)…"),
        c("sch.opLabel", "Place .op Data Label"),
        sep,
        c("sch.resistor", "Resistor"),
        c("sch.capacitor", "Capacitor"),
        c("sch.inductor", "Inductor"),
        c("sch.diode", "Diode"),
        c("sch.voltage", "Voltage Source"),
        c("sch.current", "Current Source"),
        c("sch.component", "Component…"),
        sep,
        c("sch.rotate", "Rotate"),
        c("sch.mirror", "Mirror"),
        c("sch.wire", "Draw Wire"),
        c("sch.netname", "Label Net"),
        c("sch.ground", "Place GND"),
        c("sch.com", "Place COM"),
        c("sch.busTap", "Place Bus Tap"),
        sep,
        c("sch.delete", "Delete"),
        c("sch.duplicate", "Duplicate"),
        c("sch.move", "Move"),
        c("sch.drag", "Stretch"),
        sep,
        c("sch.cut", "Cut"),
        c("sch.copy", "Copy"),
        c("sch.paste", "Paste"),
        c("sch.selectAll", "Select All"),
        c("sch.editSelection", "Edit Selected…"),
        c("sch.attrWindow", "Attribute Window…"),
        c("edit.find", "Find…"),
        c("edit.findNext", "Find Next"),
        c("edit.findPrevious", "Find Previous"),
        sub("Draw", c("sch.drawLine", "Line"), c("sch.drawRect", "Rectangle"), c("sch.drawCircle", "Ellipse"), c("sch.drawArc", "Arc"), c("sch.lineStyle", "Line Style…")),
      ],
    },
    {
      label: "Hierarchy",
      items: [
        c("sch.openSheetSymbol", "Open or Generate This Sheet's Symbol"),
        c("sch.newBlankSymbol", "Create a New Blank Symbol"),
        c("file.new", "Create a New Blank Sheet"),
        sep,
        c("sch.upToParent", "Up to Parent Sheet"),
        c("sch.syncBlockSymbol", "Update Symbol from Sheet Ports"),
        c("sch.exportSubckt", "Export as Subcircuit…"),
      ],
    },
    {
      label: "View",
      items: [
        c("sch.zoomIn", "Zoom In"),
        c("sch.zoomOut", "Zoom Out"),
        c("sch.zoomArea", "Zoom Area"),
        c("sch.zoomSelection", "Zoom to Selection"),
        c("sch.zoomBack", "Zoom Back"),
        c("sch.zoomFit", "Zoom to Fit"),
        c("sch.recenter", "Recenter"),
        sep,
        c("sch.grid", "Show Grid"),
        c("sch.unconnPins", "Mark Unconnected Pins"),
        c("sch.anchors", "Mark Text Anchors"),
        c("sch.showHiddenText", "Show Hidden Attribute Text"),
        c("sch.pageView", "Page View"),
        c("sch.infoBadges", "Show Info Badges"),
        c("sch.danglingWires", "Flag Dangling Wires"),
        c("sch.declutter", "Tidy Attribute Labels"),
        c("sch.showOpFlags", "Show .op Data Labels"),
        c("sch.problems", "Show Problems"),
        sep,
        sub("Bill of Materials", c("sch.bomShow", "Show on Schematic"), c("sch.bomCopy", "Copy to Clipboard")),
        sub("Efficiency Report", c("sch.effReportShow", "Show on Schematic"), c("sch.effReportCopy", "Copy to Clipboard")),
        c("view.netlist", "Update and View SPICE Netlist"),
        c("view.log"),
        sep,
        c("sch.visibleTraces", "Visible Traces…"),
        c("sch.autorangeY", "Autorange Y-axis"),
        sub("Marching Waveforms", c("sim.marchStart", "(Re-)Start"), c("sim.marchPause", "Pause")),
        c("sch.probeReference", "Set Probe Reference"),
        sep,
        ...viewCommon,
      ],
    },
    simulateMenu([
      c("sch.resetT0", "Clear Waveforms"),
      sub("Efficiency Calculation", c("sch.effMarkStart", "Mark Start"), c("sch.effMarkEnd", "Mark End")),
      sep,
      c("sch.configureAnalysis", "Configure Analysis…"),
    ]),
    toolsMenu("schematic"),
    windowMenu,
    helpMenu,
  ];
}

function symbolMenus(): MenuSpec[] {
  return [
    fileMenu("symbol"),
    {
      label: "Edit",
      items: [
        c("sym.undo", "Undo"),
        c("sym.redo", "Redo"),
        sep,
        sub("Attributes", c("sym.attributes", "Edit Attributes…"), c("sym.attrWindow", "Attribute Window…")),
        c("sym.addPin", "Add Pin/Port…"),
        sep,
        c("sym.move", "Move"),
        c("sym.drag", "Stretch"),
        c("sym.rotate", "Rotate"),
        c("sym.mirror", "Mirror"),
        c("sym.delete", "Delete"),
        c("sym.duplicate", "Duplicate"),
        sep,
        c("sym.cut", "Cut"),
        c("sym.copy", "Copy"),
        c("sym.paste", "Paste"),
        c("sym.selectAll", "Select All"),
      ],
    },
    { label: "Hierarchy", items: [c("sym.openSheet", "Open Schematic"), c("sym.createSheet", "Create Schematic for This Symbol")] },
    {
      label: "Draw",
      items: [c("sym.drawLine", "Line"), c("sym.drawRect", "Rectangle"), c("sym.drawCircle", "Ellipse"), c("sym.drawArc", "Arc"), c("sym.lineStyle", "Line Style…"), sep, c("sym.text", "Text…")],
    },
    {
      label: "View",
      items: [
        c("sym.zoomIn", "Zoom In"),
        c("sym.zoomArea", "Zoom Area"),
        c("sym.zoomBack", "Zoom Out"),
        c("sym.zoomFit", "Zoom to Fit"),
        sep,
        c("sym.anchors", "Anchor Points"),
        c("sym.grid", "Show Grid"),
        sep,
        c("sym.pinTable", "Pin Table…"),
        sep,
        ...viewCommon,
      ],
    },
    toolsMenu("symbol"),
    windowMenu,
    helpMenu,
  ];
}

function waveformMenus(): MenuSpec[] {
  return [
    fileMenu("waveform"),
    {
      label: "View",
      items: [
        c("wave.zoomArea", "Zoom Area"),
        c("wave.zoomBack", "Zoom Back"),
        c("wave.zoomFit", "Zoom to Fit"),
        c("wave.recenter", "Recenter"),
        sep,
        c("view.log"),
        sep,
        c("wave.fft", "FFT…"),
        c("wave.logAxes", "Logarithmic Axes"),
        sep,
        ...viewCommon,
      ],
    },
    {
      label: "Plot Settings",
      items: [
        c("wave.visibleTraces", "Visible Traces…"),
        c("wave.addTrace", "Add Traces…"),
        c("wave.deleteMode", "Delete Traces"),
        c("wave.selectSteps", "Select Steps…"),
        c("wave.placeCursor", "Place Cursor on Active Trace"),
        c("wave.clearCursors", "Clear All Cursors"),
        c("wave.redraw", "Redraw"),
        sep,
        c("wave.addPaneAbove", "Add Pane Above"),
        c("wave.addPaneBelow", "Add Pane Below"),
        c("wave.movePaneUp", "Move Active Pane Up"),
        c("wave.movePaneDown", "Move Active Pane Down"),
        c("wave.deletePane", "Delete Active Pane"),
        c("wave.syncX", "Sync Horizontal Axes"),
        sep,
        c("wave.grid", "Grid"),
        c("wave.resetColors", "Reset Colors"),
        c("wave.markPoints", "Mark Data Points"),
        c("wave.eye", "Eye Diagram…"),
        sep,
        c("wave.undo", "Undo"),
        c("wave.redo", "Redo"),
        sep,
        c("wave.autorangeY", "Autorange Y-axis"),
        c("wave.manualLimits", "Manual Limits…"),
        c("wave.autorange", "Autoranging"),
        sep,
        sub(
          "Notes & Annotations",
          c("wave.labelCursor", "Label Cursor Position"),
          c("wave.margins", "Annotate Gain and Phase Margins"),
          c("wave.annotateSteps", "Annotate Steps"),
          c("wave.placeText", "Place Text"),
          c("wave.drawArrow", "Draw Arrow"),
          c("wave.drawLine", "Draw Line"),
          c("wave.drawBox", "Draw Box"),
          c("wave.drawEllipse", "Draw Ellipse"),
          c("wave.lineStyle", "Line Style/Colour…"),
          c("wave.move", "Move"),
          c("wave.stretch", "Stretch"),
          c("wave.duplicate", "Duplicate"),
        ),
        sep,
        c("wave.savePlt", "Save Plot Settings As…"),
        c("wave.openPlt", "Open Plot Settings File…"),
        c("wave.reloadPlt", "Reload Plot Settings"),
        sep,
        c("wave.plotDefs", "Edit Plot Defs File"),
      ],
    },
    { ...simulateMenu([sub("Marching Waveforms", c("sim.marchStart", "(Re-)Start"), c("sim.marchPause", "Pause"))]), label: "Simulation" },
    toolsMenu("waveform"),
    windowMenu,
    helpMenu,
  ];
}

function netlistMenus(): MenuSpec[] {
  return [
    fileMenu("netlist"),
    {
      label: "Edit",
      items: [
        c("net.undo", "Undo"),
        c("net.redo", "Redo"),
        sep,
        { native: "cut" },
        { native: "copy" },
        { native: "paste" },
        { native: "selectAll" },
        sep,
        c("net.gotoDefinition", "Go to Definition"),
        sep,
        c("net.openInclude", "Open .inc/.lib File"),
        c("net.createSymbol", "Create Symbol"),
        sub(
          "Help me Edit",
          c("net.helpAnalysis", "Analysis Command…"),
          c("net.helpInclude", ".inc/.lib Statement…"),
          c("net.helpStep", ".step Command…"),
          c("net.helpMeas", ".meas Statement…"),
          c("net.helpStatement", ".ic/.param/etc. Statement…"),
        ),
      ],
    },
    {
      label: "View",
      items: [
        c("sch.visibleTraces", "Visible Traces…"),
        sub("Marching Waveforms", c("sim.marchStart", "(Re-)Start"), c("sim.marchPause", "Pause")),
        c("view.log"),
        c("net.expandedListing", "Generate Expanded Listing"),
        sep,
        c("net.find", "Find…"),
        c("net.gotoLine", "Go to Line…"),
        c("net.setFont", "Set Font…"),
        c("net.tabWidth", "Tab Width…"),
        c("net.zoomIn", "Larger Text"),
        c("net.zoomOut", "Smaller Text"),
        c("net.zoomReset", "Reset Text Size"),
        c("net.wrap", "Wrap Long Lines"),
        sep,
        ...viewCommon,
      ],
    },
    simulateMenu([c("sim.clearWaveforms", "Clear Waveforms")]),
    toolsMenu("netlist"),
    windowMenu,
    helpMenu,
  ];
}

export function menuFor(ctx: Context | null): MenuSpec[] {
  switch (ctx) {
    case "schematic":
      return schematicMenus();
    case "symbol":
      return symbolMenus();
    case "waveform":
      return waveformMenus();
    case "netlist":
      return netlistMenus();
    default:
      return [
        fileMenu(null),
        { label: "Edit", items: [{ native: "cut" }, { native: "copy" }, { native: "paste" }, { native: "selectAll" }] },
        { label: "View", items: viewCommon },
        toolsMenu(null),
        windowMenu,
        helpMenu,
      ];
  }
}

// ---------------------------------------------------------------- right-click menus

/**
 * Right-click menus. Each editor workstream
 * shows these from its own view (`ContextMenu` + `contextMenuFor`), so the
 * items and their order live in one place.
 */
export type ContextMenuKind =
  | "workspace"
  | "schematic"
  | "net"
  | "waveform"
  | "netlist"
  | "symbol"
  | "log"
  | "generatedNetlist"
  | "recent"
  | "tab";

const fileSub = (...extra: MenuItemSpec[]) => sub("File", c("file.save"), c("file.saveAs"), c("file.print", "Print…"), c("file.printPreview", "Print Preview…"), c("file.exportPdf", "Export PDF…"), ...extra);

export function contextMenuFor(kind: ContextMenuKind): MenuItemSpec[] {
  switch (kind) {
    case "workspace":
      return [
        c("window.tileH", "Tile Windows Horizontally"),
        c("window.tileV", "Tile Windows Vertically"),
        c("window.cascade", "Merge into Tabs"),
        c("window.closeAll"),
        sep,
        c("file.new"),
        c("file.open"),
        c("file.openExamples"),
        c("file.close"),
        sep,
        ...printItems,
        sep,
        { recent: true },
        sep,
        c("file.exit"),
      ];
    case "schematic":
      return [
        c("sch.configureAnalysis", "Configure Analysis…"),
        c("sim.run", "Run/Pause"),
        c("sim.stop", "Stop"),
        sub(
          "View",
          c("sch.zoomArea", "Zoom Area"),
          c("sch.zoomFit", "Zoom to Fit"),
          c("sch.anchors", "Mark Text Anchors"),
          c("sch.grid", "Show Grid"),
          sep,
          c("sch.visibleTraces", "Visible Traces…"),
          c("sch.showOpFlags", "Show .op Data Labels"),
          sep,
          c("view.netlist", "Update and View SPICE Netlist"),
          c("view.log"),
          sep,
          sub("Efficiency Report", c("sch.effReportShow", "Show on Schematic"), c("sch.effReportCopy", "Copy to Clipboard")),
          sub("Bill of Materials", c("sch.bomShow", "Show on Schematic"), c("sch.bomCopy", "Copy to Clipboard")),
          sep,
          c("sch.copyImage", "Copy Image to Clipboard"),
          c("sch.exportPng", "Export Image (PNG)…"), c("sch.exportSvg", "Export Image (SVG)…"),
        ),
        sub("Edit", c("sch.move", "Move"), c("sch.drag", "Stretch"), c("sch.delete", "Delete"), c("sch.duplicate", "Duplicate"), c("sch.paste", "Paste"), c("sch.undo", "Undo"), c("sch.redo", "Redo")),
        sub(
          "Draft",
          c("sch.wire", "Draw Wire"),
          c("sch.component", "Component…"),
          c("sch.netname", "Label Net"),
          c("sch.directive", "SPICE Directive"),
          c("sch.comment", "Comment Text"),
          c("sch.opLabel", ".op Data Label"),
          c("sch.busTap", "Place Bus Tap"),
        ),
        sub("Draw", c("sch.drawLine", "Line"), c("sch.drawRect", "Rectangle"), c("sch.drawCircle", "Ellipse"), c("sch.drawArc", "Arc"), c("sch.lineStyle", "Line Style…")),
        sub(
          "Waveforms",
          c("sch.visibleTraces", "Visible Traces…"),
          c("sch.autorangeY", "Autorange Y-axis"),
          c("sch.probeReference", "Set Probe Reference"),
          c("sch.resetT0", "Clear Waveforms"),
          sub("Marching Waveforms", c("sim.marchStart", "(Re-)Start"), c("sim.marchPause", "Pause")),
          sub("Efficiency Calculation", c("sch.effMarkStart", "Mark Start"), c("sch.effMarkEnd", "Mark End")),
        ),
        sub("Hierarchy", c("sch.openSheetSymbol", "Open or Generate This Sheet's Symbol")),
        sep,
        fileSub(c("file.openExamples")),
        c("window.float", "Float Window"),
      ];
    case "net":
      return [c("sch.highlightNet", "Highlight Net"), c("sch.netname", "Label Net"), c("sch.markReference", "Mark Reference"), c("sch.opLabel", "Place .op Data Label"), c("sch.deleteNet", "Delete Net")];
    case "waveform":
      return [
        c("wave.zoomFit", "Zoom to Fit"),
        c("wave.autorangeY", "Autorange Y-axis"),
        sub(
          "View",
          c("wave.grid", "Grid"),
          c("wave.markPoints", "Mark Data Points"),
          c("wave.visibleTraces", "Visible Traces…"),
          c("wave.selectSteps", "Select Steps…"),
          c("wave.manualLimits", "Manual Limits…"),
          c("wave.resetColors", "Reset Colors"),
          c("wave.fft", "FFT…"),
          c("view.log"),
          c("wave.plotDefs", "Plot Defs File"),
          c("wave.copyImage", "Copy Image to Clipboard"),
          c("wave.exportPng", "Export Image (PNG)…"), c("wave.exportSvg", "Export Image (SVG)…"),
          c("wave.recenter", "Recenter"),
        ),
        c("wave.addTrace", "Add Traces…"),
        c("wave.placeCursor", "Place Cursor on Active Trace"),
        c("wave.clearCursors", "Clear All Cursors"),
        c("wave.redraw", "Redraw"),
        c("wave.addPaneAbove", "Add Plot Pane Above"),
        c("wave.addPaneBelow", "Add Plot Pane Below"),
        c("wave.movePaneUp", "Move Plot Pane Up"),
        c("wave.movePaneDown", "Move Plot Pane Down"),
        c("wave.deletePane", "Delete This Pane"),
        c("wave.syncX", "Sync Horizontal Axes"),
        sub(
          "Notes & Annotations",
          c("wave.labelCursor", "Cursor Position"),
          c("wave.margins", "Annotate Gain and Phase Margins"),
          c("wave.annotateSteps", "Annotate Steps"),
          c("wave.placeText", "Text"),
          c("wave.drawArrow", "Arrow"),
          c("wave.drawLine", "Line"),
          c("wave.drawBox", "Rectangle"),
          c("wave.drawEllipse", "Ellipse"),
          c("wave.lineStyle", "Line Style/Colour…"),
          c("wave.nyquistCircle", "Draw Nyquist Unit Circle"),
        ),
        sub("Edit", c("wave.move", "Move"), c("wave.stretch", "Stretch"), c("wave.deleteMode", "Delete"), c("wave.duplicate", "Duplicate"), c("wave.undo", "Undo"), c("wave.redo", "Redo")),
        c("wave.copyImage", "Copy Image to Clipboard"),
        sep,
        sub("Marching Waveforms", c("sim.marchStart", "(Re-)Start"), c("sim.marchPause", "Pause")),
        sep,
        sub(
          "File",
          c("file.save", "Save Plot Settings"),
          c("file.saveAs", "Save Plot Settings As…"),
          c("wave.reloadPlt", "Reload Plot Settings"),
          sep,
          c("file.print", "Print…"),
          c("file.printPreview", "Print Preview…"),
          sep,
          c("wave.exportCsv", "Export Data as Text…"),
          c("sim.runMeasFile", "Execute .meas Script…"),
          c("wave.convertFastAccess", "Convert to Fast Access"),
        ),
        c("window.float", "Float Window"),
        c("wave.settings", "Waveform Settings…"),
      ];
    case "netlist":
      return [
        c("sim.run", "Run/Pause"),
        c("sim.stop", "Stop"),
        sub("Marching Waveforms", c("sim.marchStart", "(Re-)Start"), c("sim.marchPause", "Pause"), c("sim.clearWaveforms", "Clear Waveforms")),
        c("sch.visibleTraces", "Visible Traces…"),
        c("view.log", "View SPICE Output Log"),
        sep,
        { native: "cut" },
        { native: "copy" },
        { native: "paste" },
        c("net.undo", "Undo"),
        c("net.redo", "Redo"),
        c("net.find", "Find…"),
        c("net.openInclude", "Open .inc/.lib File"),
        c("net.createSymbol", "Create Symbol"),
        sub(
          "Help Me Edit",
          c("net.helpAnalysis", "Analysis Command…"),
          c("net.helpInclude", ".inc/.lib Statement…"),
          c("net.helpStep", ".step Command…"),
          c("net.helpMeas", ".meas Statement…"),
          c("net.helpStatement", ".ic/.param/etc. Statement…"),
        ),
        c("net.expandedListing", "Generate Expanded Listing"),
        sep,
        fileSub(),
        c("window.float", "Float Window"),
      ];
    case "symbol":
      return [
        c("sym.move", "Move"),
        c("sym.drag", "Stretch"),
        c("sym.delete", "Delete"),
        c("sym.duplicate", "Duplicate"),
        c("sym.addPin", "Add Pin"),
        sub("Attributes", c("sym.attributes", "Edit Attributes…"), c("sym.attrWindow", "Attribute Window…")),
        sub("View", c("sym.zoomFit", "Zoom to Fit"), c("sym.pinTable", "Pin Table…"), c("sym.anchors", "Anchor Points"), sep, c("sym.copyImage", "Copy Image to Clipboard")),
        sub("Draw", c("sym.drawLine", "Line"), c("sym.drawRect", "Rectangle"), c("sym.drawCircle", "Ellipse"), c("sym.drawArc", "Arc"), c("sym.lineStyle", "Line Style…"), c("sym.text", "Text…")),
        c("sym.undo", "Undo"),
        c("sym.redo", "Redo"),
        sub("Hierarchy", c("sym.openSheet", "Open This Symbol's Schematic")),
        sep,
        fileSub(),
        c("window.float", "Float Window"),
      ];
    case "log":
      return [c("net.find", "Find…"), c("sim.plotMeas", "Plot .step'ed .meas Data"), sep, c("file.close", "Close")];
    case "generatedNetlist":
      return [c("net.find", "Find…"), c("net.editAsNetlist", "Edit as Independent Netlist"), sep, c("net.expandedListing", "Generate Expanded Listing"), sep, c("net.openInclude", "Open .inc/.lib File"), sep, c("file.close", "Close")];
    case "recent":
      return [c("recent.open", "Open This File"), c("recent.reveal", revealLabel), c("recent.copyPath", "Copy Path"), c("recent.pin", "Pin to Top"), c("recent.remove", "Remove from This List")];
    case "tab":
      return [
        c("tab.close", "Close"),
        c("tab.closeOthers", "Close Others"),
        c("tab.closeRight", "Close Tabs to the Right"),
        c("window.closeAll", "Close All"),
        sep,
        c("tab.copyPath", "Copy Path"),
        c("tab.reveal", revealLabel),
        sep,
        c("window.splitRight", "Split Right"),
        c("window.splitDown", "Split Down"),
        c("window.float", "Float Window"),
      ];
  }
}

/** Every command id referenced by any menu or right-click menu (for tests and ACTIONS.md). */
export function allMenuCommands(): Set<string> {
  const ids = new Set<string>();
  const walk = (items: MenuItemSpec[]) => {
    for (const it of items) {
      if ("command" in it) ids.add(it.command);
      else if ("submenu" in it) walk(it.items);
      // The Open Recent submenu ends with Clear Recent.
      else if ("recent" in it) ids.add("file.clearRecent");
    }
  };
  for (const ctx of [null, "schematic", "symbol", "waveform", "netlist"] as const) for (const m of menuFor(ctx)) walk(m.items);
  const kinds: ContextMenuKind[] = ["workspace", "schematic", "net", "waveform", "netlist", "symbol", "log", "generatedNetlist", "recent", "tab"];
  for (const k of kinds) walk(contextMenuFor(k));
  return ids;
}

/**
 * Drop items whose command isn't registered (planned commands from other
 * workstreams), empty submenus, and doubled/leading/trailing separators.
 */
export function visibleItems(items: MenuItemSpec[], has: (id: string) => boolean): MenuItemSpec[] {
  const out: MenuItemSpec[] = [];
  for (const it of items) {
    if ("command" in it && !has(it.command)) continue;
    if ("submenu" in it) {
      const inner = visibleItems(it.items, has);
      if (inner.length === 0) continue;
      out.push({ ...it, items: inner });
      continue;
    }
    if ("separator" in it && (out.length === 0 || "separator" in out[out.length - 1])) continue;
    out.push(it);
  }
  while (out.length && "separator" in out[out.length - 1]) out.pop();
  return out;
}
