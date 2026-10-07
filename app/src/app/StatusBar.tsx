import { CheckCircle2, Grid3x3, Keyboard, Loader2, MousePointer2, Move3d, Search, XCircle } from "lucide-react";
import { useEffect, useState, useSyncExternalStore } from "react";
import { basename } from "../bridge";
import { CONTEXT_LABELS } from "../commands/registry";
import { SchematicController } from "../schematic/controller";
import { ProblemsIndicator } from "../schematic/ProblemsPanel";
import { settings } from "../settings/settings";
import { formatKey, keysFor } from "../commands/keymap";
import { statusPrompt } from "../commands/statusPrompt";
import { useEmitter, useStore } from "../util/store";
import { workspace } from "../workspace/workspace";
import { runDeduped } from "./keyboard";
import { simState } from "./simulate";

/** A tooltip with the key really bound to a command (it changes with the keymap). */
function keyTitle(text: string, command: string): string {
  const k = keysFor(command, "schematic")[0];
  return k ? `${text} (${formatKey(k)})` : text;
}

function SimIndicator() {
  const s = useStore(simState);
  const [, tick] = useState(0);
  useEffect(() => {
    if (!s.running) return;
    const iv = setInterval(() => tick((x) => x + 1), 200);
    return () => clearInterval(iv);
  }, [s.running]);
  if (s.running) {
    const pct = s.progress === null ? null : Math.round(Math.max(0, Math.min(1, s.progress)) * 100);
    return (
      <span className="ts-status-item running" title={keyTitle("Stop the simulation", "sim.stop")}>
        <Loader2 size={13} className="spin" /> Simulating {s.source ? basename(s.source) : ""}
        {pct !== null && (
          <span className="ts-progress" role="progressbar" aria-valuenow={pct} aria-valuemin={0} aria-valuemax={100}>
            <span style={{ width: `${pct}%` }} />
          </span>
        )}
        {pct !== null ? `${pct}% · ` : "· "}
        {((Date.now() - s.startedAt) / 1000).toFixed(1)} s
        <button className="ts-status-stop" onClick={() => runDeduped("sim.stop")} aria-label="Stop simulation">
          Stop
        </button>
      </span>
    );
  }
  if (s.last) {
    const by = s.last.engine === "external" ? " (external)" : "";
    return s.last.ok ? (
      <span className="ts-status-item ok link" onClick={() => runDeduped("view.panelLog")} title="Show the log">
        <CheckCircle2 size={13} /> Done in {(s.last.elapsedMs / 1000).toFixed(2)} s{by}
      </span>
    ) : (
      <span className="ts-status-item err link" onClick={() => runDeduped("view.panelLog")} title={s.last.message ?? "Show the log"}>
        <XCircle size={13} /> Simulation failed{by}
      </span>
    );
  }
  return <span className="ts-status-item dim">Not simulated</span>;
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
      <span className={`ts-status-item mode${info.kind !== "none" ? " active" : ""}`} title="Current tool (Esc returns to Select)">
        <MousePointer2 size={12} /> {info.kind === "none" ? "Select" : info.label}
      </span>
      <span className="ts-status-item mono coords" title="Cursor position (schematic units)">
        <Move3d size={12} /> {c ? `${c.x}, ${c.y}` : "—"}
      </span>
      <span className="ts-status-item grow mono">{showHover ? hover : ""}</span>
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
          <span className="ts-status-item grow mono">{doc?.statusText() || (doc ? "" : "Ready")}</span>
          {doc && <span className="ts-status-item">{CONTEXT_LABELS[doc.context]}</span>}
        </>
      )}
      <SimIndicator />
      <span className="ts-status-item link" onClick={() => runDeduped("app.keymap")} title="Keyboard shortcuts">
        <Keyboard size={13} /> {s.keymapPreset === "default" ? "LTspice 26 keys" : "LTspice classic keys"}
      </span>
    </div>
  );
}
