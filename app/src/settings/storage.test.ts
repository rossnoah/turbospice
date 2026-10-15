import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { describe, expect, it } from "vitest";
import { adoptLegacyKeys, DEFAULT_SETTINGS, settings, updateSettings } from "./settings";
import { settingsStore } from "./settingsStore";

const SRC = join(__dirname, "..");

/**
 * Who may touch localStorage: the settings module (its synchronous cache),
 * and the analytics usage counters (not the user's data; fine to lose).
 */
const ALLOWED = [/^settings\//, /^app\/analytics\.ts$/];

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((f) => {
    const p = join(dir, f);
    if (statSync(p).isDirectory()) return sources(p);
    return /\.tsx?$/.test(f) && !/\.test\.tsx?$/.test(f) ? [p] : [];
  });
}

describe("where state is kept", () => {
  it("keeps everything that outlives a session in the settings", () => {
    const offenders = sources(SRC)
      .map((p) => relative(SRC, p).replace(/\\/g, "/"))
      .filter((rel) => !ALLOWED.some((a) => a.test(rel)))
      .filter((rel) => /\blocalStorage\b/.test(readFileSync(join(SRC, rel), "utf8")));
    // Use settingsStore() or defineSettings() (src/settings): the settings file
    // survives a web view reset, and Export/Import and Reset cover it.
    expect(offenders).toEqual([]);
  });

  it("folds the old per-store keys into the settings once", () => {
    const m = new Map<string, string>([
      ["tspice.wave.v1", JSON.stringify({ plotTheme: "classic" })],
      ["tspice.web.lastDir", "/home/web/designs"],
      ["tspice.web.alsoDownload", "1"],
      ["unrelated", "x"],
    ]);
    const storage = { getItem: (k: string) => m.get(k) ?? null, removeItem: (k: string) => void m.delete(k) };
    const s = adoptLegacyKeys(structuredClone(DEFAULT_SETTINGS), storage);
    expect(s.ext.waveform).toEqual({ plotTheme: "classic" });
    expect(s.ext.webFiles).toEqual({ lastDir: "/home/web/designs", alsoDownload: 1 });
    expect([...m.keys()]).toEqual(["unrelated"]);
    // An existing namespace wins over a leftover key.
    m.set("tspice.wave.v1", JSON.stringify({ plotTheme: "publication" }));
    expect(adoptLegacyKeys(s, storage).ext.waveform).toEqual({ plotTheme: "classic" });
  });

  it("keeps a settingsStore and the settings in step both ways", () => {
    const store = settingsStore("storeTest", (raw) => ({ n: 1, ...raw }) as { n: number });
    expect(store.get()).toEqual({ n: 1 });
    store.set({ n: 2 });
    expect(settings.get().ext.storeTest).toEqual({ n: 2 });
    // Import, Reset or the settings file loading replace the object.
    updateSettings({ ext: { ...settings.get().ext, storeTest: { n: 3 } } });
    expect(store.get()).toEqual({ n: 3 });
    const ext = { ...settings.get().ext };
    delete ext.storeTest;
    updateSettings({ ext });
    expect(store.get()).toEqual({ n: 1 });
    // Unrelated changes leave the store alone.
    const before = store.get();
    updateSettings({ theme: "dark" });
    expect(store.get()).toBe(before);
  });
});
