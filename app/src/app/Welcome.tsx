/**
 * The start page (no document open), laid out like Office's Home: a band of
 * "New" tiles (blank documents, Open, the bundled examples as thumbnails),
 * then the pinned and recent files as a table (type, name, folder, modified).
 */
import { Keyboard, Pin, X } from "lucide-react";
import { useEffect, useState, type JSX } from "react";
import { basename, bridge, dirname } from "../bridge";
import { formatKey, keysFor } from "../commands/keymap";
import { describe, executeCommand, getCommand } from "../commands/registry";
import { menuTarget } from "../commands/menuTarget";
import { formatModified, orderedRecent, removeRecent, samePathKey, shortDir, togglePinned } from "../settings/recent";
import { settings, updateSettings } from "../settings/settings";
import { tipProps } from "../ui/tooltip";
import { useStore } from "../util/store";
import { openContextMenu } from "../workspace/ContextMenu";
import { openPath } from "./documents";
import { exampleEntries, openExampleEntry, useExampleThumb, type ExampleEntry } from "./help/Examples";
import { ProfileSelect } from "./keyboardPane";
import { contextMenuFor } from "./menuSpec";
import { RevealIcon, revealLabel, revealPath } from "./platformOps";
import { ColorIcon } from "./ribbon/Ribbon";
import { phoneLayout } from "./phone/phone";

/** First run: pick the keyboard profile your hands already know (non-modal; Settings > Keyboard changes it later). */
function KeyProfileChoice() {
  const s = useStore(settings);
  return (
    <section className="ts-welcome-keys" aria-label="Keyboard profile" data-testid="welcome-keys">
      <Keyboard size={16} />
      <span>Keyboard profile</span>
      <ProfileSelect value={s.keymapPreset} onPick={(id) => updateSettings({ keymapPreset: id })} />
      <button className="ts-btn small primary" data-action="keep-profile" onClick={() => updateSettings({ keymapChosen: true })}>
        OK
      </button>
    </section>
  );
}

const keyOf = (cmd: string) => {
  const k = keysFor(cmd)[0];
  return k ? formatKey(k) : undefined;
};

/** A "New" tile running a command: a page with the command's picture, its label under it. */
function CommandTile({ label, command, page = true }: { label: string; command: string; page?: boolean }) {
  const k = keyOf(command);
  return (
    <button
      className="ts-home-tile"
      data-command={command}
      onClick={() => executeCommand(command)}
      {...tipProps({ title: label, description: describe(command), shortcut: k })}
    >
      <span className={`thumb${page ? " page" : " place"}`}>
        <ColorIcon icon={getCommand(command)?.icon} command={command} size={40} />
      </span>
      <span className="label">{label}</span>
    </button>
  );
}

/** An example tile: a rendered preview of its schematic. */
function ExampleTile({ e }: { e: ExampleEntry }) {
  const src = useExampleThumb(e.file);
  return (
    <button className="ts-home-tile" data-example={e.file} onClick={() => void openExampleEntry(e)} {...tipProps({ title: e.title, description: e.description })}>
      <span className="thumb page">{src && <img src={src} alt="" draggable={false} />}</span>
      <span className="label">{e.title}</span>
    </button>
  );
}

interface Stat {
  exists: boolean;
  modified: number | null;
}

let homeDir: Promise<string | null> | null = null;
const home = () => (homeDir ??= bridge.defaultPaths().then((d) => d.home, () => null));

/** Existence and modified time of the recent files (re-checked when the list changes). */
function useStats(paths: string[]): { stats: Map<string, Stat> | null; home: string | null } {
  const [state, setState] = useState<{ stats: Map<string, Stat> | null; home: string | null }>({ stats: null, home: null });
  const key = paths.join("\n");
  useEffect(() => {
    let live = true;
    const list = key ? key.split("\n") : [];
    const viaEngine = bridge.engine<Stat[]>("files_stat", { paths: list });
    // Older engine helpers lack files_stat: fall back to existence only.
    const stats = viaEngine.catch(() => Promise.all(list.map((p) => bridge.fileExists(p).then((exists) => ({ exists, modified: null }), () => ({ exists: true, modified: null })))));
    void Promise.all([stats, home()]).then(([s, h]) => {
      if (live) setState({ stats: new Map(list.map((p, i) => [p, s[i] ?? { exists: true, modified: null }])), home: h });
    });
    return () => {
      live = false;
    };
  }, [key]);
  return state;
}

/** The type picture for a file: the matching New command's. */
function typeCommand(p: string): string {
  if (/\.asc$/i.test(p)) return "file.new";
  if (/\.asy$/i.test(p)) return "file.newSymbol";
  if (/\.(raw|plt)$/i.test(p)) return "wave.addTrace";
  if (/\.log$/i.test(p)) return "panel.log";
  return "file.newNetlist";
}

function RecentRow({ path, stat, home, pinned }: { path: string; stat: Stat | undefined; home: string | null; pinned: boolean }) {
  const missing = stat?.exists === false;
  const name = basename(path);
  const menu = (x: number, y: number) => {
    menuTarget.path = path;
    openContextMenu(x, y, contextMenuFor("recent"), "global");
  };
  return (
    <div
      className={`ts-home-row${missing ? " missing" : ""}${pinned ? " pinned" : ""}`}
      role="row"
      data-recent={path}
      title={path}
      tabIndex={0}
      onClick={() => void openPath(path)}
      onKeyDown={(e) => {
        if (e.key === "Enter") void openPath(path);
      }}
      onContextMenu={(e) => {
        e.preventDefault();
        e.stopPropagation();
        menu(e.clientX, e.clientY);
      }}
    >
      <span className="ic" role="cell">
        <ColorIcon command={typeCommand(path)} size={20} />
      </span>
      <span className="name" role="cell">
        {name}
      </span>
      <span className="dir" role="cell">
        {shortDir(dirname(path), home)}
      </span>
      <span className="date" role="cell">
        {missing ? "Missing" : stat?.modified ? formatModified(stat.modified) : ""}
      </span>
      <span className="tools" role="cell" onClick={(e) => e.stopPropagation()}>
        <button className={`ts-home-icon${pinned ? " on" : ""}`} aria-label={pinned ? `Unpin ${name}` : `Pin ${name}`} title={pinned ? "Unpin" : "Pin"} onClick={() => togglePinned(path)}>
          {pinned ? <Pin size={14} fill="currentColor" /> : <Pin size={14} />}
        </button>
        <button className="ts-home-icon" aria-label={`${revealLabel}: ${name}`} title={revealLabel} disabled={missing} onClick={() => void revealPath(path)}>
          <RevealIcon size={14} />
        </button>
        <button className="ts-home-icon" aria-label={`Remove ${name} from the list`} title="Remove from list" onClick={() => removeRecent(path)}>
          <X size={14} />
        </button>
      </span>
    </div>
  );
}

function FileTable({ title, paths, stats, home, pinned }: { title: string; paths: string[]; stats: Map<string, Stat> | null; home: string | null; pinned: Set<string> }) {
  return (
    <section className="ts-home-files" aria-label={title}>
      <h2>{title}</h2>
      <div className="ts-home-table" role="table">
        <div className="ts-home-row head" role="row">
          <span className="ic" />
          <span className="name" role="columnheader">
            Name
          </span>
          <span className="dir" role="columnheader">
            Folder
          </span>
          <span className="date" role="columnheader">
            Modified
          </span>
          <span className="tools" />
        </div>
        {paths.map((p) => (
          <RecentRow key={p} path={p} stat={stats?.get(p)} home={home} pinned={pinned.has(p)} />
        ))}
        {paths.length === 0 && (
          <div className="ts-home-row empty" role="row">
            <span className="ic" />
            <span className="name">None</span>
          </div>
        )}
      </div>
    </section>
  );
}

/** Temp inputs of untitled documents' runs never belong in Recent. */
const isScratch = (p: string) => /[\\/]TurboSpice[\\/]untitled-[^\\/]+[\\/]/.test(p);

export function Welcome(): JSX.Element {
  const s = useStore(settings);
  // A keyboard profile means nothing on a phone.
  const phone = useStore(phoneLayout);
  const recent = orderedRecent(s.recentFiles, s.pinnedRecent)
    .filter((p) => !isScratch(p))
    .slice(0, 16);
  const pinnedSet = new Set(s.pinnedRecent.filter((p) => recent.includes(p)));
  const pinned = recent.filter((p) => pinnedSet.has(p));
  const rest = recent.filter((p) => !pinnedSet.has(p) && !pinned.some((q) => samePathKey(q) === samePathKey(p)));
  const { stats, home } = useStats(recent);
  const examples = exampleEntries();
  return (
    <div className="ts-welcome ts-home">
      <div className="ts-home-band">
        <div className="ts-home-col">
          <div className="ts-home-brand">
            <div className="ts-logo" />
            <span>TurboSpice</span>
          </div>
          {!s.keymapChosen && !phone && <KeyProfileChoice />}
          <section aria-label="New">
            <h2>New</h2>
            <div className="ts-home-tiles">
              <CommandTile label="Blank schematic" command="file.new" />
              <CommandTile label="Blank netlist" command="file.newNetlist" />
              <CommandTile label="Blank symbol" command="file.newSymbol" />
              <CommandTile label="Open…" command="file.open" />
            </div>
          </section>
          <section aria-label="Examples">
            <h2>Examples</h2>
            <div className="ts-home-tiles">
              {examples.map((e) => (
                <ExampleTile key={e.file} e={e} />
              ))}
              <CommandTile label="More examples…" command="file.openExamples" page={false} />
            </div>
          </section>
        </div>
      </div>
      <div className="ts-home-col">
        {pinned.length > 0 && <FileTable title="Pinned" paths={pinned} stats={stats} home={home} pinned={pinnedSet} />}
        <FileTable title="Recent" paths={rest} stats={stats} home={home} pinned={pinnedSet} />
      </div>
    </div>
  );
}
