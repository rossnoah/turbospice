/**
 * The browser build's engine worker. Two roles:
 *
 * - `fs`: one per page. Owns the file system (persisted in IndexedDB) and
 *   answers file operations and engine calls, one at a time.
 * - `sim`: one per running simulation. Starts from a snapshot of the user's
 *   files, runs `sim_run` (which blocks it), streams progress, and returns
 *   the files the run wrote. Stop/Pause arrive through a shared control
 *   block when the page is cross-origin isolated.
 */
/// <reference lib="webworker" />
import type { Directory } from "@bjorn3/browser_wasi_shim";
import { EngineHost, type Reply } from "./host";
import { Persister } from "./persist";
import type { FsRequest, SimDone, SimStart, Snapshot, WorkerInit, WorkerReply } from "./protocol";
import {
  HOME,
  LIBRARY_DIR,
  RESULT_EXT,
  bytesOf,
  list,
  loadPack,
  lookup,
  mkdirp,
  newRoot,
  normalize,
  pathsOf,
  readFile,
  removeFile,
  takeDirty,
  takeUnlinked,
  walk,
  writeFile,
} from "./vfs";

declare const self: DedicatedWorkerGlobalScope;

function fail(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}

/** `<stem>.raw` and `<stem>.op.raw` next to a schematic or netlist (as the desktop app). */
function simOutputs(source: string): string[] {
  const m = /^(.*)\.(asc|cir|net|sp|spi|spice|txt)$/i.exec(source);
  return m ? [`${m[1]}.raw`, `${m[1]}.op.raw`] : [];
}

// ---------------------------------------------------------------- fs role

/** Requests that never change the files: no need to look for changes to save. */
const READ_ONLY = new Set<FsRequest["op"]>(["read", "exists", "list", "snapshot"]);

async function fsRole(init: Extract<WorkerInit, { role: "fs" }>): Promise<void> {
  const root = newRoot();
  loadPack(root, LIBRARY_DIR, init.pack);
  const persister = await Persister.load(root);
  const host = await EngineHost.create(init.module, root);

  const handle = async (r: FsRequest): Promise<{ value?: unknown; binary?: Uint8Array<ArrayBuffer> }> => {
    switch (r.op) {
      case "read":
        return { binary: readFile(root, r.path).slice() };
      case "write":
        mkdirp(root, r.path.slice(0, r.path.lastIndexOf("/")) || "/");
        writeFile(root, r.path, r.data);
        return {};
      case "exists":
        return { value: lookup(root, r.path) !== null };
      case "mkdir":
        mkdirp(root, r.path);
        return {};
      case "list":
        return { value: list(root, r.path) };
      case "remove":
        return { value: removeFile(root, r.path) };
      case "deleteSimOutputs":
        return { value: simOutputs(normalize(r.path)).filter((p) => removeFile(root, p)) };
      case "snapshot":
        return { value: snapshot(root) };
      case "apply":
        for (const p of r.removed) removeFile(root, p);
        for (const d of r.dirs) mkdirp(root, d);
        for (const [p, data] of r.files) {
          mkdirp(root, p.slice(0, p.lastIndexOf("/")) || "/");
          writeFile(root, p, data);
        }
        return {};
      case "engine": {
        const reply: Reply = await host.call(r.cmd, r.args);
        if (!reply.ok) throw new Error(reply.error);
        return "binary" in reply ? { binary: reply.binary } : { value: reply.json };
      }
    }
  };

  // One request at a time: engine calls are synchronous anyway.
  let queue = Promise.resolve();
  self.onmessage = (ev: MessageEvent<FsRequest>) => {
    const r = ev.data;
    queue = queue.then(async () => {
      let msg: WorkerReply;
      try {
        const out = await handle(r);
        msg = { id: r.id, ok: true, value: out.value, binary: out.binary };
      } catch (e) {
        msg = { id: r.id, ok: false, error: fail(e) };
      }
      takeUnlinked();
      // Persist before answering, so a reload right after a save keeps it.
      if (!READ_ONLY.has(r.op)) await persister.flush().catch((e: unknown) => console.warn("TurboSpice: saving files failed", e));
      self.postMessage(msg, msg.ok && msg.binary ? [msg.binary.buffer] : []);
    });
  };
  self.postMessage({ ready: true });
}

/** The user's files for a simulation worker (not results: they can be big, and a run rewrites its own). */
function snapshot(root: Directory): Snapshot {
  const files: [string, Uint8Array][] = [];
  const dirs: string[] = [];
  for (const top of [HOME, "/tmp"])
    for (const [p, f] of walk(root, top)) {
      if (!f) dirs.push(p);
      else if (!RESULT_EXT.test(p)) files.push([p, bytesOf(f)]);
    }
  return { files, dirs };
}

// ---------------------------------------------------------------- sim role

async function simRole(init: SimStart): Promise<void> {
  const root = newRoot();
  loadPack(root, LIBRARY_DIR, init.pack);
  for (const d of init.snapshot.dirs) mkdirp(root, d);
  for (const [p, data] of init.snapshot.files) writeFile(root, p, data);
  const before = new Map([...walk(root, "/")].filter(([p]) => !p.startsWith(LIBRARY_DIR)));
  takeDirty();
  takeUnlinked();
  const host = await EngineHost.create(init.module, root);
  const ctl = init.control ? new Int32Array(init.control) : null;
  let last = 0;
  host.hooks = {
    progress(fraction, x, xEnd, step, steps) {
      const now = performance.now();
      if (now - last < 50 && fraction < 1) return;
      last = now;
      self.postMessage({ progress: { fraction, x, xEnd, step, steps } });
    },
    control: () => (ctl ? [Atomics.load(ctl, 0) !== 0, Atomics.load(ctl, 1) !== 0] : [false, false]),
    sleep(ms) {
      // Wakes early when Pause is released (`Atomics.notify` on slot 1).
      if (ctl) Atomics.wait(ctl, 1, 1, ms);
      else {
        const end = performance.now() + ms;
        while (performance.now() < end);
      }
    },
  };
  const reply = await host.call("sim_run", init.args);
  // What the run wrote or removed, for the page's file system.
  const dirty = takeDirty();
  const paths = pathsOf(root, dirty);
  const files: [string, Uint8Array<ArrayBuffer>][] = [];
  const dirs: string[] = [];
  for (const [p, f] of walk(root, "/")) {
    if (p.startsWith(LIBRARY_DIR) || p === "/opt" || p === "/opt/turbospice") continue;
    if (!f) {
      if (!before.has(p)) dirs.push(p);
    } else if (!before.has(p) || before.get(p) !== f || paths.has(f)) files.push([p, bytesOf(f)]);
  }
  const removed = new Set(takeUnlinked());
  for (const p of before.keys()) if (!lookup(root, p)) removed.add(p);
  for (const [p] of files) removed.delete(p);
  const done: SimDone = { done: !reply.ok ? { ok: false, error: reply.error } : "json" in reply ? { ok: true, value: reply.json } : { ok: false, error: "unexpected binary reply" }, files, dirs, removed: [...removed] };
  self.postMessage(
    done,
    files.map(([, b]) => b.buffer),
  );
}

self.onmessage = (ev: MessageEvent<WorkerInit>) => {
  const init = ev.data;
  const run = init.role === "fs" ? fsRole(init) : simRole(init);
  run.catch((e: unknown) => self.postMessage({ fatal: fail(e) }));
};
