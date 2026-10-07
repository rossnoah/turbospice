import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { decodeText } from "../util/textio";
import { parseAsc, parseAscDetailed, writeAsc } from "./asc";

const SAMPLE = [
  "Version 4",
  "SHEET 1 880 680",
  "WIRE 96 64 16 64",
  "WIRE 208 64 176 64",
  "FLAG 16 144 0",
  "FLAG 208 64 out",
  "IOPIN 208 64 Out",
  'DATAFLAG 96 64 ""',
  "SYMBOL voltage 16 48 R0",
  "WINDOW 123 0 0 Left 0",
  "WINDOW 39 0 0 Left 0",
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
  "",
].join("\n");

describe("temp asc parser/writer", () => {
  it("parses every record type", () => {
    const { schematic: s, warnings } = parseAscDetailed(SAMPLE);
    expect(warnings).toEqual([]);
    expect(s.version).toBe("4");
    expect(s.sheet).toEqual({ n: 1, w: 880, h: 680 });
    expect(s.wires).toHaveLength(2);
    expect(s.flags.map((f) => [f.name, f.iopin])).toEqual([
      ["0", undefined],
      ["out", "Out"],
    ]);
    expect(s.dataflags[0].expr).toBe("");
    expect(s.symbols[1].orient).toBe("R90");
    expect(s.symbols[1].windows[0]).toEqual({ id: 0, x: 0, y: 56, just: "VBottom", size: 2 });
    expect(s.symbols[0].attrs[1]).toEqual(["Value", "PULSE(0 1 0 1n 1n 5u 10u)"]);
    expect(s.symbols[1].attrs[1]).toEqual(["SpiceLine", ""]);
    expect(s.texts[0]).toMatchObject({ kind: "directive", text: ".tran 20u\n.step param x 1 2 1" });
    expect(s.texts[1]).toMatchObject({ kind: "comment", text: "a comment with  two spaces" });
    expect(s.shapes.map((x) => [x.type, x.style])).toEqual([
      ["LINE", 2],
      ["RECTANGLE", 4],
      ["CIRCLE", undefined],
      ["ARC", undefined],
    ]);
    expect(s.shapes[3].pts).toHaveLength(8);
  });

  it("round-trips byte-exactly (LF)", () => {
    expect(writeAsc(parseAsc(SAMPLE))).toBe(SAMPLE);
  });

  it("normalises CRLF to LF", () => {
    expect(writeAsc(parseAsc(SAMPLE.replace(/\n/g, "\r\n")))).toBe(SAMPLE);
  });

  it("writes records in LTspice order regardless of model order", () => {
    const s = parseAsc(SAMPLE);
    s.shapes.reverse();
    const out = writeAsc(s).split("\n");
    const kinds = out.filter(Boolean).map((l) => l.split(" ")[0]);
    expect(kinds.slice(-4)).toEqual(["LINE", "RECTANGLE", "CIRCLE", "ARC"]);
  });

  it("reports unknown records without throwing", () => {
    const r = parseAscDetailed("Version 4\nSHEET 1 880 680\nBOGUS 1 2\n");
    expect(r.warnings).toHaveLength(1);
  });
});

// Real-file round trip. The corpus is local-only and never copied into the repo.
const CORPUS_DIRS = [
  "/Users/noah/Code/turbo-spice/re/extract/examples/examples",
  "/Users/noah/Documents/LTspice",
].filter((d) => existsSync(d));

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

describe.skipIf(CORPUS_DIRS.length === 0)("temp asc round-trip on the local LTspice corpus", () => {
  it("parse -> write reproduces each file (modulo CRLF)", () => {
    const files: string[] = [];
    for (const d of CORPUS_DIRS) collect(d, files, files.length + (process.env.TSPICE_CORPUS_ALL ? Infinity : 600));
    expect(files.length).toBeGreaterThan(10);
    const failures: string[] = [];
    for (const f of files) {
      const { text } = decodeText(new Uint8Array(readFileSync(f)));
      const want = text.replace(/\r\n?/g, "\n");
      const got = writeAsc(parseAsc(text));
      if (got !== want) failures.push(f);
    }
    expect(failures).toEqual([]);
  });
});
