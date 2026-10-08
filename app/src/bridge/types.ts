/**
 * The engine bridge: the only way UI code talks to the outside world (files,
 * dialogs, symbol library, simulator, waveform data).
 *
 * Two implementations exist:
 * - `tauri.ts`: Tauri commands in `app/src-tauri` (desktop app);
 * - `dev.ts`: HTTP endpoints served by the Vite dev server (`dev-server/`),
 *   so the UI can run and be tested in a plain browser.
 *
 * Both reach the same Rust engine code (`app/src-tauri/core`): Tauri through
 * the `engine` command, the dev server through the `tspice-app-rpc` helper.
 *
 * When `tspice-session` lands, the Tauri implementation switches from these
 * file-level commands to session operations without the UI changing.
 */
import type { WaveDataset } from "../model/wave";
import type { LiveChunk } from "../waveform/live";

export interface FileFilter {
  name: string;
  extensions: string[];
}

export interface OpenDialogOptions {
  title?: string;
  filters?: FileFilter[];
  defaultPath?: string;
  multiple?: boolean;
  /** Choose folders instead of files. */
  directory?: boolean;
}

export interface SaveDialogOptions {
  title?: string;
  filters?: FileFilter[];
  defaultPath?: string;
}

export interface SimulatorConfig {
  /** Executable to run, e.g. `/path/to/re/scripts/ltspice-run`. */
  command: string;
  /** Extra arguments placed before the input path. */
  args: string[];
}

/** Handle to a finished simulation's results. */
export interface SimResultHandle {
  ok: boolean;
  exitCode: number | null;
  stdout: string;
  stderr: string;
  rawPath: string | null;
  opRawPath: string | null;
  logPath: string | null;
  log: string | null;
  elapsedMs: number;
  /** Other results the run wrote, e.g. `.fra` Bode data (`<stem>.fra_1.raw`). */
  extraRawPaths?: string[];
}

export interface ExternalRunOptions {
  /** Put the outputs in this folder instead of next to the input (our own results stay). */
  outDir?: string | null;
}

export interface DefaultPaths {
  home: string | null;
  /** Detected LTspice library roots (folders holding `sym/` and `cmp/`). */
  lib_roots: string[];
  platform: string;
  /** Dev machines only: local LTspice oracle wrapper to use as the simulator. */
  dev_simulator: string | null;
}

export interface EngineBridge {
  readonly kind: "tauri" | "dev";
  readFile(path: string): Promise<Uint8Array>;
  writeFile(path: string, data: Uint8Array): Promise<void>;
  fileExists(path: string): Promise<boolean>;
  /** Create a folder and any missing parents; no error if it already exists. */
  makeDir(path: string): Promise<void>;
  /**
   * Delete the simulation results next to a schematic or netlist
   * (`<stem>.raw` and `<stem>.op.raw`; nothing else). Returns the files removed.
   */
  deleteSimOutputs(sourcePath: string): Promise<string[]>;
  defaultPaths(): Promise<DefaultPaths>;
  openDialog(opts: OpenDialogOptions): Promise<string[] | null>;
  saveDialog(opts: SaveDialogOptions): Promise<string | null>;
  /**
   * Engine call (schematics, symbols, netlists, plot settings), dispatched by
   * `tspice_app_core::call` in Rust. Use the typed wrappers in `engine.ts`.
   */
  engine<T>(cmd: string, args: Record<string, unknown>): Promise<T>;
  /**
   * Points a running simulation of `path` has streamed to its results store
   * beyond `have` (points held per run). Desktop only.
   */
  liveWaveform?(path: string, have: number[]): Promise<LiveChunk>;
  /** Open a `.raw` file as a dataset (binary transfer). */
  openWaveform(path: string): Promise<WaveDataset>;
  /** Run the simulation for a schematic or netlist on disk. */
  runSimulation(path: string, sim: SimulatorConfig, opts?: ExternalRunOptions): Promise<SimResultHandle>;
  stopSimulation(): Promise<boolean>;
}
