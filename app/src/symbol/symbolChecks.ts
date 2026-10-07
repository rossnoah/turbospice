/**
 * Symbol editor checks (Problems panel and canvas markers while a `.asy` is
 * open): pin count for the SPICE prefix, pins off the 16-unit grid, missing
 * or duplicate pin names and netlist positions, block symbols carrying
 * attributes, and subcircuit symbols without a subcircuit name.
 */
import { GRID, type Schematic } from "../model/schematic";
import type { Problem } from "../schematic/diagnostics";

/** Allowed pin counts per SPICE letter (LTspice element syntax). */
const PIN_COUNTS: Record<string, number[]> = {
  R: [2],
  C: [2],
  L: [2],
  V: [2],
  I: [2],
  D: [2],
  B: [2],
  F: [2],
  H: [2],
  W: [2],
  E: [2, 4],
  G: [2, 4],
  S: [4],
  T: [4],
  O: [4],
  U: [3],
  Z: [3],
  J: [3],
  Q: [3, 4, 5],
  M: [3, 4],
  K: [0],
};

const attr = (s: Schematic, key: string) => s.symbol?.attrs.findLast((a) => a.key.toLowerCase() === key.toLowerCase())?.value ?? "";

export function symbolProblems(s: Schematic): Problem[] {
  if (!s.symbol) return [];
  const out: Problem[] = [];
  const add = (key: string, severity: Problem["severity"], message: string, ids: string[] = [], at: Problem["at"] = null) =>
    out.push({ key: `sym:${key}`, kind: "symbol-check", severity, message, ids, at });
  const pins = s.flags.filter((f) => f.pin);
  const type = s.symbol.type.toUpperCase();
  const prefix = attr(s, "Prefix").trim();
  const letter = prefix[0]?.toUpperCase() ?? "";

  if (type === "BLOCK" && !prefix) {
    const extra = s.symbol.attrs.filter((a) => a.value.trim() && !/^description$/i.test(a.key));
    if (extra.length) add("block-attrs", "warning", `A block symbol for a sheet takes no attributes; ${extra.map((a) => a.key).join(", ")} would make it a library part. Remove them, or set Prefix X and a subcircuit name.`);
  } else if (!prefix && pins.length) {
    add("no-prefix", "warning", "No Prefix: parts using this symbol won't be netlisted. Set Prefix (R, C, X…) in Edit Symbol Attributes.");
  }
  if (letter === "X" && !attr(s, "Value").trim() && !attr(s, "SpiceModel").trim() && !attr(s, "Value2").trim()) {
    add("no-subckt", "warning", "Prefix X but no subcircuit name: set Value (or SpiceModel) to the .subckt name.");
  }
  const allowed = PIN_COUNTS[letter];
  if (allowed && !allowed.includes(pins.length)) {
    add("pin-count", "error", `Prefix ${letter} needs ${allowed.join(" or ")} pin${allowed.length === 1 && allowed[0] === 1 ? "" : "s"}, but the symbol has ${pins.length}.`);
  }
  if (letter === "X" && !pins.length) add("no-pins", "warning", "A subcircuit symbol needs at least one pin.");

  const names = new Map<string, string[]>();
  const orders = new Map<number, string[]>();
  for (const f of pins) {
    const at = { x: f.x, y: f.y };
    if (!f.name.trim()) add(`noname:${f.id}`, "error", "A pin has no name.", [f.id], at);
    else {
      const k = f.name.toLowerCase();
      names.set(k, [...(names.get(k) ?? []), f.id]);
      if (/[()]/.test(f.name)) add(`paren:${f.id}`, "info", `Pin ${f.name}: names with parentheses are left out of the netlist's pin list.`, [f.id], at);
      if (/\s/.test(f.name)) add(`space:${f.id}`, "warning", `Pin "${f.name}" contains spaces.`, [f.id], at);
    }
    if (f.x % GRID !== 0 || f.y % GRID !== 0) add(`grid:${f.id}`, "warning", `Pin ${f.name || "?"} is off the ${GRID}-unit grid (${f.x}, ${f.y}); wires can't reach it.`, [f.id], at);
    const o = f.pin!.order;
    orders.set(o, [...(orders.get(o) ?? []), f.id]);
  }
  for (const [k, ids] of names) if (ids.length > 1) add(`dupname:${k}`, "error", `${ids.length} pins are named ${pins.find((p) => p.id === ids[0])!.name}.`, ids);
  for (const [o, ids] of orders) if (ids.length > 1) add(`duporder:${o}`, "error", `${ids.length} pins share netlist position ${o} (SpiceOrder). Use View › Pin Order to fix.`, ids);
  if (pins.length && letter !== "A") {
    const max = Math.max(...orders.keys());
    const gaps: number[] = [];
    for (let i = 1; i <= max; i++) if (!orders.has(i)) gaps.push(i);
    if (gaps.length) add("gaps", "warning", `Netlist positions ${gaps.join(", ")} have no pin; they will be netlisted as missing pins.`);
  }
  return out;
}
