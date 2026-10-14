/**
 * Symbol editor commands (`sym.*`, context "symbol"), File > New Symbol, and
 * the schematic's Hierarchy > Open This Sheet's Symbol.
 */
import {
  ListChecks,
  ArrowLeftRight,
  Anchor,
  Circle,
  ClipboardCopy,
  ClipboardPaste,
  Copy,
  FilePlus2,
  Grid3x3,
  ListOrdered,
  Maximize,
  Minus,
  Move,
  Pin,
  Plus,
  PenLine,
  Rainbow,
  Redo2,
  RotateCw,
  Scissors,
  Shapes,
  Square,
  StretchHorizontal,
  Tags,
  Trash,
  Type,
  Undo2,
  ZoomIn,
  ZoomOut,
  type LucideIcon,
} from "lucide-react";
import { basename, bridge, dirname } from "../bridge";
import { saveSymbolDoc } from "../bridge/engine";
import type { CommandDef } from "../commands/registry";
import { openPath } from "../app/documents";
import { SchematicController } from "../schematic/controller";
import { symbolClipboard } from "../schematic/clipboard";
import { toggleViewPref, viewPrefs } from "../schematic/prefs";
import { settings, updateSettings } from "../settings/settings";
import { confirmDialog } from "../ui/modal";
import { notify } from "../ui/toast";
import { workspace } from "../workspace/workspace";
import { SymbolController } from "./controller";
import { generateBlockSymbol, sheetPorts } from "./generate";
import { hierarchyCommands, installHierarchy, newBlankSheetSymbol, symbolsChangedOnDisk } from "./hierarchy";

export function newSymbol(): void {
  workspace.open(SymbolController.createNew());
}

/**
 * Hierarchy > Open This Sheet's Symbol: open `<sheet>.asy` next to the
 * schematic, offering to generate a block symbol from the sheet's ports when
 * there is none.
 */
export async function openSheetSymbol(c: SchematicController): Promise<void> {
  if (!c.path) {
    notify("Save the schematic first: a sheet's symbol is stored next to it, with the same name.", "info");
    return;
  }
  const name = basename(c.path).replace(/\.asc$/i, "");
  const asy = `${dirname(c.path)}/${name}.asy`;
  if (await bridge.fileExists(asy).catch(() => false)) {
    await openPath(asy);
    return;
  }
  const ports = sheetPorts(c.schematic);
  const msg =
    `There is no ${name}.asy next to this schematic. Create a block symbol for it from the sheet's ports` +
    (ports.length ? ` (${ports.length} pin${ports.length === 1 ? "" : "s"})?` : "? The sheet has no ports yet (net labels marked as input, output or bidirectional), so the symbol will have no pins.");
  const choice = await confirmDialog(
    "Create sheet symbol",
    msg,
    [
      { key: "cancel", label: "Cancel" },
      { key: "blank", label: "Blank symbol" },
      { key: "create", label: "Create symbol", primary: true },
    ],
    "cancel",
  );
  if (choice === "blank") {
    await newBlankSheetSymbol(c);
    return;
  }
  if (choice !== "create") return;
  if (/\s/.test(name)) notify("Sheet names used as blocks can't contain spaces; rename the schematic before using the symbol.", "warn", 6000);
  try {
    await saveSymbolDoc(asy, generateBlockSymbol(c.schematic, name));
  } catch (e) {
    notify(`Couldn't write ${name}.asy: ${e instanceof Error ? e.message : String(e)}`, "error");
    return;
  }
  symbolsChangedOnDisk();
  await openPath(asy);
}

/** Hierarchy > Open Schematic (from a symbol): the sheet with the symbol's name. */
async function openSymbolSheet(c: SymbolController): Promise<void> {
  const p = c.sheetPath();
  if (!p) {
    notify("Save the symbol first; its schematic is the .asc with the same name in the same folder.", "info");
    return;
  }
  if (!(await bridge.fileExists(p).catch(() => false))) {
    notify(`No schematic ${basename(p)} next to this symbol.`, "warn");
    return;
  }
  await openPath(p);
}

export function symbolCommands(getSymbol: () => SymbolController | null, getSchematic: () => SchematicController | null): CommandDef[] {
  installHierarchy();
  const enabled = () => getSymbol() !== null;
  const cmd = (
    id: string,
    title: string,
    category: string,
    run: (c: SymbolController) => void | Promise<void>,
    extra: Partial<Omit<CommandDef, "id" | "title" | "category" | "run" | "context">> & { icon?: LucideIcon } = {},
  ): CommandDef => ({
    id,
    title,
    category,
    context: "symbol",
    enabled,
    ...extra,
    run: () => {
      const c = getSymbol();
      if (c) return run(c);
    },
  });
  const floating = () => !!getSymbol()?.editor.hasFloat();

  return [
    { id: "file.newSymbol", title: "New Symbol", category: "File", context: "global", icon: Shapes, keywords: "asy draw part block", run: newSymbol },
    {
      id: "sch.openSheetSymbol",
      title: "Open This Sheet's Symbol",
      category: "Hierarchy",
      context: "schematic",
      icon: FilePlus2,
      keywords: "hierarchy block asy generate create symbol",
      enabled: () => {
        const s = getSchematic();
        return !!s && !(s instanceof SymbolController);
      },
      run: () => {
        const s = getSchematic();
        if (s && !(s instanceof SymbolController)) return openSheetSymbol(s);
      },
    },

    // ---- Edit
    cmd("sym.undo", "Undo", "Edit", (c) => c.undo(), { icon: Undo2, enabled: () => !!getSymbol()?.canUndo() }),
    cmd("sym.redo", "Redo", "Edit", (c) => c.redo(), { icon: Redo2, enabled: () => !!getSymbol()?.canRedo() }),
    cmd("sym.attributes", "Edit Symbol Attributes…", "Edit", (c) => c.editAttributes(), { icon: Tags, keywords: "prefix value spicemodel symbol type block cell" }),
    cmd("sym.attrWindow", "Show Attribute (Attribute Window)…", "Edit", (c) => c.addAttributeWindow(), { keywords: "window visible attribute instname value" }),
    cmd("sym.addPin", "Add Pin/Port…", "Edit", (c) => c.addPin(), { icon: Pin, keywords: "pin port terminal" }),
    cmd("sym.move", "Move", "Edit", (c) => c.editor.startMove(), { icon: Move }),
    cmd("sym.drag", "Stretch", "Edit", (c) => c.editor.startDrag(), { icon: StretchHorizontal, keywords: "drag" }),
    cmd("sym.rotate", "Rotate", "Edit", (c) => void c.editor.rotate(), { icon: RotateCw, enabled: floating }),
    cmd("sym.mirror", "Mirror", "Edit", (c) => void c.editor.mirror(), { icon: ArrowLeftRight, enabled: floating }),
    cmd("sym.delete", "Delete", "Edit", (c) => c.editor.startDelete(), { icon: Trash, keywords: "remove cut" }),
    cmd("sym.duplicate", "Duplicate", "Edit", (c) => c.editor.startDuplicate(), { icon: Copy, keywords: "copy" }),
    cmd("sym.cut", "Cut", "Edit", (c) => void c.cut(), { icon: Scissors, enabled: () => !!getSymbol()?.editor.hasSelection() }),
    cmd("sym.copy", "Copy", "Edit", (c) => void c.copy(), { icon: ClipboardCopy, enabled: () => !!getSymbol()?.editor.hasSelection() }),
    cmd("sym.paste", "Paste", "Edit", (c) => void c.paste(), { icon: ClipboardPaste, enabled: () => !!getSymbol() && symbolClipboard.get() !== null }),
    cmd("sym.selectAll", "Select All", "Edit", (c) => c.editor.selectAll(), { icon: ListChecks }),
    cmd("sym.escape", "Leave Mode", "Edit", (c) => c.editor.escape(), { hidden: true }),

    // ---- Draw
    cmd("sym.drawLine", "Draw Line", "Draw", (c) => c.editor.startDraw("LINE"), { icon: Minus }),
    cmd("sym.drawRect", "Draw Rectangle", "Draw", (c) => c.editor.startDraw("RECTANGLE"), { icon: Square, keywords: "box" }),
    cmd("sym.drawCircle", "Draw Ellipse", "Draw", (c) => c.editor.startDraw("CIRCLE"), { icon: Circle, keywords: "circle" }),
    cmd("sym.drawArc", "Draw Arc", "Draw", (c) => c.editor.startDraw("ARC"), { icon: Rainbow }),
    cmd("sym.text", "Draw Text…", "Draw", (c) => c.addText(), { icon: Type, keywords: "label comment" }),
    cmd("sym.lineStyle", "Line Style…", "Draw", (c) => c.chooseLineStyle(), { icon: PenLine, keywords: "dash dot solid width line style" }),

    // ---- View
    cmd("sym.zoomArea", "Zoom to Rectangle", "View", (c) => c.editor.startZoomArea(), { icon: ZoomIn }),
    cmd("sym.zoomBack", "Zoom Back", "View", (c) => c.zoomBack(), { icon: ZoomOut, enabled: () => !!getSymbol()?.canZoomBack() }),
    cmd("sym.zoomFit", "Zoom to Fit", "View", (c) => c.userZoomFit(), { icon: Maximize }),
    cmd("sym.zoomIn", "Zoom In", "View", (c) => c.zoomBy(1.25), { icon: Plus, keywords: "magnify larger" }),
    cmd("sym.zoomOut", "Zoom Out", "View", (c) => c.zoomBy(1 / 1.25), { icon: Minus, keywords: "smaller" }),
    cmd("sym.anchors", "Mark Object Anchors", "View", () => toggleViewPref("anchors"), { icon: Anchor, checked: () => viewPrefs.get().anchors }),
    cmd("sym.grid", "Show Grid", "View", () => updateSettings({ showGrid: !settings.get().showGrid }), { icon: Grid3x3, checked: () => settings.get().showGrid }),
    cmd("sym.pinTable", "Pin Order…", "View", (c) => c.editPinOrder(), { icon: ListOrdered, keywords: "pin table netlist order spiceorder" }),

    // ---- Hierarchy
    cmd("sym.openSheet", "Open Schematic", "Hierarchy", (c) => openSymbolSheet(c), { keywords: "hierarchy sheet asc" }),
    ...hierarchyCommands(),
  ];
}
