/**
 * TEMPORARY: LTspice `.asc` schematic reader/writer in TypeScript.
 *
 * Stand-in for the Rust crate `tspice-schematic` until the engine bridge can
 * parse and serialise schematics. Delete once that lands. Format reference:
 * re/docs/formats/asc.md.
 *
 * Round-trip contract: `writeAsc(parseAsc(text))` equals `text` with CRLF/CR
 * normalised to LF, for every file LTspice writes (records in writer order).
 */
import { newId, type AttrWindow, type IoPinKind, type Orient, type Schematic, type Shape, type ShapeType, ORIENTS } from "../model/schematic";

export interface AscParseResult {
  schematic: Schematic;
  /** Non-fatal problems (unknown records, malformed lines). */
  warnings: string[];
}

const SHAPE_TYPES: ShapeType[] = ["LINE", "RECTANGLE", "CIRCLE", "ARC"];

/** Split off the first `n` space-separated tokens; the remainder is returned verbatim. */
export function splitHead(line: string, n: number): { head: string[]; rest: string } {
  const head: string[] = [];
  let i = 0;
  while (head.length < n) {
    const j = line.indexOf(" ", i);
    if (j < 0) {
      head.push(line.slice(i));
      return { head, rest: "" };
    }
    head.push(line.slice(i, j));
    i = j + 1;
  }
  return { head, rest: line.slice(i) };
}

const int = (s: string | undefined): number => {
  const v = Number.parseInt(s ?? "", 10);
  return Number.isFinite(v) ? v : 0;
};

/** `""` is how LTspice writes an empty attribute value. */
export function unquoteAttr(v: string): string {
  return v === '""' ? "" : v;
}

export function quoteAttr(v: string): string {
  return v === "" ? '""' : v;
}

/** Parse a graphics record (`LINE`/`RECTANGLE`/`CIRCLE`/`ARC`), shared with `.asy`. */
export function parseShape(type: ShapeType, tok: string[]): Shape | null {
  const n = type === "ARC" ? 8 : 4;
  if (tok.length < n + 2) return null;
  const pts = tok.slice(2, 2 + n).map(int);
  const styleTok = tok[2 + n];
  const shape: Shape = { id: newId("g"), type, width: tok[1], pts };
  if (styleTok !== undefined && styleTok !== "") shape.style = int(styleTok);
  return shape;
}

export function formatShape(s: Shape): string {
  const style = s.style === undefined ? "" : ` ${s.style}`;
  return `${s.type} ${s.width} ${s.pts.join(" ")}${style}`;
}

export function parseAscDetailed(text: string): AscParseResult {
  const warnings: string[] = [];
  const sch: Schematic = {
    version: "4",
    sheet: { n: 1, w: 880, h: 680 },
    wires: [],
    flags: [],
    dataflags: [],
    bustaps: [],
    symbols: [],
    texts: [],
    shapes: [],
  };
  const lines = text.replace(/^\uFEFF/, "").split(/\r\n|\r|\n/);
  let lastSymbol: Schematic["symbols"][number] | null = null;
  lines.forEach((line, idx) => {
    if (line.trim() === "") return;
    const kw = line.slice(0, line.indexOf(" ") < 0 ? line.length : line.indexOf(" "));
    const tok = line.split(" ");
    const warn = (msg: string) => warnings.push(`line ${idx + 1}: ${msg}`);
    switch (kw) {
      case "Version":
        sch.version = line.slice(8);
        break;
      case "SHEET":
        sch.sheet = { n: int(tok[1]), w: int(tok[2]), h: int(tok[3]) };
        break;
      case "WIRE":
        sch.wires.push({ id: newId("w"), x1: int(tok[1]), y1: int(tok[2]), x2: int(tok[3]), y2: int(tok[4]) });
        break;
      case "FLAG": {
        const { head, rest } = splitHead(line, 3);
        sch.flags.push({ id: newId("f"), x: int(head[1]), y: int(head[2]), name: rest });
        break;
      }
      case "IOPIN": {
        const x = int(tok[1]);
        const y = int(tok[2]);
        const kind = tok[3] as IoPinKind;
        const f = [...sch.flags].reverse().find((fl) => fl.x === x && fl.y === y);
        if (f) f.iopin = kind;
        else warn("IOPIN without a matching FLAG");
        break;
      }
      case "DATAFLAG": {
        const { head, rest } = splitHead(line, 3);
        const expr = rest.length >= 2 && rest.startsWith('"') && rest.endsWith('"') ? rest.slice(1, -1) : rest;
        sch.dataflags.push({ id: newId("d"), x: int(head[1]), y: int(head[2]), expr });
        break;
      }
      case "BUSTAP":
        sch.bustaps.push({ id: newId("b"), x1: int(tok[1]), y1: int(tok[2]), x2: int(tok[3]), y2: int(tok[4]) });
        break;
      case "SYMBOL": {
        let orient = tok[4] as Orient;
        if (!ORIENTS.includes(orient)) {
          warn(`unknown orientation ${tok[4]}`);
          orient = "R0";
        }
        lastSymbol = { id: newId("s"), name: tok[1] ?? "", x: int(tok[2]), y: int(tok[3]), orient, windows: [], attrs: [] };
        sch.symbols.push(lastSymbol);
        break;
      }
      case "WINDOW": {
        if (!lastSymbol) {
          warn("WINDOW outside a SYMBOL");
          break;
        }
        const w: AttrWindow = { id: int(tok[1]), x: int(tok[2]), y: int(tok[3]), just: tok[4] ?? "Left", size: tok[5] ? int(tok[5]) : 2 };
        lastSymbol.windows.push(w);
        break;
      }
      case "SYMATTR": {
        if (!lastSymbol) {
          warn("SYMATTR outside a SYMBOL");
          break;
        }
        const { head, rest } = splitHead(line, 2);
        lastSymbol.attrs.push([head[1], unquoteAttr(rest)]);
        break;
      }
      case "TEXT": {
        const { head, rest } = splitHead(line, 5);
        const prefix = rest.charAt(0);
        const kind = prefix === "!" ? "directive" : "comment";
        if (prefix !== "!" && prefix !== ";") warn("TEXT without ! or ; prefix");
        const body = prefix === "!" || prefix === ";" ? rest.slice(1) : rest;
        sch.texts.push({
          id: newId("t"),
          x: int(head[1]),
          y: int(head[2]),
          just: head[3] ?? "Left",
          size: int(head[4]),
          kind,
          text: body.replace(/\\n/g, "\n"),
        });
        break;
      }
      case "LINE":
      case "RECTANGLE":
      case "CIRCLE":
      case "ARC": {
        const s = parseShape(kw, tok);
        if (s) sch.shapes.push(s);
        else warn(`${kw} syntax`);
        break;
      }
      default:
        warn(`unknown record ${kw}`);
    }
  });
  return { schematic: sch, warnings };
}

export function parseAsc(text: string): Schematic {
  return parseAscDetailed(text).schematic;
}

/** Serialise in LTspice writer order with LF line endings. */
export function writeAsc(s: Schematic): string {
  const out: string[] = [];
  out.push(`Version ${s.version}`);
  out.push(`SHEET ${s.sheet.n} ${s.sheet.w} ${s.sheet.h}`);
  for (const w of s.wires) out.push(`WIRE ${w.x1} ${w.y1} ${w.x2} ${w.y2}`);
  for (const f of s.flags) {
    out.push(`FLAG ${f.x} ${f.y} ${f.name}`);
    if (f.iopin) out.push(`IOPIN ${f.x} ${f.y} ${f.iopin}`);
  }
  for (const d of s.dataflags) out.push(`DATAFLAG ${d.x} ${d.y} "${d.expr}"`);
  for (const b of s.bustaps) out.push(`BUSTAP ${b.x1} ${b.y1} ${b.x2} ${b.y2}`);
  for (const sym of s.symbols) {
    out.push(`SYMBOL ${sym.name} ${sym.x} ${sym.y} ${sym.orient}`);
    for (const w of sym.windows) out.push(`WINDOW ${w.id} ${w.x} ${w.y} ${w.just} ${w.size}`);
    for (const [k, v] of sym.attrs) out.push(`SYMATTR ${k} ${quoteAttr(v)}`);
  }
  for (const t of s.texts) {
    const prefix = t.kind === "directive" ? "!" : ";";
    out.push(`TEXT ${t.x} ${t.y} ${t.just} ${t.size} ${prefix}${t.text.replace(/\r?\n/g, "\\n")}`);
  }
  for (const type of SHAPE_TYPES) for (const sh of s.shapes) if (sh.type === type) out.push(formatShape(sh));
  return out.join("\n") + "\n";
}
