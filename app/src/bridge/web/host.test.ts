/**
 * The wasm engine over the in-memory file system, in Node. Skipped until the
 * engine is built (`pnpm build:wasm`).
 */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { buildLibraryPack, WASM_PATH } from "../../../build/webEngine";
import { EngineHost } from "./host";
import { HOME, LIBRARY_DIR, loadPack, lookup, newRoot, readFile, takeDirty, writeFile } from "./vfs";

const repo = join(__dirname, "../../../..");
const enc = new TextEncoder();

async function engine() {
  const root = newRoot();
  const pack = buildLibraryPack();
  loadPack(root, LIBRARY_DIR, pack.buffer.slice(pack.byteOffset, pack.byteOffset + pack.byteLength) as ArrayBuffer);
  const module = await WebAssembly.compile(readFileSync(WASM_PATH));
  return { root, host: await EngineHost.create(module, root) };
}

const RC = `* rc
V1 in 0 PULSE(0 1 0 1n 1n 1m 2m)
R1 in out 1k
C1 out 0 1u
.tran 5m
.options plotwinsize=0
.end
`;

describe.skipIf(!existsSync(WASM_PATH))("wasm engine", () => {
  it("simulates a netlist and opens its waveform", async () => {
    const { root, host } = await engine();
    writeFile(root, `${HOME}/rc.cir`, enc.encode(RC));
    takeDirty();
    const r = await host.call("sim_run", { path: `${HOME}/rc.cir` });
    expect(r.ok, JSON.stringify(r)).toBe(true);
    const res = (r as { json: { ok: boolean; rawPath: string; points: number } }).json;
    expect(res.ok).toBe(true);
    expect(res.rawPath).toBe(`${HOME}/rc.raw`);
    expect(res.points).toBeGreaterThan(10);
    // The engine's writes are tracked (for persistence and simulation workers).
    expect(takeDirty().size).toBeGreaterThan(0);
    const w = await host.call("wave_open", { path: res.rawPath });
    expect(w.ok && "binary" in w && new TextDecoder().decode(w.binary.slice(0, 4))).toBe("TSWV");
  });

  it("netlists and simulates a schematic using the bundled library", async () => {
    const { root, host } = await engine();
    writeFile(root, `${HOME}/rc_lowpass_ac.asc`, readFileSync(join(repo, "examples/rc_lowpass_ac.asc")));
    const r = await host.call("sim_run", { path: `${HOME}/rc_lowpass_ac.asc` });
    const res = (r as { json: { ok: boolean; error: string | null; log: string } }).json;
    expect(res?.ok, JSON.stringify(r)).toBe(true);
    expect(lookup(root, `${HOME}/rc_lowpass_ac.net`)).not.toBeNull();
    expect(new TextDecoder().decode(readFile(root, `${HOME}/rc_lowpass_ac.net`))).toMatch(/\.ac/i);
  });

  it("indexes the bundled symbols", async () => {
    const { host } = await engine();
    const r = await host.call("symbol_index", { lib: {} });
    expect(r.ok, JSON.stringify(r)).toBe(true);
    expect((r as { json: { entries: unknown[] } }).json.entries.length).toBeGreaterThan(50);
  });

  it("stops a running simulation through the control hooks", async () => {
    const { root, host } = await engine();
    writeFile(root, `${HOME}/long.cir`, enc.encode(RC.replace(".tran 5m", ".tran 1u 10 0 1u")));
    let reports = 0;
    host.hooks = {
      progress: () => void reports++,
      control: () => [reports > 50, false],
      sleep: () => undefined,
    };
    const r = await host.call("sim_run", { path: `${HOME}/long.cir` });
    const res = (r as { json: { status: string; stoppedAt: number | null } }).json;
    expect(res.status, JSON.stringify(r)).toMatch(/cancel|stop/i);
    expect(res.stoppedAt).toBeLessThan(10);
  });
});
