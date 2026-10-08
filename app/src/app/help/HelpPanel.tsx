/**
 * F1 help: a non-modal panel on the right with our own topics, opened at the
 * topic for what has focus (the directive under the netlist cursor or
 * selected on the schematic, the open dialog, else the active editor).
 * Also the floating keyboard cheat sheet (Help > Keyboard Cheat Sheet).
 */
import { BookOpen, Keyboard, Pencil, Printer, Search, X } from "lucide-react";
import { useMemo, useState, type JSX } from "react";
import { effectiveBindings, formatKey } from "../../commands/keymap";
import { CONTEXT_LABELS, describe, getCommand, type Context } from "../../commands/registry";
import { NetlistController } from "../../netlist";
import { SchematicController } from "../../schematic";
import { settings } from "../../settings/settings";
import { Store, useEmitter, useStore } from "../../util/store";
import { workspace } from "../../workspace/workspace";
import { runDeduped } from "../keyboard";
import { backstageOpen } from "../ribbon/Backstage";
import { ColorIcon } from "../ribbon/Ribbon";
import { openSettings } from "../settingsDialogs";
import { openPrintableCheatSheet } from "./cheatSheetPrint";
import { cheatSheetOpen } from "./cheatSheetState";
import { findTopic, helpTopics, searchTopics, topicForDialog, topicForDirective, type HelpTopic } from "./topics";
import { platformText } from "../../commands/platformText";

export const helpState = new Store<{ open: boolean; topic: string }>({ open: false, topic: "start" });
export { cheatSheetOpen };

/** The topic for whatever has focus right now. */
export function contextTopic(): HelpTopic {
  const dialogs = document.querySelectorAll(".ts-dialog[aria-label]");
  const title = dialogs[dialogs.length - 1]?.getAttribute("aria-label");
  if (title) {
    const t = topicForDialog(title);
    if (t) return t;
  }
  const doc = workspace.activeDoc();
  if (doc instanceof NetlistController) {
    const st = doc.view.state;
    const line = st.doc.lineAt(st.selection.main.head).text;
    return topicForDirective(line) ?? findTopic("directives")!;
  }
  if (doc instanceof SchematicController) {
    const sel = doc.editor.selection();
    if (sel?.kind === "text") {
      const t = doc.schematic.texts.find((x) => x.id === sel.id);
      const topic = t && topicForDirective(t.text);
      if (topic) return topic;
      return findTopic("directives")!;
    }
    if (doc.kind === "symbol") return findTopic("parts")!;
    return findTopic("editing")!;
  }
  if (doc?.context === "waveform") return findTopic("waveforms")!;
  return findTopic("start")!;
}

/** F1: open help at the focused topic (or close it if it's already showing that). */
export function openHelp(topic?: string): void {
  const id = topic ?? contextTopic().id;
  const s = helpState.get();
  if (s.open && s.topic === id && !topic) helpState.set({ ...s, open: false });
  else helpState.set({ open: true, topic: id });
}

function Body({ topic }: { topic: HelpTopic }) {
  const out: JSX.Element[] = [];
  let list: string[] = [];
  const flush = () => {
    if (list.length)
      out.push(
        <ul key={`l${out.length}`}>
          {list.map((l, i) => (
            <li key={i}>{l}</li>
          ))}
        </ul>,
      );
    list = [];
  };
  topic.body.forEach((raw, i) => {
    const p = raw.startsWith("`") ? raw : platformText(raw);
    if (p.startsWith("- ")) return void list.push(p.slice(2));
    flush();
    if (p.startsWith("`") && p.endsWith("`")) out.push(<pre key={i}>{p.slice(1, -1)}</pre>);
    else out.push(<p key={i}>{p}</p>);
  });
  flush();
  return <>{out}</>;
}

export function HelpPanel(): JSX.Element | null {
  const s = useStore(helpState);
  const [q, setQ] = useState("");
  const topic = findTopic(s.topic) ?? helpTopics()[0];
  const list = useMemo(() => searchTopics(q), [q]);
  if (!s.open) return null;
  const groups = [...new Set(list.map((t) => t.group))];
  return (
    <aside className="ts-help" role="complementary" aria-label="Help">
      <div className="ts-help-head">
        <BookOpen size={15} />
        <b>Help</b>
        <span className="grow" />
        <button className="ts-icon-btn" aria-label="Close help" onClick={() => helpState.set({ ...s, open: false })}>
          <X size={14} />
        </button>
      </div>
      <div className="ts-help-search">
        <Search size={13} />
        <input className="ts-input" placeholder="Search help…" value={q} onChange={(e) => setQ(e.target.value)} aria-label="Search help" />
      </div>
      <div className="ts-help-cols">
        <nav className="ts-help-nav">
          {groups.map((g) => (
            <div key={g}>
              <div className="ts-help-group">{g}</div>
              {list
                .filter((t) => t.group === g)
                .map((t) => (
                  <button key={t.id} className={t.id === topic.id ? "active" : ""} onClick={() => helpState.set({ open: true, topic: t.id })}>
                    {t.title}
                  </button>
                ))}
            </div>
          ))}
        </nav>
        <article className="ts-help-body" data-topic={topic.id}>
          <h2>{topic.title}</h2>
          <Body topic={topic} />
          {topic.commands?.length ? (
            <div className="ts-help-cmds">
              {topic.commands
                .filter((c) => getCommand(c))
                .map((c) => (
                  <button key={c} className="ts-btn" onClick={() => runDeduped(c)} title={describe(c)}>
                    <ColorIcon icon={getCommand(c)?.icon} command={c} size={14} /> {getCommand(c)!.title.replace(/…$/, "")}
                  </button>
                ))}
            </div>
          ) : null}
        </article>
      </div>
    </aside>
  );
}

/** Keys of one editor context (and the global ones), grouped by command category. */
export function cheatSheetRows(ctx: Context): { category: string; rows: { command: string; title: string; keys: string[] }[] }[] {
  const s = settings.get();
  const bindings = effectiveBindings(s.keymapPreset, s.keyOverrides).filter((b) => b.keys.length && (b.context === ctx || b.context === "global"));
  const byCat = new Map<string, { command: string; title: string; keys: string[] }[]>();
  for (const b of bindings) {
    const cmd = getCommand(b.command);
    if (!cmd || cmd.hidden) continue;
    const cat = cmd.category;
    if (!byCat.has(cat)) byCat.set(cat, []);
    const rows = byCat.get(cat)!;
    if (!rows.some((r) => r.command === b.command)) rows.push({ command: b.command, title: cmd.title.replace(/…$/, ""), keys: b.keys });
  }
  return [...byCat.entries()].map(([category, rows]) => ({ category, rows }));
}

export function CheatSheet(): JSX.Element | null {
  const open = useStore(cheatSheetOpen);
  // The File backstage covers the window: the sheet steps aside until it closes (G-07).
  const backstage = useStore(backstageOpen);
  useEmitter(workspace.changed);
  useStore(settings);
  if (!open || backstage) return null;
  const ctx: Context = workspace.activeDoc()?.context ?? "global";
  const groups = cheatSheetRows(ctx);
  return (
    <div className="ts-cheat" role="dialog" aria-label="Keyboard cheat sheet">
      <div className="ts-help-head">
        <Keyboard size={15} />
        <b>Keys · {CONTEXT_LABELS[ctx]}</b>
        <span className="grow" />
        <button className="ts-link" onClick={() => void openSettings("keyboard")}>
          <Pencil size={12} /> Edit…
        </button>
        <button className="ts-link" data-action="cheat-print" onClick={() => void openPrintableCheatSheet()}>
          <Printer size={12} /> Print…
        </button>
        <button className="ts-icon-btn" aria-label="Close cheat sheet" title="Close (Esc)" onClick={() => cheatSheetOpen.set(false)}>
          <X size={14} />
        </button>
      </div>
      <div className="ts-cheat-body">
        {groups.map((g) => (
          <section key={g.category}>
            <h4>{g.category}</h4>
            {g.rows.map((r) => (
              <div key={r.command} className="ts-cheat-row" data-command={r.command}>
                <span>{r.title}</span>
                <span>
                  {r.keys.map((k) => (
                    <kbd key={k}>{formatKey(k)}</kbd>
                  ))}
                </span>
              </div>
            ))}
          </section>
        ))}
      </div>
    </div>
  );
}
