/**
 * Settings › Simulator: solver defaults, `.save` defaults and output files
 * (marching waveforms are switched in Settings › Waveforms). Everything here becomes default `.options`/save flags
 * for each run; the netlist's own `.options`/`.save` lines still win.
 */
import type { JSX } from "react";
import { bridge, isWeb } from "../bridge";
import { PrefGroup, PrefRow, PrefSelect, PrefSwitch } from "../settings/prefs";
import { useStore } from "../util/store";
import { defaultLines, simSettings, TOLERANCE_INFO, toleranceValid, updateSimSettings, type IntegrationMethod, type SimSettings } from "./simSettings";

const METHODS: { value: IntegrationMethod; label: string; tip: string }[] = [
  { value: "default", label: "Default (trapezoidal)", tip: "Matches LTspice's default" },
  { value: "trap", label: "Trapezoidal", tip: "Accurate; may ring on stiff circuits" },
  { value: "modtrap", label: "Modified trap", tip: "Trapezoidal with ringing damped" },
  { value: "gear", label: "Gear", tip: "Most stable; slightly damps oscillation" },
];

/** The Simulation settings pane (the `.options`/`.save` lines it adds are in `data-options`). */
export function SimulationPane(): JSX.Element {
  const s = useStore(simSettings);
  const set = (patch: Partial<SimSettings>) => updateSimSettings(patch);
  return (
    <div className="pf" data-testid="simulation-pane" data-options={defaultLines(s).join("  ")}>
      <PrefGroup title="Solver" tip="Defaults for every run; a netlist's own .options win">
        <PrefRow label="Integration method">
          <PrefSelect<IntegrationMethod> label="Integration method" value={s.method} options={METHODS} onChange={(method) => set({ method })} />
        </PrefRow>
        {/* The browser build's engine runs on one thread. */}
        {!isWeb && (
          <PrefRow label="Threads">
            <PrefSelect<number>
              label="Threads"
              value={s.threads}
              onChange={(threads) => set({ threads })}
              options={[{ value: 0, label: "Automatic" }, ...[1, 2, 4, 8, 16].map((n) => ({ value: n, label: String(n) }))]}
            />
          </PrefRow>
        )}
        <PrefSwitch label="Direct Newton iteration" tip="Off: noopiter" checked={!s.noopiter} onChange={(v) => set({ noopiter: !v })} />
        <PrefSwitch label="Gmin stepping" tip="Off: gminsteps=0" checked={!s.skipGmin} onChange={(v) => set({ skipGmin: !v })} />
        <PrefSwitch label="Source stepping" tip="Off: srcsteps=0" checked={!s.skipSource} onChange={(v) => set({ skipSource: !v })} />
      </PrefGroup>

      <PrefGroup title="Tolerances" cols={2}>
        {TOLERANCE_INFO.map((t) => {
          const v = s.tol[t.key];
          const ok = toleranceValid(v);
          return (
            <PrefRow key={t.key} label={t.label} tip={t.hint}>
              <input
                className={`ts-input mono${ok ? "" : " invalid"}`}
                style={{ width: 96 }}
                value={v}
                placeholder={t.def}
                aria-label={t.label}
                aria-invalid={!ok || undefined}
                spellCheck={false}
                onChange={(e) => set({ tol: { ...s.tol, [t.key]: e.target.value } })}
              />
            </PrefRow>
          );
        })}
      </PrefGroup>

      <PrefGroup title="Save" tip="Vectors written when the netlist has no .save">
        <PrefSwitch testId="sp-save-dev" label="Device currents" tip="I(R1), Ic(Q1)" checked={s.save.device_currents} onChange={(device_currents) => set({ save: { ...s.save, device_currents } })} />
        <PrefSwitch testId="sp-save-subv" label="Subcircuit node voltages" tip="V(x1:n001)" checked={s.save.subckt_voltages} onChange={(subckt_voltages) => set({ save: { ...s.save, subckt_voltages } })} />
        <PrefSwitch testId="sp-save-subi" label="Subcircuit device currents" tip="I(x1:R2)" checked={s.save.subckt_currents} onChange={(subckt_currents) => set({ save: { ...s.save, subckt_currents } })} />
      </PrefGroup>

      <PrefGroup title="Results">
        <PrefSwitch label="Compress transient data" tip="Off: plotwinsize=0" checked={s.compress} onChange={(compress) => set({ compress })} />
        <PrefSwitch label="ASCII .raw files" checked={s.ascii} onChange={(ascii) => set({ ascii })} />
        <PrefRow label="Results folder" wide>
          <input className="ts-input mono path" value={s.outDir} placeholder="Next to the input file" aria-label="Results folder" onChange={(e) => set({ outDir: e.target.value })} />
          <button
            className="ts-btn"
            onClick={async () => {
              const p = await bridge.openDialog({ title: "Folder for simulation results", directory: true });
              if (p?.[0]) set({ outDir: p[0] });
            }}
          >
            Browse…
          </button>
        </PrefRow>
      </PrefGroup>
    </div>
  );
}
