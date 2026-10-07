/**
 * Per-pixel-column min/max decimation for drawing very long traces.
 *
 * A trace with N points drawn into W pixel columns only needs, per column,
 * the first, minimum, maximum and last sample: the polyline through those
 * reproduces exactly what drawing every point would rasterize (the vertical
 * envelope of each column), at O(W) draw cost.
 *
 * Finding min/max of an arbitrary index range quickly uses a lazily-built
 * min/max pyramid (blocks of 64, 64², 64³ ... samples), so a full zoom-out of
 * 10M points costs O(W · levels · 64) instead of O(N).
 *
 * Pure module: no DOM, unit-tested in decimate.test.ts.
 */

const SHIFT = 6;
const BLOCK = 1 << SHIFT; // 64

/** Min/max pyramid over a numeric array. NaN samples are ignored. */
export class MinMaxPyramid {
  /** `levels[k]` holds interleaved [min, max] for blocks of 64^(k+1) samples. */
  readonly levels: Float64Array[] = [];

  constructor(readonly y: ArrayLike<number>) {
    const n = y.length;
    if (n <= BLOCK) return;
    // Level 0 from the raw data.
    let count = Math.ceil(n / BLOCK);
    let lvl = new Float64Array(count * 2);
    for (let b = 0; b < count; b++) {
      let mn = Infinity;
      let mx = -Infinity;
      const end = Math.min(n, (b + 1) * BLOCK);
      for (let i = b * BLOCK; i < end; i++) {
        const v = y[i];
        if (v < mn) mn = v;
        if (v > mx) mx = v;
      }
      lvl[2 * b] = mn;
      lvl[2 * b + 1] = mx;
    }
    this.levels.push(lvl);
    // Higher levels from the level below.
    while (count > BLOCK) {
      const prev = lvl;
      const prevCount = count;
      count = Math.ceil(prevCount / BLOCK);
      lvl = new Float64Array(count * 2);
      for (let b = 0; b < count; b++) {
        let mn = Infinity;
        let mx = -Infinity;
        const end = Math.min(prevCount, (b + 1) * BLOCK);
        for (let i = b * BLOCK; i < end; i++) {
          const a = prev[2 * i];
          const c = prev[2 * i + 1];
          if (a < mn) mn = a;
          if (c > mx) mx = c;
        }
        lvl[2 * b] = mn;
        lvl[2 * b + 1] = mx;
      }
      this.levels.push(lvl);
    }
  }

  /**
   * Min and max of `y[i0..i1)` written into `out` ([min, max]); returns `out`.
   * Empty or all-NaN ranges give [Infinity, -Infinity].
   */
  range(i0: number, i1: number, out: [number, number] = [0, 0]): [number, number] {
    let mn = Infinity;
    let mx = -Infinity;
    let lo = Math.max(0, i0);
    let hi = Math.min(this.y.length, i1);
    let level = -1; // -1 = raw samples
    while (lo < hi) {
      const nextLo = (lo + BLOCK - 1) >> SHIFT;
      const nextHi = hi >> SHIFT;
      const canAscend = level + 1 < this.levels.length && nextLo < nextHi;
      // Scan the unaligned head and tail at this level (or everything if we can't ascend).
      const headEnd = canAscend ? nextLo << SHIFT : hi;
      const tailStart = canAscend ? nextHi << SHIFT : hi;
      if (level < 0) {
        const y = this.y;
        for (let i = lo; i < headEnd; i++) {
          const v = y[i];
          if (v < mn) mn = v;
          if (v > mx) mx = v;
        }
        for (let i = tailStart; i < hi; i++) {
          const v = y[i];
          if (v < mn) mn = v;
          if (v > mx) mx = v;
        }
      } else {
        const l = this.levels[level];
        for (let i = lo; i < headEnd; i++) {
          if (l[2 * i] < mn) mn = l[2 * i];
          if (l[2 * i + 1] > mx) mx = l[2 * i + 1];
        }
        for (let i = tailStart; i < hi; i++) {
          if (l[2 * i] < mn) mn = l[2 * i];
          if (l[2 * i + 1] > mx) mx = l[2 * i + 1];
        }
      }
      if (!canAscend) break;
      lo = nextLo;
      hi = nextHi;
      level++;
    }
    out[0] = mn;
    out[1] = mx;
    return out;
  }
}

/** First index `i` in `[lo, hi)` with `x[i] >= v` (x non-decreasing); `hi` if none. */
export function lowerBound(x: ArrayLike<number>, v: number, lo = 0, hi = x.length): number {
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if (x[mid] < v) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

/** First index `i` in `[lo, hi)` with `x[i] > v` (x non-decreasing); `hi` if none. */
export function upperBound(x: ArrayLike<number>, v: number, lo = 0, hi = x.length): number {
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if (x[mid] <= v) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

/** Index range of samples needed to draw `[xmin, xmax]`, including one neighbour on each side. */
export function visibleRange(x: ArrayLike<number>, xmin: number, xmax: number): [number, number] {
  const n = x.length;
  const i0 = Math.max(0, lowerBound(x, xmin) - 1);
  const i1 = Math.min(n, upperBound(x, xmax) + 1);
  return [i0, Math.max(i0, i1)];
}

export interface DecimateInput {
  /** Non-decreasing abscissa. */
  x: ArrayLike<number>;
  y: ArrayLike<number>;
  pyramid: MinMaxPyramid;
  /** Visible data range. */
  xmin: number;
  xmax: number;
  /** Pixel column range `[px0, px1)` (device pixels). */
  px0: number;
  px1: number;
  /** Data x → pixel (may be nonlinear, e.g. log). Must be increasing. */
  xToPx: (x: number) => number;
  /** Pixel → data x (inverse of `xToPx`). */
  pxToX: (px: number) => number;
  /**
   * Draw raw points when fewer than `rawFactor × columns` samples are visible
   * (keeps the exact shape when zoomed in). Default 2.
   */
  rawFactor?: number;
}

export interface Polyline {
  /** Interleaved [px, yData] pairs; `count` pairs are valid. */
  pts: Float64Array;
  count: number;
  /** True when every visible sample was emitted (no decimation). */
  raw: boolean;
}

/**
 * Decimate a trace for drawing. Output x is in pixels, y stays in data units
 * (the caller maps y, which may be any scale).
 */
export function decimate(inp: DecimateInput, reuse?: Float64Array): Polyline {
  const { x, y, pyramid, xToPx, pxToX } = inp;
  const [i0, i1] = visibleRange(x, inp.xmin, inp.xmax);
  const count = i1 - i0;
  const cols = Math.max(1, Math.ceil(inp.px1 - inp.px0));
  const rawFactor = inp.rawFactor ?? 2;
  if (count <= cols * rawFactor) {
    const need = count * 2;
    const pts = reuse && reuse.length >= need ? reuse : new Float64Array(need);
    let k = 0;
    for (let i = i0; i < i1; i++) {
      pts[k++] = xToPx(x[i]);
      pts[k++] = y[i];
    }
    return { pts, count, raw: true };
  }
  const need = (cols * 4 + 2) * 2;
  const pts = reuse && reuse.length >= need ? reuse : new Float64Array(need);
  let k = 0;
  const mm: [number, number] = [0, 0];
  // Leading neighbour (left of the plot) for continuity.
  pts[k++] = xToPx(x[i0]);
  pts[k++] = y[i0];
  let a = lowerBound(x, pxToX(inp.px0), i0, i1);
  if (a === i0) a = i0 + 1; // i0 was already emitted
  for (let c = 0; c < cols; c++) {
    const edge = c + 1 === cols ? Infinity : pxToX(inp.px0 + c + 1);
    const b = c + 1 === cols ? i1 - 1 : lowerBound(x, edge, a, i1 - 1);
    if (b > a) {
      const cx = inp.px0 + c + 0.5;
      pyramid.range(a, b, mm);
      const first = y[a];
      const last = y[b - 1];
      pts[k++] = cx;
      pts[k++] = first;
      if (b - a > 1) {
        // Order min/max so the path doesn't retrace when the column is monotone.
        const rising = last >= first;
        pts[k++] = cx;
        pts[k++] = rising ? mm[0] : mm[1];
        pts[k++] = cx;
        pts[k++] = rising ? mm[1] : mm[0];
        pts[k++] = cx;
        pts[k++] = last;
      }
      a = b;
    }
  }
  // Trailing neighbour.
  if (i1 - 1 > i0) {
    pts[k++] = xToPx(x[i1 - 1]);
    pts[k++] = y[i1 - 1];
  }
  return { pts, count: k / 2, raw: false };
}
