/**
 * Vite plugin: serves and emits `tspice/raster.wasm` (crates/tspice-raster,
 * SVG → PNG and PDF) in every mode, for PNG and PDF export (src/raster/raster.ts). The web
 * build requires it; the desktop and dev builds fall back to canvas PNGs
 * without it.
 *
 * Build it first: `pnpm build:raster`.
 */
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import type { Plugin } from "vite";

const repoRoot = join(dirname(new URL(import.meta.url).pathname), "../..");

export const RASTER_PATH = process.env.TSPICE_RASTER_WASM ?? join(repoRoot, "target/wasm32-unknown-unknown/raster-wasm/tspice_raster.wasm");

export function tspiceRaster(): Plugin {
  let web = false;
  return {
    name: "tspice-raster",
    config(_, env) {
      web = env.mode === "web";
    },
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const base = server.config.base.replace(/\/$/, "");
        if ((req.url ?? "").split("?")[0] !== `${base}/tspice/raster.wasm` || !existsSync(RASTER_PATH)) return next();
        res.setHeader("content-type", "application/wasm");
        res.end(readFileSync(RASTER_PATH));
      });
    },
    generateBundle() {
      if (!existsSync(RASTER_PATH)) {
        if (web) throw new Error(`${RASTER_PATH} is missing: run \`pnpm build:raster\` first`);
        this.warn(`${RASTER_PATH} is missing: PNG export uses the canvas (run \`pnpm build:raster\`)`);
        return;
      }
      this.emitFile({ type: "asset", fileName: "tspice/raster.wasm", source: readFileSync(RASTER_PATH) });
    },
  };
}
