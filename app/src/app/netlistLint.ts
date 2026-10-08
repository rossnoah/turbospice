/**
 * Run diagnostics as lint markers in a netlist editor: a wavy underline on
 * the offending range, a tinted line with the message as its tooltip, and
 * "next problem" navigation (F8). Added to an existing CodeMirror view from
 * outside (`StateEffect.appendConfig`), so the netlist editor itself needs no
 * changes; the markers clear on the next run or when cleared explicitly.
 */
import { EditorSelection, StateEffect, StateField, type Extension, type Range } from "@codemirror/state";
import { Decoration, EditorView, type DecorationSet } from "@codemirror/view";
import type { RunDiagnostic } from "../bridge/engine";

/** One marker, in document positions. */
export interface LintMark {
  from: number;
  to: number;
  line: number;
  /** Start of the marker's line (for the line decoration). */
  lineStart?: number;
  severity: "error" | "warning" | "info";
  message: string;
}

const setMarks = StateEffect.define<LintMark[]>();

const marksField = StateField.define<{ marks: LintMark[]; deco: DecorationSet }>({
  create: () => ({ marks: [], deco: Decoration.none }),
  update(v, tr) {
    for (const e of tr.effects) if (e.is(setMarks)) return { marks: e.value, deco: decorations(e.value) };
    if (!tr.docChanged) return v;
    // Keep markers attached to their text while editing.
    const marks = v.marks.map((m) => ({ ...m, from: tr.changes.mapPos(m.from), to: tr.changes.mapPos(m.to, 1), lineStart: m.lineStart === undefined ? undefined : tr.changes.mapPos(m.lineStart) }));
    return { marks, deco: v.deco.map(tr.changes) };
  },
  provide: (f) => EditorView.decorations.from(f, (v) => v.deco),
});

function decorations(marks: LintMark[]): DecorationSet {
  const r: Range<Decoration>[] = [];
  for (const m of marks) {
    r.push(Decoration.line({ class: `ts-lint-line ${m.severity}`, attributes: { title: m.message } }).range(lineStart(m)));
    if (m.to > m.from) r.push(Decoration.mark({ class: `ts-lint-mark ${m.severity}`, attributes: { title: m.message } }).range(m.from, m.to));
  }
  return Decoration.set(r, true);
}

function lineStart(m: LintMark): number {
  return m.lineStart ?? m.from;
}

const theme = EditorView.baseTheme({
  ".ts-lint-mark.error": { textDecoration: "underline wavy #d03030", textUnderlineOffset: "3px" },
  ".ts-lint-mark.warning": { textDecoration: "underline wavy #c88a00", textUnderlineOffset: "3px" },
  ".ts-lint-mark.info": { textDecoration: "underline dotted #3a7bd5", textUnderlineOffset: "3px" },
  ".ts-lint-line.error": { backgroundColor: "rgba(208, 48, 48, 0.09)", boxShadow: "inset 3px 0 0 #d03030" },
  ".ts-lint-line.warning": { backgroundColor: "rgba(200, 138, 0, 0.09)", boxShadow: "inset 3px 0 0 #c88a00" },
  ".ts-lint-line.info": { backgroundColor: "rgba(58, 123, 213, 0.07)" },
});

const installed = new WeakSet<EditorView>();

function ensure(view: EditorView): void {
  if (installed.has(view)) return;
  installed.add(view);
  const ext: Extension = [marksField, theme];
  view.dispatch({ effects: StateEffect.appendConfig.of(ext) });
}

/** Turn diagnostics (1-based line/col, for this file) into markers. */
export function marksFor(text: string, diags: readonly RunDiagnostic[]): LintMark[] {
  const lines = text.split("\n");
  const starts: number[] = [];
  let pos = 0;
  for (const l of lines) {
    starts.push(pos);
    pos += l.length + 1;
  }
  const out: LintMark[] = [];
  for (const d of diags) {
    if (!d.line || d.line < 1 || d.line > lines.length) continue;
    const i = d.line - 1;
    const len = lines[i].length;
    const c0 = Math.max(0, Math.min(len, (d.col ?? 1) - 1));
    let c1 = d.end_line === d.line && d.end_col ? Math.min(len, d.end_col - 1) : len;
    if (c1 <= c0) c1 = Math.min(len, c0 + 1);
    // Without a column, underline the statement (not its leading spaces).
    const lead = d.col ? c0 : lines[i].length - lines[i].trimStart().length;
    out.push({
      from: starts[i] + lead,
      to: starts[i] + Math.max(lead, c1),
      line: d.line,
      lineStart: starts[i],
      severity: d.severity === "note" ? "info" : d.severity,
      message: d.message,
    });
  }
  return out.sort((a, b) => a.from - b.from);
}

/** Show `diags` as markers in `view` (replacing earlier ones). */
export function setLintDiagnostics(view: EditorView, diags: readonly RunDiagnostic[]): LintMark[] {
  ensure(view);
  const marks = marksFor(view.state.doc.toString(), diags);
  view.dispatch({ effects: setMarks.of(marks) });
  return marks;
}

export function clearLint(view: EditorView): void {
  if (installed.has(view)) view.dispatch({ effects: setMarks.of([]) });
}

/** Current markers of a view. */
export function lintMarks(view: EditorView): LintMark[] {
  return installed.has(view) ? (view.state.field(marksField, false)?.marks ?? []) : [];
}

/** Move the cursor to the next (or previous) marker after the cursor; wraps around. False if none. */
export function gotoNextMark(view: EditorView, backwards = false): boolean {
  const marks = lintMarks(view);
  if (!marks.length) return false;
  const head = view.state.selection.main.head;
  const next = backwards ? ([...marks].reverse().find((m) => m.from < head) ?? marks[marks.length - 1]) : (marks.find((m) => m.from > head) ?? marks[0]);
  view.dispatch({ selection: EditorSelection.cursor(next.from), scrollIntoView: true });
  view.focus();
  return true;
}

/** Message of the marker under the cursor, if any (for the status bar). */
export function markAtCursor(view: EditorView): LintMark | null {
  const head = view.state.selection.main.head;
  const line = view.state.doc.lineAt(head).number;
  return lintMarks(view).find((m) => m.line === line) ?? null;
}
