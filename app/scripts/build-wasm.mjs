#!/usr/bin/env node
/**
 * Build the engine for the browser build: `app/src-tauri/wasm` for
 * `wasm32-wasip1` (profile `wasm`). Bundled SQLite is C, so this needs the
 * WASI SDK's clang: set WASI_SDK_PATH, or unpack a release from
 * https://github.com/WebAssembly/wasi-sdk/releases into ~/.local or /opt.
 */
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";

const app = join(dirname(new URL(import.meta.url).pathname), "..");
const TARGET = "wasm32-wasip1";

function wasiSdk() {
  if (process.env.WASI_SDK_PATH) return process.env.WASI_SDK_PATH;
  for (const dir of [join(homedir(), ".local"), "/opt"]) {
    if (!existsSync(dir)) continue;
    const found = readdirSync(dir)
      .filter((n) => n.startsWith("wasi-sdk"))
      .sort()
      .reverse()
      .map((n) => join(dir, n))
      .find((p) => existsSync(join(p, "bin/clang")));
    if (found) return found;
  }
  return null;
}

function bin(name) {
  const home = join(homedir(), ".cargo/bin", name);
  return existsSync(home) ? home : name;
}

const sdk = wasiSdk();
if (!sdk) {
  console.error("build:wasm: the WASI SDK wasn't found. Set WASI_SDK_PATH or unpack it into ~/.local (https://github.com/WebAssembly/wasi-sdk/releases).");
  process.exit(1);
}

const installed = spawnSync(bin("rustup"), ["target", "list", "--installed"], { encoding: "utf8" });
if (installed.status === 0 && !installed.stdout.split("\n").includes(TARGET)) {
  const add = spawnSync(bin("rustup"), ["target", "add", TARGET], { stdio: "inherit" });
  if (add.status !== 0) process.exit(add.status ?? 1);
}

const r = spawnSync(
  bin("cargo"),
  ["build", "--manifest-path", join(app, "src-tauri/Cargo.toml"), "-p", "tspice-app-wasm", "--target", TARGET, "--profile", "wasm"],
  { stdio: "inherit", env: { ...process.env, WASI_SDK_PATH: sdk } },
);
process.exit(r.status ?? 1);
