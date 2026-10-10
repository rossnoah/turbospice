/**
 * Run / Pause / Stop. Simulations run in process through tspice-session,
 * one background job per document (several documents can simulate at
 * once). Progress is polled for the status bar, Pause holds the solver at
 * its last accepted point, Stop keeps what was computed, and diagnostics go
 * to the Problems panel (schematics) or lint markers (netlists).
 *
 * Before a run the analysis directives are checked: none opens Configure
 * Analysis, several offer a choice. An external simulator command (LTspice)
 * stays available behind "Compare with LTspice" in Settings › Simulator.
 */
import { basename, bridge, dirname, withExt } from "../bridge";
import type { SimResultHandle } from "../bridge/types";
import {
  expandedListing,
  netlistSchematic,
  schematicText,
  sessionPause,
  sessionProgress,
  sessionRun,
  sessionStop,
  type MeasValue,
  type RunDiagnostic,
  type SessionRunResult,
} from "../bridge/engine";
import { REF_SUFFIX, type AnalysisKind, type WaveDataset } from "../model/wave";
import { NetlistController } from "../netlist";
import { SchematicController } from "../schematic";
import { chooseAnalysisDialog, configureAnalysisDialog, noAnalysisDialog } from "../schematic/AnalysisDialog";
import {
  commentedAnalyses,
  insertNetlistLine,
  makeAnalysisActive,
  makeNetlistAnalysisActive,
  netlistAnalyses,
  schematicAnalyses,
} from "../schematic/analysis";
import { cleanRunMessage, runHint } from "../schematic/diagnostics";
import { opValuesFrom } from "../schematic/opData";
import { libArgs, settings } from "../settings/settings";
import { collectRunOverlays, resolveInclude } from "../bridge/netlistTools";
import { includeOnLine } from "../netlist/actions";
import { dismissToast, notify, type ToastAction } from "../ui/toast";
import { Emitter, Store } from "../util/store";
import { WaveformController } from "../waveform";
import { LiveDataset } from "../waveform/live";
import { probeExpr } from "../waveform/logic";
import { plotColors } from "../waveform/prefs";
import type { DocController } from "../workspace/types";
import { workspace } from "../workspace/workspace";
import { compareDatasets, isReference, type Comparison } from "./compare";
import { openPath, saveDoc } from "./documents";
import { panelLayout, showBottomTab, toggleDock } from "./layout/panelLayout";
import { clearLint, gotoNextMark, setLintDiagnostics } from "./netlistLint";
import { openSettings } from "./settingsDialogs";
import { clipBefore, formatElapsed, kindOfDirective, logForDisplay, measDataset, measSummary, siblingSources, stemOf, stoppedText } from "./simHelpers";
import { runOptionsFrom, simSettings, updateSimSettings } from "./simSettings";

export interface SimOutcome {
  ok: boolean;
  elapsedMs: number;
  engine: "tspice" | "external";
  message?: string;
  /** Stopped by the user (not a failure). */
  stopped?: boolean;
  stoppedAt?: number | null;
  kind?: AnalysisKind | null;
  warnings?: number;
}

/** State of the run the status bar shows (the active document's, else the latest). */
export interface SimState {
  running: boolean;
  source: string | null;
  startedAt: number;
  /** Fraction complete (0..1) while running, if known. */
  progress: number | null;
  last: SimOutcome | null;
  paused?: boolean;
  /** Independent variable reached, and where it ends. */
  x?: number | null;
  xEnd?: number | null;
  step?: number;
  steps?: number;
  /** Run time without pauses. */
  elapsedMs?: number;
  /** Runs of this document in this session (the current one included). */
  runNumber?: number;
  kind?: AnalysisKind | null;
  /** Simulations running in all documents. */
  jobs?: number;
}

const IDLE: SimState = { running: false, source: null, startedAt: 0, progress: null, last: null };

export const simState = new Store<SimState>(IDLE);

/** Per source path: the state of its current or last run. */
const runs = new Map<string, SimState>();
/** Fires when any run state changes. */
export const runsChanged = new Emitter();
/** Run counter per source path. */
const runCount = new Map<string, number>();
/** Clear Waveforms: drop live points before this x (per source path). */
const clearedAt = new Map<string, number>();
/** Remembered analysis choice per document id. */
const analysisChoice = new Map<string, string>();
/** Last `.meas` results and operating point per source path. */
const lastMeas = new Map<string, MeasValue[]>();
const opResults = new Map<string, WaveDataset>();
export const opChanged = new Emitter();

/** waveform doc id -> source doc id, and the reverse. */
const waveOf = new Map<string, string>();
const sourceOf = new Map<string, string>();
/** Generated (read-only) netlist doc id -> source schematic doc id. */
const generatedFrom = new Map<string, string>();
/** Last log per source path. */
const logs = new Map<string, string>();
/** The `.net` the last run of a schematic wrote, per source path. */
const netlistWritten = new Map<string, string>();
/** Fires when a run stores a new log. */
export const logsChanged = new Emitter();

/**
 * Untitled documents (new drafts, examples) simulate in a private temp
 * folder: doc id -> the input path their run uses there.
 */
const scratch = new Map<string, string>();

/** The path a document's runs are keyed by: its file, or its temp input when untitled. */
export function runPathOf(doc: DocController): string | null {
  return doc.path ?? scratch.get(doc.id) ?? null;
}

/** The temp input path for an untitled document (created on first use). */
async function scratchPathFor(doc: DocController): Promise<string> {
  const known = scratch.get(doc.id);
  if (known) return known;
  const dir = await bridge.engine<string>("scratch_dir", { key: doc.id });
  const stem = doc.title().replace(/\.(asc|cir|net|sp|spi|txt)$/i, "").replace(/[\\/:*?"<>|]+/g, "_").trim() || "untitled";
  const path = `${dir}/${stem}${doc instanceof SchematicController ? ".asc" : ".cir"}`;
  scratch.set(doc.id, path);
  return path;
}

/** The source path a document belongs to (itself, or the schematic/netlist a view came from). */
function sourcePathOf(doc: DocController | null): string | null {
  const src = simulatable(doc);
  const own = src && runPathOf(src);
  if (own) return own;
  if (doc instanceof NetlistController && doc.path && /\.(log|net)$/i.test(doc.path)) return sourceGuess(doc.path);
  if (doc instanceof WaveformController && doc.path) return sourceGuess(doc.path);
  return doc?.path ?? null;
}

/** An open document that is a source of `path` (a results/log file), if any. */
function sourceGuess(path: string): string | null {
  for (const p of siblingSources(path)) {
    const d = workspace.findByPath(p);
    if (d && simulatable(d) === d) return p;
  }
  return null;
}

/**
 * The open source document (root schematic or netlist) a document belongs
 * to: itself, the source of a results view or generated netlist, or an open
 * sibling source of a results file (`x.raw` → `x.asc`). Null if none is open.
 */
export function sourceDocOf(doc: DocController | null): DocController | null {
  const src = simulatable(doc);
  if (src) return src;
  const p = doc?.path && (doc instanceof WaveformController || (doc instanceof NetlistController && /\.(log|net)$/i.test(doc.path))) ? sourceGuess(doc.path) : null;
  return p ? (workspace.findByPath(p) ?? null) : null;
}

/** The last simulation log for a document (or its source), if this session ran it. */
export function logFor(doc: DocController | null): string | null {
  const p = sourcePathOf(doc);
  return p ? (logs.get(p) ?? null) : null;
}

/** Last `.meas` results for a document's source. */
export function measFor(doc: DocController | null): MeasValue[] {
  const p = sourcePathOf(doc);
  return p ? (lastMeas.get(p) ?? []) : [];
}

/** Last `.op`/`.tf` results for a document's source. */
export function opResultFor(doc: DocController | null): WaveDataset | null {
  const p = sourcePathOf(doc);
  return p ? (opResults.get(p) ?? null) : null;
}

/** Run state of a document's source. */
export function runStateFor(doc: DocController | null): SimState | null {
  const p = sourcePathOf(doc);
  return p ? (runs.get(p) ?? null) : null;
}

/** Which engine the external run uses (only one external run at a time). */
let externalRunning = false;

/**
 * The schematic the simulation setup commands edit for `doc`: the schematic
 * itself, or the source schematic of a plot or generated netlist.
 */
export function setupSchematic(doc: DocController | null = workspace.activeDoc()): SchematicController | null {
  if (doc instanceof SchematicController) return doc.kind === "symbol" ? null : doc;
  const src = simulatable(doc);
  return src instanceof SchematicController && src.kind !== "symbol" ? src : null;
}

function simulatable(doc: DocController | null): DocController | null {
  if (!doc || doc.kind === "symbol") return null;
  if (doc instanceof SchematicController) return doc.instance ? doc.instance.parent : doc;
  if (doc instanceof NetlistController && !doc.readOnly && !doc.isLibrary) return doc;
  if (doc instanceof NetlistController) {
    const gen = generatedFrom.get(doc.id);
    return gen ? (workspace.docs.get(gen) ?? null) : null;
  }
  if (doc instanceof WaveformController) {
    const src = sourceOf.get(doc.id);
    return src ? (workspace.docs.get(src) ?? null) : null;
  }
  return null;
}

/**
 * The document to simulate for `doc`: itself, its source, or (for a log,
 * generated netlist or `.raw` opened from disk) the schematic or netlist
 * next to it, opened if needed.
 */
async function resolveSource(doc: DocController | null): Promise<DocController | null> {
  const direct = simulatable(doc);
  if (direct) return direct;
  const path = doc?.path;
  if (!path || !(doc instanceof NetlistController || doc instanceof WaveformController)) return null;
  for (const p of siblingSources(path)) {
    const open = workspace.findByPath(p);
    if (open && simulatable(open) === open) return open;
  }
  for (const p of siblingSources(path)) {
    if (await bridge.fileExists(p).catch(() => false)) {
      const d = await openPath(p);
      if (d && simulatable(d) === d) return d;
    }
  }
  return null;
}

function isRunning(path: string | null | undefined): boolean {
  return !!path && !!runs.get(path)?.running;
}

function anyRunning(): boolean {
  return [...runs.values()].some((r) => r.running) || externalRunning;
}

export function canRun(): boolean {
  const doc = workspace.activeDoc();
  const src = simulatable(doc);
  if (src) return true; // Run while running toggles Pause
  // logs, generated netlists and .raw files with a source next to them
  return !!doc?.path && (doc instanceof NetlistController || doc instanceof WaveformController);
}

export function canStop(): boolean {
  return anyRunning();
}

/** Recompute the status bar's run (the active document's, else the most recent). */
function refreshFocus(): void {
  const p = sourcePathOf(workspace.activeDoc());
  const jobs = [...runs.values()].filter((r) => r.running).length;
  let s = p ? runs.get(p) : undefined;
  if (!s) {
    const running = [...runs.values()].filter((r) => r.running).sort((a, b) => b.startedAt - a.startedAt);
    s = running[0] ?? (lastPath ? runs.get(lastPath) : undefined);
  }
  simState.set({ ...(s ?? IDLE), jobs });
  runsChanged.emit();
}
let lastPath: string | null = null;
workspace.changed.subscribe(refreshFocus);

function setRun(path: string, patch: Partial<SimState>): void {
  const prev = runs.get(path) ?? { ...IDLE, source: path };
  runs.set(path, { ...prev, ...patch });
  lastPath = path;
  refreshFocus();
}

/** The external simulator is used only when explicitly enabled (Compare with LTspice). */
export function usesExternalSimulator(): boolean {
  const s = settings.get().simulator;
  return !!s.useExternal && !!s.command.trim();
}

export async function runActive(): Promise<void> {
  const doc = workspace.activeDoc();
  const src = await resolveSource(doc);
  if (!src) {
    notify("Open a schematic or netlist to simulate.", "warn");
    return;
  }
  // Run while this document is simulating: Pause / Resume, as in LTspice.
  if (isRunning(runPathOf(src))) return togglePause(runPathOf(src));
  if (settings.get().simulator.useExternal && !settings.get().simulator.command.trim()) {
    notify("No external simulator command configured.", "warn");
    openSettings("simulator");
    return;
  }
  return runSource(src);
}

// ---------------------------------------------------------------- analysis checks

interface Prepared {
  text: string | null;
  analysis: string | null;
}

/** Schematics whose run waits for their new analysis directive to be placed. */
const runOnPlace = new Set<string>();

/** Run `src` with the configured simulator (what Run does once the source is known). */
function runSource(src: DocController): Promise<void> {
  return usesExternalSimulator() ? runExternal(src) : runSession(src).then(() => undefined);
}

/**
 * Check the analysis directives and produce the text to simulate: with
 * none, Configure Analysis opens and its directive floats for placement
 * (the run starts when it is placed, so this returns null); with several,
 * the user picks one.
 */
async function prepareRun(src: DocController, agent = false): Promise<Prepared | null> {
  // An agent's run never opens dialogs: what would ask the user is an error for the agent.
  const noAnalysis = "no analysis directive (.tran, .ac, .dc, .op, .noise or .tf): add one first";
  if (src instanceof SchematicController) {
    // A directive still floating: place it (then run), drop it, or keep placing (no run).
    if (src.editor.pendingText()) {
      if (agent) throw new Error("a directive is being placed in the app; place or cancel it first");
      runOnPlace.delete(src.id);
      if (!(await src.settlePendingText("run"))) return null;
    }
    let sch = src.schematic;
    const list = schematicAnalyses(sch.texts);
    let analysis: string | null = null;
    if (agent) {
      if (!list.length) throw new Error(noAnalysis);
      if (list.length > 1) analysis = analysisChoice.get(src.id) ?? null;
    } else if (!list.length) {
      // As in LTspice: the new analysis directive floats on the cursor and
      // the run starts once it is placed (Escape cancels both).
      const seeds = sch.texts.filter((t) => t.kind === "directive").flatMap((t) => commentedAnalyses(t.text));
      const line = await configureAnalysisDialog(".tran 1m", { ...src.dialogContext(), seeds });
      if (!line) return null;
      src.focus();
      runOnPlace.add(src.id);
      let tip = 0;
      src.editor.startPlaceText(line.trim(), "directive", 2, "Left", {
        then: "start the simulation",
        onPlaced: () => {
          if (runOnPlace.delete(src.id) && workspace.docs.has(src.id)) void runSource(src);
        },
        // Placed or cancelled, the tip is over (and a retry doesn't stack a second copy).
        onEnd: () => dismissToast(tip),
      });
      src.floatAtPointer();
      tip = notify("Click on the sheet to place the analysis directive; the simulation starts once it is placed.", "info", 6000);
      return null;
    } else if (list.length > 1) {
      const lines = list.map((a) => a.text);
      const prev = analysisChoice.get(src.id);
      const choice = await chooseAnalysisDialog(lines, prev ? Math.max(0, lines.indexOf(prev)) : 0);
      if (!choice) return null;
      analysis = lines[choice.index];
      analysisChoice.set(src.id, analysis);
      if (choice.makeActive) {
        const changes = makeAnalysisActive(sch.texts, list[choice.index]);
        src.commit({ ...sch, texts: sch.texts.map((t) => (changes.has(t.id) ? { ...t, text: changes.get(t.id)! } : t)) });
        sch = src.schematic;
        analysis = null;
      }
    }
    return { text: await schematicText(sch), analysis };
  }
  if (src instanceof NetlistController) {
    let text = src.text();
    const list = netlistAnalyses(text);
    let analysis: string | null = null;
    if (agent) {
      if (!list.length) throw new Error(noAnalysis);
      if (list.length > 1) analysis = analysisChoice.get(src.id) ?? null;
    } else if (!list.length) {
      if (!(await noAnalysisDialog(src.title()))) return null;
      const line = await configureAnalysisDialog(".tran 1m", { sources: [], nets: [], seeds: commentedAnalyses(text) });
      if (!line) return null;
      text = insertNetlistLine(text, line.trim());
      replaceText(src, text);
    } else if (list.length > 1) {
      const lines = list.map((a) => a.text);
      const prev = analysisChoice.get(src.id);
      const choice = await chooseAnalysisDialog(lines, prev ? Math.max(0, lines.indexOf(prev)) : 0);
      if (!choice) return null;
      analysis = lines[choice.index];
      analysisChoice.set(src.id, analysis);
      if (choice.makeActive) {
        text = makeNetlistAnalysisActive(text, list[choice.index].line);
        replaceText(src, text);
        analysis = null;
      }
    }
    return { text, analysis };
  }
  return { text: null, analysis: null };
}

/** Replace an editable netlist's text as one undoable edit. */
function replaceText(doc: NetlistController, text: string): void {
  const v = doc.view;
  if (v.state.doc.toString() === text) return;
  v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: text } });
}

// ---------------------------------------------------------------- run

/** Save without prompts (an agent's run): bundled library files are left alone. */
async function saveQuietly(d: DocController): Promise<boolean> {
  if (!d.path || (await d.isShippedLibraryFile())) return true;
  await d.save(d.path);
  return true;
}

/**
 * Run `src` with the built-in engine. Returns the run's result (null if the
 * user cancelled a prompt). For an agent (`agent`), nothing prompts: what
 * would is thrown as an error instead.
 */
async function runSession(src: DocController, agent = false): Promise<SessionRunResult | null> {
  // Outputs go next to the input; an untitled document's go to a temp folder.
  // Unsaved edits are simulated as they are.
  const path = src.path ?? (await scratchPathFor(src));
  // Edited sheets and symbols: saved first (the default), or simulated from their unsaved text.
  let overlays: Record<string, string> = {};
  if (settings.get().saveBeforeRun) {
    for (const d of workspace.allDocs()) if (d.path && d.isDirty() && ["schematic", "symbol", "netlist"].includes(d.kind) && !(await (agent ? saveQuietly(d) : saveDoc(d)))) return null;
  } else overlays = await collectRunOverlays(workspace.allDocs(), src);
  let prep: Prepared | null;
  try {
    prep = await prepareRun(src, agent);
  } catch (e) {
    if (agent) throw e;
    notify(`Couldn't prepare ${basename(path)}: ${e instanceof Error ? e.message : String(e)}`, "error");
    return null;
  }
  if (!prep) return null;
  if (isRunning(path)) {
    if (agent) throw new Error(`${basename(path)} is already simulating`);
    return null;
  }
  const startedAt = Date.now();
  const runNumber = (runCount.get(path) ?? 0) + 1;
  runCount.set(path, runNumber);
  clearedAt.delete(path);
  const kind = kindOfDirective(prep.analysis) ?? firstKind(src);
  setRun(path, { running: true, source: path, startedAt, progress: 0, last: null, paused: false, x: null, xEnd: null, step: 0, steps: 0, elapsedMs: 0, runNumber, kind });
  if (src instanceof NetlistController) clearLint(src.view);
  const ss = simSettings.get();
  // Marching waveforms: follow the results store the engine writes while it runs.
  const live = ss.marching && bridge.liveWaveform && !ss.outDir.trim() ? new LiveDataset(path) : null;
  let liveBusy = false;
  let prog = { fraction: 0, x: 0, xEnd: null as number | null };
  const poll = setInterval(() => {
    void sessionProgress(path)
      .then((p) => {
        if (!p.running || !isRunning(path)) return;
        prog = { fraction: p.fraction, x: p.x, xEnd: p.xEnd ?? null };
        setRun(path, { progress: p.fraction, x: p.x, xEnd: p.xEnd ?? null, step: p.step ?? 0, steps: p.steps ?? 0, paused: !!p.paused, elapsedMs: p.elapsedMs ?? p.elapsed_ms });
      })
      .catch(() => undefined);
    if (!live || liveBusy || Date.now() - startedAt < 150 || runs.get(path)?.paused) return;
    liveBusy = true;
    void bridge.liveWaveform!(path, live.have())
      .then((c) => {
        if (!isRunning(path) || !live.add(c)) return;
        let ds = live.dataset(prog.xEnd ?? live.estimateXEnd(prog.fraction, prog.x));
        const cut = clearedAt.get(path);
        if (ds && cut !== undefined) ds = clipBefore(ds, cut);
        if (ds && ds.runs.length) showLive(src, ds);
      })
      .catch(() => undefined)
      .finally(() => (liveBusy = false));
  }, 120);
  let res: SessionRunResult;
  try {
    res = await sessionRun(path, prep.text, libArgs(), { ...runOptionsFrom(ss), analysis: prep.analysis, overlays });
  } catch (e) {
    clearInterval(poll);
    setRun(path, { running: false, progress: null, paused: false });
    if (agent) throw e;
    notify(`Simulation failed to start: ${e instanceof Error ? e.message : String(e)}`, "error");
    return null;
  }
  clearInterval(poll);
  await finishRun(src, path, res, live, kindOfDirective(res.selectedAnalysis) ?? kind);
  return res;
}

/**
 * Run a document for an agent (MCP): the same run as the Run command (the
 * waveforms open here), without dialogs. Resolves when the run has finished.
 */
export async function runForAgent(doc: DocController): Promise<SessionRunResult> {
  const src = simulatable(doc);
  if (!src) throw new Error(`${doc.title()} can't be simulated`);
  const res = await runSession(src, true);
  if (!res) throw new Error("the run did not start");
  return res;
}

function firstKind(src: DocController): AnalysisKind | null {
  if (src instanceof SchematicController) return kindOfDirective(schematicAnalyses(src.schematic.texts)[0]?.text);
  if (src instanceof NetlistController) return kindOfDirective(netlistAnalyses(src.text())[0]?.text);
  return null;
}

async function finishRun(src: DocController, path: string, res: SessionRunResult, live: LiveDataset | null, kind: AnalysisKind | null): Promise<void> {
  logs.set(path, res.log);
  if (res.netlistPath) netlistWritten.set(path, res.netlistPath);
  lastMeas.set(path, res.measurements ?? []);
  logsChanged.emit();
  const stopped = res.status === "cancelled";
  // Stopping isn't a problem: no diagnostics for it.
  const diags = stopped ? res.diagnostics.filter((d) => d.severity !== "error") : res.diagnostics;
  if (src instanceof SchematicController) src.setRunDiagnostics(diags);
  if (src instanceof NetlistController) showNetlistDiagnostics(src, diags, !res.ok && !stopped);
  const errDiag = diags.find((d) => d.severity === "error");
  const message = errDiag ? cleanRunMessage(errDiag.message) : res.error ? cleanRunMessage(res.error) : undefined;
  const warnings = diags.filter((d) => d.severity === "warning").length;
  const last: SimOutcome = { ok: res.ok, elapsedMs: res.elapsedMs, engine: "tspice", message, stopped, stoppedAt: res.stoppedAt ?? null, kind, warnings };
  setRun(path, { running: false, paused: false, progress: null, last });
  const cut = clearedAt.get(path);
  // A stopped or failed run keeps what it computed on screen (without the fixed live X span).
  const partial = live?.dataset(null);
  const liveDoc = workspace.docs.get(waveOf.get(src.id) ?? "");
  const rawPath = res.rawPath ?? res.opRawPath;
  if (liveDoc instanceof WaveformController && liveDoc.live && partial && !rawPath) liveDoc.setDataset(cut !== undefined ? clipBefore(partial, cut) : partial);
  if (stopped) {
    // Neutral: the status bar says where it stopped; the partial results open.
    if (rawPath) await showResults(src, rawPath, res.opRawPath, cut);
    return;
  }
  if (!res.ok || !rawPath) {
    const hint = message ? runHint(errDiag?.code ?? "", message) : undefined;
    const actions: ToastAction[] = [{ label: "Show log", run: () => showBottomTab("log") }];
    if (src instanceof SchematicController && diags.length) actions.unshift({ label: "Problems", run: () => showBottomTab("problems") });
    // Only LTspice can run these: encrypted models and .fra (not in the built-in engine yet).
    const fra = res.diagnostics.some((d) => /\.fra\b.*not supported/i.test(d.message));
    const ltOnly = fra || (!!message && /encrypt/i.test(message));
    if (ltOnly) actions.unshift(settings.get().simulator.command.trim() ? { label: "Run with LTspice", run: () => void runExternal(src) } : { label: "Set up LTspice…", run: () => void openSettings("simulator") });
    if (fra) {
      notify(`${basename(path)}: the built-in simulator doesn't run .fra (frequency response analysis) yet. LTspice can run it.`, "warn", 10000, actions);
      showBottomTab("log");
      return;
    }
    notify(`Simulation ${res.status === "unsupported" ? "not supported" : "failed"}${message ? `: ${message}` : ""}${hint ? ` · ${hint}` : ""}`, "error", 8000, actions);
    // Problems for schematics, the log for netlists, in the bottom panel (no stolen tab).
    showBottomTab(src instanceof SchematicController && diags.length ? "problems" : "log");
    if (rawPath) await showResults(src, rawPath, res.opRawPath, cut, true);
    return;
  }
  await showResults(src, rawPath, res.opRawPath, cut);
  const meas = measSummary(res.measurements ?? []);
  const actions: ToastAction[] = [];
  if (meas) actions.push({ label: "Measurements", run: () => showBottomTab("measurements") });
  if (warnings) actions.push({ label: "Warnings", run: () => showBottomTab(src instanceof SchematicController ? "problems" : "log") });
  notify(
    `${basename(path)} simulated in ${formatElapsed(res.elapsedMs)}${warnings ? ` · ${warnings} warning${warnings > 1 ? "s" : ""}` : ""}${meas ? ` · ${meas}` : ""}`,
    "success",
    meas ? 5000 : 2500,
    actions.length ? actions : undefined,
  );
}

/** Lint markers for a netlist's own lines; the cursor goes to the first error after a failed run. */
function showNetlistDiagnostics(doc: NetlistController, diags: readonly RunDiagnostic[], failed: boolean): void {
  const own = diags.filter((d) => !d.file || !doc.path || sameFile(d.file, doc.path));
  const marks = setLintDiagnostics(doc.view, own);
  if (failed && marks.some((m) => m.severity === "error")) {
    const first = marks.find((m) => m.severity === "error")!;
    doc.gotoLine(first.line);
  }
}

function sameFile(a: string, b: string): boolean {
  const n = (p: string) => p.replace(/\\/g, "/").toLowerCase();
  return n(a) === n(b);
}

/** Next problem in the active netlist (F8). */
export function nextProblem(backwards = false): boolean {
  const d = workspace.activeDoc();
  if (d instanceof NetlistController) return gotoNextMark(d.view, backwards);
  return false;
}

/** The external simulator's (LTspice's) results; only for the run that also shows them. */
interface ExternalRun {
  res: SimResultHandle;
  path: string;
}

/**
 * Run the configured external simulator (LTspice) on `src`. With `outDir`
 * its outputs go there and ours stay where they are. Returns null when it
 * couldn't start or failed (the user has been told).
 */
async function externalRun(src: DocController, outDir: string | null): Promise<ExternalRun | null> {
  const sim = settings.get().simulator;
  if (!sim.command.trim()) {
    notify("Set the LTspice command in Settings › Simulator first.", "warn", 6000, [{ label: "Settings", run: () => void openSettings("simulator") }]);
    return null;
  }
  if (!src.path || src.isDirty()) {
    if (!(await saveDoc(src))) return null;
  }
  const path = src.path!;
  const startedAt = Date.now();
  externalRunning = true;
  const prevLast = runs.get(path)?.last ?? null;
  setRun(path, { running: true, source: path, startedAt, progress: null, last: outDir ? prevLast : null, paused: false, kind: firstKind(src) });
  let res: SimResultHandle;
  try {
    res = await bridge.runSimulation(path, sim, { outDir });
  } catch (e) {
    externalRunning = false;
    setRun(path, { running: false, last: outDir ? prevLast : null });
    notify(`${basename(sim.command)} failed to start: ${e instanceof Error ? e.message : String(e)}`, "error");
    return null;
  }
  externalRunning = false;
  setRun(path, { running: false, progress: null, last: outDir ? prevLast : { ok: res.ok, elapsedMs: res.elapsedMs, engine: "external" } });
  if (res.log && !outDir) {
    logs.set(path, res.log);
    logsChanged.emit();
  }
  const rawPath = res.rawPath ?? res.opRawPath;
  if (!res.ok || !rawPath) {
    const tail = (res.log || res.stderr || res.stdout || "").trim().split("\n").slice(-4).join("\n");
    notify(`${basename(sim.command)} failed${res.exitCode !== null ? ` (exit ${res.exitCode})` : ""}${tail ? `: ${tail}` : ""}`, "error", 8000);
    if (res.log && !outDir) showBottomTab("log");
    return null;
  }
  return { res, path };
}

/** Run with the external simulator (LTspice) and show its results as our own. */
async function runExternal(src: DocController): Promise<void> {
  const r = await externalRun(src, null);
  if (!r) return;
  if (src instanceof SchematicController) src.setRunDiagnostics([]);
  await showResults(src, (r.res.rawPath ?? r.res.opRawPath)!, r.res.opRawPath);
  // .fra Bode data: one file per analyzer.
  for (const p of r.res.extraRawPaths ?? []) {
    const doc = await openPath(p).catch(() => null);
    if (!doc) notify(`Couldn't open ${basename(p)}`, "warn");
  }
  notify(`${basename(r.path)} simulated by ${basename(settings.get().simulator.command)} in ${formatElapsed(r.res.elapsedMs)}`, "success", 2500);
}

/** Last Compare with LTspice result per source path. */
export interface CompareResult extends Comparison {
  source: string;
  ltspiceRaw: string;
  at: number;
}
const comparisons = new Map<string, CompareResult>();
export const compareChanged = new Emitter();

export function comparisonFor(doc: DocController | null): CompareResult | null {
  const p = sourcePathOf(doc);
  return (p && comparisons.get(p)) || [...comparisons.values()].at(-1) || null;
}

const COMPARE_DIR = "ltspice-compare";

/**
 * Compare with LTspice: run the built-in engine, then LTspice into a
 * separate `ltspice-compare/` folder (stale outputs there are removed first),
 * overlay its vectors dashed on our plot and list the largest differences.
 */
export async function compareWithLtspice(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  const src = await resolveSource(doc);
  if (!src) {
    notify("Open a schematic or netlist to compare.", "warn");
    return;
  }
  if (!settings.get().simulator.command.trim()) {
    notify("Compare with LTspice needs the LTspice command (Settings › Simulator).", "warn", 6000, [{ label: "Settings", run: () => void openSettings("simulator") }]);
    return;
  }
  if (anyRunning()) {
    notify("Wait for the running simulation to finish (or stop it) first.", "warn");
    return;
  }
  await runSession(src);
  const path = src.path;
  if (!path || !runs.get(path)?.last?.ok) return;
  const ours = workspace.docs.get(waveOf.get(src.id) ?? "");
  if (!(ours instanceof WaveformController)) {
    notify("Compare with LTspice works on plotted results (not .op/.tf tables).", "warn");
    return;
  }
  notify(`Running ${basename(settings.get().simulator.command)} for comparison…`, "info", 2000);
  const r = await externalRun(src, `${dirname(path)}/${COMPARE_DIR}`);
  if (!r) return;
  const rawPath = r.res.rawPath ?? r.res.opRawPath!;
  let theirs: WaveDataset;
  try {
    theirs = await bridge.openWaveform(rawPath);
  } catch (e) {
    notify(`Couldn't read LTspice's results: ${e instanceof Error ? e.message : String(e)}`, "error");
    return;
  }
  let c: Comparison;
  try {
    c = compareDatasets(ours.ds, theirs);
  } catch (e) {
    notify(`Can't compare: ${e instanceof Error ? e.message : String(e)}`, "warn");
    return;
  }
  // Each plotted trace gets its dashed LTspice twin in the same pane.
  const plotted = ours.state.panes.map((p) => p.traces.map((t) => t.name).filter((n) => !isReference(n)));
  ours.setDataset(c.ds);
  plotted.forEach((names, i) => {
    const refs = names.map((n) => `${n}${REF_SUFFIX}`).filter((n) => c.ds.variables.some((v) => v.name.toLowerCase() === n.toLowerCase()));
    if (refs.length) ours.addTraces(refs, i);
  });
  // Nothing plotted yet (results open empty): show the vector that differs most, with its twin.
  if (plotted.every((p) => p.length === 0) && c.rows[0]) {
    const n = c.rows[0].name;
    const ref = `${n}${REF_SUFFIX}`;
    ours.addTraces(c.ds.variables.some((v) => v.name.toLowerCase() === ref.toLowerCase()) ? [n, ref] : [n], 0);
  }
  comparisons.set(path, { ...c, source: path, ltspiceRaw: rawPath, at: Date.now() });
  compareChanged.emit();
  showBottomTab("compare");
  const worst = c.rows[0];
  notify(
    worst ? `Compared with LTspice: largest difference ${formatPct(worst.rel)} in ${worst.name}` : "Compared with LTspice: no vectors in common",
    worst && worst.rel > 0.01 ? "warn" : "success",
    5000,
    [{ label: "Details", run: () => showBottomTab("compare") }],
  );
}

export function formatPct(rel: number): string {
  if (!Number.isFinite(rel)) return "∞";
  const p = rel * 100;
  return p >= 10 ? `${p.toFixed(0)}%` : p >= 0.01 ? `${p.toPrecision(2)}%` : p === 0 ? "0%" : `${p.toExponential(1)}%`;
}

/** Add a vector and its LTspice twin to the comparison's plot. */
export function plotComparison(name: string): void {
  const c = [...comparisons.values()].find((x) => x.rows.some((r) => r.name === name));
  if (!c) return;
  const src = workspace.findByPath(c.source);
  const wave = src && workspace.docs.get(waveOf.get(src.id) ?? "");
  if (!(wave instanceof WaveformController)) return;
  wave.addTraces([name, `${name}${REF_SUFFIX}`]);
  workspace.activate(wave.id);
}

/** Net names of a schematic's labels (FLAGs, in drawing order), for the auto-plot; null for a netlist. */
export function netLabels(src: DocController): string[] | null {
  if (!(src instanceof SchematicController)) return null;
  return [...new Set(src.schematic.flags.filter((f) => !f.pin && f.name !== "0").map((f) => f.name))];
}

/**
 * A run is about to tile the window (plot above, schematic below): close the
 * bottom panel so both tiles get its height, as in LTspice (which has no such
 * panel). Without this, a 900 px window leaves the schematic ~200 px tall and
 * its fit tiny. The panel's tab bar still reopens it; failed runs keep it
 * (they just showed Problems or the log there).
 */
function makeRoomForPlot(src: DocController, keepPanel: boolean): void {
  if (keepPanel || !(src instanceof SchematicController)) return;
  if (panelLayout.get().bottom.open) toggleDock("bottom", false);
}

async function showResults(src: DocController, rawPath: string, opRawPath: string | null, cut?: number, keepPanel = false): Promise<void> {
  let ds = await bridge.openWaveform(rawPath).catch((e: unknown) => {
    notify(`Couldn't read results: ${e instanceof Error ? e.message : String(e)}`, "error");
    return null;
  });
  if (!ds) return;
  if (cut !== undefined) ds = clipBefore(ds, cut);
  if (src instanceof SchematicController) {
    // Operating point for hover readouts and .op data labels.
    let op = opValuesFrom(ds);
    if (!op && opRawPath && opRawPath !== rawPath) op = await bridge.openWaveform(opRawPath).then(opValuesFrom, () => null);
    src.setOpData(op);
  }
  // .op and .tf results are a table: the bottom panel, not a plot split.
  if (ds.analysis === "op" || ds.analysis === "tf") {
    const key = runPathOf(src);
    if (key) opResults.set(key, ds);
    opChanged.emit();
    showBottomTab("op");
    const existing = workspace.docs.get(waveOf.get(src.id) ?? "");
    if (existing instanceof WaveformController && (existing.live || existing.isOp())) workspace.close(existing.id);
    return;
  }
  const existingId = waveOf.get(src.id);
  const existing = existingId ? workspace.docs.get(existingId) : undefined;
  if (existing instanceof WaveformController) {
    existing.netLabels = netLabels(src);
    existing.setDataset(ds);
    connectProbes(src, existing);
    return;
  }
  const wave = WaveformController.fromDataset(ds, rawPath, netLabels(src));
  await wave.applyDefaultPlotSettings();
  waveOf.set(src.id, wave.id);
  sourceOf.set(wave.id, src.id);
  // LTspice shows the plot above the schematic.
  if (src instanceof SchematicController) src.fitToNextTile();
  makeRoomForPlot(src, keepPanel);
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
  const wave = WaveformController.fromDataset(ds, withExt(runPathOf(src)!, ".raw"), netLabels(src));
  wave.live = true;
  void wave.applyDefaultPlotSettings();
  waveOf.set(src.id, wave.id);
  sourceOf.set(wave.id, src.id);
  if (src instanceof SchematicController) src.fitToNextTile();
  makeRoomForPlot(src, false);
  workspace.openSplit(wave, src.id, "column", true);
  workspace.activate(src.id);
  connectProbes(src, wave);
}

const probeRepaint = new WeakMap<SchematicController, () => void>();

/** Clicking the schematic plots into its results view (while that view is open). */
/**
 * Show signals an agent plotted in the waveform view of `doc`'s results
 * (traces already shown aren't added again). Returns the errors.
 */
export function plotForAgent(doc: DocController, signals: string[]): string[] {
  const src = simulatable(doc);
  const wave = doc instanceof WaveformController ? doc : workspace.docs.get(waveOf.get(src?.id ?? "") ?? "");
  if (!(wave instanceof WaveformController) || wave.isOp()) return [];
  const shown = new Set(wave.state.panes.flatMap((p) => p.traces.map((t) => t.name.toLowerCase())));
  const add = signals.filter((s) => s.trim() && !shown.has(s.trim().toLowerCase()));
  return add.length ? wave.addTraces(add) : [];
}

export function connectProbes(src: DocController, wave: WaveformController): void {
  if (!(src instanceof SchematicController)) return;
  // Signals inside subcircuits are missing because they weren't saved:
  // offer to save them and run again instead of a bare "can't plot".
  const withSubcircuitOffer = (exprs: string[], errors: string[]): string[] => {
    const hier = errors.filter((e) => /^\s*[VI][a-z]*\([^)]*:/i.test(e));
    const expr = hier.length ? (exprs.find((x) => hier[0].startsWith(x.trim())) ?? exprs[0]) : null;
    if (expr && offerSubcircuitSaves(src, expr)) return errors.filter((e) => !hier.includes(e));
    return errors;
  };
  // Plotted nets are drawn in their trace colours: repaint when the plot changes.
  probeRepaint.get(src)?.();
  probeRepaint.set(src, wave.changed.subscribe(() => src.repaint()));
  src.setProbeSink({
    active: () => workspace.docs.get(wave.id) === wave && !wave.isOp(),
    plotted: () => {
      const C = plotColors();
      return wave.state.panes.flatMap((p) => p.traces.map((t) => ({ name: t.name, color: C.trace(t.color, t.rgb) })));
    },
    // A probed logic net plots its logic trace, D(net).
    add: (exprs) => withSubcircuitOffer(exprs, wave.addTraces(exprs.map((e) => probeExpr(wave.ds, e)))),
    // Probing the same target twice: plot it alone in the active pane (P1-17).
    replace: (exprs) => {
      const pane = wave.state.panes.find((p) => p.id === wave.state.activePane);
      for (const t of pane?.traces ?? []) wave.removeTrace(t.id);
      return withSubcircuitOffer(exprs, wave.addTraces(exprs.map((e) => probeExpr(wave.ds, e))));
    },
  });
}

/**
 * A probed subcircuit signal isn't in the results: if the Save Defaults
 * leave it out, offer to turn them on and re-run. True if offered.
 */
export function offerSubcircuitSaves(src: DocController, expr: string): boolean {
  const s = simSettings.get();
  const isV = /^\s*V\(/i.test(expr);
  if ((isV && s.save.subckt_voltages) || (!isV && s.save.subckt_currents)) return false;
  notify(`${expr.trim()} isn't in the results: subcircuit ${isV ? "node voltages" : "device currents"} aren't saved.`, "warn", 10000, [
    {
      label: "Save them and re-run",
      run: () => {
        updateSimSettings({ save: { ...simSettings.get().save, subckt_voltages: true, subckt_currents: true } });
        void runSession(src);
      },
    },
    { label: "Settings", run: () => void openSettings("simulator") },
  ]);
  return true;
}

/** The running run the Pause/Stop/Clear commands act on. */
function focusedRunning(): string | null {
  const s = simState.get();
  if (s.running && s.source) return s.source;
  return [...runs.entries()].find(([, r]) => r.running)?.[0] ?? null;
}

export async function stopSimulation(): Promise<void> {
  if (externalRunning) {
    if (await bridge.stopSimulation()) notify("Simulation stopped", "info");
    externalRunning = false;
    for (const [p, r] of runs) if (r.running) setRun(p, { running: false });
    return;
  }
  const path = focusedRunning();
  // The run itself reports "cancelled" when it unwinds.
  if (!(await sessionStop(path).catch(() => false)) && path) setRun(path, { running: false, progress: null, paused: false });
}

/** Pause or resume a running simulation (Run while running does this too). */
export async function togglePause(path: string | null = focusedRunning()): Promise<void> {
  if (!path || !isRunning(path) || externalRunning) return;
  const paused = !runs.get(path)?.paused;
  if (await sessionPause(path, paused).catch(() => false)) setRun(path, { paused });
}

export function canPause(): boolean {
  return !!focusedRunning() && !externalRunning;
}

/**
 * Clear Waveforms: forget the plotted history of the running simulation up
 * to now; the traces continue from the current point.
 */
export function clearWaveforms(): void {
  const path = focusedRunning();
  if (!path) {
    notify("Clear Waveforms works while a simulation is running.", "info");
    return;
  }
  const x = runs.get(path)?.x;
  if (x === null || x === undefined) return;
  clearedAt.set(path, x);
  const src = workspace.allDocs().find((d) => runPathOf(d) === path);
  const wave = src ? workspace.docs.get(waveOf.get(src.id) ?? "") : undefined;
  if (wave instanceof WaveformController && wave.live) wave.setLiveData(clipBefore(wave.ds, x));
}

// ---------------------------------------------------------------- analysis directives

/** "Make active" for the selected analysis directive (comments out the others). */
export function makeSelectedAnalysisActive(doc: DocController | null = workspace.activeDoc()): void {
  if (doc instanceof NetlistController && !doc.readOnly) {
    const line = doc.view.state.doc.lineAt(doc.view.state.selection.main.head).number - 1;
    const a = netlistAnalyses(doc.text()).find((x) => x.line === line);
    if (!a) {
      notify("Put the cursor on an analysis line (.tran, .ac, ...) first.", "info");
      return;
    }
    replaceText(doc, makeNetlistAnalysisActive(doc.text(), a.line));
    return;
  }
  if (!(doc instanceof SchematicController)) return;
  const sel = doc.editor.selection();
  const list = schematicAnalyses(doc.schematic.texts);
  const target = sel ? list.find((a) => a.id === sel.id) : undefined;
  if (!target) {
    notify("Select an analysis directive (.tran, .ac, ...) first.", "info");
    return;
  }
  const changes = makeAnalysisActive(doc.schematic.texts, target);
  if (!changes.size) return;
  doc.commit({ ...doc.schematic, texts: doc.schematic.texts.map((t) => (changes.has(t.id) ? { ...t, text: changes.get(t.id)! } : t)) });
  analysisChoice.delete(doc.id);
  notify(`${target.text} is now the only active analysis.`, "success", 2500);
}

// ---------------------------------------------------------------- netlist views

/** Netlist the active schematic with the Rust netlister and show it read-only. */
export async function viewNetlist(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  const src = doc instanceof SchematicController && doc.kind !== "symbol" ? doc : doc ? sourceDocOf(doc) : null;
  if (!(src instanceof SchematicController)) {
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
  const open = workspace.allDocs().find((d) => d instanceof NetlistController && d.readOnly && generatedFrom.get(d.id) === src.id && d.title() === name);
  if (open instanceof NetlistController) {
    open.setText(res.text);
    workspace.activate(open.id);
    return;
  }
  const view = new NetlistController(null, res.text, { readOnly: true, name });
  generatedFrom.set(view.id, src.id);
  workspace.open(view);
}

/** What a read-only netlist document is (for its header bar). */
export function generatedInfo(doc: NetlistController): { source: DocController | null; kind: "netlist" | "listing" | "log" | "other" } {
  const gen = generatedFrom.get(doc.id);
  const source = gen ? (workspace.docs.get(gen) ?? null) : null;
  const t = doc.title().toLowerCase();
  if (t.endsWith(".log")) return { source, kind: "log" };
  if (t.includes("expanded")) return { source, kind: "listing" };
  if (t.endsWith(".net")) return { source, kind: "netlist" };
  return { source, kind: "other" };
}

/**
 * Where a read-only text document lives on disk, for the Properties panel:
 * a generated netlist is the `.net` the last run wrote next to the schematic
 * (or will write), a log is its `.log`, a listing is never written.
 */
export function generatedLocation(doc: NetlistController): { path: string | null; note: string } {
  const info = generatedInfo(doc);
  const srcPath = info.source?.path ?? null;
  if (info.kind === "netlist") {
    const written = srcPath ? netlistWritten.get(srcPath) : undefined;
    if (written) return { path: written, note: "Written by the last run" };
    if (srcPath) return { path: `${stemOf(srcPath)}.net`, note: "Written there when you run" };
    return { path: null, note: "Not written: save the schematic first" };
  }
  if (info.kind === "listing") return { path: null, note: "Shown only, not written to disk" };
  if (doc.path) return { path: doc.path, note: "" };
  return { path: null, note: "Not saved yet" };
}

/** Edit as Netlist: save the generated netlist as a `.cir` and open it for editing. */
export async function editAsNetlist(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  if (!(doc instanceof NetlistController)) return;
  const src = generatedFrom.get(doc.id) ? workspace.docs.get(generatedFrom.get(doc.id)!) : null;
  const base = src?.path ?? doc.path;
  const def = base ? `${stemOf(base)}.cir` : withExt(doc.title(), ".cir");
  const path = await bridge.saveDialog({ title: "Save netlist as", defaultPath: def, filters: [{ name: "SPICE netlist", extensions: ["cir", "net", "sp"] }] });
  if (!path) return;
  await bridge.writeFile(path, new TextEncoder().encode(doc.text().replace(/\n/g, "\r\n")));
  await openPath(path);
}

/** Expanded listing: the flattened circuit of the active schematic/netlist (or a generated netlist's source). */
export async function showExpandedListing(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  const src = simulatable(doc) ?? (doc instanceof NetlistController ? doc : null);
  if (!src?.path) {
    notify("Save the circuit first to see its expanded listing.", "info");
    return;
  }
  let text: string | null = null;
  if (src instanceof SchematicController) text = await schematicText(src.schematic);
  else if (src instanceof NetlistController) text = src.text();
  let res;
  try {
    res = await expandedListing(src.path, text, libArgs());
  } catch (e) {
    notify(`Expanded listing failed: ${e instanceof Error ? e.message : String(e)}`, "error");
    return;
  }
  const errors = res.diagnostics.filter((d) => d.severity === "error");
  const body = res.text || errors.map((d) => `* error: ${cleanRunMessage(d.message)}${d.line ? ` (line ${d.line})` : ""}`).join("\n");
  const name = `${basename(stemOf(src.path))} (expanded).txt`;
  const open = workspace.allDocs().find((d) => d instanceof NetlistController && d.readOnly && d.title() === name);
  if (open instanceof NetlistController) {
    open.setText(body);
    workspace.activate(open.id);
    return;
  }
  const view = new NetlistController(null, body, { readOnly: true, name });
  generatedFrom.set(view.id, src.id);
  workspace.open(view);
}

/** Refresh a generated netlist or listing from its source. */
export async function refreshGenerated(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  if (!(doc instanceof NetlistController)) return;
  const info = generatedInfo(doc);
  if (info.kind === "listing") return showExpandedListing(info.source ?? doc);
  if (info.kind === "log") return showLogDocument(info.source ?? doc);
  if (info.source) return viewNetlist(info.source);
}

/**
 * Open the file an `.include`/`.lib` line refers to (the one under the
 * cursor, else the first), resolved like the simulator does (next to the
 * circuit, then the library search paths). A generated netlist resolves
 * against its source schematic.
 */
export async function openInclude(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  if (!(doc instanceof NetlistController)) return;
  let inc = includeOnLine(doc, doc.cursorLine());
  const lines = doc.view.state.doc.lines;
  for (let n = 1; !inc && n <= lines; n++) inc = includeOnLine(doc, n);
  if (!inc) {
    notify("This netlist has no .include or .lib lines.", "info");
    return;
  }
  const genSrc = generatedFrom.get(doc.id);
  const src = genSrc ? workspace.docs.get(genSrc) : null;
  const base = src?.path ?? doc.path;
  const path = await resolveInclude(base, inc.file, inc.kind === "lib", libArgs()).catch(() => null);
  if (!path) {
    notify(`Couldn't find ${inc.file} next to ${base ? basename(base) : "this netlist"} or on the library search paths.`, "warn", 5000);
    return;
  }
  await openPath(path);
}

// ---------------------------------------------------------------- logs, measurements, .op

/** Show the SPICE output log in the bottom panel (no tab is taken over). */
export async function showLog(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  const p = sourcePathOf(doc);
  if (p && !logs.has(p)) {
    try {
      const b = await bridge.readFile(withExt(p, ".log"));
      logs.set(p, new TextDecoder(b[1] === 0 ? "utf-16le" : "utf-8").decode(b));
      logsChanged.emit();
    } catch {
      /* no log on disk */
    }
  }
  showBottomTab("log");
}

/** Open the log as a read-only document tab. */
export async function showLogDocument(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  const src = simulatable(doc) ?? doc;
  const path = src?.path;
  if (!path) {
    notify("No simulation log yet.", "info");
    return;
  }
  const logPath = withExt(path, ".log");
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
  text = logForDisplay(text);
  const open = workspace.allDocs().find((d) => d instanceof NetlistController && d.readOnly && d.path === logPath);
  if (open instanceof NetlistController) {
    open.setText(text);
    workspace.activate(open.id);
    return;
  }
  workspace.open(new NetlistController(logPath, text, { readOnly: true, name: basename(logPath) }));
}

/** Jump to `file(line:col)` from the log: a netlist opens at the line; a schematic's generated netlist reveals the element. */
export async function openLocation(file: string, line: number): Promise<void> {
  const open = workspace.allDocs().find((d) => d.path && sameFile(d.path, file));
  if (open instanceof NetlistController) {
    workspace.activate(open.id);
    open.gotoLine(line);
    return;
  }
  if (/\.net$/i.test(file)) {
    // A schematic's netlist: show the schematic's problem for that line, if any.
    const sch = workspace.allDocs().find((d) => d instanceof SchematicController && d.path && sameFile(stemOf(d.path), stemOf(file)));
    if (sch instanceof SchematicController) {
      workspace.activate(sch.id);
      const p = sch.diagnostics.runProblems().find((x) => x.ids.length || x.at);
      if (p) sch.diagnostics.reveal(p);
      return;
    }
  }
  const d = await openPath(file);
  if (d instanceof NetlistController) d.gotoLine(line);
}

/** Plot stepped `.meas` results against the step parameter in a new waveform tab. */
export function plotSteppedMeasurements(doc: DocController | null = workspace.activeDoc(), names?: string[]): boolean {
  const ms = measFor(doc);
  const ds = measDataset(ms, names);
  if (!ds) {
    notify("No stepped .meas results to plot (run a .step with .meas first).", "info");
    return false;
  }
  const p = sourcePathOf(doc);
  ds.title = p ? `${basename(p)} measurements` : "Measurements";
  const wave = WaveformController.fromDataset(ds, null);
  workspace.open(wave);
  wave.addTraces(ds.variables.slice(1).map((v) => v.name));
  return true;
}

/** "Run .meas file…": evaluate a file of `.meas` statements against the open results. */
export async function runMeasFile(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  const wave = doc instanceof WaveformController ? doc : (workspace.docs.get(waveOf.get(simulatable(doc)?.id ?? "") ?? "") as WaveformController | undefined);
  const raw = wave?.path;
  if (!raw) {
    notify("Open simulation results first.", "info");
    return;
  }
  const picked = await bridge.openDialog({ title: "Run .meas statements from", filters: [{ name: "SPICE text", extensions: ["meas", "txt", "cir", "net", "sp"] }] });
  if (!picked?.[0]) return;
  let script: string;
  try {
    script = new TextDecoder().decode(await bridge.readFile(picked[0]));
  } catch (e) {
    notify(`Couldn't read ${basename(picked[0])}: ${e instanceof Error ? e.message : String(e)}`, "error");
    return;
  }
  try {
    const r = await bridge.engine<{ log: string; measurements: MeasValue[] }>("meas_run", { raw, script });
    const p = sourcePathOf(doc) ?? raw;
    logs.set(p, `${logs.get(p) ?? ""}\n* ${basename(picked[0])}\n${r.log}`);
    lastMeas.set(p, r.measurements);
    logsChanged.emit();
    showBottomTab("measurements");
  } catch (e) {
    notify(`.meas failed: ${e instanceof Error ? e.message : String(e)}`, "error");
  }
}

/** Status line of a stopped run ("Stopped at t = 5ms"). */
export function stoppedLabel(s: SimState): string {
  return stoppedText(s.last?.kind ?? s.kind ?? null, s.last?.stoppedAt);
}

/** Exposed for tests and the screenshot script. */
export const __test = { runs, setRun, refreshFocus, lastMeas, logs, opResults, generatedFrom };
