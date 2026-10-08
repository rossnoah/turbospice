import { describe, expect, it } from "vitest";
import type { MeasValue } from "../bridge/engine";
import type { WaveDataset } from "../model/wave";
import { marksFor } from "./netlistLint";
import {
  clipBefore,
  formatElapsed,
  includeFiles,
  kindOfDirective,
  logForDisplay,
  logLocations,
  measDataset,
  measSummary,
  progressText,
  resolveAgainst,
  siblingSources,
  steppedMeasNames,
  stoppedText,
} from "./simHelpers";
import { DEFAULT_SIM_SETTINGS, defaultLines, runOptionsFrom, toleranceValid } from "./simSettings";

const ds = (runs: number[][]): WaveDataset => ({
  title: "t",
  analysis: "tran",
  complex: false,
  logX: false,
  variables: [
    { name: "time", kind: "time" },
    { name: "V(a)", kind: "voltage" },
  ],
  runs: runs.map((xs) => ({ params: [], points: xs.length, re: [Float64Array.from(xs), Float64Array.from(xs.map((x) => x * 2))] })),
  meta: {},
});

describe("progress text", () => {
  it("shows t, the end, the step and the time", () => {
    expect(progressText({ kind: "tran", x: 412e-6, xEnd: 1.2e-3, step: 3, steps: 22, elapsedMs: 2900, fraction: 0.1 })).toBe("t = 412µs / 1.2ms · step 3/22 · 2.9 s");
    expect(progressText({ kind: "ac", x: 1000, xEnd: null, step: 1, steps: 1, elapsedMs: 100, fraction: 0.5 })).toBe("f = 1kHz · 0.1 s");
    expect(progressText({ kind: "op", x: null, xEnd: null, step: 0, steps: 0, elapsedMs: 0, fraction: 0.5 })).toBe("50% · 0.0 s");
    expect(stoppedText("tran", 5.02e-3)).toBe("Stopped at t = 5.02ms");
    expect(stoppedText(null, null)).toBe("Stopped");
    expect(kindOfDirective(".AC dec 10 1 1k")).toBe("ac");
  });
});

describe("elapsed time", () => {
  it("reads well for fast runs", () => {
    expect(formatElapsed(0)).toBe("under 1 ms");
    expect(formatElapsed(3.4)).toBe("3 ms");
    expect(formatElapsed(999)).toBe("999 ms");
    expect(formatElapsed(999.6)).toBe("1.00 s");
    expect(formatElapsed(1250)).toBe("1.25 s");
  });
});

describe("Clear Waveforms", () => {
  it("drops points before x, and finished runs entirely", () => {
    const c = clipBefore(ds([[0, 1, 2], [0, 1, 2, 3, 4]]), 2.5);
    expect(c.runs.length).toBe(1);
    expect([...c.runs[0].re[0]]).toEqual([3, 4]);
    expect([...c.runs[0].re[1]]).toEqual([6, 8]);
    expect(clipBefore(ds([[1, 2]]), 0).runs[0].points).toBe(2);
  });
});

const meas = (name: string, step: number, r: number, value?: number, ok = true): MeasValue => ({ name, step, params: { r }, ok, value });

describe(".meas", () => {
  const ms = [meas("vmax", 0, 1000, 0.5), meas("vmax", 1, 2000, 0.7), meas("vmax", 2, 3000, 0.9), meas("trise", 0, 1000, 1e-6), meas("trise", 1, 2000, undefined, false)];
  it("summarises for the toast", () => {
    expect(measSummary([{ name: "vmax", step: 0, ok: true, value: 0.9923 }])).toBe("vmax=992.3m");
    expect(measSummary(ms)).toBe("vmax: 3 steps, trise: 2 steps");
    expect(measSummary([])).toBeNull();
  });
  it("builds a dataset against the step parameter", () => {
    expect(steppedMeasNames(ms)).toEqual(["vmax"]);
    const d = measDataset(ms, ["vmax", "trise"])!;
    expect(d.variables.map((v) => v.name)).toEqual(["r", "vmax", "trise"]);
    expect([...d.runs[0].re[0]]).toEqual([1000, 2000, 3000]);
    expect([...d.runs[0].re[1]]).toEqual([0.5, 0.7, 0.9]);
    expect(Number.isNaN(d.runs[0].re[2][1])).toBe(true);
    expect(measDataset([meas("a", 0, 1, 1)])).toBeNull();
  });
});

describe("files and log locations", () => {
  it("finds file(line:col) references", () => {
    const l = logLocations("/a/b/x.cir(4:21): warning: Corrected\nC:\\w\\y.net(7): error");
    expect(l.map((x) => [x.file, x.line, x.col])).toEqual([
      ["/a/b/x.cir", 4, 21],
      ["C:\\w\\y.net", 7, undefined],
    ]);
  });
  it("guesses sources and includes", () => {
    expect(siblingSources("/a/rc.log")).toEqual(["/a/rc.asc", "/a/rc.cir", "/a/rc.net", "/a/rc.sp"]);
    expect(siblingSources("/a/rc.op.raw")[0]).toBe("/a/rc.asc");
    expect(includeFiles('* t\n.include parts.inc\n.lib "my lib.lib"\n.inc x.sub')).toEqual(["parts.inc", "my lib.lib", "x.sub"]);
    expect(resolveAgainst("/a/b", "c.inc")).toBe("/a/b/c.inc");
    expect(resolveAgainst("/a/b", "/x/c.inc")).toBe("/x/c.inc");
  });
});

describe("simulation settings", () => {
  it("turn into default .options lines", () => {
    expect(defaultLines(DEFAULT_SIM_SETTINGS)).toEqual([]);
    const s = { ...DEFAULT_SIM_SETTINGS, method: "gear" as const, tol: { ...DEFAULT_SIM_SETTINGS.tol, reltol: "1e-4", gmin: "bad" }, skipGmin: true, compress: false };
    expect(defaultLines(s)).toEqual([".options method=gear reltol=1e-4 gminsteps=0 plotwinsize=0"]);
    expect(toleranceValid("1e-4")).toBe(true);
    expect(toleranceValid("-1")).toBe(false);
    expect(toleranceValid("")).toBe(true);
    expect(runOptionsFrom(DEFAULT_SIM_SETTINGS).saveDefaults).toBeNull();
    const sub = runOptionsFrom({ ...DEFAULT_SIM_SETTINGS, save: { ...DEFAULT_SIM_SETTINGS.save, subckt_voltages: true } });
    expect(sub.saveDefaults?.subckt_voltages).toBe(true);
  });
});

describe("netlist lint markers", () => {
  it("map 1-based line/col to document ranges", () => {
    const text = "* t\nR1 a 0 1k\n.step param r 3k 1k 1k\n";
    const m = marksFor(text, [
      { severity: "warning", code: "step-sign", message: "Corrected wrong sign of increment.", line: 3, col: 21, end_line: 3, end_col: 23 },
      { severity: "error", code: "simulation", message: "bad", line: 2 },
      { severity: "error", code: "x", message: "no line" },
    ]);
    expect(m.length).toBe(2);
    expect(text.slice(m[0].from, m[0].to)).toBe("R1 a 0 1k");
    expect(text.slice(m[1].from, m[1].to)).toBe("1k");
    expect(m[1].severity).toBe("warning");
  });
});

describe("log panel text (G-09)", () => {
  it("shows the doubled inspection line once per step and leaves the rest", () => {
    const log = [".step r=1000", "solver = Normal", ".OP point found by inspection.", ".OP point found by inspection.", "", ".step r=2000", ".OP point found by inspection.", ".OP point found by inspection.", "Done"].join("\n");
    expect(logForDisplay(log)).toBe([".step r=1000", "solver = Normal", ".OP point found by inspection.", "", ".step r=2000", ".OP point found by inspection.", "Done"].join("\n"));
    expect(logForDisplay("a\r\n.OP point found by inspection.\r\n.OP point found by inspection.\r\nb")).toBe("a\r\n.OP point found by inspection.\r\nb");
    // A .dc prints it once; other repeated lines stay.
    expect(logForDisplay(".OP point found by inspection.\nx\nx")).toBe(".OP point found by inspection.\nx\nx");
  });
});
