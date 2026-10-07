#!/usr/bin/env node
/**
 * Screenshots of the component editors, the Properties and Components
 * panels, part-number search and the Source dialog (browser dev mode,
 * real dev-server bridge). Saved to docs/screenshots/components/.
 *
 *   node scripts/components-screenshots.mjs [name]
 *
 * The "place" step is an end-to-end check (no screenshot): it places
 * 2N3904 from the part browser and asserts the new part's attributes.
 *
 * Uses only our own fixture circuits and symbols (written to a temp folder).
 */
import { copyFileSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const out = join(root, "docs/screenshots/components");
mkdirSync(out, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-comp-shots-"));
copyFileSync(join(root, "fixtures", "demo_rc.asc"), join(work, "demo_rc.asc"));

// A ferrite bead symbol of our own (BLOCK with the special prefix).
writeFileSync(
  join(work, "FerriteBead.asy"),
  [
    "Version 4",
    "SymbolType BLOCK",
    "LINE Normal 0 -32 0 -12",
    "LINE Normal 0 12 0 32",
    "RECTANGLE Normal -8 -12 8 12",
    "LINE Normal -12 -16 12 16",
    "WINDOW 0 16 -16 Left 2",
    "WINDOW 3 16 16 Left 2",
    "SYMATTR Prefix L_Ferrite_Bead",
    "SYMATTR Description A ferrite bead",
    "PIN 0 -32 NONE 8",
    "PINATTR PinName 1",
    "PINATTR SpiceOrder 1",
    "PIN 0 32 NONE 8",
    "PINATTR PinName 2",
    "PINATTR SpiceOrder 2",
    "",
  ].join("\n"),
);
// Our own stand-in for the UniversalOpAmp2 model file (only the interface).
writeFileSync(
  join(work, "UniversalOpAmp2.lib"),
  [
    "* Interface-only stand-in for the screenshots",
    ".subckt level1 1 2 3 4 5 params: Avol=1Meg GBW=10Meg Vos=0",
    ".ends",
    "* Level 2: slew limit, current limit and noise",
    ".subckt level2 1 2 3 4 5 params: Avol=1Meg ; open-loop gain",
    "+ GBW=10Meg ; gain-bandwidth product",
    "+ Slew=10Meg ; slew rate (V/s)",
    "+ Ilimit=25m ; output current limit",
    "+ Rail=0 ; output swing to the rails",
    "+ Vos=0 ; input offset",
    "+ En=0 Enk=0 In=0 Ink=0",
    "+ Rin=500Meg ; input resistance",
    ".ends",
    ".subckt level3a 1 2 3 4 5 params: Avol=1Meg GBW=10Meg",
    ".ends",
    "",
  ].join("\n"),
);
writeFileSync(
  join(work, "vendor.lib"),
  [
    "* A made-up vendor library",
    ".subckt MYFET D G S params: Rdson=10m ; on resistance",
    "M1 D G S S NCH",
    ".model NCH VDMOS(Vto=2 Kp=10 Rd={Rdson})",
    ".ends",
    ".model QV NPN(Bf=50)",
    "",
  ].join("\n"),
);
writeFileSync(
  join(work, "comp_demo.asc"),
  [
    "Version 4",
    "SHEET 1 1200 800",
    "SYMBOL res 64 64 R0",
    "SYMATTR InstName R1",
    "SYMATTR Value 1M",
    "SYMBOL npn 224 64 R0",
    "SYMATTR InstName Q1",
    "SYMATTR Value 2N3904",
    "SYMBOL diode 400 64 R0",
    "SYMATTR InstName D1",
    "SYMATTR Value 1N4148",
    "SYMBOL OpAmps\\\\UniversalOpAmp2 576 112 R0",
    "SYMATTR InstName U1",
    "SYMATTR SpiceLine Ilimit=50m Rail=0 Vos=0",
    "SYMBOL FerriteBead 848 112 R0",
    "SYMATTR InstName FB1",
    "SYMATTR Value 600n",
    "SYMATTR SpiceLine Ipk=2 Rser=0.05 Rpar=600 Cpar=1p",
    "SYMBOL voltage 64 336 R0",
    "SYMATTR InstName V1",
    "SYMATTR Value PWL REPEAT FOR 3 (0 0 1m 1 2m 0) ENDREPEAT",
    "SYMBOL current 240 336 R0",
    "SYMATTR InstName I1",
    "SYMATTR Value TABLE(0 0 1 1m 2 1.5m 5 2m)",
    "SYMBOL ind 416 320 R0",
    "SYMATTR InstName L1",
    "SYMATTR Value 10µ",
    "SYMBOL nmos 576 336 R0",
    "SYMATTR InstName M1",
    "SYMATTR Value MYFET",
    "TEXT 64 560 Left 2 !.lib vendor.lib",
    "TEXT 64 592 Left 2 !.param rl=4.7k",
    "TEXT 64 624 Left 2 !.tran 5m",
    "",
  ].join("\n"),
);

const port = 1468;
const server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
await server.listen();

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 });
page.on("pageerror", (e) => console.error("pageerror:", e.message));
await page.addInitScript(() => {
  localStorage.setItem(
    "tspice.settings.v1",
    JSON.stringify({ theme: "light", simulator: { command: "", args: [] }, symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles: [] }),
  );
});

const only = process.argv[2];
const want = (n) => !only || only === n;
const shot = async (name, el) => {
  await page.waitForTimeout(500);
  if (el) await page.locator(el).last().screenshot({ path: join(out, name) });
  else await page.screenshot({ path: join(out, name) });
  console.log("saved", name);
};
const open = async (p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForTimeout(1200);
};
/** Open the assisted editor of the part named `inst` on the active schematic. */
const edit = async (inst) => {
  await page.evaluate((name) => {
    const doc = window.__tspice.workspace.activeDoc();
    const s = doc.schematic.symbols.find((x) => x.attrs.some(([k, v]) => k === "InstName" && v === name));
    doc.editSymbol(s.id, false);
  }, inst);
  await page.waitForSelector(".ts-dialog");
  await page.waitForTimeout(900);
};
const select = async (inst) => {
  await page.evaluate((name) => {
    const doc = window.__tspice.workspace.activeDoc();
    const s = doc.schematic.symbols.find((x) => x.attrs.some(([k, v]) => k === "InstName" && v === name));
    doc.editor.select({ kind: "symbol", id: s.id });
    doc.changed.emit();
  }, inst);
  await page.waitForTimeout(700);
};
const closeDialog = async () => {
  await page.keyboard.press("Escape");
  await page.waitForTimeout(300);
};

await page.goto(`http://localhost:${port}/`);
await page.waitForSelector(".ts-app");

await open(join(work, "comp_demo.asc"));
await page.evaluate(() => window.__tspice.workspace.activeDoc().userZoomFit?.());
await page.waitForTimeout(600);

if (want("components")) await shot("components-panel.png");

if (want("search")) {
  const box = page.getByRole("textbox", { name: "Search parts" });
  await box.fill("2N39");
  await page.waitForTimeout(1500);
  await shot("components-part-search.png");
  await box.fill("");
}

if (want("resistor")) {
  await edit("R1");
  await shot("resistor-editor-M-warning.png", ".ts-dialog");
  await closeDialog();
}
if (want("opamp")) {
  await edit("U1");
  await shot("universalopamp2-editor.png", ".ts-dialog");
  await closeDialog();
}
if (want("bead")) {
  await edit("FB1");
  await shot("ferrite-bead-editor.png", ".ts-dialog");
  await closeDialog();
}
if (want("diode")) {
  await edit("D1");
  await shot("diode-editor-starter-models.png", ".ts-dialog");
  await closeDialog();
}
if (want("npn")) {
  await edit("Q1");
  await shot("npn-editor-starter-models.png", ".ts-dialog");
  await closeDialog();
}
if (want("mosfet")) {
  await edit("M1");
  await shot("mosfet-subckt-prefix-x.png", ".ts-dialog");
  await closeDialog();
}
if (want("inductor")) {
  await edit("L1");
  await shot("inductor-editor.png", ".ts-dialog");
  await closeDialog();
}
if (want("pwl")) {
  await edit("V1");
  await shot("source-dialog-pwl-repeat.png", ".ts-dialog");
  await page.getByRole("radio", { name: "PWL file" }).click();
  await page.waitForTimeout(300);
  await shot("source-dialog-pwl-file-browse.png", ".ts-dialog");
  await closeDialog();
}
if (want("table")) {
  await edit("I1");
  await shot("source-dialog-table.png", ".ts-dialog");
  await closeDialog();
}
if (want("properties")) {
  await select("U1");
  await shot("properties-universalopamp2.png");
  await select("R1");
  await shot("properties-resistor-hint.png");
}
if (want("browser")) {
  await page.evaluate(() => void window.__tspice.workspace.activeDoc().placeComponent());
  await page.waitForSelector(".pb-dialog");
  await page.keyboard.type("1N41");
  await page.waitForTimeout(1500);
  await shot("part-browser-part-numbers.png", ".ts-dialog");
  await closeDialog();
}

if (want("place")) {
  // P1-26: find 2N3904 by part number, press Enter, click to drop it.
  const count = () =>
    page.evaluate(() =>
      window.__tspice.workspace
        .activeDoc()
        .schematic.symbols.filter((s) => s.name === "npn" && s.attrs.some(([k, v]) => k === "Value" && v === "2N3904")).length,
    );
  const before = await count();
  await page.evaluate(() => void window.__tspice.workspace.activeDoc().placeComponent());
  await page.waitForSelector(".pb-dialog");
  await page.keyboard.type("2N3904");
  await page.waitForTimeout(1500);
  await page.keyboard.press("Enter");
  await page.waitForTimeout(600);
  const canvas = page.locator("canvas.sch-canvas").last();
  const bb = await canvas.boundingBox();
  await page.mouse.move(bb.x + bb.width * 0.8, bb.y + bb.height * 0.8);
  await page.mouse.click(bb.x + bb.width * 0.8, bb.y + bb.height * 0.8);
  await page.keyboard.press("Escape");
  await page.waitForTimeout(400);
  const after = await count();
  if (after !== before + 1) throw new Error(`place 2N3904: expected ${before + 1} npn parts with Value 2N3904, got ${after}`);
  await page.evaluate(() => window.__tspice.workspace.activeDoc().undo());
  await page.waitForTimeout(300);
  if ((await count()) !== before) throw new Error("place 2N3904: one undo should remove the placed part");
  console.log("place 2N3904: ok");
}

if (want("results")) {
  await open(join(work, "demo_rc.asc"));
  await page.locator("canvas.sch-canvas").last().click({ position: { x: 200, y: 200 } });
  await page.keyboard.press("Escape");
  await page.keyboard.press("Alt+R");
  await page.waitForSelector(".ts-tab:has-text('demo_rc.raw')", { timeout: 60000 });
  await page.waitForTimeout(1500);
  await page.evaluate(() => {
    const ws = window.__tspice.workspace;
    const doc = ws.allDocs().find((d) => d.kind === "schematic" && d.path?.endsWith("demo_rc.asc"));
    ws.activate(doc.id);
  });
  await page.waitForTimeout(500);
  await select("R1");
  await shot("properties-sim-results.png");
  await edit("R1");
  await shot("resistor-editor-sim-results.png", ".ts-dialog");
  await closeDialog();
}

await browser.close();
await server.close();
