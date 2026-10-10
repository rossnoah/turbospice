/**
 * Keeps `/home/user` in IndexedDB: one record per file (its bytes) or folder
 * (`null`), keyed by absolute path. Flushed after every change.
 */
import { Directory, File } from "@bjorn3/browser_wasi_shim";
import { bytesOf, HOME, mkdirp, takeDirty, walk, writeFile } from "./vfs";

const DB = "turbospice-files";
const STORE = "files";

function open(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const r = indexedDB.open(DB, 1);
    r.onupgradeneeded = () => r.result.createObjectStore(STORE);
    r.onsuccess = () => resolve(r.result);
    r.onerror = () => reject(r.error);
  });
}

function done(tx: IDBTransaction): Promise<void> {
  return new Promise((resolve, reject) => {
    tx.oncomplete = () => resolve();
    tx.onerror = tx.onabort = () => reject(tx.error);
  });
}

export class Persister {
  /** What the database holds: path → the file object last written (null: folder). */
  private saved = new Map<string, File | null>();
  private pending: Promise<void> = Promise.resolve();

  private constructor(
    private readonly db: IDBDatabase,
    private readonly root: Directory,
  ) {}

  /** Open the database and load its files into `root`. */
  static async load(root: Directory): Promise<Persister> {
    const db = await open();
    const p = new Persister(db, root);
    const tx = db.transaction(STORE, "readonly");
    const store = tx.objectStore(STORE);
    const [keys, values] = await Promise.all([
      new Promise<IDBValidKey[]>((res, rej) => {
        const r = store.getAllKeys();
        r.onsuccess = () => res(r.result);
        r.onerror = () => rej(r.error);
      }),
      new Promise<(Uint8Array | null)[]>((res, rej) => {
        const r = store.getAll();
        r.onsuccess = () => res(r.result as (Uint8Array | null)[]);
        r.onerror = () => rej(r.error);
      }),
    ]);
    // Folders first (sorted paths put parents before children).
    const entries = keys.map((k, i) => [String(k), values[i]] as const).sort((a, b) => (a[0] < b[0] ? -1 : 1));
    for (const [path, v] of entries) {
      if (v === null) {
        mkdirp(root, path);
        p.saved.set(path, null);
      } else {
        mkdirp(root, path.slice(0, path.lastIndexOf("/")) || "/");
        p.saved.set(path, writeFile(root, path, v));
      }
    }
    takeDirty();
    // Ask the browser not to evict the user's files under storage pressure.
    void navigator.storage?.persist?.().catch(() => false);
    return p;
  }

  /** Write what changed under `/home/user` since the last flush. */
  flush(): Promise<void> {
    const dirty = takeDirty();
    const now = new Map<string, File | null>([[HOME, null]]);
    for (const [p, f] of walk(this.root, HOME)) now.set(p, f);
    const puts: [string, Uint8Array | null][] = [];
    for (const [p, f] of now) {
      const before = this.saved.get(p);
      if (before === undefined || before !== f || (f && dirty.has(f))) puts.push([p, f ? bytesOf(f) : null]);
    }
    const dels = [...this.saved.keys()].filter((p) => !now.has(p));
    this.saved = now;
    if (!puts.length && !dels.length) return this.pending;
    this.pending = this.pending.then(async () => {
      const tx = this.db.transaction(STORE, "readwrite");
      const store = tx.objectStore(STORE);
      for (const [p, v] of puts) store.put(v, p);
      for (const p of dels) store.delete(p);
      await done(tx);
    });
    return this.pending;
  }
}
