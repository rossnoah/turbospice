/**
 * SymbolController: one `.asy` open in the symbol editor.
 *
 * The symbol editor is the schematic editor in "symbol mode": the `.asy` is
 * mapped onto the schematic editing model (model/interop.ts
 * `symbolDocFromRust`) with `Schematic.symbol` set, so the same canvas,
 * editor state machine, hit testing, ops and undo history do the editing.
 * The scene/renderer draw flags as pins and texts with `window` as attribute
 * windows when `symbol` is set. This class adds the symbol-specific dialogs
 * and turns placed flags/texts into pins/windows (symbolOps.ts).
 */
import { basename, dirname } from "../bridge";
import { isShippedLibrary, readSymbolDoc, saveSymbolDoc } from "../bridge/engine";
import type { FileFilter } from "../bridge/types";
import type { NetMap } from "../bridge/engine";
import type { Context } from "../commands/registry";
import { emptySymbolDoc, symbolDocFromRust, symbolToRust } from "../model/interop";
import type { Point, Schematic, Shape } from "../model/schematic";
import type { PointerInput } from "../schematic/editor";
import { hitTest } from "../schematic/hit";
import { SchematicController } from "../schematic/controller";
import { setSymbolClipboard, symbolClipboard, type Fragment } from "../schematic/clipboard";
import { attrName, windowLabel } from "../schematic/scene";
import { notify } from "../ui/toast";
import type { DocKind } from "../workspace/types";
import { workspace } from "../workspace/workspace";
import type { ModeHint } from "../schematic/modeHint";
import { symbolModeHint } from "./symbolHints";
import { attributesDialog, bodyTextDialog, lineStyleDialog, pinDialog, pinTableDialog, windowEditDialog, windowPickDialog, type LineStyle } from "./dialogs";
import { maxPinOrder, normalizeSymbolDoc, reorderPins, setSymbolAttr, setSymbolAttrs, updatePin, type PendingPin, type PendingWindow } from "./symbolOps";

let symbolDraftSeq = 0;

export class SymbolController extends SchematicController {
  readonly kind: DocKind = "symbol";
  readonly context: Context = "symbol";
  private readonly symbolDraftName: string;
  private pendingPin: PendingPin | null = null;
  private pendingWindow: PendingWindow | null = null;
  /** Line style for shapes drawn next (Draw › Line Style). */
  lineStyle: LineStyle = { style: 0, width: "Normal" };

  constructor(path: string | null, sch: Schematic) {
    super(path, sch.symbol ? sch : { ...sch, symbol: emptySymbolDoc().symbol });
    symbolDraftSeq += path ? 0 : 1;
    this.symbolDraftName = `Symbol${symbolDraftSeq}.asy`;
  }

  /**
   * Right-click on empty space in the default mode opens the symbol editor's
   * menu; on an item it still edits that item, and in any other mode it
   * leaves the mode.
   */
  override contextMenuAt(e: PointerInput, client: Point, forceMenu = false): void {
    if (this.editor.modeKind !== "none" || hitTest(this.scene(), e.world, 6 / this.zoomScale())) {
      super.contextMenuAt(e, client, forceMenu);
      return;
    }
    void import("./symbolMenu").then((m) => m.showSymbolMenu(this, client.x, client.y));
  }

  static async open(path: string): Promise<SymbolController> {
    const sch = symbolDocFromRust(await readSymbolDoc(path));
    if (sch.file?.diagnostics.length) console.warn(`${path}:\n${sch.file.diagnostics.join("\n")}`);
    return new SymbolController(path, sch);
  }

  static createNew(): SymbolController {
    return new SymbolController(null, emptySymbolDoc());
  }

  // ------------------------------------------------------------ DocController

  title(): string {
    return this.path ? basename(this.path) : this.symbolDraftName;
  }

  saveFilters(): FileFilter[] {
    return [{ name: "LTspice symbol", extensions: ["asy"] }];
  }

  override isShippedLibraryFile(): Promise<boolean> {
    return isShippedLibrary(this.path);
  }

  async save(path: string): Promise<void> {
    await saveSymbolDoc(path, symbolToRust(this.schematic));
    this.path = path;
    this.history.markSaved();
    this.changed.emit();
    // Open schematics may use this symbol: reload their symbol caches.
    for (const d of workspace.allDocs()) if (d instanceof SchematicController && !(d instanceof SymbolController)) d.symbols.invalidate();
  }

  // ------------------------------------------------------------ clipboard

  /** Symbols copy to their own clipboard (pins and windows don't paste into schematics). */
  protected override putClipboard(f: Fragment): void {
    setSymbolClipboard(f);
  }

  protected override takeClipboard(): Fragment | null {
    return symbolClipboard.get()?.fragment ?? null;
  }

  /** The sheet this symbol stands for (`<name>.asc` next to it), for Hierarchy > Open Schematic. */
  sheetPath(): string | null {
    return this.path ? `${dirname(this.path)}/${basename(this.path).replace(/\.asy$/i, "")}.asc` : null;
  }

  // ------------------------------------------------------------ model

  commit(next: Schematic): void {
    const r = normalizeSymbolDoc(this.schematic, next, this.pendingPin, this.pendingWindow);
    if (r.usedWindow) this.pendingWindow = null;
    super.commit(this.editor.modeKind === "draw" ? applyLineStyle(this.schematic, r.sch, this.lineStyle) : r.sch);
  }

  /** Draw › Line Style: for the selected shape (if any) and the shapes drawn next. */
  async chooseLineStyle(): Promise<void> {
    const sel = this.editor.selection();
    const shape = sel?.kind === "shape" ? this.schematic.shapes.find((s) => s.id === sel.id) : undefined;
    const r = await lineStyleDialog(shape ? { style: shape.style ?? 0, width: shape.width } : this.lineStyle);
    this.focus();
    if (!r) return;
    this.lineStyle = r;
    if (shape) this.commit({ ...this.schematic, shapes: this.schematic.shapes.map((s) => (s.id === shape.id ? withStyle(s, r) : s)) });
  }

  /** Mode-bar text for the symbol editor (used by the canvas chrome instead of the schematic's). */
  modeHintOverride(key: (command: string) => string): ModeHint {
    return symbolModeHint(this.editor.modeInfo(), key, this.pendingWindow !== null);
  }

  /** Symbols aren't circuits: no probing. */
  probeNets(): NetMap | null {
    return null;
  }

  // ------------------------------------------------------------ editor host (right-click edits)

  editSymbol(): void {}

  toggleTextKind(): void {}

  editFlag(id: string): void {
    void this.editPin(id);
  }

  editText(id: string): void {
    const t = this.schematic.texts.find((x) => x.id === id);
    if (!t) return;
    if (t.window !== undefined) void this.editWindow(id);
    else void this.editBodyText(id);
  }

  private async editPin(id: string): Promise<void> {
    const f = this.schematic.flags.find((x) => x.id === id);
    if (!f) return;
    const pin = f.pin ?? { just: "LEFT", offset: 8, order: maxPinOrder(this.schematic) + 1 };
    const r = await pinDialog({ name: f.name, order: pin.order, just: pin.just, offset: pin.offset });
    this.focus();
    if (!r) return;
    this.commit(updatePin(this.schematic, id, r.name, { just: r.just, offset: r.offset, order: r.order }));
  }

  private async editBodyText(id: string): Promise<void> {
    const t = this.schematic.texts.find((x) => x.id === id);
    if (!t) return;
    const r = await bodyTextDialog({ text: t.text, just: t.just, size: t.size });
    this.focus();
    if (!r) return;
    const sch = this.schematic;
    if (!r.text.trim()) {
      this.commit({ ...sch, texts: sch.texts.filter((x) => x.id !== id) });
      return;
    }
    this.commit({ ...sch, texts: sch.texts.map((x) => (x.id === id ? { ...x, text: r.text, just: r.just, size: r.size } : x)) });
  }

  private async editWindow(id: string): Promise<void> {
    const t = this.schematic.texts.find((x) => x.id === id);
    if (!t || t.window === undefined) return;
    const key = attrName(t.window) ?? `Attribute ${t.window}`;
    const value = this.schematic.symbol?.attrs.findLast((a) => a.key.toLowerCase() === key.toLowerCase())?.value ?? "";
    const r = await windowEditDialog(key, { value, just: t.just, size: t.size });
    this.focus();
    if (!r) return;
    let sch = this.schematic;
    if (r.value !== value && attrName(t.window)) sch = setSymbolAttr(sch, key, r.value);
    if (r.remove) sch = { ...sch, texts: sch.texts.filter((x) => x.id !== id) };
    else if (r.just !== t.just || r.size !== t.size) sch = { ...sch, texts: sch.texts.map((x) => (x.id === id ? { ...x, just: r.just, size: r.size } : x)) };
    if (sch !== this.schematic) this.commit(sch);
  }

  // ------------------------------------------------------------ commands

  /** Edit > Add Pin/Port: set the pin up, then place it (repeatedly, until Escape). */
  async addPin(): Promise<void> {
    const order = maxPinOrder(this.schematic) + 1;
    const r = await pinDialog({ name: "", order, just: this.pendingPin?.just ?? "LEFT", offset: this.pendingPin?.offset ?? 8 }, "New pin");
    this.focus();
    if (!r) return;
    this.pendingPin = { just: r.just, offset: r.offset, order: r.order };
    this.editor.startPlaceFlag(r.name);
  }

  /** Draw > Text: body text with no electrical meaning. */
  async addText(): Promise<void> {
    const r = await bodyTextDialog({ text: "", just: "Left", size: 2 });
    this.focus();
    if (!r || !r.text.trim()) return;
    this.pendingWindow = null;
    this.editor.startPlaceText(r.text, "comment", r.size, r.just);
  }

  /** Edit > Attributes > Edit Attributes. */
  async editAttributes(): Promise<void> {
    const info = this.schematic.symbol;
    if (!info) return;
    const pins = [...this.schematic.flags].filter((f) => f.pin).sort((a, b) => a.pin!.order - b.pin!.order).map((f) => f.name);
    const r = await attributesDialog(
      { type: info.type, attrs: info.attrs.map((a) => ({ key: a.key, value: a.value })) },
      { pins, dir: this.path ? dirname(this.path) : null, name: this.path ? basename(this.path).replace(/\.asy$/i, "") : undefined },
    );
    this.focus();
    if (!r) return;
    const next = setSymbolAttrs(this.schematic, r.type, r.attrs);
    if (JSON.stringify(next.symbol) !== JSON.stringify(info)) this.commit(next);
  }

  /** Edit > Attributes > Attribute Window: choose an attribute and place where it shows. */
  async addAttributeWindow(): Promise<void> {
    const taken = new Set(this.schematic.texts.filter((t) => t.window !== undefined).map((t) => t.window!));
    const id = await windowPickDialog(taken);
    this.focus();
    if (id === null) return;
    const label = windowLabel(id, this.schematic);
    this.pendingWindow = { id, label };
    this.editor.startPlaceText(label, "comment", 2, "Left");
  }

  /** View > Pin Table: reorder pins (rewrites SpiceOrder). */
  async editPinOrder(): Promise<void> {
    const pins = [...this.schematic.flags].sort((a, b) => (a.pin?.order ?? 0) - (b.pin?.order ?? 0));
    if (!pins.length) {
      notify("This symbol has no pins yet.", "info");
      return;
    }
    const ids = await pinTableDialog(pins.map((f) => ({ id: f.id, name: f.name, x: f.x, y: f.y })));
    this.focus();
    if (!ids) return;
    const next = reorderPins(this.schematic, ids);
    if (next.flags.some((f, i) => f !== this.schematic.flags[i])) this.commit(next);
  }
}

function withStyle(s: Shape, ls: LineStyle): Shape {
  const style = ls.style || undefined;
  if ((s.style ?? undefined) === style && s.width === ls.width) return s;
  return { ...s, width: ls.width, style };
}

/** Give shapes that `next` adds (drawn just now) the current line style. */
export function applyLineStyle(prev: Schematic, next: Schematic, ls: LineStyle): Schematic {
  if (!ls.style && ls.width === "Normal") return next;
  if (next.shapes === prev.shapes) return next;
  const old = new Set(prev.shapes.map((s) => s.id));
  let changed = false;
  const shapes = next.shapes.map((s) => {
    if (old.has(s.id)) return s;
    const t = withStyle(s, ls);
    changed ||= t !== s;
    return t;
  });
  return changed ? { ...next, shapes } : next;
}
