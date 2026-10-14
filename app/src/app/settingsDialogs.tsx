/**
 * The Settings dialog: pages from the settings-pane registry
 * (settings/panes.ts) in a list on the left, a search in the header that
 * filters the rows of every page at once, and a Changed view listing every
 * setting that differs from its default. The footer has the page's Reset
 * button and a "…" menu with settings file Export/Import and Reset all.
 * Platform registers General, Simulator, Search Paths and Keyboard here;
 * other areas register theirs from their own files.
 */
import { ArrowUp, Download, FolderOpen, Folders, Keyboard, MoreHorizontal, Palette, PenLine, Plus, RotateCcw, Search, Settings as SettingsIcon, SlidersHorizontal, SquarePen, Trash2, Upload, X, Zap } from "lucide-react";
import { ColorRows, ColorsPane, DraftingPane } from "../schematic/colorsPane";
import { SchematicDraftingPane } from "../schematic/draftingPane";
import { resetDraftingPrefs } from "../schematic/prefs";
import { DEFAULT_RENDER_SETTINGS, updateRenderSettings } from "../schematic/renderSettings";
import { useEffect, useLayoutEffect, useRef, useState, type RefObject } from "react";
import { bridge } from "../bridge";
import { isMac, resetBindings } from "../commands/keymap";
import { panesChanged, registerSettingsPane, settingsPanes, getSettingsPane, type SettingsPane } from "../settings/panes";
import { exportSettings, importSettings } from "../settings/persist";
import { openContextMenu } from "../ui/contextMenu";
import { DEFAULT_SETTINGS, expandPath, resetSettings, setSymbolStyle, settings, updateSettings, type ThemePref } from "../settings/settings";
import { confirmDialog, Dialog, openModal } from "../ui/modal";
import { notify } from "../ui/toast";
import { useEmitter, useStore } from "../util/store";
import { modOf, optionLabel, PrefChecks, PrefFilterContext, PrefGroup, PrefRow, PrefSelect, type PrefFilter, type PrefOption } from "../settings/prefs";
import { resetSimSettings } from "./simSettings";
import { SimOptionsLine, SimulationPane } from "./simulationPane";
import { analyticsPrefs } from "./analytics";
import { FIXED_INPUTS, KeyboardPane, KeyboardRows } from "./keyboardPane";

/** A pane id (`general`, `simulator`, `paths`, `keyboard`, or one registered elsewhere), or `changed`. */
export type SettingsTab = string;

const ALIASES: Record<string, string> = { library: "paths", operation: "simulator" };

/** Every setting back to its default (recent files stay). */
function resetEverything(): void {
  const s = settings.get();
  for (const p of settingsPanes()) p.reset?.();
  settings.set({ ...structuredClone(DEFAULT_SETTINGS), recentFiles: s.recentFiles, pinnedRecent: s.pinnedRecent });
}

async function confirmResetAll(): Promise<void> {
  const ok = await confirmDialog("Reset all settings", "Reset every setting, including keyboard shortcuts and paths?", [
    { key: "cancel", label: "Cancel" },
    { key: "reset", label: "Reset everything", danger: true },
  ], "cancel");
  if (ok === "reset") resetEverything();
}

/** The footer "…" menu: the settings file and Reset all. */
function settingsFileMenu(e: React.MouseEvent<HTMLElement>) {
  const r = e.currentTarget.getBoundingClientRect();
  openContextMenu(
    { x: r.left, y: r.top - 4 - 3 * 28 },
    [
      {
        label: "Export Settings…",
        icon: Download,
        run: async () => {
          const p = await exportSettings().catch((err) => (notify(String(err), "error"), null));
          if (p) notify("Settings exported", "success", 1600);
        },
      },
      {
        label: "Import Settings…",
        icon: Upload,
        run: async () => {
          const p = await importSettings().catch((err) => (notify(`Import failed: ${err instanceof Error ? err.message : String(err)}`, "error"), null));
          if (p) notify("Settings imported", "success", 1600);
        },
      },
      { separator: true },
      { label: "Reset All Settings…", icon: RotateCcw, run: () => void confirmResetAll() },
    ],
    { label: "Settings file" },
  );
}

export function openSettings(tab: SettingsTab = "general"): Promise<void> {
  const id = ALIASES[tab] ?? tab;
  return openModal<void>((close) => <SettingsDialog initial={id === "changed" || getSettingsPane(id) ? id : "general"} onClose={() => close()} />);
}

/** A pane's rows under a filter (search or the Changed view). */
function FilteredPane({ pane, filter }: { pane: SettingsPane; filter: PrefFilter }) {
  return (
    <PrefFilterContext.Provider value={filter}>
      <div className="pf pf-result" data-result-pane={pane.id}>
        {(pane.rows ?? pane.render)()}
      </div>
    </PrefFilterContext.Provider>
  );
}

/** Rows shown per pane inside `ref` (kept current as rows come and go). */
function useRowCounts(ref: RefObject<HTMLDivElement | null>, key: string | null): Record<string, number> {
  const [counts, setCounts] = useState<Record<string, number>>({});
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el || key === null) return;
    const measure = () => {
      const next: Record<string, number> = {};
      el.querySelectorAll<HTMLElement>("[data-result-pane]").forEach((b) => (next[b.dataset.resultPane!] = b.querySelectorAll(".pf-row").length));
      setCounts((prev) => (JSON.stringify(prev) === JSON.stringify(next) ? prev : next));
    };
    measure();
    const mo = new MutationObserver(measure);
    mo.observe(el, { childList: true, subtree: true });
    return () => mo.disconnect();
  }, [ref, key]);
  return counts;
}

const total = (c: Record<string, number>) => Object.values(c).reduce((a, b) => a + b, 0);

function SettingsDialog({ initial, onClose }: { initial: string; onClose: () => void }) {
  useEmitter(panesChanged);
  const panes = settingsPanes();
  const [view, setView] = useState(initial);
  const [q, setQ] = useState("");
  const findRef = useRef<HTMLInputElement>(null);
  const resultsRef = useRef<HTMLDivElement>(null);
  const changedRef = useRef<HTMLDivElement>(null);
  const words = q.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const searching = words.length > 0;
  const hits = useRowCounts(resultsRef, searching ? q : null);
  const changedCounts = useRowCounts(changedRef, "changed");
  const changed = total(changedCounts);
  const showChanged = !searching && view === "changed";
  const pane = view === "changed" ? undefined : getSettingsPane(view);

  // Cmd/Ctrl+F goes to the search field, whatever has focus in the dialog.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key.toLowerCase() === "f" && (isMac ? e.metaKey : e.ctrlKey) && !e.altKey && !e.shiftKey) {
        e.preventDefault();
        e.stopPropagation();
        findRef.current?.focus();
        findRef.current?.select();
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, []);

  const open = (id: string) => {
    if (searching && id !== "changed" && hits[id]) {
      resultsRef.current?.querySelector(`[data-result-pane="${id}"]`)?.scrollIntoView({ block: "start" });
      return;
    }
    setQ("");
    setView(id);
  };

  const more = (
    <button className="ts-btn ts-settings-more" aria-label="More settings actions" title="Export, import, reset all" onClick={settingsFileMenu}>
      <MoreHorizontal size={15} />
    </button>
  );
  const close = (
    <button className="ts-btn primary" onClick={onClose}>
      Close
    </button>
  );
  const footer = searching ? (
    <>
      {more}
      <span className="grow" />
      {close}
    </>
  ) : showChanged ? (
    <>
      <button className="ts-btn" disabled={!changed} onClick={() => void confirmResetAll()} title="Put every setting back to its default">
        <RotateCcw size={14} /> Reset All…
      </button>
      {more}
      <span className="grow" />
      {close}
    </>
  ) : (
    <>
      <button className="ts-btn" disabled={!pane?.reset} onClick={() => pane?.reset?.()} title="Put this page's settings back to their defaults">
        <RotateCcw size={14} /> Reset {pane?.title ?? ""}
      </button>
      {more}
      {pane?.footer?.()}
      <span className="grow" />
      {close}
    </>
  );

  const find = (
    <label className="ts-settings-find">
      <Search size={13} />
      <input
        ref={findRef}
        autoFocus
        placeholder="Search settings"
        aria-label="Search settings"
        value={q}
        onChange={(e) => setQ(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Escape" && q) {
            e.preventDefault();
            setQ("");
          }
        }}
      />
      {q ? (
        <button className="ts-icon-btn" aria-label="Clear search" onClick={() => setQ("")}>
          <X size={12} />
        </button>
      ) : (
        <kbd>{isMac ? "⌘F" : "Ctrl+F"}</kbd>
      )}
    </label>
  );

  return (
    <Dialog title="Settings" onClose={onClose} width={900} className="ts-settings-dialog" headerExtra={find} footer={footer}>
      <div className="ts-settings">
        <nav className="ts-settings-nav" aria-label="Settings pages">
          {panes.map((p) => {
            const n = hits[p.id] ?? 0;
            const cls = searching ? (n ? "hit" : "dim") : view === p.id ? "active" : "";
            return (
              <button key={p.id} className={cls} onClick={() => open(p.id)} data-pane={p.id} aria-current={!searching && view === p.id ? "page" : undefined}>
                {p.icon ? <p.icon size={15} /> : <SlidersHorizontal size={15} />}
                <span>{p.title}</span>
                {searching && n > 0 && <span className="n">{n}</span>}
              </button>
            );
          })}
          <div className="ts-settings-sep" />
          <button className={showChanged ? "active" : ""} onClick={() => open("changed")} data-pane="changed" aria-current={showChanged ? "page" : undefined} title="Settings that differ from their defaults">
            <SquarePen size={15} />
            <span>Changed</span>
            {changed > 0 && <span className="n">{changed}</span>}
          </button>
        </nav>
        <div className="ts-settings-body" data-pane={searching ? "search" : view}>
          {searching ? (
            <div ref={resultsRef} className="pf-results">
              {panes.map((p) => (
                <FilteredPane key={p.id} pane={p} filter={{ words, changedOnly: false, pane: p.title }} />
              ))}
              {total(hits) === 0 && <div className="ts-settings-none">No settings match “{q.trim()}”.</div>}
            </div>
          ) : (
            !showChanged && pane?.render()
          )}
          {/* Always mounted: it counts the changed settings for the list on the left. */}
          <div ref={changedRef} className="pf-results" style={showChanged ? undefined : { display: "none" }}>
            {panes.map((p) => (
              <FilteredPane key={p.id} pane={p} filter={{ words: [], changedOnly: true, pane: p.title }} />
            ))}
            {changed === 0 && <div className="ts-settings-none">Every setting is at its default.</div>}
          </div>
        </div>
      </div>
    </Dialog>
  );
}

// ---------------------------------------------------------------- General

const clampInt = (v: string, lo: number, hi: number, def: number) => Math.max(lo, Math.min(hi, Math.round(Number(v)) || def));

const THEMES: PrefOption<ThemePref>[] = [
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
  { value: "system", label: "System" },
];
const LAYOUTS: PrefOption<"ribbon" | "classic">[] = [
  { value: "ribbon", label: "Ribbon" },
  { value: "classic", label: "Menu bar and toolbar" },
];
const ICON_SIZES: PrefOption<"large" | "small">[] = [
  { value: "large", label: "Large" },
  { value: "small", label: "Small" },
];
const SYMBOL_STYLES: PrefOption<"ansi" | "iec">[] = [
  { value: "ansi", label: "American (ANSI)", tip: "Zigzag resistor" },
  { value: "iec", label: "European (IEC)", tip: "Box resistor" },
];

function GeneralPane() {
  const s = useStore(settings);
  const m = modOf(s, DEFAULT_SETTINGS, updateSettings);
  const d = DEFAULT_SETTINGS;
  const classic = s.uiMode === "classic";
  const a = analyticsPrefs.get();
  return (
    <div className="pf">
      <PrefGroup title="Appearance">
        <PrefRow label="Theme" keywords="dark light system appearance" mod={m("theme", optionLabel(THEMES, d.theme))}>
          <PrefSelect<ThemePref> label="Theme" value={s.theme} onChange={(theme) => updateSettings({ theme })} options={THEMES} />
        </PrefRow>
        <PrefRow
          label="Resistor symbol"
          tip="TurboSpice's own library; other symbols are the same in both styles"
          keywords="symbol style american european ansi iec zigzag box"
          mod={{ changed: s.symbolStyle !== d.symbolStyle, reset: () => setSymbolStyle(d.symbolStyle), def: optionLabel(SYMBOL_STYLES, d.symbolStyle) }}
        >
          <PrefSelect<"ansi" | "iec"> label="Symbol style" value={s.symbolStyle} onChange={(v) => setSymbolStyle(v)} options={SYMBOL_STYLES} />
        </PrefRow>
      </PrefGroup>
      <PrefGroup title="Window">
        <PrefRow label="Commands" keywords="layout ribbon menu bar toolbar classic" mod={m("uiMode", optionLabel(LAYOUTS, d.uiMode))}>
          <PrefSelect<"ribbon" | "classic"> label="Layout" value={s.uiMode} onChange={(uiMode) => updateSettings({ uiMode })} options={LAYOUTS} />
        </PrefRow>
        {!classic && (
          <PrefRow label="Ribbon icons" keywords="icon size" mod={m("iconSize", optionLabel(ICON_SIZES, d.iconSize))}>
            <PrefSelect<"large" | "small"> label="Icon size" value={s.iconSize} onChange={(iconSize) => updateSettings({ iconSize })} options={ICON_SIZES} />
          </PrefRow>
        )}
        <PrefChecks
          label="Show"
          items={[
            ...(classic ? [{ label: "Toolbar", checked: s.showToolbar, onChange: (showToolbar: boolean) => updateSettings({ showToolbar }), mod: m("showToolbar") }] : []),
            { label: "Document tabs", checked: s.showTabs, onChange: (showTabs) => updateSettings({ showTabs }), mod: m("showTabs") },
            { label: "Status bar", checked: s.showStatusBar, onChange: (showStatusBar) => updateSettings({ showStatusBar }), mod: m("showStatusBar") },
          ]}
        />
      </PrefGroup>
      <PrefGroup title="Editors">
        <PrefRow label="Netlist font size" keywords="netlist editor font size" mod={m("netlistFontSize", String(d.netlistFontSize))}>
          <input className="ts-input num" type="number" min={8} max={32} aria-label="Font size" value={s.netlistFontSize} onChange={(e) => updateSettings({ netlistFontSize: clampInt(e.target.value, 8, 32, 13) })} />
        </PrefRow>
        <PrefRow label="Netlist tab width" keywords="netlist editor tab width" mod={m("netlistTabWidth", String(d.netlistTabWidth))}>
          <input className="ts-input num" type="number" min={1} max={16} aria-label="Tab width" value={s.netlistTabWidth} onChange={(e) => updateSettings({ netlistTabWidth: clampInt(e.target.value, 1, 16, 8) })} />
        </PrefRow>
        <PrefChecks items={[{ label: "Wrap long netlist lines", keywords: "netlist editor wrap long lines", checked: s.netlistWrap, onChange: (netlistWrap) => updateSettings({ netlistWrap }), mod: m("netlistWrap") }]} />
        <PrefChecks
          items={[
            {
              label: "Check schematics while editing",
              keywords: "schematic check while editing live diagnostics",
              tip: "Unconnected pins, missing models, directive typos",
              checked: s.liveDiagnostics,
              onChange: (liveDiagnostics) => updateSettings({ liveDiagnostics }),
              mod: m("liveDiagnostics"),
            },
          ]}
        />
      </PrefGroup>
      <PrefGroup title="Privacy">
        <PrefChecks
          items={[
            {
              label: "Share anonymous usage data",
              keywords: "analytics telemetry",
              tip: "Which features are used, how simulations go, and crash reports. Never your circuits or file names.",
              checked: a.enabled,
              onChange: (enabled) => analyticsPrefs.set({ enabled }),
              mod: { changed: !a.enabled, reset: () => analyticsPrefs.reset() },
            },
          ]}
        />
      </PrefGroup>
    </div>
  );
}

// ---------------------------------------------------------------- Simulator

function SimulatorPane() {
  const s = useStore(settings);
  const m = modOf(s, DEFAULT_SETTINGS, updateSettings);
  return (
    <div className="pf">
      <SimulationPane />
      <PrefGroup title="Running">
        <PrefChecks
          keywords="operation"
          items={[
            { label: "Save all files before a run", checked: s.saveBeforeRun, onChange: (saveBeforeRun) => updateSettings({ saveBeforeRun }), mod: m("saveBeforeRun") },
            { label: "Delete .raw files when a schematic closes", checked: s.deleteRawOnClose, onChange: (deleteRawOnClose) => updateSettings({ deleteRawOnClose }), mod: m("deleteRawOnClose") },
          ]}
        />
      </PrefGroup>
    </div>
  );
}

// ---------------------------------------------------------------- Search Paths

async function browseFolder(title: string): Promise<string | null> {
  const p = await bridge.openDialog({ title, directory: true });
  return p?.[0] ?? null;
}

/** A list box of folders, one line each, with an Add button below. */
function FolderList({
  title,
  paths,
  disabled,
  onChange,
  onToggle,
}: {
  title: string;
  paths: string[];
  disabled?: string[];
  onChange: (paths: string[]) => void;
  onToggle?: (path: string, enabled: boolean) => void;
}) {
  const add = async () => {
    const v = (await browseFolder(`Add a folder to ${title}`))?.trim();
    if (v) onChange([...paths.filter((x) => x !== v), v]);
  };
  const addButton = (
    <button className="ts-btn" aria-label={`Add to ${title}`} onClick={() => void add()}>
      <Plus size={13} /> Add Folder…
    </button>
  );
  if (paths.length === 0)
    return (
      <>
        <span className="pf-none">None</span>
        {addButton}
      </>
    );
  return (
    <div className="pf-list-wrap">
      <div className="pf-list">
        {paths.map((p, i) => {
          const off = disabled?.includes(p);
          const expanded = expandPath(p);
          return (
            <div key={p} className={`pf-list-item${off ? " off" : ""}`}>
              {onToggle && <input type="checkbox" className="pf-box" checked={!off} onChange={(e) => onToggle(p, e.target.checked)} aria-label={`Search ${p}`} title="Search this folder" />}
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
      </div>
      {addButton}
    </div>
  );
}

function PathsPane() {
  const s = useStore(settings);
  const m = modOf(s, DEFAULT_SETTINGS, updateSettings);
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
        <PrefRow label="Your files" keywords="user files folder" mod={m("userFilesDir", "~/Documents/TurboSpice")}>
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
        <PrefRow label="LTspice library" tip="An installed LTspice lib folder (with sym and cmp)" keywords="ltspice lib path">
          <input
            className="ts-input mono path"
            placeholder="None"
            value={libDraft}
            aria-label="LTspice library folder"
            onChange={(e) => setLibDraft(e.target.value)}
            onBlur={() => updateSettings({ ltspiceLib: libDraft.trim() })}
            onKeyDown={(e) => e.key === "Enter" && updateSettings({ ltspiceLib: libDraft.trim() })}
          />
          {others.length > 0 && (
            <PrefSelect<string>
              label="Detected LTspice libraries"
              width={90}
              className="pf-select-narrow"
              value=""
              options={[{ value: "", label: "Found…" }, ...others.map((f) => ({ value: f, label: f }))]}
              onChange={(v) => v && pickLib(v)}
            />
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
      <PrefGroup title="Search order">
        <PrefRow label="Symbol folders" keywords="symbols library path" mod={m(["symbolPaths", "disabledSymbolPaths"], "none")}>
          <FolderList
            title="Symbol folders"
            paths={s.symbolPaths}
            disabled={s.disabledSymbolPaths}
            onChange={(symbolPaths) => updateSettings({ symbolPaths, disabledSymbolPaths: s.disabledSymbolPaths.filter((p) => symbolPaths.includes(p)) })}
            onToggle={(p, on) => updateSettings({ disabledSymbolPaths: on ? s.disabledSymbolPaths.filter((x) => x !== p) : [...s.disabledSymbolPaths, p], symbolPaths: [...s.symbolPaths] })}
          />
        </PrefRow>
        <PrefRow label="Library folders" tip=".include and .lib files without a full path" keywords="include lib models path" mod={m("libraryPaths", "none")}>
          <FolderList title="Library folders" paths={s.libraryPaths} onChange={(libraryPaths) => updateSettings({ libraryPaths })} />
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
  icon: SettingsIcon,
  order: 10,
  keywords: "privacy analytics telemetry usage data theme dark light appearance symbol style american european ansi iec zigzag resistor ribbon toolbar status bar tabs diagnostics icon size netlist editor font tab wrap",
  searchText: ["Theme", "Resistor symbol", "American (ANSI)", "European (IEC)", "Ribbon", "Ribbon icons", "Toolbar", "Status bar", "Document tabs", "Check while editing", "Font size", "Tab width", "Wrap long lines", "Share anonymous usage data"],
  render: () => <GeneralPane />,
  reset: () => {
    resetSettings(["theme", "uiMode", "showToolbar", "showStatusBar", "showTabs", "liveDiagnostics", "iconSize", "netlistFontSize", "netlistTabWidth", "netlistWrap"]);
    setSymbolStyle("ansi");
    analyticsPrefs.reset();
  },
});
registerSettingsPane({
  id: "simulator",
  title: "Simulator",
  icon: Zap,
  order: 20,
  keywords: "engine integration method trapezoidal gear tolerances reltol abstol vntol chgtol trtol gmin threads save defaults currents compress ascii raw folder noopiter gminsteps srcsteps operation save before run delete raw close",
  searchText: ["Integration method", "Tolerances", "Threads", "Direct Newton", "Gmin stepping", "Source stepping", "Device currents", "Subcircuit node voltages", "Subcircuit device currents", "Compress transient data", "ASCII .raw files", "Results folder", "Save all files before a run", "Delete .raw files"],
  render: () => <SimulatorPane />,
  footer: () => <SimOptionsLine />,
  reset: () => {
    resetSimSettings();
    resetSettings(["saveBeforeRun", "deleteRawOnClose"]);
  },
});
registerSettingsPane({
  id: "drafting",
  title: "Drafting",
  icon: PenLine,
  order: 30,
  keywords: "font text size bold pen thickness schematic drafting options ortho orthogonal wires stretch pin shorts auto scroll wheel zoom right-click drag cursor crosshair undo repeat sticky tools escape",
  searchText: ["Repeat tools after use", "Orthogonal wires", "Orthogonal stretch", "Cut angled wires in Stretch", "Allow direct pin shorts", "Right-click on a part", "Drag on empty space", "Cursor", "Reverse wheel zoom", "Auto-scroll at the edge", "Undo levels", "Font", "Text size", "Bold text", "Pen thickness"],
  render: () => (
    <div className="pf">
      <SchematicDraftingPane />
      <DraftingPane />
    </div>
  ),
  reset: () => {
    resetDraftingPrefs();
    resetSettings(["repeatTools"]);
    const d = DEFAULT_RENDER_SETTINGS;
    updateRenderSettings({ font: d.font, penThickness: d.penThickness });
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
  rows: () => <ColorRows />,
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
  id: "keyboard",
  title: "Keyboard",
  icon: Keyboard,
  order: 90,
  keywords: "shortcuts keys bindings profile classic preset hotkeys mouse kicad eeschema ltspice turbospice conflicts cheat sheet import export",
  searchText: ["Keyboard profile", "TurboSpice", "LTspice 26", "LTspice classic (XVII/IV)", "KiCad (eeschema)", "Record key", "Cheat sheet", "Mouse and fixed keys"],
  render: () => <KeyboardPane />,
  rows: () => <KeyboardRows />,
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
