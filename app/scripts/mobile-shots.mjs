#!/usr/bin/env node
/**
 * Phone/tablet screenshots of the browser build, with real mobile emulation
 * (touch, isMobile, device pixel ratio). Needs the web dev server running:
 *
 *   pnpm exec vite --mode web --port 1437 &
 *   node scripts/mobile-shots.mjs [outDir] [baseUrl] [only-size]
 *
 * Saves <size>-<surface>.png for each surface and prints any horizontal overflow.
 */
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { chromium, devices } from "playwright";

const out = process.argv[2] ?? "/tmp/mshots";
const base = process.argv[3] ?? "http://127.0.0.1:1437/";
const onlySize = process.argv[4];
mkdirSync(out, { recursive: true });

const SIZES = [
  { name: "se", width: 375, height: 667, mobile: true },
  { name: "i15", width: 393, height: 852, mobile: true },
  { name: "land", width: 852, height: 393, mobile: true },
  { name: "tablet", width: 820, height: 1180, mobile: true },
  { name: "desktop", width: 1440, height: 880, mobile: false },
];

const browser = await chromium.launch();
for (const size of SIZES) {
  if (onlySize && size.name !== onlySize) continue;
  const ctx = await browser.newContext({
    viewport: { width: size.width, height: size.height },
    deviceScaleFactor: 2,
    isMobile: size.mobile,
    hasTouch: size.mobile,
    userAgent: size.mobile ? devices["iPhone 13"].userAgent : undefined,
  });
  const page = await ctx.newPage();
  page.on("pageerror", (e) => console.error(`[${size.name}] pageerror:`, e.message));
  const shot = async (surface) => {
    await page.waitForTimeout(500);
    await page.screenshot({ path: join(out, `${size.name}-${surface}.png`) });
    const o = await page.evaluate(() => {
      const d = document.documentElement;
      const wide = [...document.querySelectorAll("body *")]
        .filter((e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.right > innerWidth + 1 && getComputedStyle(e).position !== "fixed"; })
        .slice(0, 3)
        .map((e) => `${e.tagName.toLowerCase()}.${[...e.classList].join(".")}`);
      return { scroll: d.scrollWidth > innerWidth, wide };
    });
    console.log(`${size.name}-${surface}`, o.scroll ? "PAGE SCROLLS" : "", o.wide.length ? `overflow: ${o.wide.join(", ")}` : "");
  };
  const cmd = (id) => page.evaluate((c) => window.__tspice.executeCommand(c), id);
  // Tap like a finger; if something covers the target (the bug we're looking for), report it and click it from JS.
  const tap = async (sel) => {
    const l = page.locator(sel).first();
    try {
      if (size.mobile) await l.tap({ timeout: 2000 });
      else await l.click({ timeout: 2000 });
    } catch {
      console.log(`  ${sel}: not tappable`);
      await l.evaluate((e) => e.click());
    }
  };
  const esc = async () => { await page.keyboard.press("Escape"); await page.waitForTimeout(200); };

  if (process.env.THEME) await page.addInitScript((t) => localStorage.setItem("tspice.settings.v1", JSON.stringify({ ...JSON.parse(localStorage.getItem("tspice.settings.v1") ?? "{}"), theme: t })), process.env.THEME);
  await page.goto(base);
  await page.waitForSelector(".ts-app");
  await page.waitForTimeout(1500);
  const phone = await page.evaluate(() => !!document.querySelector(".ts-phone"));
  await shot("01-home");

  await tap(".ts-home-tile[data-example]");
  await page.waitForTimeout(2000);
  await shot("02-schematic");

  const canvas = page.locator(".sch-canvas").first();
  const box = await canvas.boundingBox();
  const cx = box.x + box.width / 2;
  const cy = box.y + box.height / 2;
  const cdp = size.mobile ? await ctx.newCDPSession(page) : null;
  const touch = async (type, points) => cdp.send("Input.dispatchTouchEvent", { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
  if (cdp) {
    // pinch out about the centre, then one-finger pan
    await touch("touchStart", [[cx - 30, cy], [cx + 30, cy]]);
    for (let i = 1; i <= 8; i++) await touch("touchMove", [[cx - 30 - i * 12, cy], [cx + 30 + i * 12, cy]]);
    await touch("touchEnd", []);
    await touch("touchStart", [[cx, cy]]);
    for (let i = 1; i <= 6; i++) await touch("touchMove", [[cx + i * 10, cy + i * 6]]);
    await touch("touchEnd", []);
    await shot("03-pinched");
    // long press
    await touch("touchStart", [[cx, cy]]);
    await page.waitForTimeout(700);
    await touch("touchEnd", []);
    await shot("04-longpress-menu");
    await page.locator(".ts-cm-sheet-cancel").click().catch(() => {});
  } else {
    await page.mouse.click(cx, cy, { button: "right" });
    await shot("04-context-menu");
    await esc();
  }

  if (phone) {
    // select a part: pick the first symbol hit from the scene by scanning taps
    const hit = await page.evaluate(() => {
      const ws = window.__tspice.workspace;
      const d = ws.activeDoc();
      const c = d.canvas.getBoundingClientRect();
      for (let y = 20; y < c.height - 20; y += 10)
        for (let x = 20; x < c.width - 20; x += 10) {
          const h = d.editor.hitAt(d.toWorld(x, y));
          if (h && h.kind === "symbol") return { x: c.left + x, y: c.top + y };
        }
      return null;
    });
    if (hit) {
      await page.touchscreen.tap(hit.x, hit.y);
      await shot("05-selected");
      await tap(".ph-tool[data-tool=deselect]");
    }
    await tap(".ph-tool[data-command='sch.wire']");
    await page.touchscreen.tap(cx - 40, cy - 40);
    await shot("06-wire-mode");
    await tap(".ph-tool[data-tool=done]");
    await tap(".ph-tool[data-tool=parts]");
    await shot("07-parts-sheet");
    await tap(".cp-tile");
    await page.waitForTimeout(400);
    await shot("07b-placing");
    await page.touchscreen.tap(cx + 60, cy + 60);
    await page.waitForTimeout(300);
    await shot("07c-placed");
    await tap(".ph-tool:is([data-tool=done], [data-tool=deselect])");
    await cmd("sch.undo");
    await tap(".ph-tool[data-tool=panels]");
    await tap(".ph-chip[data-panel=properties]");
    await shot("08-properties-sheet");
    await esc();
    await tap(".ph-tool[data-tool=more]");
    await shot("09-tools-sheet");
    await tap(".ph-chip[data-tab=simulate]");
    await shot("10-tools-simulate");
    await esc();
    await tap(".ph-appbar .ph-icon-btn[aria-label='File menu']");
    await shot("11-file-menu");
    await esc();
  } else {
    await shot("05-ribbon");
  }

  await cmd("sim.run");
  await page.waitForTimeout(5000);
  await shot("12-after-run");
  if (phone) {
    // Probe a wire in the schematic below the plot: its trace appears in the plot.
    const wire = await page.evaluate(() => {
      const d = window.__tspice.workspace.allDocs().find((x) => x.kind === "schematic");
      const c = d.canvas.getBoundingClientRect();
      for (let y = 20; y < c.height - 20; y += 6)
        for (let x = 20; x < c.width - 20; x += 6) {
          const h = d.editor.hitAt(d.toWorld(x, y));
          if (h && h.kind === "wire") return { x: c.left + x, y: c.top + y };
        }
      return null;
    });
    if (wire) {
      await page.touchscreen.tap(wire.x, wire.y);
      await page.waitForTimeout(600);
      await shot("12b-probed");
    }
    await tap(".ph-seg[data-split=waveform]").catch(() => {});
    await shot("13-plot-only");
    await tap(".ph-tool[data-command='wave.placeCursor']");
    await page.waitForTimeout(300);
    await shot("13b-cursor");
    const pc = await page.locator(".wv-canvas").first().boundingBox();
    if (pc && cdp) {
      const px = pc.x + pc.width / 2, py = pc.y + pc.height / 2;
      await touch("touchStart", [[px - 20, py], [px + 20, py]]);
      for (let i = 1; i <= 6; i++) await touch("touchMove", [[px - 20 - i * 15, py], [px + 20 + i * 15, py]]);
      await touch("touchEnd", []);
      await shot("14-plot-pinched");
      await touch("touchStart", [[px, py]]);
      await page.waitForTimeout(700);
      await touch("touchEnd", []);
      await shot("15-plot-menu");
      await page.locator(".ts-cm-sheet-cancel").click().catch(() => {});
    }
    await tap(".ph-title");
    await shot("16-docs-sheet");
    await esc();
  }

  await cmd("app.settings");
  await page.waitForTimeout(500);
  await shot("17-settings");
  await esc();

  await cmd("app.commandPalette");
  await page.keyboard.type("res");
  await shot("18-palette");
  await esc();

  await cmd("file.saveAs").catch(() => {});
  await shot("19-save-as");
  await esc();

  await ctx.close();
}
await browser.close();
