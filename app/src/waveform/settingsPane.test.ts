import { describe, expect, it } from "vitest";
import { getSettingsPane, searchPanes } from "../settings/panes";
import "./WaveSettings";

describe("Settings › Waveforms", () => {
  it("is a page of the app's Settings dialog", () => {
    expect(getSettingsPane("waveforms")?.title).toBe("Waveforms");
  });
  it("is found by searching for the plot style and auto-plot options", () => {
    for (const q of ["plot style", "publication", "labelled", "trace width"]) expect(searchPanes(q).map((r) => r.pane.id)).toContain("waveforms");
  });
});
