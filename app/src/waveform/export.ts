/** Export traces as delimited text (one block per run). */
import type { WaveDataset } from "../model/wave";
import { dB, phaseDeg, resolveTrace, runLabel } from "./data";
import { selectedRuns } from "./plotmodel";
import type { ViewState } from "./state";

export interface ExportOptions {
  /** Trace names or expressions. */
  traces: string[];
  /** Runs to write. */
  runs: number[];
  /** Complex data: magnitude (dB) and phase (°), or real and imaginary parts. */
  complex: "polar" | "cartesian";
  sep: string;
}

/** The plotted traces (unique, resolvable), in pane order. */
export function plottedTraces(ds: WaveDataset, s: ViewState): string[] {
  const out: string[] = [];
  const seen = new Set<number>();
  for (const p of s.panes)
    for (const t of p.traces) {
      const i = resolveTrace(ds, t.name);
      if (i !== null && !seen.has(i)) {
        seen.add(i);
        out.push(t.name);
      }
    }
  return out;
}

export function exportData(ds: WaveDataset, o: ExportOptions): string {
  const idx: number[] = [];
  const names: string[] = [];
  for (const t of o.traces) {
    const i = resolveTrace(ds, t);
    if (i !== null && !idx.includes(i)) {
      idx.push(i);
      names.push(ds.variables[i].name);
    }
  }
  const sep = o.sep;
  const header = [ds.variables[0]?.name ?? "x"];
  for (const n of names) header.push(...(ds.complex ? (o.complex === "polar" ? [`${n} (dB)`, `${n} (°)`] : [`re(${n})`, `im(${n})`]) : [n]));
  const lines: string[] = [header.join(sep)];
  for (const r of o.runs) {
    const run = ds.runs[r];
    if (!run) continue;
    if (ds.runs.length > 1) lines.push(`Step Information: ${runLabel(run.params, r)} (Run: ${r + 1}/${ds.runs.length})`);
    for (let p = 0; p < run.points; p++) {
      const row = [String(run.re[0][p])];
      for (const i of idx) {
        if (ds.complex) {
          const re = run.re[i][p];
          const im = run.im?.[i][p] ?? 0;
          if (o.complex === "polar") row.push(String(dB(re, im)), String(phaseDeg(re, im)));
          else row.push(String(re), String(im));
        } else row.push(String(run.re[i][p]));
      }
      lines.push(row.join(sep));
    }
  }
  return lines.join("\n") + "\n";
}

/** Plotted traces of the selected runs (polar for complex data). */
export function exportCsv(ds: WaveDataset, s: ViewState, sep = "\t"): string {
  return exportData(ds, { traces: plottedTraces(ds, s), runs: selectedRuns(ds, s), complex: "polar", sep });
}
