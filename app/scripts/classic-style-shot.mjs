#!/usr/bin/env node
/**
 * Render the waveform harness in the classic plot style at 2x, for side by
 * side comparison with local LTspice window captures (G-12). Our own
 * fixtures only.
 *
 *   node scripts/classic-style-shot.mjs [--port N] [--out dir] [--size WxH]
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (name) => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : undefined;
};
const port = Number(opt("--port") ?? process.env.PORT ?? 1483);
const outDir = resolve(opt("--out") ?? join(root, "test-results/classic-style"));
const [vw, vh] = (opt("--size") ?? "1508x386").split("x").map(Number);
mkdirSync(outDir, { recursive: true });
const fx = (f) => join(root, "fixtures", f);

const SCENES = [
  { id: "stepped-vout", path: fx("rc_step.raw"), plot: "V(out)" },
  { id: "stepped-two", path: fx("rc_step.raw"), plot: "V(out),I(R1)" },
  { id: "tran", path: fx("rc_tran.raw"), plot: "V(in),V(out)" },
  { id: "ac-bode", path: fx("rc_ac.raw"), plot: "V(out)" },
];

const server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
await server.listen();
const browser = await chromium.launch();
try {
  for (const scene of SCENES) {
    const page = await browser.newPage({ viewport: { width: vw, height: vh }, deviceScaleFactor: 2 });
    page.on("pageerror", (e) => console.error("pageerror:", e.message));
    await page.addInitScript(() => {
      localStorage.setItem("tspice.wave.v1", JSON.stringify({ plotTheme: "classic", readoutDock: "right", autoPlot: "none", readoutPos: null, integratePos: null }));
    });
    const q = new URLSearchParams({ path: scene.path, theme: "light", plot: scene.plot });
    await page.goto(`http://localhost:${port}/harness/waveform.html?${q}`);
    await page.waitForFunction(() => !!window.__wave, null, { timeout: 120000 });
    await page.waitForFunction(() => window.__wave.hasTraces(), null, { timeout: 30000 });
    await page.waitForTimeout(300);
    await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
    writeFileSync(join(outDir, `${scene.id}-view@2x.png`), await page.locator(".wv-root").screenshot());
    const b64 = await page.evaluate(async () => {
      const m = await import("/src/waveform/exportImage.ts");
      const blob = await m.renderPlotImage(window.__wave, { format: "png", palette: "classic", width: 900, height: 360, dpi: 192 });
      const buf = new Uint8Array(await blob.arrayBuffer());
      let s = "";
      for (let i = 0; i < buf.length; i += 0x8000) s += String.fromCharCode(...buf.subarray(i, i + 0x8000));
      return btoa(s);
    });
    writeFileSync(join(outDir, `${scene.id}-export@192dpi.png`), Buffer.from(b64, "base64"));
    console.log("saved", scene.id);
    await page.close();
  }
} finally {
  await browser.close();
  await server.close();
}
