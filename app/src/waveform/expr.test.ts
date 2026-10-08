import { describe, expect, it } from "vitest";
import type { WaveDataset, WaveRun, WaveVariable } from "../model/wave";
import { SeriesCache, defaultTraces, fileVariables, quantityUnit, resolveTrace, resolveTraceChecked, traceError } from "./data";
import { ExprError, compileExpr, evalExpr, parseExpr, suffixScale } from "./expr";
import { WaveformController } from "./controller";

const VARS: WaveVariable[] = [
  { name: "time", kind: "time" },
  { name: "V(a)", kind: "voltage" },
  { name: "V(b)", kind: "voltage" },
  { name: "V(n001)", kind: "voltage" },
  { name: "I(R1)", kind: "device_current" },
  { name: "Ix(u1:out)", kind: "device_current" },
];

function run(): WaveRun {
  return {
    params: [],
    points: 3,
    re: [
      new Float64Array([0, 1, 2]),
      new Float64Array([1, 2, 3]),
      new Float64Array([0.5, 1, -1]),
      new Float64Array([4, 9, 16]),
      new Float64Array([2, 4, 8]),
      new Float64Array([1, 1, 1]),
    ],
  };
}

/** Evaluate `src` on the real test run. */
function ev(src: string): number[] {
  return Array.from(evalExpr(compileExpr(src, VARS), run()).re);
}

/** Evaluate a constant expression. */
function num(src: string): number {
  return ev(src)[0];
}

describe("parsing and arithmetic", () => {
  it("precedence and associativity", () => {
    expect(num("1+2*3")).toBe(7);
    expect(num("(1+2)*3")).toBe(9);
    expect(num("2**3**2")).toBe(512);
    expect(num("2^3")).toBe(0); // XOR on real data (oracle)
    expect(num("0^1")).toBe(1);
    expect(num("2**3")).toBe(8);
    expect(num("-2**2")).toBe(4); // unary minus binds tighter (oracle)
    expect(num("0-2**2")).toBe(-4);
    expect(num("2**-1")).toBe(0.5);
    expect(num("8/4/2")).toBe(1);
    expect(num("10-4-3")).toBe(3);
    expect(num("--3")).toBe(3);
    expect(num("+3")).toBe(3);
  });
  it("engineering suffixes", () => {
    expect(num("1k")).toBe(1000);
    expect(num("1meg")).toBe(1e6);
    expect(num("1MEG")).toBe(1e6);
    expect(num("1M")).toBe(1e-3);
    expect(num("2.2u")).toBeCloseTo(2.2e-6, 20);
    expect(num("4.7µ")).toBeCloseTo(4.7e-6, 20);
    expect(num("10pF")).toBeCloseTo(1e-11, 25);
    expect(num("1e3")).toBe(1000);
    expect(num("1.5e-3k")).toBeCloseTo(1.5);
    expect(num(".5")).toBe(0.5);
    expect(num("3g")).toBe(3e9);
    expect(num("1t")).toBe(1e12);
    expect(num("2f")).toBeCloseTo(2e-15, 30);
    expect(num("1n")).toBeCloseTo(1e-9, 25);
    expect(suffixScale("Volts")).toBe(1);
  });
  it("constants and functions", () => {
    expect(num("pi")).toBeCloseTo(Math.PI);
    expect(num("e")).toBeCloseTo(Math.E);
    expect(num("sqrt(16)")).toBe(4);
    expect(num("abs(-3)")).toBe(3);
    expect(num("ln(e)")).toBeCloseTo(1);
    expect(num("log(e)")).toBeCloseTo(1);
    expect(num("log10(1000)")).toBeCloseTo(3);
    expect(num("exp(0)")).toBe(1);
    expect(num("sin(pi/2)")).toBeCloseTo(1);
    expect(num("cos(0)")).toBe(1);
    expect(num("tan(0)")).toBe(0);
    expect(num("atan(1)")).toBeCloseTo(Math.PI / 4);
    expect(num("tanh(100)")).toBeCloseTo(1);
    expect(num("min(2,3)")).toBe(2);
    expect(num("max(2,3)")).toBe(3);
    expect(num("pow(2,10)")).toBe(1024);
    expect(num("db(0.1)")).toBeCloseTo(-20);
    expect(num("db(-10)")).toBeCloseTo(20);
    expect(num("sgn(-2)")).toBe(-1);
    expect(num("floor(1.7)+ceil(1.2)+round(1.5)+int(-1.7)")).toBe(1 + 2 + 2 - 1);
    expect(num("SQRT(4)")).toBe(2);
  });
});

describe("variables", () => {
  it("references and V(a,b)", () => {
    expect(ev("V(a)")).toEqual([1, 2, 3]);
    expect(ev("v(A)+1")).toEqual([2, 3, 4]);
    expect(ev("V(a,b)")).toEqual([0.5, 1, 4]);
    expect(ev("V(a, b)")).toEqual([0.5, 1, 4]);
    expect(ev("V(a,0)")).toEqual([1, 2, 3]);
    expect(ev("V(a)-V(b)")).toEqual([0.5, 1, 4]);
    expect(ev("I(R1)*2")).toEqual([4, 8, 16]);
    expect(ev("Ix(u1:out)+time")).toEqual([1, 2, 3]);
    expect(ev("n001")).toEqual([4, 9, 16]); // bare node
    expect(ev("sqrt(V(n001))")).toEqual([2, 3, 4]);
    expect(ev("max(V(a),V(b))")).toEqual([1, 2, 3]);
  });
  it("units and kinds", () => {
    const c = (s: string) => compileExpr(s, VARS);
    expect(c("V(a,b)")).toMatchObject({ unit: "V", kind: "voltage" });
    expect(c("V(a)+V(b)-V(n001)")).toMatchObject({ unit: "V", kind: "voltage" });
    expect(c("2*V(a)")).toMatchObject({ unit: "V", kind: "voltage" });
    expect(c("I(R1)+Ix(u1:out)")).toMatchObject({ unit: "A", kind: "current" });
    expect(c("V(n001)*I(R1)")).toMatchObject({ unit: "W", kind: "other" });
    expect(c("V(a)/I(R1)")).toMatchObject({ unit: "Ω" });
    expect(c("V(a)+I(R1)")).toMatchObject({ unit: "", kind: "other" });
    expect(c("db(V(a))").unit).toBe("dB");
    expect(c("time*2").unit).toBe("s");
    expect(c("V(a)").single).toBe(1);
    expect(c("(V(b))").single).toBe(2);
  });
});

describe("errors", () => {
  const err = (s: string): ExprError => {
    try {
      compileExpr(s, VARS);
    } catch (e) {
      expect(e).toBeInstanceOf(ExprError);
      return e as ExprError;
    }
    throw new Error(`expected '${s}' to fail`);
  };
  it("reports syntax errors with positions", () => {
    expect(err("V(a)+").message).toMatch(/Syntax error at position 6: unexpected end/);
    expect(err("1+*2").message).toMatch(/position 3: unexpected '\*'/);
    expect(err("(1+2").message).toMatch(/expected '\)'/);
    expect(err("V(a").message).toMatch(/missing '\)'/);
    expect(err("1 2").message).toMatch(/position 3/);
    expect(err("1 ? 2").pos).toBe(5);
    expect(() => parseExpr("")).toThrow(/unexpected end/);
  });
  it("reports unknown names", () => {
    expect(err("V(x)").message).toBe("Unknown variable 'V(x)'");
    expect(err("V(a,zz)").message).toBe("Unknown variable 'V(zz)'");
    expect(err("I(R9)").message).toBe("Unknown variable 'I(R9)'");
    expect(err("nope+1").message).toBe("Unknown variable 'nope'");
    expect(err("foo(V(a))").message).toBe("Unknown function 'foo'");
    expect(err("min(1)").message).toMatch(/min\(\) takes 2 arguments/);
  });
});

describe("complex math", () => {
  // H = 1 / (1 + j f): a single-pole low-pass, at f = 0, 1, 10.
  const vars: WaveVariable[] = [
    { name: "frequency", kind: "frequency" },
    { name: "V(in)", kind: "voltage" },
    { name: "V(out)", kind: "voltage" },
  ];
  const f = [0, 1, 10];
  const r: WaveRun = {
    params: [],
    points: 3,
    re: [new Float64Array(f), new Float64Array([2, 2, 2]), new Float64Array(f.map((x) => 2 / (1 + x * x)))],
    im: [new Float64Array(3), new Float64Array(3), new Float64Array(f.map((x) => (-2 * x) / (1 + x * x)))],
  };
  const cev = (s: string) => evalExpr(compileExpr(s, vars, { complex: true }), r);

  it("db and phase of a complex ratio", () => {
    const db = Array.from(cev("db(V(out)/V(in))").re);
    expect(db[0]).toBeCloseTo(0);
    expect(db[1]).toBeCloseTo(-3.0103, 3);
    expect(db[2]).toBeCloseTo(10 * Math.log10(1 / 101));
    const ph = Array.from(cev("ph(V(out)/V(in))").re);
    expect(ph[1]).toBeCloseTo(-45);
    expect(ph[2]).toBeCloseTo((-Math.atan(10) * 180) / Math.PI);
    expect(Array.from(cev("phase(V(out))").re)[1]).toBeCloseTo(-45);
  });
  it("complex arithmetic and functions", () => {
    const h = cev("V(out)/V(in)");
    expect(h.re[1]).toBeCloseTo(0.5);
    expect(h.im![1]).toBeCloseTo(-0.5);
    const m = cev("mag(V(out))");
    expect(m.re[1]).toBeCloseTo(Math.SQRT2);
    expect(m.im![1]).toBe(0);
    expect(cev("re(V(out))").re[1]).toBeCloseTo(1);
    expect(cev("im(V(out))").re[1]).toBeCloseTo(-1);
    expect(cev("imag(V(out))").im![1]).toBe(0);
    // 1/(1+j) squared = -j/2
    const sq = cev("(V(out)/V(in))^2");
    expect(sq.re[1]).toBeCloseTo(0);
    expect(sq.im![1]).toBeCloseTo(-0.5);
    // sqrt(-4) = 2j
    const s = cev("sqrt(V(in)*-2)");
    expect(s.re[0]).toBeCloseTo(0);
    expect(s.im![0]).toBeCloseTo(2);
    // exp(ln z) = z
    const z = cev("exp(ln(V(out)))");
    expect(z.re[2]).toBeCloseTo(r.re[2][2]);
    expect(z.im![2]).toBeCloseTo(r.im![2][2]);
    // tan = sin/cos and atan(tan z) = z for small z
    const t = cev("atan(tan(V(out)/10))");
    expect(t.re[1]).toBeCloseTo(0.1);
    expect(t.im![1]).toBeCloseTo(-0.1);
    const w = cev("2*pi*frequency");
    expect(w.re[1]).toBeCloseTo(2 * Math.PI);
  });
});

// ---------------------------------------------------------------- dataset integration

function dataset(): WaveDataset {
  const mk = (k: number): WaveRun => {
    const r = run();
    r.params = [["k", k]];
    r.re = r.re.map((a, i) => (i === 0 ? a : a.map((x) => x * k)));
    return r;
  };
  return { title: "", analysis: "tran", complex: false, logX: false, variables: VARS.map((v) => ({ ...v })), runs: [mk(1), mk(2)], meta: {} };
}

describe("resolveTrace with expressions", () => {
  it("appends a derived variable per run, memoized", () => {
    const d = dataset();
    expect(resolveTrace(d, "V(a)")).toBe(1);
    const i = resolveTrace(d, "V(a,b)");
    expect(i).toBe(6);
    expect(d.variables[6]).toEqual({ name: "V(a,b)", kind: "voltage" });
    expect(Array.from(d.runs[0].re[6])).toEqual([0.5, 1, 4]);
    expect(Array.from(d.runs[1].re[6])).toEqual([1, 2, 8]);
    // Same expression modulo case and spaces: no new variable.
    expect(resolveTrace(d, " v(A, B) ")).toBe(6);
    expect(resolveTrace(d, "V(n001)*I(R1)")).toBe(7);
    expect(d.variables.length).toBe(8);
    expect(quantityUnit(d.variables[7], "re")).toBe("W");
    expect(quantityUnit(d.variables[6], "re")).toBe("V");
    // Derived variables are hidden from variable lists.
    expect(fileVariables(d).map((v) => v.name)).toEqual(VARS.map((v) => v.name));
    expect(defaultTraces(d)).toEqual(["V(a)"]);
    // The series cache works on derived indices.
    const s = new SeriesCache(d).get(1, 7, "re");
    expect(Array.from(s.y)).toEqual([4 * 4 * 2, 9 * 4 * 4, 16 * 8 * 4]);
  });
  it("single references resolve to the file variable", () => {
    const d = dataset();
    expect(resolveTrace(d, "(V(b))")).toBe(2);
    expect(d.variables.length).toBe(VARS.length);
  });
  it("errors are reported and not registered", () => {
    const d = dataset();
    expect(resolveTraceChecked(d, "V(x)*2")).toEqual({ error: "Unknown variable 'V(x)'" });
    expect(resolveTrace(d, "V(a)+")).toBeNull();
    expect(resolveTrace(d, "time")).toBeNull(); // the axis is not a trace
    expect(traceError(d, "time")).toMatch(/x axis/);
    expect(d.variables.length).toBe(VARS.length);
  });
  it("traceError validates without registering", () => {
    const d = dataset();
    expect(traceError(d, "V(a)-V(b)")).toBeNull();
    expect(traceError(d, "a")).toBeNull();
    expect(traceError(d, "bogus(1)")).toBe("Unknown function 'bogus'");
    expect(d.variables.length).toBe(VARS.length);
  });
  it("controller adds expression traces and keeps them across re-runs", () => {
    const doc = WaveformController.fromDataset(dataset(), null);
    expect(doc.addTraces(["V(a)", "V(a,b)", "V(n001)*I(R1)", "V(zz)"])).toEqual(["V(zz): Unknown variable 'V(zz)'"]);
    const names = () => doc.state.panes[0].traces.map((t) => t.name);
    expect(names()).toEqual(["V(a)", "V(a,b)", "V(n001)*I(R1)"]);
    const line = doc.paneModel(doc.state.panes[0]).lines.find((l) => l.trace.name === "V(n001)*I(R1)")!;
    expect(line.unit).toBe("W");
    doc.setDataset(dataset());
    expect(names()).toEqual(["V(a)", "V(a,b)", "V(n001)*I(R1)"]);
    expect(resolveTrace(doc.ds, "V(a,b)")).toBe(VARS.length);
  });
  it("complex datasets get imaginary parts", () => {
    const d = dataset();
    d.complex = true;
    for (const r of d.runs) r.im = r.re.map((a) => new Float64Array(a.length));
    d.runs[0].im![1] = new Float64Array([1, 1, 1]);
    const i = resolveTrace(d, "V(a)*2")!;
    expect(Array.from(d.runs[0].im![i])).toEqual([2, 2, 2]);
    expect(d.runs[1].im!.length).toBe(d.runs[1].re.length);
  });
});
