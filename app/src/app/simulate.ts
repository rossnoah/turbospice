/**
 * Run / Stop. Goes through the engine bridge's `runSimulation(path)`, which
 * today shells out to an external simulator configured in Settings and will
 * later be replaced by in-process tspice-session jobs.
 */
import { basename, bridge, withExt } from "../bridge";
import { netlistSchematic } from "../bridge/engine";
import type { SimResultHandle } from "../bridge/types";
import { NetlistController } from "../netlist";
import { SchematicController } from "../schematic";
import { settings } from "../settings/settings";
import { notify } from "../ui/toast";
import { Store } from "../util/store";
import { WaveformController } from "../waveform";
import type { DocController } from "../workspace/types";
import { workspace } from "../workspace/workspace";
import { saveDoc } from "./documents";
import { openSettings } from "./settingsDialogs";

export interface SimState {
  running: boolean;
  source: string | null;
  startedAt: number;
  last: SimResultHandle | null;
}

export const simState = new Store<SimState>({ running: false, source: null, startedAt: 0, last: null });

/** waveform doc id -> source doc id, and the reverse. */
const waveOf = new Map<string, string>();
const sourceOf = new Map<string, string>();
/** Last log per source path. */
const logs = new Map<string, string>();

function simulatable(doc: DocController | null): DocController | null {
  if (!doc) return null;
  if (doc instanceof SchematicController) return doc;
  if (doc instanceof NetlistController && !doc.readOnly) return doc;
  if (doc instanceof WaveformController) {
    const src = sourceOf.get(doc.id);
    return src ? (workspace.docs.get(src) ?? null) : null;
  }
  return null;
}

export function canRun(): boolean {
  return !simState.get().running && simulatable(workspace.activeDoc()) !== null;
}

export async function runActive(): Promise<void> {
  const src = simulatable(workspace.activeDoc());
  if (!src) {
    notify("Open a schematic or netlist to simulate.", "warn");
    return;
  }
  const sim = settings.get().simulator;
  if (!sim.command.trim()) {
    notify("No simulator configured yet.", "warn");
    openSettings("simulator");
    return;
  }
  if (!src.path || src.isDirty()) {
    if (!(await saveDoc(src))) return;
  }
  const path = src.path!;
  simState.set({ running: true, source: path, startedAt: Date.now(), last: null });
  let res: SimResultHandle;
  try {
    res = await bridge.runSimulation(path, sim);
  } catch (e) {
    simState.set({ ...simState.get(), running: false });
    notify(`Simulation failed to start: ${e instanceof Error ? e.message : String(e)}`, "error");
    return;
  }
  simState.set({ running: false, source: path, startedAt: simState.get().startedAt, last: res });
  if (res.log) logs.set(path, res.log);
  const rawPath = res.rawPath ?? res.opRawPath;
  if (!res.ok || !rawPath) {
    const tail = (res.log || res.stderr || res.stdout || "").trim().split("\n").slice(-4).join("\n");
    notify(`Simulation failed${res.exitCode !== null ? ` (exit ${res.exitCode})` : ""}${tail ? `: ${tail}` : ""}`, "error");
    if (res.log) await showLog(src);
    return;
  }
  await showResults(src, rawPath);
  notify(`${basename(path)} simulated in ${(res.elapsedMs / 1000).toFixed(2)} s`, "success", 2500);
}

async function showResults(src: DocController, rawPath: string): Promise<void> {
  const ds = await bridge.openWaveform(rawPath).catch((e: unknown) => {
    notify(`Couldn't read results: ${e instanceof Error ? e.message : String(e)}`, "error");
    return null;
  });
  if (!ds) return;
  const existingId = waveOf.get(src.id);
  const existing = existingId ? workspace.docs.get(existingId) : undefined;
  if (existing instanceof WaveformController) {
    existing.setDataset(ds);
    connectProbes(src, existing);
    return;
  }
  const wave = WaveformController.fromDataset(ds, rawPath);
  await wave.applyDefaultPlotSettings();
  waveOf.set(src.id, wave.id);
  sourceOf.set(wave.id, src.id);
  // LTspice shows the plot above the schematic.
  workspace.openSplit(wave, src.id, "column", true);
  workspace.activate(src.id);
  connectProbes(src, wave);
}

/** Clicking the schematic plots into its results view (while that view is open). */
export function connectProbes(src: DocController, wave: WaveformController): void {
  if (!(src instanceof SchematicController)) return;
  src.setProbeSink({
    active: () => workspace.docs.get(wave.id) === wave && !wave.isOp(),
    add: (exprs) => wave.addTraces(exprs),
  });
}

export async function stopSimulation(): Promise<void> {
  if (await bridge.stopSimulation()) notify("Simulation stopped", "warn");
  simState.set({ ...simState.get(), running: false });
}

/** Netlist the active schematic with the Rust netlister and show it read-only. */
export async function viewNetlist(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  const src = doc instanceof SchematicController ? doc : null;
  if (!src) {
    notify("Open a schematic to view its netlist.", "info");
    return;
  }
  let res;
  try {
    res = await netlistSchematic(src.path, src.schematic, settings.get().symbolPaths);
  } catch (e) {
    notify(`Netlisting failed: ${e instanceof Error ? e.message : String(e)}`, "error");
    return;
  }
  for (const d of res.diagnostics) notify(d, "warn", 5000);
  const name = withExt(src.title(), ".net");
  const open = workspace.allDocs().find((d) => d instanceof NetlistController && d.readOnly && d.title() === name);
  if (open instanceof NetlistController) {
    open.setText(res.text);
    workspace.activate(open.id);
    return;
  }
  workspace.open(new NetlistController(null, res.text, { readOnly: true, name }));
}

/** Show the SPICE output log for the active doc (or its source). */
export async function showLog(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  const src = simulatable(doc) ?? doc;
  const path = src?.path;
  if (!path) {
    notify("No simulation log yet.", "info");
    return;
  }
  const logPath = withExt(path, ".log");
  const title = basename(logPath);
  let text = logs.get(path);
  if (text === undefined) {
    try {
      const b = await bridge.readFile(logPath);
      text = new TextDecoder(b[1] === 0 ? "utf-16le" : "utf-8").decode(b);
    } catch {
      notify("No simulation log yet.", "info");
      return;
    }
  }
  const open = workspace.allDocs().find((d) => d instanceof NetlistController && d.readOnly && d.path === logPath);
  if (open instanceof NetlistController) {
    open.setText(text);
    workspace.activate(open.id);
    return;
  }
  workspace.open(new NetlistController(logPath, text, { readOnly: true, name: title }));
}
