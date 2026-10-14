/**
 * Dock layout of the main window: the Components/Project panel on the left,
 * Properties on the right and the tabbed output panel at the bottom. Each
 * can be shown/hidden and resized; the layout persists in localStorage.
 *
 * Pure state (no DOM besides the optional storage).
 */
import { Store } from "../../util/store";

/** Bottom panel tab id (any registered bottom panel; these are built in). */
export type BottomTab = string;
export const BOTTOM_TABS: BottomTab[] = ["problems", "log", "netlist", "measurements", "op"];
export type DockId = "left" | "right" | "bottom";

export interface DockState {
  open: boolean;
  /** Width (left/right) or height (bottom) in CSS pixels. */
  size: number;
}

export interface PanelLayout {
  left: DockState;
  right: DockState;
  bottom: DockState & { tab: BottomTab };
  /** Fraction of the left dock given to Components (the rest is Project). */
  leftSplit: number;
}

export const DEFAULT_LAYOUT: PanelLayout = {
  left: { open: true, size: 260 },
  right: { open: true, size: 300 },
  bottom: { open: true, size: 190, tab: "problems" },
  leftSplit: 0.62,
};

export const SIZE_LIMITS: Record<DockId, [number, number]> = {
  left: [180, 560],
  right: [220, 620],
  bottom: [90, 640],
};

export const LAYOUT_KEY = "tspice.layout.v1";

const clamp = (v: unknown, lo: number, hi: number, dflt: number) => (typeof v === "number" && Number.isFinite(v) ? Math.max(lo, Math.min(hi, v)) : dflt);

function dock(raw: unknown, id: DockId): DockState {
  const d = DEFAULT_LAYOUT[id];
  const r = (raw && typeof raw === "object" ? raw : {}) as Partial<DockState>;
  const [lo, hi] = SIZE_LIMITS[id];
  return { open: typeof r.open === "boolean" ? r.open : d.open, size: Math.round(clamp(r.size, lo, hi, d.size)) };
}

/** Bottom tabs older builds had (the LTspice comparison panel). */
const REMOVED_TABS = new Set(["compare"]);

/** Parse a stored layout, falling back to defaults for anything missing or invalid. */
export function parseLayout(text: string | null | undefined): PanelLayout {
  let raw: Record<string, unknown> = {};
  try {
    const v: unknown = text ? JSON.parse(text) : {};
    if (v && typeof v === "object") raw = v as Record<string, unknown>;
  } catch {
    /* corrupt: defaults */
  }
  const b = (raw.bottom ?? {}) as { tab?: unknown };
  const valid = typeof b.tab === "string" && /^[\w.-]{1,40}$/.test(b.tab) && !REMOVED_TABS.has(b.tab);
  const tab = valid ? (b.tab as string) : DEFAULT_LAYOUT.bottom.tab;
  return {
    left: dock(raw.left, "left"),
    right: dock(raw.right, "right"),
    bottom: { ...dock(raw.bottom, "bottom"), tab },
    leftSplit: clamp(raw.leftSplit, 0.15, 0.9, DEFAULT_LAYOUT.leftSplit),
  };
}

type Storage = Pick<globalThis.Storage, "getItem" | "setItem">;

const storage = (): Storage | null => (typeof localStorage !== "undefined" ? localStorage : null);

export function loadLayout(s: Storage | null = storage()): PanelLayout {
  try {
    return parseLayout(s?.getItem(LAYOUT_KEY));
  } catch {
    return parseLayout(null);
  }
}

export function saveLayout(l: PanelLayout, s: Storage | null = storage()): void {
  try {
    s?.setItem(LAYOUT_KEY, JSON.stringify(l));
  } catch {
    /* storage unavailable */
  }
}

export const panelLayout = new Store<PanelLayout>(loadLayout());
panelLayout.subscribe(() => saveLayout(panelLayout.get()));

export function setDock(id: DockId, patch: Partial<DockState>): void {
  const l = panelLayout.get();
  const [lo, hi] = SIZE_LIMITS[id];
  const next = { ...l[id], ...patch };
  next.size = Math.round(Math.max(lo, Math.min(hi, next.size)));
  panelLayout.set({ ...l, [id]: next });
}

/**
 * The panel last asked to show (Show Log, View > Properties…). The phone
 * layout has no docks and opens it in a sheet instead.
 */
export const panelRequest = new Store<string | null>(null);

/** First panel of each side dock, for `panelRequest`. */
const SIDE_PANEL: Record<"left" | "right", string> = { left: "components", right: "properties" };

export function toggleDock(id: DockId, open = !panelLayout.get()[id].open): void {
  setDock(id, { open });
  if (open) {
    panelRequest.set(null);
    panelRequest.set(id === "bottom" ? panelLayout.get().bottom.tab : SIDE_PANEL[id]);
  }
}

/** Show the bottom panel on `tab` (or hide it if that tab is already showing and `toggle`). */
export function showBottomTab(tab: BottomTab, toggle = false): void {
  const l = panelLayout.get();
  const open = toggle && l.bottom.open && l.bottom.tab === tab ? false : true;
  panelLayout.set({ ...l, bottom: { ...l.bottom, open, tab } });
  if (open) {
    panelRequest.set(null);
    panelRequest.set(tab);
  }
}

export function setLeftSplit(f: number): void {
  panelLayout.set({ ...panelLayout.get(), leftSplit: Math.max(0.15, Math.min(0.9, f)) });
}

export function resetLayout(): void {
  panelLayout.set(DEFAULT_LAYOUT);
}
