/**
 * The File backstage (Office style): a full-window page with New, Open
 * (recent files), Save / Save As, Export, Settings and Close.
 */
import { ArrowLeft, BookOpen, CircuitBoard, Clock, FileCode2, FileDown, FilePlus2, FileSpreadsheet, FileText, FolderOpen, HelpCircle, Info, Library, Printer, Save, Settings, Shapes, X } from "lucide-react";
import { useEffect, useState, type JSX } from "react";
import { basename, dirname } from "../../bridge";
import { formatKey, keysFor } from "../../commands/keymap";
import { executeCommand, isEnabled } from "../../commands/registry";
import { menuTarget } from "../../commands/statusPrompt";
import { clearRecent, orderedRecent, recentLabels } from "../../settings/recent";
import { settings } from "../../settings/settings";
import { openContextMenu } from "../../workspace/ContextMenu";
import { contextMenuFor } from "../menuSpec";
import { Store, useStore } from "../../util/store";
import { workspace } from "../../workspace/workspace";
import { openPath } from "../documents";
import { ColorIcon } from "./Ribbon";

export const backstageOpen = new Store(false);

type Page = "info" | "new" | "open" | "export";

const run = (id: string) => {
  backstageOpen.set(false);
  // Let the backstage close before dialogs open.
  setTimeout(() => executeCommand(id), 0);
};

function Tile({ icon: Icon, title, sub, cmd }: { icon: typeof FileText; title: string; sub: string; cmd: string }) {
  const k = keysFor(cmd)[0];
  return (
    <button className="bs-tile" disabled={!isEnabled(cmd)} onClick={() => run(cmd)}>
      <ColorIcon icon={Icon} command={cmd} size={30} />
      <span className="t">
        <b>{title}</b>
        <small>{sub}</small>
      </span>
      {k && <kbd>{formatKey(k)}</kbd>}
    </button>
  );
}

export function RecentList({ onOpen }: { onOpen?: () => void }): JSX.Element {
  const s = useStore(settings);
  const recent = orderedRecent(s.recentFiles, s.pinnedRecent);
  const names = recentLabels(recent);
  if (!recent.length) return <p className="bs-dim">Files you open will show up here.</p>;
  return (
    <div className="bs-recent">
      {recent.map((p) => (
        <button
          key={p}
          className="bs-recent-row"
          title={p}
          data-recent={p}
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
          {/\.asc$/i.test(p) ? <CircuitBoard size={18} /> : /\.asy$/i.test(p) ? <Shapes size={18} /> : <FileText size={18} />}
          <span className="name">
            {names.get(p) ?? basename(p)}
            {s.pinnedRecent.includes(p) ? " (pinned)" : ""}
          </span>
          <span className="dir">{dirname(p)}</span>
        </button>
      ))}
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
    <button className={`bs-nav-item${page === id ? " active" : ""}`} onClick={() => setPage(id)}>
      <ColorIcon icon={Icon} command={pageCommand[id]} size={16} /> {label}
    </button>
  );
  const Act = ({ cmd, icon: Icon, label }: { cmd: string; icon: typeof Info; label: string }) => (
    <button className="bs-nav-item" disabled={!isEnabled(cmd)} onClick={() => run(cmd)}>
      <ColorIcon icon={Icon} command={cmd} size={16} /> {label}
    </button>
  );

  return (
    <div className="bs-root" role="dialog" aria-label="File">
      <nav className="bs-nav">
        <button className="bs-back" onClick={close} aria-label="Back">
          <ArrowLeft size={18} />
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
        <Act cmd="app.settings" icon={Settings} label="Settings" />
      </nav>
      <main className="bs-main">
        {page === "info" && doc && (
          <>
            <h1>Info</h1>
            <div className="bs-info">
              <div className="bs-info-row">
                <span>Document</span>
                <b>{doc.title()}</b>
              </div>
              <div className="bs-info-row">
                <span>Location</span>
                <code>{doc.path ?? "Not saved yet"}</code>
              </div>
              <div className="bs-info-row">
                <span>Status</span>
                <span>{doc.isDirty() ? "Unsaved changes" : "Saved"}</span>
              </div>
            </div>
            <h2>Recent</h2>
            <RecentList onOpen={close} />
          </>
        )}
        {page === "new" && (
          <>
            <h1>New</h1>
            <div className="bs-tiles">
              <Tile icon={CircuitBoard} title="Blank schematic" sub="Draw a circuit and simulate it" cmd="file.new" />
              <Tile icon={FileText} title="Blank netlist" sub="Write a SPICE deck by hand" cmd="file.newNetlist" />
              <Tile icon={Shapes} title="Blank symbol" sub="Draw a symbol in the symbol editor" cmd="file.newSymbol" />
              <Tile icon={BookOpen} title="Example: RC low-pass" sub="A small circuit ready to run" cmd="file.example" />
              <Tile icon={Library} title="Examples gallery…" sub="Browse every bundled example with previews" cmd="file.openExamples" />
            </div>
          </>
        )}
        {page === "open" && (
          <>
            <h1>Open</h1>
            <div className="bs-tiles">
              <Tile icon={FolderOpen} title="Browse…" sub=".asc .asy .cir .net .raw .plt .lib .log" cmd="file.open" />
              <Tile icon={Library} title="Examples…" sub="Open a copy of a bundled example" cmd="file.openExamples" />
            </div>
            <h2>
              <Clock size={14} /> Recent files
              {settings.get().recentFiles.length > 0 && (
                <button className="bs-link" onClick={clearRecent}>
                  Clear
                </button>
              )}
            </h2>
            <RecentList onOpen={close} />
          </>
        )}
        {page === "export" && (
          <>
            <h1>Export</h1>
            <div className="bs-tiles">
              <Tile icon={FileCode2} title="SPICE netlist" sub="Netlist this schematic and show it" cmd="view.netlist" />
              <Tile icon={FileSpreadsheet} title="Waveform data" sub="Plotted traces as text or CSV" cmd="wave.exportCsv" />
              <Tile icon={Save} title="Plot settings (.plt)" sub="Traces and axes of the waveform" cmd="wave.savePlt" />
              <Tile icon={Printer} title="Print…" sub="Preview, then print the active document" cmd="file.print" />
              <Tile icon={FileDown} title="PDF" sub="The whole drawing on one page" cmd="file.exportPdf" />
            </div>
          </>
        )}
      </main>
    </div>
  );
}
