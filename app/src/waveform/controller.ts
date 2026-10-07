/**
 * WaveformController: one open waveform document (a `.raw` dataset plus the
 * user's view of it). Holds the immutable view state with undo/redo and a
 * separate zoom history, and implements every waveform command.
 */
import { basename, bridge, withExt } from "../bridge";
import { openPlotSettings, savePlotSettings } from "../bridge/engine";
import type { WaveDataset } from "../model/wave";
import { Emitter } from "../util/store";
import { DocController } from "../workspace/types";
import { formatEngLabel, panRange, zoomRange, type Range } from "./axes";
import { SeriesCache, defaultTraces, interpAt, resolveTrace, resolveTraceChecked, runLabel, type ComplexMode } from "./data";
import { buildPaneModel, fitAxis, fullX, selectedRuns, type PaneModel, type PlotLine } from "./plotmodel";
import { applyPlotSettings, plotSettingsFor, type PlotSettingsDoc } from "./plt";
import * as S from "./state";
import type { CursorState, PaneState, ViewState } from "./state";

export type WaveMode = "normal" | "zoomArea" | "delete";

/** Transient drawing overlay (box zoom rectangle), in CSS px of the pane canvas. */
export interface Overlay {
  paneId: string;
  box: { x0: number; y0: number; x1: number; y1: number };
}

export interface CursorValue {
  label: string;
  value: number;
  unit: string;
}

export interface CursorReading {
  index: 0 | 1;
  traceName: string;
  color: number;
  x: number;
  xUnit: string;
  values: CursorValue[];
  runLabel: string | null;
}

/** Zoom-relevant part of the state, for Zoom Back. */
interface ZoomSnap {
  x: Range | null;
  panes: { id: string; x: Range | null; y: Range | null; y2: Range | null }[];
}

const HINT = "Drag: zoom box · Wheel: zoom X (Shift/axis: Y) · Right-drag: pan · Double-click: fit";
const COALESCE_MS = 600;

export class WaveformController extends DocController {
  readonly kind = "waveform" as const;
  readonly context = "waveform" as const;
  /** Fires on view-state or mode changes (re-render React + repaint). */
  readonly view = new Emitter();
  /** Fires for overlay-only changes (repaint canvases). */
  readonly repaint = new Emitter();
  /** Fires to abort an in-progress mouse interaction (Escape). */
  readonly abort = new Emitter();
  /** Duration of the last pane draw (ms), for diagnostics. */
  lastFrameMs = 0;

  ds: WaveDataset;
  cache: SeriesCache;
  mode: WaveMode = "normal";
  overlay: Overlay | null = null;
  /** Element to focus (set by WaveformView). */
  root: HTMLElement | null = null;

  private _state: ViewState = S.initialState();
  private undoStack: ViewState[] = [];
  private redoStack: ViewState[] = [];
  private zoomStack: ZoomSnap[] = [];
  private coalesce: { key: string; t: number } | null = null;
  private hover = "";

  constructor(ds: WaveDataset, path: string | null) {
    super(path);
    this.ds = ds;
    this.cache = new SeriesCache(ds);
    if (!this.isOp()) this.autoPlot();
    this.undoStack = [];
  }

  static async open(path: string): Promise<WaveformController> {
    const ds = await bridge.openWaveform(path);
    const doc = new WaveformController(ds, path);
    await doc.applyDefaultPlotSettings();
    return doc;
  }

  // ------------------------------------------------------------ plot settings (.plt)

  /** Last plot-settings file loaded or saved. */
  pltPath: string | null = null;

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
    const r = applyPlotSettings(this._state, doc, this.ds);
    if (!r) return false;
    this.pltPath = path;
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
    await savePlotSettings(path, plotSettingsFor(this._state, this.ds, this.cache, existing));
    this.pltPath = path;
  }

  static fromDataset(ds: WaveDataset, path: string | null): WaveformController {
    return new WaveformController(ds, path ?? ds.path ?? null);
  }

  // ------------------------------------------------------------ doc basics

  title(): string {
    if (this.path) return basename(this.path);
    return this.ds.title || "Waveform";
  }

  statusText(): string {
    if (this.mode === "zoomArea") return "Zoom area: drag a rectangle (Esc to cancel)";
    if (this.mode === "delete") return "Delete: click a trace or its label (Esc to finish)";
    return this.hover || HINT;
  }

  /** Set the status-bar text (mouse readout); empty restores the hint. */
  setHover(text: string): void {
    if (text === this.hover) return;
    this.hover = text;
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
    if (S.sameState(before, this._state)) return;
    this.undoStack.push(before);
    if (zoom) this.zoomStack.push(zoomSnap(before));
    this.redoStack = [];
    this.coalesce = null;
  }

  private set(next: ViewState): void {
    this._state = next;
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

  /** Escape: cancel modes and any drag in progress. */
  escape(): void {
    this.abort.emit();
    this.overlay = null;
    this.setMode("normal");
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
    this.ds = ds;
    this.cache = new SeriesCache(ds);
    let st = S.pruneTraces(this._state, (n) => resolveTrace(ds, n) !== null);
    // After live data, keep a zoom the user set while it marched.
    if (!wasLive) st = S.resetZoom(st);
    st = { ...st, steps: st.steps && st.steps.every((i) => i < ds.runs.length) ? st.steps : null };
    st = { ...st, cursors: st.cursors.map((c) => (c ? this.clampCursor(st, c) : null)) as ViewState["cursors"] };
    this._state = st;
    this.zoomStack = [];
    this.undoStack = [];
    this.redoStack = [];
    if (!this.isOp() && st.panes.every((p) => p.traces.length === 0)) this.autoPlot(false);
    this.view.emit();
    this.changed.emit();
  }

  /** True while the data is a running simulation's partial results. */
  live = false;

  /**
   * Partial data from a running simulation (marching waveforms). Unlike
   * `setDataset`, the view (traces, zoom, cursors) and undo history stay;
   * the caller throttles how often this runs.
   */
  setLiveData(ds: WaveDataset): void {
    this.live = true;
    this.ds = ds;
    this.cache = new SeriesCache(ds);
    if (!this.isOp() && this._state.panes.every((p) => p.traces.length === 0)) this.autoPlot(false);
    this.view.emit();
    this.changed.emit();
  }

  /** Plot something sensible when nothing is plotted. */
  autoPlot(undoable = true): void {
    const names = defaultTraces(this.ds);
    if (names.length === 0) return;
    const next = S.addTraces(this._state, names);
    if (undoable) this.commit(next);
    else this._state = next;
  }

  // ------------------------------------------------------------ models

  paneModel(pane: PaneState): PaneModel {
    return buildPaneModel(this.ds, this.cache, this._state, pane);
  }

  runs(): number[] {
    return selectedRuns(this.ds, this._state);
  }

  fullX(): Range {
    return fullX(this.ds, this.cache, this.runs());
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
   */
  addTraces(names: string[], paneIndex?: number): string[] {
    const valid: string[] = [];
    const errors: string[] = [];
    for (const n of names) {
      const r = resolveTraceChecked(this.ds, n);
      if ("index" in r) valid.push(n.trim());
      else errors.push(`${n.trim()}: ${r.error}`);
    }
    if (valid.length > 0) this.commit(S.addTraces(this._state, valid, paneIndex));
    return errors;
  }

  removeTrace(traceId: string): void {
    this.commit(S.removeTrace(this._state, traceId));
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

  setComplexMode(paneId: string, mode: ComplexMode): void {
    this.commit(S.updatePane(this._state, paneId, (p) => ({ ...p, complexMode: mode, y: null, y2: null })));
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

  setSteps(steps: number[] | null): void {
    const all = steps && steps.length === this.ds.runs.length ? null : steps;
    let st: ViewState = { ...this._state, steps: all };
    const runs = selectedRuns(this.ds, st);
    st = { ...st, cursors: st.cursors.map((c) => (c && !runs.includes(c.run) ? { ...c, run: runs[0] } : c)) as ViewState["cursors"] };
    this.commit(st);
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
    const out = (r: Range | null): Range | null => {
      if (!r) return null;
      const c = this.ds.logX ? Math.sqrt(r.min * r.max) : (r.min + r.max) / 2;
      const z = zoomRange(r, 2, c, this.ds.logX);
      // Back to "fit" once we cover the whole data.
      return z.min <= full.min && z.max >= full.max ? null : z;
    };
    const next: ViewState = { ...s, x: out(s.x), panes: s.panes.map((p) => ({ ...p, x: out(p.x) })) };
    this.commit(next);
  }

  /** Autorange the y axes of every pane to the data currently visible in x. */
  autorangeY(): void {
    const s = this._state;
    const panes = s.panes.map((p) => {
      const m = this.paneModel(p);
      const xr = S.paneX(s, p);
      return {
        ...p,
        y: xr ? fitAxis(this.cache, m.lines, 0, m.runs, xr) : null,
        y2: xr ? fitAxis(this.cache, m.lines, 1, m.runs, xr) : null,
      };
    });
    this.commit({ ...s, panes }, { zoom: true });
  }

  /** Wheel zoom of x about `anchor` (data units). */
  zoomX(paneId: string, factor: number, anchor: number): void {
    const pane = this._state.panes.find((p) => p.id === paneId);
    if (!pane) return;
    const cur = S.paneX(this._state, pane) ?? this.fullX();
    const next = zoomRange(cur, factor, anchor, this.ds.logX);
    if (!(next.max > next.min) || (this.ds.logX && !(next.min > 0))) return;
    if (!this.ds.logX && (next.max - next.min) / Math.max(Math.abs(next.max), Math.abs(next.min), 1e-300) < 1e-12) return;
    this.commit(S.setX(this._state, paneId, next), { coalesce: `zx${paneId}`, zoom: true });
  }

  /** Wheel zoom of a y axis about `anchor`. */
  zoomY(paneId: string, axis: 0 | 1, factor: number, anchor: number): void {
    const pane = this._state.panes.find((p) => p.id === paneId);
    if (!pane) return;
    const m = this.paneModel(pane);
    const ax = m.axes[axis];
    if (!ax) return;
    const next = zoomRange(ax.range, factor, anchor, false);
    if (!(next.max > next.min)) return;
    this.commit(
      S.updatePane(this._state, paneId, (p) => (axis === 0 ? { ...p, y: next } : { ...p, y2: next })),
      { coalesce: `zy${paneId}${axis}`, zoom: true },
    );
  }

  /** Pan x by `deltaT` transformed units (live, for drags). */
  panXFrom(base: ViewState, paneId: string, deltaT: number): ViewState {
    const pane = base.panes.find((p) => p.id === paneId);
    if (!pane) return base;
    const cur = S.paneX(base, pane) ?? this.fullX();
    return S.setX(base, paneId, panRange(cur, deltaT, this.ds.logX));
  }

  panYFrom(base: ViewState, paneId: string, axis: 0 | 1, delta: number): ViewState {
    const pane = base.panes.find((p) => p.id === paneId);
    if (!pane) return base;
    const m = buildPaneModel(this.ds, this.cache, base, pane);
    const ax = m.axes[axis];
    if (!ax) return base;
    const r = panRange(ax.range, delta, false);
    return S.updatePane(base, paneId, (p) => (axis === 0 ? { ...p, y: r } : { ...p, y2: r }));
  }

  /** Manual limits for the active pane. */
  setLimits(paneId: string, x: Range | null, y: Range | null, y2: Range | null): void {
    let st = S.setX(this._state, paneId, x);
    st = S.updatePane(st, paneId, (p) => ({ ...p, y, y2 }));
    this.commit(st, { zoom: true });
  }

  // ------------------------------------------------------------ cursors

  /** Line for a cursor: the first (primary) line of its trace. */
  cursorLine(c: CursorState, st: ViewState = this._state): { pane: PaneState; lines: PlotLine[] } | null {
    const hit = S.findTrace(st, c.traceId);
    if (!hit) return null;
    const m = buildPaneModel(this.ds, this.cache, st, hit.pane);
    const lines = m.lines.filter((l) => l.trace.id === c.traceId);
    return lines.length ? { pane: hit.pane, lines } : null;
  }

  private clampCursor(st: ViewState, c: CursorState): CursorState | null {
    if (!S.findTrace(st, c.traceId)) return null;
    const run = c.run < this.ds.runs.length ? c.run : 0;
    const x = this.cache.runAxis(run).x;
    if (x.length === 0) return null;
    return { ...c, run, x: Math.min(Math.max(c.x, x[0]), x[x.length - 1]) };
  }

  /**
   * Place a cursor on the active trace: cursor 1 first, then cursor 2; when
   * both exist, re-attach both to the active trace.
   */
  placeCursor(): void {
    const s = this._state;
    const hit = S.findTrace(s, s.activeTrace) ?? (S.activePane(s).traces[0] ? { pane: S.activePane(s), trace: S.activePane(s).traces[0] } : null);
    if (!hit) return;
    const xr = S.paneX(s, hit.pane) ?? this.fullX();
    const at = (f: number) =>
      this.ds.logX ? Math.pow(10, Math.log10(xr.min) + (Math.log10(xr.max) - Math.log10(xr.min)) * f) : xr.min + (xr.max - xr.min) * f;
    const run = this.runs()[0] ?? 0;
    const mk = (f: number, old: CursorState | null): CursorState =>
      this.clampCursor(s, { paneId: hit.pane.id, traceId: hit.trace.id, run: old?.run ?? run, x: old?.x ?? at(f) }) ?? {
        paneId: hit.pane.id,
        traceId: hit.trace.id,
        run,
        x: at(f),
      };
    let cursors: ViewState["cursors"];
    if (!s.cursors[0]) cursors = [mk(0.35, null), s.cursors[1]];
    else if (!s.cursors[1]) cursors = [s.cursors[0], mk(0.65, null)];
    else cursors = [mk(0.35, s.cursors[0]), mk(0.65, s.cursors[1])];
    this.commit({ ...s, activeTrace: hit.trace.id, activePane: hit.pane.id, cursors });
  }

  clearCursors(): void {
    this.commit({ ...this._state, cursors: [null, null] });
  }

  hasCursors(): boolean {
    return !!(this._state.cursors[0] || this._state.cursors[1]);
  }

  /** Move a cursor to data x (clamped to the data). */
  moveCursorState(base: ViewState, i: 0 | 1, x: number): ViewState {
    const c = base.cursors[i];
    if (!c) return base;
    const nc = this.clampCursor(base, { ...c, x });
    const cursors = [...base.cursors] as ViewState["cursors"];
    cursors[i] = nc;
    return { ...base, cursors };
  }

  /** Step a cursor to the next/previous selected run. */
  cursorRun(i: 0 | 1, dir: -1 | 1): void {
    const c = this._state.cursors[i];
    if (!c) return;
    const runs = this.runs();
    const k = runs.indexOf(c.run);
    const run = runs[(k + dir + runs.length) % runs.length];
    const cursors = [...this._state.cursors] as ViewState["cursors"];
    cursors[i] = { ...c, run };
    this.commit({ ...this._state, cursors });
  }

  /** Values under a cursor, for the readout. */
  cursorReading(i: 0 | 1): CursorReading | null {
    const c = this._state.cursors[i];
    if (!c) return null;
    const cl = this.cursorLine(c);
    if (!cl) return null;
    const values: CursorValue[] = cl.lines.map((l) => {
      const s = this.cache.get(c.run, l.varIdx, l.quantity);
      const label = { re: this.ds.complex ? "Re" : "y", im: "Im", db: "Mag", mag: "Mag", phase: "Phase" }[l.quantity];
      return { label, value: interpAt(s.x, s.y, c.x, this.ds.logX), unit: l.unit };
    });
    return {
      index: i,
      traceName: cl.lines[0].trace.name,
      color: cl.lines[0].trace.color,
      x: c.x,
      xUnit: buildPaneModel(this.ds, this.cache, this._state, cl.pane).xUnit,
      values,
      runLabel: this.isStepped() ? runLabel(this.ds.runs[c.run]?.params ?? [], c.run) : null,
    };
  }

  /** Mouse readout text for the status bar. */
  describePoint(m: PaneModel, x: number, y: number, y2: number | null): string {
    const parts = [`x = ${formatEngLabel(x, m.xUnit, 4)}`, `y = ${formatEngLabel(y, m.axes[0]?.unit ?? "", 4)}`];
    if (y2 !== null && m.axes[1]) parts.push(`y₂ = ${formatEngLabel(y2, m.axes[1].unit, 4)}`);
    return parts.join("  ·  ");
  }

  dispose(): void {
    this.root = null;
  }
}

function zoomSnap(s: ViewState): ZoomSnap {
  return { x: s.x, panes: s.panes.map((p) => ({ id: p.id, x: p.x, y: p.y, y2: p.y2 })) };
}
