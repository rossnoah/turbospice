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

/** How complex (AC) data is shown in a pane. */
export type ComplexMode = "bode" | "linear" | "reim";

/** What is extracted from a (possibly complex) variable. */
export type Quantity = "re" | "im" | "db" | "phase" | "mag";

export function dB(re: number, im: number): number {
  return 20 * Math.log10(Math.hypot(re, im));
}

/** Phase in degrees, (-180, 180]. */
export function phaseDeg(re: number, im: number): number {
  return (Math.atan2(im, re) * 180) / Math.PI;
}

/** Unit of a quantity of a variable (dB and ° for magnitude/phase). */
export function quantityUnit(v: WaveVariable, q: Quantity): string {
  if (q === "db") return "dB";
  if (q === "phase") return "°";
  return unitForVar(v.name, v.kind);
}

/** The axis (independent) variable's unit. */
export function axisUnit(ds: WaveDataset): string {
  const v = ds.variables[0];
  return v ? unitForVar(v.name, v.kind) : "";
}

// ---------------------------------------------------------------- trace names

/**
 * Hook for waveform expressions. Today a trace is a plain variable name
 * (case-insensitive). TODO(expressions): evaluate arithmetic like
 * `V(out)-V(in)` or `I(R1)*V(n1)` with the tspice-expr evaluator and return a
 * computed variable instead of `null`.
 */
export function resolveTrace(ds: WaveDataset, name: string): number | null {
  const want = name.trim().toLowerCase();
  if (!want) return null;
  for (let i = 1; i < ds.variables.length; i++) if (ds.variables[i].name.toLowerCase() === want) return i;
  // Bare node name → V(node)
  if (!want.includes("(")) {
    const v = `v(${want})`;
    for (let i = 1; i < ds.variables.length; i++) if (ds.variables[i].name.toLowerCase() === v) return i;
  }
  return null;
}

const INPUT_NODES = new Set(["in", "vin", "inp", "inn", "input", "vcc", "vdd", "vee", "vss", "vp", "vn", "v+", "v-", "supply", "vsup"]);

/**
 * What to plot when a dataset is opened with no saved traces: V(out) if it
 * exists, else the first voltage that doesn't look like an input or supply
 * node, else the first voltage, else the first non-axis variable.
 */
export function defaultTraces(ds: WaveDataset): string[] {
  const vars = ds.variables.slice(1);
  if (vars.length === 0) return [];
  const out = vars.find((v) => v.name.toLowerCase() === "v(out)");
  if (out) return [out.name];
  const volts = vars.filter((v) => v.kind === "voltage" || /^V\(/i.test(v.name));
  const node = (v: WaveVariable) => v.name.replace(/^V\((.*)\)$/i, "$1").toLowerCase();
  const pick = volts.find((v) => !INPUT_NODES.has(node(v)) && !node(v).includes(",")) ?? volts[0] ?? vars[0];
  return [pick.name];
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

/** Caches per-run axes and derived series of one dataset. */
export class SeriesCache {
  private axes = new Map<number, RunAxis>();
  private series = new Map<string, Series>();

  constructor(readonly ds: WaveDataset) {}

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
    let y: Float64Array;
    switch (q) {
      case "re":
        y = re;
        break;
      case "im":
        y = im ?? new Float64Array(re.length);
        break;
      case "db":
        y = new Float64Array(re.length);
        for (let i = 0; i < y.length; i++) y[i] = dB(re[i], im ? im[i] : 0);
        break;
      case "mag":
        y = new Float64Array(re.length);
        for (let i = 0; i < y.length; i++) y[i] = Math.hypot(re[i], im ? im[i] : 0);
        break;
      case "phase":
        y = new Float64Array(re.length);
        for (let i = 0; i < y.length; i++) y[i] = phaseDeg(re[i], im ? im[i] : 0);
        break;
    }
    if (ax.reversed) y = y.slice().reverse();
    const [ymin, ymax] = finiteMinMax(y);
    let pyr: MinMaxPyramid | null = null;
    const yy = y;
    s = {
      x: ax.x,
      y: yy,
      monotonic: ax.monotonic,
      ymin,
      ymax,
      pyramid: () => (pyr ??= new MinMaxPyramid(yy)),
    };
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
