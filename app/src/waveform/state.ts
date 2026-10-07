/**
 * Waveform view state (panes, traces, zoom, cursors) and pure operations on
 * it. States are immutable: every operation returns a new object, which makes
 * undo/redo a stack of snapshots. See state.test.ts.
 */
import type { Range } from "./axes";
import type { ComplexMode } from "./data";

export interface TraceRef {
  id: string;
  /** Variable name (later: an expression). */
  name: string;
  /** Palette index (`--trace-N`). */
  color: number;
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
}

export interface CursorState {
  paneId: string;
  traceId: string;
  /** Index into the dataset's runs (for stepped data). */
  run: number;
  x: number;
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
}

let idSeq = 0;
export function newId(prefix: string): string {
  idSeq += 1;
  return `${prefix}${idSeq}`;
}

export function newPane(): PaneState {
  return { id: newId("p"), traces: [], y: null, y2: null, x: null, complexMode: "bode", weight: 1 };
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

/** Effective x range of a pane (null = full data). */
export function paneX(s: ViewState, pane: PaneState): Range | null {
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
    const p = { ...s.panes[0], traces: [], y: null, y2: null };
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
  if (s.syncX) return { ...s, x };
  return updatePane(s, paneId, (p) => ({ ...p, x }));
}

/** True if two states differ in anything undo should track. */
export function sameState(a: ViewState, b: ViewState): boolean {
  return a === b || JSON.stringify(a) === JSON.stringify(b);
}
