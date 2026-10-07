/**
 * Floating document windows (LTspice's "Float Window"), for a second monitor.
 *
 * `window.float` saves the active document if needed, closes its tab and
 * opens it in a new window (a Tauri WebviewWindow labelled `float-N`, or a
 * browser popup in dev mode) at `?float=<path>`. Both windows talk to the
 * same engine session. "Dock Back" (`window.dock`) hands the path back to the
 * main window, which reopens it as a tab, and closes the floating window.
 */
import { ArrowDownToLine } from "lucide-react";
import { useEffect, useState, type JSX, type ReactNode } from "react";
import { basename, isTauri } from "../bridge";
import { Store } from "../util/store";
import type { DocController } from "./types";
import { workspace } from "./workspace";

const CHANNEL = "tspice-float";
const DOCK_EVENT = "tspice:dock";

/** The path this window floats, if it is a floating window. */
export function floatParam(search: string = typeof location !== "undefined" ? location.search : ""): string | null {
  return new URLSearchParams(search).get("float");
}

export const isFloatWindow = floatParam() !== null;

/** Floating windows opened from this (main) window, by path. */
export const floatingDocs = new Store<string[]>([]);

let seq = 0;

/** URL of a floating window for `path`, relative to the app. */
export function floatUrl(path: string): string {
  return `index.html?float=${encodeURIComponent(path)}`;
}

/**
 * Float a saved document: `save` is called first when it has unsaved changes
 * or no file yet (it returns false if the user cancelled).
 */
export async function floatDoc(doc: DocController, save: (d: DocController) => Promise<boolean>): Promise<boolean> {
  if ((!doc.path || doc.isDirty()) && !(await save(doc))) return false;
  const path = doc.path;
  if (!path) return false;
  workspace.close(doc.id);
  const title = `${basename(path)} - TurboSpice`;
  if (isTauri) {
    const { WebviewWindow } = await import("@tauri-apps/api/webviewWindow");
    const w = new WebviewWindow(`float-${Date.now()}-${++seq}`, { url: floatUrl(path), title, width: 1100, height: 760 });
    w.once("tauri://error", (e) => console.error("floating window failed", e));
  } else {
    window.open(`/${floatUrl(path)}`, `float-${++seq}`, "popup,width=1100,height=760");
  }
  floatingDocs.set((l) => [...l.filter((p) => p !== path), path]);
  return true;
}

/** Main window: reopen documents that floating windows dock back. Returns an unsubscribe. */
export function listenForDock(openPath: (path: string) => unknown): () => void {
  const onDock = (path: string) => {
    floatingDocs.set((l) => l.filter((p) => p !== path));
    void openPath(path);
  };
  const offs: (() => void)[] = [];
  if (typeof BroadcastChannel !== "undefined") {
    const ch = new BroadcastChannel(CHANNEL);
    ch.onmessage = (e: MessageEvent<{ dock?: string }>) => e.data?.dock && onDock(e.data.dock);
    offs.push(() => ch.close());
  }
  if (isTauri) {
    let un: (() => void) | null = null;
    let dead = false;
    void import("@tauri-apps/api/event").then(({ listen }) =>
      listen<string>(DOCK_EVENT, (e) => onDock(e.payload)).then((u) => {
        if (dead) u();
        else un = u;
      }),
    );
    offs.push(() => {
      dead = true;
      un?.();
    });
  }
  return () => offs.forEach((o) => o());
}

/** Floating window: give the document back to the main window and close. */
export async function dockBack(path: string): Promise<void> {
  if (isTauri) {
    const { emitTo } = await import("@tauri-apps/api/event");
    await emitTo("main", DOCK_EVENT, path);
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow().close();
  } else {
    const ch = new BroadcastChannel(CHANNEL);
    ch.postMessage({ dock: path });
    ch.close();
    window.close();
  }
}

/**
 * The floating window's shell: a slim bar (title, Dock Back) above the
 * document's editor. `open` loads the document; `view` renders it.
 */
export function FloatShell({
  path,
  open,
  view,
  beforeDock,
  hosts,
}: {
  path: string;
  open: (path: string) => Promise<DocController | null>;
  view: (doc: DocController) => ReactNode;
  beforeDock: (doc: DocController) => Promise<boolean>;
  hosts?: ReactNode;
}): JSX.Element {
  const [doc, setDoc] = useState<DocController | null>(null);
  const [err, setErr] = useState<string | null>(null);
  useEffect(() => {
    void open(path).then((d) => (d ? setDoc(d) : setErr(`Couldn't open ${path}`)));
  }, [path, open]);
  useEffect(() => {
    document.title = `${basename(path)} - TurboSpice`;
  }, [path]);
  return (
    <div className="ts-app ts-float-root">
      <div className="ts-float-bar">
        <span className="grow">{doc?.title() ?? basename(path)}</span>
        <button
          className="ts-btn"
          data-command="window.dock"
          onClick={async () => {
            if (doc && !(await beforeDock(doc))) return;
            await dockBack(path);
          }}
        >
          <ArrowDownToLine size={14} /> Dock Back
        </button>
      </div>
      <div className="ts-float-body ts-group-body">{doc ? view(doc) : <div className="ts-empty">{err ?? "Opening…"}</div>}</div>
      {hosts}
    </div>
  );
}
