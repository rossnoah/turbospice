/**
 * Vector output for plot images: recording stand-ins for the subset of
 * CanvasRenderingContext2D the plot renderer uses (paths, fills, strokes,
 * dashes, transforms, alpha, rectangle clips, text), written as SVG or PDF.
 *
 * Coordinates are transformed when they are added (as on a canvas), so the
 * writers only see device-space paths; line widths and dashes scale with the
 * transform at stroke time.
 */

type M = [number, number, number, number, number, number];

const mul = (m: M, n: M): M => [
  m[0] * n[0] + m[2] * n[1],
  m[1] * n[0] + m[3] * n[1],
  m[0] * n[2] + m[2] * n[3],
  m[1] * n[2] + m[3] * n[3],
  m[0] * n[4] + m[2] * n[5] + m[4],
  m[1] * n[4] + m[3] * n[5] + m[5],
];

const n2 = (v: number) => (Number.isFinite(v) ? Math.round(v * 100) / 100 : 0);

type Seg = ["M" | "L", number, number] | ["Z"];

interface State {
  m: M;
  fillStyle: string;
  strokeStyle: string;
  lineWidth: number;
  dash: number[];
  font: string;
  textAlign: CanvasTextAlign;
  textBaseline: CanvasTextBaseline;
  globalAlpha: number;
  lineJoin: CanvasLineJoin;
  lineCap: CanvasLineCap;
  /** Clip rectangles in effect (device space), innermost last. */
  clip: Seg[][];
}

export interface PaintOp {
  kind: "fill" | "stroke";
  path: Seg[];
  color: string;
  alpha: number;
  width: number;
  dash: number[];
  join: CanvasLineJoin;
  cap: CanvasLineCap;
  clip: Seg[][];
}

export interface TextOp {
  kind: "text";
  text: string;
  /** Text-space → device matrix (origin at the anchor point). */
  m: M;
  x: number;
  y: number;
  size: number;
  weight: string;
  family: string;
  align: "start" | "middle" | "end";
  baseline: CanvasTextBaseline;
  color: string;
  alpha: number;
  width: number;
  clip: Seg[][];
}

export type Op = PaintOp | TextOp;

let measurer: CanvasRenderingContext2D | null = null;

/** Parse a CSS colour to RGB 0..255 and alpha. */
export function parseCss(c: string): { r: number; g: number; b: number; a: number } {
  const s = c.trim();
  let m = /^#([0-9a-f]{3})$/i.exec(s);
  if (m) {
    const [r, g, b] = m[1].split("").map((h) => parseInt(h + h, 16));
    return { r, g, b, a: 1 };
  }
  m = /^#([0-9a-f]{6})([0-9a-f]{2})?$/i.exec(s);
  if (m) {
    const n = parseInt(m[1], 16);
    return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255, a: m[2] ? parseInt(m[2], 16) / 255 : 1 };
  }
  const r = /^rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)(?:[\s,/]+([\d.]+%?))?\s*\)$/i.exec(s);
  if (r) {
    const a = r[4] === undefined ? 1 : r[4].endsWith("%") ? parseFloat(r[4]) / 100 : parseFloat(r[4]);
    return { r: +r[1], g: +r[2], b: +r[3], a };
  }
  if (/^(white)$/i.test(s)) return { r: 255, g: 255, b: 255, a: 1 };
  if (/^transparent$/i.test(s)) return { r: 0, g: 0, b: 0, a: 0 };
  return { r: 0, g: 0, b: 0, a: 1 };
}

/** Font size, weight and family from a CSS font shorthand. */
export function parseFont(font: string): { size: number; weight: string; family: string } {
  const m = /(?:^|\s)(\d+(?:\.\d+)?)px\s+(.*)$/.exec(font);
  const size = m ? Number(m[1]) : 10;
  const family = m ? m[2] : "sans-serif";
  const weight = /\b(bold|[5-9]00)\b/.exec(font.slice(0, m?.index ?? font.length))?.[1] ?? "normal";
  return { size, weight, family };
}

/** Records canvas calls as a display list. */
export class RecordingContext {
  readonly ops: Op[] = [];
  private path: Seg[] = [];
  private st: State = {
    m: [1, 0, 0, 1, 0, 0],
    fillStyle: "#000",
    strokeStyle: "#000",
    lineWidth: 1,
    dash: [],
    font: "10px sans-serif",
    textAlign: "start",
    textBaseline: "alphabetic",
    globalAlpha: 1,
    lineJoin: "miter",
    lineCap: "butt",
    clip: [],
  };
  private stack: State[] = [];

  constructor(
    readonly width: number,
    readonly height: number,
  ) {}

  // -- state properties
  get fillStyle() {
    return this.st.fillStyle;
  }
  set fillStyle(v: string) {
    this.st.fillStyle = String(v);
  }
  get strokeStyle() {
    return this.st.strokeStyle;
  }
  set strokeStyle(v: string) {
    this.st.strokeStyle = String(v);
  }
  get lineWidth() {
    return this.st.lineWidth;
  }
  set lineWidth(v: number) {
    this.st.lineWidth = v;
  }
  get font() {
    return this.st.font;
  }
  set font(v: string) {
    this.st.font = v;
  }
  get textAlign() {
    return this.st.textAlign;
  }
  set textAlign(v: CanvasTextAlign) {
    this.st.textAlign = v;
  }
  get textBaseline() {
    return this.st.textBaseline;
  }
  set textBaseline(v: CanvasTextBaseline) {
    this.st.textBaseline = v;
  }
  get globalAlpha() {
    return this.st.globalAlpha;
  }
  set globalAlpha(v: number) {
    this.st.globalAlpha = v;
  }
  get lineJoin() {
    return this.st.lineJoin;
  }
  set lineJoin(v: CanvasLineJoin) {
    this.st.lineJoin = v;
  }
  get lineCap() {
    return this.st.lineCap;
  }
  set lineCap(v: CanvasLineCap) {
    this.st.lineCap = v;
  }
  setLineDash(d: number[]) {
    this.st.dash = [...d];
  }

  // -- transforms
  setTransform(a: number, b: number, c: number, d: number, e: number, f: number) {
    this.st.m = [a, b, c, d, e, f];
  }
  translate(x: number, y: number) {
    this.st.m = mul(this.st.m, [1, 0, 0, 1, x, y]);
  }
  rotate(t: number) {
    this.st.m = mul(this.st.m, [Math.cos(t), Math.sin(t), -Math.sin(t), Math.cos(t), 0, 0]);
  }
  scale(x: number, y: number) {
    this.st.m = mul(this.st.m, [x, 0, 0, y, 0, 0]);
  }
  save() {
    this.stack.push({ ...this.st, dash: [...this.st.dash], clip: [...this.st.clip] });
  }
  restore() {
    const s = this.stack.pop();
    if (s) this.st = s;
  }

  private pt(x: number, y: number): [number, number] {
    const m = this.st.m;
    return [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]];
  }
  private scaleFactor(): number {
    const m = this.st.m;
    return Math.sqrt(Math.abs(m[0] * m[3] - m[1] * m[2])) || 1;
  }

  // -- paths
  beginPath() {
    this.path = [];
  }
  moveTo(x: number, y: number) {
    const [a, b] = this.pt(x, y);
    this.path.push(["M", a, b]);
  }
  lineTo(x: number, y: number) {
    const [a, b] = this.pt(x, y);
    if (this.path.length === 0) this.path.push(["M", a, b]);
    else this.path.push(["L", a, b]);
  }
  closePath() {
    this.path.push(["Z"]);
  }
  rect(x: number, y: number, w: number, h: number) {
    this.moveTo(x, y);
    this.lineTo(x + w, y);
    this.lineTo(x + w, y + h);
    this.lineTo(x, y + h);
    this.closePath();
  }
  arc(x: number, y: number, r: number, a0: number, a1: number) {
    this.ellipse(x, y, r, r, 0, a0, a1);
  }
  ellipse(x: number, y: number, rx: number, ry: number, _rot: number, a0: number, a1: number) {
    const full = Math.abs(a1 - a0) >= Math.PI * 2 - 1e-9;
    const steps = full ? 48 : Math.max(4, Math.ceil((Math.abs(a1 - a0) / (Math.PI * 2)) * 48));
    for (let i = 0; i <= steps; i++) {
      const t = a0 + ((a1 - a0) * i) / steps;
      const px = x + rx * Math.cos(t);
      const py = y + ry * Math.sin(t);
      if (i === 0 && (this.path.length === 0 || full)) this.moveTo(px, py);
      else this.lineTo(px, py);
    }
    if (full) this.closePath();
  }
  arcTo(x1: number, y1: number) {
    this.lineTo(x1, y1);
  }
  clip() {
    this.st.clip = [...this.st.clip, [...this.path]];
  }

  fill() {
    if (!this.path.length) return;
    const s = this.st;
    this.ops.push({ kind: "fill", path: this.path, color: s.fillStyle, alpha: s.globalAlpha, width: 0, dash: [], join: s.lineJoin, cap: s.lineCap, clip: s.clip });
    this.path = [...this.path];
  }
  stroke() {
    if (!this.path.length) return;
    const s = this.st;
    const k = this.scaleFactor();
    this.ops.push({ kind: "stroke", path: this.path, color: s.strokeStyle, alpha: s.globalAlpha, width: s.lineWidth * k, dash: s.dash.map((d) => d * k), join: s.lineJoin, cap: s.lineCap, clip: s.clip });
    this.path = [...this.path];
  }
  fillRect(x: number, y: number, w: number, h: number) {
    const saved = this.path;
    this.path = [];
    this.rect(x, y, w, h);
    this.fill();
    this.path = saved;
  }
  strokeRect(x: number, y: number, w: number, h: number) {
    const saved = this.path;
    this.path = [];
    this.rect(x, y, w, h);
    this.stroke();
    this.path = saved;
  }
  clearRect() {}

  // -- text
  measureText(text: string): TextMetrics {
    if (!measurer && typeof document !== "undefined") measurer = document.createElement("canvas").getContext("2d");
    if (measurer) {
      measurer.font = this.st.font;
      return measurer.measureText(text);
    }
    const px = parseFont(this.st.font).size;
    return { width: text.length * px * 0.55 } as TextMetrics;
  }
  fillText(text: string, x: number, y: number) {
    const s = this.st;
    const f = parseFont(s.font);
    const align = s.textAlign === "center" ? "middle" : s.textAlign === "right" || s.textAlign === "end" ? "end" : "start";
    this.ops.push({
      kind: "text",
      text,
      m: [...s.m] as M,
      x,
      y,
      size: f.size,
      weight: f.weight,
      family: f.family,
      align,
      baseline: s.textBaseline,
      color: s.fillStyle,
      alpha: s.globalAlpha,
      width: this.measureText(text).width,
      clip: s.clip,
    });
  }
}

// ---------------------------------------------------------------- SVG

const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const d = (path: Seg[]) => path.map((s) => (s[0] === "Z" ? "Z" : `${s[0]}${n2(s[1])} ${n2(s[2])}`)).join("");

/** The display list as an SVG document. */
export function toSvg(rec: RecordingContext): string {
  const defs: string[] = [];
  const clipIds = new Map<Seg[], string>();
  const clipAttr = (clip: Seg[][]) => {
    if (!clip.length) return "";
    const c = clip[clip.length - 1];
    let id = clipIds.get(c);
    if (!id) {
      id = `c${clipIds.size + 1}`;
      clipIds.set(c, id);
      defs.push(`<clipPath id="${id}"><path d="${d(c)}"/></clipPath>`);
    }
    return ` clip-path="url(#${id})"`;
  };
  const colour = (c: string, alpha: number) => {
    const p = parseCss(c);
    const a = p.a * alpha;
    return { c: `rgb(${p.r},${p.g},${p.b})`, a };
  };
  const out: string[] = [];
  for (const op of rec.ops) {
    if (op.kind === "text") {
      const { c, a } = colour(op.color, op.alpha);
      const base = op.baseline === "middle" ? "central" : op.baseline === "top" || op.baseline === "hanging" ? "hanging" : op.baseline === "bottom" ? "text-after-edge" : "alphabetic";
      out.push(
        `<text transform="matrix(${op.m.map(n2).join(" ")})" x="${n2(op.x)}" y="${n2(op.y)}" fill="${c}"${a < 1 ? ` fill-opacity="${n2(a)}"` : ""} font-family="${esc(op.family)}" font-size="${op.size}" font-weight="${op.weight}" text-anchor="${op.align}" dominant-baseline="${base}"${clipAttr(op.clip)}>${esc(op.text)}</text>`,
      );
      continue;
    }
    const { c, a } = colour(op.color, op.alpha);
    if (op.kind === "fill") {
      out.push(`<path d="${d(op.path)}" fill="${c}"${a < 1 ? ` fill-opacity="${n2(a)}"` : ""}${clipAttr(op.clip)}/>`);
    } else {
      const dash = op.dash.length ? ` stroke-dasharray="${op.dash.map(n2).join(" ")}"` : "";
      out.push(
        `<path d="${d(op.path)}" fill="none" stroke="${c}"${a < 1 ? ` stroke-opacity="${n2(a)}"` : ""} stroke-width="${n2(op.width)}" stroke-linejoin="${op.join}" stroke-linecap="${op.cap}"${dash}${clipAttr(op.clip)}/>`,
      );
    }
  }
  return `<?xml version="1.0" encoding="UTF-8"?>\n<svg xmlns="http://www.w3.org/2000/svg" width="${rec.width}" height="${rec.height}" viewBox="0 0 ${rec.width} ${rec.height}"><defs>${defs.join("")}</defs>\n${out.join("\n")}\n</svg>\n`;
}

// ---------------------------------------------------------------- PDF

/** WinAnsi bytes for the standard Helvetica fonts; characters outside it get close stand-ins. */
const WIN_ANSI: Record<string, number> = { "µ": 0xb5, "°": 0xb0, "·": 0xb7, "…": 0x85, "–": 0x96, "—": 0x97, "±": 0xb1, "×": 0xd7, "²": 0xb2, "³": 0xb3, "Ω": 0x57 };
const STAND_INS: Record<string, string> = { "−": "-", "Δ": "D", "∠": "<", "▲": "^", "▼": "v", "₂": "2", "₁": "1", "▸": ">", "Ω": "Ohm", "√": "sqrt", "\u2009": " " };

export function pdfText(s: string): string {
  let out = "";
  for (const ch of s) {
    const rep = STAND_INS[ch];
    if (rep !== undefined && WIN_ANSI[ch] === undefined) {
      out += pdfText(rep);
      continue;
    }
    const code = WIN_ANSI[ch] ?? ch.charCodeAt(0);
    if (code > 255) out += "?";
    else if (ch === "(" || ch === ")" || ch === "\\") out += `\\${ch}`;
    else if (code < 32 || code > 126) out += `\\${code.toString(8).padStart(3, "0")}`;
    else out += ch;
  }
  return out;
}

/**
 * The display list as a one-page vector PDF (PDF 1.4, uncompressed, the
 * standard Helvetica fonts). One CSS px is 0.75 pt, so a 1200 px-wide plot
 * is a 12.5-inch page; viewers scale it to fit.
 */
export function toPdf(rec: RecordingContext, title = "Plot"): Uint8Array {
  const W = n2(rec.width * 0.75);
  const H = n2(rec.height * 0.75);
  const c: string[] = [];
  const gstates = new Map<string, string>();
  const gs = (fill: number, stroke: number) => {
    const key = `${n2(fill)}/${n2(stroke)}`;
    let name = gstates.get(key);
    if (!name) {
      name = `GS${gstates.size + 1}`;
      gstates.set(key, name);
    }
    return name;
  };
  // Device px (y down) → PDF points (y up).
  c.push(`0.75 0 0 -0.75 0 ${H} cm`);
  const pathOps = (path: Seg[]) => path.map((s) => (s[0] === "Z" ? "h" : `${n2(s[1])} ${n2(s[2])} ${s[0] === "M" ? "m" : "l"}`)).join("\n");
  const rgb = (col: string) => {
    const p = parseCss(col);
    return { s: `${n2(p.r / 255)} ${n2(p.g / 255)} ${n2(p.b / 255)}`, a: p.a };
  };
  const capCode = { butt: 0, round: 1, square: 2 } as const;
  const joinCode = { miter: 0, round: 1, bevel: 2 } as const;
  for (const op of rec.ops) {
    c.push("q");
    for (const clip of op.clip) c.push(`${pathOps(clip)}\nW n`);
    const col = rgb(op.color);
    const a = col.a * op.alpha;
    if (a <= 0) {
      c.push("Q");
      continue;
    }
    if (a < 1) c.push(`/${gs(a, a)} gs`);
    if (op.kind === "text") {
      const f = /bold|[6-9]00/.test(op.weight) ? "F2" : "F1";
      const dx = op.align === "middle" ? -op.width / 2 : op.align === "end" ? -op.width : 0;
      const dy = op.baseline === "middle" ? op.size * 0.35 : op.baseline === "top" || op.baseline === "hanging" ? op.size * 0.78 : op.baseline === "bottom" ? -op.size * 0.22 : 0;
      // Text space: y up in glyph space, so flip y back inside the y-down page.
      const m = op.m;
      const tx = op.x + dx;
      const ty = op.y + dy;
      const tm = [m[0], m[1], -m[2], -m[3], m[0] * tx + m[2] * ty + m[4], m[1] * tx + m[3] * ty + m[5]];
      c.push(`${col.s} rg\nBT /${f} ${n2(op.size)} Tf ${tm.map((v) => n2(v)).join(" ")} Tm (${pdfText(op.text)}) Tj ET`);
    } else if (op.kind === "fill") {
      c.push(`${col.s} rg\n${pathOps(op.path)}\nf`);
    } else {
      c.push(`${col.s} RG ${n2(op.width)} w ${capCode[op.cap] ?? 0} J ${joinCode[op.join] ?? 0} j [${op.dash.map(n2).join(" ")}] 0 d\n${pathOps(op.path)}\nS`);
    }
    c.push("Q");
  }
  const content = c.join("\n");
  const enc = new TextEncoder();
  const gsDict = [...gstates].map(([k, name]) => {
    const [fa, sa] = k.split("/");
    return `/${name} << /Type /ExtGState /ca ${fa} /CA ${sa} >>`;
  });
  const objs = [
    "<< /Type /Catalog /Pages 2 0 R >>",
    "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${W} ${H}] /Resources << /Font << /F1 5 0 R /F2 6 0 R >> /ExtGState << ${gsDict.join(" ")} >> >> /Contents 4 0 R >>`,
    `<< /Length ${enc.encode(content).length} >>\nstream\n${content}\nendstream`,
    "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
    "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>",
    `<< /Title (${pdfText(title)}) /Producer (TurboSpice) >>`,
  ];
  // Offsets count bytes: everything we write is ASCII except the binary comment line.
  const header = new Uint8Array([...enc.encode("%PDF-1.4\n%"), 0xe2, 0xe3, 0xcf, 0xd3, 0x0a]);
  const offsets: number[] = [];
  let pos = header.length;
  const parts: string[] = [];
  objs.forEach((o, i) => {
    offsets.push(pos);
    const s = `${i + 1} 0 obj\n${o}\nendobj\n`;
    parts.push(s);
    pos += enc.encode(s).length;
  });
  const xref = `xref\n0 ${objs.length + 1}\n0000000000 65535 f \n${offsets.map((o) => `${String(o).padStart(10, "0")} 00000 n \n`).join("")}`;
  const trailer = `trailer\n<< /Size ${objs.length + 1} /Root 1 0 R /Info 7 0 R >>\nstartxref\n${pos}\n%%EOF\n`;
  const tail = enc.encode(parts.join("") + xref + trailer);
  const out = new Uint8Array(header.length + tail.length);
  out.set(header, 0);
  out.set(tail, header.length);
  return out;
}
