/**
 * "Create Symbol" for a `.subckt` in a model library: a box with one pin per
 * port, netlisting against the subcircuit through `ModelFile`.
 *
 * Attributes: `Prefix X`, `Value` = subcircuit name (the netlister writes it
 * after the nodes), `ModelFile` = the library's file name (base name only;
 * the simulator finds it next to the schematic or on the library search
 * path), `SpiceLine` = the declared parameters with their defaults (editable
 * per instance), and a `Description`. Pins carry the port names with
 * SpiceOrder 1..n in port order: the first half down the left side, the rest
 * down the right side, each top to bottom.
 */
import { emptySymbolDoc, symbolToRust } from "../model/interop";
import type { RsSymbol } from "../model/rs";
import { GRID, newId, type Schematic } from "../model/schematic";
import type { SubcktInfo } from "../bridge/netlistTools";

const PITCH = 2 * GRID;
const ADVANCE = 0.62;
const PIN_EM = 16.5 * 0.8;
const NAME_EM = 16.5;
const snapUp = (v: number, step: number) => Math.ceil(v / step) * step;

/** `SpiceLine` for a subcircuit's declared parameters (`gain=10 rout=1k`). */
export function paramsLine(s: Pick<SubcktInfo, "params">): string {
  return s.params.map((p) => `${p.name}=${p.default}`).join(" ");
}

/** The symbol document (editing model) for subcircuit `s` from library file `modelFile`. */
export function subcktSymbolDoc(s: SubcktInfo, modelFile: string): Schematic {
  const n = s.ports.length;
  const nLeft = Math.ceil(n / 2);
  const left = s.ports.slice(0, nLeft);
  const right = s.ports.slice(nLeft);
  const rows = Math.max(left.length, right.length, 1);
  const labelW = (list: string[]) => Math.max(0, ...list.map((p) => p.length * ADVANCE * PIN_EM));
  const nameW = s.name.length * ADVANCE * NAME_EM;
  const w = Math.max(6 * GRID, snapUp(Math.max(labelW(left) + labelW(right) + 4 * GRID, nameW + 2 * GRID), 2 * GRID));
  const h = (rows + 1) * PITCH;

  const doc = emptySymbolDoc("CELL");
  doc.shapes.push({ id: newId("g"), type: "RECTANGLE", width: "Normal", pts: [0, 0, w, h] });
  doc.texts.push(
    { id: newId("t"), x: w / 2, y: -8, just: "Bottom", size: 2, kind: "comment", text: "", window: 0 },
    { id: newId("t"), x: w / 2, y: h + 8, just: "Top", size: 2, kind: "comment", text: "", window: 3 },
  );
  let order = 0;
  const place = (list: string[], x: number, just: string) =>
    list.forEach((name, i) => {
      order += 1;
      doc.flags.push({ id: newId("p"), x, y: (i + 1) * PITCH, name, pin: { just, offset: 8, order } });
    });
  place(left, 0, "LEFT");
  place(right, w, "RIGHT");
  const params = paramsLine(s);
  const desc = s.description?.trim() || `Subcircuit ${s.name} from ${modelFile}`;
  doc.symbol!.attrs = [
    { key: "Prefix", value: "X" },
    { key: "Value", value: s.name },
    ...(params ? [{ key: "SpiceLine", value: params }] : []),
    { key: "ModelFile", value: modelFile },
    { key: "Description", value: desc.length > 120 ? `${desc.slice(0, 117)}…` : desc },
  ];
  return doc;
}

/** As an `.asy` document. */
export function subcktSymbol(s: SubcktInfo, modelFile: string): RsSymbol {
  return symbolToRust(subcktSymbolDoc(s, modelFile));
}

/** A file name for the symbol: the subcircuit name with characters invalid in file names replaced. */
export function symbolFileName(name: string): string {
  return `${name.replace(/[<>:"/\\|?*\s]+/g, "_")}.asy`;
}
