/**
 * Settings › Waveforms: plot style, colours, line widths, the cursor
 * readout, what to plot after a run, expression options (radians,
 * plot.defs) and live updates, as label + control rows.
 * `WaveformSettingsPane` is a page of the app's Settings dialog;
 * `openWaveSettingsDialog` shows it on its own.
 */
import { useStore } from "../util/store";
import { Dialog, openModal } from "../ui/modal";
import type { WaveformController } from "./controller";
import { DEFAULT_PREFS, PLOT_THEMES, plotDefs, resetWavePrefs, updateWavePrefs, wavePrefs, type AutoPlot, type PaletteId, type PlotBackground, type PlotThemeId } from "./prefs";
import * as S from "./state";
import { LineChart } from "lucide-react";
import { registerSettingsPane } from "../settings/panes";
import { PrefGroup, PrefRow, PrefSelect, PrefSwitch } from "../settings/prefs";

/** Give every trace of a document palette colours in order, dropping custom colours. */
export function resetTraceColors(doc: WaveformController): void {
  let k = 0;
  const st: S.ViewState = { ...doc.state, panes: doc.state.panes.map((p) => ({ ...p, traces: p.traces.map((t) => ({ ...t, color: k++ % 10, rgb: undefined })) })) };
  doc.commit(st);
}

function Slider({ id, min, max, step, value, onChange, text }: { id: string; min: number; max: number; step: number; value: number; onChange: (v: number) => void; text: string }) {
  return (
    <span className="wv-range">
      <input id={id} type="range" min={min} max={max} step={step} value={value} onChange={(e) => onChange(Number(e.target.value))} />
      <span>{text}</span>
    </span>
  );
}

export function WaveformSettingsPane({ doc }: { doc?: WaveformController | null }) {
  const p = useStore(wavePrefs);
  // plotDefs() caches on the text, so this re-parses only when it changes.
  const defs = plotDefs();
  const own = p.plotTheme === "app";
  return (
    <div className="wv-settings">
      <PrefGroup title="Plot">
        <PrefRow label="Plot style">
          <PrefSelect<PlotThemeId> label="Plot style" value={p.plotTheme} options={PLOT_THEMES.map((t) => ({ value: t.id, label: t.label }))} onChange={(v) => updateWavePrefs({ plotTheme: v })} />
        </PrefRow>
        <PrefRow label="Background" tip="TurboSpice style only">
          <span className={own ? undefined : "wv-off"}>
            <PrefSelect<PlotBackground>
              label="Plot background"
              value={p.background}
              options={[
                { value: "theme", label: "Follow theme" },
                { value: "white", label: "White" },
                { value: "dark", label: "Dark" },
              ]}
              onChange={(v) => updateWavePrefs({ background: v })}
            />
          </span>
        </PrefRow>
        <PrefRow label="Trace colours" tip="TurboSpice style only">
          <span className={own ? undefined : "wv-off"}>
            <PrefSelect<PaletteId>
              label="Trace palette"
              value={p.palette}
              options={[
                { value: "theme", label: "TurboSpice" },
                { value: "classic", label: "Classic" },
                { value: "colorblind", label: "Colour-blind safe" },
              ]}
              onChange={(v) => updateWavePrefs({ palette: v })}
            />
          </span>
          <button className="ts-btn small" disabled={!doc} onClick={() => doc && resetTraceColors(doc)} title="Recolour the open plot's traces in palette order">
            Reset
          </button>
        </PrefRow>
        <PrefRow label="Trace width">
          <Slider id="wv-tw" min={0.75} max={4} step={0.25} value={p.traceWidth} onChange={(v) => updateWavePrefs({ traceWidth: v })} text={`${p.traceWidth.toFixed(2)} px`} />
        </PrefRow>
        <PrefRow label="Cursor width">
          <Slider id="wv-cw" min={0.5} max={3} step={0.25} value={p.cursorWidth} onChange={(v) => updateWavePrefs({ cursorWidth: v })} text={`${p.cursorWidth.toFixed(2)} px`} />
        </PrefRow>
        <PrefRow label="Grid contrast">
          <Slider id="wv-gc" min={0} max={1} step={0.05} value={p.gridContrast} onChange={(v) => updateWavePrefs({ gridContrast: v })} text={`${Math.round(p.gridContrast * 100)}%`} />
        </PrefRow>
      </PrefGroup>
      <PrefGroup title="Behaviour">
        <PrefRow label="After a run" tip="When the results have no saved .plt">
          <PrefSelect<AutoPlot>
            label="After a run"
            value={p.autoPlot}
            options={[
              { value: "none", label: "Open an empty plot" },
              { value: "labelled", label: "Auto-plot labelled nets" },
            ]}
            onChange={(v) => updateWavePrefs({ autoPlot: v })}
          />
        </PrefRow>
        <PrefRow label="Cursor readout">
          <PrefSelect<"right" | "float">
            label="Cursor readout"
            value={p.readoutDock}
            options={[
              { value: "right", label: "Docked at right" },
              { value: "float", label: "Floating" },
            ]}
            onChange={(v) => updateWavePrefs({ readoutDock: v })}
          />
        </PrefRow>
        <PrefRow label="Angles in expressions">
          <PrefSelect<"rad" | "deg">
            label="Angles in expressions"
            value={p.radians ? "rad" : "deg"}
            options={[
              { value: "rad", label: "Radians" },
              { value: "deg", label: "Degrees" },
            ]}
            onChange={(v) => updateWavePrefs({ radians: v === "rad" })}
          />
        </PrefRow>
        <PrefSwitch label="Update plots while simulating" checked={p.marching} onChange={(v) => updateWavePrefs({ marching: v })} />
      </PrefGroup>
      <PrefGroup title="Plot definitions (plot.defs)" tip="Functions and constants for trace expressions, one per line">
        <textarea
          className="ts-input wv-defs"
          rows={4}
          spellCheck={false}
          value={p.plotDefs}
          placeholder={".func gain(a,b) = db(a/b)\n.param vref = 1.25"}
          aria-label="Plot definitions"
          onChange={(e) => updateWavePrefs({ plotDefs: e.target.value })}
        />
        {defs.errors.length > 0 && (
          <div className="wv-expr-error" role="alert">
            {defs.errors.join("\n")}
          </div>
        )}
      </PrefGroup>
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
  keywords: "waveform plot style ltspice publication trace width cursor grid background palette radians degrees readout dock auto-plot labelled nets marching live plot.defs",
  searchText: [
    "Plot style",
    "TurboSpice",
    "LTspice",
    "Publication",
    "Background",
    "Trace colours",
    "Trace width",
    "Cursor width",
    "Grid contrast",
    "After a run",
    "Auto-plot labelled nets",
    "Cursor readout",
    "Angles in expressions",
    "Update plots while simulating",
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
