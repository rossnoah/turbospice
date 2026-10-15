/**
 * Open/Save dialogs for the browser build: they browse the in-browser file
 * system (`/home/user`), and move files in (Upload, drag and drop) and out
 * (Download, "Also download" on Save).
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { ArrowUp, Download, FileText, Folder, FolderPlus, FolderUp, Trash2, Upload } from "lucide-react";
import { confirmDialog, Dialog, openModal, promptDialog } from "../../ui/modal";
import type { FileFilter, OpenDialogOptions, SaveDialogOptions } from "../types";
import * as api from "./bridge";
import { fromDrop, fromInput, upload as uploadInto, type Incoming } from "./upload";
import { HOME, normalize, type DirEntry } from "./vfs";
import "./fileDialog.css";
import { defineSettings } from "../../settings/settings";

type Mode = "open" | "save";

/**
 * What the browser build's file dialogs remember: their last folder, and
 * "Also download" (exports keep their own choice, which starts ticked).
 * Older builds stored "1"/"0".
 */
const webFiles = defineSettings<{ lastDir?: string; alsoDownload?: unknown; alsoDownloadExports?: unknown }>("webFiles", {});
const ticked = (v: unknown, dflt: boolean) => (v === undefined ? dflt : v === true || v === 1 || v === "1");

/** The folder the Open/Save dialogs were last in. */
export function lastDir(): string {
  return webFiles.get().lastDir ?? HOME;
}

/** Paths whose next write should also be downloaded (Save with "Also download"). */
const downloadRequests = new Set<string>();

export function takeDownloadRequest(path: string): boolean {
  return downloadRequests.delete(normalize(path));
}

function dirOf(p: string): string {
  const n = normalize(p);
  return n.slice(0, n.lastIndexOf("/")) || "/";
}

function baseOf(p: string): string {
  return p.slice(p.replace(/\\/g, "/").lastIndexOf("/") + 1);
}

function matches(name: string, f: FileFilter | undefined): boolean {
  if (!f || f.extensions.includes("*")) return true;
  const lower = name.toLowerCase();
  return f.extensions.some((e) => lower.endsWith(`.${e.toLowerCase()}`));
}

function size(n: number): string {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${(n / 1024 / 1024).toFixed(1)} MB`;
}

export function fileDialog(mode: Mode, opts: OpenDialogOptions & SaveDialogOptions): Promise<string[] | null> {
  // A request whose save never happened (it failed) mustn't fire later.
  downloadRequests.clear();
  return openModal<string[] | null>((close) => <FileDialogBody mode={mode} opts={opts} close={close} />);
}

function FileDialogBody({ mode, opts, close }: { mode: Mode; opts: OpenDialogOptions & SaveDialogOptions; close: (v: string[] | null) => void }) {
  const def = opts.defaultPath?.trim() ?? "";
  const defIsAbs = def.startsWith("/");
  const [cwd, setCwd] = useState(() => (defIsAbs ? (mode === "save" || !opts.directory ? dirOf(def) : normalize(def)) : lastDir()));
  const [entries, setEntries] = useState<DirEntry[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [selected, setSelected] = useState<string[]>([]);
  const [name, setName] = useState(mode === "save" ? baseOf(def) : "");
  const [filter, setFilter] = useState(0);
  const downloadKey = opts.export ? "alsoDownloadExports" : "alsoDownload";
  const [alsoDownload, setAlsoDownload] = useState(() => ticked(webFiles.get()[downloadKey], !!opts.export));
  const [dragging, setDragging] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const upload = useRef<HTMLInputElement>(null);
  const uploadDir = useRef<HTMLInputElement>(null);
  const filters = opts.filters ?? [];
  const f = filters[filter];

  const bridge = useCallback(async () => api, []);

  const refresh = useCallback(
    async (dir = cwd) => {
      const b = await bridge();
      try {
        setEntries(await b.listDir(dir));
        setError(null);
      } catch {
        // A remembered folder that's gone: back to the home folder.
        if (dir !== HOME) setCwd(HOME);
        else setError(`Can't read ${dir}`);
      }
    },
    [bridge, cwd],
  );

  useEffect(() => {
    void refresh(cwd);
    setSelected([]);
  }, [cwd, refresh]);

  const go = (dir: string) => setCwd(normalize(dir));
  const join = (n: string) => (cwd === "/" ? `/${n}` : `${cwd}/${n}`);

  const finish = async (paths: string[] | null) => {
    if (paths) webFiles.set({ lastDir: mode === "open" && opts.directory ? paths[0] : dirOf(paths[0]) });
    close(paths);
  };

  const submit = async (picked?: string) => {
    if (mode === "save") {
      let n = (picked ?? name).trim();
      if (!n) return;
      if (f && !f.extensions.includes("*") && !/\.[^./]+$/.test(n)) n += `.${f.extensions[0]}`;
      const path = n.startsWith("/") ? normalize(n) : normalize(join(n));
      const b = await bridge();
      const target = entries.find((e) => e.name === baseOf(path) && dirOf(path) === cwd);
      if (target?.dir) return go(path);
      if ((target || (dirOf(path) !== cwd && (await b.webBridge.fileExists(path)))) && (await confirmDialog("Replace file?", `${baseOf(path)} already exists. Replace it?`, [{ key: "yes", label: "Replace", primary: true, danger: true }, { key: "no", label: "Cancel" }], "no")) !== "yes")
        return;
      webFiles.set({ [downloadKey]: alsoDownload });
      if (alsoDownload) downloadRequests.add(path);
      return finish([path]);
    }
    if (opts.directory) return finish([selected.length === 1 && entries.find((e) => e.name === baseOf(selected[0]))?.dir ? selected[0] : cwd]);
    const files = selected.filter((p) => !entries.find((e) => e.dir && join(e.name) === p));
    if (files.length) return finish(opts.multiple ? files : files.slice(0, 1));
    if (selected.length === 1) go(selected[0]);
  };

  const importFiles = async (items: Incoming[]) => {
    if (!items.length) return;
    let written: string[];
    try {
      setBusy(`Copying ${items.length} file${items.length === 1 ? "" : "s"}…`);
      written = await uploadInto(cwd, items, (done, total) => total > 20 && setBusy(`Copying ${done} of ${total} files…`));
    } catch (e) {
      setError(`Couldn't copy the files: ${e instanceof Error ? e.message : String(e)}`);
      return;
    } finally {
      setBusy(null);
    }
    // Select what was added here: files, or the top folder of an uploaded folder.
    const added = [...new Set(written.map((p) => join(p.slice(cwd.length + (cwd === "/" ? 0 : 1)).split("/")[0])))];
    await refresh();
    setSelected(opts.multiple ? added : added.slice(-1));
    if (mode === "save" && added.length) setName(baseOf(added[added.length - 1]));
  };

  const newFolder = async () => {
    const n = (await promptDialog("New folder", "Name", "New folder"))?.trim();
    if (!n) return;
    await (await bridge()).webBridge.makeDir(join(n));
    await refresh();
  };

  const remove = async (e: DirEntry) => {
    if ((await confirmDialog("Delete file?", `Delete ${e.name} from this browser's storage?`, [{ key: "yes", label: "Delete", danger: true, primary: true }, { key: "no", label: "Cancel" }], "no")) !== "yes") return;
    await (await bridge()).removePath(join(e.name));
    await refresh();
  };

  const shown = entries
    .filter((e) => e.dir || (!opts.directory && matches(e.name, f)))
    .sort((a, b) => (a.dir !== b.dir ? (a.dir ? -1 : 1) : a.name.localeCompare(b.name, undefined, { numeric: true })));
  const primary = mode === "save" ? "Save" : opts.directory ? "Select folder" : "Open";

  return (
    <Dialog
      title={opts.title ?? (mode === "save" ? "Save" : "Open")}
      width={640}
      className="ts-webfile"
      onClose={() => close(null)}
      onSubmit={() => void submit()}
      footer={
        <>
          {mode === "save" && (
            <label className="ts-check ts-webfile-dl">
              <input type="checkbox" checked={alsoDownload} onChange={(e) => setAlsoDownload(e.target.checked)} />
              Also download to this computer
            </label>
          )}
          <button className="ts-btn" onClick={() => close(null)}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={() => void submit()} disabled={mode === "save" ? !name.trim() : false} autoFocus={mode === "open"}>
            {primary}
          </button>
        </>
      }
    >
      <div className="ts-row">
        <button className="ts-icon-btn" title="Up one folder" aria-label="Up one folder" disabled={cwd === "/"} onClick={() => go(dirOf(cwd))}>
          <ArrowUp size={16} />
        </button>
        <input
          className="ts-input mono"
          aria-label="Folder"
          key={cwd}
          defaultValue={cwd}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              e.stopPropagation();
              go((e.target as HTMLInputElement).value || HOME);
            }
          }}
        />
        <button className="ts-icon-btn" title="New folder" aria-label="New folder" onClick={() => void newFolder()}>
          <FolderPlus size={16} />
        </button>
        <button className="ts-btn" title="Copy files from this computer into this folder" disabled={!!busy} onClick={() => upload.current?.click()}>
          <Upload size={14} /> Upload files…
        </button>
        <button className="ts-btn" title="Copy a folder from this computer into this folder" disabled={!!busy} onClick={() => uploadDir.current?.click()}>
          <FolderUp size={14} /> Upload folder…
        </button>
        <input
          ref={upload}
          type="file"
          multiple
          hidden
          accept={f && !f.extensions.includes("*") ? f.extensions.map((x) => `.${x}`).join(",") : undefined}
          onChange={(e) => {
            if (e.target.files?.length) void importFiles(fromInput(e.target.files));
            e.target.value = "";
          }}
        />
        <input
          ref={(el) => {
            uploadDir.current = el;
            // Not in React's typings: lets the picker choose a folder.
            el?.setAttribute("webkitdirectory", "");
          }}
          type="file"
          hidden
          onChange={(e) => {
            if (e.target.files?.length) void importFiles(fromInput(e.target.files));
            e.target.value = "";
          }}
        />
      </div>
      <div
        className={`ts-webfile-list${dragging ? " dragging" : ""}`}
        role="listbox"
        aria-multiselectable={opts.multiple}
        onDragOver={(e) => {
          if (e.dataTransfer.types.includes("Files")) {
            e.preventDefault();
            setDragging(true);
          }
        }}
        onDragLeave={() => setDragging(false)}
        onDrop={(e) => {
          e.preventDefault();
          setDragging(false);
          if (e.dataTransfer.files.length) void fromDrop(e.dataTransfer).then(importFiles);
        }}
      >
        {error && <div className="ts-webfile-empty">{error}</div>}
        {!error && !shown.length && <div className="ts-webfile-empty">This folder is empty. Upload files or folders, or drop them here.</div>}
        {shown.map((e) => {
          const p = join(e.name);
          const sel = selected.includes(p);
          return (
            <div
              key={e.name}
              role="option"
              aria-selected={sel}
              className={`ts-webfile-row${sel ? " selected" : ""}`}
              onClick={(ev) => {
                if (opts.multiple && (ev.metaKey || ev.ctrlKey)) setSelected((s) => (sel ? s.filter((x) => x !== p) : [...s, p]));
                else setSelected([p]);
                if (mode === "save" && !e.dir) setName(e.name);
              }}
              onDoubleClick={() => {
                if (e.dir) go(p);
                else if (mode === "save") {
                  setName(e.name);
                  void submit(e.name);
                } else if (!opts.directory) void finish([p]);
              }}
            >
              {e.dir ? <Folder size={15} className="ts-webfile-icon dir" /> : <FileText size={15} className="ts-webfile-icon" />}
              <span className="ts-webfile-name">{e.name}</span>
              {!e.dir && <span className="ts-webfile-size">{size(e.size)}</span>}
              {!e.dir && (
                <span className="ts-webfile-actions">
                  <button
                    className="ts-icon-btn"
                    title="Download"
                    aria-label={`Download ${e.name}`}
                    onClick={(ev) => {
                      ev.stopPropagation();
                      void bridge().then((b) => b.downloadPath(p));
                    }}
                  >
                    <Download size={14} />
                  </button>
                  <button
                    className="ts-icon-btn"
                    title="Delete"
                    aria-label={`Delete ${e.name}`}
                    onClick={(ev) => {
                      ev.stopPropagation();
                      void remove(e);
                    }}
                  >
                    <Trash2 size={14} />
                  </button>
                </span>
              )}
            </div>
          );
        })}
      </div>
      <div className="ts-row">
        {mode === "save" && <input className="ts-input" aria-label="File name" value={name} onChange={(e) => setName(e.target.value)} autoFocus />}
        {filters.length > 0 && !opts.directory && (
          <select className="ts-select" aria-label="File type" value={filter} onChange={(e) => setFilter(Number(e.target.value))}>
            {filters.map((x, i) => (
              <option key={i} value={i}>
                {x.name} ({x.extensions.map((e) => (e === "*" ? "*" : `*.${e}`)).join(", ")})
              </option>
            ))}
          </select>
        )}
      </div>
      <p className="ts-webfile-note">{busy ?? "Files are kept in this browser's storage. Download anything you want to keep elsewhere."}</p>
    </Dialog>
  );
}
