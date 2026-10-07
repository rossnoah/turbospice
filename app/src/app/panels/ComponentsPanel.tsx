/**
 * Components panel: the symbol library by category with small previews and
 * a search box. Click a part to place it on the active schematic, or drag it
 * onto the sheet.
 */
import { ChevronDown, ChevronRight, Loader2, Search } from "lucide-react";
import { useEffect, useMemo, useState, type JSX } from "react";
import { dirname } from "../../bridge";
import type { IndexEntry } from "../../bridge/engine";
import type { SymbolDef } from "../../model/schematic";
import { executeCommand } from "../../commands/registry";
import { SchematicController } from "../../schematic/controller";
import { PART_DND } from "../../schematic/dnd";
import { loadIndex, previewDef, type Loaded } from "../../schematic/PartBrowser";
import { searchParts } from "../../schematic/partSearch";
import { SymbolPreview } from "../../schematic/SymbolPreview";
import { addRecentPart, settings } from "../../settings/settings";
import { notify } from "../../ui/toast";
import { useEmitter, useStore } from "../../util/store";
import { workspace } from "../../workspace/workspace";
import { categoryOf, compareCategories } from "./partCategories";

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
  return (
    <button
      className="cp-tile"
      draggable
      onDragStart={(ev) => {
        ev.dataTransfer.setData(PART_DND, e.name);
        ev.dataTransfer.effectAllowed = "copy";
      }}
      onClick={() => place(e)}
      title={`${bare}${e.description ? ` — ${e.description}` : ""}\nClick to place, or drag onto the schematic`}
    >
      <Thumb e={e} />
      <span className="cp-name">{bare}</span>
    </button>
  );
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
    return [...m.entries()].sort((a, b) => compareCategories(a[0], b[0]));
  }, [loaded]);

  const hits = useMemo(() => (loaded && q.trim() ? searchParts(loaded.recs, q, {}, s.recentParts).slice(0, 60) : null), [loaded, q, s.recentParts]);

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
        <input placeholder="Search parts (e.g. opamp, 1N4148)" value={q} onChange={(e) => setQ(e.target.value)} spellCheck={false} autoCorrect="off" />
      </label>
      {!doc && <div className="cp-note">Open a schematic to place parts.</div>}
      <div className="cp-scroll">
        {error && <div className="cp-note err">Library unavailable: {error}</div>}
        {!loaded && !error && (
          <div className="cp-note">
            <Loader2 size={13} className="spin" /> Loading the symbol library…
          </div>
        )}
        {hits && (
          <div className="cp-grid">
            {hits.map((h) => (
              <Tile key={h.rec.entry.path} e={h.rec.entry} />
            ))}
            {!hits.length && <div className="cp-note">No parts match “{q}”.</div>}
          </div>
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
