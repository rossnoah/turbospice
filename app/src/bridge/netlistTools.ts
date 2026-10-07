/**
 * Engine calls for the netlist editor and the hierarchy tools
 * (`app/src-tauri/core/src/netlist_tools.rs`), plus the run-overlay map: the
 * unsaved text of every open sheet and symbol, which a run netlists instead
 * of the files on disk when "Save all open files before simulating" is off.
 */
import type { RsNetlistResult } from "../model/rs";
import type { Schematic } from "../model/schematic";
import { toRust, symbolToRust } from "../model/interop";
import type { LibArgs } from "../settings/settings";
import type { DocController } from "../workspace/types";
import { schematicText, symbolDocText, type RunDiagnostic } from "./engine";
import { bridge } from "./index";

/** A parameter declared on a `.subckt` line. */
export interface SubcktParam {
  name: string;
  /** Default as written. */
  default: string;
}

/** One `.subckt` definition in a library or netlist. */
export interface SubcktInfo {
  name: string;
  ports: string[];
  params: SubcktParam[];
  /** 1-based line of the `.subckt` statement. */
  line: number;
  section?: string;
  /** The comment lines right above the definition. */
  description?: string;
}

/** Every `.subckt` in a model library (from `text` if given, else the file at `path`). */
export function netlistSubckts(args: { path?: string | null; text?: string | null }): Promise<SubcktInfo[]> {
  return bridge.engine<SubcktInfo[]>("netlist_subckts", { path: args.path ?? null, text: args.text ?? null });
}

/** Live check of a netlist being edited (parse errors; elaboration problems for a circuit deck). */
export function netlistCheck(path: string | null, text: string, library: boolean, lib: LibArgs): Promise<RunDiagnostic[]> {
  return bridge.engine<RunDiagnostic[]>("netlist_check", { path, text, library, ...lib });
}

/** Resolve an `.include`/`.lib` file name the way the simulator does; null if not found. */
export function resolveInclude(path: string | null, file: string, isLib: boolean, lib: LibArgs): Promise<string | null> {
  return bridge.engine<string | null>("netlist_resolve", { path, file, lib: isLib, ...lib });
}

/** Hierarchy › Export as Subcircuit: the sheet as a `.subckt` definition. */
export function schematicSubckt(path: string | null, sch: Schematic, name: string | null, lib: LibArgs): Promise<RsNetlistResult> {
  return bridge.engine<RsNetlistResult>("schematic_subckt", { path, schematic: toRust(sch).doc, name, ...lib });
}

// ---------------------------------------------------------------- run overlays

/** What the overlay collector needs to know about an open document. */
export interface OverlaySource {
  doc: DocController;
  /** The `.asc`/`.asy` text a save would write. */
  text: () => Promise<string>;
}

/**
 * Providers of unsaved document text, registered by the editors that own
 * those documents (so this module stays free of editor imports).
 */
const providers: ((doc: DocController) => OverlaySource | null)[] = [];

export function registerOverlayProvider(p: (doc: DocController) => OverlaySource | null): void {
  providers.push(p);
}

/** Default providers: schematics (`Schematic` model) and symbols (`Schematic.symbol` set). */
export function schematicOverlay(doc: DocController & { schematic: Schematic }): OverlaySource {
  return {
    doc,
    text: () => (doc.schematic.symbol ? symbolDocText(symbolToRust(doc.schematic)) : schematicText(doc.schematic)),
  };
}

/**
 * `{path: text}` for every open, saved-before, modified sheet or symbol
 * except `exclude` (the document being run, whose text is passed directly).
 * Several tabs of one sheet (instances of a block) share the file: the
 * active or most recently changed one wins, as they hold the same document.
 */
export async function collectRunOverlays(docs: readonly DocController[], exclude: DocController | null): Promise<Record<string, string>> {
  const out: Record<string, string> = {};
  for (const d of docs) {
    if (d === exclude || !d.path || !d.isDirty()) continue;
    if (exclude?.path && d.path.toLowerCase() === exclude.path.toLowerCase()) continue;
    for (const p of providers) {
      const src = p(d);
      if (!src) continue;
      try {
        out[d.path] = await src.text();
      } catch {
        /* unreadable: the file on disk is used */
      }
      break;
    }
  }
  return out;
}
