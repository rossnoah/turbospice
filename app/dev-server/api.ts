/**
 * Vite dev-server middleware that mirrors the Tauri commands, so the UI runs
 * in a plain browser (`pnpm dev`) for development and Playwright tests.
 * DEV ONLY: it gives localhost access to the file system. Never deployed.
 */
import { spawn, type ChildProcess } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { homedir, platform } from "node:os";
import { basename, dirname, extname, join, relative } from "node:path";
import type { Connect, Plugin } from "vite";

interface RootIndex {
  byRel: Map<string, string>;
  byStem: Map<string, string>;
}

const roots = new Map<string, RootIndex>();

function normalize(name: string): string {
  return name.replace(/[\\/]+/g, "/").toLowerCase().replace(/\.asy$/, "");
}

function indexRoot(root: string): RootIndex {
  let idx = roots.get(root);
  if (idx) return idx;
  idx = { byRel: new Map(), byStem: new Map() };
  const walk = (dir: string, depth: number) => {
    if (depth > 8) return;
    let entries: string[];
    try {
      entries = readdirSync(dir).sort();
    } catch {
      return;
    }
    for (const e of entries) {
      const p = join(dir, e);
      let st;
      try {
        st = statSync(p);
      } catch {
        continue;
      }
      if (st.isDirectory()) walk(p, depth + 1);
      else if (extname(p).toLowerCase() === ".asy") {
        const rel = normalize(relative(root, p));
        const stem = rel.split("/").pop()!;
        if (!idx!.byStem.has(stem)) idx!.byStem.set(stem, p);
        idx!.byRel.set(rel, p);
      }
    }
  };
  walk(root, 0);
  roots.set(root, idx);
  return idx;
}

function resolveSymbol(name: string, schematicDir: string | null, searchPaths: string[]): string | null {
  const norm = normalize(name);
  const stem = norm.split("/").pop()!;
  if (schematicDir) {
    try {
      for (const e of readdirSync(schematicDir)) {
        if (extname(e).toLowerCase() === ".asy" && basename(e, extname(e)).toLowerCase() === stem) return join(schematicDir, e);
      }
    } catch {
      /* ignore */
    }
  }
  for (const r of searchPaths) {
    const p = indexRoot(r).byRel.get(norm);
    if (p) return p;
  }
  for (const r of searchPaths) {
    const p = indexRoot(r).byStem.get(stem);
    if (p) return p;
  }
  return null;
}

async function readBody(req: Connect.IncomingMessage): Promise<Buffer> {
  const chunks: Buffer[] = [];
  for await (const c of req) chunks.push(c as Buffer);
  return Buffer.concat(chunks);
}

let current: ChildProcess | null = null;

/** Walk up from this file to the dev machine's `re/` dirty-room tree, if any. */
function devTree(): string | null {
  let d = dirname(new URL(import.meta.url).pathname);
  for (;;) {
    if (existsSync(join(d, "re/runtime")) && existsSync(join(d, "re/scripts/ltspice-run"))) return d;
    const up = dirname(d);
    if (up === d) return null;
    d = up;
  }
}

function decodeLog(b: Buffer): string {
  return b.length > 1 && b[1] === 0 ? b.toString("utf16le") : b.toString("utf8");
}

function run(path: string, command: string, args: string[]): Promise<unknown> {
  return new Promise((resolveP, reject) => {
    if (!command.trim()) return reject(new Error("No simulator command configured (Settings → Simulator)."));
    const raw = path.replace(/\.[^./\\]+$/, ".raw");
    try {
      unlinkSync(raw);
    } catch {
      /* none */
    }
    const t0 = Date.now();
    const child = spawn(command, [...args, path], { cwd: dirname(path) });
    current = child;
    let stdout = "";
    let stderr = "";
    child.stdout.on("data", (d) => (stdout += d));
    child.stderr.on("data", (d) => (stderr += d));
    child.on("error", (e) => reject(e));
    child.on("close", (code) => {
      current = null;
      const ex = (p: string) => (existsSync(p) ? p : null);
      const logPath = path.replace(/\.[^./\\]+$/, ".log");
      resolveP({
        ok: code === 0 && existsSync(raw),
        exitCode: code,
        stdout,
        stderr,
        rawPath: ex(raw),
        opRawPath: ex(path.replace(/\.[^./\\]+$/, ".op.raw")),
        logPath: ex(logPath),
        log: existsSync(logPath) ? decodeLog(readFileSync(logPath)) : null,
        elapsedMs: Date.now() - t0,
      });
    });
  });
}

export function tspiceDevApi(): Plugin {
  return {
    name: "tspice-dev-api",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use(async (req, res, next) => {
        if (!req.url?.startsWith("/__tspice/")) return next();
        const url = new URL(req.url, "http://localhost");
        const ep = url.pathname.slice("/__tspice/".length);
        const json = (v: unknown) => {
          res.setHeader("content-type", "application/json");
          res.end(JSON.stringify(v));
        };
        try {
          if (ep === "read") {
            const p = url.searchParams.get("path")!;
            res.setHeader("content-type", "application/octet-stream");
            res.end(readFileSync(p));
            return;
          }
          if (ep === "write") {
            writeFileSync(url.searchParams.get("path")!, await readBody(req));
            return json(null);
          }
          const body = JSON.parse((await readBody(req)).toString("utf8") || "{}");
          switch (ep) {
            case "exists":
              return json(existsSync(body.path));
            case "default-paths": {
              const h = homedir();
              const dev = devTree();
              const cands = [
                process.env.TSPICE_SYM_DIR,
                join(h, "Library/Application Support/LTspice/lib/sym"),
                join(h, "Documents/LTspice/lib/sym"),
                join(h, "AppData/Local/LTspice/lib/sym"),
                dev ? join(dev, "re/extract/lib/lib/sym") : undefined,
              ].filter((p): p is string => !!p && existsSync(p));
              return json({
                home: h,
                symbol_dirs: cands,
                platform: platform(),
                dev_simulator: dev ? join(dev, "re/scripts/ltspice-run") : null,
              });
            }
            case "symbol-resolve": {
              const p = resolveSymbol(body.name, body.schematicDir ?? null, body.searchPaths ?? []);
              return json(p ? { path: p } : null);
            }
            case "run":
              return json(await run(body.path, body.command, body.args ?? []));
            case "stop":
              if (current) {
                current.kill();
                current = null;
                return json(true);
              }
              return json(false);
          }
          res.statusCode = 404;
          res.end(`unknown endpoint ${ep}`);
        } catch (e) {
          res.statusCode = 500;
          res.end(e instanceof Error ? e.message : String(e));
        }
      });
    },
  };
}
