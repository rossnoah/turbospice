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
