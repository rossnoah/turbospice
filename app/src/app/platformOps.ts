/** Small OS integrations: clipboard, reveal in Finder/Explorer, open a web page. */
import { Download, FolderSearch } from "lucide-react";
import { isTauri, isWeb } from "../bridge";
import { downloadPath } from "../bridge/web/bridge";
import { notify } from "../ui/toast";

/**
 * Commands the browser build leaves out: no MCP agent, no second window
 * (each tab has its own copy of the files), no app to quit or update.
 */
export const DESKTOP_ONLY = new Set(["app.connectAi", "window.float", "window.dock", "file.exit", "help.checkUpdates"]);

/** Commands the desktop app leaves out: it is the download. */
export const WEB_ONLY = new Set(["help.downloadApp"]);

export const platformOmits = (command: string): boolean => (isWeb && DESKTOP_ONLY.has(command)) || (isTauri && WEB_ONLY.has(command));

/** "Reveal in folder" in the browser build is a download of the file. */
export const revealLabel = isWeb ? "Download" : "Show in folder";
export const RevealIcon = isWeb ? Download : FolderSearch;

export async function copyText(text: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    notify("Copied to the clipboard", "success", 1400);
  } catch {
    notify("Couldn't use the clipboard", "error");
  }
}

/** Show a file in Finder / Explorer / the file manager (the browser build downloads it). */
export async function revealPath(path: string): Promise<void> {
  if (isTauri) {
    try {
      const { revealItemInDir } = await import("@tauri-apps/plugin-opener");
      await revealItemInDir(path);
      return;
    } catch (e) {
      notify(`Couldn't show ${path}: ${e instanceof Error ? e.message : String(e)}`, "error");
      return;
    }
  }
  if (isWeb) {
    try {
      await downloadPath(path);
    } catch (e) {
      notify(`Couldn't download ${path}: ${e instanceof Error ? e.message : String(e)}`, "error");
    }
    return;
  }
  // Browser dev mode can't reach the file manager; give the path instead.
  await copyText(path);
}

export async function openUrl(url: string): Promise<void> {
  if (isTauri) {
    const { openUrl: open } = await import("@tauri-apps/plugin-opener");
    await open(url);
  } else window.open(url, "_blank", "noopener");
}
