#!/usr/bin/env node
// Build the `tspice` CLI and place it where Tauri's `bundle.externalBin`
// expects it: `src-tauri/binaries/tspice-<target-triple>[.exe]`.
//
//   node scripts/sidecar.mjs            release build (used by `tauri build`)
//   node scripts/sidecar.mjs --dev      debug build, skipped if a binary is already there
//
// The target triple comes from TAURI_ENV_TARGET_TRIPLE (set by the Tauri CLI
// for before*Command hooks, including cross builds such as
// `tauri build --target x86_64-apple-darwin`) or from `rustc -vV`.
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const dev = process.argv.includes("--dev");

const hostTriple = () =>
  execFileSync("rustc", ["-vV"], { encoding: "utf8" })
    .split("\n")
    .find((l) => l.startsWith("host:"))
    .slice(5)
    .trim();

const triple = process.env.TAURI_ENV_TARGET_TRIPLE || hostTriple();
const exe = triple.includes("windows") ? ".exe" : "";
const outDir = join(here, "../src-tauri/binaries");
const out = join(outDir, `tspice-${triple}${exe}`);

if (dev && existsSync(out)) process.exit(0);

const cross = triple !== hostTriple();
const args = ["build", "-p", "tspice-cli", "--bin", "tspice"];
if (!dev) args.push("--release");
if (cross) args.push("--target", triple);
console.log(`sidecar: cargo ${args.join(" ")}`);
execFileSync("cargo", args, { cwd: root, stdio: "inherit" });

const profile = dev ? "debug" : "release";
const built = join(root, "target", ...(cross ? [triple] : []), profile, `tspice${exe}`);
mkdirSync(outDir, { recursive: true });
copyFileSync(built, out);
console.log(`sidecar: ${out} (${(statSync(out).size / 1e6).toFixed(1)} MB)`);
