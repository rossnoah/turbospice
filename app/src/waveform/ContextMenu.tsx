/**
 * Right-click menus of the waveform viewer (trace label, plot area): a
 * keyboard-navigable popup with icons, shortcuts, check marks, colour
 * swatches and cascading submenus. One menu at a time, rendered by
 * `<WaveMenuHost/>` (mounted by WaveformView).
 */
import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { Check, ChevronRight, type LucideIcon } from "lucide-react";
import { Store, useStore } from "../util/store";
import { isPhone } from "../app/phone/phone";
import { openContextMenu, type ContextItem } from "../ui/contextMenu";

export interface MenuItem {
  label?: string;
  icon?: LucideIcon;
  /** Icon colour (coloured Office-style icons). */
  iconColor?: string;
  /** Colour swatch instead of an icon. */
  swatch?: string;
  shortcut?: string;
  checked?: boolean;
  disabled?: boolean;
  separator?: boolean;
  /** Test hook / stable id. */
  id?: string;
  onClick?: () => void;
  submenu?: MenuItem[];
  /** Custom row content (e.g. a colour grid); clicks inside don't close the menu unless it calls `close`. */
  render?: (close: () => void) => ReactNode;
}

interface MenuState {
  x: number;
  y: number;
  items: MenuItem[];
  title?: string;
}

const current = new Store<MenuState | null>(null);

/** Open a menu at client coordinates. */
export function openWaveMenu(x: number, y: number, items: MenuItem[], title?: string): void {
  // Phones: the shared action sheet (custom rows, like the colour grid, stay desktop-only).
  if (isPhone()) {
    openContextMenu({ x, y }, toSheetItems(items), { label: title });
    return;
  }
  current.set({ x, y, items, title });
}

function toSheetItems(items: MenuItem[]): ContextItem[] {
  const out: ContextItem[] = [];
  for (const it of items) {
    if (it.separator) out.push({ separator: true });
    else if (it.submenu) out.push({ submenu: it.label ?? "", icon: it.icon, items: toSheetItems(it.submenu) });
    else if (it.label && it.onClick) out.push({ label: it.label, icon: it.icon, color: it.iconColor ?? it.swatch, checked: it.checked, disabled: it.disabled, run: it.onClick });
  }
  return out;
}

export function closeWaveMenu(): void {
  current.set(null);
}

export function waveMenuOpen(): boolean {
  return current.get() !== null;
}

export function WaveMenuHost() {
  const m = useStore(current);
  useEffect(() => {
    if (!m) return;
    const down = (e: PointerEvent) => {
      if (!(e.target as HTMLElement).closest?.(".wv-menu")) closeWaveMenu();
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        e.preventDefault();
        closeWaveMenu();
      }
    };
    const blur = () => closeWaveMenu();
    window.addEventListener("pointerdown", down, true);
    window.addEventListener("keydown", key, true);
    window.addEventListener("blur", blur);
    return () => {
      window.removeEventListener("pointerdown", down, true);
      window.removeEventListener("keydown", key, true);
      window.removeEventListener("blur", blur);
    };
  }, [m]);
  if (!m) return null;
  return <MenuList key={`${m.x},${m.y}`} items={m.items} x={m.x} y={m.y} title={m.title} root />;
}

function MenuList({ items, x, y, title, root }: { items: MenuItem[]; x: number; y: number; title?: string; root?: boolean }) {
  const ref = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState({ x, y });
  const [open, setOpen] = useState<number | null>(null);
  const [focus, setFocus] = useState(-1);
  const timer = useRef(0);

  // Keep the menu on screen.
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    const nx = x + r.width > window.innerWidth - 4 ? Math.max(4, (root ? x : x - r.width - (el.parentElement?.getBoundingClientRect().width ?? 0)) - (root ? r.width : 0)) : x;
    const ny = y + r.height > window.innerHeight - 4 ? Math.max(4, window.innerHeight - r.height - 4) : y;
    if (nx !== pos.x || ny !== pos.y) setPos({ x: nx, y: ny });
    if (root) el.focus();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const enabled = items.map((it, i) => (!it.separator && !it.disabled && !it.render ? i : -1)).filter((i) => i >= 0);
  const activate = (i: number) => {
    const it = items[i];
    if (!it || it.disabled) return;
    if (it.submenu) {
      setOpen(i);
      return;
    }
    closeWaveMenu();
    it.onClick?.();
  };

  return (
    <div
      ref={ref}
      className="wv-menu"
      role="menu"
      tabIndex={-1}
      style={{ left: pos.x, top: pos.y }}
      onContextMenu={(e) => e.preventDefault()}
      onKeyDown={(e) => {
        if (e.key === "ArrowDown" || e.key === "ArrowUp") {
          e.preventDefault();
          e.stopPropagation();
          const k = enabled.indexOf(focus);
          const next = enabled[(k + (e.key === "ArrowDown" ? 1 : -1) + enabled.length) % enabled.length];
          setFocus(next ?? -1);
        } else if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          e.stopPropagation();
          if (focus >= 0) activate(focus);
        } else if (e.key === "ArrowRight" && focus >= 0 && items[focus]?.submenu) {
          e.preventDefault();
          e.stopPropagation();
          setOpen(focus);
        } else if (e.key === "ArrowLeft" && !root) {
          e.preventDefault();
        }
      }}
    >
      {title && <div className="wv-menu-title">{title}</div>}
      {items.map((it, i) => {
        if (it.separator) return <div key={i} className="wv-menu-sep" role="separator" />;
        if (it.render)
          return (
            <div key={i} className="wv-menu-custom">
              {it.render(closeWaveMenu)}
            </div>
          );
        const Icon = it.icon;
        return (
          <div
            key={i}
            role="menuitem"
            data-id={it.id}
            aria-disabled={it.disabled || undefined}
            aria-haspopup={it.submenu ? "menu" : undefined}
            className={`wv-menu-item${it.disabled ? " disabled" : ""}${focus === i || open === i ? " focus" : ""}`}
            onPointerEnter={() => {
              setFocus(i);
              window.clearTimeout(timer.current);
              timer.current = window.setTimeout(() => setOpen(it.submenu ? i : null), it.submenu ? 120 : 200);
            }}
            onClick={(e) => {
              e.stopPropagation();
              activate(i);
            }}
          >
            <span className="wv-menu-icon">
              {it.checked ? <Check size={14} /> : it.swatch ? <span className="wv-menu-swatch" style={{ background: it.swatch }} /> : Icon ? <Icon size={15} color={it.iconColor} /> : null}
            </span>
            <span className="wv-menu-label">{it.label}</span>
            {it.shortcut && <span className="wv-menu-key">{it.shortcut}</span>}
            {it.submenu && <ChevronRight size={13} className="wv-menu-more" />}
            {it.submenu && open === i && <SubMenu items={it.submenu} />}
          </div>
        );
      })}
    </div>
  );
}

function SubMenu({ items }: { items: MenuItem[] }) {
  const ref = useRef<HTMLSpanElement>(null);
  const [at, setAt] = useState<{ x: number; y: number } | null>(null);
  useLayoutEffect(() => {
    const row = ref.current?.parentElement;
    if (!row) return;
    const r = row.getBoundingClientRect();
    setAt({ x: r.right - 2, y: r.top - 4 });
  }, []);
  return <span ref={ref}>{at && <MenuList items={items} x={at.x} y={at.y} />}</span>;
}
