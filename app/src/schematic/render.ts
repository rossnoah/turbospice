/**
 * Canvas2D renderer for a Scene. Draws in world coordinates through the
 * context transform; line widths and marker sizes are derived from the zoom
 * and the pen thickness setting so lines stay crisp (scale with zoom, but
 * never thinner than the pen).
 *
 * Draw order (LTspice-like): grid, drawn shapes, wires, symbol body fills,
 * symbol outlines and attribute text, flags/labels, data labels, text items,
 * junctions (after labels, so a label at a junction never hides the dot),
 * unconnected-pin squares, anchor rings, selection boxes, then the editing
 * overlays.
 */
import type { Point, Shape, SymbolDef } from "../model/schematic";
import { cssVar } from "../styles/theme";
import { GRID } from "../model/schematic";
import { LINE_SPACING, ORIENT_MAT, rectInflate, rectIntersects, rectUnion, emptyRect, type Rect } from "./geometry";
import type { Hit } from "./hit";
import { renderSettings } from "./renderSettings";
import {
  COM_HEAD,
  COM_LEAD,
  GND_DEPTH,
  GND_HALF_W,
  LABEL_GAP,
  PIN_MARK,
  PLACEHOLDER,
  PORT_TIP,
  type FlagGeom,
  type PlacedText,
  type Scene,
  type SymbolGeom,
} from "./scene";
import { baselineOffset, canvasFont, capHeight, unitWidth } from "./text";

export interface ViewTransform {
  /** CSS pixels per schematic unit. */
  scale: number;
  ox: number;
  oy: number;
}

export interface Overlay {
  /** Items drawn as a floating ghost (being placed/moved). */
  ghost: Set<string>;
  hover: Hit | null;
  rubber: Rect | null;
  wirePreview: [Point, Point][];
  drawPreview: Shape | null;
  /** Snapped cursor, shown as a small crosshair in editing modes. */
  cursor: Point | null;
  /** A connection point the cursor is on (wire mode). */
  target: Point | null;
  /** Wires/flags of the probed net(s). */
  probeNet: Set<string>;
  /** Wires/flags of the net under the probe cursor. */
  probeHover: Set<string>;
  /** Wires/flags of nets plotted in the results, in their trace colour (as LTspice). */
  traceNet: Map<string, string>;
  /** Part under the current probe. */
  probePart: string | null;
  /** Differential probe drag, from start to cursor. */
  probeLine: [Point, Point] | null;
  /** The selected item (Properties panel). */
  selected: Set<string>;
}

export interface RenderPrefs {
  grid: boolean;
  unconnPins: boolean;
  anchors: boolean;
  /**
   * The drawing sheet, in world units: drawn as a page on a neutral desk with
   * the grid inside it, when Page View is on. Omitted = the whole canvas is the sheet.
   */
  sheet?: Rect | null;
  /** Colour roles (custom property names without `--`, e.g. `sch-wire`) that override the theme. */
  palette?: Record<string, string>;
  /** Pen thickness override (default: the setting). */
  pen?: number;
}

export const emptyOverlay = (): Overlay => ({
  ghost: new Set(),
  hover: null,
  rubber: null,
  wirePreview: [],
  drawPreview: null,
  cursor: null,
  target: null,
  probeNet: new Set(),
  probeHover: new Set(),
  traceNet: new Map(),
  probePart: null,
  probeLine: null,
  selected: new Set(),
});

export interface Colors {
  bg: string;
  grid: string;
  wire: string;
  junction: string;
  symbol: string;
  fill: string;
  pin: string;
  inst: string;
  value: string;
  attr: string;
  directive: string;
  comment: string;
  label: string;
  flag: string;
  ground: string;
  anchor: string;
  select: string;
  ghost: string;
  rubber: string;
  shape: string;
  probe: string;
  desk: string;
  sheetShadow: string;
  sheetBorder: string;
}

const COLOR_VARS: Record<keyof Colors, string> = {
  bg: "sch-bg",
  grid: "sch-grid",
  wire: "sch-wire",
  junction: "sch-junction",
  symbol: "sch-symbol",
  fill: "sch-fill",
  pin: "sch-pin",
  inst: "sch-inst",
  value: "sch-value",
  attr: "sch-attr",
  directive: "sch-directive",
  comment: "sch-comment",
  label: "sch-label",
  flag: "sch-flag",
  ground: "sch-ground",
  anchor: "sch-anchor",
  select: "sch-select",
  ghost: "sch-ghost",
  rubber: "sch-rubber",
  shape: "sch-shape",
  probe: "sch-probe",
  desk: "sch-desk",
  sheetShadow: "sch-sheet-shadow",
  sheetBorder: "sch-sheet-border",
};

export function schematicColors(palette?: Record<string, string>): Colors {
  const out = {} as Colors;
  for (const k of Object.keys(COLOR_VARS) as (keyof Colors)[]) {
    const v = COLOR_VARS[k];
    out[k] = palette?.[v] ?? cssVar(`--${v}`);
  }
  return out;
}

/**
 * Print palette for image export: white paper, black text, blue wires and
 * navy bodies, so a copied image reads well in documents in any theme.
 */
export const PRINT_PALETTE: Record<string, string> = {
  "sch-bg": "#ffffff",
  "sch-grid": "#b0b0b0",
  "sch-wire": "#0000c8",
  "sch-junction": "#0000c8",
  "sch-symbol": "#000070",
  "sch-fill": "#ffffd8",
  "sch-pin": "#606060",
  "sch-inst": "#000000",
  "sch-value": "#000000",
  "sch-attr": "#000000",
  "sch-directive": "#000000",
  "sch-comment": "#0000c8",
  "sch-label": "#000000",
  "sch-flag": "#000070",
  "sch-ground": "#000070",
  "sch-anchor": "#000000",
  "sch-select": "#d00000",
  "sch-ghost": "#808080",
  "sch-rubber": "rgba(0,0,0,0)",
  "sch-shape": "#000070",
  "sch-probe": "#d00000",
  "sch-desk": "#ffffff",
  "sch-sheet-shadow": "rgba(0,0,0,0)",
  "sch-sheet-border": "#000000",
};

// ---------------------------------------------------------------- colour maths

/** Parse `#rgb`, `#rrggbb`, `#rrggbbaa`, `rgb()` or `rgba()` into 0-255 channels. */
export function parseColor(c: string): [number, number, number, number] | null {
  const s = c.trim();
  let m = /^#([0-9a-f]{3,8})$/i.exec(s);
  if (m) {
    const h = m[1];
    if (h.length === 3 || h.length === 4) {
      const v = [...h].map((d) => parseInt(d + d, 16));
      return [v[0], v[1], v[2], h.length === 4 ? v[3] / 255 : 1];
    }
    if (h.length === 6 || h.length === 8) {
      const v = [0, 2, 4, 6].map((i) => parseInt(h.slice(i, i + 2), 16));
      return [v[0], v[1], v[2], h.length === 8 ? v[3] / 255 : 1];
    }
    return null;
  }
  m = /^rgba?\(([^)]+)\)$/i.exec(s);
  if (m) {
    const p = m[1].split(/[\s,/]+/).filter(Boolean).map(Number);
    if (p.length >= 3 && p.slice(0, 3).every(Number.isFinite)) return [p[0], p[1], p[2], p.length > 3 && Number.isFinite(p[3]) ? p[3] : 1];
  }
  return null;
}

export function toHex(r: number, g: number, b: number): string {
  const h = (n: number) => Math.round(Math.max(0, Math.min(255, n))).toString(16).padStart(2, "0");
  return `#${h(r)}${h(g)}${h(b)}`;
}

/** Mix `a` toward `b` by `t` (0 = a, 1 = b). Unparseable colours return `b`. */
export function mixColor(a: string, b: string, t: number): string {
  const x = parseColor(a);
  const y = parseColor(b);
  if (!x || !y) return b;
  return toHex(x[0] + (y[0] - x[0]) * t, x[1] + (y[1] - x[1]) * t, x[2] + (y[2] - x[2]) * t);
}

// ---------------------------------------------------------------- painter

const DASHES: Record<number, number[]> = {
  1: [10, 6],
  2: [1, 5],
  3: [10, 5, 1, 5],
  4: [10, 5, 1, 5, 1, 5],
};

/** Line width in CSS px for a zoom and pen thickness. */
export function penPixels(scale: number, pen: number): number {
  return pen * Math.min(3.5, Math.max(1, scale * 1.15));
}

class Painter {
  readonly c: Colors;
  /** Hover tint: the select colour mixed into the item's own. */
  private readonly tints = new Map<string, string>();
  /** Line width in world units. */
  readonly lw: number;
  readonly px: number;

  constructor(
    readonly ctx: CanvasRenderingContext2D,
    readonly view: ViewTransform,
    readonly overlay: Overlay,
    palette: Record<string, string> | undefined,
    pen: number,
  ) {
    this.c = schematicColors(palette);
    this.px = 1 / view.scale;
    this.lw = penPixels(view.scale, pen) / view.scale;
  }

  tint(base: string): string {
    let t = this.tints.get(base);
    if (t === undefined) {
      t = mixColor(base, this.c.select, 0.55);
      this.tints.set(base, t);
    }
    return t;
  }

  isHovered(id: string): boolean {
    return this.overlay.hover?.id === id && this.overlay.hover.attrId === undefined;
  }

  /**
   * Colour for an item: ghosts, then selection (select colour), then hover
   * (a tint of its own colour), then probe states.
   */
  colorFor(id: string, base: string): string {
    if (this.overlay.ghost.has(id)) return this.c.ghost;
    if (this.overlay.selected.has(id) || this.overlay.probePart === id || this.overlay.probeHover.has(id)) return this.c.select;
    if (this.overlay.hover?.id === id) return this.tint(base);
    const traced = this.overlay.traceNet.get(id);
    if (traced) return traced;
    if (this.overlay.probeNet.has(id)) return this.c.probe;
    return base;
  }

  line(x1: number, y1: number, x2: number, y2: number): void {
    const ctx = this.ctx;
    ctx.beginPath();
    ctx.moveTo(x1, y1);
    ctx.lineTo(x2, y2);
    ctx.stroke();
  }

  /** Path of a shape (no stroke/fill). */
  shapePath(s: Shape): void {
    const ctx = this.ctx;
    const [x1, y1, x2, y2] = s.pts;
    ctx.beginPath();
    switch (s.type) {
      case "LINE":
        ctx.moveTo(x1, y1);
        ctx.lineTo(x2, y2);
        break;
      case "RECTANGLE":
        ctx.rect(Math.min(x1, x2), Math.min(y1, y2), Math.abs(x2 - x1), Math.abs(y2 - y1));
        break;
      case "CIRCLE":
        ctx.ellipse((x1 + x2) / 2, (y1 + y2) / 2, Math.abs(x2 - x1) / 2, Math.abs(y2 - y1) / 2, 0, 0, Math.PI * 2);
        break;
      case "ARC": {
        const cx = (x1 + x2) / 2;
        const cy = (y1 + y2) / 2;
        const rx = Math.abs(x2 - x1) / 2;
        const ry = Math.abs(y2 - y1) / 2;
        if (rx === 0 || ry === 0) break;
        const [sx, sy, ex, ey] = s.pts.slice(4);
        const a1 = Math.atan2((sy - cy) / ry, (sx - cx) / rx);
        let a2 = Math.atan2((ey - cy) / ry, (ex - cx) / rx);
        if (sx === ex && sy === ey) a2 = a1 - Math.PI * 2;
        // Counter-clockwise on screen (y down) = decreasing angle.
        ctx.ellipse(cx, cy, rx, ry, 0, a1, a2, true);
        break;
      }
    }
  }

  shape(s: Shape): void {
    const ctx = this.ctx;
    const dash = s.style ? DASHES[s.style] : undefined;
    const wide = isWide(s);
    const lw = ctx.lineWidth;
    if (wide) ctx.lineWidth = lw * 2;
    ctx.setLineDash(dash ? dash.map((d) => d * Math.max(1, ctx.lineWidth)) : []);
    this.shapePath(s);
    ctx.stroke();
    ctx.setLineDash([]);
    if (wide) ctx.lineWidth = lw;
  }

  text(t: PlacedText, color: string): void {
    const ctx = this.ctx;
    if (t.em * this.view.scale < 2.5) return;
    ctx.save();
    ctx.translate(t.place.x, t.place.y);
    if (t.place.vertical) ctx.rotate(-Math.PI / 2);
    ctx.font = canvasFont(t.em);
    ctx.fillStyle = color;
    if (t.hidden) ctx.globalAlpha = 0.5;
    ctx.textAlign = t.place.h === "start" ? "left" : t.place.h === "end" ? "right" : "center";
    // Alphabetic baseline placed so the capitals sit centred in each em box.
    ctx.textBaseline = "alphabetic";
    const lines = t.text.split("\n");
    const step = t.em * LINE_SPACING;
    const total = t.em + (lines.length - 1) * step;
    const top = t.place.v === "top" ? 0 : t.place.v === "bottom" ? -total : -total / 2;
    const base = baselineOffset(t.em);
    lines.forEach((l, i) => ctx.fillText(l, 0, top + base + i * step));
    if (t.overbar) {
      // A bar over the measured width, just above the capitals.
      const w = unitWidth(lines[0]) * t.em;
      const x0 = t.place.h === "start" ? 0 : t.place.h === "end" ? -w : -w / 2;
      const y = top + base - capHeight() * t.em - t.em * 0.12;
      ctx.strokeStyle = color;
      ctx.lineWidth = Math.max(this.px, t.em * 0.07);
      ctx.lineCap = "butt";
      ctx.beginPath();
      ctx.moveTo(x0, y);
      ctx.lineTo(x0 + w, y);
      ctx.stroke();
    }
    ctx.restore();
  }

  square(x: number, y: number, half: number, color: string): void {
    this.ctx.fillStyle = color;
    this.ctx.fillRect(x - half, y - half, 2 * half, 2 * half);
  }

  dashedBox(r: Rect, color: string): void {
    const ctx = this.ctx;
    ctx.save();
    ctx.strokeStyle = color;
    ctx.lineWidth = this.px;
    ctx.setLineDash([4 * this.px, 3 * this.px]);
    const b = rectInflate(r, 4 * this.px + 2);
    ctx.strokeRect(b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0);
    ctx.restore();
  }
}

export function isWide(s: Shape): boolean {
  return s.width.toLowerCase() === "wide";
}

function drawGrid(p: Painter, world: Rect): void {
  const { ctx, view } = p;
  let step = GRID;
  while (step * view.scale < 9) step *= 2;
  const size = Math.max(1, Math.min(2, view.scale * 0.12)) / view.scale;
  ctx.fillStyle = p.c.grid;
  const x0 = Math.ceil(world.x0 / step) * step;
  const y0 = Math.ceil(world.y0 / step) * step;
  for (let x = x0; x <= world.x1; x += step) {
    for (let y = y0; y <= world.y1; y += step) ctx.fillRect(x - size / 2, y - size / 2, size, size);
  }
}

function withSymbolTransform(p: Painter, g: SymbolGeom, fn: () => void): void {
  const { ctx } = p;
  ctx.save();
  ctx.translate(g.inst.x, g.inst.y);
  const m = ORIENT_MAT[g.inst.orient];
  ctx.transform(m[0], m[2], m[1], m[3], 0, 0);
  fn();
  ctx.restore();
}

/** First pass: fill the RECTANGLE shapes of symbol bodies (IC and block bodies). */
function fillSymbol(p: Painter, g: SymbolGeom): void {
  if (!g.def || p.overlay.ghost.has(g.inst.id)) return;
  const rects = g.def.shapes.filter((s) => s.type === "RECTANGLE");
  if (!rects.length) return;
  p.ctx.fillStyle = p.c.fill;
  withSymbolTransform(p, g, () => {
    for (const s of rects) {
      p.shapePath(s);
      p.ctx.fill();
    }
  });
}

function drawSymbol(p: Painter, g: SymbolGeom): void {
  const { ctx } = p;
  const id = g.inst.id;
  const body = p.colorFor(id, p.c.symbol);
  ctx.strokeStyle = body;
  ctx.lineWidth = p.lw;
  withSymbolTransform(p, g, () => {
    if (g.def) {
      for (const s of g.def.shapes) p.shape(s);
    } else {
      ctx.setLineDash([6, 4]);
      ctx.strokeStyle = p.colorFor(id, p.c.pin);
      ctx.strokeRect(PLACEHOLDER.x0, PLACEHOLDER.y0, PLACEHOLDER.x1 - PLACEHOLDER.x0, PLACEHOLDER.y1 - PLACEHOLDER.y0);
      ctx.setLineDash([]);
    }
  });
  if (!g.def) {
    // Name of the missing symbol, centered in the placeholder (screen-aligned).
    const cx = (g.body.x0 + g.body.x1) / 2;
    const cy = (g.body.y0 + g.body.y1) / 2;
    const name = g.inst.name.split(/[\\/]+/).pop() ?? g.inst.name;
    p.text(
      { text: g.def === undefined ? "…" : `${name}?`, em: 11, place: { x: cx, y: cy, vertical: false, h: "center", v: "middle" }, box: g.body, role: "symtext" },
      p.colorFor(id, p.c.pin),
    );
  }
  const selected = p.overlay.selected.has(id);
  for (const t of g.texts) {
    const base = t.role === "inst" ? p.c.inst : t.role === "value" ? p.c.value : t.role === "pinname" || t.role === "symtext" ? p.c.symbol : p.c.attr;
    const attrHover = p.overlay.hover?.id === id && p.overlay.hover.attrId !== undefined && p.overlay.hover.attrId === t.attrId;
    const color = p.overlay.ghost.has(id) ? p.c.ghost : selected ? p.c.select : attrHover ? p.tint(base) : p.isHovered(id) ? p.tint(base) : base;
    p.text(t, color);
  }
}

export function symbolDefBounds(def: SymbolDef): Rect {
  const r = { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
  for (const s of def.shapes) {
    r.x0 = Math.min(r.x0, s.pts[0], s.pts[2]);
    r.x1 = Math.max(r.x1, s.pts[0], s.pts[2]);
    r.y0 = Math.min(r.y0, s.pts[1], s.pts[3]);
    r.y1 = Math.max(r.y1, s.pts[1], s.pts[3]);
  }
  return r;
}

/** Symbol editor: a pin is a small square on the connection point, plus its label. */
function drawPin(p: Painter, f: FlagGeom): void {
  const { x, y } = f.flag;
  p.ctx.strokeStyle = p.colorFor(f.flag.id, p.c.flag);
  p.ctx.lineWidth = p.lw;
  p.ctx.strokeRect(x - PIN_MARK, y - PIN_MARK, 2 * PIN_MARK, 2 * PIN_MARK);
  if (f.text) p.text(f.text, p.colorFor(f.flag.id, p.c.symbol));
}

/** Symbol editor: crosshair on the symbol origin (the instance anchor). */
function drawOrigin(p: Painter): void {
  const s = 12;
  p.ctx.strokeStyle = p.c.pin;
  p.ctx.lineWidth = p.px;
  p.ctx.setLineDash([3 * p.px, 3 * p.px]);
  p.line(-s, 0, s, 0);
  p.line(0, -s, 0, s);
  p.ctx.setLineDash([]);
  p.ctx.beginPath();
  p.ctx.arc(0, 0, 4, 0, Math.PI * 2);
  p.ctx.stroke();
}

/**
 * Ground: hollow triangle whose base edge sits on the point, apex along `dir`
 * (down by default). COM: lead along `dir` ending in an open V arrowhead.
 */
export function drawGroundSymbol(ctx: CanvasRenderingContext2D, x: number, y: number, style: "ground" | "com", dir: Point = { x: 0, y: 1 }): void {
  // Local frame: u = along dir, v = perpendicular.
  const at = (u: number, v: number): [number, number] => [x + dir.x * u + dir.y * v, y + dir.y * u - dir.x * v];
  ctx.beginPath();
  if (style === "ground") {
    ctx.moveTo(...at(0, -GND_HALF_W));
    ctx.lineTo(...at(0, GND_HALF_W));
    ctx.lineTo(...at(GND_DEPTH, 0));
    ctx.closePath();
  } else {
    ctx.moveTo(...at(0, 0));
    ctx.lineTo(...at(COM_LEAD, 0));
    ctx.moveTo(...at(COM_LEAD - COM_HEAD, -COM_HEAD));
    ctx.lineTo(...at(COM_LEAD, 0));
    ctx.lineTo(...at(COM_LEAD - COM_HEAD, COM_HEAD));
  }
  ctx.stroke();
}

function drawFlag(p: Painter, f: FlagGeom): void {
  const { ctx } = p;
  const { x, y } = f.flag;
  const id = f.flag.id;
  ctx.lineWidth = p.lw;
  if (f.style === "ground" || f.style === "com") {
    ctx.strokeStyle = p.colorFor(id, p.c.ground);
    drawGroundSymbol(ctx, x, y, f.style, f.dir);
    return;
  }
  if (f.style === "pin") {
    drawPin(p, f);
    return;
  }
  const t = f.text!;
  if (f.style === "port") {
    // IOPIN ports: outlined in the wire colour, text in the label colour.
    ctx.strokeStyle = p.colorFor(id, p.c.wire);
    drawPort(p, f, t.box);
  } else {
    // The anchor square only marks a label that isn't attached to anything.
    if (!f.connected) {
      ctx.strokeStyle = p.colorFor(id, p.c.flag);
      const s = 3;
      ctx.strokeRect(x - s, y - s, 2 * s, 2 * s);
    }
    if (f.flag.name.startsWith("$G_")) {
      ctx.strokeStyle = p.colorFor(id, p.c.label);
      const b = rectInflate(t.box, 3);
      ctx.strokeRect(b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0);
    }
  }
  p.text(t, p.colorFor(id, p.c.label));
}

function drawPort(p: Painter, f: FlagGeom, tb: Rect): void {
  const { x, y } = f.flag;
  const d = f.dir;
  const kind = f.flag.iopin;
  const horizontal = d.x !== 0;
  const extent = d.x > 0 ? tb.x1 - x : d.x < 0 ? x - tb.x0 : d.y > 0 ? tb.y1 - y : y - tb.y0;
  const hh = horizontal ? (tb.y1 - tb.y0) / 2 + 3 : (tb.x1 - tb.x0) / 2 + 5;
  const nearTip = kind === "In" || kind === "BiDir";
  const farTip = kind === "Out" || kind === "BiDir";
  const L = extent + 4 + (farTip ? PORT_TIP : 0);
  const near0 = LABEL_GAP * 0.5;
  const local: [number, number][] = [];
  if (nearTip) local.push([near0, 0], [near0 + PORT_TIP, -hh]);
  else local.push([near0, 0], [near0, -hh]);
  if (farTip) local.push([L - PORT_TIP, -hh], [L, 0], [L - PORT_TIP, hh]);
  else local.push([L, -hh], [L, hh]);
  if (nearTip) local.push([near0 + PORT_TIP, hh]);
  else local.push([near0, hh]);
  const perp = { x: -d.y, y: d.x };
  const ctx = p.ctx;
  ctx.beginPath();
  local.forEach(([s, t], i) => {
    const px = x + d.x * s + perp.x * t;
    const py = y + d.y * s + perp.y * t;
    if (i === 0) ctx.moveTo(px, py);
    else ctx.lineTo(px, py);
  });
  ctx.closePath();
  ctx.stroke();
  p.line(x, y, x + d.x * near0, y + d.y * near0);
}

/** Bounding box of a scene item, for the selection box. */
function itemBox(scene: Scene, id: string): Rect | null {
  const g = scene.symbolById.get(id);
  if (g) return g.body;
  const w = scene.sch.wires.find((x) => x.id === id);
  if (w) return { x0: Math.min(w.x1, w.x2), y0: Math.min(w.y1, w.y2), x1: Math.max(w.x1, w.x2), y1: Math.max(w.y1, w.y2) };
  const f = scene.flags.find((x) => x.flag.id === id);
  if (f) return f.box;
  const t = scene.texts.find((x) => x.item.id === id);
  if (t) return t.placed.box;
  const d = scene.dataflags.find((x) => x.flag.id === id);
  if (d) return d.box;
  const s = scene.sch.shapes.find((x) => x.id === id);
  if (s) {
    const r = emptyRect();
    return rectUnion(r, { x0: Math.min(s.pts[0], s.pts[2]), y0: Math.min(s.pts[1], s.pts[3]), x1: Math.max(s.pts[0], s.pts[2]), y1: Math.max(s.pts[1], s.pts[3]) });
  }
  return null;
}

/** Side of a junction square, in schematic units. */
export const JUNCTION_SIZE = 8;

/** Render the scene into a canvas sized w×h CSS pixels at device ratio dpr. */
export function renderScene(
  ctx: CanvasRenderingContext2D,
  size: { w: number; h: number; dpr: number },
  scene: Scene,
  view: ViewTransform,
  overlay: Overlay,
  prefs: RenderPrefs,
): void {
  const { w, h, dpr } = size;
  const rs = renderSettings.get();
  const p = new Painter(ctx, view, overlay, prefs.palette, prefs.pen ?? rs.penThickness);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  const sheet = rs.pageView ? (prefs.sheet ?? null) : null;
  if (sheet) {
    ctx.fillStyle = p.c.desk;
    ctx.fillRect(0, 0, w, h);
    const sx = sheet.x0 * view.scale + view.ox;
    const sy = sheet.y0 * view.scale + view.oy;
    const sw = (sheet.x1 - sheet.x0) * view.scale;
    const sh = (sheet.y1 - sheet.y0) * view.scale;
    ctx.save();
    ctx.shadowColor = p.c.sheetShadow;
    ctx.shadowBlur = 10;
    ctx.shadowOffsetY = 2;
    ctx.fillStyle = p.c.bg;
    ctx.fillRect(sx, sy, sw, sh);
    ctx.restore();
    ctx.strokeStyle = p.c.sheetBorder;
    ctx.lineWidth = 1;
    ctx.strokeRect(Math.round(sx) + 0.5, Math.round(sy) + 0.5, Math.round(sw) - 1, Math.round(sh) - 1);
  } else {
    ctx.fillStyle = p.c.bg;
    ctx.fillRect(0, 0, w, h);
  }
  ctx.setTransform(dpr * view.scale, 0, 0, dpr * view.scale, dpr * view.ox, dpr * view.oy);
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  const world: Rect = { x0: -view.ox / view.scale, y0: -view.oy / view.scale, x1: (w - view.ox) / view.scale, y1: (h - view.oy) / view.scale };
  const cull = rectInflate(world, 200);
  const gridArea: Rect = sheet
    ? { x0: Math.max(world.x0, sheet.x0), y0: Math.max(world.y0, sheet.y0), x1: Math.min(world.x1, sheet.x1), y1: Math.min(world.y1, sheet.y1) }
    : world;

  if (prefs.grid && gridArea.x1 > gridArea.x0 && gridArea.y1 > gridArea.y0) drawGrid(p, gridArea);
  if (scene.sch.symbol) drawOrigin(p);

  // Annotation graphics underneath everything else.
  ctx.lineWidth = p.lw;
  for (const s of scene.sch.shapes) {
    ctx.strokeStyle = p.colorFor(s.id, scene.sch.symbol ? p.c.symbol : p.c.shape);
    ctx.lineWidth = p.lw;
    p.shape(s);
  }

  for (const wire of scene.sch.wires) {
    const lit = overlay.probeNet.has(wire.id) || overlay.probeHover.has(wire.id);
    ctx.lineWidth = p.lw * (lit ? 2.4 : overlay.traceNet.has(wire.id) ? 1.9 : 1.15);
    ctx.strokeStyle = p.colorFor(wire.id, p.c.wire);
    p.line(wire.x1, wire.y1, wire.x2, wire.y2);
  }
  ctx.lineWidth = p.lw * 1.15;
  for (const b of scene.sch.bustaps) {
    ctx.strokeStyle = p.colorFor(b.id, p.c.wire);
    p.line(b.x1, b.y1, b.x2, b.y2);
  }

  const visible = scene.symbols.filter((g) => rectIntersects(g.texts.length ? rectInflate(g.body, 300) : g.body, cull));
  // Body fills first, so every outline and wire end stays visible and wires behind a body are hidden.
  for (const g of visible) fillSymbol(p, g);
  for (const g of visible) drawSymbol(p, g);

  for (const f of scene.flags) drawFlag(p, f);
  for (const d of scene.dataflags) {
    const color = p.colorFor(d.flag.id, p.c.attr);
    ctx.strokeStyle = color;
    ctx.lineWidth = p.lw;
    const { x, y } = d.flag;
    ctx.beginPath();
    ctx.moveTo(x, y - 4);
    ctx.lineTo(x + 4, y);
    ctx.lineTo(x, y + 4);
    ctx.lineTo(x - 4, y);
    ctx.closePath();
    ctx.stroke();
    p.text(d.text, color);
  }
  for (const t of scene.texts) {
    // Symbol editor: attribute windows in attribute colours, body text like the symbol body.
    const r = t.placed.role;
    const sym = scene.sch.symbol ? (t.item.window === undefined ? p.c.symbol : r === "inst" ? p.c.inst : r === "value" ? p.c.value : p.c.attr) : null;
    p.text(t.placed, p.colorFor(t.item.id, sym ?? (t.item.kind === "directive" ? p.c.directive : p.c.comment)));
  }

  // Junctions after labels: filled squares, sized in schematic units.
  for (const j of scene.conn.junctions) p.square(j.x, j.y, JUNCTION_SIZE / 2, p.c.junction);

  if (prefs.unconnPins) {
    ctx.strokeStyle = p.c.flag;
    ctx.lineWidth = p.lw;
    const s = 4;
    for (const u of scene.conn.unconnectedPins) ctx.strokeRect(u.x - s, u.y - s, 2 * s, 2 * s);
  }
  if (prefs.anchors) {
    const r = Math.max(2, 2.5 / view.scale);
    const anchors: Point[] = [];
    for (const g of scene.symbols) {
      anchors.push(g.inst);
      for (const t of g.texts) if (t.role !== "pinname") anchors.push(t.place);
    }
    for (const t of scene.texts) anchors.push(t.item);
    ctx.strokeStyle = p.c.anchor;
    ctx.lineWidth = 1.2 * p.px;
    for (const a of anchors) {
      ctx.beginPath();
      ctx.arc(a.x, a.y, r, 0, Math.PI * 2);
      ctx.stroke();
    }
  }

  // Selection: its colour (above) plus a dashed box.
  for (const id of overlay.selected) {
    if (overlay.ghost.has(id)) continue;
    const b = itemBox(scene, id);
    if (b) p.dashedBox(b, p.c.select);
  }

  // ---- overlays
  if (overlay.wirePreview.length) {
    ctx.strokeStyle = p.c.ghost;
    ctx.lineWidth = p.lw * 1.15;
    for (const [a, b] of overlay.wirePreview) p.line(a.x, a.y, b.x, b.y);
  }
  if (overlay.drawPreview) {
    ctx.strokeStyle = p.c.ghost;
    ctx.lineWidth = p.lw;
    p.shape(overlay.drawPreview);
  }
  if (overlay.target) {
    ctx.strokeStyle = p.c.select;
    ctx.lineWidth = 1.5 * p.px;
    ctx.beginPath();
    ctx.arc(overlay.target.x, overlay.target.y, 7 * p.px + 3, 0, Math.PI * 2);
    ctx.stroke();
  }
  if (overlay.probeLine) {
    const [a, b] = overlay.probeLine;
    ctx.strokeStyle = p.c.probe;
    ctx.lineWidth = 1.5 * p.px;
    ctx.setLineDash([6 * p.px, 4 * p.px]);
    p.line(a.x, a.y, b.x, b.y);
    ctx.setLineDash([]);
  }
  if (overlay.rubber) {
    const r = overlay.rubber;
    ctx.fillStyle = p.c.rubber;
    ctx.fillRect(r.x0, r.y0, r.x1 - r.x0, r.y1 - r.y0);
    ctx.strokeStyle = p.c.select;
    ctx.lineWidth = p.px;
    ctx.setLineDash([4 * p.px, 3 * p.px]);
    ctx.strokeRect(r.x0, r.y0, r.x1 - r.x0, r.y1 - r.y0);
    ctx.setLineDash([]);
  }
  if (overlay.cursor) {
    const c = overlay.cursor;
    const s = 7 * p.px;
    ctx.strokeStyle = p.c.select;
    ctx.lineWidth = p.px;
    p.line(c.x - s, c.y, c.x + s, c.y);
    p.line(c.x, c.y - s, c.x, c.y + s);
  }
}
