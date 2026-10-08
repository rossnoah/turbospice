/**
 * Global key dispatcher: canonical key → command id via the active editor's
 * context (then global). Editors don't listen for command keys themselves.
 */
import { eventToKey, hasModifier, lookupKey } from "../commands/keymap";
import { executeCommand, getCommand } from "../commands/registry";
import { contextMenuOpen } from "../ui/contextMenu";
import { anyModalOpen } from "../ui/modal";
import { workspace } from "../workspace/workspace";
import { paletteOpen } from "./palette";
import { cheatSheetOpen } from "./help/HelpPanel";
import { backstageOpen } from "./ribbon/Backstage";

let last = { id: "", t: 0 };

/**
 * Run a command once even if both the native menu accelerator and the
 * webview keydown deliver the same keystroke.
 */
export function runDeduped(id: string): boolean {
  const now = performance.now();
  // Both deliveries arrive within a few ms; real repeated presses (Esc, Esc) are slower.
  if (last.id === id && now - last.t < 60) return false;
  last = { id, t: now };
  return executeCommand(id);
}

export function isEditable(t: EventTarget | null): boolean {
  if (!(t instanceof HTMLElement)) return false;
  if (t.isContentEditable) return true;
  const tag = t.tagName;
  if (tag === "TEXTAREA" || tag === "SELECT") return true;
  if (tag === "INPUT") {
    const type = (t as HTMLInputElement).type;
    return !["checkbox", "radio", "button", "submit", "range", "color"].includes(type);
  }
  return false;
}

export function activeContext() {
  return workspace.activeDoc()?.context ?? "global";
}

export function installKeyboard(): () => void {
  const onKey = (e: KeyboardEvent) => {
    if (e.defaultPrevented || e.isComposing) return;
    const key = eventToKey(e);
    if (!key) return;
    // Help works on top of dialogs too (it opens at the dialog's topic).
    if ((anyModalOpen() && lookupKey("global", key) !== "help.contents") || contextMenuOpen()) return;
    if (paletteOpen.get() && key !== "Ctrl+K") return;
    // The first Esc closes the keyboard cheat sheet (G-07).
    if (key === "Escape" && cheatSheetOpen.get() && !backstageOpen.get()) {
      e.preventDefault();
      e.stopPropagation();
      cheatSheetOpen.set(false);
      return;
    }
    const editable = isEditable(e.target);
    const fkey = /(^|\+)F\d+$/.test(key);
    if (editable && !hasModifier(key) && !fkey) return;
    const ctx = activeContext();
    const id = lookupKey(ctx, key);
    if (!id) return;
    const cmd = getCommand(id);
    if (!cmd || (cmd.context !== "global" && cmd.context !== ctx)) return;
    e.preventDefault();
    e.stopPropagation();
    runDeduped(id);
  };
  // With native Cut/Copy/Paste menu items the keystroke may arrive only as a
  // clipboard event; map it back to the bound command outside text fields.
  const onClip = (e: ClipboardEvent) => {
    if (anyModalOpen() || isEditable(document.activeElement)) return;
    const key = { copy: "Ctrl+C", cut: "Ctrl+X", paste: "Ctrl+V" }[e.type];
    if (!key) return;
    const ctx = activeContext();
    const id = lookupKey(ctx, key);
    const cmd = id ? getCommand(id) : undefined;
    if (!id || !cmd || (cmd.context !== "global" && cmd.context !== ctx)) return;
    e.preventDefault();
    runDeduped(id);
  };
  window.addEventListener("keydown", onKey, true);
  for (const t of ["copy", "cut", "paste"] as const) document.addEventListener(t, onClip);
  return () => {
    window.removeEventListener("keydown", onKey, true);
    for (const t of ["copy", "cut", "paste"] as const) document.removeEventListener(t, onClip);
  };
}
