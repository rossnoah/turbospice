/**
 * The schematic editor's interaction state machine (LTspice verb–noun model):
 * pick a mode (wire, place, move, drag, delete...), then click objects. The
 * mode stays until Escape or a right-click. Pointer events arrive in world
 * coordinates from SchematicView; keyboard input arrives as commands.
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
import { IDENTITY, MIRROR_X, ROT_CW, matMul, rectFromPoints, snapPoint, type Mat, type Rect } from "./geometry";
import { hitTest, isConnectionPoint, itemsInRect, selectionBounds, type Hit } from "./hit";
import {
  addWires,
  applyXform,
  deleteItems,
  duplicateItems,
  newSymbolAttrs,
  selectionOf,
  selectionSize,
  type PinsOf,
  type Selection,
} from "./ops";
import type { NetMap } from "../bridge/engine";
import { probeExpr, probeTargetAt, voltageExpr, type ProbeTarget } from "./probe";
import { emptyOverlay, type Overlay } from "./render";
import { symbolGeom, type Scene } from "./scene";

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
  /** Shift+click on text: comment ↔ directive. */
  toggleTextKind(id: string): void;
  /** Net names while probing is possible (results are shown for this schematic), else null. */
  probeNets(): NetMap | null;
  /** Plot a waveform expression from a probe click. */
  probe(expr: string): void;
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
}

export type PlaceSpec =
  | { kind: "symbol"; name: string; def: SymbolDef | null }
  | { kind: "flag"; name: string; iopin?: IoPinKind }
  | { kind: "dataflag"; expr: string }
  | { kind: "text"; text: string; textKind: TextKind; size: number; just: string };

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
}

/** Pick tolerance and drag threshold, in CSS pixels. */
const HIT_PX = 6;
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
  /** The item last clicked in the default mode (shown in the Properties panel). */
  private selected: Hit | null = null;

  constructor(private readonly host: EditorHost) {}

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
      return s.textKind === "directive" ? "Place directive" : "Place comment";
    }
    if (m.kind === "draw") return `Draw ${m.shape.toLowerCase()}`;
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
    }
    return info;
  }

  /** The selected item, if it still exists in the document. */
  selection(): Hit | null {
    const h = this.selected;
    if (!h) return null;
    const sch = this.host.schematic;
    const lists: Record<string, readonly { id: string }[]> = {
      symbol: sch.symbols,
      wire: sch.wires,
      flag: sch.flags,
      text: sch.texts,
      shape: sch.shapes,
      dataflag: sch.dataflags,
      bustap: sch.bustaps,
    };
    return lists[h.kind]?.some((x) => x.id === h.id) ? h : null;
  }

  /** Select an item (or nothing) for the Properties panel. */
  select(hit: Hit | null): void {
    const cur = this.selected;
    if (cur?.id === hit?.id && cur?.attrId === hit?.attrId) return;
    this.selected = hit ? { kind: hit.kind, id: hit.id } : null;
    this.host.repaint();
    this.host.statusChanged();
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

  /** The schematic to draw: the document, or a live preview while something floats. */
  display(): Schematic {
    const f = this.activeFloat();
    if (!f) return this.host.schematic;
    return this.preview(f);
  }

  private preview(f: Float): Schematic {
    const key = `${f.delta.x},${f.delta.y},${f.mat.join(",")}`;
    if (this.previewCache && this.previewCache.key === key && this.previewCache.source === f.source) return this.previewCache.sch;
    const sch = applyXform(f.source, f.sel, { pivot: f.pivot, mat: f.mat, dx: f.delta.x, dy: f.delta.y }, { stretch: f.stretch, pinsOf: this.host.pinsOf });
    this.previewCache = { key, source: f.source, sch };
    return sch;
  }

  overlay(): Overlay {
    const o = emptyOverlay();
    const f = this.activeFloat();
    if (f) for (const id of f.sel.ids) o.ghost.add(id);
    o.hover = f || this.probeHover ? null : this.hover;
    const sel = this.selection();
    if (sel && !f) o.selected.add(sel.id);
    o.rubber = this.rubber;
    const nets = this.mode.kind === "none" ? this.host.probeNets() : null;
    if (nets) {
      const ids = (net: string) => nets.netItems.get(net) ?? [];
      for (const n of this.probed) for (const id of ids(n)) o.probeNet.add(id);
      const pr = this.press;
      if (pr?.action === "probe" && pr.probe?.kind === "net") {
        for (const id of ids(pr.probe.net)) o.probeHover.add(id);
        if (pr.moved && this.rawCursor) {
          o.probeLine = [snapPoint(pr.world), this.rawCursor];
          if (this.probeEnd?.kind === "net") for (const id of ids(this.probeEnd.net)) o.probeHover.add(id);
        }
      } else if (this.probeHover?.kind === "net") {
        for (const id of ids(this.probeHover.net)) o.probeHover.add(id);
      } else if (this.probeHover?.kind === "part") {
        o.probePart = this.probeHover.symbolId;
      }
    }
    const m = this.mode;
    if (m.kind === "wire" && this.cursor) {
      if (m.start) o.wirePreview = this.wireSegments(m.start, this.cursor, this.primaryHeld);
      if (isConnectionPoint(this.host.scene(), this.cursor)) o.target = this.cursor;
    }
    if (m.kind === "draw" && this.cursor) o.drawPreview = this.drawShape(m.shape, [...m.pts, this.cursor]);
    if (m.kind !== "none" && m.kind !== "place" && this.cursor) o.cursor = this.cursor;
    return o;
  }

  // ------------------------------------------------------------ mode entry (commands)

  private setMode(m: Mode): void {
    this.mode = m;
    this.dragFloat = null;
    this.rubber = null;
    this.press = null;
    this.hover = null;
    this.host.repaint();
    this.host.statusChanged();
  }

  startWire(): void {
    this.setMode({ kind: "wire", start: null, hFirst: null });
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

  startPlaceText(text: string, textKind: TextKind, size = 2, just = "Left"): void {
    this.startPlace({ kind: "text", text, textKind, size, just }, IDENTITY);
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
    } else {
      id = newId("t");
      source.texts = [...doc.texts, { id, x: 0, y: 0, just: spec.just, size: spec.size, kind: spec.textKind, text: spec.text }];
      pivot = { x: 0, y: 0 };
    }
    const float: Float = { source, sel: selectionOf(id), pivot, grab: pivot, mat, stretch: false, delta: { x: 0, y: 0 } };
    this.setMode({ kind: "place", spec, float });
    this.follow(float);
  }

  /** Escape: cancel the in-progress step first, then leave the mode. */
  escape(): void {
    const m = this.mode;
    if (m.kind === "wire" && m.start) {
      m.start = null;
      m.hFirst = null;
      this.host.repaint();
      return;
    }
    if ((m.kind === "move" || m.kind === "drag" || m.kind === "duplicate") && m.float) {
      m.float = null;
      this.host.repaint();
      return;
    }
    if (m.kind === "draw" && m.pts.length) {
      m.pts = [];
      this.host.repaint();
      return;
    }
    if (m.kind === "none" && this.clearProbe()) return;
    if (m.kind === "none" && this.selected) {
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
    if (t.kind === "net") return "voltage";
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
    if (!this.probed.length) return false;
    this.probed = [];
    this.host.repaint();
    return true;
  }

  /** Leave every mode (e.g. after undo). */
  reset(): void {
    this.setMode({ kind: "none" });
  }

  rotate(): boolean {
    return this.transformFloat(ROT_CW);
  }

  mirror(): boolean {
    return this.transformFloat(MIRROR_X);
  }

  private transformFloat(m: Mat): boolean {
    const f = this.activeFloat();
    if (!f) return false;
    f.mat = matMul(m, f.mat);
    this.host.repaint();
    return true;
  }

  // ------------------------------------------------------------ pointer input

  private tol(): number {
    return HIT_PX / this.host.zoomScale();
  }

  private snapFor(p: Point, primary: boolean): Point {
    if (this.mode.kind === "draw" && primary) return { x: Math.round(p.x), y: Math.round(p.y) };
    return snapPoint(p);
  }

  private follow(f: Float): void {
    if (!this.cursor) return;
    f.delta = { x: this.cursor.x - f.grab.x, y: this.cursor.y - f.grab.y };
  }

  pointerDown(e: PointerInput): void {
    this.updateCursor(e);
    const press: Press = { button: e.button, screen: e.screen, last: e.screen, world: e.world, moved: false, action: "none", hit: null };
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
        // Shift+click on text toggles it between comment and SPICE directive.
        if (e.shift && !e.primary && !e.alt) {
          const h = hitTest(scene, e.world, this.tol());
          if (h?.kind === "text") {
            this.host.toggleTextKind(h.id);
            press.action = "none";
            break;
          }
        }
        // With results shown, clicks on wires and parts probe instead of dragging.
        const nets = this.host.probeNets();
        const target = nets ? probeTargetAt(scene, nets, e.world, this.tol()) : null;
        if (target) {
          press.action = "probe";
          press.probe = target;
          break;
        }
        press.hit = hitTest(scene, e.world, this.tol());
        press.action = press.hit ? "dragItem" : "pan";
        break;
      }
      case "wire":
        this.wireClick(m, p, e.primary);
        break;
      case "place":
        this.dropPlace(m);
        break;
      case "move":
      case "drag":
      case "duplicate": {
        if (m.float) {
          this.dropFloat(m);
          break;
        }
        const hit = hitTest(scene, e.world, this.tol());
        if (hit) {
          m.float = this.pick(selectionOf(hit.id), m.kind === "drag", m.kind === "duplicate", p);
          press.action = "carry";
        } else press.action = "rubber";
        break;
      }
      case "delete": {
        const hit = hitTest(scene, e.world, this.tol());
        if (hit) this.host.commit(deleteItems(this.host.schematic, selectionOf(hit.id)));
        else press.action = "rubber";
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
        }
        break;
      }
    }
    this.hover = null;
    this.host.repaint();
  }

  pointerMove(e: PointerInput): void {
    this.updateCursor(e);
    const pr = this.press;
    if (pr) {
      const dx = e.screen.x - pr.last.x;
      const dy = e.screen.y - pr.last.y;
      pr.last = e.screen;
      if (!pr.moved && Math.hypot(e.screen.x - pr.screen.x, e.screen.y - pr.screen.y) > DRAG_PX) {
        pr.moved = true;
        if (pr.action === "dragItem" && pr.hit) this.dragFloat = this.pick(selectionOf(pr.hit.id), true, false, snapPoint(pr.world));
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
    this.hover = hoverable && !f && !pr ? hitTest(this.host.scene(), e.world, this.tol()) : null;
    const nets = m.kind === "none" && !pr ? this.host.probeNets() : null;
    this.probeHover = nets ? probeTargetAt(this.host.scene(), nets, e.world, this.tol()) : null;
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
        if (selectionSize(sel) > 0) {
          if (m.kind === "delete") this.host.commit(deleteItems(this.host.schematic, sel));
          else if (m.kind === "move" || m.kind === "drag" || m.kind === "duplicate") m.float = this.pick(sel, m.kind === "drag", m.kind === "duplicate", this.cursor!);
        }
      }
    } else if (pr.action === "probe" && pr.probe) {
      this.finishProbe(pr.probe, pr.moved, e);
    } else if (pr.action === "pan" && !pr.moved && pr.button === 0 && m.kind === "none") {
      this.select(null);
    } else if (pr.action === "dragItem") {
      if (!pr.moved && pr.hit) this.select(pr.hit);
      if (this.dragFloat) {
        this.follow(this.dragFloat);
        const f = this.dragFloat;
        this.dragFloat = null;
        this.commitFloat(f);
      }
    } else if (pr.action === "carry" && pr.moved && (m.kind === "move" || m.kind === "drag" || m.kind === "duplicate") && m.float) {
      this.dropFloat(m);
    }
    this.host.repaint();
  }

  doubleClick(_e: PointerInput): void {
    const m = this.mode;
    if (m.kind === "wire") {
      m.start = null;
      m.hFirst = null;
      this.host.repaint();
    }
  }

  /** Right click: edit in the default mode, otherwise step out of the mode. */
  contextMenu(e: PointerInput): void {
    this.updateCursor(e);
    if (this.mode.kind !== "none") {
      this.escape();
      return;
    }
    const hit = hitTest(this.host.scene(), e.world, this.tol());
    if (!hit) return;
    if (hit.kind === "symbol") this.host.editSymbol(hit.id, e.primary, hit.attrId);
    else if (hit.kind === "text") this.host.editText(hit.id);
    else if (hit.kind === "flag") this.host.editFlag(hit.id);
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
      this.host.probe(ex);
      return;
    }
    const ex = probeExpr(start, e.alt, nets, this.host.scene());
    if (!ex) return;
    this.probed = start.kind === "net" ? [start.net] : [];
    this.host.probe(ex);
  }

  pointerLeave(): void {
    this.hover = null;
    this.probeHover = null;
    this.host.repaint();
  }

  /** Track modifier state for the wire preview (Ctrl = diagonal). */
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

  private pick(sel: Selection, stretch: boolean, duplicate: boolean, at: Point): Float {
    let source = this.host.schematic;
    if (duplicate) {
      const d = duplicateItems(source, sel);
      source = d.sch;
      sel = d.sel;
    }
    const b = selectionBounds(this.host.sceneOf(source), sel);
    const pivot = b ? snapPoint({ x: (b.x0 + b.x1) / 2, y: (b.y0 + b.y1) / 2 }) : at;
    return { source, sel, pivot, grab: snapPoint(at), mat: IDENTITY, stretch, delta: { x: 0, y: 0 } };
  }

  private commitFloat(f: Float): void {
    const moved = f.delta.x !== 0 || f.delta.y !== 0 || f.mat !== IDENTITY;
    if (!moved && f.source === this.host.schematic) return;
    this.host.commit(this.preview(f));
  }

  private dropFloat(m: { kind: "move" | "drag" | "duplicate"; float: Float | null }): void {
    if (!m.float) return;
    this.commitFloat(m.float);
    m.float = null;
  }

  private dropPlace(m: { kind: "place"; spec: PlaceSpec; float: Float }): void {
    this.host.commit(this.preview(m.float));
    if (m.spec.kind === "text") {
      this.setMode({ kind: "none" });
      return;
    }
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

  private wireClick(m: { kind: "wire"; start: Point | null; hFirst: boolean | null }, p: Point, diagonal: boolean): void {
    if (!m.start) {
      m.start = p;
      m.hFirst = null;
      return;
    }
    if (p.x === m.start.x && p.y === m.start.y) {
      m.start = null;
      return;
    }
    const segs = this.wireSegments(m.start, p, diagonal);
    const endsOnConnection = isConnectionPoint(this.host.scene(), p);
    this.host.commit(addWires(this.host.schematic, segs, this.host.pinsOf));
    m.start = endsOnConnection ? null : p;
    m.hFirst = null;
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
