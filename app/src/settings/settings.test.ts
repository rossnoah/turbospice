// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import { searchPanes, type SettingsPane } from "./panes";
import { bridgeSettingsStorage, installSettingsFile, parseSettingsFile, serializeSettings, type SettingsStorage } from "./persist";
import { formatModified, orderedRecent, recentLabels, shortDir } from "./recent";
import {
  addRecentFile,
  DEFAULT_SETTINGS,
  defineSettings,
  expandPath,
  iecSymDir,
  libArgs,
  isShippedLibraryPath,
  normalizeSettings,
  setBundledSymDir,
  setSymbolStyle,
  settings,
  updateSettings,
} from "./settings";

beforeEach(() => {
  settings.set(structuredClone(DEFAULT_SETTINGS));
});

describe("namespaced settings", () => {
  it("merges stored values over defaults and resets", () => {
    const ns = defineSettings("drafting-test", { ortho: true, undoDepth: 100 });
    expect(ns.get()).toEqual({ ortho: true, undoDepth: 100 });
    ns.set({ ortho: false });
    expect(ns.get()).toEqual({ ortho: false, undoDepth: 100 });
    expect(settings.get().ext["drafting-test"]).toEqual({ ortho: false });
    ns.reset();
    expect(ns.get().ortho).toBe(true);
    // Same namespace, same object.
    expect(defineSettings("drafting-test", { ortho: true, undoDepth: 100 })).toBe(ns);
  });

  it("fills new fields when older settings are loaded", () => {
    const s = normalizeSettings({ theme: "dark", recentFiles: ["/a.asc"] });
    expect(s.theme).toBe("dark");
    expect(s.symbolStyle).toBe("ansi");
    expect(s.pinnedRecent).toEqual([]);
    expect(s.ext).toEqual({});
  });

  it("recognises files of the shipped symbol library", () => {
    const b = "/Apps/TurboSpice/library/sym";
    expect(isShippedLibraryPath("/Apps/TurboSpice/library/sym/OpAmps/opamp.asy", b)).toBe(true);
    expect(isShippedLibraryPath("/Apps/TurboSpice/library/sym-iec/res.asy", b)).toBe(true);
    expect(isShippedLibraryPath("C:\\Apps\\TurboSpice\\library\\sym\\res.asy", "C:\\Apps\\TurboSpice\\library\\sym")).toBe(true);
    expect(isShippedLibraryPath("/Users/x/sym/opamp.asy", b)).toBe(false);
    expect(isShippedLibraryPath("/Apps/TurboSpice/library/symbols.asy", b)).toBe(false);
    expect(isShippedLibraryPath("/a/opamp.asy", null)).toBe(false);
  });

  it("drops library paths inside the re/extract tree (clean-room rule)", () => {
    const s = normalizeSettings({
      ltspiceLib: "/Users/x/turbo-spice/re/extract/lib/lib",
      ltspiceLibDetected: true,
      symbolPaths: ["/Users/x/syms", "C:\\tree\\re\\extract\\lib\\lib\\sym"],
    });
    expect(s.ltspiceLib).toBe("");
    expect(s.ltspiceLibDetected).toBe(false);
    expect(s.symbolPaths).toEqual(["/Users/x/syms"]);
    expect(normalizeSettings({ ltspiceLib: "/Users/x/Library/LTspice/lib" }).ltspiceLib).toBe("/Users/x/Library/LTspice/lib");
  });
});

describe("settings file", () => {
  const fake = (initial: string | null) => {
    const files = new Map<string, string>();
    if (initial !== null) files.set("/cfg/settings.json", initial);
    const storage: SettingsStorage = {
      path: async () => "/cfg/settings.json",
      read: async (p) => files.get(p) ?? null,
      write: async (p, t) => void files.set(p, t),
    };
    return { files, storage };
  };

  it("migrates from localStorage on first run, then keeps the file in sync", async () => {
    updateSettings({ theme: "dark", recentFiles: ["/x/amp.asc"] });
    const { files, storage } = fake(null);
    const off = await installSettingsFile(storage, 0);
    expect(parseSettingsFile(files.get("/cfg/settings.json")!).theme).toBe("dark");
    updateSettings({ keymapPreset: "ltspiceClassic" });
    await new Promise((r) => setTimeout(r, 5));
    expect(parseSettingsFile(files.get("/cfg/settings.json")!).keymapPreset).toBe("ltspiceClassic");
    off();
  });

  // A fake file system with folders: writes fail when the parent folder is missing (as on disk).
  const fakeFs = () => {
    const dirs = new Set<string>(["/home"]);
    const files = new Map<string, Uint8Array>();
    const parent = (p: string) => p.slice(0, p.lastIndexOf("/"));
    const enoent = (p: string) => new Error(`${p}: No such file or directory (os error 2)`);
    const fs = {
      dirs,
      files,
      fileExists: async (p: string) => files.has(p) || dirs.has(p),
      readFile: async (p: string) => {
        const f = files.get(p);
        if (!f) throw enoent(p);
        return f;
      },
      writeFile: async (p: string, data: Uint8Array) => {
        if (!dirs.has(parent(p))) throw enoent(p);
        files.set(p, data);
      },
      makeDir: async (p: string) => {
        for (let d = p; d && !dirs.has(d); d = parent(d)) dirs.add(d);
      },
    };
    return fs;
  };

  it("creates the config folder and the first settings file on a fresh install", async () => {
    updateSettings({ theme: "dark", keymapPreset: "ltspice26" });
    const fs = fakeFs();
    const path = "/home/Library/Application Support/net.turbospice.TurboSpice/settings.json";
    const warn = console.warn;
    const warnings: unknown[] = [];
    console.warn = (...a: unknown[]) => void warnings.push(a);
    try {
      const off = await installSettingsFile(bridgeSettingsStorage(fs, async () => path), 0);
      expect(fs.dirs.has("/home/Library/Application Support/net.turbospice.TurboSpice")).toBe(true);
      const first = parseSettingsFile(new TextDecoder().decode(fs.files.get(path)!));
      expect(first.theme).toBe("dark");
      expect(first.keymapPreset).toBe("ltspice26");
      // Later changes are saved too, even if the folder disappears meanwhile.
      fs.dirs.delete("/home/Library/Application Support/net.turbospice.TurboSpice");
      updateSettings({ theme: "light" });
      await new Promise((r) => setTimeout(r, 5));
      expect(parseSettingsFile(new TextDecoder().decode(fs.files.get(path)!)).theme).toBe("light");
      off();
    } finally {
      console.warn = warn;
    }
    expect(warnings).toEqual([]);
  });

  it("treats a read that reports a missing file as no file", async () => {
    updateSettings({ theme: "dark" });
    const files = new Map<string, string>();
    const storage: SettingsStorage = {
      path: async () => "/cfg/settings.json",
      read: async (p) => {
        throw new Error(`${p}: No such file or directory (os error 2)`);
      },
      write: async (p, t) => void files.set(p, t),
    };
    const off = await installSettingsFile(storage, 0);
    expect(parseSettingsFile(files.get("/cfg/settings.json")!).theme).toBe("dark");
    off();
  });

  it("does not overwrite a settings file it cannot parse at startup", async () => {
    const { files, storage } = fake("{ not json");
    const warn = console.warn;
    console.warn = () => undefined;
    try {
      const off = await installSettingsFile(storage, 0);
      expect(files.get("/cfg/settings.json")).toBe("{ not json");
      off();
    } finally {
      console.warn = warn;
    }
  });

  it("loads the file over the cached copy", async () => {
    const { storage } = fake(serializeSettings({ ...DEFAULT_SETTINGS, theme: "light", symbolStyle: "iec" }));
    updateSettings({ theme: "dark" });
    const off = await installSettingsFile(storage, 0);
    expect(settings.get().theme).toBe("light");
    expect(settings.get().symbolStyle).toBe("iec");
    off();
  });

  it("survives Export and Import (round trip)", () => {
    updateSettings({ theme: "dark", keyOverrides: [{ context: "schematic", command: "sch.wire", keys: ["F3"] }], ext: { colors: { palette: "classic" } } });
    const text = serializeSettings();
    settings.set(structuredClone(DEFAULT_SETTINGS));
    const back = parseSettingsFile(text);
    expect(back.theme).toBe("dark");
    expect(back.keyOverrides).toEqual([{ context: "schematic", command: "sch.wire", keys: ["F3"] }]);
    expect(back.ext).toEqual({ colors: { palette: "classic" } });
    expect(() => parseSettingsFile("[1,2]")).toThrow();
  });
});

describe("search paths", () => {
  it("expands $VAR, ${VAR}, %VAR% and ~", () => {
    const env = { HOME: "/home/u", LIB: "/opt/lib" };
    expect(expandPath("$HOME/sym", env)).toBe("/home/u/sym");
    expect(expandPath("${LIB}/x", env)).toBe("/opt/lib/x");
    expect(expandPath("%LIB%\\x", env)).toBe("/opt/lib\\x");
    expect(expandPath("~/s", env)).toBe("/home/u/s");
    expect(expandPath("$NOPE/s", env)).toBe("$NOPE/s");
  });

  it("searches enabled folders, your files first", () => {
    updateSettings({ userFilesDir: "/u", symbolPaths: ["/a", "/b"], disabledSymbolPaths: ["/b"], libraryPaths: ["/models"] });
    expect(libArgs()).toEqual({ searchPaths: ["/u", "/a"], libRoot: null, libPaths: ["/models"] });
  });

  it("puts the European (IEC) symbol set in front of ours for the IEC style", () => {
    setBundledSymDir("/app/library/sym");
    expect(iecSymDir()).toBe("/app/library/sym-iec");
    updateSettings({ symbolPaths: ["/mine"] });
    expect(libArgs().searchPaths).toEqual(["/mine"]);
    const before = settings.get().symbolPaths;
    setSymbolStyle("iec");
    expect(settings.get().symbolStyle).toBe("iec");
    // A fresh array so open schematics reload their symbols.
    expect(settings.get().symbolPaths).not.toBe(before);
    expect(libArgs().searchPaths).toEqual(["/mine", "/app/library/sym-iec"]);
    setSymbolStyle("ansi");
    expect(libArgs().searchPaths).toEqual(["/mine"]);
  });
});

describe("recent files", () => {
  it("caps the list at 16 but keeps pinned files", () => {
    updateSettings({ pinnedRecent: ["/p0.asc"], recentFiles: ["/p0.asc"] });
    for (let i = 1; i <= 20; i++) addRecentFile(`/f${i}.asc`);
    const r = settings.get().recentFiles;
    expect(r).toHaveLength(16);
    expect(r).toContain("/p0.asc");
    expect(r[0]).toBe("/f20.asc");
  });

  it("orders pinned files first", () => {
    expect(orderedRecent(["/a", "/b", "/c"], ["/c"])).toEqual(["/c", "/a", "/b"]);
  });

  it("lists each file once", () => {
    expect(orderedRecent(["/x/a.asc", "/x//a.asc", "/b.asc", "/x/a.asc"], [])).toEqual(["/x/a.asc", "/b.asc"]);
  });

  it("shortens the home folder to ~", () => {
    expect(shortDir("/Users/me/Downloads", "/Users/me")).toBe("~/Downloads");
    expect(shortDir("/Users/me", "/Users/me/")).toBe("~");
    expect(shortDir("/Users/meow/x", "/Users/me")).toBe("/Users/meow/x");
    expect(shortDir("/tmp", null)).toBe("/tmp");
  });

  it("formats modified times relative to today", () => {
    const now = new Date(2026, 9, 8, 15, 0).getTime();
    expect(formatModified(new Date(2026, 9, 8, 9, 5).getTime(), now)).toMatch(/^Today /);
    expect(formatModified(new Date(2026, 9, 7, 23, 0).getTime(), now)).toMatch(/^Yesterday /);
    expect(formatModified(new Date(2026, 2, 1).getTime(), now)).not.toMatch(/2026/);
    expect(formatModified(new Date(2024, 2, 1).getTime(), now)).toMatch(/2024/);
  });

  it("tells apart files with the same name by their folder", () => {
    const l = recentLabels(["/w/rev1/amp.asc", "/w/rev2/amp.asc", "/w/x/filter.asc"]);
    expect(l.get("/w/rev1/amp.asc")).toBe("amp.asc — rev1");
    expect(l.get("/w/rev2/amp.asc")).toBe("amp.asc — rev2");
    expect(l.get("/w/x/filter.asc")).toBe("filter.asc");
    const deep = recentLabels(["/a/x/amp.asc", "/b/x/amp.asc"]);
    expect(deep.get("/a/x/amp.asc")).toBe("amp.asc — a/x");
  });
});

describe("settings search", () => {
  const panes: SettingsPane[] = [
    { id: "general", title: "General", keywords: "theme symbol style", searchText: ["Theme", "Symbol style"], render: () => null },
    { id: "paths", title: "Search Paths", keywords: "library folders", searchText: ["Symbol folders", "Library folders"], render: () => null },
  ];
  it("finds panes by title, keywords and setting labels", () => {
    expect(searchPanes("", panes).map((r) => r.pane.id)).toEqual(["general", "paths"]);
    expect(searchPanes("theme", panes).map((r) => r.pane.id)).toEqual(["general"]);
    const sym = searchPanes("symbol", panes);
    expect(sym.map((r) => r.pane.id)).toEqual(["general", "paths"]);
    expect(sym[1].hits).toEqual(["Symbol folders"]);
    expect(searchPanes("zzz", panes)).toEqual([]);
  });
});

describe("repeat tools after use", () => {
  it("follows the keyboard profile unless overridden", async () => {
    const { repeatToolsOn, normalizeSettings } = await import("./settings");
    expect(repeatToolsOn({ repeatTools: "profile", keymapPreset: "turbospice" })).toBe(false);
    expect(repeatToolsOn({ repeatTools: "profile", keymapPreset: "kicad" })).toBe(false);
    expect(repeatToolsOn({ repeatTools: "profile", keymapPreset: "ltspice26" })).toBe(true);
    expect(repeatToolsOn({ repeatTools: "profile", keymapPreset: "ltspiceClassic" })).toBe(true);
    expect(repeatToolsOn({ repeatTools: "on", keymapPreset: "turbospice" })).toBe(true);
    expect(repeatToolsOn({ repeatTools: "off", keymapPreset: "ltspice26" })).toBe(false);
    expect(normalizeSettings({}).repeatTools).toBe("profile");
    expect(normalizeSettings({ repeatTools: "bogus" }).repeatTools).toBe("profile");
  });
});
