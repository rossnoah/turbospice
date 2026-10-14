/**
 * Chrome around the schematic canvas: the mode hint (shown in the status
 * bar) and the zoom controls in the corner.
 */
import { Maximize, Minus, Plus, Undo2, ZoomIn } from "lucide-react";
import { useSyncExternalStore, type JSX } from "react";
import { formatKey, keysFor } from "../commands/keymap";
import { executeCommand } from "../commands/registry";
import type { SchematicController } from "./controller";
import { modeHint } from "./modeHint";
import { platformText } from "../commands/platformText";

const keyOf = (cmd: string) => {
  const k = keysFor(cmd, "schematic")[0];
  return k ? formatKey(k) : "";
};

function useRepaintSnapshot<T extends string | number | boolean>(doc: SchematicController, get: () => T): T {
  return useSyncExternalStore(
    (fn) => {
      const a = doc.repaintRequested.subscribe(fn);
      const b = doc.changed.subscribe(fn);
      return () => {
        a();
        b();
      };
    },
    get,
    get,
  );
}

/**
 * The current tool's hint ("Click to start · Esc to exit") for the status
 * bar, the one place it is shown. Empty in the default Select mode: the bar
 * doesn't change as the mouse moves.
 */
export function ModeHint({ doc }: { doc: SchematicController }): JSX.Element {
  const hint = useRepaintSnapshot(doc, () => {
    const info = doc.editor.modeInfo();
    if (info.kind === "none" && !doc.probing()) return "";
    // A document kind may describe its modes itself (the symbol editor does).
    const own = (doc as { modeHintOverride?: (key: (cmd: string) => string) => ReturnType<typeof modeHint> }).modeHintOverride;
    return platformText((own ? own.call(doc, keyOf) : modeHint(info, keyOf, doc.probing())).hint);
  });
  return (
    <span className="ts-status-item grow sch-mode-hint" role="status" aria-live="polite">
      {hint}
    </span>
  );
}

/** Zoom out / % / zoom in / fit, bottom-right of the canvas. */
export function ZoomControls({ doc }: { doc: SchematicController }): JSX.Element {
  const pct = useRepaintSnapshot(doc, () => Math.round(doc.view.scale * 100));
  const fitCmd = doc.kind === "symbol" ? "sym.zoomFit" : "sch.zoomFit";
  const backCmd = doc.kind === "symbol" ? "sym.zoomBack" : "sch.zoomBack";
  const areaCmd = doc.kind === "symbol" ? "sym.zoomArea" : "sch.zoomArea";
  return (
    <div className="sch-zoom" role="toolbar" aria-label="Zoom">
      <button onClick={() => doc.zoomBy(1 / 1.25)} title="Zoom out (scroll down)" aria-label="Zoom out">
        <Minus size={14} />
      </button>
      <span className="pct" title="Zoom level">{pct}%</span>
      <button onClick={() => doc.zoomBy(1.25)} title="Zoom in (scroll up)" aria-label="Zoom in">
        <Plus size={14} />
      </button>
      <span className="sep" />
      <button onClick={() => executeCommand(areaCmd)} title={`Zoom to rectangle (${keyOf(areaCmd) || "Z"})`} aria-label="Zoom to rectangle">
        <ZoomIn size={14} />
      </button>
      <button onClick={() => executeCommand(backCmd)} title={`Zoom back (${keyOf(backCmd) || "Shift+Z"})`} aria-label="Zoom back" disabled={!doc.canZoomBack()}>
        <Undo2 size={14} />
      </button>
      <button onClick={() => executeCommand(fitCmd)} title={`Zoom to fit (${keyOf(fitCmd) || "Space"})`} aria-label="Zoom to fit">
        <Maximize size={14} />
      </button>
    </div>
  );
}
