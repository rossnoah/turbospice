#!/usr/bin/env node
/**
 * End-to-end tests for schematic editing (edit workstream), driven with
 * Playwright against the browser dev build (real dev-server bridge, real
 * Rust engine for file I/O).
 *
 *   node tests/e2e/schematic-edit/run.mjs            # all tests
 *   node tests/e2e/schematic-edit/run.mjs wire-menu  # tests whose name contains "wire-menu"
 *   E2E_BASE=http://localhost:1431 node …            # use a running `pnpm dev --port 1431`
 *   SHOTS=1 node …                                   # also save screenshots to docs/screenshots/edit/
 *
 * Uses only our own fixture circuits and built-in symbols.
 */
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const shotsDir = join(root, "docs/screenshots/edit");
const SHOTS = !!process.env.SHOTS;
if (SHOTS) mkdirSync(shotsDir, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-edit-e2e-"));
for (const f of ["demo_rc.asc", "rc_filter.asc"]) copyFileSync(join(root, "fixtures", f), join(work, f));

const PORT = Number(process.env.E2E_PORT ?? 1431);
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
    localStorage.setItem("tspice.settings.v1", JSON.stringify({ theme: "light", symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: [] }));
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
  console.log("  saved", `docs/screenshots/edit/${name}`);
};
const open = async (p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForFunction((path) => window.__tspice.workspace.activeDoc()?.path === path, p, { timeout: 30000 });
  await sleep(500);
};
const closeAll = async () => {
  await page.evaluate(() => {
    const ws = window.__tspice.workspace;
    for (const d of ws.allDocs()) ws.close(d.id);
  });
  await sleep(150);
};
const doc = (fn, arg) => page.evaluate(([src, a]) => new Function("d", "a", `return (${src})(d, a)`)(window.__tspice.workspace.activeDoc(), a), [fn.toString(), arg]);
const toScreen = (x, y) =>
  page.evaluate(
    ([x, y]) => {
      const d = window.__tspice.workspace.activeDoc();
      const r = d.canvas.getBoundingClientRect();
      return { x: r.left + d.view.ox + x * d.view.scale, y: r.top + d.view.oy + y * d.view.scale };
    },
    [x, y],
  );
const clickAt = async (x, y, opts = {}) => {
  const { modifiers = [], ...rest } = opts;
  const p = await toScreen(x, y);
  await page.mouse.move(p.x, p.y);
  await sleep(60);
  for (const m of modifiers) await page.keyboard.down(m);
  await page.mouse.click(p.x, p.y, rest);
  for (const m of modifiers) await page.keyboard.up(m);
  await sleep(120);
};
/** A visible grid point with nothing within `clear` units (world coordinates). */
const emptySpot = (clear = 64, from = "right") =>
  page.evaluate(
    async ([clear, from]) => {
      const { hitTest } = await import("/src/schematic/hit.ts");
      const d = window.__tspice.workspace.activeDoc();
      const { w, h } = d.viewportSize();
      const xs = [];
      for (let sx = 120; sx < w - 120; sx += 24) xs.push(sx);
      if (from === "right") xs.reverse();
      for (const sx of xs) {
        for (let sy = 120; sy < h - 120; sy += 24) {
          const p = d.toWorld(sx, sy);
          const q = { x: Math.round(p.x / 16) * 16, y: Math.round(p.y / 16) * 16 };
          if (!hitTest(d.scene(), q, clear)) return q;
        }
      }
      return null;
    },
    [clear, from],
  );
const menuLabels = () => page.$$eval(".ts-cm[data-depth='0'] .ts-cm-item .ts-cm-label", (els) => els.map((e) => e.textContent));
const menuRect = () => page.$eval(".ts-cm[data-depth='0']", (e) => e.getBoundingClientRect().toJSON());
/** Centre of a part's attribute text (role "inst" or "value") in world coordinates. */
const attrCenter = (inst, role) =>
  doc(
    (d, a) => {
      const s = d.schematic.symbols.find((x) => x.attrs.some(([k, v]) => k === "InstName" && v === a.inst));
      const t = d.scene().symbolById.get(s.id).texts.find((x) => x.role === a.role);
      return { x: (t.box.x0 + t.box.x1) / 2, y: (t.box.y0 + t.box.y1) / 2 };
    },
    { inst, role },
  );
const bodyCenter = (inst) =>
  doc((d, name) => {
    const s = d.schematic.symbols.find((x) => x.attrs.some(([k, v]) => k === "InstName" && v === name));
    const b = d.scene().symbolById.get(s.id).body;
    return { x: (b.x0 + b.x1) / 2, y: (b.y0 + b.y1) / 2 };
  }, inst);
const symbolOf = (inst) => doc((d, name) => d.schematic.symbols.find((x) => x.attrs.some(([k, v]) => k === "InstName" && v === name)) ?? null, inst);
const focusCanvas = async () => {
  await page.evaluate(() => window.__tspice.workspace.activeDoc().focus());
};
const press = async (k) => {
  await page.keyboard.press(k);
  await sleep(150);
};
const setPrefs = (patch) =>
  page.evaluate((p) => {
    const k = "tspice.schematic.view.v1";
    localStorage.setItem(k, JSON.stringify({ ...JSON.parse(localStorage.getItem(k) ?? "{}"), ...p }));
  }, patch);

// ---------------------------------------------------------------- tests

const tests = [];
const test = (name, fn) => tests.push({ name, fn });
class Fail extends Error {}
const expect = (cond, msg) => {
  if (!cond) throw new Fail(msg);
};
/** Every item of every open menu level shows an icon (REQUIREMENTS 1). */
const allIcons = async (where) => {
  const bare = await page.$$eval(".ts-cm .ts-cm-item", (els) => els.filter((e) => e.querySelector(".ts-cm-noicon")).map((e) => e.textContent));
  expect(bare.length === 0, `${where}: items without an icon: ${bare}`);
};
const eq = (a, b, msg) => expect(JSON.stringify(a) === JSON.stringify(b), `${msg}: expected ${JSON.stringify(b)}, got ${JSON.stringify(a)}`);

test("empty-menu: right-click on empty space shows the schematic menu", async () => {
  await closeAll();
  await open(join(work, "demo_rc.asc"));
  const spot = await emptySpot(48, "left");
  await clickAt(spot.x, spot.y, { button: "right" });
  await page.waitForSelector(".ts-cm");
  const labels = await menuLabels();
  for (const l of ["Configure Analysis…", "Run", "Stop", "Place", "Edit", "Draw", "View", "Hierarchy", "Find…", "Drafting Options…"]) expect(labels.includes(l), `missing "${l}" in ${labels}`);
  // Hover Place ▸ to show the submenu, then screenshot.
  await page.locator(".ts-cm[data-depth='0'] .ts-cm-item", { hasText: "Place" }).hover();
  await page.waitForSelector(".ts-cm[data-depth='1']");
  const sub = await page.$$eval(".ts-cm[data-depth='1'] .ts-cm-label", (els) => els.map((e) => e.textContent));
  for (const l of ["Wire", "Component…", "Ground", "Net Label…", "SPICE Directive…", "Comment Text…"]) expect(sub.includes(l), `Place ▸ missing ${l}`);
  await allIcons("empty-space menu and Place ▸");
  // Keyboard navigation: Down moves, Escape closes.
  await press("ArrowDown");
  expect((await page.$$(".ts-cm-item.active")).length > 0, "keyboard focus in the menu");
  await shot("menu-empty-space.png");
  await press("Escape");
  await press("Escape");
  expect(!(await page.$(".ts-cm")), "menu closed by Escape");
});

test("wire-menu: right-click on a wire, Delete Net undoes in one step", async () => {
  await closeAll();
  await open(join(work, "demo_rc.asc"));
  const before = await doc((d) => ({ w: d.schematic.wires.length, f: d.schematic.flags.length }));
  await clickAt(370, 112, { button: "right" });
  await page.waitForSelector(".ts-cm");
  const labels = await menuLabels();
  for (const l of ["Highlight Net", "Label Net…", "Set as Probe Reference", "Place .op Data Label", "Delete Net"]) expect(labels.includes(l), `missing "${l}" in ${labels}`);
  const bold = await page.$$eval(".ts-cm-item.bold .ts-cm-label", (els) => els.map((e) => e.textContent));
  eq(bold, ["Highlight Net"], "default item");
  await allIcons("wire menu");
  await shot("menu-wire.png");
  await page.locator(".ts-cm-item", { hasText: "Delete Net" }).click();
  await sleep(200);
  const after = await doc((d) => ({ w: d.schematic.wires.length, f: d.schematic.flags.length }));
  expect(after.w < before.w && after.f < before.f, `Delete Net removed wires and the label (${JSON.stringify(before)} → ${JSON.stringify(after)})`);
  await focusCanvas();
  await press("ControlOrMeta+Z");
  eq(await doc((d) => ({ w: d.schematic.wires.length, f: d.schematic.flags.length })), before, "one undo restores the net");
});

test("part-menu: right-click edits like LTspice; Shift+right-click (or the setting) shows the part menu", async () => {
  await closeAll();
  await open(join(work, "demo_rc.asc"));
  const c = await bodyCenter("C1");
  await clickAt(c.x, c.y, { button: "right" });
  await page.waitForSelector(".ts-modal-backdrop", { timeout: 5000 });
  expect(!(await page.$(".ts-cm")), "LTspice mode opens the editor, not a menu");
  await press("Escape");
  await page.waitForSelector(".ts-modal-backdrop", { state: "detached" });
  const p = await toScreen(c.x, c.y);
  await page.keyboard.down("Shift");
  await page.mouse.click(p.x, p.y, { button: "right" });
  await page.keyboard.up("Shift");
  await page.waitForSelector(".ts-cm");
  const labels = await menuLabels();
  for (const l of ["Edit Properties…", "All Attributes…", "Rotate", "Mirror", "Move", "Delete"]) expect(labels.includes(l), `missing "${l}" in ${labels}`);
  expect(labels.some((l) => l.startsWith("Copy Name")), "Copy Name");
  const bold = await page.$$eval(".ts-cm-item.bold .ts-cm-label", (els) => els.map((e) => e.textContent));
  eq(bold, ["Edit Properties…"], "bold default");
  await allIcons("part menu");
  const keys = await page.$$eval(".ts-cm[data-depth='0'] .ts-cm-key", (els) => els.map((e) => e.textContent));
  expect(keys.length >= 4, `shortcuts shown (${keys})`);
  const icons = await page.$$eval(".ts-cm[data-depth='0'] .ts-cm-ic", (els) => els.map((e) => getComputedStyle(e).color));
  expect(new Set(icons).size >= 3, `coloured icons (${[...new Set(icons)]})`);
  await shot("menu-part.png");
  // Rotate from the menu acts on that part.
  await page.locator(".ts-cm-item", { hasText: "Rotate" }).first().click();
  eq((await symbolOf("C1")).orient, "R90", "Rotate from the part menu");
  await focusCanvas();
  await press("ControlOrMeta+Z");
});

test("verbs: select R1, Cmd+R rotates it (saved .asc), Backspace deletes it", async () => {
  await closeAll();
  await open(join(work, "demo_rc.asc"));
  const c = await bodyCenter("C1");
  await clickAt(c.x, c.y);
  eq(await doc((d) => d.editor.selection()?.kind), "symbol", "C1 selected");
  await press("ControlOrMeta+R");
  eq((await symbolOf("C1")).orient, "R90", "rotated in place");
  eq(await doc((d) => d.canUndo()), true, "undoable");
  const path = join(work, "rotated.asc");
  await doc((d, p) => d.save(p), path);
  const text = readFileSync(path, "utf8");
  expect(/SYMBOL cap \d+ \d+ R90\r?\nWINDOW 0 0 32 VBottom 2\r?\nWINDOW 3 32 32 VTop 2\r?\nSYMATTR InstName C1/.test(text), `saved C1 R90 with LTspice's WINDOW lines:\n${text}`);
  await press("Backspace");
  eq(await symbolOf("C1"), null, "C1 deleted");
  await press("ControlOrMeta+Z");
  expect(!!(await symbolOf("C1")), "undo brings it back");
});

test("paste: copy two parts from sheet A and paste into sheet B with fresh names; one undo removes them", async () => {
  await closeAll();
  await open(join(work, "demo_rc.asc"));
  const r1 = await bodyCenter("D1");
  const c1 = await bodyCenter("C1");
  await clickAt(r1.x, r1.y);
  await clickAt(c1.x, c1.y, { modifiers: ["Shift"] });
  eq(await doc((d) => d.editor.selectedIds().size), 2, "two selected");
  await press("ControlOrMeta+C"); // Copy (TurboSpice profile; LTspice profiles: Duplicate, which copies too)
  await press("Escape");
  await open(join(work, "rc_filter.asc"));
  const before = await doc((d) => d.schematic.symbols.length);
  await focusCanvas();
  await page.mouse.move(700, 600);
  await press("ControlOrMeta+V");
  eq(await doc((d) => d.editor.hasFloat()), true, "pasted items float");
  await page.mouse.move(720, 620);
  await shot("paste-floating.png");
  await page.mouse.click(720, 620);
  await sleep(200);
  const names = await doc((d) => d.schematic.symbols.map((s) => s.attrs.find(([k]) => k === "InstName")[1]));
  eq(names.length, before + 2, "two parts added");
  expect(names.includes("D2") && names.includes("C2"), `fresh names D2, C2 in ${names}`);
  await press("ControlOrMeta+Z");
  eq(await doc((d) => d.schematic.symbols.length), before, "one undo removes the paste");
  // Cut: Ctrl+X copies and deletes.
  const v1 = await bodyCenter("V1");
  await clickAt(v1.x, v1.y);
  await press("ControlOrMeta+X");
  eq(await symbolOf("V1"), null, "cut removed V1");
  await press("ControlOrMeta+V");
  await page.mouse.move(400, 400);
  await page.mouse.click(400, 400);
  await sleep(150);
  expect(!!(await symbolOf("V1")), "pasted back as V1");
});

test("free-pin: clicking an unconnected pin starts a wire", async () => {
  await closeAll();
  await open(join(work, "demo_rc.asc"));
  await focusCanvas();
  const spot = await emptySpot(96);
  await press("r");
  await clickAt(spot.x, spot.y);
  await press("Escape");
  const pin = await doc((d) => {
    const s = d.schematic.symbols[d.schematic.symbols.length - 1];
    return d.scene().symbolById.get(s.id).pins[0];
  });
  const p = await toScreen(pin.x, pin.y);
  await page.mouse.move(p.x, p.y);
  await sleep(150);
  const cursor = await page.$eval("canvas.sch-canvas", (c) => c.style.cursor);
  const dbg = await page.evaluate(([x, y]) => document.elementFromPoint(x, y)?.className, [p.x, p.y]);
  expect(cursor.includes("svg"), `pencil cursor over a free pin (${cursor.slice(0, 40)}; hover ${JSON.stringify(await doc((d) => d.editor.hoverHit()))}, pin ${JSON.stringify(pin)} at ${JSON.stringify(p)} on ${dbg})`);
  eq(await doc((d) => d.editor.hoverHit()?.part), "pin", "hover shows the pin");
  await shot("hover-free-pin.png", { x: p.x - 160, y: p.y - 120, width: 320, height: 240 });
  await page.mouse.click(p.x, p.y);
  await sleep(100);
  eq(await doc((d) => d.editor.modeKind), "wire", "wire mode");
  eq(await doc((d) => d.editor.modeInfo().started), true, "wire started at the pin");
  await press("Escape");
  await press("Escape");
});

test("attr-drag: dragging R1's value text writes a WINDOW 3 line", async () => {
  await closeAll();
  await open(join(work, "demo_rc.asc"));
  const c = await attrCenter("R1", "value");
  const a = await toScreen(c.x, c.y);
  await page.mouse.move(a.x, a.y);
  await sleep(120);
  eq(await doc((d) => d.editor.hoverHit()?.attrId), 3, "hover shows the value text");
  expect((await page.$eval("canvas.sch-canvas", (e) => e.style.cursor)) === "text", "text caret over attribute text");
  await shot("hover-attr-text.png", { x: a.x - 200, y: a.y - 130, width: 400, height: 260 });
  const scale = await doc((d) => d.view.scale);
  await page.mouse.down();
  await page.mouse.move(a.x + 10, a.y + 5, { steps: 3 });
  await page.mouse.move(a.x + 32 * scale, a.y + 16 * scale, { steps: 5 });
  await page.mouse.up();
  await sleep(150);
  const path = join(work, "moved-text.asc");
  await doc((d, p) => d.save(p), path);
  const text = readFileSync(path, "utf8");
  // R1 is R90 with LTspice's "WINDOW 3 32 56 VTop 2"; 32 right and 16 down on screen is local (+16, -32).
  expect(/SYMBOL res 240 96 R90\r?\nWINDOW 0 0 56 VBottom 2\r?\nWINDOW 3 48 24 VTop 2\r?\n/.test(text), `expected WINDOW 3 48 24 VTop 2 in:\n${text}`);
  eq(await doc((d) => d.schematic.symbols.find((s) => s.attrs.some(([, v]) => v === "R1")).x), 240, "the part itself didn't move");
});

test("text-enter: T, type, Enter, click places one line of text", async () => {
  await closeAll();
  await open(join(work, "demo_rc.asc"));
  await focusCanvas();
  await press("t");
  await page.waitForSelector(".ts-directive-editor .cm-content");
  await sleep(250);
  await page.keyboard.type("hello");
  await shot("text-dialog.png");
  await press("Enter");
  await page.waitForSelector(".ts-modal-backdrop", { state: "detached" });
  const spot = await emptySpot(48);
  await clickAt(spot.x, spot.y);
  const t = await doc((d) => d.schematic.texts.filter((x) => x.text.includes("hello")).map((x) => x.text));
  eq(t, ["hello"], "one single-line text");
  eq(await doc((d) => d.editor.modeKind), "none", "back to the default mode");
});

test("find: Ctrl+F 'C1' zooms to C1", async () => {
  await closeAll();
  await open(join(work, "demo_rc.asc"));
  await focusCanvas();
  await press("ControlOrMeta+F");
  await page.waitForSelector(".sch-find-input");
  await page.keyboard.type("C1");
  await sleep(200);
  const sel = await doc((d) => {
    const h = d.editor.selection();
    return h && d.schematic.symbols.find((s) => s.id === h.id)?.attrs.find(([k]) => k === "InstName")[1];
  });
  eq(sel, "C1", "C1 selected");
  const c = await bodyCenter("C1");
  const centred = await doc(
    (d, c) => {
      const { w, h } = d.viewportSize();
      const sx = d.view.ox + c.x * d.view.scale;
      const sy = d.view.oy + c.y * d.view.scale;
      return Math.abs(sx - w / 2) < 40 && Math.abs(sy - h / 2) < 40;
    },
    c,
  );
  expect(centred, "view centred on C1");
  expect((await page.textContent(".sch-find-count")).includes("of"), "match count shown");
  await shot("find-bar.png");
  await press("Escape");
  expect(!(await page.$(".sch-find")), "Esc closes the find bar");
});

test("hover: what the highlight shows is what a click selects (wire end, junction, label, attribute)", async () => {
  await closeAll();
  await open(join(work, "demo_rc.asc"));
  const targets = [
    { at: { x: 64, y: 112 }, expect: { kind: "wire", part: "end" }, name: "hover-wire-end.png" },
    // The "out" label sits on C1's pin: the part's pin wins there (LTspice priority) …
    { at: { x: 320, y: 112 }, expect: { kind: "symbol", part: "pin" }, name: "hover-pin-under-label.png" },
    { at: { x: 144, y: 112 }, expect: { kind: "symbol", part: "pin" } },
    { at: { x: 360, y: 112 }, expect: { kind: "wire", part: "body" }, name: "hover-wire.png" },
  ];
  const d1 = await bodyCenter("D1");
  targets.push({ at: d1, expect: { kind: "symbol", part: "body" }, name: "hover-part-body.png" });
  // … and the label's own text selects the label.
  const lab = await doc((d) => {
    const f = d.scene().flags.find((x) => x.flag.name === "out");
    return { x: (f.text.box.x0 + f.text.box.x1) / 2, y: (f.text.box.y0 + f.text.box.y1) / 2 };
  });
  targets.push({ at: lab, expect: { kind: "flag", part: "body" }, name: "hover-label.png" });
  const val = await attrCenter("C1", "value");
  targets.push({ at: val, expect: { kind: "symbol", part: "attr", attrId: 3 } });
  for (const t of targets) {
    const p = await toScreen(t.at.x, t.at.y);
    await page.mouse.move(p.x, p.y);
    await sleep(120);
    const h = await doc((d) => d.editor.hoverHit());
    for (const [k, v] of Object.entries(t.expect)) eq(h?.[k], v, `hover at ${JSON.stringify(t.at)} .${k}`);
    if (t.name) await shot(t.name, { x: p.x - 180, y: p.y - 120, width: 360, height: 240 });
    await page.mouse.click(p.x, p.y);
    await sleep(100);
    const sel = await doc((d) => d.editor.selection());
    if (h.part !== "pin" || h.kind !== "symbol") eq(sel?.id, h.id, `click selects the hovered ${h.kind}`);
    await press("Escape");
  }
});

test("chrome: drafting options, net-label dialog with COM and previews", async () => {
  await closeAll();
  await open(join(work, "demo_rc.asc"));
  await page.evaluate(() => window.__tspice && undefined);
  await page.evaluate(() => import("/src/commands/registry.ts").then((m) => m.executeCommand("sch.draftingOptions")));
  await page.waitForSelector(".sch-drafting");
  const checks = await page.$$eval(".sch-drafting .ts-check", (els) => els.map((e) => e.textContent.trim()));
  for (const l of ["Allow direct component pin shorts", "Automatically scroll the view", "Orthogonal snap wires", "Ortho stretch mode", "Cut angled wires during stretch", "Mark unconnected pins"]) expect(checks.some((c) => c.startsWith(l)), `drafting option ${l}`);
  await shot("drafting-options.png");
  await press("Escape");
  await focusCanvas();
  await press("n");
  await page.waitForSelector(".sch-label-kinds");
  const kinds = await page.$$eval(".sch-label-kinds .sch-radio", (els) => els.map((e) => e.textContent.trim()));
  expect(kinds.some((k) => k.startsWith("COM")), `COM option (${kinds})`);
  eq(await page.$$eval(".sch-label-preview", (els) => els.length), 6, "a preview per label type");
  await shot("net-label-dialog.png");
  await press("Escape");
});

// ---------------------------------------------------------------- run

const only = process.argv[2];
let failed = 0;
for (const t of tests) {
  if (only && !t.name.includes(only)) continue;
  try {
    await t.fn();
    console.log(`✓ ${t.name}`);
  } catch (e) {
    failed++;
    console.log(`✗ ${t.name}\n    ${e instanceof Fail ? e.message : e.stack}`);
    await page.keyboard.press("Escape").catch(() => undefined);
    await page.keyboard.press("Escape").catch(() => undefined);
  }
}
if (errors.length) {
  console.log(`page errors:\n  ${errors.join("\n  ")}`);
  failed++;
}
await browser.close();
if (server) await server.close();
console.log(failed ? `${failed} failed` : "all passed");
process.exit(failed ? 1 : 0);
