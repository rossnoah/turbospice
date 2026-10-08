/**
 * Menu structure per editor context, mirroring LTspice's per-document menus
 *: File/Edit/Hierarchy/View/Simulate/Tools/Window/Help
 * for schematics, Plot Settings for waveforms, and so on. Items reference
 * command ids; labels default to the command title.
 */
import type { Context } from "../commands/registry";

export type MenuItemSpec =
  | { command: string; label?: string }
  | { separator: true }
  | { submenu: string; items: MenuItemSpec[] }
  | { recent: true }
  | { native: "cut" | "copy" | "paste" | "selectAll" };

export interface MenuSpec {
  label: string;
  items: MenuItemSpec[];
}

const sep: MenuItemSpec = { separator: true };
const c = (command: string, label?: string): MenuItemSpec => ({ command, label });

function fileMenu(ctx: Context | null): MenuSpec {
  return {
    label: "File",
    items: [
      c("file.new"),
      c("file.newSymbol"),
      c("file.newNetlist"),
      c("file.open"),
      { recent: true },
      sep,
      c("file.save", ctx === "waveform" ? "Save Plot Settings" : undefined),
      c("file.saveAs", ctx === "waveform" ? "Save Plot Settings As…" : undefined),
      c("file.close"),
      sep,
      c("file.print"),
      ...(ctx === "waveform" ? [sep, c("wave.exportCsv", "Export Data as Text…")] : []),
      ...(ctx === "schematic" ? [sep, c("sch.exportPng", "Export as PNG…"), c("sch.exportSvg", "Export as SVG…")] : []),
    ],
  };
}

const viewCommon: MenuItemSpec[] = [c("view.toolbar"), c("view.statusbar"), c("view.toggleTheme"), c("app.commandPalette")];

const simulateMenu = (extra: MenuItemSpec[] = []): MenuSpec => ({
  label: "Simulate",
  items: [c("sim.run", "Run"), c("sim.stop", "Stop"), ...extra, sep, c("sim.settings")],
});

const toolsMenu: MenuSpec = { label: "Tools", items: [c("app.settings"), c("sch.draftingOptions", "Drafting Options…"), c("app.keymap"), c("view.toggleTheme", "Toggle Color Theme")] };

const windowMenu: MenuSpec = {
  label: "Window",
  items: [
    c("window.tileH"),
    c("window.tileV"),
    c("window.cascade"),
    sep,
    c("window.splitRight"),
    c("window.splitDown"),
    c("window.nextTab"),
    sep,
    c("window.closeAll"),
  ],
};

const helpMenu: MenuSpec = { label: "Help", items: [c("app.keymap", "Keyboard Shortcuts"), c("help.about")] };

export function menuFor(ctx: Context | null): MenuSpec[] {
  switch (ctx) {
    case "schematic":
      return [
        fileMenu(ctx),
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
            c("sch.component", "Component…"),
            sep,
            c("sch.rotate", "Rotate"),
            c("sch.mirror", "Mirror"),
            c("sch.wire", "Draw Wire"),
            c("sch.netname", "Label Net"),
            c("sch.ground", "Place GND"),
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
            c("sch.editSelection", "Edit Properties…"),
            c("sch.attrWindow", "Attribute Window…"),
            c("edit.find", "Find…"),
            {
              submenu: "Draw",
              items: [c("sch.drawLine", "Line"), c("sch.drawRect", "Rectangle"), c("sch.drawCircle", "Ellipse"), c("sch.drawArc", "Arc")],
            },
          ],
        },
        {
          label: "Hierarchy",
          items: [
            c("sch.openSheetSymbol", "Open This Sheet's Symbol"),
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
            c("sch.zoomArea", "Zoom Area"),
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
            c("sch.problems", "Show Problems"),
            sep,
            c("view.netlist"),
            c("view.log"),
            sep,
            ...viewCommon,
          ],
        },
        simulateMenu([c("sch.resetT0", "Clear Waveforms"), sep, c("sch.configureAnalysis", "Configure Analysis…")]),
        { ...toolsMenu, items: [...toolsMenu.items, sep, c("sch.copyImage", "Copy Bitmap to Clipboard")] },
        windowMenu,
        helpMenu,
      ];
    case "symbol":
      return [
        fileMenu(ctx),
        {
          label: "Edit",
          items: [
            c("sym.undo", "Undo"),
            c("sym.redo", "Redo"),
            sep,
            { submenu: "Attributes", items: [c("sym.attributes", "Edit Attributes…"), c("sym.attrWindow", "Attribute Window…")] },
            c("sym.addPin", "Add Pin/Port…"),
            sep,
            c("sym.move", "Move"),
            c("sym.drag", "Stretch"),
            c("sym.rotate", "Rotate"),
            c("sym.mirror", "Mirror"),
            c("sym.delete", "Delete"),
            c("sym.duplicate", "Duplicate"),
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
            c("sym.zoomArea", "Zoom Area"),
            c("sym.zoomBack", "Zoom Back"),
            c("sym.zoomFit", "Zoom to Fit"),
            sep,
            c("sym.anchors", "Mark Object Anchors"),
            c("sym.grid", "Show Grid"),
            sep,
            c("sym.pinTable", "Pin Order…"),
            sep,
            ...viewCommon,
          ],
        },
        toolsMenu,
        windowMenu,
        helpMenu,
      ];
    case "waveform":
      return [
        fileMenu(ctx),
        { label: "Edit", items: [c("wave.undo", "Undo"), c("wave.redo", "Redo"), sep, { native: "cut" }, { native: "copy" }, { native: "paste" }] },
        {
          label: "View",
          items: [c("wave.zoomArea", "Zoom Area"), c("wave.zoomBack", "Zoom Back"), c("wave.zoomFit", "Zoom to Fit"), sep, c("view.log"), sep, ...viewCommon],
        },
        {
          label: "Plot Settings",
          items: [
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
            c("wave.markPoints", "Mark Data Points"),
            sep,
            c("wave.autorangeY", "Autorange Y-axis"),
            c("wave.manualLimits", "Manual Limits…"),
            sep,
            {
              submenu: "Notes & Annotations",
              items: [
                c("wave.labelCursor", "Label Cursor Position"),
                c("wave.placeText", "Place Text"),
                c("wave.drawLine", "Draw Line"),
                c("wave.drawBox", "Draw Box"),
                c("wave.move", "Move"),
                c("wave.stretch", "Stretch"),
                c("wave.duplicate", "Duplicate"),
              ],
            },
            sep,
            c("wave.openPlt", "Open Plot Settings File…"),
            c("wave.savePlt", "Save Plot Settings As…"),
            c("wave.reloadPlt", "Reload Plot Settings"),
          ],
        },
        { ...simulateMenu(), label: "Simulation" },
        toolsMenu,
        windowMenu,
        helpMenu,
      ];
    case "netlist":
      return [
        fileMenu(ctx),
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
            c("net.find", "Find…"),
            c("net.gotoLine", "Go to Line…"),
            c("net.gotoDefinition", "Go to Definition"),
            sep,
            c("net.openInclude", "Open .inc/.lib File"),
            c("net.createSymbol", "Create Symbol"),
            {
              submenu: "Help me Edit",
              items: [
                c("net.helpAnalysis", "Analysis Command…"),
                c("net.helpInclude", ".inc/.lib Statement…"),
                c("net.helpStep", ".step Command…"),
                c("net.helpMeas", ".meas Statement…"),
                c("net.helpStatement", ".ic/.param/etc. Statement…"),
              ],
            },
          ],
        },
        { label: "View", items: [c("view.log"), c("net.expandedListing", "Generate Expanded Listing"), sep, c("net.zoomIn", "Larger Text"), c("net.zoomOut", "Smaller Text"), c("net.zoomReset", "Reset Text Size"), c("net.wrap", "Wrap Long Lines"), sep, ...viewCommon] },
        simulateMenu(),
        toolsMenu,
        windowMenu,
        helpMenu,
      ];
    default:
      return [
        fileMenu(null),
        { label: "Edit", items: [{ native: "cut" }, { native: "copy" }, { native: "paste" }, { native: "selectAll" }] },
        { label: "View", items: viewCommon },
        toolsMenu,
        windowMenu,
        helpMenu,
      ];
  }
}
