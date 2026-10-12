/// <reference types="vitest/config" />
import react from "@vitejs/plugin-react";
import { readFileSync } from "node:fs";
import { defineConfig } from "vite";
import { tspiceRaster } from "./build/raster.ts";
import { siteSeo } from "./build/seo.ts";
import { tspiceWebEngine } from "./build/webEngine.ts";
import { tspiceDevApi } from "./dev-server/api.ts";

const host = process.env.TAURI_DEV_HOST;
const pkg = JSON.parse(readFileSync(new URL("./package.json", import.meta.url), "utf8")) as { version: string };

export default defineConfig({
  plugins: [react(), tspiceDevApi(), tspiceWebEngine(), tspiceRaster(), siteSeo()],
  define: { __APP_VERSION__: JSON.stringify(pkg.version) },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
    // The bundled example circuits live in the repo's examples/ folder.
    fs: { allow: [".", "../examples"] },
    watch: { ignored: ["**/src-tauri/**", "**/fixtures/**", "**/docs/**"] },
  },
  build: {
    target: "es2022",
    chunkSizeWarningLimit: 2000,
  },
  test: {
    environment: "node",
    include: ["src/**/*.test.ts", "src/**/*.test.tsx"],
  },
});
