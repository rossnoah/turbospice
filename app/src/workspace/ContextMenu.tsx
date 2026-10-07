/**
 * Right-click menus built from a menu spec (menuSpec.ts `contextMenuFor`):
 * the empty workspace, tabs and recent files here; editors can use it too.
 *
 *   openContextMenu(e.clientX, e.clientY, contextMenuFor("tab"));
 */
import { useEffect, useLayoutEffect, useRef, useState, type JSX } from "react";
import type { Context } from "../commands/registry";
import { clearPrompt } from "../commands/statusPrompt";
import { MenuItems } from "../app/MenuBar";
import type { MenuItemSpec } from "../app/menuSpec";
import { Store, useStore } from "../util/store";
import { workspace } from "./workspace";
import "./workspace.css";

interface MenuState {
  x: number;
  y: number;
  items: MenuItemSpec[];
  ctx: Context;
}

const menuStore = new Store<MenuState | null>(null);

export function openContextMenu(x: number, y: number, items: MenuItemSpec[], ctx: Context = workspace.activeDoc()?.context ?? "global"): void {
  menuStore.set({ x, y, items, ctx });
}

export function closeContextMenu(): void {
  menuStore.set(null);
  clearPrompt();
}

export function contextMenuOpen(): boolean {
  return menuStore.get() !== null;
}

export function ContextMenuHost(): JSX.Element | null {
  const m = useStore(menuStore);
  const ref = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ left: number; top: number } | null>(null);

  useLayoutEffect(() => {
    setPos(null);
  }, [m]);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!m || !el || pos) return;
    const left = Math.max(4, Math.min(m.x, window.innerWidth - el.offsetWidth - 4));
    const top = Math.max(4, Math.min(m.y, window.innerHeight - el.offsetHeight - 4));
    setPos({ left, top });
  }, [m, pos]);

  useEffect(() => {
    if (!m) return;
    const down = (e: MouseEvent) => {
      if (!ref.current?.contains(e.target as Node)) closeContextMenu();
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        closeContextMenu();
      }
    };
    window.addEventListener("mousedown", down, true);
    window.addEventListener("keydown", key, true);
    window.addEventListener("blur", closeContextMenu);
    return () => {
      window.removeEventListener("mousedown", down, true);
      window.removeEventListener("keydown", key, true);
      window.removeEventListener("blur", closeContextMenu);
    };
  }, [m]);

  if (!m) return null;
  return (
    <div
      ref={ref}
      className="ts-menu-dropdown ts-context-menu"
      role="menu"
      style={pos ? { left: pos.left, top: pos.top } : { left: m.x, top: m.y, visibility: "hidden" }}
      onContextMenu={(e) => e.preventDefault()}
    >
      <MenuItems items={m.items} ctx={m.ctx} close={closeContextMenu} />
    </div>
  );
}
