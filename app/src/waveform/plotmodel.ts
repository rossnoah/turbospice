/**
 * Resolves a pane's state against the dataset: which series to draw on which
 * axis (Bode magnitude/phase for complex data, second unit on the right
 * axis), and the effective axis ranges (autoscale when not zoomed).
 *
 * Pure module (no DOM).
 */
import { REF_SUFFIX, type WaveDataset } from "../model/wave";
import { niceRange, type Range } from "./axes";
import { axisUnit, quantityUnit, resolveTrace, seriesRangeIn, type Quantity, type SeriesCache } from "./data";
import { paneX, type PaneState, type TraceRef, type ViewState } from "./state";

export interface PlotLine {
  trace: TraceRef;
  varIdx: number;
  quantity: Quantity;
  axis: 0 | 1;
  dashed: boolean;
  unit: string;
}

export interface AxisModel {
  unit: string;
  range: Range;
  /** Human label (e.g. "Magnitude", "Phase"). */
  label: string;
}

export interface PaneModel {
  pane: PaneState;
  lines: PlotLine[];
  /** Traces whose names are not in the dataset. */
  missing: TraceRef[];
  x: Range;
  xLog: boolean;
  xUnit: string;
  axes: [AxisModel | null, AxisModel | null];
  runs: number[];
}

/** Selected runs (all when no selection). */
export function selectedRuns(ds: WaveDataset, s: ViewState): number[] {
  const all = ds.runs.map((_, i) => i);
  if (!s.steps) return all;
  const sel = s.steps.filter((i) => i >= 0 && i < ds.runs.length);
  return sel.length ? sel : all;
}

/** Full x extent of the data (exact; log axes need positive bounds). */
export function fullX(ds: WaveDataset, cache: SeriesCache, runs: number[]): Range {
  if (ds.xSpan) return { ...ds.xSpan };
  const e = cache.xExtent(runs);
  if (!Number.isFinite(e.min) || !Number.isFinite(e.max)) return { min: 0, max: 1 };
  if (ds.logX) {
    const min = e.min > 0 ? e.min : 1;
    const max = e.max > min ? e.max : min * 10;
    return { min, max };
  }
  if (e.max === e.min) return { min: e.min - 1, max: e.max + 1 };
  return e;
}

/** Lines to draw for a pane's traces. */
export function paneLines(ds: WaveDataset, pane: PaneState): { lines: PlotLine[]; missing: TraceRef[] } {
  const lines: PlotLine[] = [];
  const missing: TraceRef[] = [];
  let unit0: string | null = null;
  for (const trace of pane.traces) {
    const varIdx = resolveTrace(ds, trace.name);
    if (varIdx === null) {
      missing.push(trace);
      continue;
    }
    const v = ds.variables[varIdx];
    if (ds.complex) {
      const [q0, q1, ax1]: [Quantity, Quantity, 0 | 1] =
        pane.complexMode === "bode" ? ["db", "phase", 1] : pane.complexMode === "linear" ? ["mag", "phase", 1] : ["re", "im", 0];
      lines.push({ trace, varIdx, quantity: q0, axis: 0, dashed: v.name.endsWith(REF_SUFFIX), unit: quantityUnit(v, q0) });
      lines.push({ trace, varIdx, quantity: q1, axis: ax1, dashed: true, unit: quantityUnit(v, q1) });
    } else {
      const unit = quantityUnit(v, "re");
      if (unit0 === null) unit0 = unit;
      // Reference vectors from Compare with LTspice are dashed.
      lines.push({ trace, varIdx, quantity: "re", axis: unit === unit0 ? 0 : 1, dashed: v.name.endsWith(REF_SUFFIX), unit });
    }
  }
  return { lines, missing };
}

function axisLabel(ds: WaveDataset, pane: PaneState, axis: 0 | 1): string {
  if (!ds.complex) return "";
  if (pane.complexMode === "reim") return "Re / Im";
  return axis === 0 ? "Magnitude" : "Phase";
}

/** y range covering `lines` on `axis` (data in `xr`, or all data when null). */
export function fitAxis(cache: SeriesCache, lines: PlotLine[], axis: 0 | 1, runs: number[], xr: Range | null): Range | null {
  let mn = Infinity;
  let mx = -Infinity;
  for (const l of lines) {
    if (l.axis !== axis) continue;
    for (const r of runs) {
      const s = cache.get(r, l.varIdx, l.quantity);
      const [a, b] = xr ? seriesRangeIn(s, xr.min, xr.max) : [s.ymin, s.ymax];
      if (a < mn) mn = a;
      if (b > mx) mx = b;
    }
  }
  if (!Number.isFinite(mn) || !Number.isFinite(mx)) return null;
  return niceRange(mn, mx);
}

export function buildPaneModel(ds: WaveDataset, cache: SeriesCache, s: ViewState, pane: PaneState): PaneModel {
  const runs = selectedRuns(ds, s);
  const { lines, missing } = paneLines(ds, pane);
  const x = paneX(s, pane) ?? fullX(ds, cache, runs);
  const axes: [AxisModel | null, AxisModel | null] = [null, null];
  for (const a of [0, 1] as const) {
    const on = lines.filter((l) => l.axis === a);
    if (on.length === 0) continue;
    const units = new Set(on.map((l) => l.unit));
    const unit = units.size === 1 ? on[0].unit : "";
    const explicit = a === 0 ? pane.y : pane.y2;
    const range = explicit ?? fitAxis(cache, lines, a, runs, null) ?? { min: -1, max: 1 };
    axes[a] = { unit, range, label: axisLabel(ds, pane, a) };
  }
  if (!axes[0] && axes[1]) {
    // Never leave the left axis empty.
    axes[0] = axes[1];
    axes[1] = null;
    for (const l of lines) l.axis = 0;
  }
  return { pane, lines, missing, x, xLog: ds.logX, xUnit: axisUnit(ds), axes, runs };
}

