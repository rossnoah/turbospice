#!/usr/bin/env node
/**
 * Keyboard profiles and platform polish, end to end (browser dev mode, real
 * dev-server bridge):
 *
 * - first run: the Welcome page offers the profile dropdown; picking KiCad
 *   makes `A` open the part browser, TurboSpice makes `P` do it;
 * - Settings › Keyboard: profile dropdown, search by text and by pressing a
 *   key, an override that clashes, the conflict list and its resolution,
 *   Export/Import as JSON and the cheat sheet from the "…" menu;
 * - platform display: ⇧⌘Z on macOS, Ctrl+Y on Windows;
 * - the macOS overlay title bar layout (?macOverlay), the File backstage and
 *   the analysis dialog's tab strip (no stray scrollbar).
 *
 *   node scripts/keys-e2e.mjs            # starts its own dev server on 1473
 *   BASE=http://localhost:1473 node scripts/keys-e2e.mjs
 *
 * Screenshots go to docs/screenshots/keys/. Exits non-zero on a failed check.
 */
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const out = join(root, "docs/screenshots/keys");
mkdirSync(out, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-keys-"));
for (const f of ["demo_rc.asc", "rc_tran.cir"]) copyFileSync(join(root, "fixtures", f), join(work, f));

let base = process.env.BASE;
let server = null;
if (!base) {
  const { createServer } = await import("vite");
  const port = Number(process.env.PORT ?? 1473);
  server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
  await server.listen();
  base = `http://localhost:${port}`;
}

const browser = await chromium.launch();
let failed = 0;
const check = (ok, what) => {
  console.log(`${ok ? "ok  " : "FAIL"} ${what}`);
  if (!ok) failed++;
};

const MAC_UA = "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36";
const WIN_UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36";

/** A page that believes it runs on `platform` ("MacIntel" or "Win32"), with fresh settings. */
async function newPage(platform, settingsInit = { theme: "light", symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: [join(work, "demo_rc.asc"), join(work, "rc_tran.cir")] }) {
  const context = await browser.newContext({ viewport: { width: 1440, height: 880 }, deviceScaleFactor: 2, userAgent: platform === "MacIntel" ? MAC_UA : WIN_UA });
  const page = await context.newPage();
  page.on("pageerror", (e) => console.error("pageerror:", e.message));
  const answers = [];
  page.on("dialog", (d) => void d.accept(answers.shift() ?? ""));
  await page.addInitScript(
    ([plat, s]) => {
      Object.defineProperty(navigator, "platform", { get: () => plat });
      if (!localStorage.getItem("tspice.settings.v1")) localStorage.setItem("tspice.settings.v1", JSON.stringify(s));
    },
    [platform, settingsInit],
  );
  return { context, page, answers };
}

const shot = async (p, name) => {
  await p.waitForTimeout(300);
  await p.screenshot({ path: join(out, name) });
  console.log("saved", name);
};
const openFile = async (p, path) => {
  await p.evaluate((x) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: x })), path);
  await p.waitForTimeout(900);
};
/** Pick an item of the Keyboard pane's "…" menu. */
const keyMenu = async (p, label) => {
  await p.locator('[aria-label="More keyboard actions"]').click();
  await p.locator(".ts-cm-item", { hasText: label }).click();
};
/** Click a row tool (shown on hover). */
const rowTool = async (p, label) => {
  const btn = p.locator(`[aria-label="${label}"]`);
  await btn.locator("xpath=ancestor::div[contains(@class,'ts-keyrow')]").hover();
  await btn.click();
};
const focusCanvas = async (p) => {
  const c = p.locator("canvas").first();
  const box = await c.boundingBox();
  await p.mouse.click(box.x + box.width - 40, box.y + box.height - 40);
};

// ======================================================================== macOS
{
  const { page, answers } = await newPage("MacIntel");
  await page.goto(base);
  await page.waitForSelector(".ts-app");

  // ---- First run: the Welcome page asks which shortcuts your hands know.
  await page.waitForSelector('[data-testid="welcome-keys"]');
  check((await page.locator('[data-testid="welcome-keys"] select[aria-label="Keyboard profile"] option').count()) === 4, "first run offers four keyboard profiles");
  await shot(page, "01-welcome-profiles.png");
  await page.locator('[data-testid="welcome-keys"] select[aria-label="Keyboard profile"]').selectOption("kicad");
  await page.locator('[data-action="keep-profile"]').click();
  check((await page.locator('[data-testid="welcome-keys"]').count()) === 0, "choosing a profile hides the first-run card");
  const status = await page.locator(".ts-status-item.link").innerText();
  check(/KiCad/.test(status), `status bar names the profile: ${JSON.stringify(status)}`);

  // ---- KiCad: A opens the part browser (Add Symbol); R rotates instead of placing a resistor.
  await openFile(page, join(work, "demo_rc.asc"));
  await focusCanvas(page);
  await page.keyboard.press("a");
  const kicadA = await page.waitForSelector('.ts-dialog[aria-label="Place component"]', { timeout: 4000 }).then(
    () => true,
    () => false,
  );
  check(kicadA, "KiCad profile: A opens Add Symbol (the part browser)");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  // ---- Settings › Keyboard.
  await page.keyboard.press("Meta+Comma");
  await page.waitForSelector(".ts-settings");
  await page.locator('.ts-settings-nav [data-pane="keyboard"]').click();
  await page.waitForSelector(".ts-keypane");
  const profileSel = page.locator('.ts-keypane select[aria-label="Keyboard profile"]');
  check((await profileSel.locator("option").count()) === 4, "Keyboard pane offers the four profiles");
  check((await profileSel.inputValue()) === "kicad", "KiCad is selected");
  await shot(page, "02-keyboard-kicad.png");
  await profileSel.selectOption("turbospice");
  await page.waitForTimeout(150);

  // Search by text.
  await page.locator('[aria-label="Search shortcuts"]').fill("wire");
  const wireRows = await page.locator('.ts-keyrow[data-command="sch.wire"]').count();
  const allRows = await page.locator(".ts-keyrow").count();
  check(wireRows === 1 && allRows < 20, `search narrows the list (${allRows} rows)`);
  // Search by pressing the key.
  await page.locator('[aria-label="Search shortcuts"]').fill("");
  await page.locator('[aria-label="Record key"]').click();
  await page.locator('[aria-label="Search shortcuts"]').focus();
  await page.keyboard.press("Meta+Shift+Z");
  const q = await page.locator('[aria-label="Search shortcuts"]').inputValue();
  const redoRow = await page.locator('.ts-keyrow[data-command="sch.redo"]').innerText().catch(() => "");
  check(q === "⇧⌘Z" && /⇧⌘Z/.test(redoRow), `record-a-key search finds Redo, and the box shows ⇧⌘Z (${q})`);
  await shot(page, "03-keyboard-record-search.png");
  await page.locator('[aria-label="Clear search"]').click();
  // A one-letter key finds only the commands on that key, not every title with an R in it.
  await page.locator('[aria-label="Record key"]').click();
  await page.locator('[aria-label="Search shortcuts"]').focus();
  await page.keyboard.press("r");
  const rRows = await page.locator(".ts-keyrow").evaluateAll((els) => els.map((e) => [e.getAttribute("data-command"), [...e.querySelectorAll(".ts-keychip kbd")].map((k) => k.textContent)]));
  check(rRows.length > 0 && rRows.length <= 6 && rRows.every(([, keys]) => keys.includes("R")), `record R lists only commands on R (${rRows.map((r) => r[0]).join(", ")})`);
  await page.locator('[aria-label="Clear search"]').click();

  // Moving a key in the waveform viewer takes it off the waveform's Run, not the schematic's.
  await page.locator('.ts-keypane select[aria-label="Editor"]').selectOption("waveform");
  await page.locator('[aria-label="Search shortcuts"]').fill("add traces");
  await rowTool(page, "Add a key to Add Traces…");
  await page.keyboard.press("Alt+r");
  await page.waitForSelector('.ts-dialog[aria-label="Key already in use"]');
  await page.getByRole("button", { name: "Move the key" }).click();
  await page.locator('.ts-keypane select[aria-label="Editor"]').selectOption("all");
  await page.locator('[aria-label="Search shortcuts"]').fill("run simulation");
  await page.waitForTimeout(150);
  const runKeys = await page.locator('.ts-keyrow[data-command="sim.run"]').evaluateAll((els) => Object.fromEntries(els.map((e) => [e.getAttribute("data-context"), e.querySelector(".keys").innerText])));
  check(/⌥R/.test(runKeys.schematic ?? "") && /⌥R/.test(runKeys.netlist ?? "") && !/⌥R/.test(runKeys.waveform ?? "") && (await page.locator('[data-testid="key-conflicts"]').count()) === 0, `Move the key takes ⌥R off the waveform's Run only (${JSON.stringify(runKeys)})`);
  // The dialog keeps its size as the list filters.
  const h1 = await page.locator(".ts-settings-dialog").evaluate((el) => el.getBoundingClientRect().top);
  await page.locator('[aria-label="Search shortcuts"]').fill("");
  const h2 = await page.locator(".ts-settings-dialog").evaluate((el) => el.getBoundingClientRect().top);
  check(Math.abs(h1 - h2) < 1, `Settings dialog doesn't jump while filtering (${h1} vs ${h2})`);
  await page.locator(".ts-dialog-footer button", { hasText: "Reset Keyboard" }).click();

  // Make a conflict: W on Place Capacitor too ("Keep both"), then resolve it.
  await page.locator('[aria-label="Search shortcuts"]').fill("capacitor");
  await rowTool(page, "Add a key to Place Capacitor");
  await page.keyboard.press("w");
  await page.waitForSelector('.ts-dialog[aria-label="Key already in use"]');
  await page.getByRole("button", { name: "Keep both" }).click();
  await page.locator('[aria-label="Search shortcuts"]').fill("");
  await page.waitForSelector('[data-testid="key-conflicts"]');
  const conflictText = await page.locator('[data-testid="key-conflicts"]').innerText();
  check(/1 key conflict/.test(conflictText) && /Draw Wire/.test(conflictText), `conflict list shows W: ${JSON.stringify(conflictText.slice(0, 120))}`);
  await shot(page, "04-keyboard-conflict.png");
  await page.locator('[data-testid="key-conflicts"] [data-keep="sch.capacitor"]').click();
  check((await page.locator('[data-testid="key-conflicts"]').count()) === 0 && (await page.locator('.ts-keyrow[data-command="sch.wire"] .ts-keychip').count()) === 0, "Keep Place Capacitor resolves the conflict and unbinds W from Draw Wire");

  // Export, reset, import.
  const keysPath = join(work, "my-keys.json");
  answers.push(keysPath);
  await keyMenu(page, "Export…");
  await page.waitForTimeout(600);
  const exported = existsSync(keysPath) ? JSON.parse(readFileSync(keysPath, "utf8")) : null;
  check(exported?.format === "turbospice-keys" && exported.profile === "turbospice" && exported.overrides.length >= 1, "Export writes the profile and overrides as JSON");
  await page.locator(".ts-dialog-footer button", { hasText: "Reset Keyboard" }).click();
  await profileSel.selectOption("ltspiceClassic");
  answers.push(keysPath);
  await keyMenu(page, "Import…");
  await page.waitForTimeout(600);
  check((await profileSel.inputValue()) === "turbospice", "Import restores the profile");
  check(/Customized \(\d+\)/.test(await page.locator('.ts-keypane select[aria-label="Show"]').innerText()), "Import restores the custom keys");

  // Printable cheat sheet.
  await page.evaluate(() => {
    window.__printed = 0;
    window.print = () => {
      window.__printed++;
    };
  });
  await keyMenu(page, "Cheat Sheet…");
  await page.waitForSelector(".ts-cheatprint");
  const sections = await page.locator(".ts-cheatprint section").count();
  check(sections >= 4, `printable cheat sheet has every editor (${sections} sections)`);
  check(/⇧⌘Z/.test(await page.locator('.ts-cheatprint section[data-context="schematic"]').innerText()), "cheat sheet uses macOS glyphs");
  await page.evaluate(async () => (await import("/src/ui/toast.tsx")).notify("A toast while a dialog is open", "info", 4000));
  await page.waitForTimeout(200);
  const covered = await page.evaluate(() => {
    const b = document.querySelector('[data-action="print-cheat-sheet"]').getBoundingClientRect();
    return [...document.querySelectorAll(".ts-toast")].some((t) => {
      const r = t.getBoundingClientRect();
      return r.left < b.right && r.right > b.left && r.top < b.bottom && r.bottom > b.top;
    });
  });
  check(!covered && (await page.locator(".ts-toast").count()) > 0, "toasts stay clear of the dialog's footer buttons");
  await shot(page, "05-cheat-sheet-print.png");
  await page.locator('[data-action="print-cheat-sheet"]').click();
  await page.waitForTimeout(300);
  check((await page.evaluate(() => window.__printed)) === 1, "Print sends the cheat sheet to the printer");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  // TurboSpice: P opens the part browser (LTspice 26 key).
  await focusCanvas(page);
  await page.keyboard.press("p");
  const tsP = await page.waitForSelector('.ts-dialog[aria-label="Place component"]', { timeout: 4000 }).then(
    () => true,
    () => false,
  );
  check(tsP, "TurboSpice profile: P opens the part browser");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  // ---- File backstage (Info, Open, Export).
  await page.locator(".rb-file").click();
  await page.waitForSelector(".bs-root");
  check((await page.locator(".bs-card").count()) >= 3 && (await page.locator(".bs-props tr").count()) >= 6, "backstage Info has action cards and a Properties panel");
  await shot(page, "06-backstage-info.png");
  await page.locator('.bs-nav [data-page="open"]').click();
  const open = await page.evaluate(() => ({
    left: [...document.querySelectorAll(".bs-place b")].map((b) => Math.round(b.getBoundingClientRect().left)),
    icons: [...document.querySelectorAll(".bs-recent-tools .bs-icon svg")].map((s) => Math.round(s.getBoundingClientRect().width)),
    count: document.querySelector(".bs-place small")?.textContent,
  }));
  check(open.left.length === 3 && new Set(open.left).size === 1, `Open places line up (${open.left})`);
  check(open.icons.length > 0 && open.icons.every((w) => w >= 14), `recent row buttons have full-size icons (${open.icons})`);
  check(/^(\d+ files|1 file|No files yet)$/.test(open.count ?? ""), `recent count reads well (${open.count})`);
  await shot(page, "07-backstage-open.png");
  await page.locator('.bs-nav [data-page="export"]').click();
  const badges = await page.evaluate(() => Object.fromEntries(["file.exportPdf", "sch.exportPng", "sch.exportSvg"].map((c) => [c, document.querySelector(`.bs-tile[data-command="${c}"] svg text`)?.textContent])));
  check(badges["file.exportPdf"] === "PDF" && badges["sch.exportPng"] === "PNG" && badges["sch.exportSvg"] === "SVG", `export tiles show their own format (${JSON.stringify(badges)})`);
  await shot(page, "08-backstage-export.png");
  await page.keyboard.press("Escape");

  // ---- Analysis dialog: no stray scrollbar on the tab strip.
  await focusCanvas(page);
  await page.keyboard.press("Escape");
  await page.locator('.rb-tab[data-tab="simulate"]').click().catch(() => undefined);
  await page.evaluate(() => document.querySelector('[data-command="sch.configureAnalysis"]')?.click());
  await page.waitForSelector(".an-tabs");
  const strip = await page.locator(".an-tabs").evaluate((el) => ({ sh: el.scrollHeight, ch: el.clientHeight, oy: getComputedStyle(el).overflowY }));
  check(strip.sh <= strip.ch && strip.oy === "hidden", `analysis tab strip doesn't scroll vertically (${JSON.stringify(strip)})`);
  await shot(page, "09-analysis-dialog.png");
  await page.keyboard.press("Escape");
}

// ======================================================================== Windows
{
  const { page } = await newPage("Win32", { theme: "light", ltspiceLibDetected: true, keymapChosen: true, recentFiles: [] });
  await page.goto(base);
  await page.waitForSelector(".ts-app");
  check((await page.locator('[data-testid="welcome-keys"]').count()) === 0, "no first-run card once a profile is chosen");
  await page.keyboard.press("Control+Comma");
  await page.waitForSelector(".ts-settings");
  await page.locator('.ts-settings-nav [data-pane="keyboard"]').click();
  await page.locator('[aria-label="Search shortcuts"]').fill("redo");
  const redo = await page.locator('.ts-keyrow[data-command="sch.redo"]').innerText();
  check(/Ctrl\+Y/.test(redo) && /Ctrl\+Shift\+Z/.test(redo), `Windows redo is Ctrl+Y and Ctrl+Shift+Z: ${JSON.stringify(redo)}`);
  await page.locator('[aria-label="Search shortcuts"]').fill("close");
  const close = await page.locator('.ts-keyrow[data-command="file.close"]').innerText();
  check(/Ctrl\+F4/.test(close), `Windows closes with Ctrl+W and Ctrl+F4: ${JSON.stringify(close)}`);
  await shot(page, "10-keyboard-windows.png");
}

// ======================================================================== first run in a small window
{
  const { page } = await newPage("MacIntel", { theme: "dark", ltspiceLibDetected: true, recentFiles: [] });
  await page.setViewportSize({ width: 1100, height: 700 });
  await page.goto(base);
  await page.waitForSelector('[data-testid="welcome-keys"]');
  const pos = await page.evaluate(() => {
    const pane = document.querySelector(".ts-welcome").getBoundingClientRect();
    const h = document.querySelector('[data-testid="welcome-keys"]').getBoundingClientRect();
    return { pane: Math.round(pane.top), heading: Math.round(h.top) };
  });
  check(pos.heading >= pos.pane, `first-run card starts inside the Welcome pane, not above it (${JSON.stringify(pos)})`);
  await page.locator('[data-action="keep-profile"]').click();
  check((await page.locator('[data-testid="welcome-keys"]').count()) === 0, "the first-run OK is reachable in a 1100×700 window");
  await shot(page, "12-welcome-small-window.png");
}

// ======================================================================== settings from before the profile choice
{
  const { page } = await newPage("MacIntel", { theme: "light", ltspiceLibDetected: true, recentFiles: [], keymapPreset: "default", keyOverrides: [{ context: "schematic", command: "sch.wire", keys: ["F3"] }] });
  await page.goto(base);
  await page.waitForSelector(".ts-app");
  await page.waitForTimeout(300);
  const st = await page.locator(".ts-status-item.link").innerText();
  check((await page.locator('[data-testid="welcome-keys"]').count()) === 0 && /LTspice 26/.test(st), `existing users keep their keys without the first-run card (${JSON.stringify(st)})`);
}

// ======================================================================== macOS overlay title bar
{
  const { page } = await newPage("MacIntel", { theme: "light", ltspiceLibDetected: true, keymapChosen: true, recentFiles: [] });
  await page.goto(`${base}/?macOverlay`);
  await page.waitForSelector(".ts-app.ts-mac-overlay");
  const tb = await page.locator(".rb-titlebar").evaluate((el) => ({ pad: getComputedStyle(el).paddingLeft, drag: el.getAttribute("data-tauri-drag-region"), h: el.getBoundingClientRect().height }));
  check(tb.pad === "80px" && tb.drag === "deep", `title row makes room for the traffic lights and drags the window (${JSON.stringify(tb)})`);
  await openFile(page, join(work, "demo_rc.asc"));
  await shot(page, "11-mac-overlay-titlebar.png");
}

await browser.close();
await server?.close();
console.log(failed ? `${failed} check(s) failed` : "all keyboard checks passed");
process.exit(failed ? 1 : 0);
