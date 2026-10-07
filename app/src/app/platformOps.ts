/** Small OS integrations: clipboard, reveal in Finder/Explorer, open a web page. */
import { isTauri } from "../bridge";
import { notify } from "../ui/toast";

export async function copyText(text: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    notify("Copied to the clipboard", "success", 1400);
  } catch {
    notify("Couldn't use the clipboard", "error");
  }
}

/** Show a file in Finder / Explorer / the file manager. */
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
  // Browser dev mode can't reach the file manager; give the path instead.
  await copyText(path);
}

export async function openUrl(url: string): Promise<void> {
  if (isTauri) {
    const { openUrl: open } = await import("@tauri-apps/plugin-opener");
    await open(url);
  } else window.open(url, "_blank", "noopener");
}
