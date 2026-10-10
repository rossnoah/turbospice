#!/usr/bin/env node
/**
 * End-to-end checks of the browser build (`--mode web`: the engine as
 * WebAssembly in Web Workers, files in IndexedDB). Builds nothing: run
 * `pnpm build:wasm` first. Screenshots go to docs/screenshots/web/.
 *
 *   node scripts/e2e-web.mjs
 *   PORT=1434 node scripts/e2e-web.mjs
 *
 * Every circuit here is our own, written by this script.
 */
import { mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const out = join(root, "docs/screenshots/web");
mkdirSync(out, { recursive: true });
const port = Number(process.env.PORT ?? 1434);
const HOME = "/home/user";

const RC = `Version 4
SHEET 1 880 680
WIRE 64 112 144 112
WIRE 64 144 64 112
WIRE 224 112 320 112
FLAG 64 224 0
FLAG 320 176 0
FLAG 320 112 out
SYMBOL voltage 64 128 R0
SYMATTR InstName V1
SYMATTR Value PULSE(0 1 0 1u 1u 0.5m 1m)
SYMBOL res 240 96 R90
WINDOW 0 0 56 VBottom 2
WINDOW 3 32 56 VTop 2
SYMATTR InstName R1
SYMATTR Value 1k
SYMBOL cap 304 112 R0
SYMATTR InstName C1
SYMATTR Value 100n
TEXT 40 32 Left 2 ;RC low-pass (TurboSpice web e2e)
TEXT 40 288 Left 2 !.tran 3m
`;

function ladder(n) {
  let s = "* RC ladder (TurboSpice web e2e)\nV1 in 0 PULSE(0 1 0 1u 1u 0.5m 1m)\n";
  for (let i = 0; i < n; i++) s += `R${i} ${i ? `n${i}` : "in"} n${i + 1} 10\nC${i} n${i + 1} 0 1n\n`;
  return s + `.tran 0 40m 0 0.5u\n.save V(n${n})\n.end\n`;
}

const server = await createServer({ root, mode: "web", configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
await server.listen();
const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2, acceptDownloads: true });
const page = await context.newPage();
const pageErrors = [];
page.on("pageerror", (e) => {
  console.error("pageerror:", e.message);
  pageErrors.push(e.message);
});
const downloads = [];
page.on("download", (d) => downloads.push(d.suggestedFilename()));
page.on("console", (m) => {
  if (m.type() === "error") console.error("console:", m.text());
});
await page.addInitScript(() => {
  if (!localStorage.getItem("tspice.settings.v1"))
    localStorage.setItem("tspice.settings.v1", JSON.stringify({ theme: "light", symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: [] }));
});

const results = [];
const check = (name, ok, detail = "") => {
  results.push({ name, ok });
  console.log(`${ok ? "PASS" : "FAIL"} ${name}${detail ? ` — ${detail}` : ""}`);
};
const shot = async (name) => {
  await page.waitForTimeout(250);
  await page.screenshot({ path: join(out, name) });
  console.log("  saved", name);
};
const load = async () => {
  await page.goto(`http://localhost:${port}/`);
  await page.waitForSelector(".ts-app");
};
/** The page's bridge (Vite serves the source modules in dev). */
const bridgeCall = (fn, ...args) =>
  page.evaluate(
    async ([src, a]) => {
      const { bridge } = await import("/src/bridge/index.ts");
      return new Function("bridge", "args", `return (${src})(bridge, ...args)`)(bridge, a);
    },
    [fn.toString(), args],
  );
const writeText = (path, text) => bridgeCall((b, p, t) => b.writeFile(p, new TextEncoder().encode(t)), path, text);
const exists = (path) => bridgeCall((b, p) => b.fileExists(p), path);
const open = async (p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForTimeout(900);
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
  try {
    await fn();
  } catch (e) {
    check(name, false, e instanceof Error ? e.message : String(e));
    await page.screenshot({ path: join(out, `fail-${name}.png`) }).catch(() => undefined);
  }
  await page.keyboard.press("Escape").catch(() => undefined);
};
const closeAll = () =>
  page.evaluate(() => {
    const ws = window.__tspice.workspace;
    for (const d of ws.allDocs()) ws.close(d.id);
  });

await load();

await flow("engine", async () => {
  check("page is cross-origin isolated (Stop/Pause keep results)", await page.evaluate(() => crossOriginIsolated));
  const sch = await bridgeCall((b) => b.engine("schematic_parse", { text: "Version 4\nSHEET 1 880 680\n" }));
  check("engine answers in the page", !!sch && typeof sch === "object");
  const kind = await bridgeCall((b) => b.kind);
  check("web bridge is active", kind === "web", kind);
});

await flow("simulate", async () => {
  await writeText(`${HOME}/rc.asc`, RC);
  await open(`${HOME}/rc.asc`);
  await focusCanvas();
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-tab:has-text('rc.raw')", { timeout: 60000 });
  await page.waitForTimeout(800);
  await shot("rc-simulated.png");
  check("schematic simulates and its waveform opens", true);
  check("results are written to the in-browser file system", (await exists(`${HOME}/rc.raw`)) && (await exists(`${HOME}/rc.net`)));
});

await flow("stop-pause", async () => {
  await closeAll();
  await writeText(`${HOME}/ladder.cir`, ladder(200));
  await open(`${HOME}/ladder.cir`);
  await page.locator(".cm-content").first().click();
  await page.keyboard.press("Alt+R");
  await waitStatus(/t = /, 60000);
  await page.keyboard.press("Alt+R");
  await waitStatus(/Paused/, 10000);
  await page.waitForTimeout(300);
  const p1 = await status();
  await page.waitForTimeout(700);
  const p2 = await status();
  check("Pause freezes the run", p1.replace(/\d+\.\d s/, "") === p2.replace(/\d+\.\d s/, ""), `${p1} | ${p2}`);
  await page.keyboard.press("Alt+R");
  await waitStatus(/Simulating|t = /, 10000);
  await page.waitForTimeout(300);
  await page.keyboard.press("Alt+S");
  const st = await waitStatus(/Stopped at/, 30000);
  await page.waitForSelector(".ts-tab:has-text('ladder.raw')", { timeout: 30000 });
  await shot("stopped.png");
  check("Stop keeps the results so far", /Stopped at t = /.test(st), st);
});

await flow("file-dialog", async () => {
  const pending = bridgeCall((b) => b.openDialog({ title: "Open", filters: [{ name: "Schematics", extensions: ["asc"] }] }));
  await page.waitForSelector(".ts-webfile .ts-webfile-row", { timeout: 10000 });
  await shot("open-dialog.png");
  const names = await page.locator(".ts-webfile .ts-webfile-name").allInnerTexts();
  check("Open dialog lists the user's files (filtered)", names.includes("rc.asc") && !names.includes("rc.raw"), names.join(", "));
  await page.locator(".ts-webfile .ts-webfile-row", { hasText: "rc.asc" }).dblclick();
  const picked = await pending;
  check("double-click opens a file", JSON.stringify(picked) === JSON.stringify([`${HOME}/rc.asc`]), JSON.stringify(picked));
});

await flow("persistence", async () => {
  await load();
  check("files survive a reload (IndexedDB)", (await exists(`${HOME}/rc.asc`)) && (await exists(`${HOME}/rc.raw`)));
  const ds = await bridgeCall(async (b) => {
    const d = await b.openWaveform("/home/user/rc.raw");
    return { vars: d.variables.length, runs: d.runs.length };
  });
  check("a saved waveform reopens after a reload", ds.vars > 2 && ds.runs === 1, JSON.stringify(ds));
});

await flow("page", async () => {
  check("desktop-only commands are hidden (AI Assistant)", (await page.locator(".rb-root button:has-text('AI Assistant')").count()) === 0);
  await closeAll();
  await page.evaluate(() => {
    const dt = new DataTransfer();
    dt.items.add(new File(["* dropped (TurboSpice web e2e)\nV1 a 0 1\nR1 a 0 1k\n.op\n.end\n"], "dropped.cir"));
    document.body.dispatchEvent(new DragEvent("dragover", { dataTransfer: dt, bubbles: true, cancelable: true }));
    document.body.dispatchEvent(new DragEvent("drop", { dataTransfer: dt, bubbles: true, cancelable: true }));
  });
  await page.waitForSelector(".ts-tab:has-text('dropped.cir')", { timeout: 10000 });
  check("a file dropped on the page is copied in and opens", await exists(`${HOME}/dropped.cir`));
  await page.locator(".cm-content").first().click();
  await page.keyboard.type("* edit\n");
  let asked = null;
  page.once("dialog", async (d) => {
    asked = d.type();
    await d.dismiss();
  });
  await page.reload({ timeout: 3000 }).catch(() => undefined);
  await page.waitForTimeout(300);
  check("leaving with unsaved changes asks first", asked === "beforeunload", String(asked));
  await closeAll().catch(() => undefined);
});

await flow("downloads", async () => {
  await open(`${HOME}/rc.asc`);
  const pending = page.evaluate(() => window.__tspice.executeCommand("sch.exportPng"));
  await page.waitForSelector(".ts-webfile input[aria-label='File name']");
  check("exports start with Also download ticked", await page.locator(".ts-webfile .ts-webfile-dl input").isChecked());
  await page.locator(".ts-webfile button.primary").click();
  await pending;
  await page.waitForTimeout(1500);
  check("an exported image downloads", downloads.includes("rc.png"), downloads.join(", "));
  const saving = page.evaluate(() => window.__tspice.executeCommand("file.saveAs"));
  await page.waitForSelector(".ts-webfile input[aria-label='File name']");
  await page.locator(".ts-webfile input[aria-label='File name']").fill("rc-copy.asc");
  const cb = page.locator(".ts-webfile .ts-webfile-dl input");
  if (!(await cb.isChecked())) await cb.check();
  await page.locator(".ts-webfile button.primary").click();
  await saving;
  await page.waitForTimeout(1500);
  check("Save As with Also download downloads the schematic", downloads.includes("rc-copy.asc"), downloads.join(", "));
});

await flow("example", async () => {
  await page.evaluate(() => window.__tspice.executeCommand?.("help.examples"));
  check("no page errors", pageErrors.length === 0, pageErrors.join(" | "));
});

await browser.close();
await server.close();
const failed = results.filter((r) => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} passed`);
process.exit(failed.length ? 1 : 0);
