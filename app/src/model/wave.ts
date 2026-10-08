/**
 * Waveform dataset as seen by the UI. Mirrors the engine contract
 * `tspice_wave::dataset::Dataset` (crates/tspice-wave/src/dataset.rs), but
 * column-major in typed arrays so millions of points stay cheap.
 */

export type AnalysisKind = "op" | "tran" | "ac" | "dc" | "noise" | "tf";

export type VarKind = "time" | "frequency" | "voltage" | "device_current" | "current" | "other";

/** Suffix of reference vectors added by "Compare with LTspice" (drawn dashed). */
export const REF_SUFFIX = " [LTspice]";

export interface WaveVariable {
  /** LTspice naming: `time`, `frequency`, `V(out)`, `I(R1)`, `Ix(u1:out)`. */
  name: string;
  kind: VarKind;
}

export interface WaveRun {
  /** `.step` assignments for this run, e.g. `[["r", 1000]]`. Empty if not stepped. */
  params: [string, number][];
  points: number;
  /** `re[var][point]`. Variable 0 is the independent axis (time/frequency/sweep). */
  re: Float64Array[];
  /** Imaginary parts for complex (AC) data, same shape as `re`. */
  im?: Float64Array[];
}

export interface WaveDataset {
  title: string;
  analysis: AnalysisKind;
  complex: boolean;
  /** Axis is logarithmically spaced (`.ac dec`, noise). */
  logX: boolean;
  variables: WaveVariable[];
  runs: WaveRun[];
  meta: Record<string, string>;
  /** Source file, if any. */
  path?: string;
  /** While a simulation is still running: the full X range it will cover. */
  xSpan?: { min: number; max: number };
  /**
   * Big files opened lazily: only the axis (variable 0) is loaded at first;
   * other variables have empty arrays until `load` fetches them.
   */
  lazy?: WaveLazy;
}

export interface WaveLazy {
  /** Variables whose data is present. */
  loaded: Set<number>;
  /** Fetch variables into every run (resolves when they are present). */
  load(vars: number[]): Promise<void>;
}

/**
 * A vector name without the netlister's `X§` instance marker: a schematic's
 * `X1` is netlisted as `X§X1` (re/docs/formats/netlist-and-log.md A.4), and
 * the engine names its pin currents `Ix(x§x1:in)`. People (and the probe,
 * `schematic/probe.ts`) know it as `Ix(x1:in)`, the form LTspice's own
 * `.raw` files use for subcircuit instances (`Ix(u1:OUT)`, formats/raw.md).
 */
export function cleanVectorName(name: string): string {
  return name.includes("§") ? name.replace(/(^|[(:,\s])x§/gi, "$1") : name;
}

/** Clean every variable name in place (see `cleanVectorName`); returns the same object. */
export function cleanVariableNames<T extends { variables: WaveVariable[] }>(ds: T): T {
  for (const v of ds.variables) v.name = cleanVectorName(v.name);
  return ds;
}

export function analysisFromPlotname(plotname: string): AnalysisKind {
  const p = plotname.toLowerCase();
  if (p.startsWith("transient")) return "tran";
  if (p.startsWith("ac ") || p.startsWith("frequency response")) return "ac";
  if (p.startsWith("dc ")) return "dc";
  if (p.startsWith("noise")) return "noise";
  if (p.startsWith("transfer")) return "tf";
  return "op";
}

export function varKindFromType(t: string): VarKind {
  switch (t) {
    case "time":
    case "frequency":
    case "voltage":
    case "current":
      return t;
    case "device_current":
    case "subckt_current":
      return "device_current";
    default:
      return "other";
  }
}
