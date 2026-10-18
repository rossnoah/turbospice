/**
 * Product analytics (PostHog). On in production builds that have
 * `VITE_POSTHOG_KEY` set (see `app/.env`), off in dev, under automation
 * (Playwright) and when the user turns off "Share anonymous usage data".
 *
 * posthog-js loads lazily after startup, from our own bundle: the
 * `no-external` build carries session replay, surveys and error tracking, so
 * nothing is fetched from PostHog's CDN (cross-origin scripts would be
 * blocked by the web build's `Cross-Origin-Embedder-Policy`).
 *
 * Events are queued until it loads. Our own events carry kinds, extensions and
 * counts only. Autocapture and session replay are not that strict: clicked
 * elements' text and attributes, and replayed page text, can carry file names,
 * full paths and signal names. Inputs, the netlist editor, the status bar and
 * every canvas (schematic, waveforms) are masked or blocked. The Privacy
 * setting's tip says so; keep the two in step.
 *
 * There are no accounts, so each install is one anonymous person (its random
 * PostHog id). Its profile carries the setup (platform, version, keyboard
 * profile, theme, ...) and lifetime counts kept in localStorage, so users can
 * be told apart and segmented without anything that identifies them.
 */
import type { PostHogInterface as PostHog } from "posthog-js/dist/module.full.no-external";
import { isTauri, isWeb } from "../bridge";
import { defineSettings, settings } from "../settings/settings";

export const analyticsPrefs = defineSettings("analytics", { enabled: true });

const KEY = import.meta.env.VITE_POSTHOG_KEY as string | undefined;
const HOST = (import.meta.env.VITE_POSTHOG_HOST as string | undefined) || "https://us.i.posthog.com";
/** Allowed in `vite dev` with `VITE_POSTHOG_DEV=1` (for checking events). */
const AVAILABLE = !!KEY && (!import.meta.env.DEV || import.meta.env.VITE_POSTHOG_DEV === "1") && typeof navigator !== "undefined" && !navigator.webdriver;

let client: PostHog | null = null;
let loading = false;
const queue: [string, Record<string, unknown> | undefined][] = [];

export const platform = isTauri ? "desktop" : isWeb ? "web" : "dev";

// ---------------------------------------------------------------- person profile

const STATS_KEY = "tspice.analytics.stats.v1";

/** Lifetime counts for this install, sent as person properties. */
interface Stats {
  first_seen: string;
  sessions: number;
  simulations: number;
  simulations_ok: number;
  simulations_failed: number;
  agent_simulations: number;
  files_opened: number;
  files_saved: number;
  documents_created: number;
  examples_opened: number;
  last_simulation_at?: string;
  [key: string]: string | number | undefined;
}

function loadStats(): Stats {
  const fresh: Stats = { first_seen: new Date().toISOString(), sessions: 0, simulations: 0, simulations_ok: 0, simulations_failed: 0, agent_simulations: 0, files_opened: 0, files_saved: 0, documents_created: 0, examples_opened: 0 };
  try {
    const raw = localStorage.getItem(STATS_KEY);
    if (raw) return { ...fresh, ...(JSON.parse(raw) as Partial<Stats>) };
  } catch {
    /* storage unavailable or corrupt */
  }
  return fresh;
}

let stats: Stats | null = null;

function saveStats(): void {
  try {
    localStorage.setItem(STATS_KEY, JSON.stringify(stats));
  } catch {
    /* storage unavailable */
  }
}

/** Count an event into the lifetime stats; returns the stats it changed (none for other events). */
function bump(event: string, props: Record<string, unknown> | undefined): Partial<Stats> | null {
  const s = (stats ??= loadStats());
  const changed: Partial<Stats> = {};
  const inc = (k: keyof Stats) => (changed[k] = s[k] = ((s[k] as number) || 0) + 1);
  switch (event) {
    case "simulation_run":
      inc("simulations");
      inc(props?.ok ? "simulations_ok" : "simulations_failed");
      if (props?.agent) inc("agent_simulations");
      if (typeof props?.analysis === "string") inc(`simulations_${props.analysis}`);
      changed.last_simulation_at = s.last_simulation_at = new Date().toISOString();
      break;
    case "file_opened":
      inc("files_opened");
      break;
    case "file_saved":
      inc("files_saved");
      break;
    case "document_created":
      inc("documents_created");
      break;
    case "example_opened":
      inc("examples_opened");
      break;
    default:
      return null;
  }
  saveStats();
  return changed;
}

/** How this install is set up: preferences only, never paths or file names. */
function setupProps(): Record<string, unknown> {
  const s = settings.get();
  return {
    platform,
    app_version: __APP_VERSION__,
    locale: navigator.language,
    theme: s.theme,
    keymap_profile: s.keymapPreset,
    custom_keys: s.keyOverrides.length,
    ui_mode: s.uiMode,
    symbol_style: s.symbolStyle,
    icon_size: s.iconSize,
    live_diagnostics: s.liveDiagnostics,
    uses_ltspice_library: !!s.ltspiceLib,
    symbol_folders: s.symbolPaths.length,
    library_folders: s.libraryPaths.length,
    recent_files: s.recentFiles.length,
  };
}

let lastSetup = "";

/** Send the setup to the person profile when it changed since last sent. */
function syncProfile(): void {
  if (!client || client.has_opted_out_capturing()) return;
  const props = setupProps();
  const json = JSON.stringify(props);
  if (json === lastSetup) return;
  lastSetup = json;
  client.setPersonProperties(props);
}

/** Start analytics (called once at startup). */
export function initAnalytics(): void {
  if (!AVAILABLE) return;
  analyticsPrefs.subscribe(sync);
  let timer: ReturnType<typeof setTimeout> | undefined;
  settings.subscribe(() => {
    clearTimeout(timer);
    timer = setTimeout(syncProfile, 2000);
  });
  sync();
}

function sync(): void {
  const on = analyticsPrefs.get().enabled;
  if (client) {
    if (on && client.has_opted_out_capturing()) client.opt_in_capturing();
    else if (!on && !client.has_opted_out_capturing()) client.opt_out_capturing();
    return;
  }
  if (on && !loading) {
    loading = true;
    const start = () => void load();
    if ("requestIdleCallback" in window) requestIdleCallback(start, { timeout: 3000 });
    else setTimeout(start, 1000);
  }
}

async function load(): Promise<void> {
  const { default: posthog } = await import("posthog-js/dist/module.full.no-external");
  posthog.init(KEY!, {
    api_host: HOST,
    ui_host: "https://us.posthog.com",
    // No accounts: every install gets a (anonymous) person profile.
    person_profiles: "always",
    capture_pageview: true,
    capture_pageleave: true,
    autocapture: true,
    capture_exceptions: true,
    capture_performance: { web_vitals: true },
    disable_external_dependency_loading: true,
    respect_dnt: true,
    // Autocapture records the clicked element's text (button labels, but also
    // tab and recent-file names). Replay masking is set in session_recording.
    mask_all_text: false,
    session_recording: {
      maskAllInputs: true,
      maskTextSelector: ".cm-content, .ts-status, [data-private]",
      blockSelector: "canvas",
    },
    loaded: (ph) => {
      ph.register({ platform, app_version: __APP_VERSION__ });
      if (!analyticsPrefs.get().enabled) ph.opt_out_capturing();
      client = ph;
      const s = (stats ??= loadStats());
      s.sessions++;
      saveStats();
      ph.setPersonProperties(
        { ...setupProps(), ...s },
        { first_seen: s.first_seen, first_platform: platform, first_app_version: __APP_VERSION__ },
      );
      lastSetup = JSON.stringify(setupProps());
      for (const [event, props] of queue.splice(0)) ph.capture(event, props);
    },
  });
}

/** Record an event. A no-op when analytics is off. */
export function track(event: string, props?: Record<string, unknown>): void {
  if (!AVAILABLE || !analyticsPrefs.get().enabled) return;
  const changed = bump(event, props);
  if (changed) props = { ...props, $set: changed };
  if (client) client.capture(event, props);
  else if (queue.length < 100) queue.push([event, props]);
}

/** A file's extension, lowercased, without the dot ("asc"); "" for none. Never the name. */
export function extOf(path: string | null | undefined): string {
  const m = /\.([a-z0-9]{1,8})$/i.exec(path ?? "");
  return m ? m[1].toLowerCase() : "";
}

let lastCommand = { id: "", at: 0 };

/** Commands run from the ribbon, menus and keys; repeats of one command within 2 s count once. */
export function trackCommand(id: string): void {
  const now = Date.now();
  if (id === lastCommand.id && now - lastCommand.at < 2000) {
    lastCommand.at = now;
    return;
  }
  lastCommand = { id, at: now };
  track("command_executed", { command: id });
}
