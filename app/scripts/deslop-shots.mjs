#!/usr/bin/env node
/**
 * Screenshots of the welcome page, every Settings pane, the keyboard page and
 * the File backstage, for the de-slop review.
 *
 *   BASE=http://localhost:1531 node scripts/deslop-shots.mjs [prefix]
 *
 * Writes docs/screenshots/deslop/<prefix>-*.png.
 */
import { copyFileSync, mkdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const out = join(root, "docs/screenshots/deslop");
mkdirSync(out, { recursive: true });
const prefix = process.argv[2] ?? "after";
const base = process.env.BASE ?? "http://localhost:1531";
const work = mkdtempSync(join(tmpdir(), "tspice-deslop-"));
for (const f of ["demo_rc.asc", "rc_tran.cir"]) copyFileSync(join(root, "fixtures", f), join(work, f));
const theme = process.env.THEME ?? "light";

const browser = await chromium.launch();
const MAC_UA = "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36";
const shot = async (p, name, el) => {
  await p.waitForTimeout(250);
  const path = join(out, `${prefix}-${name}.png`);
  if (el) await p.locator(el).first().screenshot({ path });
  else await p.screenshot({ path });
  console.log("saved", path);
};

async function newPage(s) {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1, userAgent: MAC_UA });
  const page = await context.newPage();
  page.on("pageerror", (e) => console.error("pageerror:", e.message));
  await page.addInitScript(
    (st) => {
      Object.defineProperty(navigator, "platform", { get: () => "MacIntel" });
      localStorage.setItem("tspice.settings.v1", JSON.stringify(st));
    },
    s,
  );
  await page.goto(base);
  await page.waitForSelector(".ts-app");
  return page;
}

const recent = [join(work, "demo_rc.asc"), join(work, "rc_tran.cir")];
{
  const page = await newPage({ theme, symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: recent });
  await shot(page, "01-welcome-firstrun");
}
const page = await newPage({ theme, symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, keymapChosen: true, recentFiles: recent });
await shot(page, "02-welcome");
await page.keyboard.press("Meta+Comma");
await page.waitForSelector(".ts-settings");
const panes = await page.locator(".ts-settings-nav [data-pane]").evaluateAll((els) => els.map((e) => e.getAttribute("data-pane")));
for (const id of panes) {
  await page.locator(`.ts-settings-nav [data-pane="${id}"]`).click();
  await shot(page, `10-settings-${id}`, ".ts-dialog");
}
await page.locator('.ts-settings-nav [data-pane="keyboard"]').click();
const row = page.locator(".ts-keyrow[data-command]").nth(2);
await row.hover();
await shot(page, "20-keyboard-hover", ".ts-dialog");
const more = page.locator('[aria-label="More keyboard actions"]');
if (await more.count()) {
  await more.click();
  await shot(page, "21-keyboard-menu", ".ts-dialog");
  await page.keyboard.press("Escape");
}
await page.keyboard.press("Escape");
await page.waitForTimeout(200);
await page.evaluate((x) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: x })), recent[0]);
await page.waitForTimeout(1000);
await page.locator(".rb-file").click();
await page.waitForSelector(".bs-root");
await shot(page, "30-backstage-info");
for (const p of ["new", "open", "export"]) {
  await page.locator(`.bs-nav [data-page="${p}"]`).click();
  await shot(page, `3${["new", "open", "export"].indexOf(p) + 1}-backstage-${p}`);
}
await browser.close();
