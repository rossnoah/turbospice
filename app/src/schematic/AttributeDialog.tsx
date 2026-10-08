/**
 * Attribute editors for a placed symbol:
 * - `AttributeDialog`: the common netlist attributes with a visibility toggle
 *   each (used for parts without a specialised editor);
 * - `AllAttributesDialog` (Ctrl+right-click): every attribute, instance and
 *   inherited, editable, with visibility, add and remove;
 * - `AttributeTextDialog` (right-click on an attribute's text): that value,
 *   its justification, orientation and size.
 *
 * A hidden window is written with size 0 (LTspice's convention).
 */
import { useMemo, useState } from "react";
import { Plus, X } from "lucide-react";
import { ATTR_IDS, getAttr, setAttr, type Attr, type AttrWindow, type SymbolDef, type SymbolInstance } from "../model/schematic";
import { Dialog } from "../ui/modal";
import { FONT_SCALES, justKeyword, parseJust } from "./geometry";
import { attrOf, isVisible, withAttrs, withVisibility, windowIdOf } from "./instAttrs";
import { attrName, effectiveWindows, windowVisible } from "./scene";

export const COMMON_ATTRS = ["InstName", "Value", "Value2", "SpiceLine", "SpiceLine2", "SpiceModel"] as const;

export interface AttributeEdit {
  attrs: Attr[];
  windows: AttrWindow[];
  /** A new symbol for the instance (e.g. `ind` ↔ `ind2` for the phase dot). */
  symbol?: string;
}

/** What each well-known attribute is for (our words). */
export const ATTR_HELP: Record<string, string> = {
  InstName: "The part's reference name; the netlister prepends the prefix letter when needed.",
  Prefix: "SPICE element letter (R, C, Q, X...). Two-letter forms like QN/QP choose the polarity list.",
  Value: "The main value: a number, a model name or a subcircuit name.",
  Value2: "Extra fields written after Value on the netlist line.",
  SpiceModel: "Model or subcircuit name written before Value; for library parts, the file to include.",
  SpiceLine: "Instance parameters written after the values (e.g. Rser=10m).",
  SpiceLine2: "More instance parameters, written after SpiceLine.",
  ModelFile: "A library file to include in the netlist for this part.",
  Description: "A short description, shown in the part browser.",
  Def_Sub: "Default subcircuit definition.",
  Type: "Symbol category (informational).",
};

const ALL_POSSIBLE = ["InstName", "Prefix", "Value", "Value2", "SpiceModel", "SpiceLine", "SpiceLine2", "ModelFile", "Description"];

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

/** Apply the common-view rows to an instance. */
export function applyRows(inst: SymbolInstance, def: SymbolDef | null | undefined, rows: Row[]): AttributeEdit {
  let attrs: Attr[] = inst.attrs.map((a) => [...a] as Attr);
  let windows = inst.windows.map((w) => ({ ...w }));
  const initial = initialRows(inst, def);
  rows.forEach((r, i) => {
    const before = initial[i];
    if (r.value !== before.value) attrs = setAttr(attrs, r.key, r.value);
    if (r.visible !== before.visible) windows = withVisibility(inst, def, windows, ATTR_IDS[r.key], r.visible);
  });
  return { attrs, windows };
}

export function AttributeDialog(props: {
  inst: SymbolInstance;
  def: SymbolDef | null | undefined;
  close: (r: AttributeEdit | null) => void;
  onAll?: (e: AttributeEdit) => void;
}) {
  const { inst, def, close, onAll } = props;
  const [rows, setRows] = useState<Row[]>(() => initialRows(inst, def));
  const submit = () => close(applyRows(inst, def, rows));
  const prefix = (def && getAttr(def.attrs, "Prefix")) || "";
  const desc = def ? getAttr(def.attrs, "Description") : undefined;
  return (
    <Dialog
      title={`${getAttr(inst.attrs, "InstName") ?? inst.name} — attributes`}
      onClose={() => close(null)}
      onSubmit={submit}
      width={560}
      footer={
        <>
          {onAll && (
            <button className="ts-btn" onClick={() => onAll(applyRows(inst, def, rows))}>
              All attributes…
            </button>
          )}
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
              <td className="sch-attr-key" title={ATTR_HELP[r.key]}>
                {r.key}
              </td>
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

// ---------------------------------------------------------------- all attributes

interface FullRow {
  key: string;
  value: string;
  /** Symbol default (undefined if the symbol doesn't define it). */
  dflt?: string;
  /** Stored on the instance (vs. shown from the symbol). */
  own: boolean;
  isNew?: boolean;
}

/** Every attribute of an instance, editable, with visibility (Ctrl+right-click). */
export function AllAttributesDialog(props: {
  inst: SymbolInstance;
  def: SymbolDef | null | undefined;
  /** An edit in progress (from an assisted editor); defaults to the instance as is. */
  initial?: AttributeEdit;
  close: (r: AttributeEdit | null) => void;
}) {
  const { def, close } = props;
  const base: SymbolInstance = props.initial ? { ...props.inst, attrs: props.initial.attrs, windows: props.initial.windows } : props.inst;
  const [rows, setRows] = useState<FullRow[]>(() => {
    const out: FullRow[] = base.attrs.map(([k, v]) => ({ key: k, value: v, dflt: def ? getAttr(def.attrs, k) : undefined, own: true }));
    for (const [k, v] of def?.attrs ?? []) if (!out.some((r) => r.key.toLowerCase() === k.toLowerCase())) out.push({ key: k, value: v, dflt: v, own: false });
    return out;
  });
  const [windows, setWindows] = useState<AttrWindow[]>(() => base.windows.map((w) => ({ ...w })));
  const [showAll, setShowAll] = useState(false);
  const [focus, setFocus] = useState<string>("InstName");

  const shown = useMemo(() => {
    if (!showAll) return rows;
    const extra = ALL_POSSIBLE.filter((k) => !rows.some((r) => r.key.toLowerCase() === k.toLowerCase())).map((k) => ({ key: k, value: "", own: false }) as FullRow);
    return [...rows, ...extra];
  }, [rows, showAll]);

  const update = (key: string, patch: Partial<FullRow>) => {
    setRows((rs) => {
      const i = rs.findIndex((r) => r.key === key);
      if (i < 0) return [...rs, { key, value: "", own: true, ...patch }];
      return rs.map((r, j) => (j === i ? { ...r, ...patch, own: patch.value !== undefined ? true : r.own } : r));
    });
  };

  const submit = () => {
    // Instance attributes: rows stored on the instance whose value isn't just the default.
    const own = rows.filter((r) => r.own && r.key.trim());
    const changes: Record<string, string | null> = {};
    for (const [k] of base.attrs) if (!own.some((r) => r.key.trim().toLowerCase() === k.toLowerCase())) changes[k] = null;
    for (const r of own) changes[r.key.trim()] = r.value;
    close({ attrs: withAttrs(base, def, changes), windows });
  };

  const visible = (key: string) => {
    const id = windowIdOf(key);
    return id !== undefined && isVisible({ ...base, windows }, def, id);
  };
  const help = ATTR_HELP[focus] ?? (focus ? "A custom attribute; it doesn't change the netlist unless the symbol uses it." : "");

  return (
    <Dialog
      title={`${attrOf(base, def, "InstName") || base.name} — all attributes`}
      onClose={() => close(null)}
      onSubmit={submit}
      width={680}
      footer={
        <>
          <button className="ts-btn" onClick={() => setRows([...rows, { key: "", value: "", own: true, isNew: true }])}>
            <Plus size={14} /> Add
          </button>
          <label className="ts-check">
            <input type="checkbox" checked={showAll} onChange={(e) => setShowAll(e.target.checked)} />
            List all possible attributes
          </label>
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
      <div className="sch-attr-meta">
        <span className="mono">{base.name}</span>
        {def === null && <span className="sch-chip warn">symbol not found</span>}
        {def?.source && !def.source.startsWith("builtin:") && <span className="sch-attr-desc mono">{def.source}</span>}
      </div>
      <p className="sch-attr-help">
        <b>{focus}</b> {help}
      </p>
      <table className="sch-attr-table full">
        <thead>
          <tr>
            <th>Attribute</th>
            <th>Value</th>
            <th title="Show on schematic">Vis.</th>
            <th />
          </tr>
        </thead>
        <tbody>
          {shown.map((r, i) => {
            const wid = windowIdOf(r.key);
            return (
              <tr key={`${r.key}-${i}`} className={r.own ? "" : "sch-attr-inherited"}>
                <td className="sch-attr-key">
                  {r.isNew ? (
                    <input
                      className="ts-input mono"
                      value={r.key}
                      placeholder="Name"
                      aria-label="Attribute name"
                      autoFocus
                      onFocus={() => setFocus(r.key)}
                      onChange={(e) => setRows(rows.map((x) => (x === r ? { ...x, key: e.target.value } : x)))}
                    />
                  ) : (
                    <span title={r.own ? "Set on this part" : "From the symbol"}>{r.key}</span>
                  )}
                </td>
                <td>
                  <input
                    className="ts-input mono"
                    value={r.value}
                    placeholder={r.dflt ?? ""}
                    aria-label={`${r.key} value`}
                    // The part's value takes the focus (pre-selected), as in the part editors.
                    autoFocus={r.key.toLowerCase() === "value" && !shown.some((x) => x.isNew)}
                    onFocus={() => setFocus(r.key)}
                    onChange={(e) => update(r.key, { value: e.target.value })}
                  />
                </td>
                <td className="sch-attr-vis">
                  {wid !== undefined ? (
                    <input type="checkbox" checked={visible(r.key)} aria-label={`Show ${r.key}`} onChange={(e) => setWindows(withVisibility(base, def, windows, wid, e.target.checked))} />
                  ) : null}
                </td>
                <td>
                  {r.own && (
                    <button
                      className="ts-icon-btn"
                      title={r.dflt !== undefined ? "Back to the symbol's value" : "Remove"}
                      aria-label={`Remove ${r.key}`}
                      onClick={() =>
                        setRows((rs) =>
                          r.dflt !== undefined ? rs.map((x) => (x === r ? { ...x, value: r.dflt!, own: false } : x)) : rs.filter((x) => x !== r),
                        )
                      }
                    >
                      <X size={14} />
                    </button>
                  )}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </Dialog>
  );
}

// ---------------------------------------------------------------- one attribute (expert mode)

const JUST_CHOICES = ["(not visible)", "Left", "Right", "Center", "Top", "Bottom"];

/** Edit the text of one visible attribute: value, justification, vertical, size. */
export function AttributeTextDialog(props: { inst: SymbolInstance; def: SymbolDef | null | undefined; attrId: number; close: (r: AttributeEdit | null) => void }) {
  const { inst, def, attrId, close } = props;
  const key = attrName(attrId) ?? `#${attrId}`;
  const win = effectiveWindows(inst, def).find((w) => w.id === attrId);
  const j = parseJust(win?.just ?? "Left");
  const [value, setValue] = useState(() => attrOf(inst, def, key));
  const [just, setJust] = useState(() => (!win || !windowVisible(win) ? JUST_CHOICES[0] : justKeyword({ ...j, vertical: false })));
  const [vertical, setVertical] = useState(j.vertical);
  const [size, setSize] = useState(win && win.size > 0 ? win.size : 2);
  const submit = () => {
    const attrs = withAttrs(inst, def, { [key]: value });
    let windows = inst.windows.filter((w) => w.id !== attrId);
    if (just === JUST_CHOICES[0]) {
      windows = withVisibility(inst, def, inst.windows, attrId, false);
    } else {
      const kw = vertical ? `V${just}` : just;
      const changed = !win || win.just.toLowerCase() !== kw.toLowerCase() || win.size !== size || !windowVisible(win);
      if (changed) windows.push({ id: attrId, x: win?.x ?? 36, y: win?.y ?? 0, just: kw, size });
      else windows = inst.windows;
    }
    close({ attrs, windows });
  };
  return (
    <Dialog
      title={`${attrOf(inst, def, "InstName") || inst.name} — ${key}`}
      onClose={() => close(null)}
      onSubmit={submit}
      width={460}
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
      <label className="ts-field">
        <span>{key}</span>
        <input className="ts-input mono" value={value} autoFocus aria-label={key} onChange={(e) => setValue(e.target.value)} />
      </label>
      {ATTR_HELP[key] && <p className="sch-attr-help">{ATTR_HELP[key]}</p>}
      <div className="sch-row">
        <label className="ts-field">
          <span>Justification</span>
          <select className="ts-input" value={just} onChange={(e) => setJust(e.target.value)}>
            {JUST_CHOICES.map((c) => (
              <option key={c}>{c}</option>
            ))}
          </select>
        </label>
        <label className="ts-field">
          <span>Size</span>
          <select className="ts-input" value={size} onChange={(e) => setSize(Number(e.target.value))}>
            {FONT_SCALES.map((s, i) => (
              <option key={i} value={i}>
                {s}
                {i === 2 ? " (default)" : ""}
              </option>
            ))}
          </select>
        </label>
        <label className="ts-check" style={{ alignSelf: "end", paddingBottom: 6 }}>
          <input type="checkbox" checked={vertical} disabled={just === JUST_CHOICES[0]} onChange={(e) => setVertical(e.target.checked)} />
          Vertical
        </label>
      </div>
    </Dialog>
  );
}
