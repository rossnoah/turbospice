/**
 * LTspice plot-settings files (`.plt`, re/docs/formats/plt.md) for the
 * waveform viewer. Files are parsed and written by the Rust engine
 * (`tspice-schematic`'s `plt` module); this module maps one analysis section
 * to and from the viewer's `ViewState`.
 *
 * Reading: trace expressions are authoritative (ids are ignored), `X` sets the
 * x range, `Y[0]`/`Y[1]` set the left/right ranges (magnitude axes stored in
 * linear units are converted to dB for Bode panes), and `PltMag`/`PltPhi` vs
 * `PltReal`/`PltImag` select the complex display.
 *
 * Writing: the section for the dataset's analysis is replaced; every other
 * section of an existing file is kept as it was.
 *
 * Pure module (no DOM).
 */
import type { WaveDataset } from "../model/wave";
import type { Range } from "./axes";
import { isDerived, resolveTrace, type SeriesCache } from "./data";
import { buildPaneModel } from "./plotmodel";
import { newPane, type PaneState, type ViewState } from "./state";

// ---------------------------------------------------------------- engine JSON (tspice_schematic::plt)

export interface PltAxis {
  prefix: string;
  flag: number;
  lo: number;
  step: number;
  hi: number;
}

export interface PltTrace {
  id: number;
  axis: number;
  expr: string;
}

export type PltValue =
  | { kind: "int"; value: number }
  | { kind: "ints"; value: number[] }
  | { kind: "num"; value: number }
  | { kind: "axis"; value: PltAxis }
  | { kind: "unitaxis"; value: { unit: string | null; axis: unknown } }
  | { kind: "traces"; value: PltTrace[] }
  | { kind: "str"; value: string }
  | { kind: "graphic" | "label" | "point" | "raw"; value: unknown };

export interface PltProp {
  key: string;
  value: PltValue;
  raw?: string | null;
}

export interface PltPane {
  props: PltProp[];
  open_raw?: string | null;
  close_raw?: string | null;
}

export interface PltSection {
  name: string;
  props: PltProp[];
  panes: PltPane[];
  header_raw?: string | null;
  open_raw?: string | null;
  close_raw?: string | null;
}

export interface PlotSettingsDoc {
  sections: PltSection[];
  [k: string]: unknown;
}

// ---------------------------------------------------------------- helpers

/** The `[Plotname]` of a dataset's section. */
export function sectionName(ds: WaveDataset): string {
  const p = ds.meta["Plotname"];
  if (p) return p;
  switch (ds.analysis) {
    case "tran":
      return "Transient Analysis";
    case "ac":
      return "AC Analysis";
    case "dc":
      return "DC transfer characteristic";
    case "noise":
      return "Noise Spectral Density - (V/Hz½ or A/Hz½)";
    case "tf":
      return "Transfer Function";
    default:
      return "Operating Point";
  }
}

function findSection(doc: PlotSettingsDoc, ds: WaveDataset): PltSection | undefined {
  const want = sectionName(ds).trim().toLowerCase();
  return doc.sections.find((s) => s.name.trim().toLowerCase() === want);
}

function get(props: PltProp[], key: string): PltValue | undefined {
  return props.find((p) => p.key === key)?.value;
}

function axisRange(v: PltValue | undefined): Range | null {
  if (v?.kind !== "axis") return null;
  const a = v.value;
  if (a.prefix === "_" || !Number.isFinite(a.lo) || !Number.isFinite(a.hi) || !(a.hi > a.lo)) return null;
  return { min: a.lo, max: a.hi };
}

function ints(v: PltValue | undefined): number[] {
  if (v?.kind === "ints") return v.value;
  if (v?.kind === "int") return [v.value];
  return [];
}

const dB = (v: number) => 20 * Math.log10(v);

// ---------------------------------------------------------------- read

export interface AppliedPlot {
  state: ViewState;
  /** Trace expressions that couldn't be resolved against the dataset. */
  missing: string[];
}

/**
 * Apply the dataset's section of a plot-settings file to a view state.
 * Returns null when the file has no section for this analysis.
 */
export function applyPlotSettings(base: ViewState, doc: PlotSettingsDoc, ds: WaveDataset): AppliedPlot | null {
  const sec = findSection(doc, ds);
  if (!sec || sec.panes.length === 0) return null;
  const missing: string[] = [];
  const panes: PaneState[] = [];
  let x: Range | null = null;
  let color = 0;
  for (const pp of sec.panes) {
    const pane = newPane();
    const tv = get(pp.props, "traces");
    for (const t of tv?.kind === "traces" ? tv.value : []) {
      const expr = t.expr.trim();
      if (!expr) continue;
      if (resolveTrace(ds, expr) === null) {
        missing.push(expr);
        continue;
      }
      if (pane.traces.some((r) => r.name.toLowerCase() === expr.toLowerCase())) continue;
      pane.traces.push({ id: `${pane.id}t${pane.traces.length}`, name: expr, color: color++ % 10 });
    }
    x ??= axisRange(get(pp.props, "X"));
    const log = ints(get(pp.props, "Log"));
    const real = ints(get(pp.props, "PltReal"))[0] ?? 0;
    const imag = ints(get(pp.props, "PltImag"))[0] ?? 0;
    if (ds.complex) pane.complexMode = real || imag ? "reim" : "bode";
    let y = axisRange(get(pp.props, "Y[0]"));
    if (y && ds.complex && pane.complexMode === "bode") {
      // Bode magnitude: stored as a linear range on a dB (Log 2) axis.
      y = log[1] === 2 && y.min > 0 ? { min: dB(y.min), max: dB(y.max) } : null;
    }
    pane.y = y;
    pane.y2 = axisRange(get(pp.props, "Y[1]"));
    const grid = ints(get(pp.props, "GridStyle"))[0];
    if (grid !== undefined) base = { ...base, grid: grid !== 0 };
    panes.push(pane);
  }
  const active = ints(get(sec.props, "Active Pane"))[0] ?? 0;
  const activePane = panes[Math.min(Math.max(active, 0), panes.length - 1)];
  const firstTrace = panes.flatMap((p) => p.traces)[0];
  return {
    state: { ...base, panes, activePane: activePane.id, activeTrace: firstTrace?.id ?? null, syncX: true, x, cursors: [null, null] },
    missing,
  };
}

// ---------------------------------------------------------------- write

/** SI prefix character LTspice uses for an axis's tick labels. */
export function siPrefix(lo: number, hi: number): string {
  const m = Math.max(Math.abs(lo), Math.abs(hi));
  if (!(m > 0) || !Number.isFinite(m)) return " ";
  const table: [number, string][] = [
    [1e12, "T"],
    [1e9, "G"],
    [1e6, "M"],
    [1e3, "K"],
    [1, " "],
    [1e-3, "m"],
    [1e-6, "µ"],
    [1e-9, "n"],
    [1e-12, "p"],
    [1e-15, "f"],
  ];
  for (const [s, p] of table) if (m >= s) return p;
  return "f";
}

function niceStep(lo: number, hi: number): number {
  const span = hi - lo;
  if (!(span > 0)) return 0;
  const raw = span / 10;
  const mag = 10 ** Math.floor(Math.log10(raw));
  const n = raw / mag;
  return (n <= 1 ? 1 : n <= 2 ? 2 : n <= 5 ? 5 : 10) * mag;
}

const axisValue = (r: Range | null, log: boolean, flag = 0): PltValue => ({
  kind: "axis",
  value: r ? { prefix: siPrefix(r.min, r.max), flag, lo: r.min, step: log ? 0 : niceStep(r.min, r.max), hi: r.max } : { prefix: "_", flag: 0, lo: 1e308, step: 0, hi: -1e308 },
});

/** Packed trace id (plt.md §5): readers re-resolve the expression, so this is informative only. */
function traceId(ds: WaveDataset, expr: string): number {
  const idx = resolveTrace(ds, expr);
  const v = idx !== null ? ds.variables[idx] : undefined;
  if (!v || idx === null || idx >= 0x10000 || isDerived(ds, idx)) return 0;
  if (/^V\(/i.test(v.name)) return 0x8 * 0x10000 + idx;
  if (/^Ix\(/i.test(v.name)) return 0x1410 * 0x10000 + idx;
  if (/^I/i.test(v.name)) return 0x210 * 0x10000 + idx;
  return 0;
}

/** The dataset's section for the current view. */
export function sectionFor(state: ViewState, ds: WaveDataset, cache: SeriesCache): PltSection {
  const panes: PltPane[] = state.panes.map((pane) => {
    const m = buildPaneModel(ds, cache, state, pane);
    const bode = ds.complex && pane.complexMode === "bode";
    const props: PltProp[] = [];
    props.push({ key: "traces", value: { kind: "traces", value: pane.traces.map((t) => ({ id: traceId(ds, t.name), axis: 0, expr: t.name })) } });
    props.push({ key: "X", value: axisValue(m.x, ds.logX) });
    let y0 = m.axes[0]?.range ?? null;
    if (y0 && bode) y0 = { min: 10 ** (y0.min / 20), max: 10 ** (y0.max / 20) };
    props.push({ key: "Y[0]", value: axisValue(y0, bode, pane.y ? 1 : 0) });
    props.push({ key: "Y[1]", value: axisValue(m.axes[1]?.range ?? null, false, pane.y2 ? 1 : 0) });
    props.push({ key: "Log", value: { kind: "ints", value: [ds.logX ? 1 : 0, bode ? 2 : 0, 0] } });
    props.push({ key: "GridStyle", value: { kind: "int", value: state.grid ? 1 : 0 } });
    if (ds.complex) {
      if (bode) {
        props.push({ key: "PltMag", value: { kind: "int", value: 1 } });
        props.push({ key: "PltPhi", value: { kind: "ints", value: [1, 0] } });
      } else if (pane.complexMode === "reim") {
        props.push({ key: "PltReal", value: { kind: "int", value: 1 } });
        props.push({ key: "PltImag", value: { kind: "int", value: 1 } });
      } else {
        props.push({ key: "PltMag", value: { kind: "int", value: 1 } });
      }
    }
    return { props };
  });
  const props: PltProp[] = [{ key: "Npanes", value: { kind: "int", value: panes.length } }];
  const active = state.panes.findIndex((p) => p.id === state.activePane);
  if (active > 0) props.push({ key: "Active Pane", value: { kind: "int", value: active } });
  return { name: sectionName(ds), props, panes };
}

/** A plot-settings document with this view's section replacing (or added to) `existing`'s. */
export function plotSettingsFor(state: ViewState, ds: WaveDataset, cache: SeriesCache, existing?: PlotSettingsDoc | null): PlotSettingsDoc {
  const sec = sectionFor(state, ds, cache);
  if (!existing) return { sections: [sec] };
  const old = findSection(existing, ds);
  const sections = old ? existing.sections.map((s) => (s === old ? { ...sec, header_raw: old.header_raw, open_raw: old.open_raw, close_raw: old.close_raw } : s)) : [...existing.sections, sec];
  return { ...existing, sections };
}
