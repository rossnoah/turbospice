/** The netlist editor's right-click menu (LTspice's netlist window menu, plus go-to-definition and probing). */
import { Activity, FileSearch2 } from "lucide-react";
import { executeCommand } from "../commands/registry";
import { helpKindAt, probeExprAt, probeAt, resultsOf } from "./actions";
import { showContextMenu, type MenuItemSpec } from "./ContextMenu";
import type { NetlistController } from "./NetlistController";
import { wordAt } from "./netlistText";
import { platformText } from "../commands/platformText";

export function helpItems(): MenuItemSpec[] {
  return [
    { command: "net.helpAnalysis", label: "Analysis Command…" },
    { command: "net.helpInclude", label: ".inc/.lib Statement…" },
    { command: "net.helpStep", label: ".step Command…" },
    { command: "net.helpMeas", label: ".meas Statement…" },
    { command: "net.helpStatement", label: ".ic/.param/etc. Statement…" },
  ];
}

export function netlistMenuItems(doc: NetlistController): MenuItemSpec[] {
  const head = doc.view.state.selection.main.head;
  const line = doc.view.state.doc.lineAt(head);
  const w = wordAt(line.text, head - line.from);
  const probe = doc.readOnly ? null : probeExprAt(doc, head);
  const kind = doc.readOnly ? null : helpKindAt(doc);
  const items: MenuItemSpec[] = [];
  if (!doc.isLibrary && !doc.readOnly) items.push({ command: "sim.run", label: "Run" }, { command: "sim.stop", label: "Stop" }, { command: "view.log", label: "View SPICE Output Log" }, { separator: true });
  items.push(
    { command: "net.cut" },
    { command: "net.copy" },
    { command: "net.paste" },
    { command: "net.undo" },
    { command: "net.redo" },
    { command: "net.find", label: "Find…" },
    { separator: true },
    { command: "net.openInclude", bold: true },
    { command: "net.createSymbol", label: "Create Symbol" },
  );
  if (!doc.readOnly) {
    const help = helpItems();
    // The composer for the statement under the cursor is the obvious choice.
    if (kind) {
      const i = ["analysis", "include", "step", "meas", "statement"].indexOf(kind);
      const it = help[i];
      if (it && !it.separator) help[i] = { ...it, bold: true };
    }
    items.push({ label: "Help me Edit", id: "net.helpMenu", icon: undefined, submenu: help });
  }
  items.push({ command: "net.expandedListing" }, { separator: true });
  if (w && !w.word.startsWith(".")) items.push({ command: "net.gotoDefinition", label: `Go to Definition of ${w.word}`, icon: FileSearch2 });
  if (probe)
    items.push({
      id: "net.probe",
      label: `Plot ${probe}`,
      icon: Activity,
      shortcut: platformText("Alt+Click"),
      enabled: !!resultsOf(doc),
      run: () => void probeAt(doc, head),
    });
  items.push({ command: "net.gotoLine", label: "Go to Line…" });
  return items;
}

export function showNetlistMenu(doc: NetlistController, x: number, y: number): void {
  showContextMenu(x, y, netlistMenuItems(doc), { label: "Netlist editor" });
}

export function showHelpMenu(_doc: NetlistController, x: number, y: number): void {
  showContextMenu(x, y, helpItems(), { label: "Help me Edit" });
}

/** Run a menu command by id (tests). */
export const runMenuCommand = (id: string) => executeCommand(id);
