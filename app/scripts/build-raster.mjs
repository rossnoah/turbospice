#!/usr/bin/env node
/**
 * Build `raster.wasm` (crates/tspice-raster: SVG → PNG with resvg, SVG → PDF with svg2pdf) for
 * `wasm32-unknown-unknown`, profile `raster-wasm`. The app loads it on the
 * first PNG or PDF export (src/raster/raster.ts); build/raster.ts serves and emits it.
 */
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";

const repo = join(dirname(new URL(import.meta.url).pathname), "../..");
const TARGET = "wasm32-unknown-unknown";

function bin(name) {
  const home = join(homedir(), ".cargo/bin", name);
  return existsSync(home) ? home : name;
}

const installed = spawnSync(bin("rustup"), ["target", "list", "--installed"], { encoding: "utf8" });
if (installed.status === 0 && !installed.stdout.split("\n").includes(TARGET)) {
  const add = spawnSync(bin("rustup"), ["target", "add", TARGET], { stdio: "inherit" });
  if (add.status !== 0) process.exit(add.status ?? 1);
}

const r = spawnSync(bin("cargo"), ["build", "--manifest-path", join(repo, "Cargo.toml"), "-p", "tspice-raster", "--lib", "--target", TARGET, "--profile", "raster-wasm"], {
  stdio: "inherit",
});
process.exit(r.status ?? 1);
