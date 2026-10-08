/**
 * CodeMirror extensions of the netlist editor: live lint from the engine,
 * clickable include paths (Ctrl/⌘+click opens), Ctrl/⌘+click and F12 go to
 * a definition, Alt+click probes a node or element, and the font, tab-width
 * and wrap preferences.
 */
import { linter, lintGutter, type Diagnostic as CmDiagnostic } from "@codemirror/lint";
import { Compartment, EditorState, RangeSetBuilder, type Extension, type Text } from "@codemirror/state";
import { Decoration, EditorView, ViewPlugin, WidgetType, type DecorationSet, type ViewUpdate } from "@codemirror/view";
import type { RunDiagnostic } from "../bridge/engine";
import { includeRange, netlisterMarkers } from "./netlistText";
import { platformText } from "../commands/platformText";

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

const linkMark = Decoration.mark({ class: "cm-inc-link", attributes: { title: platformText("Ctrl+click to open this file") } });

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

// ---------------------------------------------------------------- netlister markers

const SECTION_TIP = (element: string, inst: string) =>
  `The schematic part ${inst}, written to the file as ${element}: LTspice's netlister marks schematic instance names with §. Results call it ${inst} (${/^x/i.test(element) ? `Ix(${inst}:pin)` : `I(${inst})`}).`;
const ANNOTATION_TIP = (items: string[]) =>
  `Back-annotation comment written by the netlister (;§pnba): the symbol's pin names in node order${items.length ? ` (${items.join(", ")})` : ""}. The simulator ignores it.`;

/** The `;§pnba …` comment of a read-only netlist, shown as a small "pins: …" chip. */
class AnnotationChip extends WidgetType {
  constructor(
    readonly kind: string,
    readonly items: string[],
  ) {
    super();
  }
  eq(o: AnnotationChip): boolean {
    return o.kind === this.kind && o.items.join(")") === this.items.join(")");
  }
  toDOM(): HTMLElement {
    const el = document.createElement("span");
    el.className = "cm-backanno";
    el.title = ANNOTATION_TIP(this.items);
    el.textContent = this.kind === "pnba" ? `pins: ${this.items.join(" · ")}` : `;§${this.kind}`;
    return el;
  }
  ignoreEvent(): boolean {
    return false;
  }
}

function markerDecorations(view: EditorView, readOnly: boolean): DecorationSet {
  const b = new RangeSetBuilder<Decoration>();
  for (const { from, to } of view.visibleRanges) {
    let pos = from;
    while (pos <= to) {
      const line = view.state.doc.lineAt(pos);
      if (line.text.includes("§")) {
        const m = netlisterMarkers(line.text);
        if (m.section) {
          const at = line.from + m.section.at;
          const tip = SECTION_TIP(m.section.element, m.section.inst);
          if (readOnly && m.section.elide) {
            // Generated netlist: show the schematic name (`X1`); the file keeps `X§X1` for LTspice.
            // `R§Load` keeps its prefix: `Load` alone would read as an inductor.
            b.add(at - 1, at + 1, Decoration.replace({}));
            b.add(at + 1, at + 1 + m.section.inst.length, Decoration.mark({ class: "cm-section-inst", attributes: { title: tip } }));
          } else b.add(at, at + 1, Decoration.mark({ class: "cm-section-sign", attributes: { title: tip } }));
        }
        if (m.annotation) {
          const a = m.annotation;
          b.add(
            line.from + a.from,
            line.from + a.to,
            readOnly
              ? Decoration.replace({ widget: new AnnotationChip(a.kind, a.items) })
              : Decoration.mark({ class: "cm-backanno-text", attributes: { title: ANNOTATION_TIP(a.items) } }),
          );
        }
      }
      pos = line.to + 1;
    }
  }
  return b.finish();
}

/**
 * Explain LTspice's netlister markers: a tooltip on the `§` of `X§X1`, and
 * the `;§pnba` pin-name comment folded into a "pins: …" chip in read-only
 * (generated) netlists, dimmed with a tooltip in editable ones.
 */
export function netlisterMarkerView(readOnly: boolean): Extension {
  return ViewPlugin.fromClass(
    class {
      decorations: DecorationSet;
      constructor(view: EditorView) {
        this.decorations = markerDecorations(view, readOnly);
      }
      update(u: ViewUpdate) {
        if (u.docChanged || u.viewportChanged) this.decorations = markerDecorations(u.view, readOnly);
      }
    },
    { decorations: (v) => v.decorations },
  );
}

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
  ".cm-section-sign": { opacity: "0.45", cursor: "help" },
  ".cm-section-inst": { cursor: "help", textDecoration: "underline dotted", textDecorationColor: "color-mix(in srgb, currentColor 40%, transparent)" },
  ".cm-backanno-text": { opacity: "0.55", cursor: "help" },
  ".cm-backanno": {
    marginLeft: "1.2ch",
    padding: "0 5px",
    borderRadius: "3px",
    border: "1px solid var(--border, #c8c8c8)",
    background: "var(--bg-2, #f3f3f3)",
    color: "var(--fg-2, #6b6b6b)",
    fontSize: "0.85em",
    fontStyle: "italic",
    cursor: "help",
  },
});
