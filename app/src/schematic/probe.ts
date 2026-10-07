/**
 * Probing from the schematic (LTspice's core results interaction): what is
 * under the cursor, and which waveform expression it plots.
 *
 * - a wire, net label or pin end: `V(net)`;
 * - a part body: its current, `I(R1)` (`Ic(Q1)`, `Id(M1)`, `Ix(U1:OUT)` for
 *   the terminal nearest the click on multi-terminal parts);
 * - Alt on a part: its dissipated power, `V(a,b)*I(R1)`, or Σ V(pin)·I(pin);
 * - a drag from one net to another: `V(a,b)`.
 *
 * Net and element names come from the Rust netlister's connectivity
 * (`NetMap`), so they match the names in the simulator's `.raw` output.
 *
 * Pure module (no DOM).
 */
import type { NetMap } from "../bridge/engine";
import { getAttr, type Point } from "../model/schematic";
import { distToSegment, rectContainsPoint } from "./geometry";
import type { Scene, SymbolGeom } from "./scene";

export type ProbeTarget =
  | { kind: "net"; net: string }
  | {
      kind: "part";
      symbolId: string;
      /** SPICE element name (`R1`, `X§U1`). */
      element: string;
      /** Index (file pin order) of the pin nearest the cursor. */
      pin: number;
    };

/** Ground can't be plotted on its own. */
export const isGround = (net: string): boolean => net === "0";

/** What a probe at `p` would hit (`tol` in schematic units). */
export function probeTargetAt(scene: Scene, nets: NetMap, p: Point, tol: number): ProbeTarget | null {
  // Pin ends first: they are small and sit on top of bodies and wires.
  for (const g of scene.symbols) {
    const pn = nets.pinNets.get(g.inst.id);
    if (!pn) continue;
    for (let i = 0; i < g.pins.length; i++) {
      const q = g.pins[i];
      if (Math.hypot(q.x - p.x, q.y - p.y) <= tol && pn[i]) return { kind: "net", net: pn[i] };
    }
  }
  for (const f of scene.flags) {
    if (rectContainsPoint(f.box, p, tol / 2)) {
      const net = nets.itemNet.get(f.flag.id);
      if (net) return { kind: "net", net };
    }
  }
  let best: { d: number; net: string } | null = null;
  for (const w of scene.sch.wires) {
    const d = distToSegment(p, w.x1, w.y1, w.x2, w.y2);
    const net = nets.itemNet.get(w.id);
    if (net && d <= tol && (!best || d < best.d)) best = { d, net };
  }
  if (best) return { kind: "net", net: best.net };
  for (let i = scene.symbols.length - 1; i >= 0; i--) {
    const g = scene.symbols[i];
    const element = nets.elements.get(g.inst.id);
    if (!element) continue;
    if (rectContainsPoint(g.body, p, tol / 2)) return { kind: "part", symbolId: g.inst.id, element, pin: nearestPin(g, p) };
  }
  return null;
}

function nearestPin(g: SymbolGeom, p: Point): number {
  let best = 0;
  let bd = Infinity;
  g.pins.forEach((q, i) => {
    const d = Math.hypot(q.x - p.x, q.y - p.y);
    if (d < bd) {
      bd = d;
      best = i;
    }
  });
  return best;
}

/** `V(a)`, `V(a,b)` or `-V(b)`; null when both ends are ground or the same net. */
export function voltageExpr(a: string, b?: string): string | null {
  if (b === undefined || isGround(b)) return isGround(a) ? null : `V(${a})`;
  if (a === b) return null;
  if (isGround(a)) return `-V(${b})`;
  return `V(${a},${b})`;
}

/** Terminal-current prefixes of multi-terminal primitives, by pin name. */
const TERMINALS: Record<string, Record<string, string>> = {
  Q: { c: "Ic", b: "Ib", e: "Ie", s: "Is" },
  M: { d: "Id", g: "Ig", s: "Is", b: "Ib" },
  J: { d: "Id", g: "Ig", s: "Is" },
  Z: { d: "Id", g: "Ig", s: "Is" },
};

/** Name of the element as LTspice writes it in current names (`R§x` → `R§x`, `X§U1` → `U1`). */
function subcktName(element: string, instName: string | undefined): string {
  return instName || element.replace(/^X§/i, "");
}

/** Current into terminal `pin` of a part, as an expression; null if unknown. */
export function terminalCurrent(element: string, instName: string | undefined, pinNames: string[], pin: number): string | null {
  const letter = element.charAt(0).toUpperCase();
  if (letter === "X") {
    const name = pinNames[pin];
    return name ? `Ix(${subcktName(element, instName)}:${name})` : null;
  }
  const table = TERMINALS[letter];
  if (table) {
    const pre = table[(pinNames[pin] ?? "").toLowerCase()];
    return pre ? `${pre}(${element})` : null;
  }
  return null;
}

/** The current probe of a part: `I(R1)` for two-terminal parts, else the terminal nearest the cursor. */
export function currentExpr(element: string, instName: string | undefined, pinNames: string[], pin: number): string | null {
  const letter = element.charAt(0).toUpperCase();
  if (letter !== "X" && !TERMINALS[letter]) return `I(${element})`;
  return terminalCurrent(element, instName, pinNames, pin);
}

/**
 * Instantaneous power dissipated in a part: `V(a,b)*I(R1)` for two-terminal
 * parts, Σ V(pin)·I(pin) over the terminals otherwise (ground terms dropped).
 */
export function powerExpr(element: string, instName: string | undefined, pinNames: string[], pinNets: string[]): string | null {
  const letter = element.charAt(0).toUpperCase();
  if (letter !== "X" && !TERMINALS[letter]) {
    if (pinNets.length !== 2) return null;
    const v = voltageExpr(pinNets[0], pinNets[1]);
    return v ? `${v.startsWith("-") ? `(${v})` : v}*I(${element})` : null;
  }
  const terms: string[] = [];
  pinNets.forEach((net, i) => {
    if (!net || isGround(net)) return;
    const cur = terminalCurrent(element, instName, pinNames, i);
    if (cur) terms.push(`V(${net})*${cur}`);
  });
  return terms.length ? terms.join("+") : null;
}

/** The expression a click plots (Alt = power for parts). */
export function probeExpr(t: ProbeTarget, alt: boolean, nets: NetMap, scene: Scene): string | null {
  if (t.kind === "net") return voltageExpr(t.net);
  const g = scene.symbolById.get(t.symbolId);
  const inst = g ? getAttr(g.inst.attrs, "InstName") : undefined;
  const names = nets.pinNames.get(t.symbolId) ?? [];
  if (alt) return powerExpr(t.element, inst, names, nets.pinNets.get(t.symbolId) ?? []);
  return currentExpr(t.element, inst, names, t.pin);
}
