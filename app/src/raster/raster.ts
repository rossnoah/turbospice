/**
 * SVG → PNG through `raster.wasm` (crates/tspice-raster: resvg with a bundled
 * Arial-metric font), fetched on the first call.
 *
 * PNG export goes through here rather than a canvas because browsers can
 * refuse to read pixels back from one: Firefox with
 * `privacy.resistFingerprinting` hands back a placeholder image instead.
 * Rasterising our own SVG also makes PNGs identical on every platform.
 *
 * `svgToPng` resolves null when the module isn't available (a desktop or dev
 * build made without `pnpm build:raster`); callers then fall back to a canvas.
 */

interface Exports {
  memory: WebAssembly.Memory;
  raster_alloc(len: number): number;
  raster_free(ptr: number, len: number): void;
  raster_svg_to_png(ptr: number, len: number, scale: number): number;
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

/** PNG bytes of an SVG document at `scale` pixels per SVG pixel; null when the rasteriser isn't available. Throws when rendering fails. */
export async function svgToPng(svg: string, scale = 1): Promise<Uint8Array<ArrayBuffer> | null> {
  const x = await load();
  if (!x) return null;
  const bytes = new TextEncoder().encode(svg);
  const p = x.raster_alloc(bytes.length);
  new Uint8Array(x.memory.buffer, p, bytes.length).set(bytes);
  let status: number;
  try {
    status = x.raster_svg_to_png(p, bytes.length, scale);
  } catch (e) {
    // A Rust panic traps: drop the instance and start fresh next time.
    module = null;
    throw new Error(`PNG rendering crashed: ${e instanceof Error ? e.message : String(e)}`, { cause: e });
  }
  x.raster_free(p, bytes.length);
  const out = new Uint8Array(x.memory.buffer, x.raster_out_ptr(), x.raster_out_len()).slice();
  if (status !== 0) throw new Error(new TextDecoder().decode(out));
  return out;
}
