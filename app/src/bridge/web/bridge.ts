/**
 * The browser build's bridge (`vite build --mode web`): the Rust engine
 * compiled to WebAssembly, running in Web Workers over an in-browser file
 * system (`/home/user`, kept in IndexedDB). Nothing leaves the browser.
 *
 * - File operations and engine calls go to one `fs` worker.
 * - Each simulation runs in its own `sim` worker (a run blocks the thread it
 *   runs on), started from a snapshot of the user's files; what it writes is
 *   copied back when it ends. `sim_progress`, `sim_jobs`, `sim_stop` and
 *   `sim_pause` are answered here from the workers' progress messages.
 * - Open/Save dialogs browse the in-browser files, with upload and download.
 */
import type { DefaultPaths, EngineBridge } from "../types";
import { decodeWaveBin } from "../wavebin";
import { fileDialog, takeDownloadRequest } from "./fileDialog";
import type { FsRequest, SimDone, SimProgressMsg, Snapshot, WorkerReply } from "./protocol";
import { HOME, normalize, type DirEntry } from "./vfs";

// ---------------------------------------------------------------- assets and the fs worker

interface Assets {
  module: WebAssembly.Module;
  pack: ArrayBuffer;
}

let assets: Promise<Assets> | null = null;

function loadAssets(): Promise<Assets> {
  const base = import.meta.env.BASE_URL;
  assets ??= (async () => {
    // Both downloads at once.
    const wasm = fetch(`${base}tspice/engine.wasm`);
    const module = WebAssembly.compileStreaming(wasm).catch(async () => WebAssembly.compile(await (await fetch(`${base}tspice/engine.wasm`)).arrayBuffer()));
    const pack = fetch(`${base}tspice/library.pack`).then(async (r) => {
      if (!r.ok) throw new Error(`library.pack: HTTP ${r.status}`);
      return gunzipIfGzip(await r.arrayBuffer());
    });
    return { module: await module, pack: await pack };
  })();
  return assets;
}

/** The published pack is gzipped (hosts don't compress unknown types); the dev server's isn't. */
async function gunzipIfGzip(buf: ArrayBuffer): Promise<ArrayBuffer> {
  const b = new Uint8Array(buf, 0, Math.min(2, buf.byteLength));
  if (b[0] !== 0x1f || b[1] !== 0x8b) return buf;
  return new Response(new Blob([buf]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
}

function newWorker(): Worker {
  return new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
}

type Out = { value?: unknown; binary?: Uint8Array<ArrayBuffer> };
type Distribute<T> = T extends unknown ? Omit<T, "id"> : never;

let fsWorker: Promise<(r: Distribute<FsRequest>) => Promise<Out>> | null = null;

function fs(): Promise<(r: Distribute<FsRequest>) => Promise<Out>> {
  fsWorker ??= (async () => {
    const { module, pack } = await loadAssets();
    const w = newWorker();
    const pending = new Map<number, { resolve: (o: Out) => void; reject: (e: Error) => void }>();
    let seq = 0;
    let dead: string | null = null;
    await new Promise<void>((resolve, reject) => {
      w.onmessage = (ev: MessageEvent<WorkerReply | { ready: true } | { fatal: string }>) => {
        const m = ev.data;
        if ("ready" in m) return resolve();
        if ("fatal" in m) {
          dead = m.fatal;
          for (const p of pending.values()) p.reject(new Error(dead));
          pending.clear();
          return reject(new Error(`TurboSpice engine failed to start: ${dead}`));
        }
        const p = pending.get(m.id);
        pending.delete(m.id);
        if (!p) return;
        if (m.ok) p.resolve({ value: m.value, binary: m.binary });
        else p.reject(new Error(m.error));
      };
      w.onerror = (e) => reject(new Error(e.message));
      w.postMessage({ role: "fs", module, pack });
    });
    return (r) => {
      if (dead) return Promise.reject(new Error(dead));
      const id = ++seq;
      return new Promise<Out>((resolve, reject) => {
        pending.set(id, { resolve, reject });
        w.postMessage({ ...r, id });
      });
    };
  })();
  return fsWorker;
}

async function call(r: Distribute<FsRequest>): Promise<Out> {
  return (await fs())(r);
}

/** Start loading the engine now (it's a few MB): the first call won't wait as long. */
export function warmUp(): void {
  void fs().catch((e: unknown) => console.error(e));
}

export async function listDir(path: string): Promise<DirEntry[]> {
  return (await call({ op: "list", path })).value as DirEntry[];
}

/** Write many files at once (folder uploads), creating their folders. */
export async function writeFiles(files: [string, Uint8Array<ArrayBuffer>][], dirs: string[] = []): Promise<void> {
  await call({ op: "apply", files, dirs, removed: [] });
}

export async function removePath(path: string): Promise<boolean> {
  return (await call({ op: "remove", path })).value as boolean;
}

// ---------------------------------------------------------------- simulations

interface Detail {
  fraction: number;
  x: number;
  xEnd: number | null;
  step: number;
  steps: number;
}

interface Job {
  worker: Worker;
  control: Int32Array | null;
  started: number;
  pausedTotal: number;
  pausedSince: number | null;
  detail: Detail;
  /** End the run without its results (Stop without cross-origin isolation). */
  abort(): void;
}

const jobs = new Map<string, Job>();

function activeMs(j: Job): number {
  const open = j.pausedSince === null ? 0 : performance.now() - j.pausedSince;
  return Math.max(0, performance.now() - j.started - j.pausedTotal - open);
}

/** `sim::ProgressInfo` (camelCase, as the desktop app sends it). */
function info(path: string, j: Job) {
  const ms = activeMs(j);
  return {
    running: true,
    path,
    ...j.detail,
    paused: j.pausedSince !== null,
    elapsedMs: ms,
    jobs: jobs.size,
    elapsed_ms: ms,
  };
}

function idle() {
  return { running: false, path: null, fraction: 0, x: 0, xEnd: null, step: 0, steps: 0, paused: false, elapsedMs: 0, jobs: jobs.size, elapsed_ms: 0 };
}

/** A `sim::RunResult` for a run that ended without the engine's own. */
function endedResult(path: string, error: string, ms: number) {
  return {
    ok: false,
    status: "cancelled",
    error,
    analysis: null,
    rawPath: null,
    opRawPath: null,
    logPath: null,
    log: "",
    diagnostics: [],
    elapsedMs: ms,
    steps: 0,
    points: 0,
    analyses: [],
    selectedAnalysis: null,
    stoppedAt: null,
    measurements: [],
    netlistPath: path,
  };
}

async function simRun(args: Record<string, unknown>): Promise<unknown> {
  const path = normalize(String(args.path ?? ""));
  if (jobs.has(path)) throw new Error(`${args.path} is already simulating`);
  const [{ module, pack }, snap] = await Promise.all([loadAssets(), call({ op: "snapshot" })]);
  const control = typeof SharedArrayBuffer !== "undefined" && globalThis.crossOriginIsolated ? new SharedArrayBuffer(8) : null;
  const worker = newWorker();
  return new Promise((resolve, reject) => {
    const finish = () => {
      jobs.delete(path);
      worker.terminate();
    };
    const job: Job = {
      worker,
      control: control && new Int32Array(control),
      started: performance.now(),
      pausedTotal: 0,
      pausedSince: null,
      detail: { fraction: 0, x: 0, xEnd: null, step: 1, steps: 1 },
      abort() {
        const ms = activeMs(job);
        finish();
        resolve(endedResult(path, "Stopped. (This page isn't cross-origin isolated, so a stopped run's results are lost.)", ms));
      },
    };
    jobs.set(path, job);
    worker.onmessage = (ev: MessageEvent<SimProgressMsg | SimDone | { fatal: string }>) => {
      const m = ev.data;
      if ("progress" in m) {
        job.detail = m.progress;
        return;
      }
      finish();
      if ("fatal" in m) return reject(new Error(m.fatal));
      // Copy the run's outputs to the page's file system, then answer.
      call({ op: "apply", files: m.files, dirs: m.dirs, removed: m.removed }).then(
        () => (m.done.ok ? resolve(m.done.value) : reject(new Error(m.done.error))),
        reject,
      );
    };
    worker.onerror = (e) => {
      finish();
      reject(new Error(e.message || "simulation worker failed"));
    };
    worker.postMessage({ role: "sim", module, pack, snapshot: snap.value as Snapshot, args, control });
  });
}

function pick(path: unknown): [string, Job][] {
  if (typeof path === "string" && path) {
    const k = normalize(path);
    const j = jobs.get(k);
    return j ? [[k, j]] : [];
  }
  return [...jobs];
}

function simStop(path: unknown): boolean {
  const sel = pick(path);
  for (const [, j] of sel) {
    if (j.control) {
      Atomics.store(j.control, 0, 1);
      Atomics.store(j.control, 1, 0);
      Atomics.notify(j.control, 1);
    } else j.abort();
  }
  return sel.length > 0;
}

function simPause(path: unknown, paused: boolean): boolean {
  const sel = pick(path).filter(([, j]) => j.control);
  for (const [, j] of sel) {
    Atomics.store(j.control!, 1, paused ? 1 : 0);
    Atomics.notify(j.control!, 1);
    if (paused && j.pausedSince === null) j.pausedSince = performance.now();
    if (!paused && j.pausedSince !== null) {
      j.pausedTotal += performance.now() - j.pausedSince;
      j.pausedSince = null;
    }
  }
  return sel.length > 0;
}

function simProgress(path: unknown) {
  const sel = pick(path);
  if (!sel.length) return idle();
  // Without a path: the most recently started job.
  const [k, j] = sel.reduce((a, b) => (b[1].started > a[1].started ? b : a));
  return info(k, j);
}

async function engine(cmd: string, args: Record<string, unknown>): Promise<unknown> {
  switch (cmd) {
    case "sim_run":
      return simRun(args);
    case "sim_progress":
      return simProgress(args?.path);
    case "sim_jobs":
      return [...jobs].map(([k, j]) => info(k, j));
    case "sim_stop":
      return simStop(args?.path);
    case "sim_pause":
      return simPause(args?.path, Boolean(args?.paused));
    case "sim_live":
      throw new Error("live waveforms aren't available in the browser build");
    default: {
      const value = (await call({ op: "engine", cmd, args })).value;
      // Saves the engine writes itself: hand them over too when "Also download" was ticked.
      if (SAVES.has(cmd) && typeof args?.path === "string" && takeDownloadRequest(args.path)) await downloadPath(args.path);
      return value;
    }
  }
}

/** Engine calls that write the file at `args.path`. */
const SAVES = new Set(["schematic_save", "symbol_save", "plt_save"]);

// ---------------------------------------------------------------- downloads

/** Save `data` to the user's computer (browser download). */
export function download(path: string, data: Uint8Array): void {
  const url = URL.createObjectURL(new Blob([data as BlobPart]));
  const a = document.createElement("a");
  a.href = url;
  a.download = path.slice(path.lastIndexOf("/") + 1);
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 10_000);
}

export async function downloadPath(path: string): Promise<void> {
  const { binary } = await call({ op: "read", path });
  download(path, binary!);
}

// ---------------------------------------------------------------- the bridge

export const webBridge: EngineBridge = {
  kind: "web",
  async readFile(path) {
    return (await call({ op: "read", path })).binary!;
  },
  async writeFile(path, data) {
    await call({ op: "write", path, data });
    // "Save" dialog with "also download" ticked: hand the saved file over too.
    if (takeDownloadRequest(path)) download(path, data);
  },
  async fileExists(path) {
    return (await call({ op: "exists", path })).value as boolean;
  },
  async makeDir(path) {
    await call({ op: "mkdir", path });
  },
  async deleteSimOutputs(path) {
    return (await call({ op: "deleteSimOutputs", path })).value as string[];
  },
  async defaultPaths(): Promise<DefaultPaths> {
    return { home: HOME, lib_roots: [], platform: "web" };
  },
  openDialog: (opts) => fileDialog("open", opts),
  saveDialog: async (opts) => (await fileDialog("save", opts))?.[0] ?? null,
  engine: (cmd, args) => engine(cmd, args) as Promise<never>,
  async openWaveform(path) {
    const { binary } = await call({ op: "engine", cmd: "wave_open", args: { path } });
    return decodeWaveBin(binary!.buffer, path);
  },
};
