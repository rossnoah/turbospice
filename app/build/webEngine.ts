/**
 * Vite plugin for the browser build (`vite --mode web`, `vite build --mode web`):
 * serves and emits the wasm engine and the bundled library as
 * `tspice/engine.wasm` and `tspice/library.pack`, and sets the cross-origin
 * isolation headers that let a running simulation be stopped and paused
 * (`SharedArrayBuffer`). Does nothing in other modes.
 *
 * Build the engine first: `pnpm build:wasm`.
 */
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { gzipSync } from "node:zlib";
import type { Plugin } from "vite";

const appRoot = join(dirname(new URL(import.meta.url).pathname), "..");
const repoRoot = join(appRoot, "..");

export const WASM_PATH = process.env.TSPICE_WASM ?? join(appRoot, "src-tauri/target/wasm32-wasip1/wasm/tspice_app_wasm.wasm");
/** What of `library/` ships: everything but the generator scripts. */
const LIBRARY_DIRS = ["sym", "sym-iec", "cmp", "models", "sub"];

const ISOLATION = {
  "Cross-Origin-Opener-Policy": "same-origin",
  "Cross-Origin-Embedder-Policy": "require-corp",
};
/** Only in the published `_headers`. */
const SECURITY = {
  "X-Content-Type-Options": "nosniff",
  "Referrer-Policy": "strict-origin-when-cross-origin",
  "Permissions-Policy": "camera=(), microphone=(), geolocation=()",
};

/** `library.pack`: `u32 json_len | json [[path, size], ...] | bytes` (read by `src/bridge/web/vfs.ts`). */
export function buildLibraryPack(libraryDir = join(repoRoot, "library")): Buffer {
  const files: [string, Buffer][] = [];
  const visit = (dir: string) => {
    for (const name of readdirSync(dir).sort()) {
      if (name.startsWith(".")) continue;
      const p = join(dir, name);
      if (statSync(p).isDirectory()) visit(p);
      else files.push([relative(libraryDir, p).split("\\").join("/"), readFileSync(p)]);
    }
  };
  for (const d of LIBRARY_DIRS) if (existsSync(join(libraryDir, d))) visit(join(libraryDir, d));
  const json = Buffer.from(JSON.stringify(files.map(([p, b]) => [p, b.length])));
  const head = Buffer.alloc(4);
  head.writeUInt32LE(json.length, 0);
  return Buffer.concat([head, json, ...files.map(([, b]) => b)]);
}

function readWasm(): Buffer {
  if (!existsSync(WASM_PATH)) throw new Error(`${WASM_PATH} is missing: run \`pnpm build:wasm\` first`);
  return readFileSync(WASM_PATH);
}

export function tspiceWebEngine(): Plugin {
  let web = false;
  return {
    name: "tspice-web-engine",
    config(_, env) {
      web = env.mode === "web";
      if (!web) return;
      return { server: { headers: ISOLATION }, preview: { headers: ISOLATION } };
    },
    configureServer(server) {
      if (!web) return;
      server.middlewares.use((req, res, next) => {
        const url = (req.url ?? "").split("?")[0];
        const base = server.config.base.replace(/\/$/, "");
        try {
          if (url === `${base}/tspice/engine.wasm`) {
            res.setHeader("content-type", "application/wasm");
            res.end(readWasm());
          } else if (url === `${base}/tspice/library.pack`) {
            res.setHeader("content-type", "application/octet-stream");
            res.end(buildLibraryPack());
          } else next();
        } catch (e) {
          res.statusCode = 500;
          res.end(e instanceof Error ? e.message : String(e));
        }
      });
    },
    generateBundle() {
      if (!web) return;
      this.emitFile({ type: "asset", fileName: "tspice/engine.wasm", source: readWasm() });
      // Gzipped (10 MB → 2 MB): static hosts don't compress an unknown type. The bridge inflates it.
      this.emitFile({ type: "asset", fileName: "tspice/library.pack", source: gzipSync(buildLibraryPack(), { level: 9 }) });
      // Static hosts that read `_headers` (Netlify, Cloudflare Pages).
      const headers = Object.entries({ ...ISOLATION, ...SECURITY }).map(([k, v]) => `  ${k}: ${v}`);
      // Vite's hashed bundles never change; the engine and library keep their names, so they revalidate.
      const immutable = ["/assets/*", "  Cache-Control: public, max-age=31536000, immutable"];
      this.emitFile({ type: "asset", fileName: "_headers", source: ["/*", ...headers, "", ...immutable, ""].join("\n") });
    },
  };
}
