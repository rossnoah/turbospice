/**
 * Promise-based modal dialogs. `openModal` renders into the `<ModalHost/>`
 * mounted by the app shell and resolves when the dialog closes.
 *
 *   const name = await openModal<string | null>((close) => (
 *     <Dialog title="Net name" onClose={() => close(null)}>...</Dialog>
 *   ));
 */
import { useEffect, useRef, type ReactNode } from "react";
import { X } from "lucide-react";
import { Emitter, Store, useStore } from "../util/store";
import { isPhone } from "../app/phone/phone";

interface ModalEntry {
  id: number;
  node: ReactNode;
}

const modals = new Store<ModalEntry[]>([]);
let seq = 0;
/** Fires when a dialog opens (the shell ends editor tools then). */
export const modalOpened = new Emitter();

export function openModal<T>(render: (close: (value: T) => void) => ReactNode): Promise<T> {
  modalOpened.emit();
  return new Promise<T>((resolve) => {
    const id = ++seq;
    const close = (v: T) => {
      modals.set((m) => m.filter((e) => e.id !== id));
      resolve(v);
    };
    modals.set((m) => [...m, { id, node: render(close) }]);
  });
}

export function anyModalOpen(): boolean {
  return modals.get().length > 0;
}

export function ModalHost() {
  const list = useStore(modals);
  return (
    <>
      {list.map((m) => (
        <div key={m.id} className="ts-modal-backdrop">
          {m.node}
        </div>
      ))}
    </>
  );
}

export interface DialogProps {
  title: string;
  children: ReactNode;
  footer?: ReactNode;
  onClose: () => void;
  /** Called on Enter (outside textareas). */
  onSubmit?: () => void;
  width?: number;
  /** Extra class on the dialog element (sizing, layout). */
  className?: string;
  /** Controls in the header, before the close button (Settings: its search field). */
  headerExtra?: ReactNode;
}

/** Input types whose text can be selected (`select()` is a no-op or throws on others). */
const SELECTABLE = new Set(["text", "search", "url", "tel", "password", ""]);

/** Multi-line editors where plain Enter inserts a newline (Ctrl/Cmd+Enter submits). */
function isMultiline(t: EventTarget | null): boolean {
  if (t instanceof HTMLTextAreaElement) return true;
  return t instanceof HTMLElement && !!t.closest(".cm-editor");
}

export function Dialog({ title, children, footer, onClose, onSubmit, width, className, headerExtra }: DialogProps) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    // A field that focused itself (React autoFocus) wins; otherwise the first field.
    const active = document.activeElement;
    // (Header buttons don't count; a field in the header, like Settings' search, does.)
    if (active instanceof HTMLElement && active !== el && el.contains(active) && !(active.closest(".ts-dialog-header") && active instanceof HTMLButtonElement)) {
      // The focused value is pre-selected, so typing replaces it.
      if (active instanceof HTMLInputElement && SELECTABLE.has(active.type)) active.select();
      return;
    }
    // Phones: focusing a field brings up the keyboard over half the dialog; wait for a tap.
    if (isPhone()) {
      el.focus({ preventScroll: true });
      return;
    }
    const first =
      el.querySelector<HTMLElement>(".ts-dialog-body :is(input:not([type=checkbox]):not([type=radio]), textarea, select, [contenteditable=true])") ??
      el.querySelector<HTMLElement>(".ts-dialog-footer .primary, .ts-dialog-body button, .ts-dialog-footer button");
    first?.focus();
    if (first instanceof HTMLInputElement) first.select();
  }, []);
  // Escape still closes the topmost dialog when focus fell outside it
  // (e.g. the focused button was removed from the DOM).
  const closeRef = useRef(onClose);
  useEffect(() => {
    closeRef.current = onClose;
  });
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented) return;
      const el = ref.current;
      if (!el) return;
      const t = e.target instanceof Node ? e.target : null;
      if (t && t instanceof Element && t.closest(".ts-dialog")) return;
      const all = document.querySelectorAll(".ts-dialog");
      if (all[all.length - 1] !== el) return;
      e.preventDefault();
      closeRef.current();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  return (
    <div
      ref={ref}
      tabIndex={-1}
      className={className ? `ts-dialog ${className}` : "ts-dialog"}
      role="dialog"
      aria-label={title}
      style={width ? { width } : undefined}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.defaultPrevented) return;
        if (e.key === "Escape") {
          e.preventDefault();
          onClose();
        } else if (e.key === "Enter" && onSubmit && !(isMultiline(e.target) && !e.metaKey && !e.ctrlKey)) {
          e.preventDefault();
          onSubmit();
        }
      }}
    >
      <div className="ts-dialog-header">
        <span>{title}</span>
        {headerExtra}
        <button className="ts-icon-btn" onClick={onClose} aria-label="Close">
          <X size={16} />
        </button>
      </div>
      <div className="ts-dialog-body">{children}</div>
      {footer && <div className="ts-dialog-footer">{footer}</div>}
    </div>
  );
}

/** Simple confirm dialog. Resolves to the chosen button key. */
export function confirmDialog<K extends string>(
  title: string,
  message: string,
  buttons: { key: K; label: string; primary?: boolean; danger?: boolean }[],
  cancelKey: K,
): Promise<K> {
  // Wide enough for the buttons on one row (they wrap, never clip, past that: G-05).
  const width = Math.max(460, Math.min(640, 60 + buttons.reduce((w, b) => w + b.label.length * 7.5 + 40, 0)));
  return openModal<K>((close) => (
    <Dialog
      title={title}
      width={width}
      onClose={() => close(cancelKey)}
      footer={buttons.map((b) => (
        <button
          key={b.key}
          className={`ts-btn${b.primary ? " primary" : ""}${b.danger ? " danger" : ""}`}
          autoFocus={b.primary}
          onClick={() => close(b.key)}
        >
          {b.label}
        </button>
      ))}
    >
      <p className="ts-dialog-message">{message}</p>
    </Dialog>
  ));
}

/** Single-line text prompt. */
export function promptDialog(title: string, label: string, initial = ""): Promise<string | null> {
  return openModal<string | null>((close) => <PromptBody title={title} label={label} initial={initial} close={close} />);
}

function PromptBody({ title, label, initial, close }: { title: string; label: string; initial: string; close: (v: string | null) => void }) {
  const ref = useRef<HTMLInputElement>(null);
  const submit = () => close(ref.current?.value ?? "");
  return (
    <Dialog
      title={title}
      onClose={() => close(null)}
      onSubmit={submit}
      footer={
        <>
          <button className="ts-btn" onClick={() => close(null)}>
            Cancel
          </button>
          <button className="ts-btn primary" onClick={submit}>
            OK
          </button>
        </>
      }
    >
      <label className="ts-field">
        <span>{label}</span>
        <input ref={ref} className="ts-input" defaultValue={initial} autoFocus />
      </label>
    </Dialog>
  );
}
