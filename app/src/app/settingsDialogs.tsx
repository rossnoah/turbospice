import { FolderOpen, Keyboard, Monitor, Moon, Palette, PenLine, Plus, RotateCcw, Sun, Trash2, Wrench, Zap } from "lucide-react";
import { ColorsPane, DraftingPane } from "../schematic/colorsPane";
import { useEffect, useMemo, useState } from "react";
import { bridge } from "../bridge";
import { conflicts, effectiveBindings, eventToKey, formatKey, resetBindings, setBinding } from "../commands/keymap";
import { allCommands, CONTEXT_LABELS, CONTEXTS, getCommand, type Context } from "../commands/registry";
import { settings, updateSettings, type KeymapPresetId, type ThemePref } from "../settings/settings";
import { Dialog, openModal } from "../ui/modal";
import { useStore } from "../util/store";
import { SimulationPane } from "./simulationPane";

export type SettingsTab = "general" | "simulator" | "library" | "keyboard" | "colors" | "drafting";

export function openSettings(tab: SettingsTab = "general"): Promise<void> {
  return openModal<void>((close) => <SettingsDialog initial={tab} onClose={() => close()} />);
}

function SettingsDialog({ initial, onClose }: { initial: SettingsTab; onClose: () => void }) {
  const [tab, setTab] = useState<SettingsTab>(initial);
  const tabs: { id: SettingsTab; label: string; icon: typeof Wrench }[] = [
    { id: "general", label: "General", icon: Wrench },
    { id: "simulator", label: "Simulator", icon: Zap },
    { id: "library", label: "Symbol library", icon: FolderOpen },
    { id: "keyboard", label: "Keyboard", icon: Keyboard },
    { id: "colors", label: "Colors", icon: Palette },
    { id: "drafting", label: "Drafting", icon: PenLine },
  ];
  return (
    <Dialog title="Settings" onClose={onClose} width={860}>
      <div className="ts-settings">
        <nav className="ts-settings-nav">
          {tabs.map((t) => (
            <button key={t.id} className={tab === t.id ? "active" : ""} onClick={() => setTab(t.id)}>
              <t.icon size={15} />
              {t.label}
            </button>
          ))}
        </nav>
        <div className="ts-settings-body">
          {tab === "general" && <GeneralTab />}
          {tab === "simulator" && <SimulatorTab />}
          {tab === "library" && <LibraryTab />}
          {tab === "keyboard" && <KeyboardTab />}
          {tab === "colors" && <ColorsPane />}
          {tab === "drafting" && <DraftingPane />}
        </div>
      </div>
    </Dialog>
  );
}

function GeneralTab() {
  const s = useStore(settings);
  const themes: { id: ThemePref; label: string; icon: typeof Sun }[] = [
    { id: "dark", label: "Dark", icon: Moon },
    { id: "light", label: "Light", icon: Sun },
    { id: "system", label: "System", icon: Monitor },
  ];
  return (
    <>
      <h3>Appearance</h3>
      <div className="ts-segmented">
        {themes.map((t) => (
          <button key={t.id} className={s.theme === t.id ? "active" : ""} onClick={() => updateSettings({ theme: t.id })}>
            <t.icon size={14} /> {t.label}
          </button>
        ))}
      </div>
      <h3>Layout</h3>
      <label className="ts-check">
        <input type="checkbox" checked={s.showToolbar} onChange={(e) => updateSettings({ showToolbar: e.target.checked })} />
        Show toolbar
      </label>
      <label className="ts-check">
        <input type="checkbox" checked={s.showStatusBar} onChange={(e) => updateSettings({ showStatusBar: e.target.checked })} />
        Show status bar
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

function SimulatorTab() {
  const s = useStore(settings);
  const [dev, setDev] = useState<string | null>(null);
  useEffect(() => {
    bridge
      .defaultPaths()
      .then((d) => setDev(d.dev_simulator))
      .catch(() => setDev(null));
  }, []);
  const [advanced, setAdvanced] = useState(!!s.simulator.useExternal);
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

function LibraryTab() {
  const s = useStore(settings);
  const [found, setFound] = useState<string[]>([]);
  const [libDraft, setLibDraft] = useState(s.ltspiceLib);
  useEffect(() => {
    bridge
      .defaultPaths()
      .then((d) => setFound(d.lib_roots))
      .catch(() => setFound([]));
  }, []);
  const set = (paths: string[]) => updateSettings({ symbolPaths: paths });
  return (
    <>
      <h3>LTspice library</h3>
      <p className="ts-hint">
        An installed LTspice library folder (the one containing <code>sym</code> and <code>cmp</code>). Its symbols are
        searched after your own folders, and its component lists feed the part pickers. Files are read in place.
      </p>
      <div className="ts-row">
        <input
          className="ts-input mono"
          placeholder="/path/to/LTspice/lib"
          value={libDraft}
          aria-label="LTspice library folder"
          onChange={(e) => setLibDraft(e.target.value)}
          onBlur={() => updateSettings({ ltspiceLib: libDraft.trim() })}
          onKeyDown={(e) => {
            if (e.key === "Enter") updateSettings({ ltspiceLib: libDraft.trim() });
          }}
        />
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
      <h3>Symbol search paths</h3>
      <p className="ts-hint">
        Symbols (<code>.asy</code>) are looked up in the schematic&apos;s folder first, then in these folders and their
        subfolders, then TurboSpice&apos;s own basic symbols, then the LTspice library.
      </p>
      <div className="ts-pathlist">
        {s.symbolPaths.length === 0 && <div className="ts-empty">No extra folders.</div>}
        {s.symbolPaths.map((p, i) => (
          <div key={p} className="ts-pathrow">
            <code>{p}</code>
            <button className="ts-icon-btn" title="Remove" onClick={() => set(s.symbolPaths.filter((_, j) => j !== i))}>
              <Trash2 size={14} />
            </button>
          </div>
        ))}
      </div>
      <div className="ts-row">
        <AddPath onAdd={(p) => set([...s.symbolPaths.filter((x) => x !== p), p])} />
      </div>
    </>
  );
}

function AddPath({ onAdd }: { onAdd: (p: string) => void }) {
  const [v, setV] = useState("");
  return (
    <>
      <input className="ts-input mono" placeholder="/path/to/lib/sym" value={v} onChange={(e) => setV(e.target.value)} />
      <button
        className="ts-btn"
        disabled={!v.trim()}
        onClick={() => {
          onAdd(v.trim());
          setV("");
        }}
      >
        <Plus size={14} /> Add folder
      </button>
    </>
  );
}

function KeyboardTab() {
  const s = useStore(settings);
  const [filter, setFilter] = useState("");
  const [capture, setCapture] = useState<{ context: Context; command: string } | null>(null);
  const bindings = effectiveBindings(s.keymapPreset, s.keyOverrides);
  const overridden = new Set(s.keyOverrides.map((o) => `${o.context}|${o.command}`));
  const rows = useMemo(() => {
    const list: { context: Context; command: string; title: string; keys: string[] }[] = [];
    const seen = new Set<string>();
    for (const b of bindings) {
      seen.add(`${b.context}|${b.command}`);
      list.push({ context: b.context, command: b.command, title: getCommand(b.command)?.title ?? b.command, keys: b.keys });
    }
    for (const c of allCommands()) {
      if (c.hidden || seen.has(`${c.context}|${c.id}`)) continue;
      if (bindings.some((b) => b.command === c.id)) continue;
      list.push({ context: c.context, command: c.id, title: c.title, keys: [] });
    }
    const f = filter.toLowerCase();
    return list.filter((r) => !f || r.title.toLowerCase().includes(f) || r.keys.some((k) => k.toLowerCase().includes(f)) || r.command.includes(f));
  }, [bindings, filter]);

  return (
    <>
      <div className="ts-row spread">
        <div className="ts-segmented">
          {(["default", "classic"] as KeymapPresetId[]).map((p) => (
            <button key={p} className={s.keymapPreset === p ? "active" : ""} onClick={() => updateSettings({ keymapPreset: p })}>
              {p === "default" ? "LTspice 26 defaults" : "LTspice classic"}
            </button>
          ))}
        </div>
        <button className="ts-btn" onClick={resetBindings} disabled={s.keyOverrides.length === 0}>
          <RotateCcw size={14} /> Reset custom keys
        </button>
      </div>
      <input className="ts-input" placeholder="Filter commands or keys…" value={filter} onChange={(e) => setFilter(e.target.value)} />
      <div className="ts-keytable">
        {CONTEXTS.map((ctx) => {
          const r = rows.filter((x) => x.context === ctx);
          if (r.length === 0) return null;
          return (
            <div key={ctx}>
              <div className="ts-keytable-head">{CONTEXT_LABELS[ctx]}</div>
              {r.map((row) => {
                const isCap = capture?.context === row.context && capture.command === row.command;
                return (
                  <div key={`${row.context}|${row.command}`} className="ts-keyrow">
                    <span className="title">
                      {row.title}
                      {overridden.has(`${row.context}|${row.command}`) && <span className="ts-badge">custom</span>}
                    </span>
                    <span className="keys">
                      {isCap ? (
                        <input
                          className="ts-input capture"
                          autoFocus
                          readOnly
                          value="Press keys… (Esc cancels, Backspace clears)"
                          onBlur={() => setCapture(null)}
                          onKeyDown={(e) => {
                            e.preventDefault();
                            e.stopPropagation();
                            if (e.key === "Escape") return setCapture(null);
                            const k = eventToKey(e.nativeEvent);
                            if (!k) return;
                            if (k === "Backspace") setBinding(row.context, row.command, []);
                            else {
                              const clash = conflicts(row.context, k, row.command);
                              for (const c of clash) {
                                const b = bindings.find((x) => x.command === c && x.keys.includes(k));
                                if (b) setBinding(b.context, b.command, b.keys.filter((x) => x !== k));
                              }
                              setBinding(row.context, row.command, [k]);
                            }
                            setCapture(null);
                          }}
                        />
                      ) : (
                        <button className="ts-keybtn" onClick={() => setCapture({ context: row.context, command: row.command })}>
                          {row.keys.length ? row.keys.map((k) => <kbd key={k}>{formatKey(k)}</kbd>) : <span className="ts-dim">unbound</span>}
                        </button>
                      )}
                    </span>
                  </div>
                );
              })}
            </div>
          );
        })}
      </div>
    </>
  );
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
            Press <kbd>{formatKey("Ctrl+K")}</kbd> for the command palette. Keyboard presets and paths live in Settings.
          </p>
        </div>
      </div>
    </Dialog>
  ));
}
