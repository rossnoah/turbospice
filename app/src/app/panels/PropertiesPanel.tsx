/**
 * Properties panel: the selected item's attributes (editable in place) and
 * pin nets; with nothing selected, the document (file, analysis commands,
 * counts). Waveform and netlist documents show a short summary.
 *
 * Parts show their effective attributes on the same model as the component
 * editors: symbol defaults greyed, an eye per attribute window, a parsed
 * value hint, reset-to-default, a model list, the last simulation's results;
 * several selected parts are edited together (mixed values show "—").
 */
import { Eye, EyeOff, Pencil, RotateCcw, Settings2 } from "lucide-react";
import { useEffect, useMemo, useState, useSyncExternalStore, type JSX, type KeyboardEvent, type ReactNode } from "react";
import { componentParts } from "../../bridge/library";
import type { CmpKind } from "../../bridge/engine";
import { executeCommand } from "../../commands/registry";
import { getAttr, type Schematic, type SymbolInstance } from "../../model/schematic";
import { NetlistController } from "../../netlist";
import { describeValue, schematicModels } from "../../schematic/ComponentEditors";
import { SchematicController } from "../../schematic/controller";
import { attrRows, componentKind, isVisible, mergedAttr, nameClash, setAttrOnMany, withAttrs, withVisibility, type ComponentKind } from "../../schematic/instAttrs";
import { paramEnv } from "../../schematic/paramEval";
import { SimResultsCard } from "../../schematic/SimResultsCard";
import type { TrapKind } from "../../schematic/units";
import { notify } from "../../ui/toast";
import { generatedInfo, generatedLocation } from "../simulate";
import { useEmitter } from "../../util/store";
import { WaveformController, describeAnalysis } from "../../waveform";
import { workspace } from "../../workspace/workspace";
import { platformText } from "../../commands/platformText";

const ANALYSIS = /^\s*\.(tran|ac|dc|op|noise|tf|four|fra|step|meas|param)\b/i;

function Field({
  label,
  value,
  onCommit,
  mono,
  multiline,
  placeholder,
  title,
  list,
  after,
  below,
  dim,
}: {
  label: string;
  value: string;
  onCommit?: (v: string) => void;
  mono?: boolean;
  multiline?: boolean;
  placeholder?: string;
  title?: string;
  list?: string;
  after?: ReactNode;
  below?: ReactNode;
  dim?: boolean;
}) {
  const commit = (v: string) => {
    if (onCommit && v !== value) onCommit(v);
  };
  const onKey = (e: KeyboardEvent<HTMLInputElement | HTMLTextAreaElement>) => {
    if (e.key === "Enter" && !(multiline && e.shiftKey)) {
      e.preventDefault();
      (e.currentTarget as HTMLElement).blur();
    }
    if (e.key === "Escape") {
      e.currentTarget.value = value;
      (e.currentTarget as HTMLElement).blur();
    }
  };
  return (
    <div className={`pp-field${after ? " with-after" : ""}`}>
      <span className={`pp-key${dim ? " dim" : ""}`} title={title ?? label}>
        {label}
      </span>
      {onCommit ? (
        multiline ? (
          <textarea
            key={value}
            className={`pp-input${mono ? " mono" : ""}`}
            defaultValue={value}
            rows={Math.min(6, value.split("\n").length + 1)}
            onBlur={(e) => commit(e.target.value)}
            onKeyDown={onKey}
            spellCheck={false}
            aria-label={label}
          />
        ) : (
          <input
            key={value}
            className={`pp-input${mono ? " mono" : ""}`}
            defaultValue={value}
            placeholder={placeholder}
            list={list}
            onBlur={(e) => commit(e.target.value)}
            onKeyDown={onKey}
            spellCheck={false}
            autoCorrect="off"
            aria-label={label}
          />
        )
      ) : (
        <span className={`pp-val${mono ? " mono" : ""}${dim ? " dim" : ""}`}>{value || placeholder}</span>
      )}
      {after && <span className="pp-after">{after}</span>}
      {below && <span className="pp-below">{below}</span>}
    </div>
  );
}

function Section({ title, children, action }: { title: string; children: React.ReactNode; action?: React.ReactNode }) {
  return (
    <div className="pp-sec">
      <div className="pp-sec-head">
        <span>{title}</span>
        {action}
      </div>
      {children}
    </div>
  );
}

const TRAP: Partial<Record<ComponentKind, TrapKind>> = { res: "res", cap: "cap", ind: "ind", bead: "ind" };
const UNIT: Partial<Record<ComponentKind, string>> = { res: "Ω", cap: "F", ind: "H", bead: "H", vsrc: "V", isrc: "A" };
const MODEL_DB: Partial<Record<ComponentKind, CmpKind>> = { diode: "dio", bjt: "bjt", mos: "mos", jfet: "jft" };
const KIND_LABEL: Record<ComponentKind, string> = {
  res: "Resistor",
  cap: "Capacitor",
  ind: "Inductor",
  bead: "Ferrite bead",
  vsrc: "Voltage source",
  isrc: "Current source",
  diode: "Diode",
  bjt: "Bipolar transistor",
  mos: "MOSFET",
  jfet: "JFET",
  subckt: "Subcircuit",
  block: "Hierarchical block",
  bsrc: "Behavioural source",
  dep: "Dependent source",
  switch: "Switch",
  tline: "Transmission line",
  ltra: "Lossy line",
  generic: "Part",
};

/** Model names for a semiconductor's Value list (component list + this schematic's .models). */
function useModelNames(kind: ComponentKind, sch: Schematic): string[] {
  const db = MODEL_DB[kind];
  const [names, setNames] = useState<string[]>([]);
  useEffect(() => {
    if (!db) return;
    let live = true;
    componentParts(db)
      .then((r) => live && setNames(r.parts.map((p) => p.name)))
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [db]);
  return useMemo(() => (db ? [...schematicModels(sch).map((m) => m.name), ...names] : []), [db, sch, names]);
}

/** Selected symbol ids, when the editor offers a multi-selection (else the single selection). */
function selectedSymbolIds(doc: SchematicController): string[] {
  const ed = doc.editor as unknown as { selectedIds?: () => string[]; selectionIds?: () => string[] };
  const ids = ed.selectedIds?.() ?? ed.selectionIds?.();
  if (ids && ids.length) {
    const syms = new Set(doc.schematic.symbols.map((s) => s.id));
    return ids.filter((id) => syms.has(id));
  }
  const sel = doc.editor.selection();
  return sel?.kind === "symbol" ? [sel.id] : [];
}

function SymbolProps({ doc, inst }: { doc: SchematicController; inst: SymbolInstance }) {
  const sch = doc.schematic;
  const def = doc.symbols.get(inst.name);
  const nets = doc.netMap();
  const kind = componentKind(inst, def);
  const rows = attrRows(inst, def);
  const env = useMemo(() => paramEnv(sch), [sch]);
  const models = useModelNames(kind, sch);
  const listId = `pp-models-${inst.id}`;
  const pins = nets?.pinNames.get(inst.id) ?? def?.pins.map((p) => p.name) ?? [];
  const pinNets = nets?.pinNets.get(inst.id) ?? [];
  const desc = def ? getAttr(def.attrs, "Description") : undefined;
  const update = (fn: (s: Schematic) => Schematic) => doc.commit(fn(doc.schematic));
  const setA = (k: string, v: string | null) =>
    update((s) => ({ ...s, symbols: s.symbols.map((x) => (x.id === inst.id ? { ...x, attrs: withAttrs(x, def, { [k]: v === "" ? null : v }) } : x)) }));
  const setVis = (id: number, v: boolean) => update((s) => ({ ...s, symbols: s.symbols.map((x) => (x.id === inst.id ? { ...x, windows: withVisibility(x, def, x.windows, id, v) } : x)) }));
  const rename = (v: string) => {
    const n = v.trim();
    if (!n) return;
    if (nameClash(doc.schematic, inst.id, n)) {
      notify(`Another part is already called ${n}.`, "warn");
      return;
    }
    setA("InstName", n);
  };
  const instName = getAttr(inst.attrs, "InstName") ?? "";
  return (
    <>
      <Section
        title={KIND_LABEL[kind]}
        action={
          <button className="pp-link" onClick={() => doc.editSymbol(inst.id, false)} title="Open the component editor (right-click)">
            <Pencil size={12} /> Edit…
          </button>
        }
      >
        <Field label="Name" value={instName} onCommit={rename} mono after={<VisToggle on={isVisible(inst, def, 0)} onChange={(v) => setVis(0, v)} />} />
        <Field label="Symbol" value={inst.name} mono dim />
        {desc && <div className="pp-desc">{desc}</div>}
      </Section>
      <Section
        title="Attributes"
        action={
          <button className="pp-link" onClick={() => doc.editSymbol(inst.id, true)} title={platformText("All attributes (Ctrl+right-click)")}>
            <Settings2 size={12} /> All…
          </button>
        }
      >
        {rows.map((r) => {
          const isValue = r.key.toLowerCase() === "value";
          const d = isValue && UNIT[kind] ? describeValue(r.effective, UNIT[kind]!, TRAP[kind] ?? "other", env, !!TRAP[kind]) : null;
          const overridden = r.own !== "" && r.dflt !== undefined && r.own !== r.dflt;
          return (
            <Field
              key={r.key}
              label={r.key}
              value={r.own}
              placeholder={r.dflt}
              title={r.dflt !== undefined ? `${r.key} (symbol default: ${r.dflt || "empty"})` : r.key}
              mono
              dim={!r.own}
              list={isValue && models.length ? listId : undefined}
              onCommit={r.readOnly ? undefined : (v) => setA(r.key, v)}
              after={
                <>
                  {overridden && (
                    <button className="pp-icon" title={`Back to the symbol's value: ${r.dflt}`} aria-label={`Reset ${r.key}`} onClick={() => setA(r.key, null)}>
                      <RotateCcw size={12} />
                    </button>
                  )}
                  {r.windowId !== undefined && <VisToggle on={isVisible(inst, def, r.windowId)} onChange={(v) => setVis(r.windowId!, v)} />}
                </>
              }
              below={
                d && (d.hint || d.warning) ? (
                  <span className={d.warning ? "pp-warn" : "pp-hint"}>
                    {d.warning ?? d.hint}
                    {d.fix && (
                      <button className="pp-link" onClick={() => setA("Value", d.fix)}>
                        Use {d.fix}
                      </button>
                    )}
                  </span>
                ) : null
              }
            />
          );
        })}
        {models.length > 0 && (
          <datalist id={listId}>
            {models.slice(0, 2000).map((m, i) => (
              <option key={`${m}-${i}`} value={m} />
            ))}
          </datalist>
        )}
      </Section>
      <SimResultsCard ctrl={doc} instId={inst.id} compact />
      <Section title="Pins">
        {pins.length ? (
          <table className="pp-table">
            <tbody>
              {pins.map((p, i) => (
                <tr key={i}>
                  <td>{p || i + 1}</td>
                  <td className="mono">{pinNets[i] ?? "…"}</td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <div className="pp-dim">No pins.</div>
        )}
      </Section>
    </>
  );
}

function VisToggle({ on, onChange }: { on: boolean; onChange: (v: boolean) => void }) {
  return (
    <button className={`pp-icon pp-eye${on ? " on" : ""}`} title={on ? "Shown on the schematic (click to hide)" : "Hidden (click to show on the schematic)"} aria-label={on ? "Hide on schematic" : "Show on schematic"} aria-pressed={on} onClick={() => onChange(!on)}>
      {on ? <Eye size={13} /> : <EyeOff size={13} />}
    </button>
  );
}

/** Several parts selected: shared attributes, "—" where they differ, one undo step per change. */
function MultiProps({ doc, ids }: { doc: SchematicController; ids: string[] }) {
  const sch = doc.schematic;
  const items = ids.map((id) => sch.symbols.find((s) => s.id === id)!).filter(Boolean).map((inst) => ({ inst, def: doc.symbols.get(inst.name) }));
  const keys = useMemo(() => {
    const per = items.map(({ inst, def }) => new Set(attrRows(inst, def).map((r) => r.key)));
    return [...per[0]].filter((k) => per.every((s) => s.has(k)));
  }, [items]);
  const kinds = new Set(items.map(({ inst, def }) => componentKind(inst, def)));
  return (
    <Section title={`${items.length} parts selected`}>
      <Field label="Kind" value={kinds.size === 1 ? KIND_LABEL[[...kinds][0]] : "Mixed"} dim />
      {keys.map((k) => {
        const v = mergedAttr(items, k);
        return (
          <Field
            key={k}
            label={k}
            value={v ?? ""}
            placeholder={v === null ? "—" : undefined}
            mono
            title={v === null ? "The selected parts differ; typing a value sets it on all of them" : k}
            onCommit={(nv) => doc.commit(setAttrOnMany(doc.schematic, ids, (n) => doc.symbols.get(n), k, nv))}
          />
        );
      })}
      <div className="pp-dim">Changes apply to every selected part as one undo step.</div>
    </Section>
  );
}

function SchematicProps({ doc }: { doc: SchematicController }) {
  useEmitter(doc.changed);
  // Re-render once the engine's net names arrive.
  useSyncExternalStore(doc.repaintRequested.subscribe, () => doc.netMap() !== null);
  const sch = doc.schematic;
  const sel = doc.editor.selection();
  const nets = doc.netMap();
  const update = (fn: (s: Schematic) => Schematic) => doc.commit(fn(doc.schematic));
  const multi = selectedSymbolIds(doc);

  if (multi.length > 1) return <MultiProps doc={doc} ids={multi} />;
  if (sel?.kind === "symbol") {
    const inst = sch.symbols.find((s) => s.id === sel.id)!;
    return <SymbolProps key={inst.id} doc={doc} inst={inst} />;
  }
  if (sel?.kind === "flag") {
    const f = sch.flags.find((x) => x.id === sel.id)!;
    return (
      <Section title={f.name === "0" ? "Ground" : "Net label"}>
        <Field label="Net" value={f.name} onCommit={(v) => v.trim() && update((s) => ({ ...s, flags: s.flags.map((x) => (x.id === f.id ? { ...x, name: v.trim() } : x)) }))} mono />
        <Field label="Position" value={`${f.x}, ${f.y}`} />
      </Section>
    );
  }
  if (sel?.kind === "text") {
    const t = sch.texts.find((x) => x.id === sel.id)!;
    return (
      <Section title={t.kind === "directive" ? "SPICE directive" : "Comment"}>
        <Field label="Text" value={t.text} multiline mono onCommit={(v) => update((s) => ({ ...s, texts: s.texts.map((x) => (x.id === t.id ? { ...x, text: v } : x)) }))} />
        <Field label="Kind" value={t.kind === "directive" ? "Directive (!)" : "Comment (;)"} />
      </Section>
    );
  }
  if (sel?.kind === "wire") {
    const w = sch.wires.find((x) => x.id === sel.id)!;
    return (
      <Section title="Wire">
        <Field label="Net" value={nets?.itemNet.get(w.id) ?? "…"} mono />
        <Field label="From" value={`${w.x1}, ${w.y1}`} />
        <Field label="To" value={`${w.x2}, ${w.y2}`} />
      </Section>
    );
  }

  const cmds = sch.texts.filter((t) => t.kind === "directive" && t.text.split("\n").some((l) => ANALYSIS.test(l)));
  const netCount = nets ? [...nets.netItems.keys()].length : null;
  return (
    <>
      <Section title="Document">
        <Field label="File" value={doc.title()} />
        <Field label="Folder" value={doc.path ? doc.path.replace(/[\\/][^\\/]*$/, "") : "Not saved yet"} />
        <Field label="Parts" value={String(sch.symbols.length)} />
        <Field label="Nets" value={netCount === null ? "…" : String(netCount)} />
        <Field label="Wires" value={String(sch.wires.length)} />
      </Section>
      <Section
        title="Simulation commands"
        action={
          <button className="pp-link" onClick={() => executeCommand("sch.configureAnalysis")}>
            <Settings2 size={12} /> Configure…
          </button>
        }
      >
        {cmds.length ? (
          cmds.map((t) => (
            <Field key={t.id} label="" value={t.text} multiline mono onCommit={(v) => update((s) => ({ ...s, texts: s.texts.map((x) => (x.id === t.id ? { ...x, text: v } : x)) }))} />
          ))
        ) : (
          <div className="pp-dim">No analysis yet. Use Configure… to add .tran, .ac, .dc or .op.</div>
        )}
      </Section>
      <div className="pp-tip">Click a part, wire or label on the schematic to see its properties here.</div>
    </>
  );
}

export function PropertiesPanel(): JSX.Element {
  useEmitter(workspace.changed);
  const doc = workspace.activeDoc();
  if (doc instanceof SchematicController && doc.kind === "schematic") return <SchematicProps key={doc.id} doc={doc} />;
  if (doc instanceof WaveformController) {
    const ds = doc.ds;
    return (
      <Section title="Waveform">
        <Field label="File" value={doc.title()} />
        <Field label="Analysis" value={describeAnalysis(ds)} />
        {ds.meta.Plotname === "FFT" && ds.meta.Source && <Field label="Source" value={ds.meta.Source} mono />}
        {ds.meta.Plotname === "FFT" && ds.meta.Window && <Field label="Window" value={ds.meta.Window} />}
        {ds.meta.Plotname === "FFT" && ds.meta.Points && <Field label="Points" value={ds.meta.Points} />}
        <Field label="Variables" value={String(ds.variables.length)} />
        <Field label="Runs" value={String(ds.runs.length)} />
        <Field label="Panes" value={String(doc.state.panes.length)} />
        <Field label="Traces" value={doc.state.panes.flatMap((p) => p.traces.map((t) => t.name)).join(", ") || "None"} mono />
      </Section>
    );
  }
  if (doc instanceof NetlistController) {
    const loc = doc.readOnly ? generatedLocation(doc) : { path: doc.path, note: doc.path ? "" : "Not saved yet" };
    const src = doc.readOnly ? generatedInfo(doc).source : null;
    return (
      <Section title={doc.readOnly ? "Text (read-only)" : "Netlist"}>
        <Field label="File" value={doc.title()} />
        {src && <Field label="Source" value={src.title()} />}
        <Field label="Location" value={loc.path ?? loc.note} mono={!!loc.path} />
        {loc.path && loc.note && <Field label="On disk" value={loc.note} />}
        <Field label="Lines" value={String(doc.text().split("\n").length)} />
      </Section>
    );
  }
  if (doc)
    return (
      <Section title="Document">
        <Field label="File" value={doc.title()} />
      </Section>
    );
  return <div className="cp-note">Open a document to see its properties.</div>;
}

