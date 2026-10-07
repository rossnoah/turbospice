/**
 * Run / Stop. Simulations run in process through tspice-session (a
 * background job in the engine: progress is polled for the status bar, Stop
 * cancels it, structured diagnostics go to the schematic's problems panel).
 * An external simulator command (e.g. LTspice) remains available behind the
 * hidden "Use LTspice as simulator" setting, for A/B comparison.
 */
import { basename, bridge, withExt } from "../bridge";
import { netlistSchematic, schematicText, sessionProgress, sessionRun, sessionStop, type RunDiagnostic, type SessionRunResult } from "../bridge/engine";
import { NetlistController } from "../netlist";
import { SchematicController } from "../schematic";
import { opValuesFrom } from "../schematic/opData";
import { libArgs, settings } from "../settings/settings";
import { collectRunOverlays } from "../bridge/netlistTools";
import { notify } from "../ui/toast";
import { Emitter, Store } from "../util/store";
import { WaveformController } from "../waveform";
import { LiveDataset } from "../waveform/live";
import type { WaveDataset } from "../model/wave";
import type { DocController } from "../workspace/types";
import { workspace } from "../workspace/workspace";
import { saveDoc } from "./documents";
import { openSettings } from "./settingsDialogs";

export interface SimOutcome {
  ok: boolean;
  elapsedMs: number;
  engine: "tspice" | "external";
  message?: string;
}

export interface SimState {
  running: boolean;
  source: string | null;
  startedAt: number;
  /** Fraction complete (0..1) while running, if known. */
  progress: number | null;
  last: SimOutcome | null;
}

export const simState = new Store<SimState>({ running: false, source: null, startedAt: 0, progress: null, last: null });

/** waveform doc id -> source doc id, and the reverse. */
const waveOf = new Map<string, string>();
const sourceOf = new Map<string, string>();
/** Last log per source path. */
const logs = new Map<string, string>();
/** Fires when a run stores a new log. */
export const logsChanged = new Emitter();

/** The last simulation log for a document (or its source), if this session ran it. */
export function logFor(doc: DocController | null): string | null {
  const src = simulatable(doc) ?? doc;
  return src?.path ? (logs.get(src.path) ?? null) : null;
}

/** Which engine the current run uses (for Stop). */
let runningEngine: "tspice" | "external" | null = null;

function simulatable(doc: DocController | null): DocController | null {
  if (!doc || doc.kind === "symbol") return null;
  if (doc instanceof SchematicController) return doc.instance ? doc.instance.parent : doc;
  if (doc instanceof NetlistController && !doc.readOnly && !doc.isLibrary) return doc;
  if (doc instanceof WaveformController) {
    const src = sourceOf.get(doc.id);
    return src ? (workspace.docs.get(src) ?? null) : null;
  }
  return null;
}

export function canRun(): boolean {
  return !simState.get().running && simulatable(workspace.activeDoc()) !== null;
}

/** The external simulator is used only when explicitly enabled (hidden setting). */
export function usesExternalSimulator(): boolean {
  const s = settings.get().simulator;
  return !!s.useExternal && !!s.command.trim();
}

export async function runActive(): Promise<void> {
  const src = simulatable(workspace.activeDoc());
  if (!src) {
    notify("Open a schematic or netlist to simulate.", "warn");
    return;
  }
  if (settings.get().simulator.useExternal && !settings.get().simulator.command.trim()) {
    notify("No external simulator command configured.", "warn");
    openSettings("simulator");
    return;
  }
  if (usesExternalSimulator()) return runExternal(src);
  return runSession(src);
}

async function runSession(src: DocController): Promise<void> {
  // Outputs go next to the input, so it needs a path; unsaved edits are simulated as they are.
  if (!src.path && !(await saveDoc(src))) return;
  const path = src.path!;
  // Edited sheets and symbols: saved first (the default), or simulated from their unsaved text.
  let overlays: Record<string, string> = {};
  if (settings.get().saveBeforeRun) {
    for (const d of workspace.allDocs()) if (d.path && d.isDirty() && ["schematic", "symbol", "netlist"].includes(d.kind) && !(await saveDoc(d))) return;
  } else overlays = await collectRunOverlays(workspace.allDocs(), src);
  let text: string | null = null;
  try {
    if (src instanceof SchematicController) text = await schematicText(src.schematic);
    else if (src instanceof NetlistController) text = src.text();
  } catch (e) {
    notify(`Couldn't prepare ${basename(path)}: ${e instanceof Error ? e.message : String(e)}`, "error");
    return;
  }
  const startedAt = Date.now();
  runningEngine = "tspice";
  simState.set({ running: true, source: path, startedAt, progress: 0, last: null });
  // Marching waveforms: follow the results store the engine writes while it runs.
  const live = bridge.liveWaveform ? new LiveDataset(path) : null;
  let liveBusy = false;
  let prog = { fraction: 0, x: 0 };
  const poll = setInterval(() => {
    void sessionProgress()
      .then((p) => {
        prog = { fraction: p.fraction, x: p.x };
        if (p.running && simState.get().running) simState.set({ ...simState.get(), progress: p.fraction });
      })
      .catch(() => undefined);
    if (!live || liveBusy || Date.now() - startedAt < 150) return;
    liveBusy = true;
    void bridge.liveWaveform!(path, live.have())
      .then((c) => {
        if (!simState.get().running || !live.add(c)) return;
        const ds = live.dataset(live.estimateXEnd(prog.fraction, prog.x));
        if (ds) showLive(src, ds);
      })
      .catch(() => undefined)
      .finally(() => (liveBusy = false));
  }, 120);
  let res: SessionRunResult;
  try {
    res = await sessionRun(path, text, libArgs(), overlays);
  } catch (e) {
    clearInterval(poll);
    runningEngine = null;
    simState.set({ ...simState.get(), running: false, progress: null });
    notify(`Simulation failed to start: ${e instanceof Error ? e.message : String(e)}`, "error");
    return;
  }
  clearInterval(poll);
  runningEngine = null;
  logs.set(path, res.log);
  logsChanged.emit();
  if (src instanceof SchematicController) src.setRunDiagnostics(res.diagnostics);
  const message = res.error ?? firstError(res.diagnostics);
  simState.set({ running: false, source: path, startedAt, progress: null, last: { ok: res.ok, elapsedMs: res.elapsedMs, engine: "tspice", message: message ?? undefined } });
  // A stopped or failed run keeps what it computed on screen (without the fixed live X span).
  const partial = live?.dataset(null);
  const liveDoc = workspace.docs.get(waveOf.get(src.id) ?? "");
  if (liveDoc instanceof WaveformController && liveDoc.live && partial && (res.status === "cancelled" || !res.ok)) {
    liveDoc.setDataset(partial);
  }
  if (res.status === "cancelled") {
    notify("Simulation stopped", "warn");
    return;
  }
  const rawPath = res.rawPath ?? res.opRawPath;
  if (!res.ok || !rawPath) {
    notify(`Simulation ${res.status === "unsupported" ? "not supported" : "failed"}${message ? `: ${message}` : ""}`, "error", 6000);
    if (!(src instanceof SchematicController) || !res.diagnostics.length) await showLog(src);
    return;
  }
  await showResults(src, rawPath, res.opRawPath);
  const warn = res.diagnostics.filter((d) => d.severity === "warning").length;
  notify(`${basename(path)} simulated in ${(res.elapsedMs / 1000).toFixed(2)} s${warn ? ` · ${warn} warning${warn > 1 ? "s" : ""}` : ""}`, "success", 2500);
}

function firstError(d: RunDiagnostic[]): string | null {
  const e = d.find((x) => x.severity === "error");
  return e ? `${e.message}${e.line ? ` (line ${e.line})` : ""}` : null;
}

/** A/B comparison: shell out to the configured external simulator (e.g. LTspice). */
async function runExternal(src: DocController): Promise<void> {
  const sim = settings.get().simulator;
  if (!src.path || src.isDirty()) {
    if (!(await saveDoc(src))) return;
  }
  const path = src.path!;
  const startedAt = Date.now();
  runningEngine = "external";
  simState.set({ running: true, source: path, startedAt, progress: null, last: null });
  let res;
  try {
    res = await bridge.runSimulation(path, sim);
  } catch (e) {
    runningEngine = null;
    simState.set({ ...simState.get(), running: false });
    notify(`Simulation failed to start: ${e instanceof Error ? e.message : String(e)}`, "error");
    return;
  }
  runningEngine = null;
  simState.set({ running: false, source: path, startedAt, progress: null, last: { ok: res.ok, elapsedMs: res.elapsedMs, engine: "external" } });
  if (res.log) {
    logs.set(path, res.log);
    logsChanged.emit();
  }
  if (src instanceof SchematicController) src.setRunDiagnostics([]);
  const rawPath = res.rawPath ?? res.opRawPath;
  if (!res.ok || !rawPath) {
    const tail = (res.log || res.stderr || res.stdout || "").trim().split("\n").slice(-4).join("\n");
    notify(`External simulation failed${res.exitCode !== null ? ` (exit ${res.exitCode})` : ""}${tail ? `: ${tail}` : ""}`, "error");
    if (res.log) await showLog(src);
    return;
  }
  await showResults(src, rawPath, res.opRawPath);
  notify(`${basename(path)} simulated by ${basename(sim.command)} in ${(res.elapsedMs / 1000).toFixed(2)} s`, "success", 2500);
}

async function showResults(src: DocController, rawPath: string, opRawPath: string | null): Promise<void> {
  const ds = await bridge.openWaveform(rawPath).catch((e: unknown) => {
    notify(`Couldn't read results: ${e instanceof Error ? e.message : String(e)}`, "error");
    return null;
  });
  if (!ds) return;
  if (src instanceof SchematicController) {
    // Operating point for hover readouts and .op data labels.
    let op = opValuesFrom(ds);
    if (!op && opRawPath && opRawPath !== rawPath) op = await bridge.openWaveform(opRawPath).then(opValuesFrom, () => null);
    src.setOpData(op);
  }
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

/** Show partial results of a running simulation, opening the plot pane on the first data. */
function showLive(src: DocController, ds: WaveDataset): void {
  const existingId = waveOf.get(src.id);
  const existing = existingId ? workspace.docs.get(existingId) : undefined;
  if (existing instanceof WaveformController) {
    existing.setLiveData(ds);
    return;
  }
  const wave = WaveformController.fromDataset(ds, withExt(src.path!, ".raw"));
  wave.live = true;
  void wave.applyDefaultPlotSettings();
  waveOf.set(src.id, wave.id);
  sourceOf.set(wave.id, src.id);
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
  if (runningEngine === "external") {
    if (await bridge.stopSimulation()) notify("Simulation stopped", "warn");
    simState.set({ ...simState.get(), running: false });
    return;
  }
  // The run itself reports "cancelled" when it unwinds.
  if (!(await sessionStop().catch(() => false))) simState.set({ ...simState.get(), running: false, progress: null });
}

/** Netlist the active schematic with the Rust netlister and show it read-only. */
export async function viewNetlist(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  const src = doc instanceof SchematicController && doc.kind !== "symbol" ? doc : null;
  if (!src) {
    notify("Open a schematic to view its netlist.", "info");
    return;
  }
  let res;
  try {
    res = await netlistSchematic(src.path, src.schematic, libArgs());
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
