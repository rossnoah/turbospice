/**
 * The Settings dialog: a searchable list of panes from the settings-pane
 * registry (settings/panes.ts), each with a Reset button. Platform registers
 * General, Simulator, Search Paths, Operation and Keyboard here; other areas
 * register theirs from their own files.
 */
import { Download, FolderOpen, Keyboard, Plus, RotateCcw, Search, SlidersHorizontal, Trash2, Upload, Wrench, X, Zap, Folders, Palette, PenLine } from "lucide-react";
import { ColorsPane, DraftingPane } from "../schematic/colorsPane";
import { DEFAULT_RENDER_SETTINGS, updateRenderSettings } from "../schematic/renderSettings";
import { useEffect, useState } from "react";
import { bridge } from "../bridge";
import { formatKey, resetBindings } from "../commands/keymap";
import { panesChanged, registerSettingsPane, searchPanes, settingsPanes, getSettingsPane } from "../settings/panes";
import { exportSettings, importSettings, settingsFilePath } from "../settings/persist";
import {
  DEFAULT_SETTINGS,
  expandPath,
  resetSettings,
  setSymbolStyle,
  settings,
  updateSettings,
  type ThemePref,
} from "../settings/settings";
import { confirmDialog, Dialog, openModal } from "../ui/modal";
import { notify } from "../ui/toast";
import { useEmitter, useStore } from "../util/store";
import { SimulationPane } from "./simulationPane";
import { FIXED_INPUTS, KeyboardPane } from "./keyboardPane";

/** A pane id (`general`, `simulator`, `paths`, `operation`, `keyboard`, or one registered elsewhere). */
export type SettingsTab = string;

const ALIASES: Record<string, string> = { library: "paths" };

export function openSettings(tab: SettingsTab = "general"): Promise<void> {
  const id = ALIASES[tab] ?? tab;
  return openModal<void>((close) => <SettingsDialog initial={getSettingsPane(id) ? id : "general"} onClose={() => close()} />);
}

function SettingsDialog({ initial, onClose }: { initial: string; onClose: () => void }) {
  useEmitter(panesChanged);
  const [tab, setTab] = useState(initial);
  const [q, setQ] = useState("");
  const results = searchPanes(q);
  const shown = results.some((r) => r.pane.id === tab) ? tab : (results[0]?.pane.id ?? tab);
  const pane = getSettingsPane(shown);
  const hits = results.find((r) => r.pane.id === shown)?.hits ?? [];
  return (
    <Dialog
      title="Settings"
      onClose={onClose}
      width={900}
      className="ts-settings-dialog"
      footer={
        <>
          <button className="ts-btn" disabled={!pane?.reset} onClick={() => pane?.reset?.()} title="Put this page's settings back to their defaults">
            <RotateCcw size={14} /> Reset {pane?.title ?? ""}
          </button>
          <span className="grow" />
          <button className="ts-btn primary" onClick={onClose}>
            Close
          </button>
        </>
      }
    >
      <div className="ts-settings">
        <nav className="ts-settings-nav">
          <div className="ts-settings-search">
            <Search size={13} />
            <input className="ts-input" placeholder="Search settings…" value={q} onChange={(e) => setQ(e.target.value)} aria-label="Search settings" />
            {q && (
              <button className="ts-icon-btn" aria-label="Clear search" onClick={() => setQ("")}>
                <X size={12} />
              </button>
            )}
          </div>
          {results.map(({ pane: p }) => (
            <button key={p.id} className={shown === p.id ? "active" : ""} onClick={() => setTab(p.id)} data-pane={p.id}>
              {p.icon ? <p.icon size={15} /> : <SlidersHorizontal size={15} />}
              {p.title}
            </button>
          ))}
          {results.length === 0 && <div className="ts-dim ts-settings-none">No settings match “{q}”.</div>}
        </nav>
        <div className="ts-settings-body" data-pane={shown}>
          {q && hits.length > 0 && (
            <div className="ts-settings-hits">
              Matching on this page: {hits.map((h) => <mark key={h}>{h}</mark>)}
            </div>
          )}
          {pane?.render()}
        </div>
      </div>
    </Dialog>
  );
}

// ---------------------------------------------------------------- General

function GeneralPane() {
  const s = useStore(settings);
  const themes: { id: ThemePref; label: string }[] = [
    { id: "light", label: "Light" },
    { id: "dark", label: "Dark" },
    { id: "system", label: "Follow the system" },
  ];
  return (
    <>
      <h3>Appearance</h3>
      <div className="ts-segmented" role="radiogroup" aria-label="Theme">
        {themes.map((t) => (
          <button key={t.id} role="radio" aria-checked={s.theme === t.id} className={s.theme === t.id ? "active" : ""} onClick={() => updateSettings({ theme: t.id })}>
            {t.label}
          </button>
        ))}
      </div>
      <h3>Symbol style</h3>
      <p className="ts-hint">Which resistor drawing TurboSpice&apos;s own library uses. Other symbols are the same in both styles.</p>
      <div className="ts-segmented" role="radiogroup" aria-label="Symbol style">
        <button role="radio" aria-checked={s.symbolStyle === "ansi"} className={s.symbolStyle === "ansi" ? "active" : ""} onClick={() => setSymbolStyle("ansi")} data-style="ansi">
          <ZigzagGlyph /> American (ANSI)
        </button>
        <button role="radio" aria-checked={s.symbolStyle === "iec"} className={s.symbolStyle === "iec" ? "active" : ""} onClick={() => setSymbolStyle("iec")} data-style="iec">
          <BoxGlyph /> European (IEC)
        </button>
      </div>
      <h3>Layout</h3>
      <label className="ts-check">
        <input type="checkbox" checked={s.uiMode === "ribbon"} onChange={(e) => updateSettings({ uiMode: e.target.checked ? "ribbon" : "classic" })} />
        Ribbon (otherwise a compact menu bar and toolbar)
      </label>
      <label className="ts-check">
        <input type="checkbox" checked={s.showToolbar} onChange={(e) => updateSettings({ showToolbar: e.target.checked })} />
        Show toolbar (classic layout)
      </label>
      <label className="ts-check">
        <input type="checkbox" checked={s.showStatusBar} onChange={(e) => updateSettings({ showStatusBar: e.target.checked })} />
        Show status bar
      </label>
      <label className="ts-check">
        <input type="checkbox" checked={s.showTabs} onChange={(e) => updateSettings({ showTabs: e.target.checked })} />
        Show document tabs
      </label>
      <h3>Schematic</h3>
      <label className="ts-check">
        <input type="checkbox" checked={s.liveDiagnostics} onChange={(e) => updateSettings({ liveDiagnostics: e.target.checked })} />
        Check the schematic while editing (unconnected pins, missing models, directive typos…)
      </label>
      <label className="ts-check">
        <input type="checkbox" checked={s.saveBeforeRun} onChange={(e) => updateSettings({ saveBeforeRun: e.target.checked })} />
        Save all open files before simulating (off: edited sheets and symbols are simulated without saving)
      </label>
      <h3>Netlist editor</h3>
      <div className="ts-row" style={{ gap: 16, flexWrap: "wrap" }}>
        <label className="ts-field" style={{ width: 120 }}>
          <span>Font size</span>
          <input className="ts-input" type="number" min={8} max={32} value={s.netlistFontSize} onChange={(e) => updateSettings({ netlistFontSize: Math.max(8, Math.min(32, Number(e.target.value) || 13)) })} />
        </label>
        <label className="ts-field" style={{ width: 120 }}>
          <span>Tab width</span>
          <input className="ts-input" type="number" min={1} max={16} value={s.netlistTabWidth} onChange={(e) => updateSettings({ netlistTabWidth: Math.max(1, Math.min(16, Number(e.target.value) || 8)) })} />
        </label>
      </div>
      <label className="ts-check">
        <input type="checkbox" checked={s.netlistWrap} onChange={(e) => updateSettings({ netlistWrap: e.target.checked })} />
        Wrap long lines
      </label>
    </>
  );
}

const ZigzagGlyph = () => (
  <svg width="28" height="12" viewBox="0 0 28 12" aria-hidden="true">
    <path d="M0 6h5l2-5 3 10 3-10 3 10 3-10 2 5h7" fill="none" stroke="currentColor" strokeWidth="1.4" strokeLinejoin="round" />
  </svg>
);
const BoxGlyph = () => (
  <svg width="28" height="12" viewBox="0 0 28 12" aria-hidden="true">
    <path d="M0 6h6M22 6h6" stroke="currentColor" strokeWidth="1.4" />
    <rect x="6" y="2" width="16" height="8" fill="none" stroke="currentColor" strokeWidth="1.4" />
  </svg>
);

// ---------------------------------------------------------------- Simulator

function SimulatorPane() {
  const s = useStore(settings);
  const [dev, setDev] = useState<string | null>(null);
  const [advanced, setAdvanced] = useState(false);
  useEffect(() => {
    bridge
      .defaultPaths()
      .then((d) => setDev(d.dev_simulator))
      .catch(() => setDev(null));
  }, []);
  return (
    <>
      <SimulationPane />

      {!advanced ? (
        <button className="ts-btn" onClick={() => setAdvanced(true)}>
          Advanced: compare with LTspice…
        </button>
      ) : (
        <>
          <h3>External simulator (A/B comparison)</h3>
          <label className="ts-check">
            <input type="checkbox" checked={!!s.simulator.useExternal} onChange={(e) => updateSettings({ simulator: { ...s.simulator, useExternal: e.target.checked } })} />
            Use LTspice (or another external command) as the simulator
          </label>
          <p className="ts-hint">
            Run then saves the document and calls this command with the file path as its last argument. It must write{" "}
            <code>&lt;name&gt;.raw</code> (and optionally <code>.log</code>) next to the input.
          </p>
          <label className="ts-field">
            <span>Command</span>
            <div className="ts-row">
              <input
                className="ts-input mono"
                value={s.simulator.command}
                placeholder="/path/to/simulator"
                onChange={(e) => updateSettings({ simulator: { ...s.simulator, command: e.target.value } })}
              />
              <button
                className="ts-btn"
                onClick={async () => {
                  const p = await bridge.openDialog({ title: "Choose simulator executable" });
                  if (p?.[0]) updateSettings({ simulator: { ...s.simulator, command: p[0] } });
                }}
              >
                Browse…
              </button>
            </div>
          </label>
          <label className="ts-field">
            <span>Extra arguments (before the file path)</span>
            <input
              className="ts-input mono"
              value={s.simulator.args.join(" ")}
              placeholder="e.g. -ascii"
              onChange={(e) => updateSettings({ simulator: { ...s.simulator, args: e.target.value.split(/\s+/).filter(Boolean) } })}
            />
          </label>
          {dev && dev !== s.simulator.command && (
            <div className="ts-callout">
              <span>
                Local LTspice oracle found: <code>{dev}</code>
              </span>
              <button className="ts-btn primary" onClick={() => updateSettings({ simulator: { ...s.simulator, command: dev, args: [] } })}>
                Use it
              </button>
            </div>
          )}
        </>
      )}
    </>
  );
}

// ---------------------------------------------------------------- Search Paths

async function browseFolder(title: string): Promise<string | null> {
  const p = await bridge.openDialog({ title, directory: true });
  return p?.[0] ?? null;
}

function PathList({
  label,
  paths,
  disabled,
  onChange,
  onToggle,
  placeholder,
}: {
  label: string;
  paths: string[];
  disabled?: string[];
  onChange: (paths: string[]) => void;
  onToggle?: (path: string, enabled: boolean) => void;
  placeholder: string;
}) {
  const [draft, setDraft] = useState("");
  const add = (p: string) => {
    const v = p.trim();
    if (v) onChange([...paths.filter((x) => x !== v), v]);
    setDraft("");
  };
  return (
    <>
      <div className="ts-pathlist" aria-label={label}>
        {paths.length === 0 && <div className="ts-empty">No folders.</div>}
        {paths.map((p, i) => {
          const off = disabled?.includes(p);
          const expanded = expandPath(p);
          return (
            <div key={p} className={`ts-pathrow${off ? " off" : ""}`}>
              {onToggle && <input type="checkbox" checked={!off} onChange={(e) => onToggle(p, e.target.checked)} aria-label={`Search ${p}`} title="Search this folder" />}
              <code title={expanded !== p ? expanded : undefined}>{p}</code>
              <button className="ts-icon-btn" title="Move up" disabled={i === 0} onClick={() => onChange([...paths.slice(0, i - 1), p, paths[i - 1], ...paths.slice(i + 1)])}>
                ↑
              </button>
              <button className="ts-icon-btn" title="Remove" onClick={() => onChange(paths.filter((_, j) => j !== i))}>
                <Trash2 size={14} />
              </button>
            </div>
          );
        })}
      </div>
      <div className="ts-row">
        <input className="ts-input mono" placeholder={placeholder} value={draft} onChange={(e) => setDraft(e.target.value)} onKeyDown={(e) => e.key === "Enter" && add(draft)} />
        <button className="ts-btn" disabled={!draft.trim()} onClick={() => add(draft)}>
          <Plus size={14} /> Add
        </button>
        <button
          className="ts-btn"
          onClick={async () => {
            const p = await browseFolder(`Add a folder to ${label}`);
            if (p) add(p);
          }}
        >
          <FolderOpen size={14} /> Browse…
        </button>
      </div>
    </>
  );
}

function PathsPane() {
  const s = useStore(settings);
  const [found, setFound] = useState<string[]>([]);
  const [libDraft, setLibDraft] = useState(s.ltspiceLib);
  useEffect(() => {
    bridge
      .defaultPaths()
      .then((d) => setFound(d.lib_roots))
      .catch(() => setFound([]));
  }, []);
  return (
    <>
      <p className="ts-hint">
        Symbols and libraries are looked up in this order: the schematic&apos;s own folder, your files folder, the symbol folders below, TurboSpice&apos;s own
        library, then the LTspice library. Paths may use <code>$HOME</code>, <code>$VAR</code> or <code>%VAR%</code>.
      </p>
      <h3>Your files</h3>
      <div className="ts-row">
        <input
          className="ts-input mono"
          placeholder="e.g. ~/Documents/TurboSpice"
          value={s.userFilesDir}
          aria-label="User files folder"
          onChange={(e) => updateSettings({ userFilesDir: e.target.value })}
        />
        <button
          className="ts-btn"
          onClick={async () => {
            const p = await browseFolder("Choose your files folder");
            if (p) updateSettings({ userFilesDir: p });
          }}
        >
          <FolderOpen size={14} /> Browse…
        </button>
      </div>
      <h3>Symbol folders</h3>
      <PathList
        label="Symbol folders"
        paths={s.symbolPaths}
        disabled={s.disabledSymbolPaths}
        placeholder="/path/to/symbols"
        onChange={(symbolPaths) => updateSettings({ symbolPaths, disabledSymbolPaths: s.disabledSymbolPaths.filter((p) => symbolPaths.includes(p)) })}
        onToggle={(p, on) => updateSettings({ disabledSymbolPaths: on ? s.disabledSymbolPaths.filter((x) => x !== p) : [...s.disabledSymbolPaths, p], symbolPaths: [...s.symbolPaths] })}
      />
      <h3>Library folders (.include / .lib)</h3>
      <p className="ts-hint">Model files named in <code>.include</code> and <code>.lib</code> without a full path are also looked for here.</p>
      <PathList label="Library folders" paths={s.libraryPaths} placeholder="/path/to/models" onChange={(libraryPaths) => updateSettings({ libraryPaths })} />
      <h3>LTspice library</h3>
      <p className="ts-hint">
        An installed LTspice library folder (the one containing <code>sym</code> and <code>cmp</code>). Its symbols and component lists are used in place.
      </p>
      <div className="ts-row">
        <input
          className="ts-input mono"
          placeholder="/path/to/LTspice/lib"
          value={libDraft}
          aria-label="LTspice library folder"
          onChange={(e) => setLibDraft(e.target.value)}
          onBlur={() => updateSettings({ ltspiceLib: libDraft.trim() })}
          onKeyDown={(e) => e.key === "Enter" && updateSettings({ ltspiceLib: libDraft.trim() })}
        />
        <button
          className="ts-btn"
          onClick={async () => {
            const p = await browseFolder("Choose the LTspice library folder");
            if (p) {
              setLibDraft(p);
              updateSettings({ ltspiceLib: p });
            }
          }}
        >
          <FolderOpen size={14} /> Browse…
        </button>
        {s.ltspiceLib && (
          <button
            className="ts-icon-btn"
            title="Don't use an LTspice library"
            onClick={() => {
              setLibDraft("");
              updateSettings({ ltspiceLib: "" });
            }}
          >
            <Trash2 size={14} />
          </button>
        )}
      </div>
      {found
        .filter((f) => f !== s.ltspiceLib)
        .map((f) => (
          <div key={f} className="ts-pathrow">
            <code>{f}</code>
            <button
              className="ts-btn"
              onClick={() => {
                setLibDraft(f);
                updateSettings({ ltspiceLib: f });
              }}
            >
              Use
            </button>
          </div>
        ))}
    </>
  );
}

// ---------------------------------------------------------------- Operation

function OperationPane() {
  const s = useStore(settings);
  const [file, setFile] = useState<string | null>(null);
  useEffect(() => {
    void settingsFilePath().then(setFile);
  }, []);
  return (
    <>
      <h3>Running</h3>
      <label className="ts-check">
        <input type="checkbox" checked={s.saveBeforeRun} onChange={(e) => updateSettings({ saveBeforeRun: e.target.checked })} />
        Save all modified documents before a run
      </label>
      <label className="ts-check">
        <input type="checkbox" checked={s.deleteRawOnClose} onChange={(e) => updateSettings({ deleteRawOnClose: e.target.checked })} />
        Delete a schematic's .raw waveform files when it closes
      </label>
      <h3>Ribbon</h3>
      <div className="ts-segmented" role="radiogroup" aria-label="Icon size">
        {(["large", "small"] as const).map((v) => (
          <button key={v} role="radio" aria-checked={s.iconSize === v} className={s.iconSize === v ? "active" : ""} onClick={() => updateSettings({ iconSize: v })}>
            {v === "large" ? "Large icons" : "Small icons"}
          </button>
        ))}
      </div>
      <h3>Settings file</h3>
      <p className="ts-hint">{file ? <>Stored in <code>{file}</code>.</> : "In the browser, settings are kept in this browser's storage."}</p>
      <div className="ts-row">
        <button
          className="ts-btn"
          onClick={async () => {
            const p = await exportSettings().catch((e) => (notify(String(e), "error"), null));
            if (p) notify("Settings exported", "success", 1600);
          }}
        >
          <Download size={14} /> Export…
        </button>
        <button
          className="ts-btn"
          onClick={async () => {
            const p = await importSettings().catch((e) => (notify(`Import failed: ${e instanceof Error ? e.message : String(e)}`, "error"), null));
            if (p) notify("Settings imported", "success", 1600);
          }}
        >
          <Upload size={14} /> Import…
        </button>
        <button
          className="ts-btn danger"
          onClick={async () => {
            const ok = await confirmDialog("Reset all settings", "Put every setting, including keyboard shortcuts and paths, back to its default?", [
              { key: "cancel", label: "Cancel" },
              { key: "reset", label: "Reset everything", danger: true },
            ], "cancel");
            if (ok === "reset") settings.set({ ...structuredClone(DEFAULT_SETTINGS), recentFiles: s.recentFiles, pinnedRecent: s.pinnedRecent });
          }}
        >
          <RotateCcw size={14} /> Reset all…
        </button>
      </div>
    </>
  );
}

// ---------------------------------------------------------------- Keyboard

// The Keyboard pane lives in keyboardPane.tsx; these re-exports keep older imports working.
export { FIXED_INPUTS, KeyboardPane };
export { parseKeymap, serializeKeymap } from "../commands/keymapFile";

// ---------------------------------------------------------------- registration

registerSettingsPane({
  id: "general",
  title: "General",
  icon: Wrench,
  order: 10,
  keywords: "theme dark light appearance symbol style american european ansi iec zigzag resistor ribbon toolbar status bar tabs diagnostics",
  searchText: ["Theme", "Symbol style", "American (ANSI)", "European (IEC)", "Ribbon", "Toolbar", "Status bar", "Document tabs", "Check the schematic while editing"],
  render: () => <GeneralPane />,
  reset: () => {
    resetSettings(["theme", "uiMode", "showToolbar", "showStatusBar", "showTabs", "liveDiagnostics"]);
    setSymbolStyle("ansi");
  },
});
registerSettingsPane({
  id: "simulator",
  title: "Simulator",
  icon: Zap,
  order: 20,
  keywords: "engine external ltspice a/b compare command",
  searchText: ["External simulator", "Command", "Extra arguments"],
  render: () => <SimulatorPane />,
  reset: () => resetSettings(["simulator"]),
});
registerSettingsPane({
  id: "drafting",
  title: "Drafting",
  icon: PenLine,
  order: 30,
  keywords: "font bold pen thickness page view hidden attribute text info badges schematic",
  searchText: ["Font", "Pen thickness", "Page view", "Show hidden attribute text", "Info badges"],
  render: () => <DraftingPane />,
  reset: () => {
    const d = DEFAULT_RENDER_SETTINGS;
    updateRenderSettings({ font: d.font, penThickness: d.penThickness, pageView: d.pageView, showHiddenText: d.showHiddenText, infoBadges: d.infoBadges });
  },
});
registerSettingsPane({
  id: "colors",
  title: "Colors",
  icon: Palette,
  order: 40,
  keywords: "color colour palette modern classic theme background wire selection",
  searchText: ["Palette", "Modern", "Classic"],
  render: () => <ColorsPane />,
  reset: () => updateRenderSettings({ palette: DEFAULT_RENDER_SETTINGS.palette, overrides: {} }),
});
registerSettingsPane({
  id: "paths",
  title: "Search Paths",
  icon: Folders,
  order: 60,
  keywords: "library symbols folders include lib user files ltspice path",
  searchText: ["Your files", "Symbol folders", "Library folders", "LTspice library"],
  render: () => <PathsPane />,
  reset: () => resetSettings(["userFilesDir", "symbolPaths", "disabledSymbolPaths", "libraryPaths"]),
});
registerSettingsPane({
  id: "operation",
  title: "Operation",
  icon: SlidersHorizontal,
  order: 80,
  keywords: "save before run icon size export import settings file reset",
  searchText: ["Save all modified documents before a run", "Icon size", "Export", "Import", "Reset all"],
  render: () => <OperationPane />,
  reset: () => resetSettings(["saveBeforeRun", "deleteRawOnClose", "iconSize"]),
});
registerSettingsPane({
  id: "keyboard",
  title: "Keyboard",
  icon: Keyboard,
  order: 90,
  keywords: "shortcuts keys bindings profile classic preset hotkeys mouse kicad eeschema ltspice turbospice conflicts cheat sheet import export",
  searchText: ["TurboSpice", "LTspice 26", "LTspice classic (XVII/IV)", "KiCad (eeschema)", "Record key", "Cheat sheet", "Mouse and fixed keys"],
  render: () => <KeyboardPane />,
  reset: () => resetBindings(),
});

/** Registered panes, for tests and the ACTIONS.md settings table. */
export function registeredPaneIds(): string[] {
  return settingsPanes().map((p) => p.id);
}

export function openAbout(): Promise<void> {
  return openModal<void>((close) => (
    <Dialog title="About TurboSpice" onClose={() => close()} footer={<button className="ts-btn primary" onClick={() => close()}>Close</button>}>
      <div className="ts-about">
        <div className="ts-about-logo">
          <Zap size={28} />
        </div>
        <div>
          <h2>TurboSpice</h2>
          <p className="ts-dim">v0.1.0 · LTspice-compatible simulator and schematic editor</p>
          <p>
            Press <kbd>{formatKey("Ctrl+K")}</kbd> for the command palette and <kbd>F1</kbd> for help. Keyboard presets and paths live in Settings.
          </p>
        </div>
      </div>
    </Dialog>
  ));
}
