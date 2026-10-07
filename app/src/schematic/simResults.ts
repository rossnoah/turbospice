/**
 * The "Simulation results" card of the component editors and the
 * Properties panel: what the last run says about one part.
 *
 * - after a transient: RMS and peak current, peak |V| across the part and
 *   the average power, per step (LTspice's `.meas` RMS/AVG definitions:
 *   trapezoidal integrals over the simulated time);
 * - after `.op`: the operating-point current, voltage and power.
 *
 * Expressions come from probe.ts (the same names a probe click plots).
 * Pure module.
 */
import type { WaveDataset, WaveRun } from "../model/wave";
import { compileExpr, evalExpr } from "../waveform/expr";
import { runLabel } from "../waveform/data";
import { currentExpr, powerExpr, voltageExpr } from "./probe";

export interface ResultRow {
  label: string;
  value: number;
  unit: string;
  /** Expression to plot for this value ("Plot" link). */
  expr: string;
}

export interface PartResults {
  analysis: "tran" | "op";
  /** The step shown ("r=1k"), or null when not stepped. */
  step: string | null;
  steps: number;
  rows: ResultRow[];
}

/** The probe expressions for a part (two-terminal parts get a voltage across). */
export function partExprs(element: string, instName: string | undefined, pinNames: string[], pinNets: string[]): { current: string | null; voltage: string | null; power: string | null } {
  const current = currentExpr(element, instName, pinNames, 0);
  const voltage = pinNets.length === 2 && pinNets[0] && pinNets[1] ? voltageExpr(pinNets[0], pinNets[1]) : null;
  const power = powerExpr(element, instName, pinNames, pinNets);
  return { current, voltage, power };
}

/** `V(a,b)*I(R1)+V(c)*Ic(Q1)` → factor pairs (the form powerExpr writes). */
function splitTerms(expr: string): [string, string][] {
  const out: [string, string][] = [];
  let depth = 0;
  let start = 0;
  const terms: string[] = [];
  for (let i = 0; i < expr.length; i++) {
    const c = expr[i];
    if (c === "(") depth++;
    else if (c === ")") depth--;
    else if (c === "+" && depth === 0) {
      terms.push(expr.slice(start, i));
      start = i + 1;
    }
  }
  terms.push(expr.slice(start));
  for (const t of terms) {
    let d = 0;
    let at = -1;
    for (let i = 0; i < t.length; i++) {
      if (t[i] === "(") d++;
      else if (t[i] === ")") d--;
      else if (t[i] === "*" && d === 0) {
        at = i;
        break;
      }
    }
    if (at < 0) return [];
    out.push([t.slice(0, at), t.slice(at + 1)]);
  }
  return out;
}

function column(ds: WaveDataset, run: WaveRun, expr: string | null): Float64Array | null {
  if (!expr) return null;
  try {
    return evalExpr(compileExpr(expr, ds.variables), run).re;
  } catch {
    return null;
  }
}

/** Trapezoidal ∫ y dx over the run. */
export function integrate(x: ArrayLike<number>, y: ArrayLike<number>): number {
  let s = 0;
  for (let i = 1; i < x.length; i++) s += 0.5 * (y[i] + y[i - 1]) * (x[i] - x[i - 1]);
  return s;
}

/**
 * ∫ f(traces) dx the way `.meas` does it: each trace is linearly
 * interpolated and f is integrated with the midpoint rule on `m` sub-intervals
 * per data interval (m = 100 below 1000 points, else 10).
 */
export function measIntegral(x: ArrayLike<number>, cols: ArrayLike<number>[], f: (v: number[]) => number): number {
  const m = x.length < 1000 ? 100 : 10;
  const v = new Array<number>(cols.length);
  let s = 0;
  for (let i = 1; i < x.length; i++) {
    const w = (x[i] - x[i - 1]) / m;
    for (let k = 0; k < m; k++) {
      const u = (k + 0.5) / m;
      for (let c = 0; c < cols.length; c++) v[c] = cols[c][i - 1] + (cols[c][i] - cols[c][i - 1]) * u;
      s += f(v) * w;
    }
  }
  return s;
}

const spanOf = (x: ArrayLike<number>) => (x.length > 1 ? x[x.length - 1] - x[0] : 0);

/** RMS over the run (`.meas RMS`): sqrt(∫ y² dx / span). */
export function rms(x: ArrayLike<number>, y: ArrayLike<number>): number {
  const span = spanOf(x);
  if (!(span > 0)) return Math.abs(y[0] ?? NaN);
  return Math.sqrt(measIntegral(x, [y], (v) => v[0] * v[0]) / span);
}

/** Average over the run (`.meas AVG`): ∫ y dx / span. */
export function average(x: ArrayLike<number>, y: ArrayLike<number>): number {
  const span = spanOf(x);
  if (!(span > 0)) return y[0] ?? NaN;
  return integrate(x, y) / span;
}

/** Average of Σ aₖ·bₖ over the run, each factor interpolated separately (as `.meas AVG V(a)*I(R1)`). */
export function averageOfProducts(x: ArrayLike<number>, pairs: [ArrayLike<number>, ArrayLike<number>][]): number {
  const span = spanOf(x);
  const cols = pairs.flat();
  if (!(span > 0)) return pairs.reduce((s, [a, b]) => s + a[0] * b[0], 0);
  return measIntegral(x, cols, (v) => {
    let s = 0;
    for (let k = 0; k < v.length; k += 2) s += v[k] * v[k + 1];
    return s;
  }) / span;
}

export function peakAbs(y: ArrayLike<number>): number {
  let m = 0;
  for (let i = 0; i < y.length; i++) m = Math.max(m, Math.abs(y[i]));
  return m;
}

/**
 * Results for one part from a dataset (null when the dataset has nothing
 * for it, or isn't a transient or operating point).
 */
export function partResults(ds: WaveDataset, element: string, instName: string | undefined, pinNames: string[], pinNets: string[], runIndex = 0): PartResults | null {
  if (ds.analysis !== "tran" && ds.analysis !== "op") return null;
  const run = ds.runs[Math.min(runIndex, ds.runs.length - 1)];
  if (!run) return null;
  const e = partExprs(element, instName, pinNames, pinNets);
  const i = column(ds, run, e.current);
  const v = column(ds, run, e.voltage);
  const p = column(ds, run, e.power);
  const rows: ResultRow[] = [];
  if (ds.analysis === "op") {
    if (i && e.current) rows.push({ label: "Current", value: i[0], unit: "A", expr: e.current });
    if (v && e.voltage) rows.push({ label: "Voltage across", value: v[0], unit: "V", expr: e.voltage });
    if (p && e.power) rows.push({ label: "Power", value: p[0], unit: "W", expr: e.power });
  } else {
    const t = run.re[0];
    if (i && e.current) {
      rows.push({ label: "RMS current", value: rms(t, i), unit: "A", expr: e.current });
      rows.push({ label: "Peak current", value: peakAbs(i), unit: "A", expr: e.current });
    }
    if (v && e.voltage) rows.push({ label: "Peak |V| across", value: peakAbs(v), unit: "V", expr: e.voltage });
    if (p && e.power) {
      // Σ V·I with each factor interpolated on its own, as .meas does.
      const pairs = splitTerms(e.power).map(([a, b]) => [column(ds, run, a), column(ds, run, b)] as const);
      const ok = pairs.every(([a, b]) => a && b);
      const avg = ok ? averageOfProducts(t, pairs.map(([a, b]) => [a!, b!])) : average(t, p);
      rows.push({ label: "Average power", value: avg, unit: "W", expr: e.power });
    }
  }
  if (!rows.length) return null;
  return {
    analysis: ds.analysis,
    step: ds.runs.length > 1 ? runLabel(run.params, runIndex) : null,
    steps: ds.runs.length,
    rows,
  };
}
