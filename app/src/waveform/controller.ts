/**
 * WaveformController: one open waveform document (a `.raw` dataset plus the
 * user's view of it). Holds the immutable view state with undo/redo and a
 * separate zoom history, and implements every waveform command.
 */
import { basename, withExt } from "../bridge";
import { openWaveformLazy } from "../bridge/wave";
import { notify } from "../ui/toast";
import { repeatToolsOn } from "../settings/settings";
import { openPlotSettings, savePlotSettings } from "../bridge/engine";
import type { WaveDataset, WaveDigital } from "../model/wave";
import { Emitter } from "../util/store";
import { DocController } from "../workspace/types";
import { formatEngLabel, panRange, zoomRange, type Range } from "./axes";
import {
  SeriesCache,
  dB,
  groupDelay,
  interpAt,
  isDerived,
  isLoaded,
  labelledTraces,
  nearestIndex,
  phaseDeg,
  resolveTrace,
  resolveTraceChecked,
  runLabel,
  traceUses,
  unwrapDeg,
} from "./data";
import { integrateTrace, type IntegrateResult } from "./integrate";
import { digitalFor, formatWord, isDigitalName, nextEdge, numericValue, valueAt, type Radix } from "./logic";
import { minMaxInRange, type MinMax } from "./minmax";
import { buildPaneModel, fitAxis, fullX, lineSeries, selectedRuns, type PaneModel, type PlotLine } from "./plotmodel";
import { applyPlotSettings, plotSettingsFor, type PlotSettingsDoc } from "./plt";
import { wavePrefs } from "./prefs";
import * as S from "./state";
import type { Annotation, AnnotationKind, CursorState, EyeState, PaneState, PhaseMode, ViewState, YScale } from "./state";
import type { ComplexMode } from "./data";
import { platformText } from "../commands/platformText";

export type AnnotationTool = AnnotationKind;
export type WaveMode = "normal" | "zoomArea" | "delete" | "pan" | "move" | "stretch" | "duplicate" | "minmax" | AnnotationTool;

/** Transient drawing overlay (box zoom rectangle), in CSS px of the pane canvas. */
export interface Overlay {
  paneId: string;
  box: { x0: number; y0: number; x1: number; y1: number };
  /** Min/Max Cursors preview markers (CSS px). */
  marks?: { x: number; y: number; label: "min" | "max" }[];
}

export interface CursorValue {
  label: string;
  value: number;
  unit: string;
  /** Shown instead of the number (a logic value: `1`, `X`, `3Fh`); no Δ or slope. */
  text?: string;
}

export interface CursorReading {
  index: 0 | 1;
  traceName: string;
  color: number;
  rgb?: string;
  /** Position on the dataset axis (time, frequency). */
  x: number;
  xUnit: string;
  /** Parametric plots: the plotted x quantity at the cursor. */
  xValue?: CursorValue;
  values: CursorValue[];
  runLabel: string | null;
  /** 0-based run and the number of runs shown. */
  run: number;
  runIndex: number;
  runCount: number;
  /** Complex data: the value at the cursor (for ratios between cursors). */
  complex?: { re: number; im: number };
  /** The trace's place among the pane's drawn traces (picks its figure line style, as in the legend). */
  lineIndex: number;
}

/** Zoom-relevant part of the state, for Zoom Back. */
interface ZoomSnap {
  x: Range | null;
  panes: { id: string; x: Range | null; y: Range | null; y2: Range | null }[];
}

/** Integration card (Ctrl+click on a trace label). */
export interface IntegrationCard {
  traceId: string;
  result: IntegrateResult;
}

const HINT = platformText("Drag: zoom · Wheel: zoom X · Right-drag: pan · Right-click: menu");
const COALESCE_MS = 600;

const MODE_HINTS: Partial<Record<WaveMode, string>> = {
  zoomArea: "Zoom: drag a rectangle · Esc to cancel",
  delete: "Delete: click a trace or label · Esc to exit",
  text: "Text: click to place · Esc to cancel",
  line: "Line: drag · Esc to exit",
  arrow: "Arrow: drag tail to head · Esc to exit",
  box: "Box: drag · Esc to exit",
  ellipse: "Ellipse: drag · Esc to exit",
  move: "Move: drag an annotation · Esc to exit",
  stretch: "Stretch: drag an end point · Esc to exit",
  duplicate: "Duplicate: drag an annotation · Esc to exit",
  pan: "Pan: drag the plot · Esc to exit",
  minmax: "Min/Max: drag across a range · Esc to cancel",
};

/** Tools that end after one action unless tools repeat (Settings) or Shift is held. */
const ONE_SHOT = new Set<WaveMode>(["delete", "minmax", "line", "arrow", "box", "ellipse", "move", "stretch", "duplicate"]);

export class WaveformController extends DocController {
  readonly kind = "waveform" as const;
  readonly context = "waveform" as const;
  /** Fires on view-state or mode changes (re-render React + repaint). */
  readonly view = new Emitter();
  /** Fires for overlay-only changes (repaint canvases). */
  readonly repaint = new Emitter();
  /** Fires to abort an in-progress mouse interaction (Escape). */
  readonly abort = new Emitter();
  /**
   * Reverse cross-probe (Alt+click a label, or "Highlight in Schematic"):
   * `probeRequest` holds the trace expression. The app wires this to the
   * schematic that produced the data.
   */
  readonly crossProbe = new Emitter();
  probeRequest: string | null = null;
  /** Duration of the last pane draw (ms), for diagnostics. */
  lastFrameMs = 0;

  ds: WaveDataset;
  cache: SeriesCache;
  mode: WaveMode = "normal";
  overlay: Overlay | null = null;
  /** Element to focus (set by WaveformView). */
  root: HTMLElement | null = null;
  /** The integration card, if open (not part of undo). */
  integration: IntegrationCard | null = null;
  /** Selected annotation (pane id + annotation id). */
  selected: { paneId: string; id: string } | null = null;
  /** Cursor the arrow keys move. */
  activeCursor: 0 | 1 = 0;
  /** Hovered trace run (tooltip / highlight). */
  hoverRun: { paneId: string; traceId: string; run: number } | null = null;

  private _state: ViewState = S.initialState();
  /** Net names of the source schematic's labels (null: no schematic), for the auto-plot. */
  netLabels: readonly string[] | null = null;
  private undoStack: ViewState[] = [];
  private redoStack: ViewState[] = [];
  private zoomStack: ZoomSnap[] = [];
  private coalesce: { key: string; t: number } | null = null;
  private hover = "";
  /** Text the status bar keeps after Esc cancels a zoom box (the Δ measurement). */
  private sticky = "";

  /**
   * `labels`: net names of the source schematic's labels, for the
   * "plot labelled nets" auto-plot (see `labelledTraces`).
   */
  constructor(ds: WaveDataset, path: string | null, labels?: readonly string[] | null) {
    super(path);
    this.ds = ds;
    this.cache = new SeriesCache(ds);
    this.netLabels = labels ?? null;
    if (!this.isOp()) this.autoPlot(false);
    this.undoStack = [];
  }

  static async open(path: string): Promise<WaveformController> {
    // Big files open lazily on the desktop: header and axis first, traces when plotted.
    const ds = await openWaveformLazy(path);
    const doc = new WaveformController(ds, path);
    await doc.applyDefaultPlotSettings();
    return doc;
  }

  // ------------------------------------------------------------ plot settings (.plt)

  /** Last plot-settings file loaded or saved. */
  pltPath: string | null = null;
  /** The last plot-settings document read or written (keeps byte-exact lines). */
  pltDoc: PlotSettingsDoc | null = null;

  /** `<name>.plt` next to `<name>.raw`, LTspice's default. */
  defaultPltPath(): string | null {
    const p = this.path ?? this.ds.path ?? null;
    return p ? withExt(p, ".plt") : null;
  }

  /** Apply `<name>.plt` if it exists (as LTspice does when opening a `.raw`). No undo entry. */
  async applyDefaultPlotSettings(): Promise<boolean> {
    const p = this.defaultPltPath();
    if (!p || this.isOp()) return false;
    try {
      return await this.loadPlotSettings(p, false);
    } catch (e) {
      console.warn(`plot settings ${p}`, e);
      return false;
    }
  }

  /**
   * Load a plot-settings file. Returns false if it doesn't exist or has no
   * section for this analysis. Throws on read errors.
   */
  async loadPlotSettings(path: string, undoable = true): Promise<boolean> {
    const doc = await openPlotSettings<PlotSettingsDoc>(path);
    if (!doc) return false;
    return this.applyPlotSettingsDoc(doc, path, undoable);
  }

  /** Apply a parsed plot-settings document (see `loadPlotSettings`). */
  applyPlotSettingsDoc(doc: PlotSettingsDoc, path: string | null, undoable = true): boolean {
    const r = applyPlotSettings(this._state, doc, this.ds);
    if (!r) return false;
    this.pltPath = path;
    this.pltDoc = doc;
    if (undoable) this.commit(r.state);
    else this.set(r.state);
    this.missingTraces = r.missing;
    return true;
  }

  /** Traces named by the last plot-settings file that this dataset doesn't have. */
  missingTraces: string[] = [];

  /** Save the current view as this analysis's section of a plot-settings file. */
  async savePlotSettings(path: string): Promise<void> {
    const existing = await openPlotSettings<PlotSettingsDoc>(path).catch(() => null);
    const doc = this.plotSettingsDoc(existing ?? (path === this.pltPath ? this.pltDoc : null));
    await savePlotSettings(path, doc);
    this.pltPath = path;
    this.pltDoc = doc;
  }

  /** The plot-settings document for the current view, merged into `existing`. */
  plotSettingsDoc(existing: PlotSettingsDoc | null = this.pltDoc): PlotSettingsDoc {
    return plotSettingsFor(this._state, this.ds, this.cache, existing);
  }

  static fromDataset(ds: WaveDataset, path: string | null, labels?: readonly string[] | null): WaveformController {
    return new WaveformController(ds, path ?? ds.path ?? null, labels);
  }

  // ------------------------------------------------------------ doc basics

  title(): string {
    if (this.path) return basename(this.path);
    return this.ds.title || "Waveform";
  }

  statusText(): string {
    const m = MODE_HINTS[this.mode];
    if (m) return ONE_SHOT.has(this.mode) && !repeatToolsOn() ? m.replace(" · Esc", " · Shift repeats · Esc") : m;
    return this.hover || this.sticky || HINT;
  }

  /** Set the status-bar text (mouse readout); empty restores the hint. */
  setHover(text: string): void {
    if (text === this.hover) return;
    this.hover = text;
    if (text) this.sticky = "";
    this.changed.emit();
  }

  /** Keep a measurement on the status bar until the mouse moves again (Esc during a zoom drag). */
  keepStatus(text: string): void {
    this.sticky = text;
    this.hover = "";
    this.changed.emit();
  }

  focus(): void {
    this.root?.focus({ preventScroll: true });
  }

  isOp(): boolean {
    return this.ds.analysis === "op" || this.ds.analysis === "tf";
  }

  get state(): ViewState {
    return this._state;
  }

  // ------------------------------------------------------------ state & undo

  /**
   * Apply a new state with undo. `coalesce` merges rapid repeated changes
   * (wheel zoom) into one undo step; `zoom` records a Zoom Back entry.
   */
  commit(next: ViewState, opts: { coalesce?: string; zoom?: boolean } = {}): void {
    const prev = this._state;
    if (opts.zoom && next.autorange && (next.x !== prev.x || next.panes.some((p, i) => p.x !== prev.panes[i]?.x))) next = this.autorangeState(next);
    if (S.sameState(prev, next)) return;
    const now = performance.now();
    const merge = opts.coalesce && this.coalesce && this.coalesce.key === opts.coalesce && now - this.coalesce.t < COALESCE_MS;
    if (!merge) {
      this.undoStack.push(prev);
      if (this.undoStack.length > 200) this.undoStack.shift();
      if (opts.zoom) this.zoomStack.push(zoomSnap(prev));
    }
    this.coalesce = opts.coalesce ? { key: opts.coalesce, t: now } : null;
    this.redoStack = [];
    this.set(next);
  }

  /** Set state without an undo entry (live drags); see `endLive`. */
  setLive(next: ViewState): void {
    this.set(next);
  }

  /** Finish a live interaction that started from `before`. */
  endLive(before: ViewState, zoom = false): void {
    if (zoom && this._state.autorange) this.set(this.autorangeState(this._state));
    if (S.sameState(before, this._state)) return;
    this.undoStack.push(before);
    if (zoom) this.zoomStack.push(zoomSnap(before));
    this.redoStack = [];
    this.coalesce = null;
  }

  private set(next: ViewState): void {
    this._state = next;
    if (this.ds.lazy) void this.loadPlotted();
    this.view.emit();
    this.changed.emit();
  }

  canUndo(): boolean {
    return this.undoStack.length > 0;
  }
  canRedo(): boolean {
    return this.redoStack.length > 0;
  }

  undo(): void {
    const prev = this.undoStack.pop();
    if (!prev) return;
    this.redoStack.push(this._state);
    this.coalesce = null;
    this.set(prev);
  }

  redo(): void {
    const next = this.redoStack.pop();
    if (!next) return;
    this.undoStack.push(this._state);
    this.coalesce = null;
    this.set(next);
  }

  setMode(mode: WaveMode): void {
    if (this.mode === mode) return;
    this.mode = mode;
    this.view.emit();
    this.changed.emit();
  }

  /**
   * A tool finished one action (deleted a trace, drew an annotation): back
   * to normal unless tools repeat (Settings) or Shift was held.
   */
  finishTool(shift: boolean): void {
    if (this.mode === "normal" || shift || repeatToolsOn()) return;
    this.setMode("normal");
  }

  endMode(): void {
    if (this.mode === "normal" && !this.overlay) return;
    this.abort.emit();
    this.overlay = null;
    this.setMode("normal");
    this.repaint.emit();
  }

  /** Escape: cancel modes, drags, the integration card and the annotation selection. */
  escape(): void {
    this.abort.emit();
    this.overlay = null;
    this.integration = null;
    this.selected = null;
    this.setMode("normal");
    this.view.emit();
    this.repaint.emit();
  }

  setOverlay(o: Overlay | null): void {
    this.overlay = o;
    this.repaint.emit();
  }

  // ------------------------------------------------------------ dataset

  /**
   * Replace the data (e.g. after a re-run). Panes and traces are kept when
   * their names still exist; zoom resets to fit the new data.
   */
  setDataset(ds: WaveDataset): void {
    const wasLive = this.live;
    this.live = false;
    this.livePaused = false;
    this.pendingLive = null;
    this.ds = ds;
    this.cache = new SeriesCache(ds);
    let st = ds.lazy ? this._state : S.pruneTraces(this._state, (n) => resolveTrace(ds, n) !== null);
    // After live data, keep a zoom the user set while it marched.
    if (!wasLive) st = S.resetZoom(st);
    st = { ...st, steps: st.steps && st.steps.every((i) => i < ds.runs.length) ? st.steps : null };
    st = { ...st, cursors: st.cursors.map((c) => (c ? this.clampCursor(st, c) : null)) as ViewState["cursors"] };
    this._state = st;
    this.zoomStack = [];
    this.undoStack = [];
    this.redoStack = [];
    this.integration = null;
    if (!this.isOp() && st.panes.every((p) => p.traces.length === 0)) this.autoPlot(false);
    if (ds.lazy) void this.loadPlotted();
    this.view.emit();
    this.changed.emit();
  }

  /** True while the data is a running simulation's partial results. */
  live = false;
  /** Marching updates are paused (the latest data waits in `pendingLive`). */
  livePaused = false;
  private pendingLive: WaveDataset | null = null;

  /**
   * Partial data from a running simulation (marching waveforms). Unlike
   * `setDataset`, the view (traces, zoom, cursors) and undo history stay;
   * the caller throttles how often this runs. Series of runs that didn't
   * change are kept (incremental update); while paused, the data is held
   * back until `resumeLive`.
   */
  setLiveData(ds: WaveDataset): void {
    this.live = true;
    // Paused, or marching updates turned off in Settings › Waveforms: hold the data back.
    if (this.livePaused || !wavePrefs.get().marching) {
      this.pendingLive = ds;
      this.changed.emit();
      return;
    }
    const old = this.ds;
    const oldCache = this.cache;
    this.ds = ds;
    this.cache = new SeriesCache(ds);
    if (old.variables.length === ds.variables.length) {
      const same = new Set<number>();
      ds.runs.forEach((r, i) => {
        if (old.runs[i] && old.runs[i].points === r.points) same.add(i);
      });
      this.cache.adopt(oldCache, same);
    }
    if (!this.isOp() && this._state.panes.every((p) => p.traces.length === 0)) this.autoPlot(false);
    this.view.emit();
    this.changed.emit();
  }

  /** Pause or resume marching updates. */
  setLivePaused(on: boolean): void {
    if (this.livePaused === on) return;
    this.livePaused = on;
    if (!on && this.pendingLive) {
      const ds = this.pendingLive;
      this.pendingLive = null;
      this.setLiveData(ds);
    }
    this.changed.emit();
    this.view.emit();
  }

  /** Replace the whole view without undo (new documents such as FFT results). */
  resetView(st: ViewState): void {
    this._state = st;
    this.undoStack = [];
    this.redoStack = [];
    this.zoomStack = [];
    this.view.emit();
    this.changed.emit();
  }

  /**
   * Results with nothing plotted (REVIEW-1 R1-03): LTspice opens an empty
   * plot and waits for the user to probe, and so do we by default. With
   * Settings › Waveforms › "Plot labelled nets", the nets the user
   * labelled (the schematic's FLAGs, see `labelledTraces`) are plotted instead. A .plt next to the results
   * still wins (applied after this).
   */
  autoPlot(undoable = true): void {
    if (wavePrefs.get().autoPlot !== "labelled") return;
    const names = labelledTraces(this.ds, 6, this.netLabels);
    if (names.length === 0) return;
    const next = S.addTraces(this._state, names);
    if (undoable) this.commit(next);
    else this._state = next;
  }

  // ------------------------------------------------------------ lazy loading

  private loading: Promise<void> | null = null;

  /** Variables `names` read that aren't loaded yet. */
  missingVars(names: string[]): number[] {
    if (!this.ds.lazy) return [];
    const need = new Set<number>();
    for (const n of names) for (const i of traceUses(this.ds, n)) if (!isLoaded(this.ds, i)) need.add(i);
    return [...need];
  }

  /** Load what `names` need (lazy datasets). */
  async ensureLoaded(names: string[]): Promise<void> {
    const lazy = this.ds.lazy;
    const need = this.missingVars(names);
    if (!lazy || need.length === 0) return;
    await lazy.load(need);
    this.view.emit();
    this.repaint.emit();
  }

  /** Load every plotted trace's data (lazy datasets). */
  private loadPlotted(): Promise<void> {
    if (this.loading) return this.loading;
    const names = this._state.panes.flatMap((p) => p.traces.map((t) => t.name));
    if (this._state.xExpr) names.push(this._state.xExpr);
    if (this.missingVars(names).length === 0) return Promise.resolve();
    this.loading = this.ensureLoaded(names).finally(() => (this.loading = null));
    return this.loading;
  }

  // ------------------------------------------------------------ models

  paneModel(pane: PaneState, st: ViewState = this._state): PaneModel {
    return buildPaneModel(this.ds, this.cache, st, pane);
  }

  runs(paneId?: string): number[] {
    return selectedRuns(this.ds, this._state, paneId ? this._state.panes.find((p) => p.id === paneId) : undefined);
  }

  fullX(): Range {
    return fullX(this.ds, this.cache, this.runs(), this._state.xLog ?? this.ds.logX);
  }

  /** The horizontal axis is logarithmic (for the panes that follow the dataset axis). */
  xLog(): boolean {
    return this._state.xLog ?? this.ds.logX;
  }

  hasTraces(): boolean {
    return this._state.panes.some((p) => p.traces.length > 0);
  }

  isStepped(): boolean {
    return this.ds.runs.length > 1;
  }

  // ------------------------------------------------------------ traces & panes

  /**
   * Add traces by variable name or expression (`V(out)`, `out`, `V(a,b)`,
   * `V(n1)*I(R1)`, `db(V(out)/V(in))`). Names that can't be resolved are
   * skipped; returns their error messages (empty when all were added).
   * Lazy datasets load the data first and add the traces when it arrives.
   */
  addTraces(names: string[], paneIndex?: number): string[] {
    if (this.missingVars(names).length) {
      void this.ensureLoaded(names).then(() => this.addTraces(names, paneIndex));
      return [];
    }
    const valid: string[] = [];
    const errors: string[] = [];
    for (const n of names) {
      const r = resolveTraceChecked(this.ds, n);
      if ("index" in r) valid.push(n.trim());
      else errors.push(`${n.trim()}: ${r.error}`);
    }
    if (valid.length > 0) this.commit(paneIndex === undefined ? this.routeTraces(this._state, valid) : S.addTraces(this._state, valid, paneIndex));
    return errors;
  }

  /**
   * Add traces to the active pane, keeping logic and analog traces apart:
   * digital signals go to a logic pane (the active one if it is one or is
   * empty, else the first logic pane, else a new pane below), other traces
   * to a pane that isn't a logic pane (else a new one above).
   */
  private routeTraces(st: ViewState, names: string[]): ViewState {
    const ds = this.ds;
    if (!ds.runs.some((r) => r.digital?.length)) return S.addTraces(st, names);
    const dig = names.filter((n) => isDigitalName(ds, n));
    const ana = names.filter((n) => !dig.includes(n));
    const isLogic = (p: PaneState) => p.traces.length > 0 && p.traces.every((t) => isDigitalName(ds, t.name));
    const isAnalog = (p: PaneState) => p.traces.length > 0 && !isLogic(p);
    let out = st;
    const put = (list: string[], fits: (p: PaneState) => boolean, where: "above" | "below") => {
      if (!list.length) return;
      const act = S.activePane(out);
      let idx = out.panes.indexOf(act);
      if (act.traces.length > 0 && !fits(act)) {
        idx = out.panes.findIndex(fits);
        if (idx < 0) {
          out = S.addPane(out, where);
          idx = S.paneIndex(out);
        }
      }
      out = S.addTraces(out, list, idx);
    };
    put(ana, isAnalog, "above");
    put(dig, isLogic, "below");
    return out;
  }

  removeTrace(traceId: string): void {
    if (this.integration?.traceId === traceId) this.integration = null;
    this.commit(S.removeTrace(this._state, traceId));
  }

  /**
   * Change a trace's expression in place (Expression Editor): the id, colour
   * and cursors stay. Returns an error message, or null on success.
   */
  editTrace(traceId: string, name: string, patch: { color?: number; rgb?: string | null } = {}): string | null {
    const text = name.trim();
    if (!text) return "Enter an expression";
    if (this.missingVars([text]).length) {
      void this.ensureLoaded([text]).then(() => this.editTrace(traceId, text, patch));
      return null;
    }
    const r = resolveTraceChecked(this.ds, text);
    if ("error" in r) return r.error;
    // A plain variable keeps its canonical name.
    const canonical = !isDerived(this.ds, r.index) && text.toLowerCase() === this.ds.variables[r.index].name.toLowerCase() ? this.ds.variables[r.index].name : text;
    const p: Partial<S.TraceRef> = { name: canonical };
    if (patch.color !== undefined) p.color = patch.color;
    if (patch.rgb !== undefined) p.rgb = patch.rgb ?? undefined;
    let st = S.updateTrace(this._state, traceId, p);
    if (patch.rgb === null) st = S.updateTrace(st, traceId, { rgb: undefined });
    this.commit(st);
    return null;
  }

  /** Palette colour (index) or a custom colour for a trace. */
  setTraceColor(traceId: string, color: number | string): void {
    if (typeof color === "number") this.commit(S.updateTrace(this._state, traceId, { color, rgb: undefined }));
    else this.commit(S.updateTrace(this._state, traceId, { rgb: color }));
  }

  /** Move (or copy) a trace to another pane (`"new"` adds a pane below the trace's pane). */
  moveTrace(traceId: string, toPane: string | "new", copy = false, index?: number): void {
    let st = this._state;
    if (toPane === "new") {
      const hit = S.findTrace(st, traceId);
      if (!hit) return;
      st = S.addPane({ ...st, activePane: hit.pane.id }, "below");
      toPane = st.activePane;
    }
    this.commit(S.moveTrace(st, traceId, toPane, copy, index));
  }

  setActiveTrace(traceId: string): void {
    const hit = S.findTrace(this._state, traceId);
    if (!hit) return;
    // Selection is not an undo step.
    this.set({ ...this._state, activeTrace: traceId, activePane: hit.pane.id });
  }

  setActivePane(paneId: string): void {
    if (this._state.activePane === paneId) return;
    const pane = this._state.panes.find((p) => p.id === paneId);
    if (!pane) return;
    const keep = pane.traces.some((t) => t.id === this._state.activeTrace);
    this.set({ ...this._state, activePane: paneId, activeTrace: keep ? this._state.activeTrace : (pane.traces[0]?.id ?? this._state.activeTrace) });
  }

  addPane(where: "above" | "below"): void {
    this.commit(S.addPane(this._state, where));
  }

  movePane(dir: -1 | 1): void {
    this.commit(S.movePane(this._state, dir));
  }

  deletePane(): void {
    this.commit(S.deletePane(this._state));
  }

  setPaneWeights(weights: Record<string, number>, live: boolean): void {
    const next = { ...this._state, panes: this._state.panes.map((p) => (weights[p.id] ? { ...p, weight: weights[p.id] } : p)) };
    if (live) this.setLive(next);
    else this.commit(next);
  }

  /** Complex representation (and optionally the magnitude scale) of a pane. */
  setComplexMode(paneId: string, mode: ComplexMode, yScale?: YScale): void {
    this.commit(
      S.updatePane(this._state, paneId, (p) => ({
        ...p,
        complexMode: mode,
        yScale: yScale ?? (mode === "bode" ? (p.yScale === "lin" || p.yScale === "log" ? p.yScale : "db") : "lin"),
        x: mode === "nyquist" || p.complexMode === "nyquist" ? null : p.x,
        y: null,
        y2: null,
      })),
    );
  }

  /** Phase, group delay or nothing on the right axis of a complex pane. */
  setPhase(paneId: string, phase: PhaseMode, unwrap: boolean): void {
    this.commit(S.updatePane(this._state, paneId, (p) => ({ ...p, phase, unwrap, y2: p.phase === phase && p.unwrap === unwrap ? p.y2 : null })));
  }

  toggleGrid(): void {
    this.commit({ ...this._state, grid: !this._state.grid });
  }

  toggleMarkPoints(): void {
    this.commit({ ...this._state, markPoints: !this._state.markPoints });
  }

  toggleSyncX(): void {
    this.commit(S.setSyncX(this._state, !this._state.syncX));
  }

  toggleAnnotateSteps(): void {
    this.commit({ ...this._state, annotateSteps: !this._state.annotateSteps });
  }

  /** Auto-range y whenever x zooms or pans. */
  toggleAutorange(): void {
    const on = !this._state.autorange;
    let st: ViewState = { ...this._state, autorange: on };
    if (on) st = this.autorangeState(st);
    this.commit(st);
  }

  /**
   * Show only some `.step` runs: in every pane (the window's selection), or
   * only in `paneId`. `autorange` re-fits the y axes to the shown runs.
   */
  setSteps(steps: number[] | null, opts: { autorange?: boolean; paneId?: string } = {}): void {
    const all = steps && steps.length === this.ds.runs.length ? null : steps;
    let st: ViewState = opts.paneId
      ? S.updatePane(this._state, opts.paneId, (p) => ({ ...p, steps: all }))
      : { ...this._state, steps: all, panes: this._state.panes.map((p) => (p.steps ? { ...p, steps: null } : p)) };
    st = {
      ...st,
      cursors: st.cursors.map((c) => {
        if (!c) return c;
        const pane = st.panes.find((p) => p.id === c.paneId);
        const runs = selectedRuns(this.ds, st, pane);
        return runs.includes(c.run) ? c : { ...c, run: runs[0] };
      }) as ViewState["cursors"],
    };
    if (opts.autorange) st = { ...st, panes: st.panes.map((p) => (!opts.paneId || p.id === opts.paneId ? { ...p, y: null, y2: null } : p)) };
    this.commit(st);
  }

  // ------------------------------------------------------------ axes

  /** Horizontal axis dialog: range, tick, log scale and the quantity plotted. */
  setXAxis(o: { range?: Range | null; tick?: number | null; log?: boolean | null; expr?: string | null; paneId?: string }): string | null {
    let st = this._state;
    if (o.expr !== undefined) {
      const e = o.expr?.trim() || null;
      const axisName = this.ds.variables[0]?.name.toLowerCase();
      const expr = e && e.toLowerCase() !== axisName ? e : null;
      if (expr) {
        if (this.missingVars([expr]).length) {
          void this.ensureLoaded([expr]).then(() => this.setXAxis(o));
          return null;
        }
        const r = resolveTraceChecked(this.ds, expr);
        if ("error" in r) return r.error;
      }
      if (expr !== st.xExpr) st = { ...st, xExpr: expr, x: null, panes: st.panes.map((p) => ({ ...p, x: null })), cursors: [null, null] };
    }
    if (o.log !== undefined) st = { ...st, xLog: o.log };
    if (o.range !== undefined) st = S.setX(st, o.paneId ?? st.activePane, o.range);
    if (o.tick !== undefined) st = { ...st, panes: st.panes.map((p) => ({ ...p, ticks: { ...p.ticks, x: o.tick ?? null } })) };
    this.commit(st, { zoom: o.range !== undefined });
    return null;
  }

  /** Vertical axis dialog for one pane: range, tick and scale. */
  setYAxis(paneId: string, axis: 0 | 1, o: { range?: Range | null; tick?: number | null; scale?: YScale }): void {
    this.commit(
      S.updatePane(this._state, paneId, (p) => {
        const q = { ...p, ticks: { ...p.ticks } };
        if (axis === 0) {
          if (o.scale && o.scale !== p.yScale) q.y = null;
          if (o.scale) q.yScale = o.scale;
          if (o.range !== undefined) q.y = o.range;
          if (o.tick !== undefined) q.ticks.y = o.tick;
        } else {
          if (o.scale && o.scale !== p.y2Scale) q.y2 = null;
          if (o.scale === "lin" || o.scale === "log") q.y2Scale = o.scale;
          if (o.range !== undefined) q.y2 = o.range;
          if (o.tick !== undefined) q.ticks.y2 = o.tick;
        }
        return q;
      }),
      { zoom: o.range !== undefined },
    );
  }

  /** Toggle the horizontal axis between linear and logarithmic. */
  toggleLogX(): void {
    this.setXAxis({ log: !this.xLog(), range: null });
  }

  /** Eye diagram (null turns it off). */
  setEye(eye: EyeState | null): void {
    this.commit({ ...this._state, eye, x: null, panes: this._state.panes.map((p) => ({ ...p, x: null })), cursors: [null, null] });
  }

  // ------------------------------------------------------------ zoom

  zoomFit(): void {
    this.commit(S.resetZoom(this._state), { zoom: true });
  }

  /** Box zoom in one pane: x (shared when synced) and the left y axis. */
  zoomBox(paneId: string, x: Range, y: Range | null, y2: Range | null): void {
    let st = S.setX(this._state, paneId, x);
    st = S.updatePane(st, paneId, (p) => ({ ...p, y: y ?? p.y, y2: y2 ?? p.y2 }));
    this.commit(st, { zoom: true });
  }

  /** Zoom Back: previous zoom, or zoom out 2× when there is none. */
  zoomBack(): void {
    const snap = this.zoomStack.pop();
    if (snap) {
      const st: ViewState = {
        ...this._state,
        x: snap.x,
        panes: this._state.panes.map((p) => {
          const z = snap.panes.find((q) => q.id === p.id);
          return z ? { ...p, x: z.x, y: z.y, y2: z.y2 } : p;
        }),
      };
      this.commit(st);
      return;
    }
    const s = this._state;
    const full = this.fullX();
    const log = this.xLog();
    const out = (r: Range | null): Range | null => {
      if (!r) return null;
      const c = log ? Math.sqrt(r.min * r.max) : (r.min + r.max) / 2;
      const z = zoomRange(r, 2, c, log);
      // Back to "fit" once we cover the whole data.
      return z.min <= full.min && z.max >= full.max ? null : z;
    };
    const next: ViewState = { ...s, x: out(s.x), panes: s.panes.map((p) => ({ ...p, x: out(p.x) })) };
    this.commit(next);
  }

  /** Fit every pane's y axes to the data visible in x. */
  private autorangeState(s: ViewState): ViewState {
    const panes = s.panes.map((p) => {
      const m = buildPaneModel(this.ds, this.cache, s, p);
      const xr = m.xKind === "axis" ? S.paneX(s, p) : null;
      return {
        ...p,
        y: xr ? fitAxis(this.cache, m.lines, 0, m.runs, xr, !!m.axes[0]?.log) : null,
        y2: xr ? fitAxis(this.cache, m.lines, 1, m.runs, xr, !!m.axes[1]?.log) : null,
      };
    });
    return { ...s, panes };
  }

  /** Autorange the y axes of every pane to the data currently visible in x. */
  autorangeY(): void {
    this.commit(this.autorangeState(this._state), { zoom: true });
  }

  /** Current x range of a pane (data units). */
  paneXRange(paneId: string): Range {
    const pane = this._state.panes.find((p) => p.id === paneId) ?? S.activePane(this._state);
    return this.paneModel(pane).x;
  }

  /** Wheel zoom of x about `anchor` (data units). */
  zoomX(paneId: string, factor: number, anchor: number): void {
    const pane = this._state.panes.find((p) => p.id === paneId);
    if (!pane) return;
    const m = this.paneModel(pane);
    const cur = m.x;
    const log = m.xLog;
    const next = zoomRange(cur, factor, anchor, log);
    if (!(next.max > next.min) || (log && !(next.min > 0))) return;
    if (!log && (next.max - next.min) / Math.max(Math.abs(next.max), Math.abs(next.min), 1e-300) < 1e-12) return;
    this.commit(S.setX(this._state, paneId, next), { coalesce: `zx${paneId}`, zoom: true });
  }

  /** Wheel zoom of a y axis about `anchor`. */
  zoomY(paneId: string, axis: 0 | 1, factor: number, anchor: number): void {
    const pane = this._state.panes.find((p) => p.id === paneId);
    if (!pane) return;
    const m = this.paneModel(pane);
    const ax = m.axes[axis];
    if (!ax) return;
    const next = zoomRange(ax.range, factor, anchor, ax.log);
    if (!(next.max > next.min) || (ax.log && !(next.min > 0))) return;
    this.commit(
      S.updatePane(this._state, paneId, (p) => (axis === 0 ? { ...p, y: next } : { ...p, y2: next })),
      { coalesce: `zy${paneId}${axis}`, zoom: true },
    );
  }

  /** Pan x by `deltaT` transformed units (live, for drags). */
  panXFrom(base: ViewState, paneId: string, deltaT: number): ViewState {
    const pane = base.panes.find((p) => p.id === paneId);
    if (!pane) return base;
    const m = buildPaneModel(this.ds, this.cache, base, pane);
    return S.setX(base, paneId, panRange(m.x, deltaT, m.xLog));
  }

  panYFrom(base: ViewState, paneId: string, axis: 0 | 1, delta: number): ViewState {
    const pane = base.panes.find((p) => p.id === paneId);
    if (!pane) return base;
    const m = buildPaneModel(this.ds, this.cache, base, pane);
    const ax = m.axes[axis];
    if (!ax) return base;
    const r = panRange(ax.range, delta, ax.log);
    return S.updatePane(base, paneId, (p) => (axis === 0 ? { ...p, y: r } : { ...p, y2: r }));
  }

  /** Pan the active pane by a fraction of its width/height (arrow keys without cursors). */
  panBy(fx: number, fy: number): void {
    const s = this._state;
    const pane = S.activePane(s);
    const m = this.paneModel(pane);
    const t0 = m.xLog ? Math.log10(m.x.min) : m.x.min;
    const t1 = m.xLog ? Math.log10(m.x.max) : m.x.max;
    let st = fx ? this.panXFrom(s, pane.id, (t1 - t0) * fx) : s;
    if (fy && m.axes[0]) {
      const a = m.axes[0];
      const span = a.log ? Math.log10(a.range.max) - Math.log10(a.range.min) : a.range.max - a.range.min;
      st = this.panYFrom(st, pane.id, 0, span * fy);
    }
    this.commit(st, { coalesce: "panKeys", zoom: true });
  }

  /** Center the horizontal view on the active cursor (or keep it), keeping the width. */
  recenter(at?: number): void {
    const s = this._state;
    const pane = S.activePane(s);
    const m = this.paneModel(pane);
    const c = s.cursors[this.activeCursor] ?? s.cursors[0] ?? s.cursors[1];
    let x = at;
    if (x === undefined && c && m.xKind === "axis") x = c.x;
    if (x === undefined) return;
    const half = m.xLog ? Math.sqrt(m.x.max / m.x.min) : (m.x.max - m.x.min) / 2;
    const r = m.xLog ? { min: x / half, max: x * half } : { min: x - half, max: x + half };
    this.commit(S.setX(s, pane.id, r), { zoom: true });
  }

  /** Manual limits for the active pane. */
  setLimits(paneId: string, x: Range | null, y: Range | null, y2: Range | null): void {
    let st = S.setX(this._state, paneId, x);
    st = S.updatePane(st, paneId, (p) => ({ ...p, y, y2 }));
    this.commit(st, { zoom: true });
  }

  // ------------------------------------------------------------ cursors

  /** Line for a cursor: the lines of its trace. */
  cursorLine(c: CursorState, st: ViewState = this._state): { pane: PaneState; lines: PlotLine[]; model: PaneModel } | null {
    const hit = S.findTrace(st, c.traceId);
    if (!hit) return null;
    const m = buildPaneModel(this.ds, this.cache, st, hit.pane);
    const lines = m.lines.filter((l) => l.trace.id === c.traceId);
    return lines.length ? { pane: hit.pane, lines, model: m } : null;
  }

  private clampCursor(st: ViewState, c: CursorState): CursorState | null {
    if (!S.findTrace(st, c.traceId)) return null;
    const run = c.run < this.ds.runs.length ? c.run : 0;
    const x = this.cache.runAxis(run).x;
    if (x.length === 0) return null;
    return { ...c, run, x: Math.min(Math.max(c.x, x[0]), x[x.length - 1]) };
  }

  /** Axis value at a fraction of the visible range (for new cursors). */
  private axisAt(pane: PaneState, f: number, run: number): number {
    const m = this.paneModel(pane);
    if (m.xKind === "axis") {
      const xr = m.x;
      return m.xLog ? Math.pow(10, Math.log10(xr.min) + (Math.log10(xr.max) - Math.log10(xr.min)) * f) : xr.min + (xr.max - xr.min) * f;
    }
    // Parametric: a fraction of the run's own axis.
    const ax = this.cache.runAxis(run).x;
    return ax.length ? ax[Math.min(ax.length - 1, Math.floor(f * (ax.length - 1)))] : 0;
  }

  /**
   * Min and max of a trace over [x0, x1] on its true samples (the run its
   * cursor is on, else the first selected step; magnitude/dB for AC data
   * as plotted). `axis` is the y axis the trace is drawn on.
   */
  minMaxIn(traceId: string, x0: number, x1: number): { mm: MinMax; axis: 0 | 1; paneId: string; run: number } | null {
    const s = this._state;
    const hit = S.findTrace(s, traceId);
    if (!hit) return null;
    const runs = this.runs(hit.pane.id);
    const old = s.cursors.find((c) => c && c.traceId === traceId);
    const run = old && runs.includes(old.run) ? old.run : (runs[0] ?? 0);
    const cl = this.cursorLine({ paneId: hit.pane.id, traceId, run, x: x0 });
    if (!cl) return null;
    const line = cl.lines[0];
    const y = lineSeries(this.cache, line, run).y;
    const ax = this.cache.runAxis(run).x;
    if (y.length !== ax.length) return null;
    const mm = minMaxInRange(ax, y, x0, x1);
    return mm ? { mm, axis: line.axis, paneId: hit.pane.id, run } : null;
  }

  /**
   * Min/Max Cursors: cursor 1 on the trace's minimum and cursor 2 on its
   * maximum within [x0, x1] (created or moved, attached to the trace), so Δ
   * reads peak-to-peak. Null when the range has no samples.
   */
  minMaxCursors(traceId: string, x0: number, x1: number): MinMax | null {
    const r = this.minMaxIn(traceId, x0, x1);
    if (!r) return null;
    const mk = (x: number): CursorState => ({ paneId: r.paneId, traceId, run: r.run, x });
    this.activeCursor = 1;
    this.commit({ ...this._state, activeTrace: traceId, activePane: r.paneId, cursors: [mk(r.mm.min.x), mk(r.mm.max.x)] });
    return r.mm;
  }

  /** The trace Min/Max Cursors measures: the active trace, else the pane's first. */
  minMaxTrace(paneId: string): string | null {
    const s = this._state;
    const pane = s.panes.find((p) => p.id === paneId);
    if (!pane) return null;
    if (pane.traces.some((t) => t.id === s.activeTrace)) return s.activeTrace;
    return pane.traces[0]?.id ?? null;
  }

  /**
   * Place a cursor on the active trace: cursor 1 first, then cursor 2; when
   * both exist, re-attach both to the active trace.
   */
  placeCursor(): void {
    const s = this._state;
    const hit = S.findTrace(s, s.activeTrace) ?? (S.activePane(s).traces[0] ? { pane: S.activePane(s), trace: S.activePane(s).traces[0] } : null);
    if (!hit) return;
    const run = this.runs()[0] ?? 0;
    const mk = (f: number, old: CursorState | null): CursorState => {
      const x = old?.x ?? this.axisAt(hit.pane, f, run);
      return this.clampCursor(s, { paneId: hit.pane.id, traceId: hit.trace.id, run: old?.run ?? run, x }) ?? { paneId: hit.pane.id, traceId: hit.trace.id, run, x };
    };
    let cursors: ViewState["cursors"];
    if (!s.cursors[0]) {
      cursors = [mk(0.35, null), s.cursors[1]];
      this.activeCursor = 0;
    } else if (!s.cursors[1]) {
      cursors = [s.cursors[0], mk(0.65, null)];
      this.activeCursor = 1;
    } else cursors = [mk(0.35, s.cursors[0]), mk(0.65, s.cursors[1])];
    this.commit({ ...s, activeTrace: hit.trace.id, activePane: hit.pane.id, cursors });
  }

  /**
   * Attach cursors to a trace (LTspice: click a label = 1st cursor; the label
   * menu offers 2nd and both). `"none"` removes the trace's cursors.
   */
  attachCursor(traceId: string, which: 0 | 1 | "both" | "none"): void {
    const s = this._state;
    const hit = S.findTrace(s, traceId);
    if (!hit) return;
    const cursors = [...s.cursors] as ViewState["cursors"];
    if (which === "none") {
      this.commit({ ...s, cursors: cursors.map((c) => (c && c.traceId === traceId ? null : c)) as ViewState["cursors"] });
      return;
    }
    const run = this.runs()[0] ?? 0;
    const put = (i: 0 | 1, f: number) => {
      const old = cursors[i];
      const r = old && this.runs().includes(old.run) ? old.run : run;
      const x = old && old.paneId === hit.pane.id ? old.x : this.axisAt(hit.pane, f, r);
      cursors[i] = this.clampCursor(s, { paneId: hit.pane.id, traceId, run: r, x }) ?? { paneId: hit.pane.id, traceId, run: r, x };
    };
    if (which === "both") {
      put(0, 0.35);
      put(1, 0.65);
    } else {
      put(which, which === 0 ? 0.35 : 0.65);
      this.activeCursor = which;
    }
    this.commit({ ...s, cursors, activeTrace: traceId, activePane: hit.pane.id });
  }

  clearCursors(): void {
    this.commit({ ...this._state, cursors: [null, null] });
  }

  hasCursors(): boolean {
    return !!(this._state.cursors[0] || this._state.cursors[1]);
  }

  /** Move a cursor to axis position `x` (clamped to the data). */
  moveCursorState(base: ViewState, i: 0 | 1, x: number): ViewState {
    const c = base.cursors[i];
    if (!c) return base;
    const nc = this.clampCursor(base, { ...c, x });
    const cursors = [...base.cursors] as ViewState["cursors"];
    cursors[i] = nc;
    this.activeCursor = i;
    return { ...base, cursors };
  }

  /**
   * Cursor position for a mouse point on a parametric/Nyquist/eye pane: the
   * sample of the cursor's trace nearest to the mouse (snaps along the curve).
   * `toPx` maps data to CSS px.
   */
  snapCursor(c: CursorState, mx: number, my: number, toPx: (x: number, y: number, axis: 0 | 1) => [number, number]): number | null {
    const cl = this.cursorLine(c);
    if (!cl) return null;
    const line = cl.lines[0];
    const s = lineSeries(this.cache, line, c.run);
    const ax = this.cache.runAxis(c.run).x;
    if (line.xs.kind === "eye" || s.x.length !== ax.length) {
      // Eye diagrams: nearest folded x, then the matching axis time is ambiguous; use the plain axis.
      return null;
    }
    let best = -1;
    let bd = Infinity;
    const step = Math.max(1, Math.floor(s.x.length / 50000));
    for (let i = 0; i < s.x.length; i += step) {
      const [px, py] = toPx(s.x[i], s.y[i], line.axis);
      const d = (px - mx) ** 2 + (py - my) ** 2;
      if (d < bd) {
        bd = d;
        best = i;
      }
    }
    return best >= 0 ? ax[best] : null;
  }

  /** Step a cursor to the next/previous selected run. */
  cursorRun(i: 0 | 1, dir: -1 | 1): void {
    const c = this._state.cursors[i];
    if (!c) return;
    const runs = this.runs(c.paneId);
    const k = runs.indexOf(c.run);
    const run = runs[(k + dir + runs.length) % runs.length];
    const cursors = [...this._state.cursors] as ViewState["cursors"];
    cursors[i] = this.clampCursor(this._state, { ...c, run }) ?? { ...c, run };
    this.commit({ ...this._state, cursors }, { coalesce: "cursorKeys" });
  }

  /** Move the active cursor by `count` samples (keyboard: 1, Shift 10, Ctrl 100). */
  stepCursor(dir: -1 | 1, count = 1): void {
    const s = this._state;
    let i = this.activeCursor;
    if (!s.cursors[i]) i = s.cursors[0] ? 0 : 1;
    const c = s.cursors[i];
    if (!c) return;
    const logic = this.cursorLogic(c);
    if (logic) {
      // A logic trace: the next/previous edge (count edges at a time).
      let t: number | null = c.x;
      for (let n = 0; n < count && t !== null; n++) {
        const nt: number | null = nextEdge(logic, t, dir);
        if (nt === null) break;
        t = nt;
      }
      if (t === null || t === c.x) return;
      const cursors = [...s.cursors] as ViewState["cursors"];
      cursors[i] = { ...c, x: t };
      this.activeCursor = i;
      this.commit({ ...s, cursors }, { coalesce: "cursorKeys" });
      return;
    }
    const ax = this.cache.runAxis(c.run);
    const x = ax.x;
    if (x.length === 0) return;
    let k = nearestIndex(x, c.x);
    // Off a sample: the first step lands on the neighbouring sample in that direction.
    if (x[k] !== c.x && Math.sign(x[k] - c.x) === dir) k -= dir;
    k = Math.min(x.length - 1, Math.max(0, k + dir * count));
    const cursors = [...s.cursors] as ViewState["cursors"];
    cursors[i] = { ...c, x: x[k] };
    this.activeCursor = i;
    this.commit({ ...s, cursors }, { coalesce: "cursorKeys" });
  }

  /** Up/Down: next/previous run of a stepped dataset, else the next/previous trace in the pane. */
  cursorUpDown(dir: -1 | 1): void {
    const s = this._state;
    let i = this.activeCursor;
    if (!s.cursors[i]) i = s.cursors[0] ? 0 : 1;
    const c = s.cursors[i];
    if (!c) return;
    if (this.runs(c.paneId).length > 1) {
      this.cursorRun(i, dir);
      return;
    }
    const pane = s.panes.find((p) => p.id === c.paneId);
    if (!pane || pane.traces.length < 2) return;
    const k = pane.traces.findIndex((t) => t.id === c.traceId);
    const t = pane.traces[(k + dir + pane.traces.length) % pane.traces.length];
    const cursors = [...s.cursors] as ViewState["cursors"];
    cursors[i] = { ...c, traceId: t.id };
    this.commit({ ...s, cursors, activeTrace: t.id }, { coalesce: "cursorKeys" });
  }

  /** Arrow key: move the cursor (or pan when there are no cursors). */
  arrowKey(key: "left" | "right" | "up" | "down", mods: { shift?: boolean; ctrl?: boolean } = {}): void {
    const count = mods.ctrl ? 100 : mods.shift ? 10 : 1;
    if (!this.hasCursors()) {
      const f = 0.1 * (mods.ctrl ? 5 : mods.shift ? 0.25 : 1);
      if (key === "left") this.panBy(-f, 0);
      else if (key === "right") this.panBy(f, 0);
      else if (key === "up") this.panBy(0, -f);
      else this.panBy(0, f);
      return;
    }
    if (key === "left") this.stepCursor(-1, count);
    else if (key === "right") this.stepCursor(1, count);
    else this.cursorUpDown(key === "up" ? 1 : -1);
  }

  /** The change list of a cursor's trace when it is drawn as a logic trace. */
  cursorLogic(c: CursorState): WaveDigital | null {
    const cl = this.cursorLine(c);
    if (!cl?.model.logic) return null;
    return digitalFor(this.ds, c.run, cl.lines[0].trace.name);
  }

  /** Set how a digital bus trace writes its values. */
  setRadix(traceId: string, radix: Radix): void {
    this.commit(S.updateTrace(this._state, traceId, { radix }));
  }

  /**
   * Plot the bits of a digital bus trace (`D(q)` -> `D(q[3])` ... `D(q[0])`)
   * in its pane, below it.
   */
  expandBus(traceId: string): void {
    const hit = S.findTrace(this._state, traceId);
    if (!hit) return;
    const sig = digitalFor(this.ds, this.runs(hit.pane.id)[0] ?? 0, hit.trace.name);
    if (!sig || sig.width <= 1 || !sig.bits.length) return;
    const idx = this._state.panes.findIndex((p) => p.id === hit.pane.id);
    this.addTraces(sig.bits, idx);
  }

  /** Values under a cursor, for the readout. */
  cursorReading(i: 0 | 1): CursorReading | null {
    const c = this._state.cursors[i];
    if (!c) return null;
    const cl = this.cursorLine(c);
    if (!cl) return null;
    const m = cl.model;
    const logX = this.ds.logX;
    const at = (varIdx: number, q: PlotLine["quantity"]) => {
      const s = this.cache.get(c.run, varIdx, q);
      return interpAt(s.x, s.y, c.x, logX);
    };
    const labels: Record<PlotLine["quantity"], string> = { re: this.ds.complex ? "Re" : "y", im: "Im", db: "Mag", mag: "Mag", phase: "Phase", phaseU: "Phase", gd: "Group delay" };
    const values: CursorValue[] = cl.lines.map((l) => ({ label: labels[l.quantity], value: at(l.varIdx, l.quantity), unit: l.unit }));
    const line = cl.lines[0];
    let complex: CursorReading["complex"];
    if (this.ds.complex) {
      complex = { re: at(line.varIdx, "re"), im: at(line.varIdx, "im") };
      // Group delay is always useful in the complex readout.
      if (!cl.lines.some((l) => l.quantity === "gd")) values.push({ label: "Group delay", value: this.groupDelayAt(line.varIdx, c.run, c.x), unit: "s" });
    }
    const sig = digitalFor(this.ds, c.run, line.trace.name);
    if (sig && cl.model.logic) {
      // A logic trace reads its change list: the value in effect at the cursor.
      const w = valueAt(sig, c.x);
      values.length = 0;
      if (w) values.push({ label: "Logic", value: numericValue(sig, w), unit: "", text: formatWord(sig, w, line.trace.radix ?? "hex", true) });
    }
    let xValue: CursorValue | undefined;
    if (line.xs.kind === "var") xValue = { label: m.xKind === "nyquist" ? "Re" : "x", value: at(line.xs.varIdx, line.xs.q), unit: m.xUnit };
    const runs = this.runs(c.paneId);
    return {
      index: i,
      traceName: line.trace.name,
      color: line.trace.color,
      rgb: line.trace.rgb,
      x: c.x,
      xUnit: buildPaneModel(this.ds, this.cache, { ...this._state, xExpr: null, eye: null }, cl.pane).xUnit,
      xValue,
      values,
      runLabel: this.isStepped() ? runLabel(this.ds.runs[c.run]?.params ?? [], c.run) : null,
      run: c.run,
      runIndex: Math.max(0, runs.indexOf(c.run)),
      runCount: runs.length,
      complex,
      lineIndex: Math.max(0, [...new Set(m.lines.map((l) => l.trace.id))].indexOf(line.trace.id)),
    };
  }

  private groupDelayAt(varIdx: number, run: number, f: number): number {
    const r = this.ds.runs[run];
    const re = r.re[varIdx];
    const im = r.im?.[varIdx];
    if (!re) return NaN;
    const ph = new Float64Array(re.length);
    for (let k = 0; k < re.length; k++) ph[k] = phaseDeg(re[k], im ? im[k] : 0);
    const gd = groupDelay(r.re[0], unwrapDeg(ph));
    return interpAt(r.re[0], gd, f, this.ds.logX);
  }

  /** Mouse readout text for the status bar. */
  describePoint(m: PaneModel, x: number, y: number, y2: number | null): string {
    const parts = [`x = ${formatEngLabel(x, m.xUnit, 4)}`, `y = ${formatEngLabel(y, m.axes[0]?.unit ?? "", 4)}`];
    if (y2 !== null && m.axes[1]) parts.push(`y₂ = ${formatEngLabel(y2, m.axes[1].unit, 4)}`);
    return parts.join("  ·  ");
  }

  // ------------------------------------------------------------ integrate (Ctrl+click a label)

  /** Integrate a trace over the visible x range and show the card. */
  integrate(traceId: string): IntegrateResult | null {
    const hit = S.findTrace(this._state, traceId);
    if (!hit) return null;
    const m = this.paneModel(hit.pane);
    let from = m.x.min;
    let to = m.x.max;
    if (m.xKind !== "axis") {
      const f = this.fullX();
      from = f.min;
      to = f.max;
    }
    const r = integrateTrace(this.ds, hit.trace.name, from, to, m.runs);
    if (!r) return null;
    this.integration = { traceId, result: r };
    this.view.emit();
    return r;
  }

  closeIntegration(): void {
    this.integration = null;
    this.view.emit();
  }

  /** Ask the app to highlight a trace's net or device in the schematic. */
  requestCrossProbe(traceId: string): void {
    const hit = S.findTrace(this._state, traceId);
    if (!hit) return;
    this.probeRequest = hit.trace.name;
    if (this.probeHandlers === 0) {
      notify(`Open the schematic that produced this plot to highlight ${hit.trace.name}`, "info");
      return;
    }
    this.crossProbe.emit();
  }

  private probeHandlers = 0;

  /**
   * Subscribe to reverse cross-probe requests (the app's simulate wiring):
   * `fn` receives the trace expression, e.g. `V(out)` or `I(R1)`.
   */
  onCrossProbe(fn: (expr: string) => void): () => void {
    this.probeHandlers++;
    const off = this.crossProbe.subscribe(() => {
      if (this.probeRequest) fn(this.probeRequest);
    });
    return () => {
      this.probeHandlers--;
      off();
    };
  }

  // ------------------------------------------------------------ annotations

  addAnnotation(paneId: string, a: Omit<Annotation, "id">): string {
    const next = S.addAnnotation(this._state, paneId, a);
    const pane = next.panes.find((p) => p.id === paneId)!;
    const id = pane.annotations[pane.annotations.length - 1].id;
    this.commit(next);
    this.selected = { paneId, id };
    return id;
  }

  updateAnnotation(paneId: string, id: string, patch: Partial<Annotation>, live = false): void {
    const next = S.updateAnnotation(this._state, paneId, id, patch);
    if (live) this.setLive(next);
    else this.commit(next);
  }

  deleteAnnotation(paneId: string, id: string): void {
    if (this.selected?.id === id) this.selected = null;
    this.commit(S.removeAnnotation(this._state, paneId, id));
  }

  selectAnnotation(sel: { paneId: string; id: string } | null): void {
    this.selected = sel;
    this.view.emit();
    this.repaint.emit();
  }

  /** Label Cursor Position: a text annotation with the cursor's coordinates. */
  labelCursor(i?: 0 | 1): void {
    const idx = i ?? (this._state.cursors[this.activeCursor] ? this.activeCursor : this._state.cursors[0] ? 0 : 1);
    const c = this._state.cursors[idx];
    const r = this.cursorReading(idx);
    if (!c || !r) return;
    const cl = this.cursorLine(c);
    if (!cl) return;
    const y0 = r.values.find((_, k) => cl.lines[k]?.axis === 0)?.value ?? r.values[0]?.value ?? 0;
    const xd = r.xValue?.value ?? c.x;
    const v0 = r.values[0];
    const text = `${formatEngLabel(xd, r.xValue?.unit ?? r.xUnit, 4)}, ${formatEngLabel(v0.value, v0.unit, 4)}`;
    this.addAnnotation(cl.pane.id, { kind: "text", x1: xd, y1: y0, x2: xd, y2: y0, text });
  }

  /**
   * Phase and gain margin markers for the active AC trace: the 0 dB
   * crossover (phase margin = 180° + phase there) and the −180° crossover
   * (gain margin = −magnitude there).
   */
  marginMarkers(): string | null {
    const s = this._state;
    const hit = S.findTrace(s, s.activeTrace) ?? (S.activePane(s).traces[0] ? { pane: S.activePane(s), trace: S.activePane(s).traces[0] } : null);
    if (!hit || !this.ds.complex) return "Gain and phase margins need an AC trace";
    const idx = resolveTrace(this.ds, hit.trace.name);
    if (idx === null) return "Trace not found";
    const run = this.runs()[0] ?? 0;
    const r = this.ds.runs[run];
    const f = r.re[0];
    const re = r.re[idx];
    const im = r.im?.[idx];
    const mag = Float64Array.from(re, (v, k) => dB(v, im ? im[k] : 0));
    const ph = unwrapDeg(Float64Array.from(re, (v, k) => phaseDeg(v, im ? im[k] : 0)));
    const cross = (y: Float64Array, level: number): number | null => {
      for (let k = 1; k < y.length; k++)
        if ((y[k - 1] - level) * (y[k] - level) <= 0 && y[k - 1] !== y[k]) {
          const t = (level - y[k - 1]) / (y[k] - y[k - 1]);
          return k - 1 + t;
        }
      return null;
    };
    const lerpAt = (y: Float64Array, fi: number) => {
      const k = Math.floor(fi);
      const t = fi - k;
      return k + 1 < y.length ? y[k] + (y[k + 1] - y[k]) * t : y[k];
    };
    const logF = (fi: number) => {
      const k = Math.floor(fi);
      const t = fi - k;
      return k + 1 < f.length ? Math.exp(Math.log(f[k]) + (Math.log(f[k + 1]) - Math.log(f[k])) * t) : f[k];
    };
    const m = this.paneModel(hit.pane);
    const yOf = (db: number) => (m.axes[0]?.unit === "dB" ? db : Math.pow(10, db / 20));
    let st = s;
    const notes: string[] = [];
    const g0 = cross(mag, 0);
    if (g0 !== null) {
      const fc = logF(g0);
      // Distance of the phase from −180° (mod 360).
      const p = lerpAt(ph, g0);
      const pm = ((((p + 180) % 360) + 540) % 360) - 180;
      notes.push(`PM ${pm.toFixed(1)}°`);
      st = S.addAnnotation(st, hit.pane.id, { kind: "line", x1: fc, y1: yOf(0), x2: fc, y2: yOf(-20), style: "dash" });
      st = S.addAnnotation(st, hit.pane.id, { kind: "text", x1: fc, y1: yOf(3), x2: fc, y2: yOf(3), text: `Phase margin ${pm.toFixed(1)}° @ ${formatEngLabel(fc, "Hz", 3)}` });
    }
    // Phase crossover: phase = −180° (mod 360).
    let p180: number | null = null;
    for (const lvl of [-180, 180, -540, 540]) {
      const k = cross(ph, lvl);
      if (k !== null && (p180 === null || k < p180)) p180 = k;
    }
    if (p180 !== null) {
      const fp = logF(p180);
      const gm = -lerpAt(mag, p180);
      notes.push(`GM ${gm.toFixed(1)} dB`);
      st = S.addAnnotation(st, hit.pane.id, { kind: "arrow", x1: fp, y1: yOf(0), x2: fp, y2: yOf(-gm), style: "solid" });
      st = S.addAnnotation(st, hit.pane.id, { kind: "text", x1: fp, y1: yOf(-gm / 2), x2: fp, y2: yOf(-gm / 2), text: `Gain margin ${gm.toFixed(1)} dB @ ${formatEngLabel(fp, "Hz", 3)}` });
    }
    if (!notes.length) return "No 0 dB or −180° crossover in the data";
    this.commit(st);
    return null;
  }

  dispose(): void {
    this.root = null;
  }
}

function zoomSnap(s: ViewState): ZoomSnap {
  return { x: s.x, panes: s.panes.map((p) => ({ id: p.id, x: p.x, y: p.y, y2: p.y2 })) };
}
