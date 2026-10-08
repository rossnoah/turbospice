#!/usr/bin/env node
/**
 * End-to-end checks of the simulation workflow in browser dev mode (real
 * dev-server bridge and engine), with screenshots saved to
 * docs/screenshots/simulate/. Exits non-zero when a check fails.
 *
 *   node scripts/e2e-simulate.mjs            # every flow
 *   node scripts/e2e-simulate.mjs stop       # one flow
 *   PORT=1433 node scripts/e2e-simulate.mjs  # dev server port (default 1433)
 *
 * Every circuit here is our own, written by this script.
 */
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const out = join(root, "docs/screenshots/simulate");
mkdirSync(out, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-e2e-sim-"));
const only = process.argv[2];
const port = Number(process.env.PORT ?? 1433);

// ---------------------------------------------------------------- circuits

const HEAD = "Version 4\nSHEET 1 880 680\n";
/** V1 → R1 → out, C1 to ground: an RC low-pass drawn with our built-in symbols. */
const RC_PARTS = `WIRE 64 112 144 112
WIRE 64 144 64 112
WIRE 224 112 320 112
FLAG 64 224 0
FLAG 320 176 0
FLAG 320 112 out
SYMBOL voltage 64 128 R0
SYMATTR InstName V1
SYMATTR Value PULSE(0 1 0 1u 1u 0.5m 1m) AC 1
SYMBOL res 240 96 R90
WINDOW 0 0 56 VBottom 2
WINDOW 3 32 56 VTop 2
SYMATTR InstName R1
SYMATTR Value {r}
SYMBOL cap 304 112 R0
SYMATTR InstName C1
SYMATTR Value 100n
TEXT 40 32 Left 2 ;RC low-pass (TurboSpice e2e)
TEXT 40 352 Left 2 !.param r=1k
`;
const asc = (directives) => HEAD + RC_PARTS + directives.map((d, i) => `TEXT 40 ${288 - i * 30} Left 2 !${d.replace(/\n/g, "\\n")}`).join("\n") + "\n";

/** A long RC ladder (only two vectors saved) so Pause and Stop have time to act. */
function ladder(n) {
  let s = "* RC ladder (TurboSpice e2e)\n.subckt ladder in out\n";
  for (let i = 0; i < n; i++) {
    const a = i === 0 ? "in" : `n${i}`;
    const b = i === n - 1 ? "out" : `n${i + 1}`;
    s += `R${i} ${a} ${b} 10\nC${i} ${b} 0 1n\n`;
  }
  return s + ".ends\n";
}

/** 20 resistors in a row, about 6000 units wide: a big drawing that must still open fully framed. */
function wide() {
  let s = HEAD + "FLAG 0 160 0\nSYMBOL voltage 0 64 R0\nSYMATTR InstName V1\nSYMATTR Value 1\n";
  for (let i = 0; i < 20; i++) s += `SYMBOL res ${96 + i * 300} 64 R0\nSYMATTR InstName R${i + 1}\nSYMATTR Value 1k\nFLAG ${112 + i * 300} 144 0\n`;
  return s + "TEXT 0 240 Left 2 !.op\n";
}

const files = {
  "wide.asc": wide(),
  // A part whose InstName doesn't start with its prefix letter: netlisted as R§Load, called I(Load) in results.
  "load_names.asc": asc([".op"]).replace("SYMATTR InstName R1", "SYMATTR InstName Load"),
  "no_analysis.asc": asc([]),
  "two_analyses.asc": asc([".tran 3m", ".ac dec 20 10 100k"]),
  "long.asc": asc([".tran 0 40m 0 0.5u", ".step param rr list 1 2 3 4", ".include ladder.sub\nXL out tail ladder\n.save V(out) V(tail)"]),
  "ladder.sub": ladder(160),
  "broken_k.asc": asc([".tran 1m", "L1 out lk 1m\nL2 lk2 0 1m\nRk lk2 0 1k\nRl lk 0 1k\nK3 L1 L9 1"]),
  "typo.cir": "* netlist with a typo (TurboSpice e2e)\nV1 in 0 PULSE(0 1 0 1u 1u 0.5m 1m)\nR1 in out 1k\nC1 out 0 100n\nQ1 out\n.tran 1m\n.end\n",
  "stepped_meas.asc": asc([".tran 3m", ".step param r list 500 1k 2k 4k", ".meas tran vmax MAX V(out)\n.meas tran tr TRIG V(out) VAL=0.1 RISE=1 TARG V(out) VAL=0.9 RISE=1"]),
  "for_netlist.asc": asc([".tran 2m"]),
  "compare_rc.asc": asc([".tran 3m"]),
  "fra_rc.cir": "* FRA of an RC divider (TurboSpice e2e)\nV1 in 0 1\nR1 in a 1k\n@1 a b fstart=1k fend=8k oct=1\nR2 b 0 1k\nC1 b 0 1u\n.fra\n.end\n",
  "hier_tran.asc": readFileSync(join(root, "fixtures/hier_top.asc"), "utf8").replace("!.op", "!.tran 1m"),
  "hier_op.asc": readFileSync(join(root, "fixtures/hier_top.asc"), "utf8"),
  "hier_div.asc": readFileSync(join(root, "fixtures/hier_div.asc"), "utf8"),
  "hier_div.asy": readFileSync(join(root, "fixtures/hier_div.asy"), "utf8"),
};
for (const [name, text] of Object.entries(files)) writeFileSync(join(work, name), text);

// ---------------------------------------------------------------- harness

const server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
await server.listen();
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 });
const pageErrors = [];
page.on("pageerror", (e) => {
  console.error("pageerror:", e.message);
  pageErrors.push(e.message);
});
// Dev-bridge failures show up only as console errors; every one is a bug.
const serverErrors = [];
page.on("response", (r) => {
  if (r.status() >= 500 && r.url().includes("/__tspice/")) {
    console.error("bridge error:", r.status(), r.url());
    serverErrors.push(r.url());
  }
});
// Lezer/CodeMirror misconfiguration shows up only as console warnings.
const consoleWarnings = [];
page.on("console", (m) => {
  if (m.type() === "warning" && /Modifier .* used at start of tag/.test(m.text())) consoleWarnings.push(m.text());
});
let promptAnswer = null;
page.on("dialog", (d) => (promptAnswer !== null ? d.accept(promptAnswer) : d.dismiss()));
await page.addInitScript(() => {
  if (!localStorage.getItem("tspice.settings.v1")) {
    localStorage.setItem(
      "tspice.settings.v1",
      JSON.stringify({ theme: "light", simulator: { command: "", args: [] }, symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: [] }),
    );
  }
});
await page.goto(`http://localhost:${port}/`);
await page.waitForSelector(".ts-app");

const results = [];
const check = (name, ok, detail = "") => {
  results.push({ name, ok, detail });
  console.log(`${ok ? "PASS" : "FAIL"} ${name}${detail ? ` — ${detail}` : ""}`);
};
const shot = async (name, clip) => {
  await page.waitForTimeout(250);
  await page.screenshot({ path: join(out, name), clip });
  console.log("  saved", name);
};
const statusShot = async (name) => {
  const box = await page.locator(".ts-statusbar").boundingBox();
  await shot(name, { x: 0, y: box.y - 40, width: 1440, height: box.height + 40 });
};
const open = async (p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForTimeout(900);
};
const closeAll = async () => {
  await page.evaluate(() => {
    const ws = window.__tspice.workspace;
    for (const d of ws.allDocs()) ws.close(d.id);
  });
  await page.waitForTimeout(200);
};
const focusCanvas = async () => {
  await page.locator("canvas").first().click({ position: { x: 30, y: 30 } });
  await page.keyboard.press("Escape");
};
const status = () => page.locator('[data-testid="sim-status"]').innerText();
const waitStatus = async (re, timeout = 60000) => {
  const t0 = Date.now();
  for (;;) {
    const s = await status().catch(() => "");
    if (re.test(s)) return s;
    if (Date.now() - t0 > timeout) throw new Error(`status never matched ${re}: "${s}"`);
    await page.waitForTimeout(30);
  }
};
const flow = async (name, fn) => {
  if (only && only !== name) return;
  try {
    await closeAll();
    await fn();
  } catch (e) {
    check(name, false, e instanceof Error ? e.message : String(e));
    await page.screenshot({ path: join(out, `fail-${name}.png`) }).catch(() => undefined);
  }
  await page.keyboard.press("Escape").catch(() => undefined);
  await page.keyboard.press("Escape").catch(() => undefined);
};
const docs = () => page.evaluate(() => window.__tspice.workspace.allDocs().map((d) => ({ kind: d.kind, title: d.title(), path: d.path })));

// ---------------------------------------------------------------- flows

await flow("no-analysis", async () => {
  await open(join(work, "no_analysis.asc"));
  await focusCanvas();
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-dialog:has-text('Configure analysis')", { timeout: 10000 });
  await shot("no-analysis-configure.png");
  check("no analysis opens Configure Analysis", true);
  const ok = await page.locator(".ts-dialog .ts-btn.primary").boundingBox();
  await page.locator(".ts-dialog .ts-btn.primary").click();
  await page.waitForTimeout(600);
  // The directive floats under the mouse (still over OK's spot), not at a stale point.
  const ghost = await page.evaluate(() => {
    const d = window.__tspice.workspace.allDocs().find((x) => x.kind === "schematic");
    const c = d.editor.cursorPoint();
    const r = d.canvas.getBoundingClientRect();
    return c && { x: r.left + c.x * d.view.scale + d.view.ox, y: r.top + c.y * d.view.scale + d.view.oy, canvas: { l: r.left, t: r.top, r: r.right, b: r.bottom } };
  });
  const okc = { x: ok.x + ok.width / 2, y: ok.y + ok.height / 2 };
  const overCanvas = ghost && okc.x >= ghost.canvas.l && okc.x < ghost.canvas.r && okc.y >= ghost.canvas.t && okc.y < ghost.canvas.b;
  const target = overCanvas ? okc : ghost && { x: (ghost.canvas.l + ghost.canvas.r) / 2, y: (ghost.canvas.t + ghost.canvas.b) / 2 };
  check("…the analysis directive floats under the mouse right away", !!ghost && Math.hypot(ghost.x - target.x, ghost.y - target.y) < 24, JSON.stringify({ ghost, okc }));
  const banner = await page.locator(".sch-mode-hint").first().innerText();
  check("…and the banner says one click places it and runs", /place it and start the simulation/.test(banner) && !/repeats/.test(banner), banner);
  const mode = await page.evaluate(() => window.__tspice.workspace.allDocs().find((d) => d.kind === "schematic").editor.modeInfo());
  const early = (await docs()).some((d) => d.kind === "waveform");
  check("…then the directive floats for placement, without running yet", mode.kind === "place" && !early, `${mode.kind}, waveform open: ${early}`);
  await shot("no-analysis-placing.png");
  // Placing it starts the run.
  const canvas = page.locator("canvas.sch-canvas").first();
  const box = await canvas.boundingBox();
  await page.mouse.move(box.x + box.width * 0.3, box.y + box.height * 0.8);
  await page.mouse.move(box.x + box.width * 0.3 + 4, box.y + box.height * 0.8 + 4);
  await page.mouse.down();
  await page.mouse.up();
  await page.waitForSelector(".ts-tab:has-text('no_analysis.raw')", { timeout: 60000 });
  const after = await page.evaluate(() => {
    const d = window.__tspice.workspace.allDocs().find((x) => x.kind === "schematic");
    return { mode: d.editor.modeInfo().kind, texts: d.schematic.texts.filter((t) => t.kind === "directive").map((t) => t.text) };
  });
  check("…and placing it runs the simulation", after.mode === "none" && after.texts.some((t) => /^\.tran/.test(t)), JSON.stringify(after));
  await shot("no-analysis-ran.png");
});

await flow("no-analysis-escape", async () => {
  await open(join(work, "no_analysis.asc"));
  await focusCanvas();
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-dialog:has-text('Configure analysis')", { timeout: 10000 });
  await page.locator(".ts-dialog .ts-btn.primary").click();
  await page.waitForTimeout(400);
  await page.keyboard.press("Escape");
  await page.waitForTimeout(1200);
  const open_ = (await docs()).some((d) => d.kind === "waveform");
  check("Escape while placing the analysis cancels the run", !open_);
  const tip = () => page.locator(".ts-toast", { hasText: "place the analysis directive" }).count();
  check("…and its 'click on the sheet' tip goes away", (await tip()) === 0, `${await tip()} tips`);
  // A retry doesn't stack a second tip.
  await focusCanvas();
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-dialog:has-text('Configure analysis')", { timeout: 10000 });
  await page.locator(".ts-dialog .ts-btn.primary").click();
  await page.waitForTimeout(400);
  check("…a retry shows the tip once", (await tip()) === 1, `${await tip()} tips`);
  // Run while it floats: the prompt is about running, not about a new directive.
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-dialog:has-text('Unplaced SPICE directive')", { timeout: 5000 });
  const ask = await page.locator(".ts-dialog").innerText();
  check("…Run while it floats asks to place it and run", /Place it and run/.test(ask) && !/starting a new one/.test(ask), ask.replace(/\n+/g, " | "));
  await shot("pending-directive-run.png");
  await page.locator(".ts-dialog .ts-btn", { hasText: "Keep placing it" }).click();
  await page.keyboard.press("Escape");
  await page.waitForTimeout(300);
});

await flow("wide-open", async () => {
  await open(join(work, "wide.asc"));
  const fit = await page.evaluate(() => {
    const d = window.__tspice.workspace.allDocs().find((x) => x.kind === "schematic");
    const b = d.scene().bounds;
    const s = d.zoomScale();
    return { s, vp: d.viewportSize(), l: b.x0 * s + d.view.ox, r: b.x1 * s + d.view.ox, t: b.y0 * s + d.view.oy, b: b.y1 * s + d.view.oy };
  });
  check("a wide schematic opens with the whole drawing in view", fit.l >= 0 && fit.t >= 0 && fit.r <= fit.vp.w + 0.5 && fit.b <= fit.vp.h + 0.5, JSON.stringify(fit));
  await shot("wide-open.png");
});

await flow("load-names", async () => {
  await open(join(work, "load_names.asc"));
  await focusCanvas();
  await page.keyboard.press("Alt+R");
  await waitStatus(/Done/, 60000);
  await page.evaluate(async () => (await import("/src/app/layout/panelLayout.ts")).showBottomTab("op"));
  await page.waitForTimeout(400);
  const names = await page.locator(".op-table td.mono").allInnerTexts();
  check("a part named Load is I(Load) in the Operating Point pane, as in LTspice", names.includes("I(Load)") && !names.some((n) => n.includes("§")), names.join(" "));
  // Hovering the part reads its current in the status bar under the same name.
  const at = await page.evaluate(() => {
    const d = window.__tspice.workspace.allDocs().find((x) => x.kind === "schematic");
    const g = d.scene().symbols.find((s) => s.inst.attrs.some(([k, v]) => k === "InstName" && v === "Load"));
    const r = d.canvas.getBoundingClientRect();
    const s = d.zoomScale();
    return { x: r.left + ((g.body.x0 + g.body.x1) / 2) * s + d.view.ox, y: r.top + ((g.body.y0 + g.body.y1) / 2) * s + d.view.oy };
  });
  await page.mouse.move(at.x, at.y);
  await page.mouse.move(at.x + 1, at.y + 1);
  await page.waitForTimeout(300);
  const bar = await page.locator(".ts-statusbar").innerText();
  check("…and hovering it shows I(Load) in the status bar", /I\(Load\) =/.test(bar) && !bar.includes("§"), bar.replace(/\n+/g, " | "));
  await statusShot("load-hover.png");
});

await flow("pending-directive", async () => {
  await open(join(work, "no_analysis.asc"));
  await focusCanvas();
  const canvas = page.locator("canvas.sch-canvas").first();
  const box = await canvas.boundingBox();
  await page.mouse.move(box.x + box.width * 0.25, box.y + box.height * 0.75);
  await page.keyboard.press(".");
  await page.waitForSelector(".ts-dialog textarea, .ts-dialog .cm-content", { timeout: 10000 });
  await page.keyboard.type(".lib mine.sub");
  await page.keyboard.press("Enter");
  await page.waitForTimeout(300);
  await page.mouse.move(box.x + box.width * 0.25 + 8, box.y + box.height * 0.75 + 8);
  const placing = await page.evaluate(() => window.__tspice.workspace.activeDoc().editor.pendingText());
  check("a directive floats after the dialog", placing?.text === ".lib mine.sub", JSON.stringify(placing));
  // Typing the directive key again asks instead of dropping it.
  await page.keyboard.press(".");
  await page.waitForSelector(".ts-dialog:has-text('Unplaced SPICE directive')", { timeout: 5000 });
  await shot("pending-directive-ask.png");
  await page.locator(".ts-dialog .ts-btn.primary").click();
  await page.waitForSelector(".ts-dialog textarea, .ts-dialog .cm-content", { timeout: 5000 });
  await page.keyboard.press("Escape");
  await page.waitForTimeout(300);
  const texts = await page.evaluate(() => window.__tspice.workspace.activeDoc().schematic.texts.map((t) => t.text));
  check("…and Place it here keeps it on the sheet", texts.includes(".lib mine.sub"), JSON.stringify(texts));
});

await flow("two-analyses", async () => {
  await open(join(work, "two_analyses.asc"));
  await focusCanvas();
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-dialog:has-text('Choose the analysis to run')", { timeout: 10000 });
  const items = await page.locator(".an-choose-item").count();
  check("two analyses show the picker", items === 2, `${items} items`);
  await page.locator(".an-choose-item").nth(1).click();
  await shot("choose-analysis.png");
  await page.locator(".ts-dialog .ts-btn.primary").click();
  await page.waitForSelector(".ts-tab:has-text('two_analyses.raw')", { timeout: 60000 });
  const analysis = await page.evaluate(() => window.__tspice.workspace.allDocs().find((d) => d.kind === "waveform").ds.analysis);
  check("…and the chosen analysis runs", analysis === "ac", analysis);
  // the document's directives are unchanged
  const text = await page.evaluate(() => window.__tspice.workspace.allDocs().find((d) => d.kind === "schematic").schematic.texts.map((t) => t.text).join("|"));
  check("…without editing the other analyses", text.includes("!") === false && text.includes(".tran 3m") && !text.includes(";.tran"), text);
  // Run again: the last choice is preselected.
  await focusCanvas();
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-dialog:has-text('Choose the analysis to run')");
  const sel = await page.locator(".an-choose-item.active").innerText();
  check("…the choice is remembered", sel.includes(".ac"), sel);
  // Make active: comment out the other one.
  await page.locator(".ts-dialog .ts-check input").check();
  await page.locator(".ts-dialog .ts-btn.primary").click();
  await page.waitForTimeout(1500);
  const after = await page.evaluate(() => window.__tspice.workspace.allDocs().find((d) => d.kind === "schematic").schematic.texts.map((t) => t.text).join("|"));
  check("Make active comments out the others", after.includes(";.tran 3m") && after.includes(".ac dec 20"), after);
});

await flow("stop", async () => {
  await open(join(work, "long.asc"));
  await focusCanvas();
  await page.keyboard.press("Alt+R");
  const s1 = await waitStatus(/step \d\/4/, 60000);
  await page.waitForTimeout(400);
  await statusShot("status-running.png");
  check("status shows t, step i/N and elapsed time", /t = .*s \/ .*s · step \d\/4 · \d+\.\d s/.test(await status()), s1);
  // Run while running pauses.
  await page.keyboard.press("Alt+R");
  await waitStatus(/Paused/, 10000);
  // A progress update already in flight can land just after "Paused" shows.
  await page.waitForTimeout(300);
  const p1 = await status();
  await page.waitForTimeout(600);
  const p2 = await status();
  await statusShot("status-paused.png");
  check("Run while running pauses (progress frozen)", p1.replace(/\d+\.\d s/, "") === p2.replace(/\d+\.\d s/, ""), `${p1} | ${p2}`);
  await page.keyboard.press("Alt+R");
  await waitStatus(/Simulating/, 10000);
  // Stop soon after resuming: the whole run takes only a few seconds now, so
  // waiting for a progress mark risks finishing first (and a missing progress
  // bar made getAttribute wait out its own timeout).
  await page.waitForTimeout(300);
  await page.keyboard.press("Alt+S");
  const st = await waitStatus(/Stopped at/, 30000);
  await page.waitForSelector(".ts-tab:has-text('long.raw')", { timeout: 30000 });
  await page.waitForTimeout(800);
  await statusShot("status-stopped.png");
  await shot("stopped-plot.png");
  check("Stop shows a neutral 'Stopped at t='", /Stopped at t = /.test(st), st);
  const probs = await page.evaluate(() => window.__tspice.workspace.allDocs().find((d) => d.kind === "schematic").diagnostics.problems().filter((p) => p.kind === "simulation" && p.severity === "error").length);
  check("…with no Problems entry", probs === 0, `${probs}`);
  const errToast = await page.locator(".ts-toast.error").count();
  check("…and no red toast", errToast === 0, `${errToast}`);
  const pts = await page.evaluate(() => window.__tspice.workspace.allDocs().find((d) => d.kind === "waveform").ds.runs.reduce((n, r) => n + r.points, 0));
  check("…and the plot has the data up to the stop", pts > 100, `${pts} points`);
});

await flow("broken-k", async () => {
  await open(join(work, "broken_k.asc"));
  await focusCanvas();
  await page.keyboard.press("Alt+R");
  await waitStatus(/failed/i, 60000);
  await page.waitForTimeout(500);
  const row = page.locator(".sch-prob-row", { hasText: "K3" }).first();
  await row.waitFor({ timeout: 5000 });
  const before = await page.evaluate(() => ({ ...window.__tspice.workspace.activeDoc().view }));
  await row.click();
  await page.waitForTimeout(900);
  const after = await page.evaluate(() => ({ ...window.__tspice.workspace.activeDoc().view }));
  const msg = await row.innerText();
  check("broken K: Problems row names K3 without 'setup error'", /K3/.test(msg) && !/setup error/i.test(msg), msg);
  check("…and clicking it zooms to the element", before.scale !== after.scale || before.ox !== after.ox || before.oy !== after.oy, JSON.stringify({ before, after }));
  await shot("broken-k.png");
});

await flow("typo", async () => {
  await open(join(work, "typo.cir"));
  await page.locator(".cm-content").click();
  await page.keyboard.press("Alt+R");
  await waitStatus(/failed/i, 60000);
  await page.waitForTimeout(500);
  const marks = await page.locator(".cm-editor .ts-lint-line.error").count();
  check("a .cir typo shows a lint marker", marks >= 1, `${marks} marked lines`);
  const line = await page.evaluate(() => {
    const d = window.__tspice.workspace.activeDoc();
    return d.view.state.doc.lineAt(d.view.state.selection.main.head).number;
  });
  check("…and the cursor moves to the first error", line === 5, `line ${line}`);
  await page.keyboard.press("Control+Home");
  await page.keyboard.press("F8");
  const line2 = await page.evaluate(() => {
    const d = window.__tspice.workspace.activeDoc();
    return d.view.state.doc.lineAt(d.view.state.selection.main.head).number;
  });
  check("…F8 goes to the next problem", line2 === 5, `line ${line2}`);
  await shot("netlist-lint.png");
});

await flow("edit-as-netlist", async () => {
  await open(join(work, "for_netlist.asc"));
  await focusCanvas();
  // View › SPICE Netlist
  await page.evaluate(async () => {
    const { executeCommand } = await import("/src/commands/registry.ts");
    executeCommand("view.netlist");
  });
  await page.waitForSelector('[data-testid="generated-bar"]', { timeout: 10000 });
  await shot("generated-netlist.png");
  const target = join(work, "edited.cir");
  promptAnswer = target;
  await page.locator('[data-testid="generated-bar"] button', { hasText: "Edit as Netlist" }).click();
  await page.waitForTimeout(1500);
  promptAnswer = null;
  const ds = await docs();
  check("Edit as Netlist writes and opens an editable .cir", existsSync(target) && ds.some((d) => d.path === target && d.kind === "netlist"), JSON.stringify(ds));
  await page.locator(".cm-content").click();
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-tab:has-text('edited.raw')", { timeout: 60000 });
  check("…and it runs", true);
});

await flow("stepped-meas", async () => {
  await open(join(work, "stepped_meas.asc"));
  await focusCanvas();
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-tab:has-text('stepped_meas.raw')", { timeout: 60000 });
  await page.waitForTimeout(500);
  const toast = await page.locator(".ts-toast.success", { hasText: "stepped_meas" }).first().innerText().catch(() => "");
  check("success toast summarises .meas", /vmax: 4 steps/.test(toast), toast);
  await page.evaluate(async () => {
    const { showBottomTab } = await import("/src/app/layout/panelLayout.ts");
    showBottomTab("measurements");
  });
  await page.waitForSelector('[data-testid="meas-tab"]');
  await shot("measurements.png");
  await page.locator('[data-testid="meas-tab"] button', { hasText: "Plot vs step" }).click();
  await page.waitForTimeout(800);
  const w = await page.evaluate(() => {
    const d = window.__tspice.workspace.activeDoc();
    return d.kind === "waveform" ? { vars: d.ds.variables.map((v) => v.name), x: [...d.ds.runs[0].re[0]], y: [...d.ds.runs[0].re[1]] } : null;
  });
  check("the stepped .meas plot opens", !!w && w.vars[0] === "r" && w.x.join() === "500,1000,2000,4000", JSON.stringify(w));
  await shot("meas-plot.png");
});

await flow("hier-probe", async () => {
  await open(join(work, "hier_tran.asc"));
  await focusCanvas();
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-tab:has-text('hier_tran.raw')", { timeout: 60000 });
  await page.waitForTimeout(500);
  await page.evaluate(() => window.__tspice.workspace.allDocs().find((d) => d.kind === "schematic").probe("I(x1:R1)"));
  await page.waitForTimeout(400);
  const t = await page.locator(".ts-toast.warn", { hasText: "x1:R1" }).first();
  const txt = await t.innerText().catch(() => "");
  check("probing a subcircuit node offers to save subcircuit signals", /Save them and re-run/.test(txt), txt);
  await shot("hier-probe-offer.png");
  await t.locator("button", { hasText: "Save them and re-run" }).click();
  await waitStatus(/run 2/, 60000);
  await page.waitForTimeout(1000);
  const vars = await page.evaluate(() => window.__tspice.workspace.allDocs().find((d) => d.kind === "waveform").ds.variables.map((v) => v.name.toLowerCase()));
  check("…and the re-run has the subcircuit signals", vars.some((v) => v.startsWith("i(") && v.includes("x1:r1")), vars.join(" "));
});

await flow("tile-fit", async () => {
  await open(join(work, "compare_rc.asc"));
  await focusCanvas();
  // Zoom far in first: the run must still frame the drawing in its new tile.
  await page.evaluate(() => window.__tspice.workspace.allDocs().find((d) => d.kind === "schematic").zoomBy(3));
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-tab:has-text('compare_rc.raw')", { timeout: 60000 });
  await page.waitForTimeout(800);
  const fit = await page.evaluate(() => {
    const d = window.__tspice.workspace.allDocs().find((x) => x.kind === "schematic");
    const b = d.scene().bounds;
    const s = d.zoomScale();
    const tl = { x: b.x0 * s + d.view.ox, y: b.y0 * s + d.view.oy };
    const br = { x: b.x1 * s + d.view.ox, y: b.y1 * s + d.view.oy };
    return { s, vp: d.viewportSize(), tl, br };
  });
  const inside = fit.tl.x >= 0 && fit.tl.y >= 0 && fit.br.x <= fit.vp.w && fit.br.y <= fit.vp.h;
  const fills = (fit.br.y - fit.tl.y) / fit.vp.h > 0.7 || (fit.br.x - fit.tl.x) / fit.vp.w > 0.7;
  check("after the run tiles the window, the schematic is fitted to its tile", inside && fills, JSON.stringify(fit));
  const bottomOpen = await page.evaluate(async () => (await import("/src/app/layout/panelLayout.ts")).panelLayout.get().bottom.open);
  check("…the bottom panel makes way for the two tiles", !bottomOpen);
  check("…so the drawing is readable (LTspice-like zoom, not a speck)", fit.s >= 0.7, `scale ${fit.s.toFixed(2)}, tile ${fit.vp.w}x${fit.vp.h}`);
  await shot("tile-fit.png");
  // A new sheet in the short tile opens at a usable zoom.
  await page.evaluate(async () => {
    const { executeCommand } = await import("/src/commands/registry.ts");
    executeCommand("file.new");
  });
  await page.waitForTimeout(800);
  const s = await page.evaluate(() => window.__tspice.workspace.activeDoc().zoomScale());
  check("…and a new sheet in that tile isn't zoomed out to a speck", s >= 0.8, `scale ${s.toFixed(2)}`);
});

await flow("hier-op-names", async () => {
  await open(join(work, "hier_op.asc"));
  await focusCanvas();
  await page.keyboard.press("Alt+R");
  await waitStatus(/Done/, 60000);
  await page.evaluate(async () => (await import("/src/app/layout/panelLayout.ts")).showBottomTab("op"));
  await page.waitForTimeout(400);
  const names = await page.locator(".op-table td.mono").allInnerTexts();
  check("the Operating Point pane shows Ix(x1:in), with no § markers", names.some((n) => n === "Ix(x1:in)") && !names.some((n) => n.includes("§")), names.join(" "));
  await shot("hier-op-names.png");
  // The generated netlist explains X§X1 and folds the ;§pnba comment into a chip.
  await page.evaluate(async () => {
    const { executeCommand } = await import("/src/commands/registry.ts");
    executeCommand("view.netlist");
  });
  await page.waitForSelector('[data-testid="generated-bar"]', { timeout: 10000 });
  await page.waitForTimeout(300);
  const sect = await page.locator(".cm-section-sign").count();
  check("…the netlist view marks the § of X§X1 with an explanation", sect >= 1, `${sect} marks`);
  const loc = await page.locator(".pp-field", { hasText: "Location" }).innerText().catch(() => "");
  check("…and its Properties give the written .net", loc.includes("hier_op.net"), loc);
  check("…and highlighting it logs no Lezer tag warnings", consoleWarnings.length === 0, consoleWarnings.slice(0, 2).join(" "));
});

await flow("settings", async () => {
  await page.evaluate(async () => {
    const { executeCommand } = await import("/src/commands/registry.ts");
    executeCommand("sim.settings");
  });
  await page.waitForSelector('[data-testid="simulation-pane"]');
  await page.locator('[data-testid="simulation-pane"] select[aria-label="Integration method"]').selectOption("gear");
  await page.locator('[data-testid="simulation-pane"] input[aria-label="Reltol"]').fill("1e-4");
  await page.waitForTimeout(200);
  const box = await page.locator(".ts-dialog").boundingBox();
  await shot("settings-simulation.png", box);
  const preview = (await page.locator('[data-testid="simulation-pane"]').getAttribute("data-options")) ?? "";
  check("Simulation settings produce default options", preview.includes("method=gear") && preview.includes("reltol=1e-4"), preview);
  await page.locator(".ts-dialog-footer button", { hasText: "Reset Simulator" }).click();
  await page.keyboard.press("Escape");
});

const LTSPICE = process.env.TSPICE_LTSPICE_RUN ?? join(root, "../../../../re/scripts/ltspice-run");
const haveLtspice = existsSync(LTSPICE) && existsSync(join(dirname(LTSPICE), "../runtime"));
const useLtspice = (on) =>
  page.evaluate(
    async ([cmd, on]) => {
      const { updateSettings, settings } = await import("/src/settings/settings.ts");
      updateSettings({ simulator: { ...settings.get().simulator, command: on ? cmd : "", args: [] } });
    },
    [LTSPICE, on],
  );

await flow("fra", async () => {
  await useLtspice(haveLtspice);
  await open(join(work, "fra_rc.cir"));
  await page.locator(".cm-content").click();
  // Configure Analysis on the .fra line: the FRA tab.
  await page.evaluate(async () => {
    const { configureAnalysisDialog } = await import("/src/schematic/AnalysisDialog.tsx");
    void configureAnalysisDialog(".fra Tstop=10m uic", { sources: ["V1"], nets: ["a", "b"] });
  });
  await page.waitForSelector(".ts-dialog:has-text('Configure analysis')");
  const tab = await page.locator(".an-tab.active").innerText();
  check("Configure Analysis opens .fra on its FRA tab", tab === "FRA", tab);
  await page.locator(".ts-dialog input[aria-label='Save state']").check();
  const line = await page.locator(".an-directive-input").inputValue();
  check("…and its fields edit the line", line === ".fra Tstop=10m uic savestate", line);
  await shot("configure-fra.png", await page.locator(".ts-dialog").boundingBox());
  await page.keyboard.press("Escape");
  await page.locator(".cm-content").click();
  await page.keyboard.press("Alt+R");
  const toast = page.locator(".ts-toast", { hasText: ".fra" }).first();
  // The built-in engine has learned .fra since this flow was written: then it just runs.
  const ran = page.locator(".ts-tab:has-text('fra_rc.raw')").first();
  await Promise.race([toast.waitFor({ timeout: 60000 }), ran.waitFor({ timeout: 60000 })]);
  if (await ran.isVisible()) {
    check(".fra runs in the built-in engine", /Done/.test(await status()), await status());
    return;
  }
  const txt = await toast.innerText();
  check(".fra explains the built-in engine can't run it and offers LTspice", /doesn't run \.fra/.test(txt) && /(Run with LTspice|Set up LTspice)/.test(txt), txt);
  await shot("fra-offer.png");
  if (!haveLtspice) return check("…LTspice run skipped (no oracle here)", true);
  await toast.locator("button", { hasText: "Run with LTspice" }).click();
  await page.waitForSelector(".ts-tab:has-text('fra_rc.fra_1.raw')", { timeout: 120000 });
  const bode = await page.evaluate(() => {
    const d = window.__tspice.workspace.allDocs().find((x) => x.kind === "waveform" && /fra_1/.test(x.title()));
    return d ? { complex: d.ds.complex, vars: d.ds.variables.map((v) => v.name) } : null;
  });
  check("…and LTspice's FRA Bode data opens", !!bode && bode.complex, JSON.stringify(bode));
  await shot("fra-bode.png");
});

await flow("compare", async () => {
  if (!haveLtspice) return check("compare skipped (no LTspice oracle here)", true);
  await useLtspice(true);
  const p = join(work, "compare_rc.asc");
  await open(p);
  await focusCanvas();
  await page.evaluate(async () => {
    const { executeCommand } = await import("/src/commands/registry.ts");
    executeCommand("sim.compare");
  });
  await page.waitForSelector('[data-testid="compare-tab"]', { timeout: 180000 });
  await page.waitForTimeout(600);
  const rows = await page.locator('[data-testid="compare-tab"] tbody tr').count();
  const w = await page.evaluate(() => {
    const d = window.__tspice.workspace.allDocs().find((x) => x.kind === "waveform");
    return { traces: d.state.panes.flatMap((p) => p.traces.map((t) => t.name)) };
  });
  check("Compare with LTspice lists differences", rows >= 3, `${rows} rows`);
  check("…and overlays LTspice's traces", w.traces.some((t) => t.endsWith("[LTspice]")), w.traces.join(", "));
  const rel = await page.locator('[data-testid="compare-tab"] tbody tr').first().locator("td").nth(2).innerText();
  check("…which agree closely on an RC", parseFloat(rel) < 1, rel);
  check("…with LTspice's outputs in ltspice-compare/ and ours kept", existsSync(join(work, "ltspice-compare/compare_rc.raw")) && existsSync(join(work, "compare_rc.raw")) && !existsSync(join(work, "compare_rc.tspice-stash")));
  await shot("compare.png");
  await useLtspice(false);
});

// ---------------------------------------------------------------- done

await browser.close();
await server.close();
check("no dev-bridge request failed (HTTP 5xx)", serverErrors.length === 0, serverErrors.slice(0, 3).join(" "));
const failed = results.filter((r) => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} checks passed${pageErrors.length ? `, ${pageErrors.length} page errors` : ""}`);
process.exit(failed.length || pageErrors.length ? 1 : 0);
