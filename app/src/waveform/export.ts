/** Export plotted traces as delimited text (one block per selected run). */
import type { WaveDataset } from "../model/wave";
import { dB, phaseDeg, resolveTrace, runLabel } from "./data";
import { selectedRuns } from "./plotmodel";
import type { ViewState } from "./state";

export function exportCsv(ds: WaveDataset, s: ViewState, sep = "\t"): string {
  const names: string[] = [];
  const idx: number[] = [];
  for (const p of s.panes)
    for (const t of p.traces) {
      const i = resolveTrace(ds, t.name);
      if (i !== null && !idx.includes(i)) {
        idx.push(i);
        names.push(ds.variables[i].name);
      }
    }
  const header = [ds.variables[0]?.name ?? "x"];
  for (const n of names) header.push(...(ds.complex ? [`${n} dB`, `${n} phase`] : [n]));
  const lines: string[] = [header.join(sep)];
  const runs = selectedRuns(ds, s);
  for (const r of runs) {
    const run = ds.runs[r];
    if (ds.runs.length > 1) lines.push(`Step Information: ${runLabel(run.params, r)}`);
    for (let p = 0; p < run.points; p++) {
      const row = [String(run.re[0][p])];
      for (const i of idx) {
        if (ds.complex) {
          const re = run.re[i][p];
          const im = run.im?.[i][p] ?? 0;
          row.push(String(dB(re, im)), String(phaseDeg(re, im)));
        } else row.push(String(run.re[i][p]));
      }
      lines.push(row.join(sep));
    }
  }
  return lines.join("\n") + "\n";
}
