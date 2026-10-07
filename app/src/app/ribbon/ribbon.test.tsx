// @vitest-environment jsdom
import { act } from "react";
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
  it("only references registered commands", () => {
    const missing = allRibbonCommands().filter((id) => !getCommand(id));
    expect(missing).toEqual([]);
  });

  it("has the Office tab set, with a contextual Waveform tab", () => {
    expect(ribbonTabs("schematic").map((t) => t.label)).toEqual(["Home", "Insert", "Simulate", "View", "Tools"]);
    const wave = ribbonTabs("waveform");
    expect(wave.map((t) => t.id)).toContain("waveform");
    expect(wave.find((t) => t.id === "waveform")?.contextual).toBe("waveform");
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
    expect(modeHint(info({ kind: "wire" }), key).hint).toMatch(/Click to start a wire/);
    const place = modeHint(info({ kind: "place", label: "Place res", floating: true }), key);
    expect(place.mode).toBe("Place res");
    expect(place.hint).toContain("Ctrl+R rotate");
    expect(place.hint).toContain("Esc");
    expect(modeHint(info({}), key).active).toBe(false);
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
