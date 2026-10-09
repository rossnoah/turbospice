#!/usr/bin/env node
/**
 * Screenshots of the cursor readout in every plot style (TurboSpice light
 * and dark, LTspice style, Publication) for transient and AC data, docked and
 * floating (and a stepped run, docked), plus a 2x crop of the traces for comparing line widths. Drives
 * the browser dev build with Playwright; uses only our own fixtures.
 *
 *   node scripts/cursor-readout-shots.mjs [prefix]   # default prefix "after"
 *
 * Writes docs/screenshots/cursor-readout/<prefix>-*.png.
 */
import { copyFileSync, mkdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const prefix = process.argv[2] ?? "after";
const outDir = join(root, "docs/screenshots/cursor-readout");
mkdirSync(outDir, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-readout-shots-"));
for (const f of ["rc_tran.raw", "rc_tran.op.raw", "rc_ac.raw", "rc_ac.op.raw", "rc_step.raw", "rc_step.op.raw"]) copyFileSync(join(root, "fixtures", f), join(work, f));

const PORT = Number(process.env.E2E_PORT ?? 1563);
let base = `http://localhost:${PORT}`;
let server = null;
if (!(await fetch(base).then((r) => r.ok).catch(() => false))) {
  const { createServer } = await import("vite");
  server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port: PORT, strictPort: true }, logLevel: "warn" });
  await server.listen();
}

const browser = await chromium.launch();
const CONFIGS = [
  { name: "turbospice", theme: "light", plotTheme: "app" },
  { name: "turbospice-dark", theme: "dark", plotTheme: "app" },
  { name: "ltspice", theme: "light", plotTheme: "ltspice" },
  { name: "publication", theme: "light", plotTheme: "publication" },
];
const SCENES = [
  { name: "tran", file: "rc_tran.raw", traces: ["V(out)", "V(in)"] },
  { name: "ac", file: "rc_ac.raw", traces: ["V(out)"] },
  { name: "step", file: "rc_step.raw", traces: ["V(out)"], only: "right" },
];

async function shoot(cfg, scene, dock) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 760 }, deviceScaleFactor: 2 });
  await page.addInitScript(
    ([theme, wave]) => {
      localStorage.setItem(
        "tspice.settings.v1",
        JSON.stringify({ theme, symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: [], keymapPreset: "turbospice", keymapChosen: true }),
      );
      localStorage.setItem("tspice.wave.v1", JSON.stringify(wave));
    },
    [cfg.theme, { plotTheme: cfg.plotTheme, readoutDock: dock, autoPlot: "none", readoutPos: null }],
  );
  await page.goto(base);
  await page.waitForSelector(".ts-app");
  const path = join(work, scene.file);
  await page.evaluate((p) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: p })), path);
  await page.waitForFunction((p) => window.__tspice.workspace.allDocs().some((d) => d.path === p), path, { timeout: 30000 });
  await page.waitForTimeout(400);
  await page.evaluate((traces) => {
    const d = window.__tspice.workspace.allDocs().find((x) => x.kind === "waveform");
    d.addTraces(traces);
    d.placeCursor();
    d.placeCursor();
  }, scene.traces);
  await page.waitForTimeout(600);
  const tag = `${prefix}-${cfg.name}-${scene.name}-${dock === "right" ? "docked" : "floating"}`;
  const ro = await page.locator('[data-testid="cursor-readout"]').boundingBox();
  if (ro) await page.screenshot({ path: join(outDir, `${tag}-readout.png`), clip: { x: ro.x - 6, y: ro.y - 6, width: ro.width + 12, height: ro.height + 12 } });
  const view = await page.locator(".wv-body").first().boundingBox();
  if (view) await page.screenshot({ path: join(outDir, `${tag}-view.png`), clip: view });
  if (dock === "right") {
    // Trace-width crop: the middle of the first plot canvas at 2x.
    const c = await page.locator(".wv-canvas").first().boundingBox();
    if (c) await page.screenshot({ path: join(outDir, `${prefix}-${cfg.name}-${scene.name}-traces.png`), clip: { x: c.x + c.width * 0.08, y: c.y + c.height * 0.1, width: 320, height: 180 } });
  }
  console.log("saved", tag);
  await page.close();
}

try {
  for (const cfg of CONFIGS) for (const scene of SCENES) for (const dock of ["right", "float"]) if (!scene.only || scene.only === dock) await shoot(cfg, scene, dock);
} finally {
  await browser.close();
  await server?.close();
}
