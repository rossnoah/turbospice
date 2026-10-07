/**
 * The netlist line a symbol's first instance would produce, for the symbol
 * attribute editor's preview. Mirrors the netlister's field rules
 * (tspice-schematic netlist.rs): `<name> <nodes in SpiceOrder> SpiceModel
 * Value Value2 SpiceLine SpiceLine2`, empty fields skipped; X parts named
 * `X§<inst>`; Value is display-only when Value2 names the part; a hierarchical
 * block netlists as `X§X1 … <sheet>`. Nodes are shown as `N(pin)`.
 */

export interface PreviewInput {
  type: string;
  attrs: { key: string; value: string }[];
  /** Pin names in netlist order. */
  pins: string[];
  /** Sheet name for a hierarchical block (the symbol's file name). */
  name?: string;
}

/** Common SPICE prefixes for the picker. */
export const PREFIXES: { prefix: string; label: string }[] = [
  { prefix: "R", label: "Resistor" },
  { prefix: "C", label: "Capacitor" },
  { prefix: "L", label: "Inductor" },
  { prefix: "D", label: "Diode" },
  { prefix: "Q", label: "Bipolar transistor" },
  { prefix: "M", label: "MOSFET" },
  { prefix: "J", label: "JFET" },
  { prefix: "V", label: "Voltage source" },
  { prefix: "I", label: "Current source" },
  { prefix: "E", label: "Voltage-controlled voltage source" },
  { prefix: "G", label: "Voltage-controlled current source" },
  { prefix: "F", label: "Current-controlled current source" },
  { prefix: "H", label: "Current-controlled voltage source" },
  { prefix: "B", label: "Behavioral source" },
  { prefix: "S", label: "Voltage-controlled switch" },
  { prefix: "W", label: "Current-controlled switch" },
  { prefix: "T", label: "Transmission line" },
  { prefix: "X", label: "Subcircuit" },
  { prefix: "A", label: "Special function (digital)" },
];

export function netlistLinePreview(p: PreviewInput): { line: string; lib: string | null } {
  const get = (k: string) => p.attrs.findLast((a) => a.key.toLowerCase() === k.toLowerCase())?.value.trim() ?? "";
  const prefix = get("Prefix");
  const nodes = p.pins.map((n) => `N(${n || "?"})`);
  if (!prefix) {
    if (p.type.toUpperCase() === "BLOCK") return { line: ["X§X1", ...nodes, p.name || "<sheet>"].join(" "), lib: null };
    return { line: "(not netlisted: no Prefix)", lib: null };
  }
  const letter = prefix[0].toUpperCase();
  const stem = get("InstName") || prefix;
  const inst = `${/\d$/.test(stem) ? stem : `${stem}1`}`;
  const name = letter === "X" || !inst.toUpperCase().startsWith(letter) ? `${letter}§${inst}` : inst;
  const v2 = get("Value2");
  const value = get("Value");
  const modelFile = get("ModelFile");
  const isX = letter === "X";
  const namesPart = !!v2 && !!value && value.toLowerCase() === (v2.split(/\s+/)[0] ?? "").toLowerCase();
  const spiceModelIsFile = isX && !!v2 && !!get("SpiceModel") && !modelFile;
  const locked = isX && (namesPart || spiceModelIsFile);
  const fields: string[] = [];
  for (const k of ["SpiceModel", "Value", "Value2", "SpiceLine", "SpiceLine2"]) {
    if ((k === "SpiceModel" && spiceModelIsFile) || (k === "Value" && locked)) continue;
    const v = get(k);
    if (v) fields.push(v.split(/\s+/).join(" "));
  }
  const lib = modelFile || (spiceModelIsFile ? get("SpiceModel") : "");
  return { line: [name, ...nodes, ...fields].join(" "), lib: lib ? `.lib ${lib}` : null };
}
