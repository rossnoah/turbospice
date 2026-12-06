import { describe, expect, it } from "vitest";
import { exampleFromSearch, exampleSlug, withoutExample } from "./exampleSlug";

const FILES = ["rc_lowpass_ac.asc", "lc_resonance.asc"];

describe("example links", () => {
  it("slugs a file name", () => {
    expect(exampleSlug("rc_lowpass_ac.asc")).toBe("rc-lowpass-ac");
    expect(exampleSlug("CE_Amplifier.ASC")).toBe("ce-amplifier");
  });
  it("finds the example an address names", () => {
    expect(exampleFromSearch("?example=rc-lowpass-ac", FILES)).toBe("rc_lowpass_ac.asc");
    expect(exampleFromSearch("?x=1&example=LC-Resonance", FILES)).toBe("lc_resonance.asc");
    expect(exampleFromSearch("?example=lc_resonance.asc", FILES)).toBe("lc_resonance.asc");
  });
  it("ignores unknown names and other addresses", () => {
    expect(exampleFromSearch("?example=../../etc", FILES)).toBeUndefined();
    expect(exampleFromSearch("?float=plot", FILES)).toBeUndefined();
    expect(exampleFromSearch("", FILES)).toBeUndefined();
  });
  it("drops only the example parameter", () => {
    expect(withoutExample("?example=a&float=plot")).toBe("?float=plot");
    expect(withoutExample("?example=a")).toBe("");
  });
});
