/**
 * A small canvas that draws one symbol, fitted to its box, with the
 * schematic renderer (so it looks exactly as it will when placed). Pins are
 * marked. Used by the part browser and the component editors.
 */
import { useEffect, useRef } from "react";
import { emptySchematic, type Attr, type Schematic, type SymbolDef } from "../model/schematic";
import { themeChanged } from "../styles/theme";
import { rectIsEmpty } from "./geometry";
import { emptyOverlay, renderScene } from "./render";
import { buildScene } from "./scene";

export function previewSchematic(name: string, attrs: Attr[]): Schematic {
  return { ...emptySchematic(), symbols: [{ id: "preview", name, x: 0, y: 0, orient: "R0", windows: [], attrs }] };
}

export function SymbolPreview(props: { def: SymbolDef | null | undefined; name?: string; attrs?: Attr[]; className?: string; maxScale?: number; pad?: number }) {
  const { def, name = def?.name ?? "", attrs, className, maxScale = 3, pad = 18 } = props;
  const ref = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = ref.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const draw = () => {
      const r = canvas.getBoundingClientRect();
      const dpr = window.devicePixelRatio || 1;
      const w = Math.max(1, Math.floor(r.width));
      const h = Math.max(1, Math.floor(r.height));
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
      const sch = previewSchematic(name, attrs ?? []);
      const scene = buildScene(sch, () => def ?? null);
      const b = scene.bounds;
      let scale = 1;
      let ox = w / 2;
      let oy = h / 2;
      if (!rectIsEmpty(b)) {
        const bw = Math.max(b.x1 - b.x0, 16);
        const bh = Math.max(b.y1 - b.y0, 16);
        scale = Math.min(maxScale, (w - 2 * pad) / bw, (h - 2 * pad) / bh);
        ox = w / 2 - ((b.x0 + b.x1) / 2) * scale;
        oy = h / 2 - ((b.y0 + b.y1) / 2) * scale;
      }
      renderScene(ctx, { w, h, dpr }, scene, { scale, ox, oy }, emptyOverlay(), { grid: false, unconnPins: true, anchors: false });
    };
    draw();
    const ro = new ResizeObserver(draw);
    ro.observe(canvas);
    const unsub = themeChanged.subscribe(draw);
    return () => {
      ro.disconnect();
      unsub();
    };
  }, [def, name, attrs, maxScale, pad]);

  return <canvas ref={ref} className={className ?? "sch-preview"} aria-label={`Preview of ${name}`} />;
}
