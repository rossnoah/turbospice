/**
 * Canvas overlay for live diagnostics, drawn in screen space after the
 * scene: a small severity badge per problem, a tooltip for the hovered
 * badge, and a fading ring around items revealed from the Problems panel.
 *
 * Badges stay out of the drawing's way: at most 8 px across, placed just
 * outside the item's box at the first corner that doesn't touch any text,
 * info-level badges hidden unless enabled (and when zoomed far out), and no
 * extra mark on unconnected pins while Mark Unconnected Pins draws its square.
 */
import type { Point } from "../model/schematic";
import { cssVar } from "../styles/theme";
import type { SchematicController } from "./controller";
import type { Problem, Severity } from "./diagnostics";
import { rectIntersects, type Rect } from "./geometry";
import { viewPrefs } from "./prefs";
import { renderSettings } from "./renderSettings";
import type { Scene } from "./scene";

/** Badge radius, CSS px (8 px across). */
export const BADGE_R = 4;
/** Gap between an item's box and its badge, CSS px. */
const BADGE_GAP = 3;
/** Below this zoom (px per unit) info badges are hidden even when enabled. */
export const INFO_MIN_SCALE = 0.6;

function severityColor(s: Severity): string {
  return s === "error" ? cssVar("--danger") : s === "warning" ? cssVar("--warn") : cssVar("--accent");
}

/** Whether a problem gets a badge at this zoom. */
export function badgeVisible(p: Problem, scale: number, opts = { unconnPins: viewPrefs.get().unconnPins, info: renderSettings.get().infoBadges }): boolean {
  if (p.kind === "unconnected-pin") return !opts.unconnPins;
  if (p.severity === "info") return opts.info && scale >= INFO_MIN_SCALE;
  return true;
}

interface View {
  scale: number;
  ox: number;
  oy: number;
}

const textBoxCache = new WeakMap<Scene, Rect[]>();

/** Every text box in the scene (world units). */
function textBoxes(scene: Scene): Rect[] {
  let l = textBoxCache.get(scene);
  if (!l) {
    l = [];
    for (const g of scene.symbols) for (const t of g.texts) l.push(t.box);
    for (const f of scene.flags) if (f.text) l.push(f.text.box);
    for (const d of scene.dataflags) l.push(d.box);
    for (const t of scene.texts) l.push(t.placed.box);
    textBoxCache.set(scene, l);
  }
  return l;
}

/** The world box a problem's badge sits beside. */
function itemBox(p: Problem, scene: Scene): Rect | null {
  for (const id of p.ids) {
    const g = scene.symbolById.get(id);
    if (g) return g.body;
  }
  for (const id of p.ids) {
    const t = scene.texts.find((x) => x.item.id === id);
    if (t) return t.placed.box;
  }
  return null;
}

/**
 * Screen position of a problem's badge. Unconnected pins and wire ends sit
 * on their point; directive problems sit left of the text; anything with a
 * box goes just outside it at the first corner clear of text.
 */
export function badgePos(p: Problem, view: View, scene: Scene): Point {
  const at = p.at!;
  const x = view.ox + at.x * view.scale;
  const y = view.oy + at.y * view.scale;
  if (p.kind === "unconnected-pin") return { x, y };
  const toWorld = (sx: number, sy: number) => ({ x: (sx - view.ox) / view.scale, y: (sy - view.oy) / view.scale });
  const texts = textBoxes(scene);
  const clear = (c: Point) => {
    const a = toWorld(c.x - BADGE_R, c.y - BADGE_R);
    const b = toWorld(c.x + BADGE_R, c.y + BADGE_R);
    const r = { x0: a.x, y0: a.y, x1: b.x, y1: b.y };
    return !texts.some((t) => rectIntersects(t, r));
  };
  const d = BADGE_R + BADGE_GAP;
  const box = itemBox(p, scene);
  let cands: Point[];
  if (box && (p.kind === "unknown-command" || p.kind === "unknown-option" || p.kind === "multiple-analyses")) {
    const cy = view.oy + ((box.y0 + box.y1) / 2) * view.scale;
    const l = view.ox + box.x0 * view.scale;
    cands = [
      { x: l - d, y: cy },
      { x: l - d, y: view.oy + box.y0 * view.scale - d },
    ];
  } else if (box) {
    const x0 = view.ox + box.x0 * view.scale - d;
    const x1 = view.ox + box.x1 * view.scale + d;
    const y0 = view.oy + box.y0 * view.scale - d;
    const y1 = view.oy + box.y1 * view.scale + d;
    cands = [
      { x: x1, y: y0 },
      { x: x0, y: y0 },
      { x: x1, y: y1 },
      { x: x0, y: y1 },
    ];
  } else {
    cands = [
      { x: x + d, y: y - d },
      { x: x - d, y: y - d },
      { x: x + d, y: y + d },
      { x: x - d, y: y + d },
    ];
  }
  return cands.find(clear) ?? cands[0];
}

/** One badge: error = disc, warning = triangle, info = disc; a tiny mark when there's room. */
function glyph(ctx: CanvasRenderingContext2D, x: number, y: number, s: Severity, outline: string): void {
  const R = BADGE_R;
  ctx.save();
  ctx.fillStyle = severityColor(s);
  ctx.strokeStyle = outline;
  ctx.lineWidth = 1;
  ctx.beginPath();
  if (s === "warning") {
    ctx.moveTo(x, y - R - 0.5);
    ctx.lineTo(x + R + 0.5, y + R - 0.5);
    ctx.lineTo(x - R - 0.5, y + R - 0.5);
    ctx.closePath();
  } else {
    ctx.arc(x, y, R, 0, Math.PI * 2);
  }
  ctx.stroke();
  ctx.fill();
  ctx.restore();
}

function cross(ctx: CanvasRenderingContext2D, x: number, y: number, color: string, bg: string): void {
  const a = 3;
  ctx.save();
  ctx.lineCap = "round";
  for (const [w, c] of [
    [3, bg],
    [1.4, color],
  ] as const) {
    ctx.strokeStyle = c;
    ctx.lineWidth = w;
    ctx.beginPath();
    ctx.moveTo(x - a, y - a);
    ctx.lineTo(x + a, y + a);
    ctx.moveTo(x + a, y - a);
    ctx.lineTo(x - a, y + a);
    ctx.stroke();
  }
  ctx.restore();
}

function tooltip(ctx: CanvasRenderingContext2D, size: { w: number; h: number }, x: number, y: number, problems: readonly Problem[]): void {
  const lines = problems.slice(0, 4).map((p) => p.message);
  if (problems.length > 4) lines.push(`… and ${problems.length - 4} more`);
  ctx.save();
  ctx.font = `12px ${cssVar("--font-ui")}`;
  const pad = 7;
  const lh = 17;
  const dot = 12;
  const w = Math.min(size.w - 16, Math.max(...lines.map((l) => ctx.measureText(l).width)) + pad * 2 + dot);
  const h = lines.length * lh + pad * 2 - 4;
  let bx = x + 12;
  let by = y + 12;
  if (bx + w > size.w - 4) bx = Math.max(4, x - 12 - w);
  if (by + h > size.h - 4) by = Math.max(4, y - 12 - h);
  ctx.shadowColor = "rgba(0,0,0,0.25)";
  ctx.shadowBlur = 8;
  ctx.fillStyle = cssVar("--bg-2");
  ctx.beginPath();
  ctx.roundRect(bx, by, w, h, 5);
  ctx.fill();
  ctx.shadowBlur = 0;
  ctx.strokeStyle = cssVar("--border-strong");
  ctx.lineWidth = 1;
  ctx.stroke();
  ctx.textBaseline = "middle";
  lines.forEach((l, i) => {
    const ly = by + pad + i * lh + lh / 2 - 2;
    const p = problems[i];
    if (p) {
      ctx.fillStyle = severityColor(p.severity);
      ctx.beginPath();
      ctx.arc(bx + pad + 3.5, ly, 3.5, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.fillStyle = p ? cssVar("--fg-0") : cssVar("--fg-2");
    ctx.fillText(l, bx + pad + dot, ly, w - pad * 2 - dot);
  });
  ctx.restore();
}

/** Draw the diagnostics overlay over an already rendered schematic. */
export function drawDiagnostics(ctx: CanvasRenderingContext2D, size: { w: number; h: number; dpr: number }, doc: SchematicController): void {
  const diag = doc.diagnostics;
  ctx.save();
  ctx.setTransform(size.dpr, 0, 0, size.dpr, 0, 0);
  const view = doc.view;

  const hl = diag.activeHighlight();
  if (hl) {
    const alpha = hl.t < 0.15 ? hl.t / 0.15 : 1 - (hl.t - 0.15) / 0.85;
    const r = diag.boundsOf({ key: "", kind: "dangling-wire", severity: "info", message: "", ids: [...hl.ids], at: hl.at });
    if (r) {
      const grow = 6 + 10 * (1 - alpha);
      ctx.globalAlpha = Math.max(0, alpha);
      ctx.strokeStyle = cssVar("--sch-select");
      ctx.lineWidth = 2.5;
      ctx.beginPath();
      ctx.roundRect(view.ox + r.x0 * view.scale - grow, view.oy + r.y0 * view.scale - grow, (r.x1 - r.x0) * view.scale + 2 * grow, (r.y1 - r.y0) * view.scale + 2 * grow, 8);
      ctx.stroke();
      ctx.globalAlpha = 1;
    }
  }

  // Positions would be stale while something floats with the cursor.
  if (diag.enabled() && !doc.editor.hasFloat()) {
    const bg = cssVar("--sch-bg");
    const scene = doc.scene();
    const problems = diag.problems();
    for (const p of problems) {
      if (!p.at || p.kind !== "unconnected-pin" || !badgeVisible(p, view.scale)) continue;
      const m = badgePos(p, view, scene);
      cross(ctx, m.x, m.y, cssVar("--danger"), bg);
    }
    // Least severe first so errors end up on top.
    const drawn = new Set<string>();
    for (let i = problems.length - 1; i >= 0; i--) {
      const p = problems[i];
      if (!p.at || p.kind === "unconnected-pin" || !badgeVisible(p, view.scale)) continue;
      const m = badgePos(p, view, scene);
      const k = `${Math.round(m.x)},${Math.round(m.y)},${p.severity}`;
      if (drawn.has(k)) continue;
      drawn.add(k);
      glyph(ctx, m.x, m.y, p.severity, bg);
    }
    const hov = diag.hoveredProblems();
    if (hov.length && hov[0].at) {
      const m = badgePos(hov[0], view, scene);
      ctx.strokeStyle = severityColor(hov[0].severity);
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.arc(m.x, m.y, BADGE_R + 4, 0, Math.PI * 2);
      ctx.stroke();
      tooltip(ctx, size, m.x, m.y, hov);
    }
  }
  ctx.restore();
}
