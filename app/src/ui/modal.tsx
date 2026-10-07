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
import { Store, useStore } from "../util/store";

interface ModalEntry {
  id: number;
  node: ReactNode;
}

const modals = new Store<ModalEntry[]>([]);
let seq = 0;

export function openModal<T>(render: (close: (value: T) => void) => ReactNode): Promise<T> {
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
}

export function Dialog({ title, children, footer, onClose, onSubmit, width }: DialogProps) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = ref.current;
    const first = el?.querySelector<HTMLElement>("[autofocus], input, textarea, select, button");
    first?.focus();
    if (first instanceof HTMLInputElement) first.select();
  }, []);
  return (
    <div
      ref={ref}
      className="ts-dialog"
      role="dialog"
      aria-label={title}
      style={width ? { width } : undefined}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Escape") {
          e.preventDefault();
          onClose();
        } else if (e.key === "Enter" && onSubmit && !(e.target instanceof HTMLTextAreaElement && !e.metaKey && !e.ctrlKey)) {
          e.preventDefault();
          onSubmit();
        }
      }}
    >
      <div className="ts-dialog-header">
        <span>{title}</span>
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
  return openModal<K>((close) => (
    <Dialog
      title={title}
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
