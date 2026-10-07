#!/usr/bin/env node
/**
 * Render schematics with the schematic harness in headless Chromium, for
 * visual checks against LTspice.
 *
 *   node scripts/render-schematic.mjs <out-dir> <file.asc>... [--sym dir,dir] [--light] [--size 1200x800]
 *
 * Symbols resolve next to each schematic, then in `--sym` folders (default:
 * the local LTspice library if present). Output: <out-dir>/<stem>.png.
 */
import { createServer as netServer } from "node:net";
import { existsSync, mkdirSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (name) => {
  const i = args.indexOf(name);
  if (i < 0) return undefined;
  const v = args[i + 1];
  args.splice(i, 2);
  return v;
};
const flag = (name) => {
  const i = args.indexOf(name);
  if (i >= 0) args.splice(i, 1);
  return i >= 0;
};
const localLib = resolve(root, "../../../../re/extract/lib/lib/sym");
const mainLib = resolve(root, "../re/extract/lib/lib/sym");
const sym = opt("--sym") ?? [localLib, mainLib].find((p) => existsSync(p)) ?? "";
const [w, h] = (opt("--size") ?? "1200x800").split("x").map(Number);
const light = flag("--light");
const freePort = () =>
  new Promise((ok, err) => {
    const srv = netServer();
    srv.on("error", err);
    srv.listen(0, "127.0.0.1", () => {
      const p = srv.address().port;
      srv.close(() => ok(p));
    });
  });
const portArg = opt("--port") ?? process.env.RENDER_PORT;
const port = portArg ? Number(portArg) : await freePort();
const [outDir, ...files] = args;
if (!outDir || files.length === 0) {
  console.error("usage: render-schematic.mjs <out-dir> <file.asc>... [--sym dirs] [--light] [--size WxH]");
  process.exit(2);
}
mkdirSync(outDir, { recursive: true });

const server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
await server.listen();
const browser = await chromium.launch();
try {
  const page = await browser.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: 2 });
  page.on("pageerror", (e) => console.error("pageerror:", e.message));
  for (const f of files) {
    const q = new URLSearchParams({ path: resolve(f), sym, theme: light ? "light" : "dark" });
    await page.goto(`http://localhost:${port}/harness/schematic.html?${q}`);
    await page.waitForSelector("canvas", { timeout: 120000 });
    // Let symbols load and the view auto-fit.
    await page.waitForTimeout(1500);
    const out = join(outDir, basename(f).replace(/\.asc$/i, ".png"));
    await page.screenshot({ path: out });
    console.log("saved", out);
  }
} finally {
  await browser.close();
  await server.close();
}
process.exit(0);
