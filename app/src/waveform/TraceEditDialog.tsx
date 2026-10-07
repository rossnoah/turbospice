/**
 * Expression Editor (right-click a trace label › Edit Expression): edit the
 * trace's expression in place (same id, colour and cursors), pick a palette
 * or custom colour, and attach cursors. Variables, functions and constants
 * can be inserted at the caret.
 */
import { useMemo, useRef, useState } from "react";
import { Dialog, openModal } from "../ui/modal";
import type { WaveformController } from "./controller";
import { fileVariables, traceError } from "./data";
import { CONSTANT_NAMES, FUNCTION_NAMES } from "./expr";
import { plotColors } from "./prefs";
import { findTrace } from "./state";

export function openTraceEditDialog(doc: WaveformController, traceId: string, focus?: "colour"): Promise<void> {
  if (!findTrace(doc.state, traceId)) return Promise.resolve();
  return openModal<void>((close) => <TraceEditBody doc={doc} traceId={traceId} close={close} focus={focus} />);
}

type CursorChoice = "none" | "1" | "2" | "both";

/** Insert `text` into an input at its selection; returns the new value and caret. */
export function insertAt(value: string, start: number, end: number, text: string): { value: string; caret: number } {
  return { value: value.slice(0, start) + text + value.slice(end), caret: start + text.length };
}

function toHex(c: string): string {
  if (/^#[0-9a-f]{6}$/i.test(c)) return c;
  const m = /^rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)/i.exec(c);
  if (!m) return "#888888";
  return `#${[m[1], m[2], m[3]].map((v) => (+v).toString(16).padStart(2, "0")).join("")}`;
}

function TraceEditBody({ doc, traceId, close, focus }: { doc: WaveformController; traceId: string; close: () => void; focus?: "colour" }) {
  const hit = findTrace(doc.state, traceId)!;
  const C = plotColors();
  const [expr, setExpr] = useState(hit.trace.name);
  const [color, setColor] = useState(hit.trace.color);
  const [rgb, setRgb] = useState<string | null>(hit.trace.rgb ?? null);
  const s = doc.state;
  const initialCursor: CursorChoice = s.cursors[0]?.traceId === traceId && s.cursors[1]?.traceId === traceId ? "both" : s.cursors[0]?.traceId === traceId ? "1" : s.cursors[1]?.traceId === traceId ? "2" : "none";
  const [cursor, setCursor] = useState<CursorChoice>(initialCursor);
  const [error, setError] = useState<string | null>(null);
  const [filter, setFilter] = useState("");
  const input = useRef<HTMLTextAreaElement>(null);
  const live = useMemo(() => (expr.trim() ? traceError(doc.ds, expr) : "Enter an expression"), [doc.ds, expr]);
  const vars = useMemo(() => fileVariables(doc.ds).map((v) => v.name), [doc.ds]);
  const shownVars = useMemo(() => {
    const f = filter.trim().toLowerCase();
    return f ? vars.filter((v) => v.toLowerCase().includes(f)) : vars;
  }, [filter, vars]);

  const insert = (text: string) => {
    const el = input.current;
    const a = el?.selectionStart ?? expr.length;
    const b = el?.selectionEnd ?? expr.length;
    const r = insertAt(expr, a, b, text);
    setExpr(r.value);
    setError(null);
    requestAnimationFrame(() => {
      el?.focus();
      el?.setSelectionRange(r.caret, r.caret);
    });
  };

  const submit = () => {
    const err = doc.editTrace(traceId, expr, { color, rgb });
    if (err) {
      setError(err);
      return;
    }
    if (cursor !== initialCursor) {
      if (cursor === "none") doc.attachCursor(traceId, "none");
      else if (cursor === "both") doc.attachCursor(traceId, "both");
      else {
        if (initialCursor === "both") doc.attachCursor(traceId, "none");
        doc.attachCursor(traceId, cursor === "1" ? 0 : 1);
      }
    }
    close();
  };

  const swatch = rgb ?? C.trace(color);
  return (
    <Dialog
      title="Expression Editor"
      width={560}
      onClose={close}
      onSubmit={submit}
      className="wv-expr-dialog"
      footer={
        <>
          <span className="wv-dialog-note">Units are worked out from the expression (V × A = W, V ÷ A = Ω).</span>
          <button className="ts-btn" onClick={close}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={submit} disabled={!!live && !live.startsWith("Loading")}>
            OK
          </button>
        </>
      }
    >
      <label className="wv-field-label" htmlFor="wv-expr-input">
        Expression
      </label>
      <textarea
        id="wv-expr-input"
        ref={input}
        className={`ts-input wv-expr-input${error || (live && expr.trim()) ? " invalid" : ""}`}
        value={expr}
        rows={2}
        spellCheck={false}
        autoFocus={focus !== "colour"}
        onChange={(e) => {
          setExpr(e.target.value);
          setError(null);
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter" && !e.shiftKey) {
            e.preventDefault();
            submit();
          }
        }}
      />
      <div className={`wv-expr-status${error || live ? " bad" : " ok"}`} role="status">
        {error ?? live ?? "✓ Valid expression"}
      </div>
      <div className="wv-expr-helpers">
        <div className="wv-expr-col">
          <div className="wv-expr-head">
            Insert a trace
            <input className="ts-input wv-expr-filter" placeholder="Filter" value={filter} onChange={(e) => setFilter(e.target.value)} />
          </div>
          <div className="wv-expr-list" role="listbox" aria-label="Traces">
            {shownVars.map((v) => (
              <button key={v} className="wv-expr-chip" onClick={() => insert(v)} title={`Insert ${v}`}>
                {v}
              </button>
            ))}
          </div>
        </div>
        <div className="wv-expr-col narrow">
          <div className="wv-expr-head">Functions &amp; constants</div>
          <div className="wv-expr-list" aria-label="Functions">
            {FUNCTION_NAMES.filter((f) => f !== "magnitude" && f !== "arg").map((f) => (
              <button key={f} className="wv-expr-chip fn" onClick={() => insert(`${f}(`)}>
                {f}()
              </button>
            ))}
            {CONSTANT_NAMES.map((c) => (
              <button key={c} className="wv-expr-chip const" onClick={() => insert(c)}>
                {c}
              </button>
            ))}
            {["@", "**", "&", "|", "^", ">", "<"].map((o) => (
              <button key={o} className="wv-expr-chip op" onClick={() => insert(o)}>
                {o}
              </button>
            ))}
          </div>
        </div>
      </div>
      <div className="wv-expr-row">
        <div className="wv-expr-group">
          <div className="wv-field-label">Colour</div>
          <div className="wv-expr-colors">
            {Array.from({ length: 10 }, (_, i) => (
              <button
                key={i}
                className={`wv-menu-color${!rgb && color === i ? " on" : ""}`}
                style={{ background: C.trace(i) }}
                aria-label={`Palette colour ${i + 1}`}
                onClick={() => {
                  setColor(i);
                  setRgb(null);
                }}
              />
            ))}
            <label className="wv-custom-color" title="Custom colour">
              <input type="color" value={toHex(swatch)} autoFocus={focus === "colour"} aria-label="Custom colour" onChange={(e) => setRgb(e.target.value)} />
              <span>Custom…</span>
            </label>
          </div>
        </div>
        <div className="wv-expr-group">
          <div className="wv-field-label">Attached cursor</div>
          <div className="wv-radio-row" role="radiogroup" aria-label="Attached cursor">
            {(["none", "1", "2", "both"] as const).map((c) => (
              <label key={c} className="wv-radio">
                <input type="radio" name="wv-cursor" checked={cursor === c} onChange={() => setCursor(c)} />
                {c === "none" ? "None" : c === "both" ? "1st & 2nd" : c === "1" ? "1st" : "2nd"}
              </label>
            ))}
          </div>
        </div>
      </div>
    </Dialog>
  );
}
