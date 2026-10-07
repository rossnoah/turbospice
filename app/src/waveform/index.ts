/** Waveform viewer module: public API used by the app shell. */
export { WaveformController } from "./controller";
export type { WaveMode, CursorReading } from "./controller";
export { WaveformView } from "./WaveformView";
export { waveCommands, waveToolbar } from "./commands";
export { openAddTraceDialog } from "./AddTraceDialog";
export { makeSyntheticDataset } from "./synthetic";
export { resolveTrace, resolveTraceChecked, traceError, fileVariables } from "./data";
export { ExprError, parseExpr, compileExpr } from "./expr";
