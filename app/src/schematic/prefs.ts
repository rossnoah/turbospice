/**
 * Schematic view toggles that aren't part of the shared Settings
 * (grid lives in settings.showGrid). Persisted separately.
 */
import { Store } from "../util/store";

export interface SchematicViewPrefs {
  unconnPins: boolean;
  anchors: boolean;
}

const KEY = "tspice.schematic.view.v1";
const DEFAULTS: SchematicViewPrefs = { unconnPins: true, anchors: false };

function load(): SchematicViewPrefs {
  try {
    const raw = typeof localStorage !== "undefined" ? localStorage.getItem(KEY) : null;
    if (raw) return { ...DEFAULTS, ...(JSON.parse(raw) as Partial<SchematicViewPrefs>) };
  } catch {
    /* ignore */
  }
  return { ...DEFAULTS };
}

export const viewPrefs = new Store<SchematicViewPrefs>(load());

viewPrefs.subscribe(() => {
  try {
    localStorage.setItem(KEY, JSON.stringify(viewPrefs.get()));
  } catch {
    /* storage unavailable */
  }
});

export function toggleViewPref(k: keyof SchematicViewPrefs): void {
  viewPrefs.set({ ...viewPrefs.get(), [k]: !viewPrefs.get()[k] });
}
