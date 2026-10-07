/**
 * The hover highlight (REQUIREMENTS 3): drawn over the scene so the user sees
 * exactly what a click will act on — a ring on a pin, wire end or junction,
 * the one wire segment, the box of one attribute's text, a label, a text
 * block, or a part's body. Also draws the full-screen cross-hair cursor
 * style and the wire-current arrow while Alt is held over a wire.
 */
import { cssVar } from "../styles/theme";
import type { Point } from "../model/schematic";
import { rectInflate, type Rect } from "./geometry";
import type { Hit } from "./hit";
import type { ViewTransform } from "./render";
import type { Scene } from "./scene";

export interface HitOverlayInput {
  scene: Scene;
  view: ViewTransform;
  hover: Hit | null;
  /** Full-screen cross-hair at this (snapped) point. */
  crosshair?: Point | null;
  /** Arrow along a wire for Alt+click wire current. */
  currentArrow?: { from: Point; to: Point } | null;
}

/** The world rectangle a hit highlights, if it's a box-like target. */
export function hitBox(scene: Scene, h: Hit): Rect | null {
  if (h.kind === "symbol") {
    const g = scene.symbolById.get(h.id);
    if (!g) return null;
    if (h.part === "attr") return g.texts.find((t) => t.attrId === h.attrId)?.box ?? null;
    if (h.part === "pin") return null;
    return g.body;
  }
  if (h.kind === "flag") return h.part === "anchor" ? null : (scene.flags.find((f) => f.flag.id === h.id)?.box ?? null);
  if (h.kind === "text") return scene.texts.find((t) => t.item.id === h.id)?.placed.box ?? null;
  if (h.kind === "dataflag") return scene.dataflags.find((d) => d.flag.id === h.id)?.box ?? null;
  return null;
}

export function drawHitOverlay(ctx: CanvasRenderingContext2D, size: { w: number; h: number; dpr: number }, input: HitOverlayInput): void {
  const { view, scene, hover } = input;
  const px = 1 / view.scale;
  ctx.save();
  ctx.setTransform(size.dpr * view.scale, 0, 0, size.dpr * view.scale, size.dpr * view.ox, size.dpr * view.oy);
  const color = cssVar("--sch-select") || "#2b7cd3";
  ctx.strokeStyle = color;
  ctx.fillStyle = color;
  ctx.lineCap = "round";
  ctx.lineJoin = "round";

  if (input.crosshair) {
    const c = input.crosshair;
    const x0 = -view.ox / view.scale;
    const y0 = -view.oy / view.scale;
    const x1 = (size.w - view.ox) / view.scale;
    const y1 = (size.h - view.oy) / view.scale;
    ctx.save();
    ctx.globalAlpha = 0.45;
    ctx.lineWidth = px;
    ctx.setLineDash([4 * px, 4 * px]);
    ctx.beginPath();
    ctx.moveTo(x0, c.y);
    ctx.lineTo(x1, c.y);
    ctx.moveTo(c.x, y0);
    ctx.lineTo(c.x, y1);
    ctx.stroke();
    ctx.restore();
  }

  if (hover) {
    const ring = (p: Point) => {
      const r = 6 * px + 2;
      ctx.save();
      ctx.globalAlpha = 0.2;
      ctx.beginPath();
      ctx.arc(p.x, p.y, r, 0, Math.PI * 2);
      ctx.fill();
      ctx.restore();
      ctx.lineWidth = 2 * px;
      ctx.beginPath();
      ctx.arc(p.x, p.y, r, 0, Math.PI * 2);
      ctx.stroke();
    };
    if (hover.kind === "symbol" && hover.part === "pin") {
      const p = scene.symbolById.get(hover.id)?.pins[hover.pin ?? 0];
      if (p) ring(p);
    } else if (hover.kind === "wire") {
      const w = scene.sch.wires.find((x) => x.id === hover.id);
      if (w) {
        ctx.save();
        ctx.globalAlpha = hover.part === "body" ? 0.35 : 0.2;
        ctx.lineWidth = Math.max(6 * px, 3);
        ctx.beginPath();
        ctx.moveTo(w.x1, w.y1);
        ctx.lineTo(w.x2, w.y2);
        ctx.stroke();
        ctx.restore();
        if ((hover.part === "end" || hover.part === "junction") && hover.point) ring(hover.point);
      }
    } else if (hover.kind === "flag" && hover.part === "anchor" && hover.point) {
      ring(hover.point);
      const b = hitBox(scene, { ...hover, part: "body" });
      if (b) outline(ctx, b, px, 0.5);
    } else if (hover.kind === "bustap" || hover.kind === "shape") {
      // The renderer already lights the whole stroke.
    } else {
      const b = hitBox(scene, hover);
      if (b) outline(ctx, b, px, hover.part === "body" && hover.kind === "symbol" ? 0.55 : 1);
    }
  }

  if (input.currentArrow) {
    const { from, to } = input.currentArrow;
    const mx = (from.x + to.x) / 2;
    const my = (from.y + to.y) / 2;
    const len = Math.hypot(to.x - from.x, to.y - from.y) || 1;
    const ux = (to.x - from.x) / len;
    const uy = (to.y - from.y) / len;
    const s = 9 * px + 3;
    ctx.fillStyle = cssVar("--sch-probe") || "#d13438";
    ctx.beginPath();
    ctx.moveTo(mx + ux * s, my + uy * s);
    ctx.lineTo(mx - ux * s - uy * s * 0.7, my - uy * s + ux * s * 0.7);
    ctx.lineTo(mx - ux * s + uy * s * 0.7, my - uy * s - ux * s * 0.7);
    ctx.closePath();
    ctx.fill();
  }
  ctx.restore();
}

function outline(ctx: CanvasRenderingContext2D, r: Rect, px: number, alpha: number): void {
  const b = rectInflate(r, 3 * px + 1);
  ctx.save();
  ctx.globalAlpha = 0.12 * alpha;
  ctx.fillRect(b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0);
  ctx.globalAlpha = alpha;
  ctx.lineWidth = 1.25 * px;
  ctx.setLineDash([4 * px, 2.5 * px]);
  ctx.strokeRect(b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0);
  ctx.restore();
}
