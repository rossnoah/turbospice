/**
 * Assisted-mode component editors (right-click on a part's body): one dialog
 * per kind of part, with a field per parameter, live validation, and a
 * picker over the LTspice component lists where they exist.
 *
 * - R / C / L: value plus tolerance, ratings and parasitics (SpiceLine);
 *   standard-value hints; C and L can be picked from the stock parts lists;
 * - D / Q / M / J: pick a model from the component lists (and the
 *   schematic's own `.model`s), filtered by polarity / diode type;
 *   4-terminal MOSFETs also get geometry (L, W, ...);
 * - X (subcircuits) and hierarchical blocks: the parameter list as a table.
 *
 * Every editor returns an `AttributeEdit` (attributes + windows); unchanged
 * attributes keep their original file text.
 */
import { Check, ListFilter, Loader2, Package, Plus, Settings2, X } from "lucide-react";
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { componentDb, type CmpKind, type CmpPart } from "../bridge/engine";
import { getAttr, type AttrWindow, type Schematic, type SymbolDef, type SymbolInstance } from "../model/schematic";
import { settings } from "../settings/settings";
import { Dialog, openModal } from "../ui/modal";
import type { AttributeEdit } from "./AttributeDialog";
import { parseSpiceNumber } from "./analysis";
import {
  attrOf,
  formatParams,
  formatSpiceNumber,
  getParam,
  isVisible,
  nearestStandard,
  parseParams,
  prefixOf,
  quote,
  setParam,
  unquote,
  withAttrs,
  withVisibility,
  type ParamList,
} from "./instAttrs";
import { SymbolPreview } from "./SymbolPreview";
import "./componentEditors.css";

// ---------------------------------------------------------------- kinds

export type ComponentKind = "res" | "cap" | "ind" | "vsrc" | "isrc" | "diode" | "bjt" | "mos" | "jfet" | "subckt" | "block" | "generic";

export function componentKind(inst: SymbolInstance, def: SymbolDef | null | undefined): ComponentKind {
  if (def?.type === "BLOCK") return "block";
  const p = prefixOf(inst, def).toUpperCase();
  if (p.startsWith("L_")) return "generic"; // ferrite beads and other special prefixes
  switch (p.charAt(0)) {
    case "R":
      return "res";
    case "C":
      return "cap";
    case "L":
      return "ind";
    case "V":
      return "vsrc";
    case "I":
      return "isrc";
    case "D":
      return "diode";
    case "Q":
      return "bjt";
    case "M":
      return "mos";
    case "J":
      return "jfet";
    case "X":
      return "subckt";
    default:
      return "generic";
  }
}

/** Is a value a number (engineering notation), a `{expression}`, or empty? */
function valueOk(v: string, allowEmpty = true): boolean {
  const t = v.trim();
  if (!t) return allowEmpty;
  if (/^\{.*\}$/.test(t)) return true;
  return parseSpiceNumber(t) !== null;
}

// ---------------------------------------------------------------- shared UI

interface FieldProps {
  label: string;
  unit?: string;
  value: string;
  onChange: (v: string) => void;
  placeholder?: string;
  hint?: ReactNode;
  numeric?: boolean;
  autoFocus?: boolean;
  wide?: boolean;
}

function Field({ label, unit, value, onChange, placeholder, hint, numeric = true, autoFocus, wide }: FieldProps) {
  const bad = numeric && !valueOk(value);
  return (
    <label className={`ce-field${wide ? " wide" : ""}`}>
      <span className="ce-label">{label}</span>
      <span className={`ce-input-wrap${bad ? " bad" : ""}`}>
        <input
          className="ts-input mono"
          value={value}
          placeholder={placeholder}
          autoFocus={autoFocus}
          spellCheck={false}
          aria-label={label}
          aria-invalid={bad}
          onChange={(e) => onChange(e.target.value)}
        />
        {unit && <span className="ce-unit">{unit}</span>}
      </span>
      {hint && <span className="ce-hint">{hint}</span>}
    </label>
  );
}

function VisCheck({ checked, onChange, label = "Show on schematic" }: { checked: boolean; onChange: (v: boolean) => void; label?: string }) {
  return (
    <label className="ts-check ce-vis">
      <input type="checkbox" checked={checked} onChange={(e) => onChange(e.target.checked)} />
      {label}
    </label>
  );
}

/** Instance attribute + window state shared by the editors. */
function useInstanceEdit(inst: SymbolInstance, def: SymbolDef | null | undefined) {
  const [windows, setWindows] = useState<AttrWindow[]>(() => inst.windows.map((w) => ({ ...w })));
  const [instName, setInstName] = useState(() => attrOf(inst, def, "InstName"));
  const visible = (id: number) => isVisible({ ...inst, windows }, def, id);
  const setVisible = (id: number, v: boolean) => setWindows((w) => withVisibility(inst, def, w, id, v));
  const finish = (changes: Record<string, string | null>): AttributeEdit => ({
    attrs: withAttrs(inst, def, { InstName: instName.trim() || attrOf(inst, def, "InstName"), ...changes }),
    windows,
  });
  return { windows, instName, setInstName, visible, setVisible, finish };
}

interface ShellProps {
  title: string;
  inst: SymbolInstance;
  def: SymbolDef | null | undefined;
  ed: ReturnType<typeof useInstanceEdit>;
  onClose: () => void;
  onSubmit: () => void;
  onAll: () => void;
  children: ReactNode;
  width?: number;
  ok?: boolean;
  side?: ReactNode;
}

/** Common frame: preview, instance name, description; fields below. */
function Shell({ title, inst, def, ed, onClose, onSubmit, onAll, children, width = 560, ok = true, side }: ShellProps) {
  const desc = def ? getAttr(def.attrs, "Description") : undefined;
  const name = inst.name.split(/[\\/]+/).pop() ?? inst.name;
  return (
    <Dialog
      title={`${ed.instName || name} · ${title}`}
      onClose={onClose}
      onSubmit={() => ok && onSubmit()}
      width={side ? Math.max(width, 980) : width}
      className="ce-dialog"
      footer={
        <>
          <button className="ts-btn" onClick={onAll} title="Every attribute, with visibility (Ctrl+right-click)">
            <Settings2 size={14} /> All attributes…
          </button>
          <span style={{ flex: 1 }} />
          <button className="ts-btn" onClick={onClose}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={onSubmit} disabled={!ok}>
            OK
          </button>
        </>
      }
    >
      <div className={`ce-layout${side ? " with-side" : ""}`}>
        <div className="ce-main">
          <div className="ce-head">
            <div className="ce-thumb">{def ? <SymbolPreview def={def} name={inst.name} maxScale={1.4} /> : null}</div>
            <div className="ce-head-text">
              <div className="ce-row">
                <label className="ce-field ce-instname">
                  <span className="ce-label">Name</span>
                  <input className="ts-input mono" value={ed.instName} spellCheck={false} aria-label="Instance name" onChange={(e) => ed.setInstName(e.target.value)} />
                </label>
                <VisCheck checked={ed.visible(0)} onChange={(v) => ed.setVisible(0, v)} label="Show" />
              </div>
              <div className="ce-sym">
                <span className="mono">{name}</span>
                {desc && <span> · {desc}</span>}
              </div>
            </div>
          </div>
          {children}
        </div>
        {side && <div className="ce-side">{side}</div>}
      </div>
    </Dialog>
  );
}

// ---------------------------------------------------------------- part tables

interface Column<T> {
  key: string;
  label: string;
  width?: string;
  align?: "left" | "right";
  text: (r: T) => string;
  sort?: (r: T) => number | string;
}

const ROW_H = 26;

function PartTable<T>(props: {
  rows: T[];
  columns: Column<T>[];
  selected: T | null;
  onSelect: (r: T) => void;
  onPick: (r: T) => void;
  rowKey: (r: T) => string;
  initialSort?: { key: string; dir: 1 | -1 } | null;
  rank?: ((r: T) => number) | null;
}) {
  const { rows, columns, selected, onSelect, onPick, rowKey, rank } = props;
  const [sort, setSort] = useState<{ key: string; dir: 1 | -1 } | null>(props.initialSort ?? null);
  const [scroll, setScroll] = useState(0);
  const [h, setH] = useState(300);
  const ref = useRef<HTMLDivElement>(null);
  const sorted = useMemo(() => {
    if (!sort) {
      if (!rank) return rows;
      return [...rows].sort((a, b) => rank(a) - rank(b));
    }
    const col = columns.find((c) => c.key === sort.key);
    const get = col?.sort ?? col?.text;
    if (!get) return rows;
    return [...rows].sort((a, b) => {
      const x = get(a);
      const y = get(b);
      if (typeof x === "number" && typeof y === "number") return (x - y) * sort.dir;
      return String(x).localeCompare(String(y), undefined, { numeric: true, sensitivity: "base" }) * sort.dir;
    });
  }, [rows, columns, sort, rank]);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    setH(el.clientHeight);
    const ro = new ResizeObserver(() => setH(el.clientHeight));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  const selIndex = selected ? sorted.indexOf(selected) : -1;
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el || selIndex < 0) return;
    const top = selIndex * ROW_H;
    if (top < el.scrollTop) el.scrollTop = top;
    else if (top + ROW_H > el.scrollTop + el.clientHeight - ROW_H) el.scrollTop = top + 2 * ROW_H - el.clientHeight;
  }, [selIndex]);
  const first = Math.max(0, Math.floor(scroll / ROW_H) - 4);
  const last = Math.min(sorted.length, Math.ceil((scroll + h) / ROW_H) + 4);
  const grid = columns.map((c) => c.width ?? "1fr").join(" ");
  const onKey = (e: React.KeyboardEvent) => {
    if (!sorted.length) return;
    let i = selIndex;
    if (e.key === "ArrowDown") i = Math.min(sorted.length - 1, i + 1);
    else if (e.key === "ArrowUp") i = Math.max(0, i - 1);
    else if (e.key === "PageDown") i = Math.min(sorted.length - 1, i + 10);
    else if (e.key === "PageUp") i = Math.max(0, i - 10);
    else return;
    e.preventDefault();
    onSelect(sorted[i]);
  };
  return (
    <div className="ce-table" onKeyDown={onKey}>
      <div className="ce-thead" style={{ gridTemplateColumns: grid }}>
        {columns.map((c) => (
          <button
            key={c.key}
            className={`ce-th${c.align === "right" ? " right" : ""}`}
            onClick={() => setSort((s) => (s?.key === c.key ? (s.dir === 1 ? { key: c.key, dir: -1 } : null) : { key: c.key, dir: 1 }))}
          >
            {c.label}
            {sort?.key === c.key ? (sort.dir === 1 ? " ▲" : " ▼") : ""}
          </button>
        ))}
      </div>
      <div className="ce-tbody" ref={ref} tabIndex={0} role="listbox" onScroll={(e) => setScroll((e.target as HTMLDivElement).scrollTop)}>
        <div style={{ height: sorted.length * ROW_H, position: "relative" }}>
          {sorted.slice(first, last).map((r, k) => {
            const i = first + k;
            return (
              <div
                key={rowKey(r)}
                role="option"
                aria-selected={r === selected}
                className={`ce-tr${r === selected ? " active" : ""}`}
                style={{ top: i * ROW_H, gridTemplateColumns: grid }}
                onClick={() => onSelect(r)}
                onDoubleClick={() => onPick(r)}
              >
                {columns.map((c) => (
                  <span key={c.key} className={`ce-td${c.align === "right" ? " right" : ""}`} title={c.text(r)}>
                    {c.text(r)}
                  </span>
                ))}
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}

const num = (v: number | undefined, unit = "") => (v === undefined || !Number.isFinite(v) ? "" : formatSpiceNumber(v, 3) + unit);

/** Parts of a component list, loaded on demand (null = no LTspice library configured). */
function useParts(kind: CmpKind | null): { parts: CmpPart[] | null; loading: boolean; error: string | null } {
  const lib = settings.get().ltspiceLib.trim();
  const [state, setState] = useState<{ parts: CmpPart[] | null; loading: boolean; error: string | null }>({ parts: null, loading: !!(kind && lib), error: null });
  useEffect(() => {
    if (!kind || !lib) return;
    let live = true;
    componentDb(lib, kind)
      .then((parts) => live && setState({ parts, loading: false, error: null }))
      .catch((e: unknown) => live && setState({ parts: [], loading: false, error: e instanceof Error ? e.message : String(e) }));
    return () => {
      live = false;
    };
  }, [kind, lib]);
  return state;
}

function NoLibrary() {
  return (
    <div className="ce-nolib">
      <Package size={16} />
      <span>Set the LTspice library folder in Settings › Symbol library to pick from its component lists.</span>
    </div>
  );
}

/** Search box + chips above a part table. */
function PickerBar(props: { q: string; setQ: (q: string) => void; placeholder: string; chips?: ReactNode; count: string }) {
  return (
    <div className="ce-picker-bar">
      <ListFilter size={14} />
      <input className="ts-input" value={props.q} placeholder={props.placeholder} spellCheck={false} aria-label="Filter parts" onChange={(e) => props.setQ(e.target.value)} />
      <span className="ce-count">{props.count}</span>
      {props.chips && <div className="ce-chips">{props.chips}</div>}
    </div>
  );
}

function matchesQuery(q: string, ...fields: string[]): boolean {
  const terms = q.toLowerCase().split(/\s+/).filter(Boolean);
  if (!terms.length) return true;
  const hay = fields.join(" ").toLowerCase();
  return terms.every((t) => hay.includes(t));
}

// ---------------------------------------------------------------- R / C / L

interface PassiveSpec {
  kind: "res" | "cap" | "ind";
  title: string;
  valueLabel: string;
  unit: string;
  /** SpiceLine parameters with labels and units. */
  params: { key: string; label: string; unit: string; hint?: string }[];
  db: CmpKind | null;
}

const PASSIVES: Record<"res" | "cap" | "ind", PassiveSpec> = {
  res: {
    kind: "res",
    title: "Resistor",
    valueLabel: "Resistance",
    unit: "Ω",
    params: [
      { key: "tol", label: "Tolerance", unit: "%", hint: "For the bill of materials" },
      { key: "pwr", label: "Power rating", unit: "W", hint: "For the stress report" },
      { key: "tc1", label: "Temp. coeff. 1", unit: "/°C" },
      { key: "tc2", label: "Temp. coeff. 2", unit: "/°C²" },
    ],
    db: null,
  },
  cap: {
    kind: "cap",
    title: "Capacitor",
    valueLabel: "Capacitance",
    unit: "F",
    params: [
      { key: "V", label: "Voltage rating", unit: "V" },
      { key: "Irms", label: "RMS current rating", unit: "A" },
      { key: "Rser", label: "Series resistance (ESR)", unit: "Ω" },
      { key: "Lser", label: "Series inductance (ESL)", unit: "H" },
      { key: "Rpar", label: "Parallel resistance", unit: "Ω" },
      { key: "Cpar", label: "Parallel capacitance", unit: "F" },
    ],
    db: "cap",
  },
  ind: {
    kind: "ind",
    title: "Inductor",
    valueLabel: "Inductance",
    unit: "H",
    params: [
      { key: "Ipk", label: "Peak current rating", unit: "A" },
      { key: "Rser", label: "Series resistance", unit: "Ω", hint: "Blank means the simulator's default (1 mΩ)" },
      { key: "Rpar", label: "Parallel resistance", unit: "Ω" },
      { key: "Cpar", label: "Parallel capacitance", unit: "F" },
    ],
    db: "ind",
  },
};

const CAP_COLUMNS: Column<CmpPart>[] = [
  { key: "c", label: "C", width: "70px", align: "right", text: (p) => num(p.values.c, "F"), sort: (p) => p.values.c ?? 0 },
  { key: "mfg", label: "Maker", width: "110px", text: (p) => p.mfg },
  { key: "pn", label: "Part number", width: "1.6fr", text: (p) => p.name },
  { key: "type", label: "Type", width: "1fr", text: (p) => p.category },
  { key: "v", label: "V", width: "46px", align: "right", text: (p) => num(p.values.v), sort: (p) => p.values.v ?? 0 },
  { key: "rser", label: "ESR", width: "70px", align: "right", text: (p) => num(p.values.rser, "Ω"), sort: (p) => p.values.rser ?? 0 },
];

const IND_COLUMNS: Column<CmpPart>[] = [
  { key: "l", label: "L", width: "70px", align: "right", text: (p) => num(p.values.l, "H"), sort: (p) => p.values.l ?? 0 },
  { key: "mfg", label: "Maker", width: "110px", text: (p) => p.mfg },
  { key: "pn", label: "Part number", width: "1.6fr", text: (p) => p.name },
  { key: "ipk", label: "Ipk", width: "56px", align: "right", text: (p) => num(p.values.ipk, "A"), sort: (p) => p.values.ipk ?? 0 },
  { key: "rser", label: "Rser", width: "62px", align: "right", text: (p) => num(p.values.rser, "Ω"), sort: (p) => p.values.rser ?? 0 },
];

/** Values a stock part writes into the instance (LTspice's conventions). */
function stockFields(kind: "cap" | "ind", p: CmpPart): { value: string; params: Record<string, string>; info: Record<string, string> } {
  const v = p.values;
  const f = (x: number | undefined) => (x === undefined ? "" : formatSpiceNumber(x));
  if (kind === "cap") {
    return {
      value: f(v.c),
      params: { V: f(v.v), Irms: f(v.irms), Rser: f(v.rser), Lser: f(v.lser), Rpar: "", Cpar: "" },
      info: { mfg: p.mfg, pn: p.name, type: p.category },
    };
  }
  return {
    value: f(v.l),
    params: { Ipk: f(v.ipk), Rser: f(v.rser), Rpar: f(v.rpar), Cpar: f(v.cpar) },
    info: { mfg: p.mfg, pn: p.name },
  };
}

function PassiveEditor({ spec, inst, def, close, onAll }: { spec: PassiveSpec; inst: SymbolInstance; def: SymbolDef | null | undefined; close: (r: AttributeEdit | null) => void; onAll: (e: AttributeEdit) => void }) {
  const ed = useInstanceEdit(inst, def);
  const [value, setValue] = useState(() => attrOf(inst, def, "Value"));
  const [line, setLine] = useState<ParamList>(() => parseParams(attrOf(inst, def, "SpiceLine"), attrOf(inst, def, "SpiceLine2")));
  const [showPicker, setShowPicker] = useState(false);
  const { parts, loading } = useParts(showPicker ? spec.db : null);
  const [q, setQ] = useState("");
  const [near, setNear] = useState(true);
  const [sel, setSel] = useState<CmpPart | null>(null);
  const noiseless = line.extra.some((t) => t.toLowerCase() === "noiseless");
  const target = parseSpiceNumber(value.trim());

  const changes = (): Record<string, string | null> => {
    const text = formatParams(line);
    return { Value: value.trim(), SpiceLine: text, SpiceLine2: null };
  };
  const result = () => ed.finish(changes());
  const ok = valueOk(value, false) && spec.params.every((p) => valueOk(getParam(line, p.key)));

  const applyPart = (p: CmpPart) => {
    if (spec.kind === "res" || !spec.db) return;
    const s = stockFields(spec.kind, p);
    setValue(s.value);
    let l = line;
    for (const [k, v] of Object.entries(s.params)) l = setParam(l, k, v);
    for (const [k, v] of Object.entries(s.info)) l = setParam(l, k, quote(v));
    setLine(l);
    setSel(p);
  };

  const filtered = useMemo(() => {
    if (!parts) return [];
    const key = spec.kind === "cap" ? "c" : "l";
    return parts.filter((p) => {
      if (near && target && target > 0) {
        const x = p.values[key];
        if (!x || Math.abs(Math.log(x / target)) > 0.11) return false;
      }
      return matchesQuery(q, p.name, p.mfg, p.category);
    });
  }, [parts, q, near, target, spec.kind]);

  const std = spec.kind !== "ind" && target && target > 0 ? (["E12", "E24", "E96"] as const).map((s) => [s, nearestStandard(target, s)] as const) : [];
  const info = ["mfg", "pn", "type"].map((k) => [k, unquote(getParam(line, k))] as const).filter(([, v]) => v);

  const side =
    showPicker && spec.db ? (
      <div className="ce-picker">
        <div className="ce-section-title">
          Stock {spec.kind === "cap" ? "capacitors" : "inductors"}
          <button className="ts-icon-btn" aria-label="Hide parts list" onClick={() => setShowPicker(false)}>
            <X size={14} />
          </button>
        </div>
        {!settings.get().ltspiceLib ? (
          <NoLibrary />
        ) : loading ? (
          <div className="ce-nolib">
            <Loader2 size={16} className="spin" /> Loading parts…
          </div>
        ) : (
          <>
            <PickerBar
              q={q}
              setQ={setQ}
              placeholder="Filter by part number, maker or type"
              count={`${filtered.length.toLocaleString()} parts`}
              chips={
                target ? (
                  <label className="ts-check">
                    <input type="checkbox" checked={near} onChange={(e) => setNear(e.target.checked)} />
                    Near {formatSpiceNumber(target)}
                    {spec.unit}
                  </label>
                ) : null
              }
            />
            <PartTable
              rows={filtered}
              columns={spec.kind === "cap" ? CAP_COLUMNS : IND_COLUMNS}
              selected={sel}
              rowKey={(p) => `${p.mfg}|${p.name}|${p.values.c ?? p.values.l}`}
              onSelect={applyPart}
              onPick={(p) => {
                applyPart(p);
              }}
              rank={target ? (p) => Math.abs(Math.log((p.values[spec.kind === "cap" ? "c" : "l"] ?? 1) / target)) : null}
            />
          </>
        )}
      </div>
    ) : null;

  return (
    <Shell title={spec.title} inst={inst} def={def} ed={ed} onClose={() => close(null)} onSubmit={() => close(result())} onAll={() => onAll(result())} ok={ok} side={side}>
      <div className="ce-row">
        <Field label={spec.valueLabel} unit={spec.unit} value={value} onChange={setValue} autoFocus wide />
        <VisCheck checked={ed.visible(3)} onChange={(v) => ed.setVisible(3, v)} />
      </div>
      {std.length > 0 && (
        <div className="ce-std" aria-label="Nearest standard values">
          <span className="ce-hint">Nearest standard:</span>
          {std.map(([s, r]) =>
            r ? (
              <button key={s} className={`ce-chip${Math.abs(r.nearest - target!) / target! < 1e-6 ? " exact" : ""}`} title={`${s}: ${formatSpiceNumber(r.below)} … ${formatSpiceNumber(r.above)}`} onClick={() => setValue(formatSpiceNumber(r.nearest))}>
                {s} {formatSpiceNumber(r.nearest)}
              </button>
            ) : null,
          )}
        </div>
      )}
      <div className="ce-grid">
        {spec.params.map((p) => (
          <Field key={p.key} label={p.label} unit={p.unit} value={getParam(line, p.key)} hint={p.hint} onChange={(v) => setLine(setParam(line, p.key, v))} />
        ))}
      </div>
      {spec.kind === "res" && (
        <label className="ts-check">
          <input
            type="checkbox"
            checked={noiseless}
            onChange={(e) => setLine({ params: line.params, extra: e.target.checked ? [...line.extra, "noiseless"] : line.extra.filter((t) => t.toLowerCase() !== "noiseless") })}
          />
          Noiseless (leave out of noise analysis)
        </label>
      )}
      {info.length > 0 && (
        <div className="ce-info">
          {info.map(([k, v]) => (
            <span key={k}>
              <b>{k === "pn" ? "Part" : k === "mfg" ? "Maker" : "Type"}</b> {v}
            </span>
          ))}
          <button
            className="ts-icon-btn"
            title="Forget the stock part"
            aria-label="Forget the stock part"
            onClick={() => {
              let l = line;
              for (const k of ["mfg", "pn", "type"]) l = setParam(l, k, "");
              setLine(l);
              setSel(null);
            }}
          >
            <X size={13} />
          </button>
        </div>
      )}
      <div className="ce-row">
        <span className="ce-preview-line mono" title="SpiceLine attribute">
          {formatParams(line) || <span className="ce-hint">No extra parameters</span>}
        </span>
        <VisCheck checked={ed.visible(39)} onChange={(v) => ed.setVisible(39, v)} />
      </div>
      {spec.db && !showPicker && (
        <button className="ts-btn ce-pick-btn" onClick={() => setShowPicker(true)}>
          <Package size={14} /> Choose a stock {spec.kind === "cap" ? "capacitor" : "inductor"}…
        </button>
      )}
    </Shell>
  );
}

// ---------------------------------------------------------------- D / Q / M / J

interface SemiSpec {
  kind: "diode" | "bjt" | "mos" | "jfet";
  title: string;
  db: CmpKind;
  types: string[];
}

const SEMIS: Record<SemiSpec["kind"], SemiSpec> = {
  diode: { kind: "diode", title: "Diode", db: "dio", types: ["D"] },
  bjt: { kind: "bjt", title: "Bipolar transistor", db: "bjt", types: ["NPN", "PNP"] },
  mos: { kind: "mos", title: "MOSFET", db: "mos", types: ["VDMOS", "NMOS", "PMOS"] },
  jfet: { kind: "jfet", title: "JFET", db: "jft", types: ["NJF", "PJF"] },
};

/** `.model` statements in the schematic's directives. */
export function schematicModels(sch: Schematic): { name: string; type: string; text: string }[] {
  const out: { name: string; type: string; text: string }[] = [];
  for (const t of sch.texts) {
    if (t.kind !== "directive") continue;
    for (const line of t.text.split("\n")) {
      const m = /^\s*\.model\s+(\S+)\s+(?:ako:\s*\S+\s+)?([A-Za-z]+)/i.exec(line);
      if (m) out.push({ name: m[1], type: m[2].toUpperCase(), text: line.trim() });
    }
  }
  return out;
}

function modelPolarity(type: string, text: string): "N" | "P" | "" {
  const t = type.toUpperCase();
  if (t === "NPN" || t === "NJF" || t === "NMOS") return "N";
  if (t === "PNP" || t === "PJF" || t === "PMOS") return "P";
  if (t === "VDMOS") return /\bpchan\b/i.test(text) ? "P" : "N";
  return "";
}

const DIODE_TYPES: [string, string][] = [
  ["", "All"],
  ["silicon", "Silicon"],
  ["schottky", "Schottky"],
  ["zener", "Zener"],
  ["led", "LED"],
  ["fastrecovery", "Fast recovery"],
  ["varactor", "Varactor"],
  ["tvs", "TVS"],
];

function diodeTypeFor(symbolName: string): string {
  const n = symbolName.toLowerCase().split(/[\\/]+/).pop() ?? "";
  if (n.includes("schottky")) return "schottky";
  if (n.includes("zener")) return "zener";
  if (n.includes("led")) return "led";
  if (n.includes("varactor")) return "varactor";
  if (n.includes("tvs")) return "tvs";
  return "";
}

function semiColumns(kind: SemiSpec["kind"]): Column<CmpPart>[] {
  const cols: Column<CmpPart>[] = [
    { key: "name", label: "Part", width: "1.3fr", text: (p) => p.name },
    { key: "mfg", label: "Maker", width: "1.1fr", text: (p) => (p.user ? `${p.mfg || "user"} ★` : p.mfg) },
  ];
  if (kind === "diode") {
    cols.push(
      { key: "type", label: "Type", width: "90px", text: (p) => p.category },
      { key: "vbr", label: "Vbr", width: "58px", align: "right", text: (p) => num(p.values.vbr, "V"), sort: (p) => p.values.vbr ?? 0 },
      { key: "iave", label: "Iavg", width: "58px", align: "right", text: (p) => num(p.values.iave, "A"), sort: (p) => p.values.iave ?? 0 },
    );
  } else if (kind === "bjt") {
    cols.push(
      { key: "pol", label: "Type", width: "52px", text: (p) => p.modelType },
      { key: "vceo", label: "Vceo", width: "60px", align: "right", text: (p) => num(p.values.vceo, "V"), sort: (p) => p.values.vceo ?? 0 },
      { key: "ic", label: "Ic", width: "60px", align: "right", text: (p) => num(p.values.ic, "A"), sort: (p) => p.values.ic ?? 0 },
    );
  } else if (kind === "mos") {
    cols.push(
      { key: "pol", label: "Ch.", width: "36px", text: (p) => p.polarity },
      { key: "vds", label: "Vds", width: "56px", align: "right", text: (p) => num(p.values.vds, "V"), sort: (p) => p.values.vds ?? 0 },
      { key: "ron", label: "Ron", width: "62px", align: "right", text: (p) => num(p.values.ron, "Ω"), sort: (p) => p.values.ron ?? 0 },
      { key: "qg", label: "Qg", width: "56px", align: "right", text: (p) => num(p.values.qg, "C"), sort: (p) => p.values.qg ?? 0 },
    );
  } else {
    cols.push({ key: "pol", label: "Type", width: "52px", text: (p) => p.modelType });
  }
  return cols;
}

const MOS_GEOMETRY: { key: string; label: string; unit: string }[] = [
  { key: "l", label: "Length (L)", unit: "m" },
  { key: "w", label: "Width (W)", unit: "m" },
  { key: "ad", label: "Drain area (AD)", unit: "m²" },
  { key: "as", label: "Source area (AS)", unit: "m²" },
  { key: "pd", label: "Drain perimeter (PD)", unit: "m" },
  { key: "ps", label: "Source perimeter (PS)", unit: "m" },
  { key: "m", label: "Parallel devices (M)", unit: "" },
];

function SemiEditor(props: {
  spec: SemiSpec;
  inst: SymbolInstance;
  def: SymbolDef | null | undefined;
  sch: Schematic;
  close: (r: AttributeEdit | null) => void;
  onAll: (e: AttributeEdit) => void;
}) {
  const { spec, inst, def, sch, close, onAll } = props;
  const ed = useInstanceEdit(inst, def);
  const [model, setModel] = useState(() => attrOf(inst, def, "Value"));
  const [extra, setExtra] = useState(() => attrOf(inst, def, "SpiceLine"));
  const [geom, setGeom] = useState<ParamList>(() => parseParams(attrOf(inst, def, "Value2")));
  const prefix = prefixOf(inst, def).toUpperCase();
  const symPol = prefix.length > 1 && /^[QMJ][NP]$/.test(prefix) ? (prefix.charAt(1) as "N" | "P") : "";
  const [pol, setPol] = useState<"" | "N" | "P">(symPol);
  const [dtype, setDtype] = useState(() => (spec.kind === "diode" ? diodeTypeFor(inst.name) : ""));
  const [q, setQ] = useState("");
  const { parts, loading, error } = useParts(spec.db);
  const monolithic = spec.kind === "mos" && (def?.pins.length ?? 0) >= 4;

  const local: CmpPart[] = useMemo(
    () =>
      schematicModels(sch)
        .filter((m) => spec.types.includes(m.type))
        .map((m) => ({ name: m.name, mfg: "This schematic", modelType: m.type, polarity: modelPolarity(m.type, m.text), category: "", values: {}, model: m.text, user: false })),
    [sch, spec.types],
  );
  const all = useMemo(() => [...local, ...(parts ?? [])], [local, parts]);
  const filtered = useMemo(
    () =>
      all.filter((p) => {
        if (pol && p.polarity && p.polarity !== pol) return false;
        if (spec.kind === "mos" && monolithic && p.modelType === "VDMOS" && p.mfg !== "This schematic") return false;
        if (spec.kind === "mos" && !monolithic && p.modelType !== "VDMOS" && p.mfg !== "This schematic") return false;
        if (dtype && p.category.toLowerCase() !== dtype && p.mfg !== "This schematic") return false;
        return matchesQuery(q, p.name, p.mfg, p.category);
      }),
    [all, pol, dtype, q, spec.kind, monolithic],
  );
  const selected = useMemo(() => all.find((p) => p.name.toLowerCase() === model.trim().toLowerCase()) ?? null, [all, model]);
  const isDefault = spec.types.includes(model.trim().toUpperCase());

  const result = () => {
    const changes: Record<string, string | null> = { Value: model.trim(), SpiceLine: extra.trim() };
    if (monolithic) changes.Value2 = formatParams(geom);
    return ed.finish(changes);
  };
  const ok = model.trim() !== "";

  const status = selected ? (
    <span className="ce-ok">
      <Check size={13} /> {selected.mfg === "This schematic" ? "Defined by a .model in this schematic" : `From the ${spec.title.toLowerCase()} list${selected.mfg ? ` · ${selected.mfg}` : ""}`}
    </span>
  ) : isDefault ? (
    <span className="ce-hint">The simulator&apos;s default {spec.title.toLowerCase()} model</span>
  ) : model.trim() ? (
    <span className="ce-warn">Not in the lists: it must be defined by a .model or an included library</span>
  ) : null;

  return (
    <Shell title={spec.title} inst={inst} def={def} ed={ed} onClose={() => close(null)} onSubmit={() => close(result())} onAll={() => onAll(result())} ok={ok} width={780}>
      <div className="ce-row">
        <Field label="Model" value={model} onChange={setModel} numeric={false} autoFocus wide placeholder={spec.types[0]} />
        <VisCheck checked={ed.visible(3)} onChange={(v) => ed.setVisible(3, v)} />
      </div>
      <div className="ce-status">{status}</div>
      <div className="ce-picker inline">
        {!settings.get().ltspiceLib && local.length === 0 ? (
          <NoLibrary />
        ) : (
          <>
            <PickerBar
              q={q}
              setQ={setQ}
              placeholder="Filter by part or maker"
              count={loading ? "loading…" : `${filtered.length.toLocaleString()} models`}
              chips={
                <>
                  {spec.kind !== "diode" && (
                    <div className="ts-segmented ce-seg">
                      {(["", "N", "P"] as const).map((p) => (
                        <button key={p} className={pol === p ? "active" : ""} onClick={() => setPol(p)}>
                          {p === "" ? "Both" : spec.kind === "bjt" ? (p === "N" ? "NPN" : "PNP") : `${p}-channel`}
                        </button>
                      ))}
                    </div>
                  )}
                  {spec.kind === "diode" && (
                    <select className="ts-input ce-select" value={dtype} aria-label="Diode type" onChange={(e) => setDtype(e.target.value)}>
                      {DIODE_TYPES.map(([v, l]) => (
                        <option key={v} value={v}>
                          {l}
                        </option>
                      ))}
                    </select>
                  )}
                </>
              }
            />
            {error && <div className="ce-warn">{error}</div>}
            <PartTable
              rows={filtered}
              columns={semiColumns(spec.kind)}
              selected={selected}
              rowKey={(p) => `${p.mfg}|${p.name}`}
              onSelect={(p) => setModel(p.name)}
              onPick={(p) => {
                setModel(p.name);
                close(ed.finish({ Value: p.name, SpiceLine: extra.trim(), ...(monolithic ? { Value2: formatParams(geom) } : {}) }));
              }}
            />
          </>
        )}
        {selected?.model && (
          <pre className="ce-model" title="Model statement">
            {selected.model}
          </pre>
        )}
      </div>
      {monolithic && (
        <>
          <div className="ce-grid three">
            {MOS_GEOMETRY.map((g) => (
              <Field key={g.key} label={g.label} unit={g.unit} value={getParam(geom, g.key)} onChange={(v) => setGeom(setParam(geom, g.key, v))} />
            ))}
          </div>
          <div className="ce-row">
            <span className="ce-hint">Geometry is written to Value2.</span>
            <VisCheck checked={ed.visible(123)} onChange={(v) => ed.setVisible(123, v)} />
          </div>
        </>
      )}
      <div className="ce-row">
        <Field label="Other instance parameters" value={extra} onChange={setExtra} numeric={false} wide placeholder={spec.kind === "mos" ? "m=2" : "area=2 temp=50"} />
        <VisCheck checked={ed.visible(39)} onChange={(v) => ed.setVisible(39, v)} />
      </div>
    </Shell>
  );
}

// ---------------------------------------------------------------- subcircuits and blocks

function ParamTable({ list, setList }: { list: ParamList; setList: (l: ParamList) => void }) {
  return (
    <div className="ce-params">
      {list.params.map(([k, v], i) => (
        <div key={i} className="ce-param-row">
          <input
            className="ts-input mono"
            value={k}
            placeholder="name"
            aria-label="Parameter name"
            onChange={(e) => setList({ ...list, params: list.params.map((p, j) => (j === i ? [e.target.value, p[1]] : p)) })}
          />
          <span className="ce-eq">=</span>
          <input
            className="ts-input mono"
            value={v}
            placeholder="value"
            aria-label={`${k} value`}
            onChange={(e) => setList({ ...list, params: list.params.map((p, j) => (j === i ? [p[0], e.target.value] : p)) })}
          />
          <button className="ts-icon-btn" aria-label={`Remove ${k}`} onClick={() => setList({ ...list, params: list.params.filter((_, j) => j !== i) })}>
            <X size={14} />
          </button>
        </div>
      ))}
      <button className="ts-btn ce-add" onClick={() => setList({ ...list, params: [...list.params, ["", ""]] })}>
        <Plus size={14} /> Add parameter
      </button>
    </div>
  );
}

function SubcktEditor(props: {
  inst: SymbolInstance;
  def: SymbolDef | null | undefined;
  block: boolean;
  close: (r: AttributeEdit | null) => void;
  onAll: (e: AttributeEdit) => void;
  onOpenSheet?: () => void;
  onOpenSymbol?: () => void;
  sheetPath?: string | null;
}) {
  const { inst, def, block, close, onAll } = props;
  const ed = useInstanceEdit(inst, def);
  const [value, setValue] = useState(() => attrOf(inst, def, "Value"));
  // Hierarchical blocks pass parameters through SpiceLine (the netlister emits `params:`).
  const [list, setList] = useState<ParamList>(() => parseParams(block ? attrOf(inst, def, "SpiceLine") : attrOf(inst, def, "SpiceLine")));
  const [value2, setValue2] = useState(() => attrOf(inst, def, "Value2"));
  const locked = !block && !!def && !!getAttr(def.attrs, "Value2") && !!getAttr(def.attrs, "SpiceModel");
  const result = () => {
    const ch: Record<string, string | null> = { SpiceLine: formatParams({ params: list.params.filter(([k]) => k.trim()), extra: list.extra }) };
    if (!block && !locked) {
      ch.Value = value.trim();
      ch.Value2 = value2.trim();
    }
    return ed.finish(ch);
  };
  const model = def ? getAttr(def.attrs, "SpiceModel") ?? getAttr(def.attrs, "ModelFile") : undefined;
  return (
    <Shell title={block ? "Hierarchical block" : "Subcircuit"} inst={inst} def={def} ed={ed} onClose={() => close(null)} onSubmit={() => close(result())} onAll={() => onAll(result())} width={600}>
      {block ? (
        <div className="ce-block-links">
          <button className="ts-btn" onClick={props.onOpenSheet} disabled={!props.onOpenSheet}>
            Open sheet
          </button>
          <button className="ts-btn" onClick={props.onOpenSymbol} disabled={!props.onOpenSymbol}>
            Open symbol
          </button>
          <span className="ce-hint mono">{props.sheetPath ?? "The block's sheet is a schematic with the same name next to this one."}</span>
        </div>
      ) : (
        <>
          <div className="ce-row">
            <Field label="Subcircuit name" value={value} onChange={setValue} numeric={false} wide autoFocus />
            <VisCheck checked={ed.visible(3)} onChange={(v) => ed.setVisible(3, v)} />
          </div>
          {locked && <span className="ce-hint">This symbol fixes the subcircuit it calls; only parameters can change.</span>}
          {(value2 || !locked) && (
            <div className="ce-row">
              <Field label="Value2" value={value2} onChange={setValue2} numeric={false} wide placeholder="optional extra fields" />
              <VisCheck checked={ed.visible(123)} onChange={(v) => ed.setVisible(123, v)} />
            </div>
          )}
          {model && <span className="ce-hint">Model file: <span className="mono">{model}</span></span>}
        </>
      )}
      <div className="ce-section-title">
        Parameters
        <VisCheck checked={ed.visible(39)} onChange={(v) => ed.setVisible(39, v)} />
      </div>
      <ParamTable list={list} setList={setList} />
      {list.extra.length > 0 && <span className="ce-hint">Also passed as written: <span className="mono">{list.extra.join(" ")}</span></span>}
    </Shell>
  );
}

// ---------------------------------------------------------------- entry points

export interface EditorContext {
  sch: Schematic;
  /** Open the full attribute table with an edit in progress. */
  all: (edit: AttributeEdit) => Promise<AttributeEdit | null>;
  openSheet?: () => void;
  openSymbol?: () => void;
  sheetPath?: string | null;
}

/** Open the assisted editor for `inst`; null when cancelled or there's no special editor (`generic`). */
export function assistedEditor(kind: ComponentKind, inst: SymbolInstance, def: SymbolDef | null | undefined, ctx: EditorContext): Promise<AttributeEdit | null> | null {
  const withAll = (render: (close: (r: AttributeEdit | null) => void, onAll: (e: AttributeEdit) => void) => ReactNode) =>
    openModal<AttributeEdit | null | { all: AttributeEdit }>((close) => render(close, (e) => close({ all: e }))).then((r) => {
      if (r && "all" in r) return ctx.all(r.all);
      return r;
    });
  switch (kind) {
    case "res":
    case "cap":
    case "ind":
      return withAll((close, onAll) => <PassiveEditor spec={PASSIVES[kind]} inst={inst} def={def} close={close} onAll={onAll} />);
    case "diode":
    case "bjt":
    case "mos":
    case "jfet":
      return withAll((close, onAll) => <SemiEditor spec={SEMIS[kind]} inst={inst} def={def} sch={ctx.sch} close={close} onAll={onAll} />);
    case "subckt":
    case "block":
      return withAll((close, onAll) => (
        <SubcktEditor
          inst={inst}
          def={def}
          block={kind === "block"}
          close={close}
          onAll={onAll}
          onOpenSheet={ctx.openSheet ? () => (close(null), ctx.openSheet!()) : undefined}
          onOpenSymbol={ctx.openSymbol ? () => (close(null), ctx.openSymbol!()) : undefined}
          sheetPath={ctx.sheetPath}
        />
      ));
    default:
      return null;
  }
}

