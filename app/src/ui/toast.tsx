import { Store, useStore } from "../util/store";

export type ToastKind = "info" | "success" | "error" | "warn";

interface Toast {
  id: number;
  kind: ToastKind;
  message: string;
}

const toasts = new Store<Toast[]>([]);
let seq = 0;

/** Show a transient notification in the corner of the window. */
export function notify(message: string, kind: ToastKind = "info", ms = 4000): void {
  const id = ++seq;
  toasts.set((t) => [...t, { id, kind, message }]);
  setTimeout(() => toasts.set((t) => t.filter((x) => x.id !== id)), kind === "error" ? Math.max(ms, 8000) : ms);
}

export function ToastHost() {
  const list = useStore(toasts);
  return (
    <div className="ts-toasts" aria-live="polite">
      {list.map((t) => (
        <div key={t.id} className={`ts-toast ${t.kind}`} onClick={() => toasts.set((l) => l.filter((x) => x.id !== t.id))}>
          {t.message}
        </div>
      ))}
    </div>
  );
}
