/**
 * Plot annotation editor: text (with size) or a shape's line style, and the
 * colour. Opened by Place Text, or by double-clicking an annotation.
 */
import { useState } from "react";
import { Dialog, openModal } from "../ui/modal";
import type { WaveformController } from "./controller";
import { plotColors } from "./prefs";
import type { Annotation, LineStyle } from "./state";

const STYLES: { id: LineStyle; label: string }[] = [
  { id: "solid", label: "Solid" },
  { id: "dash", label: "Dashed" },
  { id: "dot", label: "Dotted" },
  { id: "dashdot", label: "Dash-dot" },
];

/** Edit annotation `id`, or (id null) place a new text annotation at `at` (data coordinates). */
export function openAnnotationDialog(doc: WaveformController, paneId: string, id: string | null, at?: { x: number; y: number }): Promise<void> {
  const pane = doc.state.panes.find((p) => p.id === paneId);
  if (!pane) return Promise.resolve();
  const a = id ? pane.annotations.find((x) => x.id === id) : null;
  if (id && !a) return Promise.resolve();
  return openModal<void>((close) => <AnnotationBody doc={doc} paneId={paneId} ann={a ?? null} at={at} close={close} />);
}

function AnnotationBody({ doc, paneId, ann, at, close }: { doc: WaveformController; paneId: string; ann: Annotation | null; at?: { x: number; y: number }; close: () => void }) {
  const isText = !ann || ann.kind === "text";
  const [text, setText] = useState(ann?.text ?? "");
  const [size, setSize] = useState(String(ann?.size ?? 12));
  const [style, setStyle] = useState<LineStyle>(ann?.style ?? "solid");
  const [color, setColor] = useState(ann?.color ?? "");
  const C = plotColors();
  const swatches = ["", ...Array.from({ length: 10 }, (_, i) => C.trace(i))];
  const submit = () => {
    if (isText && !text.trim()) return;
    const patch: Partial<Annotation> = isText ? { text, size: Math.max(6, Math.min(48, Number(size) || 12)), color: color || undefined } : { style, color: color || undefined };
    if (ann) doc.updateAnnotation(paneId, ann.id, { ...patch, pltStyle: undefined });
    else if (at) doc.addAnnotation(paneId, { kind: "text", x1: at.x, y1: at.y, x2: at.x, y2: at.y, ...patch });
    close();
  };
  return (
    <Dialog
      title={isText ? (ann ? "Edit Text" : "Place Text") : "Line Style and Colour"}
      width={420}
      onClose={close}
      onSubmit={submit}
      footer={
        <>
          {ann && (
            <button
              className="ts-btn danger"
              onClick={() => {
                doc.deleteAnnotation(paneId, ann.id);
                close();
              }}
            >
              Delete
            </button>
          )}
          <span className="wv-dialog-note" />
          <button className="ts-btn" onClick={close}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={submit} disabled={isText && !text.trim()}>
            OK
          </button>
        </>
      }
    >
      {isText ? (
        <>
          <label className="wv-field-label" htmlFor="wv-ann-text">
            Text
          </label>
          <textarea id="wv-ann-text" className="ts-input" rows={3} value={text} autoFocus onChange={(e) => setText(e.target.value)} />
          <div className="wv-axis-grid two">
            <label>Size (px)</label>
            <input className="ts-input" aria-label="Text size" value={size} onChange={(e) => setSize(e.target.value)} />
          </div>
        </>
      ) : (
        <div className="wv-radio-row" role="radiogroup" aria-label="Line style">
          {STYLES.map((s) => (
            <label key={s.id} className="wv-radio">
              <input type="radio" name="wv-ann-style" checked={style === s.id} onChange={() => setStyle(s.id)} />
              <svg width="34" height="8" aria-hidden>
                <line x1="1" y1="4" x2="33" y2="4" stroke="currentColor" strokeWidth="2" strokeDasharray={s.id === "dash" ? "6 3" : s.id === "dot" ? "1.5 3" : s.id === "dashdot" ? "6 3 1.5 3" : undefined} />
              </svg>
              {s.label}
            </label>
          ))}
        </div>
      )}
      <div className="wv-field-label">Colour</div>
      <div className="wv-expr-colors">
        {swatches.map((c, i) => (
          <button
            key={i}
            className={`wv-menu-color${color === c ? " on" : ""}${c ? "" : " auto"}`}
            style={{ background: c || C.fg }}
            aria-label={c ? `Colour ${i}` : "Automatic colour"}
            title={c ? undefined : "Automatic (text colour)"}
            onClick={() => setColor(c)}
          />
        ))}
        <label className="wv-custom-color">
          <input type="color" value={/^#[0-9a-f]{6}$/i.test(color) ? color : "#2b7cd3"} aria-label="Custom colour" onChange={(e) => setColor(e.target.value)} />
          <span>Custom…</span>
        </label>
      </div>
    </Dialog>
  );
}
