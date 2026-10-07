/**
 * Waveform trace expressions, LTspice style: `V(out)-V(in)`, `V(a,b)`,
 * `V(n1)*I(R1)`, `db(V(out)/V(in))`, `2*pi*frequency`... Tokenizer, parser,
 * binding to dataset variables (with unit inference) and an element-wise
 * evaluator over a run's arrays, complex-aware for AC data.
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

export type BinOp = "+" | "-" | "*" | "/" | "^";

export type Node =
  | { t: "num"; v: number }
  /** Bare identifier: a variable (`time`), a node (`out` = V(out)) or a constant (`pi`). */
  | { t: "name"; name: string; pos: number }
  /** Function-style variable reference kept verbatim: `V(a)`, `V(a,b)`, `I(R1)`, `Ix(u1:out)`. */
  | { t: "ref"; name: string; pos: number }
  | { t: "neg"; a: Node }
  | { t: "bin"; op: BinOp; a: Node; b: Node }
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

// ---------------------------------------------------------------- functions

type Unit = string | null; // null = dimensionless number

interface FnDef {
  arity: number;
  /** Real implementation. */
  r: (...x: number[]) => number;
  /** Complex implementation of a unary function (sets `oR`/`oI`). Without it, complex args use the real part. */
  c?: (x: number, y: number) => void;
  /** Result unit from argument units; default: dimensionless if all args are, else unknown. */
  unit?: (u: Unit[]) => Unit;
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

const same = (u: Unit[]): Unit => u[0];
const db = (x: number, y: number) => set(20 * Math.log10(Math.hypot(x, y)), 0);
const ph = (x: number, y: number) => set((Math.atan2(y, x) * 180) / Math.PI, 0);
const mag = (x: number, y: number) => set(Math.hypot(x, y), 0);
const realOf = (x: number) => set(x, 0);
const imagOf = (_x: number, y: number) => set(y, 0);
const minmaxUnit = (u: Unit[]): Unit => addUnit(u[0], u[1]);

const FUNCS: Record<string, FnDef> = {
  abs: { arity: 1, r: Math.abs, c: mag, unit: same },
  mag: { arity: 1, r: Math.abs, c: mag, unit: same },
  sqrt: { arity: 1, r: Math.sqrt, c: csqrt },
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
  sin: { arity: 1, r: Math.sin, c: csin },
  cos: { arity: 1, r: Math.cos, c: ccos },
  tan: { arity: 1, r: Math.tan, c: ratio(csin, ccos) },
  atan: { arity: 1, r: Math.atan, c: catan },
  sinh: { arity: 1, r: Math.sinh, c: csinh },
  cosh: { arity: 1, r: Math.cosh, c: ccosh },
  tanh: { arity: 1, r: Math.tanh, c: ratio(csinh, ccosh) },
  db: { arity: 1, r: (x) => 20 * Math.log10(Math.abs(x)), c: db, unit: () => "dB" },
  ph: { arity: 1, r: (x) => (x < 0 ? 180 : 0), c: ph, unit: () => "°" },
  phase: { arity: 1, r: (x) => (x < 0 ? 180 : 0), c: ph, unit: () => "°" },
  re: { arity: 1, r: (x) => x, c: realOf, unit: same },
  real: { arity: 1, r: (x) => x, c: realOf, unit: same },
  im: { arity: 1, r: () => 0, c: imagOf, unit: same },
  imag: { arity: 1, r: () => 0, c: imagOf, unit: same },
  sgn: { arity: 1, r: Math.sign },
  floor: { arity: 1, r: Math.floor, unit: same },
  ceil: { arity: 1, r: Math.ceil, unit: same },
  round: { arity: 1, r: Math.round, unit: same },
  int: { arity: 1, r: Math.trunc, unit: same },
  min: { arity: 2, r: Math.min, unit: minmaxUnit },
  max: { arity: 2, r: Math.max, unit: minmaxUnit },
  pow: { arity: 2, r: Math.pow },
};

const CONSTS: Record<string, number> = { pi: Math.PI, e: Math.E };

/** Names of the supported functions (lower case). */
export const FUNCTION_NAMES: readonly string[] = Object.keys(FUNCS);

// ---------------------------------------------------------------- tokenizer

type Tok =
  | { k: "num"; v: number; pos: number }
  | { k: "id"; s: string; pos: number }
  | { k: "ref"; s: string; pos: number }
  | { k: "op"; s: string; pos: number }
  | { k: "end"; pos: number };

const ID_START = /[A-Za-z_$]/;
const ID_CHAR = /[A-Za-z0-9_$.:#]/;
const NUM = /^(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?/;
const SUFFIX = /^[A-Za-zµμ]*/;

function syntax(msg: string, pos: number): ExprError {
  return new ExprError(`Syntax error at position ${pos + 1}: ${msg}`, pos);
}

export function tokenize(src: string): Tok[] {
  const out: Tok[] = [];
  let i = 0;
  while (i < src.length) {
    const ch = src[i];
    if (/\s/.test(ch)) {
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
      if (src[k] === "(" && !(id.toLowerCase() in FUNCS)) {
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
    if (ch === "*" && src[i + 1] === "*") {
      out.push({ k: "op", s: "^", pos });
      i += 2;
      continue;
    }
    if ("+-*/^(),".includes(ch)) {
      out.push({ k: "op", s: ch, pos });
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
export function parseExpr(src: string): Node {
  const toks = tokenize(src);
  let p = 0;
  const peek = () => toks[p];
  const isOp = (s: string) => {
    const t = toks[p];
    return t.k === "op" && t.s === s;
  };
  const expect = (s: string) => {
    if (!isOp(s)) throw syntax(`expected '${s}'`, toks[p].pos);
    p++;
  };

  function add(): Node {
    let a = mul();
    while (isOp("+") || isOp("-")) {
      const op = (toks[p++] as { s: BinOp }).s;
      a = { t: "bin", op, a, b: mul() };
    }
    return a;
  }
  function mul(): Node {
    let a = unary();
    while (isOp("*") || isOp("/")) {
      const op = (toks[p++] as { s: BinOp }).s;
      a = { t: "bin", op, a, b: unary() };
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
    return power();
  }
  function power(): Node {
    const a = primary();
    if (isOp("^")) {
      p++;
      return { t: "bin", op: "^", a, b: unary() };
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
          args.push(add());
          while (isOp(",")) {
            p++;
            args.push(add());
          }
        }
        expect(")");
        return { t: "call", fn: t.s.toLowerCase(), args, pos: t.pos };
      }
      case "op":
        if (t.s === "(") {
          p++;
          const e = add();
          expect(")");
          return e;
        }
        throw syntax(`unexpected '${t.s}'`, t.pos);
      case "end":
        throw syntax("unexpected end of expression", t.pos);
    }
  }

  const e = add();
  const t = peek();
  if (t.k !== "end") throw syntax(`unexpected '${t.k === "op" ? t.s : src.slice(t.pos).split(/\s/)[0]}'`, t.pos);
  return e;
}

// ---------------------------------------------------------------- binding

/** Expression with variable references resolved to variable indices. */
export type Bound =
  | { t: "num"; v: number }
  | { t: "var"; i: number }
  | { t: "neg"; a: Bound }
  | { t: "bin"; op: BinOp; a: Bound; b: Bound }
  | { t: "call"; fn: FnDef; args: Bound[] };

export interface CompiledExpr {
  src: string;
  bound: Bound;
  /** Inferred unit: `V`, `A`, `W`, `Ω`, `dB`, `°`, `s`, `Hz`... or `""` when unknown/dimensionless. */
  unit: string;
  kind: VarKind;
  /** Set when the whole expression is a single variable (no computation needed). */
  single?: number;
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
  return "";
}

/**
 * Parse `src` and resolve its references against `vars` (variable 0 is the
 * axis). Throws `ExprError` for syntax errors, unknown variables or functions.
 */
export function compileExpr(src: string, vars: readonly WaveVariable[]): CompiledExpr {
  const ast = parseExpr(src);
  const byName = new Map<string, number>();
  vars.forEach((v, i) => {
    const k = v.name.toLowerCase();
    if (!byName.has(k)) byName.set(k, i);
  });
  const unitOf = (i: number): Unit => unitForVar(vars[i].name, vars[i].kind);

  function lookupNode(node: string): Bound | null {
    const n = node.toLowerCase();
    if (n === "0" || n === "gnd") return { t: "num", v: 0 };
    const i = byName.get(`v(${n})`);
    return i === undefined ? null : { t: "var", i };
  }

  function bind(n: Node): [Bound, Unit] {
    switch (n.t) {
      case "num":
        return [n, null];
      case "name": {
        const l = n.name.toLowerCase();
        const exact = byName.get(l);
        if (exact !== undefined) return [{ t: "var", i: exact }, unitOf(exact)];
        const v = byName.get(`v(${l})`);
        if (v !== undefined) return [{ t: "var", i: v }, "V"];
        if (l in CONSTS) return [{ t: "num", v: CONSTS[l] }, null];
        throw new ExprError(`Unknown variable '${n.name}'`, n.pos);
      }
      case "ref": {
        const exact = byName.get(n.name.toLowerCase());
        if (exact !== undefined) return [{ t: "var", i: exact }, unitOf(exact)];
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
        const [a, u] = bind(n.a);
        return [{ t: "neg", a }, u];
      }
      case "bin": {
        const [a, ua] = bind(n.a);
        const [b, ub] = bind(n.b);
        const u = n.op === "+" || n.op === "-" ? addUnit(ua, ub) : n.op === "*" ? mulUnit(ua, ub) : n.op === "/" ? divUnit(ua, ub) : ua === null && ub === null ? null : "";
        return [{ t: "bin", op: n.op, a, b }, u];
      }
      case "call": {
        const fn = FUNCS[n.fn];
        if (!fn) throw new ExprError(`Unknown function '${n.fn}'`, n.pos);
        if (n.args.length !== fn.arity) throw new ExprError(`${n.fn}() takes ${fn.arity} argument${fn.arity === 1 ? "" : "s"}, got ${n.args.length}`, n.pos);
        const bs = n.args.map(bind);
        const us = bs.map((b) => b[1]);
        const u = us.every((x) => x === null) ? null : fn.unit ? fn.unit(us) : "";
        return [{ t: "call", fn, args: bs.map((b) => b[0]) }, u];
      }
    }
  }

  const [bound, u] = bind(ast);
  const unit = u ?? "";
  const kind: VarKind = unit === "V" ? "voltage" : unit === "A" ? "current" : "other";
  return { src, bound, unit, kind, single: bound.t === "var" ? bound.i : undefined };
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

function evalNode(b: Bound, run: WaveRun, n: number): Value {
  switch (b.t) {
    case "num":
      return { re: fill(n, b.v) };
    case "var":
      return { re: run.re[b.i], im: run.im?.[b.i] };
    case "neg": {
      const a = evalNode(b.a, run, n);
      return { re: a.re.map((x) => -x), im: a.im?.map((x) => -x) };
    }
    case "bin":
      return binary(b.op, evalNode(b.a, run, n), evalNode(b.b, run, n), n);
    case "call": {
      const args = b.args.map((a) => evalNode(a, run, n));
      return call(b.fn, args, n);
    }
  }
}

function binary(op: BinOp, a: Value, b: Value, n: number): Value {
  const ar = a.re;
  const br = b.re;
  const re = new Float64Array(n);
  if (!a.im && !b.im) {
    for (let i = 0; i < n; i++) {
      const x = ar[i];
      const y = br[i];
      re[i] = op === "+" ? x + y : op === "-" ? x - y : op === "*" ? x * y : op === "/" ? x / y : Math.pow(x, y);
    }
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
      case "^":
        cpow(x, xi, y, yi);
        break;
    }
    re[i] = oR;
    im[i] = oI;
  }
  return { re, im };
}

function call(fn: FnDef, args: Value[], n: number): Value {
  const re = new Float64Array(n);
  if (fn === FUNCS.pow) return binary("^", args[0], args[1], n);
  if (fn.arity === 2) {
    // min/max: compare real parts (magnitudes for complex data).
    const [a, b] = args;
    const cplx = !!(a.im || b.im);
    const im = cplx ? new Float64Array(n) : undefined;
    const pickMax = fn === FUNCS.max;
    for (let i = 0; i < n; i++) {
      const ka = cplx ? Math.hypot(a.re[i], a.im ? a.im[i] : 0) : a.re[i];
      const kb = cplx ? Math.hypot(b.re[i], b.im ? b.im[i] : 0) : b.re[i];
      const useA = Number.isNaN(ka) || Number.isNaN(kb) ? false : pickMax ? ka >= kb : ka <= kb;
      const w = useA ? a : b;
      re[i] = Number.isNaN(ka) || Number.isNaN(kb) ? NaN : w.re[i];
      if (im) im[i] = w.im ? w.im[i] : 0;
    }
    return { re, im };
  }
  const a = args[0];
  if (a.im && fn.c) {
    const im = new Float64Array(n);
    const c = fn.c;
    for (let i = 0; i < n; i++) {
      c(a.re[i], a.im[i]);
      re[i] = oR;
      im[i] = oI;
    }
    return { re, im };
  }
  const r = fn.r;
  for (let i = 0; i < n; i++) re[i] = r(a.re[i]);
  return { re };
}

/** Evaluate a compiled expression over one run (all `run.points` samples). */
export function evalExpr(c: CompiledExpr, run: WaveRun): Value {
  const n = run.re[0]?.length ?? run.points;
  const v = evalNode(c.bound, run, n);
  // Never alias the dataset's own arrays.
  if (c.bound.t === "var") return { re: v.re.slice(), im: v.im?.slice() };
  return v;
}
