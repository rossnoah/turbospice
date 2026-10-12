/**
 * The cursor readout as a panel beside an exported plot (Export Image ›
 * Include cursor readout). It draws the same groups as the on-screen
 * readout, in the exported plot style: LTspice's cursor window (grey,
 * boxed fields, Horz/Vert), or the TurboSpice / Publication layout (trace
 * on the title row, one grid of label + box columns, coloured cursor tags
 * for TurboSpice). Canvas calls only, so PNG, SVG and PDF share it.
 */
import type { CursorReading, WaveformController } from "./controller";
import { figFmt, CLASSIC_NAMES, classicFmt, classicRows, readoutGrid, type ReadoutRow } from "./CursorReadout";
import type { PlotColors } from "./prefs";
import { lineDash, plotFont } from "./render";

/** Panel metrics shared by sizing and drawing (CSS px). */
const SIZE = 11;
const PAD = 10;
const GAP = 6;
/** TurboSpice: the group rule (2 px) and the gap after it. */
const RULE_INDENT = 11;
/** Space between a value box and the next field's label. */
const FIELD_GAP = 10;
/** The panel's margin inside its strip of the image. */
const MARGIN = 8;

type Num = ReadoutRow["vals"][number];

interface Field {
  label: string;
  value: string | null;
}

interface Group {
  title: string;
  /** Cursor groups: which cursor, and its trace. */
  index?: 0 | 1;
  reading?: CursorReading;
  rows: Field[][];
}

/** The readout's groups for a plot style, or null without cursors. */
function groups(doc: WaveformController, classic: boolean, groupDelay: boolean): Group[] | null {
  const a = doc.cursorReading(0);
  const b = doc.cursorReading(1);
  if (!a && !b) return null;
  const grid = readoutGrid(a, b, { groupDelay });
  const names = classic ? grid.cols.map((c) => CLASSIC_NAMES[c] ?? c) : grid.cols;
  const fmt = (n: Num | undefined) => (classic ? classicFmt(n) : figFmt(n));
  const rowsOf = (vals: (Num | undefined)[], labels: string[]) => classicRows(vals.map((v, i) => ({ label: labels[i], value: fmt(v) })));
  const complex = [a, b].some((r) => r?.complex);
  const out: Group[] = [];
  for (const i of [0, 1] as const) {
    const r = i === 0 ? a : b;
    const row = grid.rows.find((x) => x.kind === "cursor" && x.index === i);
    // LTspice lists both cursors (N/A boxes for one not placed); the other styles only placed ones.
    if (!r && !classic) continue;
    out.push({
      title: `Cursor ${i + 1}`,
      index: i,
      reading: r ?? undefined,
      rows: rowsOf(
        names.map((_, k) => row?.vals[k]),
        names,
      ),
    });
  }
  const delta = grid.rows.find((r) => r.kind === "delta");
  if (delta || classic) {
    const freq = grid.rows.find((r) => r.kind === "freq");
    const slope = grid.rows.find((r) => r.kind === "slope");
    const rows = rowsOf(
      names.map((_, k) => delta?.vals[k]),
      names,
    );
    if (grid.cols[0] === "Time") {
      const slopeVals = slope ? slope.vals.slice(1) : names.slice(1).map(() => null);
      const slopeNames = names.length > 2 ? names.slice(1).map((n) => `Slope ${n}`) : ["Slope"];
      const first: Field[] = [{ label: classic ? "Freq" : "1/Δt", value: fmt(freq?.vals[0]) }];
      if (slopeNames.length === 1) first.push({ label: "Slope", value: fmt(slopeVals[0]) });
      rows.push(first);
      if (slopeNames.length > 1) rows.push(...rowsOf(slopeVals, slopeNames));
    }
    const title = classic ? (complex ? "Ratio (Cursor2 / Cursor1)" : "Diff (Cursor2 − Cursor1)") : complex ? "Ratio (2 / 1)" : "Δ (2 − 1)";
    out.push({ title, rows });
  }
  return out;
}

let measurer: CanvasRenderingContext2D | null = null;

/** Column widths of the panel: the widest first and second labels, and one box width that fits every value. */
function columns(gs: Group[], classic: boolean, font: string, boldFont: string): { l1: number; l2: number; box: number } {
  if (!measurer && typeof document !== "undefined") measurer = document.createElement("canvas").getContext("2d");
  const width = (text: string, f: string) => {
    if (!measurer) return text.length * SIZE * 0.6;
    measurer.font = f;
    return measurer.measureText(text).width;
  };
  let l1 = 0;
  let l2 = 0;
  let box = 0;
  for (const g of gs)
    for (const r of g.rows)
      r.forEach((f, k) => {
        const lw = width(classic ? `${f.label}:` : f.label, font);
        if (k === 0) l1 = Math.max(l1, lw);
        else l2 = Math.max(l2, lw);
        box = Math.max(box, width(f.value ?? (classic ? "--  N/A  --" : ""), g.index === undefined ? boldFont : font));
      });
  return { l1, l2, box: Math.max(56, Math.ceil(box) + 14) };
}

function fonts(C: PlotColors): { classic: boolean; font: string; bold: string } {
  const classic = C.style.theme === "classic";
  const font = classic ? "Arial, Helvetica, sans-serif" : C.style.font;
  return { classic, font: `${SIZE}px ${font}`, bold: C.style.theme === "app" ? plotFont(C.style, SIZE, 600) : `${SIZE}px ${font}` };
}

/** Width of the readout strip for the exported plot style (0 without cursors). */
export function readoutWidth(doc: WaveformController, C: PlotColors, groupDelay: boolean): number {
  const f = fonts(C);
  const gs = groups(doc, f.classic, groupDelay);
  if (!gs) return 0;
  const c = columns(gs, f.classic, f.font, f.bold);
  return Math.ceil(2 * MARGIN + 2 * PAD + (C.style.theme === "app" ? RULE_INDENT : 0) + c.l1 + GAP + c.box + FIELD_GAP + c.l2 + GAP + c.box);
}

/** Text shortened with an ellipsis to fit `w`. */
function fit(ctx: CanvasRenderingContext2D, text: string, w: number): string {
  if (ctx.measureText(text).width <= w) return text;
  let t = text;
  while (t.length > 1 && ctx.measureText(`${t}…`).width > w) t = t.slice(0, -1);
  return `${t}…`;
}

/**
 * Draw the readout panel at (x, 0), `w` wide and `h` tall (CSS px; the
 * caller's transform maps CSS px to device px). Nothing without cursors.
 */
export function drawReadout(ctx: CanvasRenderingContext2D, doc: WaveformController, C: PlotColors, x: number, w: number, h: number, dpr: number, groupDelay: boolean): void {
  const app = C.style.theme === "app";
  const fs = fonts(C);
  const classic = fs.classic;
  const gs = groups(doc, classic, groupDelay);
  if (!gs) return;
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.setLineDash([]);
  // Palette: LTspice's grey window, else the plot's own colours.
  const P = classic
    ? { panel: "#f0f0f0", frame: "#a0a0a0", rule: "#c8c8c8", text: "#000000", label: "#000000", box: "#ffffff", boxLine: "#7a7a7a", na: "#8a8a8a" }
    : { panel: C.bg, frame: C.grid, rule: C.grid, text: C.fg, label: C.text, box: C.bg, boxLine: C.dark ? "#5a6273" : "#c4c4c4", na: C.text };
  const font = classic ? "Arial, Helvetica, sans-serif" : C.style.font;
  const size = SIZE;
  const pad = PAD;
  const gap = GAP;
  const rowH = 22;
  const boxH = 18;
  const left = x + MARGIN;
  const inner = w - 2 * MARGIN;
  // Columns: label | box | label | box; the boxes share whatever width the strip has beyond the labels.
  const c = columns(gs, classic, fs.font, fs.bold);
  // TurboSpice: a rule down each group's left (cursor colour, grey for the difference) indents the fields.
  const indent = app ? RULE_INDENT : 0;
  const boxW = Math.max(c.box, (inner - 2 * pad - indent - c.l1 - c.l2 - 2 * gap - FIELD_GAP) / 2);
  const x0 = left + pad + indent;
  const col = [x0, x0 + c.l1 + gap, x0 + c.l1 + gap + boxW + FIELD_GAP + c.l2 + gap];
  const label2Right = col[2] - gap;
  // Height of the panel's content, to size its frame.
  const titleH = (g: Group) => (classic && g.reading !== undefined ? 34 : g.index !== undefined || !classic ? 22 : 20);
  // Both cursors on one trace (and step): a heading row names it ("Cursors … V(out)"), as in the app (not in LTspice's window).
  const placed = gs.flatMap((g) => (g.reading ? [g.reading] : []));
  const shared = !classic && placed.length === 2 && placed[0].traceName === placed[1].traceName && placed[0].run === placed[1].run ? placed[0] : null;
  const sharedH = shared ? 26 : 0;
  const contentH = sharedH + gs.reduce((a, g, i) => a + titleH(g) + g.rows.length * rowH + (i ? 9 : 0), 0) + 2 * 8;
  const top = 8;
  const panelH = Math.min(h - 2 * top, contentH);
  ctx.fillStyle = P.panel;
  ctx.fillRect(left, top, inner, panelH);
  ctx.strokeStyle = P.frame;
  ctx.lineWidth = 1;
  ctx.strokeRect(left + 0.5, top + 0.5, inner - 1, panelH - 1);
  /** A trace's line sample + name with the name starting at `nx`, on the line `ty`. */
  const drawTrace = (r: CursorReading, name: string, nx: number, ty: number) => {
    ctx.font = `${size}px ${font}`;
    ctx.textAlign = "left";
    ctx.fillStyle = P.text;
    ctx.fillText(name, nx, ty);
    ctx.strokeStyle = doc.isStepped() && !r.rgb ? C.step(r.run) : C.trace(r.color, r.rgb);
    ctx.lineWidth = app ? 2.5 : 1.5;
    ctx.setLineDash(app || doc.isStepped() ? [] : lineDash(r.lineIndex, false, false, C.style));
    ctx.beginPath();
    ctx.moveTo(nx - 22, ty);
    ctx.lineTo(nx - 6, ty);
    ctx.stroke();
    ctx.setLineDash([]);
  };
  let y = top + 8;
  if (shared) {
    ctx.textBaseline = "middle";
    ctx.font = plotFont(C.style, size, 600);
    ctx.fillStyle = P.text;
    ctx.textAlign = "left";
    ctx.fillText("Cursors", left + pad, y + 8);
    const head = ctx.measureText("Cursors").width;
    ctx.font = `${size}px ${font}`;
    const name = fit(ctx, shared.traceName, inner - 2 * pad - head - 40);
    drawTrace(shared, name, left + inner - pad - ctx.measureText(name).width, y + 8);
    ctx.strokeStyle = P.rule;
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(left + pad, Math.round(y + 19) + 0.5);
    ctx.lineTo(left + inner - pad, Math.round(y + 19) + 0.5);
    ctx.stroke();
    y += sharedH;
  }
  gs.forEach((g, gi) => {
    if (app) {
      // The group rule, from the title row to the last field row.
      if (gi) y += 9;
      ctx.fillStyle = g.index !== undefined ? C.cursor[g.index] : C.text;
      ctx.fillRect(left + pad, y + 1, 2, titleH(g) + g.rows.length * rowH - 2);
    } else if (gi) {
      ctx.strokeStyle = P.rule;
      ctx.beginPath();
      ctx.moveTo(left + pad, Math.round(y + 4) + 0.5);
      ctx.lineTo(left + inner - pad, Math.round(y + 4) + 0.5);
      ctx.stroke();
      y += 9;
    }
    // Title row.
    ctx.textBaseline = "middle";
    ctx.textAlign = "left";
    let tx = left + pad + indent;
    const ty = y + 9;
    if (app) {
      // TurboSpice: the cursor's coloured tag (as on the plot), or a grey Δ tag.
      const tag = g.index !== undefined ? String(g.index + 1) : "Δ";
      ctx.fillStyle = g.index !== undefined ? C.cursor[g.index] : C.text;
      ctx.fillRect(tx, ty - 7, 14, 14);
      ctx.fillStyle = C.bg;
      ctx.font = plotFont(C.style, 9.5, 700);
      ctx.textAlign = "center";
      ctx.fillText(tag, tx + 7, ty + 0.5);
      ctx.textAlign = "left";
      tx += 20;
    }
    ctx.font = classic ? `${size}px ${font}` : plotFont(C.style, size, 600);
    ctx.fillStyle = P.text;
    const title = app && g.index === undefined ? g.title.replace(/^Δ \((.*)\)$/, "$1") : g.title;
    ctx.fillText(title, tx, ty);
    const r = g.reading;
    if (r && !classic && !shared) {
      // Trace on the title row: line sample + name, right-aligned.
      ctx.font = `${size}px ${font}`;
      const name = fit(ctx, r.traceName, inner - 2 * pad - ctx.measureText(title).width - 50);
      drawTrace(r, name, left + inner - pad - ctx.measureText(name).width, ty);
    }
    y += 22;
    if (classic && g.index !== undefined) {
      // LTspice: the trace name centred on its own line.
      ctx.font = `${size}px ${font}`;
      ctx.textAlign = "center";
      ctx.fillStyle = P.text;
      ctx.fillText(fit(ctx, r?.traceName ?? "", inner - 2 * pad), left + inner / 2, y + 4);
      ctx.textAlign = "left";
      y += 12;
    } else if (classic) y -= 2;
    // Field rows.
    for (const row of g.rows) {
      row.forEach((f, k) => {
        const bx = k === 0 ? col[1] : col[2];
        const by = y + (rowH - boxH) / 2;
        ctx.font = `${size}px ${font}`;
        ctx.fillStyle = P.label;
        ctx.textAlign = "right";
        ctx.fillText(classic ? `${f.label}:` : f.label, k === 0 ? col[1] - gap : label2Right, by + boxH / 2 + 0.5);
        ctx.fillStyle = f.value === null && classic ? P.panel : P.box;
        ctx.fillRect(bx, by, boxW, boxH);
        ctx.strokeStyle = f.value === null && classic ? "#b8b8b8" : P.boxLine;
        ctx.lineWidth = 1;
        ctx.setLineDash(f.value === null && !classic ? [3, 2] : []);
        ctx.strokeRect(Math.round(bx) + 0.5, Math.round(by) + 0.5, Math.round(boxW) - 1, boxH - 1);
        ctx.setLineDash([]);
        const text = f.value ?? (classic ? "--  N/A  --" : "");
        if (!text) return;
        ctx.fillStyle = f.value === null ? P.na : P.text;
        ctx.font = app && g.index === undefined ? plotFont(C.style, size, 600) : `${size}px ${font}`;
        ctx.textAlign = classic ? "center" : "right";
        ctx.fillText(fit(ctx, text, boxW - 8), classic ? bx + boxW / 2 : bx + boxW - 6, by + boxH / 2 + 0.5);
      });
      y += rowH;
    }
  });
  ctx.textAlign = "left";
}
