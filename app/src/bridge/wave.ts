/**
 * Waveform engine calls: FFT (`tspice_wave::fft` through the `wave_*`
 * engine commands, so the desktop app and browser dev mode run the same
 * Rust code) and lazy opening of big `.raw` files (desktop only).
 */
import { invoke } from "@tauri-apps/api/core";
import { cleanVariableNames, type WaveDataset, type WaveLazy } from "../model/wave";
import { attachDigital, bridge, isTauri } from "./index";
import { decodeWaveBin } from "./wavebin";

export interface FftRequest {
  /** Abscissa and samples (any spacing; resampled to `n` uniform points). */
  x: ArrayLike<number>;
  y: ArrayLike<number>;
  t0: number;
  t1: number;
  n: number;
  /** Window id (`"hann"`, `"kaiser"`, …; see `fftWindows`). */
  window: string;
  /** Shape parameter (Kaiser β, Gaussian σ, Tukey α, Dolph-Chebyshev dB, …). */
  param?: number;
  /** Binomial smoothing passes before windowing. */
  smooth?: number;
  removeDc?: boolean;
}

export interface FftResponse {
  freq: number[];
  re: number[];
  im: number[];
}

/** JSON can't carry NaN/Infinity: send them as null. */
function jsonNums(a: ArrayLike<number>): (number | null)[] {
  const out = new Array<number | null>(a.length);
  for (let i = 0; i < a.length; i++) out[i] = Number.isFinite(a[i]) ? a[i] : null;
  return out;
}

/** Spectrum of one trace (RMS-scaled complex bins; bin 0 is the mean). */
export function waveFft(r: FftRequest): Promise<FftResponse> {
  return bridge.engine<FftResponse>("wave_fft", {
    x: jsonNums(r.x),
    y: jsonNums(r.y),
    t0: r.t0,
    t1: r.t1,
    n: r.n,
    window: r.window,
    param: r.param,
    smooth: r.smooth ?? 0,
    removeDc: r.removeDc ?? true,
  });
}

export interface FftWindowInfo {
  id: string;
  /** Default shape parameter, if the window has one. */
  param: number | null;
}

let windowsCache: Promise<FftWindowInfo[]> | null = null;

/** The FFT windows the engine offers. */
export function fftWindows(): Promise<FftWindowInfo[]> {
  windowsCache ??= bridge.engine<FftWindowInfo[]>("wave_windows", {}).catch((e: unknown) => {
    windowsCache = null;
    throw e;
  });
  return windowsCache;
}

/** Window coefficients (for the preview). */
export function fftWindowShape(window: string, param: number | undefined, n = 256): Promise<number[]> {
  return bridge.engine<number[]>("wave_window", { window, param, n });
}

// ---------------------------------------------------------------- lazy .raw

/**
 * Open a `.raw` file; on the desktop, big binary files arrive lazily (only
 * the axis; variables are fetched when first plotted). Elsewhere this is
 * `bridge.openWaveform`.
 */
export async function openWaveformLazy(path: string): Promise<WaveDataset> {
  if (!isTauri) return bridge.openWaveform(path);
  const buf = await invoke<ArrayBuffer>("wave_open_lazy", { path });
  const header = peekHeader(buf);
  return attachDigital(bridge, cleanVariableNames(header.lazy ? decodeLazy(buf, path) : decodeWaveBin(buf, path)), path);
}

function peekHeader(buf: ArrayBuffer): { lazy?: boolean } {
  const dv = new DataView(buf);
  const jsonLen = dv.getUint32(8, true);
  return JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 12, jsonLen))) as { lazy?: boolean };
}

interface LazyHeader {
  title: string;
  analysis: WaveDataset["analysis"];
  complex: boolean;
  variables: WaveDataset["variables"];
  runs: { params: [string, number][]; points: number }[];
  meta: [string, string][];
}

/** Decode a lazy TSWV buffer (header + axis) into a dataset whose variables load on demand. */
export function decodeLazy(buf: ArrayBuffer, path: string, fetchColumn: (v: number) => Promise<ArrayBuffer> = (v) => invoke<ArrayBuffer>("wave_column", { path, var: v })): WaveDataset {
  const dv = new DataView(buf);
  const jsonLen = dv.getUint32(8, true);
  const h = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 12, jsonLen))) as LazyHeader;
  const off = Math.ceil((12 + jsonLen) / 8) * 8;
  const total = h.runs.reduce((n, r) => n + r.points, 0);
  const axis = new Float64Array(buf.slice(off, off + total * 8));
  const nv = h.variables.length;
  let start = 0;
  const runs = h.runs.map((r) => {
    const s = start;
    start += r.points;
    const re = Array.from({ length: nv }, (_, v) => (v === 0 ? axis.subarray(s, s + r.points) : new Float64Array(0)));
    const im = h.complex ? Array.from({ length: nv }, (_, v) => (v === 0 ? new Float64Array(r.points) : new Float64Array(0))) : undefined;
    return { params: r.params, points: r.points, re, im };
  });
  const meta = Object.fromEntries(h.meta);
  const flags = (meta["Flags"] ?? "").split(/\s+/);
  const loaded = new Set<number>([0]);
  const inflight = new Map<number, Promise<void>>();
  const lazy: WaveLazy = {
    loaded,
    load(vars) {
      return Promise.all(
        vars.map((v) => {
          if (loaded.has(v) || v >= nv) return Promise.resolve();
          let p = inflight.get(v);
          if (!p) {
            p = fetchColumn(v).then((b) => {
              const all = new Float64Array(b);
              let k = 0;
              for (const r of runs) {
                r.re[v] = all.subarray(k, k + r.points);
                if (r.im) r.im[v] = all.subarray(total + k, total + k + r.points);
                k += r.points;
              }
              loaded.add(v);
              inflight.delete(v);
            });
            inflight.set(v, p);
          }
          return p;
        }),
      ).then(() => undefined);
    },
  };
  return {
    title: h.title,
    analysis: h.analysis,
    complex: h.complex,
    logX: flags.includes("log"),
    variables: h.variables,
    runs,
    meta,
    path,
    lazy,
  };
}
