// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { parseKeymap, registeredPaneIds, serializeKeymap } from "../app/settingsDialogs";
import { LTSPICE_SETTINGS_TABS } from "./panes";

describe("settings panes", () => {
  it("registers platform's panes", () => {
    expect(registeredPaneIds()).toEqual(expect.arrayContaining(["general", "simulator", "paths", "operation", "keyboard"]));
  });

  it("maps every LTspice Settings tab to a pane or an exclusion", () => {
    const ids = registeredPaneIds();
    for (const t of LTSPICE_SETTINGS_TABS) {
      if (t.excluded) continue;
      expect(t.pane, t.tab).toBeTruthy();
      // Platform's own panes must exist now; others are registered by their owners.
      if (t.owner === "platform") expect(ids, t.tab).toContain(t.pane);
    }
  });

  it("round-trips keyboard shortcuts through Export/Import", () => {
    const text = serializeKeymap({ keymapPreset: "ltspiceClassic", keyOverrides: [{ context: "schematic", command: "sch.wire", keys: ["W"] }] });
    expect(parseKeymap(text)).toEqual({ keymapPreset: "ltspiceClassic", keyOverrides: [{ context: "schematic", command: "sch.wire", keys: ["W"] }] });
    expect(() => parseKeymap("{}")).toThrow();
  });
});
