/**
 * The "Simulation results" card shown in the component editors and the
 * Properties panel: RMS/peak current, peak voltage and average power from
 * the last transient (or the `.op` values), with a Plot link per value.
 */
import { Activity, LineChart } from "lucide-react";
import { useMemo, useState, type JSX } from "react";
import { withExt } from "../bridge";
import { getAttr } from "../model/schematic";
import type { WaveDataset } from "../model/wave";
import { formatEng } from "../util/units";
import { WaveformController } from "../waveform";
import { workspace } from "../workspace/workspace";
import type { SchematicController } from "./controller";
import { opValue } from "./opData";
import { partExprs, partResults, type PartResults } from "./simResults";
import "./componentEditors.css";

/** The waveform view showing this schematic's results (opened by the last run). */
export function resultsView(ctrl: SchematicController): WaveformController | null {
  const root = ctrl.instance ? ctrl.instance.parent : ctrl;
  if (!root.path) return null;
  const raw = withExt(root.path, ".raw").toLowerCase();
  for (const d of workspace.allDocs()) {
    if (d instanceof WaveformController && d.path?.toLowerCase() === raw) return d;
  }
  return null;
}

export interface CardData {
  results: PartResults;
  wave: WaveformController | null;
}

/** Results for one placed part, from the open results view or the stored `.op` values. */
export function partResultsFor(ctrl: SchematicController, instId: string, runIndex = 0): CardData | null {
  const nets = ctrl.resultNets();
  const inst = ctrl.schematic.symbols.find((s) => s.id === instId);
  if (!nets || !inst) return null;
  const element = nets.elements.get(instId);
  if (!element) return null;
  const pinNames = nets.pinNames.get(instId) ?? [];
  const pinNets = nets.pinNets.get(instId) ?? [];
  const instName = getAttr(inst.attrs, "InstName");
  const wave = resultsView(ctrl);
  const ds: WaveDataset | null = wave?.ds ?? null;
  if (ds && (ds.analysis === "tran" || ds.analysis === "op")) {
    const r = partResults(ds, element, instName, pinNames, pinNets, runIndex);
    if (r) return { results: r, wave };
  }
  const op = ctrl.opData;
  if (!op) return null;
  const e = partExprs(element, instName, pinNames, pinNets);
  const rows: PartResults["rows"] = [];
  const iv = e.current ? opValue(op, e.current) : undefined;
  if (e.current && iv !== undefined) rows.push({ label: "Current", value: iv, unit: "A", expr: e.current });
  let vv: number | undefined;
  if (e.voltage) {
    const [a, b] = pinNets;
    const va = a === "0" ? 0 : opValue(op, `V(${a})`);
    const vb = b === "0" ? 0 : opValue(op, `V(${b})`);
    if (va !== undefined && vb !== undefined) {
      vv = va - vb;
      rows.push({ label: "Voltage across", value: vv, unit: "V", expr: e.voltage });
    }
  }
  if (e.power && iv !== undefined && vv !== undefined) rows.push({ label: "Power", value: iv * vv, unit: "W", expr: e.power });
  return rows.length ? { results: { analysis: "op", step: null, steps: 1, rows }, wave: null } : null;
}

export function SimResultsCard({ ctrl, instId, compact }: { ctrl: SchematicController; instId: string; compact?: boolean }): JSX.Element | null {
  const [run, setRun] = useState(0);
  const data = useMemo(() => partResultsFor(ctrl, instId, run), [ctrl, instId, run, ctrl.schematic, ctrl.opData]); // eslint-disable-line react-hooks/exhaustive-deps
  if (!data) return null;
  const { results, wave } = data;
  const plot = (expr: string) => {
    if (!wave) return;
    wave.addTraces([expr]);
    workspace.activate(wave.id);
  };
  return (
    <section className={`sr-card${compact ? " compact" : ""}`} aria-label="Simulation results">
      <header>
        <Activity size={13} className="sr-ic" />
        <span>Simulation results</span>
        <span className="sr-kind">{results.analysis === "op" ? "operating point" : "transient"}</span>
        {results.steps > 1 && (
          <select className="ts-input sr-step" value={run} aria-label="Step" onChange={(e) => setRun(Number(e.target.value))}>
            {Array.from({ length: results.steps }, (_, i) => (
              <option key={i} value={i}>
                {i === run && results.step ? results.step : `Step ${i + 1}`}
              </option>
            ))}
          </select>
        )}
      </header>
      <table>
        <tbody>
          {results.rows.map((r) => (
            <tr key={r.label}>
              <td className="sr-label">{r.label}</td>
              <td className="sr-val mono">{formatEng(r.value, r.unit, 4)}</td>
              <td className="sr-plot">
                {wave && results.analysis === "tran" && (
                  <button className="pp-link" title={`Plot ${r.expr}`} onClick={() => plot(r.expr)}>
                    <LineChart size={12} /> Plot
                  </button>
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      {results.step && <div className="sr-note">Values for {results.step}.</div>}
    </section>
  );
}
