/**
 * Add Traces and Visible Traces dialogs.
 *
 * - A filter box (words or globs: `V(*out*)`, `I(R?)`) narrows the list,
 *   which is grouped into voltages, currents and other quantities.
 * - Clicking a name toggles it in the expression box ("Expression(s) to
 *   add"), like LTspice; the box also takes typed expressions, with
 *   completion of trace and function names (Tab).
 * - Visible Traces mode (Plot Settings › Visible Traces) shows the active
 *   pane's traces checked; unchecking removes them.
 */
import { useMemo, useRef, useState } from "react";
import { Check } from "lucide-react";
import type { VarKind, WaveVariable } from "../model/wave";
import { Dialog, openModal } from "../ui/modal";
import type { WaveformController } from "./controller";
import { fileVariables, isDerived, resolveTrace, traceError } from "./data";
import { FUNCTION_NAMES } from "./expr";
import { activePane } from "./state";

const KIND_LABEL: Record<VarKind, string> = {
  time: "time",
  frequency: "freq",
  voltage: "V",
  current: "I",
  device_current: "I",
  other: "—",
};

export function openAddTraceDialog(doc: WaveformController, mode: "add" | "visible" = "add"): Promise<void> {
  if (doc.isOp()) return Promise.resolve();
  return openModal<void>((close) => <AddTraceBody doc={doc} close={close} mode={mode} />);
}

/** Case-insensitive match of a name against filter words; `*` and `?` are wildcards. */
export function matchesFilter(name: string, filter: string): boolean {
  const f = filter.trim().toLowerCase();
  if (!f) return true;
  const n = name.toLowerCase();
  return f.split(/\s+/).every((w) => {
    if (!/[*?]/.test(w)) return n.includes(w);
    const re = new RegExp(`^${w.replace(/[.+^${}()|[\]\\]/g, "\\$&").replace(/\*/g, ".*").replace(/\?/g, ".")}$`);
    // A glob matches the whole name, or the inside of V(...)/I(...).
    const inner = /^[a-z]+\((.*)\)$/i.exec(n)?.[1];
    return re.test(n) || (inner !== undefined && re.test(inner));
  });
}

/**
 * Split the expression box into expressions: whitespace separates
 * expressions, except inside parentheses or next to an operator
 * (`V(a) V(b)` is two traces; `V(a) * 2` is one).
 */
export function splitExpressions(text: string): string[] {
  const out: string[] = [];
  let cur = "";
  let depth = 0;
  const ops = "+-*/^&|<>=!@,?:";
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (ch === "(") depth++;
    else if (ch === ")") depth = Math.max(0, depth - 1);
    if (/\s/.test(ch) && depth === 0) {
      let j = i;
      while (j < text.length && /\s/.test(text[j])) j++;
      const prev = cur.trimEnd().slice(-1);
      const next = text[j] ?? "";
      if (cur.trim() && next && !ops.includes(prev) && !ops.includes(next)) {
        out.push(cur.trim());
        cur = "";
      } else cur += " ";
      i = j - 1;
      continue;
    }
    cur += ch;
  }
  if (cur.trim()) out.push(cur.trim());
  return out;
}

type Group = { title: string; vars: WaveVariable[] };

function groupVars(vars: WaveVariable[]): Group[] {
  const v: WaveVariable[] = [];
  const i: WaveVariable[] = [];
  const o: WaveVariable[] = [];
  for (const x of vars) {
    if (x.kind === "voltage" || /^V\(/i.test(x.name)) v.push(x);
    else if (x.kind === "current" || x.kind === "device_current" || /^I[a-z]?\(/i.test(x.name)) i.push(x);
    else o.push(x);
  }
  return [
    { title: "Voltages", vars: v },
    { title: "Currents", vars: i },
    { title: "Other", vars: o },
  ].filter((g) => g.vars.length > 0);
}

/** The identifier being typed at `caret` (for completion). */
export function wordAt(text: string, caret: number): { start: number; word: string } {
  let s = caret;
  while (s > 0 && /[\w.:#$]/.test(text[s - 1])) s--;
  // Inside `V(`/`I(`/`Ix(`: include the prefix so a completion replaces it.
  const m = /(?:^|[^\w])([A-Za-z]{1,2}\()$/.exec(text.slice(0, s));
  if (m) s -= m[1].length;
  return { start: s, word: text.slice(s, caret) };
}

function AddTraceBody({ doc, close, mode }: { doc: WaveformController; close: () => void; mode: "add" | "visible" }) {
  const pane = activePane(doc.state);
  const [filter, setFilter] = useState("");
  const [expr, setExpr] = useState("");
  const [checked, setChecked] = useState<Set<string>>(() => new Set(mode === "visible" ? pane.traces.map((t) => t.name.toLowerCase()) : []));
  const [error, setError] = useState<string | null>(null);
  const [caret, setCaret] = useState(0);
  const exprRef = useRef<HTMLInputElement>(null);
  const vars = useMemo(() => fileVariables(doc.ds).slice(1), [doc.ds]);
  const plotted = useMemo(() => new Set(pane.traces.map((t) => t.name.toLowerCase())), [pane]);
  const shown = useMemo(() => vars.filter((v) => matchesFilter(v.name, filter)), [filter, vars]);
  const groups = useMemo(() => groupVars(shown), [shown]);
  const exprs = useMemo(() => splitExpressions(expr), [expr]);
  const inBox = useMemo(() => new Set(exprs.map((e) => e.toLowerCase())), [exprs]);

  // Completion of the word at the caret.
  const suggestions = useMemo(() => {
    const { word } = wordAt(expr, caret);
    if (word.length < 1) return [];
    const w = word.toLowerCase();
    const names = vars.map((v) => v.name).filter((n) => n.toLowerCase().startsWith(w) || n.toLowerCase().startsWith(`v(${w}`));
    const fns = FUNCTION_NAMES.filter((f) => f.startsWith(w)).map((f) => `${f}(`);
    return [...names, ...fns].filter((s) => s.toLowerCase() !== w).slice(0, 8);
  }, [expr, caret, vars]);

  const accept = (s: string) => {
    const { start } = wordAt(expr, caret);
    const next = expr.slice(0, start) + s + expr.slice(caret);
    setExpr(next);
    const c = start + s.length;
    setCaret(c);
    requestAnimationFrame(() => {
      exprRef.current?.focus();
      exprRef.current?.setSelectionRange(c, c);
    });
  };

  const toggleName = (name: string) => {
    setError(null);
    if (mode === "visible") {
      setChecked((s) => {
        const n = new Set(s);
        if (n.has(name.toLowerCase())) n.delete(name.toLowerCase());
        else n.add(name.toLowerCase());
        return n;
      });
      return;
    }
    // Toggle the name in the expression box.
    const list = splitExpressions(expr);
    const k = list.findIndex((e) => e.toLowerCase() === name.toLowerCase());
    if (k >= 0) list.splice(k, 1);
    else list.push(name);
    setExpr(list.join(" "));
  };

  const submit = () => {
    if (mode === "visible") {
      // Remove unchecked traces of the pane, add newly checked names, then any typed expressions.
      for (const t of pane.traces) if (!checked.has(t.name.toLowerCase())) doc.removeTrace(t.id);
      const add = vars.filter((v) => checked.has(v.name.toLowerCase()) && !plotted.has(v.name.toLowerCase())).map((v) => v.name);
      const errs = doc.addTraces([...add, ...exprs]);
      if (errs.length) return setError(errs.join("\n"));
      close();
      return;
    }
    let names = exprs;
    if (names.length === 0) {
      // Nothing typed: a filter matching exactly one trace adds it.
      if (shown.length === 1) names = [shown[0].name];
      else if (filter.trim() && traceError(doc.ds, filter) === null) names = [filter.trim()];
      else return setError("Click traces or type an expression");
    }
    // Plain variables are added under their canonical names.
    names = names.map((n) => {
      const idx = traceError(doc.ds, n) === null ? resolveTrace(doc.ds, n) : null;
      return idx !== null && !isDerived(doc.ds, idx) ? doc.ds.variables[idx].name : n;
    });
    const errors = doc.addTraces(names);
    if (errors.length > 0) {
      setError(errors.join("\n"));
      return;
    }
    close();
  };

  const liveErr = exprs.map((e) => [e, traceError(doc.ds, e)] as const).find(([, err]) => err && !err.startsWith("Loading"));

  return (
    <Dialog
      title={mode === "visible" ? "Visible Traces" : "Add Traces to Plot"}
      width={540}
      onClose={close}
      onSubmit={submit}
      className="wv-addtrace-dialog"
      footer={
        <>
          <span className="wv-dialog-note">
            {mode === "visible" ? `${checked.size} visible in this pane` : exprs.length ? `${exprs.length} to add` : "Click names to add them · Double-click adds at once"}
          </span>
          <button className="ts-btn" onClick={close}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={submit}>
            {mode === "visible" ? "OK" : "Add"}
          </button>
        </>
      }
    >
      <input
        className="ts-input wv-filter"
        placeholder="Only list traces matching… (words, or globs like I(R*))"
        aria-label="Filter"
        value={filter}
        autoFocus
        onChange={(e) => {
          setFilter(e.target.value);
          setError(null);
        }}
      />
      <div className="wv-varlist grouped" role="listbox" aria-multiselectable="true" aria-label="Available traces">
        {groups.length === 0 && <div className="wv-varlist-empty">No matching traces</div>}
        {groups.map((g) => (
          <div key={g.title} className="wv-vargroup">
            <div className="wv-vargroup-title">
              {g.title} <span>{g.vars.length}</span>
            </div>
            {g.vars.map((v) => {
              const on = mode === "visible" ? checked.has(v.name.toLowerCase()) : inBox.has(v.name.toLowerCase());
              const have = plotted.has(v.name.toLowerCase());
              return (
                <div
                  key={v.name}
                  role="option"
                  aria-selected={on}
                  className={`wv-var${on ? " selected" : ""}${have ? " plotted" : ""}`}
                  onClick={() => toggleName(v.name)}
                  onDoubleClick={() => {
                    if (mode === "visible") return;
                    doc.addTraces([v.name]);
                    close();
                  }}
                >
                  <span className="wv-var-check">{on && <Check size={13} />}</span>
                  <span className="wv-var-name">{v.name}</span>
                  {have && mode === "add" && <span className="wv-var-tag">plotted</span>}
                  <span className={`wv-var-kind k-${v.kind}`}>{KIND_LABEL[v.kind]}</span>
                </div>
              );
            })}
          </div>
        ))}
      </div>
      <label className="wv-field-label" htmlFor="wv-add-expr">
        {mode === "visible" ? "Also add expression(s)" : "Expression(s) to add"}
      </label>
      <div className="wv-complete-wrap">
        <input
          id="wv-add-expr"
          ref={exprRef}
          className={`ts-input wv-filter${liveErr || error ? " invalid" : ""}`}
          placeholder="e.g. V(out)  V(in)  V(out)/V(in)  I(R1)*V(n1)"
          value={expr}
          spellCheck={false}
          onChange={(e) => {
            setExpr(e.target.value);
            setCaret(e.target.selectionStart ?? e.target.value.length);
            setError(null);
          }}
          onSelect={(e) => setCaret((e.target as HTMLInputElement).selectionStart ?? 0)}
          onKeyDown={(e) => {
            if (e.key === "Tab" && suggestions.length) {
              e.preventDefault();
              accept(suggestions[0]);
            }
          }}
        />
        {suggestions.length > 0 && (
          <div className="wv-complete" role="listbox" aria-label="Completions">
            {suggestions.map((s) => (
              <button key={s} role="option" aria-selected={false} onMouseDown={(e) => e.preventDefault()} onClick={() => accept(s)}>
                {s}
              </button>
            ))}
          </div>
        )}
      </div>
      {(error || liveErr) && (
        <div className="wv-expr-error" role="alert">
          {error ?? `${liveErr![0]}: ${liveErr![1]}`}
        </div>
      )}
    </Dialog>
  );
}
