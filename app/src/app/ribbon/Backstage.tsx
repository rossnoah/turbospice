/**
 * The File backstage (Office 2013–2016 style): a full-window page with a
 * coloured command column on the left and dense pages on the right:
 *
 * - Info: the document's path and file links, big action cards (Simulate,
 *   Check) beside a Properties panel;
 * - New: blank template tiles;
 * - Open: places (Recent, Examples, Browse) beside the recent list (the only
 *   place it is shown), with pinned files first and per-row pin/reveal/remove
 *   buttons (on hover);
 * - Export: formats grouped by kind, only those that apply to the active
 *   document.
 */
import {
  ArrowLeft,
  CircuitBoard,
  Clock,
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
  Trash2,
  X,
} from "lucide-react";
import { useEffect, useState, type JSX } from "react";
import { basename, dirname } from "../../bridge";
import { formatKey, keysFor } from "../../commands/keymap";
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
import { revealPath } from "../platformOps";
import { exampleEntries, exampleThumbnail, openExampleCopy, openExamplesGallery, ThumbImage } from "../help/Examples";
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

/** A row of export tiles: only the formats that apply to the active document; nothing when none do. */
function TileGroup({ title, tiles }: { title: string; tiles: { icon: typeof FileText; title: string; cmd: string }[] }) {
  const live = tiles.filter((t) => getCommand(t.cmd) && isEnabled(t.cmd));
  if (!live.length) return null;
  return (
    <>
      <div className="bs-section">{title}</div>
      <div className="bs-tiles">
        {live.map((t) => (
          <Tile key={t.cmd} {...t} />
        ))}
      </div>
    </>
  );
}

/** A template or export tile: picture, title, key. */
function Tile({ icon: Icon, title, cmd }: { icon: typeof FileText; title: string; cmd: string }) {
  const k = keyOf(cmd);
  const reg = !!getCommand(cmd);
  if (!reg) return null;
  return (
    <button className="bs-tile" disabled={!isEnabled(cmd)} onClick={() => run(cmd)} data-command={cmd}>
      <ColorIcon icon={Icon} command={cmd} size={30} />
      <span className="t">
        <b>{title}</b>
      </span>
      {k && <kbd>{k}</kbd>}
    </button>
  );
}

/** An Office "Info" action card: a big square button with a heading and related links beside it. */
function Card({ icon: Icon, cmd, title, children, actions }: { icon: typeof FileText; cmd: string; title: string; children?: React.ReactNode; actions?: { cmd: string; label: string }[] }) {
  const ok = isEnabled(cmd);
  return (
    <div className="bs-card" data-command={cmd}>
      <button className="bs-card-btn" disabled={!ok} onClick={() => run(cmd)}>
        <ColorIcon icon={Icon} command={cmd} size={32} />
        <span>{getCommand(cmd)?.title.replace(/…$/, "") ?? title}</span>
      </button>
      <div className="bs-card-text">
        <h3>{title}</h3>
        {children && <div className="bs-card-body">{children}</div>}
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
  if (!recent.length) return <p className="bs-dim">No recent files</p>;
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

/**
 * Bundled examples with rendered thumbnails (Office's "New" gallery);
 * `limit` trims the list and adds a "More" card.
 */
export function TemplateGallery({ close, limit }: { close: () => void; limit?: number }): JSX.Element {
  const all = exampleEntries();
  const shown = limit === undefined ? all : all.slice(0, limit);
  return (
    <div className="bs-gallery" data-testid="template-gallery">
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
        </button>
      )}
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
  return rows;
}

function InfoPage({ doc }: { doc: DocController }): JSX.Element {
  const schematic = doc.context === "schematic";
  const links = [
    { cmd: "tab.reveal", label: "Show in folder" },
    { cmd: "tab.copyPath", label: "Copy path" },
  ].filter((a) => getCommand(a.cmd) && doc.path);
  return (
    <div className="bs-info-cols">
      <div className="bs-info-main">
        <h1>Info</h1>
        <div className="bs-doc-head">
          <ColorIcon icon={fileIcon(doc.path ?? ".asc")} command={schematic ? "file.new" : "file.open"} size={34} />
          <div>
            <b>{doc.title()}</b>
            {doc.path ? <code title={doc.path}>{doc.path}</code> : <span className="bs-dim">Not saved</span>}
            {links.length > 0 && (
              <div className="bs-card-links">
                {links.map((a) => (
                <button key={a.cmd} className="bs-link" disabled={!isEnabled(a.cmd)} onClick={() => run(a.cmd)}>
                  {a.label}
                    {keyOf(a.cmd) && <kbd>{keyOf(a.cmd)}</kbd>}
                  </button>
                ))}
              </div>
            )}
          </div>
        </div>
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
          />
        )}
        {schematic && <Card icon={ShieldCheck} cmd="sch.problems" title="Check" actions={[{ cmd: "sch.unconnPins", label: "Mark unconnected pins" }]} />}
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
        <div className="bs-sep" />
        <Act cmd="file.close" icon={X} label="Close" />
        <div className="bs-fill" />
        <Act cmd="help.contents" icon={HelpCircle} label="Help" />
        <Act cmd="app.keymap" icon={Keyboard} label="Keyboard" />
        <Act cmd="app.settings" icon={Settings} label="Settings" />
        <Act cmd="file.exit" icon={X} label="Exit" />
      </nav>
      <main className="bs-main">
        {page === "info" && doc && <InfoPage doc={doc} />}
        {page === "new" && (
          <>
            <h1>New</h1>
            <div className="bs-section">Blank</div>
            <div className="bs-tiles">
              <Tile icon={CircuitBoard} title="Schematic" cmd="file.new" />
              <Tile icon={FileText} title="Netlist" cmd="file.newNetlist" />
              <Tile icon={Shapes} title="Symbol" cmd="file.newSymbol" />
            </div>
            <div className="bs-section">Examples</div>
            <TemplateGallery close={close} />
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
                </span>
              </button>
              <button className="bs-place" onClick={() => run("file.open")} data-command="file.open">
                <ColorIcon icon={FolderOpen} command="file.open" size={22} />
                <span className="bs-place-text" title=".asc .asy .cir .net .raw .plt .lib .log">
                  <b>Browse…</b>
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
            <TileGroup
              title="Netlist"
              tiles={[
                { icon: FileCode2, title: "SPICE netlist", cmd: "view.netlist" },
                { icon: FileCode2, title: "Subcircuit (.sub)", cmd: "sch.exportSubckt" },
              ]}
            />
            <TileGroup
              title="Drawing"
              tiles={[
                { icon: FileDown, title: "PDF", cmd: "file.exportPdf" },
                { icon: FileImage, title: "PNG image", cmd: "sch.exportPng" },
                { icon: FileImage, title: "SVG image", cmd: "sch.exportSvg" },
                { icon: Printer, title: "Print…", cmd: "file.print" },
              ]}
            />
            <TileGroup
              title="Waveforms"
              tiles={[
                { icon: FileSpreadsheet, title: "Data (.txt, .csv)", cmd: "wave.exportCsv" },
                { icon: FileImage, title: "Plot image (PNG)", cmd: "wave.exportPng" },
                { icon: FileImage, title: "Plot image (SVG)", cmd: "wave.exportSvg" },
                { icon: Save, title: "Plot settings (.plt)", cmd: "wave.savePlt" },
              ]}
            />
          </>
        )}
      </main>
    </div>
  );
}
