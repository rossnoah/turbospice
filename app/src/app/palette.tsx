import { CornerDownLeft, FileClock, Search } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { basename } from "../bridge";
import { formatKey, keysFor } from "../commands/keymap";
import { allCommands, CONTEXT_LABELS, describe, isEnabled } from "../commands/registry";
import { ColorIcon } from "./ribbon/Ribbon";
import { settings } from "../settings/settings";
import { Store, useStore } from "../util/store";
import { workspace } from "../workspace/workspace";

export const paletteOpen = new Store(false);

interface Item {
  key: string;
  title: string;
  subtitle: string;
  /** What the command does (second line). */
  description?: string;
  /** Command id, for its colour icon. */
  command?: string;
  hint: string;
  icon?: React.ComponentType<{ size?: number }>;
  enabled: boolean;
  run: () => void;
}

/** Subsequence fuzzy score; higher is better, -1 = no match. */
export function fuzzyScore(query: string, text: string): number {
  if (!query) return 0;
  const q = query.toLowerCase();
  const t = text.toLowerCase();
  const idx = t.indexOf(q);
  if (idx >= 0) return 1000 - idx * 2 - (t.length - q.length) * 0.1 + (idx === 0 || t[idx - 1] === " " ? 50 : 0);
  let ti = 0;
  let score = 0;
  let streak = 0;
  for (const ch of q) {
    const found = t.indexOf(ch, ti);
    if (found < 0) return -1;
    streak = found === ti ? streak + 1 : 0;
    score += 10 + streak * 5 - (found - ti);
    if (found === 0 || t[found - 1] === " " || t[found - 1] === ".") score += 15;
    ti = found + 1;
  }
  return score;
}

export function CommandPalette({ onRun }: { onRun: (id: string) => void }) {
  const open = useStore(paletteOpen);
  if (!open) return null;
  return <PaletteBody onRun={onRun} />;
}

function PaletteBody({ onRun }: { onRun: (id: string) => void }) {
  const [q, setQ] = useState("");
  const [sel, setSel] = useState(0);
  const listRef = useRef<HTMLDivElement>(null);
  const ctx = workspace.activeDoc()?.context ?? "global";
  const recent = settings.get().recentFiles;

  const items = useMemo<Item[]>(() => {
    const visible = workspace.visibleContexts();
    const cmds: Item[] = allCommands()
      // Commands of every visible editor (each acts on its own document).
      .filter((c) => !c.hidden && (c.context === "global" || c.context === ctx || visible.includes(c.context)))
      .map((c) => ({
        key: c.id,
        title: c.title,
        subtitle: c.category + (c.context !== "global" ? ` · ${CONTEXT_LABELS[c.context]}` : ""),
        description: describe(c.id),
        command: c.id,
        hint: keysFor(c.id, c.context === "global" ? ctx : c.context)
          .map((k) => formatKey(k))
          .join("  "),
        icon: c.icon,
        enabled: isEnabled(c.id),
        run: () => onRun(c.id),
      }));
    const files: Item[] = recent.map((p) => ({
      key: `recent:${p}`,
      title: `Open Recent: ${basename(p)}`,
      subtitle: p,
      hint: "",
      icon: FileClock,
      enabled: true,
      run: () => window.dispatchEvent(new CustomEvent("tspice:open", { detail: p })),
    }));
    const all = [...cmds, ...files];
    if (!q.trim()) return all.filter((i) => i.enabled).sort((a, b) => a.subtitle.localeCompare(b.subtitle) || a.title.localeCompare(b.title));
    return all
      .map((i) => ({ i, s: Math.max(fuzzyScore(q, i.title), fuzzyScore(q, `${i.subtitle} ${i.title}`) - 20, i.description && i.description.toLowerCase().includes(q.toLowerCase()) ? 1 : -1) }))
      .filter((x) => x.s >= 0)
      .sort((a, b) => Number(b.i.enabled) - Number(a.i.enabled) || b.s - a.s)
      .map((x) => x.i);
  }, [q, ctx, recent, onRun]);

  useEffect(() => setSel(0), [q]);
  useEffect(() => {
    listRef.current?.querySelector(`[data-idx="${sel}"]`)?.scrollIntoView({ block: "nearest" });
  }, [sel]);

  const close = () => paletteOpen.set(false);
  const exec = (i: Item | undefined) => {
    if (!i || !i.enabled) return;
    close();
    setTimeout(i.run, 0);
  };

  return (
    <div className="ts-palette-backdrop" onMouseDown={close}>
      <div className="ts-palette" onMouseDown={(e) => e.stopPropagation()}>
        <div className="ts-palette-input">
          <Search size={16} />
          <input
            autoFocus
            placeholder="Type a command or file name…"
            value={q}
            onChange={(e) => setQ(e.target.value)}
            onKeyDown={(e) => {
              e.stopPropagation();
              if (e.key === "Escape") close();
              else if (e.key === "ArrowDown") {
                e.preventDefault();
                setSel((s) => Math.min(items.length - 1, s + 1));
              } else if (e.key === "ArrowUp") {
                e.preventDefault();
                setSel((s) => Math.max(0, s - 1));
              } else if (e.key === "Enter") {
                e.preventDefault();
                exec(items[sel]);
              } else if (e.key.toLowerCase() === "k" && (e.metaKey || e.ctrlKey)) {
                e.preventDefault();
                close();
              }
            }}
          />
        </div>
        <div className="ts-palette-list" ref={listRef}>
          {items.length === 0 && <div className="ts-empty">No matching commands</div>}
          {items.slice(0, 200).map((it, idx) => (
            <div
              key={it.key}
              data-idx={idx}
              className={`ts-palette-item${idx === sel ? " sel" : ""}${it.enabled ? "" : " disabled"}`}
              onMouseMove={() => setSel(idx)}
              onClick={() => exec(it)}
            >
              <span className="icon">{it.command ? <ColorIcon icon={it.icon as never} command={it.command} size={16} /> : it.icon ? <it.icon size={15} /> : null}</span>
              <span className="text">
                <span className="title">
                  {it.title} <span className="cat">{it.subtitle}</span>
                </span>
                {it.description && it.description !== it.subtitle && <span className="sub">{it.description}</span>}
              </span>
              {it.hint && <kbd>{it.hint}</kbd>}
              {idx === sel && <CornerDownLeft size={14} className="enter" />}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
