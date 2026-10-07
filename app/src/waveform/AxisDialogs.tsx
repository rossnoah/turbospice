/**
 * Axis dialogs, opened by clicking an axis (LTspice: click outside the plot
 * area with the ruler cursor):
 * - Horizontal: quantity plotted (parametric X), left/tick/right, logarithmic,
 *   eye diagram.
 * - Vertical (real data): top/tick/bottom, logarithmic.
 * - Magnitude (complex, left): range, representation (Bode, Nyquist,
 *   Cartesian) and linear/log/dB.
 * - Phase (complex, right): range, phase or group delay, unwrap, or none.
 */
import { useState } from "react";
import { Dialog, openModal } from "../ui/modal";
import { formatEngLabel, parseEng, type Range } from "./axes";
import type { WaveformController } from "./controller";
import { traceError, type ComplexMode } from "./data";
import type { EyeState, PhaseMode, YScale } from "./state";

const fmt = (v: number, unit: string) => formatEngLabel(v, unit, 6).replace("−", "-");

interface RangeFields {
  lo: string;
  hi: string;
  tick: string;
}

function rangeFields(r: Range, unit: string, tick: number | null): RangeFields {
  return { lo: fmt(r.min, unit), hi: fmt(r.max, unit), tick: tick ? fmt(tick, unit) : "" };
}

/** Parse the three range fields; `log` requires positive limits. */
export function parseRange(f: RangeFields, log: boolean): { range: Range; tick: number | null } | string {
  const lo = parseEng(f.lo);
  const hi = parseEng(f.hi);
  if (lo === null || hi === null) return "Enter numbers for both limits (SI prefixes allowed: 1.5m, 10k)";
  if (!(hi > lo)) return "The upper limit must be greater than the lower one";
  if (log && !(lo > 0)) return "A logarithmic axis needs positive limits";
  let tick: number | null = null;
  if (f.tick.trim()) {
    tick = parseEng(f.tick);
    if (tick === null || !(tick > 0)) return "The tick spacing must be a positive number (or blank for automatic)";
    if ((hi - lo) / tick > 200) return "That tick spacing gives too many ticks";
  }
  return { range: { min: lo, max: hi }, tick };
}

function RangeGrid({ f, set, labels, unit, disabledTick }: { f: RangeFields; set: (f: RangeFields) => void; labels: [string, string, string]; unit: string; disabledTick?: boolean }) {
  return (
    <div className="wv-axis-grid">
      <label>{labels[0]}</label>
      <input className="ts-input" aria-label={labels[0]} value={f.hi} onChange={(e) => set({ ...f, hi: e.target.value })} />
      <label>{labels[1]}</label>
      <input className="ts-input" aria-label={labels[1]} value={f.tick} placeholder={disabledTick ? "decades" : "auto"} disabled={disabledTick} onChange={(e) => set({ ...f, tick: e.target.value })} />
      <label>{labels[2]}</label>
      <input className="ts-input" aria-label={labels[2]} value={f.lo} onChange={(e) => set({ ...f, lo: e.target.value })} />
      {unit && <span className="wv-axis-unit">Unit: {unit}</span>}
    </div>
  );
}

function Footer({ error, close, submit, extra }: { error: string | null; close: () => void; submit: () => void; extra?: React.ReactNode }) {
  return (
    <>
      {error ? <span className="wv-dialog-error">{error}</span> : <span className="wv-dialog-note">SI prefixes allowed (1.5m, 10k, 2Meg). Blank tick = automatic.</span>}
      {extra}
      <button className="ts-btn" onClick={close}>
        Cancel
      </button>
      <button className="ts-btn primary" onClick={submit}>
        OK
      </button>
    </>
  );
}

// ---------------------------------------------------------------- horizontal

export function openXAxisDialog(doc: WaveformController, paneId: string): Promise<void> {
  if (doc.isOp()) return Promise.resolve();
  return openModal<void>((close) => <XAxisBody doc={doc} paneId={paneId} close={close} />);
}

function XAxisBody({ doc, paneId, close }: { doc: WaveformController; paneId: string; close: () => void }) {
  const pane = doc.state.panes.find((p) => p.id === paneId) ?? doc.state.panes[0];
  const m = doc.paneModel(pane);
  const axisName = doc.ds.variables[0]?.name ?? "time";
  const [expr, setExpr] = useState(doc.state.xExpr ?? axisName);
  const [f0] = useState(() => rangeFields(m.x, m.xUnit, m.xTick));
  const [f, setF] = useState(f0);
  const [log, setLog] = useState(m.xLog);
  const [error, setError] = useState<string | null>(null);
  const exprErr = expr.trim() && expr.trim().toLowerCase() !== axisName.toLowerCase() ? traceError(doc.ds, expr) : null;
  const exprChanged = (expr.trim() || axisName).toLowerCase() !== (doc.state.xExpr ?? axisName).toLowerCase();

  const submit = () => {
    if (exprErr && !exprErr.startsWith("Loading")) {
      setError(`Quantity plotted: ${exprErr}`);
      return;
    }
    if (exprChanged) {
      // A new quantity re-fits the axis.
      const err = doc.setXAxis({ expr: expr.trim(), log, range: null });
      if (err) setError(err);
      else close();
      return;
    }
    // Switching scale without touching the limits re-fits the axis (a linear
    // range starting at 0 has no logarithmic equivalent).
    if (log !== m.xLog && f.lo === f0.lo && f.hi === f0.hi) {
      const err = doc.setXAxis({ range: null, tick: null, log, paneId });
      if (err) setError(err);
      else close();
      return;
    }
    const r = parseRange(f, log);
    if (typeof r === "string") {
      setError(r);
      return;
    }
    const err = doc.setXAxis({ range: r.range, tick: log ? null : r.tick, log, paneId });
    if (err) setError(err);
    else close();
  };

  return (
    <Dialog
      title="Horizontal Axis"
      width={470}
      onClose={close}
      onSubmit={submit}
      footer={
        <Footer
          error={error}
          close={close}
          submit={submit}
          extra={
            <button
              className="ts-btn"
              onClick={() => {
                doc.setXAxis({ range: null, tick: null });
                close();
              }}
            >
              Autorange
            </button>
          }
        />
      }
    >
      <div className="wv-axis-qty">
        <label htmlFor="wv-xexpr">Quantity plotted</label>
        <input
          id="wv-xexpr"
          className={`ts-input${exprErr && !exprErr.startsWith("Loading") ? " invalid" : ""}`}
          value={expr}
          spellCheck={false}
          onChange={(e) => {
            setExpr(e.target.value);
            setError(null);
          }}
        />
        {doc.ds.analysis === "tran" && (
          <button
            className="ts-btn"
            onClick={() => {
              close();
              void openEyeDialog(doc);
            }}
          >
            Eye Diagram…
          </button>
        )}
      </div>
      {exprChanged ? (
        <p className="wv-dialog-hint">Plot every trace against this quantity (an X–Y plot). The axis limits are re-fitted.</p>
      ) : (
        <fieldset className="wv-fieldset">
          <legend>Axis limits</legend>
          <div className="wv-axis-row">
            <label>Left</label>
            <input className="ts-input" aria-label="Left" value={f.lo} onChange={(e) => setF({ ...f, lo: e.target.value })} />
            <label>Tick</label>
            <input className="ts-input" aria-label="Tick" value={log ? "" : f.tick} placeholder={log ? "decades" : "auto"} disabled={log} onChange={(e) => setF({ ...f, tick: e.target.value })} />
            <label>Right</label>
            <input className="ts-input" aria-label="Right" value={f.hi} onChange={(e) => setF({ ...f, hi: e.target.value })} />
          </div>
        </fieldset>
      )}
      <label className="wv-check">
        <input type="checkbox" checked={log} onChange={(e) => setLog(e.target.checked)} aria-label="Logarithmic" />
        Logarithmic
      </label>
    </Dialog>
  );
}

// ---------------------------------------------------------------- vertical

export function openYAxisDialog(doc: WaveformController, paneId: string, axis: 0 | 1): Promise<void> {
  if (doc.isOp()) return Promise.resolve();
  const pane = doc.state.panes.find((p) => p.id === paneId);
  if (!pane) return Promise.resolve();
  if (doc.ds.complex && pane.complexMode !== "nyquist") {
    if (axis === 0) return openModal<void>((close) => <MagnitudeBody doc={doc} paneId={paneId} close={close} />);
    return openModal<void>((close) => <PhaseBody doc={doc} paneId={paneId} close={close} />);
  }
  return openModal<void>((close) => <RealYBody doc={doc} paneId={paneId} axis={axis} close={close} />);
}

function RealYBody({ doc, paneId, axis, close }: { doc: WaveformController; paneId: string; axis: 0 | 1; close: () => void }) {
  const pane = doc.state.panes.find((p) => p.id === paneId)!;
  const m = doc.paneModel(pane);
  const ax = m.axes[axis] ?? m.axes[0];
  const [f0] = useState(() => rangeFields(ax?.range ?? { min: -1, max: 1 }, ax?.unit ?? "", ax?.tick ?? null));
  const [f, setF] = useState(f0);
  const [log, setLog] = useState(!!ax?.log);
  const [error, setError] = useState<string | null>(null);
  const submit = () => {
    if (log !== !!ax?.log && f.lo === f0.lo && f.hi === f0.hi) {
      // Scale change only: re-fit (a linear range through 0 has no log equivalent).
      doc.setYAxis(paneId, axis, { range: null, tick: null, scale: log ? "log" : "lin" });
      close();
      return;
    }
    const r = parseRange(f, log);
    if (typeof r === "string") {
      setError(r);
      return;
    }
    doc.setYAxis(paneId, axis, { range: r.range, tick: log ? null : r.tick, scale: log ? "log" : "lin" });
    close();
  };
  const title = `${axis === 0 ? "Left" : "Right"} Vertical Axis${ax?.label ? ` — ${ax.label}` : ""}`;
  return (
    <Dialog title={title} width={380} onClose={close} onSubmit={submit} footer={<Footer error={error} close={close} submit={submit} />}>
      <fieldset className="wv-fieldset">
        <legend>Axis limits</legend>
        <RangeGrid f={f} set={setF} labels={["Top", "Tick", "Bottom"]} unit={ax?.unit ?? ""} disabledTick={log} />
      </fieldset>
      <label className="wv-check">
        <input type="checkbox" checked={log} onChange={(e) => setLog(e.target.checked)} aria-label="Logarithmic" />
        Logarithmic
      </label>
    </Dialog>
  );
}

const REPS: { id: ComplexMode; label: string }[] = [
  { id: "bode", label: "Bode" },
  { id: "nyquist", label: "Nyquist" },
  { id: "reim", label: "Cartesian" },
];

function MagnitudeBody({ doc, paneId, close }: { doc: WaveformController; paneId: string; close: () => void }) {
  const pane = doc.state.panes.find((p) => p.id === paneId)!;
  const m = doc.paneModel(pane);
  const ax = m.axes[0]!;
  const [rep, setRep] = useState<ComplexMode>(pane.complexMode);
  const [scale, setScale] = useState<YScale>(pane.yScale);
  const [f, setF] = useState(rangeFields(ax.range, ax.unit, ax.tick));
  const [error, setError] = useState<string | null>(null);
  const changedMode = rep !== pane.complexMode || (rep === "bode" && scale !== pane.yScale);
  const submit = () => {
    if (changedMode) {
      doc.setComplexMode(paneId, rep, rep === "bode" ? scale : undefined);
      close();
      return;
    }
    const r = parseRange(f, ax.log);
    if (typeof r === "string") {
      setError(r);
      return;
    }
    doc.setYAxis(paneId, 0, { range: r.range, tick: ax.log ? null : r.tick });
    close();
  };
  return (
    <Dialog title="Left Vertical Axis — Magnitude" width={480} onClose={close} onSubmit={submit} footer={<Footer error={error} close={close} submit={submit} />}>
      <div className="wv-axis-cols">
        <fieldset className="wv-fieldset">
          <legend>Range</legend>
          {changedMode ? <p className="wv-dialog-hint">The range is re-fitted for the new representation.</p> : <RangeGrid f={f} set={setF} labels={["Top", "Tick", "Bottom"]} unit={ax.unit} disabledTick={ax.log} />}
        </fieldset>
        <fieldset className="wv-fieldset">
          <legend>Representation</legend>
          <select className="ts-input" aria-label="Representation" value={rep} onChange={(e) => setRep(e.target.value as ComplexMode)}>
            {REPS.map((r) => (
              <option key={r.id} value={r.id}>
                {r.label}
              </option>
            ))}
          </select>
          <div className="wv-radio-col" role="radiogroup" aria-label="Magnitude scale">
            {(
              [
                ["lin", "Linear"],
                ["log", "Logarithmic"],
                ["db", "Decibel"],
              ] as const
            ).map(([id, label]) => (
              <label key={id} className={`wv-radio${rep !== "bode" ? " disabled" : ""}`}>
                <input type="radio" name="wv-magscale" disabled={rep !== "bode"} checked={scale === id} onChange={() => setScale(id)} />
                {label}
              </label>
            ))}
          </div>
        </fieldset>
      </div>
    </Dialog>
  );
}

function PhaseBody({ doc, paneId, close }: { doc: WaveformController; paneId: string; close: () => void }) {
  const pane = doc.state.panes.find((p) => p.id === paneId)!;
  const m = doc.paneModel(pane);
  const ax = m.axes[1];
  const [mode, setMode] = useState<PhaseMode>(pane.phase === "none" ? "phase" : pane.phase);
  const [unwrap, setUnwrap] = useState(pane.unwrap);
  const [f, setF] = useState(rangeFields(ax?.range ?? { min: -180, max: 180 }, ax?.unit ?? "°", ax?.tick ?? null));
  const [error, setError] = useState<string | null>(null);
  const changed = mode !== pane.phase || unwrap !== pane.unwrap;
  const submit = () => {
    if (changed) {
      doc.setPhase(paneId, mode, unwrap);
      close();
      return;
    }
    const r = parseRange(f, false);
    if (typeof r === "string") {
      setError(r);
      return;
    }
    doc.setYAxis(paneId, 1, { range: r.range, tick: r.tick });
    close();
  };
  return (
    <Dialog
      title="Right Vertical Axis — Phase"
      width={480}
      onClose={close}
      onSubmit={submit}
      footer={
        <Footer
          error={error}
          close={close}
          submit={submit}
          extra={
            <button
              className="ts-btn"
              onClick={() => {
                doc.setPhase(paneId, "none", pane.unwrap);
                close();
              }}
            >
              Don’t plot phase
            </button>
          }
        />
      }
    >
      <div className="wv-axis-cols">
        <fieldset className="wv-fieldset">
          <legend>Range</legend>
          {changed || !ax ? <p className="wv-dialog-hint">The range is re-fitted for the new quantity.</p> : <RangeGrid f={f} set={setF} labels={["Top", "Tick", "Bottom"]} unit={ax.unit} />}
        </fieldset>
        <fieldset className="wv-fieldset">
          <legend>Representation</legend>
          <div className="wv-radio-col" role="radiogroup" aria-label="Phase representation">
            <label className="wv-radio">
              <input type="radio" name="wv-phase" checked={mode === "phase"} onChange={() => setMode("phase")} />
              Phase
            </label>
            <label className={`wv-radio indent${mode !== "phase" ? " disabled" : ""}`}>
              <input type="checkbox" disabled={mode !== "phase"} checked={unwrap} onChange={(e) => setUnwrap(e.target.checked)} />
              Unwrap (no ±180° jumps)
            </label>
            <label className="wv-radio">
              <input type="radio" name="wv-phase" checked={mode === "groupDelay"} onChange={() => setMode("groupDelay")} />
              Group delay
            </label>
          </div>
        </fieldset>
      </div>
    </Dialog>
  );
}

// ---------------------------------------------------------------- eye diagram

export function openEyeDialog(doc: WaveformController): Promise<void> {
  return openModal<void>((close) => <EyeBody doc={doc} close={close} />);
}

function EyeBody({ doc, close }: { doc: WaveformController; close: () => void }) {
  const e = doc.state.eye;
  const full = doc.fullX();
  const [period, setPeriod] = useState(e ? fmt(e.period, "s") : fmt((full.max - full.min) / 20, "s"));
  const [baud, setBaud] = useState("");
  const [delay, setDelay] = useState(e ? fmt(e.delay, "s") : "0s");
  const [periods, setPeriods] = useState(String(e?.periods ?? 2));
  const [start, setStart] = useState(e ? fmt(e.start, "s") : "0s");
  const [error, setError] = useState<string | null>(null);
  const submit = () => {
    let p = parseEng(period);
    if (baud.trim()) {
      const b = parseEng(baud);
      if (b === null || !(b > 0)) {
        setError("Baud rate must be a positive number");
        return;
      }
      p = 1 / b;
    }
    const d = parseEng(delay);
    const s = parseEng(start);
    const n = Math.round(Number(periods));
    if (p === null || !(p > 0)) {
      setError("The unit interval must be a positive time");
      return;
    }
    if (d === null || s === null || !(n >= 1 && n <= 8)) {
      setError("Check the delay, start time and periods (1–8)");
      return;
    }
    const eye: EyeState = { period: p, delay: d, periods: n, start: s };
    doc.setEye(eye);
    close();
  };
  return (
    <Dialog
      title="Eye Diagram"
      width={420}
      onClose={close}
      onSubmit={submit}
      footer={
        <Footer
          error={error}
          close={close}
          submit={submit}
          extra={
            e ? (
              <button
                className="ts-btn"
                onClick={() => {
                  doc.setEye(null);
                  close();
                }}
              >
                Turn Off
              </button>
            ) : undefined
          }
        />
      }
    >
      <p className="wv-dialog-hint">Folds the time axis every unit interval so successive bits overlay each other.</p>
      <div className="wv-axis-grid two">
        <label>Unit interval</label>
        <input className="ts-input" aria-label="Unit interval" value={period} onChange={(ev) => setPeriod(ev.target.value)} />
        <label>or baud rate</label>
        <input className="ts-input" aria-label="Baud rate" value={baud} placeholder="e.g. 1Meg" onChange={(ev) => setBaud(ev.target.value)} />
        <label>Delay</label>
        <input className="ts-input" aria-label="Delay" value={delay} onChange={(ev) => setDelay(ev.target.value)} />
        <label>Unit intervals shown</label>
        <input className="ts-input" aria-label="Periods" value={periods} onChange={(ev) => setPeriods(ev.target.value)} />
        <label>Ignore data before</label>
        <input className="ts-input" aria-label="Start" value={start} onChange={(ev) => setStart(ev.target.value)} />
      </div>
    </Dialog>
  );
}
