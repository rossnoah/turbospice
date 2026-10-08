import { Store } from "../util/store";

export type ThemePref = "dark" | "light" | "system";
export type KeymapPresetId = "default" | "classic";

export interface KeyOverride {
  context: string;
  command: string;
  /** Replacement key list; empty = unbound. */
  keys: string[];
}

export interface Settings {
  theme: ThemePref;
  /** External simulator command (e.g. LTspice), used instead of the built-in engine only when `useExternal` is set (A/B comparison). */
  simulator: { command: string; args: string[]; useExternal?: boolean };
  /** Extra symbol folders (searched in order after the schematic's folder). */
  symbolPaths: string[];
  /**
   * The LTspice library root (the folder holding `sym/` and `cmp/`), searched
   * after `symbolPaths`; "" for none. Our bundled library comes last.
   */
  ltspiceLib: string;
  /** The LTspice library was auto-detected once (don't re-add it if cleared). */
  ltspiceLibDetected: boolean;
  /** Recently placed symbols (part browser), most recent first. */
  recentParts: string[];
  /** Mark unconnected pins and other problems on the schematic. */
  liveDiagnostics: boolean;
  keymapPreset: KeymapPresetId;
  keyOverrides: KeyOverride[];
  recentFiles: string[];
  showGrid: boolean;
  showToolbar: boolean;
  showStatusBar: boolean;
  /** Ribbon (default) or the compact classic menu + toolbar row. */
  uiMode: "ribbon" | "classic";
  /** Ribbon shows only its tab names (Ctrl+F1). */
  ribbonCollapsed: boolean;
  /** Run saves every modified open file first; off: unsaved sheets and symbols are simulated from the editor. */
  saveBeforeRun: boolean;
  /** Netlist editor: font size (px), tab width, soft wrap. */
  netlistFontSize: number;
  netlistTabWidth: number;
  netlistWrap: boolean;
}

const KEY = "tspice.settings.v1";

export const DEFAULT_SETTINGS: Settings = {
  theme: "light",
  simulator: { command: "", args: [] },
  symbolPaths: [],
  ltspiceLib: "",
  ltspiceLibDetected: false,
  recentParts: [],
  liveDiagnostics: true,
  keymapPreset: "default",
  keyOverrides: [],
  recentFiles: [],
  showGrid: true,
  showToolbar: true,
  showStatusBar: true,
  uiMode: "ribbon",
  ribbonCollapsed: false,
  saveBeforeRun: true,
  netlistFontSize: 13,
  netlistTabWidth: 8,
  netlistWrap: false,
};

function load(): Settings {
  try {
    const raw = localStorage.getItem(KEY);
    if (raw) return { ...DEFAULT_SETTINGS, ...(JSON.parse(raw) as Partial<Settings>) };
  } catch {
    /* ignore corrupt settings */
  }
  return { ...DEFAULT_SETTINGS };
}

export const settings = new Store<Settings>(typeof localStorage !== "undefined" ? load() : { ...DEFAULT_SETTINGS });

settings.subscribe(() => {
  try {
    localStorage.setItem(KEY, JSON.stringify(settings.get()));
  } catch {
    /* storage unavailable */
  }
});

export function updateSettings(patch: Partial<Settings>): void {
  settings.set({ ...settings.get(), ...patch });
}

/** Library configuration as the engine calls take it. */
export interface LibArgs {
  searchPaths: string[];
  libRoot: string | null;
}

export function libArgs(s: Settings = settings.get()): LibArgs {
  return { searchPaths: s.symbolPaths, libRoot: s.ltspiceLib.trim() || null };
}

export function addRecentPart(name: string): void {
  const list = [name, ...settings.get().recentParts.filter((p) => p.toLowerCase() !== name.toLowerCase())].slice(0, 16);
  updateSettings({ recentParts: list });
}

export function addRecentFile(path: string): void {
  const list = [path, ...settings.get().recentFiles.filter((p) => p !== path)].slice(0, 12);
  updateSettings({ recentFiles: list });
}
