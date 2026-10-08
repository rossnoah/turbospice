/**
 * Waveform viewer preferences (Settings › Waveforms): trace and cursor
 * widths, grid contrast, plot background and palette, expression options
 * (radians, plot.defs), the cursor readout placement and marching updates.
 * Persisted in localStorage; `plotColors()` resolves the colours the canvas
 * renderer and image export use.
 */
import { cssVar } from "../styles/theme";
import { Store } from "../util/store";
import { parsePlotDefs, type PlotDefs } from "./expr";

export type PlotBackground = "theme" | "dark" | "white";
export type PaletteId = "theme" | "classic" | "colorblind";

export interface WavePrefs {
  /** Trace line width in px. */
  traceWidth: number;
  /** Cursor line width in px. */
  cursorWidth: number;
  /** Grid line contrast, 0 (faint) … 1 (strong). */
  gridContrast: number;
  background: PlotBackground;
  palette: PaletteId;
  /** Trigonometric functions in expressions use radians (else degrees). */
  radians: boolean;
  /** User functions and parameters for expressions (LTspice `plot.defs`). */
  plotDefs: string;
  /** Cursor readout: floating card, or docked at the right edge (never over the data). */
  readoutDock: "float" | "right";
  /** Update plots while a simulation runs (marching waveforms). */
  marching: boolean;
}

export const DEFAULT_PREFS: WavePrefs = {
  traceWidth: 1.25,
  cursorWidth: 1,
  gridContrast: 0.55,
  background: "theme",
  palette: "theme",
  radians: true,
  plotDefs: "",
  readoutDock: "float",
  marching: true,
};

const KEY = "tspice.wave.v1";

function load(): WavePrefs {
  try {
    const raw = typeof localStorage !== "undefined" ? localStorage.getItem(KEY) : null;
    if (raw) return { ...DEFAULT_PREFS, ...(JSON.parse(raw) as Partial<WavePrefs>) };
  } catch {
    /* defaults */
  }
  return { ...DEFAULT_PREFS };
}

export const wavePrefs = new Store<WavePrefs>(load());

export function updateWavePrefs(patch: Partial<WavePrefs>): void {
  wavePrefs.set((p) => ({ ...p, ...patch }));
  try {
    localStorage.setItem(KEY, JSON.stringify(wavePrefs.get()));
  } catch {
    /* not persisted */
  }
}

export function resetWavePrefs(): void {
  updateWavePrefs({ ...DEFAULT_PREFS });
}

let defsCache: { text: string; defs: PlotDefs | null; errors: string[] } | null = null;

/** Parsed plot.defs (cached by text). */
export function plotDefs(): { defs: PlotDefs | null; errors: string[] } {
  const text = wavePrefs.get().plotDefs;
  if (!defsCache || defsCache.text !== text) {
    const r = text.trim() ? parsePlotDefs(text) : { defs: null, errors: [] };
    defsCache = { text, defs: r.defs, errors: r.errors };
  }
  return defsCache;
}

// ---------------------------------------------------------------- colours

/** Palettes other than the theme's (our own picks). */
const PALETTES: Record<Exclude<PaletteId, "theme">, { dark: string[]; light: string[] }> = {
  // Bright primaries on black, the classic oscilloscope look.
  classic: {
    dark: ["#00ff00", "#4d7cff", "#ff3b3b", "#00e5ff", "#ff40ff", "#ffff00", "#ff9a00", "#b0b0b0", "#7fff7f", "#ff7fbf"],
    light: ["#008a00", "#1f4fe0", "#d00000", "#008b9a", "#b000b0", "#9a8a00", "#d06a00", "#555555", "#2e7d32", "#c2185b"],
  },
  // Okabe–Ito: distinguishable with the common colour-vision deficiencies.
  colorblind: {
    dark: ["#56b4e9", "#e69f00", "#009e73", "#f0e442", "#cc79a7", "#d55e00", "#0072b2", "#ffffff", "#999999", "#88ccee"],
    light: ["#0072b2", "#e69f00", "#009e73", "#b8a600", "#cc79a7", "#d55e00", "#56b4e9", "#000000", "#777777", "#117733"],
  },
};

export interface PlotColors {
  bg: string;
  grid: string;
  axis: string;
  text: string;
  /** Strong foreground (annotations, run legend text). */
  fg: string;
  cursor: [string, string];
  accent: string;
  dark: boolean;
  trace(i: number, rgb?: string): string;
}

function luminance(c: string): number {
  const m = /^#([0-9a-f]{6})$/i.exec(c.trim());
  if (!m) {
    const r = /^rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)/i.exec(c.trim());
    if (!r) return 0.5;
    return (0.2126 * +r[1] + 0.7152 * +r[2] + 0.0722 * +r[3]) / 255;
  }
  const n = parseInt(m[1], 16);
  return (0.2126 * ((n >> 16) & 255) + 0.7152 * ((n >> 8) & 255) + 0.0722 * (n & 255)) / 255;
}

function mix(a: string, b: string, t: number): string {
  const p = (c: string) => {
    const m = /^#([0-9a-f]{6})$/i.exec(c.trim());
    if (m) {
      const n = parseInt(m[1], 16);
      return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
    }
    const r = /^rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)/i.exec(c.trim());
    return r ? [+r[1], +r[2], +r[3]] : [128, 128, 128];
  };
  const x = p(a);
  const y = p(b);
  const m = x.map((v, i) => Math.round(v + (y[i] - v) * t));
  return `rgb(${m[0]}, ${m[1]}, ${m[2]})`;
}

/**
 * Colours for drawing a plot. `override` forces a background (image export
 * in print colours uses "white").
 */
export function plotColors(override?: PlotBackground, prefs: WavePrefs = wavePrefs.get()): PlotColors {
  const bgPref = override ?? prefs.background;
  const themeBg = cssVar("--wave-bg");
  const themeDark = luminance(themeBg) < 0.5;
  const bg = bgPref === "dark" ? "#0b0e14" : bgPref === "white" ? "#ffffff" : themeBg;
  const dark = luminance(bg) < 0.5;
  const sameAsTheme = bgPref === "theme" || dark === themeDark;
  const text = sameAsTheme ? cssVar("--wave-text") : dark ? "#a3acbd" : "#3d4756";
  const axis = sameAsTheme ? cssVar("--wave-axis") : dark ? "#3a4458" : "#9aa5b5";
  const fg = dark ? "#e6e9ef" : "#1b2230";
  // Grid: from barely visible to clearly visible against the background.
  const grid = mix(bg, dark ? "#ffffff" : "#000000", 0.05 + 0.2 * Math.min(1, Math.max(0, prefs.gridContrast)));
  const cursor: [string, string] = sameAsTheme ? [cssVar("--wave-cursor-1"), cssVar("--wave-cursor-2")] : dark ? ["#fbbf24", "#f472b6"] : ["#b45309", "#be185d"];
  const pal = prefs.palette === "theme" ? null : PALETTES[prefs.palette][dark ? "dark" : "light"];
  const themeTraces = sameAsTheme ? null : PALETTES.classic[dark ? "dark" : "light"];
  return {
    bg,
    grid,
    axis,
    text,
    fg,
    cursor,
    accent: cssVar("--accent"),
    dark,
    trace(i: number, rgb?: string) {
      if (rgb) return rgb;
      const k = ((i % 10) + 10) % 10;
      if (pal) return pal[k];
      if (themeTraces) return themeTraces[k];
      return cssVar(`--trace-${k}`);
    },
  };
}
