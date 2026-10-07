/**
 * The MDI-style workspace: open documents arranged in tab groups that can be
 * split and tiled horizontally or vertically.
 */
import { Emitter } from "../util/store";
import type { DocController } from "./types";

export interface TabGroup {
  id: string;
  tabs: string[];
  active: string | null;
  /** Relative size in the split. */
  weight: number;
}

export interface Layout {
  orientation: "row" | "column";
  groups: TabGroup[];
  activeGroup: string;
}

let gseq = 1;
const newGroup = (tabs: string[] = []): TabGroup => ({
  id: `g${gseq++}`,
  tabs,
  active: tabs[0] ?? null,
  weight: 1,
});

export class Workspace {
  readonly docs = new Map<string, DocController>();
  readonly changed = new Emitter();
  layout: Layout;
  private docUnsubs = new Map<string, () => void>();

  constructor() {
    const g = newGroup();
    this.layout = { orientation: "row", groups: [g], activeGroup: g.id };
  }

  private commit(layout: Layout) {
    this.layout = layout;
    this.changed.emit();
  }

  get activeGroup(): TabGroup {
    return this.layout.groups.find((g) => g.id === this.layout.activeGroup) ?? this.layout.groups[0];
  }

  activeDoc(): DocController | null {
    const id = this.activeGroup?.active;
    return id ? (this.docs.get(id) ?? null) : null;
  }

  allDocs(): DocController[] {
    return [...this.docs.values()];
  }

  findByPath(path: string): DocController | undefined {
    const norm = path.toLowerCase();
    return this.allDocs().find((d) => d.path?.toLowerCase() === norm);
  }

  groupOf(docId: string): TabGroup | undefined {
    return this.layout.groups.find((g) => g.tabs.includes(docId));
  }

  open(doc: DocController, opts: { groupId?: string; background?: boolean } = {}): void {
    this.docs.set(doc.id, doc);
    this.docUnsubs.set(doc.id, doc.changed.subscribe(() => this.changed.emit()));
    const target = this.layout.groups.find((g) => g.id === opts.groupId) ?? this.activeGroup;
    const groups = this.layout.groups.map((g) =>
      g.id === target.id ? { ...g, tabs: [...g.tabs, doc.id], active: opts.background && g.active ? g.active : doc.id } : g,
    );
    this.commit({ ...this.layout, groups, activeGroup: opts.background ? this.layout.activeGroup : target.id });
  }

  /**
   * Open `doc` in a new group next to the group holding `nextTo`
   * (e.g. a waveform above its schematic, as LTspice tiles them).
   */
  openSplit(doc: DocController, nextTo: string | null, orientation: "row" | "column", before = false): void {
    this.docs.set(doc.id, doc);
    this.docUnsubs.set(doc.id, doc.changed.subscribe(() => this.changed.emit()));
    const ref = (nextTo && this.groupOf(nextTo)) || this.activeGroup;
    const ng = newGroup([doc.id]);
    const groups: TabGroup[] = [];
    for (const g of this.layout.groups) {
      if (g.id === ref.id) {
        if (g.tabs.length === 0) groups.push(ng);
        else if (before) groups.push(ng, g);
        else groups.push(g, ng);
      } else groups.push(g);
    }
    this.commit({ orientation, groups, activeGroup: ng.id });
  }

  activate(docId: string): void {
    const g = this.groupOf(docId);
    if (!g) return;
    const groups = this.layout.groups.map((x) => (x.id === g.id ? { ...x, active: docId } : x));
    this.commit({ ...this.layout, groups, activeGroup: g.id });
    queueMicrotask(() => this.docs.get(docId)?.focus());
  }

  focusGroup(groupId: string): void {
    if (this.layout.activeGroup === groupId) return;
    this.commit({ ...this.layout, activeGroup: groupId });
  }

  /** Remove a doc (caller handles unsaved-changes prompts). */
  close(docId: string): void {
    const doc = this.docs.get(docId);
    if (!doc) return;
    doc.dispose();
    this.docUnsubs.get(docId)?.();
    this.docUnsubs.delete(docId);
    this.docs.delete(docId);
    let groups = this.layout.groups.map((g) => {
      if (!g.tabs.includes(docId)) return g;
      const i = g.tabs.indexOf(docId);
      const tabs = g.tabs.filter((t) => t !== docId);
      const active = g.active === docId ? (tabs[Math.min(i, tabs.length - 1)] ?? null) : g.active;
      return { ...g, tabs, active };
    });
    if (groups.length > 1) groups = groups.filter((g) => g.tabs.length > 0);
    const activeGroup = groups.some((g) => g.id === this.layout.activeGroup) ? this.layout.activeGroup : groups[0].id;
    this.commit({ ...this.layout, groups, activeGroup });
  }

  /** Move the active tab into a new group beside the current one. */
  splitActive(orientation: "row" | "column"): void {
    const g = this.activeGroup;
    const doc = g.active;
    if (!doc || g.tabs.length < 2) {
      this.commit({ ...this.layout, orientation });
      return;
    }
    const ng = newGroup([doc]);
    const groups: TabGroup[] = [];
    for (const x of this.layout.groups) {
      if (x.id === g.id) {
        const tabs = x.tabs.filter((t) => t !== doc);
        groups.push({ ...x, tabs, active: tabs[tabs.length - 1] ?? null }, ng);
      } else groups.push(x);
    }
    this.commit({ orientation, groups, activeGroup: ng.id });
  }

  /** One group per document (LTspice "Tile Horizontally/Vertically"). */
  tile(orientation: "row" | "column"): void {
    const all = this.layout.groups.flatMap((g) => g.tabs);
    if (all.length === 0) return;
    const active = this.activeDoc()?.id;
    const groups = all.map((t) => newGroup([t]));
    const ag = groups.find((g) => g.active === active) ?? groups[0];
    this.commit({ orientation, groups, activeGroup: ag.id });
  }

  /** Merge every group back into a single tab strip. */
  mergeAll(): void {
    const all = this.layout.groups.flatMap((g) => g.tabs);
    const active = this.activeDoc()?.id ?? all[0] ?? null;
    const g = { ...newGroup(all), active };
    this.commit({ orientation: this.layout.orientation, groups: [g], activeGroup: g.id });
  }

  moveTab(docId: string, toGroup: string, index?: number): void {
    const from = this.groupOf(docId);
    if (!from) return;
    let groups = this.layout.groups.map((g) => {
      let tabs = g.tabs.filter((t) => t !== docId);
      if (g.id === toGroup) {
        const i = index === undefined ? tabs.length : Math.max(0, Math.min(index, tabs.length));
        tabs = [...tabs.slice(0, i), docId, ...tabs.slice(i)];
        return { ...g, tabs, active: docId };
      }
      const active = g.active === docId ? (tabs[0] ?? null) : g.active;
      return { ...g, tabs, active };
    });
    if (groups.length > 1) groups = groups.filter((g) => g.tabs.length > 0);
    this.commit({ ...this.layout, groups, activeGroup: toGroup });
  }

  setWeights(weights: number[]): void {
    const groups = this.layout.groups.map((g, i) => ({ ...g, weight: weights[i] ?? g.weight }));
    this.commit({ ...this.layout, groups });
  }

  nextTab(): void {
    this.cycleTab(1);
  }

  prevTab(): void {
    this.cycleTab(-1);
  }

  /** Move through every open tab (across groups, in layout order). */
  private cycleTab(d: number): void {
    const all = this.layout.groups.flatMap((g) => g.tabs);
    const cur = this.activeDoc()?.id;
    if (!cur || all.length < 2) return;
    const i = all.indexOf(cur);
    this.activate(all[(i + d + all.length) % all.length]);
  }

  /** Other tabs in the same group as `docId`. */
  othersInGroup(docId: string): string[] {
    return this.groupOf(docId)?.tabs.filter((t) => t !== docId) ?? [];
  }

  /** Tabs to the right of `docId` in its group. */
  tabsRightOf(docId: string): string[] {
    const tabs = this.groupOf(docId)?.tabs ?? [];
    return tabs.slice(tabs.indexOf(docId) + 1);
  }
}

export const workspace = new Workspace();
