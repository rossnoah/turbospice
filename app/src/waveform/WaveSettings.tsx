/**
 * Settings › Waveforms: trace and cursor width, grid contrast, plot
 * background, palette, Reset Colours, expression options (radians,
 * plot.defs), the cursor readout placement and marching updates.
 * `WaveformSettingsPane` can be embedded in the app's Settings dialog;
 * `openWaveSettingsDialog` shows it on its own.
 */
import { useStore } from "../util/store";
import { Dialog, openModal } from "../ui/modal";
import type { WaveformController } from "./controller";
import { DEFAULT_PREFS, PLOT_THEMES, plotColors, plotDefs, resetWavePrefs, updateWavePrefs, wavePrefs, type PaletteId, type PlotBackground } from "./prefs";
import * as S from "./state";
import { LineChart } from "lucide-react";
import { registerSettingsPane } from "../settings/panes";

/** Give every trace of a document palette colours in order, dropping custom colours. */
export function resetTraceColors(doc: WaveformController): void {
  let k = 0;
  const st: S.ViewState = { ...doc.state, panes: doc.state.panes.map((p) => ({ ...p, traces: p.traces.map((t) => ({ ...t, color: k++ % 10, rgb: undefined })) })) };
  doc.commit(st);
}

export function WaveformSettingsPane({ doc }: { doc?: WaveformController | null }) {
  const p = useStore(wavePrefs);
  // plotDefs() caches on the text, so this re-parses only when it changes.
  const defs = plotDefs();
  const C = plotColors();
  return (
    <div className="wv-settings">
      <fieldset className="wv-fieldset">
        <legend>Plot style</legend>
        <div className="wv-radio-row" role="radiogroup" aria-label="Plot style">
          {PLOT_THEMES.map((t) => (
            <label key={t.id} className="wv-radio" title={t.hint}>
              <input type="radio" name="wv-theme" checked={p.plotTheme === t.id} onChange={() => updateWavePrefs({ plotTheme: t.id })} />
              {t.label}
            </label>
          ))}
        </div>
        <p className="wv-dialog-hint">{PLOT_THEMES.find((t) => t.id === p.plotTheme)?.hint}. Background, palette and grid contrast below apply to the TurboSpice style.</p>
      </fieldset>
      <fieldset className="wv-fieldset">
        <legend>Lines</legend>
        <div className="wv-axis-grid two">
          <label htmlFor="wv-tw">Trace width</label>
          <span className="wv-range">
            <input id="wv-tw" type="range" min={0.75} max={4} step={0.25} value={p.traceWidth} onChange={(e) => updateWavePrefs({ traceWidth: Number(e.target.value) })} />
            <span>{p.traceWidth.toFixed(2)} px</span>
          </span>
          <label htmlFor="wv-cw">Cursor width</label>
          <span className="wv-range">
            <input id="wv-cw" type="range" min={0.5} max={3} step={0.25} value={p.cursorWidth} onChange={(e) => updateWavePrefs({ cursorWidth: Number(e.target.value) })} />
            <span>{p.cursorWidth.toFixed(2)} px</span>
          </span>
          <label htmlFor="wv-gc">Grid contrast</label>
          <span className="wv-range">
            <input id="wv-gc" type="range" min={0} max={1} step={0.05} value={p.gridContrast} onChange={(e) => updateWavePrefs({ gridContrast: Number(e.target.value) })} />
            <span>{Math.round(p.gridContrast * 100)}%</span>
          </span>
        </div>
      </fieldset>
      <fieldset className="wv-fieldset">
        <legend>Colours</legend>
        <div className="wv-axis-grid two">
          <label>Plot background</label>
          <span className="wv-radio-row" role="radiogroup" aria-label="Plot background">
            {(
              [
                ["theme", "Follow theme"],
                ["dark", "Dark"],
                ["white", "White"],
              ] as [PlotBackground, string][]
            ).map(([id, label]) => (
              <label key={id} className="wv-radio">
                <input type="radio" name="wv-bg" checked={p.background === id} onChange={() => updateWavePrefs({ background: id })} />
                {label}
              </label>
            ))}
          </span>
          <label htmlFor="wv-pal">Trace palette</label>
          <select id="wv-pal" className="ts-input" value={p.palette} onChange={(e) => updateWavePrefs({ palette: e.target.value as PaletteId })}>
            <option value="theme">Theme</option>
            <option value="classic">Classic (bright on dark)</option>
            <option value="colorblind">Colour-blind safe</option>
          </select>
          <span />
          <span className="wv-palette-preview" aria-hidden>
            {Array.from({ length: 10 }, (_, i) => (
              <span key={i} style={{ background: C.trace(i) }} />
            ))}
          </span>
          <span />
          <span>
            <button className="ts-btn small" disabled={!doc} onClick={() => doc && resetTraceColors(doc)} title="Give the open plot's traces palette colours in order">
              Reset Trace Colours
            </button>
          </span>
        </div>
      </fieldset>
      <fieldset className="wv-fieldset">
        <legend>Behaviour</legend>
        <label className="wv-check">
          <input type="checkbox" checked={p.radians} onChange={(e) => updateWavePrefs({ radians: e.target.checked })} />
          Radians in trace expressions (else degrees)
        </label>
        <label className="wv-check">
          <input type="checkbox" checked={p.readoutDock === "right"} onChange={(e) => updateWavePrefs({ readoutDock: e.target.checked ? "right" : "float" })} />
          Dock the cursor readout at the right edge (never over the data)
        </label>
        <label className="wv-check">
          <input type="checkbox" checked={p.autoPlot === "labelled"} onChange={(e) => updateWavePrefs({ autoPlot: e.target.checked ? "labelled" : "none" })} />
          After a run with no .plt, plot the nets you labelled (else open an empty plot, as LTspice does)
        </label>
        <label className="wv-check">
          <input type="checkbox" checked={p.marching} onChange={(e) => updateWavePrefs({ marching: e.target.checked })} />
          Update plots while a simulation runs (marching waveforms)
        </label>
      </fieldset>
      <fieldset className="wv-fieldset">
        <legend>Plot definitions (plot.defs)</legend>
        <p className="wv-dialog-hint">
          Your own functions and constants for trace expressions, one per line: <code>.func gain(a,b) = db(a/b)</code> or <code>.param vref = 1.25</code>.
        </p>
        <textarea className="ts-input wv-defs" rows={5} spellCheck={false} value={p.plotDefs} aria-label="Plot definitions" onChange={(e) => updateWavePrefs({ plotDefs: e.target.value })} />
        {defs.errors.length > 0 && (
          <div className="wv-expr-error" role="alert">
            {defs.errors.join("\n")}
          </div>
        )}
      </fieldset>
    </div>
  );
}

/** The focused plot, for "Reset Trace Colours" in Settings › Waveforms (set by `waveCommands`). */
let activePlot: () => WaveformController | null = () => null;
export function setWaveSettingsTarget(get: () => WaveformController | null): void {
  activePlot = get;
}

registerSettingsPane({
  id: "waveforms",
  title: "Waveforms",
  icon: LineChart,
  order: 50,
  keywords: "waveform plot style ltspice publication trace width cursor grid background palette radians readout dock auto-plot labelled nets marching plot.defs",
  searchText: [
    "Plot style",
    "TurboSpice",
    "LTspice style",
    "Publication",
    "Trace width",
    "Cursor width",
    "Grid contrast",
    "Plot background",
    "Trace palette",
    "Reset Trace Colours",
    "Radians in trace expressions",
    "Dock the cursor readout",
    "Plot the nets you labelled",
    "Marching waveforms",
    "Plot definitions (plot.defs)",
  ],
  render: () => <WaveformSettingsPane doc={activePlot()} />,
  reset: () => resetWavePrefs(),
});

export function openWaveSettingsDialog(doc: WaveformController | null): Promise<void> {
  return openModal<void>((close) => (
    <Dialog
      title="Waveform Settings"
      width={540}
      onClose={close}
      footer={
        <>
          <button className="ts-btn" onClick={() => resetWavePrefs()} title={`Defaults: ${DEFAULT_PREFS.traceWidth}px traces, ${Math.round(DEFAULT_PREFS.gridContrast * 100)}% grid`}>
            Restore Defaults
          </button>
          <span className="wv-dialog-note" />
          <button
            className="ts-btn primary"
            onClick={() => {
              doc?.repaint.emit();
              close();
            }}
          >
            Done
          </button>
        </>
      }
    >
      <WaveformSettingsPane doc={doc} />
    </Dialog>
  ));
}
