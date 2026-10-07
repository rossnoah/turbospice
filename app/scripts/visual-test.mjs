#!/usr/bin/env node
/**
 * Schematic render regression test (Playwright + the schematic harness).
 *
 *   node scripts/visual-test.mjs [--update] [--port N] [--out dir] [files.asc...]
 *
 * For every conformance/circuits/schematic/*.asc and tests/visual/fixtures/*.asc
 * (or the given files):
 *  1. Golden images: renders at default open (auto-fit) at 1x and 2x device
 *     pixel ratio and compares with
 *     app/tests/visual/schematic/<platform>/<stem>@<n>x.png (per-pixel,
 *     tolerant of anti-aliasing). Text rasterisation depends on the OS font
 *     stack, so goldens are kept per platform (`process.platform`); on a
 *     platform with no goldens the pixel comparison is skipped (the other
 *     checks still run). `--update` writes this platform's goldens.
 *  2. Text size: on ts_rc_lowpass and InvertingAmp, the measured cap height of
 *     attribute text at default open is 10-16 CSS px.
 *  3. Bold metrics: the hit box of the longest attribute text matches its
 *     painted glyph extents.
 *  4. Export: renderSchematicImage gives a full-extent 2x PNG and an SVG
 *     (NE555 when the local LTspice examples exist, else our own fixture).
 *  5. Zoom to Fit is idempotent: repeating it keeps the view, and the fitted
 *     drawing stays clear of the floating zoom control.
 *
 * The dev server takes a free port unless --port (or RENDER_PORT) is given.
 *
 * Symbols resolve next to each schematic, then in our bundled library (never
 * ADI's: their artwork must not end up in committed images). The NE555 export
 * check uses the local, gitignored LTspice example when present and writes
 * only to --out. Goldens are machine-specific (fonts): regenerate with
 * --update after an intended change and review the diff images in --out.
 */
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createServer as netServer } from "node:net";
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
const flag = (name) => {
  const i = args.indexOf(name);
  if (i >= 0) args.splice(i, 1);
  return i >= 0;
};
const update = flag("--update");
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
const outDir = resolve(opt("--out") ?? join(root, "test-results/visual"));
const goldenDir = join(root, "tests/visual/schematic", process.platform);
const circuitsDir = resolve(root, "../conformance/circuits/schematic");
const repoRoot = resolve(root, "..");
// The extracted LTspice tree is gitignored and lives only in the main checkout
// (a worktree under .claude/worktrees/<name> reaches it three levels up).
const reCandidates = (rel) => [resolve(repoRoot, rel), resolve(repoRoot, "../../..", rel)];
const libCandidates = reCandidates("re/extract/lib/lib/sym");
// Goldens use only our own symbols (the schematic folder and the bundled library);
// `--lib` adds the local LTspice library for ad-hoc comparisons (never commit those images).
const sym = flag("--lib") ? (libCandidates.find((p) => existsSync(p)) ?? "") : "";
const fixturesDir = join(root, "tests/visual/fixtures");
const ascIn = (d) => readdirSync(d).filter((f) => f.endsWith(".asc")).sort().map((f) => join(d, f));
const files = args.length ? args.map((f) => resolve(f)) : [...ascIn(circuitsDir), ...ascIn(fixturesDir)];
const ne555 = reCandidates("re/extract/examples/examples/Educational/NE555.asc").find((p) => existsSync(p));
const exportSrc = ne555 ?? join(fixturesDir, "ts_render_look.asc");
const haveGoldens = existsSync(goldenDir);
mkdirSync(outDir, { recursive: true });
if (update) mkdirSync(goldenDir, { recursive: true });
if (!haveGoldens && !update) console.log(`skip pixel comparison: no goldens for ${process.platform} (create them with --update)`);

const W = 1200;
const H = 800;
const failures = [];
const fail = (msg) => {
  failures.push(msg);
  console.error("FAIL", msg);
};

const server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
await server.listen();
const browser = await chromium.launch();

async function open(page, file, extra = {}) {
  const q = new URLSearchParams({ path: file, sym, theme: "light", ...extra });
  await page.goto(`http://localhost:${port}/harness/schematic.html?${q}`);
  await page.waitForSelector("canvas.sch-canvas", { timeout: 120000 });
  // Every symbol resolved (or failed), then two frames for the auto-fit repaint.
  await page.waitForFunction(() => {
    const s = window.__sch;
    return !!s && s.scene().symbols.every((g) => g.def !== undefined);
  }, null, { timeout: 120000 });
  await page.waitForTimeout(250);
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
}

/** Compare two PNGs in the page; returns the fraction of differing pixels and writes a diff image. */
async function compare(page, aPng, bPng, diffPath) {
  const res = await page.evaluate(
    async ({ a, b }) => {
      const load = (src) =>
        new Promise((ok, err) => {
          const i = new Image();
          i.onload = () => ok(i);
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

/**
 * Ink extents (CSS px) of the painted text inside a world box: scans the
 * canvas for pixels close to the text colour. Run with the grid off.
 */
async function inkOf(page, pick, zoom = false) {
  // Paint each attribute role in a colour nothing else uses, so ink is unambiguous.
  await page.evaluate(
    async ({ pickSrc, zoom }) => {
      window.__render.updateRenderSettings({ overrides: { "modern-light": { "sch-inst": "#ff00ff", "sch-value": "#00c000", "sch-attr": "#ff8000" } } });
      if (zoom) {
        const t = new Function("scene", `return (${pickSrc})(scene)`)(window.__sch.scene());
        if (t) window.__sch.zoomToRect({ x0: t.box.x0 - 40, y0: t.box.y0 - 40, x1: t.box.x1 + 40, y1: t.box.y1 + 40 }, false, 0.2);
      }
      await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    },
    { pickSrc: pick.toString(), zoom },
  );
  return page.evaluate((pickSrc) => {
    const s = window.__sch;
    const scene = s.scene();
    const t = new Function("scene", `return (${pickSrc})(scene)`)(scene);
    if (!t) return null;
    const v = s.view;
    const canvas = document.querySelector("canvas.sch-canvas");
    const dpr = canvas.width / canvas.getBoundingClientRect().width;
    const pad = 3;
    const sx0 = Math.floor((v.ox + t.box.x0 * v.scale - pad) * dpr);
    const sy0 = Math.floor((v.oy + t.box.y0 * v.scale - pad) * dpr);
    const sx1 = Math.ceil((v.ox + t.box.x1 * v.scale + pad) * dpr);
    const sy1 = Math.ceil((v.oy + t.box.y1 * v.scale + pad) * dpr);
    const x = canvas.getContext("2d");
    const img = x.getImageData(sx0, sy0, sx1 - sx0, sy1 - sy0);
    // Ink = pixels near the text's own colour (ignores wires and bodies nearby).
    const role = t.role === "inst" ? "--sch-inst" : t.role === "value" ? "--sch-value" : "--sch-attr";
    const fg = getComputedStyle(document.documentElement).getPropertyValue(role).trim();
    const p = document.createElement("canvas").getContext("2d");
    p.fillStyle = fg;
    p.fillRect(0, 0, 1, 1);
    const [br, bgc, bb] = p.getImageData(0, 0, 1, 1).data;
    let minX = Infinity;
    let minY = Infinity;
    let maxX = -Infinity;
    let maxY = -Infinity;
    for (let yy = 0; yy < img.height; yy++) {
      for (let xx = 0; xx < img.width; xx++) {
        const i = (yy * img.width + xx) * 4;
        const d = Math.abs(img.data[i] - br) + Math.abs(img.data[i + 1] - bgc) + Math.abs(img.data[i + 2] - bb);
        if (d < 160) {
          minX = Math.min(minX, xx);
          maxX = Math.max(maxX, xx);
          minY = Math.min(minY, yy);
          maxY = Math.max(maxY, yy);
        }
      }
    }
    if (minX === Infinity) return null;
    const toCss = (px, o) => (px + o) / dpr;
    return {
      text: t.text,
      ink: { x0: toCss(minX, sx0), y0: toCss(minY, sy0), x1: toCss(maxX + 1, sx0), y1: toCss(maxY + 1, sy0) },
      box: { x0: v.ox + t.box.x0 * v.scale, y0: v.oy + t.box.y0 * v.scale, x1: v.ox + t.box.x1 * v.scale, y1: v.oy + t.box.y1 * v.scale },
      scale: v.scale,
    };
  }, pick.toString());
}

try {
  // ---- 1. golden images
  for (const dpr of [1, 2]) {
    const page = await browser.newPage({ viewport: { width: W, height: H }, deviceScaleFactor: dpr });
    page.on("pageerror", (e) => fail(`pageerror: ${e.message}`));
    for (const f of files) {
      const stem = basename(f).replace(/\.asc$/i, "");
      await open(page, f);
      const shot = await page.locator(".sch-view").screenshot({ animations: "disabled" });
      const name = `${stem}@${dpr}x.png`;
      writeFileSync(join(outDir, name), shot);
      const golden = join(goldenDir, name);
      if (!update && !haveGoldens) continue;
      if (update || !existsSync(golden)) {
        writeFileSync(golden, shot);
        console.log(update ? "updated" : "created", name);
        continue;
      }
      const r = await compare(page, readFileSync(golden), shot, join(outDir, `${stem}@${dpr}x.diff.png`));
      if (r.frac > 0.004) fail(`${name}: ${(r.frac * 100).toFixed(2)}% pixels differ${r.size ? ` (${r.size})` : ""}`);
      else console.log("ok", name, `${(r.frac * 100).toFixed(3)}%`);
    }
    await page.close();
  }

  // ---- 2. text size at default open, 3. bold hit boxes
  const page = await browser.newPage({ viewport: { width: W, height: H }, deviceScaleFactor: 2 });
  for (const stem of ["ts_rc_lowpass", "InvertingAmp"]) {
    const f = join(circuitsDir, `${stem}.asc`);
    if (!existsSync(f)) continue;
    await open(page, f, { grid: "0" });
    // A horizontal instance name: capitals and digits only (no descenders).
    const m = await inkOf(page, (scene) => scene.symbols.flatMap((g) => g.texts).find((t) => t.role === "inst" && !t.place.vertical && /^[A-Z]+\d+$/.test(t.text)));
    if (!m) {
      fail(`${stem}: no instance name found to measure`);
      continue;
    }
    const cap = m.ink.y1 - m.ink.y0;
    const line = `${stem}: "${m.text}" cap height ${cap.toFixed(1)} px at ${m.scale.toFixed(2)} px/unit`;
    if (cap < 10 || cap > 16) fail(line);
    else console.log("ok", line);
  }
  {
    const f = join(circuitsDir, "ts_values.asc");
    await open(page, existsSync(f) ? f : join(circuitsDir, "ts_rc_lowpass.asc"), { grid: "0" });
    const m = await inkOf(page, (scene) => {
      let best = null;
      for (const g of scene.symbols) for (const t of g.texts) if ((t.role === "value" || t.role === "attr") && !t.place.vertical && (!best || t.text.length > best.text.length)) best = t;
      return best;
    }, true);
    if (!m) fail("bold metrics: no value text found");
    else {
      const w = m.box.x1 - m.box.x0;
      const iw = m.ink.x1 - m.ink.x0;
      const ok = m.ink.x0 >= m.box.x0 - 2 && m.ink.x1 <= m.box.x1 + 2 && iw >= 0.85 * w;
      const line = `bold metrics "${m.text}": hit box ${w.toFixed(1)} px, glyphs ${iw.toFixed(1)} px (${m.ink.x0.toFixed(1)}..${m.ink.x1.toFixed(1)} in ${m.box.x0.toFixed(1)}..${m.box.x1.toFixed(1)})`;
      if (ok) console.log("ok", line);
      else fail(line);
    }
  }

  // ---- 4. image export (full extent at 2x, and SVG)
  {
    const tag = basename(exportSrc).replace(/\.asc$/i, "");
    await open(page, exportSrc);
    const res = await page.evaluate(async () => {
      const s = window.__sch;
      const r = window.__render;
      const png = await r.renderSchematicImage(s, { format: "png", scale: 2 });
      const svg = await r.renderSchematicImage(s, { format: "svg", scale: 1 });
      const b = s.scene().bounds;
      const bmp = await createImageBitmap(png);
      const toUrl = (blob) =>
        new Promise((ok) => {
          const fr = new FileReader();
          fr.onload = () => ok(fr.result);
          fr.readAsDataURL(blob);
        });
      return { w: bmp.width, h: bmp.height, ext: { w: b.x1 - b.x0, h: b.y1 - b.y0 }, png: await toUrl(png), svg: await svg.text() };
    });
    writeFileSync(join(outDir, `${tag}-export@2x.png`), Buffer.from(res.png.split(",")[1], "base64"));
    writeFileSync(join(outDir, `${tag}-export.svg`), res.svg);
    const want = { w: Math.ceil(res.ext.w * 2 + 48), h: Math.ceil(res.ext.h * 2 + 48) };
    if (res.w !== want.w || res.h !== want.h) fail(`export PNG ${res.w}x${res.h}, expected ${want.w}x${want.h}`);
    else console.log("ok", `export PNG ${res.w}x${res.h} (full extent at 2x)`);
    const svgPage = await browser.newPage({ viewport: { width: 1400, height: 900 } });
    await svgPage.goto(`file://${join(outDir, `${tag}-export.svg`)}`);
    const n = await svgPage.evaluate(() => (document.documentElement.tagName === "svg" ? document.querySelectorAll("path,text").length : -1));
    if (n < (ne555 ? 100 : 20)) fail(`export SVG (${tag}) did not open as an SVG drawing (${n} elements)`);
    else console.log("ok", `export SVG (${tag}) opens in the browser with ${n} elements`);
    await svgPage.screenshot({ path: join(outDir, `${tag}-export-svg.png`) });
    await svgPage.close();
  }

  // ---- 5. Zoom to Fit: idempotent, and clear of the zoom control
  for (const stem of ["ts_rc_lowpass", "ts_labels"]) {
    const f = join(circuitsDir, `${stem}.asc`);
    if (!existsSync(f)) continue;
    await open(page, f);
    const r = await page.evaluate(() => {
      const s = window.__sch;
      const views = [];
      for (let i = 0; i < 4; i++) {
        s.userZoomFit();
        views.push({ ...s.view });
      }
      const b = s.scene().bounds;
      const v = views[3];
      return { views, bottom: v.oy + b.y1 * v.scale, h: s.viewport.h };
    });
    const same = r.views.every((v) => Math.abs(v.scale - r.views[0].scale) < 1e-6 && Math.abs(v.ox - r.views[0].ox) < 0.5 && Math.abs(v.oy - r.views[0].oy) < 0.5);
    const scales = r.views.map((v) => v.scale.toFixed(3)).join(" ");
    if (!same) fail(`${stem}: repeated Zoom to Fit changes the view (${scales})`);
    else console.log("ok", `${stem}: repeated Zoom to Fit keeps scale ${scales}`);
    if (r.bottom > r.h - 42) fail(`${stem}: fitted drawing reaches ${r.bottom.toFixed(0)} px of ${r.h} (under the zoom control)`);
    else console.log("ok", `${stem}: fitted drawing ends at ${r.bottom.toFixed(0)} px of ${r.h}, clear of the zoom control`);
  }
  await page.close();
} finally {
  await browser.close();
  await server.close();
}
if (failures.length) {
  console.error(`\n${failures.length} failure(s); images in ${outDir}`);
  process.exit(1);
}
console.log(`\nall visual checks passed; images in ${outDir}`);
process.exit(0);
