/**
 * In-window menu bar, used when running in a plain browser (dev mode). The
 * desktop app uses native menus built from the same spec (nativeMenu.ts).
 */
import { Check, ChevronRight } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { basename } from "../bridge";
import { formatKey, keysFor } from "../commands/keymap";
import { getCommand, isEnabled, type Context } from "../commands/registry";
import { settings, updateSettings } from "../settings/settings";
import { useEmitter } from "../util/store";
import { workspace } from "../workspace/workspace";
import { openPath } from "./documents";
import { runDeduped } from "./keyboard";
import { menuFor, type MenuItemSpec } from "./menuSpec";

function Items({ items, ctx, close }: { items: MenuItemSpec[]; ctx: Context; close: () => void }) {
  return (
    <>
      {items.map((it, i) => {
        if ("separator" in it) return <div key={i} className="ts-menu-sep" />;
        if ("native" in it) {
          const labels = { cut: "Cut", copy: "Copy", paste: "Paste", selectAll: "Select All" };
          const cmd = { cut: "cut", copy: "copy", paste: "paste", selectAll: "selectAll" }[it.native];
          return (
            <button key={i} className="ts-menu-item" onClick={() => (close(), document.execCommand(cmd))}>
              <span className="check" />
              <span className="label">{labels[it.native]}</span>
            </button>
          );
        }
        if ("recent" in it) {
          const recent = settings.get().recentFiles;
          return (
            <div key={i} className="ts-menu-sub">
              <div className="ts-menu-item">
                <span className="check" />
                <span className="label">Open Recent</span>
                <ChevronRight size={13} />
              </div>
              <div className="ts-menu-dropdown nested">
                {recent.map((p) => (
                  <button key={p} className="ts-menu-item" onClick={() => (close(), void openPath(p))} title={p}>
                    <span className="check" />
                    <span className="label">{basename(p)}</span>
                  </button>
                ))}
                {recent.length > 0 && <div className="ts-menu-sep" />}
                <button className="ts-menu-item" disabled={!recent.length} onClick={() => (close(), updateSettings({ recentFiles: [] }))}>
                  <span className="check" />
                  <span className="label">Clear Recent</span>
                </button>
              </div>
            </div>
          );
        }
        if ("submenu" in it) {
          return (
            <div key={i} className="ts-menu-sub">
              <div className="ts-menu-item">
                <span className="check" />
                <span className="label">{it.submenu}</span>
                <ChevronRight size={13} />
              </div>
              <div className="ts-menu-dropdown nested">
                <Items items={it.items} ctx={ctx} close={close} />
              </div>
            </div>
          );
        }
        const cmd = getCommand(it.command);
        const key = cmd ? keysFor(cmd.id, ctx)[0] : undefined;
        return (
          <button
            key={i}
            className="ts-menu-item"
            disabled={!cmd || !isEnabled(cmd.id)}
            onClick={() => {
              close();
              if (cmd) runDeduped(cmd.id);
            }}
          >
            <span className="check">{cmd?.checked?.() ? <Check size={13} /> : null}</span>
            <span className="label">{it.label ?? cmd?.title ?? it.command}</span>
            {key && <span className="key">{formatKey(key)}</span>}
          </button>
        );
      })}
    </>
  );
}

export function MenuBar() {
  useEmitter(workspace.changed);
  const [open, setOpen] = useState<number | null>(null);
  const ref = useRef<HTMLDivElement>(null);
  const ctx = workspace.activeDoc()?.context ?? "global";
  const menus = menuFor(ctx === "global" ? null : ctx);
  useEffect(() => {
    if (open === null) return;
    const onDown = (e: MouseEvent) => {
      if (!ref.current?.contains(e.target as Node)) setOpen(null);
    };
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && setOpen(null);
    window.addEventListener("mousedown", onDown);
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("mousedown", onDown);
      window.removeEventListener("keydown", onKey);
    };
  }, [open]);
  return (
    <div className="ts-menubar" ref={ref}>
      <span className="ts-menubar-brand" />
      {menus.map((m, i) => (
        <div key={m.label} className="ts-menu">
          <button
            className={`ts-menu-title${open === i ? " open" : ""}`}
            onMouseDown={() => setOpen(open === i ? null : i)}
            onMouseEnter={() => open !== null && setOpen(i)}
          >
            {m.label}
          </button>
          {open === i && (
            <div className="ts-menu-dropdown">
              <Items items={m.items} ctx={ctx} close={() => setOpen(null)} />
            </div>
          )}
        </div>
      ))}
    </div>
  );
}
