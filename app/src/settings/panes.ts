/**
 * Settings dialog pages. Each area registers its own pane from its own file:
 *
 *   registerSettingsPane({
 *     id: "drafting", title: "Drafting", order: 30,
 *     keywords: "wires ortho grid pin shorts",
 *     render: () => <DraftingPane />,
 *     reset: () => drafting.reset(),
 *   });
 *
 * The dialog lists panes by `order` and shows a Reset button that calls
 * `reset`. Its search filters the rows of every pane (settings/prefs.tsx);
 * `searchPanes` matches whole panes by title, keywords and `searchText`.
 */
import type { ComponentType, ReactNode } from "react";
import { Emitter } from "../util/store";

export interface SettingsPane {
  id: string;
  title: string;
  icon?: ComponentType<{ size?: number }>;
  /** Sort key: lower first. Built-in panes use multiples of 10. */
  order?: number;
  /** Extra words the search box matches (setting names, LTspice tab names). */
  keywords?: string;
  /** Labels of the individual settings, so a search can say which pane has them. */
  searchText?: string[];
  render: () => ReactNode;
  /**
   * The pane's settings as plain rows, for search across panes and the
   * Changed view (default: `render`). Panes laid out around a canvas or a
   * table give their rows here.
   */
  rows?: () => ReactNode;
  /** Extra footer content while the pane is shown (Simulator: its .options line). */
  footer?: () => ReactNode;
  /** Put this pane's settings back to their defaults. */
  reset?: () => void;
}

const panes = new Map<string, SettingsPane>();
export const panesChanged = new Emitter();

export function registerSettingsPane(p: SettingsPane): () => void {
  panes.set(p.id, p);
  panesChanged.emit();
  return () => {
    if (panes.get(p.id) === p) panes.delete(p.id);
    panesChanged.emit();
  };
}

export function settingsPanes(): SettingsPane[] {
  return [...panes.values()].sort((a, b) => (a.order ?? 500) - (b.order ?? 500) || a.title.localeCompare(b.title));
}

export function getSettingsPane(id: string): SettingsPane | undefined {
  return panes.get(id);
}

/** Panes matching a search, with the matching setting labels. */
export function searchPanes(query: string, list: SettingsPane[] = settingsPanes()): { pane: SettingsPane; hits: string[] }[] {
  const q = query.trim().toLowerCase();
  if (!q) return list.map((pane) => ({ pane, hits: [] }));
  const words = q.split(/\s+/);
  const out: { pane: SettingsPane; hits: string[] }[] = [];
  for (const pane of list) {
    const hay = `${pane.title} ${pane.keywords ?? ""} ${(pane.searchText ?? []).join(" ")}`.toLowerCase();
    if (!words.every((w) => hay.includes(w))) continue;
    const hits = (pane.searchText ?? []).filter((t) => words.some((w) => t.toLowerCase().includes(w)));
    out.push({ pane, hits });
  }
  return out;
}

/**
 * LTspice's Settings tabs (Tools > Settings) and where each lives here. Panes
 * marked `excluded` are deliberately not reproduced; the reason is shown in
 * ACTIONS.md. Checked by panes.test.ts against the registered panes.
 */
export const LTSPICE_SETTINGS_TABS: { tab: string; pane: string | null; owner: string; excluded?: string }[] = [
  { tab: "Compression", pane: "simulation", owner: "simulate" },
  { tab: "Save Defaults", pane: "simulation", owner: "simulate" },
  { tab: "SPICE", pane: "simulation", owner: "simulate" },
  { tab: "Schematic (drafting options)", pane: "drafting", owner: "edit" },
  { tab: "Netlist Options", pane: "netlist", owner: "netlist-hier" },
  { tab: "Search Paths", pane: "paths", owner: "platform" },
  { tab: "Waveforms", pane: "waveforms", owner: "waveform" },
  { tab: "Operation", pane: "simulator", owner: "platform" },
  { tab: "Hacks!", pane: null, owner: "platform", excluded: "Deprecated in LTspice itself; its options are either always on or engine options." },
  { tab: "Internet", pane: null, owner: "platform", excluded: "Update checks and analytics talk to ADI's servers. TurboSpice's own usage data is under Settings › Privacy." },
  { tab: "Color Preferences (separate dialog)", pane: "colors", owner: "render" },
  { tab: "Keyboard Shortcut Editor", pane: "keyboard", owner: "platform" },
];
