/**
 * Operating-point results on the schematic: hovering a net or part shows
 * its DC value, and `.op` data labels (DATAFLAG records) display values in
 * place. Names are matched as the simulator writes them (`V(out)`,
 * `I(R1)`, `Ix(u1:out)`, `V(x1:n1)`), case-insensitively.
 *
 * Pure module.
 */
import type { NetMap } from "../bridge/engine";
import type { DataFlag, Point } from "../model/schematic";
import type { WaveDataset } from "../model/wave";
import { formatEng } from "../util/units";
import { onSegmentInterior } from "./geometry";
import { currentExpr, isGround, type ProbeTarget } from "./probe";
import type { Scene } from "./scene";

/** Lower-case variable name → value (first run of a stepped .op). */
export type OpValues = Map<string, number>;

export function opValuesFrom(ds: WaveDataset): OpValues | null {
  if (ds.analysis !== "op" || !ds.runs.length) return null;
  const run = ds.runs[0];
  const out: OpValues = new Map();
  ds.variables.forEach((v, i) => {
    const col = run.re[i];
    if (col && col.length) out.set(v.name.toLowerCase(), col[0]);
  });
  return out;
}

export function opValue(op: OpValues, name: string): number | undefined {
  return op.get(name.toLowerCase());
}

const unitOf = (name: string) => (/^v\(/i.test(name) ? "V" : /^i[a-z]?\(/i.test(name) ? "A" : "");

export function formatOp(name: string, v: number): string {
  return formatEng(Math.abs(v) < 1e-15 ? 0 : v, unitOf(name), 4);
}

/** Status-bar text for a hovered probe target, or null if there's no value. */
export function opHoverText(op: OpValues, t: ProbeTarget, nets: NetMap, scene: Scene): string | null {
  if (t.kind === "net") {
    if (isGround(t.net)) return "V(0) = 0V (ground)";
    const name = `V(${t.net})`;
    const v = opValue(op, name);
    return v === undefined ? null : `${name} = ${formatOp(name, v)}`;
  }
  const g = scene.symbolById.get(t.symbolId);
  const inst = g?.inst.attrs.find(([k]) => k.toLowerCase() === "instname")?.[1];
  const names = nets.pinNames.get(t.symbolId) ?? [];
  const parts: string[] = [];
  const cur = currentExpr(t.element, inst, names, t.pin);
  if (cur) {
    const v = opValue(op, cur);
    if (v !== undefined) parts.push(`${cur} = ${formatOp(cur, v)}`);
  }
  // Two-terminal parts: also the voltage across and the dissipation.
  const pn = nets.pinNets.get(t.symbolId) ?? [];
  if (pn.length === 2 && cur) {
    const va = isGround(pn[0]) ? 0 : opValue(op, `V(${pn[0]})`);
    const vb = isGround(pn[1]) ? 0 : opValue(op, `V(${pn[1]})`);
    const i = opValue(op, cur);
    if (va !== undefined && vb !== undefined) {
      parts.push(`V = ${formatOp("V(", va - vb)}`);
      if (i !== undefined) parts.push(`P = ${formatEng(Math.abs((va - vb) * i) < 1e-18 ? 0 : (va - vb) * i, "W", 4)}`);
    }
  }
  return parts.length ? parts.join("   ") : null;
}

/** The net at a point: a wire through it, a pin on it, or a label there. */
export function netAt(scene: Pick<Scene, "sch" | "symbols">, nets: NetMap, p: Point): string | null {
  for (const w of scene.sch.wires) {
    const end = (w.x1 === p.x && w.y1 === p.y) || (w.x2 === p.x && w.y2 === p.y);
    if (end || onSegmentInterior(p.x, p.y, w.x1, w.y1, w.x2, w.y2)) {
      const n = nets.itemNet.get(w.id);
      if (n) return n;
    }
  }
  for (const f of scene.sch.flags) if (f.x === p.x && f.y === p.y) return nets.itemNet.get(f.id) ?? null;
  for (const g of scene.symbols) {
    const i = g.pins.findIndex((q) => q.x === p.x && q.y === p.y);
    if (i >= 0) return nets.pinNets.get(g.inst.id)?.[i] || null;
  }
  return null;
}

/**
 * Text of an `.op` data label: an empty expression shows the voltage of the
 * net it sits on; otherwise the named quantity (`I(R1)`, `V(a)`) if the
 * results have it, else the expression itself.
 */
export function dataflagText(op: OpValues | null, scene: Pick<Scene, "sch" | "symbols">, nets: NetMap | null, d: DataFlag): string {
  const expr = d.expr.trim();
  if (!op) return expr || "◇";
  if (!expr) {
    const net = nets ? netAt(scene, nets, d) : null;
    if (!net) return "◇";
    if (isGround(net)) return "0V";
    const v = opValue(op, `V(${net})`);
    return v === undefined ? "?" : formatOp("V(", v);
  }
  const v = opValue(op, expr);
  return v === undefined ? expr : `${expr} = ${formatOp(expr, v)}`;
}
