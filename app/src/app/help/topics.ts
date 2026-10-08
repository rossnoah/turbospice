/**
 * TurboSpice's own help: short topics written from scratch for this app
 * (clean-room: no vendor help text), plus one generated topic per SPICE dot
 * command from our directive notes (netlist/spiceDocText.ts) and syntax
 * catalog.
 */
import { DOT_COMMAND_DOCS } from "../../netlist/spiceDocText";
import { resolveCommand, spiceCatalog } from "../../netlist/spiceAssist";

export interface HelpTopic {
  id: string;
  title: string;
  group: "Guide" | "Editing" | "Simulation" | "Waveforms" | "Directives" | "App";
  /** Paragraphs; lines starting with "- " render as a list, "`…`" as code. */
  body: string[];
  /** Commands mentioned (shown as buttons that run them). */
  commands?: string[];
  keywords?: string;
}

const GUIDE: HelpTopic[] = [
  {
    id: "start",
    title: "Getting started",
    group: "Guide",
    body: [
      "TurboSpice draws schematics, turns them into SPICE netlists and simulates them with its built-in engine. It reads and writes LTspice files (.asc, .asy, .plt, .raw), so existing designs open as they are.",
      "A typical session: create a schematic, place parts, wire them, add an analysis, run, then click wires and parts to plot their voltages and currents.",
      "- New schematic: Home ▸ Schematic, or [[file.new]].",
      "- Place parts: the Insert tab, or the single-letter keys (R, C, L, D, V, G).",
      "- Analysis: Simulate ▸ Configure Analysis (key A).",
      "- Run: Simulate ▸ Run ([[sim.run]]). Results open above the schematic.",
      "Every command is also in the command palette ([[app.commandPalette]]), which searches by name.",
    ],
    commands: ["file.new", "file.openExamples", "sch.configureAnalysis", "sim.run", "app.commandPalette"],
  },
  {
    id: "editing",
    title: "Editing a schematic",
    group: "Editing",
    keywords: "verb noun move drag stretch delete duplicate rotate mirror",
    body: [
      "Editing works command first, then object, as in LTspice: pick Move, Drag, Delete or Duplicate, then click an object or drag a box around several. The tool stays active until you press Esc or right-click.",
      "- Move (M) moves objects and breaks their wires; Drag (S) keeps wires attached.",
      "- Rotate ([[sch.rotate]]) and Mirror ([[sch.mirror]]) act on whatever is following the cursor.",
      "- Duplicate ([[sch.duplicate]]) copies; the copy follows the cursor until you click. Copy ([[sch.copy]]) and Paste ([[sch.paste]]) work between schematics too.",
      "- Undo and Redo: [[sch.undo]] and [[sch.redo]].",
      "Right-click a part's body to edit its value with a guided dialog, or its text to edit the attribute directly. Ctrl+right-click shows every attribute.",
    ],
    commands: ["sch.move", "sch.drag", "sch.delete", "sch.duplicate", "sch.rotate", "sch.mirror"],
  },
  {
    id: "wiring",
    title: "Wires, labels and ground",
    group: "Editing",
    keywords: "wire net label ground port junction",
    body: [
      "Press W, click to start a wire, click again for each corner. Clicking on a pin or another wire connects to it. Right-click once to drop the wire in progress, again to leave the tool.",
      "Drawing a wire straight through a two-pin part inserts the part in series.",
      "Name a net with N: every wire carrying the same label is connected, even without a visible wire. Ground (G) is node 0, the reference for all voltages.",
    ],
    commands: ["sch.wire", "sch.netname", "sch.ground"],
  },
  {
    id: "parts",
    title: "Placing parts",
    group: "Editing",
    keywords: "component library symbol resistor capacitor search",
    body: [
      "R, C, L, D, V and I place the common parts directly. P (Place Component) opens the library browser: type to search every symbol in your folders, ours and an installed LTspice library.",
      "Symbol style (American zigzag or European box resistors) is in Settings ▸ General.",
      "Set where symbols are found in Settings ▸ Search Paths.",
    ],
    commands: ["sch.component", "sch.resistor", "app.settings"],
  },
  {
    id: "directives",
    title: "Directives and comments",
    group: "Editing",
    keywords: "spice directive text comment dot command",
    body: [
      "Text placed with T is a comment: it is only drawn. A SPICE directive (the . key) is copied into the netlist, so you can add analyses, parameters, models and includes right on the sheet.",
      "Press F1 with a directive selected to read about it.",
    ],
    commands: ["sch.directive", "sch.comment"],
  },
  {
    id: "probing",
    title: "Probing results",
    group: "Simulation",
    keywords: "probe plot voltage current click",
    body: [
      "After a run, move the cursor over the schematic: it turns into a probe. Click a wire to plot its voltage, a part's body to plot its current, or drag from one net to another for the voltage between them.",
      "Alt+click a part plots its power. After a .op analysis, hovering a net shows its voltage in the status bar.",
    ],
  },
  {
    id: "waveforms",
    title: "Waveform viewer",
    group: "Waveforms",
    keywords: "plot trace cursor pane zoom",
    body: [
      "Plots open above the schematic. Drag a box to zoom, Space to fit everything, Shift+Z to go back.",
      "- Add Traces (A) lists every saved signal and accepts expressions such as V(out)/V(in).",
      "- Cursors: C attaches one to the active trace; the readout shows values and differences.",
      "- Panes: P and B add panes above and below; drag a trace name to another pane.",
      "Plot settings are saved in a .plt file next to the circuit.",
    ],
    commands: ["wave.addTrace", "wave.placeCursor", "wave.zoomFit", "wave.addPaneAbove"],
  },
  {
    id: "keyboard",
    title: "Keyboard shortcuts",
    group: "App",
    keywords: "keys shortcuts classic preset cheat sheet",
    body: [
      "TurboSpice ships four keyboard profiles: TurboSpice (LTspice 26's one-letter tools with your platform's standard copy, paste, undo and find keys), LTspice 26, LTspice classic (F2 component, F3 wire…) and KiCad. Switch in Settings ▸ Keyboard, where every key can be changed, exported and imported.",
      "Keys are shown the way your platform writes them (⌘ and ⌥ on macOS). Chords the system reserves (Spotlight, Hide) are moved to free keys automatically.",
      "Help ▸ Keyboard Cheat Sheet shows the keys of the editor you're in.",
    ],
    commands: ["help.cheatSheet", "app.keymap"],
  },
  {
    id: "settings",
    title: "Settings",
    group: "App",
    keywords: "options preferences search paths operation",
    body: [
      "Settings are grouped in pages with a search box. Each page has a Reset button. In the desktop app they are stored in settings.json in the app's config folder, and can be exported and imported from the Operation page.",
    ],
    commands: ["app.settings"],
  },
  {
    id: "printing",
    title: "Printing and PDF",
    group: "App",
    keywords: "print pdf export monochrome page",
    body: [
      "File ▸ Print shows a preview of the whole drawing scaled to one page, with orientation, paper, black and white, and a title block. Export PDF writes the same page to a PDF file, which is the most reliable way to print from the desktop app.",
    ],
    commands: ["file.print", "file.exportPdf"],
  },
  {
    id: "ai",
    title: "AI assistants (MCP)",
    group: "App",
    keywords: "mcp claude copilot cursor assistant agent",
    body: [
      "TurboSpice includes an MCP server, so an AI assistant can open schematics, edit them, run simulations and read results. Tools ▸ Connect AI Assistant shows the configuration to paste into Claude Desktop, Claude Code, Cursor or VS Code.",
    ],
    commands: ["app.connectAi"],
  },
];

function directiveTopics(): HelpTopic[] {
  return spiceCatalog.dotCommands.map((c) => {
    const doc = DOT_COMMAND_DOCS[c.name] ?? "";
    return {
      id: `dot:${c.name}`,
      title: c.name,
      group: "Directives" as const,
      keywords: c.aliases.join(" "),
      body: [doc, ...c.syntax.map((s) => "`" + s + "`")].filter(Boolean),
    };
  });
}

let cache: HelpTopic[] | null = null;

export function helpTopics(): HelpTopic[] {
  cache ??= [...GUIDE, ...directiveTopics()];
  return cache;
}

export function findTopic(id: string): HelpTopic | undefined {
  return helpTopics().find((t) => t.id === id);
}

/** The help topic for a word under focus (`.tran`, `.TRAN 1m`, `tran`). */
export function topicForDirective(text: string): HelpTopic | undefined {
  const m = /^\s*[!;]?\s*(\.[a-z]+)/i.exec(text);
  if (!m) return undefined;
  const cmd = resolveCommand(m[1].toLowerCase());
  return cmd ? findTopic(`dot:${cmd.name}`) : undefined;
}

/** Help topics for open dialogs, by dialog title. */
const DIALOG_TOPICS: [RegExp, string][] = [
  [/analysis|simulation command/i, "dot:.tran"],
  [/settings/i, "settings"],
  [/print/i, "printing"],
  [/keyboard/i, "keyboard"],
  [/component|part|symbol/i, "parts"],
  [/ai assistant|mcp/i, "ai"],
  [/trace/i, "waveforms"],
];

export function topicForDialog(title: string): HelpTopic | undefined {
  const hit = DIALOG_TOPICS.find(([re]) => re.test(title));
  return hit ? findTopic(hit[1]) : undefined;
}

export function searchTopics(q: string): HelpTopic[] {
  const s = q.trim().toLowerCase();
  if (!s) return helpTopics();
  return helpTopics().filter((t) => `${t.title} ${t.keywords ?? ""} ${t.body.join(" ")}`.toLowerCase().includes(s));
}
