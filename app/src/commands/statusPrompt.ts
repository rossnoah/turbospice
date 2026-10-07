/**
 * Status-bar prompt: while a menu item or toolbar button is hovered, the
 * status bar shows what it does (LTspice/MFC put the command's prompt string
 * there). Null when nothing is hovered.
 */
import { Store } from "../util/store";
import { describe, getCommand } from "./registry";

export const statusPrompt = new Store<string | null>(null);

/** Show the description of a command (or a literal text) in the status bar. */
export function promptFor(command: string | null, fallback?: string): void {
  if (!command) {
    statusPrompt.set(fallback ?? null);
    return;
  }
  const text = describe(command) ?? getCommand(command)?.title ?? fallback ?? null;
  statusPrompt.set(text);
}

export function clearPrompt(): void {
  statusPrompt.set(null);
}

/**
 * The recent file a right-click menu was opened on; `recent.*` commands act
 * on it. (Tab commands act on the active tab: right-clicking a tab activates it.)
 */
export const menuTarget: { path: string | null } = { path: null };
