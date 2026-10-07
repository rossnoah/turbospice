/**
 * TEMPORARY: LTspice `.asy` symbol reader in TypeScript.
 *
 * Stand-in for the Rust crate `tspice-schematic` until the engine bridge can
 * parse symbols. Delete once that lands. Format reference:
 * re/docs/formats/asy.md.
 */
import type { AttrWindow, Shape, SymbolDef, SymbolPin, SymbolText } from "../model/schematic";
import { parseShape, splitHead, unquoteAttr } from "./asc";

export interface AsyParseResult {
  symbol: SymbolDef;
  warnings: string[];
}

const int = (s: string | undefined): number => {
  const v = Number.parseInt(s ?? "", 10);
  return Number.isFinite(v) ? v : 0;
};

export function parseAsyDetailed(text: string, name = "", source?: string): AsyParseResult {
  const warnings: string[] = [];
  const shapes: Shape[] = [];
  const texts: SymbolText[] = [];
  const windows: AttrWindow[] = [];
  const attrs: [string, string][] = [];
  const pins: SymbolPin[] = [];
  let type: SymbolDef["type"] = "CELL";
  let pin: SymbolPin | null = null;
  const lines = text.replace(/^\uFEFF/, "").split(/\r\n|\r|\n/);
  lines.forEach((raw, idx) => {
    const line = raw.replace(/\s+$/, "");
    if (line === "") return;
    const tok = line.split(" ");
    const kw = tok[0];
    switch (kw) {
      case "Version":
        break;
      case "SymbolType":
        type = (tok[1] ?? "").toUpperCase() === "BLOCK" ? "BLOCK" : "CELL";
        break;
      case "LINE":
      case "RECTANGLE":
      case "CIRCLE":
      case "ARC": {
        const s = parseShape(kw, tok);
        if (s) shapes.push(s);
        else warnings.push(`line ${idx + 1}: ${kw} syntax`);
        break;
      }
      case "TEXT": {
        const { head, rest } = splitHead(raw, 5);
        texts.push({ x: int(head[1]), y: int(head[2]), just: head[3] ?? "Left", size: int(head[4]), text: rest.replace(/\\n/g, "\n") });
        break;
      }
      case "WINDOW":
        windows.push({ id: int(tok[1]), x: int(tok[2]), y: int(tok[3]), just: tok[4] ?? "Left", size: tok[5] ? int(tok[5]) : 2 });
        break;
      case "SYMATTR": {
        const { head, rest } = splitHead(raw, 2);
        const value = unquoteAttr(rest.trim() === "" ? "" : rest);
        const i = attrs.findIndex(([k]) => k.toLowerCase() === head[1].toLowerCase());
        if (i >= 0) attrs[i] = [head[1], value];
        else attrs.push([head[1], value]);
        break;
      }
      case "PIN":
        pin = { x: int(tok[1]), y: int(tok[2]), just: tok[3] ?? "NONE", offset: tok[4] ? int(tok[4]) : 8, name: "", order: pins.length + 1 };
        pins.push(pin);
        break;
      case "PINATTR": {
        if (!pin) {
          warnings.push(`line ${idx + 1}: PINATTR without PIN`);
          break;
        }
        const { head, rest } = splitHead(raw, 2);
        if (head[1] === "PinName") pin.name = rest;
        else if (head[1] === "SpiceOrder") pin.order = int(rest);
        break;
      }
      default:
        warnings.push(`line ${idx + 1}: unknown record ${kw}`);
    }
  });
  return { symbol: { name, type, shapes, texts, windows, attrs, pins, source }, warnings };
}

export function parseAsy(text: string, name = "", source?: string): SymbolDef {
  return parseAsyDetailed(text, name, source).symbol;
}
