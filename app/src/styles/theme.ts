/**
 * Theme access for canvas renderers. Colors live in CSS variables
 * (styles/theme.css); renderers read a snapshot and re-read on change.
 *
 * The schematic/waveform palette ("Modern" follows the light/dark theme,
 * "Classic" is an LTspice-familiar grey-page palette) and the user's per-role
 * colour overrides are applied as inline custom properties on <html>.
 */
import { renderSettings, type PaletteId } from "../schematic/renderSettings";
import { settings } from "../settings/settings";
import { Emitter } from "../util/store";

export const themeChanged = new Emitter();

export type ResolvedTheme = "dark" | "light";

export function resolvedTheme(): ResolvedTheme {
  const pref = settings.get().theme;
  if (pref === "system") {
    return typeof matchMedia !== "undefined" && matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }
  return pref;
}

// ------------------------------------------------------------ colour roles

export interface ColorRole {
  /** Custom property name without the leading `--`. */
  name: string;
  label: string;
  group: "schematic" | "waveform";
}

/** Every editable colour, in the order the Colors pane lists them. */
export const COLOR_ROLES: ColorRole[] = [
  { name: "sch-bg", label: "Background", group: "schematic" },
  { name: "sch-grid", label: "Grid dots", group: "schematic" },
  { name: "sch-wire", label: "Wires", group: "schematic" },
  { name: "sch-junction", label: "Junctions", group: "schematic" },
  { name: "sch-symbol", label: "Component body", group: "schematic" },
  { name: "sch-fill", label: "Component fill", group: "schematic" },
  { name: "sch-pin", label: "Placeholder outline", group: "schematic" },
  { name: "sch-inst", label: "Instance name", group: "schematic" },
  { name: "sch-value", label: "Value", group: "schematic" },
  { name: "sch-attr", label: "Other attributes", group: "schematic" },
  { name: "sch-directive", label: "SPICE directives", group: "schematic" },
  { name: "sch-comment", label: "Comments", group: "schematic" },
  { name: "sch-label", label: "Net label text", group: "schematic" },
  { name: "sch-flag", label: "Unconnected marks", group: "schematic" },
  { name: "sch-ground", label: "Ground and COM", group: "schematic" },
  { name: "sch-anchor", label: "Anchor marks", group: "schematic" },
  { name: "sch-shape", label: "Drawn lines and shapes", group: "schematic" },
  { name: "sch-select", label: "Selection", group: "schematic" },
  { name: "sch-ghost", label: "Item being placed", group: "schematic" },
  { name: "sch-probe", label: "Probed net", group: "schematic" },
  { name: "sch-rubber", label: "Selection rectangle fill", group: "schematic" },
  { name: "sch-desk", label: "Desk (page view)", group: "schematic" },
  { name: "sch-sheet-border", label: "Page border (page view)", group: "schematic" },
  { name: "sch-sheet-shadow", label: "Page shadow (page view)", group: "schematic" },
  { name: "wave-bg", label: "Plot background", group: "waveform" },
  { name: "wave-grid", label: "Grid", group: "waveform" },
  { name: "wave-axis", label: "Axes", group: "waveform" },
  { name: "wave-text", label: "Axis text", group: "waveform" },
  { name: "wave-cursor-1", label: "Cursor 1", group: "waveform" },
  { name: "wave-cursor-2", label: "Cursor 2", group: "waveform" },
  ...Array.from({ length: 10 }, (_, i): ColorRole => ({ name: `trace-${i}`, label: `Trace ${i + 1}`, group: "waveform" })),
];

/**
 * Classic: grey page, blue wires, navy bodies, black bold text, pale-yellow
 * IC fill. Our own values, chosen to read like a familiar LTspice drawing.
 */
export const CLASSIC_PALETTE: Record<string, string> = {
  "sch-desk": "#8e8e8e",
  "sch-sheet-shadow": "rgba(0, 0, 0, 0.3)",
  "sch-sheet-border": "#7a7a7a",
  "sch-bg": "#c4c4c4",
  "sch-grid": "#3c3c3c",
  "sch-wire": "#0000f0",
  "sch-junction": "#0000f0",
  "sch-symbol": "#000086",
  "sch-fill": "#ffffcc",
  "sch-pin": "#4a4a8a",
  "sch-inst": "#000000",
  "sch-value": "#000000",
  "sch-attr": "#000000",
  "sch-directive": "#000000",
  "sch-comment": "#0000f0",
  "sch-label": "#000000",
  "sch-flag": "#000086",
  "sch-ground": "#000086",
  "sch-anchor": "#000000",
  "sch-select": "#e00000",
  "sch-ghost": "#7a3fb0",
  "sch-rubber": "rgba(224, 0, 0, 0.1)",
  "sch-shape": "#000086",
  "sch-probe": "#d40000",
  "wave-bg": "#000000",
  "wave-grid": "#3a3a3a",
  "wave-axis": "#9a9a9a",
  "wave-text": "#d0d0d0",
};

export function overrideKey(palette: PaletteId, theme: ResolvedTheme): string {
  return palette === "classic" ? "classic" : `modern-${theme}`;
}

/**
 * Inline custom properties for a palette selection: the Classic table (if
 * chosen) with the user's overrides on top. Modern without overrides is
 * `{}` (theme.css alone).
 */
export function paletteVars(palette: PaletteId, theme: ResolvedTheme, overrides: Record<string, Record<string, string>>): Record<string, string> {
  const base = palette === "classic" ? { ...CLASSIC_PALETTE } : {};
  return { ...base, ...(overrides[overrideKey(palette, theme)] ?? {}) };
}

let applied: string[] = [];

function applyPalette(): void {
  const root = document.documentElement;
  for (const n of applied) root.style.removeProperty(`--${n}`);
  const s = renderSettings.get();
  const vars = paletteVars(s.palette, resolvedTheme(), s.overrides);
  applied = Object.keys(vars);
  for (const [k, v] of Object.entries(vars)) root.style.setProperty(`--${k}`, v);
  root.dataset.schPalette = s.palette;
}

export function applyTheme(): void {
  if (typeof document === "undefined") return;
  document.documentElement.dataset.theme = resolvedTheme();
  applyPalette();
  cached = null;
  themeChanged.emit();
}

let cached: Map<string, string> | null = null;

/** Read a CSS custom property, e.g. `cssVar("--sch-wire")`. */
export function cssVar(name: string): string {
  if (typeof document === "undefined") return "#888";
  if (!cached) cached = new Map();
  let v = cached.get(name);
  if (v === undefined) {
    v = getComputedStyle(document.documentElement).getPropertyValue(name).trim() || "#888";
    cached.set(name, v);
  }
  return v;
}

/**
 * Run `fn` with the CSS theme temporarily switched (e.g. light colours for
 * printing) without notifying listeners; the theme is restored afterwards.
 */
export function withTheme<T>(theme: ResolvedTheme, fn: () => T): T {
  if (typeof document === "undefined") return fn();
  const root = document.documentElement;
  const prev = root.dataset.theme;
  const prevCache = cached;
  root.dataset.theme = theme;
  cached = null;
  try {
    return fn();
  } finally {
    if (prev === undefined) delete root.dataset.theme;
    else root.dataset.theme = prev;
    cached = prevCache;
  }
}

export function traceColor(i: number): string {
  return cssVar(`--trace-${((i % 10) + 10) % 10}`);
}

if (typeof window !== "undefined") {
  settings.subscribe(() => {
    if (document.documentElement.dataset.theme !== resolvedTheme()) applyTheme();
  });
  let last = renderSettings.get();
  renderSettings.subscribe(() => {
    const s = renderSettings.get();
    if (s.palette !== last.palette || s.overrides !== last.overrides) applyTheme();
    else themeChanged.emit();
    last = s;
  });
  matchMedia?.("(prefers-color-scheme: light)").addEventListener?.("change", () => applyTheme());
}
