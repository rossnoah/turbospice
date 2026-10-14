/**
 * Rich tooltips (Office style): a bold name, a one-line description and the
 * keyboard shortcut, shown after a short hover delay under the control.
 */
import { useEffect, useState, type JSX } from "react";
import { Store, useStore } from "../util/store";

export interface TipContent {
  title: string;
  description?: string;
  shortcut?: string;
  disabledReason?: string;
}

interface TipState extends TipContent {
  x: number;
  y: number;
  /** Anchor bottom edge; the tip flips above when there's no room. */
  top: number;
}

const tipStore = new Store<TipState | null>(null);
let timer: ReturnType<typeof setTimeout> | null = null;
/** Once a tip has been shown, neighbours show instantly (like Office). */
let warmUntil = 0;

export function showTip(el: HTMLElement, tip: TipContent): void {
  if (timer) clearTimeout(timer);
  const delay = Date.now() < warmUntil ? 60 : 550;
  timer = setTimeout(() => {
    const r = el.getBoundingClientRect();
    tipStore.set({ ...tip, x: r.left, y: r.bottom + 6, top: r.top });
  }, delay);
}

/** A tip under a point (what the mouse is over on a canvas); flips above near the bottom edge. */
export function showTipAt(x: number, y: number, tip: TipContent): void {
  if (timer) clearTimeout(timer);
  const delay = Date.now() < warmUntil ? 60 : 550;
  timer = setTimeout(() => tipStore.set({ ...tip, x: x + 12, y: y + 18, top: y - 8 }), delay);
}

export function hideTip(): void {
  if (timer) clearTimeout(timer);
  timer = null;
  if (tipStore.get()) warmUntil = Date.now() + 800;
  tipStore.set(null);
}

/** Props to spread on an element to give it a rich tooltip. */
export function tipProps(tip: TipContent) {
  return {
    onMouseEnter: (e: React.MouseEvent<HTMLElement>) => showTip(e.currentTarget, tip),
    onMouseLeave: hideTip,
    onMouseDown: hideTip,
  };
}

export function TooltipHost(): JSX.Element | null {
  const t = useStore(tipStore);
  const [pos, setPos] = useState<{ left: number; top: number } | null>(null);
  useEffect(() => {
    setPos(null);
  }, [t]);
  if (!t) return null;
  return (
    <div
      className="ts-tip"
      role="tooltip"
      ref={(el) => {
        if (!el || pos) return;
        const w = el.offsetWidth;
        const h = el.offsetHeight;
        const left = Math.max(6, Math.min(t.x, window.innerWidth - w - 6));
        const top = t.y + h > window.innerHeight - 6 ? t.top - h - 6 : t.y;
        setPos({ left, top });
      }}
      style={pos ? { left: pos.left, top: pos.top } : { left: t.x, top: t.y, visibility: "hidden" }}
    >
      <div className="ts-tip-title">
        {t.title}
        {t.shortcut && <kbd>{t.shortcut}</kbd>}
      </div>
      {t.description && <div className="ts-tip-desc">{t.description}</div>}
      {t.disabledReason && <div className="ts-tip-off">{t.disabledReason}</div>}
    </div>
  );
}
