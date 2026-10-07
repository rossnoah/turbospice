/**
 * FFT dialog (View › FFT): traces, number of points, time range (whole run,
 * current zoom or custom), binomial smoothing and the window (with its shape
 * parameter and a preview). The result opens in a new tab.
 */
import { useEffect, useMemo, useRef, useState } from "react";
import { fftWindowShape, fftWindows, type FftWindowInfo } from "../bridge/wave";
import { notify } from "../ui/toast";
import { Dialog, openModal } from "../ui/modal";
import { workspace } from "../workspace/workspace";
import { formatEngLabel, parseEng } from "./axes";
import { WaveformController } from "./controller";
import { lowerBound } from "./decimate";
import { resolveTrace, runLabel } from "./data";
import { PARAM_LABELS, WINDOW_LABELS, computeFft, defaultPoints, fftInitialState, type FftOptions } from "./fft";
import { activePane, findTrace } from "./state";

/** Remembered between dialogs (like LTspice). */
let last: { window: string; param?: number; smooth: number; removeDc: boolean; range: "zoom" | "all" | "custom" } = {
  window: "none",
  smooth: 0,
  removeDc: true,
  range: "zoom",
};

export function openFftDialog(doc: WaveformController, traceIds?: string[]): Promise<void> {
  if (doc.ds.analysis !== "tran") {
    notify("FFT needs transient data", "warn");
    return Promise.resolve();
  }
  if (!doc.hasTraces()) {
    notify("Plot a trace first", "warn");
    return Promise.resolve();
  }
  return openModal<void>((close) => <FftBody doc={doc} close={close} initial={traceIds} />);
}

/** Run the FFT and open the result as a new tab. Returns the new document. */
export async function runFft(doc: WaveformController, o: FftOptions): Promise<WaveformController> {
  const ds = await computeFft(doc, o);
  const out = WaveformController.fromDataset(ds, null);
  out.resetView(fftInitialState(ds));
  workspace.open(out);
  return out;
}

function FftBody({ doc, close, initial }: { doc: WaveformController; close: () => void; initial?: string[] }) {
  const s = doc.state;
  const traces = useMemo(() => {
    const seen = new Set<string>();
    const out: { id: string; name: string }[] = [];
    for (const p of s.panes)
      for (const t of p.traces)
        if (!seen.has(t.name.toLowerCase())) {
          seen.add(t.name.toLowerCase());
          out.push({ id: t.id, name: t.name });
        }
    return out;
  }, [s]);
  const defSel = initial?.length ? initial : [s.activeTrace ?? activePane(s).traces[0]?.id].filter((x): x is string => !!x);
  const [sel, setSel] = useState<Set<string>>(() => new Set(defSel.map((id) => findTrace(s, id)?.trace.name.toLowerCase() ?? "")));
  const full = doc.fullX();
  const zoom = doc.paneXRange(activePane(s).id);
  const [range, setRange] = useState<"zoom" | "all" | "custom">(last.range);
  const [t0, setT0] = useState(formatEngLabel(zoom.min, "s", 6));
  const [t1, setT1] = useState(formatEngLabel(zoom.max, "s", 6));
  const [windows, setWindows] = useState<FftWindowInfo[]>([]);
  const [win, setWin] = useState(last.window);
  const [param, setParam] = useState(last.param !== undefined ? String(last.param) : "");
  const [smooth, setSmooth] = useState(String(last.smooth));
  const [removeDc, setRemoveDc] = useState(last.removeDc);
  const [allRuns, setAllRuns] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const span = range === "all" ? full : range === "zoom" ? zoom : { min: parseEng(t0) ?? NaN, max: parseEng(t1) ?? NaN };
  // Samples in range on the first run: a default point count.
  const samples = useMemo(() => {
    const x = doc.cache.runAxis(doc.runs()[0] ?? 0).x;
    return Math.max(2, lowerBound(x, span.max) - lowerBound(x, span.min));
  }, [doc, span.min, span.max]);
  const [points, setPoints] = useState(() => String(defaultPoints(samples)));

  useEffect(() => {
    fftWindows().then(setWindows, (e: unknown) => setError(`Couldn't list windows: ${e instanceof Error ? e.message : String(e)}`));
  }, []);
  const info = windows.find((w) => w.id === win);
  useEffect(() => {
    if (info && info.param !== null && param === "") setParam(String(info.param));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [info]);

  const submit = async () => {
    const names = traces.filter((t) => sel.has(t.name.toLowerCase())).map((t) => t.name);
    if (!names.length) return setError("Select at least one trace");
    const n = Math.round(Number(points));
    if (!(n >= 16 && n <= 1 << 24)) return setError("Number of points: 16 … 16777216");
    if (!(span.max > span.min)) return setError("The time range is empty");
    const sm = Math.round(Number(smooth));
    if (!(sm >= 0 && sm <= 1000)) return setError("Smoothing passes: 0 … 1000");
    let p: number | undefined;
    if (info?.param !== null && info?.param !== undefined) {
      p = Number(param);
      if (!Number.isFinite(p)) return setError(`${PARAM_LABELS[win] ?? "Parameter"}: enter a number`);
    }
    last = { window: win, param: p, smooth: sm, removeDc, range };
    setBusy(true);
    setError(null);
    try {
      await runFft(doc, { traces: names, runs: allRuns ? doc.runs() : [doc.runs()[0] ?? 0], n, t0: span.min, t1: span.max, window: win, param: p, smooth: sm, removeDc });
      close();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      setBusy(false);
    }
  };

  const reset = () => {
    setWin("none");
    setParam("");
    setSmooth("0");
    setRemoveDc(true);
    setRange("zoom");
    setPoints(String(defaultPoints(samples)));
  };

  return (
    <Dialog
      title="FFT"
      width={560}
      onClose={close}
      onSubmit={() => void submit()}
      className="wv-fft-dialog"
      footer={
        <>
          {error ? <span className="wv-dialog-error">{error}</span> : <span className="wv-dialog-note">Magnitudes are RMS; the mean is removed before windowing and shown at 0 Hz.</span>}
          <button className="ts-btn" onClick={reset}>
            Defaults
          </button>
          <button className="ts-btn" onClick={close}>
            Cancel
          </button>
          <button className="ts-btn primary" disabled={busy} onClick={() => void submit()}>
            {busy ? "Computing…" : "OK"}
          </button>
        </>
      }
    >
      <div className="wv-fft-grid">
        <fieldset className="wv-fieldset">
          <legend>Traces</legend>
          <div className="wv-varlist short" role="listbox" aria-label="Traces to transform" aria-multiselectable="true">
            {traces.map((t) => {
              const on = sel.has(t.name.toLowerCase());
              const ok = resolveTrace(doc.ds, t.name) !== null;
              return (
                <label key={t.id} className={`wv-var${on ? " selected" : ""}`}>
                  <input
                    type="checkbox"
                    disabled={!ok}
                    checked={on}
                    onChange={(e) =>
                      setSel((cur) => {
                        const n = new Set(cur);
                        if (e.target.checked) n.add(t.name.toLowerCase());
                        else n.delete(t.name.toLowerCase());
                        return n;
                      })
                    }
                  />
                  <span className="wv-var-name">{t.name}</span>
                </label>
              );
            })}
          </div>
          {doc.isStepped() && (
            <label className="wv-check">
              <input type="checkbox" checked={allRuns} onChange={(e) => setAllRuns(e.target.checked)} />
              Every shown step ({doc.runs().length}); else only {runLabel(doc.ds.runs[doc.runs()[0] ?? 0]?.params ?? [], doc.runs()[0] ?? 0)}
            </label>
          )}
        </fieldset>
        <div>
          <fieldset className="wv-fieldset">
            <legend>Time range</legend>
            <div className="wv-radio-col" role="radiogroup" aria-label="Time range">
              <label className="wv-radio">
                <input type="radio" name="wv-fft-range" checked={range === "zoom"} onChange={() => setRange("zoom")} />
                Current zoom ({formatEngLabel(zoom.min, "s", 3)} … {formatEngLabel(zoom.max, "s", 3)})
              </label>
              <label className="wv-radio">
                <input type="radio" name="wv-fft-range" checked={range === "all"} onChange={() => setRange("all")} />
                Whole run ({formatEngLabel(full.min, "s", 3)} … {formatEngLabel(full.max, "s", 3)})
              </label>
              <label className="wv-radio">
                <input type="radio" name="wv-fft-range" checked={range === "custom"} onChange={() => setRange("custom")} />
                Custom
              </label>
            </div>
            {range === "custom" && (
              <div className="wv-axis-row">
                <label>Start</label>
                <input className="ts-input" aria-label="Start time" value={t0} onChange={(e) => setT0(e.target.value)} />
                <label>End</label>
                <input className="ts-input" aria-label="End time" value={t1} onChange={(e) => setT1(e.target.value)} />
              </div>
            )}
          </fieldset>
          <div className="wv-axis-grid two">
            <label>Number of points</label>
            <input className="ts-input" aria-label="Number of points" value={points} onChange={(e) => setPoints(e.target.value)} />
            <label>Binomial smoothing passes</label>
            <input className="ts-input" aria-label="Smoothing passes" value={smooth} onChange={(e) => setSmooth(e.target.value)} />
          </div>
          <p className="wv-dialog-hint">{samples.toLocaleString()} samples in range; any count works (not only powers of two).</p>
        </div>
      </div>
      <fieldset className="wv-fieldset">
        <legend>Window (normalised to unit area)</legend>
        <div className="wv-fft-window">
          <div className="wv-axis-grid two">
            <label htmlFor="wv-fft-win">Window</label>
            <select id="wv-fft-win" className="ts-input" value={win} onChange={(e) => {
              setWin(e.target.value);
              setParam("");
            }}>
              {(windows.length ? windows : [{ id: "none", param: null }]).map((w) => (
                <option key={w.id} value={w.id}>
                  {WINDOW_LABELS[w.id] ?? w.id}
                </option>
              ))}
            </select>
            {info?.param !== null && info?.param !== undefined && (
              <>
                <label>{PARAM_LABELS[win] ?? "Parameter"}</label>
                <input className="ts-input" aria-label={PARAM_LABELS[win] ?? "Parameter"} value={param} onChange={(e) => setParam(e.target.value)} />
              </>
            )}
            <label />
            <label className="wv-check">
              <input type="checkbox" checked={removeDc} onChange={(e) => setRemoveDc(e.target.checked)} />
              Remove the mean before windowing
            </label>
          </div>
          <WindowPreview window={win} param={param === "" ? undefined : Number(param)} />
        </div>
      </fieldset>
    </Dialog>
  );
}

function WindowPreview({ window: w, param }: { window: string; param?: number }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const [shape, setShape] = useState<number[] | null>(null);
  useEffect(() => {
    let live = true;
    fftWindowShape(w, Number.isFinite(param) ? param : undefined, 128).then(
      (s) => live && setShape(s),
      () => live && setShape(null),
    );
    return () => {
      live = false;
    };
  }, [w, param]);
  useEffect(() => {
    const c = ref.current;
    if (!c || !shape) return;
    const dpr = window.devicePixelRatio || 1;
    const W = 150;
    const H = 70;
    c.width = W * dpr;
    c.height = H * dpr;
    const ctx = c.getContext("2d");
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, W, H);
    const mx = Math.max(1, ...shape);
    const mn = Math.min(0, ...shape);
    ctx.strokeStyle = "rgba(128,128,128,0.5)";
    ctx.beginPath();
    const y0 = H - 6 - ((0 - mn) / (mx - mn)) * (H - 12);
    ctx.moveTo(4, y0);
    ctx.lineTo(W - 4, y0);
    ctx.stroke();
    ctx.strokeStyle = "#2b7cd3";
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    shape.forEach((v, i) => {
      const x = 4 + (i / (shape.length - 1)) * (W - 8);
      const y = H - 6 - ((v - mn) / (mx - mn)) * (H - 12);
      if (i) ctx.lineTo(x, y);
      else ctx.moveTo(x, y);
    });
    ctx.stroke();
  }, [shape]);
  return (
    <div className="wv-fft-preview" aria-label="Window shape preview">
      <canvas ref={ref} style={{ width: 150, height: 70 }} />
      <span>Window shape</span>
    </div>
  );
}
