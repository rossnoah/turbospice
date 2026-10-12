// @vitest-environment jsdom
import { act, type JSX } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { allCommands, getCommand, registerCommands } from "../../commands/registry";
import { netlistCommands } from "../../netlist";
import { schematicCommands } from "../../schematic";
import { symbolCommands } from "../../symbol/commands";
import { renderCommands } from "../../schematic/renderSettings";
import { waveCommands } from "../../waveform";
import { appCommands } from "../appCommands";
import type { ModeInfo } from "../../schematic/editor";
import { modeHint } from "../../schematic/modeHint";
import { activeToolCommand } from "./activeTool";
import { iconStyle } from "./iconColors";
import { allRibbonCommands, quickAccess, ribbonTabs } from "./ribbonSpec";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

beforeAll(() => {
  registerCommands(appCommands());
  registerCommands(schematicCommands(() => null));
  registerCommands(waveCommands(() => null));
  registerCommands(netlistCommands(() => null));
  registerCommands(symbolCommands(() => null, () => null));
  registerCommands(renderCommands(() => null));
});

describe("ribbon spec", () => {
  it("only references registered commands, or ones another workstream has planned", async () => {
    const { plannedCommandIds } = await import("../../commands/ltspiceActions");
    const planned = plannedCommandIds();
    const missing = allRibbonCommands().filter((id) => !getCommand(id) && !planned.has(id));
    expect(missing).toEqual([]);
  });

  it("has the Office tab set, with a contextual Waveform tab", () => {
    expect(ribbonTabs("schematic").map((t) => t.label)).toEqual(["Home", "Insert", "Simulate", "View", "Tools"]);
    const wave = ribbonTabs("waveform");
    expect(wave.map((t) => t.id)).toContain("waveform");
    expect(wave.find((t) => t.id === "waveform")?.contextual).toBe("waveform");
    // Like Office, the tab set is stable: Insert is always there (disabled where it doesn't apply).
    expect(wave.map((t) => t.id)).toContain("insert");
    expect(ribbonTabs(null).map((t) => t.id)).toContain("insert");
    expect(ribbonTabs("symbol").map((t) => t.id)).toContain("insert");
  });

  it("shows the tools of every visible editor: Waveform tab and a Plot group beside a focused schematic", () => {
    const tabs = ribbonTabs("schematic", ["schematic", "waveform"]);
    expect(tabs.map((t) => t.id)).toContain("waveform");
    const home = tabs.find((t) => t.id === "home")!;
    const plot = home.groups.find((g) => g.companion === "waveform")!;
    expect(plot.items.map((b) => b.command)).toContain("wave.addTrace");
    // Schematic groups stay first.
    expect(home.groups.some((g) => g.id === "draw")).toBe(true);
    // And the other way round: a compact Schematic group beside a focused plot.
    const wHome = ribbonTabs("waveform", ["schematic", "waveform"]).find((t) => t.id === "home")!;
    expect(wHome.groups.find((g) => g.companion === "schematic")!.items.map((b) => b.command)).toContain("sch.wire");
    // Nothing extra when only one editor is visible.
    expect(ribbonTabs("schematic", ["schematic"]).find((t) => t.id === "home")!.groups.some((g) => g.companion)).toBe(false);
    expect(ribbonTabs("schematic", ["schematic"]).map((t) => t.id)).not.toContain("waveform");
  });

  it("keeps .plt open/save apart from the exports", () => {
    const wave = ribbonTabs("waveform").find((t) => t.id === "waveform")!;
    expect(wave.groups.find((g) => g.id === "export")!.items.map((b) => b.command)).not.toContain("wave.openPlt");
    expect(wave.groups.find((g) => g.id === "plotSettings")!.items.map((b) => b.command)).toEqual(["wave.savePlt", "wave.openPlt"]);
  });

  it("puts Component… as a big button and the basic parts in Insert", () => {
    const insert = ribbonTabs("schematic").find((t) => t.id === "insert")!;
    const items = insert.groups.flatMap((g) => g.items);
    expect(items.find((b) => b.command === "sch.component")?.size).toBe("large");
    for (const id of ["sch.resistor", "sch.capacitor", "sch.inductor", "sch.diode", "sch.voltage", "sch.current", "sch.ground", "sch.netname", "sch.comment", "sch.directive"]) {
      expect(items.some((b) => b.command === id), id).toBe(true);
    }
  });

  it("has Save, Undo, Redo, Run in the Quick Access Toolbar, per editor", () => {
    expect(quickAccess("schematic").map((b) => b.command)).toEqual(["file.save", "sch.undo", "sch.redo", "sim.run"]);
    expect(quickAccess("waveform").map((b) => b.command)).toEqual(["file.save", "wave.undo", "wave.redo", "sim.run"]);
  });

  it("gives every group a label and colors primary commands semantically", () => {
    for (const ctx of [null, "schematic", "symbol", "waveform", "netlist"] as const) for (const t of ribbonTabs(ctx)) for (const g of t.groups) expect(g.label).toBeTruthy();
    expect(iconStyle("sim.run").color).toBe("#107c10");
    expect(iconStyle("sim.stop").color).toBe("#d13438");
    expect(iconStyle("sch.delete").color).toBe("#d13438");
  });

  it("has the three plot style buttons on the Waveform tab and keeps every action in the ribbon", () => {
    const wave = ribbonTabs("waveform").find((t) => t.id === "waveform")!;
    const ids = wave.groups.flatMap((g) => g.items.map((b) => b.command));
    for (const id of ["wave.plotTheme.app", "wave.plotTheme.classic", "wave.plotTheme.publication"]) expect(ids).toContain(id);
    const all = allRibbonCommands();
    // De-slop removes text, never actions (REQUIREMENTS rule 10).
    for (const id of [
      "wave.addTrace", "wave.deleteMode", "wave.selectSteps", "wave.grid", "wave.placeCursor", "sch.directive",
      "sim.settings", "view.toggleTheme", "view.windowTabs", "view.statusbar", "app.colorPreferences",
      "file.printMonochrome", "app.commandPalette", "view.classicToolbar", "sch.upToParent",
    ]) expect(all, id).toContain(id);
  });

  it("shows each command once per editor's tab set", () => {
    for (const ctx of [null, "schematic", "symbol", "waveform", "netlist"] as const) {
      for (const t of ribbonTabs(ctx)) {
        const ids = t.groups.flatMap((g) => g.items.map((b) => b.command));
        expect(ids.length, `${ctx}/${t.id}`).toBe(new Set(ids).size);
      }
    }
  });

  it("binds Ctrl+F1 to collapse the ribbon", async () => {
    const { keysFor } = await import("../../commands/keymap");
    expect(keysFor("view.ribbon")).toContain("Ctrl+F1");
  });
});

describe("active tool and hint bar", () => {
  const info = (p: Partial<ModeInfo>): ModeInfo => ({ kind: "none", label: "Ready", floating: false, started: false, ...p });
  it("maps editor modes to ribbon commands", () => {
    expect(activeToolCommand(info({}))).toBeNull();
    expect(activeToolCommand(info({ kind: "wire" }))).toBe("sch.wire");
    expect(activeToolCommand(info({ kind: "place", place: "symbol", placeName: "res" }))).toBe("sch.resistor");
    expect(activeToolCommand(info({ kind: "place", place: "symbol", placeName: "OpAmps\\opamp2" }))).toBe("sch.component");
    expect(activeToolCommand(info({ kind: "place", place: "flag", placeName: "0" }))).toBe("sch.ground");
    expect(activeToolCommand(info({ kind: "move" }), "sym")).toBe("sym.move");
  });
  it("explains each mode with its keys", () => {
    const key = (c: string) => ({ "sch.rotate": "Ctrl+R", "sch.mirror": "Ctrl+E" })[c] ?? "";
    expect(modeHint(info({ kind: "wire" }), key).hint).toBe("Click to start · Esc to exit");
    const place = modeHint(info({ kind: "place", label: "Place res", floating: true }), key);
    expect(place.mode).toBe("Place res");
    expect(place.hint).toContain("Ctrl+R rotate");
    expect(place.hint).toContain("Esc");
    expect(modeHint(info({}), key).active).toBe(false);
  });
  it("keeps every hint to a few words, and says when placing also runs", () => {
    const key = () => "";
    const text = modeHint(info({ kind: "place", label: "Place directive", place: "text", placeName: "directive", floating: true }), key);
    expect(text.hint).toMatch(/Esc to cancel/);
    const run = modeHint(info({ kind: "place", label: "Place directive", place: "text", placeName: "directive", floating: true, placeThen: "start the simulation" }), key);
    expect(run.hint).toMatch(/Click to place it and start the simulation/);
    expect(modeHint(info({ kind: "place", label: "Place res", place: "symbol", floating: true }), key).hint).toMatch(/Esc to stop/);
    const kinds: Partial<ModeInfo>[] = [{}, { kind: "wire" }, { kind: "wire", started: true }, { kind: "move" }, { kind: "move", floating: true }, { kind: "delete" }, { kind: "zoomArea" }, { kind: "draw", shape: "ARC" }];
    for (const p of kinds) expect(modeHint(info(p), key).hint.split(/\s+/).length, JSON.stringify(p)).toBeLessThanOrEqual(10);
    expect(modeHint(info({}), key, true).hint).toBe("Click a wire or part · Esc to exit");
  });
});

describe("ribbon component", () => {
  let host: HTMLDivElement | null = null;
  afterEach(() => {
    host?.remove();
    host = null;
  });

  it("runs the command of a clicked button and switches tabs", async () => {
    const { Ribbon } = await import("./Ribbon");
    const spy = vi.fn();
    registerCommands([{ id: "app.settings", title: "Settings…", category: "Tools", context: "global", run: spy }]);
    host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    await act(async () => root.render(<Ribbon />));
    // Home tab with no document: New/Open groups.
    expect(host.querySelector('[data-command="file.new"]')).not.toBeNull();
    const tools = host.querySelector<HTMLButtonElement>('[data-tab="tools"]')!;
    await act(async () => tools.click());
    const btn = host.querySelector<HTMLButtonElement>('.rb-body [data-command="app.settings"]')!;
    expect(btn.textContent).toContain("Settings");
    await act(async () => btn.click());
    expect(spy).toHaveBeenCalledTimes(1);
    // Every visible group has a label along its bottom.
    const labels = [...host.querySelectorAll(".rb-group-label")].map((e) => e.textContent);
    expect(labels).toContain("Options");
    await act(async () => root.unmount());
    expect(allCommands().length).toBeGreaterThan(50);
  });
});

describe("ribbon icons and tooltips (P0-10)", () => {
  it("gives every ribbon button an icon, a label and a description", async () => {
    const { describe: describeCommand } = await import("../../commands/registry");
    const { officeIcon } = await import("./officeIcons");
    for (const ctx of [null, "schematic", "symbol", "waveform", "netlist"] as const) {
      for (const t of ribbonTabs(ctx))
        for (const g of t.groups)
          for (const b of g.items) {
            const icon = b.icon ?? getCommand(b.command)?.icon ?? officeIcon(b.command);
            expect(icon, `${t.id}/${g.id}/${b.command}`).toBeTruthy();
            expect(b.label ?? getCommand(b.command)?.title, b.command).toBeTruthy();
            expect(describeCommand(b.command), b.command).toBeTruthy();
          }
    }
  });

  it("draws the common commands as multi-coloured pictures", async () => {
    const { officeIcon } = await import("./officeIcons");
    const { renderToStaticMarkup } = await import("react-dom/server");
    for (const id of ["file.open", "file.save", "sim.run", "sim.stop", "sch.undo", "sch.wire", "sch.component", "sch.zoomFit", "app.settings", "help.contents", "file.print"]) {
      const Pic = officeIcon(id)!;
      expect(Pic, id).toBeTruthy();
      const svg = renderToStaticMarkup(<Pic size={32} />);
      const colours = new Set([...svg.matchAll(/(?:fill|stroke)="(#[0-9a-fA-F]{3,6})"/g)].map((m) => m[1].toLowerCase()));
      expect(colours.size, `${id}: ${[...colours].join(" ")}`).toBeGreaterThanOrEqual(2);
    }
  });

  it("draws every ribbon and Quick Access button as a multi-coloured picture", async () => {
    const { officeIcon } = await import("./officeIcons");
    const { renderToStaticMarkup } = await import("react-dom/server");
    const bad: string[] = [];
    for (const ctx of [null, "schematic", "symbol", "waveform", "netlist"] as const) {
      const buttons = [...ribbonTabs(ctx).flatMap((t) => t.groups.flatMap((g) => g.items)), ...quickAccess(ctx)];
      for (const b of buttons) {
        const own = b.icon ?? getCommand(b.command)?.icon;
        const Pic = (own && (own as { multicolor?: boolean }).multicolor ? own : officeIcon(b.command)) as ((p: { size?: number }) => JSX.Element) | undefined;
        if (!Pic) {
          bad.push(`${b.command} (no picture)`);
          continue;
        }
        const svg = renderToStaticMarkup(<Pic size={32} />);
        const colours = new Set([...svg.matchAll(/(?:fill|stroke)="(#[0-9a-fA-F]{3,6})"/g)].map((m) => m[1].toLowerCase()));
        if (colours.size < 2) bad.push(`${b.command} (${colours.size} colour)`);
      }
    }
    expect([...new Set(bad)]).toEqual([]);
  });

  it("keeps a disabled button's icon in colour", async () => {
    const { RibbonButtonView } = await import("./Ribbon");
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    await act(async () => root.render(<RibbonButtonView b={{ command: "file.save", size: "large" }} ctx={null} tool={null} />));
    const btn = host.querySelector<HTMLButtonElement>("button")!;
    expect(btn.disabled).toBe(true);
    // The picture keeps its own colours: no greyscale filter, only the CSS fade.
    expect(btn.querySelector("svg")!.getAttribute("data-office-icon")).not.toBeNull();
    expect(btn.querySelector(".ts-color-ic")!.getAttribute("style") ?? "").not.toMatch(/grayscale/);
    await act(async () => root.unmount());
    host.remove();
  });
});

describe("ribbon groups fold from the right in a narrow window (G-04)", () => {
  it("folds as few groups as needed", async () => {
    const { groupsToFold } = await import("./Ribbon");
    const w = [100, 200, 150, 120];
    expect(groupsToFold(w, 1000, 70)).toBe(0);
    expect(groupsToFold(w, 570, 70)).toBe(0);
    expect(groupsToFold(w, 569, 70)).toBe(1);
    expect(groupsToFold(w, 310, 70)).toBe(3);
    expect(groupsToFold(w, 10, 70)).toBe(4);
  });
});
