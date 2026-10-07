/**
 * Schematic view toggles and drafting options that aren't part of the shared
 * Settings (grid lives in settings.showGrid). Persisted separately; the
 * Drafting pane (draftingPane.tsx) edits them.
 */
import { Store } from "../util/store";

export type CursorStyle = "crosshair" | "fullCrosshair" | "arrow";
export type RightClickPart = "ltspice" | "menu";
export type DragEmpty = "pan" | "select";

export interface SchematicViewPrefs {
  unconnPins: boolean;
  anchors: boolean;
  /** Keep wire pieces that short two pins of one part (LTspice: "Allow direct component pin shorts"). */
  allowPinShorts: boolean;
  /** Scroll the view when the mouse nears the edge while wiring or moving. */
  autoScroll: boolean;
  /** Wires are drawn horizontal/vertical; Ctrl toggles while drawing. */
  orthoWires: boolean;
  /** Stretch keeps wires horizontal/vertical; Ctrl toggles while stretching. */
  orthoStretch: boolean;
  /** Stretch mode: clicking along an angled wire breaks it in two there. */
  cutAngledWires: boolean;
  /** Undo history size. */
  undoDepth: number;
  /** Reverse the mouse-wheel zoom direction. */
  reverseWheel: boolean;
  /** Cursor in editing modes. */
  cursorStyle: CursorStyle;
  /** Right-click on a part: open its editor (LTspice) or show the context menu. */
  rightClickPart: RightClickPart;
  /** Drag on empty space in the default mode: pan the view or draw a selection box. */
  dragEmpty: DragEmpty;
}

const KEY = "tspice.schematic.view.v1";

export const DRAFTING_DEFAULTS: SchematicViewPrefs = {
  unconnPins: true,
  anchors: false,
  allowPinShorts: false,
  autoScroll: true,
  orthoWires: true,
  orthoStretch: true,
  cutAngledWires: true,
  undoDepth: 500,
  reverseWheel: false,
  cursorStyle: "crosshair",
  rightClickPart: "ltspice",
  dragEmpty: "pan",
};

function load(): SchematicViewPrefs {
  try {
    const raw = typeof localStorage !== "undefined" ? localStorage.getItem(KEY) : null;
    if (raw) return { ...DRAFTING_DEFAULTS, ...(JSON.parse(raw) as Partial<SchematicViewPrefs>) };
  } catch {
    /* ignore */
  }
  return { ...DRAFTING_DEFAULTS };
}

export const viewPrefs = new Store<SchematicViewPrefs>(load());

viewPrefs.subscribe(() => {
  try {
    localStorage.setItem(KEY, JSON.stringify(viewPrefs.get()));
  } catch {
    /* storage unavailable */
  }
});

type BoolKey = { [K in keyof SchematicViewPrefs]: SchematicViewPrefs[K] extends boolean ? K : never }[keyof SchematicViewPrefs];

export function toggleViewPref(k: BoolKey): void {
  viewPrefs.set({ ...viewPrefs.get(), [k]: !viewPrefs.get()[k] });
}

export function setViewPrefs(patch: Partial<SchematicViewPrefs>): void {
  viewPrefs.set({ ...viewPrefs.get(), ...patch });
}

export function resetDraftingPrefs(): void {
  viewPrefs.set({ ...DRAFTING_DEFAULTS });
}
