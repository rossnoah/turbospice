#!/usr/bin/env node
/**
 * Mixed-signal screenshots and checks in browser dev mode (real engine via
 * the dev-server RPC): the counter/DAC example run from its schematic, logic
 * nets probed onto a logic pane, cursors reading logic values; a netlist with
 * a bus, X and Z states; the netlist editor's .digital highlighting; the
 * Components panel's Logic category. Uses only our own circuits.
 *
 *   node scripts/logic-shots.mjs          # port 1601 (E2E_PORT to change)
 *
 * Writes docs/screenshots/logic/*.png. Exits non-zero when a check fails.
 */
import { copyFileSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const outDir = join(root, "docs/screenshots/logic");
mkdirSync(outDir, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-logic-shots-"));
copyFileSync(join(root, "../examples/counter_dac_rc.asc"), join(work, "counter_dac_rc.asc"));
writeFileSync(
  join(work, "logic_bus.cir"),
  [
    "* logic bus demo: a counter bus, an unknown flop, a tri-state output",
    "V1 in 0 SIN(0.5 0.5 40k)",
    "R1 out 0 1k",
    "C1 out 0 200p",
    ".digital",
    "uc clock clk period=1u",
    "un counter q[3:0] clk modulus=12 tpd=20n",
    "uf dff fq fqb q[2] clk ic=x ; unknown until the first clock edge",
    "ua a2d en in vil=0.4 vih=0.6",
    "ut tbuf tri q[0] en",
    "ud dac out q[3:0] voh=1.5 trise=10n",
    ".enddigital",
    ".tran 24u",
    ".meas tran tq WHEN D(q)=11",
    ".end",
    "",
  ].join("\n"),
);

const PORT = Number(process.env.E2E_PORT ?? 1601);
const base = `http://localhost:${PORT}`;
let server = null;
if (!(await fetch(base).then((r) => r.ok).catch(() => false))) {
  const { createServer } = await import("vite");
  server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port: PORT, strictPort: true }, logLevel: "warn" });
  await server.listen();
}

const results = [];
const check = (name, ok, detail = "") => {
  results.push({ name, ok });
  console.log(`${ok ? "PASS" : "FAIL"} ${name}${detail ? ` — ${detail}` : ""}`);
};

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 });
page.on("pageerror", (e) => console.log("pageerror:", e.message));
await page.addInitScript(() => {
  localStorage.setItem(
    "tspice.settings.v1",
    JSON.stringify({ theme: "light", simulator: { command: "", args: [] }, symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: [], keymapPreset: "turbospice", keymapChosen: true }),
  );
  localStorage.setItem("tspice.wave.v1", JSON.stringify({ plotTheme: "app", readoutDock: "right", autoPlot: "none", readoutPos: null }));
});
await page.goto(base);
await page.waitForSelector(".ts-app");

const open = async (p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForFunction((path) => window.__tspice.workspace.allDocs().some((d) => d.path === path), p, { timeout: 30000 });
  await page.waitForTimeout(700);
};
const run = async (tab) => {
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(`.ts-tab:has-text('${tab}')`, { timeout: 90000 });
  await page.waitForTimeout(1200);
};
const shot = async (name, clip) => {
  // no hover tooltips in the pictures
  await page.mouse.move(1430, 890);
  await page.waitForTimeout(300);
  await page.screenshot({ path: join(outDir, name), clip });
  console.log("  saved", name);
};

// ---------------------------------------------------------------- schematic example
const asc = join(work, "counter_dac_rc.asc");
await open(asc);
await page.locator("canvas.sch-canvas").first().click({ position: { x: 20, y: 20 } });
await page.keyboard.press("Escape");
await run("counter_dac_rc.raw");
const state1 = await page.evaluate(() => {
  const ws = window.__tspice.workspace;
  const sch = ws.allDocs().find((d) => d.kind === "schematic");
  const wave = ws.allDocs().find((d) => d.kind === "waveform");
  // probe like a click on the nets: V(net) of a logic net plots D(net)
  sch.probeSink.add(["V(out)"]);
  sch.probeSink.add(["V(clk)", "V(q0)", "V(q1)", "V(q2)", "V(q3)"]);
  sch.probeSink.add(["V(dac)"]);
  return {
    digital: wave.ds.runs[0].digital?.map((d) => d.name) ?? [],
    panes: wave.state.panes.map((p) => p.traces.map((t) => t.name)),
    logic: wave.state.panes.map((p) => !!wave.paneModel(p).logic),
  };
});
check("the example's results carry change lists", state1.digital.some((n) => /^D\(clk\)$/i.test(n)), state1.digital.join(", "));
check("probing logic nets plots logic traces in their own pane", JSON.stringify(state1.panes) === JSON.stringify([["V(out)", "V(dac)"], ["D(clk)", "D(q0)", "D(q1)", "D(q2)", "D(q3)"]]), JSON.stringify(state1.panes));
check("…which is a logic pane", JSON.stringify(state1.logic) === JSON.stringify([false, true]));
await page.evaluate(() => {
  const wave = window.__tspice.workspace.allDocs().find((d) => d.kind === "waveform");
  const lp = wave.state.panes[1];
  wave.attachCursor(lp.traces[0].id, "both");
  const c = wave.state.cursors;
  wave.commit({ ...wave.state, cursors: [{ ...c[0], x: 3.2e-6 }, { ...c[1], x: 16.4e-6 }] });
});
await page.waitForTimeout(500);
const readout = await page.locator('[data-testid="cursor-readout"]').innerText();
check("cursors read logic values", /Logic/.test(readout) && /\b1\b/.test(readout), readout.replace(/\s+/g, " "));
await shot("example-run.png");
const wv = await page.locator(".wv-body").first().boundingBox();
if (wv) await shot("example-waveforms.png", wv);
const sch = await page.locator("canvas.sch-canvas").first().boundingBox();
if (sch) await shot("example-schematic.png", sch);

// ---------------------------------------------------------------- netlist with a bus, X and Z
await page.evaluate(() => {
  const ws = window.__tspice.workspace;
  for (const d of ws.allDocs()) ws.close(d.id);
});
const cir = join(work, "logic_bus.cir");
await open(cir);
await shot("netlist-editor.png");
await page.locator(".cm-content").first().click();
await run("logic_bus.raw");
const state2 = await page.evaluate(() => {
  const wave = window.__tspice.workspace.allDocs().find((d) => d.kind === "waveform");
  wave.addTraces(["V(out)"]);
  wave.addTraces(["D(clk)", "D(q)", "D(fq)", "D(en)", "D(tri)"]);
  const lp = wave.state.panes.find((p) => p.traces.some((t) => t.name === "D(q)"));
  const q = lp.traces.find((t) => t.name === "D(q)");
  wave.attachCursor(q.id, "both");
  const c = wave.state.cursors;
  wave.commit({ ...wave.state, cursors: [{ ...c[0], x: 0.6e-6 }, { ...c[1], x: 11.5e-6 }] });
  return { panes: wave.state.panes.map((p) => p.traces.map((t) => t.name)), r0: wave.cursorReading(0), r1: wave.cursorReading(1) };
});
check("bus cursor reads hex", state2.r1?.values?.[0]?.text === "Bh", JSON.stringify(state2.r1?.values));
await page.waitForTimeout(400);
await shot("bus-x-z.png");
const wv2 = await page.locator(".wv-body").first().boundingBox();
if (wv2) await shot("bus-x-z-waveforms.png", wv2);
// expanded bus bits and decimal values
await page.evaluate(() => {
  const wave = window.__tspice.workspace.allDocs().find((d) => d.kind === "waveform");
  const q = wave.state.panes.flatMap((p) => p.traces).find((t) => t.name === "D(q)");
  wave.setRadix(q.id, "dec");
  wave.expandBus(q.id);
});
await page.waitForTimeout(400);
const wv3 = await page.locator(".wv-body").first().boundingBox();
if (wv3) await shot("bus-expanded-decimal.png", wv3);
// zoomed out over a dense clock: busy bands
await page.evaluate(() => {
  const wave = window.__tspice.workspace.allDocs().find((d) => d.kind === "waveform");
  wave.setXAxis({ range: { min: 0, max: 24e-6 } });
});

// ---------------------------------------------------------------- Components panel
await page.evaluate(() => {
  const ws = window.__tspice.workspace;
  for (const d of ws.allDocs()) ws.close(d.id);
});
await open(asc);
const tiles = await page.locator(".ts-app").innerText();
check("Components panel has the Logic category", /Logic/.test(tiles));
await page.fill('input[placeholder^="Search parts"]', "flop");
await page.waitForTimeout(600);
await shot("components-logic.png");

const failed = results.filter((r) => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} checks passed`);
await browser.close();
if (server) await server.close();
process.exit(failed.length ? 1 : 0);
