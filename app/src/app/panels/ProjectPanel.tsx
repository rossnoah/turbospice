/**
 * Project panel: the open documents as a design tree.
 *
 * - Schematics list their hierarchical blocks, and the blocks of those
 *   sheets, all the way down (read from the editors or the files). Click a
 *   block to open its sheet as that instance (probing and .op data follow the
 *   instance path); an open instance is marked and simply activated.
 * - Netlists and model libraries list their outline: subcircuits (with the
 *   models defined inside), models, parameters, includes and analyses. Click
 *   to go to the line; an include opens the file.
 * - Results of a source (its waveforms, log and generated netlist) sit under
 *   that schematic or netlist, so each design is one tree (G-13).
 * - A breadcrumb shows where the active document sits (sheet hierarchy, or
 *   the source a results view belongs to), with Up; it is there for every
 *   kind of document.
 */
import { ArrowUpToLine, Boxes, ChevronDown, ChevronRight, CircuitBoard, FileCode2, FileInput, FileText, LineChart, Box, Play, ScrollText, Shapes, Variable } from "lucide-react";
import { useEffect, useState, type JSX } from "react";
import { basename, bridge, dirname } from "../../bridge";
import { loadSymbols, openSchematic } from "../../bridge/engine";
import { getAttr } from "../../model/schematic";
import { NetlistController } from "../../netlist";
import { openInclude } from "../../netlist/actions";
import type { OutlineItem } from "../../netlist/netlistText";
import { SchematicController } from "../../schematic/controller";
import { bareSymbolName, isHierBlock } from "../../schematic/hierDiagnostics";
import { libArgs } from "../../settings/settings";
import { Emitter, useEmitter } from "../../util/store";
import { WaveformController } from "../../waveform";
import type { DocController } from "../../workspace/types";
import { workspace } from "../../workspace/workspace";
import { upToParent } from "../../symbol/hierarchy";
import { sourceDocOf } from "../simulate";
import "./projectPanel.css";

const INDENT = 14;

function icon(d: DocController) {
  if (d.kind === "symbol") return <Shapes size={14} className="pj-ic sym" />;
  if (d instanceof SchematicController) return <CircuitBoard size={14} className="pj-ic sch" />;
  if (d instanceof WaveformController) return <LineChart size={14} className="pj-ic wave" />;
  if (d instanceof NetlistController && d.readOnly) return <ScrollText size={14} className="pj-ic log" />;
  if (d instanceof NetlistController && d.isLibrary) return <FileCode2 size={14} className="pj-ic lib" />;
  return <FileText size={14} className="pj-ic net" />;
}

// ---------------------------------------------------------------- hierarchy below a sheet

/** A block placed on a sheet. */
interface BlockRef {
  instName: string;
  symbolName: string;
  /** The block's sheet, if found. */
  sheet: string | null;
  /** Still looking for the sheet (not shown as missing yet). */
  pending?: boolean;
}

const tree = { changed: new Emitter(), cache: new Map<string, { at: number; blocks: BlockRef[] | null }>() };

async function sheetFor(symbolName: string, source: string | undefined, here: string | null): Promise<string | null> {
  const bare = bareSymbolName(symbolName);
  const dirs = [source && !source.startsWith("builtin:") ? dirname(source) : null, here].filter((d): d is string => !!d);
  for (const d of dirs) {
    const p = `${d}/${bare}.asc`;
    if (await bridge.fileExists(p).catch(() => false)) return p;
  }
  return null;
}

/** Resolved block sheets (`sheetFor`), keyed by symbol, source and folder; `undefined` while looking. */
const sheetPaths = new Map<string, { at: number; path: string | null | undefined }>();

function resolvedSheet(symbolName: string, source: string | undefined, here: string | null): string | null | undefined {
  const key = `${symbolName}|${source ?? ""}|${here ?? ""}`.toLowerCase();
  const hit = sheetPaths.get(key);
  if (hit && performance.now() - hit.at < 4000) return hit.path;
  const entry = { at: performance.now(), path: hit?.path };
  sheetPaths.set(key, entry);
  void sheetFor(symbolName, source, here).then((p) => {
    const changed = p !== entry.path;
    entry.path = p;
    entry.at = performance.now();
    if (changed) tree.changed.emit();
  });
  return entry.path;
}

/** Blocks of a sheet on disk (or in an open editor), cached a few seconds. */
function blocksOfSheet(path: string): BlockRef[] | null {
  const key = path.toLowerCase();
  const hit = tree.cache.get(key);
  if (hit && performance.now() - hit.at < 4000) return hit.blocks;
  tree.cache.set(key, { at: performance.now(), blocks: hit?.blocks ?? null });
  void (async () => {
    const open = workspace.findByPath(path);
    const sch = open instanceof SchematicController ? open.schematic : await openSchematic(path);
    const names = [...new Set(sch.symbols.map((s) => s.name))];
    const defs = names.length ? await loadSymbols(names, dirname(path), libArgs()) : [];
    const out: BlockRef[] = [];
    for (const s of sch.symbols) {
      const def = defs[names.indexOf(s.name)];
      if (!isHierBlock(def)) continue;
      out.push({ instName: getAttr(s.attrs, "InstName") ?? "X?", symbolName: s.name, sheet: await sheetFor(s.name, def.source, dirname(path)) });
    }
    const prev = tree.cache.get(key)?.blocks;
    tree.cache.set(key, { at: performance.now(), blocks: out });
    if (JSON.stringify(prev) !== JSON.stringify(out)) tree.changed.emit();
  })().catch(() => tree.cache.set(key, { at: performance.now(), blocks: [] }));
  return hit?.blocks ?? null;
}

/** Open a nested block by its instance-name chain below an open root sheet (`["X1", "X2"]`). */
async function openChain(root: SchematicController, chain: string[]): Promise<void> {
  let cur: SchematicController = root;
  for (const name of chain) {
    const inst = cur.schematic.symbols.find((s) => (getAttr(s.attrs, "InstName") ?? "").toLowerCase() === name.toLowerCase());
    if (!inst) return;
    const open = workspace.allDocs().find((d) => d instanceof SchematicController && d.instance?.parent === cur && d.instance.instId === inst.id);
    if (open instanceof SchematicController) workspace.activate(open.id);
    else await cur.openBlock(inst.id);
    const next = workspace.activeDoc();
    if (!(next instanceof SchematicController) || next.instance?.parent !== cur) return;
    cur = next;
  }
}

function useExpanded(): [Set<string>, (k: string, def: boolean) => boolean, (k: string, def: boolean) => void] {
  const [state, setState] = useState<Map<string, boolean>>(new Map());
  const is = (k: string, def: boolean) => state.get(k) ?? def;
  const toggle = (k: string, def: boolean) => setState((m) => new Map(m).set(k, !(m.get(k) ?? def)));
  return [new Set([...state.entries()].filter(([, v]) => v).map(([k]) => k)), is, toggle];
}

type Exp = ReturnType<typeof useExpanded>;

function Twisty({ open, has, onClick }: { open: boolean; has: boolean; onClick: () => void }): JSX.Element {
  return (
    <span
      className={`pj-twisty${has ? "" : " none"}`}
      onClick={(e) => {
        e.stopPropagation();
        if (has) onClick();
      }}
    >
      {has ? open ? <ChevronDown size={12} /> : <ChevronRight size={12} /> : null}
    </span>
  );
}

function BlockNode({ root, chain, b, depth, exp, active }: { root: SchematicController; chain: string[]; b: BlockRef; depth: number; exp: Exp; active: DocController | null }): JSX.Element {
  const path = [...chain, b.instName];
  const key = `${root.id}:${path.join("/")}`;
  const kids = b.sheet && depth < 12 ? blocksOfSheet(b.sheet) : [];
  const open = exp[1](key, depth < 3);
  const prefix = path.join(":").toLowerCase();
  const openDoc = workspace.allDocs().find((d) => d instanceof SchematicController && d.instance && rootOf(d) === root && d.instance.prefix === prefix);
  const isActive = !!openDoc && openDoc.id === active?.id;
  return (
    <>
      <button
        className={`pj-row block${isActive ? " active" : ""}${openDoc ? " open" : ""}${b.sheet || b.pending ? "" : " missing"}`}
        style={{ paddingLeft: 4 + depth * INDENT }}
        role="treeitem"
        aria-expanded={kids?.length ? open : undefined}
        onClick={() => (b.sheet ? void openChain(root, path) : undefined)}
        title={b.sheet ? `Open ${basename(b.sheet)} as ${path.join(":")}` : b.pending ? "Looking for the sheet…" : `No schematic found for ${bareSymbolName(b.symbolName)}`}
      >
        <Twisty open={open} has={!!kids?.length} onClick={() => exp[2](key, depth < 3)} />
        <Boxes size={14} className="pj-ic blk" />
        <span className="pj-name">
          {b.instName} <small>{bareSymbolName(b.symbolName)}</small>
        </span>
        {openDoc?.isDirty() && <span className="pj-dirty" title="Unsaved changes" />}
      </button>
      {open && kids?.map((k, i) => <BlockNode key={`${i}:${k.instName}`} root={root} chain={path} b={k} depth={depth + 1} exp={exp} active={active} />)}
    </>
  );
}

function rootOf(d: SchematicController): SchematicController {
  let c = d;
  while (c.instance) c = c.instance.parent;
  return c;
}

function outlineIcon(o: OutlineItem): JSX.Element {
  switch (o.kind) {
    case "subckt":
      return <Box size={13} className="pj-ic sub" />;
    case "model":
      return <Shapes size={13} className="pj-ic model" />;
    case "include":
      return <FileInput size={13} className="pj-ic inc" />;
    case "analysis":
      return <Play size={13} className="pj-ic run" />;
    default:
      return <Variable size={13} className="pj-ic param" />;
  }
}

function OutlineNode({ doc, o, depth, exp }: { doc: NetlistController; o: OutlineItem; depth: number; exp: Exp }): JSX.Element {
  const key = `${doc.id}:${o.kind}:${o.line}:${o.name}`;
  const has = !!o.children?.length;
  const open = exp[1](key, false);
  return (
    <>
      <button
        className="pj-row outline"
        style={{ paddingLeft: 4 + depth * INDENT }}
        role="treeitem"
        onClick={() => {
          workspace.activate(doc.id);
          doc.gotoLine(o.line);
        }}
        onDoubleClick={() => (o.kind === "include" ? void openInclude(doc, { kind: o.detail === ".lib" ? "lib" : "include", file: o.name }) : undefined)}
        title={o.kind === "include" ? `Line ${o.line} · double-click to open ${o.name}` : `Line ${o.line}${o.detail ? ` · ${o.detail}` : ""}`}
      >
        <Twisty open={open} has={has} onClick={() => exp[2](key, false)} />
        {outlineIcon(o)}
        <span className="pj-name">
          {o.name} {o.detail && o.kind !== "include" ? <small>{o.detail}</small> : null}
        </span>
      </button>
      {open && o.children?.map((c) => <OutlineNode key={`${c.kind}:${c.line}:${c.name}`} doc={doc} o={c} depth={depth + 1} exp={exp} />)}
    </>
  );
}

/** The open document `d` is listed under (its source), or null for a root. */
function ownerOf(d: DocController): DocController | null {
  if (d instanceof SchematicController) return null;
  const o = sourceDocOf(d);
  return o && o !== d && workspace.docs.has(o.id) ? o : null;
}

function DocNode({ d, depth, exp, active, results = [] }: { d: DocController; depth: number; exp: Exp; active: DocController | null; results?: DocController[] }): JSX.Element {
  const key = `doc:${d.id}`;
  let children: JSX.Element[] = [];
  if (d instanceof SchematicController && d.kind === "schematic" && !d.instance) {
    const blocks: BlockRef[] = [];
    const here = d.path ? dirname(d.path) : null;
    for (const s of d.schematic.symbols) {
      const def = d.symbols.get(s.name);
      if (!isHierBlock(def)) continue;
      // Same search as the netlister: next to the symbol, then next to this sheet.
      const sheet = resolvedSheet(s.name, def.source, here);
      blocks.push({ instName: getAttr(s.attrs, "InstName") ?? "X?", symbolName: s.name, sheet: sheet ?? null, pending: sheet === undefined });
    }
    children = blocks.map((b, i) => <BlockNode key={`${i}:${b.instName}`} root={d} chain={[]} b={b} depth={depth + 1} exp={exp} active={active} />);
  } else if (d instanceof NetlistController && !d.readOnly) {
    children = d.outline().map((o) => <OutlineNode key={`${o.kind}:${o.line}:${o.name}`} doc={d} o={o} depth={depth + 1} exp={exp} />);
  }
  children = [...children, ...results.map((r) => <DocNode key={r.id} d={r} depth={depth + 1} exp={exp} active={active} />)];
  const open = exp[1](key, true);
  return (
    <>
      <button className={`pj-row${d.id === active?.id ? " active" : ""}`} style={{ paddingLeft: 4 + depth * INDENT }} role="treeitem" aria-expanded={children.length ? open : undefined} onClick={() => workspace.activate(d.id)} title={d.path ?? d.title()}>
        <Twisty open={open} has={children.length > 0} onClick={() => exp[2](key, true)} />
        {icon(d)}
        <span className="pj-name">{d.title()}</span>
        {d.isDirty() && <span className="pj-dirty" title="Unsaved changes" />}
      </button>
      {open && children}
    </>
  );
}

/** Top › X1 › X2 for the active sheet, with an Up button. */
function Breadcrumb({ active }: { active: DocController | null }): JSX.Element | null {
  if (!active) return null;
  if (!(active instanceof SchematicController) || active.kind !== "schematic") {
    // A results view, netlist or symbol: Source › this document.
    const owner = ownerOf(active);
    const label = (d: DocController) => basename(d.path ?? d.title());
    return (
      <div className="pj-crumbs" aria-label="Hierarchy path">
        <button className="pj-up" disabled={!owner} onClick={() => owner && workspace.activate(owner.id)} title={owner ? `Up to ${label(owner)}` : "Not part of an open design"}>
          <ArrowUpToLine size={13} />
        </button>
        {owner && (
          <span className="pj-crumb-wrap">
            <button className="pj-crumb" onClick={() => workspace.activate(owner.id)} title={owner.path ?? owner.title()}>
              {label(owner).replace(/\.(asc|cir|net|sp)$/i, "")}
            </button>
          </span>
        )}
        <span className="pj-crumb-wrap">
          {owner && <ChevronRight size={11} className="pj-crumb-sep" />}
          <button className="pj-crumb current" title={active.path ?? active.title()}>
            {active.title()}
          </button>
        </span>
      </div>
    );
  }
  const chain: SchematicController[] = [];
  for (let c: SchematicController | undefined = active; c; c = c.instance?.parent) chain.unshift(c);
  return (
    <div className="pj-crumbs" aria-label="Hierarchy path">
      <button className="pj-up" disabled={!active.instance} onClick={() => upToParent()} title="Up to the parent sheet">
        <ArrowUpToLine size={13} />
      </button>
      {chain.map((c, i) => {
        const label = c.instance ? `${c.instance.prefix.split(":").pop()!.toUpperCase()}` : basename(c.path ?? c.title()).replace(/\.asc$/i, "");
        return (
          <span key={c.id} className="pj-crumb-wrap">
            {i > 0 && <ChevronRight size={11} className="pj-crumb-sep" />}
            <button className={`pj-crumb${c === active ? " current" : ""}`} onClick={() => workspace.activate(c.id)} title={c.instance ? `${c.title()} (instance ${c.instance.prefix})` : (c.path ?? c.title())}>
              {label}
              {c.instance && <small> {basename(c.path ?? "").replace(/\.asc$/i, "")}</small>}
            </button>
          </span>
        );
      })}
    </div>
  );
}

export function ProjectPanel(): JSX.Element {
  useEmitter(workspace.changed);
  useEmitter(tree.changed);
  const exp = useExpanded();
  const docs = workspace.allDocs();
  // Block types are known once each sheet's symbols load.
  const [, bump] = useState(0);
  const sheetKey = docs.map((d) => d.id).join(",");
  useEffect(() => {
    const subs = workspace.allDocs().flatMap((d) => (d instanceof SchematicController ? [d.symbols.changed.subscribe(() => bump((n) => n + 1))] : []));
    return () => subs.forEach((u) => u());
  }, [sheetKey]);
  const active = workspace.activeDoc();
  // Block instances appear under their root sheet's design tree, and results
  // (waveforms, logs, generated netlists) under the source they came from.
  const owners = new Map(docs.map((d) => [d.id, ownerOf(d)]));
  const roots = docs.filter((d) => !(d instanceof SchematicController && d.instance) && !owners.get(d.id));
  const resultsOf = (r: DocController) => docs.filter((d) => owners.get(d.id) === r);
  if (!docs.length) return <div className="cp-note">No open files. Use File → Open or New.</div>;
  return (
    <div className="pj-panel">
      <Breadcrumb active={active} />
      <div className="pj-root" role="tree" aria-label="Design">
        {roots.map((d) => (
          <DocNode key={d.id} d={d} depth={0} exp={exp} active={active} results={resultsOf(d)} />
        ))}
      </div>
    </div>
  );
}
