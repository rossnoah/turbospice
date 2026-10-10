#!/usr/bin/env node
/**
 * Platform workstream end-to-end checks and screenshots (browser dev mode,
 * real dev-server bridge): rich ribbon tooltips, menu hover → status bar,
 * F1 help at the focused directive, the cheat sheet, the examples gallery,
 * print preview and Export PDF, the AI-assistant dialog, settings panes,
 * tab right-click menu and floating a document.
 *
 *   node scripts/platform-e2e.mjs            # starts its own dev server
 *   BASE=http://localhost:1436 node scripts/platform-e2e.mjs
 *
 * Screenshots go to docs/screenshots/platform/. Exits non-zero on a failed check.
 */
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const out = join(root, "docs/screenshots/platform");
mkdirSync(out, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-platform-"));
for (const f of ["demo_rc.asc", "rc_tran.cir"]) copyFileSync(join(root, "fixtures", f), join(work, f));

let base = process.env.BASE;
let server = null;
if (!base) {
  const { createServer } = await import("vite");
  const port = Number(process.env.PORT ?? 1437);
  server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
  await server.listen();
  base = `http://localhost:${port}`;
}

const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1440, height: 880 }, deviceScaleFactor: 2 });
const page = await context.newPage();
page.on("pageerror", (e) => console.error("pageerror:", e.message));
const dialogAnswers = [];
page.on("dialog", (d) => void d.accept(dialogAnswers.shift() ?? ""));

let failed = 0;
const check = (ok, what) => {
  console.log(`${ok ? "ok  " : "FAIL"} ${what}`);
  if (!ok) failed++;
};
const shot = async (name, p = page) => {
  await p.waitForTimeout(350);
  await p.screenshot({ path: join(out, name) });
  console.log("saved", name);
};
const open = async (p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForTimeout(900);
};
const mod = process.platform === "darwin" ? "Meta" : "Control";

await page.addInitScript(
  ([recent]) => {
    if (!localStorage.getItem("tspice.settings.v1"))
      localStorage.setItem("tspice.settings.v1", JSON.stringify({ theme: "light", symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: recent }));
  },
  [[join(work, "demo_rc.asc"), join(work, "rc_tran.cir"), join(work, "sub", "demo_rc.asc")]],
);
await page.goto(base);
await page.waitForSelector(".ts-app");

// ---- Welcome + ribbon with no document: icons are multi-coloured, not grey.
await shot("welcome-ribbon.png");
const multi = await page.locator(".rb-body [data-office-icon]").count();
check(multi >= 4, `ribbon shows multi-coloured pictures with no document open (${multi})`);

// ---- Rich tooltip: title, shortcut and description.
await page.locator('.rb-body [data-command="file.open"]').hover();
await page.waitForSelector(".ts-tip");
const tip = await page.locator(".ts-tip").innerText();
check(/Open/.test(tip) && /Open a schematic/.test(tip) && /O/.test(tip), `ribbon tooltip shows title, key and description: ${JSON.stringify(tip)}`);
await shot("rich-tooltip.png");
await page.mouse.move(700, 600);

// ---- Recent-file right-click menu.
await page.locator(".ts-welcome-recent").first().click({ button: "right" });
await page.waitForSelector(".ts-context-menu");
await shot("recent-context-menu.png");
await page.keyboard.press("Escape");

// ---- Browser menu bar from the keyboard (F10); hovering an item fills the status bar.
await open(join(work, "demo_rc.asc"));
await page.keyboard.press("F10");
await page.waitForSelector(".ts-menubar .ts-menu-dropdown");
await page.locator(".ts-menu-title", { hasText: "File" }).hover();
await page.locator('.ts-menu-dropdown [data-command="file.exportPdf"]').hover();
const prompt = await page.locator(".ts-status-prompt").innerText().catch(() => "");
check(/PDF/.test(prompt), `menu hover puts the description in the status bar: ${JSON.stringify(prompt)}`);
await shot("menu-status-prompt.png");
await page.keyboard.press("Escape");

// ---- Tab right-click menu.
await page.locator(".ts-tab").first().click({ button: "right" });
await page.waitForSelector(".ts-context-menu");
await shot("tab-context-menu.png");
await page.keyboard.press("Escape");

// ---- Cheat sheet for the schematic editor.
await page.keyboard.press(`${mod}+Slash`);
await page.waitForSelector(".ts-cheat");
const cheat = await page.locator(".ts-cheat").innerText();
check(/Draw Wire/.test(cheat) && /Schematic editor/.test(cheat), "cheat sheet lists the schematic bindings");
await shot("cheat-sheet.png");
await page.locator('.ts-cheat [aria-label="Close cheat sheet"]').click();

// ---- F1 help at the directive under the netlist cursor.
await open(join(work, "rc_tran.cir"));
await page.locator(".cm-content").click();
await page.locator(".cm-line", { hasText: ".tran 5m" }).click();
await page.keyboard.press("F1");
await page.waitForSelector(".ts-help-body");
const topic = await page.locator(".ts-help-body").getAttribute("data-topic");
check(topic === "dot:.tran", `F1 opens help at the focused directive (${topic})`);
await shot("help-f1.png");
await page.locator('[aria-label="Close help"]').click();

// ---- Examples gallery: thumbnails, then open a copy.
await page.keyboard.press(`${mod}+K`);
await page.keyboard.type("Open Examples");
await page.keyboard.press("Enter");
await page.waitForSelector(".ts-ex-thumb img", { timeout: 20000 });
await page.waitForTimeout(1500);
await shot("examples-gallery.png");
check((await page.locator(".ts-ex-thumb img").count()) >= 6, "gallery shows rendered thumbnails");
await page.locator('[data-example="ce_amplifier.asc"] button').click();
await page.waitForTimeout(1200);
check((await page.locator(".ts-tab", { hasText: "ce_amplifier (copy)" }).count()) === 1, "Open a copy opens an unsaved copy");
await shot("example-opened.png");

// ---- Print preview, then Export PDF (one page with the whole drawing).
await page.keyboard.press(`${mod}+P`);
await page.waitForSelector(".ts-print-sheet img", { timeout: 15000 });
await shot("print-preview.png");
const pdfPath = join(work, "ce_amplifier.pdf");
dialogAnswers.push(pdfPath);
await page.getByRole("button", { name: /Export PDF/ }).click();
await page.waitForTimeout(2500);
const pdfOk = existsSync(pdfPath) && /\/Count 1\b/.test(readFileSync(pdfPath, "latin1"));
check(pdfOk, `Export PDF wrote a one-page PDF (${pdfPath})`);

// ---- Settings: search and panes.
await page.keyboard.press(`${mod}+Comma`);
await page.waitForSelector(".ts-settings");
await shot("settings-general.png");
await page.locator('[aria-label="Search settings"]').fill("symbol");
await shot("settings-search.png");
await page.locator('[aria-label="Search settings"]').fill("");
for (const id of ["paths", "keyboard", "simulator"]) {
  await page.locator(`.ts-settings-nav [data-pane="${id}"]`).click();
  await shot(`settings-${id}.png`);
}
await page.keyboard.press("Escape");

// ---- Symbol style: European resistors.
await page.keyboard.press(`${mod}+Comma`);
await page.locator('[data-style="iec"]').click();
await page.keyboard.press("Escape");
await page.waitForTimeout(1500);
await shot("symbol-style-iec.png");
await page.keyboard.press(`${mod}+Comma`);
await page.locator('[data-style="ansi"]').click();
await page.keyboard.press("Escape");

// ---- AI assistant dialog.
await page.keyboard.press(`${mod}+K`);
await page.keyboard.type("Connect AI");
await page.keyboard.press("Enter");
await page.waitForSelector(".ts-ai-detail");
check((await page.locator(".ts-ai-clients [role=tab]").count()) >= 6, "AI dialog lists the clients");
await page.locator(".ts-ai-clients [role=tab]", { hasText: "Cursor" }).click();
check((await page.locator(".ts-ai-detail pre").textContent())?.includes('"mcpServers"'), "picking a client shows its config");
await shot("ai-assistant.png");
await page.keyboard.press("Escape");

// ---- Ribbon tabs.
for (const t of ["home", "insert", "view", "tools"]) {
  await page.locator(`[data-tab="${t}"]`).click();
  await shot(`ribbon-${t}.png`);
}

// ---- Float the netlist into its own window.
await page.locator(".ts-tab", { hasText: "rc_tran.cir" }).click();
const [popup] = await Promise.all([
  context.waitForEvent("page"),
  (async () => {
    await page.keyboard.press(`${mod}+K`);
    await page.keyboard.type("Float Window");
    await page.keyboard.press("Enter");
  })(),
]);
await popup.setViewportSize({ width: 1000, height: 640 });
await popup.waitForSelector(".ts-float-bar");
await popup.waitForTimeout(1200);
await shot("float-window.png", popup);
check((await page.locator(".ts-tab", { hasText: "rc_tran.cir" }).count()) === 0, "floated document leaves the main window");
await popup.locator('[data-command="window.dock"]').click();
await page.waitForTimeout(1200);
check((await page.locator(".ts-tab", { hasText: "rc_tran.cir" }).count()) === 1, "Dock Back reopens it as a tab");

await browser.close();
await server?.close();
console.log(failed ? `${failed} check(s) failed` : "all platform checks passed");
process.exit(failed ? 1 : 0);
