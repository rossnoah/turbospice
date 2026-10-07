/**
 * Browser bridge for `pnpm dev` without Tauri. Talks to the Vite dev-server
 * middleware in `dev-server/api.ts`. Dev-only: it exposes the local file
 * system to localhost, so it is never part of a production build.
 */
import { parseRaw } from "../temp/raw";
import type { DefaultPaths, EngineBridge, SimResultHandle } from "./types";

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
  defaultPaths: () => api<DefaultPaths>("default-paths", {}),
  async openDialog(opts) {
    const p = promptPath(opts.title ?? "Open file", opts.defaultPath);
    return p ? [p] : null;
  },
  async saveDialog(opts) {
    return promptPath(opts.title ?? "Save as", opts.defaultPath);
  },
  async resolveSymbol(name, schematicDir, searchPaths) {
    const r = await api<{ path: string } | null>("symbol-resolve", { name, schematicDir, searchPaths });
    return r?.path ?? null;
  },
  async openWaveform(path) {
    const bytes = await readBytes(path);
    let log: string | undefined;
    try {
      const lb = await readBytes(path.replace(/\.raw$/i, ".log"));
      log = new TextDecoder(lb[1] === 0 ? "utf-16le" : "utf-8").decode(lb);
    } catch {
      log = undefined;
    }
    return { ...parseRaw(bytes, log), path };
  },
  runSimulation: (path, sim) => api<SimResultHandle>("run", { path, command: sim.command, args: sim.args }),
  stopSimulation: () => api<boolean>("stop", {}),
};
