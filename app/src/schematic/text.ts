/**
 * Text metrics shared by the renderer and hit testing. Uses a canvas for
 * real measurements in the browser and a fixed-advance estimate elsewhere
 * (unit tests), so geometry code never needs a DOM.
 *
 * The face, weight and size scale come from the schematic font setting
 * (renderSettings.font: Arial, bold, 1.0 by default, like LTspice); widths
 * are measured with the same weight that is drawn, and the width cache is
 * cleared when the setting changes.
 */
import { cssVar } from "../styles/theme";
import { LINE_SPACING } from "./geometry";
import { renderSettings } from "./renderSettings";

/** Reference em size the measurements are taken at. */
const REF = 100;
/** Average advance of Arial (regular / bold) per em, for the no-DOM estimate. */
const FALLBACK_ADVANCE = 0.58;
const FALLBACK_ADVANCE_BOLD = 0.62;

/** Arial's cap height per em, for the no-DOM estimate. */
const FALLBACK_CAP = 0.716;

let ctx: CanvasRenderingContext2D | null | undefined;
let capRatio = 0;
let fontKey = "";
let fontFamily = "";
const widths = new Map<string, number>();

function sync(): void {
  const f = renderSettings.get().font;
  const k = `${f.family}|${f.bold}`;
  if (k === fontKey) return;
  fontKey = k;
  fontFamily = "";
  capRatio = 0;
  widths.clear();
  if (ctx) ctx.font = canvasFont(REF);
}

/**
 * Schematic text uses the configured face (LTspice's Arial, or a
 * metric-compatible substitute, by default) so labels take the same room as
 * in LTspice; the UI font is the fallback.
 */
export function schematicFontFamily(): string {
  sync();
  if (!fontFamily) {
    const ui = typeof document !== "undefined" ? cssVar("--font-ui") : "";
    const fallback = ui && ui !== "#888" ? ui : "ui-sans-serif, system-ui, sans-serif";
    const want = renderSettings.get().font.family.trim();
    const q = want && !/^[\w-]+$/.test(want) ? `"${want.replace(/"/g, "")}"` : want;
    fontFamily = `${q ? `${q}, ` : ""}Arial, Helvetica, "Liberation Sans", ${fallback}`;
  }
  return fontFamily;
}

export function fontBold(): boolean {
  return renderSettings.get().font.bold;
}

/** Multiplier applied to every schematic text size. */
export function fontSizeScale(): number {
  const s = renderSettings.get().font.sizeScale;
  return Number.isFinite(s) && s > 0 ? Math.max(0.5, Math.min(2, s)) : 1;
}

export function canvasFont(px: number): string {
  return `${fontBold() ? "bold " : ""}${px}px ${schematicFontFamily()}`;
}

function measureCtx(): CanvasRenderingContext2D | null {
  sync();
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
  const c = measureCtx();
  let w = widths.get(line);
  if (w === undefined) {
    w = c ? c.measureText(line).width / REF : line.length * (fontBold() ? FALLBACK_ADVANCE_BOLD : FALLBACK_ADVANCE);
    if (widths.size > 20000) widths.clear();
    widths.set(line, w);
  }
  return w;
}

/** Cap height of the schematic font as a fraction of the em. */
export function capHeight(): number {
  const c = measureCtx();
  if (!capRatio) {
    const m = c?.measureText("H");
    const a = m && Number.isFinite(m.actualBoundingBoxAscent) ? m.actualBoundingBoxAscent / REF : 0;
    capRatio = a > 0.4 && a < 1 ? a : FALLBACK_CAP;
  }
  return capRatio;
}

/**
 * Baseline offset from the top of a line's em box that centres the capitals
 * in the box, so Top- and Bottom-justified text keeps the same clearance from
 * its anchor whatever the font's ascent/descent split (LTspice leaves equal
 * room above and below a part).
 */
export function baselineOffset(em: number): number {
  return (em * (1 + capHeight())) / 2;
}

/** Size of a (possibly multi-line) text block for em height `em`. */
export function blockSize(text: string, em: number): { w: number; h: number; lines: string[] } {
  const lines = text.split("\n");
  let w = 0;
  for (const l of lines) w = Math.max(w, unitWidth(l) * em);
  const h = em * (1 + (lines.length - 1) * LINE_SPACING);
  return { w, h, lines };
}

/**
 * LTspice overbar convention: a pin name (or label) starting with `_` is
 * drawn without the underscore and with a line over it (`_SHDN` → S̅H̅D̅N̅).
 */
export function overbarText(text: string): { text: string; overbar: boolean } {
  if (text.length > 1 && text.startsWith("_")) return { text: text.slice(1), overbar: true };
  return { text, overbar: false };
}
