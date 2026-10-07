/**
 * Typed wrappers over the bridge's engine calls (`tspice_app_core::call`).
 * Schematic documents cross the boundary as `tspice-schematic` JSON and are
 * mapped to the editing model by `model/interop.ts`.
 */
import { fromRust, symbolFromRust, toRust } from "../model/interop";
import type { RsNetlistResult, RsNets, RsSchematic, RsSymbol } from "../model/rs";
import type { Schematic, SymbolDef } from "../model/schematic";
import { bridge } from "./index";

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
export async function loadSymbols(names: string[], schematicDir: string | null, searchPaths: string[]): Promise<(SymbolDef | null)[]> {
  const r = await bridge.engine<({ name: string; path: string; symbol: RsSymbol } | null)[]>("symbols_load", { names, schematicDir, searchPaths });
  return r.map((s) => (s ? symbolFromRust(s.symbol, s.name, s.path) : null));
}

export interface SymbolEntry {
  name: string;
  path: string;
}

/** Fuzzy search of the symbol library (names, then descriptions). */
export function searchSymbols(query: string, searchPaths: string[], limit = 200): Promise<SymbolEntry[]> {
  return bridge.engine<SymbolEntry[]>("symbol_search", { query, searchPaths, limit });
}

/** SPICE netlist of a schematic, as LTspice's netlister writes it. */
export function netlistSchematic(path: string | null, sch: Schematic, searchPaths: string[]): Promise<RsNetlistResult> {
  return bridge.engine<RsNetlistResult>("schematic_netlist", { path, schematic: toRust(sch).doc, searchPaths });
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
export async function schematicNets(sch: Schematic, schematicDir: string | null, searchPaths: string[]): Promise<NetMap> {
  const { doc, ids } = toRust(sch);
  const r = await bridge.engine<RsNets>("schematic_nets", { schematic: doc, schematicDir, searchPaths });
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
