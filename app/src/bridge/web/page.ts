/**
 * Page-level behaviour of the browser build: the browser's own close/reload
 * warning for unsaved work, files dropped onto the page, and a warning when a
 * second tab shares the same in-browser files.
 */
import { lastDir } from "./fileDialog";
import { webBridge } from "./bridge";
import { fromDrop, upload } from "./upload";
import { normalize } from "./vfs";

export interface WebPageHost {
  /** Any document has unsaved changes. */
  dirty(): boolean;
  openPath(path: string): Promise<unknown>;
  notify(message: string, kind: "info" | "warn" | "error", ms?: number): void;
}

function sameBytes(a: Uint8Array, b: Uint8Array): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return false;
  return true;
}

/**
 * Copy a file from the user's computer into `dir`, keeping any different file
 * already there (`name (2).asc`). Returns the path written (or reused).
 */
export async function importFile(file: File, dir: string): Promise<string> {
  const data = new Uint8Array(await file.arrayBuffer());
  const dot = file.name.lastIndexOf(".");
  const stem = dot > 0 ? file.name.slice(0, dot) : file.name;
  const ext = dot > 0 ? file.name.slice(dot) : "";
  for (let n = 1; ; n++) {
    const path = normalize(`${dir}/${n === 1 ? file.name : `${stem} (${n})${ext}`}`);
    if (!(await webBridge.fileExists(path))) {
      await webBridge.writeFile(path, data);
      return path;
    }
    if (sameBytes(await webBridge.readFile(path), data)) return path;
  }
}

const OPENABLE = /\.(asc|asy|cir|net|sp|spi|spice|txt|raw|plt|sub|lib|mod)$/i;

let claimed = false;

/** Hold a lock for this tab's lifetime; warn when another tab already has it. */
function claimTab(host: WebPageHost): void {
  if (claimed || !navigator.locks) return;
  claimed = true;
  void navigator.locks.request("turbospice-files", { ifAvailable: true }, (lock) => {
    if (!lock) {
      host.notify("TurboSpice is open in another tab. Files saved in one tab can overwrite the other's; use one tab at a time.", "warn", 15000);
      return;
    }
    return new Promise<void>(() => undefined);
  });
}

export function installWebPage(host: WebPageHost): () => void {
  const beforeUnload = (e: BeforeUnloadEvent) => {
    if (!host.dirty()) return;
    e.preventDefault();
    e.returnValue = "";
  };
  // Without these the browser opens a dropped file in place of the app.
  const dragOver = (e: DragEvent) => {
    if (!e.dataTransfer?.types.includes("Files")) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = "copy";
  };
  const drop = (e: DragEvent) => {
    // Already taken (the Open/Save dialog's own drop target).
    if (!e.dataTransfer?.files.length || e.defaultPrevented) return;
    e.preventDefault();
    const dropped = fromDrop(e.dataTransfer);
    void (async () => {
      const dir = lastDir();
      const items = await dropped;
      // Dropped folders are copied as they are; dropped files open.
      const inFolders = items.filter((i) => i.rel.includes("/"));
      if (inFolders.length) {
        const tops = [...new Set(inFolders.map((i) => i.rel.split("/")[0]))];
        try {
          await upload(dir, inFolders);
          host.notify(`Copied ${tops.join(", ")} to ${dir}`, "info", 6000);
        } catch (err) {
          host.notify(`Couldn't copy ${tops.join(", ")}: ${err instanceof Error ? err.message : String(err)}`, "error");
        }
      }
      for (const { file } of items.filter((i) => !i.rel.includes("/"))) {
        try {
          const path = await importFile(file, dir);
          if (OPENABLE.test(path)) await host.openPath(path);
          else host.notify(`Copied ${file.name} to ${dir}`, "info");
        } catch (err) {
          host.notify(`Couldn't add ${file.name}: ${err instanceof Error ? err.message : String(err)}`, "error");
        }
      }
    })();
  };
  window.addEventListener("beforeunload", beforeUnload);
  window.addEventListener("dragover", dragOver);
  window.addEventListener("drop", drop);

  // Each tab holds its own copy of the files; two tabs would overwrite each other.
  claimTab(host);

  return () => {
    window.removeEventListener("beforeunload", beforeUnload);
    window.removeEventListener("dragover", dragOver);
    window.removeEventListener("drop", drop);
  };
}
