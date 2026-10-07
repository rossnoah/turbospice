/**
 * Add Traces dialog: filterable, multi-select list of the dataset's
 * variables; adds the selection to the active pane. Typing an expression
 * (see expr.ts) and pressing Enter plots it; errors are shown inline.
 */
import { useMemo, useRef, useState } from "react";
import { Check } from "lucide-react";
import type { VarKind } from "../model/wave";
import { Dialog, openModal } from "../ui/modal";
import type { WaveformController } from "./controller";
import { fileVariables, isDerived, resolveTrace, traceError } from "./data";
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
  const [error, setError] = useState<string | null>(null);
  const vars = useMemo(() => fileVariables(doc.ds).slice(1), [doc.ds]);
  const plotted = useMemo(() => new Set(activePane(doc.state).traces.map((t) => t.name.toLowerCase())), [doc]);
  const shown = useMemo(() => {
    const f = filter.trim().toLowerCase();
    if (!f) return vars;
    // Simple glob-ish: every space-separated word must appear.
    const words = f.split(/\s+/);
    return vars.filter((v) => words.every((w) => v.name.toLowerCase().includes(w)));
  }, [filter, vars]);
  const exprOk = useMemo(() => shown.length === 0 && !!filter.trim() && traceError(doc.ds, filter) === null, [doc.ds, filter, shown]);

  const submit = () => {
    let names = sel;
    if (names.length === 0) {
      const typed = filter.trim();
      if (!typed) return;
      const err = traceError(doc.ds, typed);
      if (err === null) {
        // A plain variable is added under its canonical name; an expression as typed.
        const idx = resolveTrace(doc.ds, typed);
        names = [idx !== null && !isDerived(doc.ds, idx) ? doc.ds.variables[idx].name : typed];
      } else if (shown.length === 1) names = [shown[0].name];
      else {
        setError(err);
        return;
      }
    }
    const errors = doc.addTraces(names);
    if (errors.length > 0) {
      setError(errors.join("\n"));
      return;
    }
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
          <button className="ts-btn primary" onClick={submit} disabled={sel.length === 0 && !filter.trim()}>
            Add
          </button>
        </>
      }
    >
      <input
        className={`ts-input wv-filter${error ? " invalid" : ""}`}
        placeholder="Filter, or an expression like V(a,b) or V(out)/V(in)"
        value={filter}
        autoFocus
        aria-invalid={!!error}
        onChange={(e) => {
          setFilter(e.target.value);
          setError(null);
        }}
      />
      {error && (
        <div className="wv-expr-error" role="alert">
          {error}
        </div>
      )}
      <div className="wv-varlist" role="listbox" aria-multiselectable="true">
        {shown.length === 0 && (
          <div className="wv-varlist-empty">{exprOk ? "Press Enter to plot this expression" : "No matching variables"}</div>
        )}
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
