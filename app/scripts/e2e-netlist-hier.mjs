#!/usr/bin/env node
/**
 * End-to-end checks and screenshots for the netlist editor, symbol editor
 * and hierarchy tools (workstream netlist-hier), in headless Chromium against
 * the dev server (real engine through the dev bridge).
 *
 *   node scripts/e2e-netlist-hier.mjs [--port 1435] [--no-shots]
 *
 * Uses only our own fixtures (app/fixtures). Exits non-zero on a failed check.
 * Screenshots go to docs/screenshots/netlist-hier/.
 */
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const port = Number(args[args.indexOf("--port") + 1] || 1435) || 1435;
const shots = !args.includes("--no-shots");
const out = join(root, "docs/screenshots/netlist-hier");
mkdirSync(out, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-nh-"));
for (const f of ["vendor_opamp.lib", "hier_top.asc", "hier_div.asc", "hier_div.asy"]) copyFileSync(join(root, "fixtures", f), join(work, f));
writeFileSync(
  join(work, "deck.cir"),
  ["* Follower using the vendor-style model", ".include vendor_opamp.lib", "V1 in 0 1", "XU1 in out out vp 0 OPA_TEST", "Vp vp 0 5", ".op", ".end", ""].join("\n"),
);

let failures = 0;
const check = (ok, what) => {
  console.log(`${ok ? "ok  " : "FAIL"} ${what}`);
  if (!ok) failures++;
};

const base = `http://localhost:${port}`;
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1440, height: 880 }, deviceScaleFactor: 2 });
page.on("pageerror", (e) => console.error("pageerror:", e.message));
page.on("dialog", (d) => void d.dismiss());
await page.addInitScript(() => {
  localStorage.setItem(
    "tspice.settings.v1",
    JSON.stringify({ theme: "light", simulator: { command: "", args: [] }, symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: [], saveBeforeRun: true }),
  );
});
await page.goto(base);
await page.waitForSelector(".ts-app");

const shot = async (name) => {
  if (!shots) return;
  await page.waitForTimeout(350);
  await page.screenshot({ path: join(out, name) });
  console.log("     saved", name);
};
const open = async (p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForTimeout(700);
};
/** Run a command by id through the registry (same module instance as the app). */
const command = (id) => page.evaluate(async (id) => (await import("/src/commands/registry.ts")).executeCommand(id), id);
const activeTitle = () => page.evaluate(() => window.__tspice.workspace.activeDoc()?.title() ?? null);
const tabOpen = (title) => page.waitForSelector(`.ts-tab:has-text("${title}")`, { timeout: 15000 }).then(
  () => true,
  () => false,
);
/** Client coordinates of (1-based) line `n`, column `col` in the active netlist editor. */
const lineXY = (n, col = 1) =>
  page.evaluate(
    ([n, col]) => {
      const d = window.__tspice.workspace.activeDoc();
      const l = d.view.state.doc.line(n);
      const r = d.view.coordsAtPos(l.from + col - 1);
      return { x: r.left + 2, y: (r.top + r.bottom) / 2 };
    },
    [n, col],
  );

// ---------------------------------------------------------------- 1. model library: context menu, Create Symbol
await open(join(work, "vendor_opamp.lib"));
check((await activeTitle()) === "vendor_opamp.lib", "a .lib opens in the netlist editor");
check(await page.evaluate(() => window.__tspice.workspace.activeDoc().isLibrary === true), "the .lib opens as a model library (Run hidden)");
const sub = await lineXY(6, 3);
await page.mouse.click(sub.x, sub.y, { button: "right" });
await page.waitForSelector(".ts-cm", { timeout: 3000 });
const menuItems = await page.$$eval(".ts-cm-item .ts-cm-label", (els) => els.map((e) => e.textContent));
check(menuItems.includes("Create Symbol") && menuItems.includes("Open .inc/.lib File") && menuItems.includes("Help me Edit"), `netlist context menu items (${menuItems.join(", ")})`);
check(!menuItems.includes("Run"), "no Run in a model library's menu");
await page.hover('.ts-cm-item[data-id="net.helpMenu"]');
await page.waitForTimeout(250);
await shot("netlist-context-menu.png");
await page.click('.ts-cm-item[data-id="net.createSymbol"]');
check(await tabOpen("OPA_TEST.asy"), "Create Symbol opens OPA_TEST.asy in the symbol editor");
check(existsSync(join(work, "OPA_TEST.asy")), "OPA_TEST.asy written next to the library");
const asy = existsSync(join(work, "OPA_TEST.asy")) ? readFileSync(join(work, "OPA_TEST.asy"), "latin1") : "";
check(/SYMATTR Prefix X/.test(asy) && /SYMATTR Value OPA_TEST/.test(asy) && /SYMATTR ModelFile vendor_opamp.lib/.test(asy), "symbol attributes: Prefix X, Value, ModelFile");
const order = [...asy.matchAll(/PINATTR PinName (\S+)\r?\nPINATTR SpiceOrder (\d+)/g)].map((m) => `${m[2]}:${m[1]}`);
check(order.join(" ") === "1:inp 2:inn 3:out 4:vcc 5:vee", `pins in port order (${order.join(" ")})`);
await page.evaluate(() => window.__tspice.workspace.activeDoc().userZoomFit());
await shot("create-symbol-result.png");

// Part browser search finds the new part.
const found = await page.evaluate(async () => {
  const { searchSymbols } = await import("/src/bridge/engine.ts");
  const { libArgs } = await import("/src/settings/settings.ts");
  return (await searchSymbols("OPA_TEST", libArgs(), 10)).map((e) => e.name);
});
check(found.some((n) => /opa_test/i.test(n)), `the new part is found by symbol search (${found.join(", ")})`);

// Symbol editor: its own mode hints (pins and shapes, not wires and probing).
const symHint = (await page.textContent(".sch-mode-hint").catch(() => "")) ?? "";
check(/pin/i.test(symHint) && !/wire|probe/i.test(symHint), `symbol editor mode hint (${symHint.slice(0, 60)}…)`);

// Symbol editor: context menu and Line Style.
const box = await page.evaluate(() => { const r = window.__tspice.workspace.activeDoc().canvas.getBoundingClientRect(); return { x: r.left, y: r.top, width: r.width, height: r.height }; });
await page.mouse.click(box.x + 40, box.y + box.height - 40, { button: "right" });
await page.waitForSelector(".ts-cm", { timeout: 3000 });
const symItems = await page.$$eval(".ts-cm-item .ts-cm-label", (els) => els.map((e) => e.textContent));
check(symItems.includes("Add Pin/Port…") && symItems.includes("Draw") && symItems.includes("Hierarchy"), `symbol editor context menu (${symItems.join(", ")})`);
await page.hover('.ts-cm-item[data-id="sym.drawMenu"]');
await page.waitForTimeout(250);
await shot("symbol-context-menu.png");
await page.click('.ts-cm-item[data-id="sym.lineStyle"]');
await page.waitForSelector('.ts-dialog[aria-label="Line style"]', { timeout: 3000 });
await page.click('.sym-linestyle:has-text("Dash dot")');
await shot("line-style-picker.png");
await page.click('.ts-dialog[aria-label="Line style"] .ts-btn.primary');
check(await page.evaluate(() => window.__tspice.workspace.activeDoc().lineStyle.style === 3), "Line Style sets the style for new shapes");

// ---------------------------------------------------------------- 2. place the symbol on a new schematic and run .op
const sch = [
  "Version 4",
  "SHEET 1 880 680",
  "FLAG 0 16 in",
  "FLAG 0 96 0",
  "SYMBOL voltage 0 0 R0",
  "SYMATTR InstName V1",
  "SYMATTR Value 1",
  "TEXT 0 200 Left 2 !.op",
  "",
].join("\n");
writeFileSync(join(work, "follower.asc"), sch);
await open(join(work, "follower.asc"));
// Place U1 with the editor (as the Component browser does), with supplies on its right-side pins.
await page.evaluate(async () => {
  const d = window.__tspice.workspace.activeDoc();
  await d.editor.startPlaceSymbol("OPA_TEST");
  const at = { x: 160, y: 0 };
  const input = (p) => ({ world: p, screen: { x: 0, y: 0 }, button: 0, primary: false, shift: false, alt: false });
  d.editor.pointerMove(input(at));
  d.editor.pointerDown(input(at));
  d.editor.pointerUp(input(at));
  d.editor.reset();
  // Supply labels on the vcc/vee pins.
  const u = d.schematic.symbols.find((s) => s.name.toLowerCase() === "opa_test");
  const def = d.symbols.get(u.name);
  const pin = (n) => def.pins.find((p) => p.name === n);
  const { newId } = await import("/src/model/schematic.ts");
  d.commit({
    ...d.schematic,
    flags: [
      ...d.schematic.flags,
      ...[
        ["inp", "in"],
        ["inn", "out"],
        ["out", "out"],
        ["vcc", "in"],
        ["vee", "0"],
      ].map(([p, net]) => ({ id: newId("f"), x: u.x + pin(p).x, y: u.y + pin(p).y, name: net })),
    ],
  });
});
await page.waitForTimeout(400);
await command("sim.run");
const opOk = await page
  .waitForFunction(() => {
    const s = window.__tspice.workspace.allDocs().find((d) => /follower\.(raw|op\.raw)/.test(d.title()));
    return !!s;
  }, null, { timeout: 60000 })
  .then(
    () => true,
    () => false,
  );
check(opOk, "a schematic using the new symbol runs .op");
const vf = await page.evaluate(() => window.__tspice.workspace.allDocs().find((d) => d.title() === "follower.asc")?.opData?.get("v(out)") ?? null);
check(typeof vf === "number" && vf > 0.99 && vf < 1, `the follower's output follows its input (V(out) = ${vf})`);
await shot("create-symbol-placed-run.png");

// ---------------------------------------------------------------- 3. hierarchy: design tree, unsaved child sheet in a run
await page.evaluate(async () => {
  const { updateSettings } = await import("/src/settings/settings.ts");
  updateSettings({ saveBeforeRun: false });
});
await open(join(work, "hier_top.asc"));
await page.waitForTimeout(600);
await page.click('.pj-row.block:has-text("X1")');
await page.waitForTimeout(900);
check(/hier_div\.asc \[X1\]/.test((await activeTitle()) ?? ""), "clicking a block in the design tree opens its sheet as the instance");
check((await page.$$eval(".pj-crumb", (els) => els.map((e) => e.textContent?.trim()))).length === 2, "the breadcrumb shows top › X1");
// Edit R2 in the child without saving it.
await page.evaluate(() => {
  const d = window.__tspice.workspace.activeDoc();
  const r2 = d.schematic.symbols.find((s) => s.attrs.some(([k, v]) => k === "InstName" && v === "R2"));
  d.commit({ ...d.schematic, symbols: d.schematic.symbols.map((s) => (s === r2 ? { ...s, attrs: s.attrs.map(([k, v]) => [k, k === "Value" ? "1k" : v]) } : s)) });
});
await shot("design-tree-breadcrumb.png");
check(await page.evaluate(() => window.__tspice.workspace.activeDoc().isDirty()), "the child sheet has unsaved edits");
await command("sch.upToParent");
check((await activeTitle()) === "hier_top.asc", "Up to Parent returns to the top sheet");
await command("sim.run");
const vout = await page
  .waitForFunction(
    () => {
      const top = window.__tspice.workspace.allDocs().find((d) => d.title() === "hier_top.asc");
      const op = top?.opData;
      if (!op) return null;
      const v = op.get("v(vout)");
      return typeof v === "number" ? v : JSON.stringify(op).slice(0, 200);
    },
    null,
    { timeout: 60000 },
  )
  .then((h) => h.jsonValue(), () => null);
check(typeof vout === "number" && Math.abs(vout - 2.5) < 1e-6, `the run uses the unsaved child (V(vout) = ${vout}, expected 2.5)`);
check(readFileSync(join(work, "hier_div.asc"), "latin1").includes("SYMATTR Value 2k"), "the child file on disk is unchanged");

// Port mismatch in the Problems panel: rename the child's output port.
await page.evaluate(() => {
  const ws = window.__tspice.workspace;
  const d = ws.allDocs().find((x) => /hier_div\.asc \[X1\]/.test(x.title()));
  d.commit({ ...d.schematic, flags: d.schematic.flags.map((f) => (f.name === "out" ? { ...f, name: "vo" } : f)) });
  ws.activate(ws.allDocs().find((x) => x.title() === "hier_top.asc").id);
});
await page.evaluate(async () => (await import("/src/schematic/liveDiagnostics.ts")).toggleProblemsPanel(true));
const portProblem = await page
  .waitForSelector('.sch-prob-row:has-text("pin out has no net")', { timeout: 6000 })
  .then(
    () => true,
    () => false,
  );
check(portProblem, "Problems lists the block pin without a net in the sheet");
await shot("problems-port-mismatch.png");

// ---------------------------------------------------------------- 4. netlist: Ctrl+click an include, live lint
await open(join(work, "deck.cir"));
const inc = await lineXY(2, 12);
await page.keyboard.down(process.platform === "darwin" ? "Meta" : "Control");
await page.mouse.click(inc.x, inc.y);
await page.keyboard.up(process.platform === "darwin" ? "Meta" : "Control");
await page.waitForTimeout(800);
check((await activeTitle()) === "vendor_opamp.lib", "Ctrl/Cmd+click on an include path opens the file");
await open(join(work, "deck.cir"));
const end = await lineXY(6, 1);
await page.mouse.click(end.x, end.y);
await page.keyboard.press("End");
await page.keyboard.press("Enter");
const t0 = Date.now();
await page.keyboard.type(".tarn 1m");
const linted = await page
  .waitForSelector(".cm-lintRange-error", { timeout: 1000 })
  .then(
    () => true,
    () => false,
  );
check(linted, `a .tran typo is underlined within 1 s (${Date.now() - t0} ms)`);
await page.mouse.move(400, 300);
const typo = await lineXY(7, 2);
await page.mouse.move(typo.x, typo.y);
await page.waitForTimeout(500);
await shot("netlist-live-lint.png");

// Outline in the Project panel.
check((await page.$$eval(".pj-row.outline .pj-name", (els) => els.map((e) => e.textContent))).some((t) => t?.includes("vendor_opamp.lib")), "the Project panel shows the netlist outline");

await browser.close();
console.log(failures ? `\n${failures} check(s) failed` : "\nall checks passed");
process.exit(failures ? 1 : 0);
