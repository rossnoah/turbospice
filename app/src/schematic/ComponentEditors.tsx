/**
 * Assisted-mode component editors (right-click on a part's body): one dialog
 * per kind of part, with a field per parameter, live hints, and a picker
 * over the component lists.
 *
 * - R / C / L / ferrite beads: value plus tolerance, ratings and parasitics
 *   (SpiceLine); a parsed-value hint with the `M` = milli warning; standard
 *   values; stock parts; behavioural values (`R=V(a)*2`) are accepted;
 * - D / Q / M / J: pick a model from the component lists (LTspice's, or our
 *   starter models), the schematic's own `.model`s and the files it
 *   includes; a model that is a `.subckt` makes the part an X instance;
 * - X (subcircuits) and hierarchical blocks: LTspice's three netlisting
 *   rules, a subcircuit name list from the model file and a parameter table
 *   with the declared defaults;
 * - B, E/F/G/H, S/W, T and O: light editors over their value text.
 *
 * Every editor returns an `AttributeEdit` (attributes + windows, and a new
 * symbol name when the editor swaps it); unchanged attributes keep their
 * original file text. Failed checks are warnings, never a disabled OK.
 */
import { AlertTriangle, Check, ChevronDown, ChevronRight, ListFilter, Loader2, Package, Plus, RotateCcw, Settings2, Star, X } from "lucide-react";
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { dirname } from "../bridge";
import { openSchematic, type CmpKind, type CmpPart } from "../bridge/engine";
import { componentParts, e96Resistors, findSubckt, includedFiles, myParts, saveMyPart, scanBundled, scanLibraries, type PartsSource, type ScannedFile, type SubcktDef } from "../bridge/library";
import { getAttr, type AttrWindow, type Schematic, type SymbolDef, type SymbolInstance } from "../model/schematic";
import { Dialog, openModal, promptDialog } from "../ui/modal";
import { notify } from "../ui/toast";
import type { AttributeEdit } from "./AttributeDialog";
import type { SchematicController } from "./controller";
import {
  attrOf,
  componentKind,
  formatParams,
  formatSpiceNumber,
  getParam,
  isVisible,
  nearestStandard,
  parseParams,
  prefixOf,
  quote,
  setParam,
  subcktNameKey,
  unquote,
  windowIdOf,
  withAttrs,
  withVisibility,
  type ComponentKind,
  type ParamList,
  initialSubcktState,
  subcktChanges,
  type SubcktState,
} from "./instAttrs";
import { evalParamValue, paramEnv, type ParamEnv } from "./paramEval";
import { SimResultsCard } from "./SimResultsCard";
import { SymbolPreview } from "./SymbolPreview";
import { classifyValue, parseSpiceNumber, siText, valueHint, type TrapKind } from "./units";
import "./componentEditors.css";
import { platformText } from "../commands/platformText";

export { componentKind, type ComponentKind };

// ---------------------------------------------------------------- shared UI

interface ValueFieldProps {
  label: string;
  unit?: string;
  value: string;
  onChange: (v: string) => void;
  placeholder?: string;
  /** Plain hint text under the field. */
  hint?: ReactNode;
  /** Check the value as a number (`false` for model names and free text). */
  numeric?: boolean;
  /** Which `M` trap rule applies. */
  trap?: TrapKind;
  env?: ParamEnv;
  autoFocus?: boolean;
  wide?: boolean;
  /** Accept `R=...`-style behavioural values (shows a badge). */
  behavioural?: boolean;
}

/** What a value field says about its text: "= 4.7 kΩ", a warning, a fix. */
export function describeValue(value: string, unit: string, trap: TrapKind, env?: ParamEnv, behavioural = false): { hint: string | null; warning: string | null; fix: string | null; badge: string | null } {
  const kind = classifyValue(value);
  if (kind === "empty") return { hint: null, warning: null, fix: null, badge: null };
  if (kind === "behavioural") {
    return behavioural
      ? { hint: "An expression, evaluated during the simulation", warning: null, fix: null, badge: "Behavioural" }
      : { hint: null, warning: "Not a number: it is passed to SPICE as written", fix: null, badge: null };
  }
  if (kind === "param") {
    if (!env) return { hint: "A parameter expression", warning: null, fix: null, badge: null };
    const r = evalParamValue(value, env);
    if (r.value === null) return { hint: null, warning: r.error ? `Can't evaluate: ${r.error}` : null, fix: null, badge: null };
    return { hint: `= ${siText(r.value, unit)}${r.stepped ? " (first .step value; this is stepped)" : ""}`, warning: null, fix: null, badge: r.stepped ? "Stepped" : null };
  }
  if (kind === "text") return { hint: null, warning: "Not a number: it is passed to SPICE as written", fix: null, badge: null };
  const h = valueHint(value, unit, trap);
  return { hint: h.text, warning: h.warning, fix: h.fix, badge: null };
}

function ValueField(props: ValueFieldProps) {
  const { label, unit = "", value, onChange, placeholder, hint, numeric = true, trap = "other", env, autoFocus, wide, behavioural } = props;
  const d = numeric ? describeValue(value, unit, trap, env, behavioural) : { hint: null, warning: null, fix: null, badge: null };
  return (
    <label className={`ce-field${wide ? " wide" : ""}`}>
      <span className="ce-label">
        {label}
        {d.badge && <span className={`ce-badge${d.badge === "Behavioural" ? " beh" : ""}`}>{d.badge}</span>}
      </span>
      <span className={`ce-input-wrap${d.warning ? " warn" : ""}`}>
        <input
          className="ts-input mono"
          value={value}
          placeholder={placeholder}
          autoFocus={autoFocus}
          spellCheck={false}
          aria-label={label}
          onChange={(e) => onChange(e.target.value)}
        />
        {unit && <span className="ce-unit">{unit}</span>}
      </span>
      {d.hint && <span className="ce-parsed mono">{d.hint}</span>}
      {d.warning && (
        <span className="ce-warn ce-warn-line" role="alert">
          <AlertTriangle size={12} /> {d.warning}
          {d.fix && (
            <button
              type="button"
              className="ce-fix"
              onClick={(e) => {
                e.preventDefault();
                onChange(d.fix!);
              }}
            >
              Use {d.fix}
            </button>
          )}
        </span>
      )}
      {hint && !d.warning && <span className="ce-hint">{hint}</span>}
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
  const [symbol, setSymbol] = useState(inst.name);
  const visible = (id: number) => isVisible({ ...inst, windows }, def, id);
  const setVisible = (id: number, v: boolean) => setWindows((w) => withVisibility(inst, def, w, id, v));
  const finish = (changes: Record<string, string | null>): AttributeEdit => {
    const out: AttributeEdit = { attrs: withAttrs(inst, def, { InstName: instName.trim() || attrOf(inst, def, "InstName"), ...changes }), windows };
    if (symbol !== inst.name) out.symbol = symbol;
    return out;
  };
  return { windows, instName, setInstName, visible, setVisible, finish, symbol, setSymbol };
}

interface ShellProps {
  title: string;
  inst: SymbolInstance;
  def: SymbolDef | null | undefined;
  ed: ReturnType<typeof useInstanceEdit>;
  ctx: EditorContext;
  onClose: () => void;
  onSubmit: () => void;
  onAll: () => void;
  children: ReactNode;
  width?: number;
  side?: ReactNode;
  badges?: ReactNode;
  /** Read-only part: OK just closes. */
  readOnlyName?: boolean;
}

/** Common frame: preview, instance name, description; fields; results; footer. */
function Shell({ title, inst, def, ed, ctx, onClose, onSubmit, onAll, children, width = 560, side, badges }: ShellProps) {
  const desc = def ? getAttr(def.attrs, "Description") : undefined;
  const name = ed.symbol.split(/[\\/]+/).pop() ?? ed.symbol;
  const clash = useMemo(() => {
    const n = ed.instName.trim().toLowerCase();
    if (!n || n === attrOf(inst, def, "InstName").toLowerCase()) return false;
    return ctx.sch.symbols.some((s) => s.id !== inst.id && (getAttr(s.attrs, "InstName") ?? "").toLowerCase() === n);
  }, [ed.instName, ctx.sch, inst, def]);
  return (
    <Dialog
      title={`${ed.instName || name} · ${title}`}
      onClose={onClose}
      onSubmit={onSubmit}
      width={side ? Math.max(width, 980) : width}
      className="ce-dialog"
      footer={
        <>
          <button className="ts-btn" onClick={onAll} title={platformText("Every attribute, with visibility (Ctrl+right-click)")}>
            <Settings2 size={14} /> All attributes…
          </button>
          <span style={{ flex: 1 }} />
          <button className="ts-btn" onClick={onClose}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={onSubmit}>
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
              {clash && (
                <span className="ce-warn">
                  <AlertTriangle size={12} /> Another part is already called {ed.instName.trim()}.
                </span>
              )}
              <div className="ce-sym">
                <span className="mono">{name}</span>
                {desc && <span> · {desc}</span>}
                {badges}
              </div>
            </div>
          </div>
          {children}
          {ctx.ctrl && <SimResultsCard ctrl={ctx.ctrl} instId={inst.id} />}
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
  group?: (r: T) => string;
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

interface LibParts {
  parts: CmpPart[];
  source: PartsSource;
  loading: boolean;
  error: string | null;
}

/** Parts of a component list (LTspice's or our starter set) plus the user's own, loaded on demand. */
function useLibParts(kind: CmpKind | null): LibParts {
  const [state, setState] = useState<LibParts>({ parts: [], source: "none", loading: !!kind, error: null });
  useEffect(() => {
    if (!kind) return;
    let live = true;
    componentParts(kind)
      .then((r) => {
        if (!live) return;
        let parts = r.parts;
        if (kind === "res" && (r.source !== "ltspice" || !parts.length)) parts = e96Resistors();
        setState({ parts: [...parts, ...myParts(kind)], source: kind === "res" && r.source !== "ltspice" ? "starter" : r.source, loading: false, error: null });
      })
      .catch((e: unknown) => live && setState({ parts: kind === "res" ? [...e96Resistors(), ...myParts(kind)] : myParts(kind), source: "none", loading: false, error: e instanceof Error ? e.message : String(e) }));
    return () => {
      live = false;
    };
  }, [kind]);
  return state;
}

/** Library files the schematic includes (`.lib`/`.inc`), scanned for models and subcircuits. */
function useIncluded(files: string[], dir: string | null): { scanned: ScannedFile[]; loading: boolean } {
  const key = JSON.stringify([files, dir]);
  const [state, setState] = useState<{ key: string; scanned: ScannedFile[] } | null>(null);
  useEffect(() => {
    if (!files.length) return;
    let live = true;
    scanLibraries(files, dir)
      .then((scanned) => live && setState({ key, scanned }))
      .catch(() => live && setState({ key, scanned: [] }));
    return () => {
      live = false;
    };
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  if (!files.length) return { scanned: [], loading: false };
  return { scanned: state?.key === key ? state.scanned : [], loading: state?.key !== key };
}

function SourceNote({ source, what }: { source: PartsSource; what: string }) {
  if (source === "ltspice") return null;
  return (
    <div className="ce-nolib">
      <Package size={16} />
      <span>
        {source === "starter"
          ? `TurboSpice starter ${what}: first-order fits from datasheet figures. Set the LTspice library folder in Settings › Symbol library for the full lists.`
          : `No ${what} list available. Set the LTspice library folder in Settings › Symbol library.`}
      </span>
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

// ---------------------------------------------------------------- R / C / L / bead

interface PassiveSpec {
  kind: "res" | "cap" | "ind" | "bead";
  title: string;
  valueLabel: string;
  unit: string;
  /** SpiceLine parameters with labels and units. */
  params: { key: string; label: string; unit: string; hint?: string; placeholder?: string }[];
  db: CmpKind;
  /** Behavioural form accepted in Value (`R=`, `Q=`, `Flux=`). */
  behavioural: string;
}

const PASSIVES: Record<PassiveSpec["kind"], PassiveSpec> = {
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
    db: "res",
    behavioural: "R=",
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
    behavioural: "Q=",
  },
  ind: {
    kind: "ind",
    title: "Inductor",
    valueLabel: "Inductance",
    unit: "H",
    params: [
      { key: "Ipk", label: "Peak current rating", unit: "A" },
      { key: "Rser", label: "Series resistance", unit: "Ω", placeholder: "1m (default)" },
      { key: "Rpar", label: "Parallel resistance", unit: "Ω" },
      { key: "Cpar", label: "Parallel capacitance", unit: "F" },
    ],
    db: "ind",
    behavioural: "Flux=",
  },
  bead: {
    kind: "bead",
    title: "Ferrite bead",
    valueLabel: "Inductance",
    unit: "H",
    params: [
      { key: "Ipk", label: "Rated current", unit: "A" },
      { key: "Rser", label: "DC resistance", unit: "Ω" },
      { key: "Rpar", label: "Parallel resistance", unit: "Ω", hint: "Sets the impedance peak" },
      { key: "Cpar", label: "Parallel capacitance", unit: "F" },
    ],
    db: "bead",
    behavioural: "",
  },
};

/** |Z| of a bead (L + Rser) ∥ Rpar ∥ Cpar at frequency f. */
export function beadImpedance(v: Record<string, number>, f: number): number {
  const w = 2 * Math.PI * f;
  const zs = { re: v.rser ?? 0, im: w * (v.l ?? 0) };
  let y = { re: 0, im: 0 };
  const add = (re: number, im: number) => (y = { re: y.re + re, im: y.im + im });
  const d = zs.re * zs.re + zs.im * zs.im;
  if (d > 0) add(zs.re / d, -zs.im / d);
  if (v.rpar) add(1 / v.rpar, 0);
  if (v.cpar) add(0, w * v.cpar);
  const m = Math.hypot(y.re, y.im);
  return m > 0 ? 1 / m : Infinity;
}

const CAP_COLUMNS: Column<CmpPart>[] = [
  { key: "c", label: "C", width: "70px", align: "right", text: (p) => num(p.values.c, "F"), sort: (p) => p.values.c ?? 0 },
  { key: "mfg", label: "Maker", width: "110px", text: (p) => (p.user ? `${p.mfg || "mine"} ★` : p.mfg) },
  { key: "pn", label: "Part number", width: "1.6fr", text: (p) => p.name },
  { key: "type", label: "Type", width: "1fr", text: (p) => p.category },
  { key: "v", label: "V", width: "46px", align: "right", text: (p) => num(p.values.v), sort: (p) => p.values.v ?? 0 },
  { key: "rser", label: "ESR", width: "70px", align: "right", text: (p) => num(p.values.rser, "Ω"), sort: (p) => p.values.rser ?? 0 },
];

const IND_COLUMNS: Column<CmpPart>[] = [
  { key: "l", label: "L", width: "70px", align: "right", text: (p) => num(p.values.l, "H"), sort: (p) => p.values.l ?? 0 },
  { key: "mfg", label: "Maker", width: "110px", text: (p) => (p.user ? `${p.mfg || "mine"} ★` : p.mfg) },
  { key: "pn", label: "Part number", width: "1.6fr", text: (p) => p.name },
  { key: "ipk", label: "Ipk", width: "56px", align: "right", text: (p) => num(p.values.ipk, "A"), sort: (p) => p.values.ipk ?? 0 },
  { key: "rser", label: "Rser", width: "62px", align: "right", text: (p) => num(p.values.rser, "Ω"), sort: (p) => p.values.rser ?? 0 },
];

const BEAD_COLUMNS: Column<CmpPart>[] = [
  { key: "pn", label: "Part number", width: "1.6fr", text: (p) => p.name },
  { key: "mfg", label: "Maker", width: "110px", text: (p) => (p.user ? `${p.mfg || "mine"} ★` : p.mfg) },
  { key: "z", label: "Z@100MHz", width: "78px", align: "right", text: (p) => num(beadImpedance(p.values, 1e8), "Ω"), sort: (p) => beadImpedance(p.values, 1e8) },
  { key: "ipk", label: "Ipk", width: "56px", align: "right", text: (p) => num(p.values.ipk, "A"), sort: (p) => p.values.ipk ?? 0 },
  { key: "rser", label: "Rdc", width: "62px", align: "right", text: (p) => num(p.values.rser, "Ω"), sort: (p) => p.values.rser ?? 0 },
];

const RES_COLUMNS: Column<CmpPart>[] = [
  { key: "r", label: "R", width: "80px", align: "right", text: (p) => num(p.values.r, "Ω"), sort: (p) => p.values.r ?? 0 },
  { key: "mfg", label: "Series / maker", width: "1fr", text: (p) => (p.user ? `${p.mfg || "mine"} ★` : p.mfg || "Standard") },
  { key: "pn", label: "Part number", width: "1fr", text: (p) => p.name },
  { key: "pwr", label: "Power", width: "62px", align: "right", text: (p) => num(p.values.power, "W"), sort: (p) => p.values.power ?? 0 },
  { key: "tol", label: "Tol.", width: "52px", align: "right", text: (p) => (p.values.tol !== undefined ? `${p.values.tol}%` : ""), sort: (p) => p.values.tol ?? 0 },
];

const VALUE_KEY: Record<PassiveSpec["kind"], string> = { res: "r", cap: "c", ind: "l", bead: "l" };

/** Values a stock part writes into the instance (LTspice's conventions). */
export function stockFields(kind: PassiveSpec["kind"], p: CmpPart): { value: string; params: Record<string, string>; info: Record<string, string> } {
  const v = p.values;
  const f = (x: number | undefined) => (x === undefined ? "" : formatSpiceNumber(x));
  if (kind === "cap") {
    return {
      value: f(v.c),
      params: { V: f(v.v), Irms: f(v.irms), Rser: f(v.rser), Lser: f(v.lser), Rpar: "", Cpar: "" },
      info: { mfg: p.mfg, pn: p.name, type: p.category },
    };
  }
  if (kind === "res") {
    return { value: f(v.r), params: { tol: v.tol !== undefined ? String(v.tol) : "", pwr: f(v.power) }, info: p.name ? { mfg: p.mfg, pn: p.name } : {} };
  }
  return {
    value: f(v.l),
    params: { Ipk: f(v.ipk), Rser: f(v.rser), Rpar: f(v.rpar), Cpar: f(v.cpar) },
    info: { mfg: p.mfg, pn: p.name },
  };
}

/** The current editor values as a part record ("Add to my parts"). */
export function partFromFields(kind: PassiveSpec["kind"], name: string, value: string, line: ParamList): CmpPart | null {
  const v = parseSpiceNumber(value);
  if (v === null) return null;
  const n = (k: string) => parseSpiceNumber(getParam(line, k)) ?? undefined;
  const values: Record<string, number> = {};
  const put = (k: string, x: number | undefined) => x !== undefined && (values[k] = x);
  put(VALUE_KEY[kind], v);
  if (kind === "cap") {
    put("v", n("V"));
    put("irms", n("Irms"));
    put("rser", n("Rser"));
    put("lser", n("Lser"));
  } else if (kind === "res") {
    put("power", n("pwr"));
    put("tol", n("tol"));
  } else {
    put("ipk", n("Ipk"));
    put("rser", n("Rser"));
    put("rpar", n("Rpar"));
    put("cpar", n("Cpar"));
  }
  return { name, mfg: unquote(getParam(line, "mfg")) || "My parts", modelType: "", polarity: "", category: unquote(getParam(line, "type")), values, model: null, user: true };
}

function bareSymbol(name: string): string {
  return (name.split(/[\\/]+/).pop() ?? name).toLowerCase();
}

/** `ind` ↔ `ind2` (the variant with a phase dot), keeping any folder. */
export function phaseDotSymbol(name: string, dot: boolean): string | null {
  const bare = bareSymbol(name);
  if (bare !== "ind" && bare !== "ind2") return null;
  const prefix = name.slice(0, name.length - bare.length);
  return prefix + (dot ? "ind2" : "ind");
}

function PassiveEditor({ spec, inst, def, ctx, close, onAll }: { spec: PassiveSpec; inst: SymbolInstance; def: SymbolDef | null | undefined; ctx: EditorContext; close: (r: AttributeEdit | null) => void; onAll: (e: AttributeEdit) => void }) {
  const ed = useInstanceEdit(inst, def);
  const [value, setValue] = useState(() => attrOf(inst, def, "Value"));
  const [line, setLine] = useState<ParamList>(() => parseParams(attrOf(inst, def, "SpiceLine"), attrOf(inst, def, "SpiceLine2")));
  const [showPicker, setShowPicker] = useState(false);
  const { parts, loading, source } = useLibParts(showPicker ? spec.db : null);
  const [q, setQ] = useState("");
  const [near, setNear] = useState(true);
  const [sel, setSel] = useState<CmpPart | null>(null);
  const env = useMemo(() => paramEnv(ctx.sch), [ctx.sch]);
  const noiseless = line.extra.some((t) => t.toLowerCase() === "noiseless");
  const kind = classifyValue(value);
  const behavioural = kind === "behavioural";
  const target = kind === "number" ? parseSpiceNumber(value.trim()) : kind === "param" ? evalParamValue(value, env).value : null;
  const dotSym = phaseDotSymbol(ed.symbol, true);
  const trap: TrapKind = spec.kind === "bead" ? "ind" : spec.kind;

  const result = () => ed.finish({ Value: value.trim(), SpiceLine: formatParams(line), SpiceLine2: null });

  const applyPart = (p: CmpPart) => {
    const s = stockFields(spec.kind, p);
    setValue(s.value);
    let l = line;
    for (const [k, v] of Object.entries(s.params)) l = setParam(l, k, v);
    for (const k of ["mfg", "pn", "type"]) l = setParam(l, k, "");
    for (const [k, v] of Object.entries(s.info)) if (v) l = setParam(l, k, quote(v));
    setLine(l);
    setSel(p);
  };

  const addToMine = async () => {
    const name = await promptDialog("Add to my parts", "Part number or name", unquote(getParam(line, "pn")) || `${spec.title} ${value.trim()}`);
    if (!name?.trim()) return;
    const p = partFromFields(spec.kind, name.trim(), value, line);
    if (!p) {
      notify("Enter a numeric value first.", "warn");
      return;
    }
    saveMyPart(spec.db, p);
    notify(`Saved ${name.trim()} to My parts.`, "success", 2000);
  };

  const filtered = useMemo(() => {
    const key = VALUE_KEY[spec.kind];
    return parts.filter((p) => {
      if (near && target && target > 0 && spec.kind !== "bead") {
        const x = p.values[key];
        if (!x || Math.abs(Math.log(x / target)) > 0.11) return false;
      }
      return matchesQuery(q, p.name, p.mfg, p.category, num(p.values[key]));
    });
  }, [parts, q, near, target, spec.kind]);

  const std = !behavioural && spec.kind !== "ind" && spec.kind !== "bead" && target && target > 0 ? (["E12", "E24", "E96"] as const).map((s) => [s, nearestStandard(target, s)] as const) : [];
  const info = ["mfg", "pn", "type"].map((k) => [k, unquote(getParam(line, k))] as const).filter(([, v]) => v);
  const what = spec.kind === "cap" ? "capacitors" : spec.kind === "ind" ? "inductors" : spec.kind === "bead" ? "ferrite beads" : "resistors";
  const columns = spec.kind === "cap" ? CAP_COLUMNS : spec.kind === "ind" ? IND_COLUMNS : spec.kind === "bead" ? BEAD_COLUMNS : RES_COLUMNS;

  const side =
    showPicker && !behavioural ? (
      <div className="ce-picker">
        <div className="ce-section-title">
          Stock {what}
          <button className="ts-icon-btn" aria-label="Hide parts list" onClick={() => setShowPicker(false)}>
            <X size={14} />
          </button>
        </div>
        {spec.kind !== "res" && <SourceNote source={source} what={what} />}
        {loading ? (
          <div className="ce-nolib">
            <Loader2 size={16} className="spin" /> Loading parts…
          </div>
        ) : (
          <>
            <PickerBar
              q={q}
              setQ={setQ}
              placeholder="Filter by value, part number, maker or type"
              count={`${filtered.length.toLocaleString()} parts`}
              chips={
                target && spec.kind !== "bead" ? (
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
              columns={columns}
              selected={sel}
              rowKey={(p) => `${p.mfg}|${p.name}|${p.values[VALUE_KEY[spec.kind]]}|${p.user ? 1 : 0}`}
              onSelect={applyPart}
              onPick={(p) => applyPart(p)}
              rank={target && spec.kind !== "bead" ? (p) => Math.abs(Math.log((p.values[VALUE_KEY[spec.kind]] ?? 1) / target)) : null}
            />
          </>
        )}
      </div>
    ) : null;

  const rserBlank = spec.kind === "ind" && !getParam(line, "Rser").trim();
  return (
    <Shell
      title={spec.title}
      inst={inst}
      def={def}
      ed={ed}
      ctx={ctx}
      onClose={() => close(null)}
      onSubmit={() => close(result())}
      onAll={() => onAll(result())}
      side={side}
      badges={behavioural ? <span className="ce-badge beh">Behavioural</span> : null}
    >
      <div className="ce-row">
        <ValueField
          label={spec.valueLabel}
          unit={behavioural ? "" : spec.unit}
          value={value}
          onChange={setValue}
          autoFocus
          wide
          trap={trap}
          env={env}
          behavioural={!!spec.behavioural}
          hint={spec.behavioural ? `Or a behavioural ${spec.behavioural}… expression` : undefined}
        />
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
      {rserBlank && (
        <div className="ce-banner" role="note" title="The simulator adds this series resistance when Rser is blank">
          Rser blank: 1 mΩ is added. Enter 0 for an ideal inductor.
        </div>
      )}
      <div className="ce-grid">
        {spec.params.map((p) => (
          <ValueField key={p.key} label={p.label} unit={p.unit} value={getParam(line, p.key)} hint={p.hint} placeholder={p.placeholder} env={env} onChange={(v) => setLine(setParam(line, p.key, v))} />
        ))}
      </div>
      <div className="ce-row ce-checks">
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
        {spec.kind === "ind" && dotSym && (
          <label className="ts-check" title="Swaps the symbol between ind and ind2 (with a phase dot for coupled inductors)">
            <input type="checkbox" checked={bareSymbol(ed.symbol) === "ind2"} onChange={(e) => ed.setSymbol(phaseDotSymbol(ed.symbol, e.target.checked) ?? ed.symbol)} />
            Show phase dot
          </label>
        )}
      </div>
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
      {!behavioural && (
        <div className="ce-row ce-actions">
          {!showPicker && (
            <button className="ts-btn ce-pick-btn" onClick={() => setShowPicker(true)}>
              <Package size={14} className="ic-blue" /> Choose a stock {what.replace(/s$/, "")}…
            </button>
          )}
          <button className="ts-btn" onClick={() => void addToMine()} title="Remember these values as a part in My parts">
            <Star size={14} className="ic-amber" /> Add to my parts…
          </button>
        </div>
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

const THIS_SCHEMATIC = "This schematic";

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
  const n = bareSymbol(symbolName);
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
    { key: "mfg", label: "Maker / file", width: "1.1fr", text: (p) => (p.user ? `${p.mfg || "user"} ★` : p.mfg) },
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

/** Models and subcircuits of included library files as picker rows, labelled by file. */
export function includedModelParts(scanned: ScannedFile[], types: string[]): CmpPart[] {
  const out: CmpPart[] = [];
  for (const f of scanned) {
    const label = f.file.split(/[\\/]+/).pop() ?? f.file;
    for (const m of f.models) {
      if (!types.includes(m.modelType)) continue;
      out.push({ name: m.name, mfg: label, modelType: m.modelType, polarity: m.polarity, category: "", values: {}, model: m.text, user: false });
    }
    for (const s of f.subckts) {
      out.push({ name: s.name, mfg: label, modelType: "SUBCKT", polarity: "", category: "subckt", values: {}, model: `.subckt ${s.name} ${s.pins.join(" ")}`, user: false });
    }
  }
  return out;
}

/** Symbol pins in SpiceOrder paired with a subcircuit's pins (for the X-override pin check). */
export function pinPairs(def: SymbolDef | null | undefined, sub: SubcktDef): { sym: string; sub: string }[] {
  const pins = [...(def?.pins ?? [])].sort((a, b) => (a.order || 1e9) - (b.order || 1e9));
  const n = Math.max(pins.length, sub.pins.length);
  return Array.from({ length: n }, (_, i) => ({ sym: pins[i]?.name ?? "—", sub: sub.pins[i] ?? "—" }));
}

function SemiEditor(props: { spec: SemiSpec; inst: SymbolInstance; def: SymbolDef | null | undefined; ctx: EditorContext; close: (r: AttributeEdit | null) => void; onAll: (e: AttributeEdit) => void }) {
  const { spec, inst, def, ctx, close, onAll } = props;
  const ed = useInstanceEdit(inst, def);
  const [model, setModel] = useState(() => attrOf(inst, def, "Value"));
  const [extra, setExtra] = useState(() => attrOf(inst, def, "SpiceLine"));
  const [geom, setGeom] = useState<ParamList>(() => parseParams(attrOf(inst, def, "Value2")));
  const [geomOpen, setGeomOpen] = useState(() => !!attrOf(inst, def, "Value2").trim());
  const symPrefix = (def ? getAttr(def.attrs, "Prefix") ?? "" : "").toUpperCase();
  const symPol = symPrefix.length > 1 && /^[QMJ][NP]$/.test(symPrefix) ? (symPrefix.charAt(1) as "N" | "P") : "";
  const [pol, setPol] = useState<"" | "N" | "P">(symPol);
  const [dtype, setDtype] = useState(() => (spec.kind === "diode" ? diodeTypeFor(inst.name) : ""));
  const [q, setQ] = useState("");
  const { parts, loading, error, source } = useLibParts(spec.db);
  const files = useMemo(() => includedFiles(ctx.sch), [ctx.sch]);
  const { scanned } = useIncluded(files, ctx.schematicDir ?? null);
  const monolithic = spec.kind === "mos" && (def?.pins.length ?? 0) >= 4;

  const local: CmpPart[] = useMemo(
    () =>
      schematicModels(ctx.sch)
        .filter((m) => spec.types.includes(m.type))
        .map((m) => ({ name: m.name, mfg: THIS_SCHEMATIC, modelType: m.type, polarity: modelPolarity(m.type, m.text), category: "", values: {}, model: m.text, user: false })),
    [ctx.sch, spec.types],
  );
  const included = useMemo(() => includedModelParts(scanned, spec.types), [scanned, spec.types]);
  const all = useMemo(() => [...local, ...included, ...parts], [local, included, parts]);
  const isLocal = (p: CmpPart) => p.mfg === THIS_SCHEMATIC || p.modelType === "SUBCKT" || included.includes(p);
  const filtered = useMemo(
    () =>
      all.filter((p) => {
        if (pol && p.polarity && p.polarity !== pol) return false;
        if (spec.kind === "mos" && monolithic && p.modelType === "VDMOS" && !isLocal(p)) return false;
        if (spec.kind === "mos" && !monolithic && p.modelType !== "VDMOS" && !isLocal(p)) return false;
        if (dtype && p.category.toLowerCase() !== dtype && !isLocal(p)) return false;
        return matchesQuery(q, p.name, p.mfg, p.category);
      }),
    [all, pol, dtype, q, spec.kind, monolithic], // eslint-disable-line react-hooks/exhaustive-deps
  );
  const selected = useMemo(() => all.find((p) => p.name.toLowerCase() === model.trim().toLowerCase()) ?? null, [all, model]);
  const isDefault = spec.types.includes(model.trim().toUpperCase());
  // A model that is a .subckt in an included file: the part must netlist as X.
  const sub = useMemo(() => (selected && selected.modelType !== "SUBCKT" ? null : findSubckt(scanned, model)), [scanned, model, selected]);
  const instPrefix = getAttr(inst.attrs, "Prefix");

  const changes = (m: string): Record<string, string | null> => {
    const c: Record<string, string | null> = { Value: m.trim(), SpiceLine: extra.trim() };
    if (monolithic) c.Value2 = formatParams(geom);
    const isSub = !!findSubckt(scanned, m) && !all.some((p) => p.modelType !== "SUBCKT" && p.name.toLowerCase() === m.trim().toLowerCase());
    if (isSub) c.Prefix = "X";
    else if (instPrefix?.toUpperCase() === "X" && symPrefix !== "X") c.Prefix = null;
    return c;
  };
  const result = () => ed.finish(changes(model));

  const status = sub ? (
    <span className="ce-ok">
      <Check size={13} /> Subcircuit in {sub.file.file}: netlisted as an X instance
    </span>
  ) : selected ? (
    <span className="ce-ok">
      <Check size={13} />{" "}
      {selected.mfg === THIS_SCHEMATIC ? "Defined by a .model in this schematic" : isLocal(selected) ? `Defined in ${selected.mfg}` : `From the ${source === "starter" ? "starter" : ""} ${spec.title.toLowerCase()} list${selected.mfg ? ` · ${selected.mfg}` : ""}`}
    </span>
  ) : isDefault ? (
    <span className="ce-hint">The simulator&apos;s default {spec.title.toLowerCase()} model</span>
  ) : model.trim() ? (
    <span className="ce-warn">
      <AlertTriangle size={12} /> Not in the lists: it must be defined by a .model or an included library
    </span>
  ) : null;

  const pairs = sub ? pinPairs(def, sub.def) : [];
  const pinMismatch = sub ? (def?.pins.length ?? 0) !== sub.def.pins.length : false;

  return (
    <Shell
      title={spec.title}
      inst={inst}
      def={def}
      ed={ed}
      ctx={ctx}
      onClose={() => close(null)}
      onSubmit={() => close(result())}
      onAll={() => onAll(result())}
      width={780}
      badges={sub ? <span className="ce-badge sub">Prefix X</span> : null}
    >
      <div className="ce-row">
        <ValueField label="Model" value={model} onChange={setModel} numeric={false} autoFocus wide placeholder={spec.types[0]} />
        <VisCheck checked={ed.visible(3)} onChange={(v) => ed.setVisible(3, v)} />
      </div>
      <div className="ce-status">{status}</div>
      {sub && (
        <div className={`ce-pins${pinMismatch ? " bad" : ""}`} aria-label="Pin order">
          <span className="ce-hint">{pinMismatch ? `The symbol has ${def?.pins.length ?? 0} pins but ${sub.def.name} has ${sub.def.pins.length}.` : "Pin order (symbol → subcircuit):"}</span>
          {pairs.map((p, i) => (
            <span key={i} className="ce-pin mono">
              {p.sym}→{p.sub}
            </span>
          ))}
        </div>
      )}
      <div className="ce-picker inline">
        <SourceNote source={source} what={{ diode: "diode models", bjt: "transistor models", mos: "MOSFET models", jfet: "JFET models" }[spec.kind]} />
        <PickerBar
          q={q}
          setQ={setQ}
          placeholder="Filter by part, maker or file"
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
          rowKey={(p) => `${p.mfg}|${p.name}|${p.modelType}`}
          onSelect={(p) => setModel(p.name)}
          onPick={(p) => {
            setModel(p.name);
            close(ed.finish(changes(p.name)));
          }}
        />
        {selected?.model && (
          <pre className="ce-model" title="Model statement">
            {selected.model}
          </pre>
        )}
      </div>
      {monolithic && (
        <div className="ce-collapse">
          <button className="ce-collapse-head" onClick={() => setGeomOpen(!geomOpen)} aria-expanded={geomOpen}>
            {geomOpen ? <ChevronDown size={13} /> : <ChevronRight size={13} />} Geometry (L, W, areas…)
            <span className="ce-hint mono">{formatParams(geom)}</span>
          </button>
          {geomOpen && (
            <>
              <div className="ce-grid three">
                {MOS_GEOMETRY.map((g) => (
                  <ValueField key={g.key} label={g.label} unit={g.unit} value={getParam(geom, g.key)} onChange={(v) => setGeom(setParam(geom, g.key, v))} />
                ))}
              </div>
              <div className="ce-row">
                <span className="ce-hint">Geometry is written to Value2.</span>
                <VisCheck checked={ed.visible(123)} onChange={(v) => ed.setVisible(123, v)} />
              </div>
            </>
          )}
        </div>
      )}
      <div className="ce-row">
        <ValueField label="Other instance parameters" value={extra} onChange={setExtra} numeric={false} wide placeholder={spec.kind === "mos" ? "m=2" : "area=2 temp=50"} />
        <VisCheck checked={ed.visible(39)} onChange={(v) => ed.setVisible(39, v)} />
      </div>
    </Shell>
  );
}

// ---------------------------------------------------------------- subcircuits and blocks

const TABLE_LABEL: Record<string, string> = { Value2: "Value2", SpiceLine: "SpiceLine", SpiceLine2: "SpiceLine2" };

function ParamTable(props: {
  list: ParamList;
  setList: (l: ParamList) => void;
  /** Declared subcircuit parameters (lower-case name → definition), to flag unknown names. */
  declared: Map<string, { default: string; description: string }> | null;
  /** The symbol's own value of this attribute (per-row restore). */
  symDefault: ParamList;
  env?: ParamEnv;
}) {
  const { list, setList, declared, symDefault } = props;
  return (
    <div className="ce-params">
      {list.params.map(([k, v], i) => {
        const d = declared?.get(k.toLowerCase());
        const unknown = !!declared && declared.size > 0 && !!k.trim() && !d;
        const sd = getParam(symDefault, k);
        const restoreTo = sd !== "" ? sd : d ? null : undefined;
        return (
          <div key={i} className={`ce-param-row${unknown ? " unknown" : ""}`}>
            <input
              className="ts-input mono"
              value={k}
              placeholder="name"
              aria-label="Parameter name"
              title={d?.description || undefined}
              onChange={(e) => setList({ ...list, params: list.params.map((p, j) => (j === i ? [e.target.value, p[1]] : p)) })}
            />
            <span className="ce-eq">=</span>
            <input
              className="ts-input mono"
              value={v}
              placeholder={d?.default ?? "value"}
              aria-label={`${k} value`}
              onChange={(e) => setList({ ...list, params: list.params.map((p, j) => (j === i ? [p[0], e.target.value] : p)) })}
            />
            <span className="ce-param-note">
              {unknown ? (
                <span className="ce-warn" title="The subcircuit doesn't declare this parameter">
                  <AlertTriangle size={12} /> unknown
                </span>
              ) : d?.description ? (
                <span className="ce-hint" title={d.description}>
                  {d.description}
                </span>
              ) : null}
            </span>
            {restoreTo !== undefined && v !== (restoreTo ?? d?.default) ? (
              <button
                className="ts-icon-btn"
                title={restoreTo === null ? "Use the subcircuit's default" : `Back to the symbol's value (${restoreTo})`}
                aria-label={`Restore ${k}`}
                onClick={() =>
                  setList(restoreTo === null ? { ...list, params: list.params.filter((_, j) => j !== i) } : { ...list, params: list.params.map((p, j) => (j === i ? [p[0], restoreTo] : p)) })
                }
              >
                <RotateCcw size={13} />
              </button>
            ) : (
              <button className="ts-icon-btn" aria-label={`Remove ${k}`} title="Remove" onClick={() => setList({ ...list, params: list.params.filter((_, j) => j !== i) })}>
                <X size={14} />
              </button>
            )}
          </div>
        );
      })}
      <button className="ts-btn ce-add" onClick={() => setList({ ...list, params: [...list.params, ["", ""]] })}>
        <Plus size={14} className="ic-green" /> Add parameter
      </button>
    </div>
  );
}

/** Declared parameters not set in any table: greyed defaults that can be overridden. */
function DefaultRows({ params, onOverride }: { params: { name: string; default: string; description: string }[]; onOverride: (name: string, value: string) => void }) {
  if (!params.length) return null;
  return (
    <div className="ce-params ce-defaults" aria-label="Defaults">
      {params.map((p) => (
        <div key={p.name} className="ce-param-row inherited">
          <span className="ts-input mono ce-ro">{p.name}</span>
          <span className="ce-eq">=</span>
          <input className="ts-input mono" value="" placeholder={p.default} aria-label={`${p.name} override`} onChange={(e) => onOverride(p.name, e.target.value)} />
          <span className="ce-param-note">
            <span className="ce-hint" title={p.description}>
              {p.description || "default"}
            </span>
          </span>
          <span />
        </div>
      ))}
    </div>
  );
}

function SubcktEditor(props: { inst: SymbolInstance; def: SymbolDef | null | undefined; block: boolean; ctx: EditorContext; close: (r: AttributeEdit | null) => void; onAll: (e: AttributeEdit) => void }) {
  const { inst, def, block, ctx, close, onAll } = props;
  const ed = useInstanceEdit(inst, def);
  const [s, setS] = useState<SubcktState>(() => (block ? { ...initialSubcktState(inst, def), rule: "value" as const, tables: { SpiceLine: parseParams(attrOf(inst, def, "SpiceLine")) } } : initialSubcktState(inst, def)));
  const rule = s.rule;
  const locked = !block && rule === "locked";
  const symTables = useMemo(() => {
    const out: Record<string, ParamList> = {};
    for (const k of Object.keys(s.tables)) out[k] = parseParams(def ? getAttr(def.attrs, k) : undefined);
    return out;
  }, [def]); // eslint-disable-line react-hooks/exhaustive-deps
  const files = useMemo(() => (block ? [] : rule === "modelfile" ? (s.modelFile.trim() ? [s.modelFile.trim()] : []) : includedFiles(ctx.sch)), [block, rule, s.modelFile, ctx.sch]);
  const { scanned: included, loading } = useIncluded(files, ctx.schematicDir ?? null);
  // Our bundled models (library/sub) back Value-named subcircuits that no .lib defines.
  const [bundled, setBundled] = useState<ScannedFile[]>([]);
  useEffect(() => {
    if (block || rule !== "value") return;
    let live = true;
    void scanBundled().then((b) => live && setBundled(b));
    return () => {
      live = false;
    };
  }, [block, rule]);
  const scanned = useMemo(() => [...included, ...bundled], [included, bundled]);
  const names = useMemo(() => [...new Set(scanned.flatMap((f) => f.subckts.map((x) => x.name)))], [scanned]);
  const found = useMemo(() => findSubckt(scanned, s.name), [scanned, s.name]);
  const isBundled = (f: ScannedFile) => bundled.includes(f);
  // Block sheets: their .param values are the defaults.
  const [sheetParams, setSheetParams] = useState<{ name: string; default: string; description: string }[]>([]);
  useEffect(() => {
    if (!block || !ctx.sheetPath) return;
    let live = true;
    openSchematic(ctx.sheetPath)
      .then((sheet) => {
        if (!live) return;
        const env = paramEnv(sheet);
        setSheetParams([...env.defs.entries()].map(([name, v]) => ({ name, default: v, description: "from the block's sheet" })));
      })
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [block, ctx.sheetPath]);

  const declaredList = block ? sheetParams : (found?.def.params ?? []);
  const declared = declaredList.length ? new Map(declaredList.map((p) => [p.name.toLowerCase(), p])) : null;
  const setInTables = new Set(Object.values(s.tables).flatMap((l) => l.params.map(([k]) => k.toLowerCase())));
  const defaultsLeft = declaredList.filter((p) => !setInTables.has(p.name.toLowerCase()));
  const overrideTable = "SpiceLine" in s.tables ? "SpiceLine" : Object.keys(s.tables)[0];

  const setTable = (k: string, l: ParamList) => setS({ ...s, tables: { ...s.tables, [k]: l } });
  const restoreAll = () => {
    const tables: Record<string, ParamList> = {};
    for (const k of Object.keys(s.tables)) tables[k] = parseParams(def ? getAttr(def.attrs, k) : undefined);
    setS({ ...s, tables });
  };
  const result = () => (locked ? ed.finish({}) : ed.finish(subcktChanges(inst, def, s)));
  const nameKey = subcktNameKey(inst, def, rule);
  const listId = `ce-subckts-${inst.id}`;

  return (
    <Shell
      title={block ? "Hierarchical block" : "Subcircuit"}
      inst={inst}
      def={def}
      ed={ed}
      ctx={ctx}
      onClose={() => close(null)}
      onSubmit={() => close(result())}
      onAll={() => onAll(result())}
      width={680}
      badges={!block ? <span className={`ce-badge${locked ? " locked" : ""}`}>{rule === "modelfile" ? "ModelFile" : locked ? "Fixed by the symbol" : "Value = subcircuit"}</span> : null}
    >
      {block ? (
        <div className="ce-block-links">
          <button className="ts-btn" onClick={ctx.openSheet} disabled={!ctx.openSheet}>
            Open sheet
          </button>
          <button className="ts-btn" onClick={ctx.openSymbol} disabled={!ctx.openSymbol}>
            Open symbol
          </button>
          <span className="ce-hint mono">{ctx.sheetPath ?? "The block's sheet is a schematic with the same name next to this one."}</span>
        </div>
      ) : locked ? (
        <div className="ce-locked" aria-label="Fixed by the symbol">
          <p className="ce-hint">This symbol fixes the subcircuit it calls and includes its library itself, so nothing here can be changed on the schematic. Edit the symbol to change it.</p>
          <dl className="ce-ro-list">
            {(["SpiceModel", "Value", "Value2", "SpiceLine", "SpiceLine2"] as const)
              .map((k) => [k, attrOf(inst, def, k)] as const)
              .filter(([, v]) => v)
              .map(([k, v]) => (
                <div key={k}>
                  <dt>{k === "SpiceModel" ? "Library" : k}</dt>
                  <dd className="mono">{v}</dd>
                </div>
              ))}
          </dl>
        </div>
      ) : (
        <>
          <div className="ce-row">
            <label className="ce-field wide">
              <span className="ce-label">
                Subcircuit name <span className="ce-hint mono">({nameKey})</span>
              </span>
              <span className="ce-input-wrap">
                <input className="ts-input mono" value={s.name} list={listId} autoFocus spellCheck={false} aria-label="Subcircuit name" onChange={(e) => setS({ ...s, name: e.target.value })} />
              </span>
              <datalist id={listId}>
                {names.map((n) => (
                  <option key={n} value={n} />
                ))}
              </datalist>
              <span className="ce-hint">
                {loading
                  ? "Reading the library…"
                  : found
                    ? isBundled(found.file)
                      ? `TurboSpice bundled model (library/sub/${found.file.file}), used when no .lib defines it${found.def.pins.length ? ` · pins ${found.def.pins.join(" ")}` : ""}`
                      : `Defined in ${found.file.file}${found.def.pins.length ? ` · pins ${found.def.pins.join(" ")}` : ""}`
                    : files.length
                      ? included.some((f) => f.subckts.length)
                        ? `${new Set(included.flatMap((f) => f.subckts.map((x) => x.name))).size} subcircuits in ${files.join(", ")}`
                        : (included.find((f) => f.error)?.error ?? "No subcircuits found")
                      : bundled.length
                        ? "Not a bundled model: add a .lib or .inc directive that defines it"
                        : "Add a .lib or .inc directive to list subcircuits"}
              </span>
            </label>
            <VisCheck checked={ed.visible(nameKey === "Value" ? 3 : 38)} onChange={(v) => ed.setVisible(nameKey === "Value" ? 3 : 38, v)} />
          </div>
          {found?.def.description && <p className="ce-desc">{found.def.description}</p>}
          {rule === "modelfile" && (
            <div className="ce-grid">
              <ValueField label="Model file (ModelFile)" value={s.modelFile} numeric={false} onChange={(modelFile) => setS({ ...s, modelFile })} hint="Included with .lib when netlisting" />
              {nameKey !== "Value" && <ValueField label="Value" value={s.value} numeric={false} onChange={(value) => setS({ ...s, value })} placeholder="(none)" />}
            </div>
          )}
          {rule === "value" && (
            <div className="ce-row">
              <ValueField label="Value2" value={s.value2} onChange={(value2) => setS({ ...s, value2 })} numeric={false} wide placeholder="optional extra fields" />
              <VisCheck checked={ed.visible(123)} onChange={(v) => ed.setVisible(123, v)} />
            </div>
          )}
        </>
      )}
      {!locked && (
        <>
          {Object.entries(s.tables).map(([k, list]) => {
            const id = windowIdOf(k);
            return (
              <div key={k} className="ce-ptable">
                <div className="ce-section-title">
                  <span>
                    Parameters <span className="ce-hint mono">({TABLE_LABEL[k] ?? k})</span>
                  </span>
                  {id !== undefined && <VisCheck checked={ed.visible(id)} onChange={(v) => ed.setVisible(id, v)} />}
                </div>
                <ParamTable list={list} setList={(l) => setTable(k, l)} declared={declared} symDefault={symTables[k] ?? { params: [], extra: [] }} />
                {list.extra.length > 0 && (
                  <span className="ce-hint">
                    Also passed as written: <span className="mono">{list.extra.join(" ")}</span>
                  </span>
                )}
              </div>
            );
          })}
          {defaultsLeft.length > 0 && (
            <>
              <div className="ce-section-title">
                <span>{block ? "Sheet parameters (defaults)" : "Declared defaults"}</span>
              </div>
              <DefaultRows params={defaultsLeft} onOverride={(name, value) => setTable(overrideTable, setParam(s.tables[overrideTable] ?? { params: [], extra: [] }, name, value))} />
            </>
          )}
          <div className="ce-row">
            <button className="ts-btn" onClick={restoreAll} title="Every parameter back to the symbol's values">
              <RotateCcw size={14} className="ic-blue" /> Restore defaults
            </button>
          </div>
        </>
      )}
    </Shell>
  );
}

// ---------------------------------------------------------------- light editors (B, E/F/G/H, S/W, T, O)

interface LightSpec {
  title: string;
  /** Parse the Value text into named fields; null if the editor can't model it. */
  parse: (value: string) => Record<string, string> | null;
  format: (f: Record<string, string>) => string;
  fields: { key: string; label: string; unit?: string; numeric?: boolean; placeholder?: string; wide?: boolean; options?: [string, string][] }[];
  help: string;
}

function lightSpec(kind: ComponentKind, prefix: string, def: SymbolDef | null | undefined): LightSpec | null {
  const p = prefix.charAt(0).toUpperCase();
  if (kind === "bsrc") {
    return {
      title: "Behavioural source",
      parse: (v) => {
        const m = /^\s*([VIRvir])\s*=\s*([\s\S]*)$/.exec(v);
        if (!m) return null;
        const body = m[2].trim();
        // The symbol's placeholder (V=F(...)) is not an expression.
        return { type: m[1].toUpperCase(), expr: body === "F(...)" ? "" : body };
      },
      format: (f) => `${f.type}=${f.expr.trim() || "F(...)"}`,
      fields: [
        {
          key: "type",
          label: "Output",
          numeric: false,
          options: [
            ["V", "Voltage (V=…)"],
            ["I", "Current (I=…)"],
            ["R", "Resistance (R=…)"],
          ],
        },
        { key: "expr", label: "Expression", numeric: false, wide: true, placeholder: "V(in)*2" },
      ],
      help: "Any expression of node voltages, device currents, time and parameters.",
    };
  }
  if (kind === "dep" && (p === "E" || p === "G")) {
    const four = (def?.pins.length ?? 4) >= 4;
    return {
      title: p === "E" ? "Voltage-controlled voltage source" : "Voltage-controlled current source",
      parse: (v) => {
        const t = v.trim();
        if (!t || /^[EG]$/i.test(t)) return { gain: "" };
        return parseSpiceNumber(t) !== null || /^\{.*\}$/.test(t) ? { gain: t } : null;
      },
      format: (f) => f.gain.trim() || p,
      fields: [{ key: "gain", label: p === "E" ? "Gain" : "Transconductance", unit: p === "E" ? "V/V" : "A/V", placeholder: "1" }],
      help: four ? "The output is the gain times V(P, N) at the control pins." : "Control by expression: use the attribute table.",
    };
  }
  if (kind === "dep" && (p === "F" || p === "H")) {
    return {
      title: p === "F" ? "Current-controlled current source" : "Current-controlled voltage source",
      parse: (v) => {
        const t = v.trim();
        if (!t || /^[FH]$/i.test(t)) return { src: "", gain: "" };
        const m = /^(\S+)\s+(\S+)$/.exec(t);
        return m ? { src: m[1], gain: m[2] } : null;
      },
      format: (f) => (f.src.trim() ? `${f.src.trim()} ${f.gain.trim() || "1"}` : p),
      fields: [
        { key: "src", label: "Controlling voltage source", numeric: false, placeholder: "V1" },
        { key: "gain", label: p === "F" ? "Current gain" : "Transresistance", unit: p === "F" ? "A/A" : "V/A", placeholder: "1" },
      ],
      help: "The output follows the current through the named voltage source.",
    };
  }
  if (kind === "switch") {
    return {
      title: p === "S" ? "Voltage-controlled switch" : "Current-controlled switch",
      parse: (v) => {
        const parts = v.trim().split(/\s+/);
        return { model: parts[0] ?? "", init: (parts[1] ?? "").toLowerCase() };
      },
      format: (f) => [f.model.trim(), f.init].filter(Boolean).join(" "),
      fields: [
        { key: "model", label: "Model", numeric: false, placeholder: p === "S" ? "SW" : "CSW" },
        {
          key: "init",
          label: "Initial state",
          numeric: false,
          options: [
            ["", "From the control"],
            ["on", "On"],
            ["off", "Off"],
          ],
        },
      ],
      help: `Define the model with .model <name> ${p === "S" ? "SW" : "CSW"}(Ron=… Roff=… Vt=… Vh=…).`,
    };
  }
  if (kind === "tline") {
    return {
      title: "Lossless transmission line",
      parse: (v) => {
        const l = parseParams(v);
        if (l.extra.length) return null;
        return { Td: getParam(l, "Td"), Z0: getParam(l, "Z0") };
      },
      format: (f) => formatParams(setParam(setParam({ params: [], extra: [] }, "Td", f.Td), "Z0", f.Z0)),
      fields: [
        { key: "Td", label: "Delay (Td)", unit: "s", placeholder: "50n" },
        { key: "Z0", label: "Impedance (Z0)", unit: "Ω", placeholder: "50" },
      ],
      help: "An ideal line: the delay and characteristic impedance.",
    };
  }
  if (kind === "ltra") {
    return {
      title: "Lossy transmission line",
      parse: (v) => ({ model: v.trim() }),
      format: (f) => f.model.trim(),
      fields: [{ key: "model", label: "Model", numeric: false, placeholder: "LTRA" }],
      help: "Define the model with .model <name> LTRA(len=… R=… L=… G=… C=…).",
    };
  }
  return null;
}

function LightEditor(props: { spec: LightSpec; inst: SymbolInstance; def: SymbolDef | null | undefined; ctx: EditorContext; close: (r: AttributeEdit | null) => void; onAll: (e: AttributeEdit) => void }) {
  const { spec, inst, def, ctx, close, onAll } = props;
  const ed = useInstanceEdit(inst, def);
  const initial = attrOf(inst, def, "Value");
  const [fields, setFields] = useState<Record<string, string> | null>(() => spec.parse(initial));
  const [raw, setRaw] = useState(initial);
  const [extra, setExtra] = useState(() => attrOf(inst, def, "SpiceLine"));
  const env = useMemo(() => paramEnv(ctx.sch), [ctx.sch]);
  const value = fields ? spec.format(fields) : raw;
  const models = useMemo(() => schematicModels(ctx.sch).map((m) => m.name), [ctx.sch]);
  // The value field gets the focus (pre-selected), not the instance name.
  const focusKey = spec.fields.find((f) => !f.options)?.key;
  const result = () => ed.finish({ Value: value.trim(), SpiceLine: extra.trim() });
  return (
    <Shell title={spec.title} inst={inst} def={def} ed={ed} ctx={ctx} onClose={() => close(null)} onSubmit={() => close(result())} onAll={() => onAll(result())} width={600}>
      {fields ? (
        <div className="ce-grid">
          {spec.fields.map((f) =>
            f.options ? (
              <label key={f.key} className="ce-field">
                <span className="ce-label">{f.label}</span>
                <select className="ts-input" value={fields[f.key] ?? ""} aria-label={f.label} onChange={(e) => setFields({ ...fields, [f.key]: e.target.value })}>
                  {f.options.map(([v, l]) => (
                    <option key={v} value={v}>
                      {l}
                    </option>
                  ))}
                </select>
              </label>
            ) : f.key === "model" ? (
              <label key={f.key} className="ce-field">
                <span className="ce-label">{f.label}</span>
                <input className="ts-input mono" list={`ce-models-${inst.id}`} value={fields.model ?? ""} placeholder={f.placeholder} aria-label={f.label} autoFocus={f.key === focusKey} onChange={(e) => setFields({ ...fields, model: e.target.value })} />
                <datalist id={`ce-models-${inst.id}`}>
                  {models.map((m) => (
                    <option key={m} value={m} />
                  ))}
                </datalist>
              </label>
            ) : (
              <div key={f.key} style={f.wide ? { gridColumn: "1 / -1" } : undefined}>
                <ValueField label={f.label} unit={f.unit} value={fields[f.key] ?? ""} placeholder={f.placeholder} numeric={f.numeric !== false} env={env} wide={f.wide} autoFocus={f.key === focusKey} onChange={(v) => setFields({ ...fields, [f.key]: v })} />
              </div>
            ),
          )}
        </div>
      ) : (
        <ValueField label="Value" value={raw} onChange={setRaw} numeric={false} wide autoFocus hint="This form isn't modelled by the editor; it is kept as written." />
      )}
      <p className="ce-hint">{spec.help}</p>
      <div className="ce-row">
        <span className="ce-preview-line mono" title="Value attribute">
          {value || <span className="ce-hint">(empty)</span>}
        </span>
        <VisCheck checked={ed.visible(3)} onChange={(v) => ed.setVisible(3, v)} />
      </div>
      <div className="ce-row">
        <ValueField label="Other parameters (SpiceLine)" value={extra} onChange={setExtra} numeric={false} wide />
        <VisCheck checked={ed.visible(39)} onChange={(v) => ed.setVisible(39, v)} />
      </div>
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
  /** The schematic being edited (results card, net names). */
  ctrl?: SchematicController;
  /** Folder for resolving `.lib`/`.inc` and ModelFile names. */
  schematicDir?: string | null;
}

/** Open the assisted editor for `inst`; null when there's no special editor (`generic`). */
export function assistedEditor(kind: ComponentKind, inst: SymbolInstance, def: SymbolDef | null | undefined, ctx0: EditorContext): Promise<AttributeEdit | null> | null {
  const ctx: EditorContext = { ...ctx0, schematicDir: ctx0.schematicDir ?? (ctx0.ctrl?.path ? dirname(ctx0.ctrl.path) : null) };
  const withAll = (render: (close: (r: AttributeEdit | null) => void, onAll: (e: AttributeEdit) => void) => ReactNode) =>
    openModal<AttributeEdit | null | { all: AttributeEdit }>((close) => render(close, (e) => close({ all: e }))).then((r) => {
      if (r && "all" in r) return ctx.all(r.all);
      return r;
    });
  switch (kind) {
    case "res":
    case "cap":
    case "ind":
    case "bead":
      return withAll((close, onAll) => <PassiveEditor spec={PASSIVES[kind]} inst={inst} def={def} ctx={ctx} close={close} onAll={onAll} />);
    case "diode":
    case "bjt":
    case "mos":
    case "jfet":
      return withAll((close, onAll) => <SemiEditor spec={SEMIS[kind]} inst={inst} def={def} ctx={ctx} close={close} onAll={onAll} />);
    case "subckt":
    case "block":
      return withAll((close, onAll) => (
        <SubcktEditor
          inst={inst}
          def={def}
          block={kind === "block"}
          ctx={{ ...ctx, openSheet: ctx.openSheet ? () => (close(null), ctx.openSheet!()) : undefined, openSymbol: ctx.openSymbol ? () => (close(null), ctx.openSymbol!()) : undefined }}
          close={close}
          onAll={onAll}
        />
      ));
    default: {
      const spec = lightSpec(kind, prefixOf(inst, def), def);
      if (!spec) return null;
      return withAll((close, onAll) => <LightEditor spec={spec} inst={inst} def={def} ctx={ctx} close={close} onAll={onAll} />);
    }
  }
}

