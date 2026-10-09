/**
 * Waveform view state (panes, traces, zoom, cursors, annotations) and pure
 * operations on it. States are immutable: every operation returns a new
 * object, which makes undo/redo a stack of snapshots. See state.test.ts.
 */
import type { Range } from "./axes";
import type { ComplexMode } from "./data";

export interface TraceRef {
  id: string;
  /** Variable name or expression. */
  name: string;
  /** Palette index (`--trace-N`). */
  color: number;
  /** Custom colour (`#rrggbb`) that overrides the palette. */
  rgb?: string;
  /** Digital bus traces: how values are written (default hexadecimal). */
  radix?: "hex" | "dec" | "sdec" | "bin";
}

/** Vertical scale: linear, logarithmic, or decibels (complex magnitude only). */
export type YScale = "lin" | "log" | "db";

/** What the right axis of a complex (AC) pane shows. */
export type PhaseMode = "phase" | "groupDelay" | "none";

export type AnnotationKind = "text" | "line" | "arrow" | "box" | "ellipse";
export type LineStyle = "solid" | "dash" | "dot" | "dashdot";

/** A user annotation in data coordinates (x: horizontal axis, y: the pane's left axis). */
export interface Annotation {
  id: string;
  kind: AnnotationKind;
  x1: number;
  y1: number;
  /** Second point (shapes); unused for text. */
  x2: number;
  y2: number;
  text?: string;
  /** CSS colour; empty = the plot's text colour. */
  color?: string;
  style?: LineStyle;
  /** Text size in px. */
  size?: number;
  /** Original `.plt` style string, kept so unchanged annotations round-trip byte for byte. */
  pltStyle?: string;
  pltA?: number;
  pltB?: number;
}

/** Explicit tick spacing per axis (null = automatic). */
export interface Ticks {
  x: number | null;
  y: number | null;
  y2: number | null;
}

export interface PaneState {
  id: string;
  traces: TraceRef[];
  /** Left y axis range; null = autoscale to all data. */
  y: Range | null;
  /** Right y axis range (phase, or second unit); null = autoscale. */
  y2: Range | null;
  /** Own x range when x axes are not synchronized. */
  x: Range | null;
  complexMode: ComplexMode;
  /** Relative height. */
  weight: number;
  /** Left axis scale (complex Bode panes: magnitude in dB, linear or log). */
  yScale: YScale;
  /** Right axis scale (real data with a second unit). */
  y2Scale: "lin" | "log";
  /** Complex panes: phase, group delay, or nothing on the right axis. */
  phase: PhaseMode;
  /** Unwrap the phase (no ±180° jumps). */
  unwrap: boolean;
  ticks: Ticks;
  annotations: Annotation[];
  /** `.step` runs shown in this pane only; absent/null = the window's selection. */
  steps?: number[] | null;
}

export interface CursorState {
  paneId: string;
  traceId: string;
  /** Index into the dataset's runs (for stepped data). */
  run: number;
  /** Position on the dataset's own axis (time, frequency...), also for parametric plots. */
  x: number;
}

/** Eye-diagram folding of the time axis. */
export interface EyeState {
  /** Unit interval (s). */
  period: number;
  /** Time shift before folding (s). */
  delay: number;
  /** Unit intervals shown side by side. */
  periods: number;
  /** Ignore data before this time (start-up). */
  start: number;
}

export interface ViewState {
  panes: PaneState[];
  activePane: string;
  activeTrace: string | null;
  syncX: boolean;
  /** Shared x range when synchronized; null = fit all data. */
  x: Range | null;
  grid: boolean;
  markPoints: boolean;
  /** Selected `.step` runs; null = all. */
  steps: number[] | null;
  cursors: [CursorState | null, CursorState | null];
  /** Logarithmic horizontal axis; null = the dataset's default (AC/noise sweeps). */
  xLog: boolean | null;
  /** Quantity plotted on the horizontal axis (parametric plot); null = the dataset axis. */
  xExpr: string | null;
  eye: EyeState | null;
  /** Re-fit y when x changes. */
  autorange: boolean;
  /** Show the `.step` legend. */
  annotateSteps: boolean;
}

let idSeq = 0;
export function newId(prefix: string): string {
  idSeq += 1;
  return `${prefix}${idSeq}`;
}

export function newPane(): PaneState {
  return {
    id: newId("p"),
    traces: [],
    y: null,
    y2: null,
    x: null,
    complexMode: "bode",
    weight: 1,
    yScale: "db",
    y2Scale: "lin",
    phase: "phase",
    unwrap: false,
    ticks: { x: null, y: null, y2: null },
    annotations: [],
  };
}

export function initialState(): ViewState {
  const p = newPane();
  return {
    panes: [p],
    activePane: p.id,
    activeTrace: null,
    syncX: true,
    x: null,
    grid: true,
    markPoints: false,
    steps: null,
    cursors: [null, null],
    xLog: null,
    xExpr: null,
    eye: null,
    autorange: false,
    annotateSteps: false,
  };
}

export function paneIndex(s: ViewState, id: string = s.activePane): number {
  return s.panes.findIndex((p) => p.id === id);
}

export function activePane(s: ViewState): PaneState {
  return s.panes[Math.max(0, paneIndex(s))];
}

export function findTrace(s: ViewState, traceId: string | null): { pane: PaneState; trace: TraceRef } | null {
  if (!traceId) return null;
  for (const pane of s.panes) {
    const trace = pane.traces.find((t) => t.id === traceId);
    if (trace) return { pane, trace };
  }
  return null;
}

/** Effective x range of a pane (null = full data). Nyquist panes have their own x (real part). */
export function paneX(s: ViewState, pane: PaneState): Range | null {
  if (pane.complexMode === "nyquist") return pane.x;
  return s.syncX ? s.x : (pane.x ?? s.x);
}

/** Replace one pane by id. */
export function updatePane(s: ViewState, id: string, fn: (p: PaneState) => PaneState): ViewState {
  return { ...s, panes: s.panes.map((p) => (p.id === id ? fn(p) : p)) };
}

export function addPane(s: ViewState, where: "above" | "below"): ViewState {
  const i = Math.max(0, paneIndex(s));
  const p = newPane();
  if (!s.syncX) p.x = activePane(s).x;
  const panes = [...s.panes];
  panes.splice(where === "above" ? i : i + 1, 0, p);
  return { ...s, panes, activePane: p.id };
}

export function movePane(s: ViewState, dir: -1 | 1): ViewState {
  const i = paneIndex(s);
  const j = i + dir;
  if (i < 0 || j < 0 || j >= s.panes.length) return s;
  const panes = [...s.panes];
  [panes[i], panes[j]] = [panes[j], panes[i]];
  return { ...s, panes };
}

export function deletePane(s: ViewState, id: string = s.activePane): ViewState {
  const i = paneIndex(s, id);
  if (i < 0) return s;
  if (s.panes.length === 1) {
    // Last pane: clear it instead of leaving an empty view.
    const p = { ...s.panes[0], traces: [], y: null, y2: null, annotations: [] };
    return { ...s, panes: [p], activeTrace: null, cursors: [null, null] };
  }
  const panes = s.panes.filter((p) => p.id !== id);
  const next = panes[Math.min(i, panes.length - 1)];
  const cursors = s.cursors.map((c) => (c && c.paneId === id ? null : c)) as ViewState["cursors"];
  const activeTrace = findTrace({ ...s, panes }, s.activeTrace) ? s.activeTrace : (next.traces[0]?.id ?? null);
  return { ...s, panes, activePane: next.id, cursors, activeTrace };
}

/** Lowest palette index not used by any trace. */
export function nextColor(s: ViewState): number {
  const all = s.panes.flatMap((p) => p.traces.map((t) => t.color));
  const used = new Set(all);
  for (let i = 0; i < 10; i++) if (!used.has(i)) return i;
  return all.length % 10;
}

/**
 * Add traces to a pane (default: the active one). Names already in that pane
 * are skipped. The last added trace becomes the active trace.
 */
export function addTraces(s: ViewState, names: string[], paneIdx?: number): ViewState {
  let st = s;
  if (paneIdx !== undefined) {
    while (st.panes.length <= paneIdx) st = addPane({ ...st, activePane: st.panes[st.panes.length - 1].id }, "below");
    st = { ...st, activePane: st.panes[paneIdx].id };
  }
  const pane = activePane(st);
  const have = new Set(pane.traces.map((t) => t.name.toLowerCase()));
  const traces = [...pane.traces];
  let last: string | null = null;
  for (const name of names) {
    if (have.has(name.toLowerCase())) continue;
    have.add(name.toLowerCase());
    const t: TraceRef = { id: newId("t"), name, color: nextColor({ ...st, panes: st.panes.map((p) => (p.id === pane.id ? { ...p, traces } : p)) }) };
    traces.push(t);
    last = t.id;
  }
  if (!last) return st;
  return { ...updatePane(st, pane.id, (p) => ({ ...p, traces })), activeTrace: last, activePane: pane.id };
}

export function removeTrace(s: ViewState, traceId: string): ViewState {
  const hit = findTrace(s, traceId);
  if (!hit) return s;
  const st = updatePane(s, hit.pane.id, (p) => ({ ...p, traces: p.traces.filter((t) => t.id !== traceId) }));
  const cursors = s.cursors.map((c) => (c && c.traceId === traceId ? null : c)) as ViewState["cursors"];
  let activeTrace = s.activeTrace;
  if (activeTrace === traceId) {
    const pane = st.panes.find((p) => p.id === hit.pane.id)!;
    activeTrace = pane.traces[pane.traces.length - 1]?.id ?? null;
  }
  return { ...st, cursors, activeTrace };
}

/** Change a trace in place (expression, colour), keeping its id. */
export function updateTrace(s: ViewState, traceId: string, patch: Partial<Omit<TraceRef, "id">>): ViewState {
  const hit = findTrace(s, traceId);
  if (!hit) return s;
  return updatePane(s, hit.pane.id, (p) => ({ ...p, traces: p.traces.map((t) => (t.id === traceId ? { ...t, ...patch } : t)) }));
}

/**
 * Move a trace to another pane (LTspice: drag its label), or copy it there.
 * Moving to the same pane, or onto a pane that already has a trace with the
 * same expression, changes nothing (a copy is then dropped). Cursors follow a
 * moved trace.
 */
export function moveTrace(s: ViewState, traceId: string, toPane: string, copy = false, index?: number): ViewState {
  const hit = findTrace(s, traceId);
  const dest = s.panes.find((p) => p.id === toPane);
  if (!hit || !dest) return s;
  if (hit.pane.id === toPane) {
    if (copy || index === undefined) return s;
    // Reorder within the pane.
    const rest = dest.traces.filter((t) => t.id !== traceId);
    const at = Math.max(0, Math.min(index, rest.length));
    rest.splice(at, 0, hit.trace);
    return updatePane(s, toPane, (p) => ({ ...p, traces: rest }));
  }
  if (dest.traces.some((t) => t.name.toLowerCase() === hit.trace.name.toLowerCase())) return s;
  const moved: TraceRef = copy ? { ...hit.trace, id: newId("t"), color: nextColor(s) } : hit.trace;
  let st = s;
  if (!copy) st = updatePane(st, hit.pane.id, (p) => ({ ...p, traces: p.traces.filter((t) => t.id !== traceId) }));
  st = updatePane(st, toPane, (p) => {
    const traces = [...p.traces];
    traces.splice(index === undefined ? traces.length : Math.max(0, Math.min(index, traces.length)), 0, moved);
    return { ...p, traces };
  });
  const cursors = copy ? s.cursors : (s.cursors.map((c) => (c && c.traceId === traceId ? { ...c, paneId: toPane } : c)) as ViewState["cursors"]);
  return { ...st, cursors, activeTrace: moved.id, activePane: toPane };
}

/**
 * Keep only traces whose names `exists`; drop cursors on removed traces.
 * Used when a re-run replaces the dataset.
 */
export function pruneTraces(s: ViewState, exists: (name: string) => boolean): ViewState {
  const panes = s.panes.map((p) => ({ ...p, traces: p.traces.filter((t) => exists(t.name)) }));
  const st = { ...s, panes };
  const cursors = s.cursors.map((c) => (c && findTrace(st, c.traceId) ? c : null)) as ViewState["cursors"];
  const activeTrace = findTrace(st, s.activeTrace) ? s.activeTrace : (activePane(st).traces[0]?.id ?? null);
  return { ...st, cursors, activeTrace };
}

/** Reset all zoom (x and y of every pane) to autoscale. */
export function resetZoom(s: ViewState): ViewState {
  return { ...s, x: null, panes: s.panes.map((p) => ({ ...p, x: null, y: null, y2: null })) };
}

export function setSyncX(s: ViewState, on: boolean): ViewState {
  if (on === s.syncX) return s;
  if (on) {
    const x = activePane(s).x ?? s.x;
    return { ...s, syncX: true, x, panes: s.panes.map((p) => ({ ...p, x: null })) };
  }
  return { ...s, syncX: false, panes: s.panes.map((p) => ({ ...p, x: s.x })) };
}

/** Set the x range of a pane (all panes when synchronized). */
export function setX(s: ViewState, paneId: string, x: Range | null): ViewState {
  const pane = s.panes.find((p) => p.id === paneId);
  if (pane?.complexMode === "nyquist") return updatePane(s, paneId, (p) => ({ ...p, x }));
  if (s.syncX) return { ...s, x };
  return updatePane(s, paneId, (p) => ({ ...p, x }));
}

export function addAnnotation(s: ViewState, paneId: string, a: Omit<Annotation, "id">): ViewState {
  return updatePane(s, paneId, (p) => ({ ...p, annotations: [...p.annotations, { ...a, id: newId("a") }] }));
}

export function updateAnnotation(s: ViewState, paneId: string, id: string, patch: Partial<Annotation>): ViewState {
  return updatePane(s, paneId, (p) => ({ ...p, annotations: p.annotations.map((a) => (a.id === id ? { ...a, ...patch } : a)) }));
}

export function removeAnnotation(s: ViewState, paneId: string, id: string): ViewState {
  return updatePane(s, paneId, (p) => ({ ...p, annotations: p.annotations.filter((a) => a.id !== id) }));
}

/** Fill in fields added after a state was created (old snapshots, `.plt` loading). */
export function normalizePane(p: Partial<PaneState> & { id: string }): PaneState {
  return { ...newPane(), ...p, id: p.id } as PaneState;
}

/** True if two states differ in anything undo should track. */
export function sameState(a: ViewState, b: ViewState): boolean {
  return a === b || JSON.stringify(a) === JSON.stringify(b);
}
