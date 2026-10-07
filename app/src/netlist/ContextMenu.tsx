/**
 * A small right-click menu for the netlist and symbol editors: items are
 * command ids (icon, title, shortcut and enabled state come from the command
 * registry) or ad-hoc actions, with submenus, separators and a bold default.
 * Keyboard: ↑/↓ move, → opens a submenu, ←/Esc closes it, Enter runs.
 */
import { ChevronRight, type LucideIcon } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState, type JSX } from "react";
import { createRoot, type Root } from "react-dom/client";
import { formatKey, keysFor } from "../commands/keymap";
import { executeCommand, getCommand, isEnabled } from "../commands/registry";
import { iconStyle } from "../app/ribbon/iconColors";
import "./contextMenu.css";

export type MenuItemSpec =
  | { separator: true }
  | {
      separator?: false;
      /** Run this command (label, icon, shortcut and enabled state from the registry unless given). */
      command?: string;
      label?: string;
      icon?: LucideIcon;
      shortcut?: string;
      run?: () => void | Promise<void>;
      enabled?: boolean;
      checked?: boolean;
      /** Shown bold: what a double-click would do. */
      bold?: boolean;
      submenu?: MenuItemSpec[];
      /** Test hook / accessible id. */
      id?: string;
    };

type Item = Exclude<MenuItemSpec, { separator: true }>;

const isSep = (m: MenuItemSpec): m is { separator: true } => m.separator === true;

function labelOf(m: Item): string {
  return m.label ?? (m.command ? (getCommand(m.command)?.title ?? m.command) : "");
}

function enabledOf(m: Item): boolean {
  if (m.submenu) return m.enabled ?? m.submenu.some((s) => !isSep(s) && enabledOf(s));
  if (m.enabled !== undefined) return m.enabled;
  return m.command ? isEnabled(m.command) : true;
}

function shortcutOf(m: Item): string {
  if (m.shortcut !== undefined) return m.shortcut;
  if (!m.command) return "";
  const c = getCommand(m.command);
  const k = keysFor(m.command, c?.context)[0];
  return k ? formatKey(k) : "";
}

function runItem(m: Item): void {
  if (m.run) {
    const r = m.run();
    if (r instanceof Promise) r.catch((e) => console.error("menu action failed", e));
  } else if (m.command) executeCommand(m.command);
}

/** A menu icon in its command's semantic color (as on the ribbon). */
function ColorIcon({ icon: Icon, command, size }: { icon: LucideIcon; command: string; size: number }): JSX.Element {
  const st = iconStyle(command);
  const fill = st.fill ? { fill: "currentColor", fillOpacity: 0.16 } : {};
  return (
    <span className="ts-color-ic" style={{ color: st.color, display: "flex" }}>
      <Icon size={size} strokeWidth={1.9} {...fill} />
    </span>
  );
}

let host: { el: HTMLDivElement; root: Root; restore: HTMLElement | null } | null = null;

export function closeContextMenu(): void {
  if (!host) return;
  const h = host;
  host = null;
  h.root.unmount();
  h.el.remove();
  h.restore?.focus?.();
}

/** Open a context menu at client coordinates. */
export function showContextMenu(x: number, y: number, items: MenuItemSpec[], opts: { label?: string } = {}): void {
  closeContextMenu();
  const el = document.createElement("div");
  el.className = "ts-cm-layer";
  document.body.appendChild(el);
  const root = createRoot(el);
  host = { el, root, restore: document.activeElement instanceof HTMLElement ? document.activeElement : null };
  root.render(<MenuLayer x={x} y={y} items={items} label={opts.label} />);
}

export function contextMenuOpen(): boolean {
  return host !== null;
}

function MenuLayer(props: { x: number; y: number; items: MenuItemSpec[]; label?: string }): JSX.Element {
  useEffect(() => {
    const onDown = (e: MouseEvent) => {
      if (!(e.target instanceof Node) || !host?.el.contains(e.target)) closeContextMenu();
    };
    const onBlur = () => closeContextMenu();
    window.addEventListener("mousedown", onDown, true);
    window.addEventListener("blur", onBlur);
    window.addEventListener("resize", onBlur);
    return () => {
      window.removeEventListener("mousedown", onDown, true);
      window.removeEventListener("blur", onBlur);
      window.removeEventListener("resize", onBlur);
    };
  }, []);
  return <Menu x={props.x} y={props.y} items={props.items} depth={0} label={props.label} onCloseSub={closeContextMenu} autoFocus />;
}

function Menu(props: { x: number; y: number; items: MenuItemSpec[]; depth: number; label?: string; onCloseSub: () => void; autoFocus?: boolean; alignRight?: number }): JSX.Element {
  const ref = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState({ x: props.x, y: props.y });
  const [active, setActive] = useState<number>(-1);
  const [open, setOpen] = useState<number | null>(null);
  const rows = useRef<(HTMLDivElement | null)[]>([]);

  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    let x = props.x;
    let y = props.y;
    if (x + r.width > window.innerWidth - 4) x = props.alignRight !== undefined ? props.alignRight - r.width : window.innerWidth - r.width - 4;
    if (y + r.height > window.innerHeight - 4) y = Math.max(4, window.innerHeight - r.height - 4);
    setPos({ x: Math.max(4, x), y });
    if (props.autoFocus) el.focus();
  }, [props.x, props.y, props.alignRight, props.autoFocus]);

  const selectable = (i: number) => {
    const m = props.items[i];
    return !!m && !isSep(m) && enabledOf(m);
  };
  const step = (dir: 1 | -1) => {
    const n = props.items.length;
    let i = active;
    for (let k = 0; k < n; k++) {
      i = (i + dir + n) % n;
      if (selectable(i)) {
        setActive(i);
        return;
      }
    }
  };
  const activate = (i: number) => {
    const m = props.items[i];
    if (!m || isSep(m) || !enabledOf(m)) return;
    if (m.submenu) {
      setOpen(i);
      return;
    }
    closeContextMenu();
    runItem(m);
  };
  const onKey = (e: React.KeyboardEvent) => {
    e.stopPropagation();
    if (e.key === "ArrowDown") step(1);
    else if (e.key === "ArrowUp") step(-1);
    else if (e.key === "ArrowRight" && active >= 0 && !isSep(props.items[active]) && (props.items[active] as Item).submenu) setOpen(active);
    else if (e.key === "Enter" || e.key === " ") {
      if (active >= 0) activate(active);
    } else if (e.key === "Escape" || e.key === "ArrowLeft") {
      if (props.depth === 0 && e.key === "ArrowLeft") return;
      props.onCloseSub();
    } else return;
    e.preventDefault();
  };

  return (
    <div
      ref={ref}
      className="ts-cm"
      role="menu"
      aria-label={props.label}
      tabIndex={-1}
      style={{ left: pos.x, top: pos.y }}
      onKeyDown={onKey}
      onContextMenu={(e) => e.preventDefault()}
    >
      {props.items.map((m, i) => {
        if (isSep(m)) return <div key={i} className="ts-cm-sep" role="separator" />;
        const en = enabledOf(m);
        const Icon = m.icon ?? (m.command ? getCommand(m.command)?.icon : undefined);
        const label = labelOf(m);
        const sc = shortcutOf(m);
        return (
          <div
            key={i}
            ref={(el) => {
              rows.current[i] = el;
            }}
            role="menuitem"
            aria-disabled={!en}
            aria-haspopup={m.submenu ? "menu" : undefined}
            data-id={m.id ?? m.command ?? label}
            className={`ts-cm-item${en ? "" : " disabled"}${active === i ? " active" : ""}${m.bold ? " bold" : ""}`}
            onMouseEnter={() => {
              setActive(i);
              setOpen(m.submenu && en ? i : null);
            }}
            onClick={() => activate(i)}
          >
            <span className="ts-cm-ic">{Icon ? <ColorIcon icon={Icon} command={m.command ?? m.id ?? label} size={15} /> : m.checked ? "✓" : null}</span>
            <span className="ts-cm-label">{label}</span>
            <span className="ts-cm-key">{sc}</span>
            <span className="ts-cm-sub">{m.submenu ? <ChevronRight size={13} /> : null}</span>
            {m.submenu && open === i && <SubMenu parent={rows.current[i]} items={m.submenu} depth={props.depth + 1} onClose={() => setOpen(null)} />}
          </div>
        );
      })}
    </div>
  );
}

function SubMenu(props: { parent: HTMLDivElement | null; items: MenuItemSpec[]; depth: number; onClose: () => void }): JSX.Element | null {
  const r = props.parent?.getBoundingClientRect();
  if (!r) return null;
  return (
    <div onClick={(e) => e.stopPropagation()} onMouseEnter={(e) => e.stopPropagation()}>
      <Menu x={r.right - 2} y={r.top - 4} alignRight={r.left + 2} items={props.items} depth={props.depth} onCloseSub={props.onClose} autoFocus />
    </div>
  );
}
