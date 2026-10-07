import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { beforeAll, describe, expect, it } from "vitest";
import type { WaveDataset } from "../model/wave";
import { parseRaw } from "../temp/raw";
import { engineAvailable, rpc } from "../testing/engineRpc";
import { average, integrate, partResults, rms } from "./simResults";

let available = false;
beforeAll(() => {
  available = engineAvailable();
}, 600_000);

const RC = [
  "* RC fixture for the Simulation results card",
  "V1 in 0 PULSE(0 1 0 1u 1u 0.5m 1m)",
  "R1 in out 1k",
  "C1 out 0 1u",
  ".tran 0 5m 0 10u",
  ".options plotwinsize=0 numdgt=16",
  ".meas tran irms RMS I(R1)",
  ".meas tran ipk MAX abs(I(R1))",
  ".meas tran vpk MAX abs(V(in,out))",
  ".meas tran pavg AVG V(in,out)*I(R1)",
  ".end",
  "",
].join("\n");

function meas(log: string, name: string): number {
  const m = new RegExp(`^${name}:.*?=\\s*([-+0-9.eE]+)`, "mi").exec(log);
  if (!m) throw new Error(`no .meas ${name} in log`);
  return Number(m[1]);
}

const near = (a: number, b: number, rel = 1e-6) => expect(Math.abs(a - b)).toBeLessThanOrEqual(rel * Math.max(Math.abs(a), Math.abs(b)));

describe("integrals", () => {
  it("integrates non-uniform samples", () => {
    const x = [0, 1, 3];
    expect(integrate(x, [1, 1, 1])).toBe(3);
    expect(average(x, [0, 2, 2])).toBeCloseTo(5 / 3);
    expect(rms([0, 1], [2, 2])).toBeCloseTo(2, 12);
  });
});

describe("Simulation results card", () => {
  it("matches .meas on the RC fixture within 1e-6", () => {
    if (!available) return;
    const dir = mkdtempSync(join(tmpdir(), "tspice-simres-"));
    const path = join(dir, "rc.cir");
    writeFileSync(path, RC);
    const [r] = rpc([["sim_run", { path, text: RC, searchPaths: [], libRoot: null }]]) as { ok: boolean; rawPath: string; logPath: string }[];
    expect(r.ok).toBe(true);
    const log = readFileSync(r.logPath).toString("utf8").replace(/\0/g, "");
    const ds: WaveDataset = parseRaw(new Uint8Array(readFileSync(r.rawPath)), log);
    const res = partResults(ds, "R1", "R1", ["A", "B"], ["in", "out"]);
    expect(res).not.toBeNull();
    const row = (label: string) => res!.rows.find((x) => x.label === label)!;
    near(row("RMS current").value, meas(log, "irms"));
    near(row("Peak current").value, meas(log, "ipk"));
    near(row("Peak |V| across").value, meas(log, "vpk"));
    near(row("Average power").value, meas(log, "pavg"));
    expect(row("RMS current").expr).toBe("I(R1)");
    expect(row("Average power").expr).toBe("V(in,out)*I(R1)");
  });
});
