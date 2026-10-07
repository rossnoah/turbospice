import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { parseEngNumber, parseRaw } from "./raw";

const fx = (n: string) => new Uint8Array(readFileSync(join(__dirname, "../../fixtures", n)));

describe("temp raw reader", () => {
  it("reads a transient file", () => {
    const ds = parseRaw(fx("rc_tran.raw"));
    expect(ds.analysis).toBe("tran");
    expect(ds.variables.map((v) => v.name)).toContain("V(out)");
    expect(ds.runs).toHaveLength(1);
    expect(ds.runs[0].points).toBe(1087);
    expect(ds.runs[0].re[0][1086]).toBeCloseTo(5e-3, 9);
  });

  it("reads complex AC data with a log axis", () => {
    const ds = parseRaw(fx("rc_ac.raw"));
    expect(ds.complex).toBe(true);
    expect(ds.logX).toBe(true);
    expect(ds.runs[0].re[0][0]).toBeCloseTo(10);
    expect(ds.runs[0].im).toBeDefined();
  });

  it("splits stepped runs and attaches params from the log", () => {
    const log = readFileSync(join(__dirname, "../../fixtures/rc_step.log"), "utf8");
    const ds = parseRaw(fx("rc_step.raw"), log);
    expect(ds.runs).toHaveLength(3);
    expect(ds.runs[2].params).toEqual([["r", 5000]]);
  });

  it("reads double precision", () => {
    const ds = parseRaw(fx("rc_double.raw"));
    expect(ds.runs[0].points).toBe(1087);
  });

  it("parses engineering numbers", () => {
    expect(parseEngNumber("2k")).toBe(2000);
    expect(parseEngNumber("1meg")).toBe(1e6);
    expect(parseEngNumber("x")).toBeNull();
  });
});
