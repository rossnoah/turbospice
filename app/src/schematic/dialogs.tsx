/**
 * Dialogs used by the schematic editor (our own designs): net label, text /
 * directive, component picker, analysis command, and the entry points that
 * edit existing items.
 */
import { useEffect, useMemo, useRef, useState } from "react";
import type { IoPinKind, TextKind } from "../model/schematic";
import { Dialog, openModal } from "../ui/modal";
import { AllAttributesDialog, AttributeDialog, type AttributeEdit } from "./AttributeDialog";
import { BUILTIN_NAMES } from "./builtinSymbols";
import { FONT_SCALES } from "./geometry";
import type { SchematicController } from "./controller";

// ---------------------------------------------------------------- net label

export type LabelKind = "ground" | "label" | IoPinKind;

export interface NetLabelResult {
  name: string;
  kind: LabelKind;
}

const LABEL_KINDS: { kind: LabelKind; label: string }[] = [
  { kind: "ground", label: "Ground (0)" },
  { kind: "label", label: "Net label" },
  { kind: "In", label: "Port: input" },
  { kind: "Out", label: "Port: output" },
  { kind: "BiDir", label: "Port: bidirectional" },
];

function NetLabelBody({ initial, close }: { initial: NetLabelResult; close: (r: NetLabelResult | null) => void }) {
  const [name, setName] = useState(initial.name);
  const [kind, setKind] = useState<LabelKind>(initial.kind);
  const submit = () => {
    if (kind !== "ground" && !name.trim()) return;
    close({ name: kind === "ground" ? "0" : name.trim(), kind });
  };
  return (
    <Dialog
      title="Net name"
      onClose={() => close(null)}
      onSubmit={submit}
      width={380}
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
        <span>Name</span>
        <input className="ts-input" value={kind === "ground" ? "0" : name} disabled={kind === "ground"} autoFocus onChange={(e) => setName(e.target.value)} />
      </label>
      <div className="sch-radio-group" role="radiogroup" aria-label="Label type">
        {LABEL_KINDS.map((k) => (
          <label key={k.kind} className="sch-radio">
            <input type="radio" name="labelkind" checked={kind === k.kind} onChange={() => setKind(k.kind)} />
            {k.label}
          </label>
        ))}
      </div>
    </Dialog>
  );
}

export function netLabelDialog(initial: NetLabelResult = { name: "", kind: "label" }): Promise<NetLabelResult | null> {
  return openModal<NetLabelResult | null>((close) => <NetLabelBody initial={initial} close={close} />);
}

// ---------------------------------------------------------------- text

export interface TextResult {
  text: string;
  kind: TextKind;
  size?: number;
  just?: string;
}

const JUSTS = ["Left", "Right", "Center", "Top", "Bottom"];

function TextBody({ title, initial, full, close }: { title: string; initial: TextResult; full: boolean; close: (r: TextResult | null) => void }) {
  const [text, setText] = useState(initial.text);
  const [kind, setKind] = useState<TextKind>(initial.kind);
  const [size, setSize] = useState(initial.size ?? 2);
  const [just, setJust] = useState(initial.just ?? "Left");
  const submit = () => close({ text, kind, size, just });
  return (
    <Dialog
      title={title}
      onClose={() => close(null)}
      onSubmit={submit}
      width={560}
      footer={
        <>
          <span className="sch-hint">{navigator.platform.includes("Mac") ? "⌘" : "Ctrl"}+Enter to accept</span>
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
      <div className="sch-radio-group horizontal" role="radiogroup" aria-label="Text type">
        <label className="sch-radio">
          <input type="radio" name="textkind" checked={kind === "comment"} onChange={() => setKind("comment")} />
          Comment
        </label>
        <label className="sch-radio">
          <input type="radio" name="textkind" checked={kind === "directive"} onChange={() => setKind("directive")} />
          SPICE directive
        </label>
      </div>
      <textarea
        className={`ts-input sch-textarea${kind === "directive" ? " mono" : ""}`}
        value={text}
        autoFocus
        rows={6}
        spellCheck={kind === "comment"}
        placeholder={kind === "directive" ? ".tran 1m" : "Notes…"}
        onChange={(e) => setText(e.target.value)}
      />
      {full && (
        <div className="sch-row">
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
          <label className="ts-field">
            <span>Justification</span>
            <select className="ts-input" value={just} onChange={(e) => setJust(e.target.value)}>
              {(JUSTS.includes(just) ? JUSTS : [just, ...JUSTS]).map((j) => (
                <option key={j}>{j}</option>
              ))}
            </select>
          </label>
        </div>
      )}
    </Dialog>
  );
}

export function textDialog(title: string, initial: TextResult, full = false): Promise<TextResult | null> {
  return openModal<TextResult | null>((close) => <TextBody title={title} initial={initial} full={full} close={close} />);
}

// ---------------------------------------------------------------- component picker

/** Common LTspice library symbol names (interop names only). */
const COMMON_SYMBOLS = [
  "res",
  "cap",
  "ind",
  "ind2",
  "polcap",
  "diode",
  "schottky",
  "zener",
  "LED",
  "voltage",
  "current",
  "bv",
  "bi",
  "e",
  "e2",
  "f",
  "g",
  "g2",
  "h",
  "npn",
  "pnp",
  "nmos",
  "pmos",
  "nmos4",
  "pmos4",
  "njf",
  "pjf",
  "sw",
  "csw",
  "tline",
  "ltline",
  "OpAmps\\opamp",
  "OpAmps\\opamp2",
  "OpAmps\\UniversalOpAmp2",
];

function ComponentBody({ ctrl, close }: { ctrl: SchematicController; close: (r: string | null) => void }) {
  const [q, setQ] = useState("");
  const [sel, setSel] = useState(0);
  const [status, setStatus] = useState<Record<string, "lib" | "builtin" | "missing">>({});
  const all = useMemo(() => Array.from(new Set([...BUILTIN_NAMES, ...COMMON_SYMBOLS])), []);
  const list = useMemo(() => {
    const ql = q.trim().toLowerCase();
    const l = ql ? all.filter((n) => n.toLowerCase().includes(ql)) : all;
    return q.trim() && !l.some((n) => n.toLowerCase() === ql) ? [q.trim(), ...l] : l;
  }, [q, all]);
  const listRef = useRef<HTMLDivElement>(null);
  const current = list[Math.min(sel, list.length - 1)];

  useEffect(() => {
    if (!current || status[current]) return;
    let live = true;
    void ctrl.loadSymbol(current).then((d) => {
      if (live) setStatus((s) => ({ ...s, [current]: !d ? "missing" : d.source?.startsWith("builtin:") ? "builtin" : "lib" }));
    });
    return () => {
      live = false;
    };
  }, [current, ctrl, status]);

  useEffect(() => {
    listRef.current?.querySelector(".active")?.scrollIntoView({ block: "nearest" });
  }, [sel]);

  const submit = () => close(current ?? null);
  return (
    <Dialog
      title="Place component"
      onClose={() => close(null)}
      onSubmit={submit}
      width={460}
      footer={
        <>
          <span className="sch-hint">{current && status[current] ? { lib: "From library", builtin: "Built-in symbol", missing: "Not found — placeholder" }[status[current]] : ""}</span>
          <span style={{ flex: 1 }} />
          <button className="ts-btn" onClick={() => close(null)}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={submit} disabled={!current}>
            Place
          </button>
        </>
      }
    >
      <input
        className="ts-input"
        placeholder="Symbol name, e.g. res, npn, OpAmps\\opamp2"
        value={q}
        autoFocus
        aria-label="Symbol name"
        onChange={(e) => {
          setQ(e.target.value);
          setSel(0);
        }}
        onKeyDown={(e) => {
          if (e.key === "ArrowDown") {
            e.preventDefault();
            setSel((s) => Math.min(list.length - 1, s + 1));
          } else if (e.key === "ArrowUp") {
            e.preventDefault();
            setSel((s) => Math.max(0, s - 1));
          }
        }}
      />
      <div className="sch-list" ref={listRef} role="listbox">
        {list.map((n, i) => (
          <div
            key={n}
            role="option"
            aria-selected={i === sel}
            className={`sch-list-item${i === sel ? " active" : ""}`}
            onMouseEnter={() => setSel(i)}
            onClick={() => close(n)}
          >
            {n}
          </div>
        ))}
      </div>
    </Dialog>
  );
}

export function componentDialog(ctrl: SchematicController): Promise<string | null> {
  return openModal<string | null>((close) => <ComponentBody ctrl={ctrl} close={close} />);
}

// ---------------------------------------------------------------- analysis

const TEMPLATES: [string, string][] = [
  ["Transient", ".tran 1m"],
  ["AC", ".ac dec 100 1 1meg"],
  ["DC sweep", ".dc V1 0 5 0.1"],
  ["Operating point", ".op"],
  ["Noise", ".noise V(out) V1 dec 100 1 1meg"],
  ["Transfer function", ".tf V(out) V1"],
];

function AnalysisBody({ initial, close }: { initial: string; close: (r: string | null) => void }) {
  const [v, setV] = useState(initial);
  const submit = () => close(v);
  return (
    <Dialog
      title="Simulation command"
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
      <div className="sch-chips">
        {TEMPLATES.map(([label, t]) => (
          <button key={label} className={`sch-chip-btn${v.trim().split(/\s/)[0] === t.split(" ")[0] ? " active" : ""}`} onClick={() => setV(t)}>
            {label}
          </button>
        ))}
      </div>
      <label className="ts-field">
        <span>Directive</span>
        <input className="ts-input mono" value={v} autoFocus aria-label="Analysis directive" onChange={(e) => setV(e.target.value)} />
      </label>
    </Dialog>
  );
}

export function analysisDialog(initial: string): Promise<string | null> {
  return openModal<string | null>((close) => <AnalysisBody initial={initial} close={close} />);
}

// ---------------------------------------------------------------- edit existing items

export async function editSymbolAttributes(ctrl: SchematicController, id: string, all: boolean): Promise<void> {
  const inst = ctrl.schematic.symbols.find((s) => s.id === id);
  if (!inst) return;
  const def = await ctrl.loadSymbol(inst.name);
  let edit: AttributeEdit | null;
  if (all) {
    const attrs = await openModal<[string, string][] | null>((close) => <AllAttributesDialog inst={inst} def={def} close={close} />);
    edit = attrs ? { attrs, windows: inst.windows } : null;
  } else {
    edit = await openModal<AttributeEdit | null>((close) => <AttributeDialog inst={inst} def={def} close={close} />);
  }
  ctrl.focus();
  if (!edit) return;
  const sch = ctrl.schematic;
  ctrl.commit({ ...sch, symbols: sch.symbols.map((s) => (s.id === id ? { ...s, attrs: edit.attrs, windows: edit.windows } : s)) });
}

export async function editTextItem(ctrl: SchematicController, id: string): Promise<void> {
  const t = ctrl.schematic.texts.find((x) => x.id === id);
  if (!t) return;
  const r = await textDialog("Edit text", { text: t.text, kind: t.kind, size: t.size, just: t.just }, true);
  ctrl.focus();
  if (!r) return;
  const sch = ctrl.schematic;
  if (!r.text.trim()) {
    ctrl.commit({ ...sch, texts: sch.texts.filter((x) => x.id !== id) });
    return;
  }
  ctrl.commit({ ...sch, texts: sch.texts.map((x) => (x.id === id ? { ...x, text: r.text, kind: r.kind, size: r.size ?? x.size, just: r.just ?? x.just } : x)) });
}

export async function editFlagName(ctrl: SchematicController, id: string): Promise<void> {
  const f = ctrl.schematic.flags.find((x) => x.id === id);
  if (!f) return;
  const r = await netLabelDialog({ name: f.name === "0" ? "" : f.name, kind: f.name === "0" ? "ground" : (f.iopin ?? "label") });
  ctrl.focus();
  if (!r) return;
  const sch = ctrl.schematic;
  ctrl.commit({
    ...sch,
    flags: sch.flags.map((x) => {
      if (x.id !== id) return x;
      const { iopin: _old, ...rest } = x;
      const iopin = r.kind === "In" || r.kind === "Out" || r.kind === "BiDir" ? r.kind : undefined;
      return iopin ? { ...rest, name: r.name, iopin } : { ...rest, name: r.name };
    }),
  });
}
