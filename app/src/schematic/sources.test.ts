import { beforeAll, describe, expect, it } from "vitest";
import { engineAvailable, rpc } from "../testing/engineRpc";
import { autoWindow, emptySpec, formatSourceSpec, parsePointText, parseSourceSpec, parseSpiceNumber, pwlPoints, sampleSource, sourceValueAt, type SourceSpec } from "./sources";

const close = (a: number, b: number, tol = 1e-9) => expect(Math.abs(a - b)).toBeLessThanOrEqual(tol * Math.max(1, Math.abs(b)));

describe("parseSpiceNumber", () => {
  it.each([
    ["1", 1],
    ["1k", 1e3],
    ["10meg", 10e6],
    ["10MEG", 10e6],
    ["1u", 1e-6],
    ["2.2µ", 2.2e-6],
    ["3k3", 3.3e3],
    ["4u7", 4.7e-6],
    ["1.2k3", 1500],
    ["1M", 1e-3],
    ["10uF", 10e-6],
    ["5V", 5],
    ["1e3k", 1e6],
    [".5", 0.5],
    ["-1.5n", -1.5e-9],
    ["+2", 2],
    ["1mil", 25.4e-6],
    ["100p", 100e-12],
    ["2f", 2e-15],
  ])("%s", (s, v) => close(parseSpiceNumber(s)!, v));

  it.each(["", "abc", "{x}", "1k5V", "1 2", "k1", "1(2)"])("rejects %s", (s) => {
    expect(parseSpiceNumber(s)).toBeNull();
  });
});

function roundTrip(value: string, value2?: string, spiceLine?: string) {
  const out = formatSourceSpec(parseSourceSpec(value, value2, spiceLine));
  expect(out.value).toBe(value);
  expect(out.value2).toBe(value2 ?? null);
  expect(out.spiceLine).toBe(spiceLine ?? null);
}

describe("parseSourceSpec / formatSourceSpec", () => {
  it("round-trips canonical forms", () => {
    roundTrip("5");
    roundTrip("{vin}");
    roundTrip("PULSE(0 5 0 1n 1n 1m 2m)");
    roundTrip("PULSE(0 5 0 1n 1n 1m 2m 3)", "AC 1", "Rser=1 Cpar=10p");
    roundTrip("SINE(0 1 1k)", "AC 1 90");
    roundTrip("SIN(0 1 {f})");
    roundTrip("EXP(0 1 1u 1u 5u 2u)");
    roundTrip("SFFM(0 1 10k 5 1k)");
    roundTrip("PWL(0 0 1m 1 +1m 0)");
    roundTrip("PWL file=points.txt");
    roundTrip("DC 1 PULSE(0 1 0 1n 1n 1u 2u)");
    roundTrip("PWL REPEAT FOREVER (0 0 1m 1 2m 0) ENDREPEAT");
    roundTrip("1 load");
    roundTrip("PULSE(0 1 0 1n 1n 1u 2u) Trigger=V(en)>0.5");
  });

  it("drops the symbol placeholder Value (R1-02)", () => {
    for (const ph of ["V", "I", "v"]) {
      const s = parseSourceSpec(ph);
      expect(s.extra).toBe("");
      expect(s.dc).toBe("");
      s.fn = "sine";
      s.args = ["0", "1", "1k"];
      expect(formatSourceSpec(s).value).toBe("SINE(0 1 1k)");
    }
    // A real option token is kept.
    expect(parseSourceSpec("5 Trigger=V(en)>0.5").extra).toBe("Trigger=V(en)>0.5");
  });

  it("parses functions and options", () => {
    const s = parseSourceSpec("pulse (0, 5, 0, 1n, 1n, 1m, 2m)", "AC 2 45", "Rser = 1 Cpar=10p");
    expect(s.fn).toBe("pulse");
    expect(s.keyword).toBe("pulse");
    expect(s.args).toEqual(["0", "5", "0", "1n", "1n", "1m", "2m"]);
    expect(s.ac).toEqual({ amp: "2", phase: "45" });
    expect(s.rser).toBe("1");
    expect(s.cpar).toBe("10p");
    expect(formatSourceSpec(s)).toEqual({ value: "pulse(0 5 0 1n 1n 1m 2m)", value2: "AC 2 45", spiceLine: "Rser=1 Cpar=10p" });
  });

  it("parses DC and AC in Value", () => {
    const s = parseSourceSpec("DC 1 AC 1");
    expect(s.dc).toBe("1");
    expect(s.dcKeyword).toBe(true);
    expect(s.ac).toEqual({ amp: "1", phase: "" });
    expect(formatSourceSpec(s)).toEqual({ value: "DC 1", value2: "AC 1", spiceLine: null });
    expect(parseSourceSpec("AC=2").ac).toEqual({ amp: "2", phase: "" });
  });

  it("keeps PWL points and files", () => {
    const s = parseSourceSpec("PWL(0,0 1m,1 2m,0)");
    expect(s.fn).toBe("pwl");
    expect(s.pwl).toEqual([
      ["0", "0"],
      ["1m", "1"],
      ["2m", "0"],
    ]);
    const f = parseSourceSpec('PWL file="my points.txt"');
    expect(f.fn).toBe("pwlfile");
    expect(f.pwlFile).toBe('"my points.txt"');
    expect(formatSourceSpec({ ...emptySpec(), fn: "pwlfile", pwlFile: "a b.txt" }).value).toBe('PWL file="a b.txt"');
  });

  it("models PWL scale factors and keeps AC", () => {
    const s = parseSourceSpec("PWL TIME_SCALE_FACTOR=2 (0 0 1 1) AC 1");
    expect(s.fn).toBe("pwl");
    expect(s.pwlOpts).toEqual({ repeat: "", timeScale: "2", valueScale: "" });
    expect(s.pwl).toEqual([
      ["0", "0"],
      ["1", "1"],
    ]);
    expect(s.ac?.amp).toBe("1");
    expect(formatSourceSpec(s).value).toBe("PWL TIME_SCALE_FACTOR=2 (0 0 1 1)");
  });

  it("keeps nested PWL repeats as raw text", () => {
    const s = parseSourceSpec("PWL REPEAT FOR 2 (0 0 1 1) REPEAT FOREVER (2 0 3 1) ENDREPEAT ENDREPEAT");
    expect(s.fn).toBe("raw");
  });

  it("round-trips every PWL and table option (P1-29)", () => {
    roundTrip("PWL REPEAT FOR 3 (0 0 1m 1 2m 0) ENDREPEAT");
    roundTrip("PWL REPEAT FOREVER (0 0 1m 1 2m 0) ENDREPEAT");
    roundTrip("PWL TIME_SCALE_FACTOR=2 VALUE_SCALE_FACTOR=3 file=pts.txt");
    roundTrip("PWL VALUE_SCALE_FACTOR={k} REPEAT FOR 2 file=\"my points.txt\" ENDREPEAT");
    roundTrip("PWL SCOPEDATA=scope.txt");
    roundTrip("TABLE(0 0 1 1m 2 1.5m)");
    roundTrip("tbl=(0,0,1,1m,2,1.5m)");
    const t = parseSourceSpec("TABLE(0 0 1 1m)");
    expect(t.fn).toBe("table");
    expect(t.table).toEqual([
      ["0", "0"],
      ["1", "1m"],
    ]);
    const f = parseSourceSpec("PWL SCOPEDATA=scope.txt");
    expect(f.fn).toBe("scopedata");
    expect(f.pwlFile).toBe("scope.txt");
    // Switching a file source to the tolerant (SCOPEDATA) reader keeps the file and options.
    const g = parseSourceSpec("PWL TIME_SCALE_FACTOR=2 file=pts.txt");
    expect(formatSourceSpec({ ...g, fn: "scopedata" }).value).toBe("PWL TIME_SCALE_FACTOR=2 SCOPEDATA=pts.txt");
  });

  it("applies scale factors and repeats in the preview", () => {
    const s = parseSourceSpec("PWL TIME_SCALE_FACTOR=2 VALUE_SCALE_FACTOR=3 REPEAT FOR 2 (0 0 1m 1 2m 0) ENDREPEAT");
    expect(pwlPoints(s, 1)).toEqual([
      [0, 0],
      [0.002, 3],
      [0.004, 0],
      [0.006, 3],
      [0.008, 0],
    ]);
    // LTspice's own example: each repetition starts where the last ended.
    const r = parseSourceSpec("PWL REPEAT FOR 3 (1 10 3 30) ENDREPEAT");
    expect(pwlPoints(r, 1).map(([t]) => t)).toEqual([1, 3, 4, 6, 7, 9]);
    close(sourceValueAt(s, 0.003), 1.5);
  });

  it("preserves unknown tokens and the load flag", () => {
    const s = parseSourceSpec("1 step(1, 2) load");
    expect(s.dc).toBe("1");
    expect(s.extra).toBe("step(1, 2)");
    expect(s.load).toBe(true);
  });

  it("fills blank arguments and drops trailing blanks", () => {
    const s: SourceSpec = { ...emptySpec(), fn: "pulse", args: ["0", "1", "", "1n", "", "", "", ""] };
    expect(formatSourceSpec(s).value).toBe("PULSE(0 1 0 1n 0)");
    const t: SourceSpec = { ...emptySpec(), fn: "sine", args: ["0", "1", "1k", "", "", "", ""], dc: "2" };
    expect(formatSourceSpec(t).value).toBe("DC 2 SINE(0 1 1k)");
  });

  it("drops empty AC and parasitics", () => {
    const s: SourceSpec = { ...emptySpec(), dc: "3", ac: { amp: "", phase: "" } };
    expect(formatSourceSpec(s)).toEqual({ value: "3", value2: null, spiceLine: null });
  });
});

describe("parsePointText", () => {
  it("reads columns and flat lists", () => {
    expect(parsePointText("0\t0\n1m\t5\r\n2m, 0\n")).toEqual([
      ["0", "0"],
      ["1m", "5"],
      ["2m", "0"],
    ]);
    expect(parsePointText("* header\n0 1 2 3 4")).toEqual([
      ["0", "1"],
      ["2", "3"],
      ["4", ""],
    ]);
  });
});

describe("sampleSource", () => {
  it("PULSE", () => {
    const s = parseSourceSpec("PULSE(0 5 1m 1m 1m 2m 10m 2)");
    expect(sourceValueAt(s, 0.5e-3)).toBe(0);
    close(sourceValueAt(s, 1.5e-3), 2.5);
    expect(sourceValueAt(s, 3e-3)).toBe(5);
    close(sourceValueAt(s, 4.5e-3), 2.5);
    expect(sourceValueAt(s, 6e-3)).toBe(0);
    expect(sourceValueAt(s, 13e-3)).toBe(5); // second cycle
    expect(sourceValueAt(s, 23e-3)).toBe(0); // after Ncycles
    const w = sampleSource(s);
    close(w.tStop, 1e-3 + 10e-3 * 2.5);
    expect(w.v.some((v) => v === 5)).toBe(true);
  });

  it("PULSE with zero edges draws vertical steps", () => {
    const w = sampleSource(parseSourceSpec("PULSE(0 1 0 0 0 1m 2m)"), 4e-3, 10);
    const i = w.t.findIndex((t) => t === 1e-3);
    expect(i).toBeGreaterThan(0);
    expect(w.v[i - 1]).toBe(1);
    expect(w.v[i]).toBe(0);
  });

  it("SINE with delay, damping, phase and cycles", () => {
    const s = parseSourceSpec("SINE(1 2 1k 1m 0 90)");
    close(sourceValueAt(s, 0.5e-3), 3); // before delay: offset + amp*sin(phi)
    close(sourceValueAt(s, 1e-3 + 0.25e-3), 1); // cos at quarter period
    const d = parseSourceSpec("SINE(0 1 1k 0 1000)");
    close(sourceValueAt(d, 0.25e-3), Math.exp(-0.25));
    const n = parseSourceSpec("SINE(0 1 1k 0 0 0 1.25)");
    close(sourceValueAt(n, 5e-3), 1, 1e-9); // holds value at 1.25 cycles
    close(autoWindow(parseSourceSpec("SINE(0 1 1k)")), 3e-3);
    expect(sampleSource(parseSourceSpec("SINE(0 1 1meg)"), 1e-3).t.length).toBeGreaterThan(4000);
  });

  it("EXP", () => {
    const s = parseSourceSpec("EXP(0 1 1m 1m 5m 2m)");
    expect(sourceValueAt(s, 0.5e-3)).toBe(0);
    close(sourceValueAt(s, 2e-3), 1 - Math.exp(-1));
    const t = 7e-3;
    close(sourceValueAt(s, t), 1 - Math.exp(-6) - (1 - Math.exp(-1)));
    close(autoWindow(s), 5e-3 + 10e-3);
  });

  it("SFFM", () => {
    const s = parseSourceSpec("SFFM(1 2 10k 3 1k)");
    const t = 37e-6;
    close(sourceValueAt(s, t), 1 + 2 * Math.sin(2 * Math.PI * 10e3 * t + 3 * Math.sin(2 * Math.PI * 1e3 * t)));
    close(autoWindow(s), 2e-3);
  });

  it("PWL interpolates, holds, and handles relative times", () => {
    const s = parseSourceSpec("PWL(1m 0 2m 4 +1m 2)");
    expect(sourceValueAt(s, 0)).toBe(0);
    close(sourceValueAt(s, 1.5e-3), 2);
    close(sourceValueAt(s, 2.5e-3), 3);
    expect(sourceValueAt(s, 10e-3)).toBe(2);
    close(autoWindow(s), 3.3e-3);
  });

  it("DC only is constant", () => {
    const w = sampleSource(parseSourceSpec("2.5"), 1, 5);
    expect(w.v).toEqual([2.5, 2.5, 2.5, 2.5, 2.5]);
  });

  it("reports unevaluable specs", () => {
    expect(sampleSource(parseSourceSpec("PULSE(0 {v} 0 1n 1n 1m 2m)")).error).toMatch(/\{v\}/);
    expect(sampleSource(parseSourceSpec("PWL file=x.txt")).error).toBeTruthy();
    expect(sampleSource(parseSourceSpec("PWL(0 0 2m 1 1m 0)")).error).toMatch(/decrease/);
    expect(sampleSource(parseSourceSpec("PULSE(0 abc 0 1n 1n)")).error).toMatch(/not a number/);
  });
});

describe("Source dialog options in the netlist (P1-29)", () => {
  let available = false;
  beforeAll(() => {
    available = engineAvailable();
  }, 600_000);
  it.each([
    ["V", "PWL REPEAT FOR 3 (0 0 1m 1 2m 0) ENDREPEAT"],
    ["V", "PWL TIME_SCALE_FACTOR=2 VALUE_SCALE_FACTOR=3 file=pts.txt"],
    ["V", "PWL SCOPEDATA=scope.txt"],
    ["I", "TABLE(0 0 1 1m 2 1.5m)"],
  ])("%s source %s", (kind, value) => {
    if (!available) return;
    const spec = parseSourceSpec(value);
    const out = formatSourceSpec(spec);
    expect(out.value).toBe(value);
    const sym = kind === "V" ? "voltage" : "current";
    const asc = ["Version 4", "SHEET 1 880 680", `SYMBOL ${sym} 0 0 R0`, `SYMATTR InstName ${kind}1`, `SYMATTR Value ${out.value}`, ""].join("\n");
    const doc = rpc([["schematic_parse", { text: asc }]])[0];
    const net = rpc([["schematic_netlist", { path: null, schematic: doc, searchPaths: [], libRoot: null }]])[0] as { text: string };
    expect(net.text).toContain(`${kind}1 `);
    expect(net.text).toContain(` ${value}`);
  });
});
