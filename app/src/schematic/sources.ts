/**
 * Independent V/I source specifications: parse the instance attributes
 * (`Value`, `Value2`, `SpiceLine`) into a structured spec, write a spec back,
 * and sample the transient waveform for previews.
 *
 * Behaviour follows `re/docs/spec/elements.md` (sections 9 and 20). User
 * strings are kept as typed; anything the editor doesn't model is preserved
 * verbatim in `extra` (or `raw` for an unmodelled function).
 */

import { parseSpiceNumber } from "./units";

export type SourceFn = "none" | "pulse" | "sine" | "exp" | "sffm" | "pwl" | "pwlfile" | "scopedata" | "table" | "raw";

/** Functions whose arguments are a plain positional list. */
export type ArgFn = "pulse" | "sine" | "exp" | "sffm";

export interface SourceAc {
  amp: string;
  phase: string;
}

/** PWL modifiers: `TIME_SCALE_FACTOR=`, `VALUE_SCALE_FACTOR=` and `REPEAT FOR n`/`REPEAT FOREVER`. */
export interface PwlOptions {
  /** "" (no repeat), "forever", or a repeat count as typed. */
  repeat: string;
  timeScale: string;
  valueScale: string;
}

export interface SourceSpec {
  fn: SourceFn;
  /** Function keyword as written (`SIN`, `pulse`); default spelling when absent. */
  keyword?: string;
  /** Positional arguments of PULSE/SINE/EXP/SFFM, as typed. */
  args: string[];
  /** PWL points as [time, value] strings (time may be `+dt`, relative). */
  pwl: [string, string][];
  /** File name of `PWL file=...` / `PWL SCOPEDATA=...` (quotes kept as typed). */
  pwlFile: string;
  /** PWL modifiers (absent = none). */
  pwlOpts?: PwlOptions;
  /** TABLE pairs (input voltage, output) for fn === "table". */
  table?: [string, string][];
  /** How the table was written: `TABLE(` (default), `tbl=(`, `table=(`; and with commas. */
  tableKw?: string;
  tableComma?: boolean;
  /** Verbatim text of an unmodelled function (fn === "raw"). */
  raw: string;
  /** DC value ("" = none). */
  dc: string;
  /** The DC value was written with the `DC` keyword. */
  dcKeyword?: boolean;
  /** Small-signal AC magnitude and phase, or null. */
  ac: SourceAc | null;
  rser: string;
  cpar: string;
  /** Unmodelled tokens, kept verbatim (e.g. `Trigger=...`, `halfsine`). */
  extra: string;
  /** Current-source `load` flag. */
  load: boolean;
}

export interface FormattedSource {
  value: string;
  value2: string | null;
  spiceLine: string | null;
}

export function emptySpec(): SourceSpec {
  return { fn: "none", args: [], pwl: [], pwlFile: "", raw: "", dc: "", ac: null, rser: "", cpar: "", extra: "", load: false };
}

// ---------------------------------------------------------------- numbers

/** LTspice numbers come from `units.ts` (the port of tspice-units). */
export { parseSpiceNumber };

/** True for a `{...}` expression (valid, but not evaluable here). */
export function isExpression(s: string): boolean {
  return /^\s*\{.*\}\s*$/s.test(s);
}

/** Field check for the editor: empty, a number, or a `{}` expression. */
export function isValidValue(s: string, allowRelative = false): boolean {
  let t = s.trim();
  if (t === "") return true;
  if (allowRelative && t.startsWith("+")) t = t.slice(1);
  return parseSpiceNumber(t) !== null || isExpression(t);
}

// ---------------------------------------------------------------- tokens

interface Tok {
  text: string;
  start: number;
  end: number;
  src: number;
}

const FUNC_WORD = /^[A-Za-z_]\w*$/;

/** Split at top-level whitespace; join `a = b` and `NAME (args)`. */
function tokenize(s: string, src: number): Tok[] {
  const out: Tok[] = [];
  let depth = 0;
  let quote = false;
  let start = -1;
  for (let i = 0; i < s.length; i++) {
    const ch = s[i];
    const ws = /\s/.test(ch);
    if (start < 0) {
      if (ws) continue;
      start = i;
    }
    if (quote) {
      if (ch === '"') quote = false;
      continue;
    }
    if (ch === '"') quote = true;
    else if (ch === "(" || ch === "{" || ch === "[") depth++;
    else if ((ch === ")" || ch === "}" || ch === "]") && depth > 0) depth--;
    else if (ws && depth === 0) {
      out.push({ text: s.slice(start, i), start, end: i, src });
      start = -1;
    }
  }
  if (start >= 0) out.push({ text: s.slice(start), start, end: s.length, src });
  const merged: Tok[] = [];
  for (const t of out) {
    const prev = merged[merged.length - 1];
    if (prev && (t.text.startsWith("=") || prev.text.endsWith("=") || (t.text.startsWith("(") && FUNC_WORD.test(prev.text) && !/^(ac|dc)$/i.test(prev.text)))) {
      merged[merged.length - 1] = { text: s.slice(prev.start, t.end), start: prev.start, end: t.end, src };
    } else merged.push(t);
  }
  return merged;
}

/** Split function arguments at top-level whitespace and commas. */
export function splitArgs(s: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let cur = "";
  for (const ch of s) {
    if (ch === "(" || ch === "{" || ch === "[") depth++;
    else if ((ch === ")" || ch === "}" || ch === "]") && depth > 0) depth--;
    if (depth === 0 && (ch === "," || /\s/.test(ch))) {
      if (cur) out.push(cur);
      cur = "";
    } else cur += ch;
  }
  if (cur) out.push(cur);
  return out;
}

const ARG_FN: Record<string, ArgFn> = { PULSE: "pulse", SINE: "sine", SIN: "sine", EXP: "exp", SFFM: "sffm" };

function isOptionToken(up: string): boolean {
  return up === "AC" || up === "DC" || up === "LOAD" || /^(AC|RSER|CPAR|TRIGGER|TRIPDV|TRIPDT)=/.test(up);
}

function isNumberLike(s: string): boolean {
  return parseSpiceNumber(s) !== null || isExpression(s);
}

function unquoteParens(text: string): string | null {
  const open = text.indexOf("(");
  if (open < 0 || !text.endsWith(")")) return null;
  return text.slice(open + 1, -1);
}

/** The placeholder Value of a fresh voltage/current/load symbol (V, I). */
export function isPlaceholderToken(text: string): boolean {
  return /^[VI]$/i.test(text.trim());
}

/**
 * Parse the attribute texts of an independent source. All three strings are
 * read as one token stream (LTspice concatenates them into the netlist line).
 */
export function parseSourceSpec(value: string, value2?: string, spiceLine?: string): SourceSpec {
  const spec = emptySpec();
  const texts = [value ?? "", value2 ?? "", spiceLine ?? ""];
  const toks = texts.flatMap((t, i) => tokenize(t, i));
  const extra: string[] = [];
  let dcSeen = false;
  for (let i = 0; i < toks.length; i++) {
    const tok = toks[i];
    const text = tok.text;
    const up = text.toUpperCase().replace(/^(\w+)\s*=\s*/, "$1=");
    const kv = (): string => text.slice(text.indexOf("=") + 1).trim();
    const next = toks[i + 1];
    if (up === "DC" && next && isNumberLike(next.text)) {
      spec.dc = next.text;
      spec.dcKeyword = true;
      dcSeen = true;
      i++;
    } else if (up === "AC" && next && isNumberLike(next.text)) {
      const ph = toks[i + 2];
      const phase = ph && ph.src === next.src && isNumberLike(ph.text) ? ph.text : "";
      spec.ac = { amp: next.text, phase };
      i += phase ? 2 : 1;
    } else if (/^AC=/.test(up)) {
      spec.ac = { amp: kv(), phase: "" };
    } else if (/^RSER=/.test(up)) {
      spec.rser = kv();
    } else if (/^CPAR=/.test(up)) {
      spec.cpar = kv();
    } else if (up === "LOAD") {
      spec.load = true;
    } else if (spec.fn === "none" && text.endsWith(")") && ARG_FN[up.slice(0, Math.max(0, up.indexOf("("))).trim()]) {
      const kw = text.slice(0, text.indexOf("(")).trim();
      spec.fn = ARG_FN[kw.toUpperCase()];
      spec.keyword = kw;
      spec.args = splitArgs(unquoteParens(text) ?? "");
    } else if (spec.fn === "none" && /^(TABLE|TBL)\s*=?\s*\(/.test(up) && text.endsWith(")")) {
      const open = text.indexOf("(");
      const nums = splitArgs(text.slice(open + 1, -1));
      spec.fn = "table";
      spec.tableKw = text.slice(0, open).trim();
      spec.tableComma = text.slice(open).includes(",");
      spec.table = [];
      for (let k = 0; k < nums.length; k += 2) spec.table.push([nums[k], nums[k + 1] ?? ""]);
    } else if (spec.fn === "none" && /^PWL\s*(\(|$)/.test(up)) {
      let j = i;
      while (j + 1 < toks.length && toks[j + 1].src === tok.src && !isOptionToken(toks[j + 1].text.toUpperCase().replace(/^(\w+)\s*=\s*/, "$1="))) j++;
      const group = toks.slice(i, j + 1);
      const whole = texts[tok.src].slice(tok.start, group[group.length - 1].end);
      classifyPwl(spec, group, whole);
      i = j;
    } else if (!dcSeen && spec.fn === "none" && spec.dc === "" && isNumberLike(text)) {
      spec.dc = text;
      dcSeen = true;
    } else if (tok.src === 0 && isPlaceholderToken(text)) {
      // The symbol's placeholder Value (V, I) isn't a SPICE token: it must not
      // survive as an "other option" once the user sets a value.
    } else {
      extra.push(text);
    }
  }
  spec.extra = extra.join(" ");
  return spec;
}

function classifyPwl(spec: SourceSpec, _group: Tok[], whole: string): void {
  const kw = whole.slice(0, 3);
  let rest = whole.slice(3).trim();
  const opts: PwlOptions = { repeat: "", timeScale: "", valueScale: "" };
  for (;;) {
    const m = /^(TIME_SCALE_FACTOR|VALUE_SCALE_FACTOR)\s*=\s*(\{[^}]*\}|\S+)\s*/i.exec(rest);
    if (!m) break;
    if (m[1].toUpperCase().startsWith("TIME")) opts.timeScale = m[2];
    else opts.valueScale = m[2];
    rest = rest.slice(m[0].length);
  }
  const rf = /^REPEAT\s+(FOREVER|FOR\s+(\{[^}]*\}|\S+))\s*([\s\S]*?)\s*ENDREPEAT$/i.exec(rest);
  if (rf) {
    opts.repeat = rf[1].toUpperCase() === "FOREVER" ? "forever" : rf[2];
    rest = rf[3];
  }
  const raw = () => {
    spec.fn = "raw";
    spec.raw = whole;
  };
  if (/\bREPEAT\b|\bENDREPEAT\b/i.test(rest)) return raw(); // nested repeats: kept as written
  const keep = opts.repeat || opts.timeScale || opts.valueScale;
  if (rest.startsWith("(") && rest.endsWith(")")) {
    const nums = splitArgs(rest.slice(1, -1));
    const plain = nums.every((n) => !n.includes("=") && /^[+\-−.\d{]/.test(n));
    if (!plain || nums.length % 2 !== 0) return raw();
    spec.fn = "pwl";
    spec.keyword = kw;
    spec.pwl = [];
    for (let k = 0; k < nums.length; k += 2) spec.pwl.push([nums[k], nums[k + 1]]);
    if (keep) spec.pwlOpts = opts;
    return;
  }
  const f = /^(file|scopedata)\s*=\s*("[^"]*"|\S+)$/i.exec(rest);
  if (f) {
    spec.fn = f[1].toLowerCase() === "file" ? "pwlfile" : "scopedata";
    spec.keyword = kw;
    spec.pwlFile = f[2];
    if (keep) spec.pwlOpts = opts;
    return;
  }
  raw();
}

// ---------------------------------------------------------------- format

const DEFAULT_KW: Record<SourceFn, string> = {
  none: "",
  pulse: "PULSE",
  sine: "SINE",
  exp: "EXP",
  sffm: "SFFM",
  pwl: "PWL",
  pwlfile: "PWL",
  scopedata: "PWL",
  table: "TABLE",
  raw: "",
};

/** Minimum argument count written for each function (blanks filled with 0). */
const MIN_ARGS: Record<ArgFn, number> = { pulse: 5, sine: 0, exp: 0, sffm: 0 };

/** The function part of the Value text (empty for "none"). */
export function formatFunction(spec: SourceSpec): string {
  const kw = spec.keyword || DEFAULT_KW[spec.fn];
  switch (spec.fn) {
    case "none":
      return "";
    case "raw":
      return spec.raw.trim();
    case "pwlfile":
    case "scopedata": {
      const f = spec.pwlFile.trim();
      const body = `${spec.fn === "pwlfile" ? "file" : "SCOPEDATA"}=${/\s/.test(f) && !f.startsWith('"') ? `"${f}"` : f}`;
      return pwlWrap(kw, body, spec.pwlOpts, true);
    }
    case "pwl": {
      const pts = spec.pwl.filter(([t, v]) => t.trim() !== "" || v.trim() !== "").map(([t, v]) => `${t.trim() || "0"} ${v.trim() || "0"}`);
      return pwlWrap(kw, `(${pts.join(" ")})`, spec.pwlOpts, false);
    }
    case "table": {
      const sep = spec.tableComma ? "," : " ";
      const pts = (spec.table ?? []).filter(([a, b]) => a.trim() !== "" || b.trim() !== "").map(([a, b]) => `${a.trim() || "0"}${sep}${b.trim() || "0"}`);
      return `${spec.tableKw || kw}(${pts.join(sep)})`;
    }
    default: {
      const args = spec.args.map((a) => a.trim());
      while (args.length && args[args.length - 1] === "") args.pop();
      while (args.length < MIN_ARGS[spec.fn]) args.push("");
      return `${kw}(${args.map((a) => a || "0").join(" ")})`;
    }
  }
}

/** `PWL [TIME_SCALE_FACTOR=] [VALUE_SCALE_FACTOR=] [REPEAT …] body [ENDREPEAT]`. */
function pwlWrap(kw: string, body: string, o: PwlOptions | undefined, spaced: boolean): string {
  const head: string[] = [kw];
  if (o?.timeScale.trim()) head.push(`TIME_SCALE_FACTOR=${o.timeScale.trim()}`);
  if (o?.valueScale.trim()) head.push(`VALUE_SCALE_FACTOR=${o.valueScale.trim()}`);
  const rep = o?.repeat.trim() ?? "";
  if (rep) head.push(rep.toLowerCase() === "forever" ? "REPEAT FOREVER" : `REPEAT FOR ${rep}`);
  const plain = head.length === 1 && !spaced;
  return plain ? `${kw}${body}` : `${head.join(" ")} ${body}${rep ? " ENDREPEAT" : ""}`;
}

/** Write a spec back to the three attribute texts (null = attribute not needed). */
export function formatSourceSpec(spec: SourceSpec): FormattedSource {
  const parts: string[] = [];
  const dc = spec.dc.trim();
  const fn = formatFunction(spec);
  if (dc) parts.push(fn || spec.dcKeyword ? `DC ${dc}` : dc);
  if (fn) parts.push(fn);
  if (spec.extra.trim()) parts.push(spec.extra.trim());
  if (spec.load) parts.push("load");
  let value2: string | null = null;
  if (spec.ac && (spec.ac.amp.trim() || spec.ac.phase.trim())) {
    const ph = spec.ac.phase.trim();
    value2 = `AC ${spec.ac.amp.trim() || "0"}${ph ? ` ${ph}` : ""}`;
  }
  const sl = [spec.rser.trim() && `Rser=${spec.rser.trim()}`, spec.cpar.trim() && `Cpar=${spec.cpar.trim()}`].filter(Boolean).join(" ");
  return { value: parts.join(" "), value2, spiceLine: sl || null };
}

/** Parse pasted two-column text (time/value per line, or a flat list) into points. */
export function parsePointText(text: string): [string, string][] {
  const nums = text
    .split(/\r?\n/)
    .filter((l) => !/^\s*[*#;]/.test(l))
    .flatMap((l) => l.split(/[\s,;]+/))
    .map((s) => s.trim())
    .filter((s) => s !== "");
  const out: [string, string][] = [];
  for (let i = 0; i + 1 < nums.length; i += 2) out.push([nums[i], nums[i + 1]]);
  if (nums.length % 2 === 1) out.push([nums[nums.length - 1], ""]);
  return out;
}

// ---------------------------------------------------------------- sampling

export interface SourceSamples {
  t: number[];
  v: number[];
  /** Time window actually sampled. */
  tStop: number;
  /** Why the waveform couldn't be evaluated (t and v are empty). */
  error?: string;
}

interface Prepared {
  at: (t: number) => number;
  corners: number[];
  /** Minimum uniform sample count needed to resolve the waveform. */
  minSamples: number;
}

class EvalError extends Error {}

/** Numeric argument: undefined when blank, throws on unevaluable text. */
function arg(args: string[], i: number): number | undefined {
  const s = (args[i] ?? "").trim();
  if (s === "") return undefined;
  const v = parseSpiceNumber(s);
  if (v === null) throw new EvalError(isExpression(s) ? `Preview can't evaluate ${s}` : `"${s}" is not a number`);
  return v;
}

/** A time window that shows the interesting part of the waveform. */
export function autoWindow(spec: SourceSpec): number {
  try {
    return autoWindowInner(spec);
  } catch {
    return 1;
  }
}

function positive(x: number | undefined): number | undefined {
  return x !== undefined && x > 0 && Number.isFinite(x) ? x : undefined;
}

function autoWindowInner(spec: SourceSpec): number {
  const a = spec.args;
  let w: number;
  switch (spec.fn) {
    case "pulse": {
      const td = Math.max(0, arg(a, 2) ?? 0);
      const tr = Math.max(0, arg(a, 3) ?? 0);
      const tf = Math.max(0, arg(a, 4) ?? 0);
      const ton = positive(arg(a, 5));
      const per = positive(arg(a, 6));
      const nc = positive(arg(a, 7));
      if (per) w = td + per * (nc !== undefined ? Math.min(nc, 3) + 0.5 : 2.5);
      else if (ton !== undefined) w = (td + tr + ton + tf) * 1.3;
      else w = td + Math.max(tr, td * 0.3) * 4;
      break;
    }
    case "sine": {
      const td = Math.max(0, arg(a, 3) ?? 0);
      const f = positive(arg(a, 2));
      const nc = positive(arg(a, 6));
      if (f) w = td + (nc !== undefined ? Math.min(nc + 1, 3) : 3) / f;
      else w = td > 0 ? td * 2 : 1;
      break;
    }
    case "exp": {
      const td1 = Math.max(0, arg(a, 2) ?? 0);
      const tau1 = positive(arg(a, 3));
      const td2 = positive(arg(a, 4));
      const tau2 = positive(arg(a, 5));
      const rise = td2 ?? td1 + 5 * (tau1 ?? 0);
      w = rise + 5 * (tau2 ?? tau1 ?? 0);
      if (td2 !== undefined && tau2 === undefined && tau1 === undefined) w = td2 * 2;
      break;
    }
    case "sffm": {
      const fc = positive(arg(a, 2));
      const fs = positive(arg(a, 4));
      w = fs ? 2 / fs : fc ? 5 / fc : 1;
      break;
    }
    case "pwl": {
      const pts = pwlNumbers(spec.pwl);
      const ts = arg([spec.pwlOpts?.timeScale ?? ""], 0) ?? 1;
      const last = pts.length ? pts[pts.length - 1][0] * ts : 0;
      const rep = spec.pwlOpts?.repeat.trim().toLowerCase() ?? "";
      const n = rep === "forever" ? 3 : rep ? Math.min(Math.max(1, Math.round(arg([rep], 0) ?? 1)), 5) : 1;
      w = last > 0 ? last * n * 1.1 : 1;
      break;
    }
    default:
      w = 1;
  }
  return Number.isFinite(w) && w > 0 ? w : 1;
}

function pwlNumbers(points: [string, string][]): [number, number][] {
  const out: [number, number][] = [];
  let prev = 0;
  for (const [ts, vs] of points) {
    if (ts.trim() === "" && vs.trim() === "") continue;
    let t = ts.trim();
    const rel = t.startsWith("+");
    if (rel) t = t.slice(1);
    const tn = arg([t], 0) ?? 0;
    const vn = arg([vs], 0) ?? 0;
    const time = rel ? prev + tn : tn;
    if (out.length && time < prev) throw new EvalError("PWL times must not decrease");
    out.push([time, vn]);
    prev = time;
  }
  return out;
}

/**
 * PWL points with the scale factors and repeats applied (each repetition
 * starts where the previous one ended, re/docs/spec/answers.md).
 */
export function pwlPoints(spec: SourceSpec, tStop: number): [number, number][] {
  const base = pwlNumbers(spec.pwl);
  const o = spec.pwlOpts;
  const ts = arg([o?.timeScale ?? ""], 0) ?? 1;
  const vs = arg([o?.valueScale ?? ""], 0) ?? 1;
  const pts = base.map(([t, v]) => [t * ts, v * vs] as [number, number]);
  const rep = o?.repeat.trim().toLowerCase() ?? "";
  if (!rep || pts.length < 2) return pts;
  const span = pts[pts.length - 1][0];
  if (!(span > 0)) return pts;
  const count = rep === "forever" ? Math.min(10000, Math.ceil(tStop / span) + 1) : Math.max(1, Math.round(arg([rep], 0) ?? 1));
  const out: [number, number][] = [];
  for (let k = 0; k < count; k++) for (const [t, v] of pts) if (!(k > 0 && t === pts[0][0] && t === 0)) out.push([t + k * span, v]);
  return out;
}

function prepare(spec: SourceSpec, tStop: number): Prepared {
  const a = spec.args;
  switch (spec.fn) {
    case "none": {
      const dc = arg([spec.dc], 0) ?? 0;
      return { at: () => dc, corners: [], minSamples: 2 };
    }
    case "pulse": {
      const v1 = arg(a, 0) ?? 0;
      const v2 = arg(a, 1) ?? 0;
      const td = Math.max(0, arg(a, 2) ?? 0);
      const tr = Math.max(0, arg(a, 3) ?? 0);
      const tf = Math.max(0, arg(a, 4) ?? 0);
      const ton = Math.max(0, arg(a, 5) ?? Infinity);
      const per = positive(arg(a, 6)) ?? Infinity;
      const nc = positive(arg(a, 7)) ?? Infinity;
      const at = (t: number) => {
        if (t < td) return v1;
        let tt = t - td;
        if (Number.isFinite(per)) {
          const k = Math.floor(tt / per);
          if (k >= nc) return v1;
          tt -= k * per;
        }
        if (tt < tr) return v1 + ((v2 - v1) * tt) / tr;
        if (tt < tr + ton) return v2;
        if (tt < tr + ton + tf) return v2 + ((v1 - v2) * (tt - tr - ton)) / tf;
        return v1;
      };
      const corners: number[] = [];
      for (let k = 0; k < Math.min(nc, 5000); k++) {
        const s = td + (Number.isFinite(per) ? k * per : 0);
        if (s > tStop) break;
        corners.push(s, s + tr, s + tr + ton, s + tr + ton + tf);
        if (!Number.isFinite(per)) break;
      }
      return { at, corners, minSamples: 2 };
    }
    case "sine": {
      const vo = arg(a, 0) ?? 0;
      const va = arg(a, 1) ?? 0;
      const f = positive(arg(a, 2)) ?? 1 / tStop;
      const td = Math.max(0, arg(a, 3) ?? 0);
      const theta = arg(a, 4) ?? 0;
      const phi = ((arg(a, 5) ?? 0) * Math.PI) / 180;
      const nc = positive(arg(a, 6));
      const tEnd = nc !== undefined ? nc / f : Infinity;
      const at = (t: number) => {
        if (t < td) return vo + va * Math.sin(phi);
        const tt = Math.min(t - td, tEnd);
        return vo + va * Math.exp(-tt * theta) * Math.sin(2 * Math.PI * f * tt + phi);
      };
      return { at, corners: [td, td + tEnd], minSamples: Math.ceil(tStop * f * 40) };
    }
    case "exp": {
      const v1 = arg(a, 0) ?? 0;
      const v2 = arg(a, 1) ?? 0;
      const tstep = tStop / 50;
      const td1 = Math.max(0, arg(a, 2) ?? 0);
      const tau1 = arg(a, 3) ?? tstep;
      const td2 = arg(a, 4) ?? td1 + tstep;
      const tau2 = arg(a, 5) ?? tstep;
      const rise = (x: number, tau: number) => (x <= 0 ? 0 : tau > 0 ? 1 - Math.exp(-x / tau) : 1);
      const at = (t: number) => {
        if (t < td1) return v1;
        let v = v1 + (v2 - v1) * rise(t - td1, tau1);
        if (t >= td2) v -= (v2 - v1) * rise(t - td2, tau2);
        return v;
      };
      return { at, corners: [td1, td2], minSamples: 2 };
    }
    case "sffm": {
      const vo = arg(a, 0) ?? 0;
      const va = arg(a, 1) ?? 0;
      const fc = positive(arg(a, 2)) ?? 1 / tStop;
      const mdi = arg(a, 3) ?? 0;
      const fs = positive(arg(a, 4)) ?? 1 / tStop;
      const at = (t: number) => vo + va * Math.sin(2 * Math.PI * fc * t + mdi * Math.sin(2 * Math.PI * fs * t));
      return { at, corners: [], minSamples: Math.ceil(tStop * (fc * (1 + Math.abs(mdi) * (fs / fc)) + fs) * 24) };
    }
    case "pwl": {
      const pts = pwlPoints(spec, tStop);
      if (!pts.length) throw new EvalError("Add at least one point");
      const at = (t: number) => {
        if (t < pts[0][0]) return pts[0][1];
        // Last point at or before t (a step at equal times takes the later value).
        let lo = 0;
        let hi = pts.length - 1;
        if (t >= pts[hi][0]) return pts[hi][1];
        while (hi - lo > 1) {
          const mid = (lo + hi) >> 1;
          if (pts[mid][0] <= t) lo = mid;
          else hi = mid;
        }
        const [t0, v0] = pts[lo];
        const [t1, v1] = pts[lo + 1];
        return t1 > t0 ? v0 + ((v1 - v0) * (t - t0)) / (t1 - t0) : v1;
      };
      return { at, corners: pts.map((p) => p[0]), minSamples: 2 };
    }
    case "pwlfile":
    case "scopedata":
      throw new EvalError("The points are read from the file when the simulation runs");
    case "table":
      throw new EvalError("A table maps the voltage across the source to its output; there is no time waveform");
    case "raw":
      throw new EvalError("No preview for this function");
  }
}

/** Evaluate the transient value of a source at one time (NaN if not evaluable). */
export function sourceValueAt(spec: SourceSpec, t: number, tStop?: number): number {
  try {
    return prepare(spec, tStop && tStop > 0 ? tStop : autoWindow(spec)).at(t);
  } catch {
    return NaN;
  }
}

/**
 * Sample the transient waveform over [0, tStop] (an automatic window when
 * tStop is omitted). Corners of piecewise-linear functions are included
 * exactly, with a sample just before each so steps draw vertically.
 */
export function sampleSource(spec: SourceSpec, tStop?: number, n = 400): SourceSamples {
  const stop = tStop && tStop > 0 ? tStop : autoWindow(spec);
  let p: Prepared;
  try {
    p = prepare(spec, stop);
  } catch (e) {
    if (e instanceof EvalError) return { t: [], v: [], tStop: stop, error: e.message };
    throw e;
  }
  const count = Math.max(2, Math.min(20000, Math.max(n, p.minSamples)));
  const ts: number[] = [];
  for (let i = 0; i < count; i++) ts.push((stop * i) / (count - 1));
  const eps = stop * 1e-9;
  for (const c of p.corners) {
    if (!(c > 0 && c < stop) || !Number.isFinite(c)) continue;
    ts.push(c - eps, c);
  }
  ts.sort((x, y) => x - y);
  const t: number[] = [];
  const v: number[] = [];
  for (const x of ts) {
    if (t.length && x === t[t.length - 1]) continue;
    t.push(x);
    v.push(p.at(x));
  }
  return { t, v, tStop: stop };
}
