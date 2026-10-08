/**
 * Keymap: profile tables + persisted user overrides -> per-context lookup.
 *
 * Key strings are canonical: modifiers in the order `Ctrl+Alt+Shift+` then a
 * key name (`A`..`Z`, `0`..`9`, `F1`..`F12`, `Space`, `Backspace`, `Delete`,
 * `Escape`, `Enter`, `Tab`, `.`, `,`, arrows...). `Ctrl` is the primary
 * modifier: Cmd on macOS, Control elsewhere. `Control` is the physical
 * Control key on macOS (the ⌃ key); elsewhere it is the same as `Ctrl`.
 *
 * Modifier order: `Ctrl+Control+Alt+Shift+`.
 */
import { settings, updateSettings, type KeyOverride, type KeymapPresetId } from "../settings/settings";
import { PROFILE_TABLES, type Platform } from "./presets";
import { CONTEXTS, type Context } from "./registry";

export type { Platform } from "./presets";

const nav = typeof navigator !== "undefined" ? navigator : undefined;
const navPlatform = nav ? `${nav.platform || ""} ${nav.userAgent || ""}` : "";

export const isMac = /Mac|iPhone|iPad/.test(navPlatform);

/** The platform whose key conventions apply. */
export const currentPlatform: Platform = isMac ? "mac" : /Win/.test(navPlatform) ? "windows" : /Linux|X11|CrOS/.test(navPlatform) ? "linux" : "windows";

/** Accept the older boolean `mac` argument too (true = macOS, false = Windows). */
export function asPlatform(p: Platform | boolean | undefined): Platform {
  if (p === undefined) return currentPlatform;
  if (typeof p === "boolean") return p ? "mac" : "windows";
  return p;
}

export interface Binding {
  context: Context;
  command: string;
  keys: string[];
}

const CODE_NAMES: Record<string, string> = {
  Space: "Space",
  Backspace: "Backspace",
  Delete: "Delete",
  Escape: "Escape",
  Enter: "Enter",
  NumpadEnter: "Enter",
  Tab: "Tab",
  Period: ".",
  Comma: ",",
  Slash: "/",
  Minus: "-",
  Equal: "=",
  BracketLeft: "[",
  BracketRight: "]",
  Semicolon: ";",
  Quote: "'",
  Backquote: "`",
  ArrowUp: "Up",
  ArrowDown: "Down",
  ArrowLeft: "Left",
  ArrowRight: "Right",
  Home: "Home",
  End: "End",
  PageUp: "PageUp",
  PageDown: "PageDown",
  Insert: "Insert",
};

/** Canonical key string for a keyboard event, or null for bare modifiers. */
export function eventToKey(e: Pick<KeyboardEvent, "code" | "key" | "ctrlKey" | "metaKey" | "altKey" | "shiftKey">, mac: boolean = isMac): string | null {
  let name: string | undefined;
  const code = e.code;
  if (/^Key[A-Z]$/.test(code)) name = code.slice(3);
  else if (/^Digit[0-9]$/.test(code)) name = code.slice(5);
  else if (/^Numpad[0-9]$/.test(code)) name = code.slice(6);
  else if (/^F([1-9]|1[0-2])$/.test(code)) name = code;
  else if (CODE_NAMES[code]) name = CODE_NAMES[code];
  else if (e.key && e.key.length === 1) name = e.key.toUpperCase();
  if (!name) return null;
  const parts: string[] = [];
  if (mac ? e.metaKey : e.ctrlKey) parts.push("Ctrl");
  if (mac && e.ctrlKey) parts.push("Control");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  parts.push(name);
  return parts.join("+");
}

/**
 * A key string as this platform dispatches it: off macOS the physical
 * Control key *is* the primary modifier, so `Control+X` means `Ctrl+X`.
 */
export function normalizeKey(key: string, mac: boolean = isMac): string {
  if (mac || !key.includes("Control+")) return key;
  const parts = key.split("+");
  const name = parts.pop()!;
  const mods = new Set(parts.map((p) => (p === "Control" ? "Ctrl" : p)));
  return [...["Ctrl", "Alt", "Shift"].filter((m) => mods.has(m)), name].join("+");
}

export function hasModifier(key: string): boolean {
  return /^(Ctrl|Control|Alt)\+/.test(key);
}

/**
 * macOS reserves some chords system-wide (Spotlight, Hide, Minimize, Quit…).
 * Preset keys that collide are moved to a free chord on macOS.
 */
export const MAC_PRESET_REMAP: Record<string, string> = {
  // Spotlight → reload plot settings moves to ⌘⇧Space.
  "Ctrl+Space": "Ctrl+Shift+Space",
  // Hide TurboSpice → the classic Stop moves to ⌃H.
  "Ctrl+H": "Control+H",
  // Minimize window.
  "Ctrl+M": "Control+M",
};

/** OS chords a binding should not use (the keyboard editor warns). */
export function reservedChord(key: string, mac: boolean | Platform = isMac): string | null {
  const macReserved: Record<string, string> = {
    "Ctrl+Space": "Spotlight",
    "Ctrl+Alt+Space": "Finder search",
    "Control+Space": "switching input source",
    "Ctrl+H": "Hide TurboSpice",
    "Ctrl+Alt+H": "Hide Others",
    "Ctrl+M": "Minimize",
    "Ctrl+Q": "Quit",
    "Ctrl+Tab": "the app switcher",
    "Ctrl+`": "cycling windows",
    "Ctrl+Alt+D": "showing the Dock",
    "Ctrl+Shift+3": "screenshots",
    "Ctrl+Shift+4": "screenshots",
    "Ctrl+Shift+5": "screenshots",
    "Ctrl+Control+F": "full screen",
    "Ctrl+Control+Space": "the emoji picker",
    "Control+Up": "Mission Control",
    "Control+Down": "App Exposé",
  };
  const other: Record<string, string> = {
    "Alt+F4": "closing the window",
    "Alt+Tab": "the window switcher",
    "Ctrl+Alt+Delete": "the system security screen",
  };
  return (asPlatform(mac) === "mac" ? macReserved : other)[key] ?? null;
}

/** OS-reserved chords a profile may use because it means the same thing (⌘Q is Quit). */
export const RESERVED_SAME_MEANING: Record<string, string> = { "Ctrl+Q": "file.exit" };

export function presetBindings(preset: KeymapPresetId, platform: Platform | boolean = currentPlatform): Binding[] {
  const plat = asPlatform(platform);
  const mac = plat === "mac";
  const table = (PROFILE_TABLES[preset] ?? PROFILE_TABLES.turbospice)(plat);
  const out: Binding[] = [];
  for (const p of table) {
    const keys = p.keys.map((k) => normalizeKey(mac ? (MAC_PRESET_REMAP[k] ?? k) : k, mac));
    const prev = out.find((b) => b.context === p.context && b.command === p.command);
    if (prev) prev.keys = [...new Set([...prev.keys, ...keys])];
    else out.push({ context: p.context, command: p.command, keys: [...new Set(keys)] });
  }
  return out;
}

export function effectiveBindings(
  preset: KeymapPresetId = settings.get().keymapPreset,
  overrides: KeyOverride[] = settings.get().keyOverrides,
  platform: Platform | boolean = currentPlatform,
): Binding[] {
  const out = presetBindings(preset, platform);
  for (const o of overrides) {
    if (!CONTEXTS.includes(o.context as Context)) continue;
    const b = out.find((x) => x.context === o.context && x.command === o.command);
    if (b) b.keys = [...o.keys];
    else out.push({ context: o.context as Context, command: o.command, keys: [...o.keys] });
  }
  return out;
}

let cache: { version: number; map: Map<string, string> } | null = null;

function lookupMap(): Map<string, string> {
  if (cache && cache.version === settings.version) return cache.map;
  const map = new Map<string, string>();
  for (const b of effectiveBindings()) for (const k of b.keys) if (!map.has(`${b.context}|${k}`)) map.set(`${b.context}|${k}`, b.command);
  cache = { version: settings.version, map };
  return map;
}

/** `lookupKey` over an explicit binding list (tests, other profiles). */
export function resolveKey(bindings: Binding[], context: Context, key: string): string | undefined {
  return bindings.find((b) => b.context === context && b.keys.includes(key))?.command ?? bindings.find((b) => b.context === "global" && b.keys.includes(key))?.command;
}

/** Keys of a command in a binding list, preferring the given context (as `keysFor`). */
export function keysIn(bindings: Binding[], command: string, context?: Context): string[] {
  const bs = bindings.filter((b) => b.command === command);
  const pick = bs.find((b) => b.context === context && b.keys.length) ?? bs.find((b) => b.context === "global" && b.keys.length) ?? bs.find((b) => b.keys.length) ?? bs[0];
  return pick?.keys ?? [];
}

/**
 * The key a native menu item shows for a command: the first of its keys
 * that can be a real accelerator (so ⌘⇧Z, not a hint), else the first key
 * as a label hint. The same key the in-app dispatcher answers to.
 */
export function menuKey(command: string, context?: Context, bindings: Binding[] = effectiveBindings()): { key?: string; accelerator?: string } {
  // Only keys that do this command here: a menu accelerator for a key the
  // editor gives to another command would steal it (Ctrl+W in LTspice's
  // symbol editor is Attribute Window, not Close).
  const keys = keysIn(bindings, command, context).filter((k) => resolveKey(bindings, context ?? "global", k) === command);
  const key = keys.find((k) => toAccelerator(k)) ?? keys[0];
  return { key, accelerator: key ? toAccelerator(key) : undefined };
}

/** Find the command bound to `key` in `context`, falling back to global. */
export function lookupKey(context: Context, key: string): string | undefined {
  const m = lookupMap();
  return m.get(`${context}|${key}`) ?? m.get(`global|${key}`);
}

/** Keys bound to a command, preferring the given context. */
export function keysFor(command: string, context?: Context): string[] {
  const bs = effectiveBindings().filter((b) => b.command === command);
  const pick = bs.find((b) => b.context === context && b.keys.length) ?? bs.find((b) => b.context === "global" && b.keys.length) ?? bs.find((b) => b.keys.length) ?? bs[0];
  return pick?.keys ?? [];
}

export function setBinding(context: Context, command: string, keys: string[]): void {
  const rest = settings.get().keyOverrides.filter((o) => !(o.context === context && o.command === command));
  const preset = presetBindings(settings.get().keymapPreset).find((b) => b.context === context && b.command === command);
  const same = preset ? preset.keys.join(",") === keys.join(",") : keys.length === 0;
  updateSettings({ keyOverrides: same ? rest : [...rest, { context, command, keys }] });
}

/** Back to the profile's keys for one command. */
export function resetBinding(context: Context, command: string): void {
  updateSettings({ keyOverrides: settings.get().keyOverrides.filter((o) => !(o.context === context && o.command === command)) });
}

export function resetBindings(): void {
  updateSettings({ keyOverrides: [] });
}

/** Switch profile (keeps the user's overrides, which sit on top of any profile). */
export function setProfile(id: KeymapPresetId): void {
  updateSettings({ keymapPreset: id, keymapChosen: true });
}

/** Commands in `context` (or global) already bound to `key`. */
export function conflicts(context: Context, key: string, except?: string): string[] {
  return conflictingBindings(context, key, except).map((b) => b.command);
}

/**
 * Bindings that would clash with `key` in `context`: the same context, the
 * global context, or (for a global key) every context. Each comes with the
 * context of its own binding, so moving the key takes it off the right one
 * (sim.run exists in the schematic, waveform and netlist editors).
 */
export function conflictingBindings(context: Context, key: string, except?: string, bindings: Binding[] = effectiveBindings()): { context: Context; command: string }[] {
  return bindings
    .filter((b) => !(b.command === except && b.context === context) && b.keys.includes(key) && (b.context === context || b.context === "global" || context === "global"))
    .map((b) => ({ context: b.context, command: b.command }));
}

/** Take `key` off each of `targets` (as user overrides). */
export function takeKeyOff(targets: { context: Context; command: string }[], key: string): void {
  for (const t of targets) {
    const cur = effectiveBindings().find((x) => x.context === t.context && x.command === t.command);
    if (cur && cur.keys.includes(key)) setBinding(t.context, t.command, cur.keys.filter((k) => k !== key));
  }
}

/** Two or more commands answering the same key in one context. */
export interface KeyConflict {
  key: string;
  /** The context where the clash happens. */
  context: Context;
  /** Commands (with the context of their binding) bound to the key. */
  bindings: { context: Context; command: string }[];
}

/**
 * Same-key clashes: two commands bound to one key in the same context, or a
 * context binding hiding a different global command. `ignore` filters out
 * deliberate shadows (a context's own Find replacing the global one).
 */
export function findConflicts(bindings: Binding[], ignore: (c: KeyConflict) => boolean = isDeliberateShadow): KeyConflict[] {
  const byKey = new Map<string, { context: Context; command: string }[]>();
  for (const b of bindings)
    for (const k of b.keys) {
      const id = `${b.context}|${k}`;
      const list = byKey.get(id) ?? [];
      if (!list.some((x) => x.command === b.command)) list.push({ context: b.context, command: b.command });
      byKey.set(id, list);
    }
  const out: KeyConflict[] = [];
  for (const [id, list] of byKey) {
    const cut = id.indexOf("|");
    const context = id.slice(0, cut) as Context;
    const key = id.slice(cut + 1);
    const globals = context === "global" ? [] : (byKey.get(`global|${key}`) ?? []).filter((g) => !list.some((x) => x.command === g.command));
    const all = [...list, ...globals];
    if (all.length < 2) continue;
    const c: KeyConflict = { key, context, bindings: all };
    if (!ignore(c)) out.push(c);
  }
  return out;
}

/**
 * Context commands that deliberately take over a global key: the netlist's
 * own Find, and LTspice's symbol-editor Ctrl+W (Attribute Window), which
 * LTspice itself puts over Close.
 */
const DELIBERATE_SHADOWS: [string, string][] = [
  ["edit.find", "net.find"],
  ["file.close", "sym.attrWindow"],
];

export function isDeliberateShadow(c: KeyConflict): boolean {
  if (c.bindings.length !== 2) return false;
  const g = c.bindings.find((b) => b.context === "global");
  const l = c.bindings.find((b) => b.context !== "global");
  if (!g || !l) return false;
  return DELIBERATE_SHADOWS.some(([a, b]) => a === g.command && b === l.command);
}

/** Conflicts in the active profile with the user's overrides. */
export function activeConflicts(): KeyConflict[] {
  return findConflicts(effectiveBindings());
}

/**
 * Resolve a conflict by keeping `keep` on the key and taking the key off
 * every other command of the clash (as user overrides).
 */
export function resolveConflict(c: KeyConflict, keep: { context: Context; command: string }): void {
  const all = effectiveBindings();
  for (const b of c.bindings) {
    if (b.context === keep.context && b.command === keep.command) continue;
    const cur = all.find((x) => x.context === b.context && x.command === b.command);
    if (cur) setBinding(b.context, b.command, cur.keys.filter((k) => k !== c.key));
  }
}

const MAC_SYMBOLS: Record<string, string> = { Ctrl: "⌘", Control: "⌃", Alt: "⌥", Shift: "⇧" };
/** Apple's modifier order: ⌃⌥⇧⌘. */
const MAC_ORDER = ["Control", "Alt", "Shift", "Ctrl"];

const MAC_NAMES: Record<string, string> = {
  Backspace: "⌫",
  Delete: "⌦",
  Escape: "⎋",
  Enter: "↩",
  Tab: "⇥",
  Up: "↑",
  Down: "↓",
  Left: "←",
  Right: "→",
  PageUp: "⇞",
  PageDown: "⇟",
  Home: "↖",
  End: "↘",
  Space: "Space",
};
const PC_NAMES: Record<string, string> = { Escape: "Esc", Delete: "Del", Insert: "Ins", PageUp: "PgUp", PageDown: "PgDn" };

/** Human-readable key, platform aware (⇧⌘Z on macOS, Ctrl+Shift+Z elsewhere). */
export function formatKey(key: string, mac: boolean | Platform = isMac): string {
  const onMac = asPlatform(mac) === "mac";
  const parts = key.split("+");
  // "Ctrl++" style keys don't exist in our tables; "+" never appears as a key name.
  const name = parts.pop()!;
  if (onMac) {
    const mods = MAC_ORDER.filter((m) => parts.includes(m)).map((m) => MAC_SYMBOLS[m]);
    return mods.join("") + (MAC_NAMES[name] ?? name);
  }
  // Off macOS the physical Control key is Ctrl.
  return [...new Set(parts.map((m) => (m === "Control" ? "Ctrl" : m))), PC_NAMES[name] ?? name].join("+");
}

/**
 * Accelerator string for Tauri native menus: keys with a modifier, and bare
 * F-keys. Single letters are not accelerators (they would fire while typing);
 * menus show them as label hints instead (`menuLabel`).
 */
export function toAccelerator(key: string): string | undefined {
  if (!hasModifier(key) && !/^(Shift\+)?F\d+$/.test(key)) return undefined;
  const parts = key.split("+");
  const name = parts.pop()!;
  const mods = parts.map((p) => (p === "Ctrl" ? "CmdOrCtrl" : p === "Control" ? "Ctrl" : p));
  const keyName: Record<string, string> = {
    ".": "Period",
    ",": "Comma",
    "/": "Slash",
    "=": "Equal",
    "-": "Minus",
    "`": "Backquote",
    Escape: "Esc",
    Delete: "Delete",
    Backspace: "Backspace",
    "[": "BracketLeft",
    "]": "BracketRight",
  };
  return [...mods, keyName[name] ?? name].join("+");
}

/**
 * Native menu label for a command bound to `key`: keys that can't be real
 * accelerators (single letters, Space, Backspace…) are appended as a hint,
 * the way LTspice writes `Resistor\tR`. Windows and Linux menus show the part
 * after a tab right-aligned; macOS gets the hint in brackets.
 */
export function menuLabel(text: string, key: string | undefined, mac: boolean = isMac): string {
  if (!key || toAccelerator(key)) return text;
  return mac ? `${text}  (${formatKey(key, true)})` : `${text}\t${formatKey(key, false)}`;
}
