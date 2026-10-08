/**
 * `{param}` values in the editors: the schematic's `.param` definitions,
 * evaluated so a field holding `{rload*2}` can show "= 2 kΩ", and whether a
 * value depends on a `.step`ped parameter. Pure module.
 */
import type { Schematic } from "../model/schematic";
import { parseExpr, type Node } from "../waveform/expr";
import { paramTokens } from "./instAttrs";
import { parseSpiceNumber } from "./units";

export interface ParamEnv {
  /** Lower-case name → expression text (braces removed). */
  defs: Map<string, string>;
  /** Lower-case names swept by `.step param`. */
  stepped: Set<string>;
}

const strip = (s: string) => s.trim().replace(/^\{([\s\S]*)\}$/, "$1").replace(/^'([\s\S]*)'$/, "$1");

/** `.param` and `.step param` directives of a schematic (and extra directive text). */
export function paramEnv(sch: Schematic | null, extraText: string[] = []): ParamEnv {
  const defs = new Map<string, string>();
  const stepped = new Set<string>();
  const texts = [...(sch?.texts.filter((t) => t.kind === "directive").map((t) => t.text) ?? []), ...extraText];
  for (const text of texts) {
    for (const line of text.split("\n")) {
      const p = /^\s*\.param(?:s)?\s+(.*)$/i.exec(line);
      if (p) {
        for (const tok of paramTokens(p[1].replace(/;.*$/, ""))) {
          const eq = tok.indexOf("=");
          if (eq > 0) defs.set(tok.slice(0, eq).trim().toLowerCase(), strip(tok.slice(eq + 1)));
        }
        continue;
      }
      const s = /^\s*\.step\s+(?:(?:oct|dec|lin)\s+)?param\s+(\S+)/i.exec(line);
      if (s) stepped.add(s[1].toLowerCase());
    }
  }
  return { defs, stepped };
}

const CONSTS: Record<string, number> = { pi: Math.PI, e: Math.E, true: 1, false: 0 };

const FN: Record<string, (...a: number[]) => number> = {
  abs: Math.abs,
  sqrt: Math.sqrt,
  exp: Math.exp,
  ln: Math.log,
  log: Math.log,
  log10: Math.log10,
  sin: Math.sin,
  cos: Math.cos,
  tan: Math.tan,
  atan: Math.atan,
  asin: Math.asin,
  acos: Math.acos,
  sinh: Math.sinh,
  cosh: Math.cosh,
  tanh: Math.tanh,
  floor: Math.floor,
  ceil: Math.ceil,
  round: Math.round,
  int: Math.trunc,
  min: Math.min,
  max: Math.max,
  pow: Math.pow,
  pwr: (a, b) => Math.sign(a) * Math.pow(Math.abs(a), b),
  sgn: Math.sign,
  sign: Math.sign,
  hypot: Math.hypot,
  atan2: Math.atan2,
  limit: (x, a, b) => Math.min(Math.max(x, Math.min(a, b)), Math.max(a, b)),
};

export interface EvalResult {
  value: number | null;
  /** Depends on a stepped parameter (the value shown is the first step's). */
  stepped: boolean;
  error: string | null;
}

/** Evaluate a value (`10k`, `{r*2}`, `r*2`) against the parameters. */
export function evalParamValue(text: string, env: ParamEnv): EvalResult {
  const t = strip(text);
  const direct = parseSpiceNumber(t);
  if (direct !== null) return { value: direct, stepped: false, error: null };
  let stepped = false;
  const seen = new Set<string>();
  const evalName = (name: string): number => {
    const k = name.toLowerCase();
    if (k in CONSTS) return CONSTS[k];
    if (env.stepped.has(k)) stepped = true;
    const def = env.defs.get(k);
    if (def === undefined) {
      if (env.stepped.has(k)) throw new Error(`${name} is only set by .step`);
      throw new Error(`unknown parameter ${name}`);
    }
    if (seen.has(k)) throw new Error(`${name} refers to itself`);
    seen.add(k);
    const v = evalText(def);
    seen.delete(k);
    return v;
  };
  const evalNode = (n: Node): number => {
    switch (n.t) {
      case "num":
        return n.v;
      case "name":
        return evalName(n.name);
      case "ref":
        throw new Error(`${n.name} can't be evaluated before a simulation`);
      case "neg":
        return -evalNode(n.a);
      case "not":
        return evalNode(n.a) > 0.5 ? 0 : 1;
      case "bin": {
        const a = evalNode(n.a);
        const b = evalNode(n.b);
        switch (n.op) {
          case "+":
            return a + b;
          case "-":
            return a - b;
          case "*":
            return a * b;
          case "/":
            return a / b;
          case "**":
            return Math.pow(a, b);
          case "^":
            // Boolean XOR in .param expressions, as in the simulator
            return a > 0.5 !== b > 0.5 ? 1 : 0;
          case "&":
            return a > 0.5 && b > 0.5 ? 1 : 0;
          case "|":
            return a > 0.5 || b > 0.5 ? 1 : 0;
          case ">":
            return a > b ? 1 : 0;
          case "<":
            return a < b ? 1 : 0;
          case ">=":
            return a >= b ? 1 : 0;
          case "<=":
            return a <= b ? 1 : 0;
          case "==":
            return a === b ? 1 : 0;
          case "!=":
            return a !== b ? 1 : 0;
        }
        throw new Error(`operator ${n.op as string} isn't evaluated here`);
      }
      case "cond":
        return evalNode(n.c) > 0.5 ? evalNode(n.a) : evalNode(n.b);
      case "at":
        throw new Error("@ can't be evaluated before a simulation");
      case "call": {
        const f = FN[n.fn.toLowerCase()];
        if (!f) throw new Error(`${n.fn}() isn't evaluated here`);
        return f(...n.args.map(evalNode));
      }
    }
  };
  const evalText = (s: string): number => {
    const d = parseSpiceNumber(strip(s));
    if (d !== null) return d;
    return evalNode(parseExpr(strip(s)));
  };
  try {
    const v = evalText(t);
    return { value: Number.isFinite(v) ? v : null, stepped, error: Number.isFinite(v) ? null : "not a finite number" };
  } catch (e) {
    return { value: null, stepped, error: e instanceof Error ? e.message : String(e) };
  }
}
