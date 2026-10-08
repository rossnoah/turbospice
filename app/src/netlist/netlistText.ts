/**
 * Pure text helpers for the netlist editor: the outline (subcircuits,
 * models, parameters, includes, analyses), what a line or word means
 * (include path, `.subckt` header, node, element), and the names the
 * "Help me Edit" composers suggest. Works on logical lines, so `+`
 * continuation lines belong to the statement above them.
 */

export type OutlineKind = "subckt" | "model" | "param" | "include" | "analysis" | "func" | "lib-section";

export interface OutlineItem {
  kind: OutlineKind;
  /** Display name (subcircuit/model/param name, file name, analysis line). */
  name: string;
  /** 1-based line of the statement. */
  line: number;
  /** Extra detail (model type, ports, include kind). */
  detail?: string;
  /** Items defined inside (a `.subckt`'s own models and nested subcircuits). */
  children?: OutlineItem[];
}

export interface LogicalLine {
  /** 1-based physical line where the statement starts. */
  line: number;
  /** Last physical line (continuations included). */
  endLine: number;
  /** Statement text, continuations joined with a space, comments removed. */
  text: string;
}

const ANALYSES = new Set(["tran", "ac", "dc", "op", "noise", "tf", "four", "fra", "net"]);

/** Strip a trailing `;` comment (not inside braces or quotes). */
function stripComment(l: string): string {
  let depth = 0;
  let quote = "";
  for (let i = 0; i < l.length; i++) {
    const c = l[i];
    if (quote) {
      if (c === quote) quote = "";
      continue;
    }
    if (c === '"' || c === "'") quote = c;
    else if (c === "{") depth++;
    else if (c === "}") depth = Math.max(0, depth - 1);
    else if (c === ";" && depth === 0) return l.slice(0, i);
  }
  return l;
}

/** Split text into logical lines. `title`: the first line is a title (circuit decks), not a statement. */
export function logicalLines(text: string, title = false): LogicalLine[] {
  const phys = text.split(/\r?\n/);
  const out: LogicalLine[] = [];
  for (let i = title ? 1 : 0; i < phys.length; i++) {
    const raw = phys[i];
    const t = raw.trim();
    if (!t || t.startsWith("*")) continue;
    if (t.startsWith("+") && out.length) {
      const last = out[out.length - 1];
      last.text += " " + stripComment(t.slice(1)).trim();
      last.endLine = i + 1;
      continue;
    }
    out.push({ line: i + 1, endLine: i + 1, text: stripComment(t).trim() });
  }
  return out;
}

const word = (s: string, n: number) => s.split(/\s+/)[n] ?? "";

/** The include-type directive on a statement, if any. */
export function includeOf(stmt: string): { kind: "include" | "lib"; file: string; section?: string } | null {
  const m = /^\.(inc|include|lib)\s+("[^"]*"|'[^']*'|\S+)(?:\s+(\S+))?/i.exec(stmt.trim());
  if (!m) return null;
  const kind = m[1].toLowerCase() === "lib" ? "lib" : "include";
  const file = m[2].replace(/^["']|["']$/g, "");
  // `.lib name` with no file-like argument inside a library is a section header.
  if (kind === "lib" && !m[3] && !/[./\\]/.test(file)) return null;
  return { kind, file, section: m[3] };
}

/** Where the file name of an include directive sits on a physical line (char offsets), for links. */
export function includeRange(lineText: string): { from: number; to: number; file: string; kind: "include" | "lib" } | null {
  const m = /^(\s*\.(inc|include|lib)\s+)("[^"]*"|'[^']*'|\S+)/i.exec(lineText);
  if (!m) return null;
  const inc = includeOf(lineText);
  if (!inc) return null;
  const quoted = /^["']/.test(m[3]);
  const from = m[1].length + (quoted ? 1 : 0);
  return { from, to: from + inc.file.length, file: inc.file, kind: inc.kind };
}

/**
 * LTspice netlister markers on a physical line (char offsets): the `§` of an
 * instance name (`X§X1`), and a trailing back-annotation comment
 * (` ;§pnba invin)noninvin)out`, the symbol's pin names in node order;
 * re/docs/formats/netlist-and-log.md A.4). The simulator ignores both.
 */
export function netlisterMarkers(lineText: string): {
  /** `elide`: the instance name already starts with the element letter (`X§X1`), so the
   *  view can show just `X1`. Otherwise (`R§Load`) dropping the prefix would change the
   *  element type when read as SPICE, so the full token must stay visible. */
  section: { at: number; element: string; inst: string; elide: boolean } | null;
  annotation: { from: number; to: number; kind: string; items: string[] } | null;
} {
  const s = /^\s*([A-Za-z])§(\S+)/.exec(lineText);
  const section = s
    ? { at: s[0].indexOf("§"), element: `${s[1]}§${s[2]}`, inst: s[2], elide: s[2][0].toLowerCase() === s[1].toLowerCase() }
    : null;
  const a = /\s*;§(\w+)\s*(.*)$/.exec(lineText);
  const annotation = a
    ? {
        from: a.index,
        to: lineText.length,
        kind: a[1].toLowerCase(),
        items: a[2]
          .split(")")
          .map((p) => p.trim())
          .filter(Boolean),
      }
    : null;
  return { section, annotation };
}

/** The `.subckt` header on a statement: name, ports and declared parameters. */
export function subcktHeader(stmt: string): { name: string; ports: string[]; params: { name: string; default: string }[] } | null {
  const m = /^\.subckt\s+(\S+)(.*)$/i.exec(stmt.trim());
  if (!m) return null;
  const rest = m[2];
  const ports: string[] = [];
  const params: { name: string; default: string }[] = [];
  const toks = rest.match(/\{[^}]*\}|[^\s=]+\s*=\s*(?:\{[^}]*\}|\S+)|\S+/g) ?? [];
  let inParams = false;
  for (const t of toks) {
    if (/^params:$/i.test(t)) {
      inParams = true;
      continue;
    }
    const a = /^([^\s=]+)\s*=\s*(.+)$/.exec(t);
    if (a) {
      params.push({ name: a[1], default: a[2] });
      continue;
    }
    if (/^params:/i.test(t)) {
      inParams = true;
      continue;
    }
    if (!inParams) ports.push(t);
  }
  return { name: m[1], ports, params };
}

/** Outline of a netlist or library. */
export function outline(text: string, title = false): OutlineItem[] {
  const top: OutlineItem[] = [];
  const stack: OutlineItem[] = [];
  const push = (it: OutlineItem) => {
    const parent = stack[stack.length - 1];
    if (parent) (parent.children ??= []).push(it);
    else top.push(it);
  };
  for (const l of logicalLines(text, title)) {
    const t = l.text;
    if (!t.startsWith(".")) continue;
    const dir = word(t, 0).slice(1).toLowerCase();
    if (dir === "subckt") {
      const h = subcktHeader(t);
      if (!h) continue;
      const it: OutlineItem = { kind: "subckt", name: h.name, line: l.line, detail: h.ports.join(" ") };
      push(it);
      stack.push(it);
    } else if (dir === "ends") {
      stack.pop();
    } else if (dir === "model") {
      const type = word(t, 2).replace(/\(.*$/, "");
      push({ kind: "model", name: word(t, 1), line: l.line, detail: type });
    } else if (dir === "param" || dir === "params") {
      for (const m of t.slice(dir.length + 1).matchAll(/([A-Za-z_][\w.]*)\s*=/g)) push({ kind: "param", name: m[1], line: l.line });
    } else if (dir === "func") {
      push({ kind: "func", name: word(t, 1).replace(/\(.*$/, ""), line: l.line });
    } else if (dir === "inc" || dir === "include" || dir === "lib") {
      const inc = includeOf(t);
      if (inc) push({ kind: "include", name: inc.file, line: l.line, detail: inc.kind === "lib" ? ".lib" : ".include" });
      else if (dir === "lib" && word(t, 1)) push({ kind: "lib-section", name: word(t, 1), line: l.line });
    } else if (ANALYSES.has(dir) && !stack.length) {
      push({ kind: "analysis", name: t.length > 48 ? `${t.slice(0, 47)}…` : t, line: l.line });
    }
  }
  return top;
}

/** All outline items, flattened depth-first. */
export function flattenOutline(items: OutlineItem[]): OutlineItem[] {
  const out: OutlineItem[] = [];
  const walk = (list: OutlineItem[]) => {
    for (const i of list) {
      out.push(i);
      if (i.children) walk(i.children);
    }
  };
  walk(items);
  return out;
}

/** The logical line containing 1-based physical line `n`. */
export function statementAt(text: string, n: number, title = false): LogicalLine | null {
  return logicalLines(text, title).find((l) => n >= l.line && n <= l.endLine) ?? null;
}

/** A `.subckt` … `.ends` block: 1-based lines of the header and of its `.ends` (or the last line if unterminated). */
export interface SubcktRange {
  name: string;
  line: number;
  endLine: number;
}

/** Every `.subckt` definition with its extent, nested ones included (each `.ends` closes the innermost open one). */
export function subcktRanges(text: string, title = false): SubcktRange[] {
  const out: SubcktRange[] = [];
  const open: SubcktRange[] = [];
  const lines = logicalLines(text, title);
  for (const l of lines) {
    const dir = word(l.text, 0).toLowerCase();
    if (dir === ".subckt") {
      const r = { name: word(l.text, 1), line: l.line, endLine: Number.MAX_SAFE_INTEGER };
      out.push(r);
      open.push(r);
    } else if (dir === ".ends") {
      const r = open.pop();
      if (r) r.endLine = l.endLine;
    }
  }
  const last = text.split(/\r?\n/).length;
  for (const r of open) r.endLine = last;
  return out;
}

/** The innermost `.subckt` definition containing 1-based line `n` (its header and `.ends` included). */
export function enclosingSubckt(text: string, n: number, title = false): SubcktRange | null {
  let best: SubcktRange | null = null;
  for (const r of subcktRanges(text, title)) if (n >= r.line && n <= r.endLine && (!best || r.line > best.line)) best = r;
  return best;
}

/** The SPICE word (name/node) around char offset `col` (0-based) of `lineText`. */
export function wordAt(lineText: string, col: number): { word: string; from: number; to: number } | null {
  const isW = (c: string | undefined) => !!c && /[\w.$#§:\-[\]<>@!]/.test(c);
  let from = col;
  let to = col;
  if (!isW(lineText[from]) && isW(lineText[from - 1])) from = to = col - 1;
  if (!isW(lineText[from])) return null;
  while (from > 0 && isW(lineText[from - 1])) from--;
  while (to < lineText.length && isW(lineText[to])) to++;
  return { word: lineText.slice(from, to), from, to };
}

/** Number of node terminals before the model/value for common element letters (X is variable). */
const NODES: Record<string, number> = { r: 2, c: 2, l: 2, v: 2, i: 2, d: 2, e: 4, g: 4, f: 2, h: 2, b: 2, s: 4, w: 2, t: 4, o: 4, u: 3, z: 3, j: 3, m: 4, q: 3, k: 0, a: 8 };

/** What a word on an element line is: the element name, one of its nodes, or its model/subcircuit. */
export function classifyWord(stmt: string, w: string): "element" | "node" | "model" | null {
  const toks = stmt.trim().split(/\s+/);
  if (!toks.length || toks[0].startsWith(".") || toks[0].startsWith("*")) return null;
  const idx = toks.findIndex((t) => t === w);
  if (idx < 0) return null;
  if (idx === 0) return "element";
  const letter = toks[0][0].toLowerCase();
  if (letter === "x") {
    // Nodes up to the subcircuit name: the last token before params/`key=`.
    let last = toks.length - 1;
    while (last > 1 && (/=/.test(toks[last]) || /^params:$/i.test(toks[last]))) last--;
    const firstParam = toks.findIndex((t, i) => i > 0 && (/=/.test(t) || /^params:$/i.test(t)));
    const nameIdx = firstParam > 0 ? firstParam - 1 : last;
    if (idx === nameIdx) return "model";
    return idx < nameIdx ? "node" : null;
  }
  const n = NODES[letter];
  if (n === undefined) return null;
  // A BJT may have a 4th (substrate) node, written in brackets by the netlister.
  if (letter === "q" && idx === 4 && /^\[.*\]$/.test(w)) return "node";
  if (idx <= n) return "node";
  // The word after the nodes is a model name when it is a plain identifier (not a value or expression).
  if (idx === n + 1 && /^[a-z_][\w.-]*$/i.test(w)) return "model";
  return null;
}

/** Line of the `.subckt`/`.model` definition of `name` (case-insensitive) in `text`. */
export function definitionLine(text: string, name: string): number | null {
  const n = name.toLowerCase();
  const it = flattenOutline(outline(text)).find((o) => (o.kind === "subckt" || o.kind === "model" || o.kind === "param" || o.kind === "func") && o.name.toLowerCase() === n);
  return it ? it.line : null;
}

/** Sources, nets and parameters named in a netlist (suggestions for the composers). */
export function deckNames(text: string): { sources: string[]; nets: string[]; params: string[] } {
  const sources = new Set<string>();
  const nets = new Set<string>();
  const params = new Set<string>();
  let depth = 0;
  for (const l of logicalLines(text, true)) {
    const t = l.text;
    const lower = t.toLowerCase();
    if (lower.startsWith(".subckt")) depth++;
    else if (lower.startsWith(".ends")) depth = Math.max(0, depth - 1);
    if (depth) continue;
    if (lower.startsWith(".param")) {
      for (const m of t.matchAll(/([A-Za-z_][\w.]*)\s*=/g)) params.add(m[1]);
      continue;
    }
    if (t.startsWith(".")) continue;
    const toks = t.split(/\s+/);
    const letter = toks[0]?.[0]?.toLowerCase();
    if (letter === "v" || letter === "i") sources.add(toks[0]);
    for (const tok of toks.slice(1)) if (classifyWord(t, tok) === "node" && tok !== "0") nets.add(tok);
  }
  return { sources: [...sources], nets: [...nets].sort(), params: [...params] };
}
