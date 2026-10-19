/**
 * File > Open Examples…: a gallery of our own example circuits (repo
 * `examples/`, bundled into the app) with rendered thumbnails. An example
 * opens as an untitled document (like an Office template): nothing is written
 * until Save, which asks where; Run simulates it in a temp folder. An installed
 * LTspice examples folder, when one is found next to the configured LTspice
 * library, is offered to browse and open in place.
 */
import { FolderOpen, Play } from "lucide-react";
import { track } from "../analytics";
import { useEffect, useState, type JSX } from "react";
import { basename, bridge, dirname } from "../../bridge";
import { parseSchematic } from "../../bridge/engine";
import { fromRust, symbolFromRust } from "../../model/interop";
import type { RsSchematic, RsSymbol } from "../../model/rs";
import type { Schematic, SymbolDef } from "../../model/schematic";
import FIRST_RUN from "virtual:tspice-first-run";
import { SchematicController } from "../../schematic";
import { libArgs, settings } from "../../settings/settings";
import { Store } from "../../util/store";
import { Dialog, openModal } from "../../ui/modal";
import { notify } from "../../ui/toast";
import { workspace } from "../../workspace/workspace";
import { openPath } from "../documents";
import { renderSchematicSvgDoc } from "../print";
import INDEX from "../../../../examples/index.json";

export interface ExampleEntry {
  file: string;
  title: string;
  category: string;
  description: string;
  /** Traces the first Run plots (e.g. `["V(out)"]`); otherwise the plot opens empty. */
  plot?: string[];
}

/** The example a first visit opens instead of the start page. */
export const FIRST_RUN_EXAMPLE = "lc_resonance.asc";

/** The title of the first-run example while it opens (the web engine may still be downloading). */
export const firstRunOpening = new Store<string | null>(null);

// Bundled at build time: the circuits and their index (repo `examples/`).
const SOURCES = import.meta.glob("../../../../examples/*.asc", { query: "?raw", import: "default", eager: true }) as Record<string, string>;

export function exampleEntries(): ExampleEntry[] {
  return (INDEX as ExampleEntry[]).filter((e) => exampleSource(e.file) !== undefined);
}

export function exampleSource(file: string): string | undefined {
  const key = Object.keys(SOURCES).find((k) => k.endsWith(`/${file}`));
  return key ? SOURCES[key] : undefined;
}

/**
 * The first-run example as parsed at build time, so it draws without waiting
 * for the web engine to download. Only while it matches the bundled text and
 * the library settings it was resolved with.
 */
function prebuilt(file: string, text: string): { sch: Schematic; symbols: SymbolDef[] } | null {
  if (!FIRST_RUN || FIRST_RUN.file !== file || FIRST_RUN.text !== text || JSON.stringify(libArgs()) !== JSON.stringify(FIRST_RUN.lib)) return null;
  const symbols = FIRST_RUN.symbols.flatMap((s) => (s ? [symbolFromRust(s.symbol as RsSymbol, s.name, s.path)] : []));
  return { sch: fromRust(FIRST_RUN.schematic as RsSchematic), symbols };
}

/** Open an example as an untitled document, titled after it. */
export async function openExampleCopy(e: ExampleEntry): Promise<SchematicController | null> {
  const text = exampleSource(e.file);
  if (!text) return null;
  const pre = prebuilt(e.file, text);
  const sch = pre ? pre.sch : await parseSchematic(text);
  const current = workspace.activeDoc();
  // Replace an untouched blank draft instead of piling up tabs.
  if (current instanceof SchematicController && !current.path && !current.isDirty() && current.isEmpty()) workspace.close(current.id);
  const doc = new SchematicController(null, sch);
  // The example's name until it's saved somewhere, then the file's.
  doc.title = () => (doc.path ? basename(doc.path) : e.title);
  doc.suggestedName = e.file;
  doc.plotOnRun = e.plot ?? null;
  if (pre) doc.symbols.seed(pre.symbols);
  workspace.open(doc);
  return doc;
}

/** Open an example (as an untitled document) and focus it; errors become a toast. */
export async function openExampleEntry(e: ExampleEntry): Promise<void> {
  const doc = await openExampleCopy(e).catch((err: unknown) => {
    notify(`Couldn't open ${e.title}: ${err instanceof Error ? err.message : String(err)}`, "error");
    return null;
  });
  if (doc) track("example_opened", { example: e.file });
  doc?.focus();
}

/** Where an installed LTspice keeps its examples, if a library root is configured. */
export function ltspiceExamplesDir(lib: string = settings.get().ltspiceLib): string | null {
  const root = lib.trim().replace(/[\\/]+$/, "");
  if (!root) return null;
  const base = /[\\/]sym$/i.test(root) ? dirname(dirname(root)) : dirname(root);
  return `${base}/examples`;
}

const thumbs = new Map<string, Promise<string>>();

/** A rendered preview (SVG data URL) of an example's schematic, rendered once per session. */
export function exampleThumb(file: string): Promise<string> {
  let p = thumbs.get(file);
  if (!p) {
    const text = exampleSource(file);
    p = text
      ? parseSchematic(text)
          // The circuit, without its title comment (which would shrink it to a sliver).
          .then((sch) => renderSchematicSvgDoc({ ...sch, texts: sch.texts.filter((t) => t.kind !== "comment") }, { scale: 1.2, maxPx: 640 }))
          .then((svg) => `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`)
      : Promise.reject(new Error(`no example ${file}`));
    p.catch(() => thumbs.delete(file));
    thumbs.set(file, p);
  }
  return p;
}

/** The preview of an example, once rendered (null until then). */
export function useExampleThumb(file: string): string | null {
  const [src, setSrc] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    exampleThumb(file).then(
      (u) => live && setSrc(u),
      () => undefined,
    );
    return () => {
      live = false;
    };
  }, [file]);
  return src;
}

/** Thumbnail of a bundled example (data URL), or null when it can't be drawn. */
export function exampleThumbnail(file: string): Promise<string | null> {
  return exampleThumb(file).catch(() => null);
}

/** A thumbnail box: the image when ready, else `fallback` (or "Rendering…"). */
export function ThumbImage({ id, load, alt, fallback, className = "ts-ex-thumb" }: { id: string; load: () => Promise<string | null>; alt: string; fallback?: JSX.Element; className?: string }): JSX.Element {
  const [src, setSrc] = useState<string | null | undefined>(undefined);
  useEffect(() => {
    let live = true;
    void load().then((v) => live && setSrc(v));
    return () => {
      live = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id]);
  return <div className={className}>{src ? <img src={src} alt={alt} /> : src === null && fallback ? fallback : <span className="ts-dim">{src === null ? "No preview" : "Rendering…"}</span>}</div>;
}

function Thumb({ e }: { e: ExampleEntry }) {
  const src = useExampleThumb(e.file);
  return <div className="ts-ex-thumb">{src ? <img src={src} alt={`${e.title} schematic`} /> : <span className="ts-dim">Rendering…</span>}</div>;
}

function Gallery({ close }: { close: () => void }): JSX.Element {
  const entries = exampleEntries();
  const cats = [...new Set(entries.map((e) => e.category))];
  const [cat, setCat] = useState<string>("All");
  const [ltDir, setLtDir] = useState<string | null>(null);
  useEffect(() => {
    const d = ltspiceExamplesDir();
    if (d) void bridge.fileExists(d).then((ok) => setLtDir(ok ? d : null)).catch(() => setLtDir(null));
  }, []);
  const shown = entries.filter((e) => cat === "All" || e.category === cat);
  return (
    <Dialog
      title="Open Examples"
      onClose={close}
      width={940}
      className="ts-examples"
      footer={
        <>
          {ltDir ? (
            <button
              className="ts-btn"
              onClick={async () => {
                const paths = await bridge.openDialog({ title: "Open an LTspice example", defaultPath: ltDir, filters: [{ name: "Schematics", extensions: ["asc"] }] });
                if (paths?.[0]) {
                  close();
                  await openPath(paths[0]);
                }
              }}
              title={ltDir}
            >
              <FolderOpen size={14} /> Installed LTspice examples…
            </button>
          ) : (
            <span className="grow" />
          )}
          <button className="ts-btn" onClick={close}>
            Close
          </button>
        </>
      }
    >
      <div className="ts-ex-cats" role="tablist">
        {["All", ...cats].map((c) => (
          <button key={c} role="tab" aria-selected={c === cat} className={c === cat ? "active" : ""} onClick={() => setCat(c)}>
            {c}
          </button>
        ))}
      </div>
      <div className="ts-ex-grid">
        {shown.map((e) => (
          <div key={e.file} className="ts-ex-card" data-example={e.file}>
            <Thumb e={e} />
            <div className="ts-ex-meta">
              <b>{e.title}</b>
              <span className="ts-dim">{e.description}</span>
            </div>
            <button
              className="ts-btn primary"
              onClick={() => {
                close();
                void openExampleEntry(e);
              }}
            >
              <Play size={13} /> Open
            </button>
          </div>
        ))}
      </div>
    </Dialog>
  );
}

export function openExamplesGallery(): Promise<void> {
  return openModal<void>((close) => <Gallery close={() => close()} />);
}
