#!/usr/bin/env node
/**
 * REVIEW-2 group A checks in headless Chromium (browser dev mode, real
 * dev-server bridge): the cursor rail keeps its width (G-06), the cheat
 * sheet closes with Esc and stays under the backstage (G-07), dialogs don't
 * clip their buttons (G-05), the waveform ribbon fits at 1440 px (G-04),
 * the setup commands work from a plot (G-10) and the generated netlist
 * shows X1 (G-03). Screenshots go to docs/screenshots/ui-native/.
 *
 *   node scripts/ui-native-e2e.mjs              # starts Vite on port 1482
 *   PORT=1482 REUSE=1 node scripts/ui-native-e2e.mjs   # use a running dev server
 *
 * Uses only our own fixture circuits.
 */
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const out = join(root, "docs/screenshots/ui-native");
mkdirSync(out, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-uinative-"));
for (const f of ["demo_rc.asc", "demo_block.asy", "hier_top.asc", "hier_div.asc", "hier_div.asy"]) copyFileSync(join(root, "fixtures", f), join(work, f));
writeFileSync(join(work, "demo_rc_load.asc"), readFileSync(join(root, "fixtures/demo_rc.asc"), "utf8").replace("SYMATTR InstName R1", "SYMATTR InstName Load"));

const port = Number(process.env.PORT ?? 1482);
let server = null;
if (!process.env.REUSE) {
  const { createServer } = await import("vite");
  server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
  await server.listen();
}

const only = process.argv[2];
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? "ok  " : "FAIL"} ${what}`);
  if (!ok) failures.push(what);
};

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
page.on("pageerror", (e) => console.error("pageerror:", e.message));
await page.addInitScript(() => {
  if (!localStorage.getItem("tspice.settings.v1")) {
    localStorage.setItem("tspice.settings.v1", JSON.stringify({ theme: "light", symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, keymapChosen: true }));
  }
});
const shot = async (name) => {
  await page.waitForTimeout(300);
  await page.screenshot({ path: join(out, name) });
};
const open = async (p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForTimeout(900);
};
const run = (id) => page.evaluate((c) => window.__tspice.executeCommand?.(c) ?? window.dispatchEvent(new CustomEvent("tspice:command", { detail: c })), id);

await page.goto(`http://localhost:${port}/`);
await page.waitForSelector(".ts-app");

// A schematic, run it, so a plot is open above it.
await open(join(work, "demo_rc.asc"));
await page.locator("canvas.sch-canvas").first().click({ position: { x: 200, y: 200 } });
await page.keyboard.press("Escape");
await page.keyboard.press("Alt+R");
await page.waitForSelector(".ts-tab:has-text('demo_rc.raw')", { timeout: 90000 });
await page.waitForTimeout(1200);

if (!only || only === "g10") {
  // G-10: with the plot active, the Simulate tab's setup commands are enabled.
  await page.locator(".ts-tab:has-text('demo_rc.raw')").first().click();
  await page.locator(".rb-tab:has-text('Simulate')").click();
  await page.waitForTimeout(300);
  for (const label of ["Configure Analysis", ".step Sweep", "Directive", "Netlist"]) {
    const b = page.locator(`.rb-body button:has-text("${label}")`).first();
    check((await b.count()) > 0 && !(await b.isDisabled()), `G-10 "${label}" enabled with the plot active`);
  }
  await shot("g10-simulate-tab-plot-active.png");
  await page.locator('.rb-body button:has-text("Configure Analysis")').first().click();
  await page.waitForSelector(".ts-dialog", { timeout: 5000 }).catch(() => null);
  check((await page.locator(".ts-dialog").count()) > 0, "G-10 Configure Analysis opens from the plot");
  await shot("g10-configure-from-plot.png");
  await page.keyboard.press("Escape");
  await page.waitForTimeout(300);

  // .step Sweep from the plot: OK brings the schematic forward with the new line floating, and a click places it.
  await page.locator(".ts-tab:has-text('demo_rc.raw')").first().click();
  await page.locator(".rb-tab:has-text('Simulate')").click();
  await page.waitForTimeout(200);
  await page.locator('.rb-body button:has-text(".step Sweep")').first().click();
  await page.waitForSelector(".ts-dialog", { timeout: 5000 });
  await page.locator(".ts-dialog-footer button:has-text('OK')").first().click();
  await page.waitForTimeout(500);
  const placing = await page.evaluate(() => {
    const d = window.__tspice.workspace.activeDoc();
    return { kind: d?.kind, mode: d?.editor?.modeKind ?? null };
  });
  check(placing.kind === "schematic" && placing.mode !== "none" && placing.mode !== null, `G-10 .step from the plot brings the schematic forward to place the line (${JSON.stringify(placing)})`);
  await shot("g10-step-placing.png");
  const canvas = page.locator(".ts-group.active canvas.sch-canvas, canvas.sch-canvas").first();
  const box = await canvas.boundingBox();
  await page.mouse.move(box.x + box.width * 0.6, box.y + box.height * 0.7);
  await page.mouse.click(box.x + box.width * 0.6, box.y + box.height * 0.7);
  await page.waitForTimeout(400);
  const placed = await page.evaluate(() => window.__tspice.workspace.activeDoc()?.schematic?.texts.some((t) => /^\s*\.step\b/im.test(t.text)) ?? false);
  check(placed, "G-10 the .step line lands on the schematic");
  await page.keyboard.press("Escape");
  await page.evaluate(() => window.__tspice.workspace.activeDoc()?.undo?.());
  await page.waitForTimeout(300);
}

if (!only || only === "g02") {
  // G-02/G-07: a focused text field keeps Cmd/Ctrl+A/C/V and its Esc.
  await page.locator(".ts-tab:has-text('demo_rc.asc')").first().click();
  await page.waitForTimeout(300);
  const field = page.locator('input[placeholder*="Search parts" i]').first();
  if (await field.count()) {
    await field.click();
    await field.fill("resistor");
    const prevented = await field.evaluate((el) =>
      ["a", "c", "v"].map((k) => {
        const ev = new KeyboardEvent("keydown", { key: k, code: `Key${k.toUpperCase()}`, metaKey: navigator.platform.includes("Mac"), ctrlKey: !navigator.platform.includes("Mac"), bubbles: true, cancelable: true });
        el.dispatchEvent(ev);
        return ev.defaultPrevented;
      }),
    );
    check(prevented.every((p) => !p), `G-02 Cmd/Ctrl+A/C/V in a text field stay with the field (${prevented})`);
    await page.keyboard.press("ControlOrMeta+A");
    const sel = await page.evaluate(() => window.__tspice.workspace.activeDoc()?.editor?.hasSelection?.() ?? false);
    check(!sel, "G-02 Cmd/Ctrl+A in the search field doesn't select the schematic");
    await page.locator("canvas.sch-canvas").first().click({ position: { x: 60, y: 60 } });
    await page.keyboard.press("Escape");
    await page.keyboard.press("ControlOrMeta+/");
    await page.waitForSelector(".ts-cheat");
    await field.click();
    const escPrevented = await field.evaluate((el) => {
      let seen = false;
      el.addEventListener("keydown", (e) => (seen = seen || e.key === "Escape"), { once: true });
      el.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", code: "Escape", bubbles: true, cancelable: true }));
      return seen;
    });
    check(escPrevented, "G-07 Esc in a text field reaches the field while the cheat sheet is open");
    await page.waitForTimeout(200);
    check((await page.locator(".ts-cheat").count()) === 0, "G-07 an Esc the field didn't use still closes the cheat sheet");
    await field.fill("");
  } else check(false, "G-02 found the Search parts field");
}

if (!only || only === "g04") {
  // G-04: the waveform ribbon fits the window at 1440 px and narrower.
  await page.locator(".ts-tab:has-text('demo_rc.raw')").first().click();
  for (const w of [1440, 1280, 1024, 800]) {
    await page.setViewportSize({ width: w, height: 900 });
    await page.waitForTimeout(400);
    const tab = page.locator(".rb-tab.contextual").first();
    if (await tab.count()) await tab.click();
    await page.waitForTimeout(300);
    const right = await page.evaluate(() => Math.max(...[...document.querySelectorAll(".rb-body .rb-group")].map((g) => g.getBoundingClientRect().right)));
    check(right <= w + 0.5, `G-04 waveform ribbon fits at ${w}px (right edge ${Math.round(right)})`);
    await shot(`g04-waveform-ribbon-${w}.png`);
  }
  // A collapsed group opens as a drop-down with its commands.
  const collapsed = page.locator(".rb-group.collapsed .rb-collapsed-btn").first();
  if (await collapsed.count()) {
    await collapsed.click();
    await page.waitForTimeout(300);
    check((await page.locator(".rb-group-popup button").count()) > 0, "G-04 a collapsed group opens as a drop-down");
    await shot("g04-collapsed-group-open.png");
    await page.keyboard.press("Escape");
  } else check(false, "G-04 some group collapses at 800px");
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.waitForTimeout(400);
}

if (!only || only === "g06") {
  // G-06: opening a symbol in the lower tile keeps the cursor rail readable.
  await page.locator(".ts-tab:has-text('demo_rc.raw')").first().click();
  await page.evaluate(() => {
    const w = window.__tspice.workspace.allDocs().find((d) => d.kind === "waveform");
    w.addTraces(["V(out)"]);
    w.placeCursor();
  });
  await page.waitForTimeout(400);
  // The schematic's tile (below the plot) is active, so the symbol opens there.
  await page.locator(".ts-tab:has-text('demo_rc.asc')").first().click();
  await open(join(work, "demo_block.asy"));
  await page.waitForTimeout(600);
  const rail = await page.evaluate(() => {
    const r = document.querySelector("[data-testid=readout-rail]");
    if (!r) return null;
    const b = r.getBoundingClientRect();
    const host = r.closest(".ts-group") ?? r.parentElement;
    const h = host.getBoundingClientRect();
    return { w: b.width, right: b.right, hostRight: h.right };
  });
  check(!!rail && rail.w >= 200 && rail.right <= rail.hostRight + 1, `G-06 cursor rail keeps its width (${rail ? Math.round(rail.w) : "none"} px, right ${rail ? Math.round(rail.right) : "-"} / tile ${rail ? Math.round(rail.hostRight) : "-"})`);
  await shot("g06-rail-with-symbol-below.png");
  // In a narrow window the plot keeps its room: the readout floats instead of docking.
  await page.setViewportSize({ width: 1024, height: 768 });
  await page.waitForTimeout(500);
  const narrow = await page.evaluate(() => {
    const v = [...document.querySelectorAll("[data-testid=waveform-view]")].find((e) => e.getBoundingClientRect().width > 0);
    return { w: v ? Math.round(v.getBoundingClientRect().width) : null, rail: !!document.querySelector("[data-testid=readout-rail]"), readout: !!document.querySelector("[data-testid=cursor-readout]") };
  });
  check(narrow.w !== null && narrow.w < 640 ? !narrow.rail && narrow.readout : narrow.rail, `G-06 a narrow plot floats the readout instead of the rail (${JSON.stringify(narrow)})`);
  await shot("g06-narrow-plot-floating-readout.png");
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.waitForTimeout(400);
}

if (!only || only === "g07") {
  // G-07: the cheat sheet closes with Esc and sits under the File backstage.
  await page.locator("canvas.sch-canvas").first().click({ position: { x: 100, y: 100 } }).catch(() => undefined);
  await page.keyboard.press("ControlOrMeta+/");
  await page.waitForSelector(".ts-cheat");
  await page.locator(".rb-file, .rb-tab:has-text('File'), button:has-text('File')").first().click();
  await page.waitForTimeout(400);
  const covered = await page.evaluate(() => {
    const c = document.querySelector(".ts-cheat");
    if (!document.querySelector(".bs-root")) return null;
    if (!c) return true;
    const r = c.getBoundingClientRect();
    const top = document.elementFromPoint(r.left + r.width / 2, r.top + 20);
    return !!top && !c.contains(top);
  });
  check(covered === true, "G-07 the cheat sheet is not over the File backstage");
  await shot("g07-backstage-over-cheat-sheet.png");
  await page.keyboard.press("Escape");
  await page.waitForTimeout(300);
  check((await page.locator(".ts-cheat").count()) === 1, "G-07 Esc closes the backstage first; the sheet comes back");
  await page.keyboard.press("Escape");
  await page.waitForTimeout(300);
  check((await page.locator(".ts-cheat").count()) === 0, "G-07 Esc then closes the cheat sheet");
}

if (!only || only === "g05") {
  // G-05: the three-button "Unplaced SPICE directive" dialog shows every button whole.
  await page.locator(".ts-tab:has-text('demo_rc.asc')").first().click();
  await page.waitForTimeout(300);
  await page.locator("canvas.sch-canvas").last().click({ position: { x: 300, y: 200 } });
  await page.keyboard.press("Escape");
  await page.keyboard.press(".");
  await page.waitForSelector(".ts-dialog");
  await page.keyboard.type(".param x=1");
  await page.keyboard.press("ControlOrMeta+Enter");
  await page.waitForTimeout(400);
  await page.mouse.move(500, 600);
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-dialog:has-text('Unplaced')", { timeout: 5000 }).catch(() => null);
  const clipped = await page.evaluate(() => {
    const d = document.querySelector(".ts-dialog");
    if (!d) return null;
    const db = d.getBoundingClientRect();
    return [...d.querySelectorAll(".ts-dialog-footer button")].some((b) => {
      const r = b.getBoundingClientRect();
      return r.left < db.left - 0.5 || r.right > db.right + 0.5 || b.scrollWidth > b.clientWidth + 1;
    });
  });
  check(clipped === false, "G-05 the unplaced-directive dialog shows its buttons whole");
  await shot("g05-unplaced-directive-dialog.png");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
}

if (!only || only === "g03") {
  // G-03: the generated netlist shows X1, not X§X1.
  await open(join(work, "hier_top.asc"));
  await page.waitForTimeout(500);
  await run("view.netlist");
  await page.waitForTimeout(1500);
  const txt = await page.evaluate(() => [...document.querySelectorAll(".cm-content")].map((e) => e.textContent).join("\n"));
  check(!txt.includes("§"), "G-03 the netlist view shows no §");
  // A resistor named Load keeps its R§ prefix (Load alone would read as an inductor).
  await open(join(work, "demo_rc_load.asc"));
  await page.waitForTimeout(500);
  await run("view.netlist");
  await page.waitForTimeout(1500);
  const lines = await page.evaluate(() => [...document.querySelectorAll(".cm-line")].map((e) => e.textContent));
  check(lines.some((l) => /^R§Load\s/.test(l)) && !lines.some((l) => /^Load\s/.test(l)), "G-03 R§Load keeps its element letter in the netlist view");
  await shot("g03-netlist-view.png");
}

await browser.close();
await server?.close();
if (failures.length) {
  console.error(`\n${failures.length} check(s) failed`);
  process.exit(1);
}
console.log("\nall checks passed");
