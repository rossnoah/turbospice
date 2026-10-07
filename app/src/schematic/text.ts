/**
 * Text metrics shared by the renderer and hit testing. Uses a canvas for
 * real measurements in the browser and a fixed-advance estimate elsewhere
 * (unit tests), so geometry code never needs a DOM.
 */
import { cssVar } from "../styles/theme";
import { LINE_SPACING } from "./geometry";

/** Reference em size the measurements are taken at. */
const REF = 100;
const FALLBACK_ADVANCE = 0.58;

let ctx: CanvasRenderingContext2D | null | undefined;
let fontFamily = "";
const widths = new Map<string, number>();

/**
 * Schematic text uses LTspice's face (Arial, or a metric-compatible
 * substitute) so labels take the same room as in LTspice; the UI font is the
 * fallback.
 */
export function schematicFontFamily(): string {
  if (!fontFamily) {
    const ui = typeof document !== "undefined" ? cssVar("--font-ui") : "";
    const fallback = ui && ui !== "#888" ? ui : "ui-sans-serif, system-ui, sans-serif";
    fontFamily = `Arial, Helvetica, "Liberation Sans", ${fallback}`;
  }
  return fontFamily;
}

export function canvasFont(px: number): string {
  return `${px}px ${schematicFontFamily()}`;
}

function measureCtx(): CanvasRenderingContext2D | null {
  if (ctx !== undefined) return ctx;
  ctx = null;
  if (typeof document !== "undefined") {
    const c = document.createElement("canvas");
    ctx = c.getContext("2d");
    if (ctx) ctx.font = canvasFont(REF);
  }
  return ctx;
}

/** Width of one line of text at em height 1. */
export function unitWidth(line: string): number {
  let w = widths.get(line);
  if (w === undefined) {
    const c = measureCtx();
    w = c ? c.measureText(line).width / REF : line.length * FALLBACK_ADVANCE;
    if (widths.size > 20000) widths.clear();
    widths.set(line, w);
  }
  return w;
}

/** Size of a (possibly multi-line) text block for em height `em`. */
export function blockSize(text: string, em: number): { w: number; h: number; lines: string[] } {
  const lines = text.split("\n");
  let w = 0;
  for (const l of lines) w = Math.max(w, unitWidth(l) * em);
  const h = em * (1 + (lines.length - 1) * LINE_SPACING);
  return { w, h, lines };
}
