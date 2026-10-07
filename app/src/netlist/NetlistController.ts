import { defaultKeymap, history, historyKeymap, indentWithTab, redo, undo } from "@codemirror/commands";
import { bracketMatching, foldGutter, indentOnInput } from "@codemirror/language";
import { highlightSelectionMatches, openSearchPanel, search, searchKeymap } from "@codemirror/search";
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
import { basename, bridge } from "../bridge";
import type { FileFilter } from "../bridge/types";
import { decodeText, encodeLtspiceText, type TextEncoding } from "../util/textio";
import { DocController } from "../workspace/types";
import { spiceAssist, spiceHoverDocs } from "./spiceAssist";
import { spiceHighlight, spiceLanguage } from "./spiceLanguage";

const editorTheme = EditorView.theme({
  "&": { height: "100%", backgroundColor: "var(--sch-bg)", color: "var(--fg-0)", fontSize: "13px" },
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
});

let untitled = 0;

/** A SPICE netlist (.cir/.net/.sp) or read-only text (e.g. a .log). */
export class NetlistController extends DocController {
  readonly kind = "netlist" as const;
  readonly context = "netlist" as const;
  readonly view: EditorView;
  readonly readOnly: boolean;
  private savedDoc: string;
  private encoding: TextEncoding;
  private eol: "\n" | "\r\n";
  private name: string;
  private cursor = { line: 1, col: 1 };

  constructor(path: string | null, text: string, opts: { readOnly?: boolean; encoding?: TextEncoding; eol?: "\n" | "\r\n"; name?: string } = {}) {
    super(path);
    this.readOnly = opts.readOnly ?? false;
    this.encoding = opts.encoding ?? "windows-1252";
    this.eol = opts.eol ?? "\n";
    this.name = opts.name ?? (path ? basename(path) : `Untitled${++untitled}.cir`);
    const normalized = text.replace(/\r\n?/g, "\n");
    this.savedDoc = normalized;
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
          keymap.of([...defaultKeymap, ...searchKeymap, ...historyKeymap, indentWithTab]),
          spiceLanguage,
          spiceHighlight,
          this.readOnly ? spiceHoverDocs() : spiceAssist(),
          editorTheme,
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
  }

  static async open(path: string, opts: { readOnly?: boolean } = {}): Promise<NetlistController> {
    const bytes = await bridge.readFile(path);
    const d = decodeText(bytes);
    return new NetlistController(path, d.text, { ...opts, encoding: d.encoding, eol: d.eol });
  }

  text(): string {
    return this.view.state.doc.toString();
  }

  title(): string {
    return this.name;
  }

  isDirty(): boolean {
    return !this.readOnly && this.text() !== this.savedDoc;
  }

  saveFilters(): FileFilter[] | undefined {
    if (this.readOnly) return undefined;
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
  setText(text: string): void {
    const normalized = text.replace(/\r\n?/g, "\n");
    this.view.dispatch({ changes: { from: 0, to: this.view.state.doc.length, insert: normalized } });
    if (this.readOnly) this.savedDoc = normalized;
  }

  statusText(): string {
    return `Ln ${this.cursor.line}, Col ${this.cursor.col}${this.readOnly ? " · read-only" : ""}`;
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

  gotoLine(n: number): void {
    const doc = this.view.state.doc;
    const line = doc.line(Math.max(1, Math.min(doc.lines, n)));
    this.view.dispatch({ selection: EditorSelection.cursor(line.from), scrollIntoView: true });
    this.view.focus();
  }

  dispose(): void {
    this.view.destroy();
  }
}
