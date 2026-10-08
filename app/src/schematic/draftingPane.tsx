/**
 * Schematic Drafting settings (P1-14), after LTspice's Drafting Options page:
 * pin shorts, auto-scroll, anchors, unconnected pins, grid, orthogonal wires
 * and stretch, cutting angled wires, undo depth, wheel direction and cursor
 * style, plus the two Office/LTspice choices (right-click on a part, drag on
 * empty space). Shown as a pane of Settings when the shell has a pane
 * registry, and as its own dialog from Tools > Drafting Options.
 */
import { RotateCcw } from "lucide-react";
import type { JSX } from "react";
import { settings, updateSettings } from "../settings/settings";
import { Dialog, openModal } from "../ui/modal";
import { useStore } from "../util/store";
import { resetDraftingPrefs, setViewPrefs, viewPrefs, type CursorStyle, type DragEmpty, type RightClickPart, type SchematicViewPrefs } from "./prefs";
import { platformText } from "../commands/platformText";

type BoolKey = { [K in keyof SchematicViewPrefs]: SchematicViewPrefs[K] extends boolean ? K : never }[keyof SchematicViewPrefs];

const CHECKS: { key: BoolKey; label: string; hint: string }[] = [
  { key: "allowPinShorts", label: "Allow direct component pin shorts", hint: "Keep a wire drawn straight through a part instead of cutting it so the part is in series." },
  { key: "autoScroll", label: "Automatically scroll the view", hint: "Scroll when the mouse nears the edge while wiring, moving or selecting." },
  { key: "anchors", label: "Mark text justification anchor points", hint: "Draw a small circle at the point each text is justified to." },
  { key: "unconnPins", label: "Mark unconnected pins", hint: "Draw a small square on every pin with nothing attached." },
  { key: "orthoWires", label: "Orthogonal snap wires", hint: "Draw wires as horizontal and vertical segments. Hold Ctrl to toggle while drawing." },
  { key: "orthoStretch", label: "Ortho stretch mode", hint: "Keep wires horizontal and vertical while stretching. Hold Ctrl to toggle while dragging." },
  { key: "cutAngledWires", label: "Cut angled wires during stretch", hint: "In Stretch, clicking along an angled wire breaks it in two there." },
  { key: "reverseWheel", label: "Reverse mouse-wheel zoom", hint: "Rolling the wheel towards you zooms in instead of out." },
];

export function DraftingPane(): JSX.Element {
  const p = useStore(viewPrefs);
  const s = useStore(settings);
  return (
    <div className="sch-drafting">
      <h3>Drafting</h3>
      {CHECKS.slice(0, 4).map((c) => (
        <label key={c.key} className="ts-check" title={platformText(c.hint)}>
          <input type="checkbox" checked={p[c.key]} onChange={(e) => setViewPrefs({ [c.key]: e.target.checked })} />
          {c.label}
        </label>
      ))}
      <label className="ts-check" title="Show grid dots on new and open schematics.">
        <input type="checkbox" checked={s.showGrid} onChange={(e) => updateSettings({ showGrid: e.target.checked })} />
        Show schematic grid points
      </label>
      <h3>Wires</h3>
      {CHECKS.slice(4, 7).map((c) => (
        <label key={c.key} className="ts-check" title={platformText(c.hint)}>
          <input type="checkbox" checked={p[c.key]} onChange={(e) => setViewPrefs({ [c.key]: e.target.checked })} />
          {c.label}
        </label>
      ))}
      <h3>Mouse</h3>
      <label className="ts-check" title={CHECKS[7].hint}>
        <input type="checkbox" checked={p.reverseWheel} onChange={(e) => setViewPrefs({ reverseWheel: e.target.checked })} />
        {CHECKS[7].label}
      </label>
      <div className="sch-row">
        <label className="ts-field">
          <span>Right-click on a part</span>
          <select className="ts-input" value={p.rightClickPart} onChange={(e) => setViewPrefs({ rightClickPart: e.target.value as RightClickPart })}>
            <option value="ltspice">Edit it (like LTspice)</option>
            <option value="menu">Show a menu</option>
          </select>
        </label>
        <label className="ts-field">
          <span>Drag on empty space</span>
          <select className="ts-input" value={p.dragEmpty} onChange={(e) => setViewPrefs({ dragEmpty: e.target.value as DragEmpty })}>
            <option value="pan">Pan the view</option>
            <option value="select">Select with a box</option>
          </select>
        </label>
      </div>
      <div className="sch-row">
        <label className="ts-field">
          <span>Cursor while editing</span>
          <select className="ts-input" value={p.cursorStyle} onChange={(e) => setViewPrefs({ cursorStyle: e.target.value as CursorStyle })}>
            <option value="crosshair">Small cross</option>
            <option value="fullCrosshair">Full-screen cross-hair</option>
            <option value="arrow">Arrow</option>
          </select>
        </label>
        <label className="ts-field">
          <span>Undo history size</span>
          <input
            className="ts-input"
            type="number"
            min={10}
            max={5000}
            value={p.undoDepth}
            onChange={(e) => {
              const n = Number(e.target.value);
              if (Number.isFinite(n) && n >= 1) setViewPrefs({ undoDepth: Math.min(5000, Math.round(n)) });
            }}
          />
        </label>
      </div>
      <p className="ts-hint">Shift+right-click always shows the menu. Shift+drag on empty space always draws a selection box.</p>
      <button className="ts-btn" onClick={() => resetDraftingPrefs()}>
        <RotateCcw size={13} /> Reset drafting options
      </button>
    </div>
  );
}

/** Tools > Drafting Options… as a dialog of its own. */
export function openDraftingOptions(): Promise<void> {
  return openModal<void>((close) => (
    <Dialog
      title="Drafting options"
      onClose={() => close()}
      width={560}
      footer={
        <button className="ts-btn primary" onClick={() => close()}>
          Close
        </button>
      }
    >
      <DraftingPane />
    </Dialog>
  ));
}
