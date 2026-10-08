/**
 * Keyboard profiles as JSON files (Settings > Keyboard > Export / Import).
 *
 *   {
 *     "format": "turbospice-keys",
 *     "version": 2,
 *     "profile": "kicad",
 *     "overrides": [{ "context": "schematic", "command": "sch.wire", "keys": ["F3"] }],
 *     "bindings": { "schematic": { "sch.wire": ["F3"], ... }, ... }
 *   }
 *
 * `profile` + `overrides` is what Import applies. `bindings` is the full
 * resolved keymap, written for people reading or sharing the file; a file
 * that has only `bindings` (hand-written, or from another tool) is imported
 * as overrides on top of the TurboSpice profile.
 */
import { normalizeProfileId, type KeyOverride, type KeymapPresetId, type Settings } from "../settings/settings";
import { effectiveBindings } from "./keymap";
import { CONTEXTS, type Context } from "./registry";

export const KEYMAP_FORMAT = "turbospice-keys";

interface KeymapFileV2 {
  format: typeof KEYMAP_FORMAT;
  version: 2;
  profile: KeymapPresetId;
  overrides: KeyOverride[];
  bindings?: Partial<Record<Context, Record<string, string[]>>>;
}

export function serializeKeymap(s: Pick<Settings, "keymapPreset" | "keyOverrides">, withBindings = true): string {
  const f: KeymapFileV2 = { format: KEYMAP_FORMAT, version: 2, profile: s.keymapPreset, overrides: s.keyOverrides };
  if (withBindings) {
    const bindings: Partial<Record<Context, Record<string, string[]>>> = {};
    for (const b of effectiveBindings(s.keymapPreset, s.keyOverrides)) {
      if (!b.keys.length) continue;
      (bindings[b.context] ??= {})[b.command] = b.keys;
    }
    f.bindings = bindings;
  }
  return JSON.stringify(f, null, 2) + "\n";
}

const isOverride = (o: unknown): o is KeyOverride => {
  const x = o as KeyOverride;
  return !!x && typeof x.command === "string" && typeof x.context === "string" && CONTEXTS.includes(x.context as Context) && Array.isArray(x.keys) && x.keys.every((k) => typeof k === "string");
};

/** Parse an exported keymap (v1 used `preset: "default" | "classic"`). */
export function parseKeymap(text: string): Pick<Settings, "keymapPreset" | "keyOverrides"> {
  const f = JSON.parse(text) as Partial<KeymapFileV2> & { preset?: string };
  if (!f || f.format !== KEYMAP_FORMAT) throw new Error("not a TurboSpice keyboard file");
  const profile = normalizeProfileId(f.profile ?? f.preset);
  if (Array.isArray(f.overrides)) return { keymapPreset: profile, keyOverrides: f.overrides.filter(isOverride) };
  if (f.bindings && typeof f.bindings === "object") {
    // A full keymap without overrides: everything that differs from the profile becomes an override.
    const base = effectiveBindings(profile, []);
    const keyOverrides: KeyOverride[] = [];
    for (const ctx of CONTEXTS) {
      const table = f.bindings[ctx];
      if (!table) continue;
      for (const [command, keys] of Object.entries(table)) {
        if (!Array.isArray(keys) || !keys.every((k) => typeof k === "string")) continue;
        const cur = base.find((b) => b.context === ctx && b.command === command);
        if (!cur || cur.keys.join(",") !== keys.join(",")) keyOverrides.push({ context: ctx, command, keys });
      }
    }
    return { keymapPreset: profile, keyOverrides };
  }
  throw new Error("the keyboard file has no overrides or bindings");
}
