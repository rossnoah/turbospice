/**
 * Print, Print Preview and Export PDF.
 *
 * The active document is rendered at full extent into an off-screen canvas
 * (schematics and symbols through the schematic renderer, plots from their
 * canvases, netlists as text pages), in print colours, optionally in black
 * and white and with a title block. Export PDF writes those page images into
 * a PDF (printPdf.ts), which works the same in the browser and the desktop
 * app. Print puts the pages in a print-only layer and calls the browser's
 * print, so the shell (ribbon, docks) never reaches the paper.
 *
 * Extension point: a document may implement `printPages(opts)` to render its
 * own pages (the waveform viewer's plot image API, P1-47).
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

/** Documents that render their own print pages. */
interface Printable {
  printPages(opts: PrintOptions): Promise<HTMLCanvasElement[]>;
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

/** Fit a scene's extent into a canvas (print colours, no grid or editing marks). */
export function renderSceneImage(scene: Scene, scale: number, maxPx = MAX_PX): HTMLCanvasElement {
  const f = fitScene(scene, scale, maxPx);
  const canvas = document.createElement("canvas");
  canvas.width = f.w;
  canvas.height = f.h;
  const ctx = canvas.getContext("2d");
  if (ctx) drawFitted(ctx, scene, f);
  return canvas;
}

/** The same image as `renderSceneImage`, as an SVG document. */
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

/** Black and white: anything darker than near-white becomes a shade of black. */
export function toMonochrome(canvas: HTMLCanvasElement): void {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const img = ctx.getImageData(0, 0, canvas.width, canvas.height);
  const d = img.data;
  for (let i = 0; i < d.length; i += 4) {
    const lum = 0.299 * d[i] + 0.587 * d[i + 1] + 0.114 * d[i + 2];
    const v = lum > 235 ? 255 : Math.round(lum * 0.3);
    d[i] = d[i + 1] = d[i + 2] = v;
  }
  ctx.putImageData(img, 0, 0);
}

function paperAspect(opts: PrintOptions, w: number, h: number): { pw: number; ph: number } {
  const p = PAGE_SIZES[opts.paper];
  const landscape = opts.orientation === "landscape" || (opts.orientation === "auto" && w > h);
  return landscape ? { pw: p.h, ph: p.w } : { pw: p.w, ph: p.h };
}

/** White page background plus an optional title block strip at the bottom. */
function finishPage(img: HTMLCanvasElement, doc: DocController, opts: PrintOptions, page: number, pages: number): HTMLCanvasElement {
  const strip = opts.titleBlock ? Math.max(36, Math.round(img.height * 0.045)) : 0;
  const out = document.createElement("canvas");
  out.width = img.width;
  out.height = img.height + strip;
  const ctx = out.getContext("2d")!;
  ctx.fillStyle = "#ffffff";
  ctx.fillRect(0, 0, out.width, out.height);
  ctx.drawImage(img, 0, 0);
  if (strip) {
    const y = img.height;
    ctx.strokeStyle = "#222";
    ctx.lineWidth = Math.max(1, strip / 30);
    ctx.strokeRect(ctx.lineWidth, y + ctx.lineWidth, out.width - 2 * ctx.lineWidth, strip - 2 * ctx.lineWidth);
    ctx.fillStyle = "#111";
    const fs = Math.round(strip * 0.42);
    ctx.font = `600 ${fs}px Arial, sans-serif`;
    ctx.textBaseline = "middle";
    ctx.fillText(doc.path ?? doc.title(), strip * 0.4, y + strip / 2, out.width * 0.6);
    ctx.font = `${fs}px Arial, sans-serif`;
    ctx.textAlign = "right";
    const right = `${new Date().toLocaleDateString()}  ·  ${pages > 1 ? `page ${page} of ${pages}  ·  ` : ""}TurboSpice`;
    ctx.fillText(right, out.width - strip * 0.4, y + strip / 2);
  }
  if (opts.monochrome) toMonochrome(out);
  return out;
}

function netlistPages(text: string, opts: PrintOptions): HTMLCanvasElement[] {
  const lines = text.replace(/\r\n?/g, "\n").split("\n");
  const p = PAGE_SIZES[opts.paper];
  const portrait = opts.orientation !== "landscape";
  const pw = (portrait ? p.w : p.h) * 2;
  const ph = (portrait ? p.h : p.w) * 2;
  const fs = 18;
  const lh = Math.round(fs * 1.35);
  const per = Math.floor((ph - 80) / lh);
  const out: HTMLCanvasElement[] = [];
  for (let i = 0; i < Math.max(1, lines.length); i += per) {
    const c = document.createElement("canvas");
    c.width = pw;
    c.height = ph - (opts.titleBlock ? 40 : 0);
    const ctx = c.getContext("2d")!;
    ctx.fillStyle = "#fff";
    ctx.fillRect(0, 0, c.width, c.height);
    ctx.fillStyle = "#111";
    ctx.font = `${fs}px Menlo, Consolas, monospace`;
    ctx.textBaseline = "top";
    lines.slice(i, i + per).forEach((l, j) => ctx.fillText(l.replace(/\t/g, "    "), 40, 40 + j * lh, pw - 80));
    out.push(c);
  }
  return out;
}

/** The plot canvases of a document's view, stacked (until the plot image API lands). */
function viewCanvases(doc: DocController): HTMLCanvasElement[] {
  const host = document.querySelector(`[data-doc-view="${doc.id}"]`);
  const cs = host ? [...host.querySelectorAll("canvas")].filter((c) => c.width > 0 && c.height > 0) : [];
  if (!cs.length) return [];
  const w = Math.max(...cs.map((c) => c.width));
  const h = cs.reduce((s, c) => s + c.height, 0);
  const out = document.createElement("canvas");
  out.width = w;
  out.height = h;
  const ctx = out.getContext("2d")!;
  ctx.fillStyle = "#fff";
  ctx.fillRect(0, 0, w, h);
  let y = 0;
  for (const c of cs) {
    ctx.drawImage(c, 0, y);
    y += c.height;
  }
  return [out];
}

/** Render the pages of a document for printing or PDF. */
export async function printPages(doc: DocController, opts: PrintOptions): Promise<HTMLCanvasElement[]> {
  let raw: HTMLCanvasElement[];
  const own = doc as unknown as Partial<Printable>;
  if (typeof own.printPages === "function") raw = await own.printPages(opts);
  else if (doc instanceof SchematicController) {
    await Promise.all(doc.schematic.symbols.map((s) => doc.loadSymbol(s.name)));
    raw = [renderSceneImage(doc.scene(), opts.scale)];
  } else if (doc instanceof NetlistController) raw = netlistPages(doc.text(), opts);
  else raw = viewCanvases(doc);
  return raw.map((c, i) => finishPage(c, doc, opts, i + 1, raw.length));
}

/** PDF bytes for the given pages. */
export function pagesToPdf(pages: HTMLCanvasElement[], opts: PrintOptions, title?: string): Uint8Array {
  const first = pages[0];
  const { pw, ph } = paperAspect(opts, first?.width ?? 1, first?.height ?? 1);
  return buildPdf(
    pages.map((c) => ({ jpeg: dataUrlBytes(c.toDataURL("image/jpeg", 0.92)), width: c.width, height: c.height })),
    { pageWidth: pw, pageHeight: ph, title },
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
  await bridge.writeFile(path, pagesToPdf(pages, opts, doc.title()));
  notify(`Exported ${basename(path)}`, "success", 2200);
  return path;
}

/** Print through the browser: pages go into a print-only layer; the shell is hidden by print CSS. */
export function printCanvases(pages: HTMLCanvasElement[], opts: PrintOptions): void {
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
  for (const c of pages) {
    const img = document.createElement("img");
    img.src = c.toDataURL("image/png");
    layer.appendChild(img);
  }
  document.body.appendChild(layer);
  const cleanup = () => {
    layer.remove();
    window.removeEventListener("afterprint", cleanup);
  };
  window.addEventListener("afterprint", cleanup);
  // Images decode asynchronously; print on the next frame.
  requestAnimationFrame(() => {
    window.print();
    setTimeout(cleanup, 60_000);
  });
}

function PrintDialog({ doc, onClose }: { doc: DocController; onClose: () => void }): JSX.Element {
  const [opts, setOpts] = useState<PrintOptions>(defaultPrintOptions);
  const [pages, setPages] = useState<HTMLCanvasElement[] | null>(null);
  const [preview, setPreview] = useState<string[]>([]);
  useEffect(() => {
    let live = true;
    void printPages(doc, opts).then((p) => {
      if (!live) return;
      setPages(p);
      setPreview(p.map((c) => c.toDataURL("image/png")));
    });
    return () => {
      live = false;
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
              if (pages) printCanvases(pages, opts);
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
