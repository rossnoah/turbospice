/**
 * Vite dev-server middleware that mirrors the Tauri commands, so the UI runs
 * in a plain browser (`pnpm dev`) for development and Playwright tests.
 * DEV ONLY: it gives localhost access to the file system. Never deployed.
 */
import { spawn, type ChildProcess } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, unlinkSync, writeFileSync } from "node:fs";
import { homedir, platform } from "node:os";
import { dirname, join } from "node:path";
import type { Connect, Plugin } from "vite";

// ---------------------------------------------------------------- engine RPC

/**
 * The Rust engine calls (`app/src-tauri/core`) run in a long-lived
 * `tspice-app-rpc` child process, built with cargo on first use, so the
 * browser UI exercises the same code as the desktop app.
 */
const appRoot = join(dirname(new URL(import.meta.url).pathname), "..");
const manifest = join(appRoot, "src-tauri/Cargo.toml");

interface Pending {
  resolve: (v: unknown) => void;
  reject: (e: Error) => void;
}

let rpc: { child: ChildProcess; pending: Map<number, Pending>; seq: number } | null = null;
let rpcReady: Promise<string> | null = null;

function cargoBin(): string {
  if (process.env.CARGO) return process.env.CARGO;
  const home = join(homedir(), ".cargo/bin/cargo");
  return existsSync(home) ? home : "cargo";
}

function buildRpc(): Promise<string> {
  if (process.env.TSPICE_RPC) return Promise.resolve(process.env.TSPICE_RPC);
  return new Promise((resolveP, reject) => {
    const child = spawn(cargoBin(), ["build", "--quiet", "--manifest-path", manifest, "-p", "tspice-app-core", "--bin", "tspice-app-rpc"], {
      stdio: ["ignore", "inherit", "inherit"],
    });
    child.on("error", reject);
    child.on("close", (code) => {
      if (code === 0) resolveP(join(appRoot, "src-tauri/target/debug/tspice-app-rpc"));
      else reject(new Error(`building tspice-app-rpc failed (exit ${code})`));
    });
  });
}

async function engine(cmd: string, args: unknown): Promise<unknown> {
  if (!rpc) {
    rpcReady ??= buildRpc();
    const bin = await rpcReady;
    if (!rpc) {
      const child = spawn(bin, [], { stdio: ["pipe", "pipe", "inherit"] });
      const st = { child, pending: new Map<number, Pending>(), seq: 0 };
      let buf = "";
      child.stdout!.setEncoding("utf8");
      child.stdout!.on("data", (d: string) => {
        buf += d;
        let i: number;
        while ((i = buf.indexOf("\n")) >= 0) {
          const line = buf.slice(0, i);
          buf = buf.slice(i + 1);
          if (!line.trim()) continue;
          const msg = JSON.parse(line) as { id: number; ok?: unknown; err?: string };
          const p = st.pending.get(msg.id);
          if (!p) continue;
          st.pending.delete(msg.id);
          if (msg.err !== undefined) p.reject(new Error(msg.err));
          else p.resolve(msg.ok);
        }
      });
      child.on("close", () => {
        for (const p of st.pending.values()) p.reject(new Error("tspice-app-rpc exited"));
        if (rpc === st) rpc = null;
      });
      rpc = st;
    }
  }
  const st = rpc!;
  const id = ++st.seq;
  return new Promise((resolveP, reject) => {
    st.pending.set(id, { resolve: resolveP, reject });
    st.child.stdin!.write(JSON.stringify({ id, cmd, args }) + "\n");
  });
}

async function readBody(req: Connect.IncomingMessage): Promise<Buffer> {
  const chunks: Buffer[] = [];
  for await (const c of req) chunks.push(c as Buffer);
  return Buffer.concat(chunks);
}

/** `<stem>.raw` and `<stem>.op.raw` next to a schematic or netlist (Operation › delete .raw on close). */
function deleteSimOutputs(source: string): string[] {
  if (!/\.(asc|cir|net|sp|spi|spice|txt)$/i.test(source)) return [];
  const stem = source.replace(/\.[^./\\]+$/, "");
  const removed: string[] = [];
  for (const p of [`${stem}.raw`, `${stem}.op.raw`]) {
    if (existsSync(p)) {
      unlinkSync(p);
      removed.push(p);
    }
  }
  return removed;
}

export function tspiceDevApi(): Plugin {
  return {
    name: "tspice-dev-api",
    apply: "serve",
    configureServer(server) {
      // The engine helper would otherwise keep the dev server process alive.
      server.httpServer?.once("close", () => rpc?.child.kill());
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
            case "mkdir":
              mkdirSync(body.path, { recursive: true });
              return json(null);
            case "delete-sim-outputs":
              return json(deleteSimOutputs(body.path));
            case "default-paths": {
              const h = homedir();
              // LTspice library roots (folders holding sym/ and cmp/).
              const cands = [
                process.env.TSPICE_LTSPICE_LIB,
                join(h, "Library/Application Support/LTspice/lib"),
                join(h, "Documents/LTspice/lib"),
                join(h, "AppData/Local/LTspice/lib"),
                // Never the reverse-engineering extract under re/ (clean-room rule).
              ].filter((p): p is string => !!p && existsSync(join(p, "sym")));
              return json({
                home: h,
                lib_roots: cands,
                platform: platform(),
              });
            }
            case "engine":
              return json(await engine(body.cmd, body.args ?? {}));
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
