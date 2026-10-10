/**
 * The browser build's file system: an in-memory tree (`@bjorn3/browser_wasi_shim`)
 * that the wasm engine reaches through WASI and the bridge through these
 * helpers. Paths are absolute POSIX paths (`/home/user/amp.asc`).
 *
 * Layout:
 * - `/home/user`: the user's files (persisted in IndexedDB, see `persist.ts`);
 * - `/tmp`: scratch space for untitled documents (not persisted);
 * - `/opt/turbospice/library`: the bundled symbol library (read-only, loaded
 *   from `library.pack`).
 */
import { Directory, File, OpenDirectory, OpenFile, type Inode } from "@bjorn3/browser_wasi_shim";

export const HOME = "/home/user";
export const LIBRARY_DIR = "/opt/turbospice/library";

/** Where results go: excluded from simulation snapshots (they can be big). */
export const RESULT_EXT = /\.(raw|tsw|db)$/i;

// ---------------------------------------------------------------- write tracking

/** Files written since the last [`takeDirty`]. */
let dirty = new Set<File>();
/** Paths unlinked since the last [`takeUnlinked`] (by the engine or the bridge). */
let unlinked: string[] = [];

export function takeDirty(): Set<File> {
  const d = dirty;
  dirty = new Set();
  return d;
}

export function takeUnlinked(): string[] {
  const u = unlinked;
  unlinked = [];
  return u;
}

export function noteUnlinked(path: string): void {
  unlinked.push(path);
}

/** Grow `f` to at least `end` bytes, amortized (the shim reallocates on every append). */
function ensureSize(f: File, end: number): void {
  const d = f.data;
  if (end <= d.byteLength) return;
  if (d.byteOffset === 0 && end <= d.buffer.byteLength && d.buffer instanceof ArrayBuffer) {
    f.data = new Uint8Array(d.buffer, 0, end);
    return;
  }
  const cap = Math.max(end, Math.ceil(d.byteLength * 1.5), 4096);
  const nb = new Uint8Array(cap);
  nb.set(d);
  f.data = nb.subarray(0, end);
}

let patched = false;

/** Make shim file writes amortized and tracked. Idempotent. */
export function patchShim(): void {
  if (patched) return;
  patched = true;
  const P = OpenFile.prototype as unknown as {
    fd_write(data: Uint8Array): { ret: number; nwritten: number };
    fd_pwrite(data: Uint8Array, offset: bigint): { ret: number; nwritten: number };
    fd_filestat_set_size(size: bigint): number;
  };
  P.fd_write = function (this: OpenFile, data: Uint8Array) {
    if (this.file.readonly) return { ret: 8 /* ERRNO_BADF */, nwritten: 0 };
    const pos = Number(this.file_pos);
    ensureSize(this.file, pos + data.byteLength);
    this.file.data.set(data, pos);
    this.file_pos += BigInt(data.byteLength);
    dirty.add(this.file);
    return { ret: 0, nwritten: data.byteLength };
  };
  P.fd_pwrite = function (this: OpenFile, data: Uint8Array, offset: bigint) {
    if (this.file.readonly) return { ret: 8, nwritten: 0 };
    const pos = Number(offset);
    ensureSize(this.file, pos + data.byteLength);
    this.file.data.set(data, pos);
    dirty.add(this.file);
    return { ret: 0, nwritten: data.byteLength };
  };
  P.fd_filestat_set_size = function (this: OpenFile, size: bigint) {
    const n = Number(size);
    if (n <= this.file.data.byteLength) this.file.data = this.file.data.slice(0, n);
    else ensureSize(this.file, n);
    dirty.add(this.file);
    return 0;
  };
  // The engine's deletes (relative to the `/` preopen, the only directory it opens).
  const DP = OpenDirectory.prototype as unknown as { path_unlink_file(path: string): number };
  const unlink = DP.path_unlink_file;
  DP.path_unlink_file = function (this: OpenDirectory, path: string) {
    noteUnlinked(normalize(path));
    return unlink.call(this, path);
  };
  // Opening with O_TRUNC empties the file: that's a change too.
  const FP = File.prototype as unknown as { path_open(o: number, r: bigint, f: number): unknown };
  const open = FP.path_open;
  FP.path_open = function (this: File, oflags: number, rights: bigint, fdflags: number) {
    const r = open.call(this, oflags, rights, fdflags);
    if (oflags & 8 /* OFLAGS_TRUNC */) dirty.add(this);
    return r;
  };
}

/** The bytes of a file, compact (a view of a bigger buffer would clone all of it). */
export function bytesOf(f: File): Uint8Array<ArrayBuffer> {
  const d = f.data;
  return (d.byteOffset === 0 && d.byteLength === d.buffer.byteLength && d.buffer instanceof ArrayBuffer ? d : d.slice()) as Uint8Array<ArrayBuffer>;
}

// ---------------------------------------------------------------- tree helpers

export function newRoot(): Directory {
  const root = new Directory(new Map());
  mkdirp(root, HOME);
  mkdirp(root, "/tmp");
  mkdirp(root, LIBRARY_DIR);
  return root;
}

/** Path components of an absolute path, with `.`/`..` resolved. Backslashes count as separators. */
export function parts(path: string): string[] {
  const out: string[] = [];
  for (const c of path.replace(/\\/g, "/").split("/")) {
    if (c === "" || c === ".") continue;
    if (c === "..") out.pop();
    else out.push(c);
  }
  return out;
}

export function normalize(path: string): string {
  return "/" + parts(path).join("/");
}

export function lookup(root: Directory, path: string): Inode | null {
  let cur: Inode = root;
  for (const c of parts(path)) {
    if (!(cur instanceof Directory)) return null;
    const next = cur.contents.get(c);
    if (!next) return null;
    cur = next;
  }
  return cur;
}

/** Create a folder and its missing parents; throws if a file is in the way. */
export function mkdirp(root: Directory, path: string): Directory {
  let cur = root;
  for (const c of parts(path)) {
    let next = cur.contents.get(c);
    if (!next) {
      next = new Directory(new Map());
      cur.contents.set(c, next);
    }
    if (!(next instanceof Directory)) throw new Error(`${path}: Not a directory (os error 20)`);
    cur = next;
  }
  return cur;
}

export function readFile(root: Directory, path: string): Uint8Array<ArrayBuffer> {
  const n = lookup(root, path);
  if (n instanceof File) return bytesOf(n);
  if (n instanceof Directory) throw new Error(`${path}: Is a directory (os error 21)`);
  throw new Error(`${path}: No such file or directory (os error 2)`);
}

/** Write a file (its folder must exist, as with `std::fs::write`). */
export function writeFile(root: Directory, path: string, data: Uint8Array): File {
  const p = parts(path);
  const name = p.pop();
  const dir = lookup(root, "/" + p.join("/"));
  if (!name || !(dir instanceof Directory)) throw new Error(`${path}: No such file or directory (os error 2)`);
  const existing = dir.contents.get(name);
  if (existing instanceof Directory) throw new Error(`${path}: Is a directory (os error 21)`);
  if (existing instanceof File) {
    if (existing.readonly) throw new Error(`${path}: Read-only file (os error 30)`);
    existing.data = data.slice();
    dirty.add(existing);
    return existing;
  }
  const f = new File(data.slice());
  dir.contents.set(name, f);
  dirty.add(f);
  return f;
}

/** Remove a file; true if there was one. */
export function removeFile(root: Directory, path: string): boolean {
  const p = parts(path);
  const name = p.pop();
  const dir = lookup(root, "/" + p.join("/"));
  if (!name || !(dir instanceof Directory) || !(dir.contents.get(name) instanceof File)) return false;
  dir.contents.delete(name);
  noteUnlinked(normalize(path));
  return true;
}

export interface DirEntry {
  name: string;
  dir: boolean;
  size: number;
}

export function list(root: Directory, path: string): DirEntry[] {
  const n = lookup(root, path);
  if (!(n instanceof Directory)) throw new Error(`${path}: No such directory`);
  return [...n.contents.entries()].map(([name, e]) => ({
    name,
    dir: e instanceof Directory,
    size: e instanceof File ? e.data.byteLength : 0,
  }));
}

/** Every file and folder under `path` (absolute paths; folders with `null` data). */
export function* walk(root: Directory, path: string): Generator<[string, File | null]> {
  const n = lookup(root, path);
  if (!(n instanceof Directory)) return;
  const base = normalize(path);
  for (const [name, e] of n.contents) {
    const p = base === "/" ? `/${name}` : `${base}/${name}`;
    if (e instanceof Directory) {
      yield [p, null];
      yield* walk(root, p);
    } else if (e instanceof File) yield [p, e];
  }
}

/** The path of every file in the tree (for mapping dirty files back to paths). */
export function pathsOf(root: Directory, files: Set<File>, under = "/"): Map<File, string> {
  const out = new Map<File, string>();
  if (!files.size) return out;
  for (const [p, f] of walk(root, under)) if (f && files.has(f)) out.set(f, p);
  return out;
}

// ---------------------------------------------------------------- library pack

/**
 * `library.pack`: `u32 json_len | json [[relative path, size], ...] | bytes`,
 * the bundled library (`library/`) as one download. Built by
 * `vite-plugins/webEngine.ts`.
 */
export function loadPack(root: Directory, dest: string, pack: ArrayBuffer): number {
  const dv = new DataView(pack);
  const jlen = dv.getUint32(0, true);
  const index = JSON.parse(new TextDecoder().decode(new Uint8Array(pack, 4, jlen))) as [string, number][];
  let off = 4 + jlen;
  for (const [rel, size] of index) {
    const p = parts(rel);
    const name = p.pop()!;
    const dir = mkdirp(root, `${dest}/${p.join("/")}`);
    dir.contents.set(name, new File(new Uint8Array(pack, off, size), { readonly: true }));
    off += size;
  }
  return index.length;
}
