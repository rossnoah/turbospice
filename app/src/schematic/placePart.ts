/**
 * Place a part found by part number: the generic symbol, with Value (and
 * Prefix X for subcircuits) already set on every copy placed, in the same
 * undo step as the placement.
 */
import type { Schematic } from "../model/schematic";
import { addRecentPart } from "../settings/settings";
import type { SchematicController } from "./controller";
import { withAttrs } from "./instAttrs";
import type { PartNumberHit } from "./partSearch";

/** New instances of `symbol` in `next` (not in `known`) get `attrs`. Pure. */
export function stampNewInstances(next: Schematic, known: Set<string>, symbol: string, attrs: Record<string, string>, defOf: (name: string) => Parameters<typeof withAttrs>[1]): Schematic {
  let changed = false;
  const symbols = next.symbols.map((s) => {
    if (known.has(s.id)) return s;
    known.add(s.id);
    if (s.name.toLowerCase() !== symbol.toLowerCase()) return s;
    changed = true;
    return { ...s, attrs: withAttrs(s, defOf(s.name), attrs) };
  });
  return changed ? { ...next, symbols } : next;
}

export async function placePartNumber(doc: SchematicController, hit: PartNumberHit): Promise<void> {
  const known = new Set(doc.schematic.symbols.map((s) => s.id));
  // Stamp the attributes into the placement's own commit (one undo step)
  // for as long as this placement mode lasts.
  const own = Object.prototype.hasOwnProperty.call(doc, "commit");
  const prev = doc.commit;
  doc.commit = (next: Schematic) => prev.call(doc, stampNewInstances(next, known, hit.symbol, hit.attrs, (n) => doc.symbols.get(n)));
  const restore = () => {
    if (own) doc.commit = prev;
    else delete (doc as { commit?: unknown }).commit;
    off();
  };
  let started = false;
  const off = doc.repaintRequested.subscribe(() => {
    const placing = doc.editor.modeKind === "place";
    if (placing) started = true;
    else if (started) restore();
  });
  addRecentPart(hit.symbol);
  await doc.placeSymbol(hit.symbol);
  if (doc.editor.modeKind === "place") started = true;
  else restore();
}
