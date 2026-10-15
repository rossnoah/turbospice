#!/usr/bin/env node
/**
 * Build the desktop installers on this Mac and publish them to
 * https://download.turbospice.net (the R2 bucket `turbospice-downloads`),
 * where the app's auto-updater (src/app/updater.ts) finds them.
 *
 *   pnpm release                       check, build every platform, upload, publish
 *   pnpm release --platforms mac,linux build and publish only these (mac, windows, linux)
 *   pnpm release --notes "…"           release notes the updater shows (or --notes-file path)
 *   pnpm release --allow-dirty         release uncommitted changes
 *   pnpm release --skip-checks         skip typecheck, lint and tests
 *   pnpm release --dry-run             build and stage in release/<version>/, don't upload
 *   pnpm release bump 0.2.0            set the version in package.json, tauri.conf.json, Cargo.toml
 *
 * Platforms, all built here:
 *   mac      universal .dmg, signed with the Developer ID certificate and notarized
 *   windows  x64 NSIS installer, cross-compiled with cargo-xwin (unsigned: SmartScreen warns)
 *   linux    x86_64 AppImage and .deb, built in a podman container (scripts/release/linux.Containerfile)
 *
 * One-time setup (the preflight says what's missing):
 *   brew install nsis llvm lld && cargo install --locked cargo-xwin
 *   rustup target add aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc
 *   podman machine init, with `[machine] rosetta = true` in ~/.config/containers/containers.conf
 *   Notarization: an app-specific password (account.apple.com › Sign-In and
 *     Security › App-Specific Passwords), stored with `pnpm release setup-notary <apple id>`
 *   Updater key: ~/.tauri/turbospice-updater.key, its password in the keychain item
 *     turbospice-updater-key. Back both up: without them, installed copies can't update.
 *
 * Bucket layout:
 *   latest.json                       the updater manifest (uploaded last)
 *   latest/TurboSpice-mac.dmg, …      fixed names for download links
 *   releases/<version>/…              every file of every release, kept
 */
import { spawnSync } from "node:child_process";
import { copyFileSync, createReadStream, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { homedir } from "node:os";
import { basename, dirname, join } from "node:path";

const app = join(dirname(new URL(import.meta.url).pathname), "..");
const repo = join(app, "..");
const BUCKET = "turbospice-downloads";
const SITE = "https://download.turbospice.net";
const NOTARY_SERVICE = "turbospice-notary";
const UPDATER_KEY = join(homedir(), ".tauri/turbospice-updater.key");
const UPDATER_KEY_SERVICE = "turbospice-updater-key";
const LINUX_IMAGE = "turbospice-linux-build";
const LLVM_PATH = ["/opt/homebrew/opt/llvm/bin", "/opt/homebrew/opt/lld/bin"];
const ALL = ["mac", "windows", "linux"];
/** Updater bundles and signatures: release builds only (they need the private key). */
const UPDATER = ["-c", JSON.stringify({ bundle: { createUpdaterArtifacts: true } })];

function fail(msg) {
  console.error(`\nrelease: ${msg}`);
  process.exit(1);
}

function step(title) {
  console.log(`\n▸ ${title}`);
}

/** Run a command, streaming its output; exit on failure. */
function run(cmd, cmdArgs, opts = {}) {
  const r = spawnSync(cmd, cmdArgs, { cwd: app, stdio: "inherit", ...opts });
  if (r.status !== 0) fail(`${cmd} ${cmdArgs.join(" ")} failed`);
}

function capture(cmd, cmdArgs, opts = {}) {
  const r = spawnSync(cmd, cmdArgs, { cwd: app, encoding: "utf8", ...opts });
  return { ok: r.status === 0, out: (r.stdout ?? "").trim(), err: (r.stderr ?? "").trim() };
}

const has = (cmd) => capture("sh", ["-c", `command -v ${cmd}`]).ok;

// ---------------------------------------------------------------- versions

const VERSION_FILES = {
  "package.json": (s, v) => s.replace(/("version":\s*")[^"]+(")/, `$1${v}$2`),
  "src-tauri/tauri.conf.json": (s, v) => s.replace(/("version":\s*")[^"]+(")/, `$1${v}$2`),
  "src-tauri/Cargo.toml": (s, v) => s.replace(/^(version\s*=\s*")[^"]+(")/m, `$1${v}$2`),
};

function versions() {
  return {
    "package.json": JSON.parse(readFileSync(join(app, "package.json"), "utf8")).version,
    "src-tauri/tauri.conf.json": JSON.parse(readFileSync(join(app, "src-tauri/tauri.conf.json"), "utf8")).version,
    "src-tauri/Cargo.toml": readFileSync(join(app, "src-tauri/Cargo.toml"), "utf8").match(/^version\s*=\s*"([^"]+)"/m)?.[1],
  };
}

const semver = /^\d+\.\d+\.\d+$/;
const newer = (a, b) => {
  const [x, y] = [a, b].map((v) => v.split(".").map(Number));
  for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] > y[i];
  return false;
};

if (process.argv[2] === "bump") {
  const v = process.argv[3];
  if (!v || !semver.test(v)) fail("usage: pnpm release bump <major.minor.patch>");
  for (const [file, set] of Object.entries(VERSION_FILES)) {
    const p = join(app, file);
    writeFileSync(p, set(readFileSync(p, "utf8"), v));
  }
  // Cargo.lock records the app crate's version too.
  run("cargo", ["update", "-p", "turbo-spice-app", "--offline"], { cwd: join(app, "src-tauri") });
  // The credits are keyed to the lockfiles, which now name the new version.
  run("node", ["scripts/gen-licenses.mjs"]);
  console.log(`Version ${v} in ${Object.keys(VERSION_FILES).join(", ")}. Commit it, then \`pnpm release\`.`);
  process.exit(0);
}

if (process.argv[2] === "setup-notary") {
  // Store the app-specific password for notarization in the login keychain
  // (the prompt hides it), then check it with Apple.
  const appleId = process.argv[3];
  if (!appleId || !appleId.includes("@")) fail("usage: pnpm release setup-notary <your Apple ID email>");
  if (!process.stdin.isTTY) fail("run this in a terminal: it asks for the password");
  const team = capture("security", ["find-identity", "-v", "-p", "codesigning"]).out.match(/"Developer ID Application: .+ \((\w+)\)"/)?.[1];
  if (!team) fail("no Developer ID Application certificate in the keychain");
  console.log(`Paste the app-specific password for ${appleId} (twice; it isn't shown).`);
  run("security", ["add-generic-password", "-U", "-s", NOTARY_SERVICE, "-a", appleId, "-w"]);
  const password = capture("security", ["find-generic-password", "-s", NOTARY_SERVICE, "-w"]).out;
  step("Checking with Apple");
  const check = capture("xcrun", ["notarytool", "history", "--apple-id", appleId, "--team-id", team, "--password", password]);
  if (!check.ok) fail(`Apple didn't accept it:\n${check.err || check.out}\nCheck the Apple ID and password, then run this again.`);
  console.log(`  Notarization works for ${appleId} (team ${team}).`);
  process.exit(0);
}

// ---------------------------------------------------------------- options

const argv = process.argv.slice(2);
const flags = new Set(argv.filter((a) => a.startsWith("--")));
const value = (name) => {
  const i = argv.indexOf(name);
  if (i < 0) return undefined;
  const v = argv[i + 1];
  if (!v || v.startsWith("--")) fail(`${name} needs a value`);
  return v;
};
const known = ["--allow-dirty", "--skip-checks", "--dry-run", "--platforms", "--notes", "--notes-file"];
for (const f of flags) if (!known.includes(f)) fail(`unknown option ${f} (options: ${known.join(", ")}; or \`bump <version>\`)`);
const allowDirty = flags.has("--allow-dirty");
const skipChecks = flags.has("--skip-checks");
const dryRun = flags.has("--dry-run");
const platforms = (value("--platforms") ?? ALL.join(",")).split(",").map((p) => p.trim());
for (const p of platforms) if (!ALL.includes(p)) fail(`unknown platform ${p} (platforms: ${ALL.join(", ")})`);
const notesFile = value("--notes-file");
const notes = notesFile ? readFileSync(notesFile, "utf8").trim() : (value("--notes") ?? "");

// ---------------------------------------------------------------- source and version

step("Source");
const sha = capture("git", ["rev-parse", "--short", "HEAD"]).out;
const subject = capture("git", ["log", "-1", "--format=%s"]).out;
const dirty = capture("git", ["status", "--porcelain"]).out !== "";
if (!sha) fail("not a git checkout");
if (dirty && !allowDirty) fail("the working tree has uncommitted changes: commit them, or pass --allow-dirty to release them anyway");
console.log(`  ${sha}${dirty ? " (+ uncommitted changes)" : ""}  ${subject}`);

step("Version");
const vs = versions();
const version = vs["package.json"];
if (Object.values(vs).some((v) => v !== version)) fail(`the versions disagree: ${JSON.stringify(vs)}. Set them with \`pnpm release bump <version>\``);
if (!semver.test(version)) fail(`version ${version} isn't major.minor.patch`);
const published = await fetch(`${SITE}/latest.json?t=${Date.now()}`, { cache: "no-store" })
  .then((r) => (r.ok ? r.json() : null))
  .catch(() => null);
if (published && !newer(version, published.version) && !dryRun)
  fail(`${version} isn't newer than the published ${published.version}: run \`pnpm release bump <version>\` first`);
console.log(`  ${version}${published ? ` (published: ${published.version})` : " (first release)"}`);

// ---------------------------------------------------------------- preflight

step("Preflight");
const problems = [];
const env = { ...process.env };
const targets = capture("rustup", ["target", "list", "--installed"]).out.split("\n");
const needTarget = (t) => targets.includes(t) || problems.push(`rustup target add ${t}`);

/** A generic password from the login keychain, with its account. */
function keychain(service) {
  const item = capture("security", ["find-generic-password", "-s", service]);
  const password = capture("security", ["find-generic-password", "-s", service, "-w"]);
  if (!item.ok || !password.ok || !password.out) return null;
  return { account: item.out.match(/"acct"<blob>="([^"]*)"/)?.[1], password: password.out };
}

const updaterPassword = keychain(UPDATER_KEY_SERVICE);
if (!existsSync(UPDATER_KEY)) problems.push(`the updater key ${UPDATER_KEY} is missing (restore it from your backup)`);
if (!updaterPassword) problems.push(`no keychain item ${UPDATER_KEY_SERVICE} with the updater key's password`);
else {
  env.TAURI_SIGNING_PRIVATE_KEY = existsSync(UPDATER_KEY) ? readFileSync(UPDATER_KEY, "utf8") : "";
  env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD = updaterPassword.password;
}

if (platforms.includes("mac")) {
  needTarget("aarch64-apple-darwin");
  needTarget("x86_64-apple-darwin");
  const identity = capture("security", ["find-identity", "-v", "-p", "codesigning"]).out.match(/"(Developer ID Application: .+ \((\w+)\))"/);
  const notary = keychain(NOTARY_SERVICE);
  if (!identity) problems.push("no Developer ID Application certificate in the keychain");
  if (!notary?.account) problems.push("no notarization password: pnpm release setup-notary <your Apple ID>");
  if (identity && notary?.account) {
    Object.assign(env, { APPLE_SIGNING_IDENTITY: identity[1], APPLE_TEAM_ID: identity[2], APPLE_ID: notary.account, APPLE_PASSWORD: notary.password });
    console.log(`  mac: ${identity[1]}, notarizing as ${notary.account}`);
  }
}
if (platforms.includes("windows")) {
  needTarget("x86_64-pc-windows-msvc");
  for (const [cmd, fix] of [
    ["cargo-xwin", "cargo install --locked cargo-xwin"],
    ["makensis", "brew install nsis"],
  ])
    if (!has(cmd)) problems.push(fix);
  if (!existsSync(join(LLVM_PATH[0], "clang-cl")) || !existsSync(join(LLVM_PATH[1], "lld-link"))) problems.push("brew install llvm lld");
  else console.log("  windows: cargo-xwin, NSIS");
}
if (platforms.includes("linux")) {
  if (!has("podman")) problems.push("brew install podman && podman machine init");
  else {
    const machines = capture("podman", ["machine", "list", "--format", "{{.Running}}"]).out;
    if (!machines.includes("true")) {
      console.log("  linux: starting the podman machine");
      run("podman", ["machine", "start"]);
    }
    console.log("  linux: podman");
  }
}
if (!dryRun) {
  const who = capture("pnpm", ["exec", "wrangler", "whoami"]);
  if (!who.ok || /not authenticated/i.test(who.out + who.err)) problems.push("not logged in to Cloudflare: pnpm exec wrangler login");
  else if (!capture("pnpm", ["exec", "wrangler", "r2", "bucket", "info", BUCKET]).ok) problems.push(`the R2 bucket ${BUCKET} is missing`);
  else console.log(`  upload: r2://${BUCKET} → ${SITE}`);
}
if (problems.length) fail(`not ready to release:\n${problems.map((p) => `  - ${p}`).join("\n")}`);

// ---------------------------------------------------------------- checks

if (skipChecks) step("Checks skipped (--skip-checks)");
else {
  step("Typecheck");
  run("pnpm", ["typecheck"]);
  step("Lint");
  run("pnpm", ["lint"]);
  step("Unit tests");
  run("pnpm", ["test", "--run"]);
}

// ---------------------------------------------------------------- builds

// Each build runs the frontend build and writes the sidecar into the shared
// app/dist and src-tauri/binaries, so they go one after another.
const bundleRoot = join(app, "src-tauri/target");
const staged = join(app, "release", version);
rmSync(staged, { recursive: true, force: true });
mkdirSync(staged, { recursive: true });

/** Files to publish: `name` in releases/<version>/, `latest` its fixed name, `updater` its manifest platforms. */
const files = [];
function stage(src, name, { latest, updater } = {}) {
  if (!existsSync(src)) fail(`the build didn't produce ${src}`);
  copyFileSync(src, join(staged, name));
  const entry = { name, latest };
  if (updater) {
    if (!existsSync(`${src}.sig`)) fail(`${src}.sig is missing (the build ran without createUpdaterArtifacts)`);
    entry.updater = { platforms: updater, signature: readFileSync(`${src}.sig`, "utf8").trim() };
  }
  files.push(entry);
  console.log(`  ${name}  ${(statSync(src).size / 1e6).toFixed(1)} MB`);
}

if (platforms.includes("mac")) {
  step("macOS (universal, signed and notarized)");
  run("pnpm", ["tauri", "build", ...UPDATER, "--target", "universal-apple-darwin", "--bundles", "app,dmg"], { env });
  const out = join(bundleRoot, "universal-apple-darwin/release/bundle");
  const dmg = join(out, `dmg/TurboSpice_${version}_universal.dmg`);
  // Tauri notarized and stapled the app inside; the disk image gets its own ticket.
  run("xcrun", ["notarytool", "submit", dmg, "--apple-id", env.APPLE_ID, "--password", env.APPLE_PASSWORD, "--team-id", env.APPLE_TEAM_ID, "--wait"]);
  run("xcrun", ["stapler", "staple", dmg]);
  run("spctl", ["--assess", "--type", "open", "--context", "context:primary-signature", "-v", dmg]);
  stage(dmg, basename(dmg), { latest: "TurboSpice-mac.dmg" });
  stage(join(out, "macos/TurboSpice.app.tar.gz"), `TurboSpice_${version}_universal.app.tar.gz`, { updater: ["darwin-aarch64", "darwin-x86_64"] });
}

if (platforms.includes("windows")) {
  step("Windows (x64, cross-compiled)");
  const winEnv = { ...env, PATH: [...LLVM_PATH, env.PATH].join(":") };
  run("pnpm", ["tauri", "build", ...UPDATER, "--runner", "cargo-xwin", "--target", "x86_64-pc-windows-msvc", "--bundles", "nsis"], { env: winEnv });
  // Both executables must run on a fresh Windows, which has no Visual C++ runtime.
  for (const bin of ["x86_64-pc-windows-msvc/release/TurboSpice.exe", "../binaries/tspice-x86_64-pc-windows-msvc.exe"]) {
    const imports = capture(join(LLVM_PATH[0], "llvm-objdump"), ["-p", join(bundleRoot, bin)]).out;
    if (/DLL Name: (vcruntime|msvcp)\d+/i.test(imports)) fail(`${basename(bin)} needs the Visual C++ runtime DLLs (see scripts/sidecar.mjs)`);
  }
  const exe = join(bundleRoot, `x86_64-pc-windows-msvc/release/bundle/nsis/TurboSpice_${version}_x64-setup.exe`);
  stage(exe, basename(exe), { latest: "TurboSpice-windows-x64-setup.exe", updater: ["windows-x86_64"] });
}

if (platforms.includes("linux")) {
  step("Linux (x86_64, in podman)");
  run("podman", ["build", "--platform", "linux/amd64", "-t", LINUX_IMAGE, "-f", "scripts/release/linux.Containerfile", "scripts/release"]);
  // Build output stays in podman volumes: host folders hold macOS binaries,
  // and linuxdeploy's read-only AppDir can't be cleaned up on the shared
  // mount. Only the installers come out, through /out.
  const out = join(bundleRoot, "linux-x64");
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  const bundle = "src-tauri/target/release/bundle";
  run(
    "podman",
    [
      "run", "--rm", "--platform", "linux/amd64",
      // linuxdeploy copies system libraries with their SELinux labels, which
      // the container then can't delete on the next run.
      "--security-opt", "label=disable",
      "-v", `${repo}:/src`,
      "-v", `${out}:/out`,
      "-v", "turbospice-linux-target:/src/target",
      "-v", "turbospice-linux-app-target:/src/app/src-tauri/target",
      "-v", "turbospice-linux-node-modules:/src/app/node_modules",
      "-v", "turbospice-linux-cargo-registry:/opt/cargo/registry",
      "-v", "turbospice-linux-pnpm-store:/pnpm-store",
      // Passed by name, so the key stays off the command line.
      "-e", "TAURI_SIGNING_PRIVATE_KEY", "-e", "TAURI_SIGNING_PRIVATE_KEY_PASSWORD",
      "-e", "APPIMAGE_EXTRACT_AND_RUN=1",
      LINUX_IMAGE,
      "sh", "-c",
      `set -e; rm -rf ${bundle}; pnpm install --frozen-lockfile --store-dir /pnpm-store; pnpm tauri build -c '${JSON.stringify({ bundle: { createUpdaterArtifacts: true } })}' --bundles appimage,deb; cp ${bundle}/appimage/*.AppImage ${bundle}/appimage/*.AppImage.sig ${bundle}/deb/*.deb /out/`,
    ],
    { env },
  );
  stage(join(out, `TurboSpice_${version}_amd64.AppImage`), `TurboSpice_${version}_amd64.AppImage`, {
    latest: "TurboSpice-linux-x86_64.AppImage",
    updater: ["linux-x86_64"],
  });
  stage(join(out, `TurboSpice_${version}_amd64.deb`), `TurboSpice_${version}_amd64.deb`, { latest: "TurboSpice-linux-amd64.deb" });
}

// ---------------------------------------------------------------- manifest

step("Manifest");
const url = (name) => `${SITE}/releases/${version}/${encodeURIComponent(name)}`;
const manifest = { version, notes, pub_date: new Date().toISOString(), platforms: {} };
for (const f of files) for (const p of f.updater?.platforms ?? []) manifest.platforms[p] = { signature: f.updater.signature, url: url(f.name) };
writeFileSync(join(staged, "latest.json"), `${JSON.stringify(manifest, null, 2)}\n`);

async function sha256(path) {
  const h = createHash("sha256");
  for await (const chunk of createReadStream(path)) h.update(chunk);
  return h.digest("hex");
}
const sums = [];
for (const f of files) sums.push(`${await sha256(join(staged, f.name))}  ${f.name}`);
writeFileSync(join(staged, "SHA256SUMS.txt"), `${sums.join("\n")}\n`);
console.log(`  ${Object.keys(manifest.platforms).join(", ")}`);
console.log(`  staged in ${staged}`);

if (dryRun) {
  step("Dry run: not uploading");
  console.log(`Would publish TurboSpice ${version} to ${SITE}.`);
  process.exit(0);
}

// ---------------------------------------------------------------- upload

const TYPES = {
  ".dmg": "application/x-apple-diskimage",
  ".exe": "application/vnd.microsoft.portable-executable",
  ".AppImage": "application/octet-stream",
  ".deb": "application/vnd.debian.binary-package",
  ".gz": "application/gzip",
  ".json": "application/json",
  ".txt": "text/plain; charset=utf-8",
};
const IMMUTABLE = "public, max-age=31536000, immutable";
const SHORT = "public, max-age=60";

function put(key, path, cache) {
  const type = TYPES[Object.keys(TYPES).find((ext) => path.endsWith(ext))] ?? "application/octet-stream";
  const extra = key.startsWith("latest/") ? ["--content-disposition", `attachment; filename="${basename(key)}"`] : [];
  run("pnpm", ["exec", "wrangler", "r2", "object", "put", `${BUCKET}/${key}`, "--file", path, "--content-type", type, "--cache-control", cache, ...extra, "--remote"]);
}

step(`Upload to r2://${BUCKET}`);
for (const f of files) put(`releases/${version}/${f.name}`, join(staged, f.name), IMMUTABLE);
put(`releases/${version}/SHA256SUMS.txt`, join(staged, "SHA256SUMS.txt"), IMMUTABLE);
put(`releases/${version}/latest.json`, join(staged, "latest.json"), IMMUTABLE);
for (const f of files.filter((f) => f.latest)) put(`latest/${f.latest}`, join(staged, f.name), SHORT);
// Last: once this is up, installed copies start updating.
put("latest.json", join(staged, "latest.json"), SHORT);

// ---------------------------------------------------------------- smoke test

step("Smoke test");
// A fresh upload can take a few seconds to show.
let live = null;
for (let i = 0; i < 10 && live?.version !== version; i++) {
  if (i) await new Promise((r) => setTimeout(r, 3000));
  live = await fetch(`${SITE}/latest.json?t=${Date.now()}`, { cache: "no-store" }).then((r) => (r.ok ? r.json() : null), () => null);
}
if (live?.version !== version) fail(`${SITE}/latest.json doesn't say ${version} yet`);
for (const u of [...Object.values(manifest.platforms).map((p) => p.url), ...files.filter((f) => f.latest).map((f) => `${SITE}/latest/${f.latest}`)]) {
  const r = await fetch(u, { method: "HEAD" });
  if (!r.ok) fail(`${u}: HTTP ${r.status}`);
}
console.log(`  ${SITE} serves ${version}`);

// ---------------------------------------------------------------- tag

const tag = `v${version}`;
if (!dirty && !capture("git", ["rev-parse", "-q", "--verify", `refs/tags/${tag}`]).ok) {
  run("git", ["tag", "-a", tag, "-m", `TurboSpice ${version}`]);
  console.log(`\nReleased TurboSpice ${version} (tagged ${tag}; push it with \`git push origin ${tag}\`).`);
} else console.log(`\nReleased TurboSpice ${version}.`);
for (const f of files.filter((f) => f.latest)) console.log(`  ${SITE}/latest/${f.latest}`);
