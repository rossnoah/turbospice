/**
 * Panel registry: anything can contribute a panel to a dock.
 *
 *   registerPanel({ id: "components", dock: "left", title: "Components", icon: Cpu, render: () => <ComponentsPanel /> });
 *
 * Left/right docks stack their panels vertically; the bottom dock shows them
 * as tabs (the id is the tab id used by `showBottomTab`). Panels render for
 * whatever document is active (read it from `workspace.activeDoc()`).
 */
import type { ComponentType, ReactNode } from "react";
import { Emitter } from "../../util/store";
import type { DockId } from "./panelLayout";

export interface PanelDef {
  id: string;
  dock: DockId;
  title: string;
  icon?: ComponentType<{ size?: number; className?: string }>;
  /** Sort key within the dock (lower first). */
  order?: number;
  render: () => ReactNode;
  /** Small extra in the panel header / tab (counts, buttons). */
  badge?: () => ReactNode;
  /** True when the panel has nothing for the active document; the dock then shrinks it to its header (left/right) or folds the bottom dock. */
  idle?: () => boolean;
}

const panels = new Map<string, PanelDef>();
export const panelsChanged = new Emitter();

export function registerPanel(def: PanelDef): () => void {
  panels.set(def.id, def);
  panelsChanged.emit();
  return () => {
    if (panels.get(def.id) === def) panels.delete(def.id);
    panelsChanged.emit();
  };
}

export function panelsIn(dock: DockId): PanelDef[] {
  return [...panels.values()].filter((p) => p.dock === dock).sort((a, b) => (a.order ?? 0) - (b.order ?? 0));
}

export function getPanel(id: string): PanelDef | undefined {
  return panels.get(id);
}
