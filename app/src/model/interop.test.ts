/**
 * The TS mapping layer against the real Rust engine: documents are parsed by
 * `tspice-schematic` (through the `tspice-app-rpc` helper, built on demand),
 * mapped to the editing model and back, and written by Rust again.
 */
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readdirSync, readFileSync, statSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { beforeAll, describe, expect, it } from "vitest";
import { applyXform, deleteItems, selectionOf } from "../schematic/ops";
import { fromRust, symbolFromRust, toRust } from "./interop";
import type { RsSchematic, RsSymbol } from "./rs";
import { newId } from "./schematic";

const appRoot = join(dirname(fileURLToPath(import.meta.url)), "../..");
const bin = join(appRoot, "src-tauri/target/debug/tspice-app-rpc");
const cargo = existsSync(join(homedir(), ".cargo/bin/cargo")) ? join(homedir(), ".cargo/bin/cargo") : "cargo";

/** Run engine calls in one helper process. Throws on an engine error. */
function rpc(calls: [string, unknown][]): unknown[] {
  const input = calls.map(([cmd, args], id) => JSON.stringify({ id, cmd, args })).join("\n") + "\n";
  const r = spawnSync(bin, [], { input, maxBuffer: 1 << 30, encoding: "utf8" });
  if (r.status !== 0) throw new Error(`tspice-app-rpc failed: ${r.stderr}`);
  const out = r.stdout
    .split("\n")
    .filter(Boolean)
    .map((l) => JSON.parse(l) as { id: number; ok?: unknown; err?: string });
  return out.map((m) => {
    if (m.err !== undefined) throw new Error(m.err);
    return m.ok;
  });
}

let available = false;
beforeAll(() => {
  const b = spawnSync(cargo, ["build", "--quiet", "--manifest-path", join(appRoot, "src-tauri/Cargo.toml"), "-p", "tspice-app-core", "--bin", "tspice-app-rpc"], {
    stdio: "inherit",
  });
  available = b.status === 0 && existsSync(bin);
}, 600_000);

const SAMPLE = [
  "Version 4",
  "SHEET 1 880 680",
  "WIRE 96 64 16 64",
  "",
  "WIRE 208 64 176 64",
  "FLAG 16 144 0",
  "FLAG 208 64 out",
  "IOPIN 208 64 Out",
  'DATAFLAG 96 64 ""',
  "SYMBOL voltage 16 48 R0",
  "WINDOW 123 0 0 Left 0",
  "WINDOW 39 0 0 left 0",
  "SYMATTR InstName V1",
  "SYMATTR Value PULSE(0 1 0 1n 1n 5u 10u)",
  "SYMBOL res 192 48 R90",
  "WINDOW 0 0 56 VBottom 2",
  "WINDOW 3 32 56 VTop 2",
  "SYMATTR InstName R1",
  'SYMATTR SpiceLine ""',
  "TEXT -16 200 Left 2 !.tran 20u\\n.step param x 1 2 1",
  "TEXT 200 200 Left 2 ;a comment with  two spaces",
  "LINE Normal 0 0 64 0 2",
  "RECTANGLE Normal -32 -32 256 240 4",
  "CIRCLE Normal 0 0 32 32",
  "ARC Normal 0 0 32 32 0 16 32 16",
  "BOGUS record kept verbatim",
  "",
].join("\r\n");

const parse = (text: string) => rpc([["schematic_parse", { text }]])[0] as RsSchematic;
const text = (doc: RsSchematic) => rpc([["schematic_text", { schematic: doc }]])[0] as string;

describe("Rust <-> editing model mapping", () => {
  it("maps every record type", () => {
    if (!available) return;
    const s = fromRust(parse(SAMPLE));
    expect(s.version).toBe("4");
    expect(s.sheet).toEqual({ n: 1, w: 880, h: 680 });
    expect(s.wires).toHaveLength(2);
    expect(s.flags.map((f) => [f.name, f.iopin])).toEqual([
      ["0", undefined],
      ["out", "Out"],
    ]);
    expect(s.dataflags[0].expr).toBe("");
    expect(s.symbols[1].orient).toBe("R90");
    expect(s.symbols[1].windows[0]).toMatchObject({ id: 0, x: 0, y: 56, just: "VBottom", size: 2 });
    expect(s.symbols[0].attrs[1].slice(0, 2)).toEqual(["Value", "PULSE(0 1 0 1n 1n 5u 10u)"]);
    expect(s.symbols[1].attrs[1].slice(0, 2)).toEqual(["SpiceLine", ""]);
    expect(s.texts[0]).toMatchObject({ kind: "directive", text: ".tran 20u\n.step param x 1 2 1" });
    expect(s.texts[1]).toMatchObject({ kind: "comment", text: "a comment with  two spaces" });
    expect(s.shapes.map((x) => [x.type, x.style])).toEqual([
      ["LINE", 2],
      ["RECTANGLE", 4],
      ["CIRCLE", undefined],
      ["ARC", undefined],
    ]);
    expect(s.shapes[3].pts).toHaveLength(8);
    expect(s.file?.unknown.map((u) => u.line)).toEqual(["BOGUS record kept verbatim"]);
    expect(s.file?.diagnostics.length).toBe(1);
  });

  it("round-trips an unchanged document byte for byte (CRLF, blank lines, case)", () => {
    if (!available) return;
    const doc = parse(SAMPLE);
    expect(toRust(fromRust(doc)).doc).toEqual({ ...doc, diagnostics: undefined });
    expect(text(toRust(fromRust(doc)).doc)).toBe(SAMPLE);
  });

  it("writes only edited records in canonical form", () => {
    if (!available) return;
    let s = fromRust(parse(SAMPLE));
    const r1 = s.symbols[1];
    s = applyXform(s, selectionOf(r1.id), { pivot: { x: 0, y: 0 }, mat: [1, 0, 0, 1], dx: 16, dy: 0 }, { stretch: false, pinsOf: () => [] });
    s = deleteItems(s, selectionOf(s.wires[0].id));
    s = { ...s, wires: [...s.wires, { id: newId("w"), x1: 0, y1: 0, x2: 32, y2: 0 }] };
    const out = text(toRust(s).doc).split(/\r?\n/);
    expect(out).toContain("SYMBOL res 208 48 R90");
    expect(out).not.toContain("WIRE 96 64 16 64");
    // Untouched records keep their text, including the odd-case justification.
    expect(out).toContain("WINDOW 39 0 0 left 0");
    // New records go after the original ones, in writer order.
    expect(out.slice(-3)).toEqual(["BOGUS record kept verbatim", "WIRE 0 0 32 0", ""]);
  });

  it("maps item indices back to editing ids", () => {
    if (!available) return;
    const s = fromRust(parse(SAMPLE));
    const { ids } = toRust(s);
    expect(ids[0]).toBe(s.wires[0].id);
    expect(ids.indexOf(s.symbols[1].id)).toBe(6);
  });

  it("maps symbols", () => {
    if (!available) return;
    const asy = "Version 4\r\nSymbolType BLOCK\r\nRECTANGLE Normal -32 -32 32 32\r\nTEXT 0 0 Center 1 two\\nlines\r\nWINDOW 0 0 -40 Bottom 2\r\nSYMATTR Prefix X\r\nPIN -32 0 LEFT 8\r\nPINATTR PinName in\r\nPINATTR SpiceOrder 2\r\nPIN 32 0 vright 8\r\nPINATTR PinName out\r\nPINATTR SpiceOrder 1\r\n";
    const dir = mkdtempSync(join(tmpdir(), "tspice-interop-"));
    spawnSync("sh", ["-c", `printf '%s' "$0" > "${join(dir, "blk.asy")}"`, asy]);
    const [loaded] = rpc([["symbols_load", { names: ["blk"], schematicDir: dir, searchPaths: [] }]])[0] as { name: string; path: string; symbol: RsSymbol }[];
    const def = symbolFromRust(loaded.symbol, loaded.name, loaded.path);
    expect(def.type).toBe("BLOCK");
    expect(def.shapes[0]).toMatchObject({ type: "RECTANGLE", pts: [-32, -32, 32, 32] });
    expect(def.texts[0]).toMatchObject({ text: "two\nlines", size: 1, just: "Center" });
    expect(def.windows).toMatchObject([{ id: 0, x: 0, y: -40, just: "Bottom", size: 2 }]);
    expect(def.attrs).toEqual([["Prefix", "X"]]);
    expect(def.pins).toMatchObject([
      { x: -32, y: 0, just: "LEFT", offset: 8, name: "in", order: 2 },
      { x: 32, y: 0, just: "VRIGHT", offset: 8, name: "out", order: 1 },
    ]);
  });
});

// Real-file round trip through the editing model. The corpus is local-only
// and never copied into the repo.
const CORPUS_DIRS = ["/Users/noah/Code/turbo-spice/re/extract/examples/examples", "/Users/noah/Documents/LTspice"].filter((d) => existsSync(d));

function collect(dir: string, out: string[], limit: number): void {
  if (out.length >= limit) return;
  let entries: string[];
  try {
    entries = readdirSync(dir).sort();
  } catch {
    return;
  }
  for (const e of entries) {
    if (out.length >= limit) return;
    const p = join(dir, e);
    const st = statSync(p);
    if (st.isDirectory()) collect(p, out, limit);
    else if (e.toLowerCase().endsWith(".asc")) out.push(p);
  }
}

describe.skipIf(CORPUS_DIRS.length === 0)("round trip on the local LTspice corpus", () => {
  it("open -> model -> save reproduces each file", () => {
    if (!available) return;
    const files: string[] = [];
    for (const d of CORPUS_DIRS) collect(d, files, files.length + (process.env.TSPICE_CORPUS_ALL ? Infinity : 400));
    expect(files.length).toBeGreaterThan(10);
    const docs = rpc(files.map((path) => ["schematic_open", { path }])).map((r) => (r as { schematic: RsSchematic }).schematic);
    const texts = rpc(docs.map((d) => ["schematic_text", { schematic: toRust(fromRust(d)).doc }])) as string[];
    const originals = rpc(docs.map((d) => ["schematic_text", { schematic: d }])) as string[];
    const failures = files.filter((_, i) => texts[i] !== originals[i]);
    expect(failures).toEqual([]);
    // And the Rust text of an untouched document is the file itself.
    const first = readFileSync(files[0]);
    if (first[1] !== 0) expect(originals[0]).toBe(first.toString("latin1"));
  }, 120_000);
});
