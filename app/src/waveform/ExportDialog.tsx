/**
 * Export dialogs: data as text (traces, steps, polar or cartesian complex
 * values) and the plot as an image (PNG at a chosen DPI, SVG or PDF, in any
 * plot theme), or copied to the clipboard.
 */
import { useMemo, useState } from "react";
import { bridge } from "../bridge";
import { notify } from "../ui/toast";
import { Dialog, openModal } from "../ui/modal";
import type { WaveformController } from "./controller";
import { fileVariables, runLabel } from "./data";
import { exportData, plottedTraces } from "./export";
import { copyPlotImage, defaultImageHeight, renderPlotImage, type ImageTheme, type PlotImageOptions } from "./exportImage";
import { PLOT_THEMES, wavePrefs, type PlotThemeId } from "./prefs";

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

export type ImageFormat = "png" | "svg" | "pdf";

export function openExportImageDialog(doc: WaveformController, format: ImageFormat = "png"): Promise<void> {
  if (doc.isOp()) return Promise.resolve();
  return openModal<void>((close) => <ExportImageBody doc={doc} close={close} initial={format} />);
}

const DPIS = [72, 96, 150, 300, 600];
const THEMES: { id: ImageTheme; label: string }[] = [
  { id: "screen", label: "As on screen" },
  ...PLOT_THEMES.filter((t) => t.id !== "app").map((t) => ({ id: t.id as ImageTheme, label: t.label })),
  { id: "app", label: "TurboSpice" },
  { id: "print", label: "TurboSpice on white" },
];

/**
 * Whether an image export includes the cursors unless the user says
 * otherwise: not in a publication figure (the Publication style, or the
 * screen style while the plot uses it).
 */
export function defaultIncludeCursors(palette: ImageTheme, plotTheme: PlotThemeId): boolean {
  return palette !== "publication" && !(palette === "screen" && plotTheme === "publication");
}

/** Figure size presets (CSS px at 96/in): journal columns and the screen default. */
export type SizePreset = "column" | "two-column" | "slide" | "screen";
export const SIZE_PRESETS: { id: SizePreset; label: string; hint: string }[] = [
  { id: "column", label: "1 column", hint: "3.5 in wide: a single journal or IEEE column" },
  { id: "two-column", label: "2 columns", hint: "7.16 in wide: across both columns of a page" },
  { id: "slide", label: "Slide", hint: "10 in wide: a 16:9 presentation slide" },
  { id: "screen", label: "Screen", hint: "1200 px wide: as large as a maximised plot window" },
];

/** Width × height (CSS px, 96/in) of a size preset for a plot with `panes` panes. */
export function presetSize(preset: SizePreset, panes: number): { w: number; h: number } {
  const n = Math.max(1, panes);
  const inch = (v: number) => Math.round(v * 96);
  if (preset === "column") return { w: inch(3.5), h: inch(Math.min(9, 0.6 + 2 * n)) };
  if (preset === "two-column") return { w: inch(7.16), h: inch(Math.min(9, 0.6 + 2.2 * n)) };
  if (preset === "slide") return { w: inch(10), h: inch(Math.min(5.6, 0.8 + 2.4 * n)) };
  return { w: 1200, h: defaultImageHeight(n) };
}

/** The preset a style starts with: a one-column figure for the publication style, else the screen size. */
export function defaultPreset(palette: ImageTheme, plotTheme: PlotThemeId): SizePreset {
  return palette === "publication" || (palette === "screen" && plotTheme === "publication") ? "column" : "screen";
}

/** Image size of an export at `dpi` (PNG pixels) or in points (PDF). */
export function exportSizeNote(format: ImageFormat, w: number, h: number, dpi: number): string {
  const inch = (px: number) => (px / 96).toFixed(2);
  if (format === "png") return `${Math.round((w * dpi) / 96)} × ${Math.round((h * dpi) / 96)} px · ${inch(w)} × ${inch(h)} in at ${dpi} DPI`;
  if (format === "pdf") return `${Math.round(w * 0.75)} × ${Math.round(h * 0.75)} pt (${inch(w)} × ${inch(h)} in), vector`;
  return `${w} × ${h} px viewBox, vector`;
}

function ExportImageBody({ doc, close, initial }: { doc: WaveformController; close: () => void; initial: ImageFormat }) {
  const [format, setFormat] = useState<ImageFormat>(initial);
  const [palette, setPalette] = useState<ImageTheme>("screen");
  const panes = doc.state.panes.length;
  const first = presetSize(defaultPreset("screen", wavePrefs.get().plotTheme), panes);
  const [width, setWidth] = useState(String(first.w));
  const [height, setHeight] = useState(String(first.h));
  // The size follows the style's preset until the user picks or types one.
  const [sizeTouched, setSizeTouched] = useState(false);
  const applyPreset = (id: SizePreset) => {
    const z = presetSize(id, panes);
    setWidth(String(z.w));
    setHeight(String(z.h));
  };
  const changePalette = (v: ImageTheme) => {
    setPalette(v);
    if (!sizeTouched) applyPreset(defaultPreset(v, wavePrefs.get().plotTheme));
  };
  const [dpi, setDpi] = useState("300");
  const [cursorChoice, setCursors] = useState<boolean | null>(null);
  const cursors = cursorChoice ?? defaultIncludeCursors(palette, wavePrefs.get().plotTheme);
  const [busy, setBusy] = useState(false);
  const w = Math.round(Number(width));
  const h = Math.round(Number(height));
  const d = Math.round(Number(dpi));
  const valid = w >= 200 && w <= 8000 && h >= 120 && h <= 8000 && d >= 36 && d <= 1200 && (w * h * (d / 96) ** 2 <= 2.6e8 || format !== "png");
  const opts = (): PlotImageOptions => ({ format, palette, width: w, height: h, cursors, dpi: d });
  const submit = async () => {
    if (!valid) return notify("Size: 200–8000 × 120–8000 px, 36–1200 DPI (PNG up to about 260 megapixels)", "warn");
    const base = doc.path ? doc.path.replace(/\.raw$/i, "") : (doc.ds.title || "plot").replace(/[^\w.-]+/g, "_");
    const path = await bridge.saveDialog({ title: "Export plot image", defaultPath: `${base}.${format}`, filters: [{ name: format.toUpperCase(), extensions: [format] }] });
    if (!path) return;
    setBusy(true);
    try {
      const blob = await renderPlotImage(doc, opts());
      await bridge.writeFile(path, new Uint8Array(await blob.arrayBuffer()));
      notify(`Saved ${path}`, "success");
      close();
    } catch (e) {
      notify(`Couldn't export: ${e instanceof Error ? e.message : String(e)}`, "error");
      setBusy(false);
    }
  };
  const copy = () => {
    copyPlotImage(doc, palette).then(
      () => notify("Plot copied to the clipboard", "success", 1500),
      (e: unknown) => notify(`Couldn't copy: ${e instanceof Error ? e.message : String(e)}`, "error"),
    );
  };
  return (
    <Dialog
      title="Export Plot Image"
      width={460}
      onClose={close}
      onSubmit={() => void submit()}
      footer={
        <>
          <button className="ts-btn" onClick={copy} title="Copy a 2× PNG (and SVG where supported) to the clipboard">
            Copy to Clipboard
          </button>
          <span className="wv-dialog-note" />
          <button className="ts-btn" onClick={close}>
            Cancel
          </button>
          <button className="ts-btn primary" disabled={busy || !valid} onClick={() => void submit()}>
            Save…
          </button>
        </>
      }
    >
      <div className="wv-axis-grid two">
        <label htmlFor="wv-x-fmt">Format</label>
        <select id="wv-x-fmt" className="ts-input" value={format} onChange={(e) => setFormat(e.target.value as ImageFormat)} aria-label="Format">
          <option value="png">PNG (bitmap)</option>
          <option value="svg">SVG (vector)</option>
          <option value="pdf">PDF (vector)</option>
        </select>
        <label htmlFor="wv-x-theme">Style</label>
        <select id="wv-x-theme" className="ts-input" value={palette} onChange={(e) => changePalette(e.target.value as ImageTheme)} aria-label="Style">
          {THEMES.map((t) => (
            <option key={t.id} value={t.id}>
              {t.label}
            </option>
          ))}
        </select>
        <label>Size</label>
        <span className="wv-radio-row" role="group" aria-label="Size presets">
          {SIZE_PRESETS.map((p) => {
            const z = presetSize(p.id, panes);
            const on = z.w === w && z.h === h;
            return (
              <button
                key={p.id}
                type="button"
                className={`ts-btn small${on ? " primary" : ""}`}
                title={`${p.hint} (${(z.w / 96).toFixed(2)} × ${(z.h / 96).toFixed(2)} in)`}
                aria-pressed={on}
                data-preset={p.id}
                onClick={() => {
                  setSizeTouched(true);
                  applyPreset(p.id);
                }}
              >
                {p.label}
              </button>
            );
          })}
        </span>
        <label htmlFor="wv-x-w">Width (px at 96/in)</label>
        <input
          id="wv-x-w"
          className="ts-input"
          value={width}
          onChange={(e) => {
            setSizeTouched(true);
            setWidth(e.target.value);
          }}
          aria-label="Width"
        />
        <label htmlFor="wv-x-h">Height (px at 96/in)</label>
        <input
          id="wv-x-h"
          className="ts-input"
          value={height}
          onChange={(e) => {
            setSizeTouched(true);
            setHeight(e.target.value);
          }}
          aria-label="Height"
        />
        {format === "png" && (
          <>
            <label htmlFor="wv-x-dpi">Resolution (DPI)</label>
            <span className="wv-radio-row">
              <input id="wv-x-dpi" className="ts-input" style={{ width: 70 }} value={dpi} onChange={(e) => setDpi(e.target.value)} aria-label="DPI" list="wv-x-dpis" />
              <datalist id="wv-x-dpis">
                {DPIS.map((v) => (
                  <option key={v} value={v} />
                ))}
              </datalist>
              {DPIS.map((v) => (
                <button key={v} type="button" className={`ts-btn small${d === v ? " primary" : ""}`} onClick={() => setDpi(String(v))}>
                  {v}
                </button>
              ))}
            </span>
          </>
        )}
        <label />
        <label className="wv-check">
          <input type="checkbox" checked={cursors} onChange={(e) => setCursors(e.target.checked)} />
          Include cursors
        </label>
        <label />
        <span className="wv-dialog-hint" data-testid="export-size">
          {valid ? exportSizeNote(format, w, h, d) : "Size out of range"}
        </span>
      </div>
    </Dialog>
  );
}
