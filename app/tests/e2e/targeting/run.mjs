#!/usr/bin/env node
/**
 * End-to-end tests for command targeting and one-shot tools, driven with
 * Playwright against the browser dev build (port 1561 by default):
 * a schematic and a waveform tiled side by side.
 *
 *   node tests/e2e/targeting/run.mjs              # all tests
 *   node tests/e2e/targeting/run.mjs wire         # tests whose name contains "wire"
 *   SHOTS=1 node tests/e2e/targeting/run.mjs      # also save screenshots to docs/screenshots/targeting/
 *
 * Uses only our own fixture circuits and built-in symbols.
 */
import { copyFileSync, mkdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const shotsDir = join(root, "docs/screenshots/targeting");
const SHOTS = !!process.env.SHOTS;
if (SHOTS) mkdirSync(shotsDir, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-target-e2e-"));
for (const f of ["demo_rc.asc", "rc_tran.raw", "rc_tran.op.raw", "rc_ac.raw", "rc_ac.op.raw"]) copyFileSync(join(root, "fixtures", f), join(work, f));

const PORT = Number(process.env.E2E_PORT ?? 1561);
let base = process.env.E2E_BASE ?? `http://localhost:${PORT}`;
let server = null;
const up = await fetch(base).then((r) => r.ok).catch(() => false);
if (!up) {
  const { createServer } = await import("vite");
  server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port: PORT, strictPort: true }, logLevel: "warn" });
  await server.listen();
  base = `http://localhost:${PORT}`;
}

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: SHOTS ? 2 : 1 });
const errors = [];
page.on("pageerror", (e) => errors.push(e.message));
await page.addInitScript(() => {
  if (!localStorage.getItem("tspice.settings.v1")) {
    localStorage.setItem(
      "tspice.settings.v1",
      JSON.stringify({ theme: "light", symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: [], keymapPreset: "turbospice", keymapChosen: true }),
    );
  }
});
await page.goto(base);
await page.waitForSelector(".ts-app");

// ---------------------------------------------------------------- helpers

const sleep = (ms) => page.waitForTimeout(ms);
const shot = async (name, clip) => {
  if (!SHOTS) return;
  await sleep(250);
  await page.screenshot({ path: join(shotsDir, name), ...(clip ? { clip } : {}) });
  console.log("  saved", `docs/screenshots/targeting/${name}`);
};
const open = async (p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForFunction((path) => window.__tspice.workspace.allDocs().some((d) => d.path === path), p, { timeout: 30000 });
  await sleep(400);
};
const ws = (src, arg) => page.evaluate(([s, a]) => new Function("ws", "a", `return (${s})(ws, a)`)(window.__tspice.workspace, a), [src.toString(), arg]);
const sch = (src, arg) => ws(`(ws, a) => (${src})(ws.allDocs().find((d) => d.kind === "schematic"), a)`, arg);
const wave = (src, arg) => ws(`(ws, a) => (${src})(ws.allDocs().find((d) => d.kind === "waveform"), a)`, arg);
const activeKind = () => ws((w) => w.activeDoc()?.kind ?? null);
/** Page coordinates of schematic point (x, y). */
const schPoint = (x, y) =>
  sch(
    (d, [x, y]) => {
      const r = d.canvas.getBoundingClientRect();
      return { x: r.left + d.view.ox + x * d.view.scale, y: r.top + d.view.oy + y * d.view.scale };
    },
    [x, y],
  );
/** A free spot on the schematic canvas, as page coordinates of a snapped schematic point. */
const freeSpot = async (fx, fy) => {
  const p = await sch(
    (d, [fx, fy]) => {
      const r = d.canvas.getBoundingClientRect();
      const sx = r.width * fx;
      const sy = r.height * fy;
      const wx = Math.round((sx - d.view.ox) / d.view.scale / 16) * 16;
      const wy = Math.round((sy - d.view.oy) / d.view.scale / 16) * 16;
      return { wx, wy };
    },
    [fx, fy],
  );
  return { ...(await schPoint(p.wx, p.wy)), wx: p.wx, wy: p.wy };
};
const plotCenter = () =>
  wave((d) => {
    const c = document.querySelector(`[data-doc-view="${d.id}"] .wv-canvas`);
    const r = c.getBoundingClientRect();
    return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
  });
const mode = () => sch((d) => d.editor.modeKind);
const counts = () => sch((d) => ({ wires: d.schematic.wires.length, symbols: d.schematic.symbols.length }));

async function setup() {
  await ws((w) => {
    for (const d of w.allDocs()) w.close(d.id);
  });
  await open(join(work, "demo_rc.asc"));
  await open(join(work, "rc_tran.raw"));
  await wave((d) => d.addTraces(["V(out)", "V(in)"]));
  await ws((w) => w.tile("row"));
  await sleep(500);
  // Zoom the schematic out a little so there's free space around the drawing.
  await sch((d) => d.zoomFit(false));
  await sleep(200);
}

// ---------------------------------------------------------------- tests

const tests = [];
const test = (name, fn) => tests.push({ name, fn });
const expect = (cond, msg) => {
  if (!cond) throw new Error(msg);
};

test("wire key goes to the schematic under the mouse after clicking the plot", async () => {
  await setup();
  const pc = await plotCenter();
  await page.mouse.click(pc.x, pc.y);
  await sleep(150);
  expect((await activeKind()) === "waveform", "clicking the plot focuses the waveform");
  const a = await freeSpot(0.15, 0.12);
  const b = await freeSpot(0.4, 0.12);
  const before = await counts();
  await page.mouse.move(a.x, a.y);
  await sleep(100);
  await page.keyboard.press("w");
  await sleep(150);
  expect((await mode()) === "wire", `W over the schematic starts a wire (mode ${await mode()})`);
  expect((await activeKind()) === "schematic", "the schematic under the mouse becomes the focused pane");
  await page.mouse.click(a.x, a.y);
  await page.mouse.move(b.x, b.y, { steps: 4 });
  await page.mouse.click(b.x, b.y);
  await sleep(100);
  await shot("wire-over-schematic.png");
  await page.mouse.dblclick(b.x, b.y);
  await sleep(150);
  const after = await counts();
  expect(after.wires === before.wires + 1, `one wire drawn (${before.wires} → ${after.wires})`);
  expect((await mode()) === "none", "finishing the wire returns to select");
});

test("ribbon Add Trace acts on the waveform while the schematic is focused", async () => {
  await setup();
  const s = await freeSpot(0.5, 0.9);
  await page.mouse.click(s.x, s.y);
  await sleep(150);
  expect((await activeKind()) === "schematic", "schematic focused");
  // The Waveform tab and the Home tab's Plot group stay while the plot is visible.
  await page.click('.rb-tab[data-tab="home"]');
  expect(await page.isVisible('.rb-tab[data-tab="waveform"]'), "Waveform tab shown while a plot is visible");
  const btn = page.locator('.rb-group[data-companion="waveform"] [data-command="wave.addTrace"]');
  expect(await btn.isEnabled(), "Add Trace enabled");
  await shot("ribbon-schematic-focused.png");
  await btn.click();
  await page.waitForSelector(".ts-modal, [role=dialog]", { timeout: 5000 });
  const title = await page.textContent("[role=dialog]");
  expect(/Add Traces/.test(title ?? ""), `Add Traces dialog opened (${title?.slice(0, 40)})`);
  await page.keyboard.press("Escape");
  await sleep(200);
  // Waveform tab buttons act on the plot too.
  await page.click('.rb-tab[data-tab="waveform"]');
  await sleep(100);
  const fit = page.locator('.rb-body [data-command="wave.autorangeY"]').first();
  expect(await fit.isEnabled(), "Waveform tab works with the schematic focused");
  await page.click('.rb-tab[data-tab="home"]');
});

test("placing a resistor once returns to select; Shift+click repeats", async () => {
  await setup();
  const a = await freeSpot(0.2, 0.75);
  const b = await freeSpot(0.45, 0.75);
  const c = await freeSpot(0.7, 0.75);
  const before = await counts();
  await page.mouse.move(a.x, a.y);
  await page.keyboard.press("r");
  await sleep(200);
  expect((await mode()) === "place", "R starts placing a resistor");
  await page.mouse.move(a.x + 3, a.y + 3);
  await page.mouse.click(a.x, a.y);
  await sleep(150);
  expect((await counts()).symbols === before.symbols + 1, "one resistor placed");
  expect((await mode()) === "none", `back to select after one placement (mode ${await mode()})`);
  // Shift-place keeps the tool.
  await page.keyboard.press("r");
  await sleep(200);
  await page.mouse.move(b.x, b.y, { steps: 3 });
  await page.keyboard.down("Shift");
  await page.mouse.click(b.x, b.y);
  await page.keyboard.up("Shift");
  await sleep(150);
  expect((await mode()) === "place", "Shift+click keeps placing");
  await page.mouse.move(c.x, c.y, { steps: 3 });
  await page.mouse.click(c.x, c.y);
  await sleep(150);
  expect((await counts()).symbols === before.symbols + 3, "three resistors in all");
  expect((await mode()) === "none", "a plain click ends the tool");
});

test("switching panes ends the tool; Esc still works", async () => {
  await setup();
  const a = await freeSpot(0.3, 0.3);
  await page.mouse.move(a.x, a.y);
  await page.keyboard.press("w");
  await sleep(100);
  expect((await mode()) === "wire", "wire mode");
  await page.keyboard.press("Escape");
  await sleep(100);
  expect((await mode()) === "none", "Esc leaves the tool");
  await page.keyboard.press("w");
  await sleep(100);
  const pc = await plotCenter();
  await page.mouse.click(pc.x, pc.y);
  await sleep(150);
  expect((await mode()) === "none", "clicking the plot ends the schematic's tool");
});

test("cursor readout sits right of the plot", async () => {
  await setup();
  await wave((d) => {
    d.placeCursor();
    d.placeCursor();
  });
  await sleep(300);
  const rail = await page.locator('[data-testid="readout-rail"]').boundingBox();
  const plot = await page.locator(".wv-panes").boundingBox();
  expect(rail && plot && rail.x >= plot.x + plot.width - 2, "readout column is right of the plot");
  expect(rail && plot && Math.abs(rail.height - plot.height) < 4, "readout column spans the plot height");
  await shot("readout-tran-2.png");
});

test("Min/Max Cursors: drag a range, cursors land on its min and max", async () => {
  await setup();
  await wave((d) => d.clearCursors());
  const box = await page.locator(".wv-canvas").first().boundingBox();
  const y = box.y + box.height / 2;
  const x0 = box.x + box.width * 0.2;
  const x1 = box.x + box.width * 0.45;
  await page.mouse.move(x0, y);
  await page.keyboard.press("Shift+M");
  await sleep(150);
  expect((await wave((d) => d.mode)) === "minmax", `Shift+M over the plot starts Min/Max (${await wave((d) => d.mode)})`);
  await page.mouse.down();
  await page.mouse.move((x0 + x1) / 2, y, { steps: 5 });
  await page.mouse.move(x1, y, { steps: 5 });
  await sleep(100);
  await shot("minmax-drag.png");
  await page.mouse.up();
  await sleep(250);
  const r = await wave((d) => ({ mode: d.mode, a: d.cursorReading(0), b: d.cursorReading(1) }));
  expect(r.a && r.b, "both cursors placed");
  expect(r.b.values[0].value >= r.a.values[0].value, "cursor 2 at the max, cursor 1 at the min");
  expect(r.mode === "normal", "the tool finishes after one use");
  expect(await page.isVisible('[data-testid="readout-grid"]'), "readout shows both");
  await shot("minmax-result.png");
});

test("cursor readout: AC, one cursor, plot styles, themes, narrow window", async () => {
  await ws((w) => {
    for (const d of w.allDocs()) w.close(d.id);
  });
  await open(join(work, "rc_ac.raw"));
  await wave((d) => {
    d.addTraces(["V(out)"]);
    d.placeCursor();
  });
  await sleep(300);
  const rail = await page.locator('[data-testid="readout-rail"]').boundingBox();
  expect(rail && rail.width > 150, "readout column for AC");
  const cols = await page.locator('[data-testid="readout-grid"] .wv-rt-q, [data-testid="readout-grid"] .classic-label').allTextContents();
  expect(cols.join(",").includes("Mag") && cols.join(",").includes("Phase"), `AC columns (${cols.join(",")})`);
  await shot("readout-ac-1.png");
  await wave((d) => d.placeCursor());
  await sleep(200);
  await shot("readout-ac-2.png");
  for (const style of ["classic", "publication"]) {
    await page.evaluate((s) => window.__tspice.workspace.activeDoc() && document.querySelector(`[data-command="wave.plotTheme.${s}"]`)?.click(), style);
    await sleep(300);
    await shot(`readout-ac-${style}.png`);
  }
  await page.evaluate(() => document.querySelector('[data-command="wave.plotTheme.app"]')?.click());
  await page.evaluate(() => {
    document.documentElement.dataset.theme = "dark";
  });
  await page.click('[data-command="view.toggleTheme"], .rb-qat-btn[aria-label="Toggle theme"]').catch(() => undefined);
  await sleep(300);
  await shot("readout-ac-dark.png");
  await page.click('.rb-qat-btn[aria-label="Toggle theme"]').catch(() => undefined);
  await page.setViewportSize({ width: 900, height: 700 });
  await sleep(400);
  const plot = await page.locator(".wv-panes").boundingBox();
  const railN = await page.locator('[data-testid="readout-rail"]').boundingBox();
  expect(plot && railN && plot.width > railN.width, `plot keeps most of a narrow window (${plot?.width} vs ${railN?.width})`);
  await shot("readout-narrow.png");
  // Fold and unfold (remembered).
  await page.click('[aria-label="Fold the readout"]');
  await sleep(200);
  expect((await page.locator(".wv-rail.collapsed").count()) === 1, "readout folds to a strip");
  await shot("readout-folded.png");
  await page.click(".wv-rail-expand");
  await page.setViewportSize({ width: 1440, height: 900 });
  await sleep(200);
});

// ---------------------------------------------------------------- run

const only = process.argv[2];
let failed = 0;
for (const t of tests) {
  if (only && !t.name.includes(only)) continue;
  try {
    await t.fn();
    console.log(`ok   ${t.name}`);
  } catch (e) {
    failed++;
    console.log(`FAIL ${t.name}: ${e instanceof Error ? e.message : e}`);
  }
}
if (errors.length) {
  console.log("page errors:\n  " + errors.join("\n  "));
  failed++;
}
await browser.close();
if (server) await server.close();
process.exit(failed ? 1 : 0);
