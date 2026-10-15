/**
 * Settings on disk: `settings.json` in the app config folder (desktop app),
 * migrated once from localStorage, plus Export/Import to any file.
 *
 * localStorage stays the synchronous cache the UI starts from; the file is
 * the durable copy (it survives a webview data reset and can be backed up).
 */
import { bridge, dirname, isTauri, type EngineBridge } from "../bridge";
import { normalizeSettings, settings, type Settings } from "./settings";

export const SETTINGS_FILE = "settings.json";
const FORMAT = "turbospice-settings";

interface SettingsFile {
  format: typeof FORMAT;
  version: 1;
  settings: Settings;
}

export function serializeSettings(s: Settings = settings.get()): string {
  const doc: SettingsFile = { format: FORMAT, version: 1, settings: s };
  return JSON.stringify(doc, null, 2) + "\n";
}

/** Parse an exported or stored settings file (also accepts a bare settings object). */
export function parseSettingsFile(text: string): Settings {
  const raw = JSON.parse(text) as unknown;
  if (raw && typeof raw === "object" && (raw as { format?: string }).format === FORMAT) return normalizeSettings((raw as SettingsFile).settings);
  if (raw && typeof raw === "object" && !Array.isArray(raw)) return normalizeSettings(raw);
  throw new Error("not a TurboSpice settings file");
}

/** Where the settings file lives (desktop only). */
export async function settingsFilePath(): Promise<string | null> {
  if (!isTauri) return null;
  const { appConfigDir, join } = await import("@tauri-apps/api/path");
  return join(await appConfigDir(), SETTINGS_FILE);
}

const enc = new TextEncoder();
const dec = new TextDecoder();

/**
 * Storage the file layer talks to (the bridge in the app, a fake in tests).
 * `read` returns null when there is no file; `write` creates missing parent
 * folders (the app config folder does not exist on a fresh install).
 */
export interface SettingsStorage {
  path(): Promise<string | null>;
  read(path: string): Promise<string | null>;
  write(path: string, text: string): Promise<void>;
}

/** A "no such file or folder" error, from either the Tauri or the dev bridge. */
export function isNotFound(e: unknown): boolean {
  const msg = e instanceof Error ? e.message : String(e);
  return /ENOENT|No such file|not found|os error 2\b|cannot find the (file|path)/i.test(msg);
}

/** Settings storage over the file calls of an engine bridge. */
export function bridgeSettingsStorage(
  b: Pick<EngineBridge, "fileExists" | "readFile" | "writeFile" | "makeDir">,
  path: () => Promise<string | null> = settingsFilePath,
): SettingsStorage {
  return {
    path,
    async read(p) {
      if (!(await b.fileExists(p).catch(() => false))) return null;
      try {
        return dec.decode(await b.readFile(p));
      } catch (e) {
        if (isNotFound(e)) return null;
        throw e;
      }
    },
    async write(p, text) {
      await b.makeDir(dirname(p));
      await b.writeFile(p, enc.encode(text));
    },
  };
}

/**
 * Load the settings file over the localStorage copy, or create it from the
 * localStorage copy (migration) when there is none. Then keep it in sync.
 * Returns a function that stops syncing.
 *
 * A file that exists but cannot be read or parsed is left alone until the
 * user changes a setting, so a hand-edit typo does not wipe it at startup.
 */
export async function installSettingsFile(storage: SettingsStorage = bridgeSettingsStorage(bridge), debounceMs = 400): Promise<() => void> {
  const path = await storage.path();
  if (!path) return () => undefined;
  let text: string | null = null;
  let readable = true;
  try {
    text = await storage.read(path);
  } catch (e) {
    if (!isNotFound(e)) {
      readable = false;
      console.warn("settings file unreadable; keeping the cached settings", e);
    }
  }
  if (text) {
    try {
      const file = parseSettingsFile(text);
      // Namespaces the file doesn't have yet (just moved out of their own
      // localStorage keys) stay, and go into the file now.
      const cached = settings.get().ext;
      settings.set({ ...file, ext: { ...cached, ...file.ext } });
      if (Object.keys(cached).some((ns) => !(ns in file.ext))) await storage.write(path, serializeSettings()).catch((e) => console.warn("saving settings failed", e));
    } catch (e) {
      console.warn("settings file is not valid; keeping the cached settings", e);
    }
  } else if (readable) {
    // First run (or the file was deleted): migrate the localStorage copy.
    await storage.write(path, serializeSettings()).catch((e) => console.warn("creating the settings file failed", e));
  }
  let timer: ReturnType<typeof setTimeout> | null = null;
  const off = settings.subscribe(() => {
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => {
      timer = null;
      storage.write(path, serializeSettings()).catch((e) => console.warn("saving settings failed", e));
    }, debounceMs);
  });
  return () => {
    off();
    if (timer) clearTimeout(timer);
  };
}

const FILTERS = [{ name: "TurboSpice settings", extensions: ["json"] }];

export async function exportSettings(): Promise<string | null> {
  const path = await bridge.saveDialog({ title: "Export Settings", filters: FILTERS, defaultPath: "turbospice-settings.json", export: true });
  if (!path) return null;
  await bridge.writeFile(path, enc.encode(serializeSettings()));
  return path;
}

export async function importSettings(): Promise<string | null> {
  const paths = await bridge.openDialog({ title: "Import Settings", filters: FILTERS });
  const path = paths?.[0];
  if (!path) return null;
  settings.set(parseSettingsFile(dec.decode(await bridge.readFile(path))));
  return path;
}
