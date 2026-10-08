/**
 * Netlist editor actions behind the context menu, commands and mouse
 * gestures: open an include, Create Symbol for a `.subckt`, Help me Edit,
 * go to a definition, probe from the text, and the expanded listing.
 */
import { basename, bridge, dirname, withExt } from "../bridge";
import { readSymbol, refreshLibrary, saveSymbolDoc } from "../bridge/engine";
import { netlistSubckts, resolveInclude, type SubcktInfo } from "../bridge/netlistTools";
import { docOpener } from "../schematic/controller";
import { configureAnalysisDialog, stepDialog } from "../schematic/AnalysisDialog";
import { libArgs, settings, updateSettings } from "../settings/settings";
import { subcktSymbol, symbolFileName } from "../symbol/fromSubckt";
import { confirmDialog } from "../ui/modal";
import { notify } from "../ui/toast";
import { decodeText } from "../util/textio";
import { resultElementName } from "../model/wave";
import { WaveformController } from "../waveform";
import type { DocController } from "../workspace/types";
import { workspace } from "../workspace/workspace";
import { includeDialog, measDialog, measRoundTrips, parseStatement, statementDialog } from "./helpMeEdit";
import type { NetlistController } from "./NetlistController";
import { classifyWord, deckNames, definitionLine, enclosingSubckt, flattenOutline, includeOf, includeRange, outline, statementAt, subcktHeader, wordAt } from "./netlistText";
import { platformText } from "../commands/platformText";

const openDoc = (p: string) => docOpener.openPath(p) as Promise<DocController | null>;

async function readText(path: string): Promise<string> {
  return decodeText(await bridge.readFile(path)).text;
}

// ---------------------------------------------------------------- includes

/** The include directive on (1-based) line `n`, if any. */
export function includeOnLine(doc: NetlistController, n: number): { kind: "include" | "lib"; file: string } | null {
  const st = statementAt(doc.text(), n, doc.hasTitle());
  return st ? includeOf(st.text) : null;
}

/** Open .inc/.lib File: resolve like the simulator and open it in a tab. */
export async function openInclude(doc: NetlistController, inc: { kind: "include" | "lib"; file: string }): Promise<DocController | null> {
  const path = await resolveInclude(doc.path, inc.file, inc.kind === "lib", libArgs()).catch(() => null);
  if (!path) {
    notify(`Couldn't find ${inc.file} next to ${doc.path ? basename(doc.path) : "this netlist"} or on the library search paths.`, "warn", 5000);
    return null;
  }
  return openDoc(path);
}

// ---------------------------------------------------------------- Create Symbol

/** The `.subckt` the cursor is in (its header or body; the innermost if nested), from the engine's parse of the text. */
export async function subcktAtLine(doc: NetlistController, line: number): Promise<SubcktInfo | null> {
  const r = enclosingSubckt(doc.text(), line, doc.hasTitle());
  if (!r) return null;
  const list = await netlistSubckts({ path: doc.path, text: doc.text() });
  return list.find((s) => s.line === r.line) ?? null;
}

/** Whether 1-based line `n` is (part of) a `.subckt` header line. */
export function onSubcktHeader(doc: NetlistController, n: number): boolean {
  const st = statementAt(doc.text(), n, doc.hasTitle());
  return !!st && !!subcktHeader(st.text);
}

/**
 * Create Symbol: write `<name>.asy` next to the library (Prefix X, Value =
 * the subcircuit, ModelFile = the library's file name, one pin per port in
 * order) and open it in the symbol editor. The folder is added to the
 * symbol search paths so the part shows up in the Component browser.
 */
export async function createSymbolForSubckt(doc: NetlistController, line = doc.cursorLine()): Promise<string | null> {
  if (!doc.path) {
    notify("Save this file first: the symbol is written next to it and refers to it by name.", "info", 5000);
    return null;
  }
  let s: SubcktInfo | null;
  try {
    s = await subcktAtLine(doc, line);
  } catch (e) {
    notify(`Couldn't read the subcircuits: ${e instanceof Error ? e.message : String(e)}`, "error");
    return null;
  }
  if (!s) {
    notify("Put the cursor on a .subckt line (or inside a subcircuit) to create its symbol.", "info", 5000);
    return null;
  }
  if (!s.ports.length) {
    notify(`.subckt ${s.name} has no ports, so it can't be placed as a part.`, "warn");
    return null;
  }
  if (doc.isDirty()) {
    const c = await confirmDialog(
      "Create Symbol",
      `${doc.title()} has unsaved changes. The symbol refers to the file on disk, so save it first?`,
      [
        { key: "cancel", label: "Cancel" },
        { key: "skip", label: "Don't save" },
        { key: "save", label: "Save", primary: true },
      ],
      "cancel",
    );
    if (c === "cancel") return null;
    if (c === "save") await doc.save(doc.path);
  }
  const dir = dirname(doc.path);
  const asy = `${dir}/${symbolFileName(s.name)}`;
  if (await bridge.fileExists(asy).catch(() => false)) {
    const c = await confirmDialog(
      "Create Symbol",
      `${basename(asy)} already exists. Replace it with a new symbol for ${s.name}?`,
      [
        { key: "open", label: "Open existing" },
        { key: "cancel", label: "Cancel" },
        { key: "replace", label: "Replace", danger: true },
      ],
      "cancel",
    );
    if (c === "cancel") return null;
    if (c === "open") {
      await openDoc(asy);
      return asy;
    }
    const open = workspace.findByPath(asy);
    if (open) workspace.close(open.id);
  }
  try {
    await saveSymbolDoc(asy, subcktSymbol(s, basename(doc.path)));
  } catch (e) {
    notify(`Couldn't write ${basename(asy)}: ${e instanceof Error ? e.message : String(e)}`, "error");
    return null;
  }
  // Make the new part findable everywhere: search path, library caches, open schematics.
  const s0 = settings.get();
  const known = s0.symbolPaths.some((p) => p.replace(/[\\/]+$/, "").toLowerCase() === dir.toLowerCase());
  if (!known) updateSettings({ symbolPaths: [...s0.symbolPaths, dir] });
  await refreshLibrary().catch(() => undefined);
  for (const d of workspace.allDocs()) (d as { symbols?: { invalidate(): void } }).symbols?.invalidate();
  await readSymbol(asy).catch(() => null);
  await openDoc(asy);
  notify(`Created ${basename(asy)} (${s.ports.length} pin${s.ports.length === 1 ? "" : "s"})${known ? "" : `; ${basename(dir)} was added to the symbol search paths`}.`, "success", 4000);
  return asy;
}

// ---------------------------------------------------------------- Help me Edit

export type HelpKind = "analysis" | "include" | "step" | "meas" | "statement";

const HELP_MATCH: Record<HelpKind, RegExp> = {
  analysis: /^\.(tran|ac|dc|op|noise|tf)\b/i,
  include: /^\.(inc|include|lib)\b/i,
  step: /^\.step\b/i,
  meas: /^\.meas(ure)?\b/i,
  statement: /^\.(param|params|ic|nodeset|options?|temp|func|global|save)\b/i,
};

/** Which composer fits the statement at the cursor, if any. */
export function helpKindAt(doc: NetlistController, n = doc.cursorLine()): HelpKind | null {
  const st = statementAt(doc.text(), n, doc.hasTitle());
  if (!st) return null;
  return (Object.keys(HELP_MATCH) as HelpKind[]).find((k) => HELP_MATCH[k].test(st.text)) ?? null;
}

/** Edit the statement at the cursor with a composer (or insert a new one below it). */
export async function helpMeEdit(doc: NetlistController, kind: HelpKind): Promise<void> {
  const n = doc.cursorLine();
  const st = statementAt(doc.text(), n, doc.hasTitle());
  let current = st && HELP_MATCH[kind].test(st.text) ? st : null;
  // A statement the composer can't represent is kept; the composed one goes below it.
  if (current && ((kind === "meas" && !measRoundTrips(current.text)) || (kind === "statement" && !parseStatement(current.text)))) {
    notify("The composer can't show every option of this statement, so it is kept and the new one is added below it.", "info", 4500);
    current = null;
  }
  const names = deckNames(doc.text());
  let out: string | null = null;
  switch (kind) {
    case "analysis":
      out = await configureAnalysisDialog(current?.text ?? ".tran 1m", { sources: names.sources, nets: names.nets });
      break;
    case "step":
      out = await stepDialog(current?.text ?? null, { sources: names.sources, params: names.params });
      break;
    case "meas":
      out = await measDialog(current?.text ?? null);
      break;
    case "include":
      out = await includeDialog(current?.text ?? null, doc.path);
      break;
    case "statement":
      out = await statementDialog(current?.text ?? null);
      break;
  }
  doc.focus();
  if (!out) return;
  if (current) doc.replaceLines(current.line, current.endLine, out);
  // Below the whole statement under the cursor (after its `+` continuation lines).
  else doc.insertLineAfter(st ? st.endLine : n, out);
}

// ---------------------------------------------------------------- go to definition

/** Ctrl/⌘+click or F12 on a subcircuit/model/parameter name: jump to its definition (here or in an include). */
export async function goToDefinition(doc: NetlistController, pos: number): Promise<boolean> {
  const line = doc.view.state.doc.lineAt(pos);
  const w = wordAt(line.text, pos - line.from);
  if (!w) return false;
  const name = w.word.replace(/^\{|\}$/g, "");
  const here = definitionLine(doc.text(), name);
  if (here && here !== line.number) {
    doc.gotoLine(here);
    return true;
  }
  // Search the included files (one level).
  for (const inc of flattenOutline(outline(doc.text(), doc.hasTitle())).filter((o) => o.kind === "include")) {
    const path = await resolveInclude(doc.path, inc.name, inc.detail === ".lib", libArgs()).catch(() => null);
    if (!path) continue;
    let text: string;
    try {
      text = await readText(path);
    } catch {
      continue;
    }
    const at = definitionLine(text, name);
    if (at) {
      const d = await openDoc(path);
      (d as NetlistController | null)?.gotoLine?.(at);
      return true;
    }
  }
  if (here) return false;
  notify(`No definition of ${name} found in this file or its includes.`, "info", 2500);
  return true;
}

/** Ctrl/⌘+click: an include path opens the file; a name goes to its definition. */
export function modClickAt(doc: NetlistController, pos: number): boolean {
  const line = doc.view.state.doc.lineAt(pos);
  const r = includeRange(line.text);
  if (r) {
    void openInclude(doc, { kind: r.kind, file: r.file });
    return true;
  }
  const w = wordAt(line.text, pos - line.from);
  if (!w) return false;
  void goToDefinition(doc, pos);
  return true;
}

// ---------------------------------------------------------------- probing

/** The results view of this netlist (its `.raw`), if open. */
export function resultsOf(doc: NetlistController): WaveformController | null {
  if (!doc.path) return null;
  const raw = withExt(doc.path, ".raw").toLowerCase();
  const w = workspace.allDocs().find((d) => d instanceof WaveformController && d.path?.toLowerCase() === raw);
  return (w as WaveformController | undefined) ?? null;
}

/** The waveform expression for a node or element name at `pos` (`V(out)`, `I(R1)`), if any. */
export function probeExprAt(doc: NetlistController, pos: number): string | null {
  const line = doc.view.state.doc.lineAt(pos);
  const w = wordAt(line.text, pos - line.from);
  if (!w) return null;
  const st = statementAt(doc.text(), line.number, doc.hasTitle());
  if (!st) return null;
  // Inside a subcircuit, names are local to each instance: there is no top-level trace to plot.
  if (enclosingSubckt(doc.text(), line.number, doc.hasTitle())) return null;
  const kind = classifyWord(st.text, w.word);
  if (kind === "node") return w.word === "0" ? null : `V(${w.word})`;
  if (kind === "element") return /^[xX]/.test(w.word) ? null : `I(${resultElementName(w.word)})`;
  return null;
}

/** Alt+click on a node or element: plot it in this netlist's results. */
export function probeAt(doc: NetlistController, pos: number): boolean {
  const expr = probeExprAt(doc, pos);
  if (!expr) return false;
  const wave = resultsOf(doc);
  if (!wave) {
    notify(platformText(`Run the simulation first ([[sim.run]]), then Alt+click to plot ${expr}.`, undefined, "netlist"), "info", 3500);
    return true;
  }
  const errs = wave.addTraces([expr]);
  if (errs.length) notify(errs[0], "warn");
  return true;
}

// ---------------------------------------------------------------- expanded listing

/** The netlist with every `.include`/`.lib` file inlined (recursively, each file once). */
export async function expandedListing(doc: NetlistController): Promise<string> {
  const seen = new Set<string>();
  const expand = async (text: string, from: string | null, depth: number): Promise<string> => {
    const out: string[] = [];
    for (const raw of text.split(/\r?\n/)) {
      const r = includeRange(raw);
      if (!r || depth > 8) {
        out.push(raw);
        continue;
      }
      const path = await resolveInclude(from, r.file, r.kind === "lib", libArgs()).catch(() => null);
      if (!path) {
        out.push(`* ${raw.trim()}   <- not found`);
        continue;
      }
      if (seen.has(path.toLowerCase())) {
        out.push(`* ${raw.trim()}   <- already listed above`);
        continue;
      }
      seen.add(path.toLowerCase());
      let body: string;
      try {
        body = await readText(path);
      } catch {
        out.push(`* ${raw.trim()}   <- unreadable`);
        continue;
      }
      out.push(`* ---- begin ${raw.trim()} (${path})`);
      out.push(await expand(body, path, depth + 1));
      out.push(`* ---- end ${basename(path)}`);
    }
    return out.join("\n");
  };
  return expand(doc.text(), doc.path, 0);
}
