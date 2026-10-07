/**
 * Dialogs used by the schematic editor (our own designs): net label, text /
 * directive, component picker, analysis command, and the entry points that
 * edit existing items.
 */
import { useState } from "react";
import type { IoPinKind, SymbolDef, SymbolInstance, TextKind } from "../model/schematic";
import { Dialog, openModal } from "../ui/modal";
import { AllAttributesDialog, AttributeDialog, AttributeTextDialog, type AttributeEdit } from "./AttributeDialog";
import { assistedEditor, componentKind } from "./ComponentEditors";
import { DirectiveEditor } from "./DirectiveEditor";
import { FONT_SCALES } from "./geometry";
import { sourceDialog } from "./SourceDialog";
import type { SchematicController } from "./controller";

// ---------------------------------------------------------------- net label

export type LabelKind = "ground" | "com" | "label" | IoPinKind;

export interface NetLabelResult {
  name: string;
  kind: LabelKind;
}

const LABEL_KINDS: { kind: LabelKind; label: string }[] = [
  { kind: "ground", label: "Ground (0)" },
  { kind: "com", label: "COM (common)" },
  { kind: "label", label: "Net label" },
  { kind: "In", label: "Port: input" },
  { kind: "Out", label: "Port: output" },
  { kind: "BiDir", label: "Port: bidirectional" },
];

/** Small drawing of each label type (our own artwork), so the choice is visual. */
function LabelPreview({ kind }: { kind: LabelKind }) {
  const s = { fill: "none", stroke: "currentColor", strokeWidth: 1.4, strokeLinejoin: "round" as const };
  let body;
  switch (kind) {
    case "ground":
      body = <path d="M14 3 V8 M7 8 H21 L14 17 Z" {...s} />;
      break;
    case "com":
      body = <path d="M14 3 V11 M8 9 L14 17 L20 9" {...s} />;
      break;
    case "label":
      body = (
        <>
          <rect x="3" y="7" width="5" height="5" {...s} />
          <path d="M8 9.5 H11" {...s} />
          <text x="12" y="13" fontSize="8" fill="currentColor">
            N1
          </text>
        </>
      );
      break;
    case "In":
      body = <path d="M2 10 H5 M5 10 L9 5 H25 V15 H9 Z" {...s} />;
      break;
    case "Out":
      body = <path d="M2 10 H5 M5 5 H21 L25 10 L21 15 H5 Z" {...s} />;
      break;
    default:
      body = <path d="M2 10 H4 M4 10 L8 5 H20 L24 10 L20 15 H8 Z" {...s} />;
  }
  return (
    <svg className="sch-label-preview" width="28" height="20" viewBox="0 0 28 20" aria-hidden>
      {body}
    </svg>
  );
}

function NetLabelBody({ initial, close }: { initial: NetLabelResult; close: (r: NetLabelResult | null) => void }) {
  const [name, setName] = useState(initial.name);
  const [kind, setKind] = useState<LabelKind>(initial.kind);
  const fixed = kind === "ground" || kind === "com";
  const submit = () => {
    if (!fixed && !name.trim()) return;
    close({ name: kind === "ground" ? "0" : kind === "com" ? "COM" : name.trim(), kind });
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
        <input className="ts-input" value={kind === "ground" ? "0" : kind === "com" ? "COM" : name} disabled={fixed} autoFocus onChange={(e) => setName(e.target.value)} />
      </label>
      <div className="sch-radio-group sch-label-kinds" role="radiogroup" aria-label="Label type">
        {LABEL_KINDS.map((k) => (
          <label key={k.kind} className={`sch-radio${kind === k.kind ? " on" : ""}`}>
            <input type="radio" name="labelkind" checked={kind === k.kind} onChange={() => setKind(k.kind)} />
            <LabelPreview kind={k.kind} />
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

const JUSTS = ["Left", "Center", "Right", "Top", "Bottom"];
const INVISIBLE = "(not visible)";

/** Split a justification keyword into its base, vertical flag and visibility. */
export function splitJust(just: string): { base: string; vertical: boolean; hidden: boolean } {
  if (/^in/i.test(just)) return { base: "Left", vertical: false, hidden: true };
  const vertical = /^v/i.test(just);
  const rest = vertical ? just.slice(1) : just;
  const base = JUSTS.find((j) => j.toLowerCase() === rest.toLowerCase()) ?? "Left";
  return { base, vertical, hidden: false };
}

/** The keyword for a justification choice (`VLeft`, `Invisible`…). */
export function joinJust(base: string, vertical: boolean, hidden: boolean): string {
  if (hidden) return "Invisible";
  return vertical ? `V${base}` : base;
}

/** Names offered by directive autocomplete. */
export interface TextAssist {
  params: string[];
  nets: string[];
  models: string[];
}

function TextBody({ title, initial, full, close, assist }: { title: string; initial: TextResult; full: boolean; close: (r: TextResult | null) => void; assist?: TextAssist }) {
  const [text, setText] = useState(initial.text);
  const [kind, setKind] = useState<TextKind>(initial.kind);
  const [size, setSize] = useState(initial.size ?? 2);
  const j0 = splitJust(initial.just ?? "Left");
  const [justBase, setJustBase] = useState(j0.hidden ? INVISIBLE : j0.base);
  const [vertical, setVertical] = useState(j0.vertical);
  const just = joinJust(justBase === INVISIBLE ? "Left" : justBase, vertical, justBase === INVISIBLE);
  const submit = () => close({ text, kind, size, just });
  return (
    <Dialog
      title={title}
      onClose={() => close(null)}
      onSubmit={submit}
      width={560}
      footer={
        <>
          <span className="sch-hint">Enter to accept · Shift+Enter for a new line</span>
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
      <DirectiveEditor
        value={text}
        onChange={setText}
        kind={kind}
        onSubmit={submit}
        enterSubmits
        autoFocus
        rows={6}
        placeholder={kind === "directive" ? ".tran 1m" : "Notes…"}
        params={() => assist?.params ?? []}
        nets={() => assist?.nets ?? []}
        models={() => assist?.models ?? []}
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
            <select className="ts-input" value={justBase} onChange={(e) => setJustBase(e.target.value)} aria-label="Justification">
              {[...JUSTS, INVISIBLE].map((j) => (
                <option key={j}>{j}</option>
              ))}
            </select>
          </label>
          <label className="ts-check sch-vertical">
            <input type="checkbox" checked={vertical} disabled={justBase === INVISIBLE} onChange={(e) => setVertical(e.target.checked)} />
            Vertical text
          </label>
        </div>
      )}
    </Dialog>
  );
}

/**
 * The comment / directive dialog. Enter accepts (Shift+Enter starts a new
 * line); with `full`, size, justification, Vertical and "(not visible)" too.
 */
export function textDialog(title: string, initial: TextResult, full = false, assist?: TextAssist): Promise<TextResult | null> {
  return openModal<TextResult | null>((close) => <TextBody title={title} initial={initial} full={full} close={close} assist={assist} />);
}

// ---------------------------------------------------------------- attribute window

const WINDOW_CHOICES: { id: number; key: string; label: string }[] = [
  { id: 0, key: "InstName", label: "Name (InstName)" },
  { id: 3, key: "Value", label: "Value" },
  { id: 123, key: "Value2", label: "Value2" },
  { id: 38, key: "SpiceModel", label: "SpiceModel" },
  { id: 39, key: "SpiceLine", label: "SpiceLine" },
  { id: 40, key: "SpiceLine2", label: "SpiceLine2" },
];

function AttrWindowBody({ inst, def, close }: { inst: SymbolInstance; def: SymbolDef | null | undefined; close: (id: number | null) => void }) {
  const value = (key: string) => inst.attrs.find(([k]) => k.toLowerCase() === key.toLowerCase())?.[1] ?? def?.attrs.find(([k]) => k.toLowerCase() === key.toLowerCase())?.[1] ?? "";
  const shown = (id: number) => {
    const w = inst.windows.find((x) => x.id === id) ?? def?.windows.find((x) => x.id === id);
    return !!w && w.size > 0 && !/^in/i.test(w.just);
  };
  const first = WINDOW_CHOICES.find((c) => !shown(c.id) && value(c.key)) ?? WINDOW_CHOICES[0];
  const [pick, setPick] = useState(first.id);
  return (
    <Dialog
      title="Show attribute"
      onClose={() => close(null)}
      onSubmit={() => close(pick)}
      width={400}
      footer={
        <>
          <button className="ts-btn" onClick={() => close(null)}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={() => close(pick)}>
            Place
          </button>
        </>
      }
    >
      <p className="sch-hint">Choose an attribute of {value("InstName") || inst.name}, then click where its text should go.</p>
      <div className="sch-radio-group" role="radiogroup" aria-label="Attribute">
        {WINDOW_CHOICES.map((c) => (
          <label key={c.id} className="sch-radio">
            <input type="radio" name="attrwin" checked={pick === c.id} onChange={() => setPick(c.id)} />
            {c.label}
            <span className="sch-hint" style={{ marginLeft: 8 }}>
              {value(c.key) || "(empty)"}
              {shown(c.id) ? " · shown" : ""}
            </span>
          </label>
        ))}
      </div>
    </Dialog>
  );
}

/** Attribute Window…: which attribute's text to place (P1-12). */
export function attributeWindowDialog(inst: SymbolInstance, def: SymbolDef | null | undefined): Promise<number | null> {
  return openModal<number | null>((close) => <AttrWindowBody inst={inst} def={def} close={close} />);
}

// ---------------------------------------------------------------- edit existing items

function allAttributes(inst: SymbolInstance, def: SymbolDef | null | undefined, initial?: AttributeEdit): Promise<AttributeEdit | null> {
  return openModal<AttributeEdit | null>((close) => <AllAttributesDialog inst={inst} def={def} initial={initial} close={close} />);
}

/**
 * Right-click on a part: the assisted editor for its kind (or the common
 * attribute table); `all` (Ctrl+right-click) opens every attribute;
 * `attrId` (right-click on an attribute's text) edits just that one.
 */
export async function editSymbolAttributes(ctrl: SchematicController, id: string, all: boolean, attrId?: number): Promise<void> {
  const inst = ctrl.schematic.symbols.find((s) => s.id === id);
  if (!inst) return;
  const def = await ctrl.loadSymbol(inst.name);
  let edit: AttributeEdit | null;
  const kind = componentKind(inst, def);
  if (all) {
    edit = await allAttributes(inst, def);
  } else if (attrId !== undefined) {
    edit = await openModal<AttributeEdit | null>((close) => <AttributeTextDialog inst={inst} def={def} attrId={attrId} close={close} />);
  } else if (kind === "vsrc" || kind === "isrc") {
    edit = await sourceDialog(inst, def, kind === "vsrc" ? "V" : "I", { all: (e) => allAttributes(inst, def, e), schematicDir: ctrl.path ? ctrl.path.replace(/[\\/][^\\/]*$/, "") : null });
  } else {
    const sheet = kind === "block" ? await ctrl.blockSheetPath(inst) : null;
    const p = assistedEditor(kind, inst, def, {
      sch: ctrl.schematic,
      all: (e) => allAttributes(inst, def, e),
      openSheet: kind === "block" ? () => void ctrl.openBlock(id) : undefined,
      openSymbol: def?.source && !def.source.startsWith("builtin:") ? () => void ctrl.openSymbolFile(def.source!) : undefined,
      sheetPath: sheet,
      ctrl,
    });
    edit = p
      ? await p
      : await openModal<AttributeEdit | null | { all: AttributeEdit }>((close) => <AttributeDialog inst={inst} def={def} close={close} onAll={(e) => close({ all: e })} />).then((r) =>
          r && "all" in r ? allAttributes(inst, def, r.all) : r,
        );
  }
  ctrl.focus();
  if (!edit) return;
  const sch = ctrl.schematic;
  const cur = sch.symbols.find((s) => s.id === id);
  const symbol = edit.symbol ?? cur?.name;
  if (!cur || (JSON.stringify(cur.attrs) === JSON.stringify(edit.attrs) && JSON.stringify(cur.windows) === JSON.stringify(edit.windows) && symbol === cur.name)) return;
  if (symbol && symbol !== cur.name) await ctrl.loadSymbol(symbol);
  const now = ctrl.schematic;
  ctrl.commit({ ...now, symbols: now.symbols.map((s) => (s.id === id ? { ...s, name: symbol ?? s.name, attrs: edit.attrs, windows: edit.windows } : s)) });
}

const ANALYSIS_LINE = /^\s*\.(tran|ac|dc|op|noise|tf)\b/i;

export async function editTextItem(ctrl: SchematicController, id: string): Promise<void> {
  const t = ctrl.schematic.texts.find((x) => x.id === id);
  if (!t) return;
  // A lone analysis or .step directive opens its structured editor.
  if (t.kind === "directive" && !t.text.includes("\n")) {
    if (ANALYSIS_LINE.test(t.text)) return ctrl.configureAnalysis(id);
    if (/^\s*\.step\b/i.test(t.text)) return ctrl.editStep(id);
  }
  const r = await textDialog("Edit text", { text: t.text, kind: t.kind, size: t.size, just: t.just }, true, ctrl.textAssist());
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
  const com = f.name.toUpperCase() === "COM" && !f.iopin;
  const r = await netLabelDialog({ name: f.name === "0" || com ? "" : f.name, kind: f.name === "0" ? "ground" : com ? "com" : (f.iopin ?? "label") });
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
