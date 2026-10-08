// @vitest-environment jsdom
/**
 * Menus and LTspice action parity. Checks the menu structure, keeps
 * docs/parity/ACTIONS.md in sync with commands/ltspiceActions.ts (run with
 * UPDATE_ACTIONS=1 to regenerate it), checks each LTspice action is listed
 * once, and that the number of unmapped LTspice actions only goes down.
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { beforeAll, describe, expect, it } from "vitest";
import { effectiveBindings } from "../commands/keymap";
import { LTSPICE_ACTIONS, plannedCommandIds, type LtAction } from "../commands/ltspiceActions";
import { getCommand, registerCommands } from "../commands/registry";
import { netlistCommands } from "../netlist";
import { schematicCommands } from "../schematic";
import { symbolCommands } from "../symbol/commands";
import { renderCommands } from "../schematic/renderSettings";
import { waveCommands } from "../waveform";
import { appCommands } from "./appCommands";
import { allMenuCommands, contextMenuFor, menuFor, visibleItems } from "./menuSpec";
import { allRibbonCommands } from "./ribbon/ribbonSpec";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "../../..");
const ACTIONS_MD = join(repo, "docs/parity/ACTIONS.md");

/**
 * LTspice actions with no TurboSpice plan yet. This number may only go down:
 * map an action (or exclude it with a reason) and lower it.
 */
const UNMAPPED_BASELINE = 0;

beforeAll(() => {
  registerCommands(appCommands());
  registerCommands(schematicCommands(() => null));
  registerCommands(waveCommands(() => null));
  registerCommands(netlistCommands(() => null));
  registerCommands(symbolCommands(() => null, () => null));
  registerCommands(renderCommands(() => null));
});

type Status = "done" | "partial" | "planned" | "excluded" | "unmapped";

const reachable = () => new Set([...allMenuCommands(), ...allRibbonCommands()]);

function bound(a: LtAction, preset: "ltspice26" | "ltspiceClassic", key: string | undefined): boolean {
  if (!key) return true;
  return effectiveBindings(preset, [], false).some((b) => b.command === a.command && (b.context === a.context || b.context === "global") && b.keys.includes(key));
}

export function statusOf(a: LtAction, reach: Set<string> = reachable()): Status {
  if (a.exclude) return "excluded";
  if (a.status) return a.status;
  if (!a.command) return "unmapped";
  if (!getCommand(a.command)) return "planned";
  if (a.kind === "key") return bound(a, "ltspice26", a.key) && bound(a, "ltspiceClassic", a.classic) ? "done" : "partial";
  return reach.has(a.command) ? "done" : "partial";
}

const KIND_TITLE: Record<LtAction["kind"], string> = {
  menu: "Menu items",
  context: "Right-click menus",
  toolbar: "Toolbar buttons",
  key: "Keyboard shortcuts",
  mouse: "Mouse gestures",
  settings: "Settings tabs and dialogs",
};

const DEFAULT_TEST: Record<LtAction["kind"], string> = {
  menu: "menuSpec.test (registered, in a menu)",
  context: "menuSpec.test (registered, in a menu)",
  toolbar: "menuSpec.test (registered, in the ribbon)",
  key: "menuSpec.test (preset binding)",
  mouse: "owner's e2e",
  settings: "panes.test",
};

const cell = (s: string | undefined) => (s ?? "").replace(/\|/g, "\\|");

export function renderActionsMd(): string {
  const reach = reachable();
  const rows = LTSPICE_ACTIONS.map((a) => ({ a, st: statusOf(a, reach) }));
  const count = (st: Status) => rows.filter((r) => r.st === st).length;
  const lines: string[] = [];
  lines.push("# LTspice action parity");
  lines.push("");
  lines.push(
    "Every LTspice menu item, right-click menu entry, toolbar button, keyboard shortcut, mouse gesture and Settings tab, and the TurboSpice command that does the same thing. This file is generated from `app/src/commands/ltspiceActions.ts` by `app/src/app/menuSpec.test.ts`: edit the table there and run `UPDATE_ACTIONS=1 pnpm test menuSpec`. The test fails if this file is stale, if an action is listed twice, or if the number of unmapped actions goes up.",
  );
  lines.push("");
  lines.push("**Status.** *done*: the command is registered and reachable from a menu, the ribbon or a right-click menu (keys: bound to the same key in both presets). *partial*: registered but not everywhere LTspice has it, or behaviour incomplete. *planned*: the command id is reserved and its owner workstream implements it; menus show it as soon as it is registered. *excluded*: deliberately not reproduced, with the reason. *unmapped*: no plan yet.");
  lines.push("");
  lines.push(`**Totals:** ${rows.length} actions · ${count("done")} done · ${count("partial")} partial · ${count("planned")} planned · ${count("excluded")} excluded · ${count("unmapped")} unmapped.`);
  lines.push("");
  lines.push(
    "**Keys.** The key columns are LTspice's own two sets, which the *LTspice 26* and *LTspice classic (XVII/IV)* keyboard profiles reproduce (checked by `commands/profiles.test.ts`). The default *TurboSpice* profile keeps the LTspice 26 keys and adds the platform's conventions (⇧⌘Z / Ctrl+Y redo, Select All, ⌘Q / Ctrl+Q, Ctrl+F4 on Windows); the *KiCad (eeschema)* profile maps our commands to KiCad's hotkeys. On macOS, `Ctrl` means ⌘ and `Control` is the physical ⌃ key. Chords macOS reserves are remapped there: `Ctrl+Space` (Spotlight) becomes ⇧⌘Space and `Ctrl+H` (Hide) becomes ⌃H. Next/previous tab use ⌃Tab / ⌃⇧Tab and ⇧⌘] / ⇧⌘[.",
  );
  const gaps = rows.filter((r) => r.st === "planned" || r.st === "partial" || r.st === "unmapped");
  lines.push("");
  lines.push("## Remaining gaps");
  lines.push("");
  lines.push(`Every LTspice action that isn't fully reproduced yet (${gaps.length}), from the tables below. *partial* means it works but not everywhere LTspice has it; *planned* means there is no equivalent yet.`);
  lines.push("");
  lines.push("| Kind | Where | LTspice action | Status | Owner | Notes |");
  lines.push("|---|---|---|---|---|---|");
  for (const { a, st } of gaps) lines.push(`| ${KIND_TITLE[a.kind]} | ${cell(a.where)} | ${cell(a.ltspice)}${a.key ? ` (\`${a.key}\`)` : ""} | ${st} | ${a.owner ?? "platform"} | ${cell(a.note)} |`);
  for (const kind of Object.keys(KIND_TITLE) as LtAction["kind"][]) {
    const rs = rows.filter((r) => r.a.kind === kind);
    if (!rs.length) continue;
    lines.push("");
    lines.push(`## ${KIND_TITLE[kind]}`);
    lines.push("");
    if (kind === "key") {
      lines.push("| Where | LTspice action | LTspice 26 key | Classic key | Our command | Status | Owner | Test / notes |");
      lines.push("|---|---|---|---|---|---|---|---|");
    } else {
      lines.push("| Where | LTspice action | Our command | Status | Owner | Test / notes |");
      lines.push("|---|---|---|---|---|---|");
    }
    for (const { a, st } of rs) {
      const cmd = a.command ? `\`${a.command}\`` : "";
      const owner = a.owner ?? (a.exclude ? "" : "platform");
      const notes = [a.test ?? (a.command && !a.exclude ? DEFAULT_TEST[kind] : undefined), a.exclude, a.note].filter(Boolean).join(" · ");
      if (kind === "key") lines.push(`| ${cell(a.where)} | ${cell(a.ltspice)} | ${a.key ? `\`${a.key}\`` : "—"} | ${a.classic ? `\`${a.classic}\`` : "—"} | ${cmd} | ${st} | ${owner} | ${cell(notes)} |`);
      else lines.push(`| ${cell(a.where)} | ${cell(a.ltspice)} | ${cmd} | ${st} | ${owner} | ${cell(notes)} |`);
    }
  }
  lines.push("");
  return lines.join("\n");
}

describe("menu structure", () => {
  it("mirrors LTspice's schematic menu bar", () => {
    expect(menuFor("schematic").map((m) => m.label)).toEqual(["File", "Edit", "Hierarchy", "View", "Simulate", "Tools", "Window", "Help"]);
  });

  it("has Plot Settings for waveforms and Draw for symbols", () => {
    expect(menuFor("waveform").map((m) => m.label)).toContain("Plot Settings");
    expect(menuFor("symbol").map((m) => m.label)).toContain("Draw");
  });

  it("hides commands that aren't registered and tidies separators", () => {
    const items = visibleItems([{ separator: true }, { command: "a" }, { separator: true }, { separator: true }, { command: "zz" }, { submenu: "S", items: [{ command: "zz" }] }, { separator: true }], (id) => id === "a");
    expect(items).toEqual([{ command: "a" }]);
  });

  it("puts Exit, Print Preview, Export PDF and Open Examples in File", () => {
    const file = menuFor("schematic")[0].items.flatMap((i) => ("command" in i ? [i.command] : []));
    for (const id of ["file.openExamples", "file.printPreview", "file.exportPdf", "file.printMonochrome", "file.exit"]) expect(file).toContain(id);
  });

  it("puts FFT and Log Axes in the waveform View menu", () => {
    const view = menuFor("waveform").find((m) => m.label === "View")!.items.flatMap((i) => ("command" in i ? [i.command] : []));
    expect(view).toEqual(expect.arrayContaining(["wave.fft", "wave.logAxes"]));
  });

  it("has every LTspice right-click menu", () => {
    for (const k of ["workspace", "schematic", "net", "waveform", "netlist", "symbol", "log", "generatedNetlist", "recent", "tab"] as const) expect(contextMenuFor(k).length).toBeGreaterThan(0);
  });

  it("only references registered or planned commands", () => {
    const planned = plannedCommandIds();
    const unknown = [...allMenuCommands()].filter((id) => !getCommand(id) && !planned.has(id));
    expect(unknown).toEqual([]);
  });
});

describe("LTspice action parity (docs/parity/ACTIONS.md)", () => {
  it("lists each LTspice action once", () => {
    const seen = new Set<string>();
    const dupes = LTSPICE_ACTIONS.map((a) => `${a.kind} | ${a.where} | ${a.ltspice}${a.key ? ` | ${a.key}` : ""}`).filter((k) => (seen.has(k) ? true : (seen.add(k), false)));
    expect(dupes).toEqual([]);
  });

  it("maps every action or gives a reason, and the unmapped count only goes down", () => {
    const unmapped = LTSPICE_ACTIONS.filter((a) => statusOf(a) === "unmapped");
    expect(unmapped.map((a) => `${a.where}: ${a.ltspice}`)).toHaveLength(Math.min(unmapped.length, UNMAPPED_BASELINE));
    expect(unmapped.length).toBeLessThanOrEqual(UNMAPPED_BASELINE);
  });

  it("binds every LTspice key the same way (both presets)", () => {
    const wrong = LTSPICE_ACTIONS.filter((a) => a.kind === "key" && a.command && getCommand(a.command) && statusOf(a) !== "done").map((a) => `${a.where}: ${a.ltspice} ${a.key}/${a.classic} → ${a.command}`);
    expect(wrong).toEqual([]);
  });

  it("makes every done command reachable from a menu, the ribbon or a right-click menu", () => {
    const reach = reachable();
    const missing = LTSPICE_ACTIONS.filter((a) => (a.kind === "menu" || a.kind === "context" || a.kind === "toolbar") && a.command && getCommand(a.command) && !reach.has(a.command)).map(
      (a) => `${a.ltspice} → ${a.command}`,
    );
    expect(missing).toEqual([]);
  });

  it("keeps ACTIONS.md in sync", () => {
    const md = renderActionsMd();
    if (process.env.UPDATE_ACTIONS) writeFileSync(ACTIONS_MD, md);
    expect(existsSync(ACTIONS_MD), "run UPDATE_ACTIONS=1 pnpm test menuSpec").toBe(true);
    // Statuses change as other workstreams register their commands; the rows
    // themselves must match (regenerate to refresh the statuses).
    const rows = (t: string) =>
      t
        .split("\n")
        .filter((l) => !l.startsWith("**Totals:**"))
        .map((l) => l.replace(/\| (done|partial|planned|excluded|unmapped) \|/, "| ? |"))
        .join("\n");
    expect(rows(readFileSync(ACTIONS_MD, "utf8")), "run UPDATE_ACTIONS=1 pnpm test menuSpec").toBe(rows(md));
  });
});
