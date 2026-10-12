/**
 * Axis scales, tick generation and tick-label formatting for the waveform
 * viewer. Pure module (no DOM); see axes.test.ts.
 */
import { cleanMultiple, engParts, niceTicks, siPrefixFor } from "../util/units";

export interface Range {
  min: number;
  max: number;
}

/** Maps data values to pixels (linear or log10). */
export class Scale {
  readonly t0: number;
  readonly t1: number;
  constructor(
    readonly min: number,
    readonly max: number,
    readonly log: boolean,
    /** Pixel for `min`. */
    readonly p0: number,
    /** Pixel for `max` (may be < p0 for y axes). */
    readonly p1: number,
  ) {
    this.t0 = log ? Math.log10(min) : min;
    this.t1 = log ? Math.log10(max) : max;
  }
  /** Transformed coordinate (log10 for log axes). */
  fwd(v: number): number {
    return this.log ? Math.log10(v) : v;
  }
  inv(t: number): number {
    return this.log ? Math.pow(10, t) : t;
  }
  toPx = (v: number): number => {
    const t = this.log ? Math.log10(v) : v;
    return this.p0 + ((t - this.t0) / (this.t1 - this.t0)) * (this.p1 - this.p0);
  };
  fromPx = (p: number): number => {
    const t = this.t0 + ((p - this.p0) / (this.p1 - this.p0)) * (this.t1 - this.t0);
    return this.log ? Math.pow(10, t) : t;
  };
}

/**
 * Zoom a range by `factor` (< 1 zooms in) about `anchor` (data units),
 * in transformed space for log axes.
 */
export function zoomRange(r: Range, factor: number, anchor: number, log: boolean): Range {
  const f = (v: number) => (log ? Math.log10(v) : v);
  const g = (t: number) => (log ? Math.pow(10, t) : t);
  const a = f(anchor);
  const lo = a + (f(r.min) - a) * factor;
  const hi = a + (f(r.max) - a) * factor;
  return { min: g(lo), max: g(hi) };
}

/** Shift a range by `delta` in transformed units. */
export function panRange(r: Range, deltaT: number, log: boolean): Range {
  if (log) return { min: r.min * Math.pow(10, deltaT), max: r.max * Math.pow(10, deltaT) };
  return { min: r.min + deltaT, max: r.max + deltaT };
}

/**
 * Expand a data range to nice tick boundaries (for autoscaled y axes). Data
 * that would lie on (or within 1 % of) the frame gets one more tick of
 * headroom, so a trace never merges with the frame: 0 … 1 V becomes
 * −0.2 … 1.2 V, while 0.03 … 0.97 V stays 0 … 1 V.
 */
export function niceRange(min: number, max: number, approxTicks = 6): Range {
  if (!Number.isFinite(min) || !Number.isFinite(max)) return { min: -1, max: 1 };
  if (max < min) [min, max] = [max, min];
  if (max === min) {
    const pad = min === 0 ? 1 : Math.abs(min) * 0.1;
    min -= pad;
    max += pad;
  }
  const { step } = niceTicks(min, max, approxTicks);
  const near = (max - min) * 0.01;
  let lo = Math.floor(min / step + 1e-9) * step;
  let hi = Math.ceil(max / step - 1e-9) * step;
  if (min - lo < near) lo -= step;
  if (hi - max < near) hi += step;
  return { min: cleanMultiple(Math.round(lo / step), step), max: cleanMultiple(Math.round(hi / step), step) };
}

/** Log axis range expanded to whole decades. */
export function niceLogRange(min: number, max: number): Range {
  if (!(min > 0) || !(max > 0)) return { min: 1, max: 10 };
  const lo = Math.pow(10, Math.floor(Math.log10(min) + 1e-9));
  const hi = Math.pow(10, Math.ceil(Math.log10(max) - 1e-9));
  return { min: lo, max: hi > lo ? hi : lo * 10 };
}

export interface Ticks {
  major: number[];
  minor: number[];
  /** Linear: major step. Log: decades per major tick (or 0 for sub-decade). */
  step: number;
}

export function linearTicks(min: number, max: number, approxCount: number): Ticks {
  const { ticks, step } = niceTicks(min, max, approxCount);
  return { major: ticks, minor: linearMinors(min, max, step), step };
}

/**
 * Minor ticks between linear majors: 5 subdivisions for 1× and 5× steps
 * (0.2 apart), 4 for 2× steps (0.5 apart), so minors land on round values.
 */
export function linearMinors(min: number, max: number, step: number): number[] {
  if (!(step > 0) || !(max > min)) return [];
  const mant = Math.round(step / Math.pow(10, Math.floor(Math.log10(step) + 1e-9)));
  const sub = mant === 2 ? 4 : 5;
  const ms = step / sub;
  const k0 = Math.ceil(min / ms - 1e-9);
  const k1 = Math.floor(max / ms + 1e-9);
  if (k1 - k0 > 2000) return [];
  const out: number[] = [];
  for (let k = k0; k <= k1; k++) if (((k % sub) + sub) % sub !== 0) out.push(cleanMultiple(k, ms));
  return out;
}

/**
 * Log ticks: majors at decades (every k-th decade when there are many),
 * minors at 2..9 × decade. When the range spans less than about one decade,
 * mantissas 2 and 5 (or all 1..9) become majors so the axis is still labeled.
 */
export function logTicks(min: number, max: number, maxMajors: number): Ticks {
  if (!(min > 0) || !(max > min)) return { major: [], minor: [], step: 1 };
  const d0 = Math.floor(Math.log10(min) + 1e-12);
  const d1 = Math.ceil(Math.log10(max) - 1e-12);
  const decades = Math.log10(max) - Math.log10(min);
  const major: number[] = [];
  const minor: number[] = [];
  const inRange = (v: number) => v >= min * (1 - 1e-9) && v <= max * (1 + 1e-9);
  if (decades < 1.2) {
    // Sub-decade: label 1, 2, 5 (or every mantissa when very narrow).
    const labelled = decades < 0.5 ? [1, 2, 3, 4, 5, 6, 7, 8, 9] : [1, 2, 5];
    for (let d = d0; d <= d1; d++) {
      const p = Math.pow(10, d);
      for (let m = 1; m <= 9; m++) {
        const v = m * p;
        if (!inRange(v)) continue;
        (labelled.includes(m) ? major : minor).push(v);
      }
    }
    if (major.length < 2) {
      // Extremely narrow: fall back to linear ticks inside the range.
      return { major: niceTicks(min, max, Math.max(2, maxMajors)).ticks, minor: [], step: 0 };
    }
    return { major, minor, step: 0 };
  }
  const every = Math.max(1, Math.ceil((d1 - d0) / Math.max(1, maxMajors)));
  for (let d = d0; d <= d1; d++) {
    const p = Math.pow(10, d);
    if (d % every === 0 && inRange(p)) major.push(p);
    else if (inRange(p)) minor.push(p);
    if (every === 1) for (let m = 2; m <= 9; m++) if (inRange(m * p)) minor.push(m * p);
  }
  return { major, minor, step: every };
}

/** Units that are shown without SI prefixes (fixed decimals instead). */
const PLAIN_UNITS = new Set(["dB", "°", "deg", ""]);

function trimZeros(s: string): string {
  return s.includes(".") ? s.replace(/0+$/, "").replace(/\.$/, "") : s;
}

/** Tick-label options: LTspice keeps the shared prefix on zero ("0ms"), fixed decimals ("0.0V") and a hyphen. */
export interface TickFormat {
  classic?: boolean;
}

/**
 * Labels for linear ticks with a shared SI prefix: `[0, 5e-4, 1e-3]` with
 * unit "s" → `["0s", "0.5ms", "1ms"]`. Plain units (dB, °) use decimals only.
 * With `classic`: `["0.0ms", "0.5ms", "1.0ms"]`.
 */
export function formatLinearTicks(ticks: number[], step: number, unit: string, f: TickFormat = {}): string[] {
  const trim = f.classic ? (s: string) => s : trimZeros;
  const sign = f.classic ? (s: string) => s : fmtSigned;
  if (PLAIN_UNITS.has(unit)) {
    const dec = Math.max(0, Math.min(6, -Math.floor(Math.log10(step) + 1e-9)));
    return ticks.map((t) => `${sign(trim((Math.abs(t) < step * 1e-6 ? 0 : t).toFixed(dec)))}${unit}`);
  }
  const maxAbs = ticks.reduce((m, t) => Math.max(m, Math.abs(t)), 0);
  const { scale, prefix } = siPrefixFor(Math.max(maxAbs, step));
  const dec = Math.max(0, Math.min(9, -Math.floor(Math.log10(step / scale) + 1e-9)));
  return ticks.map((t) => {
    if (Math.abs(t) < step * 1e-6) return f.classic ? `${(0).toFixed(dec)}${prefix}${unit}` : `0${unit}`;
    return `${sign(trim((t / scale).toFixed(dec)))}${prefix}${unit}`;
  });
}

export { siPrefixFor };

/** True for units shown without SI prefixes (dB, degrees, none). */
export function isPlainUnit(unit: string): boolean {
  return PLAIN_UNITS.has(unit);
}

/**
 * Plain-number labels for linear ticks divided by `scale` (the unit and
 * prefix go in the axis title). Every label has the decimals of the step,
 * as in a journal figure: 0.0, 0.2 … 1.0.
 */
export function formatScaledTicks(ticks: number[], step: number, scale: number): string[] {
  const dec = Math.max(0, Math.min(9, -Math.floor(Math.log10(step / scale) + 1e-9)));
  return ticks.map((t) => (Math.abs(t) < step * 1e-6 ? (0).toFixed(dec) : fmtSigned((t / scale).toFixed(dec))));
}

/** A hyphen-minus instead of "−" (LTspice look). */
export function asciiMinus(s: string): string {
  return s.replace(/−/g, "-");
}

/** Use a real minus sign for negative numbers (better typography). */
function fmtSigned(s: string): string {
  return s.startsWith("-") ? `−${s.slice(1)}` : s;
}

/** Engineering label for a single value (log tick labels, readouts). */
export function formatEngLabel(v: number, unit: string, digits = 3): string {
  if (PLAIN_UNITS.has(unit)) {
    if (!Number.isFinite(v)) return `${v}${unit}`;
    // dB and degrees read best with a fixed number of decimals.
    const s = Math.abs(v) >= 1e6 ? v.toExponential(2) : trimZeros(v.toFixed(Math.max(0, Math.min(3, digits - 1))));
    return `${fmtSigned(s === "-0" ? "0" : s)}${unit}`;
  }
  if (!Number.isFinite(v)) return `${v}${unit}`;
  if (v === 0) return `0${unit}`;
  // Prefix picked after rounding: 0.99998 → "1V" (never "1000mV").
  const { mantissa, prefix } = engParts(v, digits);
  return `${fmtSigned(mantissa)}${prefix}${unit}`;
}

/** Parse a number with an optional SI prefix and unit: `1.5ms`, `10k`, `2meg`, `-3dB`. */
export function parseEng(text: string): number | null {
  const s = text.trim().replace(/−/g, "-");
  const m = /^([-+]?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?)\s*(meg|[TGMkKmuµnpfa])?\s*([a-zA-Z°]*)$/i.exec(s);
  if (!m) return null;
  let v = parseFloat(m[1]);
  if (!Number.isFinite(v)) return null;
  const p = m[2];
  // A lone unit letter that collides with a prefix (e.g. "m" in "1m") is a prefix;
  // but "1s", "1V", "1A", "1Hz" are units.
  if (p) {
    const mult: Record<string, number> = {
      T: 1e12,
      G: 1e9,
      M: 1e6,
      k: 1e3,
      K: 1e3,
      m: 1e-3,
      u: 1e-6,
      µ: 1e-6,
      n: 1e-9,
      p: 1e-12,
      f: 1e-15,
      a: 1e-18,
    };
    v *= p.toLowerCase() === "meg" ? 1e6 : (mult[p] ?? 1);
  }
  return v;
}
