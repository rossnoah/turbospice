/**
 * Groups library symbols into the Components panel's categories (Passives,
 * Sources, Semiconductors, Op amps…). Pure module.
 */
const TOP: Record<string, string> = {};
const put = (cat: string, names: string) => names.split(" ").forEach((n) => (TOP[n] = cat));
put("Passives", "res res2 cap polcap ind ind2 ferritebead ferritebead2 xtal load load2");
put("Sources", "voltage current bv bi bi2 e e2 f g g2 h battery");
put("Semiconductors", "diode zener schottky led varactor tvsdiode npn npn2 npn3 npn4 pnp pnp2 pnp4 lpnp nmos nmos4 pmos pmos4 njf pjf mesfet");
put("Switches", "sw csw");
put("Lines", "tline ltline");

const FOLDERS: Record<string, string> = {
  opamps: "Op amps",
  comparators: "Comparators",
  switches: "Switches",
  digital: "Digital",
  specialfunctions: "Special functions",
  misc: "Misc",
  optos: "Optos",
  references: "References",
  adc: "Data converters",
  dac: "Data converters",
};

/** Display order; other folders follow alphabetically. */
export const CATEGORY_ORDER = ["Passives", "Sources", "Semiconductors", "Op amps", "Comparators", "Switches", "Lines", "Digital", "Special functions", "Data converters", "References", "Optos", "Misc"];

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
