/**
 * Live agent attach, webview side. The app's Rust side serves `tspice mcp`
 * clients on a local socket (`src-tauri/src/agent.rs`) and turns their tool
 * calls into `agent-request` events; this module carries them out on the
 * open documents with the editor's own commands and answers with
 * `agent_reply`. Agent edits are ordinary undo steps labelled "Agent: …".
 *
 * Requests (see `crates/tspice-mcp/src/live.rs`): snapshot, open, close,
 * apply, save, undo, redo, run, plot.
 */
import { undoDepth, redoDepth } from "@codemirror/commands";
import { isTauri } from "../bridge";
import { parseSchematic, schematicText } from "../bridge/engine";
import { NetlistController } from "../netlist";
import { SchematicController } from "../schematic";
import { addRecentFile, libArgs } from "../settings/settings";
import { Store } from "../util/store";
import { WaveformController } from "../waveform";
import { isFloatWindow } from "../workspace/float";
import type { DocController } from "../workspace/types";
import { workspace } from "../workspace/workspace";
import { agentKind, errorText, keepIds } from "./agentOps";
import { createController } from "./documents";
import { plotForAgent, runForAgent, sourceDocOf } from "./simulate";

/** Number of connected agents. */
export const agentConnections = new Store<number>(0);

interface AgentRequest {
  id: number;
  method: string;
  params: Record<string, unknown>;
}

interface Step {
  label: string;
  text: string;
}

/** Documents an agent can see: editable sources and results, not block-instance views or symbols. */
function visible(d: DocController): boolean {
  if (d instanceof SchematicController) return d.kind === "schematic" && !d.instance;
  return d instanceof NetlistController || d instanceof WaveformController;
}

function docByKey(key: unknown): DocController {
  const d = typeof key === "string" ? workspace.docs.get(key) : undefined;
  if (!d) throw new Error("that document is no longer open in the app");
  return d;
}

function undoState(d: DocController): { canUndo: boolean; canRedo: boolean } {
  if (d instanceof SchematicController) return { canUndo: d.canUndo(), canRedo: d.canRedo() };
  if (d instanceof NetlistController) return { canUndo: undoDepth(d.view.state) > 0, canRedo: redoDepth(d.view.state) > 0 };
  return { canUndo: false, canRedo: false };
}

async function snapshot() {
  const docs = await Promise.all(
    workspace
      .allDocs()
      .filter(visible)
      .map(async (d) => {
        const text = d instanceof SchematicController ? await schematicText(d.schematic) : d instanceof NetlistController ? d.text() : null;
        return {
          key: d.id,
          path: d.path,
          kind: agentKind(d.kind),
          dirty: d.isDirty(),
          ...undoState(d),
          text,
          readOnly: d instanceof NetlistController && d.readOnly,
        };
      }),
  );
  // A results view stands for the design it came from, as after a headless run.
  const active = workspace.activeDoc();
  const src = sourceDocOf(active);
  const shown = src && visible(src) ? src : active && visible(active) ? active : null;
  return { active: shown?.id ?? null, lib: libArgs(), docs };
}

async function open(path: string): Promise<{ key: string }> {
  const existing = workspace.findByPath(path);
  if (existing) {
    workspace.activate(existing.id);
    return { key: existing.id };
  }
  const doc = await createController(path);
  workspace.open(doc);
  addRecentFile(path);
  return { key: doc.id };
}

/** Commit each step as its own undo entry. */
async function apply(doc: DocController, steps: Step[]): Promise<void> {
  if (doc instanceof SchematicController && doc.kind === "schematic") {
    // Something the user was moving or placing is dropped, as Undo does.
    if (doc.editor.hasFloat()) doc.editor.escape();
    for (const s of steps) doc.commit(keepIds(doc.schematic, await parseSchematic(s.text)), s.label);
    return;
  }
  if (doc instanceof NetlistController && !doc.readOnly) {
    for (const s of steps) {
      const v = doc.view;
      if (v.state.doc.toString() !== s.text) v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: s.text }, userEvent: "input.agent" });
    }
    return;
  }
  throw new Error(`${doc.title()} can't be edited`);
}

async function saveIn(doc: DocController, path?: string | null): Promise<string> {
  const target = path || doc.path;
  if (!target) throw new Error(`${doc.title()} has no file yet: give a path to save it`);
  await doc.save(target);
  addRecentFile(target);
  return target;
}

async function undoRedo(doc: DocController, redo: boolean, save: boolean): Promise<{ label: string | null; saved: string | null }> {
  const { canUndo, canRedo } = undoState(doc);
  if (!(redo ? canRedo : canUndo)) return { label: null, saved: null };
  let label = "edit";
  if (doc instanceof SchematicController) {
    label = (redo ? doc.redoLabel() : doc.undoLabel()) || label;
    if (redo) doc.redo();
    else doc.undo();
  } else if (doc instanceof NetlistController) {
    if (redo) doc.redo();
    else doc.undo();
  }
  const saved = save && doc.path ? await saveIn(doc) : null;
  return { label, saved };
}

async function handle(req: AgentRequest): Promise<unknown> {
  const p = req.params ?? {};
  switch (req.method) {
    case "snapshot":
      return snapshot();
    case "open":
      return open(String(p.path ?? ""));
    case "close":
      workspace.close(docByKey(p.key).id);
      return {};
    case "apply": {
      const doc = docByKey(p.key);
      await apply(doc, (p.steps as Step[]) ?? []);
      return { saved: p.save ? await saveIn(doc) : null };
    }
    case "save":
      return { path: await saveIn(docByKey(p.key), (p.path as string | null) ?? null) };
    case "undo":
    case "redo":
      return undoRedo(docByKey(p.key), req.method === "redo", !!p.save);
    case "run":
      return runForAgent(docByKey(p.key));
    case "plot": {
      const sigs = Array.isArray(p.signals) ? p.signals.map(String) : typeof p.signals === "string" ? [p.signals] : [];
      return { errors: plotForAgent(docByKey(p.key), sigs) };
    }
    default:
      throw new Error(`unknown request ${req.method}`);
  }
}

/** Serve agent requests in the main window. Returns a stop function. */
export async function startAgentBridge(): Promise<() => void> {
  if (!isTauri || isFloatWindow) return () => undefined;
  const { invoke } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const offs = [
    await listen<AgentRequest>("agent-request", (ev) => {
      const { id } = ev.payload;
      handle(ev.payload).then(
        (result) => invoke("agent_reply", { id, result: result ?? null }),
        (e: unknown) => invoke("agent_reply", { id, error: errorText(e) }),
      );
    }),
    await listen<number>("agent-status", (ev) => agentConnections.set(ev.payload)),
  ];
  agentConnections.set(await invoke<number>("agent_status").catch(() => 0));
  return () => offs.forEach((o) => o());
}

export const __test = { handle };
