/**
 * Global key dispatcher: canonical key → command id via the active editor's
 * context (then global). Editors don't listen for command keys themselves.
 */
import { phoneSheet } from "./phone/phone";
import { eventToKey, hasModifier, lookupKey } from "../commands/keymap";
import { executeCommand, getCommand, type Context } from "../commands/registry";
import type { DocController } from "../workspace/types";
import { contextMenuOpen } from "../ui/contextMenu";
import { anyModalOpen } from "../ui/modal";
import { workspace } from "../workspace/workspace";
import { cheatSheetOpen } from "./help/cheatSheetState";
import { paletteOpen } from "./palette";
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

/**
 * Keys a focused text field keeps for itself, as native apps do: typing,
 * and the standard editing chords (select all, clipboard, undo/redo) in
 * every keymap profile (G-02). F-keys and other chords still reach commands.
 */
export function fieldOwnsKey(key: string): boolean {
  if (/(^|\+)F\d+$/.test(key)) return false;
  if (!hasModifier(key)) return true;
  return /^Ctrl\+(A|C|V|X|Z|Y|Shift\+Z)$/.test(key);
}

export function activeContext() {
  return workspace.activeDoc()?.context ?? "global";
}

/** Global commands that act on the focused document (so a key over another pane focuses it first). */
const DOC_GLOBALS = /^(file\.(save|saveAs|close|print|printPreview|exportPdf)|edit\.|sim\.|view\.(log|netlist))/;

/**
 * Where a key goes: the document pane under the mouse pointer when there is
 * one, else the focused document. Returns the key's command, its context,
 * and the hovered doc to focus before running it (when that is not the
 * focused one).
 */
export function routeKey(key: string): { id: string; ctx: Context; focus: DocController | null } | null {
  const hovered = workspace.hoveredDoc();
  const active = workspace.activeDoc();
  const ctx: Context = hovered?.context ?? active?.context ?? "global";
  const id = lookupKey(ctx, key);
  if (!id) return null;
  const cmd = getCommand(id);
  if (!cmd || (cmd.context !== "global" && cmd.context !== ctx)) return null;
  const switchTo = hovered && hovered !== active && (cmd.context !== "global" || DOC_GLOBALS.test(id)) ? hovered : null;
  return { id, ctx, focus: switchTo };
}

export function installKeyboard(): () => void {
  const onKey = (e: KeyboardEvent) => {
    if (e.defaultPrevented || e.isComposing) return;
    const key = eventToKey(e);
    if (!key) return;
    // Help works on top of dialogs too (it opens at the dialog's topic).
    if ((anyModalOpen() && lookupKey("global", key) !== "help.contents") || contextMenuOpen() || phoneSheet.get()) return;
    if (paletteOpen.get() && key !== "Ctrl+K") return;
    // The first Esc closes the keyboard cheat sheet (G-07).
    if (key === "Escape" && cheatSheetOpen.get() && !backstageOpen.get()) {
      e.preventDefault();
      e.stopPropagation();
      cheatSheetOpen.set(false);
      return;
    }
    const editable = isEditable(e.target);
    // Esc closes the keyboard cheat sheet first; the next Esc reaches the editor (G-07).
    // A focused text field gets its Esc first (the bubble-phase fallback below closes the sheet if the field didn't use it).
    if (key === "Escape" && cheatSheetOpen.get() && !editable && !document.querySelector(".bs-root")) {
      e.preventDefault();
      e.stopPropagation();
      cheatSheetOpen.set(false);
      return;
    }
    if (editable && fieldOwnsKey(key)) return;
    // Keys go to the pane under the mouse (W draws a wire on the schematic
    // you point at, even if the plot was clicked last).
    const r = routeKey(key);
    if (!r) return;
    e.preventDefault();
    e.stopPropagation();
    if (r.focus) workspace.activate(r.focus.id);
    runDeduped(r.id);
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
  // Esc in a text field that didn't use it (no preventDefault) still closes the cheat sheet.
  const onKeyBubble = (e: KeyboardEvent) => {
    if (e.key !== "Escape" || e.defaultPrevented || !cheatSheetOpen.get() || !isEditable(e.target)) return;
    if (anyModalOpen() || contextMenuOpen() || document.querySelector(".bs-root")) return;
    cheatSheetOpen.set(false);
  };
  window.addEventListener("keydown", onKey, true);
  window.addEventListener("keydown", onKeyBubble);
  for (const t of ["copy", "cut", "paste"] as const) document.addEventListener(t, onClip);
  return () => {
    window.removeEventListener("keydown", onKey, true);
    window.removeEventListener("keydown", onKeyBubble);
    for (const t of ["copy", "cut", "paste"] as const) document.removeEventListener(t, onClip);
  };
}
