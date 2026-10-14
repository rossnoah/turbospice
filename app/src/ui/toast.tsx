import { Store, useStore } from "../util/store";

export type ToastKind = "info" | "success" | "error" | "warn";

/** A button on a toast (e.g. "Show log"). */
export interface ToastAction {
  label: string;
  run: () => void;
}

interface Toast {
  id: number;
  kind: ToastKind;
  message: string;
  actions?: ToastAction[];
}

const toasts = new Store<Toast[]>([]);
const GLYPH: Record<ToastKind, string> = { info: "i", success: "✓", error: "✕", warn: "!" };
let seq = 0;

/** Show a transient notification in the corner of the window. */
export function notify(message: string, kind: ToastKind = "info", ms = 4000, actions?: ToastAction[]): number {
  const id = ++seq;
  toasts.set((t) => [...t, { id, kind, message, actions }]);
  setTimeout(() => dismissToast(id), kind === "error" ? Math.max(ms, 8000) : ms);
  return id;
}

/** Remove a toast before its time is up (what it described is over). */
export function dismissToast(id: number): void {
  toasts.set((t) => t.filter((x) => x.id !== id));
}

export function ToastHost() {
  const list = useStore(toasts);
  return (
    <div className="ts-toasts" aria-live="polite">
      {list.map((t) => (
        <div key={t.id} className={`ts-toast ${t.kind}`} onClick={() => toasts.set((l) => l.filter((x) => x.id !== t.id))}>
          <span className="ts-toast-icon" aria-hidden>
            {GLYPH[t.kind]}
          </span>
          <div className="ts-toast-message">{t.message}</div>
          {t.actions && (
            <div className="ts-toast-actions">
              {t.actions.map((a) => (
                <button
                  key={a.label}
                  className="ts-toast-action"
                  onClick={(e) => {
                    e.stopPropagation();
                    toasts.set((l) => l.filter((x) => x.id !== t.id));
                    a.run();
                  }}
                >
                  {a.label}
                </button>
              ))}
            </div>
          )}
        </div>
      ))}
    </div>
  );
}
