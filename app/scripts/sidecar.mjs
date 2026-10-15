#!/usr/bin/env node
// Build the `tspice` CLI and place it where Tauri's `bundle.externalBin`
// expects it: `src-tauri/binaries/tspice-<target-triple>[.exe]`.
//
//   node scripts/sidecar.mjs            release build (used by `tauri build`)
//   node scripts/sidecar.mjs --dev      debug build, skipped if a binary is already there
//
// The target triple comes from TAURI_ENV_TARGET_TRIPLE (set by the Tauri CLI
// for before*Command hooks, including cross builds such as
// `tauri build --target x86_64-apple-darwin`) or from `rustc -vV`. The
// universal macOS target builds both architectures and joins them with lipo.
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

const profile = dev ? "debug" : "release";

/** Build the CLI for `target` and return the path of the binary. */
function build(target) {
  const cross = target !== hostTriple();
  // Windows from macOS/Linux: cargo-xwin supplies the MSVC SDK and clang-cl
  // (`pnpm release` builds the Windows installer this way).
  const xwin = cross && target.endsWith("windows-msvc") && process.platform !== "win32";
  const args = [...(xwin ? ["xwin"] : []), "build", "-p", "tspice-cli", "--bin", "tspice"];
  if (!dev) args.push("--release");
  if (cross) args.push("--target", target);
  // Windows: link the C runtime in. Clients start `tspice.exe` on its own,
  // and a fresh Windows has no VCRUNTIME140.dll (Tauri links the app itself
  // its own way, so this stays on the sidecar's build).
  const env = { ...process.env };
  if (target.endsWith("windows-msvc")) {
    const key = `CARGO_TARGET_${target.toUpperCase().replace(/-/g, "_")}_RUSTFLAGS`;
    env[key] = [env[key], "-C target-feature=+crt-static"].filter(Boolean).join(" ");
  }
  console.log(`sidecar: cargo ${args.join(" ")}`);
  execFileSync("cargo", args, { cwd: root, stdio: "inherit", env });
  return join(root, "target", ...(cross ? [target] : []), profile, `tspice${exe}`);
}

mkdirSync(outDir, { recursive: true });
if (triple === "universal-apple-darwin") {
  // `tauri build --target universal-apple-darwin` builds each architecture
  // (each wants its own sidecar) and bundles one fat sidecar.
  const arches = ["aarch64-apple-darwin", "x86_64-apple-darwin"];
  const parts = arches.map(build);
  arches.forEach((a, i) => copyFileSync(parts[i], join(outDir, `tspice-${a}`)));
  execFileSync("lipo", ["-create", "-output", out, ...parts], { stdio: "inherit" });
} else {
  copyFileSync(build(triple), out);
}
console.log(`sidecar: ${out} (${(statSync(out).size / 1e6).toFixed(1)} MB)`);
