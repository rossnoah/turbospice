/**
 * LTspice plot-settings files (`.plt`, re/docs/formats/plt.md) for the
 * waveform viewer. Files are parsed and written by the Rust engine
 * (`tspice-schematic`'s `plt` module); this module maps one analysis section
 * to and from the viewer's `ViewState`.
 *
 * Reading: trace expressions are authoritative (ids are ignored), `X` sets the
 * x range, `Y[0]`/`Y[1]` set the left/right ranges (magnitude axes stored in
 * linear units are converted to dB for Bode panes), `Log` the axis scales,
 * the axis `step` (with the manual flag) the tick spacing, `PltMag`/`PltPhi`/
 * `PltDel`/`PltReal`/`PltImag`/`Representation` the complex display,
 * `Parametric` the quantity plotted, the eye-diagram keys the eye diagram,
 * `Line`/`Arrow`/`Circle`/`Rectangle`/`Text` the annotations and
 * `StepLegend` the step legend. Our own `TraceColors` and `PaneWeight`
 * keys (written only when not default) keep custom colours and pane heights.
 *
 * Writing: the section for the dataset's analysis is replaced; every other
 * section of an existing file is kept as it was. Properties whose value is
 * unchanged keep their original text, so loading and saving a file is
 * byte-identical.
 *
 * Pure module (no DOM).
 */
import type { WaveDataset } from "../model/wave";
import type { Range } from "./axes";
import { isDerived, resolveTrace, type SeriesCache } from "./data";
import { buildPaneModel, fitAxis, fullX, paneLines, selectedRuns, windowXSource } from "./plotmodel";
import { newPane, type Annotation, type AnnotationKind, type LineStyle, type PaneState, type ViewState } from "./state";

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
  | { kind: "graphic"; value: { style: string; a: number; b: number; p1: [number, number]; p2: [number, number] } }
  | { kind: "label"; value: { style: string; a: number; pos: [number, number]; text: string } }
  | { kind: "point"; value: [number, number] }
  | { kind: "raw"; value: string };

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

function axisOf(v: PltValue | undefined): PltAxis | null {
  if (v?.kind !== "axis") return null;
  const a = v.value;
  if (a.prefix === "_" || !Number.isFinite(a.lo) || !Number.isFinite(a.hi) || !(a.hi > a.lo)) return null;
  return a;
}

function axisRange(v: PltValue | undefined): Range | null {
  const a = axisOf(v);
  return a ? { min: a.lo, max: a.hi } : null;
}

/** Tick spacing of a manually set linear axis. */
function axisTick(v: PltValue | undefined): number | null {
  const a = axisOf(v);
  return a && a.flag === 1 && a.step > 0 && (a.hi - a.lo) / a.step <= 200 ? a.step : null;
}

function ints(v: PltValue | undefined): number[] {
  if (v?.kind === "ints") return v.value;
  if (v?.kind === "int") return [v.value];
  return [];
}

function num(v: PltValue | undefined): number | null {
  if (!v) return null;
  if (v.kind === "num" || v.kind === "int") return v.value;
  if (v.kind === "raw" || v.kind === "str") {
    const n = Number(v.value.trim().replace(/^"|"$/g, ""));
    return Number.isFinite(n) ? n : null;
  }
  return null;
}

/** LTspice's key for each setting we read or write. They must match for files to round-trip. */
const FILE_KEY = {
  real: "PltReal",
  imag: "PltImag",
  representation: "Representation",
  nyquistLegacy: "Nyquist",
  magnitude: "PltMag",
  phase: "PltPhi",
  groupDelay: "PltDel",
  grid: "GridStyle",
  xExpression: "Parametric",
  eye: "EyeDiagram",
  eyeBaudRate: "Baudrate",
  eyePeriodLegacy: "EyeDiagPeriod",
  eyeDelay: "EyeDiagDelay",
  eyePeriods: "NeyeDiagPeriods",
  eyeStart: "TeyeStart",
  stepLegend: "StepLegend",
} as const;

const dB = (v: number) => 20 * Math.log10(v);

const STYLE_IDX: LineStyle[] = ["solid", "dash", "dot", "dashdot"];
const KIND_KEY: Record<AnnotationKind, string> = { line: "Line", arrow: "Arrow", ellipse: "Circle", box: "Rectangle", text: "Text" };
const KEY_KIND: Record<string, AnnotationKind> = { Line: "line", Arrow: "arrow", Circle: "ellipse", Rectangle: "box", Text: "text" };

/** Representation combo index (Bode, Nyquist, Nyquist for Loop, Cartesian). */
const REP = { bode: 0, nyquist: 1, reim: 3 } as const;

// ---------------------------------------------------------------- read

export interface AppliedPlot {
  state: ViewState;
  /** Trace expressions that couldn't be resolved against the dataset. */
  missing: string[];
}

function readAnnotations(pp: PltPane, pane: PaneState): void {
  let k = 0;
  for (const p of pp.props) {
    const kind = KEY_KIND[p.key];
    if (!kind) continue;
    const id = `${pane.id}a${k++}`;
    if (p.value.kind === "graphic" && kind !== "text") {
      const g = p.value.value;
      const style = STYLE_IDX[g.a] ?? "solid";
      pane.annotations.push({ id, kind, x1: g.p1[0], y1: g.p1[1], x2: g.p2[0], y2: g.p2[1], style, color: /^#[0-9a-f]{6}$/i.test(g.style) ? g.style : undefined, pltStyle: g.style, pltA: g.a, pltB: g.b });
    } else if (p.value.kind === "label" && kind === "text") {
      const l = p.value.value;
      pane.annotations.push({
        id,
        kind,
        x1: l.pos[0],
        y1: l.pos[1],
        x2: l.pos[0],
        y2: l.pos[1],
        text: l.text.replace(/\\n/g, "\n"),
        size: l.a >= 6 && l.a <= 48 ? l.a : undefined,
        color: /^#[0-9a-f]{6}$/i.test(l.style) ? l.style : undefined,
        pltStyle: l.style,
        pltA: l.a,
      });
    }
  }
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
  let xTick: number | null = null;
  let xLog: boolean | null = null;
  let xExpr: string | null = null;
  let eye: ViewState["eye"] = null;
  let annotateSteps = false;
  let color = 0;
  for (const pp of sec.panes) {
    const pane = newPane();
    const tv = get(pp.props, "traces");
    const colors = (() => {
      const v = get(pp.props, "TraceColors");
      return v?.kind === "raw" || v?.kind === "str" ? v.value.trim().split(/\s+/) : [];
    })();
    // Bus radix per trace (TurboSpice extension): `-` keeps the default.
    const radixes = (() => {
      const v = get(pp.props, "TraceRadix");
      return v?.kind === "raw" || v?.kind === "str" ? v.value.trim().split(/\s+/) : [];
    })();
    let ti = 0;
    for (const t of tv?.kind === "traces" ? tv.value : []) {
      const expr = t.expr.trim();
      const r = radixes[ti];
      const c = colors[ti++];
      if (!expr) continue;
      if (resolveTrace(ds, expr) === null) {
        missing.push(expr);
        continue;
      }
      if (pane.traces.some((r) => r.name.toLowerCase() === expr.toLowerCase())) continue;
      const tr: PaneState["traces"][number] = { id: `${pane.id}t${pane.traces.length}`, name: expr, color: color++ % 10 };
      if (c && /^\d+$/.test(c)) tr.color = Number(c) % 10;
      else if (c && /^#[0-9a-f]{6}$/i.test(c)) tr.rgb = c;
      if (r === "hex" || r === "dec" || r === "sdec" || r === "bin") tr.radix = r;
      pane.traces.push(tr);
    }
    if (!x) {
      x = axisRange(get(pp.props, "X"));
      xTick = axisTick(get(pp.props, "X"));
    }
    const log = ints(get(pp.props, "Log"));
    if (xLog === null && log.length) xLog = log[0] === 1;
    const real = ints(get(pp.props, FILE_KEY.real))[0] ?? 0;
    const imag = ints(get(pp.props, FILE_KEY.imag))[0] ?? 0;
    const rep = ints(get(pp.props, FILE_KEY.representation))[0] ?? (ints(get(pp.props, FILE_KEY.nyquistLegacy))[0] ? 1 : 0);
    if (ds.complex) {
      pane.complexMode = rep === 1 || rep === 2 ? "nyquist" : rep === 3 || real || imag ? "reim" : "bode";
      pane.yScale = log[1] === 2 ? "db" : log[1] === 1 ? "log" : pane.complexMode === "bode" && log.length ? "lin" : pane.yScale;
      const phi = ints(get(pp.props, FILE_KEY.phase));
      const del = ints(get(pp.props, FILE_KEY.groupDelay))[0] ?? 0;
      pane.phase = del ? "groupDelay" : phi.length && phi[0] === 0 ? "none" : "phase";
      pane.unwrap = (phi[1] ?? 0) === 1;
    } else {
      if (log[1] === 1) pane.yScale = "log";
      else pane.yScale = "lin";
      if (log[2] === 1) pane.y2Scale = "log";
    }
    let y = axisRange(get(pp.props, "Y[0]"));
    if (y && ds.complex && pane.complexMode === "bode" && pane.yScale === "db") {
      // Bode magnitude: stored as a linear range on a dB (Log 2) axis.
      y = y.min > 0 ? { min: dB(y.min), max: dB(y.max) } : null;
    }
    if (y && pane.yScale === "log" && !(y.min > 0)) y = null;
    pane.y = y;
    pane.y2 = axisRange(get(pp.props, "Y[1]"));
    if (pane.y2 && pane.y2Scale === "log" && !(pane.y2.min > 0)) pane.y2 = null;
    pane.ticks = { x: xTick, y: pane.yScale === "lin" || !ds.complex ? axisTick(get(pp.props, "Y[0]")) : null, y2: axisTick(get(pp.props, "Y[1]")) };
    if (pane.yScale !== "lin" && !ds.complex) pane.ticks.y = null;
    const grid = ints(get(pp.props, FILE_KEY.grid))[0];
    if (grid !== undefined) base = { ...base, grid: grid !== 0 };
    const par = get(pp.props, FILE_KEY.xExpression);
    if (!xExpr && par?.kind === "str" && par.value.trim()) xExpr = par.value.trim();
    if (!eye && (ints(get(pp.props, FILE_KEY.eye))[0] ?? 0) === 1) {
      const baud = num(get(pp.props, FILE_KEY.eyeBaudRate));
      const period = baud && baud > 0 ? 1 / baud : num(get(pp.props, FILE_KEY.eyePeriodLegacy));
      if (period && period > 0) eye = { period, delay: num(get(pp.props, FILE_KEY.eyeDelay)) ?? 0, periods: ints(get(pp.props, FILE_KEY.eyePeriods))[0] ?? 2, start: num(get(pp.props, FILE_KEY.eyeStart)) ?? 0 };
    }
    if (get(pp.props, FILE_KEY.stepLegend)) annotateSteps = true;
    const w = num(get(pp.props, "PaneWeight"));
    if (w && w > 0) pane.weight = w;
    readAnnotations(pp, pane);
    panes.push(pane);
  }
  if (xExpr && resolveTrace(ds, xExpr) === null) {
    missing.push(xExpr);
    xExpr = null;
  }
  const active = ints(get(sec.props, "Active Pane"))[0] ?? 0;
  const activePane = panes[Math.min(Math.max(active, 0), panes.length - 1)];
  const firstTrace = panes.flatMap((p) => p.traces)[0];
  return {
    state: {
      ...base,
      panes,
      activePane: activePane.id,
      activeTrace: firstTrace?.id ?? null,
      syncX: true,
      x,
      cursors: [null, null],
      xLog: xLog === null || xLog === ds.logX ? null : xLog,
      xExpr,
      eye,
      steps: null,
      annotateSteps: annotateSteps && ds.runs.length > 1,
    },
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

const axisValue = (r: Range | null, log: boolean, flag = 0, tick: number | null = null): PltValue => ({
  kind: "axis",
  value: r ? { prefix: siPrefix(r.min, r.max), flag, lo: r.min, step: log ? 0 : (tick ?? niceStep(r.min, r.max)), hi: r.max } : { prefix: "_", flag: 0, lo: 1e308, step: 0, hi: -1e308 },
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

const sameRange = (a: Range | null, b: Range | null) => !!a && !!b && Math.abs(a.min - b.min) <= 1e-12 * Math.max(1e-300, Math.abs(b.max - b.min)) && Math.abs(a.max - b.max) <= 1e-12 * Math.max(1e-300, Math.abs(b.max - b.min));

/** `%g`-like text for raw numeric keys. */
const g15 = (v: number) => String(Number(v.toPrecision(15)));

function annotationProp(a: Annotation): PltProp {
  const key = KIND_KEY[a.kind];
  if (a.kind === "text") {
    const style = a.pltStyle !== undefined && (a.color ?? "") === (/^#[0-9a-f]{6}$/i.test(a.pltStyle) ? a.pltStyle : "") ? a.pltStyle : (a.color ?? "");
    const size = a.size ?? (a.pltA !== undefined && !(a.pltA >= 6 && a.pltA <= 48) ? a.pltA : 12);
    return { key, value: { kind: "label", value: { style, a: size, pos: [a.x1, a.y1], text: (a.text ?? "").replace(/\n/g, "\\n") } } };
  }
  const style = a.pltStyle !== undefined && (a.color ?? "") === (/^#[0-9a-f]{6}$/i.test(a.pltStyle) ? a.pltStyle : "") ? a.pltStyle : (a.color ?? "");
  const si = STYLE_IDX.indexOf(a.style ?? "solid");
  const sa = a.pltA !== undefined && STYLE_IDX[a.pltA] === (a.style ?? "solid") ? a.pltA : Math.max(0, si);
  return { key, value: { kind: "graphic", value: { style, a: sa, b: a.pltB ?? 0, p1: [a.x1, a.y1], p2: [a.x2, a.y2] } } };
}

/** The dataset's section for the current view. */
export function sectionFor(state: ViewState, ds: WaveDataset, cache: SeriesCache): PltSection {
  let color = 0;
  const weights = new Set(state.panes.map((p) => p.weight));
  const win = windowXSource(ds, state);
  const panes: PltPane[] = state.panes.map((pane) => {
    const m = buildPaneModel(ds, cache, state, pane);
    const complex = ds.complex;
    const bode = complex && pane.complexMode === "bode";
    const props: PltProp[] = [];
    props.push({ key: "traces", value: { kind: "traces", value: pane.traces.map((t) => ({ id: traceId(ds, t.name), axis: 0, expr: t.name })) } });
    // Colours: only when they differ from the order a reader assigns.
    const cols = pane.traces.map((t) => {
      const def = color++ % 10;
      return t.rgb ? t.rgb : t.color === def ? null : String(t.color);
    });
    if (cols.some((c) => c !== null)) props.push({ key: "TraceColors", value: { kind: "raw", value: cols.map((c, i) => c ?? String((color - cols.length + i) % 10)).join(" ") } });
    if (pane.traces.some((t) => t.radix)) props.push({ key: "TraceRadix", value: { kind: "raw", value: pane.traces.map((t) => t.radix ?? "-").join(" ") } });
    if (state.xExpr && win.kind === "param") props.push({ key: FILE_KEY.xExpression, value: { kind: "str", value: state.xExpr } });
    // A range is "manual" (flag 1) only when it differs from what autoscaling gives.
    const runs = selectedRuns(ds, state, pane);
    const xAuto = m.xKind === "axis" ? fullX(ds, cache, runs, m.xLog) : null;
    const xManual = !!xAuto && !sameRange(m.x, xAuto);
    props.push({ key: "X", value: axisValue(m.x, m.xLog, xManual ? 1 : 0, m.xTick) });
    let y0 = m.axes[0]?.range ?? null;
    const lines = paneLines(ds, pane, win.xs).lines;
    const y0Auto = fitAxis(cache, lines, 0, runs, null, !!m.axes[0]?.log);
    const y0Manual = !!pane.y && !sameRange(pane.y, y0Auto);
    if (y0 && bode && pane.yScale === "db") y0 = { min: 10 ** (y0.min / 20), max: 10 ** (y0.max / 20) };
    const y0Log = !!m.axes[0]?.log || (bode && pane.yScale === "db");
    props.push({ key: "Y[0]", value: axisValue(y0, y0Log, y0Manual ? 1 : 0, y0Log ? null : m.axes[0]?.tick ?? null) });
    const y1Auto = fitAxis(cache, lines, 1, runs, null, !!m.axes[1]?.log);
    const y1Manual = !!pane.y2 && !sameRange(pane.y2, y1Auto);
    props.push({ key: "Y[1]", value: axisValue(m.axes[1]?.range ?? null, !!m.axes[1]?.log, y1Manual ? 1 : 0, m.axes[1]?.tick ?? null) });
    const ylog = complex ? (pane.complexMode === "bode" ? (pane.yScale === "db" ? 2 : pane.yScale === "log" ? 1 : 0) : 0) : pane.yScale === "log" ? 1 : 0;
    props.push({ key: "Log", value: { kind: "ints", value: [m.xLog ? 1 : 0, ylog, !complex && pane.y2Scale === "log" ? 1 : 0] } });
    props.push({ key: FILE_KEY.grid, value: { kind: "int", value: state.grid ? 1 : 0 } });
    if (complex) {
      if (bode) {
        props.push({ key: FILE_KEY.magnitude, value: { kind: "int", value: 1 } });
        if (pane.phase !== "none") props.push({ key: FILE_KEY.phase, value: { kind: "ints", value: [pane.phase === "phase" ? 1 : 0, pane.unwrap ? 1 : 0] } });
        else props.push({ key: FILE_KEY.phase, value: { kind: "ints", value: [0, pane.unwrap ? 1 : 0] } });
        if (pane.phase === "groupDelay") props.push({ key: FILE_KEY.groupDelay, value: { kind: "int", value: 1 } });
      } else if (pane.complexMode === "reim") {
        props.push({ key: FILE_KEY.real, value: { kind: "int", value: 1 } });
        props.push({ key: FILE_KEY.imag, value: { kind: "int", value: 1 } });
        props.push({ key: FILE_KEY.representation, value: { kind: "int", value: REP.reim } });
      } else {
        props.push({ key: FILE_KEY.representation, value: { kind: "int", value: REP.nyquist } });
      }
    }
    if (state.eye && win.kind === "eye") {
      props.push({ key: FILE_KEY.eye, value: { kind: "int", value: 1 } });
      props.push({ key: FILE_KEY.eyeBaudRate, value: { kind: "raw", value: g15(1 / state.eye.period) } });
      props.push({ key: FILE_KEY.eyeDelay, value: { kind: "raw", value: g15(state.eye.delay) } });
      props.push({ key: FILE_KEY.eyePeriods, value: { kind: "int", value: state.eye.periods } });
      props.push({ key: FILE_KEY.eyeStart, value: { kind: "raw", value: g15(state.eye.start) } });
    }
    if (weights.size > 1) props.push({ key: "PaneWeight", value: { kind: "raw", value: g15(pane.weight) } });
    for (const a of pane.annotations) props.push(annotationProp(a));
    if (state.annotateSteps && ds.runs.length > 1 && pane.id === state.panes[0].id) props.push({ key: FILE_KEY.stepLegend, value: { kind: "point", value: [0, 0] } });
    return { props };
  });
  const props: PltProp[] = [{ key: "Npanes", value: { kind: "int", value: panes.length } }];
  const active = state.panes.findIndex((p) => p.id === state.activePane);
  if (active > 0) props.push({ key: "Active Pane", value: { kind: "int", value: active } });
  return { name: sectionName(ds), props, panes };
}

/** Numbers equal to 12 significant digits (float noise from unit conversions). */
function close(a: unknown, b: unknown): boolean {
  if (typeof a === "number" && typeof b === "number") return a === b || Math.abs(a - b) <= 1e-12 * Math.max(Math.abs(a), Math.abs(b));
  if (Array.isArray(a) && Array.isArray(b)) return a.length === b.length && a.every((x, i) => close(x, b[i]));
  if (a && b && typeof a === "object" && typeof b === "object") {
    const ka = Object.keys(a as object);
    const kb = Object.keys(b as object);
    return ka.length === kb.length && ka.every((k) => close((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k]));
  }
  return a === b;
}

/**
 * Keep the original text of properties that didn't change (same key, the
 * n-th occurrence, value equal up to float noise), so an unchanged file is
 * written back byte for byte.
 */
function keepOriginal(next: PltProp[], old: PltProp[] | undefined): PltProp[] {
  if (!old) return next;
  const seen = new Map<string, number>();
  return next.map((p) => {
    const n = seen.get(p.key) ?? 0;
    seen.set(p.key, n + 1);
    const prev = old.filter((q) => q.key === p.key)[n];
    if (prev && prev.value.kind === p.value.kind && close(prev.value.value, p.value.value)) return prev;
    return p;
  });
}

/** A plot-settings document with this view's section replacing (or added to) `existing`'s. */
export function plotSettingsFor(state: ViewState, ds: WaveDataset, cache: SeriesCache, existing?: PlotSettingsDoc | null): PlotSettingsDoc {
  const sec = sectionFor(state, ds, cache);
  if (!existing) return { sections: [sec] };
  const old = findSection(existing, ds);
  if (!old) return { ...existing, sections: [...existing.sections, sec] };
  const merged: PltSection = {
    ...sec,
    props: keepOriginal(sec.props, old.props),
    panes: sec.panes.map((p, i) => {
      const op = old.panes[i];
      return op ? { ...p, props: keepOriginal(p.props, op.props), open_raw: op.open_raw, close_raw: op.close_raw } : p;
    }),
    header_raw: old.header_raw,
    open_raw: old.open_raw,
    close_raw: old.close_raw,
  };
  return { ...existing, sections: existing.sections.map((s) => (s === old ? merged : s)) };
}
