/**
 * Settings › Simulator: solver defaults, `.save` defaults, output files and
 * marching waveforms. Everything here becomes default `.options`/save flags
 * for each run; the netlist's own `.options`/`.save` lines still win.
 */
import { RotateCcw } from "lucide-react";
import type { JSX } from "react";
import { bridge } from "../bridge";
import { useStore } from "../util/store";
import {
  defaultLines,
  resetSimSettings,
  simSettings,
  TOLERANCE_INFO,
  toleranceValid,
  updateSimSettings,
  type IntegrationMethod,
  type SimSettings,
} from "./simSettings";
import "./simulationPane.css";

const METHODS: { id: IntegrationMethod; label: string; hint: string }[] = [
  { id: "default", label: "Default", hint: "Trapezoidal, as LTspice" },
  { id: "trap", label: "Trapezoidal", hint: "Accurate; may ring on stiff circuits" },
  { id: "modtrap", label: "Modified trap", hint: "Trapezoidal with ringing damped" },
  { id: "gear", label: "Gear", hint: "Most stable; slightly damps oscillation" },
];

function Check(props: { checked: boolean; onChange: (v: boolean) => void; label: string; hint?: string; id?: string }): JSX.Element {
  return (
    <label className="ts-check sp-check" data-testid={props.id}>
      <input type="checkbox" checked={props.checked} onChange={(e) => props.onChange(e.target.checked)} />
      <span>{props.label}</span>
      {props.hint && <span className="sp-hint">{props.hint}</span>}
    </label>
  );
}

/** The Simulation settings pane. */
export function SimulationPane(): JSX.Element {
  const s = useStore(simSettings);
  const set = (patch: Partial<SimSettings>) => updateSimSettings(patch);
  const lines = defaultLines(s);
  return (
    <div className="sp-root" data-testid="simulation-pane">
      <div className="sp-head">
        <h3>Simulation defaults</h3>
        <button className="ts-btn" onClick={resetSimSettings} title="Put every simulation setting back to its default">
          <RotateCcw size={13} /> Reset to defaults
        </button>
      </div>
      <p className="ts-hint">These apply to every run. Anything a netlist sets itself with <code>.options</code> or <code>.save</code> takes priority.</p>

      <div className="sp-grid">
        <section className="sp-group">
          <h4>Integration method</h4>
          <div className="sp-radios" role="radiogroup" aria-label="Integration method">
            {METHODS.map((m) => (
              <label key={m.id} className="sp-radio">
                <input type="radio" name="sp-method" checked={s.method === m.id} onChange={() => set({ method: m.id })} />
                <span>{m.label}</span>
                <span className="sp-hint">{m.hint}</span>
              </label>
            ))}
          </div>
          <h4>DC operating point</h4>
          <Check checked={s.noopiter} onChange={(noopiter) => set({ noopiter })} label="Skip the direct Newton solve" hint="noopiter" />
          <Check checked={s.skipGmin} onChange={(skipGmin) => set({ skipGmin })} label="Skip gmin stepping" hint="gminsteps=0" />
          <Check checked={s.skipSource} onChange={(skipSource) => set({ skipSource })} label="Skip source stepping" hint="srcsteps=0" />
          <h4>Engine</h4>
          <label className="sp-field">
            <span>Threads</span>
            <select className="ts-input" value={s.threads} onChange={(e) => set({ threads: Number(e.target.value) })}>
              <option value={0}>Automatic</option>
              {[1, 2, 4, 8, 16].map((n) => (
                <option key={n} value={n}>
                  {n}
                </option>
              ))}
            </select>
          </label>
        </section>

        <section className="sp-group">
          <h4>Tolerances</h4>
          <div className="sp-tols">
            {TOLERANCE_INFO.map((t) => {
              const v = s.tol[t.key];
              const ok = toleranceValid(v);
              return (
                <label key={t.key} className="sp-tol" title={t.hint}>
                  <span className="sp-tol-name">{t.label}</span>
                  <input
                    className={`ts-input mono${ok ? "" : " invalid"}`}
                    value={v}
                    placeholder={t.def}
                    aria-label={t.label}
                    aria-invalid={!ok || undefined}
                    spellCheck={false}
                    onChange={(e) => set({ tol: { ...s.tol, [t.key]: e.target.value } })}
                  />
                  <span className="sp-hint">{t.hint}</span>
                </label>
              );
            })}
          </div>
        </section>

        <section className="sp-group">
          <h4>Save defaults</h4>
          <p className="sp-note">Which vectors go into the results when the netlist has no <code>.save</code>.</p>
          <Check id="sp-save-dev" checked={s.save.device_currents} onChange={(device_currents) => set({ save: { ...s.save, device_currents } })} label="Save device currents" hint="I(R1), Ic(Q1)" />
          <Check id="sp-save-subv" checked={s.save.subckt_voltages} onChange={(subckt_voltages) => set({ save: { ...s.save, subckt_voltages } })} label="Save subcircuit node voltages" hint="V(x1:n001)" />
          <Check id="sp-save-subi" checked={s.save.subckt_currents} onChange={(subckt_currents) => set({ save: { ...s.save, subckt_currents } })} label="Save subcircuit device currents" hint="I(x1:R2)" />
        </section>

        <section className="sp-group">
          <h4>Results files</h4>
          <Check checked={s.compress} onChange={(compress) => set({ compress })} label="Compress transient data" hint="off: plotwinsize=0" />
          <Check checked={s.ascii} onChange={(ascii) => set({ ascii })} label="Write .raw files as ASCII" />
          <label className="sp-field wide">
            <span>Folder for .raw and .log files</span>
            <div className="ts-row">
              <input className="ts-input mono" value={s.outDir} placeholder="Next to the schematic or netlist" onChange={(e) => set({ outDir: e.target.value })} />
              <button
                className="ts-btn"
                onClick={async () => {
                  const p = await bridge.openDialog({ title: "Folder for simulation results" });
                  if (p?.[0]) set({ outDir: p[0] });
                }}
              >
                Browse…
              </button>
            </div>
          </label>
          <h4>While running</h4>
          <Check checked={s.marching} onChange={(marching) => set({ marching })} label="Marching waveforms" hint="Plot traces as they are computed" />
        </section>
      </div>
      <div className="sp-preview" aria-label="Options added to each run">
        <span>Added to each run:</span>
        <code>{lines.length ? lines.join("  ") : "nothing (engine defaults)"}</code>
      </div>
    </div>
  );
}
