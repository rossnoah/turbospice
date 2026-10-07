/**
 * Canvas overlay for live diagnostics, drawn in screen space after the
 * scene: a small X on each unconnected pin, a severity glyph per problem,
 * a tooltip for the hovered marker, and a fading ring around items revealed
 * from the Problems panel. Marker sizes are constant in CSS pixels.
 */
import { cssVar } from "../styles/theme";
import type { SchematicController } from "./controller";
import type { Problem, Severity } from "./diagnostics";
import { markerScreenPos } from "./liveDiagnostics";

const R = 6.5;

function severityColor(s: Severity): string {
  return s === "error" ? cssVar("--danger") : s === "warning" ? cssVar("--warn") : cssVar("--accent");
}

/** One glyph: error = disc with "!", warning = triangle with "!", info = disc with "i". */
function glyph(ctx: CanvasRenderingContext2D, x: number, y: number, s: Severity, outline: string): void {
  ctx.save();
  ctx.fillStyle = severityColor(s);
  ctx.strokeStyle = outline;
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  if (s === "warning") {
    ctx.moveTo(x, y - R - 0.5);
    ctx.lineTo(x + R + 0.8, y + R - 0.8);
    ctx.lineTo(x - R - 0.8, y + R - 0.8);
    ctx.closePath();
  } else {
    ctx.arc(x, y, R, 0, Math.PI * 2);
  }
  ctx.stroke();
  ctx.fill();
  ctx.fillStyle = s === "warning" ? "#1b1b1b" : "#ffffff";
  ctx.font = `bold ${s === "info" ? 9.5 : 9}px ${cssVar("--font-ui")}`;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText(s === "info" ? "i" : "!", x, s === "warning" ? y + 1.2 : y + 0.5);
  ctx.restore();
}

function cross(ctx: CanvasRenderingContext2D, x: number, y: number, color: string, bg: string): void {
  const a = 3.5;
  ctx.save();
  ctx.lineCap = "round";
  for (const [w, c] of [
    [3.6, bg],
    [1.6, color],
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
    const problems = diag.problems();
    for (const p of problems) {
      if (!p.at || p.kind !== "unconnected-pin") continue;
      const m = markerScreenPos(p, view);
      cross(ctx, m.x, m.y, cssVar("--danger"), bg);
    }
    // Least severe first so errors end up on top.
    const drawn = new Set<string>();
    for (let i = problems.length - 1; i >= 0; i--) {
      const p = problems[i];
      if (!p.at || p.kind === "unconnected-pin") continue;
      const m = markerScreenPos(p, view);
      const k = `${Math.round(m.x)},${Math.round(m.y)},${p.severity}`;
      if (drawn.has(k)) continue;
      drawn.add(k);
      glyph(ctx, m.x, m.y, p.severity, bg);
    }
    const hov = diag.hoveredProblems();
    if (hov.length && hov[0].at) {
      const m = markerScreenPos(hov[0], view);
      ctx.strokeStyle = severityColor(hov[0].severity);
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.arc(m.x, m.y, R + 4, 0, Math.PI * 2);
      ctx.stroke();
      tooltip(ctx, size, m.x, m.y, hov);
    }
  }
  ctx.restore();
}
