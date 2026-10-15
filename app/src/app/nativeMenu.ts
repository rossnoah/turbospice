/**
 * Native menu bar via the Tauri menu API, rebuilt when the active editor
 * context, key bindings, recent files or command states change.
 */
import { CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu } from "@tauri-apps/api/menu";
import { isMac, menuKey, menuLabel, toAccelerator } from "../commands/keymap";
import { getCommand, isEnabled, type Context } from "../commands/registry";
import { clearRecent, orderedRecent, recentLabels } from "../settings/recent";
import { settings } from "../settings/settings";
import { anyModalOpen } from "../ui/modal";
import { workspace } from "../workspace/workspace";
import { openPath } from "./documents";
import { activeContext, isEditable, runDeduped } from "./keyboard";
import { menuFor, visibleItems, type MenuItemSpec } from "./menuSpec";

const registered = (id: string) => !!getCommand(id);
const accelFor = (id: string) => menuKey(id, "global").accelerator;

type NativeItem = MenuItem | CheckMenuItem | Submenu | PredefinedMenuItem;

/** Text-editing keys: when a text field has focus, do the text action instead. */
const TEXT_OPS: Record<string, string> = { "Ctrl+Z": "undo", "Ctrl+Shift+Z": "redo", "Ctrl+Y": "redo", "Ctrl+A": "selectAll" };

function menuAction(id: string, key: string | undefined) {
  const op = key ? TEXT_OPS[key] : undefined;
  if (op && isEditable(document.activeElement)) {
    document.execCommand(op);
    return;
  }
  // Accelerators reach the menu even while a dialog is up; the dialog owns the keyboard then.
  if (anyModalOpen() && id !== "app.settings") return;
  runDeduped(id);
  scheduleMenuRefresh();
}

async function buildItem(spec: MenuItemSpec, ctx: Context): Promise<NativeItem | NativeItem[] | null> {
  if ("separator" in spec) return PredefinedMenuItem.new({ item: "Separator" });
  if ("native" in spec) {
    const map = { cut: "Cut", copy: "Copy", paste: "Paste", selectAll: "SelectAll" } as const;
    return PredefinedMenuItem.new({ item: map[spec.native] });
  }
  if ("recent" in spec) {
    const recent = orderedRecent();
    const labels = recentLabels(recent);
    const pinned = settings.get().pinnedRecent;
    const items: NativeItem[] = await Promise.all(
      recent.map((p) => MenuItem.new({ text: `${labels.get(p) ?? p}${pinned.includes(p) ? "  (pinned)" : ""}`, action: () => void openPath(p) })),
    );
    if (recent.length) items.push(await PredefinedMenuItem.new({ item: "Separator" }));
    items.push(await MenuItem.new({ text: "Clear Recent", enabled: recent.length > 0, action: clearRecent }));
    return Submenu.new({ text: "Open Recent", items });
  }
  if ("windowList" in spec) {
    const active = workspace.activeDoc()?.id;
    return Promise.all(
      workspace.allDocs().map((d, i) =>
        CheckMenuItem.new({ text: `${i + 1} ${d.title()}${d.isDirty() ? " •" : ""}`, checked: d.id === active, action: () => workspace.activate(d.id) }),
      ),
    );
  }
  if ("submenu" in spec) {
    const items = await buildItems(spec.items, ctx);
    return Submenu.new({ text: spec.submenu, items });
  }
  const cmd = getCommand(spec.command);
  if (!cmd) return null;
  const { key } = menuKey(cmd.id, ctx);
  // Cut/Copy/Paste accelerators belong to the predefined clipboard items (needed
  // for text fields on macOS); commands bound to them run via the DOM
  // clipboard events instead (see keyboard.ts).
  const accel = key ? toAccelerator(key) : undefined;
  const accelerator = accel && /^CmdOrCtrl\+[CXV]$/.test(accel) ? undefined : accel;
  // Keys that can't be accelerators (R, Space, Backspace…) show as a label hint.
  const text = menuLabel(spec.label ?? cmd.title, accelerator ? undefined : key);
  const enabled = isEnabled(cmd.id);
  if (cmd.checked) {
    return CheckMenuItem.new({ text, enabled, checked: cmd.checked(), accelerator, action: () => menuAction(cmd.id, key) });
  }
  return MenuItem.new({ text, enabled, accelerator, action: () => menuAction(cmd.id, key) });
}

async function buildItems(specs: MenuItemSpec[], ctx: Context): Promise<NativeItem[]> {
  const built = await Promise.all(visibleItems(specs, registered).map((s) => buildItem(s, ctx)));
  return built.flatMap((x) => (x === null ? [] : Array.isArray(x) ? x : [x]));
}

async function build(ctx: Context): Promise<Menu> {
  const specs = menuFor(ctx === "global" ? null : ctx);
  const subs: Submenu[] = [];
  if (isMac) {
    const about = getCommand("help.about");
    subs.push(
      await Submenu.new({
        text: "TurboSpice",
        items: [
          await MenuItem.new({ text: "About TurboSpice", action: () => about && runDeduped(about.id) }),
          await MenuItem.new({ text: "Check for Updates…", action: () => runDeduped("help.checkUpdates") }),
          await PredefinedMenuItem.new({ item: "Separator" }),
          await MenuItem.new({ text: "Settings…", accelerator: accelFor("app.settings") ?? "CmdOrCtrl+,", action: () => runDeduped("app.settings") }),
          await PredefinedMenuItem.new({ item: "Separator" }),
          await PredefinedMenuItem.new({ item: "Services" }),
          await PredefinedMenuItem.new({ item: "Separator" }),
          await PredefinedMenuItem.new({ item: "Hide" }),
          await PredefinedMenuItem.new({ item: "HideOthers" }),
          await PredefinedMenuItem.new({ item: "ShowAll" }),
          await PredefinedMenuItem.new({ item: "Separator" }),
          await PredefinedMenuItem.new({ item: "Quit" }),
        ],
      }),
    );
  }
  for (const m of specs) {
    const items = await buildItems(m.items, ctx);
    if (items.length) subs.push(await Submenu.new({ text: m.label, items }));
  }
  return Menu.new({ items: subs });
}

function signature(ctx: Context): string {
  const parts: string[] = [ctx, String(settings.version), workspace.allDocs().map((d) => `${d.id}:${d.title()}:${d.isDirty() ? 1 : 0}`).join(","), workspace.activeDoc()?.id ?? ""];
  const walk = (items: MenuItemSpec[]) => {
    for (const s of items) {
      if ("command" in s) {
        const c = getCommand(s.command);
        parts.push(c ? `${isEnabled(c.id) ? 1 : 0}${c.checked?.() ? 1 : 0}` : "x");
      } else if ("submenu" in s) walk(s.items);
    }
  };
  for (const m of menuFor(ctx === "global" ? null : ctx)) walk(m.items);
  return parts.join("|");
}

let lastSig = "";
let timer: ReturnType<typeof setTimeout> | null = null;
let building = false;

export function scheduleMenuRefresh(delay = 120): void {
  if (timer) clearTimeout(timer);
  timer = setTimeout(refresh, delay);
}

async function refresh() {
  timer = null;
  if (building) return scheduleMenuRefresh();
  const ctx = activeContext();
  const sig = signature(ctx);
  if (sig === lastSig) return;
  building = true;
  try {
    const menu = await build(ctx);
    await menu.setAsAppMenu();
    lastSig = sig;
  } catch (e) {
    console.error("menu build failed", e);
  } finally {
    building = false;
  }
}

/** Install native menus (Tauri only). */
export function installNativeMenu(): () => void {
  const offs = [workspace.changed.subscribe(() => scheduleMenuRefresh(250)), settings.subscribe(() => scheduleMenuRefresh())];
  const iv = setInterval(() => scheduleMenuRefresh(0), 1500);
  scheduleMenuRefresh(0);
  return () => {
    offs.forEach((o) => o());
    clearInterval(iv);
  };
}
