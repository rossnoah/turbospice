/**
 * Desktop auto-update (tauri-plugin-updater). Releases are published by
 * `pnpm release` (scripts/release.mjs): the app reads `latest.json` from the
 * download site, and installs a newer build after checking its signature
 * against the public key in tauri.conf.json (`plugins.updater.pubkey`).
 *
 * A launch checks once, quietly, unless Settings › About turns that off. Help ›
 * Check for Updates… (the TurboSpice menu on macOS) checks and says what it found.
 */
import { isTauri } from "../bridge";
import { defineSettings } from "../settings/settings";
import { dismissToast, notify } from "../ui/toast";
import { Store } from "../util/store";
import { closeAll } from "./documents";

export const updatePrefs = defineSettings("updates", { autoCheck: true });

/** The desktop app in a release build: the only place updates apply. */
export const updatesAvailable = isTauri && import.meta.env.PROD;

export type UpdateState =
  | { kind: "idle" }
  | { kind: "checking" }
  | { kind: "current" }
  | { kind: "available"; version: string; notes: string }
  | { kind: "installing"; percent: number | null }
  | { kind: "error"; message: string };

export const updateState = new Store<UpdateState>({ kind: "idle" });

type Update = NonNullable<Awaited<ReturnType<typeof import("@tauri-apps/plugin-updater").check>>>;
let pending: Update | null = null;

const message = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** Look for a newer release. `quiet` (the launch check) shows nothing unless there is one. */
export async function checkForUpdates({ quiet = false } = {}): Promise<void> {
  if (!updatesAvailable) {
    if (!quiet) notify("Updates come with the desktop app's release builds", "info");
    return;
  }
  const busy = updateState.get().kind;
  if (busy === "checking" || busy === "installing") return;
  updateState.set({ kind: "checking" });
  try {
    const { check } = await import("@tauri-apps/plugin-updater");
    pending = await check();
  } catch (e) {
    updateState.set({ kind: "error", message: message(e) });
    if (!quiet) notify(`Couldn't check for updates: ${message(e)}`, "error");
    return;
  }
  if (!pending) {
    updateState.set({ kind: "current" });
    if (!quiet) notify(`TurboSpice ${__APP_VERSION__} is the latest version`, "success");
    return;
  }
  const { version, body } = pending;
  updateState.set({ kind: "available", version, notes: body ?? "" });
  notify(`TurboSpice ${version} is available`, "info", 30_000, [{ label: "Install and Restart", run: () => void installUpdate() }]);
}

/**
 * Download and install the update found by `checkForUpdates`, then restart.
 * Documents are closed first (asking to save unsaved changes), since Windows'
 * installer quits the app as soon as it starts.
 */
export async function installUpdate(): Promise<void> {
  const update = pending;
  if (!update || updateState.get().kind === "installing") return;
  if (!(await closeAll())) return;
  updateState.set({ kind: "installing", percent: null });
  const toast = notify(`Downloading TurboSpice ${update.version}…`, "info", 600_000);
  try {
    let total = 0;
    let got = 0;
    await update.downloadAndInstall((ev) => {
      if (ev.event === "Started") total = ev.data.contentLength ?? 0;
      else if (ev.event === "Progress") {
        got += ev.data.chunkLength;
        updateState.set({ kind: "installing", percent: total ? Math.min(100, Math.round((100 * got) / total)) : null });
      }
    });
    const { relaunch } = await import("@tauri-apps/plugin-process");
    await relaunch();
  } catch (e) {
    dismissToast(toast);
    updateState.set({ kind: "error", message: message(e) });
    notify(`Couldn't install the update: ${message(e)}`, "error");
  }
}

/** The launch check, a few seconds in so it doesn't compete with opening files. */
export function installUpdateCheck(): () => void {
  if (!updatesAvailable) return () => undefined;
  const t = setTimeout(() => {
    if (updatePrefs.get().autoCheck) void checkForUpdates({ quiet: true });
  }, 5000);
  return () => clearTimeout(t);
}
