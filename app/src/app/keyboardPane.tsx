/**
 * Settings > Keyboard: profile picker, a searchable shortcut editor with
 * per-binding overrides, conflict detection and resolution, Import/Export
 * as JSON, and the printable cheat sheet.
 */
import { AlertTriangle, Download, Eraser, Keyboard, MousePointer2, Plus, Printer, RotateCcw, Search, Upload, X } from "lucide-react";
import { useMemo, useState, type JSX } from "react";
import { bridge } from "../bridge";
import {
  conflictingBindings,
  effectiveBindings,
  eventToKey,
  findConflicts,
  formatKey,
  isMac,
  presetBindings,
  reservedChord,
  resetBinding,
  resetBindings,
  resolveConflict,
  setBinding,
  setProfile,
  takeKeyOff,
  type KeyConflict,
} from "../commands/keymap";
import { parseKeymap, serializeKeymap } from "../commands/keymapFile";
import { PROFILES, profileInfo } from "../commands/presets";
import { allCommands, CONTEXT_LABELS, CONTEXTS, getCommand, type Context } from "../commands/registry";
import { settings, updateSettings, type KeymapPresetId } from "../settings/settings";
import { confirmDialog } from "../ui/modal";
import { notify } from "../ui/toast";
import { useStore } from "../util/store";
import { openPrintableCheatSheet } from "./help/cheatSheetPrint";
import "./keyboard.css";
import { platformText } from "../commands/platformText";

/** Gestures and keys that aren't rebindable, listed for discoverability. */
export const FIXED_INPUTS: { input: string; action: string }[] = [
  { input: "Esc / right-click", action: "Leave the current tool (right-click first drops a wire in progress)" },
  { input: "Mouse wheel", action: "Zoom around the cursor" },
  { input: "Drag with the middle button", action: "Pan" },
  { input: "Double-click a part", action: "Edit the part" },
  { input: "Right-click a part / its text", action: "Guided editor / edit that attribute" },
  { input: platformText("Ctrl+right-click a part"), action: "Every attribute of the part" },
  { input: platformText("Shift+Alt+click a text"), action: "Switch between comment and SPICE directive" },
  { input: "Click a wire / part (after a run)", action: "Plot its voltage / current" },
  { input: "Drag from net to net (after a run)", action: "Plot the voltage between them" },
  { input: platformText("Alt+click a part"), action: "Plot its power" },
  { input: platformText("Ctrl+click a trace name"), action: "Average and RMS over the visible range" },
  { input: "Arrow keys (waveform)", action: "Move the active cursor" },
  { input: "F10", action: "Menu bar from the keyboard (browser)" },
];

const KEY_FILTERS = [{ name: "TurboSpice keyboard shortcuts", extensions: ["json"] }];

const titleOf = (id: string) => getCommand(id)?.title.replace(/…$/, "") ?? id;

/** Add `key` to a command, asking about OS-reserved chords and moving the key off other commands. */
export async function assignKey(context: Context, command: string, key: string, current: string[]): Promise<void> {
  const reserved = reservedChord(key);
  if (reserved) {
    const r = await confirmDialog(
      "Key used by the system",
      `${formatKey(key)} is used by ${isMac ? "macOS" : "the system"} for ${reserved}, so TurboSpice may never receive it. Use it anyway?`,
      [
        { key: "cancel", label: "Cancel" },
        { key: "use", label: "Use anyway" },
      ],
      "cancel",
    );
    if (r !== "use") return;
  }
  const clash = conflictingBindings(context, key, command);
  if (clash.length) {
    const names = [...new Set(clash.map((c) => titleOf(c.command)))].join(", ");
    const r = await confirmDialog(
      "Key already in use",
      `${formatKey(key)} is assigned to ${names}. Move it to ${titleOf(command)}, or keep both (the conflict stays listed until you resolve it)?`,
      [
        { key: "cancel", label: "Cancel" },
        { key: "both", label: "Keep both" },
        { key: "move", label: "Move the key", primary: true },
      ],
      "cancel",
    );
    if (r === "cancel") return;
    // Off the exact (context, command) bindings that clash, not the first
    // context that happens to have the command.
    if (r === "move") takeKeyOff(clash, key);
  }
  setBinding(context, command, [...current.filter((k) => k !== key), key]);
}

function ProfilePicker({ value, onPick, compact }: { value: KeymapPresetId; onPick: (id: KeymapPresetId) => void; compact?: boolean }): JSX.Element {
  return (
    <div className={`ts-profiles${compact ? " compact" : ""}`} role="radiogroup" aria-label="Keyboard profile">
      {PROFILES.map((p) => (
        <button key={p.id} role="radio" aria-checked={value === p.id} className={`ts-profile${value === p.id ? " active" : ""}`} data-profile={p.id} onClick={() => onPick(p.id)}>
          <span className="ts-profile-head">
            <span className="ts-profile-dot" />
            <b>{p.label}</b>
            {p.id === "turbospice" && <span className="ts-badge">default</span>}
          </span>
          <span className="ts-profile-blurb">{p.blurb}</span>
          <span className="ts-profile-sample">
            {p.sample.map((x) => (
              <span key={x.label}>
                <kbd>{formatKey(x.key)}</kbd> {x.label}
              </span>
            ))}
          </span>
        </button>
      ))}
    </div>
  );
}

export { ProfilePicker };

function ConflictList({ list }: { list: KeyConflict[] }): JSX.Element | null {
  if (!list.length) return null;
  return (
    <div className="ts-conflicts" role="alert" data-testid="key-conflicts">
      <div className="ts-conflicts-head">
        <AlertTriangle size={14} /> {list.length === 1 ? "1 key conflict" : `${list.length} key conflicts`}: one key runs only the first command listed. Pick the one that keeps it.
      </div>
      {list.map((c) => (
        <div key={`${c.context}|${c.key}`} className="ts-conflict" data-key={c.key} data-context={c.context}>
          <kbd>{formatKey(c.key)}</kbd>
          <span className="ts-dim">{CONTEXT_LABELS[c.context]}</span>
          <span className="grow" />
          {c.bindings.map((b) => (
            <button key={`${b.context}|${b.command}`} className="ts-btn small" data-keep={b.command} onClick={() => resolveConflict(c, b)} title={`Keep ${formatKey(c.key)} on ${titleOf(b.command)} and take it off the others`}>
              Keep {titleOf(b.command)}
            </button>
          ))}
        </div>
      ))}
    </div>
  );
}

type Row = { context: Context; command: string; title: string; category: string; keys: string[] };

export function KeyboardPane(): JSX.Element {
  const s = useStore(settings);
  const [filter, setFilterText] = useState("");
  /** A key found with Record key: rows are filtered by that key alone. */
  const [recordedKey, setRecordedKey] = useState<string | null>(null);
  const setFilter = (t: string) => {
    setFilterText(t);
    setRecordedKey(null);
  };
  const [ctxFilter, setCtxFilter] = useState<Context | "all">("all");
  const [onlyCustom, setOnlyCustom] = useState(false);
  const [onlyConflicts, setOnlyConflicts] = useState(false);
  const [recording, setRecording] = useState(false);
  const [capture, setCapture] = useState<{ context: Context; command: string } | null>(null);
  const bindings = useMemo(() => effectiveBindings(s.keymapPreset, s.keyOverrides), [s.keymapPreset, s.keyOverrides]);
  const base = useMemo(() => presetBindings(s.keymapPreset), [s.keymapPreset]);
  const clashes = useMemo(() => findConflicts(bindings), [bindings]);
  const clashKeys = useMemo(() => {
    const set = new Set<string>();
    for (const c of clashes) for (const b of c.bindings) set.add(`${b.context}|${b.command}|${c.key}`);
    return set;
  }, [clashes]);
  const overridden = new Set(s.keyOverrides.map((o) => `${o.context}|${o.command}`));

  const rows = useMemo(() => {
    const list: Row[] = [];
    const seen = new Set<string>();
    for (const b of bindings) {
      const c = getCommand(b.command);
      if (!c || c.hidden) continue;
      seen.add(`${b.context}|${b.command}`);
      list.push({ context: b.context, command: b.command, title: c.title, category: c.category, keys: b.keys });
    }
    for (const c of allCommands()) {
      if (c.hidden || seen.has(`${c.context}|${c.id}`)) continue;
      if (bindings.some((b) => b.command === c.id && b.keys.length)) continue;
      list.push({ context: c.context, command: c.id, title: c.title, category: c.category, keys: [] });
    }
    const f = filter.trim().toLowerCase();
    return list.filter((r) => {
      if (ctxFilter !== "all" && r.context !== ctxFilter) return false;
      if (onlyCustom && !overridden.has(`${r.context}|${r.command}`)) return false;
      if (onlyConflicts && !r.keys.some((k) => clashKeys.has(`${r.context}|${r.command}|${k}`))) return false;
      if (recordedKey) return r.keys.includes(recordedKey);
      if (!f) return true;
      return (
        r.title.toLowerCase().includes(f) ||
        r.category.toLowerCase().includes(f) ||
        r.command.toLowerCase().includes(f) ||
        r.keys.some((k) => k.toLowerCase() === f || formatKey(k).toLowerCase() === f || (f.length > 1 && (formatKey(k).toLowerCase().includes(f) || k.toLowerCase().includes(f))))
      );
    });
    // overridden is derived from s.keyOverrides, which `bindings` already tracks.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [bindings, filter, recordedKey, ctxFilter, onlyCustom, onlyConflicts, clashKeys]);

  const exportFile = async () => {
    const path = await bridge.saveDialog({ title: "Export Keyboard Shortcuts", filters: KEY_FILTERS, defaultPath: `turbospice-keys-${s.keymapPreset}.json` });
    if (!path) return;
    await bridge.writeFile(path, new TextEncoder().encode(serializeKeymap(s)));
    notify("Keyboard shortcuts exported", "success", 2000);
  };
  const importFile = async () => {
    const p = (await bridge.openDialog({ title: "Import Keyboard Shortcuts", filters: KEY_FILTERS }))?.[0];
    if (!p) return;
    try {
      const k = parseKeymap(new TextDecoder().decode(await bridge.readFile(p)));
      updateSettings({ ...k, keymapChosen: true });
      const n = findConflicts(effectiveBindings(k.keymapPreset, k.keyOverrides)).length;
      notify(`Imported ${profileInfo(k.keymapPreset).label} with ${k.keyOverrides.length} custom key${k.keyOverrides.length === 1 ? "" : "s"}${n ? `; ${n} conflict${n === 1 ? "" : "s"} to resolve` : ""}`, n ? "warn" : "success", 3500);
    } catch (e) {
      notify(`Import failed: ${e instanceof Error ? e.message : String(e)}`, "error");
    }
  };

  return (
    <div className="ts-keypane">
      <ProfilePicker value={s.keymapPreset} onPick={setProfile} />
      <div className="ts-row spread ts-keytools">
        <div className="ts-keysearch">
          <Search size={13} />
          <input
            className="ts-input"
            placeholder={recording ? "Press a key to find what it does…" : "Search commands, categories or keys…"}
            value={recordedKey ? formatKey(recordedKey) : filter}
            data-key={recordedKey ?? undefined}
            aria-label="Search shortcuts"
            readOnly={recording}
            onChange={(e) => setFilter(e.target.value)}
            onKeyDown={(e) => {
              if (!recording) return;
              e.preventDefault();
              e.stopPropagation();
              const k = eventToKey(e.nativeEvent);
              if (k) {
                setFilterText(formatKey(k));
                setRecordedKey(k);
                setRecording(false);
              }
            }}
          />
          {(filter || recordedKey) && (
            <button className="ts-icon-btn" aria-label="Clear search" onClick={() => setFilter("")}>
              <X size={12} />
            </button>
          )}
          <button className={`ts-btn small${recording ? " active" : ""}`} aria-pressed={recording} title="Search by pressing the key itself" onClick={() => setRecording(!recording)}>
            <Keyboard size={13} /> {recording ? "Press a key…" : "Record key"}
          </button>
        </div>
        <select className="ts-input ts-keyctx" aria-label="Editor" value={ctxFilter} onChange={(e) => setCtxFilter(e.target.value as Context | "all")}>
          <option value="all">All editors</option>
          {CONTEXTS.map((c) => (
            <option key={c} value={c}>
              {CONTEXT_LABELS[c]}
            </option>
          ))}
        </select>
        <label className="ts-check">
          <input type="checkbox" checked={onlyCustom} onChange={(e) => setOnlyCustom(e.target.checked)} /> Custom
        </label>
        <label className="ts-check">
          <input type="checkbox" checked={onlyConflicts} onChange={(e) => setOnlyConflicts(e.target.checked)} /> Conflicts
        </label>
      </div>
      <div className="ts-row ts-keyactions">
        <button className="ts-btn small" title="Save the profile and your custom keys to a JSON file" onClick={() => void exportFile()}>
          <Download size={13} /> Export…
        </button>
        <button className="ts-btn small" title="Load a profile and custom keys from a JSON file" onClick={() => void importFile()}>
          <Upload size={13} /> Import…
        </button>
        <button className="ts-btn small" onClick={() => void openPrintableCheatSheet()} title="A one-page cheat sheet of every editor's keys">
          <Printer size={13} /> Cheat sheet…
        </button>
        <span className="grow" />
        <span className="ts-dim">
          {s.keyOverrides.length ? `${s.keyOverrides.length} custom key${s.keyOverrides.length === 1 ? "" : "s"} on top of ${profileInfo(s.keymapPreset).label}` : `${profileInfo(s.keymapPreset).label}, unchanged`}
        </span>
        <button className="ts-btn small" onClick={resetBindings} disabled={s.keyOverrides.length === 0}>
          <RotateCcw size={13} /> Reset custom keys
        </button>
      </div>
      <ConflictList list={clashes} />
      <div className="ts-keytable">
        {CONTEXTS.map((ctx) => {
          const r = rows.filter((x) => x.context === ctx);
          if (r.length === 0) return null;
          return (
            <div key={ctx}>
              <div className="ts-keytable-head">{CONTEXT_LABELS[ctx]}</div>
              {r.map((row) => {
                const isCap = capture?.context === row.context && capture.command === row.command;
                const custom = overridden.has(`${row.context}|${row.command}`);
                const profileKeys = base.find((b) => b.context === row.context && b.command === row.command)?.keys ?? [];
                return (
                  <div key={`${row.context}|${row.command}`} className={`ts-keyrow${custom ? " custom" : ""}`} data-command={row.command} data-context={row.context}>
                    <span className="title">
                      {row.title}
                      <span className="ts-keycat">{row.category}</span>
                      {custom && (
                        <span className="ts-badge" title={`Profile: ${profileKeys.map((k) => formatKey(k)).join(", ") || "unbound"}`}>
                          custom
                        </span>
                      )}
                    </span>
                    <span className="keys">
                      {row.keys.map((k) => {
                        const clash = clashKeys.has(`${row.context}|${row.command}|${k}`);
                        return (
                          <span key={k} className={`ts-keychip${clash ? " clash" : ""}`} title={clash ? "This key is also bound to another command here" : undefined}>
                            <kbd>{formatKey(k)}</kbd>
                            <button
                              className="ts-keychip-x"
                              aria-label={`Remove ${formatKey(k)} from ${row.title}`}
                              onClick={() =>
                                setBinding(
                                  row.context,
                                  row.command,
                                  row.keys.filter((x) => x !== k),
                                )
                              }
                            >
                              <X size={10} />
                            </button>
                          </span>
                        );
                      })}
                      {!row.keys.length && !isCap && <span className="ts-dim">unbound</span>}
                      {isCap ? (
                        <input
                          className="ts-input capture"
                          autoFocus
                          readOnly
                          value="Press a key… (Esc cancels)"
                          onBlur={() => setCapture(null)}
                          onKeyDown={(e) => {
                            e.preventDefault();
                            e.stopPropagation();
                            if (e.key === "Escape") return setCapture(null);
                            const k = eventToKey(e.nativeEvent);
                            if (!k) return;
                            setCapture(null);
                            void assignKey(row.context, row.command, k, row.keys);
                          }}
                        />
                      ) : (
                        <button className="ts-icon-btn" title="Add a key: click, then press it" aria-label={`Add a key to ${row.title}`} onClick={() => setCapture({ context: row.context, command: row.command })}>
                          <Plus size={13} />
                        </button>
                      )}
                      <button className="ts-icon-btn" title="Remove every key of this command" aria-label={`Clear keys of ${row.title}`} disabled={!row.keys.length} onClick={() => setBinding(row.context, row.command, [])}>
                        <Eraser size={13} />
                      </button>
                      <button className="ts-icon-btn" title="Back to the profile's keys" aria-label={`Reset keys of ${row.title}`} disabled={!custom} onClick={() => resetBinding(row.context, row.command)}>
                        <RotateCcw size={13} />
                      </button>
                    </span>
                  </div>
                );
              })}
            </div>
          );
        })}
        {!rows.length && <div className="ts-keyempty ts-dim">No command matches.</div>}
        {ctxFilter === "all" && !onlyCustom && !onlyConflicts && !filter && (
          <div>
            <div className="ts-keytable-head">
              <MousePointer2 size={12} /> Mouse and fixed keys
            </div>
            {FIXED_INPUTS.map((f) => (
              <div key={f.input} className="ts-keyrow fixed">
                <span className="title">{f.action}</span>
                <span className="keys">
                  <kbd>{f.input}</kbd>
                </span>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
