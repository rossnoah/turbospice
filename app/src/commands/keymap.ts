/**
 * Keymap: preset tables + persisted user overrides -> per-context lookup.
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
import { PRESET_TABLE } from "./presets";
import type { Context } from "./registry";

export const isMac = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);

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
export function reservedChord(key: string, mac: boolean = isMac): string | null {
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
  return (mac ? macReserved : other)[key] ?? null;
}

export function presetBindings(preset: KeymapPresetId, mac: boolean = isMac): Binding[] {
  return PRESET_TABLE.map((p) => {
    const keys = [...(mac ? (p.mac?.[preset] ?? p[preset]) : p[preset])].map((k) => normalizeKey(mac ? (MAC_PRESET_REMAP[k] ?? k) : k, mac));
    return { context: p.context, command: p.command, keys: [...new Set(keys)] };
  });
}

export function effectiveBindings(
  preset: KeymapPresetId = settings.get().keymapPreset,
  overrides: KeyOverride[] = settings.get().keyOverrides,
  mac: boolean = isMac,
): Binding[] {
  const out = presetBindings(preset, mac);
  for (const o of overrides) {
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
  for (const b of effectiveBindings()) for (const k of b.keys) map.set(`${b.context}|${k}`, b.command);
  cache = { version: settings.version, map };
  return map;
}

/** Find the command bound to `key` in `context`, falling back to global. */
export function lookupKey(context: Context, key: string): string | undefined {
  const m = lookupMap();
  return m.get(`${context}|${key}`) ?? m.get(`global|${key}`);
}

/** Keys bound to a command, preferring the given context. */
export function keysFor(command: string, context?: Context): string[] {
  const bs = effectiveBindings().filter((b) => b.command === command);
  const pick = bs.find((b) => b.context === context) ?? bs.find((b) => b.context === "global") ?? bs[0];
  return pick?.keys ?? [];
}

export function setBinding(context: Context, command: string, keys: string[]): void {
  const rest = settings.get().keyOverrides.filter((o) => !(o.context === context && o.command === command));
  const preset = presetBindings(settings.get().keymapPreset).find((b) => b.context === context && b.command === command);
  const same = preset && preset.keys.join(",") === keys.join(",");
  updateSettings({ keyOverrides: same ? rest : [...rest, { context, command, keys }] });
}

export function resetBindings(): void {
  updateSettings({ keyOverrides: [] });
}

/** Commands in `context` (or global) already bound to `key`. */
export function conflicts(context: Context, key: string, except?: string): string[] {
  return effectiveBindings()
    .filter((b) => b.command !== except && b.keys.includes(key) && (b.context === context || b.context === "global" || context === "global"))
    .map((b) => b.command);
}

const MAC_SYMBOLS: Record<string, string> = { Ctrl: "⌘", Control: "⌃", Alt: "⌥", Shift: "⇧" };

/** Human-readable key, platform aware (⌘⇧Z on macOS, Ctrl+Shift+Z elsewhere). */
export function formatKey(key: string, mac: boolean = isMac): string {
  const isMac = mac;
  const parts = key.split("+");
  // "Ctrl++" style keys don't exist in our tables; "+" never appears as a key name.
  const name = parts.pop()!;
  const nice: Record<string, string> = isMac
    ? { Backspace: "⌫", Delete: "⌦", Escape: "Esc", Enter: "↩", Up: "↑", Down: "↓", Left: "←", Right: "→", Space: "Space" }
    : { Escape: "Esc" };
  const n = nice[name] ?? name;
  if (isMac) return parts.map((p) => MAC_SYMBOLS[p] ?? p).join("") + n;
  return [...parts, n].join("+");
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
  const keyName: Record<string, string> = { ".": "Period", ",": "Comma", Escape: "Esc", Delete: "Delete", Backspace: "Backspace", "[": "BracketLeft", "]": "BracketRight" };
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
