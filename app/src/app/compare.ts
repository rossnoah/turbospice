/**
 * "Compare with LTspice": put LTspice's results next to ours in one dataset
 * (its vectors resampled onto our x axis, named `<name> [LTspice]` and drawn
 * dashed) and measure the largest difference per vector.
 */
import { REF_SUFFIX, type WaveDataset, type WaveRun, type WaveVariable } from "../model/wave";

export interface CompareRow {
  /** Our variable name. */
  name: string;
  /** Largest |ours − LTspice| over all runs (magnitude of the difference for complex data). */
  maxAbs: number;
  /** Where the largest difference is (x value) and in which run. */
  at: number;
  run: number;
  /** maxAbs relative to LTspice's peak magnitude for this vector. */
  rel: number;
}

export interface Comparison {
  ds: WaveDataset;
  rows: CompareRow[];
  /** Vectors only one side has. */
  onlyOurs: string[];
  onlyTheirs: string[];
  /** Runs compared (the smaller step count). */
  runs: number;
}

export function isReference(name: string): boolean {
  return name.endsWith(REF_SUFFIX);
}

/** Linear interpolation of (xs, ys) at x, clamped at the ends. xs ascending. */
function interp(xs: Float64Array, ys: Float64Array, x: number, hint: { i: number }): number {
  const n = xs.length;
  if (!n) return NaN;
  if (x <= xs[0]) return ys[0];
  if (x >= xs[n - 1]) return ys[n - 1];
  let i = Math.min(Math.max(hint.i, 0), n - 2);
  while (i > 0 && xs[i] > x) i--;
  while (i < n - 2 && xs[i + 1] < x) i++;
  hint.i = i;
  const x0 = xs[i];
  const x1 = xs[i + 1];
  if (x1 === x0) return ys[i + 1];
  const t = (x - x0) / (x1 - x0);
  return ys[i] + t * (ys[i + 1] - ys[i]);
}

/** A run's x axis made ascending (|t| for transient data, reversed for a downward sweep). */
function ascending(run: WaveRun, tran: boolean): { xs: Float64Array; col: (v: Float64Array) => Float64Array } {
  let xs = run.re[0];
  if (tran && xs.some((v) => v < 0)) xs = Float64Array.from(xs, Math.abs);
  if (xs.length > 1 && xs[0] > xs[xs.length - 1]) return { xs: xs.slice().reverse(), col: (v) => v.slice().reverse() };
  return { xs, col: (v) => v };
}

const key = (n: string) => n.trim().toLowerCase();

export function compareDatasets(ours: WaveDataset, theirs: WaveDataset): Comparison {
  if (ours.analysis !== theirs.analysis) throw new Error(`LTspice ran a different analysis (${theirs.analysis}, ours ${ours.analysis})`);
  // Earlier comparisons are replaced.
  const keepIdx = ours.variables.map((v, i) => [v, i] as const).filter(([v]) => !isReference(v.name));
  const theirIdx = new Map(theirs.variables.map((v, i) => [key(v.name), i]));
  const ourNames = new Set(keepIdx.map(([v]) => key(v.name)));
  const pairs: { name: string; ours: number; theirs: number; kind: WaveVariable["kind"] }[] = [];
  const onlyOurs: string[] = [];
  for (const [v, i] of keepIdx.slice(1)) {
    const j = theirIdx.get(key(v.name));
    if (j === undefined || j === 0) onlyOurs.push(v.name);
    else pairs.push({ name: v.name, ours: i, theirs: j, kind: v.kind });
  }
  const onlyTheirs = theirs.variables.slice(1).filter((v) => !ourNames.has(key(v.name))).map((v) => v.name);
  const nRuns = Math.min(ours.runs.length, theirs.runs.length);
  const complex = ours.complex && theirs.complex;
  const rows: CompareRow[] = pairs.map((p) => ({ name: p.name, maxAbs: 0, at: NaN, run: 0, rel: 0 }));
  const peaks = pairs.map(() => 0);
  const runs: WaveRun[] = ours.runs.slice(0, nRuns).map((run, r) => {
    const tr = theirs.runs[r];
    const xs = run.re[0];
    const { xs: txs, col } = ascending(tr, theirs.analysis === "tran");
    const re = keepIdx.map(([, i]) => run.re[i]);
    const im = run.im ? keepIdx.map(([, i]) => run.im![i]) : undefined;
    pairs.forEach((p, k) => {
      const hr = { i: 0 };
      const hi = { i: 0 };
      const yr = new Float64Array(xs.length);
      const yi = complex ? new Float64Array(xs.length) : null;
      const ore = run.re[p.ours];
      const oim = complex ? run.im?.[p.ours] : undefined;
      const tre = col(tr.re[p.theirs]);
      const tim = complex && tr.im ? col(tr.im[p.theirs]) : undefined;
      for (let n = 0; n < xs.length; n++) {
        const x = ours.analysis === "tran" ? Math.abs(xs[n]) : xs[n];
        yr[n] = interp(txs, tre, x, hr);
        if (yi && tim) yi[n] = interp(txs, tim, x, hi);
        const dr = ore[n] - yr[n];
        const di = yi && oim ? oim[n] - yi[n] : 0;
        const d = Math.hypot(dr, di);
        const mag = Math.hypot(yr[n], yi ? yi[n] : 0);
        if (mag > peaks[k]) peaks[k] = mag;
        if (d > rows[k].maxAbs || Number.isNaN(rows[k].at)) {
          rows[k].maxAbs = d;
          rows[k].at = xs[n];
          rows[k].run = r;
        }
      }
      re.push(yr);
      if (im) im.push(yi ?? new Float64Array(xs.length));
    });
    return { ...run, re, ...(im ? { im } : {}) };
  });
  rows.forEach((row, k) => (row.rel = peaks[k] > 0 ? row.maxAbs / peaks[k] : row.maxAbs > 0 ? Infinity : 0));
  const variables = [...keepIdx.map(([v]) => v), ...pairs.map((p) => ({ name: `${p.name}${REF_SUFFIX}`, kind: p.kind }))];
  return {
    ds: { ...ours, variables, runs },
    rows: rows.sort((a, b) => b.rel - a.rel),
    onlyOurs,
    onlyTheirs,
    runs: nRuns,
  };
}
