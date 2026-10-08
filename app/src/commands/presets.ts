/**
 * Keyboard presets. "default" = LTspice 26 new defaults, "classic" = the
 * legacy LTspice set, both as observed in LTspice 26's UI and its published shortcut list (interop
 * facts only). `Ctrl` means the platform's primary modifier (Cmd on macOS).
 * Entries marked `app` are turbo-spice additions not present in LTspice.
 */
import type { Context } from "./registry";

export interface PresetEntry {
  context: Context;
  command: string;
  default: string[];
  classic: string[];
  /** macOS-only replacement keys (otherwise MAC_PRESET_REMAP applies). */
  mac?: { default: string[]; classic: string[] };
}

const e = (context: Context, command: string, def: string[], classic: string[]): PresetEntry => ({
  context,
  command,
  default: def,
  classic,
});

export const PRESET_TABLE: PresetEntry[] = [
  // ---- Global (app additions + LTspice IDR_MAINFRAME accelerators)
  e("global", "app.commandPalette", ["Ctrl+K", "Ctrl+Shift+P"], ["Ctrl+K", "Ctrl+Shift+P"]), // app
  e("global", "app.settings", ["Ctrl+,"], ["Ctrl+,"]), // app
  // F1 is help (LTspice's IDR_MAINFRAME accelerator); About has no key.
  e("global", "help.contents", ["F1", "Shift+F1"], ["F1", "Shift+F1"]),
  e("global", "help.cheatSheet", ["Ctrl+/"], ["Ctrl+/"]), // app
  e("global", "edit.find", ["Ctrl+F"], ["Ctrl+F"]),
  e("global", "file.print", ["Ctrl+P"], ["Ctrl+P"]),
  e("global", "file.new", ["Ctrl+N"], ["Ctrl+N"]),
  e("global", "file.open", ["Ctrl+O"], ["Ctrl+O"]),
  e("global", "file.save", ["Ctrl+S"], ["Ctrl+S"]),
  e("global", "file.saveAs", ["Ctrl+Shift+S"], ["Ctrl+Shift+S"]),
  e("global", "file.close", ["Ctrl+W"], ["Ctrl+W"]),
  // app: next/previous tab. ⌘Tab is the macOS app switcher, so the physical
  // Control key is used there (Control+Tab is Ctrl+Tab elsewhere), plus the
  // browser-style ⌘⇧] / ⌘⇧[.
  e("global", "window.nextTab", ["Control+Tab", "Ctrl+Shift+]"], ["Control+Tab", "Ctrl+Shift+]"]),
  e("global", "window.prevTab", ["Control+Shift+Tab", "Ctrl+Shift+["], ["Control+Shift+Tab", "Ctrl+Shift+["]),
  e("global", "view.ribbon", ["Ctrl+F1"], ["Ctrl+F1"]), // app (Office: collapse the ribbon)

  // ---- Schematic editor (SchKeyBoardShortCut)
  e("schematic", "sch.configureAnalysis", ["A"], []),
  e("schematic", "sim.run", ["Alt+R"], []),
  e("schematic", "sim.stop", ["Alt+S"], ["Ctrl+H"]),
  e("schematic", "view.log", ["Ctrl+L"], ["Ctrl+L"]),
  e("schematic", "sch.zoomArea", ["Z"], ["Ctrl+Z"]),
  e("schematic", "sch.zoomBack", ["Shift+Z"], ["Ctrl+B"]),
  e("schematic", "sch.zoomFit", ["Space"], ["Space"]),
  e("schematic", "sch.wire", ["W"], ["F3"]),
  e("schematic", "sch.ground", ["G"], ["G"]),
  e("schematic", "sch.voltage", ["V"], ["V"]),
  e("schematic", "sch.current", ["I"], ["I"]),
  e("schematic", "sch.resistor", ["R"], ["R"]),
  e("schematic", "sch.capacitor", ["C"], ["C"]),
  e("schematic", "sch.inductor", ["L"], ["L"]),
  e("schematic", "sch.diode", ["D"], ["D"]),
  e("schematic", "sch.component", ["P"], ["F2"]),
  e("schematic", "sch.netname", ["N"], ["F4"]),
  e("schematic", "sch.comment", ["T"], ["T"]),
  e("schematic", "sch.directive", ["."], ["S"]),
  e("schematic", "sch.move", ["M"], ["F7"]),
  e("schematic", "sch.drag", ["S"], ["F8"]),
  e("schematic", "sch.rotate", ["Ctrl+R"], ["Ctrl+R"]),
  e("schematic", "sch.mirror", ["Ctrl+E"], ["Ctrl+E"]),
  e("schematic", "sch.delete", ["Backspace", "Delete"], ["F5"]),
  e("schematic", "sch.duplicate", ["Ctrl+C", "Ctrl+Insert"], ["F6", "Ctrl+Insert"]),
  // LTspice's global Ctrl+X/Ctrl+V accelerators (Cut = delete mode, Paste =
  // drop the Duplicate buffer) plus the Windows secondary accelerators.
  e("schematic", "sch.cut", ["Ctrl+X", "Shift+Delete"], ["Ctrl+X", "Shift+Delete"]),
  e("schematic", "sch.paste", ["Ctrl+V", "Shift+Insert"], ["Ctrl+V", "Shift+Insert"]),
  e("schematic", "sch.editSelection", [], []), // planned (edit)
  e("schematic", "sch.showHiddenText", ["Ctrl+Alt+Shift+U"], []),
  e("schematic", "sch.undo", ["Ctrl+Z", "Alt+Backspace"], ["F9", "Alt+Backspace"]),
  e("schematic", "sch.redo", ["Ctrl+Shift+Z"], ["Shift+F9"]),
  e("schematic", "sch.drawLine", [], []),
  e("schematic", "sch.drawRect", [], []),
  e("schematic", "sch.drawCircle", [], []),
  e("schematic", "sch.drawArc", [], []),
  e("schematic", "sch.grid", ["Ctrl+G"], ["Ctrl+G"]),
  e("schematic", "sch.unconnPins", ["Ctrl+U"], ["U"]),
  e("schematic", "sch.anchors", ["Ctrl+A"], ["A"]),
  e("schematic", "sch.showHiddenText", ["Ctrl+Alt+Shift+U"], ["Ctrl+Alt+Shift+U"]), // render: show hidden attribute text
  e("schematic", "sch.problems", ["Ctrl+Shift+M"], ["Ctrl+Shift+M"]), // app
  e("schematic", "sch.resetT0", ["0"], ["0"]),
  e("schematic", "sch.busTap", ["B"], []),
  e("schematic", "sch.com", ["Alt+G"], []),
  e("schematic", "sch.escape", ["Escape"], ["Escape"]), // app: leave the current mode
  e("schematic", "sch.paste", ["Ctrl+V", "Shift+Insert"], ["Ctrl+V", "Shift+Insert"]),
  e("schematic", "sch.cut", ["Ctrl+X"], ["Ctrl+X"]), // app
  e("schematic", "sch.editSelection", ["Enter", "F2"], ["Enter"]), // app (Office: edit the selection)
  e("schematic", "sch.editAllAttributes", [], []), // app
  e("schematic", "sch.copy", [], []), // app (Ctrl+C is LTspice's Duplicate, which copies too)
  e("schematic", "sch.selectAll", [], []), // app
  e("schematic", "sch.recenter", [], []),
  e("schematic", "sch.attrWindow", [], []),
  e("schematic", "sch.draftingOptions", [], []),

  // ---- Symbol editor (AsyKeyBoardShortCut)
  e("symbol", "sym.anchors", ["O"], ["O"]),
  e("symbol", "sym.addPin", ["P"], ["P"]),
  e("symbol", "sym.delete", ["Backspace", "Delete"], ["F5"]),
  e("symbol", "sym.duplicate", ["Ctrl+C"], ["F6"]),
  e("symbol", "sym.move", ["M"], ["F7"]),
  e("symbol", "sym.drag", ["S"], ["F8"]),
  e("symbol", "sym.undo", ["Ctrl+Z", "Alt+Backspace"], ["F9", "Alt+Backspace"]),
  e("symbol", "sym.redo", ["Ctrl+Shift+Z"], ["Shift+F9"]),
  e("symbol", "sym.text", ["T"], ["T"]),
  e("symbol", "sym.drawLine", ["L"], ["L"]),
  e("symbol", "sym.drawRect", ["R"], ["R"]),
  e("symbol", "sym.drawArc", ["A"], ["A"]),
  e("symbol", "sym.drawCircle", ["C"], ["C"]),
  e("symbol", "sym.rotate", ["Ctrl+R"], ["Ctrl+R"]),
  e("symbol", "sym.mirror", ["Ctrl+E"], ["Ctrl+E"]),
  e("symbol", "sym.attributes", ["Ctrl+A"], ["Ctrl+A"]),
  e("symbol", "sym.attrWindow", ["Ctrl+W"], ["Ctrl+W"]),
  e("symbol", "sym.zoomFit", ["Space"], ["Space"]), // app
  e("symbol", "sym.zoomArea", ["Z"], ["Ctrl+Z"]), // app
  e("symbol", "sym.zoomBack", ["Shift+Z"], ["Ctrl+B"]),
  e("symbol", "sym.grid", ["Ctrl+G"], ["Ctrl+G"]), // app
  e("symbol", "file.print", ["Ctrl+P"], ["Ctrl+P"]),
  e("symbol", "sym.escape", ["Escape"], ["Escape"]), // app: leave the current mode

  // ---- Waveform viewer (RawKeyBoardShortCut)
  e("waveform", "wave.zoomFit", ["Space"], ["Ctrl+E"]),
  e("waveform", "wave.zoomArea", ["Z"], ["Ctrl+Z"]),
  e("waveform", "wave.zoomBack", ["Shift+Z"], ["Ctrl+B"]),
  e("waveform", "wave.autorangeY", ["Ctrl+Y"], ["Ctrl+Y"]),
  e("waveform", "wave.redraw", ["F5"], []),
  e("waveform", "wave.grid", ["Ctrl+G"], ["Ctrl+G"]),
  e("waveform", "wave.deleteMode", ["Backspace", "Delete"], ["F5"]),
  e("waveform", "wave.addTrace", ["A"], ["Ctrl+A"]),
  e("waveform", "wave.addPaneAbove", ["P"], []),
  e("waveform", "wave.addPaneBelow", ["B"], []),
  e("waveform", "wave.movePaneUp", ["U"], []),
  e("waveform", "wave.movePaneDown", ["D"], []),
  e("waveform", "wave.undo", ["Ctrl+Z", "Alt+Backspace"], ["F9", "Alt+Backspace"]),
  e("waveform", "wave.redo", ["Ctrl+Shift+Z"], ["Shift+F9"]),
  e("waveform", "sim.run", ["Alt+R"], []),
  e("waveform", "sim.stop", ["Alt+S"], ["Ctrl+H"]),
  e("waveform", "wave.openPlt", ["O"], []),
  e("waveform", "wave.reloadPlt", ["Ctrl+Space"], ["Space"]),
  e("waveform", "wave.placeCursor", ["C"], []),
  e("waveform", "wave.clearCursors", ["Shift+C"], []),
  e("waveform", "wave.labelCursor", ["L"], ["F4"]),
  e("waveform", "wave.placeText", ["T"], ["T"]),
  e("waveform", "wave.drawLine", ["I"], ["F3"]),
  e("waveform", "wave.drawBox", ["R"], []),
  e("waveform", "wave.duplicate", ["Ctrl+C"], ["F6"]),
  e("waveform", "wave.move", ["M"], ["F7"]),
  e("waveform", "wave.stretch", ["S"], ["F8"]),
  e("waveform", "wave.selectSteps", ["Shift+S"], []),
  e("waveform", "view.log", ["Ctrl+L"], ["Ctrl+L"]),
  e("waveform", "wave.escape", ["Escape"], ["Escape"]), // app

  // ---- Netlist editor (NetKeyBoardShortCut)
  e("netlist", "net.gotoLine", ["Ctrl+G"], ["Ctrl+G"]),
  e("netlist", "sim.run", ["Alt+R"], ["Ctrl+R"]),
  e("netlist", "sim.stop", ["Alt+S"], ["Ctrl+H"]),
  e("netlist", "sim.nextProblem", ["F8"], ["F8"]),
  e("netlist", "sim.prevProblem", ["Shift+F8"], ["Shift+F8"]),
  e("netlist", "net.undo", ["Ctrl+Z"], ["F9"]),
  e("netlist", "net.find", ["Ctrl+F"], ["Ctrl+F"]),
  e("netlist", "net.redo", ["Ctrl+Shift+Z"], ["Shift+F9"]),
  e("netlist", "view.log", ["Ctrl+L"], ["Ctrl+L"]),
  e("netlist", "net.find", ["Ctrl+F"], ["Ctrl+F"]),
  e("netlist", "net.gotoDefinition", ["F12"], ["F12"]), // app
  e("netlist", "net.zoomIn", ["Ctrl+="], ["Ctrl+="]), // app
  e("netlist", "net.zoomOut", ["Ctrl+-"], ["Ctrl+-"]), // app
  e("netlist", "net.zoomReset", ["Ctrl+0"], ["Ctrl+0"]), // app
];
