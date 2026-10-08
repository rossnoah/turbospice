/**
 * The MDI-style workspace: open documents arranged in tab groups that can be
 * split and tiled horizontally or vertically.
 */
import type { Context } from "../commands/registry";
import { Emitter, Store } from "../util/store";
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
  /** Doc ids, most recently focused first (command targeting). */
  private mru: string[] = [];
  /** The document pane under the mouse pointer (keyboard shortcuts go there). */
  readonly hovered = new Store<string | null>(null);

  constructor() {
    const g = newGroup();
    this.layout = { orientation: "row", groups: [g], activeGroup: g.id };
  }

  private commit(layout: Layout) {
    const before = this.activeDoc();
    this.layout = layout;
    const after = this.activeDoc();
    if (after) this.mru = [after.id, ...this.mru.filter((id) => id !== after.id)];
    // Switching documents, tabs or tiles ends the tool the old one was in.
    if (before && before !== after && this.docs.has(before.id)) before.endMode();
    this.changed.emit();
  }

  /** The doc shown in each group (tiles and the active tab of each), in layout order. */
  visibleDocs(): DocController[] {
    const out: DocController[] = [];
    for (const g of this.layout.groups) {
      const d = g.active ? this.docs.get(g.active) : undefined;
      if (d) out.push(d);
    }
    return out;
  }

  /** Editor kinds with a visible document. */
  visibleContexts(): Context[] {
    return [...new Set(this.visibleDocs().map((d) => d.context))];
  }

  /**
   * The document a command of `context` acts on: the focused doc when it is
   * that kind, else the most recently focused visible doc of that kind
   * (else any visible one); null when none is visible. Global commands act
   * on the focused doc.
   */
  targetDoc(context: Context): DocController | null {
    const active = this.activeDoc();
    if (context === "global" || active?.context === context) return active;
    const visible = this.visibleDocs().filter((d) => d.context === context);
    if (!visible.length) return null;
    const rank = (d: DocController) => {
      const i = this.mru.indexOf(d.id);
      return i < 0 ? Number.MAX_SAFE_INTEGER : i;
    };
    return visible.reduce((a, b) => (rank(b) < rank(a) ? b : a));
  }

  /** The visible doc under the mouse pointer, if any. */
  hoveredDoc(): DocController | null {
    const id = this.hovered.get();
    if (!id) return null;
    return this.visibleDocs().find((d) => d.id === id) ?? null;
  }

  /** Track the pane under the pointer (WorkspaceView). */
  setHovered(docId: string | null): void {
    this.hovered.set(docId);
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
    this.mru = this.mru.filter((id) => id !== docId);
    if (this.hovered.get() === docId) this.hovered.set(null);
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
