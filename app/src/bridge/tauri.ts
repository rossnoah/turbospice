import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import type { DefaultPaths, EngineBridge, SimResultHandle } from "./types";
import { decodeWaveBin } from "./wavebin";

/** Bridge backed by Tauri commands in `app/src-tauri/src/lib.rs`. */
export const tauriBridge: EngineBridge = {
  kind: "tauri",
  async readFile(path) {
    const buf = await invoke<ArrayBuffer>("read_file", { path });
    return new Uint8Array(buf);
  },
  async writeFile(path, data) {
    await invoke("write_file", { path, data: Array.from(data) });
  },
  fileExists: (path) => invoke<boolean>("file_exists", { path }),
  defaultPaths: () => invoke<DefaultPaths>("default_paths"),
  async openDialog(opts) {
    const r = await open({
      title: opts.title,
      filters: opts.filters,
      defaultPath: opts.defaultPath,
      multiple: opts.multiple ?? false,
      directory: false,
    });
    if (r === null) return null;
    return Array.isArray(r) ? r : [r];
  },
  async saveDialog(opts) {
    return (await save({ title: opts.title, filters: opts.filters, defaultPath: opts.defaultPath })) ?? null;
  },
  async resolveSymbol(name, schematicDir, searchPaths) {
    const r = await invoke<{ path: string } | null>("symbol_resolve", {
      name,
      schematicDir,
      searchPaths,
    });
    return r?.path ?? null;
  },
  async openWaveform(path) {
    const buf = await invoke<ArrayBuffer>("wave_open", { path });
    return decodeWaveBin(buf, path);
  },
  runSimulation: (path, sim) =>
    invoke<SimResultHandle>("run_simulation", { path, command: sim.command, args: sim.args }),
  stopSimulation: () => invoke<boolean>("stop_simulation"),
};
