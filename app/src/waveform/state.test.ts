import { describe, expect, it } from "vitest";
import * as S from "./state";

const names = (s: S.ViewState) => s.panes.map((p) => p.traces.map((t) => t.name));

describe("pane operations", () => {
  it("adds panes above/below the active pane and activates them", () => {
    let s = S.addTraces(S.initialState(), ["V(a)"]);
    const first = s.activePane;
    s = S.addPane(s, "below");
    expect(s.panes.length).toBe(2);
    expect(s.panes[1].id).toBe(s.activePane);
    s = S.addTraces(s, ["V(b)"]);
    s = { ...s, activePane: first };
    s = S.addPane(s, "above");
    s = S.addTraces(s, ["V(c)"]);
    expect(names(s)).toEqual([["V(c)"], ["V(a)"], ["V(b)"]]);
  });

  it("moves panes and stops at the edges", () => {
    let s = S.addTraces(S.initialState(), ["V(a)"]);
    s = S.addTraces(S.addPane(s, "below"), ["V(b)"]);
    s = S.movePane(s, -1);
    expect(names(s)).toEqual([["V(b)"], ["V(a)"]]);
    expect(S.movePane(s, -1)).toBe(s);
  });

  it("deletes panes, dropping their cursors; the last pane is cleared", () => {
    let s = S.addTraces(S.initialState(), ["V(a)"]);
    s = S.addTraces(S.addPane(s, "below"), ["V(b)"]);
    const tb = s.panes[1].traces[0];
    s = { ...s, cursors: [{ paneId: s.panes[1].id, traceId: tb.id, run: 0, x: 1 }, null] };
    s = S.deletePane(s);
    expect(names(s)).toEqual([["V(a)"]]);
    expect(s.cursors).toEqual([null, null]);
    s = S.deletePane(s);
    expect(names(s)).toEqual([[]]);
    expect(s.panes.length).toBe(1);
  });

  it("skips duplicate traces, assigns distinct colors, tracks the active trace", () => {
    let s = S.addTraces(S.initialState(), ["V(a)", "V(b)", "v(a)"]);
    expect(names(s)).toEqual([["V(a)", "V(b)"]]);
    const [a, b] = s.panes[0].traces;
    expect(a.color).not.toBe(b.color);
    expect(s.activeTrace).toBe(b.id);
    s = S.removeTrace(s, b.id);
    expect(s.activeTrace).toBe(a.id);
    s = S.addTraces(s, ["V(c)"]);
    expect(s.panes[0].traces[1].color).toBe(b.color); // freed color is reused
  });

  it("addTraces with a pane index creates panes as needed", () => {
    const s = S.addTraces(S.initialState(), ["V(x)"], 2);
    expect(names(s)).toEqual([[], [], ["V(x)"]]);
  });

  it("sync x on/off keeps the visible range", () => {
    let s = S.addPane(S.initialState(), "below");
    s = S.setX(s, s.activePane, { min: 1, max: 2 });
    expect(s.x).toEqual({ min: 1, max: 2 });
    s = S.setSyncX(s, false);
    expect(s.panes.every((p) => p.x?.min === 1)).toBe(true);
    s = S.setX(s, s.panes[0].id, { min: 3, max: 4 });
    expect(S.paneX(s, s.panes[1])).toEqual({ min: 1, max: 2 });
    s = S.setSyncX({ ...s, activePane: s.panes[0].id }, true);
    expect(s.x).toEqual({ min: 3, max: 4 });
  });

  it("prunes traces that no longer exist", () => {
    let s = S.addTraces(S.initialState(), ["V(a)", "V(gone)"]);
    const gone = s.panes[0].traces[1];
    s = { ...s, cursors: [{ paneId: s.panes[0].id, traceId: gone.id, run: 0, x: 0 }, null] };
    s = S.pruneTraces(s, (n) => n !== "V(gone)");
    expect(names(s)).toEqual([["V(a)"]]);
    expect(s.cursors[0]).toBeNull();
    expect(s.activeTrace).toBe(s.panes[0].traces[0].id);
  });
});
