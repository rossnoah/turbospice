/**
 * CodeMirror extensions of the netlist editor: live lint from the engine,
 * clickable include paths (Ctrl/⌘+click opens), Ctrl/⌘+click and F12 go to
 * a definition, Alt+click probes a node or element, and the font, tab-width
 * and wrap preferences.
 */
import { linter, lintGutter, type Diagnostic as CmDiagnostic } from "@codemirror/lint";
import { Compartment, EditorState, RangeSetBuilder, type Extension, type Text } from "@codemirror/state";
import { Decoration, EditorView, ViewPlugin, type DecorationSet, type ViewUpdate } from "@codemirror/view";
import type { RunDiagnostic } from "../bridge/engine";
import { includeRange } from "./netlistText";

/** Lint delay after the last keystroke (the acceptance target is < 1 s end to end). */
export const LINT_DELAY_MS = 350;

/** Map an engine diagnostic (1-based line/col) onto document offsets. */
export function toCmDiagnostic(doc: Text, d: RunDiagnostic & { end_line?: number; end_col?: number }): CmDiagnostic | null {
  if (!d.line || d.line < 1 || d.line > doc.lines) return null;
  const line = doc.line(d.line);
  const from = Math.min(line.to, line.from + Math.max(0, (d.col ?? 1) - 1));
  let to = line.to;
  if (d.end_line === d.line && d.end_col && d.end_col > (d.col ?? 1)) to = Math.min(line.to, line.from + d.end_col - 1);
  else if (d.col) {
    // To the end of the token at the column.
    const rest = line.text.slice(from - line.from);
    const m = /^\S+/.exec(rest);
    to = m ? from + m[0].length : line.to;
  }
  if (to <= from) to = Math.min(line.to, from + 1);
  const severity = d.severity === "note" ? "info" : d.severity;
  return { from, to: Math.max(to, from), severity, message: d.message, source: d.code };
}

/**
 * Live lint: `check(text)` returns the engine's diagnostics for the current
 * text; results also go to `onResult` (Problems panel and status bar counts).
 */
export function netlistLint(check: (text: string) => Promise<RunDiagnostic[]>, onResult: (d: RunDiagnostic[]) => void): Extension {
  return [
    lintGutter(),
    linter(
      async (view) => {
        const text = view.state.doc.toString();
        let diags: RunDiagnostic[];
        try {
          diags = await check(text);
        } catch (e) {
          // Don't leave the previous text's problems up: say the check itself failed.
          diags = [{ severity: "note", code: "check", message: `The live check couldn't run: ${e instanceof Error ? e.message : String(e)}` }];
        }
        // Stale: the text changed while the engine checked it.
        if (view.state.doc.toString() !== text) return [];
        onResult(diags);
        return diags.map((d) => toCmDiagnostic(view.state.doc, d)).filter((d): d is CmDiagnostic => d !== null);
      },
      { delay: LINT_DELAY_MS },
    ),
  ];
}

const linkMark = Decoration.mark({ class: "cm-inc-link", attributes: { title: "Ctrl+click (⌘+click on macOS) to open this file" } });

function includeDecorations(view: EditorView): DecorationSet {
  const b = new RangeSetBuilder<Decoration>();
  for (const { from, to } of view.visibleRanges) {
    let pos = from;
    while (pos <= to) {
      const line = view.state.doc.lineAt(pos);
      const r = includeRange(line.text);
      if (r && r.to > r.from) b.add(line.from + r.from, line.from + r.to, linkMark);
      pos = line.to + 1;
    }
  }
  return b.finish();
}

/** Underline include paths so they read as links. */
export const includeLinks = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = includeDecorations(view);
    }
    update(u: ViewUpdate) {
      if (u.docChanged || u.viewportChanged) this.decorations = includeDecorations(u.view);
    }
  },
  { decorations: (v) => v.decorations },
);

export interface ClickActions {
  /** Ctrl/⌘+click at a document position; return true if handled. */
  modClick(view: EditorView, pos: number): boolean;
  /** Alt+click at a document position; return true if handled. */
  altClick(view: EditorView, pos: number): boolean;
}

const isMac = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);

/** Mouse gestures: Ctrl/⌘+click (open include, go to definition) and Alt+click (probe). */
export function clickGestures(actions: ClickActions): Extension {
  return [
    EditorView.domEventHandlers({
      mousedown(e, view) {
        if (e.button !== 0) return false;
        const mod = isMac ? e.metaKey : e.ctrlKey;
        if (!mod && !e.altKey) return false;
        const pos = view.posAtCoords({ x: e.clientX, y: e.clientY });
        if (pos === null) return false;
        const handled = mod ? actions.modClick(view, pos) : actions.altClick(view, pos);
        if (handled) e.preventDefault();
        return handled;
      },
    }),
    // Show the link cursor while the modifier is held.
    EditorView.domEventHandlers({
      keydown(e, view) {
        if (e.key === (isMac ? "Meta" : "Control")) view.dom.classList.add("cm-mod-held");
        return false;
      },
      keyup(e, view) {
        if (e.key === (isMac ? "Meta" : "Control")) view.dom.classList.remove("cm-mod-held");
        return false;
      },
      blur(_e, view) {
        view.dom.classList.remove("cm-mod-held");
        return false;
      },
    }),
  ];
}

/** Font size, tab width and wrap, reconfigurable at run time. */
export const prefsCompartment = new Compartment();

export function editorPrefs(p: { fontSize: number; tabWidth: number; wrap: boolean }): Extension {
  return [
    EditorView.theme({ "&": { fontSize: `${p.fontSize}px` } }),
    EditorState.tabSize.of(p.tabWidth),
    p.wrap ? EditorView.lineWrapping : [],
  ];
}

export const linkTheme = EditorView.baseTheme({
  ".cm-inc-link": { textDecoration: "underline dotted", textUnderlineOffset: "3px" },
  "&.cm-mod-held .cm-inc-link": { textDecoration: "underline", color: "var(--accent)", cursor: "pointer" },
  ".cm-lintRange-error": { textDecorationColor: "var(--err, #d13438)" },
});
