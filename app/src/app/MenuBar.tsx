/**
 * In-window menu bar, used when running in a plain browser (dev mode). The
 * desktop app uses native menus built from the same spec (nativeMenu.ts).
 *
 * Hovering an item puts its description in the status bar. The keyboard
 * works as on Windows: F10 (or a lone Alt press, off macOS) opens the first menu, arrows
 * move, Enter runs, Esc closes. With the ribbon, the bar appears only while
 * it is driven from the keyboard.
 */
import { Check, ChevronRight } from "lucide-react";
import { useEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent } from "react";
import { formatKey, isMac, keysFor } from "../commands/keymap";
import { getCommand, isEnabled, type Context } from "../commands/registry";
import { clearPrompt, menuTarget, promptFor } from "../commands/statusPrompt";
import { clearRecent, orderedRecent, recentLabels } from "../settings/recent";
import { settings } from "../settings/settings";
import { useEmitter, useStore } from "../util/store";
import { openContextMenu } from "../workspace/ContextMenu";
import { workspace } from "../workspace/workspace";
import { openPath } from "./documents";
import { runDeduped } from "./keyboard";
import { contextMenuFor, menuFor, visibleItems, type MenuItemSpec } from "./menuSpec";
import { ColorIcon } from "./ribbon/Ribbon";

const registered = (id: string) => !!getCommand(id);

/** Menu items (dropdowns, submenus and right-click menus share this). */
export function MenuItems({ items, ctx, close }: { items: MenuItemSpec[]; ctx: Context; close: () => void }) {
  useStore(settings);
  return (
    <>
      {visibleItems(items, registered).map((it, i) => {
        if ("separator" in it) return <div key={i} className="ts-menu-sep" role="separator" />;
        if ("native" in it) {
          const labels = { cut: "Cut", copy: "Copy", paste: "Paste", selectAll: "Select All" };
          const cmd = { cut: "cut", copy: "copy", paste: "paste", selectAll: "selectAll" }[it.native];
          return (
            <button key={i} role="menuitem" className="ts-menu-item" onClick={() => (close(), document.execCommand(cmd))}>
              <span className="check" />
              <span className="label">{labels[it.native]}</span>
            </button>
          );
        }
        if ("recent" in it) {
          const recent = orderedRecent();
          const names = recentLabels(recent);
          const pinned = settings.get().pinnedRecent;
          return (
            <div key={i} className="ts-menu-sub">
              <div className="ts-menu-item" role="menuitem" aria-haspopup="menu" tabIndex={-1}>
                <span className="check" />
                <span className="label">Open Recent</span>
                <ChevronRight size={13} />
              </div>
              <div className="ts-menu-dropdown nested" role="menu">
                {recent.map((p) => (
                  <button
                    key={p}
                    role="menuitem"
                    className="ts-menu-item"
                    data-recent={p}
                    onClick={() => (close(), void openPath(p))}
                    onMouseEnter={() => promptFor(null, p)}
                    onMouseLeave={clearPrompt}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      menuTarget.path = p;
                      close();
                      openContextMenu(e.clientX, e.clientY, contextMenuFor("recent"));
                    }}
                    title={p}
                  >
                    <span className="check">{pinned.includes(p) ? "•" : null}</span>
                    <span className="label">{names.get(p)}</span>
                  </button>
                ))}
                {recent.length > 0 && <div className="ts-menu-sep" />}
                <button role="menuitem" className="ts-menu-item" disabled={!recent.length} onClick={() => (close(), clearRecent())}>
                  <span className="check" />
                  <span className="label">Clear Recent</span>
                </button>
              </div>
            </div>
          );
        }
        if ("windowList" in it) {
          const active = workspace.activeDoc()?.id;
          return workspace.allDocs().map((d, j) => (
            <button key={`w${d.id}`} role="menuitemradio" aria-checked={d.id === active} className="ts-menu-item" onClick={() => (close(), workspace.activate(d.id))}>
              <span className="check">{d.id === active ? <Check size={13} /> : null}</span>
              <span className="label">
                {j + 1} {d.title()}
                {d.isDirty() ? " •" : ""}
              </span>
            </button>
          ));
        }
        if ("submenu" in it) {
          return (
            <div key={i} className="ts-menu-sub">
              <div className="ts-menu-item" role="menuitem" aria-haspopup="menu" tabIndex={-1}>
                <span className="check" />
                <span className="label">{it.submenu}</span>
                <ChevronRight size={13} />
              </div>
              <div className="ts-menu-dropdown nested" role="menu">
                <MenuItems items={it.items} ctx={ctx} close={close} />
              </div>
            </div>
          );
        }
        const cmd = getCommand(it.command)!;
        const key = keysFor(cmd.id, ctx)[0];
        const checked = cmd.checked?.();
        return (
          <button
            key={i}
            role={cmd.checked ? "menuitemcheckbox" : "menuitem"}
            aria-checked={cmd.checked ? !!checked : undefined}
            className="ts-menu-item"
            data-command={cmd.id}
            disabled={!isEnabled(cmd.id)}
            onMouseEnter={() => promptFor(cmd.id)}
            onMouseLeave={clearPrompt}
            onFocus={() => promptFor(cmd.id)}
            onClick={() => {
              close();
              clearPrompt();
              runDeduped(cmd.id);
            }}
          >
            <span className="check">{checked ? <Check size={13} /> : <ColorIcon icon={cmd.icon} command={cmd.id} size={14} />}</span>
            <span className="label">{it.label ?? cmd.title}</span>
            {key && <span className="key">{formatKey(key)}</span>}
          </button>
        );
      })}
    </>
  );
}

/** Enabled items of the open dropdown (top level only), for arrow-key moves. */
function menuButtons(root: HTMLElement | null): HTMLElement[] {
  if (!root) return [];
  const dd = root.querySelector<HTMLElement>(".ts-menu > .ts-menu-dropdown");
  if (!dd) return [];
  return [...dd.children].flatMap((el) => {
    if (el instanceof HTMLButtonElement) return el.disabled ? [] : [el];
    if (el.classList.contains("ts-menu-sub")) return [el.firstElementChild as HTMLElement];
    return [];
  });
}

export function MenuBar({ transient = false }: { transient?: boolean }) {
  useEmitter(workspace.changed);
  const [open, setOpen] = useState<number | null>(null);
  const [kbd, setKbd] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  const ctx = workspace.activeDoc()?.context ?? "global";
  const menus = menuFor(ctx === "global" ? null : ctx).filter((m) => visibleItems(m.items, registered).length > 0);
  const close = () => {
    setOpen(null);
    setKbd(false);
    clearPrompt();
  };

  useEffect(() => {
    if (open === null) return;
    const onDown = (e: MouseEvent) => {
      if (!ref.current?.contains(e.target as Node)) close();
    };
    window.addEventListener("mousedown", onDown);
    return () => window.removeEventListener("mousedown", onDown);
  }, [open]);

  // F10, or Alt pressed and released alone, opens the first menu from the keyboard.
  useEffect(() => {
    let altAlone = false;
    const down = (e: KeyboardEvent) => {
      if (e.key === "Alt") altAlone = !e.repeat;
      else altAlone = false;
      if (e.key === "F10" && !e.shiftKey && !e.ctrlKey && !e.metaKey && !e.altKey) {
        e.preventDefault();
        e.stopPropagation();
        setKbd(true);
        setOpen((o) => (o === null ? 0 : null));
      }
    };
    const up = (e: KeyboardEvent) => {
      if (e.key === "Alt" && altAlone && !isMac) {
        altAlone = false;
        e.preventDefault();
        setKbd(true);
        setOpen((o) => (o === null ? 0 : null));
      }
    };
    const blur = () => (altAlone = false);
    window.addEventListener("keydown", down, true);
    window.addEventListener("keyup", up, true);
    window.addEventListener("mousedown", blur, true);
    return () => {
      window.removeEventListener("keydown", down, true);
      window.removeEventListener("keyup", up, true);
      window.removeEventListener("mousedown", blur, true);
    };
  }, []);

  // Keyboard-opened menus focus their first item.
  useEffect(() => {
    if (open !== null && kbd) menuButtons(ref.current)[0]?.focus();
  }, [open, kbd]);

  const onKeyDown = (e: ReactKeyboardEvent) => {
    if (open === null) return;
    const n = menus.length;
    const items = menuButtons(ref.current);
    const at = items.indexOf(document.activeElement as HTMLElement);
    const move = (d: number) => items[(at + d + items.length) % items.length]?.focus();
    switch (e.key) {
      case "Escape":
        close();
        break;
      case "ArrowRight":
        setKbd(true);
        setOpen((open + 1) % n);
        break;
      case "ArrowLeft":
        setKbd(true);
        setOpen((open - 1 + n) % n);
        break;
      case "ArrowDown":
        move(1);
        break;
      case "ArrowUp":
        move(-1);
        break;
      case "Enter":
      case " ":
        if (document.activeElement instanceof HTMLButtonElement) document.activeElement.click();
        break;
      default:
        return;
    }
    e.preventDefault();
    e.stopPropagation();
  };

  if (transient && open === null) return null;
  return (
    <div className={`ts-menubar${transient ? " transient" : ""}`} ref={ref} role="menubar" onKeyDown={onKeyDown}>
      <span className="ts-menubar-brand" />
      {menus.map((m, i) => (
        <div key={m.label} className="ts-menu">
          <button
            role="menuitem"
            aria-haspopup="menu"
            aria-expanded={open === i}
            className={`ts-menu-title${open === i ? " open" : ""}`}
            onMouseDown={() => {
              setKbd(false);
              setOpen(open === i ? null : i);
            }}
            onMouseEnter={() => open !== null && setOpen(i)}
          >
            {m.label}
          </button>
          {open === i && (
            <div className="ts-menu-dropdown" role="menu" aria-label={m.label}>
              <MenuItems items={m.items} ctx={ctx} close={close} />
            </div>
          )}
        </div>
      ))}
    </div>
  );
}
