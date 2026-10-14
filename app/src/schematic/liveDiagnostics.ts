/**
 * Runs the schematic checks (diagnostics.ts) for one SchematicController:
 * debounced after edits, again when the engine's net map or the component
 * databases arrive, and off entirely when `settings.liveDiagnostics` is off.
 * Also holds the canvas-side state: the hovered marker and a brief highlight
 * after jumping to a problem.
 */
import { dirname } from "../bridge";
import { schematicNets, type CmpKind, type NetMap, type RunDiagnostic } from "../bridge/engine";
import { componentParts } from "../bridge/library";
import type { Point, Schematic } from "../model/schematic";
import { libArgs, settings } from "../settings/settings";
import { Emitter, Store } from "../util/store";
import { panelLayout, showBottomTab, toggleDock } from "../app/layout/panelLayout";
import type { SchematicController } from "./controller";
import { analyzeSchematic, runProblems, type ModelDb, type ModelLetter, type Problem } from "./diagnostics";
import { badgePos, badgeVisible } from "./diagnosticsOverlay";
import { renderSettings } from "./renderSettings";
import type { Scene } from "./scene";
import { emptyRect, rectAdd, rectInflate, rectIsEmpty, rectUnion, type Rect } from "./geometry";

const RUN_DELAY = 150;
const NET_DELAY = 400;
const HIGHLIGHT_MS = 1600;
/** Hover radius around a marker, CSS px. */
const HOVER_PX = 9;

/** Whether the Problems tab of the bottom panel is showing (shared by all schematics). */
const problemsShowing = () => {
  const b = panelLayout.get().bottom;
  return b.open && b.tab === "problems";
};
export const problemsPanelOpen = new Store<boolean>(problemsShowing());
panelLayout.subscribe(() => problemsPanelOpen.set(problemsShowing()));

export function toggleProblemsPanel(open = !problemsPanelOpen.get()): void {
  if (open) showBottomTab("problems");
  else if (problemsShowing()) toggleDock("bottom", false);
}

/** Errors first, then warnings, then notes (stable within a severity). */
function bySeverity(list: Problem[]): Problem[] {
  const rank = { error: 0, warning: 1, info: 2 } as const;
  return list.sort((a, b) => rank[a.severity] - rank[b.severity]);
}

const DB_KINDS: [ModelLetter, CmpKind][] = [
  ["D", "dio"],
  ["Q", "bjt"],
  ["M", "mos"],
  ["J", "jft"],
];

let dbCache: { root: string; db: Promise<ModelDb> } | null = null;

/**
 * Model names a simulation finds by name: the LTspice component databases
 * under `root` when one is configured, else our starter models in
 * `library/cmp/` (the same choice as the netlister's `.lib` lines). Cached per root.
 */
export function loadModelDb(root: string): Promise<ModelDb> {
  if (dbCache?.root === root) return dbCache.db;
  const db = (async () => {
    const out: ModelDb = {};
    await Promise.all(
      DB_KINDS.map(async ([letter, kind]) => {
        let names: string[] = [];
        try {
          names = (await componentParts(kind, root)).parts.map((p) => p.name.toLowerCase());
        } catch {
          /* no database of this kind: only .model and defaults count */
        }
        out[letter] = new Set(names);
      }),
    );
    return out;
  })();
  dbCache = { root, db };
  return db;
}

/** What an extra rule sees: the document, its committed model and scene, and the engine net map (if loaded). */
export interface DiagnosticRuleInput {
  doc: SchematicController;
  sch: Schematic;
  scene: Scene;
  nets: NetMap | null;
}

export type DiagnosticRule = (input: DiagnosticRuleInput) => Problem[];

const extraRules: { rule: DiagnosticRule; symbolDocs: boolean }[] = [];
/** Fires when rules are added or a rule's asynchronous inputs arrive (every document re-checks). */
export const diagnosticRulesChanged = new Emitter();

/**
 * Add checks from another module (hierarchy, symbol editor). `symbolDocs`:
 * run for symbol documents (otherwise only for schematics).
 */
export function registerDiagnosticRule(rule: DiagnosticRule, opts: { symbolDocs?: boolean } = {}): () => void {
  const entry = { rule, symbolDocs: !!opts.symbolDocs };
  extraRules.push(entry);
  diagnosticRulesChanged.emit();
  return () => {
    const i = extraRules.indexOf(entry);
    if (i >= 0) extraRules.splice(i, 1);
    diagnosticRulesChanged.emit();
  };
}

function runExtraRules(input: DiagnosticRuleInput, symbolDoc: boolean): Problem[] {
  const out: Problem[] = [];
  for (const r of extraRules) {
    if (r.symbolDocs !== symbolDoc) continue;
    try {
      out.push(...r.rule(input));
    } catch (e) {
      console.debug("diagnostic rule failed", e);
    }
  }
  return out;
}

export class LiveDiagnostics {
  /** Fires when the problem list changes. */
  readonly changed = new Emitter();
  private list: Problem[] = [];
  private runTimer: ReturnType<typeof setTimeout> | null = null;
  private netTimer: ReturnType<typeof setTimeout> | null = null;
  private lastInput: { sch: Schematic; ver: number; on: boolean; nets: NetMap | null; models: ModelDb | null; dangling: boolean } | null = null;
  private nets: { sch: Schematic; map: NetMap } | null = null;
  private netsPending: Schematic | null = null;
  private models: ModelDb | null = null;
  private modelRoot: string | null = null;
  private unsubs: (() => void)[] = [];
  private hovered: Problem[] = [];
  private highlight: { ids: Set<string>; at: Point | null; until: number } | null = null;
  private highlightTimer: ReturnType<typeof setInterval> | null = null;

  constructor(private readonly doc: SchematicController) {
    this.unsubs.push(
      doc.changed.subscribe(() => this.schedule()),
      doc.symbols.changed.subscribe(() => this.schedule()),
      settings.subscribe(() => {
        if (settings.get().ltspiceLib !== this.modelRoot) this.models = null;
        this.schedule();
      }),
      renderSettings.subscribe(() => this.schedule()),
      diagnosticRulesChanged.subscribe(() => {
        this.lastInput = null;
        this.schedule();
      }),
    );
    this.schedule();
  }

  /** Current problems (most severe first). */
  problems(): readonly Problem[] {
    return this.list;
  }

  enabled(): boolean {
    return settings.get().liveDiagnostics;
  }

  dispose(): void {
    for (const u of this.unsubs) u();
    this.unsubs = [];
    if (this.runTimer) clearTimeout(this.runTimer);
    if (this.netTimer) clearTimeout(this.netTimer);
    if (this.highlightTimer) clearInterval(this.highlightTimer);
  }

  private schedule(): void {
    const sch = this.doc.schematic;
    const l = this.lastInput;
    if (l && l.sch === sch && l.ver === this.doc.symbols.changed.version && l.on === this.enabled() && l.nets === this.netsFor(sch) && l.models === this.models && l.dangling === renderSettings.get().danglingWires) {
      return;
    }
    if (this.runTimer) return;
    this.runTimer = setTimeout(() => {
      this.runTimer = null;
      this.run();
    }, RUN_DELAY);
  }

  /** Re-run now (tests and the screenshot script). */
  runNow(): void {
    if (this.runTimer) clearTimeout(this.runTimer);
    this.runTimer = null;
    this.run();
  }

  private netsFor(_sch: Schematic): NetMap | null {
    // A slightly stale map is fine: analysis ignores ids that no longer exist,
    // and keeping it avoids label problems blinking on every edit.
    return this.nets?.map ?? null;
  }

  private run(): void {
    const sch = this.doc.schematic;
    const ver = this.doc.symbols.changed.version;
    const on = this.enabled();
    const nets = this.netsFor(sch);
    const dangling = renderSettings.get().danglingWires;
    this.lastInput = { sch, ver, on, nets, models: this.models, dangling };
    if (!on) {
      this.setList([]);
      return;
    }
    // Symbol documents (the symbol editor) aren't circuits: only the symbol checks run.
    if ((sch as { symbol?: unknown }).symbol) {
      this.setList(runExtraRules({ doc: this.doc, sch, scene: this.doc.scene(), nets: null }, true));
      return;
    }
    const scene = this.doc.scene();
    // Wait for symbols: pins of loading symbols would look unconnected.
    if (scene.symbols.some((g) => g.def === undefined)) return;
    this.ensureModels();
    this.ensureNets(sch);
    // Dangling wire ends are opt-in (View > Dangling Wires).
    const found = analyzeSchematic({ sch, scene, nets, models: this.models }).filter((p) => dangling || p.kind !== "dangling-wire").map((p) =>
      p.kind === "no-analysis" ? { ...p, fix: { label: "Add .op", run: () => this.doc.addDirective(".op") } } : p,
    );
    this.setList(bySeverity([...found, ...runExtraRules({ doc: this.doc, sch, scene, nets }, false)]));
  }

  private ensureModels(): void {
    const root = settings.get().ltspiceLib;
    if (this.models && this.modelRoot === root) return;
    if (this.modelRoot === root && !this.models) return; // loading
    this.modelRoot = root;
    this.models = null;
    void loadModelDb(root).then((db) => {
      if (this.modelRoot !== root) return;
      this.models = db;
      this.schedule();
    });
  }

  private ensureNets(sch: Schematic): void {
    if (this.nets?.sch === sch || this.netsPending === sch) return;
    if (this.netTimer) clearTimeout(this.netTimer);
    this.netTimer = setTimeout(() => {
      this.netTimer = null;
      const target = this.doc.schematic;
      if (this.nets?.sch === target) return;
      this.netsPending = target;
      schematicNets(target, this.doc.path ? dirname(this.doc.path) : null, libArgs())
        .then((map) => {
          if (this.doc.schematic !== target) return;
          this.nets = { sch: target, map };
          this.schedule();
        })
        .catch((e: unknown) => console.debug("diagnostics: net map unavailable", e))
        .finally(() => {
          if (this.netsPending === target) this.netsPending = null;
        });
    }, NET_DELAY);
  }

  private live: Problem[] = [];
  private fromRun: Problem[] = [];

  /** Structured diagnostics of the last simulation run (kept until the next run). */
  setRunDiagnostics(diags: readonly RunDiagnostic[]): void {
    let scene: ReturnType<SchematicController["scene"]> | null;
    try {
      scene = this.doc.scene();
    } catch {
      scene = null;
    }
    this.fromRun = runProblems(diags, this.doc.schematic, scene, this.nets?.map ?? null);
    this.setList(this.live, true);
  }

  /** Problems from the last run (linked to the schematic where possible). */
  runProblems(): readonly Problem[] {
    return this.fromRun;
  }

  private setList(analysis: Problem[], force = false): void {
    this.live = analysis;
    const rank = { error: 0, warning: 1, info: 2 } as const;
    const next = [...analysis, ...this.fromRun].sort((a, b) => rank[a.severity] - rank[b.severity]);
    if (!force) this.setListInner(next);
    else {
      this.list = [];
      this.setListInner(next);
    }
  }

  private setListInner(next: Problem[]): void {
    const same = next.length === this.list.length && next.every((p, i) => p.key === this.list[i].key && p.message === this.list[i].message);
    if (same) return;
    this.list = next;
    this.hovered = this.hovered.filter((h) => next.some((p) => p.key === h.key));
    this.changed.emit();
    this.doc.repaint();
  }

  // ------------------------------------------------------------ canvas interaction

  /** Problems whose marker is under a screen point (CSS px in the canvas). */
  markersAt(screen: Point): Problem[] {
    if (!this.enabled()) return [];
    const v = this.doc.view;
    const scene = this.doc.scene();
    // Same placement and visibility as the overlay draws (diagnosticsOverlay.ts).
    return this.list.filter((p) => {
      if (!p.at || !badgeVisible(p, v.scale)) return false;
      const m = badgePos(p, v, scene);
      return Math.abs(m.x - screen.x) <= HOVER_PX && Math.abs(m.y - screen.y) <= HOVER_PX;
    });
  }

  /** Track the pointer; returns whether the hover changed. */
  hoverAt(screen: Point | null): boolean {
    const next = screen ? this.markersAt(screen) : [];
    if (next.length === this.hovered.length && next.every((p, i) => p.key === this.hovered[i].key)) return false;
    this.hovered = next;
    this.doc.statusChanged();
    this.doc.repaint();
    return true;
  }

  hoveredProblems(): readonly Problem[] {
    return this.hovered;
  }

  /** Status bar text for the hovered marker, if any. */
  hoverText(): string | null {
    if (!this.hovered.length) return null;
    const more = this.hovered.length > 1 ? `  (+${this.hovered.length - 1} more)` : "";
    return `${this.hovered[0].message}${more}`;
  }

  /** Items to flash after a jump, while the highlight lasts. */
  activeHighlight(): { ids: Set<string>; at: Point | null; t: number } | null {
    const h = this.highlight;
    if (!h) return null;
    const left = h.until - performance.now();
    if (left <= 0) return null;
    return { ids: h.ids, at: h.at, t: 1 - left / HIGHLIGHT_MS };
  }

  /** Pan/zoom to a problem and flash its items. */
  reveal(p: Problem): void {
    const r = this.boundsOf(p);
    if (r) {
      const c = { x: (r.x0 + r.x1) / 2, y: (r.y0 + r.y1) / 2 };
      const half = 140;
      const box: Rect = { x0: Math.min(r.x0, c.x - half), y0: Math.min(r.y0, c.y - half), x1: Math.max(r.x1, c.x + half), y1: Math.max(r.y1, c.y + half) };
      this.doc.zoomToRect(box, true, 0.1);
    }
    this.highlight = { ids: new Set(p.ids), at: p.at, until: performance.now() + HIGHLIGHT_MS };
    if (this.highlightTimer) clearInterval(this.highlightTimer);
    this.highlightTimer = setInterval(() => {
      this.doc.repaint();
      if (!this.activeHighlight()) {
        if (this.highlightTimer) clearInterval(this.highlightTimer);
        this.highlightTimer = null;
        this.highlight = null;
        this.doc.repaint();
      }
    }, 40);
    this.doc.focus();
  }

  /** World bounds of a problem's items (and its marker). */
  boundsOf(p: Problem): Rect | null {
    const scene = this.doc.scene();
    const r = emptyRect();
    for (const id of p.ids) {
      const g = scene.symbolById.get(id);
      if (g) rectUnion(r, g.body);
      const w = scene.sch.wires.find((x) => x.id === id);
      if (w) rectAdd(rectAdd(r, w.x1, w.y1), w.x2, w.y2);
      const f = scene.flags.find((x) => x.flag.id === id);
      if (f) rectUnion(r, f.box);
      const t = scene.texts.find((x) => x.item.id === id);
      if (t) rectUnion(r, t.placed.box);
    }
    if (p.at) rectAdd(r, p.at.x, p.at.y);
    return rectIsEmpty(r) ? null : rectInflate(r, 8);
  }
}

/** Kinds whose marker sits just left of a text block. */
const LEFT_OF_TEXT = new Set<Problem["kind"]>(["unknown-command", "unknown-option", "multiple-analyses"]);

/** Screen position (CSS px) of a problem's marker. */
export function markerScreenPos(p: Problem, view: { scale: number; ox: number; oy: number }): Point {
  const at = p.at!;
  const x = view.ox + at.x * view.scale;
  const y = view.oy + at.y * view.scale;
  if (p.kind === "unconnected-pin") return { x, y };
  if (LEFT_OF_TEXT.has(p.kind)) return { x: x - 11, y };
  // Symbol-level and net markers sit up and to the right of their anchor.
  return { x: x + 7, y: y - 7 };
}
