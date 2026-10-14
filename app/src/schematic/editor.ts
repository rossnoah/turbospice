/**
 * The schematic editor's interaction state machine (verb–noun model):
 * pick a mode (wire, place, move, drag, delete...), then click objects. With
 * "Repeat tools after use" on (the LTspice profiles) the mode stays until
 * Escape or a right-click; otherwise a tool returns to select after one
 * completed action, and Shift held while completing it keeps the tool. Pointer events arrive in world
 * coordinates from SchematicView; keyboard input arrives as commands.
 *
 * The default mode also works noun–verb, Office style: click (Shift+click to
 * add) selects, and Delete, Rotate, Mirror, Move, Stretch, Duplicate and Copy
 * then act on the selection (P0-05).
 */
import {
  newId,
  type IoPinKind,
  type Point,
  type Schematic,
  type Shape,
  type ShapeType,
  type SymbolDef,
  type SymbolInstance,
  type TextKind,
} from "../model/schematic";
import { IDENTITY, MIRROR_X, ROT_CW, matEq, matMul, rectFromPoints, snapPoint, toWorld, type Mat, type Rect } from "./geometry";
import { hitTest, isConnectionPoint, isFreePin, itemsInRect, sameHit, selectionBounds, type Hit } from "./hit";
import {
  addWires,
  applyXform,
  deleteItems,
  duplicateItems,
  newSymbolAttrs,
  normalizeWires,
  selectionOf,
  selectionSize,
  splitAtPins,
  splitWireAt,
  type PinsOf,
  type Selection,
} from "./ops";
import type { NetMap } from "../bridge/engine";
import { netItems } from "./connectivity";
import { pasteFragment, fragmentCenter, type Fragment } from "./clipboard";
import { viewPrefs } from "./prefs";
import { probeExpr, probeTargetAt, voltageExpr, type ProbeTarget } from "./probe";
import { emptyOverlay, type Overlay } from "./render";
import { symbolGeom, type Scene } from "./scene";
import { movedWindow, withWindow } from "./windowOverrides";

export type ModeKind = "none" | "wire" | "place" | "move" | "drag" | "duplicate" | "delete" | "zoomArea" | "draw";

/** A snapshot of the editor mode for the hint bar. */
export interface ModeInfo {
  kind: ModeKind;
  label: string;
  /** Something follows the cursor (rotate/mirror apply). */
  floating: boolean;
  /** A wire or shape has its first point down. */
  started: boolean;
  shape?: ShapeType;
  place?: PlaceSpec["kind"];
  /** Symbol name, flag name, or text kind being placed. */
  placeName?: string;
  /** Number of selected items (default mode). */
  selected?: number;
  /** An attribute's text is floating on its own (Move/Stretch of a WINDOW). */
  attrFloat?: boolean;
  /** What placing the floating text also does ("start the simulation"); Escape cancels that too. */
  placeThen?: string;
  /** The tool stays on after an action (else it returns to select; Shift repeats). */
  repeat?: boolean;
}

/** What the editor needs from its document controller. */
export interface EditorHost {
  readonly schematic: Schematic;
  commit(next: Schematic): void;
  /** Scene of the committed document (cached). */
  scene(): Scene;
  /** Scene of an arbitrary (preview) schematic. */
  sceneOf(s: Schematic): Scene;
  pinsOf: PinsOf;
  /** Loaded symbol definition (for LTspice-style WINDOW overrides on rotate). */
  symbolDef?(name: string): SymbolDef | null | undefined;
  loadSymbol(name: string): Promise<SymbolDef | null>;
  /** CSS pixels per schematic unit. */
  zoomScale(): number;
  panBy(dx: number, dy: number): void;
  zoomToRect(r: Rect): void;
  zoomAt(screen: Point, factor: number): void;
  repaint(): void;
  statusChanged(): void;
  editSymbol(id: string, all: boolean, attrId?: number): void;
  editText(id: string): void;
  editFlag(id: string): void;
  /** Double-click on an attribute's text: edit it in place (P2-20). */
  inlineEditAttr?(id: string, attrId: number): void;
  /** Shift+Alt+click on text: comment ↔ directive. */
  toggleTextKind(id: string): void;
  /** Net names while probing is possible (results are shown for this schematic), else null. */
  probeNets(): NetMap | null;
  /** Colour of each plotted net (result net name, any case), while probing. */
  tracedNets?(): Map<string, string> | null;
  /** Plot a waveform expression from a probe click; `replace` clears the plot first. */
  probe(expr: string, replace?: boolean): void;
}

/** Which probe cursor to show. */
export type ProbeCursor = "voltage" | "current" | "power";

/** A set of items following the cursor (placing, moving, dragging, duplicating). */
interface Float {
  /** Schematic the float applies to (includes not-yet-committed new items). */
  source: Schematic;
  sel: Selection;
  pivot: Point;
  grab: Point;
  mat: Mat;
  stretch: boolean;
  delta: Point;
  /** One attribute window of a symbol floats on its own (P1-12). */
  attr?: { symId: string; attrId: number; flip: boolean };
  /** Leave the mode after the drop (paste). */
  once?: boolean;
}

export type PlaceSpec =
  | { kind: "symbol"; name: string; def: SymbolDef | null }
  | { kind: "flag"; name: string; iopin?: IoPinKind }
  | { kind: "dataflag"; expr: string }
  | { kind: "text"; text: string; textKind: TextKind; size: number; just: string; onPlaced?: () => void; onEnd?: () => void; then?: string }
  | { kind: "bustap" };

type Mode =
  | { kind: "none" }
  | { kind: "wire"; start: Point | null; hFirst: boolean | null }
  | { kind: "place"; spec: PlaceSpec; float: Float }
  | { kind: "move" | "drag" | "duplicate"; float: Float | null }
  | { kind: "delete" }
  | { kind: "zoomArea" }
  | { kind: "draw"; shape: ShapeType; pts: Point[] };

interface Press {
  button: number;
  screen: Point;
  last: Point;
  world: Point;
  moved: boolean;
  shift: boolean;
  action: "pan" | "rubber" | "dragItem" | "carry" | "probe" | "none";
  hit: Hit | null;
  probe?: ProbeTarget;
}

export interface PointerInput {
  world: Point;
  screen: Point;
  button: number;
  /** Primary modifier (Cmd on macOS, Ctrl elsewhere). */
  primary: boolean;
  shift: boolean;
  alt: boolean;
  /** From a finger: a bigger pick tolerance, and a drag pans unless it starts on the selection. */
  touch?: boolean;
}

/** Pick tolerance and drag threshold, in CSS pixels. */
export const HIT_PX = 6;
/** Pick tolerance for a finger. */
export const TOUCH_HIT_PX = 14;
const DRAG_PX = 4;

const MODE_LABELS: Record<ModeKind, string> = {
  none: "Ready",
  wire: "Wire",
  place: "Place",
  move: "Move",
  drag: "Drag",
  duplicate: "Duplicate",
  delete: "Delete",
  zoomArea: "Zoom area",
  draw: "Draw",
};

const LISTS = ["symbols", "wires", "flags", "texts", "shapes", "dataflags", "bustaps"] as const;
const KIND_LIST: Record<Hit["kind"], (typeof LISTS)[number]> = {
  symbol: "symbols",
  wire: "wires",
  flag: "flags",
  text: "texts",
  shape: "shapes",
  dataflag: "dataflags",
  bustap: "bustaps",
};

export class Editor {
  private mode: Mode = { kind: "none" };
  private press: Press | null = null;
  /** Press-and-drag of an item in the default mode. */
  private dragFloat: Float | null = null;
  private cursor: Point | null = null;
  private rawCursor: Point | null = null;
  private primaryHeld = false;
  private hover: Hit | null = null;
  private rubber: Rect | null = null;
  private previewCache: { key: string; source: Schematic; sch: Schematic } | null = null;
  private altHeld = false;
  /** Probe target under the cursor (default mode with results). */
  private probeHover: ProbeTarget | null = null;
  /** Net under the cursor while dragging a differential probe. */
  private probeEnd: ProbeTarget | null = null;
  /** Net(s) of the last probe, highlighted until Escape. */
  private probed: string[] = [];
  /** The expression of the last probe click (a second click on it replaces the plot). */
  private lastProbe: string | null = null;
  /** Reference net for voltage probes (Set as Probe Reference). */
  private probeRef: string | null = null;
  /** Wires and flags of a net highlighted from the context menu, until Escape. */
  private highlighted = new Set<string>();
  /** Selected items (default mode), in click order; the last one is primary. */
  private sel: Hit[] = [];

  /**
   * Whether tools stay on after one action (Settings › Drafting › Repeat
   * tools after use). Shift held while completing an action always keeps it.
   */
  repeatTools: () => boolean = () => true;

  constructor(private readonly host: EditorHost) {}

  /** Stay in the tool after a completed action. */
  private keep(shift: boolean): boolean {
    return shift || this.repeatTools();
  }

  /** A completed action ends the tool unless it repeats; returns true when it ended. */
  private finishAction(shift: boolean, select?: Iterable<string>): boolean {
    if (this.keep(shift)) return false;
    this.setMode({ kind: "none" });
    if (select) this.selectIds(select);
    return true;
  }

  // ------------------------------------------------------------ state queries

  get modeKind(): ModeKind {
    return this.mode.kind;
  }

  modeLabel(): string {
    const m = this.mode;
    if (m.kind === "place") {
      const s = m.spec;
      if (s.kind === "symbol") return `Place ${s.name.split(/[\\/]+/).pop()}`;
      if (s.kind === "flag") return s.name === "0" ? "Place ground" : `Place label ${s.name}`;
      if (s.kind === "dataflag") return "Place .op data label";
      if (s.kind === "bustap") return "Place bus tap";
      return s.textKind === "directive" ? "Place directive" : "Place comment";
    }
    if (m.kind === "draw") return `Draw ${m.shape.toLowerCase()}`;
    if ((m.kind === "move" || m.kind === "drag") && m.float?.attr) return "Move text";
    if (m.kind === "duplicate" && m.float?.once) return "Paste";
    return MODE_LABELS[m.kind];
  }

  cursorPoint(): Point | null {
    return this.cursor;
  }

  /** What the mode is doing right now (for the hint bar). */
  modeInfo(): ModeInfo {
    const m = this.mode;
    const info: ModeInfo = { kind: m.kind, label: this.modeLabel(), floating: this.hasFloat(), started: false };
    if (m.kind === "wire") info.started = !!m.start;
    if (m.kind === "draw") {
      info.started = m.pts.length > 0;
      info.shape = m.shape;
    }
    if (m.kind === "place") {
      info.place = m.spec.kind;
      const sp = m.spec;
      info.placeName = sp.kind === "symbol" || sp.kind === "flag" ? sp.name : sp.kind === "text" ? sp.textKind : undefined;
      if (sp.kind === "text" && sp.then) info.placeThen = sp.then;
    }
    if (m.kind === "none") info.selected = this.selectedHits().length;
    else info.repeat = this.repeatTools();
    if (this.activeFloat()?.attr) info.attrFloat = true;
    return info;
  }

  private exists(h: Hit): boolean {
    const list = this.host.schematic[KIND_LIST[h.kind]] as readonly { id: string }[];
    return list.some((x) => x.id === h.id);
  }

  /** The primary selected item, if it still exists in the document. */
  selection(): Hit | null {
    const hits = this.selectedHits();
    return hits.length ? hits[hits.length - 1] : null;
  }

  /** Every selected item that still exists, in click order. */
  selectedHits(): Hit[] {
    return this.sel.filter((h) => this.exists(h));
  }

  /** Ids of the selected items. */
  selectedIds(): Set<string> {
    return new Set(this.selectedHits().map((h) => h.id));
  }

  hasSelection(): boolean {
    return this.selectedHits().length > 0;
  }

  /** Select an item (or nothing) for the Properties panel. */
  select(hit: Hit | null): void {
    const next = hit ? [{ kind: hit.kind, id: hit.id, ...(hit.attrId !== undefined && hit.part === "attr" ? { attrId: hit.attrId, part: hit.part } : {}) }] : [];
    if (next.length === this.sel.length && next.every((h, i) => sameHit(h, this.sel[i]))) return;
    this.sel = next;
    this.host.repaint();
    this.host.statusChanged();
  }

  /** Shift+click: add an item to the selection, or take it out again. */
  toggleSelect(hit: Hit): void {
    const i = this.sel.findIndex((h) => h.id === hit.id);
    if (i >= 0) this.sel = this.sel.filter((_, k) => k !== i);
    else this.sel = [...this.sel, { kind: hit.kind, id: hit.id }];
    this.host.repaint();
    this.host.statusChanged();
  }

  /** Select a set of items by id (box select, Select All, paste, find). */
  selectIds(ids: Iterable<string>, add = false): void {
    const sch = this.host.schematic;
    const want = new Set(ids);
    const hits: Hit[] = add ? [...this.selectedHits()] : [];
    const have = new Set(hits.map((h) => h.id));
    const kinds: [Hit["kind"], readonly { id: string }[]][] = [
      ["symbol", sch.symbols],
      ["wire", sch.wires],
      ["flag", sch.flags],
      ["text", sch.texts],
      ["shape", sch.shapes],
      ["dataflag", sch.dataflags],
      ["bustap", sch.bustaps],
    ];
    for (const [kind, list] of kinds) for (const x of list) if (want.has(x.id) && !have.has(x.id)) hits.push({ kind, id: x.id });
    this.sel = hits;
    this.host.repaint();
    this.host.statusChanged();
  }

  selectAll(): void {
    const s = this.host.schematic;
    this.selectIds(LISTS.flatMap((k) => (s[k] as readonly { id: string }[]).map((x) => x.id)));
  }

  private selectionSel(): Selection {
    return { ids: this.selectedIds(), wireEnds: new Map() };
  }

  /** The item under the pointer, as a click would hit it. */
  hoverHit(): Hit | null {
    return this.hover;
  }

  /** Item under a world point (context menus). */
  hitAt(world: Point): Hit | null {
    return hitTest(this.host.scene(), world, this.tol());
  }

  /** Something is following the cursor (rotate/mirror apply to it). */
  hasFloat(): boolean {
    return this.activeFloat() !== null;
  }

  private activeFloat(): Float | null {
    const m = this.mode;
    if (m.kind === "place") return m.float;
    if ((m.kind === "move" || m.kind === "drag" || m.kind === "duplicate") && m.float) return m.float;
    return this.dragFloat;
  }

  /** Whether the view should auto-scroll at its edges (something is being carried or drawn). */
  wantsAutoScroll(): boolean {
    const m = this.mode;
    if (this.press?.action === "rubber" || this.press?.action === "carry" || this.dragFloat) return true;
    if (m.kind === "wire") return !!m.start;
    if (m.kind === "draw") return m.pts.length > 0;
    return this.activeFloat() !== null;
  }

  /** The schematic to draw: the document, or a live preview while something floats. */
  display(): Schematic {
    const f = this.activeFloat();
    if (!f) return this.host.schematic;
    return this.preview(f);
  }

  private orthoStretch(): boolean {
    return viewPrefs.get().orthoStretch !== this.primaryHeld;
  }

  private preview(f: Float): Schematic {
    const ortho = f.stretch && this.orthoStretch();
    const key = `${f.delta.x},${f.delta.y},${f.mat.join(",")},${ortho},${f.attr?.flip ?? ""}`;
    if (this.previewCache && this.previewCache.key === key && this.previewCache.source === f.source) return this.previewCache.sch;
    let sch: Schematic;
    if (f.attr) {
      const a = f.attr;
      const def = this.host.symbolDef?.(f.source.symbols.find((s) => s.id === a.symId)?.name ?? "");
      sch = {
        ...f.source,
        symbols: f.source.symbols.map((s) => {
          if (s.id !== a.symId) return s;
          const w = movedWindow(s, def, a.attrId, f.delta, a.flip);
          return w ? withWindow(s, w) : s;
        }),
      };
    } else {
      sch = applyXform(
        f.source,
        f.sel,
        { pivot: f.pivot, mat: f.mat, dx: f.delta.x, dy: f.delta.y },
        { stretch: f.stretch, pinsOf: this.host.pinsOf, defOf: this.host.symbolDef?.bind(this.host), ortho },
      );
    }
    this.previewCache = { key, source: f.source, sch };
    return sch;
  }

  overlay(): Overlay {
    const o = emptyOverlay();
    const f = this.activeFloat();
    if (f && !f.attr) for (const id of f.sel.ids) o.ghost.add(id);
    // Sub-part hits (a pin, a wire end, one attribute's text) are drawn by the
    // hit overlay only, so the whole item doesn't light up.
    const h = this.hover;
    o.hover = f || this.probeHover || !h || (h.part && h.part !== "body") ? null : h;
    if (!f) for (const id of this.selectedIds()) o.selected.add(id);
    o.rubber = this.rubber;
    for (const id of this.highlighted) o.probeNet.add(id);
    const nets = this.mode.kind === "none" ? this.host.probeNets() : null;
    if (nets) {
      const ids = (net: string) => nets.netItems.get(net) ?? [];
      // Plotted nets in their trace colours (G-14).
      const traced = this.host.tracedNets?.();
      if (traced?.size)
        for (const [net, items] of nets.netItems) {
          const c = traced.get(net.toLowerCase());
          if (c) for (const id of items) if (!o.traceNet.has(id)) o.traceNet.set(id, c);
        }
      for (const n of this.probed) for (const id of ids(n)) o.probeNet.add(id);
      const pr = this.press;
      if (pr?.action === "probe" && pr.probe?.kind === "net") {
        for (const id of ids(pr.probe.net)) o.probeHover.add(id);
        if (pr.moved && this.rawCursor) {
          o.probeLine = [snapPoint(pr.world), this.rawCursor];
          if (this.probeEnd?.kind === "net") for (const id of ids(this.probeEnd.net)) o.probeHover.add(id);
        }
      } else if (this.probeHover?.kind === "net") {
        if (this.altHeld && this.probeHover.wireId) o.probeHover.add(this.probeHover.wireId);
        else for (const id of ids(this.probeHover.net)) o.probeHover.add(id);
      } else if (this.probeHover?.kind === "part") {
        o.probePart = this.probeHover.symbolId;
      }
    }
    const m = this.mode;
    if (m.kind === "wire" && this.cursor) {
      if (m.start) o.wirePreview = this.wireSegments(m.start, this.cursor, this.diagonalWires());
      if (isConnectionPoint(this.host.scene(), this.cursor)) o.target = this.cursor;
    }
    if (m.kind === "draw" && this.cursor) o.drawPreview = this.drawShape(m.shape, [...m.pts, this.cursor]);
    if (m.kind !== "none" && m.kind !== "place" && this.cursor) o.cursor = this.cursor;
    return o;
  }

  /** The probe target under the cursor (for the wire-current arrow). */
  probeHoverTarget(): ProbeTarget | null {
    return this.probeHover;
  }

  altIsHeld(): boolean {
    return this.altHeld;
  }

  // ------------------------------------------------------------ mode entry (commands)

  private setMode(m: Mode): void {
    const prev = this.mode;
    this.mode = m;
    // A text placement ends unless the same placement just restarts (undo while placing).
    if (prev.kind === "place" && prev.spec.kind === "text" && !(m.kind === "place" && m.spec === prev.spec)) prev.spec.onEnd?.();
    this.dragFloat = null;
    this.rubber = null;
    this.press = null;
    this.hover = null;
    this.host.repaint();
    this.host.statusChanged();
  }

  startWire(from?: Point): void {
    this.setMode({ kind: "wire", start: from ?? null, hFirst: null });
  }

  startMove(): void {
    this.setMode({ kind: "move", float: null });
  }

  startDrag(): void {
    this.setMode({ kind: "drag", float: null });
  }

  startDuplicate(): void {
    this.setMode({ kind: "duplicate", float: null });
  }

  startDelete(): void {
    this.setMode({ kind: "delete" });
  }

  startZoomArea(): void {
    this.setMode({ kind: "zoomArea" });
  }

  startDraw(shape: ShapeType): void {
    this.setMode({ kind: "draw", shape, pts: [] });
  }

  async startPlaceSymbol(name: string): Promise<boolean> {
    const def = await this.host.loadSymbol(name);
    this.startPlace({ kind: "symbol", name, def }, IDENTITY);
    return def !== null;
  }

  startPlaceFlag(name: string, iopin?: IoPinKind): void {
    this.startPlace({ kind: "flag", name, iopin }, IDENTITY);
  }

  /** `.op` data label; an empty expression shows the voltage of the net it's on. */
  startPlaceDataFlag(expr: string): void {
    this.startPlace({ kind: "dataflag", expr }, IDENTITY);
  }

  /**
   * Float a TEXT for placement. `onPlaced` runs after the click that drops it
   * (not on Escape); `onEnd` whenever the placement ends, placed or not.
   * `then` says what the click also does, for the hint bar ("start the
   * simulation").
   */
  startPlaceText(text: string, textKind: TextKind, size = 2, just = "Left", opts: { onPlaced?: () => void; onEnd?: () => void; then?: string } = {}): void {
    this.startPlace({ kind: "text", text, textKind, size, just, ...opts }, IDENTITY);
  }

  /** The comment or directive waiting to be placed, if one is floating. */
  pendingText(): { text: string; textKind: TextKind } | null {
    const m = this.mode;
    return m.kind === "place" && m.spec.kind === "text" ? { text: m.spec.text, textKind: m.spec.textKind } : null;
  }

  /** Drop the floating comment or directive where it is now (as a click would). */
  placePendingText(): boolean {
    const m = this.mode;
    if (m.kind !== "place" || m.spec.kind !== "text") return false;
    this.dropPlace(m);
    return true;
  }

  /** Bus tap: a short 45° stub from a bus to a wire (Ctrl+R turns it). */
  startPlaceBusTap(): void {
    this.startPlace({ kind: "bustap" }, IDENTITY);
  }

  private startPlace(spec: PlaceSpec, mat: Mat): void {
    const doc = this.host.schematic;
    const source: Schematic = { ...doc };
    let id: string;
    let pivot: Point;
    if (spec.kind === "symbol") {
      const inst: SymbolInstance = { id: newId("s"), name: spec.name, x: 0, y: 0, orient: "R0", windows: [], attrs: newSymbolAttrs(doc, spec.def) };
      source.symbols = [...doc.symbols, inst];
      const g = symbolGeom(inst, spec.def);
      pivot = snapPoint({ x: (g.body.x0 + g.body.x1) / 2, y: (g.body.y0 + g.body.y1) / 2 });
      id = inst.id;
    } else if (spec.kind === "flag") {
      id = newId("f");
      source.flags = [...doc.flags, { id, x: 0, y: 0, name: spec.name, ...(spec.iopin ? { iopin: spec.iopin } : {}) }];
      pivot = { x: 0, y: 0 };
    } else if (spec.kind === "dataflag") {
      id = newId("d");
      source.dataflags = [...doc.dataflags, { id, x: 0, y: 0, expr: spec.expr }];
      pivot = { x: 0, y: 0 };
    } else if (spec.kind === "bustap") {
      id = newId("b");
      source.bustaps = [...doc.bustaps, { id, x1: 0, y1: 0, x2: 16, y2: -16 }];
      pivot = { x: 0, y: 0 };
    } else {
      id = newId("t");
      source.texts = [...doc.texts, { id, x: 0, y: 0, just: spec.just, size: spec.size, kind: spec.textKind, text: spec.text }];
      pivot = { x: 0, y: 0 };
    }
    const float: Float = { source, sel: selectionOf(id), pivot, grab: pivot, mat, stretch: false, delta: { x: 0, y: 0 } };
    this.setMode({ kind: "place", spec, float });
    this.follow(float);
  }

  /** After undo during placement: keep placing the same thing against the restored document (P2-18). */
  resumePlace(): boolean {
    const m = this.mode;
    if (m.kind !== "place") return false;
    this.startPlace(m.spec, m.float.mat);
    return true;
  }

  /** Float a fragment from the clipboard; a click drops it and leaves the mode (P0-06). */
  startPaste(fragment: Fragment): void {
    const { sch, ids } = pasteFragment(this.host.schematic, fragment);
    const c = snapPoint(fragmentCenter(fragment));
    const float: Float = { source: sch, sel: { ids, wireEnds: new Map() }, pivot: c, grab: c, mat: IDENTITY, stretch: false, delta: { x: 0, y: 0 }, once: true };
    this.setMode({ kind: "duplicate", float });
    this.follow(float);
    this.host.repaint();
  }

  /**
   * Float one attribute's text of a part on its own (P1-12). A hidden or
   * missing window is created first (Attribute Window…), so it lands where
   * the next click is.
   */
  startMoveWindow(symId: string, attrId: number, create = false): void {
    const doc = this.host.schematic;
    const inst = doc.symbols.find((s) => s.id === symId);
    if (!inst) return;
    let source = doc;
    let grab = snapPoint(this.cursor ?? { x: inst.x, y: inst.y });
    if (create) {
      const def = this.host.symbolDef?.(inst.name);
      const cur = inst.windows.find((w) => w.id === attrId) ?? def?.windows.find((w) => w.id === attrId);
      const visible = cur && cur.size > 0 && !/^in/i.test(cur.just);
      if (!visible) {
        const fresh = { id: attrId, x: 0, y: 0, just: "Left", size: 2 };
        source = { ...doc, symbols: doc.symbols.map((s) => (s.id === symId ? withWindow(s, fresh) : s)) };
        grab = { x: inst.x, y: inst.y };
      } else {
        const p = toWorld(inst, inst.orient, cur.x, cur.y);
        grab = { x: p.x, y: p.y };
      }
    }
    const float: Float = { source, sel: selectionOf(symId), pivot: grab, grab, mat: IDENTITY, stretch: false, delta: { x: 0, y: 0 }, attr: { symId, attrId, flip: false }, once: true };
    this.setMode({ kind: "move", float });
    this.follow(float);
    this.host.repaint();
  }

  /** Escape: cancel the in-progress step first, then leave the mode. */
  escape(): void {
    const m = this.mode;
    // One-shot tools: Escape (or a right-click) leaves the tool at once.
    if (m.kind !== "none" && !this.repeatTools()) {
      this.setMode({ kind: "none" });
      return;
    }
    if (m.kind === "wire" && m.start) {
      m.start = null;
      m.hFirst = null;
      this.host.repaint();
      return;
    }
    if ((m.kind === "move" || m.kind === "drag" || m.kind === "duplicate") && m.float) {
      if (m.float.once) {
        this.setMode({ kind: "none" });
        return;
      }
      m.float = null;
      this.host.repaint();
      return;
    }
    if (m.kind === "draw" && m.pts.length) {
      m.pts = [];
      this.host.repaint();
      return;
    }
    if (m.kind === "none" && this.dragFloat) {
      this.dragFloat = null;
      this.press = null;
      this.host.repaint();
      return;
    }
    if (m.kind === "none" && this.clearProbe()) return;
    if (m.kind === "none" && this.highlighted.size) {
      this.highlighted = new Set();
      this.host.repaint();
      return;
    }
    if (m.kind === "none" && this.sel.length) {
      this.select(null);
      return;
    }
    this.setMode({ kind: "none" });
  }

  /** The probe cursor to show, if probing. */
  probeCursor(): ProbeCursor | null {
    if (this.mode.kind !== "none") return null;
    const pr = this.press;
    if (pr?.action === "probe") return pr.probe?.kind === "part" ? (this.altHeld ? "power" : "current") : "voltage";
    if (pr) return null;
    const t = this.probeHover;
    if (!t) return null;
    if (t.kind === "net") return this.altHeld && t.wireId ? "current" : "voltage";
    return this.altHeld ? "power" : "current";
  }

  /** Nets highlighted by the last probe (the array is replaced on each probe). */
  probedNets(): readonly string[] {
    return this.probed;
  }

  /** Highlight `nets` as if just probed (a parent's probe carried into a block's sheet). */
  setProbed(nets: readonly string[]): void {
    this.probed = [...nets];
    this.host.repaint();
  }

  /** Forget the probe highlight (Escape in the default mode). */
  clearProbe(): boolean {
    this.lastProbe = null;
    if (!this.probed.length) return false;
    this.probed = [];
    this.host.repaint();
    return true;
  }

  /** Highlight a net (context menu); Escape clears it. */
  highlightNet(ids: Iterable<string>): void {
    this.highlighted = new Set(ids);
    this.host.repaint();
  }

  highlightedNet(): ReadonlySet<string> {
    return this.highlighted;
  }

  /** Voltage probes plot against this net instead of ground (null = ground). */
  setProbeReference(net: string | null): void {
    this.probeRef = net;
    this.host.statusChanged();
    this.host.repaint();
  }

  probeReference(): string | null {
    return this.probeRef;
  }

  /** Leave every mode (e.g. after undo). */
  reset(): void {
    this.setMode({ kind: "none" });
  }

  // ------------------------------------------------------------ verbs

  /** Rotate what floats, else the selection in place. */
  rotate(): boolean {
    const f = this.activeFloat();
    if (f?.attr) {
      f.attr.flip = !f.attr.flip;
      this.host.repaint();
      return true;
    }
    return this.transformFloat(ROT_CW) || this.transformSelection(ROT_CW);
  }

  /** Mirror what floats, else the selection in place. */
  mirror(): boolean {
    if (this.activeFloat()?.attr) return true;
    return this.transformFloat(MIRROR_X) || this.transformSelection(MIRROR_X);
  }

  /** Rotate/Mirror apply: something floats or is selected. */
  canTransform(): boolean {
    return this.hasFloat() || (this.mode.kind === "none" && this.hasSelection());
  }

  private transformFloat(m: Mat): boolean {
    const f = this.activeFloat();
    if (!f) return false;
    f.mat = matMul(m, f.mat);
    this.host.repaint();
    return true;
  }

  /** Rotate or mirror the selection about its centre, as one undo step. */
  private transformSelection(m: Mat): boolean {
    if (this.mode.kind !== "none" || !this.hasSelection()) return false;
    const sel = this.selectionSel();
    const b = selectionBounds(this.host.scene(), sel);
    if (!b) return false;
    const pivot = snapPoint({ x: (b.x0 + b.x1) / 2, y: (b.y0 + b.y1) / 2 });
    const next = applyXform(this.host.schematic, sel, { pivot, mat: m, dx: 0, dy: 0 }, { stretch: false, pinsOf: this.host.pinsOf, defOf: this.host.symbolDef?.bind(this.host) });
    this.host.commit(this.tidy(next, sel, false));
    return true;
  }

  /** Delete the selection as one undo step. */
  deleteSelection(): boolean {
    if (this.mode.kind !== "none" || !this.hasSelection()) return false;
    this.host.commit(deleteItems(this.host.schematic, this.selectionSel()));
    this.sel = [];
    this.host.statusChanged();
    return true;
  }

  /** Put the selection on the cursor in Move, Stretch or Duplicate mode. */
  floatSelection(kind: "move" | "drag" | "duplicate"): boolean {
    if (this.mode.kind !== "none" || !this.hasSelection()) return false;
    const sel = this.selectionSel();
    const at = this.cursor ?? this.selectionCenter(sel);
    const float = this.pick(sel, kind === "drag", kind === "duplicate", at);
    // Keep the items where they are until the pointer moves.
    float.grab = snapPoint(at);
    this.setMode({ kind, float });
    this.follow(float);
    return true;
  }

  private selectionCenter(sel: Selection): Point {
    const b = selectionBounds(this.host.scene(), sel);
    return b ? snapPoint({ x: (b.x0 + b.x1) / 2, y: (b.y0 + b.y1) / 2 }) : { x: 0, y: 0 };
  }

  /** Delete every wire and flag of the net containing `id` (one undo step). */
  deleteNet(id: string): boolean {
    const n = netItems(this.host.schematic, [id]);
    if (!n.wires.size && !n.flags.size) return false;
    this.host.commit(deleteItems(this.host.schematic, { ids: new Set([...n.wires, ...n.flags]), wireEnds: new Map() }));
    this.highlighted = new Set();
    return true;
  }

  // ------------------------------------------------------------ pointer input

  /** The last input came from a finger. */
  private touch = false;

  private tol(): number {
    return (this.touch ? TOUCH_HIT_PX : HIT_PX) / this.host.zoomScale();
  }

  /** A finger drag became a pinch: drop what the press started (nothing is committed). */
  cancelPress(): void {
    const pr = this.press;
    this.press = null;
    this.rubber = null;
    this.dragFloat = null;
    this.probeEnd = null;
    if (pr) this.host.repaint();
  }

  private snapFor(p: Point, primary: boolean): Point {
    if (this.mode.kind === "draw" && primary) return { x: Math.round(p.x), y: Math.round(p.y) };
    if (this.activeFloat()?.attr && primary) return { x: Math.round(p.x), y: Math.round(p.y) };
    return snapPoint(p);
  }

  private follow(f: Float): void {
    if (!this.cursor) return;
    f.delta = { x: this.cursor.x - f.grab.x, y: this.cursor.y - f.grab.y };
  }

  /** Wires are drawn at any angle (orthogonal wires off, or Ctrl held with them on). */
  private diagonalWires(): boolean {
    return viewPrefs.get().orthoWires === this.primaryHeld;
  }

  pointerDown(e: PointerInput): void {
    this.touch = !!e.touch;
    this.updateCursor(e);
    const press: Press = { button: e.button, screen: e.screen, last: e.screen, world: e.world, moved: false, shift: e.shift, action: "none", hit: null };
    this.press = press;
    if (e.button === 1) {
      press.action = "pan";
      return;
    }
    if (e.button !== 0) return;
    const p = this.cursor!;
    const m = this.mode;
    const scene = this.host.scene();
    switch (m.kind) {
      case "none": {
        // Shift+Alt+click on text toggles it between comment and SPICE directive.
        if (e.shift && e.alt && !e.primary) {
          const h = hitTest(scene, e.world, this.tol());
          if (h?.kind === "text") {
            this.host.toggleTextKind(h.id);
            break;
          }
        }
        // With results shown, clicks on wires and parts probe instead of dragging.
        const nets = e.shift ? null : this.host.probeNets();
        const target = nets ? probeTargetAt(scene, nets, e.world, this.tol()) : null;
        if (target) {
          press.action = "probe";
          press.probe = target;
          break;
        }
        press.hit = hitTest(scene, e.world, this.tol());
        // A finger moves only what is already selected; elsewhere it pans (a tap still selects).
        const grab = press.hit && (!e.touch || this.sel.some((h) => h.id === press.hit!.id));
        press.action = grab ? "dragItem" : press.hit || e.touch ? "pan" : e.shift || viewPrefs.get().dragEmpty === "select" ? "rubber" : "pan";
        break;
      }
      case "wire":
        this.wireClick(m, p, e.shift);
        break;
      case "place":
        this.dropPlace(m, e.shift);
        break;
      case "move":
      case "drag":
      case "duplicate": {
        if (m.float) {
          this.dropFloat(m, e.shift);
          break;
        }
        const hit = hitTest(scene, e.world, this.tol());
        if (hit) {
          m.float = this.pickHit(hit, m.kind, p);
          press.action = "carry";
        } else press.action = "rubber";
        break;
      }
      case "delete": {
        const hit = hitTest(scene, e.world, this.tol());
        if (hit) {
          this.host.commit(deleteItems(this.host.schematic, selectionOf(hit.id)));
          if (this.finishAction(e.shift)) return;
        } else press.action = "rubber";
        break;
      }
      case "zoomArea":
        press.action = "rubber";
        break;
      case "draw": {
        m.pts.push(p);
        const need = m.shape === "ARC" ? 4 : 2;
        if (m.pts.length >= need) {
          const shape = this.drawShape(m.shape, m.pts);
          m.pts = [];
          if (shape) this.host.commit({ ...this.host.schematic, shapes: [...this.host.schematic.shapes, shape] });
          if (this.finishAction(e.shift, shape ? [shape.id] : undefined)) return;
        }
        break;
      }
    }
    this.hover = null;
    this.host.repaint();
  }

  pointerMove(e: PointerInput): void {
    this.touch = !!e.touch;
    this.updateCursor(e);
    const pr = this.press;
    if (pr) {
      const dx = e.screen.x - pr.last.x;
      const dy = e.screen.y - pr.last.y;
      pr.last = e.screen;
      if (!pr.moved && Math.hypot(e.screen.x - pr.screen.x, e.screen.y - pr.screen.y) > DRAG_PX) {
        pr.moved = true;
        if (pr.action === "dragItem" && pr.hit) this.dragFloat = this.dragPick(pr.hit, snapPoint(pr.world));
      }
      // A finger dragged off a probe target pans instead.
      if (pr.action === "probe" && e.touch && pr.moved) {
        pr.action = "pan";
        this.probeEnd = null;
      }
      if (pr.action === "pan") this.host.panBy(dx, dy);
      if (pr.action === "rubber" && pr.moved) this.rubber = rectFromPoints(pr.world, e.world);
      if (pr.action === "probe") {
        const nets = this.host.probeNets();
        const t = nets && pr.moved ? probeTargetAt(this.host.scene(), nets, e.world, this.tol()) : null;
        this.probeEnd = t?.kind === "net" ? t : null;
      }
    }
    const f = this.activeFloat();
    if (f) this.follow(f);
    const m = this.mode;
    if (m.kind === "wire" && m.start && this.cursor) {
      const ddx = this.cursor.x - m.start.x;
      const ddy = this.cursor.y - m.start.y;
      if (ddx === 0 && ddy === 0) m.hFirst = null;
      else if (m.hFirst === null) m.hFirst = Math.abs(ddx) >= Math.abs(ddy);
    }
    const hoverable = m.kind === "none" || m.kind === "delete" || ((m.kind === "move" || m.kind === "drag" || m.kind === "duplicate") && !m.float);
    const prevHover = this.hover;
    this.hover = hoverable && !f && !pr ? hitTest(this.host.scene(), e.world, this.tol()) : null;
    const nets = m.kind === "none" && !pr ? this.host.probeNets() : null;
    this.probeHover = nets ? probeTargetAt(this.host.scene(), nets, e.world, this.tol()) : null;
    if (!sameHit(prevHover, this.hover)) this.host.statusChanged();
    this.host.repaint();
  }

  pointerUp(e: PointerInput): void {
    this.updateCursor(e);
    const pr = this.press;
    this.press = null;
    if (!pr) return;
    const m = this.mode;
    if (pr.action === "rubber") {
      const r = this.rubber;
      this.rubber = null;
      if (m.kind === "zoomArea") {
        if (r && pr.moved) this.host.zoomToRect(r);
        else this.host.zoomAt(e.screen, 2);
        this.setMode({ kind: "none" });
        return;
      }
      if (r && pr.moved) {
        const sel = itemsInRect(this.host.scene(), r, m.kind === "drag");
        if (m.kind === "none") this.selectIds(sel.ids, pr.shift);
        else if (selectionSize(sel) > 0) {
          if (m.kind === "delete") {
            this.host.commit(deleteItems(this.host.schematic, sel));
            this.finishAction(pr.shift);
          } else if (m.kind === "move" || m.kind === "drag" || m.kind === "duplicate") m.float = this.pick(sel, m.kind === "drag", m.kind === "duplicate", this.cursor!);
        }
      } else if (m.kind === "none" && !pr.shift) this.select(null);
      else if (m.kind === "delete" || m.kind === "move" || m.kind === "drag" || m.kind === "duplicate") {
        // A click on empty canvas with nothing picked up ends the tool.
        this.setMode({ kind: "none" });
        return;
      }
    } else if (pr.action === "probe" && pr.probe) {
      this.finishProbe(pr.probe, pr.moved, e);
    } else if (pr.action === "pan" && !pr.moved && pr.button === 0 && m.kind === "none") {
      if (pr.hit) this.clickItem(pr.hit, pr.shift);
      else this.select(null);
    } else if (pr.action === "dragItem") {
      if (!pr.moved && pr.hit) this.clickItem(pr.hit, pr.shift);
      if (this.dragFloat) {
        this.follow(this.dragFloat);
        const f = this.dragFloat;
        this.dragFloat = null;
        this.commitFloat(f);
      }
    } else if (pr.action === "carry" && pr.moved && (m.kind === "move" || m.kind === "drag" || m.kind === "duplicate") && m.float) {
      this.dropFloat(m, pr.shift);
    }
    this.host.repaint();
  }

  /** A click (no drag) on an item in the default mode. */
  private clickItem(hit: Hit, shift: boolean): void {
    // Clicking an unconnected pin starts a wire from it (P1-11).
    if (!shift && hit.part === "pin" && hit.point && hit.pin !== undefined && isFreePin(this.host.scene(), hit.id, hit.pin)) {
      this.startWire(hit.point);
      return;
    }
    if (shift) this.toggleSelect(hit);
    else this.select(hit);
  }

  doubleClick(e: PointerInput): void {
    const m = this.mode;
    if (m.kind === "wire") {
      m.start = null;
      m.hFirst = null;
      if (!this.finishAction(e.shift)) this.host.repaint();
      return;
    }
    if (m.kind !== "none") return;
    const hit = hitTest(this.host.scene(), e.world, this.tol());
    if (!hit) return;
    this.editHit(hit, false);
  }

  /** Edit Properties for a hit: attribute text in place, parts in their editor, text and labels in their dialogs. */
  editHit(hit: Hit, all: boolean): void {
    if (hit.kind === "symbol") {
      if (hit.part === "attr" && hit.attrId !== undefined && !all && this.host.inlineEditAttr) this.host.inlineEditAttr(hit.id, hit.attrId);
      else this.host.editSymbol(hit.id, all, hit.part === "attr" ? hit.attrId : undefined);
    } else if (hit.kind === "text") this.host.editText(hit.id);
    else if (hit.kind === "flag") this.host.editFlag(hit.id);
  }

  /** Edit Properties (Enter, F2): the primary selected item. */
  editSelection(all = false): boolean {
    const h = this.selection();
    if (!h || this.mode.kind !== "none") return false;
    if (h.kind === "symbol" && h.part === "attr" && !all) this.host.editSymbol(h.id, false, h.attrId);
    else this.editHit({ ...h, part: h.part === "attr" ? "body" : h.part }, all);
    return true;
  }

  private finishProbe(start: ProbeTarget, moved: boolean, e: PointerInput): void {
    const nets = this.host.probeNets();
    const end = this.probeEnd;
    this.probeEnd = null;
    if (!nets) return;
    if (moved) {
      // Drag from one net to another: differential voltage.
      if (start.kind !== "net" || end?.kind !== "net" || end.net === start.net) return;
      const ex = voltageExpr(start.net, end.net);
      if (!ex) return;
      this.probed = [start.net, end.net];
      this.emitProbe(ex);
      return;
    }
    const ex = probeExpr(start, e.alt, nets, this.host.scene(), this.probeRef);
    if (!ex) return;
    this.probed = start.kind === "net" ? [start.net] : [];
    this.emitProbe(ex);
  }

  /** Plot a probe; clicking the same target again replaces the plot with it alone (P1-17). */
  private emitProbe(ex: string): void {
    const again = this.lastProbe === ex;
    this.lastProbe = ex;
    this.host.probe(ex, again);
  }

  pointerLeave(): void {
    this.hover = null;
    this.probeHover = null;
    this.host.repaint();
    this.host.statusChanged();
  }

  /** Track modifier state for the wire preview (Ctrl = diagonal) and ortho stretch. */
  setPrimaryHeld(held: boolean): void {
    if (held === this.primaryHeld) return;
    this.primaryHeld = held;
    this.host.repaint();
  }

  /** Track Alt for the power-probe cursor. */
  setAltHeld(held: boolean): void {
    if (held === this.altHeld) return;
    this.altHeld = held;
    this.host.repaint();
  }

  private updateCursor(e: PointerInput): void {
    this.primaryHeld = e.primary;
    this.altHeld = e.alt;
    this.rawCursor = e.world;
    const c = this.snapFor(e.world, e.primary);
    if (!this.cursor || c.x !== this.cursor.x || c.y !== this.cursor.y) {
      this.cursor = c;
      this.host.statusChanged();
    }
  }

  get rawCursorPoint(): Point | null {
    return this.rawCursor;
  }

  // ------------------------------------------------------------ actions

  /** Press-drag in the default mode: what floats for a hit. */
  private dragPick(hit: Hit, at: Point): Float {
    if (hit.part === "attr" && hit.attrId !== undefined) return this.attrFloat(hit.id, hit.attrId, at);
    const selected = this.selectedIds();
    if (selected.has(hit.id) && selected.size > 1) return this.pick(this.selectionSel(), true, false, at);
    if (hit.kind === "wire" && (hit.part === "end" || hit.part === "junction") && hit.point) return this.pick(this.pointSelection(hit.point), true, false, at);
    return this.pick(selectionOf(hit.id), true, false, at);
  }

  /** Move/Stretch/Duplicate mode: what a click on `hit` picks up. */
  private pickHit(hit: Hit, kind: "move" | "drag" | "duplicate", at: Point): Float {
    if (kind !== "duplicate" && hit.part === "attr" && hit.attrId !== undefined) return this.attrFloat(hit.id, hit.attrId, at);
    if (kind === "drag" && hit.kind === "wire") {
      // Stretch on a wire end or junction moves the point; along an angled wire it can cut the wire there.
      if ((hit.part === "end" || hit.part === "junction") && hit.point) return this.pick(this.pointSelection(hit.point), true, false, at);
      const w = this.host.schematic.wires.find((x) => x.id === hit.id);
      if (w && viewPrefs.get().cutAngledWires && w.x1 !== w.x2 && w.y1 !== w.y2) {
        const p = snapPoint(at);
        const cut = splitWireAt(this.host.schematic, w.id, p) ?? this.bendWire(w.id, p);
        if (cut) {
          const f = this.pick({ ids: new Set(), wireEnds: new Map([[cut.ids[0], 2], [cut.ids[1], 1]]) }, true, false, at, cut.sch);
          return f;
        }
      }
    }
    return this.pick(selectionOf(hit.id), kind === "drag", kind === "duplicate", at);
  }

  /** Split an angled wire at a point off its line (a new bend there). */
  private bendWire(id: string, p: Point): { sch: Schematic; ids: [string, string] } | null {
    const s = this.host.schematic;
    const w = s.wires.find((x) => x.id === id);
    if (!w || (p.x === w.x1 && p.y === w.y1) || (p.x === w.x2 && p.y === w.y2)) return null;
    const a = { id: w.id, x1: w.x1, y1: w.y1, x2: p.x, y2: p.y };
    const b = { id: newId("w"), x1: p.x, y1: p.y, x2: w.x2, y2: w.y2 };
    return { sch: { ...s, wires: s.wires.flatMap((x) => (x.id === id ? [a, b] : [x])) }, ids: [a.id, b.id] };
  }

  /** Every wire end and flag at a point (dragging a corner or junction). */
  private pointSelection(p: Point): Selection {
    const sch = this.host.schematic;
    const wireEnds = new Map<string, number>();
    for (const w of sch.wires) {
      const bits = (w.x1 === p.x && w.y1 === p.y ? 1 : 0) | (w.x2 === p.x && w.y2 === p.y ? 2 : 0);
      if (bits) wireEnds.set(w.id, bits);
    }
    const ids = new Set(sch.flags.filter((f) => f.x === p.x && f.y === p.y).map((f) => f.id));
    return { ids, wireEnds };
  }

  private attrFloat(symId: string, attrId: number, at: Point): Float {
    const grab = snapPoint(at);
    return { source: this.host.schematic, sel: selectionOf(symId), pivot: grab, grab, mat: IDENTITY, stretch: false, delta: { x: 0, y: 0 }, attr: { symId, attrId, flip: false } };
  }

  private pick(sel: Selection, stretch: boolean, duplicate: boolean, at: Point, from?: Schematic): Float {
    let source = from ?? this.host.schematic;
    if (duplicate) {
      const d = duplicateItems(source, sel);
      source = d.sch;
      sel = d.sel;
    }
    const b = selectionBounds(this.host.sceneOf(source), sel);
    const pivot = b ? snapPoint({ x: (b.x0 + b.x1) / 2, y: (b.y0 + b.y1) / 2 }) : at;
    return { source, sel, pivot, grab: snapPoint(at), mat: IDENTITY, stretch, delta: { x: 0, y: 0 } };
  }

  /** Wire clean-up after an edit: split wires at the moved parts' pins and tidy overlaps (P2-16, P2-19). */
  private tidy(next: Schematic, sel: Selection, stretch: boolean): Schematic {
    const prefs = viewPrefs.get();
    const syms = next.symbols.filter((s) => sel.ids.has(s.id)).map((s) => s.id);
    let out = syms.length ? splitAtPins(next, syms, this.host.pinsOf, { allowPinShorts: prefs.allowPinShorts }) : next;
    if (stretch || syms.length || sel.wireEnds.size) out = normalizeWires(out);
    return out;
  }

  private commitFloat(f: Float): void {
    const moved = f.delta.x !== 0 || f.delta.y !== 0 || !matEq(f.mat, IDENTITY) || !!f.attr?.flip;
    if (!moved && f.source === this.host.schematic) return;
    const next = this.preview(f);
    this.host.commit(f.attr ? next : this.tidy(next, f.sel, f.stretch));
  }

  private dropFloat(m: { kind: "move" | "drag" | "duplicate"; float: Float | null }, shift = false): void {
    const f = m.float;
    if (!f) return;
    this.commitFloat(f);
    m.float = null;
    if (f.once || !this.keep(shift)) {
      this.setMode({ kind: "none" });
      if (!f.attr) this.selectIds(f.sel.ids);
    }
  }

  private dropPlace(m: { kind: "place"; spec: PlaceSpec; float: Float }, shift = false): void {
    this.host.commit(this.tidy(this.preview(m.float), m.float.sel, false));
    if (m.spec.kind === "text") {
      this.setMode({ kind: "none" });
      m.spec.onPlaced?.();
      return;
    }
    if (this.finishAction(shift, m.float.sel.ids)) return;
    this.startPlace(m.spec, m.float.mat);
  }

  wireSegments(a: Point, b: Point, diagonal: boolean): [Point, Point][] {
    if (a.x === b.x && a.y === b.y) return [];
    if (diagonal || a.x === b.x || a.y === b.y) return [[a, b]];
    const m = this.mode;
    const hFirst = m.kind === "wire" && m.hFirst !== null ? m.hFirst : Math.abs(b.x - a.x) >= Math.abs(b.y - a.y);
    const corner = hFirst ? { x: b.x, y: a.y } : { x: a.x, y: b.y };
    return [
      [a, corner],
      [corner, b],
    ];
  }

  private wireClick(m: { kind: "wire"; start: Point | null; hFirst: boolean | null }, p: Point, shift = false): void {
    if (!m.start) {
      m.start = p;
      m.hFirst = null;
      return;
    }
    if (p.x === m.start.x && p.y === m.start.y) {
      m.start = null;
      this.finishAction(shift);
      return;
    }
    const segs = this.wireSegments(m.start, p, this.diagonalWires());
    const endsOnConnection = isConnectionPoint(this.host.scene(), p);
    this.host.commit(addWires(this.host.schematic, segs, this.host.pinsOf, { allowPinShorts: viewPrefs.get().allowPinShorts }));
    m.start = endsOnConnection ? null : p;
    m.hFirst = null;
    // A wire ending on a pin or another wire is finished.
    if (endsOnConnection) this.finishAction(shift);
  }

  private drawShape(type: ShapeType, pts: Point[]): Shape | null {
    if (pts.length < 2) return null;
    const [a, b] = pts;
    if (type !== "ARC") return { id: newId("g"), type, width: "Normal", pts: [a.x, a.y, b.x, b.y] };
    const r = rectFromPoints(a, b);
    const cx = (r.x0 + r.x1) / 2;
    const s = pts[2] ?? { x: r.x1, y: (r.y0 + r.y1) / 2 };
    const e = pts[3] ?? { x: cx, y: r.y0 };
    return { id: newId("g"), type, width: "Normal", pts: [a.x, a.y, b.x, b.y, s.x, s.y, e.x, e.y] };
  }
}
