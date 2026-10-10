/**
 * Live schematic checks: problems found while editing, before a run.
 *
 * Pure analysis over the editing model and its Scene, plus two optional
 * asynchronous inputs: the engine's net map (for label-merged nets) and the
 * model names known from the LTspice component databases. Everything here is
 * synchronous and side-effect free so it can be unit-tested; the controller
 * side (debouncing, fetching the async inputs) is in liveDiagnostics.ts.
 */
import type { NetMap, RunDiagnostic } from "../bridge/engine";
import { getAttr, type Point, type Schematic, type SymbolDef, type SymbolInstance } from "../model/schematic";
import { resolveCommand, spiceCatalog } from "../netlist/spiceAssist";
import { pointKey } from "./geometry";
import type { Scene, SymbolGeom } from "./scene";

export type Severity = "error" | "warning" | "info";

export type ProblemKind =
  | "unconnected-pin"
  | "dangling-wire"
  | "floating-net"
  | "single-pin-net"
  | "no-ground"
  | "missing-symbol"
  | "missing-model"
  | "unknown-command"
  | "unknown-option"
  | "no-analysis"
  | "multiple-analyses"
  | "duplicate-name"
  | "simulation"
  /** Hierarchical blocks: symbol pins vs sheet ports (hierDiagnostics.ts). */
  | "hierarchy"
  /** Symbol editor checks (symbol/symbolChecks.ts). */
  | "symbol-check";

export type ProblemCategory = "Connectivity" | "Symbols" | "Models" | "Directives" | "Names" | "Simulation" | "Hierarchy";

export interface Problem {
  /** Stable key (same problem on the same items keeps its key across runs). */
  key: string;
  kind: ProblemKind;
  severity: Severity;
  message: string;
  /** Editing-model ids of the items involved. */
  ids: string[];
  /** Where to draw the marker / pan to, in world coordinates; null = schematic-wide. */
  at: Point | null;
  /** A one-click repair offered next to the problem. */
  fix?: { label: string; run: () => void | Promise<void> };
}

/** Device letters whose instances need a model card. */
export type ModelLetter = "D" | "Q" | "M" | "J";

/** Lower-case model names known per device letter (component databases). */
export type ModelDb = Partial<Record<ModelLetter, ReadonlySet<string>>>;

export interface DiagnosticsInput {
  sch: Schematic;
  scene: Scene;
  /** Engine connectivity; label-based net checks are skipped without it. */
  nets?: NetMap | null;
  /**
   * Known model names per letter; a letter without a set skips the
   * missing-model check for it (e.g. while the databases are loading).
   */
  models?: ModelDb | null;
}

export const SEVERITY_ORDER: Record<Severity, number> = { error: 0, warning: 1, info: 2 };

export function problemCategory(kind: ProblemKind): ProblemCategory {
  switch (kind) {
    case "missing-symbol":
    case "symbol-check":
      return "Symbols";
    case "hierarchy":
      return "Hierarchy";
    case "missing-model":
      return "Models";
    case "unknown-command":
    case "unknown-option":
    case "no-analysis":
    case "multiple-analyses":
      return "Directives";
    case "simulation":
      return "Simulation";
    case "duplicate-name":
      return "Names";
    default:
      return "Connectivity";
  }
}

// ---------------------------------------------------------------- directive helpers

/** Analyses: a run performs exactly one of these. */
const ANALYSES = new Set([".tran", ".ac", ".dc", ".op", ".noise", ".tf"]);

/** Dot commands LTspice accepts that the catalog doesn't describe. */
const EXTRA_COMMANDS = new Set([".endl", ".ferret", ".endmachine", ".state", ".rule", ".output", ".opt", ".hdl"]);

const OPTION_NAMES = new Set(spiceCatalog.options.map((o) => o.name.toLowerCase()));
const COMMAND_NAMES = spiceCatalog.dotCommands.flatMap((c) => [c.name, ...c.aliases]);

/** Model type names that are valid as a bare model name (default parameters). */
const DEFAULT_MODELS = new Set(spiceCatalog.modelTypes.flatMap((m) => [m.type, ...m.aliases]).map((n) => n.toLowerCase()));

/** Edit distance counting a swap of adjacent letters as one edit (typos like `.tarn`). */
function editDistance(a: string, b: string): number {
  const d: number[][] = Array.from({ length: a.length + 1 }, (_, i) => Array.from({ length: b.length + 1 }, (_, j) => (i === 0 ? j : j === 0 ? i : 0)));
  for (let i = 1; i <= a.length; i++) {
    for (let j = 1; j <= b.length; j++) {
      const cost = a[i - 1] === b[j - 1] ? 0 : 1;
      d[i][j] = Math.min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + cost);
      if (i > 1 && j > 1 && a[i - 1] === b[j - 2] && a[i - 2] === b[j - 1]) d[i][j] = Math.min(d[i][j], d[i - 2][j - 2] + 1);
    }
  }
  return d[a.length][b.length];
}

/** The closest name within a small edit distance, for "did you mean" hints. */
function closest(word: string, names: Iterable<string>): string | undefined {
  let best: string | undefined;
  let bestD = Infinity;
  for (const n of names) {
    const d = editDistance(word, n);
    if (d < bestD) {
      best = n;
      bestD = d;
    }
  }
  return bestD <= Math.max(1, Math.floor(word.length / 3)) ? best : undefined;
}

/** Physical directive lines that are SPICE statements (continuations folded in). */
function statements(text: string): string[] {
  const out: string[] = [];
  for (const raw of text.split("\n")) {
    const line = raw.trim();
    if (!line || line.startsWith("*") || line.startsWith(";")) continue;
    if (line.startsWith("+")) {
      if (out.length) out[out.length - 1] += ` ${line.slice(1)}`;
      continue;
    }
    out.push(line);
  }
  return out;
}

/** Remove a trailing `;` comment (outside braces and quotes). */
function stripComment(line: string): string {
  let depth = 0;
  let quote = false;
  for (let i = 0; i < line.length; i++) {
    const ch = line[i];
    if (ch === '"') quote = !quote;
    else if (!quote && ch === "{") depth++;
    else if (!quote && ch === "}") depth = Math.max(0, depth - 1);
    else if (!quote && depth === 0 && ch === ";") return line.slice(0, i);
  }
  return line;
}

/** Option names written on a `.options` line (`name=value`, `name = value` or a bare flag). */
export function optionNames(rest: string): string[] {
  const norm = stripComment(rest).replace(/\s*=\s*/g, "=");
  const names: string[] = [];
  for (const tok of norm.split(/\s+/)) {
    if (!tok) continue;
    const name = tok.split("=")[0];
    if (/^[A-Za-z_][\w]*$/.test(name)) names.push(name);
  }
  return names;
}

// ---------------------------------------------------------------- model helpers

const TWO_LETTER: Record<string, ModelLetter> = { QN: "Q", QP: "Q", MN: "M", MP: "M", JN: "J", JP: "J" };

function attrOf(inst: SymbolInstance, def: SymbolDef | null | undefined, key: string): string | undefined {
  const v = getAttr(inst.attrs, key);
  if (v !== undefined && v !== "") return v;
  return def ? getAttr(def.attrs, key) : undefined;
}

/** The device letter (D/Q/M/J) of an instance that needs a model, if any. */
export function modelLetter(inst: SymbolInstance, def: SymbolDef | null | undefined): ModelLetter | null {
  const prefix = (attrOf(inst, def, "Prefix") ?? getAttr(inst.attrs, "InstName")?.charAt(0) ?? "").toUpperCase();
  if (TWO_LETTER[prefix]) return TWO_LETTER[prefix];
  const c = prefix.charAt(0);
  return prefix.length === 1 && (c === "D" || c === "Q" || c === "M" || c === "J") ? c : null;
}

/** The model name an instance refers to; undefined when it can't be told statically. */
export function modelNameOf(inst: SymbolInstance, def: SymbolDef | null | undefined): string | undefined {
  if (attrOf(inst, def, "ModelFile")) return undefined;
  const v = (attrOf(inst, def, "SpiceModel") ?? attrOf(inst, def, "Value") ?? "").trim();
  if (!v || /[{}]/.test(v)) return undefined;
  return v.split(/\s+/)[0];
}

// ---------------------------------------------------------------- analysis

function instName(inst: SymbolInstance): string {
  return getAttr(inst.attrs, "InstName") || inst.name;
}

/** Top-right corner of a symbol body: where symbol-level markers go. */
function symbolMarker(g: SymbolGeom): Point {
  return { x: g.body.x1, y: g.body.y0 };
}

export function analyzeSchematic(input: DiagnosticsInput): Problem[] {
  const { sch, scene, nets, models } = input;
  const out: Problem[] = [];
  const add = (kind: ProblemKind, severity: Severity, message: string, ids: string[], at: Point | null, extra = "") =>
    out.push({ key: `${kind}:${ids.join(",")}${extra ? `:${extra}` : ""}`, kind, severity, message, ids, at });

  const hasParts = sch.symbols.length > 0;

  // ---- symbols, pins, models, names
  const unconn = new Set(scene.conn.unconnectedPins.map((p) => pointKey(p.x, p.y)));
  const byName = new Map<string, SymbolGeom[]>();
  for (const g of scene.symbols) {
    const inst = g.inst;
    const name = instName(inst);
    const iname = getAttr(inst.attrs, "InstName");
    if (iname) {
      const k = iname.toLowerCase();
      const l = byName.get(k);
      if (l) l.push(g);
      else byName.set(k, [g]);
    }
    if (g.def === null) {
      add("missing-symbol", "error", `${name}: symbol "${inst.name}" can't be found in the symbol folders`, [inst.id], symbolMarker(g));
      continue;
    }
    if (g.def === undefined) continue;
    g.pins.forEach((p, i) => {
      if (!unconn.has(pointKey(p.x, p.y))) return;
      const pin = g.def?.pins[i]?.name || `${i + 1}`;
      add("unconnected-pin", "warning", `${name}: pin ${pin} isn't connected to anything`, [inst.id], p, `${i}`);
    });
  }
  for (const [, gs] of byName) {
    if (gs.length < 2) continue;
    const n = getAttr(gs[0].inst.attrs, "InstName")!;
    const ids = gs.map((g) => g.inst.id);
    gs.forEach((g, i) => {
      if (i === 0) return;
      add("duplicate-name", "error", `${n} is used by ${gs.length} parts; instance names must be unique`, ids, symbolMarker(g), g.inst.id);
    });
  }

  // ---- directives
  const definedModels = new Set<string>();
  let includes = false;
  const analyses: { cmd: string; id: string }[] = [];
  for (const t of scene.texts) {
    if (t.item.kind !== "directive") continue;
    const at = { x: t.placed.box.x0, y: (t.placed.box.y0 + t.placed.box.y1) / 2 };
    for (const stmt of statements(t.item.text)) {
      if (!stmt.startsWith(".")) continue;
      const m = /^(\.[A-Za-z_][\w]*)(.*)$/.exec(stmt);
      if (!m) continue;
      const word = m[1].toLowerCase();
      const rest = m[2];
      const cmd = resolveCommand(word);
      if (!cmd && !EXTRA_COMMANDS.has(word)) {
        const hint = closest(word, COMMAND_NAMES);
        add("unknown-command", "warning", `Unknown directive ${m[1]}${hint ? ` (did you mean ${hint}?)` : ""}`, [t.item.id], at, word);
        continue;
      }
      const name = cmd?.name ?? (word === ".opt" ? ".options" : word);
      if (ANALYSES.has(name)) analyses.push({ cmd: name, id: t.item.id });
      if (name === ".model") {
        const model = rest.trim().split(/[\s(]+/)[0];
        if (model) definedModels.add(model.toLowerCase());
      } else if (name === ".lib" || name === ".include") {
        includes = true;
      } else if (name === ".options") {
        for (const o of optionNames(rest)) {
          if (OPTION_NAMES.has(o.toLowerCase())) continue;
          const hint = closest(o.toLowerCase(), OPTION_NAMES);
          add("unknown-option", "warning", `Unknown option "${o}" in ${m[1]}${hint ? ` (did you mean ${hint}?)` : ""}`, [t.item.id], at, o.toLowerCase());
        }
      }
    }
  }
  if (hasParts && analyses.length === 0) {
    add("no-analysis", "info", "No analysis directive yet (.tran, .ac, .dc, .op, .noise or .tf); one is needed to run", [], null);
  } else if (analyses.length > 1) {
    const ids = [...new Set(analyses.map((a) => a.id))];
    const first = scene.texts.find((t) => t.item.id === ids[0]);
    const at = first ? { x: first.placed.box.x0, y: (first.placed.box.y0 + first.placed.box.y1) / 2 } : null;
    add("multiple-analyses", "info", `${analyses.length} analysis directives (${analyses.map((a) => a.cmd).join(", ")}); a run uses only one`, ids, at);
  }

  // ---- models (needs the directives scanned above)
  for (const g of scene.symbols) {
    if (!g.def) continue;
    const letter = modelLetter(g.inst, g.def);
    if (!letter) continue;
    const known = models?.[letter];
    if (!known) continue;
    const model = modelNameOf(g.inst, g.def);
    if (!model) continue;
    const k = model.toLowerCase();
    if (DEFAULT_MODELS.has(k) || definedModels.has(k) || known.has(k)) continue;
    const name = instName(g.inst);
    if (includes) add("missing-model", "info", `${name}: model "${model}" isn't defined here; it may come from an included library`, [g.inst.id], symbolMarker(g));
    else add("missing-model", "warning", `${name}: no .model "${model}" in the schematic or the component library`, [g.inst.id], symbolMarker(g));
  }

  // ---- wires and nets
  for (const w of sch.wires) {
    for (const [x, y] of [
      [w.x1, w.y1],
      [w.x2, w.y2],
    ]) {
      const k = pointKey(x, y);
      if (scene.conn.degree.get(k) !== 1) continue;
      if (sch.flags.some((f) => f.x === x && f.y === y)) continue;
      add("dangling-wire", "warning", "Wire end isn't connected to anything", [w.id], { x, y }, k);
    }
  }
  if (hasParts && !sch.flags.some((f) => f.name === "0") && !sch.flags.some((f) => f.iopin)) {
    add("no-ground", "warning", "The schematic has no ground (node 0); every circuit needs a reference node", [], null);
  }
  if (nets) {
    const present = new Set<string>([...sch.wires.map((w) => w.id), ...sch.flags.map((f) => f.id)]);
    const flagById = new Map(sch.flags.map((f) => [f.id, f]));
    const symIds = new Set(sch.symbols.map((s) => s.id));
    const pinCount = new Map<string, number>();
    for (const [id, names] of nets.pinNets) {
      if (!symIds.has(id)) continue;
      for (const n of names) if (n) pinCount.set(n, (pinCount.get(n) ?? 0) + 1);
    }
    const sensed = netsReadByFormulas(sch);
    for (const [net, items] of nets.netItems) {
      if (net === "0") continue;
      const flags = items.filter((i) => present.has(i)).map((i) => flagById.get(i)).filter((f) => !!f);
      // Wire-only nets are covered by the dangling-wire check.
      if (!flags.length) continue;
      const count = pinCount.get(net) ?? 0;
      const at = { x: flags[0].x, y: flags[0].y };
      const ids = flags.map((f) => f.id);
      if (count === 0) add("floating-net", "warning", `Net ${net} has no component connected to it`, ids, at, net);
      // A net read as V(net) in a formula (a B source, a .meas) is used even with one pin.
      else if (count === 1 && !flags.some((f) => f.iopin) && !sensed.has(net.toLowerCase())) add("single-pin-net", "info", `Net ${net} reaches only one pin`, ids, at, net);
    }
  }

  return out.sort((a, b) => SEVERITY_ORDER[a.severity] - SEVERITY_ORDER[b.severity]);
}

/** Net names (lower case) read as V(net) or V(a,b) in component values and directives. */
export function netsReadByFormulas(sch: Pick<Schematic, "symbols" | "texts">): Set<string> {
  const out = new Set<string>();
  const scan = (text: string) => {
    for (const m of text.matchAll(/\bV\(\s*([^\s,()]+)\s*(?:,\s*([^\s,()]+)\s*)?\)/gi)) {
      out.add(m[1].toLowerCase());
      if (m[2]) out.add(m[2].toLowerCase());
    }
  };
  for (const s of sch.symbols) for (const [, value] of s.attrs) scan(value);
  for (const t of sch.texts) if (t.kind === "directive" && !t.plain) scan(t.text);
  return out;
}

export function countBySeverity(problems: readonly Problem[]): Record<Severity, number> {
  const c: Record<Severity, number> = { error: 0, warning: 0, info: 0 };
  for (const p of problems) c[p.severity]++;
  return c;
}

// ---------------------------------------------------------------- run diagnostics

/** Remove engine-internal prefixes from a simulator message. */
export function cleanRunMessage(message: string): string {
  return message.replace(/^\s*(setup error|simulation error):\s*/i, "").trim();
}

const HINTS: { test: (code: string, msg: string) => boolean; hint: string }[] = [
  { test: (_c, m) => /encrypt/i.test(m), hint: "This model is encrypted; only LTspice can simulate it." },
  { test: (_c, m) => /singular matrix/i.test(m), hint: "A node has no DC path to ground, or voltage sources and inductors form a loop." },
  { test: (_c, m) => /time ?step too small/i.test(m), hint: "Try Gear integration or a maximum timestep (Settings › Simulator), or add damping resistance." },
  { test: (_c, m) => /converge/i.test(m), hint: "Check for floating nodes and unrealistic values; Settings › Simulator has solver options." },
  { test: (_c, m) => /unknown (inductor|controlling source|source|current)|not found/i.test(m), hint: "The name doesn't match any element in the circuit." },
  { test: (c) => c === "undefined-model" || c === "unknown-model", hint: "Add a .model line, or .include/.lib the file that defines it." },
  { test: (c) => c === "undefined-subckt" || c === "unknown-subckt", hint: "Add the .subckt, or .include/.lib its file." },
  { test: (c) => c === "no-analysis", hint: "Add one with Configure Analysis (A)." },
  { test: (c) => c === "meas-syntax", hint: "The .meas statement couldn't be read; see the SPICE log for the exact spot." },
  { test: (c) => c === "meas-failed", hint: "The measurement found no matching point in the results." },
  { test: (c) => c === "step-sign", hint: "The sweep runs with the increment's sign flipped." },
  { test: (c) => c === "syntax", hint: "Check the netlist line for a typo." },
];

/** One-line advice for a run diagnostic (by code, then by message). */
export function runHint(code: string, message: string): string | undefined {
  return HINTS.find((h) => h.test(code, message))?.hint;
}

/** Netlist element names a schematic symbol may appear as (`R1`, `XU1`, `X§U1`). */
function elementNames(inst: SymbolInstance, nets?: NetMap | null): string[] {
  const n = getAttr(inst.attrs, "InstName");
  const out = new Set<string>();
  if (n) {
    out.add(n.toLowerCase());
    out.add(`x${n}`.toLowerCase());
    out.add(`x§${n}`.toLowerCase());
  }
  const e = nets?.elements.get(inst.id);
  if (e) out.add(e.toLowerCase());
  return [...out];
}

function normLine(s: string): string {
  return s.trim().replace(/\s+/g, " ").toLowerCase();
}

/**
 * Engine diagnostics of a run as Problems linked to the schematic: an
 * element maps to its symbol (by instance name), a netlist line that came
 * from a SPICE directive maps to that TEXT. Messages lose engine prefixes
 * and gain a one-line hint.
 */
export function runProblems(diags: readonly RunDiagnostic[], sch: Schematic, scene?: Scene | null, nets?: NetMap | null): Problem[] {
  return diags.map((d, i) => {
    const msg = cleanRunMessage(d.message);
    const hint = runHint(d.code, msg);
    let ids: string[] = [];
    let at: Point | null = null;
    if (d.element) {
      const top = d.element.split(":")[0].toLowerCase();
      const inst = sch.symbols.find((s) => elementNames(s, nets).includes(top));
      if (inst) {
        ids = [inst.id];
        const g = scene?.symbolById.get(inst.id);
        at = g ? symbolMarker(g) : { x: inst.x, y: inst.y };
      }
    }
    if (!ids.length && d.source) {
      const src = normLine(d.source);
      const t = src ? sch.texts.find((x) => x.kind === "directive" && x.text.split("\n").some((l) => normLine(l) === src)) : undefined;
      if (t) {
        ids = [t.id];
        const st = scene?.texts.find((x) => x.item.id === t.id);
        at = st ? { x: st.placed.box.x0, y: (st.placed.box.y0 + st.placed.box.y1) / 2 } : { x: t.x, y: t.y };
      }
    }
    const where = !ids.length && d.line ? ` (netlist line ${d.line})` : "";
    const src = !ids.length && d.source ? ` — ${d.source.trim()}` : "";
    return {
      key: `run:${i}:${d.code}:${msg}`,
      kind: "simulation" as const,
      severity: d.severity === "note" ? ("info" as const) : d.severity,
      message: `${msg}${where}${src}${hint ? ` · ${hint}` : ""}`,
      ids,
      at,
    };
  });
}
