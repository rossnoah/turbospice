/**
 * Keymap: preset tables + persisted user overrides -> per-context lookup.
 *
 * Key strings are canonical: modifiers in the order `Ctrl+Alt+Shift+` then a
 * key name (`A`..`Z`, `0`..`9`, `F1`..`F12`, `Space`, `Backspace`, `Delete`,
 * `Escape`, `Enter`, `Tab`, `.`, `,`, arrows...). `Ctrl` is the primary
 * modifier: Cmd on macOS, Control elsewhere.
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
export function eventToKey(e: Pick<KeyboardEvent, "code" | "key" | "ctrlKey" | "metaKey" | "altKey" | "shiftKey">): string | null {
  let name: string | undefined;
  const code = e.code;
  if (/^Key[A-Z]$/.test(code)) name = code.slice(3);
  else if (/^Digit[0-9]$/.test(code)) name = code.slice(5);
  else if (/^Numpad[0-9]$/.test(code)) name = code.slice(6);
  else if (/^F([1-9]|1[0-2])$/.test(code)) name = code;
  else if (CODE_NAMES[code]) name = CODE_NAMES[code];
  else if (e.key && e.key.length === 1) name = e.key.toUpperCase();
  if (!name) return null;
  const primary = isMac ? e.metaKey : e.ctrlKey;
  const parts: string[] = [];
  if (primary) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  parts.push(name);
  return parts.join("+");
}

export function hasModifier(key: string): boolean {
  return /^(Ctrl|Alt)\+/.test(key);
}

export function presetBindings(preset: KeymapPresetId): Binding[] {
  return PRESET_TABLE.map((p) => ({ context: p.context, command: p.command, keys: [...p[preset]] }));
}

export function effectiveBindings(
  preset: KeymapPresetId = settings.get().keymapPreset,
  overrides: KeyOverride[] = settings.get().keyOverrides,
): Binding[] {
  const out = presetBindings(preset);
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

const MAC_SYMBOLS: Record<string, string> = { Ctrl: "⌘", Alt: "⌥", Shift: "⇧" };

/** Human-readable key, platform aware (⌘⇧Z on macOS, Ctrl+Shift+Z elsewhere). */
export function formatKey(key: string): string {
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

/** Accelerator string for Tauri native menus (only for keys with a modifier). */
export function toAccelerator(key: string): string | undefined {
  if (!hasModifier(key)) return undefined;
  const parts = key.split("+");
  const name = parts.pop()!;
  const mods = parts.map((p) => (p === "Ctrl" ? "CmdOrCtrl" : p));
  const keyName: Record<string, string> = { ".": "Period", ",": "Comma", Escape: "Esc", Delete: "Delete", Backspace: "Backspace" };
  return [...mods, keyName[name] ?? name].join("+");
}
