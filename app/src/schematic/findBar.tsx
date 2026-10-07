/**
 * Find in schematic (P1-15): a small bar over the canvas (Ctrl+F) that
 * searches part names, values and other attributes, net labels and text.
 * Each match is selected and zoomed to; Enter and Shift+Enter step through
 * them, Esc closes.
 */
import { ChevronDown, ChevronUp, Search, X } from "lucide-react";
import { useEffect, useRef, type JSX } from "react";
import { getAttr, type Schematic, type SymbolDef } from "../model/schematic";
import { useStore } from "../util/store";
import type { SchematicController } from "./controller";

export interface FindMatch {
  id: string;
  kind: "symbol" | "flag" | "text";
  /** What matched, for the bar ("R1", "Value 10k", "label OUT"). */
  label: string;
  /** Lower is better: exact names first, then prefixes, then substrings. */
  score: number;
}

/** Items matching `query` (case-insensitive), best first, in document order within a score. */
export function findMatches(sch: Schematic, query: string, defOf: (name: string) => SymbolDef | null | undefined = () => null): FindMatch[] {
  const q = query.trim().toLowerCase();
  if (!q) return [];
  const out: (FindMatch & { order: number })[] = [];
  let order = 0;
  const grade = (s: string): number | null => {
    const v = s.toLowerCase();
    if (v === q) return 0;
    if (v.startsWith(q)) return 1;
    if (v.includes(q)) return 2;
    return null;
  };
  for (const s of sch.symbols) {
    const name = getAttr(s.attrs, "InstName") ?? "";
    const acc: { best: { score: number; label: string } | null } = { best: null };
    const consider = (text: string, label: string, bias: number) => {
      const score = grade(text);
      if (score === null) return;
      if (!acc.best || score + bias < acc.best.score) acc.best = { score: score + bias, label };
    };
    consider(name, name, 0);
    const value = getAttr(s.attrs, "Value") ?? getAttr(defOf(s.name)?.attrs ?? [], "Value") ?? "";
    consider(value, `${name} = ${value}`, 0.5);
    for (const [k, v] of s.attrs) if (!/^(instname|value)$/i.test(k)) consider(v, `${name} ${k} ${v}`, 0.7);
    const sym = s.name.split(/[\\/]+/).pop() ?? s.name;
    consider(sym, `${name} (${sym})`, 0.8);
    if (acc.best) out.push({ id: s.id, kind: "symbol", label: acc.best.label, score: acc.best.score, order: order++ });
  }
  for (const f of sch.flags) {
    const g = grade(f.name === "0" ? "gnd" : f.name);
    if (g !== null) out.push({ id: f.id, kind: "flag", label: f.name === "0" ? "ground" : `label ${f.name}`, score: g + 0.3, order: order++ });
  }
  for (const t of sch.texts) {
    const g = grade(t.text);
    if (g !== null) out.push({ id: t.id, kind: "text", label: t.text.split("\n")[0].slice(0, 40), score: g + 0.9, order: order++ });
  }
  out.sort((a, b) => a.score - b.score || a.order - b.order);
  return out.map(({ order: _o, ...m }) => m);
}

/** The bar itself; shown while `doc.find` is open. */
export function FindBar({ doc }: { doc: SchematicController }): JSX.Element | null {
  const f = useStore(doc.find);
  const input = useRef<HTMLInputElement>(null);
  const open = f !== null;
  useEffect(() => {
    if (open) {
      input.current?.focus();
      input.current?.select();
    }
  }, [open]);
  if (!f) return null;
  const cur = f.matches[f.index];
  return (
    <div className="sch-find" role="search" aria-label="Find in schematic" onPointerDown={(e) => e.stopPropagation()}>
      <Search size={14} className="sch-find-ic" />
      <input
        ref={input}
        className="sch-find-input"
        value={f.query}
        placeholder="Find part, value, net label or text"
        aria-label="Find"
        spellCheck={false}
        onChange={(e) => doc.setFindQuery(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            doc.findStep(e.shiftKey ? -1 : 1);
          } else if (e.key === "Escape") {
            e.preventDefault();
            e.stopPropagation();
            doc.closeFind();
          }
        }}
      />
      <span className="sch-find-count" aria-live="polite">
        {f.query.trim() ? (f.matches.length ? `${f.index + 1} of ${f.matches.length}` : "No matches") : ""}
      </span>
      {cur && <span className="sch-find-what">{cur.label}</span>}
      <button type="button" title="Previous match (Shift+Enter)" aria-label="Previous match" disabled={!f.matches.length} onClick={() => doc.findStep(-1)}>
        <ChevronUp size={14} />
      </button>
      <button type="button" title="Next match (Enter)" aria-label="Next match" disabled={!f.matches.length} onClick={() => doc.findStep(1)}>
        <ChevronDown size={14} />
      </button>
      <button type="button" title="Close (Esc)" aria-label="Close find" onClick={() => doc.closeFind()}>
        <X size={14} />
      </button>
    </div>
  );
}
