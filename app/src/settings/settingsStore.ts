/**
 * A Store kept in the settings object, under `settings.ext[namespace]`.
 *
 * Everything TurboSpice remembers between launches lives in that one object
 * (src/settings/settings.ts): the desktop app saves it to settings.json,
 * Settings › Export/Import and the Reset buttons cover it, and the browser
 * build keeps it in localStorage. Modules that want a Store of their own (for
 * synchronous reads and React's useStore) get it here, never from
 * localStorage directly; storage.test.ts enforces that.
 *
 * `normalize` turns the stored value (undefined at first, or written by an
 * older version) into a complete one, filling in defaults.
 */
import { Store } from "../util/store";
import { settings, updateSettings } from "./settings";

export function settingsStore<T extends object>(namespace: string, normalize: (raw: Record<string, unknown> | undefined) => T): Store<T> {
  let raw = settings.get().ext[namespace];
  const store = new Store<T>(normalize(raw));
  // What each side last saw, so each reacts only to the other's changes.
  let value = store.get();
  store.subscribe(() => {
    if (store.get() === value) return;
    value = store.get();
    raw = value as Record<string, unknown>;
    updateSettings({ ext: { ...settings.get().ext, [namespace]: raw } });
  });
  // The settings file loading, Import and Reset replace the whole object.
  settings.subscribe(() => {
    const next = settings.get().ext[namespace];
    if (next === raw) return;
    raw = next;
    value = normalize(next);
    store.set(value);
  });
  return store;
}
