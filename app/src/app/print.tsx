/**
 * Print, Print Preview and Export PDF.
 *
 * The active document is rendered at full extent as SVG pages (schematics
 * and symbols through the schematic renderer, plots through the plot image
 * recorder, netlists as text pages), in print colours, optionally in black
 * and white and with a title block. Export PDF turns those pages into a
 * vector PDF in raster.wasm (svg2pdf), which works the same in the browser
 * and the desktop app. Print puts the pages in a print-only layer and calls
 * the browser's print, so the shell (ribbon, docks) never reaches the paper.
 *
 * Nothing here reads pixels back from a canvas: browsers can block that
 * (Firefox's `privacy.resistFingerprinting` and canvas randomisation), which
 * once made Export PDF save a placeholder image. Only builds without
 * raster.wasm fall back to drawing the SVG into a canvas for a JPEG PDF.
 *
 * Extension point: a document may implement `printPages(opts)` to render its
 * own pages.
 */
import { Download, Printer } from "lucide-react";
import { useEffect, useState, type JSX } from "react";
import { basename, bridge } from "../bridge";
import type { Schematic } from "../model/schematic";
import { NetlistController } from "../netlist";
import { SchematicController } from "../schematic";
import { SvgContext } from "../schematic/exportImage";
import { emptyOverlay, renderScene } from "../schematic/render";
import { buildScene, type Scene } from "../schematic/scene";
import { SymbolLibrary } from "../schematic/symbols";
import { settings, updateSettings } from "../settings/settings";
import { withTheme } from "../styles/theme";
import { Dialog, openModal } from "../ui/modal";
import { notify } from "../ui/toast";
import type { DocController } from "../workspace/types";
import { workspace } from "../workspace/workspace";
import { svgsToPdf } from "../raster/raster";
import { WaveformController } from "../waveform/controller";
import { recordPlot } from "../waveform/exportImage";
import { parseCss, toSvg } from "../waveform/vector";
import { buildPdf, dataUrlBytes, PAGE_SIZES } from "./printPdf";

export interface PrintOptions {
  orientation: "auto" | "portrait" | "landscape";
  paper: "letter" | "a4";
  monochrome: boolean;
  titleBlock: boolean;
  /** Pixels per schematic unit of the rendered image (sharpness). */
  scale: number;
}

export const defaultPrintOptions = (): PrintOptions => ({
  orientation: "auto",
  paper: "letter",
  monochrome: settings.get().printMonochrome,
  titleBlock: true,
  scale: 3,
});

/** One page: an SVG document of `width` × `height` px. */
export interface PrintPage {
  svg: string;
  width: number;
  height: number;
}

/** Documents that render their own print pages. */
interface Printable {
  printPages(opts: PrintOptions): Promise<PrintPage[]>;
}

const MAX_PX = 4200;

/** Image size and view transform that fit a scene's extent (with padding) at `scale`, at most `maxPx` on a side. */
function fitScene(scene: Scene, scale: number, maxPx: number): { w: number; h: number; s: number; ox: number; oy: number } {
  const pad = 32;
  const b = scene.bounds;
  const empty = !(b.x1 > b.x0 && b.y1 > b.y0);
  const x0 = (empty ? 0 : b.x0) - pad;
  const y0 = (empty ? 0 : b.y0) - pad;
  const bw = (empty ? 400 : b.x1 - b.x0) + 2 * pad;
  const bh = (empty ? 300 : b.y1 - b.y0) + 2 * pad;
  const s = Math.min(scale, maxPx / Math.max(bw, bh));
  return { w: Math.max(1, Math.ceil(bw * s)), h: Math.max(1, Math.ceil(bh * s)), s, ox: -x0 * s, oy: -y0 * s };
}

function drawFitted(ctx: CanvasRenderingContext2D, scene: Scene, f: ReturnType<typeof fitScene>): void {
  withTheme("light", () => renderScene(ctx, { w: f.w, h: f.h, dpr: 1 }, scene, { scale: f.s, ox: f.ox, oy: f.oy }, emptyOverlay(), { grid: false, unconnPins: false, anchors: false }));
}

/** A scene's extent (print colours, no grid or editing marks) as an SVG document. */
export function renderSceneSvg(scene: Scene, scale: number, maxPx = MAX_PX): string {
  const f = fitScene(scene, scale, maxPx);
  const svg = new SvgContext(f.w, f.h);
  drawFitted(svg as unknown as CanvasRenderingContext2D, scene, f);
  // renderScene paints its own background.
  return svg.toString("none");
}

/**
 * Render a schematic that isn't open (examples gallery thumbnails) as an SVG
 * document: shown as an image, it needs no canvas readback, which browsers
 * can block (Firefox's `privacy.resistFingerprinting`).
 */
export async function renderSchematicSvgDoc(sch: Schematic, opts: { scale?: number; maxPx?: number; schematicDir?: string | null } = {}): Promise<string> {
  const lib = new SymbolLibrary(() => opts.schematicDir ?? null);
  await Promise.all(sch.symbols.map((s) => lib.load(s.name)));
  return renderSceneSvg(buildScene(sch, lib.get), opts.scale ?? 2, opts.maxPx ?? MAX_PX);
}

const esc = (t: string) => t.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** Black and white: anything darker than near-white becomes a shade of black. */
export function monochromeColor(c: string): string {
  const v = c.trim();
  if (!v || v === "none" || v.startsWith("url(") || v === "currentColor") return c;
  const p = parseCss(v);
  const lum = 0.299 * p.r + 0.587 * p.g + 0.114 * p.b;
  const g = lum > 235 ? 255 : Math.round(lum * 0.3);
  return `rgb(${g},${g},${g})`;
}

/** An SVG document with every fill and stroke colour made black and white. */
export function monochromeSvg(svg: string): string {
  return svg.replace(/\b(fill|stroke|stop-color)="([^"]*)"/g, (_, attr: string, c: string) => `${attr}="${monochromeColor(c)}"`);
}

/** The content of an SVG document without its XML declaration, for nesting. */
const svgBody = (svg: string) => svg.replace(/^\s*<\?xml[^>]*\?>\s*/, "");

function paperAspect(opts: PrintOptions, w: number, h: number): { pw: number; ph: number } {
  const p = PAGE_SIZES[opts.paper];
  const landscape = opts.orientation === "landscape" || (opts.orientation === "auto" && w > h);
  return landscape ? { pw: p.h, ph: p.w } : { pw: p.w, ph: p.h };
}

/** White page background plus an optional title block strip at the bottom. */
export function finishPage(img: PrintPage, label: string, opts: PrintOptions, page: number, pages: number, date = new Date()): PrintPage {
  const strip = opts.titleBlock ? Math.max(36, Math.round(img.height * 0.045)) : 0;
  const w = img.width;
  const h = img.height + strip;
  const parts = [`<rect width="${w}" height="${h}" fill="#ffffff"/>`, svgBody(img.svg)];
  if (strip) {
    const y = img.height;
    const lw = Math.max(1, strip / 30);
    const fs = Math.round(strip * 0.42);
    const ty = y + strip / 2;
    const right = `${date.toLocaleDateString()}  ·  ${pages > 1 ? `page ${page} of ${pages}  ·  ` : ""}TurboSpice`;
    // Keep the label inside 60% of the width (about 0.55 em per character).
    const room = Math.floor((w * 0.6) / (fs * 0.55));
    const name = label.length > room ? `…${label.slice(label.length - room + 1)}` : label;
    parts.push(
      `<rect x="${lw * 1.5}" y="${y + lw * 1.5}" width="${w - 3 * lw}" height="${strip - 3 * lw}" fill="none" stroke="#222222" stroke-width="${lw}"/>`,
      `<text x="${strip * 0.4}" y="${ty}" font-family="Arial, sans-serif" font-size="${fs}" font-weight="600" fill="#111111" dominant-baseline="central" xml:space="preserve">${esc(name)}</text>`,
      `<text x="${w - strip * 0.4}" y="${ty}" font-family="Arial, sans-serif" font-size="${fs}" fill="#111111" text-anchor="end" dominant-baseline="central" xml:space="preserve">${esc(right)}</text>`,
    );
  }
  let svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">\n${parts.join("\n")}\n</svg>\n`;
  if (opts.monochrome) svg = monochromeSvg(svg);
  return { svg, width: w, height: h };
}

export function netlistPages(text: string, opts: PrintOptions): PrintPage[] {
  const lines = text.replace(/\r\n?/g, "\n").split("\n");
  const p = PAGE_SIZES[opts.paper];
  const portrait = opts.orientation !== "landscape";
  const pw = (portrait ? p.w : p.h) * 2;
  const ph = (portrait ? p.h : p.w) * 2;
  const fs = 18;
  const lh = Math.round(fs * 1.35);
  const per = Math.floor((ph - 80) / lh);
  const h = ph - (opts.titleBlock ? 40 : 0);
  const out: PrintPage[] = [];
  for (let i = 0; i < Math.max(1, lines.length); i += per) {
    const rows = lines
      .slice(i, i + per)
      .map((l, j) => `<text x="40" y="${40 + j * lh}" dominant-baseline="hanging" xml:space="preserve">${esc(l.replace(/\t/g, "    "))}</text>`);
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${pw}" height="${h}" viewBox="0 0 ${pw} ${h}">\n<rect width="${pw}" height="${h}" fill="#ffffff"/>\n<g font-family="Menlo, Consolas, monospace" font-size="${fs}" fill="#111111">\n${rows.join("\n")}\n</g>\n</svg>\n`;
    out.push({ svg, width: pw, height: h });
  }
  return out;
}

/** Render the pages of a document for printing or PDF. */
export async function printPages(doc: DocController, opts: PrintOptions): Promise<PrintPage[]> {
  let raw: PrintPage[];
  const own = doc as unknown as Partial<Printable>;
  if (typeof own.printPages === "function") raw = await own.printPages(opts);
  else if (doc instanceof SchematicController) {
    await Promise.all(doc.schematic.symbols.map((s) => doc.loadSymbol(s.name)));
    const f = fitScene(doc.scene(), opts.scale, MAX_PX);
    raw = [{ svg: renderSceneSvg(doc.scene(), opts.scale), width: f.w, height: f.h }];
  } else if (doc instanceof NetlistController) raw = netlistPages(doc.text(), opts);
  else if (doc instanceof WaveformController) {
    const rec = recordPlot(doc, { format: "svg", palette: "print" });
    raw = [{ svg: toSvg(rec), width: rec.width, height: rec.height }];
  } else raw = [];
  const label = doc.path ?? doc.title();
  return raw.map((c, i) => finishPage(c, label, opts, i + 1, raw.length));
}

/** A blob URL showing a page (for `<img>`); revoke it when done. */
const pageUrl = (p: PrintPage) => URL.createObjectURL(new Blob([p.svg], { type: "image/svg+xml" }));

/** JPEG bytes of a page drawn into a canvas: only for builds without raster.wasm. */
async function pageJpeg(p: PrintPage): Promise<Uint8Array> {
  const url = pageUrl(p);
  try {
    const img = new Image();
    img.src = url;
    await img.decode();
    const scale = Math.min(2, 4200 / Math.max(p.width, p.height));
    const c = document.createElement("canvas");
    c.width = Math.max(1, Math.round(p.width * scale));
    c.height = Math.max(1, Math.round(p.height * scale));
    const ctx = c.getContext("2d");
    if (!ctx) throw new Error("no 2D canvas available");
    ctx.drawImage(img, 0, 0, c.width, c.height);
    return dataUrlBytes(c.toDataURL("image/jpeg", 0.92));
  } finally {
    URL.revokeObjectURL(url);
  }
}

const PDF_MARGIN = 28;

/** PDF bytes for the given pages: vector through raster.wasm, else JPEG pages. */
export async function pagesToPdf(pages: PrintPage[], opts: PrintOptions, title?: string): Promise<Uint8Array> {
  const first = pages[0];
  const { pw, ph } = paperAspect(opts, first?.width ?? 1, first?.height ?? 1);
  const pdf = await svgsToPdf(
    pages.map((p) => p.svg),
    { pageWidth: pw, pageHeight: ph, margin: PDF_MARGIN },
    title,
  );
  if (pdf) return pdf;
  const jpegs = await Promise.all(pages.map(pageJpeg));
  return buildPdf(
    pages.map((p, i) => {
      const scale = Math.min(2, 4200 / Math.max(p.width, p.height));
      return { jpeg: jpegs[i], width: Math.max(1, Math.round(p.width * scale)), height: Math.max(1, Math.round(p.height * scale)) };
    }),
    { pageWidth: pw, pageHeight: ph, margin: PDF_MARGIN, title },
  );
}

function pdfName(doc: DocController): string {
  const base = doc.path ?? doc.title();
  return base.replace(/\.[^./\\]+$/, "") + ".pdf";
}

export async function exportPdf(doc: DocController | null = workspace.activeDoc(), opts: PrintOptions = defaultPrintOptions()): Promise<string | null> {
  if (!doc) return null;
  const pages = await printPages(doc, opts);
  if (!pages.length) {
    notify(`${doc.title()} has nothing to print yet`, "warn");
    return null;
  }
  const path = await bridge.saveDialog({ title: "Export PDF", filters: [{ name: "PDF", extensions: ["pdf"] }], defaultPath: pdfName(doc), export: true });
  if (!path) return null;
  await bridge.writeFile(path, await pagesToPdf(pages, opts, doc.title()));
  notify(`Exported ${basename(path)}`, "success", 2200);
  return path;
}

/** Print through the browser: pages go into a print-only layer; the shell is hidden by print CSS. */
export function printSvgPages(pages: PrintPage[], opts: PrintOptions): void {
  const layer = document.createElement("div");
  layer.className = "ts-print-layer";
  const style = document.createElement("style");
  const landscape = opts.orientation === "landscape" || (opts.orientation === "auto" && pages[0] && pages[0].width > pages[0].height);
  style.textContent = `@media print {
  @page { size: ${opts.paper === "a4" ? "A4" : "letter"} ${landscape ? "landscape" : "portrait"}; margin: 10mm; }
  body > *:not(.ts-print-layer) { display: none !important; }
  .ts-print-layer { display: block !important; }
  .ts-print-layer img { display: block; max-width: 100%; max-height: 100vh; margin: 0 auto; page-break-after: always; }
}
@media screen { .ts-print-layer { display: none; } }`;
  layer.appendChild(style);
  const urls = pages.map(pageUrl);
  const imgs = urls.map((url) => {
    const img = document.createElement("img");
    img.src = url;
    layer.appendChild(img);
    return img;
  });
  document.body.appendChild(layer);
  let done = false;
  const cleanup = () => {
    if (done) return;
    done = true;
    layer.remove();
    urls.forEach((u) => URL.revokeObjectURL(u));
    window.removeEventListener("afterprint", cleanup);
  };
  window.addEventListener("afterprint", cleanup);
  // Print once the page images have decoded.
  void Promise.allSettled(imgs.map((i) => i.decode())).then(() =>
    requestAnimationFrame(() => {
      window.print();
      setTimeout(cleanup, 60_000);
    }),
  );
}

function PrintDialog({ doc, onClose }: { doc: DocController; onClose: () => void }): JSX.Element {
  const [opts, setOpts] = useState<PrintOptions>(defaultPrintOptions);
  const [pages, setPages] = useState<PrintPage[] | null>(null);
  const [preview, setPreview] = useState<string[]>([]);
  useEffect(() => {
    let live = true;
    let urls: string[] = [];
    void printPages(doc, opts).then((p) => {
      if (!live) return;
      urls = p.map(pageUrl);
      setPages(p);
      setPreview(urls);
    });
    return () => {
      live = false;
      urls.forEach((u) => URL.revokeObjectURL(u));
    };
  }, [doc, opts]);
  const set = (patch: Partial<PrintOptions>) => {
    setOpts((o) => ({ ...o, ...patch }));
    if (patch.monochrome !== undefined) updateSettings({ printMonochrome: patch.monochrome });
  };
  const sheet = pages?.[0] ? paperAspect(opts, pages[0].width, pages[0].height) : { pw: 792, ph: 612 };
  return (
    <Dialog
      title={`Print – ${doc.title()}`}
      onClose={onClose}
      width={880}
      className="ts-print-dialog"
      footer={
        <>
          <span className="ts-dim grow">{pages ? `${pages.length} page${pages.length === 1 ? "" : "s"}` : "Rendering…"}</span>
          <button className="ts-btn" onClick={onClose}>
            Close
          </button>
          <button
            className="ts-btn"
            disabled={!pages?.length}
            onClick={async () => {
              const p = await exportPdf(doc, opts);
              if (p) onClose();
            }}
          >
            <Download size={14} /> Export PDF…
          </button>
          <button
            className="ts-btn primary"
            disabled={!pages?.length}
            onClick={() => {
              if (pages) printSvgPages(pages, opts);
              onClose();
            }}
          >
            <Printer size={14} /> Print…
          </button>
        </>
      }
    >
      <div className="ts-print">
        <div className="ts-print-options">
          <label className="ts-field">
            <span>Orientation</span>
            <select className="ts-input" value={opts.orientation} onChange={(e) => set({ orientation: e.target.value as PrintOptions["orientation"] })}>
              <option value="auto">Automatic</option>
              <option value="landscape">Landscape</option>
              <option value="portrait">Portrait</option>
            </select>
          </label>
          <label className="ts-field">
            <span>Paper</span>
            <select className="ts-input" value={opts.paper} onChange={(e) => set({ paper: e.target.value as PrintOptions["paper"] })}>
              <option value="letter">Letter</option>
              <option value="a4">A4</option>
            </select>
          </label>
          <label className="ts-check">
            <input type="checkbox" checked={opts.monochrome} onChange={(e) => set({ monochrome: e.target.checked })} />
            Black and white
          </label>
          <label className="ts-check">
            <input type="checkbox" checked={opts.titleBlock} onChange={(e) => set({ titleBlock: e.target.checked })} />
            Title block (file, date)
          </label>
        </div>
        <div className="ts-print-preview" aria-label="Print preview">
          {preview.map((src, i) => (
            <div key={i} className="ts-print-sheet" style={{ aspectRatio: `${sheet.pw} / ${sheet.ph}` }}>
              <img src={src} alt={`Page ${i + 1}`} />
            </div>
          ))}
        </div>
      </div>
    </Dialog>
  );
}

/** File > Print / Print Preview: options, a live preview, then Print or Export PDF. */
export function openPrintDialog(doc: DocController | null = workspace.activeDoc()): Promise<void> {
  if (!doc) return Promise.resolve();
  return openModal<void>((close) => <PrintDialog doc={doc} onClose={() => close()} />);
}
