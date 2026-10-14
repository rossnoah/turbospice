/**
 * Shared right-click menu (P0-04). Driven by the same item specs as the menu
 * bar (`MenuItemSpec`: command ids, separators, submenus) plus one-off action
 * items. Every item shows a coloured icon, its label and its shortcut; the
 * default item can be bold. Keyboard: arrows move, Right/Enter opens a
 * submenu, Left closes it, Enter/Space runs, Esc closes, a letter jumps.
 *
 * The menu mounts its own React root on first use, so any part of the app
 * (schematic canvas, tabs, recent files) can open one without the shell
 * having to host it.
 *
 *   openContextMenu({ x: e.clientX, y: e.clientY }, [{ command: "sch.rotate" }, { separator: true }, …], { context: "schematic" });
 */
import { Check, ChevronLeft, ChevronRight, type LucideIcon } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties, type JSX, type KeyboardEvent as ReactKeyboardEvent } from "react";
import { createRoot, type Root } from "react-dom/client";
import type { MenuItemSpec } from "../app/menuSpec";
import { iconStyle } from "../app/ribbon/iconColors";
import { formatKey, keysFor } from "../commands/keymap";
import { executeCommand, getCommand, isEnabled, type Context } from "../commands/registry";
import { Store, useStore } from "../util/store";
import { phoneLayout } from "../app/phone/phone";
import "./contextMenu.css";

/** A one-off action (not a registered command). */
export interface ActionItem {
  label: string;
  run: () => void;
  icon?: LucideIcon;
  /** Command id whose icon colour to use (defaults to a neutral navy). */
  iconCommand?: string;
  /** An icon colour of its own (a CSS colour), e.g. a problem's severity. */
  color?: string;
  shortcut?: string;
  disabled?: boolean;
  checked?: boolean;
  bold?: boolean;
  /** Tooltip / status text. */
  description?: string;
}

/** A command item with menu-only extras. */
export interface CommandItem {
  command: string;
  label?: string;
  bold?: boolean;
  /** Override the command's own checked state (e.g. the active tool). */
  checked?: boolean;
  /** Run this instead of the command (the command still supplies icon, shortcut and enabled state). */
  run?: () => void;
}

export interface SubmenuItem {
  submenu: string;
  items: ContextItem[];
  icon?: LucideIcon;
  iconCommand?: string;
}

export type ContextItem = ActionItem | CommandItem | SubmenuItem | { separator: true } | Exclude<MenuItemSpec, { command: string } | { submenu: string }>;

export interface ContextMenuOptions {
  /** Editor context for shortcut lookup. */
  context?: Context;
  onClose?: () => void;
  /** Accessible name. */
  label?: string;
  /** Grow upward from the point (a pop-up from the status bar). */
  above?: boolean;
}

interface OpenMenu {
  x: number;
  y: number;
  items: ContextItem[];
  opts: ContextMenuOptions;
  seq: number;
}

const state = new Store<OpenMenu | null>(null);
let root: Root | null = null;
let seq = 0;

function ensureRoot(): void {
  if (root || typeof document === "undefined") return;
  const host = document.createElement("div");
  host.className = "ts-cm-root";
  document.body.appendChild(host);
  root = createRoot(host);
  root.render(<ContextMenuHost />);
}

/** Open a context menu at client coordinates (closes any open one). */
export function openContextMenu(at: { x: number; y: number }, items: ContextItem[], opts: ContextMenuOptions = {}): void {
  ensureRoot();
  const prev = state.get();
  if (prev) prev.opts.onClose?.();
  state.set({ x: at.x, y: at.y, items: prune(items), opts, seq: ++seq });
}

export function closeContextMenu(): void {
  const cur = state.get();
  if (!cur) return;
  state.set(null);
  cur.opts.onClose?.();
}

export function contextMenuOpen(): boolean {
  return state.get() !== null;
}

// ---------------------------------------------------------------- item helpers

const isSep = (it: ContextItem): it is { separator: true } => "separator" in it;
const isSub = (it: ContextItem): it is SubmenuItem => "submenu" in it;
const isCmd = (it: ContextItem): it is CommandItem => "command" in it;
const isAction = (it: ContextItem): it is ActionItem => "run" in it && !("command" in it);

/** Drop unknown commands, leading/trailing/double separators and empty submenus. */
function prune(items: ContextItem[]): ContextItem[] {
  const out: ContextItem[] = [];
  for (const it of items) {
    if ("recent" in it || "native" in it) continue;
    if (isCmd(it) && !getCommand(it.command)) continue;
    if (isSub(it)) {
      const sub = prune(it.items);
      if (!sub.length) continue;
      out.push({ ...it, items: sub });
      continue;
    }
    if (isSep(it) && (!out.length || isSep(out[out.length - 1]))) continue;
    out.push(it);
  }
  while (out.length && isSep(out[out.length - 1])) out.pop();
  return out;
}

interface Resolved {
  label: string;
  icon?: LucideIcon;
  color: string;
  fill: boolean;
  shortcut: string;
  enabled: boolean;
  checked: boolean;
  bold: boolean;
  description?: string;
  run?: () => void;
}

function resolve(it: ContextItem, ctx: Context | undefined): Resolved | null {
  if (isCmd(it)) {
    const cmd = getCommand(it.command);
    const st = iconStyle(it.command);
    const k = keysFor(it.command, ctx)[0];
    return {
      label: it.label ?? cmd?.title ?? it.command,
      icon: cmd?.icon,
      color: st.color,
      fill: st.fill,
      shortcut: k ? formatKey(k) : "",
      enabled: !!cmd && isEnabled(it.command),
      checked: it.checked ?? !!cmd?.checked?.(),
      bold: !!it.bold,
      description: cmd ? (cmd as { description?: string }).description : undefined,
      run: it.run ?? (() => void executeCommand(it.command)),
    };
  }
  if (isAction(it)) {
    const st = iconStyle(it.iconCommand ?? "");
    return {
      label: it.label,
      icon: it.icon ?? (it.iconCommand ? getCommand(it.iconCommand)?.icon : undefined),
      color: it.color ?? st.color,
      fill: st.fill,
      shortcut: it.shortcut ?? "",
      enabled: !it.disabled,
      checked: !!it.checked,
      bold: !!it.bold,
      description: it.description,
      run: it.run,
    };
  }
  if (isSub(it)) {
    const st = iconStyle(it.iconCommand ?? "");
    return { label: it.submenu, icon: it.icon ?? (it.iconCommand ? getCommand(it.iconCommand)?.icon : undefined), color: st.color, fill: st.fill, shortcut: "", enabled: true, checked: false, bold: false };
  }
  return null;
}

// ---------------------------------------------------------------- rendering

function MenuIcon({ r }: { r: Resolved }): JSX.Element {
  const Icon = r.icon;
  if (r.checked && !Icon) return <Check size={14} className="ts-cm-check" />;
  if (!Icon) return <span className="ts-cm-noicon" />;
  const fill = r.fill ? { fill: "currentColor", fillOpacity: 0.16 } : {};
  return (
    <span className={`ts-cm-ic${r.checked ? " checked" : ""}`} style={{ color: r.color }}>
      <Icon size={16} strokeWidth={1.9} {...fill} />
    </span>
  );
}

interface LevelProps {
  items: ContextItem[];
  x: number;
  y: number;
  ctx: Context | undefined;
  /** Nesting depth (0 = the root menu). */
  depth: number;
  /** Keyboard focus is in this level. */
  focused: boolean;
  onFocusParent?: () => void;
  close: () => void;
  /** The item rectangle this submenu flies out from. */
  anchor?: DOMRect;
  above?: boolean;
}

function MenuLevel({ items, x, y, ctx, depth, focused, onFocusParent, close, anchor, above }: LevelProps): JSX.Element {
  const ref = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ left: number; top: number }>({ left: x, top: y });
  const [active, setActive] = useState(-1);
  const [open, setOpen] = useState<{ index: number; rect: DOMRect; keyboard: boolean } | null>(null);
  const resolved = items.map((it) => resolve(it, ctx));
  const selectable = (i: number) => !!resolved[i] && resolved[i]!.enabled;

  // Keep the menu on screen; submenus fly out right of their item (left when there's no room).
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const w = el.offsetWidth;
    const h = el.offsetHeight;
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    let left = x;
    let top = y;
    if (anchor) {
      left = anchor.right + w > vw - 4 ? Math.max(4, anchor.left - w) : anchor.right - 2;
      top = Math.min(anchor.top - 4, vh - h - 4);
    } else {
      if (above) top = y - h;
      if (left + w > vw - 4) left = Math.max(4, x - w);
      if (top + h > vh - 4) top = Math.max(4, vh - h - 4);
    }
    setPos({ left, top: Math.max(4, top) });
  }, [x, y, anchor, above, items]);

  useEffect(() => {
    if (focused) ref.current?.focus({ preventScroll: true });
  }, [focused]);

  const openSub = (i: number, keyboard: boolean) => {
    const it = items[i];
    const el = ref.current?.querySelectorAll<HTMLElement>(":scope > .ts-cm-item")[itemIndex(i)];
    if (!isSub(it) || !el) return;
    setOpen({ index: i, rect: el.getBoundingClientRect(), keyboard });
  };
  // DOM index among rendered items (separators are rendered as divs, not items).
  const itemIndex = (i: number) => items.slice(0, i).filter((x) => !isSep(x)).length;

  const activate = (i: number) => {
    const it = items[i];
    const r = resolved[i];
    if (!r || !r.enabled) return;
    if (isSub(it)) {
      openSub(i, true);
      return;
    }
    close();
    r.run?.();
  };

  const move = (dir: 1 | -1) => {
    const n = items.length;
    let i = active;
    for (let k = 0; k < n; k++) {
      i = (i + dir + n) % n;
      if (selectable(i)) break;
    }
    setActive(i);
    setOpen(null);
  };

  const onKey = (e: ReactKeyboardEvent) => {
    if (!focused || open?.keyboard) return;
    e.stopPropagation();
    switch (e.key) {
      case "ArrowDown":
        e.preventDefault();
        move(1);
        break;
      case "ArrowUp":
        e.preventDefault();
        move(-1);
        break;
      case "ArrowRight":
        e.preventDefault();
        if (active >= 0 && isSub(items[active])) openSub(active, true);
        break;
      case "ArrowLeft":
      case "Escape":
        e.preventDefault();
        if (depth > 0) onFocusParent?.();
        else close();
        break;
      case "Enter":
      case " ":
        e.preventDefault();
        if (active >= 0) activate(active);
        break;
      case "Home":
        e.preventDefault();
        setActive(-1);
        move(1);
        break;
      default:
        if (e.key.length === 1 && /\S/.test(e.key)) {
          const ch = e.key.toLowerCase();
          const n = items.length;
          for (let k = 1; k <= n; k++) {
            const i = (active + k + n) % n;
            if (selectable(i) && resolved[i]!.label.toLowerCase().startsWith(ch)) {
              setActive(i);
              break;
            }
          }
        }
    }
  };

  const style: CSSProperties = { left: pos.left, top: pos.top };
  return (
    <>
      <div ref={ref} className="ts-cm" role="menu" tabIndex={-1} style={style} onKeyDown={onKey} data-depth={depth} onContextMenu={(e) => e.preventDefault()}>
        {items.map((it, i) => {
          if (isSep(it)) return <div key={i} className="ts-cm-sep" role="separator" />;
          const r = resolved[i];
          if (!r) return null;
          const sub = isSub(it);
          return (
            <div
              key={i}
              role="menuitem"
              aria-disabled={!r.enabled}
              aria-haspopup={sub || undefined}
              aria-checked={r.checked || undefined}
              title={r.description}
              className={`ts-cm-item${i === active ? " active" : ""}${r.enabled ? "" : " disabled"}${r.bold ? " bold" : ""}${open?.index === i ? " open" : ""}`}
              onMouseEnter={() => {
                setActive(r.enabled ? i : -1);
                if (sub) openSub(i, false);
                else setOpen(null);
              }}
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => activate(i)}
            >
              <MenuIcon r={r} />
              <span className="ts-cm-label">{r.label}</span>
              {r.shortcut && <span className="ts-cm-key">{r.shortcut}</span>}
              {sub && <ChevronRight size={13} className="ts-cm-arrow" />}
            </div>
          );
        })}
      </div>
      {open && isSub(items[open.index]) && (
        <MenuLevel
          items={(items[open.index] as SubmenuItem).items}
          x={0}
          y={0}
          anchor={open.rect}
          ctx={ctx}
          depth={depth + 1}
          focused={open.keyboard}
          onFocusParent={() => {
            setOpen(null);
            ref.current?.focus({ preventScroll: true });
          }}
          close={close}
        />
      )}
    </>
  );
}

/**
 * Phones: the menu is an action sheet from the bottom edge, with big rows
 * and no shortcuts; a submenu replaces the list, with a row back.
 */
function MenuSheet({ items, ctx, label, close }: { items: ContextItem[]; ctx: Context | undefined; label?: string; close: () => void }): JSX.Element {
  const [stack, setStack] = useState<{ title: string; items: ContextItem[] }[]>([]);
  const top = stack[stack.length - 1];
  const list = top ? top.items : items;
  return (
    <div className="ts-cm-sheet-layer">
      <div className="ts-cm-sheet-backdrop" onClick={close} aria-hidden />
      <div className="ts-cm ts-cm-sheet" role="menu" aria-label={label ?? "Menu"} onContextMenu={(e) => e.preventDefault()}>
        {(top || label) && (
          <div className="ts-cm-sheet-head">
            {top ? (
              <button className="ts-cm-sheet-back" onClick={() => setStack(stack.slice(0, -1))}>
                <ChevronLeft size={18} />
                {top.title}
              </button>
            ) : (
              <span>{label}</span>
            )}
          </div>
        )}
        <div className="ts-cm-sheet-list">
          {list.map((it, i) => {
            if (isSep(it)) return <div key={i} className="ts-cm-sep" role="separator" />;
            const r = resolve(it, ctx);
            if (!r) return null;
            const sub = isSub(it);
            return (
              <button
                key={i}
                role="menuitem"
                aria-disabled={!r.enabled}
                aria-haspopup={sub || undefined}
                aria-checked={r.checked || undefined}
                disabled={!r.enabled}
                className={`ts-cm-item${r.enabled ? "" : " disabled"}${r.bold ? " bold" : ""}`}
                onClick={() => {
                  if (isSub(it)) {
                    setStack([...stack, { title: it.submenu, items: it.items }]);
                    return;
                  }
                  close();
                  r.run?.();
                }}
              >
                <MenuIcon r={r} />
                <span className="ts-cm-label">{r.label}</span>
                {r.checked && r.icon && <Check size={16} className="ts-cm-tick" />}
                {sub && <ChevronRight size={16} className="ts-cm-arrow" />}
              </button>
            );
          })}
        </div>
        <button className="ts-cm-sheet-cancel" onClick={close}>
          Cancel
        </button>
      </div>
    </div>
  );
}

function ContextMenuHost(): JSX.Element | null {
  const m = useStore(state);
  const phone = useStore(phoneLayout);
  useEffect(() => {
    if (!m) return;
    const onDown = (e: Event) => {
      const t = e.target as Node | null;
      if (t && (t as Element).closest?.(".ts-cm")) return;
      closeContextMenu();
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") closeContextMenu();
    };
    const onBlur = () => closeContextMenu();
    // Phones resize the viewport as the browser's toolbars slide; only a new width moves the menu.
    let width = window.innerWidth;
    const onResize = () => {
      if (window.innerWidth !== width || !phone) closeContextMenu();
      width = window.innerWidth;
    };
    if (!phone) window.addEventListener("pointerdown", onDown, true);
    window.addEventListener("wheel", onDown, true);
    window.addEventListener("keydown", onKey);
    window.addEventListener("blur", onBlur);
    window.addEventListener("resize", onResize);
    return () => {
      window.removeEventListener("pointerdown", onDown, true);
      window.removeEventListener("wheel", onDown, true);
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("blur", onBlur);
      window.removeEventListener("resize", onResize);
    };
  }, [m, phone]);
  if (!m) return null;
  if (phone) return <MenuSheet key={m.seq} items={m.items} ctx={m.opts.context} label={m.opts.label} close={closeContextMenu} />;
  return (
    <div className="ts-cm-layer" aria-label={m.opts.label ?? "Context menu"}>
      <MenuLevel key={m.seq} items={m.items} x={m.x} y={m.y} ctx={m.opts.context} depth={0} focused above={m.opts.above} close={closeContextMenu} />
    </div>
  );
}
