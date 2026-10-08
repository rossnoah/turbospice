import { describe, expect, it } from "vitest";
import { formatEng, niceTicks } from "./units";

describe("units", () => {
  it("formats with SI prefixes", () => {
    expect(formatEng(0.0012, "s")).toBe("1.2ms");
    expect(formatEng(1500, "Hz")).toBe("1.5kHz");
    expect(formatEng(-2.5e-6, "A")).toBe("-2.5µA");
    expect(formatEng(0, "V")).toBe("0V");
    expect(formatEng(1, "V")).toBe("1V");
  });

  it("picks the prefix after rounding (no 1000m)", () => {
    expect(formatEng(0.99998, "", 4)).toBe("1");
    expect(formatEng(0.99998, "", 5)).toBe("999.98m");
    expect(formatEng(999.96e3, "Hz", 4)).toBe("1MHz");
    expect(formatEng(-0.0099999, "V", 3)).toBe("-10mV");
    expect(formatEng(0.0012345, "s", 3)).toBe("1.23ms");
  });

  it("ticks are exact multiples of the step", () => {
    expect(niceTicks(0, 1, 10).ticks).toEqual([0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1]);
    expect(niceTicks(-0.3, 0.3, 6).ticks).toEqual([-0.3, -0.2, -0.1, 0, 0.1, 0.2, 0.3]);
  });

  it("makes 1-2-5 ticks", () => {
    const { ticks, step } = niceTicks(0, 5e-3, 5);
    expect(step).toBeCloseTo(1e-3);
    expect(ticks.length).toBe(6);
  });
});
