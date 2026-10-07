/**
 * Export dialogs: data as text (traces, steps, polar or cartesian complex
 * values) and the plot as an image (PNG or SVG, screen or print colours).
 */
import { useMemo, useState } from "react";
import { bridge } from "../bridge";
import { notify } from "../ui/toast";
import { Dialog, openModal } from "../ui/modal";
import type { WaveformController } from "./controller";
import { fileVariables, runLabel } from "./data";
import { exportData, plottedTraces } from "./export";
import { renderPlotImage } from "./exportImage";

export function openExportDataDialog(doc: WaveformController): Promise<void> {
  if (doc.isOp()) return Promise.resolve();
  return openModal<void>((close) => <ExportDataBody doc={doc} close={close} />);
}

function ExportDataBody({ doc, close }: { doc: WaveformController; close: () => void }) {
  const plotted = useMemo(() => plottedTraces(doc.ds, doc.state), [doc]);
  const all = useMemo(() => {
    const names = [...plotted];
    for (const v of fileVariables(doc.ds).slice(1)) if (!names.some((n) => n.toLowerCase() === v.name.toLowerCase())) names.push(v.name);
    return names;
  }, [doc, plotted]);
  const [sel, setSel] = useState<Set<string>>(() => new Set(plotted.length ? plotted : all.slice(0, 1)));
  const [runsMode, setRunsMode] = useState<"shown" | "all">("shown");
  const [complex, setComplex] = useState<"polar" | "cartesian">("polar");
  const [busy, setBusy] = useState(false);
  const submit = async () => {
    const traces = all.filter((n) => sel.has(n));
    if (!traces.length) return;
    const def = doc.path ? doc.path.replace(/\.raw$/i, ".txt") : "waveform.txt";
    const path = await bridge.saveDialog({ title: "Export data as text", defaultPath: def, filters: [{ name: "Text", extensions: ["txt", "csv"] }] });
    if (!path) return;
    setBusy(true);
    try {
      await doc.ensureLoaded(traces);
      const text = exportData(doc.ds, { traces, runs: runsMode === "all" ? doc.ds.runs.map((_, i) => i) : doc.runs(), complex, sep: path.toLowerCase().endsWith(".csv") ? "," : "\t" });
      await bridge.writeFile(path, new TextEncoder().encode(text));
      notify(`Exported ${path}`, "success");
      close();
    } catch (e) {
      notify(`Export failed: ${e instanceof Error ? e.message : String(e)}`, "error");
      setBusy(false);
    }
  };
  return (
    <Dialog
      title="Export Data as Text"
      width={460}
      onClose={close}
      onSubmit={() => void submit()}
      footer={
        <>
          <span className="wv-dialog-note">{sel.size} selected · .csv uses commas, else tabs</span>
          <button className="ts-btn" onClick={close}>
            Cancel
          </button>
          <button className="ts-btn primary" disabled={!sel.size || busy} onClick={() => void submit()}>
            Export…
          </button>
        </>
      }
    >
      <div className="wv-steps-actions">
        <button className="ts-btn small" onClick={() => setSel(new Set(plotted))}>
          Plotted
        </button>
        <button className="ts-btn small" onClick={() => setSel(new Set(all))}>
          All
        </button>
        <button className="ts-btn small" onClick={() => setSel(new Set())}>
          None
        </button>
      </div>
      <div className="wv-varlist" aria-label="Traces to export">
        {all.map((n) => (
          <label key={n} className={`wv-var${sel.has(n) ? " selected" : ""}`}>
            <input
              type="checkbox"
              checked={sel.has(n)}
              onChange={(e) =>
                setSel((s) => {
                  const x = new Set(s);
                  if (e.target.checked) x.add(n);
                  else x.delete(n);
                  return x;
                })
              }
            />
            <span className="wv-var-name">{n}</span>
            {plotted.includes(n) && <span className="wv-var-tag">plotted</span>}
          </label>
        ))}
      </div>
      {doc.isStepped() && (
        <div className="wv-radio-row" role="radiogroup" aria-label="Steps">
          <label className="wv-radio">
            <input type="radio" checked={runsMode === "shown"} onChange={() => setRunsMode("shown")} />
            Shown steps ({doc.runs().map((r) => runLabel(doc.ds.runs[r].params, r)).slice(0, 3).join(", ")}
            {doc.runs().length > 3 ? ", …" : ""})
          </label>
          <label className="wv-radio">
            <input type="radio" checked={runsMode === "all"} onChange={() => setRunsMode("all")} />
            All {doc.ds.runs.length} steps
          </label>
        </div>
      )}
      {doc.ds.complex && (
        <div className="wv-radio-row" role="radiogroup" aria-label="Complex format">
          <label className="wv-radio">
            <input type="radio" checked={complex === "polar"} onChange={() => setComplex("polar")} />
            Polar (dB, degrees)
          </label>
          <label className="wv-radio">
            <input type="radio" checked={complex === "cartesian"} onChange={() => setComplex("cartesian")} />
            Cartesian (real, imaginary)
          </label>
        </div>
      )}
    </Dialog>
  );
}

export function openExportImageDialog(doc: WaveformController, format: "png" | "svg" = "png"): Promise<void> {
  if (doc.isOp()) return Promise.resolve();
  return openModal<void>((close) => <ExportImageBody doc={doc} close={close} initial={format} />);
}

function ExportImageBody({ doc, close, initial }: { doc: WaveformController; close: () => void; initial: "png" | "svg" }) {
  const [format, setFormat] = useState(initial);
  const [palette, setPalette] = useState<"screen" | "print">("screen");
  const [width, setWidth] = useState("1200");
  const [height, setHeight] = useState(String(Math.min(1600, 120 + 340 * doc.state.panes.length)));
  const [cursors, setCursors] = useState(true);
  const [busy, setBusy] = useState(false);
  const submit = async () => {
    const w = Math.round(Number(width));
    const h = Math.round(Number(height));
    if (!(w >= 200 && w <= 8000 && h >= 120 && h <= 8000)) return notify("Size: 200–8000 × 120–8000 px", "warn");
    const base = doc.path ? doc.path.replace(/\.raw$/i, "") : (doc.ds.title || "plot").replace(/[^\w.-]+/g, "_");
    const path = await bridge.saveDialog({ title: "Export plot image", defaultPath: `${base}.${format}`, filters: [{ name: format.toUpperCase(), extensions: [format] }] });
    if (!path) return;
    setBusy(true);
    try {
      const blob = await renderPlotImage(doc, { format, palette, width: w, height: h, cursors });
      await bridge.writeFile(path, new Uint8Array(await blob.arrayBuffer()));
      notify(`Saved ${path}`, "success");
      close();
    } catch (e) {
      notify(`Couldn't export: ${e instanceof Error ? e.message : String(e)}`, "error");
      setBusy(false);
    }
  };
  return (
    <Dialog
      title="Export Plot Image"
      width={420}
      onClose={close}
      onSubmit={() => void submit()}
      footer={
        <>
          <span className="wv-dialog-note">PNG is rendered at 2× for sharp printing.</span>
          <button className="ts-btn" onClick={close}>
            Cancel
          </button>
          <button className="ts-btn primary" disabled={busy} onClick={() => void submit()}>
            Save…
          </button>
        </>
      }
    >
      <div className="wv-axis-grid two">
        <label>Format</label>
        <select className="ts-input" value={format} onChange={(e) => setFormat(e.target.value as "png" | "svg")} aria-label="Format">
          <option value="png">PNG (bitmap)</option>
          <option value="svg">SVG (vector)</option>
        </select>
        <label>Colours</label>
        <select className="ts-input" value={palette} onChange={(e) => setPalette(e.target.value as "screen" | "print")} aria-label="Colours">
          <option value="screen">As on screen</option>
          <option value="print">Print (white background)</option>
        </select>
        <label>Width (px)</label>
        <input className="ts-input" value={width} onChange={(e) => setWidth(e.target.value)} aria-label="Width" />
        <label>Height (px)</label>
        <input className="ts-input" value={height} onChange={(e) => setHeight(e.target.value)} aria-label="Height" />
        <label />
        <label className="wv-check">
          <input type="checkbox" checked={cursors} onChange={(e) => setCursors(e.target.checked)} />
          Include cursors
        </label>
      </div>
    </Dialog>
  );
}
