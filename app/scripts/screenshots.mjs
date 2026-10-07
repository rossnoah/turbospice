#!/usr/bin/env node
/**
 * Drive the app in headless Chromium (browser dev mode, real dev-server
 * bridge) and save screenshots to docs/screenshots/.
 *
 *   pnpm screenshots            # all shots
 *   pnpm screenshots loop     # one shot (the run → waveform loop uses the built-in engine)
 *
 * Uses only our own fixture circuits and built-in symbols.
 */
import { copyFileSync, mkdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const out = join(root, "docs/screenshots");
mkdirSync(out, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-shots-"));
for (const f of ["demo_rc.asc", "diag_demo.asc", "rc_tran.cir", "rc_ac.raw", "rc_ac.plt", "rc_step.raw", "rc_step.log"]) copyFileSync(join(root, "fixtures", f), join(work, f));

const port = 1450;
const server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
await server.listen();

const dev = await fetch(`http://localhost:${port}/__tspice/default-paths`, { method: "POST", body: "{}" }).then((r) => r.json());
const sim = process.env.SIM ?? dev.dev_simulator ?? "";

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1440, height: 880 }, deviceScaleFactor: 2 });
page.on("pageerror", (e) => console.error("pageerror:", e.message));
await page.addInitScript(
  ([simCmd, recent]) => {
    if (!localStorage.getItem("tspice.settings.v1")) {
      localStorage.setItem(
        "tspice.settings.v1",
        JSON.stringify({ theme: "dark", simulator: { command: simCmd, args: [] }, symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: recent }),
      );
    }
  },
  [sim, [join(work, "demo_rc.asc"), join(work, "rc_tran.cir"), join(work, "rc_ac.raw")]],
);

const shot = async (name) => {
  await page.waitForTimeout(400);
  await page.screenshot({ path: join(out, name) });
  console.log("saved", name);
};
const open = async (p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForTimeout(800);
};
const only = process.argv[2];

await page.goto(`http://localhost:${port}/`);
await page.waitForSelector(".ts-app");
await page.evaluate(() => {
  // the dev bridge would otherwise fill in detected library folders
  const s = JSON.parse(localStorage.getItem("tspice.settings.v1"));
  s.symbolPaths = [];
  s.ltspiceLib = "";
  s.ltspiceLibDetected = true;
  localStorage.setItem("tspice.settings.v1", JSON.stringify(s));
});
await page.reload();
await page.waitForSelector(".ts-app");
if (!only || only === "welcome") await shot("welcome.png");

await open(join(work, "demo_rc.asc"));
await page.mouse.move(700, 500);
if (!only || only === "schematic") await shot("schematic.png");

if (!only || only === "loop") {
  await page.locator("canvas").first().click({ position: { x: 200, y: 200 }, button: "left" });
  await page.keyboard.press("Escape");
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-tab:has-text('demo_rc.raw')", { timeout: 60000 });
  await page.waitForTimeout(1500);
  await shot("loop-schematic-run-waveform.png");

  // Probing from the schematic: click a wire (V), a part (I), drag between nets (V(a,b)).
  const toScreen = (x, y) =>
    page.evaluate(
      ([x, y]) => {
        const sch = window.__tspice.workspace.allDocs().find((d) => d.kind === "schematic");
        const r = sch.canvas.getBoundingClientRect();
        return { x: r.left + sch.view.ox + x * sch.view.scale, y: r.top + sch.view.oy + y * sch.view.scale };
      },
      [x, y],
    );
  const click = async (x, y) => {
    const p = await toScreen(x, y);
    await page.mouse.move(p.x, p.y);
    await page.waitForTimeout(300); // net names arrive from the engine
    await page.mouse.click(p.x, p.y);
    await page.waitForTimeout(300);
  };
  await click(360, 112); // the "out" wire
  await click(184, 104); // R1's body
  const a = await toScreen(100, 112);
  const b = await toScreen(380, 112);
  await page.mouse.move(a.x, a.y);
  await page.mouse.down();
  await page.mouse.move((a.x + b.x) / 2, a.y + 40, { steps: 5 });
  await page.mouse.move(b.x, b.y, { steps: 5 });
  await page.mouse.up();
  await page.mouse.move(b.x, b.y + 30);
  await shot("probe.png");
}

if (!only || only === "palette") {
  await page.keyboard.press("ControlOrMeta+K");
  await page.keyboard.type("place");
  await shot("command-palette.png");
  await page.keyboard.press("Escape");
}

if (!only || only === "netlist") {
  await open(join(work, "rc_tran.cir"));
  await shot("netlist.png");
}

if (!only || only === "plt") {
  // rc_ac.plt (two panes, an impedance expression) is applied when the .raw opens.
  await open(join(work, "rc_ac.raw"));
  await shot("waveform-plt.png");
}

if (!only || only === "settings") {
  await page.evaluate(() => window.dispatchEvent(new KeyboardEvent("keydown", { code: "Comma", key: ",", metaKey: true, ctrlKey: !navigator.platform.includes("Mac") })));
  await page.waitForSelector(".ts-settings");
  await page.getByRole("button", { name: "Keyboard" }).click();
  await shot("settings-keyboard.png");
  await page.keyboard.press("Escape");
}

if (!only || only === "diagnostics") {
  // Live checks: canvas markers, the Problems panel and a hovered marker's tooltip.
  await page.evaluate(() => {
    const ws = window.__tspice.workspace;
    for (const d of ws.allDocs()) ws.close(d.id);
  });
  await open(join(work, "diag_demo.asc"));
  await page.locator("canvas").first().click({ position: { x: 20, y: 20 } });
  await page.keyboard.press("ControlOrMeta+Shift+M");
  await page.waitForSelector(".sch-prob");
  await page.waitForTimeout(1500); // net map + component databases
  const marker = await page.evaluate(() => {
    const sch = window.__tspice.workspace.activeDoc();
    sch.userZoomFit();
    const p = sch.problems().find((x) => x.kind === "missing-model");
    const r = sch.canvas.getBoundingClientRect();
    return p && { x: r.left + sch.view.ox + p.at.x * sch.view.scale + 7, y: r.top + sch.view.oy + p.at.y * sch.view.scale - 7 };
  });
  if (marker) await page.mouse.move(marker.x, marker.y);
  await shot("diagnostics.png");
}

if (!only || only === "symbol-editor") {
  // Symbol editor on our own demo symbol (fixtures/demo_block.asy).
  copyFileSync(join(root, "fixtures", "demo_block.asy"), join(work, "demo_block.asy"));
  await open(join(work, "demo_block.asy"));
  await page.evaluate(() => window.__tspice.workspace.activeDoc().userZoomFit());
  await page.mouse.move(980, 560);
  await shot("symbol-editor.png");
}

// ---- editing dialogs on the demo schematic
const schToScreen = (x, y) =>
  page.evaluate(
    ([x, y]) => {
      const sch = window.__tspice.workspace.activeDoc();
      const r = sch.canvas.getBoundingClientRect();
      return { x: r.left + sch.view.ox + x * sch.view.scale, y: r.top + sch.view.oy + y * sch.view.scale };
    },
    [x, y],
  );
const rightClick = async (x, y) => {
  const p = await schToScreen(x, y);
  await page.mouse.click(p.x, p.y, { button: "right" });
  await page.waitForTimeout(700);
};
const closeAllDocs = async () => {
  await page.evaluate(() => {
    const ws = window.__tspice.workspace;
    for (const d of ws.allDocs()) ws.close(d.id);
  });
  await page.waitForTimeout(200);
};

if (!only || only === "part-browser") {
  await closeAllDocs();
  await open(join(work, "demo_rc.asc"));
  await page.locator("canvas").first().click({ position: { x: 300, y: 300 } });
  await page.keyboard.press("p");
  await page.waitForSelector(".pb-dialog");
  await page.waitForTimeout(800);
  await page.keyboard.type("op amp");
  await page.waitForTimeout(300);
  await shot("part-browser.png");
  await page.keyboard.press("Escape");
}

if (!only || only === "editors") {
  await closeAllDocs();
  await open(join(work, "demo_rc.asc"));
  await rightClick(184, 112); // R1's body
  await page.locator(".ce-dialog input[aria-label='Tolerance']").fill("1");
  await page.locator(".ce-dialog input[aria-label='Power rating']").fill("250m");
  await page.locator(".ce-dialog input[aria-label='Resistance']").fill("4.6k");
  await shot("component-editor.png");
  await page.keyboard.press("Escape");
  await rightClick(64, 176); // V1's body
  await shot("source-editor.png");
  await page.keyboard.press("Escape");
  await page.keyboard.down("ControlOrMeta");
  const p = await schToScreen(184, 112);
  await page.mouse.click(p.x, p.y, { button: "right" });
  await page.keyboard.up("ControlOrMeta");
  await page.waitForTimeout(600);
  await shot("all-attributes.png");
  await page.keyboard.press("Escape");
  await page.locator("canvas").first().click({ position: { x: 20, y: 20 } });
  await page.keyboard.press("a");
  await page.waitForTimeout(600);
  await shot("analysis-dialog.png");
  await page.keyboard.press("Escape");
  await page.locator("canvas").first().click({ position: { x: 20, y: 20 } });
  await page.keyboard.press(".");
  await page.waitForSelector(".cm-editor");
  await page.keyboard.type(".tran 0 10m 0 1u st");
  await page.waitForTimeout(500);
  await shot("directive-autocomplete.png");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
}

if (!only || only === "hierarchy") {
  await closeAllDocs();
  for (const f of ["hier_top.asc", "hier_div.asc", "hier_div.asy"]) copyFileSync(join(root, "fixtures", f), join(work, f));
  await open(join(work, "hier_top.asc"));
  await page.locator("canvas").first().click({ position: { x: 20, y: 20 } });
  await page.keyboard.press("Alt+R");
  // .op results show in the bottom panel's Operating Point tab (no plot split).
  await page.waitForSelector('[data-testid="op-tab"]', { timeout: 60000 });
  await page.waitForTimeout(800);
  await page.evaluate(() => window.__tspice.workspace.activate(window.__tspice.workspace.allDocs().find((d) => d.kind === "schematic").id));
  await page.waitForTimeout(300);
  const v = await schToScreen(64, 150);
  await page.mouse.move(v.x, v.y);
  await page.waitForTimeout(400);
  await shot("op-labels.png");
  await rightClick(256, 100); // the block's body
  await shot("block-dialog.png");
  await page.getByRole("button", { name: "Open sheet" }).click();
  await page.waitForTimeout(1200);
  const r = await schToScreen(160, 112);
  await page.mouse.move(r.x, r.y);
  await page.waitForTimeout(500);
  await page.mouse.move(r.x + 4, r.y);
  await page.waitForTimeout(300);
  await shot("hierarchy.png");
}

if (!only || only === "light") {
  await page.evaluate(() => {
    const s = JSON.parse(localStorage.getItem("tspice.settings.v1"));
    s.theme = "light";
    localStorage.setItem("tspice.settings.v1", JSON.stringify(s));
  });
  await page.reload();
  await page.waitForSelector(".ts-app");
  await open(join(work, "demo_rc.asc"));
  await open(join(work, "rc_ac.raw"));
  await page.getByRole("button", { name: "Window" }).click();
  await page.getByRole("button", { name: "Tile Vertically" }).click();
  await page.mouse.move(1000, 400);
  await shot("light-theme-tiled.png");
}

await browser.close();
await server.close();
console.log("work dir:", work);
process.exit(0);
