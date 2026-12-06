/**
 * The example circuits (repo `examples/`) as web pages' raw material, made at
 * build time by the same wasm engine and library the site ships: each
 * schematic drawn as an SVG, its netlist, and a real simulation run (its
 * `.meas` results and a plot of its output).
 */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { exampleSlug } from "../../src/app/help/exampleSlug";
import { decodeWaveBin } from "../../src/bridge/wavebin";
import { EngineHost } from "../../src/bridge/web/host";
import { HOME, LIBRARY_DIR, loadPack, newRoot, readFile, writeFile } from "../../src/bridge/web/vfs";
import { fromRust, symbolFromRust } from "../../src/model/interop";
import type { RsSchematic, RsSymbol } from "../../src/model/rs";
import type { SymbolDef } from "../../src/model/schematic";
import { cleanVectorName, type WaveDataset } from "../../src/model/wave";
import { renderSchematicSvg } from "../../src/schematic/svgImage";
import { buildScene } from "../../src/schematic/scene";
import { buildLibraryPack, WASM_PATH } from "../webEngine";
import { eng, plotSvg, type PlotSeries } from "./plot";

const repoRoot = join(dirname(new URL(import.meta.url).pathname), "../../..");
export const EXAMPLES_DIR = join(repoRoot, "examples");

export interface ExampleEntry {
  file: string;
  title: string;
  category: string;
  description: string;
}

export interface BuiltExample {
  entry: ExampleEntry;
  /** `rc_lowpass_ac.asc` → `rc-lowpass-ac`. */
  slug: string;
  /** The `.asc` text. */
  source: string;
  schematicSvg: string;
  netlist: string;
  /** `.meas` result lines from the log. */
  measures: string[];
  /** The plotted traces, or null (an operating point has no curve). */
  plot: { svg: string; traces: string[]; kind: string } | null;
  /** Node voltages and branch currents of an operating point. */
  op: [string, string][] | null;
}

export function exampleEntries(): ExampleEntry[] {
  return JSON.parse(readFileSync(join(EXAMPLES_DIR, "index.json"), "utf8")) as ExampleEntry[];
}

const ANALYSIS: Record<string, string> = { tran: "Transient analysis", ac: "AC analysis", dc: "DC sweep", op: "Operating point", noise: "Noise analysis" };
const dec = new TextDecoder();

function unitOf(name: string): string {
  return /^i[a-z]?\(/i.test(name) ? "A" : /^v\(/i.test(name) ? "V" : "";
}

function plotOf(ds: WaveDataset, want: string[], title: string): BuiltExample["plot"] {
  const names = ds.variables.map((v) => cleanVectorName(v.name).toLowerCase());
  const idx = want.map((w) => names.indexOf(w.toLowerCase())).filter((i) => i > 0);
  if (!idx.length || ds.runs[0].points < 2) return null;
  const series: PlotSeries[] = [];
  for (const run of ds.runs)
    for (const i of idx) {
      const re = run.re[i];
      const im = run.im?.[i];
      const y = ds.complex && im ? Float64Array.from(re, (r, k) => 20 * Math.log10(Math.hypot(r, im[k]))) : re;
      const step = run.params.map(([k, v]) => `${k.toUpperCase()}=${eng(v)}`).join(", ");
      const name = cleanVectorName(ds.variables[i].name);
      series.push({ label: step ? (idx.length > 1 ? `${name} (${step})` : step) : name, x: run.re[0], y });
    }
  const first = ds.variables[idx[0]].name;
  const svg = plotSvg(series, {
    logX: ds.logX,
    xUnit: ds.complex ? "Hz" : ds.analysis === "tran" ? "s" : "",
    yUnit: ds.complex ? " dB" : unitOf(first),
    title,
  });
  return { svg, traces: idx.map((i) => cleanVectorName(ds.variables[i].name)), kind: ANALYSIS[ds.analysis] ?? "Simulation" };
}

export interface Engine {
  call(cmd: string, args: Record<string, unknown>, what: string): Promise<Awaited<ReturnType<EngineHost["call"]>>>;
  write(path: string, text: string): void;
  /** A file's text, or null when the run didn't write it. */
  read(path: string): string | null;
}

/** The wasm engine with the part library loaded. Throws if the engine isn't built. */
export async function createEngine(): Promise<Engine> {
  const root = newRoot();
  const pack = buildLibraryPack();
  loadPack(root, LIBRARY_DIR, pack.buffer.slice(pack.byteOffset, pack.byteOffset + pack.byteLength) as ArrayBuffer);
  const host = await EngineHost.create(await WebAssembly.compile(readFileSync(WASM_PATH)), root);
  return {
    async call(cmd, args, what) {
      const r = await host.call(cmd, args);
      if (!r.ok) throw new Error(`${what}: ${r.error}`);
      return r;
    },
    write: (path, text) => writeFile(root, path, new TextEncoder().encode(text)),
    read(path) {
      try {
        return dec.decode(readFile(root, path));
      } catch {
        return null;
      }
    },
  };
}

export interface SimResult {
  /** `.meas` result lines from the log. */
  measures: string[];
  /** The whole log. */
  log: string;
  plot: BuiltExample["plot"];
  op: BuiltExample["op"];
}

/** Run `file` (a schematic or netlist, with this text) and plot `traces`. Throws when it doesn't simulate. */
export async function simulate(engine: Engine, file: string, source: string, traces: string[], title: string): Promise<SimResult> {
  const stem = file.replace(/\.[^.]+$/, "");
  engine.write(`${HOME}/${file}`, source);
  const run = await engine.call("sim_run", { path: `${HOME}/${file}` }, file);
  const res = "json" in run ? (run.json as { ok: boolean; error: string | null; rawPath: string }) : null;
  if (!res?.ok) throw new Error(`${file} didn't simulate: ${JSON.stringify(res).slice(0, 1500)}`);
  const log = engine.read(`${HOME}/${stem}.log`) ?? "";
  const measures = log.split(/\r?\n/).filter((l) => /^[a-z_]\w*(: .+=|=)/i.test(l));
  const wave = await engine.call("wave_open", { path: res.rawPath }, file);
  if (!("binary" in wave)) throw new Error(`${file}: no waveform`);
  const bin = wave.binary;
  const ds = decodeWaveBin(bin.buffer.slice(bin.byteOffset, bin.byteOffset + bin.byteLength) as ArrayBuffer);
  const op = ds.runs[0].points === 1 ? ds.variables.map((v, i): [string, string] => [cleanVectorName(v.name), `${eng(ds.runs[0].re[i][0], 4)}${unitOf(v.name)}`]) : null;
  return { measures, log, plot: plotOf(ds, traces, title), op };
}

/**
 * Render and simulate every example. `traces(file)` names what to plot.
 * Throws if an example fails to run: the site must not publish a circuit
 * that doesn't simulate.
 */
export async function buildExamples(engine: Engine, traces: (file: string) => string[]): Promise<BuiltExample[]> {
  const out: BuiltExample[] = [];
  for (const entry of exampleEntries()) {
    const source = readFileSync(join(EXAMPLES_DIR, entry.file), "utf8");
    const stem = entry.file.replace(/\.asc$/i, "");
    const parsed = await engine.call("schematic_parse", { text: source }, entry.file);
    const names = [...new Set([...source.matchAll(/^SYMBOL\s+(\S+)/gm)].map((m) => m[1]))];
    const loaded = await engine.call("symbols_load", { names, schematicDir: null, searchPaths: [], libRoot: null }, entry.file);
    if (!("json" in parsed) || !("json" in loaded)) throw new Error(`${entry.file}: unexpected reply`);
    const defs = new Map<string, SymbolDef>();
    for (const s of loaded.json as ({ symbol: RsSymbol; name: string; path: string } | null)[]) if (s) defs.set(s.name.toLowerCase(), symbolFromRust(s.symbol, s.name, s.path));
    const scene = buildScene(fromRust(parsed.json as RsSchematic), (n) => defs.get(n.toLowerCase()) ?? null);
    const schematicSvg = renderSchematicSvg(scene, { scale: 1.5, margin: 16 });
    const sim = await simulate(engine, entry.file, source, traces(entry.file), `${entry.title}: simulated in TurboSpice`);
    // The first line names the build's scratch path.
    const netlist = (engine.read(`${HOME}/${stem}.net`) ?? "").replace(/^\* .*\n/, `* ${entry.file}\n`).trimEnd();
    out.push({ entry, slug: exampleSlug(entry.file), source, schematicSvg, netlist, measures: sim.measures, plot: sim.plot, op: sim.op });
  }
  return out;
}
