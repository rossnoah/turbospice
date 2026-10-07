/** Select Steps and Manual Limits dialogs. */
import { useRef, useState } from "react";
import { Dialog, openModal } from "../ui/modal";
import { formatEngLabel, parseEng, type Range } from "./axes";
import type { WaveformController } from "./controller";
import { runLabel } from "./data";
import { activePane, paneX } from "./state";

export function openSelectStepsDialog(doc: WaveformController): Promise<void> {
  if (!doc.isStepped()) return Promise.resolve();
  return openModal<void>((close) => <StepsBody doc={doc} close={close} />);
}

function StepsBody({ doc, close }: { doc: WaveformController; close: () => void }) {
  const runs = doc.ds.runs;
  const paneId = doc.state.activePane;
  const [sel, setSel] = useState<boolean[]>(() => {
    const cur = doc.runs(paneId);
    return runs.map((_, i) => cur.includes(i));
  });
  const [autorange, setAutorange] = useState(true);
  const [allPanes, setAllPanes] = useState(true);
  const [annotate, setAnnotate] = useState(doc.state.annotateSteps);
  const submit = () => {
    const chosen = sel.flatMap((on, i) => (on ? [i] : []));
    if (chosen.length === 0) return;
    doc.setSteps(chosen, { autorange, paneId: allPanes || doc.state.panes.length === 1 ? undefined : paneId });
    if (annotate !== doc.state.annotateSteps) doc.toggleAnnotateSteps();
    close();
  };
  const count = sel.filter(Boolean).length;
  return (
    <Dialog
      title="Select steps"
      width={380}
      onClose={close}
      onSubmit={submit}
      footer={
        <>
          <span className="wv-dialog-note">
            {count} of {runs.length} shown
          </span>
          <button className="ts-btn" onClick={close}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={submit} disabled={count === 0}>
            OK
          </button>
        </>
      }
    >
      <div className="wv-steps-actions">
        <button className="ts-btn small" onClick={() => setSel(runs.map(() => true))}>
          Select all
        </button>
        <button className="ts-btn small" onClick={() => setSel(runs.map(() => false))}>
          Select none
        </button>
        <button className="ts-btn small" onClick={() => setSel((s) => s.map((v) => !v))}>
          Invert
        </button>
      </div>
      <div className="wv-varlist">
        {runs.map((r, i) => (
          <label key={i} className={`wv-var${sel[i] ? " selected" : ""}`}>
            <input type="checkbox" checked={sel[i]} onChange={(e) => setSel((s) => s.map((v, j) => (j === i ? e.target.checked : v)))} />
            <span className="wv-var-name">{runLabel(r.params, i)}</span>
            <span className="wv-var-kind">#{i + 1}</span>
          </label>
        ))}
      </div>
      <div className="wv-radio-row">
        <label className="wv-check">
          <input type="checkbox" checked={autorange} onChange={(e) => setAutorange(e.target.checked)} />
          Auto range
        </label>
        <label className={`wv-check${doc.state.panes.length === 1 ? " disabled" : ""}`}>
          <input type="checkbox" disabled={doc.state.panes.length === 1} checked={allPanes} onChange={(e) => setAllPanes(e.target.checked)} />
          Apply to all panes
        </label>
        <label className="wv-check">
          <input type="checkbox" checked={annotate} onChange={(e) => setAnnotate(e.target.checked)} />
          Annotate steps (legend)
        </label>
      </div>
    </Dialog>
  );
}

export function openManualLimitsDialog(doc: WaveformController): Promise<void> {
  if (doc.isOp()) return Promise.resolve();
  return openModal<void>((close) => <LimitsBody doc={doc} close={close} />);
}

interface Row {
  key: "x" | "y" | "y2";
  label: string;
  unit: string;
  range: Range;
}

function LimitsBody({ doc, close }: { doc: WaveformController; close: () => void }) {
  const pane = activePane(doc.state);
  const m = doc.paneModel(pane);
  const rows: Row[] = [{ key: "x", label: "Horizontal", unit: m.xUnit, range: paneX(doc.state, pane) ?? m.x }];
  if (m.axes[0]) rows.push({ key: "y", label: m.axes[0].label || "Left", unit: m.axes[0].unit, range: m.axes[0].range });
  if (m.axes[1]) rows.push({ key: "y2", label: m.axes[1].label || "Right", unit: m.axes[1].unit, range: m.axes[1].range });
  const refs = useRef<Record<string, HTMLInputElement | null>>({});
  const [error, setError] = useState<string | null>(null);

  const submit = () => {
    const out: Record<string, Range | null> = { x: null, y: null, y2: null };
    for (const r of rows) {
      const lo = parseEng(refs.current[`${r.key}min`]?.value ?? "");
      const hi = parseEng(refs.current[`${r.key}max`]?.value ?? "");
      if (lo === null || hi === null || !(hi > lo)) {
        setError(`${r.label}: enter two numbers with bottom < top`);
        return;
      }
      if (r.key === "x" && m.xLog && lo <= 0) {
        setError("Horizontal: a log axis needs positive limits");
        return;
      }
      out[r.key] = { min: lo, max: hi };
    }
    doc.setLimits(pane.id, out.x, out.y, out.y2);
    close();
  };

  return (
    <Dialog
      title="Axis limits"
      width={420}
      onClose={close}
      onSubmit={submit}
      footer={
        <>
          {error && <span className="wv-dialog-error">{error}</span>}
          <button className="ts-btn" onClick={close}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={submit}>
            Apply
          </button>
        </>
      }
    >
      <div className="wv-limits">
        <span />
        <span className="wv-limits-head">From</span>
        <span className="wv-limits-head">To</span>
        {rows.map((r) => (
          <LimitRow key={r.key} row={r} refs={refs.current} />
        ))}
      </div>
      <p className="wv-dialog-hint">Values accept SI prefixes, e.g. 1.5m, 10k, 2Meg.</p>
    </Dialog>
  );
}

function LimitRow({ row, refs }: { row: Row; refs: Record<string, HTMLInputElement | null> }) {
  const fmt = (v: number) => formatEngLabel(v, row.unit, 6).replace("−", "-");
  return (
    <>
      <span className="wv-limits-label">{row.label}</span>
      <input className="ts-input" defaultValue={fmt(row.range.min)} ref={(el) => void (refs[`${row.key}min`] = el)} />
      <input className="ts-input" defaultValue={fmt(row.range.max)} ref={(el) => void (refs[`${row.key}max`] = el)} />
    </>
  );
}
