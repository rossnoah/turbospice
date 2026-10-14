/**
 * Settings › Simulator: solver defaults, `.save` defaults and output files
 * (marching waveforms are switched in Settings › Waveforms). Everything here becomes default `.options`/save flags
 * for each run; the netlist's own `.options`/`.save` lines still win.
 */
import type { JSX } from "react";
import { bridge, isWeb } from "../bridge";
import { modOf, PrefChecks, PrefGroup, PrefRow, PrefSelect, type PrefOption } from "../settings/prefs";
import { useStore } from "../util/store";
import { DEFAULT_SIM_SETTINGS, defaultLines, simSettings, TOLERANCE_INFO, toleranceValid, updateSimSettings, type IntegrationMethod, type SimSettings } from "./simSettings";

const METHODS: PrefOption<IntegrationMethod>[] = [
  { value: "default", label: "Default (trapezoidal)", tip: "Matches LTspice's default" },
  { value: "trap", label: "Trapezoidal", tip: "Accurate; may ring on stiff circuits" },
  { value: "modtrap", label: "Modified trap", tip: "Trapezoidal with ringing damped" },
  { value: "gear", label: "Gear", tip: "Most stable; slightly damps oscillation" },
];

const THREADS: PrefOption<number>[] = [{ value: 0, label: "Automatic" }, ...[1, 2, 4, 8, 16].map((n) => ({ value: n, label: String(n) }))];

/** The Simulation settings (the `.options`/`.save` lines it adds are in `data-options`). */
export function SimulationPane(): JSX.Element {
  const s = useStore(simSettings);
  const set = (patch: Partial<SimSettings>) => updateSimSettings(patch);
  const d = DEFAULT_SIM_SETTINGS;
  const m = modOf(s, d, set);
  const save = modOf(s.save, d.save, (p) => set({ save: { ...simSettings.get().save, ...p } }));
  const tolChanged = TOLERANCE_INFO.filter((t) => s.tol[t.key].trim() !== "");
  return (
    <div className="pf" data-testid="simulation-pane" data-options={defaultLines(s).join("  ")}>
      <PrefGroup title="Solver" tip="Defaults for every run; a netlist's own .options win">
        <PrefRow label="Integration method" keywords="spice trapezoidal gear modified trap" mod={m("method", "Trapezoidal")}>
          <PrefSelect<IntegrationMethod> label="Integration method" value={s.method} options={METHODS} onChange={(method) => set({ method })} />
        </PrefRow>
        {/* The browser build's engine runs on one thread. */}
        {!isWeb && (
          <PrefRow label="Threads" mod={m("threads", "Automatic")}>
            <PrefSelect<number> label="Threads" value={s.threads} onChange={(threads) => set({ threads })} options={THREADS} />
          </PrefRow>
        )}
        <PrefChecks
          label="Convergence aids"
          keywords="spice operating point dc"
          items={[
            { label: "Direct Newton iteration", tip: "Off: noopiter", keywords: "noopiter", checked: !s.noopiter, onChange: (v) => set({ noopiter: !v }), mod: m("noopiter") },
            { label: "Gmin stepping", tip: "Off: gminsteps=0", keywords: "gminsteps", checked: !s.skipGmin, onChange: (v) => set({ skipGmin: !v }), mod: m("skipGmin") },
            { label: "Source stepping", tip: "Off: srcsteps=0", keywords: "srcsteps", checked: !s.skipSource, onChange: (v) => set({ skipSource: !v }), mod: m("skipSource") },
          ]}
        />
        <PrefRow
          label="Tolerances"
          keywords={`spice ${TOLERANCE_INFO.map((t) => `${t.key} ${t.label}`).join(" ")}`}
          mod={{
            changed: tolChanged.length > 0,
            reset: () => set({ tol: structuredClone(d.tol) }),
            def: tolChanged.length === 1 ? `${tolChanged[0].key}=${tolChanged[0].def}` : "engine defaults",
          }}
        >
          <span className="pf-tol">
            {TOLERANCE_INFO.map((t) => {
              const v = s.tol[t.key];
              const ok = toleranceValid(v);
              return (
                <label key={t.key} title={`${t.hint} (default ${t.def})`}>
                  <span>{t.key}</span>
                  <input
                    className={`ts-input mono num${ok ? "" : " invalid"}`}
                    value={v}
                    placeholder={t.def}
                    aria-label={t.label}
                    aria-invalid={!ok || undefined}
                    spellCheck={false}
                    onChange={(e) => set({ tol: { ...s.tol, [t.key]: e.target.value } })}
                  />
                </label>
              );
            })}
          </span>
        </PrefRow>
      </PrefGroup>

      <PrefGroup title="Output">
        <PrefChecks
          label="Save when no .save"
          tip="Vectors written when the netlist has no .save"
          keywords="save defaults"
          items={[
            { label: "Device currents", tip: "I(R1), Ic(Q1)", testId: "sp-save-dev", checked: s.save.device_currents, onChange: (device_currents) => set({ save: { ...s.save, device_currents } }), mod: save("device_currents") },
            { label: "Subcircuit node voltages", tip: "V(x1:n001)", testId: "sp-save-subv", checked: s.save.subckt_voltages, onChange: (subckt_voltages) => set({ save: { ...s.save, subckt_voltages } }), mod: save("subckt_voltages") },
            { label: "Subcircuit device currents", tip: "I(x1:R2)", testId: "sp-save-subi", checked: s.save.subckt_currents, onChange: (subckt_currents) => set({ save: { ...s.save, subckt_currents } }), mod: save("subckt_currents") },
          ]}
        />
        <PrefChecks
          label="Raw files"
          keywords="compression results"
          items={[
            { label: "Compress transient data", tip: "Off: plotwinsize=0", keywords: "plotwinsize compression", checked: s.compress, onChange: (compress) => set({ compress }), mod: m("compress") },
            { label: "ASCII .raw files", checked: s.ascii, onChange: (ascii) => set({ ascii }), mod: m("ascii") },
          ]}
        />
        <PrefRow label="Results folder" keywords="results output raw log directory" mod={m("outDir", "next to the input file")}>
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

/** The `.options` line these settings add to every run, for the Settings footer. */
export function SimOptionsLine(): JSX.Element {
  const lines = defaultLines(useStore(simSettings));
  return (
    <span className={lines.length ? "pf-options" : "pf-options none"} title="Added to every run; the netlist's own .options win" data-testid="sim-options-line">
      {lines.length ? lines.join("  ") : "No .options added"}
    </span>
  );
}
