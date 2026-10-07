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
    return (
      <span className="ts-status-item running">
        <Loader2 size={13} className="spin" /> Simulating {s.source ? basename(s.source) : ""} ·{" "}
        {((Date.now() - s.startedAt) / 1000).toFixed(1)} s
      </span>
    );
  }
  if (s.last) {
    return s.last.ok ? (
      <span className="ts-status-item ok">
        <CheckCircle2 size={13} /> Done in {(s.last.elapsedMs / 1000).toFixed(2)} s
      </span>
    ) : (
      <span className="ts-status-item err" onClick={() => runDeduped("view.log")}>
        <XCircle size={13} /> Simulation failed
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
