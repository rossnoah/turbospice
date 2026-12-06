/**
 * Off-screen schematic images: the full drawing extent rendered at a chosen
 * scale to SVG (a recording 2D context that turns the same draw calls into
 * vector elements) or PNG (that SVG rasterised by raster.wasm, so no canvas
 * readback). Feeds Copy Image, Export PNG/SVG and the print pipeline. The
 * on-screen renderer (`renderScene`) does all drawing, so images always match
 * the canvas.
 */
import { basename, bridge } from "../bridge";
import { svgToPng } from "../raster/raster";
import { notify } from "../ui/toast";
import { rectInflate } from "./geometry";
import type { RenderCommandHost } from "./renderSettings";
import type { Scene } from "./scene";
import { draw, drawingExtent, imageLayout, renderSchematicSvg, sceneOf, type ImageOptions, type SceneSource } from "./svgImage";

export { drawingExtent, imageLayout, renderSchematicSvg, SvgContext } from "./svgImage";
export type { ImageLayout, ImageOptions, SceneSource } from "./svgImage";

/**
 * Render the whole schematic off-screen. PNG → Blob (the SVG rasterised by
 * raster.wasm, or a canvas without it); SVG → Blob of `image/svg+xml`.
 */
export async function renderSchematicImage(src: SceneSource, opts: ImageOptions = {}): Promise<Blob> {
  const o = { scale: 2, margin: 24, format: "png" as const, ...opts };
  const scene = sceneOf(src);
  if (o.format === "svg") return new Blob([renderSchematicSvg(scene, o)], { type: "image/svg+xml" });
  // The SVG at the output scale, so geometry and margins match the canvas path.
  const png = await svgToPng(renderSchematicSvg(scene, o));
  if (png) return new Blob([png], { type: "image/png" });
  const l = imageLayout(scene, o.scale, o.margin);
  const canvas = document.createElement("canvas");
  canvas.width = l.w;
  canvas.height = l.h;
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("no 2D canvas available");
  draw(ctx, scene, l, o);
  return new Promise((resolve, reject) => canvas.toBlob((b) => (b ? resolve(b) : reject(new Error("PNG encoding failed"))), "image/png"));
}

// ---------------------------------------------------------------- commands

function stem(path: string | null, fallback: string): string {
  const b = path ? basename(path) : fallback;
  return b.replace(/\.[^.]+$/, "");
}

function clipboardSupports(type: string): boolean {
  if (typeof ClipboardItem === "undefined" || !("supports" in ClipboardItem)) return type === "image/png";
  return (ClipboardItem as unknown as { supports(t: string): boolean }).supports(type);
}

/**
 * The clipboard payload for Copy Image, created without awaiting anything:
 * a promised 2x PNG, plus the SVG where the platform accepts it (vector
 * paste into documents).
 */
export function clipboardImageItems(src: SceneSource, supports: (type: string) => boolean): Record<string, Promise<Blob>> {
  const items: Record<string, Promise<Blob>> = { "image/png": renderSchematicImage(src, { format: "png", scale: 2 }) };
  if (supports("image/svg+xml")) items["image/svg+xml"] = Promise.resolve(new Blob([renderSchematicSvg(src, { scale: 1 })], { type: "image/svg+xml" }));
  return items;
}

/** Copy Image / Export PNG / Export SVG for a schematic document. */
export function schematicImageHost(doc: { scene(): Scene; path: string | null; title(): string }): RenderCommandHost {
  return {
    async copyImage() {
      try {
        // WebKit (the Tauri macOS WebView) only lets the clipboard be written
        // inside the user gesture, so the ClipboardItem is built synchronously
        // with a promised PNG instead of awaiting the render first.
        const item = new ClipboardItem(clipboardImageItems(doc, clipboardSupports));
        await navigator.clipboard.write([item]);
        notify("Schematic image copied to the clipboard", "info");
      } catch (e) {
        notify(`Couldn't copy the image: ${String(e)}`, "warn");
      }
    },
    async exportImage(format) {
      const name = `${stem(doc.path, doc.title())}.${format}`;
      const dir = doc.path ? doc.path.slice(0, doc.path.length - basename(doc.path).length) : "";
      const path = await bridge.saveDialog({
        title: format === "png" ? "Export schematic as PNG" : "Export schematic as SVG",
        defaultPath: dir + name,
        filters: [format === "png" ? { name: "PNG image", extensions: ["png"] } : { name: "SVG image", extensions: ["svg"] }],
        export: true,
      });
      if (!path) return;
      const blob = await renderSchematicImage(doc, { format, scale: format === "png" ? 2 : 1 });
      await bridge.writeFile(path, new Uint8Array(await blob.arrayBuffer()));
      notify(`Exported ${basename(path)}`, "info");
    },
  };
}

/** Screen-space size of the full drawing at 1 px/unit (for print layout). */
export function drawingSize(src: SceneSource): { w: number; h: number } {
  const r = rectInflate(drawingExtent(sceneOf(src)), 0);
  return { w: r.x1 - r.x0, h: r.y1 - r.y0 };
}
