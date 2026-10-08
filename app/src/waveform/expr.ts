/**
 * Waveform trace expressions, LTspice style: `V(out)-V(in)`, `V(a,b)`,
 * `V(n1)*I(R1)`, `db(V(out)/V(in))`, `V(out)@2`, `d(V(x))`, `V(a)>1 & V(b)<2`...
 * Tokenizer, parser, binding to dataset variables (with unit inference) and
 * an element-wise evaluator over a run's arrays, complex-aware for AC data.
 *
 * The language is the one `tspice-wave` evaluates for `.meas`
 * (crates/tspice-wave/src/meas/expr.rs): both are pinned by the shared vector
 * file crates/tspice-wave/tests/data/wave_expr_vectors.json
 * (exprVectors.test.ts here, tests/wave_expr_vectors.rs there).
 *
 * Operators, lowest precedence first (oracle-checked on real data, see
 * re/docs/spec/answers.md):
 *   `?:` · `& | ^` (Boolean, one level, left to right; `^` is power on complex data)
 *   · `> < >= <= == !=` · `+ -` · `* /` · `**` (right-associative)
 *   · unary `- + !` (binds tighter than `**`: -2**2 = 4) · postfix `@k` (run k)
 *
 * Pure module (no DOM, no dataset mutation; see data.ts for registration).
 */
import type { VarKind, WaveRun, WaveVariable } from "../model/wave";
import { unitForVar } from "../util/units";

/** A parse or binding error; `pos` is a 0-based offset into the source, if known. */
export class ExprError extends Error {
  constructor(
    message: string,
    readonly pos?: number,
  ) {
    super(message);
    this.name = "ExprError";
  }
}

// ---------------------------------------------------------------- AST

export type BinOp = "+" | "-" | "*" | "/" | "**" | "^" | "&" | "|" | ">" | "<" | ">=" | "<=" | "==" | "!=";

export type Node =
  | { t: "num"; v: number }
  /** Bare identifier: a variable (`time`), a node (`out` = V(out)) or a constant (`pi`). */
  | { t: "name"; name: string; pos: number }
  /** Function-style variable reference kept verbatim: `V(a)`, `V(a,b)`, `I(R1)`, `Ix(u1:out)`. */
  | { t: "ref"; name: string; pos: number }
  | { t: "neg"; a: Node }
  | { t: "not"; a: Node }
  | { t: "bin"; op: BinOp; a: Node; b: Node }
  | { t: "cond"; c: Node; a: Node; b: Node }
  /** `a@k`: `a` evaluated on run `k` (1-based). */
  | { t: "at"; a: Node; k: Node; pos: number }
  | { t: "call"; fn: string; args: Node[]; pos: number };

// ---------------------------------------------------------------- numbers

/** Multiplier of a SPICE engineering suffix (`meg` before `m`; trailing letters ignored). */
export function suffixScale(s: string): number {
  const l = s.toLowerCase();
  if (l.startsWith("meg")) return 1e6;
  if (l.startsWith("mil")) return 25.4e-6;
  switch (l[0]) {
    case "f":
      return 1e-15;
    case "p":
      return 1e-12;
    case "n":
      return 1e-9;
    case "u":
    case "µ":
    case "μ":
      return 1e-6;
    case "m":
      return 1e-3;
    case "k":
      return 1e3;
    case "g":
      return 1e9;
    case "t":
      return 1e12;
    default:
      return 1;
  }
}

// ---------------------------------------------------------------- options

/** User definitions (LTspice `plot.defs`): `.func name(a,b) = expr` and `.param name = value`. */
export interface PlotDefs {
  funcs: Map<string, { params: string[]; body: Node }>;
  params: Map<string, Node>;
}

export interface ExprOptions {
  /** The data is complex (AC): `^` is power and functions work on complex numbers. */
  complex?: boolean;
  /** Trigonometric functions take and return radians (default); else degrees. */
  radians?: boolean;
  defs?: PlotDefs | null;
}

// ---------------------------------------------------------------- functions

type Unit = string | null; // null = dimensionless number

interface FnDef {
  /** Number of arguments; -1 = variadic (table). */
  arity: number;
  /** Real implementation. */
  r: (...x: number[]) => number;
  /** Complex implementation of a unary function (sets `oR`/`oI`). Without it, complex args use the real part. */
  c?: (x: number, y: number) => void;
  /** Result unit from argument units; default: dimensionless if all args are, else unknown. */
  unit?: (u: Unit[]) => Unit;
  /** Trigonometric: argument (or result, for `inv`) in the angle unit. */
  trig?: "arg" | "inv";
}

let oR = 0;
let oI = 0;
function set(r: number, i: number): void {
  oR = r;
  oI = i;
}

function cdiv(a: number, b: number, c: number, d: number): void {
  if (d === 0) return set(a / c, b / c);
  const den = c * c + d * d;
  set((a * c + b * d) / den, (b * c - a * d) / den);
}
function cln(x: number, y: number): void {
  set(Math.log(Math.hypot(x, y)), Math.atan2(y, x));
}
function cexp(x: number, y: number): void {
  const m = Math.exp(x);
  set(y === 0 ? m : m * Math.cos(y), y === 0 ? 0 : m * Math.sin(y));
}
function csqrt(x: number, y: number): void {
  const r = Math.hypot(x, y);
  const re = Math.sqrt((r + x) / 2);
  const im = Math.sqrt((r - x) / 2);
  set(re, y < 0 ? -im : im);
}
function csin(x: number, y: number): void {
  set(Math.sin(x) * Math.cosh(y), Math.cos(x) * Math.sinh(y));
}
function ccos(x: number, y: number): void {
  set(Math.cos(x) * Math.cosh(y), -Math.sin(x) * Math.sinh(y));
}
function csinh(x: number, y: number): void {
  set(Math.sinh(x) * Math.cos(y), Math.cosh(x) * Math.sin(y));
}
function ccosh(x: number, y: number): void {
  set(Math.cosh(x) * Math.cos(y), Math.sinh(x) * Math.sin(y));
}
function ratio(f: (x: number, y: number) => void, g: (x: number, y: number) => void) {
  return (x: number, y: number) => {
    f(x, y);
    const a = oR;
    const b = oI;
    g(x, y);
    cdiv(a, b, oR, oI);
  };
}
/** atan(z) = i/2 · ln((i+z)/(i-z)). */
function catan(x: number, y: number): void {
  cdiv(x, 1 + y, -x, 1 - y);
  cln(oR, oI);
  set(-oI / 2, oR / 2);
}
/** a^b for complex a, b. */
function cpow(a: number, b: number, c: number, d: number): void {
  if (a === 0 && b === 0) return set(c === 0 && d === 0 ? 1 : 0, 0);
  if (b === 0 && d === 0 && (a > 0 || Number.isInteger(c))) return set(Math.pow(a, c), 0);
  cln(a, b);
  const lr = oR;
  const li = oI;
  cexp(lr * c - li * d, lr * d + li * c);
}

/** Real power, LTspice style: a negative base with a non-integer exponent gives 0. */
export function rpow(x: number, y: number): number {
  const r = Math.pow(x, y);
  return Number.isNaN(r) && !Number.isNaN(x) && !Number.isNaN(y) ? 0 : r;
}

/** Round half away from zero (C `round`). */
function roundC(x: number): number {
  return x < 0 ? -Math.round(-x) : Math.round(x);
}

const truthy = (x: number) => x > 0.5;
const b2n = (b: boolean) => (b ? 1 : 0);

/** Deterministic pseudo-random value in [0, 1) for an integer seed. */
function hashRand(n: number): number {
  let h = Math.imul((n | 0) ^ 0x9e3779b9, 0x85ebca6b);
  h ^= h >>> 13;
  h = Math.imul(h, 0xc2b2ae35);
  h ^= h >>> 16;
  return (h >>> 0) / 4294967296;
}
/** Smooth random: cosine interpolation between hashed integers. */
function smoothRand(x: number): number {
  const i = Math.floor(x);
  const f = x - i;
  const t = (1 - Math.cos(Math.PI * f)) / 2;
  return hashRand(i) * (1 - t) + hashRand(i + 1) * t;
}

const same = (u: Unit[]): Unit => u[0];
const db = (x: number, y: number) => set(20 * Math.log10(Math.hypot(x, y)), 0);
const ph = (x: number, y: number) => set((Math.atan2(y, x) * 180) / Math.PI, 0);
const mag = (x: number, y: number) => set(Math.hypot(x, y), 0);
const realOf = (x: number) => set(x, 0);
const imagOf = (_x: number, y: number) => set(y, 0);
const minmaxUnit = (u: Unit[]): Unit => addUnit(u[0], u[1]);
const sgn = (x: number) => (x > 0 ? 1 : x < 0 ? -1 : 0);

const FUNCS: Record<string, FnDef> = {
  abs: { arity: 1, r: Math.abs, c: mag, unit: same },
  mag: { arity: 1, r: Math.abs, c: mag, unit: same },
  magnitude: { arity: 1, r: Math.abs, c: mag, unit: same },
  sqrt: { arity: 1, r: (x) => (x < 0 ? 0 : Math.sqrt(x)), c: csqrt },
  exp: { arity: 1, r: Math.exp, c: cexp },
  ln: { arity: 1, r: Math.log, c: cln },
  log: { arity: 1, r: Math.log, c: cln },
  log10: {
    arity: 1,
    r: Math.log10,
    c: (x, y) => {
      cln(x, y);
      set(oR / Math.LN10, oI / Math.LN10);
    },
  },
  sin: { arity: 1, r: Math.sin, c: csin, trig: "arg" },
  cos: { arity: 1, r: Math.cos, c: ccos, trig: "arg" },
  tan: { arity: 1, r: Math.tan, c: ratio(csin, ccos), trig: "arg" },
  asin: { arity: 1, r: Math.asin, trig: "inv" },
  arcsin: { arity: 1, r: Math.asin, trig: "inv" },
  acos: { arity: 1, r: Math.acos, trig: "inv" },
  arccos: { arity: 1, r: Math.acos, trig: "inv" },
  atan: { arity: 1, r: Math.atan, c: catan, trig: "inv" },
  arctan: { arity: 1, r: Math.atan, c: catan, trig: "inv" },
  atan2: { arity: 2, r: Math.atan2, trig: "inv" },
  sinh: { arity: 1, r: Math.sinh, c: csinh },
  cosh: { arity: 1, r: Math.cosh, c: ccosh },
  tanh: { arity: 1, r: Math.tanh, c: ratio(csinh, ccosh) },
  asinh: { arity: 1, r: Math.asinh },
  acosh: { arity: 1, r: Math.acosh },
  atanh: { arity: 1, r: Math.atanh },
  db: { arity: 1, r: (x) => 20 * Math.log10(Math.abs(x)), c: db, unit: () => "dB" },
  ph: { arity: 1, r: (x) => (x < 0 ? 180 : 0), c: ph, unit: () => "°" },
  phase: { arity: 1, r: (x) => (x < 0 ? 180 : 0), c: ph, unit: () => "°" },
  arg: { arity: 1, r: (x) => (x < 0 ? 180 : 0), c: ph, unit: () => "°" },
  re: { arity: 1, r: (x) => x, c: realOf, unit: same },
  real: { arity: 1, r: (x) => x, c: realOf, unit: same },
  im: { arity: 1, r: () => 0, c: imagOf, unit: same },
  imag: { arity: 1, r: () => 0, c: imagOf, unit: same },
  conj: { arity: 1, r: (x) => x, c: (x, y) => set(x, -y), unit: same },
  sgn: { arity: 1, r: sgn },
  u: { arity: 1, r: (x) => b2n(x > 0) },
  uramp: { arity: 1, r: (x) => (x > 0 ? x : 0), unit: same },
  buf: { arity: 1, r: (x) => b2n(truthy(x)) },
  inv: { arity: 1, r: (x) => b2n(!truthy(x)) },
  floor: { arity: 1, r: Math.floor, unit: same },
  ceil: { arity: 1, r: Math.ceil, unit: same },
  round: { arity: 1, r: roundC, unit: same },
  int: { arity: 1, r: Math.trunc, unit: same },
  min: { arity: 2, r: Math.min, unit: minmaxUnit },
  max: { arity: 2, r: Math.max, unit: minmaxUnit },
  pow: { arity: 2, r: rpow },
  pwr: { arity: 2, r: (x, y) => rpow(Math.abs(x), y) },
  pwrs: { arity: 2, r: (x, y) => sgn(x) * rpow(Math.abs(x), y) },
  hypot: { arity: 2, r: Math.hypot, unit: minmaxUnit },
  limit: { arity: 3, r: (x, a, b) => Math.min(Math.max(x, Math.min(a, b)), Math.max(a, b)), unit: same },
  if: { arity: 3, r: (c, a, b) => (truthy(c) ? a : b), unit: (u) => addUnit(u[1], u[2]) },
  rand: { arity: 1, r: (x) => hashRand(Math.trunc(x)) },
  random: { arity: 1, r: smoothRand },
  white: { arity: 1, r: (x) => smoothRand(x * 1.7 + 0.31) - 0.5 },
  square: { arity: 1, r: (x) => x * x },
  sqr: { arity: 1, r: (x) => x * x },
  table: { arity: -1, r: () => NaN },
  // d() is handled by the evaluator (derivative against the axis).
  d: { arity: 1, r: (x) => x },
};

const CONSTS: Record<string, number> = { pi: Math.PI, "π": Math.PI, e: Math.E, k: 1.3806503e-23, q: 1.602176462e-19 };

/** Names of the supported functions (lower case). */
export const FUNCTION_NAMES: readonly string[] = Object.keys(FUNCS);
/** Names of the built-in constants (as written in LTspice's help). */
export const CONSTANT_NAMES: readonly string[] = ["E", "pi", "K", "Q"];

// ---------------------------------------------------------------- tokenizer

type Tok =
  | { k: "num"; v: number; pos: number }
  | { k: "id"; s: string; pos: number }
  | { k: "ref"; s: string; pos: number }
  | { k: "op"; s: string; pos: number }
  | { k: "end"; pos: number };

const ID_START = /[A-Za-z_$π]/;
const ID_CHAR = /[A-Za-z0-9_$.:#]/;
const NUM = /^(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?/;
const SUFFIX = /^[A-Za-zµμ]*/;
const OPS2 = ["**", ">=", "<=", "==", "!=", "<>", "&&", "||"];

function syntax(msg: string, pos: number): ExprError {
  return new ExprError(`Syntax error at position ${pos + 1}: ${msg}`, pos);
}

/** True if `id(` is a variable reference (`V(...)`, `I(...)`, `Ix(...)`) rather than a function call. */
function isRefFn(id: string, defs: PlotDefs | null | undefined): boolean {
  const l = id.toLowerCase();
  if (l in FUNCS || defs?.funcs.has(l)) return false;
  return true;
}

export function tokenize(src: string, defs?: PlotDefs | null): Tok[] {
  const out: Tok[] = [];
  let i = 0;
  while (i < src.length) {
    const ch = src[i];
    if (/\s/.test(ch) || ch === "{" || ch === "}") {
      i++;
      continue;
    }
    const pos = i;
    const num = NUM.exec(src.slice(i));
    if (num) {
      i += num[0].length;
      const suf = SUFFIX.exec(src.slice(i))![0];
      i += suf.length;
      out.push({ k: "num", v: Number(num[0]) * suffixScale(suf), pos });
      continue;
    }
    if (ID_START.test(ch)) {
      let j = i + 1;
      while (j < src.length && ID_CHAR.test(src[j])) j++;
      const id = src.slice(i, j);
      let k = j;
      while (k < src.length && /\s/.test(src[k])) k++;
      if (src[k] === "(" && isRefFn(id, defs)) {
        // Variable reference: keep the parenthesized argument verbatim (node names may contain anything).
        let depth = 0;
        let m = k;
        for (; m < src.length; m++) {
          if (src[m] === "(") depth++;
          else if (src[m] === ")" && --depth === 0) break;
        }
        if (m >= src.length) throw syntax("missing ')'", k);
        const inner = src.slice(k + 1, m).replace(/\s+/g, "");
        out.push({ k: "ref", s: `${id}(${inner})`, pos });
        i = m + 1;
      } else {
        out.push({ k: "id", s: id, pos });
        i = j;
      }
      continue;
    }
    const two = src.slice(i, i + 2);
    if (OPS2.includes(two)) {
      const s = two === "<>" ? "!=" : two === "&&" ? "&" : two === "||" ? "|" : two;
      out.push({ k: "op", s, pos });
      i += 2;
      continue;
    }
    if ("+-*/^(),<>&|!~@?:".includes(ch) || ch === "≥" || ch === "≤" || ch === "≠") {
      const s = ch === "~" ? "!" : ch === "≥" ? ">=" : ch === "≤" ? "<=" : ch === "≠" ? "!=" : ch;
      out.push({ k: "op", s, pos });
      i++;
      continue;
    }
    throw syntax(`unexpected '${ch}'`, pos);
  }
  out.push({ k: "end", pos: src.length });
  return out;
}

// ---------------------------------------------------------------- parser

/** Parse an expression; throws `ExprError`. */
export function parseExpr(src: string, defs?: PlotDefs | null): Node {
  const toks = tokenize(src, defs);
  let p = 0;
  const peek = () => toks[p];
  const isOp = (...s: string[]) => {
    const t = toks[p];
    return t.k === "op" && s.includes(t.s);
  };
  const expect = (s: string) => {
    if (!isOp(s)) throw syntax(`expected '${s}'`, toks[p].pos);
    p++;
  };

  function cond(): Node {
    const c = logic();
    if (isOp("?")) {
      p++;
      const a = cond();
      expect(":");
      const b = cond();
      return { t: "cond", c, a, b };
    }
    return c;
  }
  function logic(): Node {
    let a = cmp();
    while (isOp("&", "|", "^")) {
      const op = (toks[p++] as { s: BinOp }).s;
      a = { t: "bin", op, a, b: cmp() };
    }
    return a;
  }
  function cmp(): Node {
    let a = add();
    while (isOp(">", "<", ">=", "<=", "==", "!=")) {
      const op = (toks[p++] as { s: BinOp }).s;
      a = { t: "bin", op, a, b: add() };
    }
    return a;
  }
  function add(): Node {
    let a = mul();
    while (isOp("+", "-")) {
      const op = (toks[p++] as { s: BinOp }).s;
      a = { t: "bin", op, a, b: mul() };
    }
    return a;
  }
  function mul(): Node {
    let a = power();
    while (isOp("*", "/")) {
      const op = (toks[p++] as { s: BinOp }).s;
      a = { t: "bin", op, a, b: power() };
    }
    return a;
  }
  function power(): Node {
    const a = unary();
    if (isOp("**")) {
      p++;
      return { t: "bin", op: "**", a, b: power() };
    }
    return a;
  }
  function unary(): Node {
    if (isOp("-")) {
      p++;
      return { t: "neg", a: unary() };
    }
    if (isOp("+")) {
      p++;
      return unary();
    }
    if (isOp("!")) {
      p++;
      return { t: "not", a: unary() };
    }
    return stepSel();
  }
  function stepSel(): Node {
    let a = primary();
    while (isOp("@")) {
      const pos = toks[p].pos;
      p++;
      a = { t: "at", a, k: primary(), pos };
    }
    return a;
  }
  function primary(): Node {
    const t = peek();
    switch (t.k) {
      case "num":
        p++;
        return { t: "num", v: t.v };
      case "ref":
        p++;
        return { t: "ref", name: t.s, pos: t.pos };
      case "id": {
        p++;
        if (!isOp("(")) return { t: "name", name: t.s, pos: t.pos };
        p++;
        const args: Node[] = [];
        if (!isOp(")")) {
          args.push(cond());
          while (isOp(",")) {
            p++;
            args.push(cond());
          }
        }
        expect(")");
        return { t: "call", fn: t.s.toLowerCase(), args, pos: t.pos };
      }
      case "op":
        if (t.s === "(") {
          p++;
          const e = cond();
          expect(")");
          return e;
        }
        throw syntax(`unexpected '${t.s}'`, t.pos);
      case "end":
        throw syntax("unexpected end of expression", t.pos);
    }
  }

  const e = cond();
  const t = peek();
  if (t.k !== "end") throw syntax(`unexpected '${t.k === "op" ? t.s : src.slice(t.pos).split(/\s/)[0]}'`, t.pos);
  return e;
}

// ---------------------------------------------------------------- plot.defs

/**
 * Parse `plot.defs` text: `.func name(a,b) = expr` (or `{expr}`) and
 * `.param name = value` lines; `*` and `;` start comments. Bad lines are
 * reported in `errors` and skipped.
 */
export function parsePlotDefs(text: string): { defs: PlotDefs; errors: string[] } {
  const defs: PlotDefs = { funcs: new Map(), params: new Map() };
  const errors: string[] = [];
  text.split(/\r?\n/).forEach((raw, i) => {
    const line = raw.replace(/;.*$/, "").trim();
    if (!line || line.startsWith("*")) return;
    const fn = /^\.func\s+([A-Za-z_]\w*)\s*\(([^)]*)\)\s*=?\s*(.+)$/i.exec(line);
    if (fn) {
      const name = fn[1].toLowerCase();
      const params = fn[2].split(",").map((s) => s.trim().toLowerCase()).filter(Boolean);
      try {
        // Register first so recursive references are rejected at bind time, not here.
        defs.funcs.set(name, { params, body: parseExpr(fn[3], defs) });
      } catch (e) {
        defs.funcs.delete(name);
        errors.push(`line ${i + 1}: ${e instanceof Error ? e.message : String(e)}`);
      }
      return;
    }
    const pm = /^\.param\s+(.+)$/i.exec(line);
    if (pm) {
      for (const m of pm[1].matchAll(/([A-Za-z_]\w*)\s*=\s*([^\s=]+(?:\s*[-+*/]\s*[^\s=]+)*)/g)) {
        try {
          defs.params.set(m[1].toLowerCase(), parseExpr(m[2], defs));
        } catch (e) {
          errors.push(`line ${i + 1}: ${e instanceof Error ? e.message : String(e)}`);
        }
      }
      return;
    }
    errors.push(`line ${i + 1}: expected .func or .param`);
  });
  return { defs, errors };
}

// ---------------------------------------------------------------- binding

/** Expression with variable references resolved to variable indices. */
export type Bound =
  | { t: "num"; v: number }
  | { t: "var"; i: number }
  /** 2π × the axis (omega). */
  | { t: "omega" }
  | { t: "neg"; a: Bound }
  | { t: "not"; a: Bound }
  | { t: "bin"; op: BinOp; a: Bound; b: Bound }
  | { t: "cond"; c: Bound; a: Bound; b: Bound }
  | { t: "at"; a: Bound; run: number }
  | { t: "d"; a: Bound }
  | { t: "table"; x: Bound; pts: [number, number][] }
  | { t: "call"; fn: FnDef; args: Bound[] };

export interface CompiledExpr {
  src: string;
  bound: Bound;
  /** Inferred unit: `V`, `A`, `W`, `Ω`, `dB`, `°`, `s`, `Hz`... or `""` when unknown/dimensionless. */
  unit: string;
  kind: VarKind;
  /** Set when the whole expression is a single variable (no computation needed). */
  single?: number;
  complex: boolean;
  radians: boolean;
  /** Variable indices the expression reads (for lazy loading). */
  uses: number[];
}

function addUnit(a: Unit, b: Unit): Unit {
  if (a === null) return b;
  if (b === null || a === b) return a;
  return "";
}
function mulUnit(a: Unit, b: Unit): Unit {
  if (a === null) return b;
  if (b === null) return a;
  if ((a === "V" && b === "A") || (a === "A" && b === "V")) return "W";
  return "";
}
function divUnit(a: Unit, b: Unit): Unit {
  if (b === null) return a;
  if (a === "V" && b === "A") return "Ω";
  if (a === "W" && b === "V") return "A";
  if (a === "W" && b === "A") return "V";
  if (a !== null && a === b) return null;
  return "";
}

/** Fold a constant sub-expression to a number (for `@k` and table points), or null. */
function constValue(b: Bound): number | null {
  switch (b.t) {
    case "num":
      return b.v;
    case "neg": {
      const v = constValue(b.a);
      return v === null ? null : -v;
    }
    case "bin": {
      const x = constValue(b.a);
      const y = constValue(b.b);
      if (x === null || y === null) return null;
      return binReal(b.op, x, y);
    }
    default:
      return null;
  }
}

/**
 * Parse `src` and resolve its references against `vars` (variable 0 is the
 * axis). Throws `ExprError` for syntax errors, unknown variables or functions.
 */
export function compileExpr(src: string, vars: readonly WaveVariable[], opts: ExprOptions = {}): CompiledExpr {
  const defs = opts.defs ?? null;
  const complex = !!opts.complex;
  const ast = parseExpr(src, defs);
  const byName = new Map<string, number>();
  vars.forEach((v, i) => {
    const k = v.name.toLowerCase();
    if (!byName.has(k)) byName.set(k, i);
  });
  const unitOf = (i: number): Unit => unitForVar(vars[i].name, vars[i].kind);
  const uses = new Set<number>();
  const axisName = vars[0]?.name.toLowerCase() ?? "";
  const frequencyAxis = vars[0]?.kind === "frequency" || axisName === "frequency";

  function lookupNode(node: string): Bound | null {
    const n = node.toLowerCase();
    if (n === "0" || n === "gnd") return { t: "num", v: 0 };
    const i = byName.get(`v(${n})`);
    if (i === undefined) return null;
    uses.add(i);
    return { t: "var", i };
  }
  const refVar = (i: number): Bound => {
    uses.add(i);
    return { t: "var", i };
  };

  function bind(n: Node, scope: Map<string, [Bound, Unit]> | null, depth: number): [Bound, Unit] {
    if (depth > 64) throw new ExprError("Expression nests too deeply (recursive .func?)");
    switch (n.t) {
      case "num":
        return [n, null];
      case "name": {
        const l = n.name.toLowerCase();
        const local = scope?.get(l);
        if (local) return local;
        const exact = byName.get(l);
        if (exact !== undefined) return [refVar(exact), unitOf(exact)];
        const v = byName.get(`v(${l})`);
        if (v !== undefined) return [refVar(v), "V"];
        if ((l === "omega" || l === "w") && frequencyAxis) return [{ t: "omega" }, null];
        if ((l === "time" || l === "frequency" || l === "freq") && vars.length) return [refVar(0), unitOf(0)];
        const p = defs?.params.get(l);
        if (p) return bind(p, null, depth + 1);
        if (l in CONSTS) return [{ t: "num", v: CONSTS[l] }, null];
        throw new ExprError(`Unknown variable '${n.name}'`, n.pos);
      }
      case "ref": {
        const exact = byName.get(n.name.toLowerCase());
        if (exact !== undefined) return [refVar(exact), unitOf(exact)];
        // V(a,b) = V(a) - V(b); V(0) = 0.
        const m = /^v\(([^,()]*)(?:,([^,()]*))?\)$/i.exec(n.name);
        if (m) {
          const a = lookupNode(m[1]);
          const b = m[2] === undefined ? { t: "num" as const, v: 0 } : lookupNode(m[2]);
          if (a && b) return [b.t === "num" && b.v === 0 ? a : { t: "bin", op: "-", a, b }, "V"];
          const missing = !a ? m[1] : m[2];
          throw new ExprError(`Unknown variable 'V(${missing})'`, n.pos);
        }
        const fn = n.name.slice(0, n.name.indexOf("("));
        if (!/^[vi][a-z]?$/i.test(fn)) throw new ExprError(`Unknown function '${fn}'`, n.pos);
        throw new ExprError(`Unknown variable '${n.name}'`, n.pos);
      }
      case "neg": {
        const [a, u] = bind(n.a, scope, depth);
        return [{ t: "neg", a }, u];
      }
      case "not": {
        const [a] = bind(n.a, scope, depth);
        return [{ t: "not", a }, null];
      }
      case "cond": {
        const [c] = bind(n.c, scope, depth);
        const [a, ua] = bind(n.a, scope, depth);
        const [b, ub] = bind(n.b, scope, depth);
        return [{ t: "cond", c, a, b }, addUnit(ua, ub)];
      }
      case "at": {
        const [a, u] = bind(n.a, scope, depth);
        const [k] = bind(n.k, scope, depth);
        const kv = constValue(k);
        if (kv === null) throw new ExprError("The run number after @ must be a constant", n.pos);
        const run = Math.round(kv);
        if (run < 1) throw new ExprError(`No run ${run}`, n.pos);
        return [{ t: "at", a, run: run - 1 }, u];
      }
      case "bin": {
        const [a, ua] = bind(n.a, scope, depth);
        const [b, ub] = bind(n.b, scope, depth);
        let u: Unit;
        switch (n.op) {
          case "+":
          case "-":
            u = addUnit(ua, ub);
            break;
          case "*":
            u = mulUnit(ua, ub);
            break;
          case "/":
            u = divUnit(ua, ub);
            break;
          case "**":
            u = ua === null && ub === null ? null : "";
            break;
          case "^":
            u = complex ? (ua === null && ub === null ? null : "") : null;
            break;
          default:
            u = null;
        }
        return [{ t: "bin", op: n.op, a, b }, u];
      }
      case "call": {
        const user = defs?.funcs.get(n.fn);
        if (user && !(n.fn in FUNCS)) {
          if (n.args.length !== user.params.length)
            throw new ExprError(`${n.fn}() takes ${user.params.length} argument${user.params.length === 1 ? "" : "s"}, got ${n.args.length}`, n.pos);
          const inner = new Map<string, [Bound, Unit]>();
          user.params.forEach((pn, i) => inner.set(pn, bind(n.args[i], scope, depth)));
          return bind(user.body, inner, depth + 1);
        }
        const fn = FUNCS[n.fn];
        if (!fn) throw new ExprError(`Unknown function '${n.fn}'`, n.pos);
        if (n.fn === "table") {
          if (n.args.length < 3 || n.args.length % 2 === 0) throw new ExprError("table() takes x and pairs of points", n.pos);
          const [x, ux] = bind(n.args[0], scope, depth);
          const pts: [number, number][] = [];
          for (let i = 1; i < n.args.length; i += 2) {
            const a = constValue(bind(n.args[i], scope, depth)[0]);
            const b = constValue(bind(n.args[i + 1], scope, depth)[0]);
            if (a === null || b === null) throw new ExprError("table() points must be constants", n.pos);
            pts.push([a, b]);
          }
          pts.sort((p, q) => p[0] - q[0]);
          return [{ t: "table", x, pts }, ux === null ? null : ""];
        }
        if (n.args.length !== fn.arity) throw new ExprError(`${n.fn}() takes ${fn.arity} argument${fn.arity === 1 ? "" : "s"}, got ${n.args.length}`, n.pos);
        const bs = n.args.map((a) => bind(a, scope, depth));
        if (n.fn === "d") {
          const [a, ua] = bs[0];
          const ax = unitOf(0);
          return [{ t: "d", a }, ua && ax ? `${ua}/${ax}` : ua === null ? null : ""];
        }
        const us = bs.map((b) => b[1]);
        const u = us.every((x) => x === null) && !fn.unit ? null : fn.unit ? fn.unit(us) : "";
        return [{ t: "call", fn, args: bs.map((b) => b[0]) }, u];
      }
    }
  }

  const [bound, u] = bind(ast, null, 0);
  const unit = u ?? "";
  const kind: VarKind = unit === "V" ? "voltage" : unit === "A" ? "current" : "other";
  return {
    src,
    bound,
    unit,
    kind,
    single: bound.t === "var" ? bound.i : undefined,
    complex,
    radians: opts.radians ?? true,
    uses: [...uses].sort((a, b) => a - b),
  };
}

// ---------------------------------------------------------------- evaluation

/** An evaluated (column) value: real, or complex when `im` is present. */
export interface Value {
  re: Float64Array;
  im?: Float64Array;
}

function fill(n: number, v: number): Float64Array {
  return new Float64Array(n).fill(v);
}

function binReal(op: BinOp, x: number, y: number): number {
  switch (op) {
    case "+":
      return x + y;
    case "-":
      return x - y;
    case "*":
      return x * y;
    case "/":
      return x / y;
    case "**":
      return rpow(x, y);
    case "^":
      return b2n(truthy(x) !== truthy(y));
    case "&":
      return b2n(truthy(x) && truthy(y));
    case "|":
      return b2n(truthy(x) || truthy(y));
    case ">":
      return b2n(x > y);
    case "<":
      return b2n(x < y);
    case ">=":
      return b2n(x >= y);
    case "<=":
      return b2n(x <= y);
    case "==":
      return b2n(x === y);
    case "!=":
      return b2n(x !== y);
  }
}

interface Ctx {
  run: WaveRun;
  runs: readonly WaveRun[] | null;
  n: number;
  complex: boolean;
  radians: boolean;
}

/** Linear interpolation of y(x) at xq (x non-decreasing, ends held). */
function lerpAt(x: ArrayLike<number>, y: ArrayLike<number>, xq: number): number {
  const n = x.length;
  if (n === 0) return NaN;
  if (n === 1 || xq <= x[0]) return y[0];
  if (xq >= x[n - 1]) return y[n - 1];
  let lo = 0;
  let hi = n - 1;
  while (hi - lo > 1) {
    const mid = (lo + hi) >> 1;
    if (x[mid] <= xq) lo = mid;
    else hi = mid;
  }
  const x0 = x[lo];
  const x1 = x[hi];
  const t = x1 === x0 ? 0 : (xq - x0) / (x1 - x0);
  return y[lo] + (y[hi] - y[lo]) * t;
}

function evalNode(b: Bound, c: Ctx): Value {
  const n = c.n;
  switch (b.t) {
    case "num":
      return { re: fill(n, b.v) };
    case "var":
      return { re: c.run.re[b.i], im: c.run.im?.[b.i] };
    case "omega": {
      const ax = c.run.re[0];
      return { re: ax.map((f) => 2 * Math.PI * f) };
    }
    case "neg": {
      const a = evalNode(b.a, c);
      return { re: a.re.map((x) => -x), im: a.im?.map((x) => -x) };
    }
    case "not": {
      const a = evalNode(b.a, c);
      return { re: a.re.map((x) => b2n(!truthy(x))) };
    }
    case "cond": {
      const k = evalNode(b.c, c);
      const a = evalNode(b.a, c);
      const e = evalNode(b.b, c);
      const re = new Float64Array(n);
      const im = a.im || e.im ? new Float64Array(n) : undefined;
      for (let i = 0; i < n; i++) {
        const w = truthy(k.re[i]) ? a : e;
        re[i] = w.re[i];
        if (im) im[i] = w.im ? w.im[i] : 0;
      }
      return { re, im };
    }
    case "at": {
      const runs = c.runs;
      if (!runs || b.run >= runs.length) throw new ExprError(`No run ${b.run + 1}`);
      const other = runs[b.run];
      const on = other.re[0]?.length ?? other.points;
      const v = evalNode(b.a, { ...c, run: other, n: on });
      const src = other.re[0];
      const dst = c.run.re[0];
      if (src === dst || (src.length === dst.length && src.every((x, i) => x === dst[i]))) return { re: v.re.slice(), im: v.im?.slice() };
      return { re: dst.map((x) => lerpAt(src, v.re, x)), im: v.im ? dst.map((x) => lerpAt(src, v.im!, x)) : undefined };
    }
    case "d": {
      // Finite difference against the axis (backward; forward at the first point), as tspice-wave.
      const a = evalNode(b.a, c);
      const x = c.run.re[0];
      const der = (y: Float64Array) => {
        const out = new Float64Array(n);
        if (n < 2) return out;
        for (let i = 0; i < n; i++) {
          const [p, q] = i === 0 ? [0, 1] : [i - 1, i];
          const dx = x[q] - x[p];
          out[i] = dx === 0 ? 0 : (y[q] - y[p]) / dx;
        }
        return out;
      };
      return { re: der(a.re), im: a.im ? der(a.im) : undefined };
    }
    case "table": {
      const x = evalNode(b.x, c);
      const xs = b.pts.map((p) => p[0]);
      const ys = b.pts.map((p) => p[1]);
      return { re: x.re.map((v) => lerpAt(xs, ys, v)) };
    }
    case "bin":
      return binary(b.op, evalNode(b.a, c), evalNode(b.b, c), c);
    case "call": {
      const args = b.args.map((a) => evalNode(a, c));
      return call(b.fn, args, c);
    }
  }
}

function binary(op: BinOp, a: Value, b: Value, c: Ctx): Value {
  const n = c.n;
  const ar = a.re;
  const br = b.re;
  const re = new Float64Array(n);
  const arith = op === "+" || op === "-" || op === "*" || op === "/" || op === "**" || (op === "^" && c.complex);
  if ((!a.im && !b.im) || !arith) {
    const o: BinOp = op === "^" && c.complex ? "**" : op;
    for (let i = 0; i < n; i++) re[i] = binReal(o, ar[i], br[i]);
    return { re };
  }
  const ai = a.im;
  const bi = b.im;
  const im = new Float64Array(n);
  for (let i = 0; i < n; i++) {
    const x = ar[i];
    const xi = ai ? ai[i] : 0;
    const y = br[i];
    const yi = bi ? bi[i] : 0;
    switch (op) {
      case "+":
        set(x + y, xi + yi);
        break;
      case "-":
        set(x - y, xi - yi);
        break;
      case "*":
        set(x * y - xi * yi, x * yi + xi * y);
        break;
      case "/":
        cdiv(x, xi, y, yi);
        break;
      default:
        cpow(x, xi, y, yi);
        break;
    }
    re[i] = oR;
    im[i] = oI;
  }
  return { re, im };
}

const DEG = 180 / Math.PI;

function call(fn: FnDef, args: Value[], c: Ctx): Value {
  const n = c.n;
  const re = new Float64Array(n);
  if (fn === FUNCS.pow) return binary("**", args[0], args[1], c);
  if (fn === FUNCS.min || fn === FUNCS.max) {
    // Compare real parts, as tspice-wave does.
    const [a, b] = args;
    const cplx = !!(a.im || b.im);
    const im = cplx ? new Float64Array(n) : undefined;
    const pickMax = fn === FUNCS.max;
    for (let i = 0; i < n; i++) {
      const ka = a.re[i];
      const kb = b.re[i];
      if (Number.isNaN(ka) || Number.isNaN(kb)) {
        re[i] = NaN;
        continue;
      }
      const w = (pickMax ? ka >= kb : ka <= kb) ? a : b;
      re[i] = w.re[i];
      if (im) im[i] = w.im ? w.im[i] : 0;
    }
    return { re, im };
  }
  if (fn.arity === 1 && args[0].im && fn.c && !(fn.trig && !c.radians)) {
    const a = args[0];
    const im = new Float64Array(n);
    const cf = fn.c;
    for (let i = 0; i < n; i++) {
      cf(a.re[i], a.im![i]);
      re[i] = oR;
      im[i] = oI;
    }
    return { re, im };
  }
  const r = fn.r;
  const degIn = fn.trig === "arg" && !c.radians;
  const degOut = fn.trig === "inv" && !c.radians;
  if (fn.arity === 1) {
    const a = args[0].re;
    for (let i = 0; i < n; i++) {
      const v = r(degIn ? a[i] / DEG : a[i]);
      re[i] = degOut ? v * DEG : v;
    }
    return { re };
  }
  const cols = args.map((v) => v.re);
  const xs = new Array<number>(cols.length);
  for (let i = 0; i < n; i++) {
    for (let k = 0; k < cols.length; k++) xs[k] = cols[k][i];
    const v = r(...xs);
    re[i] = degOut ? v * DEG : v;
  }
  return { re };
}

/**
 * Evaluate a compiled expression over one run (all `run.points` samples).
 * `runs` (all runs of the dataset) is needed for the step-selection operator.
 */
export function evalExpr(c: CompiledExpr, run: WaveRun, runs: readonly WaveRun[] | null = null): Value {
  const n = run.re[0]?.length ?? run.points;
  const v = evalNode(c.bound, { run, runs, n, complex: c.complex, radians: c.radians });
  // Never alias the dataset's own arrays.
  if (c.bound.t === "var") return { re: v.re.slice(), im: v.im?.slice() };
  return v;
}
