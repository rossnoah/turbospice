/**
 * Components panel: the symbol library by category with small previews and
 * a search box. Click a part to place it on the active schematic, or drag it
 * onto the sheet. Typing a part number (`1N4148`, `2N3904`) also lists
 * "Parts" from the component lists and included libraries; placing one uses
 * the generic symbol with its Value set.
 */
import { ChevronDown, ChevronRight, Cpu, Loader2, Search } from "lucide-react";
import { useEffect, useMemo, useState, type JSX } from "react";
import { dirname } from "../../bridge";
import type { IndexEntry } from "../../bridge/engine";
import { loadModelParts } from "../../bridge/library";
import type { SymbolDef } from "../../model/schematic";
import { executeCommand } from "../../commands/registry";
import { SchematicController } from "../../schematic/controller";
import { PART_DND } from "../../schematic/dnd";
import { loadIndex, previewDef, type Loaded } from "../../schematic/PartBrowser";
import { searchPartNumbers, searchParts, type ModelPart, type PartNumberHit } from "../../schematic/partSearch";
import { placePartNumber } from "../../schematic/placePart";
import { SymbolPreview } from "../../schematic/SymbolPreview";
import { addRecentPart, settings } from "../../settings/settings";
import { notify } from "../../ui/toast";
import { useEmitter, useStore } from "../../util/store";
import { workspace } from "../../workspace/workspace";
import { categoryOf, compareCategories, compareTiles, tileLabel } from "./partCategories";

const PER_CATEGORY = 48;
/** Thumbnails show the bare body (no InstName/Value text). */
const NO_ATTRS: [string, string][] = [];

function activeSchematic(): SchematicController | null {
  const d = workspace.activeDoc();
  return d instanceof SchematicController && d.kind === "schematic" ? d : null;
}

function place(e: IndexEntry) {
  const doc = activeSchematic();
  if (!doc) {
    notify("Open or create a schematic to place parts.", "info");
    return;
  }
  addRecentPart(e.name);
  void doc.placeSymbol(e.name);
}

function placePart(h: PartNumberHit) {
  const doc = activeSchematic();
  if (!doc) {
    notify("Open or create a schematic to place parts.", "info");
    return;
  }
  void placePartNumber(doc, h);
}

function Thumb({ e }: { e: IndexEntry }) {
  const [def, setDef] = useState<SymbolDef | null | undefined>(undefined);
  useEffect(() => {
    let live = true;
    void previewDef(e).then((d) => live && setDef(d));
    return () => {
      live = false;
    };
  }, [e]);
  return def ? <SymbolPreview def={def} name={e.name} className="cp-thumb" maxScale={0.8} pad={3} attrs={NO_ATTRS} /> : <span className="cp-thumb" />;
}

function Tile({ e }: { e: IndexEntry }) {
  const bare = e.name.split(/[\\/]+/).pop() ?? e.name;
  const label = tileLabel(bare);
  return (
    <button
      className="cp-tile"
      draggable
      onDragStart={(ev) => {
        ev.dataTransfer.setData(PART_DND, e.name);
        ev.dataTransfer.effectAllowed = "copy";
      }}
      onClick={() => place(e)}
      title={`${label}${label !== bare ? ` (${bare})` : ""}${e.description ? ` — ${e.description}` : ""}\nClick to place, or drag onto the schematic`}
    >
      <Thumb e={e} />
      <span className="cp-name">{label}</span>
    </button>
  );
}

function PartTile({ h, entry }: { h: PartNumberHit; entry: IndexEntry | undefined }) {
  return (
    <button className="cp-tile cp-part" onClick={() => placePart(h)} title={`${h.part.name}${h.part.mfg ? ` · ${h.part.mfg}` : ""}\nFrom ${h.part.source}; placed as ${h.symbol}${h.attrs.Prefix ? " (Prefix X)" : ""}`}>
      {entry ? <Thumb e={entry} /> : <Cpu size={22} className="cp-thumb cp-chip" />}
      <span className="cp-name">{h.part.name}</span>
      <span className="cp-src">{h.part.source}</span>
    </button>
  );
}

/** Part-number index for the active schematic's folder and includes (loaded on first search). */
function useModelParts(enabled: boolean, doc: SchematicController | null): ModelPart[] | null {
  const [parts, setParts] = useState<ModelPart[] | null>(null);
  const sch = doc?.schematic ?? null;
  const dir = doc?.path ? dirname(doc.path) : null;
  const lib = useStore(settings).ltspiceLib;
  useEffect(() => {
    if (!enabled) return;
    let live = true;
    loadModelParts(sch, dir)
      .then((p) => live && setParts(p))
      .catch(() => live && setParts([]));
    return () => {
      live = false;
    };
  }, [enabled, sch, dir, lib]);
  return parts;
}

export function ComponentsPanel(): JSX.Element {
  useEmitter(workspace.changed);
  const s = useStore(settings);
  const doc = activeSchematic();
  const dir = doc?.path ? dirname(doc.path) : null;
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const [open, setOpen] = useState<Set<string>>(() => new Set(["Passives", "Sources", "Semiconductors"]));

  useEffect(() => {
    let live = true;
    setError(null);
    loadIndex(dir)
      .then((l) => live && setLoaded(l))
      .catch((e: unknown) => live && setError(e instanceof Error ? e.message : String(e)));
    return () => {
      live = false;
    };
  }, [dir, s.symbolPaths, s.ltspiceLib]);

  const cats = useMemo(() => {
    const m = new Map<string, IndexEntry[]>();
    for (const r of loaded?.recs ?? []) {
      const c = categoryOf(r.entry.folder, r.bare);
      if (!m.has(c)) m.set(c, []);
      m.get(c)!.push(r.entry);
    }
    for (const list of m.values()) list.sort((a, b) => compareTiles(a.name.split(/[\\/]+/).pop() ?? a.name, b.name.split(/[\\/]+/).pop() ?? b.name));
    return [...m.entries()].sort((a, b) => compareCategories(a[0], b[0]));
  }, [loaded]);

  const query = q.trim();
  const hits = useMemo(() => (loaded && query ? searchParts(loaded.recs, query, {}, s.recentParts).slice(0, 60) : null), [loaded, query, s.recentParts]);
  const wantParts = query.length >= 2 && /\d/.test(query);
  const modelParts = useModelParts(wantParts, doc);
  const partHits = useMemo(() => (wantParts && modelParts ? searchPartNumbers(modelParts, query, 24) : []), [wantParts, modelParts, query]);
  const bySymbol = useMemo(() => new Map((loaded?.recs ?? []).map((r) => [r.entry.name.toLowerCase(), r.entry])), [loaded]);

  const toggle = (c: string) => {
    const n = new Set(open);
    if (n.has(c)) n.delete(c);
    else n.add(c);
    setOpen(n);
  };

  return (
    <div className="cp-root">
      <label className="cp-search">
        <Search size={13} />
        <input placeholder="Search parts (e.g. opamp, 1N4148)" value={q} onChange={(e) => setQ(e.target.value)} spellCheck={false} autoCorrect="off" aria-label="Search parts" />
      </label>
      {!doc && <div className="cp-note">Open a schematic to place parts.</div>}
      <div className="cp-scroll">
        {error && <div className="cp-note err">Library unavailable: {error}</div>}
        {!loaded && !error && (
          <div className="cp-note">
            <Loader2 size={13} className="spin" /> Loading the symbol library…
          </div>
        )}
        {wantParts && (
          <div className="cp-cat">
            <div className="cp-cat-head static">
              <Cpu size={13} className="cp-parts-ic" />
              <span>Parts</span>
              <span className="cp-count">{modelParts ? partHits.length : "…"}</span>
            </div>
            {partHits.length > 0 && (
              <div className="cp-grid" aria-label="Part numbers">
                {partHits.map((h) => (
                  <PartTile key={`${h.part.kind}|${h.part.name}|${h.part.source}`} h={h} entry={bySymbol.get(h.symbol.toLowerCase())} />
                ))}
              </div>
            )}
            {modelParts && !partHits.length && <div className="cp-note">No part numbers match “{query}”.</div>}
          </div>
        )}
        {hits && (
          <>
            {wantParts && (
              <div className="cp-cat-head static">
                <span>Symbols</span>
                <span className="cp-count">{hits.length}</span>
              </div>
            )}
            <div className="cp-grid">
              {hits.map((h) => (
                <Tile key={h.rec.entry.path} e={h.rec.entry} />
              ))}
              {!hits.length && <div className="cp-note">No symbols match “{q}”.</div>}
            </div>
          </>
        )}
        {!hits &&
          cats.map(([c, list]) => {
            const isOpen = open.has(c);
            return (
              <div key={c} className="cp-cat">
                <button className="cp-cat-head" onClick={() => toggle(c)} aria-expanded={isOpen}>
                  {isOpen ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
                  <span>{c}</span>
                  <span className="cp-count">{list.length}</span>
                </button>
                {isOpen && (
                  <div className="cp-grid">
                    {list.slice(0, PER_CATEGORY).map((e) => (
                      <Tile key={e.path} e={e} />
                    ))}
                    {list.length > PER_CATEGORY && (
                      <button className="cp-more" onClick={() => executeCommand("sch.component")}>
                        {list.length - PER_CATEGORY} more in the part browser…
                      </button>
                    )}
                  </div>
                )}
              </div>
            );
          })}
      </div>
    </div>
  );
}
