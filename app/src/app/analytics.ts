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
 * Events are queued until it loads. Circuit contents and file names are never
 * sent: events carry kinds, extensions and counts only.
 */
import type { PostHogInterface as PostHog } from "posthog-js/dist/module.full.no-external";
import { isTauri, isWeb } from "../bridge";
import { defineSettings } from "../settings/settings";

export const analyticsPrefs = defineSettings("analytics", { enabled: true });

const KEY = import.meta.env.VITE_POSTHOG_KEY as string | undefined;
const HOST = (import.meta.env.VITE_POSTHOG_HOST as string | undefined) || "https://us.i.posthog.com";
/** Allowed in `vite dev` with `VITE_POSTHOG_DEV=1` (for checking events). */
const AVAILABLE = !!KEY && (!import.meta.env.DEV || import.meta.env.VITE_POSTHOG_DEV === "1") && typeof navigator !== "undefined" && !navigator.webdriver;

let client: PostHog | null = null;
let loading = false;
const queue: [string, Record<string, unknown> | undefined][] = [];

export const platform = isTauri ? "desktop" : isWeb ? "web" : "dev";

/** Start analytics (called once at startup). */
export function initAnalytics(): void {
  if (!AVAILABLE) return;
  analyticsPrefs.subscribe(sync);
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
    person_profiles: "identified_only",
    capture_pageview: true,
    capture_pageleave: true,
    autocapture: true,
    capture_exceptions: true,
    capture_performance: { web_vitals: true },
    disable_external_dependency_loading: true,
    respect_dnt: true,
    // Schematic text, netlists and file names are the user's work: mask them in replays.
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
      for (const [event, props] of queue.splice(0)) ph.capture(event, props);
    },
  });
}

/** Record an event. A no-op when analytics is off. */
export function track(event: string, props?: Record<string, unknown>): void {
  if (!AVAILABLE || !analyticsPrefs.get().enabled) return;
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
