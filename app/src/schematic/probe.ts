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
import { getAttr, type Point, type Schematic } from "../model/schematic";
import { resultElementName } from "../model/wave";
import { distToSegment, onSegmentInterior, pointKey, rectContainsPoint } from "./geometry";
import type { Scene, SymbolGeom } from "./scene";

export type ProbeTarget =
  | {
      kind: "net";
      net: string;
      /** The wire under the cursor, when the net was hit on a wire body (Alt+click plots its current). */
      wireId?: string;
      /** Where the wire was hit. */
      at?: Point;
    }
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
  let best: { d: number; net: string; wireId: string } | null = null;
  for (const w of scene.sch.wires) {
    const d = distToSegment(p, w.x1, w.y1, w.x2, w.y2);
    const net = nets.itemNet.get(w.id);
    if (net && d <= tol && (!best || d < best.d)) best = { d, net, wireId: w.id };
  }
  if (best) return { kind: "net", net: best.net, wireId: best.wireId, at: { x: p.x, y: p.y } };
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

/** Name of a subcircuit instance as LTspice writes it in current names (`X§U1` → `U1`). */
function subcktName(element: string, instName: string | undefined): string {
  return instName || resultElementName(element);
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
    return pre ? `${pre}(${resultElementName(element)})` : null;
  }
  return null;
}

/** The current probe of a part: `I(R1)` for two-terminal parts, else the terminal nearest the cursor. */
export function currentExpr(element: string, instName: string | undefined, pinNames: string[], pin: number): string | null {
  const letter = element.charAt(0).toUpperCase();
  if (letter !== "X" && !TERMINALS[letter]) return `I(${resultElementName(element)})`;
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
    return v ? `${v.startsWith("-") ? `(${v})` : v}*I(${resultElementName(element)})` : null;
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
export function probeExpr(t: ProbeTarget, alt: boolean, nets: NetMap, scene: Scene, reference: string | null = null): string | null {
  if (t.kind === "net") {
    if (alt && t.wireId) return wireCurrent(scene.sch, scene, nets, t.wireId, t.at)?.expr ?? null;
    return voltageExpr(t.net, reference ?? undefined);
  }
  const g = scene.symbolById.get(t.symbolId);
  const inst = g ? getAttr(g.inst.attrs, "InstName") : undefined;
  const names = nets.pinNames.get(t.symbolId) ?? [];
  if (alt) return powerExpr(t.element, inst, names, nets.pinNets.get(t.symbolId) ?? []);
  return currentExpr(t.element, inst, names, t.pin);
}

// ---------------------------------------------------------------- wire current (Alt+click on a wire)

/** Current flowing out of the net into terminal `pin` of a part, or null if it has no name. */
export function currentInto(element: string, instName: string | undefined, pinNames: string[], pin: number, pinCount: number): string | null {
  const letter = element.charAt(0).toUpperCase();
  if (letter === "X" || TERMINALS[letter]) return terminalCurrent(element, instName, pinNames, pin);
  // Two-terminal elements: SPICE's I(R1) flows into pin 1 and out of pin 2.
  if (pinCount !== 2) return null;
  const name = resultElementName(element);
  return pin === 0 ? `I(${name})` : `-I(${name})`;
}

export interface WireCurrent {
  /** Expression for the current flowing from `from` to `to` along the wire. */
  expr: string;
  from: Point;
  to: Point;
}

function sumExpr(terms: string[], negate: boolean): string | null {
  if (!terms.length) return null;
  const signed = terms.map((t) => {
    const neg = t.startsWith("-") !== negate;
    return { neg, body: t.replace(/^-/, "") };
  });
  return signed.map((t, i) => (t.neg ? "-" : i === 0 ? "" : "+") + t.body).join("");
}

/**
 * The current in a wire, built LTspice style from Kirchhoff's current law:
 * cut the net at the wire (the piece nearest `at` when other wires join it
 * mid-way) and add up the currents flowing into the part terminals on the far
 * side. The arrow runs left to right (or top to bottom); positive current
 * flows that way. Null when the net loops back around the wire, or a net label
 * or ground on both sides carries current out of sight.
 */
export function wireCurrent(sch: Pick<Schematic, "wires" | "flags">, scene: Pick<Scene, "symbols">, nets: NetMap, wireId: string, at?: Point): WireCurrent | null {
  const wire = sch.wires.find((w) => w.id === wireId);
  if (!wire) return null;
  const nodePts = new Map<string, Point>();
  const addPt = (x: number, y: number) => nodePts.set(pointKey(x, y), { x, y });
  for (const w of sch.wires) {
    addPt(w.x1, w.y1);
    addPt(w.x2, w.y2);
  }
  for (const g of scene.symbols) for (const p of g.pins) addPt(p.x, p.y);
  for (const f of sch.flags) addPt(f.x, f.y);
  // Edges: each wire split at the node points on its interior.
  const adj = new Map<string, { edge: string; to: string }[]>();
  const link = (a: string, b: string, edge: string) => {
    adj.set(a, [...(adj.get(a) ?? []), { edge, to: b }]);
    adj.set(b, [...(adj.get(b) ?? []), { edge, to: a }]);
  };
  let probed: { edge: string; a: Point; b: Point } | null = null;
  for (const w of sch.wires) {
    const inner = [...nodePts.values()].filter((p) => onSegmentInterior(p.x, p.y, w.x1, w.y1, w.x2, w.y2));
    const len = Math.hypot(w.x2 - w.x1, w.y2 - w.y1) || 1;
    const t = (p: Point) => Math.hypot(p.x - w.x1, p.y - w.y1) / len;
    const pts = [{ x: w.x1, y: w.y1 }, ...inner.sort((p, q) => t(p) - t(q)), { x: w.x2, y: w.y2 }];
    let bestD = Infinity;
    for (let i = 0; i + 1 < pts.length; i++) {
      const edge = `${w.id}#${i}`;
      link(pointKey(pts[i].x, pts[i].y), pointKey(pts[i + 1].x, pts[i + 1].y), edge);
      if (w.id === wireId) {
        const d = at ? distToSegment(at, pts[i].x, pts[i].y, pts[i + 1].x, pts[i + 1].y) : i;
        if (d < bestD) {
          bestD = d;
          probed = { edge, a: pts[i], b: pts[i + 1] };
        }
      }
    }
  }
  if (!probed) return null;
  // Arrow left to right, or top to bottom.
  let { a: from, b: to } = probed;
  if (to.x < from.x || (to.x === from.x && to.y < from.y)) [from, to] = [to, from];
  const side = (start: Point): Set<string> => {
    const seen = new Set([pointKey(start.x, start.y)]);
    const queue = [pointKey(start.x, start.y)];
    while (queue.length) {
      const k = queue.pop()!;
      for (const n of adj.get(k) ?? []) {
        if (n.edge === probed!.edge || seen.has(n.to)) continue;
        seen.add(n.to);
        queue.push(n.to);
      }
    }
    return seen;
  };
  const far = side(to);
  if (far.has(pointKey(from.x, from.y))) return null; // the net loops around this wire
  const near = side(from);
  const leaks = (pts: Set<string>) => {
    const inside = new Map<string, number>();
    const total = new Map<string, number>();
    for (const f of sch.flags) {
      const n = f.name.toLowerCase();
      total.set(n, (total.get(n) ?? 0) + 1);
      if (pts.has(pointKey(f.x, f.y))) inside.set(n, (inside.get(n) ?? 0) + 1);
    }
    for (const [n, c] of inside) if (c !== total.get(n)) return true;
    return false;
  };
  const terms = (pts: Set<string>): string[] | null => {
    const out: string[] = [];
    for (const g of scene.symbols) {
      g.pins.forEach((p, i) => {
        if (!pts.has(pointKey(p.x, p.y))) return;
        const el = nets.elements.get(g.inst.id);
        const term = el ? currentInto(el, getAttr(g.inst.attrs, "InstName"), nets.pinNames.get(g.inst.id) ?? [], i, g.pins.length) : null;
        out.push(term ?? "\u0000");
      });
    }
    return out.includes("\u0000") ? null : out;
  };
  // Current toward `to` = what flows into the parts on the far side, or minus what flows into the near side.
  if (!leaks(far)) {
    const t = terms(far);
    const expr = t ? sumExpr(t, false) : null;
    if (expr) return { expr, from, to };
  }
  if (!leaks(near)) {
    const t = terms(near);
    const expr = t ? sumExpr(t, true) : null;
    if (expr) return { expr, from, to };
  }
  return null;
}
