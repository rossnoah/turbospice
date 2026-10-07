/**
 * Ctrl+click integration of a trace over the visible range: average and RMS
 * (transient, DC), −3 dB and power bandwidth (AC), total RMS noise (noise).
 *
 * The integrals use exactly the rule `.meas AVG/RMS` uses in tspice-wave
 * (crates/tspice-wave/src/meas/mod.rs): the range's end points plus the
 * samples inside, each interval split into `m` sub-intervals (100 below 1000
 * points, else 10) evaluated at their midpoints, with expressions evaluated
 * on the linearly interpolated traces. integrate.test.ts checks the results
 * against tests/data/integrate_golden.json, written by the Rust side.
 *
 * Pure module (no DOM).
 */
import type { WaveDataset, WaveRun } from "../model/wave";
import { compileExpr, evalExpr, type CompiledExpr } from "./expr";
import { fileVariables, isDerived, quantityUnit, resolveTrace, runLabel } from "./data";
import { plotDefs, wavePrefs } from "./prefs";

export interface IntegrateRow {
  run: number;
  label: string | null;
  /** Mean over the interval (real data; power traces: average dissipation). */
  avg?: number;
  /** RMS over the interval (V and A only). */
  rms?: number;
  /** AC: peak magnitude, its frequency, −3 dB band edges and widths. */
  peak?: number;
  peakAt?: number;
  bwLo?: number | null;
  bwHi?: number | null;
  bw3?: number | null;
  /** AC: equivalent noise (power) bandwidth, ∫|H|²df / |H|²max. */
  bwPower?: number;
  /** Noise: total RMS noise, √∫v²df. */
  total?: number;
}

export interface IntegrateResult {
  trace: string;
  unit: string;
  kind: "real" | "ac" | "noise";
  from: number;
  to: number;
  rows: IntegrateRow[];
}

/** Sub-intervals per data interval (as `.meas`). */
export function subdivisions(nPoints: number): number {
  return nPoints < 1000 ? 100 : 10;
}

/** Linear interpolation on an ascending (or descending) axis, ends held — as tspice-wave `value_at`. */
function lerp(x: ArrayLike<number>, y: ArrayLike<number>, xq: number): number {
  const n = x.length;
  if (n === 1) return y[0];
  const asc = x[n - 1] >= x[0];
  let lo = 0;
  let hi = n - 1;
  // Segment [i, i+1] with x[i] <= xq < x[i+1] (clamped to the ends).
  while (hi - lo > 1) {
    const mid = (lo + hi) >> 1;
    if (asc ? x[mid] <= xq : x[mid] >= xq) lo = mid;
    else hi = mid;
  }
  const x0 = x[lo];
  const x1 = x[hi];
  const t = x1 === x0 ? 0 : Math.min(1, Math.max(0, (xq - x0) / (x1 - x0)));
  return y[lo] + (y[hi] - y[lo]) * t;
}

/** The range's abscissas: end points plus the samples strictly inside, ascending. */
function rangePoints(ax: ArrayLike<number>, a: number, b: number): number[] {
  const n = ax.length;
  const xmin = Math.min(ax[0], ax[n - 1]);
  const xmax = Math.max(ax[0], ax[n - 1]);
  const lo = Math.max(Math.min(a, b), xmin);
  const hi = Math.min(Math.max(a, b), xmax);
  const px = [lo];
  const inner: number[] = [];
  for (let i = 0; i < n; i++) if (ax[i] > lo && ax[i] < hi) inner.push(ax[i]);
  if (ax[n - 1] < ax[0]) inner.reverse();
  px.push(...inner);
  if (hi > lo) px.push(hi);
  return px;
}

interface Sums {
  /** ∫ re(v) dx and ∫ im(v) dx. */
  integ: number;
  integIm: number;
  /** ∫ |v|² dx. */
  integSq: number;
  span: number;
  /** Values at the range points (for the degenerate empty range). */
  first: number;
}

/**
 * Integrate a trace in one run with the `.meas` rule. `value(xs)` returns the
 * (complex) values at abscissas `xs`.
 */
function integrateRun(ax: ArrayLike<number>, a: number, b: number, value: (xs: Float64Array) => { re: Float64Array; im?: Float64Array }): Sums {
  const px = rangePoints(ax, a, b);
  const m = subdivisions(px.length);
  let integ = 0;
  let integIm = 0;
  let integSq = 0;
  const first = value(new Float64Array([px[0]])).re[0];
  const CHUNK = 4096;
  const per = Math.max(1, Math.floor(CHUNK / m));
  for (let i0 = 1; i0 < px.length; i0 += per) {
    const i1 = Math.min(px.length, i0 + per);
    const xs = new Float64Array((i1 - i0) * m);
    const ws = new Float64Array((i1 - i0) * m);
    let k = 0;
    for (let i = i0; i < i1; i++) {
      const w = (px[i] - px[i - 1]) / m;
      for (let j = 0; j < m; j++) {
        xs[k] = px[i - 1] + ((px[i] - px[i - 1]) * (j + 0.5)) / m;
        ws[k] = w;
        k++;
      }
    }
    const v = value(xs);
    for (let j = 0; j < xs.length; j++) {
      const re = v.re[j];
      const im = v.im ? v.im[j] : 0;
      integ += re * ws[j];
      integIm += im * ws[j];
      integSq += (re * re + im * im) * ws[j];
    }
  }
  return { integ, integIm, integSq, span: px[px.length - 1] - px[0], first };
}

/**
 * Values of a trace at arbitrary abscissas: plain variables are interpolated;
 * expressions are evaluated on the interpolated variables they read.
 */
function sampler(ds: WaveDataset, run: WaveRun, idx: number, compiled: CompiledExpr | null): (xs: Float64Array) => { re: Float64Array; im?: Float64Array } {
  const ax = run.re[0];
  const interp = (col: Float64Array, xs: Float64Array) => xs.map((x) => lerp(ax, col, x));
  if (!compiled) {
    return (xs) => ({ re: interp(run.re[idx], xs), im: run.im ? interp(run.im[idx], xs) : undefined });
  }
  return (xs) => {
    const re: Float64Array[] = ds.variables.map(() => new Float64Array(0));
    const im: Float64Array[] | undefined = run.im ? ds.variables.map(() => new Float64Array(0)) : undefined;
    re[0] = xs;
    if (im) im[0] = new Float64Array(xs.length);
    for (const u of compiled.uses) {
      if (u === 0) continue;
      re[u] = interp(run.re[u], xs);
      if (im && run.im) im[u] = interp(run.im[u], xs);
    }
    return evalExpr(compiled, { params: run.params, points: xs.length, re, im }, ds.runs);
  };
}

/** −3 dB band edges around the peak of |H| (linear interpolation of |H| between samples). */
function bandEdges(f: ArrayLike<number>, mag: ArrayLike<number>, i0: number, i1: number, ipk: number, level: number): [number | null, number | null] {
  let lo: number | null = null;
  for (let i = ipk; i > i0; i--) {
    if (mag[i - 1] < level && mag[i] >= level) {
      lo = f[i - 1] + ((level - mag[i - 1]) / (mag[i] - mag[i - 1])) * (f[i] - f[i - 1]);
      break;
    }
  }
  let hi: number | null = null;
  for (let i = ipk; i < i1; i++) {
    if (mag[i] >= level && mag[i + 1] < level) {
      hi = f[i] + ((mag[i] - level) / (mag[i] - mag[i + 1])) * (f[i + 1] - f[i]);
      break;
    }
  }
  return [lo, hi];
}

/** Integrate trace `name` over `[from, to]` for each of `runs`. Null if the trace can't be resolved. */
export function integrateTrace(ds: WaveDataset, name: string, from: number, to: number, runs: number[]): IntegrateResult | null {
  const idx = resolveTrace(ds, name);
  if (idx === null) return null;
  let compiled: CompiledExpr | null = null;
  if (isDerived(ds, idx)) {
    try {
      compiled = compileExpr(name, fileVariables(ds), { complex: ds.complex, radians: wavePrefs.get().radians, defs: plotDefs().defs });
    } catch {
      compiled = null;
    }
  }
  const v = ds.variables[idx];
  const unit = quantityUnit(v, "re");
  const kind: IntegrateResult["kind"] = ds.analysis === "noise" ? "noise" : ds.complex ? "ac" : "real";
  const rows: IntegrateRow[] = [];
  for (const r of runs) {
    const run = ds.runs[r];
    if (!run || run.re[0].length === 0) continue;
    const label = ds.runs.length > 1 ? runLabel(run.params, r) : null;
    const ax = run.re[0];
    if (kind === "ac") {
      // Band edges and peak on the samples; power bandwidth with the .meas rule.
      const n = ax.length;
      const re = run.re[idx];
      const im = run.im?.[idx];
      const mag = new Float64Array(n);
      for (let i = 0; i < n; i++) mag[i] = Math.hypot(re[i], im ? im[i] : 0);
      const lo = Math.min(from, to);
      const hi = Math.max(from, to);
      let i0 = 0;
      while (i0 < n - 1 && ax[i0] < lo) i0++;
      let i1 = n - 1;
      while (i1 > 0 && ax[i1] > hi) i1--;
      let ipk = i0;
      for (let i = i0; i <= i1; i++) if (mag[i] > mag[ipk]) ipk = i;
      const peak = mag[ipk];
      const [bwLo, bwHi] = bandEdges(ax, mag, i0, i1, ipk, peak / Math.SQRT2);
      const s = integrateRun(ax, from, to, sampler(ds, run, idx, compiled));
      rows.push({
        run: r,
        label,
        peak,
        peakAt: ax[ipk],
        bwLo,
        bwHi,
        bw3: bwHi === null ? null : bwHi - (bwLo ?? ax[i0]),
        bwPower: peak > 0 ? s.integSq / (peak * peak) : 0,
      });
      continue;
    }
    const s = integrateRun(ax, from, to, sampler(ds, run, idx, compiled));
    if (kind === "noise") {
      rows.push({ run: r, label, total: Math.sqrt(s.integSq) });
      continue;
    }
    const row: IntegrateRow = { run: r, label, avg: s.span > 0 ? s.integ / s.span : s.first };
    if (unit === "V" || unit === "A") row.rms = s.span > 0 ? Math.sqrt(s.integSq / s.span) : Math.abs(s.first);
    rows.push(row);
  }
  return { trace: name, unit, kind, from: Math.min(from, to), to: Math.max(from, to), rows };
}
