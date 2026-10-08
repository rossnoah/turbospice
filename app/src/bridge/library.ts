/**
 * Model libraries for the component editors: the parts a picker lists
 * (the LTspice component database, or our clean-room starter models when no
 * LTspice library is configured), the `.subckt`/`.model` definitions in
 * library files (ModelFile, `.lib`, `.inc`), and the user's own parts.
 *
 * Engine calls: `component_parts` and `library_scan` (app/src-tauri/core/src/cmpdb.rs).
 */
import type { Schematic } from "../model/schematic";
import { libArgs, settings } from "../settings/settings";
import { modelPartsFrom, modelPartsFromFiles, type ModelPart } from "../schematic/partSearch";
import type { CmpKind, CmpPart } from "./engine";
import { bridge } from "./index";

export type { CmpKind, CmpPart };

export type PartsSource = "ltspice" | "starter" | "none";

export interface PartsResult {
  source: PartsSource;
  root: string | null;
  parts: CmpPart[];
}

const partsCache = new Map<string, Promise<PartsResult>>();

/** Parts for a picker (cached per library root and kind). */
export function componentParts(kind: CmpKind, libRoot: string = settings.get().ltspiceLib.trim()): Promise<PartsResult> {
  const key = `${libRoot}\n${kind}`;
  let p = partsCache.get(key);
  if (!p) {
    p = bridge.engine<PartsResult>("component_parts", { libRoot: libRoot || null, kind });
    p.catch(() => partsCache.delete(key));
    partsCache.set(key, p);
  }
  return p;
}

// ---------------------------------------------------------------- library files

export interface SubcktParam {
  name: string;
  default: string;
  description: string;
}

export interface SubcktDef {
  name: string;
  pins: string[];
  params: SubcktParam[];
  description: string;
}

export interface ModelDef {
  name: string;
  modelType: string;
  polarity: "N" | "P" | "";
  text: string;
}

export interface ScannedFile {
  file: string;
  path: string | null;
  error: string | null;
  subckts: SubcktDef[];
  models: ModelDef[];
}

const scanCache = new Map<string, Promise<ScannedFile>>();

/**
 * The definitions in library files, found the way the netlister finds them
 * (schematic folder, search paths, the LTspice `sub/` and `cmp/` folders,
 * our starter `cmp/`). Cached per file and folder until `forgetLibraries()`.
 */
export function scanLibraries(files: string[], schematicDir: string | null): Promise<ScannedFile[]> {
  const lib = libArgs();
  return Promise.all(
    files.map((file) => {
      const key = JSON.stringify([file, schematicDir, lib]);
      let p = scanCache.get(key);
      if (!p) {
        p = bridge.engine<ScannedFile[]>("library_scan", { files: [file], schematicDir, ...lib }).then((r) => r[0]);
        p.catch(() => scanCache.delete(key));
        scanCache.set(key, p);
      }
      return p.catch((e: unknown): ScannedFile => ({ file, path: null, error: e instanceof Error ? e.message : String(e), subckts: [], models: [] }));
    }),
  );
}

let bundledCache: Promise<ScannedFile[]> | null = null;

/**
 * Our bundled model files (`library/sub`, e.g. `opamp.sub`): the netlister
 * uses them when a bundled symbol's subcircuit isn't defined by a `.lib`.
 */
export function scanBundled(): Promise<ScannedFile[]> {
  if (!bundledCache) {
    const p = bridge.engine<ScannedFile[]>("library_scan", { files: [], schematicDir: null, bundled: true, ...libArgs() }).catch((): ScannedFile[] => {
      bundledCache = null;
      return [];
    });
    bundledCache = p;
  }
  return bundledCache;
}

/** Forget cached parts and scans (a library changed on disk). */
export function forgetLibraries(): void {
  partsCache.clear();
  scanCache.clear();
  bundledCache = null;
}

/** Files named by `.lib`, `.inc` and `.include` directives in a schematic (in order, without duplicates). */
export function includedFiles(sch: Schematic): string[] {
  const out: string[] = [];
  for (const t of sch.texts) {
    if (t.kind !== "directive") continue;
    for (const line of t.text.split("\n")) {
      const m = /^\s*\.(?:lib|inc|include)\s+("[^"]+"|'[^']+'|\S+)/i.exec(line);
      if (!m) continue;
      const f = m[1].replace(/^["']|["']$/g, "");
      if (!out.some((x) => x.toLowerCase() === f.toLowerCase())) out.push(f);
    }
  }
  return out;
}

/** Find a subcircuit by name in scanned files. */
export function findSubckt(files: ScannedFile[], name: string): { def: SubcktDef; file: ScannedFile } | null {
  const n = name.trim().toLowerCase();
  if (!n) return null;
  for (const f of files) {
    const def = f.subckts.find((s) => s.name.toLowerCase() === n);
    if (def) return { def, file: f };
  }
  return null;
}

// ---------------------------------------------------------------- part numbers

const MODEL_KINDS = ["dio", "bjt", "mos", "jft"] as const;

/**
 * Everything placeable by part number: the component lists (LTspice's or
 * the starter set), the user's own parts, and the models and subcircuits
 * of the files a schematic includes.
 */
export async function loadModelParts(sch: Schematic | null, schematicDir: string | null): Promise<ModelPart[]> {
  const lists = await Promise.all(
    MODEL_KINDS.map((k) =>
      componentParts(k)
        .then((r) => [...modelPartsFrom(k, r.parts, r.source === "ltspice" ? "LTspice" : "starter"), ...modelPartsFrom(k, myParts(k), "My parts")])
        .catch(() => [] as ModelPart[]),
    ),
  );
  const files = sch ? includedFiles(sch) : [];
  const scanned = files.length ? await scanLibraries(files, schematicDir) : [];
  return [...modelPartsFromFiles(scanned), ...lists.flat()];
}

// ---------------------------------------------------------------- my parts

const MY_PARTS_KEY = "tspice.myParts.v1";

type MyParts = Partial<Record<CmpKind, CmpPart[]>>;

function readMyParts(): MyParts {
  try {
    const raw = typeof localStorage !== "undefined" ? localStorage.getItem(MY_PARTS_KEY) : null;
    return raw ? (JSON.parse(raw) as MyParts) : {};
  } catch {
    return {};
  }
}

/** The user's own parts of a kind ("Add to my parts…"). */
export function myParts(kind: CmpKind): CmpPart[] {
  return (readMyParts()[kind] ?? []).map((p) => ({ ...p, user: true }));
}

/** Add or replace (by name and maker) one of the user's parts. */
export function saveMyPart(kind: CmpKind, part: CmpPart): void {
  const all = readMyParts();
  const list = (all[kind] ?? []).filter((p) => !(p.name.toLowerCase() === part.name.toLowerCase() && p.mfg === part.mfg));
  all[kind] = [...list, { ...part, user: true }];
  try {
    localStorage.setItem(MY_PARTS_KEY, JSON.stringify(all));
  } catch {
    // storage full or unavailable: the part just isn't remembered
  }
}

export function removeMyPart(kind: CmpKind, part: CmpPart): void {
  const all = readMyParts();
  all[kind] = (all[kind] ?? []).filter((p) => !(p.name === part.name && p.mfg === part.mfg));
  try {
    localStorage.setItem(MY_PARTS_KEY, JSON.stringify(all));
  } catch {
    // ignore
  }
}

// ---------------------------------------------------------------- resistors

const E96 = Array.from({ length: 96 }, (_, i) => Math.round(Math.pow(10, i / 96) * 100) / 100);

/** A 1 % E96 stock list (10 Ω to 1 MΩ), used when no LTspice resistor database is configured. */
export function e96Resistors(): CmpPart[] {
  const out: CmpPart[] = [];
  for (let dec = 1; dec <= 5; dec++) {
    for (const m of E96) {
      const r = Number((m * Math.pow(10, dec)).toPrecision(3));
      out.push({ name: "", mfg: "E96 series", modelType: "", polarity: "", category: "", values: { r, power: 0.25, tol: 1 }, model: null, user: false });
    }
  }
  out.push({ name: "", mfg: "E96 series", modelType: "", polarity: "", category: "", values: { r: 1e6, power: 0.25, tol: 1 }, model: null, user: false });
  return out;
}
