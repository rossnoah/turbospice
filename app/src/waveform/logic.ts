/**
 * Digital signals (`.digital` logic change lists, `WaveRun.digital`) in the
 * waveform viewer: lookup by trace name, values at a time, 4-state words as
 * text (bits 0/1/X/Z, buses in hex, decimal, signed or binary), edges for
 * cursor stepping, and the JSON the engine's `wave_digital` call returns.
 *
 * Pure module (no DOM).
 */
import type { WaveDataset, WaveDigital } from "../model/wave";

/** How a bus value is written. */
export type Radix = "hex" | "dec" | "sdec" | "bin";

export const RADIXES: { id: Radix; label: string }[] = [
  { id: "hex", label: "Hexadecimal" },
  { id: "dec", label: "Unsigned decimal" },
  { id: "sdec", label: "Signed decimal" },
  { id: "bin", label: "Binary" },
];

/** One 4-state word. */
export interface LogicWord {
  a: bigint;
  b: bigint;
}

/** Canonical key of a signal name: `D(Clk)` and `d( clk )` match. */
function key(name: string): string {
  return name.replace(/\s+/g, "").toLowerCase();
}

/**
 * The digital signal a trace name plots (`D(clk)`, `D(q)`), in run `run`;
 * null if the name is not a plain digital signal.
 */
export function digitalFor(ds: WaveDataset, run: number, name: string): WaveDigital | null {
  const list = ds.runs[run]?.digital;
  if (!list?.length) return null;
  const k = key(name);
  if (!k.startsWith("d(")) return null;
  return list.find((d) => key(d.name) === k) ?? null;
}

/** True if `name` is a digital signal in any run. */
export function isDigitalName(ds: WaveDataset, name: string): boolean {
  return ds.runs.some((_, r) => digitalFor(ds, r, name) !== null);
}

/** Every digital signal name of the dataset (first run that has them). */
export function digitalNames(ds: WaveDataset): string[] {
  const run = ds.runs.find((r) => r.digital?.length);
  return run?.digital?.map((d) => d.name) ?? [];
}

/** Index of the change in effect at `t` (the last at or before it), -1 before the first. */
export function changeIndex(sig: WaveDigital, t: number): number {
  let lo = 0;
  let hi = sig.t.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (sig.t[mid] <= t) lo = mid + 1;
    else hi = mid;
  }
  return lo - 1;
}

/** The value at `t` (the first value before the first change). */
export function valueAt(sig: WaveDigital, t: number): LogicWord | null {
  if (sig.t.length === 0) return null;
  const k = Math.max(0, changeIndex(sig, t));
  return { a: sig.a[k], b: sig.b[k] };
}

const mask = (w: number): bigint => (w >= 64 ? 0xffffffffffffffffn : (1n << BigInt(w)) - 1n);

/** One bit of a word: "0", "1", "X" or "Z". */
export function bitChar(w: LogicWord, i = 0): "0" | "1" | "X" | "Z" {
  const a = (w.a >> BigInt(i)) & 1n;
  const b = (w.b >> BigInt(i)) & 1n;
  if (b === 0n) return a ? "1" : "0";
  return a ? "X" : "Z";
}

/** Level of a word for drawing: 0, 1, X, Z, or a known bus value. */
export type Level = { kind: "0" | "1" | "X" | "Z" } | { kind: "v"; v: bigint };

export function levelOf(sig: WaveDigital, w: LogicWord): Level {
  if (sig.width <= 1) return { kind: bitChar(w) };
  const m = mask(sig.width);
  const b = w.b & m;
  if (b === 0n) return { kind: "v", v: w.a & m };
  // every bit Z: high impedance; any X or a mix: unknown
  if (b === m && (w.a & m) === 0n) return { kind: "Z" };
  return { kind: "X" };
}

/** A known bus value as text. */
export function formatValue(v: bigint, width: number, radix: Radix): string {
  switch (radix) {
    case "dec":
      return v.toString(10);
    case "sdec": {
      const sign = width > 0 ? 1n << BigInt(width - 1) : 0n;
      return (width > 0 && v & sign ? v - (1n << BigInt(width)) : v).toString(10);
    }
    case "bin":
      return v.toString(2).padStart(width, "0");
    default:
      return v.toString(16).toUpperCase().padStart(Math.max(1, Math.ceil(width / 4)), "0");
  }
}

/**
 * A word as text: a bit is 0/1/X/Z; a bus is its value in `radix` (hex
 * gets an `h` suffix in readouts: `withSuffix`), or X/Z, or, in binary, its
 * bits with X/Z where they are.
 */
export function formatWord(sig: WaveDigital, w: LogicWord, radix: Radix = "hex", withSuffix = false): string {
  const l = levelOf(sig, w);
  if (l.kind !== "v") {
    if (sig.width > 1 && radix === "bin") {
      let s = "";
      for (let i = sig.width - 1; i >= 0; i--) s += bitChar(w, i);
      return s;
    }
    return l.kind;
  }
  if (sig.width <= 1) return l.v.toString();
  const s = formatValue(l.v, sig.width, radix);
  if (!withSuffix) return s;
  return radix === "hex" ? `${s}h` : radix === "bin" ? `${s}b` : s;
}

/** Numeric value of a word (as the `D(...)` vectors hold it): 0/1, 0.5 for X/Z; a bus's code, NaN with X/Z bits. */
export function numericValue(sig: WaveDigital, w: LogicWord): number {
  const l = levelOf(sig, w);
  if (l.kind === "v") return Number(l.v);
  if (sig.width <= 1) return l.kind === "0" ? 0 : l.kind === "1" ? 1 : 0.5;
  return NaN;
}

/**
 * The next change strictly after `t` (`dir` 1) or the last one strictly
 * before it (`dir` -1), skipping changes that keep the value (several
 * events at one instant); null if there is none.
 */
export function nextEdge(sig: WaveDigital, t: number, dir: 1 | -1): number | null {
  const n = sig.t.length;
  if (dir > 0) {
    for (let k = changeIndex(sig, t) + 1; k < n; k++) if (sig.t[k] > t) return sig.t[k];
    return null;
  }
  // last change time < t
  let k = changeIndex(sig, t);
  while (k >= 1 && sig.t[k] >= t) k--;
  return k >= 1 && sig.t[k] < t ? sig.t[k] : null;
}

/** The change time nearest to `t` within `tol`, or null. */
export function snapEdge(sig: WaveDigital, t: number, tol: number): number | null {
  const k = changeIndex(sig, t);
  let best: number | null = null;
  for (const j of [k, k + 1]) {
    if (j < 1 || j >= sig.t.length) continue;
    const d = Math.abs(sig.t[j] - t);
    if (d <= tol && (best === null || d < Math.abs(best - t))) best = sig.t[j];
  }
  return best;
}

// ---------------------------------------------------------------- engine JSON

/** One signal as `wave_digital` sends it (see `crates/tspice-wave/src/rpc.rs`). */
export interface DigitalJson {
  name: string;
  width: number;
  bits: string[];
  t: (number | null)[];
  /** Numbers up to 52 bits wide, decimal strings for wider buses. */
  a: (number | string)[];
  b: (number | string)[];
}

export function decodeDigital(j: DigitalJson): WaveDigital {
  const n = j.t.length;
  const t = new Float64Array(n);
  const a = new BigUint64Array(n);
  const b = new BigUint64Array(n);
  for (let i = 0; i < n; i++) {
    t[i] = j.t[i] ?? NaN;
    a[i] = BigInt(j.a[i] ?? 0);
    b[i] = BigInt(j.b[i] ?? 0);
  }
  return { name: j.name, width: j.width, bits: j.bits ?? [], t, a, b };
}

/** Attach `wave_digital`'s runs to a dataset (in place; returns it). */
export function attachDigitalJson<T extends WaveDataset>(ds: T, runs: { traces: DigitalJson[] }[]): T {
  runs.forEach((r, i) => {
    const run = ds.runs[i];
    if (run && r.traces.length) run.digital = r.traces.map(decodeDigital);
  });
  return ds;
}

/** A change list as a new signal clipped to start at `t0` (results shown from a time on). */
export function clipDigital(sig: WaveDigital, t0: number): WaveDigital {
  const k = Math.max(0, changeIndex(sig, t0));
  const t = sig.t.slice(k);
  if (t.length) t[0] = Math.max(t[0], t0);
  return { ...sig, t, a: sig.a.slice(k), b: sig.b.slice(k) };
}

/**
 * What a schematic probe of a net plots: `V(net)` becomes `D(net)` when the
 * net is a digital net (its analog node is only a placeholder). A net that
 * analog elements also sit on (meta `MixedNets`, which the engine warns
 * about: they aren't connected to the logic) keeps `V(net)`, what those
 * elements see.
 */
export function probeExpr(ds: WaveDataset, expr: string): string {
  const m = /^\s*V\(\s*([^,()\s]+)\s*\)\s*$/i.exec(expr);
  if (!m) return expr;
  const net = m[1].toLowerCase();
  if ((ds.meta.MixedNets ?? "").toLowerCase().split(/\s+/).includes(net)) return expr;
  const d = `D(${m[1]})`;
  return isDigitalName(ds, d) ? d : expr;
}
