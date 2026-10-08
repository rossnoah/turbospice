import { describe, expect, it } from "vitest";
import { fieldOwnsKey } from "./keyboard";

describe("fieldOwnsKey (G-02)", () => {
  it("leaves typing and the standard editing chords to a focused text field", () => {
    for (const k of ["A", "Shift+A", "Escape", "Backspace", "Ctrl+A", "Ctrl+C", "Ctrl+V", "Ctrl+X", "Ctrl+Z", "Ctrl+Shift+Z", "Ctrl+Y"]) expect(fieldOwnsKey(k), k).toBe(true);
  });
  it("lets F-keys and other chords reach the app's commands", () => {
    for (const k of ["F1", "Ctrl+F5", "Ctrl+S", "Ctrl+K", "Alt+R", "Ctrl+Shift+A"]) expect(fieldOwnsKey(k), k).toBe(false);
  });
});
