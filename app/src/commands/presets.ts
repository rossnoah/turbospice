/**
 * Keyboard profiles.
 *
 * - **TurboSpice** (the default): single-letter tool keys (the same as
 *   LTspice 26's, so LTspice users feel at home) plus the conventions of
 *   the platform (⌘C copy, ⌘D duplicate, ⌘⇧Z / Ctrl+Y redo, Select All,
 *   ⌘G / F3 find next, ⌘Q / Ctrl+Q quit, Ctrl+F4 close on Windows…), with
 *   the LTspice chords that fight those conventions moved aside. See `turbospicePatch` for the audit.
 * - **LTspice 26** and **LTspice classic (XVII/IV)**: LTspice's two built-in
 *   key sets, as observed in LTspice 26's UI and its published shortcut
 *   list (interop facts only).
 * - **KiCad (eeschema)**: our commands mapped to the KiCad 8 Schematic
 *   Editor's default hotkeys where an equivalent exists (from the public
 *   "Actions reference" in docs.kicad.org); other commands keep their
 *   TurboSpice keys unless KiCad uses that key for something else.
 *
 * Keys are canonical (see keymap.ts): `Ctrl` is the primary modifier (⌘ on
 * macOS), `Control` the physical ⌃ key. Entries marked `app` are TurboSpice
 * additions not present in LTspice.
 */
import type { Context } from "./registry";

export type Platform = "mac" | "windows" | "linux";
export type ProfileId = "turbospice" | "ltspice26" | "ltspiceClassic" | "kicad";

export interface ProfileInfo {
  id: ProfileId;
  label: string;
  /** One line for the profile picker. */
  blurb: string;
  /** A few signature keys, shown on the picker cards (canonical keys). */
  sample: { label: string; key: string }[];
}

export const PROFILES: ProfileInfo[] = [
  {
    id: "turbospice",
    label: "TurboSpice",
    blurb: "One-key tools plus your platform's standard shortcuts for copy, paste, undo, redo, find, select all and quit.",
    sample: [
      { label: "Wire", key: "W" },
      { label: "Resistor", key: "R" },
      { label: "Copy", key: "Ctrl+C" },
      { label: "Duplicate", key: "Ctrl+D" },
    ],
  },
  {
    id: "ltspice26",
    label: "LTspice 26",
    blurb: "The default keys of LTspice 26: letters for tools and parts, Alt+R to run.",
    sample: [
      { label: "Wire", key: "W" },
      { label: "Component", key: "P" },
      { label: "Run", key: "Alt+R" },
      { label: "Anchors", key: "Ctrl+A" },
    ],
  },
  {
    id: "ltspiceClassic",
    label: "LTspice classic (XVII/IV)",
    blurb: "The function-key set of LTspice XVII and IV: F3 wire, F5 delete, F9 undo.",
    sample: [
      { label: "Wire", key: "F3" },
      { label: "Delete", key: "F5" },
      { label: "Undo", key: "F9" },
      { label: "Component", key: "F2" },
    ],
  },
  {
    id: "kicad",
    label: "KiCad (eeschema)",
    blurb: "KiCad's Schematic Editor hotkeys: A add symbol, P power, L label, E properties, Home zoom to fit.",
    sample: [
      { label: "Add symbol", key: "A" },
      { label: "Power", key: "P" },
      { label: "Drag", key: "G" },
      { label: "Properties", key: "E" },
    ],
  },
];

export const PROFILE_IDS: ProfileId[] = PROFILES.map((p) => p.id);

export function profileInfo(id: ProfileId): ProfileInfo {
  return PROFILES.find((p) => p.id === id) ?? PROFILES[0];
}

export interface PresetEntry {
  context: Context;
  command: string;
  /** LTspice 26 keys. */
  lt26: string[];
  /** LTspice classic keys. */
  classic: string[];
}

const e = (context: Context, command: string, lt26: string[], classic: string[]): PresetEntry => ({ context, command, lt26, classic });

/** LTspice's two key sets (plus app additions that work in every profile). */
export const LTSPICE_TABLE: PresetEntry[] = [
  // ---- Global (app additions + LTspice IDR_MAINFRAME accelerators)
  e("global", "app.commandPalette", ["Ctrl+K", "Ctrl+Shift+P"], ["Ctrl+K", "Ctrl+Shift+P"]), // app
  e("global", "app.settings", ["Ctrl+,"], ["Ctrl+,"]), // app
  // F1 is help (LTspice's IDR_MAINFRAME accelerator); About has no key.
  e("global", "help.contents", ["F1", "Shift+F1"], ["F1", "Shift+F1"]),
  e("global", "help.cheatSheet", ["Ctrl+/"], ["Ctrl+/"]), // app
  e("global", "edit.find", ["Ctrl+F"], ["Ctrl+F"]),
  e("global", "edit.findNext", [], []), // app
  e("global", "edit.findPrevious", [], []), // app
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
  e("schematic", "sch.editSelection", ["Enter", "F2"], ["Enter"]), // app (Office: edit the selection)
  e("schematic", "sch.editAllAttributes", [], []), // app
  e("schematic", "sch.copy", [], []), // app (Ctrl+C is LTspice's Duplicate, which copies too)
  e("schematic", "sch.selectAll", [], []), // app
  e("schematic", "sch.recenter", [], []),
  e("schematic", "sch.attrWindow", [], []),
  e("schematic", "sch.draftingOptions", [], []),
  e("schematic", "sch.zoomIn", ["Ctrl+="], ["Ctrl+="]), // app
  e("schematic", "sch.zoomOut", ["Ctrl+-"], ["Ctrl+-"]), // app
  e("schematic", "sch.zoomSelection", [], []), // app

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
  e("symbol", "sym.zoomIn", ["Ctrl+="], ["Ctrl+="]), // app
  e("symbol", "sym.zoomOut", ["Ctrl+-"], ["Ctrl+-"]), // app
  e("symbol", "sym.grid", ["Ctrl+G"], ["Ctrl+G"]), // app
  e("symbol", "sym.escape", ["Escape"], ["Escape"]), // app: leave the current mode
  e("symbol", "sym.selectAll", [], []), // app
  e("symbol", "sym.copy", [], []), // app (Ctrl+C is LTspice's Duplicate)
  e("symbol", "sym.cut", [], []), // app
  e("symbol", "sym.paste", [], []), // app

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
  e("netlist", "net.redo", ["Ctrl+Shift+Z"], ["Shift+F9"]),
  e("netlist", "view.log", ["Ctrl+L"], ["Ctrl+L"]),
  e("netlist", "net.find", ["Ctrl+F"], ["Ctrl+F"]),
  e("netlist", "net.gotoDefinition", ["F12"], ["F12"]), // app
  e("netlist", "net.zoomIn", ["Ctrl+="], ["Ctrl+="]), // app
  e("netlist", "net.zoomOut", ["Ctrl+-"], ["Ctrl+-"]), // app
  e("netlist", "net.zoomReset", ["Ctrl+0"], ["Ctrl+0"]), // app
];

/** A profile's raw table: context, command, keys (before platform remaps). */
export interface RawBinding {
  context: Context;
  command: string;
  keys: string[];
}

const RAW = (rows: [Context, string, string[]][]): RawBinding[] => rows.map(([context, command, keys]) => ({ context, command, keys }));

/** The platform's redo keys (⌘⇧Z on macOS; Ctrl+Y and Ctrl+Shift+Z elsewhere). */
export const redoKeys = (p: Platform): string[] => (p === "mac" ? ["Ctrl+Shift+Z"] : ["Ctrl+Y", "Ctrl+Shift+Z"]);

/** Platform conventions shared by the TurboSpice and KiCad profiles (global context). */
function platformGlobals(p: Platform): RawBinding[] {
  return RAW([
    // ⌘Q quits on macOS (the app menu's Quit) and Ctrl+Q on Linux; Windows quits with Alt+F4, which the OS owns.
    ["global", "file.exit", p === "windows" ? [] : ["Ctrl+Q"]],
    // Windows MDI convention: Ctrl+F4 closes the document.
    ["global", "file.close", p === "windows" ? ["Ctrl+W", "Ctrl+F4"] : ["Ctrl+W"]],
    // macOS help is ⌘? (⌘⇧/); F1 everywhere.
    ["global", "help.contents", p === "mac" ? ["F1", "Ctrl+Shift+/"] : ["F1", "Shift+F1"]],
  ]);
}

/**
 * TurboSpice: LTspice 26 plus platform conventions. Rows replace the LTspice 26 keys of that command.
 *
 * Native-shortcut audit (mac / Windows / Linux), REVIEW-2 G-02:
 * - Copy / Cut / Paste are ⌘C ⌘X ⌘V (Ctrl+C/X/V, plus Ctrl+Insert,
 *   Shift+Delete and Shift+Insert on Windows) in every editor. LTspice's
 *   Ctrl+C Duplicate mode moves to ⌘D / Ctrl+D (Finder, Keynote, Figma, KiCad).
 *   In the waveform viewer Copy copies the plot image.
 * - Find Next / Previous are ⌘G / ⇧⌘G on macOS and F3 / Shift+F3 elsewhere;
 *   the grid toggles move to ⌘' / Ctrl+' (Illustrator's Show Grid), and the
 *   netlist's Go to Line is ⌃G on macOS (Ctrl+G stays elsewhere).
 * - Collapse Ribbon is ⌥⌘R on macOS (Office for Mac) and Ctrl+F1 elsewhere
 *   (Office for Windows).
 * - Stop is also ⌘. on macOS (the system-wide "cancel" chord).
 * - Next / previous tab also take Ctrl+PageDown / Ctrl+PageUp off macOS
 *   (browsers, Office, VS Code).
 * - Kept as LTspice muscle memory, with no conflicting platform meaning in a
 *   drawing editor: ⌘R rotate (Preview's Rotate), ⌘E mirror (⌘E "use
 *   selection for Find" only applies to text), ⌘L SPICE log, ⌘U unconnected
 *   pins, and the one-letter tools.
 */
function turbospicePatch(p: Platform): RawBinding[] {
  const redo = redoKeys(p);
  const mac = p === "mac";
  const win = p === "windows";
  const grid = ["Ctrl+'"];
  const stop = mac ? ["Alt+S", "Ctrl+."] : ["Alt+S"];
  return [
    ...platformGlobals(p),
    ...RAW([
      ["global", "edit.findNext", mac ? ["Ctrl+G"] : ["F3"]],
      ["global", "edit.findPrevious", mac ? ["Ctrl+Shift+G"] : ["Shift+F3"]],
      ["global", "view.ribbon", mac ? ["Ctrl+Alt+R"] : ["Ctrl+F1"]],
      ["global", "window.nextTab", mac ? ["Control+Tab", "Ctrl+Shift+]"] : ["Control+Tab", "Ctrl+PageDown", "Ctrl+Shift+]"]],
      ["global", "window.prevTab", mac ? ["Control+Shift+Tab", "Ctrl+Shift+["] : ["Control+Shift+Tab", "Ctrl+PageUp", "Ctrl+Shift+["]],
      ["schematic", "sch.redo", redo],
      ["schematic", "sch.selectAll", ["Ctrl+A"]],
      // Ctrl+A is Select All here; text anchors move to ⌘⇧A / Ctrl+Shift+A.
      ["schematic", "sch.anchors", ["Ctrl+Shift+A"]],
      // Native clipboard keys; LTspice's Ctrl+C Duplicate moves to Ctrl+D.
      ["schematic", "sch.copy", win ? ["Ctrl+C", "Ctrl+Insert"] : ["Ctrl+C"]],
      ["schematic", "sch.duplicate", ["Ctrl+D"]],
      ["schematic", "sch.grid", grid],
      ["schematic", "sim.stop", stop],
      ["symbol", "sym.redo", redo],
      ["symbol", "sym.copy", win ? ["Ctrl+C", "Ctrl+Insert"] : ["Ctrl+C"]],
      ["symbol", "sym.cut", win ? ["Ctrl+X", "Shift+Delete"] : ["Ctrl+X"]],
      ["symbol", "sym.paste", win ? ["Ctrl+V", "Shift+Insert"] : ["Ctrl+V"]],
      ["symbol", "sym.duplicate", ["Ctrl+D"]],
      ["symbol", "sym.grid", grid],
      // Ctrl+A is Select All in every editor; symbol attributes move to ⌘⇧A / Ctrl+Shift+A.
      ["symbol", "sym.selectAll", ["Ctrl+A"]],
      ["symbol", "sym.attributes", ["Ctrl+Shift+A"]],
      // Ctrl+W closes the document everywhere; the attribute window gets W.
      ["symbol", "sym.attrWindow", ["W"]],
      ["waveform", "wave.redo", redo],
      ["waveform", "wave.copyImage", win ? ["Ctrl+C", "Ctrl+Insert"] : ["Ctrl+C"]],
      ["waveform", "wave.duplicate", ["Ctrl+D"]],
      ["waveform", "wave.grid", grid],
      ["waveform", "sim.stop", stop],
      // Ctrl+Y is redo off macOS; autorange gets Y.
      ["waveform", "wave.autorangeY", ["Y"]],
      // Min/Max Cursors (an app tool).
      ["waveform", "wave.minMaxCursors", ["Shift+M"]],
      ["netlist", "net.redo", redo],
      ["netlist", "net.gotoLine", mac ? ["Control+G"] : ["Ctrl+G"]],
      ["netlist", "sim.stop", stop],
    ]),
  ];
}

/**
 * KiCad 8 Schematic Editor default hotkeys mapped to our commands (only
 * where the action is equivalent). Source: docs.kicad.org, Schematic Editor
 * manual, "Actions reference" (public documentation).
 */
function kicadTable(p: Platform): RawBinding[] {
  const redo = p === "mac" ? ["Ctrl+Shift+Z"] : ["Ctrl+Y"];
  return [
    ...platformGlobals(p),
    ...RAW([
      // Common actions
      ["global", "file.new", ["Ctrl+N"]],
      ["global", "file.open", ["Ctrl+O"]],
      ["global", "file.save", ["Ctrl+S"]],
      ["global", "file.saveAs", ["Ctrl+Shift+S"]],
      ["global", "file.print", ["Ctrl+P"]],
      ["global", "edit.find", ["Ctrl+F"]],
      ["global", "app.settings", ["Ctrl+,"]], // Preferences…
      ["global", "help.cheatSheet", ["Ctrl+F1"]], // List Hotkeys…
      // Schematic editor
      ["schematic", "sch.component", ["A"]], // Add Symbol
      ["schematic", "sch.ground", ["P"]], // Add Power
      ["schematic", "sch.wire", ["W"]], // Add Wire
      ["schematic", "sch.busTap", ["Z"]], // Add Wire to Bus Entry
      ["schematic", "sch.netname", ["L"]], // Add Label
      ["schematic", "sch.comment", ["T"]], // Add Text
      ["schematic", "sch.drawLine", ["I"]], // Add Lines
      ["schematic", "sch.editSelection", ["E", "Enter"]], // Properties…
      ["schematic", "sch.rotate", ["R"]], // Rotate Counterclockwise
      ["schematic", "sch.mirror", ["X"]], // Mirror Horizontally
      ["schematic", "sch.move", ["M"]], // Move
      ["schematic", "sch.drag", ["G"]], // Drag
      ["schematic", "sch.delete", ["Delete"]], // Delete
      ["schematic", "sch.duplicate", ["Ctrl+D"]], // Duplicate
      ["schematic", "sch.copy", ["Ctrl+C"]], // Copy
      ["schematic", "sch.cut", ["Ctrl+X"]], // Cut
      ["schematic", "sch.paste", ["Ctrl+V"]], // Paste
      ["schematic", "sch.selectAll", ["Ctrl+A"]], // Select All
      ["schematic", "sch.undo", ["Ctrl+Z"]], // Undo
      ["schematic", "sch.redo", redo], // Redo
      ["schematic", "sch.zoomFit", ["Home"]], // Zoom to Fit
      ["schematic", "sch.zoomBack", ["F2"]], // Zoom Out
      ["schematic", "sch.recenter", ["F4"]], // Center on Cursor
      ["schematic", "sch.upToParent", ["Alt+Backspace"]], // Leave Sheet
      ["schematic", "sch.escape", ["Escape"]],
      // Symbol editor
      ["symbol", "sym.addPin", ["P"]], // Add Pin
      ["symbol", "sym.text", ["T"]], // Add Text
      ["symbol", "sym.attributes", ["E"]], // Properties…
      ["symbol", "sym.rotate", ["R"]],
      ["symbol", "sym.mirror", ["X"]],
      ["symbol", "sym.move", ["M"]],
      ["symbol", "sym.drag", ["G"]],
      ["symbol", "sym.delete", ["Delete"]],
      ["symbol", "sym.duplicate", ["Ctrl+D"]],
      ["symbol", "sym.undo", ["Ctrl+Z"]],
      ["symbol", "sym.redo", redo],
      ["symbol", "sym.zoomFit", ["Home"]],
      ["symbol", "sym.zoomBack", ["F2"]],
      ["symbol", "sym.escape", ["Escape"]],
      // Simulator
      ["waveform", "sim.run", ["R"]], // Run Simulation
      ["waveform", "wave.zoomFit", ["Home"]],
      ["waveform", "wave.zoomBack", ["F2"]],
      ["waveform", "wave.redraw", ["F5"]], // Refresh
      ["waveform", "wave.undo", ["Ctrl+Z"]],
      ["waveform", "wave.redo", redo],
      ["waveform", "wave.escape", ["Escape"]],
      ["netlist", "net.undo", ["Ctrl+Z"]],
      ["netlist", "net.redo", redo],
      ["netlist", "net.find", ["Ctrl+F"]],
    ]),
  ];
}

/**
 * Keys KiCad uses for actions we don't have. Commands that fall back to
 * their TurboSpice keys never take these, so a KiCad hand never triggers a
 * surprise (V is Edit Value in KiCad, not Place Voltage Source).
 */
const KICAD_RESERVED: Record<Context, string[]> = {
  global: ["Ctrl+H", "Ctrl+U", "Ctrl+G", "Ctrl+Y", "Ctrl+Shift+A", "Ctrl+Alt+F", "F3", "Shift+F3", "Ctrl+F5", "Ctrl+Home"],
  schematic: ["B", "C", "D", "F", "H", "J", "N", "O", "Q", "S", "U", "V", "Y", "Shift+N", "`", "~", "Space", "Insert", "Backspace", "Ctrl+E", "Ctrl+L", "Ctrl+Shift+E", "Shift+Space", "/", "F1", "F5", "F8", "PageUp", "PageDown"],
  symbol: ["Y", "V", "U", "F", "Space", "Insert", "Backspace", "F1", "F5"],
  waveform: ["P", "T", "Ctrl+N", "F1"],
  netlist: ["Ctrl+Y"],
};

export type ProfileTable = (p: Platform) => RawBinding[];

/**
 * Windows-only secondary accelerators that make no sense on a Mac keyboard:
 * there is no Insert key, Shift+Delete is not Cut, and ⌥⌫ deletes a word.
 */
export function windowsOnlyKey(command: string, key: string): boolean {
  if (/(^|\+)Insert$/.test(key)) return true;
  if (key === "Shift+Delete" && /\.cut$/.test(command)) return true;
  if (key === "Alt+Backspace" && /\.undo$/.test(command)) return true;
  return false;
}

function ltspice(which: "lt26" | "classic"): ProfileTable {
  return (p) =>
    LTSPICE_TABLE.map((r) => {
      let keys = r[which].filter((k) => p !== "mac" || !windowsOnlyKey(r.command, k));
      // macOS help is ⌘? as well as LTspice's F1 / Shift+F1.
      if (p === "mac" && r.command === "help.contents") keys = [...keys, "Ctrl+Shift+/"];
      return { context: r.context, command: r.command, keys };
    });
}

/** `base` with rows of `patch` replacing the keys of the same (context, command). */
function overlay(base: RawBinding[], patch: RawBinding[]): RawBinding[] {
  const out = base.map((b) => ({ ...b, keys: [...b.keys] }));
  for (const p of patch) {
    const hit = out.find((b) => b.context === p.context && b.command === p.command);
    if (hit) hit.keys = [...p.keys];
    else out.push({ ...p, keys: [...p.keys] });
  }
  return out;
}

const turbospice: ProfileTable = (p) => overlay(ltspice("lt26")(p), turbospicePatch(p));

const kicad: ProfileTable = (p) => {
  const table = kicadTable(p);
  const own = new Set(table.map((b) => `${b.context}|${b.command}`));
  const taken = new Set<string>();
  for (const b of table) for (const k of b.keys) taken.add(`${b.context}|${k}`);
  const out = table.map((b) => ({ ...b, keys: [...b.keys] }));
  // Everything else keeps its TurboSpice keys where KiCad doesn't use the key.
  for (const b of turbospice(p)) {
    if (own.has(`${b.context}|${b.command}`)) continue;
    const reserved = new Set([...KICAD_RESERVED[b.context], ...(b.context === "global" ? [] : KICAD_RESERVED.global)]);
    const keys = b.keys.filter((k) => !taken.has(`${b.context}|${k}`) && !taken.has(`global|${k}`) && !reserved.has(k));
    for (const k of keys) taken.add(`${b.context}|${k}`);
    out.push({ context: b.context, command: b.command, keys });
  }
  return out;
};

export const PROFILE_TABLES: Record<ProfileId, ProfileTable> = {
  turbospice,
  ltspice26: ltspice("lt26"),
  ltspiceClassic: ltspice("classic"),
  kicad,
};
