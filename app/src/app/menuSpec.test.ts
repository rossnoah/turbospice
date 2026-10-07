import { describe, expect, it } from "vitest";
import { menuFor } from "./menuSpec";

describe("menu structure", () => {
  it("mirrors LTspice's schematic menu bar", () => {
    expect(menuFor("schematic").map((m) => m.label)).toEqual([
      "File",
      "Edit",
      "Hierarchy",
      "View",
      "Simulate",
      "Tools",
      "Window",
      "Help",
    ]);
  });

  it("has Plot Settings for waveforms", () => {
    expect(menuFor("waveform").map((m) => m.label)).toContain("Plot Settings");
  });
});
