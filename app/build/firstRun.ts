/**
 * The first-run example, ready to draw (`virtual:tspice-first-run`): its
 * parsed schematic and its symbols, resolved at build time by the same wasm
 * engine and library the page uses. A first visit draws the circuit from this
 * at once, while the engine itself is still downloading. `null` when the
 * engine isn't built (or outside the browser build).
 */
import { existsSync, readFileSync } from "node:fs";
import { basename } from "node:path";
import { EngineHost } from "../src/bridge/web/host";
import { LIBRARY_DIR, loadPack, newRoot } from "../src/bridge/web/vfs";
import { buildLibraryPack, WASM_PATH } from "./webEngine";

/** The library arguments a first visit uses (default settings: no search paths, no LTspice library). */
const LIB = { searchPaths: [] as string[], libRoot: null };

export async function firstRunSnapshot(ascPath: string): Promise<unknown> {
  if (!existsSync(WASM_PATH)) return null;
  const root = newRoot();
  const pack = buildLibraryPack();
  loadPack(root, LIBRARY_DIR, pack.buffer.slice(pack.byteOffset, pack.byteOffset + pack.byteLength) as ArrayBuffer);
  const host = await EngineHost.create(await WebAssembly.compile(readFileSync(WASM_PATH)), root);
  const text = readFileSync(ascPath, "utf8");
  const sch = await host.call("schematic_parse", { text });
  const names = [...new Set([...text.matchAll(/^SYMBOL\s+(\S+)/gm)].map((m) => m[1]))];
  const symbols = await host.call("symbols_load", { names, schematicDir: null, ...LIB });
  if (!sch.ok || !("json" in sch) || !symbols.ok || !("json" in symbols)) {
    throw new Error(`first-run snapshot of ${ascPath}: ${!sch.ok ? sch.error : !symbols.ok ? symbols.error : "unexpected reply"}`);
  }
  return { file: basename(ascPath), text, lib: LIB, schematic: sch.json, symbols: symbols.json };
}
