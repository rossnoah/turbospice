#!/usr/bin/env node
/**
 * End-to-end checks for the waveform analysis toolkit, driven in headless
 * Chromium against the full app in browser dev mode (the real dev-server
 * bridge and engine). Also saves the toolkit screenshots to docs/screenshots/.
 *
 *   pnpm e2e:waveform            # checks + screenshots
 *   pnpm e2e:waveform --no-shots # checks only
 *
 * Checks (workstream "waveform" acceptance, item 2):
 *   1. right-click a legend label, Edit Expression V(out) -> V(out)*2: max doubles
 *   2. Ctrl/Cmd+click a label shows the integrate card
 *   3. clicking the x axis opens its dialog; Logarithmic applies
 *   4. FFT opens a new tab
 *   5. dragging a trace label moves it to another pane
 *
 * Uses only our own fixture circuits. Port 1470.
 */
import { copyFileSync, mkdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const out = join(root, "docs/screenshots");
const shots = !process.argv.includes("--no-shots");
mkdirSync(out, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-e2e-wave-"));
for (const f of ["rc_tran.raw", "rc_tran.log", "rc_step.raw", "rc_step.log", "rc_ac.raw", "rc_ac.log"]) copyFileSync(join(root, "fixtures", f), join(work, f));

const port = Number(process.env.PORT ?? 1470);
const server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
await server.listen();

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1440, height: 880 }, deviceScaleFactor: 2 });
const errors = [];
page.on("pageerror", (e) => errors.push(e.message));
await page.addInitScript(() => {
  if (!localStorage.getItem("tspice.settings.v1")) {
    localStorage.setItem("tspice.settings.v1", JSON.stringify({ theme: "dark", symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: [] }));
  }
});

let failures = 0;
const check = (name, ok, detail = "") => {
  console.log(`${ok ? "PASS" : "FAIL"}  ${name}${detail ? `  (${detail})` : ""}`);
  if (!ok) failures++;
};
const shot = async (name) => {
  if (!shots) return;
  await page.waitForTimeout(350);
  await page.screenshot({ path: join(out, name) });
  console.log("      saved", name);
};
const open = async (p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForFunction((path) => window.__tspice.workspace.activeDoc()?.path === path, p, { timeout: 30000 });
  await page.waitForTimeout(500);
};
/** Evaluate `fn(doc, arg)` against the active waveform document. */
const onDoc = (fn, arg) =>
  page.evaluate(([src, a]) => {
    const doc = window.__tspice.workspace.activeDoc();
    return new Function("doc", "a", `return (${src})(doc, a)`)(doc, a);
  }, [fn.toString(), arg]);
const maxOf = (name) =>
  onDoc((doc, n) => {
    for (const p of doc.state.panes) {
      const m = doc.paneModel(p);
      const l = m.lines.find((x) => x.trace.name === n);
      if (l) return doc.cache.getXY(0, l.xs, l.varIdx, l.quantity).ymax;
    }
    return null;
  }, name);
const label = (name) => page.locator(`.wv-legend-item[data-trace="${name}"] .wv-legend-name`).first();
const dismiss = async () => {
  await page.keyboard.press("Escape");
  await page.waitForTimeout(150);
};

try {
  await page.goto(`http://localhost:${port}/`);
  await page.waitForSelector(".ts-app");

  // ------------------------------------------------ 1. edit expression
  await open(join(work, "rc_tran.raw"));
  await onDoc((doc) => {
    if (!doc.state.panes.some((p) => p.traces.some((t) => t.name === "V(out)"))) doc.addTraces(["V(out)"]);
    doc.addTraces(["V(in)"]);
  });
  await page.waitForSelector('.wv-legend-item[data-trace="V(out)"]');
  const before = await maxOf("V(out)");
  await label("V(out)").click({ button: "right" });
  await page.waitForSelector(".wv-menu");
  await shot("waveform-trace-menu.png");
  await page.getByRole("menuitem", { name: /Edit Expression/ }).click();
  const exprInput = page.locator("#wv-expr-input");
  await exprInput.waitFor();
  await exprInput.fill("V(out)*2");
  await page.waitForTimeout(400);
  await shot("waveform-expression-editor.png");
  await page.locator(".wv-expr-dialog .ts-btn.primary").click();
  await page.waitForSelector('.wv-legend-item[data-trace="V(out)*2"]');
  const after = await maxOf("V(out)*2");
  check("edit V(out) -> V(out)*2 doubles the max", before > 0 && Math.abs(after - 2 * before) < 1e-9 * Math.abs(before), `${before} -> ${after}`);

  // ------------------------------------------------ 5. drag a label to another pane
  await onDoc((doc) => doc.addPane("below"));
  await page.waitForFunction(() => document.querySelectorAll(".wv-pane").length === 2);
  const src = await label("V(in)").boundingBox();
  const dst = await page.locator(".wv-pane").nth(1).locator(".wv-canvas").boundingBox();
  await page.mouse.move(src.x + src.width / 2, src.y + src.height / 2);
  await page.mouse.down();
  await page.mouse.move(src.x + 40, src.y + 30, { steps: 4 });
  await page.mouse.move(dst.x + dst.width / 2, dst.y + dst.height / 2, { steps: 8 });
  await page.mouse.up();
  await page.waitForTimeout(250);
  const panes = await onDoc((doc) => doc.state.panes.map((p) => p.traces.map((t) => t.name)));
  check("drag V(in) label to the second pane", !panes[0].includes("V(in)") && panes[1]?.includes("V(in)"), JSON.stringify(panes));

  // ------------------------------------------------ 3. axis click -> dialog -> Logarithmic
  const cv = await page.locator(".wv-pane").nth(1).locator(".wv-canvas").boundingBox();
  await page.mouse.click(cv.x + cv.width / 2, cv.y + cv.height - 10);
  const xDlg = page.getByRole("dialog", { name: /Horizontal Axis/ });
  await xDlg.waitFor({ timeout: 5000 });
  await xDlg.getByLabel("Logarithmic").check();
  await shot("waveform-axis-dialog.png");
  await xDlg.locator(".ts-btn.primary").click();
  await page.waitForTimeout(250);
  check("x axis click opens the dialog and Logarithmic applies", await onDoc((doc) => doc.xLog()));
  await onDoc((doc) => doc.toggleLogX());

  // ------------------------------------------------ 4. FFT opens a new tab
  const tabsBefore = await page.evaluate(() => window.__tspice.workspace.allDocs().length);
  await label("V(out)*2").click({ button: "right" });
  await page.getByRole("menuitem", { name: /FFT of This Trace/ }).click();
  const fftDlg = page.getByRole("dialog", { name: /FFT/ });
  await fftDlg.waitFor();
  await shot("waveform-fft-dialog.png");
  await fftDlg.locator(".ts-btn.primary").click();
  await page.waitForFunction((n) => window.__tspice.workspace.allDocs().length > n, tabsBefore, { timeout: 30000 });
  const fftTitle = await page.evaluate(() => window.__tspice.workspace.activeDoc()?.title());
  check("FFT opens a new tab", /FFT/.test(fftTitle ?? ""), fftTitle);
  await page.waitForTimeout(600);
  await page.locator(".rb-tab.contextual").first().click();
  await shot("waveform-fft.png");

  // ------------------------------------------------ 2. Ctrl+click integrate (stepped run)
  await open(join(work, "rc_step.raw"));
  await onDoc((doc) => {
    if (!doc.state.panes.some((p) => p.traces.some((t) => t.name === "V(out)"))) doc.addTraces(["V(out)"]);
    if (!doc.state.annotateSteps) doc.toggleAnnotateSteps();
  });
  await page.waitForSelector('.wv-legend-item[data-trace="V(out)"]');
  await label("V(out)").click({ modifiers: ["ControlOrMeta"] });
  const card = page.locator(".wv-integrate");
  await card.waitFor({ timeout: 5000 });
  const rows = await card.locator("tbody tr").count();
  check("Ctrl/Cmd+click shows the integrate card (one row per run)", rows > 1, `${rows} rows`);
  await shot("waveform-integrate-stepped.png");
  await onDoc((doc) => doc.closeIntegration());

  // ------------------------------------------------ screenshots: Nyquist, annotations
  await open(join(work, "rc_ac.raw"));
  await onDoc((doc) => {
    const p = doc.state.panes[0];
    if (!p.traces.length) doc.addTraces(["V(out)"]);
    doc.setComplexMode(doc.state.panes[0].id, "nyquist");
  });
  await shot("waveform-nyquist.png");
  await onDoc((doc) => {
    const id = doc.state.panes[0].id;
    doc.setComplexMode(id, "bode", "db");
  });
  await onDoc((doc) => {
    const p = doc.state.panes[0];
    const m = doc.paneModel(p);
    const y = m.axes[0]?.range ?? { min: -40, max: 0 };
    const x = m.x;
    const lx = (f) => Math.exp(Math.log(x.min) + f * (Math.log(x.max) - Math.log(x.min)));
    const ly = (f) => y.min + f * (y.max - y.min);
    doc.addAnnotation(p.id, { kind: "text", x1: lx(0.08), y1: ly(0.2), x2: lx(0.08), y2: ly(0.2), text: "RC low-pass, fc ≈ 1.6 kHz" });
    doc.addAnnotation(p.id, { kind: "arrow", x1: lx(0.3), y1: ly(0.3), x2: lx(0.5), y2: ly(0.7) });
    doc.addAnnotation(p.id, { kind: "box", x1: lx(0.6), y1: ly(0.15), x2: lx(0.85), y2: ly(0.45) });
  });
  await shot("waveform-annotated.png");
} catch (e) {
  console.error(e);
  failures++;
  await page.screenshot({ path: join(work, "failure.png") }).catch(() => {});
  console.error("failure screenshot:", join(work, "failure.png"));
} finally {
  for (const e of errors) console.error("pageerror:", e);
  await browser.close();
  await server.close();
}
if (errors.length) failures++;
console.log(failures ? `${failures} failure(s)` : "all waveform e2e checks passed");
process.exit(failures ? 1 : 0);
