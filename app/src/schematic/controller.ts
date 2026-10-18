/**
 * SchematicController: one open `.asc` document. Owns the model + undo
 * history, the symbol cache, the editor state machine and the view
 * transform; SchematicView renders it and forwards pointer input.
 */
import { basename, bridge, dirname } from "../bridge";
import type { FileFilter } from "../bridge/types";
import type { Context } from "../commands/registry";
import { emptySchematic, getAttr, newId, setAttr, type DataFlag, type Point, type Schematic, type SymbolDef, type SymbolInstance, type TextItem } from "../model/schematic";
import { resultElementName } from "../model/wave";
import { dataflagText, opHoverText, type OpValues } from "./opData";
import { probeTargetAt } from "./probe";
import { addRecentPart, libArgs, repeatToolsOn, settings } from "../settings/settings";
import { themeChanged } from "../styles/theme";
import { confirmDialog } from "../ui/modal";
import { notify } from "../ui/toast";
import { lastPointer, trackPointer } from "../util/pointer";
import { Emitter, Store } from "../util/store";
import { openSchematic, saveSchematic, schematicNets, type NetMap, type RunDiagnostic } from "../bridge/engine";
import { DocController, type DocKind } from "../workspace/types";
import { Editor, type EditorHost, type PointerInput } from "./editor";
import {
  distToSegment,
  FIT_AUTO_CAP,
  FIT_EMPTY_MIN,
  FIT_OVERLAY_BOTTOM,
  FIT_OVERLAY_RIGHT,
  fitScale,
  rectIsEmpty,
  rectUnion,
  snapPoint,
  toWorld,
  type Rect,
} from "./geometry";
import { sceneStyleVersion } from "./renderSettings";
import { History } from "./history";
import { viewPrefs } from "./prefs";
import type { ViewTransform } from "./render";
import { attrName, attrValue, buildScene, type Scene } from "./scene";
import { describeHit, type Hit } from "./hit";
import { netItems } from "./connectivity";
import { deleteItems, selectionOf } from "./ops";
import { clipboardFragment, copySelection, fragmentSize, setClipboard, type Fragment } from "./clipboard";
import { contextMenuFor } from "./contextMenus";
import { openContextMenu, type ContextItem } from "../ui/contextMenu";
import { findMatches, type FindMatch } from "./findBar";
import { SymbolLibrary } from "./symbols";
import type { Problem } from "./diagnostics";
import { LiveDiagnostics, toggleProblemsPanel } from "./liveDiagnostics";
import * as dialogs from "./dialogs";
import { partBrowser } from "./PartBrowser";
import { configureAnalysisDialog, stepDialog } from "./AnalysisDialog";
import { commentedAnalyses, replaceAnalysisLine } from "./analysis";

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
  for (const [k, v] of m.elements) out.elements.set(k, `${prefix}:${resultElementName(v)}`);
  for (const [k, v] of m.netItems) out.netItems.set(net(k), v);
  return out;
}

/** Where schematic probes go: the waveform view showing this schematic's results. */
export interface ProbeSink {
  /** Whether results are still shown (the waveform document is open). */
  active(): boolean;
  /** Plot expressions; returns error messages for the ones that failed. */
  add(exprs: string[]): string[];
  /** Plot only these expressions (clear the plot first). Falls back to `add`. */
  replace?(exprs: string[]): string[];
  /** The plotted traces and their colours (to colour plotted nets on the schematic). */
  plotted?(): { name: string; color: string }[];
}

/** Attribute text being edited in place on the canvas (P2-20). */
export interface InlineEdit {
  symId: string;
  attrId: number;
  /** Attribute name (`Value`, `InstName`…). */
  key: string;
  value: string;
  /** World box of the text being edited. */
  box: Rect;
}

/** The schematic find bar (P1-15). */
export interface FindState {
  query: string;
  matches: FindMatch[];
  index: number;
}

/** Options for the setup commands run on a schematic that may not be in front (REVIEW-2 G-10). */
export interface SetupOpts {
  /** Called just before a new directive starts floating on this schematic's canvas. */
  beforePlace?: () => void;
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
  /** In-place attribute editor (null when closed). */
  readonly inlineEdit = new Store<InlineEdit | null>(null);
  /** Find bar state (null when closed). */
  readonly find = new Store<FindState | null>(null);

  constructor(path: string | null, sch: Schematic) {
    super(path);
    this.history = new History(sch, viewPrefs.get().undoDepth);
    draftSeq += path ? 0 : 1;
    this.draftName = `Draft${draftSeq}.asc`;
    this.symbols = new SymbolLibrary(() => (this.path ? dirname(this.path) : null));
    this.editor = new Editor(this);
    this.editor.repeatTools = () => repeatToolsOn();
    this.diagnostics = new LiveDiagnostics(this);
    trackPointer();
    this.unsubs.push(
      this.symbols.changed.subscribe(() => {
        if (this.autoFit) this.zoomFit(false);
        this.repaint();
      }),
      themeChanged.subscribe(() => this.repaint()),
      viewPrefs.subscribe(() => {
        this.history.setLimit(viewPrefs.get().undoDepth);
        this.repaint();
      }),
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

  /**
   * Traces to plot when its results open with nothing plotted (an example's
   * `plot` in examples/index.json), so the first Run shows a waveform.
   */
  plotOnRun: string[] | null = null;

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

  /** What the mouse is over that has something to say: a problem marker, or a net's `.op` value. */
  hoverInfo(): string {
    return this.diagnostics.hoverText() || this.opHover;
  }

  statusText(): string {
    const hint = this.hoverInfo();
    if (hint) return hint;
    const c = this.editor.cursorPoint();
    // What a click would act on, so the status bar confirms the hover highlight.
    const h = this.editor.hoverHit();
    const target = h ? ` · ${describeHit(this.scene(), h)}` : "";
    const ref = this.editor.probeReference();
    const label = `${this.editor.modeLabel()}${target}${ref ? ` · reference ${ref}` : ""}`;
    return c ? `${label}   x ${c.x}  y ${c.y}` : label;
  }

  focus(): void {
    this.canvas?.focus({ preventScroll: true });
  }

  endMode(): void {
    // A floating comment or directive is kept (Run and new text ask about it).
    if (this.editor.modeKind !== "none" && !this.editor.pendingText()) this.editor.reset();
  }

  dispose(): void {
    for (const u of this.unsubs) u();
    this.unsubs = [];
    this.diagnostics.dispose();
  }

  // ------------------------------------------------------------ model

  /** Make `next` the document, as one undo step (`label` names it, e.g. "Agent: place R1"). */
  commit(next: Schematic, label?: string): void {
    this.history.push(next, label);
    this.changed.emit();
    this.repaint();
  }

  canUndo(): boolean {
    return this.history.canUndo();
  }

  canRedo(): boolean {
    return this.history.canRedo();
  }

  /** Name of the step Undo would revert ("" when unlabelled). */
  undoLabel(): string {
    return this.history.undoLabel();
  }

  redoLabel(): string {
    return this.history.redoLabel();
  }

  undo(): void {
    // Undo while placing undoes the last drop and keeps placing (P2-18).
    const placing = this.editor.modeKind === "place";
    if (this.editor.hasFloat() && !placing) this.editor.escape();
    if (this.history.undo()) {
      if (placing) this.editor.resumePlace();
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

  symbolDef(name: string): SymbolDef | null | undefined {
    return this.symbols.get(name);
  }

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

  /**
   * Nets plotted as node voltages (or logic traces, `D(net)`) in the results, lower-case result name →
   * trace colour (G-14: a plotted net is drawn in its trace colour).
   * Differential and expression traces colour nothing.
   */
  tracedNets(): Map<string, string> | null {
    if (!this.probing()) return null;
    const root = (c: SchematicController): SchematicController => (c.instance ? root(c.instance.parent) : c);
    const list = root(this).probeSink?.plotted?.() ?? [];
    const out = new Map<string, string>();
    for (const t of list) {
      // node voltages, and logic traces of digital nets
      const m = /^\s*[VD]\(\s*([^,()\s]+)\s*\)\s*$/i.exec(t.name);
      if (m && !out.has(m[1].toLowerCase())) out.set(m[1].toLowerCase(), t.color);
    }
    return out;
  }

  private prefixed: { src: NetMap; parent: NetMap | null | undefined; out: NetMap } | null = null;

  /**
   * Net and element names as they appear in the results, while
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

  probe(expr: string, replace = false): void {
    if (this.instance) {
      this.instance.parent.probe(expr, replace);
      return;
    }
    const sink = this.probeSink;
    const errors = (replace && sink?.replace ? sink.replace([expr]) : sink?.add([expr])) ?? [];
    for (const e of errors) notify(`Can't plot ${e}`, "warn");
  }

  // ------------------------------------------------------------ right-click (P0-04)

  /**
   * Right-click: in a tool mode it steps out. In the default mode a
   * part, text or label opens its editor (the default `ltspice`
   * setting) and anything else, or everything with the "menu" setting or
   * Shift held, shows a context menu.
   */
  contextMenuAt(e: PointerInput, client: Point, forceMenu = false): void {
    const ed = this.editor;
    if (ed.modeKind !== "none") {
      ed.escape();
      return;
    }
    const hit = ed.hitAt(e.world);
    const ltspice = viewPrefs.get().rightClickPart === "ltspice" && !forceMenu;
    const items = this.contextMenuItems(hit, snapPoint(e.world));
    if (hit && (ltspice || !items) && (hit.kind === "symbol" || hit.kind === "text" || hit.kind === "flag")) {
      if (hit.kind === "symbol") this.editSymbol(hit.id, e.primary, hit.part === "attr" ? hit.attrId : undefined);
      else if (hit.kind === "text") this.editText(hit.id);
      else this.editFlag(hit.id);
      return;
    }
    if (!items) return;
    if (hit && !ed.selectedIds().has(hit.id)) ed.select(hit);
    openContextMenu(client, items, { context: this.context, label: "Schematic" });
  }

  /**
   * Items for a right-click on `hit` (null = empty space) at world point `at`.
   * Returns null when this editor has no menu there (the symbol editor
   * overrides this hook).
   */
  contextMenuItems(hit: Hit | null, at: Point): ContextItem[] | null {
    if (this.kind !== "schematic") return null;
    return contextMenuFor(this, hit, at);
  }

  /** Highlight Net: the net of wire or flag `id`, until Escape. */
  highlightNet(id: string): void {
    const n = netItems(this.schematic, [id]);
    this.editor.highlightNet([...n.wires, ...n.flags]);
  }

  /** Label Net from a wire: the label dialog, pre-filled with the net's existing label. */
  async labelNetOf(id: string): Promise<void> {
    const n = netItems(this.schematic, [id]);
    const named = this.schematic.flags.find((f) => n.flags.has(f.id) && f.name !== "0");
    await this.placeNetLabel(named?.name);
  }

  /** Drop an `.op` data label on wire `id` at the grid point nearest `at`. */
  placeOpLabelAt(id: string, at: Point): void {
    const w = this.schematic.wires.find((x) => x.id === id);
    if (!w) return;
    let p = snapPoint(at);
    if (distToSegment(p, w.x1, w.y1, w.x2, w.y2) > 0.5) p = { x: w.x1, y: w.y1 };
    this.commit({ ...this.schematic, dataflags: [...this.schematic.dataflags, { id: newId("d"), x: p.x, y: p.y, expr: "" }] });
  }

  /** Delete one item (one undo step). */
  deleteItem(id: string): void {
    this.commit(deleteItems(this.schematic, selectionOf(id)));
  }

  /** Put world point `p` at the centre of the view. */
  recenterAt(p: Point): void {
    this.autoFit = false;
    this.view = { ...this.view, ox: this.viewport.w / 2 - p.x * this.view.scale, oy: this.viewport.h / 2 - p.y * this.view.scale };
    this.repaint();
  }

  /** View > Recenter: the cursor (or the drawing's centre) to the middle of the view. */
  recenter(): void {
    const c = this.editor.cursorPoint();
    if (c) {
      this.recenterAt(c);
      return;
    }
    const b = this.scene().bounds;
    if (!rectIsEmpty(b)) this.recenterAt({ x: (b.x0 + b.x1) / 2, y: (b.y0 + b.y1) / 2 });
  }

  // ------------------------------------------------------------ clipboard (P0-06)

  /** Copy the selection to the app and OS clipboards; false with nothing selected. */
  copy(): boolean {
    const ids = this.editor.selectedIds();
    if (!ids.size) return false;
    const f = copySelection(this.schematic, { ids, wireEnds: new Map() });
    if (!fragmentSize(f)) return false;
    this.putClipboard(f);
    return true;
  }

  /** Where Copy puts a fragment (the symbol editor has its own clipboard). */
  protected putClipboard(f: Fragment): void {
    setClipboard(f);
  }

  /** What Paste inserts (see `clipboardFragment`). */
  protected takeClipboard(osText?: string | null): Fragment | null {
    return clipboardFragment(osText);
  }

  /** Copy, then delete the selection (one undo step). */
  cut(): boolean {
    if (!this.copy()) return false;
    return this.editor.deleteSelection();
  }

  /** Float the clipboard on the cursor (or at `at`); a click drops it. */
  paste(at?: Point, osText?: string | null): boolean {
    const f = this.takeClipboard(osText);
    if (!f) {
      notify(`Nothing to paste: copy or duplicate something in a ${this.kind === "symbol" ? "symbol" : "schematic"} first.`, "info", 1800);
      return false;
    }
    this.focus();
    this.editor.startPaste(f);
    if (at) this.editor.pointerMove({ world: at, screen: { x: 0, y: 0 }, button: 0, primary: false, shift: false, alt: false });
    return true;
  }

  /** Duplicate (Ctrl+C in the LTspice profiles): copies too, then floats the copy, or enters Duplicate mode. */
  duplicate(): void {
    if (this.editor.hasSelection()) {
      this.copy();
      this.editor.floatSelection("duplicate");
    } else this.editor.startDuplicate();
  }

  // ------------------------------------------------------------ in-place attribute edit (P2-20)

  inlineEditAttr(symId: string, attrId: number): void {
    const inst = this.schematic.symbols.find((s) => s.id === symId);
    const key = attrName(attrId);
    if (!inst || !key) {
      this.editSymbol(symId, false, attrId);
      return;
    }
    const g = this.scene().symbolById.get(symId);
    const t = g?.texts.find((x) => x.attrId === attrId);
    if (!t) return;
    this.inlineEdit.set({ symId, attrId, key, value: attrValue(inst, this.symbols.get(inst.name), attrId) ?? "", box: t.box });
  }

  /** Enter: write the edited value (one undo step). */
  commitInlineEdit(value: string): void {
    const ed = this.inlineEdit.get();
    this.inlineEdit.set(null);
    this.focus();
    if (!ed) return;
    const sch = this.schematic;
    const inst = sch.symbols.find((s) => s.id === ed.symId);
    if (!inst || value === ed.value) return;
    this.commit({ ...sch, symbols: sch.symbols.map((s) => (s.id === ed.symId ? { ...s, attrs: setAttr(s.attrs, ed.key, value) } : s)) });
  }

  /** Esc: leave the text as it was. */
  cancelInlineEdit(): void {
    this.inlineEdit.set(null);
    this.focus();
  }

  // ------------------------------------------------------------ attribute windows (P1-12)

  /** Attribute Window…: pick an attribute of the selected part and place its text. */
  async placeAttributeWindow(): Promise<void> {
    const sel = this.editor.selection();
    const inst = sel?.kind === "symbol" ? this.schematic.symbols.find((s) => s.id === sel.id) : undefined;
    if (!inst) {
      notify("Select a component first, then choose Attribute Window…", "info", 2000);
      return;
    }
    const attrId = await dialogs.attributeWindowDialog(inst, this.symbols.get(inst.name));
    this.focus();
    if (attrId === null) return;
    this.editor.startMoveWindow(inst.id, attrId, true);
  }

  // ------------------------------------------------------------ find (P1-15)

  openFind(): void {
    const cur = this.find.get();
    this.find.set(cur ?? { query: "", matches: [], index: -1 });
  }

  closeFind(): void {
    this.find.set(null);
    this.focus();
  }

  /** Search names, values, labels and text; zooms to the first match. */
  setFindQuery(query: string): void {
    const matches = findMatches(this.schematic, query, (n) => this.symbols.get(n));
    this.find.set({ query, matches, index: matches.length ? 0 : -1 });
    if (matches.length) this.showMatch(matches[0]);
  }

  /** Enter / Shift+Enter: next or previous match. */
  findStep(dir: 1 | -1): void {
    const f = this.find.get();
    if (!f || !f.matches.length) return;
    const index = (f.index + dir + f.matches.length) % f.matches.length;
    this.find.set({ ...f, index });
    this.showMatch(f.matches[index]);
  }

  private showMatch(m: FindMatch): void {
    this.editor.selectIds([m.id]);
    this.zoomToItem(m.id);
  }

  /** The drawn extent of item `id` (a part with its name and value), or null. */
  private itemRect(id: string): Rect | null {
    const sc = this.scene();
    let r: Rect | null = null;
    const g = sc.symbolById.get(id);
    if (g) {
      r = { ...g.body };
      for (const t of g.texts) if (t.role === "inst" || t.role === "value") r = rectUnion(r, t.box);
    }
    const f = sc.flags.find((x) => x.flag.id === id);
    if (f) r = { ...f.box };
    const t = sc.texts.find((x) => x.item.id === id);
    if (t) r = { ...t.placed.box };
    const w = sc.sch.wires.find((x) => x.id === id);
    if (w) r = { x0: Math.min(w.x1, w.x2), y0: Math.min(w.y1, w.y2), x1: Math.max(w.x1, w.x2), y1: Math.max(w.y1, w.y2) };
    return r;
  }

  /** Zoom so item `id` fills a comfortable part of the view. */
  zoomToItem(id: string): void {
    const r = this.itemRect(id);
    if (!r) return;
    // Show the match with some context around it, not filling the screen.
    const pad = 160;
    this.zoomToRect({ x0: r.x0 - pad, y0: r.y0 - pad, x1: r.x1 + pad, y1: r.y1 + pad });
    this.view = { ...this.view, scale: Math.min(this.view.scale, 2.5) };
    const cx = (r.x0 + r.x1) / 2;
    const cy = (r.y0 + r.y1) / 2;
    this.recenterAt({ x: cx, y: cy });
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

  /** View > Zoom to Selection: fit the selected items, no closer than Zoom to Fit goes. */
  zoomToSelection(): void {
    let r: Rect | null = null;
    for (const id of this.editor.selectedIds()) {
      const b = this.itemRect(id);
      if (b) r = r ? rectUnion(r, b) : b;
    }
    if (!r) return;
    const pad = 48;
    this.autoFit = false;
    this.zoomToRect({ x0: r.x0 - pad, y0: r.y0 - pad, x1: r.x1 + pad, y1: r.y1 + pad });
    if (this.view.scale > FIT_AUTO_CAP) {
      this.view = { ...this.view, scale: FIT_AUTO_CAP };
      this.recenterAt({ x: (r.x0 + r.x1) / 2, y: (r.y0 + r.y1) / 2 });
    }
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
   * than `cap` px per unit (render: FIT_AUTO_CAP keeps text readable).
   */
  zoomFit(pushHistory = true, cap = FIT_AUTO_CAP): void {
    const b = this.scene().bounds;
    if (rectIsEmpty(b) || ![b.x0, b.y0, b.x1, b.y1].every(Number.isFinite)) {
      // Nothing drawn: the whole sheet, but never so small that a first part is a few pixels tall (short tiles).
      const r = this.sheetRect();
      const v = fitScale(r, this.viewport.w, this.viewport.h, { margin: 0.05, cap: FIT_AUTO_CAP, min: FIT_EMPTY_MIN });
      if (!v) return;
      if (pushHistory) this.pushView();
      this.view = v;
      this.repaint();
      return;
    }
    const next = fitScale(b, this.viewport.w, this.viewport.h, { margin: 0.06, cap, min: MIN_SCALE, bottom: FIT_OVERLAY_BOTTOM, overlayW: FIT_OVERLAY_RIGHT });
    if (!next) return;
    const v = this.view;
    const same = Math.abs(v.scale - next.scale) < 1e-6 && Math.abs(v.ox - next.ox) < 0.5 && Math.abs(v.oy - next.oy) < 0.5;
    // Fitting an already-fitted view is a no-op: no duplicate Zoom Back entry.
    if (pushHistory && !same) this.pushView();
    this.view = next;
    this.repaint();
  }

  /**
   * The window is about to be re-tiled around this sheet (a run opens the
   * plot above it): fit the drawing to the new tile once it has its size,
   * as on open, whatever zoom the full-size view had.
   */
  fitToNextTile(): void {
    this.autoFit = true;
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

  async placeNetLabel(name = ""): Promise<void> {
    const r = await dialogs.netLabelDialog({ name, kind: "label" });
    this.focus();
    if (!r) return;
    if (r.kind === "ground") this.editor.startPlaceFlag("0");
    else if (r.kind === "com") this.editor.startPlaceFlag("COM");
    else this.editor.startPlaceFlag(r.name, r.kind === "label" ? undefined : r.kind);
    this.floatAtPointer();
  }

  async placeText(kind: TextItem["kind"]): Promise<void> {
    if (!(await this.settlePendingText())) return;
    const r = await dialogs.textDialog(kind === "directive" ? "SPICE directive" : "Comment", { text: "", kind, size: 2, just: "Left" }, true, this.textAssist());
    this.focus();
    if (r && r.text.trim()) {
      this.editor.startPlaceText(r.text, r.kind, r.size ?? 2, r.just ?? "Left");
      this.floatAtPointer();
    }
  }

  /**
   * Bring what just started floating under the mouse: after a dialog closes
   * the mouse may sit over the sheet without having moved, so the canvas
   * hasn't seen it. Off the canvas, the middle of the view.
   */
  floatAtPointer(): void {
    let sx = this.viewport.w / 2;
    let sy = this.viewport.h / 2;
    const p = lastPointer();
    const r = this.canvas?.getBoundingClientRect();
    if (p && r && p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom) {
      sx = p.x - r.left;
      sy = p.y - r.top;
    }
    this.editor.pointerMove({ world: this.toWorld(sx, sy), screen: { x: sx, y: sy }, button: 0, primary: false, shift: false, alt: false });
  }

  /**
   * A comment or directive still floating would be lost by starting another
   * one: ask whether to place it where it is first, discard it, or keep
   * placing it. False means keep placing (don't open the new dialog).
   */
  async settlePendingText(purpose: "new" | "run" = "new"): Promise<boolean> {
    const pending = this.editor.pendingText();
    if (!pending) return true;
    const what = pending.textKind === "directive" ? "SPICE directive" : "comment";
    const first = pending.text.split("\n")[0];
    const shown = first.length > 60 ? `${first.slice(0, 57)}…` : first;
    const run = purpose === "run";
    const choice = await confirmDialog(
      `Unplaced ${what}`,
      run
        ? `“${shown}” is still waiting to be placed. Place it where it is now and then run the simulation?`
        : `“${shown}” is still waiting to be placed. Place it where it is now before starting a new one?`,
      [
        { key: "keep", label: run ? "Keep placing it (don't run)" : "Keep placing it" },
        { key: "discard", label: run ? "Discard it and run" : "Discard it", danger: true },
        { key: "place", label: run ? "Place it and run" : "Place it here", primary: true },
      ],
      "keep",
    );
    this.focus();
    if (choice === "keep") return false;
    if (choice === "place") this.editor.placePendingText();
    else this.editor.escape();
    return true;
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
  private replaceDirectiveLine(target: TextItem | undefined, line: string | undefined, next: string, opts: SetupOpts = {}): void {
    if (target && line !== undefined) {
      const lines = target.text.split("\n");
      const i = lines.indexOf(line);
      if (i >= 0) lines[i] = next.trim();
      this.commit({ ...this.schematic, texts: this.schematic.texts.map((t) => (t.id === target.id ? { ...t, text: lines.join("\n") } : t)) });
    } else {
      // The new directive floats on this canvas: when run from a plot, bring the schematic to the front first.
      opts.beforePlace?.();
      this.editor.startPlaceText(next.trim(), "directive");
      this.focus();
    }
  }

  /** Configure Analysis: edits the schematic's analysis directive (or `textId`'s), or places a new one. */
  async configureAnalysis(textId?: string, opts: SetupOpts = {}): Promise<void> {
    const existing = textId ? this.schematic.texts.find((t) => t.id === textId) : this.analysisText();
    const line = existing?.text.split("\n").find((l) => ANALYSIS_RE.test(l));
    // Other tabs start from analyses that were commented out earlier.
    const seeds = this.schematic.texts.filter((t) => t.kind === "directive").flatMap((t) => commentedAnalyses(t.text));
    const next = await configureAnalysisDialog(line ?? ".tran 1m", { ...this.dialogContext(), seeds });
    this.focus();
    if (next === null || !next.trim()) return;
    if (existing && line !== undefined) {
      // A different analysis type keeps the old line as a `;` comment.
      const text = replaceAnalysisLine(existing.text, line, next);
      this.commit({ ...this.schematic, texts: this.schematic.texts.map((t) => (t.id === existing.id ? { ...t, text } : t)) });
    } else this.replaceDirectiveLine(existing, line, next, opts);
  }

  /** Add a directive just below the drawing (grid-aligned), as one undo step. */
  addDirective(text: string): void {
    const b = this.scene().bounds;
    const snap = (v: number) => Math.round(v / 16) * 16;
    const empty = rectIsEmpty(b);
    const item: TextItem = { id: newId("t"), x: empty ? 0 : snap(b.x0), y: empty ? 0 : snap(b.y1) + 32, just: "Left", size: 2, kind: "directive", text };
    this.commit({ ...this.schematic, texts: [...this.schematic.texts, item] }, `Add ${text}`);
  }

  /** The `.step` helper: edits `textId`'s `.step` line, or places a new one. */
  async editStep(textId?: string, opts: SetupOpts = {}): Promise<void> {
    const existing = textId ? this.schematic.texts.find((t) => t.id === textId) : undefined;
    const line = existing?.text.split("\n").find((l) => /^\s*\.step\b/i.test(l));
    const next = await stepDialog(line ?? null, this.dialogContext());
    this.focus();
    if (next === null || !next.trim()) return;
    this.replaceDirectiveLine(existing, line, next, opts);
  }

  /** Instance name helper for dialogs. */
  instName(inst: SymbolInstance): string {
    return getAttr(inst.attrs, "InstName") ?? inst.name;
  }
}
