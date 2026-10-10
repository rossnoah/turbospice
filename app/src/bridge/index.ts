import { cleanVariableNames, type WaveDataset } from "../model/wave";
import { attachDigitalJson, type DigitalJson } from "../waveform/logic";
import { devBridge } from "./dev";
import { tauriBridge } from "./tauri";
import type { EngineBridge } from "./types";
import { warmUp, webBridge } from "./web/bridge";

export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/**
 * Add the digital change lists of a transient's `.digital` logic (from the
 * results store next to the `.raw`, engine call `wave_digital`) to a
 * dataset. Results without logic, or without a store, are left as they are.
 */
export async function attachDigital<T extends WaveDataset>(b: Pick<EngineBridge, "engine">, ds: T, path: string): Promise<T> {
  if (ds.analysis !== "tran" || !/\.raw$/i.test(path) || /\.op\.raw$/i.test(path)) return ds;
  try {
    const j = await b.engine<{ runs: { traces: DigitalJson[] }[] }>("wave_digital", { path });
    return attachDigitalJson(ds, j.runs ?? []);
  } catch {
    return ds;
  }
}

/**
 * Every dataset reaches the UI with clean vector names (`Ix(x1:in)`, not
 * `Ix(x§x1:in)`) and its digital change lists.
 */
function withCleanNames(b: EngineBridge): EngineBridge {
  const live = b.liveWaveform?.bind(b);
  return {
    ...b,
    openWaveform: (path) =>
      b
        .openWaveform(path)
        .then(cleanVariableNames)
        .then((ds) => attachDigital(b, ds, path)),
    liveWaveform: live && ((path, have) => live(path, have).then(cleanVariableNames)),
  };
}

/** The browser build (`vite build --mode web`): the engine runs as WebAssembly in the page. */
export const isWeb = import.meta.env.MODE === "web" && !isTauri;

if (isWeb) warmUp();

/** The active engine bridge for this runtime. */
export const bridge: EngineBridge = withCleanNames(isTauri ? tauriBridge : isWeb ? webBridge : devBridge);

export type * from "./types";

export function dirname(p: string): string {
  const i = Math.max(p.lastIndexOf("/"), p.lastIndexOf("\\"));
  return i > 0 ? p.slice(0, i) : p;
}

export function basename(p: string): string {
  const i = Math.max(p.lastIndexOf("/"), p.lastIndexOf("\\"));
  return i >= 0 ? p.slice(i + 1) : p;
}

export function extname(p: string): string {
  const b = basename(p);
  const i = b.lastIndexOf(".");
  return i > 0 ? b.slice(i).toLowerCase() : "";
}

export function withExt(p: string, ext: string): string {
  const b = basename(p);
  const i = b.lastIndexOf(".");
  return i > 0 ? p.slice(0, p.length - (b.length - i)) + ext : p + ext;
}
