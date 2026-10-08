/**
 * Browser bridge for `pnpm dev` without Tauri. Talks to the Vite dev-server
 * middleware in `dev-server/api.ts`. Dev-only: it exposes the local file
 * system to localhost, so it is never part of a production build.
 */
import { parseRaw } from "../temp/raw";
import type { AnalysisKind, VarKind } from "../model/wave";
import type { DefaultPaths, EngineBridge, SimResultHandle } from "./types";

/** `sim_live` reply (see `app/src-tauri/core/src/sim.rs`). */
interface LiveJson {
  analysis: AnalysisKind;
  complex: boolean;
  variables: { name: string; kind: VarKind }[];
  runs: { params: [string, number][]; start: number; points: number; re: number[][]; im?: number[][] }[];
}

async function api<T>(endpoint: string, body: unknown): Promise<T> {
  const r = await fetch(`/__tspice/${endpoint}`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!r.ok) throw new Error(await r.text());
  return (await r.json()) as T;
}

async function readBytes(path: string): Promise<Uint8Array> {
  const r = await fetch(`/__tspice/read?path=${encodeURIComponent(path)}`);
  if (!r.ok) throw new Error(await r.text());
  return new Uint8Array(await r.arrayBuffer());
}

function promptPath(title: string, def?: string): string | null {
  const p = window.prompt(`${title}\n(browser dev mode: type an absolute path)`, def ?? "");
  return p && p.trim() ? p.trim() : null;
}

export const devBridge: EngineBridge = {
  kind: "dev",
  readFile: readBytes,
  async writeFile(path, data) {
    const r = await fetch(`/__tspice/write?path=${encodeURIComponent(path)}`, { method: "POST", body: data as BlobPart });
    if (!r.ok) throw new Error(await r.text());
  },
  fileExists: (path) => api<boolean>("exists", { path }),
  makeDir: (path) => api<null>("mkdir", { path }).then(() => undefined),
  deleteSimOutputs: (path) => api<string[]>("delete-sim-outputs", { path }),
  defaultPaths: () => api<DefaultPaths>("default-paths", {}),
  async openDialog(opts) {
    const p = promptPath(opts.title ?? "Open file", opts.defaultPath);
    return p ? [p] : null;
  },
  async saveDialog(opts) {
    return promptPath(opts.title ?? "Save as", opts.defaultPath);
  },
  engine: (cmd, args) => api("engine", { cmd, args }),
  async openWaveform(path) {
    const bytes = await readBytes(path);
    // `x.raw` and `x.op.raw` share `x.log`. Check first: a failed read shows up as an HTTP error in the console.
    const logPath = path.replace(/(\.op)?\.raw$/i, ".log");
    let log: string | undefined;
    if (logPath !== path && (await api<boolean>("exists", { path: logPath }).catch(() => false))) {
      try {
        const lb = await readBytes(logPath);
        log = new TextDecoder(lb[1] === 0 ? "utf-16le" : "utf-8").decode(lb);
      } catch {
        log = undefined;
      }
    }
    return { ...parseRaw(bytes, log), path };
  },
  async liveWaveform(path, have) {
    // JSON instead of the desktop app's binary transfer: dev only, and live chunks are small.
    const j = await api<LiveJson>("engine", { cmd: "sim_live", args: { path, have } });
    return {
      analysis: j.analysis,
      complex: j.complex,
      variables: j.variables,
      runs: j.runs.map((r) => ({
        params: r.params,
        start: r.start,
        points: r.points,
        re: r.re.map((c) => Float64Array.from(c)),
        im: r.im?.map((c) => Float64Array.from(c)),
      })),
    };
  },
  runSimulation: (path, sim, opts) => api<SimResultHandle>("run", { path, command: sim.command, args: sim.args, outDir: opts?.outDir ?? null }),
  stopSimulation: () => api<boolean>("stop", {}),
};
