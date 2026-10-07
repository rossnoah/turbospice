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

  it("makes 1-2-5 ticks", () => {
    const { ticks, step } = niceTicks(0, 5e-3, 5);
    expect(step).toBeCloseTo(1e-3);
    expect(ticks.length).toBe(6);
  });
});
