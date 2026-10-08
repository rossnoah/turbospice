#!/usr/bin/env node
/**
 * REVIEW-2 group B checks (G-11 … G-17) in headless Chromium against the
 * browser dev build (real dev-server bridge), with screenshots in
 * test-results/ui-polish/. Our own fixtures and examples only.
 *
 *   node scripts/ui-polish-e2e.mjs [--port N] [only]
 */
import { copyFileSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (name) => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : undefined;
};
const port = Number(opt("--port") ?? process.env.PORT ?? 1483);
const only = args.find((a, i) => !a.startsWith("--") && args[i - 1] !== "--port");
const out = join(root, "test-results/ui-polish");
mkdirSync(out, { recursive: true });
const work = mkdtempSync(join(tmpdir(), "tspice-polish-"));
for (const f of ["demo_rc.asc", "hier_top.asc", "hier_div.asc", "hier_div.asy", "rc_tran.cir", "rc_ac.raw", "rc_step.raw", "inverting_amp.asc"]) copyFileSync(join(root, "fixtures", f), join(work, f));

let failures = 0;
const fail = (m) => {
  failures++;
  console.log("FAIL", m);
};
const ok = (m) => console.log("ok  ", m);
const check = (cond, m) => (cond ? ok(m) : fail(m));

const server = await createServer({ root, configFile: join(root, "vite.config.ts"), server: { port, strictPort: true }, logLevel: "warn" });
await server.listen();
const browser = await chromium.launch();

async function newApp({ recent = [], pinned = [], theme = "light", width = 1440, height = 880, chosen = true } = {}) {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
  page.on("pageerror", (e) => fail(`page error: ${e.message}`));
  await page.addInitScript(
    ([recentFiles, pinnedRecent, th, keymapChosen]) => {
      if (!localStorage.getItem("tspice.settings.v1"))
        localStorage.setItem(
          "tspice.settings.v1",
          JSON.stringify({ theme: th, symbolPaths: [], ltspiceLib: "", ltspiceLibDetected: true, recentFiles, pinnedRecent, keymapChosen }),
        );
    },
    [recent, pinned, theme, chosen],
  );
  await page.goto(`http://localhost:${port}/`);
  await page.waitForSelector(".ts-app");
  return page;
}
const open = async (page, p) => {
  await page.evaluate((path) => window.dispatchEvent(new CustomEvent("tspice:open", { detail: path })), p);
  await page.waitForTimeout(900);
};
const shot = async (page, name) => {
  await page.waitForTimeout(300);
  await page.screenshot({ path: join(out, name) });
  console.log("     saved", name);
};
const want = (name) => !only || only === name;

try {
  if (want("first-run")) {
    // G-15: with no document the output panel stays folded to its tab strip.
    const page = await newApp({ chosen: false });
    const body = await page.locator(".dk-bottom-body").count();
    check(body === 0, "first run: the output panel is folded (no document open)");
    const help = await page.locator(".ts-welcome-action:has-text('Help')").last().boundingBox().catch(() => null);
    const vh = page.viewportSize().height;
    check(!help || help.y + help.height < vh - 80, `first run: Help sits clear of the bottom edge (${help ? Math.round(help.y) : "?"})`);
    await shot(page, "g15-first-run.png");
    await open(page, join(work, "demo_rc.asc"));
    check((await page.locator(".dk-bottom-body").count()) === 1, "the output panel comes back when a document opens");
    await page.close();
  }

  if (want("backstage")) {
    // G-17: the backstage fills with pinned files and a template gallery.
    const recent = [join(work, "demo_rc.asc"), join(work, "hier_top.asc"), join(work, "rc_tran.cir"), join(work, "rc_ac.raw")];
    const page = await newApp({ recent, pinned: [recent[0], recent[1]] });
    await open(page, join(work, "demo_rc.asc"));
    await page.locator("button:has-text('File')").first().click();
    await page.waitForSelector(".bs-root");
    await page.waitForTimeout(1500);
    const pinnedCards = await page.locator('[data-testid="pinned-cards"] .bs-gcard').count();
    check(pinnedCards === 2, `Info page: ${pinnedCards} pinned cards`);
    const thumbs = await page.locator('[data-testid="template-gallery"] .bs-gthumb img').count();
    check(thumbs >= 3, `Info page: template gallery with ${thumbs} rendered thumbnails`);
    await shot(page, "g17-backstage-info.png");
    await page.locator('.bs-nav-item[data-page="new"]').click();
    await page.waitForTimeout(1200);
    await shot(page, "g17-backstage-new.png");
    await page.locator('[data-testid="template-gallery"] [data-example]').first().click();
    await page.waitForTimeout(1200);
    check((await page.locator(".bs-root").count()) === 0, "clicking an example closes the backstage");
    const tab = await page.locator(".ts-tab:has-text('(copy)')").count();
    check(tab === 1, "the example opens as an unsaved copy");
    await page.close();
  }
  if (want("probe") || want("project")) {
    // G-14: plotted nets in their trace colours; G-13: results nest under their source.
    const page = await newApp({ width: 1440, height: 880 });
    await open(page, join(work, "demo_rc.asc"));
    await page.evaluate(async () => {
      const { executeCommand } = await import("/src/commands/registry.ts");
      executeCommand("sim.run");
    });
    await page.waitForFunction(() => window.__tspice.workspace.allDocs().some((d) => d.kind === "waveform" && d.ds.runs[0]?.points > 0), null, { timeout: 120000 });
    await page.waitForTimeout(800);
    const nets = await page.evaluate(() => {
      const w = window.__tspice.workspace.allDocs().find((d) => d.kind === "waveform");
      return w.ds.variables.filter((v) => /^V\(/i.test(v.name)).map((v) => v.name);
    });
    const sch = () => "window.__tspice.workspace.allDocs().find((d) => d.kind === 'schematic')";
    const pick = nets.filter((n) => !/V\(in\)/i.test(n)).slice(0, 2);
    for (const n of pick) await page.evaluate(([s, expr]) => new Function(`return ${s}`)().probe(expr), [sch(), n]);
    await page.waitForTimeout(600);
    const traced = await page.evaluate((s) => {
      const d = new Function(`return ${s}`)();
      const o = d.editor.overlay();
      return [...new Set(o.traceNet.values())];
    }, sch());
    check(traced.length === pick.length && pick.length >= 2, `probed nets ${pick.join(", ")} drawn in ${traced.length} trace colours ${traced.join(" ")}`);
    await page.evaluate((s) => new Function(`return ${s}`)().focus?.(), sch());
    await page.waitForTimeout(400);
    await shot(page, "g14-probed-nets.png");

    // G-13: open a second design; each design is its own tree.
    await open(page, join(work, "hier_top.asc"));
    await page.waitForTimeout(1500);
    const rows = await page.locator(".pj-root .pj-row").evaluateAll((els) => els.map((e) => ({ text: e.textContent.trim(), pad: parseFloat(e.style.paddingLeft) })));
    const raw = rows.find((r) => /demo_rc\.raw/.test(r.text));
    const top = rows.find((r) => /demo_rc\.asc/.test(r.text));
    const hier = rows.find((r) => /hier_top/.test(r.text));
    check(!!raw && !!top && raw.pad > top.pad, `demo_rc.raw nests under demo_rc.asc (${JSON.stringify(rows.map((r) => `${r.pad}:${r.text}`))})`);
    check(!!hier && hier.pad === top.pad, "hier_top.asc is a separate root");
    await shot(page, "g13-project-tree.png");
    await page.evaluate(() => {
      const ws = window.__tspice.workspace;
      const w = ws.allDocs().find((d) => d.kind === "waveform");
      ws.activate(w.id);
    });
    await page.waitForTimeout(500);
    const crumbs = await page.locator(".pj-crumbs").innerText().catch(() => "");
    check(/demo_rc/.test(crumbs), `with the waveform active the path row stays: "${crumbs.replace(/\s+/g, " ")}"`);
    await shot(page, "g13-project-waveform-active.png");
    await page.close();
  }
  if (want("export")) {
    // G-11: a publication figure starts one column wide; presets switch sizes.
    const page = await newApp();
    await page.evaluate(() => localStorage.setItem("tspice.wave.v1", JSON.stringify({ plotTheme: "publication" })));
    await page.reload();
    await page.waitForSelector(".ts-app");
    await open(page, join(work, "rc_step.raw"));
    await page.evaluate(() => window.__tspice.workspace.activeDoc().addTraces(["V(out)"]));
    await page.waitForTimeout(600);
    await page.evaluate(async () => {
      const { executeCommand } = await import("/src/commands/registry.ts");
      executeCommand("wave.exportImage");
    });
    await page.waitForSelector('[data-testid="export-size"]');
    const w = await page.locator("#wv-x-w").inputValue();
    const note = await page.locator('[data-testid="export-size"]').innerText();
    check(w === "336", `publication export starts one column wide (${w} px, ${note})`);
    await shot(page, "g11-export-dialog.png");
    await page.locator('[data-preset="two-column"]').click();
    check((await page.locator("#wv-x-w").inputValue()) === "687", "2 columns preset: 7.16 in");
    await page.locator("#wv-x-theme").selectOption("ltspice");
    check((await page.locator("#wv-x-w").inputValue()) === "687", "a picked size stays when the style changes");
    await page.close();
  }

  if (want("ribbon")) {
    // G-04: at 1440 px the Waveform tab folds its rightmost groups instead of running off the edge.
    const page = await newApp({ width: 1440 });
    await open(page, join(work, "rc_step.raw"));
    await page.evaluate(() => window.__tspice.workspace.activeDoc().addTraces(["V(out)"]));
    await page.locator(".rb-tab:has-text('Waveform'), [role='tab']:has-text('Waveform')").first().click();
    await page.waitForTimeout(600);
    const r = await page.evaluate(() => {
      const body = document.querySelector(".rb-body").getBoundingClientRect();
      const btns = [...document.querySelectorAll(".rb-body .rb-btn")].map((b) => b.getBoundingClientRect().right);
      return { right: body.right, max: Math.max(...btns), folded: [...document.querySelectorAll(".rb-group[data-folded]")].map((g) => g.dataset.group) };
    });
    check(r.max <= r.right + 0.5, `every ribbon button is inside the window (rightmost ${Math.round(r.max)} of ${Math.round(r.right)}; folded: ${r.folded.join(", ") || "none"})`);
    await shot(page, "g04-waveform-ribbon-1440.png");
    if (r.folded.length) {
      await page.locator(".rb-group[data-folded] .rb-fold-btn").last().click();
      await page.waitForSelector(".rb-fold-pop");
      await shot(page, "g04-folded-group-open.png");
      const inside = await page.evaluate(() => {
        const p = document.querySelector(".rb-fold-pop").getBoundingClientRect();
        return p.right <= window.innerWidth && p.width > 40;
      });
      check(inside, "a folded group drops its buttons down inside the window");
      await page.keyboard.press("Escape");
    }
    await page.setViewportSize({ width: 1800, height: 880 });
    await page.waitForTimeout(500);
    const wide = await page.locator(".rb-group[data-folded]").count();
    check(wide === 0, `at 1800 px no group is folded (${wide})`);
    await page.close();
  }

  if (want("setup")) {
    // G-10: with the plot active, the Simulate tab's setup commands act on its schematic.
    const page = await newApp();
    await open(page, join(work, "demo_rc.asc"));
    await page.evaluate(async () => {
      const { executeCommand } = await import("/src/commands/registry.ts");
      executeCommand("sim.run");
    });
    await page.waitForFunction(() => window.__tspice.workspace.allDocs().some((d) => d.kind === "waveform" && d.ds.runs[0]?.points > 0), null, { timeout: 120000 });
    await page.evaluate(() => {
      const ws = window.__tspice.workspace;
      ws.activate(ws.allDocs().find((d) => d.kind === "waveform").id);
    });
    await page.locator(".rb-tab:has-text('Simulate')").first().click();
    await page.waitForTimeout(500);
    const states = await page.evaluate(() =>
      ["wave.configureAnalysis", "wave.step", "wave.directive", "view.netlist"].map((c) => {
        const b = document.querySelector(`.rb-body [data-command="${c}"]`);
        return `${c}:${b ? (b.disabled ? "disabled" : "enabled") : "missing"}`;
      }),
    );
    check(states.every((s) => s.endsWith(":enabled")), `setup commands from the plot: ${states.join(" ")}`);
    await shot(page, "g10-simulate-tab-from-plot.png");
    await page.locator('.rb-body [data-command="wave.configureAnalysis"]').click();
    await page.waitForTimeout(800);
    const dlg = await page.locator(".ts-dialog").count();
    const active = await page.evaluate(() => window.__tspice.workspace.activeDoc().kind);
    check(dlg === 1 && active === "schematic", `Configure Analysis from the plot opens the schematic's dialog (${active}, ${dlg} dialog)`);
    await page.close();
  }

  if (want("cheat")) {
    // G-07: the cheat sheet closes with Esc and sits under the backstage.
    const page = await newApp();
    await open(page, join(work, "demo_rc.asc"));
    const cmd = (id) =>
      page.evaluate(async (c) => {
        const { executeCommand } = await import("/src/commands/registry.ts");
        executeCommand(c);
      }, id);
    await cmd("help.cheatSheet");
    await page.waitForSelector(".ts-cheat");
    await page.keyboard.press("Escape");
    await page.waitForTimeout(200);
    check((await page.locator(".ts-cheat").count()) === 0, "Esc closes the cheat sheet");
    await cmd("help.cheatSheet");
    await page.waitForSelector(".ts-cheat");
    await page.locator("button:has-text('File')").first().click();
    await page.waitForSelector(".bs-root");
    const top = await page.evaluate(() => {
      const r = document.querySelector(".ts-cheat").getBoundingClientRect();
      const el = document.elementFromPoint(r.left + r.width / 2, r.top + 40);
      return el?.closest(".bs-root") ? "backstage" : el?.closest(".ts-cheat") ? "cheat" : el?.className;
    });
    check(top === "backstage", `the backstage covers the cheat sheet (${top})`);
    await shot(page, "g07-backstage-over-cheat.png");
    await page.keyboard.press("Escape");
    await page.waitForTimeout(200);
    check((await page.locator(".ts-cheat").count()) === 1, "Esc closes the backstage first, the cheat sheet stays");
    await page.close();
  }

  if (want("rail")) {
    // G-06: the docked cursor rail keeps its width when a symbol opens in the tile below.
    const page = await newApp();
    await open(page, join(work, "demo_rc.asc"));
    await page.evaluate(async () => {
      const { executeCommand } = await import("/src/commands/registry.ts");
      executeCommand("sim.run");
    });
    await page.waitForFunction(() => window.__tspice.workspace.allDocs().some((d) => d.kind === "waveform" && d.ds.runs[0]?.points > 0), null, { timeout: 120000 });
    await page.evaluate(() => {
      const ws = window.__tspice.workspace;
      const w = ws.allDocs().find((d) => d.kind === "waveform");
      w.addTraces(["V(out)"]);
      ws.activate(w.id);
      w.placeCursor?.();
    });
    await page.waitForTimeout(600);
    await page.evaluate(() => {
      const ws = window.__tspice.workspace;
      const s = ws.allDocs().find((d) => d.kind === "schematic");
      ws.activate(s.id);
    });
    await open(page, join(work, "hier_div.asy"));
    await page.waitForTimeout(1200);
    if (process.env.DEBUG_RAIL)
      console.log(
        await page.evaluate(() => {
          const out = [];
          for (let e = document.querySelector('[data-testid="readout-rail"]'); e; e = e.parentElement) out.push(`${e.className || e.tagName}:${Math.round(e.getBoundingClientRect().width)}`);
          for (let e = document.querySelector(".sy-hint, .ts-mode-hint, .vc-hint"); e; e = e.parentElement) out.push(`H ${e.className || e.tagName}:${Math.round(e.getBoundingClientRect().width)}`);
          return out.join("\n");
        }),
      );
    const rail = await page.locator('[data-testid="readout-rail"]').boundingBox().catch(() => null);
    const docs = await page.locator(".dk-docs").boundingBox();
    const vw = docs.x + docs.width + 0.5;
    check(!!rail && rail.width >= 240 && rail.x + rail.width <= vw, `cursor rail ${rail ? `${Math.round(rail.width)} px wide at x=${Math.round(rail.x)}` : "missing"}`);
    await shot(page, "g06-rail-with-symbol.png");
    await page.close();
  }

  if (want("labels")) {
    // G-16: attribute labels step off wires and data labels (display only).
    const page = await newApp({ width: 1200, height: 800 });
    const files = [join(work, "hier_top.asc"), join(work, "inverting_amp.asc"), join(work, "demo_rc.asc"), ...["ce_amplifier.asc", "halfwave_rectifier.asc", "lc_resonance.asc"].map((f) => join(root, "../examples", f))];
    for (const f of files) {
      await open(page, f);
      await page.waitForTimeout(1200);
      const name = f.split("/").pop().replace(/\.asc$/, "");
      if (name === "hier_top") {
        // Run .op so the data label shows, as in REVIEW-2 shot 43.
        await page.evaluate(async () => {
          const { executeCommand } = await import("/src/commands/registry.ts");
          executeCommand("sim.run");
        });
        await page.waitForTimeout(3000);
        await page.evaluate(() => {
          const ws = window.__tspice.workspace;
          const d = ws.allDocs().find((x) => x.kind === "schematic" && /hier_top/.test(x.path ?? ""));
          ws.activate(d.id);
        });
        await page.waitForTimeout(800);
      }
      const info = await page.evaluate(() => {
        const d = window.__tspice.workspace.activeDoc();
        const sc = d.scene();
        return sc.symbols.flatMap((g) => g.texts.filter((t) => t.nudged).map((t) => `${t.text}:${t.nudged.dx},${t.nudged.dy}`));
      });
      console.log(`     ${name}: nudged ${info.length ? info.join(" ") : "none"}`);
      if (name === "hier_top") check(info.some((s) => s.startsWith("V1:")), "hier_top: V1 steps off the wire and data label");
      await page.evaluate(async () => {
        const { executeCommand } = await import("/src/commands/registry.ts");
        executeCommand("sch.zoomFit");
      });
      await shot(page, `g16-${name}.png`);
    }
    await page.close();
  }
} finally {
  await browser.close();
  await server.close();
}
writeFileSync(join(out, "result.txt"), failures ? `${failures} failure(s)\n` : "ok\n");
console.log(failures ? `\n${failures} failure(s). Screens in ${out}` : `\nAll UI polish checks passed. Screens in ${out}`);
process.exit(failures ? 1 : 0);
