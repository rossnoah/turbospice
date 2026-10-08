// @vitest-environment jsdom
/**
 * Keyboard profiles: every profile on every platform is conflict-free,
 * binds only real commands, follows the platform's conventions, and the
 * LTspice profiles bind every LTspice key from docs/parity/ACTIONS.md.
 */
import { beforeAll, beforeEach, describe, expect, it } from "vitest";
import { appCommands } from "../app/appCommands";
import { netlistCommands } from "../netlist";
import { schematicCommands } from "../schematic";
import { renderCommands } from "../schematic/renderSettings";
import { DEFAULT_SETTINGS, normalizeSettings, settings, updateSettings } from "../settings/settings";
import { symbolCommands } from "../symbol/commands";
import { waveCommands } from "../waveform";
import { menuFor, type MenuItemSpec } from "../app/menuSpec";
import { activeConflicts, conflictingBindings, effectiveBindings, findConflicts, formatKey, menuKey, presetBindings, RESERVED_SAME_MEANING, reservedChord, resolveConflict, resolveKey, setBinding, takeKeyOff, toAccelerator, type Binding } from "./keymap";
import { parseKeymap, serializeKeymap } from "./keymapFile";
import { LTSPICE_ACTIONS, plannedCommandIds } from "./ltspiceActions";
import { PROFILE_IDS, type Platform } from "./presets";
import { getCommand, registerCommands, type Context } from "./registry";

const PLATFORMS: Platform[] = ["mac", "windows", "linux"];

beforeAll(() => {
  registerCommands(appCommands());
  registerCommands(schematicCommands(() => null));
  registerCommands(waveCommands(() => null));
  registerCommands(netlistCommands(() => null));
  registerCommands(symbolCommands(() => null, () => null));
  registerCommands(renderCommands(() => null));
});

beforeEach(() => settings.set(structuredClone(DEFAULT_SETTINGS)));

const keysOf = (b: Binding[], ctx: string, cmd: string) => b.find((x) => x.context === ctx && x.command === cmd)?.keys ?? [];
const cmdAt = (b: Binding[], ctx: string, key: string) => b.filter((x) => x.context === ctx && x.keys.includes(key)).map((x) => x.command);

describe.each(PROFILE_IDS)("profile %s", (profile) => {
  it.each(PLATFORMS)("has no key conflicts within a context on %s", (platform) => {
    const b = presetBindings(profile, platform);
    expect(findConflicts(b).map((c) => `${c.context} ${c.key}: ${c.bindings.map((x) => x.command).join(" / ")}`)).toEqual([]);
  });

  it.each(PLATFORMS)("binds only known commands on %s", (platform) => {
    const planned = plannedCommandIds();
    const unknown = presetBindings(profile, platform)
      .filter((b) => b.keys.length && !getCommand(b.command) && !planned.has(b.command) && b.command !== "file.exit")
      .map((b) => b.command);
    expect(unknown).toEqual([]);
  });

  it.each(PLATFORMS)("avoids OS-reserved chords on %s", (platform) => {
    const bad = presetBindings(profile, platform).flatMap((b) => b.keys.filter((k) => reservedChord(k, platform) && RESERVED_SAME_MEANING[k] !== b.command).map((k) => `${b.command} ${k}`));
    expect(bad).toEqual([]);
  });

  it("gives every modified key a native menu accelerator", () => {
    for (const b of presetBindings(profile, "windows")) for (const k of b.keys) if (/^(Ctrl|Alt)\+/.test(k)) expect(toAccelerator(k), k).toMatch(/^(CmdOrCtrl|Alt|Ctrl)/);
  });
});

describe("native menu accelerators match the in-app bindings", () => {
  const menuCommands = (ctx: Context | null): string[] => {
    const out: string[] = [];
    const walk = (items: MenuItemSpec[]) => {
      for (const it of items) {
        if ("command" in it) out.push(it.command);
        else if ("submenu" in it) walk(it.items);
      }
    };
    for (const m of menuFor(ctx)) walk(m.items);
    return out;
  };
  it.each(PROFILE_IDS.flatMap((p) => PLATFORMS.map((pl) => [p, pl] as const)))("%s on %s", (profile, platform) => {
    const b = presetBindings(profile, platform);
    const wrong: string[] = [];
    let shown = 0;
    for (const ctx of [null, "schematic", "symbol", "waveform", "netlist"] as (Context | null)[]) {
      const here: Context = ctx ?? "global";
      for (const id of menuCommands(ctx)) {
        const { key, accelerator } = menuKey(id, here, b);
        if (!key) continue;
        shown++;
        // The key the menu shows runs the same command in the editor.
        if (resolveKey(b, here, key) !== id) wrong.push(`${here}: ${id} shows ${key} which runs ${resolveKey(b, here, key)}`);
        if (accelerator && !/^(CmdOrCtrl|Ctrl|Alt|Shift|F\d)/.test(accelerator)) wrong.push(`${id}: bad accelerator ${accelerator}`);
      }
    }
    expect(wrong).toEqual([]);
    expect(shown).toBeGreaterThan(20);
  });

  it("shows ⌘-accelerators on macOS from the same canonical key", () => {
    const b = presetBindings("turbospice", "mac");
    expect(menuKey("sch.redo", "schematic", b)).toEqual({ key: "Ctrl+Shift+Z", accelerator: "CmdOrCtrl+Shift+Z" });
    expect(menuKey("sch.redo", "schematic", presetBindings("turbospice", "windows"))).toEqual({ key: "Ctrl+Y", accelerator: "CmdOrCtrl+Y" });
    expect(menuKey("app.settings", "global", b).accelerator).toBe("CmdOrCtrl+Comma");
    expect(menuKey("file.close", "global", b).accelerator).toBe("CmdOrCtrl+W");
    // LTspice's symbol editor gives Ctrl+W to Attribute Window, so Close shows no accelerator there.
    expect(menuKey("file.close", "symbol", presetBindings("ltspice26", "windows")).key).toBeUndefined();
  });
});

describe("LTspice profiles bind every LTspice key in ACTIONS.md", () => {
  const keyActions = LTSPICE_ACTIONS.filter((a) => a.kind === "key" && a.command && !a.exclude);
  it.each(["windows", "linux"] as Platform[])("LTspice 26 and classic on %s", (platform) => {
    const lt26 = presetBindings("ltspice26", platform);
    const classic = presetBindings("ltspiceClassic", platform);
    const missing: string[] = [];
    for (const a of keyActions) {
      if (!getCommand(a.command!)) continue; // planned commands have no key to dispatch yet
      const has = (b: Binding[], key?: string) => !key || b.some((x) => x.command === a.command && (x.context === a.context || x.context === "global") && x.keys.includes(key));
      if (!has(lt26, a.key)) missing.push(`26: ${a.ltspice} ${a.key}`);
      if (!has(classic, a.classic)) missing.push(`classic: ${a.ltspice} ${a.classic}`);
    }
    expect(missing).toEqual([]);
  });

  it("moves macOS-reserved LTspice chords to free ones on macOS", () => {
    expect(keysOf(presetBindings("ltspice26", "mac"), "waveform", "wave.reloadPlt")).toEqual(["Ctrl+Shift+Space"]);
    expect(keysOf(presetBindings("ltspiceClassic", "mac"), "schematic", "sim.stop")).toEqual(["Control+H"]);
  });
});

describe("TurboSpice profile: platform conventions", () => {
  it("redoes with ⇧⌘Z on macOS and Ctrl+Y elsewhere", () => {
    for (const ctx of ["schematic", "symbol", "waveform", "netlist"]) {
      const redo = ctx === "schematic" ? "sch.redo" : ctx === "symbol" ? "sym.redo" : ctx === "waveform" ? "wave.redo" : "net.redo";
      expect(keysOf(presetBindings("turbospice", "mac"), ctx, redo)).toEqual(["Ctrl+Shift+Z"]);
      expect(keysOf(presetBindings("turbospice", "windows"), ctx, redo)).toEqual(["Ctrl+Y", "Ctrl+Shift+Z"]);
      expect(keysOf(presetBindings("turbospice", "linux"), ctx, redo)).toContain("Ctrl+Y");
    }
    expect(formatKey("Ctrl+Shift+Z", "mac")).toBe("⇧⌘Z");
    expect(formatKey("Ctrl+Y", "windows")).toBe("Ctrl+Y");
  });

  it("quits with ⌘Q / Ctrl+Q, closes with ⌘W, opens settings with ⌘,", () => {
    const mac = presetBindings("turbospice", "mac");
    const win = presetBindings("turbospice", "windows");
    const linux = presetBindings("turbospice", "linux");
    expect(keysOf(mac, "global", "file.exit")).toEqual(["Ctrl+Q"]);
    expect(keysOf(linux, "global", "file.exit")).toEqual(["Ctrl+Q"]);
    expect(keysOf(win, "global", "file.exit")).toEqual([]);
    expect(keysOf(win, "global", "file.close")).toEqual(["Ctrl+W", "Ctrl+F4"]);
    expect(keysOf(mac, "global", "file.close")).toEqual(["Ctrl+W"]);
    expect(keysOf(mac, "global", "app.settings")).toEqual(["Ctrl+,"]);
    expect(formatKey("Ctrl+,", "mac")).toBe("⌘,");
    expect(keysOf(mac, "global", "help.contents")).toContain("Ctrl+Shift+/");
    // Ctrl+W closes everywhere: the symbol editor's attribute window moves off it.
    expect(cmdAt(mac, "symbol", "Ctrl+W")).toEqual([]);
  });

  it("keeps LTspice 26's one-key tools and adds Select All and Ctrl+D", () => {
    const b = presetBindings("turbospice", "windows");
    expect(cmdAt(b, "schematic", "W")).toEqual(["sch.wire"]);
    expect(cmdAt(b, "schematic", "R")).toEqual(["sch.resistor"]);
    expect(cmdAt(b, "schematic", "Ctrl+A")).toEqual(["sch.selectAll"]);
    expect(cmdAt(b, "schematic", "Ctrl+D")).toEqual(["sch.duplicate"]);
    expect(cmdAt(b, "waveform", "Ctrl+Y")).toEqual(["wave.redo"]);
    expect(cmdAt(b, "waveform", "Y")).toEqual(["wave.autorangeY"]);
  });

  it.each(PLATFORMS)("uses the native clipboard keys on %s: Ctrl+C copies, Ctrl+D duplicates (G-02)", (platform) => {
    const b = presetBindings("turbospice", platform);
    expect(cmdAt(b, "schematic", "Ctrl+C")).toEqual(["sch.copy"]);
    expect(cmdAt(b, "schematic", "Ctrl+X")).toEqual(["sch.cut"]);
    expect(cmdAt(b, "schematic", "Ctrl+V")).toEqual(["sch.paste"]);
    expect(cmdAt(b, "schematic", "Ctrl+D")).toEqual(["sch.duplicate"]);
    expect(cmdAt(b, "symbol", "Ctrl+C")).toEqual(["sym.copy"]);
    expect(cmdAt(b, "symbol", "Ctrl+X")).toEqual(["sym.cut"]);
    expect(cmdAt(b, "symbol", "Ctrl+V")).toEqual(["sym.paste"]);
    expect(cmdAt(b, "symbol", "Ctrl+D")).toEqual(["sym.duplicate"]);
    expect(cmdAt(b, "waveform", "Ctrl+C")).toEqual(["wave.copyImage"]);
    expect(cmdAt(b, "waveform", "Ctrl+D")).toEqual(["wave.duplicate"]);
    // The LTspice profiles keep LTspice's Ctrl+C = Duplicate.
    expect(cmdAt(presetBindings("ltspice26", platform), "schematic", "Ctrl+C")).toEqual(["sch.duplicate"]);
    expect(cmdAt(presetBindings("ltspiceClassic", platform), "schematic", "Ctrl+C")).toEqual([]);
  });

  it("follows the platform for find next, grid, ribbon and stop (G-02 audit)", () => {
    const mac = presetBindings("turbospice", "mac");
    const win = presetBindings("turbospice", "windows");
    const linux = presetBindings("turbospice", "linux");
    // ⌘G is Find Next on macOS, F3 elsewhere; the grid moves to ⌘' / Ctrl+'.
    expect(cmdAt(mac, "global", "Ctrl+G")).toEqual(["edit.findNext"]);
    expect(cmdAt(mac, "global", "Ctrl+Shift+G")).toEqual(["edit.findPrevious"]);
    expect(cmdAt(win, "global", "F3")).toEqual(["edit.findNext"]);
    expect(cmdAt(linux, "global", "Shift+F3")).toEqual(["edit.findPrevious"]);
    for (const b of [mac, win, linux]) {
      expect(cmdAt(b, "schematic", "Ctrl+'")).toEqual(["sch.grid"]);
      expect(cmdAt(b, "symbol", "Ctrl+'")).toEqual(["sym.grid"]);
      expect(cmdAt(b, "waveform", "Ctrl+'")).toEqual(["wave.grid"]);
      expect(cmdAt(b, "schematic", "Ctrl+G")).toEqual([]);
    }
    expect(keysOf(mac, "netlist", "net.gotoLine")).toEqual(["Control+G"]);
    expect(keysOf(win, "netlist", "net.gotoLine")).toEqual(["Ctrl+G"]);
    // Office: ⌥⌘R on the Mac, Ctrl+F1 on Windows.
    expect(keysOf(mac, "global", "view.ribbon")).toEqual(["Ctrl+Alt+R"]);
    expect(keysOf(win, "global", "view.ribbon")).toEqual(["Ctrl+F1"]);
    // ⌘. stops on macOS.
    expect(keysOf(mac, "schematic", "sim.stop")).toContain("Ctrl+.");
    expect(keysOf(win, "schematic", "sim.stop")).not.toContain("Ctrl+.");
    expect(keysOf(win, "global", "window.nextTab")).toContain("Ctrl+PageDown");
    expect(keysOf(mac, "global", "window.nextTab")).not.toContain("Ctrl+PageDown");
  });

  it.each(PLATFORMS)("makes Ctrl+A Select All in the schematic and symbol editors on %s", (platform) => {
    const b = presetBindings("turbospice", platform);
    expect(cmdAt(b, "schematic", "Ctrl+A")).toEqual(["sch.selectAll"]);
    expect(cmdAt(b, "symbol", "Ctrl+A")).toEqual(["sym.selectAll"]);
    expect(keysOf(b, "symbol", "sym.attributes")).toEqual(["Ctrl+Shift+A"]);
  });
});

describe("Windows-only keys stay off macOS", () => {
  it.each(PROFILE_IDS)("%s has no Insert, Shift+Delete cut or Alt+Backspace undo on macOS", (profile) => {
    const mac = presetBindings(profile, "mac");
    const bad = mac.flatMap((b) => b.keys.filter((k) => /Insert$/.test(k) || (k === "Shift+Delete" && b.command.endsWith(".cut")) || (k === "Alt+Backspace" && b.command.endsWith(".undo"))).map((k) => `${b.context} ${b.command} ${k}`));
    expect(bad).toEqual([]);
    expect(keysOf(mac, "global", "help.contents")).toContain("Ctrl+Shift+/");
  });

  it("keeps them on Windows", () => {
    const win = presetBindings("ltspice26", "windows");
    expect(keysOf(win, "schematic", "sch.paste")).toContain("Shift+Insert");
    expect(keysOf(win, "schematic", "sch.undo")).toContain("Alt+Backspace");
    expect(keysOf(presetBindings("turbospice", "windows"), "schematic", "sch.copy")).toContain("Ctrl+Insert");
  });
});

describe("moving a key takes it off the clashing context", () => {
  it("moves Alt+R in the waveform viewer off the waveform's Run, not the schematic's", () => {
    updateSettings({ keymapPreset: "ltspice26" });
    const clash = conflictingBindings("waveform", "Alt+R", "wave.addTrace");
    expect(clash).toEqual([{ context: "waveform", command: "sim.run" }]);
    takeKeyOff(clash, "Alt+R");
    setBinding("waveform", "wave.addTrace", ["A", "Alt+R"]);
    const b = effectiveBindings();
    expect(keysOf(b, "schematic", "sim.run")).toEqual(["Alt+R"]);
    expect(keysOf(b, "netlist", "sim.run")).toEqual(["Alt+R"]);
    expect(keysOf(b, "waveform", "sim.run")).toEqual([]);
    expect(activeConflicts()).toEqual([]);
  });

  it("a global key clashes with the same key in every editor", () => {
    updateSettings({ keymapPreset: "ltspice26" });
    const clash = conflictingBindings("global", "Alt+R", "file.new");
    expect(clash.map((c) => c.context).sort()).toEqual(["netlist", "schematic", "waveform"]);
  });
});

describe("KiCad profile", () => {
  const b = presetBindings("kicad", "windows");
  it("uses eeschema's hotkeys where we have the action", () => {
    const want: [string, string, string][] = [
      ["schematic", "A", "sch.component"],
      ["schematic", "P", "sch.ground"],
      ["schematic", "W", "sch.wire"],
      ["schematic", "L", "sch.netname"],
      ["schematic", "T", "sch.comment"],
      ["schematic", "E", "sch.editSelection"],
      ["schematic", "R", "sch.rotate"],
      ["schematic", "X", "sch.mirror"],
      ["schematic", "M", "sch.move"],
      ["schematic", "G", "sch.drag"],
      ["schematic", "Delete", "sch.delete"],
      ["schematic", "Ctrl+D", "sch.duplicate"],
      ["schematic", "Home", "sch.zoomFit"],
      ["schematic", "Ctrl+Y", "sch.redo"],
      ["schematic", "Alt+Backspace", "sch.upToParent"],
      ["symbol", "P", "sym.addPin"],
      ["waveform", "R", "sim.run"],
      ["global", "Ctrl+F1", "help.cheatSheet"],
    ];
    for (const [ctx, key, cmd] of want) expect(cmdAt(b, ctx, key), `${ctx} ${key}`).toEqual([cmd]);
  });

  it("never gives KiCad's own keys to other commands", () => {
    for (const k of ["V", "U", "F", "C", "D", "S", "Space"]) expect(cmdAt(b, "schematic", k), k).toEqual([]);
  });

  it("keeps TurboSpice keys for commands KiCad doesn't have", () => {
    expect(cmdAt(b, "schematic", ".")).toEqual(["sch.directive"]);
    expect(cmdAt(b, "schematic", "Alt+R")).toEqual(["sim.run"]);
  });

  it("uses ⇧⌘Z for redo on macOS", () => {
    expect(keysOf(presetBindings("kicad", "mac"), "schematic", "sch.redo")).toEqual(["Ctrl+Shift+Z"]);
  });
});

describe("overrides, conflicts and files", () => {
  it("overrides sit on top of any profile", () => {
    const o = [{ context: "schematic", command: "sch.wire", keys: ["F3"] }];
    for (const p of PROFILE_IDS) expect(keysOf(effectiveBindings(p, o, "windows"), "schematic", "sch.wire")).toEqual(["F3"]);
  });

  it("detects a conflict made by an override and resolves it", () => {
    updateSettings({ keymapPreset: "turbospice", keyOverrides: [] });
    setBinding("schematic", "sch.capacitor", ["C", "W"]);
    const c = activeConflicts();
    expect(c.map((x) => `${x.context} ${x.key}`)).toEqual(["schematic W"]);
    resolveConflict(c[0], { context: "schematic", command: "sch.capacitor" });
    expect(activeConflicts()).toEqual([]);
    expect(keysOf(effectiveBindings(), "schematic", "sch.wire")).toEqual([]);
    expect(keysOf(effectiveBindings(), "schematic", "sch.capacitor")).toEqual(["C", "W"]);
  });

  it("flags a context key hiding a different global command", () => {
    const c = findConflicts([
      { context: "global", command: "file.save", keys: ["Ctrl+S"] },
      { context: "schematic", command: "sch.wire", keys: ["Ctrl+S"] },
    ]);
    expect(c).toHaveLength(1);
  });

  it("exports and imports a profile with overrides as JSON", () => {
    const text = serializeKeymap({ keymapPreset: "kicad", keyOverrides: [{ context: "schematic", command: "sch.wire", keys: ["F3"] }] });
    const json = JSON.parse(text);
    expect(json.format).toBe("turbospice-keys");
    expect(json.profile).toBe("kicad");
    expect(json.bindings.schematic["sch.wire"]).toEqual(["F3"]);
    expect(parseKeymap(text)).toEqual({ keymapPreset: "kicad", keyOverrides: [{ context: "schematic", command: "sch.wire", keys: ["F3"] }] });
  });

  it("imports the old v1 file and a bindings-only file", () => {
    expect(parseKeymap(JSON.stringify({ format: "turbospice-keys", preset: "classic", overrides: [] })).keymapPreset).toBe("ltspiceClassic");
    expect(parseKeymap(JSON.stringify({ format: "turbospice-keys", preset: "default", overrides: [] })).keymapPreset).toBe("ltspice26");
    const k = parseKeymap(JSON.stringify({ format: "turbospice-keys", bindings: { schematic: { "sch.wire": ["F3"], "sch.resistor": ["R"] } } }));
    expect(k.keymapPreset).toBe("turbospice");
    expect(k.keyOverrides).toEqual([{ context: "schematic", command: "sch.wire", keys: ["F3"] }]);
    expect(() => parseKeymap("{}")).toThrow();
    // Overrides with an unknown context are dropped.
    expect(parseKeymap(JSON.stringify({ format: "turbospice-keys", profile: "kicad", overrides: [{ context: "nowhere", command: "x", keys: [] }] })).keyOverrides).toEqual([]);
  });

  it("migrates the old preset ids and defaults to TurboSpice", () => {
    expect(normalizeSettings({ keymapPreset: "default" }).keymapPreset).toBe("ltspice26");
    expect(normalizeSettings({ keymapPreset: "classic" }).keymapPreset).toBe("ltspiceClassic");
    expect(normalizeSettings({ keymapPreset: "nonsense" }).keymapPreset).toBe("turbospice");
    expect(normalizeSettings({}).keymapPreset).toBe("turbospice");
    expect(normalizeSettings({}).keymapChosen).toBe(false);
  });

  it("treats settings saved before the first-run choice as already chosen", () => {
    expect(normalizeSettings({ keymapPreset: "default", keyOverrides: [{ context: "schematic", command: "sch.wire", keys: ["F3"] }] }).keymapChosen).toBe(true);
    expect(normalizeSettings({ keymapPreset: "classic" }).keymapChosen).toBe(true);
    expect(normalizeSettings({ keyOverrides: [{ context: "schematic", command: "sch.wire", keys: ["F3"] }] }).keymapChosen).toBe(true);
    expect(normalizeSettings({ keymapPreset: "turbospice", keymapChosen: false }).keymapChosen).toBe(false);
  });
});
