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
      <DirectiveEditor
        value={text}
        onChange={setText}
        kind={kind}
        onSubmit={submit}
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

export function textDialog(title: string, initial: TextResult, full = false, assist?: TextAssist): Promise<TextResult | null> {
  return openModal<TextResult | null>((close) => <TextBody title={title} initial={initial} full={full} close={close} assist={assist} />);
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
