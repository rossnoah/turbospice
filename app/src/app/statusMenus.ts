/**
 * The status bar's pop-up menus (VS Code style: every item opens a menu of
 * what it can do). Each menu grows upward from its item; clicking the item
 * again closes it. Items are registered commands where one exists, so they
 * show the same icons, shortcuts and enabled state as the ribbon and menus.
 */
import { ClipboardCopy, CircleX, Info, Locate, Network, ScrollText, TriangleAlert } from "lucide-react";
import { setProfile } from "../commands/keymap";
import { PROFILES } from "../commands/presets";
import type { Context } from "../commands/registry";
import type { SchematicController } from "../schematic/controller";
import type { Problem } from "../schematic/diagnostics";
import { toggleProblemsPanel } from "../schematic/liveDiagnostics";
import { activeToolCommand } from "./ribbon/activeTool";
import { settings, updateSettings } from "../settings/settings";
import { openContextMenu, type ContextItem } from "../ui/contextMenu";
import { promptDialog } from "../ui/modal";
import { notify } from "../ui/toast";
import { Store } from "../util/store";
import { panelLayout } from "./layout/panelLayout";
import { showLog, type SimState } from "./simulate";

/** Which status item's menu is open (its item shows pressed). */
export const statusMenuOpen = new Store<string | null>(null);
let closed = { id: "", at: 0 };

/** Pop up `items` above status item `id` (a second click on the item closes it). */
export function openStatusMenu(id: string, anchor: HTMLElement, items: ContextItem[], context?: Context): void {
  // The pointerdown that closed this menu shouldn't reopen it on the click that follows.
  if (closed.id === id && Date.now() - closed.at < 250) return;
  const r = anchor.getBoundingClientRect();
  openContextMenu({ x: r.left, y: r.top - 2 }, items, {
    context,
    label: anchor.title || id,
    above: true,
    onClose: () => {
      closed = { id, at: Date.now() };
      statusMenuOpen.set(null);
    },
  });
  statusMenuOpen.set(id);
}

type Prefix = "sch" | "sym";
const prefixOf = (doc: SchematicController): Prefix => (doc.kind === "symbol" ? "sym" : "sch");
const contextOf = (doc: SchematicController): Context => (doc.kind === "symbol" ? "symbol" : "schematic");

/** Open the menu of a schematic (or symbol) status item. */
export function openDocMenu(id: "tool" | "coords" | "selection" | "problems" | "grid" | "zoom", doc: SchematicController, anchor: HTMLElement): void {
  const items =
    id === "tool"
      ? toolMenu(doc)
      : id === "coords"
        ? coordsMenu(doc)
        : id === "selection"
          ? selectionMenu(doc)
          : id === "problems"
            ? problemsMenu(doc)
            : id === "grid"
              ? gridMenu(doc)
              : zoomMenu(doc);
  openStatusMenu(id, anchor, items, contextOf(doc));
}

const TOOLS: Record<Prefix, (string | null)[]> = {
  sch: ["sch.wire", "sch.component", "sch.ground", "sch.netname", "sch.comment", "sch.directive", null, "sch.move", "sch.drag", "sch.duplicate", "sch.delete"],
  sym: ["sym.addPin", "sym.drawLine", "sym.drawRect", "sym.drawCircle", "sym.drawArc", "sym.text", null, "sym.move", "sym.drag", "sym.duplicate", "sym.delete"],
};

/** The tool item: the tools (the active one checked), and Esc out of it. */
export function toolMenu(doc: SchematicController): ContextItem[] {
  const p = prefixOf(doc);
  const info = doc.editor.modeInfo();
  const active = activeToolCommand(info, p);
  const tools: ContextItem[] = TOOLS[p].map((c) => (c ? { command: c, checked: c === active } : { separator: true }));
  if (info.kind === "none") return tools;
  return [{ command: `${p}.escape`, label: `Leave ${info.label}` }, { separator: true }, ...tools];
}

/** The cursor position: copy it, go to a typed position, recenter. */
export function coordsMenu(doc: SchematicController): ContextItem[] {
  const c = doc.editor.cursorPoint();
  return [
    {
      label: "Copy Position",
      icon: ClipboardCopy,
      iconCommand: "sch.copy",
      disabled: !c,
      run: () => {
        if (!c) return;
        void navigator.clipboard?.writeText(`${c.x}, ${c.y}`).then(
          () => notify(`Copied ${c.x}, ${c.y}`, "info", 1800),
          () => notify("Couldn't copy to the clipboard.", "error"),
        );
      },
    },
    {
      label: "Go to Position…",
      icon: Locate,
      iconCommand: "sch.recenter",
      run: () => void goToPosition(doc),
    },
    { command: "sch.recenter" },
  ];
}

/** Ask for "x, y" (schematic units) and centre the view on it. */
async function goToPosition(doc: SchematicController): Promise<void> {
  const c = doc.editor.cursorPoint();
  const text = await promptDialog("Go to Position", "Position (x, y)", c ? `${c.x}, ${c.y}` : "0, 0");
  if (text === null) return;
  const m = /^\s*(-?\d+(?:\.\d+)?)\s*[, ]\s*(-?\d+(?:\.\d+)?)\s*$/.exec(text);
  if (!m) {
    notify(`"${text}" isn't a position. Type it as x, y (for example 128, -64).`, "warn");
    return;
  }
  doc.recenterAt({ x: Number(m[1]), y: Number(m[2]) });
}

/** The selection: what can be done to it, or Select All with nothing selected. */
export function selectionMenu(doc: SchematicController): ContextItem[] {
  const p = prefixOf(doc);
  const hits = doc.editor.selectedHits();
  if (!hits.length) return [{ command: `${p}.selectAll` }, { command: "edit.find" }];
  const one = hits.length === 1 ? hits[0] : null;
  const net = p === "sch" && one && (one.kind === "wire" || one.kind === "flag");
  return [
    { command: p === "sch" ? "sch.editSelection" : "sym.attributes", bold: true },
    ...(p === "sch" ? [{ command: "sch.zoomSelection" }] : []),
    ...(net ? [{ label: "Highlight Net", icon: Network, iconCommand: "sch.netname", run: () => doc.highlightNet(one.id) }] : []),
    { separator: true },
    { command: `${p}.cut` },
    { command: `${p}.copy` },
    { command: `${p}.duplicate` },
    { command: `${p}.delete` },
    { separator: true },
    { command: `${p}.rotate` },
    { command: `${p}.mirror` },
    { separator: true },
    { command: `${p}.selectAll` },
  ];
}

const SEVERITY_ICON = { error: CircleX, warning: TriangleAlert, info: Info } as const;
const SEVERITY_COLOR = { error: "var(--danger)", warning: "var(--warn)", info: "var(--accent)" } as const;
/** Problems listed in the menu; the rest are in the Problems panel. */
const MENU_PROBLEMS = 10;

/** The problems: each one (click to show it), the panel, and live checking. */
export function problemsMenu(doc: SchematicController): ContextItem[] {
  const live = settings.get().liveDiagnostics;
  const toggleLive: ContextItem = { label: "Check While Editing", checked: live, run: () => updateSettings({ liveDiagnostics: !live }) };
  if (!live) return [toggleLive];
  const problems = doc.diagnostics.problems();
  const shown = problems.slice(0, MENU_PROBLEMS);
  const list: ContextItem[] = shown.map((pr: Problem) => ({
    label: pr.message,
    icon: SEVERITY_ICON[pr.severity],
    color: SEVERITY_COLOR[pr.severity],
    description: pr.message,
    // A problem with no place on the sheet (a missing analysis) opens the panel, where its fix is.
    run: () => (pr.at || pr.ids.length ? doc.diagnostics.reveal(pr) : toggleProblemsPanel(true)),
  }));
  if (problems.length > shown.length) list.push({ label: `All ${problems.length} Problems…`, run: () => toggleProblemsPanel(true) });
  return [...list, { separator: true }, { command: "sch.problems" }, toggleLive];
}

/** The grid item: the grid and the other sheet overlays, and drafting options. */
export function gridMenu(doc: SchematicController): ContextItem[] {
  if (prefixOf(doc) === "sym") return [{ command: "sym.grid" }, { command: "sym.anchors" }];
  return [
    { command: "sch.grid" },
    { separator: true },
    { command: "sch.unconnPins" },
    { command: "sch.danglingWires" },
    { command: "sch.anchors" },
    { command: "sch.showHiddenText" },
    { separator: true },
    { command: "sch.draftingOptions" },
  ];
}

const ZOOM_PRESETS = [25, 50, 75, 100, 150, 200, 300, 400];

/** The zoom percent: step in/out, preset levels (current one checked), fit, selection, rectangle, back. */
export function zoomMenu(doc: SchematicController): ContextItem[] {
  const p = prefixOf(doc);
  const current = Math.round(doc.view.scale * 100);
  return [
    { command: `${p}.zoomIn` },
    { command: `${p}.zoomOut` },
    { separator: true },
    ...ZOOM_PRESETS.map((z) => ({ label: `${z}%`, checked: z === current, run: () => doc.zoomBy(z / 100 / doc.view.scale) })),
    { separator: true },
    { command: `${p}.zoomFit` },
    ...(p === "sch" ? [{ command: "sch.zoomSelection" }] : []),
    { command: `${p}.zoomArea` },
    { command: `${p}.zoomBack` },
  ];
}

/** The keyboard profile: switch profile in one click, or customize. */
export function keymapMenu(): ContextItem[] {
  const current = settings.get().keymapPreset;
  return [
    ...PROFILES.map((pr) => ({ label: pr.label, checked: pr.id === current, description: pr.blurb, run: () => setProfile(pr.id) })),
    { separator: true },
    { command: "app.keymap", label: "Customize Shortcuts…" },
    { command: "help.cheatSheet" },
  ];
}

/** The simulation segment: run controls while running, results after. */
export function simMenu(s: SimState): ContextItem[] {
  const l = panelLayout.get();
  const log: ContextItem = {
    label: "SPICE Log",
    icon: ScrollText,
    iconCommand: "view.log",
    checked: l.bottom.open && l.bottom.tab === "log",
    run: () => void showLog(undefined, true),
  };
  if (s.running) return [{ command: "sim.pause" }, { command: "sim.stop" }, { separator: true }, log, { command: "sim.clearWaveforms" }];
  if (!s.last) return [{ command: "sim.run", bold: true }, { command: "sch.configureAnalysis" }, { separator: true }, { command: "sim.settings" }];
  return [
    { ...log, bold: true },
    { command: "view.logDocument" },
    { command: "view.panelMeas", label: "Measurements" },
    { command: "view.panelOp", label: "Operating Point" },
    { separator: true },
    { command: "sim.run", label: "Run Again" },
    { command: "sch.configureAnalysis" },
  ];
}
