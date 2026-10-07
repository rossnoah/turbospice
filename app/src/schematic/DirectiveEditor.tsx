/**
 * Small CodeMirror editor for schematic text: SPICE directives (highlighting,
 * autocomplete, hover docs) or plain comments. Drop-in replacement for the
 * <textarea> in the text dialog.
 *
 * Keyboard contract inside a Dialog:
 * - Enter inserts a newline (or accepts a completion) and never reaches the
 *   Dialog, so it does not submit. With `enterSubmits`, Enter calls
 *   `onSubmit` instead (unless a completion popup is open) and Shift+Enter
 *   inserts the newline (P1-13).
 * - Mod-Enter calls `onSubmit` when given; otherwise it bubbles to the Dialog.
 * - Escape closes an open completion popup only; with no popup it bubbles so
 *   the Dialog closes.
 */
import { completionStatus } from "@codemirror/autocomplete";
import { defaultKeymap, history, historyKeymap, insertNewlineAndIndent } from "@codemirror/commands";
import { Compartment, EditorState, Prec, type Extension } from "@codemirror/state";
import { drawSelection, EditorView, keymap, placeholder as placeholderExt, tooltips } from "@codemirror/view";
import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { spiceAssist } from "../netlist/spiceAssist";
import { spiceHighlight, spiceLanguage } from "../netlist/spiceLanguage";
import "./directiveEditor.css";

export interface DirectiveEditorProps {
  value: string;
  onChange: (value: string) => void;
  kind: "directive" | "comment";
  /** Called on Cmd/Ctrl+Enter. */
  onSubmit?: () => void;
  /** Plain Enter submits too; Shift+Enter inserts a newline. */
  enterSubmits?: boolean;
  autoFocus?: boolean;
  /** Visible height in lines (default 6). The box is vertically resizable. */
  rows?: number;
  placeholder?: string;
  /** Extra completion sources (read lazily on each completion). */
  params?: () => string[];
  nets?: () => string[];
  models?: () => string[];
  className?: string;
  "aria-label"?: string;
}

function kindExtensions(kind: DirectiveEditorProps["kind"], assist: Extension, ph: string | undefined): Extension {
  const common = ph ? [placeholderExt(ph)] : [];
  if (kind === "directive") {
    return [
      ...common,
      spiceLanguage,
      spiceHighlight,
      assist,
      EditorView.contentAttributes.of({ spellcheck: "false", autocorrect: "off", autocapitalize: "off" }),
    ];
  }
  return [...common, EditorView.lineWrapping, EditorView.contentAttributes.of({ spellcheck: "true" })];
}

export function DirectiveEditor(props: DirectiveEditorProps) {
  const { value, kind, autoFocus, rows = 6, placeholder, className } = props;
  const hostRef = useRef<HTMLDivElement>(null);
  const viewRef = useRef<EditorView | null>(null);
  const [kindComp] = useState(() => new Compartment());
  // latest props for callbacks created once
  const live = useRef(props);
  useEffect(() => {
    live.current = props;
  });
  const [assist] = useState(() =>
    spiceAssist({
      params: () => live.current.params?.() ?? [],
      nets: () => live.current.nets?.() ?? [],
      models: () => live.current.models?.() ?? [],
    }),
  );
  /** Escape arrived while the completion popup was open. */
  const escClosesPopup = useRef(false);

  // create the view once
  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;
    const view = new EditorView({
      parent: host,
      state: EditorState.create({
        doc: live.current.value,
        extensions: [
          Prec.highest(
            keymap.of([
              {
                key: "Mod-Enter",
                // without onSubmit, leave the key unhandled so it reaches the Dialog
                run: () => {
                  const submit = live.current.onSubmit;
                  submit?.();
                  return !!submit;
                },
              },
              {
                key: "Enter",
                // Enter accepts the dialog, but an open completion popup takes it first.
                run: (view) => {
                  const submit = live.current.onSubmit;
                  if (!live.current.enterSubmits || !submit || completionStatus(view.state) === "active") return false;
                  submit();
                  return true;
                },
              },
              {
                key: "Shift-Enter",
                run: (view) => (live.current.enterSubmits ? insertNewlineAndIndent(view) : false),
              },
            ]),
          ),
          history(),
          drawSelection(),
          // Mod-Enter is reserved for submitting (default: insertBlankLine)
          keymap.of([...defaultKeymap.filter((b) => b.key !== "Mod-Enter"), ...historyKeymap]),
          // keep popups out of the dialog's overflow and above the modal
          tooltips({ parent: document.body }),
          kindComp.of(kindExtensions(live.current.kind, assist, live.current.placeholder)),
          EditorView.updateListener.of((u) => {
            if (u.docChanged) {
              const text = u.state.doc.toString();
              if (text !== live.current.value) live.current.onChange(text);
            }
          }),
        ],
      }),
    });
    viewRef.current = view;
    return () => {
      view.destroy();
      viewRef.current = null;
    };
  }, [kindComp, assist]);

  // kind / placeholder switch
  useEffect(() => {
    viewRef.current?.dispatch({ effects: kindComp.reconfigure(kindExtensions(kind, assist, placeholder)) });
  }, [kind, placeholder, kindComp, assist]);

  // external value changes
  useEffect(() => {
    const view = viewRef.current;
    if (!view) return;
    const cur = view.state.doc.toString();
    if (cur !== value) view.dispatch({ changes: { from: 0, to: cur.length, insert: value } });
  }, [value]);

  useEffect(() => {
    if (!autoFocus) return;
    // after the Dialog's own initial-focus effect, which runs after ours
    const id = requestAnimationFrame(() => {
      const view = viewRef.current;
      if (!view) return;
      view.focus();
      view.dispatch({ selection: { anchor: view.state.doc.length } });
    });
    return () => cancelAnimationFrame(id);
  }, [autoFocus]);

  const onKeyDownCapture = (e: KeyboardEvent) => {
    const view = viewRef.current;
    escClosesPopup.current = e.key === "Escape" && !!view && completionStatus(view.state) !== null;
  };
  const onKeyDown = (e: KeyboardEvent) => {
    if (e.key === "Escape") {
      if (escClosesPopup.current) e.stopPropagation();
      escClosesPopup.current = false;
    } else if (e.key === "Enter") {
      const mod = e.metaKey || e.ctrlKey;
      if (!mod || live.current.onSubmit) e.stopPropagation();
    }
  };

  return (
    <div
      ref={hostRef}
      className={`ts-directive-editor ${kind}${className ? ` ${className}` : ""}`}
      style={{ ["--de-rows" as string]: rows }}
      aria-label={props["aria-label"]}
      onKeyDownCapture={onKeyDownCapture}
      onKeyDown={onKeyDown}
    />
  );
}
