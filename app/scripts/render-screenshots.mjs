#!/usr/bin/env node
/**
 * Screenshots of the schematic rendering work (render workstream) for review:
 * palettes, hover vs selection, hidden text, page view, the Colors and
 * Drafting settings panes, image export, and a before/after contact sheet.
 *
 *   node scripts/render-screenshots.mjs [--out docs/screenshots/render] [--port N] [--before dir]
 *
 * `--before` points at PNGs rendered by an older build with
 * render-schematic.mjs (same file stems); they are paired with fresh
 * renders on a contact sheet.
 */
import { createServer as netServer } from "node:net";
import { existsSync, mkdirSync, readFileSync, readdirSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (name) => {
  const i = args.indexOf(name);
  if (i < 0) return undefined;
  const v = args[i + 1];
  args.splice(i, 2);
  return v;
};
const out = resolve(opt("--out") ?? join(root, "docs/screenshots/render"));
const freePort = () =>
  new Promise((ok, err) => {
    const srv = netServer();
    srv.on("error", err);
    srv.listen(0, "127.0.0.1", () => {
      const p = srv.address().port;
      srv.close(() => ok(p));
    });
  });
const portArg = opt("--port") ?? process.env.RENDER_PORT;
const port = portArg ? Number(portArg) : await freePort();
const before = opt("--before");
mkdirSync(out, { recursive: true });

const repo = resolve(root, "..");
// Our own symbols only (bundled library): committed screenshots must not contain ADI artwork.
const sym = "";
// ADI example schematics (NE555) are rendered for local review only, into a gitignored folder.
const local = join(root, "test-results/render-local");
mkdirSync(local, { recursive: true });
const circuits = resolve(repo, "conformance/circuits/schematic");
const look = join(root, "tests/visual/fixtures/ts_render_look.asc");
// The gitignored extract lives in the main checkout; a worktree reaches it three levels up.
const ne555 = [resolve(repo, "re/extract/examples/examples/Educational/NE555.asc"), resolve(repo, "../../../re/extract/examples/examples/Educational/NE555.asc")].find((p) => existsSync(p));

const server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
await server.listen();
const browser = await chromium.launch();
const base = `http://localhost:${port}`;

async function harness(page, file, q = {}) {
  const p = new URLSearchParams({ path: file, sym, theme: "light", ...q });
  await page.goto(`${base}/harness/schematic.html?${p}`);
  await page.waitForSelector("canvas.sch-canvas", { timeout: 120000 });
  await page.waitForFunction(() => !!window.__sch && window.__sch.scene().symbols.every((g) => g.def !== undefined), null, { timeout: 120000 });
  await page.waitForTimeout(300);
}

const shot = async (page, name) => {
  await page.screenshot({ path: join(out, name) });
  console.log("saved", name);
};

try {
  const page = await browser.newPage({ viewport: { width: 1200, height: 800 }, deviceScaleFactor: 2 });
  page.on("pageerror", (e) => console.error("pageerror:", e.message));

  // ---- palettes and themes
  const sets = [
    ["modern-light", { theme: "light" }],
    ["modern-dark", { theme: "dark" }],
    ["classic", { theme: "light", palette: "classic" }],
  ];
  for (const [tag, q] of sets) {
    await harness(page, look, q);
    await shot(page, `look-${tag}.png`);
  }
  for (const stem of ["ts_rc_lowpass", "InvertingAmp", "ts_labels", "ts_orientations"]) {
    await harness(page, join(circuits, `${stem}.asc`));
    await shot(page, `${stem}.png`);
  }
  await harness(page, join(circuits, "InvertingAmp.asc"), { palette: "classic" });
  await shot(page, "InvertingAmp-classic.png");
  if (ne555) {
    await harness(page, ne555);
    await page.screenshot({ path: join(local, "NE555.png") });
  }

  // ---- hover vs selection: hover R1, select U1
  await harness(page, look);
  const pos = await page.evaluate(() => {
    const s = window.__sch;
    const sc = s.scene();
    const v = s.view;
    const r = document.querySelector("canvas.sch-canvas").getBoundingClientRect();
    const at = (name) => {
      const g = sc.symbols.find((x) => x.inst.attrs.some(([k, val]) => k === "InstName" && val === name));
      return { x: r.left + v.ox + ((g.body.x0 + g.body.x1) / 2) * v.scale, y: r.top + v.oy + ((g.body.y0 + g.body.y1) / 2) * v.scale };
    };
    return { u1: at("U1"), r1: at("R1") };
  });
  await page.mouse.click(pos.u1.x, pos.u1.y);
  await page.mouse.move(pos.r1.x + 4, pos.r1.y);
  await page.waitForTimeout(200);
  await shot(page, "hover-R1-selected-U1.png");

  // ---- hidden attribute text, page view
  await harness(page, look, { hidden: "1" });
  await shot(page, "show-hidden-text.png");
  await harness(page, look, { page: "1" });
  await shot(page, "page-view.png");

  // ---- export: full extent at 2x, and SVG (our fixture committed; NE555 local only)
  for (const [file, dir, stem] of [
    [look, out, "look"],
    [ne555, local, "NE555"],
  ]) {
    if (!file) continue;
    await harness(page, file);
    const res = await page.evaluate(async () => {
      const png = await window.__render.renderSchematicImage(window.__sch, { format: "png", scale: 2 });
      const svg = await window.__render.renderSchematicImage(window.__sch, { format: "svg", scale: 1 });
      const url = (b) =>
        new Promise((ok) => {
          const fr = new FileReader();
          fr.onload = () => ok(fr.result);
          fr.readAsDataURL(b);
        });
      return { png: await url(png), svg: await url(svg) };
    });
    const { writeFileSync } = await import("node:fs");
    writeFileSync(join(dir, `${stem}-export@2x.png`), Buffer.from(res.png.split(",")[1], "base64"));
    const svgPage = await browser.newPage({ viewport: { width: 1400, height: 700 } });
    await svgPage.goto(res.svg);
    await svgPage.screenshot({ path: join(dir, `${stem}-export-svg-in-browser.png`) });
    await svgPage.close();
    console.log(`saved ${stem} export images in ${dir}`);
  }

  // ---- Settings > Colors and Drafting in the app shell
  const app = await browser.newPage({ viewport: { width: 1280, height: 860 }, deviceScaleFactor: 2 });
  app.on("pageerror", (e) => console.error("pageerror:", e.message));
  await app.goto(`${base}/`);
  await app.waitForTimeout(1500);
  await app.evaluate(() => {
    localStorage.setItem("tspice.schematic.render.v1", JSON.stringify({ palette: "classic" }));
  });
  await app.reload();
  await app.waitForTimeout(1500);
  const openSettings = async () => {
    await app.keyboard.press("Meta+Comma");
    await app.waitForTimeout(400);
    if (!(await app.locator(".ts-settings").count())) {
      await app.keyboard.press("Control+Comma");
      await app.waitForTimeout(400);
    }
  };
  await openSettings();
  if (await app.locator(".ts-settings").count()) {
    await app.getByRole("button", { name: "Colors" }).click();
    await app.waitForTimeout(400);
    // Click the IC body in the sample to pick "Component fill".
    const c = app.locator(".cp-sample").first();
    const b = await c.boundingBox();
    if (b) await app.mouse.click(b.x + b.width * 0.66, b.y + b.height * 0.5);
    await app.waitForTimeout(300);
    await shot(app, "settings-colors-classic.png");
    await app.getByRole("tab", { name: "Waveform" }).click();
    await app.waitForTimeout(300);
    await shot(app, "settings-colors-waveform.png");
    await app.getByRole("button", { name: "Drafting" }).click();
    await app.waitForTimeout(300);
    await shot(app, "settings-drafting.png");
  } else {
    console.error("couldn't open Settings in the app shell");
  }
  await app.close();

  // ---- before/after contact sheet
  if (before && existsSync(before)) {
    const stems = readdirSync(before)
      .filter((f) => f.endsWith(".png"))
      .map((f) => basename(f, ".png"));
    const afterDir = join(out, "after");
    mkdirSync(afterDir, { recursive: true });
    const pairs = [];
    for (const stem of stems) {
      const file = join(circuits, `${stem}.asc`);
      if (!existsSync(file)) continue;
      await harness(page, file);
      await page.screenshot({ path: join(afterDir, `${stem}.png`) });
      pairs.push(stem);
    }
    const img = (p) => `data:image/png;base64,${readFileSync(p).toString("base64")}`;
    const rows = pairs
      .map((s) => `<tr><th>${s}</th><td><img src="${img(join(before, `${s}.png`))}"></td><td><img src="${img(join(afterDir, `${s}.png`))}"></td></tr>`)
      .join("");
    const sheet = await browser.newPage({ viewport: { width: 1400, height: 400 }, deviceScaleFactor: 1 });
    await sheet.setContent(
      `<style>body{font:14px Arial;margin:12px}td,th{padding:6px;vertical-align:top}img{width:600px;border:1px solid #999}th{text-align:left;width:120px}</style><table><tr><th></th><th>Before</th><th>After</th></tr>${rows}</table>`,
    );
    await sheet.screenshot({ path: join(out, "contact-sheet-before-after.png"), fullPage: true });
    await sheet.close();
    console.log("saved contact-sheet-before-after.png");
  }
  await page.close();
} finally {
  await browser.close();
  await server.close();
}
process.exit(0);
