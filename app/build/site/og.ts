/**
 * Link-preview images for the example pages: a 1200 x 630 card with the
 * example's title, its schematic and its simulated plot, rasterised by
 * raster.wasm (the module the app exports PNGs with). Chat apps and social
 * sites don't draw SVG previews, so these have to be PNG.
 */
import { existsSync, readFileSync } from "node:fs";
import { RASTER_PATH } from "../raster";

const W = 1200;
const H = 630;
const esc = (t: string) => t.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

interface Raster {
  memory: WebAssembly.Memory;
  raster_alloc(len: number): number;
  raster_free(ptr: number, len: number): void;
  raster_svg_to_png(ptr: number, len: number, scale: number): number;
  raster_out_ptr(): number;
  raster_out_len(): number;
}

/** An SVG → PNG converter, or null when raster.wasm isn't built. */
export async function loadRaster(): Promise<((svg: string) => Uint8Array) | null> {
  if (!existsSync(RASTER_PATH)) return null;
  const { instance } = await WebAssembly.instantiate(readFileSync(RASTER_PATH), {});
  const x = instance.exports as unknown as Raster;
  return (svg) => {
    const bytes = new TextEncoder().encode(svg);
    const p = x.raster_alloc(bytes.length);
    new Uint8Array(x.memory.buffer, p, bytes.length).set(bytes);
    const status = x.raster_svg_to_png(p, bytes.length, 1);
    x.raster_free(p, bytes.length);
    const out = new Uint8Array(x.memory.buffer, x.raster_out_ptr(), x.raster_out_len()).slice();
    if (status !== 0) throw new Error(new TextDecoder().decode(out));
    return out;
  };
}

const sizeOf = (svg: string): [number, number] => {
  const m = /<svg[^>]*\bwidth="([\d.]+)"[^>]*\bheight="([\d.]+)"/.exec(svg);
  return m ? [Number(m[1]), Number(m[2])] : [100, 100];
};

/** `svg` as an `<image>` fitted inside the box, centred, on a white panel. */
function panel(svg: string, x: number, y: number, w: number, h: number): string {
  const pad = 14;
  const [sw, sh] = sizeOf(svg);
  const k = Math.min((w - 2 * pad) / sw, (h - 2 * pad) / sh);
  const iw = sw * k;
  const ih = sh * k;
  const href = `data:image/svg+xml;base64,${Buffer.from(svg).toString("base64")}`;
  return `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="14" fill="#fff"/>
<image href="${href}" x="${(x + (w - iw) / 2).toFixed(1)}" y="${(y + (h - ih) / 2).toFixed(1)}" width="${iw.toFixed(1)}" height="${ih.toFixed(1)}"/>`;
}

/** A title on one line, or broken into two of about the same length. */
export function wrapTitle(title: string, max = 44): string[] {
  if (title.length <= max) return [title];
  const words = title.split(" ");
  let best = 1;
  for (let i = 1; i < words.length; i++) {
    const d = (k: number) => Math.abs(words.slice(0, k).join(" ").length - words.slice(k).join(" ").length);
    if (d(i) < d(best)) best = i;
  }
  return [words.slice(0, best).join(" "), words.slice(best).join(" ")];
}

/** The card as SVG: title and category on the brand colour, then the schematic and (if any) the plot. */
export function ogCardSvg(o: { title: string; category: string; schematicSvg: string; plotSvg: string | null }): string {
  const lines = wrapTitle(o.title);
  const top = lines.length > 1 ? 196 : 150;
  const y = top + 14;
  const h = H - y - 36;
  const panels = o.plotSvg ? panel(o.schematicSvg, 36, y, 520, h) + panel(o.plotSvg, 580, y, 584, h) : panel(o.schematicSvg, 36, y, W - 72, h);
  return `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}" font-family="Arial, sans-serif">
<rect width="${W}" height="${H}" fill="#0b1a4a"/>
<text x="36" y="56" font-size="24" fill="#9db4ff" font-weight="bold">TurboSpice · ${esc(o.category)} example</text>
${lines.map((l, i) => `<text x="36" y="${112 + i * 54}" font-size="46" fill="#fff" font-weight="bold">${esc(l)}</text>`).join("\n")}
${panels}
<text x="${W - 36}" y="${H - 11}" font-size="18" fill="#9db4ff" text-anchor="end">turbospice.net</text>
</svg>`;
}
