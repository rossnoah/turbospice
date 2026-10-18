/**
 * App settings: one JSON object, kept in localStorage (a fast, synchronous
 * cache) and, in the desktop app, in `settings.json` in the app config folder
 * (see persist.ts), with Export/Import.
 *
 * Other workstreams add their own settings with `defineSettings(namespace,
 * defaults)`, or a Store of their own with `settingsStore(namespace,
 * normalize)` (settingsStore.ts), both stored under `ext.<namespace>`, and
 * their own Settings dialog pages with `registerSettingsPane()` (panes.ts).
 *
 * Nothing else keeps state in localStorage: it would be lost with the web
 * view's data, and missed by Export/Import (storage.test.ts checks).
 */
import { Store } from "../util/store";

export type ThemePref = "dark" | "light" | "system";
/** Keyboard profile (see commands/presets.ts). */
export type KeymapPresetId = "turbospice" | "ltspice26" | "ltspiceClassic" | "kicad";
/** American (ANSI zigzag resistors) or European (IEC box resistors) symbols. */
export type SymbolStyle = "ansi" | "iec";

export interface KeyOverride {
  context: string;
  command: string;
  /** Replacement key list; empty = unbound. */
  keys: string[];
}

export interface Settings {
  theme: ThemePref;
  /** Extra symbol folders (searched in order after the schematic's folder). */
  symbolPaths: string[];
  /** Symbol folders that are kept in the list but not searched. */
  disabledSymbolPaths: string[];
  /** Folders searched for `.include`/`.lib` files (passed to the simulator). */
  libraryPaths: string[];
  /** The user's own files folder, searched after the schematic's folder. */
  userFilesDir: string;
  /**
   * The LTspice library root (the folder holding `sym/` and `cmp/`), searched
   * after `symbolPaths`; "" for none. Our bundled library comes last.
   */
  ltspiceLib: string;
  /** The LTspice library was auto-detected once (don't re-add it if cleared). */
  ltspiceLibDetected: boolean;
  /** American (ANSI) or European (IEC) resistor symbols from our bundled library. */
  symbolStyle: SymbolStyle;
  /** Recently placed symbols (part browser), most recent first. */
  recentParts: string[];
  /** Mark unconnected pins and other problems on the schematic. */
  liveDiagnostics: boolean;
  keymapPreset: KeymapPresetId;
  /**
   * Tools stay on after use or return to select after one action
   * (Shift keeps them). "profile" follows the keyboard profile: on for the
   * LTspice profiles, off otherwise.
   */
  repeatTools: RepeatTools;
  /** The user picked a keyboard profile (the first-run choice is done). */
  keymapChosen: boolean;
  /** The first visit's example (FIRST_RUN_EXAMPLE) has been opened; later starts show the start page. */
  firstExampleOpened: boolean;
  keyOverrides: KeyOverride[];
  recentFiles: string[];
  /** Recent files pinned to the top of the list. */
  pinnedRecent: string[];
  showGrid: boolean;
  showToolbar: boolean;
  showStatusBar: boolean;
  /** Document tabs above each editor. */
  showTabs: boolean;
  /** Ribbon (default) or the compact classic menu + toolbar row. */
  uiMode: "ribbon" | "classic";
  /** Ribbon shows only its tab names (Ctrl+F1). */
  ribbonCollapsed: boolean;
  /** Netlist editor: font size (px), tab width, soft wrap. */
  netlistFontSize: number;
  netlistTabWidth: number;
  netlistWrap: boolean;
  /** Print and export in black and white. */
  printMonochrome: boolean;
  /** Operation: Run saves every modified open file first; off: unsaved sheets and symbols are simulated from the editor. */
  saveBeforeRun: boolean;
  /** Operation: delete a schematic's `.raw` file when its document closes. */
  deleteRawOnClose: boolean;
  /** Operation: ribbon/toolbar icon size. */
  iconSize: "small" | "large";
  /** Namespaced settings of other workstreams (`defineSettings`). */
  ext: Record<string, Record<string, unknown>>;
}

const KEY = "tspice.settings.v1";

export const DEFAULT_SETTINGS: Settings = {
  theme: "light",
  symbolPaths: [],
  disabledSymbolPaths: [],
  libraryPaths: [],
  userFilesDir: "",
  ltspiceLib: "",
  ltspiceLibDetected: false,
  symbolStyle: "ansi",
  recentParts: [],
  liveDiagnostics: true,
  keymapPreset: "turbospice",
  repeatTools: "profile",
  keymapChosen: false,
  firstExampleOpened: false,
  keyOverrides: [],
  recentFiles: [],
  pinnedRecent: [],
  showGrid: true,
  showToolbar: true,
  showStatusBar: true,
  showTabs: true,
  uiMode: "ribbon",
  ribbonCollapsed: false,
  netlistFontSize: 13,
  netlistTabWidth: 8,
  netlistWrap: false,
  printMonochrome: false,
  saveBeforeRun: false,
  deleteRawOnClose: false,
  iconSize: "large",
  ext: {},
};

/** Merge stored (possibly older or partial) settings over the defaults. */
export function normalizeSettings(raw: unknown): Settings {
  const obj = raw && typeof raw === "object" ? (raw as Partial<Settings>) : {};
  const out = { ...DEFAULT_SETTINGS, ...obj };
  // Older builds stored an external simulator command (removed); drop it.
  delete (out as Record<string, unknown>).simulator;
  out.ext = { ...(obj.ext ?? {}) };
  // Clean-room rule: never resolve symbols or models from the
  // reverse-engineering extract (`re/extract`), even if an older build
  // auto-detected it.
  if (isReExtract(out.ltspiceLib)) {
    out.ltspiceLib = "";
    out.ltspiceLibDetected = false;
  }
  for (const k of ["symbolPaths", "disabledSymbolPaths", "libraryPaths"] as const) {
    if (Array.isArray(out[k])) out[k] = out[k].filter((p) => !isReExtract(p));
  }
  out.keymapPreset = normalizeProfileId(obj.keymapPreset);
  if (!Array.isArray(out.keyOverrides)) out.keyOverrides = [];
  if (!["profile", "on", "off"].includes(out.repeatTools)) out.repeatTools = "profile";
  // Settings from before the first-run profile choice: a stored profile or
  // custom keys mean the user already set up their keys.
  if (typeof obj.keymapChosen !== "boolean") out.keymapChosen = obj.keymapPreset !== undefined || out.keyOverrides.length > 0;
  // Settings from before the first-run example: not a first visit.
  if (typeof obj.firstExampleOpened !== "boolean") out.firstExampleOpened = Object.keys(obj).length > 0;
  return out;
}

export type RepeatTools = "profile" | "on" | "off";

/** The LTspice profiles, whose tools stay on after use. */
const STICKY_PROFILES: KeymapPresetId[] = ["ltspice26", "ltspiceClassic"];

/** Whether tools stay on after one action (Settings › Drafting › Repeat tools after use). */
export function repeatToolsOn(s: Pick<Settings, "repeatTools" | "keymapPreset"> = settings.get()): boolean {
  if (s.repeatTools === "on") return true;
  if (s.repeatTools === "off") return false;
  return STICKY_PROFILES.includes(s.keymapPreset);
}

/** A path inside the repo's reverse-engineering extract (`re/extract/...`). */
export function isReExtract(p: string | undefined): boolean {
  return !!p && /(^|[\\/])re[\\/]extract([\\/]|$)/.test(p);
}

const PROFILE_IDS: KeymapPresetId[] = ["turbospice", "ltspice26", "ltspiceClassic", "kicad"];

/** A keyboard profile id, accepting the ids older settings used ("default" = LTspice 26, "classic"). */
export function normalizeProfileId(id: unknown): KeymapPresetId {
  if (id === "default") return "ltspice26";
  if (id === "classic") return "ltspiceClassic";
  return PROFILE_IDS.includes(id as KeymapPresetId) ? (id as KeymapPresetId) : DEFAULT_SETTINGS.keymapPreset;
}

/**
 * Stores that kept their own localStorage key before they moved into
 * `ext` (settingsStore.ts): key → namespace, and the field when several keys
 * became one object. Read once, folded in, then deleted.
 */
const LEGACY_KEYS: { key: string; ns: string; field?: string }[] = [
  { key: "tspice.schematic.view.v1", ns: "schematicView" },
  { key: "tspice.schematic.render.v1", ns: "schematicRender" },
  { key: "tspice.simSettings.v1", ns: "simulation" },
  { key: "tspice.wave.v1", ns: "waveform" },
  { key: "tspice.layout.v1", ns: "layout" },
  { key: "tspice.myParts.v1", ns: "myParts" },
  { key: "tspice.connectAi.client", ns: "connectAi", field: "client" },
  { key: "tspice.web.lastDir", ns: "webFiles", field: "lastDir" },
  { key: "tspice.web.alsoDownload", ns: "webFiles", field: "alsoDownload" },
  { key: "tspice.web.alsoDownloadExports", ns: "webFiles", field: "alsoDownloadExports" },
];

/** Fold the old per-store keys into `s.ext` (exported for tests). */
export function adoptLegacyKeys(s: Settings, storage: Pick<Storage, "getItem" | "removeItem">): Settings {
  const ext = { ...s.ext };
  let changed = false;
  for (const { key, ns, field } of LEGACY_KEYS) {
    const text = storage.getItem(key);
    if (text === null) continue;
    let v: unknown = text;
    try {
      v = JSON.parse(text);
    } catch {
      /* a plain string (the old web keys) */
    }
    if (field) {
      if (ext[ns]?.[field] === undefined) ext[ns] = { ...(ext[ns] ?? {}), [field]: v };
    } else if (ext[ns] === undefined && v && typeof v === "object" && !Array.isArray(v)) ext[ns] = v as Record<string, unknown>;
    storage.removeItem(key);
    changed = true;
  }
  return changed ? { ...s, ext } : s;
}

function load(): Settings {
  let s: Settings = { ...DEFAULT_SETTINGS };
  try {
    const raw = localStorage.getItem(KEY);
    if (raw) s = normalizeSettings(JSON.parse(raw));
  } catch {
    /* ignore corrupt settings */
  }
  try {
    const adopted = adoptLegacyKeys(s, localStorage);
    if (adopted !== s) localStorage.setItem(KEY, JSON.stringify(adopted));
    return adopted;
  } catch {
    return s;
  }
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

// ---------------------------------------------------------------- namespaced settings

export interface SettingsNamespace<T extends object> {
  readonly namespace: string;
  readonly defaults: T;
  get(): T;
  set(patch: Partial<T>): void;
  /** Back to the defaults (a pane's Reset button). */
  reset(): void;
  subscribe(fn: () => void): () => void;
}

const namespaces = new Map<string, SettingsNamespace<object>>();

/**
 * Settings owned by one area of the app, stored under `ext.<namespace>` and
 * merged over `defaults` (so new fields get their default automatically).
 *
 *   export const drafting = defineSettings("drafting", { orthoWires: true });
 *   drafting.get().orthoWires; drafting.set({ orthoWires: false });
 */
export function defineSettings<T extends object>(namespace: string, defaults: T): SettingsNamespace<T> {
  const existing = namespaces.get(namespace);
  if (existing) return existing as unknown as SettingsNamespace<T>;
  let cache: { src: unknown; val: T } | null = null;
  const ns: SettingsNamespace<T> = {
    namespace,
    defaults,
    get() {
      const src = settings.get().ext[namespace];
      if (!cache || cache.src !== src) cache = { src, val: { ...defaults, ...((src as Partial<T>) ?? {}) } };
      return cache.val;
    },
    set(patch) {
      const s = settings.get();
      updateSettings({ ext: { ...s.ext, [namespace]: { ...(s.ext[namespace] ?? {}), ...patch } } });
    },
    reset() {
      const s = settings.get();
      const ext = { ...s.ext };
      delete ext[namespace];
      updateSettings({ ext });
    },
    subscribe: (fn) => settings.subscribe(fn),
  };
  namespaces.set(namespace, ns as unknown as SettingsNamespace<object>);
  return ns;
}

export function settingsNamespaces(): SettingsNamespace<object>[] {
  return [...namespaces.values()];
}

/** Reset some top-level settings to their defaults. */
export function resetSettings(keys: (keyof Settings)[]): void {
  const patch: Partial<Settings> = {};
  for (const k of keys) (patch as Record<string, unknown>)[k] = structuredClone(DEFAULT_SETTINGS[k]);
  updateSettings(patch);
}

// ---------------------------------------------------------------- library paths

/** Library configuration as the engine calls take it. */
export interface LibArgs {
  searchPaths: string[];
  libRoot: string | null;
  /**
   * Extra folders for `.include`/`.lib` files (Settings > Search Paths). The
   * engine reads it once the simulator side supports it; unknown fields are
   * ignored until then.
   */
  libPaths?: string[];
}

/** Our bundled `library/sym` folder, as reported by the engine (set at startup). */
let bundledSymDir: string | null = null;

export function setBundledSymDir(dir: string | null): void {
  bundledSymDir = dir;
}

const normDir = (p: string) => p.replace(/\\/g, "/").replace(/\/+$/, "").toLowerCase();

/**
 * Whether `path` is a file of our shipped symbol library (`library/sym` or
 * `library/sym-iec`). Those are never edited in place: Save offers a copy in
 * the user's own symbols instead.
 */
export function isShippedLibraryPath(path: string | null | undefined, bundled: string | null = bundledSymDir): boolean {
  if (!path || !bundled) return false;
  const p = normDir(path);
  return [bundled, iecSymDir(bundled)].some((d) => !!d && p.startsWith(`${normDir(d)}/`));
}

/** Where "Save a copy to my symbols" puts symbols: `<user files>/sym`, else `~/Documents/TurboSpice/sym`. */
export function mySymbolsDir(s: Settings = settings.get()): string {
  const env = { ...pathEnv, USERFILES: s.userFilesDir || pathEnv.USERFILES };
  const base = s.userFilesDir ? expandPath(s.userFilesDir, env) : `${pathEnv.HOME ?? "~"}/Documents/TurboSpice`;
  return `${base.replace(/[\\/]+$/, "")}/sym`;
}

/** The European (IEC) variant of our bundled library, next to `library/sym`. */
export function iecSymDir(bundled: string | null = bundledSymDir): string | null {
  if (!bundled) return null;
  return bundled.replace(/[\\/]+$/, "").replace(/sym$/i, "sym-iec");
}

/** Expand `$VAR`, `${VAR}`, `%VAR%` and a leading `~` with the given environment. */
export function expandPath(p: string, env: Record<string, string | undefined> = pathEnv): string {
  let out = p.trim();
  if (out.startsWith("~") && env.HOME) out = env.HOME + out.slice(1);
  out = out.replace(/\$\{(\w+)\}|\$(\w+)|%(\w+)%/g, (m, a, b, c) => env[a ?? b ?? c] ?? m);
  return out;
}

/** Variables available to `expandPath` (HOME, and the user files folder as $USERFILES). */
export const pathEnv: Record<string, string | undefined> = {};

export function libArgs(s: Settings = settings.get()): LibArgs {
  const env = { ...pathEnv, USERFILES: s.userFilesDir || pathEnv.USERFILES };
  const user = s.userFilesDir ? [expandPath(s.userFilesDir, env)] : [];
  const paths = s.symbolPaths.filter((p) => !s.disabledSymbolPaths.includes(p)).map((p) => expandPath(p, env));
  // The IEC set shadows our default (ANSI) symbols of the same name.
  const iec = s.symbolStyle === "iec" ? iecSymDir() : null;
  const searchPaths = [...user, ...paths, ...(iec ? [iec] : [])].filter((p, i, a) => p && a.indexOf(p) === i);
  const libPaths = s.libraryPaths.map((p) => expandPath(p, env)).filter(Boolean);
  return { searchPaths, libRoot: s.ltspiceLib.trim() || null, ...(libPaths.length ? { libPaths } : {}) };
}

/** Switch symbol style; changes the search paths so open schematics reload their symbols. */
export function setSymbolStyle(style: SymbolStyle): void {
  const s = settings.get();
  if (s.symbolStyle === style) return;
  // A new array identity makes every listener on `symbolPaths` refresh its symbols.
  updateSettings({ symbolStyle: style, symbolPaths: [...s.symbolPaths] });
}

export function addRecentPart(name: string): void {
  const list = [name, ...settings.get().recentParts.filter((p) => p.toLowerCase() !== name.toLowerCase())].slice(0, 16);
  updateSettings({ recentParts: list });
}

export function addRecentFile(path: string): void {
  const s = settings.get();
  const list = [path, ...s.recentFiles.filter((p) => p !== path)];
  // Cap at 16, never dropping pinned files.
  while (list.length > 16) {
    let i = list.length - 1;
    while (i > 0 && s.pinnedRecent.includes(list[i])) i--;
    if (i <= 0) break;
    list.splice(i, 1);
  }
  updateSettings({ recentFiles: list });
}
