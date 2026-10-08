#!/usr/bin/env node
/**
 * End-to-end tests for the part dialogs, components and library (parts
 * workstream), driven with Playwright against the browser dev build (real
 * dev-server bridge, real Rust engine for netlisting and file I/O).
 *
 * Each dialog test right-clicks a part, types values the way a user does
 * (the value field is focused and pre-selected, so typing replaces it) and
 * checks the part's line in the generated netlist.
 *
 *   node tests/e2e/part-dialogs/run.mjs            # all tests
 *   node tests/e2e/part-dialogs/run.mjs source     # tests whose name contains "source"
 *   E2E_BASE=http://localhost:1471 node …          # use a running `pnpm dev --port 1471`
 *
 * Uses only our own circuits and the bundled library (no LTspice library).
 */
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const work = mkdtempSync(join(tmpdir(), "tspice-parts-e2e-"));
for (const f of ["hier_top.asc", "hier_div.asc", "hier_div.asy"]) copyFileSync(join(root, "fixtures", f), join(work, f));

// One of each part kind, freshly placed (only InstName set, as after placement).
const PARTS = [
  ["res", 0, 0, "R1"],
  ["cap", 160, 0, "C1"],
  ["ind", 320, 0, "L1"],
  ["voltage", 480, 0, "V1"],
  ["current", 640, 0, "I1"],
  ["diode", 800, 0, "D1"],
  ["npn", 960, 0, "Q1"],
  ["OpAmps\\\\opamp", 1152, 0, "U1"],
  ["nmos", 0, 288, "M1"],
  ["e", 160, 288, "E1"],
  ["g", 320, 288, "G1"],
  ["f", 480, 288, "F1"],
  ["h", 640, 288, "H1"],
  ["bv", 800, 288, "B1"],
  ["sw", 960, 288, "S1"],
  ["tline", 1152, 320, "T1"],
];
const partsAsc = ["Version 4", "SHEET 1 1600 900", ...PARTS.flatMap(([s, x, y, n]) => [`SYMBOL ${s} ${x} ${y} R0`, `SYMATTR InstName ${n}`]), "TEXT 0 560 Left 2 !.op", ""].join("\r\n");
writeFileSync(join(work, "parts.asc"), partsAsc);

const PORT = Number(process.env.E2E_PORT ?? 1471);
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
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
const errors = [];
page.on("pageerror", (e) => errors.push(e.message));
await page.addInitScript(() => {
  // Our bundled library only: never an installed LTspice library.
  localStorage.setItem("tspice.settings.v1", JSON.stringify({ theme: "light", symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: [], saveBeforeRun: false }));
});
await page.goto(base);
await page.waitForSelector(".ts-app");

// ---------------------------------------------------------------- helpers

const sleep = (ms) => page.waitForTimeout(ms);
/** SHOTS=1: save screenshots to docs/screenshots/parts/ for review. */
const shotsDir = join(root, "docs/screenshots/parts");
const shot = async (name) => {
  if (!process.env.SHOTS) return;
  mkdirSync(shotsDir, { recursive: true });
  await sleep(200);
  await page.screenshot({ path: join(shotsDir, name) });
};
const open = async (p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForFunction((path) => window.__tspice.workspace.activeDoc()?.path === path, p, { timeout: 60000 });
  // Every symbol resolved.
  await page.waitForFunction(() => {
    const d = window.__tspice.workspace.activeDoc();
    return !d.scene || d.scene().symbols.every((g) => g.def !== undefined);
  }, null, { timeout: 60000 });
  await sleep(300);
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
const bodyCenter = (inst) =>
  doc((d, name) => {
    const s = d.schematic.symbols.find((x) => x.attrs.some(([k, v]) => k === "InstName" && v === name));
    if (!s) return null;
    const b = d.scene().symbolById.get(s.id).body;
    return { x: (b.x0 + b.x1) / 2, y: (b.y0 + b.y1) / 2 };
  }, inst);
const press = async (k) => {
  await page.keyboard.press(k);
  await sleep(120);
};
/** Right-click a part (LTspice mode: opens its editor) and wait for the dialog. */
const editPart = async (inst, modifiers = []) => {
  const c = await bodyCenter(inst);
  expect(c, `${inst} is on the sheet`);
  const p = await toScreen(c.x, c.y);
  await page.mouse.move(p.x, p.y);
  await sleep(60);
  for (const m of modifiers) await page.keyboard.down(m);
  await page.mouse.click(p.x, p.y, { button: "right" });
  for (const m of modifiers) await page.keyboard.up(m);
  await page.waitForSelector(".ts-dialog", { timeout: 10000 });
  await sleep(200);
};
/** The focused field: its label, text and whether all of it is selected. */
const focused = () =>
  page.evaluate(() => {
    const e = document.activeElement;
    if (!(e instanceof HTMLInputElement)) return { label: e?.tagName ?? null, value: null, all: false };
    return { label: e.getAttribute("aria-label"), value: e.value, all: e.selectionStart === 0 && e.selectionEnd === e.value.length };
  });
const submit = async () => {
  await press("Enter");
  await page.waitForSelector(".ts-dialog", { state: "detached", timeout: 5000 });
  await sleep(150);
};
const netlist = () =>
  page.evaluate(async () => {
    const { netlistSchematic } = await import("/src/bridge/engine.ts");
    const { libArgs } = await import("/src/settings/settings.ts");
    const d = window.__tspice.workspace.activeDoc();
    return (await netlistSchematic(d.path, d.schematic, libArgs())).text;
  });
/** The netlist line of element `name` (`X§U1` matches `XU1`). */
const lineOf = async (name) => {
  const text = await netlist();
  const l = text.split(/\r?\n/).find((x) => (x.split(/\s+/)[0] ?? "").replace("§", "").toUpperCase() === name.toUpperCase());
  expect(l, `no netlist line for ${name} in:\n${text}`);
  return l;
};
const toks = (l) => l.replace(/\s*;.*$/, "").trim().split(/\s+/);

// ---------------------------------------------------------------- tests

const tests = [];
const test = (name, fn) => tests.push({ name, fn });
class Fail extends Error {}
function expect(cond, msg) {
  if (!cond) throw new Fail(msg);
}
const eq = (a, b, msg) => expect(JSON.stringify(a) === JSON.stringify(b), `${msg}: expected ${JSON.stringify(b)}, got ${JSON.stringify(a)}`);

/** Open `inst`'s editor, check the value is focused and pre-selected, type `text`, OK; return its netlist line. */
const typeValue = async (inst, text, focusLabel) => {
  await editPart(inst);
  const f = await focused();
  if (focusLabel) eq(f.label, focusLabel, `${inst}: focused field`);
  expect(f.all, `${inst}: the value "${f.value}" (${f.label}) is pre-selected, so typing replaces it (R1-01)`);
  await page.keyboard.type(text);
  await submit();
  return lineOf(inst);
};

test("fresh resistor: typing replaces the default R (R1-01)", async () => {
  await closeAll();
  await open(join(work, "parts.asc"));
  // Place a new resistor from the library, as the user does.
  await page.evaluate(() => window.__tspice.workspace.activeDoc().placeSymbol("res"));
  await sleep(300);
  // A visible grid point with nothing near it.
  const free = await page.evaluate(async () => {
    const { hitTest } = await import("/src/schematic/hit.ts");
    const d = window.__tspice.workspace.activeDoc();
    const { w, h } = d.viewportSize();
    for (let sx = w - 160; sx > 160; sx -= 24)
      for (let sy = h - 160; sy > 160; sy -= 24) {
        const p = d.toWorld(sx, sy);
        const q = { x: Math.round(p.x / 16) * 16, y: Math.round(p.y / 16) * 16 };
        if (!hitTest(d.scene(), q, 96)) return q;
      }
    return null;
  });
  expect(free, "an empty spot on the sheet");
  const spot = await toScreen(free.x, free.y);
  await page.mouse.move(spot.x - 20, spot.y - 20);
  await sleep(60);
  await page.mouse.move(spot.x, spot.y);
  await sleep(100);
  await page.mouse.click(spot.x, spot.y);
  await sleep(200);
  await press("Escape");
  const name = await doc((d) => {
    const s = d.schematic.symbols.find((x) => x.name === "res" && !x.attrs.some(([k, v]) => k === "InstName" && v === "R1"));
    return s?.attrs.find(([k]) => k === "InstName")?.[1] ?? null;
  });
  expect(name, "a second resistor was placed");
  await editPart(name);
  await shot("resistor-value-selected.png");
  await press("Escape");
  await page.waitForSelector(".ts-dialog", { state: "detached" });
  const l = await typeValue(name, "10k", "Resistance");
  eq(toks(l)[3], "10k", `${name} value in "${l}"`);
});

test("passives: R, C, L values typed into their dialogs", async () => {
  await closeAll();
  await open(join(work, "parts.asc"));
  for (const [inst, v] of [
    ["R1", "4k7"],
    ["C1", "100n"],
    ["L1", "1m"],
  ]) {
    const l = await typeValue(inst, v);
    eq(toks(l)[3], v, `${inst} line "${l}"`);
  }
});

test("source: voltage sine + AC writes no placeholder V, and AC shows on the schematic (R1-02)", async () => {
  await closeAll();
  await open(join(work, "parts.asc"));
  await editPart("V1");
  eq(await page.$eval(".src-extra input", (e) => e.value), "", "Other options is empty for a fresh source");
  // Unchanged, OK keeps the symbol's placeholder: the preview says so.
  eq(await page.$eval(".src-line", (e) => e.textContent), "V1 n+ n- V", "fresh source preview");
  await page.locator(".src-seg-btn", { hasText: "Sine" }).click();
  await page.fill(".src-fn-body input[aria-label='Amplitude']", "2");
  await page.fill(".src-right input[aria-label='Amplitude']", "1");
  eq(await page.$eval(".src-extra input", (e) => e.value), "", "Other options still empty");
  // The focus ring is the field's (around the unit too), not the input's own outline.
  await page.focus(".src-right input[aria-label='Amplitude']");
  const ring = await page.$eval(".src-right input[aria-label='Amplitude']", (e) => ({ outline: getComputedStyle(e).outlineStyle, wrap: getComputedStyle(e.parentElement).boxShadow }));
  eq(ring.outline, "none", "AC amplitude input draws no inner outline");
  expect(ring.wrap !== "none", "the field draws the ring");
  // Other options sits under the waveform fields, not at the bottom of an empty band.
  const gap = await page.evaluate(() => {
    const fields = [...document.querySelectorAll(".src-fn-body .src-field")];
    const last = Math.max(...fields.map((f) => f.getBoundingClientRect().bottom));
    return document.querySelector(".src-extra").getBoundingClientRect().top - last;
  });
  expect(gap < 40, `gap above Other options is ${gap}px`);
  await shot("voltage-sine-ac.png");
  const preview = await page.$eval(".src-line", (e) => e.textContent);
  expect(!/\sV(\s|$)/.test(preview.replace(/^V1/, "")), `no stray V in the preview "${preview}"`);
  await page.locator(".ts-dialog .ts-btn.primary", { hasText: "OK" }).click();
  await page.waitForSelector(".ts-dialog", { state: "detached" });
  const l = await lineOf("V1");
  eq(toks(l).slice(3), ["SINE(0", "2", "1k)", "AC", "1"], `V1 line "${l}"`);
  // LTspice shows the AC value (Value2) under the value.
  const shown = await doc((d) => {
    const s = d.schematic.symbols.find((x) => x.attrs.some(([k, v]) => k === "InstName" && v === "V1"));
    return d.scene().symbolById.get(s.id).texts.filter((t) => !t.hidden).map((t) => t.text);
  });
  expect(shown.includes("AC 1"), `AC 1 is visible on the schematic (${shown})`);
  await shot("schematic-ac-value.png");
});

test("source: DC values typed into voltage and current dialogs", async () => {
  await closeAll();
  await open(join(work, "parts.asc"));
  const v = await typeValue("V1", "5", "Value");
  eq(toks(v).slice(3), ["5"], `V1 line "${v}"`);
  const i = await typeValue("I1", "1m", "Value");
  eq(toks(i).slice(3), ["1m"], `I1 line "${i}"`);
});

test("semis: diode, BJT and MOSFET model names", async () => {
  await closeAll();
  await open(join(work, "parts.asc"));
  for (const [inst, model] of [
    ["D1", "MYDIODE"],
    ["Q1", "MYNPN"],
    ["M1", "MYNMOS"],
  ]) {
    const l = await typeValue(inst, model, "Model");
    eq(toks(l).at(-1), model, `${inst} line "${l}"`);
  }
});

test("controlled sources: E, G gains; F, H control source and gain", async () => {
  await closeAll();
  await open(join(work, "parts.asc"));
  const e = await typeValue("E1", "10", "Gain");
  eq(toks(e).at(-1), "10", `E1 line "${e}"`);
  const g = await typeValue("G1", "2m", "Transconductance");
  eq(toks(g).at(-1), "2m", `G1 line "${g}"`);
  for (const [inst, gain] of [
    ["F1", "3"],
    ["H1", "1k"],
  ]) {
    await editPart(inst);
    const f = await focused();
    eq(f.label, "Controlling voltage source", `${inst}: focused field`);
    await page.keyboard.type("V1");
    await press("Tab");
    await page.keyboard.type(gain);
    await submit();
    const l = await lineOf(inst);
    eq(toks(l).slice(-2), ["V1", gain], `${inst} line "${l}"`);
  }
});

test("behavioural source: the V=F(...) placeholder isn't kept", async () => {
  await closeAll();
  await open(join(work, "parts.asc"));
  await editPart("B1");
  const f = await focused();
  eq([f.label, f.value], ["Expression", ""], "the expression is focused and empty");
  await page.keyboard.type("2*V(in)");
  await submit();
  const l = await lineOf("B1");
  eq(toks(l).slice(3).join(" "), "V=2*V(in)", `B1 line "${l}"`);
});

test("switch and transmission line", async () => {
  await closeAll();
  await open(join(work, "parts.asc"));
  const s = await typeValue("S1", "MYSW", "Model");
  eq(toks(s).at(-1), "MYSW", `S1 line "${s}"`);
  await editPart("T1");
  eq((await focused()).label, "Delay (Td)", "T1: focused field");
  expect((await focused()).all, "T1: Td pre-selected");
  await page.keyboard.type("10n");
  await press("Tab");
  await page.keyboard.press("ControlOrMeta+A");
  await page.keyboard.type("75");
  await submit();
  const t = await lineOf("T1");
  eq(toks(t).slice(-2), ["Td=10n", "Z0=75"], `T1 line "${t}"`);
});

test("op amp: the bundled symbol netlists with its defaults", async () => {
  await closeAll();
  await open(join(work, "parts.asc"));
  await editPart("U1");
  // No .lib on the sheet: the dialog names the bundled model, not "add a .lib" (R2 fix).
  const hintEl = page.locator(".ts-dialog label:has(input[aria-label='Subcircuit name']) > .ce-hint");
  await page.waitForFunction(() => /bundled/.test(document.querySelector(".ts-dialog label:has(input[aria-label='Subcircuit name']) > .ce-hint")?.textContent ?? ""), null, { timeout: 5000 }).catch(() => undefined);
  const hint = await hintEl.textContent();
  expect(/bundled model \(library\/sub\/opamp\.sub\)/.test(hint ?? ""), `U1 hint: "${hint}"`);
  expect(!/Add a \.lib/.test(hint ?? ""), `U1 hint still asks for a .lib: "${hint}"`);
  await submit();
  const l = await lineOf("XU1");
  eq(toks(l).slice(-3), ["opamp", "Aol=100K", "GBW=10Meg"], `U1 line "${l}"`);
});

test("attribute table (Ctrl+right-click): Value is pre-selected", async () => {
  await closeAll();
  await open(join(work, "parts.asc"));
  await editPart("R1", ["Control"]);
  const f = await focused();
  eq([f.label, f.value, f.all], ["Value value", "R", true], "Value focused and selected");
  await page.keyboard.type("22k");
  await submit();
  eq(toks(await lineOf("R1"))[3], "22k", "R1 value");
});

test("clean-room: library auto-detection never offers re/extract (R1-08)", async () => {
  const d = await page.evaluate(() => fetch("/__tspice/default-paths", { method: "POST", body: "{}" }).then((r) => r.json()));
  expect(!d.lib_roots.some((p) => /re[\\/]extract/.test(p)), `lib roots: ${d.lib_roots}`);
});

test("library: the bundled op amp simulates with no .lib and no LTspice library (R1-08)", async () => {
  // Inverting amplifier, gain -R2/R1 = -10: U1 at (32,0) has invin (0,48),
  // noninvin (0,80) and out (64,64). R1 (R90 at -16,32) runs -112,48 → -32,48;
  // R2 (R90 at 112,-48) runs 16,-32 → 96,-32; V1 (+ at -192,48, - at -192,128).
  const asc = [
    "Version 4",
    "SHEET 1 880 680",
    "WIRE -112 48 -192 48",
    "WIRE 0 48 -32 48",
    "WIRE 0 -32 0 48",
    "WIRE 16 -32 0 -32",
    "WIRE 128 -32 96 -32",
    "WIRE 128 64 128 -32",
    "WIRE 64 64 128 64",
    "FLAG 0 80 0",
    "FLAG -192 128 0",
    "FLAG 128 64 out",
    "SYMBOL OpAmps\\\\opamp 32 0 R0",
    "SYMATTR InstName U1",
    "SYMBOL res -16 32 R90",
    "SYMATTR InstName R1",
    "SYMATTR Value 1k",
    "SYMBOL res 112 -48 R90",
    "SYMATTR InstName R2",
    "SYMATTR Value 10k",
    "SYMBOL voltage -192 32 R0",
    "SYMATTR InstName V1",
    "SYMATTR Value 1",
    "TEXT -240 160 Left 2 !.tran 100u",
    "TEXT -240 192 Left 2 !.meas tran vout FIND V(out) AT 90u",
    "",
  ].join("\r\n");
  const path = join(work, "inv_amp.asc");
  writeFileSync(path, asc);
  await closeAll();
  await open(path);
  // Wired as intended: every pin on a real net, R2 from the inverting input to out.
  const net = await netlist();
  const line = (n) => toks(net.split(/\r?\n/).find((l) => (l.split(/\s+/)[0] ?? "").replace("§", "").toUpperCase() === n) ?? "");
  const u1 = line("XU1");
  eq(u1.slice(2, 4), ["0", "out"], `U1 noninvin on ground, out on "out" (${u1.join(" ")})`);
  const inv = u1[1];
  expect(!/^NC_/i.test(inv), `U1 invin is connected (${u1.join(" ")})`);
  eq(line("R2").slice(1, 3).sort(), [inv, "out"].sort(), "R2 is the feedback resistor");
  expect(line("R1").slice(1, 3).includes(inv), `R1 drives the inverting input (${line("R1").join(" ")})`);
  const r = await page.evaluate(async (p) => {
    const { libArgs } = await import("/src/settings/settings.ts");
    const { sessionRun } = await import("/src/bridge/engine.ts");
    return sessionRun(p, null, libArgs());
  }, path);
  const diags = (r.diagnostics ?? []).map((d) => `${d.severity}: ${d.message}`);
  expect(r.ok, `run ok (${r.error}; ${diags.join("; ")})`);
  expect(!diags.some((d) => d.startsWith("error")), `run errors: ${diags.join("; ")}`);
  expect(diags.some((d) => d.includes("opamp.sub")), `a note names the bundled model: ${diags.join("; ")}`);
  const log = readFileSync(join(work, "inv_amp.log"));
  const text = log[1] === 0 ? log.toString("utf16le") : log.toString("utf8");
  expect(!/re[\\/]extract/.test(text), "the log never mentions re/extract");
  expect(!/floating/i.test(text), `no floating nodes:\n${text}`);
  // Closed-loop gain -10 with Aol = 100k: V(out) = -10 / (1 + 11/1e5).
  const m = (r.measurements ?? []).find((x) => x.name.toLowerCase() === "vout");
  expect(m?.ok && typeof m.value === "number", `vout measured: ${JSON.stringify(r.measurements)}`);
  expect(Math.abs(m.value - -10 / (1 + 11 / 1e5)) < 1e-3, `V(out) = ${m.value}, expected about -10 V`);
});

test("symbol: bundled symbol saves as a copy in my symbols; Prefix box readable", async () => {
  await closeAll();
  const bundled = await page.evaluate(async () => {
    const { bridge } = await import("/src/bridge/index.ts");
    return (await bridge.engine("library_info", { searchPaths: [], libRoot: null })).bundled;
  });
  expect(bundled, "bundled library path");
  const asy = join(bundled, "OpAmps/opamp.asy");
  const before = readFileSync(asy);
  await open(asy);
  // The dialog covers the middle of the canvas: pan the symbol into view
  // beside it so the review screenshots show what is being edited.
  await doc((d) => d.panBy(-(d.viewportSize().w / 2 - 110), 0));
  await sleep(150);
  // Attributes dialog: the Prefix text box isn't squashed.
  await page.evaluate(() => import("/src/commands/registry.ts").then((m) => m.executeCommand("sym.attributes")));
  await page.waitForSelector(".ts-dialog input[aria-label='Prefix']");
  const w = await page.$eval(".ts-dialog input[aria-label='Prefix']", (e) => e.getBoundingClientRect().width);
  expect(w >= 80, `Prefix box is ${w}px wide`);
  await shot("symbol-attributes.png");
  const f = await focused();
  eq([f.label, f.all], ["Prefix", true], "Prefix focused and selected");
  await press("Escape");
  await page.waitForSelector(".ts-dialog", { state: "detached" });
  // Save: offered as a copy, never in place.
  const target = join(work, "mysyms", "opamp.asy");
  page.once("dialog", (d) => void d.accept(target));
  void page.evaluate(() => import("/src/app/documents.ts").then((m) => m.saveDoc(window.__tspice.workspace.activeDoc())));
  const btn = page.locator(".ts-dialog button", { hasText: "Save a copy to my symbols" });
  await btn.waitFor({ timeout: 5000 });
  await shot("bundled-symbol-save-copy.png");
  await btn.click();
  await page.waitForFunction((p) => window.__tspice.workspace.activeDoc()?.path === p, target, { timeout: 10000 });
  expect(existsSync(target), "the copy was written");
  expect(Buffer.compare(before, readFileSync(asy)) === 0, "the bundled symbol is unchanged");
  const paths = await page.evaluate(() => JSON.parse(localStorage.getItem("tspice.settings.v1")).symbolPaths);
  expect(paths.includes(join(work, "mysyms")), `the copy's folder is on the symbol path (${paths})`);
});

test("symbol: the bundled guard sees through a symlinked path to the library", async () => {
  await closeAll();
  const bundled = await page.evaluate(async () => {
    const { bridge } = await import("/src/bridge/index.ts");
    return (await bridge.engine("library_info", { searchPaths: [], libRoot: null })).bundled;
  });
  const link = join(work, "libalias");
  if (!existsSync(link)) symlinkSync(bundled, link);
  const asy = join(link, "OpAmps/opamp.asy");
  const before = readFileSync(asy);
  await open(asy);
  const target = join(work, "mysyms2", "opamp.asy");
  page.once("dialog", (d) => void d.accept(target));
  void page.evaluate(() => import("/src/app/documents.ts").then((m) => m.saveDoc(window.__tspice.workspace.activeDoc())));
  const btn = page.locator(".ts-dialog button", { hasText: "Save a copy to my symbols" });
  await btn.waitFor({ timeout: 5000 });
  await btn.click();
  await page.waitForFunction((p) => window.__tspice.workspace.activeDoc()?.path === p, target, { timeout: 10000 });
  expect(Buffer.compare(before, readFileSync(asy)) === 0, "the bundled symbol is unchanged");
  // The engine refuses a direct write through the alias too.
  const err = await page.evaluate(async (p) => {
    const { readSymbolDoc, saveSymbolDoc } = await import("/src/bridge/engine.ts");
    try {
      await saveSymbolDoc(p, await readSymbolDoc(p));
      return null;
    } catch (e) {
      return String(e);
    }
  }, asy);
  expect(err && /bundled library/.test(err), `direct save through the alias: ${err}`);
});

test("hierarchy: block pin labels clear the block name", async () => {
  await closeAll();
  await open(join(work, "hier_top.asc"));
  const overlaps = await doc((d) => {
    const g = d.scene().symbols.find((s) => s.inst.name === "hier_div");
    const names = g.texts.filter((t) => t.role === "symtext");
    const pins = g.texts.filter((t) => t.role === "pinname");
    const hit = (a, b) => a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1;
    return { n: names.length, p: pins.length, bad: names.flatMap((n) => pins.filter((p) => hit(n.box, p.box)).map((p) => `${n.text}/${p.text}`)) };
  });
  expect(overlaps.n === 1 && overlaps.p === 2, `block texts found (${JSON.stringify(overlaps)})`);
  await shot("hier-block.png");
  eq(overlaps.bad, [], "overlapping block texts");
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
