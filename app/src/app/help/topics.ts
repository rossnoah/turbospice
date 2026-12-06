/**
 * TurboSpice's own help: short topics written from scratch for this app
 * (clean-room: no vendor help text), plus one generated topic per SPICE dot
 * command from our directive notes (netlist/spiceDocText.ts) and syntax
 * catalog.
 */
import { DOT_COMMAND_DOCS } from "../../netlist/spiceDocText";
import { resolveCommand, spiceCatalog } from "../../netlist/spiceAssist";
import { GUIDE, type HelpTopic } from "./guide";

export type { HelpTopic } from "./guide";

function directiveTopics(): HelpTopic[] {
  return spiceCatalog.dotCommands.map((c) => {
    const doc = DOT_COMMAND_DOCS[c.name] ?? "";
    return {
      id: `dot:${c.name}`,
      title: c.name,
      group: "Directives" as const,
      keywords: c.aliases.join(" "),
      body: [doc, ...c.syntax.map((s) => "`" + s + "`")].filter(Boolean),
    };
  });
}

let cache: HelpTopic[] | null = null;

export function helpTopics(): HelpTopic[] {
  cache ??= [...GUIDE, ...directiveTopics()];
  return cache;
}

export function findTopic(id: string): HelpTopic | undefined {
  return helpTopics().find((t) => t.id === id);
}

/** The help topic for a word under focus (`.tran`, `.TRAN 1m`, `tran`). */
export function topicForDirective(text: string): HelpTopic | undefined {
  const m = /^\s*[!;]?\s*(\.[a-z]+)/i.exec(text);
  if (!m) return undefined;
  const cmd = resolveCommand(m[1].toLowerCase());
  return cmd ? findTopic(`dot:${cmd.name}`) : undefined;
}

/** Help topics for open dialogs, by dialog title. */
const DIALOG_TOPICS: [RegExp, string][] = [
  [/analysis|simulation command/i, "dot:.tran"],
  [/settings/i, "settings"],
  [/print/i, "printing"],
  [/keyboard/i, "keyboard"],
  [/component|part|symbol/i, "parts"],
  [/ai assistant|mcp/i, "ai"],
  [/trace/i, "waveforms"],
];

export function topicForDialog(title: string): HelpTopic | undefined {
  const hit = DIALOG_TOPICS.find(([re]) => re.test(title));
  return hit ? findTopic(hit[1]) : undefined;
}

export function searchTopics(q: string): HelpTopic[] {
  const s = q.trim().toLowerCase();
  if (!s) return helpTopics();
  return helpTopics().filter((t) => `${t.title} ${t.keywords ?? ""} ${t.body.join(" ")}`.toLowerCase().includes(s));
}
