/**
 * Central command registry. Menus, toolbar buttons, keyboard shortcuts and
 * the command palette all invoke commands by id, so everything a user can do
 * is reachable (and rebindable) in one place.
 */
import type { LucideIcon } from "lucide-react";
import { Emitter } from "../util/store";
import { DESCRIPTIONS } from "./descriptions";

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
  /**
   * One sentence, in our own words, saying what the command does. Shown in
   * rich tooltips, the status bar while a menu item is hovered, and the
   * palette. Falls back to the central table in `descriptions.ts`.
   */
  description?: string;
  /** Icon colour override (CSS colour); otherwise `iconStyle()` picks one by id. */
  iconColor?: string;
}

const commands = new Map<string, CommandDef>();
export const commandsChanged = new Emitter();
/**
 * Fires after any command runs (and again when an async command settles), so
 * views that show enabled/checked state can refresh even when the state lives
 * in a store they don't subscribe to.
 */
export const commandRan = new Emitter();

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

/** The command's one-line description (its own, else the central table). */
let describeFilter: (text: string) => string = (t) => t;

/** Set how descriptions are shown (platformText installs platform key names). */
export function setDescribeFilter(f: (text: string) => string): void {
  describeFilter = f;
}

export function describe(id: string): string | undefined {
  const d = commands.get(id)?.description ?? DESCRIPTIONS[id];
  return d === undefined ? undefined : describeFilter(d);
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

const runListeners = new Set<(id: string) => void>();

/** Hear each command as it runs (analytics). */
export function onCommandRun(fn: (id: string) => void): () => void {
  runListeners.add(fn);
  return () => runListeners.delete(fn);
}

export function executeCommand(id: string): boolean {
  const c = commands.get(id);
  if (!c || !isEnabled(id)) return false;
  for (const l of runListeners) l(id);
  const r = c.run();
  if (r instanceof Promise) {
    r.catch((e) => console.error(`command ${id} failed`, e)).finally(() => commandRan.emit());
  }
  commandRan.emit();
  return true;
}
