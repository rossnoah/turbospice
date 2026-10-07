/**
 * LTspice numbers in the app: a TypeScript port of `crates/tspice-units`
 * (parse) so editors can validate as the user types, plus the value hints
 * the component editors show ("= 4.7 kΩ") and the `M` = milli trap.
 *
 * Both implementations are checked against the same vectors
 * (`crates/tspice-units/tests/vectors.txt`). Pure module.
 */

/** Engineering multipliers, longest match first (as in tspice-units). */
const MULTIPLIERS: [string, number][] = [
  ["meg", 6],
  ["mil", NaN],
  ["t", 12],
  ["g", 9],
  ["k", 3],
  ["m", -3],
  ["u", -6],
  ["µ", -6],
  ["μ", -6],
  ["n", -9],
  ["p", -12],
  ["f", -15],
];

/** Characters that may continue a number's ignored tail (`10uF`, `10Ω`). */
export function isTailChar(c: string): boolean {
  if (/^[\p{L}\p{N}_]$/u.test(c)) return true;
  const code = c.codePointAt(0) ?? 0;
  return code > 0x7f && !/\s/u.test(c) && c !== "−";
}

/** `v` times 10^e, rounded as the decimal literal would be (`10µ` is exactly 1e-5). */
function scaleExact(v: number, e: number): number {
  if (v === 0 || !Number.isFinite(v)) return v * Math.pow(10, e);
  const [m, x] = v.toExponential().split("e");
  return Number(`${m}e${Number(x) + e}`);
}

function matchMultiplier(s: string): { exp: number; len: number; text: string } | null {
  const lower = s.toLowerCase();
  for (const [name, exp] of MULTIPLIERS) {
    if (lower.startsWith(name)) return { exp, len: name.length, text: s.slice(0, name.length) };
  }
  return null;
}

export interface Scanned {
  value: number;
  /** Characters consumed, including an ignored tail. */
  len: number;
  /** Length of the number proper. */
  numberLen: number;
  /** The `3k4` form was used. */
  embedded: boolean;
  /** The multiplier as typed (`M`, `meg`, `k`), or "". */
  multiplier: string;
}

/** Scan a number at the start of `s` (no leading whitespace). null: not a number; "error": bad tail after `3k4`. */
export function scanNumber(s: string, allowSign = true): Scanned | "error" | null {
  let i = 0;
  let neg = false;
  if (allowSign) {
    if (s.startsWith("−")) {
      neg = true;
      i = 1;
    } else if (s[0] === "+" || s[0] === "-") {
      neg = s[0] === "-";
      i = 1;
    }
  }
  const mantStart = i;
  let sawDigit = false;
  while (i < s.length && s[i] >= "0" && s[i] <= "9") {
    i++;
    sawDigit = true;
  }
  if (s[i] === ".") {
    const save = i;
    i++;
    let frac = false;
    while (i < s.length && s[i] >= "0" && s[i] <= "9") {
      i++;
      frac = true;
    }
    if (!sawDigit && !frac) i = save;
    sawDigit ||= frac;
  }
  if (!sawDigit) return null;
  let expEnd = i;
  if (s[i] === "e" || s[i] === "E") {
    let j = i + 1;
    if (s[j] === "+" || s[j] === "-") j++;
    const ds = j;
    while (j < s.length && s[j] >= "0" && s[j] <= "9") j++;
    if (j > ds) {
      expEnd = j;
      i = j;
    }
  }
  const base = Number(s.slice(mantStart, expEnd));
  if (!Number.isFinite(base)) return null;
  let value = base;
  let embedded = false;
  let numberLen = i;
  let multiplier = "";
  const m = matchMultiplier(s.slice(i));
  if (m) {
    multiplier = m.text;
    i += m.len;
    const ds = i;
    while (i < s.length && s[i] >= "0" && s[i] <= "9") i++;
    const apply = (x: number) => (Number.isNaN(m.exp) ? x * 25.4e-6 : scaleExact(x, m.exp));
    if (i > ds) {
      embedded = true;
      value = apply(base + Number(`0.${s.slice(ds, i)}`));
      numberLen = i;
      const c = [...s.slice(i)][0];
      if (c !== undefined && (isTailChar(c) || c === ".")) return "error";
    } else {
      value = apply(base);
      numberLen = i;
    }
  }
  let len = i;
  if (!embedded) {
    for (const c of s.slice(i)) {
      if (!isTailChar(c)) break;
      len += c.length;
    }
  }
  return { value: neg ? -value : value, len, numberLen, embedded, multiplier };
}

/** Parse a whole token as an LTspice number (`1k`, `10uF`, `3k4`); null if it isn't one. */
export function parseSpiceNumber(text: string): number | null {
  const t = text.trim();
  if (!t) return null;
  const sc = scanNumber(t);
  if (sc === null || sc === "error" || sc.len !== t.length) return null;
  return sc.value;
}

// ---------------------------------------------------------------- formatting

/** C's `%.*g`. */
export function formatG(v: number, precision: number): string {
  if (Number.isNaN(v)) return "nan";
  if (!Number.isFinite(v)) return v > 0 ? "inf" : "-inf";
  const p = Math.max(1, precision);
  if (v === 0) return Object.is(v, -0) ? "-0" : "0";
  const e = v.toExponential(p - 1);
  const [mant, xs] = e.split("e");
  const exp = Number(xs);
  const trim = (s: string) => (s.includes(".") ? s.replace(/0+$/, "").replace(/\.$/, "") : s);
  if (exp < -4 || exp >= p) return `${trim(mant)}e${exp < 0 ? "-" : "+"}${String(Math.abs(exp)).padStart(2, "0")}`;
  return trim(v.toFixed(Math.max(0, p - 1 - exp)));
}

/** tspice-units `format_eng`: `1k`, `2.2Meg`, `10µ`. */
export function formatEngSpice(v: number, digits = 6): string {
  if (!Number.isFinite(v)) return formatG(v, digits);
  if (v === 0) return "0";
  const a = Math.abs(v);
  const table: [number, string][] = [
    [1e12, "T"],
    [1e9, "G"],
    [1e6, "Meg"],
    [1e3, "k"],
    [1, ""],
    [1e-3, "m"],
    [1e-6, "µ"],
    [1e-9, "n"],
    [1e-12, "p"],
  ];
  let chosen: [number, string] | null = null;
  for (const [scale, suf] of table) {
    const r = Number(formatG(a / scale, digits));
    if (r >= 1 && r < 1000) {
      chosen = [scale, suf];
      break;
    }
  }
  if (!chosen && a >= 1e-18 && a < 1e-12) chosen = [1e-15, "f"];
  return chosen ? formatG(v / chosen[0], digits) + chosen[1] : formatG(v, digits);
}

/** A human hint for a value: `4.7 kΩ`, `1 mH`, `10 MΩ` (SI prefixes, with a space). */
export function siText(v: number, unit: string, digits = 4): string {
  if (!Number.isFinite(v)) return String(v);
  if (v === 0) return `0 ${unit}`.trim();
  const pre: [number, string][] = [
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
  ];
  const a = Math.abs(v);
  let [s, p] = pre[pre.length - 1];
  for (const [sc, pf] of pre) {
    if (a >= sc * 0.99999999) {
      s = sc;
      p = pf;
      break;
    }
  }
  let n = (v / s).toPrecision(digits);
  if (n.includes("e")) n = String(Number(n));
  if (n.includes(".")) n = n.replace(/0+$/, "").replace(/\.$/, "");
  return `${n} ${p}${unit}`.trim();
}

// ---------------------------------------------------------------- value checks

export type ValueKind = "empty" | "number" | "param" | "behavioural" | "text";

/** What a value field holds: a number, a `{param}` expression, a behavioural `R=`/`Q=`/`Flux=` form, or other text. */
export function classifyValue(text: string): ValueKind {
  const t = text.trim();
  if (!t) return "empty";
  if (/^(r|q|flux|c|l|i|v)\s*=/i.test(t)) return "behavioural";
  if (parseSpiceNumber(t) !== null) return "number";
  if (/^\{.*\}$/s.test(t)) return "param";
  if (/[{}()]/.test(t) || /\b[vi]\s*\(/i.test(t)) return "behavioural";
  return "text";
}

export interface ValueHint {
  /** "= 4.7 kΩ" style text, or null when there's nothing to say. */
  text: string | null;
  /** A warning (e.g. the M = milli trap); the value still saves. */
  warning: string | null;
  /** A corrected value for a one-click fix. */
  fix: string | null;
}

/** Device kinds that get the milli warning on a bare `M`. */
export type TrapKind = "res" | "cap" | "ind" | "other";

/**
 * The parsed-value hint for a field, with the `M` trap: in SPICE `1M` is
 * one milli, not mega. Resistors and inductors warn on any bare `M`;
 * capacitors only when the result would still be absurd (above 1 F).
 */
export function valueHint(text: string, unit: string, kind: TrapKind = "other"): ValueHint {
  const t = text.trim();
  const none: ValueHint = { text: null, warning: null, fix: null };
  if (!t) return none;
  const sc = scanNumber(t);
  if (sc === null || sc === "error" || sc.len !== t.length) return none;
  const hint: ValueHint = { text: `= ${siText(sc.value, unit)}`, warning: null, fix: null };
  if (sc.multiplier === "M" && (kind === "res" || kind === "ind" || (kind === "cap" && Math.abs(sc.value) > 1))) {
    const at = t.indexOf("M");
    const fixText = `${t.slice(0, at)}Meg${t.slice(at + 1)}`;
    const fixed = parseSpiceNumber(fixText);
    hint.warning = `M means milli (${siText(sc.value, unit)}). For mega, write Meg.`;
    hint.fix = fixed !== null ? fixText : null;
  }
  return hint;
}
