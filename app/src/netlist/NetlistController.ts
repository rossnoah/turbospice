import { defaultKeymap, history, historyKeymap, indentWithTab, redo, undo } from "@codemirror/commands";
import { bracketMatching, foldGutter, indentOnInput } from "@codemirror/language";
import { forceLinting } from "@codemirror/lint";
import { findNext, findPrevious, getSearchQuery, highlightSelectionMatches, openSearchPanel, search, searchKeymap } from "@codemirror/search";
import { EditorSelection, EditorState } from "@codemirror/state";
import {
  crosshairCursor,
  drawSelection,
  EditorView,
  highlightActiveLine,
  highlightActiveLineGutter,
  highlightSpecialChars,
  keymap,
  lineNumbers,
  rectangularSelection,
} from "@codemirror/view";
import { basename, bridge, extname } from "../bridge";
import type { RunDiagnostic } from "../bridge/engine";
import { netlistCheck } from "../bridge/netlistTools";
import type { FileFilter } from "../bridge/types";
import { libArgs, settings } from "../settings/settings";
import { Emitter } from "../util/store";
import { decodeText, encodeLtspiceText, type TextEncoding } from "../util/textio";
import { DocController } from "../workspace/types";
import { goToDefinition, modClickAt, probeAt } from "./actions";
import { clickGestures, editorPrefs, includeLinks, linkTheme, netlistLint, netlisterMarkerView, prefsCompartment } from "./editorExtensions";
import { outline, type OutlineItem } from "./netlistText";
import { spiceAssist, spiceHoverDocs } from "./spiceAssist";
import { spiceHighlight, spiceLanguage } from "./spiceLanguage";

const editorTheme = EditorView.theme({
  "&": { height: "100%", backgroundColor: "var(--sch-bg)", color: "var(--fg-0)" },
  ".cm-scroller": { fontFamily: "var(--font-mono)", lineHeight: "1.6" },
  ".cm-content": { caretColor: "var(--accent)", padding: "8px 0" },
  ".cm-gutters": { backgroundColor: "var(--bg-1)", color: "var(--fg-2)", border: "none", borderRight: "1px solid var(--border)" },
  ".cm-activeLine": { backgroundColor: "color-mix(in srgb, var(--accent) 6%, transparent)" },
  ".cm-activeLineGutter": { backgroundColor: "color-mix(in srgb, var(--accent) 10%, transparent)", color: "var(--fg-0)" },
  "&.cm-focused .cm-cursor": { borderLeftColor: "var(--accent)", borderLeftWidth: "2px" },
  "&.cm-focused .cm-selectionBackground, .cm-selectionBackground, ::selection": {
    backgroundColor: "color-mix(in srgb, var(--accent) 28%, transparent) !important",
  },
  ".cm-panels": { backgroundColor: "var(--bg-1)", color: "var(--fg-0)", borderColor: "var(--border)" },
  ".cm-searchMatch": { backgroundColor: "color-mix(in srgb, var(--warn) 30%, transparent)" },
  ".cm-textfield": { backgroundColor: "var(--bg-2)", border: "1px solid var(--border)", color: "var(--fg-0)", borderRadius: "4px" },
  ".cm-button": { backgroundImage: "none", backgroundColor: "var(--bg-2)", border: "1px solid var(--border)", color: "var(--fg-0)", borderRadius: "4px" },
  ".cm-tooltip-lint": { backgroundColor: "var(--bg-1)", color: "var(--fg-0)", border: "1px solid var(--border)" },
});

/** Model-library extensions: opened editable, not runnable, no title line. */
export const LIBRARY_EXTS = [".lib", ".sub", ".mod", ".inc"];

let untitled = 0;

/** Font size of the netlist editor including the per-session zoom (Ctrl+= / Ctrl+-). */
export const netlistZoom = { delta: 0, changed: new Emitter() };

/** A SPICE netlist (.cir/.net/.sp), a model library (.lib/.sub/...), or read-only text (e.g. a .log). */
export class NetlistController extends DocController {
  readonly kind = "netlist" as const;
  readonly context = "netlist" as const;
  readonly view: EditorView;
  readonly readOnly: boolean;
  /** A model library (.lib/.sub/.mod/.inc): no Run, only syntax is checked. */
  readonly isLibrary: boolean;
  /** Fires when the live check results change. */
  readonly lintChanged = new Emitter();
  private savedDoc: string;
  private encoding: TextEncoding;
  private eol: "\n" | "\r\n";
  private name: string;
  private cursor = { line: 1, col: 1 };
  private lint: RunDiagnostic[] = [];
  private outlineCache: { text: string; items: OutlineItem[] } | null = null;
  private unsubs: (() => void)[] = [];

  constructor(path: string | null, text: string, opts: { readOnly?: boolean; encoding?: TextEncoding; eol?: "\n" | "\r\n"; name?: string; library?: boolean } = {}) {
    super(path);
    this.readOnly = opts.readOnly ?? false;
    this.isLibrary = !this.readOnly && (opts.library ?? (!!path && LIBRARY_EXTS.includes(extname(path))));
    this.encoding = opts.encoding ?? "windows-1252";
    this.eol = opts.eol ?? "\n";
    this.name = opts.name ?? (path ? basename(path) : `Untitled${++untitled}.cir`);
    const normalized = text.replace(/\r\n?/g, "\n");
    this.savedDoc = normalized;
    const checkable = !this.readOnly && !(path && extname(path) === ".log");
    this.view = new EditorView({
      state: EditorState.create({
        doc: normalized,
        extensions: [
          lineNumbers(),
          highlightActiveLineGutter(),
          highlightSpecialChars(),
          history(),
          foldGutter(),
          drawSelection(),
          EditorState.allowMultipleSelections.of(true),
          indentOnInput(),
          bracketMatching(),
          rectangularSelection(),
          crosshairCursor(),
          highlightActiveLine(),
          highlightSelectionMatches(),
          search({ top: true }),
          keymap.of([{ key: "F12", run: (v) => (void goToDefinition(this, v.state.selection.main.head), true) }, ...defaultKeymap, ...searchKeymap, ...historyKeymap, indentWithTab]),
          spiceLanguage,
          spiceHighlight,
          this.readOnly ? spiceHoverDocs() : spiceAssist(),
          editorTheme,
          linkTheme,
          includeLinks,
          netlisterMarkerView(this.readOnly),
          clickGestures({ modClick: (_v, pos) => modClickAt(this, pos), altClick: (_v, pos) => probeAt(this, pos) }),
          checkable ? netlistLint((t) => netlistCheck(this.path, t, this.isLibrary, libArgs()), (d) => this.setLint(d)) : [],
          prefsCompartment.of(editorPrefs(NetlistController.prefs())),
          EditorState.readOnly.of(this.readOnly),
          EditorView.updateListener.of((u) => {
            if (u.docChanged || u.selectionSet) {
              const head = u.state.selection.main.head;
              const line = u.state.doc.lineAt(head);
              this.cursor = { line: line.number, col: head - line.from + 1 };
              this.changed.emit();
            }
          }),
        ],
      }),
    });
    this.view.dom.addEventListener("contextmenu", (e) => {
      e.preventDefault();
      // The click also places the cursor (so menu items act on that line).
      const pos = this.view.posAtCoords({ x: e.clientX, y: e.clientY });
      if (pos !== null && !this.view.state.selection.ranges.some((r) => !r.empty && pos >= r.from && pos <= r.to)) {
        this.view.dispatch({ selection: EditorSelection.cursor(pos) });
      }
      void import("./menu").then((m) => m.showNetlistMenu(this, e.clientX, e.clientY));
    });
    const reconfigure = () => this.view.dispatch({ effects: prefsCompartment.reconfigure(editorPrefs(NetlistController.prefs())) });
    let last = settings.get();
    this.unsubs.push(
      settings.subscribe(() => {
        const s = settings.get();
        if (s.netlistFontSize !== last.netlistFontSize || s.netlistTabWidth !== last.netlistTabWidth || s.netlistWrap !== last.netlistWrap) reconfigure();
        last = s;
      }),
      netlistZoom.changed.subscribe(reconfigure),
    );
  }

  static prefs(): { fontSize: number; tabWidth: number; wrap: boolean } {
    const s = settings.get();
    return { fontSize: Math.max(6, Math.min(48, (s.netlistFontSize || 13) + netlistZoom.delta)), tabWidth: s.netlistTabWidth || 8, wrap: !!s.netlistWrap };
  }

  static async open(path: string, opts: { readOnly?: boolean } = {}): Promise<NetlistController> {
    const bytes = await bridge.readFile(path);
    const d = decodeText(bytes);
    return new NetlistController(path, d.text, { ...opts, encoding: d.encoding, eol: d.eol });
  }

  text(): string {
    return this.view.state.doc.toString();
  }

  /** Circuit decks start with a title line; model libraries don't. */
  hasTitle(): boolean {
    return !this.isLibrary;
  }

  title(): string {
    return this.name;
  }

  isDirty(): boolean {
    return !this.readOnly && this.text() !== this.savedDoc;
  }

  saveFilters(): FileFilter[] | undefined {
    if (this.readOnly) return undefined;
    if (this.isLibrary) return [{ name: "Model library", extensions: ["lib", "sub", "mod", "inc"] }];
    return [{ name: "SPICE netlist", extensions: ["cir", "net", "sp", "spice", "txt"] }];
  }

  async save(path: string): Promise<void> {
    const text = this.text();
    const out = this.eol === "\r\n" ? text.replace(/\n/g, "\r\n") : text;
    await bridge.writeFile(path, encodeLtspiceText(out, this.encoding === "windows-1252" ? undefined : this.encoding));
    this.path = path;
    this.name = basename(path);
    this.savedDoc = text;
    this.changed.emit();
  }

  /** Replace the text (e.g. reloading a log). */
  /** Replace the whole text. `saved`: the text is what the file now holds (not a modification). */
  setText(text: string, saved = this.readOnly): void {
    const normalized = text.replace(/\r\n?/g, "\n");
    if (saved) this.savedDoc = normalized;
    this.view.dispatch({ changes: { from: 0, to: this.view.state.doc.length, insert: normalized } });
    if (saved) this.changed.emit();
  }

  // ------------------------------------------------------------ live check

  private setLint(d: RunDiagnostic[]): void {
    const same = d.length === this.lint.length && d.every((x, i) => x.message === this.lint[i].message && x.line === this.lint[i].line);
    this.lint = d;
    if (!same) {
      this.lintChanged.emit();
      this.changed.emit();
    }
  }

  /** Problems found by the live check (latest text). */
  problems(): readonly RunDiagnostic[] {
    return this.lint;
  }

  /** Re-check now (tests). */
  relint(): void {
    forceLinting(this.view);
  }

  // ------------------------------------------------------------ outline

  outline(): OutlineItem[] {
    const t = this.text();
    if (this.outlineCache?.text !== t) this.outlineCache = { text: t, items: outline(t, this.hasTitle()) };
    return this.outlineCache.items;
  }

  // ------------------------------------------------------------ editing helpers

  cursorLine(): number {
    return this.cursor.line;
  }

  /** Replace physical lines `from..to` (1-based, inclusive) with `text`. */
  replaceLines(from: number, to: number, text: string): void {
    const doc = this.view.state.doc;
    const a = doc.line(from);
    const b = doc.line(Math.min(doc.lines, to));
    this.view.dispatch({ changes: { from: a.from, to: b.to, insert: text }, selection: EditorSelection.cursor(a.from + text.length), scrollIntoView: true });
  }

  /** Insert `text` as a new line after physical line `n`. */
  insertLineAfter(n: number, text: string): void {
    const doc = this.view.state.doc;
    const l = doc.line(Math.max(1, Math.min(doc.lines, n)));
    this.view.dispatch({ changes: { from: l.to, insert: `\n${text}` }, selection: EditorSelection.cursor(l.to + 1 + text.length), scrollIntoView: true });
  }

  statusText(): string {
    const errs = this.lint.filter((d) => d.severity === "error").length;
    const warns = this.lint.filter((d) => d.severity === "warning").length;
    const probs = errs || warns ? ` · ${errs} error${errs === 1 ? "" : "s"}, ${warns} warning${warns === 1 ? "" : "s"}` : "";
    return `Ln ${this.cursor.line}, Col ${this.cursor.col}${this.readOnly ? " · read-only" : this.isLibrary ? " · model library" : ""}${probs}`;
  }

  focus(): void {
    this.view.focus();
  }

  undo(): void {
    undo(this.view);
  }

  redo(): void {
    redo(this.view);
  }

  find(): void {
    openSearchPanel(this.view);
  }

  /** Find Next / Previous with the search panel's query (opens the panel when there is none). */
  findNext(dir: 1 | -1): void {
    if (!getSearchQuery(this.view.state).search) {
      openSearchPanel(this.view);
      return;
    }
    if (dir === 1) findNext(this.view);
    else findPrevious(this.view);
  }

  gotoLine(n: number): void {
    const doc = this.view.state.doc;
    const line = doc.line(Math.max(1, Math.min(doc.lines, n)));
    this.view.dispatch({ selection: EditorSelection.cursor(line.from), scrollIntoView: true });
    this.view.focus();
  }

  dispose(): void {
    for (const u of this.unsubs) u();
    this.unsubs = [];
    this.view.destroy();
  }
}
