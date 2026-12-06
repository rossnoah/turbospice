#!/usr/bin/env node
/**
 * Generates the open source credits TurboSpice ships with:
 *
 * - src/about/models.json: the device models translated from third-party code
 *   (third_party/notices/models.json) with their notice texts
 *   (third_party/notices/<notice>.txt).
 * - src/about/licenses.json: every Rust crate and npm package compiled into
 *   what we ship (the Tauri app, the `tspice` sidecar, the web build's wasm,
 *   the frontend bundle), with the license files from each package.
 * - THIRD_PARTY_NOTICES.md at the repo root: the same, as a readable index.
 *
 * Only normal dependencies count; dev- and build-dependencies don't ship.
 * Re-run after changing Cargo.lock, pnpm-lock.yaml or third_party/notices/
 * (src/about/credits.test.ts fails while the outputs are stale):
 *
 *   node scripts/gen-licenses.mjs
 */
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { inputsHash, noticesDir, root } from "./licenses-inputs.mjs";

const appDir = join(root, "app");

const LICENSE_FILE = /^(licen[cs]e|copying|notice|copyright)([-._].*)?$/i;

function licenseFiles(dir) {
  if (!existsSync(dir)) return [];
  return readdirSync(dir)
    .filter((f) => LICENSE_FILE.test(f))
    .sort()
    .map((f) => ({ file: f, text: readFileSync(join(dir, f), "utf8").replace(/\r\n/g, "\n").trim() }));
}

// ---------------------------------------------------------------- Rust

/** Packages reachable from `roots` through normal dependencies, on any target. */
function cargoPackages(manifest, roots) {
  const meta = JSON.parse(execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--manifest-path", manifest], { encoding: "utf8", maxBuffer: 1 << 28 }));
  const byId = new Map(meta.packages.map((p) => [p.id, p]));
  const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]));
  const seen = new Set();
  const stack = meta.packages.filter((p) => roots.includes(p.name) && !p.source).map((p) => p.id);
  if (stack.length !== roots.length) throw new Error(`${manifest}: missing roots ${roots}`);
  while (stack.length) {
    const id = stack.pop();
    if (seen.has(id)) continue;
    seen.add(id);
    for (const d of nodes.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null)) stack.push(d.pkg);
  }
  // Our own crates (path dependencies) are TurboSpice's license.
  return [...seen].map((id) => byId.get(id)).filter((p) => p.source);
}

const rust = new Map();
for (const p of [
  ...cargoPackages(join(appDir, "src-tauri/Cargo.toml"), ["turbo-spice-app", "tspice-app-wasm"]),
  ...cargoPackages(join(root, "Cargo.toml"), ["tspice-cli"]),
]) {
  const key = `${p.name}@${p.version}`;
  if (rust.has(key)) continue;
  rust.set(key, {
    name: p.name,
    version: p.version,
    license: p.license ?? (p.license_file ? "see license file" : "unknown"),
    url: p.repository ?? p.homepage ?? `https://crates.io/crates/${p.name}`,
    authors: p.authors?.length ? p.authors.join(", ") : undefined,
    files: licenseFiles(dirname(p.manifest_path)),
  });
}

// ---------------------------------------------------------------- npm

const npm = [];
const pnpm = JSON.parse(execFileSync("pnpm", ["licenses", "list", "--prod", "--json"], { cwd: appDir, encoding: "utf8", maxBuffer: 1 << 26 }));
for (const [license, list] of Object.entries(pnpm)) {
  for (const p of list) {
    p.versions.forEach((version, i) => {
      npm.push({
        name: p.name,
        version,
        license,
        url: p.homepage ?? `https://www.npmjs.com/package/${p.name}`,
        authors: typeof p.author === "string" ? p.author : undefined,
        files: licenseFiles(p.paths[i]),
      });
    });
  }
}

// ---------------------------------------------------------------- output

/** Identical license texts (most Apache-2.0 copies) are stored once. */
const texts = [];
const textIndex = new Map();
const intern = (t) => {
  if (!textIndex.has(t)) textIndex.set(t, texts.push(t) - 1);
  return textIndex.get(t);
};
const byName = (a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version, undefined, { numeric: true });
const pack = (ecosystem) => (p) => ({ ecosystem, ...p, files: p.files.map((f) => ({ file: f.file, text: intern(f.text) })) });

// ---------------------------------------------------------------- vendored artwork

/** Icons copied into the source (third_party/notices/assets.json), with their notices. */
const assets = JSON.parse(readFileSync(join(noticesDir, "assets.json"), "utf8")).map((a) => ({
  name: a.name,
  version: a.version,
  license: a.license,
  url: a.url,
  files: a.notice ? [{ file: "LICENSE", text: readFileSync(join(noticesDir, `${a.notice}.txt`), "utf8").replace(/\r\n/g, "\n").trim() }] : [],
}));

const hash = inputsHash();
const packages = [...[...rust.values()].sort(byName).map(pack("rust")), ...npm.sort(byName).map(pack("npm")), ...assets.sort(byName).map(pack("asset"))];
const missing = packages.filter((p) => !p.files.length && p.ecosystem !== "asset").map((p) => `${p.name}@${p.version}`);

const models = JSON.parse(readFileSync(join(noticesDir, "models.json"), "utf8"));
const notices = {};
for (const m of models) {
  const f = join(noticesDir, `${m.notice}.txt`);
  if (!existsSync(f)) throw new Error(`third_party/notices/${m.notice}.txt is missing (model ${m.id})`);
  notices[m.notice] = readFileSync(f, "utf8").trim();
}

const json = (v) => JSON.stringify(v) + "\n";
writeFileSync(join(appDir, "src/about/models.json"), json({ inputs: hash, models, notices }));
writeFileSync(join(appDir, "src/about/licenses.json"), json({ inputs: hash, packages, texts }));

const md = [
  "# Third-party notices",
  "",
  "<!-- Generated by app/scripts/gen-licenses.mjs; do not edit. -->",
  "",
  "TurboSpice is MIT-licensed (see `LICENSE`). It includes the third-party code below, under its own terms. The app shows the same credits, with the full license texts, under Settings › About.",
  "",
  "## Device models",
  "",
  "These simulator models are translations of the developers' reference code. Their notice texts are in [`third_party/notices/`](third_party/notices/).",
  "",
  "| Model | Used for | Developed by | License | Code |",
  "|---|---|---|---|---|",
  ...models.map((m) => `| [${m.name}](${m.url}) | ${m.role} | ${m.developers} | [${m.license}](third_party/notices/${m.notice}.txt) | \`${m.source}\` |`),
  "",
  "## Libraries",
  "",
  `Rust crates and npm packages compiled into the app, the \`tspice\` command-line tool and the web build, and icon sets copied into the source (${packages.length} in all). Their license texts ship in the app.`,
  "",
  "| Package | Version | License |",
  "|---|---|---|",
  ...packages.map((p) => `| [${p.name}](${p.url}) (${p.ecosystem}) | ${p.version} | ${p.license} |`),
  "",
];
writeFileSync(join(root, "THIRD_PARTY_NOTICES.md"), md.join("\n"));

console.log(`licenses: ${rust.size} crates, ${npm.length} npm packages, ${texts.length} distinct texts, ${models.length} models`);
if (missing.length) console.log(`licenses: no license file in ${missing.join(", ")} (listed by SPDX id only)`);
