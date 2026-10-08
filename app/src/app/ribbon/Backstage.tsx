/**
 * The File backstage (Office 2013–2016 style): a full-window page with a
 * coloured command column on the left and dense pages on the right:
 *
 * - Info: big action cards for the document (Simulate, Inspect, Share,
 *   Location) beside a Properties panel, plus the recent files;
 * - New: template tiles and the examples;
 * - Open: places (Recent, Examples, Browse) beside the recent list, with
 *   pinned files first and per-row pin/reveal/remove buttons;
 * - Export: formats grouped by kind, each with what it writes.
 */
import {
  ArrowLeft,
  BookOpen,
  CircuitBoard,
  Clock,
  Copy,
  FileCode2,
  FileDown,
  FileImage,
  FilePlus2,
  FileSpreadsheet,
  FileText,
  FolderOpen,
  FolderSearch,
  HelpCircle,
  Info,
  Keyboard,
  Library,
  LineChart,
  Pin,
  PinOff,
  Play,
  Printer,
  Save,
  Settings,
  Shapes,
  ShieldCheck,
  SlidersHorizontal,
  Trash2,
  X,
} from "lucide-react";
import { useEffect, useState, type JSX } from "react";
import { basename, dirname } from "../../bridge";
import { formatKey, keysFor } from "../../commands/keymap";
import { profileInfo } from "../../commands/presets";
import { CONTEXT_LABELS, executeCommand, getCommand, isEnabled } from "../../commands/registry";
import { menuTarget } from "../../commands/statusPrompt";
import { SchematicController } from "../../schematic";
import { clearRecent, orderedRecent, recentLabels, removeRecent, togglePinned } from "../../settings/recent";
import { settings } from "../../settings/settings";
import { Store, useStore } from "../../util/store";
import { openContextMenu } from "../../workspace/ContextMenu";
import type { DocController } from "../../workspace/types";
import { workspace } from "../../workspace/workspace";
import { openPath } from "../documents";
import { contextMenuFor } from "../menuSpec";
import { copyText, revealPath } from "../platformOps";
import { exampleEntries, exampleThumbnail, fileThumbnail, openExampleCopy, openExamplesGallery, ThumbImage } from "../help/Examples";
import { notify } from "../../ui/toast";
import { ColorIcon } from "./Ribbon";
import "./backstage.css";

export const backstageOpen = new Store(false);

type Page = "info" | "new" | "open" | "export";

const run = (id: string) => {
  backstageOpen.set(false);
  // Let the backstage close before dialogs open.
  setTimeout(() => executeCommand(id), 0);
};

const keyOf = (cmd: string) => {
  const k = keysFor(cmd)[0];
  return k ? formatKey(k) : undefined;
};

/** A template or export tile: picture, title, one line, key. */
function Tile({ icon: Icon, title, sub, cmd }: { icon: typeof FileText; title: string; sub: string; cmd: string }) {
  const k = keyOf(cmd);
  const reg = !!getCommand(cmd);
  if (!reg) return null;
  return (
    <button className="bs-tile" disabled={!isEnabled(cmd)} onClick={() => run(cmd)} data-command={cmd}>
      <ColorIcon icon={Icon} command={cmd} size={30} />
      <span className="t">
        <b>{title}</b>
        <small>{sub}</small>
      </span>
      {k && <kbd>{k}</kbd>}
    </button>
  );
}

/** An Office "Info" action card: a big square button with a heading and description beside it. */
function Card({ icon: Icon, cmd, title, children, actions }: { icon: typeof FileText; cmd: string; title: string; children: React.ReactNode; actions?: { cmd: string; label: string }[] }) {
  const ok = isEnabled(cmd);
  return (
    <div className="bs-card" data-command={cmd}>
      <button className="bs-card-btn" disabled={!ok} onClick={() => run(cmd)}>
        <ColorIcon icon={Icon} command={cmd} size={32} />
        <span>{getCommand(cmd)?.title.replace(/…$/, "") ?? title}</span>
      </button>
      <div className="bs-card-text">
        <h3>{title}</h3>
        <div className="bs-card-body">{children}</div>
        {actions && (
          <div className="bs-card-links">
            {actions
              .filter((a) => getCommand(a.cmd))
              .map((a) => (
                <button key={a.cmd} className="bs-link" disabled={!isEnabled(a.cmd)} onClick={() => run(a.cmd)}>
                  {a.label}
                  {keyOf(a.cmd) && <kbd>{keyOf(a.cmd)}</kbd>}
                </button>
              ))}
          </div>
        )}
      </div>
    </div>
  );
}

const recentCount = (n: number) => (n === 0 ? "No files yet" : n === 1 ? "1 file" : `${n} files`);

const fileIcon = (p: string) => (/\.asc$/i.test(p) ? CircuitBoard : /\.asy$/i.test(p) ? Shapes : /\.(raw|plt)$/i.test(p) ? LineChart : FileText);

export function RecentList({ onOpen, limit }: { onOpen?: () => void; limit?: number }): JSX.Element {
  const s = useStore(settings);
  const recent = orderedRecent(s.recentFiles, s.pinnedRecent).slice(0, limit ?? Infinity);
  const names = recentLabels(recent);
  if (!recent.length) return <p className="bs-dim">Files you open will show up here.</p>;
  const pinned = recent.filter((p) => s.pinnedRecent.includes(p));
  const rest = recent.filter((p) => !s.pinnedRecent.includes(p));
  const row = (p: string) => {
    const Icon = fileIcon(p);
    const isPinned = s.pinnedRecent.includes(p);
    return (
      <div key={p} className="bs-recent-row" title={p} data-recent={p}>
        <button
          className="bs-recent-open"
          onClick={() => {
            onOpen?.();
            void openPath(p);
          }}
          onContextMenu={(e) => {
            // Open this file / Show in folder / Copy path / Pin / Remove.
            e.preventDefault();
            menuTarget.path = p;
            openContextMenu(e.clientX, e.clientY, contextMenuFor("recent"), "global");
          }}
        >
          <Icon size={18} />
          <span className="name">{names.get(p) ?? basename(p)}</span>
          <span className="dir">{dirname(p)}</span>
        </button>
        <span className="bs-recent-tools">
          <button className={`bs-icon${isPinned ? " on" : ""}`} aria-label={isPinned ? `Unpin ${basename(p)}` : `Pin ${basename(p)}`} title={isPinned ? "Unpin from the top of the list" : "Pin to the top of the list"} onClick={() => togglePinned(p)}>
            {isPinned ? <PinOff size={15} /> : <Pin size={15} />}
          </button>
          <button className="bs-icon" aria-label={`Show ${basename(p)} in its folder`} title="Show in folder" onClick={() => void revealPath(p)}>
            <FolderSearch size={15} />
          </button>
          <button className="bs-icon" aria-label={`Remove ${basename(p)} from the list`} title="Remove from the list" onClick={() => removeRecent(p)}>
            <X size={15} />
          </button>
        </span>
      </div>
    );
  };
  return (
    <div className="bs-recent">
      {pinned.length > 0 && <div className="bs-recent-group">Pinned</div>}
      {pinned.map(row)}
      {pinned.length > 0 && rest.length > 0 && <div className="bs-recent-group">Older</div>}
      {rest.map(row)}
    </div>
  );
}

/** A blank-document tile in the gallery: a sheet with the document type's picture. */
function BlankCard({ icon: Icon, title, sub, cmd, close }: { icon: typeof FileText; title: string; sub: string; cmd: string; close: () => void }) {
  if (!getCommand(cmd)) return null;
  return (
    <button
      className="bs-gcard"
      data-command={cmd}
      onClick={() => {
        close();
        setTimeout(() => executeCommand(cmd), 0);
      }}
      title={sub}
    >
      <div className="bs-gthumb blank">
        <ColorIcon icon={Icon} command={cmd} size={30} />
      </div>
      <b>{title}</b>
      <small>{sub}</small>
    </button>
  );
}

/**
 * Templates and examples with rendered thumbnails (Office's "New" gallery):
 * blank documents first, then every bundled example; `limit` trims the
 * examples for the Info page and adds a "More" card.
 */
export function TemplateGallery({ close, limit }: { close: () => void; limit?: number }): JSX.Element {
  const all = exampleEntries();
  const shown = limit === undefined ? all : all.slice(0, limit);
  return (
    <div className="bs-gallery" data-testid="template-gallery">
      <BlankCard icon={CircuitBoard} title="Blank schematic" sub="Draw a circuit and simulate it" cmd="file.new" close={close} />
      <BlankCard icon={FileText} title="Blank netlist" sub="Write a SPICE deck by hand" cmd="file.newNetlist" close={close} />
      {limit === undefined && <BlankCard icon={Shapes} title="Blank symbol" sub="Draw a symbol" cmd="file.newSymbol" close={close} />}
      {shown.map((e) => (
        <button
          key={e.file}
          className="bs-gcard"
          data-example={e.file}
          title={e.description}
          onClick={() => {
            close();
            void openExampleCopy(e)
              .then((d) => d?.focus())
              .catch((err: unknown) => notify(`Couldn't open ${e.title}: ${err instanceof Error ? err.message : String(err)}`, "error"));
          }}
        >
          <ThumbImage id={e.file} className="bs-gthumb" load={() => exampleThumbnail(e.file)} alt={`${e.title} schematic`} />
          <b>{e.title}</b>
          <small>{e.category}</small>
        </button>
      ))}
      {limit !== undefined && all.length > shown.length && (
        <button
          className="bs-gcard more"
          onClick={() => {
            close();
            void openExamplesGallery();
          }}
        >
          <div className="bs-gthumb blank">
            <Library size={30} />
          </div>
          <b>More examples…</b>
          <small>{all.length - shown.length} more in the gallery</small>
        </button>
      )}
    </div>
  );
}

/** Pinned files as cards with a preview (schematics) or the file type's picture. */
export function PinnedCards({ onOpen }: { onOpen?: () => void }): JSX.Element {
  const s = useStore(settings);
  const pinned = s.pinnedRecent.filter((p) => s.recentFiles.includes(p));
  const names = recentLabels(pinned);
  if (!pinned.length)
    return (
      <p className="bs-dim bs-pin-hint">
        <Pin size={13} /> Pin the files you use most (the pin beside a recent file) and they stay here, at the top of every list.
      </p>
    );
  return (
    <div className="bs-gallery" data-testid="pinned-cards">
      {pinned.map((p) => {
        const Icon = fileIcon(p);
        return (
          <div key={p} className="bs-gcard pinned" data-pinned={p} title={p}>
            <button
              className="bs-gcard-open"
              onClick={() => {
                onOpen?.();
                void openPath(p);
              }}
            >
              <ThumbImage
                id={p}
                className="bs-gthumb"
                load={() => fileThumbnail(p)}
                alt={`${basename(p)} preview`}
                fallback={
                  <span className="bs-gthumb-ic">
                    <Icon size={30} />
                  </span>
                }
              />
              <b>{names.get(p) ?? basename(p)}</b>
              <small>{dirname(p)}</small>
            </button>
            <button className="bs-icon bs-gcard-unpin" aria-label={`Unpin ${basename(p)}`} title="Unpin" onClick={() => togglePinned(p)}>
              <PinOff size={13} />
            </button>
          </div>
        );
      })}
    </div>
  );
}

const KIND_LABEL: Record<string, string> = { schematic: "Schematic (.asc)", symbol: "Symbol (.asy)", waveform: "Waveform (.raw)", netlist: "Netlist", log: "SPICE log", welcome: "Start page" };

/** Properties panel rows for a document (counts for schematics). */
function properties(doc: DocController): [string, string][] {
  const rows: [string, string][] = [
    ["Type", KIND_LABEL[doc.kind] ?? CONTEXT_LABELS[doc.context]],
    ["Status", doc.isDirty() ? "Unsaved changes" : doc.path ? "Saved" : "Not saved yet"],
  ];
  if (doc instanceof SchematicController && !doc.schematic.symbol) {
    const sch = doc.schematic;
    const directives = sch.texts.filter((t) => t.kind === "directive");
    const analysis = directives.map((t) => /^\s*\.(tran|ac|dc|op|noise|tf)\b/im.exec(t.text)?.[1]).find(Boolean);
    rows.push(
      ["Components", String(sch.symbols.length)],
      ["Wires", String(sch.wires.length)],
      ["Net labels", String(sch.flags.length)],
      ["SPICE directives", String(directives.length)],
      ["Analysis", analysis ? `.${analysis.toLowerCase()}` : "None yet"],
      ["Sheet", `${sch.sheet.w} × ${sch.sheet.h}`],
    );
  }
  rows.push(["Keyboard", `${profileInfo(settings.get().keymapPreset).label} profile`]);
  return rows;
}

function InfoPage({ doc, close }: { doc: DocController; close: () => void }): JSX.Element {
  const schematic = doc.context === "schematic";
  return (
    <div className="bs-info-cols">
      <div className="bs-info-main">
        <h1>Info</h1>
        <div className="bs-doc-head">
          <ColorIcon icon={fileIcon(doc.path ?? ".asc")} command={schematic ? "file.new" : "file.open"} size={34} />
          <div>
            <b>{doc.title()}</b>
            <code>{doc.path ? dirname(doc.path) : "Not saved yet: use Save As to pick a folder"}</code>
          </div>
        </div>
        <Card
          icon={FolderOpen}
          cmd="tab.reveal"
          title="Location"
          actions={[
            { cmd: "tab.copyPath", label: "Copy path" },
            { cmd: "file.saveAs", label: "Save As…" },
          ]}
        >
          {doc.path ? <code>{doc.path}</code> : <span className="bs-dim">This document has no file yet.</span>}
        </Card>
        {schematic && (
          <Card
            icon={Play}
            cmd="sim.run"
            title="Simulate"
            actions={[
              { cmd: "sch.configureAnalysis", label: "Configure analysis…" },
              { cmd: "sch.step", label: "Parameter sweep…" },
              { cmd: "view.netlist", label: "View SPICE netlist" },
            ]}
          >
            Run the circuit in the built-in engine. Results open beside the schematic; click a wire to plot its voltage.
          </Card>
        )}
        {schematic && (
          <Card icon={ShieldCheck} cmd="sch.problems" title="Check the schematic" actions={[{ cmd: "sch.unconnPins", label: "Mark unconnected pins" }]}>
            Look for unconnected pins, floating nets, missing models and other problems before you run.
          </Card>
        )}
        <Card
          icon={Printer}
          cmd="file.print"
          title="Print and share"
          actions={[
            { cmd: "file.exportPdf", label: "Export PDF…" },
            { cmd: "sch.exportPng", label: "PNG image…" },
            { cmd: "sch.exportSvg", label: "SVG image…" },
            { cmd: "wave.exportCsv", label: "Waveform data…" },
          ]}
        >
          Print with a title block, or export the drawing as PDF or an image.
        </Card>
        <h2>
          <Clock size={14} /> Recent files
        </h2>
        <RecentList onOpen={close} limit={8} />
        <h2>
          <Pin size={14} /> Pinned
        </h2>
        <PinnedCards onOpen={close} />
        <h2>
          <FilePlus2 size={14} /> New from a template
        </h2>
        <TemplateGallery close={close} limit={4} />
      </div>
      <aside className="bs-props" aria-label="Properties">
        <h3>Properties</h3>
        <table>
          <tbody>
            {properties(doc).map(([k, v]) => (
              <tr key={k}>
                <th>{k}</th>
                <td>{v}</td>
              </tr>
            ))}
          </tbody>
        </table>
        <h3>Related</h3>
        <div className="bs-props-links">
          {doc.path && (
            <button className="bs-link" onClick={() => void copyText(doc.path!)}>
              <Copy size={12} /> Copy full path
            </button>
          )}
          <button className="bs-link" onClick={() => run("app.settings")}>
            <SlidersHorizontal size={12} /> Settings
          </button>
          <button className="bs-link" onClick={() => run("app.keymap")}>
            <Keyboard size={12} /> Keyboard shortcuts
          </button>
        </div>
      </aside>
    </div>
  );
}

export function Backstage(): JSX.Element {
  const doc = workspace.activeDoc();
  const [page, setPage] = useState<Page>(doc ? "info" : "new");
  const close = () => backstageOpen.set(false);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        close();
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, []);

  // Pages show the picture of their main command (New → file.new …).
  const pageCommand: Record<Page, string> = { info: "help.about", new: "file.new", open: "file.open", export: "wave.exportCsv" };
  const Nav = ({ id, icon: Icon, label }: { id: Page; icon: typeof Info; label: string }) => (
    <button className={`bs-nav-item${page === id ? " active" : ""}`} onClick={() => setPage(id)} data-page={id}>
      <ColorIcon icon={Icon} command={pageCommand[id]} size={16} /> {label}
    </button>
  );
  const Act = ({ cmd, icon: Icon, label }: { cmd: string; icon: typeof Info; label: string }) =>
    getCommand(cmd) ? (
      <button className="bs-nav-item" disabled={!isEnabled(cmd)} onClick={() => run(cmd)} data-command={cmd}>
        <ColorIcon icon={Icon} command={cmd} size={16} /> {label}
        {keyOf(cmd) && <kbd>{keyOf(cmd)}</kbd>}
      </button>
    ) : null;

  return (
    <div className="bs-root" role="dialog" aria-label="File">
      <nav className="bs-nav">
        <button className="bs-back" onClick={close} aria-label="Back">
          <ArrowLeft size={16} />
        </button>
        {doc && <Nav id="info" icon={Info} label="Info" />}
        <Nav id="new" icon={FilePlus2} label="New" />
        <Nav id="open" icon={FolderOpen} label="Open" />
        <div className="bs-sep" />
        <Act cmd="file.save" icon={Save} label="Save" />
        <Act cmd="file.saveAs" icon={FileDown} label="Save As" />
        <Nav id="export" icon={FileSpreadsheet} label="Export" />
        <Act cmd="file.print" icon={Printer} label="Print" />
        <Act cmd="file.exportPdf" icon={FileDown} label="Export PDF" />
        <div className="bs-sep" />
        <Act cmd="file.close" icon={X} label="Close" />
        <div className="bs-fill" />
        <Act cmd="help.contents" icon={HelpCircle} label="Help" />
        <Act cmd="app.keymap" icon={Keyboard} label="Keyboard" />
        <Act cmd="app.settings" icon={Settings} label="Settings" />
        <Act cmd="file.exit" icon={X} label="Exit" />
      </nav>
      <main className="bs-main">
        {page === "info" && doc && <InfoPage doc={doc} close={close} />}
        {page === "new" && (
          <>
            <h1>New</h1>
            <div className="bs-section">Templates and examples</div>
            <TemplateGallery close={close} />
            <div className="bs-tiles">
              <Tile icon={BookOpen} title="RC low-pass" sub="The demo circuit, ready to run" cmd="file.example" />
              <Tile icon={Library} title="Examples gallery…" sub="Every bundled example, by category" cmd="file.openExamples" />
            </div>
            <div className="bs-new-cols">
              <div>
                <h2>
                  <Pin size={14} /> Pinned
                </h2>
                <PinnedCards onOpen={close} />
              </div>
              <div>
                <h2>
                  <Clock size={14} /> Recent files
                </h2>
                <RecentList onOpen={close} limit={6} />
              </div>
            </div>
          </>
        )}
        {page === "open" && (
          <div className="bs-open-cols">
            <div className="bs-places">
              <h1>Open</h1>
              <button className="bs-place active">
                <ColorIcon icon={Clock} command="file.open" size={22} />
                <span className="bs-place-text">
                  <b>Recent</b>
                  <small>{recentCount(settings.get().recentFiles.length)}</small>
                </span>
              </button>
              <button className="bs-place" onClick={() => run("file.openExamples")}>
                <ColorIcon icon={Library} command="file.openExamples" size={22} />
                <span className="bs-place-text">
                  <b>Examples</b>
                  <small>Bundled circuits</small>
                </span>
              </button>
              <button className="bs-place" onClick={() => run("file.open")} data-command="file.open">
                <ColorIcon icon={FolderOpen} command="file.open" size={22} />
                <span className="bs-place-text">
                  <b>Browse…</b>
                  <small title=".asc .asy .cir .net .raw .plt .lib .log">Schematics, netlists, waveforms</small>
                </span>
                {keyOf("file.open") && <kbd>{keyOf("file.open")}</kbd>}
              </button>
            </div>
            <div className="bs-open-list">
              <h2>
                Recent files
                <span className="grow" />
                {settings.get().recentFiles.length > 0 && (
                  <button className="bs-link" onClick={clearRecent}>
                    <Trash2 size={12} /> Clear unpinned
                  </button>
                )}
              </h2>
              <RecentList onOpen={close} />
            </div>
          </div>
        )}
        {page === "export" && (
          <>
            <h1>Export</h1>
            <div className="bs-section">Netlist</div>
            <div className="bs-tiles">
              <Tile icon={FileCode2} title="SPICE netlist" sub="Netlist this schematic and show it" cmd="view.netlist" />
              <Tile icon={FileCode2} title="Subcircuit (.sub)" sub="This sheet as a .subckt for other designs" cmd="sch.exportSubckt" />
            </div>
            <div className="bs-section">Drawing</div>
            <div className="bs-tiles">
              <Tile icon={FileDown} title="PDF" sub="The whole drawing on one page" cmd="file.exportPdf" />
              <Tile icon={FileImage} title="PNG image" sub="Bitmap at print resolution" cmd="sch.exportPng" />
              <Tile icon={FileImage} title="SVG image" sub="Vector drawing for documents" cmd="sch.exportSvg" />
              <Tile icon={Printer} title="Print…" sub="Preview, then print" cmd="file.print" />
            </div>
            <div className="bs-section">Waveforms</div>
            <div className="bs-tiles">
              <Tile icon={FileSpreadsheet} title="Waveform data" sub="Plotted traces as text or CSV" cmd="wave.exportCsv" />
              <Tile icon={FileImage} title="Plot image (PNG)" sub="The plot as shown" cmd="wave.exportPng" />
              <Tile icon={FileImage} title="Plot image (SVG)" sub="Vector plot for documents" cmd="wave.exportSvg" />
              <Tile icon={Save} title="Plot settings (.plt)" sub="Traces and axes of the waveform" cmd="wave.savePlt" />
            </div>
          </>
        )}
      </main>
    </div>
  );
}
