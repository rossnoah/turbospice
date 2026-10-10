/**
 * Hierarchy commands: Up to Parent, Update Symbol from Sheet Ports, Export
 * as Subcircuit, Create a New Blank Symbol (linked to the sheet), Create
 * Schematic for a symbol; plus the live hierarchy and symbol checks and the
 * run-overlay provider for open sheets and symbols.
 */
import { ArrowUpToLine, FileOutput, FilePlus2, RefreshCcw, Shapes } from "lucide-react";
import { basename, bridge, dirname, withExt } from "../bridge";
import { openSchematic, readSymbolDoc, saveSchematic, saveSymbolDoc } from "../bridge/engine";
import { registerOverlayProvider, schematicOverlay, schematicSubckt } from "../bridge/netlistTools";
import type { CommandDef } from "../commands/registry";
import { emptySymbolDoc, symbolDocFromRust, symbolToRust } from "../model/interop";
import { emptySchematic, GRID, newId, type Flag, type IoPinKind, type Schematic } from "../model/schematic";
import { NetlistController } from "../netlist/NetlistController";
import { SchematicController, docOpener } from "../schematic/controller";
import { hierFixes, hierarchyRule, invalidateHierCache } from "../schematic/hierDiagnostics";
import { diagnosticRulesChanged, registerDiagnosticRule } from "../schematic/liveDiagnostics";
import { libArgs } from "../settings/settings";
import { confirmDialog } from "../ui/modal";
import { notify } from "../ui/toast";
import { workspace } from "../workspace/workspace";
import { SymbolController } from "./controller";
import { generateBlockSymbol, syncSymbolPins } from "./generate";
import { symbolProblems } from "./symbolChecks";

const isSheet = (d: unknown): d is SchematicController => d instanceof SchematicController && !(d instanceof SymbolController);

/** Reload symbol caches of open schematics and forget cached hierarchy facts. */
export function symbolsChangedOnDisk(): void {
  invalidateHierCache();
  for (const d of workspace.allDocs()) if (isSheet(d)) d.symbols.invalidate();
}

/**
 * Update Symbol from Sheet Ports: pins follow the sheet's ports, keeping the
 * drawing. Edits an open symbol editor in place (one undo step), else the file.
 */
export async function syncBlockSymbol(symbolPath: string, sheetPath: string): Promise<boolean> {
  const sheetDoc = workspace.findByPath(sheetPath);
  const sheet: Schematic = isSheet(sheetDoc) ? sheetDoc.schematic : await openSchematic(sheetPath);
  const open = workspace.findByPath(symbolPath);
  if (open instanceof SymbolController) {
    const next = syncSymbolPins(open.schematic, sheet);
    if (next === open.schematic) {
      notify(`${basename(symbolPath)} already matches the sheet's ports.`, "info");
      return false;
    }
    open.commit(next);
    workspace.activate(open.id);
    notify(`Updated the pins of ${basename(symbolPath)}; save it to apply.`, "success");
    return true;
  }
  const doc = symbolDocFromRust(await readSymbolDoc(symbolPath));
  const next = syncSymbolPins(doc, sheet);
  if (next === doc) {
    notify(`${basename(symbolPath)} already matches the sheet's ports.`, "info");
    return false;
  }
  await saveSymbolDoc(symbolPath, symbolToRust(next));
  symbolsChangedOnDisk();
  notify(`Updated the pins of ${basename(symbolPath)} to match ${basename(sheetPath)}.`, "success");
  return true;
}

/** The sheet whose symbol / export a hierarchy command acts on (instances act on their sheet file). */
function activeSheet(): SchematicController | null {
  const d = workspace.activeDoc();
  return isSheet(d) ? d : null;
}

/** Up to Parent: back to the sheet that opened this block instance. */
export function upToParent(): boolean {
  const d = activeSheet();
  const parent = d?.instance?.parent;
  if (!parent || !workspace.docs.get(parent.id)) return false;
  workspace.activate(parent.id);
  return true;
}

/** Hierarchy › Export as Subcircuit: write `<sheet>.sub` and open it. */
export async function exportSubckt(doc: SchematicController): Promise<string | null> {
  if (!doc.path) {
    notify("Save the schematic first: the subcircuit takes its name from the file.", "info");
    return null;
  }
  const name = basename(doc.path).replace(/\.asc$/i, "");
  const res = await schematicSubckt(doc.path, doc.schematic, name, libArgs());
  const def = withExt(doc.path, ".sub");
  const out = await bridge.saveDialog({ title: "Export as Subcircuit", defaultPath: def, filters: [{ name: "Subcircuit", extensions: ["sub", "lib", "inc"] }], export: true });
  if (!out) return null;
  const existing = workspace.findByPath(out);
  if (existing?.isDirty()) {
    const c = await confirmDialog(
      "Export as Subcircuit",
      `${basename(out)} is open with unsaved changes. Replace them with the exported subcircuit?`,
      [
        { key: "cancel", label: "Cancel" },
        { key: "replace", label: "Replace", danger: true },
      ],
      "cancel",
    );
    if (c !== "replace") return null;
  }
  await bridge.writeFile(out, new TextEncoder().encode(res.text));
  for (const m of res.diagnostics) notify(m, "warn", 5000);
  if (existing instanceof NetlistController) existing.setText(res.text, true);
  await docOpener.openPath(out);
  notify(`Exported ${name} as ${basename(out)}`, "success");
  return out;
}

/** Hierarchy › Create a New Blank Symbol: a BLOCK `<sheet>.asy` next to the sheet, opened for drawing. */
export async function newBlankSheetSymbol(doc: SchematicController): Promise<void> {
  if (!doc.path) {
    // An unsaved draft has no sheet name to link to: a plain new symbol.
    workspace.open(SymbolController.createNew());
    return;
  }
  const name = basename(doc.path).replace(/\.asc$/i, "");
  const asy = `${dirname(doc.path)}/${name}.asy`;
  if (await bridge.fileExists(asy).catch(() => false)) {
    await docOpener.openPath(asy);
    notify(`${name}.asy already exists; opened it.`, "info");
    return;
  }
  const blank = emptySymbolDoc("BLOCK");
  blank.texts.push({ id: newId("t"), x: 0, y: -8, just: "Left", size: 2, kind: "comment", text: "", window: 0 });
  await saveSymbolDoc(asy, symbolToRust(blank));
  symbolsChangedOnDisk();
  await docOpener.openPath(asy);
  notify(`Created ${name}.asy for this sheet. Add pins named like the sheet's ports.`, "success");
}

/** A sheet with one port label per symbol pin (inputs left, outputs right). */
export function sheetForSymbol(sym: Schematic): Schematic {
  const sch = emptySchematic();
  const pins = sym.flags.filter((f) => f.pin).sort((a, b) => a.pin!.order - b.pin!.order);
  let l = 0;
  let r = 0;
  const flags: Flag[] = pins.map((p) => {
    const just = p.pin!.just.toUpperCase();
    const io: IoPinKind = just === "LEFT" ? "In" : just === "RIGHT" ? "Out" : "BiDir";
    const right = io === "Out";
    const y = 4 * GRID + (right ? r++ : l++) * 4 * GRID;
    return { id: newId("f"), x: right ? 30 * GRID : 4 * GRID, y, name: p.name, iopin: io };
  });
  return { ...sch, flags };
}

/** Hierarchy › Create Schematic for This Symbol: `<symbol>.asc` with a port per pin. */
export async function createSheetForSymbol(c: SymbolController): Promise<void> {
  const p = c.sheetPath();
  if (!p) {
    notify("Save the symbol first; its schematic is the .asc with the same name next to it.", "info");
    return;
  }
  if (await bridge.fileExists(p).catch(() => false)) {
    await docOpener.openPath(p);
    return;
  }
  if (c.schematic.symbol?.type.toUpperCase() !== "BLOCK") {
    const ok = await confirmDialog(
      "Create schematic",
      "This is not a block symbol (SymbolType BLOCK), so parts using it are netlisted as a primitive or library subcircuit, not from a sheet. Create the sheet anyway?",
      [
        { key: "cancel", label: "Cancel" },
        { key: "create", label: "Create sheet", primary: true },
      ],
      "cancel",
    );
    if (ok !== "create") return;
  }
  await saveSchematic(p, sheetForSymbol(c.schematic));
  invalidateHierCache();
  await docOpener.openPath(p);
  notify(`Created ${basename(p)} with a port for each pin.`, "success");
}

/** Per block-instance tab: the parent probe highlight last carried into it. */
const carried = new WeakMap<SchematicController, readonly string[]>();

/**
 * Net highlight carried into child sheets: when a block instance becomes
 * active, the nets probed on its parent are highlighted inside it too (a
 * port net carries the parent's net name, so the same names match).
 */
export function carryProbeHighlight(): void {
  const d = workspace.activeDoc();
  if (!isSheet(d) || !d.instance) return;
  const nets = d.instance.parent.editor.probedNets();
  if (carried.get(d) === nets) return;
  carried.set(d, nets);
  if (nets.length || d.editor.probedNets().length) d.editor.setProbed(nets);
}

let installed = false;

/** Live checks and the run-overlay provider (once). */
export function installHierarchy(): void {
  if (installed) return;
  installed = true;
  hierFixes.syncSymbol = (sym, sheet) => syncBlockSymbol(sym, sheet).then(() => undefined);
  registerDiagnosticRule(hierarchyRule);
  registerDiagnosticRule(({ sch }) => symbolProblems(sch), { symbolDocs: true });
  registerOverlayProvider((d) => (d instanceof SchematicController ? schematicOverlay(d) : null));
  // Edits of an open child sheet or symbol re-check the sheets that use it.
  const seen = new Map<string, Schematic>();
  let timer: ReturnType<typeof setTimeout> | null = null;
  workspace.changed.subscribe(() => {
    carryProbeHighlight();
    let changed = false;
    const live = new Set<string>();
    for (const d of workspace.allDocs()) {
      if (!(d instanceof SchematicController)) continue;
      live.add(d.id);
      if (seen.get(d.id) !== d.schematic) {
        if (seen.has(d.id)) changed = true;
        seen.set(d.id, d.schematic);
      }
    }
    for (const id of [...seen.keys()]) if (!live.has(id)) seen.delete(id);
    if (!changed || timer) return;
    timer = setTimeout(() => {
      timer = null;
      diagnosticRulesChanged.emit();
    }, 300);
  });
}

export function hierarchyCommands(): CommandDef[] {
  const sheet = () => activeSheet() !== null;
  return [
    {
      id: "sch.upToParent",
      title: "Up to Parent Sheet",
      category: "Hierarchy",
      context: "schematic",
      icon: ArrowUpToLine,
      keywords: "hierarchy parent back block level",
      enabled: () => !!activeSheet()?.instance,
      run: () => void upToParent(),
    },
    {
      id: "sch.syncBlockSymbol",
      title: "Update Symbol from Sheet Ports",
      category: "Hierarchy",
      context: "schematic",
      icon: RefreshCcw,
      keywords: "hierarchy block symbol pins ports sync",
      enabled: () => !!activeSheet()?.path,
      run: async () => {
        const d = activeSheet();
        if (!d?.path) return;
        const name = basename(d.path).replace(/\.asc$/i, "");
        const asy = `${dirname(d.path)}/${name}.asy`;
        if (!(await bridge.fileExists(asy).catch(() => false))) {
          const c = await confirmDialog(
            "Update symbol",
            `There is no ${name}.asy yet. Generate one from the sheet's ports?`,
            [
              { key: "cancel", label: "Cancel" },
              { key: "create", label: "Generate symbol", primary: true },
            ],
            "cancel",
          );
          if (c !== "create") return;
          await saveSymbolDoc(asy, generateBlockSymbol(d.schematic, name));
          symbolsChangedOnDisk();
          await docOpener.openPath(asy);
          return;
        }
        await syncBlockSymbol(asy, d.path);
      },
    },
    {
      id: "sch.exportSubckt",
      title: "Export as Subcircuit…",
      category: "Hierarchy",
      context: "schematic",
      icon: FileOutput,
      keywords: "hierarchy subckt sub export model netlist",
      enabled: sheet,
      run: async () => {
        const d = activeSheet();
        if (d) await exportSubckt(d);
      },
    },
    {
      id: "sch.newBlankSymbol",
      title: "Create a New Blank Symbol",
      category: "Hierarchy",
      context: "schematic",
      icon: Shapes,
      keywords: "hierarchy block symbol asy blank draw",
      enabled: sheet,
      run: async () => {
        const d = activeSheet();
        if (d) await newBlankSheetSymbol(d);
      },
    },
    {
      id: "sym.createSheet",
      title: "Create Schematic for This Symbol",
      category: "Hierarchy",
      context: "symbol",
      icon: FilePlus2,
      keywords: "hierarchy sheet asc block create",
      enabled: () => workspace.activeDoc() instanceof SymbolController,
      run: async () => {
        const d = workspace.activeDoc();
        if (d instanceof SymbolController) await createSheetForSymbol(d);
      },
    },
  ];
}
