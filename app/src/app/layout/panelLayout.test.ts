import { describe, expect, it } from "vitest";
import { settings } from "../../settings/settings";
import { DEFAULT_LAYOUT, panelLayout, parseLayout, type PanelLayout } from "./panelLayout";

describe("panel layout persistence", () => {
  it("defaults to every panel visible", () => {
    const l = parseLayout(null);
    expect(l).toEqual(DEFAULT_LAYOUT);
    expect([l.left.open, l.right.open, l.bottom.open]).toEqual([true, true, true]);
  });

  it("is kept in the settings", () => {
    const l: PanelLayout = { left: { open: false, size: 300 }, right: { open: true, size: 280 }, bottom: { open: true, size: 240, tab: "netlist" }, leftSplit: 0.5 };
    panelLayout.set(l);
    expect(settings.get().ext.layout).toEqual(l);
    expect(parseLayout(JSON.parse(JSON.stringify(settings.get().ext.layout)))).toEqual(l);
  });

  it("repairs corrupt or out-of-range values", () => {
    expect(parseLayout("{not json")).toEqual(DEFAULT_LAYOUT);
    const l = parseLayout(JSON.stringify({ left: { open: "yes", size: 5 }, right: { size: 99999 }, bottom: { tab: "../bad tab" }, leftSplit: 7 }));
    expect(l.left).toEqual({ open: true, size: 180 });
    expect(l.right.size).toBe(620);
    expect(l.bottom.tab).toBe(DEFAULT_LAYOUT.bottom.tab);
    expect(l.leftSplit).toBe(0.9);
  });

  it("drops the removed comparison tab", () => {
    expect(parseLayout(JSON.stringify({ bottom: { open: true, tab: "compare" } })).bottom.tab).toBe(DEFAULT_LAYOUT.bottom.tab);
  });

  it("keeps the panels it doesn't know about at their defaults", () => {
    const l = parseLayout(JSON.stringify({ bottom: { open: false, tab: "log" } }));
    expect(l.bottom).toEqual({ open: false, size: DEFAULT_LAYOUT.bottom.size, tab: "log" });
    expect(l.left).toEqual(DEFAULT_LAYOUT.left);
  });
});
