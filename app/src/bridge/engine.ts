/**
 * Typed wrappers over the bridge's engine calls (`tspice_app_core::call`).
 * Schematic documents cross the boundary as `tspice-schematic` JSON and are
 * mapped to the editing model by `model/interop.ts`.
 */
import { fromRust, symbolFromRust, toRust } from "../model/interop";
import type { RsNetlistResult, RsNets, RsSchematic, RsSymbol } from "../model/rs";
import type { Schematic, SymbolDef } from "../model/schematic";
import { isShippedLibraryPath, type LibArgs } from "../settings/settings";
import { bridge } from "./index";

export type { LibArgs };

/** Read and parse an `.asc` file. */
export async function openSchematic(path: string): Promise<Schematic> {
  const r = await bridge.engine<{ schematic: RsSchematic }>("schematic_open", { path });
  return fromRust(r.schematic);
}

/** Parse `.asc` text (tests, paste). */
export async function parseSchematic(text: string): Promise<Schematic> {
  return fromRust(await bridge.engine<RsSchematic>("schematic_parse", { text }));
}

/** Write a schematic: byte-identical for unchanged records, LTspice's canonical form otherwise. */
export async function saveSchematic(path: string, sch: Schematic): Promise<void> {
  await bridge.engine("schematic_save", { path, schematic: toRust(sch).doc });
}

/** The `.asc` text a save would write. */
export function schematicText(sch: Schematic): Promise<string> {
  return bridge.engine<string>("schematic_text", { schematic: toRust(sch).doc });
}

/** Resolve and load symbols with LTspice's search rules (schematic folder, then the search paths). */
export async function loadSymbols(names: string[], schematicDir: string | null, lib: LibArgs): Promise<(SymbolDef | null)[]> {
  const r = await bridge.engine<({ name: string; path: string; symbol: RsSymbol } | null)[]>("symbols_load", { names, schematicDir, ...lib });
  return r.map((s) => (s ? symbolFromRust(s.symbol, s.name, s.path) : null));
}

export interface SymbolEntry {
  name: string;
  path: string;
}

/** Fuzzy search of the symbol library (names, then descriptions). */
export function searchSymbols(query: string, lib: LibArgs, limit = 200): Promise<SymbolEntry[]> {
  return bridge.engine<SymbolEntry[]>("symbol_search", { query, ...lib, limit });
}

/** A library root as listed by the part browser. */
export interface IndexRoot {
  label: string;
  path: string;
}

/** One browsable symbol (see `app/src-tauri/core/src/symindex.rs`). */
export interface IndexEntry {
  /** Name for a `SYMBOL` line (`OpAmps\\opamp2`). */
  name: string;
  folder: string;
  root: number;
  path: string;
  description: string;
  prefix: string;
  value: string;
  spiceModel: string;
  kind: string;
  pins: number;
}

export interface SymbolIndex {
  roots: IndexRoot[];
  entries: IndexEntry[];
}

/** Every symbol under the library roots (and the schematic's folder), with metadata. Cached in Rust. */
export function symbolIndex(schematicDir: string | null, lib: LibArgs): Promise<SymbolIndex> {
  return bridge.engine<SymbolIndex>("symbol_index", { schematicDir, ...lib });
}

/** Read one `.asy` file by path. */
export async function readSymbol(path: string, name = path): Promise<SymbolDef> {
  return symbolFromRust(await bridge.engine<RsSymbol>("symbol_read", { path }), name, path);
}

/** Read an `.asy` file as the Rust document (for the symbol editor). */
export function readSymbolDoc(path: string): Promise<RsSymbol> {
  return bridge.engine<RsSymbol>("symbol_read", { path });
}

/** Write an `.asy` document (and refresh the library caches). */
export async function saveSymbolDoc(path: string, symbol: RsSymbol): Promise<void> {
  await bridge.engine("symbol_save", { path, symbol });
}

/** The `.asy` text a save would write. */
export function symbolDocText(symbol: RsSymbol): Promise<string> {
  return bridge.engine<string>("symbol_text", { symbol });
}

/** Parse `.asy` text. */
export function parseSymbolDoc(text: string): Promise<RsSymbol> {
  return bridge.engine<RsSymbol>("symbol_parse", { text });
}

/** Forget the engine's library caches (files changed on disk). */
export async function refreshLibrary(): Promise<void> {
  await bridge.engine("library_refresh", {});
}

export type CmpKind = "bjt" | "dio" | "jft" | "mos" | "cap" | "ind" | "res" | "bead";

/** One entry of an LTspice component database (`lib/cmp/standard.*`). */
export interface CmpPart {
  name: string;
  mfg: string;
  modelType: string;
  polarity: "N" | "P" | "";
  category: string;
  values: Record<string, number>;
  model: string | null;
  user: boolean;
}

const cmpCache = new Map<string, Promise<CmpPart[]>>();

/** Parts of a component database under the LTspice library root (cached). */
export function componentDb(libRoot: string, kind: CmpKind): Promise<CmpPart[]> {
  const key = `${libRoot}\n${kind}`;
  let p = cmpCache.get(key);
  if (!p) {
    p = bridge.engine<CmpPart[]>("component_db", { libRoot, kind });
    p.catch(() => cmpCache.delete(key));
    cmpCache.set(key, p);
  }
  return p;
}

// ---------------------------------------------------------------- simulation (tspice-session, in process)

/** A structured problem from the netlister, parser or simulator. */
export interface RunDiagnostic {
  severity: "note" | "warning" | "error";
  code: string;
  message: string;
  file?: string;
  line?: number;
  col?: number;
  source?: string;
  notes?: string[];
  end_line?: number;
  end_col?: number;
  /** The circuit element the problem is about (`K1`, `x1:Q3`). */
  element?: string;
}

/** One `.meas` result (per step for stepped runs). */
export interface MeasValue {
  name: string;
  /** 0-based step index. */
  step: number;
  params?: Record<string, number>;
  ok: boolean;
  value?: number;
  re?: number;
  im?: number;
  mag?: number;
  mag_db?: number;
  phase_deg?: number;
  text?: string;
  at?: number;
  from?: number;
  to?: number;
}

export interface SessionRunResult {
  ok: boolean;
  status: "ok" | "invalid" | "failed" | "unsupported" | "cancelled";
  error: string | null;
  analysis: string | null;
  rawPath: string | null;
  opRawPath: string | null;
  logPath: string | null;
  log: string;
  diagnostics: RunDiagnostic[];
  elapsedMs: number;
  steps: number;
  points: number;
  /** Analysis directives in the netlist, in order. */
  analyses?: string[];
  selectedAnalysis?: string | null;
  /** Where a stopped run got to (its results up to there are kept). */
  stoppedAt?: number | null;
  measurements?: MeasValue[];
  /** The netlist that was simulated (a schematic's generated `.net`). */
  netlistPath?: string | null;
}

export interface SimProgress {
  running: boolean;
  path?: string | null;
  fraction: number;
  x: number;
  /** End of the analysis axis (`tstop`, ...), when known. */
  xEnd?: number | null;
  step?: number;
  steps?: number;
  paused?: boolean;
  /** Run time, not counting pauses. */
  elapsedMs?: number;
  /** Running jobs (all documents). */
  jobs?: number;
  elapsed_ms: number;
}

/** `.save` defaults (Settings › Simulation), used when the netlist has no `.save`. */
export interface SaveDefaults {
  device_currents: boolean;
  subckt_voltages: boolean;
  subckt_currents: boolean;
}

export interface RunOptions {
  /** Which analysis directive to run when there are several. */
  analysis?: string | null;
  /** Default directives (`.options ...`); the netlist's own settings win. */
  defaultLines?: string[];
  saveDefaults?: SaveDefaults | null;
  /** Write the `.raw` in ASCII. */
  ascii?: boolean;
  /** Output folder instead of the input's folder. */
  outDir?: string | null;
  /** Unsaved contents of other open documents (`path → text`). */
  overlays?: Record<string, string>;
}

/**
 * Run a schematic or netlist with the built-in engine. `text` is the
 * document's current content (so unsaved edits are simulated); outputs are
 * written next to `path`. Each document runs as its own job.
 */
export function sessionRun(path: string, text: string | null, lib: LibArgs, opts: RunOptions = {}): Promise<SessionRunResult> {
  return bridge.engine<SessionRunResult>("sim_run", { path, text, ...lib, ...opts });
}

/** Progress of the job simulating `path` (or of the latest job). */
export function sessionProgress(path?: string | null): Promise<SimProgress> {
  return bridge.engine<SimProgress>("sim_progress", path ? { path } : {});
}

/** All running jobs. */
export function sessionJobs(): Promise<SimProgress[]> {
  return bridge.engine<SimProgress[]>("sim_jobs", {});
}

/** Stop the job simulating `path` (or every job). */
export function sessionStop(path?: string | null): Promise<boolean> {
  return bridge.engine<boolean>("sim_stop", path ? { path } : {});
}

/** Pause or resume the job simulating `path` (or every job). */
export function sessionPause(path: string | null, paused: boolean): Promise<boolean> {
  return bridge.engine<boolean>("sim_pause", path ? { path, paused } : { paused });
}

/**
 * Whether `path` is in our shipped symbol library. The engine resolves
 * symlinks, `..` and case first, so another spelling of the same folder
 * can't bypass the read-only rule (the string check is a fast path).
 */
export async function isShippedLibrary(path: string | null | undefined): Promise<boolean> {
  if (!path) return false;
  if (isShippedLibraryPath(path)) return true;
  return bridge.engine<boolean>("library_is_shipped", { path }).catch(() => false);
}

/** The expanded listing (flattened circuit) of a schematic or netlist. */
export function expandedListing(path: string, text: string | null, lib: LibArgs): Promise<{ text: string; diagnostics: RunDiagnostic[] }> {
  return bridge.engine("sim_listing", { path, text, ...lib });
}

/** SPICE netlist of a schematic, as LTspice's netlister writes it. */
export function netlistSchematic(path: string | null, sch: Schematic, lib: LibArgs): Promise<RsNetlistResult> {
  return bridge.engine<RsNetlistResult>("schematic_netlist", { path, schematic: toRust(sch).doc, ...lib });
}

/** Net and element names keyed by editing-model ids. */
export interface NetMap {
  /** Net name per wire id and flag id. */
  itemNet: Map<string, string>;
  /** Net names of each symbol's pins (file pin order); `""` if unconnected. */
  pinNets: Map<string, string[]>;
  /** Pin names of each resolved symbol (file pin order). */
  pinNames: Map<string, string[]>;
  /** SPICE element name per symbol id (`R1`, `X§U1`). */
  elements: Map<string, string>;
  /** Every wire and flag id on each net. */
  netItems: Map<string, string[]>;
}

/** Connectivity with LTspice's net names (as they appear in the netlist and `.raw`). */
export async function schematicNets(sch: Schematic, schematicDir: string | null, lib: LibArgs): Promise<NetMap> {
  const { doc, ids } = toRust(sch);
  const r = await bridge.engine<RsNets>("schematic_nets", { schematic: doc, schematicDir, ...lib });
  return netMapFrom(r, ids);
}

/** Map the engine's index-based connectivity onto editing-model ids. */
export function netMapFrom(r: RsNets, ids: (string | null)[]): NetMap {
  const m: NetMap = { itemNet: new Map(), pinNets: new Map(), pinNames: new Map(), elements: new Map(), netItems: new Map() };
  for (const [item, names] of r.pin_names) {
    const id = ids[item];
    if (id) {
      m.pinNames.set(id, names);
      m.pinNets.set(id, names.map(() => ""));
    }
  }
  for (const n of r.nets) {
    if (!n.name) continue;
    const items: string[] = [];
    for (const i of [...n.wires, ...n.flags]) {
      const id = ids[i];
      if (id) {
        m.itemNet.set(id, n.name);
        items.push(id);
      }
    }
    for (const [item, pin] of n.pins) {
      const id = ids[item];
      const nets = id ? m.pinNets.get(id) : undefined;
      if (nets && pin < nets.length) nets[pin] = n.name;
    }
    const prev = m.netItems.get(n.name);
    m.netItems.set(n.name, prev ? [...prev, ...items] : items);
  }
  for (const [item, name] of r.elements) {
    const id = ids[item];
    if (id) m.elements.set(id, name);
  }
  return m;
}

// ---------------------------------------------------------------- plot settings

/** Read a `.plt` file; `null` if it doesn't exist. */
export function openPlotSettings<T>(path: string): Promise<T | null> {
  return bridge.engine<T | null>("plt_open", { path });
}

export async function savePlotSettings<T>(path: string, plt: T): Promise<void> {
  await bridge.engine("plt_save", { path, plt });
}
