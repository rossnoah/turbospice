/**
 * A bottom sheet for the phone layout: slides up over the document with a
 * grab handle, closes on the backdrop, Escape, or a downward swipe of its
 * header. `head` stays put while the body scrolls.
 */
import { X } from "lucide-react";
import { useEffect, useRef, type JSX, type ReactNode } from "react";

export interface SheetProps {
  title: string;
  onClose: () => void;
  children: ReactNode;
  /** Fixed content under the title (chips, a search field). */
  head?: ReactNode;
  className?: string;
  /** Take most of the screen (panels with lists and editors). */
  tall?: boolean;
}

export function Sheet({ title, onClose, children, head, className, tall }: SheetProps): JSX.Element {
  const ref = useRef<HTMLDivElement>(null);
  const drag = useRef<{ y: number; id: number } | null>(null);
  const closeRef = useRef(onClose);
  useEffect(() => {
    closeRef.current = onClose;
  });
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented) return;
      if (document.querySelector(".ts-modal-backdrop, .ts-cm")) return;
      e.preventDefault();
      e.stopPropagation();
      closeRef.current();
    };
    // Capture: ahead of the app's key bindings, which would otherwise take Escape for the editor.
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, []);

  // Swipe the header down to dismiss.
  const onDown = (e: React.PointerEvent) => {
    if ((e.target as HTMLElement).closest("button, input, select, textarea")) return;
    drag.current = { y: e.clientY, id: e.pointerId };
    e.currentTarget.setPointerCapture(e.pointerId);
  };
  const onMove = (e: React.PointerEvent) => {
    const d = drag.current;
    const el = ref.current;
    if (!d || d.id !== e.pointerId || !el) return;
    const dy = Math.max(0, e.clientY - d.y);
    el.style.transform = `translateY(${dy}px)`;
    el.style.transition = "none";
  };
  const onUp = (e: React.PointerEvent) => {
    const d = drag.current;
    const el = ref.current;
    drag.current = null;
    if (!d || !el) return;
    const dy = e.clientY - d.y;
    el.style.transition = "";
    if (dy > 80) {
      el.style.transform = "translateY(100%)";
      setTimeout(() => closeRef.current(), 160);
    } else el.style.transform = "";
  };

  return (
    <div className="ph-sheet-layer">
      <div className="ph-sheet-backdrop" onClick={onClose} aria-hidden />
      <div ref={ref} className={`ph-sheet${tall ? " tall" : ""}${className ? ` ${className}` : ""}`} role="dialog" aria-label={title}>
        <div className="ph-sheet-head" onPointerDown={onDown} onPointerMove={onMove} onPointerUp={onUp} onPointerCancel={onUp}>
          <div className="ph-grabber" aria-hidden />
          <div className="ph-sheet-title">
            <h2>{title}</h2>
            <button className="ph-icon-btn" onClick={onClose} aria-label="Close">
              <X size={20} />
            </button>
          </div>
          {head}
        </div>
        <div className="ph-sheet-body">{children}</div>
      </div>
    </div>
  );
}
