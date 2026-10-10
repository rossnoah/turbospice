/** Messages between the page and the engine workers (`worker.ts`). */
import type { DirEntry } from "./vfs";

export type WorkerInit =
  | { role: "fs"; module: WebAssembly.Module; pack: ArrayBuffer }
  | SimStart;

export interface SimStart {
  role: "sim";
  module: WebAssembly.Module;
  pack: ArrayBuffer;
  snapshot: Snapshot;
  /** `sim_run` arguments. */
  args: Record<string, unknown>;
  /** `Int32Array` slots: [cancel, pause] (null without cross-origin isolation). */
  control: SharedArrayBuffer | null;
}

/** The user's files (and folders), as a simulation worker starts from. */
export interface Snapshot {
  files: [string, Uint8Array][];
  dirs: string[];
}

type Req =
  | { op: "read"; path: string }
  | { op: "write"; path: string; data: Uint8Array }
  | { op: "exists"; path: string }
  | { op: "mkdir"; path: string }
  | { op: "list"; path: string }
  | { op: "remove"; path: string }
  | { op: "deleteSimOutputs"; path: string }
  | { op: "snapshot" }
  | { op: "apply"; files: [string, Uint8Array][]; dirs: string[]; removed: string[] }
  | { op: "engine"; cmd: string; args: unknown };

export type FsRequest = Req & { id: number };

export type WorkerReply =
  | { id: number; ok: true; value?: unknown; binary?: Uint8Array<ArrayBuffer> }
  | { id: number; ok: false; error: string };

export interface SimProgressMsg {
  progress: { fraction: number; x: number; xEnd: number | null; step: number; steps: number };
}

export interface SimDone {
  done: { ok: true; value: unknown } | { ok: false; error: string };
  files: [string, Uint8Array][];
  dirs: string[];
  removed: string[];
}

export type { DirEntry };
