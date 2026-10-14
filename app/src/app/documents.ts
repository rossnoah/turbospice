/** Opening, creating, saving and closing documents. */
import { basename, bridge, dirname, extname, withExt } from "../bridge";
import { extOf, track } from "./analytics";
import type { FileFilter } from "../bridge/types";
import { NetlistController } from "../netlist";
import { SchematicController } from "../schematic";
import { isShippedLibrary } from "../bridge/engine";
import { showRibbonTab } from "./ribbon/ribbonSpec";
import { addRecentFile, expandPath, mySymbolsDir, settings, updateSettings } from "../settings/settings";
import { SymbolController } from "../symbol/controller";
import { confirmDialog } from "../ui/modal";
import { notify } from "../ui/toast";
import { WaveformController } from "../waveform";
import type { DocController } from "../workspace/types";
import { workspace } from "../workspace/workspace";

export const OPEN_FILTERS: FileFilter[] = [
  { name: "All supported", extensions: ["asc", "asy", "raw", "plt", "cir", "net", "sp", "spi", "spice", "txt", "lib", "sub", "inc", "mod", "log"] },
  { name: "Schematics (*.asc)", extensions: ["asc"] },
  { name: "Symbols (*.asy)", extensions: ["asy"] },
  { name: "Waveforms (*.raw)", extensions: ["raw"] },
  { name: "Plot settings (*.plt)", extensions: ["plt"] },
  { name: "Netlists (*.cir, *.net, *.sp)", extensions: ["cir", "net", "sp", "spi", "spice", "txt"] },
  { name: "Model libraries (*.lib, *.sub, *.inc)", extensions: ["lib", "sub", "inc", "mod"] },
  { name: "Logs (*.log)", extensions: ["log"] },
  { name: "All files", extensions: ["*"] },
];

/**
 * A `.plt` opens the waveform it belongs to: `<name>.raw` next to it (LTspice
 * keeps them side by side), with the `.plt` applied.
 */
export async function openPlotSettingsFile(path: string): Promise<DocController> {
  const raw = withExt(path, ".raw");
  if (!(await bridge.fileExists(raw).catch(() => false))) throw new Error(`no waveform ${basename(raw)} next to it`);
  const doc = await WaveformController.open(raw);
  if (doc.pltPath !== path) await doc.loadPlotSettings(path, false);
  return doc;
}

export async function createController(path: string): Promise<DocController> {
  const ext = extname(path);
  switch (ext) {
    case ".asc":
      return SchematicController.open(path);
    case ".asy":
      return SymbolController.open(path);
    case ".raw":
      return WaveformController.open(path);
    case ".plt":
      return openPlotSettingsFile(path);
    case ".log":
      return NetlistController.open(path, { readOnly: true });
    default:
      return NetlistController.open(path);
  }
}

/** Open a file in a tab (or focus it if already open). */
export async function openPath(path: string): Promise<DocController | null> {
  const existing = workspace.findByPath(extname(path) === ".plt" ? withExt(path, ".raw") : path);
  if (existing) {
    workspace.activate(existing.id);
    return existing;
  }
  try {
    const doc = await createController(path);
    workspace.open(doc);
    addRecentFile(path);
    track("file_opened", { ext: extOf(path) });
    if (await doc.isShippedLibraryFile()) notify(`${doc.title()} is a bundled symbol: Save offers to save a copy to your symbols.`, "info", 5000);
    return doc;
  } catch (e) {
    notify(`Couldn't open ${basename(path)}: ${e instanceof Error ? e.message : String(e)}`, "error");
    track("file_open_failed", { ext: extOf(path) });
    if (!(await bridge.fileExists(path).catch(() => true))) {
      updateSettings({ recentFiles: settings.get().recentFiles.filter((p) => p !== path) });
    }
    return null;
  }
}

export async function openWithDialog(): Promise<void> {
  const paths = await bridge.openDialog({ title: "Open", filters: OPEN_FILTERS, multiple: true });
  for (const p of paths ?? []) await openPath(p);
}

/** A blank schematic opens on the Insert tab with the wire tool ready. */
export function newSchematic(): void {
  track("document_created", { kind: "schematic" });
  const doc = SchematicController.createNew();
  workspace.open(doc);
  doc.editor.startWire();
  showRibbonTab("insert");
}

/** Our own example circuit (an RC low-pass with a diode clamp), opened as a new unsaved schematic. */
export async function openExample(): Promise<void> {
  const [{ default: text }, { parseSchematic }] = await Promise.all([import("../../fixtures/demo_rc.asc?raw"), import("../bridge/engine")]);
  const sch = await parseSchematic(text);
  const current = workspace.activeDoc();
  // Replace an untouched blank draft instead of piling up tabs.
  if (current instanceof SchematicController && !current.path && !current.isDirty() && current.isEmpty()) workspace.close(current.id);
  workspace.open(new SchematicController(null, sch));
  track("example_opened", { example: "demo_rc" });
}

export function newNetlist(): void {
  track("document_created", { kind: "netlist" });
  workspace.open(new NetlistController(null, "* New netlist\n\n.tran 1m\n.end\n"));
}

/** Save; prompts for a path when the doc has none (or `as` is set). Returns false if cancelled. */
export async function saveDoc(doc: DocController, as = false): Promise<boolean> {
  const filters = doc.saveFilters();
  if (!filters) {
    notify(`${doc.title()} can't be saved`, "warn");
    return false;
  }
  let path = doc.path;
  // Our shipped library is never edited in place: save a copy in the user's symbols.
  const copy = !!path && (await doc.isShippedLibraryFile());
  if (copy && !as) {
    const choice = await confirmDialog(
      "Bundled symbol",
      `${doc.title()} is part of TurboSpice's bundled library, which isn't changed in place. Save a copy to your symbols? The copy is used instead of the bundled symbol.`,
      [
        { key: "cancel", label: "Cancel" },
        { key: "copy", label: "Save a copy to my symbols", primary: true },
      ],
      "cancel",
    );
    if (choice !== "copy") return false;
  }
  if (!path || as || copy) {
    const defaultPath = copy ? `${mySymbolsDir()}/${doc.title()}` : (path ?? doc.suggestedName ?? doc.title());
    path = await bridge.saveDialog({ title: copy ? "Save a copy to my symbols" : as ? "Save As" : "Save", filters, defaultPath });
    if (!path) return false;
    const ext = filters[0].extensions[0];
    if (!/\.[^./\\]+$/.test(basename(path))) path += `.${ext}`;
    if (await isShippedLibrary(path)) {
      notify("That folder is TurboSpice's bundled library; choose a folder of your own.", "warn");
      return false;
    }
  }
  try {
    await doc.save(path);
    addRecentFile(path);
    track("file_saved", { ext: extOf(path), save_as: as, library_copy: copy });
    if (copy) addSymbolFolder(dirname(path));
    notify(copy ? `Saved a copy: ${path}` : `Saved ${basename(path)}`, "success", copy ? 4000 : 1800);
    return true;
  } catch (e) {
    notify(`Save failed: ${e instanceof Error ? e.message : String(e)}`, "error");
    return false;
  }
}

/** Make sure `dir` is on the symbol search path (ahead of the bundled library). */
function addSymbolFolder(dir: string): void {
  const s = settings.get();
  const norm = (p: string) => expandPath(p).replace(/\\/g, "/").replace(/\/+$/, "").toLowerCase();
  const d = norm(dir);
  if (s.symbolPaths.some((p) => norm(p) === d)) return;
  updateSettings({ symbolPaths: [...s.symbolPaths, dir] });
}

/** Close with an unsaved-changes prompt. Returns false if the user cancelled. */
export async function closeDoc(doc: DocController): Promise<boolean> {
  if (doc.isDirty()) {
    const choice = await confirmDialog(
      "Unsaved changes",
      `Save changes to ${doc.title()} before closing?`,
      [
        { key: "discard", label: "Don't save", danger: true },
        { key: "cancel", label: "Cancel" },
        { key: "save", label: "Save", primary: true },
      ],
      "cancel",
    );
    if (choice === "cancel") return false;
    if (choice === "save" && !(await saveDoc(doc))) return false;
  }
  workspace.close(doc.id);
  if (settings.get().deleteRawOnClose) void deleteResultsOf(doc);
  return true;
}

/**
 * Settings › Operation › "Delete .raw files when a schematic closes": remove
 * `<stem>.raw` / `<stem>.op.raw`, unless a waveform tab still shows them.
 */
export async function deleteResultsOf(doc: DocController): Promise<string[]> {
  if (!doc.path || (doc.kind !== "schematic" && doc.kind !== "netlist")) return [];
  const raw = withExt(doc.path, ".raw").toLowerCase();
  const opRaw = withExt(doc.path, ".op.raw").toLowerCase();
  if (workspace.allDocs().some((d) => d.kind === "waveform" && [raw, opRaw].includes(d.path?.toLowerCase() ?? ""))) return [];
  if (workspace.findByPath(doc.path)) return []; // still open in another tab or window
  return bridge.deleteSimOutputs(doc.path).catch(() => []);
}

export async function closeAll(): Promise<boolean> {
  for (const d of workspace.allDocs()) if (!(await closeDoc(d))) return false;
  return true;
}
