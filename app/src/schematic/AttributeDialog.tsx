/**
 * Attribute editor for a placed symbol. The common view edits the netlist
 * attributes with a visibility toggle each (a hidden window is written as
 * size 0, LTspice's convention); the "all" view is a raw key/value table.
 */
import { useState } from "react";
import { Plus, X } from "lucide-react";
import { ATTR_IDS, getAttr, setAttr, type AttrWindow, type SymbolDef, type SymbolInstance } from "../model/schematic";
import { Dialog } from "../ui/modal";
import { effectiveWindows, windowVisible } from "./scene";

export const COMMON_ATTRS = ["InstName", "Value", "Value2", "SpiceLine", "SpiceLine2", "SpiceModel"] as const;

export interface AttributeEdit {
  attrs: [string, string][];
  windows: AttrWindow[];
}

interface Row {
  key: string;
  value: string;
  visible: boolean;
  /** Value comes from the symbol default (not stored on the instance). */
  inherited: boolean;
}

function initialRows(inst: SymbolInstance, def: SymbolDef | null | undefined): Row[] {
  const wins = effectiveWindows(inst, def);
  return COMMON_ATTRS.map((key) => {
    const own = getAttr(inst.attrs, key);
    const dflt = def ? getAttr(def.attrs, key) : undefined;
    const w = wins.find((x) => x.id === ATTR_IDS[key]);
    return { key, value: own ?? dflt ?? "", visible: !!w && windowVisible(w), inherited: own === undefined };
  });
}

/** Local position for a newly shown window: below the lowest visible one. */
function newWindowPos(wins: AttrWindow[]): { x: number; y: number; just: string } {
  const vis = wins.filter(windowVisible);
  if (!vis.length) return { x: 36, y: 0, just: "Left" };
  const low = vis.reduce((a, b) => (b.y > a.y ? b : a));
  const vertical = low.just.toUpperCase().startsWith("V");
  return vertical ? { x: low.x + 28, y: low.y, just: low.just } : { x: low.x, y: low.y + 28, just: low.just };
}

/** Apply the common-view rows to an instance. */
export function applyRows(inst: SymbolInstance, def: SymbolDef | null | undefined, rows: Row[]): AttributeEdit {
  let attrs = inst.attrs.map((a) => [...a] as [string, string]);
  let windows = inst.windows.map((w) => ({ ...w }));
  const initial = initialRows(inst, def);
  rows.forEach((r, i) => {
    const before = initial[i];
    if (r.value !== before.value) attrs = setAttr(attrs, r.key, r.value);
    if (r.visible === before.visible) return;
    const id = ATTR_IDS[r.key];
    const symWin = def?.windows.find((w) => w.id === id);
    windows = windows.filter((w) => w.id !== id);
    if (r.visible) {
      if (!symWin || !windowVisible(symWin)) {
        const pos = newWindowPos(effectiveWindows({ ...inst, windows }, def));
        windows.push({ id, x: pos.x, y: pos.y, just: pos.just, size: 2 });
      }
    } else {
      windows.push({ id, x: 0, y: 0, just: "Left", size: 0 });
    }
  });
  return { attrs, windows };
}

export function AttributeDialog(props: {
  inst: SymbolInstance;
  def: SymbolDef | null | undefined;
  close: (r: AttributeEdit | null) => void;
}) {
  const { inst, def, close } = props;
  const [rows, setRows] = useState<Row[]>(() => initialRows(inst, def));
  const submit = () => close(applyRows(inst, def, rows));
  const prefix = (def && getAttr(def.attrs, "Prefix")) || "";
  const desc = def ? getAttr(def.attrs, "Description") : undefined;
  return (
    <Dialog
      title={`${getAttr(inst.attrs, "InstName") ?? inst.name} — attributes`}
      onClose={() => close(null)}
      onSubmit={submit}
      width={520}
      footer={
        <>
          <button className="ts-btn" onClick={() => close(null)}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={submit}>
            OK
          </button>
        </>
      }
    >
      <div className="sch-attr-meta">
        <span>{inst.name}</span>
        {prefix && <span className="sch-chip">Prefix {prefix}</span>}
        {def === null && <span className="sch-chip warn">symbol not found</span>}
        {desc && <span className="sch-attr-desc">{desc}</span>}
      </div>
      <table className="sch-attr-table">
        <thead>
          <tr>
            <th>Attribute</th>
            <th>Value</th>
            <th title="Show on schematic">Vis.</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((r, i) => (
            <tr key={r.key}>
              <td className="sch-attr-key">{r.key}</td>
              <td>
                <input
                  className="ts-input"
                  value={r.value}
                  autoFocus={r.key === "Value"}
                  aria-label={r.key}
                  onChange={(e) => setRows(rows.map((x, j) => (j === i ? { ...x, value: e.target.value } : x)))}
                />
              </td>
              <td className="sch-attr-vis">
                <input
                  type="checkbox"
                  checked={r.visible}
                  aria-label={`Show ${r.key}`}
                  onChange={(e) => setRows(rows.map((x, j) => (j === i ? { ...x, visible: e.target.checked } : x)))}
                />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </Dialog>
  );
}

/** Raw editor for every instance attribute (Ctrl+right-click). */
export function AllAttributesDialog(props: { inst: SymbolInstance; def: SymbolDef | null | undefined; close: (r: [string, string][] | null) => void }) {
  const { inst, def, close } = props;
  const [rows, setRows] = useState<[string, string][]>(() => inst.attrs.map((a) => [...a] as [string, string]));
  const submit = () => close(rows.filter(([k]) => k.trim() !== "").map(([k, v]) => [k.trim(), v]));
  const defaults = def ? def.attrs.filter(([k]) => !rows.some(([r]) => r.toLowerCase() === k.toLowerCase())) : [];
  return (
    <Dialog
      title={`${getAttr(inst.attrs, "InstName") ?? inst.name} — all attributes`}
      onClose={() => close(null)}
      onSubmit={submit}
      width={600}
      footer={
        <>
          <button className="ts-btn" onClick={() => setRows([...rows, ["", ""]])}>
            <Plus size={14} /> Add
          </button>
          <span style={{ flex: 1 }} />
          <button className="ts-btn" onClick={() => close(null)}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={submit}>
            OK
          </button>
        </>
      }
    >
      <table className="sch-attr-table">
        <thead>
          <tr>
            <th>Key</th>
            <th>Value</th>
            <th />
          </tr>
        </thead>
        <tbody>
          {rows.map(([k, v], i) => (
            <tr key={i}>
              <td>
                <input className="ts-input" value={k} aria-label="key" onChange={(e) => setRows(rows.map((r, j) => (j === i ? [e.target.value, r[1]] : r)))} />
              </td>
              <td>
                <input className="ts-input" value={v} aria-label={`${k} value`} onChange={(e) => setRows(rows.map((r, j) => (j === i ? [r[0], e.target.value] : r)))} />
              </td>
              <td>
                <button className="ts-icon-btn" aria-label={`Remove ${k}`} onClick={() => setRows(rows.filter((_, j) => j !== i))}>
                  <X size={14} />
                </button>
              </td>
            </tr>
          ))}
          {defaults.map(([k, v]) => (
            <tr key={`d-${k}`} className="sch-attr-inherited">
              <td>{k}</td>
              <td title="Symbol default">{v}</td>
              <td />
            </tr>
          ))}
        </tbody>
      </table>
    </Dialog>
  );
}
