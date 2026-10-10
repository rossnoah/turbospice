/**
 * Copying files and folders from the user's computer into the in-browser file
 * system (Upload… / Upload folder… and drag and drop).
 */
import { writeFiles } from "./bridge";
import { normalize } from "./vfs";

/** A file to copy, with its path relative to the folder it goes into. */
export interface Incoming {
  rel: string;
  file: File;
}

/** Files from an `<input type=file>`, keeping a picked folder's structure. */
export function fromInput(list: FileList): Incoming[] {
  return Array.from(list).map((file) => ({ rel: file.webkitRelativePath || file.name, file }));
}

function readEntries(r: FileSystemDirectoryReader): Promise<FileSystemEntry[]> {
  return new Promise((resolve, reject) => r.readEntries(resolve, reject));
}

async function walkEntry(e: FileSystemEntry, prefix: string, out: Incoming[]): Promise<void> {
  if (e.isFile) {
    const file = await new Promise<File>((resolve, reject) => (e as FileSystemFileEntry).file(resolve, reject));
    out.push({ rel: prefix + e.name, file });
  } else if (e.isDirectory) {
    const reader = (e as FileSystemDirectoryEntry).createReader();
    // readEntries returns at most ~100 entries per call.
    for (let batch = await readEntries(reader); batch.length; batch = await readEntries(reader)) {
      for (const c of batch) await walkEntry(c, `${prefix}${e.name}/`, out);
    }
  }
}

/** Files and folders dropped onto the page (folders are walked). */
export async function fromDrop(dt: DataTransfer): Promise<Incoming[]> {
  const entries = Array.from(dt.items)
    .filter((i) => i.kind === "file")
    .map((i) => i.webkitGetAsEntry?.() ?? null);
  // Without the entries API, take the files as they are (no folders).
  if (!entries.length || entries.some((e) => !e)) return Array.from(dt.files).map((file) => ({ rel: file.name, file }));
  const out: Incoming[] = [];
  for (const e of entries) await walkEntry(e!, "", out);
  return out;
}

/** Copy `items` into `dir`. Returns the paths written. */
export async function upload(dir: string, items: Incoming[], progress?: (done: number, total: number) => void): Promise<string[]> {
  const paths: string[] = [];
  const BATCH = 8 << 20;
  let batch: [string, Uint8Array<ArrayBuffer>][] = [];
  let bytes = 0;
  const send = async () => {
    if (!batch.length) return;
    await writeFiles(batch);
    batch = [];
    bytes = 0;
    progress?.(paths.length, items.length);
  };
  for (const { rel, file } of items) {
    const path = normalize(`${dir}/${rel}`);
    batch.push([path, new Uint8Array(await file.arrayBuffer())]);
    paths.push(path);
    bytes += file.size;
    if (bytes >= BATCH || batch.length >= 500) await send();
  }
  await send();
  return paths;
}
