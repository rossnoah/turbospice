/**
 * Add Traces dialog: filterable, multi-select list of the dataset's
 * variables; adds the selection to the active pane.
 */
import { useMemo, useRef, useState } from "react";
import { Check } from "lucide-react";
import type { VarKind } from "../model/wave";
import { Dialog, openModal } from "../ui/modal";
import { notify } from "../ui/toast";
import type { WaveformController } from "./controller";
import { resolveTrace } from "./data";
import { activePane } from "./state";

const KIND_LABEL: Record<VarKind, string> = {
  time: "time",
  frequency: "freq",
  voltage: "V",
  current: "I",
  device_current: "I",
  other: "—",
};

export function openAddTraceDialog(doc: WaveformController): Promise<void> {
  if (doc.isOp()) return Promise.resolve();
  return openModal<void>((close) => <AddTraceBody doc={doc} close={close} />);
}

function AddTraceBody({ doc, close }: { doc: WaveformController; close: () => void }) {
  const [filter, setFilter] = useState("");
  const [sel, setSel] = useState<string[]>([]);
  const anchor = useRef<number | null>(null);
  const vars = doc.ds.variables.slice(1);
  const plotted = useMemo(() => new Set(activePane(doc.state).traces.map((t) => t.name.toLowerCase())), [doc]);
  const shown = useMemo(() => {
    const f = filter.trim().toLowerCase();
    if (!f) return vars;
    // Simple glob-ish: every space-separated word must appear.
    const words = f.split(/\s+/);
    return vars.filter((v) => words.every((w) => v.name.toLowerCase().includes(w)));
  }, [filter, vars]);

  const submit = () => {
    let names = sel;
    if (names.length === 0) {
      const typed = filter.trim();
      const idx = typed ? resolveTrace(doc.ds, typed) : null;
      if (idx !== null) names = [doc.ds.variables[idx].name];
      else if (shown.length === 1) names = [shown[0].name];
      else if (typed && /[-+*/()]/.test(typed)) {
        // Hook for waveform expressions (see data.ts resolveTrace).
        notify("Expressions in traces are not supported yet", "warn");
        return;
      }
    }
    if (names.length === 0) return;
    doc.addTraces(names);
    close();
  };

  const toggle = (i: number, e: React.MouseEvent) => {
    const name = shown[i].name;
    if (e.shiftKey && anchor.current !== null) {
      const [a, b] = [Math.min(anchor.current, i), Math.max(anchor.current, i)];
      const range = shown.slice(a, b + 1).map((v) => v.name);
      setSel((s) => [...new Set([...s, ...range])]);
      return;
    }
    anchor.current = i;
    setSel((s) => (s.includes(name) ? s.filter((n) => n !== name) : [...s, name]));
  };

  return (
    <Dialog
      title="Add traces"
      width={460}
      onClose={close}
      onSubmit={submit}
      footer={
        <>
          <span className="wv-dialog-note">
            {sel.length ? `${sel.length} selected` : "Click to select · Shift-click for a range · Double-click to add"}
          </span>
          <button className="ts-btn" onClick={close}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={submit} disabled={sel.length === 0 && shown.length !== 1 && resolveTrace(doc.ds, filter) === null}>
            Add
          </button>
        </>
      }
    >
      <input
        className="ts-input wv-filter"
        placeholder="Filter, e.g. out or I(R"
        value={filter}
        autoFocus
        onChange={(e) => setFilter(e.target.value)}
      />
      <div className="wv-varlist" role="listbox" aria-multiselectable="true">
        {shown.length === 0 && <div className="wv-varlist-empty">No matching variables</div>}
        {shown.map((v, i) => {
          const on = sel.includes(v.name);
          const have = plotted.has(v.name.toLowerCase());
          return (
            <div
              key={v.name}
              role="option"
              aria-selected={on}
              className={`wv-var${on ? " selected" : ""}${have ? " plotted" : ""}`}
              onClick={(e) => toggle(i, e)}
              onDoubleClick={() => {
                doc.addTraces([v.name]);
                close();
              }}
            >
              <span className="wv-var-check">{on && <Check size={13} />}</span>
              <span className="wv-var-name">{v.name}</span>
              {have && <span className="wv-var-tag">plotted</span>}
              <span className={`wv-var-kind k-${v.kind}`}>{KIND_LABEL[v.kind]}</span>
            </div>
          );
        })}
      </div>
    </Dialog>
  );
}
