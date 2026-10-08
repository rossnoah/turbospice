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
/**
 * Plot look. "app" (TurboSpice) has LTspice's layout (trace names spread
 * above the plot in their colour, dotted grid, unit-suffixed tick labels,
 * no axis titles, crosshair cursors) in our own colours, following the app
 * theme. "ltspice" is LTspice's black window. "publication" is a journal
 * figure: white, black frame with inward ticks on all sides, faint grid,
 * axis titles carrying the units, a boxed legend inside the plot, and line
 * styles that survive greyscale printing.
 */
export type PlotThemeId = "app" | "ltspice" | "publication";
/** What to plot when results open with no saved plot settings (.plt). */
export type AutoPlot = "none" | "labelled";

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
  /** Cursor readout: floating card, or docked in a column right of the plot (never over the data). */
  readoutDock: "float" | "right";
  /** Update plots while a simulation runs (marching waveforms). */
  marching: boolean;
  /** Plot theme (see PlotThemeId). */
  plotTheme: PlotThemeId;
  /**
   * After a run with no .plt: "none" opens an empty plot (as LTspice does);
   * "labelled" plots the nets the user named (not N001-style nets).
   */
  autoPlot: AutoPlot;
  /** Cursor readout: show the group delay column for AC data. */
  readoutGroupDelay: boolean;
  /** Where the floating cursor readout / integrate card were last dragged (px from the view's top-right). */
  readoutPos: FloatPos | null;
  /** Docked readout column: width (px) and whether it is folded to a thin strip. */
  readoutWidth: number;
  readoutCollapsed: boolean;
  integratePos: FloatPos | null;
}

export interface FloatPos {
  right: number;
  top: number;
}

export const DEFAULT_PREFS: WavePrefs = {
  traceWidth: 1.25,
  cursorWidth: 1,
  gridContrast: 0.55,
  background: "theme",
  palette: "theme",
  radians: true,
  plotDefs: "",
  readoutDock: "right",
  marching: true,
  plotTheme: "app",
  autoPlot: "none",
  readoutGroupDelay: false,
  readoutPos: null,
  readoutWidth: 256,
  readoutCollapsed: false,
  integratePos: null,
};

const KEY = "tspice.wave.v1";

function load(): WavePrefs {
  try {
    const raw = typeof localStorage !== "undefined" ? localStorage.getItem(KEY) : null;
    if (raw) {
      const saved = JSON.parse(raw) as Partial<WavePrefs>;
      // Before plot themes the readout floated over the data by default (REVIEW-1 R1-05): dock it.
      if (saved.plotTheme === undefined) delete saved.readoutDock;
      return { ...DEFAULT_PREFS, ...saved };
    }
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

/** TurboSpice trace colours: saturated, well separated, readable on white (light) or near-black (dark). */
export const TURBO_TRACES = {
  light: ["#1565c0", "#d32f2f", "#2e7d32", "#e65100", "#7b1fa2", "#00838f", "#c2185b", "#6d4c41", "#455a64", "#9e9d24"],
  dark: ["#4fc3f7", "#ff6b6b", "#7ee07e", "#ffb74d", "#ce93d8", "#4dd0e1", "#f48fb1", "#bcaaa4", "#b0bec5", "#e6ee9c"],
};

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
  /**
   * Colour of `.step` run `i` (REVIEW-1 R1-04): a dedicated palette of
   * well-separated hues that never wraps (see `stepPalette`).
   */
  step(i: number): string;
  /** Typography, grid and frame style of the plot theme. */
  style: PlotStyle;
}

/** Non-colour look of a plot theme. */
export interface PlotStyle {
  theme: PlotThemeId;
  /** CSS font family for every plot text. */
  font: string;
  /** Tick labels: size (px) and weight. */
  tickSize: number;
  tickWeight: number;
  /** Axis titles (null: none, as in LTspice). */
  titleSize: number | null;
  /** Legend (trace names). */
  legendSize: number;
  legendWeight: number;
  /** Legend: names spread across the top in trace colour (LTspice), or a box of line samples + names inside the plot (figure). */
  legend: "spread" | "boxed";
  /** Major grid dash pattern (CSS px; [] = solid). */
  gridDash: number[];
  /** Minor gridlines: on every axis, only on log axes, or none. */
  minorGrid: "all" | "log" | "none";
  minorDash: number[];
  /** Minor gridline opacity relative to the major grid colour. */
  minorAlpha: number;
  /** Tick marks outside or inside the frame; mirrored on the top/right edges. */
  tickDir: "out" | "in";
  mirrorTicks: boolean;
  /** Trace width override in CSS px (null: the preference). */
  traceWidth: number | null;
  /** Tick labels: LTspice keeps the shared prefix on zero ("0ms"), uses fixed decimals and a hyphen minus. */
  ltspiceTicks: boolean;
  /** Cursor line dash pattern. */
  cursorDash: number[];
  /** Cursor number tags at the top of the plot. */
  cursorTags: boolean;
  /**
   * Where a cursor crosses its trace: the cursor number beside a plain
   * crosshair (LTspice), the number in a filled tag (TurboSpice), or a
   * small numbered ring (figure).
   */
  cursorMarker: "number" | "tag" | "ring";
  /** Draw the horizontal line of the crosshair through each crossing. */
  cursorHorizontal: boolean;
  /** Line style per trace (unstepped panes), so traces differ without colour; null: all solid. */
  traceDashes: number[][] | null;
  /** Tick labels are plain numbers; the unit (with its SI prefix) goes in the axis title. */
  unitInTitle: boolean;
  /** Show the `.step` colour key row under the legend (LTspice has none). */
  stepKey: boolean;
  /** Trace names in a stepped plot: neutral foreground, or the trace's own colour (LTspice). */
  stepLabels: "neutral" | "trace";
  /** Major tick length and the gap between the frame and the y (and x) tick labels, CSS px. */
  tickLen: number;
  labelGap: number;
  xLabelGap: number;
  /** Size the left/right margins to the widest tick label (LTspice) instead of fixed margins. */
  fitMargins: boolean;
  /** Trace width counts device pixels on screen (LTspice's 1 px pens stay 1 px on HiDPI). */
  pixelTraces: boolean;
  /**
   * Height of the legend strip above the frame when the legend overlays the
   * canvas (LTspice: names sit in a thin band over the top edge), or null
   * for the legend row above the canvas.
   */
  legendBand: number | null;
}

/** Theme choices for menus and settings. */
export const PLOT_THEMES: { id: PlotThemeId; label: string }[] = [
  { id: "app", label: "TurboSpice" },
  { id: "ltspice", label: "LTspice" },
  { id: "publication", label: "Publication" },
];

const SANS = "ui-sans-serif, system-ui, -apple-system, 'Segoe UI', sans-serif";

export const APP_STYLE: PlotStyle = {
  theme: "app",
  font: SANS,
  tickSize: 12,
  tickWeight: 600,
  titleSize: null,
  legendSize: 12.5,
  legendWeight: 600,
  legend: "spread",
  gridDash: [1, 2],
  minorGrid: "log",
  minorDash: [1, 3],
  minorAlpha: 0.7,
  tickDir: "out",
  mirrorTicks: false,
  traceWidth: null,
  ltspiceTicks: true,
  cursorDash: [4, 3],
  cursorTags: false,
  cursorMarker: "tag",
  cursorHorizontal: true,
  traceDashes: null,
  unitInTitle: false,
  stepKey: true,
  stepLabels: "neutral",
  tickLen: 4,
  labelGap: 7,
  xLabelGap: 7,
  fitMargins: false,
  pixelTraces: false,
  legendBand: null,
};

export const LTSPICE_STYLE: PlotStyle = {
  theme: "ltspice",
  font: "Arial, 'Helvetica Neue', Helvetica, sans-serif",
  tickSize: 14,
  tickWeight: 700,
  titleSize: null,
  legendSize: 14,
  legendWeight: 700,
  legend: "spread",
  gridDash: [1.5, 1.5],
  minorGrid: "log",
  minorDash: [1.5, 1.5],
  minorAlpha: 1,
  tickDir: "out",
  mirrorTicks: false,
  traceWidth: 1,
  ltspiceTicks: true,
  cursorDash: [3, 3],
  cursorTags: false,
  cursorMarker: "number",
  cursorHorizontal: true,
  traceDashes: null,
  unitInTitle: false,
  stepKey: false,
  stepLabels: "trace",
  tickLen: 8,
  labelGap: 8,
  xLabelGap: 9.5,
  fitMargins: true,
  pixelTraces: true,
  legendBand: 17.5,
};

/** Publication line styles: solid, dashed, dotted, dash-dot, long dash, … (greyscale-safe). */
export const PUBLICATION_DASHES: number[][] = [[], [7, 3], [1.5, 2.5], [8, 3, 1.5, 3], [14, 4], [3, 3], [8, 3, 1.5, 3, 1.5, 3]];

export const PUBLICATION_STYLE: PlotStyle = {
  theme: "publication",
  font: "'Helvetica Neue', Helvetica, Arial, sans-serif",
  tickSize: 11,
  tickWeight: 400,
  titleSize: 12,
  legendSize: 11,
  legendWeight: 400,
  legend: "boxed",
  gridDash: [],
  minorGrid: "none",
  minorDash: [],
  minorAlpha: 0,
  tickDir: "in",
  mirrorTicks: true,
  traceWidth: 1.5,
  ltspiceTicks: false,
  // Solid grey hairlines, vertical only: never mistaken for a trace's dash pattern.
  cursorDash: [],
  cursorTags: false,
  cursorMarker: "ring",
  cursorHorizontal: false,
  traceDashes: PUBLICATION_DASHES,
  unitInTitle: true,
  stepKey: true,
  stepLabels: "neutral",
  tickLen: 4,
  labelGap: 4,
  xLabelGap: 4,
  fitMargins: false,
  pixelTraces: false,
  legendBand: null,
};

/** LTspice-style trace colour order on black: green, blue (lightened to read on black), red, teal, magenta, grey, … */
export const LTSPICE_TRACES = ["#00ff00", "#5078ff", "#ff0000", "#00b4b4", "#ff00ff", "#909090", "#c8c800", "#008c00", "#8080ff", "#c85000"];
/**
 * Publication: black first, then dark, well-separated hues (colour-blind
 * safe Okabe–Ito picks, darkened); with the per-trace dashes they stay
 * apart in greyscale.
 */
export const PUBLICATION_TRACES = ["#000000", "#0072b2", "#c0392b", "#009e73", "#7a3e9d", "#d55e00", "#555555", "#56b4e9", "#b8860b", "#cc79a7"];

/** OKLCH (L 0..1, C, hue in degrees) to an sRGB hex colour, reducing chroma until it fits the gamut. */
export function oklch(l: number, c: number, h: number): string {
  const lin = (cc: number) => {
    const a = cc * Math.cos((h * Math.PI) / 180);
    const b = cc * Math.sin((h * Math.PI) / 180);
    const l_ = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3;
    const m_ = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3;
    const s_ = (l - 0.0894841775 * a - 1.291485548 * b) ** 3;
    return [
      4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
      -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
      -0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_,
    ];
  };
  let rgb = lin(c);
  for (let cc = c; cc > 0 && rgb.some((v) => v < -1e-4 || v > 1 + 1e-4); cc -= 0.005) rgb = lin(cc);
  const enc = (v: number) => {
    const x = Math.min(1, Math.max(0, v));
    const g = x <= 0.0031308 ? 12.92 * x : 1.055 * x ** (1 / 2.4) - 0.055;
    return Math.round(g * 255)
      .toString(16)
      .padStart(2, "0");
  };
  return `#${rgb.map(enc).join("")}`;
}

/** Hue order of the first 12 steps: neighbouring steps are far apart on the colour wheel. */
const STEP_HUES = [255, 30, 145, 75, 310, 200, 0, 110, 280, 50, 175, 335];
/** Lighter (1) or darker (0) shade per step, alternating around the hue circle so close hues differ in lightness too. */
const STEP_LIGHT = [1, 0, 0, 0, 1, 0, 1, 1, 0, 1, 1, 0];

/**
 * Colour of `.step` run `i` on a dark or light background (REVIEW-1 R1-04).
 * The first 12 steps get 12 distinct OKLCH hues, alternating between two
 * lightness levels; steps 13 to 24 repeat the hues with the lightness
 * swapped, steps 25 to 36 shift them by 15° at a middle lightness, and
 * later steps are spread by the golden angle. Never wraps to an earlier
 * colour, unlike the 10-colour trace palettes.
 */
export function stepPalette(i: number, dark: boolean): string {
  const k = Math.max(0, Math.floor(i));
  const [lo, hi, mid] = dark ? [0.63, 0.81, 0.72] : [0.47, 0.63, 0.55];
  if (k < 36) {
    const ring = Math.floor(k / 12);
    const j = k % 12;
    const light = ring === 2 ? mid : (STEP_LIGHT[j] === 1) !== (ring === 1) ? hi : lo;
    return oklch(light, ring === 2 ? 0.11 : 0.16, STEP_HUES[j] + (ring === 2 ? 15 : 0));
  }
  return oklch([lo, mid, hi][k % 3], 0.14, (k * 137.508) % 360);
}

function fixedColors(id: "ltspice" | "publication"): PlotColors {
  if (id === "ltspice")
    return {
      bg: "#000000",
      grid: "#646464",
      axis: "#afafaf",
      text: "#afafaf",
      fg: "#ffffff",
      cursor: ["#ffffff", "#ffffff"],
      accent: "#ffffff",
      dark: true,
      trace: (i, rgb) => rgb || LTSPICE_TRACES[((i % 10) + 10) % 10],
      // LTspice colours the steps in its trace order (green, blue, red, …);
      // past its palette the step palette continues, so no two steps share a colour.
      step: (i) => (i >= 0 && i < LTSPICE_TRACES.length ? LTSPICE_TRACES[i] : stepPalette(i, true)),
      style: LTSPICE_STYLE,
    };
  return {
    bg: "#ffffff",
    grid: "#e3e3e3",
    axis: "#000000",
    text: "#000000",
    fg: "#000000",
    cursor: ["#a6a6a6", "#a6a6a6"],
    accent: "#0072b2",
    dark: false,
    trace: (i, rgb) => rgb || PUBLICATION_TRACES[((i % 10) + 10) % 10],
    step: (i) => stepPalette(i, false),
    style: PUBLICATION_STYLE,
  };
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
 * Colours (and style) for drawing a plot, from the plot theme preference.
 * `override` picks another plot theme, or forces a background in the app
 * theme (image export in print colours uses "white").
 */
export function plotColors(override?: PlotBackground | PlotThemeId, prefs: WavePrefs = wavePrefs.get()): PlotColors {
  const themeId: PlotThemeId = override === "ltspice" || override === "publication" || override === "app" ? override : override ? "app" : prefs.plotTheme;
  if (themeId === "ltspice" || themeId === "publication") return fixedColors(themeId);
  const bgPref: PlotBackground = override && override !== "app" ? (override as PlotBackground) : prefs.background;
  const themeBg = cssVar("--wave-bg");
  const themeDark = luminance(themeBg) < 0.5;
  const bg = bgPref === "dark" ? "#0b0e14" : bgPref === "white" ? "#ffffff" : themeBg;
  const dark = luminance(bg) < 0.5;
  // LTspice-like contrast: dark labels on white, light labels on dark.
  const text = dark ? "#cfd6e0" : "#1f2733";
  const axis = dark ? "#6b7586" : "#8a94a3";
  const fg = dark ? "#e6e9ef" : "#111827";
  // Dotted grid: from faint to clearly visible against the background.
  const grid = mix(bg, dark ? "#ffffff" : "#000000", 0.12 + 0.4 * Math.min(1, Math.max(0, prefs.gridContrast)));
  const sameAsTheme = bgPref === "theme" || dark === themeDark;
  const cursor: [string, string] = sameAsTheme ? [cssVar("--wave-cursor-1"), cssVar("--wave-cursor-2")] : dark ? ["#fbbf24", "#f472b6"] : ["#b45309", "#be185d"];
  const pal = prefs.palette === "theme" ? TURBO_TRACES[dark ? "dark" : "light"] : PALETTES[prefs.palette][dark ? "dark" : "light"];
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
      return pal[((i % 10) + 10) % 10];
    },
    step: (i) => stepPalette(i, dark),
    style: APP_STYLE,
  };
}
