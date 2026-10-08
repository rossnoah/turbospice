/**
 * The waveform-expression vectors shared with tspice-wave
 * (crates/tspice-wave/tests/data/wave_expr_vectors.json; the Rust side runs
 * them in crates/tspice-wave/tests/wave_expr_vectors.rs).
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { WaveRun, WaveVariable } from "../model/wave";
import { compileExpr, evalExpr } from "./expr";

type Num = number | [number, number];
interface Doc {
  datasets: Record<string, { complex: boolean; runs: Record<string, Num[]>[] }>;
  cases: { ds: string; run?: number; expr: string; expect?: Num[]; error?: boolean }[];
}

const doc = JSON.parse(readFileSync(join(__dirname, "../../../crates/tspice-wave/tests/data/wave_expr_vectors.json"), "utf8")) as Doc;

function load(name: string): { vars: WaveVariable[]; runs: WaveRun[]; complex: boolean } {
  const ds = doc.datasets[name];
  const first = ds.runs[0];
  const axis = "time" in first ? "time" : "frequency";
  const names = [axis, ...Object.keys(first).filter((k) => k !== axis)];
  const vars: WaveVariable[] = names.map((n, i) => ({
    name: n,
    kind: i === 0 ? (axis === "time" ? "time" : "frequency") : n.startsWith("V(") ? "voltage" : "device_current",
  }));
  const runs: WaveRun[] = ds.runs.map((r) => {
    const re = names.map((n) => new Float64Array((r[n] as Num[]).map((v) => (Array.isArray(v) ? v[0] : v))));
    const im = ds.complex ? names.map((n) => new Float64Array((r[n] as Num[]).map((v) => (Array.isArray(v) ? v[1] : 0)))) : undefined;
    return { params: [], points: re[0].length, re, im };
  });
  return { vars, runs, complex: ds.complex };
}

describe("shared waveform expression vectors", () => {
  const sets = Object.fromEntries(Object.keys(doc.datasets).map((k) => [k, load(k)]));
  for (const c of doc.cases) {
    it(`${c.ds}${c.run ? `@${c.run + 1}` : ""}: ${c.expr}`, () => {
      const { vars, runs, complex } = sets[c.ds];
      const run = runs[c.run ?? 0];
      const go = () => evalExpr(compileExpr(c.expr, vars, { complex }), run, runs);
      if (c.error) {
        expect(go).toThrow();
        return;
      }
      const v = go();
      const want = c.expect!;
      expect(v.re.length).toBe(want.length);
      want.forEach((w, i) => {
        const [wr, wi] = Array.isArray(w) ? w : [w, 0];
        const gr = v.re[i];
        const gi = v.im ? v.im[i] : 0;
        const tol = 1e-12 * Math.max(1, Math.hypot(wr, wi));
        expect(Math.hypot(gr - wr, gi - wi), `point ${i}: got ${gr},${gi} want ${wr},${wi}`).toBeLessThanOrEqual(tol);
      });
    });
  }
});
