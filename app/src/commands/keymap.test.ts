import { describe, expect, it } from "vitest";
import { effectiveBindings, eventToKey, lookupKey, toAccelerator } from "./keymap";

const ev = (code: string, mods: Partial<{ ctrlKey: boolean; metaKey: boolean; altKey: boolean; shiftKey: boolean }> = {}) => ({
  code,
  key: "",
  ctrlKey: false,
  metaKey: false,
  altKey: false,
  shiftKey: false,
  ...mods,
});

describe("keymap", () => {
  it("normalizes events to canonical keys", () => {
    expect(eventToKey(ev("KeyR"))).toBe("R");
    expect(eventToKey(ev("KeyZ", { shiftKey: true }))).toBe("Shift+Z");
    expect(eventToKey(ev("Period"))).toBe(".");
    expect(eventToKey(ev("F9", { shiftKey: true }))).toBe("Shift+F9");
    expect(eventToKey(ev("KeyR", { altKey: true }))).toBe("Alt+R");
    expect(eventToKey(ev("ShiftLeft"))).toBeNull();
  });

  it("resolves the LTspice 26 defaults per context", () => {
    expect(lookupKey("schematic", "W")).toBe("sch.wire");
    expect(lookupKey("schematic", "Z")).toBe("sch.zoomArea");
    expect(lookupKey("waveform", "A")).toBe("wave.addTrace");
    expect(lookupKey("schematic", "A")).toBe("sch.configureAnalysis");
    // falls back to global
    expect(lookupKey("netlist", "Ctrl+O")).toBe("file.open");
  });

  it("has a classic preset", () => {
    const classic = effectiveBindings("classic", []);
    const wire = classic.find((b) => b.context === "schematic" && b.command === "sch.wire");
    expect(wire?.keys).toEqual(["F3"]);
    const undo = classic.find((b) => b.context === "schematic" && b.command === "sch.undo");
    expect(undo?.keys).toEqual(["F9"]);
  });

  it("applies user overrides", () => {
    const b = effectiveBindings("default", [{ context: "schematic", command: "sch.wire", keys: ["F3"] }]);
    expect(b.find((x) => x.command === "sch.wire")?.keys).toEqual(["F3"]);
  });

  it("makes native accelerators only for modified keys", () => {
    expect(toAccelerator("Ctrl+Shift+Z")).toBe("CmdOrCtrl+Shift+Z");
    expect(toAccelerator("R")).toBeUndefined();
  });
});
