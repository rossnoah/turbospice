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
  /**
   * Digital signals of `.digital` logic as change lists (the engine's
   * `Run::digital`). The same signals are also among the variables as
   * analog-equivalent `D(net)` vectors sampled at the time points.
   */
  digital?: WaveDigital[];
}

/**
 * Change list of one digital signal (`tspice_wave::dataset::DigitalTrace`):
 * a bit net (`width` 1) or a bus. Values are 4-state words in the Verilog
 * `aval`/`bval` encoding: per bit (a, b) = (0, 0) is 0, (1, 0) is 1,
 * (0, 1) is Z and (1, 1) is X; bit 0 is the least significant.
 */
export interface WaveDigital {
  /** `D(clk)`, `D(q)` for a bus `q[3:0]`, `D(q[2])` for one of its bits. */
  name: string;
  width: number;
  /** A bus's bit signals, most significant first (empty for a bit). */
  bits: string[];
  /** Change times, ascending; the first is the value at the start. */
  t: Float64Array;
  a: BigUint64Array;
  b: BigUint64Array;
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
 * A vector name without the netlister's `§` instance markers. A schematic part
 * whose InstName doesn't start with its prefix letter is netlisted with one
 * (`X1` → `X§X1`, `Load` → `R§Load`; re/docs/formats/netlist-and-log.md A.4,
 * asc.md), and the engine keeps it in result names: `Ix(x§x1:in)`,
 * `I(R§Load)`, `L§T1:flux`. LTspice's `.raw` drops it (`Ix(x1:in)`,
 * `I(Load)`, `T1:flux`; oracle run of LTspice 26.1.1), and that is the name
 * people, the probe (`schematic/probe.ts`) and saved plots use.
 */
export function cleanVectorName(name: string): string {
  return name.includes("§") ? name.replace(/(^|[(:,\s])[a-z]§/gi, "$1") : name;
}

/** A netlist element name as results call it: `R§Load` → `Load`, `X§U1` → `U1`, `R1` → `R1`. */
export function resultElementName(element: string): string {
  return element.replace(/^[a-z]§/i, "");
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
