import { describe, expect, it } from "vitest";
import { DEFAULT_LAYOUT, LAYOUT_KEY, loadLayout, parseLayout, saveLayout, type PanelLayout } from "./panelLayout";

function memStorage() {
  const m = new Map<string, string>();
  return { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => void m.set(k, v), m };
}

describe("panel layout persistence", () => {
  it("defaults to every panel visible", () => {
    const l = parseLayout(null);
    expect(l).toEqual(DEFAULT_LAYOUT);
    expect([l.left.open, l.right.open, l.bottom.open]).toEqual([true, true, true]);
  });

  it("round-trips through storage", () => {
    const s = memStorage();
    const l: PanelLayout = { left: { open: false, size: 300 }, right: { open: true, size: 280 }, bottom: { open: true, size: 240, tab: "netlist" }, leftSplit: 0.5 };
    saveLayout(l, s);
    expect(s.m.has(LAYOUT_KEY)).toBe(true);
    expect(loadLayout(s)).toEqual(l);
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
