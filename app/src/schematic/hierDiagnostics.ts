/**
 * Hierarchy checks: a hierarchical block's symbol pins against its sheet's
 * ports, as live diagnostics (registered with liveDiagnostics.ts).
 *
 * LTspice connects a block pin to the net of the same name inside the sheet
 * (`<symbol name>.asc`); a pin with no such net is silently left open, a port
 * with no pin is unreachable, and a sheet name with spaces can't be netlisted.
 * The pure rules are `blockProblems` / `sheetProblems`; the rest fetches the
 * sheets and symbols (open editors first, then the disk) and caches them.
 */
import { basename, bridge, dirname } from "../bridge";
import { openSchematic, readSymbolDoc } from "../bridge/engine";
import { symbolDocFromRust } from "../model/interop";
import { getAttr, type Schematic, type SymbolDef } from "../model/schematic";
import { workspace } from "../workspace/workspace";
import type { Problem } from "./diagnostics";
import { diagnosticRulesChanged, type DiagnosticRuleInput } from "./liveDiagnostics";

/** What the rules need to know about a sheet. */
export interface SheetFacts {
  /** Every net label in the sheet (lower case). */
  nets: Set<string>;
  /** Port labels (FLAGs with an IOPIN), as written, unique. */
  ports: string[];
}

export function sheetFacts(sch: Schematic): SheetFacts {
  const nets = new Set<string>();
  const ports: string[] = [];
  const seen = new Set<string>();
  for (const f of sch.flags) {
    if (!f.name) continue;
    nets.add(f.name.toLowerCase());
    if (f.iopin && f.name !== "0" && !seen.has(f.name.toLowerCase())) {
      seen.add(f.name.toLowerCase());
      ports.push(f.name);
    }
  }
  return { nets, ports };
}

/** A hierarchical block: SymbolType BLOCK without a Prefix (a box-shaped library part has Prefix X). */
export function isHierBlock(def: SymbolDef | null | undefined): def is SymbolDef {
  if (!def || def.type.toUpperCase() !== "BLOCK") return false;
  const prefix = def.attrs.find(([k]) => k.toLowerCase() === "prefix")?.[1]?.trim();
  return !prefix;
}

export const bareSymbolName = (name: string) => name.split(/[\\/]+/).pop() ?? name;

export interface BlockFix {
  label: string;
  run: () => void | Promise<void>;
}

/**
 * Problems of one placed block. `sheet`: the sheet's facts, `"missing"` when
 * no `.asc` exists, `undefined` while loading (no sheet checks yet).
 */
export function blockProblems(
  b: { id: string; instName: string; symbolName: string; pins: string[]; at: { x: number; y: number } },
  sheet: SheetFacts | "missing" | undefined,
  fix?: BlockFix,
): Problem[] {
  const out: Problem[] = [];
  const name = bareSymbolName(b.symbolName);
  const base = { kind: "hierarchy" as const, ids: [b.id], at: b.at };
  if (/\s/.test(name)) {
    out.push({ ...base, key: `hier:space:${b.id}`, severity: "error", message: `Block ${b.instName}: the name "${name}" contains spaces; hierarchical sheet names can't have spaces.` });
  }
  if (sheet === "missing") {
    out.push({ ...base, key: `hier:nosheet:${b.id}`, severity: "error", message: `Block ${b.instName}: there is no ${name}.asc next to its symbol or this schematic.` });
    return out;
  }
  if (!sheet) return out;
  const pinSet = new Set(b.pins.map((p) => p.toLowerCase()));
  for (const p of b.pins) {
    if (!p || sheet.nets.has(p.toLowerCase())) continue;
    out.push({ ...base, key: `hier:pin:${b.id}:${p}`, severity: "error", message: `Block ${b.instName}: pin ${p} has no net of that name in ${name}.asc, so it is not connected.`, fix });
  }
  for (const p of sheet.ports) {
    if (pinSet.has(p.toLowerCase())) continue;
    out.push({ ...base, key: `hier:port:${b.id}:${p}`, severity: "warning", message: `Block ${b.instName}: port ${p} of ${name}.asc has no pin on the symbol.`, fix });
  }
  return out;
}

/** Problems of a sheet that has a block symbol (`<sheet>.asy`): pins without ports and ports without pins. */
export function sheetProblems(sheetName: string, sch: Schematic, symbolPins: string[], fix?: BlockFix): Problem[] {
  const facts = sheetFacts(sch);
  const out: Problem[] = [];
  const pinSet = new Set(symbolPins.map((p) => p.toLowerCase()));
  for (const p of symbolPins) {
    if (!p || facts.nets.has(p.toLowerCase())) continue;
    out.push({ key: `hier:sheetpin:${p}`, kind: "hierarchy", severity: "error", ids: [], at: null, message: `${sheetName}.asy has pin ${p}, but this sheet has no net named ${p}.`, fix });
  }
  for (const f of sch.flags) {
    if (!f.iopin || f.name === "0" || pinSet.has(f.name.toLowerCase())) continue;
    pinSet.add(f.name.toLowerCase());
    out.push({ key: `hier:sheetport:${f.name}`, kind: "hierarchy", severity: "warning", ids: [f.id], at: { x: f.x, y: f.y }, message: `Port ${f.name} has no pin on ${sheetName}.asy.`, fix });
  }
  return out;
}

// ---------------------------------------------------------------- async facts

type Entry<T> = { at: number; value: T | "missing" | undefined; loading: boolean };
const TTL_MS = 2500;
const sheetCache = new Map<string, Entry<FoundSheet>>();
const symbolCache = new Map<string, Entry<string[]>>();

function cached<T>(cache: Map<string, Entry<T>>, path: string, load: () => Promise<T | "missing">): T | "missing" | undefined {
  const key = path.toLowerCase();
  const e = cache.get(key);
  const fresh = e && performance.now() - e.at < TTL_MS;
  if (!e || (!fresh && !e.loading)) {
    const entry: Entry<T> = { at: performance.now(), value: e?.value, loading: true };
    cache.set(key, entry);
    void load()
      .catch((): "missing" => "missing")
      .then((v) => {
        const changed = JSON.stringify(v instanceof Set ? [...v] : v, replacer) !== JSON.stringify(entry.value, replacer);
        entry.value = v;
        entry.loading = false;
        entry.at = performance.now();
        if (changed) diagnosticRulesChanged.emit();
      });
  }
  return cache.get(key)!.value;
}

function replacer(_k: string, v: unknown): unknown {
  return v instanceof Set ? [...v].sort() : v;
}

/** Forget cached sheets and symbols (after a save). */
export function invalidateHierCache(): void {
  sheetCache.clear();
  symbolCache.clear();
}

/** An open editor's live model for `path`, if any. */
function openModel(path: string): Schematic | null {
  const d = workspace.findByPath(path) as { schematic?: Schematic } | undefined;
  return d?.schematic ?? null;
}

/** A block's sheet as found: its facts and the file they came from. */
export interface FoundSheet extends SheetFacts {
  path: string;
}

async function loadSheetFacts(candidates: string[]): Promise<FoundSheet | "missing"> {
  for (const p of candidates) {
    if (await bridge.fileExists(p).catch(() => false)) return { ...sheetFacts(await openSchematic(p)), path: p };
  }
  return "missing";
}

/**
 * The facts of a block's sheet, searched in `dirs` order (the symbol's
 * folder, then the schematic's, as the netlister does): an open editor wins
 * (unsaved edits count), else the file.
 */
function blockSheet(dirs: string[], name: string): FoundSheet | "missing" | undefined {
  const candidates = dirs.map((d) => `${d}/${name}.asc`);
  for (const p of candidates) {
    const m = openModel(p);
    if (m) return { ...sheetFacts(m), path: p };
  }
  if (!candidates.length) return undefined;
  return cached(sheetCache, candidates.join("|"), () => loadSheetFacts(candidates));
}

/** Pin names of the BLOCK symbol `<sheet>.asy` next to a sheet, or "missing". */
function sheetSymbolPins(asy: string): string[] | "missing" | undefined {
  const m = openModel(asy);
  if (m?.symbol) {
    // Only a hierarchical block (BLOCK, no Prefix) stands for this sheet.
    const prefix = m.symbol.attrs.find((a) => a.key.toLowerCase() === "prefix")?.value.trim();
    if (m.symbol.type.toUpperCase() !== "BLOCK" || prefix) return "missing";
    return m.flags.filter((f) => f.pin).sort((a, b) => (a.pin!.order ?? 0) - (b.pin!.order ?? 0)).map((f) => f.name);
  }
  return cached(symbolCache, asy, async () => {
    if (!(await bridge.fileExists(asy).catch(() => false))) return "missing";
    const doc = symbolDocFromRust(await readSymbolDoc(asy));
    const prefix = doc.symbol?.attrs.find((a) => a.key.toLowerCase() === "prefix")?.value.trim();
    if (doc.symbol?.type.toUpperCase() !== "BLOCK" || prefix) return "missing";
    return doc.flags.filter((f) => f.pin).sort((a, b) => (a.pin!.order ?? 0) - (b.pin!.order ?? 0)).map((f) => f.name);
  });
}

/** Hooks the rule uses to offer "Update Symbol from Sheet Ports". */
export const hierFixes: { syncSymbol: ((symbolPath: string, sheetPath: string) => Promise<void>) | null } = { syncSymbol: null };

/** The registered rule: blocks placed on a schematic, and the sheet's own symbol. */
export function hierarchyRule(input: DiagnosticRuleInput): Problem[] {
  const { doc, scene, sch } = input;
  const out: Problem[] = [];
  const here = doc.path ? dirname(doc.path) : null;
  for (const g of scene.symbols) {
    if (!isHierBlock(g.def)) continue;
    const name = bareSymbolName(g.inst.name);
    const dirs: string[] = [];
    if (g.def.source && !g.def.source.startsWith("builtin:")) dirs.push(dirname(g.def.source));
    if (here && !dirs.includes(here)) dirs.push(here);
    const sheet = blockSheet(dirs, name);
    const symPath = g.def.source && !g.def.source.startsWith("builtin:") ? g.def.source : null;
    const sheetPath = sheet && sheet !== "missing" ? sheet.path : null;
    const fix = symPath && sheetPath && hierFixes.syncSymbol ? { label: "Update symbol", run: () => hierFixes.syncSymbol!(symPath, sheetPath) } : undefined;
    out.push(
      ...blockProblems(
        {
          id: g.inst.id,
          instName: getAttr(g.inst.attrs, "InstName") ?? name,
          symbolName: g.inst.name,
          pins: g.def.pins.map((p) => p.name),
          at: { x: g.body.x1, y: g.body.y0 },
        },
        sheet,
        fix,
      ),
    );
  }
  if (doc.path && !sch.symbol) {
    const name = basename(doc.path).replace(/\.asc$/i, "");
    const asy = `${dirname(doc.path)}/${name}.asy`;
    const pins = sheetSymbolPins(asy);
    if (Array.isArray(pins)) {
      const fix = hierFixes.syncSymbol ? { label: "Update symbol", run: () => hierFixes.syncSymbol!(asy, doc.path!) } : undefined;
      out.push(...sheetProblems(name, sch, pins, fix));
    }
  }
  return out;
}
