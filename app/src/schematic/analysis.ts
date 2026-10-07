/**
 * Pure model of the analysis directives (.tran .ac .dc .noise .tf .op) and of
 * `.step`, used by the Configure Analysis and .step dialogs.
 *
 * Parsing keeps every number as the user's own string (never reformatted) and
 * remembers how keywords were spelled, so `formatX(parseX(line)) === line` for
 * any canonical (single-space separated) input. Anything we don't understand
 * makes the parser return null so the caller can fall back to raw text.
 */

export type SweepType = "lin" | "oct" | "dec" | "list";
export const SWEEP_TYPES: SweepType[] = ["lin", "oct", "dec", "list"];

interface Base {
  /** Original spelling of keyword tokens, keyed by lowercase (".TRAN", "DEC", "LIST"...). */
  spell?: Record<string, string>;
  /** Trailing `; comment` (including its leading whitespace). */
  comment?: string;
}

export type TranFlag = "startup" | "steady" | "nodiscard" | "step" | "uic" | "convreport";
export const TRAN_FLAGS: TranFlag[] = ["startup", "steady", "nodiscard", "step", "uic", "convreport"];
export type TranFlags = Record<TranFlag, boolean>;

export interface TranAnalysis extends Base {
  kind: "tran";
  /** Legacy first argument (`.tran Tstep Tstop ...`); undefined for the one-number form. */
  tstep?: string;
  stop: string;
  start?: string;
  maxStep?: string;
  flags: TranFlags;
  /** Unknown trailing tokens (loadstate=..., savestate, ...), kept verbatim. */
  extra: string[];
  /** Original trailing tokens, used to keep their order and case on output. */
  order?: string[];
}

export interface AcAnalysis extends Base {
  kind: "ac";
  sweep: SweepType;
  points: string;
  fstart: string;
  fstop: string;
  list?: string[];
}

export interface DcSweep {
  source: string;
  sweep: SweepType;
  start: string;
  stop: string;
  /** Step size for lin; points per octave/decade for oct/dec. */
  incr: string;
  list?: string[];
  /** The `lin` keyword was written out explicitly. */
  explicitType?: boolean;
}

export interface DcAnalysis extends Base {
  kind: "dc";
  sweeps: DcSweep[];
}

export interface NoiseAnalysis extends Base {
  kind: "noise";
  /** `V(out)` or `V(out,ref)`, as written. */
  output: string;
  input: string;
  sweep: SweepType;
  points: string;
  fstart: string;
  fstop: string;
  list?: string[];
}

export interface TfAnalysis extends Base {
  kind: "tf";
  /** `V(a)`, `V(a,b)` or `I(Vx)`, as written. */
  output: string;
  source: string;
}

export interface OpAnalysis extends Base {
  kind: "op";
}

/**
 * `.fra [Tstart=] [dTmax=] [Tstep=] [Tstop=] [uic] [startup] [convreport]
 * [loadstate[=f]] [savestate[=f]] [savestatetime=t]`: every argument is a
 * keyword, so the tokens are kept verbatim and read/written with
 * `getOption`/`setOption`/`setFlag`.
 */
export interface FraAnalysis extends Base {
  kind: "fra";
  tokens: string[];
}

export type Analysis = TranAnalysis | AcAnalysis | DcAnalysis | NoiseAnalysis | TfAnalysis | OpAnalysis | FraAnalysis;
export type AnalysisKind = Analysis["kind"];
export const ANALYSIS_KINDS: AnalysisKind[] = ["tran", "ac", "dc", "noise", "tf", "op", "fra"];

/** Keyword arguments `.fra` accepts (lowercase). */
export const FRA_OPTIONS = ["tstart", "dtmax", "tstep", "tstop", "loadstate", "savestate", "savestatetime"] as const;
export const FRA_FLAGS = ["uic", "startup", "convreport"] as const;

// ------------------------------------------------------------------ keyword options

/**
 * Value of `key=value` (or "" for a bare `key`) among directive tokens; undefined when absent.
 * Keys compare case-insensitively.
 */
export function getOption(tokens: readonly string[], key: string): string | undefined {
  const k = key.toLowerCase();
  for (const t of tokens) {
    const eq = t.indexOf("=");
    const name = (eq < 0 ? t : t.slice(0, eq)).toLowerCase();
    if (name === k) return eq < 0 ? "" : t.slice(eq + 1);
  }
  return undefined;
}

/**
 * Set `key=value` in place (keeping the key's spelling), as a bare `key`
 * when value is "", or remove it when value is undefined. New keys are
 * appended spelled as `spelled`.
 */
export function setOption(tokens: readonly string[], key: string, value: string | undefined, spelled = key): string[] {
  const k = key.toLowerCase();
  const out: string[] = [];
  let done = false;
  for (const t of tokens) {
    const eq = t.indexOf("=");
    const name = eq < 0 ? t : t.slice(0, eq);
    if (name.toLowerCase() !== k) {
      out.push(t);
      continue;
    }
    if (done || value === undefined) continue;
    out.push(value === "" ? name : `${name}=${value.trim()}`);
    done = true;
  }
  if (!done && value !== undefined) out.push(value === "" ? spelled : `${spelled}=${value.trim()}`);
  return out;
}

/** True when a bare flag word is present. */
export function hasFlag(tokens: readonly string[], flag: string): boolean {
  return tokens.some((t) => t.toLowerCase() === flag.toLowerCase());
}

/** Add or remove a bare flag word. */
export function setFlag(tokens: readonly string[], flag: string, on: boolean): string[] {
  const rest = tokens.filter((t) => t.toLowerCase() !== flag.toLowerCase());
  return on ? (hasFlag(tokens, flag) ? [...tokens] : [...rest, flag]) : rest;
}

// ------------------------------------------------------------------ numbers

const SUFFIX: [string, number][] = [
  ["meg", 1e6],
  ["mil", 25.4e-6],
  ["t", 1e12],
  ["g", 1e9],
  ["k", 1e3],
  ["m", 1e-3],
  ["u", 1e-6],
  ["µ", 1e-6],
  ["μ", 1e-6],
  ["n", 1e-9],
  ["p", 1e-12],
  ["f", 1e-15],
];

/**
 * Parse an LTspice number: `10k`, `1meg`, `2.2u`, `1e-3`, `3k3` (= 3.3k),
 * `1MHz` (M is milli; trailing letters are ignored). Returns null otherwise.
 */
export function parseSpiceNumber(text: string): number | null {
  const m = /^([+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?)(.*)$/i.exec(text.trim());
  if (!m) return null;
  let v = parseFloat(m[1]);
  const rest = m[2].toLowerCase();
  if (!rest) return v;
  for (const [s, mult] of SUFFIX) {
    if (!rest.startsWith(s)) continue;
    const after = rest.slice(s.length);
    // "3k3" style: digits after the suffix are the fractional part.
    const frac = /^(\d+)/.exec(after);
    if (frac && !m[1].includes(".") && !/e/i.test(m[1])) v = parseFloat(`${m[1]}.${frac[1]}`);
    else if (!/^[a-zµμ]*$/.test(after)) return null;
    return v * mult;
  }
  return /^[a-z]+$/.test(rest) ? v : null;
}

/** True for things that may stand where a number goes: an LTspice number or a `{expression}`. */
export function isValueLike(text: string): boolean {
  const t = text.trim();
  if (/^\{.*\}$/.test(t)) return true;
  return parseSpiceNumber(t) !== null;
}

/** Cheap check used to end a `list` of values: starts like a number or an expression. */
function looksLikeValue(t: string): boolean {
  return /^[+-]?(?:\d|\.\d)/.test(t) || /^[{'(]/.test(t);
}

// ------------------------------------------------------------------ tokens

interface Tokens {
  toks: string[];
  comment?: string;
}

/** Split on whitespace outside (), {}, '' and stop at a `;` comment. */
function tokenize(line: string): Tokens {
  const toks: string[] = [];
  let cur = "";
  let depth = 0;
  let quote = false;
  let comment: string | undefined;
  for (let i = 0; i < line.length; i++) {
    const c = line[i];
    if (!quote && depth === 0 && c === ";") {
      // keep the whitespace before the ';'
      let j = i;
      while (j > 0 && /\s/.test(line[j - 1])) j--;
      comment = line.slice(j);
      break;
    }
    if (c === "'") quote = !quote;
    else if (!quote && (c === "(" || c === "{")) depth++;
    else if (!quote && (c === ")" || c === "}")) depth = Math.max(0, depth - 1);
    if (!quote && depth === 0 && /\s/.test(c)) {
      if (cur) toks.push(cur);
      cur = "";
    } else cur += c;
  }
  if (cur) toks.push(cur);
  return { toks, comment: comment?.trimEnd() || undefined };
}

class Speller {
  map: Record<string, string> = {};
  /** Record the spelling of a keyword token and return its lowercase form. */
  note(tok: string): string {
    const k = tok.toLowerCase();
    if (tok !== k) this.map[k] = tok;
    return k;
  }
  get(): Record<string, string> | undefined {
    return Object.keys(this.map).length ? this.map : undefined;
  }
}

function kw(spell: Record<string, string> | undefined, word: string): string {
  return spell?.[word] ?? word;
}

function finish<T extends Base>(a: T, sp: Speller, comment: string | undefined): T {
  const spell = sp.get();
  if (spell) a.spell = spell;
  if (comment) a.comment = comment;
  return a;
}

function isSweepWord(t: string): t is "lin" | "oct" | "dec" {
  return t === "lin" || t === "oct" || t === "dec";
}

const empty = (s: string | undefined): boolean => s === undefined || s.trim() === "";

// ------------------------------------------------------------------ parse

/** Frequency sweep shared by .ac and .noise: `<oct|dec|lin> N f1 f2` or `list f...`. */
function parseFreqSweep(toks: string[], i: number, sp: Speller) {
  if (i >= toks.length) return null;
  const t = sp.note(toks[i]);
  if (t === "list") {
    const list = toks.slice(i + 1);
    if (!list.length) return null;
    return { sweep: "list" as SweepType, points: "", fstart: "", fstop: "", list };
  }
  if (!isSweepWord(t) || toks.length !== i + 4) return null;
  return { sweep: t as SweepType, points: toks[i + 1], fstart: toks[i + 2], fstop: toks[i + 3] };
}

function parseTran(toks: string[]): TranAnalysis | null {
  const nums: string[] = [];
  const order: string[] = [];
  const extra: string[] = [];
  const flags: TranFlags = { startup: false, steady: false, nodiscard: false, step: false, uic: false, convreport: false };
  for (const tok of toks) {
    const low = tok.toLowerCase();
    const isFlag = (TRAN_FLAGS as string[]).includes(low);
    if (!order.length && !isFlag && !tok.includes("=") && !/^(loadstate|savestate)/i.test(tok) && nums.length < 4) {
      nums.push(tok);
      continue;
    }
    order.push(tok);
    if (isFlag) flags[low as TranFlag] = true;
    else extra.push(tok);
  }
  if (!nums.length) return null;
  const a: TranAnalysis =
    nums.length === 1
      ? { kind: "tran", stop: nums[0], flags, extra }
      : { kind: "tran", tstep: nums[0], stop: nums[1], start: nums[2], maxStep: nums[3], flags, extra };
  if (a.start === undefined) delete a.start;
  if (a.maxStep === undefined) delete a.maxStep;
  if (order.length) a.order = order;
  return a;
}

function parseDc(toks: string[], sp: Speller): DcAnalysis | null {
  const sweeps: DcSweep[] = [];
  let i = 0;
  while (i < toks.length) {
    if (sweeps.length === 3) return null;
    let sweep: SweepType = "lin";
    let explicitType = false;
    const low = toks[i].toLowerCase();
    if (isSweepWord(low)) {
      sp.note(toks[i]);
      sweep = low;
      explicitType = true;
      i++;
    }
    const source = toks[i++];
    if (!source || looksLikeValue(source) || source.includes("=")) return null;
    if (i < toks.length && toks[i].toLowerCase() === "list") {
      if (explicitType) return null;
      sp.note(toks[i++]);
      const list: string[] = [];
      while (i < toks.length && looksLikeValue(toks[i])) list.push(toks[i++]);
      if (!list.length) return null;
      sweeps.push({ source, sweep: "list", start: "", stop: "", incr: "", list });
      continue;
    }
    if (i + 3 > toks.length) return null;
    const [start, stop, incr] = toks.slice(i, i + 3);
    i += 3;
    const s: DcSweep = { source, sweep, start, stop, incr };
    if (explicitType && sweep === "lin") s.explicitType = true;
    sweeps.push(s);
  }
  if (!sweeps.length) return null;
  return { kind: "dc", sweeps };
}

function isOutput(t: string, allowCurrent: boolean): boolean {
  return /^v\(.+\)$/i.test(t) || (allowCurrent && /^i\(.+\)$/i.test(t));
}

/** Parse one analysis directive line; null when it is not one we can edit with fields. */
export function parseAnalysis(line: string): Analysis | null {
  const { toks, comment } = tokenize(line.trim());
  if (!toks.length) return null;
  const sp = new Speller();
  const cmd = sp.note(toks[0]);
  const rest = toks.slice(1);
  switch (cmd) {
    case ".tran": {
      const a = parseTran(rest);
      return a && finish(a, sp, comment);
    }
    case ".ac": {
      const f = parseFreqSweep(rest, 0, sp);
      return f && finish<AcAnalysis>({ kind: "ac", ...f }, sp, comment);
    }
    case ".dc": {
      const a = parseDc(rest, sp);
      return a && finish(a, sp, comment);
    }
    case ".noise": {
      if (rest.length < 3 || !isOutput(rest[0], false) || looksLikeValue(rest[1])) return null;
      const f = parseFreqSweep(rest, 2, sp);
      return f && finish<NoiseAnalysis>({ kind: "noise", output: rest[0], input: rest[1], ...f }, sp, comment);
    }
    case ".tf": {
      if (rest.length !== 2 || !isOutput(rest[0], true)) return null;
      return finish<TfAnalysis>({ kind: "tf", output: rest[0], source: rest[1] }, sp, comment);
    }
    case ".op":
      return rest.length ? null : finish<OpAnalysis>({ kind: "op" }, sp, comment);
    case ".fra": {
      // Every argument is a known keyword (`key=value`) or flag.
      for (const t of rest) {
        const eq = t.indexOf("=");
        const name = (eq < 0 ? t : t.slice(0, eq)).toLowerCase();
        if (eq === 0 || eq === t.length - 1) return null;
        const known = eq < 0 ? (FRA_FLAGS as readonly string[]).includes(name) || name === "loadstate" || name === "savestate" : (FRA_OPTIONS as readonly string[]).includes(name);
        if (!known) return null;
      }
      return finish<FraAnalysis>({ kind: "fra", tokens: rest }, sp, comment);
    }
    default:
      return null;
  }
}

// ------------------------------------------------------------------ format

function formatFreqSweep(spell: Base["spell"], s: { sweep: SweepType; points: string; fstart: string; fstop: string; list?: string[] }): string[] {
  if (s.sweep === "list") return [kw(spell, "list"), ...(s.list ?? [])];
  return [kw(spell, s.sweep), s.points, s.fstart, s.fstop];
}

function formatTran(a: TranAnalysis): string[] {
  const out: string[] = [];
  const stop = a.stop.trim();
  const start = a.start?.trim();
  const maxStep = a.maxStep?.trim();
  const tstep = a.tstep?.trim();
  if (empty(tstep) && empty(start) && empty(maxStep)) out.push(stop);
  else {
    out.push(empty(tstep) ? "0" : tstep!, stop);
    if (!empty(start) || !empty(maxStep)) out.push(empty(start) ? "0" : start!);
    if (!empty(maxStep)) out.push(maxStep!);
  }
  // trailing tokens: keep original order/case, drop cleared flags, append new ones
  const done = new Set<string>();
  const extra = [...a.extra];
  for (const tok of a.order ?? []) {
    const low = tok.toLowerCase();
    if ((TRAN_FLAGS as string[]).includes(low)) {
      if (a.flags[low as TranFlag] && !done.has(low)) {
        out.push(tok);
        done.add(low);
      }
    } else {
      const k = extra.indexOf(tok);
      if (k >= 0) {
        out.push(tok);
        extra.splice(k, 1);
      }
    }
  }
  for (const f of TRAN_FLAGS) if (a.flags[f] && !done.has(f)) out.push(f);
  out.push(...extra.filter((t) => t.trim()));
  return out;
}

function formatDcSweep(spell: Base["spell"], s: DcSweep): string[] {
  if (s.sweep === "list") return [s.source, kw(spell, "list"), ...(s.list ?? [])];
  const head = s.sweep !== "lin" || s.explicitType ? [kw(spell, s.sweep)] : [];
  return [...head, s.source, s.start, s.stop, s.incr];
}

/** Format an analysis back to a directive line. */
export function formatAnalysis(a: Analysis): string {
  const sp = a.spell;
  let parts: string[];
  switch (a.kind) {
    case "tran":
      parts = formatTran(a);
      break;
    case "ac":
      parts = formatFreqSweep(sp, a);
      break;
    case "dc":
      parts = a.sweeps.flatMap((s) => formatDcSweep(sp, s));
      break;
    case "noise":
      parts = [a.output, a.input, ...formatFreqSweep(sp, a)];
      break;
    case "tf":
      parts = [a.output, a.source];
      break;
    case "op":
      parts = [];
      break;
    case "fra":
      parts = a.tokens.filter((t) => t.trim());
      break;
  }
  const words = [kw(sp, `.${a.kind}`), ...parts.map((p) => p.trim())];
  return words.join(" ") + (a.comment ?? "");
}

/** Analysis kind of a directive line, from its first word only (works for unparseable lines too). */
export function analysisKindOf(line: string): AnalysisKind | null {
  const w = line.trim().split(/\s+/)[0]?.toLowerCase();
  const k = w?.startsWith(".") ? w.slice(1) : "";
  return (ANALYSIS_KINDS as string[]).includes(k) ? (k as AnalysisKind) : null;
}

/** Fresh defaults for each analysis (used when a tab is opened without an existing directive). */
export function defaultAnalysis(kind: AnalysisKind, ctx: { sources?: string[]; nets?: string[] } = {}): Analysis {
  const src = ctx.sources?.[0] ?? "V1";
  const net = ctx.nets?.find((n) => n !== "0") ?? "out";
  switch (kind) {
    case "tran":
      return { kind, stop: "1m", flags: { startup: false, steady: false, nodiscard: false, step: false, uic: false, convreport: false }, extra: [] };
    case "ac":
      return { kind, sweep: "dec", points: "100", fstart: "1", fstop: "1meg" };
    case "dc":
      return { kind, sweeps: [{ source: src, sweep: "lin", start: "0", stop: "5", incr: "0.1" }] };
    case "noise":
      return { kind, output: `V(${net})`, input: src, sweep: "dec", points: "100", fstart: "1", fstop: "1meg" };
    case "tf":
      return { kind, output: `V(${net})`, source: src };
    case "op":
      return { kind };
    case "fra":
      return { kind, tokens: [] };
  }
}

// ------------------------------------------------------------------ .step

export type StepTarget = "param" | "source" | "temp" | "model";

export interface StepCommand {
  target: StepTarget;
  /** Parameter name, source name or model name (unused for temp). */
  name: string;
  /** Model type for target "model" (NPN, NMOS, D, ...). */
  modelType?: string;
  /** Model parameter for target "model" (VAF, BF, ...). */
  modelParam?: string;
  sweep: SweepType;
  start: string;
  stop: string;
  /** Step size for lin; points per octave/decade for oct/dec. */
  incr: string;
  list?: string[];
  explicitType?: boolean;
  spell?: Record<string, string>;
  comment?: string;
}

/** Parse a `.step` line; null when not understood. */
export function parseStep(line: string): StepCommand | null {
  const { toks, comment } = tokenize(line.trim());
  const sp = new Speller();
  if (toks.length < 2 || sp.note(toks[0]) !== ".step") return null;
  let i = 1;
  let sweep: SweepType = "lin";
  let explicitType = false;
  const low = toks[i].toLowerCase();
  if (isSweepWord(low)) {
    sp.note(toks[i++]);
    sweep = low;
    explicitType = true;
  }
  const head = toks[i++];
  if (!head) return null;
  const headLow = head.toLowerCase();
  let s: StepCommand;
  const base = { sweep, start: "", stop: "", incr: "" };
  if (headLow === "param") {
    sp.note(head);
    const name = toks[i++];
    if (!name) return null;
    s = { target: "param", name, ...base };
  } else if (headLow === "temp") {
    sp.note(head);
    s = { target: "temp", name: "", ...base };
  } else {
    const m = i < toks.length ? /^([^()\s]+)\(([^()\s]+)\)$/.exec(toks[i]) : null;
    if (m) {
      i++;
      s = { target: "model", modelType: head, name: m[1], modelParam: m[2], ...base };
    } else {
      if (looksLikeValue(head) || head.includes("=")) return null;
      s = { target: "source", name: head, ...base };
    }
  }
  if (i < toks.length && toks[i].toLowerCase() === "list") {
    if (explicitType) return null;
    sp.note(toks[i++]);
    const list = toks.slice(i);
    if (!list.length) return null;
    s.sweep = "list";
    s.list = list;
  } else {
    if (toks.length !== i + 3) return null;
    [s.start, s.stop, s.incr] = toks.slice(i);
  }
  if (explicitType && sweep === "lin") s.explicitType = true;
  const spell = sp.get();
  if (spell) s.spell = spell;
  if (comment) s.comment = comment;
  return s;
}

/** The swept item as written on the `.step` line. */
export function stepItem(s: StepCommand): string[] {
  switch (s.target) {
    case "param":
      return [kw(s.spell, "param"), s.name.trim()];
    case "temp":
      return [kw(s.spell, "temp")];
    case "source":
      return [s.name.trim()];
    case "model":
      return [(s.modelType ?? "").trim(), `${s.name.trim()}(${(s.modelParam ?? "").trim()})`];
  }
}

export function formatStep(s: StepCommand): string {
  const parts = [kw(s.spell, ".step")];
  if (s.sweep === "list") parts.push(...stepItem(s), kw(s.spell, "list"), ...(s.list ?? []));
  else {
    if (s.sweep !== "lin" || s.explicitType) parts.push(kw(s.spell, s.sweep));
    parts.push(...stepItem(s), s.start.trim(), s.stop.trim(), s.incr.trim());
  }
  return parts.join(" ") + (s.comment ?? "");
}

export function defaultStep(ctx: { params?: string[] } = {}): StepCommand {
  return { target: "param", name: ctx.params?.[0] ?? "R", sweep: "lin", start: "1k", stop: "10k", incr: "1k" };
}

// ------------------------------------------------------------------ sweep values

export interface SweepPreview {
  /** Number of points, or null when it can't be computed. */
  count: number | null;
  /** The first few values. */
  first: number[];
  /** The last value (when count > first.length). */
  last?: number;
  error?: string;
  /** Something the simulator will adjust (shown as a note, not an error). */
  note?: string;
}

const MAX_COUNT = 1e7;

/**
 * Compute the points a sweep produces. For lin, `incr` is the step size; for
 * oct/dec, it is the number of points per octave/decade. Endpoints within a
 * small tolerance are included.
 */
export function sweepValues(sweep: SweepType, start: string, stop: string, incr: string, list: string[] = [], firstN = 6): SweepPreview {
  if (sweep === "list") {
    const vals = list.map(parseSpiceNumber);
    if (!vals.length) return { count: null, first: [], error: "The list is empty." };
    const bad = vals.findIndex((v) => v === null);
    if (bad >= 0) return { count: null, first: [], error: `"${list[bad]}" is not a number.` };
    const nums = vals as number[];
    return { count: nums.length, first: nums.slice(0, firstN), last: nums.length > firstN ? nums[nums.length - 1] : undefined };
  }
  const a = parseSpiceNumber(start);
  const b = parseSpiceNumber(stop);
  const d = parseSpiceNumber(incr);
  if (a === null || b === null || d === null) return { count: null, first: [], error: "Enter numbers to see the points." };
  let count: number;
  let at: (k: number) => number;
  if (sweep === "lin") {
    if (d === 0) return { count: null, first: [], error: "The increment can't be zero." };
    const n = (b - a) / d;
    if (n < -1e-9) return { count: null, first: [], error: "The increment points away from the stop value." };
    count = Math.floor(n + 1e-9) + 1;
    at = (k) => a + k * d;
  } else {
    if (a <= 0 || b <= 0) return { count: null, first: [], error: "Log sweeps need positive start and stop values." };
    if (d <= 0) return { count: null, first: [], error: "Points per octave/decade must be positive." };
    const base = sweep === "oct" ? 2 : 10;
    const span = Math.log(b / a) / Math.log(base);
    if (span < -1e-9) return { count: null, first: [], error: "The stop value is below the start value." };
    count = Math.floor(span * d + 1e-9) + 1;
    at = (k) => a * Math.pow(base, k / d);
  }
  if (count > MAX_COUNT) return { count, first: [], error: "That is a very large number of points." };
  const first: number[] = [];
  for (let k = 0; k < Math.min(count, firstN); k++) first.push(clean(at(k)));
  return { count, first, last: count > firstN ? clean(at(count - 1)) : undefined };
}

/**
 * Frequency points of an .ac/.noise sweep. Unlike .dc/.step, `points` is the
 * total number of points for lin and points per octave/decade for oct/dec.
 */
export function frequencyValues(sweep: SweepType, points: string, fstart: string, fstop: string, list: string[] = [], firstN = 6): SweepPreview {
  if (sweep !== "lin") return sweepValues(sweep, fstart, fstop, points, list, firstN);
  const n = parseSpiceNumber(points);
  const a = parseSpiceNumber(fstart);
  const b = parseSpiceNumber(fstop);
  if (n === null || a === null || b === null) return { count: null, first: [], error: "Enter numbers to see the points." };
  const count = Math.floor(n);
  if (count < 1) return { count: null, first: [], error: "Enter at least one point." };
  if (count > MAX_COUNT) return { count, first: [], error: "That is a very large number of points." };
  const at = (k: number) => (count === 1 ? a : a + ((b - a) * k) / (count - 1));
  const first: number[] = [];
  for (let k = 0; k < Math.min(count, firstN); k++) first.push(clean(at(k)));
  return { count, first, last: count > firstN ? clean(at(count - 1)) : undefined };
}

/** Remove floating-point dust (0.30000000000000004 → 0.3). */
function clean(v: number): number {
  return v === 0 ? 0 : Number(v.toPrecision(12));
}

/** The text of the warning LTspice prints when it flips a `.step` increment. */
export const STEP_SIGN_NOTE = "Corrected wrong sign of increment.";

/**
 * The values a `.step` runs, as the simulator runs them: a linear increment
 * pointing away from the stop value is negated (with a note), and the runs
 * go in ascending order whatever the direction written (oracle, answers.md).
 */
export function stepValues(s: Pick<StepCommand, "sweep" | "start" | "stop" | "incr" | "list">, firstN = 6): SweepPreview {
  if (s.sweep !== "lin") return sweepValues(s.sweep, s.start, s.stop, s.incr, s.list, firstN);
  const a = parseSpiceNumber(s.start);
  const b = parseSpiceNumber(s.stop);
  const d = parseSpiceNumber(s.incr);
  if (a === null || b === null || d === null || d === 0 || a === b) return sweepValues("lin", s.start, s.stop, s.incr, [], firstN);
  const wrong = Math.sign(b - a) !== Math.sign(d);
  const lo = Math.min(a, b);
  const hi = Math.max(a, b);
  const p = sweepValues("lin", String(lo), String(hi), String(Math.abs(d)), [], firstN);
  return wrong ? { ...p, note: STEP_SIGN_NOTE } : p;
}

// ------------------------------------------------------------------ analysis directives in documents

const ANALYSIS_WORD = /^\s*\.(tran|ac|dc|op|noise|tf|fra)\b/i;
const COMMENTED_ANALYSIS = /^\s*[;*]+\s*(\.(?:tran|ac|dc|op|noise|tf|fra)\b.*)$/i;

/** An active analysis line inside a schematic directive. */
export interface DirectiveAnalysis {
  /** TEXT item id. */
  id: string;
  /** 0-based line within the directive text. */
  line: number;
  text: string;
}

/** Active analysis lines of a schematic's SPICE directives, in file order. */
export function schematicAnalyses(texts: readonly { id: string; kind: string; text: string }[]): DirectiveAnalysis[] {
  const out: DirectiveAnalysis[] = [];
  for (const t of texts) {
    if (t.kind !== "directive") continue;
    t.text.split("\n").forEach((l, i) => {
      if (ANALYSIS_WORD.test(l)) out.push({ id: t.id, line: i, text: l.trim() });
    });
  }
  return out;
}

/** Analysis lines commented out with `;` (or `*`) in some text, uncommented. */
export function commentedAnalyses(text: string): string[] {
  const out: string[] = [];
  for (const l of text.split("\n")) {
    const m = COMMENTED_ANALYSIS.exec(l);
    if (m) out.push(m[1].trim());
  }
  return out;
}

/**
 * Active analysis directives of a netlist (top level: not inside
 * `.subckt`, not after `.end`), with their 0-based line numbers.
 */
export function netlistAnalyses(text: string): { line: number; text: string }[] {
  const out: { line: number; text: string }[] = [];
  let depth = 0;
  const lines = text.split("\n");
  for (let i = 1; i < lines.length; i++) {
    const w = lines[i].trim().split(/\s+/)[0]?.toLowerCase() ?? "";
    if (w === ".subckt" || w === ".macro") depth++;
    else if (w === ".ends" || w === ".eom") depth = Math.max(0, depth - 1);
    else if (w === ".end" && depth === 0) break;
    else if (depth === 0 && ANALYSIS_WORD.test(lines[i])) out.push({ line: i, text: lines[i].trim() });
  }
  return out;
}

/** Comment out line `i` of `text` with a leading `;`. */
export function commentOutLine(text: string, i: number): string {
  const lines = text.split("\n");
  if (i >= 0 && i < lines.length && !/^\s*;/.test(lines[i])) lines[i] = `;${lines[i]}`;
  return lines.join("\n");
}

/**
 * "Make active": comment out every analysis line except `keep` (TEXT id and
 * line). Returns the texts to change (id → new text).
 */
export function makeAnalysisActive(texts: readonly { id: string; kind: string; text: string }[], keep: { id: string; line: number }): Map<string, string> {
  const changes = new Map<string, string>();
  for (const a of schematicAnalyses(texts)) {
    if (a.id === keep.id && a.line === keep.line) continue;
    const cur = changes.get(a.id) ?? texts.find((t) => t.id === a.id)!.text;
    changes.set(a.id, commentOutLine(cur, a.line));
  }
  return changes;
}

/** The same for netlist text: comment out other analyses; returns the new text. */
export function makeNetlistAnalysisActive(text: string, keepLine: number): string {
  let out = text;
  for (const a of netlistAnalyses(text)) if (a.line !== keepLine) out = commentOutLine(out, a.line);
  return out;
}

/**
 * Replace analysis line `oldLine` of a directive with `next`. When the kind
 * changes, the old line stays as a `;` comment (so switching back restores
 * it), and a commented line of the new kind that `next` came from is removed.
 */
export function replaceAnalysisLine(text: string, oldLine: string, next: string): string {
  const lines = text.split("\n");
  const i = lines.indexOf(oldLine);
  const n = next.trim();
  if (i < 0) return [...lines, n].join("\n");
  const oldKind = analysisKindOf(oldLine);
  const newKind = analysisKindOf(n);
  if (!oldKind || !newKind || oldKind === newKind) {
    lines[i] = n;
    return lines.join("\n");
  }
  // drop a commented line of the new kind (it is being reactivated)
  const out: string[] = [];
  lines.forEach((l, k) => {
    if (k === i) {
      out.push(n, `;${oldLine.trim()}`);
      return;
    }
    const m = COMMENTED_ANALYSIS.exec(l);
    if (m && analysisKindOf(m[1]) === newKind) return;
    out.push(l);
  });
  return out.join("\n");
}

/** Insert `line` into netlist text before its `.end` (or at the end). */
export function insertNetlistLine(text: string, line: string): string {
  const lines = text.split("\n");
  let at = -1;
  for (let i = lines.length - 1; i >= 0; i--) {
    if (/^\s*\.end\s*$/i.test(lines[i])) {
      at = i;
      break;
    }
  }
  if (at < 0) {
    const trail = lines.length && lines[lines.length - 1] === "" ? lines.length - 1 : lines.length;
    lines.splice(trail, 0, line);
  } else lines.splice(at, 0, line);
  return lines.join("\n");
}
