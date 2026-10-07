/**
 * Symbol editor dialogs (our own designs): pin properties, body text,
 * symbol attributes, attribute windows and the pin (netlist) order table.
 */
import { ArrowDown, ArrowUp } from "lucide-react";
import { useMemo, useState } from "react";
import { FONT_SCALES } from "../schematic/geometry";
import { Dialog, openModal } from "../ui/modal";
import "./symbolEditor.css";

const okCancel = (close: () => void, submit: () => void, okLabel = "OK") => (
  <>
    <button className="ts-btn" onClick={close}>
      Cancel
    </button>
    <button className="ts-btn primary" onClick={submit}>
      {okLabel}
    </button>
  </>
);

function SizeSelect({ value, onChange }: { value: number; onChange: (v: number) => void }) {
  return (
    <label className="ts-field">
      <span>Font size</span>
      <select className="ts-input" value={value} onChange={(e) => onChange(Number(e.target.value))}>
        {FONT_SCALES.map((s, i) => (
          <option key={i} value={i}>
            {s}
            {i === 2 ? " (default)" : ""}
          </option>
        ))}
      </select>
    </label>
  );
}

/** Split a justification keyword into its base and the vertical flag (`VLeft` → Left + vertical). */
function splitJust(j: string): { base: string; vertical: boolean } {
  const m = /^v(left|right|center|top|bottom)$/i.exec(j);
  const base = m ? m[1] : j;
  return { base: base.charAt(0).toUpperCase() + base.slice(1).toLowerCase(), vertical: !!m };
}

// ---------------------------------------------------------------- pin / port

export interface PinProps {
  name: string;
  order: number;
  /** NONE, LEFT, RIGHT, TOP, BOTTOM, or V-prefixed. */
  just: string;
  offset: number;
}

const PIN_SIDES: { key: string; label: string; hint: string }[] = [
  { key: "LEFT", label: "Left", hint: "label to the right of the pin (pin on the left edge)" },
  { key: "RIGHT", label: "Right", hint: "label to the left of the pin (pin on the right edge)" },
  { key: "TOP", label: "Top", hint: "label below the pin (pin on the top edge)" },
  { key: "BOTTOM", label: "Bottom", hint: "label above the pin (pin on the bottom edge)" },
  { key: "NONE", label: "Hidden", hint: "no label is drawn" },
];

function PinBody({ title, initial, close }: { title: string; initial: PinProps; close: (r: PinProps | null) => void }) {
  const up = initial.just.toUpperCase();
  const [name, setName] = useState(initial.name);
  const [order, setOrder] = useState(String(initial.order));
  const [side, setSide] = useState(up === "NONE" ? "NONE" : up.replace(/^V/, ""));
  const [vertical, setVertical] = useState(up !== "NONE" && up.startsWith("V"));
  const [offset, setOffset] = useState(String(initial.offset));
  const submit = () => {
    const n = Number.parseInt(order, 10);
    const off = Number.parseInt(offset, 10);
    close({
      name: name.trim(),
      order: Number.isFinite(n) && n > 0 ? n : initial.order,
      just: side === "NONE" ? "NONE" : `${vertical ? "V" : ""}${side}`,
      offset: Number.isFinite(off) ? Math.max(0, off) : initial.offset,
    });
  };
  return (
    <Dialog title={title} onClose={() => close(null)} onSubmit={submit} width={420} footer={okCancel(() => close(null), submit)}>
      <div className="sch-row">
        <label className="ts-field">
          <span>Pin name</span>
          <input className="ts-input" value={name} autoFocus aria-label="Pin name" onChange={(e) => setName(e.target.value)} />
        </label>
        <label className="ts-field sym-narrow">
          <span>Netlist position</span>
          <input className="ts-input" type="number" min={1} value={order} aria-label="Netlist position" onChange={(e) => setOrder(e.target.value)} />
        </label>
      </div>
      <p className="sym-help">The name is the net it connects to inside a hierarchical sheet; the position is where the pin's node goes on the netlist line.</p>
      <fieldset className="sym-fieldset">
        <legend>Label placement</legend>
        <div className="sch-radio-group" role="radiogroup" aria-label="Label placement">
          {PIN_SIDES.map((s) => (
            <label key={s.key} className="sch-radio" title={s.hint}>
              <input type="radio" name="pinside" checked={side === s.key} onChange={() => setSide(s.key)} />
              {s.label}
              <span className="sym-dim"> — {s.hint}</span>
            </label>
          ))}
        </div>
        <div className="sch-row">
          <label className="sch-radio">
            <input type="checkbox" checked={vertical} disabled={side === "NONE"} onChange={(e) => setVertical(e.target.checked)} />
            Rotate label 90°
          </label>
          <label className="ts-field sym-narrow">
            <span>Distance from pin</span>
            <input className="ts-input" type="number" min={0} value={offset} aria-label="Label distance" onChange={(e) => setOffset(e.target.value)} />
          </label>
        </div>
      </fieldset>
    </Dialog>
  );
}

export function pinDialog(initial: PinProps, title = "Pin properties"): Promise<PinProps | null> {
  return openModal<PinProps | null>((close) => <PinBody title={title} initial={initial} close={close} />);
}

// ---------------------------------------------------------------- body text

export interface BodyText {
  text: string;
  just: string;
  size: number;
}

const TEXT_JUSTS = ["Left", "Right", "Center", "Top", "Bottom"];

function BodyTextBody({ title, initial, close }: { title: string; initial: BodyText; close: (r: BodyText | null) => void }) {
  const j = splitJust(initial.just);
  const [text, setText] = useState(initial.text);
  const [just, setJust] = useState(TEXT_JUSTS.includes(j.base) ? j.base : "Left");
  const [vertical, setVertical] = useState(j.vertical);
  const [size, setSize] = useState(initial.size);
  const submit = () => close({ text, just: `${vertical ? "V" : ""}${just}`, size });
  return (
    <Dialog title={title} onClose={() => close(null)} onSubmit={submit} width={460} footer={okCancel(() => close(null), submit)}>
      <p className="sym-help">Text drawn on the symbol body. It is only a drawing and never reaches the netlist.</p>
      <input className="ts-input" value={text} autoFocus aria-label="Text" onChange={(e) => setText(e.target.value)} />
      <div className="sch-row">
        <label className="ts-field">
          <span>Anchor</span>
          <select className="ts-input" value={just} onChange={(e) => setJust(e.target.value)}>
            {TEXT_JUSTS.map((x) => (
              <option key={x}>{x}</option>
            ))}
          </select>
        </label>
        <SizeSelect value={size} onChange={setSize} />
      </div>
      <label className="sch-radio">
        <input type="checkbox" checked={vertical} onChange={(e) => setVertical(e.target.checked)} />
        Vertical text
      </label>
    </Dialog>
  );
}

export function bodyTextDialog(initial: BodyText, title = "Symbol text"): Promise<BodyText | null> {
  return openModal<BodyText | null>((close) => <BodyTextBody title={title} initial={initial} close={close} />);
}

// ---------------------------------------------------------------- attributes

/** Symbol attributes the editor offers, with our own one-line explanations. */
export const SYMBOL_ATTRS: { key: string; help: string; common: boolean }[] = [
  { key: "Prefix", help: "SPICE element letter the part netlists as: R, C, L, D, Q, M, J, V, I, … or X for a subcircuit. Leave empty for a hierarchical block.", common: true },
  { key: "InstName", help: "Name stem for new instances, e.g. U gives U1, U2, …", common: true },
  { key: "SpiceModel", help: "Model or subcircuit name the part uses.", common: true },
  { key: "Value", help: "Default value, shown on the schematic and written to the netlist.", common: true },
  { key: "Value2", help: "Written to the netlist instead of Value (e.g. a subcircuit name plus parameters); such parts can't be edited per instance.", common: true },
  { key: "SpiceLine", help: "Extra parameters appended to the part's netlist line.", common: true },
  { key: "SpiceLine2", help: "More parameters, appended after SpiceLine.", common: true },
  { key: "Description", help: "One-line summary shown in the part browser.", common: true },
  { key: "ModelFile", help: "Library file automatically included (as .lib) wherever the part is used.", common: true },
  { key: "Def_Sub", help: "Default substrate node for parts that have one.", common: false },
  { key: "SpiceLine3", help: "Further parameters, appended after SpiceLine2.", common: false },
];

export const attrHelp = (key: string) => SYMBOL_ATTRS.find((a) => a.key.toLowerCase() === key.toLowerCase())?.help ?? "Custom attribute.";

export interface AttributesResult {
  type: string;
  attrs: { key: string; value: string }[];
}

function AttributesBody({ initial, close }: { initial: AttributesResult; close: (r: AttributesResult | null) => void }) {
  const [type, setType] = useState(initial.type.toUpperCase() === "BLOCK" ? "BLOCK" : initial.type.toUpperCase() === "CELL" ? "CELL" : initial.type);
  const [values, setValues] = useState<Record<string, string>>(() => Object.fromEntries(initial.attrs.map((a) => [a.key, a.value])));
  const [showAll, setShowAll] = useState(false);
  const [focus, setFocus] = useState("Prefix");
  const keys = useMemo(() => {
    const out: string[] = [];
    const has = (k: string) => out.some((x) => x.toLowerCase() === k.toLowerCase());
    for (const a of SYMBOL_ATTRS) if ((a.common || showAll) && !has(a.key)) out.push(a.key);
    for (const a of initial.attrs) if (!has(a.key)) out.push(a.key);
    return out;
  }, [initial.attrs, showAll]);
  const keyOf = (k: string) => Object.keys(values).find((x) => x.toLowerCase() === k.toLowerCase()) ?? k;
  const submit = () => {
    // Empty values remove existing attributes and are ignored for new ones (setSymbolAttrs).
    close({ type, attrs: Object.entries(values).map(([key, value]) => ({ key, value })) });
  };
  return (
    <Dialog title="Symbol attributes" onClose={() => close(null)} onSubmit={submit} width={600} footer={okCancel(() => close(null), submit)}>
      <div className="sch-row">
        <label className="ts-field sym-narrow">
          <span>Symbol type</span>
          <select className="ts-input" value={type} onChange={(e) => setType(e.target.value)}>
            <option value="CELL">Cell</option>
            <option value="BLOCK">Block</option>
            {type !== "CELL" && type !== "BLOCK" && <option value={type}>{type}</option>}
          </select>
        </label>
        <p className="sym-help sym-grow">
          {type === "BLOCK"
            ? "Block: a box-shaped symbol. With no attributes it stands for the schematic sheet of the same name (hierarchy)."
            : "Cell: an ordinary part (a SPICE primitive or a library subcircuit)."}
        </p>
      </div>
      <p className="sym-help sym-desc">
        <b>{focus}</b>: {attrHelp(focus)}
      </p>
      <table className="sch-attr-table">
        <thead>
          <tr>
            <th>Attribute</th>
            <th>Default value</th>
          </tr>
        </thead>
        <tbody>
          {keys.map((k) => (
            <tr key={k}>
              <td className="sch-attr-key" title={attrHelp(k)}>
                {k}
              </td>
              <td>
                <input
                  className="ts-input"
                  aria-label={k}
                  value={values[keyOf(k)] ?? ""}
                  autoFocus={k === "Prefix"}
                  onFocus={() => setFocus(k)}
                  onChange={(e) => setValues((v) => ({ ...v, [keyOf(k)]: e.target.value }))}
                />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      <label className="sch-radio">
        <input type="checkbox" checked={showAll} onChange={(e) => setShowAll(e.target.checked)} />
        Show every known attribute
      </label>
    </Dialog>
  );
}

export function attributesDialog(initial: AttributesResult): Promise<AttributesResult | null> {
  return openModal<AttributesResult | null>((close) => <AttributesBody initial={initial} close={close} />);
}

// ---------------------------------------------------------------- attribute windows

/** Attributes that can have a window, by WINDOW id. */
export const WINDOW_ATTRS: { id: number; key: string; common: boolean }[] = [
  { id: 0, key: "InstName", common: true },
  { id: 3, key: "Value", common: true },
  { id: 38, key: "SpiceModel", common: true },
  { id: 123, key: "Value2", common: true },
  { id: 39, key: "SpiceLine", common: true },
  { id: 40, key: "SpiceLine2", common: true },
  { id: 47, key: "Def_Sub", common: false },
  { id: 150, key: "SpiceLine3", common: false },
  { id: 162, key: "User1", common: false },
  { id: 163, key: "User2", common: false },
  { id: 164, key: "User3", common: false },
  { id: 165, key: "User4", common: false },
  { id: 166, key: "User5", common: false },
];

const windowHelp = (key: string) => (key === "InstName" ? "The instance's name (R1, U3, …)." : key.startsWith("User") ? "A free-form instance attribute." : attrHelp(key));

function WindowPickBody({ taken, close }: { taken: Set<number>; close: (id: number | null) => void }) {
  const [showAll, setShowAll] = useState(false);
  const list = WINDOW_ATTRS.filter((a) => (showAll || a.common) && !taken.has(a.id));
  const [sel, setSel] = useState<number | null>(list[0]?.id ?? null);
  const cur = WINDOW_ATTRS.find((a) => a.id === sel);
  const submit = () => close(sel);
  return (
    <Dialog title="Show an attribute" onClose={() => close(null)} onSubmit={submit} width={400} footer={okCancel(() => close(null), submit, "Place")}>
      <p className="sym-help sym-desc">{cur ? windowHelp(cur.key) : "Every attribute in this list is already shown."}</p>
      <div className="sym-list" role="listbox" aria-label="Attributes">
        {list.map((a) => (
          <button key={a.id} role="option" aria-selected={a.id === sel} className={`sym-list-item${a.id === sel ? " active" : ""}`} onClick={() => setSel(a.id)} onDoubleClick={() => close(a.id)}>
            {a.key}
          </button>
        ))}
      </div>
      <label className="sch-radio">
        <input type="checkbox" checked={showAll} onChange={(e) => setShowAll(e.target.checked)} />
        Include rarely used attributes
      </label>
      <p className="sym-help">After choosing, click on the canvas to place where the attribute's text appears on each instance.</p>
    </Dialog>
  );
}

/** Pick an attribute to show (returns its WINDOW id). */
export function windowPickDialog(taken: Set<number>): Promise<number | null> {
  return openModal<number | null>((close) => <WindowPickBody taken={taken} close={close} />);
}

export interface WindowEdit {
  /** Default value of the attribute (empty = none). */
  value: string;
  just: string;
  size: number;
  /** Remove the window (attribute no longer shown). */
  remove?: boolean;
}

function WindowEditBody({ attr, initial, close }: { attr: string; initial: WindowEdit; close: (r: WindowEdit | null) => void }) {
  const j = splitJust(initial.just);
  const [value, setValue] = useState(initial.value);
  const [just, setJust] = useState(TEXT_JUSTS.includes(j.base) ? j.base : "Left");
  const [vertical, setVertical] = useState(j.vertical);
  const [size, setSize] = useState(initial.size);
  const [hidden, setHidden] = useState(false);
  const submit = () => close({ value, just: `${vertical ? "V" : ""}${just}`, size, remove: hidden });
  return (
    <Dialog title={`Attribute window: ${attr}`} onClose={() => close(null)} onSubmit={submit} width={440} footer={okCancel(() => close(null), submit)}>
      <p className="sym-help">{windowHelp(attr)}</p>
      <label className="ts-field">
        <span>Default value</span>
        <input className="ts-input" value={value} autoFocus aria-label="Default value" placeholder="(none)" onChange={(e) => setValue(e.target.value)} />
      </label>
      <div className="sch-row">
        <label className="ts-field">
          <span>Anchor</span>
          <select className="ts-input" value={just} disabled={hidden} onChange={(e) => setJust(e.target.value)}>
            {TEXT_JUSTS.map((x) => (
              <option key={x}>{x}</option>
            ))}
          </select>
        </label>
        <SizeSelect value={size} onChange={setSize} />
      </div>
      <label className="sch-radio">
        <input type="checkbox" checked={vertical} disabled={hidden} onChange={(e) => setVertical(e.target.checked)} />
        Vertical text
      </label>
      <label className="sch-radio">
        <input type="checkbox" checked={hidden} onChange={(e) => setHidden(e.target.checked)} />
        Don't show this attribute on instances (removes the window)
      </label>
    </Dialog>
  );
}

export function windowEditDialog(attr: string, initial: WindowEdit): Promise<WindowEdit | null> {
  return openModal<WindowEdit | null>((close) => <WindowEditBody attr={attr} initial={initial} close={close} />);
}

// ---------------------------------------------------------------- pin table

export interface PinRow {
  id: string;
  name: string;
  x: number;
  y: number;
}

function PinTableBody({ initial, close }: { initial: PinRow[]; close: (r: string[] | null) => void }) {
  const [rows, setRows] = useState(initial);
  const [sel, setSel] = useState(0);
  const move = (d: number) => {
    const j = sel + d;
    if (j < 0 || j >= rows.length) return;
    const next = [...rows];
    [next[sel], next[j]] = [next[j], next[sel]];
    setRows(next);
    setSel(j);
  };
  const submit = () => close(rows.map((r) => r.id));
  return (
    <Dialog title="Pin order" onClose={() => close(null)} onSubmit={submit} width={420} footer={okCancel(() => close(null), submit)}>
      <p className="sym-help">Pins in netlist order: the first pin's node is written first on the part's netlist line. Move a pin to renumber.</p>
      <div className="sym-pin-table">
        <table className="sch-attr-table">
          <thead>
            <tr>
              <th>#</th>
              <th>Pin</th>
              <th>Position</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r, i) => (
              <tr key={r.id} className={i === sel ? "sym-selected" : undefined} onClick={() => setSel(i)}>
                <td>{i + 1}</td>
                <td>{r.name || <span className="sym-dim">(unnamed)</span>}</td>
                <td className="sym-dim">
                  {r.x}, {r.y}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        <div className="sym-pin-buttons">
          <button className="ts-btn" aria-label="Move up" disabled={sel <= 0} onClick={() => move(-1)}>
            <ArrowUp size={14} />
          </button>
          <button className="ts-btn" aria-label="Move down" disabled={sel >= rows.length - 1} onClick={() => move(1)}>
            <ArrowDown size={14} />
          </button>
        </div>
      </div>
    </Dialog>
  );
}

/** Reorder pins; resolves to pin ids in their new netlist order. */
export function pinTableDialog(rows: PinRow[]): Promise<string[] | null> {
  return openModal<string[] | null>((close) => <PinTableBody initial={rows} close={close} />);
}
