/**
 * Theme access for canvas renderers. Colors live in CSS variables
 * (styles/theme.css); renderers read a snapshot and re-read on change.
 */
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

export function applyTheme(): void {
  if (typeof document === "undefined") return;
  document.documentElement.dataset.theme = resolvedTheme();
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
  matchMedia?.("(prefers-color-scheme: light)").addEventListener?.("change", () => applyTheme());
}
