/**
 * Canvas2D renderer for a Scene. Draws in world coordinates through the
 * context transform; line widths and marker sizes are derived from the zoom
 * so lines stay crisp (scale with zoom, but never thinner than ~1 px).
 */
import type { Point, Shape, SymbolDef } from "../model/schematic";
import { cssVar } from "../styles/theme";
import { GRID } from "../model/schematic";
import { LINE_SPACING, ORIENT_MAT, rectInflate, rectIntersects, type Rect } from "./geometry";
import type { Hit } from "./hit";
import { LABEL_GAP, PIN_MARK, PLACEHOLDER, PORT_TIP, type FlagGeom, type PlacedText, type Scene, type SymbolGeom } from "./scene";
import { canvasFont } from "./text";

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
   * the grid inside it. Omitted = the whole canvas is the sheet.
   */
  sheet?: Rect | null;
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
  probePart: null,
  probeLine: null,
  selected: new Set(),
});

interface Colors {
  bg: string;
  grid: string;
  wire: string;
  junction: string;
  symbol: string;
  pin: string;
  inst: string;
  value: string;
  attr: string;
  directive: string;
  comment: string;
  flag: string;
  ground: string;
  select: string;
  ghost: string;
  rubber: string;
  shape: string;
  probe: string;
}

function colors(): Colors {
  return {
    bg: cssVar("--sch-bg"),
    grid: cssVar("--sch-grid"),
    wire: cssVar("--sch-wire"),
    junction: cssVar("--sch-junction"),
    symbol: cssVar("--sch-symbol"),
    pin: cssVar("--sch-pin"),
    inst: cssVar("--sch-inst"),
    value: cssVar("--sch-value"),
    attr: cssVar("--sch-attr"),
    directive: cssVar("--sch-directive"),
    comment: cssVar("--sch-comment"),
    flag: cssVar("--sch-flag"),
    ground: cssVar("--sch-ground"),
    select: cssVar("--sch-select"),
    ghost: cssVar("--sch-ghost"),
    rubber: cssVar("--sch-rubber"),
    shape: cssVar("--sch-shape"),
    probe: cssVar("--sch-probe"),
  };
}

const DASHES: Record<number, number[]> = {
  1: [10, 6],
  2: [1, 5],
  3: [10, 5, 1, 5],
  4: [10, 5, 1, 5, 1, 5],
};

class Painter {
  readonly c: Colors = colors();
  /** Line width in world units. */
  readonly lw: number;
  readonly px: number;

  constructor(
    readonly ctx: CanvasRenderingContext2D,
    readonly view: ViewTransform,
    readonly overlay: Overlay,
  ) {
    this.px = 1 / view.scale;
    this.lw = Math.min(3.5, Math.max(1, view.scale * 1.15)) / view.scale;
  }

  colorFor(id: string, base: string): string {
    if (this.overlay.ghost.has(id)) return this.c.ghost;
    if (this.overlay.hover?.id === id || this.overlay.probePart === id || this.overlay.selected.has(id)) return this.c.select;
    if (this.overlay.probeHover.has(id)) return this.c.select;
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

  shape(s: Shape): void {
    const ctx = this.ctx;
    const [x1, y1, x2, y2] = s.pts;
    const dash = s.style ? DASHES[s.style] : undefined;
    ctx.setLineDash(dash ? dash.map((d) => d * Math.max(1, this.lw)) : []);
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
    ctx.stroke();
    ctx.setLineDash([]);
  }

  text(t: PlacedText, color: string): void {
    const ctx = this.ctx;
    if (t.em * this.view.scale < 2.5) return;
    ctx.save();
    ctx.translate(t.place.x, t.place.y);
    if (t.place.vertical) ctx.rotate(-Math.PI / 2);
    ctx.font = canvasFont(t.em);
    ctx.fillStyle = color;
    ctx.textAlign = t.place.h === "start" ? "left" : t.place.h === "end" ? "right" : "center";
    ctx.textBaseline = "middle";
    const lines = t.text.split("\n");
    const step = t.em * LINE_SPACING;
    const total = t.em + (lines.length - 1) * step;
    const top = t.place.v === "top" ? 0 : t.place.v === "bottom" ? -total : -total / 2;
    lines.forEach((l, i) => ctx.fillText(l, 0, top + t.em / 2 + i * step));
    ctx.restore();
  }

  dot(x: number, y: number, r: number, color: string): void {
    const ctx = this.ctx;
    ctx.fillStyle = color;
    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.fill();
  }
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

function drawSymbol(p: Painter, g: SymbolGeom): void {
  const { ctx } = p;
  const id = g.inst.id;
  const body = p.colorFor(id, p.c.symbol);
  ctx.strokeStyle = body;
  ctx.lineWidth = p.lw;
  ctx.save();
  ctx.translate(g.inst.x, g.inst.y);
  const m = ORIENT_MAT[g.inst.orient];
  ctx.transform(m[0], m[2], m[1], m[3], 0, 0);
  if (g.def) {
    for (const s of g.def.shapes) p.shape(s);
  } else {
    ctx.setLineDash([6, 4]);
    ctx.strokeStyle = p.colorFor(id, p.c.pin);
    ctx.strokeRect(PLACEHOLDER.x0, PLACEHOLDER.y0, PLACEHOLDER.x1 - PLACEHOLDER.x0, PLACEHOLDER.y1 - PLACEHOLDER.y0);
    ctx.setLineDash([]);
  }
  ctx.restore();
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
  for (const t of g.texts) {
    const base = t.role === "inst" ? p.c.inst : t.role === "value" ? p.c.value : t.role === "pinname" || t.role === "symtext" ? p.c.symbol : p.c.attr;
    const hovered = p.overlay.hover?.id === id && p.overlay.hover.attrId !== undefined && p.overlay.hover.attrId === t.attrId;
    p.text(t, hovered ? p.c.select : p.overlay.ghost.has(id) ? p.c.ghost : base);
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

function drawFlag(p: Painter, f: FlagGeom): void {
  const { ctx } = p;
  const { x, y } = f.flag;
  const id = f.flag.id;
  ctx.lineWidth = p.lw;
  if (f.style === "ground" || f.style === "com") {
    ctx.strokeStyle = p.colorFor(id, p.c.ground);
    p.line(x, y, x, y + 8);
    if (f.style === "ground") {
      p.line(x - 16, y + 8, x + 16, y + 8);
      p.line(x - 10, y + 14, x + 10, y + 14);
      p.line(x - 4, y + 20, x + 4, y + 20);
    } else {
      ctx.beginPath();
      ctx.moveTo(x - 12, y + 8);
      ctx.lineTo(x + 12, y + 8);
      ctx.lineTo(x, y + 20);
      ctx.closePath();
      ctx.stroke();
    }
    return;
  }
  if (f.style === "pin") {
    drawPin(p, f);
    return;
  }
  const color = p.colorFor(id, p.c.flag);
  ctx.strokeStyle = color;
  const t = f.text!;
  if (f.style === "port") {
    drawPort(p, f, t.box);
  } else {
    const s = 3;
    ctx.strokeRect(x - s, y - s, 2 * s, 2 * s);
    if (f.flag.name.startsWith("$G_")) {
      const b = rectInflate(t.box, 3);
      ctx.strokeRect(b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0);
    }
  }
  p.text(t, color);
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
  const p = new Painter(ctx, view, overlay);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  const sheet = prefs.sheet ?? null;
  if (sheet) {
    ctx.fillStyle = cssVar("--sch-desk");
    ctx.fillRect(0, 0, w, h);
    const sx = sheet.x0 * view.scale + view.ox;
    const sy = sheet.y0 * view.scale + view.oy;
    const sw = (sheet.x1 - sheet.x0) * view.scale;
    const sh = (sheet.y1 - sheet.y0) * view.scale;
    ctx.save();
    ctx.shadowColor = cssVar("--sch-sheet-shadow");
    ctx.shadowBlur = 10;
    ctx.shadowOffsetY = 2;
    ctx.fillStyle = p.c.bg;
    ctx.fillRect(sx, sy, sw, sh);
    ctx.restore();
    ctx.strokeStyle = cssVar("--sch-sheet-border");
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
    p.shape(s);
  }

  for (const g of scene.symbols) {
    const vis = g.texts.length ? rectInflate(g.body, 300) : g.body;
    if (rectIntersects(vis, cull)) drawSymbol(p, g);
  }

  for (const wire of scene.sch.wires) {
    const lit = overlay.probeNet.has(wire.id) || overlay.probeHover.has(wire.id);
    ctx.lineWidth = p.lw * (lit ? 2.4 : 1.15);
    ctx.strokeStyle = p.colorFor(wire.id, p.c.wire);
    p.line(wire.x1, wire.y1, wire.x2, wire.y2);
  }
  ctx.lineWidth = p.lw * 1.15;
  for (const b of scene.sch.bustaps) {
    ctx.strokeStyle = p.colorFor(b.id, p.c.wire);
    p.line(b.x1, b.y1, b.x2, b.y2);
  }
  const jr = Math.max(3.5, 3 / view.scale);
  for (const j of scene.conn.junctions) p.dot(j.x, j.y, jr, p.c.junction);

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
    for (const a of anchors) {
      ctx.strokeStyle = p.c.select;
      ctx.lineWidth = p.px;
      ctx.beginPath();
      ctx.arc(a.x, a.y, r, 0, Math.PI * 2);
      ctx.stroke();
    }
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
