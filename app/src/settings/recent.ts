/**
 * Recent files: most recent first, pinned files on top, capped at 16 (LTspice
 * keeps 16 MRU entries), with names disambiguated by their folder when two
 * recent files share a name.
 */
import { settings, updateSettings } from "./settings";

function split(p: string): string[] {
  return p.split(/[\\/]+/).filter(Boolean);
}

/** A path's identity for de-duplication: separators and trailing slashes don't count. */
export function samePathKey(p: string): string {
  return p.replace(/\\/g, "/").replace(/\/{2,}/g, "/").replace(/\/+$/, "");
}

/** Pinned first (in pin order), then the rest in recency order; each file once. */
export function orderedRecent(recent: string[] = settings.get().recentFiles, pinned: string[] = settings.get().pinnedRecent): string[] {
  const pins = pinned.filter((p) => recent.includes(p));
  const seen = new Set<string>();
  return [...pins, ...recent.filter((p) => !pins.includes(p))].filter((p) => {
    const k = samePathKey(p);
    if (seen.has(k)) return false;
    seen.add(k);
    return true;
  });
}

/** A folder for display: the home folder as `~`. */
export function shortDir(dir: string, home: string | null): string {
  const d = samePathKey(dir);
  const h = home ? samePathKey(home) : "";
  if (h && (d === h || d.startsWith(`${h}/`))) return `~${d.slice(h.length)}`;
  return d || "/";
}

/** A modified time for the Recent list: time today, "Yesterday", the date this year, else the full date. */
export function formatModified(ms: number, now: number = Date.now()): string {
  const d = new Date(ms);
  const n = new Date(now);
  const day = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const days = Math.round((day(n) - day(d)) / 86_400_000);
  const time = d.toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" });
  if (days === 0) return `Today ${time}`;
  if (days === 1) return `Yesterday ${time}`;
  if (d.getFullYear() === n.getFullYear()) return d.toLocaleDateString(undefined, { month: "short", day: "numeric" });
  return d.toLocaleDateString(undefined, { year: "numeric", month: "short", day: "numeric" });
}

export function removeRecent(path: string): void {
  const s = settings.get();
  updateSettings({ recentFiles: s.recentFiles.filter((p) => p !== path), pinnedRecent: s.pinnedRecent.filter((p) => p !== path) });
}

export function togglePinned(path: string): void {
  const s = settings.get();
  updateSettings({ pinnedRecent: s.pinnedRecent.includes(path) ? s.pinnedRecent.filter((p) => p !== path) : [...s.pinnedRecent, path] });
}

export function clearRecent(): void {
  // Pinned files survive Clear (as in Office).
  const s = settings.get();
  updateSettings({ recentFiles: s.recentFiles.filter((p) => s.pinnedRecent.includes(p)) });
}

/**
 * Display names: the file name, plus as many parent folders as needed to tell
 * apart files with the same name (`amp.asc — rev1`, `amp.asc — rev2`).
 */
export function recentLabels(paths: string[]): Map<string, string> {
  const out = new Map<string, string>();
  const parts = new Map(paths.map((p) => [p, split(p)]));
  for (const p of paths) {
    const mine = parts.get(p)!;
    const name = mine[mine.length - 1] ?? p;
    const twins = paths.filter((q) => q !== p && (parts.get(q)!.at(-1) ?? "").toLowerCase() === name.toLowerCase());
    if (twins.length === 0) {
      out.set(p, name);
      continue;
    }
    let depth = 1;
    const suffix = (segs: string[], d: number) => segs.slice(Math.max(0, segs.length - 1 - d), segs.length - 1).join("/");
    while (depth < mine.length - 1 && twins.some((q) => suffix(parts.get(q)!, depth) === suffix(mine, depth))) depth++;
    out.set(p, `${name} — ${suffix(mine, depth) || "/"}`);
  }
  return out;
}
