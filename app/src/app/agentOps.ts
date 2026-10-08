/**
 * Pure helpers for agent edits (see `agent.tsx`).
 *
 * An agent's edit arrives as the whole document after the operation (the
 * engine applies `tspice-session` operations, so instance naming and target
 * rules match headless sessions). Committing it as a fresh parse would give
 * every item a new id, dropping the user's selection and hover; `keepIds`
 * carries ids over to the items that are still there.
 */
import { getAttr, type Schematic } from "../model/schematic";

type Item = { id: string; ord?: number; raw?: string | null };

/** What identifies an item regardless of id and file provenance. */
function signature(item: Item): string {
  const rest: Record<string, unknown> = { ...item };
  delete rest.id;
  delete rest.ord;
  delete rest.raw;
  delete rest.iopinRaw;
  if (Array.isArray(rest.attrs)) rest.attrs = (rest.attrs as unknown[][]).map((a) => [a[0], a[1]]);
  if (Array.isArray(rest.windows)) rest.windows = (rest.windows as Record<string, unknown>[]).map(({ raw: _raw, ...w }) => w);
  return JSON.stringify(rest);
}

function carry<T extends Item>(prev: readonly T[], next: readonly T[], key: (x: T) => string): T[] {
  const pool = new Map<string, string[]>();
  for (const p of prev) {
    const k = key(p);
    const l = pool.get(k);
    if (l) l.push(p.id);
    else pool.set(k, [p.id]);
  }
  const used = new Set<string>();
  return next.map((n) => {
    const id = pool.get(key(n))?.shift();
    if (!id || used.has(id)) return n;
    used.add(id);
    return id === n.id ? n : { ...n, id };
  });
}

/**
 * `next` with the ids of `prev`'s items that are still present: symbols by
 * instance name (so a moved or re-valued part keeps its id), everything else
 * by identical content.
 */
export function keepIds(prev: Schematic, next: Schematic): Schematic {
  const inst = (s: Schematic["symbols"][number]) => {
    const n = getAttr(s.attrs, "InstName");
    return n ? `inst:${n.toLowerCase()}` : `sig:${signature(s)}`;
  };
  return {
    ...next,
    wires: carry(prev.wires, next.wires, signature),
    flags: carry(prev.flags, next.flags, signature),
    dataflags: carry(prev.dataflags, next.dataflags, signature),
    bustaps: carry(prev.bustaps, next.bustaps, signature),
    symbols: carry(prev.symbols, next.symbols, inst),
    texts: carry(prev.texts, next.texts, signature),
    shapes: carry(prev.shapes, next.shapes, signature),
  };
}

/** The document kinds agents see (`tspice-session`'s file kinds). */
export type AgentDocKind = "schematic" | "netlist" | "results" | "other";

export function agentKind(kind: string): AgentDocKind {
  switch (kind) {
    case "schematic":
      return "schematic";
    case "netlist":
      return "netlist";
    case "waveform":
      return "results";
    default:
      return "other";
  }
}

/** Error text for the agent's reply. */
export function errorText(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}
