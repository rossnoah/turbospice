/** Waveform viewer module: public API used by the app shell. */
export { WaveformController } from "./controller";
export type { WaveMode, CursorReading } from "./controller";
export { WaveformView } from "./WaveformView";
export { waveCommands, waveToolbar } from "./commands";
export { openAddTraceDialog } from "./AddTraceDialog";
export { makeSyntheticDataset } from "./synthetic";
export { resolveTrace, resolveTraceChecked, traceError, fileVariables, describeAnalysis } from "./data";
export { ExprError, parseExpr, compileExpr } from "./expr";
/** Plot images for export and printing (the platform print pipeline draws these). */
export { renderPlotImage, copyPlotImage } from "./exportImage";
export type { PlotImageOptions } from "./exportImage";
/** Settings › Waveforms page (embed in the app's Settings dialog). */
export { WaveformSettingsPane, openWaveSettingsDialog } from "./WaveSettings";
export { wavePrefs, updateWavePrefs } from "./prefs";
export { openFftDialog, runFft } from "./FftDialog";
