/**
 * The Settings dialog: a searchable list of panes from the settings-pane
 * registry (settings/panes.ts), each with a Reset button. Platform registers
 * General, Simulator, Search Paths, Operation and Keyboard here; other areas
 * register theirs from their own files.
 */
import { ArrowUp, Download, FolderOpen, Keyboard, Plus, RotateCcw, Search, SlidersHorizontal, Trash2, Upload, Wrench, X, Zap, Folders, Palette, PenLine } from "lucide-react";
import { ColorsPane, DraftingPane } from "../schematic/colorsPane";
import { SchematicDraftingPane } from "../schematic/draftingPane";
import { resetDraftingPrefs } from "../schematic/prefs";
import { DEFAULT_RENDER_SETTINGS, updateRenderSettings } from "../schematic/renderSettings";
import { useEffect, useState } from "react";
import { bridge } from "../bridge";
import { resetBindings } from "../commands/keymap";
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
import { PrefGroup, PrefRow, PrefSelect, PrefSwitch } from "../settings/prefs";
import { resetSimSettings } from "./simSettings";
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

const clampInt = (v: string, lo: number, hi: number, def: number) => Math.max(lo, Math.min(hi, Math.round(Number(v)) || def));

function GeneralPane() {
  const s = useStore(settings);
  const classic = s.uiMode === "classic";
  return (
    <div className="pf">
      <PrefGroup title="Appearance">
        <PrefRow label="Theme">
          <PrefSelect<ThemePref>
            label="Theme"
            value={s.theme}
            onChange={(theme) => updateSettings({ theme })}
            options={[
              { value: "light", label: "Light" },
              { value: "dark", label: "Dark" },
              { value: "system", label: "System" },
            ]}
          />
        </PrefRow>
        <PrefRow label="Resistor symbol" tip="TurboSpice's own library; other symbols are the same in both styles">
          <PrefSelect<"ansi" | "iec">
            label="Symbol style"
            value={s.symbolStyle}
            onChange={(v) => setSymbolStyle(v)}
            options={[
              { value: "ansi", label: "American (ANSI)", tip: "Zigzag resistor" },
              { value: "iec", label: "European (IEC)", tip: "Box resistor" },
            ]}
          />
        </PrefRow>
      </PrefGroup>
      <PrefGroup title="Window">
        <PrefRow label="Commands">
          <PrefSelect<"ribbon" | "classic">
            label="Layout"
            value={s.uiMode}
            onChange={(uiMode) => updateSettings({ uiMode })}
            options={[
              { value: "ribbon", label: "Ribbon" },
              { value: "classic", label: "Menu bar and toolbar" },
            ]}
          />
        </PrefRow>
        {classic ? (
          <PrefSwitch label="Toolbar" checked={s.showToolbar} onChange={(showToolbar) => updateSettings({ showToolbar })} />
        ) : (
          <PrefRow label="Ribbon icons">
            <PrefSelect<"large" | "small">
              label="Icon size"
              value={s.iconSize}
              onChange={(iconSize) => updateSettings({ iconSize })}
              options={[
                { value: "large", label: "Large" },
                { value: "small", label: "Small" },
              ]}
            />
          </PrefRow>
        )}
        <PrefSwitch label="Document tabs" checked={s.showTabs} onChange={(showTabs) => updateSettings({ showTabs })} />
        <PrefSwitch label="Status bar" checked={s.showStatusBar} onChange={(showStatusBar) => updateSettings({ showStatusBar })} />
      </PrefGroup>
      <PrefGroup title="Schematic">
        <PrefSwitch
          label="Check while editing"
          tip="Unconnected pins, missing models, directive typos"
          checked={s.liveDiagnostics}
          onChange={(liveDiagnostics) => updateSettings({ liveDiagnostics })}
        />
      </PrefGroup>
      <PrefGroup title="Netlist editor">
        <PrefRow label="Font size">
          <input className="ts-input num" type="number" min={8} max={32} aria-label="Font size" value={s.netlistFontSize} onChange={(e) => updateSettings({ netlistFontSize: clampInt(e.target.value, 8, 32, 13) })} />
        </PrefRow>
        <PrefRow label="Tab width">
          <input className="ts-input num" type="number" min={1} max={16} aria-label="Tab width" value={s.netlistTabWidth} onChange={(e) => updateSettings({ netlistTabWidth: clampInt(e.target.value, 1, 16, 8) })} />
        </PrefRow>
        <PrefSwitch label="Wrap long lines" checked={s.netlistWrap} onChange={(netlistWrap) => updateSettings({ netlistWrap })} />
      </PrefGroup>
    </div>
  );
}

// ---------------------------------------------------------------- Simulator

function ExternalSimulator() {
  const s = useStore(settings);
  const sim = s.simulator;
  const [dev, setDev] = useState<string | null>(null);
  useEffect(() => {
    bridge
      .defaultPaths()
      .then((d) => setDev(d.dev_simulator))
      .catch(() => setDev(null));
  }, []);
  const set = (patch: Partial<typeof sim>) => updateSettings({ simulator: { ...sim, ...patch } });
  return (
    <PrefGroup title="External simulator" tip="For A/B comparison: Run saves the file and calls this command with its path as the last argument; it must write <name>.raw next to it">
      <PrefSwitch label="Use instead of the built-in engine" checked={!!sim.useExternal} onChange={(useExternal) => set({ useExternal })} />
      <PrefRow label="Command" wide>
        <input className="ts-input mono path" value={sim.command} placeholder="/path/to/LTspice" aria-label="Simulator command" onChange={(e) => set({ command: e.target.value })} />
        {dev && dev !== sim.command && (
          <button className="ts-btn" title={dev} onClick={() => set({ command: dev, args: [] })}>
            Use local LTspice
          </button>
        )}
        <button
          className="ts-btn"
          onClick={async () => {
            const p = await bridge.openDialog({ title: "Choose simulator executable" });
            if (p?.[0]) set({ command: p[0] });
          }}
        >
          Browse…
        </button>
      </PrefRow>
      <PrefRow label="Arguments" tip="Placed before the file path">
        <input
          className="ts-input mono"
          style={{ width: 220 }}
          value={sim.args.join(" ")}
          placeholder="-ascii"
          aria-label="Simulator arguments"
          onChange={(e) => set({ args: e.target.value.split(/\s+/).filter(Boolean) })}
        />
      </PrefRow>
    </PrefGroup>
  );
}

function SimulatorPane() {
  return (
    <div className="pf">
      <SimulationPane />
      <ExternalSimulator />
    </div>
  );
}

// ---------------------------------------------------------------- Search Paths

async function browseFolder(title: string): Promise<string | null> {
  const p = await bridge.openDialog({ title, directory: true });
  return p?.[0] ?? null;
}

/** A group box listing folders, one row each, with an add row at the bottom. */
function PathList({
  title,
  tip,
  paths,
  disabled,
  onChange,
  onToggle,
  placeholder,
}: {
  title: string;
  tip?: string;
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
    <PrefGroup title={title} tip={tip}>
      <>
        {paths.map((p, i) => {
          const off = disabled?.includes(p);
          const expanded = expandPath(p);
          return (
            <div key={p} className={`pf-row pf-path${off ? " off" : ""}`}>
              {onToggle && <input type="checkbox" checked={!off} onChange={(e) => onToggle(p, e.target.checked)} aria-label={`Search ${p}`} title="Search this folder" />}
              <code title={expanded !== p ? expanded : p}>{p}</code>
              <button className="ts-icon-btn" title="Move up" aria-label={`Move ${p} up`} disabled={i === 0} onClick={() => onChange([...paths.slice(0, i - 1), p, paths[i - 1], ...paths.slice(i + 1)])}>
                <ArrowUp size={13} />
              </button>
              <button className="ts-icon-btn" title="Remove" aria-label={`Remove ${p}`} onClick={() => onChange(paths.filter((_, j) => j !== i))}>
                <Trash2 size={13} />
              </button>
            </div>
          );
        })}
      </>
      <div className="pf-row">
        <span className="pf-ctl" style={{ flex: 1 }}>
          <input className="ts-input mono path" placeholder={placeholder} value={draft} aria-label={`Add to ${title}`} onChange={(e) => setDraft(e.target.value)} onKeyDown={(e) => e.key === "Enter" && add(draft)} />
          <button className="ts-btn" disabled={!draft.trim()} onClick={() => add(draft)}>
            <Plus size={13} /> Add
          </button>
          <button
            className="ts-btn"
            onClick={async () => {
              const p = await browseFolder(`Add a folder to ${title}`);
              if (p) add(p);
            }}
          >
            <FolderOpen size={13} /> Browse…
          </button>
        </span>
      </div>
    </PrefGroup>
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
  const pickLib = (p: string) => {
    setLibDraft(p);
    updateSettings({ ltspiceLib: p });
  };
  const others = found.filter((f) => f !== s.ltspiceLib);
  return (
    <div className="pf">
      <PrefGroup title="Folders" tip="Lookup order: the schematic's folder, your files, symbol folders, TurboSpice's library, the LTspice library. Paths may use $HOME, $VAR or %VAR%">
        <PrefRow label="Your files" wide>
          <input className="ts-input mono path" placeholder="~/Documents/TurboSpice" value={s.userFilesDir} aria-label="User files folder" onChange={(e) => updateSettings({ userFilesDir: e.target.value })} />
          <button
            className="ts-btn"
            onClick={async () => {
              const p = await browseFolder("Choose your files folder");
              if (p) updateSettings({ userFilesDir: p });
            }}
          >
            <FolderOpen size={13} /> Browse…
          </button>
        </PrefRow>
        <PrefRow label="LTspice library" tip="An installed LTspice lib folder (with sym and cmp)" wide>
          <input
            className="ts-input mono path"
            placeholder="/path/to/LTspice/lib"
            value={libDraft}
            aria-label="LTspice library folder"
            onChange={(e) => setLibDraft(e.target.value)}
            onBlur={() => updateSettings({ ltspiceLib: libDraft.trim() })}
            onKeyDown={(e) => e.key === "Enter" && updateSettings({ ltspiceLib: libDraft.trim() })}
          />
          {others.length > 0 && (
            <select className="ts-input" style={{ width: 90, minWidth: 0 }} aria-label="Detected LTspice libraries" value="" onChange={(e) => e.target.value && pickLib(e.target.value)}>
              <option value="">Found…</option>
              {others.map((f) => (
                <option key={f} value={f}>
                  {f}
                </option>
              ))}
            </select>
          )}
          <button
            className="ts-btn"
            onClick={async () => {
              const p = await browseFolder("Choose the LTspice library folder");
              if (p) pickLib(p);
            }}
          >
            <FolderOpen size={13} /> Browse…
          </button>
        </PrefRow>
      </PrefGroup>
      <PathList
        title="Symbol folders"
        paths={s.symbolPaths}
        disabled={s.disabledSymbolPaths}
        placeholder="/path/to/symbols"
        onChange={(symbolPaths) => updateSettings({ symbolPaths, disabledSymbolPaths: s.disabledSymbolPaths.filter((p) => symbolPaths.includes(p)) })}
        onToggle={(p, on) => updateSettings({ disabledSymbolPaths: on ? s.disabledSymbolPaths.filter((x) => x !== p) : [...s.disabledSymbolPaths, p], symbolPaths: [...s.symbolPaths] })}
      />
      <PathList title="Library folders" tip=".include and .lib files without a full path" paths={s.libraryPaths} placeholder="/path/to/models" onChange={(libraryPaths) => updateSettings({ libraryPaths })} />
    </div>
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
    <div className="pf">
      <PrefGroup title="Running">
        <PrefSwitch label="Save all files before a run" checked={s.saveBeforeRun} onChange={(saveBeforeRun) => updateSettings({ saveBeforeRun })} />
        <PrefSwitch label="Delete .raw files when a schematic closes" checked={s.deleteRawOnClose} onChange={(deleteRawOnClose) => updateSettings({ deleteRawOnClose })} />
      </PrefGroup>
      <PrefGroup title="Settings file">
        <PrefRow label={file ? <code title={file}>{file}</code> : "Browser storage"}>
          <button
            className="ts-btn"
            onClick={async () => {
              const p = await exportSettings().catch((e) => (notify(String(e), "error"), null));
              if (p) notify("Settings exported", "success", 1600);
            }}
          >
            <Download size={13} /> Export…
          </button>
          <button
            className="ts-btn"
            onClick={async () => {
              const p = await importSettings().catch((e) => (notify(`Import failed: ${e instanceof Error ? e.message : String(e)}`, "error"), null));
              if (p) notify("Settings imported", "success", 1600);
            }}
          >
            <Upload size={13} /> Import…
          </button>
          <button
            className="ts-btn danger"
            onClick={async () => {
              const ok = await confirmDialog("Reset all settings", "Reset every setting, including keyboard shortcuts and paths?", [
                { key: "cancel", label: "Cancel" },
                { key: "reset", label: "Reset everything", danger: true },
              ], "cancel");
              if (ok === "reset") settings.set({ ...structuredClone(DEFAULT_SETTINGS), recentFiles: s.recentFiles, pinnedRecent: s.pinnedRecent });
            }}
          >
            <RotateCcw size={13} /> Reset all…
          </button>
        </PrefRow>
      </PrefGroup>
    </div>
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
  keywords: "theme dark light appearance symbol style american european ansi iec zigzag resistor ribbon toolbar status bar tabs diagnostics icon size netlist editor font tab wrap",
  searchText: ["Theme", "Resistor symbol", "American (ANSI)", "European (IEC)", "Ribbon", "Ribbon icons", "Toolbar", "Status bar", "Document tabs", "Check while editing", "Font size", "Tab width", "Wrap long lines"],
  render: () => <GeneralPane />,
  reset: () => {
    resetSettings(["theme", "uiMode", "showToolbar", "showStatusBar", "showTabs", "liveDiagnostics", "iconSize", "netlistFontSize", "netlistTabWidth", "netlistWrap"]);
    setSymbolStyle("ansi");
  },
});
registerSettingsPane({
  id: "simulator",
  title: "Simulator",
  icon: Zap,
  order: 20,
  keywords: "engine external ltspice a/b compare command integration method trapezoidal gear tolerances reltol abstol vntol chgtol trtol gmin threads save defaults currents compress ascii raw folder marching noopiter gminsteps srcsteps",
  searchText: ["Integration method", "Tolerances", "Threads", "Direct Newton", "Gmin stepping", "Source stepping", "Device currents", "Subcircuit node voltages", "Subcircuit device currents", "Compress transient data", "ASCII .raw files", "Results folder", "Marching waveforms", "External simulator", "Command", "Arguments"],
  render: () => <SimulatorPane />,
  reset: () => {
    resetSimSettings();
    resetSettings(["simulator"]);
  },
});
registerSettingsPane({
  id: "drafting",
  title: "Drafting",
  icon: PenLine,
  order: 30,
  keywords: "font bold pen thickness page view hidden attribute text info badges schematic drafting options grid anchors unconnected pins ortho orthogonal wires stretch pin shorts auto scroll wheel zoom right-click drag cursor crosshair undo",
  searchText: ["Grid points", "Text anchor points", "Unconnected pins", "Orthogonal wires", "Orthogonal stretch", "Cut angled wires in Stretch", "Allow direct pin shorts", "Right-click on a part", "Drag on empty space", "Cursor", "Reverse wheel zoom", "Auto-scroll at the edge", "Undo levels", "Font", "Pen thickness", "Page view", "Hidden attribute text", "Info badges"],
  render: () => (
    <div className="pf">
      <SchematicDraftingPane />
      <DraftingPane />
    </div>
  ),
  reset: () => {
    resetDraftingPrefs();
    resetSettings(["showGrid"]);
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
  keywords: "save before run delete raw close export import settings file reset",
  searchText: ["Save all files before a run", "Delete .raw files", "Export", "Import", "Reset all"],
  render: () => <OperationPane />,
  reset: () => resetSettings(["saveBeforeRun", "deleteRawOnClose"]),
});
registerSettingsPane({
  id: "keyboard",
  title: "Keyboard",
  icon: Keyboard,
  order: 90,
  keywords: "shortcuts keys bindings profile classic preset hotkeys mouse kicad eeschema ltspice turbospice conflicts cheat sheet import export",
  searchText: ["Keyboard profile", "TurboSpice", "LTspice 26", "LTspice classic (XVII/IV)", "KiCad (eeschema)", "Record key", "Cheat sheet", "Mouse and fixed keys"],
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
          <p className="ts-dim">Version 0.1.0</p>
        </div>
      </div>
    </Dialog>
  ));
}
