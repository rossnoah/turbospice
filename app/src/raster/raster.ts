/**
 * SVG → PNG and SVG pages → vector PDF through `raster.wasm`
 * (crates/tspice-raster: resvg and svg2pdf with a bundled Arial-metric
 * font), fetched on the first call.
 *
 * PNG and PDF export go through here rather than a canvas because browsers
 * can refuse to read pixels back from one: Firefox with
 * `privacy.resistFingerprinting` (or canvas randomisation) hands back a
 * placeholder or noisy image instead. Converting our own SVG also makes the
 * files identical on every platform.
 *
 * Both resolve null when the module isn't available (a desktop or dev build
 * made without `pnpm build:raster`); callers then fall back to a canvas.
 */

interface Exports {
  memory: WebAssembly.Memory;
  raster_alloc(len: number): number;
  raster_free(ptr: number, len: number): void;
  raster_svg_to_png(ptr: number, len: number, scale: number): number;
  raster_svgs_to_pdf(ptr: number, len: number, pageWidth: number, pageHeight: number, margin: number): number;
  raster_out_ptr(): number;
  raster_out_len(): number;
}

let module: Promise<Exports | null> | null = null;

function load(): Promise<Exports | null> {
  module ??= (async () => {
    try {
      const r = await fetch(`${import.meta.env.BASE_URL}tspice/raster.wasm`);
      if (!r.ok) return null;
      const { instance } = await WebAssembly.instantiate(await r.arrayBuffer(), {});
      return instance.exports as unknown as Exports;
    } catch {
      return null;
    }
  })();
  return module;
}

/** Copy `input` into the module, run `f` on it and return its output; throws its error text. */
async function call(input: string, what: string, f: (x: Exports, ptr: number, len: number) => number): Promise<Uint8Array<ArrayBuffer> | null> {
  const x = await load();
  if (!x) return null;
  const bytes = new TextEncoder().encode(input);
  const p = x.raster_alloc(bytes.length);
  new Uint8Array(x.memory.buffer, p, bytes.length).set(bytes);
  let status: number;
  try {
    status = f(x, p, bytes.length);
  } catch (e) {
    // A Rust panic traps: drop the instance and start fresh next time.
    module = null;
    throw new Error(`${what} crashed: ${e instanceof Error ? e.message : String(e)}`, { cause: e });
  }
  x.raster_free(p, bytes.length);
  const out = new Uint8Array(x.memory.buffer, x.raster_out_ptr(), x.raster_out_len()).slice();
  if (status !== 0) throw new Error(new TextDecoder().decode(out));
  return out;
}

/** PNG bytes of an SVG document at `scale` pixels per SVG pixel; null when the rasteriser isn't available. Throws when rendering fails. */
export function svgToPng(svg: string, scale = 1): Promise<Uint8Array<ArrayBuffer> | null> {
  return call(svg, "PNG rendering", (x, p, n) => x.raster_svg_to_png(p, n, scale));
}

export interface PdfPaper {
  /** Page size and margin in points (1/72 in). */
  pageWidth: number;
  pageHeight: number;
  margin: number;
}

/**
 * A vector PDF with one page per SVG document, each scaled to fit inside the
 * margins and centred; null when the module isn't available. Throws when
 * conversion fails.
 */
export function svgsToPdf(pages: string[], paper: PdfPaper, title = ""): Promise<Uint8Array<ArrayBuffer> | null> {
  // NUL-separated: the title, then the pages (neither contains NUL).
  const input = [title, ...pages].map((s) => s.replace(/\0/g, "")).join("\0");
  return call(input, "PDF export", (x, p, n) => x.raster_svgs_to_pdf(p, n, paper.pageWidth, paper.pageHeight, paper.margin));
}
