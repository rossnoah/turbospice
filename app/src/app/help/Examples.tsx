/**
 * File > Open Examples…: a gallery of our own example circuits (repo
 * `examples/`, bundled into the app) with rendered thumbnails. "Open a copy"
 * opens an unsaved copy, so the example itself never changes. An installed
 * LTspice examples folder, when one is found next to the configured LTspice
 * library, is offered to browse and open in place.
 */
import { FolderOpen, Play } from "lucide-react";
import { useEffect, useState, type JSX } from "react";
import { bridge, dirname } from "../../bridge";
import { openSchematic, parseSchematic } from "../../bridge/engine";
import { SchematicController } from "../../schematic";
import { settings } from "../../settings/settings";
import { Dialog, openModal } from "../../ui/modal";
import { notify } from "../../ui/toast";
import { workspace } from "../../workspace/workspace";
import { openPath } from "../documents";
import { renderSchematicImage } from "../print";
import INDEX from "../../../../examples/index.json";

export interface ExampleEntry {
  file: string;
  title: string;
  category: string;
  description: string;
}

// Bundled at build time: the circuits and their index (repo `examples/`).
const SOURCES = import.meta.glob("../../../../examples/*.asc", { query: "?raw", import: "default", eager: true }) as Record<string, string>;

export function exampleEntries(): ExampleEntry[] {
  return (INDEX as ExampleEntry[]).filter((e) => exampleSource(e.file) !== undefined);
}

export function exampleSource(file: string): string | undefined {
  const key = Object.keys(SOURCES).find((k) => k.endsWith(`/${file}`));
  return key ? SOURCES[key] : undefined;
}

/** Open an unsaved copy of an example, titled after it. */
export async function openExampleCopy(e: ExampleEntry): Promise<SchematicController | null> {
  const text = exampleSource(e.file);
  if (!text) return null;
  const sch = await parseSchematic(text);
  const current = workspace.activeDoc();
  // Replace an untouched blank draft instead of piling up tabs.
  if (current instanceof SchematicController && !current.path && !current.isDirty() && current.isEmpty()) workspace.close(current.id);
  const doc = new SchematicController(null, sch);
  const base = e.file.replace(/\.asc$/, "");
  doc.title = () => `${base} (copy)`;
  workspace.open(doc);
  return doc;
}

/** Where an installed LTspice keeps its examples, if a library root is configured. */
export function ltspiceExamplesDir(lib: string = settings.get().ltspiceLib): string | null {
  const root = lib.trim().replace(/[\\/]+$/, "");
  if (!root) return null;
  const base = /[\\/]sym$/i.test(root) ? dirname(dirname(root)) : dirname(root);
  return `${base}/examples`;
}

// Rendered thumbnails by key ("example:<file>" or a file path), shared by the
// gallery and the File backstage so each schematic renders once per session.
const thumbs = new Map<string, Promise<string | null>>();

function thumbnail(key: string, load: () => Promise<Parameters<typeof renderSchematicImage>[0] | null>): Promise<string | null> {
  let p = thumbs.get(key);
  if (!p) {
    p = load()
      .then((sch) => (sch ? renderSchematicImage(sch, { scale: 1.2, maxPx: 640 }) : null))
      .then((c) => (c ? c.toDataURL("image/png") : null))
      .catch(() => null);
    thumbs.set(key, p);
  }
  return p;
}

/** Thumbnail of a bundled example (data URL), or null when it can't be drawn. */
export function exampleThumbnail(file: string): Promise<string | null> {
  return thumbnail(`example:${file}`, async () => {
    const text = exampleSource(file);
    return text ? parseSchematic(text) : null;
  });
}

/** Thumbnail of a schematic on disk (pinned and recent files). */
export function fileThumbnail(path: string): Promise<string | null> {
  if (!/\.asc$/i.test(path)) return Promise.resolve(null);
  return thumbnail(path, () => openSchematic(path));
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
  return <ThumbImage id={e.file} load={() => exampleThumbnail(e.file)} alt={`${e.title} schematic`} />;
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
            <span className="ts-dim grow">Examples open as unsaved copies; use Save As to keep your changes.</span>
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
              onClick={async () => {
                close();
                const doc = await openExampleCopy(e).catch((err) => {
                  notify(`Couldn't open ${e.title}: ${err instanceof Error ? err.message : String(err)}`, "error");
                  return null;
                });
                doc?.focus();
              }}
            >
              <Play size={13} /> Open a copy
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
