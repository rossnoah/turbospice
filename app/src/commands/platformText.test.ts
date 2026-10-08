// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import { DEFAULT_SETTINGS, settings, updateSettings } from "../settings/settings";
import { formatKey } from "./keymap";
import { platformText } from "./platformText";

beforeEach(() => settings.set(structuredClone(DEFAULT_SETTINGS)));

describe("platform-correct key names in UI text (G-08)", () => {
  it("writes gestures with ⌘ and ⌥ on macOS", () => {
    expect(platformText("Zoom, then Ctrl+click the label again to update.", "mac")).toBe("Zoom, then ⌘+click the label again to update.");
    expect(platformText("Every attribute (Ctrl+right-click)", "mac")).toBe("Every attribute (⌘+right-click)");
    expect(platformText("Ctrl+Click", "mac")).toBe("⌘+Click");
    expect(platformText("Alt+click a part plots its power.", "mac")).toBe("⌥+click a part plots its power.");
    expect(platformText("Right-drag or Ctrl+drag: pan", "mac")).toBe("Right-drag or ⌘+drag: pan");
  });

  it("writes chords in Apple's symbol order on macOS", () => {
    expect(platformText("Undo and Redo: Ctrl+Z and Ctrl+Shift+Z.", "mac")).toBe("Undo and Redo: ⌘Z and ⇧⌘Z.");
    expect(platformText("Run (Alt+R)", "mac")).toBe("Run (⌥R)");
    expect(platformText("Ctrl+Shift: horizontal only, Ctrl+Alt: vertical only", "mac")).toBe("⇧⌘: horizontal only, ⌥⌘: vertical only");
    expect(platformText("(Ctrl+Alt+Shift+U)", "mac")).toBe("(⌥⇧⌘U)");
  });

  it("writes lone modifiers as symbols on macOS", () => {
    expect(platformText("Hold Ctrl to toggle while drawing.", "mac")).toBe("Hold ⌘ to toggle while drawing.");
    expect(platformText("click a pin · Ctrl for a diagonal", "mac")).toBe("click a pin · ⌘ for a diagonal");
    expect(platformText("Shift stays a word", "mac")).toBe("Shift stays a word");
  });

  it("leaves PC text alone on Windows and Linux", () => {
    for (const p of ["windows", "linux"] as const) {
      expect(platformText("Ctrl+click · Alt+R · hold Ctrl", p)).toBe("Ctrl+click · Alt+R · hold Ctrl");
      expect(platformText("Control+Tab", p)).toBe("Ctrl+Tab");
    }
    expect(formatKey("Control+Tab", "windows")).toBe("Ctrl+Tab");
    expect(formatKey("Control+Shift+Tab", "linux")).toBe("Ctrl+Shift+Tab");
  });

  it("fills [[command]] with the key of the active profile", () => {
    expect(platformText("Duplicate ([[sch.duplicate]])", "mac", "schematic")).toBe("Duplicate (⌘D)");
    expect(platformText("Copy ([[sch.copy]])", "windows", "schematic")).toBe("Copy (Ctrl+C)");
    updateSettings({ keymapPreset: "ltspice26" });
    expect(platformText("Duplicate ([[sch.duplicate]])", "mac", "schematic")).toBe("Duplicate (⌘C)");
  });
});
