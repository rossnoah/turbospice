/** Opening, creating, saving and closing documents. */
import { basename, bridge, extname } from "../bridge";
import type { FileFilter } from "../bridge/types";
import { NetlistController } from "../netlist";
import { SchematicController } from "../schematic";
import { addRecentFile, settings, updateSettings } from "../settings/settings";
import { SymbolController } from "../symbol/controller";
import { confirmDialog } from "../ui/modal";
import { notify } from "../ui/toast";
import { WaveformController } from "../waveform";
import type { DocController } from "../workspace/types";
import { workspace } from "../workspace/workspace";

export const OPEN_FILTERS: FileFilter[] = [
  { name: "All supported", extensions: ["asc", "asy", "raw", "cir", "net", "sp", "spice", "txt", "log", "lib", "sub", "mod", "inc"] },
  { name: "Schematics", extensions: ["asc"] },
  { name: "Symbols", extensions: ["asy"] },
  { name: "Waveforms", extensions: ["raw"] },
  { name: "Netlists", extensions: ["cir", "net", "sp", "spice", "txt"] },
  { name: "Logs", extensions: ["log"] },
  { name: "Model libraries (*.lib, *.sub, *.mod, *.inc)", extensions: ["lib", "sub", "mod", "inc"] },
  { name: "All files", extensions: ["*"] },
];

export async function createController(path: string): Promise<DocController> {
  const ext = extname(path);
  switch (ext) {
    case ".asc":
      return SchematicController.open(path);
    case ".asy":
      return SymbolController.open(path);
    case ".raw":
      return WaveformController.open(path);
    case ".log":
      return NetlistController.open(path, { readOnly: true });
    default:
      return NetlistController.open(path);
  }
}

/** Open a file in a tab (or focus it if already open). */
export async function openPath(path: string): Promise<DocController | null> {
  const existing = workspace.findByPath(path);
  if (existing) {
    workspace.activate(existing.id);
    return existing;
  }
  try {
    const doc = await createController(path);
    workspace.open(doc);
    addRecentFile(path);
    return doc;
  } catch (e) {
    notify(`Couldn't open ${basename(path)}: ${e instanceof Error ? e.message : String(e)}`, "error");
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

export function newSchematic(): void {
  workspace.open(SchematicController.createNew());
}

/** Our own example circuit (an RC low-pass with a diode clamp), opened as a new unsaved schematic. */
export async function openExample(): Promise<void> {
  const [{ default: text }, { parseSchematic }] = await Promise.all([import("../../fixtures/demo_rc.asc?raw"), import("../bridge/engine")]);
  const sch = await parseSchematic(text);
  const current = workspace.activeDoc();
  // Replace an untouched blank draft instead of piling up tabs.
  if (current instanceof SchematicController && !current.path && !current.isDirty() && current.isEmpty()) workspace.close(current.id);
  workspace.open(new SchematicController(null, sch));
}

export function newNetlist(): void {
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
  if (!path || as) {
    path = await bridge.saveDialog({ title: as ? "Save As" : "Save", filters, defaultPath: path ?? doc.title() });
    if (!path) return false;
    const ext = filters[0].extensions[0];
    if (!/\.[^./\\]+$/.test(basename(path))) path += `.${ext}`;
  }
  try {
    await doc.save(path);
    addRecentFile(path);
    notify(`Saved ${basename(path)}`, "success", 1800);
    return true;
  } catch (e) {
    notify(`Save failed: ${e instanceof Error ? e.message : String(e)}`, "error");
    return false;
  }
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
  return true;
}

export async function closeAll(): Promise<boolean> {
  for (const d of workspace.allDocs()) if (!(await closeDoc(d))) return false;
  return true;
}
