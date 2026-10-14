/**
 * Settings > Keyboard: the profile dropdown, a searchable shortcut editor
 * with per-binding overrides (add/clear/reset on row hover or right-click),
 * conflict detection and resolution, and a "…" menu with Import/Export as
 * JSON and the printable cheat sheet.
 */
import { AlertTriangle, ChevronDown, Download, Eraser, Keyboard, MoreHorizontal, MousePointer2, Plus, Printer, RotateCcw, Search, Upload, X } from "lucide-react";
import { useMemo, useState, type JSX, type MouseEvent as ReactMouseEvent } from "react";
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
  resolveConflict,
  setBinding,
  setProfile,
  takeKeyOff,
  type KeyConflict,
} from "../commands/keymap";
import { parseKeymap, serializeKeymap } from "../commands/keymapFile";
import { PROFILES, profileInfo } from "../commands/presets";
import { allCommands, CONTEXT_LABELS, CONTEXTS, getCommand, type Context } from "../commands/registry";
import { DEFAULT_SETTINGS, settings, updateSettings, type KeymapPresetId } from "../settings/settings";
import { PrefGroup, PrefRow, PrefSelect, rowMatches, usePrefFilter, type PrefMod } from "../settings/prefs";
import { confirmDialog } from "../ui/modal";
import { openContextMenu } from "../ui/contextMenu";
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

/** The keyboard profile dropdown; each profile's description is the item's tooltip. */
export function ProfileSelect({ value, onPick, plain }: { value: KeymapPresetId; onPick: (id: KeymapPresetId) => void; plain?: boolean }): JSX.Element {
  const tip = (id: KeymapPresetId) => {
    const p = profileInfo(id);
    return `${p.blurb}\n${p.sample.map((x) => `${formatKey(x.key)} ${x.label}`).join(" · ")}`;
  };
  const select = (
    <select className={plain ? "ts-keyprofile" : "ts-input ts-keyprofile"} aria-label="Keyboard profile" value={value} title={tip(value)} onChange={(e) => onPick(e.target.value as KeymapPresetId)}>
      {PROFILES.map((p) => (
        <option key={p.id} value={p.id} title={tip(p.id)} data-profile={p.id}>
          {p.label}
        </option>
      ))}
    </select>
  );
  // In Settings: the bevelled select of the other panes.
  return plain ? (
    <span className="pf-select">
      {select}
      <ChevronDown size={12} aria-hidden />
    </span>
  ) : (
    select
  );
}

/** The keyboard profile row of Settings › Keyboard (and its search and Changed rows). */
function ProfileRow({ children }: { children?: JSX.Element }): JSX.Element {
  const s = useStore(settings);
  const def = DEFAULT_SETTINGS.keymapPreset;
  const mod: PrefMod = { changed: s.keymapPreset !== def, reset: () => setProfile(def), def: profileInfo(def).label };
  return (
    <PrefGroup title="Profile">
      <PrefRow label="Keyboard profile" keywords="preset ltspice kicad eeschema classic turbospice" mod={mod}>
        <ProfileSelect plain value={s.keymapPreset} onPick={setProfile} />
        {children}
      </PrefRow>
    </PrefGroup>
  );
}

function ConflictList({ list }: { list: KeyConflict[] }): JSX.Element | null {
  if (!list.length) return null;
  return (
    <div className="ts-conflicts" role="alert" data-testid="key-conflicts">
      <div className="ts-conflicts-head" title="A key bound twice runs only the first command; keep it on one">
        <AlertTriangle size={14} /> {list.length === 1 ? "1 key conflict" : `${list.length} key conflicts`}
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
type KeyFilter = "all" | "custom" | "conflicts";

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
  const [show, setShow] = useState<KeyFilter>("all");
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
      if (show === "custom" && !overridden.has(`${r.context}|${r.command}`)) return false;
      if (show === "conflicts" && !r.keys.some((k) => clashKeys.has(`${r.context}|${r.command}|${k}`))) return false;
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
  }, [bindings, filter, recordedKey, ctxFilter, show, clashKeys]);

  const exportFile = async () => {
    const path = await bridge.saveDialog({ title: "Export Keyboard Shortcuts", filters: KEY_FILTERS, defaultPath: `turbospice-keys-${s.keymapPreset}.json`, export: true });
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
  const moreMenu = (e: ReactMouseEvent<HTMLElement>) => {
    const r = e.currentTarget.getBoundingClientRect();
    openContextMenu(
      { x: r.right - 240, y: r.bottom + 2 },
      [
        { label: "Import…", icon: Upload, run: () => void importFile() },
        { label: "Export…", icon: Download, run: () => void exportFile() },
        { separator: true },
        { label: "Cheat Sheet…", icon: Printer, run: () => void openPrintableCheatSheet() },
      ],
      { label: "Keyboard actions" },
    );
  };
  const rowMenu = (e: ReactMouseEvent, row: Row, custom: boolean) => {
    e.preventDefault();
    openContextMenu({ x: e.clientX, y: e.clientY }, [
      { label: "Add Key…", icon: Plus, run: () => setCapture({ context: row.context, command: row.command }) },
      { label: "Clear Keys", icon: Eraser, disabled: !row.keys.length, run: () => setBinding(row.context, row.command, []) },
      { label: "Reset to Profile", icon: RotateCcw, disabled: !custom, run: () => resetBinding(row.context, row.command) },
    ]);
  };

  return (
    <div className="ts-keypane">
      <ProfileRow>
        <button className="ts-btn ts-keymore" aria-label="More keyboard actions" title="Import, export, cheat sheet" onClick={moreMenu}>
          <MoreHorizontal size={15} />
        </button>
      </ProfileRow>
      <div className="ts-keybody">
      <div className="ts-keytools">
        <div className="ts-keysearch">
          <Search size={13} />
          <input
            className="ts-input"
            placeholder={recording ? "Press a key…" : "Search commands or keys"}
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
          <button className={`ts-icon-btn${recording ? " active" : ""}`} aria-pressed={recording} aria-label="Record key" title="Search by pressing the key" onClick={() => setRecording(!recording)}>
            <Keyboard size={14} />
          </button>
        </div>
        <PrefSelect<Context | "all">
          label="Editor"
          className="ts-keyctx"
          value={ctxFilter}
          onChange={setCtxFilter}
          options={[{ value: "all", label: "All editors" }, ...CONTEXTS.map((c) => ({ value: c, label: CONTEXT_LABELS[c] }))]}
        />
        <PrefSelect<KeyFilter>
          label="Show"
          className="ts-keyshow"
          value={show}
          onChange={setShow}
          options={[
            { value: "all", label: "All commands" },
            { value: "custom", label: `Customized${s.keyOverrides.length ? ` (${s.keyOverrides.length})` : ""}` },
            { value: "conflicts", label: `Conflicts${clashes.length ? ` (${clashes.length})` : ""}` },
          ]}
        />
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
                  <div
                    key={`${row.context}|${row.command}`}
                    className={`ts-keyrow${custom ? " custom" : ""}${isCap ? " capturing" : ""}`}
                    data-command={row.command}
                    data-context={row.context}
                    onContextMenu={(e) => rowMenu(e, row, custom)}
                  >
                    <span className="title" title={custom ? `Customized. Profile: ${profileKeys.map((k) => formatKey(k)).join(", ") || "none"}` : row.category}>
                      {row.title.replace(/…$/, "")}
                    </span>
                    <span className="ts-keyrow-tools">
                      <button className="ts-icon-btn" title="Add a key" aria-label={`Add a key to ${row.title}`} onClick={() => setCapture({ context: row.context, command: row.command })}>
                        <Plus size={13} />
                      </button>
                      {row.keys.length > 0 && (
                        <button className="ts-icon-btn" title="Clear keys" aria-label={`Clear keys of ${row.title}`} onClick={() => setBinding(row.context, row.command, [])}>
                          <Eraser size={13} />
                        </button>
                      )}
                      {custom && (
                        <button className="ts-icon-btn" title="Reset to the profile" aria-label={`Reset keys of ${row.title}`} onClick={() => resetBinding(row.context, row.command)}>
                          <RotateCcw size={13} />
                        </button>
                      )}
                    </span>
                    <span className="keys">
                      {row.keys.map((k) => {
                        const clash = clashKeys.has(`${row.context}|${row.command}|${k}`);
                        return (
                          <span key={k} className={`ts-keychip${clash ? " clash" : ""}`} title={clash ? "Also bound to another command here" : undefined}>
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
                      {isCap && (
                        <input
                          className="ts-input capture"
                          autoFocus
                          readOnly
                          value="Press a key…"
                          title="Esc cancels"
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
                      )}
                    </span>
                  </div>
                );
              })}
            </div>
          );
        })}
        {!rows.length && <div className="ts-keyempty ts-dim">No matches</div>}
        {ctxFilter === "all" && show === "all" && !filter && (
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
    </div>
  );
}

/** Most shortcut rows a search lists (the Keyboard page has them all). */
const SEARCH_ROWS = 30;

/**
 * Settings › Keyboard as plain rows, for search across panes and the Changed
 * view: the profile, then commands with their keys (customized ones in the
 * Changed view).
 */
export function KeyboardRows(): JSX.Element {
  const s = useStore(settings);
  const f = usePrefFilter();
  const bindings = useMemo(() => effectiveBindings(s.keymapPreset, s.keyOverrides), [s.keymapPreset, s.keyOverrides]);
  const base = useMemo(() => presetBindings(s.keymapPreset), [s.keymapPreset]);
  const overridden = new Set(s.keyOverrides.map((o) => `${o.context}|${o.command}`));
  const rows: (Row & { custom: boolean; text: string[] })[] = [];
  for (const b of bindings) {
    const c = getCommand(b.command);
    if (!c || c.hidden) continue;
    const custom = overridden.has(`${b.context}|${b.command}`);
    const text = [c.title, c.category, CONTEXT_LABELS[b.context], b.keys.map((k) => formatKey(k)).join(" ")];
    if (rowMatches(f, "Shortcuts", text, custom)) rows.push({ context: b.context, command: b.command, title: c.title, category: c.category, keys: b.keys, custom, text });
  }
  const shown = f && !f.changedOnly ? rows.slice(0, SEARCH_ROWS) : rows;
  return (
    <>
      <ProfileRow />
      <PrefGroup title="Shortcuts">
        {shown.map((r) => {
          const profileKeys = base.find((b) => b.context === r.context && b.command === r.command)?.keys ?? [];
          return (
            <PrefRow
              key={`${r.context}|${r.command}`}
              label={r.title.replace(/…$/, "")}
              tip={`${r.category} · ${CONTEXT_LABELS[r.context]}`}
              keywords={r.text.join(" ")}
              mod={{ changed: r.custom, reset: () => resetBinding(r.context, r.command), def: profileKeys.map((k) => formatKey(k)).join(", ") || "none" }}
            >
              <span className="pf-keys">{r.keys.length ? r.keys.map((k) => <kbd key={k}>{formatKey(k)}</kbd>) : <span className="pf-none">None</span>}</span>
              <span className="pf-none">{CONTEXT_LABELS[r.context]}</span>
            </PrefRow>
          );
        })}
        {shown.length < rows.length && <div className="pf-more">{rows.length - shown.length} more on the Keyboard page</div>}
      </PrefGroup>
    </>
  );
}
