import { Bot, Grid3x3, Keyboard, MousePointer2, Move3d, Search } from "lucide-react";
import { agentConnections } from "./agent";
import { useSyncExternalStore } from "react";
import { profileInfo } from "../commands/presets";
import { CONTEXT_LABELS, executeCommand } from "../commands/registry";
import { SchematicController } from "../schematic/controller";
import { ProblemsIndicator } from "../schematic/ProblemsPanel";
import { ModeHint } from "../schematic/ViewChrome";
import { settings } from "../settings/settings";
import { formatKey, keysFor } from "../commands/keymap";
import { statusPrompt } from "../commands/statusPrompt";
import { useEmitter, useStore } from "../util/store";
import { workspace } from "../workspace/workspace";
import { runDeduped } from "./keyboard";
import { SimStatusSegment } from "./simStatus";

/** A tooltip with the key really bound to a command (it changes with the keymap). */
function keyTitle(text: string, command: string): string {
  const k = keysFor(command, "schematic")[0];
  return k ? `${text} (${formatKey(k)})` : text;
}

function SchematicStatus({ doc }: { doc: SchematicController }) {
  const s = useStore(settings);
  const zoom = useSyncExternalStore(doc.repaintRequested.subscribe, () => Math.round(doc.view.scale * 100));
  const info = doc.editor.modeInfo();
  const c = doc.editor.cursorPoint();
  const sel = doc.editor.selection();
  const hover = doc.statusText();
  const showHover = hover && !hover.startsWith(doc.editor.modeLabel());
  return (
    <>
      <span
        className={`ts-status-item mode${info.kind !== "none" ? " active link" : ""}`}
        title={info.kind !== "none" ? "Click or press Esc to leave this mode" : "Current tool"}
        onClick={info.kind !== "none" ? () => executeCommand("sch.escape") : undefined}
      >
        <MousePointer2 size={12} /> {info.kind === "none" ? "Select" : info.label}
      </span>
      <span className="ts-status-item mono coords" title="Cursor position (schematic units)">
        <Move3d size={12} /> {c ? `${c.x}, ${c.y}` : "—"}
      </span>
      <ModeHint doc={doc} hover={showHover ? hover : ""} />
      <span className="ts-status-item">{sel ? `1 ${sel.kind} selected` : "No selection"}</span>
      <ProblemsIndicator doc={doc} />
      <span className="ts-status-item link" onClick={() => runDeduped("sch.grid")} title={keyTitle("Toggle the grid", "sch.grid")}>
        <Grid3x3 size={12} /> Grid {s.showGrid ? "on" : "off"}
      </span>
      <span className="ts-status-item link" onClick={() => runDeduped("sch.zoomFit")} title={keyTitle("Zoom to fit", "sch.zoomFit")}>
        <Search size={12} /> {zoom}%
      </span>
    </>
  );
}

/** Shown while an agent is attached over MCP (`tspice mcp` working on this app's documents). */
function AgentIndicator() {
  const n = useStore(agentConnections);
  if (n <= 0) return null;
  return (
    <span className="ts-status-item" title={n > 1 ? `${n} agents attached over MCP` : "An agent is attached over MCP"}>
      <Bot size={12} /> Agent connected
    </span>
  );
}

export function StatusBar() {
  useEmitter(workspace.changed);
  const s = useStore(settings);
  const prompt = useStore(statusPrompt);
  const doc = workspace.activeDoc();
  return (
    <div className="ts-statusbar">
      {prompt ? (
        // A hovered menu item or button: say what it does (LTspice's status prompts).
        <span className="ts-status-item grow ts-status-prompt" role="status">
          {prompt}
        </span>
      ) : doc instanceof SchematicController ? (
        <SchematicStatus key={doc.id} doc={doc} />
      ) : (
        <>
          <span className="ts-status-item grow">{doc?.statusText() || (doc ? "" : "Ready")}</span>
          {doc && <span className="ts-status-item">{CONTEXT_LABELS[doc.context]}</span>}
        </>
      )}
      <SimStatusSegment />
      <AgentIndicator />
      <span className="ts-status-item link" onClick={() => runDeduped("app.keymap")} title="Keyboard shortcuts">
        <Keyboard size={13} /> {profileInfo(s.keymapPreset).label} keys
      </span>
    </div>
  );
}
