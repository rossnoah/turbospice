/**
 * Platform-correct key and gesture names in UI text (REVIEW-2 G-08).
 *
 * UI strings are written with PC names ("Ctrl+click", "Alt+R", "hold Ctrl").
 * `platformText` rewrites them for the platform the app runs on: on macOS
 * the primary modifier is ⌘ (every gesture in the app reads `metaKey` there,
 * because ⌃-click is a right click), Alt is ⌥ and chords use Apple's symbol
 * order (⇧⌘Z). Elsewhere the text is unchanged apart from the physical
 * `Control` key, which is just Ctrl.
 *
 * `[[command.id]]` in a string is replaced by that command's key in the
 * active keyboard profile (so help text follows the user's profile).
 */
import { asPlatform, formatKey, keysFor, type Platform } from "./keymap";
import { setDescribeFilter, type Context } from "./registry";

const MOD = "(?:Ctrl|Control|Alt|Shift)";
const KEY = "(?:F\\d{1,2}\\b|Space\\b|Enter\\b|Backspace\\b|Delete\\b|Insert\\b|Tab\\b|Escape\\b|Up\\b|Down\\b|Left\\b|Right\\b|PageUp\\b|PageDown\\b|Home\\b|End\\b|[A-Z0-9](?![a-z])|[=\\-,./;'`\\[\\]?])";
const GESTURE = "(?:right-click|click|Click|drag|Drag|wheel|scroll|double-click)";

const CHORD = new RegExp(`\\b((?:${MOD}\\+)+)(${KEY})`, "g");
const GESTURE_RE = new RegExp(`\\b((?:${MOD}\\+)+)(${GESTURE})`, "g");
const MODS_ONLY = new RegExp(`\\b(${MOD}(?:\\+${MOD})+)\\b(?!\\+)`, "g");
const MAC_MOD: Record<string, string> = { Ctrl: "⌘", Control: "⌃", Alt: "⌥", Shift: "⇧" };
const MAC_ORDER = ["Control", "Alt", "Shift", "Ctrl"];

function macMods(mods: string[]): string {
  return MAC_ORDER.filter((m) => mods.includes(m))
    .map((m) => MAC_MOD[m])
    .join("");
}

/** The command's key in the active profile, formatted for the platform ("" when unbound). */
export function commandKeyText(command: string, context?: Context, platform?: Platform | boolean): string {
  const k = keysFor(command, context)[0];
  return k ? formatKey(k, platform) : "";
}

/** `text` with key chords, gestures and modifier names written the platform's way. */
export function platformText(text: string, platform?: Platform | boolean, context?: Context): string {
  const p = asPlatform(platform);
  let out = text.replace(/\[\[([a-z]+\.[A-Za-z]+)\]\]/g, (_, cmd: string) => commandKeyText(cmd, context, p));
  if (p !== "mac") return out.replace(/\bControl\+/g, "Ctrl+");
  // Placeholders keep already-converted chords out of the later passes.
  const done: string[] = [];
  const hold = (s: string) => `\uE000${done.push(s) - 1}\uE000`;
  out = out.replace(CHORD, (_, mods: string, key: string) => hold(formatKey(mods + key, "mac")));
  out = out.replace(GESTURE_RE, (_, mods: string, g: string) => hold(`${macMods(mods.split("+").filter(Boolean))}+${g}`));
  out = out.replace(MODS_ONLY, (m: string) => hold(macMods(m.split("+"))));
  // A lone modifier word ("hold Ctrl", "Ctrl: copy"); "Shift" stays a word, as in Apple's own text.
  out = out.replace(/\bCtrl\b(?![+/])/g, "⌘").replace(/\bAlt\b(?![+/])/g, "⌥");
  return out.replace(/\uE000(\d+)\uE000/g, (_, i: string) => done[Number(i)]);
}

// Command descriptions (tooltips, palette, help) use the platform's names.
setDescribeFilter((t) => platformText(t));
