/**
 * View › FFT: spectra of transient traces, computed by `tspice_wave::fft`
 * (bridge/wave.ts) and opened as a new waveform tab ("FFT of …") in dB
 * magnitude against a logarithmic frequency axis.
 */
import { waveFft, type FftResponse } from "../bridge/wave";
import type { WaveDataset, WaveRun } from "../model/wave";
import { lowerBound } from "./decimate";
import { resolveTrace, quantityUnit } from "./data";
import type { WaveformController } from "./controller";
import * as S from "./state";

export interface FftOptions {
  /** Trace expressions to transform. */
  traces: string[];
  /** Runs to transform (each becomes a run of the result). */
  runs: number[];
  /** Number of uniform samples. */
  n: number;
  t0: number;
  t1: number;
  window: string;
  param?: number;
  smooth: number;
  removeDc: boolean;
}

/** Window labels for the dialog (our wording). */
export const WINDOW_LABELS: Record<string, string> = {
  none: "None (rectangular)",
  bartlett: "Bartlett (triangular)",
  "bartlett-hann": "Bartlett–Hann",
  blackman: "Blackman",
  "blackman-harris": "Blackman–Harris",
  "blackman-nuttall": "Blackman–Nuttall",
  bohman: "Bohman",
  cosine: "Cosine (sine)",
  "dolph-chebyshev": "Dolph–Chebyshev",
  "flat-top": "Flat top",
  gaussian: "Gaussian",
  hamming: "Hamming",
  hann: "Hann",
  "hann-poisson": "Hann–Poisson",
  kaiser: "Kaiser–Bessel",
  lanczos: "Lanczos (sinc)",
  "mlt-sine": "MLT sine",
  nuttall: "Nuttall",
  parzen: "Parzen",
  poisson: "Poisson (exponential)",
  tukey: "Tukey (tapered cosine)",
  welch: "Welch (parabolic)",
};

/** What the shape parameter means, per window. */
export const PARAM_LABELS: Record<string, string> = {
  kaiser: "Kaiser β",
  "dolph-chebyshev": "Side-lobe level (dB)",
  gaussian: "Gaussian σ",
  "hann-poisson": "Poisson α",
  poisson: "Poisson α",
  tukey: "Taper fraction α",
};

/** A sensible point count: the next power of two above the samples in range (1 Ki … 1 Mi). */
export function defaultPoints(samples: number): number {
  let n = 1024;
  while (n < samples && n < 1 << 20) n *= 2;
  return n;
}

/** The samples of `x`/`y` covering [t0, t1] plus one neighbour each side (all the resampler needs). */
export function sliceRange(x: Float64Array, y: Float64Array, t0: number, t1: number): { x: Float64Array; y: Float64Array } {
  const a = Math.max(0, lowerBound(x, t0) - 1);
  const b = Math.min(x.length, lowerBound(x, t1) + 1);
  return { x: x.subarray(a, b), y: y.subarray(a, b) };
}

/** Build the result dataset from per-(run, trace) spectra. */
export function fftDataset(src: WaveDataset, o: FftOptions, spectra: FftResponse[][], title: string): WaveDataset {
  const freq = spectra[0]?.[0]?.freq ?? [];
  const runs: WaveRun[] = o.runs.map((r, k) => {
    const re = [new Float64Array(freq), ...spectra[k].map((s) => new Float64Array(s.re))];
    const im = [new Float64Array(freq.length), ...spectra[k].map((s) => new Float64Array(s.im))];
    return { params: src.runs[r]?.params ?? [], points: freq.length, re, im };
  });
  const variables = [{ name: "frequency", kind: "frequency" as const }, ...o.traces.map((t) => {
    const idx = resolveTrace(src, t);
    const v = idx !== null ? src.variables[idx] : null;
    const unit = v ? quantityUnit(v, "re") : "";
    return { name: t, kind: unit === "V" ? ("voltage" as const) : unit === "A" ? ("current" as const) : ("other" as const) };
  })];
  return {
    title,
    analysis: "ac",
    complex: true,
    logX: true,
    variables,
    runs,
    meta: { Plotname: "FFT", Flags: "complex forward log", Source: src.path ?? "", Window: o.window, Points: String(o.n) },
  };
}

/** Compute the spectra (one engine call per trace and run). */
export async function computeFft(doc: WaveformController, o: FftOptions): Promise<WaveDataset> {
  const ds = doc.ds;
  await doc.ensureLoaded(o.traces);
  const spectra: FftResponse[][] = [];
  for (const r of o.runs) {
    const row: FftResponse[] = [];
    for (const t of o.traces) {
      const idx = resolveTrace(ds, t);
      if (idx === null) throw new Error(`${t} is not in this dataset`);
      const s = doc.cache.get(r, idx, "re");
      const cut = sliceRange(s.x, s.y, o.t0, o.t1);
      row.push(await waveFft({ x: cut.x, y: cut.y, t0: o.t0, t1: o.t1, n: o.n, window: o.window, param: o.param, smooth: o.smooth, removeDc: o.removeDc }));
    }
    spectra.push(row);
  }
  const title = `FFT of ${o.traces.join(", ")}`;
  return fftDataset(ds, o, spectra, title);
}

/** Initial view of an FFT tab: magnitude only (no phase), every trace in one pane. */
export function fftInitialState(ds: WaveDataset): S.ViewState {
  let st = S.initialState();
  st = S.addTraces(st, ds.variables.slice(1).map((v) => v.name));
  return { ...st, panes: st.panes.map((p) => ({ ...p, phase: "none" as const, yScale: "db" as const })) };
}
