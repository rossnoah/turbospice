/**
 * Dataset access for the waveform viewer: resolving trace names to
 * variables, derived quantities of complex data (dB, phase...), cached
 * series with their min/max pyramids, and cursor interpolation.
 *
 * Pure module (no DOM).
 */
import type { WaveDataset, WaveVariable } from "../model/wave";
import { unitForVar } from "../util/units";
import { MinMaxPyramid, lowerBound, upperBound } from "./decimate";
import { compileExpr, evalExpr, type CompiledExpr } from "./expr";
import { plotDefs, wavePrefs } from "./prefs";

/**
 * How complex (AC) data is shown in a pane: Bode (magnitude and phase or
 * group delay against frequency), Nyquist (imaginary against real part) or
 * Cartesian (real and imaginary parts against frequency).
 */
export type ComplexMode = "bode" | "reim" | "nyquist";

/** What is extracted from a (possibly complex) variable. */
export type Quantity = "re" | "im" | "db" | "phase" | "mag" | "phaseU" | "gd";

export function dB(re: number, im: number): number {
  return 20 * Math.log10(Math.hypot(re, im));
}

/** Phase in degrees, (-180, 180]. */
export function phaseDeg(re: number, im: number): number {
  return (Math.atan2(im, re) * 180) / Math.PI;
}

/** Remove ±360° jumps from a phase series (degrees), in place order. */
export function unwrapDeg(p: Float64Array): Float64Array {
  const out = new Float64Array(p.length);
  let off = 0;
  for (let i = 0; i < p.length; i++) {
    if (i > 0 && Number.isFinite(p[i]) && Number.isFinite(p[i - 1])) {
      const d = p[i] + off - out[i - 1];
      if (d > 180) off -= 360 * Math.round(d / 360);
      else if (d < -180) off += 360 * Math.round(-d / 360);
    }
    out[i] = p[i] + off;
  }
  return out;
}

/**
 * Group delay −dφ/dω (s) from an unwrapped phase in degrees against
 * frequency in Hz (central differences, one-sided at the ends).
 */
export function groupDelay(f: ArrayLike<number>, phDeg: ArrayLike<number>): Float64Array {
  const n = f.length;
  const out = new Float64Array(n);
  if (n < 2) return out;
  for (let i = 0; i < n; i++) {
    const a = i === 0 ? 0 : i - 1;
    const b = i === n - 1 ? n - 1 : i + 1;
    const df = f[b] - f[a];
    out[i] = df === 0 ? NaN : -(phDeg[b] - phDeg[a]) / (360 * df);
  }
  return out;
}

/**
 * `interpAt(f, groupDelay(f, unwrapDeg(phase)), fv, logX)` without the
 * whole-sweep arrays: only the few points around `fv` are read, so a cursor
 * readout stays O(log n) on million-point sweeps. Same results: unwrapping
 * only depends on the step between neighbours.
 */
export function groupDelayAt(f: ArrayLike<number>, re: ArrayLike<number>, im: ArrayLike<number> | undefined, fv: number, logX: boolean): number {
  const n = f.length;
  if (n === 0) return NaN;
  if (n === 1) return 0;
  const step = (k: number) => {
    let d = phaseDeg(re[k + 1], im ? im[k + 1] : 0) - phaseDeg(re[k], im ? im[k] : 0);
    if (d > 180) d -= 360 * Math.round(d / 360);
    else if (d < -180) d += 360 * Math.round(-d / 360);
    return d;
  };
  const at = (i: number) => {
    const a = i === 0 ? 0 : i - 1;
    const b = i === n - 1 ? n - 1 : i + 1;
    const df = f[b] - f[a];
    if (df === 0) return NaN;
    let dp = 0;
    for (let k = a; k < b; k++) dp += step(k);
    return -dp / (360 * df);
  };
  if (fv <= f[0]) return at(0);
  if (fv >= f[n - 1]) return at(n - 1);
  const i = lowerBound(f, fv);
  if (f[i] === fv) return at(i);
  const x0 = f[i - 1];
  const x1 = f[i];
  let t: number;
  if (logX && x0 > 0 && x1 > 0 && fv > 0) t = (Math.log10(fv) - Math.log10(x0)) / (Math.log10(x1) - Math.log10(x0));
  else t = (fv - x0) / (x1 - x0);
  if (!Number.isFinite(t)) return at(i);
  const y0 = at(i - 1);
  return y0 + (at(i) - y0) * t;
}

/** Unit of a quantity of a variable (dB and ° for magnitude/phase). */
export function quantityUnit(v: WaveVariable, q: Quantity): string {
  if (q === "db") return "dB";
  if (q === "phase" || q === "phaseU") return "°";
  if (q === "gd") return "s";
  return derivedUnits.get(v) ?? unitForVar(v.name, v.kind);
}

/** The axis (independent) variable's unit. */
export function axisUnit(ds: WaveDataset): string {
  const v = ds.variables[0];
  return v ? unitForVar(v.name, v.kind) : "";
}

// ---------------------------------------------------------------- trace names

/**
 * Expression traces are evaluated once per dataset and appended to it as
 * derived variables (after the file's own variables), so everything keyed by
 * variable index (series cache, cursors, autoscale, legends) works unchanged.
 */
interface DerivedInfo {
  /** Number of variables that came from the file; derived ones follow. */
  fileCount: number;
  /** Normalized expression → variable index. */
  byKey: Map<string, number>;
  /** Normalized expression → error message. */
  failed: Map<string, string>;
}

const derivedInfo = new WeakMap<WaveDataset, DerivedInfo>();
const derivedUnits = new WeakMap<WaveVariable, string>();

function info(ds: WaveDataset): DerivedInfo {
  let d = derivedInfo.get(ds);
  if (!d) {
    d = { fileCount: ds.variables.length, byKey: new Map(), failed: new Map() };
    derivedInfo.set(ds, d);
  }
  return d;
}

/** Memo key: the normalized text plus the options that change its value (angle unit, plot.defs). */
const exprKey = (s: string) => {
  const p = wavePrefs.get();
  return `${s.replace(/\s+/g, "").toLowerCase()}${p.radians ? "" : "|deg"}${p.plotDefs.trim() ? `|defs:${p.plotDefs.length}:${hashText(p.plotDefs)}` : ""}`;
};

function hashText(s: string): number {
  let h = 0;
  for (let i = 0; i < s.length; i++) h = (Math.imul(h, 31) + s.charCodeAt(i)) | 0;
  return h >>> 0;
}

/** Variables not yet loaded (lazy datasets); see `WaveDataset.lazy`. */
export function isLoaded(ds: WaveDataset, idx: number): boolean {
  return !ds.lazy || ds.lazy.loaded.has(idx);
}

/** The dataset's own variables (axis first), without derived expression variables. */
export function fileVariables(ds: WaveDataset): WaveVariable[] {
  const n = derivedInfo.get(ds)?.fileCount ?? ds.variables.length;
  return n === ds.variables.length ? ds.variables : ds.variables.slice(0, n);
}

/** True if variable `idx` was computed from an expression. */
export function isDerived(ds: WaveDataset, idx: number): boolean {
  const n = derivedInfo.get(ds)?.fileCount;
  return n !== undefined && idx >= n;
}

/** Plain (case-insensitive) variable name or bare node name → index, ignoring expressions. */
function findPlain(ds: WaveDataset, want: string): number | null {
  const count = derivedInfo.get(ds)?.fileCount ?? ds.variables.length;
  for (let i = 1; i < count; i++) if (ds.variables[i].name.toLowerCase() === want) return i;
  // Bare node name → V(node)
  if (!want.includes("(")) {
    const v = `v(${want})`;
    for (let i = 1; i < count; i++) if (ds.variables[i].name.toLowerCase() === v) return i;
  }
  return null;
}

/** Cached outcome for `text` (index or error), or undefined if not seen yet. */
function lookup(ds: WaveDataset, text: string): { index: number } | { error: string } | undefined {
  if (!text) return { error: "Empty trace name" };
  const plain = findPlain(ds, text.toLowerCase());
  if (plain !== null) return { index: plain };
  const d = derivedInfo.get(ds);
  const key = exprKey(text);
  const hit = d?.byKey.get(key);
  if (hit !== undefined) return { index: hit };
  const error = d?.failed.get(key);
  return error === undefined ? undefined : { error };
}

function compileTrace(ds: WaveDataset, text: string): CompiledExpr | string {
  try {
    const c = compileExpr(text, fileVariables(ds), { complex: ds.complex, radians: wavePrefs.get().radians, defs: plotDefs().defs });
    return c.single === 0 ? `${ds.variables[0].name} is the x axis` : c;
  } catch (e) {
    return e instanceof Error ? e.message : String(e);
  }
}

/**
 * File variables an expression (or plain name) reads, for lazy loading; an
 * empty list when it doesn't compile.
 */
export function traceUses(ds: WaveDataset, name: string): number[] {
  const text = name.trim();
  const plain = findPlain(ds, text.toLowerCase());
  if (plain !== null) return isDerived(ds, plain) ? [] : [plain];
  const c = compileTrace(ds, text);
  return typeof c === "string" ? [] : c.uses.filter((i) => i > 0);
}

/**
 * Resolve a trace name to a variable index: a plain variable (case-insensitive),
 * a bare node name (`out` → V(out)), or an expression (`V(a,b)`, `V(n1)*I(R1)`,
 * `db(V(out)/V(in))`; see expr.ts), which is evaluated on every run and
 * appended to `ds` as a derived variable (memoized per normalized text).
 */
export function resolveTraceChecked(ds: WaveDataset, name: string): { index: number } | { error: string } {
  const text = name.trim();
  const known = lookup(ds, text);
  if (known) return known;
  const di = info(ds);
  const key = exprKey(text);
  const c = compileTrace(ds, text);
  if (typeof c === "string") {
    di.failed.set(key, c);
    return { error: c };
  }
  if (c.single !== undefined) {
    di.byKey.set(key, c.single);
    return { index: c.single };
  }
  const missing = c.uses.filter((i) => !isLoaded(ds, i));
  // Not memoized: it works once the data is loaded.
  if (missing.length) return { error: `Loading ${missing.map((i) => ds.variables[i].name).join(", ")}…` };
  const index = ds.variables.length;
  const v: WaveVariable = { name: text, kind: c.kind };
  derivedUnits.set(v, c.unit);
  let vals: { re: Float64Array; im?: Float64Array }[];
  try {
    vals = ds.runs.map((run) => evalExpr(c, run, ds.runs));
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e);
    di.failed.set(key, msg);
    return { error: msg };
  }
  for (const [r, run] of ds.runs.entries()) {
    const val = vals[r];
    run.re = [...run.re, val.re];
    if (run.im) run.im = [...run.im, val.im ?? new Float64Array(val.re.length)];
  }
  ds.variables = [...ds.variables, v];
  di.byKey.set(key, index);
  return { index };
}

/** Variable index of a trace name or expression (see `resolveTraceChecked`), or null. */
export function resolveTrace(ds: WaveDataset, name: string): number | null {
  const r = resolveTraceChecked(ds, name);
  return "index" in r ? r.index : null;
}

/**
 * Why `name` can't be plotted, or null if it can. Validates expressions
 * without evaluating them or adding anything to the dataset, so it is cheap
 * enough to call while the user types.
 */
export function traceError(ds: WaveDataset, name: string): string | null {
  const text = name.trim();
  const known = lookup(ds, text);
  if (known) return "error" in known ? known.error : null;
  const c = compileTrace(ds, text);
  return typeof c === "string" ? c : null;
}

const INPUT_NODES = new Set(["in", "vin", "inp", "inn", "input", "vcc", "vdd", "vee", "vss", "vp", "vn", "v+", "v-", "supply", "vsup"]);

/**
 * What to plot when a dataset is opened with no saved traces: V(out) if it
 * exists, else the first voltage that doesn't look like an input or supply
 * node, else the first voltage, else the first non-axis variable.
 */
export function defaultTraces(ds: WaveDataset): string[] {
  const vars = fileVariables(ds).slice(1);
  if (vars.length === 0) return [];
  const out = vars.find((v) => v.name.toLowerCase() === "v(out)");
  if (out) return [out.name];
  const volts = vars.filter((v) => v.kind === "voltage" || /^V\(/i.test(v.name));
  const node = (v: WaveVariable) => v.name.replace(/^V\((.*)\)$/i, "$1").toLowerCase();
  const pick = volts.find((v) => !INPUT_NODES.has(node(v)) && !node(v).includes(",")) ?? volts[0] ?? vars[0];
  return [pick.name];
}

/** Nets the netlister named itself (N001, n012): never "labelled". */
const AUTO_NET = /^n\d+$/i;

/**
 * True when variable `idx` holds the same value at every point of every
 * run (a supply rail such as VCC): plotting it beside the signals only
 * squashes their scale. False when the data isn't loaded yet.
 */
function isFlat(ds: WaveDataset, idx: number): boolean {
  if (!isLoaded(ds, idx) || ds.runs.length === 0) return false;
  let first: number | null = null;
  for (const run of ds.runs) {
    const re = run.re[idx];
    const im = run.im?.[idx];
    if (!re || re.length === 0) return false;
    first ??= re[0];
    const tol = 1e-9 * Math.max(1, Math.abs(first));
    for (let i = 0; i < re.length; i++) if (Math.abs(re[i] - first) > tol || (im && Math.abs(im[i] - im[0]) > tol)) return false;
  }
  return true;
}

/**
 * Nets the user labelled, for the optional "plot labelled nets" auto-plot,
 * at most `max`, without ground, differential pairs, subcircuit-internal
 * nodes and constant rails (VCC).
 *
 * `labels`: the net names of the schematic's labels (FLAG records), when
 * the results come from a schematic: exactly those nets are plotted, in
 * label order, whatever they're called (a label named N1 counts). Without
 * a schematic (a netlist or a .raw opened alone) there are no labels to
 * read, so a node counts as labelled when its name isn't generated: not
 * N###-style and not purely numeric (netlist nodes 1, 2, 3).
 */
export function labelledTraces(ds: WaveDataset, max = 6, labels?: readonly string[] | null): string[] {
  const vars = fileVariables(ds);
  const usable = (net: string) => !!net && net !== "0" && !net.includes(",") && !net.includes(":") && !net.includes("§");
  const out: string[] = [];
  const push = (i: number) => {
    if (out.length >= max || isFlat(ds, i) || out.includes(vars[i].name)) return;
    out.push(vars[i].name);
  };
  if (labels) {
    for (const label of labels) {
      const want = `v(${label.toLowerCase()})`;
      if (!usable(label)) continue;
      const i = vars.findIndex((v, k) => k > 0 && v.name.toLowerCase() === want);
      if (i > 0) push(i);
    }
    return out;
  }
  vars.forEach((v, i) => {
    if (i === 0 || !(v.kind === "voltage" || /^V\(/i.test(v.name))) return;
    const m = /^V\(([^)]*)\)$/i.exec(v.name);
    if (!m || !usable(m[1]) || AUTO_NET.test(m[1]) || /^\d+$/.test(m[1])) return;
    push(i);
  });
  return out;
}

// ---------------------------------------------------------------- series cache

export interface Series {
  /** Non-decreasing abscissa (if `monotonic`). */
  x: Float64Array;
  y: Float64Array;
  monotonic: boolean;
  /** Finite min/max of y (Infinity/-Infinity if none). */
  ymin: number;
  ymax: number;
  pyramid(): MinMaxPyramid;
}

interface RunAxis {
  x: Float64Array;
  /** null = data used as-is; otherwise the arrays were reversed. */
  reversed: boolean;
  monotonic: boolean;
}

function analyzeAxis(x: Float64Array): RunAxis {
  let inc = true;
  let dec = true;
  for (let i = 1; i < x.length && (inc || dec); i++) {
    if (x[i] < x[i - 1]) inc = false;
    if (x[i] > x[i - 1]) dec = false;
  }
  if (inc) return { x, reversed: false, monotonic: true };
  if (dec) return { x: x.slice().reverse(), reversed: true, monotonic: true };
  return { x, reversed: false, monotonic: false };
}

function finiteMinMax(y: Float64Array): [number, number] {
  let mn = Infinity;
  let mx = -Infinity;
  for (let i = 0; i < y.length; i++) {
    const v = y[i];
    if (v < mn) mn = v;
    if (v > mx) mx = v;
  }
  return [mn, mx];
}

/** What a pane's horizontal axis shows. */
export type XSource =
  | { kind: "axis" }
  /** Parametric plot (quantity plotted) or Nyquist: another variable's quantity. */
  | { kind: "var"; varIdx: number; q: Quantity }
  /** Eye diagram: time folded modulo `period × periods`, shifted by `delay`, after `start`. */
  | { kind: "eye"; period: number; delay: number; periods: number; start: number };

function xsKey(xs: XSource): string {
  if (xs.kind === "axis") return "";
  if (xs.kind === "var") return `x${xs.varIdx}${xs.q}`;
  return `eye${xs.period},${xs.delay},${xs.periods},${xs.start}`;
}

/** Smallest positive finite value of a series in `[xmin, xmax]` (log axes). */
export function positiveMin(s: Series, xmin = -Infinity, xmax = Infinity): number {
  let m = Infinity;
  for (let i = 0; i < s.x.length; i++) {
    const xv = s.x[i];
    if (xv < xmin || xv > xmax) continue;
    const v = s.y[i];
    if (v > 0 && v < m) m = v;
  }
  return m;
}

/** Caches per-run axes and derived series of one dataset. */
/** One point of a plain quantity of complex (or real) data. */
function quantityAt(re: ArrayLike<number>, im: ArrayLike<number> | undefined, q: "re" | "im" | "db" | "mag" | "phase", i: number): number {
  const b = im ? im[i] : 0;
  return q === "re" ? re[i] : q === "im" ? b : q === "db" ? dB(re[i], b) : q === "mag" ? Math.hypot(re[i], b) : phaseDeg(re[i], b);
}

/** Fill `y[from..]` with a quantity of complex (or real) data. */
function fillQuantity(y: Float64Array, re: ArrayLike<number>, im: ArrayLike<number> | undefined, q: "db" | "mag" | "phase", from: number): Float64Array {
  if (q === "db") for (let i = from; i < y.length; i++) y[i] = dB(re[i], im ? im[i] : 0);
  else if (q === "mag") for (let i = from; i < y.length; i++) y[i] = Math.hypot(re[i], im ? im[i] : 0);
  else for (let i = from; i < y.length; i++) y[i] = phaseDeg(re[i], im ? im[i] : 0);
  return y;
}

function makeSeries(ax: RunAxis, y: Float64Array, ymin: number, ymax: number): Series {
  let pyr: MinMaxPyramid | null = null;
  return { x: ax.x, y, monotonic: ax.monotonic, ymin, ymax, pyramid: () => (pyr ??= new MinMaxPyramid(y)) };
}

export class SeriesCache {
  private axes = new Map<number, RunAxis>();
  private series = new Map<string, Series>();

  constructor(readonly ds: WaveDataset) {}

  /**
   * Reuse another cache's axes and series for runs whose data didn't change
   * (marching updates of stepped runs: finished runs keep their pyramids).
   */
  adopt(old: SeriesCache, runs: Set<number>): void {
    for (const [r, a] of old.axes) if (runs.has(r)) this.axes.set(r, a);
    for (const [k, s] of old.series) {
      const r = Number(k.slice(0, k.indexOf("|")));
      if (runs.has(r)) this.series.set(k, s);
    }
  }

  runAxis(run: number): RunAxis {
    let a = this.axes.get(run);
    if (!a) {
      a = analyzeAxis(this.ds.runs[run].re[0]);
      this.axes.set(run, a);
    }
    return a;
  }

  get(run: number, varIdx: number, q: Quantity): Series {
    const key = `${run}|${varIdx}|${q}`;
    let s = this.series.get(key);
    if (s) return s;
    const r = this.ds.runs[run];
    const ax = this.runAxis(run);
    const re = r.re[varIdx];
    const im = r.im?.[varIdx];
    if (!re || re.length !== r.re[0].length) {
      // Not loaded yet (lazy datasets): nothing to draw, and not cached.
      const empty = new Float64Array(0);
      return { x: empty, y: empty, monotonic: true, ymin: Infinity, ymax: -Infinity, pyramid: () => new MinMaxPyramid(empty) };
    }
    let y: Float64Array;
    switch (q) {
      case "phaseU":
        y = unwrapDeg(this.raw(run, varIdx, "phase"));
        break;
      case "gd":
        y = groupDelay(r.re[0], unwrapDeg(this.raw(run, varIdx, "phase")));
        break;
      case "re":
        y = re;
        break;
      case "im":
        y = im ?? new Float64Array(re.length);
        break;
      case "db":
      case "mag":
      case "phase":
        y = fillQuantity(new Float64Array(re.length), re, im, q, 0);
        break;
    }
    if (ax.reversed) y = y.slice().reverse();
    const [ymin, ymax] = finiteMinMax(y);
    s = makeSeries(ax, y, ymin, ymax);
    this.series.set(key, s);
    return s;
  }

  /**
   * Marching updates of a growing run: series of runs in `runs` that only
   * gained points since `old` (same leading points) are extended by
   * computing just the new tail, instead of converting the whole run again
   * on every update. Anything else is left to be computed on demand.
   */
  grow(old: SeriesCache, runs: Set<number>): void {
    for (const r of runs) {
      const oa = old.axes.get(r);
      const run = this.ds.runs[r];
      if (!oa || oa.reversed || !oa.monotonic || !run) continue;
      const x = run.re[0];
      const m = oa.x.length;
      const n = x.length;
      if (m === 0 || n <= m || x[0] !== oa.x[0] || x[m - 1] !== oa.x[m - 1]) continue;
      let inc = true;
      for (let i = m; i < n && inc; i++) if (x[i] < x[i - 1]) inc = false;
      if (!inc) continue;
      const ax: RunAxis = { x, reversed: false, monotonic: true };
      this.axes.set(r, ax);
      for (const [k, os] of old.series) {
        const [kr, kv, q, extra] = k.split("|");
        if (Number(kr) !== r || extra !== undefined || os.y.length !== m) continue;
        if (q !== "re" && q !== "im" && q !== "db" && q !== "mag" && q !== "phase") continue;
        const v = Number(kv);
        const re = run.re[v];
        const im = run.im?.[v];
        // The leading points must be the ones already converted.
        if (!re || re.length !== n || !Object.is(quantityAt(re, im, q, 0), os.y[0]) || !Object.is(quantityAt(re, im, q, m - 1), os.y[m - 1])) continue;
        let y: Float64Array;
        if (q === "re") y = re;
        else if (q === "im") y = im ?? new Float64Array(n);
        else {
          y = new Float64Array(n);
          y.set(os.y);
          fillQuantity(y, re, im, q, m);
        }
        const [tmin, tmax] = finiteMinMax(y.subarray(m));
        this.series.set(k, makeSeries(ax, y, Math.min(os.ymin, tmin), Math.max(os.ymax, tmax)));
      }
    }
  }

  /** A quantity in the file's point order (not reversed). */
  private raw(run: number, varIdx: number, q: "phase"): Float64Array {
    const r = this.ds.runs[run];
    const re = r.re[varIdx];
    const im = r.im?.[varIdx];
    const y = new Float64Array(re.length);
    if (q === "phase") for (let i = 0; i < y.length; i++) y[i] = phaseDeg(re[i], im ? im[i] : 0);
    return y;
  }

  /**
   * A series plotted against something other than the dataset axis: another
   * variable's quantity (parametric X, Nyquist) or folded time (eye diagram).
   * Points stay in time order; `monotonic` is set only when x never decreases.
   * Eye diagrams get NaN breaks where the time axis wraps.
   */
  getXY(run: number, xs: XSource, varIdx: number, q: Quantity): Series {
    if (xs.kind === "axis") return this.get(run, varIdx, q);
    const key = `${run}|${varIdx}|${q}|${xsKey(xs)}`;
    let s = this.series.get(key);
    if (s) return s;
    const ys = this.get(run, varIdx, q);
    let x: Float64Array;
    let y: Float64Array;
    if (xs.kind === "var") {
      x = this.get(run, xs.varIdx, xs.q).y;
      y = ys.y;
      if (x.length !== y.length) {
        x = new Float64Array(0);
        y = x;
      }
    } else {
      const t = ys.x;
      const span = xs.period * Math.max(1, xs.periods);
      const xo: number[] = [];
      const yo: number[] = [];
      let prev = Infinity;
      for (let i = 0; i < t.length; i++) {
        if (t[i] < xs.start) continue;
        let u = (t[i] - xs.start - xs.delay) % span;
        if (u < 0) u += span;
        if (u < prev && xo.length) {
          // Wrap: finish the sweep at the right edge, break, restart at the left.
          const tPrev = t[i - 1];
          const yPrev = ys.y[i - 1];
          const tEdge = tPrev + (span - prev);
          const f = t[i] === tPrev ? 0 : (tEdge - tPrev) / (t[i] - tPrev);
          const yEdge = yPrev + (ys.y[i] - yPrev) * f;
          xo.push(span, NaN, 0);
          yo.push(yEdge, NaN, yEdge);
        }
        xo.push(u);
        yo.push(ys.y[i]);
        prev = u;
      }
      x = new Float64Array(xo);
      y = new Float64Array(yo);
    }
    let mono = true;
    for (let i = 1; i < x.length && mono; i++) if (x[i] < x[i - 1]) mono = false;
    const [ymin, ymax] = finiteMinMax(y);
    let pyr: MinMaxPyramid | null = null;
    const yy = y;
    s = { x, y: yy, monotonic: mono && xs.kind === "var", ymin, ymax, pyramid: () => (pyr ??= new MinMaxPyramid(yy)) };
    this.series.set(key, s);
    return s;
  }

  /** Full x extent over the given runs. */
  xExtent(runs: number[]): { min: number; max: number } {
    let mn = Infinity;
    let mx = -Infinity;
    for (const r of runs) {
      const ax = this.runAxis(r);
      const x = ax.x;
      if (x.length === 0) continue;
      if (ax.monotonic) {
        mn = Math.min(mn, x[0]);
        mx = Math.max(mx, x[x.length - 1]);
      } else {
        const [a, b] = finiteMinMax(x);
        mn = Math.min(mn, a);
        mx = Math.max(mx, b);
      }
    }
    return { min: mn, max: mx };
  }
}

/** Min/max of a series inside `[xmin, xmax]` (uses the pyramid when monotonic). */
export function seriesRangeIn(s: Series, xmin: number, xmax: number): [number, number] {
  if (!s.monotonic) {
    let mn = Infinity;
    let mx = -Infinity;
    for (let i = 0; i < s.x.length; i++) {
      const xv = s.x[i];
      if (xv < xmin || xv > xmax) continue;
      const v = s.y[i];
      if (v < mn) mn = v;
      if (v > mx) mx = v;
    }
    return [mn, mx];
  }
  const i0 = lowerBound(s.x, xmin);
  const i1 = upperBound(s.x, xmax);
  const r = s.pyramid().range(i0, i1);
  // Include the interpolated values at the edges so a zoomed-in view between samples is not empty.
  const a = interpAt(s.x, s.y, xmin, false);
  const b = interpAt(s.x, s.y, xmax, false);
  for (const v of [a, b]) {
    if (v < r[0]) r[0] = v;
    if (v > r[1]) r[1] = v;
  }
  return r;
}

/**
 * Linear interpolation of `y` at `xv` (x non-decreasing). Clamps outside the
 * data. With `logX`, interpolates in log10(x) (straight lines on a log axis).
 */
export function interpAt(x: ArrayLike<number>, y: ArrayLike<number>, xv: number, logX: boolean): number {
  const n = x.length;
  if (n === 0) return NaN;
  if (xv <= x[0]) return y[0];
  if (xv >= x[n - 1]) return y[n - 1];
  const i = lowerBound(x, xv);
  if (x[i] === xv) return y[i];
  const x0 = x[i - 1];
  const x1 = x[i];
  let t: number;
  if (logX && x0 > 0 && x1 > 0 && xv > 0) t = (Math.log10(xv) - Math.log10(x0)) / (Math.log10(x1) - Math.log10(x0));
  else t = (xv - x0) / (x1 - x0);
  if (!Number.isFinite(t)) return y[i];
  return y[i - 1] + (y[i] - y[i - 1]) * t;
}

/** Index of the sample nearest to `xv` (x non-decreasing). */
export function nearestIndex(x: ArrayLike<number>, xv: number): number {
  const n = x.length;
  if (n === 0) return -1;
  const i = lowerBound(x, xv);
  if (i <= 0) return 0;
  if (i >= n) return n - 1;
  return xv - x[i - 1] <= x[i] - xv ? i - 1 : i;
}

/** Human label of a `.step` run, e.g. `r=1k temp=27`. */
export function runLabel(params: [string, number][], index: number): string {
  if (params.length === 0) return `Run ${index + 1}`;
  return params.map(([k, v]) => `${k}=${fmtParam(v)}`).join(" ");
}

function fmtParam(v: number): string {
  if (v === 0) return "0";
  const a = Math.abs(v);
  const prefixes: [number, string][] = [
    [1e12, "T"],
    [1e9, "G"],
    [1e6, "Meg"],
    [1e3, "k"],
    [1, ""],
    [1e-3, "m"],
    [1e-6, "µ"],
    [1e-9, "n"],
    [1e-12, "p"],
    [1e-15, "f"],
  ];
  for (const [s, p] of prefixes) {
    if (a >= s * 0.9999999) {
      const n = Number((v / s).toPrecision(6));
      return `${n}${p}`;
    }
  }
  return String(v);
}

const ANALYSIS_NAMES: Record<string, string> = {
  tran: "Transient",
  ac: "AC (small signal)",
  dc: "DC sweep",
  noise: "Noise",
  op: "Operating point",
  tf: "Transfer function",
};

/**
 * What a dataset is, for the Properties panel: "Transient", "AC (small
 * signal)", or for an FFT result "FFT (spectrum of a transient)" (its
 * `analysis` is "ac" only because the spectrum is complex data over frequency).
 */
export function describeAnalysis(ds: WaveDataset): string {
  if (ds.meta.Plotname === "FFT") return "FFT (spectrum of a transient)";
  return ANALYSIS_NAMES[ds.analysis] ?? ds.analysis;
}
