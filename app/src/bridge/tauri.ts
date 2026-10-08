import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import type { DefaultPaths, EngineBridge, SimResultHandle } from "./types";
import { decodeLiveChunk } from "../waveform/live";
import { decodeWaveBin } from "./wavebin";

/** Bridge backed by Tauri commands in `app/src-tauri/src/lib.rs`. */
export const tauriBridge: EngineBridge = {
  kind: "tauri",
  async readFile(path) {
    const buf = await invoke<ArrayBuffer>("read_file", { path });
    return new Uint8Array(buf);
  },
  async writeFile(path, data) {
    // Raw body: binary IPC instead of a JSON array of numbers.
    await invoke("write_file", data, { headers: { "x-path": encodeURIComponent(path) } });
  },
  fileExists: (path) => invoke<boolean>("file_exists", { path }),
  makeDir: (path) => invoke<void>("make_dir", { path }),
  deleteSimOutputs: (path) => invoke<string[]>("delete_sim_outputs", { path }),
  defaultPaths: () => invoke<DefaultPaths>("default_paths"),
  async openDialog(opts) {
    const r = await open({
      title: opts.title,
      filters: opts.filters,
      defaultPath: opts.defaultPath,
      multiple: opts.multiple ?? false,
      directory: opts.directory ?? false,
    });
    if (r === null) return null;
    return Array.isArray(r) ? r : [r];
  },
  async saveDialog(opts) {
    return (await save({ title: opts.title, filters: opts.filters, defaultPath: opts.defaultPath })) ?? null;
  },
  engine: (cmd, args) => invoke("engine", { cmd, args }),
  async openWaveform(path) {
    const buf = await invoke<ArrayBuffer>("wave_open", { path });
    return decodeWaveBin(buf, path);
  },
  async liveWaveform(path, have) {
    return decodeLiveChunk(await invoke<ArrayBuffer>("wave_live", { path, have }));
  },
  runSimulation: (path, sim, opts) =>
    invoke<SimResultHandle>("run_simulation", { path, command: sim.command, args: sim.args, outDir: opts?.outDir ?? null }),
  stopSimulation: () => invoke<boolean>("stop_simulation"),
};
