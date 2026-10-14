/**
 * Schematic drawing settings owned by the renderer: the schematic font, pen
 * thickness, colour palette (plus per-role overrides), page view, hidden
 * attribute text and diagnostic badge visibility. Persisted on their own key
 * so the shared Settings shape doesn't change.
 *
 * Also the commands that toggle them (registered with `renderCommands`).
 */
import { Eye, FileImage, ClipboardCopy, Image as ImageIcon, Info, StickyNote, Unplug, type LucideIcon } from "lucide-react";
import type { CommandDef } from "../commands/registry";
import { Store } from "../util/store";

export interface SchematicFont {
  /** CSS family name tried first (fallbacks are always appended). */
  family: string;
  /** Multiplies every schematic text size. */
  sizeScale: number;
  bold: boolean;
}

export type PaletteId = "modern" | "classic";

export interface RenderSettings {
  font: SchematicFont;
  /** Pen thickness: base line width in screen pixels (1-10). */
  penThickness: number;
  palette: PaletteId;
  /**
   * Per-role colour overrides (`--sch-*` name without the prefix → CSS colour),
   * keyed by palette variant: "classic", "modern-light" or "modern-dark".
   */
  overrides: Record<string, Record<string, string>>;
  /** Draw the drawing sheet as a page on a desk (off: an endless canvas). */
  pageView: boolean;
  /** Show attribute windows marked invisible, dimmed (Ctrl+Shift+Alt+U). */
  showHiddenText: boolean;
  /** Show info-level live-diagnostic badges on the canvas. */
  infoBadges: boolean;
  /** Report wire ends that touch nothing (live diagnostics). */
  danglingWires: boolean;
  /**
   * Nudge symbol attribute text that lands on a wire, a net or data label or
   * another part's text (display only; the file keeps the symbol's windows).
   */
  declutter: boolean;
}

export const DEFAULT_FONT: SchematicFont = { family: "Arial", sizeScale: 1, bold: true };

export const DEFAULT_RENDER_SETTINGS: RenderSettings = {
  font: DEFAULT_FONT,
  penThickness: 1,
  palette: "modern",
  overrides: {},
  pageView: false,
  showHiddenText: false,
  infoBadges: false,
  danglingWires: false,
  declutter: true,
};

const KEY = "tspice.schematic.render.v1";

function load(): RenderSettings {
  try {
    const raw = typeof localStorage !== "undefined" ? localStorage.getItem(KEY) : null;
    if (raw) {
      const v = JSON.parse(raw) as Partial<RenderSettings>;
      return { ...DEFAULT_RENDER_SETTINGS, ...v, font: { ...DEFAULT_FONT, ...(v.font ?? {}) }, overrides: { ...(v.overrides ?? {}) } };
    }
  } catch {
    /* ignore corrupt settings */
  }
  return { ...DEFAULT_RENDER_SETTINGS };
}

export const renderSettings = new Store<RenderSettings>(load());

renderSettings.subscribe(() => {
  try {
    localStorage.setItem(KEY, JSON.stringify(renderSettings.get()));
  } catch {
    /* storage unavailable */
  }
});

export function updateRenderSettings(patch: Partial<RenderSettings>): void {
  renderSettings.set({ ...renderSettings.get(), ...patch });
}

export function clampPen(n: number): number {
  return Math.max(1, Math.min(10, Math.round(Number.isFinite(n) ? n : 1)));
}

// ------------------------------------------------------------ geometry version

let geomKey = "";
let geomVersion = 0;

/**
 * Bumps whenever a setting that changes scene geometry (text metrics, hidden
 * text) changes. Scene caches include it in their key.
 */
export function sceneStyleVersion(): number {
  const s = renderSettings.get();
  const k = `${s.font.family}|${s.font.sizeScale}|${s.font.bold}|${s.showHiddenText}`;
  if (k !== geomKey) {
    geomKey = k;
    geomVersion++;
  }
  return geomVersion;
}

// ------------------------------------------------------------ commands

/** Minimal view of the active schematic the image commands need. */
export interface RenderCommandHost {
  copyImage(): Promise<void>;
  exportImage(format: "png" | "svg"): Promise<void>;
}

/**
 * View toggles and image export. `getActive` returns the active schematic
 * (or null); toggles work without one.
 */
export function renderCommands(getActive: () => RenderCommandHost | null): CommandDef[] {
  const toggle = (id: string, title: string, key: "showHiddenText" | "pageView" | "infoBadges" | "danglingWires" | "declutter", icon: LucideIcon, keywords: string): CommandDef => ({
    id,
    title,
    category: "View",
    context: "schematic",
    icon,
    keywords,
    checked: () => renderSettings.get()[key],
    run: () => updateRenderSettings({ [key]: !renderSettings.get()[key] }),
  });
  const withDoc = (id: string, title: string, icon: LucideIcon, keywords: string, run: (h: RenderCommandHost) => Promise<void>): CommandDef => ({
    id,
    title,
    category: "File",
    context: "schematic",
    icon,
    keywords,
    enabled: () => getActive() !== null,
    run: () => {
      const h = getActive();
      if (h) return run(h);
    },
  });
  return [
    toggle("sch.showHiddenText", "Show Hidden Attribute Text", "showHiddenText", Eye, "invisible attributes windows reveal"),
    toggle("sch.pageView", "Page View", "pageView", StickyNote, "sheet paper page border"),
    toggle("sch.infoBadges", "Show Info Badges", "infoBadges", Info, "diagnostics hints markers"),
    toggle("sch.danglingWires", "Flag Dangling Wires", "danglingWires", Unplug, "diagnostics warnings wire end unconnected open stub"),
    toggle("sch.declutter", "Tidy Attribute Labels", "declutter", Eye, "label overlap crowding collision text placement nudge"),
    withDoc("sch.copyImage", "Copy Schematic Image", ClipboardCopy, "clipboard picture bitmap png", (h) => h.copyImage()),
    withDoc("sch.exportPng", "Export Schematic as PNG…", ImageIcon, "image picture bitmap save", (h) => h.exportImage("png")),
    withDoc("sch.exportSvg", "Export Schematic as SVG…", FileImage, "vector image save", (h) => h.exportImage("svg")),
  ];
}
