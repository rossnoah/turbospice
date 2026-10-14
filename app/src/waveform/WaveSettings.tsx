/**
 * Settings › Waveforms: plot style, colors, line widths, the cursor
 * readout, what to plot after a run, expression options (radians,
 * plot.defs) and live updates, as label + control rows.
 * `WaveformSettingsPane` is a page of the app's Settings dialog;
 * `openWaveSettingsDialog` shows it on its own.
 */
import { updateSimSettings } from "../app/simSettings";
import { useStore } from "../util/store";
import { Dialog, openModal } from "../ui/modal";
import type { WaveformController } from "./controller";
import { DEFAULT_PREFS, PLOT_THEMES, plotDefs, resetWavePrefs, updateWavePrefs, wavePrefs, type AutoPlot, type PaletteId, type PlotBackground, type PlotThemeId } from "./prefs";
import * as S from "./state";
import { LineChart } from "lucide-react";
import { registerSettingsPane } from "../settings/panes";
import { modOf, optionLabel, PrefChecks, PrefGroup, PrefRow, PrefSelect, type PrefOption } from "../settings/prefs";

/** Give every trace of a document palette colours in order, dropping custom colours. */
export function resetTraceColors(doc: WaveformController): void {
  let k = 0;
  const st: S.ViewState = { ...doc.state, panes: doc.state.panes.map((p) => ({ ...p, traces: p.traces.map((t) => ({ ...t, color: k++ % 10, rgb: undefined })) })) };
  doc.commit(st);
}

function Slider({ id, label, min, max, step, value, onChange, text }: { id: string; label: string; min: number; max: number; step: number; value: number; onChange: (v: number) => void; text: string }) {
  return (
    <span className="wv-range">
      <input id={id} type="range" aria-label={label} min={min} max={max} step={step} value={value} onChange={(e) => onChange(Number(e.target.value))} />
      <span>{text}</span>
    </span>
  );
}

const STYLES: PrefOption<PlotThemeId>[] = PLOT_THEMES.map((t) => ({ value: t.id, label: t.label }));
const BACKGROUNDS: PrefOption<PlotBackground>[] = [
  { value: "theme", label: "Follow theme" },
  { value: "white", label: "White" },
  { value: "dark", label: "Dark" },
];
const PALETTES: PrefOption<PaletteId>[] = [
  { value: "theme", label: "TurboSpice" },
  { value: "classic", label: "Classic" },
  { value: "colorblind", label: "Color-blind safe" },
];
const AUTO_PLOT: PrefOption<AutoPlot>[] = [
  { value: "none", label: "Open an empty plot" },
  { value: "labelled", label: "Auto-plot labelled nets" },
];
const DOCKS: PrefOption<"right" | "float">[] = [
  { value: "right", label: "Docked right of plot" },
  { value: "float", label: "Floating" },
];
const ANGLES: PrefOption<"rad" | "deg">[] = [
  { value: "rad", label: "Radians" },
  { value: "deg", label: "Degrees" },
];

export function WaveformSettingsPane(_props: { doc?: WaveformController | null }) {
  const p = useStore(wavePrefs);
  const d = DEFAULT_PREFS;
  const m = modOf(p, d, updateWavePrefs);
  // plotDefs() caches on the text, so this re-parses only when it changes.
  const defs = plotDefs();
  const own = p.plotTheme === "app";
  const px = (v: number) => `${v.toFixed(2)} px`;
  return (
    <div className="pf wv-settings">
      <PrefGroup title="Plot">
        <PrefRow label="Plot style" keywords="classic ltspice publication" mod={m("plotTheme", optionLabel(STYLES, d.plotTheme))}>
          <PrefSelect<PlotThemeId> label="Plot style" value={p.plotTheme} options={STYLES} onChange={(v) => updateWavePrefs({ plotTheme: v })} />
        </PrefRow>
        <PrefRow label="Background" tip="TurboSpice style only" keywords="plot background" mod={m("background", optionLabel(BACKGROUNDS, d.background))}>
          <PrefSelect<PlotBackground> label="Plot background" className={own ? undefined : "wv-off"} value={p.background} options={BACKGROUNDS} onChange={(v) => updateWavePrefs({ background: v })} />
        </PrefRow>
        <PrefRow label="Trace colors" tip="TurboSpice style only" keywords="palette colour" mod={m("palette", optionLabel(PALETTES, d.palette))}>
          <PrefSelect<PaletteId> label="Trace palette" className={own ? undefined : "wv-off"} value={p.palette} options={PALETTES} onChange={(v) => updateWavePrefs({ palette: v })} />
        </PrefRow>
        <PrefRow label="Trace width" mod={m("traceWidth", px(d.traceWidth))}>
          <Slider id="wv-tw" label="Trace width" min={0.75} max={4} step={0.25} value={p.traceWidth} onChange={(v) => updateWavePrefs({ traceWidth: v })} text={px(p.traceWidth)} />
        </PrefRow>
        <PrefRow label="Cursor width" mod={m("cursorWidth", px(d.cursorWidth))}>
          <Slider id="wv-cw" label="Cursor width" min={0.5} max={3} step={0.25} value={p.cursorWidth} onChange={(v) => updateWavePrefs({ cursorWidth: v })} text={px(p.cursorWidth)} />
        </PrefRow>
        <PrefRow label="Grid contrast" mod={m("gridContrast", `${Math.round(d.gridContrast * 100)}%`)}>
          <Slider id="wv-gc" label="Grid contrast" min={0} max={1} step={0.05} value={p.gridContrast} onChange={(v) => updateWavePrefs({ gridContrast: v })} text={`${Math.round(p.gridContrast * 100)}%`} />
        </PrefRow>
      </PrefGroup>
      <PrefGroup title="Behavior">
        <PrefRow label="After a run" tip="When the results have no saved .plt" keywords="auto-plot labelled nets" mod={m("autoPlot", optionLabel(AUTO_PLOT, d.autoPlot))}>
          <PrefSelect<AutoPlot> label="After a run" value={p.autoPlot} options={AUTO_PLOT} onChange={(v) => updateWavePrefs({ autoPlot: v })} />
        </PrefRow>
        <PrefRow label="Cursor readout" keywords="dock" mod={m("readoutDock", optionLabel(DOCKS, d.readoutDock))}>
          <PrefSelect<"right" | "float"> label="Cursor readout" value={p.readoutDock} options={DOCKS} onChange={(v) => updateWavePrefs({ readoutDock: v })} />
        </PrefRow>
        <PrefRow label="Angles in expressions" keywords="radians degrees" mod={m("radians", d.radians ? "Radians" : "Degrees")}>
          <PrefSelect<"rad" | "deg"> label="Angles in expressions" value={p.radians ? "rad" : "deg"} options={ANGLES} onChange={(v) => updateWavePrefs({ radians: v === "rad" })} />
        </PrefRow>
        <PrefChecks
          items={[
            {
              label: "Update plots while simulating",
              keywords: "marching live waveforms",
              checked: p.marching,
              onChange: (v) => {
                updateWavePrefs({ marching: v });
                updateSimSettings({ marching: v });
              },
              mod: {
                changed: p.marching !== d.marching,
                reset: () => {
                  updateWavePrefs({ marching: d.marching });
                  updateSimSettings({ marching: d.marching });
                },
              },
            },
          ]}
        />
      </PrefGroup>
      <PrefGroup title="Expressions">
        <PrefRow label="Plot definitions" tip="Functions and constants for trace expressions, one per line" keywords="plot.defs func param" mod={m("plotDefs", "empty")}>
          <span className="wv-defs-wrap">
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
              <span className="wv-expr-error" role="alert">
                {defs.errors.join("\n")}
              </span>
            )}
          </span>
        </PrefRow>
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
  keywords: "waveform plot style classic ltspice publication trace width cursor grid background palette radians degrees readout dock auto-plot labelled nets marching live plot.defs",
  searchText: [
    "Plot style",
    "TurboSpice",
    "Classic",
    "Publication",
    "Background",
    "Trace colors",
    "Trace width",
    "Cursor width",
    "Grid contrast",
    "After a run",
    "Auto-plot labelled nets",
    "Cursor readout",
    "Angles in expressions",
    "Update plots while simulating",
    "Plot definitions",
    "plot.defs",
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
