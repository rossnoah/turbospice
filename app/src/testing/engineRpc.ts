/**
 * TEST-ONLY: run engine calls through the real Rust code (`tspice-app-rpc`,
 * built with cargo on first use) from vitest.
 */
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const appRoot = join(dirname(fileURLToPath(import.meta.url)), "../..");
const bin = join(appRoot, "src-tauri/target/debug/tspice-app-rpc");
const cargo = existsSync(join(homedir(), ".cargo/bin/cargo")) ? join(homedir(), ".cargo/bin/cargo") : "cargo";

let built: boolean | null = null;

/** Build the helper (once per test process). False when cargo isn't available. */
export function engineAvailable(): boolean {
  if (built === null) {
    const b = spawnSync(cargo, ["build", "--quiet", "--manifest-path", join(appRoot, "src-tauri/Cargo.toml"), "-p", "tspice-app-core", "--bin", "tspice-app-rpc"], {
      stdio: "inherit",
    });
    built = b.status === 0 && existsSync(bin);
  }
  return built;
}

/** Run engine calls in one helper process. Throws on an engine error. */
export function rpc(calls: [string, unknown][]): unknown[] {
  const input = calls.map(([cmd, args], id) => JSON.stringify({ id, cmd, args })).join("\n") + "\n";
  const r = spawnSync(bin, [], { input, maxBuffer: 1 << 30, encoding: "utf8" });
  if (r.status !== 0) throw new Error(`tspice-app-rpc failed: ${r.stderr}`);
  return r.stdout
    .split("\n")
    .filter(Boolean)
    .map((l) => JSON.parse(l) as { id: number; ok?: unknown; err?: string })
    // Requests run concurrently in the helper; replies come back in any order.
    .sort((a, b) => a.id - b.id)
    .map((m) => {
      if (m.err !== undefined) throw new Error(m.err);
      return m.ok;
    });
}
