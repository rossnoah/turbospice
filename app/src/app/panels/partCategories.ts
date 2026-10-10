/**
 * Groups library symbols into the Components panel's categories (Passives,
 * Sources, Semiconductors, Op amps…), with friendly tile names and a
 * curated order inside each category. Pure module.
 */
const TOP: Record<string, string> = {};
/** Curated position within a category (lower first); others follow by name. */
const ORDER: Record<string, number> = {};
const put = (cat: string, names: string) =>
  names.split(" ").forEach((n, i) => {
    TOP[n] = cat;
    ORDER[n] = i;
  });
put("Passives", "res res2 cap polcap ind ind2 ferritebead ferritebead2 xtal");
put("Sources", "voltage current bv bi bi2 e e2 g g2 f h load load2 battery");
put("Semiconductors", "diode schottky zener led varactor tvsdiode npn pnp nmos pmos njf pjf nmos4 pmos4 npn2 pnp2 npn3 npn4 pnp4 lpnp mesfet");
put("Switches", "sw csw");
put("Lines", "tline ltline");
// Event-driven logic (library/sym/Logic): sources first, then gates, storage, bridges.
put("Logic", "clock tie0 tie1 and2 nand2 or2 nor2 xor2 not buffer tristate mux2 dff dffr tff counter4 d2a a2d dac4 adc4");

/** Tile captions for the built-in symbols (the symbol name stays in the tooltip). */
export const LABELS: Readonly<Record<string, string>> = {
  res: "Resistor",
  res2: "Resistor (alt)",
  cap: "Capacitor",
  polcap: "Polarized cap",
  ind: "Inductor",
  ind2: "Inductor (dot)",
  ferritebead: "Ferrite bead",
  ferritebead2: "Bead (alt)",
  xtal: "Crystal",
  voltage: "Voltage",
  current: "Current",
  bv: "B voltage",
  bi: "B current",
  bi2: "B current 2",
  e: "VCVS (E)",
  e2: "VCVS (E) alt",
  g: "VCCS (G)",
  g2: "VCCS (G) alt",
  f: "CCCS (F)",
  h: "CCVS (H)",
  load: "Load (sink)",
  load2: "Load (source)",
  battery: "Battery",
  diode: "Diode",
  schottky: "Schottky",
  zener: "Zener",
  led: "LED",
  varactor: "Varactor",
  tvsdiode: "TVS diode",
  npn: "NPN",
  pnp: "PNP",
  npn2: "NPN (alt)",
  pnp2: "PNP (alt)",
  npn3: "NPN 3",
  npn4: "NPN 4-pin",
  pnp4: "PNP 4-pin",
  lpnp: "Lateral PNP",
  nmos: "NMOS",
  pmos: "PMOS",
  nmos4: "NMOS 4-pin",
  pmos4: "PMOS 4-pin",
  njf: "N-JFET",
  pjf: "P-JFET",
  mesfet: "MESFET",
  sw: "V switch",
  csw: "I switch",
  tline: "T-line",
  ltline: "Lossy line",
  opamp: "Op amp",
  opamp2: "Op amp (5-pin)",
  universalopamp2: "Universal op amp",
  clock: "Clock",
  tie0: "Logic 0",
  tie1: "Logic 1",
  and2: "AND",
  nand2: "NAND",
  or2: "OR",
  nor2: "NOR",
  xor2: "XOR",
  not: "NOT",
  buffer: "Buffer",
  tristate: "Tri-state buffer",
  mux2: "Mux 2:1",
  dff: "D flop",
  dffr: "D flop, reset",
  tff: "T flop",
  counter4: "Counter 4-bit",
  d2a: "Logic to analog",
  a2d: "Analog to logic",
  dac4: "DAC 4-bit",
  adc4: "ADC 4-bit",
};

const FOLDERS: Record<string, string> = {
  opamps: "Op amps",
  comparators: "Comparators",
  switches: "Switches",
  digital: "Digital",
  logic: "Logic",
  specialfunctions: "Special functions",
  misc: "Misc",
  optos: "Optos",
  references: "References",
  adc: "Data converters",
  dac: "Data converters",
};

/** Display order; other folders follow alphabetically. */
export const CATEGORY_ORDER = ["Passives", "Sources", "Semiconductors", "Op amps", "Comparators", "Switches", "Lines", "Logic", "Digital", "Special functions", "Data converters", "References", "Optos", "Misc"];

export function categoryOf(folder: string, bare: string): string {
  const f = folder.toLowerCase().split(/[\\/]+/)[0] ?? "";
  if (!f) return TOP[bare.toLowerCase()] ?? "Misc";
  return FOLDERS[f] ?? folder.split(/[\\/]+/)[0];
}

export function compareCategories(a: string, b: string): number {
  const ia = CATEGORY_ORDER.indexOf(a);
  const ib = CATEGORY_ORDER.indexOf(b);
  if (ia >= 0 || ib >= 0) return (ia < 0 ? 999 : ia) - (ib < 0 ? 999 : ib);
  return a.localeCompare(b);
}

/** The caption under a tile: a friendly name for well-known symbols, else the symbol's own name. */
export function tileLabel(bare: string): string {
  return LABELS[bare.toLowerCase()] ?? bare;
}

/** Order of tiles within a category: curated first, then by name. */
export function compareTiles(a: string, b: string): number {
  const ia = ORDER[a.toLowerCase()];
  const ib = ORDER[b.toLowerCase()];
  if (ia !== undefined || ib !== undefined) return (ia ?? 999) - (ib ?? 999);
  return a.localeCompare(b, undefined, { numeric: true, sensitivity: "base" });
}
