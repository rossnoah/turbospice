/**
 * Marching waveforms: accumulate the points a running simulation streams
 * into its results store (fetched incrementally through the bridge's
 * `liveWaveform`) into a growing `WaveDataset`.
 */
import type { AnalysisKind, VarKind, WaveDataset, WaveRun } from "../model/wave";

/** One incremental fetch: for each run, the points from `start` on. */
export interface LiveChunk {
  analysis: AnalysisKind;
  complex: boolean;
  variables: { name: string; kind: VarKind }[];
  runs: { params: [string, number][]; start: number; points: number; re: Float64Array[]; im?: Float64Array[] }[];
}

interface Growable {
  re: Float64Array[];
  im: Float64Array[] | null;
  len: number;
  params: [string, number][];
}

function grow(a: Float64Array, cap: number, len: number): Float64Array {
  const b = new Float64Array(cap);
  b.set(a.subarray(0, len));
  return b;
}

export class LiveDataset {
  private runs: Growable[] = [];
  private head: Pick<LiveChunk, "analysis" | "complex" | "variables"> | null = null;
  /** Bumped whenever new points arrive. */
  version = 0;

  constructor(readonly path: string) {}

  /** Points held per run (what to send as `have`). */
  have(): number[] {
    return this.runs.map((r) => r.len);
  }

  totalPoints(): number {
    return this.runs.reduce((n, r) => n + r.len, 0);
  }

  /** Merge a chunk; returns true if it added points or runs. */
  add(c: LiveChunk): boolean {
    if (this.head && (this.head.variables.length !== c.variables.length || this.head.complex !== c.complex)) {
      // A different run started writing the store: start over.
      this.runs = [];
    }
    this.head = { analysis: c.analysis, complex: c.complex, variables: c.variables };
    let changed = false;
    c.runs.forEach((r, i) => {
      let g = this.runs[i];
      if (!g) {
        const cap = Math.max(1024, r.start + r.points);
        g = {
          re: c.variables.map(() => new Float64Array(cap)),
          im: c.complex ? c.variables.map(() => new Float64Array(cap)) : null,
          len: 0,
          params: r.params,
        };
        this.runs[i] = g;
        changed = true;
      }
      if (r.points === 0 || r.start !== g.len) return;
      const need = g.len + r.points;
      if (need > g.re[0].length) {
        const cap = Math.max(need, g.re[0].length * 2);
        g.re = g.re.map((a) => grow(a, cap, g.len));
        if (g.im) g.im = g.im.map((a) => grow(a, cap, g.len));
      }
      r.re.forEach((col, v) => g.re[v].set(col, g.len));
      if (g.im && r.im) r.im.forEach((col, v) => g.im![v].set(col, g.len));
      g.len = need;
      changed = true;
    });
    if (changed) this.version++;
    return changed;
  }

  /**
   * The data so far. `xEnd` (the analysis' end, if known) fixes the X axis
   * so traces march across a stable plot instead of rescaling every frame.
   */
  dataset(xEnd: number | null): WaveDataset | null {
    const h = this.head;
    if (!h || !this.runs.some((r) => r.len > 0)) return null;
    const runs: WaveRun[] = this.runs.map((g) => ({
      params: g.params,
      points: g.len,
      re: g.re.map((a) => a.subarray(0, g.len)),
      im: g.im ? g.im.map((a) => a.subarray(0, g.len)) : undefined,
    }));
    const x0 = runs[0].points ? runs[0].re[0][0] : 0;
    const logX = h.analysis === "ac" || h.analysis === "noise";
    return {
      title: "",
      analysis: h.analysis,
      complex: h.complex,
      logX,
      variables: h.variables,
      runs,
      meta: {},
      path: this.path,
      xSpan: xEnd !== null && Number.isFinite(xEnd) && xEnd > x0 ? { min: x0, max: xEnd } : undefined,
    };
  }

  /**
   * Estimate where the X axis ends: the end of the first finished run when
   * stepping, else extrapolated from the progress fraction.
   */
  estimateXEnd(fraction: number, x: number): number | null {
    const first = this.runs[0];
    if (!first || first.len === 0) return null;
    if (this.runs.length > 1) return first.re[0][first.len - 1];
    if (fraction > 0.01 && fraction < 1 && Number.isFinite(x)) {
      const x0 = first.re[0][0];
      // Progress is linear in x for .tran; for log sweeps it is linear in log(x).
      if (this.head?.analysis === "ac" && x0 > 0 && x > x0) return x0 * Math.pow(x / x0, 1 / fraction);
      return x0 + (x - x0) / fraction;
    }
    return null;
  }
}

interface LiveHeader {
  analysis: AnalysisKind;
  complex: boolean;
  variables: { name: string; kind: VarKind }[];
  runs: { params: [string, number][]; points: number; start: number }[];
}

/** Decode a live TSWV buffer (`app/src-tauri/src/wave.rs::encode_live`). */
export function decodeLiveChunk(buf: ArrayBuffer): LiveChunk {
  const dv = new DataView(buf);
  const jsonLen = dv.getUint32(8, true);
  const h = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 12, jsonLen))) as LiveHeader;
  let off = Math.ceil((12 + jsonLen) / 8) * 8;
  const nv = h.variables.length;
  const runs = h.runs.map((r) => {
    const re: Float64Array[] = [];
    const im: Float64Array[] = [];
    if (r.points > 0) {
      for (let v = 0; v < nv; v++) {
        re.push(new Float64Array(buf.slice(off, off + r.points * 8)));
        off += r.points * 8;
        if (h.complex) {
          im.push(new Float64Array(buf.slice(off, off + r.points * 8)));
          off += r.points * 8;
        }
      }
    }
    return { params: r.params, start: r.start, points: r.points, re, im: h.complex ? im : undefined };
  });
  return { analysis: h.analysis, complex: h.complex, variables: h.variables, runs };
}
