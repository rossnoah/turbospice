#!/usr/bin/env node
/**
 * Deploy the browser build to turbospice.net (wrangler.jsonc).
 *
 *   pnpm deploy:web                  check, build, deploy, smoke-test
 *   pnpm deploy:web --allow-dirty    deploy with uncommitted changes (marked in the version message)
 *   pnpm deploy:web --skip-checks    skip typecheck, lint and tests
 *   pnpm deploy:web --dry-run        do everything but upload
 *
 * Steps: refuse uncommitted changes, confirm the Cloudflare login, typecheck +
 * lint + unit tests, `pnpm build:web`, check dist-web has everything the site
 * needs, `wrangler deploy` with the commit as the version message, then fetch
 * the live site to confirm it serves the new build.
 *
 * Roll back with `pnpm exec wrangler rollback`.
 */
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";

const app = join(dirname(new URL(import.meta.url).pathname), "..");
const dist = join(app, "dist-web");
const SITE = "https://turbospice.net";
/** Workers static assets reject larger files. */
const MAX_ASSET = 25 * 1024 * 1024;
/** What the site can't work without. */
const REQUIRED = ["index.html", "_headers", "tspice/engine.wasm", "tspice/raster.wasm", "tspice/library.pack"];

const args = new Set(process.argv.slice(2));
const known = ["--allow-dirty", "--skip-checks", "--dry-run"];
for (const a of args) if (!known.includes(a)) fail(`unknown option ${a} (options: ${known.join(", ")})`);
const allowDirty = args.has("--allow-dirty");
const skipChecks = args.has("--skip-checks");
const dryRun = args.has("--dry-run");

function fail(msg) {
  console.error(`\ndeploy:web: ${msg}`);
  process.exit(1);
}

function step(title) {
  console.log(`\n▸ ${title}`);
}

/** Run a command in app/, streaming its output; exit on failure. */
function run(cmd, cmdArgs) {
  const r = spawnSync(cmd, cmdArgs, { cwd: app, stdio: "inherit" });
  if (r.status !== 0) fail(`${cmd} ${cmdArgs.join(" ")} failed`);
}

function capture(cmd, cmdArgs) {
  const r = spawnSync(cmd, cmdArgs, { cwd: app, encoding: "utf8" });
  return { ok: r.status === 0, out: (r.stdout ?? "").trim(), err: (r.stderr ?? "").trim() };
}

// ---------------------------------------------------------------- source

step("Source");
const sha = capture("git", ["rev-parse", "--short", "HEAD"]).out;
const subject = capture("git", ["log", "-1", "--format=%s"]).out;
const dirty = capture("git", ["status", "--porcelain"]).out !== "";
if (!sha) fail("not a git checkout");
if (dirty && !allowDirty) fail("the working tree has uncommitted changes: commit them, or pass --allow-dirty to deploy them anyway");
console.log(`  ${sha}${dirty ? " (+ uncommitted changes)" : ""}  ${subject}`);

step("Cloudflare login");
const who = capture("pnpm", ["exec", "wrangler", "whoami"]);
if (!who.ok || /not authenticated/i.test(who.out + who.err)) fail("not logged in to Cloudflare: run `pnpm exec wrangler login`");
console.log(`  ${(who.out.match(/associated with the email (\S+)/) ?? [])[1] ?? "logged in"}`);

// ---------------------------------------------------------------- checks and build

if (skipChecks) step("Checks skipped (--skip-checks)");
else {
  step("Typecheck");
  run("pnpm", ["typecheck"]);
  step("Lint");
  run("pnpm", ["lint"]);
  step("Unit tests");
  run("pnpm", ["test", "--run"]);
}

step("Build (pnpm build:web)");
run("pnpm", ["build:web"]);

step("Check dist-web");
for (const f of REQUIRED) if (!existsSync(join(dist, f))) fail(`dist-web/${f} is missing`);
if (!/Cross-Origin-Embedder-Policy/.test(readFileSync(join(dist, "_headers"), "utf8"))) fail("dist-web/_headers lacks the cross-origin isolation headers");
const big = capture("find", [dist, "-type", "f", "-size", `+${MAX_ASSET}c`]).out;
if (big) fail(`assets over 25 MiB (Workers rejects them):\n${big}`);
for (const f of REQUIRED.filter((f) => f.startsWith("tspice/"))) console.log(`  ${f}  ${(statSync(join(dist, f)).size / 1e6).toFixed(1)} MB`);

// ---------------------------------------------------------------- deploy

const message = `${sha}${dirty ? "-dirty" : ""} ${subject}`.slice(0, 100);
if (dryRun) {
  step("Dry run: not uploading");
  run("pnpm", ["exec", "wrangler", "deploy", "--dry-run"]);
  console.log(`\nWould deploy "${message}" to ${SITE}.`);
  process.exit(0);
}

step(`Deploy to ${SITE}`);
run("pnpm", ["exec", "wrangler", "deploy", "--message", message]);

// ---------------------------------------------------------------- smoke test

step("Smoke test");
const local = readFileSync(join(dist, "index.html"), "utf8");
let live = "";
for (let i = 0; i < 10; i++) {
  live = await fetch(`${SITE}/`, { cache: "no-store" }).then((r) => r.text(), () => "");
  if (live === local) break;
  await new Promise((r) => setTimeout(r, 3000));
}
if (live !== local) fail(`${SITE}/ doesn't serve the new index.html yet: check the site, or roll back with \`pnpm exec wrangler rollback\``);
const page = await fetch(`${SITE}/`, { method: "HEAD" });
if (page.headers.get("cross-origin-embedder-policy") !== "require-corp") fail(`${SITE}/ lacks Cross-Origin-Embedder-Policy (simulations can't be stopped or paused)`);
for (const f of REQUIRED.filter((f) => f.startsWith("tspice/"))) {
  const r = await fetch(`${SITE}/${f}`, { method: "HEAD" });
  if (!r.ok) fail(`${SITE}/${f}: HTTP ${r.status}`);
}
console.log(`  ${SITE} serves ${sha}${dirty ? "-dirty" : ""}`);
console.log(`\nDeployed. Roll back with \`pnpm exec wrangler rollback\`.`);
