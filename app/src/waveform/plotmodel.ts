/**
 * Resolves a pane's state against the dataset: which series to draw on which
 * axis (Bode magnitude/phase/group delay, Nyquist, Cartesian for complex
 * data; a second unit on the right axis), what the horizontal axis shows
 * (the dataset axis, a parametric "quantity plotted", or folded time for an
 * eye diagram), and the effective axis ranges and scales.
 *
 * Pure module (no DOM).
 */
import { REF_SUFFIX, type WaveDataset } from "../model/wave";
import { niceLogRange, niceRange, type Range } from "./axes";
import { axisUnit, positiveMin, quantityUnit, resolveTrace, seriesRangeIn, type Quantity, type Series, type SeriesCache, type XSource } from "./data";
import { isDigitalName } from "./logic";
import { paneX, type PaneState, type TraceRef, type ViewState } from "./state";

export interface PlotLine {
  trace: TraceRef;
  varIdx: number;
  quantity: Quantity;
  axis: 0 | 1;
  dashed: boolean;
  unit: string;
  /** What this line is plotted against. */
  xs: XSource;
}

export interface AxisModel {
  unit: string;
  range: Range;
  /** Human label (e.g. "Magnitude", "Phase", "Voltage"). */
  label: string;
  log: boolean;
  /** Explicit tick spacing, or null for automatic ticks. */
  tick: number | null;
}

/** What the horizontal axis of a pane shows. */
export type XKind = "axis" | "param" | "nyquist" | "eye";

/** One row of a logic pane: a digital signal drawn as a logic trace. */
export interface LogicLane {
  trace: TraceRef;
}

export interface PaneModel {
  pane: PaneState;
  /**
   * Logic pane (every trace a digital signal, `D(clk)`, `D(q)`): lanes of
   * logic traces, top to bottom, in place of the y axis. The lines are
   * still there (the analog-equivalent vectors) for cursors and hit tests.
   */
  logic: LogicLane[] | null;
  lines: PlotLine[];
  /** Traces whose names are not in the dataset. */
  missing: TraceRef[];
  x: Range;
  xLog: boolean;
  xUnit: string;
  xKind: XKind;
  /** Horizontal axis title. */
  xLabel: string;
  xTick: number | null;
  axes: [AxisModel | null, AxisModel | null];
  runs: number[];
  /** Number of `.step` runs in the dataset (shown or not): step colours key off it. */
  stepCount: number;
}

/** Selected runs (all when no selection). */
export function selectedRuns(ds: WaveDataset, s: ViewState, pane?: PaneState): number[] {
  const all = ds.runs.map((_, i) => i);
  const steps = pane?.steps ?? s.steps;
  if (!steps) return all;
  const sel = steps.filter((i) => i >= 0 && i < ds.runs.length);
  return sel.length ? sel : all;
}

/** Full x extent of the data (exact; log axes need positive bounds). */
export function fullX(ds: WaveDataset, cache: SeriesCache, runs: number[], log = ds.logX): Range {
  if (ds.xSpan) return { ...ds.xSpan };
  const e = cache.xExtent(runs);
  if (!Number.isFinite(e.min) || !Number.isFinite(e.max)) return { min: 0, max: 1 };
  if (log) {
    let min = e.min;
    if (!(min > 0)) {
      // First positive sample (transient data starts at t = 0).
      min = Infinity;
      for (const r of runs) {
        const x = cache.runAxis(r).x;
        for (let i = 0; i < x.length; i++)
          if (x[i] > 0) {
            min = Math.min(min, x[i]);
            break;
          }
      }
      if (!Number.isFinite(min)) min = 1;
    }
    const max = e.max > min ? e.max : min * 10;
    return { min, max };
  }
  if (e.max === e.min) return { min: e.min - 1, max: e.max + 1 };
  return e;
}

/** Title for an axis of a unit. */
export function unitTitle(unit: string): string {
  switch (unit) {
    case "V":
      return "Voltage";
    case "A":
      return "Current";
    case "W":
      return "Power";
    case "Ω":
      return "Resistance";
    case "s":
      return "Time";
    case "Hz":
      return "Frequency";
    case "dB":
      return "Magnitude";
    case "°":
      return "Phase";
    default:
      return "";
  }
}

/** The X source of the window (parametric expression or eye diagram), or the axis. */
export function windowXSource(ds: WaveDataset, s: ViewState): { xs: XSource; kind: XKind; label: string; unit: string } {
  if (s.xExpr) {
    const idx = resolveTrace(ds, s.xExpr);
    if (idx !== null) {
      const v = ds.variables[idx];
      const unit = quantityUnit(v, "re");
      return { xs: { kind: "var", varIdx: idx, q: "re" }, kind: "param", label: s.xExpr, unit };
    }
  }
  if (s.eye && ds.analysis === "tran" && s.eye.period > 0) {
    const { period, delay, periods, start } = s.eye;
    return { xs: { kind: "eye", period, delay, periods, start }, kind: "eye", label: "Time (folded)", unit: "s" };
  }
  const unit = axisUnit(ds);
  return { xs: { kind: "axis" }, kind: "axis", label: unitTitle(unit) || ds.variables[0]?.name || "", unit };
}

/** Lines to draw for a pane's traces. */
export function paneLines(ds: WaveDataset, pane: PaneState, wx: XSource = { kind: "axis" }): { lines: PlotLine[]; missing: TraceRef[] } {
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
    // Reference vectors from Compare with LTspice are dashed.
    const ref = v.name.endsWith(REF_SUFFIX);
    if (ds.complex) {
      if (pane.complexMode === "nyquist") {
        lines.push({ trace, varIdx, quantity: "im", axis: 0, dashed: ref, unit: quantityUnit(v, "im"), xs: { kind: "var", varIdx, q: "re" } });
      } else if (pane.complexMode === "reim") {
        lines.push({ trace, varIdx, quantity: "re", axis: 0, dashed: ref, unit: quantityUnit(v, "re"), xs: wx });
        lines.push({ trace, varIdx, quantity: "im", axis: 0, dashed: true, unit: quantityUnit(v, "im"), xs: wx });
      } else {
        const q0: Quantity = pane.yScale === "db" ? "db" : "mag";
        lines.push({ trace, varIdx, quantity: q0, axis: 0, dashed: ref, unit: quantityUnit(v, q0), xs: wx });
        if (pane.phase !== "none") {
          const q1: Quantity = pane.phase === "groupDelay" ? "gd" : pane.unwrap ? "phaseU" : "phase";
          lines.push({ trace, varIdx, quantity: q1, axis: 1, dashed: true, unit: quantityUnit(v, q1), xs: wx });
        }
      }
    } else {
      const unit = quantityUnit(v, "re");
      if (unit0 === null) unit0 = unit;
      lines.push({ trace, varIdx, quantity: "re", axis: unit === unit0 ? 0 : 1, dashed: ref, unit, xs: wx });
    }
  }
  return { lines, missing };
}

function axisLabel(ds: WaveDataset, pane: PaneState, axis: 0 | 1, unit: string): string {
  if (!ds.complex) return unitTitle(unit);
  if (pane.complexMode === "reim") return "Re / Im";
  if (pane.complexMode === "nyquist") return "Imaginary";
  if (axis === 0) return "Magnitude";
  return pane.phase === "groupDelay" ? "Group delay" : "Phase";
}

/** The series a line draws in a run. */
export function lineSeries(cache: SeriesCache, line: PlotLine, run: number): Series {
  return cache.getXY(run, line.xs, line.varIdx, line.quantity);
}

/** y range covering `lines` on `axis` (data in `xr`, or all data when null). */
export function fitAxis(cache: SeriesCache, lines: PlotLine[], axis: 0 | 1, runs: number[], xr: Range | null, log = false): Range | null {
  let mn = Infinity;
  let mx = -Infinity;
  for (const l of lines) {
    if (l.axis !== axis) continue;
    for (const r of runs) {
      const s = lineSeries(cache, l, r);
      const r0 = xr ? seriesRangeIn(s, xr.min, xr.max) : [s.ymin, s.ymax];
      const b = r0[1];
      const a = log ? positiveMin(s, xr?.min, xr?.max) : r0[0];
      if (a < mn) mn = a;
      if (b > mx) mx = b;
    }
  }
  if (!Number.isFinite(mn) || !Number.isFinite(mx)) return null;
  if (log) return mx > 0 ? niceLogRange(mn, mx) : null;
  return niceRange(mn, mx);
}

/** x range covering the lines' x values (parametric, Nyquist and eye panes). */
function fitX(cache: SeriesCache, lines: PlotLine[], runs: number[], log: boolean): Range | null {
  let mn = Infinity;
  let mx = -Infinity;
  for (const l of lines)
    for (const r of runs) {
      const s = lineSeries(cache, l, r);
      for (let i = 0; i < s.x.length; i++) {
        const v = s.x[i];
        if (!Number.isFinite(v) || (log && !(v > 0))) continue;
        if (v < mn) mn = v;
        if (v > mx) mx = v;
      }
    }
  if (!Number.isFinite(mn)) return null;
  return log ? niceLogRange(mn, mx) : niceRange(mn, mx);
}

/**
 * The lanes of a logic pane, or null: a pane is a logic pane when it plots
 * against the time axis and every trace it shows is a digital signal.
 */
export function paneLogic(ds: WaveDataset, pane: PaneState, missing: TraceRef[], xKind: XKind): LogicLane[] | null {
  if (ds.complex || xKind !== "axis" || !ds.runs.some((r) => r.digital?.length)) return null;
  const shown = pane.traces.filter((t) => !missing.includes(t));
  if (shown.length === 0 || !shown.every((t) => isDigitalName(ds, t.name))) return null;
  return shown.map((trace) => ({ trace }));
}

export function buildPaneModel(ds: WaveDataset, cache: SeriesCache, s: ViewState, pane: PaneState): PaneModel {
  const runs = selectedRuns(ds, s, pane);
  const win = windowXSource(ds, s);
  const { lines, missing } = paneLines(ds, pane, win.xs);
  const logic = paneLogic(ds, pane, missing, win.kind);
  const nyquist = ds.complex && pane.complexMode === "nyquist";
  const xKind: XKind = nyquist ? "nyquist" : win.kind;
  let xLog = xKind === "axis" ? (s.xLog ?? ds.logX) : xKind === "param" ? !!s.xLog : false;
  let x: Range;
  let xUnit = win.unit;
  let xLabel = win.label;
  if (xKind === "axis") {
    x = paneX(s, pane) ?? fullX(ds, cache, runs, xLog);
    if (xLog && !(x.min > 0)) x = fullX(ds, cache, runs, true);
  } else if (xKind === "eye" && s.eye) {
    x = paneX(s, pane) ?? { min: 0, max: s.eye.period * Math.max(1, s.eye.periods) };
  } else {
    if (nyquist) {
      xUnit = lines[0]?.unit ?? "";
      xLabel = "Real";
      xLog = false;
    }
    x = (nyquist ? pane.x : paneX(s, pane)) ?? fitX(cache, lines, runs, xLog) ?? { min: -1, max: 1 };
  }
  const axes: [AxisModel | null, AxisModel | null] = [null, null];
  for (const a of [0, 1] as const) {
    const on = lines.filter((l) => l.axis === a);
    if (on.length === 0) continue;
    const units = new Set(on.map((l) => l.unit));
    const unit = units.size === 1 ? on[0].unit : "";
    const log = a === 0 ? pane.yScale === "log" && (ds.complex ? pane.complexMode === "bode" : true) : !ds.complex && pane.y2Scale === "log";
    const explicit = a === 0 ? pane.y : pane.y2;
    const usable = explicit && (!log || explicit.min > 0) ? explicit : null;
    const range = usable ?? fitAxis(cache, lines, a, runs, null, log) ?? (log ? { min: 1, max: 10 } : { min: -1, max: 1 });
    axes[a] = { unit, range, label: axisLabel(ds, pane, a, unit), log, tick: log ? null : a === 0 ? pane.ticks.y : pane.ticks.y2 };
  }
  if (!axes[0] && axes[1]) {
    // Never leave the left axis empty.
    axes[0] = axes[1];
    axes[1] = null;
    for (const l of lines) l.axis = 0;
  }
  if (logic) {
    // Lanes instead of a y axis; a fixed scale keeps the cursor machinery
    // (which reads the analog-equivalent vectors) working.
    axes[0] = { unit: "", range: { min: -0.1, max: 1.1 }, label: "", log: false, tick: null };
    axes[1] = null;
    for (const l of lines) l.axis = 0;
  }
  return { pane, logic, lines, missing, x, xLog, xUnit, xKind, xLabel, xTick: xLog ? null : pane.ticks.x, axes, runs, stepCount: ds.runs.length };
}
