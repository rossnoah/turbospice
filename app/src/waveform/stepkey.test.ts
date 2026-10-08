import { describe, expect, it } from "vitest";
import { fitChips } from "./stepkey";

describe("step key fit", () => {
  it("shows every chip when they fit", () => {
    expect(fitChips([50, 50, 50], 200, 40)).toBe(3);
  });
  it("leaves room for the +N more chip", () => {
    // 4 chips of 50 in 180 px: 3 fit, but "+1 more" (40) needs room, so 2.
    expect(fitChips([50, 50, 50, 50], 180, 40)).toBe(2);
    expect(fitChips([50, 50, 50, 50], 190, 40)).toBe(3);
  });
  it("keeps a 21-run Monte Carlo key to one row", () => {
    const n = fitChips(Array.from({ length: 21 }, () => 60), 700, 70);
    expect(n).toBeGreaterThan(0);
    expect(n * 60 + 70).toBeLessThanOrEqual(700);
    expect(n).toBeLessThan(21);
  });
  it("shows only +N more when nothing fits", () => {
    expect(fitChips([300, 300], 100, 60)).toBe(0);
  });
});
