import { describe, expect, it } from "vitest";
import { DocController } from "./types";
import { Workspace } from "./workspace";

class FakeDoc extends DocController {
  readonly kind = "netlist" as const;
  readonly context = "netlist" as const;
  constructor(private name: string) {
    super(`/tmp/${name}`);
  }
  title() {
    return this.name;
  }
}

describe("workspace layout", () => {
  it("opens tabs in the active group and activates them", () => {
    const ws = new Workspace();
    const a = new FakeDoc("a");
    const b = new FakeDoc("b");
    ws.open(a);
    ws.open(b);
    expect(ws.layout.groups).toHaveLength(1);
    expect(ws.activeDoc()).toBe(b);
    ws.activate(a.id);
    expect(ws.activeDoc()).toBe(a);
  });

  it("splits, tiles and merges", () => {
    const ws = new Workspace();
    const docs = ["a", "b", "c"].map((n) => new FakeDoc(n));
    docs.forEach((d) => ws.open(d));
    ws.splitActive("row");
    expect(ws.layout.groups).toHaveLength(2);
    expect(ws.activeDoc()).toBe(docs[2]);
    ws.tile("column");
    expect(ws.layout.groups).toHaveLength(3);
    expect(ws.layout.orientation).toBe("column");
    ws.mergeAll();
    expect(ws.layout.groups).toHaveLength(1);
    expect(ws.layout.groups[0].tabs).toHaveLength(3);
  });

  it("removes empty groups on close and keeps a sensible active tab", () => {
    const ws = new Workspace();
    const a = new FakeDoc("a");
    const b = new FakeDoc("b");
    ws.open(a);
    ws.openSplit(b, a.id, "column", true);
    expect(ws.layout.groups[0].tabs).toEqual([b.id]);
    ws.close(b.id);
    expect(ws.layout.groups).toHaveLength(1);
    expect(ws.activeDoc()).toBe(a);
    expect(ws.findByPath("/tmp/A")).toBe(a);
  });
});

class KindDoc extends DocController {
  ended = 0;
  constructor(
    readonly kind: "schematic" | "waveform",
    private name: string,
  ) {
    super(`/tmp/${name}`);
  }
  get context() {
    return this.kind;
  }
  title() {
    return this.name;
  }
  endMode() {
    this.ended++;
  }
}

describe("command targeting", () => {
  it("targets the focused doc when it matches, else the visible doc of that kind", () => {
    const ws = new Workspace();
    const sch = new KindDoc("schematic", "a.asc");
    const wave = new KindDoc("waveform", "a.raw");
    ws.open(sch);
    ws.openSplit(wave, sch.id, "column");
    // The plot was clicked last: waveform commands hit it, schematic commands still hit the schematic.
    expect(ws.activeDoc()).toBe(wave);
    expect(ws.targetDoc("waveform")).toBe(wave);
    expect(ws.targetDoc("schematic")).toBe(sch);
    expect(ws.targetDoc("global")).toBe(wave);
    expect(ws.visibleContexts().sort()).toEqual(["schematic", "waveform"]);
    // Nothing visible of a kind: disabled.
    expect(ws.targetDoc("netlist")).toBeNull();
  });

  it("prefers the most recently focused of several visible docs, and ignores hidden tabs", () => {
    const ws = new Workspace();
    const s1 = new KindDoc("schematic", "1.asc");
    const s2 = new KindDoc("schematic", "2.asc");
    const w = new KindDoc("waveform", "w.raw");
    ws.open(s1);
    ws.openSplit(s2, s1.id, "row");
    ws.openSplit(w, s2.id, "row");
    ws.activate(s1.id);
    ws.activate(w.id);
    expect(ws.targetDoc("schematic")).toBe(s1);
    // s1 hidden behind another tab in its group: s2 is the visible one.
    const s3 = new KindDoc("waveform", "x.raw");
    ws.open(s3, { groupId: ws.groupOf(s1.id)!.id });
    ws.activate(w.id);
    expect(ws.targetDoc("schematic")).toBe(s2);
  });

  it("ends the old doc's tool when focus moves to another doc", () => {
    const ws = new Workspace();
    const sch = new KindDoc("schematic", "a.asc");
    const wave = new KindDoc("waveform", "a.raw");
    ws.open(sch);
    ws.openSplit(wave, sch.id, "column");
    sch.ended = 0;
    ws.focusGroup(ws.groupOf(sch.id)!.id);
    expect(wave.ended).toBe(1);
    ws.focusGroup(ws.groupOf(sch.id)!.id);
    expect(sch.ended).toBe(0);
  });

  it("tracks the hovered pane", () => {
    const ws = new Workspace();
    const sch = new KindDoc("schematic", "a.asc");
    ws.open(sch);
    ws.setHovered(sch.id);
    expect(ws.hoveredDoc()).toBe(sch);
    ws.close(sch.id);
    expect(ws.hoveredDoc()).toBeNull();
  });
});
