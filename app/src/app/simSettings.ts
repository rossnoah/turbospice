/**
 * Simulation defaults (Settings › Simulator): solver options, `.save`
 * defaults, output format and the marching-waveforms switch. They reach the
 * engine as default `.options` lines and save flags on every run; anything
 * the netlist sets itself wins (see `tspice_session::prep`).
 */
import type { RunOptions, SaveDefaults } from "../bridge/engine";
import { parseSpiceNumber } from "../schematic/analysis";
import { Store } from "../util/store";

export type IntegrationMethod = "default" | "trap" | "modtrap" | "gear";

/** Tolerances and limits, kept as typed text ("" = the engine's default). */
export interface SimTolerances {
  reltol: string;
  abstol: string;
  vntol: string;
  chgtol: string;
  trtol: string;
  gmin: string;
}

export interface SimSettings {
  method: IntegrationMethod;
  tol: SimTolerances;
  /** Skip the direct Newton step of the DC solution (`noopiter`). */
  noopiter: boolean;
  /** Skip gmin stepping when the direct solve fails (`gminsteps=0`). */
  skipGmin: boolean;
  /** Skip source stepping (`srcsteps=0`). */
  skipSource: boolean;
  /** Worker threads (0 = automatic). */
  threads: number;
  save: SaveDefaults;
  /** Compress transient data in the `.raw` (off writes `plotwinsize=0`). */
  compress: boolean;
  /** Write the `.raw` in ASCII. */
  ascii: boolean;
  /** Folder for `.raw`/`.log` files ("" = next to the schematic or netlist). */
  outDir: string;
  /** Show traces while the simulation runs. */
  marching: boolean;
}

export const DEFAULT_SIM_SETTINGS: SimSettings = {
  method: "default",
  tol: { reltol: "", abstol: "", vntol: "", chgtol: "", trtol: "", gmin: "" },
  noopiter: false,
  skipGmin: false,
  skipSource: false,
  threads: 0,
  save: { device_currents: true, subckt_voltages: false, subckt_currents: false },
  compress: true,
  ascii: false,
  outDir: "",
  marching: true,
};

/** Hints shown next to each tolerance (the engine's defaults). */
export const TOLERANCE_INFO: { key: keyof SimTolerances; label: string; def: string; hint: string }[] = [
  { key: "reltol", label: "Reltol", def: "0.001", hint: "Relative error allowed per step" },
  { key: "abstol", label: "Abstol", def: "1e-12", hint: "Absolute current error (A)" },
  { key: "vntol", label: "Volttol", def: "1e-6", hint: "Absolute voltage error (V)" },
  { key: "chgtol", label: "Chgtol", def: "1e-14", hint: "Absolute charge error (C)" },
  { key: "trtol", label: "Trtol", def: "1", hint: "Truncation error overestimate factor" },
  { key: "gmin", label: "Gmin", def: "1e-12", hint: "Conductance across every junction (S)" },
];

const KEY = "tspice.simSettings.v1";

function load(): SimSettings {
  try {
    const raw = typeof localStorage !== "undefined" ? localStorage.getItem(KEY) : null;
    if (raw) {
      const p = JSON.parse(raw) as Partial<SimSettings>;
      return { ...DEFAULT_SIM_SETTINGS, ...p, tol: { ...DEFAULT_SIM_SETTINGS.tol, ...p.tol }, save: { ...DEFAULT_SIM_SETTINGS.save, ...p.save } };
    }
  } catch {
    /* corrupt: defaults */
  }
  return structuredClone(DEFAULT_SIM_SETTINGS);
}

export const simSettings = new Store<SimSettings>(load());

simSettings.subscribe(() => {
  try {
    localStorage.setItem(KEY, JSON.stringify(simSettings.get()));
  } catch {
    /* storage unavailable */
  }
});

export function updateSimSettings(patch: Partial<SimSettings>): void {
  simSettings.set({ ...simSettings.get(), ...patch });
}

export function resetSimSettings(): void {
  simSettings.set(structuredClone(DEFAULT_SIM_SETTINGS));
}

/** A tolerance field is valid when empty (default) or a positive number. */
export function toleranceValid(text: string): boolean {
  const t = text.trim();
  if (!t) return true;
  const v = parseSpiceNumber(t);
  return v !== null && v > 0;
}

/** The `.options` line(s) these settings add to every run (empty: none). */
export function defaultLines(s: SimSettings): string[] {
  const opts: string[] = [];
  if (s.method !== "default") opts.push(`method=${s.method}`);
  for (const t of TOLERANCE_INFO) {
    const v = s.tol[t.key].trim();
    if (v && toleranceValid(v)) opts.push(`${t.key}=${v}`);
  }
  if (s.noopiter) opts.push("noopiter");
  if (s.skipGmin) opts.push("gminsteps=0");
  if (s.skipSource) opts.push("srcsteps=0");
  if (s.threads > 0) opts.push(`threads=${Math.floor(s.threads)}`);
  if (!s.compress) opts.push("plotwinsize=0");
  return opts.length ? [`.options ${opts.join(" ")}`] : [];
}

/** True when the save defaults differ from what the engine keeps anyway. */
function customSaves(s: SaveDefaults): boolean {
  const d = DEFAULT_SIM_SETTINGS.save;
  return s.device_currents !== d.device_currents || s.subckt_voltages !== d.subckt_voltages || s.subckt_currents !== d.subckt_currents;
}

/** Run options for the engine from these settings. */
export function runOptionsFrom(s: SimSettings): RunOptions {
  return {
    defaultLines: defaultLines(s),
    saveDefaults: customSaves(s.save) ? s.save : null,
    ascii: s.ascii,
    outDir: s.outDir.trim() || null,
  };
}

/** Whether these settings change anything about a run. */
export function isCustomized(s: SimSettings): boolean {
  return defaultLines(s).length > 0 || customSaves(s.save) || s.ascii || !!s.outDir.trim();
}
