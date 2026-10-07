import {
  BookOpenCheck,
  ClipboardPaste,
  Copy,
  FileBox,
  FileInput,
  FileSearch2,
  ListTree,
  Redo2,
  Repeat,
  Ruler,
  Scissors,
  Settings2,
  SquareFunction,
  Undo2,
  WrapText,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import type { CommandDef } from "../commands/registry";
import { settings, updateSettings } from "../settings/settings";
import { promptDialog } from "../ui/modal";
import { workspace } from "../workspace/workspace";
import { createSymbolForSubckt, expandedListing, goToDefinition, helpMeEdit, includeOnLine, openInclude, type HelpKind } from "./actions";
import { NetlistController, netlistZoom } from "./NetlistController";
import { flattenOutline } from "./netlistText";

/** Whether the cursor of `doc` is inside a `.subckt` definition (from the outline). */
export function cursorInSubckt(doc: NetlistController): boolean {
  const n = doc.cursorLine();
  const lines = doc.text().split(/\r?\n/);
  return flattenOutline(doc.outline()).some((o) => {
    if (o.kind !== "subckt" || o.line > n) return false;
    for (let i = o.line; i < lines.length; i++) if (/^\s*\.ends\b/i.test(lines[i])) return n <= i + 1;
    return true;
  });
}

async function clip(doc: NetlistController, op: "cut" | "copy" | "paste"): Promise<void> {
  const v = doc.view;
  const sel = v.state.selection.main;
  if (op === "paste") {
    const t = await navigator.clipboard?.readText().catch(() => null);
    if (t) v.dispatch(v.state.replaceSelection(t));
    v.focus();
    return;
  }
  if (sel.empty) return;
  await navigator.clipboard?.writeText(v.state.sliceDoc(sel.from, sel.to)).catch(() => undefined);
  if (op === "cut" && !doc.readOnly) v.dispatch({ changes: { from: sel.from, to: sel.to } });
  v.focus();
}

export function netlistCommands(getActive: () => NetlistController | null): CommandDef[] {
  const enabled = () => getActive() !== null;
  const editable = () => {
    const d = getActive();
    return !!d && !d.readOnly;
  };
  const zoom = (d: number) => {
    netlistZoom.delta = d === 0 ? 0 : netlistZoom.delta + d;
    netlistZoom.changed.emit();
  };
  const help = (id: string, title: string, kind: HelpKind, icon: CommandDef["icon"], keywords: string): CommandDef => ({
    id,
    title,
    category: "Help me Edit",
    context: "netlist",
    icon,
    keywords,
    enabled: editable,
    run: () => {
      const d = getActive();
      if (d) return helpMeEdit(d, kind);
    },
  });
  return [
    {
      id: "net.gotoLine",
      title: "Go to Line…",
      category: "Edit",
      context: "netlist",
      enabled,
      run: async () => {
        const doc = getActive();
        if (!doc) return;
        const v = await promptDialog("Go to line", `Line number (1–${doc.view.state.doc.lines})`);
        const n = v ? parseInt(v, 10) : NaN;
        if (Number.isFinite(n)) doc.gotoLine(n);
      },
    },
    { id: "net.undo", title: "Undo", category: "Edit", context: "netlist", icon: Undo2, enabled, run: () => getActive()?.undo() },
    { id: "net.redo", title: "Redo", category: "Edit", context: "netlist", icon: Redo2, enabled, run: () => getActive()?.redo() },
    { id: "net.find", title: "Find…", category: "Edit", context: "netlist", enabled, run: () => getActive()?.find() },
    { id: "net.cut", title: "Cut", category: "Edit", context: "netlist", icon: Scissors, enabled: editable, run: () => clip(getActive()!, "cut") },
    { id: "net.copy", title: "Copy", category: "Edit", context: "netlist", icon: Copy, enabled, run: () => clip(getActive()!, "copy") },
    { id: "net.paste", title: "Paste", category: "Edit", context: "netlist", icon: ClipboardPaste, enabled: editable, run: () => clip(getActive()!, "paste") },
    {
      id: "net.openInclude",
      title: "Open .inc/.lib File",
      category: "Edit",
      context: "netlist",
      icon: FileInput,
      keywords: "include library model file open",
      enabled: () => {
        const d = getActive();
        return !!d && !!includeOnLine(d, d.cursorLine());
      },
      run: async () => {
        const d = getActive();
        const inc = d && includeOnLine(d, d.cursorLine());
        if (d && inc) await openInclude(d, inc);
      },
    },
    {
      id: "net.createSymbol",
      title: "Create Symbol for Subcircuit",
      category: "Edit",
      context: "netlist",
      icon: FileBox,
      keywords: "subckt symbol asy third party model vendor generate",
      enabled: () => {
        const d = getActive();
        return !!d && !d.readOnly && cursorInSubckt(d);
      },
      run: async () => {
        const d = getActive();
        if (d) await createSymbolForSubckt(d);
      },
    },
    {
      id: "net.gotoDefinition",
      title: "Go to Definition",
      category: "Edit",
      context: "netlist",
      icon: FileSearch2,
      keywords: "subckt model param definition jump f12",
      enabled,
      run: async () => {
        const d = getActive();
        if (d) await goToDefinition(d, d.view.state.selection.main.head);
      },
    },
    help("net.helpAnalysis", "Analysis Command…", "analysis", Settings2, "tran ac dc op noise tf help me edit"),
    help("net.helpInclude", ".inc/.lib Statement…", "include", FileInput, "include library help me edit browse"),
    help("net.helpStep", ".step Command…", "step", Repeat, "sweep step help me edit"),
    help("net.helpMeas", ".meas Statement…", "meas", Ruler, "measure meas help me edit"),
    help("net.helpStatement", ".ic/.param/etc. Statement…", "statement", SquareFunction, "param ic nodeset options temp help me edit"),
    {
      id: "net.expandedListing",
      title: "Generate Expanded Listing",
      category: "View",
      context: "netlist",
      icon: ListTree,
      keywords: "expand include listing",
      enabled,
      run: async () => {
        const d = getActive();
        if (!d) return;
        const text = await expandedListing(d);
        const name = `${d.title()} (expanded)`;
        const open = workspace.allDocs().find((x) => x instanceof NetlistController && x.readOnly && x.title() === name);
        if (open instanceof NetlistController) {
          open.setText(text);
          workspace.activate(open.id);
        } else workspace.open(new NetlistController(null, text, { readOnly: true, name }));
      },
    },
    { id: "net.zoomIn", title: "Larger Text", category: "View", context: "netlist", icon: ZoomIn, keywords: "zoom font size", enabled, run: () => zoom(1) },
    { id: "net.zoomOut", title: "Smaller Text", category: "View", context: "netlist", icon: ZoomOut, keywords: "zoom font size", enabled, run: () => zoom(-1) },
    { id: "net.zoomReset", title: "Reset Text Size", category: "View", context: "netlist", keywords: "zoom font size", enabled, run: () => zoom(0) },
    {
      id: "net.wrap",
      title: "Wrap Long Lines",
      category: "View",
      context: "netlist",
      icon: WrapText,
      enabled,
      checked: () => settings.get().netlistWrap,
      run: () => updateSettings({ netlistWrap: !settings.get().netlistWrap }),
    },
    {
      id: "net.helpMenu",
      title: "Help me Edit",
      category: "Help me Edit",
      context: "netlist",
      icon: BookOpenCheck,
      hidden: true,
      enabled: editable,
      run: () => {
        const d = getActive();
        if (!d) return;
        const r = d.view.coordsAtPos(d.view.state.selection.main.head);
        void import("./menu").then((m) => m.showHelpMenu(d, r?.left ?? 200, r?.bottom ?? 200));
      },
    },
  ];
}
