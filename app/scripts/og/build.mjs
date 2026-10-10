#!/usr/bin/env node
/**
 * Renders the web app's share and icon images into public/:
 * og-image.png (1200x630), apple-touch-icon.png, icon-192/512.png and
 * favicon-32.png, from public/favicon.svg and scripts/og/app.png
 * (refresh that with `node scripts/og/shoot-app.mjs`).
 *
 *   node scripts/og/build.mjs
 */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const pub = join(root, "public");
const icon = readFileSync(join(pub, "favicon.svg"), "utf8");
const app = readFileSync(join(root, "scripts/og/app.png")).toString("base64");
const iconUri = `data:image/svg+xml;base64,${Buffer.from(icon).toString("base64")}`;
// The icon's tile without its transparent margin, for square platform icons.
const tile = icon.replace(/viewBox="[^"]*"/, 'viewBox="100 100 824 824"');
const tileUri = `data:image/svg+xml;base64,${Buffer.from(tile).toString("base64")}`;

const og = `<!doctype html><html><head>
<link rel="preconnect" href="https://fonts.googleapis.com"><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600&display=block" rel="stylesheet">
<style>
  * { margin: 0; box-sizing: border-box; }
  body { width: 1200px; height: 630px; overflow: hidden; font-family: Geist, system-ui, sans-serif; color: #fff;
    background: radial-gradient(120% 120% at 0% 0%, #1e40af 0%, #0f2668 45%, #0b1a4a 100%); position: relative; }
  .grid { position: absolute; inset: 0; background-image: linear-gradient(rgba(255,255,255,.06) 1px, transparent 1px), linear-gradient(90deg, rgba(255,255,255,.06) 1px, transparent 1px); background-size: 32px 32px; }
  .left { position: absolute; left: 72px; top: 0; bottom: 0; width: 460px; display: flex; flex-direction: column; justify-content: center; }
  .brand { display: flex; align-items: center; gap: 18px; margin-bottom: 36px; }
  .brand img { width: 84px; height: 84px; margin: -10px; }
  .brand span { font-size: 44px; font-weight: 600; letter-spacing: -0.02em; }
  h1 { font-size: 54px; line-height: 1.08; font-weight: 600; letter-spacing: -0.03em; margin-bottom: 24px; }
  p { font-size: 23px; line-height: 1.4; color: rgba(255,255,255,.78); font-weight: 400; }
  .chips { display: flex; gap: 10px; margin-top: 30px; flex-wrap: wrap; }
  .chip { font-size: 17px; font-weight: 500; padding: 7px 14px; border-radius: 999px; background: rgba(255,255,255,.1); border: 1px solid rgba(255,255,255,.18); }
  .shot { position: absolute; left: 590px; top: 78px; width: 900px; border-radius: 14px; overflow: hidden;
    box-shadow: 0 30px 80px rgba(0,0,0,.55), 0 0 0 1px rgba(255,255,255,.15); }
  .shot img { display: block; width: 100%; }
</style></head><body>
<div class="grid"></div>
<div class="left">
  <div class="brand"><img src="${iconUri}"><span>TurboSpice</span></div>
  <h1>Circuit simulation in your browser</h1>
  <p>Draw a schematic, run it and see the waveforms. Nothing to install.</p>
  <div class="chips"><span class="chip">Opens LTspice files</span><span class="chip">KiCad import</span><span class="chip">Rust + WebAssembly</span></div>
</div>
<div class="shot"><img src="data:image/png;base64,${app}"></div>
</body></html>`;

const square = (size, uri, bg) =>
  `<!doctype html><html><body style="margin:0;width:${size}px;height:${size}px;background:${bg}"><img src="${uri}" style="display:block;width:${size}px;height:${size}px"></body></html>`;

const browser = await chromium.launch();
try {
  const shoot = async (html, w, h, file, transparent = false) => {
    const page = await browser.newPage({ viewport: { width: w, height: h } });
    await page.setContent(html, { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: join(pub, file), omitBackground: transparent });
    await page.close();
    console.log("wrote", file);
  };
  await shoot(og, 1200, 630, "og-image.png");
  await shoot(square(180, tileUri, "#0b1a4a"), 180, 180, "apple-touch-icon.png");
  await shoot(square(192, iconUri, "transparent"), 192, 192, "icon-192.png", true);
  await shoot(square(512, iconUri, "transparent"), 512, 512, "icon-512.png", true);
  await shoot(square(32, tileUri, "transparent"), 32, 32, "favicon-32.png", true);
} finally {
  await browser.close();
}
