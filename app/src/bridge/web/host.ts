/**
 * Runs the wasm engine (`app/src-tauri/wasm`, built for `wasm32-wasip1`)
 * over a VFS tree. One instance per worker; calls are synchronous.
 */
import { ConsoleStdout, Directory, OpenFile, File, PreopenDirectory, WASI } from "@bjorn3/browser_wasi_shim";
import { HOME, LIBRARY_DIR, patchShim } from "./vfs";

const OK_JSON = 0;
const ERR_TEXT = 1;

interface Exports {
  memory: WebAssembly.Memory;
  tspice_alloc(len: number): number;
  tspice_free(ptr: number, len: number): void;
  tspice_call(cmd: number, cmdLen: number, args: number, argsLen: number): number;
  tspice_out_ptr(): number;
  tspice_out_len(): number;
}

/** What a running simulation reports and how it is steered. */
export interface SimHooks {
  /** Run progress (throttle on the receiving side if needed). */
  progress(fraction: number, x: number, xEnd: number | null, step: number, steps: number): void;
  /** Current control state, read between solver steps: [cancel, pause]. */
  control(): [boolean, boolean];
  /** Block while paused (one short wait; called in a loop by the engine). */
  sleep(ms: number): void;
}

export type Reply = { ok: true; json: unknown } | { ok: true; binary: Uint8Array<ArrayBuffer> } | { ok: false; error: string };

export class EngineHost {
  private exports!: Exports;
  private stderr = "";
  /** Addresses of the running simulation's cancel and pause flags. */
  private flags: [number, number] | null = null;
  hooks: SimHooks | null = null;

  private constructor(
    private readonly module: WebAssembly.Module,
    private readonly root: Directory,
  ) {}

  static async create(module: WebAssembly.Module, root: Directory): Promise<EngineHost> {
    patchShim();
    const h = new EngineHost(module, root);
    await h.instantiate();
    return h;
  }

  /** (Re)create the instance: a wasm trap (panic) leaves it unusable. */
  private async instantiate(): Promise<void> {
    const env = [`HOME=${HOME}`, `TSPICE_LIBRARY_DIR=${LIBRARY_DIR}`, "TMPDIR=/tmp"];
    const fds = [
      new OpenFile(new File([])),
      ConsoleStdout.lineBuffered((l) => console.log(`[engine] ${l}`)),
      ConsoleStdout.lineBuffered((l) => {
        this.stderr = (this.stderr + l + "\n").slice(-4000);
        console.warn(`[engine] ${l}`);
      }),
      new PreopenDirectory("/", this.root.contents),
    ];
    // The shim logs every file operation to the console unless told not to.
    const wasi = new WASI([], env, fds, { debug: false });
    const imp = wasi.wasiImport as Record<string, (...a: never[]) => unknown>;
    // The shim busy-waits: sleep for real when we can, and apply Stop/Pause
    // (the engine sleeps in a loop while paused).
    imp.poll_oneoff = ((inPtr: number, outPtr: number, n: number) => {
      if (n !== 1) return 58; // ERRNO_NOTSUP
      const dv = new DataView(this.exports.memory.buffer);
      const userdata = dv.getBigUint64(inPtr, true);
      const type = dv.getUint8(inPtr + 8);
      const timeoutNs = dv.getBigUint64(inPtr + 24, true);
      const abs = (dv.getUint16(inPtr + 40, true) & 1) !== 0;
      const ms = abs ? 1 : Number(timeoutNs) / 1e6;
      if (this.hooks) this.hooks.sleep(ms);
      else {
        const end = performance.now() + ms;
        while (performance.now() < end);
      }
      this.applyControl();
      // event: userdata u64, error u16, type u8
      dv.setBigUint64(outPtr, userdata, true);
      dv.setUint16(outPtr + 8, 0, true);
      dv.setUint8(outPtr + 10, type);
      return 0;
    }) as never;
    const host = {
      sim_start: (cancel: number, pause: number) => {
        this.flags = [cancel, pause];
        this.applyControl();
      },
      sim_progress: (fraction: number, x: number, xEnd: number, step: number, steps: number) => {
        this.hooks?.progress(fraction, x, Number.isNaN(xEnd) ? null : xEnd, step, steps);
        this.applyControl();
      },
    };
    const inst = await WebAssembly.instantiate(this.module, { wasi_snapshot_preview1: wasi.wasiImport, tspice_host: host });
    wasi.initialize(inst as unknown as { exports: { memory: WebAssembly.Memory; _initialize?: () => unknown } });
    this.exports = inst.exports as unknown as Exports;
  }

  private applyControl(): void {
    if (!this.flags || !this.hooks) return;
    const [cancel, pause] = this.hooks.control();
    const m = new Uint8Array(this.exports.memory.buffer);
    if (cancel) m[this.flags[0]] = 1;
    m[this.flags[1]] = pause ? 1 : 0;
  }

  private put(bytes: Uint8Array): [number, number] {
    const p = this.exports.tspice_alloc(bytes.length);
    new Uint8Array(this.exports.memory.buffer, p, bytes.length).set(bytes);
    return [p, bytes.length];
  }

  /** One engine call (`tspice_app_core::call`, plus `wave_open`). */
  async call(cmd: string, args: unknown): Promise<Reply> {
    const enc = new TextEncoder();
    this.stderr = "";
    this.flags = null;
    let status: number;
    const [cp, cl] = this.put(enc.encode(cmd));
    const [ap, al] = this.put(enc.encode(JSON.stringify(args ?? null)));
    try {
      status = this.exports.tspice_call(cp, cl, ap, al);
    } catch (e) {
      // A Rust panic traps: report it and start a fresh instance.
      const msg = this.stderr.trim() || (e instanceof Error ? e.message : String(e));
      await this.instantiate();
      return { ok: false, error: `engine crashed in ${cmd}: ${msg}` };
    } finally {
      this.flags = null;
    }
    this.exports.tspice_free(cp, cl);
    this.exports.tspice_free(ap, al);
    const out = new Uint8Array(this.exports.memory.buffer, this.exports.tspice_out_ptr(), this.exports.tspice_out_len()).slice();
    if (status === OK_JSON) return { ok: true, json: out.length ? JSON.parse(new TextDecoder().decode(out)) : null };
    if (status === ERR_TEXT) return { ok: false, error: new TextDecoder().decode(out) };
    return { ok: true, binary: out };
  }
}
