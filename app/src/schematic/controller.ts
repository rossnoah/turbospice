/**
 * SchematicController: one open `.asc` document. Owns the model + undo
 * history, the symbol cache, the editor state machine and the view
 * transform; SchematicView renders it and forwards pointer input.
 */
import { basename, bridge, dirname } from "../bridge";
import type { FileFilter } from "../bridge/types";
import type { Context } from "../commands/registry";
import { emptySchematic, getAttr, type DataFlag, type Point, type Schematic, type SymbolDef, type SymbolInstance, type TextItem } from "../model/schematic";
import { dataflagText, opHoverText, type OpValues } from "./opData";
import { probeTargetAt } from "./probe";
import { addRecentPart, libArgs, settings } from "../settings/settings";
import { themeChanged } from "../styles/theme";
import { notify } from "../ui/toast";
import { Emitter } from "../util/store";
import { openSchematic, saveSchematic, schematicNets, type NetMap, type RunDiagnostic } from "../bridge/engine";
import { DocController, type DocKind } from "../workspace/types";
import { Editor, type EditorHost } from "./editor";
import { FIT_AUTO_CAP, FIT_OVERLAY_BOTTOM, fitScale, rectIsEmpty, toWorld, type Rect } from "./geometry";
import { sceneStyleVersion } from "./renderSettings";
import { History } from "./history";
import { viewPrefs } from "./prefs";
import type { ViewTransform } from "./render";
import { buildScene, type Scene } from "./scene";
import { SymbolLibrary } from "./symbols";
import type { Problem } from "./diagnostics";
import { LiveDiagnostics, toggleProblemsPanel } from "./liveDiagnostics";
import * as dialogs from "./dialogs";
import { partBrowser } from "./PartBrowser";
import { configureAnalysisDialog, stepDialog } from "./AnalysisDialog";

const MIN_SCALE = 0.05;
const MAX_SCALE = 40;
const ANALYSIS_RE = /^\s*\.(tran|ac|dc|op|noise|tf|four|fra|net)\b/i;

let draftSeq = 0;

/** A sheet opened as an instance of a hierarchical block. */
export interface InstanceContext {
  parent: SchematicController;
  /** Hierarchical instance path as it appears in result names (`x1`, `x1:x2`). */
  prefix: string;
  /** The block instance in the parent (its pins carry the port nets). */
  instId?: string;
}

/**
 * Opening other documents from a schematic (set by the app shell, so this
 * module doesn't depend on the workspace).
 */
export const docOpener: {
  openPath: (path: string) => Promise<unknown>;
  openSheet: (path: string, ctx: InstanceContext) => Promise<unknown>;
} = {
  openPath: async () => undefined,
  openSheet: async () => undefined,
};

/**
 * Result names inside a block instance: nets `x1:n`, devices `x1:R1`
 * (ground and globals unchanged). Port nets take the parent's net name
 * (`ports`: child port name → parent result net), as the simulator does.
 */
export function prefixNetMap(m: NetMap, prefix: string, ports: Map<string, string> = new Map()): NetMap {
  const net = (n: string) => (!n || n === "0" || n.startsWith("$G_") ? n : (ports.get(n) ?? `${prefix}:${n}`));
  const out: NetMap = { itemNet: new Map(), pinNets: new Map(), pinNames: m.pinNames, elements: new Map(), netItems: new Map() };
  for (const [k, v] of m.itemNet) out.itemNet.set(k, net(v));
  for (const [k, v] of m.pinNets) out.pinNets.set(k, v.map(net));
  for (const [k, v] of m.elements) out.elements.set(k, `${prefix}:${v.replace(/^X§/i, "")}`);
  for (const [k, v] of m.netItems) out.netItems.set(net(k), v);
  return out;
}

/** Where schematic probes go: the waveform view showing this schematic's results. */
export interface ProbeSink {
  /** Whether results are still shown (the waveform document is open). */
  active(): boolean;
  /** Plot expressions; returns error messages for the ones that failed. */
  add(exprs: string[]): string[];
}

export class SchematicController extends DocController implements EditorHost {
  readonly kind: DocKind = "schematic";
  readonly context: Context = "schematic";
  /** Fires when the canvas needs a redraw (cheap; not a shell update). */
  readonly repaintRequested = new Emitter();
  readonly symbols: SymbolLibrary;
  readonly editor: Editor;
  /** Live schematic checks (Problems panel, canvas markers). */
  readonly diagnostics: LiveDiagnostics;
  protected history: History<Schematic>;
  private readonly draftName: string;
  private sceneCache: { sch: Schematic; ver: number; scene: Scene } | null = null;
  private previewScene: { sch: Schematic; ver: number; scene: Scene } | null = null;
  private unsubs: (() => void)[] = [];
  private probeSink: ProbeSink | null = null;
  private netCache: { sch: Schematic; ver: number; nets: NetMap | null } | null = null;

  view: ViewTransform = { scale: 1.5, ox: 200, oy: 150 };
  private viewport = { w: 0, h: 0 };
  private viewHistory: ViewTransform[] = [];
  private lastWheelPush = 0;
  /** Re-fit when symbols finish loading until the user moves the view. */
  private autoFit = true;
  canvas: HTMLCanvasElement | null = null;

  constructor(path: string | null, sch: Schematic) {
    super(path);
    this.history = new History(sch);
    draftSeq += path ? 0 : 1;
    this.draftName = `Draft${draftSeq}.asc`;
    this.symbols = new SymbolLibrary(() => (this.path ? dirname(this.path) : null));
    this.editor = new Editor(this);
    this.diagnostics = new LiveDiagnostics(this);
    this.unsubs.push(
      this.symbols.changed.subscribe(() => {
        if (this.autoFit) this.zoomFit(false);
        this.repaint();
      }),
      themeChanged.subscribe(() => this.repaint()),
      viewPrefs.subscribe(() => this.repaint()),
    );
    let paths = settings.get().symbolPaths;
    let lib = settings.get().ltspiceLib;
    let grid = settings.get().showGrid;
    this.unsubs.push(
      settings.subscribe(() => {
        const s = settings.get();
        if (s.symbolPaths !== paths || s.ltspiceLib !== lib) {
          paths = s.symbolPaths;
          lib = s.ltspiceLib;
          this.symbols.invalidate();
        }
        if (s.showGrid !== grid) {
          grid = s.showGrid;
          this.repaint();
        }
      }),
    );
  }

  static async open(path: string): Promise<SchematicController> {
    const sch = await openSchematic(path);
    if (sch.file?.diagnostics.length) console.warn(`${path}:\n${sch.file.diagnostics.join("\n")}`);
    return new SchematicController(path, sch);
  }

  static createNew(): SchematicController {
    return new SchematicController(null, emptySchematic());
  }

  // ------------------------------------------------------------ DocController

  get schematic(): Schematic {
    return this.history.present;
  }

  title(): string {
    const base = this.path ? basename(this.path) : this.draftName;
    return this.instance ? `${base} [${this.instance.prefix.toUpperCase()}]` : base;
  }

  /**
   * Set when this sheet was opened as an instance of a block in a parent
   * schematic: probes go to the parent's results with hierarchical names.
   */
  instance: InstanceContext | null = null;

  isDirty(): boolean {
    return this.history.isDirty();
  }

  saveFilters(): FileFilter[] {
    return [{ name: "LTspice schematic", extensions: ["asc"] }];
  }

  async save(path: string): Promise<void> {
    await saveSchematic(path, this.schematic);
    const dirChanged = !this.path || dirname(this.path) !== dirname(path);
    this.path = path;
    this.history.markSaved();
    if (dirChanged) this.symbols.invalidate();
    this.changed.emit();
  }

  /** Problems found by the live checks (most severe first). */
  problems(): readonly Problem[] {
    return this.diagnostics.problems();
  }

  /** Fires when `problems()` changes. */
  get problemsChanged(): Emitter {
    return this.diagnostics.changed;
  }

  statusText(): string {
    const hint = this.diagnostics.hoverText() || this.opHover;
    if (hint) return hint;
    const c = this.editor.cursorPoint();
    return c ? `${this.editor.modeLabel()}   x ${c.x}  y ${c.y}` : this.editor.modeLabel();
  }

  focus(): void {
    this.canvas?.focus({ preventScroll: true });
  }

  dispose(): void {
    for (const u of this.unsubs) u();
    this.unsubs = [];
    this.diagnostics.dispose();
  }

  // ------------------------------------------------------------ model

  commit(next: Schematic): void {
    this.history.push(next);
    this.changed.emit();
    this.repaint();
  }

  canUndo(): boolean {
    return this.history.canUndo();
  }

  canRedo(): boolean {
    return this.history.canRedo();
  }

  undo(): void {
    if (this.editor.hasFloat()) this.editor.escape();
    if (this.history.undo()) {
      this.changed.emit();
      this.repaint();
    }
  }

  redo(): void {
    if (this.history.redo()) {
      this.changed.emit();
      this.repaint();
    }
  }

  scene(): Scene {
    return this.sceneOf(this.schematic);
  }

  sceneOf(s: Schematic): Scene {
    // sceneStyleVersion: the schematic font / hidden-text settings change text geometry.
    const ver = this.symbols.changed.version + this.opVersion() * 1e7 + sceneStyleVersion() * 1e11;
    const dt = this.opData ? this.dataText : undefined;
    if (s === this.schematic) {
      if (!this.sceneCache || this.sceneCache.sch !== s || this.sceneCache.ver !== ver) this.sceneCache = { sch: s, ver, scene: buildScene(s, this.symbols.get, dt) };
      return this.sceneCache.scene;
    }
    if (!this.previewScene || this.previewScene.sch !== s || this.previewScene.ver !== ver) this.previewScene = { sch: s, ver, scene: buildScene(s, this.symbols.get, dt) };
    return this.previewScene.scene;
  }

  /** The scene currently on screen (including a floating preview). */
  displayScene(): Scene {
    return this.sceneOf(this.editor.display());
  }

  pinsOf = (inst: SymbolInstance): Point[] => {
    const def = this.symbols.get(inst.name);
    if (!def) return [];
    return def.pins.map((p) => toWorld(inst, inst.orient, p.x, p.y));
  };

  loadSymbol(name: string): Promise<SymbolDef | null> {
    return this.symbols.load(name);
  }

  repaint(): void {
    this.repaintRequested.emit();
  }

  statusChanged(): void {
    this.changed.emit();
  }

  // ------------------------------------------------------------ probing

  /** Route probes to a results view (set when a simulation of this schematic is shown). */
  setProbeSink(sink: ProbeSink | null): void {
    this.probeSink = sink;
    this.repaint();
  }

  /** Whether clicking the schematic probes results. */
  probing(): boolean {
    if (this.instance) return this.instance.parent.probing();
    return !!this.probeSink?.active();
  }

  private prefixed: { src: NetMap; parent: NetMap | null | undefined; out: NetMap } | null = null;

  /**
   * LTspice net and element names as they appear in the results, while
   * probing (hierarchical names inside a block instance).
   */
  probeNets(): NetMap | null {
    if (!this.probing()) return null;
    return this.resultNets();
  }

  /**
   * LTspice net and element names for the current document. Computed by the
   * Rust netlister in the background; `null` until ready (repaints then).
   */
  netMap(): NetMap | null {
    const sch = this.schematic;
    const ver = this.symbols.changed.version;
    if (this.netCache && this.netCache.sch === sch && this.netCache.ver === ver) return this.netCache.nets;
    const entry: { sch: Schematic; ver: number; nets: NetMap | null } = { sch, ver, nets: null };
    this.netCache = entry;
    schematicNets(sch, this.path ? dirname(this.path) : null, libArgs())
      .then((nets) => {
        entry.nets = nets;
        if (this.netCache === entry && this.opData) {
          this.opVer++;
          if (this.lastHover) queueMicrotask(() => this.lastHover && this.hoverOp(this.lastHover));
        }
        if (this.netCache === entry) this.repaint();
      })
      .catch((e: unknown) => console.warn("net names unavailable", e));
    return null;
  }

  // ------------------------------------------------------------ operating point

  private ownOp: OpValues | null = null;
  private opVer = 0;
  private opHover = "";

  private opVersion(): number {
    return this.opVer + (this.instance ? this.instance.parent.opVersion() : 0);
  }

  /** `.op` results of the last run (null to clear); shown on hover and in data labels. */
  /** Diagnostics from the last run go to the problems panel (opened when there are errors). */
  setRunDiagnostics(diags: readonly RunDiagnostic[]): void {
    this.diagnostics.setRunDiagnostics(diags);
    if (diags.some((d) => d.severity === "error")) toggleProblemsPanel(true);
  }

  setOpData(op: OpValues | null): void {
    this.ownOp = op;
    this.opVer++;
    this.opHover = "";
    this.repaint();
    this.changed.emit();
  }

  /** Operating point for this sheet (a block instance uses its parent's). */
  get opData(): OpValues | null {
    return this.instance ? this.instance.parent.opData : this.ownOp;
  }

  /** Result-name net map (hierarchical inside an instance), regardless of probing. */
  resultNets(): NetMap | null {
    const m = this.netMap();
    const ctx = this.instance;
    if (!m || !ctx) return m;
    const parent = ctx.parent.resultNets();
    if (this.prefixed?.src !== m || this.prefixed.parent !== parent) {
      // Port nets inside the block are the parent's nets at the instance pins.
      const ports = new Map<string, string>();
      const names = ctx.instId ? parent?.pinNames.get(ctx.instId) : undefined;
      const nets = ctx.instId ? parent?.pinNets.get(ctx.instId) : undefined;
      names?.forEach((n, i) => {
        if (nets?.[i]) ports.set(n, nets[i]);
      });
      this.prefixed = { src: m, parent, out: prefixNetMap(m, ctx.prefix, ports) };
    }
    return this.prefixed.out;
  }

  private dataText = (d: DataFlag, partial: { sch: Schematic; symbols: Scene["symbols"] }): string =>
    dataflagText(this.opData, partial, this.resultNets(), d);

  /** Pointer moved (default mode): show the operating point of what's under it. */
  private lastHover: Point | null = null;

  hoverOp(world: Point): void {
    this.lastHover = world;
    const op = this.opData;
    let text = "";
    if (op && this.editor.modeKind === "none") {
      const nets = this.resultNets();
      const scene = this.scene();
      const t = nets ? probeTargetAt(scene, nets, world, 6 / this.view.scale) : null;
      text = (t && nets && opHoverText(op, t, nets, scene)) || "";
    }
    if (text !== this.opHover) {
      this.opHover = text;
      this.changed.emit();
    }
  }

  /** Place an `.op` data label (shows the voltage of the net it's dropped on). */
  placeOpLabel(): void {
    this.focus();
    this.editor.startPlaceDataFlag("");
  }

  probe(expr: string): void {
    if (this.instance) {
      this.instance.parent.probe(expr);
      return;
    }
    const errors = this.probeSink?.add([expr]) ?? [];
    for (const e of errors) notify(`Can't plot ${e}`, "warn");
  }

  // ------------------------------------------------------------ view

  setViewport(w: number, h: number): void {
    // A canvas that isn't laid out yet (0/1 px) doesn't count: fit once it has a real size.
    const first = this.viewport.w < 32 || this.viewport.h < 32;
    this.viewport = { w, h };
    if (w < 32 || h < 32) return;
    if (first || this.autoFit) this.zoomFit(false);
  }

  viewportSize(): { w: number; h: number } {
    return this.viewport;
  }

  /**
   * The drawing sheet: the file's SHEET size from the origin, grown to
   * cover everything drawn (plus a margin), on whole grid cells.
   */
  sheetRect(): Rect {
    const sch = this.schematic;
    const g = 16;
    let r: Rect = { x0: 0, y0: 0, x1: Math.max(sch.sheet.w, 320), y1: Math.max(sch.sheet.h, 240) };
    const b = this.displayScene().bounds;
    if (!rectIsEmpty(b) && [b.x0, b.y0, b.x1, b.y1].every(Number.isFinite)) {
      const m = 64;
      r = { x0: Math.min(r.x0, b.x0 - m), y0: Math.min(r.y0, b.y0 - m), x1: Math.max(r.x1, b.x1 + m), y1: Math.max(r.y1, b.y1 + m) };
    }
    return { x0: Math.floor(r.x0 / g) * g, y0: Math.floor(r.y0 / g) * g, x1: Math.ceil(r.x1 / g) * g, y1: Math.ceil(r.y1 / g) * g };
  }

  /** Whether the document has nothing on it (shows the empty-state card). */
  isEmpty(): boolean {
    const s = this.schematic;
    return !s.symbols.length && !s.wires.length && !s.flags.length && !s.texts.length && !s.shapes.length && !s.dataflags.length;
  }

  /** Zoom by a factor about the canvas centre (zoom buttons). */
  zoomBy(factor: number): void {
    this.zoomAt({ x: this.viewport.w / 2, y: this.viewport.h / 2 }, factor);
  }

  toWorld(sx: number, sy: number): Point {
    return { x: (sx - this.view.ox) / this.view.scale, y: (sy - this.view.oy) / this.view.scale };
  }

  zoomScale(): number {
    return this.view.scale;
  }

  private pushView(): void {
    this.viewHistory.push({ ...this.view });
    if (this.viewHistory.length > 100) this.viewHistory.shift();
  }

  panBy(dx: number, dy: number): void {
    this.autoFit = false;
    this.view = { ...this.view, ox: this.view.ox + dx, oy: this.view.oy + dy };
    this.repaint();
  }

  zoomAt(screen: Point, factor: number, fromWheel = false): void {
    this.autoFit = false;
    const now = Date.now();
    if (!fromWheel || now - this.lastWheelPush > 600) this.pushView();
    if (fromWheel) this.lastWheelPush = now;
    const scale = Math.max(MIN_SCALE, Math.min(MAX_SCALE, this.view.scale * factor));
    const k = scale / this.view.scale;
    this.view = { scale, ox: screen.x - (screen.x - this.view.ox) * k, oy: screen.y - (screen.y - this.view.oy) * k };
    this.repaint();
  }

  zoomToRect(r: Rect, pushHistory = true, margin = 0.06): void {
    const { w, h } = this.viewport;
    if (w <= 0 || h <= 0) return;
    if (pushHistory) this.pushView();
    const rw = Math.max(r.x1 - r.x0, 32);
    const rh = Math.max(r.y1 - r.y0, 32);
    const scale = Math.max(MIN_SCALE, Math.min(MAX_SCALE, Math.min((w * (1 - 2 * margin)) / rw, (h * (1 - 2 * margin)) / rh)));
    const cx = (r.x0 + r.x1) / 2;
    const cy = (r.y0 + r.y1) / 2;
    const next = { scale, ox: w / 2 - cx * scale, oy: h / 2 - cy * scale };
    // Never leave a non-finite transform behind (it would draw nothing at all).
    if (![next.scale, next.ox, next.oy].every(Number.isFinite)) return;
    this.view = next;
    this.repaint();
  }

  /**
   * Fit the drawn content (never the SHEET rectangle), centred, at no more
   * than `cap` px per unit (render: FIT_AUTO_CAP keeps text LTspice-sized).
   */
  zoomFit(pushHistory = true, cap = FIT_AUTO_CAP): void {
    const b = this.scene().bounds;
    if (rectIsEmpty(b) || ![b.x0, b.y0, b.x1, b.y1].every(Number.isFinite)) {
      // Nothing drawn: show the whole sheet.
      this.zoomToRect(this.sheetRect(), pushHistory, 0.05);
      return;
    }
    const next = fitScale(b, this.viewport.w, this.viewport.h, { margin: 0.06, cap, min: MIN_SCALE, bottom: FIT_OVERLAY_BOTTOM });
    if (!next) return;
    const v = this.view;
    const same = Math.abs(v.scale - next.scale) < 1e-6 && Math.abs(v.ox - next.ox) < 0.5 && Math.abs(v.oy - next.oy) < 0.5;
    // Fitting an already-fitted view is a no-op: no duplicate Zoom Back entry.
    if (pushHistory && !same) this.pushView();
    this.view = next;
    this.repaint();
  }

  /** Explicit Zoom to Fit: the same capped fit as on open, so repeating it never changes the view. */
  userZoomFit(): void {
    this.zoomFit(true);
    this.autoFit = false;
  }

  zoomBack(): void {
    const v = this.viewHistory.pop();
    if (v) {
      this.view = v;
      this.autoFit = false;
      this.repaint();
    }
  }

  canZoomBack(): boolean {
    return this.viewHistory.length > 0;
  }

  // ------------------------------------------------------------ dialogs / placement helpers

  editSymbol(id: string, all: boolean, attrId?: number): void {
    void dialogs.editSymbolAttributes(this, id, all, attrId);
  }

  editText(id: string): void {
    void dialogs.editTextItem(this, id);
  }

  editFlag(id: string): void {
    void dialogs.editFlagName(this, id);
  }

  toggleTextKind(id: string): void {
    const sch = this.schematic;
    const t = sch.texts.find((x) => x.id === id);
    if (!t) return;
    const kind = t.kind === "directive" ? "comment" : "directive";
    const { plain: _plain, ...rest } = t;
    this.commit({ ...sch, texts: sch.texts.map((x) => (x.id === id ? { ...rest, kind } : x)) });
    notify(kind === "directive" ? "Text is now a SPICE directive" : "Text is now a comment", "info", 1200);
  }

  /** Names for directive autocomplete: params, nets (and parts for I()), models. */
  textAssist(): dialogs.TextAssist {
    const c = this.dialogContext();
    const parts = this.schematic.symbols.map((s) => getAttr(s.attrs, "InstName")).filter((n): n is string => !!n);
    const models = new Set<string>();
    for (const t of this.schematic.texts) for (const m of t.text.matchAll(/^\s*\.(?:model|subckt)\s+(\S+)/gim)) models.add(m[1]);
    for (const s of this.schematic.symbols) {
      const v = getAttr(s.attrs, "Value");
      if (v && /^[A-Za-z_][\w.-]*$/.test(v)) models.add(v);
    }
    return { params: c.params, nets: [...c.nets, ...parts], models: [...models] };
  }

  // ------------------------------------------------------------ hierarchy

  /** The schematic behind a hierarchical block: `<symbol name>.asc` next to the symbol or this sheet. */
  async blockSheetPath(inst: SymbolInstance): Promise<string | null> {
    const bare = inst.name.split(/[\\/]+/).pop() ?? inst.name;
    const def = await this.loadSymbol(inst.name);
    const dirs: string[] = [];
    if (def?.source && !def.source.startsWith("builtin:")) dirs.push(dirname(def.source));
    if (this.path) dirs.push(dirname(this.path));
    for (const d of dirs) {
      const p = `${d}/${bare}.asc`;
      if (await bridge.fileExists(p).catch(() => false)) return p;
    }
    return null;
  }

  /** Open a block's sheet as an instance of this schematic (probing keeps the instance context). */
  async openBlock(id: string): Promise<void> {
    const inst = this.schematic.symbols.find((s) => s.id === id);
    if (!inst) return;
    const path = await this.blockSheetPath(inst);
    if (!path) {
      notify(`No schematic found for block "${inst.name}" (expected ${inst.name.split(/[\\/]+/).pop()}.asc next to the symbol or this sheet).`, "warn");
      return;
    }
    const name = (getAttr(inst.attrs, "InstName") ?? "X1").toLowerCase();
    const prefix = this.instance ? `${this.instance.prefix}:${name}` : name;
    await docOpener.openSheet(path, { parent: this, prefix, instId: id });
  }

  async openSymbolFile(path: string): Promise<void> {
    await docOpener.openPath(path);
  }

  async placeSymbol(name: string): Promise<void> {
    this.focus();
    const found = await this.editor.startPlaceSymbol(name);
    if (!found) notify(`Symbol "${name}" was not found; placing a placeholder.`, "warn");
  }

  async placeNetLabel(): Promise<void> {
    const r = await dialogs.netLabelDialog();
    this.focus();
    if (!r) return;
    if (r.kind === "ground") this.editor.startPlaceFlag("0");
    else this.editor.startPlaceFlag(r.name, r.kind === "label" ? undefined : r.kind);
  }

  async placeText(kind: TextItem["kind"]): Promise<void> {
    const r = await dialogs.textDialog(kind === "directive" ? "SPICE directive" : "Comment", { text: "", kind }, false, this.textAssist());
    this.focus();
    if (r && r.text.trim()) this.editor.startPlaceText(r.text, r.kind);
  }

  async placeComponent(): Promise<void> {
    const name = await partBrowser(this.path ? dirname(this.path) : null);
    this.focus();
    if (!name) return;
    addRecentPart(name);
    await this.placeSymbol(name);
  }

  /** The analysis directive (first `.tran`/`.ac`/... TEXT), if any. */
  analysisText(): TextItem | undefined {
    return this.schematic.texts.find((t) => t.kind === "directive" && t.text.split("\n").some((l) => ANALYSIS_RE.test(l)));
  }

  /** Names the analysis dialogs suggest: sources, nets and `.param` names. */
  dialogContext(): { sources: string[]; nets: string[]; params: string[] } {
    const sch = this.schematic;
    const sources = new Set<string>();
    for (const s of sch.symbols) {
      const n = getAttr(s.attrs, "InstName");
      const prefix = (this.symbols.get(s.name) ?? null)?.attrs.find(([k]) => k.toLowerCase() === "prefix")?.[1] ?? n?.charAt(0) ?? "";
      if (n && /^[VI]/i.test(prefix)) sources.add(n);
    }
    const nets = new Set<string>();
    for (const f of sch.flags) nets.add(f.name);
    const cached = this.netCache?.nets;
    if (cached) for (const n of cached.netItems.keys()) nets.add(n);
    const params = new Set<string>();
    for (const t of sch.texts) {
      if (t.kind !== "directive") continue;
      for (const m of t.text.matchAll(/^\s*\.param\s+(.*)$/gim)) for (const p of m[1].matchAll(/([A-Za-z_]\w*)\s*=/g)) params.add(p[1]);
    }
    return { sources: [...sources].sort(), nets: [...nets].sort(), params: [...params].sort() };
  }

  /** Edit a line of a directive in place, or place a new directive when there's no target. */
  private replaceDirectiveLine(target: TextItem | undefined, line: string | undefined, next: string): void {
    if (target && line !== undefined) {
      const lines = target.text.split("\n");
      const i = lines.indexOf(line);
      if (i >= 0) lines[i] = next.trim();
      this.commit({ ...this.schematic, texts: this.schematic.texts.map((t) => (t.id === target.id ? { ...t, text: lines.join("\n") } : t)) });
    } else {
      this.editor.startPlaceText(next.trim(), "directive");
    }
  }

  /** Configure Analysis: edits the schematic's analysis directive (or `textId`'s), or places a new one. */
  async configureAnalysis(textId?: string): Promise<void> {
    const existing = textId ? this.schematic.texts.find((t) => t.id === textId) : this.analysisText();
    const line = existing?.text.split("\n").find((l) => ANALYSIS_RE.test(l));
    const next = await configureAnalysisDialog(line ?? ".tran 1m", this.dialogContext());
    this.focus();
    if (next === null || !next.trim()) return;
    this.replaceDirectiveLine(existing, line, next);
  }

  /** The `.step` helper: edits `textId`'s `.step` line, or places a new one. */
  async editStep(textId?: string): Promise<void> {
    const existing = textId ? this.schematic.texts.find((t) => t.id === textId) : undefined;
    const line = existing?.text.split("\n").find((l) => /^\s*\.step\b/i.test(l));
    const next = await stepDialog(line ?? null, this.dialogContext());
    this.focus();
    if (next === null || !next.trim()) return;
    this.replaceDirectiveLine(existing, line, next);
  }

  /** Instance name helper for dialogs. */
  instName(inst: SymbolInstance): string {
    return getAttr(inst.attrs, "InstName") ?? inst.name;
  }
}
