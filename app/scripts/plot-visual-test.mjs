#!/usr/bin/env node
/**
 * Plot theme golden tests and waveform layout checks (Playwright + the
 * waveform harness, our own fixtures only).
 *
 *   node scripts/plot-visual-test.mjs [--update] [--port N] [--out dir]
 *
 * For every plot theme (TurboSpice dark and light, Classic,
 * Publication) and scene (stepped transient with two traces and a cursor,
 * two-pane AC Bode from rc_ac.plt, plain transient):
 *  1. Golden images of the live view (1x; 2x for the stepped scene) and of
 *     the PNG export (renderPlotImage at 96 DPI; 192 for the Bode scene), compared per pixel with
 *     app/tests/visual/plot/<platform>/<name>.png (tolerant of
 *     anti-aliasing). Text rasterisation depends on the OS fonts, so goldens
 *     are per platform; `--update` writes this platform's goldens.
 *  2. Layout: the cursor readout and integrate card never overlap the plot
 *     area (docked rail), and a floating readout picks a corner without data.
 *  3. Results open with nothing plotted (R1-03); a stepped pane shows the
 *     step colour key with distinct hues (R1-04).
 *  4. SVG and PDF exports are well-formed; PNG exports carry their DPI.
 *
 * Dev server port: --port, PORT, or 1472.
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (name) => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : undefined;
};
const update = args.includes("--update");
const port = Number(opt("--port") ?? process.env.PORT ?? 1472);
const outDir = resolve(opt("--out") ?? join(root, "test-results/plot-visual"));
const goldenDir = join(root, "tests/visual/plot", process.platform);
mkdirSync(outDir, { recursive: true });
if (update) mkdirSync(goldenDir, { recursive: true });
const fx = (f) => join(root, "fixtures", f);

const server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
await server.listen();
const browser = await chromium.launch();

let failures = 0;
const fail = (m) => {
  failures++;
  console.log("FAIL", m);
};
const ok = (m) => console.log("ok  ", m);

const THEMES = [
  { id: "app-dark", plotTheme: "app", theme: "dark" },
  { id: "app-light", plotTheme: "app", theme: "light" },
  { id: "classic", plotTheme: "classic", theme: "light" },
  { id: "publication", plotTheme: "publication", theme: "light" },
];

const SCENES = [
  { id: "tran-stepped", path: fx("rc_step.raw"), plot: "V(out),I(R1)", cursor: true },
  { id: "ac-bode", path: fx("rc_ac.raw"), plot: "" },
  { id: "tran", path: fx("rc_tran.raw"), plot: "V(in),V(out)" },
];

async function openScene(page, scene, th, prefs = {}) {
  const q = new URLSearchParams({ path: scene.path, theme: th.theme });
  if (scene.plot) q.set("plot", scene.plot);
  await page.addInitScript(
    ([p]) => {
      localStorage.setItem("tspice.wave.v1", JSON.stringify(p));
    },
    [{ plotTheme: th.plotTheme, readoutDock: "right", autoPlot: "none", readoutPos: null, integratePos: null, ...prefs }],
  );
  await page.goto(`http://localhost:${port}/harness/waveform.html?${q}`);
  await page.waitForFunction(() => !!window.__wave, null, { timeout: 120000 });
  await page.waitForFunction(() => window.__wave.hasTraces(), null, { timeout: 30000 });
  if (scene.cursor) await page.evaluate(() => window.__wave.placeCursor());
  await page.waitForTimeout(200);
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
}

/** Compare two PNGs in the page; returns the fraction of differing pixels and writes a diff image. */
async function compare(page, aPng, bPng, diffPath) {
  const res = await page.evaluate(
    async ({ a, b }) => {
      const load = (src) =>
        new Promise((okf, err) => {
          const i = new Image();
          i.onload = () => okf(i);
          i.onerror = err;
          i.src = src;
        });
      const [ia, ib] = await Promise.all([load(a), load(b)]);
      if (ia.width !== ib.width || ia.height !== ib.height) return { frac: 1, size: `${ia.width}x${ia.height} vs ${ib.width}x${ib.height}` };
      const c = document.createElement("canvas");
      c.width = ia.width;
      c.height = ia.height;
      const x = c.getContext("2d", { willReadFrequently: true });
      x.drawImage(ia, 0, 0);
      const da = x.getImageData(0, 0, c.width, c.height);
      x.clearRect(0, 0, c.width, c.height);
      x.drawImage(ib, 0, 0);
      const db = x.getImageData(0, 0, c.width, c.height);
      const out = x.createImageData(c.width, c.height);
      let bad = 0;
      for (let i = 0; i < da.data.length; i += 4) {
        const d = Math.max(Math.abs(da.data[i] - db.data[i]), Math.abs(da.data[i + 1] - db.data[i + 1]), Math.abs(da.data[i + 2] - db.data[i + 2]));
        const hit = d > 48;
        if (hit) bad++;
        out.data[i] = hit ? 255 : da.data[i] * 0.3 + 178;
        out.data[i + 1] = hit ? 0 : da.data[i + 1] * 0.3 + 178;
        out.data[i + 2] = hit ? 0 : da.data[i + 2] * 0.3 + 178;
        out.data[i + 3] = 255;
      }
      x.putImageData(out, 0, 0);
      return { frac: bad / (da.data.length / 4), diff: c.toDataURL("image/png") };
    },
    { a: `data:image/png;base64,${aPng.toString("base64")}`, b: `data:image/png;base64,${bPng.toString("base64")}` },
  );
  if (res.diff) writeFileSync(diffPath, Buffer.from(res.diff.split(",")[1], "base64"));
  return res;
}

async function golden(page, name, png) {
  writeFileSync(join(outDir, `${name}.png`), png);
  const g = join(goldenDir, `${name}.png`);
  if (update) {
    writeFileSync(g, png);
    ok(`${name}: golden written`);
    return;
  }
  if (!existsSync(g)) {
    console.log("skip", `${name}: no golden for ${process.platform}`);
    return;
  }
  const r = await compare(page, readFileSync(g), png, join(outDir, `${name}.diff.png`));
  if (r.frac > 0.004) fail(`${name}: ${(r.frac * 100).toFixed(2)}% pixels differ${r.size ? ` (${r.size})` : ""}`);
  else ok(`${name}: matches golden (${(r.frac * 100).toFixed(3)}% differ)`);
}

/** Export through renderPlotImage in the page; returns bytes. */
async function exportImage(page, o) {
  const b64 = await page.evaluate(async (opts) => {
    const m = await import("/src/waveform/exportImage.ts");
    const blob = await m.renderPlotImage(window.__wave, opts);
    const buf = new Uint8Array(await blob.arrayBuffer());
    let s = "";
    for (let i = 0; i < buf.length; i += 0x8000) s += String.fromCharCode(...buf.subarray(i, i + 0x8000));
    return btoa(s);
  }, o);
  return Buffer.from(b64, "base64");
}

const rectOf = (page, sel) => page.evaluate((s) => {
  const el = document.querySelector(s);
  if (!el) return null;
  const r = el.getBoundingClientRect();
  return { x: r.left, y: r.top, w: r.width, h: r.height };
}, sel);

/** The plot area (inside the axes) of the first pane, in page px. */
const plotArea = (page) =>
  page.evaluate(async () => {
    const r = await import("/src/waveform/render.ts");
    const p = await import("/src/waveform/prefs.ts");
    const c = document.querySelector("canvas.wv-canvas").getBoundingClientRect();
    const doc = window.__wave;
    const m = doc.paneModel(doc.state.panes[0]);
    const g = r.paneGeom(c.width, c.height, 1, m.axes[1] !== null, doc.state.panes.length === 1, p.plotColors().style, doc.state.panes.map((q) => doc.paneModel(q)));
    return { x: c.left + g.l, y: c.top + g.t, w: g.r - g.l, h: g.b - g.t };
  });
const overlap = (a, b) => a && b && a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;

try {
  // ---- goldens per theme and scene
  for (const th of THEMES) {
    for (const scene of SCENES) {
      // 2x views and 192 DPI exports for one scene each keep the golden set small.
      for (const dpr of scene.id === "tran-stepped" ? [1, 2] : [1]) {
        const page = await browser.newPage({ viewport: { width: 960, height: 540 }, deviceScaleFactor: dpr });
        page.on("pageerror", (e) => fail(`${th.id}/${scene.id}: page error ${e.message}`));
        await openScene(page, scene, th);
        const shot = await page.locator(".wv-root").screenshot();
        await golden(page, `${scene.id}-${th.id}-view@${dpr}x`, shot);
        if (dpr === 1) {
          for (const dpi of scene.id === "ac-bode" ? [96, 192] : [96]) {
            const png = await exportImage(page, { format: "png", palette: th.plotTheme === "app" ? "screen" : th.plotTheme, width: 900, height: scene.id === "ac-bode" ? 620 : 420, dpi });
            await golden(page, `${scene.id}-${th.id}-export@${dpi}dpi`, png);
          }
        }
        await page.close();
      }
    }
  }

  // ---- behaviour checks
  const page = await browser.newPage({ viewport: { width: 1100, height: 600 }, deviceScaleFactor: 1 });
  page.on("pageerror", (e) => fail(`page error ${e.message}`));

  // R1-03: results open empty.
  await page.goto(`http://localhost:${port}/harness/waveform.html?path=${encodeURIComponent(fx("rc_tran.raw"))}`);
  await page.waitForFunction(() => !!window.__wave, null, { timeout: 120000 });
  if (await page.evaluate(() => window.__wave.hasTraces())) fail("results without a .plt opened with traces (R1-03)");
  else ok("results without a .plt open empty (R1-03)");
  if ((await page.locator(".wv-empty").count()) > 0) ok("empty plot offers Add Traces");
  else fail("empty plot hint missing");

  // R1-04 + R1-05 on a stepped scene, docked readout (default).
  await page.close();
  const p2 = await browser.newPage({ viewport: { width: 1100, height: 600 }, deviceScaleFactor: 1 });
  p2.on("pageerror", (e) => fail(`page error ${e.message}`));
  await openScene(p2, SCENES[0], THEMES[0]);
  const keyItems = await p2.locator('[data-testid="step-key"] .wv-stepkey-item').evaluateAll((els) => els.map((e) => getComputedStyle(e).getPropertyValue("--c").trim()));
  if (keyItems.length === 3 && new Set(keyItems).size === 3) ok(`step key: 3 distinct hues ${keyItems.join(" ")}`);
  else fail(`step key hues: ${JSON.stringify(keyItems)}`);
  await p2.evaluate(() => {
    const d = window.__wave;
    d.integrate(d.state.panes[0].traces[0].id);
  });
  await p2.waitForSelector('[data-testid="integrate-card"]');
  const area = await plotArea(p2);
  const ro = await rectOf(p2, '[data-testid="cursor-readout"]');
  const ic = await rectOf(p2, '[data-testid="integrate-card"]');
  if (!ro || !ic) fail("readout or integrate card missing");
  else if (overlap(area, ro) || overlap(area, ic)) fail(`docked readout/integrate overlap the plot ${JSON.stringify({ area, ro, ic })}`);
  else ok("docked readout and integrate card sit under the plot, off the data (R1-05)");
  await p2.screenshot({ path: join(outDir, "docked-rail.png") });
  // Step key click hides a step.
  await p2.locator('[data-testid="step-key"] .wv-stepkey-item[data-run="1"]').click();
  const runs = await p2.evaluate(() => window.__wave.runs());
  if (JSON.stringify(runs) === "[0,2]") ok("clicking a step chip hides that step");
  else fail(`step chip toggle: runs ${JSON.stringify(runs)}`);
  // A step keeps its hue when it is the only one left (Alt+click its chip),
  // and trace names stay neutral (the hues belong to the steps).
  const keyHue = await p2.locator('[data-testid="step-key"] .wv-stepkey-item[data-run="2"]').evaluate((e) => getComputedStyle(e).getPropertyValue("--c").trim());
  await p2.locator('[data-testid="step-key"] .wv-stepkey-item[data-run="2"]').click({ modifiers: ["Alt"] });
  const solo = await p2.evaluate(async () => {
    const r = await import("/src/waveform/render.ts");
    const p = await import("/src/waveform/prefs.ts");
    const doc = window.__wave;
    const m = doc.paneModel(doc.state.panes[0]);
    const C = p.plotColors();
    return { runs: m.runs, colors: m.lines.map((l) => r.stepColor(C, l, 2, m.stepCount)), fg: C.fg };
  });
  if (JSON.stringify(solo.runs) === "[2]" && solo.colors.every((c) => c === keyHue)) ok(`a lone step keeps its key hue ${keyHue}`);
  else fail(`lone step colours ${JSON.stringify(solo)} vs key ${keyHue}`);
  const legend = await p2.locator(".wv-legend-item").evaluateAll((els) => els.map((e) => getComputedStyle(e).color));
  const fgRgb = await p2.evaluate((fg) => {
    const d = document.createElement("span");
    d.style.color = fg;
    document.body.appendChild(d);
    const c = getComputedStyle(d).color;
    d.remove();
    return c;
  }, solo.fg);
  if (legend.length && legend.every((c) => c === fgRgb)) ok("trace names are neutral in a stepped plot");
  else fail(`stepped legend colours ${JSON.stringify(legend)} (want ${fgRgb})`);
  await p2.close();

  // G-12: the classic style has no step key; steps take LTspice's trace
  // order (green, blue, red) and names keep their trace colour.
  const pl = await browser.newPage({ viewport: { width: 1100, height: 600 }, deviceScaleFactor: 1 });
  pl.on("pageerror", (e) => fail(`page error ${e.message}`));
  await openScene(pl, { ...SCENES[0], plot: "V(out)" }, THEMES[2]);
  const classicKey = await pl.locator('[data-testid="step-key"]').count();
  const classic = await pl.evaluate(async () => {
    const r = await import("/src/waveform/render.ts");
    const p = await import("/src/waveform/prefs.ts");
    const doc = window.__wave;
    const m = doc.paneModel(doc.state.panes[0]);
    const C = p.plotColors();
    return { steps: m.runs.map((run) => r.stepColor(C, m.lines[0], run, m.stepCount)), name: getComputedStyle(document.querySelector(".wv-legend-item")).color };
  });
  if (classicKey === 0 && JSON.stringify(classic.steps) === '["#00ff00","#0000ff","#ff0000"]' && classic.name === "rgb(0, 255, 0)") ok("Classic style: no step key, steps green/blue/red, V(out) named in green");
  else fail(`Classic stepped look: key ${classicKey}, ${JSON.stringify(classic)}`);
  await pl.close();

  // Floating readout picks a corner with no data and remembers a drag.
  const p3 = await browser.newPage({ viewport: { width: 1100, height: 600 }, deviceScaleFactor: 1 });
  p3.on("pageerror", (e) => fail(`page error ${e.message}`));
  await openScene(p3, { ...SCENES[1], cursor: true }, THEMES[0], { readoutDock: "float" });
  await p3.waitForTimeout(300);
  // The card sits inside one pane's plot area (off axes, tick labels,
  // legends and pane dividers) and covers almost no data there.
  const place = await p3.evaluate(async () => {
    const f = await import("/src/waveform/floating.ts");
    const r = await import("/src/waveform/render.ts");
    const p = await import("/src/waveform/prefs.ts");
    const el = document.querySelector('[data-testid="cursor-readout"]').getBoundingClientRect();
    const doc = window.__wave;
    for (const pe of document.querySelectorAll(".wv-pane")) {
      const c = pe.querySelector("canvas.wv-canvas").getBoundingClientRect();
      const m = doc.paneModel(doc.state.panes.find((q) => q.id === pe.dataset.paneId));
      const g = r.paneGeom(c.width, c.height, 1, m.axes[1] !== null, true, p.plotColors().style, doc.state.panes.map((q) => doc.paneModel(q)));
      const inside = el.left >= c.left + g.l - 0.5 && el.top >= c.top + g.t - 0.5 && el.right <= c.left + g.r + 0.5 && el.bottom <= c.top + g.b + 0.5;
      if (inside) return { inside, cov: f.traceCoverage(m, doc.cache, g, { x: el.left - c.left, y: el.top - c.top, w: el.width, h: el.height }) };
    }
    return { inside: false, cov: 1 };
  });
  if (place.inside) ok("floating readout sits inside one pane's plot area (off axes, labels and dividers)");
  else fail("floating readout overlaps axes, tick labels or a pane divider");
  const cov = place.cov;
  if (cov <= 0.03) ok(`floating readout placed off the data (coverage ${(cov * 100).toFixed(1)}%)`);
  else fail(`floating readout covers ${(cov * 100).toFixed(1)}% of the trace samples`);
  await p3.screenshot({ path: join(outDir, "floating-readout-placed.png") });
  const head = p3.locator('[data-testid="cursor-readout"] .wv-readout-head');
  const hb = await head.boundingBox();
  await p3.mouse.move(hb.x + 40, hb.y + 8);
  await p3.mouse.down();
  await p3.mouse.move(hb.x - 160, hb.y + 120, { steps: 6 });
  await p3.mouse.up();
  const saved = await p3.evaluate(() => JSON.parse(localStorage.getItem("tspice.wave.v1")).readoutPos);
  if (saved && typeof saved.right === "number") ok(`dragged readout position remembered ${JSON.stringify(saved)}`);
  else fail("dragged readout position not saved");
  await p3.screenshot({ path: join(outDir, "floating-readout.png") });

  // Vector exports.
  const svg = (await exportImage(p3, { format: "svg", palette: "publication", width: 800, height: 400 })).toString("utf8");
  if (svg.startsWith("<?xml") && svg.includes("<svg") && svg.trimEnd().endsWith("</svg>")) ok(`SVG export (${svg.length} bytes)`);
  else fail("SVG export malformed");
  writeFileSync(join(outDir, "export-publication.svg"), svg);
  const pdf = await exportImage(p3, { format: "pdf", palette: "publication", width: 800, height: 400 });
  const ptxt = pdf.toString("latin1");
  if (ptxt.startsWith("%PDF-1.4") && ptxt.trimEnd().endsWith("%%EOF")) ok(`PDF export (${pdf.length} bytes)`);
  else fail("PDF export malformed");
  writeFileSync(join(outDir, "export-publication.pdf"), pdf);
  const png = await exportImage(p3, { format: "png", palette: "classic", width: 800, height: 400, dpi: 300 });
  const phys = png.indexOf("pHYs");
  const ppm = phys > 0 ? png.readUInt32BE(phys + 4) : 0;
  const w = png.readUInt32BE(16);
  if (w === 2500 && Math.abs(ppm - 300 / 0.0254) < 1) ok("PNG at 300 DPI: 2500 px wide, pHYs set");
  else fail(`PNG 300 DPI: width ${w}, ppm ${ppm}`);
  writeFileSync(join(outDir, "export-classic-300dpi.png"), png);
  await p3.close();
} finally {
  await browser.close();
  await server.close();
}

if (failures) {
  console.log(`\n${failures} failure(s). Images and diffs in ${outDir}`);
  process.exit(1);
}
console.log(`\nAll plot checks passed. Images in ${outDir}`);
