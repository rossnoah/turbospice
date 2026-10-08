/** Engineering-notation formatting for axes, cursors and readouts. */

const PREFIXES: [number, string][] = [
  [1e12, "T"],
  [1e9, "G"],
  [1e6, "M"],
  [1e3, "k"],
  [1, ""],
  [1e-3, "m"],
  [1e-6, "µ"],
  [1e-9, "n"],
  [1e-12, "p"],
  [1e-15, "f"],
  [1e-18, "a"],
];

/**
 * Format `v` with an SI prefix: `formatEng(0.0012, "s")` → `1.2ms`.
 * `digits` is the number of significant digits.
 */
export function formatEng(v: number, unit = "", digits = 4): string {
  if (!Number.isFinite(v)) return `${v}${unit}`;
  if (v === 0) return `0${unit}`;
  const { mantissa, prefix } = engParts(v, digits);
  return `${mantissa}${prefix}${unit}`;
}

/**
 * Mantissa (rounded to `digits` significant digits, trailing zeros trimmed)
 * and SI prefix for `v`. The prefix is chosen after rounding, so 0.99998 at
 * four digits reads "1" (not "1000m") and 999.96k reads "1M".
 */
export function engParts(v: number, digits: number): { mantissa: string; prefix: string; scale: number } {
  const d = Math.max(1, Math.min(15, Math.round(digits)));
  const rounded = Number(v.toPrecision(d));
  const { scale, prefix } = siPrefixFor(Math.abs(rounded));
  let s = (rounded / scale).toPrecision(d);
  if (s.includes("e")) s = String(Number(s));
  if (s.includes(".")) s = s.replace(/0+$/, "").replace(/\.$/, "");
  if (s === "-0") s = "0";
  return { mantissa: s, prefix, scale };
}

/** Engineering format with a fixed SI scale (so tick labels share a prefix). */
export function formatWithScale(v: number, scale: number, prefix: string, unit: string, decimals: number): string {
  const n = v / scale;
  const s = Math.abs(n) < 1e-12 ? "0" : n.toFixed(decimals);
  return `${s}${prefix}${unit}`;
}

export function siPrefixFor(maxAbs: number): { scale: number; prefix: string } {
  if (maxAbs === 0 || !Number.isFinite(maxAbs)) return { scale: 1, prefix: "" };
  for (const [s, p] of PREFIXES) if (maxAbs >= s * 0.9999999) return { scale: s, prefix: p };
  const last = PREFIXES[PREFIXES.length - 1];
  return { scale: last[0], prefix: last[1] };
}

/** Linear "nice" ticks: 1-2-5 steps. */
export function niceTicks(min: number, max: number, approxCount: number): { ticks: number[]; step: number } {
  if (!(max > min)) return { ticks: [min], step: 1 };
  const raw = (max - min) / Math.max(1, approxCount);
  const mag = Math.pow(10, Math.floor(Math.log10(raw)));
  const norm = raw / mag;
  const step = (norm < 1.5 ? 1 : norm < 3 ? 2 : norm < 7 ? 5 : 10) * mag;
  // Integer multiples of the step (no accumulated rounding error: 0.1 + 0.2 ≠ 0.3).
  const k0 = Math.ceil(min / step - 1e-9);
  const k1 = Math.floor(max / step + 1e-9);
  const ticks: number[] = [];
  for (let k = k0; k <= k1 && ticks.length < 1000; k++) ticks.push(k === 0 ? 0 : cleanMultiple(k, step));
  return { ticks, step };
}

/** `k × step`, rounded to the step's own precision (3 × 0.1 = 0.3, not 0.30000000000000004). */
export function cleanMultiple(k: number, step: number): number {
  return Number((k * step).toPrecision(12));
}

/** Unit for an LTspice variable name/kind. */
export function unitForVar(name: string, kind: string): string {
  if (kind === "time") return "s";
  if (kind === "frequency") return "Hz";
  if (kind === "voltage" || /^V\(/i.test(name)) return "V";
  if (kind.includes("current") || /^I[a-z]?\(/i.test(name)) return "A";
  return "";
}
