/**
 * Central command registry. Menus, toolbar buttons, keyboard shortcuts and
 * the command palette all invoke commands by id, so everything a user can do
 * is reachable (and rebindable) in one place.
 */
import type { LucideIcon } from "lucide-react";
import { Emitter } from "../util/store";

/** Where a command (or binding) applies. `global` works everywhere. */
export type Context = "global" | "schematic" | "symbol" | "waveform" | "netlist";

export const CONTEXTS: Context[] = ["global", "schematic", "symbol", "waveform", "netlist"];

export const CONTEXT_LABELS: Record<Context, string> = {
  global: "Global",
  schematic: "Schematic editor",
  symbol: "Symbol editor",
  waveform: "Waveform viewer",
  netlist: "Netlist editor",
};

export interface CommandDef {
  id: string;
  title: string;
  category: string;
  /** The editor this command acts on. Global commands run anywhere. */
  context: Context;
  icon?: LucideIcon;
  /** Extra search words for the palette. */
  keywords?: string;
  run: () => void | Promise<void>;
  enabled?: () => boolean;
  checked?: () => boolean;
  /** Hide from the command palette (e.g. internal Escape handling). */
  hidden?: boolean;
}

const commands = new Map<string, CommandDef>();
export const commandsChanged = new Emitter();

export function registerCommands(defs: CommandDef[]): () => void {
  for (const d of defs) commands.set(d.id, d);
  commandsChanged.emit();
  return () => {
    for (const d of defs) if (commands.get(d.id) === d) commands.delete(d.id);
    commandsChanged.emit();
  };
}

export function getCommand(id: string): CommandDef | undefined {
  return commands.get(id);
}

export function allCommands(): CommandDef[] {
  return [...commands.values()];
}

export function isEnabled(id: string): boolean {
  const c = commands.get(id);
  if (!c) return false;
  try {
    return c.enabled ? c.enabled() : true;
  } catch {
    return false;
  }
}

export function executeCommand(id: string): boolean {
  const c = commands.get(id);
  if (!c || !isEnabled(id)) return false;
  const r = c.run();
  if (r instanceof Promise) r.catch((e) => console.error(`command ${id} failed`, e));
  return true;
}
