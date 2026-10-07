/**
 * The part browser ("Place component", P): fuzzy search over every symbol in
 * the library roots, a folder sidebar, a live preview with the symbol's
 * description and attributes, and keyboard-first placement.
 *
 * - type to search (`folder\name` terms and description words work too);
 * - ↑/↓, PgUp/PgDn, Home/End move; Alt+↑/↓ change folder;
 * - Enter or a click places the part (it then follows the cursor).
 */
import { BookOpen, ChevronDown, ChevronRight, Clock, Cpu, ExternalLink, FolderOpen, Library, Loader2, RefreshCw, Search } from "lucide-react";
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { bridge, dirname } from "../bridge";
import { readSymbol, refreshLibrary, symbolIndex, type IndexEntry, type SymbolIndex } from "../bridge/engine";
import { forgetLibraries, loadModelParts } from "../bridge/library";
import type { SymbolDef } from "../model/schematic";
import { libArgs, settings } from "../settings/settings";
import { Dialog, openModal } from "../ui/modal";
import { highlightRuns } from "./fuzzy";
import { workspace } from "../workspace/workspace";
import { folderTree, prepareParts, searchPartNumbers, searchParts, type FolderNode, type ModelPart, type PartFilter, type PartHit, type PartNumberHit, type PartRecord } from "./partSearch";
import { placePartNumber } from "./placePart";
import type { SchematicController } from "./controller";
import { SymbolPreview } from "./SymbolPreview";
import "./partBrowser.css";

const ROW = 44;

export interface Loaded {
  index: SymbolIndex;
  recs: PartRecord[];
}

const indexCache = new Map<string, Promise<Loaded>>();

export function loadIndex(dir: string | null, force = false): Promise<Loaded> {
  const lib = libArgs();
  const key = JSON.stringify([dir, lib]);
  if (force) {
    indexCache.clear();
    defCache.clear();
    forgetLibraries();
  }
  let p = indexCache.get(key);
  if (!p) {
    p = (force ? refreshLibrary() : Promise.resolve()).then(() => symbolIndex(dir, lib)).then((index) => ({ index, recs: prepareParts(index.entries) }));
    p.catch(() => indexCache.delete(key));
    indexCache.set(key, p);
  }
  return p;
}

const defCache = new Map<string, Promise<SymbolDef | null>>();
export function previewDef(e: IndexEntry): Promise<SymbolDef | null> {
  let p = defCache.get(e.path);
  if (!p) {
    p = readSymbol(e.path, e.name).catch(() => null);
    defCache.set(e.path, p);
  }
  return p;
}

function activeSchematic(): SchematicController | null {
  const d = workspace.activeDoc() as SchematicController | null;
  return d && d.kind === "schematic" && typeof d.placeSymbol === "function" ? d : null;
}

/** Example folders: next to the LTspice library (`…/LTspice/examples`), and the schematic's folder. */
async function findExamples(symbol: string, dir: string | null): Promise<string[]> {
  const roots: string[] = [];
  const lib = settings.get().ltspiceLib.trim();
  if (lib) roots.push(`${dirname(lib)}/examples`);
  if (dir) roots.push(dir);
  if (!roots.length) return [];
  return bridge.engine<string[]>("examples_using", { roots, symbol, limit: 20 }).catch(() => []);
}

async function openExample(path: string, close: (r: string | null) => void): Promise<void> {
  close(null);
  const { openPath } = await import("../app/documents");
  await openPath(path);
}

/** Instance attributes for the preview (what a fresh placement shows). */
function previewAttrs(e: IndexEntry): [string, string][] {
  const prefix = e.prefix || "X";
  const attrs: [string, string][] = [["InstName", `${prefix}1`]];
  return attrs;
}

function Highlight({ text, positions }: { text: string; positions: number[] }): ReactNode {
  return highlightRuns(text, positions).map((r, i) => (r.hit ? <mark key={i}>{r.text}</mark> : <span key={i}>{r.text}</span>));
}

function folderKey(f: PartFilter): string {
  return f.root === undefined ? "all" : `${f.root}\n${f.folder ?? "\u0000"}`;
}

function nodeFilter(n: FolderNode | null): PartFilter {
  if (!n) return {};
  return n.folder === "\u0000" ? { root: n.root } : { root: n.root, folder: n.folder };
}

function PartBrowserBody({ dir, close }: { dir: string | null; close: (r: string | null) => void }) {
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const [filter, setFilter] = useState<PartFilter>({});
  const [sel, setSel] = useState(0);
  const [scrollTop, setScrollTop] = useState(0);
  const [viewH, setViewH] = useState(400);
  const [def, setDef] = useState<SymbolDef | null | undefined>(undefined);
  const listRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const lastMouse = useRef<{ x: number; y: number } | null>(null);
  const recent = settings.get().recentParts;
  const [collapsed, setCollapsed] = useState<Set<number>>(() => new Set());
  const [modelParts, setModelParts] = useState<ModelPart[] | null>(null);
  const [examples, setExamples] = useState<{ key: string; paths: string[] | null } | null>(null);

  const reload = (force: boolean) => {
    setError(null);
    if (force) setLoaded(null);
    loadIndex(dir, force)
      .then(setLoaded)
      .catch((e: unknown) => setError(e instanceof Error ? e.message : String(e)));
  };
  useEffect(() => reload(false), []); // eslint-disable-line react-hooks/exhaustive-deps

  const tree = useMemo(() => (loaded ? folderTree(loaded.recs, loaded.index.roots) : []), [loaded]);
  const wantParts = q.trim().length >= 2 && /\d/.test(q);
  useEffect(() => {
    if (!wantParts || modelParts) return;
    const doc = activeSchematic();
    void loadModelParts(doc?.schematic ?? null, dir).then(setModelParts, () => setModelParts([]));
  }, [wantParts, modelParts, dir]);
  const partHits: PartNumberHit[] = useMemo(() => (wantParts && modelParts ? searchPartNumbers(modelParts, q, 12) : []), [wantParts, modelParts, q]);
  const placePart = (h: PartNumberHit) => {
    const doc = activeSchematic();
    close(null);
    if (doc) void placePartNumber(doc, h);
  };
  const hits: PartHit[] = useMemo(() => (loaded ? searchParts(loaded.recs, q, filter, recent) : []), [loaded, q, filter, recent]);
  const cur = hits[Math.min(sel, hits.length - 1)];
  const curEntry = cur?.rec.entry;

  useEffect(() => {
    if (!curEntry) {
      setDef(undefined);
      return;
    }
    let live = true;
    const t = setTimeout(() => {
      void previewDef(curEntry).then((d) => {
        if (live) setDef(d);
      });
    }, 0);
    return () => {
      live = false;
      clearTimeout(t);
    };
  }, [curEntry]);

  useLayoutEffect(() => {
    const el = listRef.current;
    if (!el) return;
    setViewH(el.clientHeight);
    const ro = new ResizeObserver(() => setViewH(el.clientHeight));
    ro.observe(el);
    return () => ro.disconnect();
  }, [loaded]);

  // Keep the selection in view.
  useLayoutEffect(() => {
    const el = listRef.current;
    if (!el) return;
    const top = sel * ROW;
    if (top < el.scrollTop) el.scrollTop = top;
    else if (top + ROW > el.scrollTop + el.clientHeight) el.scrollTop = top + ROW - el.clientHeight;
  }, [sel]);

  const place = (h: PartHit | undefined) => {
    if (h) close(h.rec.entry.name);
  };

  const move = (to: number) => setSel(Math.max(0, Math.min(hits.length - 1, to)));
  const page = Math.max(1, Math.floor(viewH / ROW) - 1);

  const stepFolder = (d: number) => {
    const keys = ["all", ...tree.map((n) => folderKey(nodeFilter(n)))];
    const i = keys.indexOf(folderKey(filter));
    const j = Math.max(0, Math.min(keys.length - 1, i + d));
    setFilter(j === 0 ? {} : nodeFilter(tree[j - 1]));
    setSel(0);
  };

  const onKey = (e: React.KeyboardEvent) => {
    const k = e.key;
    if (e.altKey && (k === "ArrowUp" || k === "ArrowDown")) {
      e.preventDefault();
      stepFolder(k === "ArrowUp" ? -1 : 1);
    } else if (k === "ArrowDown") {
      e.preventDefault();
      move(sel + 1);
    } else if (k === "ArrowUp") {
      e.preventDefault();
      move(sel - 1);
    } else if (k === "PageDown") {
      e.preventDefault();
      move(sel + page);
    } else if (k === "PageUp") {
      e.preventDefault();
      move(sel - page);
    } else if ((k === "Home" || k === "End") && (e.ctrlKey || e.metaKey || !q)) {
      e.preventDefault();
      move(k === "Home" ? 0 : hits.length - 1);
    }
  };

  const first = Math.max(0, Math.floor(scrollTop / ROW) - 6);
  const last = Math.min(hits.length, Math.ceil((scrollTop + viewH) / ROW) + 6);
  const roots = loaded?.index.roots ?? [];
  const activeKey = folderKey(filter);
  const total = loaded?.recs.length ?? 0;

  return (
    <Dialog
      title="Place component"
      className="pb-dialog"
      onClose={() => close(null)}
      onSubmit={() => (cur ? place(cur) : partHits[0] ? placePart(partHits[0]) : undefined)}
      footer={
        <>
          <span className="pb-keys">
            <kbd>↑</kbd>
            <kbd>↓</kbd> select · <kbd>Enter</kbd> or click to place · <kbd>Alt</kbd>+<kbd>↑↓</kbd> folder · <kbd>Esc</kbd> close
          </span>
          <span style={{ flex: 1 }} />
          <button className="ts-btn" onClick={() => reload(true)} title="Re-scan the library folders">
            <RefreshCw size={14} /> Rescan
          </button>
          <button className="ts-btn primary" onClick={() => place(cur)} disabled={!cur}>
            Place
          </button>
        </>
      }
    >
      <div className="pb-search">
        <Search size={16} />
        <input
          ref={inputRef}
          className="pb-input"
          autoFocus
          value={q}
          spellCheck={false}
          placeholder="Search symbols: name, folder\name, or words from the description"
          aria-label="Search symbols"
          onKeyDown={onKey}
          onChange={(e) => {
            setQ(e.target.value);
            setSel(0);
            if (listRef.current) listRef.current.scrollTop = 0;
          }}
        />
        <span className="pb-count">{loaded ? `${hits.length.toLocaleString()} of ${total.toLocaleString()}` : ""}</span>
      </div>
      <div className="pb-main">
        <nav className="pb-folders" aria-label="Folders">
          <button
            className={`pb-folder${activeKey === "all" ? " active" : ""}`}
            onClick={() => {
              setFilter({});
              setSel(0);
              inputRef.current?.focus();
            }}
          >
            <Library size={13} /> <span className="pb-folder-name">All symbols</span> <span className="pb-n">{total || ""}</span>
          </button>
          {tree.map((n) => {
            const f = nodeFilter(n);
            const key = folderKey(f);
            if (n.depth > 0 && collapsed.has(n.root)) return null;
            const hasKids = n.depth === 0 && tree.some((m) => m.root === n.root && m.depth > 0);
            return (
              <button
                key={key}
                className={`pb-folder depth-${n.depth}${activeKey === key ? " active" : ""}`}
                title={n.depth === 0 ? roots[n.root]?.path : n.label}
                onClick={() => {
                  setFilter(f);
                  setSel(0);
                  inputRef.current?.focus();
                }}
              >
                {hasKids ? (
                  <span
                    className="pb-twisty"
                    role="button"
                    aria-label={collapsed.has(n.root) ? "Expand" : "Collapse"}
                    aria-expanded={!collapsed.has(n.root)}
                    onClick={(e) => {
                      e.stopPropagation();
                      const c = new Set(collapsed);
                      if (c.has(n.root)) c.delete(n.root);
                      else c.add(n.root);
                      setCollapsed(c);
                    }}
                  >
                    {collapsed.has(n.root) ? <ChevronRight size={12} /> : <ChevronDown size={12} />}
                  </span>
                ) : null}
                {n.depth === 0 ? <FolderOpen size={13} className="pb-root-ic" /> : null}
                <span className="pb-folder-name">{n.label}</span>
                <span className="pb-n">{n.count}</span>
              </button>
            );
          })}
        </nav>
        <div className="pb-center">
        {wantParts && (
          <div className="pb-parts" aria-label="Part numbers">
            <span className="pb-parts-label">
              <Cpu size={13} /> Parts
            </span>
            {!modelParts && <Loader2 size={13} className="spin" />}
            {modelParts && !partHits.length && <span className="pb-nodesc">No part numbers match.</span>}
            {partHits.map((h) => (
              <button key={`${h.part.kind}|${h.part.name}|${h.part.source}`} className="pb-part" onClick={() => placePart(h)} title={`Place ${h.part.name} as ${h.symbol}${h.attrs.Prefix ? " (Prefix X)" : ""}`}>
                <b>{h.part.name}</b> <span>{h.part.source}</span>
              </button>
            ))}
          </div>
        )}
        <div
          className="pb-list"
          ref={listRef}
          role="listbox"
          aria-label="Symbols"
          onScroll={(e) => setScrollTop((e.target as HTMLDivElement).scrollTop)}
        >
          {!loaded && !error && (
            <div className="pb-empty">
              <Loader2 size={16} className="spin" /> Indexing the symbol library…
            </div>
          )}
          {error && <div className="pb-empty err">Couldn&apos;t read the library: {error}</div>}
          {loaded && hits.length === 0 && <div className="pb-empty">No symbol matches “{q}”.</div>}
          <div style={{ height: hits.length * ROW, position: "relative" }}>
            {hits.slice(first, last).map((h, k) => {
              const i = first + k;
              const en = h.rec.entry;
              const desc = en.description;
              const dr = h.descRange;
              return (
                <div
                  key={en.path}
                  role="option"
                  aria-selected={i === sel}
                  className={`pb-row${i === sel ? " active" : ""}`}
                  style={{ top: i * ROW }}
                  onMouseMove={(e) => {
                    const p = { x: e.clientX, y: e.clientY };
                    const lm = lastMouse.current;
                    lastMouse.current = p;
                    if (lm && (lm.x !== p.x || lm.y !== p.y) && sel !== i) setSel(i);
                  }}
                  onClick={() => place(h)}
                >
                  <div className="pb-row-main">
                    {h.recent && <Clock size={12} className="pb-recent" aria-label="recently placed" />}
                    <span className="pb-name">
                      <Highlight text={h.rec.bare} positions={h.namePos} />
                    </span>
                    {en.folder && <span className="pb-dir">{en.folder}</span>}
                    {roots.length > 1 && <span className="pb-root">{roots[en.root]?.label}</span>}
                  </div>
                  <div className="pb-desc">
                    {dr ? (
                      <>
                        {desc.slice(0, dr[0])}
                        <mark>{desc.slice(dr[0], dr[1])}</mark>
                        {desc.slice(dr[1])}
                      </>
                    ) : (
                      desc || <span className="pb-nodesc">{en.kind === "BLOCK" ? "Hierarchical block" : "No description"}</span>
                    )}
                  </div>
                  {en.prefix && <span className="pb-prefix">{en.prefix}</span>}
                </div>
              );
            })}
          </div>
        </div>
        </div>
        <aside className="pb-detail">
          {curEntry ? (
            <>
              <div className="pb-preview">
                {def === undefined ? <Loader2 size={18} className="spin" /> : def === null ? <span className="pb-nodesc">Can&apos;t read this symbol</span> : <SymbolPreview def={def} name={curEntry.name} attrs={previewAttrs(curEntry)} />}
              </div>
              <div className="pb-title">{cur.rec.bare}</div>
              <div className="pb-sub">
                {[roots[curEntry.root]?.label, curEntry.folder].filter(Boolean).join(" › ")}
              </div>
              {curEntry.description && <p className="pb-about">{curEntry.description}</p>}
              <dl className="pb-props">
                {curEntry.prefix && (
                  <>
                    <dt>Prefix</dt>
                    <dd>{curEntry.prefix}</dd>
                  </>
                )}
                {curEntry.value && (
                  <>
                    <dt>Value</dt>
                    <dd>{curEntry.value}</dd>
                  </>
                )}
                {curEntry.spiceModel && (
                  <>
                    <dt>Model</dt>
                    <dd>{curEntry.spiceModel}</dd>
                  </>
                )}
                <dt>Pins</dt>
                <dd>{def ? def.pins.map((p) => p.name || "?").join(", ") || "none" : curEntry.pins}</dd>
                <dt>Type</dt>
                <dd>{curEntry.kind === "BLOCK" ? "Hierarchical block" : "Cell"}</dd>
              </dl>
              <div className="pb-path" title={curEntry.path}>
                {curEntry.path}
              </div>
              <div className="pb-links">
                <button
                  className="ts-btn"
                  onClick={() => {
                    const key = curEntry.name;
                    setExamples({ key, paths: null });
                    void findExamples(curEntry.name, dir).then((paths) => setExamples((e) => (e?.key === key ? { key, paths } : e)));
                  }}
                  title="Schematics in the examples folder that use this symbol"
                >
                  <BookOpen size={14} className="pb-ic-green" /> Examples
                </button>
                <button className="ts-btn" onClick={() => window.open(`https://www.google.com/search?q=${encodeURIComponent(`${cur.rec.bare} datasheet`)}`, "_blank", "noopener")} title="Search the web for a datasheet">
                  <ExternalLink size={14} className="pb-ic-blue" /> Datasheet
                </button>
              </div>
              {examples?.key === curEntry.name && (
                <div className="pb-examples">
                  {examples.paths === null ? (
                    <Loader2 size={13} className="spin" />
                  ) : examples.paths.length ? (
                    examples.paths.map((p) => (
                      <button key={p} className="pb-example" title={p} onClick={() => void openExample(p, close)}>
                        {p.split(/[\\/]/).pop()}
                      </button>
                    ))
                  ) : (
                    <span className="pb-nodesc">No examples found.</span>
                  )}
                </div>
              )}
            </>
          ) : (
            <div className="pb-nodesc">Nothing selected</div>
          )}
        </aside>
      </div>
    </Dialog>
  );
}

/** Show the part browser; resolves to the symbol name to place (or null). */
export function partBrowser(schematicDir: string | null): Promise<string | null> {
  return openModal<string | null>((close) => <PartBrowserBody dir={schematicDir} close={close} />);
}
