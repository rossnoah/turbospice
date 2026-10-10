#!/usr/bin/env node
/**
 * Screenshot of the browser build with a simulated example, for the Open
 * Graph image (scripts/og/build.mjs). Needs `pnpm build:wasm` first.
 */
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { readFileSync } from "node:fs";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const port = Number(process.env.PORT ?? 1436);
const out = process.argv[2] ?? join(root, "scripts/og/app.png");
const example = readFileSync(join(root, "../examples/halfwave_rectifier.asc"), "utf8");

const server = await createServer({ root, mode: "web", configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
await server.listen();
const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1360, height: 820 }, deviceScaleFactor: 2, colorScheme: "light" });
const page = await context.newPage();
page.on("pageerror", (e) => console.error("pageerror:", e.message));
try {
  await page.goto(`http://localhost:${port}/`);
  await page.waitForSelector(".ts-app");
  await page.evaluate(async (text) => {
    const { bridge } = await import("/src/bridge/index.ts");
    await bridge.writeFile("/home/user/Half-wave rectifier.asc", new TextEncoder().encode(text));
    window.dispatchEvent(new CustomEvent("tspice:open", { detail: "/home/user/Half-wave rectifier.asc" }));
  }, example);
  await page.waitForTimeout(1200);
  await page.locator("canvas").first().click({ position: { x: 30, y: 30 } });
  await page.keyboard.press("Escape");
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-tab:has-text('.raw')", { timeout: 60000 });
  await page.waitForTimeout(1000);
  await page.evaluate(async () => {
    const { workspace } = window.__tspice;
    const wave = workspace.allDocs().find((d) => typeof d.addTraces === "function");
    wave.addTraces(["V(n001)", "V(out)"]);
  });
  await page.waitForTimeout(800);
  // Let the success toast go.
  await page.waitForTimeout(3000);
  await page.mouse.move(1350, 400);
  await page.screenshot({ path: out });
  console.log("saved", out);
} finally {
  await browser.close();
  await server.close();
}
