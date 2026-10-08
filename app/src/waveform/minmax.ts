/**
 * Min/Max Cursors: the minimum and maximum of a trace over an x range,
 * found on the true samples (never on the decimated min/max buckets used
 * for drawing, which merge neighbouring samples).
 */
import { lowerBound, upperBound } from "./decimate";

export interface Extreme {
  /** Sample index. */
  i: number;
  x: number;
  y: number;
}

export interface MinMax {
  min: Extreme;
  max: Extreme;
}

/**
 * Min and max of `y` over samples with `x` in [x0, x1] (either order; `x`
 * ascending). A range between two samples uses the two samples around it;
 * NaNs are skipped. On a flat stretch the min is its first sample and the
 * max its last, so the two cursors don't land on top of each other. Null
 * when there are no usable samples.
 */
export function minMaxInRange(x: ArrayLike<number>, y: ArrayLike<number>, x0: number, x1: number): MinMax | null {
  const n = Math.min(x.length, y.length);
  if (n === 0 || !Number.isFinite(x0) || !Number.isFinite(x1)) return null;
  const lo = Math.min(x0, x1);
  const hi = Math.max(x0, x1);
  let a = lowerBound(x, lo, 0, n);
  let b = upperBound(x, hi, 0, n); // exclusive
  if (b <= a) {
    // No sample inside: take the samples on either side of the range.
    a = Math.max(0, a - 1);
    b = Math.min(n, a + 2);
  }
  let mi = -1;
  let ma = -1;
  for (let i = a; i < b; i++) {
    const v = y[i];
    if (!Number.isFinite(v)) continue;
    if (mi < 0 || v < y[mi]) mi = i;
    if (ma < 0 || v > y[ma]) ma = i;
  }
  if (mi < 0) return null;
  if (mi === ma) {
    // Flat: spread the cursors over the range.
    for (let i = b - 1; i > mi; i--) {
      if (Number.isFinite(y[i])) {
        ma = i;
        break;
      }
    }
  }
  return { min: { i: mi, x: x[mi], y: y[mi] }, max: { i: ma, x: x[ma], y: y[ma] } };
}
