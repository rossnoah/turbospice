/**
 * Off-screen schematic images: the full drawing extent rendered at a chosen
 * scale to SVG (a recording 2D context that turns the same draw calls into
 * vector elements) or PNG (that SVG rasterised by raster.wasm, so no canvas
 * readback). Feeds Copy Image, Export PNG/SVG and the print pipeline. The
 * on-screen renderer (`renderScene`) does all drawing, so images always match
 * the canvas.
 */
import { basename, bridge } from "../bridge";
import { svgToPng } from "../raster/raster";
import { notify } from "../ui/toast";
import { emptyRect, rectInflate, rectIsEmpty, rectUnion, type Rect } from "./geometry";
import { emptyOverlay, PRINT_PALETTE, renderScene, schematicColors } from "./render";
import type { RenderCommandHost } from "./renderSettings";
import type { Scene } from "./scene";
import { unitWidth } from "./text";

export interface ImageOptions {
  /** Output pixels per schematic unit (2 = "2x"). */
  scale?: number;
  /** `print`: white paper, black text (default). `theme`: the current canvas colours. */
  palette?: "print" | "theme";
  format?: "png" | "svg";
  /** Blank border around the drawing, in output pixels. */
  margin?: number;
  grid?: boolean;
}

/** Anything with a scene: a SchematicController, or a Scene itself. */
export type SceneSource = Scene | { scene(): Scene };

function sceneOf(src: SceneSource): Scene {
  return "sch" in src ? src : src.scene();
}

/** Everything drawn, in world units. */
export function drawingExtent(scene: Scene): Rect {
  const r = emptyRect();
  rectUnion(r, scene.bounds);
  return rectIsEmpty(r) ? { x0: 0, y0: 0, x1: 64, y1: 64 } : r;
}

/** Largest canvas side browsers reliably allocate. */
const MAX_SIDE = 16000;

export interface ImageLayout {
  w: number;
  h: number;
  scale: number;
  ox: number;
  oy: number;
}

/** Image size and view transform for the full extent at `scale` (shrunk to fit MAX_SIDE). */
export function imageLayout(scene: Scene, scale: number, margin: number): ImageLayout {
  const ext = drawingExtent(scene);
  const ew = ext.x1 - ext.x0;
  const eh = ext.y1 - ext.y0;
  let s = scale;
  const longest = Math.max(ew, eh) * s + 2 * margin;
  if (longest > MAX_SIDE) s = (MAX_SIDE - 2 * margin) / Math.max(ew, eh);
  const w = Math.ceil(ew * s + 2 * margin);
  const h = Math.ceil(eh * s + 2 * margin);
  return { w, h, scale: s, ox: margin - ext.x0 * s, oy: margin - ext.y0 * s };
}

function draw(ctx: CanvasRenderingContext2D, scene: Scene, l: ImageLayout, o: ImageOptions): void {
  renderScene(ctx, { w: l.w, h: l.h, dpr: 1 }, scene, { scale: l.scale, ox: l.ox, oy: l.oy }, emptyOverlay(), {
    grid: o.grid ?? false,
    unconnPins: false,
    anchors: false,
    sheet: null,
    palette: (o.palette ?? "print") === "print" ? PRINT_PALETTE : undefined,
  });
}

/**
 * Render the whole schematic off-screen. PNG → Blob (the SVG rasterised by
 * raster.wasm, or a canvas without it); SVG → Blob of `image/svg+xml`.
 */
export async function renderSchematicImage(src: SceneSource, opts: ImageOptions = {}): Promise<Blob> {
  const o = { scale: 2, margin: 24, format: "png" as const, ...opts };
  const scene = sceneOf(src);
  if (o.format === "svg") return new Blob([renderSchematicSvg(scene, o)], { type: "image/svg+xml" });
  // The SVG at the output scale, so geometry and margins match the canvas path.
  const png = await svgToPng(renderSchematicSvg(scene, o));
  if (png) return new Blob([png], { type: "image/png" });
  const l = imageLayout(scene, o.scale, o.margin);
  const canvas = document.createElement("canvas");
  canvas.width = l.w;
  canvas.height = l.h;
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("no 2D canvas available");
  draw(ctx, scene, l, o);
  return new Promise((resolve, reject) => canvas.toBlob((b) => (b ? resolve(b) : reject(new Error("PNG encoding failed"))), "image/png"));
}

/** The SVG document text for a schematic. */
export function renderSchematicSvg(src: SceneSource, opts: ImageOptions = {}): string {
  const o = { scale: 1, margin: 24, ...opts };
  const scene = sceneOf(src);
  const l = imageLayout(scene, o.scale, o.margin);
  const svg = new SvgContext(l.w, l.h);
  draw(svg as unknown as CanvasRenderingContext2D, scene, l, o);
  const bg = (o.palette ?? "print") === "print" ? PRINT_PALETTE["sch-bg"] : schematicColors()["bg"];
  return svg.toString(bg);
}

// ---------------------------------------------------------------- SVG recording context

type M = [number, number, number, number, number, number];

interface SvgState {
  m: M;
  fillStyle: string;
  strokeStyle: string;
  lineWidth: number;
  lineCap: CanvasLineCap;
  lineJoin: CanvasLineJoin;
  font: string;
  textAlign: CanvasTextAlign;
  textBaseline: CanvasTextBaseline;
  globalAlpha: number;
  dash: number[];
}

const f2 = (n: number) => {
  const s = n.toFixed(2);
  return s.includes(".") ? s.replace(/\.?0+$/, "") : s;
};

const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** Colour and opacity as SVG attributes (`rgba()` alpha becomes an opacity). */
function paint(c: string, alpha: number): { color: string; opacity: number } {
  const m = /^rgba\(([^,]+),([^,]+),([^,]+),([^)]+)\)$/i.exec(c.replace(/\s+/g, ""));
  if (m) return { color: `rgb(${m[1]},${m[2]},${m[3]})`, opacity: Number(m[4]) * alpha };
  return { color: c, opacity: alpha };
}

/**
 * The subset of CanvasRenderingContext2D the schematic renderer uses,
 * recorded as SVG. Path coordinates are transformed when added (as on a
 * canvas); line widths scale with the transform at stroke time.
 */
export class SvgContext {
  private s: SvgState = {
    m: [1, 0, 0, 1, 0, 0],
    fillStyle: "#000",
    strokeStyle: "#000",
    lineWidth: 1,
    lineCap: "butt",
    lineJoin: "miter",
    font: "10px sans-serif",
    textAlign: "start",
    textBaseline: "alphabetic",
    globalAlpha: 1,
    dash: [],
  };
  private stack: SvgState[] = [];
  private path = "";
  private out: string[] = [];
  // Canvas properties the renderer sets and never reads back.
  shadowColor = "";
  shadowBlur = 0;
  shadowOffsetX = 0;
  shadowOffsetY = 0;

  constructor(
    readonly width: number,
    readonly height: number,
  ) {}

  get fillStyle(): string {
    return this.s.fillStyle;
  }
  set fillStyle(v: string) {
    this.s.fillStyle = v;
  }
  get strokeStyle(): string {
    return this.s.strokeStyle;
  }
  set strokeStyle(v: string) {
    this.s.strokeStyle = v;
  }
  get lineWidth(): number {
    return this.s.lineWidth;
  }
  set lineWidth(v: number) {
    this.s.lineWidth = v;
  }
  get lineCap(): CanvasLineCap {
    return this.s.lineCap;
  }
  set lineCap(v: CanvasLineCap) {
    this.s.lineCap = v;
  }
  get lineJoin(): CanvasLineJoin {
    return this.s.lineJoin;
  }
  set lineJoin(v: CanvasLineJoin) {
    this.s.lineJoin = v;
  }
  get font(): string {
    return this.s.font;
  }
  set font(v: string) {
    this.s.font = v;
  }
  get textAlign(): CanvasTextAlign {
    return this.s.textAlign;
  }
  set textAlign(v: CanvasTextAlign) {
    this.s.textAlign = v;
  }
  get textBaseline(): CanvasTextBaseline {
    return this.s.textBaseline;
  }
  set textBaseline(v: CanvasTextBaseline) {
    this.s.textBaseline = v;
  }
  get globalAlpha(): number {
    return this.s.globalAlpha;
  }
  set globalAlpha(v: number) {
    this.s.globalAlpha = v;
  }

  save(): void {
    this.stack.push({ ...this.s, m: [...this.s.m] as M, dash: [...this.s.dash] });
  }
  restore(): void {
    const s = this.stack.pop();
    if (s) this.s = s;
  }

  setTransform(a: number, b: number, c: number, d: number, e: number, f: number): void {
    this.s.m = [a, b, c, d, e, f];
  }
  transform(a: number, b: number, c: number, d: number, e: number, f: number): void {
    const [A, B, C, D, E, F] = this.s.m;
    this.s.m = [A * a + C * b, B * a + D * b, A * c + C * d, B * c + D * d, A * e + C * f + E, B * e + D * f + F];
  }
  translate(x: number, y: number): void {
    this.transform(1, 0, 0, 1, x, y);
  }
  rotate(t: number): void {
    const c = Math.cos(t);
    const s = Math.sin(t);
    this.transform(c, s, -s, c, 0, 0);
  }
  scale(x: number, y: number): void {
    this.transform(x, 0, 0, y, 0, 0);
  }

  setLineDash(d: number[]): void {
    this.s.dash = [...d];
  }
  getLineDash(): number[] {
    return [...this.s.dash];
  }

  private pt(x: number, y: number): string {
    const [a, b, c, d, e, f] = this.s.m;
    return `${f2(a * x + c * y + e)} ${f2(b * x + d * y + f)}`;
  }
  /** Transform scale (for line widths). */
  private k(): number {
    const [a, b, c, d] = this.s.m;
    return Math.sqrt(Math.abs(a * d - b * c));
  }

  beginPath(): void {
    this.path = "";
  }
  moveTo(x: number, y: number): void {
    this.path += `M${this.pt(x, y)}`;
  }
  lineTo(x: number, y: number): void {
    this.path += `${this.path ? "L" : "M"}${this.pt(x, y)}`;
  }
  closePath(): void {
    this.path += "Z";
  }
  rect(x: number, y: number, w: number, h: number): void {
    this.path += `M${this.pt(x, y)}L${this.pt(x + w, y)}L${this.pt(x + w, y + h)}L${this.pt(x, y + h)}Z`;
  }
  ellipse(cx: number, cy: number, rx: number, ry: number, rot: number, a0: number, a1: number, ccw = false): void {
    let sweep = a1 - a0;
    if (ccw) {
      if (sweep > 0) sweep -= Math.PI * 2 * Math.ceil(sweep / (Math.PI * 2));
      if (sweep < -Math.PI * 2) sweep = -Math.PI * 2;
    } else {
      if (sweep < 0) sweep += Math.PI * 2 * Math.ceil(-sweep / (Math.PI * 2));
      if (sweep > Math.PI * 2) sweep = Math.PI * 2;
    }
    const n = Math.max(8, Math.ceil((Math.abs(sweep) / (Math.PI * 2)) * 64));
    const cr = Math.cos(rot);
    const sr = Math.sin(rot);
    for (let i = 0; i <= n; i++) {
      const t = a0 + (sweep * i) / n;
      const ex = rx * Math.cos(t);
      const ey = ry * Math.sin(t);
      const x = cx + ex * cr - ey * sr;
      const y = cy + ex * sr + ey * cr;
      this.path += `${i === 0 && !this.path ? "M" : "L"}${this.pt(x, y)}`;
    }
  }
  arc(cx: number, cy: number, r: number, a0: number, a1: number, ccw = false): void {
    this.ellipse(cx, cy, r, r, 0, a0, a1, ccw);
  }

  private strokeAttrs(): string {
    const p = paint(this.s.strokeStyle, this.s.globalAlpha);
    const k = this.k();
    const dash = this.s.dash.length ? ` stroke-dasharray="${this.s.dash.map((d) => f2(d * k)).join(" ")}"` : "";
    const op = p.opacity < 1 ? ` stroke-opacity="${f2(p.opacity)}"` : "";
    return `fill="none" stroke="${esc(p.color)}"${op} stroke-width="${f2(this.s.lineWidth * k)}" stroke-linecap="${this.s.lineCap}" stroke-linejoin="${this.s.lineJoin}"${dash}`;
  }
  private fillAttrs(): string {
    const p = paint(this.s.fillStyle, this.s.globalAlpha);
    return `fill="${esc(p.color)}"${p.opacity < 1 ? ` fill-opacity="${f2(p.opacity)}"` : ""}`;
  }

  stroke(): void {
    if (this.path) this.out.push(`<path d="${this.path}" ${this.strokeAttrs()}/>`);
  }
  fill(): void {
    if (this.path) this.out.push(`<path d="${this.path}" ${this.fillAttrs()}/>`);
  }
  fillRect(x: number, y: number, w: number, h: number): void {
    const saved = this.path;
    this.path = "";
    this.rect(x, y, w, h);
    this.fill();
    this.path = saved;
  }
  strokeRect(x: number, y: number, w: number, h: number): void {
    const saved = this.path;
    this.path = "";
    this.rect(x, y, w, h);
    this.stroke();
    this.path = saved;
  }
  clearRect(): void {}

  measureText(t: string): TextMetrics {
    const m = /([\d.]+)px/.exec(this.s.font);
    const px = m ? Number(m[1]) : 10;
    return { width: unitWidth(t) * px } as TextMetrics;
  }

  fillText(text: string, x: number, y: number): void {
    const [a, b, c, d, e, f] = this.s.m;
    const fm = /^(bold\s+)?([\d.]+)px\s+(.*)$/.exec(this.s.font);
    const weight = fm?.[1] ? "bold" : "normal";
    const size = fm ? Number(fm[2]) : 10;
    const family = fm ? fm[3] : "sans-serif";
    const anchor = this.s.textAlign === "center" ? "middle" : this.s.textAlign === "right" || this.s.textAlign === "end" ? "end" : "start";
    const base = this.s.textBaseline === "middle" ? "central" : this.s.textBaseline === "top" ? "hanging" : "alphabetic";
    const tx = a * x + c * y + e;
    const ty = b * x + d * y + f;
    const p = paint(this.s.fillStyle, this.s.globalAlpha);
    this.out.push(
      `<text transform="matrix(${[a, b, c, d, tx, ty].map(f2).join(" ")})" font-family="${esc(family)}" font-size="${f2(size)}" font-weight="${weight}" text-anchor="${anchor}" dominant-baseline="${base}" fill="${esc(p.color)}"${p.opacity < 1 ? ` fill-opacity="${f2(p.opacity)}"` : ""} xml:space="preserve">${esc(text)}</text>`,
    );
  }

  toString(background: string): string {
    return [
      `<?xml version="1.0" encoding="UTF-8"?>`,
      `<svg xmlns="http://www.w3.org/2000/svg" width="${this.width}" height="${this.height}" viewBox="0 0 ${this.width} ${this.height}">`,
      `<rect width="100%" height="100%" fill="${esc(background)}"/>`,
      ...this.out,
      `</svg>`,
    ].join("\n");
  }
}

// ---------------------------------------------------------------- commands

function stem(path: string | null, fallback: string): string {
  const b = path ? basename(path) : fallback;
  return b.replace(/\.[^.]+$/, "");
}

function clipboardSupports(type: string): boolean {
  if (typeof ClipboardItem === "undefined" || !("supports" in ClipboardItem)) return type === "image/png";
  return (ClipboardItem as unknown as { supports(t: string): boolean }).supports(type);
}

/**
 * The clipboard payload for Copy Image, created without awaiting anything:
 * a promised 2x PNG, plus the SVG where the platform accepts it (vector
 * paste into documents).
 */
export function clipboardImageItems(src: SceneSource, supports: (type: string) => boolean): Record<string, Promise<Blob>> {
  const items: Record<string, Promise<Blob>> = { "image/png": renderSchematicImage(src, { format: "png", scale: 2 }) };
  if (supports("image/svg+xml")) items["image/svg+xml"] = Promise.resolve(new Blob([renderSchematicSvg(src, { scale: 1 })], { type: "image/svg+xml" }));
  return items;
}

/** Copy Image / Export PNG / Export SVG for a schematic document. */
export function schematicImageHost(doc: { scene(): Scene; path: string | null; title(): string }): RenderCommandHost {
  return {
    async copyImage() {
      try {
        // WebKit (the Tauri macOS WebView) only lets the clipboard be written
        // inside the user gesture, so the ClipboardItem is built synchronously
        // with a promised PNG instead of awaiting the render first.
        const item = new ClipboardItem(clipboardImageItems(doc, clipboardSupports));
        await navigator.clipboard.write([item]);
        notify("Schematic image copied to the clipboard", "info");
      } catch (e) {
        notify(`Couldn't copy the image: ${String(e)}`, "warn");
      }
    },
    async exportImage(format) {
      const name = `${stem(doc.path, doc.title())}.${format}`;
      const dir = doc.path ? doc.path.slice(0, doc.path.length - basename(doc.path).length) : "";
      const path = await bridge.saveDialog({
        title: format === "png" ? "Export schematic as PNG" : "Export schematic as SVG",
        defaultPath: dir + name,
        filters: [format === "png" ? { name: "PNG image", extensions: ["png"] } : { name: "SVG image", extensions: ["svg"] }],
        export: true,
      });
      if (!path) return;
      const blob = await renderSchematicImage(doc, { format, scale: format === "png" ? 2 : 1 });
      await bridge.writeFile(path, new Uint8Array(await blob.arrayBuffer()));
      notify(`Exported ${basename(path)}`, "info");
    },
  };
}

/** Screen-space size of the full drawing at 1 px/unit (for print layout). */
export function drawingSize(src: SceneSource): { w: number; h: number } {
  const r = rectInflate(drawingExtent(sceneOf(src)), 0);
  return { w: r.x1 - r.x0, h: r.y1 - r.y0 };
}
