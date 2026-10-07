import { Grid3x3, Keyboard, MousePointer2, Move3d, Search } from "lucide-react";
import { useSyncExternalStore } from "react";
import { CONTEXT_LABELS } from "../commands/registry";
import { SchematicController } from "../schematic/controller";
import { ProblemsIndicator } from "../schematic/ProblemsPanel";
import { settings } from "../settings/settings";
import { useEmitter, useStore } from "../util/store";
import { workspace } from "../workspace/workspace";
import { runDeduped } from "./keyboard";
import { SimStatusSegment } from "./simStatus";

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
      <span className="ts-status-item link" onClick={() => runDeduped("sch.grid")} title="Toggle the grid (Ctrl+G)">
        <Grid3x3 size={12} /> Grid {s.showGrid ? "on" : "off"}
      </span>
      <span className="ts-status-item link" onClick={() => runDeduped("sch.zoomFit")} title="Zoom to fit (Space)">
        <Search size={12} /> {zoom}%
      </span>
    </>
  );
}

export function StatusBar() {
  useEmitter(workspace.changed);
  const s = useStore(settings);
  const doc = workspace.activeDoc();
  return (
    <div className="ts-statusbar">
      {doc instanceof SchematicController ? (
        <SchematicStatus key={doc.id} doc={doc} />
      ) : (
        <>
          <span className="ts-status-item grow mono">{doc?.statusText() || (doc ? "" : "Ready")}</span>
          {doc && <span className="ts-status-item">{CONTEXT_LABELS[doc.context]}</span>}
        </>
      )}
      <SimStatusSegment />
      <span className="ts-status-item link" onClick={() => runDeduped("app.keymap")} title="Keyboard shortcuts">
        <Keyboard size={13} /> {s.keymapPreset === "default" ? "LTspice 26 keys" : "LTspice classic keys"}
      </span>
    </div>
  );
}
