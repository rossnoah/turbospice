/// <reference types="vitest/config" />
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { tspiceWebEngine } from "./build/webEngine.ts";
import { tspiceDevApi } from "./dev-server/api.ts";

const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [react(), tspiceDevApi(), tspiceWebEngine()],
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
