/**
 * Properties panel: the selected item's attributes (editable in place) and
 * pin nets; with nothing selected, the document (file, analysis commands,
 * counts). Waveform and netlist documents show a short summary.
 */
import { Pencil, Settings2 } from "lucide-react";
import { useSyncExternalStore, type JSX, type KeyboardEvent } from "react";
import { executeCommand } from "../../commands/registry";
import { setAttr, type Schematic } from "../../model/schematic";
import { NetlistController } from "../../netlist";
import { SchematicController } from "../../schematic/controller";
import { useEmitter } from "../../util/store";
import { WaveformController } from "../../waveform";
import { workspace } from "../../workspace/workspace";

const ANALYSIS = /^\s*\.(tran|ac|dc|op|noise|tf|four|fra|step|meas|param)\b/i;

function Field({ label, value, onCommit, mono, multiline }: { label: string; value: string; onCommit?: (v: string) => void; mono?: boolean; multiline?: boolean }) {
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
    <label className="pp-field">
      <span className="pp-key">{label}</span>
      {onCommit ? (
        multiline ? (
          <textarea key={value} className={`pp-input${mono ? " mono" : ""}`} defaultValue={value} rows={Math.min(6, value.split("\n").length + 1)} onBlur={(e) => commit(e.target.value)} onKeyDown={onKey} spellCheck={false} />
        ) : (
          <input key={value} className={`pp-input${mono ? " mono" : ""}`} defaultValue={value} onBlur={(e) => commit(e.target.value)} onKeyDown={onKey} spellCheck={false} autoCorrect="off" />
        )
      ) : (
        <span className={`pp-val${mono ? " mono" : ""}`}>{value}</span>
      )}
    </label>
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

function SchematicProps({ doc }: { doc: SchematicController }) {
  useEmitter(doc.changed);
  // Re-render once the engine's net names arrive.
  useSyncExternalStore(doc.repaintRequested.subscribe, () => doc.netMap() !== null);
  const sch = doc.schematic;
  const sel = doc.editor.selection();
  const nets = doc.netMap();
  const update = (fn: (s: Schematic) => Schematic) => doc.commit(fn(doc.schematic));

  if (sel?.kind === "symbol") {
    const inst = sch.symbols.find((s) => s.id === sel.id)!;
    const def = doc.symbols.get(inst.name);
    const pins = nets?.pinNames.get(inst.id) ?? def?.pins.map((p) => p.name) ?? [];
    const pinNets = nets?.pinNets.get(inst.id) ?? [];
    const setA = (k: string, v: string) => update((s) => ({ ...s, symbols: s.symbols.map((x) => (x.id === inst.id ? { ...x, attrs: setAttr(x.attrs, k, v) } : x)) }));
    const shown = new Set(["instname", "value"]);
    return (
      <>
        <Section
          title="Component"
          action={
            <button className="pp-link" onClick={() => doc.editSymbol(inst.id, false)} title="Open the component editor (right-click)">
              <Pencil size={12} /> Edit…
            </button>
          }
        >
          <Field label="Symbol" value={inst.name} />
          <Field label="Name" value={inst.attrs.find(([k]) => k.toLowerCase() === "instname")?.[1] ?? ""} onCommit={(v) => setA("InstName", v)} />
          <Field label="Value" value={inst.attrs.find(([k]) => k.toLowerCase() === "value")?.[1] ?? ""} onCommit={(v) => setA("Value", v)} mono />
          <Field label="Position" value={`${inst.x}, ${inst.y}  ${inst.orient}`} />
        </Section>
        <Section
          title="Attributes"
          action={
            <button className="pp-link" onClick={() => doc.editSymbol(inst.id, true)} title="All attributes (Ctrl+right-click)">
              All…
            </button>
          }
        >
          {inst.attrs.filter(([k]) => !shown.has(k.toLowerCase())).map(([k, v]) => <Field key={k} label={k} value={v} onCommit={(nv) => setA(k, nv)} mono />)}
          {inst.attrs.every(([k]) => shown.has(k.toLowerCase())) && <div className="pp-dim">No other attributes.</div>}
          {def?.attrs.find(([k]) => k.toLowerCase() === "description") && <div className="pp-desc">{def.attrs.find(([k]) => k.toLowerCase() === "description")![1]}</div>}
        </Section>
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
        <Field label="Analysis" value={ds.analysis} />
        <Field label="Variables" value={String(ds.variables.length)} />
        <Field label="Runs" value={String(ds.runs.length)} />
        <Field label="Panes" value={String(doc.state.panes.length)} />
        <Field label="Traces" value={doc.state.panes.flatMap((p) => p.traces.map((t) => t.name)).join(", ") || "None"} mono />
      </Section>
    );
  }
  if (doc instanceof NetlistController) {
    return (
      <Section title={doc.readOnly ? "Text (read-only)" : "Netlist"}>
        <Field label="File" value={doc.title()} />
        <Field label="Location" value={doc.path ?? "Not saved yet"} />
        <Field label="Lines" value={String(doc.text().split("\n").length)} />
      </Section>
    );
  }
  if (doc) return <Section title="Document"><Field label="File" value={doc.title()} /></Section>;
  return <div className="cp-note">Open a document to see its properties.</div>;
}
