import { CheckCircle2, Keyboard, Loader2, XCircle } from "lucide-react";
import { useEffect, useState } from "react";
import { basename } from "../bridge";
import { CONTEXT_LABELS } from "../commands/registry";
import { SchematicController } from "../schematic/controller";
import { ProblemsIndicator } from "../schematic/ProblemsPanel";
import { settings } from "../settings/settings";
import { useEmitter, useStore } from "../util/store";
import { workspace } from "../workspace/workspace";
import { runDeduped } from "./keyboard";
import { simState } from "./simulate";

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
      <span className="ts-status-item running" title="Alt+S stops the simulation">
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
      <span className="ts-status-item ok link" onClick={() => runDeduped("view.log")} title="Show the log (Ctrl+L)">
        <CheckCircle2 size={13} /> Done in {(s.last.elapsedMs / 1000).toFixed(2)} s{by}
      </span>
    ) : (
      <span className="ts-status-item err" onClick={() => runDeduped("view.log")} title={s.last.message ?? "Show the log"}>
        <XCircle size={13} /> Simulation failed{by}
      </span>
    );
  }
  return null;
}

export function StatusBar() {
  useEmitter(workspace.changed);
  const s = useStore(settings);
  const doc = workspace.activeDoc();
  return (
    <div className="ts-statusbar">
      <span className="ts-status-item grow mono">{doc?.statusText() || (doc ? "" : "Ready")}</span>
      <SimIndicator />
      {doc instanceof SchematicController && <ProblemsIndicator doc={doc} />}
      {doc && <span className="ts-status-item">{CONTEXT_LABELS[doc.context]}</span>}
      <span className="ts-status-item link" onClick={() => runDeduped("app.keymap")} title="Keyboard shortcuts">
        <Keyboard size={13} /> {s.keymapPreset === "default" ? "LTspice 26 keys" : "LTspice classic keys"}
      </span>
    </div>
  );
}
