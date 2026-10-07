/**
 * Part browser search over the symbol index: fuzzy on the symbol name,
 * then folder, then words of the description. Space-separated terms must
 * all match; a term with a `\` or `/` matches `folder\name`.
 *
 * Pure module (no DOM).
 */
import type { IndexEntry } from "../bridge/engine";
import { fuzzyMatch } from "./fuzzy";

export interface PartRecord {
  entry: IndexEntry;
  /** Name without its folder (`opamp2`). */
  bare: string;
  bareL: string;
  folderL: string;
  descL: string;
}

export interface PartHit {
  rec: PartRecord;
  score: number;
  /** Matched positions in `rec.bare`. */
  namePos: number[];
  /** A matched range in the description, for highlighting. */
  descRange?: [number, number];
  recent: boolean;
}

export interface PartFilter {
  /** Index into the roots, or undefined for all. */
  root?: number;
  /** Folder within that root (`""` = top level), or undefined for all. */
  folder?: string;
}

export function bareName(name: string): string {
  const parts = name.split(/[\\/]+/);
  return parts[parts.length - 1] ?? name;
}

export function prepareParts(entries: readonly IndexEntry[]): PartRecord[] {
  return entries.map((entry) => {
    const bare = bareName(entry.name);
    return { entry, bare, bareL: bare.toLowerCase(), folderL: entry.folder.toLowerCase(), descL: entry.description.toLowerCase() };
  });
}

function inFilter(r: PartRecord, f: PartFilter): boolean {
  if (f.root !== undefined && r.entry.root !== f.root) return false;
  if (f.folder !== undefined && r.entry.folder.toLowerCase() !== f.folder.toLowerCase()) return false;
  return true;
}

/** Score of one term against a record, or null if it doesn't match. */
function matchTerm(r: PartRecord, term: string, namePos: Set<number>, hit: PartHit): number | null {
  const sep = Math.max(term.lastIndexOf("\\"), term.lastIndexOf("/"));
  if (sep >= 0) {
    const folderQ = term.slice(0, sep).replace(/[\\/]+/g, "\\");
    const nameQ = term.slice(sep + 1);
    let s = 0;
    if (folderQ) {
      const f = fuzzyMatch(folderQ, r.entry.folder, r.folderL);
      if (!f) return null;
      s += f.score * 0.6;
    }
    if (nameQ) {
      const m = fuzzyMatch(nameQ, r.bare, r.bareL);
      if (!m) return null;
      m.positions.forEach((p) => namePos.add(p));
      s += m.score;
    }
    return s;
  }
  const m = fuzzyMatch(term, r.bare, r.bareL);
  if (m) {
    m.positions.forEach((p) => namePos.add(p));
    let s = m.score;
    if (r.bareL === term) s += 400;
    else if (r.bareL.startsWith(term)) s += 120;
    return s;
  }
  // Description: whole words or word prefixes only (fuzzy there is noise).
  const di = findWord(r.descL, term);
  if (di >= 0) {
    hit.descRange ??= [di, di + term.length];
    return 24 + (r.descL.slice(di, di + term.length + 1).trim().length === term.length ? 8 : 0);
  }
  const f = r.folderL ? fuzzyMatch(term, r.entry.folder, r.folderL) : null;
  if (f && f.positions.length && f.positions[f.positions.length - 1] - f.positions[0] < term.length + 2) return f.score * 0.4;
  return null;
}

function findWord(hay: string, w: string): number {
  for (let i = hay.indexOf(w); i >= 0; i = hay.indexOf(w, i + 1)) {
    if (i === 0 || !/[a-z0-9]/.test(hay.charAt(i - 1))) return i;
  }
  return -1;
}

/**
 * Search. With an empty query, returns everything in the filter (recently
 * placed parts first). Otherwise best matches first.
 */
export function searchParts(recs: readonly PartRecord[], query: string, filter: PartFilter = {}, recent: readonly string[] = []): PartHit[] {
  const recentRank = new Map(recent.map((n, i) => [n.toLowerCase(), i]));
  const terms = query.toLowerCase().split(/\s+/).filter(Boolean);
  const out: PartHit[] = [];
  for (const r of recs) {
    if (!inFilter(r, filter)) continue;
    const ri = recentRank.get(r.entry.name.toLowerCase());
    const hit: PartHit = { rec: r, score: 0, namePos: [], recent: ri !== undefined };
    if (!terms.length) {
      hit.score = ri !== undefined ? 1000 - ri : 0;
      out.push(hit);
      continue;
    }
    const pos = new Set<number>();
    let total = 0;
    let ok = true;
    for (const t of terms) {
      const s = matchTerm(r, t, pos, hit);
      if (s === null) {
        ok = false;
        break;
      }
      total += s;
    }
    if (!ok) continue;
    if (ri !== undefined) total += 30 - Math.min(ri, 15);
    hit.score = total;
    hit.namePos = [...pos].sort((a, b) => a - b);
    out.push(hit);
  }
  if (terms.length || recentRank.size) {
    // Stable: equal scores keep the index order (root, folder, name).
    out.sort((a, b) => b.score - a.score || (terms.length ? a.rec.bare.length - b.rec.bare.length : 0));
  }
  return out;
}

export interface FolderNode {
  root: number;
  /** `""` for the root itself (top level files are folder `""` too). */
  folder: string;
  label: string;
  count: number;
  depth: number;
}

/** The folder list for the sidebar: each root, then its folders. */
export function folderTree(recs: readonly PartRecord[], roots: readonly { label: string }[]): FolderNode[] {
  const counts = new Map<string, number>();
  const rootCounts = new Map<number, number>();
  for (const r of recs) {
    const k = `${r.entry.root}\n${r.entry.folder}`;
    counts.set(k, (counts.get(k) ?? 0) + 1);
    rootCounts.set(r.entry.root, (rootCounts.get(r.entry.root) ?? 0) + 1);
  }
  const out: FolderNode[] = [];
  roots.forEach((root, i) => {
    const n = rootCounts.get(i) ?? 0;
    if (!n) return;
    out.push({ root: i, folder: "\u0000", label: root.label, count: n, depth: 0 });
    const folders = [...counts.keys()]
      .filter((k) => k.startsWith(`${i}\n`))
      .map((k) => k.slice(k.indexOf("\n") + 1))
      .sort((a, b) => a.localeCompare(b, undefined, { sensitivity: "base" }));
    for (const f of folders) {
      if (f === "" && folders.length === 1) continue;
      out.push({ root: i, folder: f, label: f || "(top level)", count: counts.get(`${i}\n${f}`) ?? 0, depth: 1 });
    }
  });
  return out;
}
