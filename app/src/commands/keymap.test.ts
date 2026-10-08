import { describe, expect, it } from "vitest";
import { effectiveBindings, eventToKey, formatKey, lookupKey, menuLabel, normalizeKey, presetBindings, reservedChord, toAccelerator } from "./keymap";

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
    const classic = effectiveBindings("ltspiceClassic", []);
    const wire = classic.find((b) => b.context === "schematic" && b.command === "sch.wire");
    expect(wire?.keys).toEqual(["F3"]);
    const undo = classic.find((b) => b.context === "schematic" && b.command === "sch.undo");
    expect(undo?.keys).toContain("F9");
  });

  it("applies user overrides", () => {
    const b = effectiveBindings("ltspice26", [{ context: "schematic", command: "sch.wire", keys: ["F3"] }]);
    expect(b.find((x) => x.command === "sch.wire")?.keys).toEqual(["F3"]);
  });

  it("makes native accelerators for modified keys and F-keys only", () => {
    expect(toAccelerator("Ctrl+Shift+Z")).toBe("CmdOrCtrl+Shift+Z");
    expect(toAccelerator("R")).toBeUndefined();
    expect(toAccelerator("Space")).toBeUndefined();
    expect(toAccelerator("F3")).toBe("F3");
    expect(toAccelerator("Shift+F9")).toBe("Shift+F9");
    expect(toAccelerator("Control+H")).toBe("Ctrl+H");
    expect(toAccelerator("Ctrl+Shift+]")).toBe("CmdOrCtrl+Shift+BracketRight");
  });
});

describe("macOS key conflicts (P1-65)", () => {
  const find = (b: ReturnType<typeof presetBindings>, ctx: string, cmd: string) => b.find((x) => x.context === ctx && x.command === cmd)?.keys;

  it("reads the physical Control key separately from Cmd on macOS", () => {
    expect(eventToKey(ev("KeyH", { ctrlKey: true }), true)).toBe("Control+H");
    expect(eventToKey(ev("KeyH", { metaKey: true }), true)).toBe("Ctrl+H");
    expect(eventToKey(ev("Tab", { ctrlKey: true, shiftKey: true }), true)).toBe("Control+Shift+Tab");
    // Elsewhere Control is the primary modifier.
    expect(eventToKey(ev("KeyH", { ctrlKey: true }), false)).toBe("Ctrl+H");
  });

  it("normalizes Control+ to Ctrl+ off macOS", () => {
    expect(normalizeKey("Control+Tab", false)).toBe("Ctrl+Tab");
    expect(normalizeKey("Control+Shift+Tab", false)).toBe("Ctrl+Shift+Tab");
    expect(normalizeKey("Control+Tab", true)).toBe("Control+Tab");
  });

  it("moves presets off Spotlight and Hide on macOS", () => {
    const mac = presetBindings("ltspice26", true);
    expect(find(mac, "waveform", "wave.reloadPlt")).toEqual(["Ctrl+Shift+Space"]);
    const macClassic = presetBindings("ltspiceClassic", true);
    expect(find(macClassic, "schematic", "sim.stop")).toEqual(["Control+H"]);
    // Windows/Linux keep LTspice's keys.
    expect(find(presetBindings("ltspice26", false), "waveform", "wave.reloadPlt")).toEqual(["Ctrl+Space"]);
    expect(find(presetBindings("ltspiceClassic", false), "schematic", "sim.stop")).toEqual(["Ctrl+H"]);
  });

  it("switches tabs with Control+Tab and Cmd+Shift+] / [", () => {
    expect(find(presetBindings("ltspice26", true), "global", "window.nextTab")).toEqual(["Control+Tab", "Ctrl+Shift+]"]);
    expect(find(presetBindings("ltspice26", true), "global", "window.prevTab")).toEqual(["Control+Shift+Tab", "Ctrl+Shift+["]);
    expect(find(presetBindings("ltspice26", false), "global", "window.nextTab")).toEqual(["Ctrl+Tab", "Ctrl+Shift+]"]);
  });

  it("flags OS-reserved chords for the keyboard editor", () => {
    expect(reservedChord("Ctrl+Space", true)).toMatch(/Spotlight/);
    expect(reservedChord("Ctrl+H", true)).toMatch(/Hide/);
    expect(reservedChord("Control+H", true)).toBeNull();
    expect(reservedChord("Alt+F4", false)).toMatch(/clos/);
  });

  it("shows the physical Control key as a caret symbol on macOS", () => {
    expect(formatKey("Control+H", true)).toBe("\u2303H");
    expect(formatKey("Ctrl+Shift+Z", true)).toBe("\u21e7\u2318Z");
    expect(formatKey("Ctrl+Shift+Z", false)).toBe("Ctrl+Shift+Z");
  });

  it("moves help to F1 and keeps About off it", () => {
    const b = effectiveBindings("ltspice26", [], false);
    expect(b.find((x) => x.command === "help.contents")?.keys).toEqual(["F1", "Shift+F1"]);
    expect(b.find((x) => x.command === "help.about")).toBeUndefined();
  });
});

describe("native menu hints (P1-62)", () => {
  it("appends single keys to the label and leaves accelerators to the menu", () => {
    expect(menuLabel("Resistor", "R", false)).toBe("Resistor\tR");
    expect(menuLabel("Resistor", "R", true)).toBe("Resistor  (R)");
    expect(menuLabel("Zoom to Fit", "Space", true)).toBe("Zoom to Fit  (Space)");
    expect(menuLabel("Undo", "Ctrl+Z", true)).toBe("Undo");
    expect(menuLabel("Draw Wire", "F3", false)).toBe("Draw Wire");
    expect(menuLabel("Delete", undefined, false)).toBe("Delete");
  });
});
