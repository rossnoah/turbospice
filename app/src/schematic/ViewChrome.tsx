/**
 * Chrome around the schematic canvas: the mode/hint bar above it, the
 * empty-state card on blank sheets and the zoom controls in the corner.
 */
import { Cpu, FolderOpen, Maximize, Minus, MousePointer2, Plus, Spline, Undo2, ZoomIn } from "lucide-react";
import { useSyncExternalStore, type JSX } from "react";
import { formatKey, keysFor } from "../commands/keymap";
import { executeCommand } from "../commands/registry";
import { useEmitter } from "../util/store";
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

/** "Wire · Click to start a wire…" above the canvas. */
export function ModeBar({ doc }: { doc: SchematicController }): JSX.Element {
  const text = useRepaintSnapshot(doc, () => {
    // A document kind may describe its modes itself (the symbol editor does).
    const own = (doc as { modeHintOverride?: (key: (cmd: string) => string) => ReturnType<typeof modeHint> }).modeHintOverride;
    const h = own ? own.call(doc, keyOf) : modeHint(doc.editor.modeInfo(), keyOf, doc.probing());
    return `${h.active ? 1 : 0}\u0000${h.mode}\u0000${platformText(h.hint)}`;
  });
  const [active, mode, hint] = text.split("\u0000");
  const on = active === "1";
  return (
    <div className={`sch-modebar${on ? " active" : ""}`} role="status" aria-live="polite">
      <span className="sch-mode-badge">{on ? null : <MousePointer2 size={12} />}{mode}</span>
      <span className="sch-mode-hint">{hint}</span>
      {on && (
        <button className="sch-mode-exit" onClick={() => executeCommand("sch.escape")} title="Leave this mode (Esc)">
          Done <kbd>Esc</kbd>
        </button>
      )}
    </div>
  );
}

/** Shown on a blank schematic: the first things to do, with their keys. */
export function EmptyState({ doc }: { doc: SchematicController }): JSX.Element | null {
  useEmitter(doc.changed);
  const busy = useRepaintSnapshot(doc, () => doc.editor.modeKind !== "none");
  if (!doc.isEmpty() || busy) return null;
  const Action = ({ icon: Icon, label, sub, cmd }: { icon: typeof Cpu; label: string; sub: string; cmd: string }) => (
    <button className="sch-empty-action" onClick={() => executeCommand(cmd)}>
      <Icon size={22} strokeWidth={1.6} />
      <span className="t">
        <b>{label}</b>
        <small>{sub}</small>
      </span>
      {keyOf(cmd) && <kbd>{keyOf(cmd)}</kbd>}
    </button>
  );
  return (
    <div className="sch-empty">
      <div className="sch-empty-card">
        <h2>This schematic is empty</h2>
        <p>Start by placing parts and connecting them with wires, or open a ready-made circuit to explore.</p>
        <Action icon={Cpu} label="Place a component" sub="Search the symbol library (or drag one from Components)" cmd="sch.component" />
        <Action icon={Spline} label="Draw a wire" sub="Click to start, click to add corners, Esc to finish" cmd="sch.wire" />
        <Action icon={FolderOpen} label="Open an example" sub="An RC low-pass filter, ready to simulate" cmd="file.example" />
      </div>
    </div>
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
